//! Flatten surfaces (Analysis tools menu): the dialog (Faces to flatten,
//! Rip edges, display options, Origin, Flattened position, offset and
//! angle, export controls, Flatten), and the flat sheet drawn below the
//! faces (green; facets, edges, checkerboard and distortion on demand).
//! Results show after Flatten is pressed (Onshape).

use super::PartStudioView;
use crate::theme::p;
use glam::{DVec2, DVec3};
use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
use crate::os_menu::OsMenuItem;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::flatten::Flattened;
use noshape_model::reference::Reference;
use noshape_render::{Drawable, Instance, LineData};
use std::sync::Arc;

/// Export formats offered by "Show export controls".
pub const EXPORT_FORMATS: [&str; 4] = ["PARASOLID", "STL", "DXF", "SVG"];

pub struct FlattenState {
    /// Active field: 0 faces, 1 rip edges, 2 origin, 3 flattened position.
    pub active: u8,
    pub faces: Vec<Reference>,
    pub rips: Vec<Reference>,
    pub origin: Option<Reference>,
    pub position: Option<Reference>,
    pub show_facets: bool,
    pub show_edges: bool,
    pub show_checker: bool,
    pub checker_scale: f64,
    pub show_distortion: bool,
    pub distortion_scale: f64,
    pub show_flattened: bool,
    pub offset: f64,
    pub angle_deg: f64,
    pub show_export: bool,
    pub format: usize,
    pub inner_edges: bool,
    pub result: Option<Arc<Flattened>>,
    /// Uploaded drawables for the current result and options.
    pub drawn: Vec<Instance>,
    inputs: Vec<(Entity<QuantityInput>, Subscription)>,
}

