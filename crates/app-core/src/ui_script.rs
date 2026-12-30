//! The interaction parity suite's hooks (tests/ui-parity/README.md): with
//! `NOSHAPE_UI_SCRIPT` set, named controls record their window bounds as they
//! are painted, so the app's driver clicks them by name ("field:Depth",
//! "feature:Extrude 1"). Off, `mark` returns the element untouched.

use gpui_kit::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Whether the app runs a ui-parity scenario.
pub fn active() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NOSHAPE_UI_SCRIPT").is_some())
}

/// The exact (sub-pixel) point a scenario's model target projects to: the driver clicks its whole pixel, as Chrome
/// reports whole pixels to live's page, but Chrome hit-tests rows at the exact point (live's recorder: a menu opened
/// over the pointer has the row under it hovered only then). See [`pointer_between_pixels`].
static EXACT: Mutex<Option<Point<Pixels>>> = Mutex::new(None);

/// The driver's click target before it is put at whole pixels.
pub fn set_exact_pointer(p: Option<Point<Pixels>>) {
    if let Ok(mut e) = EXACT.lock() {
        *e = p;
    }
}

/// The exact target noted last ([`set_exact_pointer`]).
pub fn exact_pointer() -> Option<Point<Pixels>> {
    EXACT.lock().ok().and_then(|e| *e)
}

/// Whether the pointer at `at` lies between pixel edges (right of its whole pixel): a real pointer's own fraction, or
/// under a scenario the exact target the driver clicked at `at`.
pub fn pointer_between_pixels(at: Point<Pixels>) -> bool {
    let exact = active().then(|| EXACT.lock().ok().and_then(|e| *e)).flatten().filter(|e| e.x.floor() == at.x.floor() && e.y.floor() == at.y.floor());
    f32::from(exact.unwrap_or(at).x).fract() > 1e-3
}

/// Each named control's window and bounds when last painted.
type Marks = Mutex<HashMap<String, (WindowId, Bounds<Pixels>)>>;

fn bounds() -> &'static Marks {
    static B: OnceLock<Marks> = OnceLock::new();
    B.get_or_init(Default::default)
}

type PageState = std::rc::Rc<dyn Fn(&mut Window, &mut App) -> serde_json::Value>;

thread_local! {
    static PAGES: std::cell::RefCell<HashMap<WindowId, PageState>> = Default::default();
}

/// How the driver reads window `window`'s state (README "state"): each kind of window (a document, the documents
/// page, Preferences) registers its reader when it opens.
pub fn register_page(window: WindowId, state: impl Fn(&mut Window, &mut App) -> serde_json::Value + 'static) {
    if active() {
        PAGES.with(|p| p.borrow_mut().insert(window, std::rc::Rc::new(state)));
    }
}

/// A file dialog's answer, waiting for the scenario's `pick_files` step.
type PendingPick = Box<dyn FnOnce(Vec<std::path::PathBuf>, &mut App)>;

thread_local! {
    static PICK: std::cell::RefCell<Option<PendingPick>> = const { std::cell::RefCell::new(None) };
}

/// While a scenario runs, a file dialog shows nothing and waits for its `pick_files` step (live's runner intercepts the
/// browser's dialog the same way).
pub fn await_pick(then: PendingPick) {
    PICK.with(|p| *p.borrow_mut() = Some(then));
}

/// Answer the waiting file dialog with `paths`; false when none waits.
pub fn answer_pick(paths: Vec<std::path::PathBuf>, cx: &mut App) -> bool {
    let Some(then) = PICK.with(|p| p.borrow_mut().take()) else { return false };
    then(paths, cx);
    true
}

/// The state of window `window`, read by its registered reader.
pub fn page_state(window: &mut Window, cx: &mut App) -> Option<serde_json::Value> {
    let f = PAGES.with(|p| p.borrow().get(&window.window_handle().window_id()).cloned())?;
    Some(f(window, cx))
}

/// `el` recording its bounds under `name` each time it is painted.
pub fn mark<E: ParentElement>(el: E, name: impl FnOnce() -> String) -> E {
    mark_with(el, name, Taken::Replace)
}

/// [`mark`] where the first element drawn with the name keeps it (live's runner takes the first match: a panel's
/// first ⋯).
pub fn mark_first<E: ParentElement>(el: E, name: impl FnOnce() -> String) -> E {
    mark_with(el, name, Taken::Keep)
}

/// [`mark`] for rows that can read the same: the first drawn has the name, the next ones "<name>#1", "<name>#2".
pub fn mark_numbered<E: ParentElement>(el: E, name: impl FnOnce() -> String) -> E {
    mark_with(el, name, Taken::Number)
}

