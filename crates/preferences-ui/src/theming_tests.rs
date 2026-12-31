//! Preferences › Theming in open windows. The look is the process's, so each test runs in one of its own.

use super::{LOOK_AGAIN, ThemingPrefsView, follow_system, reload, save, show_dark, start};
use crate::os_menu::{OsMenu, OsMenuItem};
use crate::preferences_hooks::{Hooks, register};
use crate::preferences_window::ListPrefs;
use crate::theme::{Look, Shade};
use gpui_kit::{AnyWindowHandle, AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render, Rgba, Styled as _, TestAppContext, VisualTestContext, Window, WindowAppearance, WindowHandle, div, point, px};
use noshape_scene::look_choice::themes_folder;
use noshape_scene::{palette, view_look};
use noshape_ui_test_support::{OnlyTheVariable, run_alone};

/// What a window's last frame was drawn in: the look, whether it is dark, the page's colour, a middle corner.
type Drawn = (Look, bool, Rgba, f32);

struct Page(Entity<ThemingPrefsView>);
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

/// Another window of the app, a document's.
struct Other {
    drawn: Option<Drawn>,
}
impl Render for Other {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn = Some((crate::theme::shown(), palette::is_dark(), noshape_ui::role::text_primary(), noshape_theme::current().radius.md));
        div().size_full()
    }
}

struct OpenApp {
    page: AnyWindowHandle,
    others: [WindowHandle<Other>; 2],
}

fn open(cx: &mut TestAppContext) -> OpenApp {
    register(Hooks {
        part_studio_toolbar_tools: Vec::new,
        sketch_prefs_rows: Vec::new,
        default_sketch_shortcut_names: Vec::new,
        refresh_start_window: |_| {},
        apply_kit_theme: |_| {},
    });
    cx.update(gpui_kit::init);
    cx.update(start).unwrap();
    let page = cx.add_window(|_, cx| Page(cx.new(ThemingPrefsView::new))).into();
    let others = [(); 2].map(|()| cx.add_window(|_, _| Other { drawn: None }));
    cx.run_until_parked();
    OpenApp { page, others }
}

impl OpenApp {
    fn click(&self, control: &'static str, cx: &mut TestAppContext) {
        let mut window = VisualTestContext::from_window(self.page, cx);
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        let at = window.debug_bounds(control).unwrap_or_else(|| panic!("{control} isn't on the page"));
        window.simulate_click(at.origin + point(px(6.), at.size.height / 2.), Modifiers::none());
        window.run_until_parked();
    }

    fn shows(&self, control: &'static str, cx: &mut TestAppContext) -> bool {
        let mut window = VisualTestContext::from_window(self.page, cx);
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        window.debug_bounds(control).is_some()
    }

    /// What both other windows were last drawn in: always the same.
    fn drawn(&self, cx: &mut TestAppContext) -> Drawn {
        let [a, b] = self.others.map(|w| w.read_with(cx, |w, _| w.drawn.clone()).unwrap().expect("drawn"));
        assert_eq!(a, b, "every window shows the same look");
        a
    }
}

/// The watch over the theme file has looked `times` more.
fn looked(times: u32, cx: &mut TestAppContext) {
    for _ in 0..times {
        cx.executor().advance_clock(LOOK_AGAIN);
        cx.run_until_parked();
    }
}

fn write_theme(file: &str, text: &str) {
    std::fs::create_dir_all(themes_folder()).unwrap();
    std::fs::write(themes_folder().join(file), text).unwrap();
}

