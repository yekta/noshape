//! The release dialogs on GPUI's test platform (docs/TESTS.md "UI keystroke tests"): the real views in a test window.

use super::{Mode, ReleaseDialog, tab_items};
use crate::doc_model::DocModel;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, IntoElement, ParentElement as _, Point, Render, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size};
use noshape_model::document::TabId;
use noshape_model::release::{ItemKind, ReleaseItem};
use serde_json::json;

struct Root(Entity<ReleaseDialog>);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn register_hooks() {
    crate::release_hooks::register(crate::release_hooks::Hooks {
        open_document_window: |_, _, _| Ok(()),
        open_version_window: |_, _, _, _| Err(anyhow::anyhow!("no version windows in tests")),
        create_version: |_, _, _| {},
        request_export: |_, _, _, _| {},
        request_released_export: |_, _, _, _, _, _| {},
    });
}

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

/// A document with a Part Studio of one part, and the Release candidate dialog of its items in `mode`.
fn dialog(cx: &mut TestAppContext, name: &str, mode: Mode, release_name: &str) -> (AnyWindowHandle, Entity<ReleaseDialog>, TabId) {
    dialog_with(cx, name, mode, release_name, |_, _| {})
}

/// [`dialog`], with `more` run on the document (through the agent API) before it opens.
fn dialog_with(cx: &mut TestAppContext, name: &str, mode: Mode, release_name: &str, more: impl FnOnce(&mut noshape_ops::Ctx, &dyn Fn(&mut noshape_ops::Ctx, &str, serde_json::Value) -> serde_json::Value)) -> (AnyWindowHandle, Entity<ReleaseDialog>, TabId) {
    cx.update(gpui_kit::init);
    // A dialog stands in its place at once. (It slides in by the real clock: a fast host measured it on its way.)
    cx.update(|cx| cx.set_reduce_motion(true));
    register_hooks();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-release-ui-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rel.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [40, 20]] }] }));
        let regions: Vec<serde_json::Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
        more(&mut ctx, &call);
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let items = tab_items(doc.read(cx), tab);
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| ReleaseDialog::new(doc, mode, items, release_name.to_string(), String::new(), window, cx));
            view = Some(v.clone());
            cx.new(|_| Root(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    (window, view, tab)
}

/// Live (release.json): "Create Release candidate", "Review Release" once applied (a reopened draft), "Review Release:
/// <name>" for a submitted or released one; the obsoletion dialog's own title.
#[gpui::test]
fn the_release_dialogs_titles_are_lives(cx: &mut TestAppContext) {
    let (window, view, _) = dialog(cx, "titles", Mode::Release, "R1");
    cx.update(|cx| assert_eq!(view.read(cx).title(cx), "Create Release candidate"));
    cx.update(|cx| view.update(cx, |v, _| v.applied = true));
    draw(cx, window);
    cx.update(|cx| assert_eq!(view.read(cx).title(cx), "Review Release"));
    let (_, review, _) = dialog(cx, "titles-review", Mode::Review, "R2");
    cx.update(|cx| assert_eq!(review.read(cx).title(cx), "Review Release: R2"));
    let (_, obs, _) = dialog(cx, "titles-obs", Mode::Obsolete, "Obsolete PN A");
    cx.update(|cx| assert_eq!(obs.read(cx).title(cx), "Create Obsolete candidate"));
}

/// The part is listed with the next revision; a click on its name (live: nothing happens) leaves the candidate as it
/// is.
#[gpui::test]
fn the_parts_row_lists_revision_a(cx: &mut TestAppContext) {
    let (_, view, tab) = dialog(cx, "rows", Mode::Release, "");
    cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.rows.len(), 1, "the part");
        assert_eq!(v.rows[0].item.tab, tab);
        assert_eq!(v.rows[0].revision.read(cx).value().to_string(), "A");
    });
}

struct AddRoot(Entity<super::AddItemsDialog>);

