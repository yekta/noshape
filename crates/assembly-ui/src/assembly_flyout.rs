//! A mate row's flyout (live2 asm-feel 11-17 (1), errors-1119 lo): the row's tooltip, right of the list and centred on
//! the row, 228 px wide or as wide as its title: the mate's name and state bold over `#D0DBE5`, then its parameters
//! read-only as in its dialog, a value grey on its field's line (only the type while they are all at their defaults). The next row's replaces it at once (a warm tooltip).

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// How long after the pointer arrives live's flyout starts to show.
const LIVE_SHOW_DELAY: std::time::Duration = std::time::Duration::from_millis(110);
const WIDTH: f32 = 228.;
const HEAD_H: f32 = 26.;
const ROW_H: f32 = 26.;
const PAD: f32 = 4.;
/// The flyout's widest (live errors-1123 mates: a longer title wraps, its bar 400 px wide and 44 px high on two lines).
const MAX_W: f32 = 400.;
const HEAD_LINE: f32 = 18.;
/// The body's left edge and a read-only field's width (live2 errors-1119 lo: "Revolute" 11 px in, its line 212 px).
const BODY_X: f32 = 11.;
const FIELD_W: f32 = 212.;

/// A read-only field's width: the flyout's in the new look, whose title may be wider than live's field.
fn field_width(field: Div) -> Div {
    if noshape_ui::floating() { field.w_full().min_w(px(FIELD_W)) } else { field.w(px(FIELD_W)) }
}

/// One read-only row of the flyout's body.
#[derive(Clone, Debug, PartialEq)]
pub enum FlyRow {
    Text(String),
    Check(String, bool),
    /// A name and its value in a field ("Size", "Large").
    Value(String, String),
}

pub struct MateFlyout {
    head: SharedString,
    rows: Vec<FlyRow>,
    /// The row's bounds.
    anchor: Bounds<Pixels>,
    /// What live's recorder reads of it.
    note: String,
}

impl MateFlyout {
    /// The flyout's height: the header (`head_lines` lines) and the body's rows.
    fn height(&self, head_lines: usize) -> Pixels {
        let body = if self.rows.is_empty() { px(0.) } else { noshape_ui::item_height(ROW_H) * self.rows.len() as f32 + noshape_ui::spaced(PAD) * 2. };
        noshape_ui::item_height(HEAD_H) + noshape_ui::text_line(HEAD_LINE) * head_lines.saturating_sub(1) as f32 + body
    }
}