#[gpui::test]
fn a_saved_look_shows_in_every_open_window_and_is_kept(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_saved_look_shows_in_every_open_window_and_is_kept", None) {
        return;
    }
    write_settings(r#"{ "look": "classic", "lookPicked": true }"#);
    let app = open(cx);
    let classic = app.drawn(cx);
    assert!(classic.0 == Look::Classic && !classic.1 && !view_look::new_look(), "Classic, light, as picked");

    assert!(app.shows("pref-dark-beta", cx), "Classic's dark mode is the limited one, as live's");

    app.click("radio:New", cx);
    assert_eq!(app.drawn(cx), classic, "nothing changes before Save theme");
    assert!(!app.shows("pref-dark-beta", cx), "New has all of it");
    app.click("button:Save theme", cx);
    let new = app.drawn(cx);
    assert!(new.0 == Look::New && !new.1 && new.2 != classic.2, "{new:?}");
    assert!(view_look::new_look() && noshape_ui::floating(), "the 3D view and the menus too");

    app.click("radio:Dark mode", cx);
    app.click("button:Save theme", cx);
    let dark = app.drawn(cx);
    assert!(dark.0 == Look::New && dark.1 && dark.2 != new.2, "{dark:?}");
    assert_eq!(ListPrefs::load().theming(), (Look::New, Shade::Dark), "kept");

    // The app started again.
    crate::theme::show(&Look::Classic, false).unwrap();
    cx.update(start).unwrap();
    assert!(crate::theme::shown() == Look::New && palette::is_dark());

    // The account menu's switch turns the look in effect, and saves nothing.
    cx.update(|cx| show_dark(false, cx));
    cx.run_until_parked();
    assert_eq!(app.drawn(cx), new);
    assert_eq!(ListPrefs::load().theming(), (Look::New, Shade::Dark));

    app.click("radio:Classic", cx);
    app.click("radio:Light mode", cx);
    app.click("button:Save theme", cx);
    assert_eq!(app.drawn(cx), classic, "back to Classic as it was");
    assert!(!view_look::new_look());
}

/// The new look paints its ground and the 3D view's picture behind everything: a fill as large as the window over them
/// leaves an open document empty.
#[gpui::test]
fn nothing_covers_an_open_documents_view_after_a_switch(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "nothing_covers_an_open_documents_view_after_a_switch", None) {
        return;
    }
    open(cx);
    let document = cx.update(|cx| crate::os_menu::open_window(gpui_kit::WindowOptions::default(), cx, |_, cx| cx.new(|_| Other { drawn: None }))).unwrap().0;
    let show = |look: Look| {
        noshape_ops::prefs::set_look(look);
        cx.update(reload);
        cx.run_until_parked();
        let mut window = VisualTestContext::from_window(document, cx);
        window.update(|window, _| {
            let whole = window.viewport_size().scale(window.scale_factor());
            let mut fills: Vec<_> = window.painted_quads().into_iter().filter(|q| q.bounds.size == whole && !q.background.is_transparent()).collect();
            fills.sort_by_key(|q| q.order);
            fills.into_iter().map(|q| q.background).collect::<Vec<_>>()
        })
    };
    let classic = show(Look::Classic);
    assert_eq!(classic.len(), 1, "Classic's page: {classic:?}");
    let ground = show(Look::New);
    assert_eq!(ground, [noshape_ui::paint(noshape_ui::t().surface.app).into()], "the ground alone");
    assert_eq!(show(Look::Classic), classic, "back in Classic");
}

/// Mode "Same as system", in either look: every open window turns with the computer, and so does the next start.
#[gpui::test]
fn same_as_system_turns_with_the_computer(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "same_as_system_turns_with_the_computer", None) {
        return;
    }
    let app = open(cx);
    for window in app.others {
        window.update(cx, |_, window, cx| follow_system(window, cx).detach()).unwrap();
    }
    let computer = |dark: bool, cx: &mut TestAppContext| {
        cx.simulate_system_appearance(if dark { WindowAppearance::Dark } else { WindowAppearance::Light });
        cx.run_until_parked();
        let drawn = app.drawn(cx);
        (drawn.0, drawn.1)
    };
    for look in [Look::Classic, Look::New] {
        cx.update(|cx| save(Some(look.clone()), Shade::System, cx)).unwrap();
        for dark in [true, false, true] {
            assert_eq!(computer(dark, cx), (look.clone(), dark), "the computer's mode shows");
        }
        crate::theme::show(&look, false).unwrap();
        cx.update(start).unwrap();
        assert!(crate::theme::shown() == look && palette::is_dark(), "{look:?}: a start on a dark computer");
        cx.update(|cx| save(Some(look.clone()), Shade::Light, cx)).unwrap();
        assert_eq!([computer(false, cx), computer(true, cx)], [(look.clone(), false), (look.clone(), false)], "light, as picked");
        computer(false, cx);
    }
}

