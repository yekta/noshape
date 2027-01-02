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
    assert_eq!([&lost[2], &lost[7], &lost[12]], ["2", "----!", "3"], "the callouts'");
    assert_eq!([&lost[4], &lost[9], &lost[14]], ["-", "-!", "-"], "the centre marks'");
    // Also in a file closed meanwhile.
    call(&mut ctx, "document_close", json!({}));
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    assert_eq!(texts(&mut ctx, FLAT), lost);
    with(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": false }));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["2", "3", "4"]));
}

/// The last part deleted and the same one inserted in its place: another instance, as live has it (hm0102-drw-fourB).
#[test]
fn a_part_inserted_for_a_deleted_one_takes_none_of_its_annotations() {
    let (mut ctx, _) = older("inserted_again");
    with(&mut ctx, "assembly_delete", "Bar <1>", json!({}));
    let lost = texts(&mut ctx, FLAT);
    assert_eq!([&lost[5], &lost[10], &lost[11], &lost[12], &lost[15]], ["50", "70!", "Ø8!", "----!", "20!"]);
    call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Bar" }));
    call(&mut ctx, "drawing_update", json!({ "drawing": FLAT }));
    assert_eq!(texts(&mut ctx, FLAT), lost);
}

/// Undone and something else inserted, a part's id is not the other's; a deleted part is the same again after Undo.
#[test]
fn undo_brings_the_same_part_back_and_never_its_id_for_another() {
    let (mut ctx, _) = older("undone");
    let bar = json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Bar" });
    let last = |ctx: &mut Ctx| call(ctx, "assembly_list", json!({ "tab": "Assembly 1" }))["instances"].as_array().unwrap().last().unwrap()["id"].clone();
    call(&mut ctx, "assembly_insert", bar.clone());
    let first = last(&mut ctx);
    call(&mut ctx, "history_undo", json!({}));
    call(&mut ctx, "history_redo", json!({}));
    assert_eq!(last(&mut ctx), first, "redone");
    call(&mut ctx, "history_undo", json!({}));
    call(&mut ctx, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1", "part": "Pin" }));
    assert_ne!(last(&mut ctx), first, "another part");
    call(&mut ctx, "history_undo", json!({}));
    with(&mut ctx, "assembly_delete", "Bar <1>", json!({}));
    call(&mut ctx, "history_undo", json!({ "tab": "Assembly 1" }));
    call(&mut ctx, "drawing_update", json!({ "drawing": FLAT }));
    assert_eq!(texts(&mut ctx, FLAT), on_their_parts(["2", "3", "4"]), "Bar is back");
}

/// A part copied and pasted is another one than any before it, also than a copy that was undone or deleted, and a copy
/// pasted for a deleted part takes none of its annotations.
#[test]
fn a_pasted_part_is_nobody_else() {
    let (mut ctx, _) = older("pasted");
    let mut ids = std::collections::HashSet::new();
    let mut paste = |ctx: &mut Ctx, to: &str| {
        call(ctx, "assembly_copy", json!({ "tab": "Assembly 1", "instances": ["Bar <1>", "Rail <1>"], "to": to }));
        let list = call(ctx, "assembly_list", json!({ "tab": to }))["instances"].clone();
        for i in list.as_array().unwrap().iter().rev().take(2) {
            assert!(ids.insert(i["id"].to_string()), "{to}: {} has an id that was another's", i["name"]);
        }
    };
    paste(&mut ctx, "Assembly 1");
    call(&mut ctx, "history_undo", json!({}));
    paste(&mut ctx, "Assembly 1");
    call(&mut ctx, "assembly_delete", json!({ "tab": "Assembly 1", "instances": ["Bar <2>", "Rail <2>"] }));
    paste(&mut ctx, "Assembly 1");
    paste(&mut ctx, "Nested");
    with(&mut ctx, "assembly_delete", "Bar <1>", json!({}));
    let lost = texts(&mut ctx, FLAT);
    assert_eq!([&lost[5], &lost[10], &lost[11], &lost[15]], ["50", "70!", "Ø8!", "20!"]);
}

/// Exported as the first thing done with it, before anything is stored with the parts' own ids.
#[test]
fn an_older_drawing_exports_nothing_as_lost() {
    for (drawing, name) in [(FLAT, "exported"), (NESTED, "exported_nested")] {
        let (mut ctx, path) = older(name);
        let red = |ctx: &mut Ctx| {
            let file = path.with_extension("pdf");
            call(ctx, "drawing_export", json!({ "drawing": drawing, "format": "PDF", "color": "color", "sheets": "current", "file": file }));
            let pdf = std::fs::read(file).unwrap();
            let at = |from: usize, what: &[u8]| pdf[from..].windows(what.len()).position(|w| w == what).map(|i| from + i);
            let (mut count, mut from) = (0, 0);
            while let Some(start) = at(from, b">>\nstream\n").map(|i| i + 10) {
                let end = at(start, b"endstream").unwrap();
                let drawn = miniz_oxide::inflate::decompress_to_vec_zlib(&pdf[start..end]).unwrap_or_default();
                count += String::from_utf8_lossy(&drawn).matches("0.867 0.322 0.157 RG").count();
                from = end;
            }
            count
        };
        assert_eq!(red(&mut ctx), 0, "{drawing}");
        if drawing == FLAT {
            with(&mut ctx, "assembly_set_state", "Rail <1>", json!({ "suppressed": true }));
            assert!(red(&mut ctx) > 0, "without the Rail");
        }
    }
}

/// Hung on the Block's length, with the Rail's edge right behind: it never takes the Rail's number.
#[test]
fn a_callout_on_a_dimension_numbers_the_measured_part_only() {
    let (mut ctx, _) = older("on_a_dimension");
    call(&mut ctx, "assembly_transform", json!({ "tab": "Assembly 1", "instance": "Rail <1>", "translation": [0, 20, 0] }));
    call(&mut ctx, "drawing_update", json!({ "drawing": FLAT }));
    let g = call(&mut ctx, "drawing_get", json!({ "drawing": FLAT, "edges": false }));
    let foot = [0, 1].map(|k| g["annotations"][0]["bounds"]["min"][k].as_f64().unwrap());
    call(&mut ctx, "drawing_callout", json!({ "drawing": FLAT, "anchor": foot, "position": [foot[0] - 30.0, foot[1] + 30.0] }));
    assert_eq!(texts(&mut ctx, FLAT).last().unwrap(), "2");
    with(&mut ctx, "assembly_set_state", "Block <1>", json!({ "suppressed": true }));
    assert_eq!(texts(&mut ctx, FLAT).last().unwrap(), "----!", "without the Block");
    with(&mut ctx, "assembly_set_state", "Block <1>", json!({ "suppressed": false }));
    assert_eq!(texts(&mut ctx, FLAT).last().unwrap(), "2", "with it again");
}

/// A callout on the middle of Rail's length, whose line runs 1.2 mm above Rail: its item number stays Rail's wherever
/// Rail and the others go, also when it was made before callouts stored such a part.
#[test]
fn a_callout_away_from_a_dimensions_ends_keeps_its_part() {
    for made_before in [false, true] {
        let (mut ctx, _) = older(&format!("middle-{made_before}"));
        call(&mut ctx, "drawing_create", json!({ "source": "Assembly 1", "template": "ISO A3", "name": "D" }));
        let view = call(&mut ctx, "drawing_insert_view", json!({ "drawing": "D", "source": "Assembly 1", "orientation": "top", "scale": 1, "position": [150, 200] }))["view"].clone();
        let min = call(&mut ctx, "drawing_get", json!({ "drawing": "D" }))["views"][0]["bounds"]["min"].clone();
        let at = |x: f64, y: f64| json!([min[0].as_f64().unwrap() + x, min[1].as_f64().unwrap() + y]);
        call(&mut ctx, "drawing_view_table", json!({ "drawing": "D", "kind": "bom", "view": view, "position": [410, 287] }));
        call(&mut ctx, "drawing_dimension", json!({ "drawing": "D", "picks": [at(47.0, 52.0)], "place": at(25.0, 53.2) }));
        call(&mut ctx, "drawing_callout", json!({ "drawing": "D", "anchor": at(15.0, 53.2), "position": at(80.0, 70.0) }));
        if made_before {
            // As v0.4.128 stored it: neither its part nor the state the drawing shows.
            let od = ctx.doc(None).unwrap();
            let d = od.session.doc.tabs.iter_mut().find(|t| t.name == "D").unwrap();
            if let TabContent::Drawing(d) = &mut d.content {
                d.sources_at = None;
            }
            od.session.commit_all("As before").unwrap();
        }
        let mut item = |tool: &str, args: Value| {
            call(&mut ctx, tool, args);
            call(&mut ctx, "drawing_update", json!({ "drawing": "D" }));
            texts(&mut ctx, "D").pop().unwrap()
        };
        let moved = |instance: &str, y: f64| json!({ "tab": "Assembly 1", "instance": instance, "translation": [0, y, 0] });
        assert_eq!(item("assembly_transform", moved("Bar <1>", 52.0)), "3", "the Bar on the dimension's line");
        assert_eq!(item("assembly_transform", moved("Rail <1>", 90.0)), "3", "Rail gone from there");
        let suppressed = |on: bool| json!({ "tab": "Assembly 1", "instances": ["Rail <1>"], "suppressed": on });
        assert_eq!(item("assembly_set_state", suppressed(true)), "----!");
        assert_eq!(item("assembly_set_state", suppressed(false)), "3");
    }
}

/// Its first view changed to a configuration without the Pin before anything was stored with the parts' own ids.
#[test]
fn an_older_drawing_keeps_to_its_parts_in_another_configuration() {
    let (mut ctx, _) = older("configured");
    call(&mut ctx, "config_add_input", json!({ "tab": "Assembly 1", "kind": "checkbox", "name": "Pinned" }));
    call(&mut ctx, "config_configure", json!({ "tab": "Assembly 1", "instance": "Pin <1>", "param": "suppressed", "input": "Pinned" }));
    call(&mut ctx, "config_set_value", json!({ "tab": "Assembly 1", "instance": "Pin <1>", "param": "suppressed", "configuration": false, "value": true }));
    call(&mut ctx, "drawing_update", json!({ "drawing": FLAT }));
    let before = texts(&mut ctx, FLAT);
    assert_eq!(before, on_their_parts(["2", "3", "4"]));
    let view = call(&mut ctx, "drawing_get", json!({ "drawing": FLAT, "edges": false }))["views"][0]["id"].clone();
    for (pinned, what) in [(false, "without the Pin"), (true, "with it again")] {
        call(&mut ctx, "drawing_change_configuration", json!({ "drawing": FLAT, "view": view, "configuration": { "Pinned": pinned } }));
        let now = texts(&mut ctx, FLAT);
        let but_items = |t: &[String]| t.iter().enumerate().filter(|(i, _)| ![2, 7, 12].contains(i)).map(|(_, t)| t.clone()).collect::<Vec<_>>();
        assert_eq!(but_items(&now), but_items(&before), "{what}");
    }
    assert_eq!(texts(&mut ctx, FLAT), before);
}

/// A drawing made before the assembly's last change, moved to another document, which has no history of that state.
#[test]
fn an_older_drawing_moved_to_another_document_keeps_to_its_parts() {
    let want = ["30", "50", "70", "40", "80", "-", "-", "-"];
    let (mut ctx, _) = older("moved_from");
    let name = format!("noshape-drawing-parts-moved-{}", std::process::id());
    let moved = call(&mut ctx, "tab_move_to_document", json!({ "tabs": [NESTED], "name": name }))["document"].clone();
    call(&mut ctx, "document_close", json!({}));
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": moved }));
    assert_eq!(texts(&mut ctx, NESTED), want);
    call(&mut ctx, "drawing_update", json!({ "drawing": NESTED }));
    assert_eq!(texts(&mut ctx, NESTED), want, "updated");
}

/// `drawing` with the numbered ids v0.4.128 would have stored.
fn numbered(ctx: &mut Ctx, drawing: &str) {
    let od = ctx.doc(None).unwrap();
    let (tab, mut d) = od.session.doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Drawing(d) if t.name == drawing => Some((t.id, d.clone())),
        _ => None,
    }).unwrap();
    let m = SheetModel::build(od, tab, d.clone(), 0, &[]);
    let places: std::collections::HashMap<_, _> = m.sources.values().flat_map(|s| s.numbered.iter().map(|(n, id)| (id.clone(), n.clone()))).collect();
    let mut count = 0;
    d.sheets[0].part_refs(&mut |_, id| if let Some(n) = places.get(id) { *id = n.clone(); count += 1; });
    assert!(count > 0, "no part id in {drawing}");
    od.session.edit_tab(tab, "Older", |c| *c = TabContent::Drawing(d)).unwrap();
}

