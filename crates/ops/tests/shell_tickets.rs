//! Shells in saved ticket documents.

use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::document::TabContent;
use noshape_model::regen::{RegenOptions, Regenerator};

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
