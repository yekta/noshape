//! Onshape-styled widgets used outside the Part Studio chrome: the buttons
//! and Bootstrap-style modal dialogs of Onshape's documents page and
//! document dialogs, info boxes, and the single-color glyphs of the
//! documents page. Colors and sizes are from the live Onshape captures in
//! /root/onshape-research/live/documents/ and docs/ONSHAPE_UI_SPEC.md §4.

use crate::os_menu::OsMenu;

/// A click callback shared between menu rows (`os_menu::OsMenuItem::Item`).
pub type ClickHandler = std::rc::Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::{Dialog, DialogClose};
use gpui_kit::component::{Icon, Selectable as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use noshape_ui::Picking;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

/// A dialog's lines, over and under its body.
pub fn modal_rule() -> gpui_kit::Hsla {
    noshape_ui::paint(noshape_ui::t().modal.rule)
}

// Documents-page glyphs on Onshape's 20-unit grid, drawn as masks.
pub const GLYPH_OWNED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><circle cx="10" cy="10" r="8.3" fill="none" stroke="currentColor" stroke-width="1.4"/><circle cx="10" cy="6.8" r="2.6"/><path d="M3.7 14.7c1.1-2.4 3.5-3.9 6.3-3.9s5.2 1.5 6.3 3.9a7.9 7.9 0 0 1-12.6 0z"/></svg>"#;
pub const GLYPH_RECENT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor"><circle cx="10" cy="10" r="7.25" stroke-width="1.5"/><path d="M10 6v4.6l3 3" stroke-width="1.1"/></svg>"#;
pub const GLYPH_FOLDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-linejoin="round"><path d="M1.5 3.5h6.6l1.6 2h8.8v11h-17z"/></svg>"#;
/// A folder set as a library (live 2497: the folder with books in it).
pub const GLYPH_FOLDER_LIBRARY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-linejoin="round"><path d="M1.5 3.5h6.6l1.6 2h8.8v11h-17z"/><path d="M6.3 9.4h2v5h-2zm3.3-1h2v6h-2zm3.3 1h2v5h-2z" fill="currentColor" stroke="none"/></svg>"#;
/// The folder filled (the dark theme's tab bar).
pub const GLYPH_FOLDER_FILLED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor" stroke="currentColor" stroke-linejoin="round"><path d="M1.5 3.5h6.6l1.6 2h8.8v11h-17z"/></svg>"#;
/// Onshape's 10 px section toggles (`svg-icon-expanded` / collapsed).
pub const GLYPH_EXPANDED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"><path d="M.95 3 5 6.85 9.05 3"/></svg>"#;
/// An edited field's or row's corner mark (Properties, live q2962: a 15 px triangle at the top left).
pub const GLYPH_DIRTY_CORNER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 15 15" fill="currentColor"><path d="M0 0h15L0 15z"/></svg>"#;
pub const GLYPH_COLLAPSED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8"><path d="M3 .95 6.85 5 3 9.05"/></svg>"#;
/// Onshape's overflow "•••" (`svg-icon-overflow`, 20 px).
pub const GLYPH_OVERFLOW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><circle cx="3" cy="10" r="2"/><circle cx="10" cy="10" r="2"/><circle cx="17" cy="10" r="2"/></svg>"#;
pub const GLYPH_WORKSPACE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.4"><circle cx="7" cy="5.6" r="3.5"/><path d="M7 9v3.6"/></svg>"#;
pub const GLYPH_SORT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M4 3h3v9h1.8l-3.3 4.6L2.2 12H4zM10 3h8v3h-8zm0 5h8v3h-8zm0 5h8v3h-8z"/></svg>"#;
pub const GLYPH_GRIP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><circle cx="4.4" cy="6.9" r="1.5"/><circle cx="9.4" cy="6.9" r="1.5"/><circle cx="14.4" cy="6.9" r="1.5"/><circle cx="4.4" cy="11.9" r="1.5"/><circle cx="9.4" cy="11.9" r="1.5"/><circle cx="14.4" cy="11.9" r="1.5"/></svg>"#;
pub const GLYPH_PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M8.57 1.43h2.86v17.14H8.57z"/><path d="M1.43 8.57h17.14v2.86H1.43z"/></svg>"#;
pub const GLYPH_CREATED: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M1.7 1.7h12.3l4.3 4.5v12.1H1.7z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>"#;
pub const GLYPH_TRASH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><mask id="glyph_trash-m"><rect width="20" height="20" fill="#fff"/><path d="m6 6.8.7 8.2M9.5 6.8V15m3.5-8.2-.7 8.2" stroke="#000" stroke-linecap="round"/></mask><path d="M6 4V3.2C6 2.5 6.5 2 7.2 2h4.6c.7 0 1.2.5 1.2 1.2V4h-1V3H7v1z"/><path d="M3 4h13v1H3zm.8 1h11.4l-.8 12a1 1 0 0 1-1 .9H5.6a1 1 0 0 1-1-.9z" mask="url(#glyph_trash-m)"/></svg>"##;
pub const GLYPH_DOCUMENT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M1.5 1.5h12.3l4.7 4.8v12.2h-17zm12 0v5h5" fill="none" stroke="currentColor"/><path d="M10 7.2 14.5 9.8 10 12.4 5.5 9.8z" fill-opacity=".5"/><path d="M5.5 9.8 10 12.4v4.4l-4.5-2.6z"/><path d="M14.5 9.8 10 12.4v4.4l4.5-2.6z" fill-opacity=".75"/></svg>"#;
pub const GLYPH_OPEN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M10 2.1 15.6 8H12v6H8V8H4.4zM2 16h16v2H2z"/></svg>"#;
pub const GLYPH_HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="m10 1 4 4V2h3v6l2 2v9h-7v-6H8v6H1v-9z"/></svg>"#;
pub const GLYPH_BACK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="M11.4 4.4 6.6 10l4.8 5.6"/></svg>"#;
pub const GLYPH_SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-linecap="round"><circle cx="7.7" cy="7.7" r="5.6" stroke-width="2"/><path d="M12.2 12.2 17.4 17.4" stroke-width="2.6"/></svg>"#;
pub const GLYPH_CARET: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" fill="currentColor"><path d="M0 2h8L4 6z"/></svg>"#;
pub const GLYPH_CARET_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" fill="currentColor"><path d="M0 6h8L4 2z"/></svg>"#;
// The new look's arrows in place of the two filled ones.
/// The new look's glyphs from 14 points up: the icons' line and round ends (docs/DESIGN.md "Icons").
const PLAIN_CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m4.4 7.3 5.6 5.2 5.6-5.2"/></svg>"#;
const PLAIN_CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m7.3 4.4 5.2 5.6-5.2 5.6"/></svg>"#;
const PLAIN_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12.75L9.5 18.25L20 6.5"/></svg>"#;
const PLAIN_CROSS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="M5.5 5.5L18.5 18.5M18.5 5.5L5.5 18.5"/></svg>"#;
const PLAIN_CROSS_SMALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round"><path d="M4 4L20 20M20 4L4 20"/></svg>"#;
pub const GLYPH_CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2.8"><path d="m4.4 7.3 5.6 5.2 5.6-5.2"/></svg>"#;
pub const GLYPH_CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2.8"><path d="m7.3 4.4 5.2 5.6-5.2 5.6"/></svg>"#;
/// Label (tag) glyph for the documents page's Labels.
pub const GLYPH_LABEL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor"><path d="M1.75 4.75h13.4l3.9 5.25-3.9 5.25H1.75z" stroke-width="1.5"/><circle cx="13.1" cy="10" r="1.3" stroke-width="1.1"/></svg>"#;
/// Create-label glyph (tag with a plus).
pub const GLYPH_LABEL_ADD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M1.75 8.6V4.75h13.4l3.9 5.25-3.9 5.25H7.6m-4.2 0H1.75V13" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="13.1" cy="10" r="1.3" fill="none" stroke="currentColor" stroke-width="1.1"/></svg>"#;
/// The plus of the "create label" glyph, drawn in blue over the tag.
pub const GLYPH_LABEL_ADD_PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M5 7h2v8H5zm-3 3h8v2H2z"/></svg>"#;
/// Checklist marks (Publish FeatureScript): a heavy ✓ and a heavy ✗.
pub const GLYPH_CHECK_BOLD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="3.8" stroke-linejoin="round"><path d="M1 7.3 6.5 12.6 15 3.3"/></svg>"#;
pub const GLYPH_CROSS_BOLD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="m1.5 1.5 7 7M8.5 1.5l-7 7"/></svg>"#;
pub const GLYPH_CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="m6.3 6.3 7.4 7.4m0-7.4-7.4 7.4"/></svg>"#;
/// A modal's close ✕: 12 px of 1.5 px strokes in a 16 px box (live 1862, dk-pref-create-profile-dialog).
pub const GLYPH_MODAL_CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m2 2 12 12M14 2 2 14"/></svg>"#;
pub const GLYPH_LIST_VIEW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-opacity=".8"><path d="M.5 2.5h2.7l1.2.9h3.1v4.1h-7zm0 10h2.7l1.2.9h3.1v4.1h-7zM10 3.5h10M10 6.5h8m-8 7h10m-10 3h8"/></svg>"#;
pub const GLYPH_GRID_VIEW: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-opacity=".8"><path d="M1.5 2.5h2.7l1.2.9h3.1v4.1h-7zm10 0h2.7l1.2.9h3.1v4.1h-7zm-10 10h2.7l1.2.9h3.1v4.1h-7zm10 0h2.7l1.2.9h3.1v4.1h-7z"/></svg>"#;

/// The empty-list illustration: the noshape cube in outline (Onshape shows
/// its "On" mark the same way, light gray).
pub const GLYPH_EMPTY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" fill="none" stroke="currentColor" stroke-width="4" stroke-linejoin="round" stroke-linecap="round"><mask id="glyph_empty-m"><rect width="100" height="100" fill="#fff" stroke="none"/><path d="M24.5 57 40 66l15.5-9M40 66v18" stroke="#000" stroke-width="2.6"/><ellipse cx="40" cy="57" rx="6.5" ry="3.6" fill="#000" stroke="none"/></mask><path d="M3 36.5Q19 28 38.5 22.5L59 32.5M38 25l6 11.5 11.5-2M60.5 45 80.5 79.5l-7-1.2Q50 84 25.5 93Q6 74 3 36.5M89.5 6.5 98 17 63 45.5l-16.5 5 8-15.5zM54.5 35l8.5 10.5"/><g transform="rotate(-12 40 66)"><path d="M40 48l15.5 9v18L40 84l-15.5-9V57z" fill="currentColor" stroke="none" mask="url(#glyph_empty-m)"/></g></svg>"##;

/// A documents-page glyph as a tinted mask.
/// A single-line input `h` px tall. The kit's own `Input::h` sizes only
/// multi-line inputs (single-line ones stay at its 28 px); the styled
/// height set here applies after the kit's.
pub fn input_h(input: gpui_kit::component::input::Input, h: f32) -> gpui_kit::component::input::Input {
    Styled::h(input, px(h))
}

/// The new look's drawing of an arrow, check or cross shown `size` points wide; Classic's own in Classic.
pub fn plain(data: &'static [u8], size: f32) -> &'static [u8] {
    if !noshape_ui::floating() {
        return data;
    }
    match data {
        GLYPH_CARET | GLYPH_EXPANDED => noshape_ui::ARROW_DOWN,
        GLYPH_COLLAPSED => noshape_ui::ARROW_RIGHT,
        GLYPH_CARET_UP => noshape_ui::ARROW_UP,
        GLYPH_CHEVRON_DOWN if size < 14. => noshape_ui::ARROW_DOWN,
        GLYPH_CHEVRON_RIGHT if size < 14. => noshape_ui::ARROW_RIGHT,
        GLYPH_CHEVRON_DOWN if size >= 14. => PLAIN_CHEVRON_DOWN,
        GLYPH_CHEVRON_RIGHT if size >= 14. => PLAIN_CHEVRON_RIGHT,
        GLYPH_CHECK_BOLD if size >= 14. => PLAIN_CHECK,
        GLYPH_MODAL_CLOSE => PLAIN_CROSS,
        GLYPH_CLOSE if size >= 14. => PLAIN_CROSS,
        GLYPH_CROSS_BOLD => PLAIN_CROSS_SMALL,
        _ => data,
    }
}

pub fn glyph(data: &'static [u8], size: f32, color: impl Into<Hsla>) -> Icon {
    // One arrow for every dropdown and fold. (No negative margin: it would narrow the whole button.)
    let arrow = noshape_ui::floating() && matches!(data, GLYPH_CARET | GLYPH_CARET_UP | GLYPH_CHEVRON_DOWN | GLYPH_CHEVRON_RIGHT | GLYPH_EXPANDED | GLYPH_COLLAPSED) && size <= 14.;
    let cross = matches!(data, GLYPH_CLOSE | GLYPH_MODAL_CLOSE);
    let side = if arrow { noshape_ui::arrow_size() } else if cross { crate::ui::close_mark("close", size) } else { size };
    Icon::empty().data(plain(data, side)).size(px(side)).m(px((size - side).max(0.) / 2.)).text_color(color.into())
}

/// The arrow of a [`noshape_ui::select_box`].
pub fn select_arrow() -> Icon {
    glyph(GLYPH_CARET, 8., crate::theme::rgba(noshape_ui::t().select.arrow)) // live assembly/181-182: `#777` (also in dark, prefs/dk-904)
}

/// The arrow of a split button (in [`noshape_ui::split_arrow`]): one for all in the new look, `data` in Classic.
pub fn split_glyph(data: &'static [u8], size: f32, color: impl Into<Hsla>) -> Icon {
    match (noshape_ui::floating(), data) {
        (false, _) => glyph(data, size, color),
        (true, GLYPH_CARET_UP) => glyph(GLYPH_CARET_UP, noshape_ui::arrow_size(), color),
        (true, _) => glyph(GLYPH_CARET, noshape_ui::arrow_size(), color),
    }
}

/// The new look's own art for a glyph, "" where it has none.
fn page_name(data: &'static [u8]) -> &'static str {
    let name = match data {
        GLYPH_OWNED => "page-owned",
        GLYPH_RECENT => "page-recent",
        GLYPH_FOLDER => "page-folder",
        GLYPH_FOLDER_LIBRARY => "page-folder-library",
        GLYPH_LABEL => "page-label",
        GLYPH_LABEL_ADD => "page-label-add",
        GLYPH_TRASH => "page-trash",
        GLYPH_DOCUMENT => "page-document",
        GLYPH_SORT => "page-sort",
        GLYPH_LIST_VIEW => "page-list",
        GLYPH_GRID_VIEW => "page-grid",
        GLYPH_WORKSPACE => "page-workspace",
        GLYPH_CREATED => "page-created",
        GLYPH_OPEN => "page-open",
        GLYPH_HOME => "page-home",
        GLYPH_BACK => "page-back",
        GLYPH_SEARCH => "page-search",
        GLYPH_PLUS => "page-plus",
        GLYPH_GRIP => "page-grip",
        GLYPH_OUTLINE => "page-code-outline",
        GLYPH_TEXT_MODE => "page-code-text",
        GLYPH_SYMBOL_MODE => "page-code-symbol",
        GLYPH_IMPORT_MODE => "page-code-import",
        GLYPH_FUNCTION => "page-code-function",
        GLYPH_EXPAND_ALL => "page-expand-all",
        GLYPH_COLLAPSE_ALL => "page-collapse-all",
        GLYPH_NEW_FEATURE => "page-new-feature",
        GLYPH_FS_IMPORT => "page-import",
        GLYPH_BRUSH => "page-format",
        GLYPH_PULSE => "fs-monitor",
        GLYPH_REMOVE_CIRCLE => "page-remove",
        _ => "",
    };
    if crate::assets::has_flat_icon(name) { name } else { "" }
}

/// A glyph of a page or a Feature Studio as an icon: the new look draws its own art of that name, Classic the glyph in `color`.
pub fn page_icon(data: &'static [u8], size: f32, color: impl Into<Hsla>, cx: &App) -> AnyElement {
    match page_name(data) {
        "" => glyph(data, size, color).into_any_element(),
        name => crate::assets::icon(name, size, cx),
    }
}

/// A search field as wide as its place: the magnifier and what is typed, one for all in the new look. Classic's is `own`.
pub fn search_field(typed: &Entity<gpui_kit::component::input::InputState>, own: impl IntoElement, cx: &App) -> AnyElement {
    if noshape_ui::floating() { search_field_with(typed, None, cx) } else { own.into_any_element() }
}

/// [`search_field`] with a cross that empties it once something is typed.
pub fn search_field_cleared(typed: &Entity<gpui_kit::component::input::InputState>, own: impl IntoElement, cx: &App) -> AnyElement {
    if noshape_ui::floating() { search_row("search", clears(gpui_kit::component::input::Input::new(typed), 0., noshape_ui::t().search.right), None, cx) } else { own.into_any_element() }
}

/// The new look's [`search_field`] with a [`search_more`] at its right, whose click leaves the keyboard where it is.
pub fn search_field_more(typed: &Entity<gpui_kit::component::input::InputState>, more: Stateful<Div>, cx: &App) -> AnyElement {
    let gap = px(noshape_ui::t().search.gap);
    let typed = search_typed("search", gpui_kit::component::input::Input::new(typed), cx);
    let typed = div().flex().flex_1().min_w_0().h_full().items_center().gap(gap).pl(px(noshape_ui::t().search.left)).pr(gap).children(typed);
    noshape_ui::search_box(div()).w_full().pl(px(0.)).gap(px(0.)).child(gpui_kit::base::input::input_frame(typed)).child(more).into_any_element()
}

/// The new look's [`search_field`] with `end`, a [`search_x`], at its right.
pub fn search_field_with(typed: &Entity<gpui_kit::component::input::InputState>, end: Option<Stateful<Div>>, cx: &App) -> AnyElement {
    search_row("search", gpui_kit::component::input::Input::new(typed), end, cx)
}

/// [`search_field`] over a list it narrows: a funnel stands in it. `cleared` gives it [`search_field_cleared`]'s cross.
pub fn filter_field(typed: &Entity<gpui_kit::component::input::InputState>, cleared: bool, own: impl IntoElement, cx: &App) -> AnyElement {
    if !noshape_ui::floating() {
        return own.into_any_element();
    }
    let input = gpui_kit::component::input::Input::new(typed);
    search_row("filter", if cleared { clears(input, 0., noshape_ui::t().search.right) } else { input }, None, cx)
}

/// `input` with a cross that empties it once something is typed, at the end of a [`noshape_ui::input_box`].
pub fn cleared(input: gpui_kit::component::input::Input) -> gpui_kit::component::input::Input {
    clears_boxed(input, noshape_ui::t().space.xs)
}

/// [`cleared`] in a field with a line around it that has another button behind the cross.
pub fn cleared_before(input: gpui_kit::component::input::Input) -> gpui_kit::component::input::Input {
    clears_boxed(input, 0.)
}

fn clears_boxed(input: gpui_kit::component::input::Input, room: f32) -> gpui_kit::component::input::Input {
    let size = &noshape_ui::t().size;
    let input = clears(input, size.border, room);
    if noshape_ui::floating() { input.h(px(size.control - 2. * size.border)).pr(px(0.)) } else { input }
}

fn clears(input: gpui_kit::component::input::Input, edge: f32, room: f32) -> gpui_kit::component::input::Input {
    let input = input.cleanable(true);
    if !noshape_ui::floating() {
        return input;
    }
    input.clear_cell(move |cell| field_x(cell, edge, room).tooltip(crate::ui::tooltip("Clear search")))
}

/// [`noshape_ui::field_x`] with its sign.
pub fn field_x(cell: Stateful<Div>, edge: f32, room: f32) -> Stateful<Div> {
    noshape_ui::field_x(cell, edge, room, crate::ui::glyph("close", 14., noshape_ui::paint(noshape_ui::t().text.secondary)))
}

/// [`field_x`] at the end of a [`noshape_ui::search_box`].
pub fn search_x(cell: Stateful<Div>) -> Stateful<Div> {
    field_x(cell, 0., noshape_ui::t().search.right)
}

fn search_row(sign: &'static str, input: gpui_kit::component::input::Input, end: Option<Stateful<Div>>, cx: &App) -> AnyElement {
    let field = noshape_ui::search_box(div()).w_full().children(search_typed(sign, input, cx)).children(end);
    gpui_kit::base::input::input_frame(field).into_any_element()
}

/// The sign of a search field and what is typed in it.
fn search_typed(sign: &'static str, input: gpui_kit::component::input::Input, cx: &App) -> [Div; 2] {
    let t = noshape_ui::t();
    let input = input.appearance(false).small().text_size(px(t.font.size.body)).px(px(0.));
    [noshape_ui::tree_sign(div()).debug_selector(|| "field-sign".into()).child(crate::assets::icon(sign, t.size.icon_small, cx)), div().flex_1().min_w_0().child(input)]
}

/// The arrow in a [`search_field_more`] that opens more to search by, `on` while some of it is set.
pub fn search_more(id: &'static str, on: bool) -> Stateful<Div> {
    let t = noshape_ui::t();
    let ink = if on { t.text.link } else { t.text.secondary };
    noshape_ui::search_end(div().id(id)).debug_selector(move || id.into()).child(glyph(GLYPH_CARET, 8., noshape_ui::paint(ink)))
}

/// [`noshape_ui::icon_toggle`] with one of the app's icons.
pub fn icon_toggle(id: &'static str, icon: &'static str, on: bool, cx: &App) -> Stateful<Div> {
    noshape_ui::icon_toggle(id, crate::assets::icon(icon, 20., cx), on)
}

/// What a button that opens a menu shows: its name or icon with `arrow` after it. `gap` is Classic's.
pub fn opens_menu(name: impl IntoElement, gap: f32, arrow: impl IntoElement) -> Div {
    let gap = if noshape_ui::floating() { noshape_ui::t().space.xs } else { gap };
    div().flex().items_center().gap(px(gap)).child(name).child(arrow)
}

/// The arrow of an [`opens_menu`], the same grey on every plain button of the new look. Classic's is `own`.
pub fn menu_caret(own: impl Into<Hsla>) -> Icon {
    let ink = if noshape_ui::floating() { noshape_ui::paint(noshape_ui::t().text.secondary) } else { own.into() };
    glyph(GLYPH_CARET, 8., ink)
}

/// `item` with [`page_icon`]'s icon.
pub fn page_item(item: crate::os_menu::OsMenuItem, data: &'static [u8], size: f32, color: impl Into<Hsla>) -> crate::os_menu::OsMenuItem {
    match page_name(data) {
        "" => item.icon(glyph(data, size, color)),
        name => item.icon_name(name),
    }
}

/// [`label_add_glyph`] as a [`page_icon`].
pub fn label_add_icon(size: f32, color: impl Into<Hsla>, cx: &App) -> AnyElement {
    match crate::assets::has_flat_icon("page-label-add") {
        true => page_icon(GLYPH_LABEL_ADD, size, color, cx),
        false => label_add_glyph(size, color).into_any_element(),
    }
}

/// "Create label" (live documents/100): the tag in `color` with Onshape's
/// blue `#1651b0` plus on top.
pub fn label_add_glyph(size: f32, color: impl Into<Hsla>) -> Div {
    div()
        .relative()
        .size(px(size))
        .flex_none()
        .child(glyph(GLYPH_LABEL_ADD, size, color))
        .child(div().absolute().top_0().left_0().child(glyph(GLYPH_LABEL_ADD_PLUS, size, noshape_ui::role::accent_fill())))
}

/// A button with a label, recorded as one of a modal's buttons.
fn modal_button(id: impl Into<ElementId>, label: SharedString, kind: noshape_ui::Kind) -> Button {
    crate::ui_script::note_button(&label);
    page_button(id, label, kind)
}

fn page_button(id: impl Into<ElementId>, label: SharedString, kind: noshape_ui::Kind) -> Button {
    let name = label.clone();
    crate::ui_script::mark(noshape_ui::button(id, label, kind, noshape_ui::State::Idle), || format!("button:{name}"))
}

/// The button that does what the dialog is for.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    modal_button(id, label.into(), noshape_ui::Kind::Primary)
}

/// [`primary_button`] that can't do its work yet when `off`; a click on it still arrives.
pub fn dimmed(button: Button, off: bool) -> Button {
    noshape_ui::off_button(button, off, noshape_ui::t().opacity.disabled)
}

/// A button that deletes ("Delete forever").
pub fn danger_button(id: impl Into<ElementId>, label: impl Into<SharedString>, _: &App) -> Button {
    modal_button(id, label.into(), noshape_ui::Kind::Danger)
}

/// A modal's Cancel.
pub fn cancel_button(id: impl Into<ElementId>, label: impl Into<SharedString>, _: &App) -> Button {
    modal_button(id, label.into(), noshape_ui::Kind::Cancel)
}

/// A button beside the main one.
pub fn secondary_button(id: impl Into<ElementId>, label: impl Into<SharedString>, _: &App) -> Button {
    modal_button(id, label.into(), noshape_ui::Kind::Secondary)
}

/// The new look's button that only opens a menu above it; scripts know it as `name`.
pub fn arrow_button(id: impl Into<ElementId>, name: &str) -> Button {
    crate::ui_script::note_button(name);
    let ink = noshape_ui::paint(noshape_ui::t().text.secondary);
    page_button(id, "".into(), noshape_ui::Kind::Secondary).child(split_glyph(GLYPH_CARET_UP, 8., ink))
}

/// [`secondary_button`] on a page, never one of a modal's buttons (a page drawn after the modal in a frame, the
/// Trash's "Empty trash…").
pub fn page_secondary_button(id: impl Into<ElementId>, label: impl Into<SharedString>, _: &App) -> Button {
    page_button(id, label.into(), noshape_ui::Kind::Secondary)
}

/// Restyle a kit dialog as an Onshape modal: white, square-ish corners,
/// a 47 px header with an 18 px title and a gray ×, and dividers above and
/// below the body. Put the body in `.child(..)` with [`modal_body`] and
/// the buttons in `.footer(modal_footer()..)`.
pub fn modal(dialog: Dialog, title: impl Into<SharedString>, width: f32) -> Dialog {
    modal_with(dialog, title, width, false, None)
}

/// [`modal`] with a help "?" before the ✕ (live drawing/90 Export Drawing,
/// the flat pattern's Export as DXF/DWG: a filled `#888` 16 px circle; the
/// confirmations, Export and Import have none in the header): it opens the guide at `topic`.
pub fn modal_help(topic: &'static str, dialog: Dialog, title: impl Into<SharedString>, width: f32) -> Dialog {
    modal_with(dialog, title, width, false, Some(topic))
}

/// [`modal`] as the documents page draws it: the title `#333`, weight 500
/// (live documents/10, 43, 47), where the document window's is `#666`.
pub fn modal_doc_page(dialog: Dialog, title: impl Into<SharedString>, width: f32) -> Dialog {
    modal_with(dialog, title, width, true, None)
}

fn modal_with(dialog: Dialog, title: impl Into<SharedString>, width: f32, page: bool, help: Option<&'static str>) -> Dialog {
    let title: SharedString = title.into();
    crate::ui_script::note_modal(&title);
    noshape_ui::modal(dialog.w(noshape_ui::modal_width(width)).margin_top(px(noshape_ui::t().modal.top_short)).close_button(false).p_0().gap_0()).title(
        noshape_ui::modal_header()
            .child(noshape_ui::modal_title(page).child(title))
            .child(div().flex_1())
            .when_some(help, |d, topic| d.child(crate::ui::help_sign(topic, 16., noshape_ui::role::icon_help_strong()).flex_none().mr(noshape_ui::spaced(5.))))
            .child(modal_cross("modal-close")),
    )
}

/// A title of several `words` ([`noshape_ui::modal_word`]) for a modal `width` wide; Classic's row is `height` high.
pub fn modal_words(width: f32, height: f32, words: impl IntoIterator<Item = AnyElement>) -> Div {
    let (look, floating) = (&noshape_ui::t().modal, noshape_ui::floating());
    let cross = if floating {
        modal_cross("modal-close")
    } else {
        let mark = Icon::empty().data(GLYPH_CLOSE).size(noshape_ui::length::glyph_lg());
        div().flex_none().child(DialogClose::new().child(div().id("modal-close").size(px(look.close)).flex().items_center().justify_center().cursor_pointer().text_color(noshape_ui::role::text_faint()).child(mark)))
    };
    noshape_ui::modal_header().when(!floating, |d| d.w(px(width - 2.)).h(px(height))).gap(px(look.gap)).children(words).child(div().flex_1()).child(cross)
}

/// The ✕ that closes a modal.
pub fn modal_cross(id: &'static str) -> Div {
    div().flex_none().child(DialogClose::new().child(
        noshape_ui::modal_close(div().id(id).debug_selector(move || id.into()).map(|d| crate::ui_script::mark(d, || "button:close".into()))).child(Icon::empty().data(plain(GLYPH_MODAL_CLOSE, 16.)).size(noshape_ui::length::glyph_lg())),
    ))
}

pub use noshape_ui::{modal_form as modal_frame, modal_body, modal_footer};

/// A footer button that confirms the dialog (runs its `on_ok`).
pub fn modal_ok(button: impl IntoElement) -> Div {
    let d = div().flex_none().debug_selector(|| "modal-ok".into()).child(gpui_kit::component::dialog::DialogAction::new().child(button));
    // The ui-parity driver's `{"button": "modal-ok"}`: the modal's confirming button, whatever it says.
    crate::ui_script::mark(d, || "button:modal-ok".into())
}

/// A footer button that closes the dialog.
pub fn modal_cancel(button: impl IntoElement) -> Div {
    crate::ui_script::mark(div().flex_none().debug_selector(|| "modal-cancel".into()).child(DialogClose::new().child(button)), || "button:modal-cancel".into())
}

/// The name over a field ("Document name").
pub fn field_label(text: impl Into<SharedString>) -> Div {
    noshape_ui::modal_name().pt(noshape_ui::spaced(4.)).child(text.into())
}

/// Classic's "?" at the end of a [`field_label`]'s row; the new look's stands in the title's ([`modal_help`]).
pub fn label_help(topic: &'static str, own: Div) -> Option<Div> {
    (!noshape_ui::floating()).then(|| div().flex_none().child(crate::ui::help_link(topic, own)))
}

/// An info box ("No additional folders"): `#def1fb`, outline `#b2ddf6`,
/// text `#094174`.
pub fn info_box(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    let said = text.to_string();
    // Live's recorder reads every alert as the page's `message`.
    crate::ui_script::mark_message(div().px(noshape_ui::spaced(14.)).py(noshape_ui::spaced(15.)).rounded(px(noshape_ui::t().modal.note_radius)).bg(noshape_ui::role::info_soft()).border_1().border_color(noshape_ui::role::info_outline()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::info_text()).map(noshape_ui::note_box).child(text), || said)
}

/// [`info_box`] whose text ends in a bold, underlined link right after its last word (live upload-only-1118: "…to process
/// the import.Learn more"); a click on the link calls `on_click`.
pub fn info_box_link(id: impl Into<ElementId>, text: &str, link: &str, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Div {
    let said = format!("{text}{link}");
    let (text, link) = (crate::i18n::tr(text), crate::i18n::tr(link));
    let at = text.len()..text.len() + link.len();
    let style = HighlightStyle { font_weight: Some(noshape_ui::semibold()), underline: Some(UnderlineStyle { thickness: noshape_ui::hairline(), color: None, wavy: false }), ..Default::default() };
    let styled = StyledText::new(format!("{text}{link}")).with_highlights([(at.clone(), style)]);
    let text = InteractiveText::new(id, styled).on_click(vec![at], move |_, window, cx| on_click(window, cx));
    crate::ui_script::mark_message(div().px(noshape_ui::spaced(14.)).py(noshape_ui::spaced(15.)).rounded(px(noshape_ui::t().modal.note_radius)).bg(noshape_ui::role::info_soft()).border_1().border_color(noshape_ui::role::info_outline()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::info_text()).map(noshape_ui::note_box).child(text), || said)
}

/// A dialog's checkbox, or switch. Add `.on_click`.
pub fn checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let label: SharedString = label.into();
    crate::ui_script::mark(checkbox_with(id, (!label.is_empty()).then(|| label.clone().into_any_element()), on), || format!("checkbox:{label}"))
}

/// [`checkbox`] whose row carries the mark itself.
pub fn plain_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let label: SharedString = label.into();
    checkbox_with(id, Some(label.into_any_element()), on)
}

/// A feature-style dialog's checkbox parameter: its tooltip is its name (live hm1222-userflow5 s70, "Offset").
pub fn param_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    next_checkbox(id, label, on).mt(px(noshape_ui::row_gap(0.)))
}

