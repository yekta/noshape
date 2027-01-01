//! The interaction parity suite's driver (tests/ui-parity/README.md):
//! `NOSHAPE_UI_SCRIPT=<scenario.json>` builds the scenario's start document,
//! opens it, runs the steps through the window's own input dispatch (mouse
//! events at a named control or a model point, keystrokes as typed), writes
//! the state after each step to `NOSHAPE_UI_STATE_OUT` and quits.

use crate::workspace::Workspace;
use gpui_kit::*;
use noshape_part_studio_ui::part_studio::PartStudioView;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Whole run limit: past it the recording so far is written and the app exits with status 3.
const WATCHDOG: Duration = Duration::from_secs(180);

/// The watchdog past the scenario's own waits and 3 s a step (a debug build's step takes ~0.8 s past its wait, more on
/// a busy host: hm1221-userflow3's 481 steps ran 1,165-1,230 s on vibe2).
fn watchdog(scenario: &Value) -> Duration {
    let steps = scenario["steps"].as_array().map_or(&[][..], |s| s.as_slice());
    let waits: u64 = steps.iter().filter_map(|x| x["ms"].as_u64()).sum();
    WATCHDOG + Duration::from_millis(waits + 3000 * steps.len() as u64)
}

pub fn enabled() -> bool {
    noshape_app_core::ui_script::active()
}

fn scenario_path() -> PathBuf {
    PathBuf::from(std::env::var_os("NOSHAPE_UI_SCRIPT").unwrap_or_default())
}

/// The step the driver is on (0-based), for [`live_at`].
static STEP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The window pixel live's recorder clicked on the current step (NOSHAPE_UI_LIVE_AT, the take's `at` per step) when it
/// is the pixel of `p`'s own: the same layout, at most a pixel apart.
/// Where live's pointer rested before this step (run.py `live_pointer_from`): a click's approach starts there.
fn live_from() -> Option<Point<Pixels>> {
    static FROM: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let from = FROM.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_FROM")).unwrap_or_default());
    let a = from.get(STEP.load(std::sync::atomic::Ordering::Relaxed))?;
    Some(point(px(a.get(0)?.as_f64()? as f32), px(a.get(1)?.as_f64()? as f32)))
}
/// Whether live's recorder jumped the pointer straight to this step's target (run.py `live_jumps`: a timed step).
fn live_jump() -> bool {
    static JUMP: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let jump = JUMP.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_JUMP")).unwrap_or_default());
    jump.get(STEP.load(std::sync::atomic::Ordering::Relaxed)).and_then(Value::as_bool).unwrap_or(false)
}

/// Whether the take clicked its sketch points at round(px) (NOSHAPE_UI_SKETCH_POINTS_ROUND: recorded from 11-26 14:05,
/// recorder 11-26.1; its other targets and older takes at the fractional pixel Chrome truncates).
fn sketch_points_round() -> bool {
    std::env::var_os("NOSHAPE_UI_SKETCH_POINTS_ROUND").is_some()
}
/// The longest step of a pointer approach when live's recorder walked it (NOSHAPE_UI_PATH_STEP_PX: recorder 12-08.10 on,
/// every button-up move in <= 10 px steps; older takes moved in 3).
fn path_step_px() -> Option<f32> {
    std::env::var("NOSHAPE_UI_PATH_STEP_PX").ok()?.parse().ok().filter(|s: &f32| *s > 0.)
}

/// The take's `at` at this step when it is `p`'s own click: at most a pixel and a half apart.
fn live_click(p: Point<Pixels>) -> Option<Point<Pixels>> {
    let at = live_at()?;
    ((f32::from(at.x) - f32::from(p.x)).abs() <= 1.5 && (f32::from(at.y) - f32::from(p.y)).abs() <= 1.5).then_some(at)
}

/// Live's recorder moves a walked pointer about every 34 ms: Chrome paces its moves (median 33.7 ms over 2027 moves in
/// the hover logs of 40 hm1218 takes; a 20 ms walk crossed hm1218-parx's other-sketch line too fast to wake it).
const LIVE_MOVE_MS: u64 = 34;

/// A take's per-step list the runner passed in `name`: its JSON, or `@<file>` holding it (a long take's list passes
/// Linux's 128 KB limit on one variable).
fn live_env(name: &str) -> String {
    let v = std::env::var(name).unwrap_or_default();
    match v.strip_prefix('@') {
        Some(path) => std::fs::read_to_string(path).unwrap_or_default(),
        None => v,
    }
}

/// The ms between live's moves on this step (NOSHAPE_UI_LIVE_MOVE_MS, the take's `mt`: each move's time), when the take
/// has them.
fn live_move_gaps() -> Vec<u64> {
    live_move_times().windows(2).map(|w| (w[1] - w[0]).max(0.0).round() as u64).collect()
}

/// Each of live's moves on this step (ms), when the take logged them.
fn live_move_times() -> Vec<f64> {
    static MT: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let mt = MT.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_MOVE_MS")).unwrap_or_default());
    mt.get(STEP.load(std::sync::atomic::Ordering::Relaxed)).and_then(Value::as_array).map_or(Vec::new(), |a| a.iter().filter_map(Value::as_f64).collect())
}

/// How long live's pointer rested at a drag's start before the press (NOSHAPE_UI_LIVE_PRESS_MS, the take's `tdown` less
/// its `tmove`), at most 2 s: a rest lights what is there first (hm1218-hovcomb-ps P2: a box from the lit Front plane).
fn live_press_rest() -> Option<u64> {
    static REST: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let rest = REST.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_PRESS_MS")).unwrap_or_default());
    rest.get(STEP.load(std::sync::atomic::Ordering::Relaxed)).and_then(Value::as_f64).map(|ms| ms.clamp(0.0, 2000.0).round() as u64)
}

/// Where live's recorder clicked at this step (the take's `at`).
fn live_at() -> Option<Point<Pixels>> {
    static AT: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let at = AT.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_AT")).unwrap_or_default());
    let a = at.get(STEP.load(std::sync::atomic::Ordering::Relaxed))?;
    Some(point(px(a.get(0)?.as_f64()? as f32), px(a.get(1)?.as_f64()? as f32)))
}

/// The unrounded pixel live's recorder gave Chrome at this step (the take's `atExact`, NOSHAPE_UI_LIVE_EXACT) when it is
/// `p`'s own target: at most a pixel and a half apart.
fn live_exact(p: Point<Pixels>) -> Option<Point<Pixels>> {
    static EXACT: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let exact = EXACT.get_or_init(|| serde_json::from_str(&live_env("NOSHAPE_UI_LIVE_EXACT")).unwrap_or_default());
    let a = exact.get(STEP.load(std::sync::atomic::Ordering::Relaxed))?;
    let e = point(px(a.get(0)?.as_f64()? as f32), px(a.get(1)?.as_f64()? as f32));
    ((f32::from(e.x) - f32::from(p.x)).abs() <= 1.5 && (f32::from(e.y) - f32::from(p.y)).abs() <= 1.5).then_some(e)
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn out_path() -> PathBuf {
    std::env::var_os("NOSHAPE_UI_STATE_OUT").map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("noshape-ui-state.json"))
}

fn write(recording: &Value) {
    let text = serde_json::to_string_pretty(recording).unwrap_or_default();
    if let Err(e) = std::fs::write(out_path(), text) {
        eprintln!("UI-SCRIPT could not write {}: {e}", out_path().display());
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("UI-SCRIPT FAIL: {msg}");
    write(&json!({ "scenario": scenario_path().file_stem().map(|s| s.to_string_lossy().to_string()), "error": msg }));
    noshape_kernel::exit_now(2);
}

/// The run.py this app's recordings need (its own `PLAYER`).
const PLAYER: u32 = 2;

/// Why the scenario can't be played as live did it: an older run.py (`player`, its number) started this app, or a script
/// of live's (`js`) came with neither our own step for it nor run.py's word that it only read the page (`reads`).
fn unplayed(scenario: &Value, player: Option<&str>) -> Option<String> {
    if let Some(n) = player.and_then(|p| p.parse::<u32>().ok()).filter(|n| *n < PLAYER) {
        return Some(format!("NOT PLAYED: run.py is player {n}, this app's recordings need {PLAYER}"));
    }
    let silent = |s: &Value| s["do"] == "js" && !s["ours"].is_object() && s["reads"] != true;
    let i = scenario["steps"].as_array()?.iter().position(silent)?;
    let file = scenario["steps"][i]["file"].as_str().unwrap_or_default();
    let name = file.rsplit('/').next().unwrap_or_default();
    Some(format!("NOT PLAYED: step {}, {name}, is a script of live's that an old run.py passed over", i + 1))
}

/// The start document of the scenario, built in a scratch file (before the window opens).
pub fn prepare() -> Option<PathBuf> {
    let path = scenario_path();
    let scenario = read_json(&path).unwrap_or_else(|e| fail(&e));
    if let Some(why) = unplayed(&scenario, std::env::var("NOSHAPE_UI_PLAYER").ok().as_deref()) {
        fail(&why);
    }
    // A speed scenario's document (`"start_file"`: a copy of it is opened).
    if let Some(file) = scenario["start_file"].as_str() {
        let dir = std::env::temp_dir().join(format!("noshape-uip-{}", std::process::id()));
        let doc = dir.join(Path::new(file).file_name().unwrap_or_default());
        let copied = std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(file, &doc));
        copied.unwrap_or_else(|e| fail(&format!("start_file {file}: {e}")));
        return Some(doc);
    }
    let name = scenario["start"].as_str().unwrap_or("empty").to_string();
    let starts_path = std::env::var_os("NOSHAPE_UI_STARTS").map(PathBuf::from).unwrap_or_else(|| path.with_file_name("starts.json"));
    let starts = if name == "empty" { json!({}) } else { read_json(&starts_path).unwrap_or_else(|e| fail(&e)) };
    let mut start = if name == "empty" { json!({ "units": "mm", "features": [] }) } else { starts.get(&name).cloned().unwrap_or_else(|| fail(&format!("no start {name} in {}", starts_path.display()))) };
    // The document's Pressure unit, where live's isn't Pascal (README "### start").
    if let Some(unit) = scenario.get("pressure") {
        start["pressure"] = unit.clone();
    }
    // A start's files are beside starts.json, in files/ (README "### start").
    if start.get("files").is_some() {
        start["files_dir"] = json!(starts_path.with_file_name("files"));
    }
    // A page start (README "Documents page and Preferences"): its documents in the run's own documents folder.
    if start.get("page").is_some() {
        let Some(docs) = std::env::var_os("NOSHAPE_DOCUMENTS_DIR").map(PathBuf::from) else { fail("a page start needs NOSHAPE_DOCUMENTS_DIR (the run's own documents folder)") };
        build_documents(&docs, &start["documents"], &starts);
        noshape_start_ui::start_window::open_on_owned_by_me();
        return None;
    }
    let dir = std::env::temp_dir().join(format!("noshape-uip-{}", std::process::id()));
    let doc = dir.join(format!("{name}.noshape"));
    noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), &doc, &start).unwrap_or_else(|e| fail(&format!("start {name}: {e}")));
    Some(doc)
}

/// A page start's documents (`{"name", "start"}`, a start of starts.json; `"file"`, a copy of a document; `"folder"`
/// with its own `documents`) in `dir`.
fn build_documents(dir: &Path, docs: &Value, starts: &Value) {
    for d in docs.as_array().into_iter().flatten() {
        let name = d["name"].as_str().unwrap_or_else(|| fail(&format!("a start document without a name: {d}")));
        if d.get("documents").is_some() {
            let sub = dir.join(name);
            let _ = std::fs::create_dir_all(&sub);
            build_documents(&sub, &d["documents"], starts);
            continue;
        }
        let path = dir.join(format!("{name}.noshape"));
        // `"file"`: a copy of a document file (a speed run's real document).
        if let Some(file) = d["file"].as_str() {
            std::fs::copy(file, &path).unwrap_or_else(|e| fail(&format!("start document {name}: {file}: {e}")));
            noshape_app_core::doc_files::add_recent(&path);
            continue;
        }
        let start = match d["start"].as_str() {
            Some(s) => starts.get(s).cloned().unwrap_or_else(|| fail(&format!("no start {s}"))),
            None => json!({ "units": "mm", "features": [], "tabs": [] }),
        };
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), &path, &start).unwrap_or_else(|e| fail(&format!("start document {name}: {e}")));
        // Live's account opened each: they are in Recently opened.
        noshape_app_core::doc_files::add_recent(&path);
    }
}

/// The page a page start opens on ("documents", "preferences"), if the scenario's start is one.
pub fn page_start() -> Option<String> {
    let path = scenario_path();
    let scenario = read_json(&path).ok()?;
    let name = scenario["start"].as_str()?;
    let starts = std::env::var_os("NOSHAPE_UI_STARTS").map(PathBuf::from).unwrap_or_else(|| path.with_file_name("starts.json"));
    read_json(&starts).ok()?[name]["page"].as_str().map(str::to_string)
}

/// The name in ours of the document tab a scenario calls `tab`: a start's assembly is "start <name> asm", which live's
/// runner also finds as "Assembly 1" (cfg29-asm-change-configuration s25).
fn start_tab(tab: &str) -> String {
    if tab != "Assembly 1" {
        return tab.to_string();
    }
    let path = scenario_path();
    let starts = std::env::var_os("NOSHAPE_UI_STARTS").map(PathBuf::from).unwrap_or_else(|| path.with_file_name("starts.json"));
    let name = read_json(&path).ok().and_then(|s| s["start"].as_str().map(str::to_string)).unwrap_or_default();
    let start = read_json(&starts).map(|s| s[&name].clone()).unwrap_or_default();
    if start.get("assembly").is_none() || start.get("tabs").is_some() {
        return tab.to_string();
    }
    format!("start {name} asm")
}

/// The tab the scenario start opens on: its assembly ("start <name> asm") or its drawing ("<part> Drawing 1"); none for the
/// Part Studio.
fn opens_on_tab() -> Option<String> {
    let path = scenario_path();
    let scenario = read_json(&path).ok()?;
    let name = scenario["start"].as_str().unwrap_or("empty");
    let starts = std::env::var_os("NOSHAPE_UI_STARTS").map(PathBuf::from).unwrap_or_else(|| path.with_file_name("starts.json"));
    let start = read_json(&starts).ok()?[name].clone();
    // A scenario that first clicks a document tab opens on it (live's runner: appearance-part-row-configure's start is
    // config-blocks' Part Studio); whole-document starts (studios' scenarios, a start with tabs or a Feature Studio:
    // live2's runner builds them as documents, fs-studio / fs-custom, doc-files, doc-linked) open on the first tab and
    // click it.
    let whole = scenario["area"] == "studios"
        || ["tabs", "files"].iter().any(|k| start.get(*k).is_some_and(|t| t.as_array().is_some_and(|a| !a.is_empty())))
        || start.get("feature_studio").is_some()
        || start.get("linked").is_some();
    let first = &scenario["steps"][0];
    let tab_first = first["on"]["doc_tab"].as_str().filter(|_| !whole);
    if let Some(tab) = tab_first.filter(|_| first["do"] != "rclick") {
        return Some(start_tab(tab));
    }
    // A drawing made before the start's workspaces (`"first": true`, start merge-drawing): a whole document, opening on
    // its first tab as live's runner does.
    if start.get("drawing").is_some_and(|d| d["first"] != true) {
        return Some(noshape_ops::ui_parity::drawing_name(&start, &format!("start {name} asm")));
    }
    // A right-clicked tab is not opened: live's runner starts on the Part Studio (exp377-asm-tab's Assembly 1 menu).
    if tab_first.is_some() {
        return None;
    }
    // Live2's runner opens a Part Studio scenario on the start's Part Studio (its studioOnly, 12-01); the older ones that
    // click an instance (mass-properties-asm-two-instances) were recorded on the assembly.
    let names_instance = scenario["steps"].as_array().is_some_and(|steps| steps.iter().any(|s| s["on"].get("instance").is_some()));
    // (Or marked so: live's sv382 / pl383 takes, areas "selection" and "parts-list".)
    let studio_only = scenario["studioOnly"] == true || (scenario["area"] == "part-studio" && !names_instance);
    start.get("assembly").filter(|_| !studio_only).map(|_| format!("start {name} asm"))
}

/// A key name of the scenario format as a GPUI keystroke ("Enter", "mod+z", "shift+e", "#").
fn keystroke(key: &str) -> Option<Keystroke> {
    keystroke_for(key, cfg!(target_os = "macos"))
}

