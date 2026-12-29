//! Draft analysis (Analysis tools menu): the dialog (Mold split direction
//! with its flip arrow, Minimum draft angle, Entities to check, Show
//! undercut regions; ✓ keeps the analysis on, ✕ turns it off), the color
//! legend at the top of the graphics area, an arrow pointing to side 1 and
//! the draft angle under the cursor (Onshape).

use super::PartStudioView;
use super::analysis::{Analysis, DRAFT_SIDE1, DRAFT_SIDE2, DRAFT_STEEP, DRAFT_UNDERCUT};
use crate::theme::p;
use glam::DVec3;
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::Reference;
use noshape_render::{Drawable, Instance, LineData, LineSegment};

pub struct DraftState {
    /// Active field: 0 mold split direction, 1 entities to check.
    pub active: u8,
    pub direction: Option<Reference>,
    pub flipped: bool,
    pub angle_deg: f64,
    pub parts: Vec<Reference>,
    pub undercut: bool,
    angle_input: Entity<QuantityInput>,
    _sub: Subscription,
}

impl DraftState {
    /// Minimum draft angle's text as shown.
    pub(super) fn angle_text(&self, cx: &App) -> String {
        self.angle_input.read(cx).text().to_string()
    }

    #[cfg(test)]
    pub(crate) fn angle_input(&self) -> &Entity<QuantityInput> {
        &self.angle_input
    }
}

