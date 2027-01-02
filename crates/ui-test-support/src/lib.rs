//! UI keystroke tests' dependencies (docs/TESTS.md "UI keystroke tests"):
//! a test crate dev-depends on this to get GPUI's test platform
//! (`#[gpui::test]`, `TestAppContext`) and `Gpu::headless`.
//!
//! It also gives the test binary its own settings and documents directories: the app reads its settings (panel widths and
//! positions, table columns, preferences, sketch options) from `NOSHAPE_CONFIG_DIR`, else the user's
//! ~/.config/noshape, where the apps run on the same machine leave theirs, and the tests' simulated clicks then
//! missed. Set before `main` (the test harness has no setup hook; nothing else runs yet), inside the run's own one if it gives one.
//! A test crate must name this crate (`use noshape_ui_test_support as _;` under `cfg(test)`) to link it.

pub mod bench;
pub mod rows;
pub mod ruler;
pub mod tips;

/// Runs `test` of the test module `module` in a process of its own for the new light theme and for the dark one (the look
/// is the process's, `NOSHAPE_THEME`), and gives what each printed. None inside such a run, whose theme it sets.
pub fn run_in_each_theme(module: &str, test: &str, set_dark: fn(bool)) -> Option<[String; 2]> {
    if let Ok(theme) = std::env::var(THEME) {
        set_dark(theme == "dark");
        assert_shown(&theme);
        return None;
    }
    Some(["light", "dark"].map(|theme| run_again(module, test, |run| run.env(THEME, theme))))
}

/// [`run_in_each_theme`] and once more in Classic, where a [`ruler::Ruler`] only looks for dead space between neighbours: the
/// sizes there are Onshape's. True inside such a run.
pub fn run_in_every_look(module: &str, test: &str, set_dark: fn(bool)) -> bool {
    if std::env::var_os(THEME).is_none() {
        run_again(module, test, |run| run.env(THEME, "classic"));
    }
    run_in_each_theme(module, test, set_dark).is_none()
}

const THEME: &str = "NOSHAPE_THEME";

/// Runs `test` of the test module `module` in a process of its own, for a test that changes what the whole process
/// shares: the look, the saved preferences. `variable`: `NOSHAPE_THEME` there. True inside that run.
pub fn run_alone(module: &str, test: &str, variable: Option<OnlyTheVariable>) -> bool {
    const ALONE: &str = "NOSHAPE_TEST_ALONE";
    if std::env::var_os(ALONE).is_some() {
        return true;
    }
    run_again(module, test, |run| {
        run.env(ALONE, "1").env_remove(THEME);
        run.envs(variable.map(|OnlyTheVariable(theme)| (THEME, theme)))
    });
    false
}

/// `NOSHAPE_THEME` for a run that reads it itself: its tests stay in Classic. For a run in another look:
/// [`run_in_each_theme`], [`run_in_both_looks`].
pub struct OnlyTheVariable<'a>(pub &'a str);

/// Runs `test` of the test module `module` in a process of its own for Classic and one for the new look. True inside such
/// a run, whose look it shows.
pub fn run_in_both_looks(module: &str, test: &str, set_dark: fn(bool)) -> bool {
    if !run_alone(module, test, Some(OnlyTheVariable("classic"))) {
        run_alone(module, test, Some(OnlyTheVariable("light")));
        return false;
    }
    set_dark(false);
    assert_shown(&std::env::var(THEME).expect("this run's look"));
    true
}

const OTHER_LOOK: &str = "NOSHAPE_TEST_OTHER_LOOK";

/// Runs every test of the test module `module` but `caller` once more, all in one process, in the look that isn't the
/// default. Each of them calls [`show_the_other_look`]. Nothing inside such a run.
pub fn run_module_in_the_other_look(module: &str, caller: &str) {
    if std::env::var_os(OTHER_LOOK).is_some() {
        return;
    }
    let module = format!("{}::", module.split_once("::").map_or(module, |m| m.1));
    let theme = if noshape_theme::NEW_BY_DEFAULT { "classic" } else { "light" };
    let mut run = std::process::Command::new(std::env::current_exe().unwrap());
    run.args([&module, "--skip", &format!("{module}{caller}")]).env_remove("NOSHAPE_CONFIG_DIR").env_remove("NOSHAPE_DOCUMENTS_DIR");
    let run = run.env(OTHER_LOOK, "1").env(THEME, theme).output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{}", what_failed(theme, &run.status.to_string(), &said, &String::from_utf8_lossy(&run.stderr)));
    let passed = said.rsplit_once("test result: ok. ").and_then(|s| s.1.split(' ').next()?.parse::<usize>().ok());
    assert!(passed.is_some_and(|n| n > 0), "no test of {module} ran in the {theme} look: {said}");
    println!("{module} {} passed in the {theme} look", passed.unwrap_or(0));
}

