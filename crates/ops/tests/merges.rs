//! Merging a workspace: what only one side added or changed is there afterwards, from both sides, on its own parts.

use noshape_model::TabContent;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

const PARTS: &str = "Part Studio 1";
const ASSEMBLY: &str = "Assembly 1";

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

fn document(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("noshape-merges-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}.noshape"))
}

/// Saved by v0.4.128, which counted an assembly's items up, in each workspace by itself. Main and B1 each inserted a part
/// into "Assembly 1" (a Base, a Cube), fastened it to the origin and added a folder, a named position, an exploded view, a
/// mate connector, a pattern of the part, a Part Studio in context with a lid on it, a configuration row and an input, all
/// with an "A" or a "B" in their names. B1 renamed Cube to Dice, made it red, hid its new part in "Top" and dimensioned it
/// in the drawing "D"; Main made Base of aluminium.
fn branches(name: &str) -> Ctx {
    let path = document(name);
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/branches-v0.4.128.noshape"), &path).unwrap();
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_open", json!({ "path": path }));
    ctx
}

fn switch(ctx: &mut Ctx, branch: &str) {
    call(ctx, "history_switch_branch", json!({ "branch": branch }));
}

fn names(list: &Value) -> Vec<String> {
    let mut out: Vec<String> = list.as_array().unwrap().iter().map(|i| i["name"].as_str().or(i.as_str()).unwrap().to_string()).collect();
    out.sort();
    out
}

fn by_name<'a>(list: &'a Value, name: &str) -> &'a Value {
    list.as_array().unwrap().iter().find(|i| i["name"] == name).unwrap_or_else(|| panic!("no {name} in {list}"))
}

/// Everything both sides did is there, each on the part it was done to.
fn has_both(ctx: &mut Ctx, what: &str) {
    let asm = call(ctx, "assembly_list", json!({ "tab": ASSEMBLY }));
    assert_eq!(names(&asm["instances"]), ["Base <1>", "Base <2>", "Base <3>", "Cube <1>", "Cube <2>", "Cube <3>", "Cube <4>"], "{what}");
    for (x, part, copy) in [("A", "Base <2>", "Base <3>"), ("B", "Cube <3>", "Cube <4>")] {
        let (part, copy) = (&by_name(&asm["instances"], part)["id"], &by_name(&asm["instances"], copy)["id"]);
        let mate = by_name(&asm["mates"], &format!("Mate {x}"));
        assert_eq!((&mate["a"], &mate["ok"]), (part, &json!(true)), "{what}: Mate {x}");
        let pattern = by_name(&asm["patterns"], &format!("Pattern {x}"));
        assert_eq!((&pattern["seeds"], &pattern["instances"]), (&json!([part]), &json!([copy])), "{what}: Pattern {x}");
    }
    assert_eq!((&by_name(&asm["folders"], "Folder A")["instances"], &by_name(&asm["folders"], "Folder B")["instances"]), (&json!(["Base <1>"]), &json!(["Cube <1>"])), "{what}");
    assert_eq!(names(&asm["named_positions"]), ["Position A", "Position B"], "{what}");
    assert_eq!(names(&asm["exploded_views"]), ["Explode A", "Explode B"], "{what}");
    let ids: std::collections::HashSet<String> = ["instances", "mates", "patterns", "folders"].iter().flat_map(|k| asm[k].as_array().unwrap()).map(|i| i["id"].to_string()).collect();
    assert_eq!(ids.len(), 7 + 2 + 2 + 2, "{what}: two items with one id");

    let top = call(ctx, "assembly_list", json!({ "tab": "Top" }));
    let hidden: Vec<&str> = top["occurrences"].as_array().unwrap().iter().filter(|o| o["hidden"] == true).map(|o| o["path"].as_str().unwrap()).collect();
    assert_eq!(hidden, ["Assembly 1 <1> > Cube <3>"], "{what}");

    let config = call(ctx, "config_list", json!({ "tab": PARTS }));
    assert_eq!(names(&config["inputs"]), ["InA", "InB", "Size"], "{what}");
    assert_eq!(names(&by_name(&config["inputs"], "Size")["configurations"]), ["A", "B", "Default", "M"], "{what}");
    let parts = call(ctx, "query_parts", json!({ "tab": PARTS }))["parts"].clone();
    assert_eq!((&by_name(&parts, "Base")["material"], &by_name(&parts, "Dice")["color"]), (&json!("Aluminum - 6061"), &json!("#ff0000")), "{what}");

    for (lid, volume) in [("Lid A", 3600.0), ("Lid B", 1200.0)] {
        call(ctx, "context_update", json!({ "tab": lid, "context": "Context 1" }));
        let parts = call(ctx, "query_parts", json!({ "tab": lid }))["parts"].clone();
        assert!((parts[0]["volume"].as_f64().unwrap() - volume).abs() < 1e-3, "{what}: {lid}: {parts}");
    }
    for updated in [false, true] {
        if updated {
            call(ctx, "drawing_update", json!({ "drawing": "D" }));
        }
        let drawing = call(ctx, "drawing_get", json!({ "drawing": "D", "edges": false }));
        let dimensions: Vec<(&str, bool)> = drawing["annotations"].as_array().unwrap().iter().map(|a| (a["text"].as_str().unwrap(), a["lost"].is_array())).collect();
        assert_eq!(dimensions, [("20", false), ("60", false)], "{what}, updated: {updated}");
    }
}

