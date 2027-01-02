//! Two programs without the app in between edit one document at the same moment: what both did is there, in both of them.

use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};

const PARTS: &str = "Part Studio 1";
const ASSEMBLY: &str = "Assembly 1";

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

#[test]
fn both_programs_edits_are_merged_and_none_is_lost() {
    let dir = std::env::temp_dir().join(format!("noshape-two-programs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("two.noshape");
    let mut first = Ctx::new();
    call(&mut first, "document_create", json!({ "path": path }));
    let sketch = call(&mut first, "sketch_create", json!({ "plane": "plane:top" }))["sketch"].clone();
    let drawn = call(&mut first, "sketch_draw", json!({ "sketch": sketch, "shapes": [{ "tool": "corner_rectangle", "points": [[0, 0], [10, 10]] }] }));
    call(&mut first, "feature_add", json!({ "type": "extrude", "params": { "entities": [drawn["regions"][0]["id"]], "depth": "10 mm" } }));
    call(&mut first, "drawing_create", json!({ "source": PARTS, "name": "D" }));
    call(&mut first, "tab_create", json!({ "kind": "variablestudio", "name": "V" }));
    call(&mut first, "config_add_input", json!({ "tab": PARTS, "kind": "list", "name": "Size" }));
    let count = |list: &Value| list.as_array().unwrap().len();
    let mut counts = || {
        let config = call(&mut first, "config_list", json!({ "tab": PARTS }));
        [
            count(&call(&mut first, "assembly_list", json!({ "tab": ASSEMBLY }))["instances"]),
            count(&call(&mut first, "drawing_get", json!({ "drawing": "D", "edges": false }))["annotations"]),
            count(&call(&mut first, "variable_list", json!({ "tab": "V" }))["variables"]),
            count(&config["inputs"][0]["configurations"]),
        ]
    };
    let before = counts();
    const ROUNDS: usize = 5;
    type Edit = fn(&str, usize) -> (&'static str, Value);
    let edits: [Edit; 4] = [
        |_, _| ("assembly_insert", json!({ "tab": ASSEMBLY, "source": PARTS, "part": "Part 1" })),
        |who, i| ("drawing_note", json!({ "drawing": "D", "text": format!("{who}{i}"), "position": [30, 40] })),
        |who, i| ("variable_create", json!({ "tab": "V", "name": format!("{who}{i}"), "value": "5 mm" })),
        |who, i| ("config_add_option", json!({ "tab": PARTS, "input": "Size", "name": format!("{who}{i}") })),
    ];
    let together = std::sync::Barrier::new(2);
    // (Both always come to each barrier, a failed edit or not.)
    let program = |who: &str| {
        let mut ctx = Ctx::new();
        let mut failed = Vec::new();
        call(&mut ctx, "document_open", json!({ "path": path }));
        for (i, edit) in (0..ROUNDS).flat_map(|i| edits.iter().map(move |e| (i, e))) {
            let (tool, args) = edit(who, i);
            let op = registry::by_tool_name(tool).unwrap();
            together.wait();
            failed.extend(registry::run(&mut ctx, op, &args).err().map(|e| format!("{tool}: {}", e.to_json())));
        }
        failed
    };
    let program = &program;
    let failed = std::thread::scope(|s| ["a", "b"].map(|who| s.spawn(move || program(who))).map(|t| t.join().unwrap()));
    assert_eq!(failed, [Vec::<String>::new(), Vec::new()]);
    assert_eq!(counts(), before.map(|n| n + 2 * ROUNDS));
}