impl PartStudioView {
    pub(super) fn open_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Onshape's number field (quantity_field): "5" → "5 deg", "1+1" →
        // "(1+1) deg", ↑ / ↓ steps; a value that doesn't evaluate or leaves
        // 0–90 deg turns the field invalid (live).
        let units = self.doc.read(cx).session.doc.settings.units;
        let spec = QuantitySpec::quantity(noshape_units::Dim::ANGLE).range(Some(0.), Some(90f64.to_radians())).label("Minimum draft angle").text_px(12.).tall();
        let st = cx.new(|cx| {
            let mut q = QuantityInput::new("3 deg", spec, units, window, cx);
            q.set_variables(self.display.variables.clone(), cx);
            q
        });
        let sub = cx.subscribe(&st, |this: &mut Self, st, ev: &QuantityEvent, cx| {
            if !matches!(ev, QuantityEvent::Committed(_)) {
                return;
            }
            if let Some(v) = st.read(cx).value() {
                if let Some(d) = &mut this.ui.draft {
                    d.angle_deg = v.to_degrees();
                }
                this.sync_draft(cx);
            }
        });
        // A preselected plane, face or edge is the mold split direction.
        // Entities to check starts empty (live part-studio/spec-an-21, 22:
        // nothing is coloured until parts are picked) but for preselected
        // parts.
        let direction = self.selection.iter().find(|r| self.frame_of_ref(r).is_some() || matches!(r, Reference::Edge(_))).cloned();
        let parts = self.selection.iter().filter(|r| matches!(r, Reference::Body(_))).cloned().collect();
        self.ui.draft = Some(DraftState { active: if direction.is_some() { 1 } else { 0 }, direction, flipped: false, angle_deg: 3.0, parts, undercut: true, angle_input: st, _sub: sub });
        self.sync_draft(cx);
    }

    /// The pull direction: the plane / face normal or the edge's direction.
    fn draft_pull(&self, d: &DraftState) -> Option<DVec3> {
        let r = d.direction.as_ref()?;
        let dir = match self.frame_of_ref(r) {
            Some(f) => f.normal,
            None => self.linear_edge_direction(r)?,
        };
        Some(if d.flipped { -dir } else { dir })
    }

    /// Show the dialog's settings on the parts.
    pub(super) fn sync_draft(&mut self, cx: &mut Context<Self>) {
        // Nothing is coloured until parts are picked (live spec-an-22).
        let analysis = self.ui.draft.as_ref().filter(|d| !d.parts.is_empty()).and_then(|d| {
            let pull = self.draft_pull(d)?;
            let parts = d.parts.iter().filter_map(|r| if let Reference::Body(b) = r { Some(b.clone()) } else { None }).collect();
            Some(Analysis::Draft { pull: pull.to_array(), angle_deg: d.angle_deg, undercut: d.undercut, parts })
        });
        self.ui.analysis = analysis;
        self.rebuild_scene(cx);
    }

    pub(super) fn draft_pick(&mut self, r: &Reference, cx: &mut Context<Self>) {
        let body = self.display.bodies.iter().find(|b| b.face_refs.contains(r) || b.edge_refs.contains(r) || b.vertex_refs.contains(r)).map(|b| Reference::Body(b.id.clone()));
        let usable = self.frame_of_ref(r).is_some() || self.linear_edge_direction(r).is_some();
        let Some(d) = &mut self.ui.draft else { return };
        match d.active {
            0 if usable => {
                d.direction = Some(r.clone());
                d.active = 1;
            }
            0 => return self.flash_info("Select a plane, a planar face or a straight edge".into(), cx),
            _ => {
                let Some(b) = body.or_else(|| matches!(r, Reference::Body(_)).then(|| r.clone())) else { return self.flash_info("Select parts".into(), cx) };
                match d.parts.iter().position(|x| *x == b) {
                    Some(i) => {
                        d.parts.remove(i);
                    }
                    None => d.parts.push(b),
                }
            }
        }
        self.sync_draft(cx);
    }

    /// The legend at the top of the graphics area.
    pub(super) fn render_draft_legend(&self) -> Option<AnyElement> {
        if !matches!(self.ui.analysis, Some(Analysis::Draft { .. })) {
            return None;
        }
        let pal = p();
        let swatch = |c: [u8; 4], label: &'static str| {
            h_flex().gap(noshape_ui::room(7.)).child(div().w(noshape_ui::length::slot_lg()).h(noshape_ui::xs(20.)).bg(gpui_kit::Rgba { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a: 1.0 })).child(div().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(label))
        };
        Some(
            div()
                .absolute()
                .top(noshape_ui::spaced(8.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(h_flex().gap(noshape_ui::between(28.)).child(swatch(DRAFT_STEEP, "Steep")).child(swatch(DRAFT_UNDERCUT, "Undercut")).child(swatch(DRAFT_SIDE1, "Side 1")).child(swatch(DRAFT_SIDE2, "Side 2")))
                .into_any_element(),
        )
    }

    /// The draft angle of the face under the cursor, beside the cursor.
    pub(super) fn render_draft_hover(&self, cx: &App) -> Option<AnyElement> {
        let Some(Analysis::Draft { pull, .. }) = &self.ui.analysis else { return None };
        let at = self.ui.pointer?;
        let vp = self.viewport.read(cx);
        let (o, dir) = vp.ray(at);
        let hit = noshape_model::interaction::entities_along_ray(&self.display, o, dir, 0.0, &|_| false, 1).into_iter().next()?;
        let point = o + dir.normalize() * hit.depth;
        // Normal of the nearest vertex of that face.
        let n = self.display.bodies.iter().find_map(|b| {
            let fi = b.face_refs.iter().position(|x| *x == hit.reference)?;
            let &(first, count) = b.mesh.face_ranges.get(fi)?;
            let idx = b.mesh.indices.get(first as usize..(first + count) as usize)?;
            let p3 = |v: [f32; 3]| DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64);
            let best = idx.iter().min_by(|a, b2| p3(b.mesh.positions[**a as usize]).distance(point).total_cmp(&p3(b.mesh.positions[**b2 as usize]).distance(point)))?;
            Some(p3(b.mesh.normals[*best as usize]).normalize_or_zero())
        })?;
        let angle = n.dot(DVec3::from_array(*pull).normalize_or(DVec3::Z)).clamp(-1.0, 1.0).asin().to_degrees();
        let pal = p();
        Some(
            div()
                .absolute()
                .left(px(at.x as f32 + 14.))
                .top(px(at.y as f32 + 14.))
                .px(noshape_ui::spaced(4.))
                .py(noshape_ui::spaced(1.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_picked())
                .text_size(noshape_ui::text_step(12.))
                .text_color(pal.text)
                .map(noshape_ui::pointer_note)
                .child(format!("{}°", noshape_units::to_fixed(angle, 2)))
                .into_any_element(),
        )
    }

    /// The arrow pointing to side 1, beside the checked parts.
    pub(super) fn draft_arrow(&self) -> Vec<Instance> {
        let Some(d) = self.ui.draft.as_ref() else { return Vec::new() };
        let Some(pull) = self.draft_pull(d) else { return Vec::new() };
        let Some((lo, hi)) = self.fit_bounds() else { return Vec::new() };
        let (c, size) = ((lo + hi) * 0.5, (hi - lo).length());
        let start = c + pull * size * 0.55;
        let tip = start + pull * size * 0.25;
        let side = pull.any_orthonormal_vector() * size * 0.04;
        let f = |v: DVec3| [v.x as f32, v.y as f32, v.z as f32];
        let mut lines = LineData::default();
        let ink = crate::theme::view().handle.pull.outline.rgba8();
        lines.push_polyline(&[f(start), f(tip)], ink, 0, 2.0, LineSegment::ON_TOP);
        lines.push_polyline(&[f(tip - pull * size * 0.06 + side), f(tip), f(tip - pull * size * 0.06 - side), f(tip - pull * size * 0.06 + side)], ink, 0, 2.0, LineSegment::ON_TOP);
        vec![Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(35)]
    }

    /// The dialog body.
    pub(super) fn render_draft_body(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.draft.as_ref()?;
        let pal = p();
        let labeler = self.labeler(cx);
        let field = |idx: u8, caption: &'static str, refs: Vec<Reference>, cx: &mut Context<Self>| {
            let active = d.active == idx;
            let empty = refs.is_empty();
            let rows: Vec<AnyElement> = refs
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let r2 = r.clone();
                    let id = SharedString::from(format!("dr-{idx}-{i}"));
                    let cross = div().id(SharedString::from(format!("dr-{idx}-x-{i}"))).cursor_pointer();
                    let (row, cross) = if noshape_ui::floating() {
                        (crate::os_ui::query_row(id, labeler(r)), crate::os_ui::query_x(cross))
                    } else {
                        let mark = crate::ui::glyph("ui-clear", 9., crate::theme::p().icon_tertiary);
                        let row = h_flex().id(id).group("drrow").h(noshape_ui::sm(23.)).px(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).child(div().flex_1().truncate().child(labeler(r)));
                        (row, cross.opacity(0.).group_hover("drrow", |d| d.opacity(1.)).child(mark))
                    };
                    row
                        .child(
                            cross
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(d) = &mut this.ui.draft {
                                        if d.direction.as_ref() == Some(&r2) {
                                            d.direction = None;
                                        }
                                        d.parts.retain(|x| *x != r2);
                                    }
                                    this.sync_draft(cx);
                                })),
                        )
                        .into_any_element()
                })
                .collect();
            let click = cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.ui.draft {
                    d.active = idx;
                }
                this.refresh_scene(false, cx);
                cx.notify();
            });
            if noshape_ui::floating() {
                return crate::os_ui::query_box(SharedString::from(format!("dr-field-{idx}")), caption, active, rows).flex_1().min_w_0().on_click(click);
            }
            v_flex()
                .id(SharedString::from(format!("dr-field-{idx}")))
                .flex_1()
                .min_h(noshape_ui::md(28.))
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .border_color(if active { pal.accent } else { noshape_ui::role::border_subtle() })
                .bg(if active { crate::theme::p().query_active } else { noshape_ui::role::surface_panel() })
                .cursor_pointer()
                .child(div().px(noshape_ui::spaced(6.)).when(empty, |d| d.py(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.))).when(!empty, |d| d.pt(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(10.))).text_color(pal.text_muted).child(caption))
                .children(rows)
                .on_click(click)
        };
        let direction: Vec<Reference> = d.direction.iter().cloned().collect();
        let flipped = d.flipped;
        Some(
            v_flex()
                .p(noshape_ui::spaced(4.))
                .joined()
                .gap(noshape_ui::between(6.))
                .map(|d| if noshape_ui::floating() { noshape_ui::pane_form(d).px(px(0.)).pb(px(0.)) } else { d })
                .child(
                    h_flex()
                        .gap(noshape_ui::room(3.5))
                        .child(field(0, "Mold split direction", direction, cx))
                        .child(
                            div()
                                .id("dr-flip")
                                .cursor_pointer()
                                .rounded(noshape_ui::corner(2.))
                                .when(flipped, |d| d.bg(noshape_ui::role::accent_soft()))
                                .map(|d| noshape_ui::beside_picks(noshape_ui::pane_flip(d, flipped)))
                                .child(crate::assets::icon("flip-direction-opposite", 20., cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(d) = &mut this.ui.draft {
                                        d.flipped = !d.flipped;
                                    }
                                    this.sync_draft(cx);
                                })),
                        ),
                )
                .child(h_flex().map(noshape_ui::named_row).h(noshape_ui::pane_row(26.)).gap(noshape_ui::room(7.)).text_size(noshape_ui::pane_text(12.)).child(div().ml(noshape_ui::text_inset()).flex_none().text_color(pal.text_muted).child("Minimum draft angle")).child(div().flex_1().child(d.angle_input.clone())))
                .child(field(1, "Entities to check", d.parts.clone(), cx))
                .child(super::analysis_tools::panel_check("dr-undercut", "Show undercut regions", d.undercut, cx.listener(|this, v: &bool, _, cx| {
                    if let Some(d) = &mut this.ui.draft {
                        d.undercut = *v;
                    }
                    this.sync_draft(cx);
                }), cx))
                .into_any_element(),
        )
    }
}