/// [`keystroke`] on a Mac (`mac`) or elsewhere.
fn keystroke_for(key: &str, mac: bool) -> Option<Keystroke> {
    // A take's redo (Ctrl+Y) is ⇧⌘Z on a Mac: live's ⌘Y redoes only in a drawing, its ⌃Y only outside one
    // (live keys-macos, shortcuts-1123 drw).
    if mac && key == "mod+y" {
        return keystroke_for("mod+shift+z", mac);
    }
    // "+" itself, alone or after modifiers ("mod++"), isn't a separator (vs-value-chip typed "-" for it).
    let parts: Vec<&str> = match key.strip_suffix("++") {
        Some(mods) => mods.split('+').chain(["+"]).collect(),
        None if key == "+" => vec!["+"],
        None => key.split('+').collect(),
    };
    let (last, mods) = parts.split_last()?;
    let mut spec: Vec<String> = mods
        .iter()
        .map(|m| match m.to_lowercase().as_str() {
            "mod" if mac => "cmd".to_string(),
            "mod" | "control" => "ctrl".to_string(),
            "meta" => "cmd".to_string(),
            other => other.to_string(),
        })
        .collect();
    let name = match *last {
        "Enter" => "enter",
        "Escape" => "escape",
        "Tab" => "tab",
        "Backspace" => "backspace",
        "Delete" => "delete",
        "ArrowUp" => "up",
        "ArrowDown" => "down",
        "ArrowLeft" => "left",
        "ArrowRight" => "right",
        "Space" => "space",
        "Home" => "home",
        "End" => "end",
        "PageUp" => "pageup",
        "PageDown" => "pagedown",
        k if k.len() > 1 && k.starts_with('F') => return Keystroke::parse(&[spec.join("-"), k.to_lowercase()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("-")).ok(),
        k => k,
    };
    // Shift with a symbol key, as live's runner (Playwright) presses it: Shift held, the key's own text ("shift+/"
    // types "/", live fs-shortcuts-sheet).
    let ch = (name.chars().count() == 1).then(|| name.to_string());
    let upper = ch.as_ref().is_some_and(|c| c.chars().all(char::is_uppercase));
    if upper {
        spec.push("shift".into());
    }
    spec.push(if upper { name.to_lowercase() } else { name.to_string() });
    let mut ks = Keystroke::parse(&spec.join("-")).ok()?;
    let plain = !ks.modifiers.control && !ks.modifiers.platform && !ks.modifiers.alt;
    ks.key_char = match name {
        "space" if plain => Some(" ".into()),
        _ if plain => ch,
        _ => None,
    };
    Some(ks)
}

/// A step as ours runs it: its `ours_on` / `ours_from` / `ours_to` targets in place of `on` / `from` / `to` (a live
/// take that aims at a screen point, `px`, where ours has the control by name or the spot as a model point:
/// tests/ui-parity/README.md); a whole `ours` step in place of one live's runner did by script (a `js` box drag).
fn ours_step(mut step: Value) -> Value {
    if let Some(ours) = step.get("ours").filter(|o| o.is_object()) {
        return ours.clone();
    }
    for (ours, key) in [("ours_on", "on"), ("ours_from", "from"), ("ours_to", "to")] {
        if let Some(t) = step.get(ours).cloned() {
            step[key] = t;
        }
    }
    step
}

fn modifiers(step: &Value) -> Modifiers {
    let mut m = Modifiers::default();
    for k in step["mods"].as_str().unwrap_or("").split('+').filter(|k| !k.is_empty()) {
        match k {
            "shift" => m.shift = true,
            "alt" => m.alt = true,
            "mod" if cfg!(target_os = "macos") => m.platform = true,
            "mod" | "ctrl" => m.control = true,
            _ => {}
        }
    }
    m
}

/// Whether the checkbox labelled `label` in a step's state is ticked.
fn checkbox_checked(state: &Value, label: &str) -> Option<bool> {
    match state {
        Value::Object(o) if o.get("label").and_then(Value::as_str) == Some(label) && o.get("checked").is_some_and(Value::is_boolean) => o["checked"].as_bool(),
        Value::Object(o) => o.values().find_map(|v| checkbox_checked(v, label)),
        Value::Array(a) => a.iter().find_map(|v| checkbox_checked(v, label)),
        _ => None,
    }
}

/// The name a control target is recorded under (`ui_script::mark`), if it is one.
fn control_name(t: &Value) -> Option<String> {
    // A chip's × (`"index"`: which chip, the first by default; a panel's `"chip"`), a row's eye; a panel's button
    // (`"panel"`: `{"button": "close", "panel": "measure"}`); other buttons go by their tooltip.
    match t.get("button").and_then(Value::as_str) {
        Some("x") => {
            let k = t.get("index").or_else(|| t.get("chip")).and_then(Value::as_u64).unwrap_or(0);
            return t.get("field").or_else(|| t.get("panel")).and_then(Value::as_str).map(|f| format!("button:x:{f}:{k}"));
        }
        Some("eye") => {
            return t.get("feature").and_then(Value::as_str).map(|f| format!("button:eye:{f}")).or_else(|| t.get("part").and_then(Value::as_str).map(|p| format!("button:eye-part:{p}")));
        }
        Some(b) => return Some(t.get("panel").and_then(Value::as_str).map_or_else(|| format!("button:{b}"), |p| format!("button:{b}:{p}"))),
        None => {}
    }
    // A configuration table's cell "<row>:<column>", in the table of `input` if given (README config_cell).
    if let Some(c) = t.get("config_cell").and_then(Value::as_str) {
        return Some(match t.get("input").and_then(Value::as_str) {
            Some(i) => format!("config_cell:{i}|{c}"),
            None => format!("config_cell:{c}"),
        });
    }
    // One of a dialog's unlabelled fields by its order (`"index"`, from 0: a mate's X / Y / Z offset boxes, live
    // asm-fastened-offset).
    if let (Some(f), Some(i), None) = (t.get("field").and_then(Value::as_str), t.get("index").and_then(Value::as_u64), t.get("chip")) {
        // (A labelled field's first is its plain name: a dialog suffixes the later ones that share its label.)
        return Some(if i == 0 && !f.is_empty() { format!("field:{f}") } else { format!("field:{f}#{i}") });
    }
    // A pick's chip in a selection field (`"chip"`: its row, from 0).
    if let (Some(row), Some(field)) = (t.get("chip").and_then(Value::as_u64), t.get("field").and_then(Value::as_str)) {
        return Some(format!("chip:{field}:{row}"));
    }
    if t.get("rollback_bar").is_some() {
        return Some("button:Rollback bar".into());
    }
    // A tool in a toolbar dropdown: its caret first (the step then picks the entry).
    if let (Some(tool), Some(_)) = (t.get("tool").and_then(Value::as_str), t.get("menu")) {
        return Some(format!("caret:{tool}"));
    }
    // A Select other row: the `index`th (from 1, as live's runner) with that text.
    if let Some(text) = t.get("select_other_row").and_then(Value::as_str) {
        return Some(format!("select_other_row:{text}#{}", t.get("index").and_then(Value::as_u64).unwrap_or(1).saturating_sub(1)));
    }
    // The n-th of a panel's same-named checkboxes (`"index"` from 0; the first goes by its label alone): Mass
    // properties' three Overrides (live mp413-override-com).
    if let (Some(c), Some(i)) = (t.get("checkbox").and_then(Value::as_str), t.get("index").and_then(Value::as_u64)) {
        return Some(if i == 0 { format!("checkbox:{c}") } else { format!("checkbox:{c}#{i}") });
    }
    // The n-th of the Sheets panel's rows that read the same (`"nth"` from 0, live hm1228-drw-cfgasm5).
    if let (Some((k, name)), Some(i @ 1..)) = (["sheet_ref", "sheet_view"].iter().find_map(|k| Some((k, t.get(*k)?.as_str()?))), t.get("nth").and_then(Value::as_u64)) {
        return Some(format!("{k}:{name}#{i}"));
    }
    // Live2's recorder from 12-10 names Mass properties' three Overrides by their group (massprops-boxes-measure-fields).
    if let Some(c) = t.get("checkbox").and_then(Value::as_str) {
        match c {
            "Mass" => return Some("checkbox:Override".into()),
            "Center of mass" => return Some("checkbox:Override#1".into()),
            c if c.starts_with("Mass moments of inertia") => return Some("checkbox:Override#2".into()),
            // Text's style toggles, ours' buttons (live2's 12-12 Text setups: tx466-font-width).
            "Bold" | "Italic" => return Some(format!("button:{c}")),
            _ => {}
        }
    }
    // Live's REST-built starts name a change "Add feature" where ours (built in the UI) reads "Insert feature", as run.py
    // compares them (live ver381-entry-open s5).
    if let Some(r) = t.get("history_row").and_then(Value::as_str) {
        return Some(format!("history_row:{}", r.replace(" :: Add feature : ", " :: Insert feature : ")));
    }
    // A face / edge / vertex point with an `instance` is geometry (in that part's coordinates), not the list row.
    let geometry = ["face", "edge", "vertex"].iter().any(|k| t.get(*k).is_some_and(Value::is_array));
    ["tool", "field", "feature", "part", "menu", "tab", "checkbox", "group", "list_row", "dropdown", "instance", "mate", "doc_tab", "config_more", "config_row", "config_param", "sheet_tab", "sheet_ref", "sheet_view", "sheet_table", "panel_row", "panel_more", "caret", "context_more", "navbar", "nav", "doc_row", "history_row", "var_cell", "var_header", "table_title", "table_header", "crumb", "col_header", "col_grip", "row_icon", "recent_card", "editor", "cp_header", "notice", "profile_badge", "table_cell", "measure_value", "toggle", "expander", "array_item"]
        .iter()
        .filter(|k| !(geometry && **k == "instance"))
        .find_map(|k| t.get(*k).and_then(Value::as_str).map(|v| if *k == "doc_tab" { format!("{k}:{}", start_tab(v)) } else { format!("{k}:{v}") }))
}

type Studio = Option<Entity<PartStudioView>>;

/// Where target `t` shows now, in window coordinates.
/// Whether the menu row `row` is the one a script names `name` (both lowercase): whole words of its text ("Fix" is not
/// "Unfix"), but never the start of a longer row ("Open" is not "Open in new browser tab": qa session-studio-1119 opened
/// a second window that way, the merge dialog then hidden in the first); a row's shortcut after it is still that row
/// ("Coincident (i)"), as is a quoted name after it ("Switch to" for Switch to "Large", as live's runner: qa
/// UIS-CONFIG-ROW-MENU).
fn menu_row_matches(name: &str, row: &str) -> bool {
    if row.strip_prefix(&format!("{name} ")).is_some_and(|rest| !rest.starts_with(['(', '"'])) {
        return false;
    }
    row.match_indices(name).any(|(at, _)| !row[..at].ends_with(char::is_alphanumeric))
}

/// Where target `t` shows now, `"dpx": [dx, dy]` pixels off it as live's runner takes it (live2
/// ev1214-session-flange-edit-history s106: Fillet 1 dropped 6 px above Circular pattern 1's row middle).
fn locate(t: &Value, studio: &Studio, assembly: &Option<Entity<crate::assembly_view::AssemblyView>>, drawing: &Option<Entity<crate::drawing_view::DrawingEditor>>, cx: &App) -> Result<Point<Pixels>, String> {
    locate_target(t, studio, assembly, drawing, cx).map(|p| p + dpx(t))
}

fn dpx(t: &Value) -> Point<Pixels> {
    let d = t.get("dpx").and_then(Value::as_array).map_or([0.; 2], |a| [0, 1].map(|k| a.get(k).and_then(Value::as_f64).unwrap_or(0.) as f32));
    point(px(d[0]), px(d[1]))
}

fn locate_target(t: &Value, studio: &Studio, assembly: &Option<Entity<crate::assembly_view::AssemblyView>>, drawing: &Option<Entity<crate::drawing_view::DrawingEditor>>, cx: &App) -> Result<Point<Pixels>, String> {
    // Live's older runner clicked a default plane in the graphics only under a feature dialog, otherwise its row in the
    // list (live mi54-preselect s3: Shift on Right's row selects from the list's top); where live's click lies in the
    // graphics, there (live2's re-takes: plane-menu-new-sketch-top's right-click, section-view-front's pick).
    let live_in_graphics = |s: &Entity<PartStudioView>| {
        let vp = s.read(cx).viewport.read(cx);
        let (o, size) = (vp.origin(), vp.size());
        live_at().is_some_and(|at| at.x >= o.x && at.y >= o.y && f64::from(f32::from(at.x - o.x)) < size.x && f64::from(f32::from(at.y - o.y)) < size.y)
    };
    if let (Some(p), Some(s)) = (t.get("plane").and_then(Value::as_str), studio)
        && !s.read(cx).dialog_open()
        && !live_in_graphics(s)
        && let Some(b) = noshape_app_core::ui_script::bounds_of(&format!("feature:{p}"))
    {
        return Ok(visible_center(b, noshape_app_core::ui_script::clip_of(&format!("feature:{p}"))));
    }
    // In the graphics, live's own click spot when it picks that plane there too: where the pointer then rests decides
    // what follows (live ev1212-sketch-copy-paste-new-sketch s21-23: Ctrl+V pastes at that spot).
    if let (Some(p), Some(s), Some(at)) = (t.get("plane").and_then(Value::as_str), studio, live_at())
        && live_in_graphics(s)
        && {
            let o = s.read(cx).viewport.read(cx).origin();
            s.read(cx).plane_alone_at(p, glam::DVec2::new(f64::from(f32::from(at.x - o.x)), f64::from(f32::from(at.y - o.y))), cx)
        }
    {
        return Ok(at);
    }
    // Under a dialog too when live's click lies on the plane's row (live cp465-paste-other-sketch s51: Front's row in a
    // Top view, where Front is edge-on), or in the list's column where ours has the row elsewhere (live2 hm1221-userflow3
    // s330: Plane 3's row, the Split field kept active).
    if let (Some(p), Some(s), Some(at)) = (t.get("plane").and_then(Value::as_str), studio, live_at())
        && let Some(b) = noshape_app_core::ui_script::bounds_of(&format!("feature:{p}"))
    {
        if b.contains(&at) {
            return Ok(at);
        }
        if !live_in_graphics(s) && at.x >= b.left() && at.x < b.right() {
            return Ok(visible_center(b, noshape_app_core::ui_script::clip_of(&format!("feature:{p}"))));
        }
    }
    // A dialog's k-th flip (`"index"`): live's runner takes the k-th visible flip icon (mt64-flip2); without one the
    // first element titled so, the first flip where ours has no such button (mc95-flip s12).
    if t["button"] == "Opposite direction"
        && let Some(k) = t.get("index").and_then(Value::as_u64).or_else(|| noshape_app_core::ui_script::bounds_of("button:Opposite direction").is_none().then_some(0))
    {
        let mut flips = noshape_app_core::ui_script::named("flip-icon:");
        flips.sort_by(|a, b| (a.1.top(), a.1.left()).partial_cmp(&(b.1.top(), b.1.left())).unwrap_or(std::cmp::Ordering::Equal));
        let (name, b) = flips.get(k as usize).ok_or_else(|| format!("no flip #{k} in the dialog"))?;
        return Ok(visible_center(*b, noshape_app_core::ui_script::clip_of(name)));
    }
    // The dialog's unlabelled list (`"dropdown": "*"`): live's runner takes its first visible select (df88 s10: Delete
    // face's Heal / Cap / Leave open, mf89: Move face's type).
    if t["dropdown"] == "*" {
        let dialog = noshape_app_core::ui_script::bounds_of("dialog").ok_or("no dialog for dropdown:*")?;
        let mut lists: Vec<_> = noshape_app_core::ui_script::named("dropdown:").into_iter().filter(|(_, b)| dialog.contains(&b.center())).collect();
        lists.sort_by(|a, b| (a.1.top(), a.1.left()).partial_cmp(&(b.1.top(), b.1.left())).unwrap_or(std::cmp::Ordering::Equal));
        let (name, b) = lists.first().ok_or("dropdown:* is not shown")?;
        return Ok(visible_center(*b, noshape_app_core::ui_script::clip_of(name)));
    }
    if let Some(mut name) = control_name(t) {
        // The shared Undo / Redo buttons are marked as buttons; live names them as the drawing toolbar's tools.
        if noshape_app_core::ui_script::bounds_of(&name).is_none()
            && let Some(rest) = name.strip_prefix("tool:")
            && noshape_app_core::ui_script::bounds_of(&format!("button:{rest}")).is_some()
        {
            name = format!("button:{rest}");
        }
        // Live's runner takes a field by its shown text too: "Distance" is Fillet's Control dropdown showing it
        // (ap467-feature-then-fillet s23).
        if noshape_app_core::ui_script::bounds_of(&name).is_none()
            && let Some(rest) = name.strip_prefix("field:")
            && noshape_app_core::ui_script::bounds_of(&format!("dropdown:{rest}")).is_some()
        {
            name = format!("dropdown:{rest}");
        }
        // And a dropdown by its label: Hole's "Hole type" showing "Drilled" (ev1212-hole-countersink s10).
        if noshape_app_core::ui_script::bounds_of(&name).is_none()
            && let Some(rest) = name.strip_prefix("dropdown:")
            && noshape_app_core::ui_script::bounds_of(&format!("field:{rest}")).is_some()
        {
            name = format!("field:{rest}");
        }
        // A menu row named without its "…" (live2 hm1221-userflow4 s515: "Edit" is "Edit…", not "Edit sketch appearance…").
        if name.starts_with("menu:")
            && noshape_app_core::ui_script::bounds_of(&name).is_none()
            && let Some(row) = ["…", "..."].into_iter().map(|dots| format!("{name}{dots}")).find(|r| noshape_app_core::ui_script::bounds_of(r).is_some())
        {
            name = row;
        }
        // Live's runner finds a menu row by its text's start ("Configure suppression" is the row "Configure suppression
        // with Thick", config-checkbox-suppression): the one row that starts so.
        if name.starts_with("menu:")
            && noshape_app_core::ui_script::bounds_of(&name).is_none()
            && let [(longer, _)] = noshape_app_core::ui_script::named(&format!("{name} ")).as_slice()
        {
            name = longer.clone();
        }
        // Live's runner takes the first list label with the name, the feature list's before the parts list's (live
        // rc56-cp-open-select s17: "Composite part 1" is the feature's row).
        if let Some(rest) = name.strip_prefix("part:")
            && noshape_app_core::ui_script::bounds_of(&format!("feature:{rest}")).is_some()
        {
            name = format!("feature:{rest}");
        }
        // So is a row's eye (live sv382-eye-sketch: "part": "Sketch 1" is the feature row's eye).
        if let Some(rest) = name.strip_prefix("button:eye-part:")
            && noshape_app_core::ui_script::bounds_of(&name).is_none()
            && noshape_app_core::ui_script::bounds_of(&format!("button:eye:{rest}")).is_some()
        {
            name = format!("button:eye:{rest}");
        }
        // An assembly's feature list rows (its patterns, Replicate) are marked as mates (live rp133-ok-empty s8).
        if let Some(rest) = name.strip_prefix("feature:")
            && noshape_app_core::ui_script::bounds_of(&name).is_none()
            && noshape_app_core::ui_script::bounds_of(&format!("mate:{rest}")).is_some()
        {
            name = format!("mate:{rest}");
        }
        if let Some(b) = noshape_app_core::ui_script::bounds_of(&name) {
            // A row's top or bottom edge (where a dragged row drops above or below it).
            return Ok(match t.get("edge").and_then(Value::as_str) {
                Some("top") => point(b.center().x, b.top() + px(3.)),
                Some("bottom") => point(b.center().x, b.bottom() - px(3.)),
                Some("left") => point(b.left() + px(3.), b.center().y),
                Some("right") => point(b.right() - px(3.), b.center().y),
                // The code editor where live's runner clicks Ace's scroller: at most 400 px in and 300 px down.
                _ if name.starts_with("editor:") => point(b.left() + (b.size.width / 2.).min(px(400.)), b.top() + (b.size.height / 2.).min(px(300.))),
                _ => visible_center(b, noshape_app_core::ui_script::clip_of(&name)),
            });
        }
        // A dropdown live's runner names by its tooltip that ours marks as a button (a Note panel's popups: live2
        // drw-note-panel-dropdowns "Line spacing").
        if let Some(b) = name.strip_prefix("dropdown:").and_then(|d| noshape_app_core::ui_script::bounds_of(&format!("button:{d}"))) {
            return Ok(b.center());
        }
        // An assembly pattern live's runner names as a mate (its feature) that ours lists among the instances (qa
        // UIS-MATE-PATTERN-ROW, workflows-1123 04 s13).
        if let Some(row) = name.strip_prefix("mate:").map(|m| format!("instance:{m}"))
            && let Some(b) = noshape_app_core::ui_script::bounds_of(&row)
        {
            return Ok(visible_center(b, noshape_app_core::ui_script::clip_of(&row)));
        }
        // A toolbar button live's runner names as a tool that ours marks as a button (the shared Undo / Redo: live2
        // drw-toolbar-tips-view-showhide).
        if let Some(b) = name.strip_prefix("tool:").and_then(|d| noshape_app_core::ui_script::bounds_of(&format!("button:{d}"))) {
            return Ok(b.center());
        }
        // ... with its key after the name ("Construction (Q)": live2 hm1224-ses-arcprofile s102 hovers it).
        if let Some(d) = name.strip_prefix("tool:")
            && let [(_, b)] = noshape_app_core::ui_script::named(&format!("button:{d} (")).as_slice()
        {
            return Ok(b.center());
        }
        // ... or by the words of its tooltip, when only one has them all (live ev1214-session-mass-properties-tool: "Mass
        // properties" is the corner's "Display mass and section properties", not a tool search).
        // (Names of two words or more: a dropdown's one-word tool stays a search.)
        if let Some(f) = name.strip_prefix("tool:").map(str::to_lowercase).filter(|f| f.split_whitespace().count() >= 2) {
            let near: Vec<_> = noshape_app_core::ui_script::named("button:")
                .into_iter()
                .filter(|(k, _)| {
                    let k = k["button:".len()..].to_lowercase();
                    f.split_whitespace().all(|w| k.split_whitespace().any(|x| x == w))
                })
                .collect();
            if let [(_, b)] = near.as_slice() {
                return Ok(b.center());
            }
        }
        // An assembly list row live's runner names as a feature (asm26-hinge-limits-edit s34 "Revolute 1", asm26-group-row-menu
        // "Group 1"): ours names its mates, groups and patterns as mates, the rest as instances; a Parts list row
        // (qa mmq-07 s5: "Part 1").
        if let Some((row, b)) = name.strip_prefix("feature:").and_then(|f| ["mate:", "instance:", "part:"].into_iter().map(|k| format!("{k}{f}")).find_map(|r| noshape_app_core::ui_script::bounds_of(&r).map(|b| (r, b)))) {
            return Ok(visible_center(b, noshape_app_core::ui_script::clip_of(&row)));
        }
        // A list popup's row live's runner names as a list row that ours marks as a menu row (qa UIS-LIST-ROW-MENU-ROWS,
        // workflows-1123 03 s24 "Butt joint - Direction 1", 06 s24 "Large").
        if let Some(row) = name.strip_prefix("list_row:").map(|r| format!("menu:{r}"))
            && let Some(b) = noshape_app_core::ui_script::bounds_of(&row)
        {
            return Ok(visible_center(b, noshape_app_core::ui_script::clip_of(&row)));
        }
        // A list row by the start of its text, as live's runner falls back to ("Assembly" for "Assembly 2 <1>"), when only
        // one row starts with it and a space.
        for kind in ["instance:", "feature:"] {
            if let Some(rest) = name.strip_prefix(kind) {
                let prefix = format!("{kind}{rest} ");
                let near: Vec<_> = noshape_app_core::ui_script::named(kind).into_iter().filter(|(k, _)| k.starts_with(&prefix)).collect();
                if let [(_, b)] = near.as_slice() {
                    return Ok(b.center());
                }
            }
        }
        // A checkbox live's runner names as a field (mf132-up-to-face-offset s17: Move face's Offset distance, first in its
        // row with the distance it shows), or a toggle button (the sketch Text dialog's Bold: live2
        // sketch-text-bold-italic-flip-menu s18).
        if let Some(b) = name.strip_prefix("field:").and_then(|f| ["checkbox:", "button:"].into_iter().find_map(|k| noshape_app_core::ui_script::bounds_of(&format!("{k}{f}")))) {
            return Ok(b.center());
        }
        // A field named by part of its label ("Distance" for "Offset distance"), a notice by part of its message, a
        // menu row by part of its text ("Company settings" for "Loopelf company settings"), a button by the words of
        // its tooltip ("Mass properties" for "Display mass and section properties", as live's runner), when only one
        // matches.
        for kind in ["field:", "button:", "notice:", "menu:"] {
            if let Some(f) = name.strip_prefix(kind).map(str::to_lowercase) {
                let has = |k: &str| {
                    let k = k[kind.len()..].to_lowercase();
                    match kind {
                        "menu:" => menu_row_matches(&f, &k),
                        "button:" => f.split_whitespace().all(|w| k.split_whitespace().any(|x| x == w)),
                        _ => k.contains(&f),
                    }
                };
                let near: Vec<_> = noshape_app_core::ui_script::named(kind).into_iter().filter(|(k, _)| has(k)).collect();
                if let [(_, b)] = near.as_slice() {
                    return Ok(b.center());
                }
            }
        }
        // A toolbar group live's session showed under another of its tools (ev1215-probe-offset-click-space-c: the
        // Offset group shows the last used Slot).
        if let Some(b) = name.strip_prefix("caret:").and(t.get("menu")).and_then(Value::as_str).and_then(|m| noshape_app_core::ui_script::bounds_of(&format!("caret:{m}"))) {
            return Ok(b.center());
        }
        return Err(format!("{name} is not shown"));
    }
    // A sketch constraint's glyph by its icon ("horizontal"), wherever ours draws it: live's runner clicked its pixel
    // (skdim18-delete-horizontal-glyph), our view frames the sketch elsewhere.
    if let Some(icon) = t.get("constraint_glyph").and_then(Value::as_str) {
        let shown = noshape_app_core::ui_script::named(&format!("glyph:{icon}:"));
        let [(_, b)] = shown.as_slice() else { return Err(format!("{} {icon} glyphs shown", shown.len())) };
        return Ok(b.center());
    }
    // A pixel of the page, where live2's runner clicks a drawing panel's list (drw-weld-panel-lists).
    if let Some(p) = t.get("px") {
        let (Some(x), Some(y)) = (p.get(0).and_then(Value::as_f64), p.get(1).and_then(Value::as_f64)) else { return Err("px: [x, y] window pixels".into()) };
        return Ok(point(px(x as f32), px(y as f32)));
    }
    // The rollback bar dropped just below a row.
    if let Some(f) = t.get("rollback_to").and_then(Value::as_str) {
        let b = noshape_app_core::ui_script::bounds_of(&format!("feature:{f}")).ok_or_else(|| format!("feature:{f} is not shown"))?;
        return Ok(point(b.center().x, b.bottom() + px(3.)));
    }
    // A pointer is at whole pixels: the one live's recorder clicked. It gives Chrome the fractional pixel (the take's
    // `atExact` when it has one; its `at` is only Math.round of it), which Chrome truncates for the click (floor) but
    // hit-tests rows at exactly (`pointer_between_pixels`); a sketch point from 11-26 14:05 at round(px), the take's
    // `at` (recorder 11-26.1). That exact target is noted: a point on the model at its projection; the triad, drawn
    // where the last face pick landed, at that pick's exact point (live2's runner: the triad at the pick's world
    // point); an empty spot at a whole pixel ([1560, 960]).
    // Live's `at` already holds the step's `dpx`, which [`locate`] adds after: matched with it on, and taken off again
    // (hm1218-snapprio k4 s647: a 1 px offset taken twice put the pointer past the model corner live picked).
    let floor = |p: Point<Pixels>| point(px(f32::from(p.x).floor()), px(f32::from(p.y).floor()));
    let empty = t.get("empty").is_some();
    let rounded = t.get("sketch_point").is_some() && sketch_points_round();
    let d = dpx(t);
    let whole = |p: Point<Pixels>| {
        let p = p + d;
        // (A sketch point with a fractional `dpx`: the recorder adds it to the point's rounded pixel and Chrome truncates
        // that, live2 hm1220-zreach-fit-wake-50: `atExact` (1101.15, 482.7), line 1's end 37.5 px up, not `at`'s 36.5.)
        let fractional = |e: &Point<Pixels>| f32::from(e.x).fract() != 0. || f32::from(e.y).fract() != 0.;
        if let Some(e) = live_exact(p).filter(|e| rounded && fractional(e)) {
            noshape_app_core::ui_script::set_exact_pointer(Some(e));
            return floor(e) - d;
        }
        if rounded {
            let at = live_click(p).unwrap_or_else(|| point(px(f32::from(p.x).round()), px(f32::from(p.y).round())));
            noshape_app_core::ui_script::set_exact_pointer(Some(at));
            return at - d;
        }
        let p = live_exact(p).unwrap_or(p);
        let at = floor(p);
        let same_pick = noshape_app_core::ui_script::exact_pointer().filter(|e| floor(*e) == at && p == at);
        noshape_app_core::ui_script::set_exact_pointer(if empty { None } else { same_pick.or(Some(p)) });
        at - d
    };
    // Live's recorder clicking "empty" at its fixed pixel in the graphics too: there, where a readout over it keeps
    // the selection (mea44-faces-edges s43: the two-pick readout reaches x 1560).
    if empty && live_at() == Some(point(px(1560.), px(960.))) {
        return Ok(whole(noshape_app_core::ui_script::fixed_empty()));
    }
    if let Some(ps) = studio.as_ref() {
        return ps.read(cx).ui_target_point(t, cx).map(whole);
    }
    // Elsewhere than a Part Studio's or an Assembly's graphics (a drawing, a Variable or Feature Studio), live's recorder
    // takes "empty" as window pixel (1560, 960) (live-pw uip/run.mjs; qa UIS-EMPTY-NON-PS).
    if empty && (drawing.is_some() || assembly.is_none()) {
        return Ok(whole(noshape_app_core::ui_script::fixed_empty()));
    }
    if let Some(d) = drawing.as_ref() {
        return d.read(cx).ui_target_point(t, cx).map(whole);
    }
    let asm = assembly.as_ref().ok_or("not in a Part Studio, an Assembly or a Drawing")?;
    asm.read(cx).ui_target_point(t, cx).map(whole)
}

/// `NOSHAPE_UI_SHOTS=<dir>`: the screen after each step as `<dir>/<step>.png` (ImageMagick's `import` on X11), for
/// side-by-side looks against live's takes. A runner aid: nothing when unset or without `import`.
fn screenshot(step: usize, cx: &mut AsyncApp) {
    let Some(dir) = std::env::var_os("NOSHAPE_UI_SHOTS").map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(debug_assertions)]
    let _ = std::fs::write(dir.join(format!("{step:02}.shapes")), cx.update(shapes));
    #[cfg(not(debug_assertions))]
    let _ = cx;
    let out = dir.join(format!("{step:02}.png"));
    if let Err(e) = std::process::Command::new("import").args(["-window", "root"]).arg(&out).status() {
        eprintln!("UI-SCRIPT screenshot {}: {e}", out.display());
    }
}

