//! The ink of the texts laid over the view: each one's follows the part under its middle, not the theme. It is chosen
//! only while the view stands still, so no text changes its colour while the view turns.

use super::PartStudioView;
use glam::{DVec2, DVec3};
use gpui_kit::*;
use noshape_render::Camera;
use noshape_scene::builder::DisplayMode;
use noshape_scene::{under, view_look};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::Duration;

/// A text over the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Value {
    /// A dimension's, of the open sketch.
    Dimension(u32),
    /// A dimension's, of a sketch shown with its dimensions.
    Shown(u32),
    /// Offset's distance.
    Offset,
    /// What a tool shows of the geometry it draws.
    Drawn(usize),
    /// One it takes a typed value for.
    Entry(usize),
    /// The dimension being placed.
    Placed,
    Fillet,
    Chamfer(usize),
    Slot,
    /// The sketch's name.
    Name,
    /// An inspection datum's letter and box.
    Datum(usize),
}

/// The inks chosen, for one view of the parts.
#[derive(Default)]
pub(super) struct ValueInks {
    seen: Option<(Camera, DVec2, u64)>,
    /// Where each text's middle was, and whether it takes the other ink.
    chosen: HashMap<Value, (DVec3, bool)>,
}

/// How long the view has to stand still.
const STILL: Duration = Duration::from_millis(80);

/// The middle of a text's outlines.
pub(super) fn middle(contours: &[Vec<DVec3>]) -> Option<DVec3> {
    let mut points = contours.iter().flatten().copied();
    let first = points.next()?;
    let (lo, hi) = points.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)));
    Some((lo + hi) * 0.5)
}

impl PartStudioView {
    /// Whether each text, by its middle, is drawn in the theme's other ink.
    pub(super) fn in_other_ink(&self, texts: &[(Value, DVec3)], cx: &App) -> Vec<bool> {
        let shaded = matches!(self.opts.display_mode, DisplayMode::ShadedWithEdges | DisplayMode::Shaded);
        // (The flat view shows none of the display's parts.)
        if texts.is_empty() || !shaded || self.active_vp.is_some() || !view_look::any_asks_other_ink(&self.display.bodies) {
            return vec![false; texts.len()];
        }
        let vp = self.viewport.read(cx);
        let mut inks = self.value_inks.borrow_mut();
        if !vp.view_moves() {
            let seen = Some((vp.camera, vp.size(), self.parts_shown()));
            if inks.seen != seen {
                *inks = ValueInks { seen, chosen: HashMap::new() };
            }
        }
        let moves = vp.view_moves();
        let new: Vec<(Value, DVec3)> = texts.iter().filter(|(t, at)| inks.chosen.get(t).is_none_or(|(was, _)| !moves && was != at)).copied().collect();
        if !new.is_empty() {
            let radius = vp.camera.distance;
            let places: Vec<DVec2> = new.iter().map(|(_, at)| vp.camera.project(*at, vp.size(), radius).unwrap_or(DVec2::NAN)).collect();
            let planes = &self.opts.section;
            let cut = |p: DVec3| !planes.is_empty() && planes.iter().all(|(n, d)| n.dot(p) > *d);
            let bodies = under::bodies_at(&self.display.bodies, &vp.camera, vp.size(), &places, &cut);
            for ((text, at), body) in new.into_iter().zip(bodies) {
                let other = body.is_some_and(|b| view_look::asks_other_ink(view_look::part_color(self.display.bodies[b].color)));
                inks.chosen.insert(text, (at, other));
            }
        }
        texts.iter().map(|(t, _)| inks.chosen.get(t).is_some_and(|c| c.1)).collect()
    }

    /// `c` as a text at `at` is drawn: in the ink that reads on what lies under it.
    pub(super) fn text_ink(&self, text: Value, at: DVec3, c: noshape_theme::Color, cx: &App) -> noshape_theme::Color {
        if self.in_other_ink(&[(text, at)], cx)[0] { view_look::other_ink(c) } else { c }
    }

    /// The view moved: once it stands still, the texts' inks are chosen again.
    pub(super) fn choose_value_inks_once_still(&mut self, cx: &mut Context<Self>) {
        if self.value_inks_wait.is_some() || self.value_inks.borrow().chosen.is_empty() {
            return;
        }
        self.value_inks_wait = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(STILL).await;
                let still = this.update(cx, |this, cx| {
                    if this.viewport.read(cx).view_moves() {
                        return false;
                    }
                    this.value_inks_wait = None;
                    let before: Vec<(Value, DVec3, bool)> = this.value_inks.borrow().chosen.iter().map(|(t, (at, other))| (*t, *at, *other)).collect();
                    let texts: Vec<(Value, DVec3)> = before.iter().map(|(t, at, _)| (*t, *at)).collect();
                    if this.in_other_ink(&texts, cx).iter().zip(&before).any(|(now, was)| *now != was.2) {
                        cx.notify();
                    }
                    true
                });
                if still.unwrap_or(true) {
                    break;
                }
            }
        }));
    }

    /// What of the parts the inks depend on.
    fn parts_shown(&self) -> u64 {
        let mut h = std::hash::DefaultHasher::new();
        for b in &self.display.bodies {
            (b.hidden, std::sync::Arc::as_ptr(&b.mesh) as usize, b.color.map(f32::to_bits)).hash(&mut h);
        }
        for (n, d) in &self.opts.section {
            (n.to_array().map(f64::to_bits), d.to_bits()).hash(&mut h);
        }
        h.finish()
    }
}