#[test]
fn both_sides_items_counted_alike_stay_apart() {
    let mut ctx = branches("counted");
    call(&mut ctx, "history_merge", json!({ "branch": "B1" }));
    has_both(&mut ctx, "B1 in Main");
}

fn fixed(ctx: &mut Ctx) -> Vec<String> {
    let asm = call(ctx, "assembly_list", json!({ "tab": ASSEMBLY }));
    asm["instances"].as_array().unwrap().iter().filter(|i| i["fixed"] == true).map(|i| i["name"].as_str().unwrap().to_string()).collect()
}

fn fix(ctx: &mut Ctx, instance: &str) {
    call(ctx, "assembly_set_state", json!({ "tab": ASSEMBLY, "instances": [instance], "fixed": true }));
}

/// What a first merge told apart is known again in the next ones, in both directions.
#[test]
fn a_second_merge_changes_the_items_of_the_first() {
    let mut ctx = branches("again");
    call(&mut ctx, "history_merge", json!({ "branch": "B1" }));
    fix(&mut ctx, "Base <2>");
    switch(&mut ctx, "B1");
    fix(&mut ctx, "Cube <3>");
    switch(&mut ctx, "Main");
    call(&mut ctx, "history_merge", json!({ "branch": "B1" }));
    has_both(&mut ctx, "B1 in Main again");
    assert_eq!(fixed(&mut ctx), ["Base <2>", "Cube <3>"]);
    switch(&mut ctx, "B1");
    fix(&mut ctx, "Cube <1>");
    call(&mut ctx, "history_merge", json!({ "branch": "Main" }));
    has_both(&mut ctx, "Main in B1");
    assert_eq!(fixed(&mut ctx), ["Cube <1>", "Base <2>", "Cube <3>"]);
}

/// B1's items come into Main once, whether by B1 itself or by a branch of it.
#[test]
fn a_branch_of_a_branch_brings_the_same_items() {
    for order in [["B2", "B1"], ["B1", "B2"]] {
        let mut ctx = branches(&format!("nested-{}", order[0]));
        switch(&mut ctx, "B1");
        call(&mut ctx, "history_create_branch", json!({ "name": "B2" }));
        switch(&mut ctx, "Main");
        for branch in order {
            call(&mut ctx, "history_merge", json!({ "branch": branch }));
            has_both(&mut ctx, &format!("{branch} of {order:?}"));
        }
    }
}