impl Render for MateFlyout {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // (Never over an open menu, as the app's other tooltips.)
        if crate::os_menu::open_in(window, cx) {
            return div();
        }
        crate::ui_script::note_tooltip(&self.note);
        let ink = noshape_ui::role::text_primary();
        let check = |on: bool| {
            div().size(noshape_ui::glyph_step(13.)).flex_none().border_1().border_color(noshape_ui::role::border_strong()).rounded(noshape_ui::corner(2.)).bg(noshape_ui::role::surface_panel()).flex().items_center().justify_center().when(on, |d| d.child(div().size(noshape_ui::dot(7.)).bg(noshape_ui::role::assembly_dot()))).map(|d| noshape_ui::check_read(d, on))
        };
        let body = (!self.rows.is_empty()).then(|| {
            div().py(noshape_ui::spaced(PAD)).pl(noshape_ui::tip_side(BODY_X)).pr(noshape_ui::tip_side(PAD)).bg(noshape_ui::role::surface_panel()).map(noshape_ui::tip_under).flex().flex_col().children(self.rows.iter().map(|r| match r {
                FlyRow::Text(t) => div()
                    .debug_selector(|| "mate-flyout-field".into())
                    .h(noshape_ui::item_height(ROW_H))
                    .map(field_width)
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(noshape_ui::role::text_hint())
                    .child(crate::ui::user_text(t.clone()))
                    .into_any_element(),
                FlyRow::Value(name, value) => div()
                    .h(noshape_ui::item_height(ROW_H))
                    .map(field_width)
                    .flex()
                    .items_center()
                    .gap(noshape_ui::between(6.))
                    .text_size(noshape_ui::text_step(13.))
                    .child(div().flex_1().min_w_0().truncate().child(crate::ui::user_text(name.clone())))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .border_b_1()
                            .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                            .text_color(noshape_ui::role::text_hint())
                            .child(crate::ui::user_text(value.clone())),
                    )
                    .into_any_element(),
                FlyRow::Check(t, on) => div().h(noshape_ui::item_height(ROW_H)).flex().items_center().gap(noshape_ui::between(6.)).text_size(noshape_ui::text_step(14.)).child(check(*on)).child(t.clone()).into_any_element(),
            }))
        });
        // A name-only tip (an instance row's) is as wide as its text (live2 13:05: "Part 1 <1>" 63 wide).
        // The theme's font, as the app's other tooltips: a tooltip view doesn't inherit it, and the fallback has no
        // bold face (live2 recheck-1119 (7): the title read regular).
        let content = div()
            .debug_selector(|| "mate-flyout".into())
            .font_family(cx.theme().font_family.clone())
            .when(!self.rows.is_empty(), |d| d.min_w(px(WIDTH)))
            .max_w(px(MAX_W))
            .whitespace_nowrap()
            .text_size(noshape_ui::text_step(12.))
            .text_color(ink)
            .shadow(noshape_ui::control_shadow(1., 2., 0.2))
            .map(noshape_ui::tip_edge)
            .child(div().min_h(noshape_ui::item_height(HEAD_H)).py((noshape_ui::item_height(HEAD_H) - noshape_ui::text_line(HEAD_LINE)) / 2.).px(noshape_ui::tip_side(PAD)).flex().items_center().whitespace_normal().bg(noshape_ui::role::border_pane()).font_weight(noshape_ui::bold()).map(|d| noshape_ui::tip_top(d, self.rows.is_empty())).line_height(noshape_ui::text_line(HEAD_LINE)).child(div().debug_selector(|| "mate-flyout-title".into()).min_w_0().child(crate::ui::user_text(self.head.clone()))))
            .children(body);
        // (Bold runs ~6 % wider than the regular face text_width measures.)
        let head_lines = (crate::ui::text_width(window, &self.head, 12.) * 1.06 / (MAX_W - 2. * f32::from(noshape_ui::tip_side(PAD)))).ceil().max(1.) as usize;
        let a = self.anchor;
        let at = point(a.right() + noshape_ui::spaced(3.), a.center().y - self.height(head_lines) / 2.);
        div().child(anchored().position(at).snap_to_window().child(content))
    }
}

/// An instance row's tooltip (live2 asm-feel2 (a)): its name alone, in the flyout's place and look, cut off or not.
pub fn with_row_tip(row: Stateful<Div>, text: String) -> Stateful<Div> {
    with_mate_flyout(row, text.clone(), Vec::new(), text)
}

/// An instance row's: its name, and under it a row for each of its configuration inputs (live hm1227-asm-config-tip),
/// looked up when the tooltip shows.
pub fn with_instance_tip(row: Stateful<Div>, text: String, inputs: impl Fn(&App) -> Vec<FlyRow> + 'static) -> Stateful<Div> {
    with_flyout(row, move |cx| {
        let rows = inputs(cx);
        let note = rows.iter().fold(text.clone(), |note, row| match row {
            FlyRow::Value(name, value) => format!("{note} {name} {value}"),
            FlyRow::Text(name) | FlyRow::Check(name, _) => format!("{note} {name}"),
        });
        (text.clone(), rows, note)
    })
}

/// Gives a mate row its flyout: `head` ("Revolute 1 (Hidden)"), the body's `rows`, and `note`, what the recorder
/// reads.
pub fn with_mate_flyout(row: Stateful<Div>, head: String, rows: Vec<FlyRow>, note: String) -> Stateful<Div> {
    with_flyout(row, move |_| (head.clone(), rows.clone(), note.clone()))
}

fn with_flyout(row: Stateful<Div>, content: impl Fn(&App) -> (String, Vec<FlyRow>, String) + 'static) -> Stateful<Div> {
    let anchor: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let a2 = anchor.clone();
    row.relative()
        .child(canvas(move |b, _, _| a2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .tooltip(move |_, cx| {
            let ((head, rows, note), anchor) = (content(cx), anchor.get());
            cx.new(|_| MateFlyout { head: head.into(), rows, anchor, note }).into()
        })
        .tooltip_show_delay(crate::ui::tip_delay(LIVE_SHOW_DELAY))
        // A clicked row shows its tooltip again by the still pointer (live asm418-two-rows-menu s9: "Part 2 <1>").
        .tooltip_after_press()
}
