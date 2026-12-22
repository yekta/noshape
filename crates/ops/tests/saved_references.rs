//! Documents saved by older releases whose references must keep resolving.

use noshape_model::configuration::ConfigValues;
use noshape_model::display::{BodyKind, FeatureStatus};
use noshape_model::document::TabContent;
use noshape_model::regen::{RegenOptions, Regenerator};

/// qa's P0 (11-12, cli-chamfer-hang-pre, saved by an older release): a cut there leaves one solid touching itself
/// along an edge, which our Boolean once paired as two lumps' faces; the result looked the same but moved the faces
/// later features' stored references name. Rolled back to just before Shell 3: the fixture's later features (Sketch 7,
/// Linear patterns 1 and 2) were built on the step face our Shell 3 left before it matched live (SHELL-OPEN-END-STEP);
/// live's Shell 3 has none, so they lose their references there. Every feature before it keeps its status, but Fillets 1
/// and 4 each name an edge of a feature deleted before the save: "1 missing selection", still OK on their other edges
/// (live missing-sel-1210: REST featureStatus OK).
#[test]
fn an_older_documents_references_still_resolve() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cli-chamfer-hang-pre.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-chamfer-hang-pre-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("cli-chamfer-hang-pre.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let s = noshape_ops::session::Session::open(&copy).unwrap();
    let mut ps = s.doc.tabs.iter().find_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some(ps.clone()) } else { None }).expect("a Part Studio");
    let shell3 = ps.features.iter().position(|f| f.name == "Shell 3").expect("Shell 3");
    ps.features.truncate(shell3);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &s.doc.settings.units, &RegenOptions::default());
    let _ = std::fs::remove_dir_all(&tmp);
    use FeatureStatus as S;
    let expected = [
        ("Sketch 1", S::Ok), ("Extrude 1", S::Ok), ("Fillet 1", S::Ok), ("Mirror 1", S::Ok), ("Shell 2", S::Suppressed), ("Draft 1", S::Error),
        ("Extrude 2", S::Error), ("Sketch 3", S::Ok), ("Fillet 2", S::Error), ("Fillet 3", S::Error), ("Sketch 4", S::Error),
        ("Extrude 4", S::Suppressed), ("Mirror 2", S::Info), ("Fillet 4", S::Ok), ("Mirror 3", S::Ok),
    ];
    let got: Vec<(&str, FeatureStatus)> = ps.features.iter().zip(&r.display.features).map(|(f, st)| (f.name.as_str(), st.status)).collect();
    assert_eq!(got, expected);
    let missing: Vec<(&str, usize)> = ps.features.iter().zip(&r.display.features).filter(|(_, st)| st.missing > 0).map(|(f, st)| (f.name.as_str(), st.missing)).collect();
    assert_eq!(missing.iter().filter(|(n, _)| matches!(*n, "Fillet 1" | "Fillet 4")).copied().collect::<Vec<_>>(), [("Fillet 1", 1), ("Fillet 4", 1)], "{missing:?}");
    // Their chips read "Missing Edge": the lost edge's creator counts as gone, though its other face's isn't.
    let gone = noshape_ops::studio::missing_reference(&s.doc, &ps);
    for (f, st) in ps.features.iter().zip(&r.display.features).filter(|(f, _)| matches!(f.name.as_str(), "Fillet 1" | "Fillet 4")) {
        assert!(st.missing_refs.iter().all(&gone), "{}: {:?}", f.name, st.missing_refs);
    }
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count(), 1);
}

/// c2-impeller-loft saved by 7af5ec5737 (12-16, before 3f28e0aba6): its Chamfer Stevenrohr Halterung's rim cut once
/// skipped the tool's slab common, which renamed the faces Fillet Stevenrohr einnschub leaves, and Fillet Stevenrohr
/// zum Halter lost its pick (35 faces, not 39). Each feature to that fillet keeps its status, none missing a pick.
#[test]
fn a_saved_impeller_keeps_its_fillet_picks_after_the_rim_chamfer() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/c2-impeller-loft-7af5ec5737.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-impeller-7af5-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("c2-impeller-loft.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let s = noshape_ops::session::Session::open(&copy).unwrap();
    let mut ps = s.doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::PartStudio(ps) if ps.features.iter().any(|f| f.name == "Fillet Stevenrohr zum Halter") => Some(ps.clone()),
        _ => None,
    }).expect("the impeller's Part Studio");
    let k = ps.features.iter().position(|f| f.name == "Fillet Stevenrohr zum Halter").unwrap();
    ps.features.truncate(k + 1);
    let opts = RegenOptions { custom_features: Some(noshape_model::custom::DocumentScripts::from_document(&s.doc)), ..Default::default() };
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &s.doc.settings.units, &opts);
    let _ = std::fs::remove_dir_all(&tmp);
    let at = |name: &str| ps.features.iter().zip(&r.display.features).find(|(f, _)| f.name == name).map(|(_, st)| (st.status, st.missing)).unwrap();
    for name in ["Chamfer Stevenrohr Halterung", "Fillet Stevenrohr einnschub", "Fillet Stevenrohr zum Halter"] {
        assert_eq!(at(name), (FeatureStatus::Ok, 0), "{name}");
    }
    let part = r.context.bodies.iter().find(|b| b.kind == BodyKind::Solid && b.name == "Part 1").expect("Part 1");
    assert_eq!(part.shape.faces().len(), 39);
    let v = part.shape.volume().unwrap() * 1e9;
    assert!((v - 71064.370).abs() < 0.01, "{v} mm3");
}