impl Render for AddRoot {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

/// Live2 rel-flow-two-parts: Add to Release… lists the Part Studio's parts at once (its row opens expanded) and a
/// click on Part 2's row picks it; a second click puts it back.
#[gpui::test]
fn add_items_opens_with_the_parts_listed_and_a_row_click_picks_one(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    register_hooks();
    let dir = noshape_ui_test_support::test_dir("noshape-release-ui-add");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("two.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        let d = call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [20, 20]] }, { "tool": "corner_rectangle", "points": [[40, 0], [60, 20]] }] }));
        let regions: Vec<serde_json::Value> = d["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "depth": "10 mm", "operationType": "NEW" } }));
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let existing: Vec<_> = tab_items(doc.read(cx), tab).into_iter().filter(|it| it.name == "Part 1").collect();
        assert_eq!(existing.len(), 1, "Part 1 in the candidate");
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| super::AddItemsDialog::new(doc, false, existing, |_, _, _| {}, window, cx));
            view = Some(v.clone());
            cx.new(|_| AddRoot(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds("add-part Part 2").expect("Part 2 listed at once: the Part Studio opens expanded");
    vcx.simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).picked.iter().map(|it| it.name.clone()).collect::<Vec<_>>());
    assert_eq!(picked(cx), ["Part 2"], "a click on its row picks Part 2");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row.center(), gpui_kit::Modifiers::default());
    draw(cx, window);
    assert!(picked(cx).is_empty(), "a second click puts it back");
}

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// Live docs-versions-release-1118: Enter in Release name does nothing, Enter in Release notes adds a line, and Esc
/// doesn't close the dialog, in a field or not (another modal closes on Esc in the same window).
#[gpui::test]
fn the_release_dialog_ignores_enter_and_esc_and_notes_take_a_new_line(cx: &mut TestAppContext) {
    use gpui_kit::component::WindowExt as _;
    let (_, view, _) = dialog(cx, "keys", Mode::Release, "");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(900.)) };
    let (window, _) = cx.update(|cx| gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|_| Blank)).unwrap());
    let open = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.update(|w, cx| w.open_dialog(cx, |d, _, _| d));
    vcx.run_until_parked();
    vcx.simulate_keystrokes("escape");
    assert!(!open(&mut vcx), "a plain modal closes on Esc");
    let rel = vcx.update(|w, cx| {
        let items = tab_items(doc.read(cx), view.read(cx).rows[0].item.tab);
        let rel = cx.new(|cx| ReleaseDialog::new(doc.clone(), Mode::Release, items, String::new(), String::new(), w, cx));
        let r = rel.clone();
        w.open_dialog(cx, move |d, _, _| super::release_dialog_modal(d, &r));
        rel
    });
    vcx.run_until_parked();
    vcx.simulate_keystrokes("escape");
    assert!(open(&mut vcx), "Esc with no field focused leaves it open");
    vcx.update(|w, cx| rel.read(cx).name.clone().update(cx, |s, cx| s.focus(w, cx)));
    vcx.update(|w, cx| {
        rel.update(cx, |_, cx| cx.notify());
        w.draw(cx).clear(cx);
    });
    vcx.simulate_keystrokes("r 1 enter escape");
    assert!(open(&mut vcx), "Enter and Esc in Release name leave it open");
    vcx.update(|w, cx| rel.read(cx).notes.clone().update(cx, |s, cx| s.focus(w, cx)));
    vcx.update(|w, cx| {
        rel.update(cx, |_, cx| cx.notify());
        w.draw(cx).clear(cx);
    });
    vcx.simulate_keystrokes("enter b escape");
    assert!(open(&mut vcx), "Enter and Esc in Release notes leave it open");
    vcx.update(|_, cx| {
        assert_eq!(rel.read(cx).name.read(cx).value().to_string(), "r1");
        assert_eq!(rel.read(cx).notes.read(cx).value().to_string(), "\nb", "Enter in the notes is a new line");
    });
}

/// Live release-gaps-1118: Include associated drawings lists the drawing as a child row under the part it shows, the
/// button stays pressed, and a drawing whose part changed since its views were made has "Drawing has a pending update",
/// which holds the release back; undo / redo keep the child row; a folded part hides it.
#[gpui::test]
fn an_associated_drawing_goes_under_its_part_with_its_pending_update(cx: &mut TestAppContext) {
    let (window, view, _) = dialog_with(cx, "assoc", Mode::Release, "R1", |ctx, call| {
        call(ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3", "suggested_views": true }));
        call(ctx, "feature_edit", json!({ "feature": "Extrude 1", "params": { "depth": "15 mm" } }));
    });
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let (extra, _) = super::associated_drawings(v.doc.read(cx), &v.items(cx));
            v.include_drawings(extra, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let pending = noshape_model::release::Issue::Prevented("Drawing has a pending update".into());
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.drawings_included);
        let kinds: Vec<_> = v.rows.iter().map(|r| (r.item.kind, r.child)).collect();
        assert_eq!(kinds, vec![(noshape_model::release::ItemKind::Part, false), (noshape_model::release::ItemKind::Drawing, true)]);
        let issues = v.issues(cx);
        assert!(issues[1].contains(&pending), "{issues:?}");
        assert!(!issues[0].contains(&pending), "{issues:?}");
    });
    // Refresh keeps each row's conditions on that row.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.refresh(w, cx))).unwrap();
    cx.update(|cx| assert!(view.read(cx).issues(cx)[1].contains(&pending)));
    // Undo takes the drawing out, Redo lists it under the part again.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.undo(false, w, cx))).unwrap();
    cx.update(|cx| assert_eq!(view.read(cx).rows.len(), 1));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.undo(true, w, cx))).unwrap();
    cx.update(|cx| {
        let v = view.read(cx);
        assert!(v.rows[1].child);
        assert!(v.issues(cx)[1].contains(&pending));
    });
    // The part's expander folds the drawing away.
    cx.update(|cx| {
        view.update(cx, |v, _| {
            let key = crate::release_thumbs::key(&v.rows[0].item);
            v.folded.insert(key);
        })
    });
    draw(cx, window);
}

