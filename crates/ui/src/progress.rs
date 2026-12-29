use crate::{floating, layers, paint, t};
use gpui_kit::{Animation, AnimationExt as _, Div, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, PathBuilder, Pixels, Point, SharedString, Styled as _, Window, canvas, div, fill, point, px, size};
use noshape_theme::{ArcEnds, ProgressLook};
use std::f32::consts::TAU;
use std::time::Duration;

/// One turn of the spinner.
pub const SPINNER_TURN: Duration = Duration::from_millis(1100);

/// The spinner's arcs at `t` (0 to 1) into a turn, drawn in order: (from, to radians clockwise from 3 o'clock, colour):
/// the whole ring, then the quarter turning with it.
pub fn spinner_arcs(look: &ProgressLook, at: f32) -> [(f32, f32, Hsla); 2] {
    let start = at * TAU - TAU / 4.;
    [(0., TAU, paint(look.ring)), (start, start + TAU / 4., paint(look.arc))]
}

/// The one spinner, in a `side` px box.
pub fn spinner(side: f32) -> impl IntoElement {
    let look = &t().progress;
    let radius = side * look.radius;
    let width = line_width(look, side);
    let round = look.ends == ArcEnds::Round;
    div().size(px(side)).flex_none().with_animation(SharedString::from(format!("pending-spinner-{side}")), Animation::new(SPINNER_TURN).repeat(), move |d, at| {
        d.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let [ring, arc] = spinner_arcs(look, at);
                    for (from, to, color) in [ring, arc] {
                        paint_arc(bounds.center(), radius, width, from, to, color, window);
                    }
                    if round {
                        for end in [arc.0, arc.1] {
                            paint_end(on_ring(bounds.center(), radius, end), width, arc.2, window);
                        }
                    }
                },
            )
            .size_full(),
        )
    })
}

fn on_ring(center: Point<Pixels>, radius: f32, angle: f32) -> Point<Pixels> {
    point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
}

fn paint_arc(center: Point<Pixels>, radius: f32, width: f32, from: f32, to: f32, color: Hsla, window: &mut Window) {
    let steps = 48;
    let mut line = PathBuilder::stroke(px(width));
    for i in 0..=steps {
        let p = on_ring(center, radius, from + (to - from) * i as f32 / steps as f32);
        if i == 0 { line.move_to(p) } else { line.line_to(p) }
    }
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

fn paint_end(center: Point<Pixels>, width: f32, color: Hsla, window: &mut Window) {
    let bounds = gpui_kit::Bounds::centered_at(center, size(px(width), px(width)));
    window.paint_quad(fill(bounds, color).corner_radii(px(width / 2.)));
}

/// How wide the ring of a [`spinner`] in a `side` px box is, its line included.
fn ring_width(look: &ProgressLook, side: f32) -> f32 {
    2. * side * look.radius + line_width(look, side)
}

fn line_width(look: &ProgressLook, side: f32) -> f32 {
    (side * look.radius * look.stroke).max(1.5)
}

/// The spinner over the 3D view, on a ground of its own.
pub fn view_spinner() -> Div {
    let look = &t().progress;
    let side = (ring_width(look, look.view) + 2. * look.pill_room).round();
    div()
        .debug_selector(|| "view-spinner".into())
        .size(px(side))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(look.pill_radius.min(side / 2.)))
        .bg(paint(look.pill))
        .shadow(layers(&look.pill_shadow))
        .child(spinner(look.view))
}

/// What is being computed, in a row over the 3D view. Classic keeps the row's own ground.
pub fn progress_note(row: Div) -> Div {
    if !floating() {
        return row;
    }
    let look = &t().progress;
    row.rounded(px(look.pill_radius)).bg(paint(look.pill)).shadow(layers(&look.pill_shadow)).text_color(paint(look.ink))
}

/// A page or view that is loading: the large spinner and what it is doing.
pub fn loading(message: impl Into<SharedString>) -> Div {
    let look = &t().progress;
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(spinner(look.large))
        .child(div().mt(px(look.gap - look.lift)).text_size(px(look.text)).text_color(paint(look.ink)).child(message.into()))
}

/// How far something is, `share` from 0 to 1.
pub fn progress_bar(share: f32) -> Div {
    let look = &t().progress;
    let radius = px(look.bar_height / 2.);
    let done = div().h_full().rounded(radius).bg(paint(look.bar_fill)).w(px(look.bar_width * share.clamp(0., 1.)));
    div().flex_none().w(px(look.bar_width)).h(px(look.bar_height)).rounded(radius).bg(paint(look.bar_track)).child(done)
}