/// What every window shows, a line each in points: `q` a box (place, corners, outline, fill's opacity), `s` a shadow
/// (place, blur, the area it is cut to), `i` an item to click (place, the area it is cut to, whole clicks or only the
/// press, how far inside its fill is drawn, where the code makes it, its id). tools/ui-parity/shapes.py finds corners off the scale and cut shadows in
/// them, heights.py items that aren't one of the five heights.
#[cfg(debug_assertions)]
fn shapes(cx: &mut App) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for w in cx.windows() {
        let _ = w.update(cx, |_, window, _| {
            let scale = window.scale_factor();
            let place = |b: &Bounds<ScaledPixels>| format!("{} {} {} {}", b.origin.x.0 / scale, b.origin.y.0 / scale, b.size.width.0 / scale, b.size.height.0 / scale);
            let size = window.viewport_size();
            let _ = writeln!(out, "w {} {}", f32::from(size.width), f32::from(size.height));
            for q in window.painted_quads() {
                let (c, line) = (&q.corner_radii, &q.border_widths);
                let corners = [c.top_left, c.top_right, c.bottom_right, c.bottom_left].map(|c| (c.0 / scale).to_string()).join(" ");
                let fill = q.background.as_solid().map_or(1., |fill| fill.a);
                let _ = writeln!(out, "q {} {corners} {} {} {fill} {} {} {} {}", place(&q.bounds), line.top.0 / scale, q.border_color.a, place(&q.content_mask.bounds), line.right.0 / scale, line.bottom.0 / scale, line.left.0 / scale);
            }
            for s in window.painted_shadows() {
                let _ = writeln!(out, "s {} {} {} {} {}", place(&s.bounds), s.blur_radius.0 / scale, s.color.a, s.inset, place(&s.content_mask.bounds));
            }
            for (item, clip) in window.pressed_items() {
                let place = |b: &Bounds<Pixels>| format!("{} {} {} {}", f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
                let made = item.made.map_or(String::new(), |m| format!("{}:{}", m.file(), m.line()));
                let id = item.id.map_or(String::new(), |id| id.to_string().replace(char::is_whitespace, "_"));
                let _ = writeln!(out, "i {} {} {} {} {} {made} {id}", place(&item.drawn), place(&clip), u8::from(item.clicks), f32::from(item.inset.x), f32::from(item.inset.y));
            }
        });
    }
    out
}

/// A `pick_files` step's files, in tests/ui-parity/files/ beside the scenarios.
fn picked_files(step: &Value) -> Vec<PathBuf> {
    let dir = scenario_path().with_file_name("files");
    step["files"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|f| dir.join(f)).collect()
}

/// Where to press a control: its centre, or the middle of its visible part across when its centre is outside the clip
/// of its scrolling containers (a documents row wider than the list in a narrow window: the Windows runner's 1028 px,
/// whose rows' centres lay under the Details panel, UIS-RCLICK-WINDOWS).
/// How often a step wheels its control into view. Not for a hover on a menu row: live's runner moves to the row
/// where it is, under the list's fold too, and nothing lights (live drw-note-insert-property s7, "Total sheets").
fn wheel_tries(what: &str, target: &Value) -> usize {
    if what == "hover" && target.get("menu").is_some() { 0 } else { 16 }
}

fn visible_center(b: Bounds<Pixels>, clip: Option<Bounds<Pixels>>) -> Point<Pixels> {
    let c = b.center();
    let Some(clip) = clip else { return c };
    let (left, right) = (b.left().max(clip.left()), b.right().min(clip.right()));
    if (clip.left()..clip.right()).contains(&c.x) || left >= right {
        return c;
    }
    point((left + right) / 2., c.y)
}

/// Presses at `at`, where the pointer already is (a pointer that doesn't move sends no second move: a repeated
/// one would snap an edge's midpoint).
fn mouse(window: &mut Window, cx: &mut App, at: Point<Pixels>, button: MouseButton, modifiers: Modifiers, clicks: usize) {
    for n in 1..=clicks {
        press(window, cx, at, button, modifiers, n);
    }
}

/// The `n`th press and release of a click (`click_count` n). A double click's presses go in an update each, as the OS
/// delivers them: the first's deferred work runs before the second (sf468-fillet-status s42: a constraint glyph's
/// press taken by the first click left the second to the point under it).
fn press(window: &mut Window, cx: &mut App, at: Point<Pixels>, button: MouseButton, modifiers: Modifiers, n: usize) {
    timed(window, cx, |window, cx| {
        window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position: at, modifiers, click_count: n, first_mouse: false }), cx);
        window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: at, modifiers, click_count: n }), cx);
    });
}

/// `NOSHAPE_UI_TIMING=1`: each step's recording gets `timing`, in ms from its action (a click or a key): `dispatch`
/// (the action's handlers), `frame` (the end of the first frame drawn after it; its draw time needs `NOSHAPE_PERF=1`),
/// `cpu` (the UI thread's CPU till then) and `idle` (the window's work done: a regeneration, a background load; in a
/// document window only). A hover is timed from its last move, a drag from its release.
fn timing_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NOSHAPE_UI_TIMING").is_ok_and(|v| v == "1"))
}

/// The timed step's action: when it was dispatched, how long its handlers took, its first frame's end.
struct StepClock {
    t0: Instant,
    dispatch: f32,
    frame: FrameTimes,
}

/// A timed action's first frame: its end (ms from the action), its layout, prepaint and paint (ms), and the UI thread's
/// CPU till then (ms).
type FrameTimes = std::sync::Arc<std::sync::Mutex<Option<(f32, [f32; 3], f32)>>>;

thread_local! {
    static CLOCK: std::cell::RefCell<Option<StepClock>> = const { std::cell::RefCell::new(None) };
}

/// The frame stages GPUI times (`noshape_render::perf`).
const FRAME_STAGES: [&str; 3] = ["gpui.request_layout", "gpui.prepaint", "gpui.paint"];

