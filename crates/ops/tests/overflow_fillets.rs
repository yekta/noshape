//! Fillets whose round is wider than a face it touches, Allow edge overflow on, in saved ticket documents.

use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::document::TabContent;
use noshape_model::regen::{RegenOptions, Regenerator};

/// qa's ticket bop-pairs-gpf-5267, Fillet 5: R 1 on Part 4's edges, one of them on a 0.5 mm thick wall, Allow edge
/// overflow on. The round is wider than the wall's top, so it runs past it and the wall's far side trims it, at
/// 90° + asin(0.5 / 1) = 120°: live's overflow (its R 12 on a 10 mm high block runs past the sides to the bottom,
/// qa FILLET-R12-BLOCK-OVERFLOW). It builds the same from either end of its chain (the free ends ordered on a 1 nm
/// grid): the chain taken from the other end failed it, on Linux only. Part 4: 22 -> 28 faces, 33.657 mm³ taken off.
#[test]
fn a_round_wider_than_a_thin_walls_top_overflows_to_its_far_side() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bop-pairs-gpf-5267.noshape");
    let tmp = std::env::temp_dir().join(format!("noshape-bop-pairs-gpf-5267-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let copy = tmp.join("bop-pairs-gpf-5267.noshape");
    std::fs::copy(&path, &copy).unwrap();
    let s = noshape_ops::session::Session::open(&copy).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    let ps = s.doc.tabs.iter().find_map(|t| if let TabContent::PartStudio(ps) = &t.content { Some(ps.clone()) } else { None }).expect("a Part Studio");
    let f5 = ps.features.iter().position(|f| f.name == "Fillet 5").expect("Fillet 5");
    let part4 = |upto: usize| {
        let mut p = ps.clone();
        p.features.truncate(upto);
        let r = Regenerator::new().regenerate(&p, &ConfigValues::default(), &s.doc.settings.units, &RegenOptions::default());
        let status = r.display.features.last().map(|f| (f.status, f.message.clone()));
        let body = r.context.bodies.iter().find(|b| b.name == "Part 4").expect("Part 4").shape.clone();
        (status, body)
    };
    let (_, before) = part4(f5);
    let (status, after) = part4(f5 + 1);
    assert_eq!(status.as_ref().map(|s| s.0), Some(FeatureStatus::Ok), "Fillet 5: {status:?}");
    assert!(after.is_valid());
    use noshape_kernel::ShapeType::Face;
    assert_eq!((before.count(Face), after.count(Face)), (22, 28));
    let dv = (after.volume().unwrap() - before.volume().unwrap()) * 1e9;
    assert!((dv + 33.657).abs() < 0.01, "Fillet 5 took {dv} mm³");
}