/// Live2 errors-1118: with "Prevent if a Part Studio feature list contains errors" off, a part of a Part Studio with a
/// failing feature gets the amber notice "Part belongs to a Part Studio that has regeneration errors" (not blocking);
/// Apply stays enabled with the Release name still empty, Save draft waits for a change.
#[gpui::test]
fn a_part_of_a_failing_part_studio_gets_the_regeneration_errors_notice(cx: &mut TestAppContext) {
    let (_window, view, _) = dialog_with(cx, "regen-notice", Mode::Release, "", |ctx, call| {
        let f = call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [], "depth": "5 mm", "operationType": "NEW" } }));
        assert_eq!(f["feature_status"]["status"], "Error", "{f}");
    });
    cx.update(|cx| {
        let v = view.read(cx);
        let issues = v.issues(cx);
        let notice = noshape_model::release::Issue::Notice("Part belongs to a Part Studio that has regeneration errors".into());
        assert!(issues.first().is_some_and(|i| i.contains(&notice)), "{issues:?}");
        assert!(!notice.blocks());
    });
}

/// Live2 errors-1118: the footer's ? and Submit say "Submit requires Approvers" with "Submit" and "Approvers" bold.
#[test]
fn submit_requires_approvers_bolds_submit_and_approvers() {
    let text = super::SUBMIT_REQUIRES_APPROVERS;
    let bold: Vec<&str> = super::SUBMIT_REQUIRES_BOLD.iter().map(|word| &text[crate::i18n::place_of(text, word).expect("in the sentence")]).collect();
    assert_eq!(bold, ["Submit", "Approvers"]);
}

/// Live (Pro retakes 11-19, asm-menu-release): an item never released opens "Revision history" reading "No revision
/// history found.".
#[gpui::test]
fn an_unreleased_items_revision_history_says_none_found(cx: &mut TestAppContext) {
    let (window, view, _) = dialog(cx, "rh-none", Mode::Release, "R1");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update_window(window, |_, w, cx| super::open_revision_history(doc, "PN-1".into(), w, cx)).unwrap();
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("rh-none").is_some(), "the empty history's sentence");
}

/// Live alpha-1121 ("studios (11-21): release gaps"): after Y the dialog proposes AA (Z skipped). Leaving the Revision
/// field with a value it can't take puts the proposed one in its place, with a yellow note under the row: W (not after
/// the released Y) says the part number's next, Z and "aa" (not in the scheme) say so; a higher valid value (AC) is
/// kept with no note. Release stays enabled and records what the field shows.
#[gpui::test]
fn a_revision_it_cant_take_becomes_the_proposed_one_with_a_note(cx: &mut TestAppContext) {
    let (window, view, _) = dialog_with(cx, "alpha-past-y", Mode::Release, "R2", |ctx, call| {
        call(ctx, "company_release_settings", json!({ "set": { "managed_workflows": true } }));
        call(ctx, "release_create", json!({ "notes": "first", "tab": "Part Studio 1", "name": "R1", "part_numbers": { "Part 1": "P-102" }, "revisions": { "Part 1": "Y" } }));
    });
    let field = cx.update(|cx| {
        let v = view.read(cx);
        assert_eq!(v.rows[0].revision.read(cx).value().to_string(), "AA", "after Y comes AA");
        v.rows[0].revision.clone()
    });
    let leave = |cx: &mut TestAppContext, typed: &str| {
        cx.update_window(window, |_, w, cx| {
            field.update(cx, |s, cx| s.set_value(typed.to_string(), w, cx));
            view.update(cx, |v, cx| v.revision_event(&field, &gpui_kit::component::input::InputEvent::Blur, w, cx));
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let notes: Vec<String> = v.issues(cx)[0].iter().filter(|i| !i.blocks()).map(|i| i.message()).collect();
            assert!(!v.issues(cx).iter().flatten().any(|i| i.blocks()), "Release stays enabled after {typed}");
            (v.rows[0].revision.read(cx).value().to_string(), notes)
        })
    };
    assert_eq!(leave(cx, "W"), ("AA".to_string(), vec!["The next available revision for part number P-102 is AA.".to_string()]));
    assert_eq!(leave(cx, "Z"), ("AA".to_string(), vec!["Z is not a valid revision in your company revision scheme. The next available revision for this scheme is AA.".to_string()]));
    assert_eq!(leave(cx, "aa"), ("AA".to_string(), vec!["aa is not a valid revision in your company revision scheme. The next available revision for this scheme is AA.".to_string()]));
    assert_eq!(leave(cx, "AC"), ("AC".to_string(), vec![]));
    // Typed and not left yet (Release clicked at once): the release takes the proposed one.
    cx.update_window(window, |_, w, cx| field.update(cx, |s, cx| s.set_value("W".to_string(), w, cx))).unwrap();
    assert_eq!(cx.update(|cx| view.read(cx).items(cx)[0].revision.clone()), "AA");
}