/// An agent switches the look while a menu is open: the menu stays, is the one the other look opens, and its rows work.
#[gpui::test]
fn an_open_menu_turns_with_the_look(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "an_open_menu_turns_with_the_look", None) {
        return;
    }
    open(cx);
    let document = cx.update(|cx| crate::os_menu::open_window(gpui_kit::WindowOptions::default(), cx, |_, cx| cx.new(|_| Other { drawn: None }))).unwrap().0;
    let picked = std::rc::Rc::new(std::cell::Cell::new(0));
    let open_menu = |cx: &mut TestAppContext| {
        let picked = picked.clone();
        document
            .update(cx, |_, window, cx| {
                let menu = OsMenu::build(window, cx, move |menu, _, _| menu.item(OsMenuItem::new("Rename")).item(OsMenuItem::new("Delete").on_click(move |_, _, _| picked.set(picked.get() + 1))));
                crate::os_menu::open(point(px(200.), px(150.)), menu, window, cx);
            })
            .unwrap();
        cx.run_until_parked();
    };
    let switch = |look: &Look, cx: &mut TestAppContext| {
        noshape_ops::prefs::set_look(look.clone());
        cx.update(reload);
        cx.run_until_parked();
    };
    // Its rows' sizes, the way from one to the next, and every fill with its size.
    let seen = |cx: &mut TestAppContext| {
        let mut window = VisualTestContext::from_window(document, cx);
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        let rows = ["menu:Rename", "menu:Delete"].map(|row| window.debug_bounds(row).unwrap_or_else(|| panic!("{row} isn't open")));
        let fills = window.update(|window, _| window.painted_quads().into_iter().map(|q| format!("{:?} {:?}", q.bounds.size, q.background)).collect::<Vec<_>>());
        (rows[1], (rows.map(|r| r.size), rows[1].origin - rows[0].origin, fills))
    };
    for (from, to) in [(Look::Classic, Look::New), (Look::New, Look::Classic)] {
        switch(&from, cx);
        open_menu(cx);
        let before = seen(cx).1;
        switch(&to, cx);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{from:?} to {to:?}: the menu stays");
        let (delete, turned) = seen(cx);
        assert_ne!(turned, before, "{from:?} to {to:?}");
        let times = picked.get();
        let mut window = VisualTestContext::from_window(document, cx);
        window.simulate_click(delete.center(), Modifiers::none());
        window.run_until_parked();
        assert!(picked.get() == times + 1 && !cx.update(|cx| crate::os_menu::is_open(cx)), "{from:?} to {to:?}: a click picks the row and closes the menu");

        VisualTestContext::from_window(document, cx).simulate_mouse_move(point(px(600.), px(500.)), None, Modifiers::none());
        open_menu(cx);
        assert_eq!(turned, seen(cx).1, "{from:?} to {to:?}: as a menu opened in that look");
        VisualTestContext::from_window(document, cx).simulate_keystrokes("escape");
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "Escape closes it");
    }
}

#[gpui::test]
fn what_an_agent_saves_shows_at_once_and_the_page_follows(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "what_an_agent_saves_shows_at_once_and_the_page_follows", None) {
        return;
    }
    let app = open(cx);
    noshape_ops::prefs::set_look(Look::New);
    noshape_ops::prefs::set_mode(Shade::Dark);
    cx.update(reload);
    cx.run_until_parked();
    let drawn = app.drawn(cx);
    assert!(drawn.0 == Look::New && drawn.1, "{drawn:?}");
    looked(2, cx);
    app.click("radio:Light mode", cx);
    app.click("button:Save theme", cx);
    let drawn = app.drawn(cx);
    assert!(drawn.0 == Look::New && !drawn.1, "the page chose from what the agent saved: {drawn:?}");
}

