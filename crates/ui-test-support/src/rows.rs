//! A pointer going down a form pixel by pixel: every pixel of it is one row's (docs/DESIGN.md "No dead space between
//! neighbours").

use gpui::{Bounds, Modifiers, Pixels, VisualTestContext, point, px};

/// A row of a form: where what takes its presses is drawn, and the first and last place on the pointer's way down that
/// it takes.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub place: Bounds<Pixels>,
    pub first: Pixels,
    pub last: Pixels,
}

/// The rows a pointer going straight down from `from` to `to` meets, and the places where none or more than one answers.
pub fn down(cx: &mut VisualTestContext, x: Pixels, from: Pixels, to: Pixels) -> (Vec<Row>, Vec<String>) {
    let (mut rows, mut faults) = (Vec::<Row>::new(), Vec::new());
    let mut y = from + px(0.5);
    while y < to {
        cx.simulate_mouse_move(point(x, y), None, Modifiers::default());
        let here = cx.update(|window, _| window.row_controls_at(point(x, y)));
        match here[..] {
            [place] => match rows.last_mut().filter(|row| row.place == place) {
                Some(row) => row.last = y,
                None => rows.push(Row { place, first: y, last: y }),
            },
            _ => faults.push(format!("{} rows at {y:?}", here.len())),
        }
        y += px(1.);
    }
    (rows, faults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, TestAppContext, Window, div, size};

    #[derive(Clone, Copy, PartialEq)]
    enum Part {
        /// It takes a click.
        Control,
        /// It only changes the pointer's shape.
        Pointer,
        /// It only watches the presses on what is in it or under it.
        Watcher,
        Row,
        Break,
    }

    /// Parts of a form of 200 by 200, each at its place; `inner`: in a form of its own in the form.
    struct Form {
        parts: Vec<([f32; 4], Part)>,
        inner: bool,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let parts = self.parts.iter().enumerate().map(|(i, ([x, y, w, h], part))| -> AnyElement {
                let place = div().absolute().left(px(*x)).top(px(*y)).w(px(*w)).h(px(*h));
                match part {
                    Part::Control => place.id(i).on_click(|_, _, _| {}).into_any_element(),
                    Part::Pointer => place.cursor_pointer().into_any_element(),
                    Part::Watcher => place.capture_any_mouse_down(|_, _, _| {}).into_any_element(),
                    Part::Row => place.form_row().into_any_element(),
                    Part::Break => place.row_break().into_any_element(),
                }
            });
            let form = div().relative().w(px(200.)).h(px(200.)).shares_rows().children(parts);
            if self.inner { div().w(px(200.)).h(px(200.)).shares_rows().child(form) } else { form }
        }
    }

    fn at([x, y, w, h]: [f32; 4]) -> Bounds<Pixels> {
        Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) }
    }

    /// Where each part is reached by the pointer.
    fn shared(cx: &mut TestAppContext, parts: &[([f32; 4], Part)], inner: bool) -> Vec<Bounds<Pixels>> {
        let parts = parts.to_vec();
        let count = parts.len();
        let window = cx.add_window(move |_, _| Form { parts, inner });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let areas = cx.pointer_areas();
        areas[areas.len() - count..].to_vec()
    }

    fn assert_shared(cx: &mut TestAppContext, parts: &[([f32; 4], Part)], areas: &[[f32; 4]]) {
        let areas: Vec<_> = areas.iter().copied().map(at).collect();
        for inner in [false, true] {
            assert_eq!(shared(cx, parts, inner), areas, "in a form of its own: {inner}");
        }
    }

    #[gpui::test]
    fn neighbours_meet_in_the_middle_and_the_ends_reach_the_edge(cx: &mut TestAppContext) {
        let parts = [([8., 8., 184., 32.], Part::Control), ([100., 48., 92., 32.], Part::Control), ([8., 160., 184., 32.], Part::Control)];
        assert_shared(cx, &parts, &[[8., 0., 184., 44.], [100., 44., 92., 40.], [8., 156., 184., 44.]]);
    }

    #[gpui::test]
    fn a_row_answers_with_its_largest_control(cx: &mut TestAppContext) {
        let (row, arrow, field, button) = ([8., 20., 184., 52.], [60., 20., 16., 16.], [8., 40., 150., 32.], [164., 44., 24., 24.]);
        let parts = [(row, Part::Row), (arrow, Part::Control), (field, Part::Control), (button, Part::Control)];
        assert_shared(cx, &parts, &[row, arrow, [8., 16., 184., 60.], button]);
    }

    #[gpui::test]
    fn a_rows_control_may_reach_past_its_end(cx: &mut TestAppContext) {
        let (row, field) = ([8., 20., 184., 40.], [58., 24., 142., 32.]);
        assert_shared(cx, &[(row, Part::Row), (field, Part::Control)], &[row, [8., 16., 192., 48.]]);
    }

    #[gpui::test]
    fn a_control_that_reaches_over_the_next_rows_place_shares_no_point_with_it(cx: &mut TestAppContext) {
        let (left, right) = ([40., 24., 70., 32.], [150., 24., 42., 32.]);
        let parts = vec![([8., 20., 92., 40.], Part::Row), (left, Part::Control), ([100., 20., 92., 40.], Part::Row), (right, Part::Control)];
        let window = cx.add_window(move |_, _| Form { parts, inner: false });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        // The left row's control on its own place, over and under it the row drawn later.
        let (rows, faults) = down(&mut cx, px(105.), px(16.), px(64.));
        let met: Vec<_> = rows.iter().map(|row| (row.place, row.first, row.last)).collect();
        assert!(faults.is_empty(), "{faults:?} in {met:?}");
        assert_eq!(met, [(at(right), px(16.5), px(23.5)), (at(left), px(24.5), px(55.5)), (at(right), px(56.5), px(63.5))]);
    }

    #[gpui::test]
    fn a_break_is_reached_and_stays_dead(cx: &mut TestAppContext) {
        let line = [0., 60., 200., 1.];
        let parts = [([8., 20., 184., 32.], Part::Control), (line, Part::Break), ([8., 69., 184., 32.], Part::Control)];
        assert_shared(cx, &parts, &[[8., 16., 184., 44.], line, [8., 61., 184., 44.]]);
    }

    #[gpui::test]
    fn a_headers_button_keeps_its_size_and_the_first_row_reaches_up_to_the_header(cx: &mut TestAppContext) {
        let (header, close) = ([0., 0., 200., 40.], [164., 6., 28., 28.]);
        let parts = [(header, Part::Break), (close, Part::Control), ([8., 48., 184., 32.], Part::Control)];
        assert_shared(cx, &parts, &[header, close, [8., 40., 184., 44.]]);
    }

    #[gpui::test]
    fn what_shares_a_controls_edge_grows_with_it(cx: &mut TestAppContext) {
        let button = [20., 26., 20., 20.];
        let parts = [([8., 20., 184., 32.], Part::Control), ([9., 21., 182., 30.], Part::Pointer), ([170., 20., 20., 16.], Part::Pointer), (button, Part::Pointer)];
        assert_shared(cx, &parts, &[[8., 16., 184., 40.], [8., 16., 184., 40.], [170., 16., 20., 20.], button]);
    }

    #[gpui::test]
    fn what_only_watches_a_press_keeps_no_row_away(cx: &mut TestAppContext) {
        let parts = vec![([8., 20., 184., 32.], Part::Control), ([0., 52., 200., 50.], Part::Watcher), ([8., 60., 184., 32.], Part::Control)];
        let window = cx.add_window(move |_, _| Form { parts, inner: false });
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let (rows, faults) = down(&mut cx, px(100.), px(20.), px(92.));
        assert!(faults.is_empty() && rows.len() == 2, "{faults:?} in {rows:?}");
        assert_eq!((rows[0].last, rows[1].first), (px(55.5), px(56.5)));
    }
}
