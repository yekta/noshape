//! A selected datum plane's resize handles (live behaviours "icons2 plane
//! resize handles"): a ring at each corner, a circle in the plane of
//! constant screen size. Hovering one turns it darker blue with the move
//! cursor and pre-highlights nothing. Dragging it (only once the plane was
//! picked in the graphics) moves that corner with the pointer: the opposite
//! corner stays, the two others slide along their edges, so width and
//! height change apart. A corner can't pass the opposite one. The size is
//! saved outside the feature, one undo step and history entry per drag
//! ("Change size : <plane>").
//!
//! A press on a ring only resizes if the pointer is still in the ring's
//! hover zone when the drag starts, about 50 ms after the first move, which
//! itself comes 50 ms or more after the press; a flick off the ring is a
//! box selection from it (live behaviours "icons2 plane resize rules").

use super::PartStudioView;
use glam::{DVec2, DVec3};
use gpui_kit::*;
use noshape_model::display::{PlaneDisplay, StudioDisplay};
use noshape_model::reference::Reference;
use noshape_render::camera_geometry::{CameraGeometry, View};
use noshape_render::renderer::Uploader;
use noshape_render::{Drawable, Instance, LineData, LineSegment, PointData, PointSprite};
use std::sync::Arc;

/// Ring radius at the stroke's centre and its width (live: ≈ 26 px across,
/// 2 px of (142,176,213) with anti-aliasing).
const RING_R_PX: f64 = 12.0;
const RING_W: f32 = 2.0;
/// The rim round the new look's dot, px.
const DOT_RIM: f32 = 1.75;
/// How far past the ring the pointer still takes it, px on screen (live:
/// a ≈ 35 × 22 px zone around the ≈ 26 × 13 px ring in iso).
const RING_HIT_PAD_PX: f64 = 5.5;
/// The press and the first move must each settle this long before a drag
/// is a resize (live: ~50 ms).
const DRAG_SETTLE: std::time::Duration = std::time::Duration::from_millis(50);

/// The corners in `PlaneDisplay::corner` units, in the builder's order.
pub(super) const CORNERS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// A corner being dragged and the plane's rectangle so far.
#[derive(Clone, Debug)]
pub(super) struct PlaneDrag {
    pub plane: Reference,
    pub corner: usize,
    /// Half width, half height and centre (in the plane's frame).
    pub rect: (f64, f64, DVec2),
    /// Until the drag is a resize: the press time, the first move's time
    /// and the pointer then in effect.
    pending: Option<(std::time::Instant, Option<std::time::Instant>, DVec2)>,
}

/// The rings of the selected planes, built for each frame's camera.
pub(super) struct PlaneRings {
    /// Corners, plane axes and the darker ring.
    rings: Vec<([DVec3; 4], DVec3, DVec3, Option<usize>)>,
}

impl CameraGeometry for PlaneRings {
    fn build(&self, view: &View, up: &Uploader) -> Vec<Instance> {
        let look = &crate::theme::view().plane;
        let (rest, lit, rim) = (look.handle.rgb8(), look.handle_hover.rgb8(), look.handle_rim.rgb8());
        let (mut lines, mut dots) = (LineData::default(), PointData::default());
        for (corners, x, y, dark) in &self.rings {
            for (i, &c) in corners.iter().enumerate() {
                let color = if *dark == Some(i) { lit } else { rest };
                if look.handle_size > 0.0 {
                    let dot = |color, size| PointSprite { position: c.as_vec3().into(), color, pick_id: 0, size, style: LineSegment::ON_TOP, _pad: 0 };
                    dots.points.extend([dot(rim, look.handle_size + 2.0 * DOT_RIM), dot(color, look.handle_size)]);
                    continue;
                }
                let Some(wpp) = view.world_per_px(c) else { continue };
                let r = RING_R_PX * wpp;
                let pts: Vec<[f32; 3]> = (0..=48)
                    .map(|k| {
                        let a = k as f64 / 48.0 * std::f64::consts::TAU;
                        let p = c + *x * (r * a.cos()) + *y * (r * a.sin());
                        [p.x as f32, p.y as f32, p.z as f32]
                    })
                    .collect();
                lines.push_polyline(&pts, color, 0, RING_W, LineSegment::ON_TOP);
            }
        }
        if !dots.points.is_empty() {
            return vec![Instance::new(Drawable::Points(up.upload_points(&dots))).per_primitive_color().unpickable().ignore_clip().layer(30)];
        }
        if lines.segments.is_empty() {
            return Vec::new();
        }
        vec![Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(30)]
    }
}

impl PartStudioView {
    /// The selected, shown datum planes (live: their rings show however the
    /// plane was selected), as being dragged.
    fn ring_planes(&self) -> Vec<PlaneDisplay> {
        if self.sketch.is_some() {
            return Vec::new();
        }
        self.selection.iter().filter_map(|r| self.display.planes.iter().find(|p| &p.reference == r && !p.hidden)).map(|p| self.plane_as_dragged(p)).collect()
    }

