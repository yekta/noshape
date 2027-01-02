//! The popup that finds a tool by its name: a field, the found tools beside what the chosen one does, a line of help.
//! Each part is given as the screen draws it in Classic, which keeps it.

use crate::{floating, form_edge, paint, t, text_inset};
use gpui_kit::{Div, InteractiveElement as _, Stateful, Styled, px, transparent_black};

pub fn finder<E: Styled + InteractiveElement>(frame: E) -> E {
    let frame = form_edge(frame);
    if floating() { frame.bg(paint(t().surface.panel)) } else { frame }
}

/// The room around its field.
pub fn finder_field(line: Div) -> Div {
    if floating() { line.bg(transparent_black()).p(px(t().form.pad)) } else { line }
}

/// Its tools and what the chosen one does, side by side; also a line said in their place.
pub fn finder_body(body: Div) -> Div {
    if !floating() {
        return body;
    }
    let t = t();
    body.px(px(t.form.pad)).pt(px(0.)).pb(px(t.form.pad)).gap(px(t.space.lg))
}

/// A tool's row: its fill starts where the field does, its icon and keys stand off the fill's ends.
pub fn finder_row(row: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let t = t();
    row.mx(px(-t.row.side)).px(px(t.row.side + t.space.sm))
}

/// The caps of a tool's keys.
pub fn finder_keys(caps: Div) -> Div {
    if floating() { caps.gap(px(t().space.xxs)) } else { caps }
}

/// What the chosen tool does: bare text, off the popup's edge as the rows' names are.
pub fn finder_detail(detail: Div) -> Div {
    if floating() { detail.px(text_inset()).pt(px(t().space.xs)).gap(px(t().space.sm)).line_height(gpui_kit::relative(t().font.line.normal)) } else { detail }
}

/// The help at its bottom: on the popup's own ground, without a band; it starts with bare text and ends with a button.
pub fn finder_foot(bar: Div) -> Div {
    if !floating() {
        return bar;
    }
    let t = t();
    bar.bg(transparent_black()).h_auto().pl(px(t.form.pad) + text_inset()).pr(px(t.form.pad)).pb(px(t.form.pad)).gap(px(t.space.xs))
}

/// The names the search may stand for.
pub fn finder_guesses(row: Div) -> Div {
    if !floating() {
        return row;
    }
    let t = t();
    row.joined().pl(px(t.form.pad) + text_inset()).pr(px(t.form.pad)).pt(px(0.)).pb(px(t.space.md)).gap(px(t.space.sm))
}