/// A [`param_checkbox`] right under another one.
pub fn next_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let label: SharedString = label.into();
    checkbox(id, label.clone(), on).tooltip(crate::ui::tooltip(label))
}

/// A tab with nothing to export (live export-tab-no-geometry; an empty assembly: exp377-asm-tab): the notice and Cancel, no fields.
pub fn open_no_geometry_export(window: &mut Window, cx: &mut App) {
    use gpui_kit::component::WindowExt as _;
    const NOTICE: &str = "Selected tab contains no supported geometry for export.";
    window.open_dialog(cx, move |dialog, _, cx| {
        crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "modal", "title": "Export", "fields": [], "buttons": ["Cancel"], "text": NOTICE }));
        modal(dialog, "Export", 600.)
            .child(modal_body().child(info_box(NOTICE)))
            .footer(modal_footer().child(modal_cancel(cancel_button("cancel", "Cancel", cx))))
    });
}

/// [`checkbox`] in a modal: recorded as one of its fields (`label` as live's recorder reads it).
pub fn modal_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    let label: SharedString = label.into();
    crate::ui_script::note_modal_field(|| serde_json::json!({ "label": label.to_string(), "kind": "checkbox", "value": on }));
    checkbox(id, label, on)
}

/// A modal's text field, recorded as one of its fields (`label` as live's recorder reads it: its label, its
/// placeholder or aria text, `None` for none).
pub fn modal_input(label: Option<&str>, state: &Entity<gpui_kit::component::input::InputState>, cx: &App) -> gpui_kit::component::input::Input {
    let value = state.read(cx).value().to_string();
    crate::ui_script::note_modal_field(|| serde_json::json!({ "label": label, "kind": "input", "value": value }));
    noshape_ui::page_input(gpui_kit::component::input::Input::new(state), false)
}