/// What a run in the `theme` look that ended with `status` said: the tests that failed by name first, then their output, set
/// in (a log's reader took it for another test's, Windows CI 01-02). Without one (it crashed), the last it said.
fn what_failed(theme: &str, status: &str, said: &str, errors: &str) -> String {
    let failed: Vec<_> = said.lines().filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED")).collect();
    let (what, output) = match said.split_once("\nfailures:") {
        Some((_, output)) if !failed.is_empty() => (format!("failed: {}", failed.join(", ")), output.trim().to_string()),
        _ => {
            let lines: Vec<_> = said.lines().collect();
            ("no test failed by name, the run broke off after".to_string(), lines[lines.len().saturating_sub(20)..].join("\n"))
        }
    };
    let set_in: String = output.lines().chain(errors.trim().lines()).map(|l| format!("\n    | {l}")).collect();
    format!("in the {theme} look ({status}) {what}{set_in}")
}

/// In a run of [`run_module_in_the_other_look`], puts its look on the screen (once a process).
pub fn show_the_other_look(set_dark: fn(bool)) {
    static SHOWN: std::sync::Once = std::sync::Once::new();
    if std::env::var_os(OTHER_LOOK).is_none() {
        return;
    }
    SHOWN.call_once(|| {
        set_dark(false);
        assert_shown(&std::env::var(THEME).expect("this run's look"));
    });
}

/// For `test` of the test module `module`, which holds Classic's own colours or sizes: true where Classic shows. That is a
/// process of its own once the new look is the default. Before the GPU's lock is taken: that process takes it as well.
pub fn in_classic(module: &str, test: &str, set_dark: fn(bool)) -> bool {
    if !noshape_theme::NEW_BY_DEFAULT {
        return true;
    }
    if !run_alone(module, test, Some(OnlyTheVariable("classic"))) {
        return false;
    }
    set_dark(false);
    assert_shown("classic");
    true
}

static LOOK_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Fails in a test that measures sizes without having asked for a look: it would only ever see Classic's.
fn assert_look_asked() {
    let asked = LOOK_ASKED.load(std::sync::atomic::Ordering::Relaxed);
    assert!(asked, "a test that measures runs in a look it asked for: run_in_each_theme or run_in_both_looks");
}

