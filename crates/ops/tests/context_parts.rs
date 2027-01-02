//! What a Part Studio takes from its assembly's context stays on the part and the face it was taken from, whatever
//! happens to the assembly before Update context.

use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

const STUDIO: &str = "Part Studio 2";

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

/// Saved by v0.4.128: Pin, Block, Rail and Bar (10, 30, 50 and 70 mm long, 12 wide, 10 high), 20 mm apart along Y. In
/// their context a cover on the Rail's top (Use, Extrude 3 mm), and the sketch "Two edges": the Rail's and the Bar's.
/// `updated`: with its context updated once, so that it's a snapshot of today's.
fn cover(name: &str, updated: bool) -> Ctx {
    let dir = std::env::temp_dir().join(format!("noshape-context-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}-{updated}.noshape"));
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/context-v0.4.128.noshape"), &path).unwrap();
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    if updated {
        update(&mut ctx);
    }
    ctx
}

fn update(ctx: &mut Ctx) {
    call(ctx, "context_update", json!({ "tab": STUDIO, "context": "Context 1" }));
}

fn of(ctx: &mut Ctx, tool: &str, instance: &str, more: Value) {
    let mut args = json!({ "tab": "Assembly 1", "instances": [instance] });
    args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    call(ctx, tool, args);
}

fn mm(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| (x.as_f64().unwrap() * 100.0).round() as i64).collect()
}

/// The corners of boxes, the ends of lines and the features' status.
type Made = (Vec<[Vec<i64>; 2]>, Vec<[Vec<i64>; 2]>, Vec<String>);

/// The cover's box and the lines of "Two edges" (1/100 mm), and each feature's status.
fn made(ctx: &mut Ctx) -> Made {
    let parts = call(ctx, "query_parts", json!({ "tab": STUDIO }));
    let boxes = parts["parts"].as_array().unwrap().iter().map(|p| ["min", "max"].map(|m| mm(&p["bounding_box"][m]))).collect();
    let sketch = call(ctx, "sketch_get", json!({ "tab": STUDIO, "sketch": "Two edges" }));
    let lines = sketch["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").map(|e| ["start", "end"].map(|m| mm(&e[m]))).collect();
    let list = call(ctx, "feature_list", json!({ "tab": STUDIO }));
    (boxes, lines, list["features"].as_array().unwrap().iter().map(|f| f["status"].as_str().unwrap().to_string()).collect())
}

fn on_the_rail(top: i64) -> [Vec<i64>; 2] {
    [vec![0, 4000, top], vec![5000, 5200, top + 300]]
}

fn untouched() -> Made {
    (vec![on_the_rail(1000)], vec![[vec![0, 4000], vec![5000, 4000]], [vec![0, 7200], vec![7000, 7200]]], vec!["Ok".to_string(); 3])
}

#[test]
fn update_context_keeps_to_the_parts_whatever_goes_before_them() {
    type Act = fn(&mut Ctx);
    let acts: [(&str, Act); 6] = [
        ("nothing", |_| ()),
        ("hidden", |c| of(c, "assembly_set_state", "Pin <1>", json!({ "hidden": true }))),
        ("suppressed", |c| of(c, "assembly_set_state", "Pin <1>", json!({ "suppressed": true }))),
        ("deleted", |c| of(c, "assembly_delete", "Pin <1>", json!({}))),
        ("moved", |c| of(c, "assembly_move_instance", "Pin <1>", json!({ "before": "end" }))),
        ("its_own_part_hidden", |c| of(c, "assembly_set_state", "Rail <1>", json!({ "hidden": true }))),
    ];
    for updated in [false, true] {
        for (name, act) in &acts {
            let mut ctx = cover(name, updated);
            assert_eq!(made(&mut ctx), untouched(), "as opened");
            act(&mut ctx);
            update(&mut ctx);
            assert_eq!(made(&mut ctx), untouched(), "{name}, updated before: {updated}");
            update(&mut ctx);
            assert_eq!(made(&mut ctx), untouched(), "{name}, updated twice");
            call(&mut ctx, "history_undo", json!({}));
            call(&mut ctx, "history_undo", json!({}));
            assert_eq!(made(&mut ctx), untouched(), "{name}, both undone");
        }
    }
}

/// A part that's suppressed or deleted loses what was taken from it, and only that; back again, it's found.
#[test]
fn update_context_loses_a_suppressed_part_until_it_is_back() {
    for updated in [false, true] {
        let mut ctx = cover("lost", updated);
        of(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": true }));
        update(&mut ctx);
        let (boxes, lines, status) = made(&mut ctx);
        assert!(boxes.iter().all(|b| *b == on_the_rail(1000)), "not on another part: {boxes:?}");
        assert!(lines.contains(&untouched().1[1]), "the Bar's edge: {lines:?}");
        assert!(status[0] != "Ok" && status[2] != "Ok", "{status:?}");
        let parts = |ctx: &mut Ctx| call(ctx, "context_list", json!({ "tab": STUDIO }))["contexts"][0]["instances"].as_array().unwrap().len();
        assert_eq!(parts(&mut ctx), 3);
        // Another Update while it's gone, and one after, the file closed between them.
        update(&mut ctx);
        let path = call(&mut ctx, "document_info", json!({}))["path"].clone();
        call(&mut ctx, "document_close", json!({}));
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_open", json!({ "path": path }));
        of(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": false }));
        update(&mut ctx);
        assert_eq!(made(&mut ctx), untouched());
        assert_eq!(parts(&mut ctx), 4);
    }
}

/// The Rail itself changed: the cover stays on its top face, also when it has other faces before that one now.
#[test]
fn update_context_keeps_to_the_face() {
    for updated in [false, true] {
        let mut ctx = cover("face", updated);
        call(&mut ctx, "feature_edit", json!({ "tab": "Part Studio 1", "feature": "Rail", "params": { "depth": "20 mm" } }));
        update(&mut ctx);
        assert_eq!(made(&mut ctx).0, [on_the_rail(2000)]);
        // Two of the Rail's upright edges rounded: faces more, the top's outline another.
        let edges = call(&mut ctx, "query_entities", json!({ "tab": "Part Studio 1", "kind": "edges", "direction": [0, 0, 1] }));
        let rail: Vec<Value> = edges["edges"].as_array().unwrap().iter().filter(|e| mm(&e["midpoint"]) == [5000, 0, 1000] || mm(&e["midpoint"]) == [5000, 1200, 1000]).map(|e| e["id"].clone()).collect();
        assert_eq!(rail.len(), 2);
        call(&mut ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "fillet", "params": { "entities": rail, "radius": "2 mm" } }));
        update(&mut ctx);
        let (boxes, _, status) = made(&mut ctx);
        assert_eq!(boxes, [on_the_rail(2000)], "{status:?}");
    }
}
