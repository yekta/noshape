//! Section view (Shift+X, camera menu, context menus). Onshape (live,
//! part-studio/70–74): a "Section view" dialog at the feature dialog
//! position with Exclude | Include tabs, a "Section planes" field (planes,
//! planar faces, mate connectors; up to three here) and "Items to exclude"
//! (or include). Dragging the arrow on the active plane moves it, with the
//! offset shown in a box beside the arrow. ✓ / Enter keeps the section,
//! ✕ / Esc restores what was there before. Geometry is cut away where any
//! plane removes it; the state can be saved in named views.

use super::PartStudioView;
use crate::scene_builder::PickKind;
use glam::DVec3;
use gpui_kit::component::Sizable as _;
use gpui_kit::*;
use noshape_model::display::PlaneFrame;
use noshape_model::reference::{BodyId, Reference};

/// Most section planes the renderer cuts with.
pub const MAX_PLANES: usize = 3;

#[derive(Clone, Debug)]
pub struct SectionPlane {
    pub label: String,
    pub origin: DVec3,
    pub normal: DVec3,
    pub offset: f64,
    pub flipped: bool,
    /// Where the manipulator's base starts (live qa4-r5-s9-5: the picked
    /// face's centre, a mate connector's or plane's origin); else (a
    /// restored or turned plane) across the model's centre.
    pub base: Option<DVec3>,
    /// Its number in the dialog ("Section plane 2"), kept while others are removed.
    pub number: usize,
}

impl SectionPlane {
    /// Clip plane (normal, d): geometry with dot(normal, p) > d is removed.
    pub fn clip(&self) -> (DVec3, f64) {
        let n = if self.flipped { -self.normal } else { self.normal };
        (n, n.dot(self.origin + self.normal * self.offset))
    }
}

/// Saved form of a section plane in a named view: normal xyz and d.
pub fn encode(planes: &[SectionPlane]) -> Vec<[f64; 4]> {
    planes
        .iter()
        .map(|p| {
            let (n, d) = p.clip();
            [n.x, n.y, n.z, d]
        })
        .collect()
}

/// The open Section view dialog.
pub struct SectionDialog {
    /// Include picked in Selection type: only the listed parts are cut (Exclude: they aren't).
    pub include: bool,
    /// The Intersection tab when the dialog opened (restored by Cancel).
    saved_intersection: bool,
    /// The Selection type select (made on the first render).
    pub select: Option<Entity<crate::os_select::OsSelect>>,
    /// Parts listed in "Items to exclude/include".
    pub items: Vec<BodyId>,
    /// The "Items" field takes picks (else "Section planes").
    pub items_active: bool,
    /// A press in the graphics took the keyboard from the panel (live ui-parity section-view-front: Front picked, no
    /// focus); a click on one of its fields gives it back.
    pub keyboard_left: bool,
    /// Plane the arrow drives.
    pub active: usize,
    /// A section plane was picked in this session (from the selection it opened with, or a click): its cap is drawn
    /// selected, tan; reopened (Edit section view…) or restored, the part colour (live cap-plane-1119).
    pub picked: bool,
    /// State before the dialog opened (restored by Cancel).
    saved: (Vec<SectionPlane>, Option<(bool, Vec<BodyId>)>),
    /// The "Select default plane" popup and the plane it added.
    pub popup: Option<crate::section_dialog::PlanePopup>,
    pub popup_plane: Option<usize>,
}

/// The section view dialog's prompt (live part-studio/70).
const SELECT_SECTION_PLANE: &str = "Select a plane, planar face, cylinder, cone, or mate connector.";

impl PartStudioView {
    /// Plane frame of a plane, planar face, sketch entity or mate connector.
    pub(super) fn frame_of_ref(&self, r: &Reference) -> Option<PlaneFrame> {
        noshape_ops::studio::frame_of_ref(&self.display, self.context.as_deref(), r)
    }

