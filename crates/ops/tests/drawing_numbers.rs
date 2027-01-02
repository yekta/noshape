//! A dimension on a line that is no edge of the model (a shaft's sides, where a section cuts a part) shows its size now
//! after Update, or is lost: never the size it once had.

use noshape_model::TabContent;
use noshape_model::drawing::{Annotation, AnnotationKind, Drawing};
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} {args} failed: {}", e.to_json())).value
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}

/// A document whose Part Studio has the length variables `vars`.
fn document(name: &str, vars: &[(&str, &str)]) -> Ctx {
    let dir = std::env::temp_dir().join(format!("noshape-drawing-numbers-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path }));
    call(&mut ctx, "tab_create", json!({ "kind": "variablestudio", "name": "Sizes" }));
    for (name, value) in vars {
        call(&mut ctx, "variable_create", json!({ "tab": "Sizes", "name": name, "kind": "LENGTH", "value": value }));
    }
    call(&mut ctx, "variable_insert_studio", json!({ "tab": "Part Studio 1", "studio": "Sizes" }));
    ctx
}

fn set(ctx: &mut Ctx, name: &str, value: &str) {
    call(ctx, "variable_set", json!({ "tab": "Sizes", "variable": name, "value": value }));
}

/// A sketch on the Top plane, extruded; a circle's `across` its diameter.
fn extrude(ctx: &mut Ctx, operation: &str, plane: &str, shape: Value, across: Option<&str>, depth: &str) -> Value {
    let tab = "Part Studio 1";
    let sketch = call(ctx, "sketch_create", json!({ "tab": tab, "plane": plane }))["sketch"].clone();
    let drawn = call(ctx, "sketch_draw", json!({ "tab": tab, "sketch": sketch, "shapes": [shape] }));
    if let Some(across) = across {
        let circle = entity(ctx, &sketch, "circle", 0);
        call(ctx, "sketch_dimension", json!({ "tab": tab, "sketch": sketch, "entities": [circle["id"]], "value": across }));
    }
    let region = drawn["regions"][0]["id"].clone();
    call(ctx, "feature_add", json!({ "tab": tab, "type": "extrude", "params": { "entities": [region], "depth": depth, "operationType": operation, "oppositeDirection": false } }))["feature"].clone()
}

fn entity(ctx: &mut Ctx, sketch: &Value, kind: &str, nth: usize) -> Value {
    call(ctx, "sketch_get", json!({ "tab": "Part Studio 1", "sketch": sketch }))["entities"].as_array().unwrap().iter().filter(|e| e["type"] == kind).nth(nth).cloned().expect("the sketch entity")
}

fn circle(x: f64, y: f64, r: f64) -> Value {
    json!({ "tool": "circle", "points": [[x, y], [x + r, y]] })
}

/// A drawing of the Part Studio with its front view at (110, 200): the drawing and the view.
fn front(ctx: &mut Ctx) -> Value {
    call(ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3", "name": "D" }));
    call(ctx, "drawing_insert_view", json!({ "drawing": "D", "source": "Part Studio 1", "orientation": "front", "position": [110, 200], "scale": 1 }));
    view(ctx, 0)
}

fn view(ctx: &mut Ctx, i: usize) -> Value {
    call(ctx, "drawing_get", json!({ "drawing": "D" }))["views"][i].clone()
}

/// The box of a view: left, bottom, right, top.
fn bounds(v: &Value) -> [f64; 4] {
    let (lo, hi) = (&v["bounds"]["min"], &v["bounds"]["max"]);
    [num(&lo[0]), num(&lo[1]), num(&hi[0]), num(&hi[1])]
}

/// Dimensions the lines at the left and right of `v`, above it, then the left line alone, beside it.
fn across_and_up(ctx: &mut Ctx, v: &Value) {
    let [l, b, r, t] = bounds(v);
    // (Not at the middle, where an axis runs or another line meets it.)
    let y = b + (t - b) * 0.4;
    dimension(ctx, &[[l, y], [r, y]], [(l + r) / 2.0, t + 12.0]);
    dimension(ctx, &[[l, y]], [l - 12.0, y]);
}

fn dimension(ctx: &mut Ctx, picks: &[[f64; 2]], place: [f64; 2]) -> Value {
    call(ctx, "drawing_dimension", json!({ "drawing": "D", "picks": picks, "place": place }))
}

/// Every dimension of the sheet: its text and whether it is lost.
fn numbers(ctx: &mut Ctx) -> Vec<(String, bool)> {
    let g = call(ctx, "drawing_get", json!({ "drawing": "D", "edges": false }));
    g["annotations"].as_array().unwrap().iter().filter(|a| a["kind"].as_str().unwrap().ends_with("Dimension")).map(|a| (a["text"].as_str().unwrap_or_default().trim_start_matches('Ø').to_string(), a.get("lost").is_some())).collect()
}

fn update(ctx: &mut Ctx) -> Vec<(String, bool)> {
    call(ctx, "drawing_update", json!({ "drawing": "D" }));
    numbers(ctx)
}

fn right(texts: &[&str]) -> Vec<(String, bool)> {
    texts.iter().map(|t| (t.to_string(), false)).collect()
}

/// The stored drawing.
fn edit_drawing(ctx: &mut Ctx, f: impl FnOnce(&mut Drawing)) {
    let session = &mut ctx.doc(None).unwrap().session;
    let tab = session.doc.tabs.iter().find(|t| t.name == "D").unwrap().id;
    let mut drawing = None;
    session
        .edit_tab(tab, "As an older version left it", |c| {
            if let TabContent::Drawing(d) = c {
                f(d);
                drawing = Some(());
            }
        })
        .unwrap();
    assert!(drawing.is_some());
}

/// A shaft's sides, in the front view, a section along it and a detail, follow its sizes, set by variables.
#[test]
fn a_shafts_sides_in_every_view() {
    let mut ctx = document("shaft.noshape", &[("D", "20 mm"), ("L", "30 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "#L");
    let v = front(c);
    across_and_up(c, &v);
    let [l, b, r, t] = bounds(&v);
    let mid = [(l + r) / 2.0, (b + t) / 2.0];
    call(c, "drawing_section_view", json!({ "drawing": "D", "parent": v["id"], "point": mid, "position": [200, 200] }));
    let section = view(c, 1);
    across_and_up(c, &section);
    let shown = ["20", "30", "20", "30"];
    assert_eq!(numbers(c), right(&shown));
    set(c, "L", "40 mm");
    assert_eq!(numbers(c), right(&shown), "as it was until Update");
    assert_eq!(update(c), right(&["20", "40", "20", "40"]));
    set(c, "D", "30 mm");
    assert_eq!(update(c), right(&["30", "40", "30", "40"]));
    for (d, text) in [("12 mm", "12"), ("20 mm", "20")] {
        set(c, "D", d);
        assert_eq!(update(c), right(&[text, "40", text, "40"]));
    }
}

/// A shaft's end, a circle seen from its side: its width, and the distance between the two ends.
#[test]
fn a_circle_seen_from_its_side() {
    let mut ctx = document("end.noshape", &[("D", "20 mm"), ("L", "30 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "#L");
    let v = front(c);
    let [l, b, r, t] = bounds(&v);
    let x = l + (r - l) * 0.3;
    dimension(c, &[[x, b]], [x, b - 12.0]);
    dimension(c, &[[x, b], [x, t]], [r + 12.0, (b + t) / 2.0]);
    assert_eq!(numbers(c), right(&["20", "30"]));
    set(c, "D", "36 mm");
    assert_eq!(update(c), right(&["36", "30"]));
    set(c, "L", "12 mm");
    assert_eq!(update(c), right(&["36", "12"]));
}

/// A detail of a shaft: its two sides, cut off by the detail's circle.
#[test]
fn a_shafts_sides_in_a_detail() {
    let mut ctx = document("detail.noshape", &[("D", "20 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "60 mm");
    let v = front(c);
    let [l, b, r, t] = bounds(&v);
    call(c, "drawing_detail_view", json!({ "drawing": "D", "parent": v["id"], "center": [(l + r) / 2.0, (b + t) / 2.0 + 5.0], "radius": 20, "position": [250, 200] }));
    let [dl, db, dr, dt] = bounds(&view(c, 1));
    // (The circle is twice the shaft's width: its sides lie a quarter in.)
    let (x0, x1, y) = ((dl * 3.0 + dr) / 4.0, (dl + dr * 3.0) / 4.0, (db + dt) / 2.0);
    dimension(c, &[[x0, y], [x1, y]], [(x0 + x1) / 2.0, dt + 10.0]);
    assert_eq!(numbers(c), right(&["20"]));
    set(c, "D", "26 mm");
    assert_eq!(update(c), right(&["26"]));
}

/// A block cut through its hole: the hole's walls and the block's own ends, which no edge is at.
#[test]
fn a_holes_walls_where_a_section_cuts_them() {
    let mut ctx = document("hole.noshape", &[("D", "10 mm"), ("W", "40 mm"), ("H", "20 mm")]);
    let c = &mut ctx;
    let sketch = json!({ "tool": "corner_rectangle", "points": [[0, 0], [40, 30]] });
    extrude(c, "NEW", "plane:top", sketch, None, "#H");
    extrude(c, "REMOVE", "plane:top", circle(15.0, 15.0, 5.0), Some("#D"), "50 mm");
    let v = front(c);
    let [l, b, _, t] = bounds(&v);
    // The section looks along the front view's width: cut at the hole's axis.
    call(c, "drawing_section_view", json!({ "drawing": "D", "parent": v["id"], "point": [l + 15.0, (b + t) / 2.0], "position": [230, 200] }));
    let s = view(c, 1);
    let [sl, sb, sr, st] = bounds(&s);
    let (m, y) = ((sl + sr) / 2.0, sb + (st - sb) * 0.4);
    dimension(c, &[[m - 5.0, y], [m + 5.0, y]], [m, st + 10.0]);
    dimension(c, &[[sl, y], [m - 5.0, y]], [(sl + m) / 2.0, st + 18.0]);
    dimension(c, &[[sl, y]], [sl - 12.0, y]);
    assert_eq!(numbers(c), right(&["10", "10", "20"]));
    set(c, "D", "14 mm");
    assert_eq!(update(c), right(&["14", "8", "20"]));
    set(c, "H", "25 mm");
    assert_eq!(update(c), right(&["14", "8", "25"]));
}

/// A shaft that stands at a slant in the view: the distance square to its sides.
#[test]
fn a_slanted_shaft() {
    let mut ctx = document("slanted.noshape", &[("D", "20 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "60 mm");
    let tab = "Part Studio 1";
    let part = call(c, "query_parts", json!({ "tab": tab }))["parts"][0]["id"].clone();
    let sketch = call(c, "sketch_create", json!({ "tab": tab, "plane": "plane:right" }))["sketch"].clone();
    call(c, "sketch_draw", json!({ "tab": tab, "sketch": sketch, "shapes": [{ "tool": "line", "points": [[0, 0], [10, 0]] }] }));
    let axis = entity(c, &sketch, "line", 0)["id"].clone();
    call(c, "feature_add", json!({ "tab": tab, "type": "transform", "params": { "entities": [part], "transformType": "ROTATION", "transformAxis": [axis], "angle": "30 deg" } }));
    let v = front(c);
    let [l, b, r, t] = bounds(&v);
    let mid = [(l + r) / 2.0, (b + t) / 2.0];
    // The axis leans 30° to the right: its sides lie 10 mm square from it.
    let square = [3f64.sqrt() / 2.0 * 10.0, -5.0];
    dimension(c, &[[mid[0] - square[0], mid[1] - square[1]], [mid[0] + square[0], mid[1] + square[1]]], [mid[0] + 40.0, mid[1] + 40.0]);
    assert_eq!(numbers(c), right(&["20"]));
    set(c, "D", "13 mm");
    assert_eq!(update(c), right(&["13"]));
}

/// What a drawing that version 0.4.128 updated holds: numbers on nothing, from before the shaft grew. A diameter finds the
/// shaft round the same axis again; what can't be found is lost.
#[test]
fn old_numbers_of_an_older_file() {
    let mut ctx = document("older.noshape", &[("D", "20 mm"), ("L", "30 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "#L");
    let v = front(c);
    across_and_up(c, &v);
    let bare = |d: &mut Drawing| d.sheets.iter_mut().flat_map(|s| &mut s.annotations).for_each(|a| a.refs.clear());
    edit_drawing(c, bare);
    assert_eq!(numbers(c), right(&["20", "30"]), "on the same lines still");
    set(c, "D", "30 mm");
    set(c, "L", "40 mm");
    assert_eq!(update(c), right(&["30", "40"]), "held before the views are made anew");

    // Updated by the older version: the stored points are the old shaft's.
    edit_drawing(c, bare);
    assert_eq!(numbers(c), [("30".to_string(), false), ("30".to_string(), true)], "round the same axis; the length is lost");
    set(c, "D", "24 mm");
    assert_eq!(update(c)[0], ("24".to_string(), false));
    let stored = call(c, "drawing_get", json!({ "drawing": "D", "edges": false }));
    assert_eq!(stored["annotations"][0]["attached"], json!(true), "{stored}");
}

/// A dimension that was right, on something nothing can hold (here a centerline's ends), is lost when that goes: it
/// never takes the shaft around it for its own.
#[test]
fn a_number_that_nothing_held_takes_no_other_line() {
    let mut ctx = document("unheld.noshape", &[("D", "20 mm"), ("L", "30 mm")]);
    let c = &mut ctx;
    extrude(c, "NEW", "plane:top", circle(0.0, 0.0, 10.0), Some("#D"), "#L");
    let v = front(c);
    across_and_up(c, &v);
    edit_drawing(c, |d| {
        let on = &mut d.sheets[0].annotations;
        on.truncate(1);
        on[0].refs.clear();
        let AnnotationKind::LinearDimension { view, a, b, .. } = &mut on[0].kind else { panic!("across") };
        (*a, *b) = ([-0.017, a[1]], [0.017, a[1]]);
        let kind = AnnotationKind::Centerline { view: *view, a: *a, b: *b, tips: [0.0; 2] };
        on.push(Annotation { id: 1000, kind, ..Default::default() });
    });
    assert_eq!(numbers(c), right(&["34"]), "on the centerline");
    set(c, "D", "24 mm");
    assert_eq!(update(c), right(&["34"]), "the centerline is where it was");
    edit_drawing(c, |d| d.sheets[0].annotations.truncate(1));
    assert_eq!(numbers(c), [("34".to_string(), true)], "without the centerline");
    set(c, "D", "28 mm");
    assert_eq!(update(c), [("34".to_string(), true)], "and after the next change");
}

/// The angle between two edges that don't meet follows them.
#[test]
fn an_angle_between_edges_that_do_not_meet() {
    let mut ctx = document("angle.noshape", &[("A", "10 mm")]);
    let c = &mut ctx;
    let tab = "Part Studio 1";
    let sketch = call(c, "sketch_create", json!({ "tab": tab, "plane": "plane:front" }))["sketch"].clone();
    let corners = [[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [30.0, 30.0], [0.0, 10.0]];
    let lines: Vec<Value> = (0..5).map(|i| json!({ "tool": "line", "points": [corners[i], corners[(i + 1) % 5]] })).collect();
    let region = call(c, "sketch_draw", json!({ "tab": tab, "sketch": sketch, "shapes": lines }))["regions"][0]["id"].clone();
    let left = entity(c, &sketch, "line", 4);
    call(c, "sketch_dimension", json!({ "tab": tab, "sketch": sketch, "entities": [left["id"]], "value": "#A" }));
    call(c, "feature_add", json!({ "tab": tab, "type": "extrude", "params": { "entities": [region], "depth": "10 mm", "operationType": "NEW" } }));
    let v = front(c);
    let [l, b, ..] = bounds(&v);
    dimension(c, &[[l + 20.0, b], [l + 15.0, b + 20.0]], [l + 5.0, b + 3.0]);
    // What the view draws: its one line that is neither level nor upright, against the level one.
    let drawn = |c: &mut Ctx| {
        let of = |e: &Value| ((num(&e["b"][1]) - num(&e["a"][1])) / (num(&e["b"][0]) - num(&e["a"][0]))).abs().atan().to_degrees();
        view(c, 0)["edges"].as_array().unwrap().iter().filter(|e| e["type"] == "line").map(of).find(|a| (1.0..89.0).contains(a)).expect("the slope")
    };
    let shown = |c: &mut Ctx| {
        let (text, lost) = numbers(c)[0].clone();
        assert!(!lost, "{text}");
        text.trim_end_matches('°').replace(',', ".").parse::<f64>().unwrap()
    };
    let was = drawn(c);
    assert!((shown(c) - was).abs() < 0.1, "{} for {was}", shown(c));
    set(c, "A", "20 mm");
    update(c);
    let now = drawn(c);
    assert!((now - was).abs() > 5.0, "the slope changed: {was} to {now}");
    assert!((shown(c) - now).abs() < 0.1, "{} for {now}", shown(c));
}
