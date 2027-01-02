//! Merging two workspaces that both drew in the same sketch: each counts its curves on from the same number, and still
//! everything made from a curve is on that curve afterwards.

use noshape_model::TabContent;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};
use std::collections::HashSet;

const PARTS: &str = "Part Studio 1";

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} {args} failed: {}", e.to_json())).value
}

/// A rectangle 10 wide in "Shape", extruded 10 mm.
fn plate(name: &str) -> Ctx {
    let dir = std::env::temp_dir().join(format!("noshape-merge-sketches-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": dir.join(format!("{name}.noshape")) }));
    call(&mut ctx, "sketch_create", json!({ "tab": PARTS, "plane": "plane:top", "name": "Shape" }));
    rectangle(&mut ctx, 10.0, 0.0);
    extrude(&mut ctx, "Plates", json!({ "entities": ["Shape"], "depth": "10 mm", "operationType": "NEW" }));
    ctx
}

fn rectangle(ctx: &mut Ctx, width: f64, y: f64) -> Vec<Value> {
    let drawn = call(ctx, "sketch_draw", json!({ "tab": PARTS, "sketch": "Shape", "tool": "corner_rectangle", "points": [[0, y], [width, y + 10.0]] }));
    drawn["created"].as_array().unwrap().iter().map(|e| e["id"].clone()).collect()
}

fn extrude(ctx: &mut Ctx, name: &str, params: Value) {
    call(ctx, "feature_add", json!({ "tab": PARTS, "type": "extrude", "name": name, "params": params }));
}

fn switch(ctx: &mut Ctx, branch: &str) {
    call(ctx, "history_switch_branch", json!({ "branch": branch }));
}

fn merge(ctx: &mut Ctx, branch: &str) -> Value {
    call(ctx, "history_merge", json!({ "branch": branch }))
}

fn volumes(ctx: &mut Ctx, tab: &str) -> Vec<i64> {
    let parts = call(ctx, "query_parts", json!({ "tab": tab }))["parts"].clone();
    let mut out: Vec<i64> = parts.as_array().unwrap().iter().map(|p| p["volume"].as_f64().unwrap().round() as i64).collect();
    out.sort();
    out
}

/// The plate's own depth of cut, in mm.
fn cut_depth(width: f64) -> f64 {
    width / 10.0 - 1.5
}

/// What is left of a plate after its cut, in mm³.
fn left(width: f64) -> i64 {
    (width * 10.0 * (10.0 - cut_depth(width))).round() as i64
}

/// What one workspace does: draws a plate of its own in "Shape", and uses it ([`use_drawn`]).
fn use_one(ctx: &mut Ctx, name: &str, width: f64, y: f64) {
    rectangle(ctx, width, y);
    use_drawn(ctx, name, width, y);
}

/// The plate is in an assembly (fastened by its top), in a cut, in another Part Studio, and in a drawing: of the Part Studio
/// and of the assembly, its width in both.
fn use_drawn(ctx: &mut Ctx, name: &str, width: f64, y: f64) {
    let parts = call(ctx, "query_parts", json!({ "tab": PARTS }))["parts"].clone();
    let full = width * 100.0;
    let part = parts.as_array().unwrap().iter().find(|p| (p["volume"].as_f64().unwrap() - full).abs() < 1e-3).unwrap_or_else(|| panic!("no plate {width} wide: {parts}"))["id"].clone();
    let (assembly, drawing, derived) = (format!("Asm {name}"), format!("Drawing {name}"), format!("Derived {name}"));
    call(ctx, "tab_create", json!({ "kind": "assembly", "name": assembly }));
    call(ctx, "assembly_insert", json!({ "tab": assembly, "source": PARTS, "part": part }));
    call(ctx, "tab_create", json!({ "kind": "partstudio", "name": derived }));
    call(ctx, "feature_add", json!({ "tab": derived, "type": "importDerived", "params": { "partStudio": PARTS, "parts": [part] } }));

    call(ctx, "drawing_create", json!({ "source": PARTS, "template": "ISO A3", "name": drawing }));
    for (k, (source, top)) in [(PARTS, y + 10.0), (assembly.as_str(), 10.0)].into_iter().enumerate() {
        call(ctx, "drawing_insert_view", json!({ "drawing": drawing, "source": source, "orientation": "top", "scale": 1, "position": [100 + 150 * k, 150] }));
        let corner = call(ctx, "drawing_get", json!({ "drawing": drawing }))["views"][k]["bounds"]["min"].clone();
        let at = |x: f64, y: f64| [corner[0].as_f64().unwrap() + x, corner[1].as_f64().unwrap() + y];
        call(ctx, "drawing_dimension", json!({ "drawing": drawing, "picks": [at(width - 3.0, top)], "place": at(width / 2.0, top + 5.0) }));
    }

    let instance = call(ctx, "assembly_list", json!({ "tab": assembly }))["instances"][0]["id"].clone();
    let faces = call(ctx, "assembly_entities", json!({ "tab": assembly, "instance": instance, "kind": "faces", "normal": [0, 0, 1] }));
    let top = faces["faces"][0]["id"].clone();
    call(ctx, "assembly_mate", json!({ "tab": assembly, "type": "fastened", "name": format!("Mate {name}"), "a": { "instance": instance, "entity": top }, "b": { "origin": true } }));
    call(ctx, "sketch_create", json!({ "tab": PARTS, "plane": "plane:top", "name": format!("Cut {name}") }));
    call(ctx, "sketch_draw", json!({ "tab": PARTS, "sketch": format!("Cut {name}"), "tool": "corner_rectangle", "points": [[-200, -200], [200, 400]] }));
    extrude(ctx, &format!("Use {name}"), json!({ "entities": [format!("Cut {name}")], "depth": format!("{} mm", cut_depth(width)), "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": false, "booleanScope": [part] }));
}

