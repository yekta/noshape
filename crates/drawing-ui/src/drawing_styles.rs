//! Drawing editor: the Styles panel (right strip "Styles"; live
//! drawing/474–477, dom/drawing-styles-*): with nothing selected a blue
//! hint; with dimensions selected Font, Text height, Color, Arrowhead +
//! type, Text justification, Text alignment, Text gap, Break dimension and
//! Show dimension line; with annotations Font, Text height, Color and
//! Arrowhead; with hatch regions Hatch pattern (group, pattern), Scale,
//! Angle and Color. Inherited values read "(Drawing)"; "Revert to drawing
//! properties" clears the selection's own styles.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use noshape_model::drawing::sheet::{ArrowType, FONT_FAMILIES, TextFont};
use gpui_kit::prelude::FluentBuilder as _;
use noshape_model::drawing::sheet_sketch::HatchRegion;
use noshape_model::drawing::{AnnStyle, Annotation, AnnotationKind, TextJustify};

type Edit = std::rc::Rc<dyn Fn(&mut Annotation)>;
type HatchEdit = std::rc::Rc<dyn Fn(&mut HatchRegion)>;

impl DrawingEditor {
    fn styled_selection(&self) -> Vec<Annotation> {
        let sheet = self.current_sheet();
        self.selection.iter().filter_map(|s| if let Sel::Annotation(id) = s { sheet.annotations.iter().find(|a| a.id == *id).cloned() } else { None }).collect()
    }