impl PartStudioView {
    pub(super) fn open_flatten(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let unit = units.length.symbol();
        type Setter = fn(&mut FlattenState, f64);
        // Onshape's number fields (quantity_field): the scales are plain
        // positive numbers, the offset a length, the angle an angle; values
        // arrive in SI (metres, radians).
        let scale = QuantitySpec::quantity(noshape_units::Dim::UNITLESS).range(Some(1e-9), None);
        let defaults: [(String, QuantitySpec, Setter); 4] = [
            ("10".into(), scale.clone().label("Checkerboard scale"), |s, v| s.checker_scale = v),
            ("1".into(), scale.label("Distortion scale"), |s, v| s.distortion_scale = v),
            (format!("0 {unit}"), QuantitySpec::quantity(noshape_units::Dim::LENGTH).label("Offset"), |s, v| s.offset = v),
            ("0 deg".into(), QuantitySpec::quantity(noshape_units::Dim::ANGLE).label("Angle"), |s, v| s.angle_deg = v.to_degrees()),
        ];
        let mut inputs = Vec::new();
        for (text, spec, set) in defaults {
            let vars = self.display.variables.clone();
            let st = cx.new(|cx| {
                let mut q = QuantityInput::new(text, spec.tall(), units, window, cx);
                q.set_variables(vars, cx);
                q
            });
            let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &QuantityEvent, cx| {
                if !matches!(ev, QuantityEvent::Committed(_)) {
                    return;
                }
                let Some(v) = st.read(cx).value() else { return };
                if let Some(s) = &mut this.ui.flatten {
                    set(s, v);
                }
                this.redraw_flatten(cx);
            });
            inputs.push((st, sub));
        }
        self.ui.flatten = Some(FlattenState {
            active: 0,
            faces: self.selection.iter().filter(|r| matches!(r, Reference::Face(_))).cloned().collect(),
            rips: Vec::new(),
            origin: None,
            position: None,
            show_facets: false,
            show_edges: true,
            show_checker: false,
            checker_scale: 10.0,
            show_distortion: false,
            distortion_scale: 1.0,
            show_flattened: true,
            offset: 0.0,
            angle_deg: 0.0,
            show_export: false,
            format: 0,
            inner_edges: false,
            result: None,
            drawn: Vec::new(),
            inputs,
        });
    }

    /// A pick while Flatten surfaces is open fills its active field.
    pub(super) fn flatten_pick(&mut self, r: &Reference, cx: &mut Context<Self>) {
        let Some(s) = &mut self.ui.flatten else { return };
        let ok = match s.active {
            0 if matches!(r, Reference::Face(_)) => {
                toggle(&mut s.faces, r);
                true
            }
            1 if matches!(r, Reference::Edge(_)) => {
                toggle(&mut s.rips, r);
                true
            }
            2 if matches!(r, Reference::Vertex(_)) => {
                s.origin = (s.origin.as_ref() != Some(r)).then(|| r.clone());
                true
            }
            3 if matches!(r, Reference::MateConnector { .. }) => {
                s.position = (s.position.as_ref() != Some(r)).then(|| r.clone());
                true
            }
            _ => false,
        };
        if !ok {
            let msg = ["Select faces", "Select edges", "Select a vertex", "Select a mate connector"][s.active.min(3) as usize];
            self.flash_info(msg.into(), cx);
        }
        self.redraw_flatten(cx);
    }

    /// The Flatten button: compute the sheet.
    fn run_flatten(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.ui.flatten else { return };
        let (faces, rips) = (s.faces.clone(), s.rips.clone());
        if faces.is_empty() {
            self.flash_info("Select faces to flatten".into(), cx);
            return;
        }
        let flat = noshape_model::flatten::flatten_faces(&self.display.bodies, &faces, &rips, self.context.as_deref());
        if let Some(s) = &mut self.ui.flatten {
            s.result = Some(Arc::new(flat));
        }
        self.redraw_flatten(cx);
    }

    fn placed_sheet(&self, s: &FlattenState, f: &Flattened) -> Vec<DVec3> {
        let connector = s.position.as_ref().and_then(|r| self.display.connectors.iter().find(|c| c.reference == *r)).map(|c| (c.origin, c.x, c.z));
        let origin_vertex = s.origin.as_ref().and_then(|r| self.vertex_position(r));
        noshape_model::flatten::placed_sheet(f, &noshape_model::flatten::SheetPlacement { connector, angle: s.angle_deg.to_radians(), offset: s.offset, origin_vertex })
    }

    pub(super) fn vertex_position(&self, r: &Reference) -> Option<DVec3> {
        self.display.bodies.iter().find_map(|b| b.vertex_refs.iter().position(|x| x == r).and_then(|i| b.mesh.vertices.get(i)).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)))
    }

    /// Rebuild the drawables for the current result and options.
    pub(super) fn redraw_flatten(&mut self, cx: &mut Context<Self>) {
        let drawn = match self.ui.flatten.as_ref() {
            Some(s) => match s.result.clone() {
                Some(f) => self.flatten_instances(s, &f),
                None => Vec::new(),
            },
            None => Vec::new(),
        };
        if let Some(s) = &mut self.ui.flatten {
            s.drawn = drawn;
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    fn flatten_instances(&self, s: &FlattenState, f: &Flattened) -> Vec<Instance> {
        let up = self.gpu.uploader();
        let placed = self.placed_sheet(s, f);
        let size = f.positions.iter().map(|p| p.distance(f.centroid)).fold(0.0, f64::max).max(1e-9);
        let f32v = |p: DVec3| [p.x as f32, p.y as f32, p.z as f32];
        // Checkerboard squares in flat coordinates: higher scales, smaller squares.
        let extent = f.flat.iter().fold(DVec2::ZERO, |m, q| m.max(q.abs())).max_element().max(1e-9);
        let checker = |q: DVec2| {
            let k = s.checker_scale.max(1.0) / (4.0 * extent);
            ((q.x * k).floor() as i64 + (q.y * k).floor() as i64).rem_euclid(2) == 0
        };
        let rgba = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
        let mix = |a: u32, b: u32, t: f64| {
            let ch = |c: u32, s: u32| ((c >> s) & 0xff) as f64;
            let m = |s: u32| (ch(a, s) * (1.0 - t) + ch(b, s) * t).round() as u32;
            (m(16) << 16) | (m(8) << 8) | m(0)
        };
        let look = &noshape_ui::t().part_studio;
        let sheet_colors: Vec<[u8; 4]> = (0..f.positions.len())
            .map(|i| {
                let mut c = look.sheet.hex();
                if s.show_checker {
                    c = if checker(f.flat[i]) { look.checker_dark } else { look.checker_light }.hex();
                }
                if s.show_distortion {
                    let e = (f.strain[i] * 10.0 * s.distortion_scale).clamp(-1.0, 1.0);
                    c = mix(c, if e < 0.0 { look.compression } else { look.tension }.hex(), e.abs());
                }
                rgba(c)
            })
            .collect();
        // The sheet's own plane (Top, or the mate connector's XY plane).
        let flat_normal = match f.indices.get(..3) {
            Some(&[a, b, c]) => (placed[b as usize] - placed[a as usize]).cross(placed[c as usize] - placed[a as usize]).try_normalize().unwrap_or(DVec3::Z),
            _ => DVec3::Z,
        };
        let normals = vec![f32v(flat_normal); f.positions.len()];
        let mut out = Vec::new();
        if s.show_flattened {
            let pos: Vec<[f32; 3]> = placed.iter().map(|p| f32v(*p)).collect();
            let mesh = up.upload_mesh_colored(&pos, &normals, &vec![0; pos.len()], &sheet_colors, &f.indices);
            // Translucent (Onshape's light green patch).
            out.push(Instance::new(Drawable::Mesh(mesh)).per_primitive_color().with_color([1.0, 1.0, 1.0, 0.7]).unpickable().ignore_clip().layer(6));
        }
        // The checkerboard on the original faces too (just off the surface).
        if s.show_checker {
            let lift = size * 1e-4;
            // Vertex normals from the triangles (the sheet keeps the faces' winding).
            let mut vn = vec![DVec3::ZERO; f.positions.len()];
            for t in f.indices.as_chunks::<3>().0 {
                let [a, b, c] = t.map(|i| i as usize);
                let n = (f.positions[b] - f.positions[a]).cross(f.positions[c] - f.positions[a]);
                for i in [a, b, c] {
                    vn[i] += n;
                }
            }
            let pos: Vec<[f32; 3]> = f.positions.iter().zip(&vn).map(|(p, n)| f32v(*p + n.normalize_or_zero() * lift)).collect();
            let colors: Vec<[u8; 4]> = f.flat.iter().map(|q| rgba(if checker(*q) { look.checker_dark } else { look.checker_light }.hex())).collect();
            let normals3: Vec<[f32; 3]> = vn.iter().map(|n| f32v(n.normalize_or_zero())).collect();
            let mesh = up.upload_mesh_colored(&pos, &normals3, &vec![0; pos.len()], &colors, &f.indices);
            out.push(Instance::new(Drawable::Mesh(mesh)).per_primitive_color().with_color([1.0, 1.0, 1.0, 1.0]).unpickable().layer(7));
        }
        let mut lines = LineData::default();
        // The flat pattern lies beside the part, on the background.
        let (outline, facet) = if noshape_scene::view_look::new_look() {
            (crate::theme::view().edge.unshaded.rgb8(), crate::theme::view().sketch.inactive.rgb8())
        } else {
            ([30, 30, 30, 255], [70, 70, 70, 255])
        };
        if s.show_facets {
            for t in f.indices.as_chunks::<3>().0 {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    if s.show_flattened {
                        lines.push_polyline(&[f32v(placed[a as usize]), f32v(placed[b as usize])], facet, 0, 0.5, 0);
                    }
                    lines.push_polyline(&[f32v(f.positions[a as usize]), f32v(f.positions[b as usize])], facet, 0, 0.5, 0);
                }
            }
        } else if s.show_edges && s.show_flattened {
            for [a, b] in f.outline(true) {
                lines.push_polyline(&[f32v(placed[a as usize]), f32v(placed[b as usize])], outline, 0, 1.0, 0);
            }
        }
        if !lines.segments.is_empty() {
            out.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(8));
        }
        out
    }

    fn export_flattened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &self.ui.flatten else { return };
        let Some(f) = s.result.clone() else { return self.flash_info("Press Flatten first".into(), cx) };
        let format = EXPORT_FORMATS[s.format];
        if format == "PARASOLID" {
            // A planar sheet where the flat pattern is drawn, one face per
            // flattened face with "Export inner edges".
            let sheet = match flat_sheet(&f, &self.placed_sheet(s, &f), s.inner_edges) {
                Ok(sh) => sh,
                Err(e) => return self.flash_info(format!("Export failed: {e}"), cx),
            };
            let view = cx.entity();
            crate::file_dialogs::request_save_path("Export flattened surface", "Flattened.x_t".to_string(), "x_t", window, cx, move |path, cx| {
                if let Err(e) = noshape_kernel::write_parasolid(&path, &[sheet], noshape_kernel::LengthUnit::Meter, false) {
                    view.update(cx, |this, cx| this.flash_info(format!("Export failed: {e}"), cx));
                }
            });
            return;
        }
        let text = match format {
            "STL" => f.to_stl(&self.placed_sheet(s, &f)),
            "DXF" => f.to_dxf(s.inner_edges),
            _ => f.to_svg(s.inner_edges),
        };
        let ext = match format {
            "STL" => "stl",
            "DXF" => "dxf",
            _ => "svg",
        };
        let view = cx.entity();
        crate::file_dialogs::request_save_path("Export flattened surface", format!("Flattened.{ext}"), ext, window, cx, move |path, cx| {
            if let Err(e) = std::fs::write(&path, text) {
                view.update(cx, |this, cx| this.flash_info(format!("Export failed: {e}"), cx));
            }
        });
    }

    /// The Flatten surfaces dialog body.
    pub(super) fn render_flatten_body(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.ui.flatten.as_ref()?;
        let pal = p();
        let labeler = self.labeler(cx);
        let field = |idx: u8, caption: &'static str, refs: Vec<Reference>, cx: &mut Context<Self>| {
            let active = s.active == idx;
            let empty = refs.is_empty();
            let rows: Vec<AnyElement> = refs
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let r2 = r.clone();
                    let id = SharedString::from(format!("fl-{idx}-{i}"));
                    let cross = div().id(SharedString::from(format!("fl-{idx}-x-{i}"))).cursor_pointer();
                    let (row, cross) = if noshape_ui::floating() {
                        (crate::os_ui::query_row(id, labeler(r)), crate::os_ui::query_x(cross))
                    } else {
                        let mark = crate::ui::glyph("ui-clear", 9., crate::theme::p().icon_tertiary);
                        let row = h_flex().id(id).group("flrow").h(noshape_ui::sm(23.)).px(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).child(div().flex_1().truncate().child(labeler(r)));
                        (row, cross.opacity(0.).group_hover("flrow", |d| d.opacity(1.)).child(mark))
                    };
                    row
                        .child(
                            cross
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(s) = &mut this.ui.flatten {
                                        s.faces.retain(|x| *x != r2);
                                        s.rips.retain(|x| *x != r2);
                                        if s.origin.as_ref() == Some(&r2) {
                                            s.origin = None;
                                        }
                                        if s.position.as_ref() == Some(&r2) {
                                            s.position = None;
                                        }
                                    }
                                    this.redraw_flatten(cx);
                                })),
                        )
                        .into_any_element()
                })
                .collect();
            let click = cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(s) = &mut this.ui.flatten {
                    s.active = idx;
                }
                this.refresh_scene(false, cx);
                cx.notify();
            });
            if noshape_ui::floating() {
                return crate::os_ui::query_box(SharedString::from(format!("fl-field-{idx}")), caption, active, rows).flex_1().min_w_0().on_click(click);
            }
            v_flex()
                .id(SharedString::from(format!("fl-field-{idx}")))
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
        // Live (analysis/70): both fields have the "Create selection" button.
        let cs_button = |idx: u8, cx: &mut Context<Self>| {
            div()
                .id(SharedString::from(format!("fl-cs-{idx}")))
                .size(noshape_ui::item_height(26.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_band()))))
                .map(|d| noshape_ui::pane_flip(d, false))
                .child(crate::assets::icon("create-selection", 20., cx))
                .tooltip(crate::ui::tooltip("Create selection"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(s) = &mut this.ui.flatten {
                        s.active = idx;
                    }
                    this.open_create_selection_for_flatten(idx, cx);
                }))
        };
        let check = |id: &'static str, label: &'static str, on: bool, set: fn(&mut FlattenState, bool), cx: &mut Context<Self>| {
            let click = cx.listener(move |this, v: &bool, _, cx| {
                if let Some(s) = &mut this.ui.flatten {
                    set(s, *v);
                }
                this.redraw_flatten(cx);
            });
            super::analysis_tools::panel_box(id, label, on, click)
        };
        let number = |label: &'static str, st: &Entity<QuantityInput>| h_flex().h(noshape_ui::pane_row(26.)).gap(noshape_ui::room(7.)).text_size(noshape_ui::pane_text(12.)).child(div().flex_none().text_color(pal.text_muted).child(label)).child(div().flex_1().child(st.clone()));
        let inputs: Vec<Entity<QuantityInput>> = s.inputs.iter().map(|(st, _)| st.clone()).collect();
        let (faces, rips) = (s.faces.clone(), s.rips.clone());
        let origin: Vec<Reference> = s.origin.iter().cloned().collect();
        let position: Vec<Reference> = s.position.iter().cloned().collect();
        let (facets, edges, checker, distortion, flattened, export, format, inner) = (s.show_facets, s.show_edges, s.show_checker, s.show_distortion, s.show_flattened, s.show_export, s.format, s.inner_edges);
        let view = cx.entity();
        let mut body = v_flex()
            .p(noshape_ui::spaced(4.))
            .gap(noshape_ui::between(6.))
            .map(|d| if noshape_ui::floating() { noshape_ui::pane_form(d).px(px(0.)).pb(px(0.)) } else { d })
            .child(h_flex().gap(noshape_ui::room(3.5)).items_start().child(field(0, "Faces to flatten", faces, cx)).child(cs_button(0, cx)))
            .child(h_flex().gap(noshape_ui::room(3.5)).items_start().child(field(1, "Rip edges", rips, cx)).child(cs_button(1, cx)))
            .child(check("fl-facets", "Show facets", facets, |s, v| s.show_facets = v, cx))
            .child(check("fl-edges", "Show edges", edges, |s, v| s.show_edges = v, cx))
            .child(check("fl-checker", "Show checkerboard", checker, |s, v| s.show_checker = v, cx));
        if checker {
            body = body.child(number("Checkerboard scale", &inputs[0]));
        }
        body = body.child(check("fl-distortion", "Show distortion", distortion, |s, v| s.show_distortion = v, cx));
        if distortion {
            body = body.child(number("Distortion scale", &inputs[1]));
        }
        body = body
            .child(check("fl-flattened", "Show flattened", flattened, |s, v| s.show_flattened = v, cx))
            .child(field(2, "Origin", origin, cx))
            .child(field(3, "Flattened position (mate connector)", position, cx))
            .child(number("Flattened offset", &inputs[2]))
            .child(number("Flattened angle", &inputs[3]))
            .child(check("fl-export", "Show export controls", export, |s, v| s.show_export = v, cx));
        if export {
            let v = view.clone();
            body = body
                .child(
                    h_flex().h(noshape_ui::pane_row(26.)).gap(noshape_ui::room(7.)).text_size(noshape_ui::pane_text(12.)).child(div().flex_none().text_color(pal.text_muted).child("Export format")).child(div().flex_1().child(crate::os_ui::choice_button(Button::new("fl-format").ghost().xsmall().w_full().child(h_flex().w_full().child(div().flex_1().child(EXPORT_FORMATS[format])).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()))).map(noshape_ui::choice_value).map(noshape_ui::line_box), move |mut m, _, _| {
                        for (i, name) in EXPORT_FORMATS.iter().enumerate() {
                            let v = v.clone();
                            m = m.item(OsMenuItem::new(*name).checked(i == format).on_click(move |_, _, cx| {
                                v.update(cx, |this, cx| {
                                    if let Some(s) = &mut this.ui.flatten {
                                        s.format = i;
                                    }
                                    cx.notify();
                                })
                            }));
                        }
                        m
                    }))),
                )
                .child(check("fl-inner", "Export inner edges", inner, |s, v| s.inner_edges = v, cx));
        }
        // [Flatten] (and [Export] with the export controls).
        body = body.child(
            h_flex()
                .pt(noshape_ui::spaced(2.))
                .joined()
                .gap(noshape_ui::room(7.))
                .child(Button::new("fl-run").label("Flatten").map(noshape_ui::outlined).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.run_flatten(cx))))
                .when(export, |d| d.child(Button::new("fl-export-btn").label("Export").map(noshape_ui::outlined).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.export_flattened(window, cx))))),
        );
        Some(body.into_any_element())
    }
}

/// The flat pattern as a planar sheet body at `placed` (one point per
/// vertex): each patch's longest loop bounds it, the others are holes.
fn flat_sheet(f: &Flattened, placed: &[DVec3], inner: bool) -> anyhow::Result<noshape_kernel::Shape> {
    noshape_model::flatten::flat_sheet(f, placed, inner).map_err(anyhow::Error::msg)
}

fn toggle(list: &mut Vec<Reference>, r: &Reference) {
    match list.iter().position(|x| x == r) {
        Some(i) => {
            list.remove(i);
        }
        None => list.push(r.clone()),
    }
}