    /// `p` with the rectangle of a drag in progress.
    fn plane_as_dragged(&self, p: &PlaneDisplay) -> PlaneDisplay {
        let mut p = p.clone();
        if let Some(d) = self.ui.plane_drag.as_ref().filter(|d| d.plane == p.reference) {
            (p.half_width, p.half_height, p.center) = d.rect;
        }
        p
    }

    /// The display with the dragged plane's rectangle (`display_for_scene`).
    pub(super) fn with_plane_drag(&self, d: Arc<StudioDisplay>) -> Arc<StudioDisplay> {
        let Some(drag) = &self.ui.plane_drag else { return d };
        let mut out = (*d).clone();
        for p in out.planes.iter_mut().filter(|p| p.reference == drag.plane) {
            (p.half_width, p.half_height, p.center) = drag.rect;
        }
        Arc::new(out)
    }

    pub(super) fn plane_ring_geometry(&self) -> Option<Arc<PlaneRings>> {
        let rings: Vec<_> = self
            .ring_planes()
            .iter()
            .map(|p| {
                let dark = match &self.ui.plane_drag {
                    Some(d) if d.plane == p.reference => Some(d.corner),
                    _ => self.ui.plane_ring_hover.as_ref().filter(|(r, _)| *r == p.reference).map(|(_, i)| *i),
                };
                (CORNERS.map(|(u, v)| p.corner(u, v)), p.frame.x, p.frame.y, dark)
            })
            .collect();
        (!rings.is_empty()).then(|| Arc::new(PlaneRings { rings }))
    }

    /// The ring under a viewport point: inside the ellipse its circle
    /// makes on screen, a little wider than drawn.
    pub(super) fn plane_ring_at(&self, pos: DVec2, cx: &App) -> Option<(Reference, usize)> {
        let vp = self.viewport.read(cx);
        let right = vp.camera.right();
        for p in self.ring_planes() {
            for (i, &(u, v)) in CORNERS.iter().enumerate() {
                let c = p.corner(u, v);
                let (Some(cs), Some(rs)) = (vp.project(c), vp.project(c + right * 1e-3)) else { continue };
                let r = RING_R_PX * 1e-3 / (rs - cs).length().max(1e-9);
                let (Some(xs), Some(ys)) = (vp.project(c + p.frame.x * r), vp.project(c + p.frame.y * r)) else { continue };
                let (ex, ey) = (xs - cs, ys - cs);
                let det = ex.perp_dot(ey);
                if det.abs() < 1e-9 {
                    continue;
                }
                // In ring radii along the plane's axes; past the ring, the
                // screen distance out along that direction.
                let d = pos - cs;
                let (a, b) = (d.perp_dot(ey) / det, ex.perp_dot(d) / det);
                let rho = (a * a + b * b).sqrt();
                if rho <= 1.0 || (rho - 1.0) * (ex * (a / rho) + ey * (b / rho)).length() <= RING_HIT_PAD_PX + 0.5 * f64::from(RING_W) {
                    return Some((p.reference.clone(), i));
                }
            }
        }
        None
    }

    /// The pointer moved: the ring under it (darker, move cursor, no
    /// pre-highlight, and the press goes to the drag). Returns whether
    /// the hovered ring changed.
    pub(super) fn plane_ring_pointer(&mut self, pos: DVec2, cx: &mut Context<Self>) -> bool {
        // Planes picked in the graphics, while still selected.
        let sel = self.selection.clone();
        self.ui.picked_in_graphics.retain(|r| sel.contains(r));
        if self.ui.plane_drag.is_some() {
            return false;
        }
        let ring = self.plane_ring_at(pos, cx);
        if ring == self.ui.plane_ring_hover {
            return false;
        }
        // The move cursor on any ring; the press goes to the drag only on a
        // plane picked in the graphics.
        let (on, drags) = (ring.is_some(), ring.as_ref().is_some_and(|(r, _)| self.ui.picked_in_graphics.contains(r)));
        self.ui.plane_ring_hover = ring;
        if self.sketch.is_none() {
            self.viewport.update(cx, |vp, _| {
                vp.tool_captures_left = drags;
                vp.tool_cursor = on.then_some(crate::cursor::AppCursor::Move);
            });
        }
        true
    }

    /// A press on a ring of a plane picked in the graphics starts a resize
    /// (live: from a plane selected in the list it starts a box select).
    pub(super) fn plane_drag_start(&mut self, pos: DVec2, cx: &mut Context<Self>) -> bool {
        let Some((r, corner)) = self.plane_ring_at(pos, cx) else { return false };
        if !self.ui.picked_in_graphics.contains(&r) {
            return false;
        }
        let Some(p) = self.display.planes.iter().find(|p| p.reference == r) else { return false };
        self.ui.plane_drag = Some(PlaneDrag { plane: r, corner, rect: (p.half_width, p.half_height, p.center), pending: Some((std::time::Instant::now(), None, pos)) });
        true
    }