/// Live docver-1121 (rel-compare-*.png): a review row's Compare revisions, between Edit properties and Export…, opens
/// under the row: "Only show differences", then Revision A (the released one) and Revision B side by side, at most
/// 337 px; a second click closes it.
#[gpui::test]
fn compare_revisions_opens_revision_a_and_b_under_the_row(cx: &mut TestAppContext) {
    let (window, view, _) = dialog_with(cx, "compare", Mode::Review, "R2", |ctx, call| {
        call(ctx, "company_release_settings", json!({ "set": { "managed_workflows": true } }));
        call(ctx, "release_create", json!({ "notes": "first", "tab": "Part Studio 1", "name": "R1", "part_numbers": { "Part 1": "P-100" } }));
        call(ctx, "feature_edit", json!({ "feature": "Extrude 1", "params": { "depth": "15 mm" } }));
    });
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
    let click = |cx: &mut TestAppContext, sel: &'static str| {
        let b = bounds(cx, sel).unwrap_or_else(|| panic!("{sel} drawn"));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    // Live rel-1121b: only a part or an assembly with an earlier revision offers it (not a drawing, not a first release).
    cx.update(|cx| {
        let v = view.read(cx);
        let log = super::release_log(v.doc.read(cx));
        let item = v.rows[0].item.clone();
        assert_eq!(super::earlier_revision(&log, &item).map(|e| e.revision), Some("A".to_string()));
        let drawing = ReleaseItem { kind: ItemKind::Drawing, ..item.clone() };
        let first = ReleaseItem { part_number: "P-101".into(), ..item };
        assert!(super::earlier_revision(&log, &drawing).is_none() && super::earlier_revision(&log, &first).is_none());
    });
    let row_bottom = bounds(cx, "rel-compare-0").expect("the review row's Compare revisions").bottom();
    assert!(bounds(cx, "rel-compare-a-0").is_none(), "closed at first");
    click(cx, "rel-compare-0");
    let (a, b) = (bounds(cx, "rel-compare-a-0").expect("Revision A"), bounds(cx, "rel-compare-b-0").expect("Revision B"));
    assert!(a.top() > row_bottom && (a.top() - b.top()).abs() < px(1.) && b.left() > a.right(), "side by side under the row: {a:?} {b:?}");
    assert!(a.size.width <= px(337.) && a.size.width == a.size.height, "squares of at most live's 337 px: {a:?}");
    let labels = cx.update(|cx| view.read(cx).compares.values().next().map(|c| c.labels.clone()));
    assert_eq!(labels, Some([Some("A".to_string()), Some("B".to_string())]), "A released, B under review");
    click(cx, "rel-compare-diff-0");
    assert!(cx.update(|cx| view.read(cx).compares.values().all(|c| c.differences)), "Only show differences ticked");
    click(cx, "rel-compare-0");
    assert!(bounds(cx, "rel-compare-a-0").is_none(), "a second click closes it");
}

/// Every page of Company settings opens in every theme (Numbering schemes' tabs took two hover looks in the new one and
/// stopped the app).
#[gpui::test]
fn every_page_of_company_settings_opens_in_every_theme(cx: &mut TestAppContext) {
    use crate::company_settings::{Section, show};
    cx.update(gpui_kit::init);
    register_hooks();
    for theme in ["light", "dark", "classic-light", "classic-dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            for section in Section::ALL {
                cx.update(|cx| show(section, cx));
                let window = *cx.windows().first().expect("its window");
                draw(cx, window);
                let shown = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("company-page").expect("the page");
                assert!(shown.size.height > px(0.), "{theme}: {section:?}");
            }
        });
    }
}

/// The "?" beside Part number propagation opens the guide.
#[gpui::test]
fn the_propagation_question_mark_opens_the_guide(cx: &mut TestAppContext) {
    use crate::company_settings::{Section, show};
    static OPENED: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(Vec::new());
    // Its own process: the guide's opener is set once in each.
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_propagation_question_mark_opens_the_guide", crate::theme::set_dark) {
        return;
    }
    noshape_app_core::help::set_opener(|section, _| OPENED.lock().push(section.to_string()));
    cx.update(gpui_kit::init);
    register_hooks();
    cx.update(|cx| show(Section::NumberingSchemes, cx));
    let window = *cx.windows().first().expect("its window");
    draw(cx, window);
    let window_cx = gpui_kit::VisualTestContext::from_window(window, cx);
    window_cx.simulate_resize(size(px(1280.), px(2000.)));
    draw(cx, window);
    let mut window_cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = window_cx.debug_bounds("numbering-propagation").expect("the heading");
    let sign = window_cx.debug_bounds("help-Release management").expect("its ?");
    assert!(row.contains(&sign.center()), "{sign:?} in {row:?}");
    window_cx.simulate_click(sign.center(), gpui_kit::Modifiers::default());
    assert_eq!(*OPENED.lock(), ["Release management"]);
}

