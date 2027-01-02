//! Drawing editor: view menu › Adjust linestyle… (live drawing/443–446,
//! dom/drawing-adjust-linestyle.txt): a floating dialog with the Edges
//! field ("Select edges in a view to change linestyle"; picked edges show
//! as "Top : entity" ×), Linestyle (Solid, Phantom, Center, Dashed,
//! Dotted), Dashes (greyed for Solid), Thickness (0.13–2.00 mm) and the
//! color button, and "Revert to drawing properties"; ✓ applies, ✗ / Esc
//! cancels. The edges preview live.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{LINE_THICKNESSES, LinePattern, ViewId};
use noshape_model::reference::{BodyId, TopoName};

/// The open Adjust linestyle dialog.
pub struct LinestyleDlg {
    pub view: ViewId,
    pub edges: Vec<(BodyId, TopoName)>,
    pub pattern: LinePattern,
    pub dashes: Entity<InputState>,
    pub thickness: f64,
    pub color: Option<[u8; 3]>,
    /// Picked edges whose styles go back to the drawing's.
    pub revert: bool,
}

impl DrawingEditor {
    pub fn open_linestyle(&mut self, view: ViewId, window: &mut Window, cx: &mut Context<Self>) {
        let dashes = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value("1.00"));
        // Nothing picked: the Thickness select on its first value (live2 drw-view-adjust-linestyle: 0.13 mm).
        self.linestyle = Some(LinestyleDlg { view, edges: Vec::new(), pattern: LinePattern::Solid, dashes, thickness: LINE_THICKNESSES[0], color: None, revert: false });
        // Live: the view's selection clears; the dialog's Edges field takes the picks.
        self.selection.clear();
        self.redraw(cx);
    }

    /// The drawing with the dialog's styles on its edges.
    fn linestyled(&self, cx: &App) -> Option<noshape_model::drawing::Drawing> {
        let d = self.linestyle.as_ref()?;
        let k = d.dashes.read(cx).value().trim().parse::<f64>().unwrap_or(1.0);
        let mut dr = self.drawing.clone();
        let v = dr.sheets.get_mut(self.sheet)?.view_mut(d.view)?;
        let look = (!d.revert).then_some(noshape_scene::drawing_tools::view_edit::EdgeLook { pattern: d.pattern, dashes: k, thickness: d.thickness, color: d.color });
        noshape_scene::drawing_tools::view_edit::set_edge_styles(v, &d.edges, look);
        Some(dr)
    }

    fn preview_linestyle(&mut self, cx: &mut Context<Self>) {
        let dr = self.linestyled(cx);
        self.set_preview(dr, cx);
    }

    /// A click with the dialog open: add / remove the hovered edge of its
    /// view. True when used.
    pub fn linestyle_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(view) = self.linestyle.as_ref().map(|d| d.view) else { return false };
        if let Some((v, me)) = self.hovered_edge()
            && v == view
            && let Some(d) = &mut self.linestyle
        {
            let key = (me.body.clone(), (*me.name).clone());
            match d.edges.iter().position(|e| *e == key) {
                Some(i) => {
                    d.edges.remove(i);
                }
                None => {
                    // The first edge picked shows its thickness, a visible edge's (live2 drw-view-adjust-linestyle-
                    // dashed-dotted s5: 0.40 mm).
                    if d.edges.is_empty() {
                        d.thickness = self.drawing.props.view_tab.visible_thickness;
                    }
                    d.edges.push(key);
                }
            }
            self.preview_linestyle(cx);
        }
        true
    }

    pub fn close_linestyle(&mut self, accept: bool, cx: &mut Context<Self>) {
        let dr = if accept { self.linestyled(cx) } else { None };
        self.linestyle = None;
        self.set_preview(None, cx);
        if let Some(dr) = dr {
            self.commit("Adjust linestyle", dr, cx);
        }
        cx.notify();
    }

    pub fn render_linestyle(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.linestyle.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let view_name = self.current_sheet().view(d.view).map(|v| v.name.clone().unwrap_or_else(|| crate::drawing_props::default_view_name(&self.drawing, self.current_sheet(), v))).unwrap_or_default();
        type Set = std::rc::Rc<dyn Fn(&mut LinestyleDlg)>;
        let select = |id: &'static str, label: String, w: f32, items: Vec<(String, bool, Set)>| {
            let ed = ed.clone();
            // (Found by the shown value, as live's runner names a select: `dropdown: Solid`.)
            let shown = label.clone();
            Button::new(id).label(label).map(move |b| crate::ui_script::mark(b, move || format!("dropdown:{shown}"))).ghost().xsmall().w(px(w)).when(noshape_ui::floating(), |b| b.w_full()).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::line_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.linestyle {
                                f(d);
                                d.revert = false;
                            }
                            t.preview_linestyle(cx);
                        })
                    }));
                }
                m
            })
        };
        let patterns: Vec<(String, bool, Set)> = LinePattern::ALL.iter().map(|p| {
            let p = *p;
            (crate::i18n::word("line", p.name()).to_string(), d.pattern == p, std::rc::Rc::new(move |d: &mut LinestyleDlg| d.pattern = p) as Set)
        }).collect();
        let thicknesses: Vec<(String, bool, Set)> = LINE_THICKNESSES.iter().map(|t| {
            let t = *t;
            (format!("{t:.2} mm"), (d.thickness - t).abs() < 1e-9, std::rc::Rc::new(move |d: &mut LinestyleDlg| d.thickness = t) as Set)
        }).collect();
        let colors: Vec<(String, bool, Set)> = crate::drawing_drawprops::COLORS.iter().map(|(n, c)| {
            let c = *c;
            (n.to_string(), d.color == c, std::rc::Rc::new(move |d: &mut LinestyleDlg| d.color = c) as Set)
        }).collect();
        let c = d.color.unwrap_or([0, 0, 0]);
        let swatch = div().size(noshape_ui::md(18.)).border_1().border_color(noshape_ui::role::border_strong()).bg(gpui_kit::rgb(crate::drawing_color::rgb_hex(c))).map(|d| noshape_ui::page_swatch(d, crate::drawing_color::rgb_hex(c))).when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.control)));
        let chips: Vec<AnyElement> = d.edges.iter().enumerate().map(|(i, _)| {
            h_flex().id(("ls-edge", i)).h(noshape_ui::xs(22.)).px(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).bg(noshape_ui::role::surface_well()).rounded(px(noshape_ui::t().radius.small)).text_size(noshape_ui::text_step(12.))
                .map(|d| if noshape_ui::floating() { noshape_ui::pane_pick(d).w_full().flex_grow(1.) } else { d })
                .child(div().when(noshape_ui::floating(), |d| d.flex_1()).child(format!("{view_name} : entity")))
                .child(div().id(("ls-edge-x", i)).cursor_pointer().map(|d| noshape_ui::take_out(d, px(noshape_ui::t().space.xs))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.linestyle && i < d.edges.len() {
                        d.edges.remove(i);
                    }
                    this.preview_linestyle(cx);
                })))
                .into_any_element()
        }).collect();
        let empty = chips.is_empty();
        // In the new look a field takes the room its row leaves it.
        let wide = |field: AnyElement| if noshape_ui::floating() { div().flex_1().min_w_0().child(field).into_any_element() } else { field };
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(30.))).px(noshape_ui::spaced(10.)).child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::text_width(80.)).text_size(noshape_ui::typed_size(12.)).child(label)).child(wide(body)).into_any_element();
        let solid = d.pattern == LinePattern::Solid;
        crate::ui_script::note_dialog(|| {
            let mut text = crate::drawing_panels::PanelText::default();
            text.texts(["Adjust linestyle", "Edges"]);
            for _ in &d.edges {
                text.texts([format!("{view_name} : entity"), "×".into()]);
            }
            // (The field's placeholder, read after its chips too: live2 drw-view-adjust-linestyle-dashed-dotted s5.)
            text.text("Select edges in a view to change linestyle");
            text.text("Linestyle").options(LinePattern::ALL.iter().map(|p| p.name().to_string()));
            text.texts(["Dashes", "Thickness"]).options(LINE_THICKNESSES.iter().map(|t| format!("{t:.2} mm")));
            text.text("Revert to drawing properties");
            // (Live's recorder labels both selects with the three row labels.)
            let select = |v: String| serde_json::json!({ "label": "Linestyle Dashes Thickness", "kind": "select", "value": v });
            let fields = [select(d.pattern.name().to_string()), select(format!("{:.2} mm", d.thickness))];
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Adjust linestyle", "fields": fields }), text.0)
        });
        Some(
            v_flex()
                .id("dr-linestyle")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .map(|d| noshape_ui::padded(d, if noshape_ui::floating() { 280. } else { 260. }, 10.))
                .pb(px(noshape_ui::side_room(6.)))
                .bg(noshape_ui::role::form_fill())
                .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
                .map(noshape_ui::page_dialog)
                .text_color(ink)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_bar(28., 10.), 10.)
                        .child(noshape_ui::drawing_title("Adjust linestyle"))
                        .child(div().id("ls-ok").map(|d| noshape_ui::drawing_apply(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(16.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_linestyle(true, cx))))
                        .child(div().id("ls-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::danger_fill()))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_linestyle(false, cx)))),
                )
                // Live drawing-adjust-linestyle: the tooltip over the label and the field (live2's hover 5 px above the
                // label's text reads it, drw-view-adjust-linestyle-dashed-dotted s4).
                .child(
                    div()
                        .id("ls-edges-row")
                        .when(noshape_ui::floating(), |d| d.pb(px(noshape_ui::t().space.xs)))
                        .tooltip(crate::ui::tooltip("Select required edges to change their style"))
                        .child(div().ml(noshape_ui::text_inset()).px(noshape_ui::spaced(10.)).pt(noshape_ui::spaced(4.)).text_size(noshape_ui::typed_size(12.)).child("Edges"))
                        .child(
                    div()
                        .id("ls-edges")
                        .debug_selector(|| "ls-edges".into())
                        .map(|d| crate::ui_script::mark(d, || "field:Edges".into()))
                        .mx(noshape_ui::spaced(10.))
                        .min_h(noshape_ui::item_height(30.))
                        .p(noshape_ui::spaced(4.))
                        .flex()
                        .flex_wrap()
                        .gap(px(noshape_ui::padded_side(4., 2.)))
                        .border_1()
                        .border_color(noshape_ui::role::drawing_list_line())
                        .map(|d| if noshape_ui::floating() { noshape_ui::pane_picks(d, true) } else { d })
                        .when(noshape_ui::floating() && empty, |d| d.min_h(noshape_ui::xl(30.)).items_center())
                        .when(empty, |b| b.child(noshape_ui::picks_words(div()).debug_selector(|| "ls-edges-hint".into()).when(noshape_ui::floating(), |d| d.flex_1().min_w_0()).text_size(noshape_ui::text_step(12.)).italic().text_color(noshape_ui::role::text_secondary()).child("Select edges in a view to change linestyle")))
                        .children(chips),
                        ),
                )
                .child(row("Linestyle", select("ls-pattern", crate::i18n::word("line", d.pattern.name()).into(), 150., patterns).into_any_element()))
                .child(row("Dashes", div().w(noshape_ui::length::field_xl()).when(noshape_ui::floating(), |b| b.w_full()).when(solid, |b| b.opacity(noshape_ui::greyed(0.4))).child(Input::new(&d.dashes).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).small().map(noshape_ui::kit_field)).into_any_element()))
                .child(row("Thickness", h_flex().joined().gap(noshape_ui::between(6.)).child(wide(select("ls-thick", format!("{:.2} mm", d.thickness), 110., thicknesses).into_any_element())).child(Button::new("ls-color").ghost().xsmall().h(noshape_ui::md(17.5)).map(noshape_ui::tall_button).when(noshape_ui::floating(), |b| b.w(noshape_ui::md(17.5)).p_0()).child(swatch).os_dropdown_menu("ls-color-dd", true, {
                    let ed = ed.clone();
                    move |mut m, _, _| {
                        for (l, on, f) in &colors {
                            let (e, f) = (ed.clone(), f.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| {
                                if let Some(d) = &mut t.linestyle {
                                    f(d);
                                }
                                t.preview_linestyle(cx);
                            })));
                        }
                        m
                    }
                })).into_any_element()))
                .child(
                    div()
                        .id("ls-revert")
                        .mx(noshape_ui::text_inset())
                        .px(noshape_ui::spaced(10.))
                        .pt(noshape_ui::spaced(4.))
                        .text_size(noshape_ui::typed_size(12.))
                        .text_color(noshape_ui::role::accent_fill())
                        .when(noshape_ui::floating(), |d| d.mx(noshape_ui::spaced(10.)).mt(noshape_ui::spaced(4.)))
                        .map(noshape_ui::word_button)
                        .when(noshape_ui::floating(), |d| d.h(noshape_ui::md(21.)).rounded(px(noshape_ui::t().radius.control)))
                        .cursor_pointer()
                        .child("↺ Revert to drawing properties")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.linestyle {
                                d.revert = true;
                            }
                            this.preview_linestyle(cx);
                        })),
                )
                .into_any_element(),
        )
    }
}