/// Fails unless the shipped `theme` is on the screen: a test of the new look that stays in Classic would pass unseen.
fn assert_shown(theme: &str) {
    let theme = if theme == "classic" { "classic-light" } else { theme };
    let asked = noshape_theme::shipped(theme).unwrap_or_else(|| panic!("no theme called {theme}"));
    let shown = noshape_theme::current();
    assert!(std::ptr::eq(asked, shown), "the test asked for the {theme} theme, and another is shown ({:?}, {:?})", shown.mode, shown.panel.style);
    LOOK_ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn run_again(module: &str, test: &str, set: impl FnOnce(&mut std::process::Command) -> &mut std::process::Command) -> String {
    let name = format!("{}::{test}", module.split_once("::").map_or(module, |m| m.1));
    let mut run = std::process::Command::new(std::env::current_exe().unwrap());
    // (Its folders never inside this process's, where the Documents page of a test beside this one lists them.)
    run.args([&name, "--exact", "--nocapture"]).env_remove("NOSHAPE_CONFIG_DIR").env_remove("NOSHAPE_DOCUMENTS_DIR");
    let run = set(&mut run).output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(run.status.success() && said.contains("1 passed"), "{name}: {said}{}", String::from_utf8_lossy(&run.stderr));
    said
}

#[used]
#[cfg_attr(any(target_os = "linux", target_os = "android", target_os = "freebsd"), unsafe(link_section = ".init_array"))]
#[cfg_attr(target_vendor = "apple", unsafe(link_section = "__DATA,__mod_init_func"))]
#[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
static OWN_CONFIG_DIR: extern "C" fn() = own_config_dir;

extern "C" fn own_config_dir() {
    few_malloc_arenas();
    // The process's temp directory is its own root too: what the app writes there (export stores, translations,
    // merge files, print PDFs) goes with it at exit.
    let root = run_root();
    let _ = std::fs::create_dir_all(root);
    for var in ["TMPDIR", "TMP", "TEMP"] {
        // SAFETY: before `main`: no other thread exists to read the environment.
        unsafe { std::env::set_var(var, root) };
    }
    OWN_DIRS.lock().unwrap_or_else(|e| e.into_inner()).push(root.to_path_buf());
    // (The documents page lists the documents folder: this binary's own, never the user's ~/Documents/noshape.)
    // A run's own directory (rb.sh, the tiers) holds one per binary: a binary's settings (release-ui's managed
    // workflows) never reach the next one.
    for (var, kind) in [("NOSHAPE_CONFIG_DIR", "config"), ("NOSHAPE_DOCUMENTS_DIR", "documents")] {
        let Some(base) = std::env::var_os(var) else {
            let dir = root.join(kind);
            let _ = std::fs::create_dir_all(&dir);
            // SAFETY: as above.
            unsafe { std::env::set_var(var, &dir) };
            continue;
        };
        let dir = std::path::PathBuf::from(base).join(format!("noshape-ui-tests-{kind}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // SAFETY: as above.
        unsafe { std::env::set_var(var, &dir) };
        OWN_DIRS.lock().unwrap_or_else(|e| e.into_inner()).push(dir);
    }
    unsafe extern "C" {
        fn atexit(f: extern "C" fn()) -> i32;
    }
    // SAFETY: the C runtime's atexit with a function that lives as long as the binary.
    unsafe { atexit(remove_own_dirs) };
}

static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// The binary's own directories (its temp root with [`test_dir`]'s, settings, documents), removed at its exit: each run left them
/// behind (vibe2's ~/tmp held 1.74 M test directories on 12-12).
static OWN_DIRS: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

extern "C" fn remove_own_dirs() {
    for dir in OWN_DIRS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn run_root() -> &'static std::path::Path {
    ROOT.get_or_init(|| std::env::temp_dir().join(format!("noshape-ui-tests-{}", std::process::id())))
}

/// A test's scratch directory: removed when dropped, and with the binary's own root at its exit.
pub struct TestDir(std::path::PathBuf);

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

thread_local! {
    static HELD: std::cell::RefCell<Vec<TestDir>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the empty `panel` says and the link under it stand whole inside it, 8 px or more from its sides; each line of the
/// link in its middle. How many lines the link takes.
pub fn assert_empty_words_stand_inside(cx: &mut gpui::VisualTestContext, panel: &'static str, at: &str) -> usize {
    let [panel, words] = [panel, "empty-words"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}")));
    let (left, right) = (f32::from(panel.left()), f32::from(panel.right()));
    assert!(f32::from(words.left()) - left >= 7.5 && right - f32::from(words.right()) >= 7.5, "{at}: {words:?} in {panel:?}");
    let lines: Vec<(f32, f32)> = cx.update(|w, _| {
        let scale = w.scale_factor();
        let lines = w.painted_underlines().into_iter().map(|line| (line.bounds.left().0 / scale, line.bounds.right().0 / scale));
        lines.filter(|line| line.1 > left).collect()
    });
    assert!(!lines.is_empty(), "{at}: no link");
    for line in &lines {
        let (before, after) = (line.0 - left, right - line.1);
        // (A line that goes on below ends in a space.)
        let off = (line.0 + line.1) / 2. - f32::from(words.center().x);
        assert!(before >= 7. && after >= 0. && off.abs() <= 4.5, "{at}: a line of the link {before} px from the left, {after} from the right and {off} from the middle: {lines:?}");
    }
    lines.len()
}

/// The name of the box `field` stands over it, `gap` px away: a box with its name inside has none there.
pub fn assert_named_above(cx: &mut gpui::VisualTestContext, field: &'static str, gap: f32) {
    use gpui::px;
    let area = cx.debug_bounds(field).unwrap_or_else(|| panic!("no {field}"));
    let over = |b: &gpui::Bounds<gpui::Pixels>| b.size.height > px(1.) && b.bottom() <= area.top() + px(0.5) && b.left() < area.right() && b.right() > area.left();
    let names = cx.named_areas().into_iter().filter(|(name, b)| name.starts_with("form-label-") && over(b)).map(|(_, b)| b);
    let name = names.max_by(|a, b| a.bottom().partial_cmp(&b.bottom()).unwrap()).unwrap_or_else(|| panic!("no name over {field}, {area:?}"));
    let room = f32::from(area.top() - name.bottom());
    assert!((room - gap).abs() < 0.1, "{field}'s name ends {room} px over it, not {gap}");
}

/// A dialog's title (the words its code has) is shown whole in every one of `languages`, in two lines at most. `say` sets
/// the language and draws.
pub fn assert_title_whole(cx: &mut gpui::VisualTestContext, title: &str, languages: &[(&'static str, &'static str)], mut say: impl FnMut(&mut gpui::VisualTestContext, &'static str)) {
    use gpui::{PaintedItem, px};
    let size = noshape_theme::current().form.header.size;
    for (code, language) in languages {
        say(cx, code);
        let shown = gpui::translate_ui_text(title).unwrap_or(title);
        let (items, cut) = cx.update(|window, _| (window.painted_in_order(), window.cut_texts()));
        let place = items.iter().find_map(|item| match item {
            PaintedItem::Text { text, bounds, seen } if text == shown => Some((*bounds, *seen)),
            _ => None,
        });
        let drawn = || items.iter().filter_map(|item| if let PaintedItem::Text { text, .. } = item { Some(text.as_str()) } else { None }).collect::<Vec<_>>();
        let (area, seen) = place.unwrap_or_else(|| panic!("{title} in {language}: not drawn among {:?}, cut: {cut:?}", drawn()));
        // A test's letters are wider than the app's: what they cut may be whole in two lines of those.
        for (_, room) in cut.iter().filter(|(text, _)| text == title || text == shown) {
            let (line, width) = (size * 1.2, f32::from(room.size.width));
            let lines = ruler::lines_as_drawn(shown, size, width);
            assert!(room.size.height >= px(2. * line) && lines.is_some_and(|lines| lines <= 2), "{title} in {language} is cut short: {lines:?} lines in {room:?}");
        }
        assert!(area.size.height <= px(40.) && area.bottom() <= seen.bottom() + px(0.5) && area.top() >= seen.top() - px(0.5), "{title} in {language} stands {area:?} in {seen:?}");
    }
}

/// A side panel of the new look and the table in it that is wider than it, by their debug selectors.
pub struct WideTable {
    pub panel: &'static str,
    /// Its columns' row, or all of it.
    pub table: &'static str,
    /// What goes up as the panel's rows are scrolled.
    pub row: &'static str,
    /// The names that start [`WideTable::text`] px in from the panel's side.
    pub names: &'static [&'static str],
    /// The room between the table and the panel's sides, and between a name and the left one (the tokens).
    pub room: f32,
    pub text: f32,
}

impl WideTable {
    /// The table is as far from the panel's right side as from its left and shows nothing beyond; a sideways wheel
    /// brings its end there, one down still moves the panel's rows (in a window lowered until they don't fit).
    pub fn check(&self, cx: &mut gpui::VisualTestContext, at: &str) {
        use gpui::{Modifiers, PaintedItem, Pixels, ScrollDelta, ScrollWheelEvent, point, px, size};
        let place = |cx: &mut gpui::VisualTestContext, id: &'static str| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}"));
        let near = |a: Pixels, b: f32| (f32::from(a) - b).abs() <= 1.;
        let drawn = |cx: &mut gpui::VisualTestContext| {
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                (w.scrolled_boxes(), w.painted_in_order())
            })
        };
        let width = cx.update(|w, _| w.viewport_size().width);
        let low = (10..=40).rev().map(|h| px(h as f32 * 20.)).find(|&height| {
            cx.simulate_resize(size(width, height));
            drawn(cx);
            let boxes = drawn(cx).0;
            let top = place(cx, self.table).top() + px(20.);
            boxes.iter().any(|(b, most)| most.y > px(30.) && b.top() < top && b.bottom() > top && b.right() > place(cx, self.panel).left())
        });
        assert!(low.is_some(), "{at}: its rows fit in every window");
        let (boxes, painted) = drawn(cx);
        let (panel, table) = (place(cx, self.panel), place(cx, self.table));
        assert!(table.right() > panel.right(), "{at}: {table:?} fits in {panel:?}");
        let over = |b: &gpui::Bounds<Pixels>| b.top() <= table.top() + px(1.) && b.bottom() > table.top() && b.right() > panel.left();
        let seen = boxes.iter().filter(|(b, most)| most.x > px(0.5) && over(b)).map(|b| b.0).min_by_key(|b| b.size.width);
        let seen = seen.unwrap_or_else(|| panic!("{at}: {table:?} doesn't scroll sideways in {panel:?}: {boxes:?}"));
        let (left, right) = (seen.left() - panel.left(), panel.right() - seen.right());
        assert!((left - right).abs() < px(0.5) && near(left, self.room), "{at}: the table shows in {seen:?} of {panel:?}, not {} px from both sides", self.room);
        for name in self.names {
            let start = painted.iter().find_map(|i| match i {
                PaintedItem::Text { text, bounds, .. } if text == name && bounds.left() >= panel.left() => Some(bounds.left()),
                _ => None,
            });
            let start = start.unwrap_or_else(|| panic!("{at}: {name} is painted")) - panel.left();
            assert!(near(start, self.text), "{at}: {name} starts {start:?} in from the panel's side, not {}", self.text);
        }
        let on = point(seen.center().x, table.top() + px(10.));
        let wheel = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
            cx.simulate_mouse_move(on, None, Modifiers::default());
            cx.simulate_event(ScrollWheelEvent { position: on, delta: ScrollDelta::Pixels(point(px(x), px(y))), ..Default::default() });
            drawn(cx);
        };
        wheel(cx, -5000., 0.);
        let end = place(cx, self.table);
        assert!(near(seen.right() - end.right(), 0.), "{at}: scrolled to its end the table ends at {:?}, its box at {:?}", end.right(), seen.right());
        assert!(near(end.top() - table.top(), 0.), "{at}: a sideways wheel moves the table by {:?}", end.top() - table.top());
        wheel(cx, 5000., 0.);
        assert!(near(place(cx, self.table).left() - table.left(), 0.), "{at}: and back");
        let before = place(cx, self.row).top();
        wheel(cx, 0., -20.);
        let up = before - place(cx, self.row).top();
        assert!(up > px(0.5), "{at}: a wheel down over the table moves its rows by {up:?}");
        wheel(cx, 0., 5000.);
    }
}

type Shape = gpui::Bounds<gpui::Pixels>;

/// The switch in the row `row`, and its knob: none where the things it speaks for don't agree.
fn switch_in(cx: &mut gpui::VisualTestContext, row: &'static str) -> (Shape, Shape, Option<Shape>) {
    let size = &noshape_theme::current().size;
    let height = gpui::px(size.xs.height);
    let bounds = cx.debug_bounds(row).unwrap_or_else(|| panic!("{row} not drawn"));
    let shapes: Vec<_> = cx.filled_shapes().into_iter().map(|(shape, _)| shape).filter(|shape| bounds.contains(&shape.center())).collect();
    let tracks = shapes.iter().filter(|shape| shape.size.height == height && shape.size.width > height);
    let track = *tracks.max_by(|a, b| a.right().partial_cmp(&b.right()).unwrap()).unwrap_or_else(|| panic!("{row}: no switch in {shapes:?}"));
    let knob = shapes.iter().find(|shape| shape.size.height < height && shape.size.height == shape.size.width && track.contains(&shape.center()));
    (bounds, track, knob.copied())
}

/// The switch in the row `row` says neither on nor off.
pub fn assert_switch_is_mixed(cx: &mut gpui::VisualTestContext, row: &'static str) {
    let (_, track, knob) = switch_in(cx, row);
    assert_eq!(knob, None, "{row}: {track:?} has a dash");
}

/// The row `row` of a setting has its switch at its end, and a click just before the switch, where nothing is drawn, turns
/// it over; one that is mixed turns on.
pub fn assert_switch_ends_its_row(cx: &mut gpui::VisualTestContext, row: &'static str, draw: impl Fn(&mut gpui::VisualTestContext)) {
    use gpui::px;
    let size = &noshape_theme::current().size;
    let inset = px((size.row - size.xs.height) / 2.);
    let is_on = |track: Shape, knob: Option<Shape>| knob.is_some_and(|knob| knob.center().x > track.center().x);
    let (bounds, track, knob) = switch_in(cx, row);
    assert!((bounds.right() - track.right() - inset).abs() < px(0.5), "{row}: the switch {track:?} stands at the end of {bounds:?}");
    let on = is_on(track, knob);
    cx.simulate_click(gpui::point(track.left() - px(6.), track.center().y), gpui::Modifiers::default());
    draw(cx);
    let (_, track, knob) = switch_in(cx, row);
    assert!(knob.is_some() && is_on(track, knob) != on, "{row}: a click before the switch turns it over");
}

/// Clicks `field` four times: its `list` opens, closes, opens again and is closed at the end.
pub fn assert_field_toggles_its_list(cx: &mut gpui::VisualTestContext, field: &'static str, list: &'static str, draw: impl Fn(&mut gpui::VisualTestContext)) {
    draw(cx);
    for (click, open) in [(1, true), (2, false), (3, true), (4, false)] {
        let at = cx.debug_bounds(field).unwrap_or_else(|| panic!("{field} not drawn")).center();
        // All is drawn anew between the press and its release, as when the press changes something on screen.
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::default());
        cx.update(|window, _| window.refresh());
        draw(cx);
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::default());
        draw(cx);
        assert_eq!(cx.debug_bounds(list).is_some(), open, "{list} drawn after click {click} on {field}");
        if open {
            assert_keeps_the_pointer(cx, list);
        }
    }
}

