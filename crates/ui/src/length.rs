//! The theme's widths, pictures and glyphs, for a screen that sets one of them itself: `length::column()` is `width.column`.

use gpui_kit::{Pixels, px};

macro_rules! lengths {
    ($($name:ident = $($key:ident).+;)*) => {
        $(pub fn $name() -> Pixels {
            px(super::t().$($key).+)
        })*
    };
}

lengths! {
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
    pane = width.pane;
    picture_width = picture.width;
    picture_height = picture.height;
    picture_large_width = picture.large_width;
    picture_large_height = picture.large_height;
    glyph_xs = glyph.xs;
    glyph_sm = glyph.sm;
    glyph_md = glyph.md;
    glyph_lg = glyph.lg;
    glyph_xl = glyph.xl;
}