/// The plates `all` are there, by name and width, and everything [`use_one`] did with one is on it.
fn has_all(ctx: &mut Ctx, all: &[(&str, f64)], what: &str) {
    let mut cut: Vec<i64> = all.iter().map(|(_, width)| left(*width)).chain([1000]).collect();
    cut.sort();
    assert_eq!(volumes(ctx, PARTS), cut, "{what}");
    let features = call(ctx, "feature_list", json!({ "tab": PARTS }));
    for f in features["features"].as_array().unwrap() {
        assert!(!["error", "warning"].contains(&f["status"].as_str().unwrap_or_default().to_lowercase().as_str()), "{what}: {f}");
    }
    let sketch = call(ctx, "sketch_get", json!({ "tab": PARTS, "sketch": "Shape" }));
    let ids: Vec<&str> = sketch["entities"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len(), "{what}: two curves with one id");
    for (name, width) in all {
        let volume = left(*width);
        let assembly = format!("Asm {name}");
        let listed = call(ctx, "assembly_list", json!({ "tab": assembly }));
        assert_eq!((listed["instances"].as_array().unwrap().len(), &listed["mates"][0]["ok"]), (1, &json!(true)), "{what}: {assembly}: {listed}");
        let weighed = call(ctx, "assembly_mass_properties", json!({ "tab": assembly }))["volume"].as_f64().unwrap().round() as i64;
        assert_eq!(weighed, volume, "{what}: {assembly}");
        assert_eq!(volumes(ctx, &format!("Derived {name}")), [volume], "{what}: Derived {name}");
        for updated in [false, true] {
            let drawing = format!("Drawing {name}");
            if updated {
                call(ctx, "drawing_update", json!({ "drawing": drawing }));
            }
            let got = call(ctx, "drawing_get", json!({ "drawing": drawing, "edges": false }));
            let read: Vec<(String, bool)> = got["annotations"].as_array().unwrap().iter().map(|a| (a["text"].as_str().unwrap().to_string(), a["lost"].is_array())).collect();
            assert_eq!(read, [(width.to_string(), false), (width.to_string(), false)], "{what}: {drawing}, updated: {updated}");
        }
    }
}

/// Main and B1 each drew a plate in the one sketch: both are there, and what each did with its own is on it. Again after
/// both drew on, and the other way round.
#[test]
fn both_sides_curves_are_there_and_used_by_their_own() {
    let mut ctx = plate("both");
    call(&mut ctx, "history_create_branch", json!({ "name": "B1" }));
    use_one(&mut ctx, "B", 40.0, 40.0);
    switch(&mut ctx, "Main");
    use_one(&mut ctx, "A", 30.0, 20.0);
    let merged = merge(&mut ctx, "B1");
    has_all(&mut ctx, &[("A", 30.0), ("B", 40.0)], "B1 in Main");
    assert!(merged["dropped"].as_array().is_none_or(|d| d.is_empty()), "{merged}");

    use_one(&mut ctx, "C", 50.0, 60.0);
    switch(&mut ctx, "B1");
    use_one(&mut ctx, "D", 60.0, 80.0);
    switch(&mut ctx, "Main");
    merge(&mut ctx, "B1");
    let all = [("A", 30.0), ("B", 40.0), ("C", 50.0), ("D", 60.0)];
    has_all(&mut ctx, &all, "B1 in Main again");

    switch(&mut ctx, "B1");
    use_one(&mut ctx, "E", 70.0, 100.0);
    merge(&mut ctx, "Main");
    has_all(&mut ctx, &[&all[..], &[("E", 70.0)]].concat(), "Main in B1");
}