    /// A Styles panel spinbox for a dimension length `k` (0 Text gap, 1
    /// Geometry gap, 2 Extension past line): type a value (Enter / leaving
    /// sets it) or step it; `set` stores it in the selection's own style.
    fn style_spin(&mut self, k: usize, ann: u64, value_mm: f64, set: fn(&mut AnnStyle, f64), window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let u = noshape_model::drawing::format::length_units(&self.drawing, &noshape_model::drawing::DimFormat::default());
        let digits = if self.drawing.units_mm { 2 } else { 4 };
        let text = noshape_model::drawing::format::format_number(value_mm / 1000.0 / u.meters(), Some(digits), 4);
        if !self.styles_gap[k].as_ref().is_some_and(|(id, _, _)| *id == ann) {
            let mut set_text = text.clone();
            let stx = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
            let meters = u.meters();
            let sub = cx.subscribe_in(&stx, window, move |this: &mut Self, stx, ev: &InputEvent, _, cx| {
                // Enter or leaving sets the value; the field keeps the focus after Enter and Esc there changes nothing
                // (live's Wt spinboxes, behaviours "qa5 ADV4"; live drw-styles-dimension s29-30 keeps the selection).
                if !matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    return;
                }
                let typed = stx.read(cx).value().trim().to_string();
                if typed == set_text {
                    return;
                }
                set_text = typed.clone();
                if let Ok(v) = typed.parse::<f64>() {
                    let mm = (v * meters * 1000.0).max(0.0);
                    this.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| set(a.style.get_or_insert_with(Default::default), mm)), cx);
                }
            });
            self.styles_gap[k] = Some((ann, stx, sub));
        }
        let input = self.styles_gap[k].as_ref().map(|g| g.1.clone());
        let step = if self.drawing.units_mm { 0.25 } else { 0.254 };
        let ink = noshape_ui::role::text_primary();
        let stepper = |id: (&'static str, usize), glyph: &'static str, d: f64, cx: &mut Context<Self>| {
            let cell = div().id(id);
            if noshape_ui::floating() {
                noshape_ui::field_arrow(cell, crate::os_ui::glyph(crate::drawing_drawprops::select_caret(d > 0.), 8., noshape_ui::role::drawing_list_caret()))
            } else {
                cell.h(noshape_ui::text_line(11.)).w(noshape_ui::text_width(14.)).flex().items_center().justify_center().cursor_pointer().text_size(noshape_ui::picture_text(8.)).text_color(ink).child(glyph)
            }
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let next = (value_mm + d).max(0.0);
                this.styles_gap[k] = None;
                this.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| set(a.style.get_or_insert_with(Default::default), next)), cx);
            }))
        };
        let floating = noshape_ui::floating();
        let arrows = [stepper(("st-up", k), "▲", step, cx), stepper(("st-down", k), "▼", -step, cx)];
        let field = h_flex()
            .map(|d| if floating { d.w_full() } else { d.w(noshape_ui::text_width(200.)) })
            .h(noshape_ui::md(26.))
            .border_b_1()
            .border_color(noshape_ui::role::border_divider())
            .map(noshape_ui::input_box)
            .children(input.map(|g| crate::ui_script::mark(div(), move || format!("field:{}", ["Text gap", "Geometry gap", "Extension past line"][k.min(2)])).flex_1().child(Input::new(&g).appearance(false).small())));
        if floating {
            // The arrows stand over the field's right end, which nothing is typed in.
            return div().w_full().relative().child(field.pr(noshape_ui::field_arrows_room())).child(noshape_ui::field_arrows(arrows)).into_any_element();
        }
        field
            .child(v_flex().children(arrows))
            .into_any_element()
    }

    /// Apply `f` to every selected annotation (one undo step).
    fn edit_styles(&mut self, f: Edit, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Annotation(id) = s { Some(*id) } else { None }).collect();
        self.edit_sheet("Style", cx, |s| {
            for a in s.annotations.iter_mut().filter(|a| ids.contains(&a.id)) {
                f(a);
                if a.style.as_ref().is_some_and(|st| st.is_empty()) {
                    a.style = None;
                }
            }
        });
    }

    /// Apply `f` to every selected hatch region (one undo step).
    fn edit_hatch_styles(&mut self, f: HatchEdit, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Hatch(id) = s { Some(*id) } else { None }).collect();
        self.edit_sheet("Style", cx, |s| {
            for h in s.sketch.hatches.iter_mut().filter(|h| ids.contains(&h.id)) {
                f(h);
            }
        });
    }

    /// Hatch regions selected: Hatch pattern (group and pattern), Scale,
    /// Angle, Color; Revert puts the drawing's ANSI31 and color back.
    fn render_hatch_styles(&mut self, h: HatchRegion, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::drawing::hatch_pat::{self, GROUPS};
        let ed = cx.entity();
        let select = |id: &'static str, label: String, icons: bool, items: Vec<(String, bool, HatchEdit, Option<String>)>| -> AnyElement {
            let ed = ed.clone();
            Button::new(id).label(label).ghost().small().w(noshape_ui::text_width(160.)).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                if icons {
                    m = m.select_list(160.);
                }
                for (l, on, f, icon) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    let mut it = crate::os_menu::OsMenuItem::new(l.clone()).checked(*on);
                    if let Some(i) = icon {
                        it = it.icon_name(i);
                    }
                    m = m.item(it.on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_hatch_styles(f.clone(), cx))));
                }
                m
            })
            .into_any_element()
        };
        let row = |label: &'static str, body: AnyElement| h_flex().h(noshape_ui::md(33.)).px(noshape_ui::spaced(12.)).child(div().flex_1().mr(noshape_ui::name_gap()).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(label)).child(body).into_any_element();
        let groups: Vec<(String, bool, HatchEdit, Option<String>)> = GROUPS
            .iter()
            .enumerate()
            .map(|(g, (n, _))| {
                (n.to_string(), g == h.standard, std::rc::Rc::new(move |x: &mut HatchRegion| {
                    if x.standard != g {
                        x.standard = g;
                        x.pattern = hatch_pat::default_pattern(g);
                        x.angle = 0.0;
                    }
                }) as HatchEdit, None)
            })
            .collect();
        let std = h.standard;
        let patterns: Vec<(String, bool, HatchEdit, Option<String>)> = hatch_pat::display_order(std)
            .into_iter()
            .filter_map(|i| {
                let p = hatch_pat::pattern(std, i)?;
                Some((crate::i18n::word("hatch", p.name).to_string(), i == h.pattern, std::rc::Rc::new(move |x: &mut HatchRegion| x.pattern = i) as HatchEdit, Some(hatch_pat::icon_name(std, i))))
            })
            .collect();
        let scales: Vec<(String, bool, HatchEdit, Option<String>)> = std::iter::once(("Auto".to_string(), 1.0))
            .chain((1..=10).map(|k| (format!("{k}.0"), k as f64)))
            .enumerate()
            .map(|(i, (l, v))| (l, (i == 0 && (h.scale - 1.0).abs() < 1e-9) || (i > 1 && (h.scale - v).abs() < 1e-9), std::rc::Rc::new(move |x: &mut HatchRegion| x.scale = v) as HatchEdit, None))
            .collect();
        let base = hatch_pat::base_angle(h.standard, h.pattern);
        let angles: Vec<(String, bool, HatchEdit, Option<String>)> = std::iter::once(("Auto".to_string(), None))
            .chain((0..=12).map(|k| (format!("{}.0°", k * 15), Some((k * 15) as f64))))
            .map(|(l, a)| {
                let on = match a {
                    None => h.angle.abs() < 1e-9,
                    Some(a) => h.angle.abs() > 1e-9 && ((h.angle + base) - a).abs() < 1e-6,
                };
                (l, on, std::rc::Rc::new(move |x: &mut HatchRegion| x.angle = a.map(|a| a - hatch_pat::base_angle(x.standard, x.pattern)).unwrap_or(0.0)) as HatchEdit, None)
            })
            .collect();
        let colors: Vec<(String, bool, HatchEdit, Option<String>)> = crate::drawing_drawprops::COLORS
            .iter()
            .map(|(n, c)| {
                let c = *c;
                (n.to_string(), h.color == c, std::rc::Rc::new(move |x: &mut HatchRegion| x.color = c) as HatchEdit, None)
            })
            .collect();
        let pat_label = hatch_pat::pattern(h.standard, h.pattern).map(|p| crate::i18n::word("hatch", p.name).to_string()).unwrap_or_default();
        let scale_label = if (h.scale - 1.0).abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}", h.scale) };
        let angle_label = if h.angle.abs() < 1e-9 { "Auto".to_string() } else { format!("{:.1}°", h.angle + base) };
        let color_label = crate::drawing_drawprops::COLORS.iter().find(|x| x.1 == h.color).map(|x| x.0.to_string()).unwrap_or_else(|| "Custom".into());
        let general = h.standard == 2;
        let revert = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.edit_hatch_styles(
                std::rc::Rc::new(|x: &mut HatchRegion| {
                    x.standard = 0;
                    x.pattern = hatch_pat::default_pattern(0);
                    x.scale = 1.0;
                    x.angle = 0.0;
                    x.color = None;
                }),
                cx,
            )
        });
        let rows = v_flex()
            .child(row("Hatch pattern", select("st-h-group", GROUPS[h.standard.min(2)].0.to_string(), false, groups)))
            .child(row("", select("st-h-pattern", pat_label, true, patterns)))
            .when(!general, |e| e.child(row(crate::i18n::word("drawing", "Scale"), select("st-h-scale", scale_label, false, scales))).child(row("Angle", select("st-h-angle", angle_label, false, angles))))
            .child(row("Color", select("st-h-color", color_label, false, colors)));
        Self::styles_with_footer(rows.into_any_element(), "st-h-revert", revert, cx)
    }

    /// Sketch geometry selected (help styles, SK16): Linestyle and Color;
    /// Revert puts the drawing's back (the sheet layer stays).
    fn render_sketch_styles(&mut self, first: u32, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::drawing::sheet_sketch::{SketchLine, SketchStyle};
        type SkEdit = std::rc::Rc<dyn Fn(&mut SketchStyle)>;
        let ed = cx.entity();
        let cur = self.current_sheet().sketch.style(noshape_sketch::EntityId(first));
        let select = |id: &'static str, label: String, items: Vec<(String, bool, SkEdit)>| -> AnyElement {
            let ed = ed.clone();
            Button::new(id).label(label).ghost().small().w(noshape_ui::text_width(160.)).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_sketch_styles(f.clone(), cx))));
                }
                m
            })
            .into_any_element()
        };
        let row = |label: &'static str, body: AnyElement| h_flex().h(noshape_ui::md(33.)).px(noshape_ui::spaced(12.)).child(div().flex_1().mr(noshape_ui::name_gap()).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(label)).child(body).into_any_element();
        let lines: Vec<(String, bool, SkEdit)> = SketchLine::ALL.iter().map(|&l| (crate::i18n::word("line", l.name()).to_string(), cur.line == l, std::rc::Rc::new(move |x: &mut SketchStyle| x.line = l) as SkEdit)).collect();
        let colors: Vec<(String, bool, SkEdit)> = crate::drawing_drawprops::COLORS
            .iter()
            .map(|(n, c)| {
                let c = *c;
                (n.to_string(), cur.color == c, std::rc::Rc::new(move |x: &mut SketchStyle| x.color = c) as SkEdit)
            })
            .collect();
        let color_label = crate::drawing_drawprops::COLORS.iter().find(|x| x.1 == cur.color).map(|x| x.0.to_string()).unwrap_or_else(|| "Custom".into());
        let revert = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.edit_sketch_styles(
                std::rc::Rc::new(|x: &mut SketchStyle| {
                    x.line = SketchLine::default();
                    x.color = None;
                }),
                cx,
            )
        });
        // Thickness and Pitch scale (help styles, SK16; pitch not for Solid).
        let base_w = self.drawing.props.view_tab.sketch_line.thickness;
        let thicknesses: Vec<(String, bool, SkEdit)> = std::iter::once((format!("{base_w:.2} mm (Drawing)"), cur.thickness.is_none(), std::rc::Rc::new(|x: &mut SketchStyle| x.thickness = None) as SkEdit))
            .chain(noshape_model::drawing::LINE_THICKNESSES.iter().map(|&t| (format!("{t:.2} mm"), cur.thickness == Some(t), std::rc::Rc::new(move |x: &mut SketchStyle| x.thickness = Some(t)) as SkEdit)))
            .collect();
        let w_label = cur.thickness.map(|t| format!("{t:.2} mm")).unwrap_or_else(|| format!("{base_w:.2} mm (Drawing)"));
        let pitches: Vec<(String, bool, SkEdit)> = [0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 5.0]
            .into_iter()
            .map(|k| (format!("{k:.2}"), cur.pitch.unwrap_or(1.0) == k, std::rc::Rc::new(move |x: &mut SketchStyle| x.pitch = (k != 1.0).then_some(k)) as SkEdit))
            .collect();
        let p_label = format!("{:.2}", cur.pitch.unwrap_or(1.0));
        let solid = cur.line == SketchLine::Solid;
        let rows = v_flex()
            .child(row("Linestyle", select("st-sk-line", crate::i18n::word("line", cur.line.name()).to_string(), lines)))
            .when(!solid, |e| e.child(row("Pitch scale", select("st-sk-pitch", p_label, pitches))))
            .child(row("Thickness", select("st-sk-width", w_label, thicknesses)))
            .child(row("Color", select("st-sk-color", color_label, colors)));
        Self::styles_with_footer(rows.into_any_element(), "st-sk-revert", revert, cx)
    }

    /// Apply `f` to every selected sketch entity's style (one undo step).
    fn edit_sketch_styles(&mut self, f: std::rc::Rc<dyn Fn(&mut noshape_model::drawing::sheet_sketch::SketchStyle)>, cx: &mut Context<Self>) {
        let ids: Vec<u32> = self.selection.iter().filter_map(|s| if let Sel::Sketch(id) = s { Some(*id) } else { None }).collect();
        self.edit_sheet("Style", cx, |s| {
            for id in &ids {
                let mut st = s.sketch.style(noshape_sketch::EntityId(*id));
                f(&mut st);
                s.sketch.styles.insert(*id, st);
            }
        });
    }

    pub fn render_styles_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let sel = self.styled_selection();
        let hatch = self.selection.iter().find_map(|s| if let Sel::Hatch(id) = s { self.current_sheet().sketch.hatches.iter().find(|h| h.id == *id).cloned() } else { None });
        if sel.is_empty()
            && let Some(h) = hatch
        {
            return self.render_hatch_styles(h, cx);
        }
        let sketch = self.selection.iter().find_map(|s| if let Sel::Sketch(id) = s { Some(*id) } else { None });
        if sel.is_empty()
            && let Some(id) = sketch
        {
            return self.render_sketch_styles(id, cx);
        }
        if sel.is_empty() {
            // Live drawing/95-panel-styles (IntimationMessageheadingStyle /
            // IntimationMessageStyle): 4 px in and below the header, 7 px
            // right, padding 15,
            // #bce8f1 border, #d9edf7 fill, #31708f text; a bold 14 px heading
            // and a 13 px body on 20 px lines.
            let info = div()
                .ml(px(noshape_ui::side_room(4.)))
                .mt(noshape_ui::spaced(4.))
                .mr(px(noshape_ui::side_room(7.)))
                .p(noshape_ui::spaced(15.))
                .rounded(noshape_ui::corner(4.))
                .border_1()
                .border_color(noshape_ui::role::border_info())
                .bg(noshape_ui::role::surface_info())
                .text_color(noshape_ui::role::text_info())
                .map(noshape_ui::pane_hint)
                .line_height(noshape_ui::text_line(20.))
                .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).child("Select a dimension or annotation or hatch region to change its style"))
                .child(div().text_size(noshape_ui::text_step(13.)).child("The style you choose replaces the one from the drawing properties."));
            // (Live's reading: live2 drw-styles-panel.)
            crate::ui_script::note_dialog(|| {
                serde_json::json!({ "kind": "drawing-panel", "title": "Styles", "text": ["Styles", "Select a dimension or annotation or hatch region to change its style", "The style you choose replaces the one from the drawing properties.", "Revert to drawing properties"] })
            });
            return Self::styles_with_footer(info.into_any_element(), "st-revert", |_, _, _| {}, cx);
        }
        let dims = sel.iter().all(|a| a.kind.is_dimension());
        let props = self.drawing.props.clone();
        let first = sel[0].clone();
        let own = first.style.clone().map(|b| *b).unwrap_or_default();
        let ed = cx.entity();
        let (ink, floating) = (noshape_ui::role::text_primary(), noshape_ui::floating());
        // Live 474 (dom/drawing-styles-*): label left, the control at 145 px; a
        // select is underlined with a ▾; sizes are a number ▾ then the unit.
        // (Found by its value, as live's runner finds a <select>.)
        let select = |id: &'static str, label: String, w: f32, items: Vec<(String, bool, Edit)>| -> AnyElement {
            let ed = ed.clone();
            let name = format!("dropdown:{label}");
            let button = Button::new(id).label(label).ghost().small().map(|b| if floating { b.w_full() } else { b.w(px(w)) }).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_styles(f.clone(), cx))));
                }
                m
            });
            crate::ui_script::wrap(button.into_any_element(), move || name)
        };
        // In the new look every field ends where its row does.
        let filled = |body: AnyElement| if floating { div().flex_1().min_w_0().child(body).into_any_element() } else { body };
        let row = |label: &'static str, body: AnyElement| h_flex().h(noshape_ui::md(33.)).px(noshape_ui::spaced(12.)).child(div().w(noshape_ui::text_width(122.)).flex_none().mr(noshape_ui::name_gap()).text_size(noshape_ui::text_step(13.33)).text_color(ink).child(noshape_ui::cut_name(label))).child(filled(body)).into_any_element();
        let st = |f: fn(&mut AnnStyle)| -> Edit {
            std::rc::Rc::new(move |a: &mut Annotation| f(a.style.get_or_insert_with(Default::default)))
        };
        let drawing = |s: String, inherited: bool| if inherited { format!("{s} (Drawing)") } else { s };
        let u = noshape_model::drawing::format::length_units(&self.drawing, &noshape_model::drawing::DimFormat::default());
        let digits = if self.drawing.units_mm { 2 } else { 4 };
        let num = |mm: f64| noshape_model::drawing::format::format_number(mm / 1000.0 / u.meters(), Some(digits), 4);
        let unit = |e: AnyElement| h_flex().gap(noshape_ui::between(10.)).child(filled(e)).child(div().text_size(noshape_ui::text_step(13.33)).text_color(ink).child(u.symbol())).into_any_element();
        // Font (plain value).
        let font_items: Vec<(String, bool, Edit)> = FONT_FAMILIES
            .iter()
            .map(|f| {
                let fam = f.to_string();
                (fam.clone(), own.font.as_ref().map_or(fam == "Noto Sans", |x| x.family == fam), std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).font = Some(TextFont { family: fam.clone(), bold: false, italic: false })) as Edit)
            })
            .collect();
        let font_label = own.font.as_ref().map(|f| f.family.clone()).unwrap_or_else(|| "Noto Sans".into());
        // Text height and arrowhead: preset lists, the value shown plain.
        let (base_h, base_arrow) = if dims { (props.dim_text_height, props.dim_arrow) } else { (props.ann_text_height, props.ann_arrow) };
        let presets = |cur: Option<f64>, base: f64, set: fn(&mut AnnStyle, f64)| -> Vec<(String, bool, Edit)> {
            let mut v: Vec<f64> = [2.0, 2.5, 3.0, 3.05, 3.5, 4.0, 4.57, 5.0, 6.0, 7.0].to_vec();
            if !v.iter().any(|x| (x - base).abs() < 1e-6) {
                v.push(base);
                v.sort_by(f64::total_cmp);
            }
            v.into_iter()
                .map(|h| {
                    let inherited = (h - base).abs() < 1e-6;
                    let f: Edit = if inherited {
                        std::rc::Rc::new(move |a: &mut Annotation| if let Some(s) = a.style.as_mut() { set(s, f64::NAN) })
                    } else {
                        std::rc::Rc::new(move |a: &mut Annotation| set(a.style.get_or_insert_with(Default::default), h))
                    };
                    (num(h), cur.map_or(inherited, |c| (c - h).abs() < 1e-6), f)
                })
                .collect()
        };
        let set_height: fn(&mut AnnStyle, f64) = |s, h| s.height = (!h.is_nan()).then_some(h);
        let set_arrow: fn(&mut AnnStyle, f64) = |s, h| s.arrow = (!h.is_nan()).then_some(h);
        let h_label = num(own.height.unwrap_or(base_h));
        let a_label = num(own.arrow.unwrap_or(base_arrow));
        // Color: the swatch opens the color list.
        let colors: Vec<MenuEntry> = crate::drawing_drawprops::COLORS
            .iter()
            .map(|(n, c)| {
                let c = *c;
                MenuEntry::check(*n, own.color == c, move |t, _, cx| t.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).color = c), cx))
            })
            .collect();
        let c = own.color.unwrap_or([0, 0, 0]);
        let swatch = {
            let ed = ed.clone();
            div()
                .id("st-color")
                .size(noshape_ui::sm(26.))
                .bg(gpui_kit::rgb(((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32))
                .map(|d| noshape_ui::swatch_button(d, crate::drawing_color::rgb_hex(c)))
                .cursor_pointer()
                .on_click(move |e, w, cx| open_tool_menu(&colors, &ed, e, w, cx))
                .into_any_element()
        };
        // Arrowhead type: the arrow picker beside the size (live 477).
        let base_type = if dims { props.dim_arrow_type } else { props.ann_arrow_type };
        let cur_type = own.arrow_type.unwrap_or(base_type);
        let glyph = |t: ArrowType| match t {
            ArrowType::None => " ",
            ArrowType::Filled => "◄",
            ArrowType::Unfilled => "◁",
            ArrowType::Open => "<",
            ArrowType::Oblique => "/",
            ArrowType::FilledDot => "•",
        };
        let arrow_types: Vec<(String, bool, Edit)> = ArrowType::ALL
            .iter()
            .map(|t| {
                let t = *t;
                (format!("{}  {}", glyph(t), t.name()), cur_type == t, std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).arrow_type = Some(t)) as Edit)
            })
            .collect();
        let arrow_picker = {
            let ed = ed.clone();
            Button::new("st-arrow-type").ghost().small().dropdown_caret(true).child(div().text_size(noshape_ui::text_step(12.)).text_color(ink).child(format!("—{}", glyph(cur_type)))).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("st-arrow-type-dd", true, move |mut m, _, _| {
                for (l, on, f) in &arrow_types {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_styles(f.clone(), cx))));
                }
                m
            })
            .into_any_element()
        };
        let mut body = v_flex().shares_rows()
            .pt(noshape_ui::spaced(14.))
            .child(row("Font", select("st-font", font_label.clone(), 220., font_items)))
            .child(row("Text height", unit(select("st-height", h_label, 80., presets(own.height, base_h, set_height)))))
            .child(row("Color", swatch))
            .child(row("Arrowhead", h_flex().joined().gap(noshape_ui::between(10.)).child(filled(unit(select("st-arrow", a_label, 80., presets(own.arrow, base_arrow, set_arrow))))).child(arrow_picker).into_any_element()));
        if dims {
            // Text justification keeps "(Drawing)" on the inherited value
            // (live 474: "Center (Drawing)"); alignment shows plain values.
            let justs: Vec<(String, bool, Edit)> = TextJustify::ALL
                .iter()
                .map(|j| {
                    let j = *j;
                    let inherited = j == props.dim_justify;
                    let f: Edit = if inherited { st(|s| s.justify = None) } else { std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).justify = Some(j)) };
                    (drawing(j.name().into(), inherited), own.justify.map_or(inherited, |x| x == j), f)
                })
                .collect();
            let jl = own.justify.map(|j| j.name().to_string()).unwrap_or_else(|| drawing(props.dim_justify.name().into(), true));
            let horiz_base = props.dim_text_horizontal;
            let aligns: Vec<(String, bool, Edit)> = [("Align with dimension line", false), ("Horizontal", true)]
                .iter()
                .map(|&(n, v)| {
                    let inherited = v == horiz_base;
                    let f: Edit = if inherited { st(|s| s.horizontal = None) } else { std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).horizontal = Some(v)) };
                    (n.to_string(), own.horizontal.map_or(inherited, |x| x == v), f)
                })
                .collect();
            let al = if own.horizontal.unwrap_or(horiz_base) { "Horizontal" } else { "Align with dimension line" }.to_string();
            // Text gap, Geometry gap, Extension past line: spinboxes (type
            // a value, or step it; live drawing-panel-styles).
            let gap_row = self.style_spin(0, first.id, own.text_gap.unwrap_or(props.dim_text_gap), |s, v| s.text_gap = Some(v), window, cx);
            let geo_row = self.style_spin(1, first.id, own.geometry_gap.unwrap_or(props.dim_geometry_gap), |s, v| s.geometry_gap = Some(v), window, cx);
            let ext_row = self.style_spin(2, first.id, own.extension.unwrap_or(props.dim_extension), |s, v| s.extension = Some(v), window, cx);
            let linear = sel.iter().all(|a| matches!(a.kind, AnnotationKind::LinearDimension { .. }));
            let ext_check = |k: usize, label: &'static str, cx: &mut Context<Self>| {
                div().map(|d| noshape_ui::switch_row(d, 24.)).px(px(noshape_ui::padded_side(10., 12.))).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new(("st-ext", k)).native().label(label).checked(!own.hide_ext[k]).on_click(cx.listener(move |this, v: &bool, _, cx| {
                    let show = *v;
                    this.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).hide_ext[k] = !show), cx);
                })))
            };
            let broken = !first.unbroken;
            let radial = sel.iter().all(|a| matches!(a.kind, AnnotationKind::RadialDimension { diameter: true, .. }));
            let dim_line = matches!(first.kind, AnnotationKind::RadialDimension { dim_line: true, .. });
            let radii = sel.iter().all(|a| matches!(a.kind, AnnotationKind::RadialDimension { .. }));
            // Live's reading (live2 drw-styles-dimension): the text in order with a <select>'s options, the <select>s and
            // the checkboxes as fields.
            let (font, just, align, hidden, unbroken) = (font_label.clone(), jl.clone(), al.clone(), own.hide_ext, first.unbroken);
            crate::ui_script::note_dialog(|| {
                let sym = u.symbol().to_string();
                let mut text = crate::drawing_panels::PanelText::default();
                text.texts(["Styles", "Font"]).options(FONT_FAMILIES.iter().copied());
                text.texts(["Text height", &sym, "Color", "Arrowhead", &sym, "Text justification", "Text alignment", "Text gap", &sym]);
                if !radii {
                    text.texts(["Geometry gap", &sym, "Extension past line", &sym]);
                }
                let select = |v: &str| serde_json::json!({ "label": "", "kind": "select", "value": v });
                let check = |l: &str, v: bool| serde_json::json!({ "label": l, "kind": "checkbox", "value": v });
                let mut fields = vec![select(&font), select(&just), select(&align)];
                if linear {
                    fields.extend([check("Show first extension line", !hidden[0]), check("Show second extension line", !hidden[1])]);
                }
                fields.push(check("Break dimension", !unbroken));
                if radii {
                    fields.push(check("Show dimension line", dim_line));
                }
                // Then the checkboxes' labels and the revert row (live recorder 2026-11-17.5 on: every line).
                if linear {
                    text.texts(["Show first extension line", "Show second extension line"]);
                }
                text.text("Break dimension");
                if radii {
                    text.text("Show dimension line");
                }
                text.text("Revert to drawing properties");
                crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Styles", "fields": fields }), text.0)
            });
            body = body
                .child(row("Text justification", select("st-just", jl, 220., justs)))
                .child(row("Text alignment", select("st-align", al, 220., aligns)))
                .child(row("Text gap", unit(gap_row)))
                // Radius and diameter dimensions have no Geometry gap / Extension past line rows (live drw-styles-radial s12).
                .when(!radii, |b| b.child(row("Geometry gap", unit(geo_row))).child(row("Extension past line", unit(ext_row))))
                .when(linear, |b| b.child(ext_check(0, "Show first extension line", cx)).child(ext_check(1, "Show second extension line", cx)))
                .child(div().map(|d| noshape_ui::switch_row(d, 33.)).px(px(noshape_ui::padded_side(10., 12.))).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new("st-break").native().label("Break dimension").checked(broken).on_click(cx.listener(move |this, v: &bool, _, cx| {
                    let v = *v;
                    this.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| a.unbroken = !v), cx);
                }))))
                .when(radii, |b| b.child(div().map(|d| noshape_ui::switch_row(d, 33.)).px(px(noshape_ui::padded_side(10., 12.))).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new("st-dimline").native().label("Show dimension line").checked(dim_line).on_click(cx.listener(move |this, v: &bool, _, cx| {
                    if !radial {
                        return;
                    }
                    let v = *v;
                    this.edit_styles(std::rc::Rc::new(move |a: &mut Annotation| if let AnnotationKind::RadialDimension { dim_line, .. } = &mut a.kind { *dim_line = v }), cx);
                })))));
        }
        // Callouts (help styles, drawing.md A64): Stack direction, Stack gap size.
        if sel.iter().all(|a| matches!(a.kind, AnnotationKind::Balloon { .. })) {
            let dirs: Vec<(String, bool, Edit)> = noshape_model::drawing::StackDirection::ALL
                .iter()
                .map(|&d| {
                    let inherited = d == props.callout_stack;
                    let f: Edit = if inherited { st(|s| s.stack = None) } else { std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).stack = Some(d)) };
                    (drawing(d.name().to_string(), inherited), own.stack.map_or(inherited, |c| c == d), f)
                })
                .collect();
            let cur = own.stack.unwrap_or(props.callout_stack);
            let set_gap: fn(&mut AnnStyle, f64) = |s, h| s.stack_gap = (!h.is_nan()).then_some(h);
            let gaps: Vec<(String, bool, Edit)> = [0.5, 1.0, 1.27, 2.0, 3.0]
                .into_iter()
                .map(|g| {
                    let inherited = (g - props.callout_stack_gap).abs() < 1e-6;
                    let f: Edit = if inherited { std::rc::Rc::new(move |a: &mut Annotation| if let Some(s) = a.style.as_mut() { set_gap(s, f64::NAN) }) } else { std::rc::Rc::new(move |a: &mut Annotation| set_gap(a.style.get_or_insert_with(Default::default), g)) };
                    (num(g), own.stack_gap.map_or(inherited, |c| (c - g).abs() < 1e-6), f)
                })
                .collect();
            body = body
                .child(row("Stack direction", select("st-stack", drawing(cur.name().to_string(), own.stack.is_none()), 220., dirs)))
                .child(row("Stack gap size", unit(select("st-stack-gap", num(own.stack_gap.unwrap_or(props.callout_stack_gap)), 80., gaps))));
        }
        // Chamfer dimensions (help styles, drawing.md A64): X degree content,
        // "45 degree content" or "Non 45 degree content" as the chamfer is,
        // with Drawing properties' choices for it.
        if !sel.is_empty() && sel.iter().all(|a| matches!(a.kind, AnnotationKind::ChamferDimension { .. })) {
            use noshape_model::drawing::ChamferContent as C;
            let is45 = sel[0].kind.chamfer_is_45().unwrap_or(false);
            let base = if is45 { props.chamfer_45_content } else { props.chamfer_content };
            let opts: &[C] = if is45 { &C::ALL } else { &[C::LengthXAngle, C::LengthXLength] };
            let items: Vec<(String, bool, Edit)> = opts
                .iter()
                .map(|&k| {
                    let inherited = k == base;
                    let f: Edit = if inherited { st(|s| s.chamfer_content = None) } else { std::rc::Rc::new(move |a: &mut Annotation| a.style.get_or_insert_with(Default::default).chamfer_content = Some(k)) };
                    (drawing(k.name().to_string(), inherited), own.chamfer_content.map_or(inherited, |c| c == k), f)
                })
                .collect();
            let cur = own.chamfer_content.unwrap_or(base);
            body = body.child(row(if is45 { "45 degree content" } else { "Non 45 degree content" }, select("st-chamfer", drawing(cur.name().to_string(), own.chamfer_content.is_none()), 220., items)));
        }
        // Datums (help styles, drawing.md A64): Datum size.
        if sel.iter().all(|a| matches!(a.kind, AnnotationKind::Datum { .. })) {
            let set_datum: fn(&mut AnnStyle, f64) = |s, h| s.datum_size = (!h.is_nan()).then_some(h);
            let d_label = num(own.datum_size.unwrap_or(props.datum_size));
            body = body.child(row("Datum size", unit(select("st-datum", d_label, 80., presets(own.datum_size, props.datum_size, set_datum)))));
        }
        // Help styles (drawing.md A64): an entity the panel can't style in
        // the selection (a view, table, sketch entity…) disables it.
        if self.selection.iter().any(|s| !matches!(s, Sel::Annotation(_))) {
            let off = div().relative().child(body.opacity(noshape_ui::greyed(0.45))).child(div().absolute().inset_0().occlude());
            return Self::styles_with_footer(off.into_any_element(), "st-revert", |_, _, _| {}, cx);
        }
        let revert = cx.listener(|this, _: &ClickEvent, _, cx| this.edit_styles(std::rc::Rc::new(|a: &mut Annotation| a.style = None), cx));
        Self::styles_with_footer(body.into_any_element(), "st-revert", revert, cx)
    }

    /// The panel body over its footer (live drawing/95, 474): pinned to the
    /// bottom, a #dcdcdc top line on #f9f9f9; a 28 px white button with the
    /// refresh icon, "Revert to drawing properties" (13.33 px #666) and a
    /// help icon at the right.
    fn styles_with_footer(body: AnyElement, id: &'static str, revert: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .size_full()
            .child(div().flex_1().min_h_0().child(body))
            .child(
                h_flex()
                    .flex_none()
                    .h(noshape_ui::xl(40.))
                    .pl(px(noshape_ui::corner_room(4.)))
                    .pr(px(noshape_ui::side_room(9.)))
                    .gap(noshape_ui::between(5.))
                    .border_t_1().border_color(noshape_ui::rule(noshape_ui::role::drawing_row_rule()))
                    .bg(noshape_ui::role::drawing_foot())
                    .map(noshape_ui::page_foot)
                    .child(div().id(id).size(noshape_ui::sm(28.)).flex().items_center().justify_center().rounded(noshape_ui::sm_corner(3.)).bg(crate::drawing_view::panel_ground()).cursor_pointer().map(noshape_ui::quiet_icon).child(crate::assets::icon("refresh", 20., cx)).on_click(revert))
                    .child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Revert to drawing properties"))
                    .child(crate::ui::help_link("Drawing properties", div().size(noshape_ui::length::glyph_md())).child(crate::assets::icon("help-filled", 14., cx))),
            )
            .into_any_element()
    }
}