/// Runs the action `f`, timed when `NOSHAPE_UI_TIMING` is on.
fn timed(window: &mut Window, cx: &mut App, f: impl FnOnce(&mut Window, &mut App)) {
    if !timing_on() {
        f(window, cx);
        return;
    }
    let ms = |t: Instant| t.elapsed().as_secs_f32() * 1e3;
    for st in FRAME_STAGES {
        noshape_render::perf::series_start(st);
    }
    let (t0, cpu0) = (Instant::now(), noshape_render::perf::thread_cpu_ms());
    f(window, cx);
    let dispatch = ms(t0);
    let frame = std::sync::Arc::new(std::sync::Mutex::new(None));
    let tx = frame.clone();
    // The next frame draws the action: its start, then its layout, prepaint and paint; and the UI thread's own CPU
    // from the action to that frame's end (its blocking work, where wall time also waits for a core or the screen).
    window.on_next_frame(move |w, _| {
        let start = ms(t0);
        w.on_next_frame(move |_, _| {
            let stages = FRAME_STAGES.map(|st| noshape_render::perf::series_take(st).first().copied().unwrap_or(0.0));
            let cpu = (noshape_render::perf::thread_cpu_ms() - cpu0) as f32;
            *tx.lock().unwrap_or_else(|e| e.into_inner()) = Some((start + stages.iter().sum::<f32>(), stages, cpu));
        });
    });
    CLOCK.with(|c| *c.borrow_mut() = Some(StepClock { t0, dispatch, frame }));
}

/// A document window not in `before`, once its active tab is built and drawn (at most 30 s): when (None: none opened).
async fn document_opened(before: &[AnyWindowHandle], cx: &mut AsyncApp) -> Option<Instant> {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(30) {
        let docs: Vec<Entity<Workspace>> = cx.update(|cx| cx.windows().into_iter().filter(|w| !before.contains(w)).filter_map(|w| w.update(cx, |_, window, cx| crate::os_menu::content_view(window, cx).and_then(|v| v.downcast::<Workspace>().ok())).ok().flatten()).collect());
        let Some(ws) = docs.first() else {
            if t.elapsed() > Duration::from_secs(3) {
                return None;
            }
            cx.background_executor().timer(Duration::from_millis(10)).await;
            continue;
        };
        let busy = cx.update(|cx| ws.read(cx).ui_busy(cx));
        if !busy {
            return Some(Instant::now());
        }
        cx.background_executor().timer(Duration::from_millis(10)).await;
    }
    None
}

/// The last timed action's `timing` (`idle`: when the window's work was done).
fn take_timing(idle: Option<Instant>) -> Option<Value> {
    let c = CLOCK.with(|c| c.borrow_mut().take())?;
    let frame = *c.frame.lock().unwrap_or_else(|e| e.into_inner());
    let idle = idle.map(|i| i.saturating_duration_since(c.t0).as_secs_f32() * 1e3);
    // `drawn`: when the graphics showed a new hover highlight or a click's result (null: none since the action).
    let drawn = [noshape_render::perf::HOVER_DRAWN, noshape_render::perf::CLICK_DRAWN]
        .iter()
        .filter_map(|m| noshape_render::perf::last_shown(m).filter(|t| *t >= c.t0))
        .min()
        .map(|t| (t - c.t0).as_secs_f32() * 1e3);
    // (`stages`: the frame's layout, prepaint and paint.)
    Some(json!({ "dispatch": c.dispatch, "frame": frame.map(|f| f.0), "stages": frame.map(|f| f.1), "cpu": frame.map(|f| f.2), "idle": idle, "drawn": drawn }))
}