/// What an element does whose name another one drawn before it has.
#[derive(Clone, Copy, PartialEq)]
enum Taken {
    Replace,
    Keep,
    Number,
}

fn mark_with<E: ParentElement>(el: E, name: impl FnOnce() -> String, taken: Taken) -> E {
    if !active() {
        return el;
    }
    let name = name();
    el.child(
        canvas(
            move |b, window, _| {
                let mut name = name;
                if let Ok(mut m) = bounds().lock() {
                    match taken {
                        Taken::Keep if m.contains_key(&name) => return,
                        Taken::Number => name = numbered(name, |n| m.contains_key(n)),
                        _ => {}
                    }
                    m.insert(name.clone(), (window.window_handle().window_id(), b));
                }
                if let Ok(mut c) = clips().lock() {
                    c.insert(name.clone(), window.content_mask().bounds);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

/// `name`, or the first of "<name>#1", "<name>#2" … that isn't `taken`.
fn numbered(name: String, taken: impl Fn(&str) -> bool) -> String {
    if !taken(&name) {
        return name;
    }
    (1..).map(|i| format!("{name}#{i}")).find(|n| !taken(n)).unwrap_or(name)
}

/// `el` in a box recording its bounds under `name` (for elements that take no
/// children); `el` itself when no scenario runs.
pub fn wrap(el: AnyElement, name: impl FnOnce() -> String) -> AnyElement {
    if !active() {
        return el;
    }
    mark(div().relative().child(el), name).into_any_element()
}

/// [`wrap`] for a list's row: its box keeps the row's margins (a plain one lets them out, and the rows of a list stood
/// closer in a scenario than in the app).
pub fn wrap_row(el: AnyElement, name: impl FnOnce() -> String) -> AnyElement {
    if !active() {
        return el;
    }
    mark(div().relative().flex().flex_col().child(el), name).into_any_element()
}

fn open_list_slot() -> &'static Mutex<Option<serde_json::Value>> {
    static L: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

/// A dropdown list drawn open (`Some`, as `state.list`) or closed.
pub fn note_list(list: Option<serde_json::Value>) {
    if let Ok(mut l) = open_list_slot().lock() {
        *l = list;
    }
}

/// The dropdown list open now, if any.
pub fn open_list() -> Option<serde_json::Value> {
    open_list_slot().lock().ok()?.clone()
}

thread_local! {
    /// The tooltip drawn last on this thread (the UI thread: the scenario runner's, each UI test's own).
    static TOOLTIP: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// A tooltip drawn now (`state.tooltip`; UI tests read it too); the driver clears it and redraws before reading.
pub fn note_tooltip(text: &str) {
    TOOLTIP.with(|t| *t.borrow_mut() = Some(text.to_string()));
}

/// The tooltip drawn since the last [`clear_tooltip`], if any.
pub fn shown_tooltip() -> Option<String> {
    TOOLTIP.with(|t| t.borrow().clone())
}

pub fn clear_tooltip() {
    TOOLTIP.with(|t| *t.borrow_mut() = None);
}

fn dialog_slot() -> &'static Mutex<Option<serde_json::Value>> {
    static D: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();
    D.get_or_init(Default::default)
}

/// A modal drawn now (`state.dialog`: its title and fields, as a feature dialog's); the driver clears it and
/// redraws before reading, so a closed one is gone.
pub fn note_dialog(dialog: impl FnOnce() -> serde_json::Value) {
    if !active() || DIALOG_PINNED.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    TITLE_ONLY_MODAL.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut d) = dialog_slot().lock() {
        *d = Some(dialog());
    }
}

static DIALOG_PINNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A click in a modal left the focus on the page (live: the clicked button went away with its box, the browser's
/// focus fell to the body): the state reads "none", not a modal's "other", until the modal closes.
static PAGE_FOCUS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn release_focus_to_page() {
    PAGE_FOCUS.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the focus was left on the page; `modal_open` false clears it.
pub fn page_focus(modal_open: bool) -> bool {
    if !modal_open {
        PAGE_FOCUS.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    PAGE_FOCUS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A panel that stays `state.dialog` whatever else the frame notes (a drawing's Sheets panel: live's recorder reads
/// the first panel of the page, live2 drw-sheet-properties).
pub fn note_dialog_pinned(dialog: impl FnOnce() -> serde_json::Value) {
    if !active() {
        return;
    }
    if let Ok(mut d) = dialog_slot().lock() {
        *d = Some(dialog());
        DIALOG_PINNED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

fn fields_slot() -> &'static Mutex<Vec<serde_json::Value>> {
    static F: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    F.get_or_init(Default::default)
}

/// A field of the panel being drawn (`{"label", "kind", "text"}`), taken by the panel's [`note_dialog_fields`].
pub fn note_field(field: impl FnOnce() -> serde_json::Value) {
    if !active() {
        return;
    }
    if let Ok(mut f) = fields_slot().lock() {
        f.push(field());
    }
}

thread_local! {
    /// The page section being drawn (Preferences' headings): its controls are named "<section> › <label>".
    static SECTION: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The page section drawn from now on (a Preferences heading).
pub fn set_section(title: &str) {
    if active() {
        SECTION.with(|s| *s.borrow_mut() = title.to_string());
    }
}

/// `label` in the section being drawn: "Units › Length default unit".
pub fn in_section(label: &str) -> String {
    SECTION.with(|s| {
        let s = s.borrow();
        if s.is_empty() { label.to_string() } else { format!("{s} › {label}") }
    })
}

/// A page control drawn now, named in its section (`kind`: select, checkbox, radio, button; `value`: its shown
/// value, checked or enabled state). Returns the name its mark should carry after `kind:` ("Units › Save changes").
pub fn note_control(label: &str, kind: &str, value: serde_json::Value) -> String {
    let name = in_section(label);
    if active() {
        let field = serde_json::json!({ "label": name, "kind": kind, "value": value });
        note_field(|| field);
    }
    name
}

/// Names the first field noted without a label (a select drawn before the label put over it), in its section.
pub fn label_last_field(label: &str) {
    if !active() {
        return;
    }
    let name = in_section(label);
    if let Ok(mut f) = fields_slot().lock()
        && let Some(field) = f.iter_mut().find(|f| f["label"].is_null())
    {
        field["label"] = serde_json::json!(name);
        if let Some(o) = field.as_object_mut() {
            o.remove("id");
        }
    }
}

/// The fields noted since the last take (a page's: Preferences).
pub fn take_fields() -> Vec<serde_json::Value> {
    let all = fields_slot().lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
    // A page drawn more than once since: each field once, as last drawn, in the order first drawn.
    let mut out: Vec<serde_json::Value> = Vec::new();
    for f in all {
        match out.iter_mut().find(|o| o["label"] == f["label"]) {
            Some(o) => *o = f,
            None => out.push(f),
        }
    }
    out
}

/// A panel drawn now (☰ › Workspace units…) as `state.dialog`, with the fields noted since the last one.
pub fn note_dialog_fields(title: &str) {
    if !active() {
        return;
    }
    let fields = fields_slot().lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default();
    note_dialog(|| serde_json::json!({ "title": title, "kind": "other", "tabs": [], "fields": fields, "error": null, "ok": "enabled" }));
}

fn message_slot() -> &'static Mutex<Option<String>> {
    static M: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    M.get_or_init(Default::default)
}

/// An alert drawn now that live's recorder reads as the page's `message` (the Edit shortcut popup's conflict).
pub fn note_message(text: String) {
    if !active() {
        return;
    }
    if let Ok(mut m) = message_slot().lock() {
        *m = Some(text);
    }
}

/// The alert noted since the last [`clear_dialog`].
pub fn noted_message() -> Option<String> {
    message_slot().lock().ok()?.clone()
}

/// Alert boxes and message bubbles by where they were painted (a window, notes before toasts, the top-left corner in
/// whole pixels): live's recorder reads every alert of the page as `message`, several joined by " / ", a panel's info
/// box before a toast (DOM order: vs-cfg-input-propagation's notice above its toast in the text), else top to bottom.
type PaintedMessages = Mutex<std::collections::BTreeMap<(u64, u8, i32, i32), String>>;

fn painted_messages() -> &'static PaintedMessages {
    static M: OnceLock<PaintedMessages> = OnceLock::new();
    M.get_or_init(Default::default)
}

/// `el` (an alert box, a message bubble) recording `text` as a `message` each time it is painted.
pub fn mark_message<E: ParentElement>(el: E, text: impl FnOnce() -> String) -> E {
    mark_message_ranked(el, 1, text)
}

/// [`mark_message`] for a panel's info box: read before the toasts whatever their place.
pub fn mark_note<E: ParentElement>(el: E, text: impl FnOnce() -> String) -> E {
    mark_message_ranked(el, 0, text)
}

fn mark_message_ranked<E: ParentElement>(el: E, rank: u8, text: impl FnOnce() -> String) -> E {
    if !active() {
        return el;
    }
    let text = text();
    el.child(
        canvas(
            move |b, window, _| {
                let id = window.window_handle().window_id().as_u64();
                if let Ok(mut m) = painted_messages().lock() {
                    m.insert((id, rank, f32::from(b.origin.y).round() as i32, f32::from(b.origin.x).round() as i32), text.clone());
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0(),
    )
}

/// The alerts `window` painted since the last [`clear_dialog`], top to bottom, and the one [`note_message`] noted.
pub fn window_message(window: WindowId) -> Option<String> {
    let id = window.as_u64();
    let mut all: Vec<String> = painted_messages().lock().ok()?.iter().filter(|((w, ..), _)| *w == id).map(|(_, t)| t.clone()).collect();
    all.extend(noted_message());
    (!all.is_empty()).then(|| all.join(" / "))
}

fn focus_slot() -> &'static Mutex<Option<serde_json::Value>> {
    static F: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();
    F.get_or_init(Default::default)
}

/// A page-level panel's text box drawn now with the keyboard (the Feature Studio search pane's Find text): the
/// focus a studio reports when none of its own controls has it.
pub fn note_focus(focus: impl FnOnce() -> serde_json::Value) {
    if !active() {
        return;
    }
    if let Ok(mut f) = focus_slot().lock() {
        *f = Some(focus());
    }
}

/// The focus noted since the last [`clear_dialog`].
pub fn noted_focus() -> Option<serde_json::Value> {
    focus_slot().lock().ok()?.clone()
}

/// Whether the noted dialog is a [`note_modal`] one, which takes the buttons drawn after it ([`note_button`]).
static TITLE_ONLY_MODAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A modal drawn now by its title and the buttons drawn after it ([`note_button`]), unless the frame noted it (or
/// another) in full with [`note_dialog`]. Its fields aren't read (not compared).
pub fn note_modal(title: &str) {
    if !active() {
        return;
    }
    let Ok(mut d) = dialog_slot().lock() else { return };
    // Each frame of the same modal draws its buttons again.
    let redrawn = TITLE_ONLY_MODAL.load(std::sync::atomic::Ordering::Relaxed) && d.as_ref().is_some_and(|d| d["title"] == title);
    if d.is_none() || redrawn {
        *d = Some(serde_json::json!({ "kind": "modal", "title": title, "buttons": [] }));
        TITLE_ONLY_MODAL.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The modal being noted is the in-app stand-in for the OS's file dialog (`"native": true`: live's recorder can't read
/// the OS's, so run.py leaves it out).
pub fn note_native_standin() {
    if !active() {
        return;
    }
    if let Ok(mut d) = dialog_slot().lock()
        && let Some(d) = d.as_mut()
    {
        d["native"] = serde_json::json!(true);
    }
}

/// A modal's button drawn now (os_ui's buttons): listed in the [`note_modal`] modal being drawn.
pub fn note_button(label: &str) {
    if !active() || !TITLE_ONLY_MODAL.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    if let Ok(mut d) = dialog_slot().lock()
        && let Some(b) = d.as_mut().and_then(|d| d["buttons"].as_array_mut())
    {
        b.push(serde_json::json!(label));
    }
}

/// A modal's field drawn now ([`crate::os_ui::modal_input`], [`crate::os_ui::modal_checkbox`]): listed in the
/// [`note_modal`] modal being drawn as live's recorder reads it, `{label, kind: input | checkbox | select, value}`.
pub fn note_modal_field(field: impl FnOnce() -> serde_json::Value) {
    if !active() || !TITLE_ONLY_MODAL.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    if let Ok(mut d) = dialog_slot().lock()
        && let Some(d) = d.as_mut()
    {
        let f = field();
        match d["fields"].as_array_mut() {
            Some(all) => all.push(f),
            None => d["fields"] = serde_json::json!([f]),
        }
    }
}

/// The modal drawn since the last [`clear_dialog`], if any.
pub fn open_dialog() -> Option<serde_json::Value> {
    dialog_slot().lock().ok()?.clone()
}

pub fn clear_dialog() {
    if let Ok(mut d) = dialog_slot().lock() {
        *d = None;
    }
    TITLE_ONLY_MODAL.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut m) = message_slot().lock() {
        *m = None;
    }
    if let Ok(mut m) = painted_messages().lock() {
        m.clear();
    }
    if let Ok(mut f) = focus_slot().lock() {
        *f = None;
    }
    DIALOG_PINNED.store(false, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut f) = fields_slot().lock() {
        f.clear();
    }
}

/// Forget every recorded control (before a frame that records what shows now).
pub fn clear() {
    if let Ok(mut m) = bounds().lock() {
        m.clear();
    }
    if let Ok(mut c) = clips().lock() {
        c.clear();
    }
}

/// Each named control's clip when last painted: the part of the window its scrolling containers let show.
fn clips() -> &'static Mutex<HashMap<String, Bounds<Pixels>>> {
    static C: OnceLock<Mutex<HashMap<String, Bounds<Pixels>>>> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// Where `name` can show: the clip of the scrolling containers around it (the driver scrolls a control into it).
pub fn clip_of(name: &str) -> Option<Bounds<Pixels>> {
    clips().lock().ok()?.get(name).copied()
}

/// The bounds `name` had when last painted.
pub fn bounds_of(name: &str) -> Option<Bounds<Pixels>> {
    bounds().lock().ok()?.get(name).map(|(_, b)| *b)
}

/// Where live's recorder clicks "empty": window pixel (1560, 960) (live-pw uip/run.mjs), on the graphics' lower edge.
/// Moved up into the graphics where the look's tab bar is taller and lies there.
pub fn fixed_empty() -> Point<Pixels> {
    empty_above(bounds_of("tab-bar"), px(noshape_ui::t().shell.side))
}

/// `gap`: what the look leaves free between the graphics and the bar.
fn empty_above(tab_bar: Option<Bounds<Pixels>>, gap: Pixels) -> Point<Pixels> {
    let (live, above) = (point(1560., 960.).map(px), 8.);
    match tab_bar.map(|b| b.top() - gap) {
        Some(end) if live.y >= end => point(live.x, (end - px(above)).floor()),
        _ => live,
    }
}

/// The window `name` was last painted in, with its bounds there.
pub fn window_bounds_of(name: &str) -> Option<(WindowId, Bounds<Pixels>)> {
    bounds().lock().ok()?.get(name).copied()
}

/// Every recorded name starting with `prefix`, with its bounds.
pub fn named(prefix: &str) -> Vec<(String, Bounds<Pixels>)> {
    bounds().lock().map(|m| m.iter().filter(|(k, _)| k.starts_with(prefix)).map(|(k, (_, b))| (k.clone(), *b)).collect()).unwrap_or_default()
}

/// `state.focus` for a text field with the keyboard: its text and selection in characters.
pub fn field_focus(label: &str, st: &gpui_kit::component::input::InputState) -> serde_json::Value {
    let text = st.value().to_string();
    let sel = st.selected_range();
    let chars = |b: usize| text.get(..b.min(text.len())).map_or(0, |t| t.chars().count());
    let (a, b) = (chars(sel.start), chars(sel.end));
    serde_json::json!({ "kind": "field", "label": label, "text": text, "selection": [a, b], "all": a == 0 && b == text.chars().count() && b > 0 })
}

#[cfg(test)]
mod tests {
    use super::{empty_above, numbered};
    use gpui_kit::{Bounds, point, px, size};

    /// Live hm1228-drw-cfgasm5: two rows of one part in the Sheets panel, `"nth"` 0 and 1.
    #[test]
    fn rows_that_read_the_same_are_numbered() {
        let mut drawn: Vec<String> = Vec::new();
        for row in ["sheet_ref:Part 1", "sheet_ref:Part 2", "sheet_ref:Part 1", "sheet_ref:Part 1"] {
            let name = numbered(row.into(), |n| drawn.iter().any(|d| d == n));
            drawn.push(name);
        }
        assert_eq!(drawn, ["sheet_ref:Part 1", "sheet_ref:Part 2", "sheet_ref:Part 1#1", "sheet_ref:Part 1#2"]);
    }

    /// qa 12-28: in the new look the taller tab bar lay on live's pixel, and the 3D view got no click.
    #[test]
    fn an_empty_click_stays_in_the_graphics_above_a_taller_tab_bar() {
        let live = point(px(1560.), px(960.));
        let bar = |top: f32| Some(Bounds::new(point(px(0.), px(top)), size(px(1600.), px(1000. - top))));
        assert_eq!(empty_above(None, px(6.)), live);
        assert_eq!(empty_above(bar(969.), px(0.)), live, "Classic's bar is under it");
        assert_eq!(empty_above(bar(952.), px(0.)), point(live.x, px(944.)), "on the bar");
        assert_eq!(empty_above(bar(964.), px(6.)), point(live.x, px(950.)), "in the gap over the bar");
    }
}