/// A modal's text field drawn some other way (a textarea), recorded as one of its fields.
pub fn note_modal_input(label: Option<&str>, value: &str) {
    crate::ui_script::note_modal_field(|| serde_json::json!({ "label": label, "kind": "input", "value": value }));
}

/// A modal's select (its value as shown), recorded as one of its fields.
pub fn note_modal_select(label: &str, value: &str) {
    crate::ui_script::note_modal_field(|| serde_json::json!({ "label": label, "kind": "select", "value": value }));
}

/// [`checkbox`] labelled with user-authored text (a label's name).
pub fn user_checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Stateful<Div> {
    checkbox_with(id, Some(crate::ui::user_text(label).into_any_element()), on)
}

fn checkbox_with(id: impl Into<ElementId>, label: Option<AnyElement>, on: bool) -> Stateful<Div> {
    let id: ElementId = id.into();
    let selector = id.clone();
    let row = match label {
        None if noshape_ui::switches() => noshape_ui::toggle_alone(id, on),
        label => noshape_ui::modal_toggle(id, label.unwrap_or_else(|| SharedString::default().into_any_element()), on),
    };
    row.debug_selector(move || selector.to_string())
        // A click gives it the keyboard, as a browser's checkbox (live ver-branch-no-open); in a dialog Enter and Esc
        // stay the dialog's (its key context is above).
        .focusable()
        .when(!noshape_ui::switches(), |d| d.min_h(px(noshape_ui::t().size.row.max(27.))))
}

