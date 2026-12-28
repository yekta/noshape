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

/// The new look's one arrow, of a dropdown and of a fold, drawn at [`crate::arrow_size`].
pub const ARROW_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M3 8L12 16.5L21 8"/></svg>"#;
pub const ARROW_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M3 16L12 7.5L21 16"/></svg>"#;
pub const ARROW_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3L16.5 12L8 21"/></svg>"#;
pub const ARROW_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M16 3L7.5 12L16 21"/></svg>"#;

/// The new look's check and cross, with the round ends of its other icons.
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.75L9.75 17.5L19 7"/></svg>"#;
const CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"><path d="M5.5 5.5L18.5 18.5M18.5 5.5L5.5 18.5"/></svg>"#;

pub fn glyph(glyph: Glyph, size: f32, color: Hsla) -> Icon {
    let arrow = match glyph {
        Glyph::ChevronDown => Some(ARROW_DOWN),
        Glyph::ChevronRight => Some(ARROW_RIGHT),
        Glyph::ChevronLeft => Some(ARROW_LEFT),
        _ => None,
    };
    if let (true, Some(data)) = (crate::floating(), arrow) {
        let side = crate::arrow_size();
        return Icon::empty().data(data).size(px(side)).m(px((size - side).max(0.) / 2.)).text_color(color);
    }
    let sign = match glyph {
        Glyph::Check => Some(CHECK),
        Glyph::Close => Some(CLOSE),
        _ => None,
    };
    if let (true, Some(data)) = (crate::floating(), sign) {
        return Icon::empty().data(data).size(px(size)).text_color(color);
    }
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