/// A third workspace, begun before the first merge, still means Main's curves by the ids they had.
#[test]
fn a_workspace_from_before_the_first_merge_brings_its_own() {
    let mut ctx = plate("third");
    call(&mut ctx, "history_create_branch", json!({ "name": "B1" }));
    use_one(&mut ctx, "B", 40.0, 40.0);
    switch(&mut ctx, "Main");
    use_one(&mut ctx, "A", 30.0, 20.0);
    call(&mut ctx, "history_create_branch", json!({ "name": "B2" }));
    use_one(&mut ctx, "C", 50.0, 60.0);
    for branch in ["B1", "B2"] {
        switch(&mut ctx, "Main");
        merge(&mut ctx, branch);
    }
    has_all(&mut ctx, &[("A", 30.0), ("B", 40.0), ("C", 50.0)], "B1 and B2 in Main");
}

fn curves(ctx: &mut Ctx) -> Vec<Value> {
    call(ctx, "sketch_get", json!({ "tab": PARTS, "sketch": "Shape" }))["entities"].as_array().unwrap().clone()
}

/// A dimension on one side and a circle on the other are both there, and what one side deleted is gone.
#[test]
fn a_dimension_a_circle_and_a_deletion_come_together() {
    let mut ctx = plate("parts");
    let gone = rectangle(&mut ctx, 20.0, 20.0);
    let lines: Vec<Value> = curves(&mut ctx).into_iter().filter(|e| e["type"] == "line").map(|e| e["id"].clone()).collect();
    call(&mut ctx, "history_create_branch", json!({ "name": "B1" }));
    call(&mut ctx, "sketch_draw", json!({ "tab": PARTS, "sketch": "Shape", "tool": "circle", "points": [[50, 50], [55, 50]] }));
    call(&mut ctx, "sketch_delete", json!({ "tab": PARTS, "sketch": "Shape", "entities": gone }));
    switch(&mut ctx, "Main");
    call(&mut ctx, "sketch_dimension", json!({ "tab": PARTS, "sketch": "Shape", "entities": [lines[0]], "value": "12 mm" }));
    let before = volumes(&mut ctx, PARTS);
    merge(&mut ctx, "B1");
    let sketch = call(&mut ctx, "sketch_get", json!({ "tab": PARTS, "sketch": "Shape" }));
    assert_eq!(sketch["constraints"].as_array().unwrap().iter().filter(|c| c.get("value").is_some()).count(), 1, "{sketch}");
    let parts = volumes(&mut ctx, PARTS);
    assert_eq!(parts, [(250.0 * std::f64::consts::PI).round() as i64, before[0]], "{before:?} {sketch}");
}

/// Saved without the numbers of its parts, as versions up to 0.4.128 did.
#[test]
fn parts_that_were_never_noted_are_told_apart_too() {
    let mut ctx = plate("unnoted");
    call(&mut ctx, "history_create_branch", json!({ "name": "B1" }));
    let forget = |ctx: &mut Ctx| {
        let session = &mut ctx.doc(None).unwrap().session;
        for tab in session.doc.tabs.iter().map(|t| t.id).collect::<Vec<_>>() {
            let forget = |c: &mut TabContent| {
                if let TabContent::PartStudio(ps) = c {
                    ps.features.iter_mut().for_each(|f| f.part_numbers = None);
                }
            };
            session.edit_tab(tab, "Older", forget).unwrap();
        }
    };
    for (branch, name, width, y) in [("Main", "A", 30.0, 20.0), ("B1", "B", 40.0, 40.0)] {
        switch(&mut ctx, branch);
        rectangle(&mut ctx, width, y);
        forget(&mut ctx);
        use_drawn(&mut ctx, name, width, y);
        forget(&mut ctx);
        has_all(&mut ctx, &[(name, width)], branch);
    }
    switch(&mut ctx, "Main");
    merge(&mut ctx, "B1");
    has_all(&mut ctx, &[("A", 30.0), ("B", 40.0)], "B1 in Main");
}