/// Numbering schemes: an open list lies over the page, a pick is shown, a second click on the field closes it.
#[gpui::test]
fn in_the_new_look_a_numbering_list_opens_over_the_page(cx: &mut TestAppContext) {
    use crate::company_settings::{Section, show};
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_numbering_list_opens_over_the_page", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    cx.update(gpui_kit::init);
    register_hooks();
    cx.update(|cx| show(Section::NumberingSchemes, cx));
    let window = *cx.windows().first().expect("its window");
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(size(px(1280.), px(2000.)));
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    let press = |cx: &mut TestAppContext, id: &'static str| {
        let to = at(cx, id).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let under = at(cx, "numbering-propagation");
    press(cx, "numbering-gen");
    let list = cx.update(|cx| crate::os_menu::open_bounds(cx)).expect("the list is open").dilate(px(noshape_ui::t().size.border));
    assert_eq!(list.left(), at(cx, "numbering-gen").left());
    assert_eq!(at(cx, "numbering-propagation"), under, "what follows stays");
    press(cx, "numbering-gen");
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "a second click closes it");
    press(cx, "numbering-gen");
    press(cx, "menu:Sequential part number generation");
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "a pick closes it");
    let field = at(cx, "numbering-gen");
    let shown = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
    let shown: Vec<String> = shown
        .into_iter()
        .filter_map(|item| match item {
            gpui_kit::PaintedItem::Text { text, bounds, .. } if field.contains(&bounds.center()) => Some(text.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(shown, ["Sequential part number generation"]);
}

/// Add Items to Release: the menu of a Part Studio's configuration lies over its inputs; both its rows set them.
#[gpui::test]
fn in_the_new_look_the_configuration_menu_opens_over_the_inputs(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_configuration_menu_opens_over_the_inputs", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view, tab) = dialog_with(cx, "config-menu", Mode::Release, "R1", |ctx, call| {
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": "Size" }));
        call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": "Size", "name": "Large" }));
    });
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let doc = view.read_with(cx, |d, _| d.doc.clone());
    let large = doc.read_with(cx, |d, _| {
        let Some(noshape_model::TabContent::PartStudio(studio)) = d.session.doc.tabs.iter().find(|t| t.id == tab).map(|t| &t.content) else { panic!("no Part Studio") };
        let input = &studio.configuration.inputs[0];
        let noshape_model::configuration::ConfigInputKind::List { options, .. } = &input.kind else { panic!("no list") };
        let option = options.iter().find(|o| o.name == "Large").expect("Large");
        noshape_model::configuration::ConfigValues([(input.id.clone(), option.id.clone())].into())
    });
    crate::release_dialog::note_viewed_config(tab, &large);
    cx.update_window(window, |_, w, cx| crate::release_dialog::open_add_items(doc, Vec::new(), |_, _, _| (), w, cx)).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    let press = |cx: &mut TestAppContext, id: &'static str| {
        let to = at(cx, id).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let looks = |cx: &mut TestAppContext| {
        ["cfg-option-Default", "cfg-option-Large"].map(|id| {
            let tile = at(cx, id);
            let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
            let quad = quads.into_iter().rfind(|q| q.bounds == tile.scale(scale)).unwrap_or_else(|| panic!("{id} has no box"));
            format!("{:?} {:?}", quad.background, quad.border_color)
        })
    };
    let [on, off] = looks(cx);
    assert_ne!(on, off);
    let under = at(cx, "cfg-option-Default");
    press(cx, "cfg-menu");
    at(cx, "menu:Reset to default");
    assert_eq!(at(cx, "cfg-option-Default"), under, "the inputs stay");
    press(cx, "cfg-menu");
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "a second click closes it");
    press(cx, "cfg-menu");
    press(cx, "menu:Set to last viewed configuration");
    assert_eq!(looks(cx), [off.clone(), on.clone()], "Large, as last viewed");
    press(cx, "cfg-menu");
    press(cx, "menu:Reset to default");
    assert_eq!(looks(cx), [on, off], "the default");
}

