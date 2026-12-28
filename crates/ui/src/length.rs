//! The theme's widths, pictures and glyphs, for a screen that sets one of them itself: `length::column()` is `width.column`.

use gpui_kit::{Pixels, Size, px, size};

macro_rules! lengths {
    ($($name:ident = $($key:ident).+;)*) => {
        $(pub fn $name() -> Pixels {
            px(super::t().$($key).+)
        })*
    };
}

lengths! {
    slot_xs = width.slot_xs;
    popup = width.popup;
    panel = width.panel;
    form = width.form;
    panel_wide = width.panel_wide;
    finder = width.finder;
    finder_list = width.finder_list;
    page = width.page;
    slot_sm = width.slot_sm;
    slot_md = width.slot_md;
    slot_lg = width.slot_lg;
    field_xs = width.field_xs;
    field_sm = width.field_sm;
    field_md = width.field_md;
    field_lg = width.field_lg;
    field_xl = width.field_xl;
    field_wide = width.field_wide;
    setting = width.setting;
    label_sm = width.label_sm;
    label_md = width.label_md;
    label_lg = width.label_lg;
    column = width.column;
    caret_sm = width.caret_sm;
    caret_md = width.caret_md;
    caret_lg = width.caret_lg;
    pane = width.pane;
    picture_width = picture.width;
    picture_height = picture.height;
    picture_part = picture.part;
    picture_large_width = picture.large_width;
    picture_large_height = picture.large_height;
    drop_end = glyph.drop_end;
    glyph_xs = glyph.xs;
    glyph_sm = glyph.sm;
    glyph_md = glyph.md;
    glyph_lg = glyph.lg;
    glyph_xl = glyph.xl;
}

/// How big a page of its own opens: Preferences, company settings, shortcuts.
pub fn page_window() -> Size<Pixels> {
    let own = &super::t().window;
    size(px(own.page_width), px(own.page_height))
}

/// How big a documents window opens.
pub fn start_window() -> Size<Pixels> {
    size(px(1200.), px(780.))
}

/// How small it can be dragged.
pub fn start_window_least() -> Size<Pixels> {
    size(px(760.), px(480.))
}

/// How big a document's window opens.
pub fn document_window() -> Size<Pixels> {
    let own = &super::t().window;
    size(px(own.document_width), px(own.document_height))
}

/// How small the page of shortcuts can be dragged.
pub fn shortcuts_window_least() -> Size<Pixels> {
    size(px(800.), px(480.))
}

/// How big a help page opens.
pub fn help_window() -> Size<Pixels> {
    size(px(720.), px(640.))
}

/// How small it can be dragged.
pub fn help_window_least() -> Size<Pixels> {
    size(px(360.), px(240.))
}

/// How small the check of the system can be dragged.
pub fn check_window_least() -> Size<Pixels> {
    size(px(480.), px(320.))
}

/// The smallest any of them can be dragged to.
pub fn least_window() -> Size<Pixels> {
    let own = &super::t().window;
    size(px(own.least_width), px(own.least_height))
}