    /// Before the drag is a resize: whether it becomes one (see the module
    /// doc). `None`: not decided yet.
    fn plane_drag_decide(&mut self, pos: DVec2, cx: &mut Context<Self>) -> Option<bool> {
        let d = self.ui.plane_drag.as_mut()?;
        let (pressed, first, held) = d.pending?;
        match settle_step(pressed, first, std::time::Instant::now()) {
            Settle::Flick => return Some(false),
            Settle::Wait(first) => {
                d.pending = Some((pressed, Some(first), pos));
                return None;
            }
            Settle::Decide => {}
        }
        let (plane, corner) = (d.plane.clone(), d.corner);
        let ok = self.plane_ring_at(held, cx) == Some((plane, corner));
        if let Some(d) = self.ui.plane_drag.as_mut() {
            d.pending = None;
        }
        Some(ok)
    }

    /// The dragged corner follows the pointer in the plane; the opposite
    /// corner stays.
    pub(super) fn plane_drag_move(&mut self, pos: DVec2, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.ui.plane_drag.is_none() {
            return false;
        }
        match self.plane_drag_decide(pos, cx) {
            None => return true,
            Some(true) => {}
            // A flick off the ring: a box selection from the press, the
            // plane untouched.
            Some(false) => {
                self.ui.plane_drag = None;
                self.viewport.update(cx, |vp, cx| vp.tool_drag_to_box(pos, cx));
                self.refresh_scene(false, cx);
                return true;
            }
        }
        let Some(mut d) = self.ui.plane_drag.clone() else { return false };
        let Some(p) = self.display.planes.iter().find(|p| p.reference == d.plane) else { return true };
        let (o, dir) = self.viewport.read(cx).ray(pos);
        let n = p.frame.normal;
        let den = dir.dot(n);
        if den.abs() < 1e-12 {
            return true;
        }
        let q = p.frame.to_local(o + dir * ((p.frame.origin - o).dot(n) / den));
        let (u, v) = CORNERS[d.corner];
        let fixed = p.center - DVec2::new(u * p.half_width, v * p.half_height);
        let (w, h) = ((q.x - fixed.x) * u, (q.y - fixed.y) * v);
        // Past the opposite corner: nothing (live).
        if w <= 0.0 || h <= 0.0 {
            return true;
        }
        d.rect = (0.5 * w, 0.5 * h, (fixed + q) * 0.5);
        self.ui.plane_drag = Some(d);
        let shown = self.display.clone();
        self.apply_display(shown, window, cx);
        true
    }

    /// Release: the new size is saved, one undo step ("Change size : Top").
    pub(super) fn plane_drag_end(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.ui.plane_drag.take() else { return false };
        let Some(p) = self.display.planes.iter().find(|p| p.reference == d.plane) else { return true };
        // Live logs every drag that started as a resize, unmoved or not.
        if d.pending.is_none() {
            let (tab, name) = (self.tab, p.name.clone());
            let (hw, hh, c) = d.rect;
            self.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, &noshape_ops::studio::change_size_description(&name), cx, |ps| noshape_ops::studio::set_plane_rect(ps, &d.plane, hw, hh, c.x, c.y));
            });
        }
        let shown = self.display.clone();
        self.apply_display(shown, window, cx);
        true
    }
}

/// A pending ring drag at a pointer move (see the module doc).
#[derive(Debug, PartialEq, Eq)]
enum Settle {
    /// The first move came too soon after the press: a box selection.
    Flick,
    /// Not decided yet; the first move's time.
    Wait(std::time::Instant),
    /// Decide from the pointer in effect (held since the first move).
    Decide,
}

fn settle_step(pressed: std::time::Instant, first: Option<std::time::Instant>, now: std::time::Instant) -> Settle {
    match first {
        None if now.duration_since(pressed) < DRAG_SETTLE => Settle::Flick,
        None => Settle::Wait(now),
        Some(f) if now.duration_since(f) < DRAG_SETTLE => Settle::Wait(f),
        Some(_) => Settle::Decide,
    }
}

#[cfg(test)]
mod settle_tests {
    use super::{Settle, settle_step};
    use std::time::{Duration, Instant};

    /// Live "icons2 plane resize rules": a first move 0 / 30 ms after the
    /// press is a box select; from ~50 ms it waits ~50 ms more, then the
    /// pointer then in effect decides.
    #[test]
    fn a_ring_drag_settles_before_it_resizes() {
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        assert_eq!(settle_step(t0, None, ms(30)), Settle::Flick);
        assert_eq!(settle_step(t0, None, ms(60)), Settle::Wait(ms(60)));
        assert_eq!(settle_step(t0, Some(ms(60)), ms(76)), Settle::Wait(ms(60)));
        assert_eq!(settle_step(t0, Some(ms(60)), ms(140)), Settle::Decide);
    }
}
