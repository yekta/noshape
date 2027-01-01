//! Each feature that cuts a piece off a face puts the face's name one level deeper. A document that refers to a face
//! cut so by many features opens, edits and keeps its history like any other (past some 57 it never opened again).

use noshape_model::configuration::ConfigValues;
use noshape_model::document::TabContent;
use noshape_model::regen::{RegenOptions, Regenerator, persist};
use noshape_ops::Ctx;
use noshape_ops::registry;
use noshape_ops::session::Session;
use serde_json::{Value, json};
use std::path::Path;

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

const BOSSES: usize = 66;

/// A plate with [`BOSSES`] hollow bosses, each an extrude of its own that cuts the disc inside it off the plate's top
/// face, and a sketch on that face.
fn plate_with_bosses(path: &Path) {
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path }));
    let sketch = |ctx: &mut Ctx, shapes: &[(&str, Value)]| {
        let sk = call(ctx, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
        for (tool, points) in shapes {
            call(ctx, "sketch_draw", json!({ "sketch": sk, "tool": tool, "points": points }));
        }
        call(ctx, "sketch_get", json!({ "sketch": sk }))["regions"].as_array().unwrap().clone()
    };
    let plate = sketch(&mut ctx, &[("corner_rectangle", json!([[0, 0], [120, 70]]))]);
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [plate[0]["id"]], "depth": "3 mm" } }));
    let circles: Vec<(&str, Value)> = (0..BOSSES).map(|n| ((n % 11 * 10 + 10) as f64, (n / 11 * 10 + 10) as f64)).flat_map(|(x, y)| [3.0, 1.5].map(|r| ("circle", json!([[x, y], [x + r, y]])))).collect();
    let rings: Vec<Value> = sketch(&mut ctx, &circles).iter().filter(|r| r["holes"] == 1).map(|r| r["id"].clone()).collect();
    assert_eq!(rings.len(), BOSSES);
    for ring in rings {
        let f = call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [ring], "depth": "6 mm", "operationType": "ADD" } }));
        assert_eq!(f["feature_status"]["status"], "Ok", "{f}");
    }
    let top = plate_top(&mut ctx);
    let on_top = call(&mut ctx, "sketch_create", json!({ "plane": top, "name": "On the plate" }))["sketch"].clone();
    call(&mut ctx, "sketch_draw", json!({ "sketch": on_top, "tool": "circle", "points": [[5, 5], [6, 5]] }));
}

fn plate_top(ctx: &mut Ctx) -> Value {
    let faces = call(ctx, "query_entities", json!({ "kind": "faces", "normal": [0, 0, 1], "limit": 1000 }))["faces"].as_array().unwrap().clone();
    let area = |f: &Value| f["area"].as_f64().unwrap();
    faces.into_iter().max_by(|a, b| area(a).total_cmp(&area(b))).unwrap()["id"].clone()
}

/// The features' names with how each does; none failed.
fn features(ctx: &mut Ctx, doc: &Path) -> Vec<String> {
    let l = call(ctx, "feature_list", json!({ "doc": doc }));
    assert_eq!(l["failed"], json!([]), "{l}");
    l["features"].as_array().unwrap().iter().map(|f| format!("{} {}", f["name"].as_str().unwrap(), f["status"])).collect()
}

#[test]
fn a_document_opens_however_many_features_cut_a_face_it_names() {
    let dir = std::env::temp_dir().join(format!("noshape-deep-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plate.noshape");
    plate_with_bosses(&path);

    let mut app = Ctx::new();
    let ctx = &mut app;
    let made = features(ctx, &path);
    assert_eq!((made.len(), made.last().unwrap().contains("On the plate")), (BOSSES + 4, true), "{made:?}");

    // Kept results hold the names too.
    let s = Session::open(&path).unwrap();
    let (tab, ps) = s.doc.tabs.iter().find_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some((t.id, ps)) } else { None }).unwrap();
    let saved = String::from_utf8(s.doc.tab_blob(tab).unwrap()).unwrap();
    assert!(saved.contains("\"Nodes\""), "the face's name isn't deep: too few pieces cut off it to show anything");
    let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), &s.doc.settings.units, &RegenOptions::default());
    let kept = persist::encode(&r.context).expect("kept");
    let back = persist::decode(&kept).expect("read back");
    let (bodies, again) = (r.context.bodies.untracked(), back.bodies.untracked());
    assert_eq!((bodies.len(), again.len()), (1, 1));
    for (a, b) in bodies.iter().zip(again) {
        assert!((&a.id, &a.name, &a.faces, &a.edges, &a.vertices) == (&b.id, &b.name, &b.faces, &b.edges, &b.vertices), "a name isn't as it was kept");
        let (kept, read) = (a.shape.volume().unwrap(), b.shape.volume().unwrap());
        assert!((kept - read).abs() <= 1e-12 * kept, "{kept} vs {read}");
    }
    drop(s);

    // Edited, undone, a version, each read by another session.
    call(ctx, "history_create_version", json!({ "doc": path, "name": "V1" }));
    call(ctx, "feature_rename", json!({ "doc": path, "feature": "Extrude 1", "name": "Plate" }));
    let renamed = features(&mut Ctx::new(), &path);
    assert!(renamed[1].starts_with("Plate "), "{renamed:?}");
    call(ctx, "history_undo", json!({ "doc": path }));
    assert_eq!(features(&mut Ctx::new(), &path), made);
    call(ctx, "history_redo", json!({ "doc": path }));
    call(ctx, "history_view", json!({ "doc": path, "to": "V1" }));
    assert_eq!(features(ctx, &path), made);
    call(ctx, "history_view", json!({ "doc": path, "to": "workspace" }));
    assert_eq!(features(ctx, &path), renamed);

    // Both workspaces change the studio, then merge.
    call(ctx, "history_create_branch", json!({ "doc": path, "name": "B1" }));
    call(ctx, "feature_rename", json!({ "doc": path, "feature": "Extrude 2", "name": "First boss" }));
    call(ctx, "history_switch_branch", json!({ "doc": path, "branch": "Main" }));
    call(ctx, "feature_rename", json!({ "doc": path, "feature": "Extrude 3", "name": "Second boss" }));
    call(ctx, "history_merge", json!({ "doc": path, "branch": "B1" }));
    let merged = features(&mut Ctx::new(), &path);
    assert_eq!(["Plate ", "First boss ", "Second boss "].map(|n| merged.iter().filter(|f| f.starts_with(n)).count()), [1, 1, 1], "{merged:?}");
    assert_eq!(merged.len(), made.len());

    // A copy, and the tab moved to a document of its own.
    call(ctx, "documents_copy", json!({ "path": path, "name": "Copy", "to": dir }));
    assert_eq!(features(&mut Ctx::new(), &dir.join("Copy.noshape")), merged);
    call(ctx, "tab_create", json!({ "doc": path, "kind": "partstudio" }));
    call(ctx, "tab_move_to_document", json!({ "doc": path, "tabs": ["Part Studio 1"], "name": "Moved" }));
    assert_eq!(features(&mut Ctx::new(), &dir.join("Moved.noshape")), merged);

    // Closed, no file is held open (on Windows one couldn't be deleted).
    drop(app);
    std::fs::remove_dir_all(&dir).unwrap();
}