/// A view of another document's version moved to a version whose list has one part less before it.
#[test]
fn an_older_drawing_of_a_version_keeps_to_its_parts_in_the_next() {
    let (mut ctx, library) = older("library");
    call(&mut ctx, "history_create_version", json!({ "name": "V1" }));
    call(&mut ctx, "assembly_delete", json!({ "tab": "Assembly 1", "instances": ["Pin <1>"] }));
    call(&mut ctx, "history_create_version", json!({ "name": "V2" }));
    call(&mut ctx, "document_close", json!({}));
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": library.with_file_name("uses_library.noshape") }));
    let drawing = call(&mut ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ISO A3" }))["drawing"].clone();
    let drawing = drawing.as_str().unwrap();
    let view = json!({ "drawing": drawing, "document": library, "version": "V1", "source": "Assembly 1", "orientation": "top", "scale": 1, "position": [150, 150] });
    call(&mut ctx, "drawing_insert_view", view);
    let corner = call(&mut ctx, "drawing_get", json!({ "drawing": drawing }))["views"][0]["bounds"]["min"].clone();
    let at = |x: f64, y: f64| [corner[0].as_f64().unwrap() + x, corner[1].as_f64().unwrap() + y];
    for (length, y) in [(30.0, 20.0), (50.0, 40.0), (70.0, 60.0)] {
        call(&mut ctx, "drawing_dimension", json!({ "drawing": drawing, "picks": [at(length - 3.0, y + 12.0)], "place": at(length / 2.0, y + 15.0) }));
    }
    assert_eq!(texts(&mut ctx, drawing), ["30", "50", "70"]);
    numbered(&mut ctx, drawing);
    assert_eq!(texts(&mut ctx, drawing), ["30", "50", "70"], "as v0.4.128 stored it");
    call(&mut ctx, "drawing_update_references", json!({ "drawing": drawing }));
    assert_eq!(texts(&mut ctx, drawing), ["30", "50", "70"], "at V2, without the Pin");
}