fn write_settings(text: &str) {
    std::fs::write(noshape_scene::config_dir().join("preferences.json"), text).unwrap();
}

/// Saves another setting, as the parts list's menu does: what the file says of the look then.
fn look_after_another_setting() -> [Option<serde_json::Value>; 2] {
    crate::preferences_window::set_parts_list_properties(true);
    let text = std::fs::read_to_string(noshape_scene::config_dir().join("preferences.json")).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(kept["partsListProperties"], true);
    ["look", "lookPicked"].map(|key| kept.get(key).cloned())
}

#[gpui::test]
fn a_fresh_profile_shows_the_default_look_and_a_picked_one_stays(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_fresh_profile_shows_the_default_look_and_a_picked_one_stays", None) {
        return;
    }
    let default = if noshape_theme::NEW_BY_DEFAULT { Look::New } else { Look::Classic };
    let app = open(cx);
    let drawn = app.drawn(cx);
    assert!(drawn.0 == default && !drawn.1 && view_look::new_look() == noshape_theme::NEW_BY_DEFAULT, "{drawn:?}");
    for picked in [Look::Classic, Look::New] {
        write_settings(&format!(r#"{{ "look": "{}", "lookPicked": true }}"#, String::from(picked.clone())));
        cx.update(start).unwrap();
        assert!(crate::theme::shown() == picked && view_look::new_look() == (picked == Look::New), "{picked:?}");
    }
}

#[gpui::test]
fn another_setting_saves_no_look_in_a_fresh_profile(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "another_setting_saves_no_look_in_a_fresh_profile", None) {
        return;
    }
    assert_eq!(look_after_another_setting(), [None, None]);
    // Nor does dark mode, saved on the same page.
    let app = open(cx);
    app.click("radio:Dark mode", cx);
    app.click("button:Save theme", cx);
    assert_eq!(ListPrefs::load().theming_picked(), (None, Shade::Dark));
    assert_eq!(look_after_another_setting(), [None, None]);
}

#[gpui::test]
fn a_classic_saved_without_the_mark_was_never_picked(_: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_classic_saved_without_the_mark_was_never_picked", None) {
        return;
    }
    write_settings(r#"{ "look": "classic", "darkMode": false }"#);
    assert_eq!(ListPrefs::load().theming_picked(), (None, Shade::Light));
    assert_eq!(ListPrefs::load().theming().0, Look::default(), "the look that shows by itself");
    assert_eq!(noshape_ops::prefs::theming().0, Look::default(), "and the agent API says the same");
    assert_eq!(look_after_another_setting(), [None, None]);
}

#[gpui::test]
fn a_new_saved_without_the_mark_was_picked(_: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_new_saved_without_the_mark_was_picked", None) {
        return;
    }
    write_settings(r#"{ "look": "new", "darkMode": false }"#);
    assert_eq!(ListPrefs::load().theming_picked(), (Some(Look::New), Shade::Light));
    assert_eq!(look_after_another_setting(), [Some("new".into()), Some(true.into())]);
}

#[gpui::test]
fn a_classic_picked_on_the_page_is_kept_with_its_mark(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_classic_picked_on_the_page_is_kept_with_its_mark", None) {
        return;
    }
    let app = open(cx);
    app.click("radio:Classic", cx);
    app.click("button:Save theme", cx);
    let picked = [Some("classic".into()), Some(true.into())];
    assert_eq!(ListPrefs::load().theming_picked(), (Some(Look::Classic), Shade::Light));
    assert_eq!(look_after_another_setting(), picked);
    // An agent's choice is a pick as well.
    write_settings("{}");
    noshape_ops::prefs::set_look(Look::Classic);
    assert_eq!(look_after_another_setting(), picked);
}