/// Each of `places` has another colour while the pointer is on it. `off` is a spot where the pointer is on none of them.
pub fn assert_answers_the_pointer(cx: &mut gpui::VisualTestContext, places: &[&'static str], off: gpui::Point<gpui::Pixels>, draw: impl Fn(&mut gpui::VisualTestContext)) {
    for place in places {
        cx.simulate_mouse_move(off, None, gpui::Modifiers::default());
        draw(cx);
        let at = cx.debug_bounds(place).unwrap_or_else(|| panic!("{place} not drawn")).center();
        let plain = color_at(cx, at);
        cx.simulate_mouse_move(at, None, gpui::Modifiers::default());
        draw(cx);
        let pointed = color_at(cx, at);
        let apart = [pointed.r - plain.r, pointed.g - plain.g, pointed.b - plain.b].into_iter().fold(0f32, |most, by| most.max(by.abs()));
        assert!(apart >= 6. / 255., "{place}: {plain:?} becomes {pointed:?} under the pointer");
    }
}

/// The colour that the fills at `at` make together, without texts and pictures.
fn color_at(cx: &mut gpui::VisualTestContext, at: gpui::Point<gpui::Pixels>) -> gpui::Rgba {
    cx.update(|window, _| {
        let at = at.scale(window.scale_factor());
        let quads = window.painted_quads().into_iter().filter(|q| q.bounds.contains(&at) && q.content_mask.bounds.contains(&at));
        quads.filter_map(|q| q.background.as_solid()).fold(gpui::white(), |under, over| under.blend(over)).into()
    })
}

/// The open `popup` lets neither the pointer nor the wheel through to what lies under it.
pub fn assert_keeps_the_pointer(cx: &mut gpui::VisualTestContext, popup: &'static str) {
    let at = cx.debug_bounds(popup).unwrap_or_else(|| panic!("{popup} not drawn"));
    let (seen, reached) = cx.update(|window, _| {
        let seen = at.intersect(&gpui::Bounds { origin: gpui::Point::default(), size: window.viewport_size() });
        let spots = [0.1, 0.5, 0.9].into_iter().flat_map(|x| [0.1, 0.5, 0.9].map(|y| gpui::point(seen.left() + seen.size.width * x, seen.top() + seen.size.height * y)));
        (seen, spots.map(|spot| (spot, window.reached_at(spot))).collect::<Vec<_>>())
    });
    // A list in a row of fields takes clicks up to the middle of the gap beside it (`joined`), on one side.
    let is_own = |area: &gpui::Bounds<gpui::Pixels>| {
        let out = [at.left() - area.left(), at.top() - area.top(), area.right() - at.right(), area.bottom() - at.bottom()].map(f32::from);
        out.iter().filter(|o| **o > 0.5).count() <= 1 && out.iter().all(|o| *o <= 12.)
    };
    for (spot, reached) in reached {
        let lowest = reached.last().unwrap_or_else(|| panic!("{popup} {seen:?}: nothing at {spot:?}"));
        assert!(is_own(lowest), "{popup} {at:?}: the pointer at {spot:?} reaches {lowest:?} under it");
    }
}

/// The whole of the open `popup` stands inside `view`.
pub fn assert_stands_inside(cx: &mut gpui::VisualTestContext, popup: &'static str, view: gpui::Bounds<gpui::Pixels>) {
    let at = cx.debug_bounds(popup).unwrap_or_else(|| panic!("{popup} not drawn"));
    let room = view.dilate(gpui::px(0.5));
    assert!(at.size.width > gpui::px(0.) && room.contains(&at.origin) && room.contains(&at.bottom_right()), "{popup} {at:?} is cut by {view:?}");
}

/// The open list `list` covers the line that says `line`: it stands over it and is painted after it.
pub fn assert_lies_over(cx: &mut gpui::VisualTestContext, list: &'static str, line: &str) {
    // Drawn anew: a view kept from the last frame has its texts at the end of the order.
    let (scale, painted) = cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        (window.scale_factor(), window.painted_in_order())
    });
    let at = cx.debug_bounds(list).unwrap_or_else(|| panic!("{list} not drawn"));
    let ground = painted.iter().position(|item| matches!(item, gpui::PaintedItem::Quad(quad) if quad.bounds == at.scale(scale))).unwrap_or_else(|| panic!("{list} has no ground"));
    if let gpui::PaintedItem::Quad(quad) = &painted[ground] {
        assert_eq!(quad.bounds.intersect(&quad.content_mask.bounds), quad.bounds, "{list} is cut");
    }
    let (under, place) = painted
        .iter()
        .enumerate()
        .filter_map(|(n, item)| match item {
            gpui::PaintedItem::Text { text, bounds, .. } if text.contains(line) => Some((n, *bounds)),
            _ => None,
        })
        .next_back()
        .unwrap_or_else(|| panic!("{line} not drawn"));
    assert!(at.intersects(&place), "{list} {at:?} is not over {line} {place:?}");
    assert!(under < ground, "{line} is painted {under}th, {list} {ground}th");
    assert_keeps_the_pointer(cx, list);
}