/// Run the scenario in `window` (the document window of `ws`).
pub fn start(window: &mut Window, cx: &mut Context<Workspace>) {
    // Once, in the scenario's own window: a document another opens (Edit in context on a linked part) gets no second
    // runner replaying the steps there.
    static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let scenario = read_json(&scenario_path()).unwrap_or_else(|e| fail(&e));
    let watchdog = watchdog(&scenario);
    std::thread::spawn(move || {
        std::thread::sleep(watchdog);
        eprintln!("UI-SCRIPT FAIL: not done after {}s", watchdog.as_secs());
        noshape_kernel::exit_now(3);
    });
    // Live's page (Chrome's viewport on its runner): the same toolbar groups and dialog places; a scenario's own width
    // and theme as live's runner sets them (live 2466).
    apply_view(&scenario, cx);
    window.resize(size(px(view_width(&scenario)), px(view_height(&scenario))));
    window.activate_window();
    cx.activate(true);
    cx.spawn_in(window, async move |_, cx| {
        // The window's workspace now: Edit in context on another document's part puts that document's in this
        // window, as live's tab navigates.
        let ws = CurrentWorkspace;
        let sleep = async |cx: &mut AsyncWindowContext, ms: u64| {
            noshape_scene::sketch_mode::advance_replay_clock(ms);
            cx.background_executor().timer(Duration::from_millis(ms)).await
        };
        let studio = |cx: &mut AsyncWindowContext| -> Studio { ws.update(cx, |w, _| w.active_part_studio()).ok().flatten() };
        // The Part Studio's frame of its current scene on screen (at most 5 s): on a loaded host a pick's preview frame
        // came back after the shot (qa 04-shell step 2, 11-24: the frame 60 ms after it).
        let frame_shown = async |cx: &mut AsyncWindowContext| {
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(5) {
                if !ws.update(cx, |w, cx| w.ui_frame_pending(cx)).unwrap_or(false) {
                    return;
                }
                sleep(cx, 10).await;
            }
        };
        // Settled: the regeneration done, its frame shown, and a few frames for picks and menus.
        let settle = async |cx: &mut AsyncWindowContext| -> Instant {
            let t = Instant::now();
            let idle;
            loop {
                sleep(cx, if timing_on() { 10 } else { 120 }).await;
                let busy = ws.update(cx, |w, cx| w.ui_busy(cx)).unwrap_or(false);
                if !busy || t.elapsed() > Duration::from_secs(30) {
                    idle = Instant::now();
                    break;
                }
            }
            frame_shown(cx).await;
            sleep(cx, 400).await;
            idle
        };
        // (An assembly tab's state when no Part Studio is shown: skasm's
        // assembly scenarios.)
        let state = |cx: &mut AsyncWindowContext| -> Value { ws.update_in(cx, window_state).unwrap_or(Value::Null) };
        // The state with the tooltip drawn now (a redraw notes it).
        let read = async |cx: &mut AsyncWindowContext| -> Value {
            noshape_app_core::gpu::frame_log("driver");
            noshape_app_core::ui_script::clear_tooltip();
            noshape_app_core::ui_script::clear_dialog();
            let _ = cx.update(|window, _| window.refresh());
            sleep(cx, 150).await;
            let mut s = state(cx);
            // ☰ › Close document closed this window for the documents page, which live's runner goes on reading.
            if s.is_null() && cx.update(|_, _| ()).is_err() {
                return newest_page_state(cx).await;
            }
            if s.is_object() {
                s["tooltip"] = json!(noshape_app_core::ui_script::shown_tooltip());
                // A modal of the window's (Create Drawing, Export Drawing) holds the focus (live 2063: "other").
                let modal = s["dialog"]["kind"] == "modal";
                let released = noshape_app_core::ui_script::page_focus(modal);
                if modal && s["focus"]["kind"] == "none" && !released {
                    s["focus"] = json!({ "kind": "other" });
                }
                with_input_focus(&mut s, cx);
            }
            s
        };
        // Every named control painted where it is now.
        let redraw = async |cx: &mut AsyncWindowContext| {
            noshape_app_core::gpu::frame_log("driver");
            noshape_app_core::ui_script::clear();
            // The chrome (tab bar, navbar, left panels) is cached: repainted too.
            let _ = ws.update(cx, |w, cx| w.ui_redraw(cx));
            if let Some(ps) = studio(cx) {
                let _ = cx.update(|window, cx| {
                    ps.update(cx, |p, cx| p.ui_redraw(cx));
                    window.refresh();
                });
            } else if let Some(a) = ws.update(cx, |w, _| w.active_assembly()).ok().flatten() {
                let _ = cx.update(|window, cx| {
                    a.update(cx, |a, cx| a.ui_redraw(cx));
                    window.refresh();
                });
            } else if let Some(d) = ws.update(cx, |w, _| w.active_drawing()).ok().flatten() {
                let _ = cx.update(|window, cx| {
                    d.update(cx, |d, cx| d.ui_redraw(cx));
                    window.refresh();
                });
            } else {
                let _ = cx.update(|window, _| window.refresh());
            }
            sleep(cx, 150).await;
        };
        // Focus events need an active window (X11 without a window manager:
        // the runner activates it with xdotool).
        let mut active = false;
        for _ in 0..50 {
            active = cx.update(|window, _| window.is_window_active()).unwrap_or(false);
            if active {
                break;
            }
            sleep(cx, 100).await;
        }
        if !active {
            eprintln!("UI-SCRIPT warning: the window is not active, fields get no focus events");
        }
        // A start with an assembly opens on it (README "start").
        if let Some(tab) = opens_on_tab() {
            let _ = ws.update_in(cx, |w, window, cx| w.activate_named(&tab, window, cx));
        }
        settle(cx).await;
        let start = read(cx).await;
        let mut steps = Vec::new();
        // Where the pointer is: a click's pointer comes from there in three
        // moves, as live's runner moves it (what it passes over can wake a
        // sketch inference).
        let mut pointer: Option<Point<Pixels>> = None;
        // A button a "hold" drag left down, where, and its keys (the "release" step lets it go, then the keys).
        let mut held: Option<(MouseButton, Point<Pixels>, Point<Pixels>, Modifiers)> = None;
        for (i, step) in scenario["steps"].as_array().cloned().unwrap_or_default().into_iter().enumerate() {
            STEP.store(i, std::sync::atomic::Ordering::Relaxed);
            let step = ours_step(step);
            let what = step["do"].as_str().unwrap_or("");
            let mods = modifiers(&step);
            let target = step.get("on").or_else(|| step.get("from")).cloned().unwrap_or(Value::Null);
            redraw(cx).await;
            let ps = studio(cx);
            let asm = ws.update(cx, |w, _| w.active_assembly()).ok().flatten();
            let drw = ws.update(cx, |w, _| w.active_drawing()).ok().flatten();
            let fsv = ws.update(cx, |w, _| w.active_feature_studio()).ok().flatten();
            // A checkbox step's `set` already shown: live's runner leaves it unclicked and makes no mouse call, the
            // pointer staying where it was (mt102-edge s7: Merge off; live2 NO-CLICK-POINTER, bo128-cross-sub s55).
            let set = target.get("checkbox").and_then(Value::as_str).zip(target.get("set").and_then(Value::as_bool));
            let already = match set {
                Some((label, on)) if what == "click" => checkbox_checked(&read(cx).await, label) == Some(on),
                _ => false,
            };
            // A `move` by `"rel_px": [dx, dy]` goes that far from where the pointer is, a held drag's button still down
            // (live2 ev1214-session-extrude-manipulators s14: the Depth arrow walked in steps while held), or from where
            // the held drag started when live's pointer went there ([`rel_target`]).
            let rel_move = if what == "move" { rel_px(&step) } else { None };
            // Live's `move` is a timed pointer move: a hover here (hs442-dim-tool-glyph s51).
            let what = if what == "move" { "hover" } else { what };
            // The pointer's target, before the match (a click, double click, right click or hover).
            let found = if !already && rel_move.is_none() && matches!(what, "click" | "dblclick" | "rclick" | "hover") {
                let mut found = cx.update(|_, cx| fsv.as_ref().and_then(|v| v.read(cx).ui_target_point(&target, cx)).unwrap_or_else(|| locate(&target, &ps, &asm, &drw, cx))).unwrap_or_else(|e| Err(e.to_string()));
                // A row out of its list's drawn rows is wheeled into view, down then up, as live's runner scrolls to
                // it (qa RUNNER-ROW-SCROLL-INTO-VIEW: the 27-row measure-matrix start); the feature list, then the Parts
                // list (qa mmq-07: "Part 1" below 30 feature rows).
                if target.get("feature").is_some() {
                    for (list, down) in ["feature:", "part:"].into_iter().flat_map(|l| [(l, true), (l, false)]) {
                        for _ in 0..12 {
                            if found.is_ok() {
                                break;
                            }
                            let Some(c) = noshape_app_core::ui_script::named(list).into_iter().find_map(|(k, _)| noshape_app_core::ui_script::clip_of(&k)) else { break };
                            let dy = c.size.height * if down { -0.8 } else { 0.8 };
                            let wheel = ScrollWheelEvent { position: c.center(), delta: ScrollDelta::Pixels(point(px(0.), dy)), ..Default::default() };
                            let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx));
                            sleep(cx, 120).await;
                            redraw(cx).await;
                            found = cx.update(|_, cx| locate(&target, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string()));
                        }
                    }
                    // A hover on a row goes where live's rested when that is on our row: the way there crosses the
                    // graphics as live's did (cp465-paste-constraints s59: its last move over them places the paste).
                    if what == "hover"
                        && let (Ok(at), Some(l)) = (found.as_mut(), live_at())
                        && target["feature"].as_str().and_then(|f| noshape_app_core::ui_script::bounds_of(&format!("feature:{f}"))).is_some_and(|b| b.contains(&l))
                    {
                        *at = l;
                    }
                }
                found
            } else {
                Err(String::new())
            };
            let result: Result<(), String> = match what {
                _ if already => Ok(()),
                _ if rel_move.is_some() => match (pointer, rel_move) {
                    (Some(from), Some(d)) => {
                        let to = rel_target(from, held.as_ref().map(|h| h.2), d, live_at());
                        let pressed_button = held.as_ref().map(|h| h.0);
                        let position = if ps.is_some() { chrome_px(to) } else { to };
                        let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button, modifiers: mods }), cx));
                        pointer = Some(to);
                        if let Some(h) = held.as_mut() {
                            h.1 = to;
                        }
                        Ok(())
                    }
                    _ => Err("no pointer to move from".to_string()),
                },
                "click" | "dblclick" | "rclick" | "hover" => match found {
                    Ok(mut at) => {
                        // A control below its list's fold is wheeled into view first, as a browser's click scrolls to
                        // it (ver-show-more-changes: Show more changes… under the history's fold).
                        let name = control_name(&target).unwrap_or_default();
                        for _ in 0..wheel_tries(what, &target) {
                            let Some(c) = noshape_app_core::ui_script::clip_of(&name).filter(|c| c.size.height > px(30.)) else { break };
                            if c.top() + px(10.) < at.y && at.y < c.bottom() - px(10.) {
                                break;
                            }
                            let wheel = ScrollWheelEvent { position: point(c.right() - px(40.), c.center().y), delta: ScrollDelta::Pixels(point(px(0.), (c.center().y - at.y).clamp(px(-600.), px(600.)))), ..Default::default() };
                            let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx));
                            sleep(cx, 120).await;
                            redraw(cx).await;
                            match cx.update(|_, cx| locate(&target, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string())) {
                                Ok(p) => at = p,
                                Err(_) => break,
                            }
                        }
                        eprintln!("UI-SCRIPT step {} {what} at ({:.0}, {:.0})", i + 1, f32::from(at.x), f32::from(at.y));
                        // The approach starts where live's pointer rested (a parked pointer jumps there first) and
                        // takes live's 3 moves (run.mjs; its 8 more to a sketch point stay on the point; lead 11-26: the
                        // moves on the way acquire inferences, mistake-sketch-drag-fixed-line s4). A menu row is reached from our own pointer:
                        // our rows sit elsewhere than live's, and the jump would cross other rows and swap the open submenu
                        // (folder-menu-collapse-then-expand-all s10).
                        // Where live's pointer rests on ours (the last click, our pixel a little off live's), the moves
                        // start from ours: from live's pixel the first lands a pixel nearer the point just clicked, inside
                        // its snap square, and wakes it for the restarted tool (sketch-parallel s9).
                        let near = |s: Point<Pixels>, d: f32| pointer.is_some_and(|p| (f32::from(p.x) - f32::from(s.x)).abs() <= d && (f32::from(p.y) - f32::from(s.y)).abs() <= d);
                        // (Live's exact pixel under a pixel from ours is the same rest: the moves count from it, as the
                        // recorder's do, live2 hm1220-zreach-fit-wake-62, without a move there first.)
                        let exact = live_from().filter(|s| target.get("menu").is_none() && near(*s, 0.999));
                        let start = live_from().filter(|s| target.get("menu").is_none() && !near(*s, 3.));
                        // A "hold" drag's button stays down through the moves, as live's runner's (hms1215-line-g: the
                        // pressed Line goes on over the targets to where it is let go).
                        let pressed_button = held.as_ref().map(|h| h.0);
                        if let Some(s) = start.filter(|s| *s != at) {
                            let mv = PlatformInput::MouseMove(MouseMoveEvent { position: s, pressed_button, modifiers: Modifiers::default() });
                            let _ = cx.update(|window, cx| window.dispatch_event(mv, cx));
                            sleep(cx, 20).await;
                        }
                        let from = start.or(pointer).unwrap_or(at);
                        // A hover where the pointer already rests (an earlier click there, which hid its tooltip)
                        // comes from just outside, so the target sees the pointer arrive (vs-value-decimals); a sketch
                        // point stays put, as live's one move there (ta466-line-dragback s17: the Line chain's end not left),
                        // and so does a toolbar's tool, whose tooltip waits for the pointer to leave it (hm1225-corner-cha s184).
                        // A step marked `jump` (live2 runner 12-16.1, DECISIONS 12-16: a jump, then a 0 px repeat) is one move straight there,
                        // the repeat too.
                        let jumps = step.get("jump").and_then(Value::as_bool).unwrap_or(false);
                        let from = if what == "hover" && from == at && !jumps && target.get("sketch_point").or(target.get("tool")).is_none() { at - point(px(0.), px(40.)) } else { exact.unwrap_or(from) };
                        // A menu row live's recorder jumped to (a timed step) is reached in one move: the moves on the
                        // way would cross the main menu's rows and close the submenu (sel27-select-menu-face-chain s5).
                        // Takes from recorder 12-08.10 walk it in <= 10 px steps: what the walk passes wakes midpoints
                        // (sk28-trim-drag-through-undo s23).
                        // (Toward a sketch point's exact pixel, as the recorder walks atExact to atExact and Chrome truncates
                        // each move, live2 hm1220-zreach-fit-wake-50: 50.002 px, 6 moves, the first 7 px under line 1's end.)
                        let to = noshape_app_core::ui_script::exact_pointer()
                            .filter(|e| target.get("sketch_point").is_some() && (f32::from(e.x).floor() - f32::from(at.x)).abs() < 0.01 && (f32::from(e.y).floor() - f32::from(at.y)).abs() < 0.01)
                            .unwrap_or(at);
                        let walk = |step: f32| (f32::from(to.x) - f32::from(from.x)).hypot(f32::from(to.y) - f32::from(from.y)) / step;
                        // A hover live moved to once is one move too (live2 hm1219-p26far-d30h s22: a 34 px jump; walked, its
                        // first 10 px step headed 21 deg off the line left, not live's 26).
                        let once = what == "hover" && live_move_times().len() == 1;
                        let moves = if jumps || once || (target.get("menu").is_some() && live_jump()) { 1 } else { path_step_px().map_or(3, |s| (walk(s).ceil() as usize).max(3)) };
                        let gaps = live_move_gaps();
                        for k in 1..=moves {
                            // The moves on the way at whole pixels, as Chrome truncates the runner's fractional ones (as
                            // `drag_move`): ev1213-sketch-hover-first-line-start-then-end-above-it s24 passes line 2's
                            // middle 7.25 px off at the fraction, 7.5 at the pixel, and live doesn't wake it.
                            let p = if k < moves { drag_move(from, to, k, moves) } else { at };
                            let mv = PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button, modifiers: Modifiers::default() });
                            let _ = cx.update(|window, cx| {
                                if k == moves && what == "hover" {
                                    timed(window, cx, |window, cx| {
                                        let _ = window.dispatch_event(mv, cx);
                                    });
                                } else {
                                    let _ = window.dispatch_event(mv, cx);
                                }
                            });
                            if k < moves {
                                sleep(cx, gaps.get(k - 1).copied().unwrap_or(LIVE_MOVE_MS)).await;
                            }
                        }
                        pointer = Some(at);
                        if let Some(h) = held.as_mut() {
                            h.1 = at;
                        }
                        // The graphics area picks what is under the pointer before the press.
                        // A click's `rest_ms` (live2 runner 12-21, hm1221-skfillet-boxclick: pressed 0-350 ms after a jump) is the
                        // press that long after the last move, nothing waited for.
                        let rest = step.get("rest_ms").and_then(Value::as_u64).filter(|_| what != "hover");
                        sleep(cx, if what == "hover" { step["ms"].as_u64().unwrap_or(1500) } else { rest.unwrap_or(500) }).await;
                        // Then until the hover under the resting pointer has settled (a loaded machine answers the
                        // hover query late; an edge's midpoint snaps after its dwell).
                        for _ in 0..if rest.is_some() { 0 } else { 40 } {
                            let settling = cx.update(|_, cx| ps.as_ref().is_some_and(|ps| ps.read(cx).ui_hover_settling(cx))).unwrap_or(false);
                            if !settling {
                                break;
                            }
                            sleep(cx, 50).await;
                        }
                        // Live's runner clicks with a move of its own to where the pointer rests: a mate connector on a round
                        // face goes from its axis's middle to the nearest end by it (asm-revolute-flip-offset-ok s3).
                        if what != "hover" && rest.is_none() && asm.is_some() && target.get("face").is_some() {
                            let mv = MouseMoveEvent { position: at + point(Pixels::from(0.05), px(0.)), pressed_button, modifiers: Modifiers::default() };
                            let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(mv), cx));
                            sleep(cx, 100).await;
                        }
                        // NOSHAPE_UIP_DUMP=1: what the graphics would pick under the resting pointer, before the press.
                        if std::env::var_os("NOSHAPE_UIP_DUMP").is_some()
                            && let Some(ps) = &ps
                            && let Ok(d) = cx.update(|_, cx| ps.read(cx).ui_pick_dump(at, cx))
                        {
                            eprintln!("UI-DUMP step {} {what} {d}", i + 1);
                        }
                        let (button, clicks) = match what {
                            "rclick" => (MouseButton::Right, 1),
                            "dblclick" => (MouseButton::Left, 2),
                            "hover" => (MouseButton::Left, 0),
                            _ => (MouseButton::Left, 1),
                        };
                        // The step's keys go down once the pointer rests and up after the click, as live's runner
                        // (mate-connector-shift-lock-inference: Shift locks what the pointer came to, not its way there).
                        let held_keys = |m: Modifiers| PlatformInput::ModifiersChanged(ModifiersChangedEvent { modifiers: m, capslock: Default::default() });
                        if mods != Modifiers::default() {
                            let _ = cx.update(|window, cx| window.dispatch_event(held_keys(mods), cx));
                            sleep(cx, 150).await;
                        }
                        // (A hover's time is its last move's: no press.)
                        for n in 1..=clicks {
                            let _ = cx.update(|window, cx| press(window, cx, at, button, mods, n));
                        }
                        if mods != Modifiers::default() {
                            let _ = cx.update(|window, cx| window.dispatch_event(held_keys(Modifiers::default()), cx));
                        }
                        // A dropdown step picks its entry from the list it opened (a toolbar dropdown: its tool).
                        let pick = step["on"].get("pick").or_else(|| step["on"].get("tool").and(step["on"].get("menu"))).and_then(Value::as_str);
                        let row_key = if step["on"].get("pick").is_some() { "list_row" } else { "menu" };
                        match pick {
                            Some(pick) => {
                                sleep(cx, 300).await;
                                redraw(cx).await;
                                let row = json!({ row_key: pick });
                                // (A native-style select's list: its rows are a menu's.)
                                let look = |cx: &mut AsyncWindowContext| cx.update(|_, cx| locate(&row, &ps, &asm, &drw, cx).or_else(|e| if row_key == "list_row" { locate(&json!({ "menu": pick }), &ps, &asm, &drw, cx) } else { Err(e) })).unwrap_or_else(|e| Err(e.to_string()));
                                let mut found = look(cx);
                                // Another list was open and took the click to close: live's runner picks a native select's
                                // option whatever is open (drw-export-formats s8).
                                if found.is_err() && row_key == "list_row" {
                                    let _ = cx.update(|window, cx| press(window, cx, at, button, mods, 1));
                                    sleep(cx, 300).await;
                                    redraw(cx).await;
                                    found = look(cx);
                                }
                                match found {
                                    Ok(mut at) => {
                                        // A row below the list's fold (a select shows 7½ rows) is wheeled into view first, as
                                        // a browser's click scrolls to it (asm-mate-switch-fastened-chain: Parallel, the 8th).
                                        let name = format!("{row_key}:{pick}");
                                        for _ in 0..8 {
                                            let Some(c) = noshape_app_core::ui_script::clip_of(&name).filter(|c| c.size.height > px(10.)) else { break };
                                            if c.top() + px(4.) < at.y && at.y < c.bottom() - px(4.) {
                                                break;
                                            }
                                            let wheel = ScrollWheelEvent { position: c.center(), delta: ScrollDelta::Pixels(point(px(0.), (c.center().y - at.y).clamp(px(-600.), px(600.)))), ..Default::default() };
                                            let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx));
                                            sleep(cx, 120).await;
                                            redraw(cx).await;
                                            match cx.update(|_, cx| locate(&row, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string())) {
                                                Ok(p) => at = p,
                                                Err(_) => break,
                                            }
                                        }
                                        eprintln!("UI-SCRIPT step {} pick {pick} at ({:.0}, {:.0})", i + 1, f32::from(at.x), f32::from(at.y));
                                        let _ = cx.update(|window, cx| {
                                            window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                                            mouse(window, cx, at, MouseButton::Left, Modifiers::default(), 1)
                                        });
                                        pointer = Some(at);
                                        Ok(())
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            None => Ok(()),
                        }
                    }
                    // A tool not on the toolbar (inside a dropdown): Search
                    // tools, its name and Enter, as live's runner does (a drawing has no tool search).
                    Err(_) if what == "click" && drw.is_none() && target.get("menu").is_none() && target.get("tool").and_then(Value::as_str).is_some() => {
                        let name = target["tool"].as_str().unwrap_or("");
                        for key in std::iter::once("alt+c".to_string()).chain(name.chars().map(|c| if c == ' ' { "Space".into() } else { c.to_string() })).chain(std::iter::once("Enter".to_string())) {
                            if let Some(ks) = keystroke(&key) {
                                let _ = cx.update(|window, cx| window.dispatch_keystroke(ks, cx));
                            }
                            sleep(cx, 60).await;
                        }
                        Ok(())
                    }
                    // A button not on screen: the view cube's Camera and render options menu (live's runner: "Section
                    // view" is its "Section view…").
                    Err(e) if what == "click" && target.get("button").and_then(Value::as_str).is_some() => {
                        let name = target["button"].as_str().unwrap_or("").to_string();
                        match cx.update(|_, cx| locate(&json!({ "button": "Camera and render options" }), &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string())) {
                            Ok(at) => {
                                let _ = cx.update(|window, cx| {
                                    window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                                    mouse(window, cx, at, MouseButton::Left, Modifiers::default(), 1)
                                });
                                sleep(cx, 300).await;
                                redraw(cx).await;
                                let row = cx.update(|_, cx| locate(&json!({ "menu": name }), &ps, &asm, &drw, cx).or_else(|_| locate(&json!({ "menu": format!("{name}…") }), &ps, &asm, &drw, cx))).unwrap_or_else(|e| Err(e.to_string()));
                                match row {
                                    Ok(at) => {
                                        let _ = cx.update(|window, cx| {
                                            window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                                            mouse(window, cx, at, MouseButton::Left, Modifiers::default(), 1)
                                        });
                                        pointer = Some(at);
                                        Ok(())
                                    }
                                    Err(_) => {
                                        // Not there either: close the menu again.
                                        if let Some(ks) = keystroke("Escape") {
                                            let _ = cx.update(|window, cx| window.dispatch_keystroke(ks, cx));
                                        }
                                        Err(e)
                                    }
                                }
                            }
                            Err(_) => Err(e),
                        }
                    }
                    Err(e) => Err(e),
                },
                "drag" => {
                    let to = step.get("to").cloned().unwrap_or(Value::Null);
                    let from = cx.update(|_, cx| locate(&target, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string()));
                    // `{"rel_px": [dx, dy]}`: that many pixels from the start (live section-view-drag-offset).
                    let path = path_moves(&to);
                    let to = match (path.as_ref().and_then(|m| m.last()).map(|m| m.0).or_else(|| rel_px(&to)), &from) {
                        (Some(d), Ok(a)) => Ok(*a + d),
                        _ => cx.update(|_, cx| locate(&to, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string())),
                    };
                    let as_live = asm.is_some() && ["instance", "triad"].iter().any(|k| target.get(k).is_some());
                    let whole = |p: Point<Pixels>| if as_live { live_held_px(p) } else { p };
                    let (from, to) = (from.map(whole), to.map(whole));
                    let then = step["then_click"].get("on").map(|on| cx.update(|_, cx| locate(on, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string()))).transpose();
                    match (from, to, then) {
                        (Ok(a), Ok(b), Ok(c)) if step["burst"].as_bool() == Some(true) => {
                            let start = pointer.unwrap_or(a);
                            for k in 1..=3 {
                                let p = start + (a - start) * (k as f32 / 3.0);
                                let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers: mods }), cx));
                                sleep(cx, 20).await;
                            }
                            sleep(cx, step["pre_ms"].as_u64().unwrap_or(400)).await;
                            pointer = Some(c.unwrap_or(b));
                            let t0 = std::time::Instant::now();
                            for (due, event) in burst(&step, a, b, c, mods) {
                                sleep(cx, due.saturating_sub(t0.elapsed().as_millis() as u64)).await;
                                // (Its time as the OS's: a slow frame before it doesn't make the pointer rest longer.)
                                match &event {
                                    PlatformInput::MouseDown(e) => gpui_kit::note_mouse_button_time(e.button, true, due as u32),
                                    PlatformInput::MouseUp(e) => gpui_kit::note_mouse_button_time(e.button, false, due as u32),
                                    _ => gpui_kit::note_mouse_move_time(due as u32),
                                }
                                let _ = cx.update(|window, cx| window.dispatch_event(event, cx));
                            }
                            Ok(())
                        }
                        (Ok(a), Ok(b), Ok(_)) => {
                            // (As live's runner: three moves to the start, fifteen to the end.)
                            let start = pointer.unwrap_or(a);
                            for k in 1..=3 {
                                let p = start + (a - start) * (k as f32 / 3.0);
                                let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers: mods }), cx));
                                sleep(cx, 20).await;
                            }
                            if asm.is_none()
                                && let Some(ms) = live_press_rest()
                            {
                                sleep(cx, ms.saturating_sub(60)).await;
                            }
                            // An assembly's press waits for the pick under the pointer, the triad's arrow lit (live's runner
                            // pressed ~360 ms after arriving: ex135-rotation s9).
                            if let Some(asm) = &asm {
                                sleep(cx, 300).await;
                                for _ in 0..40 {
                                    if !cx.update(|_, cx| asm.read(cx).ui_hover_settling(cx)).unwrap_or(false) {
                                        break;
                                    }
                                    sleep(cx, 50).await;
                                }
                            }
                            if std::env::var_os("NOSHAPE_UIP_DUMP").is_some()
                                && let Some(ps) = &ps
                                && let Ok(d) = cx.update(|_, cx| ps.read(cx).ui_pick_dump(a, cx))
                            {
                                eprintln!("UI-DUMP step {} drag {d}", i + 1);
                            }
                            let plan = drag_plan(&step);
                            let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: plan.button, position: a, modifiers: mods, click_count: 1, first_mouse: false }), cx));
                            pointer = Some(b);
                            if plan.press_ms > 0 {
                                sleep(cx, plan.press_ms).await;
                            }
                            for &(d, wait) in path.iter().flatten() {
                                let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: a + d, pressed_button: Some(plan.button), modifiers: mods }), cx));
                                sleep(cx, wait).await;
                            }
                            for k in (1..=plan.moves).filter(|_| path.is_none()) {
                                let half = if as_live { live_held_half() } else { Default::default() };
                                let p = drag_move(a - half, b - half, k, plan.moves) + half;
                                let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: Some(plan.button), modifiers: mods }), cx));
                                if k < plan.moves || plan.settle {
                                    sleep(cx, plan.interval_ms).await;
                                }
                            }
                            if plan.end_ms > 0 {
                                sleep(cx, plan.end_ms).await;
                            }
                            if plan.hold {
                                held = Some((plan.button, b, a, mods));
                            } else {
                                // (A drag's time is its release's.)
                                let up = PlatformInput::MouseUp(MouseUpEvent { button: plan.button, position: b, modifiers: mods, click_count: 1 });
                                let _ = cx.update(|window, cx| {
                                    timed(window, cx, |window, cx| {
                                        let _ = window.dispatch_event(up, cx);
                                    })
                                });
                            }
                            Ok(())
                        }
                        (Err(e), ..) | (_, Err(e), _) | (.., Err(e)) => Err(e),
                    }
                }
                // `times` wheel notches over the target: `dy` -120 a notch up (zooms in), 120 down (live batch 13).
                "wheel" => match cx.update(|_, cx| locate(&target, &ps, &asm, &drw, cx)).unwrap_or_else(|e| Err(e.to_string())) {
                    Ok(at) => {
                        let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: mods }), cx));
                        pointer = Some(at);
                        let ticks = -(step["dy"].as_f64().unwrap_or(120.0) / 120.0) as f32;
                        // Timed from the last notch (live batch 30: one notch's first frame, a spin's settle after it); notches
                        // `interval_ms` apart (50; live's spins 16), up to 400 (live2 ev1214-view-wheel-zoom-limits: 200 notches in).
                        let times = step["times"].as_u64().unwrap_or(1).clamp(1, 400);
                        let interval = step["interval_ms"].as_u64().unwrap_or(50);
                        for k in 1..=times {
                            sleep(cx, interval).await;
                            let wheel = ScrollWheelEvent { position: at, delta: ScrollDelta::Lines(point(0., ticks)), modifiers: mods, wheel_ticks: Some(point(0., ticks)), ..Default::default() };
                            let _ = cx.update(|window, cx| {
                                if k < times {
                                    window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx);
                                    return;
                                }
                                timed(window, cx, |window, cx| {
                                    window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx);
                                });
                            });
                        }
                        Ok(())
                    }
                    Err(e) => Err(e),
                },
                "type" => {
                    for ch in step["text"].as_str().unwrap_or("").chars() {
                        let key = if ch == ' ' { "Space".to_string() } else { ch.to_string() };
                        if let Some(ks) = keystroke(&key) {
                            let _ = cx.update(|window, cx| window.dispatch_keystroke(ks, cx));
                        }
                        sleep(cx, 40).await;
                    }
                    Ok(())
                }
                "key" => match keystroke(step["key"].as_str().unwrap_or("")) {
                    Some(ks) => {
                        // Before the script's first pointer step ours rests at the screen's centre, live's where its
                        // recorder parked it (ks374-idle-letters: on the navbar, so S opens no shortcut toolbar).
                        if let Some(at) = live_from().filter(|_| pointer.is_none()) {
                            let mv = PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
                            let _ = cx.update(|window, cx| window.dispatch_event(mv, cx));
                            pointer = Some(at);
                        }
                        let _ = cx.update(|window, cx| timed(window, cx, |window, cx| {
                            window.dispatch_keystroke(ks, cx);
                        }));
                        Ok(())
                    }
                    None => Err(format!("unknown key {}", step["key"])),
                },
                // The modifiers a held "key" step left down (Ctrl+Space's switcher) let go.
                "release" => {
                    if let Some((button, at, _, modifiers)) = held.take() {
                        let at = if ps.is_some() { chrome_px(at) } else { at };
                        let _ = cx.update(|window, cx| window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position: at, modifiers, click_count: 1 }), cx));
                    }
                    let ev = PlatformInput::ModifiersChanged(ModifiersChangedEvent { modifiers: Modifiers::default(), capslock: Default::default() });
                    let _ = cx.update(|window, cx| window.dispatch_event(ev, cx));
                    Ok(())
                }
                // The file dialog the step before opened, answered with tests/ui-parity/files/ (live's runner's).
                "pick_files" => {
                    let paths = picked_files(&step);
                    match cx.update(|_, cx| noshape_app_core::ui_script::answer_pick(paths, cx)) {
                        Ok(true) => Ok(()),
                        _ => Err("no file dialog is open".to_string()),
                    }
                }
                "wait" => {
                    // A wait live's take reloaded the page in (its runner ignores the key).
                    if step["reload"] == true {
                        let _ = ws.update_in(cx, |w, window, cx| w.reload(window, cx));
                    }
                    match step["until"].as_str() {
                        Some("ms") => {
                            sleep(cx, step["ms"].as_u64().unwrap_or(500)).await;
                            Ok(())
                        }
                        Some("dialog") => {
                            for _ in 0..50 {
                                let open = cx.update(|window, cx| studio_has_dialog(&ps, window, cx)).unwrap_or(false);
                                if open {
                                    break;
                                }
                                sleep(cx, 100).await;
                            }
                            Ok(())
                        }
                        // "regenerated" (live's runner: any other wait is quiet for 1.5 s, at most `ms`, 20 s). Ours sees
                        // the work: no regeneration, preview or frame pending for 300 ms.
                        _ => {
                            let t = Instant::now();
                            let limit = Duration::from_millis(step["ms"].as_u64().unwrap_or(20_000));
                            let mut quiet = Instant::now();
                            while t.elapsed() < limit {
                                let busy = ws
                                    .update(cx, |w, cx| match (w.active_part_studio(), w.active_assembly()) {
                                        (Some(ps), _) => ps.read(cx).ui_busy() || ps.read(cx).ui_frame_pending(cx),
                                        (None, Some(a)) => a.read(cx).ui_busy(cx) || a.read(cx).ui_frame_pending(cx),
                                        (None, None) => false,
                                    })
                                    .unwrap_or(false);
                                if busy {
                                    quiet = Instant::now();
                                } else if quiet.elapsed() >= Duration::from_millis(300) {
                                    break;
                                }
                                sleep(cx, 20).await;
                            }
                            Ok(())
                        }
                    }
                }
                // A screenshot of live's runner or a script that only read live's page (`unplayed` let it through): nothing
                // to do here.
                "shot" | "js" => Ok(()),
                other => Err(format!("unknown step {other}")),
            };
            let idle = settle(cx).await;
            // A timed step ("lat", NOSHAPE_FRAME_LOG): its frames end over a second before the driver's own state-read
            // redraw, which timed the driver: qa's tab return "settled" at its read ~0.7 s after the click.
            if step.get("lat").is_some() && noshape_app_core::gpu::frame_log_on() {
                sleep(cx, 1000).await;
            }
            let state_now = read(cx).await;
            screenshot(i + 1, cx);
            let mut rec = json!({ "step": i + 1, "do": step, "ok": result.is_ok(), "state": state_now });
            if let Some(t) = take_timing(Some(idle)) {
                rec["timing"] = t;
            }
            if let Err(e) = result {
                eprintln!("UI-SCRIPT step {}: {e}", i + 1);
                rec["error"] = json!(e);
            }
            steps.push(rec);
        }
        // The drawing's exports after the last step (`"export": ["PDF", "DXF", "DWG"]`), beside the recording as
        // <recording>.<ext>, for tools/drawing-export to compare with live's.
        let mut exported = Vec::new();
        // (An entry is the format's name, or {"format", "version"}: live's dialog shows its account's last version.)
        for entry in scenario["export"].as_array().cloned().unwrap_or_default() {
            let format = entry.as_str().or_else(|| entry["format"].as_str()).unwrap_or("").to_string();
            let version = entry["version"].as_str().map(str::to_string);
            let Some(d) = ws.update(cx, |w, _| w.active_drawing()).ok().flatten() else { break };
            let file = out_path().with_extension(format.to_lowercase());
            match cx.update(|_, cx| d.read(cx).ui_export(&format, version.as_deref(), cx)).map_err(|e| e.to_string()).and_then(|r| r) {
                Ok(bytes) => match std::fs::write(&file, bytes) {
                    Ok(()) => exported.push(json!(file.display().to_string())),
                    Err(e) => eprintln!("UI-SCRIPT export {format}: {e}"),
                },
                Err(e) => eprintln!("UI-SCRIPT export {format}: {e}"),
            }
        }
        let recording = json!({
            "scenario": scenario["name"],
            "exported": exported,
            "recorded": utc_now(),
            "app": { "name": "noshape", "version": noshape_ops::VERSION, "platform": std::env::consts::OS, "active": active },
            "start": start,
            "steps": steps,
        });
        write(&recording);
        eprintln!("UI-SCRIPT done: {}", out_path().display());
        let _ = cx.update(|_, cx| cx.quit());
    })
    .detach();
}

