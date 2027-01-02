//! A drawing's annotations and view settings stay on the instance they were put on, whatever happens to the others.

use noshape_model::TabContent;
use noshape_ops::drawing::SheetModel;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};
use std::path::PathBuf;

const FLAT: &str = "Assembly 1 Drawing 1";
const NESTED: &str = "Nested Drawing 1";

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

/// Saved by v0.4.128, which knew an instance by its place in the list. "Assembly 1": Pin, Block, Rail, Bar (10, 30, 50
/// and 70 mm long), 20 mm apart, on a drawing with every kind of annotation and view setting. "Nested": a Pin,
/// Assembly 1 in it and a Block patterned three times; its Pin was suppressed after its drawing was made.
fn older(name: &str) -> (Ctx, PathBuf) {
    let dir = std::env::temp_dir().join(format!("noshape-drawing-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.noshape"));
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/assembly-drawings-v0.4.128.noshape"), &path).unwrap();
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    (ctx, path)
}

/// Each annotation's text; a lost one's with "!".
fn texts(ctx: &mut Ctx, drawing: &str) -> Vec<String> {
    let g = call(ctx, "drawing_get", json!({ "drawing": drawing, "edges": false }));
    let text = |a: &Value| format!("{}{}", a["text"].as_str().unwrap_or("-"), if a["lost"].is_array() { "!" } else { "" });
    g["annotations"].as_array().unwrap().iter().map(text).collect()
}

fn with(ctx: &mut Ctx, tool: &str, instance: &str, more: Value) {
    let mut args = json!({ "tab": "Assembly 1", "instances": [instance] });
    args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    call(ctx, tool, args);
    call(ctx, "drawing_update", json!({ "drawing": FLAT }));
}

/// Everything on the sheet but the BOM's rows, as drawn.
fn drawn(ctx: &mut Ctx) -> Vec<String> {
    let od = ctx.doc(None).unwrap();
    let (tab, drawing) = od.session.doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Drawing(d) if t.name == FLAT => Some((t.id, d.clone())),
        _ => None,
    }).unwrap();
    let m = SheetModel::build(od, tab, drawing, 0, &[]);
    let g = &m.built.as_ref().unwrap().geometry;
    let at = |p: &[f64; 2]| p.map(|x| (x * 1e3).round() as i64);
    let mut out: Vec<String> = g.lines.iter().map(|l| format!("{:?} {:?}", l.style, l.points.iter().map(at).collect::<Vec<_>>())).collect();
    out.extend(g.texts.iter().filter(|t| t.pos[0] < 300.0).map(|t| format!("{} {:?}", t.text, at(&t.pos))));
    out.sort();
    out
}

/// The drawing's annotations on Block, Rail and Bar (a length, a diameter, an item number, a note's leader and a centre
/// mark each), the distance of Rail and Bar, a tolerance on Rail and a datum on Bar.
fn on_their_parts(items: [&str; 3]) -> Vec<String> {
    let part = |l: &str, d: &str, item: &str, n: &str| [l, d, item, n, "-"].map(String::from);
    let mut out = [part("30", "Ø4", items[0], "note Block"), part("50", "Ø6", items[1], "note Rail"), part("70", "Ø8", items[2], "note Bar")].concat();
    out.extend(["20", "⌖ 0.1", "A"].map(String::from));
    out
}

#[test]
fn an_older_drawing_keeps_to_its_parts() {
    let (mut ctx, _) = older("older");
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["2", "3", "4"]));
    let before = drawn(&mut ctx);
    with(&mut ctx, "assembly_move_instance", "Pin <1>", json!({ "before": "end" }));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["1", "2", "3"]), "the Pin moved to the end of the list");
    let numbers = |v: &[String]| v.iter().filter(|l| !l.starts_with(['1', '2', '3', '4'])).cloned().collect::<Vec<_>>();
    assert_eq!(numbers(&drawn(&mut ctx)), numbers(&before), "nothing but the item numbers changes");
    with(&mut ctx, "assembly_set_state", "Pin <1>", json!({ "suppressed": true }));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["1", "2", "3"]), "the Pin suppressed");
    with(&mut ctx, "assembly_delete", "Pin <1>", json!({}));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["1", "2", "3"]), "the Pin deleted");
}

/// Its parts are those of the state it was made from, also when the list has changed since.
#[test]
fn an_older_drawing_out_of_date_keeps_to_its_parts() {
    let want = ["30", "50", "70", "40", "80", "-", "-", "-"];
    let (mut ctx, _) = older("older_ood");
    assert_eq!(texts(&mut ctx, NESTED), want);
    call(&mut ctx, "drawing_update", json!({ "drawing": NESTED }));
    assert_eq!(texts(&mut ctx, NESTED), want, "the subassembly's parts and the pattern's copies");
    // Updated before anything drew it, then looked at.
    let (mut ctx, _) = older("older_updated_first");
    call(&mut ctx, "drawing_update", json!({ "drawing": NESTED }));
    call(&mut ctx, "assembly_delete", json!({ "tab": "Nested", "instances": ["Pin <1>"] }));
    call(&mut ctx, "drawing_update", json!({ "drawing": NESTED }));
    assert_eq!(texts(&mut ctx, NESTED), want);
}

/// A suppressed part's annotations are lost and keep their values; they find it again when it comes back.
#[test]
fn a_suppressed_parts_annotations_are_lost_until_it_is_back() {
    let (mut ctx, path) = older("suppressed");
    with(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": true }));
    let lost = texts(&mut ctx, FLAT);
    assert_eq!([&lost[0], &lost[1], &lost[10], &lost[11]], ["30", "Ø4", "70", "Ø8"], "the other parts'");
    assert_eq!([&lost[5], &lost[6], &lost[15], &lost[16]], ["50!", "Ø6!", "20!", "⌖ 0.1!"], "Rail's");
    // Also in a file closed meanwhile.
    call(&mut ctx, "document_close", json!({}));
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    assert_eq!(texts(&mut ctx, FLAT), lost);
    with(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": false }));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["2", "3", "4"]));
}
