//! The Preferences window in the new look: its pages and dialogs, measured (docs/DESIGN.md).

use super::{Page, PreferencesView, PrefsWindow, show};
use crate::preferences_hooks::{Hooks, register};
use crate::prefs_general::EnvProfilePrefsView;
use crate::shortcuts::{self, Tab};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, AppContext as _, Context, CursorStyle, Modifiers, PaintedItem, TestAppContext, VisualTestContext, Window, point, px, size};
use noshape_model::export_rules::{ExportElement, ExportRule, ExportRules};
use noshape_ui_test_support::ruler::Ruler;
use noshape_ui_test_support::{run_in_each_theme, run_in_every_look};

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
    // A dialog stands in its place at once. (It slides in by the real clock: a fast host measured it on its way.)
    cx.update(|cx| cx.set_reduce_motion(true));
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
    Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills())
}

/// A click on the name over a list of units, or of their decimals, opens the list.
#[gpui::test]
fn the_names_of_the_unit_lists_open_them(cx: &mut TestAppContext) {
    if !run_in_every_look(module_path!(), "the_names_of_the_unit_lists_open_them", crate::theme::set_dark) {
        return;
    }
    let window = open(Page::Preferences, cx);
    let text = |cx: &mut TestAppContext, name: &str| {
        let painted = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        let found = painted.iter().find_map(|i| match i {
            PaintedItem::Text { text, bounds, .. } if *text == name => Some(bounds.center()),
            _ => None,
        });
        found.unwrap_or_else(|| panic!("no {name}"))
    };
    for name in ["Linear acceleration default unit", "Display decimals"] {
        assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "no list is open before {name}");
        let at = text(cx, name);
        VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{name} at {at:?} opens its list");
        VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
        // A click within 300 ms of a list's end is the one that closed it (units_prefs.rs `closed_at`).
        std::thread::sleep(std::time::Duration::from_millis(310));
    }
}

/// Every item of Preferences has one of the five sizes, at rest and under the pointer.
#[gpui::test]
fn every_box_of_preferences_stands_on_the_scale(cx: &mut TestAppContext) {
    if !run_in_every_look(module_path!(), "every_box_of_preferences_stands_on_the_scale", crate::theme::set_dark) {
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

/// The note under Units starts where the names under it do.
#[gpui::test]
fn the_units_note_starts_where_the_names_do(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "the_units_note_starts_where_the_names_do", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::Preferences, cx);
    let items = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
    let left = |start: &str| {
        let found = items.iter().find_map(|item| match item {
            PaintedItem::Text { text, bounds, .. } if text.starts_with(start) => Some(bounds.origin.x),
            _ => None,
        });
        found.unwrap_or_else(|| panic!("{start} isn't on the page"))
    };
    assert_eq!(left("Change the default units"), left("Length default unit"));
}

/// The export rules start where the material libraries do, the note in their place too, and the buttons of both lists end
/// with the lines between their rows.
#[gpui::test]
fn the_lists_of_preferences_share_their_edges(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "the_lists_of_preferences_share_their_edges", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::Preferences, cx);
    let items = |cx: &mut TestAppContext| cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_in_order())).unwrap();
    let text = |items: &[PaintedItem], name: &str| {
        let found = items.iter().find_map(|item| match item {
            PaintedItem::Text { text, bounds, .. } if text == name => Some(*bounds),
            _ => None,
        });
        found.unwrap_or_else(|| panic!("{name} isn't on the page"))
    };
    let none = items(cx).1;
    let library = text(&none, "Noshape Material Library").left();
    assert_eq!(text(&none, "You have not added any export rules.").left(), library, "the note");
    let rule = ExportRule { element: ExportElement::Part, format: "STEP".into(), template: "${name}-made".into() };
    crate::export_naming::set_rules(&ExportRules { rules: vec![rule] });
    change(cx, window, |_, _, cx| cx.notify());
    cx.update_window(window, |_, w, _| w.refresh()).unwrap();
    draw(cx, window);
    let (scale, ruled) = items(cx);
    assert_eq!([text(&ruled, "Scope").left(), text(&ruled, "Part").left()], [library; 2], "the rules");
    // The shape round `at`, and the line across the page under it.
    let round = |at: gpui_kit::Point<gpui_kit::Pixels>| {
        let quads = ruled.iter().filter_map(|item| match item {
            PaintedItem::Quad(q) => Some(q),
            _ => None,
        });
        let quads: Vec<_> = quads.map(|q| (q.bounds.map(|v| px(v.0 / scale)), q.border_widths.bottom.0 > 0.)).collect();
        let button = quads.iter().filter(|(b, _)| b.contains(&at) && b.size.width < px(200.)).map(|(b, _)| b.right()).max().unwrap_or_else(|| panic!("no button at {at:?}"));
        let line = quads.iter().find(|(b, lined)| *lined && b.contains(&at) && b.size.width > px(400.)).map(|(b, _)| b.right());
        (button, line)
    };
    let (rule, rule_line) = round(text(&ruled, "Edit").center());
    let removes: Vec<_> = ruled.iter().filter_map(|item| match item {
        PaintedItem::Text { text, bounds, .. } if text == "Remove" => Some(round(bounds.center()).0),
        _ => None,
    }).collect();
    assert_eq!(removes.len(), 2, "one Remove in each list: {removes:?}");
    assert_eq!(removes[0], removes[1], "both lists' buttons end at the same place");
    assert_eq!(Some(removes[0]), rule_line, "and with the line under a rule");
    assert!(rule < removes[0], "Edit before Remove");
}

