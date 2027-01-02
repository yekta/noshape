//! The Configurations box above a feature or instance list: its inputs scroll under the title, a splitter sets its height.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::menu::{NATIVE_SCROLLBAR_WIDTH, NativeThumbDrag, native_scrollbar, native_scrollbar_drag};
use gpui_kit::component::{h_flex, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::{ConfigInput, ConfigInputKind};

/// How high the strip is that a drag of the box's lower edge takes hold of.
const BOX_GRIP: Pixels = px(8.);

#[derive(Default)]
pub struct ConfigBox {
    /// The height its splitter was dragged to.
    pub height: Option<f32>,
    scroll: ScrollHandle,
    overflow: Rc<Cell<bool>>,
}

// Live hm1230-asm-cfgvarbox3 and hm1230-ps-cfgboxheight: 80 px with one input in both studios: a title of 35, rows 28
// apart, 16 under the last one, the line.
fn title_h() -> f32 {
    noshape_ui::setting_row(35.)
}

fn row_h() -> f32 {
    noshape_ui::setting_row(28.)
}

fn room() -> f32 {
    noshape_ui::row_gap(16.)
}

/// The box's height with several inputs until it is dragged: as with one, the others scroll in it (live errors-1118:
/// Len and a List "Size", the Size row cut off). The new looks show a second input's row, so that what scrolls there
/// can be read.
fn resting_h() -> f32 {
    let inputs = if noshape_ui::floating() { 2. } else { 1. };
    title_h() + inputs * row_h() + room() + 1.
}

/// How much more readily than the lists under it the box gets lower.
const GIVES_WAY: f32 = 1000.;

/// The height the list under the box keeps: three rows.
pub fn list_keeps() -> f32 {
    3. * crate::ui::row_h()
}

#[derive(Clone)]
struct SplitterDrag;

impl Render for SplitterDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

// New: the rows, the fields and the split button end where the filter box under them does, and the names start on the line
// of the list's title.
fn end() -> f32 {
    if noshape_ui::floating() { 0. } else { 5. }
}

fn name_side() -> Pixels {
    if noshape_ui::floating() { noshape_ui::text_inset() } else { noshape_ui::room(5.) }
}

fn label(input: &ConfigInput) -> Div {
    div()
        .debug_selector(|| format!("cfgbox-label-{}", input.id))
        .min_w_0()
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_secondary())
        .child(crate::ui::user_text(input.name.clone()))
}

/// Live cfglabel-1120: no label column: the label is its text + 5 px each side, cut with an ellipsis (no wrap, no
/// tooltip) when the field needs the room; the field takes the rest, a Variable's at least 100 px. `mark` follows the
/// value (live part-studio/535), in New the name, since the fields end in one line there.
pub fn row(input: &ConfigInput, mark: Option<AnyElement>, control: AnyElement) -> Div {
    let field = div()
        .debug_selector(|| format!("cfgbox-field-{}", input.id))
        .when(!matches!(input.kind, ConfigInputKind::Checkbox { .. }), |d| crate::ui_script::mark(d, || format!("config_param:{}", input.name)))
        .child(control);
    if noshape_ui::floating() {
        return noshape_ui::config_box_row(label(input), mark, field);
    }
    let field_min = if matches!(input.kind, ConfigInputKind::Variable { .. }) { 100. } else { 0. };
    let name = label(input).px(noshape_ui::room(5.)).truncate();
    h_flex().form_row().min_h(px(row_h())).child(name).child(field.flex_1().min_w(px(field_min))).children(mark)
}

