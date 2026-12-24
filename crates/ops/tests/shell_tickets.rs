//! Shells in saved ticket documents.

use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::document::TabContent;
use noshape_model::regen::{RegenOptions, Regenerator};
use noshape_ops::registry;
use noshape_ops::Ctx;
use serde_json::{Value, json};

/// qa's ticket CUT1214-SHELL4-BOP-GPF, bop-pairs-gpf-5267's Shell 4 on Part 6: its slabs' one fuse was flagged as
/// short of a piece of a slab and redone two at a time, which came back as one slab, and the Shell failed. A fuse
/// short only of a piece of a slab is kept unless the one two at a time is whole: Shell 4 builds, Part 6 67628.744 ->
/// 13198.56 mm³ as v0.4.98.
#[test]
fn a_shell_whose_slabs_fused_two_at_a_time_lose_one_keeps_the_one_fuse() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bop-pairs-gpf-5267.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-shell4-5267-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("bop-pairs-gpf-5267.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let s = noshape_ops::session::Session::open(&copy).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    let ps = s.doc.tabs.iter().find_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some(ps.clone()) } else { None }).expect("a Part Studio");
    let shell4 = ps.features.iter().position(|f| f.name == "Shell 4").expect("Shell 4");
    let mut p = ps.clone();
    p.features.truncate(shell4 + 1);
    let r = Regenerator::new().regenerate(&p, &ConfigValues::default(), &s.doc.settings.units, &RegenOptions::default());
    let status = r.display.features.last().map(|f| (f.status, f.message.clone()));
    assert_eq!(status.as_ref().map(|s| s.0), Some(FeatureStatus::Ok), "Shell 4: {status:?}");
    let part6 = r.context.bodies.iter().find(|b| b.name == "Part 6").expect("Part 6").shape.clone();
    assert!(part6.is_valid());
    let v = part6.volume().unwrap() * 1e9;
    assert!((v - 13198.56).abs() < 0.05, "Part 6 {v} mm³");
}

/// qa's ticket SPEED-SHELL-STACK-SUPPRESS, cli-suppress-segv's Shell 2: inward, its walls take away only 0.0016 mm³
/// of slivers. The sliver check's cut of the part by the result failed in metres (OCCT's builder) and the Shell
/// passed on that alone; at the working scale it cuts, finds no cavity, and the Shell fails as ea9cc87a73's rule has
/// it (lead ruling da69d11dd5).
#[test]
fn a_shell_taking_only_slivers_fails_through_a_working_cut() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cli-suppress-segv.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-shell-suppress-segv-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("cli-suppress-segv.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let s = noshape_ops::session::Session::open(&copy).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    let ps = s.doc.tabs.iter().find_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some(ps.clone()) } else { None }).expect("a Part Studio");
    let shell2 = ps.features.iter().position(|f| f.name == "Shell 2").expect("Shell 2");
    let mut p = ps.clone();
    p.features.truncate(shell2 + 1);
    let r = Regenerator::new().regenerate(&p, &ConfigValues::default(), &s.doc.settings.units, &RegenOptions::default());
    let status = r.display.features.last().map(|f| (f.status, f.message.clone()));
    assert_eq!(status.as_ref().map(|s| s.0), Some(FeatureStatus::Error), "Shell 2: {status:?}");
    assert_eq!(status.and_then(|s| s.1).as_deref(), Some("Could not shell part with selections."));
}