/// The newest window with a page's state (the documents page), drawn with its tooltip, else null.
async fn newest_page_state(cx: &mut AsyncApp) -> Value {
    let windows = cx.update(|cx| cx.windows());
    for w in windows.into_iter().rev() {
        noshape_app_core::ui_script::clear();
        noshape_app_core::gpu::frame_log("driver");
        if w.update(cx, |_, window, _| window.refresh()).is_err() {
            continue;
        }
        cx.background_executor().timer(Duration::from_millis(150)).await;
        if let Ok(Some(mut s)) = w.update(cx, |_, window, cx| noshape_app_core::ui_script::page_state(window, cx)) {
            s["tooltip"] = json!(noshape_app_core::ui_script::shown_tooltip());
            return s;
        }
    }
    Value::Null
}

/// The scenario's window width (`"window": {"width": 1480}`, live 2466), else the take's (NOSHAPE_UI_WINDOW_WIDTH: the
/// runner's 1918 px for a take whose graphics area's width is even), else live's runner's 1919 px.
fn view_width(scenario: &Value) -> f32 {
    let take = std::env::var("NOSHAPE_UI_WINDOW_WIDTH").ok().and_then(|w| w.parse::<f32>().ok());
    scenario["window"]["width"].as_f64().map(|w| w as f32).or(take).unwrap_or(1919.0)
}

/// The window's height: the take's (NOSHAPE_UI_WINDOW_HEIGHT, which the runner reads from the recording: live2's lanes
/// record at 992 or 1079), else the scenario's, else 992.
fn view_height(scenario: &Value) -> f32 {
    let take = std::env::var("NOSHAPE_UI_WINDOW_HEIGHT").ok().and_then(|h| h.parse::<f32>().ok());
    take.or(scenario["window"]["height"].as_f64().map(|h| h as f32)).unwrap_or(992.0)
}

/// Pictures as on a computer with graphics (NOSHAPE_UI_WITH_GRAPHICS=1): without the badge for the software renderer that
/// draws them.
pub fn as_with_graphics() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("NOSHAPE_UI_WITH_GRAPHICS").is_some());
    *ON
}

/// The scenario's theme (`"theme": "dark"`, live 2466: Preferences › dark set for the take); the take's list width
/// (NOSHAPE_UI_LEFT_PANEL_W, the runner's for a take with a wider list: the same graphics area).
fn apply_view(scenario: &Value, cx: &mut App) {
    if scenario["theme"] == "dark" {
        noshape_app_core::theme::set_dark(true);
        crate::apply_kit_theme(cx);
    }
    if let Some(w) = std::env::var("NOSHAPE_UI_LEFT_PANEL_W").ok().and_then(|w| w.parse::<f32>().ok()) {
        noshape_app_core::ui::set_default_left_panel_w(w);
    }
}

/// Runs a page scenario (README "Documents page and Preferences"): the steps go to the window in front (the page it
/// starts on, then any window a step opened: a document, Preferences), whose registered reader gives the state.
pub fn start_page(cx: &mut App) {
    let scenario = read_json(&scenario_path()).unwrap_or_else(|e| fail(&e));
    let watchdog = watchdog(&scenario);
    std::thread::spawn(move || {
        std::thread::sleep(watchdog);
        eprintln!("UI-SCRIPT FAIL: not done after {}s", watchdog.as_secs());
        noshape_kernel::exit_now(3);
    });
    cx.spawn(async move |cx| {
        let sleep = async |cx: &mut AsyncApp, ms: u64| cx.background_executor().timer(Duration::from_millis(ms)).await;
        // The window in front: the newest one a step opened, else the active one.
        let mut known: Vec<AnyWindowHandle> = Vec::new();
        let mut front: Option<AnyWindowHandle> = None;
        // A window "Open in new browser tab" opened isn't followed: live's runner stays on its own tab
        // (docs-doc-menu-open-in-new-browser-tab).
        let stay = std::rc::Rc::new(std::cell::Cell::new(false));
        let stay_seen = stay.clone();
        let mut follow = |cx: &mut AsyncApp| -> Option<AnyWindowHandle> {
            // (Not the user guide's window: live's help opens in a browser tab, its recorder stays on the page.)
            let now: Vec<AnyWindowHandle> = cx.update(|cx| {
                let guide = crate::help_menu::guide_window(cx);
                cx.windows().into_iter().filter(|w| Some(*w) != guide).collect()
            });
            if let Some(new) = now.iter().rev().find(|w| !known.contains(w))
                && !stay_seen.get()
            {
                front = Some(*new);
                // A document a step opened is where the steps go now, in live's tab: its size, and active (focus
                // events and an assembly's frames need an active window).
                if !known.is_empty() && doc_workspace(*new, cx).is_some() {
                    let _ = new.update(cx, |_, window, _| {
                        window.resize(size(px(view_width(&scenario)), px(view_height(&scenario))));
                        window.activate_window();
                    });
                    cx.update(|cx| cx.activate(true));
                }
            }
            if front.is_none_or(|f| !now.contains(&f)) {
                front = cx.update(|cx| cx.active_window()).or_else(|| now.last().copied());
            }
            known = now;
            front
        };
        // The page's window up and drawn.
        let mut win = None;
        for _ in 0..100 {
            win = follow(cx);
            if win.is_some() {
                break;
            }
            sleep(cx, 100).await;
        }
        let Some(first) = win else { fail("no window opened") };
        let _ = first.update(cx, |_, window, _| {
            window.resize(size(px(view_width(&scenario)), px(992.)));
            window.activate_window();
        });
        sleep(cx, 1500).await;
        let redraw = async |w: AnyWindowHandle, cx: &mut AsyncApp| {
            noshape_app_core::gpu::frame_log("driver");
            noshape_app_core::ui_script::clear();
            // A document's cached chrome and its tab's graphics repainted too, as the document runner does.
            if let Some(ws) = doc_workspace(w, cx) {
                let _ = w.update(cx, |_, _, cx| ws.update(cx, |ws, cx| {
                    ws.ui_redraw(cx);
                    if let Some(ps) = ws.active_part_studio() {
                        ps.update(cx, |p, cx| p.ui_redraw(cx));
                    } else if let Some(a) = ws.active_assembly() {
                        a.update(cx, |a, cx| a.ui_redraw(cx));
                    } else if let Some(d) = ws.active_drawing() {
                        d.update(cx, |d, cx| d.ui_redraw(cx));
                    }
                }));
            }
            let _ = w.update(cx, |_, window, _| window.refresh());
            sleep(cx, 150).await;
        };
        let read = async |w: AnyWindowHandle, cx: &mut AsyncApp| -> Value {
            noshape_app_core::ui_script::clear_tooltip();
            noshape_app_core::ui_script::clear_dialog();
            let _ = w.update(cx, |_, window, _| window.refresh());
            sleep(cx, 150).await;
            let mut s = w.update(cx, |_, window, cx| noshape_app_core::ui_script::page_state(window, cx)).ok().flatten().unwrap_or_else(|| json!({ "error": "a window without a ui-parity state" }));
            if s.is_object() {
                s["tooltip"] = json!(noshape_app_core::ui_script::shown_tooltip());
                let modal = s["dialog"]["kind"] == "modal";
                let released = noshape_app_core::ui_script::page_focus(modal);
                if modal && s["focus"]["kind"] == "none" && !released {
                    s["focus"] = json!({ "kind": "other" });
                }
                let _ = w.update(cx, |_, window, cx| with_input_focus_in(&mut s, window, cx));
            }
            s
        };
        let start = read(first, cx).await;
        let mut steps = Vec::new();
        let mut pointer: Option<Point<Pixels>> = None;
        for (i, step) in scenario["steps"].as_array().cloned().unwrap_or_default().into_iter().enumerate() {
            STEP.store(i, std::sync::atomic::Ordering::Relaxed);
            let step = ours_step(step);
            let Some(w) = follow(cx) else { break };
            // (Also a help link: live's opens a browser tab, docs-advanced-search-help.)
            let help = step["on"]["button"].as_str().is_some_and(|b| b.to_lowercase().contains("help") || b.starts_with("Learn more"));
            stay.set(matches!(step["on"]["menu"].as_str(), Some("Open in new browser tab" | "System check")) || help);
            let what = step["do"].as_str().unwrap_or("");
            let mods = modifiers(&step);
            let target = step.get("on").or_else(|| step.get("from")).cloned().unwrap_or(Value::Null);
            redraw(w, cx).await;
            let before: Vec<AnyWindowHandle> = cx.update(|cx| cx.windows());
            let find = |t: &Value, cx: &mut AsyncApp| page_locate(t, w, cx);
            // A control scrolled out of view is wheeled into it first, as a browser's click scrolls to it.
            let mut found = Err(String::new());
            if matches!(what, "click" | "dblclick" | "rclick" | "hover") {
                found = find(&target, cx);
                let (vw, vh) = w.update(cx, |_, window, _| (f32::from(window.viewport_size().width), f32::from(window.viewport_size().height))).unwrap_or((1919., 992.));
                let name = control_name(&target).unwrap_or_default();
                for _ in 0..wheel_tries(what, &target) {
                    let Ok(at) = found else { break };
                    let y = f32::from(at.y);
                    let clip = noshape_app_core::ui_script::clip_of(&name).filter(|c| c.size.height > px(30.));
                    let inside = clip.is_none_or(|c| c.top() + px(10.) < at.y && at.y < c.bottom() - px(10.));
                    if inside && (60.0..vh - 20.0).contains(&y) {
                        break;
                    }
                    // At the clip's right edge: the page's clip wheels the page, an inner list's that list.
                    let (wheel_at, mid) = match clip {
                        Some(c) if !inside => (point(c.right() - px(40.), c.center().y), f32::from(c.center().y)),
                        _ => (point(px(vw - 40.), px(vh / 2.)), vh / 2.),
                    };
                    let wheel = ScrollWheelEvent { position: wheel_at, delta: ScrollDelta::Pixels(point(px(0.), px((mid - y).clamp(-600., 600.)))), ..Default::default() };
                    let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx));
                    sleep(cx, 120).await;
                    redraw(w, cx).await;
                    found = find(&target, cx);
                }
                if let Ok(at) = found
                    && !(0.0..vh).contains(&f32::from(at.y))
                {
                    found = Err(format!("{} is out of view", control_name(&target).unwrap_or_default()));
                }
            }
            let result: Result<(), String> = match what {
                "click" | "dblclick" | "rclick" | "hover" => match found {
                    Ok(at) => {
                        let from = pointer.unwrap_or(at);
                        // A hover where the pointer already rests (an earlier click there, which hid its tooltip)
                        // comes from just outside, so the target sees the pointer arrive (vs-value-decimals); a sketch
                        // point stays put, as live's one move there (ta466-line-dragback s17: the Line chain's end not left).
                        let from = if what == "hover" && from == at && target.get("sketch_point").or(target.get("tool")).is_none() { at - point(px(0.), px(40.)) } else { from };
                        for k in 1..=3 {
                            let p = from + (at - from) * (k as f32 / 3.0);
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers: Modifiers::default() }), cx));
                            sleep(cx, 20).await;
                        }
                        pointer = Some(at);
                        sleep(cx, if what == "hover" { step["ms"].as_u64().unwrap_or(1500) } else { 300 }).await;
                        let (button, clicks) = match what {
                            "rclick" => (MouseButton::Right, 1),
                            "dblclick" => (MouseButton::Left, 2),
                            "hover" => (MouseButton::Left, 0),
                            _ => (MouseButton::Left, 1),
                        };
                        let held_keys = |m: Modifiers| PlatformInput::ModifiersChanged(ModifiersChangedEvent { modifiers: m, capslock: Default::default() });
                        if mods != Modifiers::default() {
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(held_keys(mods), cx));
                            sleep(cx, 150).await;
                        }
                        for n in 1..=clicks {
                            let _ = w.update(cx, |_, window, cx| press(window, cx, at, button, mods, n));
                        }
                        if mods != Modifiers::default() {
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(held_keys(Modifiers::default()), cx));
                        }
                        // A select's pick: its entry from the list it opened.
                        match step["on"].get("pick").and_then(Value::as_str) {
                            Some(pick) => {
                                sleep(cx, 300).await;
                                redraw(w, cx).await;
                                match find(&json!({ "list_row": pick }), cx).or_else(|_| find(&json!({ "menu": pick }), cx)) {
                                    Ok(mut at) => {
                                        // A row below the list's fold (a select shows 7½ rows) is wheeled into view first,
                                        // as a browser's click scrolls to it (asm-mate-switch-fastened-chain: Parallel, the 8th).
                                        let name = format!("list_row:{pick}");
                                        for _ in 0..8 {
                                            let Some(c) = noshape_app_core::ui_script::clip_of(&name).filter(|c| c.size.height > px(10.)) else { break };
                                            if c.top() + px(4.) < at.y && at.y < c.bottom() - px(4.) {
                                                break;
                                            }
                                            let wheel = ScrollWheelEvent { position: point(c.center().x, c.center().y), delta: ScrollDelta::Pixels(point(px(0.), (c.center().y - at.y).clamp(px(-600.), px(600.)))), ..Default::default() };
                                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::ScrollWheel(wheel), cx));
                                            sleep(cx, 120).await;
                                            redraw(w, cx).await;
                                            match find(&json!({ "list_row": pick }), cx) {
                                                Ok(p) => at = p,
                                                Err(_) => break,
                                            }
                                        }
                                        let _ = w.update(cx, |_, window, cx| {
                                            window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                                            mouse(window, cx, at, MouseButton::Left, Modifiers::default(), 1)
                                        });
                                        pointer = Some(at);
                                        Ok(())
                                    }
                                    Err(e) => Err(e),
                                }
                            }
                            None => Ok(()),
                        }
                    }
                    Err(e) => Err(e),
                },
                "type" => {
                    for ch in step["text"].as_str().unwrap_or("").chars() {
                        let key = if ch == ' ' { "Space".to_string() } else { ch.to_string() };
                        if let Some(ks) = keystroke(&key) {
                            let _ = w.update(cx, |_, window, cx| window.dispatch_keystroke(ks, cx));
                        }
                        sleep(cx, 40).await;
                    }
                    Ok(())
                }
                "key" => match keystroke(step["key"].as_str().unwrap_or("")) {
                    Some(ks) => {
                        let _ = w.update(cx, |_, window, cx| timed(window, cx, |window, cx| {
                            window.dispatch_keystroke(ks, cx);
                        }));
                        Ok(())
                    }
                    None => Err(format!("unknown key {}", step["key"])),
                },
                "pick_files" => {
                    let paths = picked_files(&step);
                    match cx.update(|cx| noshape_app_core::ui_script::answer_pick(paths, cx)) {
                        true => Ok(()),
                        false => Err("no file dialog is open".to_string()),
                    }
                }
                "wait" => {
                    sleep(cx, step["ms"].as_u64().unwrap_or(500)).await;
                    Ok(())
                }
                // A drag on a page (the column chooser's grips), as in a document.
                "drag" => match (find(&target, cx), find(&step.get("to").cloned().unwrap_or(Value::Null), cx)) {
                    (Ok(a), Ok(b)) => {
                        let start = pointer.unwrap_or(a);
                        for k in 1..=3 {
                            let p = start + (a - start) * (k as f32 / 3.0);
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: None, modifiers: mods }), cx));
                            sleep(cx, 20).await;
                        }
                        let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: a, modifiers: mods, click_count: 1, first_mouse: false }), cx));
                        pointer = Some(b);
                        for k in 1..=15 {
                            let p = a + (b - a) * (k as f32 / 15.0);
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: mods }), cx));
                            sleep(cx, 30).await;
                        }
                        // (A "hold" keeps the button down for the shot, as on a document.)
                        if step["hold"] != true {
                            let _ = w.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: b, modifiers: mods, click_count: 1 }), cx));
                        }
                        Ok(())
                    }
                    (Err(e), _) | (_, Err(e)) => Err(e),
                },
                other => Err(format!("unknown step {other} on a page")),
            };
            // Timed: a document the step opened, until its active tab is built and drawn (its `idle`).
            let opened = if timing_on() { document_opened(&before, cx).await } else { None };
            // A document a step opened is built and drawn before its state is read.
            sleep(cx, 900).await;
            let Some(w) = follow(cx) else { break };
            if let Some(ws) = doc_workspace(w, cx) {
                settle_doc(&ws, cx).await;
            }
            let state_now = read(w, cx).await;
            screenshot(i + 1, cx);
            let mut rec = json!({ "step": i + 1, "do": step, "ok": result.is_ok(), "state": state_now });
            if let Some(t) = take_timing(opened) {
                rec["timing"] = t;
            }
            if let Err(e) = result {
                eprintln!("UI-SCRIPT step {}: {e}", i + 1);
                rec["error"] = json!(e);
            }
            steps.push(rec);
        }
        let recording = json!({
            "scenario": scenario["name"],
            "recorded": utc_now(),
            "app": { "name": "noshape", "version": noshape_ops::VERSION, "platform": std::env::consts::OS, "active": true },
            "start": start,
            "steps": steps,
        });
        write(&recording);
        eprintln!("UI-SCRIPT done: {}", out_path().display());
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// The document a window shows (a page scenario's step opened it), if it shows one.
pub(crate) fn doc_workspace(w: AnyWindowHandle, cx: &mut AsyncApp) -> Option<Entity<Workspace>> {
    w.update(cx, |_, window, cx| crate::os_menu::content_view(window, cx).and_then(|v| v.downcast::<Workspace>().ok())).ok().flatten()
}

