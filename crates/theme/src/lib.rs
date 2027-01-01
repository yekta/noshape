//! Noshape's design tokens as plain data (docs/DESIGN.md): theme files in TOML, checked and resolved into a [`Theme`].
//!
//! A colour is `"#rrggbb"`, a palette colour (`"gray.200"`) or another role (`"text.primary"`), with an optional opacity:
//! `"gray.1000 / 40%"`, `"accent.fill / opacity.muted"`. A number may name another number (`"radius.control"`). A theme
//! that `extends` another gives only what differs, and references see the values it changed.

mod color;
mod contrast;
mod listed;
mod own;
#[cfg(test)]
mod page;
mod parse;
mod tokens;

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

pub use color::Color;
pub use contrast::{Shortfall, shortfalls};
pub use listed::{Kind, Listed, listed};
pub use own::{EXAMPLES, Own, own, own_themes};
pub use parse::{HexMap, Problem, ShadowLayer, ThemeError, parse};
pub use tokens::*;

/// The themes that ship with the app: name and source.
pub const SHIPPED: [(&str, &str); 4] = [("light", include_str!("../themes/light.toml")), ("dark", include_str!("../themes/dark.toml")), ("classic-light", include_str!("../themes/classic-light.toml")), ("classic-dark", include_str!("../themes/classic-dark.toml"))];

/// A shipped theme's source, for `parse`.
pub fn shipped_source(name: &str) -> Option<String> {
    SHIPPED.iter().find(|(n, _)| *n == name).map(|(_, source)| source.to_string())
}

/// A shipped theme, read once.
pub fn shipped(name: &str) -> Option<&'static Theme> {
    static THEMES: [OnceLock<Theme>; SHIPPED.len()] = [const { OnceLock::new() }; SHIPPED.len()];
    let i = SHIPPED.iter().position(|(n, _)| *n == name)?;
    Some(THEMES[i].get_or_init(|| parse(name, SHIPPED[i].1, &shipped_source).unwrap_or_else(|e| panic!("a shipped theme is broken:\n{e}"))))
}

pub fn is_shipped(theme: &'static Theme) -> bool {
    SHIPPED.iter().any(|(name, _)| shipped(name).is_some_and(|t| std::ptr::eq(t, theme)))
}

static CURRENT: AtomicPtr<Theme> = AtomicPtr::new(std::ptr::null_mut());
static LIGHT: AtomicPtr<Theme> = AtomicPtr::new(std::ptr::null_mut());

thread_local! {
    static SCOPE: Cell<Option<&'static Theme>> = const { Cell::new(None) };
}

/// Runs `f` with `theme` in effect on this thread: a drawing's sheet that stays light, the gallery's two halves.
pub fn scoped<R>(theme: &'static Theme, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<&'static Theme>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPE.set(self.0);
        }
    }
    let _restore = Restore(SCOPE.replace(Some(theme)));
    f()
}

/// The theme in effect; Classic light until [`set_current`].
pub fn current() -> &'static Theme {
    if let Some(theme) = SCOPE.get() {
        return theme;
    }
    // SAFETY: only `set_current` stores a pointer, and it takes a `&'static Theme`.
    unsafe { CURRENT.load(Ordering::Acquire).as_ref() }.unwrap_or_else(default_theme)
}

/// The theme of what stays light in dark mode (a drawing and its dialogs): the current one's light sibling, once
/// [`set_light_part`] has named it.
pub fn light_part() -> &'static Theme {
    if let Some(theme) = SCOPE.get() {
        return theme;
    }
    // SAFETY: only `set_light_part` stores a pointer, and it takes a `&'static Theme`.
    unsafe { LIGHT.load(Ordering::Acquire).as_ref() }.unwrap_or_else(current)
}

pub fn set_light_part(theme: &'static Theme) {
    LIGHT.store(std::ptr::from_ref(theme).cast_mut(), Ordering::Release);
}

/// Whether the new look shows until the user picks one, or Classic.
pub const NEW_BY_DEFAULT: bool = false;

#[cold]
fn default_theme() -> &'static Theme {
    shipped(if NEW_BY_DEFAULT { "light" } else { "classic-light" }).expect("the theme ships with the app")
}

pub fn set_current(theme: &'static Theme) {
    CURRENT.store(std::ptr::from_ref(theme).cast_mut(), Ordering::Release);
}

#[cfg(test)]
mod apart;
#[cfg(test)]
mod tests;