/// Chrome's native checkbox box (13 px, `#0075ff` when checked): the Preferences pages' checkboxes and the drawing
/// dialogs' native ones (moved from `PreferencesView::checkbox_box`).
pub fn checkbox_box(on: bool) -> Div {
    noshape_ui::check_box(on, || Icon::new(gpui_kit::component::IconName::Check).size(noshape_ui::glyph_step(11.)).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent())).into_any_element())
}

/// A dialog row with a 12 px `#666` label at the left and a value field
/// (underlined, right-aligned number) at the right, 26 px tall (§3.9).
pub fn param_row(label: impl Into<SharedString>, field: impl IntoElement) -> Div {
    let label = label.into();
    if noshape_ui::floating() {
        return noshape_ui::form_field(Some(label.into_any_element()), None, noshape_ui::param_value(div().w_full()).child(field), Vec::new()).pt(px(noshape_ui::row_gap(0.)));
    }
    // Live (dom dialog-animate): 26 px rows, the label 5 px in. A 220 px
    // dialog's rows fill a 194 px first column (x 246–440), the 26 px right
    // column left for a row's icon (dom/dialog-reflection-analysis.txt: the
    // flip icon at 443).
    h_flex()
        .flex_none()
        .w(noshape_ui::row_width(194.))
        .h(noshape_ui::md(26.))
        .pl(noshape_ui::inset(5.))
        .pr(noshape_ui::inset(3.))
        .gap(noshape_ui::between(6.))
        .child(div().flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label))
        .child(noshape_ui::param_value(div().flex_1().min_w_0()).child(field))
}