/// A page step's target in window `w`; in a document a step opened, its tab's graphics too (a Part Studio's, an
/// Assembly's or a Drawing's), as the document runner finds them.
pub(crate) fn page_locate(t: &Value, w: AnyWindowHandle, cx: &mut AsyncApp) -> Result<Point<Pixels>, String> {
    let ws = doc_workspace(w, cx);
    cx.update(|cx| {
        let (ps, asm, drw) = ws
            .map(|ws| {
                let ws = ws.read(cx);
                (ws.active_part_studio(), ws.active_assembly(), ws.active_drawing())
            })
            .unwrap_or_default();
        locate(t, &ps, &asm, &drw, cx)
    })
}

/// A document's work after a page step settled as the document runner's `settle`: its tab's regeneration or evaluation
/// done (at most 30 s), then a Part Studio's frame of it on screen (at most 5 s).
async fn settle_doc(ws: &Entity<Workspace>, cx: &mut AsyncApp) {
    let t = Instant::now();
    loop {
        cx.background_executor().timer(Duration::from_millis(120)).await;
        let busy = cx.update(|cx| ws.read(cx).ui_busy(cx));
        if !busy || t.elapsed() > Duration::from_secs(30) {
            break;
        }
    }
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(5) && cx.update(|cx| ws.read(cx).ui_frame_pending(cx)) {
        cx.background_executor().timer(Duration::from_millis(10)).await;
    }
}

/// A document window's state after a step (README "state"): its active tab's, with the document's tab bar.
pub(crate) fn window_state(w: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) -> Value {
    let mut s = if let Some(ps) = w.active_part_studio() {
        // A menu takes our keyboard but not a browser's: read the state with the focus the menu returns to.
        let ret = noshape_app_core::os_menu::open_return_focus(cx)
            .or_else(|| ps.read(cx).context_menu_return_focus(cx))
            .or_else(|| gpui_kit::component::native_menu::NativeMenu::open_fallback_context(window, cx));
        let mut s = match ret {
            None => ps.read(cx).ui_state(window, cx),
            Some(ret) => {
                let menu = window.focused(cx);
                window.focus(&ret, cx);
                let s = ps.read(cx).ui_state(window, cx);
                if let Some(m) = menu {
                    window.focus(&m, cx);
                }
                s
            }
        };
        // Edit in context: the assembly's instances as live reads them (asm-menu-edit-in-context).
        if s.is_object()
            && let Some(a) = w.any_assembly()
        {
            s["assembly"] = a.read(cx).ui_state(cx)["assembly"].clone();
        }
        s
    } else if let Some(d) = w.active_drawing() {
        let mut s = d.read(cx).ui_state(cx);
        // The Insert image / DXF picker's search box (live: a field).
        if noshape_app_core::file_tab_view::picker_search_focused(window, cx) {
            s["focus"] = serde_json::json!({ "kind": "field", "label": null });
        }
        if let Some(f) = d.read(cx).note_color_focus(window, cx) {
            s["focus"] = f;
        }
        s
    } else if let Some(a) = w.active_assembly() {
        let mut s = a.read(cx).ui_state(cx);
        if let Some(f) = a.read(cx).config_list_focus(window) {
            s["focus"] = f;
        }
        s
    } else {
        other_tab_state(w, window, cx)
    };
    // Every state also has the document's tab bar (README "Documents, tabs and preferences").
    if s.is_object() {
        s["document"] = w.ui_document_state(cx);
        if let Some(f) = w.ui_rename_focus(window, cx) {
            s["focus"] = f;
        }
        comparing_state(&mut s);
        // The window's alerts and toasts when the studio has no message of its own (live reads every alert).
        if s["message"].is_null() {
            s["message"] = json!(noshape_app_core::ui_script::window_message(window.window_handle().window_id()));
        }
    }
    s
}

/// Comparing: the compare panel stands in for the feature list, and no part is listed (live ver-compare-*). The feature
/// picked in the compare panel is the selection, as live's; a face clicked in the graphics (which picks its feature's row
/// too) stays the selection (live ver-compare-hover-part s5: FACE of Part 2).
fn comparing_state(s: &mut Value) {
    if s["document"]["compare"].is_null() || !s["features"].is_object() {
        return;
    }
    s["features"] = json!({ "rows": [], "rollbackAfter": null });
    s["parts"] = json!([]);
    let picked = s["document"]["compare"]["selected"].take();
    let graphics = s["selection"]["count"].as_u64().is_some_and(|n| n > 0);
    if let Some(name) = picked.as_str().filter(|_| !graphics) {
        s["selection"] = json!({ "count": 1, "items": [{ "kind": "FEATURE", "owner": name }] });
    }
}

/// [`with_input_focus_in`] in the window the driver runs in.
fn with_input_focus(s: &mut Value, cx: &mut AsyncWindowContext) {
    let _ = cx.update(|window, cx| with_input_focus_in(s, window, cx));
}

/// A text field holding the keyboard that the state didn't name (a modal's name field, Document details' textarea):
/// live reads it as `{"kind": "other", "text", "selection", "all"}` (its tag aside).
fn with_input_focus_in(s: &mut Value, window: &mut Window, cx: &mut App) {
    use gpui_kit::component::WindowExt as _;
    use gpui_kit::component::input::AnyInputState;
    // A window modal over a panel that names its own field (Create version… over a drawing's Insert view chooser):
    // the keyboard is the modal's (live ver-insert-create-version-esc: "other" with the Name's text). Not the file
    // picker's own search box (live2 drw-insert-image: a field).
    if s["focus"]["kind"] == "field" && s["focus"]["text"].is_null() && window.has_active_dialog(cx) && !noshape_app_core::file_tab_view::picker_search_focused(window, cx) {
        s["focus"] = serde_json::json!({ "kind": "other" });
    }
    let named = s["focus"]["text"].is_string() || !matches!(s["focus"]["kind"].as_str(), Some("none" | "other"));
    if named {
        return;
    }
    let (text, sel) = match window.focused_input(cx) {
        Some(AnyInputState::Input(st)) => (st.read(cx).value().to_string(), st.read(cx).selected_range()),
        Some(AnyInputState::Textarea(st)) => (st.read(cx).value().to_string(), st.read(cx).selected_range()),
        _ => return,
    };
    let chars = |b: usize| text.get(..b.min(text.len())).map_or(0, |t| t.chars().count());
    let (a, b) = (chars(sel.start), chars(sel.end));
    let all = a == 0 && b == text.chars().count() && b > 0;
    // In a feature-style dialog (Insert Variable Studio's search) live reads it as that dialog's field; a modal's
    // field over it (Create version…, its text in none of the dialog's fields) as "other" (live vs-insert-create-version).
    let in_dialog = s["dialog"]["fields"].as_array().is_some_and(|f| text.is_empty() || f.iter().any(|f| f["text"] == json!(text) || f["value"] == json!(text)));
    if s["dialog"]["kind"] == "feature" && in_dialog {
        // Its label when exactly one of the dialog's labelled text fields holds that text (live vs-cfg-checkbox-dialog:
        // "Name"); a search box has none (its "label" in our notes is its placeholder).
        let holds = |f: &&Value| matches!(f["kind"].as_str(), Some("string" | "input")) && !f["label"].as_str().is_some_and(|l| l.starts_with("Search ")) && (f["text"] == json!(text) || f["value"] == json!(text));
        let fields: Vec<&Value> = s["dialog"]["fields"].as_array().map(|f| f.iter().filter(holds).collect()).unwrap_or_default();
        let label = if let [one] = fields.as_slice() { one["label"].clone() } else { Value::Null };
        s["focus"] = json!({ "kind": "field", "label": label, "text": text, "selection": [a, b], "all": all, "dialog": s["dialog"]["title"] });
        return;
    }
    // The sketch Text dialog's text box: a field without a label (live sketch-text-font-typed-ok: its textarea).
    if s["dialog"]["kind"] == "sketch-text" {
        s["focus"] = json!({ "kind": "field", "label": null, "text": text, "selection": [a, b], "all": all });
        return;
    }
    s["focus"] = json!({ "kind": "other", "text": text, "selection": [a, b], "all": all });
}

/// The state of a tab that is no Part Studio, Assembly or Drawing (a Variable or Feature Studio, a file): the
/// window's open menu, modal and dropdown, the tab rename's field.
fn other_tab_state(ws: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>) -> Value {
    let focus = match ws.ui_rename_focus(window, cx) {
        Some(f) => f,
        // A text field (a table cell, the code editor) has the keyboard; a view itself holding it is live's body.
        None if window.focused(cx).is_some() && window.context_stack().iter().any(|c| c.contains("Input")) => json!({ "kind": "other" }),
        // A Feature Studio's Import panel holding the keyboard (live fs-import-pick: a field of the panel).
        None if window.context_stack().iter().any(|c| c.contains("FsImportPanel")) => json!({ "kind": "field", "label": null }),
        None => json!({ "kind": "none" }),
    };
    let list = noshape_app_core::os_menu::ui_state(cx).or_else(noshape_app_core::ui_script::open_list);
    let mut s = json!({
        "focus": focus,
        "dialog": noshape_app_core::ui_script::open_dialog(),
        "list": list,
        "selection": { "count": 0, "items": [] },
        "features": null,
        "parts": [],
        "message": null,
        "tooltip": null,
        "undo": { "undo": ws.doc.read(cx).can_undo(), "redo": ws.doc.read(cx).can_redo() },
        "sketch": null,
        "drawing": null,
        "variables": ws.ui_variables_state(cx),
    });
    // A Material Library or a file: live's recorder reads its tab's (empty) list as the feature list
    // (doc-plus-create-material-library, doc-file-*-viewer).
    if ws.active_is_library_or_file(cx) {
        s["features"] = json!({ "rows": [], "rollbackAfter": null });
    }
    // A Feature Studio: its editor, and its autocomplete as the list.
    if let Some(fs) = ws.ui_feature_studio_state(cx) {
        s["featurestudio"] = fs["featurestudio"].clone();
        // The compare view has no Undo / Redo (live fs-compare).
        if fs["comparing"] == true {
            s["undo"] = json!({ "undo": false, "redo": false });
        }
        if fs["unsaved"] == true {
            s["undo"]["undo"] = json!(true);
        }
        if !fs["list"].is_null() {
            s["list"] = fs["list"].clone();
        }
    }
    s
}

fn studio_has_dialog(ps: &Studio, window: &Window, cx: &App) -> bool {
    ps.as_ref().is_some_and(|p| p.read(cx).ui_state(window, cx)["dialog"].is_object())
}

/// Now as `2026-11-03T01:00:00Z`.
fn utc_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (y, m, d) = noshape_model::drawing::format::civil_from_days(secs.div_euclid(86_400));
    let rem = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// A scenario window's workspace as it is now (a navigation in place swaps it), for the runner's calls.
#[derive(Clone, Copy)]
struct CurrentWorkspace;

impl CurrentWorkspace {
    fn get(&self, cx: &mut AsyncWindowContext) -> anyhow::Result<WeakEntity<Workspace>> {
        cx.update(|window, cx| crate::os_menu::content_view(window, cx).and_then(|v| v.downcast::<Workspace>().ok()).map(|w| w.downgrade()))?.ok_or_else(|| anyhow::anyhow!("the window shows no document"))
    }

    fn update<R>(&self, cx: &mut AsyncWindowContext, f: impl FnOnce(&mut Workspace, &mut Context<Workspace>) -> R) -> anyhow::Result<R> {
        self.get(cx)?.update(cx, f)
    }

    fn update_in<R>(&self, cx: &mut AsyncWindowContext, f: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) -> R) -> anyhow::Result<R> {
        self.get(cx)?.update_in(cx, f)
    }
}


/// Where a `move` by `d` goes: from the pointer, or from the held drag's start when live's pointer went there (live2
/// hm1218-hovcomb-sk S4: the held corner walked over L1, the arc's end and the arc, then back by [0, 0] to its start and
/// let go unmoved; from the pointer ours let it go 200 px away).
fn rel_target(from: Point<Pixels>, start: Option<Point<Pixels>>, d: Point<Pixels>, live: Option<Point<Pixels>>) -> Point<Pixels> {
    let far = |p: Point<Pixels>, l: Point<Pixels>| f32::from(p.x - l.x).abs() + f32::from(p.y - l.y).abs();
    match (start, live) {
        (Some(s), Some(l)) if far(s + d, l) < far(from + d, l) => s + d,
        _ => from + d,
    }
}

/// Where live holds a dragged part or triad handle for a pointer at `p`: at whole pixels, rounded down, half a pixel right and up. A pin held
/// near its axis turns 0.2 to 0.6 degrees less or more without it (np135-delete, asm433-rev-drag-spin, asm40-pin-revolute-drag,
/// asm453-revolute-drag-after-ok and asm42-replicate-drag are exact to 0.001 degrees with it), and a
/// triad's ring 0.23 degrees (hm1224-asm-triad5 s59, exact to 0.003; hm1224-asm-triaddrag s72 snaps to 20 only with it).
fn live_held_px(p: Point<Pixels>) -> Point<Pixels> {
    point(p.x.floor(), p.y.floor()) + live_held_half()
}

/// The moves in between as well: with them at whole pixels a Cylindrical part pulled straight up turned 1.7 degrees (live
/// hm1226-cylholdup s13, asm433-cyl-drag-axial s12: none).
fn live_held_half() -> Point<Pixels> {
    point(Pixels::from(0.5), Pixels::from(-0.5))
}