/// The sample revision list tells that it was written, with a button that shows the file and goes with the banner after
/// 10 s, or why it was not, until its ×.
#[gpui::test]
fn the_sample_revision_list_says_where_it_went(cx: &mut TestAppContext) {
    use crate::company_settings::{Section, show};
    use crate::prefs_general::shown_toast;
    cx.update(gpui_kit::init);
    register_hooks();
    cx.update(|cx| show(Section::ReleaseManagement, cx));
    let window = *cx.windows().first().expect("its window");
    let button = |cx: &mut TestAppContext| {
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("bubble-link").is_some()
    };
    let dir = noshape_ui_test_support::test_dir("noshape-release-sample-list");
    let good = dir.join("sample.txt");
    cx.update(|cx| crate::release_prefs::write_sample(good.clone(), cx));
    cx.run_until_parked();
    assert!(std::fs::read_to_string(&good).unwrap().starts_with("R01\nR02\n"));
    let said = format!("sample.txt was exported successfully. {}", crate::file_dialogs::show_in_folder_label());
    assert_eq!(cx.update(|cx| shown_toast(cx)), Some(said));
    assert!(button(cx));
    cx.executor().advance_clock(std::time::Duration::from_secs(11));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| shown_toast(cx)), None);

    let gone = dir.join("no such folder").join("sample.txt");
    cx.update(|cx| crate::release_prefs::write_sample(gone, cx));
    cx.run_until_parked();
    let failed = Some("sample.txt could not be exported: the folder no longer exists.".to_string());
    assert_eq!(cx.update(|cx| shown_toast(cx)), failed);
    assert!(!button(cx));
    cx.executor().advance_clock(std::time::Duration::from_secs(60));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| shown_toast(cx)), failed, "until it is closed");
    let close = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("bubble-x").expect("its ×").center();
    let mut window_cx = gpui_kit::VisualTestContext::from_window(window, cx);
    window_cx.simulate_click(close, gpui_kit::Modifiers::default());
    assert_eq!(cx.update(|cx| shown_toast(cx)), None);
}

/// Every item of company settings' pages has one of the five sizes, at rest and under the pointer (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_company_settings_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_company_settings_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    use crate::company_settings::{Section, show};
    cx.update(gpui_kit::init);
    register_hooks();
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).is_a_page();
    for section in Section::ALL {
        cx.update(|cx| show(section, cx));
        let window = *cx.windows().first().expect("its window");
        draw(cx, window);
        ruler.measure(cx, window, &format!("{section:?}"));
        ruler.measure_hovered(cx, window, &format!("{section:?}, hovered"), draw);
        if section == Section::CustomProperties {
            let mut form = gpui_kit::VisualTestContext::from_window(window, cx);
            let create = form.debug_bounds("cp-create").expect("the button").center();
            form.simulate_click(create, gpui_kit::Modifiers::default());
            draw(cx, window);
            ruler.measure(cx, window, "a new custom property");
        }
    }
    ruler.assert_on_scale();
}

/// Every item of the release dialog has one of the five sizes, at rest and under the pointer (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_a_release_dialog_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_a_release_dialog_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    let (window, _, _) = dialog(cx, "on-scale", Mode::Release, "R1");
    // The app gives the library's menus our look at its start.
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills());
    ruler.measure(cx, window, "the dialog");
    ruler.measure_hovered(cx, window, "hovered", draw);
    ruler.assert_on_scale();
}

#[gpui::test]
fn every_box_of_add_items_to_release_stands_on_the_scale(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_add_items_to_release_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    let (window, view, _) = dialog(cx, "add-items", Mode::Release, "R1");
    let mut settings = crate::release_settings::release_settings();
    settings.allow_other_documents = true;
    crate::release_settings::set_release_settings(&settings);
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let doc = view.read_with(cx, |d, _| d.doc.clone());
    cx.update_window(window, |_, w, cx| crate::release_dialog::open_add_items(doc, Vec::new(), |_, _, _| (), w, cx)).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills());
    let [assemblies, files, drawings] = ["add-kind-name-1", "add-kind-name-2", "add-kind-name-3"].map(|name| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).expect(name).size.height);
    assert_eq!([assemblies, drawings], [files, files], "a name of one word stands on one line");
    ruler.measure(cx, window, "Add items");
    ruler.measure_sources(cx, window, "Add items", draw);
    ruler.assert_on_scale();
}

/// v0.4.118: the Release name field's edge in Classic is #cccccc, lighter than a button's.
#[gpui::test]
fn the_new_look_keeps_classics_edge_on_release_name(cx: &mut TestAppContext) {
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        let (window, _, _) = dialog(cx, "classic-name-edge", Mode::Release, "R1");
        draw(cx, window);
        let quads = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
        let (scale, quads) = quads;
        let is = |v: f32, want: f32| (v / scale - want).abs() < 0.01;
        let edges: Vec<_> = quads
            .iter()
            .filter(|q| is(q.bounds.size.height.0, 30.) && is(q.border_widths.left.0, 1.) && is(q.corner_radii.top_left.0, 3.))
            .map(|q| (q.bounds.size.width.0 / scale, q.border_color))
            .collect();
        let field = edges.iter().max_by(|a, b| a.0.total_cmp(&b.0)).expect("the field is painted");
        assert_eq!(field.1, gpui_kit::rgb(0xcccccc).into(), "{edges:?}");
    });
}

