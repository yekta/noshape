//! A drawing is out of date when something its model is made from changed, in whichever tab, and only then.

use noshape_model::TabContent;
use noshape_model::file_tab::FileTab;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};
use std::path::PathBuf;

const MODELS: [&str; 3] = ["Part Studio 1", "Assembly 1", "Top"];

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("noshape-drawing-stale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// A peg as high as `height` says, in millimetres.
fn peg(height: &str) -> String {
    format!(
        r#"FeatureScript 2679;
import(path : "onshape/std/common.fs", version : "2679.0");
annotation {{ "Feature Type Name" : "Peg" }}
export const peg = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {{ annotation {{ "Name" : "Sizes" }} definition.sizes is TableData; }}
    {{ fCuboid(context, id + "c", {{ "corner1" : vector(0, 50, 0) * millimeter, "corner2" : vector(8, 58, {height}) * millimeter }}); }});
"#
    )
}

/// "Source": a block `#Height` high. "Middle" derives it, Part Studio 1 derives Middle, Assembly 1 holds Part Studio 1
/// and Top holds Assembly 1; a drawing each of the last three.
fn document(name: &str) -> (Ctx, PathBuf) {
    let path = scratch(name);
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    let c = &mut ctx;
    call(c, "document_create", json!({ "path": path }));
    call(c, "tab_create", json!({ "kind": "variablestudio", "name": "Sizes" }));
    for name in ["Base", "Gap"] {
        call(c, "variable_create", json!({ "tab": "Sizes", "name": name, "kind": "LENGTH", "value": "5 mm" }));
    }
    call(c, "tab_create", json!({ "kind": "variablestudio", "name": "More sizes" }));
    call(c, "variable_insert_studio", json!({ "tab": "More sizes", "studio": "Sizes" }));
    call(c, "variable_create", json!({ "tab": "More sizes", "name": "Height", "kind": "LENGTH", "value": "#Base * 2" }));
    call(c, "tab_create", json!({ "kind": "partstudio", "name": "Source" }));
    call(c, "variable_insert_studio", json!({ "tab": "Source", "studio": "More sizes" }));
    let sketch = call(c, "sketch_create", json!({ "tab": "Source", "plane": "plane:top" }))["sketch"].clone();
    let r = call(c, "sketch_draw", json!({ "tab": "Source", "sketch": sketch, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [10, 12]] }] }));
    call(c, "feature_add", json!({ "tab": "Source", "type": "extrude", "name": "Block", "params": { "entities": [r["regions"][0]["id"]], "depth": "#Height", "operationType": "NEW" } }));
    call(c, "tab_create", json!({ "kind": "partstudio", "name": "Middle" }));
    call(c, "feature_add", json!({ "tab": "Middle", "type": "importDerived", "params": { "partStudio": "Source" } }));
    call(c, "feature_add", json!({ "tab": "Part Studio 1", "type": "importDerived", "params": { "partStudio": "Middle" } }));
    call(c, "assembly_insert", json!({ "tab": "Assembly 1", "source": "Part Studio 1" }));
    call(c, "tab_create", json!({ "kind": "assembly", "name": "Top" }));
    call(c, "assembly_insert", json!({ "tab": "Top", "source": "Assembly 1" }));
    for model in MODELS {
        call(c, "drawing_create", json!({ "source": model, "template": "ISO A3", "suggested_views": true, "name": format!("of {model}") }));
    }
    (ctx, path)
}

/// Whether each drawing is out of date, and the height its front view then shows once updated, in millimetres.
fn updated(ctx: &mut Ctx) -> [(bool, f64); 3] {
    MODELS.map(|model| {
        let args = json!({ "drawing": format!("of {model}"), "edges": false });
        let stale = call(ctx, "drawing_get", args.clone())["out_of_date"] == true;
        call(ctx, "drawing_update", json!({ "drawing": args["drawing"] }));
        let g = call(ctx, "drawing_get", args);
        assert_eq!(g["out_of_date"], false, "{model}, just updated");
        let front = &g["views"][0];
        let y = |end: &str| front["bounds"][end][1].as_f64().unwrap();
        (stale, ((y("max") - y("min")) / front["scale"].as_f64().unwrap_or(1.0) * 10.0).round() / 10.0)
    })
}

fn all(stale: bool, height: f64) -> [(bool, f64); 3] {
    [(stale, height); 3]
}

fn tab(ctx: &mut Ctx, name: &str) -> noshape_model::document::TabId {
    ctx.doc(None).unwrap().session.doc.tabs.iter().find(|t| t.name == name).unwrap().id
}

/// Replaces the file `name` in the open document, as Update… on its tab does.
fn replace_file(ctx: &mut Ctx, name: &str, bytes: &[u8]) {
    let id = tab(ctx, name);
    let file = TabContent::File(FileTab::new(name, bytes, 0));
    ctx.doc(None).unwrap().session.edit_tab(id, "Update file", |t| *t = file).unwrap();
}