/// A drag's `"to": {"rel_px": [dx, dy]}`: an offset in window pixels from where the drag starts.
fn rel_px(to: &Value) -> Option<Point<Pixels>> {
    let d = to.get("rel_px")?;
    Some(point(px(d.get(0)?.as_f64()? as f32), px(d.get(1)?.as_f64()? as f32)))
}

/// A drag's `"to": {"path_px": [[dx, dy], …], "pause_ms": 150}`: one held drag through waypoints (offsets from the start),
/// as live's runner: 10 px moves 60 ms apart, then `pause_ms` still at each waypoint. The moves' offsets and waits.
fn path_moves(to: &Value) -> Option<Vec<(Point<Pixels>, u64)>> {
    let pause = to["pause_ms"].as_u64().unwrap_or(150);
    let mut at = point(px(0.), px(0.));
    let mut moves = Vec::new();
    for w in to.get("path_px")?.as_array()? {
        let t = point(px(w.get(0)?.as_f64()? as f32), px(w.get(1)?.as_f64()? as f32));
        let d = t - at;
        let n = ((f32::from(d.x).hypot(f32::from(d.y)) / 10.0).ceil() as usize).max(1);
        moves.extend((1..=n).map(|i| (at + d * (i as f32 / n as f32), if i == n { 60 + pause } else { 60 })));
        at = t;
    }
    (!moves.is_empty()).then_some(moves)
}

/// How a document "drag" step moves: its button (`"button"`: "left", "right" or "middle"), `"moves"` (15) and
/// `"interval_ms"` (30) between them. A left drag waits the interval after its last move too (live's runner); a right or
/// middle one lets go at once, a flick (qa FEEL-NAV-INERTIA). A left press rests 200 ms before the first move, as live's
/// runner's (hm1218-snapprio-k3 s529: three moves in 30 ms fell in the press's first 50 ms, a click), and `"end_ms"`
/// after the last. `"hold": true` keeps the button down for the shot; a
/// "release" step lets it go.
struct DragPlan {
    button: MouseButton,
    moves: usize,
    interval_ms: u64,
    press_ms: u64,
    end_ms: u64,
    settle: bool,
    hold: bool,
}

/// A drag's `k`th of `moves` pointer moves from `a` to `b`, at whole pixels: Chrome truncates live's runner's
/// fractional moves (live pref434-onshape-constrained-alt: 100 px right turns 94 px, its first 6 px levelling the view;
/// 100 px up turns 93).
fn drag_move(a: Point<Pixels>, b: Point<Pixels>, k: usize, moves: usize) -> Point<Pixels> {
    chrome_px(a + (b - a) * (k as f32 / moves as f32))
}

/// The whole pixel Chrome gives a page for the runner's fractional one (live2 hm1228-sk-dropcircle s44 to s92: a point held
/// at (1217.47, 420.85) lands on a rim where (1217, 420) puts it, 0.25 mm further round).
fn chrome_px(p: Point<Pixels>) -> Point<Pixels> {
    point(p.x.floor(), p.y.floor())
}

/// A `"burst": true` drag's events with their times in ms after the press, as live2's runner sends them (hm1225-boxhold2):
/// `"moves"` (15) moves spread over `"move_ms"` from `"lead_ms"` on, let go at `"hold_ms"`; then `"then_click"`'s click
/// at `c`, `"after_ms"` later and held `"hold_ms"` (90), the pointer coming in eight moves that end 100 ms before it.
fn burst(step: &Value, a: Point<Pixels>, b: Point<Pixels>, c: Option<Point<Pixels>>, mods: Modifiers) -> Vec<(u64, PlatformInput)> {
    let button = MouseButton::Left;
    let ms = |v: &Value, or: f64| v.as_f64().unwrap_or(or);
    let down = |position| PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers: mods, click_count: 1, first_mouse: false });
    let up = |position| PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers: mods, click_count: 1 });
    let moved = |position, pressed_button| PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button, modifiers: mods });
    let hold = ms(&step["hold_ms"], 500.0);
    let (lead, spread) = (ms(&step["lead_ms"], hold * 0.15), ms(&step["move_ms"], hold * 0.75));
    let moves = step["moves"].as_u64().map_or(15, |n| n.clamp(1, 1000) as usize);
    let mut out = vec![(0.0, down(a))];
    out.extend((1..=moves).map(|k| (lead + spread * k as f64 / moves as f64, moved(drag_move(a, b, k, moves), Some(button)))));
    out.push((hold, up(b)));
    if let Some(c) = c {
        let then = &step["then_click"];
        let press = hold + ms(&then["after_ms"], 500.0);
        out.extend((1..=8).map(|k| (press - 250.0 + 150.0 * k as f64 / 8.0, moved(drag_move(b, c, k, 8), None))));
        out.push((press, down(c)));
        out.push((press + ms(&then["hold_ms"], 90.0), up(c)));
    }
    out.into_iter().map(|(t, e)| (t.max(0.0) as u64, e)).collect()
}

fn drag_plan(step: &Value) -> DragPlan {
    let button = match step["button"].as_str() {
        Some("right") => MouseButton::Right,
        Some("middle") => MouseButton::Middle,
        _ => MouseButton::Left,
    };
    let left = button == MouseButton::Left;
    DragPlan { button, moves: step["moves"].as_u64().map_or(15, |n| n.clamp(1, 1000) as usize), interval_ms: step["interval_ms"].as_u64().unwrap_or(30), press_ms: if left { 200 } else { 0 }, end_ms: if left { step["end_ms"].as_u64().unwrap_or(0).min(2000) } else { 0 }, settle: left, hold: step["hold"].as_bool().unwrap_or(false) }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn a_script_of_lives_that_nothing_plays_stops_the_run() {
        use super::{unplayed, PLAYER};
        let (now, old) = (PLAYER.to_string(), (PLAYER - 1).to_string());
        let script = |extra: serde_json::Value| {
            let mut step = json!({ "do": "js", "file": "/x/slotdbl.js" });
            step.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            json!({ "steps": [{ "do": "wait" }, step] })
        };
        let why = unplayed(&script(json!({})), None).expect("an old run.py passed it over");
        assert!(why.contains("step 2, slotdbl.js"), "{why}");
        assert_eq!(unplayed(&script(json!({ "reads": true })), Some(&now)), None);
        assert_eq!(unplayed(&script(json!({ "ours": { "do": "dblclick" } })), None), None);
        assert_eq!(unplayed(&json!({ "steps": [{ "do": "wait" }] }), None), None);
        assert!(unplayed(&json!({ "steps": [] }), Some(&old)).is_some_and(|w| w.contains(&format!("player {old}"))));
    }

    /// A take's keys on each OS: `mod` is Ctrl / ⌘, and its redo (Ctrl+Y) ⇧⌘Z on a Mac, where ⌘Y redoes nothing
    /// outside a drawing (psui platform sample: sketch-undo-redo-line on the Mac). Playwright's Control and Meta are Ctrl
    /// and ⌘ (live dp59-undo).
    #[test]
    fn a_takes_keys_press_the_platforms_keys() {
        let k = |key: &str, mac: bool| super::keystroke_for(key, mac).map(|k| k.unparse());
        let p = |s: &str| gpui_kit::Keystroke::parse(s).ok().map(|k| k.unparse());
        assert_eq!(k("mod+z", false), p("ctrl-z"));
        assert_eq!(k("mod+z", true), p("cmd-z"));
        assert_eq!(k("mod+y", false), p("ctrl-y"));
        assert_eq!(k("mod+y", true), p("cmd-shift-z"));
        assert_eq!(k("shift+e", true), p("shift-e"));
        assert_eq!(k("Control+z", false), p("ctrl-z"));
        assert_eq!(k("Meta+z", true), p("cmd-z"));
    }

    /// Mass properties' Overrides by their group, as live2's recorder names them since 12-10, and by "Override" with an
    /// index, as before (massprops-boxes-measure-fields, mp413-override-com).
    #[test]
    fn mass_overrides_go_by_their_group() {
        let n = |t: serde_json::Value| super::control_name(&t);
        assert_eq!(n(json!({"checkbox": "Mass"})).as_deref(), Some("checkbox:Override"));
        assert_eq!(n(json!({"checkbox": "Center of mass"})).as_deref(), Some("checkbox:Override#1"));
        assert_eq!(n(json!({"checkbox": "Mass moments of inertia (lb mm²)"})).as_deref(), Some("checkbox:Override#2"));
        assert_eq!(n(json!({"checkbox": "Override", "index": 1})).as_deref(), Some("checkbox:Override#1"));
        assert_eq!(n(json!({"checkbox": "Show calculation variance"})).as_deref(), Some("checkbox:Show calculation variance"));
        assert_eq!(n(json!({"checkbox": "Bold", "set": false})).as_deref(), Some("button:Bold"));
        assert_eq!(n(json!({"sheet_ref": "Part 1", "nth": 0})).as_deref(), Some("sheet_ref:Part 1"));
        assert_eq!(n(json!({"sheet_ref": "Part 1", "nth": 1})).as_deref(), Some("sheet_ref:Part 1#1"));
    }

    /// A menu row named by part of its text, never by the start of a longer row, unless what follows is its shortcut
    /// or a quoted name (qa UIS-CONFIG-ROW-MENU: "Switch to" for Switch to "Large").
    #[test]
    fn a_menu_name_matches_as_lives_runner() {
        let m = super::menu_row_matches;
        assert!(m("switch to", "switch to \"large\"") && m("coincident", "coincident (i)") && m("company settings", "loopelf company settings"));
        assert!(!m("open", "open in new browser tab") && !m("delete", "rename"));
        assert!(!m("fix", "unfix") && !m("suppress", "unsuppress") && m("unfix", "unfix"));
    }

    /// A held drag's `move`s go from its start where live's pointer did (hm1218-hovcomb-sk S4), else from the pointer.
    #[test]
    fn a_held_move_goes_where_lives_pointer_went() {
        use gpui_kit::{point, px};
        let p = |x: f32, y: f32| point(px(x), px(y));
        let (start, from) = (p(1228., 416.), p(1301., 461.));
        assert_eq!(super::rel_target(from, Some(start), p(0., 0.), Some(p(1228., 410.))), start, "back to the start");
        assert_eq!(super::rel_target(from, Some(start), p(0., 20.), Some(p(1301., 481.))), p(1301., 481.), "from the pointer");
        assert_eq!(super::rel_target(from, None, p(0., 20.), Some(p(1228., 436.))), p(1301., 481.), "not held");
        assert_eq!(super::rel_target(from, Some(start), p(0., 20.), None), p(1301., 481.), "no take");
    }

    /// Live section-view-drag-offset drags a section plane's arrow 20 px down: `"to": {"rel_px": [0, 20]}`.
    #[test]
    fn a_drag_can_end_some_pixels_from_its_start() {
        use gpui_kit::{point, px};
        assert_eq!(super::rel_px(&json!({ "rel_px": [0, 20] })), Some(point(px(0.), px(20.))));
        assert_eq!(super::rel_px(&json!({ "world": [20, 15, 22] })), None);
    }

    /// np135-delete s7: live's runner aimed at (744.01, 379.05), the pin turned as if held at (744.5, 378.5).
    #[test]
    fn a_dragged_part_is_held_where_live_holds_it() {
        use gpui_kit::{point, px};
        assert_eq!(super::live_held_px(point(px(744.0126), px(379.047))), point(px(744.5), px(378.5)));
        assert_eq!(super::live_held_px(point(px(861.9), px(411.0))), point(px(861.5), px(410.5)));
        // hm1224-asm-triad5 s59: a ring let go at 72.699 degrees, not at the 72.473 of the pointer as aimed.
        assert_eq!(super::live_held_px(point(px(1614.658), px(652.519))), point(px(1614.5), px(651.5)));
        // hm1226-cylholdup s13: 20 px straight up stays at the press's x all the way.
        let (a, b, half) = (super::live_held_px(point(px(948.76), px(212.92))), super::live_held_px(point(px(948.76), px(192.92))), super::live_held_half());
        for k in 1..=15 {
            assert_eq!(super::drag_move(a - half, b - half, k, 15).x + half.x, a.x);
        }
        assert_eq!(super::drag_move(a - half, b - half, 15, 15) + half, b);
    }

    /// vw388-previous-view's retake: a 150x60 px right drag in 10 px moves, held still 300 ms before release (live batch 449).
    #[test]
    fn a_drag_can_follow_waypoints_and_hold_still_before_release() {
        use gpui_kit::{point, px};
        let m = super::path_moves(&json!({ "path_px": [[150, 60]], "pause_ms": 300 })).unwrap();
        assert_eq!(m.len(), 17);
        assert_eq!(m[0].1, 60);
        assert_eq!(*m.last().unwrap(), (point(px(150.), px(60.)), 360));
        let two = super::path_moves(&json!({ "path_px": [[0, 20], [0, 0]] })).unwrap();
        assert_eq!((two.len(), two[1].1, two[3]), (4, 210, (point(px(0.), px(0.)), 210)));
        assert!(super::path_moves(&json!({ "rel_px": [0, 20] })).is_none());
    }

    /// A burst drag's schedule is live2's runner's (hm1225-boxhold2 s172: pressed 0, moved 305 to 360, released 700, the
    /// click's moves from 1469, pressed 1700).
    #[test]
    fn a_burst_drag_sends_its_events_on_live2s_schedule() {
        use gpui_kit::{PlatformInput, point, px};
        let step = json!({ "do": "drag", "burst": true, "hold_ms": 700, "moves": 12, "lead_ms": 300, "move_ms": 60, "then_click": { "on": {}, "after_ms": 1000 } });
        let at = |x: f32, y: f32| point(px(x), px(y));
        let events = super::burst(&step, at(100., 100.), at(160., 160.), Some(at(20., 40.)), Default::default());
        let times: Vec<(char, u64)> = events
            .iter()
            .map(|(t, e)| match e {
                PlatformInput::MouseDown(_) => ('d', *t),
                PlatformInput::MouseUp(_) => ('u', *t),
                _ => ('m', *t),
            })
            .collect();
        assert_eq!((times[0], times[1], times[12], times[13]), (('d', 0), ('m', 305), ('m', 360), ('u', 700)));
        assert_eq!((times[14], times[21], times[22], times[23]), (('m', 1468), ('m', 1600), ('d', 1700), ('u', 1790)));
        assert_eq!(super::burst(&step, at(0., 0.), at(9., 9.), None, Default::default()).len(), 14, "no click asked for");
    }

    /// A drag step's button, moves and interval: the left drag as live's runner's unless said; a right one a flick.
    #[test]
    fn a_drag_step_takes_its_button_moves_and_interval() {
        use gpui_kit::MouseButton;
        let plain = super::drag_plan(&json!({ "do": "drag" }));
        assert_eq!((plain.button, plain.moves, plain.interval_ms, plain.settle), (MouseButton::Left, 15, 30, true));
        assert_eq!((plain.press_ms, plain.end_ms), (200, 0));
        let quick = super::drag_plan(&json!({ "do": "drag", "moves": 3, "interval_ms": 10, "end_ms": 30 }));
        assert_eq!((quick.press_ms, quick.end_ms), (200, 30));
        let flick = super::drag_plan(&json!({ "do": "drag", "button": "right", "moves": 6, "interval_ms": 8 }));
        assert_eq!((flick.button, flick.moves, flick.interval_ms, flick.settle), (MouseButton::Right, 6, 8, false));
        assert_eq!(flick.press_ms, 0);
        let pan = super::drag_plan(&json!({ "do": "drag", "button": "middle", "moves": 0 }));
        assert_eq!((pan.button, pan.moves), (MouseButton::Middle, 1));
        assert!(!pan.hold && super::drag_plan(&json!({ "do": "drag", "hold": true })).hold, "held only when asked");
    }

    /// A drag's moves land on whole pixels, as Chrome gives live's: 100 px right starts with 6 px, 100 px up with 7, and
    /// both end on the target (live pref434-onshape-constrained-alt s8/s20: the first move levels, 94 and 93 px turn).
    #[test]
    fn a_drags_moves_are_whole_pixels_as_chromes() {
        use gpui_kit::{point, px};
        let a = point(px(960.), px(560.));
        let (right, up) = (point(px(1060.), px(560.)), point(px(960.), px(460.)));
        assert_eq!(super::drag_move(a, right, 1, 15), point(px(966.), px(560.)));
        assert_eq!(super::drag_move(a, up, 1, 15), point(px(960.), px(553.)));
        assert_eq!((super::drag_move(a, right, 15, 15), super::drag_move(a, up, 15, 15)), (right, up));
        assert_eq!(super::chrome_px(point(px(1217.47), px(420.85))), point(px(1217.), px(420.)));
    }

    /// ver-compare-*: comparing, the compare panel's picked row is the selection (a row clicked in the panel); a face
    /// clicked in the graphics stays the selection though its row is picked too (live ver-compare-hover-part s5).
    #[test]
    fn comparing_reads_the_panels_row_unless_the_graphics_have_a_pick() {
        let state = |items: serde_json::Value| json!({ "document": { "compare": { "selected": "Extrude 2" } }, "features": { "rows": [{ "name": "Extrude 2" }] }, "parts": [{ "name": "Part 2" }], "selection": { "count": items.as_array().map_or(0, Vec::len), "items": items } });
        let mut row = state(json!([]));
        super::comparing_state(&mut row);
        assert_eq!(row["selection"], json!({ "count": 1, "items": [{ "kind": "FEATURE", "owner": "Extrude 2" }] }), "a row picked in the panel");
        assert_eq!((row["features"]["rows"].clone(), row["parts"].clone()), (json!([]), json!([])), "no list, no parts");
        let face = json!([{ "kind": "FACE", "owner": "Part 2" }]);
        let mut clicked = state(face.clone());
        super::comparing_state(&mut clicked);
        assert_eq!(clicked["selection"], json!({ "count": 1, "items": face }), "the face clicked in the graphics");
    }
}
