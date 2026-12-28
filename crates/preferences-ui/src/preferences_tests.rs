//! The Preferences window in the new look: its pages and dialogs, measured (docs/DESIGN.md).

use super::{Page, PreferencesView, PrefsWindow, show};
use crate::preferences_hooks::{Hooks, register};
use crate::prefs_general::{EnvProfilePrefsView, LabsPrefsView};
use crate::shortcuts::{self, Tab};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, AppContext as _, Context, TestAppContext, VisualTestContext, Window, px, size};
use noshape_ui_test_support::ruler::Ruler;
use noshape_ui_test_support::run_in_each_theme;

const TABS: [Tab; 7] = [Tab::General, Tab::PartStudio, Tab::Assembly, Tab::View3d, Tab::Sketch, Tab::FeatureStudio, Tab::Drawing];

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

/// The window, as high as its longest page: nothing of it is scrolled away.
fn open(page: Page, cx: &mut TestAppContext) -> AnyWindowHandle {
    register(Hooks {
        part_studio_toolbar_tools: Vec::new,
        sketch_prefs_rows: Vec::new,
        default_sketch_shortcut_names: Vec::new,
        refresh_start_window: |_| {},
        apply_kit_theme: |_| {},
    });
    cx.update(gpui_kit::init);
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    cx.update(|cx| show(page, cx));
    let window = cx.update(|cx| cx.global::<PrefsWindow>().handle);
    VisualTestContext::from_window(window, cx).simulate_resize(size(px(1280.), px(9000.)));
    draw(cx, window);
    window
}

fn change(cx: &mut TestAppContext, window: AnyWindowHandle, change: impl FnOnce(&mut PreferencesView, &mut Window, &mut Context<PreferencesView>)) {
    let view = cx.update(|cx| cx.global::<PrefsWindow>().view.clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| change(v, w, cx)).unwrap()).unwrap();
    draw(cx, window);
}

fn ruler() -> Ruler {
    Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides())
}

/// Every item of Preferences has one of the five sizes, at rest and under the pointer.
#[gpui::test]
fn every_box_of_preferences_stands_on_the_scale(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "every_box_of_preferences_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::Preferences, cx);
    let mut ruler = ruler();
    ruler.measure(cx, window, "Preferences");
    ruler.measure_hovered(cx, window, "Preferences, hovered", draw);
    for tab in TABS {
        change(cx, window, |v, _, cx| {
            v.tab = tab;
            cx.notify();
        });
        ruler.measure(cx, window, tab.label());
    }
    for context in 0..3 {
        change(cx, window, |v, _, cx| {
            v.toolbar_context = context;
            cx.notify();
        });
        ruler.measure(cx, window, &format!("Shortcut toolbars {context}"));
    }
    change(cx, window, |v, _, cx| v.go_to(Page::Profile, cx));
    ruler.measure(cx, window, "Profile");
    ruler.measure_hovered(cx, window, "Profile, hovered", draw);
    ruler.assert_on_scale();
}

/// So has every item of what Preferences opens: Edit shortcut and its dialogs.
#[gpui::test]
fn every_box_of_preferences_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "every_box_of_preferences_dialogs_stands_on_the_scale", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::Preferences, cx);
    let mut ruler = ruler();
    let entry = shortcuts::entries(Tab::General).next().expect("a shortcut");
    change(cx, window, |v, window, cx| v.open_edit(entry, window, cx));
    ruler.measure(cx, window, "Edit shortcut");
    change(cx, window, |v, _, cx| {
        let edit = v.edit.as_mut().expect("the open popup");
        edit.pressed = Some("ctrl-shift-alt-k".into());
        edit.info = true;
        cx.notify();
    });
    ruler.measure(cx, window, "Edit shortcut, keys pressed");
    change(cx, window, |v, _, cx| v.close_edit(cx));

    let profiles = cx.update(|cx| cx.global::<PrefsWindow>().view.upgrade().expect("the page").read(cx).env_profile.clone());
    type Open = Box<dyn FnOnce(&mut Window, &mut App)>;
    let dialogs: [(&str, Open); 3] = [
        ("Add material library", Box::new(|window, cx| crate::material_libraries::open(|_, _, _| {}, window, cx))),
        ("New environment profile", Box::new(|window, cx| EnvProfilePrefsView::create_dialog(profiles, window, cx))),
        ("Noshape Labs", Box::new(LabsPrefsView::consent_dialog)),
    ];
    for (name, open) in dialogs {
        cx.update_window(window, |_, w, cx| open(w, cx)).unwrap();
        draw(cx, window);
        assert!(cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap(), "{name} opened");
        ruler.measure(cx, window, name);
        ruler.measure_hovered(cx, window, &format!("{name}, hovered"), draw);
        cx.update_window(window, |_, w, cx| w.close_dialog(cx)).unwrap();
        draw(cx, window);
    }
    ruler.assert_on_scale();
}