/// An input of a configuration in the new looks: its name, the user's own, over its field, alike in every dialog that
/// asks for one. A checkbox there is [`checkbox`].
pub fn config_row(name: impl Into<SharedString>, field: impl IntoElement) -> Div {
    noshape_ui::form_field(Some(crate::ui::user_text(name).into_any_element()), None, field, Vec::new())
}

/// A typed value of [`config_row`].
pub fn config_typed(name: impl Into<SharedString>, state: &Entity<gpui_kit::component::input::InputState>) -> Div {
    let input = gpui_kit::component::input::Input::new(state).appearance(false).text_size(noshape_ui::text_step(13.33)).px(noshape_ui::typed_side(3.));
    config_row(name, noshape_ui::param_value(div().w_full()).child(input_h(input, 25.)))
}

/// [`param_row`] for a field that draws its own underline (a
/// `quantity_field::QuantityInput`).
pub fn param_row_plain(label: impl Into<SharedString>, field: impl IntoElement) -> Div {
    let label = label.into();
    if noshape_ui::floating() {
        return noshape_ui::form_field(Some(label.into_any_element()), None, field, Vec::new()).pt(px(noshape_ui::row_gap(0.)));
    }
    h_flex()
        .joined()
        .flex_none()
        .w(noshape_ui::row_width(194.))
        .h(noshape_ui::md(26.))
        .pl(noshape_ui::inset(5.))
        .pr(noshape_ui::inset(3.))
        .gap(noshape_ui::between(6.))
        .child(div().flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(label))
        .child(div().flex_1().min_w_0().h(noshape_ui::md(26.)).child(field))
}

/// Onshape's query list: a 1 px box with its label in it (small once it holds something), then its rows
/// ([`query_row`]). In a theme whose names stand above, the box of every other selection field.
pub fn query_box(id: impl Into<ElementId>, label: impl Into<SharedString>, active: bool, rows: Vec<AnyElement>) -> Stateful<Div> {
    query_box_tip(id, label, None, active, rows)
}

/// [`query_box`] whose label's tooltip is `tip` instead of the label (live:
/// a field in error shows the error, "Select one or more instances.").
pub fn query_box_tip(id: impl Into<ElementId>, label: impl Into<SharedString>, tip: Option<SharedString>, active: bool, rows: Vec<AnyElement>) -> Stateful<Div> {
    query_field(id, label, tip, if active { Picking::Active } else { Picking::No }, rows)
}

/// A [`query_box`] in any state. In error, live's (dom/dialog-asm-replicate-*): filled pink `#f9ebec` with a 1 px
/// `#bd3039` border; the label stays grey.
pub fn query_field(id: impl Into<ElementId>, label: impl Into<SharedString>, tip: Option<SharedString>, picking: Picking, rows: Vec<AnyElement>) -> Stateful<Div> {
    let label: SharedString = label.into();
    let tip = tip.unwrap_or_else(|| label.clone());
    if noshape_ui::floating() {
        return named_box(id, label, tip, picking != Picking::Active).child(noshape_ui::picks_box("picks", picking, rows).debug_selector(|| "picks".into()));
    }
    plain_box(id, label, tip, picking == Picking::Active, rows).when(picking == Picking::Error, |d| d.bg(noshape_ui::role::danger_soft()).border_color(noshape_ui::role::form_error()))
}

/// A [`query_box`] of what was found, not picked: its rows ([`result_row`]) are a list.
pub fn result_box(id: impl Into<ElementId>, label: impl Into<SharedString>, active: bool, rows: Vec<AnyElement>) -> Stateful<Div> {
    let label: SharedString = label.into();
    if noshape_ui::floating() {
        return named_box(id, label.clone(), label, false).child(noshape_ui::found_box(rows));
    }
    plain_box(id, label.clone(), label, active, rows)
}

/// A field under its name; `takes`: a click on either does something.
fn named_box(id: impl Into<ElementId>, label: SharedString, tip: SharedString, takes: bool) -> Stateful<Div> {
    let name = div().id("query-label").tooltip(crate::ui::tooltip(tip)).child(noshape_ui::form_label().child(label));
    gpui_kit::component::v_flex().id(id).group(noshape_ui::PICKS).when(takes, |d| d.cursor_pointer()).gap(px(noshape_ui::label_gap())).child(name)
}

fn plain_box(id: impl Into<ElementId>, label: SharedString, tip: SharedString, active: bool, rows: Vec<AnyElement>) -> Stateful<Div> {
    let empty = rows.is_empty();
    noshape_ui::pick_list(gpui_kit::component::v_flex().id(id).min_h(noshape_ui::item_height(26.)), active)
        .child(
            div()
                .id("query-label")
                .px(px(noshape_ui::field_room(6.)))
                // Live (dom dialog-mate-connector): `pad 6px 6px 5px` on a
                // 13.33 px line, 26 px with the border.
                .when(empty, |d| d.pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(5.)).line_height(noshape_ui::text_line(13.33)).text_size(noshape_ui::text_step(12.)))
                .when(!empty, |d| d.pt(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(10.)))
                .text_color(crate::theme::rgba(noshape_ui::t().modal.picks_text))
                // Live: the label's tooltip is the label ("Mate connectors", "Instances").
                .tooltip(crate::ui::tooltip(tip))
                .child(label),
        )
        .children(rows)
}

/// One entry of a [`query_box`]: 24 px, 13.33 px `#555`, a ✕ on hover.
/// Its text names entities (instances, mates, "Face of Extrude 1"): user
/// text, never translated.
pub fn query_row(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    if noshape_ui::floating() {
        return noshape_ui::pick_chip(h_flex().id(id), false, false, false).pr(noshape_ui::spaced(4.)).child(div().min_w_0().truncate().child(crate::ui::entity_text(text)));
    }
    result_row(id, text)
}

/// One entry of a [`result_box`].
pub fn result_row(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    result_line(id).child(div().flex_1().min_w_0().truncate().child(crate::ui::entity_text(text)))
}

fn result_line(id: impl Into<ElementId>) -> Stateful<Div> {
    h_flex().id(id).joined().h(noshape_ui::item_height(24.)).map(noshape_ui::list_item).pl(px(noshape_ui::side_room(6.))).pr(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(13.33)).text_color(crate::theme::rgba(noshape_ui::t().modal.picks_text))
}

/// A [`result_row`] that says what went wrong: in the new look a long one goes on in a second line, so it is read whole.
pub fn result_note(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    if !noshape_ui::floating() {
        return result_row(id, text);
    }
    let t = noshape_ui::t();
    let (row, line) = (noshape_ui::item_height(24.), px((t.font.size.body * t.font.line.normal).round()));
    result_line(id).h_auto().min_h(row).py((row - line) / 2.).line_height(line).child(div().flex_1().min_w_0().whitespace_normal().child(crate::ui::entity_text(text)))
}

/// [`noshape_ui::pick_x`] with its sign, `room` from the chip's end.
pub fn chip_x(cell: Stateful<Div>, room: impl Into<Pixels>) -> Stateful<Div> {
    noshape_ui::pick_x(cell, room, crate::ui::glyph("ui-clear", 8., noshape_ui::role::icon_faint()))
}

/// The × at the end of a row as high as a field.
pub fn row_x(cell: Stateful<Div>) -> Stateful<Div> {
    let t = noshape_ui::t();
    noshape_ui::end_button(cell, t.size.control, t.radius.control, px(0.), crate::ui::glyph("ui-clear", 8., noshape_ui::role::icon_faint()))
}

/// The × that takes a [`query_row`] out. Live: a 16.67 px "×" (#666), 5 px padding.
pub fn query_x(cell: Stateful<Div>) -> Stateful<Div> {
    if noshape_ui::floating() {
        return chip_x(cell, noshape_ui::spaced(4.));
    }
    cell.px(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(16.67)).text_color(noshape_ui::role::text_secondary()).child("×")
}

/// Hover/selected styling of a plain clickable row.
pub fn row_states(d: Stateful<Div>, selected: bool) -> Stateful<Div> {
    d.map(noshape_ui::list_item).when(selected, |d| noshape_ui::chosen_row(d, noshape_ui::role::state_selected())).when(!selected, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
}


/// The look of a message bubble: the three alert kinds plus Onshape's green
/// success bubble ("✓ Folder created. ×").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BubbleKind {
    Info,
    Warning,
    Error,
    Success,
}

impl From<crate::ui::AlertKind> for BubbleKind {
    fn from(k: crate::ui::AlertKind) -> Self {
        match k {
            crate::ui::AlertKind::Info => Self::Info,
            crate::ui::AlertKind::Warning => Self::Warning,
            crate::ui::AlertKind::Error => Self::Error,
        }
    }
}

