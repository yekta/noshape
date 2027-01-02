//! A Variable Studio variable renamed over the command line and over MCP: the studio's own formulas follow.

use noshape_cli::mcp;
use noshape_ops::Ctx;
use serde_json::{Value, json};
use std::process::Command;

fn cli(tool: &str, args: Value) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_noshape-cli")).args(["call", tool, &args.to_string()]).output().expect("run noshape-cli");
    assert!(out.status.success(), "{tool}: {} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("JSON reply")
}

fn formula(path: &str) -> (Value, Value) {
    let half = cli("variable_list", json!({ "doc": path, "tab": "Sizes" }))["variables"][1].clone();
    (half["expression"].clone(), half["value"].clone())
}

#[test]
fn a_rename_over_the_command_line_and_over_mcp_reaches_the_studios_formulas() {
    let dir = std::env::temp_dir().join(format!("noshape-cli-rename-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Rename.noshape");
    let path = path.to_str().unwrap();
    cli("document_create", json!({ "path": path }));
    cli("tab_create", json!({ "doc": path, "kind": "variablestudio", "name": "Sizes" }));
    for (name, value) in [("w", "30 mm"), ("half", "#w / 2")] {
        cli("variable_create", json!({ "doc": path, "tab": "Sizes", "name": name, "kind": "LENGTH", "value": value }));
    }
    let (_, value) = formula(path);

    cli("variable_set", json!({ "doc": path, "tab": "Sizes", "variable": "w", "new_name": "width" }));
    assert_eq!(formula(path), (json!("#width / 2"), value.clone()));

    let mut ctx = Ctx::new();
    for (tool, args) in [("document_open", json!({ "path": path })), ("variable_set", json!({ "tab": "Sizes", "variable": "width", "new_name": "side" }))] {
        let r = mcp::handle(&mut ctx, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } }), true).expect("reply");
        assert_ne!(r["result"]["isError"], true, "{tool}: {r}");
    }
    drop(ctx);
    assert_eq!(formula(path), (json!("#side / 2"), value));
    let _ = std::fs::remove_dir_all(&dir);
}