/// Every spot across the left edge of `panel`, from 3 px outside its line to 4 px inside, takes the splitter: the edge
/// follows the pointer from there.
pub fn assert_edge_is_taken_everywhere(cx: &mut gpui::VisualTestContext, panel: &'static str, draw: impl Fn(&mut gpui::VisualTestContext)) {
    use gpui::{Modifiers, MouseButton, point, px};
    for (k, by) in (0..14).zip([-40., 40.].into_iter().cycle()) {
        draw(cx);
        let from = cx.debug_bounds(panel).expect("the panel");
        let grab = -2.75 + k as f32 * 0.5;
        let (x, y) = (from.left() + px(grab), from.top() + from.size.height * 0.25);
        cx.simulate_mouse_move(point(x, y), None, Modifiers::default());
        cx.simulate_mouse_down(point(x, y), MouseButton::Left, Modifiers::default());
        for step in 1..=4 {
            cx.simulate_mouse_move(point(x + px(by * step as f32 / 4.), y), Some(MouseButton::Left), Modifiers::default());
            draw(cx);
        }
        cx.simulate_mouse_up(point(x + px(by), y), MouseButton::Left, Modifiers::default());
        draw(cx);
        let to = cx.debug_bounds(panel).expect("the panel").left();
        assert!((to - from.left() - px(by)).abs() <= px(4.5), "{panel}: taken {grab} px from its line and dragged by {by}, its edge went from {:?} to {to:?}", from.left());
    }
}

