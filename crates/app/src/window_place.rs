//! Where a document's window stands: a restart for an update writes it beside the document and opens the window there
//! again (updates.rs). A screen that is gone, or no longer reaches the window's top, keeps the window's size only.

use gpui_kit::*;
use serde_json::{Value, json};
use std::path::PathBuf;

/// A window's place: normal, maximized or full screen, its bounds when normal, and the screen it is on.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowPlace {
    pub bounds: WindowBounds,
    pub screen: Option<String>,
}

/// A document that was open, with its window's place if it is known.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenDocument {
    pub path: PathBuf,
    pub place: Option<WindowPlace>,
}

impl WindowPlace {
    pub fn of(window: &Window, cx: &App) -> Self {
        let screen = window.display(cx).and_then(|d| d.uuid().ok()).map(|id| id.to_string());
        WindowPlace { bounds: window.inner_window_bounds(), screen }
    }

    /// Open a window here.
    pub fn apply(&self, options: &mut WindowOptions, cx: &App) {
        let screen = cx.displays().into_iter().find(|d| self.screen.is_some() && d.uuid().ok().map(|id| id.to_string()) == self.screen);
        let own = self.bounds.get_bounds();
        let reached = screen.as_ref().is_some_and(|d| {
            let top = |part: f32| point(own.origin.x + own.size.width * part, own.origin.y);
            d.bounds().contains(&top(0.25)) || d.bounds().contains(&top(0.75))
        });
        options.display_id = screen.map(|d| d.id());
        let bounds = if reached { own } else { Bounds::centered(options.display_id, own.size, cx) };
        options.window_bounds = Some(match self.bounds {
            WindowBounds::Windowed(_) => WindowBounds::Windowed(bounds),
            WindowBounds::Maximized(_) => WindowBounds::Maximized(bounds),
            WindowBounds::Fullscreen(_) => WindowBounds::Fullscreen(bounds),
        });
    }

    fn to_json(&self) -> Value {
        let (state, b) = match self.bounds {
            WindowBounds::Windowed(b) => ("normal", b),
            WindowBounds::Maximized(b) => ("maximized", b),
            WindowBounds::Fullscreen(b) => ("fullscreen", b),
        };
        json!({ "state": state, "bounds": [b.origin.x.as_f32(), b.origin.y.as_f32(), b.size.width.as_f32(), b.size.height.as_f32()], "screen": self.screen })
    }

    fn from_json(v: &Value) -> Option<Self> {
        let n: Vec<f32> = v["bounds"].as_array()?.iter().filter_map(|n| n.as_f64().map(|n| n as f32)).collect();
        let [x, y, w, h] = n[..] else { return None };
        if w <= 0. || h <= 0. {
            return None;
        }
        let b = Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) };
        let bounds = match v["state"].as_str()? {
            "maximized" => WindowBounds::Maximized(b),
            "fullscreen" => WindowBounds::Fullscreen(b),
            _ => WindowBounds::Windowed(b),
        };
        Some(WindowPlace { bounds, screen: v["screen"].as_str().map(str::to_string) })
    }
}

/// The open documents, the front window's last: reopened in this order it is in front again.
pub fn open_documents(cx: &mut App) -> Vec<OpenDocument> {
    let mut open: Vec<_> = cx.try_global::<crate::files::OpenDocs>().map(|o| o.0.iter().map(|(p, w)| (p.clone(), *w)).collect()).unwrap_or_default();
    let front_first = cx.window_stack().unwrap_or_else(|| cx.active_window().into_iter().collect());
    open.sort_by_key(|(path, w)| (std::cmp::Reverse(front_first.iter().position(|f| f.window_id() == w.window_id()).unwrap_or(usize::MAX)), path.clone()));
    open.into_iter().map(|(path, w)| OpenDocument { path, place: w.update(cx, |_, window, cx| WindowPlace::of(window, cx)).ok() }).collect()
}

pub fn write_documents(docs: &[OpenDocument]) -> Vec<u8> {
    let docs: Vec<Value> = docs.iter().map(|d| json!({ "path": d.path.display().to_string(), "window": d.place.as_ref().map(WindowPlace::to_json) })).collect();
    serde_json::to_vec(&docs).unwrap_or_default()
}

/// The written list; up to v0.4.120 it held the paths alone.
pub fn read_documents(list: &[u8]) -> Vec<OpenDocument> {
    let docs: Vec<Value> = serde_json::from_slice(list).unwrap_or_default();
    docs.iter()
        .filter_map(|d| {
            let path = d.as_str().or_else(|| d["path"].as_str())?;
            Some(OpenDocument { path: path.into(), place: WindowPlace::from_json(&d["window"]) })
        })
        .collect()
}
