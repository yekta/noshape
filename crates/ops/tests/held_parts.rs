//! What an update must leave alone in a saved document (DECISIONS: AN-UPDATE-KEEPS-WHAT-HANGS-ON-A-BODY).
//!
//! held-parts-v0.4.128.noshape was saved by v0.4.128. Part Studio "A" is a plate around three teeth on one drawn arc,
//! "R" a block whose two rounds each pass a low wall beside a rounded corner. A pin is fastened to every face and edge
//! of each ("Asm A", "Asm R"), a drawing of each measures its edges, and suppressed Fillets ("later …") are each on one
//! edge. held-parts-v0.4.128.json is what v0.4.128 showed of it all.

use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Seen = BTreeMap<String, Value>;

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn opened(name: &str) -> (Ctx, PathBuf) {
    let dir = std::env::temp_dir().join(format!("noshape-held-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.noshape"));
    std::fs::copy(fixture("held-parts-v0.4.128.noshape"), &path).unwrap();
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    (ctx, path)
}

fn rows<'a>(v: &'a Value, field: &str) -> &'a [Value] {
    v[field].as_array().map_or(&[], Vec::as_slice)
}

fn parts(ctx: &mut Ctx, tab: &str) -> Value {
    rows(&call(ctx, "query_parts", json!({ "tab": tab })), "parts").iter().map(|p| json!([p["volume"], p["faces"], p["edges"]])).collect()
}

fn volume(parts: &Value) -> f64 {
    parts.as_array().unwrap().iter().map(|p| p[0].as_f64().unwrap()).sum()
}

/// The pins' mates and places, and the drawing's dimensions.
fn held(ctx: &mut Ctx, tab: &str) -> Seen {
    let list = call(ctx, "assembly_list", json!({ "tab": format!("Asm {tab}") }));
    let mut seen = Seen::new();
    for m in rows(&list, "mates") {
        seen.insert(format!("{tab} {}", m["name"].as_str().unwrap()), if m["ok"] == true { json!("Ok") } else { m["message"].clone() });
    }
    for o in rows(&list, "occurrences") {
        seen.insert(format!("{tab} at {}", o["path"].as_str().unwrap()), rows(o, "translation").iter().chain(rows(o, "rotation")).cloned().collect());
    }
    let drawing = format!("{tab} Drawing 1");
    call(ctx, "drawing_update", json!({ "drawing": drawing }));
    for a in rows(&call(ctx, "drawing_get", json!({ "drawing": drawing, "edges": false })), "annotations") {
        let lost = if a["lost"].is_null() { String::new() } else { a["lost"].to_string() };
        seen.insert(format!("{drawing} {}", a["id"]), json!([a["text"], a["attached"], lost]));
    }
    seen.insert(tab.into(), parts(ctx, tab));
    seen
}

/// Each later Fillet alone: its status, its message and the volume it takes off or puts on.
fn later(ctx: &mut Ctx, tab: &str) -> Seen {
    let before = volume(&parts(ctx, tab));
    let list = call(ctx, "feature_list", json!({ "tab": tab }));
    let mut seen = Seen::new();
    for f in rows(&list, "features").iter().filter(|f| f["name"].as_str().unwrap().starts_with("later")) {
        call(ctx, "feature_suppress", json!({ "tab": tab, "feature": f["id"], "suppressed": false }));
        let now = call(ctx, "feature_list", json!({ "tab": tab }));
        let now = rows(&now, "features").iter().find(|x| x["id"] == f["id"]).unwrap().clone();
        let took = volume(&parts(ctx, tab)) - before;
        seen.insert(format!("{tab} {}", f["name"].as_str().unwrap()), json!([now["status"], now["message"].as_str().unwrap_or(""), took]));
        call(ctx, "feature_suppress", json!({ "tab": tab, "feature": f["id"], "suppressed": true }));
    }
    seen
}

fn as_saved(tab: &str) -> Seen {
    let all: Seen = serde_json::from_str(&std::fs::read_to_string(fixture("held-parts-v0.4.128.json")).unwrap()).unwrap();
    all.into_iter().filter(|(k, _)| k.split(' ').next() == Some(tab)).collect()
}

/// Numbers within 0.002 (mm, mm³, a turn's parts), a turn and its opposite numbers being the same turn.
fn same(a: &Value, b: &Value) -> bool {
    let near = |x: &Value, y: &Value, sign: f64| matches!((x.as_f64(), y.as_f64()), (Some(x), Some(y)) if (x - sign * y).abs() < 2e-3);
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == 7 && y.len() == 7 => {
            let all = |from: usize, to: usize, sign: f64| (from..to).all(|i| near(&x[i], &y[i], sign));
            all(0, 3, 1.0) && (all(3, 7, 1.0) || all(3, 7, -1.0))
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        _ => a == b || near(a, b, 1.0),
    }
}