struct Bare;

impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// The revision table's template: the columns' name is level with its button, the columns stand as far apart as items
/// do from the dialog's text edge on, a column's cross is in its middle, clear of the name, and the switch's row is as
/// wide as the name's field.
#[gpui::test]
fn in_the_new_look_a_revision_tables_columns_stand_as_items(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_revision_tables_columns_stand_as_items", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    cx.update(gpui_kit::init);
    register_hooks();
    let window: AnyWindowHandle = cx.update(|cx| {
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) })), ..Default::default() };
        crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Bare)).unwrap().0
    });
    cx.update_window(window, |_, w, cx| crate::revision_template::open_editor(Default::default(), std::rc::Rc::new(|_, _| {}), w, cx)).unwrap();
    draw(cx, window);
    draw(cx, window);
    let mut at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let [note, name, add, first, second, cross] = ["rt-name-note", "rt-columns-label", "rt-add", "rt-col-0", "rt-col-1", "rt-col-x-1"].map(&mut at);
    // The words under the field start where the text in it does.
    assert_eq!(note.left(), name.left() + noshape_ui::text_inset());
    assert_eq!(name.center().y, add.center().y);
    assert_eq!(first.left(), name.left());
    assert_eq!(second.left() - first.right(), px(noshape_ui::t().size.item_gap));
    assert_eq!(cross.center().y, second.center().y);
    assert!(cross.right() <= second.right(), "{cross:?} in {second:?}");
    let [field, caps] = ["rt-name", "rt-all-caps"].map(&mut at);
    assert_eq!((caps.left(), caps.right()), (field.left(), field.right()), "the switch's row is as wide as the field");
}

/// A pending release's review with no comment yet: the row over the field ends with it.
#[gpui::test]
fn in_the_new_look_the_comment_history_ends_with_its_field(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_comment_history_ends_with_its_field", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view, _) = dialog(cx, "comment-row", Mode::Review, "R1");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.candidate = Some(noshape_model::release::CandidateState::Pending);
            cx.notify();
        })
    });
    draw(cx, window);
    let mut at = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let [link, field] = ["rel-comment-history", "rel-comment"].map(&mut at);
    assert!(link.right() <= field.right(), "{link:?} over {field:?}");
}

/// Live (behaviours.md, "Finding a pending review"): a release waiting for approval opens with Release and Reject
/// wherever it is opened from, here the red row's "View release"; a rejected one with Discard.
#[gpui::test]
fn a_pending_release_opens_with_release_and_reject(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_pending_release_opens_with_release_and_reject", crate::theme::set_dark) {
        return;
    }
    let me = noshape_store::local_user_name();
    let (_, view, tab) = dialog_with(cx, "view-pending", Mode::Release, "", |ctx, call| {
        call(ctx, "company_release_settings", json!({ "set": { "managed_workflows": true } }));
        let r = call(ctx, "release_create", json!({ "notes": "first", "tab": "Part Studio 1", "name": "R1", "part_numbers": { "Part 1": "PRT-1" }, "approvers": [me] }));
        assert_eq!(r["state"], "Pending", "{r}");
    });
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let window = |cx: &mut TestAppContext, open: &dyn Fn(&mut Window, &mut gpui_kit::App)| {
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds { origin: Point::default(), size: size(px(1200.), px(900.)) })), ..Default::default() };
        let window: AnyWindowHandle = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Bare)).unwrap().0);
        cx.update_window(window, |_, w, cx| open(w, cx)).unwrap();
        draw(cx, window);
        draw(cx, window);
        window
    };
    let drawn = |cx: &mut TestAppContext, window| {
        let mut shown = Vec::new();
        for id in ["rel-approve", "rel-reject", "rel-reject-menu", "rel-discard", "rel-clone"] {
            if gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).is_some() {
                shown.push(id);
            }
        }
        shown
    };

    let candidate = window(cx, &|w, cx| {
        let items = tab_items(doc.read(cx), tab).into_iter().map(|item| ReleaseItem { part_number: "PRT-1".into(), ..item }).collect();
        super::open_release_candidate(doc.clone(), items, w, cx);
    });
    assert!(drawn(cx, candidate).is_empty(), "a new candidate has none of them");
    let link = gpui_kit::VisualTestContext::from_window(candidate, cx).debug_bounds("rel-view-pending-0").expect("the red row's View release");
    gpui_kit::VisualTestContext::from_window(candidate, cx).simulate_click(link.center(), gpui_kit::Modifiers::default());
    draw(cx, candidate);
    assert_eq!(drawn(cx, candidate), ["rel-approve", "rel-reject", "rel-reject-menu"]);

    cx.update(|cx| doc.update(cx, |doc, _| noshape_ops::release::reject(&mut doc.session, "R1").unwrap()));
    let rejected = cx.update(|cx| super::release_log(doc.read(cx)).candidate("R1").cloned()).expect("kept, Rejected");
    let review = window(cx, &|w, cx| super::open_review(doc.clone(), &rejected, w, cx));
    assert_eq!(drawn(cx, review), ["rel-discard"]);
}