/// The lines only one of two printed frames has, or where their order parts.
fn difference(one: &str, other: &str) -> String {
    let only = |a: &str, b: &str| a.lines().filter(|l| !b.lines().any(|o| o == *l)).take(6).map(String::from).collect::<Vec<_>>().join("\n");
    let parts = one.lines().zip(other.lines()).position(|(a, b)| a != b);
    let at = parts.map_or(String::new(), |i| format!("{}\n{}", one.lines().nth(i).unwrap(), other.lines().nth(i).unwrap()));
    format!("{} and {} items\nonly before:\n{}\nonly after:\n{}\nfirst parting at {parts:?}:\n{at}", one.lines().count(), other.lines().count(), only(one, other), only(other, one))
}

/// What stands beside an open dialog doesn't answer the pointer: no hand, no light, and a click changes nothing.
#[gpui::test]
fn nothing_beside_an_open_dialog_answers_the_pointer(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "nothing_beside_an_open_dialog_answers_the_pointer", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::Preferences, cx);
    // What one can see: a scroll bar that has faded out leaves its shapes for a while.
    let painted = |cx: &mut TestAppContext| {
        let items = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        let seen = items.iter().filter_map(|item| match item {
            PaintedItem::Quad(q) if q.background.is_transparent() && q.border_color.a == 0. => None,
            PaintedItem::Quad(q) => Some(format!("{:?} {:?} {:?} {:?} {:?}", q.bounds, q.content_mask, q.background, q.border_color, q.border_widths)),
            PaintedItem::Text { text, bounds, .. } => Some(format!("{text:?} {bounds:?}")),
        });
        seen.collect::<Vec<_>>().join("\n")
    };
    let away = |cx: &mut TestAppContext| {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(point(px(-9.), px(-9.)), None, Modifiers::default());
        draw(cx, window);
    };
    // Without what is still fading in or out: nothing has moved for longer than a scroll bar stays once used (2 s).
    let settled = |cx: &mut TestAppContext| {
        let (mut before, mut still) = (painted(cx), std::time::Instant::now());
        for _ in 0..400 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            draw(cx, window);
            let now = painted(cx);
            if now != before {
                (before, still) = (now, std::time::Instant::now());
            } else if still.elapsed() > std::time::Duration::from_millis(2500) {
                return now;
            }
        }
        panic!("the window never comes to rest")
    };
    let hand = |cx: &mut TestAppContext| cx.update_window(window, |_, w, _| w.hovered_cursor_style() == Some(CursorStyle::PointingHand)).unwrap();
    let mut takes_clicks = Vec::new();
    for area in VisualTestContext::from_window(window, cx).pointer_areas() {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(area.center(), None, Modifiers::default());
        draw(cx, window);
        if hand(cx) {
            takes_clicks.push(area.center());
        }
    }
    away(cx);
    let page = settled(cx);
    cx.update_window(window, |_, w, cx| crate::material_libraries::open(|_, _, _| {}, w, cx)).unwrap();
    draw(cx, window);
    let at_rest = settled(cx);
    let dialog = VisualTestContext::from_window(window, cx).debug_bounds("dialog-0").expect("the dialog");
    takes_clicks.retain(|at| !dialog.contains(at));
    assert!(takes_clicks.len() > 20, "{} controls beside the dialog", takes_clicks.len());
    for at in &takes_clicks {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(*at, None, Modifiers::default());
        draw(cx, window);
        assert!(!hand(cx), "a hand at {at:?}");
        let now = painted(cx);
        assert!(now == at_rest, "something lights up at {at:?}: {}", difference(&at_rest, &now));
    }
    for at in takes_clicks {
        VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        assert!(cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap(), "a click at {at:?} closed the dialog");
    }
    cx.update_window(window, |_, w, cx| w.close_dialog(cx)).unwrap();
    away(cx);
    let after = settled(cx);
    assert!(after == page, "a click beside the dialog changed the page: {}", difference(&page, &after));
    assert_eq!(cx.windows().len(), 1, "no window opened");
}

