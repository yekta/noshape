use crate::Gallery;
use gpui_kit::Context;
use noshape_theme::{Theme, ThemeError, parse};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

const NAMES: [&str; 2] = ["light", "dark"];

fn file(name: &str) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../theme/themes")).join(format!("{name}.toml"))
}

/// The theme's file as it is now, else as built in.
fn source(name: &str) -> Option<String> {
    std::fs::read_to_string(file(name)).ok().or_else(|| noshape_theme::shipped_source(name))
}

pub fn load() -> Result<[&'static Theme; 2], ThemeError> {
    let read = |name: &str| parse(name, &source(name).unwrap_or_default(), &source).map(|theme| &*Box::leak(Box::new(theme)));
    Ok([read(NAMES[0])?, read(NAMES[1])?])
}

/// Shows the theme files again when one was saved; a mistake in one is printed and the last good look stays.
pub fn watch(cx: &mut Context<Gallery>) {
    let saved = || NAMES.map(|name| std::fs::metadata(file(name)).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH));
    cx.spawn(async move |this, cx| {
        let mut seen = saved();
        loop {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let now = saved();
            if now == seen {
                continue;
            }
            seen = now;
            let themes = match load() {
                Ok(themes) => themes,
                Err(e) => {
                    eprintln!("{e}");
                    continue;
                }
            };
            let shown = this.update(cx, |this, cx| {
                this.themes = themes;
                cx.notify();
            });
            if shown.is_err() {
                return;
            }
        }
    })
    .detach();
}