/// The list `list` shows its rows `rows` without a gap from its first one to its lower end, at the window size `low` and
/// again once the window is made `tall` in one go (maximised), with only the frames the window itself asks for.
pub fn assert_a_taller_list_shows_its_rows(cx: &mut gpui::VisualTestContext, list: &'static str, rows: &[String], [low, tall]: [gpui::Size<gpui::Pixels>; 2]) {
    use gpui::px;
    let rows: Vec<&'static str> = rows.iter().map(|r| &*Box::leak(r.clone().into_boxed_str())).collect();
    let [low, tall] = [low, tall].map(|size| {
        cx.simulate_resize(size);
        cx.run_until_parked();
        for _ in 0..5 {
            if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
                break;
            }
            cx.run_until_parked();
        }
        let area = cx.debug_bounds(list).unwrap_or_else(|| panic!("{list} at {size:?}"));
        let drawn: Vec<_> = rows.iter().map_while(|r| cx.debug_bounds(r)).collect();
        let last = drawn.last().unwrap_or_else(|| panic!("{list} at {size:?}: no {}", rows[0]));
        for (i, pair) in drawn.windows(2).enumerate() {
            let gap = pair[1].top() - pair[0].bottom();
            assert!(gap >= px(-1.) && gap < pair[0].size.height * 0.5, "{list} at {size:?}: {gap:?} between {} and {}", rows[i], rows[i + 1]);
        }
        assert!(last.bottom() >= area.bottom(), "{list} at {size:?}: its rows end at {}, {:?}, before its end {:?}", rows[drawn.len() - 1], last.bottom(), area.bottom());
        area.size.height
    });
    assert!(tall > low + px(100.), "{list} grows with the window: {low:?}, then {tall:?}");
}