/// Add export rule: the list of properties lies over the count under the field.
#[gpui::test]
fn the_list_of_properties_lies_over_the_dialog(cx: &mut TestAppContext) {
    if run_in_each_theme(module_path!(), "the_list_of_properties_lies_over_the_dialog", crate::theme::set_dark).is_some() {
        return;
    }
    let window = open(Page::ExportRules, cx);
    let rules = cx.update(|cx| cx.global::<PrefsWindow>().view.upgrade().expect("the page").read(cx).export_rules.clone());
    cx.update_window(window, |_, w, cx| crate::prefs_export_rules::open_dialog(rules, None, w, cx)).unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let field = vcx.debug_bounds("er-convention").expect("the convention");
    let painted = vcx.update(|window, _| window.painted_in_order());
    let starts = |words: &str| -> Vec<f32> {
        let start = |item: &PaintedItem| match item {
            PaintedItem::Text { text, bounds, .. } if text == words => Some(f32::from(bounds.left())),
            _ => None,
        };
        painted.iter().filter_map(start).collect()
    };
    let (value, convention) = (starts("Part"), starts("${name}"));
    assert!(!value.is_empty() && !convention.is_empty(), "{value:?} {convention:?}");
    assert!(convention.iter().all(|x| (x - value[0]).abs() < 0.6), "the convention starts at {convention:?}, the scope at {value:?}");
    vcx.simulate_click(field.center(), Modifiers::none());
    vcx.simulate_keystrokes("end");
    vcx.simulate_input("${");
    draw(cx, window);
    noshape_ui_test_support::assert_lies_over(&mut VisualTestContext::from_window(window, cx), "er-complete", "characters remaining");

    // The keys go on below what shows at first, and the list follows them.
    let last = noshape_model::export_rules::ExportElement::Part.variables().last().expect("a property").0;
    let whole = |cx: &mut TestAppContext| {
        let painted = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        painted.iter().any(|item| matches!(item, PaintedItem::Text { text, bounds, seen } if text == last && bounds.intersect(seen) == *bounds))
    };
    assert!(!whole(cx), "{last} shows before the keys go there");
    for _ in 0..noshape_model::export_rules::ExportElement::Part.variables().len() {
        cx.simulate_keystrokes(window, "down");
    }
    draw(cx, window);
    assert!(whole(cx), "the keys went to {last}, the list didn't");
}

/// So has every item of what Preferences opens: Edit shortcut and its dialogs.
#[gpui::test]
fn every_box_of_preferences_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    if !run_in_every_look(module_path!(), "every_box_of_preferences_dialogs_stands_on_the_scale", crate::theme::set_dark) {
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
    let rules = cx.update(|cx| cx.global::<PrefsWindow>().view.upgrade().expect("the page").read(cx).export_rules.clone());
    let dialogs: [(&str, Open); 3] = [
        ("Add export rule", Box::new(|window, cx| crate::prefs_export_rules::open_dialog(rules, None, window, cx))),
        ("Add material library", Box::new(|window, cx| crate::material_libraries::open(|_, _, _| {}, window, cx))),
        ("New environment profile", Box::new(|window, cx| EnvProfilePrefsView::create_dialog(profiles, window, cx))),
    ];
    for (name, open) in dialogs {
        cx.update_window(window, |_, w, cx| open(w, cx)).unwrap();
        draw(cx, window);
        assert!(cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap(), "{name} opened");
        ruler.measure(cx, window, name);
        ruler.measure_hovered(cx, window, &format!("{name}, hovered"), draw);
        assert!(cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap(), "{name} stays open under the pointer");
        cx.update_window(window, |_, w, cx| w.close_dialog(cx)).unwrap();
        draw(cx, window);
    }
    ruler.assert_on_scale();
}