/// A pattern both sides made longer has each of its copies once, and as many as the source says.
#[test]
fn a_pattern_made_longer_on_both_sides_has_each_copy_once() {
    for (theirs, copies) in [(4, 3), (6, 5)] {
        let mut ctx = branches(&format!("longer{theirs}"));
        call(&mut ctx, "history_create_branch", json!({ "name": "B2" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": ASSEMBLY, "source": PARTS, "part": "Cube" }));
        call(&mut ctx, "assembly_pattern", json!({ "tab": ASSEMBLY, "edit": "Pattern A", "count": theirs }));
        switch(&mut ctx, "Main");
        call(&mut ctx, "assembly_pattern", json!({ "tab": ASSEMBLY, "edit": "Pattern A", "count": 4 }));
        call(&mut ctx, "history_merge", json!({ "branch": "B2" }));
        let asm = call(&mut ctx, "assembly_list", json!({ "tab": ASSEMBLY }));
        assert_eq!(by_name(&asm["patterns"], "Pattern A")["instances"].as_array().unwrap().len(), copies, "{theirs}: {asm}");
        assert_eq!(asm["instances"].as_array().unwrap().len(), 3 + 1 + copies + 1, "{theirs}: {}", asm["instances"]);
    }
}

/// Both sides' first exploded views and positions are called alike: the source's are there too, under its name.
#[test]
fn what_both_sides_called_alike_is_there_twice() {
    let mut ctx = branches("alike");
    for (branch, part, x) in [("Main", "Base <1>", 100.0), ("B1", "Cube <1>", 200.0)] {
        switch(&mut ctx, branch);
        call(&mut ctx, "assembly_transform", json!({ "tab": ASSEMBLY, "instance": part, "translation": [x, 0, 0] }));
        call(&mut ctx, "assembly_named_position", json!({ "tab": ASSEMBLY, "action": "add", "name": "P" }));
    }
    for _ in 0..2 {
        switch(&mut ctx, "Main");
        call(&mut ctx, "history_merge", json!({ "branch": "B1" }));
        let asm = call(&mut ctx, "assembly_list", json!({ "tab": ASSEMBLY }));
        assert_eq!(names(&asm["named_positions"]), ["P", "P (B1)", "Position A", "Position B"]);
        switch(&mut ctx, "B1");
        fix(&mut ctx, "Cube <3>");
    }
}

/// A drawing's view goes on showing its exploded view or position when the merge puts others before it in the list.
#[test]
fn a_drawing_view_keeps_its_exploded_view_and_its_position() {
    let mut ctx = branches("views");
    for (branch, x) in [("Main", "A"), ("B1", "B")] {
        switch(&mut ctx, branch);
        for (k, shown) in ["Explode", "Position"].iter().enumerate() {
            let drawing = call(&mut ctx, "drawing_create", json!({ "source": ASSEMBLY, "template": "ISO A3", "name": format!("{shown} {x}") }));
            call(&mut ctx, "drawing_insert_view", json!({ "drawing": drawing["drawing"], "source": ASSEMBLY, "position": [100 + k, 120], "explode_position": format!("{shown} {x}") }));
        }
    }
    switch(&mut ctx, "Main");
    call(&mut ctx, "history_merge", json!({ "branch": "B1" }));
    let doc = ctx.doc(None).unwrap().doc().clone();
    let Some(TabContent::Assembly(asm)) = doc.tabs.iter().find(|t| t.name == ASSEMBLY).map(|t| &t.content) else { panic!("no {ASSEMBLY}") };
    for shown in ["Explode A", "Position A", "Explode B", "Position B"] {
        let Some(TabContent::Drawing(d)) = doc.tabs.iter().find(|t| t.name == shown).map(|t| &t.content) else { panic!("no drawing {shown}") };
        let v = &d.sheets[0].views[0];
        let names = (v.explode.as_ref().map(|k| &asm.exploded_views[asm.exploded_view_at(k).unwrap()].name), v.named_position.as_ref().map(|k| &asm.named_positions[asm.named_position_at(k).unwrap()].name));
        assert_eq!(names.0.or(names.1).map(String::as_str), Some(shown));
    }
}

/// Live hm0102-doc-mergeall: both sides' changes to a part, a list, an assembly and a Variable Studio are kept, Main's new
/// things before the source's; where both changed the same, the source's is, and the answer names it.
#[test]
fn what_both_changed_is_the_sources_and_everything_else_is_kept() {
    let mut ctx = branches("live");
    call(&mut ctx, "tab_create", json!({ "kind": "variablestudio", "name": "V" }));
    call(&mut ctx, "variable_create", json!({ "tab": "V", "name": "W", "value": "10 mm" }));
    call(&mut ctx, "history_create_branch", json!({ "name": "C" }));
    for (branch, color, value, part, option, variable) in [("C", "#00ff00", "12 mm", "Cube", "XL", "B"), ("Main", "#ff0000", "11 mm", "Base", "L", "A")] {
        switch(&mut ctx, branch);
        call(&mut ctx, "part_set_appearance", json!({ "tab": PARTS, "parts": ["Cube"], "color": color }));
        call(&mut ctx, "variable_set", json!({ "tab": "V", "name": "W", "value": value }));
        call(&mut ctx, "variable_create", json!({ "tab": "V", "name": variable, "value": "1 mm" }));
        call(&mut ctx, "assembly_insert", json!({ "tab": ASSEMBLY, "source": PARTS, "part": part }));
        call(&mut ctx, "config_add_option", json!({ "tab": PARTS, "input": "Size", "name": option }));
    }
    call(&mut ctx, "part_rename", json!({ "tab": PARTS, "part": "Base", "name": "Foot" }));
    let merged = call(&mut ctx, "history_merge", json!({ "branch": "C" }));
    assert_eq!(merged["dropped"], json!(["Part Studio 1: Cube", "V: W"]), "{merged}");
    assert_eq!(merged["message"], "Merged C into Main. Where both had changed the same, C's version is kept: Part Studio 1: Cube, V: W.");
    let listed = |list: &Value| list.as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let parts = call(&mut ctx, "query_parts", json!({ "tab": PARTS }))["parts"].clone();
    assert_eq!((listed(&parts), &by_name(&parts, "Cube")["color"]), (vec!["Foot".to_string(), "Cube".to_string()], &json!("#00ff00")));
    let variables = call(&mut ctx, "variable_list", json!({ "tab": "V" }))["variables"].clone();
    assert_eq!((listed(&variables), variables[0]["value"].as_str().or(variables[0]["expression"].as_str())), (["#W", "#A", "#B"].map(String::from).to_vec(), Some("12 mm")), "{variables}");
    let instances = listed(&call(&mut ctx, "assembly_list", json!({ "tab": ASSEMBLY }))["instances"]);
    assert_eq!(instances[instances.len() - 2..], ["Base <4>", "Cube <3>"], "{instances:?}");
    let sizes = listed(&by_name(&call(&mut ctx, "config_list", json!({ "tab": PARTS }))["inputs"], "Size")["configurations"]);
    assert_eq!(sizes[sizes.len() - 2..], ["L", "XL"], "{sizes:?}");
}