/// A new empty directory for the running test, named after `name`, kept till the test's thread ends (a test's windows
/// hold their documents open till then) and then removed.
pub fn test_dir(name: &str) -> std::path::PathBuf {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = run_root().join(format!("{name}-{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    HELD.with(|h| h.borrow_mut().push(TestDir(dir.clone())));
    dir
}

/// Two malloc arenas for the whole binary (glibc): each of the harness's test threads otherwise took one of its own and
/// kept what its tests freed. part-studio-ui's 16 threads held 5.4 GB a minute in, 2.4 GB with two (vibe2 11-27, at the
/// same pace), and earlyoom killed its land runs. Before `main`: glibc fixes the limit when a second thread first
/// allocates.
fn few_malloc_arenas() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn mallopt(param: i32, value: i32) -> i32;
        }
        const M_ARENA_MAX: i32 = -8;
        // SAFETY: glibc's mallopt, called before any other thread exists.
        unsafe { mallopt(M_ARENA_MAX, 2) };
    }
}

/// Whether `dir` is outside the user's ~/.config (a UI test binary's settings directory must be).
pub fn is_not_the_users(dir: &std::path::Path) -> bool {
    std::env::var_os("HOME").is_none_or(|h| !dir.starts_with(std::path::PathBuf::from(h).join(".config")))
}

