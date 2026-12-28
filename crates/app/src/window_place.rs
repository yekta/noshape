//! Where a document's window stands: a restart for an update opens each window where it was (updates.rs), and a new
//! window opens where the last one was, a step beside those that are open.

use gpui_kit::*;
use serde_json::{Value, json};
use std::collections::HashMap;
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
        let own = window.inner_window_bounds();
        // X11 reports a maximized or full screen window's bounds, not the ones it goes back to.
        let normal = |b| cx.try_global::<Places>().and_then(|p| p.open.get(&window.window_handle().window_id())).map_or(b, |w| w.place.bounds.get_bounds());
        let bounds = match own {
            WindowBounds::Fullscreen(b) => WindowBounds::Fullscreen(normal(b)),
            own if window.is_fullscreen() => WindowBounds::Fullscreen(normal(own.get_bounds())),
            WindowBounds::Maximized(b) => WindowBounds::Maximized(normal(b)),
            own => own,
        };
        WindowPlace { bounds, screen }
    }

    /// Open a window here, on a screen there is now.
    pub fn apply(&self, options: &mut WindowOptions, cx: &App) {
        let displays = cx.displays();
        let Some((on, bounds)) = on_a_screen(self.bounds.get_bounds(), self.screen_of(&displays), &screens(&displays)) else { return };
        options.display_id = Some(displays[on].id());
        options.window_bounds = Some(match self.bounds {
            WindowBounds::Windowed(_) => WindowBounds::Windowed(bounds),
            WindowBounds::Maximized(_) => WindowBounds::Maximized(bounds),
            WindowBounds::Fullscreen(_) => WindowBounds::Fullscreen(bounds),
        });
    }

    fn screen_of(&self, displays: &[std::rc::Rc<dyn PlatformDisplay>]) -> Option<usize> {
        let own = self.screen.as_ref()?;
        displays.iter().position(|d| d.uuid().is_ok_and(|id| id.to_string() == *own))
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

/// A screen: all of it, and what menu bars and docks leave free.
#[derive(Clone, Copy)]
struct Screen {
    all: Bounds<Pixels>,
    free: Bounds<Pixels>,
}

fn screens(displays: &[std::rc::Rc<dyn PlatformDisplay>]) -> Vec<Screen> {
    displays.iter().map(|d| Screen { all: d.bounds(), free: d.visible_bounds() }).collect()
}

/// `own` as it is where a screen reaches its top (its own screen first), else moved onto one and no larger than it.
fn on_a_screen(own: Bounds<Pixels>, on: Option<usize>, screens: &[Screen]) -> Option<(usize, Bounds<Pixels>)> {
    let desk = screens.iter().map(|s| s.all).reduce(|a, b| a.union(&b))?;
    let fits = own.size.width <= desk.size.width && own.size.height <= desk.size.height;
    let reached = |i: &usize| [0.25, 0.75].iter().any(|part| screens[*i].all.contains(&point(own.origin.x + own.size.width * *part, own.origin.y)));
    let inside = |i: &usize| screens[*i].all.contains(&own.origin) && screens[*i].all.contains(&own.bottom_right());
    if fits && let Some(i) = on.filter(reached).or_else(|| (0..screens.len()).find(inside)) {
        return Some((i, own));
    }
    let i = on.unwrap_or(0);
    let free = screens[i].free;
    let size = own.size.min(&free.size);
    let last = free.bottom_right() - point(size.width, size.height);
    Some((i, Bounds { origin: own.origin.max(&free.origin).min(&last), size }))
}

/// `own`, or a step on from the windows at `others`: down to the right, from the screen's corner again where that
/// leaves the screen, and smaller where a window as big as the screen has no other place.
fn beside(own: Bounds<Pixels>, others: &[Point<Pixels>], free: Bounds<Pixels>, step: Pixels) -> Bounds<Pixels> {
    let taken = |at: Point<Pixels>| others.iter().any(|o| (o.x - at.x).abs() < step / 2. && (o.y - at.y).abs() < step / 2.);
    if !taken(own.origin) {
        return own;
    }
    // One place more than there are windows: one of them is free.
    let steps = |from: Point<Pixels>| (0..=others.len()).map(move |k| from + point(step, step) * k as f32);
    let end = free.bottom_right();
    let fits = |at: &Point<Pixels>| at.x + own.size.width <= end.x && at.y + own.size.height <= end.y;
    if let Some(origin) = steps(own.origin).chain(steps(free.origin)).find(|at| !taken(*at) && fits(at)) {
        return Bounds { origin, ..own };
    }
    let origin = steps(free.origin).find(|at| !taken(*at)).unwrap_or(own.origin);
    Bounds { origin, size: own.size.min(&size(end.x - origin.x, end.y - origin.y)) }
}

/// The document windows' places, and the last one's, kept in a file for the next start.
struct Places {
    file: PathBuf,
    last: Option<WindowPlace>,
    open: HashMap<WindowId, Followed>,
}
impl Global for Places {}

struct Followed {
    /// With the bounds it has, or goes back to, as a normal window.
    place: WindowPlace,
    _follow: Entity<Follow>,
}

/// Notes a window's place once it has settled: a system tells of the new bounds and of the new state apart.
struct Follow {
    noting: Task<()>,
    _subs: [Subscription; 2],
}
const SETTLED: std::time::Duration = std::time::Duration::from_millis(300);

/// Keep the last document window's place in `file`. Without this (tests, scripted runs) every window opens at the
/// default size.
pub fn init(file: PathBuf, cx: &mut App) {
    let last = std::fs::read(&file).ok().and_then(|b| WindowPlace::from_json(&serde_json::from_slice(&b).ok()?));
    cx.set_global(Places { file, last, open: HashMap::new() });
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<Places>().open.remove(&id);
    })
    .detach();
    // A window moved just before quitting.
    cx.on_app_quit(|cx| {
        if let Some(front) = cx.active_window() {
            let _ = front.update(cx, |_, window, cx| note(window, cx));
        }
        if let Some((file, place)) = to_write(cx) {
            let _ = std::fs::write(file, place);
        }
        async {}
    })
    .detach();
}

