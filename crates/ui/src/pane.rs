//! Pieces of a studio's side panes that a screen lays out itself: laid over its own look, they leave Classic as it is.

use crate::{apart_across, medium, paint, shadow, t};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, InteractiveElement as _, Stateful, Styled, px, relative};
use noshape_theme::TabStyle;

/// The row a pane's tabs stand in: Current document | Other documents.
pub fn page_tabs<E: Styled>(row: E) -> E {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return row;
    }
    let line = px(t.space.xxs);
    row.joined().w_auto().mx(px(t.space.sm)).my(px(t.space.xs)).p(line).gap_0().border_0().rounded(px(t.radius.control)).bg(paint(t.segment.track))
}

/// One of the tabs in [`page_tabs`].
pub fn page_tab(tab: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return tab;
    }
    let hover = paint(t.state.hover);
    apart_across(tab, 0.)
        .flex()
        .w_auto()
        .flex_1()
        .min_w_0()
        .h_full()
        .min_h(px(t.size.control_small))
        .items_center()
        .justify_center()
        .py_0()
        .px(px(t.space.xs))
        .border_0()
        .rounded(px(t.radius.control - t.space.xxs))
        .line_height(relative(t.font.line.normal))
        .font_weight(medium())
        .text_color(paint(if on { t.text.primary } else { t.text.secondary }))
        .when(on, |d| d.bg(paint(t.segment.thumb)).shadow(shadow(|s| &s.control)))
        .when(!on, |d| d.hover(move |d| d.bg(hover)))
}

/// A filter or switch of a pane, `on` while it holds.
pub fn page_toggle(cell: Stateful<Div>, on: bool) -> Stateful<Div> {
    let t = t();
    if t.form.tabs == TabStyle::Underlined {
        return cell;
    }
    cell.shadow(Vec::new()).when(on, |d| d.bg(paint(t.shell.rail_on)))
}