/// The "View in high quality" notice (Part Studio and Assembly, Shift+R). Live (part-studio/lod4-fill-shiftR,
/// keys-1118 asm): a 433 x 28 #90cef1 bar flush with the graphics area's top, centred, square; 13 px #333 text 12 px
/// in; a white 65 x 21 "Disable" button (1 px #aaa, 3 px radius) 4 px from the top and 8 px from the right end.
/// Position it yourself (top centre of the graphics area).
pub fn high_quality_bar(on_disable: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    h_flex()
        .id("analysis-panel")
        .occlude()
        .w(noshape_ui::text_width(433.))
        .h(noshape_ui::item_height(28.))
        .pl(noshape_ui::spaced(12.))
        .pr(noshape_ui::spaced(8.))
        .pt(noshape_ui::spaced(1.))
        .bg(noshape_ui::role::border_related())
        .text_size(noshape_ui::text_step(13.))
        .text_color(noshape_ui::role::text_primary())
        .map(noshape_ui::page_banner)
        .child(div().flex_1().relative().top(-noshape_ui::hairline()).child("Viewing in high quality. Performance can decrease."))
        .child(
            div()
                .id("hq-off")
                .w(noshape_ui::text_width(65.))
                .h(noshape_ui::text_line(21.))
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .rounded(px(noshape_ui::t().radius.control))
                .map(|d| noshape_ui::pane_push(d, true))
                .cursor_pointer()
                .child(div().relative().top(-noshape_ui::hairline()).child("Disable"))
                .on_click(on_disable),
        )
}

/// The row at the top that holds a message: centred over the view and the `right` that the column beside it takes up
/// (live centres on the window). In New the message moves aside for a dialog that reaches to `dialog`.
pub fn message_row(right: Pixels, dialog: Option<Pixels>, message: impl IntoElement) -> Div {
    message_line(div().absolute().top(noshape_ui::spaced(9.)).left_0().right_0(), right, dialog, message)
}

/// The same in a `row` of the caller's.
pub fn message_line(row: Div, right: Pixels, dialog: Option<Pixels>, message: impl IntoElement) -> Div {
    let Some(dialog) = dialog.filter(|_| noshape_ui::floating()) else {
        return row.flex().pr(right).justify_center().child(message);
    };
    let side = || div().flex_grow_1().flex_basis(px(0.));
    // A column of messages is as wide as its place: here no wider than its longest message, which keeps it in the middle.
    let place = div().flex().min_w_0().child(message);
    row.flex().child(side().min_w(dialog)).child(place).child(side().flex_basis(right).flex_shrink(1000.))
}

/// Onshape's message bubble (`.osx-message-bubble`, live dom/toast-*.txt,
/// assembly-bom-copy-toast.txt): 14 px text in a rounded (5.25 px) box,
/// padding 4/25/4/10 plus the 12 px close cell, an 18 px icon 10 px before
/// the text and a bold 21 px "×" at the right. Info `#def1fb` / `#b2ddf6` /
/// `#094174` (× `#467bb6`), warning (× `#987107`), error (× `#bd3039`),
/// success `#ddf6cc` / `#a2db7d` / `#333` (× `#028502`). Position it
/// yourself (Onshape: top center, 8–9 px down). Icons: toast-*.svg.
pub fn message_bubble(id: impl Into<ElementId>, kind: impl Into<BubbleKind>, message: impl IntoElement, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Stateful<Div> {
    let kind = kind.into();
    let look = &noshape_ui::t().notice;
    let (icon, tone) = match kind {
        BubbleKind::Info => ("toast-info", &look.info),
        BubbleKind::Warning => ("toast-warning", &look.warning),
        BubbleKind::Error => ("toast-error", &look.danger),
        BubbleKind::Success => ("toast-success", &look.success),
    };
    h_flex()
        .id(id)
        .debug_selector(|| "message-bubble".into())
        .occlude()
        .relative()
        .max_w(noshape_ui::length::page())
        .min_h(noshape_ui::item_height(29.))
        .pl(noshape_ui::spaced(10.))
        .pr(noshape_ui::spaced(37.))
        .py(noshape_ui::spaced(4.))
        .gap(noshape_ui::between(10.))
        .text_size(noshape_ui::text_step(14.))
        .map(noshape_ui::message)
        .map(|d| noshape_ui::notice(d, tone))
        .child(crate::assets::icon(icon, 18., cx))
        .child(div().min_w_0().child(message))
        .child(
            div()
                .id("bubble-x")
                .debug_selector(|| "bubble-x".into())
                .absolute()
                .right(noshape_ui::spaced(5.))
                .top(px(0.))
                .bottom(px(0.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(21.))
                .font_weight(noshape_ui::bold())
                .text_color(noshape_ui::paint(tone.close))
                .child(crate::ui::written_sign("×", noshape_ui::paint(tone.close)))
                .map(noshape_ui::message_close)
                .on_click(on_close),
        )
}

/// Onshape's tool prompt (live feel/mirror 03, 05: the sketch Mirror's "Select a mirror line."): a 34 px `#def1fb` box
/// with a 1 px `#b2ddf6` border and a soft shadow, the 16 px info icon 16 px in, `#094174` 14 px text, no close.
pub fn prompt_bubble(id: impl Into<ElementId>, message: impl IntoElement, cx: &App) -> Stateful<Div> {
    h_flex()
        .id(id)
        .occlude()
        .h(noshape_ui::lg(34.))
        .pl(noshape_ui::spaced(16.))
        .pr(noshape_ui::spaced(19.))
        .gap(noshape_ui::between(6.))
        .text_size(noshape_ui::text_step(14.))
        .map(noshape_ui::notice_prompt)
        .child(crate::assets::icon("toast-info", 16., cx))
        .child(div().whitespace_nowrap().child(message))
}

/// A message bubble with Onshape's action link after the message
/// (`.osx-message-bubble-link`: 14 px, weight 600, underlined, the text
/// color), e.g. "Sketch 2 has been canceled. **Restore**"; a small button in the new look.
pub fn message_bubble_with_link(
    id: impl Into<ElementId>,
    kind: impl Into<BubbleKind>,
    message: impl IntoElement,
    link: impl Into<SharedString>,
    on_link: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let link: SharedString = link.into();
    let name = link.clone();
    let action = crate::ui_script::mark(div().id("bubble-link"), move || format!("button:{name}")).debug_selector(|| "bubble-link".into()).child(link).on_click(on_link);
    let action = if noshape_ui::floating() {
        let t = noshape_ui::t();
        noshape_ui::page_row_button(action).bg(noshape_ui::paint(t.state.hover)).flex_none().whitespace_nowrap().h(noshape_ui::sm(0.)).px(px(t.space.md))
    } else {
        action.ml(noshape_ui::spaced(-6.)).cursor_pointer().font_weight(noshape_ui::semibold()).underline()
    };
    message_bubble(id, kind, message, on_close, cx).child(action)
}

/// Onshape's form select (Bootstrap `form-control` select, live DOM): full
/// width, 34 px, 1 px `#aaa`, radius 5.25, 14 px text 11 px in, a caret at
/// the right. A `<select>`, so Chrome's native list opens under it
/// (`#1967d2` highlight, live assembly/182) and the field shows the 2 px
/// `#3e94ff` focus ring while it is open.
pub fn select_field(id: impl Into<ElementId>, options: Vec<String>, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_with(id, options, Vec::new(), current, on_select)
}

/// [`select_field`] whose list has `row` px rows (the sketch Text dialog's Font: 26 px, live tx199-font-pick
/// "picked").
pub fn select_field_rows(id: impl Into<ElementId>, options: Vec<String>, current: usize, row: f32, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, Vec::new(), current, FieldOpts { list_row: Some(row), ..FieldOpts::default() }, usize::MAX, on_select)
}

/// [`select_field`] with `disabled` options (greyed, not pickable: an
/// `<option disabled>`).
pub fn select_field_with(id: impl Into<ElementId>, options: Vec<String>, disabled: Vec<usize>, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, disabled, current, FieldOpts::default(), usize::MAX, on_select)
}

/// A plain `<select>` styled as an Onshape list field (`ns-enum-value`,
/// live Named views, psb/nv-911): 26 px, a 1 px `#d7d7d7` underline only,
/// black 14 px text 7 px in, Chrome's `#777` arrow 6 px from the end; it
/// opens Chrome's native list like [`select_field`]. Options from
/// `user_from` on are user content.
pub fn select_field_flat(id: impl Into<ElementId>, options: Vec<String>, disabled: Vec<usize>, user_from: usize, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, disabled, current, FieldOpts { focus: None, flat: true, list_row: None }, user_from, on_select)
}

/// [`select_field`] of user content (configuration options, parts, named
/// views…): the options are never translated.
pub fn user_select_field(id: impl Into<ElementId>, options: Vec<String>, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, Vec::new(), current, FieldOpts::default(), 0, on_select)
}

/// [`select_field`] whose options from `user_from` on are user content
/// (after fixed choices such as "None").
pub fn select_field_user_from(id: impl Into<ElementId>, options: Vec<String>, user_from: usize, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, Vec::new(), current, FieldOpts::default(), user_from, on_select)
}

/// [`user_select_field`] as a Tab stop (`focus`): a focused select opens
/// with Space, Enter or ↓, as a `<select>` (live Change configuration: Tab
/// walks Configuration, List input 1, d, ?).
pub fn user_select_field_focusable(id: impl Into<ElementId>, options: Vec<String>, current: usize, focus: &FocusHandle, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, Vec::new(), current, FieldOpts { focus: Some(focus.clone()), flat: false, list_row: None }, 0, on_select)
}