/// Runs the test `name` in a process of its own, ended after `limit` seconds (a loop on OCCT's pool threads would keep this
/// one from exiting). False in that process: do the work.
fn ended_in_a_child(name: &str, limit: u64) -> bool {
    const CHILD: &str = "NOSHAPE_TEST_SHELL_CHILD";
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).args([&format!("shell_tickets::{name}"), "--exact", "--nocapture"]).env(CHILD, "1").spawn().unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(limit);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "{status}");
            return true;
        }
        if std::time::Instant::now() > end {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("the Shell didn't end in {limit} s");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// c2-sm-tablet-stand shelled 2 mm outwards at two of its faces: 120 s weren't enough in v0.4.112, 5 s now (a Mac's release
/// build); the limit is a hang guard.
fn tablet_stand_outwards(test: &str, at: [f64; 3], faces: u64, volume: f64) {
    if ended_in_a_child(test, 120) {
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/c2-sm-tablet-stand.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-shell-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("c2-sm-tablet-stand.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let mut ctx = Ctx::new();
    let mut call = |tool: &str, args: Value| {
        let op = registry::by_tool_name(tool).unwrap();
        registry::run(&mut ctx, op, &args).map(|o| o.value).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json()))
    };
    call("document_open", json!({ "path": copy }));
    let tab = "Part Studio 1";
    let near = call("query_entities", json!({ "tab": tab, "kind": "faces", "near": at, "limit": 9 }));
    let middle = |f: &Value| ["midpoint", "centroid", "center"].iter().find_map(|k| f[*k].as_array().map(|p| [0, 1, 2].map(|i| p[i].as_f64().unwrap())));
    let face = near["faces"].as_array().unwrap().iter().find(|f| middle(f).is_some_and(|p| (0..3).all(|i| (p[i] - at[i]).abs() < 1e-3))).unwrap_or_else(|| panic!("{near}"))["id"].clone();
    let shell = call("feature_add", json!({ "tab": tab, "type": "shell", "params": { "entities": [face], "thickness": "2 mm", "oppositeDirection": true } }));
    let parts = call("query_parts", json!({ "tab": tab, "check": true }));
    let _ = std::fs::remove_dir_all(&tmp);
    assert_eq!(shell["feature_status"]["status"], "Ok");
    let part = &parts["parts"][0];
    assert!(part["valid"] == true && part["faces"] == faces && (part["volume"].as_f64().unwrap() - volume).abs() < 0.05, "{part}");
}

#[test]
fn a_sheet_metal_stand_shelled_outwards_at_its_foot_ends() {
    tablet_stand_outwards("a_sheet_metal_stand_shelled_outwards_at_its_foot_ends", [0.0, 0.0, 15.5358], 94, 81807.238);
}

#[test]
fn a_sheet_metal_stand_shelled_outwards_at_its_side_ends() {
    tablet_stand_outwards("a_sheet_metal_stand_shelled_outwards_at_its_side_ends", [52.9842, -35.5, 42.3017], 96, 86073.724);
}

/// qa's ticket SHELL-HEM-HANG, cf-sheet-metal-hem's sheet metal part shelled 1 mm outwards: in its slabs' fuse OCCT
/// searched a line of no length for ever (patch 0042). Built well under a second; the minute is a hang guard.
#[test]
fn a_shell_whose_fuse_meets_a_line_of_no_length_ends() {
    if ended_in_a_child("a_shell_whose_fuse_meets_a_line_of_no_length_ends", 60) {
        return;
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cf-sheet-metal-hem.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-shell-hem-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("cf-sheet-metal-hem.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let mut ctx = Ctx::new();
    let mut call = |tool: &str, args: Value| {
        let op = registry::by_tool_name(tool).unwrap();
        registry::run(&mut ctx, op, &args).map(|o| o.value).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json()))
    };
    call("document_open", json!({ "path": copy }));
    let tab = "Derived source 0c79ad99a48b2ad4f5e01a78";
    let faces = call("query_entities", json!({ "tab": tab, "kind": "faces", "near": [-29.355726, -40.637985, 3.633802], "limit": 9 }));
    let bend = faces["faces"].as_array().unwrap().iter().find(|f| (f["area"].as_f64().unwrap() - 1256.637).abs() < 0.01).unwrap_or_else(|| panic!("{faces}"))["id"].clone();
    let shell = call("feature_add", json!({ "tab": tab, "type": "shell", "params": { "entities": [bend], "thickness": "1 mm", "oppositeDirection": true } }));
    let parts = call("query_parts", json!({ "tab": tab, "check": true }));
    let _ = std::fs::remove_dir_all(&tmp);
    let (status, part) = (&shell["feature_status"]["status"], &parts["parts"][0]);
    assert_eq!(status, "Ok");
    assert_eq!(part["valid"], true, "{part}");
    assert!((part["volume"].as_f64().unwrap() - 84539.02).abs() < 0.05 && part["faces"] == 66, "{part}");
}
