//! Drawing editor: Onshape's Break view dialog (while the Break view tool
//! is active): Horizontal or Vertical, the break line type (Zig zag, Small
//! zig zag, Curve, Straight) and the gap distance; two clicks in the view
//! place the break lines, ✓ applies the break (Esc leaves nothing; live
//! "The Break view tool"). A break line's Edit... reopens it on that break.

use crate::drawing_scene::Overlay;
use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::build::PickTarget;
use noshape_model::drawing::{BreakStyle, Drawing, ViewBreak, ViewId};
use noshape_scene::drawing_tools::geom::{dot, sub};

const STYLES: [(&str, BreakStyle); 4] = [("Zig zag", BreakStyle::ZigZag), ("Small zig zag", BreakStyle::SmallZigZag), ("Curve", BreakStyle::Curve), ("Straight", BreakStyle::Straight)];

/// The band left when one break line is dragged onto the other, view metres.
const LEAST_BREAK: f64 = 1e-5;

/// Break view dialog state.
pub struct BreakDlg {
    pub style: BreakStyle,
    /// Gap distance (mm on the sheet).
    pub gap: f64,
    pub gap_input: Entity<InputState>,
    /// The two lines placed, waiting for ✓: the view and its break.
    pub pending: Option<(ViewId, ViewBreak)>,
    /// The view's break being edited (Edit... on a break line).
    pub edit: Option<(ViewId, usize)>,
    _sub: Subscription,
}