    /// Section planes take planes, planar faces, cylinders, cones and connectors: over an edge or a point the pointer
    /// takes the face at its exact point, on the edge itself the one above it (live mistake-section-view-pick-edge: the
    /// block's top face, "Section plane 1 (Top)").
    pub(super) fn section_field_pick(&self, id: Option<u32>, cx: &App) -> Option<u32> {
        let (Some(d), Some(built)) = (&self.ui.section_dialog, self.built.as_ref()) else { return id };
        if d.items_active {
            return id;
        }
        let refused = |i: u32| built.picks.get(i).is_some_and(|t| matches!(t.kind, PickKind::Edge | PickKind::Vertex | PickKind::Origin | PickKind::SketchCurve | PickKind::SketchPoint));
        let face = |i: u32| built.picks.get(i).is_some_and(|t| t.kind == PickKind::Face);
        match id {
            // (A face too: the pick buffer reads half a pixel below the pointer, the face under a picked edge.)
            Some(i) if refused(i) || face(i) => {
                let vp = self.viewport.read(cx);
                // A section already cuts the faces the ray would meet: then the pick buffer's.
                let exact = self.opts.section.is_empty().then(|| {
                    // Half a pixel up: a ray exactly on the edge meets neither face's triangles cleanly; on it live takes the
                    // face above.
                    let (o, dir) = vp.ray(vp.pointer_position() - glam::DVec2::new(0.0, 0.5));
                    let mut face: Option<(f64, &Reference)> = None;
                    super::face_hits(&self.display, None, o, dir, |r, t| {
                        if face.is_none_or(|f| t < f.0) {
                            face = Some((t, r));
                        }
                    });
                    face.and_then(|(_, r)| built.picks.ids_for(r).first().copied())
                });
                match exact.flatten() {
                    Some(f) => Some(f),
                    None if refused(i) => vp.pick_at_pointer_without(&refused).flatten(),
                    None => id,
                }
            }
            _ => id,
        }
    }

    /// A section plane's frame: [`Self::frame_of_ref`]'s, or through a cylinder's or cone's axis.
    fn section_frame(&self, r: &Reference) -> Option<PlaneFrame> {
        noshape_ops::studio::section_frame_of_ref(&self.display, self.context.as_deref(), r)
    }