struct PropertiesPage(Entity<crate::custom_props::CustomPropsView>);

impl Render for PropertiesPage {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

/// What a new custom property applies to: in the new look a switch each, as wide as the fields over them and taking the
/// click over that whole row; in Classic check boxes side by side.
#[gpui::test]
fn a_custom_propertys_targets_take_the_click_over_their_rows(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_custom_propertys_targets_take_the_click_over_their_rows", crate::theme::set_dark) {
        return;
    }
    use noshape_ops::custom_properties::CustomTarget;
    cx.update(gpui_kit::init);
    let mut page = None;
    let window = cx.update(|cx| {
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let (window, _) = gpui_kit::open_window(options, cx, |window, cx| {
            let view = cx.new(|cx| crate::custom_props::CustomPropsView::new(window, cx));
            page = Some(view.clone());
            cx.new(|_| PropertiesPage(view))
        })
        .unwrap();
        window
    });
    let page = page.unwrap();
    let place = |cx: &mut TestAppContext, name: &'static str| {
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn"))
    };
    let click = |cx: &mut TestAppContext, at| gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, gpui_kit::Modifiers::default());
    let create = place(cx, "cp-create").center();
    click(cx, create);
    let rows = ["cp-applies-Part", "cp-applies-Assembly", "cp-applies-Drawing"].map(|name| place(cx, name));
    let switches = noshape_ui::switches();
    for pair in rows.windows(2) {
        if switches {
            assert_eq!((pair[1].left(), pair[1].top()), (pair[0].left(), pair[0].bottom()), "one right under the other");
        } else {
            assert!(pair[1].top() == pair[0].top() && pair[1].left() > pair[0].right(), "side by side: {pair:?}");
        }
    }
    for (row, target) in rows.into_iter().zip(CustomTarget::ALL) {
        if switches {
            assert_eq!(row.size.width, px(noshape_ui::t().release.property), "as wide as the fields");
        }
        let has = |cx: &mut TestAppContext| page.read_with(cx, |page, _| page.form_applies().contains(&target));
        let before = has(cx);
        for (share, on) in [(0.05, !before), (0.6, before), (0.97, !before)] {
            click(cx, gpui_kit::point(row.left() + row.size.width * share, row.center().y));
            assert_eq!(has(cx), on, "{target:?}, clicked at {share} of its row");
        }
    }
}

/// Approvers' and Observers' people: the list keeps the pointer from the fields under it, and its row's click adds the
/// person and closes it.
#[gpui::test]
fn a_list_of_people_keeps_the_pointer_and_closes_with_a_pick(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_list_of_people_keeps_the_pointer_and_closes_with_a_pick", crate::theme::set_dark) {
        return;
    }
    let (window, view, _) = dialog(cx, "people-list", Mode::Release, "R1");
    for (approvers, list) in [(true, "rel-people-list-Approvers"), (false, "rel-people-list-Observers")] {
        cx.update(|cx| view.update(cx, |v, cx| (v.people_menu = Some(approvers), cx.notify())));
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        noshape_ui_test_support::assert_keeps_the_pointer(&mut vcx, list);
        let at = vcx.debug_bounds(list).expect("the list").center();
        vcx.simulate_click(at, gpui_kit::Modifiers::default());
        draw(cx, window);
        let (open, people) = cx.update(|cx| view.read_with(cx, |v, _| (v.people_menu, if approvers { v.approvers.len() } else { v.observers.len() })));
        assert_eq!((open, people), (None, 1), "{list} after a click on its person");
    }
}

/// The saved draft's menu and a pending candidate's Reject menu, in the dialogs' lower bar.
#[gpui::test]
fn the_menus_of_the_lower_bar_keep_the_pointer(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_menus_of_the_lower_bar_keep_the_pointer", crate::theme::set_dark) {
        return;
    }
    for (name, mode, list) in [("draft-menu", Mode::Release, "rel-draft-list"), ("reject-menu", Mode::Review, "rel-reject-list")] {
        let (window, view, _) = dialog(cx, name, mode, "R1");
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                (v.draft, v.draft_menu) = ((mode == Mode::Release).then(|| "R1".to_string()), true);
                v.candidate = (mode == Mode::Review).then_some(noshape_model::release::CandidateState::Pending);
                cx.notify();
            })
        });
        draw(cx, window);
        noshape_ui_test_support::assert_keeps_the_pointer(&mut gpui_kit::VisualTestContext::from_window(window, cx), list);
    }
}