/// [`select_field_flat`] of user content as a Tab stop (`focus`): live Change configuration's inputs (workflows-1123
/// 06 s22: a 1 px `#d7d7d7` underline, no box).
pub fn user_select_field_flat_focusable(id: impl Into<ElementId>, options: Vec<String>, current: usize, focus: &FocusHandle, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    select_field_inner(id, options, Vec::new(), current, FieldOpts { focus: Some(focus.clone()), flat: true, list_row: None }, 0, on_select)
}

/// How a [`select_field`] looks: a Tab stop (`focus`), Onshape's flat list field.
#[derive(Default)]
struct FieldOpts {
    focus: Option<FocusHandle>,
    flat: bool,
    /// The list's row height, when not the account pages' 27 px.
    list_row: Option<f32>,
}

fn select_field_inner(id: impl Into<ElementId>, options: Vec<String>, disabled: Vec<usize>, current: usize, opts: FieldOpts, user_from: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let bounds: Rc<Cell<Bounds<Pixels>>> = Default::default();
    let on_select = Rc::new(on_select);
    let label = options.get(current).cloned().unwrap_or_default();
    // (`{"dropdown": <shown value>}` for the ui-parity driver.)
    let shown = label.clone();
    let probe = bounds.clone();
    let list_row = opts.list_row;
    let open = Rc::new(move |window: &mut Window, cx: &mut App| {
        let (options, disabled, on_select, b) = (options.clone(), disabled.clone(), on_select.clone(), bounds.get());
        let width = f32::from(b.size.width);
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.native_select(width).focus_ring(b);
            if let Some(h) = list_row {
                m = m.row_height(h);
            }
            for (i, o) in options.iter().enumerate() {
                let f = on_select.clone();
                let item = crate::os_menu::OsMenuItem::new(o.clone());
                let item = if i >= user_from { item.user() } else { item };
                m = m.item(item.checked(i == current).disabled(disabled.contains(&i)).on_click(move |_, window, cx| {
                    f(i, window, cx);
                    window.refresh();
                }));
            }
            m
        });
        crate::os_menu::open_under(b, 0., false, menu, window, cx);
    });
    let open_key = open.clone();
    let id: ElementId = id.into();
    let selector = id.clone();
    let ring = opts.focus.clone();
    let field = div()
        .debug_selector(move || selector.to_string())
        .id(id)
        // A click gives it the keyboard, as a browser's <select> (live prefs-units-frequency); one with its own
        // handle also opens from the keys.
        .when(opts.focus.is_none(), |d| d.focusable())
        .when_some(opts.focus, |d, f| {
            d.track_focus(&f)
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "space" | "enter" | "down") {
                        cx.stop_propagation();
                        open_key(window, cx);
                    }
                })
        })
        .map(|d| noshape_ui::select_box(d, opts.flat))
        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .child(div().flex_1().truncate().map(|d| if current >= user_from { d.child(crate::ui::user_text(label)) } else { d.child(label) }))
        .child(select_arrow())
        .when_some(ring, |d, f| noshape_ui::focus_ring(d, &f, noshape_ui::select_focus))
        // A click whose press closed an open list (another select's) only closes it: Chrome swallows it (live2
        // fields-exp377-face-dxf-3 s11, Options clicked with Format's list open).
        .on_click(move |e, window, cx| {
            if !crate::os_menu::click_closed_menu(e, window, cx) {
                open(window, cx);
            }
        });
    crate::ui_script::mark_first(field, || format!("dropdown:{shown}"))
}

/// A solid circled × (Named views "Remove view", live psb/nv-911): the disc
/// in `currentColor` with the × cut out (our own drawing).
pub const GLYPH_REMOVE_CIRCLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><mask id="rc-m" maskUnits="userSpaceOnUse" x="0" y="0" width="20" height="20"><rect width="20" height="20" fill="#fff"/><path d="M6.5 6.5L13.5 13.5M13.5 6.5L6.5 13.5" stroke="#000" stroke-width="2.1"/></mask><circle cx="10" cy="10" r="7" fill="currentColor" mask="url(#rc-m)"/></svg>"##;

// Feature Studio toolbar and search pane glyphs (our own drawings).
pub const GLYPH_ARROW_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M17 10H2.5M7.4 4.6 2.5 10l4.9 5.4"/></svg>"#;
pub const GLYPH_ARROW_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10h14.5M12.6 4.6l4.9 5.4-4.9 5.4"/></svg>"#;
pub const GLYPH_OUTLINE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M2 2h2v2h5v2H4v7h5v2H2z"/><g transform="matrix(.47 0 0 .47 9.9 .1)" fill="none" stroke="currentColor"><path d="M4.2 5.8C6.3 4.5 8.3 4.6 9 7.2l1.6 6.1c.5 2.1 2.5 2.3 4.7 1.4" stroke-width="2.8"/><path d="M14.6 4.6c-2.6 0-4.2 3.5-5.2 6-1 2.4-2.4 3.6-4.2 4" stroke-width="2.1"/><circle cx="14.7" cy="5.4" r="1.9" fill="currentColor" stroke="none"/><circle cx="4.6" cy="14.4" r="2.2" fill="currentColor" stroke="none"/></g><ellipse cx="14.5" cy="13.7" rx="2.85" ry="2.55" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M14 10h1v7.8h-1z"/></svg>"#;
pub const GLYPH_TEXT_MODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M3.6 4a1 1 0 0 1 1-1h10.8a1 1 0 0 1 1 1v2h-1.8V5H11v10h2v2H7v-2h2V5H5.4v1H3.6z"/></svg>"#;
pub const GLYPH_SYMBOL_MODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor"><path d="M4.2 5.8C6.3 4.5 8.3 4.6 9 7.2l1.6 6.1c.5 2.1 2.5 2.3 4.7 1.4" stroke-width="2.8"/><path d="M14.6 4.6c-2.6 0-4.2 3.5-5.2 6-1 2.4-2.4 3.6-4.2 4" stroke-width="2.1"/><circle cx="14.7" cy="5.4" r="1.9" fill="currentColor" stroke="none"/><circle cx="4.6" cy="14.4" r="2.2" fill="currentColor" stroke="none"/></svg>"#;
pub const GLYPH_IMPORT_MODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M6.4 3.9H4.8c-.8 0-1.3.4-1.3 1.2v3.3c0 .9-.6 1.6-1.9 1.6 1.3 0 1.9.7 1.9 1.6v3.3c0 .8.5 1.2 1.3 1.2h1.6m7.2-12.2h1.6c.8 0 1.3.4 1.3 1.2v3.3c0 .9.6 1.6 1.9 1.6-1.3 0-1.9.7-1.9 1.6v3.3c0 .8-.5 1.2-1.3 1.2h-1.6" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M10 2v16" stroke="currentColor" stroke-width="1.6"/><circle cx="10" cy="10" r="3.8"/></svg>"#;
pub const GLYPH_FUNCTION: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M14.4 2.8c-1.2-.5-2.5 0-3.1 1.1-.6 1.2-.9 3-1.3 5.2l-1.2 6.2c-.4 2.1-1.6 3.5-3.5 3.2" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="M8.4 8.5h4.8" stroke="currentColor" stroke-width=".9"/><circle cx="15.1" cy="3.8" r="1.3"/><circle cx="5.1" cy="17.4" r="1.3"/></svg>"#;
pub const GLYPH_EXPAND_ALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M6 5h8l-4-4zM6 16h8l-4 4zM2 7h16v1H2zm0 3h16v1H2zm0 3h16v1H2z"/></svg>"#;
pub const GLYPH_COLLAPSE_ALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M6 4h8l-4 3.9zM6 17h8l-4-3.9zM2 10h16v1H2z"/></svg>"#;
pub const GLYPH_NEW_FEATURE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M6 6.6l5.5 3v6l-5.5 3-5.5-3v-6zm-5.5 3 5.5 3 5.5-3M6 12.6v6M13 3.5h6m-6 3h6m-6 3h6m-6 3h6m-6 3h6" fill="none" stroke="currentColor"/><path d="M8 1v5l3.5-2.5z"/></svg>"#;
pub const GLYPH_FS_IMPORT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M7.8 8H15.6L11.5 13.8Z" fill-opacity=".45"/><g fill="none" stroke="currentColor" stroke-width="1.01"><path d="M8.5 4.5H3.5V15L6 17.5H16.5V7.5L13.5 4.5H12"/><path d="M3.5 4.5L6.5 7.5V17M6.5 7.5H16" stroke-opacity=".5"/><path d="M6.2 2.5H8.3C9.2 2.6 9.8 3.2 10.3 4C10.8 4.8 11.3 5.6 11.3 6.8V9.4" stroke-width="1.3"/></g><path d="M8.5 9H14.5L11.5 12.2Z"/></svg>"#;
pub const GLYPH_BRUSH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M17.2 3.3 12.9 8" stroke="currentColor" stroke-width="2.9" stroke-linecap="round"/><path d="M6.05 5.45 7.15 4.35 15.9 13.1 14.8 14.2z"/><path d="M0.95 10.25 5.2 6 14.35 15.15 10.1 19.4z"/></svg>"#;
pub const GLYPH_PULSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor"><rect x="1.5" y="1.5" width="17" height="17" rx="1"/><path d="M2 11.5h3.1l1.1-3.5.9 4.6 1.5-9.6 1.6 13.8 2-7 .9 2 1.5-1.9.8 1.6H18" stroke-width="1.1" stroke-miterlimit="5"/></svg>"#;