    /// Push the planes and the excluded parts into the scene and rebuild.
    pub(super) fn apply_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opts.section = self.ui.section.iter().map(|p| p.clip()).collect();
        // Live part-studio/72-73, cap-plane-1119: while the dialog is open a plane just picked has its cap drawn
        // selected (tan); after ✓ or reopened, in the part colour (74).
        // Intersection: the cut in the part colour, never tan (live2 sv2: no orange anywhere).
        self.opts.section_selected = self.ui.section_dialog.as_ref().filter(|d| d.picked && !self.ui.section_intersection).map(|d| d.active);
        self.opts.section_intersection = self.ui.section_intersection;
        self.opts.section_skip = match &self.ui.section_parts {
            Some((false, items)) => items.clone(),
            Some((true, items)) => self.display.bodies.iter().map(|b| b.id.clone()).filter(|b| !items.contains(b)).collect(),
            None => Vec::new(),
        };
        let d = self.display.clone();
        self.apply_display(d, window, cx);
    }

    /// Planes for the given references (or the Front plane).
    fn planes_for(&self, refs: &[Reference], cx: &App) -> Vec<SectionPlane> {
        let labeler = self.labeler(cx);
        let mut frames: Vec<(String, PlaneFrame, Option<DVec3>)> = refs.iter().filter_map(|r| self.section_frame(r).map(|f| (labeler(r), f, self.section_home(r, &f)))).collect();
        if frames.is_empty() {
            frames.push(("Front plane".to_string(), PlaneFrame::FRONT, Some(PlaneFrame::FRONT.origin)));
        }
        frames
            .into_iter()
            .take(MAX_PLANES)
            .zip(1..)
            .map(|((l, f, base), number)| SectionPlane { base, number, ..plane(&l, f.origin, f.normal) })
            .collect()
    }

    /// Open the dialog (keeping the current planes, or starting from the
    /// selection / the Front plane).
    pub(super) fn open_section_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_section_dialog_picked(false, window, cx);
    }

    /// [`Self::open_section_dialog`]; `picked`: its planes were just picked (Section view… on a plane).
    fn open_section_dialog_picked(&mut self, picked: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.section_dialog.is_some() {
            return;
        }
        let saved = (self.ui.section.clone(), self.ui.section_parts.clone());
        // Live (part-studio/70): from the camera menu with nothing selected
        // the dialog opens empty and asks for a plane.
        let mut picked = picked;
        if self.ui.section.is_empty() && !self.selection.is_empty() {
            let refs = std::mem::take(&mut self.selection);
            picked = refs.iter().any(|r| self.section_frame(r).is_some());
            self.ui.section = self.planes_for(&refs, cx);
            // The planes take the preselection: nothing stays selected (live2 ev1214-key-shift-x-top-face-selected).
            self.refresh_scene(false, cx);
        }
        // Live (live2 view-tools-1118): turned off, then Shift+X with nothing selected: the last plane and its offset.
        if self.ui.section.is_empty() && self.selection.is_empty() {
            self.ui.section = self.ui.section_last.clone();
        }
        // An info bubble: gone by itself (live chk21-section-exclude: shown at 3.7 s, gone by 6.9 s without a pick).
        if self.ui.section.is_empty() {
            self.flash_info(SELECT_SECTION_PLANE.into(), cx);
        }
        let (include, items) = self.ui.section_parts.clone().unwrap_or((false, Vec::new()));
        let active = self.ui.section.len().saturating_sub(1);
        self.ui.section_dialog = Some(SectionDialog { include, saved_intersection: self.ui.section_intersection, select: None, items, items_active: false, keyboard_left: false, active, picked, saved, popup: None, popup_plane: None });
        self.apply_section(window, cx);
    }

    /// "Edit section view…" (camera menu, right-click): the dialog on the
    /// current section, where ✕ turns the section off (live part-studio/2414:
    /// it does not restore it, even with nothing changed).
    pub(super) fn edit_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_section_dialog(window, cx);
        if let Some(d) = &mut self.ui.section_dialog {
            d.saved = Default::default();
        }
    }

    /// "Turn off section view" (also with the dialog open).
    pub(super) fn turn_off_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_section_dialog(false, window, cx);
        self.remember_section();
        self.ui.section.clear();
        self.ui.section_parts = None;
        self.ui.cap_hover = None;
        self.apply_section(window, cx);
    }

    /// Shift+X: open the dialog; with a section on and no dialog, turn it off.
    pub(super) fn toggle_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Live (psb 10-21 f, qa4 F14): with a feature dialog open, Shift+X
        // does nothing (Section view is only offered once it closes); in a
        // sketch it opens over the greyed sketch dialog (shortcuts-sk-1118).
        if self.edit.is_some() && self.sketch.is_none() && self.ui.section_dialog.is_none() {
            return;
        }
        // Live 10-27: a second Shift+X leaves the dialog open (its ✕ closes it).
        if self.ui.section_dialog.is_some() {
            return;
        }
        if !self.ui.section.is_empty() {
            self.remember_section();
            self.ui.section.clear();
            self.ui.section_parts = None;
            self.apply_section(window, cx);
        } else {
            self.open_section_dialog(window, cx);
        }
    }

    /// The planes being turned off, for the next Shift+X.
    fn remember_section(&mut self) {
        if !self.ui.section.is_empty() {
            self.ui.section_last = self.ui.section.clone();
        }
    }

    /// Context menu "Section view…" on an entity.
    pub(super) fn section_through(&mut self, r: Reference, window: &mut Window, cx: &mut Context<Self>) {
        self.section_through_all(&[r], window, cx);
    }

    /// Section view… with several references (planes of the selected
    /// sketches and planes; the Front plane when none is planar).
    pub(super) fn section_through_all(&mut self, refs: &[Reference], window: &mut Window, cx: &mut Context<Self>) {
        let saved = (self.ui.section.clone(), self.ui.section_parts.clone());
        self.ui.section = self.planes_for(refs, cx);
        self.ui.section_dialog = None;
        let picked = refs.iter().any(|r| self.section_frame(r).is_some());
        self.open_section_dialog_picked(picked, window, cx);
        if let Some(d) = &mut self.ui.section_dialog {
            d.saved = saved;
        }
    }

    /// Enter accepts; Esc closes the value box first (live: "Esc closes
    /// only the value box", then cancels the dialog).
    pub(super) fn close_section_dialog(&mut self, accept: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !accept && std::mem::take(&mut self.ui.section_box) {
            self.ui.section_offset_edit = None;
            window.focus(&self.focus, cx);
            cx.notify();
            return;
        }
        self.end_section_dialog(accept, window, cx);
    }

    /// ✓ keeps the section, ✕ restores the state before the dialog.
    pub(super) fn end_section_dialog(&mut self, accept: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.ui.section_dialog.take() else { return };
        // Its items leave the selection with it (live section-view-exclude-part s6: none selected after ✓).
        self.selection.retain(|r| !matches!(r, Reference::Body(b) if d.items.contains(b)));
        self.ui.section_offset_edit = None;
        self.reset_section_manip();
        if self.message.as_ref().is_some_and(|(_, m)| m == SELECT_SECTION_PLANE) {
            self.message = None;
        }
        if accept {
            self.ui.section_parts = (!d.items.is_empty()).then_some((d.include, d.items));
        } else {
            (self.ui.section, self.ui.section_parts) = d.saved;
            self.ui.section_intersection = d.saved_intersection;
        }
        self.apply_section(window, cx);
    }

    /// A pick while the dialog is open: a plane for "Section planes" (again
    /// removes it), a part for "Items". Returns false when not consumed.
    pub(super) fn section_pick(&mut self, r: &Reference, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.ui.section_dialog else { return false };
        if self.message.as_ref().is_some_and(|(_, m)| m == SELECT_SECTION_PLANE) && !self.ui.section.is_empty() {
            self.message = None;
        }
        if d.items_active {
            let Some(b) = self.body_of(r) else {
                self.flash_info("Select parts".into(), cx);
                return true;
            };
            if let Some(d) = &mut self.ui.section_dialog {
                // The field's parts are selected while it holds them (live section-view-exclude-part s4: selection 1).
                let r = Reference::Body(b.clone());
                match d.items.iter().position(|x| *x == b) {
                    Some(i) => {
                        d.items.remove(i);
                        self.selection.retain(|x| *x != r);
                    }
                    None => {
                        d.items.push(b);
                        self.selection.push(r);
                    }
                }
                self.ui.section_parts = Some((d.include, d.items.clone()));
            }
        } else {
            let Some(f) = self.section_frame(r) else {
                self.flash_info(SELECT_SECTION_PLANE.into(), cx);
                return true;
            };
            let label = self.labeler(cx)(r);
            // The same pick again, not one of the same name (live chk21-section-two-planes: a block's top face then its
            // front face, both "Face of Extrude 1", are two planes).
            let same = |p: &SectionPlane| p.label == label && (p.origin - f.origin).length() < 1e-9 && p.normal.dot(f.normal) > 1.0 - 1e-9;
            if let Some(i) = self.ui.section.iter().position(same) {
                self.ui.section.remove(i);
            } else if self.ui.section.len() >= MAX_PLANES {
                self.flash_info(crate::section_dialog::MAX_PLANES_REACHED.into(), cx);
                return true;
            } else {
                let number = crate::section_dialog::next_plane_number(self.ui.section.iter().map(|p| p.number));
                // The prompt stays until the next click (live section-view-exclude-part s2-3: shown after Front's pick,
                // gone at the Items field's click).
                self.ui.section.push(SectionPlane { base: self.section_home(r, &f), number, ..plane(&label, f.origin, f.normal) });
            }
            if let Some(d) = &mut self.ui.section_dialog {
                d.active = self.ui.section.len().saturating_sub(1);
                d.picked = true;
            }
            self.reset_section_manip();
        }
        self.apply_section(window, cx);
        true
    }

    /// The manipulator base's start for a picked plane reference: a face's
    /// centre (area-weighted over its display triangles), a connector's or
    /// a plane's origin.
    fn section_home(&self, r: &Reference, f: &PlaneFrame) -> Option<DVec3> {
        match r {
            // Live (ui-snapv/25): a default (or feature) plane's base is at
            // its origin.
            Reference::MateConnector { .. } | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => Some(f.origin),
            Reference::Face(_) => self.display.bodies.iter().filter(|b| !b.hidden).find_map(|b| {
                let fi = b.face_refs.iter().position(|x| x == r)?;
                let &(first, count) = b.mesh.face_ranges.get(fi)?;
                let idx = b.mesh.indices.get(first as usize..(first + count) as usize)?;
                let p = |i: u32| b.mesh.positions.get(i as usize).map(|a| DVec3::new(a[0] as f64, a[1] as f64, a[2] as f64));
                let (mut sum, mut area) = (DVec3::ZERO, 0.0);
                for t in idx.as_chunks::<3>().0 {
                    let (a, b, c) = (p(t[0])?, p(t[1])?, p(t[2])?);
                    let w = (b - a).cross(c - a).length() * 0.5;
                    sum += (a + b + c) / 3.0 * w;
                    area += w;
                }
                (area > 0.0).then(|| sum / area)
            }),
            _ => None,
        }
    }

    /// Restore saved planes (named views).
    pub(super) fn restore_section(&mut self, saved: &[[f64; 4]], window: &mut Window, cx: &mut Context<Self>) {
        self.ui.section = saved
            .iter()
            .take(MAX_PLANES)
            .enumerate()
            .map(|(i, s)| {
                let n = DVec3::new(s[0], s[1], s[2]);
                SectionPlane { number: i + 1, ..plane(&format!("Section plane {}", i + 1), n * s[3], n) }
            })
            .collect();
        self.apply_section(window, cx);
    }

    /// The arrow of the active plane while the dialog is open: on the plane
    /// (where it passes the model's center) along its normal.
    pub(super) fn section_arrow(&self) -> Option<super::manipulators::Arrow> {
        let d = self.ui.section_dialog.as_ref()?;
        self.section_arrow_of(d.active, true)
    }

    /// Plane `i`'s arrow; the active plane's base may be slid or snapped.
    pub(super) fn section_arrow_of(&self, i: usize, active: bool) -> Option<super::manipulators::Arrow> {
        let pl = self.ui.section.get(i)?;
        let (lo, hi) = self.fit_bounds()?;
        let center = (lo + hi) * 0.5;
        let on_plane = pl.origin + pl.normal * pl.offset;
        // Where the base circle was slid to (live), else across the model's centre.
        let at = if active { self.ui.section_base.or(pl.base) } else { pl.base }.unwrap_or(center);
        // A snapped base sits on what it snapped to, off the plane too.
        let base = match &self.ui.section_snap {
            Some((q, _, _)) if active => *q,
            _ => at - pl.normal * pl.normal.dot(at - on_plane),
        };
        Some(super::manipulators::Arrow { base, dir: pl.normal, length: SECTION_ARROW_FOOT, param: SECTION_PARAM, flip: None, secondary: false, small: false, tangential: false, scale: 1.0 })
    }

    /// A drag of the section arrow: its handle end is now at `length`
    /// along the normal from the current plane position.
    pub(super) fn drag_section_arrow(&mut self, length: f64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.ui.section_dialog.as_ref().map(|d| d.active) else { return };
        if let Some(pl) = self.ui.section.get_mut(i) {
            pl.offset += length - SECTION_ARROW_FOOT;
            // Live: the plane moves in 0.1 mm (0.01 in) steps from the drag
            // start ("2.6 mm", "-8.5 mm").
            if let Some(s0) = self.ui.section_drag0 {
                let units = self.doc.read(cx).session.doc.settings.units;
                let imperial = matches!(units.length, noshape_units::LengthUnit::Inch | noshape_units::LengthUnit::Foot | noshape_units::LengthUnit::Yard);
                let step = if imperial { 0.000254 } else { 0.0001 };
                pl.offset = s0 + ((pl.offset - s0) / step).round() * step;
            }
        }
        self.ui.section_rot = None;
        self.ui.section_box = self.ui.section_drag0.is_some() || self.ui.section_box;
        self.apply_section(window, cx);
        if self.ui.section_box {
            self.open_section_box(window, cx);
        }
    }

    /// The value box's text, shown from a drag on (live): the last ring
    /// drag's angle ("15 deg"), else the distance from the arrow drag's start.
    fn section_value_text(&self, cx: &App) -> Option<String> {
        if !self.ui.section_box {
            return None;
        }
        if let Some(r) = self.ui.section_rot {
            return Some(super::section_manip::deg_text(r.deg));
        }
        let d = self.ui.section_dialog.as_ref()?;
        let pl = self.ui.section.get(d.active)?;
        let units = self.doc.read(cx).session.doc.settings.units;
        Some(noshape_units::format_quantity(noshape_units::Quantity::new(pl.offset - self.ui.section_drag0.unwrap_or(0.0), noshape_units::Dim::LENGTH), &units))
    }

    /// The value box from a drag on: a field with its value selected,
    /// following the drag (live asm/2370–2372).
    pub(super) fn open_section_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = self.section_value_text(cx) else { return };
        if let Some((input, _)) = &self.ui.section_offset_edit {
            input.update(cx, |s, cx| {
                s.set_value(text, window, cx);
                s.select_all(window, cx);
            });
            return;
        }
        self.open_section_offset_edit(text, window, cx);
    }

    /// Forget the manipulator's rotation and moved base (another plane).
    pub(super) fn reset_section_manip(&mut self) {
        self.ui.section_rot = None;
        self.ui.section_box = false;
        self.ui.section_drag0 = None;
        self.ui.section_base = None;
        self.ui.section_snap = None;
    }

    /// The planes' chips: number and name. Live (skb 10-24 assembly section, qa4-r5-s9-5): a chip is named by its
    /// plane's nearest standard direction, whatever was picked (a face, a connector: "Section plane 1 (Top)"); a
    /// turned plane has no name; Flip plane names the other side (live: "Section plane 2 (Back)").
    pub(super) fn section_chips(&self) -> Vec<(usize, String)> {
        self.ui.section.iter().map(|pl| (pl.number, if pl.label.starts_with("Section plane") { String::new() } else if pl.flipped { opposite_name(direction_name(pl.normal)).to_string() } else { direction_name(pl.normal).to_string() })).collect()
    }

    /// The open Section view panel as live's recorder reads it (ui-parity face-menu-section-view: a feature-style
    /// dialog with its Exclude / Include tabs and two selection fields).
    pub(super) fn section_dialog_state(&self) -> Option<serde_json::Value> {
        let d = self.ui.section_dialog.as_ref()?;
        let items: Vec<String> = d.items.iter().map(|b| self.display.body(b).map(|x| x.name.clone()).unwrap_or_else(|| "Part".into())).collect();
        Some(crate::section_dialog::state(&crate::section_dialog::Props { include: d.include, intersection: self.ui.section_intersection, select: None, items_active: d.items_active, planes: self.section_chips(), active: d.active, items, popup: None }))
    }

    pub(super) fn render_section_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = cx.entity();
        let d = self.ui.section_dialog.as_mut()?;
        let select = d.select.get_or_insert_with(|| crate::section_dialog::selection_select(&view, Self::on_section_action, cx)).clone();
        let include = d.include;
        select.update(cx, |s, _| s.set_items(vec![("exclude".into(), "Exclude".into()), ("include".into(), "Include".into())], if include { "include" } else { "exclude" }));
        let d = self.ui.section_dialog.as_ref()?;
        let planes = self.section_chips();
        let items = d.items.iter().map(|b| self.display.body(b).map(|x| x.name.clone()).unwrap_or_else(|| "Part".into())).collect();
        let props = crate::section_dialog::Props { include: d.include, intersection: self.ui.section_intersection, select: Some(select), items_active: d.items_active, planes, active: d.active, items, popup: d.popup };
        Some(crate::section_dialog::render(props, "ps-section", &cx.entity(), Self::on_section_action, cx))
    }

    /// The Section view dialog's buttons, tabs, fields and chips.
    pub(super) fn on_section_action(&mut self, a: crate::section_dialog::Action, w: &mut Window, cx: &mut Context<Self>) {
        use crate::section_dialog::Action;
        // A click in the dialog once a plane is picked ends the plane prompt (live section-view-include-tab-part s3).
        if !self.ui.section.is_empty() && self.message.as_ref().is_some_and(|(_, m)| m == SELECT_SECTION_PLANE) {
            self.message = None;
        }
        match a {
            Action::Accept => self.close_section_dialog(true, w, cx),
            Action::Cancel => self.end_section_dialog(false, w, cx),
            Action::Include(include) => {
                if let Some(d) = &mut self.ui.section_dialog {
                    // The select keeps the keyboard (live sec386-include s10), the fields don't.
                    d.keyboard_left = true;
                    d.include = include;
                    if !d.items.is_empty() {
                        self.ui.section_parts = Some((include, d.items.clone()));
                    }
                }
                self.apply_section(w, cx);
            }
            Action::Intersection(on) => {
                if let Some(d) = &mut self.ui.section_dialog {
                    // A tab takes no keyboard focus (live section-view-include-tab: none focused after).
                    d.keyboard_left = true;
                }
                self.ui.section_intersection = on;
                self.apply_section(w, cx);
            }
            Action::ItemsActive(items) => {
                if let Some(d) = &mut self.ui.section_dialog {
                    d.items_active = items;
                    d.keyboard_left = false;
                }
                // The field takes the keyboard from the Selection type select (live fields-section-view-include-tab-3 s5).
                w.focus(&self.focus, cx);
                cx.notify();
            }
            Action::RemovePlane(i) => {
                if i < self.ui.section.len() {
                    self.ui.section.remove(i);
                }
                self.reset_section_manip();
                if let Some(d) = &mut self.ui.section_dialog {
                    d.active = self.ui.section.len().saturating_sub(1);
                }
                self.apply_section(w, cx);
            }
            Action::RemoveItem(i) => {
                if let Some(d) = &mut self.ui.section_dialog
                    && i < d.items.len()
                {
                    d.items.remove(i);
                    self.ui.section_parts = (!d.items.is_empty()).then(|| (d.include, d.items.clone()));
                }
                self.apply_section(w, cx);
            }
            // Live ("Select default plane"): the button opens the popup; a
            // plane chosen there is added (and replaced by the next choice)
            // until ✓ commits it or ✕ takes it away again.
            Action::PlaneButton => {
                if let Some(d) = &mut self.ui.section_dialog {
                    d.popup = if d.popup.is_some() { None } else { Some(Default::default()) };
                    d.popup_plane = None;
                }
                cx.notify();
            }
            Action::PopupList => {
                if let Some(p) = self.ui.section_dialog.as_mut().and_then(|d| d.popup.as_mut()) {
                    p.list_open = !p.list_open;
                }
                cx.notify();
            }
            Action::PopupMoved(moved) => {
                if let Some(p) = self.ui.section_dialog.as_mut().and_then(|d| d.popup.as_mut()) {
                    p.moved = moved;
                }
                cx.notify();
            }
            Action::PopupPick(k) => {
                let Some(d) = &mut self.ui.section_dialog else { return };
                let normal = [DVec3::Z, DVec3::NEG_Y, DVec3::X][k.min(2)];
                let mut pl = plane(["Top", "Front", "Right"][k.min(2)], DVec3::ZERO, normal);
                pl.number = crate::section_dialog::next_plane_number(self.ui.section.iter().map(|p| p.number));
                let i = match d.popup_plane.filter(|i| *i < self.ui.section.len()) {
                    Some(i) => {
                        pl.number = self.ui.section[i].number;
                        self.ui.section[i] = pl;
                        i
                    }
                    None if self.ui.section.len() >= MAX_PLANES => {
                        self.flash_info(crate::section_dialog::MAX_PLANES_REACHED.into(), cx);
                        return;
                    }
                    None => {
                        self.ui.section.push(pl);
                        self.ui.section.len() - 1
                    }
                };
                d.popup_plane = Some(i);
                d.active = i;
                d.items_active = false;
                if let Some(p) = &mut d.popup {
                    p.list_open = false;
                }
                self.reset_section_manip();
                self.apply_section(w, cx);
            }
            Action::PopupFlip => {
                let Some(d) = &self.ui.section_dialog else { return };
                let i = d.popup_plane.unwrap_or(d.active);
                if let Some(pl) = self.ui.section.get_mut(i) {
                    pl.flipped = !pl.flipped;
                }
                self.apply_section(w, cx);
            }
            Action::PopupCommit => {
                if let Some(d) = &mut self.ui.section_dialog {
                    d.popup = None;
                    d.popup_plane = None;
                }
                cx.notify();
            }
            Action::PopupCancel => {
                let Some(d) = &mut self.ui.section_dialog else { return };
                d.popup = None;
                if let Some(i) = d.popup_plane.take().filter(|i| *i < self.ui.section.len()) {
                    self.ui.section.remove(i);
                    d.active = self.ui.section.len().saturating_sub(1);
                    self.reset_section_manip();
                }
                self.apply_section(w, cx);
            }
        }
    }

    /// The offset box beside the section arrow, drawn in the 3D frame (it
    /// follows the camera without a window redraw); [`Self::render_section_value`]
    /// is the GPUI element it reproduces.
    pub(super) fn section_value_label(&self, window: &Window, cx: &App) -> Option<noshape_render::overlay::Label> {
        // While it is typed into, the box is a GPUI field (section_value_field).
        if self.ui.section_offset_edit.is_some() {
            return None;
        }
        let (anchor, _, offset) = self.section_box_anchor(cx)?;
        let text = self.section_value_text(cx)?;
        let b = crate::overlay_labels::ValueBox { text: &text, text_size: 13.33, text_color: noshape_ui::role::text_primary().into(), background: noshape_ui::role::surface_panel().into(), border: Some(noshape_ui::role::accent_fill().into()), pad_x: f32::from(noshape_ui::field_side(3.)), offset };
        crate::overlay_labels::value_box(window, cx, &b, anchor)
    }

    /// The offset box beside the section arrow (live: e.g. "-0.91 in").
    pub(super) fn render_section_value(&self, cx: &App) -> Option<AnyElement> {
        let (_, s, off) = self.section_box_anchor(cx)?;
        let text = self.section_value_text(cx)?;
        Some(section_box(s, off).flex().items_center().justify_end().px(noshape_ui::field_side(3.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(text).into_any_element())
    }

    /// The offset box as a field (qa5 AN3; live: the arrow's value box takes
    /// a typed offset): over the drawn box a click target that opens it; then
    /// an input there. Enter or leaving it moves the plane; the click never
    /// reaches the graphics (it would pick the plane under it).
    pub(super) fn section_value_field(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, s, off) = self.section_box_anchor(cx)?;
        let text = self.section_value_text(cx)?;
        let at = section_box(s, off).occlude();
        if let Some((input, _)) = &self.ui.section_offset_edit {
            let field = gpui_kit::component::input::Input::new(input).xsmall().appearance(false).px(noshape_ui::inset(4.)).text_size(noshape_ui::text_step(13.33)).text_align(TextAlign::Right);
            return Some(
                at.id("section-offset-field")
                    .px(noshape_ui::field_side(3.))
                    // Esc typing in the box closes it (Esc is bound to Cancel only outside fields); the next Esc
                    // cancels the dialog (live asm/2373).
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "escape" {
                            cx.stop_propagation();
                            this.close_section_dialog(false, window, cx);
                        }
                    }))
                    .child(gpui_kit::base::input::input_frame(div().size_full().flex().items_center().child(field)))
                    .into_any_element(),
            );
        }
        // The drawn box takes the click.
        Some(
            at.id("section-offset-hit")
                .bg(gpui_kit::transparent_black())
                .border_color(gpui_kit::transparent_black())
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.open_section_offset_edit(text.clone(), window, cx);
                }))
                .into_any_element(),
        )
    }

    fn open_section_offset_edit(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::input::{InputEvent, InputState};
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let sub = cx.subscribe_in(&input, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let typed = st.read(cx).value().to_string();
                this.commit_section_offset(&typed, matches!(ev, InputEvent::PressEnter { .. }), window, cx);
            }
        });
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.section_offset_edit = Some((input, sub));
        cx.notify();
    }

    /// A typed offset (a bare number in the workspace unit, from the arrow
    /// drag's start) moves the active plane; text that doesn't evaluate
    /// leaves it. After Enter the box stays open with its value selected
    /// (live: "5" + Enter → "5 mm").
    fn commit_section_offset(&mut self, typed: &str, enter: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.section_offset_edit = None;
        let units = self.doc.read(cx).session.doc.settings.units;
        let vars = self.scope_variables(None, cx);
        // After a ring drag the box takes an angle (live: "33" + Enter → 33 deg).
        if let Some(r) = self.ui.section_rot {
            let text = noshape_model::quantity_text::commit_text(typed, noshape_units::Dim::ANGLE, &units, &vars);
            if let Ok(q) = noshape_units::evaluate_as(&text, noshape_units::Dim::ANGLE, &units, &vars) {
                self.set_section_rotation(super::section_manip::RingDrag { deg: q.value.to_degrees(), dragging: false, ..r }, window, cx);
            }
            self.after_section_commit(enter, window, cx);
            return;
        }
        let text = noshape_model::quantity_text::commit_text(typed, noshape_units::Dim::LENGTH, &units, &vars);
        if let Ok(q) = noshape_units::evaluate_as(&text, noshape_units::Dim::LENGTH, &units, &vars)
            && let Some(active) = self.ui.section_dialog.as_ref().map(|d| d.active)
            && let Some(pl) = self.ui.section.get_mut(active)
        {
            pl.offset = self.ui.section_drag0.unwrap_or(0.0) + q.value;
            self.apply_section(window, cx);
        }
        self.after_section_commit(enter, window, cx);
    }

    fn after_section_commit(&mut self, enter: bool, window: &mut Window, cx: &mut Context<Self>) {
        if enter {
            self.open_section_box(window, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }
}

/// The value box (live asm/2370–2371: an `os-canvas-text-edit` 75×26 with a
/// 1 px border, the value right-aligned), its corner `off` from the
/// anchor (`section_box_anchor`).
fn section_box(anchor: glam::DVec2, off: [f32; 2]) -> Div {
    noshape_ui::handle_box(div().absolute().left(px(anchor.x as f32 + off[0])).top(px(anchor.y as f32 + off[1])))
}

/// Parameter name marking the section arrow among the manipulators.
pub(super) const SECTION_PARAM: &str = "__section";

/// The default plane a normal is nearest to.
fn direction_name(n: DVec3) -> &'static str {
    let a = n.abs();
    if a.z >= a.x && a.z >= a.y {
        "Top"
    } else if a.y >= a.x {
        "Front"
    } else {
        "Right"
    }
}

/// The standard direction opposite `name` (a flipped plane's chip).
fn opposite_name(name: &str) -> &'static str {
    match name {
        "Top" => "Bottom",
        "Front" => "Back",
        _ => "Left",
    }
}

fn plane(label: &str, origin: DVec3, normal: DVec3) -> SectionPlane {
    SectionPlane { label: label.to_string(), origin, normal, offset: 0.0, flipped: false, base: None, number: 1 }
}

/// Where the section arrow's shaft starts along the normal: at its base ring (live cov-1120 R9, qa
/// FEEL-SECTION-ARROW-FOOT; a fraction of the model size left a ~20 px gap).
const SECTION_ARROW_FOOT: f64 = 1e-6;

#[cfg(test)]
mod tests {
    use super::direction_name;
    use glam::DVec3;

    /// Live: the top face of a block or a connector on it reads "(Top)".
    #[::core::prelude::v1::test]
    fn chips_are_named_by_the_nearest_default_plane() {
        assert_eq!(direction_name(DVec3::Z), "Top");
        assert_eq!(direction_name(-DVec3::Y), "Front");
        assert_eq!(direction_name(DVec3::new(0.9, 0.1, 0.3).normalize()), "Right");
    }
}
