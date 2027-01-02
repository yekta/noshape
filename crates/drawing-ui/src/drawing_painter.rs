//! Drawing editor: Onshape's Format painter dialog. Choose Paste style,
//! Paste tolerance and precision and / or Paste content, click the source
//! dimension or annotation, then every destination; the checkmark closes.

use crate::drawing_view::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::v_flex;
use gpui_kit::*;
use noshape_model::drawing::painter::{PaintOptions, paint};

const PROMPT: &str = "Select an annotation or dimension to apply style, tolerance/precision, and content";

/// Format painter state: options and the source annotation.
#[derive(Clone, Copy, Debug, Default)]
pub struct PainterState {
    pub options: PaintOptions,
    pub source: Option<u64>,
}

impl DrawingEditor {
    pub fn toggle_format_painter(&mut self, cx: &mut Context<Self>) {
        let again = self.painter.is_some();
        self.leave_panels(cx);
        self.painter = (!again).then(PainterState::default);
        self.tool = Tool::Select;
        self.status = self.painter.map(|_| "Format painter: select the dimension or annotation to copy from".into());
        cx.notify();
    }

    /// Click while the Format painter is open. True when used.
    pub fn painter_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(st) = self.painter else { return false };
        self.update_hover(cx);
        let Some(Sel::Annotation(id)) = self.sel_at(self.hover, self.cursor) else { return true };
        match st.source {
            None => {
                self.painter = Some(PainterState { source: Some(id), ..st });
                self.selection = vec![Sel::Annotation(id)];
                self.status = Some("Format painter: select the destinations, then the checkmark".into());
            }
            Some(src) if src != id => {
                let Some(source) = self.current_sheet().annotations.iter().find(|a| a.id == src).cloned() else { return true };
                self.edit_sheet("Format painter", cx, |s| {
                    if let Some(dst) = s.annotations.iter_mut().find(|a| a.id == id) {
                        paint(&source, dst, st.options);
                    }
                });
            }
            Some(_) => {}
        }
        self.redraw(cx);
        true
    }

    pub fn render_painter(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = self.painter?;
        let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut PaintOptions, bool), cx: &mut Context<Self>| {
            div().map(|d| noshape_ui::switch_row(d, 26.)).px(noshape_ui::inset(6.)).flex().items_center().child(crate::drawing_chrome::DrCheckbox::new(id).label(label).checked(on).on_click(cx.listener(move |this, v: &bool, _, cx| {
                if let Some(p) = &mut this.painter {
                    f(&mut p.options, *v);
                }
                cx.notify();
            })))
        };
        let o = st.options;
        crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "drawing-panel", "title": "Format painter", "text": ["Format painter", PROMPT, "Paste style", "Paste tolerance and precision", "Paste content"] }));
        Some(
            v_flex()
                .id("dr-painter")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, 250., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Format painter"))
                        .child(
                            div()
                                .id("fp-ok")
                                .map(|d| noshape_ui::drawing_accept(d, false))
                                .cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.painter = None;
                                    this.status = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id("fp-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.painter = None;
                                    this.status = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(div().debug_selector(|| "fp-box".into()).mx(noshape_ui::spaced(3.)).mt(noshape_ui::spaced(3.)).px(noshape_ui::spaced(7.)).py(noshape_ui::spaced(4.)).bg(noshape_ui::role::surface_callout()).border_1().border_color(noshape_ui::role::border_pane_active()).rounded(px(noshape_ui::t().radius.small)).map(|d| noshape_ui::pane_picks(d, true)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_caption()).child(noshape_ui::picks_words(div()).debug_selector(|| "fp-words".into()).child(PROMPT)))
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(3.))
                        .child(check("fp-style", "Paste style", o.style, |o, v| o.style = v, cx))
                        .child(check("fp-tol", "Paste tolerance and precision", o.tolerance_precision, |o, v| o.tolerance_precision = v, cx))
                        .child(check("fp-content", "Paste content", o.content, |o, v| o.content = v, cx)),
                )
                .into_any_element(),
        )
    }
}
