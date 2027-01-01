//! An assembly read twice by two CLI processes with `NOSHAPE_RESULT_STORE` set: the first keeps its Part Studios'
//! results before it ends, the second reads them.

use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

fn call(tool: &str, args: Value, store: Option<&Path>) -> Value {
    let mut c = Command::new(env!("CARGO_BIN_EXE_noshape-cli"));
    c.args(["call", tool, &args.to_string()]).env_remove("NOSHAPE_RESULT_STORE");
    if let Some(dir) = store {
        c.env("NOSHAPE_RESULT_STORE", dir);
    }
    let out = c.output().expect("run noshape-cli");
    assert!(out.status.success(), "{tool}: {} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("JSON reply")
}

fn files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut all: Vec<_> = std::fs::read_dir(dir).map(|d| d.map(|e| e.unwrap().path()).collect()).unwrap_or_default();
    all.sort();
    all
}

#[test]
fn an_assembly_read_by_a_second_process_takes_its_parts_from_the_store() {
    let dir = std::env::temp_dir().join(format!("noshape-cli-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (store, links) = (dir.join("store"), dir.join("links"));
    std::fs::create_dir_all(&links).unwrap();
    let path = dir.join("Block.noshape");
    let doc = path.to_str().unwrap();
    call("document_create", json!({ "path": doc }), None);
    let sketch = call("sketch_create", json!({ "doc": doc, "plane": "plane:top" }), None)["sketch"].clone();
    call("sketch_draw", json!({ "doc": doc, "sketch": sketch, "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }), None);
    let region = call("sketch_get", json!({ "doc": doc, "sketch": sketch }), None)["regions"][0]["id"].clone();
    call("feature_add", json!({ "doc": doc, "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }), None);
    call("assembly_insert", json!({ "doc": doc, "source": "Part Studio 1", "part": "Part 1" }), None);

    let first = call("assembly_list", json!({ "doc": doc }), Some(&store));
    let kept = files(&store);
    assert!(!kept.is_empty(), "the first process kept nothing");

    // A read marks a file as used in place, a write puts a new file there: a second name of the file tells them apart.
    let old = SystemTime::now() - Duration::from_secs(86_400);
    for f in &kept {
        std::fs::File::options().write(true).open(f).unwrap().set_modified(old).unwrap();
        std::fs::hard_link(f, links.join(f.file_name().unwrap())).unwrap();
    }
    let second = call("assembly_list", json!({ "doc": doc }), Some(&store));
    let read = files(&links).iter().filter(|f| f.metadata().unwrap().modified().unwrap() > old + Duration::from_secs(60)).count();
    assert!(read > 0, "the second process read nothing of {} files", kept.len());
    assert_eq!(files(&store), kept, "the second process evaluated the part again");
    assert_eq!(first, second);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A document changed between two openings, by a process that keeps nothing, never shows its earlier result.
#[test]
fn a_document_changed_between_openings_shows_the_change() {
    let dir = std::env::temp_dir().join(format!("noshape-cli-changed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (store, path) = (dir.join("store"), dir.join("Block.noshape"));
    let doc = path.to_str().unwrap();
    call("document_create", json!({ "path": doc }), None);
    let sketch = call("sketch_create", json!({ "doc": doc, "plane": "plane:top" }), None)["sketch"].clone();
    call("sketch_draw", json!({ "doc": doc, "sketch": sketch, "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }), None);
    let region = call("sketch_get", json!({ "doc": doc, "sketch": sketch }), None)["regions"][0]["id"].clone();
    call("feature_add", json!({ "doc": doc, "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }), None);
    let parts = |store: Option<&Path>| call("query_mass_properties", json!({ "doc": doc }), store);
    let before = parts(Some(&store));
    assert!(!files(&store).is_empty());
    assert_eq!(parts(Some(&store)), before);
    call("feature_edit", json!({ "doc": doc, "feature": "Extrude 1", "params": { "depth": "9 mm" } }), None);
    let after = parts(Some(&store));
    assert_ne!(after, before);
    assert_eq!(after, parts(None));
    std::fs::remove_dir_all(&dir).unwrap();
}
