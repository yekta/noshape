//! A text field shows what is typed: put through any of the look's own helpers, in every theme, its text has the field's
//! width. The fields on the screens are checked by every UI test that draws one (`text-room` in ui-test-support).

use crate::*;
use gpui::TestAppContext;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, VisualTestContext, Window, WindowOptions, div, px};

/// A name and what it does to a field.
type Look = (&'static str, fn(Input) -> Input);

const LOOKS: [Look; 9] = [
    ("as it is", |field| field),
    ("input_box", input_box),
    ("line_box", line_box),
    ("field_inside", field_inside),
    ("page_input", |field| page_input(field, false)),
    ("appearance_input", appearance_input),
    ("cell_editor", |field| cell_editor(field, true, gpui_kit::transparent_black())),
    ("button_scale", button_scale),
    ("document_name", document_name),
];

const HEIGHTS: [Look; 3] =
    [("no height", |field| field), ("the kit's height", |field| field.h(px(30.))), ("a style's height", |field| Styled::h(field, px(30.)))];

/// Every look at every height, each in a field 200 px wide.
struct Fields(Vec<Entity<InputState>>);

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let looks = LOOKS.iter().flat_map(|look| HEIGHTS.iter().map(move |height| (look.1, height.1)));
        let fields = looks.zip(&self.0).map(|((look, height), state)| div().w(px(200.)).child(look(height(Input::new(state)))));
        div().flex().flex_col().children(fields)
    }
}

#[gpui::test]
fn a_field_has_room_for_its_text_in_every_look(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::init);
    for theme in ["light", "dark", "classic-light", "classic-dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let open = |window: &mut Window, cx: &mut gpui_kit::App| {
                let count = LOOKS.len() * HEIGHTS.len();
                let states = (0..count).map(|_| cx.new(|cx| InputState::new(window, cx).placeholder("Search"))).collect();
                cx.new(|_| Fields(states))
            };
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), open)).unwrap();
            let view = window.root(cx).unwrap();
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let rooms: Vec<f32> = cx.update(|_, cx| {
                let states = &view.read(cx).0;
                states.iter().map(|s| s.read(cx).text_bounds().map_or(0., |b| f32::from(b.size.width))).collect()
            });
            for (i, room) in rooms.iter().enumerate() {
                let (look, height) = (LOOKS[i / HEIGHTS.len()].0, HEIGHTS[i % HEIGHTS.len()].0);
                assert!(*room > 150., "{theme}: {look} with {height} leaves the text {room} px of 200");
            }
        });
    }
}