impl DrawingEditor {
    /// Create / drop the dialog with the Break view tool (called from render).
    pub fn sync_break_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Break { .. });
        match (self.break_dlg.is_some(), active) {
            (false, true) => {
                // Live: 10 mm in a millimetre drawing, 0.5 in in an inch one.
                let mm = self.drawing.units_mm;
                let text = if mm { "10 mm".to_string() } else { "0.5 in".to_string() };
                let gap = crate::drawing_section::parse_depth(&text, mm).unwrap_or(0.010) * 1000.0;
                let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
                let sub = cx.subscribe(&st, move |this: &mut Self, st, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change)
                        && let Some(v) = crate::drawing_section::parse_depth(&st.read(cx).value(), mm)
                        && let Some(d) = &mut this.break_dlg
                    {
                        d.gap = v * 1000.0;
                        this.update_preview(cx);
                    }
                });
                self.break_dlg = Some(BreakDlg { style: BreakStyle::ZigZag, gap, gap_input: st, pending: None, edit: None, _sub: sub });
            }
            (true, false) => self.break_dlg = None,
            _ => {}
        }
    }

    fn set_break_vertical(&mut self, vertical: bool, cx: &mut Context<Self>) {
        if let Tool::Break { parent, .. } = self.tool.clone() {
            self.tool = Tool::Break { parent, first: None, vertical };
        }
        self.update_preview(cx);
        cx.notify();
    }

    /// Edit... on a break line: the dialog on that break (its lines shown), ✓ replaces it.
    pub fn edit_break(&mut self, view: ViewId, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.current_sheet().view(view).and_then(|v| v.breaks.get(index)).cloned() else { return };
        self.set_tool(Tool::Break { parent: Some(view), first: None, vertical: b.vertical }, cx);
        self.sync_break_dlg(window, cx);
        let mm = self.drawing.units_mm;
        let text = if mm { format!("{} mm", b.gap_mm) } else { format!("{} in", b.gap_mm / 25.4) };
        if let Some(d) = &mut self.break_dlg {
            d.style = b.style;
            d.gap = b.gap_mm;
            d.gap_input.update(cx, |i, cx| i.set_value(text, window, cx));
            d.pending = Some((view, b));
            d.edit = Some((view, index));
        }
        self.update_preview(cx);
        cx.notify();
    }

    /// The two lines placed (or a break edited): the view broken at once with the dialog's line type and gap, until ✓
    /// (live2 place-1118).
    pub fn break_preview(&self) -> Option<Drawing> {
        let d = self.break_dlg.as_ref()?;
        let (view, mut b) = d.pending.clone()?;
        b.style = d.style;
        b.gap_mm = d.gap;
        let mut out = self.drawing.clone();
        let v = out.sheets.get_mut(self.sheet)?.view_mut(view)?;
        match d.edit.and_then(|(_, i)| v.breaks.get_mut(i)) {
            Some(x) => *x = b,
            None => v.breaks.push(b),
        }
        Some(out)
    }

    /// The two lines of a view's break as drawn on the sheet, the one at `a` first.
    pub fn break_lines(&self, view: ViewId, index: usize) -> Option<[Vec<[f64; 2]>; 2]> {
        let built = self.built.as_ref()?;
        let pick = built.picks.iter().position(|p| *p == PickTarget::BreakLine { view, index })? as u32;
        let mut lines = built.geometry.lines.iter().filter(|l| l.pick == pick).map(|l| l.points.clone());
        Some([lines.next()?, lines.next()?])
    }

    /// How far a break line pressed at `start` is pulled across itself, sheet mm.
    fn break_pull(&self, view: ViewId, vertical: bool, start: [f64; 2]) -> Option<([f64; 2], f64)> {
        let across = self.placement(view)?.dir_to_sheet(if vertical { [1.0, 0.0] } else { [0.0, 1.0] });
        Some((across, dot(sub(self.cursor, start), across)))
    }

    /// While a break line is held only its ghost goes with the pointer, orange as its other line; the view keeps its shape
    /// (live hm1225-drw-breakdrag).
    pub fn drag_break_line(&mut self, view: ViewId, index: usize, second: bool, start: [f64; 2], cx: &mut Context<Self>) {
        let vertical = self.current_sheet().view(view).and_then(|v| v.breaks.get(index)).map(|b| b.vertical);
        let Some((across, by)) = vertical.and_then(|v| self.break_pull(view, v, start)) else { return };
        let Some(mut lines) = self.break_lines(view, index) else { return };
        for p in &mut lines[usize::from(second)] {
            *p = [p[0] + across[0] * by, p[1] + across[1] * by];
        }
        self.hover = None;
        self.overlay = Overlay::default();
        self.overlay.tinted.extend(lines.map(|l| (l, sheet_marks().hover.rgb8(), 1.0)));
        self.redraw(cx);
    }

    /// Let go, that line alone moves, up to the other one; the view keeps its middle.
    pub fn drop_break_line(&mut self, view: ViewId, index: usize, second: bool, start: [f64; 2], cx: &mut Context<Self>) {
        self.overlay = Overlay::default();
        let found = self.current_sheet().view(view).and_then(|v| v.breaks.get(index)).cloned();
        let Some((mut b, scale)) = found.zip(self.placement(view).map(|p| p.scale)) else { return };
        let Some((_, by)) = self.break_pull(view, b.vertical, start) else { return };
        let by = by / (scale * 1000.0);
        if second {
            b.b = (b.b + by).max(b.a + LEAST_BREAK);
        } else {
            b.a = (b.a + by).min(b.b - LEAST_BREAK);
        }
        self.edit_view("Move break", view, cx, |v| {
            if let Some(x) = v.breaks.get_mut(index) {
                *x = b;
            }
        });
        self.dropped_break = Some((PickTarget::BreakLine { view, index }, self.cursor));
        self.update_hover(cx);
    }

    /// ✓: the placed break applied (or the edited one replaced) with the dialog's line type and gap.
    pub fn apply_break(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.break_dlg else { return };
        let Some((view, mut b)) = d.pending.clone() else { return };
        b.style = d.style;
        b.gap_mm = d.gap;
        let edit = d.edit;
        match edit {
            Some((v, i)) => self.edit_view("Break view", v, cx, |dv| {
                if let Some(x) = dv.breaks.get_mut(i) {
                    *x = b;
                }
            }),
            None => self.edit_view("Break view", view, cx, |dv| dv.breaks.push(b)),
        }
        self.tool = Tool::Select;
        self.break_dlg = None;
        self.update_preview(cx);
        cx.notify();
    }

    pub fn render_break_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.break_dlg.as_ref()?;
        let Tool::Break { vertical, first, .. } = self.tool else { return None };
        let ready = d.pending.is_some();
        // Live: the direction tabs go once the first line is placed (drw-break-view's step 3).
        let tabs = first.is_none() && !ready;
        // The panel as live's recorder reads it (live2's drw-break-view): its tabs, the line types, Gap distance and
        // its unit.
        let unit = if self.drawing.units_mm { "mm" } else { "in" };
        let style = STYLES.iter().find(|s| s.1 == d.style).map(|s| s.0).unwrap_or("Zig zag");
        crate::ui_script::note_dialog(|| {
            // (The line types are the Break line type select's options: read by recorders before 2026-11-17.3 only.)
            let mut text = crate::drawing_panels::PanelText::default();
            text.text("Break view");
            if tabs {
                text.texts(["Vertical", "Horizontal"]);
            }
            text.options(STYLES.iter().map(|s| s.0)).texts(["Gap distance", unit]);
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Break view", "fields": [{ "label": "Break line type", "kind": "select", "value": style }] }), text.0)
        });
        let tab = |id: &'static str, label: &'static str, on: bool, v: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .h(noshape_ui::md(26.))
                .px(noshape_ui::spaced(9.))
                .flex()
                .items_center()
                .text_size(noshape_ui::text_step(13.33))
                .cursor_pointer()
                .border_b_1()
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()))
                .when(!on, |d| d.border_color(noshape_ui::role::border_divider()).text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_break_vertical(v, cx)))
        };
        let style = d.style;
        let ed = cx.entity();
        let shown = STYLES.iter().find(|s| s.1 == style).map(|s| s.0).unwrap_or("Zig zag");
        let styles = Button::new("brk-style").label(STYLES.iter().find(|s| s.1 == style).map(|s| s.0).unwrap_or("Zig zag")).ghost().small().w(noshape_ui::length::setting()).when(noshape_ui::floating(), |b| b.w_full()).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("brk-style-dd", true, move |mut m, _, _| {
            for (n, st) in STYLES {
                let e = ed.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(n).checked(st == style).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.break_dlg {
                            d.style = st;
                        }
                        t.update_preview(cx);
                        cx.notify();
                    })
                }));
            }
            m
        }).map(|d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")));
        // In the new look a field takes the room its row leaves it.
        let wide = |field: AnyElement| if noshape_ui::floating() { div().flex_1().min_w_0().child(field).into_any_element() } else { field };
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(30.))).px(noshape_ui::inset(6.)).child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::length::label_sm()).text_size(noshape_ui::text_step(12.)).child(label)).child(wide(body)).into_any_element();
        Some(
            v_flex()
                .id("dr-break-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, 240., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Break view"))
                        .child(crate::ui_script::wrap(
                            div()
                                .id("brk-ok")
                                .map(|d| noshape_ui::drawing_accept(d, !ready)).cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .when(ready, |d| d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_break(cx))))
                                .into_any_element(),
                            || "button:ok".into(),
                        ))
                        .child(
                            div()
                                .id("brk-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx))),
                        ),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .when(tabs, |d| d.child(h_flex().map(|d| noshape_ui::first_tabs(d, 0., noshape_ui::spaced(3.))).child(tab("brk-v", "Vertical", vertical, true, cx)).child(tab("brk-h", "Horizontal", !vertical, false, cx))))
                        .child(row("Break line", styles.into_any_element()))
                        .child(row("Gap distance", div().w(noshape_ui::length::setting()).when(noshape_ui::floating(), |b| b.w_full()).child(Input::new(&d.gap_input).small().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).pl(noshape_ui::spaced(2.)).map(noshape_ui::kit_field)).into_any_element()))
                        .child(div().mx(noshape_ui::text_inset()).px(noshape_ui::inset(6.)).py(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Click in the view to place the two break lines")),
                )
                .into_any_element(),
        )
    }
}