actions!(os_ui, [OpenDropdown]);

/// The key context of an [`OsDropdownExt::os_dropdown_menu`] button (Enter /
/// Space → [`OpenDropdown`], crate::actions::default_key_bindings).
pub const DROPDOWN_CONTEXT: &str = "OsDropdown";

/// Onshape menus on dropdown buttons (instead of the kit's `dropdown_menu`):
/// wraps the button, and a click opens `f`'s menu under it, as a Bootstrap
/// select list as wide as the button (`select`) or a dropdown.
pub trait OsDropdownExt: IntoElement + Sized {
    fn os_dropdown_menu(self, id: impl Into<ElementId>, select: bool, f: impl Fn(crate::os_menu::OsMenu, &mut Window, &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu + 'static) -> Stateful<Div> {
        open_by(self, id.into(), if select { ListLook::Select } else { ListLook::Dropdown }, 0., f)
    }
}

/// Which list a button opens under it.
#[derive(Clone, Copy, PartialEq)]
enum ListLook {
    Select,
    Dropdown,
    Choices,
    Tools,
}

/// The room between a button and the list of its choices or tools.
const CHOICES_GAP: f32 = 4.;
/// A list opened nearer than this to the window's right edge lines up with its button's right edge.
const ALIGN_RIGHT_WITHIN: Pixels = px(260.);

type FillList = Rc<dyn Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu>;

/// A button that opens the list of its choices, the chosen one ticked; it keeps its open look while the list shows.
#[derive(IntoElement)]
pub struct ChoiceButton {
    button: Button,
    look: ListLook,
    /// How far left of the button its list starts.
    before: f32,
    list: FillList,
}

/// `button` with the list `f` fills (see [`ChoiceButton`]); the button's id names the list.
pub fn choice_button(button: Button, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> ChoiceButton {
    ChoiceButton { button, look: ListLook::Choices, before: 0., list: Rc::new(f) }
}

/// A split tool's arrow with the menu of its group's tools (rows by [`crate::ui::tool_item`]). The menu starts at the
/// tool's left edge, in Classic only when `group`, else at the arrow's.
pub fn tool_menu(arrow: Button, group: bool, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> ChoiceButton {
    let before = if group || noshape_ui::floating() { crate::ui::TOOL_CELL } else { 0. };
    ChoiceButton { button: arrow, look: ListLook::Tools, before, list: Rc::new(f) }
}

impl RenderOnce for ChoiceButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let button = self.button.interactivity().element_id.clone().unwrap_or("choices".into());
        let id = ElementId::from((button, "list"));
        let open = dropdown_open(&id.to_string(), window, cx);
        let list = self.list;
        // A split tool lights up whole by itself (`noshape_ui::tool_group`).
        let whole = noshape_ui::floating() && matches!(self.look, ListLook::Tools);
        open_by(self.button.selected(open && !whole), id, self.look, self.before, move |m, window, cx| list(m, window, cx))
    }
}

/// `button` in a box that opens `f`'s list by a click, Enter or Space.
fn open_by(button: impl IntoElement, id: ElementId, look: ListLook, before: f32, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Stateful<Div> {
    let bounds: Rc<Cell<Bounds<Pixels>>> = Default::default();
    let probe = bounds.clone();
    let f = Rc::new(f);
    let key = id.to_string();
    let own = key.clone();
    let open = Rc::new(move |window: &mut Window, cx: &mut App| {
        let (f, b) = (f.clone(), bounds.get());
        let b = Bounds::from_corners(b.origin - point(px(before), px(0.)), b.bottom_right());
        let width = f32::from(b.size.width);
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| {
            let m = match look {
                ListLook::Select => m.select_list(width),
                ListLook::Dropdown => m.dropdown(),
                ListLook::Choices => m.choice_list(),
                ListLook::Tools => m.tool_list(),
            };
            f(m, window, cx)
        });
        OPEN_DROPDOWNS.with(|o| o.borrow_mut().insert(key.clone(), menu.downgrade()));
        // Near the window's right edge the menu aligns to the button's right.
        let near = matches!(look, ListLook::Choices | ListLook::Tools);
        let right = !near && b.right() + ALIGN_RIGHT_WITHIN > window.viewport_size().width;
        let gap = if near { CHOICES_GAP } else { menu.read(cx).field_gap() };
        let over = if near { b.top() - px(CHOICES_GAP) } else { b.top() };
        menu.update(cx, |m, _| m.set_flip(point(if right { b.right() } else { b.left() }, over)));
        crate::os_menu::open_under(b, gap, right, menu, window, cx);
    });
    let on_key = open.clone();
    // A click on the button while its own menu is open only closes it (live2 drw-hcallout-fit, drw-hatch-panel: a
    // list opened and closed again by a second click).
    let clicked = own.clone();
    div()
        .id(id)
        .relative()
        .flex_none()
        .child(button)
        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .capture_any_mouse_down(move |_, window, cx| press_dropdown(&own, window, cx))
        .on_click(move |_, window, cx| {
            if !pressed_open(&clicked) {
                open(window, cx);
            }
        })
        // Enter or Space on the focused button opens it too (a Bootstrap
        // dropdown toggle; live request 1669: Esc gives the focus back),
        // bound in this context so it wins over the window's Enter.
        .key_context(DROPDOWN_CONTEXT)
        .on_action(move |_: &OpenDropdown, window, cx| on_key(window, cx))
}

thread_local! {
    /// The menu each dropdown (by its element id) opened last.
    static OPEN_DROPDOWNS: std::cell::RefCell<std::collections::HashMap<String, WeakEntity<crate::os_menu::OsMenu>>> = Default::default();
    /// The dropdown whose menu was open when its button was pressed last.
    static PRESSED_OPEN: std::cell::RefCell<Option<String>> = Default::default();
}

/// Remembers `menu` as dropdown `id`'s (a list a caller opens itself, e.g. under a whole combo field), so that
/// `dropdown_open` sees it: a second click on its button then only closes it.
pub fn remember_dropdown(id: &str, menu: &Entity<crate::os_menu::OsMenu>) {
    OPEN_DROPDOWNS.with(|o| o.borrow_mut().insert(id.to_string(), menu.downgrade()));
}

/// Notes at the press on dropdown `id`'s button, before the press closes the menu, whether it is open.
pub fn press_dropdown(id: &str, window: &Window, cx: &App) {
    let open = dropdown_open(id, window, cx);
    PRESSED_OPEN.with_borrow_mut(|pressed| {
        if open {
            *pressed = Some(id.to_string());
        } else if pressed.as_deref() == Some(id) {
            *pressed = None;
        }
    })
}

/// Whether dropdown `id` was open when its button was pressed: this click then only closes it. Kept outside the button,
/// which is drawn anew between the press and the click.
pub fn pressed_open(id: &str) -> bool {
    PRESSED_OPEN.take().as_deref() == Some(id)
}

/// Whether the dropdown `id` ([`OsDropdownExt::os_dropdown_menu`]) has its menu open in this window: its button keeps the
/// open look while the pointer is in the menu (live dk-913b: the documents page's Create stays #769fcc). The same
/// dropdown of another window may have its own open.
pub fn dropdown_open(id: &str, window: &Window, cx: &App) -> bool {
    crate::os_menu::open_in(window, cx) && OPEN_DROPDOWNS.with(|o| o.borrow().get(id).is_some_and(|m| crate::os_menu::is_open_menu(m, cx)))
}

/// The rows of dropdown `id`'s open menu, if it is open (tests).
pub fn open_dropdown_labels(id: &str, cx: &App) -> Option<Vec<String>> {
    let menu = OPEN_DROPDOWNS.with(|o| o.borrow().get(id).cloned())?;
    crate::os_menu::is_open_menu(&menu, cx).then(|| menu.upgrade()).flatten().map(|m| m.read(cx).labels())
}

/// Where dropdown `id`'s open menu is drawn, if it is open (tests).
pub fn open_dropdown_bounds(id: &str, cx: &App) -> Option<Bounds<Pixels>> {
    let menu = OPEN_DROPDOWNS.with(|o| o.borrow().get(id).cloned())?;
    crate::os_menu::is_open_menu(&menu, cx).then(|| menu.upgrade()).flatten().map(|m| m.read(cx).shown_bounds())
}

/// A context-menu-style list opening upward from a button at the bottom of
/// the window, its bottom-right corner on the button's top-right (live
/// dom/menu-analysis-tools.txt: the Show analysis tools menu).
pub trait OsDropupExt: IntoElement + Sized {
    fn os_dropup_menu(self, id: impl Into<ElementId>, f: impl Fn(crate::os_menu::OsMenu, &mut Window, &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu + 'static) -> Stateful<Div> {
        let bounds: Rc<Cell<Bounds<Pixels>>> = Default::default();
        let probe = bounds.clone();
        let f = Rc::new(f);
        div()
            .id(id)
            .relative()
            .flex_none()
            .child(self)
            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .on_click(move |_, window, cx| {
                let (f, b) = (f.clone(), bounds.get());
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| f(m, window, cx));
                crate::os_menu::open_over(b, b.top(), true, menu, window, cx);
            })
    }
}

impl OsDropupExt for Button {}

impl OsDropdownExt for Button {}
impl OsDropdownExt for Stateful<Div> {}