/// A checkbox input's row where it is a switch: the switch ends the row, which takes the click as a whole.
pub fn switch_row(input: &ConfigInput, id: SharedString, on: bool, mark: Option<AnyElement>, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Div {
    let name = h_flex().gap(px(noshape_ui::t().space.xs)).child(label(input)).children(mark);
    let row = crate::ui::os_checkbox_focused(id.clone(), name, on, false).debug_selector(move || id.to_string()).on_click(click);
    h_flex().min_h(px(row_h())).child(crate::ui_script::mark(row, || format!("config_param:{}", input.name)))
}

impl ConfigBox {
    /// Whether the inputs need more than the box's height (its scrollbar shows).
    pub fn overflows(&self) -> bool {
        self.overflow.get()
    }

    /// The box, kept in the view's `state`.
    pub fn render<T: 'static>(&self, title: Div, rows: Vec<Div>, state: fn(&mut T) -> &mut ConfigBox, cx: &mut Context<T>) -> AnyElement {
        let height = (rows.len() > 1).then(resting_h);
        let overflow = self.overflow.get();
        // New: the scrollbar stands in the panel's room.
        let new = noshape_ui::floating();
        let bar_room = px(if new { noshape_ui::t().space.sm } else { 0. });
        // Live cfglabel-1120: the inputs are a pane under the title, rows 2 px in and 5 px short of the pane's right
        // edge, Chrome's scrollbar there once they overflow (rows x 42..220, the panel at x 40..245).
        // Live (183): the space under the last input is a row, so a pane it fits doesn't scroll for it.
        let col = v_flex()
            .shares_rows()
            .pl(noshape_ui::nudge(2.))
            .pr(if new { bar_room } else { px(end() + if overflow { NATIVE_SCROLLBAR_WIDTH } else { 0. }) })
            .children(rows)
            .child(div().flex_none().h(px(room())));
        let (scroll, flag, entity) = (self.scroll.clone(), self.overflow.clone(), cx.entity_id());
        let pane = match self.height.or(height) {
            Some(h) => div()
                .relative()
                .mr(-bar_room)
                .h(px((h - title_h() - 1.).max(0.)))
                .min_h_0()
                .child(col.id("cfg-box-inputs").size_full().overflow_y_scroll().track_scroll(&self.scroll))
                .map(|d| if new { d.vertical_scrollbar(&self.scroll) } else { d.when(overflow, |d| d.child(native_scrollbar(&self.scroll, cx))) })
                .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<NativeThumbDrag>, window, cx| {
                    native_scrollbar_drag(&state(this).scroll, e.event.position.y);
                    window.refresh();
                    cx.notify();
                }))
                .child(
                    // Known once laid out: drawn again with (or without) the scrollbar.
                    canvas(
                        move |_, _, cx| {
                            let o = scroll.max_offset().y > noshape_ui::hairline() / 2.;
                            if o != flag.get() {
                                flag.set(o);
                                cx.notify(entity);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
                .into_any_element(),
            None => {
                self.overflow.set(false);
                col.mr(-bar_room).into_any_element()
            }
        };
        v_flex()
            .id("cfg-box")
            .debug_selector(|| "cfg-box".into())
            .relative()
            // As high as the lists under it leave it room for.
            .map(|d| if self.height.or(height).is_some() { d.flex_shrink(GIVES_WAY).min_h(px(title_h() + 1.)) } else { d.flex_none() })
            // Live cfglabel-1120 (qa psui5): title and rows end 5 px further in than the panel's other boxes (the
            // split button 10 px from the border, rows to x 220 in a 205 px panel); the line runs full width.
            .pr(noshape_ui::nudge(5.))
            .mb(px(noshape_ui::row_gap(0.)))
            .border_b_1()
            .border_color(noshape_ui::role::border_subtle())
            .child(title.flex_none().pl(name_side()).pr(px(end())).pt(noshape_ui::nudge(5.)).pb(px(noshape_ui::row_gap(0.))).h(px(title_h())))
            .child(pane)
            // Live (dom/cursor-rows.json): the line under the block is a `row-resize` splitter (≈8 px). Its least is
            // the bare title row; it can grow past the inputs (blank space). Double-click does nothing.
            .child(
                div()
                    .id("cfg-box-splitter")
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(noshape_ui::spaced(-4.))
                    .h(BOX_GRIP)
                    .cursor(CursorStyle::ResizeRow)
                    .on_drag(SplitterDrag, |_, _, _, cx| cx.new(|_| SplitterDrag)),
            )
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<SplitterDrag>, window, cx| {
                let least = title_h() + 1.;
                let max = (f32::from(window.viewport_size().height - e.bounds.top()) - 100.).max(least);
                let h = f32::from(e.event.position.y - e.bounds.top()).round().clamp(least, max);
                let state = state(this);
                if state.height != Some(h) {
                    state.height = Some(h);
                    cx.notify();
                }
            }))
            .into_any_element()
    }
}
