//! Shadows typed into a screen: Classic's stay as they are, the new look has one for each thing that floats.

use gpui_kit::{BoxShadow, Styled as _, div, hsla, point, px};

use crate::{floating, shadow};

/// Black, `y` px down, `blur` px soft.
fn typed(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    vec![BoxShadow { color: hsla(0., 0., 0., alpha), offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }]
}

/// Under a small part that stands on its ground: a handle, a pressed tab, a picture of a page.
pub fn control_shadow(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.control) } else { typed(y, blur, alpha) }
}

/// Black, as far right as it is down, in Classic; a small part's in the new look.
pub fn aslant_shadow(by: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.control) } else { vec![BoxShadow { offset: point(px(by), px(by)), ..typed(by, blur, alpha).remove(0) }] }
}

/// Under a menu, a list or a card that opens from something.
pub fn popup_shadow(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.popup) } else { typed(y, blur, alpha) }
}

/// Under a window of its own.
pub fn dialog_shadow(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.dialog) } else { typed(y, blur, alpha) }
}

/// The kit's small shadow in Classic.
pub fn small_shadow() -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.control) } else { div().shadow_sm().style().box_shadow.clone().unwrap_or_default() }
}

/// The kit's middle shadow in Classic: menus and lists.
pub fn menu_shadow() -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.popup) } else { div().shadow_md().style().box_shadow.clone().unwrap_or_default() }
}

/// The kit's large shadow in Classic.
pub fn large_shadow() -> Vec<BoxShadow> {
    if floating() { shadow(|s| &s.dialog) } else { div().shadow_lg().style().box_shadow.clone().unwrap_or_default() }
}