#[gpui::test]
fn noshape_theme_wins_over_the_saved_look(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "noshape_theme_wins_over_the_saved_look", Some(OnlyTheVariable("dark"))) {
        return;
    }
    let app = open(cx);
    let asked = app.drawn(cx);
    assert!(asked.0 == Look::New && asked.1, "{asked:?}");
    cx.update(|cx| save(Some(Look::Classic), Shade::Light, cx)).unwrap();
    cx.run_until_parked();
    assert_eq!(app.drawn(cx), asked);
    assert_eq!(ListPrefs::load().theming(), (Look::Classic, Shade::Light), "kept for a start without it");
}

#[gpui::test]
fn a_themes_folder_that_cant_be_made_says_so_at_the_top_of_the_page(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_themes_folder_that_cant_be_made_says_so_at_the_top_of_the_page", None) {
        return;
    }
    let app = open(cx);
    std::fs::create_dir_all(themes_folder().parent().unwrap()).unwrap();
    std::fs::write(themes_folder(), "a file where the folder belongs").unwrap();
    app.click("pref-themes-folder", cx);
    let said = cx.update(|cx| crate::prefs_general::shown_toast(cx)).expect("a banner");
    assert!(said.starts_with("The themes folder can't be opened: ") && !said.contains("os error"), "{said}");
}

#[gpui::test]
fn a_theme_of_ones_own_shows_each_time_its_file_is_saved(cx: &mut TestAppContext) {
    if !run_alone(module_path!(), "a_theme_of_ones_own_shows_each_time_its_file_is_saved", None) {
        return;
    }
    let file = "night.toml";
    write_theme(file, "name = \"Night\"\nextends = \"dark\"\n[radius]\nmd = 9\n");
    let app = open(cx);
    looked(2, cx);
    app.click("radio:Night", cx);
    app.click("button:Save theme", cx);
    let own = app.drawn(cx);
    assert!(own.0 == Look::Own(file.into()) && own.1 && own.3 == 9., "{own:?}");

    write_theme(file, "name = \"Night\"\nextends = \"dark\"\n[radius]\nmd = 10\n");
    looked(1, cx);
    assert_eq!(app.drawn(cx).3, 10., "a saved change shows without a restart");

    // A mistake: the last look stays, and the bell says once which key it is.
    let faults = |cx: &mut TestAppContext| cx.update(|cx| crate::notifications::snapshot(cx).items.into_iter().map(|n| n.title + &n.body).collect::<Vec<_>>());
    write_theme(file, "name = \"Night\"\nextends = \"dark\"\n[radius]\nmd = \"wide\"\n");
    looked(6, cx);
    let said = faults(cx);
    assert!(said.len() == 1 && said[0].contains(file) && said[0].contains("radius.md"), "{said:?}");
    assert_eq!(app.drawn(cx).3, 10.);

    write_theme(file, "name = \"Night\"\nextends = \"light\"\n[radius]\nmd = 7\n");
    looked(1, cx);
    let light = app.drawn(cx);
    assert!(!light.1 && light.3 == 7., "{light:?}");

    // Its file is gone: said, and what shows stays; the next start has the new look.
    std::fs::remove_file(themes_folder().join(file)).unwrap();
    looked(3, cx);
    assert_eq!((app.drawn(cx).3, faults(cx).len()), (7., 2));
    let fault = cx.update(start).unwrap_err();
    assert!(fault.contains(file) && crate::theme::shown() == Look::New, "{fault}");

    // Another look chosen: the file is no longer watched.
    cx.update(|cx| save(Some(Look::Classic), Shade::Light, cx)).unwrap();
    write_theme(file, "name = \"Night\"\nextends = \"dark\"\n");
    looked(3, cx);
    assert_eq!(app.drawn(cx).0, Look::Classic);
}