#[test]
fn a_variable_or_a_derived_source_makes_every_drawing_out_of_date() {
    let (mut ctx, path) = document("sources.noshape");
    let c = &mut ctx;
    assert_eq!(updated(c), all(false, 10.0), "as made");
    call(c, "variable_set", json!({ "tab": "Sizes", "variable": "Base", "value": "8 mm" }));
    assert_eq!(updated(c), all(true, 16.0), "a variable of a Variable Studio inserted into another one");
    call(c, "variable_set", json!({ "tab": "More sizes", "variable": "Height", "value": "#Base * 3" }));
    assert_eq!(updated(c), all(true, 24.0), "the variable itself");
    call(c, "feature_edit", json!({ "tab": "Source", "feature": "Block", "params": { "depth": "#Height + 1 mm" } }));
    assert_eq!(updated(c), all(true, 25.0), "a feature two Derived back");

    call(c, "variable_set", json!({ "tab": "Sizes", "variable": "Gap", "value": "33 mm" }));
    call(c, "tab_create", json!({ "kind": "partstudio", "name": "Other" }));
    call(c, "feature_add", json!({ "tab": "Other", "type": "importDerived", "params": { "partStudio": "Source" } }));
    assert_eq!(updated(c), all(false, 25.0), "a variable and a Part Studio none of them uses");

    call(c, "variable_set", json!({ "tab": "Sizes", "variable": "Base", "value": "9 mm" }));
    call(c, "history_undo", json!({}));
    assert_eq!(updated(c), all(false, 25.0), "changed and undone");

    call(c, "document_close", json!({}));
    call(c, "document_open", json!({ "path": path }));
    assert_eq!(updated(c), all(false, 25.0), "opened again");
}

#[test]
fn an_assemblys_own_variable_makes_the_drawings_of_it_out_of_date() {
    let (mut ctx, _) = document("pattern.noshape");
    let c = &mut ctx;
    call(c, "variable_insert_studio", json!({ "tab": "Assembly 1", "studio": "Sizes" }));
    let inst = call(c, "assembly_list", json!({ "tab": "Assembly 1" }))["instances"][0]["name"].clone();
    let edges = call(c, "assembly_entities", json!({ "tab": "Assembly 1", "instance": inst, "kind": "edges" }));
    let up = edges["edges"].as_array().unwrap().iter().find(|e| e["direction"][2].as_f64().is_some_and(|z| z.abs() > 0.9)).unwrap()["id"].clone();
    call(c, "assembly_pattern", json!({ "tab": "Assembly 1", "kind": "linear", "seeds": [inst], "direction": { "instance": inst, "entity": up }, "distance": "#Gap * 4", "count": 2 }));
    assert_eq!(updated(c), [(false, 10.0), (true, 30.0), (true, 30.0)], "a pattern added");
    call(c, "variable_set", json!({ "tab": "Sizes", "variable": "Gap", "value": "6 mm" }));
    assert_eq!(updated(c), [(false, 10.0), (true, 34.0), (true, 34.0)], "the variable of its distance");
}

#[test]
fn a_custom_feature_or_its_file_makes_every_drawing_out_of_date() {
    let (mut ctx, _) = document("custom.noshape");
    let c = &mut ctx;
    let csv = scratch("sizes.csv");
    std::fs::write(&csv, "30,1\n").unwrap();
    call(c, "import_files", json!({ "files": [csv] }));
    std::fs::write(scratch("other.csv"), "1,1\n").unwrap();
    call(c, "import_files", json!({ "files": [scratch("other.csv")] }));
    call(c, "tab_create", json!({ "kind": "featurestudio", "name": "Pegs" }));
    call(c, "featurestudio_edit", json!({ "tab": "Pegs", "source": peg("definition.sizes.csvData[0]") }));
    call(c, "featurestudio_commit", json!({ "tab": "Pegs" }));
    let (pegs, file) = (tab(c, "Pegs"), tab(c, "sizes.csv"));
    call(c, "feature_add", json!({ "tab": "Source", "type": format!("custom:{pegs}:peg"), "params": { "sizes": file.to_string() } }));
    assert_eq!(updated(c), all(true, 30.0), "a custom feature added");

    call(c, "tab_create", json!({ "kind": "assembly", "name": "Itself" }));
    call(c, "assembly_insert", json!({ "tab": "Itself", "source": "Source" }));
    let volume = |c: &mut Ctx| call(c, "assembly_mass_properties", json!({ "tab": "Itself" }))["volume"].clone();
    let before = volume(c);
    replace_file(c, "sizes.csv", b"40,1\n");
    assert_ne!(volume(c), before, "an assembly of the part itself");
    assert_eq!(updated(c), all(true, 40.0), "the file it reads");
    replace_file(c, "other.csv", b"2,2\n");
    assert_eq!(updated(c), all(false, 40.0), "another file");

    call(c, "featurestudio_edit", json!({ "tab": "Pegs", "source": peg("definition.sizes.csvData[0] + 5") }));
    assert_eq!(updated(c), all(false, 40.0), "code not committed yet");
    call(c, "featurestudio_commit", json!({ "tab": "Pegs" }));
    assert_eq!(updated(c), all(true, 45.0), "its code");
}