/// Where a new document window opens: the last one's place, beside the document windows that are open there.
pub fn place_new(options: &mut WindowOptions, cx: &App) {
    let Some(places) = cx.try_global::<Places>() else { return };
    let Some(last) = &places.last else {
        return beside_open(options, places, cx);
    };
    let normal = last.bounds.get_bounds();
    let alone = !places.open.values().any(|w| w.place.screen == last.screen);
    let bounds = if alone && matches!(last.bounds, WindowBounds::Maximized(_)) { last.bounds } else { WindowBounds::Windowed(normal) };
    WindowPlace { bounds, screen: last.screen.clone() }.apply(options, cx);
    if !alone {
        beside_open(options, places, cx);
    }
}

fn beside_open(options: &mut WindowOptions, places: &Places, cx: &App) {
    let Some(display) = options.display_id.and_then(|id| cx.find_display(id)).or_else(|| cx.primary_display()) else { return };
    let Some(WindowBounds::Windowed(own)) = options.window_bounds else { return };
    let screen = display.uuid().ok().map(|id| id.to_string());
    let others: Vec<_> = places.open.values().filter(|w| w.place.screen == screen).map(|w| w.place.bounds.get_bounds().origin).collect();
    options.window_bounds = Some(WindowBounds::Windowed(beside(own, &others, display.visible_bounds(), px(crate::ui::navbar_h()))));
}

/// Follow a document window that opened at `opened`.
pub fn follow(opened: Option<WindowBounds>, window: &mut Window, cx: &mut App) {
    if !cx.has_global::<Places>() {
        return;
    }
    let mut place = WindowPlace::of(window, cx);
    place.bounds = opened.unwrap_or(place.bounds);
    let follow = cx.new(|cx| Follow {
        noting: Task::ready(()),
        _subs: [cx.observe_window_bounds(window, Follow::changed), cx.observe_window_activation(window, Follow::changed)],
    });
    let places = cx.global_mut::<Places>();
    places.last = Some(place.clone());
    places.open.insert(window.window_handle().window_id(), Followed { place, _follow: follow });
}

impl Follow {
    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.noting = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SETTLED).await;
            let _ = this.update_in(cx, |_, window, cx| {
                note(window, cx);
                let Some((file, place)) = to_write(cx) else { return };
                cx.background_spawn(async move {
                    let _ = std::fs::write(file, place);
                })
                .detach();
            });
        });
    }
}

/// The place of `window`, if it is a document window in front, is the last one.
fn note(window: &Window, cx: &mut App) {
    if !window.is_window_active() || !cx.has_global::<Places>() {
        return;
    }
    let place = WindowPlace::of(window, cx);
    let places = cx.global_mut::<Places>();
    let Some(followed) = places.open.get_mut(&window.window_handle().window_id()) else { return };
    followed.place = place.clone();
    places.last = Some(place);
}

fn to_write(cx: &App) -> Option<(PathBuf, Vec<u8>)> {
    let places = cx.try_global::<Places>()?;
    Some((places.file.clone(), serde_json::to_vec(&places.last.as_ref()?.to_json()).ok()?))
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

#[cfg(test)]
#[path = "window_place_tests.rs"]
mod tests;
