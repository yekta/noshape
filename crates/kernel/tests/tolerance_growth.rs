//! A Boolean or split without a fuzzy tolerance whose result grows a vertex's tolerance past 100x its own in the
//! inputs is done once more at a fuzzy 0.5 um (boolean.rs `keep_tolerances`).

use noshape_kernel::*;
use std::path::Path;

/// c2-impeller-loft's split-54 as the Mac ordered its edges (NOSHAPE_DUMP_OPS, 12-13): a 5 mm piece and a sheet that
/// grazes one of its edges, touching it at a vertex and crossing it 0.21 mm on, 1.93e-7 off it between them against
/// 2e-7 of tolerance. Without the retry the crossing merged into the vertex (14 edges, 8 vertices, the vertex's
/// tolerance 1e-7 to 2.1e-4); Linux's order of the same input, and this one at fuzzy 5e-7, keep it apart.
#[test]
fn a_split_grazing_an_edge_keeps_the_crossing_apart() {
    let _ = set_working_scale(1000.0);
    let s = read_brep(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans/split-graze-impeller.brep")).unwrap();
    let parts = s.children();
    let r = split(&parts[..1], &parts[1..], &BooleanOptions::default()).unwrap();
    assert!(r.shape.is_valid());
    assert_eq!((r.shape.faces().len(), r.shape.edges().len(), r.shape.vertices().len()), (9, 15, 9));
    let crossing = DVec3::new(0.000651284, 0.000963927, -0.046730844);
    assert!(r.shape.vertices().iter().any(|v| v.vertex_point().unwrap().distance(crossing) < 1e-9), "no vertex at the crossing");
    let v = r.shape.volume().unwrap();
    assert!((v - 8.9306922e-10).abs() < 1e-17, "{v:e}");
}
