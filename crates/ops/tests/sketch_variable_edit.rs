//! Live qa/hobbyist-1125 "Phone stand" (qa FLOW-VAR-UNDERDEFINED-SKETCH-MOVES): a stand profile on Front drawn with
//! the line tool (its H/V and coincidents, the first point on the origin) and ONE dimension, the base's thickness #t
//! between l0 and l4, a sketch fillet R8 at (10, 5), extruded 35 mm. #t 5 -> 4 moves the whole lip down with l4 (l3
//! keeps its 10 mm, l1 shortens): 44230.708 -> 41430.708 mm3.

use noshape_ops::Ctx;
use noshape_ops::registry;
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

fn line_between(sketch: &Value, a: [f64; 2], b: [f64; 2]) -> Value {
    let near = |p: &Value, q: [f64; 2]| (p[0].as_f64().unwrap() - q[0]).abs() < 1e-6 && (p[1].as_f64().unwrap() - q[1]).abs() < 1e-6;
    let lines = sketch["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line");
    lines
        .clone()
        .find(|e| (near(&e["start"], a) && near(&e["end"], b)) || (near(&e["start"], b) && near(&e["end"], a)))
        .unwrap_or_else(|| panic!("no line {a:?}-{b:?}"))["id"]
        .clone()
}

#[test]
fn a_thinner_base_moves_the_lip_down_with_it() {
    let dir = std::env::temp_dir().join(format!("noshape-stand-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("stand.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap(), "length_unit": "mm" }));
    call(&mut ctx, "feature_add", json!({ "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "t", "lengthValue": "5 mm" } }));
    let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:front" }))["sketch"].clone();
    let points = [[0, 0], [90, 0], [90, 15], [85, 15], [85, 5], [10, 5], [10, 80], [0, 80], [0, 0]];
    call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tool": "line", "points": points }));
    let g = call(&mut ctx, "sketch_get", json!({ "sketch": sk }));
    let (l0, l4) = (line_between(&g, [0.0, 0.0], [90.0, 0.0]), line_between(&g, [85.0, 5.0], [10.0, 5.0]));
    call(&mut ctx, "sketch_dimension", json!({ "sketch": sk, "entities": [l0, l4], "value": "#t", "label": [50, -10] }));
    let g = call(&mut ctx, "sketch_get", json!({ "sketch": sk }));
    let corner = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "point" && [&e["at"], &e["position"]].iter().any(|p| p[0] == 10.0 && p[1] == 5.0)).map(|e| e["id"].clone());
    call(&mut ctx, "sketch_fillet", json!({ "sketch": sk, "entities": [corner.expect("the (10, 5) corner")], "radius": "8 mm" }));
    let regions: Vec<Value> = call(&mut ctx, "sketch_get", json!({ "sketch": sk }))["regions"].as_array().unwrap().iter().map(|r| r["id"].clone()).collect();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": regions, "endBound": "BLIND", "depth": "35 mm", "operationType": "NEW" } }));
    let volume = |ctx: &mut Ctx| call(ctx, "query_parts", json!({}))["parts"][0]["volume"].as_f64().unwrap();
    assert!((volume(&mut ctx) - 44230.708).abs() < 0.01, "#t 5: {}", volume(&mut ctx));
    call(&mut ctx, "feature_edit", json!({ "feature": "Variable 1", "params": { "lengthValue": "4 mm" } }));
    let v = volume(&mut ctx);
    assert!((v - 41430.708).abs() < 0.01, "#t 4: {v} (live 41430.708; 41605.708 = the lip left at y 15)");
}

/// A sketch a variable has moved is edited where it now is, as in the app, not from its stored place: a line from the
/// Origin, #d long, to (8, 6) and a second one on to (20, 9), #d 10 -> 20 mm, then the two made perpendicular, end as
/// they do in a sketch drawn at #d's new length.
#[test]
fn a_sketch_moved_by_its_variable_is_edited_from_its_new_place() {
    let dir = std::env::temp_dir().join(format!("noshape-moved-sketch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ends = |ctx: &mut Ctx, sk: &Value| {
        let g = call(ctx, "sketch_get", json!({ "sketch": sk }));
        let lines: Vec<Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").cloned().collect();
        assert_eq!(lines.len(), 2, "{g}");
        let at = |p: &Value| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()];
        (lines[0]["id"].clone(), lines[1]["id"].clone(), at(&lines[0]["end"]), at(&lines[1]["end"]))
    };
    let draw = |ctx: &mut Ctx, name: &str, d: f64, a: [f64; 2], b: [f64; 2]| {
        let path = dir.join(name);
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
        call(ctx, "document_create", json!({ "path": path.to_str().unwrap(), "length_unit": "mm" }));
        call(ctx, "variable_create", json!({ "name": "d", "value": format!("{d} mm") }));
        let sk = call(ctx, "sketch_create", json!({ "plane": "plane:front" }))["sketch"].clone();
        call(ctx, "sketch_draw", json!({ "sketch": sk, "tool": "line", "points": [[0, 0], a, b] }));
        let (first, ..) = ends(ctx, &sk);
        call(ctx, "sketch_dimension", json!({ "sketch": sk, "entities": [first], "value": "#d" }));
        sk
    };
    let square = |ctx: &mut Ctx, sk: &Value| {
        let (first, second, ..) = ends(ctx, sk);
        call(ctx, "sketch_constrain", json!({ "sketch": sk, "constraint": "perpendicular", "entities": [first, second] }));
        let (_, _, a, b) = ends(ctx, sk);
        [a[0], a[1], b[0], b[1]]
    };
    let mut ctx = Ctx::new();
    let sk = draw(&mut ctx, "moved.noshape", 10.0, [8.0, 6.0], [20.0, 9.0]);
    call(&mut ctx, "variable_set", json!({ "variable": "d", "value": "20 mm" }));
    let (_, _, a, b) = ends(&mut ctx, &sk);
    assert!((a[0].hypot(a[1]) - 20.0).abs() < 1e-6, "{a:?}");
    let moved = square(&mut ctx, &sk);
    let mut ctx = Ctx::new();
    let sk = draw(&mut ctx, "drawn.noshape", 20.0, a, b);
    let drawn = square(&mut ctx, &sk);
    assert!(moved.iter().zip(drawn).all(|(m, d)| (m - d).abs() < 1e-4), "moved by #d {moved:?}, drawn there {drawn:?}");
}