#[cfg(test)]
mod tests {
    const FOLDERS: [&str; 2] = ["NOSHAPE_CONFIG_DIR", "NOSHAPE_DOCUMENTS_DIR"];

    fn show(dark: bool) {
        noshape_theme::set_current(noshape_theme::shipped(if dark { "dark" } else { "light" }).unwrap());
    }

    /// A test that asks for a look and never switches it on fails, and says why.
    #[test]
    fn a_test_that_stays_in_the_default_look_fails() {
        let name = "a_test_that_stays_in_the_default_look_fails";
        if std::env::var_os("NOSHAPE_TEST_ALONE").is_some() {
            super::run_in_both_looks(module_path!(), name, |_| {});
            return;
        }
        if std::env::var_os("NOSHAPE_THEME").is_some() {
            super::run_in_each_theme(module_path!(), name, |_| {});
            return;
        }
        let runs: [fn(&str); 2] = [
            |name| drop(super::run_in_each_theme(module_path!(), name, |_| {})),
            |name| assert!(!super::run_in_both_looks(module_path!(), name, |_| {})),
        ];
        for run in runs {
            let failed = std::panic::catch_unwind(|| run(name)).expect_err("it passed in the default look");
            let said = failed.downcast_ref::<String>().unwrap();
            assert!(said.contains("the test asked for the "), "{said}");
        }
    }

    #[test]
    fn a_failed_run_in_the_other_look_names_its_tests_first() {
        let said = "running 2 tests\ntest ui::hover ... FAILED\ntest ui::list ... ok\n\nfailures:\n\n---- ui::hover stdout ----\nlit after 30 ms\n\nfailures:\n    ui::hover\n\ntest result: FAILED.\n";
        let failed = super::what_failed("light", "exit code: 101", said, "");
        assert!(failed.starts_with("in the light look (exit code: 101) failed: ui::hover\n    | ---- ui::hover stdout ----\n    | lit after 30 ms\n"), "{failed}");
        let broke_off = super::what_failed("light", "exit code: 0xc0000005", "running 2 tests\ntest ui::list ... ok\n", "out of memory\n");
        assert!(broke_off.contains("0xc0000005) no test failed by name") && broke_off.ends_with("\n    | test ui::list ... ok\n    | out of memory"), "{broke_off}");
    }

    #[test]
    fn a_themes_process_keeps_its_folders_out_of_the_others() {
        let own = FOLDERS.map(|var| std::env::var(var).unwrap());
        let Some(said) = super::run_in_each_theme(module_path!(), "a_themes_process_keeps_its_folders_out_of_the_others", show) else {
            println!("folders {} {}", own[0], own[1]);
            return;
        };
        for said in said {
            let line = said.lines().find_map(|l| l.split_once("folders ")).expect("its folders").1;
            assert_eq!(line.split(' ').count(), 2, "{line}");
            for theirs in line.split(' ') {
                assert!(own.iter().all(|own| !std::path::Path::new(theirs).starts_with(own)), "{theirs} in {own:?}");
            }
        }
    }
}
