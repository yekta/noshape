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