/// What differs from what v0.4.128 showed, for the things `now` holds.
fn changed(tab: &str, now: &Seen) -> Vec<String> {
    let saved = as_saved(tab);
    now.iter().filter(|(k, v)| !saved.get(*k).is_some_and(|s| same(s, v))).map(|(k, v)| format!("{k}: {} -> {v}", saved.get(k).unwrap_or(&Value::Null))).collect()
}

/// What differs of everything on `tab`, `expected` being what has to.
fn keeps_all_but(tab: &str, expected: &Seen) {
    let (mut ctx, _) = opened(&format!("all-{tab}"));
    let mut now = held(&mut ctx, tab);
    now.extend(later(&mut ctx, tab));
    assert_eq!(now.len(), as_saved(tab).len(), "{tab}: as many things as then");
    now.retain(|k, v| !expected.get(k).is_some_and(|e| same(e, v)));
    assert_eq!(changed(tab, &now), Vec::<String>::new());
    let missed: Vec<_> = expected.keys().filter(|k| now.contains_key(*k)).collect();
    assert!(missed.is_empty(), "{tab}: not as expected {missed:?}");
}

#[test]
fn what_hangs_on_a_plate_around_teeth_on_one_arc_stays() {
    keeps_all_but("A", &Seen::new());
}

/// v0.4.128 left a thin fin of the block at each low wall's end, which the rounds now take. What hung on the fins' own
/// 5 faces and 14 edges is missing and says so; all the rest stays.
#[test]
fn what_hangs_on_a_block_with_rounds_past_low_walls_stays() {
    let mut fins = Seen::new();
    for n in [15, 17, 18, 20, 21] {
        fins.insert(format!("R f{n} plane"), json!("Mate cannot resolve mate connectors."));
    }
    for (kind, edges) in [("line", &[48, 52, 55, 71, 72, 74, 75, 76][..]), ("circle", &[51, 53, 56, 73, 77, 78][..])] {
        for n in edges {
            fins.insert(format!("R e{n} {kind}"), json!("Mate cannot resolve mate connectors."));
        }
    }
    for (n, text, lost) in [(10, "0,96", "[0,1]"), (11, "1,16", "[0,1]"), (22, "5", "[0]"), (23, "9", "[0,1]")] {
        fins.insert(format!("R Drawing 1 {n}"), json!([text, true, lost]));
    }
    for n in [30, 33] {
        fins.insert(format!("R later {n}"), json!(["Error", "Select edges or faces to fillet.", 0.0]));
    }
    fins.insert("R later 25".into(), json!(["Ok", "", -0.0287]));
    fins.insert("R".into(), json!([[72442.184, 17, 45]]));
    keeps_all_but("R", &fins);
}

/// The plate's Extrude accepted without a change, at another depth and back, then saved and opened again; a copy of its
/// tab, a part derived from it and a branch. Built anew, the wall along the arc would be three, 251 mm² less in all.
#[test]
fn a_saved_plate_edited_or_copied_is_built_as_it_was() {
    let (mut ctx, path) = opened("copies");
    let depth = |ctx: &mut Ctx, depth: &str| call(ctx, "feature_edit", json!({ "tab": "A", "feature": "Extrude 1", "params": { "depth": depth } }));
    let is = |ctx: &mut Ctx, tab: &str, volume: f64, area: f64, when: &str| {
        let list = call(ctx, "query_parts", json!({ "tab": tab }));
        let p = &rows(&list, "parts")[0];
        let now = json!([p["volume"], p["surface_area"], p["faces"], p["edges"]]);
        assert!(same(&now, &json!([volume, area, 18, 48])), "{when}: {now}");
    };
    let as_it_was = |ctx: &mut Ctx, tab: &str, when: &str| is(ctx, tab, 57408.186, 22672.965, when);
    as_it_was(&mut ctx, "A", "opened");
    depth(&mut ctx, "6 mm");
    as_it_was(&mut ctx, "A", "accepted without a change");
    assert_eq!(changed("A", &held(&mut ctx, "A")), Vec::<String>::new(), "accepted without a change");
    depth(&mut ctx, "7 mm");
    is(&mut ctx, "A", 66976.217, 23262.448, "at another depth");
    depth(&mut ctx, "6 mm");
    let mut again = Ctx::new();
    call(&mut again, "document_open", json!({ "path": path }));
    as_it_was(&mut again, "A", "saved and opened again");
    assert_eq!(changed("A", &held(&mut again, "A")), Vec::<String>::new(), "saved and opened again");
    call(&mut again, "tab_duplicate", json!({ "tab": "A" }));
    as_it_was(&mut again, "A Copy 1", "a copied tab");
    call(&mut again, "tab_create", json!({ "kind": "partstudio", "name": "D" }));
    call(&mut again, "feature_add", json!({ "tab": "D", "type": "importDerived", "params": { "partStudio": "A" } }));
    as_it_was(&mut again, "D", "a derived part");
    call(&mut again, "history_create_branch", json!({ "name": "Other" }));
    as_it_was(&mut again, "A", "a branch");
}
