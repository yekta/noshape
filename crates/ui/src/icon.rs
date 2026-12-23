use gpui_kit::component::{Icon, IconName};
use gpui_kit::{Hsla, Styled as _, px};

/// The plain signs the components draw themselves. A tool's or feature's icon comes from the caller.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Check,
    Close,
    ChevronDown,
    ChevronRight,
    ChevronLeft,
    Search,
}

pub fn glyph(glyph: Glyph, size: f32, color: Hsla) -> Icon {
    let name = match glyph {
        Glyph::Check => IconName::Check,
        Glyph::Close => IconName::Close,
        Glyph::ChevronDown => IconName::ChevronDown,
        Glyph::ChevronRight => IconName::ChevronRight,
        Glyph::ChevronLeft => IconName::ChevronLeft,
        Glyph::Search => IconName::Search,
    };
    Icon::new(name).size(px(size)).text_color(color)
}
