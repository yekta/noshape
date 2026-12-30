//! Export feel (live2 export-feel-1118, behaviours "dx (lead 11-18 ~02:38, feel)"): a part's Export with Options ›
//! Store file in a new tab puts "Export completed" / "<file name> was exported successfully." (no extension) in the
//! Notifications bell and keeps the file as a tab right after the Part Studio's. The window says it too, in a banner
//! (ruling EXPORT-DONE-BANNER).

use super::*;

/// The banner as the view shows it: whether it is red, its text and its button.
fn banner(cx: &mut TestAppContext, view: &gpui_kit::Entity<PartStudioView>) -> Option<(bool, String)> {
    cx.update(|cx| {
        let v = view.read(cx);
        let (status, msg) = v.message.clone()?;
        Some((status == noshape_model::display::FeatureStatus::Error, crate::doc_model::notice_text(&v.doc, msg, cx)))
    })
}

fn said(text: &str) -> Option<(bool, String)> {
    Some((false, text.to_string()))
}

/// A slow export says that it runs, and its result takes that banner's place: a green one with a button that shows the
/// file, gone by itself; a red one with the reason that stays. The next export takes the last one's result away.
#[gpui::test]
fn an_export_says_in_the_window_how_it_ended(cx: &mut TestAppContext) {
    use crate::export_store::{ExportJob, Exporting, Written, export_in_background};
    let (window, view) = part_studio_from(cx, "export banner", None);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let slow = cx.update(|cx| Exporting::start(&doc, "Plate", cx));
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    draw(cx, window);
    assert_eq!(banner(cx, &view), said("Plate is being prepared for export."));
    let done = format!("Plate.step was exported successfully. {}", crate::file_dialogs::show_in_folder_label());
    cx.update(|cx| slow.end("Plate.step", Ok(Written::at("/a/Plate.step")), cx));
    draw(cx, window);
    assert_eq!(banner(cx, &view), said(&done), "in the place of the blue one");
    assert!(view.read_with(cx, |v, _| v.toasts.messages().is_empty()), "nothing waits behind it");
    cx.executor().advance_clock(std::time::Duration::from_secs(11));
    draw(cx, window);
    assert_eq!(banner(cx, &view), None, "gone by itself");

    let dir = noshape_ui_test_support::test_dir("noshape-ps-export-banner");
    let tab = view.read_with(cx, |v, _| v.tab);
    let export = |cx: &mut TestAppContext, file: &str, error: Option<anyhow::Error>| {
        let job = ExportJob { name: "Plate".into(), file: "Plate.step".into(), options: 0, download: Some(dir.join(file)), running: None };
        let write = move |path: &std::path::Path| {
            if let Some(error) = error {
                return Err(error);
            }
            std::fs::write(path, "x")?;
            Ok(noshape_ops::export::Exported { file: path.to_path_buf(), open: Vec::new() })
        };
        cx.update(|cx| export_in_background(doc.clone(), tab, job, write, cx));
        cx.run_until_parked();
        draw(cx, window);
    };
    let disk_full = std::io::Error::from_raw_os_error(if cfg!(windows) { 112 } else { 28 });
    export(cx, "Lid.step", Some(disk_full.into()));
    let failed = Some((true, "Lid.step could not be exported: there isn't enough free disk space.".to_string()));
    assert_eq!(banner(cx, &view), failed);
    cx.executor().advance_clock(std::time::Duration::from_secs(60));
    draw(cx, window);
    assert_eq!(banner(cx, &view), failed, "stays until it is closed");
    // A writer that only says that it failed: the reason is looked up.
    export(cx, "gone/Lid.step", Some(anyhow::anyhow!("could not write STEP file")));
    assert_eq!(banner(cx, &view), Some((true, "Lid.step could not be exported: the folder no longer exists.".to_string())));
    export(cx, "Lid.step", Some(anyhow::anyhow!("The part has no faces")));
    assert_eq!(banner(cx, &view), Some((true, "Lid.step could not be exported: The part has no faces.".to_string())));
    export(cx, "Lid.step", None);
    assert_eq!(banner(cx, &view), said(&done.replace("Plate", "Lid")), "the name the user gave it");
}

#[gpui::test]
fn a_stored_export_says_so_and_rings_the_bell(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "export feel", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let s = noshape_ops::export::ExportSettings { format: noshape_ops::export::PartFormat::Stl, options: 2, ..Default::default() };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.run_part_export(s, "l2 exp - Part 1".into(), Vec::new(), w, cx))).unwrap();
    assert_eq!(banner(cx, &view), None, "a quick export says only its result");
    // Written off the UI thread: the bell's result comes when the file is done.
    wait_until(cx, window, |cx| cx.try_global::<crate::notifications::Notifications>().is_some_and(|n| !n.items.is_empty()));
    let bell: Vec<(String, String, bool)> = cx.update(|cx| cx.try_global::<crate::notifications::Notifications>().map(|n| n.items.iter().map(|i| (i.title.clone(), i.body.clone(), i.failed)).collect()).unwrap_or_default());
    assert!(bell.contains(&("Export completed".into(), "l2 exp - Part 1 was exported successfully.".into(), false)), "{bell:?}");
    draw(cx, window);
    assert_eq!(banner(cx, &view), said("l2 exp - Part 1.stl was exported successfully."), "only a tab holds it: no button");
    let (tabs, studio) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.doc.read(cx);
        // In the tab bar's order (the document's tab list is in the order tabs were made).
        let ordered = d.session.doc.ordered_tabs();
        (ordered.iter().map(|t| t.name.clone()).collect::<Vec<_>>(), ordered.iter().position(|t| t.id == v.tab))
    });
    let studio = studio.expect("the Part Studio's tab");
    assert_eq!(tabs.get(studio + 1).map(String::as_str), Some("l2 exp - Part 1.stl"), "{tabs:?}");
}
