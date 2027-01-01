//! The model parity suite (docs/PARITY-SUITES.md §1): Onshape Part Studios
//! rebuilt feature by feature and compared with live after each feature.

use noshape_ops::Ctx;
use noshape_ops::parity::{LiveRef, PartState, live_refs, Translator, add_sketch_refs, differences, live_parts, our_parts, parse_refs, parts_from_live_import, parts_from_query, rebuild_assembly, model_topology, refs_from_bodies, refs_from_sketches, standard_spec_by_part_name, within_edge_tolerance};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("noshape-parity-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// One document's result: features matching live, and the first that doesn't.
#[derive(Debug)]
struct ModelResult {
    name: String,
    features: usize,
    /// Features with a live.jsonl line.
    compared: usize,
    matching: usize,
    first: Option<String>,
    /// Every feature that differs and how ("feature k \"name\": ..."), for comparing two runs feature by feature.
    differing: Vec<String>,
    untranslated: Vec<String>,
    /// Full regeneration: ours (reopened) and live's, ms.
    regen_ms: Option<(f64, Option<f64>)>,
    /// Reopened, listed and its parts queried (the wall time; `regen_ms` is the features' own).
    wall_ms: f64,
    /// Of it, opening the file and regenerating it (feature_list), ms; the
    /// rest is query_parts' measures.
    open_ms: f64,
    list_ms: f64,
    /// The Regeneration times panel's total (its features' times), ms: what live's full regeneration sums.
    features_ms: Option<f64>,
    /// Our slowest features in it (name, ms).
    slowest: Vec<(String, f64)>,
    /// The features the Regeneration times panel listed (their names).
    timed: Vec<String>,
    /// Features at least ×10 and 50 ms slower than live's own time for them:
    /// (name, ours ms, live ms).
    slow_features: Vec<(String, f64, f64)>,
    /// Custom features compared and matching, and their failures to
    /// compile / run (apart from geometry differences).
    custom_compared: usize,
    custom_matching: usize,
    custom: Vec<String>,
    /// Feature Studios whose pinned std ours serves at another version.
    std_pins: Vec<String>,
    /// Live's lines that carry its fetch's error instead of a state.
    unfetched: Vec<String>,
}

/// A live mass-property reading the suite allows past, written next to its evidence (PARITY-SUITES.md): from
/// `from_feature` on, `part` may lie `volume_above` mm³ above live's volume or `volume_below` below it, `area_above` mm² above or
/// `area_below` below its area and `centroid` mm from its centroid. Topology is still compared.
struct LiveReading {
    doc: &'static str,
    from_feature: &'static str,
    part: &'static str,
    volume_above: f64,
    volume_below: f64,
    area_above: f64,
    area_below: f64,
    centroid: f64,
}
const LIVE_VOLUME_ALLOWANCES: &[LiveReading] = &[
    // live 2484: evVolume HIGH reads 45,272.919 mm³ as massproperties does, its own tessellation of the part converges to
    // about 45,277.97 mm³ / 32,144.50 mm² (ours 45,277.36 / 32,144.49; its evArea reads 32,145.58): evVolume and evArea
    // mis-integrate the 3 mm offset face JKG, which stays in Part 1, and the centroid moves with them (5-7 µm).
    LiveReading { doc: "c2-impeller-loft", from_feature: "Shell Gehäuse", part: "Part 1", volume_above: 5.05, volume_below: 0.0, area_above: 0.0, area_below: 1.2, centroid: 0.01 },
    // live sweep2-tube-volume-1201 (lead 12-01): Part 2, a 2.2401014 mm circle (the same radius in live and ours) swept 32°
    // oblique along Curve 4. Live's tessellation converges to 994.992 mm³ (its evVolume HIGH 994.9912); the exact
    // rotation-minimizing sweep, whose caps live's match to 5e-5 rad, is 995.081, ours 995.079: ours is the exact tube,
    // live's v-cubic approximation of it lies 0.09 µm inside, its centroid 1.4 µm off. (Our area, 0.03 mm² above live's,
    // is within the freeform widening already.)
    LiveReading { doc: "c2-surfaces-lofts-projected", from_feature: "Sweep 2", part: "Part 2", volume_above: 0.09, volume_below: 0.0, area_above: 0.0, area_below: 0.0, centroid: 0.002 },
    // live sweep1-volume-1201 (lead 12-01): Part 3, a 2.3 mm circle swept both ways from its sketch along Projected curve 1.
    // Live's side face is cubic in v with 9 knots: exact r 2.3 circles at the knots, up to 3e-4 mm out of round between,
    // which reads 1097.0627 mm³ against its evVolume 1097.0633. With r 2.3 on its own centre path the solid is 1097.0456 and
    // ours, round to 7e-6 mm, 1097.0550; our path lies on both extrusions to 0.002 µm, live's sweep passes 9.6 µm off it near
    // y 34 (its centroid 1.1 µm off ours).
    LiveReading { doc: "c2-surfaces-lofts-projected", from_feature: "Sweep 1", part: "Part 3", volume_above: 0.0, volume_below: 0.02, area_above: 0.0, area_below: 0.02, centroid: 0.0015 },
    // live lofts-projected-ruled1-1202 (core 12-02): Ruled surface 1's two sectors run from the R 65.594418 arc to an
    // R 40.594418 one about the same centre, exactly 1536.4764 mm² each (ours). Live's far edge is curveType OTHER: it meets
    // that circle at t 0, 1/4, 1/2, 3/4, 1 and sags up to 0.634 µm inside it between, so each sector reads 1536.453234
    // and Surface 2 0.046 mm² below ours (the squares are 625 in both).
    LiveReading { doc: "c2-surfaces-lofts-projected", from_feature: "Ruled surface 1", part: "Surface 2", volume_above: 0.0, volume_below: 0.0, area_above: 0.05, area_below: 0.0, centroid: 0.0 },
    // live trunk-fill2-loft4-surfaces-1201 (lead 12-01): Fill 2's face is the rounded rectangle 64.4 × 34.4 mm with r 10.8
    // corners, exactly 64.4·34.4 − (4 − π)·10.8² = 2115.23537 mm² (ours); live's r 10.8 arcs over-run a quarter turn by
    // 0.06-0.11 µm (16.96466-16.96471 mm long), so its evArea reads 2115.24024, and Part 14 0.005 mm² above ours.
    LiveReading { doc: "c2-genesis-trunk-hanger", from_feature: "Fill 2", part: "Part 14", volume_above: 0.0, volume_below: 0.0, area_above: 0.0, area_below: 0.006, centroid: 0.0 },
    // core 12-10: Sweep 2 sweeps the 10 x 6 mm rectangle 60 mm up a line, 2 turns, scaled 1 to 0.5: exactly 60 * 60 * 7 / 12
    // = 2100 mm³ (ours 2100.000036), whatever the twist. Live's side faces are SPLINE fits ~1.4 µm inside: 496.5503 and
    // 280.7413 mm² each against the exact twisted 496.827 / 280.890, so Part 2 reads 2097.840476 mm³.
    LiveReading { doc: "c2-opt-sweep-twist-scale", from_feature: "Sweep 2", part: "Part 2", volume_above: 2.17, volume_below: 0.0, area_above: 0.0, area_below: 0.0, centroid: 0.0 },
];

/// Live's own scatter in a document, derived from two of its readings of one quantity that disagree (PARITY-SUITES.md):
/// from `from_feature` on, every part's volume and area may lie within `relative` of live's, either way, `relative` the
/// largest of those readings' disagreements. Topology is still compared.
struct LiveScatter {
    doc: &'static str,
    from_feature: &'static str,
    /// Pairs of live's readings of the same quantity: (one, the other).
    readings: &'static [(f64, f64)],
    /// Its box too, by `relative` times the box's diagonal (a part whose surface live approximates).
    widen_box: bool,
}
impl LiveScatter {
    fn relative(&self) -> f64 {
        self.readings.iter().map(|&(a, b)| (a - b).abs() / a.abs().max(b.abs())).fold(0.0, f64::max)
    }
}
const LIVE_SCATTER: &[LiveScatter] = &[
    // lead 11-15: the Shell's cap JKK, evArea 1,356.9395491570781 mm² (2484), against Part 2's volume over its 4 mm
    // extrusion of that cap, 5,427.707922765784 / 4 mm²; the offset face JKG, evArea 13,509.219731117855 mm² against
    // live's own tessellation of it converging to 13,508.158 (2484). Our edges lie within 0.64 µm of live's (2482).
    LiveScatter { doc: "c2-impeller-loft", from_feature: "Shell Gehäuse", readings: &[(1356.939549157078, 5427.707922765784 / 4.0), (13509.219731117855, 13508.158)], widen_box: false },
    // core 11-22: the Blade's area, 18,227.2567 mm², against the sum of its six faces' evArea, 18,225.5247. The 4 mm top
    // face is the path spline (238.10967 mm) swept: exactly 952.43867 mm², ours 952.438671, live's evArea 952.4035.
    LiveScatter { doc: "c2-surf-workshop-knifehandle", from_feature: "Sweep 2", readings: &[(18227.256747166535, 18225.524666273184)], widen_box: false },
    // lead 11-22: live's conic corner break (rho 0.3, R 6) is a C1 cubic B-spline approximation (live/skasm/cb-curves-1122:
    // its 21 points up to 3.1 µm off the exact conic, the asymmetric one's 1.6 µm off its ellipse); Part 10 with the exact
    // corner, 8,974.319335 mm³ / 12,437.697394 mm², against live's 8,974.336928 (HIGH) / 12,437.724522. The curvature
    // corner (magnitude 0.7) is still a circle: G2 quartics / quintics all fit live's points to its 1.6 µm.
    LiveScatter {
        doc: "c2-cov2-sm-corner-break-relief-joint",
        from_feature: "Corner break fillet conic",
        readings: &[(8974.336928, 8974.319335), (12437.724522, 12437.697394)],
        widen_box: false,
    },
    // core 11-27: live's asymmetric 3 / 6 mm fillet is a B-spline fit of the quarter ellipse: its end arcs measure
    // 7.269042 and 7.268265 mm (exact 7.266336), the x 0 one's midpoint 0.999984 of the ellipse; Part 1 with the exact
    // ellipse, 47,644.619359 mm³ / 8,633.316434 mm², against live's 47,644.787366 / 8,633.333335; the same 0.168 mm³ after
    // Fillet 3 (47,417.369291, live 47,417.537298).
    LiveScatter {
        doc: "c2-opt-fillet-partial-asym-smooth",
        from_feature: "Fillet 2",
        readings: &[(47644.787366, 47644.619359), (8633.333335, 8633.316434), (47417.537298, 47417.369291)],
        widen_box: false,
    },
    // core 11-29, DRIVEN-PATTERN-SWEEP (lead: live's shortcoming): live's sweep of a 25.4 um circle along the routing
    // curve is an approximation. Its own test (live/core/sweep-offsquare2-1129) sweeps that circle 19.78 deg off square
    // along a fit spline: an exact sweep has V = A * L * cos (ours 0.0050888 mm3), live 0.0051935 (+2.06 %), and square
    // to the path live's 0.0054881 lies 1.48 % above A * L, which no exact sweep can; scaled x10 +0.17 %, x25.4
    // +0.09 %. Here Part 1's area, live 6.350944 mm2 against ours (exact) 6.175627, its top 1.2 um above live's box.
    LiveScatter { doc: "c2-loft-guide-curves-driven-pattern", from_feature: "Sweep 1", readings: &[(6.350943650786693, 6.175627)], widen_box: true },
    // core 12-10: Enclose 1's Part 1 reads 73908.187264 mm³ in the corpus fetch and 73907.856101 (its band 73869.33 to
    // 73946.39) in live2's group6-1210 capture of the same feature; ours 73908.083, its area 2.5e-6 under live's.
    LiveScatter { doc: "c2-projected-curve-enclose", from_feature: "Enclose 1", readings: &[(73908.187264, 73907.856101)], widen_box: false },
    // core 12-10: Loft thin midplane's Part 41 reads 3,867.265510 mm³ in the corpus fetch and 3,865.4577 (its band 3,815.65
    // to 3,915.27; OCCT on its STEP 3,865.373889) in live2's group3-1210 capture; ours 3,866.647006, each of its 16
    // faces' areas within 0.004 mm² of live's (walls 535.1847 / 431.5396, live 535.1844 / 431.5394).
    LiveScatter { doc: "c2-cov2-transform-curvepattern-split-moveface-draft-loft", from_feature: "Loft thin midplane", readings: &[(3867.265510, 3865.4577)], widen_box: false },
    // core 12-09: Face blend 1's asymmetric 8 / 12 mm conic (rho 0.6) is a SPLINE face in live; its arc edges measure
    // 16.993367 / 16.993365 mm, the exact conic's 16.993364 (ours), but its z 0 and z 20 faces read 911.196319 mm² against
    // its volume over the 20 mm extrusion, 18,223.750159 / 20 = 911.187508 (exact 911.183110, ours).
    LiveScatter { doc: "c2-cov2-face-blend-partial-fillet", from_feature: "Face blend 1", readings: &[(911.1963191036832, 18223.750159363276 / 20.0)], widen_box: false },
];

/// Imported parts live's STEP importer refits, written next to their evidence (PARITY-SUITES.md): in `docs`, a part whose
/// name starts with `prefix` is held within `volume` m³, `area` m² and `centroid` m of live's readings in every feature (the
/// parts stay as imported), its edges' kinds not compared; its counts still are.
struct LiveRefit {
    docs: &'static [&'static str],
    prefix: &'static str,
    volume: f64,
    area: f64,
    centroid: f64,
}
const LIVE_IMPORT_REFITS: &[LiveRefit] = &[
    // core.md 11-11 / lead 11-12: live's importer refits the file: it scales the stud groove's torus by 0.995 (its face
    // 4.277452 mm², exact 4.158573) and reads 24 near-straight B-spline serration edges as circles; ours imports the file
    // exactly (M3-18: 131.1503 mm³ / 203.1205 mm², live 131.1277 / 203.2332; M3-8: 60.4651 / 108.8728, live 60.4419 /
    // 108.9854; the same counts): the same differences on both stud lengths.
    LiveRefit { docs: &["c2-gamma-imported", "c2-wire-clip-imported"], prefix: "PEM FH4-M3-", volume: 0.03e-9, area: 0.15e-6, centroid: 3e-6 },
];

/// Parts whose straight edges live's fetch read as OTHER from a feature on (PARITY-SUITES.md "Straight edges of offset
/// faces"): their lines and others counted as one; their counts and everything else compared as usual.
struct LiveLineAsOther {
    doc: &'static str,
    from_feature: &'static str,
    part: &'static str,
}
const LIVE_LINES_AS_OTHER: &[LiveLineAsOther] = &[
    // core 12-14: 3.7's conic (rho 0.35) rounds are B-spline faces in live (live core/trunk-hanger-37-ends-1209): their
    // straight contact edges along the groove read OTHER (body: 56 line / 119 other, ours 66 / 109; faces, edges,
    // vertices and volume as live).
    LiveLineAsOther { doc: "c2-genesis-trunk-hanger", from_feature: "3.7", part: "body" },
    // bool 11-15: Flansch verbreitern (Move face › Offset of Extrude Flansch's swept faces) turns live's 4 straight edges
    // of the moved faces OTHER (12 line / 6 other, live 8 / 10), the volume equal; live's evCurveDefinition and Measure
    // still call such an edge a Line (live core/q-moveface): only the fetch's polyline rule reads it OTHER.
    LiveLineAsOther { doc: "c2-impeller-loft", from_feature: "Flansch verbreitern", part: "Part 2" },
    // bool 11-15: Boolean Flansch+Gehäuse fuses Part 2 into Part 1; the moved faces' straight edges (x 82.418 mm,
    // y +-40, 4 mm) stay OTHER in live's Part 1.
    LiveLineAsOther { doc: "c2-impeller-loft", from_feature: "Boolean Flansch+Gehäuse", part: "Part 1" },
    // lead 11-22: a conic / curvature / asymmetric corner break's side face is a B-spline surface in live (cb-curves-1122):
    // its two straight edges through the thickness read OTHER (Part 10: 12 line / 4 other, ours 14 / 2).
    LiveLineAsOther { doc: "c2-cov2-sm-corner-break-relief-joint", from_feature: "Corner break fillet conic", part: "Part 10" },
    // core 11-27: the asymmetric fillet's B-spline face (above, LIVE_SCATTER) leaves its two straight tangent edges OTHER
    // (live JJF, JJN: 18 line / 4 other, ours 20 / 2).
    LiveLineAsOther { doc: "c2-opt-fillet-partial-asym-smooth", from_feature: "Fillet 2", part: "Part 1" },
    // core 11-27: the curvature fillet's B-spline face leaves its four straight tangent edges OTHER (Part 2: 15 line / 6
    // other, ours 19 / 2; faces and volume as live).
    LiveLineAsOther { doc: "c2-body-draft-naming", from_feature: "Fillet 1", part: "Part 2" },
    // core 12-09: Face blend 1's conic SPLINE face (above, LIVE_SCATTER) leaves its two straight contact edges OTHER (live
    // JOJ, JON: 17 line / 4 other, ours 19 / 2).
    LiveLineAsOther { doc: "c2-cov2-face-blend-partial-fillet", from_feature: "Face blend 1", part: "Part 1" },
    // core 12-09: Face blend 3's curvature blend (R 6, magnitude 0.8) is a SPLINE face in live too: Part 3 17 line / 4
    // other, ours 19 / 2; its faces as live.
    LiveLineAsOther { doc: "c2-cov2-face-blend-partial-fillet", from_feature: "Face blend 3", part: "Part 3" },
    // core 12-09: Fillet 2's asymmetric 4 / 8 mm round is a SPLINE fit of the quarter ellipse in live: its end arcs measure
    // 9.688851 / 9.688868 mm against the face's own 581.306974 mm² over 60 mm, 9.688449 (exact 9.688448, ours); its two
    // straight tangent edges read OTHER (Part 4: 2 circle / 18 line / 4 other, ours 2 / 20 / 2).
    LiveLineAsOther { doc: "c2-cov2-face-blend-partial-fillet", from_feature: "Fillet 2", part: "Part 4" },
];

/// Edges live adds inside a near-tangent sliver, within Parasolid's tolerance, or by a vertex splitting one edge into two
/// pieces of the same curve (PARITY-SUITES.md "Edges inside a near-tangent sliver"; DECISIONS 11-15, bb69638d4): from
/// `from_feature` on, `part`'s live counts less `edges` OTHER edges and `vertices` vertices; everything else compared as
/// usual.
struct LiveSliverEdges {
    doc: &'static str,
    from_feature: &'static str,
    part: &'static str,
    edges: u64,
    vertices: u64,
}
const LIVE_SLIVER_EDGES: &[LiveSliverEdges] = &[
    // bool 11-15: the housing's offset wall crosses the flange's wall (y = +-27) at ~0.01 rad; live ends that crossing
    // at x 63.50 / 29.41 / 61.99 mm and goes on by KO5B, KOFC, KOJC (0.346, 0.688, 2.307 mm) where the walls lie 0.04-1.7
    // um apart; ours, the exact intersection, meets the shared top curve at x 63.86. Referenced by no later feature;
    // live keeps them to the end.
    LiveSliverEdges { doc: "c2-impeller-loft", from_feature: "Boolean Flansch+Gehäuse", part: "Part 1", edges: 3, vertices: 3 },
    // dx 11-15: Extrude 4 (up to the shell's offset face) splits Part 3's +y cap edge by a vertex 0.047 mm from its x=0
    // corner (JcV 0.0469 + Jcd 65.4207 mm = ours, one 65.4677 mm edge; the -y edge one piece in both; the volume within
    // 5 ppm). Referenced by no later feature; Boolean 1 fuses Part 3 into Part 1 and live keeps it to the end (JdZ).
    LiveSliverEdges { doc: "c2-impeller-loft", from_feature: "Extrude 4", part: "Part 3", edges: 1, vertices: 1 },
    LiveSliverEdges { doc: "c2-impeller-loft", from_feature: "Boolean 1", part: "Part 1", edges: 1, vertices: 1 },
    // core 11-22: Mirror 1 fuses Loft 2 with its mirror image; the two meet along x = 0, where the loft's end matches the
    // cylinder. Live ends that seam 0.069 / 0.072 mm short of the cylinder's end (y -254.03, z +-50.8) and goes on by a
    // second edge; ours, the exact intersection, runs into the cylinder end's vertex. Faces and volume as live; referenced
    // by no later feature; live keeps both to the end (Loft 5).
    LiveSliverEdges { doc: "c2-loft-paths-guides", from_feature: "Mirror 1", part: "Part 1", edges: 2, vertices: 2 },
    // core 12-10: Sweep 5's thin r 16-17 mm tube starts on the pipe's end ring and fuses with it; live leaves two vertices
    // on the joint's r 16 circle (x -18.72, at 0° and 201° about the pipe's axis: JgJ 44.307 + JgF 56.187 mm = the one
    // closed circle, ours), the r 17 circle whole. Faces and volume as live; referenced by no later feature. Split 3's
    // window cuts that circle open, so from there the two vertices make two edges more, not one; live keeps them to the
    // end.
    LiveSliverEdges { doc: "c2-surf-workshop-cpcurves", from_feature: "Sweep 5", part: "Part 2", edges: 1, vertices: 2 },
    LiveSliverEdges { doc: "c2-surf-workshop-cpcurves", from_feature: "Split 3", part: "Part 2", edges: 1, vertices: 0 },
];

/// Imports live fails on a good file (PARITY-SUITES.md "Live's failed imports"; lead 11-17, parity, not shortcomings): in a
/// document whose name holds `doc`, from `from_feature` on, live's parts named `part` (its sheets) and ours (the solid)
/// are left out; every other part is compared as usual.
struct LiveImportFailure {
    doc: &'static str,
    from_feature: &'static str,
    part: &'static str,
}
const LIVE_IMPORT_FAILURES: &[LiveImportFailure] = &[
    // dx 11-17: asm-robot-relations studio 0c3466's Import 1 (a SolidWorks STEP, one solid of one closed shell, 174
    // faces, every edge on two): live makes six sheet bodies (147 faces, no volume), ours a valid solid (BRepCheck,
    // no self-intersection), 171986.6 mm³. Thicken 1's part is compared as usual.
    LiveImportFailure { doc: "0c3466", from_feature: "Import 1", part: "REV-21-1650" },
];

/// Live's imports of its own mesh files that make sheets of a good mesh (lead 11-17, as [`LIVE_IMPORT_FAILURES`]: parity,
/// not shortcomings; it stands, lead 11-22 in DECISIONS, though live's split is known exactly, stl-split-1121): the
/// exchange suite holds ours, and live's import of ours, to the model's solids instead (its Parasolid's parts, each
/// volume within its area times [`LIVE_STL_CHORD_MM`]).
const LIVE_MESH_SHEETS: &[&str] = &[
    // dx 11-17: the bottle's two solid halves touch along edges; live's import of its STL / OBJ / 3MF makes 148 sheet
    // bodies, ours the model's 2 solids.
    "c2-bottle-split",
    // dx 11-17: live 9 sheet bodies; ours the model's 4 solids (its parts overlap: their faces repeated).
    "c2-duct-multipart",
];

/// Live's parts and ours with [`LIVE_IMPORT_FAILURES`]' parts left out where a failed import named is reached.
fn drop_live_import_failures(doc: &str, reached: &[&str], live: Vec<PartState>, ours: Vec<PartState>) -> (Vec<PartState>, Vec<PartState>) {
    let gone: Vec<&str> = LIVE_IMPORT_FAILURES.iter().filter(|r| doc.contains(r.doc) && reached.contains(&r.from_feature)).map(|r| r.part).collect();
    let keep = |v: Vec<PartState>| v.into_iter().filter(|p| !gone.contains(&p.name.as_str())).collect::<Vec<_>>();
    (keep(live), keep(ours))
}

/// Live's parts after a feature, `reached` the names of the features up to it: its bands widened where
/// [`LIVE_VOLUME_ALLOWANCES`] names a feature reached, the importer's refit parts ([`LIVE_IMPORT_REFITS`]) held to their
/// tolerances, lines counted with others where [`LIVE_LINES_AS_OTHER`] names a feature reached, and sliver edges taken
/// off its counts where [`LIVE_SLIVER_EDGES`] does.
fn allow_live_readings(doc: &str, reached: &[&str], mut parts: Vec<PartState>) -> Vec<PartState> {
    for r in LIVE_IMPORT_REFITS {
        if !r.docs.contains(&doc) {
            continue;
        }
        let (dv, da, centroid) = (r.volume, r.area, r.centroid);
        for p in parts.iter_mut().filter(|p| p.name.starts_with(r.prefix)) {
            if let Some(v) = p.volume {
                p.volume_band = Some([v - dv, v + dv]);
                p.volume_high = None;
            }
            if let Some(a) = p.area {
                p.area_band = Some([a - da, a + da]);
            }
            if let Some(c) = p.centroid {
                p.centroid_band = Some([c.map(|x| x - centroid), c.map(|x| x + centroid)]);
            }
            p.edge_types = None;
        }
    }
    for r in LIVE_SLIVER_EDGES {
        if r.doc != doc || !reached.contains(&r.from_feature) {
            continue;
        }
        for p in parts.iter_mut().filter(|p| p.name == r.part) {
            p.edges = p.edges.saturating_sub(r.edges);
            p.vertices = p.vertices.saturating_sub(r.vertices);
            if let Some(n) = p.edge_types.as_mut().and_then(|m| m.get_mut("other")) {
                *n = n.saturating_sub(r.edges as usize);
            }
        }
    }
    for r in LIVE_LINES_AS_OTHER {
        if r.doc == doc && reached.contains(&r.from_feature) {
            parts.iter_mut().filter(|p| p.name == r.part).for_each(|p| p.line_or_other = true);
        }
    }
    for r in LIVE_SCATTER {
        if r.doc != doc || !reached.contains(&r.from_feature) {
            continue;
        }
        let k = r.relative();
        for p in parts.iter_mut() {
            if let Some(v) = p.volume {
                let [lo, hi] = p.volume_band.unwrap_or([v, v]);
                p.volume_band = Some([lo.min(v - k * v.abs()), hi.max(v + k * v.abs())]);
            }
            if let Some(a) = p.area {
                let [lo, hi] = p.area_band.unwrap_or([a, a]);
                p.area_band = Some([lo.min(a - k * a.abs()), hi.max(a + k * a.abs())]);
            }
            if let Some([lo, hi]) = p.bbox.filter(|_| r.widen_box) {
                let d = k * (0..3).map(|j| (hi[j] - lo[j]).powi(2)).sum::<f64>().sqrt();
                p.bbox = Some([lo.map(|c| c - d), hi.map(|c| c + d)]);
            }
        }
    }
    for r in LIVE_VOLUME_ALLOWANCES {
        if r.doc != doc || !reached.contains(&r.from_feature) {
            continue;
        }
        let (mm3, below, mm2_above, mm2, mm) = (r.volume_above, r.volume_below, r.area_above, r.area_below, r.centroid);
        for p in parts.iter_mut().filter(|p| p.name == r.part) {
            if let Some(v) = p.volume {
                let [lo, hi] = p.volume_band.unwrap_or([v, v]);
                p.volume_band = Some([lo.min(v - below * 1e-9), hi.max(v + mm3 * 1e-9)]);
            }
            if let Some(a) = p.area {
                let [lo, hi] = p.area_band.unwrap_or([a, a]);
                p.area_band = Some([lo.min(a - mm2 * 1e-6), hi.max(a + mm2_above * 1e-6)]);
            }
            if let Some(c) = p.centroid {
                p.centroid_band = Some([c.map(|x| x - mm * 1e-3), c.map(|x| x + mm * 1e-3)]);
            }
        }
    }
    parts
}

/// c2-impeller-loft's Part 2 from Flansch verbreitern on: live's lines read as OTHER count with its others; before that
/// feature, in another part, or with another kind off, the kinds still differ.
#[test]
fn live_lines_as_other_count_with_others_from_their_feature_on() {
    let kinds = |line: usize, other: usize, circle: usize| Some([("line", line), ("other", other), ("circle", circle)].into_iter().map(|(k, n)| (k.to_string(), n)).collect());
    let part = |name: &str, line, other, circle| PartState { name: name.into(), faces: 10, edges: 18 + circle as u64, vertices: 12, edge_types: kinds(line, other, circle), ..Default::default() };
    let live = |name: &str, reached: &[&str]| allow_live_readings("c2-impeller-loft", reached, vec![part(name, 8, 10, 0)]);
    let after = ["Extrude Flansch", "Flansch verbreitern"];
    assert!(differences(&live("Part 2", &after), &[part("Part 2", 12, 6, 0)]).is_empty());
    assert!(!differences(&live("Part 2", &["Extrude Flansch"]), &[part("Part 2", 12, 6, 0)]).is_empty(), "not before the feature");
    assert!(!differences(&live("Part 1", &after), &[part("Part 1", 12, 6, 0)]).is_empty(), "only the named part");
    let mut other_kind = live("Part 2", &after);
    other_kind[0].edge_types = kinds(8, 9, 1);
    other_kind[0].edges = 19;
    assert!(!differences(&other_kind, &[part("Part 2", 12, 6, 1)]).is_empty(), "lines and others only");
}

/// c2-impeller-loft's Part 1 from Boolean Flansch+Gehäuse on: live's 3 sliver edges (OTHER) and their vertices taken off
/// its counts; not before that feature, nor in another part.
#[test]
fn live_sliver_edges_come_off_lives_counts_from_their_feature_on() {
    let kinds = |line: usize, other: usize| Some([("line", line), ("other", other)].into_iter().map(|(k, n)| (k.to_string(), n)).collect());
    let part = |name: &str, edges: u64, vertices: u64, other: usize| PartState { name: name.into(), faces: 19, edges, vertices, edge_types: kinds(10, other), ..Default::default() };
    let live = |name: &str, reached: &[&str]| allow_live_readings("c2-impeller-loft", reached, vec![part(name, 56, 39, 46)]);
    let after = ["Flansch (vorne) verbreitern", "Boolean Flansch+Gehäuse"];
    assert!(differences(&live("Part 1", &after), &[part("Part 1", 53, 36, 43)]).is_empty());
    assert!(!differences(&live("Part 1", &after[..1]), &[part("Part 1", 53, 36, 43)]).is_empty(), "not before the feature");
    assert!(!differences(&live("Part 2", &after), &[part("Part 2", 53, 36, 43)]).is_empty(), "only the named part");
}

/// c2-impeller-loft's Extrude 4: live's vertex splitting Part 3's +y cap edge comes off its counts there, and off Part
/// 1's once Boolean 1 fuses Part 3 into it (with the 3 sliver edges before it).
#[test]
fn a_live_vertex_splitting_an_edge_comes_off_lives_counts() {
    let kinds = |other: usize| Some([("line", 2), ("other", other)].into_iter().map(|(k, n)| (k.to_string(), n)).collect());
    let part = |name: &str, edges: u64, vertices: u64, other: usize| PartState { name: name.into(), faces: 5, edges, vertices, edge_types: kinds(other), ..Default::default() };
    let reached = ["Boolean Flansch+Gehäuse", "Extrude 4"];
    let live = |name: &str, reached: &[&str], e, v, o| allow_live_readings("c2-impeller-loft", reached, vec![part(name, e, v, o)]);
    assert!(differences(&live("Part 3", &reached, 10, 7, 7), &[part("Part 3", 9, 6, 6)]).is_empty());
    assert!(!differences(&live("Part 3", &reached[..1], 10, 7, 7), &[part("Part 3", 9, 6, 6)]).is_empty(), "not before Extrude 4");
    let fused = ["Boolean Flansch+Gehäuse", "Extrude 4", "Boolean 1"];
    assert!(differences(&live("Part 1", &fused, 83, 54, 50), &[part("Part 1", 79, 50, 46)]).is_empty(), "3 slivers + the split");
}

/// c2-impeller-loft's scatter: the larger of live's two self-disagreements (7.86e-5, JKG's), both ways, every part.
#[test]
fn live_scatter_widens_every_part_both_ways() {
    let k = LIVE_SCATTER[0].relative();
    assert!((k - (13509.219731117855 - 13508.158) / 13509.219731117855).abs() < 1e-12, "{k}");
    let part = |name: &str, v: f64| PartState { name: name.into(), faces: 8, edges: 18, vertices: 12, volume: Some(v * 1e-9), ..Default::default() };
    let live = allow_live_readings("c2-impeller-loft", &["Shell Gehäuse", "Extrude Flansch"], vec![part("Part 2", 5427.707922765784)]);
    assert!(differences(&live, &[part("Part 2", 5427.637657)]).is_empty(), "ours 1.3e-5 below");
    assert!(!differences(&live, &[part("Part 2", 5427.0)]).is_empty(), "1.3e-4 below");
    assert!(!differences(&allow_live_readings("c2-impeller-loft", &["Loft Gehäuse"], vec![part("Part 2", 5427.707922765784)]), &[part("Part 2", 5427.637657)]).is_empty(), "not before the Shell");
}

/// c2-surf-workshop-knifehandle's Blade after Sweep 2: live's area against its faces' sum (9.5e-5); ours, the faces' exact
/// areas, lies 0.29 mm² above that sum and 1.45 mm² below live's area.
#[test]
fn live_scatter_holds_the_knifehandle_blade_within_its_own_face_sum() {
    let part = |a: f64| PartState { name: "Blade".into(), faces: 6, edges: 12, vertices: 8, area: Some(a * 1e-6), area_band: Some([18226.44975120758e-6, 18228.063743125494e-6]), ..Default::default() };
    let live = |reached: &[&str]| allow_live_readings("c2-surf-workshop-knifehandle", reached, vec![part(18227.256747166535)]);
    assert!(differences(&live(&["Sweep 2"]), &[part(18225.811348)]).is_empty());
    assert!(!differences(&live(&["Sweep 2"]), &[part(18225.0)]).is_empty(), "below live's faces");
    assert!(!differences(&live(&["Blade profile"]), &[part(18225.811348)]).is_empty(), "not before Sweep 2");
}

/// c2-loft-guide-curves-driven-pattern's tube after Sweep 1 (DRIVEN-PATTERN-SWEEP): live's approximated sweep, its area
/// 2.8 % above the exact one and its top 1.2 um below; ours, exact, holds within that, a tube twice as far off doesn't.
#[test]
fn live_scatter_holds_the_driven_pattern_tube_to_live_s_approximation() {
    let box_mm = |top: f64| Some([[-1.2954e-3, -1.2951e-3, -0.01796e-3], [1.2954e-3, 1.2952e-3, top * 1e-3]]);
    let tube = |a: f64, top: f64| PartState { name: "Part 1".into(), faces: 3, edges: 2, vertices: 0, area: Some(a * 1e-6), bbox: box_mm(top), face_types: Some([("other".to_string(), 1)].into()), ..Default::default() };
    let live = |reached: &[&str]| allow_live_readings("c2-loft-guide-curves-driven-pattern", reached, vec![tube(6.350944, 2.043971)]);
    assert!(differences(&live(&["Sweep 1"]), &[tube(6.175627, 2.045208)]).is_empty());
    assert!(!differences(&live(&["Sweep 1"]), &[tube(6.0, 2.045208)]).is_empty(), "area 5.5 % below");
    assert!(!differences(&live(&["Curve pattern 1"]), &[tube(6.175627, 2.045208)]).is_empty(), "not before Sweep 1");
}

/// Live's mass-property band of a part (its `volume_band`) holds on later features while live's volume of that part is
/// the same (c2-config-parts-sprockets: banded after Circular pattern 1, the same 3302.355823 mm³ through Part Number 1).
/// `first` and two more regenerations of the document (its feature list's total), each in a fresh process: their
/// median. In one process the reopen reads caches (c2-surf-workshop-mutualtrim 752 ms, then 9 ms).
fn median_of_fresh(path: &Path, studio: &Value, first: f64) -> f64 {
    let Ok(exe) = std::env::current_exe() else { return first };
    let mut runs = vec![first];
    for i in 0..2 {
        // A copy each: this process still has the document open.
        let copy = scratch(&format!("time-{i}-{}", path.file_name().unwrap_or_default().to_string_lossy()));
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::copy(format!("{}{ext}", path.display()), format!("{}{ext}", copy.display()));
        }
        let child = std::process::Command::new(&exe).args(["parity::time_child", "--exact", "--ignored", "--nocapture", "--test-threads=1"]).env("NOSHAPE_PARITY_TIME_DOC", &copy).env("NOSHAPE_PARITY_TIME_STUDIO", studio.to_string()).output();
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", copy.display()));
        }
        let Ok(out) = child else { return first };
        let Some(ms) = String::from_utf8_lossy(&out.stdout).lines().find_map(|l| l.split("PARITY-TIME ").nth(1)?.trim().parse::<f64>().ok()) else {
            eprintln!("parity timing child gave no time: {}", String::from_utf8_lossy(&out.stdout).lines().find_map(|l| l.split("PARITY-TIME-FAILED").nth(1)).unwrap_or(" no PARITY-TIME line"));
            return first;
        };
        runs.push(ms);
    }
    runs.sort_by(f64::total_cmp);
    if std::env::var_os("NOSHAPE_PARITY_ONLY").is_some() {
        println!("  a gap, the median of 3 runs: {runs:.0?} ms");
    }
    runs[1]
}

/// `median_of_fresh`'s child: the document opened and its features listed in this process, their total printed.
#[test]
#[ignore = "T2: the parity suite's timing child, runs only with NOSHAPE_PARITY_TIME_DOC"]
fn time_child() {
    let Some(path) = std::env::var_os("NOSHAPE_PARITY_TIME_DOC") else { return };
    let studio = std::env::var("NOSHAPE_PARITY_TIME_STUDIO").ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or(json!({}));
    let run = |ctx: &mut Ctx, tool: &str, args: Value| noshape_ops::registry::by_tool_name(tool).and_then(|op| noshape_ops::registry::run(ctx, op, &args).ok());
    let mut ctx = Ctx::new();
    // Warmed up as a running app is (kernel, threads): a block built first, in a document of its own.
    let warm = scratch("time-warm.noshape");
    run(&mut ctx, "document_create", json!({ "path": warm.to_string_lossy(), "length_unit": "mm" }));
    run(&mut ctx, "sketch_create", json!({ "plane": "plane:top" }));
    run(&mut ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
    if let Some(region) = run(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" })).and_then(|g| g.value["regions"][0]["id"].as_str().map(str::to_string)) {
        run(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "5 mm" } }));
        run(&mut ctx, "query_parts", json!({}));
    }
    if run(&mut ctx, "document_open", json!({ "path": Path::new(&path).to_string_lossy() })).is_none() {
        println!("PARITY-TIME-FAILED document_open {}", Path::new(&path).display());
        return;
    }
    let list = noshape_ops::registry::by_tool_name("feature_list").map(|op| noshape_ops::registry::run(&mut ctx, op, &studio));
    match list {
        Some(Ok(l)) if l.value["regen_ms"].is_f64() => println!("PARITY-TIME {}", l.value["regen_ms"]),
        Some(Ok(l)) => println!("PARITY-TIME-FAILED feature_list without regen_ms ({studio}): {}", l.value.to_string().chars().take(200).collect::<String>()),
        Some(Err(e)) => println!("PARITY-TIME-FAILED feature_list ({studio}): {e:?}"),
        None => println!("PARITY-TIME-FAILED no feature_list"),
    }
}

fn carry_volume_bands(banded: &mut HashMap<String, (f64, [f64; 2])>, mut parts: Vec<PartState>) -> Vec<PartState> {
    for p in &mut parts {
        let Some(v) = p.volume else { continue };
        match p.volume_band {
            Some(b) => {
                banded.insert(p.name.clone(), (v, b));
            }
            None => {
                // (The same to its last digits; under a new name, the one banded part of that volume: Part Number 1.)
                let same = |was: &f64| (was - v).abs() <= 1e-12 * v.abs();
                let renamed = || {
                    let mut it = banded.values().filter(|(was, _)| same(was));
                    it.next().filter(|_| it.next().is_none())
                };
                p.volume_band = banded.get(&p.name).filter(|(was, _)| same(was)).or_else(renamed).map(|(_, b)| *b);
            }
        }
    }
    parts
}

/// Live's wire is compared with our wire, not with the sheet swept along it nearer its box (c2-surf-workshop-manualblend's
/// Sweep 2: our sheet was reported as live's "Curve 2", our wire as its "Surface 3").
#[test]
fn a_wire_pairs_with_our_wire_before_a_sheet_beside_it() {
    let body = |name: &str, kind: &str, faces: u64, lo: f64| PartState { name: name.into(), body_type: kind.into(), faces, bbox: Some([[lo, 0.0, 0.0], [lo + 0.03, 0.2, 0.03]]), ..Default::default() };
    let live = [body("Curve 2", "wire", 0, -0.069), body("Surface 3", "sheet", 1, -0.061)];
    let ours = [body("Curve 2", "wire", 0, -0.09), body("Surface 3", "sheet", 1, -0.061)];
    let diff = differences(&live, &ours);
    assert!(diff.iter().all(|d| !d.contains("a sheet body") && !d.contains("a wire body")), "{diff:?}");
    assert!(diff.iter().any(|d| d.starts_with("\"Curve 2\": box")), "the wire's own difference: {diff:?}");
}

/// Two sheets with near boxes pair by their areas (c2-surf-workshop-bezier: live's loose boxes put our "Bézier" sheet
/// against its "B-Spline").
#[test]
fn sheets_pair_by_area_before_box() {
    let sheet = |name: &str, area: f64, hi: f64| PartState { name: name.into(), body_type: "sheet".into(), faces: 1, area: Some(area * 1e-6), bbox: Some([[-0.051, 0.0, 0.0], [hi, 0.0539, 0.052]]), ..Default::default() };
    let live = [sheet("B-Spline", 5497.1386, 0.0349), sheet("Bézier", 5516.5878, 0.0310)];
    let ours = [sheet("Surface 1", 5497.1386, 0.0310), sheet("Surface 2", 5516.5878, 0.0349)];
    let diff = differences(&live, &ours);
    assert!(diff.iter().all(|d| !d.contains("area")), "{diff:?}");
}

#[test]
fn a_volume_band_holds_while_lives_volume_stays() {
    let part = |v: f64, band: Option<[f64; 2]>| PartState { name: "Part 1".into(), volume: Some(v), volume_band: band, ..Default::default() };
    let mut banded = HashMap::new();
    let b = [3.2990986e-6, 3.305568e-6];
    carry_volume_bands(&mut banded, vec![part(3.302355823e-6, Some(b))]);
    assert_eq!(carry_volume_bands(&mut banded, vec![part(3.302355823e-6, None)])[0].volume_band, Some(b), "the same volume: banded");
    assert_eq!(carry_volume_bands(&mut banded, vec![part(3.302355823000001e-6, None)])[0].volume_band, Some(b), "to its last digits");
    let renamed = PartState { name: "16T 05B Sprocket".into(), ..part(3.302355823e-6, None) };
    assert_eq!(carry_volume_bands(&mut banded, vec![renamed])[0].volume_band, Some(b), "renamed (Part Number 1)");
    assert_eq!(carry_volume_bands(&mut banded, vec![part(3.1e-6, None)])[0].volume_band, None, "changed: not");
}

#[test]
fn live_volume_allowances_widen_from_their_feature_on() {
    let live = |v: f64| PartState { name: "Part 1".into(), faces: 40, edges: 90, vertices: 52, volume: Some(v * 1e-9), ..Default::default() };
    let ours = |v: f64, faces: u64| vec![PartState { faces, ..live(v) }];
    let at = |feature: &str| allow_live_readings("c2-impeller-loft", &["Loft Gehäuse", feature], vec![live(45272.919231)]);
    assert!(differences(&at("Shell Gehäuse"), &ours(45277.36, 40)).is_empty(), "within live's tessellation (2484)");
    assert!(!differences(&at("Shell Gehäuse"), &ours(45278.5, 40)).is_empty(), "past it");
    assert!(!differences(&at("Shell Gehäuse"), &ours(45269.0, 40)).is_empty(), "below live's reading past its scatter (LIVE_SCATTER: 3.56 mm³ here)");
    let sweep = |v: f64| allow_live_readings("c2-surfaces-lofts-projected", &["Sweep 1"], vec![PartState { name: "Part 3".into(), ..live(v) }]);
    let part3 = |v: f64| vec![PartState { name: "Part 3".into(), ..live(v) }];
    assert!(differences(&sweep(1097.06334), &part3(1097.05503)).is_empty(), "below live's out-of-round tube (sweep1-volume-1201)");
    assert!(!differences(&sweep(1097.06334), &part3(1097.03)).is_empty(), "past it");
    assert!(!differences(&at("Shell Gehäuse"), &ours(45277.36, 41)).is_empty(), "topology still compared");
    assert!(!differences(&at("Loft Gehäuse"), &ours(45277.36, 40)).is_empty(), "not before the named feature");
    assert!(differences(&allow_live_readings("c2-impeller-loft", &["Shell Gehäuse", "Extrude Flansch"], vec![live(45272.919231)]), &ours(45277.36, 40)).is_empty(), "and on after it");
}

/// asm-robot-relations studio 0c3466: live's six sheets from Import 1 and our solid are left out from that feature on,
/// Thicken 1's part still compared; other documents and earlier features compare them.
#[test]
fn a_failed_live_import_leaves_its_parts_out() {
    let sheet = |faces: u64| PartState { name: "REV-21-1650".into(), faces, ..Default::default() };
    let solid = PartState { name: "REV-21-1650".into(), faces: 147, edges: 325, vertices: 195, volume: Some(171986.6e-9), ..Default::default() };
    let part1 = PartState { name: "Part 1".into(), faces: 60, edges: 90, vertices: 42, ..Default::default() };
    let live = vec![sheet(28), sheet(4), sheet(4), sheet(4), sheet(106), sheet(1), part1.clone()];
    let (l, o) = drop_live_import_failures("st-0c3466", &["Import 1", "Thicken 1"], live.clone(), vec![solid.clone(), part1.clone()]);
    assert!(differences(&l, &o).is_empty());
    let (l, o) = drop_live_import_failures("st-0c3466", &["Import 1", "Thicken 1"], live.clone(), vec![solid.clone(), PartState { faces: 61, ..part1.clone() }]);
    assert!(!differences(&l, &o).is_empty(), "Thicken 1's part still compared");
    let (l, o) = drop_live_import_failures("st-5d8bc1", &["Import 1"], live, vec![solid, part1]);
    assert!(!differences(&l, &o).is_empty(), "only the document named");
}

#[test]
fn live_import_refits_hold_the_studs_counts() {
    let stud = |v: f64, a: f64, faces: u64| PartState { name: "PEM FH4-M3-18_7".into(), faces, edges: 223, vertices: 145, volume: Some(v * 1e-9), area: Some(a * 1e-6), centroid: Some([0.121667, 0.098672, 0.013186]), ..Default::default() };
    let live = |doc: &str| allow_live_readings(doc, &["Import 1"], vec![stud(131.127719, 203.233226, 81)]);
    let ours = |faces: u64| vec![PartState { centroid: Some([0.1216666, 0.098672, 0.013186]), ..stud(131.150338, 203.12054, faces) }];
    assert!(differences(&live("c2-wire-clip-imported"), &ours(81)).is_empty(), "the refit's readings allowed");
    assert!(!differences(&live("c2-wire-clip-imported"), &ours(82)).is_empty(), "counts still compared");
    assert!(!differences(&live("c2-lofted-basic"), &ours(81)).is_empty(), "only the two documents");
    let short = |v: f64, a: f64| PartState { name: "PEM FH4-M3-8_9".into(), ..stud(v, a, 81) };
    let held = allow_live_readings("c2-gamma-imported", &["Import 1"], vec![short(60.441887, 108.985446)]);
    assert!(differences(&held, &[short(60.465097, 108.872761)]).is_empty(), "the shorter stud's refit too");
    assert!(!differences(&held, &[short(60.6, 108.872761)]).is_empty(), "past the refit's own difference");
}

/// Live's parts of a row. A capture that read massproperties at each rollbackBarIndex holds the final volume on every
/// row (massproperties ignores the rollback, live 11-17): its volume counts only on the last row (asm-robotic-arm 21ab69).
fn live_parts_of_row(line: &Value, last: Option<u64>) -> Vec<PartState> {
    let mut parts = live_parts(line);
    // An in-context entity's body ("Reference 1", a wire of the assembly's), listed by live's fetch: no part (ours are
    // stand-ins deleted after the last feature; c2-sm-jog-panel).
    parts.retain(|p| !(matches!(p.body_type.as_str(), "wire" | "sheet" | "point") && p.name.strip_prefix("Reference ").is_some_and(|n| n.parse::<u32>().is_ok())));
    let method = line["method"].as_str().unwrap_or("");
    if method.contains("massproperties") && method.contains("rollbackBarIndex") && line["index"].as_u64() != last {
        for p in &mut parts {
            (p.volume, p.volume_band, p.volume_high) = (None, None, None);
        }
    }
    parts
}

#[test]
fn a_rollback_capture_compares_its_final_volume_on_the_last_row_only() {
    let row = |k: u64| json!({ "index": k, "method": "REST GET bodydetails + massproperties + parts at rollbackBarIndex", "parts": [{ "name": "Pulley", "bodyType": "SOLID", "faces": 483 + k, "edges": 1442, "vertices": 960, "volume": 2.116e-5 }] });
    assert_eq!(live_parts_of_row(&row(4), Some(9))[0].volume, None);
    assert_eq!(live_parts_of_row(&row(9), Some(9))[0].volume, Some(2.116e-5));
    let other = json!({ "index": 4, "parts": [{ "name": "Pulley", "bodyType": "SOLID", "faces": 483, "volume": 2.116e-5 }] });
    assert_eq!(live_parts_of_row(&other, Some(9))[0].volume, Some(2.116e-5));
}

#[test]
fn an_in_context_reference_live_lists_is_no_part() {
    let row = json!({ "index": 1, "parts": [{ "name": "Reference 1", "bodyType": "wire", "faces": 0, "edges": 1 }, { "name": "Panel", "bodyType": "solid", "faces": 6 }, { "name": "Reference wire", "bodyType": "wire", "faces": 0 }] });
    let names: Vec<String> = live_parts_of_row(&row, None).into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Panel", "Reference wire"]);
}

/// Rebuilds `features` and compares with `live` (live.jsonl lines) after each feature.
fn run_model(name: &str, features: &Value, live: &[Value], refs: &str) -> ModelResult {
    let mut ctx = Ctx::new();
    let path = scratch(&format!("{name}.noshape"));
    let mut res = ModelResult { name: name.to_string(), features: 0, compared: 0, matching: 0, first: None, differing: Vec::new(), untranslated: Vec::new(), regen_ms: None, wall_ms: 0.0, open_ms: 0.0, list_ms: 0.0, features_ms: None, slowest: Vec::new(), timed: Vec::new(), slow_features: Vec::new(), custom_compared: 0, custom_matching: 0, custom: Vec::new(), std_pins: Vec::new(), unfetched: Vec::new() };
    // refs.jsonl wins over the geometry read from live's bodydetails.
    let mut all = live_refs(live, refs);
    // Live's sketch bodies at the final state (sketches.json, live 2267) under both.
    add_sketch_refs(&mut all, &features["sketchBodies"], features["features"].as_array().map(Vec::as_slice).unwrap_or_default());
    let mut t = match Translator::open(&mut ctx, &path, features, all) {
        Ok(t) => t,
        Err(e) => {
            res.first = Some(format!("not opened: {e}"));
            return res;
        }
    };
    res.features = t.len();
    res.untranslated.extend(t.notes.iter().map(|n| format!("document: {n}")));
    res.custom.extend(t.custom_failures.iter().cloned());
    res.std_pins.extend(t.std_pins.iter().filter(|(_, pin, served)| pin != served).map(|(n, pin, served)| format!("{n} pins std {pin}, served {served}")));
    let mut reached: Vec<String> = Vec::new();
    let mut banded: HashMap<String, (f64, [f64; 2])> = HashMap::new();
    let live_last = live.iter().filter_map(|l| l["index"].as_u64()).max();
    let (mut matched, mut first_k) = (std::collections::HashSet::new(), None);
    for k in 0..t.len() {
        let step = t.step(k);
        noshape_ops::parity::trace_live_pattern(&step.name, &step.feature_type, live, k);
        reached.push(step.name.clone());
        for p in &step.problems {
            res.untranslated.push(format!("{} ({}): {p}", step.name, step.feature_type));
        }
        // Not compared where live has no line (a dump of the end state only).
        // A custom feature that wasn't made: its Feature Studio didn't load or define it.
        if step.custom && step.ours.is_none() {
            res.custom.push(format!("{}: failed to compile / load: {}", step.name, step.problems.first().map(String::as_str).unwrap_or("not built")));
        }
        let Some(line) = live.iter().find(|l| l["index"].as_u64() == Some(k as u64)) else { continue };
        // Live's fetch of this rollback failed (`error`, e.g. a 429): nothing to compare.
        if let Some(e) = line["error"].as_str() {
            res.unfetched.push(format!("{}: {}", step.name, e.chars().take(120).collect::<String>()));
            continue;
        }
        res.compared += 1;
        res.custom_compared += usize::from(step.custom);
        let mut diff = Vec::new();
        let live_status = line["status"].as_str().unwrap_or("OK").to_uppercase();
        // Suppressed in the configuration live's lines were taken at: its add's status is gone, and live's line reads the
        // feature's own flag (asm-bjr-config 5d8bc1's Kerf Compensation 1 at Manufacture=false: "OK").
        let ours = if step.suppressed { "SUPPRESSED".into() } else { step.status.clone().unwrap_or_else(|| "not built".into()).to_uppercase() };
        // A status live's fetch didn't name (cf-planetary-gears: "474"): not compared.
        let known = ["OK", "INFO", "WARNING", "ERROR"].contains(&live_status.as_str());
        if known && ours != live_status && !step.suppressed {
            let why = step.message.as_deref().map(|m| format!(" ({m})")).unwrap_or_default();
            diff.push(format!("status {ours}{why}, live {live_status}"));
        }
        // Onshape's words: live's row tooltip ("Fillet 1 did not regenerate
        // properly: …") holds our message.
        // (Live's UI fetch reads it as HTML: "&lt;br&gt;" for a custom
        // feature's "<br>"; cf-planetary-gears.)
        let unescaped = line["message"].as_str().map(|m| m.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&"));
        if let Some(m) = unescaped.as_deref().filter(|m| !m.is_empty())
            && !step.message.as_deref().is_some_and(|ours| !ours.is_empty() && m.contains(ours))
        {
            diff.push(format!("message {:?}, live {m:?}", step.message.as_deref().unwrap_or("")));
        }
        diff.extend(step.frame.clone());
        let live_row = live_parts_of_row(line, live_last);
        // Live's Part Studio rows list bodies, never a composite part (c2-hgr-riser-weldment's Cut list 1 makes
        // live's "Composite part 1", behaviours.md Cut list): ours aren't compared against a row without one.
        match our_parts(&mut t, live_row.iter().any(|p| p.body_type == "composite")) {
            Ok(parts) => {
                // NOSHAPE_PARITY_VALIDITY: every feature's parts' validity and raw counts (suite pairs compare them).
                if std::env::var_os("NOSHAPE_PARITY_VALIDITY").is_some() {
                    let checks: Vec<String> = parts.iter().map(|p| format!("{} {}", p.name, p.check.as_deref().unwrap_or("-"))).collect();
                    println!("CHECK {name} feature {k}: {}", checks.join("; "));
                }
                let reached: Vec<&str> = reached.iter().map(String::as_str).collect();
                let (live, parts) = drop_live_import_failures(name, &reached, carry_volume_bands(&mut banded, live_row), parts);
                diff.extend(differences(&allow_live_readings(name, &reached, live), &parts))
            }
            Err(e) => diff.push(format!("parts: {e}")),
        }
        // An input we couldn't place (live's geometry missing or a query
        // form not translated): the difference may be ours, not the model's.
        // (An empty query only when ours then errs: often a leftover
        // parameter nothing uses.)
        let unmapped = step.problems.iter().any(|p| p.contains("query not mapped") || p.contains("no entity of ours") || p.contains("was not built") || p.contains("not built:") || (p.contains("an empty query") && ours == "ERROR"));
        // A custom feature that errors where live's doesn't, given all its
        // inputs, failed to run (the FeatureScript host or std), apart from geometry.
        // (Not one live has suppressed: live never ran it, cf-surface-pattern's Surface Pattern 1.)
        let failed_run = step.custom && step.ours.is_some() && ours == "ERROR" && !["ERROR", "SUPPRESSED"].contains(&live_status.as_str()) && !unmapped;
        if failed_run {
            res.custom.push(format!("{}: failed to run: {}", step.name, step.message.as_deref().unwrap_or("no message")));
        }
        if !diff.is_empty() {
            res.differing.push(format!("feature {k} \"{}\": {}", step.name, diff.join("; ")));
        }
        if diff.is_empty() {
            res.matching += 1;
            res.custom_matching += usize::from(step.custom);
            matched.insert(k);
        } else if res.first.is_none() {
            first_k = Some(k);
            let kind = if failed_run {
                "custom feature failed to run"
            } else if step.custom && step.ours.is_none() {
                "custom feature failed to compile / load"
            } else if unmapped {
                "translation incomplete"
            } else {
                step.feature_type.as_str()
            };
            res.first = Some(format!("feature {k} \"{}\" ({kind}): {}", step.name, diff.join("; ")));
        }
    }
    // A mate connector feature matches where live's connector is at the end of the list: its origin within 0.001 mm,
    // its axes within 1e-6.
    if let Some(live_mc) = features["liveConnectors"].as_object().filter(|m| !m.is_empty())
        && let Ok(d) = t.call("query_datums", json!({}))
    {
        let mm = match d["units"]["length"].as_str() {
            Some("m") => 1000.0,
            Some("cm") => 10.0,
            Some("in") => 25.4,
            Some("ft") => 304.8,
            Some("yd") => 914.4,
            Some("um") => 0.001,
            _ => 1.0,
        };
        let v3 = |v: &Value, k: f64| Some(glam::DVec3::new(v[0].as_f64()? * k, v[1].as_f64()? * k, v[2].as_f64()? * k));
        let mut off: Vec<(usize, String)> = Vec::new();
        for c in live_mc.values() {
            let Some(name) = c["name"].as_str() else { continue };
            let Some(k) = reached.iter().position(|n| n == name) else { continue };
            let (Some(lo), Some(lx), Some(lz)) = (v3(&c["origin_mm"], 1.0), v3(&c["x"], 1.0), v3(&c["z"], 1.0)) else { continue };
            let ours = d["mate_connectors"].as_array().into_iter().flatten().find(|m| m["name"] == name).and_then(|m| Some((v3(&m["origin"], mm)?, v3(&m["x"], 1.0)?, v3(&m["z"], 1.0)?)));
            let why = match ours {
                None => "mate connector not built".to_string(),
                Some((o, x, z)) if o.distance(lo) > 1e-3 || x.dot(lx) < 1.0 - 1e-6 || z.dot(lz) < 1.0 - 1e-6 => {
                    let f = |p: glam::DVec3| format!("({:.3}, {:.3}, {:.3})", p.x, p.y, p.z);
                    format!("mate connector at {} z {} x {}, live {} z {} x {}", f(o), f(z), f(x), f(lo), f(lz), f(lx))
                }
                Some(_) => continue,
            };
            off.push((k, why));
        }
        off.sort();
        for (k, why) in off {
            let name = &reached[k];
            res.differing.push(format!("feature {k} \"{name}\": {why}"));
            if matched.remove(&k) {
                res.matching -= 1;
            }
            if first_k.is_none_or(|f| k < f) {
                first_k = Some(k);
                res.first = Some(format!("feature {k} \"{name}\" (mateConnector): {why}"));
            }
        }
    }
    // Live's regeneration time of each feature, by our feature id: its latest timing (the fresh copy keyed by featureId).
    let live_times: std::collections::HashMap<String, f64> = live.iter().rev().find_map(|l| l["per_feature_ms"].as_object()).into_iter().flatten().filter_map(|(id, ms)| Some((t.ours(id)?.to_string(), ms.as_f64()?))).collect();
    // (The studio the features went into: an Import's own tab, not the document's first, empty one: c2-gamma-imported.)
    let studio = t.tab().map_or(json!({}), |tab| json!({ "tab": tab }));
    drop(t);
    // Our full regeneration: the document reopened, its features listed (their regeneration times), its parts queried.
    let mut fresh = Ctx::new();
    let t0 = std::time::Instant::now();
    let run = |ctx: &mut Ctx, tool: &str, args: Value| noshape_ops::registry::by_tool_name(tool).is_some_and(|op| noshape_ops::registry::run(ctx, op, &args).is_ok());
    let opened = run(&mut fresh, "document_open", json!({ "path": path.to_str().unwrap() }));
    res.open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let list = opened.then(|| noshape_ops::registry::by_tool_name("feature_list").map(|op| noshape_ops::registry::run(&mut fresh, op, &studio))).flatten();
    res.list_ms = t0.elapsed().as_secs_f64() * 1000.0 - res.open_ms;
    let t_query = std::time::Instant::now();
    if opened && run(&mut fresh, "query_parts", studio.clone()) {
        let wall_ms = t0.elapsed().as_secs_f64() * 1000.0;
        res.wall_ms = wall_ms;
        res.regen_ms = Some((wall_ms, live.iter().rev().find_map(|l| l["full_regen_ms"].as_f64())));
        // NOSHAPE_PARITY_SPLIT: where the time goes (open, list, parts), then each Part Studio regenerated again from
        // scratch split into its features and the display (meshes).
        if std::env::var_os("NOSHAPE_PARITY_SPLIT").is_some() {
            let query_ms = t_query.elapsed().as_secs_f64() * 1000.0;
            eprintln!("SPLIT {name}: open {:.0} ms, feature_list {:.0} ms, query_parts {query_ms:.0} ms, total {wall_ms:.0} ms", res.open_ms, res.list_ms);
            let mut again = noshape_ops::Ctx::new();
            if let Ok(od) = again.open(&path) {
                let tabs: Vec<_> = od.doc().ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::document::TabContent::PartStudio(_))).map(|t| t.id).collect();
                for tab in tabs {
                    let t = std::time::Instant::now();
                    let Ok(r) = od.regenerate(tab, None) else { continue };
                    let total = t.elapsed().as_secs_f64() * 1000.0;
                    let tris: usize = r.display.bodies.iter().map(|b| b.mesh.indices.len() / 3).sum();
                    let features: f64 = r.display.features.iter().map(|f| f.time_ms as f64).sum();
                    eprintln!("SPLIT {name}:   regenerate {total:.0} ms: features {features:.0} ms, display {:.0} ms, {} bodies, {tris} triangles", total - features, r.display.bodies.len());
                }
            }
        }
        // NOSHAPE_MEASURE_CORPUS=<dir>: pairs of each Part Studio's final solid parts (the nearest, a middle and the
        // farthest by their boxes) as BREP compounds of the two, for the measure replay (kernel measure_replay).
        if let Some(dir) = std::env::var_os("NOSHAPE_MEASURE_CORPUS") {
            let _ = std::fs::create_dir_all(&dir);
            let mut again = noshape_ops::Ctx::new();
            if let Ok(od) = again.open(&path) {
                let tabs: Vec<_> = od.doc().ordered_tabs().into_iter().filter(|t| matches!(t.content, noshape_model::document::TabContent::PartStudio(_))).map(|t| t.id).collect();
                for (k, tab) in tabs.into_iter().enumerate() {
                    let Ok(r) = od.regenerate(tab, None) else { continue };
                    let solids: Vec<(noshape_kernel::Shape, noshape_kernel::BoundingBox)> = r.context.bodies.iter().filter(|b| b.shape.count(noshape_kernel::ShapeType::Solid) > 0).filter_map(|b| Some((b.shape.clone(), b.shape.bounding_box(false).ok()?))).take(12).collect();
                    let gap = |a: &noshape_kernel::BoundingBox, b: &noshape_kernel::BoundingBox| (a.min - b.max).max(b.min - a.max).max(glam::DVec3::ZERO).length();
                    let mut pairs: Vec<(f64, usize, usize)> = (0..solids.len()).flat_map(|i| (i + 1..solids.len()).map(move |j| (i, j))).map(|(i, j)| (gap(&solids[i].1, &solids[j].1), i, j)).collect();
                    pairs.sort_by(|x, y| x.0.total_cmp(&y.0).then((x.1, x.2).cmp(&(y.1, y.2))));
                    let picks: Vec<usize> = if pairs.len() <= 3 { (0..pairs.len()).collect() } else { vec![0, pairs.len() / 2, pairs.len() - 1] };
                    for (n, &p) in picks.iter().enumerate() {
                        let (_, i, j) = pairs[p];
                        let pair = noshape_kernel::Shape::compound(&[solids[i].0.clone(), solids[j].0.clone()]);
                        if let Ok(bytes) = pair.to_brep_bytes() {
                            let _ = std::fs::write(Path::new(&dir).join(format!("{name}-{k}-{n}.brep")), bytes);
                        }
                    }
                }
            }
        }
        // Its slowest features (the Regeneration times panel's).
        if let Some(Ok(list)) = list {
            res.features_ms = list.value["regen_ms"].as_f64();
            for f in list.value["features"].as_array().into_iter().flatten() {
                let (Some(id), Some(name), Some(ours)) = (f["id"].as_str(), f["name"].as_str(), f["regen_ms"].as_f64()) else { continue };
                // One model run (NOSHAPE_PARITY_ONLY): each feature's time against live's.
                if std::env::var_os("NOSHAPE_PARITY_ONLY").is_some() {
                    println!("  {name}: {ours:.0} ms, live {}", live_times.get(id).map_or("-".to_string(), |l| format!("{l:.0} ms")));
                }
                if let Some(l) = live_times.get(id).filter(|l| ours >= 10.0 * l.max(1.0) && ours - **l >= 50.0) {
                    res.slow_features.push((name.to_string(), ours, *l));
                }
            }
            let mut times: Vec<(String, f64)> = list.value["features"].as_array().into_iter().flatten().filter_map(|f| Some((f["name"].as_str()?.to_string(), f["regen_ms"].as_f64()?))).collect();
            res.timed = times.iter().map(|t| t.0.clone()).collect();
            times.sort_by(|a, b| b.1.total_cmp(&a.1));
            res.slowest = times.into_iter().take(3).filter(|t| t.1 >= 1.0).collect();
        }
        // The speed case compares like with like (lead 11-08): live's `full_regen_ms` is its Regeneration times panel,
        // the features' regeneration alone, so ours is the feature list's (our panel's) total, not the wall time with
        // the parts' mass properties and the display build (the opens cases time the shown model).
        // A gap (>= 100 ms and >= 2x live's) is the median of 3 runs (live speed audit 11-26: one run on a loaded host).
        if let (Some(features), Some(r)) = (res.features_ms, res.regen_ms.as_mut()) {
            r.0 = match r.1 {
                Some(l) if features >= 2.0 * l && features - l >= 100.0 => median_of_fresh(&path, &studio, features),
                _ => features,
            };
        }
    }
    // NOSHAPE_PARITY_SAVE=<dir>: the translated document kept there (its
    // Monitor, its features in the app).
    if let Some(dir) = std::env::var_os("NOSHAPE_PARITY_SAVE") {
        let _ = std::fs::create_dir_all(&dir);
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::copy(format!("{}{ext}", path.display()), Path::new(&dir).join(format!("{name}.noshape{ext}")));
        }
    }
    res
}

pub(crate) fn read_model(dir: &Path) -> Option<(Value, Vec<Value>, String)> {
    let mut features: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("features.json")).ok()?).ok()?;
    read_studios(dir, &mut features);
    // Live's sketch bodies at the final state: sketches.json (or an assembly corpus studio's <element>.sketches.json
    // copied beside it).
    let sketches = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with("sketches.json")));
    if let Some(sk) = sketches.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        features["sketchBodies"] = sk;
    }
    // Live's mate connectors at the end of the list (live 11-21 13:59, evMateConnector: `{ "connectors": { feature id:
    // { name, origin_mm, x, z } } }`), compared with ours.
    if let Some(c) = std::fs::read_to_string(dir.join("connectors.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        features["liveConnectors"] = c["connectors"].clone();
    }
    if let Ok(t) = std::fs::read_to_string(dir.join("context.jsonl")) {
        features["contextEntities"] = t.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).collect();
    }
    import_files(dir, &mut features);
    // The states after each feature, and the last line's regeneration times.
    let mut live: Vec<Value> = std::fs::read_to_string(dir.join("live.jsonl")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|l| l.get("index").is_some() || l.get("full_regen_ms").is_some()).collect();
    // The UI fetch's boxes are the client's body bounds, loose around swept B-spline faces (live 2052): ours only has
    // to lie inside them.
    let source: Value = std::fs::read_to_string(dir.join("source.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if source["fetchedBy"]["live.jsonl"].as_str().is_some_and(|f| f.starts_with("UI")) {
        live.iter_mut().filter(|l| l.get("index").is_some()).for_each(|l| l["looseBoxes"] = json!(true));
    }
    // Sketch constraints' model references (refs-sk.jsonl, live's sketch fetch) under refs.jsonl's, which win: a
    // refetched refs.jsonl may lack some (c2-hunting-knife's Sketch 6 points Ic, Id).
    let refs = ["refs-sk.jsonl", "refs.jsonl"].map(|f| std::fs::read_to_string(dir.join(f)).unwrap_or_default()).join("\n");
    // The Part Studios its Derived features take parts from (derived/<element id>/, fetched like a document at the
    // version they use): their features and states, for the translator to build first.
    for d in std::fs::read_dir(dir.join("derived")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("features.json").is_file()) {
        let Some(element) = d.file_name().map(|n| n.to_string_lossy().to_string()) else { continue };
        if let Some((doc, lines, refs)) = read_model(&d) {
            features["derivedSources"][element.as_str()] = json!({ "doc": doc, "live": lines, "refs": refs });
        }
    }
    // Onshape's standard frame profile studios (derived/<element>/options.tsv: index, option id, display name).
    for d in std::fs::read_dir(dir.join("derived")).into_iter().flatten().flatten().map(|e| e.path()) {
        let (Some(element), Ok(text)) = (d.file_name().map(|n| n.to_string_lossy().to_string()), std::fs::read_to_string(d.join("options.tsv"))) else { continue };
        for row in text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<_>>()) {
            if let [_, id, name, ..] = row.as_slice() {
                features["profileOptions"][element.as_str()][*id] = json!(name);
            }
        }
    }
    Some((features, live, refs))
}

/// Import features' files: imports/<foreign id>.json names the file beside it (`file`, or `path` in live's later layout,
/// the id then its own name), as `foreignFiles`.
fn import_files(dir: &Path, features: &mut Value) {
    for e in std::fs::read_dir(dir.join("imports")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")) {
        let Some(meta) = std::fs::read_to_string(&e).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
        let stem = e.file_stem().map(|s| s.to_string_lossy().to_string());
        if let (Some(id), Some(file)) = (meta["foreignId"].as_str().or(stem.as_deref()), meta["file"].as_str().or(meta["path"].as_str())) {
            // Live's export of the Part Studio (the upload is gone): already as the Import feature placed it.
            let placed = meta["fetchedBy"].as_str().is_some_and(|f| f.contains("translation of the Part Studio"));
            features["foreignFiles"][id] = json!({ "path": dir.join("imports").join(file).to_string_lossy(), "placed": placed });
        }
    }
}

/// The document's own Feature Studios: studios/<elementId>.fs (its source,
/// the std it pins in its header) and optional <elementId>.json ({ "name", … }),
/// into `features`' `featureStudios`.
fn read_studios(dir: &Path, features: &mut Value) {
    // Files the studios import (icons, CSVs): <eid>.blob, named in <eid>.json.
    let mut blobs: Vec<PathBuf> = std::fs::read_dir(dir.join("studios")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "blob")).collect();
    blobs.sort();
    for e in blobs {
        let meta: Value = std::fs::read_to_string(e.with_extension("json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        if let (Some(id), Some(name)) = (e.file_stem().map(|s| s.to_string_lossy().to_string()), meta["name"].as_str()) {
            features["fileElements"][id.as_str()] = json!({ "path": e.to_string_lossy(), "name": name });
        }
    }
    if let Ok(entries) = std::fs::read_dir(dir.join("studios")) {
        // By name: the directory's order is the file system's (it differs by host), and the studios compile in this order.
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "fs")).collect();
        paths.sort();
        for e in paths {
            let (Some(id), Ok(source)) = (e.file_stem().map(|s| s.to_string_lossy().to_string()), std::fs::read_to_string(&e)) else { continue };
            let meta: Value = std::fs::read_to_string(e.with_extension("json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
            let mut studio = if meta.is_object() { meta } else { json!({}) };
            studio["source"] = json!(source);
            if studio["name"].is_null() {
                studio["name"] = json!(id);
            }
            if !features["featureStudios"].is_object() {
                features["featureStudios"] = json!({});
            }
            features["featureStudios"][id.as_str()] = studio;
        }
    }
}

/// `fetched`'s Feature Studios (read_studios') that `features`' own import, and those they import in turn, by the element
/// id ending an import's path; with the files they import (icons) when it has any. Also the studios its custom features
/// name in their namespace ("e<element>::m…", asm-bjr-config's setData and custDesc from other documents).
fn add_imported_studios(features: &mut Value, fetched: &Value) {
    let Some(pool) = fetched["featureStudios"].as_object() else { return };
    let named: Vec<String> = features["features"].as_array().into_iter().flatten().filter_map(|f| f["namespace"].as_str()?.split("::").find_map(|p| p.strip_prefix('e')).map(str::to_string)).collect();
    for id in named {
        if let Some(studio) = pool.get(&id).filter(|_| features["featureStudios"][id.as_str()].is_null()) {
            if !features["featureStudios"].is_object() {
                features["featureStudios"] = json!({});
            }
            features["featureStudios"][id.as_str()] = studio.clone();
        }
    }
    let mut todo: Vec<String> = features["featureStudios"].as_object().into_iter().flatten().filter_map(|(_, s)| s["source"].as_str().map(str::to_string)).collect();
    if todo.is_empty() {
        return;
    }
    while let Some(source) = todo.pop() {
        let paths = source.split("import(").skip(1).filter_map(|r| r.split_once("path")?.1.split('"').nth(1)).map(|p| p.rsplit('/').next().unwrap_or(p).to_string()).collect::<Vec<_>>();
        for id in paths {
            if !features["featureStudios"][id.as_str()].is_null() {
                continue;
            }
            let Some(studio) = pool.get(&id) else { continue };
            features["featureStudios"][id.as_str()] = studio.clone();
            todo.extend(studio["source"].as_str().map(str::to_string));
        }
    }
    for (id, file) in fetched["fileElements"].as_object().into_iter().flatten() {
        if features["fileElements"][id.as_str()].is_null() {
            features["fileElements"][id.as_str()] = file.clone();
        }
    }
}

#[test]
fn assembly_studios_take_the_feature_studios_theirs_import() {
    let fetched = json!({ "featureStudios": {
        "aaa": { "name": "A", "source": "export import(path : \"d1/v1/bbb\", version : \"x\");" },
        "bbb": { "name": "B", "source": "import(path : \"onshape/std/common.fs\", version : \"1948.0\");" },
        "ccc": { "name": "C", "source": "" },
    } });
    let mut features = json!({ "featureStudios": { "own": { "name": "Own", "source": "export import(path : \"aaa\", version : \"y\");" } } });
    add_imported_studios(&mut features, &fetched);
    let mut ids: Vec<&String> = features["featureStudios"].as_object().unwrap().keys().collect();
    ids.sort();
    assert_eq!(ids, ["aaa", "bbb", "own"]);
    // A studio with no Feature Studios of its own takes none.
    let mut plain = json!({});
    add_imported_studios(&mut plain, &fetched);
    assert!(plain["featureStudios"].is_null());
    // One whose custom feature names a studio of another document in its namespace takes it, and what it imports.
    let mut custom = json!({ "features": [{ "featureType": "setData", "namespace": "d0123::v4567::eaaa::m89ab" }] });
    add_imported_studios(&mut custom, &fetched);
    let mut ids: Vec<&String> = custom["featureStudios"].as_object().unwrap().keys().collect();
    ids.sort();
    assert_eq!(ids, ["aaa", "bbb"]);
}

/// The documents under `root` that `has` what the test measures, sorted: some must be there, and every one
/// NOSHAPE_PARITY_ONLY names (a run that measures nothing never passes).
fn parity_documents(root: &Path, only: Option<&str>, has: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root).map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| has(p)).collect()).unwrap_or_default();
    dirs.sort();
    assert!(!dirs.is_empty(), "nothing to measure in {}", root.display());
    let there = |name: &str| dirs.iter().any(|d| d.file_name().is_some_and(|n| n == name));
    // ("<document>+<assembly>": a document's other assembly.)
    let missing: Vec<&str> = only.into_iter().flat_map(|o| o.split(',')).filter(|n| !there(n.split('+').next().unwrap_or(n))).collect();
    assert!(missing.is_empty(), "not in {}: {}", root.display(), missing.join(", "));
    dirs
}

/// Every document's Feature Studios (live's FeatureScript corpus, studios/
/// fetched before its features): each compiled in a new document at the std
/// its header pins, as parity_models loads them; per document what fails to
/// compile and how long it took, then the commonest errors (host / std
/// differences, core tickets).
#[test]
#[ignore = "T2: live's corpus from /root/parity/models (other people's work, never in the repo)"]
fn parity_feature_studios() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let dirs = parity_documents(&root, None, |p| p.join("studios").is_dir());
    let (mut studios, mut failed) = (0, 0);
    let mut unread: Vec<String> = Vec::new();
    let mut errors: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let mut doc = json!({ "features": [] });
        read_studios(&dir, &mut doc);
        let n = doc["featureStudios"].as_object().map(|m| m.len()).unwrap_or(0);
        if n == 0 {
            continue;
        }
        let mut ctx = Ctx::new();
        let t0 = std::time::Instant::now();
        let t = match Translator::open(&mut ctx, &scratch(&format!("fs-{name}.noshape")), &doc, Default::default()) {
            Ok(t) => t,
            Err(e) => {
                println!("{name}: not opened: {e}");
                unread.push(name);
                continue;
            }
        };
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        studios += n;
        failed += t.custom_failures.len();
        let pins: Vec<String> = t.std_pins.iter().map(|(s, pin, served)| format!("{s} pins {pin}, served {served}")).collect();
        println!("{name}: {}/{n} Feature Studios compile ({ms:.0} ms; {})", n - t.custom_failures.len(), pins.join(", "));
        for f in t.custom_failures.iter().chain(&t.notes) {
            println!("  {f}");
        }
        for f in &t.custom_failures {
            // The first error without its line, numbers as #.
            let first = f.split("failed to compile: ").nth(1).unwrap_or(f).split(" (line").next().unwrap_or("");
            let key: String = first.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect();
            errors.entry(key).or_default().push(name.clone());
        }
    }
    println!("parity_feature_studios: {}/{studios} Feature Studios compile", studios - failed);
    let mut common: Vec<_> = errors.into_iter().collect();
    common.sort_by_key(|c| std::cmp::Reverse(c.1.len()));
    for (e, docs) in common.iter().take(15) {
        println!("  {} × {e} ({})", docs.len(), docs.iter().take(4).cloned().collect::<Vec<_>>().join(", "));
    }
    assert!(unread.is_empty(), "not measured: {}", unread.join(", "));
    assert!(studios > 0, "no Feature Studio measured");
}

/// Every document under /root/parity/models (NOSHAPE_PARITY_MODELS; one
/// name with NOSHAPE_PARITY_ONLY): the first feature that differs per
/// document, what wasn't translated, and the score. Writes report.json next
/// to the models; NOSHAPE_PARITY_INDEX=1 rewrites tests/parity-models/index.json
/// from their source.json. The models are on this machine only: run it here
/// (NOSHAPE_RB_LOCAL=1 with tools/tiers/rb.sh), or copy them and point
/// NOSHAPE_PARITY_MODELS at the copy.
/// The data exchange suite (docs/PARITY-SUITES.md §3), per document under NOSHAPE_EXCHANGE (default
/// /root/parity/exchange): live's exports of its Part Studio (live.step, live.x_t, live.igs, live.stl, mm) imported
/// in ours, the parts compared with live's own import of the same file (live-self.json, by format); and ours (the
/// corpus document rebuilt from NOSHAPE_PARITY_MODELS) exported as ours.<ext> for live to import, live's import of
/// them (live-ours.json) compared with live-self.json once given. Counts exact, volume and area within live's band
/// or 1e-6; an STL's mesh by its parts, volume and area only.
#[test]
#[ignore = "T2: live's exports from /root/parity/exchange (other people's work, never in the repo)"]
fn exchange_round_trip() {
    const FORMATS: [(&str, &str); 7] = [("STEP", "step"), ("PARASOLID", "x_t"), ("IGES", "igs"), ("ACIS", "sat"), ("STL", "stl"), ("OBJ", "obj"), ("3MF", "3mf")];
    // Mesh formats: by their parts' volume and area, not topology.
    let mesh = |format: &str| matches!(format, "STL" | "OBJ" | "3MF");
    let root = PathBuf::from(std::env::var("NOSHAPE_EXCHANGE").unwrap_or_else(|_| "/root/parity/exchange".into()));
    let models = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let only = std::env::var("NOSHAPE_PARITY_ONLY").ok();
    let read_json = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
    let dirs = parity_documents(&root, only.as_deref(), |p| p.is_dir());
    let mesh_counts = |mut v: Vec<PartState>| {
        for p in &mut v {
            (p.faces, p.edges, p.vertices, p.body_type) = (0, 0, 0, String::new());
        }
        v
    };
    // The last import's own time (document_create and import_files, not the query of its parts after: live's times are
    // its translations').
    let import_secs = std::cell::Cell::new(0.0);
    // A file imported into a new mm document with live's import options (`unit`, `yAxisIsUp`, `flattenAssemblies`:
    // the dialog's Combine to a single Part Studio, `joinAdjacentSurfaces`): its first Part Studio's parts and its new
    // tabs (kind, name; not the file's).
    let import_with = |doc: &Path, file: &Path, o: &Value| -> Result<(Vec<PartState>, Tabs), String> {
        let _ = std::fs::remove_file(doc);
        let started = std::time::Instant::now();
        let mut ctx = Ctx::new();
        let mut op = |tool: &str, args: Value| -> Result<Value, String> {
            let op = noshape_ops::registry::by_tool_name(tool).ok_or_else(|| format!("no tool {tool}"))?;
            noshape_ops::registry::run(&mut ctx, op, &args).map(|o| o.value).map_err(|e| e.to_json().to_string())
        };
        let yes = |k: &str| o[k] == "true";
        let args = json!({ "files": [file], "mesh_unit": o["unit"].as_str().unwrap_or("Millimeter"), "y_up": yes("yAxisIsUp"), "combine": yes("flattenAssemblies"), "join": yes("joinAdjacentSurfaces"), "iges_postprocessing": yes("useIGESImportPostProcessing"), "density": yes("importMaterialDensity") });
        let r = op("document_create", json!({ "path": doc, "length_unit": "mm" })).and_then(|_| op("import_files", args));
        import_secs.set(started.elapsed().as_secs_f64());
        let r = r.map_err(|e| format!("import failed: {e}"))?;
        let tabs: Vec<&Value> = r["tabs"].as_array().into_iter().flatten().filter(|t| t["kind"] != "File").collect();
        let studio = tabs.iter().find(|t| t["kind"] == "Part Studio").map_or(r["first"].clone(), |t| t["id"].clone());
        let named = tabs.iter().map(|t| (t["kind"].as_str().unwrap_or_default().to_string(), t["name"].as_str().unwrap_or_default().to_string())).collect();
        op("query_parts", json!({ "tab": studio })).map(|q| (parts_from_query(&q), named)).map_err(|e| format!("import failed: {e}"))
    };
    let import_in = |doc: &Path, file: &Path, unit: &str, y_up: bool| import_with(doc, file, &json!({ "unit": unit, "yAxisIsUp": y_up.to_string() })).map(|(p, _)| p);
    let import = |doc: &Path, file: &Path| import_in(doc, file, "Millimeter", false);
    let (mut imports, mut imports_ok, mut exports, mut exports_ok, mut waiting, mut selfs_ok) = (0, 0, 0, 0, 0, 0);
    // Our export and import times against live's translations' (live-times.json: format, "import-<format>",
    // "drawing-<format>": seconds): (ours at or under live's, timed).
    let (mut faster, mut timed) = (0, 0);
    let mut time = |name: &str, what: &str, ours: f64, live: &Value| {
        let Some(l) = live.as_f64() else { return };
        timed += 1;
        faster += usize::from(ours <= l);
        println!("{name}: time {what}: ours {ours:.3} s, live {l:.3} s");
    };
    let (mut drawings, mut drawings_ok) = (0, 0);
    let (mut option_imports, mut option_imports_ok, mut option_exports, mut option_exports_ok) = (0, 0, 0, 0);
    // live-opt-self.json's cases and their files.
    // (Live can't import its own OBJ zip: the bare .obj, in metres, is the "-OBJ" case.)
    const OPTION_FILES: [(&str, &str); 48] = [
        ("STEP-AP203", "live-opt-ap203.step"),
        ("PARASOLID-28.0", "live-opt-v28.x_t"),
        ("IGES-COMPAT", "live-opt-compat.igs"),
        ("STL-TEXT-INCH", "live-opt-text-inch.stl"),
        ("STL-CUSTOM", "live-opt-custom.stl"),
        ("STL-FINE", "live-opt-fine.stl"),
        ("STL-COARSE", "live-opt-coarse.stl"),
        ("STL-YUP", "live-opt-yup.stl"),
        ("STL-YUP-PLAIN", "live-opt-yup.stl"),
        ("OBJ-FINE", "live-opt-fine.obj.zip"),
        ("OBJ-COARSE", "live-opt-coarse.obj.zip"),
        ("OBJ-YUP", "live-opt-yup.obj.zip"),
        ("OBJ-FINE-OBJ", "live-opt-fine.obj"),
        ("OBJ-COARSE-OBJ", "live-opt-coarse.obj"),
        ("OBJ-YUP-OBJ", "live-opt-yup.obj"),
        ("3MF-FINE", "live-opt-fine.3mf"),
        ("3MF-COARSE", "live-opt-coarse.3mf"),
        ("GLTF", "live-opt.gltf"),
        ("GLB", "live-opt.glb"),
        ("RHINO-V5", "live-opt-v5.3dm"),
        ("RHINO-V8", "live-opt-v8.3dm"),
        ("STEP-FLAT", "live.step"),
        ("STEP-NOFLAT", "live.step"),
        ("IGES-COMPAT-JOIN", "live-opt-compat.igs"),
        ("STL-CM", "live-opt-fine.stl"),
        ("STL-FT", "live-opt-fine.stl"),
        ("STEP-INCH", "live-opt-inch.step"),
        ("STL-SPLIT", "live-opt-split.stl.zip"),
        ("STEP-SPLIT", "live-opt-split.step.zip"),
        ("ASM-STEP-NOFLAT", "live-opt-asm-clamp.step"),
        ("ASM-STEP-FLAT", "live-opt-asm-clamp.step"),
        // Batch 2 (live 11-21, behaviours "Exchange option coverage, batch 2").
        ("JT", "live.jt"),
        ("PVZ-GROUPED", "live-opt-pvz-grouped.pvz"),
        ("PVZ-SPLIT", "live-opt-pvz-split.pvz"),
        ("GLB-COARSE", "live-opt-coarse.glb"),
        ("GLB-FINE", "live-opt-fine.glb"),
        ("GLB-COMPRESS", "live-opt-compress.glb"),
        ("GLTF-COMPRESS", "live-opt-compress.gltf"),
        ("PARASOLID-25.0", "live-opt-v25.x_t"),
        ("PARASOLID-33.1", "live-opt-v33.x_t"),
        ("RHINO-V2", "live-opt-v2.3dm"),
        ("RHINO-V4", "live-opt-v4.3dm"),
        ("RHINO-V6", "live-opt-v6.3dm"),
        ("RHINO-V7", "live-opt-v7.3dm"),
        ("STEP-PRE-AUTO", "live-opt-pre-auto.step"),
        ("STEP-PRE-BSURF", "live-opt-pre-bsurf.step"),
        // (Live imported its compatibility-mode file with IGES post-processing.)
        ("IGES-POSTPROC", "live-opt-compat.igs"),
        ("PARASOLID-DENSITY", "live.x_t"),
    ];
    // Cases of live's import options only (their files exported as the default ones, or from an Assembly): not
    // exported by ours again.
    const IMPORT_ONLY: [&str; 9] = ["STEP-FLAT", "STEP-NOFLAT", "IGES-COMPAT-JOIN", "STL-CM", "STL-FT", "ASM-STEP-NOFLAT", "ASM-STEP-FLAT", "IGES-POSTPROC", "PARASOLID-DENSITY"];
    // A case's format ("ASM-STEP-…": an Assembly's STEP).
    let case_format = |case: &str| case.trim_start_matches("ASM-").split('-').next().unwrap_or_default().to_string();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) {
            continue;
        }
        let (selfs, theirs) = (read_json(&dir.join("live-self.json")), read_json(&dir.join("live-ours.json")));
        let times = read_json(&dir.join("live-times.json"));
        // Live's own import of a format, unless it is off from its Parasolid import's volume by over 0.1 % (live read
        // its own STEP of cf-wave-spring as 7559 mm³ for 916.5: Onshape's failure is no target): then the Parasolid's.
        let volume = |v: &[PartState]| v.iter().filter_map(|p| p.volume).sum::<f64>();
        // Live's own import holding only some of its Parasolid's parts, each at its volume: the format can't hold the
        // rest (IGES and ACIS drop c2-hex-bookcase-derived's mesh part "imported"), not an import off its file.
        // (By volume: our IGES names its parts "Part n".)
        let same = |p: &PartState, o: &PartState| p.volume.zip(o.volume).is_some_and(|(a, b)| (a - b).abs() <= 1e-3 * a.abs());
        let dropped = |own: &[PartState], x: &[PartState]| own.len() < x.len() && own.iter().all(|o| x.iter().any(|p| same(p, o)));
        // The Parasolid's parts such a format holds (all of them otherwise).
        let kept = |own: &[PartState], x: &[PartState]| -> Vec<PartState> {
            if dropped(own, x) { x.iter().filter(|p| own.iter().any(|o| same(p, o))).cloned().collect() } else { x.to_vec() }
        };
        let xt = (!selfs["PARASOLID"].is_null()).then(|| parts_from_live_import(&selfs["PARASOLID"], false));
        // Live's OBJ and 3MF are meshes of their own, coarser than its STL (c2-rings-loft 26760 triangles for 36738)
        // and live has no import of them: the file's own mesh, as ours reads it (the file's triangle sums: faceblend's
        // OBJ 136841.2892 mm³ both, its 3MF 136841.2709).
        let file_mesh: HashMap<&str, Vec<PartState>> = FORMATS
            .iter()
            .filter(|(f, _)| matches!(*f, "OBJ" | "3MF") && selfs[*f].is_null())
            .filter_map(|(f, ext)| {
                let file = [format!("live.{ext}"), format!("live.{ext}.zip")].into_iter().map(|n| dir.join(n)).find(|p| p.is_file())?;
                import(&scratch(&format!("{name}-own-{ext}.noshape")), &file)
                    .ok()
                    // (Its box pairs parts of one volume, sm-louver's louvers: ours inside it, grown by live's chord.)
                    .map(|parts| {
                        let grow = |b: [[f64; 3]; 2]| [b[0].map(|c| c - LIVE_STL_CHORD_MM * 1e-3), b[1].map(|c| c + LIVE_STL_CHORD_MM * 1e-3)];
                        (*f, mesh_counts(parts).into_iter().map(|p| PartState { bbox: p.bbox.map(grow), bbox_outer: true, centroid: None, centroid_band: None, ..p }).collect())
                    })
            })
            .collect();
        // `ours`: what live's import of our file is held to (an STL of live's off its model by over 1 %: the model's).
        // (No own import of ACIS: its Parasolid's.)
        let model_mesh = || {
            let chord = LIVE_STL_CHORD_MM * 1e-3;
            xt.as_ref().map(|x| {
                mesh_counts(x.clone())
                    .into_iter()
                    .map(|p| PartState { volume_band: p.volume.zip(p.area).map(|(v, a)| [v - a * chord, v + a * chord]), area: None, area_band: None, ..p })
                    .collect::<Vec<_>>()
            })
        };
        // The model's mesh parts as an option case's import sizes them: its unit over the file's (live's fine STL in
        // mm imported in Centimeter or Foot); unscaled where the case doesn't say the file's unit.
        let model_mesh_in = |case: &Value| {
            let mm = |u: &str| match u.to_lowercase().as_str() {
                "millimeter" => Some(1.0),
                "centimeter" => Some(10.0),
                "meter" => Some(1000.0),
                "inch" => Some(25.4),
                "foot" => Some(304.8),
                "yard" => Some(914.4),
                _ => None,
            };
            let export = &case["export"];
            let from = export["units"].as_str().map(str::to_string).or_else(|| export["via"].as_str()?.split("units=").nth(1)?.split('&').next().map(str::to_string));
            let k: f64 = from.as_deref().and_then(mm).zip(case["import"]["unit"].as_str().and_then(mm)).map_or(1.0, |(f, t)| t / f);
            model_mesh().map(|v| {
                v.into_iter()
                    .map(|p| PartState {
                        volume: p.volume.map(|x| x * k.powi(3)),
                        volume_band: p.volume_band.map(|b| b.map(|x| x * k.powi(3))),
                        area: p.area.map(|x| x * k * k),
                        area_band: p.area_band.map(|b| b.map(|x| x * k * k)),
                        bbox: p.bbox.map(|b| b.map(|c| c.map(|x| x * k))),
                        centroid: p.centroid.map(|c| c.map(|x| x * k)),
                        centroid_band: p.centroid_band.map(|b| b.map(|c| c.map(|x| x * k))),
                        ..p
                    })
                    .collect::<Vec<_>>()
            })
        };
        let expected = |format: &str, ours: bool| -> Option<Vec<PartState>> {
            if mesh(format) && LIVE_MESH_SHEETS.contains(&name.as_str()) {
                return model_mesh();
            }
            if let (Some(own), Some(x)) = (file_mesh.get(format), &xt)
                && own.len() == x.len()
            {
                return Some(held_to_model(own.clone(), x, 2.0, ours, true));
            }
            // (No OBJ or 3MF of live's: the model's parts within Medium's chord. Not live's STL: that one was made at
            // REST's 5° arcs, finer than any preset, and an STL joins or nests parts an OBJ's groups and a 3MF's
            // objects keep apart, live meshcheck-1119.)
            if matches!(format, "OBJ" | "3MF") && selfs[format].is_null() {
                return model_mesh();
            }
            let key = if format == "ACIS" && selfs[format].is_null() { "PARASOLID" } else { format };
            let own = (!selfs[key].is_null()).then(|| parts_from_live_import(&selfs[key], mesh(format)))?;
            match &xt {
                // (Live's import of ours: held to the model; where live's own import is off it, as close as that, a
                // quarter more (live reads its own 32-tooth gear's STEP 9.7 mm³ over its model, ours 10.7; its IGES of
                // either the same); where live fails its own file (the wave spring's STEP), the model's.)
                Some(x) if !mesh(format) && ours => Some(held_to_model(own, x, 1.25, true, false)),
                Some(x) if !mesh(format) && dropped(&own, x) => {
                    let x = kept(&own, x);
                    Some(held_to_model(own, &x, 1.0, false, false))
                }
                Some(x) if !mesh(format) && (volume(&own) - volume(x)).abs() > 1e-3 * volume(x).abs() => {
                    println!("{name}: live's own {format} import is off ({:.3} mm³, its Parasolid's {:.3}): compared with the Parasolid's", volume(&own) * 1e9, volume(x) * 1e9);
                    Some(x.clone())
                }
                // (An STL mesh too, within twice live's own STL's error: the same density, its vertices elsewhere; at
                // 15° cf-spur-gear's 65-tooth gear is 5 % under its model in live's own, 5601 mm³ for 5915.7.)
                Some(x) if mesh(format) => Some(held_to_model(own, x, 2.0, ours, true)),
                Some(x) => Some(held_to_model(own, x, 1.0, false, false)),
                _ => Some(own),
            }
        };
        // Live's files in ours.
        for (format, ext) in FORMATS {
            // (Live's OBJ is a zip of its .obj and .mtl.)
            let Some(file) = [format!("live.{ext}"), format!("live.{ext}.zip")].into_iter().map(|f| dir.join(f)).find(|f| f.is_file()) else { continue };
            imports += 1;
            let ours = import(&scratch(&format!("{name}-import-{ext}.noshape")), &file);
            time(&name, &format!("import {format}"), import_secs.get(), &times[format!("import-{format}")]);
            let diff = match (ours, expected(format, false)) {
                (Err(e), _) => vec![e],
                (Ok(_), None) => vec!["live-self.json has no import of it".into()],
                (Ok(ours), Some(live)) if mesh(format) => differences(&live, &mesh_counts(ours)),
                (Ok(ours), Some(live)) => {
                    let diff = differences(&live, &ours);
                    // Where live's import loses detail against its own model and ours keeps the model's, or splits
                    // no more than live's own import of the same file, its volume and area as that import's (lead
                    // 11-17, as the export rows: c2-rings-loft's live.igs, ours 275/771/514, live's 279/787/524, the
                    // model's 273/762/508): live's shortcoming, not counted against ours.
                    let own = (!selfs[format].is_null()).then(|| parts_from_live_import(&selfs[format], false));
                    // (Live's own import off its model's volume, as its IGES of c2-rings-loft's ring, 565.6 mm³ for
                    // 440.8: counts from the model's Parasolid on.)
                    let xk = xt.as_ref().zip(own.as_ref()).map(|(x, o)| kept(o, x));
                    let held = xk.as_ref().zip(own.as_ref()).and_then(|(x, o)| model_topology(o, x));
                    match (&xk, own) {
                        (Some(x), Some(own))
                            if !diff.is_empty()
                                && (held.as_ref().is_some_and(|h| differences(h, &ours).is_empty())
                                    || (counts_between(held.as_deref().unwrap_or(x), &own, &ours) && differences(&live, &with_counts(&ours, &live)).is_empty())) =>
                        {
                            println!("{name}: live's own {format} import splits its model's edges or faces: ours keeps the model's or splits less (live's shortcoming)");
                            Vec::new()
                        }
                        _ => diff,
                    }
                }
            };
            imports_ok += usize::from(diff.is_empty());
            println!("{name}: ours imports live.{ext}: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
        // Live's exports with options (live-opt-self.json, live 11-20 "Exchange option coverage"): each in ours, as
        // live's import of the same file (a mesh by its parts' volume and area; an STL in inches imported in Inch).
        let opts = read_json(&dir.join("live-opt-self.json"));
        for (case, live_import) in opts.as_object().into_iter().flatten().filter(|(c, _)| *c != "_meta") {
            let Some(file) = OPTION_FILES.iter().find(|(c, _)| c == case).map(|(_, f)| dir.join(f)).filter(|f| f.is_file()) else {
                println!("{name}: option {case}: no file of it here");
                continue;
            };
            if live_import["parts"].as_array().is_none_or(Vec::is_empty) {
                println!("{name}: option {case}: live doesn't import it ({})", live_import["importResult"]["error"].as_str().unwrap_or("no parts"));
                continue;
            }
            let format = case_format(case);
            let is_mesh = mesh(&format) || matches!(format.as_str(), "GLB" | "GLTF" | "PVZ");
            option_imports += 1;
            let diff = match import_with(&scratch(&format!("{name}-option-{case}.noshape")), &file, &live_import["import"]) {
                Err(e) => vec![e],
                Ok((ours, tabs)) => {
                    // (Live's mesh read as sheets: the model's solids, as the rows above.)
                    let live = match model_mesh_in(live_import) {
                        Some(m) if mesh(&format) && LIVE_MESH_SHEETS.contains(&name.as_str()) => m,
                        _ => parts_from_live_import(live_import, is_mesh),
                    };
                    // Live's import empty (its PVZ of c2-housing-draft: a sheet of no faces, its file's mesh not
                    // closed; ours has the mesh as sheets): its parts by name only.
                    let names_only = |v: &[PartState]| -> Vec<PartState> { v.iter().map(|p| PartState { name: p.name.clone(), ..Default::default() }).collect() };
                    let empty = !live.is_empty() && live.iter().all(|p| p.volume.is_none() && p.area.is_none());
                    let mut diff = if empty { differences(&names_only(&live), &names_only(&ours)) } else if is_mesh { differences(&live, &mesh_counts(ours.clone())) } else { differences(&live, &ours) };
                    // Its tabs as live's (an Assembly's STEP: "<file> parts" and the Assembly, or one Part Studio when
                    // flattened), live's names without the copy document's prefix and " (n)".
                    let result = &live_import["importResult"];
                    let theirs: Vec<(String, String)> = result["types"].as_array().into_iter().flatten().zip(result["names"].as_array().into_iter().flatten()).map(|(t, n)| {
                        let kind = if t == "ASSEMBLY" { "Assembly" } else { "Part Studio" };
                        let n = n.as_str().unwrap_or_default();
                        let n = n.strip_prefix(&format!("{name}.")).unwrap_or(n);
                        let n = n.rsplit_once(" (").filter(|(_, k)| k.trim_end_matches(')').parse::<u32>().is_ok()).map_or(n, |(a, _)| a);
                        (kind.to_string(), n.to_string())
                    }).collect();
                    if !theirs.is_empty() && tabs != theirs {
                        diff.push(format!("tabs {tabs:?}, live {theirs:?}"));
                    }
                    // The parts' names where an Assembly's instances name them (flattened: repeats suffixed _1, _2).
                    if case.starts_with("ASM-") {
                        let sorted = |v: Vec<String>| {
                            let mut v = v;
                            v.sort();
                            v
                        };
                        let (o, l) = (sorted(ours.iter().map(|p| p.name.clone()).collect()), sorted(live.iter().map(|p| p.name.clone()).collect()));
                        if o != l {
                            let only = |a: &[String], b: &[String]| a.iter().filter(|x| !b.contains(x)).cloned().collect::<Vec<_>>().join(", ");
                            diff.push(format!("part names: ours only [{}], live only [{}]", only(&o, &l), only(&l, &o)));
                        }
                    }
                    diff
                }
            };
            option_imports_ok += usize::from(diff.is_empty());
            println!("{name}: option {case}: ours imports {}: {}", file.file_name().unwrap_or_default().to_string_lossy(), if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
        // Ours in live.
        let Some((features, live, refs)) = read_model(&models.join(&name)) else { continue };
        let mut ctx = Ctx::new();
        let path = scratch(&format!("{name}-export.noshape"));
        let all = live_refs(&live, &refs);
        let mut t = match Translator::open(&mut ctx, &path, &features, all) {
            Ok(t) => t,
            Err(e) => {
                println!("{name}: not rebuilt for export: {e}");
                continue;
            }
        };
        for k in 0..t.len() {
            t.step(k);
        }
        // Our parts named as live's where ours keep their default names (a name is the document's, the user's: live
        // c2-hex-bookcase-derived's "imported" and "shrunk", ours both "Part 1"), each the live part nearest in volume
        // within 1 %: our files carry the names live's import of them reads.
        if let (Ok(q), Some(last)) = (t.call("query_parts", json!({})), live.last()) {
            let theirs: Vec<(&str, f64)> = last["parts"].as_array().into_iter().flatten().filter_map(|p| Some((p["name"].as_str()?, p["volume"].as_f64()?))).collect();
            let default_name = |n: &str| n.strip_prefix("Part ").is_some_and(|k| k.parse::<u32>().is_ok());
            let mut taken: Vec<&str> = Vec::new();
            for (p, mine) in q["parts"].as_array().into_iter().flatten().zip(parts_from_query(&q)) {
                let (Some(id), Some(v)) = (p["id"].as_str(), mine.volume) else { continue };
                let near = theirs.iter().filter(|(n, w)| !taken.contains(n) && (v - w).abs() <= 1e-2 * w.abs()).min_by(|a, b| (v - a.1).abs().total_cmp(&(v - b.1).abs()));
                if let Some((n, _)) = near.filter(|(n, _)| default_name(&mine.name) && *n != mine.name) {
                    taken.push(n);
                    if let Err(e) = t.call("part_rename", json!({ "part": id, "name": n })) {
                        println!("{name}: part {} not renamed \"{n}\": {e}", mine.name);
                    }
                }
            }
        }
        let native = t.call("query_parts", json!({})).map(|q| parts_from_query(&q)).unwrap_or_default();
        for (format, ext) in FORMATS {
            let file = dir.join(format!("ours.{ext}"));
            let mut args = json!({ "format": format, "file": file });
            // STL as live.stl was made, REST's default tessellation: no chord limit, 5° arcs, 15° when the exported
            // parts have over 500 faces (live2 exchange-kw: 498 faces 5°, 501 15°; cf-spur-gear's 848: its Ø10
            // keyway bore 22 segments; live 2319: clamp-hms 4,576 triangles, ours 4,568), and no minimum facet width
            // that binds (radijator's r 0.92 mm arcs in 0.08 mm segments; Medium's 0.254 mm floored ours at 0.17 mm,
            // its area 2.1 times live's error). Compared by volume and area within live's own error, not by triangles
            // (DECISIONS 7210b453e: OCCT's 3 segments on any arc and rows on a cone, parked).
            if mesh(format) {
                args["units"] = json!("Millimeter");
            }
            if format == "STL" {
                args["resolution"] = json!("custom");
                args["chordal_tolerance"] = json!(100);
                args["min_facet_width"] = json!(0.0254);
                args["angular_deviation"] = json!(if native.iter().map(|p| p.faces).sum::<u64>() > 500 { 15 } else { 5 });
            }
            let _ = std::fs::remove_file(&file);
            let started = std::time::Instant::now();
            if let Err(e) = t.call("export_parts", args) {
                println!("{name}: ours.{ext} not exported: {e}");
                continue;
            }
            time(&name, &format!("export {format}"), started.elapsed().as_secs_f64(), &times[format]);
            // (OBJ comes zipped with its .mtl, as live's; a Parasolid with mesh bodies with its .xmm_txt, kept as
            // ours.x_t.zip as live's live.x_t.zip.)
            let file = match (file.is_file(), file.with_extension("zip")) {
                (false, zip) if zip.is_file() && format == "PARASOLID" => {
                    let named = dir.join("ours.x_t.zip");
                    std::fs::rename(&zip, &named).map(|_| named).unwrap_or(zip)
                }
                (false, zip) if zip.is_file() => zip,
                _ => file,
            };
            exports += 1;
            // Ours read back: the same parts as the model's (an STL's mesh by volume and area).
            let back = import(&scratch(&format!("{name}-back-{ext}.noshape")), &file);
            // (An STL is one mesh of all the parts, its facets within the export's chordal tolerance: its volume
            // within 1 % of theirs; of live's import of it once given, where a part inside another is that one's
            // hollow, cf-sheet-metal-model-plus.)
            let total = |v: &[PartState]| v.iter().filter_map(|p| p.volume).sum::<f64>();
            // (STEP, IGES, ACIS: as Onshape's import, faces on one surface merged: a sheet metal model's coplanar walls
            // one face; by volume and area.)
            // (An STL as live will read it: its own mesh's parts, volume and area, against what live's import of it
            // is held to; the file live has may be older.)
            if mesh(format)
                && let (Ok(b), Some(live)) = (&back, expected(format, true))
            {
                let read = mesh_counts(b.clone());
                let d = differences(&live, &read);
                // (Off the bands, an STL passes on its deviation, as live's import of it: DECISIONS fdc24d65f.)
                let why = (format == "STL" && !d.is_empty()).then(|| stl_within_deviation(&dir.join("live.stl"), &file, &read, &live)).flatten();
                println!(
                    "{name}: ours.{ext} as live will read it: {}",
                    match why {
                        Some(why) => format!("off live's bands, within its deviation ({why})"),
                        None if d.is_empty() => "matches".into(),
                        None => d.join("; "),
                    }
                );
            }
            // (Within the edges' tolerance, either side's: `within_edge_tolerance`.)
            let tol = |v: &[PartState]| v.iter().filter_map(|p| p.edge_tolerance).fold(0.0f64, f64::max);
            let diff = match back {
                // (IGES and ACIS leave a mesh part out, as live's: the parts they hold.)
                Ok(b) if matches!(format, "IGES" | "STEP" | "ACIS") => {
                    let native = if format != "STEP" && dropped(&b, &native) { kept(&b, &native) } else { native.clone() };
                    differences(&mesh_counts(within_edge_tolerance(&native, tol(&native).max(tol(&b)))), &mesh_counts(b))
                }
                Ok(b) if mesh(format) => {
                    // (Live's import of it with sheets, as the bottle's and duct's STL or the rings' OBJ: the model's.)
                    let solids = theirs[format]["parts"].as_array().is_some_and(|p| p.iter().all(|p| p["bodyType"] == "SOLID"));
                    let read_by_live = solids.then(|| parts_from_live_import(&theirs[format], true));
                    let (a, n) = (total(&b), read_by_live.as_deref().map_or_else(|| total(&native), total));
                    if (a - n).abs() <= 1e-2 * n.abs() { Vec::new() } else { vec![format!("mesh volume {:.3} mm³, expected {:.3}", a * 1e9, n * 1e9)] }
                }
                Ok(b) => differences(&within_edge_tolerance(&native, tol(&native).max(tol(&b))), &b),
                Err(e) => vec![e],
            };
            selfs_ok += usize::from(diff.is_empty());
            println!("{name}: ours reads ours.{ext} back: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
            let (Some(live), false) = (expected(format, true), theirs[format].is_null()) else {
                waiting += 1;
                continue;
            };
            let read = parts_from_live_import(&theirs[format], mesh(format));
            let mut diff = differences(&live, &read);
            // As for its files in ours: where live's import of its own file splits its model's edges or faces (its
            // IGES writer cuts each periodic face in two, its import joins them back leaving their vertices: pulley02
            // 9/10/4 for the model's 9/8/0) and live's import of ours keeps the model's, live's shortcoming.
            if !mesh(format) && !diff.is_empty() {
                let own = (!selfs[format].is_null()).then(|| parts_from_live_import(&selfs[format], false));
                if let (Some(x), Some(own)) = (&xt, own)
                    && let Some(held) = model_topology(&own, x)
                    && (differences(&held, &read).is_empty() || splits_no_more(&held, &own, &read))
                {
                    println!("{name}: live's own {format} import splits its model's edges or faces: live's import of ours keeps the model's or splits less (live's shortcoming)");
                    diff.clear();
                }
            }
            // An STL off live's volume or area bands passes on its deviation (DECISIONS fdc24d65f): every vertex of
            // live's own mesh within live's chord of ours, ours watertight, each part's mean deviation (|ΔV| / area) from
            // live's import of its own STL (the model as an STL holds it: a part inside another that one's hollow) at
            // most 0.01 mm (cf-sheet-metal-model-plus: 11.6 mm³ under over 11,639 mm², live's vertices within 0.023 mm).
            if format == "STL"
                && !diff.is_empty()
                && let Some(why) = stl_within_deviation(&dir.join("live.stl"), &file, &read, &live)
            {
                println!("{name}: live imports ours.stl: off live's bands, within its deviation ({why})");
                diff.clear();
            }
            exports_ok += usize::from(diff.is_empty());
            println!("{name}: live imports ours.{ext}: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
        // Ours with the same options, read back by ours: held to live's import of its file as the default files are,
        // and the file as live's where the option shows in it (AP203's schema, Parasolid 28's body line, IGES
        // compatibility mode's trimmed surfaces and no MSBO, a text STL).
        for (case, live_import) in opts.as_object().into_iter().flatten().filter(|(c, p)| *c != "_meta" && !IMPORT_ONLY.contains(&c.as_str()) && p["parts"].as_array().is_some_and(|a| !a.is_empty())) {
            let Some(ext) = OPTION_FILES.iter().find(|(c, _)| c == case).and_then(|(_, f)| f.trim_end_matches(".zip").rsplit('.').next()) else { continue };
            let format = case_format(case);
            let format = format.as_str();
            let mut args = json!({ "format": format, "file": dir.join(format!("ours-opt-{}.{ext}", case.to_lowercase())) });
            match case.as_str() {
                "STEP-AP203" => args["version"] = json!("AP203"),
                "IGES-COMPAT" => args["iges_compatibility"] = json!(true),
                "STEP-PRE-AUTO" => args["preprocessing"] = json!("Automatic"),
                "STEP-PRE-BSURF" => args["preprocessing"] = json!("Remove small entities only (advanced) and convert all surfaces to b-surfaces"),
                // (Live's two PVZ cases differ in exportCompositeConstituentsWithOriginalBodyIds only, its files alike.)
                "PVZ-GROUPED" | "PVZ-SPLIT" => args["group_composites"] = json!(true),
                c if c.starts_with("PARASOLID-") => args["version"] = json!(&c["PARASOLID-".len()..]),
                c if c.starts_with("RHINO-V") => args["version"] = json!(&c["RHINO-V".len()..]),
                "STEP-INCH" => args["units"] = json!("Inch"),
                "STL-TEXT-INCH" => {
                    args["stl_text"] = json!(true);
                    args["units"] = json!("Inch");
                }
                "STL-CUSTOM" => {
                    args["resolution"] = json!("Custom");
                    (args["angular_deviation"], args["chordal_tolerance"], args["min_facet_width"]) = (json!(2.5), json!(0.01), json!(0.01));
                }
                c => {
                    if c.ends_with("-COMPRESS") {
                        args["compress"] = json!(true);
                    }
                    if let Some(r) = c.split('-').find(|r| matches!(*r, "FINE" | "COARSE")) {
                        args["resolution"] = json!(if r == "FINE" { "Fine" } else { "Coarse" });
                    }
                }
            }
            if case.split('-').any(|w| w == "YUP") {
                args["y_up"] = json!(true);
            }
            if mesh(format) && args["units"].is_null() {
                args["units"] = json!("Millimeter");
            }
            let file = PathBuf::from(args["file"].as_str().unwrap_or_default());
            let _ = std::fs::remove_file(&file);
            if let Err(e) = t.call("export_parts", args) {
                println!("{name}: option {case}: ours not exported: {e}");
                continue;
            }
            let file = if file.is_file() { file } else { file.with_extension("zip") };
            option_exports += 1;
            let is_mesh = mesh(format) || matches!(format, "GLB" | "GLTF" | "PVZ");
            let unit = live_import["import"]["unit"].as_str().unwrap_or("Millimeter");
            let y_up = live_import["import"]["yAxisIsUp"] == "true";
            let own = parts_from_live_import(live_import, is_mesh);
            let live = match (&xt, model_mesh_in(live_import)) {
                (_, Some(m)) if mesh(format) && LIVE_MESH_SHEETS.contains(&name.as_str()) => m,
                (Some(x), _) => held_to_model(own, x, if is_mesh { 2.0 } else { 1.25 }, true, is_mesh),
                (None, _) => own,
            };
            let mut diff = match import_in(&scratch(&format!("{name}-option-back-{case}.noshape")), &file, unit, y_up) {
                Err(e) => vec![e],
                Ok(b) if is_mesh => differences(&live, &mesh_counts(b)),
                Ok(b) => differences(&live, &b),
            };
            let text = std::fs::read(&file).map(|b| String::from_utf8_lossy(&b[..b.len().min(4 << 20)]).into_owned()).unwrap_or_default();
            let marker = match case.as_str() {
                "STEP-AP203" => Some(("its schema CONFIG_CONTROL_DESIGN", text.contains("CONFIG_CONTROL_DESIGN"))),
                "PARASOLID-28.0" => Some(("SCH_2800000 on its body line", text.contains("SCH_2800000"))),
                "PARASOLID-25.0" => Some(("SCH_2500000 on its body line", text.contains("SCH_2500000"))),
                "PARASOLID-33.1" => Some(("SCH_3301000 on its body line", text.contains("SCH_3301000"))),
                "STEP-PRE-BSURF" => Some(("B-spline surfaces only", text.contains("B_SPLINE_SURFACE") && !text.contains("PLANE(") && !text.contains("CYLINDRICAL_SURFACE"))),
                "GLB-COMPRESS" | "GLTF-COMPRESS" => Some(("Draco meshes (KHR_draco_mesh_compression)", text.contains("KHR_draco_mesh_compression"))),
                c if c.starts_with("RHINO-V") => {
                    // The header's version, right-aligned in 8 columns: 2, 3 and 4 as they are, then 50, 60, 70, 80.
                    let v: u32 = c["RHINO-V".len()..].parse().unwrap_or(0);
                    let want = format!("3D Geometry File Format {:>8}", if v < 5 { v } else { v * 10 });
                    Some(("its header's version", text.starts_with(&want)))
                }
                "IGES-COMPAT" => Some(("trimmed surfaces (144) and no MSBO (186)", iges_entity_count(&text, 144) > 0 && iges_entity_count(&text, 186) == 0)),
                "STL-TEXT-INCH" => Some(("text", text.starts_with("solid"))),
                "STEP-INCH" => Some(("its unit CONVERSION_BASED_UNIT('INCH')", text.contains("CONVERSION_BASED_UNIT('INCH'"))),
                _ => None,
            };
            if let Some((what, false)) = marker {
                diff.push(format!("not as live's file: {what}"));
            }
            option_exports_ok += usize::from(diff.is_empty());
            println!("{name}: option {case}: ours reads ours back: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
        // Unique parts as individual files (live: always a zip, even of one part, its entries "<tab> - <part>.<ext>";
        // live doesn't import it back): ours' entries as live's.
        // (PVZ-SPLIT is live's "composite constituents" option, one file.)
        for (case, f) in OPTION_FILES.iter().filter(|(c, _)| c.ends_with("-SPLIT") && !c.starts_with("PVZ-")) {
            let theirs = dir.join(f);
            if !theirs.is_file() {
                continue;
            }
            let format = case_format(case);
            let file = dir.join(format!("ours-opt-{}.zip", case.to_lowercase()));
            let _ = std::fs::remove_file(&file);
            let mut args = json!({ "format": format, "file": file, "individual": true });
            if mesh(&format) {
                args["units"] = json!("Millimeter");
            }
            option_exports += 1;
            let names = |p: &Path| {
                let mut v = std::fs::read(p).map(|b| zip_names(&b)).unwrap_or_default();
                v.sort();
                v
            };
            let diff = match t.call("export_parts", args) {
                Err(e) => vec![format!("ours not exported: {e}")],
                Ok(_) if names(&file) == names(&theirs) => Vec::new(),
                Ok(_) => vec![format!("entries {:?}, live {:?}", names(&file), names(&theirs))],
            };
            option_exports_ok += usize::from(diff.is_empty());
            println!("{name}: option {case}: ours' zip: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
        // Hidden parts (live-opt-hidden.json, batch 4): left out by default (the dialog's Include hidden unticked),
        // in with include_hidden; the STEP's products as live's.
        let hidden = read_json(&dir.join("live-opt-hidden.json"));
        if let (Some(all), Some(kept)) = (hidden["include"]["names"].as_array(), hidden["exclude"]["names"].as_array()) {
            let names = |v: &[Value]| {
                let mut v: Vec<String> = v.iter().filter_map(|n| n.as_str().map(str::to_string)).collect();
                v.sort();
                v
            };
            let (all, kept) = (names(all), names(kept));
            let parts = t.call("query_parts", json!({})).unwrap_or_default();
            let hide: Vec<Value> = parts["parts"].as_array().into_iter().flatten().filter(|p| p["name"].as_str().is_some_and(|n| !kept.iter().any(|k| k == n))).map(|p| p["id"].clone()).collect();
            let hidden_ok = t.call("feature_set_visibility", json!({ "targets": hide, "hidden": true }));
            for (case, include, want) in [("HIDDEN-EXCLUDED", false, &kept), ("HIDDEN-INCLUDED", true, &all)] {
                let file = dir.join(format!("ours-opt-{}.step", case.to_lowercase()));
                let _ = std::fs::remove_file(&file);
                option_exports += 1;
                let diff = match hidden_ok.as_ref().map_err(String::clone).and_then(|_| t.call("export_parts", json!({ "format": "STEP", "file": file, "include_hidden": include }))) {
                    Err(e) => vec![format!("ours not exported: {e}")],
                    Ok(_) => {
                        let mut ours = step_products(&std::fs::read_to_string(&file).unwrap_or_default());
                        ours.sort();
                        if &ours == want { Vec::new() } else { vec![format!("products {ours:?}, live {want:?}")] }
                    }
                };
                option_exports_ok += usize::from(diff.is_empty());
                println!("{name}: option {case}: ours' STEP: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
            }
            let _ = t.call("feature_set_visibility", json!({ "targets": parts["parts"].as_array().into_iter().flatten().map(|p| p["id"].clone()).collect::<Vec<_>>(), "hidden": false }));
        }
        // A drawing of the Part Studio as live made it (Create drawing, ANSI A, its recommended views) in PDF, DXF and
        // DWG: the DXF's entities by type and its layers against live's.
        let live_dxf = dir.join("live-drawing.dxf");
        if !live_dxf.is_file() {
            continue;
        }
        drawings += 1;
        let drawing = match t.call("drawing_create", json!({ "source": "Part Studio 1", "template": "ANSI_A_INCH.dwt", "suggested_views": true })).and_then(|r| r["drawing"].as_str().map(str::to_string).ok_or_else(|| format!("no drawing in {r}"))) {
            Ok(d) => d,
            Err(e) => {
                println!("{name}: drawing not created: {e}");
                continue;
            }
        };
        // The drawing's own sheet scale and view positions, as live's stored drawing holds them: the suite compares
        // what a drawing holds; the suggested-views rule is judged against live's captures of Create Drawing alone
        // (lead 11-18: how the stored drawings were made is unknown).
        if let Err(e) = place_as_live(&mut t, &drawing, &dir.join("drawing-live.json")) {
            println!("{name}: drawing not placed as live's: {e}");
        }
        let mut exported = true;
        for (format, ext) in [("PDF", "pdf"), ("DXF", "dxf"), ("DWG", "dwg")] {
            let file = dir.join(format!("ours-drawing.{ext}"));
            let mut args = json!({ "drawing": drawing, "format": format, "file": file });
            if format != "PDF" {
                args["version"] = json!("2018");
            }
            let started = std::time::Instant::now();
            match t.call("drawing_export", args) {
                Ok(_) => time(&name, &format!("drawing {format}"), started.elapsed().as_secs_f64(), &times[format!("drawing-{format}")]),
                Err(e) => {
                    println!("{name}: ours-drawing.{ext} not exported: {e}");
                    exported = false;
                }
            }
        }
        // (Scored on its curves, DECISIONS 11-20: each file's on the other's within 0.010 in on paper, per layer, of the
        // same kind where they overlap; its layers live's. Counts per type reported only.)
        let ours_dxf = dir.join("ours-drawing.dxf");
        let views = live_view_positions(&dir.join("drawing-live.json"));
        let (diff, info) = match (dxf_summary(&live_dxf), dxf_summary(&ours_dxf), dxf_curves(&live_dxf), dxf_curves(&ours_dxf)) {
            (Some(ls), Some(os), Some(lc), Some(oc)) if exported => {
                let (mut diff, shifted) = dxf_geometry_differences(&lc, &oc, &views);
                if ls.layers != os.layers {
                    diff.push(format!("layers {:?}, live {:?}", os.layers, ls.layers));
                }
                (diff, [shifted, dxf_differences(&ls, &os).into_iter().filter(|d| !d.starts_with("layers")).collect()].concat())
            }
            _ => (vec!["a DXF not read".into()], Vec::new()),
        };
        drawings_ok += usize::from(diff.is_empty());
        let info = if info.is_empty() { String::new() } else { format!(" ({})", info.join("; ")) };
        println!("{name}: drawing DXF: {}{info}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        // The Export Drawing options (live-opt-drawing.json, batch 4): ours with the same options against live's file:
        // a DXF's $ACADVER, kinds of entities and layers; a DWG's version; a PDF's version, embedded fonts (Selectable
        // text) and colours (Black and white: all black; Grayscale: all grey).
        let drawing_opts = read_json(&dir.join("live-opt-drawing.json"));
        for (case, o) in drawing_opts.as_object().into_iter().flatten().filter(|(c, _)| *c != "_meta") {
            let (e, Some(live_file)) = (&o["export"], o["file"].as_str().map(|f| dir.join(f)).filter(|f| f.is_file())) else { continue };
            let format = e["formatName"].as_str().unwrap_or_default();
            let ext = format.to_lowercase();
            let file = dir.join(format!("ours-opt-drw-{}.{ext}", case.to_lowercase()));
            let _ = std::fs::remove_file(&file);
            let mut args = json!({ "drawing": drawing, "format": format, "file": file });
            match e["versionString"].as_str().or(e["pdfVersion"].as_str()) {
                Some("R12") => args["version"] = json!("Release 11-12"),
                Some("R14") => args["version"] = json!("Release 14"),
                Some(v) => args["version"] = json!(v),
                None => {}
            }
            match (e["textOption"].as_str(), e["selectablePdfText"].as_bool()) {
                (Some("true"), _) => args["text"] = json!("explode_notes"),
                (Some("all"), _) => args["text"] = json!("explode_all"),
                (_, Some(true)) => args["text"] = json!("selectable"),
                _ => {}
            }
            if e["splinesAsPolylines"] == true {
                args["splines_as_polylines"] = json!(true);
            }
            match e["colorMethod"].as_str() {
                Some("blackandwhite") => args["color"] = json!("black_and_white"),
                Some(c @ ("grayscale" | "color")) => args["color"] = json!(c),
                _ => {}
            }
            option_exports += 1;
            let diff = match t.call("drawing_export", args) {
                Err(err) => vec![format!("ours not exported: {err}")],
                Ok(_) => drawing_file_differences(&live_file, &file, &ext),
            };
            option_exports_ok += usize::from(diff.is_empty());
            println!("{name}: option drawing {case}: {}", if diff.is_empty() { "matches".into() } else { diff.join("; ") });
        }
    }
    println!("exchange score: ours imports live's files {imports_ok}/{imports}; live imports ours {exports_ok}/{} ({waiting} of {exports} not imported by live yet); ours reads ours back {selfs_ok}/{exports}; drawings' DXF {drawings_ok}/{drawings}; live's option exports in ours {option_imports_ok}/{option_imports}, ours with options read back {option_exports_ok}/{option_exports}; times at or under live's {faster}/{timed}", exports - waiting);
    assert!(imports + exports > 0, "no file measured");
}

/// Give `drawing`'s first sheet the scale and view positions of live's stored drawing (`live`, DRAWING_JSON: sheet
/// inches): the scale of its view on the sheet's scale, then each view, paired in order (Front, Right, Top, Isometric:
/// suggested views' order), dragged to live's position (both the centre of the view's box, its axes' reach included:
/// DRW-VIEW-CENTRE): Front first (Right and Top follow across their axes), then Right along x, Top along y, the
/// Isometric whole.
fn place_as_live(t: &mut Translator, drawing: &str, live: &Path) -> Result<(), String> {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(live).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let views = live["sheets"][0]["views"].as_array().ok_or("no views in live's drawing")?;
    let sheet_scale = views.iter().find(|v| v["scale"]["scaleSource"] == "Sheet").map(|v| &v["scale"]).ok_or("no view on the sheet's scale")?;
    let (n, d) = (sheet_scale["numerator"].as_f64().unwrap_or(1.0), sheet_scale["denumerator"].as_f64().unwrap_or(1.0));
    let fmt = |x: f64| if (x - x.round()).abs() < 1e-9 { format!("{}", x.round()) } else { format!("{x}") };
    t.call("drawing_sheet", json!({ "drawing": drawing, "action": "properties", "set": { "scale": format!("{}:{}", fmt(n), fmt(d)) } }))?;
    let ours = |t: &mut Translator| -> Result<Vec<(Value, [f64; 2])>, String> {
        let g = t.call("drawing_get", json!({ "drawing": drawing, "edges": false }))?;
        let views = g["views"].as_array().or_else(|| g["sheet"]["views"].as_array()).ok_or_else(|| format!("no views in {g}"))?;
        let at = |v: &Value, k: usize| v["position"][k].as_f64().unwrap_or(0.0);
        Ok(views.iter().map(|v| (v["id"].clone(), [at(v, 0), at(v, 1)])).collect())
    };
    if ours(t)?.len() != views.len() {
        return Err(format!("{} views for live's {}", ours(t)?.len(), views.len()));
    }
    let target = |i: usize| [views[i]["position"]["x"].as_f64().unwrap_or(0.0) * 25.4, views[i]["position"]["y"].as_f64().unwrap_or(0.0) * 25.4];
    // (view index, which axes it moves along)
    for (i, axes) in [(0, [true, true]), (1, [true, false]), (2, [false, true]), (3, [true, true])].into_iter().filter(|(i, _)| *i < views.len()) {
        let (id, at) = ours(t)?[i].clone();
        let to = target(i);
        let by = [if axes[0] { to[0] - at[0] } else { 0.0 }, if axes[1] { to[1] - at[1] } else { 0.0 }];
        if by[0].abs() > 1e-6 || by[1].abs() > 1e-6 {
            t.call("drawing_view_move", json!({ "drawing": drawing, "view": id, "by": by }))?;
        }
    }
    Ok(())
}

/// A drawing DXF read by entity type and layer (the exchange suite's drawing leg): blocks' entities counted, their
/// BLOCK / ENDBLK markers and a polyline's VERTEX / SEQEND not; the LAYER table's names.
#[test]
fn a_dxf_is_summed_by_entity_type_and_layer() {
    let dxf = ["0", "SECTION", "2", "TABLES", "0", "TABLE", "2", "LAYER", "0", "LAYER", "2", "0", "0", "LAYER", "2", "VISIBLE", "0", "ENDTAB", "0", "ENDSEC",
        "0", "SECTION", "2", "BLOCKS", "0", "BLOCK", "8", "0", "0", "LINE", "8", "VISIBLE", "0", "ENDBLK", "0", "ENDSEC",
        "0", "SECTION", "2", "ENTITIES", "0", "LINE", "8", "VISIBLE", "0", "CIRCLE", "8", "VISIBLE", "0", "POLYLINE", "0", "VERTEX", "0", "SEQEND", "0", "ENDSEC", "0", "EOF"]
    .join("\n");
    let path = scratch("summary.dxf");
    std::fs::write(&path, dxf).unwrap();
    let s = dxf_summary(&path).unwrap();
    assert_eq!(s.entities.iter().map(|(k, v)| (k.as_str(), *v)).collect::<Vec<_>>(), [("CIRCLE", 1), ("LINE", 2), ("POLYLINE", 1)]);
    assert_eq!(s.layers.iter().map(String::as_str).collect::<Vec<_>>(), ["0", "VISIBLE"]);
    let mut other = DxfSummary { entities: s.entities.clone(), layers: s.layers.clone() };
    other.entities.insert("LINE".into(), 3);
    other.layers.remove("VISIBLE");
    assert_eq!(dxf_differences(&s, &other), ["3 LINE, live 2", "layers {\"0\"}, live {\"0\", \"VISIBLE\"}"]);
}

/// DECISIONS 11-20: a drawing DXF scored on its curves, within 0.010 in on paper and of the same kind where they
/// overlap: an arc as live's (or live's written along -Z) matches, as do lines as an LWPOLYLINE; the same arc as a run
/// of lines (but its end along the line it touches), or 0.02 in off, does not; a view placed 0.015 in off live's is
/// moved onto it first.
#[test]
fn a_drawing_dxf_is_scored_on_its_curves() {
    let dxf = |entities: &[String]| {
        let path = scratch(&format!("curves-{}.dxf", entities.len() * 1000 + entities.iter().map(String::len).sum::<usize>()));
        std::fs::write(&path, format!("0\nSECTION\n2\nENTITIES\n{}0\nENDSEC\n0\nEOF\n", entities.concat())).unwrap();
        dxf_curves(&path).unwrap()
    };
    let arc = |cx: f64, cy: f64, z: f64| format!("0\nARC\n8\nVisible\n10\n{}\n20\n{cy}\n40\n1.0\n50\n{}\n51\n{}\n230\n{z}\n", z * cx, if z > 0.0 { 0.0 } else { 90.0 }, if z > 0.0 { 90.0 } else { 180.0 });
    let lines = |cx: f64, cy: f64, n: usize| (0..n).map(|i| {
        let (a, b) = (std::f64::consts::FRAC_PI_2 * i as f64 / n as f64, std::f64::consts::FRAC_PI_2 * (i + 1) as f64 / n as f64);
        format!("0\nLINE\n8\nVisible\n10\n{}\n20\n{}\n11\n{}\n21\n{}\n", cx + a.cos(), cy + a.sin(), cx + b.cos(), cy + b.sin())
    }).collect::<Vec<_>>();
    let line = |y: f64, x1: f64| format!("0\nLINE\n8\nVisible\n10\n0\n20\n{y}\n11\n{x1}\n21\n{y}\n");
    let views = [("Front".to_string(), [0.5, 1.5])];
    let live = dxf(&[arc(0.0, 0.0, 1.0), line(3.0, 2.0), line(1.0, 0.5)]);
    assert_eq!(live.iter().map(|c| c.kind).collect::<Vec<_>>(), ["circular", "LINE", "LINE"]);
    assert!(dxf_geometry_differences(&live, &dxf(&[arc(0.005, 0.0, 1.0), line(3.0, 2.0), line(1.0, 0.5)]), &views).0.is_empty());
    assert!(dxf_geometry_differences(&live, &dxf(&[arc(0.0, 0.0, -1.0), line(3.0, 2.0), line(1.0, 0.5)]), &views).0.is_empty(), "along -Z");
    // A mesh part's outline: LINEs as an LWPOLYLINE.
    let outline = "0\nLWPOLYLINE\n8\nVisible\n90\n2\n70\n0\n10\n0\n20\n3\n10\n2\n20\n3\n".to_string();
    assert!(dxf_geometry_differences(&live, &dxf(&[arc(0.0, 0.0, 1.0), outline, line(1.0, 0.5)]), &views).0.is_empty(), "LWPOLYLINE");
    let d = dxf_geometry_differences(&live, &dxf(&[lines(0.0, 0.0, 40), vec![line(3.0, 2.0), line(1.0, 0.5)]].concat()), &views).0;
    assert!(d.len() == 2 && d[0].starts_with("Visible: ours 0.000 in off live's, 1.4") && d[0].contains("a LINE"), "{d:?}");
    // A curve alone 0.02 in off; the whole view 0.015 in off is moved onto live's.
    let d = dxf_geometry_differences(&live, &dxf(&[arc(0.0, 0.0, 1.0), line(3.0, 2.0), line(1.02, 0.5)]), &views).0;
    assert!(d.iter().any(|d| d.starts_with("Visible: ours 0.5")), "{d:?}");
    let (d, moved) = dxf_geometry_differences(&live, &dxf(&[arc(0.0, 0.015, 1.0), line(3.015, 2.0), line(1.015, 0.5)]), &views);
    assert!(d.is_empty() && moved.len() == 1 && moved[0].starts_with("Front moved 0.0000, -0.0150"), "{d:?} {moved:?}");
}

/// A DXF's entities by type (ENTITIES and BLOCKS, but the blocks' own markers) and its layers (the LAYER table).
#[derive(Debug, Default, PartialEq)]
struct DxfSummary {
    entities: std::collections::BTreeMap<String, usize>,
    layers: std::collections::BTreeSet<String>,
}

fn dxf_summary(path: &Path) -> Option<DxfSummary> {
    let text = std::fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out = DxfSummary::default();
    let (mut section, mut table, mut record, mut i) = (String::new(), String::new(), String::new(), 0);
    while i + 1 < lines.len() {
        let (code, value) = (lines[i], lines[i + 1]);
        i += 2;
        if code == "0" {
            record = value.to_string();
        }
        match (code, value) {
            ("0", "SECTION") if i + 1 < lines.len() && lines[i] == "2" => section = lines[i + 1].to_string(),
            ("0", "ENDSEC") => section.clear(),
            ("0", "TABLE") if i + 1 < lines.len() && lines[i] == "2" => table = lines[i + 1].to_string(),
            ("0", "ENDTAB") => table.clear(),
            ("0", kind) if (section == "ENTITIES" || section == "BLOCKS") && !matches!(kind, "BLOCK" | "ENDBLK" | "SEQEND" | "VERTEX") => *out.entities.entry(kind.to_string()).or_default() += 1,
            ("2", name) if section == "TABLES" && table == "LAYER" && record == "LAYER" => {
                out.layers.insert(name.to_string());
            }
            _ => {}
        }
    }
    Some(out)
}

fn dxf_differences(live: &DxfSummary, ours: &DxfSummary) -> Vec<String> {
    let mut out = Vec::new();
    let kinds: std::collections::BTreeSet<&String> = live.entities.keys().chain(ours.entities.keys()).collect();
    for k in kinds {
        let (l, o) = (live.entities.get(k).copied().unwrap_or(0), ours.entities.get(k).copied().unwrap_or(0));
        if l != o {
            out.push(format!("{o} {k}, live {l}"));
        }
    }
    if live.layers != ours.layers {
        out.push(format!("layers {:?}, live {:?}", ours.layers, live.layers));
    }
    out
}

/// How near each drawing DXF's curves lie on the other's, on paper (DECISIONS 11-20).
const DXF_ON_PAPER_IN: f64 = 0.010;
/// The sheet format's layers: where they are on the sheet, not in a view.
const DXF_SHEET_LAYERS: &[&str] = &["BORDER_FRAME", "BORDER_ZONES", "TITLE_BLOCK"];

/// A drawing DXF's curve (ENTITIES' LINE, ARC, CIRCLE, ELLIPSE, SPLINE) as points along it on paper (inches), a
/// quarter of [`DXF_ON_PAPER_IN`] apart; its layer and kind (an ARC, a CIRCLE and a round ELLIPSE one kind: circular).
#[derive(Clone, Debug)]
struct DxfCurve {
    layer: String,
    kind: &'static str,
    points: Vec<[f64; 2]>,
    length: f64,
}

/// A point of a curve and that curve's kind.
type KindAt<'a> = ([f64; 2], &'a str);

fn dxf_curves(path: &Path) -> Option<Vec<DxfCurve>> {
    let text = std::fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let pairs: Vec<(&str, &str)> = lines.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect();
    let (mut out, mut i, mut entities) = (Vec::new(), 0, false);
    while i < pairs.len() {
        let (code, kind) = pairs[i];
        let end = (i + 1..pairs.len()).find(|j| pairs[*j].0 == "0").unwrap_or(pairs.len());
        let group = &pairs[i + 1..end];
        match (code, kind) {
            ("0", "SECTION") => entities = group.contains(&("2", "ENTITIES")),
            ("0", "ENDSEC") => entities = false,
            ("0", kind) if entities => out.extend(dxf_curve(kind, group)),
            _ => {}
        }
        i = end;
    }
    Some(out)
}

fn dxf_curve(kind: &str, group: &[(&str, &str)]) -> Option<DxfCurve> {
    use std::f64::consts::TAU;
    let all = |code: &str| group.iter().filter(|(c, _)| *c == code).filter_map(|(_, v)| v.parse::<f64>().ok()).collect::<Vec<_>>();
    let one = |code: &str, or: f64| all(code).first().copied().unwrap_or(or);
    let layer = group.iter().find(|(c, _)| *c == "8").map_or("0", |(_, v)| v).to_string();
    // (Extruded along -Z, as live writes some arcs and ellipses: the entity's x axis is -X.)
    let z = if one("230", 1.0) < 0.0 { -1.0 } else { 1.0 };
    let round = |c: [f64; 2], u: [f64; 2], v: [f64; 2], a0: f64, a1: f64| -> Vec<[f64; 2]> {
        let a1 = if a1 <= a0 { a1 + TAU } else { a1 };
        (0..=200).map(|i| a0 + (a1 - a0) * i as f64 / 200.0).map(|a| [c[0] + u[0] * a.cos() + v[0] * a.sin(), c[1] + u[1] * a.cos() + v[1] * a.sin()]).collect()
    };
    let (kind, polyline) = match kind {
        "LINE" => ("LINE", vec![[one("10", 0.0), one("20", 0.0)], [one("11", 0.0), one("21", 0.0)]]),
        // A mesh part's outline (ours and live's): a run of LINEs.
        "LWPOLYLINE" => {
            let mut points: Vec<[f64; 2]> = all("10").into_iter().zip(all("20")).map(|(x, y)| [x, y]).collect();
            if one("70", 0.0) as i64 & 1 == 1 && let Some(&first) = points.first() {
                points.push(first);
            }
            ("LINE", points)
        }
        "ARC" | "CIRCLE" => {
            let r = one("40", 0.0);
            let (a0, a1) = if kind == "ARC" { (one("50", 0.0).to_radians(), one("51", 360.0).to_radians()) } else { (0.0, TAU) };
            ("circular", round([z * one("10", 0.0), one("20", 0.0)], [z * r, 0.0], [0.0, r], a0, a1))
        }
        "ELLIPSE" => {
            let (m, k) = ([one("11", 0.0), one("21", 0.0)], one("40", 1.0));
            let points = round([one("10", 0.0), one("20", 0.0)], m, [-z * m[1] * k, z * m[0] * k], one("41", 0.0), one("42", TAU));
            (if (k - 1.0).abs() < 1e-6 { "circular" } else { "ELLIPSE" }, points)
        }
        "SPLINE" => {
            let (p, knots) = (one("71", 3.0) as usize, all("40"));
            let weights = all("41");
            let poles: Vec<[f64; 3]> = all("10").into_iter().zip(all("20")).enumerate().map(|(i, (x, y))| {
                let w = if weights.len() == all("10").len() { weights[i] } else { 1.0 };
                [x * w, y * w, w]
            }).collect();
            let n = poles.len();
            if n <= p || knots.len() < n + p + 1 {
                return None;
            }
            let (t0, t1) = (knots[p], knots[n]);
            let points = (0..=400).map(|i| t0 + (t1 - t0) * i as f64 / 400.0).map(|t| {
                let [x, y, w] = de_boor(p, t, &knots, &poles);
                [x / w, y / w]
            }).collect();
            ("SPLINE", points)
        }
        _ => return None,
    };
    let step = DXF_ON_PAPER_IN / 4.0;
    let mut points = Vec::new();
    let mut length = 0.0;
    for w in polyline.windows(2) {
        let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
        length += d;
        let n = ((d / step) as usize).max(1);
        points.extend((0..n).map(|i| [w[0][0] + (w[1][0] - w[0][0]) * i as f64 / n as f64, w[0][1] + (w[1][1] - w[0][1]) * i as f64 / n as f64]));
    }
    points.extend(polyline.last().copied());
    Some(DxfCurve { layer, kind, points, length })
}

/// A rational B-spline's homogeneous point at `t` (de Boor), degree `p`.
fn de_boor(p: usize, t: f64, knots: &[f64], poles: &[[f64; 3]]) -> [f64; 3] {
    let mut s = p;
    while s + 1 < poles.len() && knots[s + 1] <= t {
        s += 1;
    }
    let mut d: Vec<[f64; 3]> = (0..=p).map(|j| poles[j + s - p]).collect();
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = j + s - p;
            let span = knots[j + 1 + s - r] - knots[i];
            let a = if span.abs() < 1e-300 { 0.0 } else { (t - knots[i]) / span };
            let prev = d[j - 1];
            for (v, w) in d[j].iter_mut().zip(prev) {
                *v = (1.0 - a) * w + a * *v;
            }
        }
    }
    d[p]
}

/// Live's stored drawing's view positions (sheet inches), in its order.
fn live_view_positions(path: &Path) -> Vec<(String, [f64; 2])> {
    let Some(live) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return Vec::new() };
    live["sheets"][0]["views"].as_array().into_iter().flatten().map(|v| (v["name"].as_str().unwrap_or("").to_string(), [v["position"]["x"].as_f64().unwrap_or(0.0), v["position"]["y"].as_f64().unwrap_or(0.0)])).collect()
}

/// DECISIONS 11-20: per layer, the length of each file's curves off the other's (by more than [`DXF_ON_PAPER_IN`]) and
/// where the other's are near but none of its kind (live's SPLINE or ARC never our run of LINEs); a curve shorter than
/// the band (live's end-on stubs) not counted. Each of our views first moved onto live's by its drawn box's centre
/// (where the suite placed it from live's stored positions, not the export's doing: c2-bottle-split's Front 0.015 in
/// off): the views moved, as the second list.
fn dxf_geometry_differences(live: &[DxfCurve], ours: &[DxfCurve], views: &[(String, [f64; 2])]) -> (Vec<String>, Vec<String>) {
    let tol = DXF_ON_PAPER_IN;
    let in_view = |c: &DxfCurve| -> Option<usize> {
        if DXF_SHEET_LAYERS.contains(&c.layer.as_str()) {
            return None;
        }
        let m = c.points.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]).map(|x| x / c.points.len() as f64);
        (0..views.len()).min_by(|a, b| {
            let d = |v: [f64; 2]| (v[0] - m[0]).powi(2) + (v[1] - m[1]).powi(2);
            d(views[*a].1).total_cmp(&d(views[*b].1))
        })
    };
    let centres = |cs: &[DxfCurve]| -> Vec<Option<[f64; 2]>> {
        let mut boxes = vec![None::<[f64; 4]>; views.len()];
        for c in cs.iter().filter(|c| c.layer == "Visible" || c.layer == "TANGENT_LINES") {
            let Some(v) = in_view(c) else { continue };
            for p in &c.points {
                let b = boxes[v].get_or_insert([p[0], p[1], p[0], p[1]]);
                *b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
            }
        }
        boxes.into_iter().map(|b| b.map(|b| [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0])).collect()
    };
    let (lc, oc) = (centres(live), centres(ours));
    let shift: Vec<[f64; 2]> = lc.iter().zip(&oc).map(|(l, o)| l.zip(*o).map_or([0.0; 2], |(l, o)| [l[0] - o[0], l[1] - o[1]])).collect();
    let moved: Vec<String> = views.iter().zip(&shift).filter(|(_, s)| s[0].abs().max(s[1].abs()) > 1e-3).map(|((n, _), s)| format!("{n} moved {:.4}, {:.4} in onto live's", s[0], s[1])).collect();
    let ours: Vec<DxfCurve> = ours.iter().map(|c| match in_view(c) {
        Some(v) => DxfCurve { points: c.points.iter().map(|p| [p[0] + shift[v][0], p[1] + shift[v][1]]).collect(), ..c.clone() },
        None => c.clone(),
    }).collect();
    let cell = |p: [f64; 2]| ((p[0] / tol).floor() as i64, (p[1] / tol).floor() as i64);
    let layers: std::collections::BTreeSet<&str> = live.iter().chain(&ours).map(|c| c.layer.as_str()).collect();
    let mut out = Vec::new();
    for layer in layers {
        for (side, a, b) in [("ours", &ours[..], live), ("live's", live, &ours[..])] {
            let (a, b): (Vec<&DxfCurve>, Vec<&DxfCurve>) = (a.iter().filter(|c| c.layer == layer).collect(), b.iter().filter(|c| c.layer == layer).collect());
            let mut grid: HashMap<(i64, i64), Vec<KindAt<'_>>> = HashMap::new();
            for c in &b {
                for p in &c.points {
                    grid.entry(cell(*p)).or_default().push((*p, c.kind));
                }
            }
            let (mut off, mut other, mut worst) = (0.0, 0.0, None::<(f64, String)>);
            for c in a.iter().filter(|c| c.length >= tol) {
                let each = c.length / c.points.len() as f64;
                let (mut o, mut k) = (0.0, 0.0);
                for p in &c.points {
                    let (i, j) = cell(*p);
                    let near: Vec<&str> = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|q| grid.get(&q)).flatten().filter(|(q, _)| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) <= tol * tol).map(|(_, k)| *k).collect();
                    if near.is_empty() {
                        o += each;
                    } else if !near.contains(&c.kind) {
                        k += each;
                    }
                }
                (off, other) = (off + o, other + k);
                let m = &c.points[c.points.len() / 2];
                if o.max(k) > worst.as_ref().map_or(tol, |w| w.0) {
                    worst = Some((o.max(k), format!("a {} {:.3} in at ({:.3}, {:.3}) {}", c.kind, o.max(k), m[0], m[1], if o >= k { "off them" } else { "on another kind" })));
                }
            }
            if off > tol || other > tol {
                let them = if side == "ours" { "live's" } else { "ours" };
                out.push(format!("{layer}: {side} {off:.3} in off {them}, {other:.3} in on another kind ({})", worst.map_or(String::new(), |w| w.1)));
            }
        }
    }
    (out, moved)
}

/// Live's import of our file splitting fewer of the model's edges than its import of its own (cf-hose-routing's
/// STEP: 12/13/2 for its model's 12/12/0, its own file 12/16/8: its importer splits ring edges at a periodic face's
/// seam): part for part (by volume), counts between the model's (`held`) and its own file's (`own`), volume and area
/// as `held` holds them.
fn splits_no_more(held: &[PartState], own: &[PartState], read: &[PartState]) -> bool {
    counts_between(held, own, read) && differences(held, &with_counts(read, held)).is_empty()
}

/// Part for part (by volume), `read`'s counts between the model's (`held`) and live's own import's (`own`).
fn counts_between(held: &[PartState], own: &[PartState], read: &[PartState]) -> bool {
    if held.len() != read.len() || own.len() != read.len() {
        return false;
    }
    let between = |m: u64, x: u64, l: u64| m <= x && x <= l;
    by_volume(held).iter().zip(&by_volume(own)).zip(&by_volume(read)).all(|((h, o), r)| between(h.faces, r.faces, o.faces) && between(h.edges, r.edges, o.edges) && between(h.vertices, r.vertices, o.vertices))
}

/// `read`'s parts (by volume) with `of`'s counts and types: compared with `of`, only their volume, area and box differ.
fn with_counts(read: &[PartState], of: &[PartState]) -> Vec<PartState> {
    by_volume(read).iter().zip(&by_volume(of)).map(|(r, h)| PartState { faces: h.faces, edges: h.edges, vertices: h.vertices, face_types: h.face_types.clone(), edge_types: h.edge_types.clone(), ..r.clone() }).collect()
}

fn by_volume(v: &[PartState]) -> Vec<PartState> {
    let mut v: Vec<PartState> = v.to_vec();
    v.sort_by(|a, b| a.volume.unwrap_or(0.0).total_cmp(&b.volume.unwrap_or(0.0)));
    v
}

/// Live's default STL chordal tolerance (its Export dialog's Medium, mm): how far live's own mesh may lie from ours.
const LIVE_STL_CHORD_MM: f64 = 0.12;
/// The largest mean deviation (|ΔV| / area, mm) of an STL part from its model (DECISIONS fdc24d65f).
const STL_MEAN_DEVIATION_MM: f64 = 0.01;

/// A binary STL's triangles (its file units).
fn stl_triangles(path: &Path) -> Option<Vec<[[f64; 3]; 3]>> {
    let b = std::fs::read(path).ok()?;
    let n = u32::from_le_bytes(b.get(80..84)?.try_into().ok()?) as usize;
    let f = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64;
    (b.len() >= 84 + 50 * n).then(|| (0..n).map(|i| std::array::from_fn(|v| std::array::from_fn(|c| f(84 + 50 * i + 12 + 12 * v + 4 * c)))).collect())
}

/// Every edge of the mesh in exactly two triangles, once each way.
fn stl_watertight(t: &[[[f64; 3]; 3]]) -> bool {
    let key = |p: &[f64; 3]| p.map(|c| (c * 1e5).round() as i64);
    let mut edges: std::collections::HashMap<([i64; 3], [i64; 3]), i32> = std::collections::HashMap::new();
    for tri in t {
        for k in 0..3 {
            *edges.entry((key(&tri[k]), key(&tri[(k + 1) % 3]))).or_default() += 1;
        }
    }
    edges.iter().all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1))
}

/// The distance from `p` to triangle `t` (closest point, Ericson's regions).
fn point_triangle_distance(p: [f64; 3], t: &[[f64; 3]; 3]) -> f64 {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let at = |a: [f64; 3], d: [f64; 3], s: f64| [a[0] + d[0] * s, a[1] + d[1] * s, a[2] + d[2] * s];
    let [a, b, c] = *t;
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let q = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bp = sub(p, b);
        let (d3, d4) = (dot(ab, bp), dot(ac, bp));
        let cp = sub(p, c);
        let (d5, d6) = (dot(ab, cp), dot(ac, cp));
        let (vc, vb, va) = (d1 * d4 - d3 * d2, d5 * d2 - d1 * d6, d3 * d6 - d5 * d4);
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else if d6 >= 0.0 && d5 <= d6 {
            c
        } else if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            at(a, ab, d1 / (d1 - d3))
        } else if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            at(a, ac, d2 / (d2 - d6))
        } else if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
            at(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)))
        } else {
            let den = va + vb + vc;
            at(at(a, ab, vb / den), ac, vc / den)
        }
    };
    let d = sub(p, q);
    dot(d, d).sqrt()
}

/// Live's STL against ours by deviation (DECISIONS fdc24d65f): `Some(what held)` when every vertex of live's mesh lies
/// within [`LIVE_STL_CHORD_MM`] of ours, ours is watertight, and each part live read from ours (`read`, by volume) is
/// within [`STL_MEAN_DEVIATION_MM`] of live's read of its own STL (`model`) by volume per area.
fn stl_within_deviation(live: &Path, ours: &Path, read: &[PartState], model: &[PartState]) -> Option<String> {
    let (theirs, mine) = (stl_triangles(live)?, stl_triangles(ours)?);
    if !stl_watertight(&mine) || read.len() != model.len() {
        return None;
    }
    let by_volume = |v: &[PartState]| {
        let mut v: Vec<PartState> = v.to_vec();
        v.sort_by(|a, b| a.volume.unwrap_or(0.0).total_cmp(&b.volume.unwrap_or(0.0)));
        v
    };
    let mut mean = 0.0f64;
    for (r, m) in by_volume(read).iter().zip(&by_volume(model)) {
        let (Some(rv), Some(mv), Some(ma)) = (r.volume, m.volume, m.area) else { return None };
        mean = mean.max((rv - mv).abs() / ma * 1e3);
    }
    if mean > STL_MEAN_DEVIATION_MM {
        return None;
    }
    let tol = LIVE_STL_CHORD_MM;
    let boxes: Vec<([f64; 3], [f64; 3])> = mine.iter().map(|t| (std::array::from_fn(|c| t.iter().map(|p| p[c]).fold(f64::INFINITY, f64::min) - tol), std::array::from_fn(|c| t.iter().map(|p| p[c]).fold(f64::NEG_INFINITY, f64::max) + tol))).collect();
    let mut worst = 0.0f64;
    let mut seen = std::collections::HashSet::new();
    for p in theirs.iter().flatten().filter(|p| seen.insert(p.map(|c| (c * 1e5).round() as i64))) {
        let d = mine.iter().zip(&boxes).filter(|(_, (lo, hi))| (0..3).all(|c| lo[c] <= p[c] && p[c] <= hi[c])).map(|(t, _)| point_triangle_distance(*p, t)).fold(f64::INFINITY, f64::min);
        if d > tol {
            return None;
        }
        worst = worst.max(d);
    }
    Some(format!("live's vertices within {worst:.4} mm of ours, watertight, mean deviation {mean:.4} mm"))
}

/// A closed tetrahedron is watertight, one face less is not; a point's distance to a triangle is to its face, edge
/// or corner, whichever is nearest.
#[test]
fn stl_deviation_measures_watertightness_and_distance() {
    let (o, x, y, z) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let tet = vec![[o, y, x], [o, x, z], [o, z, y], [x, y, z]];
    assert!(stl_watertight(&tet));
    assert!(!stl_watertight(&tet[..3]));
    let t = [o, x, y];
    assert!((point_triangle_distance([0.2, 0.2, 0.5], &t) - 0.5).abs() < 1e-12, "above the face");
    assert!((point_triangle_distance([0.5, -1.0, 0.0], &t) - 1.0).abs() < 1e-12, "beside an edge");
    assert!((point_triangle_distance([2.0, 0.0, 0.0], &t) - 1.0).abs() < 1e-12, "past a corner");
}

/// How many entities of IGES type `ty` a file's directory section holds (each entity two D lines, the type in the
/// first eight columns of the first).
/// An import's new tabs: (kind, name).
type Tabs = Vec<(String, String)>;

/// The products a STEP file names (`PRODUCT('<name>'`).
fn step_products(text: &str) -> Vec<String> {
    text.split("=PRODUCT('").skip(1).filter_map(|r| r.split('\'').next().map(str::to_string)).collect()
}

/// A DXF's `$ACADVER`.
fn dxf_acadver(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let i = lines.iter().position(|l| *l == "$ACADVER")?;
    lines.get(i + 2).map(|v| v.to_string())
}

/// A PDF's colours as its content streams set them (`rg` / `RG`, `g` / `G`, `k` / `K` operands), inflated where they
/// are Flate streams; and whether it embeds a font.
fn pdf_colors(b: &[u8]) -> (Vec<Vec<f64>>, bool) {
    let mut out = Vec::new();
    let mut rest = b;
    while let Some(at) = rest.windows(6).position(|w| w == b"stream") {
        let body = &rest[at + 6..];
        let body = body.strip_prefix(b"\r").unwrap_or(body);
        let body = body.strip_prefix(b"\n").unwrap_or(body);
        let end = body.windows(9).position(|w| w == b"endstream").unwrap_or(body.len());
        let raw = &body[..end];
        let data = miniz_oxide::inflate::decompress_to_vec_zlib(raw).unwrap_or_else(|_| raw.to_vec());
        let text = String::from_utf8_lossy(&data);
        let tokens: Vec<&str> = text.split_ascii_whitespace().collect();
        for (i, t) in tokens.iter().enumerate() {
            let n = match *t {
                "rg" | "RG" => 3,
                "g" | "G" => 1,
                "k" | "K" => 4,
                _ => continue,
            };
            if let Some(v) = tokens.get(i.saturating_sub(n)..i).and_then(|v| v.iter().map(|x| x.parse::<f64>().ok()).collect::<Option<Vec<f64>>>()).filter(|v| v.len() == n) {
                out.push(v);
            }
        }
        rest = &body[end..];
    }
    (out, b.windows(9).any(|w| w == b"/FontFile"))
}

/// How ours (`ours`) differs from live's drawing export (`live`) of the same options.
fn drawing_file_differences(live: &Path, ours: &Path, ext: &str) -> Vec<String> {
    let (Ok(l), Ok(o)) = (std::fs::read(live), std::fs::read(ours)) else { return vec!["a file not read".into()] };
    let mut diff = Vec::new();
    match ext {
        "dxf" => {
            let (lt, ot) = (String::from_utf8_lossy(&l), String::from_utf8_lossy(&o));
            if dxf_acadver(&lt) != dxf_acadver(&ot) {
                diff.push(format!("$ACADVER {:?}, live {:?}", dxf_acadver(&ot), dxf_acadver(&lt)));
            }
            if let (Some(ls), Some(os)) = (dxf_summary(live), dxf_summary(ours)) {
                let kinds = |s: &DxfSummary| s.entities.keys().cloned().collect::<Vec<_>>();
                if kinds(&ls) != kinds(&os) {
                    diff.push(format!("entity kinds {:?}, live {:?}", kinds(&os), kinds(&ls)));
                }
                if ls.layers != os.layers {
                    diff.push(format!("layers {:?}, live {:?}", os.layers, ls.layers));
                }
            }
        }
        "dwg" if l.get(..6) != o.get(..6) => diff.push(format!("version {}, live {}", String::from_utf8_lossy(o.get(..6).unwrap_or_default()), String::from_utf8_lossy(l.get(..6).unwrap_or_default()))),
        "pdf" => {
            if l.get(..8) != o.get(..8) {
                diff.push(format!("header {}, live {}", String::from_utf8_lossy(o.get(..8).unwrap_or_default()), String::from_utf8_lossy(l.get(..8).unwrap_or_default())));
            }
            let ((lc, lf), (oc, of)) = (pdf_colors(&l), pdf_colors(&o));
            if lf != of {
                diff.push(format!("{} fonts, live {}", if of { "embeds" } else { "no" }, if lf { "embeds" } else { "none" }));
            }
            let black = |c: &[Vec<f64>]| c.iter().all(|v| if v.len() == 4 { v[3] >= 1.0 - 1e-6 || v.iter().all(|x| x.abs() < 1e-6) } else { v.iter().all(|x| x.abs() < 1e-6) });
            let grey = |c: &[Vec<f64>]| c.iter().all(|v| v.len() == 1 || (v.len() == 3 && (v[0] - v[1]).abs() < 1e-3 && (v[1] - v[2]).abs() < 1e-3));
            if black(&lc) && !black(&oc) {
                diff.push("colours not all black, live's are".into());
            }
            if grey(&lc) && !grey(&oc) {
                diff.push("colours not all grey, live's are".into());
            }
        }
        _ => {}
    }
    diff
}

/// A zip's entry names, from its central directory.
fn zip_names(b: &[u8]) -> Vec<String> {
    let le16 = |i: usize| b.get(i..i + 2).map_or(0, |x| usize::from(u16::from_le_bytes([x[0], x[1]])));
    let le32 = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let Some(end) = (0..b.len().saturating_sub(21)).rev().find(|&i| le32(i) == 0x0605_4b50) else { return Vec::new() };
    let (mut at, mut out) = (le32(end + 16), Vec::new());
    for _ in 0..le16(end + 10) {
        if le32(at) != 0x0201_4b50 {
            break;
        }
        let n = le16(at + 28);
        out.push(String::from_utf8_lossy(b.get(at + 46..at + 46 + n).unwrap_or_default()).into_owned());
        at += 46 + n + le16(at + 30) + le16(at + 32);
    }
    out
}

fn iges_entity_count(text: &str, ty: u32) -> usize {
    text.lines().filter(|l| l.len() >= 73 && l.as_bytes()[72] == b'D').step_by(2).filter(|l| l[..8].trim().parse::<u32>() == Ok(ty)).count()
}

/// Live's import of its own export, each part's volume and area held to its model's (its Parasolid import) where the
/// import is off from it by up to 1 %, within as much as the import is off (cf-spur-gear's STEP: no pcurves, the
/// tooth chamfers' edges 4-pole curves; live reads its 32-tooth gear 0.2 % over its model: ours is held to be as close).
/// A mesh's (`mesh`: an STL) error is its tessellation's at live's density, however far: live's import of ours within
/// as much, never held to the model as a failure.
fn held_to_model(own: Vec<PartState>, model: &[PartState], slack: f64, failures_to_model: bool, mesh: bool) -> Vec<PartState> {
    if own.len() != model.len() {
        return own;
    }
    let order = |v: &[PartState]| {
        let mut i: Vec<usize> = (0..v.len()).collect();
        i.sort_by(|a, b| v[*a].volume.unwrap_or(0.0).total_cmp(&v[*b].volume.unwrap_or(0.0)));
        i
    };
    let (oi, mi) = (order(&own), order(model));
    let mut out = own.clone();
    for (&o, &m) in oi.iter().zip(&mi) {
        let (Some(a), Some(b)) = (own[o].volume, model[m].volume) else { continue };
        let d = (a - b).abs();
        let inside = own[o].volume_band.is_some_and(|[lo, hi]| b >= lo && b <= hi);
        if inside {
            // Its area may still be off the model's (cf-spur-gear's Ø0.1 mm construction pin in live's STL: 0.32879 mm²
            // for 0.32987): held to the model as close as live's own.
            if let (Some(x), Some(y), Some([lo, hi])) = (own[o].area, model[m].area, own[o].area_band)
                && !(lo..=hi).contains(&y)
            {
                let e = (x - y).abs() * slack;
                out[o].area = Some(y);
                out[o].area_band = Some([y - e, y + e]);
            }
            continue;
        }
        // An import of live's off its model by over 1 % (cf-wave-spring's STEP: 7559 mm³ for 916.5, live's failure, no
        // target): for live's import of ours, the model's, within 1 %.
        if d > 1e-2 * b.abs() && !(mesh && failures_to_model) {
            if failures_to_model {
                let p = &mut out[o];
                p.volume = Some(b);
                p.volume_band = Some([b * 0.99, b * 1.01]);
                p.volume_high = None;
                if let Some(y) = model[m].area {
                    p.area = Some(y);
                    p.area_band = Some([y * 0.99, y * 1.01]);
                }
            }
            continue;
        }
        let p = &mut out[o];
        let d = d * slack;
        p.volume = Some(b);
        p.volume_band = Some([b - d, b + d]);
        p.volume_high = None;
        if let (Some(x), Some(y)) = (own[o].area, model[m].area) {
            let e = (x - y).abs() * slack;
            p.area = Some(y);
            p.area_band = Some([y - e, y + e]);
        }
    }
    out
}

/// A mesh whose volume is within live's band but whose area isn't: its area held to the model's, as close as live's own.
#[test]
fn a_mesh_area_off_the_model_is_held_to_it() {
    let part = |volume: f64, area: f64, band: f64| PartState { name: "Part 2".into(), volume: Some(volume), volume_band: Some([volume - 1e-13, volume + 1e-13]), area: Some(area), area_band: Some([area - band, area + band]), ..Default::default() };
    let held = held_to_model(vec![part(7.7646e-12, 3.28792e-7, 2e-10)], &[part(7.854e-12, 3.29867e-7, 2e-10)], 2.0, true, true);
    let [lo, hi] = held[0].area_band.expect("band");
    assert!((lo..=hi).contains(&3.29748e-7), "ours, nearer the model than live's own STL");
    assert!(!(lo..=hi).contains(&3.26e-7), "off the model by more than twice live's own");
    assert_eq!(held[0].volume, Some(7.7646e-12), "the volume within live's band stays live's");
}

/// Live reads its own 32-tooth gear's STEP 0.2 % over its model (4771.70 mm³ for 4761.97): its import of ours (4772.71)
/// is held to the model within a quarter more than that, one twice as far off is not; one live fails is held to the
/// model.
#[test]
fn live_reading_its_own_step_off_holds_ours_as_close() {
    let part = |volume: f64| PartState { name: "Spur gear (32 teeth)".into(), faces: 262, edges: 780, vertices: 520, volume: Some(volume * 1e-9), volume_band: Some([volume * 1e-9 - 1e-14, volume * 1e-9 + 1e-14]), ..Default::default() };
    let held = held_to_model(vec![part(4771.704)], &[part(4761.972)], 1.25, false, false);
    assert!(differences(&held, &[part(4772.713)]).is_empty(), "{:?}", differences(&held, &[part(4772.713)]));
    assert!(!differences(&held, &[part(4781.5)]).is_empty());
    // Live's failure on its own file (the wave spring's STEP read 7559 mm³ for 916.5): ours held to the model.
    let held = held_to_model(vec![part(7559.004)], &[part(916.533)], 1.25, true, false);
    assert!(differences(&held, &[part(916.722)]).is_empty());
}

/// A part live reads off its model is held to the model, as close as live's own import of the file.
#[test]
fn an_import_splitting_fewer_edges_than_lives_own_is_lives_shortcoming() {
    let part = |f: u64, e: u64, v: u64| PartState { name: "Hose".into(), faces: f, edges: e, vertices: v, volume: Some(8.2e-6), volume_band: Some([8.19e-6, 8.21e-6]), ..Default::default() };
    let (held, own) = ([part(12, 12, 0)], [part(12, 16, 8)]);
    assert!(splits_no_more(&held, &own, &[part(12, 13, 2)]), "between the model and live's own file");
    assert!(!splits_no_more(&held, &own, &[part(12, 17, 2)]), "more edges than live's own");
    assert!(!splits_no_more(&held, &own, &[part(11, 13, 2)]), "fewer faces than the model");
    // Ours reading live's file (c2-rings-loft's live.igs): counts between, volume and area as live's import is held.
    assert!(counts_between(&held, &own, &[part(12, 14, 4)]));
    assert!(!counts_between(&held, &own, &[part(13, 14, 4)]), "more faces than live's own");
    let off = PartState { volume: Some(8.4e-6), ..part(12, 13, 2) };
    assert!(!differences(&held, &with_counts(&[off], &held)).is_empty(), "the volume still counts");
}

/// Reading our own file back (docs/PARITY-SUITES.md §3): a volume off by up to the largest edge tolerance times the
/// area, an area by it times the edges' length, is no difference; more is.
#[test]
fn read_back_within_edge_tolerance() {
    let native = vec![PartState { name: "Part 3".into(), faces: 70, edges: 160, vertices: 94, volume: Some(10148.3828e-9), area: Some(11638.911e-6), edge_tolerance: Some(3e-8), edge_length: Some(2.0), ..Default::default() }];
    let back = |dv: f64, da: f64| vec![PartState { volume: Some(10148.3828e-9 + dv), area: Some(11638.911e-6 + da), ..native[0].clone() }];
    let held = within_edge_tolerance(&native, 3e-8);
    // Sheet metal's x_t read back: 0.018 mm³ and 0.015 mm² off (band 0.35 mm³, 0.06 mm²).
    assert!(differences(&held, &back(-0.018e-9, -0.015e-6)).is_empty());
    assert!(!differences(&native, &back(-0.018e-9, -0.015e-6)).is_empty(), "without the band: 1.8e-6 off");
    assert!(!differences(&held, &back(-1.0e-9, 0.0)).is_empty(), "a cubic millimetre off is a difference");
}

#[test]
fn an_import_off_its_model_holds_ours_as_close() {
    let part = |volume: f64, band: f64| PartState { name: "Part 1".into(), faces: 6, edges: 12, vertices: 8, volume: Some(volume), volume_band: Some([volume - band, volume + band]), ..Default::default() };
    let model = [part(4761.97e-9, 1.3e-9), part(100.0e-9, 0.01e-9)];
    let held = held_to_model(vec![part(4771.70e-9, 0.3e-9), part(100.0e-9, 0.01e-9)], &model, 1.0, false, false);
    assert!(differences(&held, &[part(4757.60e-9, 0.0), part(100.0e-9, 0.0)]).is_empty(), "ours 0.09 % under the model, live's 0.2 % over");
    assert!(!differences(&held, &[part(4750.0e-9, 0.0), part(100.0e-9, 0.0)]).is_empty(), "further from the model than live");
    // An STL of live's 5 % off its model (cf-spur-gear's 65-tooth gear at 15°, its tessellation): live's import of
    // ours within twice as far from the model.
    let model = [part(5915.65e-9, 0.0)];
    let off = vec![part(5601.22e-9, 0.0)];
    assert!(differences(&held_to_model(off.clone(), &model, 2.0, true, true), &[part(5624.08e-9, 0.0)]).is_empty(), "ours 4.9 % under at 15°");
    assert!(!differences(&held_to_model(off.clone(), &model, 2.0, true, true), &[part(5200.0e-9, 0.0)]).is_empty(), "12 % under: coarser than live's");
    assert!(!differences(&held_to_model(off, &model, 2.0, false, true), &[part(5906.96e-9, 0.0)]).is_empty(), "importing live's own file: live's reading");
}

/// Live's import that splits its own model's edges (the hose's STEP) is its shortcoming: ours is held to the model's
/// counts and the import's volume; one that merges them, or another volume, is not.
#[test]
fn an_import_splitting_lives_own_model_is_its_shortcoming() {
    let part = |volume: f64, f: u64, e: u64, v: u64| PartState { name: "Part 1".into(), faces: f, edges: e, vertices: v, volume: Some(volume), ..Default::default() };
    let model = [part(2.0e-6, 12, 12, 0), part(1.0e-6, 10, 20, 8)];
    let held = model_topology(&[part(1.0e-6, 10, 20, 8), part(2.004e-6, 12, 16, 8)], &model).expect("split");
    assert_eq!(held.iter().map(|p| (p.faces, p.edges, p.vertices, p.volume.unwrap())).collect::<Vec<_>>(), [(10, 20, 8, 1.0e-6), (12, 12, 0, 2.004e-6)]);
    assert!(model_topology(&model, &model).is_none(), "the same");
    assert!(model_topology(&[part(2.0e-6, 9, 12, 0), part(1.0e-6, 10, 20, 8)], &model).is_none(), "fewer faces: cleaner, a target");
    assert!(model_topology(&[part(2.1e-6, 12, 16, 8), part(1.0e-6, 10, 20, 8)], &model).is_none(), "another volume");
}

/// The exchange suite reads live's import in mm (SI inside) and leaves a mesh's counts out.
#[test]
fn an_exchange_import_is_read_in_mm() {
    let v = json!({ "parts": [{ "name": "Part 1", "bodyType": "SOLID", "faces": 7, "edges": 15, "vertices": 10, "volume": 12000.0, "volume_band": [11999.0, 12001.0], "area": 3400.0 }] });
    let solid = parts_from_live_import(&v, false);
    assert_eq!((solid[0].faces, solid[0].body_type.as_str()), (7, "solid"));
    assert!((solid[0].volume.unwrap() - 12e-6).abs() < 1e-15 && (solid[0].area.unwrap() - 3.4e-3).abs() < 1e-12);
    assert_eq!(solid[0].volume_band.map(|b| (b[0] * 1e9).round()), Some(11999.0));
    let mesh = parts_from_live_import(&v, true);
    assert_eq!((mesh[0].faces, mesh[0].edges, mesh[0].vertices, mesh[0].body_type.as_str()), (0, 0, 0, ""));
}

/// c2-impeller-loft's full regeneration within its budget: 26 s in v0.4.71, 46.6 s once Move face 2 worked as live's
/// (IMPELLER-LOFT-REGEN-TIME: a Remove's volume check integrating every rebuilt face exactly, a glued fuse's volumes,
/// a round's reach probes creeping along curved faces); live 2.5 s.
#[test]
#[ignore = "T2: live's models from /root/parity/models (other people's work, never in the repo); timed"]
fn parity_impeller_loft_regenerates_in_time() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let Some((features, live, refs)) = read_model(&root.join("c2-impeller-loft")) else { panic!("c2-impeller-loft not under {}", root.display()) };
    let r = run_model("c2-impeller-loft", &features, &live, &refs);
    let Some((ms, _)) = r.regen_ms else { panic!("not regenerated: {:?}", r.first) };
    println!("c2-impeller-loft: regenerated in {ms:.0} ms (slowest: {:?})", r.slowest);
    assert!(ms < 40_000.0, "{ms:.0} ms (slowest: {:?})", r.slowest);
}

/// Every sketch of live's models on its own on the Top plane, its model references left out: live solved it, so its
/// constraints and dimensions move nothing. Prints each sketch that loses them (NOSHAPE_PARITY_ONLY: part of a file's
/// path; NOSHAPE_PARITY_THREADS, 4).
#[test]
#[ignore = "T2: live's models from /root/parity/models (other people's work, never in the repo)"]
fn stored_sketches_alone_keep_their_constraints() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let only = std::env::var("NOSHAPE_PARITY_ONLY").ok();
    let files_in = |d: &Path| -> Vec<PathBuf> { std::fs::read_dir(d).map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default() };
    let mut files: Vec<PathBuf> = files_in(&root)
        .iter()
        .flat_map(|d| files_in(&d.join("studios")).into_iter().chain([d.join("features.json")]))
        .filter(|f| f.is_file() && f.extension().is_some_and(|x| x == "json") && f.file_name().is_some_and(|n| n.to_string_lossy().matches('.').count() == 1))
        .filter(|f| only.as_ref().is_none_or(|o| f.to_string_lossy().contains(o.as_str())))
        .collect();
    files.sort();
    let top = block_model().0["features"][0]["parameters"][0].clone();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::env::var("NOSHAPE_PARITY_THREADS").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
    // (Sketches, the ones that lost their constraints.)
    let count = std::sync::Mutex::new((0, 0));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let Some(mut doc) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
                    let Some(features) = doc["features"].as_array().cloned() else { continue };
                    let variables: Vec<Value> = features.iter().filter(|f| f["featureType"] == "assignVariable").cloned().collect();
                    let name = file.strip_prefix(&root).unwrap_or(file).display().to_string();
                    for (i, sketch) in features.iter().enumerate().filter(|(_, f)| f["featureType"] == "newSketch") {
                        let mut sketch = sketch.clone();
                        if let Some(plane) = sketch["parameters"].as_array_mut().and_then(|p| p.iter_mut().find(|p| p["parameterId"] == "sketchPlane")) {
                            *plane = top.clone();
                        }
                        let k = variables.len();
                        doc["features"] = json!(variables.iter().cloned().chain([sketch.clone()]).collect::<Vec<_>>());
                        let refs = json!({ "index": k, "id": "JDC", "kind": "PLANE", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] }).to_string();
                        let path = scratch(&format!("lone-{}-{i}.noshape", name.replace('/', "-")));
                        let mut ctx = Ctx::new();
                        let lost = match Translator::open(&mut ctx, &path, &doc, parse_refs(&refs)) {
                            Ok(mut t) => (0..=k).map(|j| t.step(j)).last().and_then(|s| s.problems.into_iter().find(|p| p.contains("taken back ("))),
                            Err(e) => Some(format!("not opened: {e}")),
                        };
                        drop(ctx);
                        for end in ["", "-wal", "-shm"] {
                            let _ = std::fs::remove_file(format!("{}{end}", path.display()));
                        }
                        let mut n = count.lock().unwrap();
                        n.0 += 1;
                        if let Some(p) = lost {
                            n.1 += 1;
                            println!("LOST {name} #{i} {}: {}", sketch["name"].as_str().unwrap_or(""), p.chars().take(240).collect::<String>());
                        }
                    }
                }
            });
        }
    });
    let (sketches, lost) = count.into_inner().unwrap();
    println!("{sketches} sketches of {} files, {lost} lost their constraints", files.len());
    assert!(sketches > 0, "no sketches under {}", root.display());
}

#[test]
#[ignore = "T2: live's models from /root/parity/models (other people's work, never in the repo)"]
fn parity_models() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let only = std::env::var("NOSHAPE_PARITY_ONLY").ok();
    let dirs = parity_documents(&root, only.as_deref(), |p| p.join("features.json").is_file());
    let mut results = Vec::new();
    let mut index = Vec::new();
    let mut unread: Vec<String> = Vec::new();
    // Documents left out of the score, with why; built in, so that a copied test program scores the same without its build folder.
    let unscored: Vec<Value> = serde_json::from_str(include_str!("../../../tests/parity-models/unscored.json")).expect("tests/parity-models/unscored.json");
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) {
            continue;
        }
        if let Ok(s) = std::fs::read_to_string(dir.join("source.json")).map(|t| serde_json::from_str::<Value>(&t).unwrap_or(Value::Null)) {
            // Live's source.json: live's copy (fetched from) and the public original.
            let c = &s["copy"];
            index.push(json!({ "name": name, "document": c["did"], "workspace": c["wid"], "element": c["eid"], "url": c["url"], "title": s["title"], "original": s["original"]["url"] }));
        }
        // (With `from`: scored up to that feature index, not from it on.)
        let unscored_from = unscored.iter().find(|u| u["name"] == name.as_str()).and_then(|u| Some((u["from"].as_u64()?, u["reason"].as_str().unwrap_or(""))));
        if unscored_from.is_none()
            && let Some(u) = unscored.iter().find(|u| u["name"] == name.as_str())
        {
            println!("{name}: not scored ({})", u["reason"].as_str().unwrap_or(""));
            continue;
        }
        // Live's fetch skipped or didn't finish it: nothing to compare.
        if !dir.join("live.jsonl").is_file() {
            let why = ["SKIPPED.txt", "INCOMPLETE.txt"].iter().find_map(|f| std::fs::read_to_string(dir.join(f)).ok()).unwrap_or_default();
            println!("{name}: no live.jsonl, not scored ({})", why.trim());
            // NOSHAPE_PARITY_UNSCORED=1: still translated, for what isn't.
            if std::env::var_os("NOSHAPE_PARITY_UNSCORED").is_some()
                && let Some((features, _, refs)) = read_model(&dir)
            {
                for u in run_model(&name, &features, &[], &refs).untranslated {
                    println!("  untranslated: {u}");
                }
            }
            continue;
        }
        let Some((features, mut live, refs)) = read_model(&dir) else {
            println!("{name}: unreadable features.json");
            unread.push(name);
            continue;
        };
        if let Some((from, why)) = unscored_from {
            live.retain(|l| l["index"].as_u64().is_some_and(|i| i < from));
            println!("{name}: not scored from feature {from} ({why})");
        }
        let r = run_model(&name, &features, &live, &refs);
        let speed = match r.regen_ms {
            Some((ours, Some(l))) => format!("; regenerated in {ours:.0} ms, live {l:.0} ms (its features' times; reopened, listed and measured in {:.0} ms: open {:.0} ms, feature list {:.0} ms with the display)", r.wall_ms, r.open_ms, r.list_ms),
            Some((_, None)) => format!("; reopened and regenerated in {:.0} ms (open {:.0} ms, regenerate {:.0} ms)", r.wall_ms, r.open_ms, r.list_ms),
            None => String::new(),
        };
        let speed = if r.slowest.is_empty() { speed } else { format!("{speed} (slowest: {})", r.slowest.iter().map(|(n, ms)| format!("{n} {ms:.0} ms")).collect::<Vec<_>>().join(", ")) };
        println!("{}: {}/{} features match ({} of {} compared){}{speed}", r.name, r.matching, r.compared, r.compared, r.features, match (&r.first, r.compared) {
            (Some(f), _) => format!("; first difference: {f}"),
            (None, 0) => "; nothing compared".into(),
            (None, _) => "; matches to the end".into(),
        });
        // NOSHAPE_PARITY_DIFFERING: every feature that differs, not only the first.
        if std::env::var_os("NOSHAPE_PARITY_DIFFERING").is_some() {
            for d in &r.differing {
                println!("  DIFF {d}");
            }
        }
        if r.custom_compared > 0 || !r.custom.is_empty() {
            println!("  custom features: {}/{} match", r.custom_matching, r.custom_compared);
        }
        if let Some(first) = r.unfetched.first() {
            println!("  live's fetch incomplete, not scored as a document: {} of its lines unfetched (first: {first})", r.unfetched.len());
        }
        for c in &r.custom {
            println!("  custom feature {c}");
        }
        for p in &r.std_pins {
            println!("  std: {p}");
        }
        for u in &r.untranslated {
            println!("  untranslated: {u}");
        }
        results.push(r);
    }
    // Documents live fetched whole; their features and the others' fetched ones are scored.
    let whole: Vec<&ModelResult> = results.iter().filter(|r| r.unfetched.is_empty() && r.compared > 0).collect();
    let docs = whole.iter().filter(|r| r.first.is_none()).count();
    let (matching, total) = results.iter().fold((0, 0), |(m, t), r| (m + r.matching, t + r.compared));
    let (custom_matching, custom_total) = results.iter().fold((0, 0), |(m, t), r| (m + r.custom_matching, t + r.custom_compared));
    let custom_failed = results.iter().filter(|r| !r.custom.is_empty()).count();
    println!("parity_models score: {docs}/{} documents match to the end, {matching}/{total} features match; custom features {custom_matching}/{custom_total}, {custom_failed} documents with custom features failing to compile / run", whole.len());
    // Speed (PLAN 2.7): the sum of our features' regeneration times (the reopened document's Regeneration times
    // panel) against the sum of live's; the display mesh and the file's opening are apart in each document's line.
    let mut slower: Vec<(f64, &str, f64, f64)> = results.iter().filter_map(|r| Some((r.features_ms.unwrap_or(r.list_ms), r.regen_ms?.1?, r.name.as_str()))).filter(|(ours, l, _)| ours > l).map(|(ours, l, n)| (ours / l.max(1.0), n, ours, l)).collect();
    slower.sort_by(|a, b| b.0.total_cmp(&a.0));
    let timed = results.iter().filter(|r| r.regen_ms.is_some_and(|t| t.1.is_some())).count();
    println!("speed: {} of {timed} documents regenerate slower than live{}", slower.len(), slower.iter().map(|(x, n, o, l)| format!("; {n} {o:.0} ms, live {l:.0} ms (×{x:.1})")).collect::<String>());
    let slow: Vec<String> = results.iter().flat_map(|r| r.slow_features.iter().map(move |(f, o, l)| format!("{} › {f} {o:.0} ms, live {l:.0} ms", r.name))).collect();
    println!("speed: {} features ×10 and 50 ms slower than live's{}", slow.len(), slow.iter().map(|s| format!("; {s}")).collect::<String>());
    // The causes: first differences by feature type and what differed.
    let mut causes: std::collections::BTreeMap<String, usize> = Default::default();
    for f in results.iter().filter_map(|r| r.first.as_deref()) {
        let ty = f.split(" (").nth(1).and_then(|r| r.split(')').next()).unwrap_or("?");
        // Its first difference without part names, numbers as #, live's side dropped.
        let first = f.split_once("): ").map(|(_, d)| d).unwrap_or("").split("; ").next().unwrap_or("");
        let first = first.split(", live").next().unwrap_or(first);
        let first = match first.split_once("\": ") {
            Some((_, rest)) if first.starts_with('"') => rest,
            _ => first,
        };
        let mut what = String::new();
        for c in first.chars() {
            if c.is_ascii_digit() {
                if !what.ends_with('#') {
                    what.push('#');
                }
            } else if !(c == '.' && what.ends_with('#')) {
                what.push(c);
            }
        }
        *causes.entry(format!("{ty}: {what}")).or_default() += 1;
    }
    let mut causes: Vec<(String, usize)> = causes.into_iter().collect();
    causes.sort_by_key(|c| std::cmp::Reverse(c.1));
    for (c, n) in causes.iter().take(5) {
        println!("  cause: {n} × {c}");
    }
    println!("{}", score_row(docs, whole.len(), matching, total, (custom_matching, custom_total), &causes));
    let report: Vec<Value> = results.iter().map(|r| json!({ "name": r.name, "features": r.features, "compared": r.compared, "matching": r.matching, "regen_ms": r.regen_ms.map(|(o, l)| json!({ "ours": o, "live": l, "wall": r.wall_ms })), "slowest": r.slowest, "first_difference": r.first, "differing": r.differing, "custom_features": { "compared": r.custom_compared, "matching": r.custom_matching, "failures": r.custom, "std": r.std_pins }, "untranslated": r.untranslated, "unfetched": r.unfetched })).collect();
    let _ = std::fs::write(root.with_file_name("report.json"), serde_json::to_string_pretty(&json!({ "documents_matching": docs, "documents": whole.len(), "features_matching": matching, "features": total, "causes": causes.iter().map(|(c, n)| json!({ "cause": c, "documents": n })).collect::<Vec<_>>(), "models": report,
        "speed": { "timed": timed, "slower_than_live": slower.iter().map(|(x, n, o, l)| json!({ "document": n, "ours_ms": o.round(), "live_ms": l.round(), "ratio": (x * 10.0).round() / 10.0 })).collect::<Vec<_>>(),
            "slow_features": results.iter().flat_map(|r| r.slow_features.iter().map(move |(f, o, l)| json!({ "document": r.name, "feature": f, "ours_ms": o.round(), "live_ms": l.round() }))).collect::<Vec<_>>() } })).unwrap());
    if std::env::var_os("NOSHAPE_PARITY_INDEX").is_some() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/parity-models/index.json");
        std::fs::write(file, serde_json::to_string_pretty(&index).unwrap() + "\n").unwrap();
    }
    assert!(unread.is_empty(), "not measured: {}", unread.join(", "));
    assert!(total > 0 || std::env::var_os("NOSHAPE_PARITY_UNSCORED").is_some(), "no feature measured");
}

/// One docs/parity/SCORE.md row, to paste as is: UTC date, the build
/// (NOSHAPE_PARITY_BUILD, else this checkout's commit), models and features
/// matched, the scenarios column left to psui's runner, the five biggest
/// causes (qa adds their tickets).
/// FS-COMPILED-INTERP: every corpus document (live's models, as parity_models translates them) reopened with its
/// FeatureScript run by the tree walker on maps and arrays, then by closures on compact values, then by the tree
/// walker again: its feature list (statuses,
/// messages, notices, without times) and its parts' measures alike in all three. A document whose two tree-walker
/// runs differ from each other is reported apart (a difference of its own, not the closures').
#[test]
#[ignore = "T2: live's models from /root/parity/models; NOSHAPE_PARITY_ONLY=<doc>[,<doc>…] for some"]
fn fs_closures_answer_as_the_tree_walker() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into()));
    let only = std::env::var("NOSHAPE_PARITY_ONLY").ok();
    let dirs = parity_documents(&root, only.as_deref(), |p| p.join("features.json").is_file());
    // Times left out; measures to 7 significant digits (a kernel's volume moves in its 10th from run to run:
    // cf-sheet-metal-shaped-flange's 119029.738509 / .738464 mm³ with either).
    fn timeless(v: &mut Value) {
        match v {
            Value::Object(m) => {
                m.retain(|k, _| !k.ends_with("_ms") && k != "ms");
                m.values_mut().for_each(timeless);
            }
            Value::Array(a) => a.iter_mut().for_each(timeless),
            Value::Number(n) if n.is_f64() => {
                if let Some(x) = n.as_f64().filter(|x| *x != 0.0) {
                    let scale = 10f64.powi(6 - x.abs().log10().floor() as i32);
                    *v = json!((x * scale).round() / scale);
                }
            }
            _ => {}
        }
    }
    // The reference: the tree walker on maps and arrays; against it closures on compact values (stages 1 and 2).
    let state = |path: &Path, tree: bool| -> String {
        noshape_featurescript::interp::set_tree_walker_default(tree);
        noshape_featurescript::interp::set_compact_default(!tree);
        let mut ctx = Ctx::new();
        let mut out = Vec::new();
        for (tool, args) in [("document_open", json!({ "path": path.to_str().unwrap_or_default() })), ("feature_list", json!({})), ("query_parts", json!({}))] {
            let r = noshape_ops::registry::by_tool_name(tool).map(|op| noshape_ops::registry::run(&mut ctx, op, &args));
            let mut v = match r {
                Some(Ok(r)) => r.value,
                Some(Err(e)) => json!({ "error": format!("{e:?}") }),
                None => json!({ "error": "no such op" }),
            };
            timeless(&mut v);
            out.push(v);
        }
        serde_json::to_string(&out).unwrap_or_default()
    };
    let (mut same, mut differ, mut unsteady) = (0, Vec::new(), Vec::new());
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) || !dir.join("live.jsonl").is_file() {
            continue;
        }
        let Some((features, live, refs)) = read_model(&dir) else { continue };
        noshape_featurescript::interp::set_tree_walker_default(false);
        run_model(&name, &features, &live, &refs);
        let path = scratch(&format!("{name}.noshape"));
        let (tree, closures, again) = (state(&path, true), state(&path, false), state(&path, true));
        // Where two states part (on char boundaries), with some context.
        let parting = |a: &str, b: &str| {
            let at = a.char_indices().zip(b.chars()).find(|((_, x), y)| x != y).map_or(a.len().min(b.len()), |((i, _), _)| i);
            let near = |s: &str| s.char_indices().filter(|(i, _)| *i + 80 >= at && *i <= at + 120).map(|(_, c)| c).collect::<String>();
            format!("at byte {at}: {:?} / {:?}", near(a), near(b))
        };
        if tree != again {
            println!("{name}: two tree-walker runs differ {}", parting(&tree, &again));
            unsteady.push(name);
        } else if tree != closures {
            println!("{name}: closures differ {}", parting(&tree, &closures));
            differ.push(name);
        } else {
            same += 1;
        }
    }
    noshape_featurescript::interp::set_tree_walker_default(false);
    noshape_featurescript::interp::set_compact_default(true);
    println!("fs closures: {same} documents as the tree walker, {} differ {differ:?}; {} differ between two tree-walker runs {unsteady:?}", differ.len(), unsteady.len());
    assert!(same + differ.len() > 0, "no document measured");
    assert!(differ.is_empty(), "closures differ from the tree walker: {differ:?}");
}

fn score_row(docs: usize, total_docs: usize, matching: usize, features: usize, (custom_matching, custom_total): (usize, usize), causes: &[(String, usize)]) -> String {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86_400).unwrap_or(0) as i64;
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let build = std::env::var("NOSHAPE_PARITY_BUILD").ok().or_else(|| {
        let out = std::process::Command::new("git").args(["rev-parse", "--short=8", "HEAD"]).current_dir(env!("CARGO_MANIFEST_DIR")).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    });
    let top: Vec<String> = causes.iter().take(5).map(|(c, n)| format!("{n}× {c}")).collect();
    // Custom features (FeatureScript) counted on their own, in the features column.
    let custom = if custom_total > 0 { format!(" (custom {custom_matching}/{custom_total})") } else { String::new() };
    format!("SCORE.md row: | {year}-{month:02}-{day:02} | {} | {docs}/{total_docs} | {matching}/{features}{custom} | – | {} |", build.unwrap_or_else(|| "?".into()), if top.is_empty() { "–".into() } else { top.join("; ") })
}

/// A small Part Studio as Onshape's REST gives it: a 60 × 40 rectangle with
/// a Ø8 hole on Top, extruded 20 mm (all the sketch's regions but the
/// hole's, by geometry), a 3 mm fillet on one vertical edge, and live's
/// state after each feature.
fn block_model() -> (Value, Vec<Value>, String) {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let q = |v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": "", "expression": v });
    let mut depth = q("20 mm");
    depth["parameterId"] = json!("depth");
    let mut radius = q("3 mm");
    radius["parameterId"] = json!("radius");
    let mut dia = q("8 mm");
    dia["parameterId"] = json!("length");
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": [line("r0", (0.0, 0.0), (0.06, 0.0)), line("r1", (0.06, 0.0), (0.06, 0.04)), line("r2", (0.06, 0.04), (0.0, 0.04)), line("r3", (0.0, 0.04), (0.0, 0.0)),
                       { "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.015, "yCenter": 0.02, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "DIAMETER", "parameters": [{ "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "c1" }, dia] },
                          { "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "parameters": [] }] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterEnum-145", "parameterId": "domain", "value": "MODEL" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JGC"], "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" }, depth] },
        { "btType": "BTMFeature-134", "featureType": "fillet", "featureId": "FF1", "name": "Fillet 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JHt"] }] }, radius] }
    ] });
    let refs = [
        json!({ "index": 0, "id": "JDC", "kind": "PLANE", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] }),
        json!({ "index": 1, "id": "JGC", "kind": "SKETCH_REGION", "point": [0.0303212, 0.02, 0.0], "measure": 0.00234973452 }),
        json!({ "index": 2, "id": "JHt", "kind": "EDGE", "point": [0.06, 0.04, 0.01], "direction": [0.0, 0.0, 1.0] }),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    let block = 0.06 * 0.04 * 0.02 - std::f64::consts::PI * 0.004 * 0.004 * 0.02;
    let fillet_off = 0.003 * 0.003 * (1.0 - std::f64::consts::FRAC_PI_4) * 0.02;
    let part = |v: f64, f: u64, e: u64, vx: u64| json!([{ "name": "Part 1", "bodyType": "SOLID", "faces": f, "edges": e, "vertices": vx, "volume": v, "area": null, "bbox": { "min": [0.0, 0.0, 0.0], "max": [0.06, 0.04, 0.02] } }]);
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": part(block, 7, 14, 8) }),
        json!({ "index": 2, "status": "OK", "parts": part(block - fillet_off, 8, 17, 10) }),
    ];
    (features, live, refs)
}

/// Two parts' coplanar faces of one size (c2-wire-clip-imported's two Micro Columns' tops): a face live gives as its
/// plane (origin on the face, normal, area) maps to the one of ours at live's origin, not to the first of the two.
#[test]
fn a_face_on_a_plane_two_parts_share_is_the_one_at_lives_origin() {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let square = |p: &str, x: f64| vec![line(&format!("{p}0"), (x, 0.0), (x + 0.02, 0.0)), line(&format!("{p}1"), (x + 0.02, 0.0), (x + 0.02, 0.02)), line(&format!("{p}2"), (x + 0.02, 0.02), (x, 0.02)), line(&format!("{p}3"), (x, 0.02), (x, 0.0))];
    let q = |id: &str, v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let ids = |id: &str, ds: &[&str]| json!({ "btType": "BTMParameterQueryList-148", "parameterId": id, "queries": ds.iter().map(|d| json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": [d] })).collect::<Vec<_>>() });
    let entities: Vec<Value> = square("a", 0.0).into_iter().chain(square("b", 0.04)).collect();
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": entities, "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterEnum-145", "parameterId": "domain", "value": "MODEL" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JGA", "JGB"], "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" }, q("depth", "10 mm")] },
        { "btType": "BTMFeature-134", "featureType": "moveFace", "featureId": "FM1", "name": "Move face 1", "parameters": [
            ids("moveFaces", &["JTB"]),
            { "btType": "BTMParameterEnum-145", "parameterId": "moveFaceType", "value": "OFFSET" }, q("offsetDistance", "1 mm")] }
    ] });
    let refs = [
        json!({ "index": 0, "id": "JDC", "kind": "PLANE", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] }),
        json!({ "index": 1, "id": "JGA", "kind": "SKETCH_REGION", "point": [0.01, 0.01, 0.0], "measure": 0.0004 }),
        json!({ "index": 1, "id": "JGB", "kind": "SKETCH_REGION", "point": [0.05, 0.01, 0.0], "measure": 0.0004 }),
        json!({ "index": 2, "id": "JTB", "kind": "FACE", "surfaceType": "PLANE", "origin": [0.05, 0.01, 0.01], "normal": [0.0, 0.0, 1.0], "area": 0.0004 }),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("coplanar-faces.noshape"), &features, parse_refs(&refs)).unwrap();
    for k in 0..3 {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.problems.is_empty(), "{}: {:?}", s.name, s.problems);
    }
    let parts = t.call("query_parts", json!({})).unwrap();
    let mut tops: Vec<(f64, f64)> = parts["parts"].as_array().unwrap().iter().map(|p| (p["bounding_box"]["min"][0].as_f64().unwrap(), p["bounding_box"]["max"][2].as_f64().unwrap())).collect();
    tops.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(tops, [(0.0, 10.0), (40.0, 11.0)], "the part at x 40 mm moved up, the one at 0 not");
}

/// Live's selected regions as pieces of one of ours (the sketch's face split by edges we don't have, asm-isaac-ball):
/// the circle's region live reports as 30 % and 70 % of it, both selected, is ours whole.
#[test]
fn live_regions_that_are_pieces_of_ours_select_ours_whole() {
    let area = std::f64::consts::PI * 0.005 * 0.005;
    let face = |id: &str, a: f64| json!({ "id": id, "area": a, "box": { "min": [-0.005, -0.005, 0.0], "max": [0.005, 0.005, 0.0] }, "surface": { "type": "PLANE", "origin": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] } });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JA1", "JA2"], "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ] });
    let sketches = json!({ "sketches": [{ "featureId": "FS1", "bodies": [{ "id": "JB", "type": "SKETCH", "faces": [face("JA1", 0.3 * area), face("JA2", 0.7 * area)], "edges": [], "vertices": [] }] }] });
    let refs = refs_from_sketches(&sketches, features["features"].as_array().unwrap());
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("region-pieces.noshape"), &features, refs).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let parts = t.call("query_parts", json!({})).unwrap();
    assert_eq!(parts["parts"].as_array().map(Vec::len), Some(1), "{parts}");

    // With a sliver of live's selected too (0.000474 mm², asm-isaac-ball c3fdd4's Extrude 7): the same, not nothing.
    let mut features = features;
    features["features"][1]["parameters"][1]["queries"][0]["deterministicIds"] = json!(["JA1", "JA2", "JA3"]);
    let sketches = json!({ "sketches": [{ "featureId": "FS1", "bodies": [{ "id": "JB", "type": "SKETCH", "faces": [face("JA1", 0.3 * area), face("JA2", 0.7 * area), face("JA3", 4.74e-10)], "edges": [], "vertices": [] }] }] });
    let refs = refs_from_sketches(&sketches, features["features"].as_array().unwrap());
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("region-pieces-sliver.noshape"), &features, refs).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let parts = t.call("query_parts", json!({})).unwrap();
    assert_eq!(parts["parts"].as_array().map(Vec::len), Some(1), "{parts}");
}

/// A sketch on an in-context face (Onshape's "In context entity" sub-feature, its blob not fetched; asm-isaac-ball):
/// built on a face at live's sketch frame, here tilted 30° off Top; the stand-in is deleted after the last feature,
/// so the studio's parts are live's.
#[test]
fn a_sketch_on_an_in_context_face_is_built_on_live_frame() {
    let (o, x, y) = ([0.01, 0.02, 0.03], [1.0, 0.0, 0.0], [0.0, 30f64.to_radians().cos(), 30f64.to_radians().sin()]);
    let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    let matrix = json!([x[0], y[0], n[0], o[0], x[1], y[1], n[1], o[1], x[2], y[2], n[2], o[2], 0.0, 0.0, 0.0, 1.0]);
    let doc = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "deterministicIds": ["JFC"], "entityType": "FACE", "featureId": "FIC" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [],
          "subFeatures": [{ "btType": "BTMFeature-134", "featureType": "importForeign", "featureId": "FIC", "name": "In context entity",
                            "parameters": [{ "btType": "BTMParameterBoolean-144", "parameterId": "isInContext", "value": true }] }] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ], "sketches": { "sketches": [{ "featureId": "FS1", "transformMatrix": matrix }] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("in-context-sketch.noshape"), &doc, Default::default()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    assert!(t.finish().is_empty());
    let parts = t.call("query_parts", json!({})).unwrap();
    let kinds: Vec<&str> = parts["parts"].as_array().unwrap().iter().filter_map(|p| p["kind"].as_str()).collect();
    assert_eq!(kinds, ["Solid"], "the stand-in face is gone: {parts}");
    // The far cap 10 mm along live's sketch normal.
    let faces = t.call("query_entities", json!({ "kind": "faces", "surface": "plane" })).unwrap();
    let cap: Vec<f64> = (0..3).map(|i| (o[i] + n[i] * 0.01) * 1000.0).collect();
    let near = |c: &Value| (0..3).all(|i| (c[i].as_f64().unwrap() - cap[i]).abs() < 1e-3);
    assert!(faces["faces"].as_array().unwrap().iter().any(|f| near(&f["centroid"])), "no cap at {cap:?}: {faces}");
}

/// A sketch plane named by an id whose newest earlier live line names another face (asm-bjr-config 5d8bc1's Sketch 40:
/// RfCS was Hole 2's bore at line 95 and is Extrude 16's end cap at the sketch) lies on live's sketch frame: the face of
/// ours there, not the stale one ("Select a sketch plane." on a bore).
#[test]
fn a_sketch_plane_by_a_stale_id_is_the_face_on_lives_frame() {
    let sketch = "FdHX57YE0MI7PDU_0";
    let side = |s: &str| format!("2i9coyYI-wWEe-o83F-jBj8-nmqTMMu2mK71.{s}");
    let entities = json!([
        segment(&side("bottom"), (0.0, 0.0), (0.04, 0.0)),
        segment(&side("right"), (0.04, 0.0), (0.04, 0.02)),
        segment(&side("top"), (0.04, 0.02), (0.0, 0.02)),
        segment(&side("left"), (0.0, 0.02), (0.0, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sketch, "queryString": format!("query = qSketchRegion(id + \"{sketch}\", false);") });
    let block = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.02 * 0.01 });
    let (mut doc, mut live) = one_extrude(sketch, entities, region, block);
    // Live's line 1 names RX the block's y = 0 side; Sketch 2's frame is the top cap (z 10 mm, +Z).
    live[1]["bodies"] = json!([{ "id": "JHD", "type": "SOLID", "faces": [{ "id": "RX", "area": 0.04 * 0.01, "box": { "min": [0.0, 0.0, 0.0], "max": [0.04, 0.0, 0.01] } }] }]);
    let fs = doc["features"].as_array_mut().unwrap();
    fs.push(json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["RX"] }] }],
        "entities": [circle("c", 0.005, (0.02, 0.01))], "constraints": [] }));
    doc["sketches"] = json!({ "sketches": [{ "featureId": "FS2", "transformMatrix": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.01, 0.0, 0.0, 0.0, 1.0] }] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("stale-plane-id.noshape"), &doc, live_refs(&live, "")).unwrap();
    let mut ours = None;
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
        ours = s.ours.clone();
    }
    let made = t.call("sketch_get", json!({ "sketch": ours.unwrap() })).unwrap();
    let (o, n) = (made["frame"]["origin"].clone(), made["frame"]["normal"].clone());
    assert!((o[2].as_f64().unwrap() - 10.0).abs() < 1e-6 && (n[2].as_f64().unwrap() - 1.0).abs() < 1e-9, "on the top cap: origin {o}, normal {n}");
}

/// A sketch on a Plane feature (c2-opt-loft-continuity's Sketch 2 on Plane 1, Top offset 30 mm): live's reference is the
/// plane's own face (its body no part, 150 x 150 mm at z 30): our Plane 1, not the block's top cap at z 10 below it.
#[test]
fn a_sketch_on_a_plane_feature_is_on_that_plane_not_the_nearest_face() {
    let sketch = "FS1";
    let entities = json!([segment("b", (0.0, 0.0), (0.02, 0.0)), segment("r", (0.02, 0.0), (0.02, 0.02)), segment("t", (0.02, 0.02), (0.0, 0.02)), segment("l", (0.0, 0.02), (0.0, 0.0))]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sketch, "queryString": format!("query = qSketchRegion(id + \"{sketch}\", false);") });
    let block = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.02 * 0.02 * 0.01 });
    let (mut doc, mut live) = one_extrude(sketch, entities, region, block.clone());
    let fs = doc["features"].as_array_mut().unwrap();
    fs.push(json!({ "btType": "BTMFeature-134", "featureType": "cPlane", "featureId": "FP1", "name": "Plane 1", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCreatedBy(makeId(\"Top\"), EntityType.FACE);" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "cplaneType", "value": "OFFSET" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "offset", "expression": "30 mm" }] }));
    fs.push(json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JIC"], "queryString": "query=qCreatedBy(makeId(\"FP1\"), EntityType.FACE);" }] }],
        "entities": [circle("c", 0.005, (0.01, 0.01))], "constraints": [] }));
    doc["sketches"] = json!({ "sketches": [{ "featureId": "FS2", "transformMatrix": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.03, 0.0, 0.0, 0.0, 1.0] }] });
    live.push(json!({ "index": 2, "status": "OK", "parts": [block.clone()] }));
    live.push(json!({ "index": 3, "status": "OK", "parts": [block] }));
    let refs = r#"{"index":3,"feature":"Sketch 2","parameter":"sketchPlane","id":"JIC","deterministicIds":["JIC"],"area":0.0225,"body":"JID","box":[[-0.075,-0.075,0.03],[0.075,0.075,0.03]],"kind":"FACE","normal":[0,0,1],"point":[0,0,0.03],"surfaceType":"PLANE","query":0}"#;
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("sketch-on-plane-feature.noshape"), &doc, live_refs(&live, refs)).unwrap();
    let mut ours = None;
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
        ours = s.ours.clone();
    }
    let made = t.call("sketch_get", json!({ "sketch": ours.unwrap() })).unwrap();
    let o = made["frame"]["origin"].clone();
    assert!((o[2].as_f64().unwrap() - 30.0).abs() < 1e-6, "on Plane 1 at z 30 mm, not the cap at 10: origin {o}");
}

/// A face live names on its part (refs.jsonl `body`) is that part's, though another part's beside it has live's area
/// exactly (cf-surface-pattern's Split 1: the Thicken's cap on Part 1, not Surface 1 under it, whose area live's ref
/// gives): Split 1 splits Part 1's side (7 faces), Part 2 keeps its 6.
#[test]
fn a_face_live_names_on_its_part_is_that_parts_not_an_exact_area_beside_it() {
    let rect = |pre: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| json!([
        segment(&format!("{pre}b"), (x0, y0), (x1, y0)), segment(&format!("{pre}r"), (x1, y0), (x1, y1)),
        segment(&format!("{pre}t"), (x1, y1), (x0, y1)), segment(&format!("{pre}l"), (x0, y1), (x0, y0))]);
    let region = |sk: &str| json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sk, "queryString": format!("query = qSketchRegion(id + \"{sk}\", false);") });
    let part = |id: &str, name: &str, faces: u32| json!({ "partId": id, "name": name, "bodyType": "solid", "faces": faces, "edges": 12, "vertices": 8 });
    let (mut doc, mut live) = one_extrude("FS1", rect("a", (0.0, 0.0), (0.02, 0.02)), region("FS1"), part("JHD", "Part 1", 6));
    // Part 2, 1 mm off Part 1's y = 0 side: its sides there 0.01 % longer (20.002 mm).
    let fs = doc["features"].as_array_mut().unwrap();
    fs.push(json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": rect("b", (0.0, -0.003), (0.020002, -0.001)), "constraints": [] }));
    fs.push(json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE2", "name": "Extrude 2", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [region("FS2")] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }));
    // A line across Part 1's side, on Front (sketch y = world z).
    fs.push(json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS3", "name": "Sketch 3",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JCC"], "queryString": "query=qCreatedBy(makeId(\"Front\"), EntityType.FACE);" }] }],
        "entities": [segment("v", (0.01, -0.005), (0.01, 0.015))], "constraints": [] }));
    fs.push(json!({ "btType": "BTMFeature-134", "featureType": "splitPart", "featureId": "FSP", "name": "Split 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "splitType", "value": "FACE" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "faceTargets", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JHF"] }] },
        { "btType": "BTMParameterQueryList-148", "parameterId": "faceTools", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=sketchEntityQuery(id+\"FS3.wireOp\",EntityType.EDGE,\"v\");" }] }] }));
    let two = |p1: u32| json!([part("JHD", "Part 1", p1), part("JID", "Part 2", 6)]);
    live.push(json!({ "index": 2, "status": "OK", "parts": [part("JHD", "Part 1", 6)] }));
    live.push(json!({ "index": 3, "status": "OK", "parts": two(6) }));
    // Sketch 3's line: Part 1 by its faces' boxes (its y = 0 side JHF, its top).
    live.push(json!({ "index": 4, "status": "OK", "parts": two(6), "bodies": [{ "id": "JHD", "type": "SOLID", "faces": [
        { "id": "JHF", "area": 0.0002, "box": { "min": [0.0, 0.0, 0.0], "max": [0.02, 0.0, 0.01] } },
        { "id": "JHT", "area": 0.0004, "box": { "min": [0.0, 0.0, 0.01], "max": [0.02, 0.02, 0.01] } }] }] }));
    live.push(json!({ "index": 5, "status": "OK", "parts": two(7) }));
    let refs = r#"{"index":5,"feature":"Split 1","parameter":"faceTargets","id":"JHF","deterministicIds":["JHF"],"area":0.00020002,"body":"JHD","box":[[0,0,0],[0.02,0,0.01]],"kind":"FACE","normal":[0,-1,0],"point":[0.01,0,0.005],"surfaceType":"PLANE","query":0}"#;
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("face-on-lives-part.noshape"), &doc, live_refs(&live, refs)).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let parts = t.call("query_parts", json!({})).unwrap();
    let faces: Vec<(String, u64)> = parts["parts"].as_array().unwrap().iter().map(|p| (p["name"].as_str().unwrap().to_string(), p["faces"].as_u64().unwrap())).collect();
    assert_eq!(faces, [("Part 1".to_string(), 7), ("Part 2".to_string(), 6)], "Part 1's side split");
}

/// A Variable whose value a List configures (c2-config-parts-sprockets' #dr, #r, #g by pitch): ours configured on its
/// typed value parameter, each configuration's value set (was refused: "Variable 3 has no parameter `value`").
#[test]
fn a_configured_variable_value_is_configured() {
    let configured = json!({ "btType": "BTMParameterConfigured-2222", "parameterId": "value", "configurationParameterId": "List_abc",
        "values": ([("Default", "10 mm"), ("Long", "30 mm")].iter().map(|(o, v)| json!({ "btType": "BTMConfiguredValueByEnum-1923", "enumName": "List_abc_conf", "enumValue": o,
            "value": { "btType": "BTMParameterQuantity-147", "parameterId": "", "expression": v } })).collect::<Vec<_>>()) });
    let doc = json!({ "features": [
        { "btType": "BTMFeature-134", "featureType": "assignVariable", "featureId": "FV", "name": "###name = #value", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "variableType", "value": "LENGTH" },
            { "btType": "BTMParameterString-149", "parameterId": "name", "value": "d" }, configured] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "#d" }] }
    ], "configuration": { "configurationParameters": [{ "btType": "BTMConfigurationParameterEnum-105", "parameterId": "List_abc", "parameterName": "Size", "defaultValue": "Default",
        "options": [{ "option": "Default", "optionName": "Default" }, { "option": "Long", "optionName": "Long one" }] }] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("configured-variable.noshape"), &doc, Default::default()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok") && s.problems.is_empty(), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let volume = |t: &mut Translator| t.call("query_parts", json!({})).unwrap()["parts"][0]["volume"].as_f64().unwrap();
    let pi = std::f64::consts::PI;
    assert!((volume(&mut t) - pi * 25.0 * 10.0).abs() < 1e-3, "Default: 10 mm");
    t.call("config_activate", json!({ "values": { "List_abc": "Long" } })).unwrap();
    assert!((volume(&mut t) - pi * 25.0 * 30.0).abs() < 1e-3, "Long: 30 mm");
}

/// Stale references live ignores name nothing (c2-config-parts-pulleys): a feature list's id of a feature deleted from
/// the document (the feature beside it is still mirrored), and a hidden parameter's query no entity answers (a Blind
/// Extrude's up-to face).
#[test]
fn stale_references_live_ignores_name_nothing() {
    let doc = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JCC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…FrontplaneOp…\",id);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.02, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "endBoundEntityFace", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JZZ"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…gone…\",id);" }] }] },
        { "btType": "BTMFeature-134", "featureType": "mirror", "featureId": "FM1", "name": "Mirror 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "patternType", "value": "FEATURE" },
            { "btType": "BTMParameterFeatureList-1749", "parameterId": "instanceFunction", "featureIds": ["FE1", "Fgone"] },
            { "btType": "BTMParameterQueryList-148", "parameterId": "mirrorPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("deleted-feature-list.noshape"), &doc, Default::default()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok") && s.problems.is_empty(), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let parts = t.call("query_parts", json!({})).unwrap();
    let volume: f64 = parts["parts"].as_array().unwrap().iter().filter_map(|p| p["volume"].as_f64()).sum();
    assert!((volume - 2.0 * std::f64::consts::PI * 25.0 * 10.0).abs() < 1e-3, "the cylinder and its mirror: {parts}");
}

/// A List configuration input with its configured values (an Extrude's depth, a sketch's diameter): built under
/// live's ids, the default as live's, each configuration's values set (asm-welding-config's Part 8 instances at
/// Circle1in…: their mates' connectors are on the configured circle).
#[test]
fn a_list_configuration_and_its_configured_values_are_built() {
    let configured = |id: &str, values: &[(&str, &str)]| {
        json!({ "btType": "BTMParameterConfigured-2222", "parameterId": id, "configurationParameterId": "List_abc",
            "values": values.iter().map(|(o, v)| json!({ "btType": "BTMConfiguredValueByEnum-1923", "enumName": "List_abc_conf", "enumValue": o,
                "value": { "btType": "BTMParameterQuantity-147", "parameterId": "", "expression": v } })).collect::<Vec<_>>() })
    };
    let doc = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "DIAMETER", "parameters": [{ "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "c1" }, configured("length", &[("Default", "10 mm"), ("Long", "20 mm")])] }] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            configured("depth", &[("Default", "10 mm"), ("Long", "30 mm")])] }
    ], "configuration": { "configurationParameters": [{ "btType": "BTMConfigurationParameterEnum-105", "parameterId": "List_abc", "parameterName": "Size", "defaultValue": "Default",
        "options": [{ "option": "Default", "optionName": "Default" }, { "option": "Long", "optionName": "Long one" }] }] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("list-configuration.noshape"), &doc, Default::default()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok") && s.problems.is_empty(), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let volume = |t: &mut Translator| t.call("query_parts", json!({})).unwrap()["parts"][0]["volume"].as_f64().unwrap();
    let pi = std::f64::consts::PI;
    assert!((volume(&mut t) - pi * 25.0 * 10.0).abs() < 1e-3, "Default: Ø10 × 10 mm");
    t.call("config_activate", json!({ "values": { "List_abc": "Long" } })).unwrap();
    assert!((volume(&mut t) - pi * 100.0 * 30.0).abs() < 1e-3, "Long: Ø20 × 30 mm");
}

/// Live's lines are at the configuration its sketches were fetched at (sketches.json's capturedConfiguration, the
/// inputs' defaults), not the workspace's current one: a configuration variable takes the captured value
/// (c2-config-parts-pulleys at 24 teeth, its workspace at 26).
#[test]
fn a_configuration_variable_takes_the_captured_configurations_value() {
    let doc = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "#Len" }] }
    ], "configuration": {
        "configurationParameters": [{ "btType": "BTMConfigurationParameterQuantity-1826", "parameterId": "Len", "quantityType": "LENGTH",
            "rangeAndDefault": { "units": "millimeter", "defaultValue": 20, "minValue": 1, "maxValue": 100 } }],
        "currentConfiguration": [{ "btType": "BTMParameterQuantity-147", "parameterId": "Len", "expression": "30 mm" }] },
      "sketchBodies": { "capturedConfiguration": "Len=20 mm", "sketches": [] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("captured-configuration.noshape"), &doc, Default::default()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let volume = t.call("query_parts", json!({})).unwrap()["parts"][0]["volume"].as_f64().unwrap();
    assert!((volume - std::f64::consts::PI * 25.0 * 20.0).abs() < 1e-3, "{volume} mm³: Ø10 × 20 mm, live's captured 20 mm, not the workspace's 30");
}

/// A configured document's sketch is drawn where live solved it at the captured configuration (sketches.json), not
/// as stored at the workspace's (c2-config-parts-links' Sketch 1, stored at pitch 03B, built at 05B).
#[test]
fn a_configured_sketch_is_drawn_at_lives_captured_solve() {
    let doc = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "query=qCompressed(1.0,\"%B5$QueryM4S…TopplaneOp…\",id);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "centerId": "c1.center", "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] }
    ], "configuration": { "configurationParameters": [{ "btType": "BTMConfigurationParameterEnum-105", "parameterId": "Pitch", "defaultValue": "_05B", "options": [{ "option": "_03B" }, { "option": "_05B" }] }],
        "currentConfiguration": [{ "btType": "BTMParameterEnum-145", "parameterId": "Pitch", "value": "_03B" }] },
      "sketchBodies": { "capturedConfiguration": "Pitch=_05B", "sketches": [{ "featureId": "FS1", "geomEntities": [
          { "id": "c1", "entityType": "circle", "center": [0.0, 0.0], "radius": 0.008 },
          { "id": "c1.center", "entityType": "point", "point": [0.0, 0.0] }] }] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("captured-solve.noshape"), &doc, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let circle = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "circle").cloned().unwrap_or_default();
    assert_eq!(circle["radius"], json!(8.0), "{g}");
}

/// A refs.jsonl line names every parameter live evaluated it for: one (`parameter`) or several (`parameters`, when two
/// of a feature's queries name the same entity: Delete part's entities and nonCompositeEntities, an extrude's two end
/// faces up to one face); each of those parameters gets it.
#[test]
fn a_live_reference_for_two_parameters_serves_both() {
    let r = parse_refs(concat!(
        r#"{"index": 5, "id": "JHD", "kind": "BODY", "parameters": ["entities", "nonCompositeEntities"]}"#,
        "\n",
        r#"{"index": 6, "id": "JHH", "kind": "FACE", "parameter": "endBoundEntityFace"}"#
    ));
    assert_eq!(r[&(5, "JHD".to_string())].parameters, ["entities", "nonCompositeEntities"]);
    assert_eq!(r[&(6, "JHH".to_string())].parameters, ["endBoundEntityFace"]);
}

/// A Derived feature from a Part Studio fetched beside the document (derived/<element>/): that studio built in a
/// tab of ours first, the feature taking our part for live's part id (cf-sheet-metal-hem's Derived 1).
#[test]
fn a_derived_feature_takes_its_part_from_its_source_built_in_a_tab() {
    let (source, mut live, refs) = block_model();
    live.last_mut().unwrap()["parts"][0]["partId"] = json!("JbD");
    let derived = json!({ "btType": "BTMFeature-134", "featureType": "importDerived", "featureId": "FD1", "name": "Derived 1", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "parts", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JbD"] }] },
        { "btType": "BTMParameterDerived-864", "parameterId": "buildFunction", "namespace": "dother::vversion::e0c79ad99a48b2ad4f5e01a78::mmicro" }] });
    let doc = json!({ "features": [derived], "derivedSources": { "0c79ad99a48b2ad4f5e01a78": { "doc": source, "live": live, "refs": refs } } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("derived-source.noshape"), &doc, Default::default()).unwrap();
    let s = t.step(0);
    assert!(s.ours.is_some() && !s.problems.iter().any(|p| p.contains("not built")), "{:?}", s.problems);
    let p = t.call("query_parts", json!({ "tab": "Part Studio 1" })).unwrap();
    assert_eq!(p["parts"].as_array().map(Vec::len), Some(1), "{p}");
    assert_eq!((p["parts"][0]["faces"].as_u64(), p["parts"][0]["edges"].as_u64()), (Some(8), Some(17)), "{p}");
}

/// A Derived picking its source's sketch (`qCreatedBy(<sketch>, BODY)`) brings it in, and a region live names as the
/// Derived's is that sketch's (asm-keyboard-pattern studio 2bb133: Plane 2 offset from Derived 1's sketch region).
#[test]
fn a_derived_sketch_is_brought_in_and_its_regions_found() {
    let (source, mut live, refs) = block_model();
    live.last_mut().unwrap()["parts"][0]["partId"] = json!("JbD");
    let derived = json!({ "btType": "BTMFeature-134", "featureType": "importDerived", "featureId": "FD1", "name": "Derived 1", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "parts", "queries": [
            { "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "BODY", "deterministicIds": ["JGD", "JGH"] },
            { "btType": "BTMIndividualQuery-138", "deterministicIds": ["JbD"] }] },
        { "btType": "BTMParameterDerived-864", "parameterId": "buildFunction", "namespace": "dother::vversion::e0c79ad99a48b2ad4f5e01a78::mmicro" }] });
    let plane = json!({ "btType": "BTMFeature-134", "featureType": "cPlane", "featureId": "FP2", "name": "Plane 2", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["KR"] }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "cplaneType", "value": "OFFSET" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "offset", "expression": "5 mm" }] });
    let doc = json!({ "features": [derived, plane], "derivedSources": { "0c79ad99a48b2ad4f5e01a78": { "doc": source, "live": live, "refs": refs } } });
    let region = r#"{"index": 1, "id": "KR", "kind": "SKETCH_REGION", "point": [0.0303212, 0.02, 0.0], "measure": 0.00234973452, "sketchFeatureId": "FD1"}"#;
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("derived-sketch.noshape"), &doc, parse_refs(region)).unwrap();
    let d = t.step(0);
    assert_eq!(d.status.as_deref(), Some("Ok"), "{:?}", d.problems);
    let p = t.step(1);
    assert_eq!(p.status.as_deref(), Some("Ok"), "{:?} {:?}", p.message, p.problems);
}

/// An assembly Mirror's "<Part Studio>-Mirrored" studio: its one Derived mirror takes the source Part Studio (fetched
/// beside it) and mirrors its parts through its Top plane, named "<part>-Mirrored" (asm-corexy's fc2fa8 / 9e085d).
#[test]
fn a_derived_mirror_mirrors_its_source() {
    let (source, live, refs) = block_model();
    let mirror = json!({ "btType": "BTMFeature-134", "featureType": "derivedMirror", "featureId": "derivedFeature", "name": "Derived mirror", "parameters": [
        { "btType": "BTMParameterReferencePartStudio-3302", "parameterId": "partStudio", "namespace": "e0c79ad99a48b2ad4f5e01a78::mmicro" }] });
    let doc = json!({ "features": [mirror], "derivedSources": { "0c79ad99a48b2ad4f5e01a78": { "doc": source, "live": live, "refs": refs } } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("derived-mirror.noshape"), &doc, Default::default()).unwrap();
    let d = t.step(0);
    assert_eq!(d.status.as_deref(), Some("Ok"), "{:?} {:?}", d.message, d.problems);
    let parts = t.call("query_parts", json!({})).unwrap();
    let names: Vec<&str> = parts["parts"].as_array().unwrap().iter().filter_map(|p| p["name"].as_str()).collect();
    assert!(!names.is_empty() && names.iter().all(|n| n.ends_with("-Mirrored")), "{parts}");
}

/// A sketch constraint to model geometry live no longer finds (its external query empty): ours points at nothing
/// too, so the sketch is live's WARNING "Some external references are missing." (clamp-guillem's Boceto 6,
/// train-joe's Sketch 2), its geometry where it was.
#[test]
fn a_missing_external_reference_warns_as_live() {
    let (mut features, _, refs) = block_model();
    let gone = json!({ "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "parameters": [
        { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "r0.start" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": [""], "queryString": "" }] }] });
    features["features"][0]["constraints"].as_array_mut().unwrap().push(gone);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("missing-external.noshape"), &features, parse_refs(&refs)).unwrap();
    let s = t.step(0);
    assert_eq!((s.status.as_deref(), s.message.as_deref()), (Some("Warning"), Some("Some external references are missing.")), "{:?}", s.problems);
    assert!(!s.problems.iter().any(|p| p.contains("external geometry")), "{:?}", s.problems);
}

/// A query text's qContainsPoint over a sketch's vertices at a point no vertex lies on (c2-cov2-isocline-query-tag's
/// Tag 1: its alignment point at the profile's middle) finds nothing, as live's: not the part's nearest corner, which
/// made the Tag's check fail ("Custom alignment points must be in the selected profile sketch.").
#[test]
fn a_vertex_query_at_a_point_no_vertex_lies_on_finds_nothing() {
    let (mut features, _, mut refs) = block_model();
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let mut profile = features["features"][0].clone();
    profile["featureId"] = json!("FS2");
    profile["name"] = json!("Profile");
    profile["entities"] = json!([line("p0", (0.1, 0.0), (0.12, 0.0)), line("p1", (0.12, 0.0), (0.12, 0.01)), line("p2", (0.12, 0.01), (0.1, 0.01)), line("p3", (0.1, 0.01), (0.1, 0.0))]);
    profile["constraints"] = json!([]);
    let tag = json!({ "btType": "BTMFeature-134", "featureType": "tag", "featureId": "FT1", "name": "Tag 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "tagPurpose", "enumName": "TagPurpose", "value": "FRAME" },
        { "btType": "BTMParameterFeatureList-1749", "parameterId": "sketch", "featureIds": ["FS2"] },
        { "btType": "BTMParameterQueryList-148", "parameterId": "alignmentPoints", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": [],
            "queryString": "query=qContainsPoint(qCreatedBy(makeId(\"FS2\"), EntityType.VERTEX), vector(110,5,0) * millimeter);" }] },
        { "btType": "BTMParameterString-149", "parameterId": "standard", "value": "Custom" },
        { "btType": "BTMParameterString-149", "parameterId": "description", "value": "20 x 10 bar" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "showDefaultAlignmentPoints", "value": true }] });
    features["features"].as_array_mut().unwrap().extend([profile, tag]);
    refs.push('\n');
    refs.push_str(&json!({ "index": 3, "id": "JDC", "kind": "PLANE", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] }).to_string());
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("vertex-query-nothing.noshape"), &features, parse_refs(&refs)).unwrap();
    for k in 0..4 {
        let s = t.step(k);
        assert_eq!(s.status.as_deref(), Some("Ok"), "{}: {:?} {:?}", s.name, s.message, s.problems);
    }
    let s = t.step(4);
    assert_eq!(s.status.as_deref(), Some("Ok"), "{:?} {:?}", s.message, s.problems);
}

/// A Concentric of a circle's centre to model geometry live no longer finds (asm-hand-drill-pinslot 7ed710's Sketch 7):
/// the centre points at nothing, so the sketch warns as live's.
#[test]
fn a_concentric_to_a_missing_external_reference_warns_as_live() {
    let (mut features, _, refs) = block_model();
    let gone = json!({ "btType": "BTMSketchConstraint-2", "constraintType": "CONCENTRIC", "entityId": "cc", "parameters": [
        { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "c1.center" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": [""], "queryString": "" }] }] });
    features["features"][0]["constraints"].as_array_mut().unwrap().push(gone);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("missing-concentric.noshape"), &features, parse_refs(&refs)).unwrap();
    let s = t.step(0);
    assert_eq!((s.status.as_deref(), s.message.as_deref()), (Some("Warning"), Some("Some external references are missing.")), "{:?}", s.problems);
    assert!(!s.problems.iter().any(|p| p.contains("external geometry")), "{:?}", s.problems);
}

/// A sketch constraint's model query live's fetch gives no ids for (c2-hunting-knife's co-edge queries): the ids
/// live's refs line gives for that constraint and parameter (refs.jsonl `constraintId`, `parameter`).
#[test]
fn a_constraints_model_query_without_ids_takes_the_ids_of_its_refs_line() {
    let (mut features, _, mut refs) = block_model();
    let point = json!({ "btType": "BTMSketchPoint-158", "entityId": "p0", "isConstruction": false, "x": 0.06, "y": 0.0 });
    let coincident = json!({ "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "entityId": "pc", "parameters": [
        { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "p0" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=qCompressed(1.0,\"%B5$unread\",id);" }] }] });
    let mut sketch = features["features"][0].clone();
    sketch["featureId"] = json!("FS2");
    sketch["name"] = json!("Sketch 2");
    sketch["entities"] = json!([point]);
    sketch["constraints"] = json!([coincident]);
    features["features"].as_array_mut().unwrap().push(sketch);
    for (id, constraint) in [("JHv", "pc"), ("JHw", "other")] {
        let at = if id == "JHv" { [0.06, 0.0, 0.0] } else { [0.0, 0.04, 0.0] };
        refs.push_str(&format!("\n{}", json!({ "index": 3, "id": id, "kind": "VERTEX", "point": at, "constraintId": constraint, "parameter": "externalSecond" })));
    }
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("constraint-refs.noshape"), &features, parse_refs(&refs)).unwrap();
    let s = (0..4).map(|k| t.step(k)).last().unwrap();
    assert!(!s.problems.iter().any(|p| p.contains("external geometry")), "{:?}", s.problems);
    let g = t.call("sketch_get", json!({ "sketch": s.ours.clone().unwrap() })).unwrap();
    let to_vertex = |c: &Value| c["type"] == "Coincident" && c["entities"][1].as_str().is_some_and(|e| e.starts_with("vertex:"));
    assert!(g["constraints"].as_array().is_some_and(|c| c.iter().filter(|c| to_vertex(c)).count() == 1), "{g} {:?}", s.problems);
}

/// A negative angle from a model edge (infento's Sketch 7, -13 deg): live's flip, done; the line stays where live
/// solved it, whichever side of the edge it leans to and whichever end it is drawn from.
#[test]
fn a_negative_angle_to_a_model_edge_keeps_the_line_where_live_solved_it() {
    for (n, (degrees, value)) in [(-13.0_f64, "-13 deg"), (13.0, "-13 deg"), (167.0, "-13 deg"), (-13.0, "13 deg"), (-13.0, "-167 deg")].into_iter().enumerate() {
        let (mut features, _, mut refs) = block_model();
        let (y, x) = degrees.to_radians().sin_cos();
        let mut sketch = features["features"][0].clone();
        sketch["featureId"] = json!("FS2");
        sketch["name"] = json!("Sketch 2");
        sketch["entities"] = json!([{ "btType": "BTMSketchCurveSegment-155", "entityId": "l", "isConstruction": false, "startParam": 0.0, "endParam": 0.03,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": 0.02, "pntY": 0.01, "dirX": x, "dirY": y } }]);
        sketch["constraints"] = json!([{ "btType": "BTMSketchConstraint-2", "constraintType": "ANGLE", "entityId": "an", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "externalFirst", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["JHx"] }] },
            { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "l" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "angle", "expression": value }] }]);
        features["features"].as_array_mut().unwrap().push(sketch);
        refs.push_str(&format!("\n{}", json!({ "index": 3, "id": "JHx", "kind": "EDGE", "point": [0.03, 0.0, 0.0], "direction": [1.0, 0.0, 0.0], "constraintId": "an", "parameter": "externalFirst" })));
        let mut ctx = Ctx::new();
        let mut t = Translator::open(&mut ctx, &scratch(&format!("negative-angle-{n}.noshape")), &features, parse_refs(&refs)).unwrap();
        let s = (0..4).map(|k| t.step(k)).last().unwrap();
        assert!(!s.problems.iter().any(|p| p.contains("ANGLE") || p.contains("taken back")), "{degrees} {value}: {:?}", s.problems);
        let g = t.call("sketch_get", json!({ "sketch": s.ours.unwrap() })).unwrap();
        assert!(g["constraints"].as_array().is_some_and(|c| c.iter().any(|c| c["type"] == "Angle")), "{degrees} {value}: {g}");
    }
}

/// A Concentric between an arc's centre and a line's end (learning-center-frank's Skizze 1): two points, which our
/// Concentric refuses; the arc itself takes it, its centre on the line's end.
#[test]
fn a_concentric_between_two_points_takes_the_arc_whose_centre_it_names() {
    let (mut features, _, refs) = block_model();
    let sketch = &mut features["features"][0];
    sketch["entities"] = json!([
        { "btType": "BTMSketchCurveSegment-155", "entityId": "a1", "isConstruction": false, "startParam": 0.0, "endParam": std::f64::consts::FRAC_PI_2,
          "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.01, "xCenter": 0.0, "yCenter": 0.02, "xDir": 1.0, "yDir": 0.0, "clockwise": false } },
        { "btType": "BTMSketchCurveSegment-155", "entityId": "l1", "isConstruction": false, "startParam": 0.0, "endParam": 0.02,
          "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": 0.02, "pntY": 0.02, "dirX": -1.0, "dirY": 0.0 } }]);
    sketch["constraints"] = json!([{ "btType": "BTMSketchConstraint-2", "constraintType": "CONCENTRIC", "entityId": "cc", "parameters": [
        { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "a1.center" },
        { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "l1.end" }] }]);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("concentric-points.noshape"), &features, parse_refs(&refs)).unwrap();
    let s = t.step(0);
    assert!(!s.problems.iter().any(|p| p.contains("CONCENTRIC")), "{:?}", s.problems);
    let g = t.call("sketch_get", json!({ "sketch": s.ours.clone().unwrap() })).unwrap();
    assert!(g["constraints"].as_array().is_some_and(|c| c.iter().any(|c| c["type"] == "Concentric")), "{g}");
}

/// asm-infento-subs 1dc32b's Sketch 4: two lines' ends made Concentric are one point, and an offset's flipped distance
/// (-5 mm between two arcs round one centre) is their gap: the sketch stays where live solved it, with both.
#[test]
fn two_line_ends_made_concentric_and_a_flipped_offset_distance_keep_the_sketch() {
    let (mut features, _, refs) = block_model();
    let q = std::f64::consts::FRAC_PI_2;
    let arc = |id: &str, r: f64| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": q,
        "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let line = |id: &str, d: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": 0.02,
        "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": -0.03, "pntY": -0.03, "dirX": d[0], "dirY": d[1] } });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let sketch = &mut features["features"][0];
    sketch["entities"] = json!([arc("a", 0.0858766), arc("b", 0.0808766), line("l", [1.0, 0.0]), line("m", [0.0, -1.0])]);
    sketch["constraints"] = json!([
        { "btType": "BTMSketchConstraint-2", "constraintType": "CONCENTRIC", "entityId": "c0", "parameters": [s("localFirst", "l.start"), s("localSecond", "m.start")] },
        { "btType": "BTMSketchConstraint-2", "constraintType": "DISTANCE", "entityId": "d0", "parameters": [s("localFirst", "a"), s("localSecond", "b"), s("direction", "MINIMUM"),
            { "btType": "BTMParameterQuantity-147", "parameterId": "length", "expression": "-5.0 mm" }] }]);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("concentric-ends-offset.noshape"), &features, parse_refs(&refs)).unwrap();
    let step = t.step(0);
    assert!(!step.problems.iter().any(|p| p.contains("CONCENTRIC") || p.contains("taken back")), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let ends: Vec<&Value> = g["entities"].as_array().into_iter().flatten().filter(|e| e["type"] == "line").map(|e| &e["start_point"]).collect();
    assert!(ends.len() == 2 && ends[0].is_string() && ends[0] == ends[1], "the lines share their end: {g}");
    assert!(g["constraints"].as_array().into_iter().flatten().any(|c| c["type"] == "Distance"), "{g}");
}

/// A rectangle's side two sketch fillets used up (live keeps it, zero long: c2-fan-blade-sweep's Sketch 2): the
/// rectangle's width, a DISTANCE to that side, holds as a distance to the point it is.
#[test]
fn a_distance_to_a_line_of_zero_length_is_to_its_point() {
    let line = |id: &str, p: [f64; 2], d: [f64; 2], t: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": t[0], "endParam": t[1], "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p[0], "pntY": p[1], "dirX": d[0], "dirY": d[1] } });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [
              line("r.left", [0.06, 0.013], [0.0, -1.0], [-0.013, 0.013]),
              line("r.right", [0.086, 0.013], [0.0, -1.0], [0.0, 0.0])
          ],
          "constraints": [
              { "btType": "BTMSketchConstraint-2", "constraintType": "DISTANCE", "parameters": [s("localFirst", "r.left"), s("localSecond", "r.right"), s("direction", "MINIMUM"),
                  { "btType": "BTMParameterQuantity-147", "parameterId": "length", "expression": "26 mm" }] }
          ] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("zero-line-distance.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(!step.problems.iter().any(|p| p.contains("DISTANCE")), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert!(g["constraints"].as_array().is_some_and(|c| c.iter().any(|c| c["type"] == "Distance")), "{g}");
}

#[test]
fn translates_a_sketch_extrude_and_fillet() {
    let (features, mut live, refs) = block_model();
    // Area is not given here: only what is given is compared.
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    let r = run_model("block", &features, &live, &refs);
    assert_eq!((r.matching, r.features), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    // What isn't translated is said, per feature.
    // The COINCIDENT without entities is counted, not dropped.
    assert!(r.untranslated.iter().any(|u| u.contains("constraints left to the solved geometry: 1 COINCIDENT rejected")), "{:?}", r.untranslated);
}

/// Without live's geometry a query is reported, not guessed.
#[test]
fn an_unmapped_query_is_reported() {
    let (features, live, _) = block_model();
    let r = run_model("block-norefs", &features, &live, "");
    assert!(r.untranslated.iter().any(|u| u.starts_with("Fillet 1 (fillet): entities: query not mapped (no live geometry for JHt)")), "{:?}", r.untranslated);
    assert_eq!(r.matching, 1, "the sketch on Top still builds (its plane read from the query): {:?}", r.first);
}

/// A region query in Onshape's packed form (live Extrude 1 of
/// dom/fs-pack-src: the FACE whose TOPOLOGY is sketch lines r0…r3) picks the
/// rectangle, not the circle beside it, without live's geometry.
/// Live's dom/fs-pack-src Sketch 1 (a 40 × 30 rectangle on Top, a Ø10
/// circle beside it) and Extrude 1 (10 mm of the rectangle, by its packed
/// region query), with `more` features after them.
fn pack_src_model(more: Vec<Value>) -> Value {
    let line = |id: &str, p: (f64, f64), d: (f64, f64), l: f64| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startParam": 0.0, "endParam": l, "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p.0, "pntY": p.1, "dirX": d.0, "dirY": d.1 } });
    let packed = r#"query=qCompressed(1.0,"&1f3$eJydkFFPwjAUhf/M9VFCC2PwuHUFGoXhbX3AF7KtjTQGNrui2b+3DEM0mpj40vSec79ze3uTRvBwMq5bRZJQ0LYtDqV9PhXe1ses8EVCVvSno7rGyCmofJPf54ttuJqjt96aNhknlA1DWgnaOPtm9NzVh14pLk3dGU4L4NdCjoFnCx6QvW197brPeIY8USJfB6NujOsnC51SEDohkpDBBObl0yOtl9F+MzMpm+yG79aZvJEzeD1v1QdpkHdcseWOr5VQW2mgfTG+2l8eILSk4IYY4QRjnOKMVSH8Vg9isIfG2aPHSsYgVhsUa5WRy3o47s8rhCVWqNGcs8gXmdCgkxGS6G+O/pMb/cphxOLwsfOE8e/eB3T+mcU=",id);"#;
    let mut features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FbZU2oH5hP9eBC6_0", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=qCompressed(1.0,\"%B5$QueryM4Sa$entityTypeBa$EntityTypeS4$FACESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S3.7$TopplaneOpS9$queryTypeS5$DUMMY\",id);" }] }],
          "entities": [line("r0", (0.0, 0.0), (1.0, 0.0), 0.04), line("r1", (0.04, 0.0), (0.0, 1.0), 0.03), line("r2", (0.04, 0.03), (-1.0, 0.0), 0.04), line("r3", (0.0, 0.03), (0.0, -1.0), 0.03),
                       { "btType": "BTMSketchCurve-4", "entityId": "c1", "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.06, "yCenter": 0.015, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FyUE18XOUbMicpL_0", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JGC"], "queryString": packed }] },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ] });
    features["features"].as_array_mut().unwrap().extend(more);
    features
}

#[test]
fn a_region_query_is_read_from_onshapes_packed_form() {
    let features = pack_src_model(Vec::new());
    let live = vec![json!({ "index": 1, "status": "OK", "parts": [{ "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.03 * 0.01, "bbox": { "min": [0.0, 0.0, 0.0], "max": [0.04, 0.03, 0.01] } }] })];
    let r = run_model("packed-region", &features, &live, "");
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Transform by mate connectors picking each Mate connector feature by the bodies it made (`qCreatedBy(makeId("F…"),
/// EntityType.BODY)`, as c2-cov2-transform-curvepattern-split-moveface-draft-loft's Transform connectors PLUS_Y): its
/// connector, so the block moves from the one at the origin to the one 30 mm along x (ours failed "requires two mate
/// connectors").
#[test]
fn a_transform_takes_mate_connector_features_picked_by_their_bodies() {
    let connector = |id: &str, name: &str, x: &str| json!({ "btType": "BTMMateConnector-66", "featureType": "mateConnector", "featureId": id, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "originType", "value": "ON_ENTITY" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "originQuery", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["IB"] }] },
        { "btType": "BTMParameterBoolean-144", "parameterId": "transform", "value": true },
        { "btType": "BTMParameterQuantity-147", "parameterId": "translationX", "expression": x }] });
    let by_body = |id: &str| json!([{ "btType": "BTMIndividualQuery-138", "queryString": format!("query=qCreatedBy(makeId(\"{id}\"), EntityType.BODY);") }]);
    let transform = json!({ "btType": "BTMFeature-134", "featureType": "transform", "featureId": "FT1", "name": "Transform 1", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=qCreatedBy(id + \"FyUE18XOUbMicpL_0\", EntityType.BODY);" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "transformType", "value": "TRANSFORM_MATE_CONNECTORS" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "baseConnector", "queries": by_body("FMC1") },
        { "btType": "BTMParameterQueryList-148", "parameterId": "destinationConnector", "queries": by_body("FMC2") },
        { "btType": "BTMParameterEnum-145", "parameterId": "secondaryAxisType", "value": "PLUS_X" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "makeCopy", "value": false }] });
    let features = pack_src_model(vec![connector("FMC1", "Mate connector 1", "0 mm"), connector("FMC2", "Mate connector 2", "30 mm"), transform]);
    let part = |x0: f64| json!({ "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.03 * 0.01, "bbox": { "min": [x0, 0.0, 0.0], "max": [x0 + 0.04, 0.03, 0.01] } });
    let live = vec![json!({ "index": 1, "status": "OK", "parts": [part(0.0)] }), json!({ "index": 4, "status": "OK", "parts": [part(0.03)] })];
    let r = run_model("transform-connectors", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A Ruled surface on another's edge ruled from a sketch line's start, tangent to its face ruled from the line (packed
/// `SWEPT_EDGE` / `SWEPT_FACE` of `<feature>.….patch`, deterministic ids empty) is ruled on those, not on the sketch's
/// point and line the queries were derived from (c2-surf-intro-mutualtrim's re-saved Ruled surface 3: "A selected
/// sketch entity no longer exists").
#[test]
fn a_ruled_surface_on_anothers_swept_edge_is_ruled_on_that_edge() {
    let packed = |s: &str| format!("query=qCompressed(1.0,\"{s}\",id);");
    let q = |id: &str, ids: &[&str], text: String| json!({ "btType": "BTMParameterQueryList-148", "parameterId": id, "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ids, "queryString": text }] });
    let e = |id: &str, v: &str| json!({ "btType": "BTMParameterEnum-145", "parameterId": id, "value": v });
    let n = |id: &str, v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let line = packed("%B5$QueryM5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FbZU2oH5hP9eBC6_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdS2$r0");
    let swept_edge = packed("%B5$QueryM6S13$derivedFromVerticesA1C0M5Sa$entityTypeBa$EntityTypeS6$VERTEXSb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FbZU2oH5hP9eBC6_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdS2.5$r0startS12$disambiguationDataA1M2Sb$derivedFromA1C0M5R1C3S4$EDGER3R4R5R7R8R9RaEfS12$disambiguationTypeS13$EXTERNAL_DEPENDENCYR1R10R3R4R5C8A1S11.1.-18.5$FRuledSynthOne1_2*patchR8Sa$SWEPT_EDGE");
    let swept_face = packed("%B5$QueryM6S10$derivedFromEdgesA1C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FbZU2oH5hP9eBC6_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdS2$r0S12$disambiguationDataA1M2Sb$derivedFromRdS12$disambiguationTypeS13$EXTERNAL_DEPENDENCYR1C3S4$FACER3R4R5C8A1S11.1.-16.5$FRuledSynthOne1_2*patchR8Sa$SWEPT_FACE");
    let ruled = |id: &str, name: &str, ty: &str, edges: Value, faces: Value| {
        json!({ "btType": "BTMFeature-134", "featureType": "ruledSurface", "featureId": id, "name": name, "parameters": [
            e("surfaceOperationType", "NEW"), edges, e("ruledType", ty), n("angle", "0 deg"), n("distance", "10 mm"), faces] })
    };
    let top = packed("%B5$QueryM4Sa$entityTypeBa$EntityTypeS4$FACESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S3.7$TopplaneOpS9$queryTypeS5$DUMMY");
    let mut features = pack_src_model(vec![
        // Along Top's normal from the sketch line at y 0: a 40 x 10 mm strip.
        ruled("FRuledSynthOne1_2", "Ruled surface 1", "ALIGNED_WITH_VECTOR", q("edges", &[], line), q("axis", &[], top)),
        // Tangent to that strip from its edge at x 0: a 10 x 10 mm square beside it.
        ruled("FRuledSynthTwo3_2", "Ruled surface 3", "TANGENT", q("edges", &[], swept_edge), q("referenceFaces", &[], swept_face)),
    ]);
    features["sketches"] = json!({ "sketches": [{ "featureId": "FbZU2oH5hP9eBC6_0", "transformMatrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] }] });
    let sheet = |name: &str, area: f64| json!({ "name": name, "bodyType": "SHEET", "faces": 1, "edges": 4, "vertices": 4, "area": area });
    let block = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.03 * 0.01 });
    let live = vec![
        json!({ "index": 2, "status": "OK", "parts": [block.clone(), sheet("Surface 1", 4e-4)] }),
        json!({ "index": 3, "status": "OK", "parts": [block, sheet("Surface 1", 4e-4), sheet("Surface 2", 1e-4)] }),
    ];
    let r = run_model("ruled-swept-edge", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A live body id resolved once keeps that part of ours while its box is about as near live's as another's
/// (c2-surf-workshop-singularities' Thicken - Successful went to the problem loft beside the sheet live thickened): two
/// blocks 10 and 10.2 mm tall in one place; Transform 1 lifts the first 0.1 mm, Transform 2 moves the same body 50 mm
/// along x where live's box is a little nearer the taller block.
#[test]
fn a_live_body_keeps_the_part_it_was_resolved_to() {
    let q = |id: &str, ids: &[&str]| json!({ "btType": "BTMParameterQueryList-148", "parameterId": id, "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ids, "queryString": "" }] });
    let n = |id: &str, v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let e = |id: &str, v: &str| json!({ "btType": "BTMParameterEnum-145", "parameterId": id, "value": v });
    let line = |id: &str, p: (f64, f64), d: (f64, f64), l: f64| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startParam": 0.0, "endParam": l, "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p.0, "pntY": p.1, "dirX": d.0, "dirY": d.1 } });
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=qCompressed(1.0,\"%B5$QueryM4Sa$entityTypeBa$EntityTypeS4$FACESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S3.7$TopplaneOpS9$queryTypeS5$DUMMY\",id);" }] }]);
    let features = pack_src_model(vec![
        json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": top, "constraints": [],
            "entities": [line("s0", (0.0, 0.0), (1.0, 0.0), 0.04), line("s1", (0.04, 0.0), (0.0, 1.0), 0.03), line("s2", (0.04, 0.03), (-1.0, 0.0), 0.04), line("s3", (0.0, 0.03), (0.0, -1.0), 0.03)] }),
        json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE2", "name": "Extrude 2", "parameters": [
            e("operationType", "NEW"),
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JR2"], "featureId": "FS2" }] },
            n("depth", "10.2 mm")] }),
        json!({ "btType": "BTMFeature-134", "featureType": "transform", "featureId": "FT1", "name": "Transform 1", "parameters": [q("entities", &["JB"]), e("transformType", "TRANSLATION_3D"), n("dz", "0.1 mm")] }),
        json!({ "btType": "BTMFeature-134", "featureType": "transform", "featureId": "FT2", "name": "Transform 2", "parameters": [q("entities", &["JB"]), e("transformType", "TRANSLATION_3D"), n("dx", "50 mm")] }),
    ]);
    let refs = [
        json!({ "index": 3, "id": "JR2", "kind": "SKETCH_REGION", "point": [0.02, 0.015, 0.0], "measure": 0.0012 }),
        json!({ "index": 4, "id": "JB", "kind": "BODY", "box": [[0.0, 0.0, 0.0], [0.04, 0.03, 0.01]], "point": [0.02, 0.015, 0.005] }),
        json!({ "index": 5, "id": "JB", "kind": "BODY", "box": [[0.0, 0.0, 0.00003], [0.04, 0.03, 0.0102]], "point": [0.02, 0.015, 0.0051] }),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    let block = |name: &str, volume: f64, lo: [f64; 3], hi: [f64; 3]| json!({ "name": name, "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": volume, "bbox": { "min": lo, "max": hi } });
    let live = vec![json!({ "index": 5, "status": "OK", "parts": [
        block("Part 1", 1.2e-5, [0.05, 0.0, 0.0001], [0.09, 0.03, 0.0101]),
        block("Part 2", 1.224e-5, [0.0, 0.0, 0.0], [0.04, 0.03, 0.0102]),
    ] })];
    let r = run_model("live-body-kept", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A Composite part feature's part named as Onshape packs it (a DUMMY query of the BODY its opCreateCompositePart
/// made: asm-infento-subs' studio 1dc32b, Transform 16 / 17 / 23 / 24 / 46 and Mirror 4) is ours of that feature, no
/// live geometry needed: the Transform moves it 10 mm up.
#[test]
fn a_composite_parts_packed_query_is_its_part() {
    let q = |id: &str, s: &str| json!({ "btType": "BTMParameterQueryList-148", "parameterId": id, "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": format!("query=qCompressed(1.0,\"{s}\",id);") }] });
    let swept = "%B5$QueryM4Sa$entityTypeBa$EntityTypeS4$BODYSb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.9$FyUE18XOUbMicpL_0opExtrudeS9$queryTypeSa$SWEPT_BODY";
    let composite = "%B5$QueryM4Sa$entityTypeBa$EntityTypeS4$BODYSb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S3.15$FC1opCreateCompositePartS9$queryTypeS5$DUMMY";
    let features = pack_src_model(vec![
        json!({ "btType": "BTMFeature-134", "featureType": "compositePart", "featureId": "FC1", "name": "Composite part 1", "parameters": [q("bodies", swept)] }),
        json!({ "btType": "BTMFeature-134", "featureType": "transform", "featureId": "FT1", "name": "Transform 1", "parameters": [
            q("entities", composite),
            { "btType": "BTMParameterEnum-145", "parameterId": "transformType", "value": "TRANSLATION_3D" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "dz", "expression": "10 mm" }] }),
    ]);
    let r = run_model("packed-composite", &features, &[], "");
    assert!(r.untranslated.is_empty(), "{:?}", r.untranslated);
}

/// qSketchRegion(…, true) leaves out a hole a line joins to the outline (asm-isaac-ball a04711's Extrude 1: a line from
/// the hole's centre to the slot's end): the disc is inside the plate's region, though no hole of its loops.
#[test]
fn a_hole_a_line_joins_to_the_outline_is_no_region_of_the_outer_ones() {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [line("r0", (0.0, 0.0), (0.06, 0.0)), line("r1", (0.06, 0.0), (0.06, 0.04)), line("r2", (0.06, 0.04), (0.0, 0.04)), line("r3", (0.0, 0.04), (0.0, 0.0)),
                       { "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.015, "yCenter": 0.02, "xDir": 1.0, "yDir": 0.0, "clockwise": false } },
                       line("l1", (0.015, 0.02), (0.0, 0.02))],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "queryString": "query = qSketchRegion(id + \"FS\", true);" }] },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("hole-joined-to-outline.noshape"), &features, HashMap::new()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let mass = t.call("query_mass_properties", json!({})).unwrap();
    let volume = (60.0 * 40.0 - std::f64::consts::PI * 4.0 * 4.0) * 10.0;
    assert!((mass["volume"].as_f64().unwrap() - volume).abs() < 1e-6 * volume, "{mass}");

    // A circle the outline runs along at a corner (a04711's Extrude 4) is no hole: its disc is extruded too.
    let mut features = features;
    features["features"][0]["entities"] = json!([line("r0", (0.0, 0.0), (0.06, 0.0)), line("r1", (0.06, 0.0), (0.06, 0.036)), line("r2", (0.056, 0.04), (0.0, 0.04)), line("r3", (0.0, 0.04), (0.0, 0.0)),
        { "btType": "BTMSketchCurve-4", "entityId": "c2", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.06, "yCenter": 0.04, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }]);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("circle-at-a-corner.noshape"), &features, HashMap::new()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let mass = t.call("query_mass_properties", json!({})).unwrap();
    let volume = (60.0 * 40.0 + 0.75 * std::f64::consts::PI * 4.0 * 4.0) * 10.0;
    assert!((mass["volume"].as_f64().unwrap() - volume).abs() < 1e-6 * volume, "{mass}");

    // The hole cut in two by an upright line drawn on through it (Infento 1dc32b's Extrude 12): neither half is extruded.
    features["features"][0]["entities"] = json!([line("r0", (0.0, 0.0), (0.06, 0.0)), line("r1", (0.06, 0.0), (0.06, 0.04)), line("r2", (0.06, 0.04), (0.0, 0.04)), line("r3", (0.0, 0.04), (0.0, 0.0)),
        { "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.015, "yCenter": 0.02, "xDir": 1.0, "yDir": 0.0, "clockwise": false } },
        line("l1", (0.015, 0.03), (0.015, 0.0))]);
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("hole-cut-by-a-line.noshape"), &features, HashMap::new()).unwrap();
    for k in 0..t.len() {
        let s = t.step(k);
        assert!(s.ours.is_some() && s.status.as_deref() == Some("Ok"), "{}: {:?} {:?} {:?}", s.name, s.status, s.message, s.problems);
    }
    let mass = t.call("query_mass_properties", json!({})).unwrap();
    let volume = (60.0 * 40.0 - std::f64::consts::PI * 4.0 * 4.0) * 10.0;
    assert!((mass["volume"].as_f64().unwrap() - volume).abs() < 1e-6 * volume, "{mass}");
}

/// An extrude live stores as its whole sketch takes the regions a new size gives the sketch: an upright line that
/// stops short of a plate's far side cuts it in two once the plate is less high.
#[test]
fn a_whole_sketch_keeps_every_region_a_new_size_makes() {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    for (inner, region) in [
        (true, json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS", "queryString": "query = qSketchRegion(id + \"FS\", true);" })),
        (true, json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS", "filterInnerLoops": true })),
        (false, json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS", "queryString": "query = qSketchRegion(id + \"FS\", false);" })),
    ] {
        let mut entities = vec![line("r0", (0.0, 0.0), (0.06, 0.0)), line("r1", (0.06, 0.0), (0.06, 0.04)), line("r2", (0.06, 0.04), (0.0, 0.04)), line("r3", (0.0, 0.04), (0.0, 0.0)), line("cut", (0.02, -0.01), (0.02, 0.03))];
        if inner {
            entities.push(json!({ "btType": "BTMSketchCurve-4", "entityId": "hole", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.045, "yCenter": 0.01, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }));
        }
        let features = json!({ "features": [
            { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
              "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
              "entities": entities, "constraints": [] },
            { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE", "name": "Extrude 1", "parameters": [
                { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [region] },
                { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
        ] });
        let mut ctx = Ctx::new();
        let mut t = Translator::open(&mut ctx, &scratch("whole-sketch.noshape"), &features, HashMap::new()).unwrap();
        let steps: Vec<_> = (0..t.len()).map(|k| t.step(k)).collect();
        assert!(steps.iter().all(|s| s.status.as_deref() == Some("Ok") && s.problems.is_empty()), "{:?}", steps.iter().map(|s| (&s.status, &s.problems)).collect::<Vec<_>>());
        let sketch = steps[0].ours.clone().unwrap();
        let hole = if inner { std::f64::consts::PI * 16.0 } else { 0.0 };
        let volume = |t: &mut Translator| t.call("query_mass_properties", json!({})).unwrap()["volume"].as_f64().unwrap();
        let (drawn, want) = (volume(&mut t), (60.0 * 40.0 - hole) * 10.0);
        assert!((drawn - want).abs() < 1e-6 * want, "{drawn} for {want}");

        let g = t.call("sketch_get", json!({ "sketch": sketch })).unwrap();
        let cut = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "line" && e["start"] == json!([20.0, -10.0])).unwrap()["id"].clone();
        t.call("sketch_delete", json!({ "sketch": sketch, "entities": [cut] })).unwrap();
        t.call("sketch_draw", json!({ "sketch": sketch, "tool": "line", "points": [[20.0, -10.0], [20.0, 50.0]] })).unwrap();
        let (cut_in_two, regions) = (volume(&mut t), t.call("sketch_get", json!({ "sketch": sketch })).unwrap()["regions"].as_array().unwrap().iter().filter(|r| r["inner"] != true).count());
        assert_eq!(regions, 2);
        assert!((cut_in_two - want).abs() < 1e-6 * want, "{region}: {cut_in_two} for {want}");
    }
}

/// An ellipse (Onshape's BTCurveGeometryEllipse) extruded: π·a·b·h.
#[test]
fn an_ellipse_is_rebuilt() {
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Front.planeOp\",EntityType.FACE);" }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "e1", "geometry": { "btType": "BTCurveGeometryEllipse-1189", "majorRadius": 0.02, "minorRadius": 0.01, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "queryString": "query = qSketchRegion(id + \"FS\", true);" }] },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ] });
    let live = vec![json!({ "index": 1, "status": "OK", "parts": [{ "faces": 3, "edges": 2, "vertices": 0, "volume": std::f64::consts::PI * 0.02 * 0.01 * 0.01 }] })];
    let r = run_model("ellipse", &features, &live, "");
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A query live's fetch gives no ids for (c2-sm-louver's Flange 6 edges): live's evaluation of it for that feature's
/// parameter (refs.jsonl `parameter`) gives its entities.
#[test]
fn a_query_without_ids_takes_lives_evaluation_for_its_parameter() {
    let (mut features, live, refs) = block_model();
    features["features"][2]["parameters"][0]["queries"] = json!([{ "btType": "BTMIndividualQuery-138", "deterministicIds": [], "queryString": "query=qCompressed(1.0,\"&430$opaque\",id);" }]);
    let refs = refs.replace(r#""id":"JHt""#, r#""id":"JHt","parameter":"entities""#);
    assert!(refs.contains(r#""parameter":"entities""#), "{refs}");
    let r = run_model("block-evaluated", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// The fillet's edge placed from the bodydetails live's line after the
/// extrude carries (no refs.jsonl line for it): of the four vertical edges,
/// the one at (60, 40).
#[test]
fn an_edge_is_placed_from_live_bodydetails() {
    let (features, mut live, refs) = block_model();
    let refs: String = refs.lines().filter(|l| !l.contains("JHt")).collect::<Vec<_>>().join("\n");
    let v = |x: f64, y: f64, z: f64| json!({ "x": x, "y": y, "z": z });
    let edge = |id: &str, x: f64, y: f64| json!({ "id": id, "curve": { "type": "LINE" }, "geometry": { "midPoint": v(x, y, 0.01), "length": 0.02 } });
    live[1]["bodies"] = json!([{ "id": "JHD", "type": "SOLID", "faces": [], "vertices": [], "edges": [edge("JHB", 0.0, 0.0), edge("JHN", 0.06, 0.0), edge("JHt", 0.06, 0.04), edge("JHp", 0.0, 0.04)] }]);
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    let r = run_model("block-bodies", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Live splits the block's 60 mm top edge into 40.2 + 19.8 mm: both are that edge, not the 40 and 20 mm ones beside it.
#[test]
fn the_pieces_of_an_edge_live_splits_are_the_whole_edge() {
    let (mut features, mut live, refs) = block_model();
    features["features"][2]["parameters"][0]["queries"][0]["deterministicIds"] = json!(["JA", "JB"]);
    let piece = |id: &str, a: f64, b: f64| {
        json!({ "index": 2, "id": id, "kind": "EDGE", "curveType": "LINE", "start": [a, 0.04, 0.02], "point": [(a + b) / 2.0, 0.04, 0.02], "end": [b, 0.04, 0.02], "length": b - a }).to_string()
    };
    let refs: Vec<String> = refs.lines().filter(|l| !l.contains("JHt")).map(str::to_string).chain([piece("JA", 0.0, 0.0402), piece("JB", 0.0402, 0.06)]).collect();
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    live[2]["parts"][0]["volume"] = json!(live[1]["parts"][0]["volume"].as_f64().unwrap() - 9e-6 * (1.0 - std::f64::consts::FRAC_PI_4) * 0.06);
    let r = run_model("block-split-edge", &features, &live, &refs.join("\n"));
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Without live's geometry, Onshape's own names for an Extrude's edges are
/// read (live dom/fs-pack-src): Fillet 1's SWEPT_EDGE from r0 / r3 (the
/// vertical edge at the origin), Chamfer 1's end CAP_EDGE of r2 (the top
/// edge at y = 30).
#[test]
fn extrude_edges_are_read_from_onshapes_names() {
    let q = |id: &str, text: &str| json!({ "btType": "BTMParameterQueryList-148", "parameterId": id, "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JXX"], "queryString": text }] });
    let n = |id: &str, v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let fillet = r#"query=qCompressed(1.0,"%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS13$ORIGINAL_DEPENDENCYS9$originalsA2C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FbZU2oH5hP9eBC6_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdS2$r0C0M5R4R5R6R7R8RaRbRcRdS2$r3R4R5R6R7R8CbA1S11.9$FyUE18XOUbMicpL_0opExtrudeRbSa$SWEPT_EDGE",id);"#;
    let chamfer = r#"query=qCompressed(1.0,"%B5$QueryM6S12$disambiguationDataA1M2S12$disambiguationTypeS13$ORIGINAL_DEPENDENCYS9$originalsA1C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FbZU2oH5hP9eBC6_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdS2$r2R4R5R6R7S7$isStartFR8CbA1S11.9$FyUE18XOUbMicpL_0opExtrudeRbS8$CAP_EDGE",id);"#;
    let features = pack_src_model(vec![
        json!({ "btType": "BTMFeature-134", "featureType": "fillet", "featureId": "FpTbfjg0cxfx7cp_1", "name": "Fillet 1", "parameters": [q("entities", fillet), n("radius", "3 mm")] }),
        json!({ "btType": "BTMFeature-134", "featureType": "chamfer", "featureId": "FOsbB0EugxlexG1_1", "name": "Chamfer 1", "parameters": [q("entities", chamfer), n("width", "2 mm")] }),
    ]);
    let mm3 = 1e-9;
    let fillet_off = (9.0 - 9.0 * std::f64::consts::FRAC_PI_4) * 10.0 * mm3;
    let live = vec![
        json!({ "index": 2, "status": "OK", "parts": [{ "faces": 7, "edges": 15, "vertices": 10, "volume": 12000.0 * mm3 - fillet_off }] }),
        json!({ "index": 3, "status": "OK", "parts": [{ "faces": 8, "edges": 18, "vertices": 12, "volume": 12000.0 * mm3 - fillet_off - 80.0 * mm3, "bbox": { "min": [0.0, 0.0, 0.0], "max": [0.04, 0.03, 0.01] } }] }),
    ];
    let r = run_model("packed-names", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// An inch document (features.json `units`): a bare number is inches, so the
/// fillet's "0.11811023622" is the same 3 mm, and every measure is compared
/// in SI whatever our workspace units.
#[test]
fn an_inch_documents_bare_numbers_are_inches() {
    let (mut features, mut live, refs) = block_model();
    features["units"] = json!({ "length": "inch", "angle": "degree" });
    for f in features["features"].as_array_mut().unwrap() {
        for p in f["parameters"].as_array_mut().into_iter().flatten() {
            if p["parameterId"] == "radius" {
                p["expression"] = json!("0.11811023622");
            }
        }
    }
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    let r = run_model("block-inch", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Face and edge types from the UI-method fetch (its lines carry `settle_ms`) aren't known: it calls a face PLANE when
/// its display triangles all face one way (c2-sm-louver's bends are cylinders in live's exact read, skasm 11-08).
#[test]
fn ui_fetch_surface_types_are_unknown() {
    let line = json!({ "index": 6, "parts": [{ "name": "Part 2", "partId": "RJBD", "faces": 2, "edges": 0 }],
        "bodies": [{ "id": "RJBD", "type": "SOLID", "faces": [{ "id": "A", "surface": "PLANE" }, { "id": "B", "surface": "PLANE" }], "edges": [] }] });
    assert_eq!(live_parts(&line)[0].face_types.as_ref().and_then(|m| m.get("plane").copied()), Some(2));
    let mut ui = line.clone();
    ui["settle_ms"] = json!(800);
    assert_eq!(live_parts(&ui)[0].face_types, None);
    assert_eq!(live_parts(&ui)[0].edge_types, None);
}

/// Live's evArea of a sheet is approximate either way: c2-surf-workshop-knifehandle's Mutual trim 1 Surface 2 reads
/// 1485.679766 mm², 0.34 mm² above our exact 1485.338121 (OCCT's trim on both surfaces within 1e-10 m), within the
/// sheet band; a solid's area so far off still differs.
#[test]
fn a_sheets_ev_area_is_held_both_ways() {
    let line = |body: &str| json!({ "index": 29, "parts": [{ "name": "Surface 2", "bodyType": body, "faces": 1, "edges": 1, "vertices": 0, "area": 0.0014856797663114934, "areaFrom": "FS evArea" }] });
    let ours = |body: &str, mm2: f64| vec![PartState { name: "Surface 2".into(), body_type: body.into(), faces: 1, edges: 1, vertices: 0, area: Some(mm2 * 1e-6), ..Default::default() }];
    assert_eq!(differences(&live_parts(&line("sheet")), &ours("sheet", 1485.338121)), Vec::<String>::new());
    assert_eq!(differences(&live_parts(&line("sheet")), &ours("sheet", 1486.02)), Vec::<String>::new());
    assert_eq!(differences(&live_parts(&line("sheet")), &ours("sheet", 1485.1)).len(), 1);
    assert_eq!(differences(&live_parts(&line("solid")), &ours("solid", 1485.338121)).len(), 1);
}

/// Live's two areas of one part can disagree: c2-surf-intro-offset's Offset surface 2 Surface 2 reads 21432.051 mm² by
/// evArea and 21417.709 by its one face's area; ours (21421.880) lies between them, so it matches. Past both, it still
/// differs; with the face's area unknown, only the evArea band holds.
#[test]
fn live_areas_that_disagree_band_both() {
    let line = |face: Option<f64>| json!({ "index": 7, "settle_ms": 800, "parts": [{ "partId": "JxD", "name": "Surface 2", "bodyType": "sheet", "faces": 1, "edges": 4, "vertices": 4, "area": 0.021432050947241304, "areaFrom": "FS evArea" }],
        "bodies": [{ "id": "JxD", "type": "SHEET", "faces": [{ "id": "JxC", "area": face }], "edges": [] }] });
    let ours = |mm2: f64| vec![PartState { name: "Surface 2".into(), body_type: "sheet".into(), faces: 1, edges: 4, vertices: 4, area: Some(mm2 * 1e-6), ..Default::default() }];
    assert_eq!(differences(&live_parts(&line(Some(0.021417709))), &ours(21421.879915)), Vec::<String>::new());
    assert_eq!(differences(&live_parts(&line(Some(0.021417709))), &ours(21408.0)).len(), 1);
    assert_eq!(differences(&live_parts(&line(Some(0.021417709))), &ours(21442.0)).len(), 1);
    assert_eq!(differences(&live_parts(&line(None)), &ours(21421.879915)).len(), 1);
}

/// massproperties' [0, 0, 0] centroid of a part without a material isn't
/// live's centroid, even when the part's box is about the origin
/// (exercise-chino's Extrude 1, fetched through live's UI).
#[test]
fn a_zero_centroid_is_unknown() {
    let line = |c: [f64; 3]| json!({ "index": 0, "parts": [{ "name": "Part 1", "faces": 12, "centroid": c, "bbox": { "min": [-0.01775, -0.00575, -0.00555], "max": [0.01775, 0.00575, 0.00555] } }] });
    assert_eq!(live_parts(&line([0.0; 3]))[0].centroid, None);
    assert_eq!(live_parts(&line([0.0027, 0.0, 0.002]))[0].centroid, Some([0.0027, 0.0, 0.002]));
    assert!(live_parts(&line([0.0; 3]))[0].bbox_outer && !live_parts(&line([0.0027, 0.0, 0.002]))[0].bbox_outer);
    // The UI fetch's boxes (read_model's looseBoxes) are outer ones, a centroid or not.
    let mut ui = line([0.0027, 0.0, 0.002]);
    ui["looseBoxes"] = json!(true);
    assert!(live_parts(&ui)[0].bbox_outer);
    // A sheet of the UI fetch has no centroid; its box is the client's loose one too.
    let sheet = json!({ "index": 0, "parts": [{ "name": "Surface 1", "bodyType": "sheet", "faces": 1, "centroid": null, "bbox": { "min": [-0.074, -0.085, -0.014], "max": [0.074, 0.105, 0.103] } }] });
    assert!(live_parts(&sheet)[0].bbox_outer);
    // A sheet's volume live reads as 0 is none (ours has none).
    let mut zero = sheet.clone();
    zero["parts"][0]["volume"] = json!(0.0);
    assert_eq!(live_parts(&zero)[0].volume, None);
    let mut point = zero.clone();
    point["parts"][0]["bodyType"] = json!("point");
    assert_eq!(live_parts(&point)[0].volume, None);
    let mut solid = zero.clone();
    solid["parts"][0]["bodyType"] = json!("solid");
    solid["parts"][0]["volume"] = json!(1e-6);
    assert_eq!(live_parts(&solid)[0].volume, Some(1e-6));
}

/// A solid of ours that fails OCCT's shape check differs from live's (live's are valid) even with live's counts and
/// volume (lead 11-17: gates compare validity).
#[test]
fn an_invalid_solid_of_ours_is_a_difference() {
    let live = PartState { name: "Part 1".into(), body_type: "solid".into(), faces: 6, edges: 12, vertices: 8, volume: Some(1.0e-6), ..Default::default() };
    let ours = |valid: bool| parts_from_query(&json!({ "units": { "length": "mm" }, "parts": [{ "name": "Part 1", "kind": "Solid", "faces": 6, "edges": 12, "vertices": 8, "volume": 1000.0, "valid": valid }] }));
    assert!(differences(std::slice::from_ref(&live), &ours(true)).is_empty());
    assert_eq!(differences(&[live], &ours(false)), ["\"Part 1\": not a valid solid (OCCT's shape check)"]);
}

/// The comparison: counts exact; volume, area and centroid within live's
/// band (REST's low-accuracy values) or 1e-6; anything else is named.
#[test]
fn differences_use_lives_bands() {
    use noshape_ops::parity::PartState;
    let part = |volume: f64, faces: u64| PartState { name: "Part 1".into(), body_type: "solid".into(), faces, edges: 12, vertices: 8, volume: Some(volume), area: None, volume_band: None, area_band: None, bbox: None, centroid: Some([0.01, 0.0, 0.0]), ..Default::default() };
    let mut live = part(1.0e-6, 6);
    live.volume_band = Some([0.999e-6, 1.001e-6]);
    live.centroid = Some([0.0100005, 0.0, 0.0]);
    live.centroid_band = Some([[0.0099, -1e-4, -1e-4], [0.0101, 1e-4, 1e-4]]);
    assert!(differences(&[live.clone()], &[part(1.0005e-6, 6)]).is_empty(), "inside live's bands");
    // A composite has no box of live's: its centroid's band is ours (1dc32b's Large wheel asm, ±1.5e-4 by 68 mm).
    let wheel = |c: f64, bbox: Option<[[f64; 3]; 2]>| PartState { name: "Large wheel asm".into(), body_type: "composite".into(), faces: 0, edges: 0, vertices: 0, volume: Some(3.3971339e-3), volume_band: Some([3.3966191e-3, 3.3976487e-3]), centroid: Some([c, 0.0, 0.8]), bbox, ..Default::default() };
    let ours = Some([[-0.034, -0.172, 0.628], [0.034, 0.172, 0.972]]);
    assert!(differences(&[wheel(-4.0776e-6, None)], &[wheel(-9.034e-6, ours)]).is_empty(), "5 µm in a 68 mm composite");
    assert!(differences(&[wheel(-4.0776e-6, None)], &[wheel(-30e-6, ours)]).iter().any(|d| d.contains("centroid")), "26 µm");
    let d = differences(&[live.clone()], &[part(1.002e-6, 7)]);
    assert!(d.iter().any(|x| x.contains("7/12/8 faces/edges/vertices, live 6/12/8")) && d.iter().any(|x| x.contains("volume")), "{d:?}");
    assert_eq!(differences(&[live.clone()], &[]), ["0 parts, live 1"]);
    // massproperties' band missing the exact volume live gives too (live 2058): the exact one counts.
    let mut loose = live.clone();
    loose.volume_band = Some([0.9e-6, 0.95e-6]);
    loose.volume_high = Some(1.0e-6);
    assert!(differences(&[loose.clone()], &[part(1.0e-6, 6)]).is_empty(), "the exact volume");
    assert!(differences(&[loose], &[part(0.97e-6, 6)]).iter().any(|x| x.contains("volume")), "neither");
    let d = differences(&[], &[part(1e-6, 6)]);
    assert!(d.len() == 2 && d[1].starts_with("not in live: ") && d[1].contains("6/"), "{d:?}");
    // The same counts but other geometry: a fillet face live makes a cylinder.
    let kinds = |pairs: &[(&str, usize)]| Some(pairs.iter().map(|(k, n)| (k.to_string(), *n)).collect());
    let (mut a, mut b) = (live.clone(), part(1.0e-6, 6));
    a.face_types = kinds(&[("plane", 5), ("cylinder", 1)]);
    b.face_types = kinds(&[("plane", 5), ("other", 1)]);
    assert_eq!(differences(&[a], &[b]), ["\"Part 1\": faces 1 other, 5 plane, live 1 cylinder, 5 plane"]);
    // A pattern's instances: the same volume, paired by where their boxes
    // are (exercise-jan's mirrored instances have equal corner sums).
    let at = |x: f64, y: f64, volume: f64| PartState { bbox: Some([[x, y, 0.0], [x + 0.01, y + 0.01, 0.05]]), ..part(volume, 6) };
    let live = [at(0.0253, -0.0213, 1.0e-6), at(-0.0213, 0.0253, 1.0e-6)];
    assert!(differences(&live, &[at(-0.0213, 0.0253, 1.0e-6), at(0.0253, -0.0213, 1.0e-6 + 1e-17)]).is_empty());
    // In a mesh the instances' volumes part by more, all within live's band (c2-sm-louver's louvers): by the box still.
    let live = live.map(|p| PartState { volume_band: Some([0.999e-6, 1.001e-6]), ..p });
    assert!(differences(&live, &[at(-0.0213, 0.0253, 0.9999e-6), at(0.0253, -0.0213, 0.9995e-6)]).is_empty());
    // The UI fetch's box is the client's bounds, loose round a fillet
    // (knob-kraut's ±15 mm knob read −15.4005 / +15.3382): ours inside is no difference.
    let round = |lo: f64, hi: f64| PartState { bbox: Some([[lo, lo, 0.0], [hi, hi, 0.1]]), ..part(1.0e-6, 6) };
    let loose = PartState { bbox_outer: true, ..round(-0.0154005, 0.0153382) };
    assert!(differences(std::slice::from_ref(&loose), &[round(-0.015, 0.015)]).is_empty());
    assert!(differences(&[loose], &[round(-0.016, 0.015)]).iter().any(|d| d.contains("box")));
    assert!(differences(&[round(-0.0154005, 0.0153382)], &[round(-0.015, 0.015)]).iter().any(|d| d.contains("box")));
    // A box live reads too large (asm-infento-subs 1dc32b's Large wheel tyre after Boolean 2): nothing of the part can
    // stand out that far at the same faces, volume and area. An area that leaves room for it, or ours outside, is told.
    let tyre = |r: f64, area: f64| PartState { bbox: Some([[-0.034, -r, -r], [0.034, r, r]]), area: Some(area), volume_band: Some([2.8022738696e-3, 2.8032980565e-3]), area_band: Some([0.193504962, 0.193536024]), ..part(2.8027859630585625e-3, 391) };
    let ours = |r: f64, area: f64| PartState { volume: Some(2.80279340514e-3), ..tyre(r, area) };
    assert_eq!(differences(&[tyre(0.17177482, 0.19352049336)], &[ours(0.169, 0.193520716312)]), Vec::<String>::new());
    assert!(differences(&[tyre(0.17177482, 0.19352049336)], &[ours(0.169, 0.193530)]).iter().any(|d| d.contains("box")));
    assert!(differences(&[tyre(0.169, 0.19352049336)], &[ours(0.17177482, 0.193520716312)]).iter().any(|d| d.contains("box")));
    // A free-form part (B-spline faces): live's box is its poles' and display mesh's bounds (cf-surface-pattern's
    // Thicken 1): ours inside it within 2e-4 of its diagonal is no difference; past that, or a part without, is.
    let free = |s: PartState| PartState { face_types: kinds(&[("plane", 5), ("other", 1)]), ..s };
    assert!(differences(&[free(round(-0.015, 0.015))], &[free(round(-0.015, 0.0150025))]).is_empty());
    assert!(differences(&[free(round(-0.015, 0.015))], &[free(round(-0.015, 0.0151))]).iter().any(|d| d.contains("box")));
    assert!(differences(&[round(-0.015, 0.015)], &[round(-0.015, 0.0150025)]).iter().any(|d| d.contains("box")));
    // A centroid within live's volume band's uncertainty along the part (c2-rings-loft's ring: band ±0.16 %, 25.5 mm
    // tall, 2 µm off), not past it; without a band, 1 µm.
    let ring = |z: f64, band: bool| PartState { bbox: Some([[0.0, -0.012, -0.01125], [0.008, 0.012, 0.01425]]), centroid: Some([0.004, 0.0, z]), volume_band: band.then_some([0.9984e-6, 1.0016e-6]), ..part(1.0e-6, 6) };
    assert!(differences(&[ring(0.004043, true)], &[ring(0.004041, true)]).is_empty());
    assert!(differences(&[ring(0.004043, true)], &[ring(0.00395, true)]).iter().any(|d| d.contains("centroid")));
    assert!(differences(&[ring(0.004043, false)], &[ring(0.004041, false)]).iter().any(|d| d.contains("centroid")));
}

/// Variables from a Variable Studio (live's `variables` with a studio
/// reference): ours makes the studio, so the Extrude's "#d" is 20 mm.
#[test]
fn variable_studio_variables_are_rebuilt() {
    let (mut features, mut live, refs) = block_model();
    features["variables"] = json!([{ "variableStudioReference": { "elementId": "e1" }, "variables": [{ "name": "d", "type": "LENGTH", "expression": "20 mm" }] }]);
    for f in features["features"].as_array_mut().unwrap() {
        for p in f["parameters"].as_array_mut().into_iter().flatten() {
            if p["parameterId"] == "depth" {
                p["expression"] = json!("#d");
            }
        }
    }
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    let r = run_model("block-vs", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Live's `variableStudios` (a studio referencing another, a configured one) and the Part Studio's
/// `variableStudioReferences` (c2-dm-vs's fetch): "#h + #th - 20 mm" is 20 mm, #h = #w * 2 through Derived's reference
/// to Dims, #th = #t * 2 with Cfg's input t at the reference's 10 mm (its default 1 mm).
#[test]
fn referenced_variable_studios_are_rebuilt() {
    let (mut features, mut live, refs) = block_model();
    let entire = |e: &str, config: Value| json!({ "referenceElementId": e, "entireVariableStudio": true, "variableNames": [], "configurationIdToValue": config });
    let table = |rows: Value| json!([{ "variables": rows, "variableStudioReference": null }]);
    let t = json!({ "btType": "BTMConfigurationParameterQuantity-1826", "parameterId": "t", "quantityType": "LENGTH", "rangeAndDefault": { "defaultValue": 1, "units": "millimeter", "minValue": 0, "maxValue": 100 } });
    features["variables"] = table(json!([]));
    features["variableStudios"] = json!({
        "e1": { "name": "Dims", "variables": table(json!([{ "name": "w", "type": "LENGTH", "expression": "10 mm" }])), "references": { "references": [] } },
        "e2": { "name": "Derived", "variables": table(json!([{ "name": "h", "type": "LENGTH", "expression": "#w * 2" }])), "references": { "references": [entire("e1", json!({}))] } },
        "e3": { "name": "Cfg", "variables": table(json!([{ "name": "th", "type": "LENGTH", "expression": "#t * 2" }])), "references": { "references": [] }, "configuration": { "configurationParameters": [t] } },
    });
    features["variableStudioReferences"] = json!({ "references": [entire("e2", json!({})), entire("e3", json!({ "t": { "configuredValue": null, "value": "10 mm" } }))] });
    for f in features["features"].as_array_mut().unwrap() {
        for p in f["parameters"].as_array_mut().into_iter().flatten() {
            if p["parameterId"] == "depth" {
                p["expression"] = json!("#h + #th - 20 mm");
            }
        }
    }
    for l in &mut live {
        for p in l["parts"].as_array_mut().into_iter().flatten() {
            p.as_object_mut().unwrap().remove("area");
        }
    }
    let r = run_model("block-vs-refs", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A custom feature: its Feature Studio's source (features.json
/// `featureStudios`) becomes ours, and the feature (namespace "e<element>::m…")
/// runs from it: a 10 mm cube.
#[test]
fn a_custom_feature_runs_from_its_feature_studio() {
    let source = r#"FeatureScript 3095;
import(path : "onshape/std/common.fs", version : "3095.0");

annotation { "Feature Type Name" : "Cube" }
export const cube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size" }
        isLength(definition.size, LENGTH_BOUNDS);
    }
    {
        fCuboid(context, id + "cuboid", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(1, 1, 1) * definition.size });
    });
"#;
    let features = json!({
        "featureStudios": { "0123": { "name": "Cubes", "source": source } },
        "features": [{ "btType": "BTMFeature-134", "featureType": "cube", "namespace": "e0123::m4567", "featureId": "FC", "name": "Cube 1",
            "parameters": [{ "btType": "BTMParameterQuantity-147", "parameterId": "size", "expression": "10 mm" }] }]
    });
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [{ "faces": 6, "edges": 12, "vertices": 8, "volume": 1e-6 }] })];
    let r = run_model("custom-cube", &features, &live, "");
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    assert_eq!((r.custom_matching, r.custom_compared, r.custom.len()), (1, 1, 0), "{:?}", r.custom);
}

/// A custom feature's lookup path as live saves it, level → option with a level left out (cf-t-slot-joint's
/// `connectorStandard` names standard, fit and size, not the nut's shape and type): ours in the table's level order,
/// the missing level at its default (Hex here, not the first option), so the 3 mm cube, not Square's 5 mm.
#[test]
fn a_custom_lookup_path_takes_its_tables_level_order_and_defaults() {
    let source = r#"FeatureScript 3095;
import(path : "onshape/std/common.fs", version : "3095.0");

const SIZES = { "name" : "standard", "displayName" : "Standard", "entries" : {
    "ANSI" : { "name" : "shape", "displayName" : "Shape", "default" : "Hex", "entries" : {
        "Square" : { "name" : "fit", "displayName" : "Fit", "entries" : { "Close" : { "d" : 4 }, "Free" : { "d" : 5 } } },
        "Hex" : { "name" : "fit", "displayName" : "Fit", "entries" : { "Close" : { "d" : 2 }, "Free" : { "d" : 3 } } } } } } };

annotation { "Feature Type Name" : "Sized cube" }
export const sizedCube = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Size", "Lookup Table" : SIZES }
        definition.size is LookupTablePath;
    }
    {
        const d = getLookupTable(SIZES, definition.size).d * millimeter;
        fCuboid(context, id + "cuboid", { "corner1" : vector(0, 0, 0) * meter, "corner2" : vector(d, d, d) });
    });
"#;
    let features = json!({
        "featureStudios": { "0123": { "name": "Sizes", "source": source } },
        "features": [{ "btType": "BTMFeature-134", "featureType": "sizedCube", "namespace": "e0123::m4567", "featureId": "FC", "name": "Sized cube 1",
            "parameters": [{ "btType": "BTMParameterLookupTablePath-1419", "parameterId": "size", "value": { "standard": "ANSI", "fit": "Free" } }] }]
    });
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [{ "faces": 6, "edges": 12, "vertices": 8, "volume": 27e-9 }] })];
    let r = run_model("custom-lookup", &features, &live, "");
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A vertex live names as created by a custom feature's opFitSpline, by ORDER (cf-extrude-vertex's Symmetric on the end
/// of Extruded vertex along line): ORDER 1 is the curve's end, so the cube there is 11 mm (at its start, 1 mm).
#[test]
fn a_custom_curves_end_by_order_is_its_end_vertex() {
    let source = r#"FeatureScript 3095;
import(path : "onshape/std/common.fs", version : "3095.0");

annotation { "Feature Type Name" : "Line up" }
export const lineUp = defineFeature(function(context is Context, id is Id, definition is map)
    precondition {}
    {
        opFitSpline(context, id + "extrude", { "points" : [vector(0, 0, 0) * millimeter, vector(0, 0, 10) * millimeter] });
    });

annotation { "Feature Type Name" : "Cube at" }
export const cubeAt = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Vertex", "Filter" : EntityType.VERTEX, "MaxNumberOfPicks" : 1 }
        definition.vertex is Query;
    }
    {
        const p = evVertexPoint(context, { "vertex" : definition.vertex });
        const d = 1 * millimeter + p[2];
        fCuboid(context, id + "cuboid", { "corner1" : p, "corner2" : p + vector(d, d, d) });
    });
"#;
    let end = "query=qCompressed(1.0,\"%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS5$ORDERS5$orderD1Sa$entityTypeBa$EntityTypeS6$VERTEXSb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.7.b$FkfB7VnZVw8lAua_1extrudeopFitSplineS9$queryTypeS5$DUMMY\",id);";
    let features = json!({
        "featureStudios": { "0123": { "name": "Curves", "source": source } },
        "features": [
            { "btType": "BTMFeature-134", "featureType": "lineUp", "namespace": "e0123::m4567", "featureId": "FkfB7VnZVw8lAua_1", "name": "Line up 1", "parameters": [] },
            { "btType": "BTMFeature-134", "featureType": "cubeAt", "namespace": "e0123::m4567", "featureId": "FC", "name": "Cube at 1",
              "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "vertex", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": end, "deterministicIds": ["JKE"] }] }] }]
    });
    let curve = json!({ "name": "Curve 1", "bodyType": "wire", "faces": 0, "edges": 1, "vertices": 2, "volume": null });
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [curve.clone()] }),
        json!({ "index": 1, "status": "OK", "parts": [{ "name": "Part 1", "bodyType": "solid", "faces": 6, "edges": 12, "vertices": 8, "volume": 1331e-9 }, curve] }),
    ];
    let r = run_model("custom-curve-end", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Custom features are counted apart, and their failures reported apart
/// from geometry: a Feature Studio that doesn't compile, a feature that
/// throws where live's built; a studio pinned to std 1963 is served at 1963.
/// The studios come from the document's studios/ directory too.
#[test]
fn custom_feature_failures_are_reported_apart() {
    let ok = r#"FeatureScript 1963;
import(path : "onshape/std/geometry.fs", version : "1963.0");

annotation { "Feature Type Name" : "Thrower" }
export const thrower = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edge" }
        definition.edge is Query;
    }
    {
        throw regenError("Nope");
    });
"#;
    let broken = "FeatureScript 3095;\nimport(path : \"onshape/std/common.fs\", version : \"3095.0\");\nexport const = ;\n";
    let dir = scratch("custom-studios");
    std::fs::create_dir_all(dir.join("studios")).unwrap();
    std::fs::write(dir.join("studios/0aaa.fs"), ok).unwrap();
    std::fs::write(dir.join("studios/0aaa.json"), r#"{ "name": "Throwers" }"#).unwrap();
    std::fs::write(dir.join("studios/0bbb.fs"), broken).unwrap();
    let features = json!({ "features": [
        { "btType": "BTMFeature-134", "featureType": "thrower", "namespace": "e0aaa::m1", "featureId": "FT", "name": "Thrower 1", "parameters": [] },
        { "btType": "BTMFeature-134", "featureType": "gone", "namespace": "e0bbb::m1", "featureId": "FG", "name": "Gone 1", "parameters": [] },
        { "btType": "BTMFeature-134", "featureType": "thrower", "namespace": "e0aaa::m1", "featureId": "FT2", "name": "Thrower 2", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "edge", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JXX"], "queryString": "" }] }
        ] },
        { "btType": "BTMFeature-134", "featureType": "thrower", "namespace": "e0aaa::m1", "featureId": "FT3", "name": "Thrower 3", "suppressed": true, "parameters": [] },
        { "btType": "BTMFeature-134", "featureType": "thrower", "namespace": "e0aaa::m1", "featureId": "FT4", "name": "Thrower 4", "suppressed": false, "parameters": [],
          "suppressionState": { "btType": "BTMSuppressionStateConfigured-2598", "configurationParameterId": "Manufacture", "values": [
            { "btType": "BTMConfiguredValueByBoolean-1501", "booleanValue": false, "value": { "btType": "BTMParameterBoolean-144", "value": true } },
            { "btType": "BTMConfiguredValueByBoolean-1501", "booleanValue": true, "value": { "btType": "BTMParameterBoolean-144", "value": false } } ] } }
    ], "__liveConfiguration": { "configuration": "Manufacture=false" } });
    std::fs::write(dir.join("features.json"), features.to_string()).unwrap();
    let (features, _, refs) = read_model(&dir).unwrap();
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [] }), json!({ "index": 1, "status": "OK", "parts": [] }), json!({ "index": 2, "status": "OK", "parts": [] }), json!({ "index": 3, "status": "SUPPRESSED", "parts": [] }), json!({ "index": 4, "status": "OK", "parts": [] })];
    let r = run_model("custom-failures", &features, &live, &refs);
    assert_eq!(r.custom_compared, 5, "{r:?}");
    // Suppressed in live: never run there (Thrower 4 in the configuration live's lines were taken at, its line "OK").
    assert!(!r.custom.iter().any(|c| c.starts_with("Thrower 3") || c.starts_with("Thrower 4")), "{:?}", r.custom);
    assert!(!r.differing.iter().any(|d| d.contains("Thrower 4")), "{:?}", r.differing);
    // Its edge not placed: the translation's failure, not the host's.
    assert!(!r.custom.iter().any(|c| c.starts_with("Thrower 2")), "{:?}", r.custom);
    assert!(r.custom.iter().any(|c| c.starts_with("0bbb: failed to compile")), "{:?}", r.custom);
    assert!(r.custom.iter().any(|c| c.starts_with("Thrower 1: failed to run")), "{:?}", r.custom);
    assert!(r.first.as_deref().is_some_and(|f| f.contains("(custom feature failed to run)")), "{:?}", r.first);
    assert!(r.std_pins.is_empty(), "1963 is served as pinned: {:?}", r.std_pins);
}

/// A custom feature made with an older version of its studio (namespace
/// `e<eid>::m<mv>`) is built from studios/<eid>@<mv>.fs when live fetched
/// that version: its parameters are that version's (cf-curve-pattern-normal).
#[test]
fn a_custom_feature_uses_the_studio_version_it_pins() {
    let studio = |param: &str| format!("FeatureScript 1963;\nimport(path : \"onshape/std/geometry.fs\", version : \"1963.0\");\n\nannotation {{ \"Feature Type Name\" : \"Counter\" }}\nexport const counter = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {{\n        annotation {{ \"Name\" : \"Count\" }}\n        isInteger(definition.{param}, POSITIVE_COUNT_BOUNDS);\n    }}\n    {{}});\n");
    let dir = scratch("studio-version");
    std::fs::create_dir_all(dir.join("studios")).unwrap();
    std::fs::write(dir.join("studios/0aaa.fs"), studio("count")).unwrap();
    std::fs::write(dir.join("studios/0aaa@m1.fs"), studio("oldCount")).unwrap();
    let features = json!({ "features": [{ "btType": "BTMFeature-134", "featureType": "counter", "namespace": "e0aaa::mm1", "featureId": "FC", "name": "Counter 1", "parameters": [
        { "btType": "BTMParameterQuantity-147", "parameterId": "oldCount", "expression": "3", "isInteger": true }] }] });
    std::fs::write(dir.join("features.json"), features.to_string()).unwrap();
    let (features, live, refs) = read_model(&dir).unwrap();
    let r = run_model("studio-version", &features, &live, &refs);
    assert!(!r.untranslated.iter().any(|u| u.contains("oldCount") || u.contains("not built")), "{:?}", r.untranslated);
}

/// A studio importing another at a version (`import(path : "<eid>", version :
/// "<v>")`) gets studios/<eid>@<v>.fs when live fetched that version, not the
/// element's head (cf-sheet-metal-hem's sheetMetalUtils): the cube is 10 mm.
#[test]
fn a_studio_imports_the_version_it_pins() {
    let lib = |mm: u32| format!("FeatureScript 3095;\nimport(path : \"onshape/std/common.fs\", version : \"3095.0\");\nexport const SIZE = {mm} * millimeter;\n");
    let main = "FeatureScript 3095;\nimport(path : \"onshape/std/common.fs\", version : \"3095.0\");\nimport(path : \"0lib\", version : \"v1\");\n\nannotation { \"Feature Type Name\" : \"Cube\" }\nexport const cube = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition {}\n    {\n        fCuboid(context, id + \"cuboid\", { \"corner1\" : vector(0, 0, 0) * meter, \"corner2\" : vector(1, 1, 1) * SIZE });\n    });\n";
    let dir = scratch("studio-import-version");
    std::fs::create_dir_all(dir.join("studios")).unwrap();
    std::fs::write(dir.join("studios/0lib.fs"), lib(5)).unwrap();
    std::fs::write(dir.join("studios/0lib@v1.fs"), lib(10)).unwrap();
    std::fs::write(dir.join("studios/0main.fs"), main).unwrap();
    let features = json!({ "features": [{ "btType": "BTMFeature-134", "featureType": "cube", "namespace": "e0main::m1", "featureId": "FC", "name": "Cube 1", "parameters": [] }] });
    std::fs::write(dir.join("features.json"), features.to_string()).unwrap();
    std::fs::write(dir.join("live.jsonl"), json!({ "index": 0, "status": "OK", "parts": [{ "faces": 6, "edges": 12, "vertices": 8, "volume": 1e-6 }] }).to_string()).unwrap();
    let (features, live, refs) = read_model(&dir).unwrap();
    let r = run_model("studio-import-version", &features, &live, &refs);
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}; custom: {:?}", r.first, r.untranslated, r.custom);
}

/// A file a studio imports (its icon) that live fetched (studios/<eid>.blob
/// named in <eid>.json) is imported as that file, no placeholder; one not
/// fetched gets the placeholder and a note.
#[test]
fn a_studios_fetched_icon_is_its_file() {
    let png: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00,
        0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let source = |icon: &str| format!("FeatureScript 1963;\nimport(path : \"onshape/std/geometry.fs\", version : \"1963.0\");\nicon::import(path : \"{icon}\", version : \"0\");\n\nannotation {{ \"Feature Type Name\" : \"Iconic\", \"Icon\" : icon::BLOB_DATA }}\nexport const iconic = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition {{}}\n    {{}});\n");
    let dir = scratch("studio-icon");
    std::fs::create_dir_all(dir.join("studios")).unwrap();
    std::fs::write(dir.join("studios/0aaa.fs"), source("0icn")).unwrap();
    std::fs::write(dir.join("studios/0icn.blob"), png).unwrap();
    std::fs::write(dir.join("studios/0icn.json"), r#"{ "kind": "blob", "name": "iconic.png", "mimeType": "image/png" }"#).unwrap();
    std::fs::write(dir.join("studios/0bbb.fs"), source("0gone")).unwrap();
    std::fs::write(dir.join("features.json"), json!({ "features": [] }).to_string()).unwrap();
    let (features, live, refs) = read_model(&dir).unwrap();
    let r = run_model("studio-icon", &features, &live, &refs);
    let notes: Vec<&String> = r.untranslated.iter().filter(|u| u.contains("placeholder")).collect();
    assert!(notes.len() == 1 && notes[0].contains("0gone"), "{:?}", r.untranslated);
}

/// A point by id whose live geometry is a sketch's point (a sketch line's
/// wire body) is that sketch point of ours, not the nearest part vertex.
#[test]
fn a_sketch_point_by_id() {
    let pt = |id: &str, x: f64, y: f64| json!({ "btType": "BTMSketchPoint-158", "entityId": id, "isConstruction": false, "x": x, "y": y });
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": top, "entities": [pt("p1", 0.01, 0.02), pt("p2", 0.03, 0.0)], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "cPlane", "featureId": "FP", "name": "Plane 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "cplaneType", "value": "THREE_POINT" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [
                { "btType": "BTMIndividualQuery-138", "deterministicIds": ["JFE"], "queryString": "" },
                { "btType": "BTMIndividualQuery-138", "deterministicIds": ["JFI"], "queryString": "" },
                { "btType": "BTMIndividualQuery-138", "deterministicIds": ["IB"], "queryString": "" }] }] }
    ] });
    let wire = json!([{ "id": "JFA", "type": "WIRE", "faces": [], "edges": [], "vertices": [{ "id": "JFE", "point": [0.01, 0.02, 0.0] }, { "id": "JFI", "point": [0.03, 0.0, 0.0] }] }]);
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [], "bodies": wire }), json!({ "index": 1, "status": "OK", "parts": [] })];
    let r = run_model("sketch-point-by-id", &features, &live, "");
    assert!(!r.untranslated.iter().any(|u| u.contains("JFE") || u.contains("JFI")), "{:?}", r.untranslated);
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// `NOSHAPE_PACKED_DIR=<dir>`: every packed query (`qCompressed(1.0, "…", id)`)
/// in the feature lists under `dir` decodes (the translator reads regions and
/// Onshape's names from them).
#[test]
#[ignore = "T2: needs NOSHAPE_PACKED_DIR (feature lists from live, not in the repo)"]
fn packed_queries_decode() {
    let Some(dir) = std::env::var_os("NOSHAPE_PACKED_DIR") else { return };
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) if s.contains("qCompressed(1.0,\"") => out.extend(s.split("qCompressed(1.0,\"").skip(1).filter_map(|r| r.split('"').next()).map(str::to_string)),
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Object(m) => m.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut files = vec![PathBuf::from(dir)];
    let (mut total, mut failed) = (0, Vec::new());
    while let Some(p) = files.pop() {
        if p.is_dir() {
            files.extend(std::fs::read_dir(&p).unwrap().filter_map(|e| e.ok().map(|e| e.path())));
            continue;
        }
        // Feature lists only (not excerpts of FeatureScript source).
        if !p.file_name().is_some_and(|n| n.to_string_lossy().contains("features")) {
            continue;
        }
        let Ok(v) = std::fs::read_to_string(&p).map(|t| serde_json::from_str::<Value>(&t).unwrap_or(Value::Null)) else { continue };
        let mut packed = Vec::new();
        walk(&v, &mut packed);
        for q in packed {
            total += 1;
            if let Err(e) = noshape_model::custom::host::packed::unpack(&q) {
                failed.push(format!("{}: {e}: {}", p.display(), q.chars().take(60).collect::<String>()));
            }
        }
    }
    println!("packed queries: {total}, failed {}", failed.len());
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Onshape's constraints keep a sketch where Onshape solved it: a clockwise
/// arc (ours runs the other way, its ends mapped by position) tangent to two
/// lines and dimensioned, a centre-point rectangle's MIDPOINT between two of
/// its corners, an arc whose end parameter wraps past 2π (π → 0, the lower
/// half) and a distance to a circle's far side. Nothing moves, nothing is
/// taken back, and the wrapping arc's half disc lies below its chord.
#[test]
fn onshapes_constraints_dont_move_the_sketch() {
    let line = |id: &str, p: [f64; 2], d: [f64; 2], t: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": t[0], "endParam": t[1], "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p[0], "pntY": p[1], "dirX": d[0], "dirY": d[1] } });
    let arc = |id: &str, c: [f64; 2], r: f64, cw: bool, t: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "centerId": format!("{id}.center"), "startParam": t[0], "endParam": t[1], "geometry": { "btType": "BTCurveGeometryCircle-115", "xCenter": c[0], "yCenter": c[1], "radius": r, "xDir": 1.0, "yDir": 0.0, "clockwise": cw } });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let q = |id: &str, e: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": e });
    let c = |ty: &str, params: Vec<Value>| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "parameters": params });
    let pi = std::f64::consts::PI;
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [
              arc("a", [-0.05, 0.0], 0.007, true, [-pi / 2.0, pi / 2.0]),
              line("t", [-0.05, 0.007], [-1.0, 0.0], [0.0, 0.02]),
              line("l", [-0.07, 0.007], [0.0, -1.0], [0.0, 0.014]),
              line("b", [-0.07, -0.007], [1.0, 0.0], [0.0, 0.02]),
              arc("w", [0.02, 0.0], 0.005, false, [pi, 0.0]),
              line("chord", [0.025, 0.0], [-1.0, 0.0], [0.0, 0.01]),
              line("r.top", [0.05, 0.01], [1.0, 0.0], [-0.01, 0.01]),
              line("r.right", [0.06, 0.0], [0.0, -1.0], [-0.01, 0.01]),
              line("r.bottom", [0.05, -0.01], [1.0, 0.0], [-0.01, 0.01]),
              line("r.left", [0.04, 0.0], [0.0, 1.0], [-0.01, 0.01]),
              { "btType": "BTMSketchPoint-158", "entityId": "r.middle", "isConstruction": true, "x": 0.05, "y": 0.0 }
          ],
          "constraints": [
              c("TANGENT", vec![s("localFirst", "a"), s("localSecond", "t")]),
              c("TANGENT", vec![s("localFirst", "a"), s("localSecond", "b")]),
              c("COINCIDENT", vec![s("localFirst", "a.start"), s("localSecond", "t.start")]),
              c("COINCIDENT", vec![s("localFirst", "b.end"), s("localSecond", "a.end")]),
              c("HORIZONTAL", vec![s("localFirst", "t")]),
              c("VERTICAL", vec![s("localFirst", "l")]),
              c("RADIUS", vec![s("localFirst", "a"), q("length", "7 mm")]),
              c("MIDPOINT", vec![s("localMidpoint", "r.middle"), s("localEntity1", "r.top.start"), s("localEntity2", "r.bottom.end")]),
              c("DISTANCE", vec![s("localFirst", "a"), s("localSecond", "l"), s("direction", "MINIMUM"), q("length", "27 mm")])
          ] }
    ] });
    let mut ctx = Ctx::new();
    let path = scratch("constraints-stay.noshape");
    let mut t = Translator::open(&mut ctx, &path, &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    // The wrapping arc's region: a half disc (39.27 mm²) centred below y = 0.
    let half = g["regions"].as_array().unwrap().iter().find(|r| (r["area"].as_f64().unwrap() - 0.5 * pi * 25.0).abs() < 1e-3).unwrap_or_else(|| panic!("{}", g["regions"]));
    assert!(half["center"][1].as_f64().unwrap() < 0.0, "{half}");
}

/// A conic as live stores it (BTCurveGeometryConic: start, control, end and rho; c2-valve-config's Sketch 1): ours
/// through the same three points, its Rho dimension set by the RHO constraint, its ends dimensioned by reference.
#[test]
fn a_conic_is_translated_with_its_rho() {
    let line = |id: &str, p: [f64; 2], d: [f64; 2], t: f64| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": t, "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p[0], "pntY": p[1], "dirX": d[0], "dirY": d[1] } });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let q = |id: &str, e: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": e });
    let c = |ty: &str, params: Vec<Value>| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "parameters": params });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [
              { "btType": "BTMSketchCurveSegment-155", "entityId": "k", "startPointId": "k.start", "endPointId": "k.end", "startParam": 0.0, "endParam": 1.0,
                "geometry": { "btType": "BTCurveGeometryConic-2284", "rho": 0.6, "points": [0.046, 0.001, 0.046, 0.0085, 0.055, 0.0085] } },
              line("e", [0.055, 0.0085], [0.0, -1.0], 0.0075),
              line("b", [0.055, 0.001], [-1.0, 0.0], 0.009)
          ],
          "constraints": [
              c("COINCIDENT", vec![s("localFirst", "k.end"), s("localSecond", "e.start")]),
              c("COINCIDENT", vec![s("localFirst", "b.end"), s("localSecond", "k.start")]),
              c("RHO", vec![s("localFirst", "k"), q("rho", "0.6")]),
              c("DISTANCE", vec![s("localFirst", "k.end"), s("localSecond", "b.start"), s("direction", "MINIMUM"), q("length", "7.5 mm")])
          ] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("conic.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let k = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "conic").unwrap_or_else(|| panic!("{g}"));
    assert_eq!((k["start"].clone(), k["control"].clone(), k["end"].clone()), (json!([46.0, 1.0]), json!([46.0, 8.5]), json!([55.0, 8.5])), "{k}");
    assert!((k["rho"].as_f64().unwrap() - 0.6).abs() < 1e-12, "{k}");
    assert_eq!(g["regions"].as_array().map(Vec::len), Some(1), "{g}");
}

/// Live's Use (a PROJECTED constraint on a sketch entity): ours Uses the same geometry (an external, linked entity),
/// not a free copy of it, so it follows the geometry it was made from. Sketch 2's line uses Sketch 1's.
#[test]
fn a_used_entity_is_used() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let line = |id: &str| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 0.02,
        "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": 0.01, "pntY": 0.005, "dirX": 1.0, "dirY": 0.0 } });
    let edge = r#"query=qCompressed(1.0,"%B5$QueryM5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FXu6qWaggV6KMhx_1wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc$PPC1NZux0mWW",id);"#;
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FXu6qWaggV6KMhx_1", "name": "Sketch 1", "parameters": top, "entities": [line("PPC1NZux0mWW")], "constraints": [] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": top, "entities": [line("u")],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "PROJECTED", "parameters": [
              { "btType": "BTMParameterEnum-145", "parameterId": "projectionType", "value": "USE" },
              { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "u" },
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": edge, "deterministicIds": ["JNB"] }] }
          ] }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("use.noshape"), &features, Default::default()).unwrap();
    assert!(t.step(0).problems.is_empty());
    let step = t.step(1);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let lines: Vec<&Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").collect();
    assert_eq!(lines.len(), 1, "{g}");
    assert_eq!(lines[0]["external"], true, "{g}");
    assert_eq!((lines[0]["start"].clone(), lines[0]["end"].clone()), (json!([10.0, 5.0]), json!([30.0, 5.0])), "{g}");
}

/// Live's Use of another sketch's spline: ours Uses it too (a used spline lands by its first and last points; it has
/// no start / end of its own).
#[test]
fn a_used_spline_is_used() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let spline = |id: &str| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 1.0,
        "geometry": { "btType": "BTCurveGeometryInterpolatedSpline-116", "isPeriodic": false, "interpolationPoints": [0.05, 0.0, 0.07, 0.01, 0.09, 0.0] } });
    let edge = r#"query=qCompressed(1.0,"%B5$QueryM5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FXu6qWaggV6KMhx_1wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc$PPC1NZux0mWW",id);"#;
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FXu6qWaggV6KMhx_1", "name": "Sketch 1", "parameters": top, "entities": [spline("PPC1NZux0mWW")], "constraints": [] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": top, "entities": [spline("u")],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "PROJECTED", "parameters": [
              { "btType": "BTMParameterEnum-145", "parameterId": "projectionType", "value": "USE" },
              { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "u" },
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": edge, "deterministicIds": ["JNB"] }] }
          ] }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("use-spline.noshape"), &features, Default::default()).unwrap();
    assert!(t.step(0).problems.is_empty());
    let step = t.step(1);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let curves: Vec<&Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] != "point").collect();
    assert!(curves.len() == 1 && curves[0]["external"] == true, "{g}");
}

/// A Bezier's live constraints (c2-surf-workshop-mutualtrim's Sketch 2): its ends' snaps to its control points, its
/// BEZIER_DEGREE, a Horizontal on a control point and an EQUAL_CURVATURE joint, all ours, none left to the solved
/// geometry.
#[test]
fn a_beziers_control_points_take_its_constraints() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let local = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let con = |ty: &str, a: &str, b: &str| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "entityId": format!("{ty}{a}"), "parameters": [local("localFirst", a), local("localSecond", b)] });
    let bezier = |id: &str, poles: [f64; 8]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 1.0,
        "geometry": { "btType": "BTCurveGeometryControlPointSpline-2197", "controlPointCount": 4, "dimension": 2, "isPeriodic": false, "isRational": false, "isBezier": true, "degree": 3, "controlPoints": poles, "knots": [0, 0, 0, 0, 1, 1, 1, 1] } });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [{ "btType": "BTMSketchCurveSegment-155", "entityId": "bz", "startPointId": "bz.start", "endPointId": "bz.end", "startParam": 0.0, "endParam": 1.0,
              "geometry": { "btType": "BTCurveGeometryControlPointSpline-2197", "controlPointCount": 4, "dimension": 2, "isPeriodic": false, "isRational": false, "isBezier": true, "degree": 3,
                  "controlPoints": [-0.0537, -0.0288, -0.0227, 0.0, -0.0157, 0.0, -0.0272, 0.0551], "knots": [0, 0, 0, 0, 1, 1, 1, 1] } },
              bezier("b2", [0.0, 0.01, 0.01, 0.0, 0.02, 0.0, 0.03, 0.0]), bezier("b3", [0.03, 0.0, 0.04, 0.0, 0.05, 0.0, 0.06, 0.01])],
          "constraints": [
              con("COINCIDENT", "bz.start", "bz.0.internal"),
              con("COINCIDENT", "bz.end", "bz.3.internal"),
              con("HORIZONTAL", "bz.1.internal", "bz.2.internal"),
              con("COINCIDENT", "b2.end", "b3.start"),
              // A joint of equal curvature (both straight there).
              { "btType": "BTMSketchConstraint-2", "constraintType": "EQUAL_CURVATURE", "entityId": "g2", "parameters": [local("localFirst", "b2"), local("localSecond", "b3"),
                  local("fP0", "FIXED_AT_END"), local("fP1", "FIXED_AT_START"), local("alignment", "ALIGNED")] },
              { "btType": "BTMSketchConstraint-2", "constraintType": "BEZIER_DEGREE", "entityId": "bz.bezierDegree", "parameters": [local("localFirst", "bz"),
                  { "btType": "BTMParameterQuantity-147", "isInteger": true, "units": "", "parameterId": "bezierDegree", "value": 0, "expression": "3.0" }] }
          ] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("bezier-constraints.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let kinds: Vec<&str> = g["constraints"].as_array().unwrap().iter().filter_map(|c| c["type"].as_str()).collect();
    assert!(kinds.contains(&"Horizontal") && kinds.contains(&"Curvature"), "{g}");
}

/// Live's Intersection (INTERSECTED, c2-surf-workshop-manualblend's Sketch 6): ours made by the Intersection tool
/// from the face live names, where the face crosses the sketch plane, not counted as left to the solved geometry.
#[test]
fn an_intersected_curve_is_made_by_the_intersection_tool() {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let plane = |name: &str| json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": format!("query=dummyQuery(id+\"{name}.planeOp\",EntityType.FACE);") }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": plane("Top"),
          "entities": [line("a", (0.0, -0.01), (0.02, -0.01)), line("b", (0.02, -0.01), (0.02, 0.01)), line("c", (0.02, 0.01), (0.0, 0.01)), line("d", (0.0, 0.01), (0.0, -0.01))], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterEnum-145", "parameterId": "domain", "value": "MODEL" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JGC"], "featureId": "FS1" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": plane("Front"),
          "entities": [line("ix", (0.0, 0.01), (0.02, 0.01))],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "INTERSECTED", "entityId": "ix.sect", "parameters": [
              { "btType": "BTMParameterString-149", "parameterId": "localCurve", "value": "ix" },
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalFace", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["JTF"] }] },
              { "btType": "BTMParameterEnum-145", "parameterId": "sketchToolType", "value": "SECTION" }] }] }
    ] });
    let refs = [
        json!({ "index": 1, "id": "JGC", "kind": "SKETCH_REGION", "point": [0.01, 0.0, 0.0], "measure": 0.0004 }),
        json!({ "index": 2, "id": "JTF", "kind": "FACE", "point": [0.01, 0.0, 0.01], "normal": [0.0, 0.0, 1.0] }),
    ]
    .iter()
    .map(|v| v.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("intersected-curve.noshape"), &features, parse_refs(&refs)).unwrap();
    for k in 0..2 {
        let step = t.step(k);
        assert!(step.problems.is_empty(), "{k}: {:?}", step.problems);
    }
    let step = t.step(2);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let lines: Vec<&Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").collect();
    assert!(lines.len() == 1 && lines[0]["external"] == true && lines[0]["start"][1] == json!(10.0), "{g}");
}

/// A Pierce to an earlier sketch's Bezier live names by its id alone (c2-surf-workshop-pipe's Loft profiles on Side
/// profile's JHt / JHV): ours has no body edge there, so the sketch curve with live's ends is the one; a point and a
/// curve both pierce it.
#[test]
fn a_pierce_to_a_sketch_bezier_by_its_id_takes_that_curve() {
    let plane = |name: &str| json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": format!("query=dummyQuery(id+\"{name}.planeOp\",EntityType.FACE);") }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": plane("Top"),
          "entities": [{ "btType": "BTMSketchCurveSegment-155", "entityId": "bz", "startPointId": "bz.start", "endPointId": "bz.end", "startParam": 0.0, "endParam": 1.0,
              "geometry": { "btType": "BTCurveGeometryControlPointSpline-2197", "controlPointCount": 4, "dimension": 2, "isPeriodic": false, "isRational": false, "isBezier": true, "degree": 3,
                  "controlPoints": [-0.02, 0.01, -0.01, 0.015, 0.01, 0.005, 0.02, 0.01], "knots": [0, 0, 0, 0, 1, 1, 1, 1] } }], "constraints": [] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": plane("Right"),
          "entities": [{ "btType": "BTMSketchPoint-158", "entityId": "pt", "isConstruction": false, "x": 0.01, "y": 0.0 },
              { "btType": "BTMSketchCurve-4", "entityId": "ci", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.01, "yCenter": 0.005, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          // A point and a curve through where the Bezier pierces the plane (live: pipe's Loft profiles' ellipses).
          "constraints": (["pt", "ci"].iter().map(|l| json!({ "btType": "BTMSketchConstraint-2", "constraintType": "PIERCE", "entityId": format!("p{l}"), "parameters": [
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalEdge", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["JE"] }] },
              { "btType": "BTMParameterString-149", "parameterId": "localEntity", "value": l }] })).collect::<Vec<_>>()) }
    ] });
    let refs = json!({ "index": 1, "id": "JE", "kind": "EDGE", "curveType": "SPLINE", "body": "JX", "bodyType": "SKETCH", "point": [0.0, 0.01, 0.0], "start": [-0.02, 0.01, 0.0], "end": [0.02, 0.01, 0.0], "length": 0.0405 }).to_string();
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("pierce-sketch-bezier.noshape"), &features, parse_refs(&refs)).unwrap();
    assert!(t.step(0).problems.is_empty());
    let step = t.step(1);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert_eq!(g["constraints"].as_array().unwrap().iter().filter(|c| c["type"] == "Pierce").count(), 2, "{g}");
}

/// A sketch whose stored curve lags where live's edge, ending on its plane, pierces it (c2-surf-workshop-pipe's Loft
/// profile 3: its half-ellipse 2.69 mm off the guides, which are live's): the solve onto the edge's end is kept.
#[test]
fn a_solve_onto_lives_pierce_point_is_kept() {
    let plane = |name: &str| json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": format!("query=dummyQuery(id+\"{name}.planeOp\",EntityType.FACE);") }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": plane("Top"),
          "entities": [{ "btType": "BTMSketchCurveSegment-155", "entityId": "bz", "startPointId": "bz.start", "endPointId": "bz.end", "startParam": 0.0, "endParam": 1.0,
              "geometry": { "btType": "BTCurveGeometryControlPointSpline-2197", "controlPointCount": 4, "dimension": 2, "isPeriodic": false, "isRational": false, "isBezier": true, "degree": 3,
                  "controlPoints": [-0.02, 0.01, -0.01, 0.015, -0.005, 0.005, 0.0, 0.01], "knots": [0, 0, 0, 0, 1, 1, 1, 1] } }], "constraints": [] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": plane("Right"),
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "ci", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.01, "yCenter": 0.008, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "PIERCE", "entityId": "pc", "parameters": [
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalEdge", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["JE"] }] },
              { "btType": "BTMParameterString-149", "parameterId": "localEntity", "value": "ci" }] }] }
    ] });
    let refs = json!({ "index": 1, "id": "JE", "kind": "EDGE", "curveType": "SPLINE", "body": "JX", "bodyType": "SKETCH", "point": [-0.009, 0.0105, 0.0], "start": [-0.02, 0.01, 0.0], "end": [0.0, 0.01, 0.0], "length": 0.0215 }).to_string();
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("pierce-point-kept.noshape"), &features, parse_refs(&refs)).unwrap();
    assert!(t.step(0).problems.is_empty());
    let step = t.step(1);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let circle = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "circle").cloned().unwrap_or_default();
    let c = [circle["center"][0].as_f64().unwrap(), circle["center"][1].as_f64().unwrap()];
    assert!(((c[0] - 10.0).hypot(c[1]) - circle["radius"].as_f64().unwrap()).abs() < 1e-6, "the circle through (10, 0) mm: {g}");
}

/// A Concentric between a model point and a circle's centre (c2-surf-workshop-manualblend's Sketch 5: vertex JNE and
/// its profile circle's centre): ours on the circle, not refused as two points.
#[test]
fn a_concentric_of_a_model_point_and_a_circles_centre_takes_the_circle() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "ci", "isConstruction": false, "centerId": "ci.center", "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.005, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "CONCENTRIC", "entityId": "cc", "parameters": [
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalFirst", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["IB"] }] },
              { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "ci.center" }] }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("concentric-model-point.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert!(g["constraints"].as_array().unwrap().iter().any(|c| c["type"] == "Concentric"), "{g}");
}

/// A sketch whose stored geometry lags its model vertex (c2-surf-workshop-cpcurves' Sketch 4: the circle 18.8 mm off
/// JPg, which live re-solves onto it): the solve that puts the point on live's vertex is kept, not taken back.
#[test]
fn a_solve_onto_lives_model_vertex_is_kept() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "ci", "isConstruction": false, "centerId": "ci.center", "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.003, "xCenter": 0.005, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "entityId": "cc", "parameters": [
              { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "ci.center" },
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["IB"] }] }] }] }
    ] });
    let refs = json!({ "index": 0, "id": "IB", "kind": "VERTEX", "point": [0.0, 0.0, 0.0] }).to_string();
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("solve-onto-vertex.noshape"), &features, parse_refs(&refs)).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let circle = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "circle").cloned().unwrap_or_default();
    assert_eq!(circle["center"], json!([0.0, 0.0]), "{g}");
}

/// An orphaned Use whose ids name only what the sketch made itself (bracket03-mattie's Sketch 2: live's refs resolve
/// them only after the sketch): drawn where it is stored, as live keeps it, not counted as a Use ours missed.
#[test]
fn an_orphaned_use_naming_its_own_point_is_an_orphan() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [{ "btType": "BTMSketchPoint-158", "entityId": "u", "isConstruction": false, "x": -0.0315, "y": -0.058 }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "PROJECTED", "parameters": [
              { "btType": "BTMParameterEnum-145", "parameterId": "projectionType", "value": "USE" },
              { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "u" },
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["II"] }] }
          ] }] }
    ] });
    let own = LiveRef { kind: "VERTEX".into(), point: Some([-0.0315, -0.058, 0.0]), self_made: true, ..Default::default() };
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("orphan-own-point.noshape"), &features, [((0, "II".to_string()), own)].into()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert!(g["entities"].as_array().unwrap().iter().any(|e| e["type"] == "point" && e["at"] == json!([-31.5, -58.0])), "{g}");
}

/// A dimension whose model reference names only a point its sketch made itself (c2-extension-spring's Spring 2 DISTANCE
/// to IH) is an orphan, as such a constraint is: not counted, the geometry as solved.
#[test]
fn a_dimension_naming_its_own_point_is_an_orphan() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [segment("ln", (0.0, 0.0), (0.01, 0.0))],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "DISTANCE", "entityId": "d", "parameters": [
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalFirst", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["IH"] }] },
              { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "ln" },
              { "btType": "BTMParameterQuantity-147", "parameterId": "length", "expression": "2.5 mm" }
          ] }] }
    ] });
    let own = LiveRef { kind: "VERTEX".into(), point: Some([0.0, -0.0025, 0.0]), self_made: true, ..Default::default() };
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("orphan-own-dimension.noshape"), &features, [((0, "IH".to_string()), own)].into()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
}

/// A refs line naming a sketch's edge without `bodyType`, at the index of the bodies line that lists it in a SKETCH body,
/// is still a sketch's (c2-extension-spring's Spring 2 EQUAL to Spring's 1 mm line JFN).
#[test]
fn a_refs_line_keeps_its_bodies_lines_sketch() {
    let lines = [json!({ "index": 5, "type": "newSketch", "bodies": [{ "type": "SKETCH", "ids": ["JFP"], "edges": [{ "id": "JFN", "length": 0.001, "midPoint": [0.0127, 0.0, 0.0] }] }] })];
    let refs = json!({ "index": 6, "id": "JFN", "kind": "EDGE", "body": "JFP", "curveType": "LINE", "point": [0.0127, 0.0, 0.0], "length": 0.001 }).to_string();
    let all = live_refs(&lines, &refs);
    assert!(all[&(6, "JFN".to_string())].sketch && all[&(6, "JFN".to_string())].measure == Some(0.001));
}

/// A dimension to a point a deleted feature made (live's `DUMMY` query of its operation: c2-hunting-knife's Sketch 10)
/// is an orphan: live's reference is gone, the geometry as solved.
#[test]
fn a_dimension_to_a_deleted_features_point_is_an_orphan() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let gone = "query=qCompressed(1.0,\"%B5$QueryM4Sa$entityTypeBa$EntityTypeS6$VERTEXSb$historyTypeS8$CREATIONSb$operationIdB2$IdA1Sf.7$FTYadrak9FEMPiGpointOpS9$queryTypeS5$DUMMY\",id);";
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [segment("ln", (0.0, 0.0), (0.01, 0.0))],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "DISTANCE", "entityId": "d", "parameters": [
              { "btType": "BTMParameterQueryList-148", "parameterId": "externalFirst", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": gone, "deterministicIds": [] }] },
              { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "ln" },
              { "btType": "BTMParameterQuantity-147", "parameterId": "length", "expression": "0.5 mm" }
          ] }] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("orphan-gone-dimension.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
}

/// A Coincident to a model vertex live names by its id alone, which the sketch also Uses: on our Use's point, not left
/// to the solved geometry (c2-hex-bookcase-derived's clip: its imported part's corners, no live geometry for them).
#[test]
fn a_coincident_to_a_used_vertex_is_on_the_use() {
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }]);
    let ia = json!({ "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "", "deterministicIds": ["Ia"] }] });
    let mut first = ia.clone();
    first["parameterId"] = json!("externalFirst");
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1", "parameters": top,
          "entities": [{ "btType": "BTMSketchPoint-158", "entityId": "u", "isConstruction": false, "x": 0.01, "y": 0.01 }, segment("ln", (0.0, 0.0), (0.01, 0.01))],
          "constraints": [
              { "btType": "BTMSketchConstraint-2", "constraintType": "PROJECTED", "entityId": "u.project", "parameters": [
                  { "btType": "BTMParameterEnum-145", "parameterId": "projectionType", "value": "USE" },
                  { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "u" }, ia] },
              { "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "entityId": "c", "parameters": [first,
                  { "btType": "BTMParameterString-149", "parameterId": "localSecond", "value": "ln.end" }] }
          ] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("coincident-used-vertex.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(!step.problems.iter().any(|p| p.contains("COINCIDENT")), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert!(g["constraints"].as_array().unwrap().iter().any(|c| c["type"] == "Coincident"), "{g}");
}

/// A text converted to an expression (c2-valve-config's Sketch 3: `toString(roundToPrecision(#espesor_material/mm, 0))`,
/// live's "6"): ours an expression text, evaluated on regeneration, not live's empty value; its height dimensioned on
/// the box's left side by live's name for it.
#[test]
fn a_text_expression_is_translated_as_one() {
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [{ "btType": "BTMSketchTextEntity-1761", "entityId": "t", "baselineStartX": -0.0002, "baselineStartY": 0.007, "baselineDirectionX": 0.0004, "baselineDirectionY": 0.0, "ascent": 0.0045,
              "parameters": [
                  { "btType": "BTMParameterString-149", "parameterId": "fontName", "value": "OpenSans-Bold.ttf" },
                  { "btType": "BTMParameterQuantity-147", "parameterId": "text", "value": 0, "units": "", "expression": "toString(roundToPrecision(6 mm / mm, 0))" },
                  { "btType": "BTMParameterBoolean-144", "parameterId": "mirrorHorizontal", "value": false },
                  { "btType": "BTMParameterBoolean-144", "parameterId": "mirrorVertical", "value": false }
              ] }],
          // Its height by its box's left side (live's name for it).
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "LENGTH", "parameters": [
              { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "t.sketch_text.left" },
              { "btType": "BTMParameterEnum-145", "parameterId": "direction", "value": "MINIMUM" },
              { "btType": "BTMParameterQuantity-147", "parameterId": "length", "expression": "4.5 mm" }
          ] }] }
    ], "sketches": { "sketches": [{ "featureId": "FS", "geomEntities": [
        { "id": "t", "entityType": "sketchText", "startPoint": [-0.0018872, 0.002], "direction": [0.0037744, 0.0], "textAscent": 0.0045, "text": "" }
    ] }] } });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("text-expression.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    assert_eq!(step.status.as_deref(), Some("Ok"), "{:?}", step.message);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    assert_eq!(g["texts"][0]["text"], "toString(roundToPrecision(6 mm / mm, 0))", "{g}");
    let dims = g["constraints"].as_array().unwrap().iter().filter(|c| c["id"].as_str().is_some_and(|i| i.starts_with("dim:"))).count();
    assert_eq!(dims, 1, "the height: {g}");
    // "6": its outline and its counter, where live's MIDPOINT solved it (the stored baseline is at y 7 mm): centred
    // on x 0 between y 2 and 6.5 mm.
    let regions = g["regions"].as_array().unwrap();
    assert_eq!(regions.len(), 2, "{g}");
    let outer = regions.iter().max_by(|a, b| a["area"].as_f64().unwrap().total_cmp(&b["area"].as_f64().unwrap())).unwrap();
    let (lo, hi) = (&outer["bounds"]["min"], &outer["bounds"]["max"]);
    let at = |v: &Value, i: usize| v[i].as_f64().unwrap();
    assert!(((at(lo, 0) + at(hi, 0)) / 2.0).abs() < 0.2 && at(lo, 1) > 1.9 && at(hi, 1) < 6.6, "{outer}");
}

/// Live's constraints that had no counterpart in the translator (c2 corpus): an elliptical arc's QUADRANT point,
/// VERTICAL major axis and MINOR_DIAMETER, two pieces of one trimmed ellipse COINCIDENT, a point MIRRORed onto itself
/// (on the mirror line), a spline handle's LENGTH. All taken, nothing moved.
#[test]
fn lives_ellipse_mirror_and_handle_constraints_translate() {
    let seg = |id: &str, t: [f64; 2], g: Value| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "centerId": format!("{id}.center"), "startParam": t[0], "endParam": t[1], "geometry": g });
    let ellipse = json!({ "btType": "BTCurveGeometryEllipse-1189", "radius": 0.01275, "minorRadius": 0.012, "xCenter": 0.0, "yCenter": 0.0015, "xDir": 0.0, "yDir": 1.0, "clockwise": false });
    let line = |id: &str, p: [f64; 2], d: [f64; 2], t: [f64; 2], construction: bool| {
        let mut l = seg(id, t, json!({ "btType": "BTCurveGeometryLine-117", "pntX": p[0], "pntY": p[1], "dirX": d[0], "dirY": d[1] }));
        l["isConstruction"] = json!(construction);
        l
    };
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let q = |id: &str, e: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": e });
    let c = |ty: &str, params: Vec<Value>| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "parameters": params });
    let tau = std::f64::consts::TAU;
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [
              seg("e1", [0.6828, 5.6004], ellipse.clone()),
              seg("e2", [5.9, 0.4 + tau], ellipse),
              line("q", [0.0, -0.01125], [0.0, 1.0], [0.0, 0.001], true),
              line("m", [0.03, 0.0], [0.0, 1.0], [-0.01, 0.01], true),
              { "btType": "BTMSketchPoint-158", "entityId": "p1", "isConstruction": false, "x": 0.03, "y": 0.005 },
              { "btType": "BTMSketchPoint-158", "entityId": "p2", "isConstruction": false, "x": 0.03, "y": 0.005 },
              { "btType": "BTMSketchCurveSegment-155", "entityId": "sp", "startPointId": "sp.start", "endPointId": "sp.end", "startParam": 0.0, "endParam": 1.0,
                "geometry": { "btType": "BTCurveGeometryInterpolatedSpline-116", "isPeriodic": false, "interpolationPoints": [0.05, 0.0, 0.07, 0.01, 0.09, 0.0],
                              "startDerivativeX": 0.03, "startDerivativeY": 0.03, "endDerivativeX": 0.03, "endDerivativeY": -0.03 } }
          ],
          "constraints": [
              c("QUADRANT", vec![s("localFirst", "q.start"), s("localSecond", "e1")]),
              c("VERTICAL", vec![s("localFirst", "e1")]),
              c("COINCIDENT", vec![s("localFirst", "e1"), s("localSecond", "e2")]),
              c("MINOR_DIAMETER", vec![s("localFirst", "e1"), q("length", "24 mm")]),
              c("MIRROR", vec![s("localFirst", "p1"), s("localSecond", "p2"), s("localMirror", "m")]),
              c("LENGTH", vec![s("localFirst", "sp.startHandle"), q("length", "7.0710678 mm")]),
              // (An angle to a handle line: our handle arm, c2-hunting-knife's Sketch 1.)
              c("ANGLE", vec![s("localFirst", "sp.endHandle"), s("localSecond", "m"), q("angle", "45 deg")])
          ] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("untranslated-constraints.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let arcs: Vec<&Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "elliptical_arc").collect();
    assert_eq!(arcs.len(), 2, "{g}");
    for a in &arcs {
        assert_eq!((a["center"].clone(), a["major"].clone(), a["minor_radius"].clone()), (json!([0.0, 1.5]), json!([0.0, 12.75]), json!(12.0)), "{a}");
    }
    let types: Vec<&str> = g["constraints"].as_array().unwrap().iter().filter_map(|c| c["type"].as_str()).collect();
    for want in ["Quadrant", "Vertical", "Coincident", "Angle"] {
        assert!(types.contains(&want), "{want}: {types:?}");
    }
}

/// Live's sketch patterns (CIRCULAR_PATTERN about a pivot, a two-direction LINEAR_PATTERN): the instances drawn as
/// live stores them come out linked as our pattern tool links its copies, so a seed's edit carries them.
#[test]
fn lives_sketch_patterns_are_linked() {
    let circle = |id: &str, c: [f64; 2], r: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "centerId": format!("{id}.center"), "geometry": { "btType": "BTCurveGeometryCircle-115", "xCenter": c[0], "yCenter": c[1], "radius": r, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let point = |id: &str, x: f64, y: f64| json!({ "btType": "BTMSketchPoint-158", "entityId": id, "isConstruction": false, "x": x, "y": y });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let b = |id: &str, v: bool| json!({ "btType": "BTMParameterBoolean-144", "parameterId": id, "value": v });
    let c = |ty: &str, params: Vec<Value>| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "parameters": params });
    let (r, n) = (0.02, 3);
    let mut entities = vec![point("o", 0.0, 0.0)];
    let mut circular = vec![s("localPivot", "o"), b("openPattern", false)];
    for k in 0..n {
        let a = std::f64::consts::TAU * k as f64 / n as f64;
        let id = format!("c{k}");
        entities.push(circle(&id, [r * a.cos(), r * a.sin()], 0.004));
        circular.push(s(&format!("localInstance0,{k}"), &id));
        circular.push(s(&format!("localInstance1,{k}"), &format!("{id}.center")));
    }
    let mut linear = Vec::new();
    for a in 0..2 {
        for bb in 0..3 {
            let id = format!("p{a}{bb}");
            entities.push(point(&id, 0.05 + 0.01 * bb as f64, 0.03 * a as f64));
            linear.push(s(&format!("localInstance0,{a},{bb}"), &id));
        }
    }
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": entities,
          "constraints": [c("CIRCULAR_PATTERN", circular), c("LINEAR_PATTERN", linear)] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("patterns.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let sketch = step.ours.unwrap();
    let g = t.call("sketch_get", json!({ "sketch": sketch })).unwrap();
    let count = |ty: &str| g["constraints"].as_array().unwrap().iter().filter(|c| c["type"] == ty).count();
    // Each instance circle's centre to its seed's and the circle to its seed (its radius), no Equal (as live); each
    // grid point but the two reference copies (one step along each direction, as our tool leaves them).
    assert_eq!((count("Circular pattern"), count("Equal"), count("Linear pattern")), (4, 0, 3), "{g}");
    // The seed circle dimensioned further out: its instances follow round the pivot.
    let seed = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "circle" && e["center"] == json!([20.0, 0.0])).unwrap()["center_point"].clone();
    let pivot = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "point" && e["at"] == json!([0.0, 0.0])).unwrap()["id"].clone();
    t.call("sketch_dimension", json!({ "sketch": sketch, "entities": [pivot, seed], "kind": "distance", "value": "30 mm" })).unwrap();
    let g = t.call("sketch_get", json!({ "sketch": sketch })).unwrap();
    let radii: Vec<f64> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "circle").map(|e| (e["center"][0].as_f64().unwrap().hypot(e["center"][1].as_f64().unwrap()) * 1e6).round() / 1e6).collect();
    assert_eq!(radii, vec![30.0; 3], "{g}");
}

/// Live's OFFSET as a slot keeps it (exercise-chino): the sides and end caps tied to the centre line by offset pairs,
/// the first an end point and its cap. Linked as our Offset tool links its copies: a new cap radius moves the sides.
#[test]
fn lives_offsets_are_linked() {
    let line = |id: &str, p: [f64; 2], d: [f64; 2], t: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": t[0], "endParam": t[1], "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": p[0], "pntY": p[1], "dirX": d[0], "dirY": d[1] } });
    let arc = |id: &str, c: [f64; 2], r: f64, t: [f64; 2]| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "centerId": format!("{id}.center"), "startParam": t[0], "endParam": t[1], "geometry": { "btType": "BTCurveGeometryCircle-115", "xCenter": c[0], "yCenter": c[1], "radius": r, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let s = |id: &str, v: &str| json!({ "btType": "BTMParameterString-149", "parameterId": id, "value": v });
    let c = |ty: &str, params: Vec<Value>| json!({ "btType": "BTMSketchConstraint-2", "constraintType": ty, "parameters": params });
    let off = |second: &str, copy: &str| c("OFFSET", vec![s("localMaster", "m.end"), s("localOffset", "cap1"), s("localSecond", second), s("localSecondOffset", copy)]);
    let pi = std::f64::consts::PI;
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "queryString": "query=dummyQuery(id+\"Top.planeOp\",EntityType.FACE);" }] }],
          "entities": [
              { "btType": "BTMSketchCurveSegment-155", "entityId": "m", "isConstruction": true, "startPointId": "m.start", "endPointId": "m.end", "startParam": 0.0, "endParam": 0.03,
                "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": 0.0, "pntY": 0.0, "dirX": 1.0, "dirY": 0.0 } },
              line("top", [0.0, 0.005], [1.0, 0.0], [0.0, 0.03]),
              line("bottom", [0.03, -0.005], [-1.0, 0.0], [0.0, 0.03]),
              arc("cap1", [0.03, 0.0], 0.005, [-pi / 2.0, pi / 2.0]),
              arc("cap0", [0.0, 0.0], 0.005, [pi / 2.0, 3.0 * pi / 2.0])
          ],
          "constraints": [off("m.end", "cap1"), off("m", "top"), off("m", "bottom"), off("m.start", "cap0")] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("offsets.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let sketch = step.ours.unwrap();
    let g = t.call("sketch_get", json!({ "sketch": sketch })).unwrap();
    assert_eq!(g["constraints"].as_array().unwrap().iter().filter(|c| c["type"] == "Offset").count(), 4, "{g}");
    let cap = g["entities"].as_array().unwrap().iter().find(|e| e["type"] == "arc" && e["center"] == json!([30.0, 0.0])).unwrap()["id"].clone();
    t.call("sketch_dimension", json!({ "sketch": sketch, "entities": [cap], "kind": "radius", "value": "6 mm" })).unwrap();
    let g = t.call("sketch_get", json!({ "sketch": sketch })).unwrap();
    let ys: Vec<f64> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line" && e["construction"] != json!(true)).map(|e| (e["start"][1].as_f64().unwrap() * 1e6).round() / 1e6).collect();
    assert_eq!(ys, vec![6.0, -6.0], "{g}");
}

/// Sketch text as live stores it (BTMSketchTextEntity: its first baseline's
/// start and direction, the ascent, the font file): the Text tool's box at
/// that corner and height, turned along the baseline (cf-fix-pcb's Sketch 4).
#[test]
fn sketch_text_is_placed_as_lives() {
    let p = |id: &str, v: Value| json!({ "parameterId": id, "value": v });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchTextEntity-1761", "entityId": "txt", "isConstruction": false,
              "parameters": [p("fontName", json!("OpenSans-Bold.ttf")), p("text", json!("HI")), p("mirrorHorizontal", json!(false)), p("mirrorVertical", json!(false))],
              "baselineStartX": 0.01, "baselineStartY": 0.005, "baselineDirectionX": 0.006, "baselineDirectionY": 0.006, "ascent": 0.004 }],
          "constraints": [] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("sketch-text.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    assert!(step.problems.is_empty(), "{:?}", step.problems);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let points: Vec<[f64; 2]> = g["entities"].as_array().unwrap().iter().flat_map(|e| ["at", "start", "end"].map(|k| e[k].clone())).filter_map(|v| Some([v[0].as_f64()?, v[1].as_f64()?])).collect();
    assert!(!points.is_empty(), "{g}");
    // The glyphs lie up and to the right of (10, 5) mm, along 45°.
    let n = points.len() as f64;
    let c = [points.iter().map(|q| q[0]).sum::<f64>() / n - 10.0, points.iter().map(|q| q[1]).sum::<f64>() / n - 5.0];
    let angle = c[1].atan2(c[0]).to_degrees();
    assert!(c[0] > 0.0 && (angle - 67.5).abs() < 22.5, "centroid {c:?}, {angle}°");
}

/// Sketch text the size live lays it out (live 1922, cf-fix-pcb's "Embossed
/// Letters"): its baseline vector is the text's advance width, `ascent` the
/// capitals' height; live's letters run 103.88 mm (ink) and "b", "d" reach
/// 9.65 mm above the baseline.
#[test]
fn sketch_text_is_the_size_lives_is() {
    let p = |id: &str, v: Value| json!({ "parameterId": id, "value": v });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchTextEntity-1761", "entityId": "txt", "isConstruction": false,
              "parameters": [p("fontName", json!("OpenSans-Regular.ttf")), p("text", json!("Embossed Letters")), p("mirrorHorizontal", json!(false)), p("mirrorVertical", json!(false))],
              "baselineStartX": 0.0, "baselineStartY": 0.0, "baselineDirectionX": 0.10595256497860339, "baselineDirectionY": 0.0, "ascent": 0.009144414216279984 }],
          "constraints": [] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("sketch-text-size.noshape"), &features, Default::default()).unwrap();
    let step = t.step(0);
    let g = t.call("sketch_get", json!({ "sketch": step.ours.unwrap() })).unwrap();
    let regions = g["regions"].as_array().unwrap();
    let (mut lo, mut hi, mut top) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for r in regions {
        lo = lo.min(r["bounds"]["min"][0].as_f64().unwrap());
        hi = hi.max(r["bounds"]["max"][0].as_f64().unwrap());
        top = top.max(r["bounds"]["max"][1].as_f64().unwrap());
    }
    assert!((hi - lo - 103.88).abs() < 0.6, "ink width {} mm", hi - lo);
    assert!((top - 9.65).abs() < 0.1, "tallest letters {top} mm");
}

/// An Extrude saved before Symmetric was a checkbox (endBound SYMMETRIC):
/// the block 20 mm deep about the sketch plane.
#[test]
fn an_old_symmetric_extrude_is_read() {
    let (mut features, mut live, refs) = block_model();
    features["features"].as_array_mut().unwrap().truncate(2);
    for p in features["features"][1]["parameters"].as_array_mut().unwrap() {
        if p["parameterId"] == "endBound" {
            p["value"] = json!("SYMMETRIC");
        }
    }
    live.truncate(2);
    for p in live[1]["parts"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("area");
        p["bbox"] = json!({ "min": [0.0, 0.0, -0.01], "max": [0.06, 0.04, 0.01] });
    }
    let r = run_model("old-symmetric", &features, &live, &refs);
    assert_eq!((r.matching, r.features), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// An assembly's sources: a second Part Studio translated into a new tab of
/// the same document (`open_in`); each tab has its own part, the first is
/// untouched.
#[test]
fn a_second_part_studio_goes_into_its_own_tab() {
    let (features, live, refs) = block_model();
    let all = live_refs(&live, &refs);
    let mut ctx = Ctx::new();
    let path = scratch("two-studios.noshape");
    {
        let mut t = Translator::open(&mut ctx, &path, &features, all.clone()).unwrap();
        for k in 0..t.len() {
            assert!(t.step(k).ours.is_some());
        }
    }
    {
        let mut t = Translator::open_in(&mut ctx, "Bracket", &features, all).unwrap();
        for k in 0..t.len() {
            let s = t.step(k);
            assert!(s.ours.is_some(), "{}: {:?}", s.name, s.problems);
        }
    }
    let run = |ctx: &mut Ctx, tool: &str, args: Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap().value;
    for tab in ["Part Studio 1", "Bracket"] {
        let p = run(&mut ctx, "query_parts", json!({ "tab": tab }));
        assert_eq!(p["parts"].as_array().map(Vec::len), Some(1), "{tab}: {p}");
        assert_eq!((p["parts"][0]["faces"].as_u64(), p["parts"][0]["edges"].as_u64()), (Some(8), Some(17)), "{tab}: {p}");
    }
    // An instance of it placed by live's occurrence transform (row-major,
    // metres): turned 90° about Z, moved to (100, 20, 0) mm.
    run(&mut ctx, "assembly_insert", json!({ "source": "Bracket" }));
    let mut t = Translator::open_in(&mut ctx, "Unused", &json!({ "features": [] }), Default::default()).unwrap();
    t.place("Assembly 1", "Bracket <1>", &[0.0, -1.0, 0.0, 0.1, 1.0, 0.0, 0.0, 0.02, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]).unwrap();
    let list = t.call("assembly_list", json!({ "tab": "Assembly 1" })).unwrap();
    let i = &list["instances"][0];
    let near = |v: &Value, want: &[f64]| want.iter().enumerate().all(|(k, w)| (v[k].as_f64().unwrap() - w).abs() < 1e-6);
    assert!(near(&i["translation"], &[100.0, 20.0, 0.0]) && near(&i["rotation"], &[0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2]), "{i}");
}

/// Live's assemblies (`<name>/assembly.json` and `<name>/studios/<element>.json`
/// with `<element>.parts.json`): each rebuilt, its occurrences and mates
/// compared with live.
#[test]
#[ignore = "T2: live's assemblies from /root/parity/models (other people's work, never in the repo)"]
fn parity_assemblies() {
    let root = PathBuf::from(std::env::var("NOSHAPE_PARITY_ASSEMBLIES").unwrap_or_else(|_| "/root/parity/models".into()));
    let dirs = parity_documents(&root, std::env::var("NOSHAPE_PARITY_ONLY").ok().as_deref(), |p| p.join("assembly.json").is_file());
    let read = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let (mut docs, mut matching, mut mates, mut mates_matching, mut occurrences, mut occurrences_matching) = (0, 0, 0, 0, 0, 0);
    let (mut bom_rows, mut bom_matching) = (0, 0);
    // Each document's assembly, then its other top-level assemblies (source.json "extraAssemblies": <dir>/assembly.json
    // etc., the document's studios shared), named <document>+<assembly name> ("asm-scissor-lift+assembly-3").
    // NOSHAPE_PARITY_ONLY=<name>[,<name>…]: those alone.
    let only = std::env::var("NOSHAPE_PARITY_ONLY").ok();
    let mut cases: Vec<(PathBuf, String, PathBuf, Option<std::collections::HashSet<String>>)> = Vec::new();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        cases.push((dir.clone(), name.clone(), dir.clone(), None));
        for (_, extra) in read(&dir.join("source.json")).and_then(|s| s["extraAssemblies"].as_object().cloned()).into_iter().flatten() {
            let (Some(sub), Some(title)) = (extra["dir"].as_str(), extra["name"].as_str()) else { continue };
            let studios = extra["studios"].as_array().into_iter().flatten().filter_map(|s| s.as_str()?.split_whitespace().next().map(str::to_string)).collect();
            cases.push((dir.clone(), format!("{name}+{}", title.to_lowercase().replace(' ', "-")), dir.join(sub), Some(studios)));
        }
    }
    cases.retain(|(_, name, _, _)| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == name)));
    let mut unread: Vec<String> = Vec::new();
    for (dir, name, asm_dir, only_studios) in cases {
        let Some(mut asm) = read(&asm_dir.join("assembly.json")) else {
            println!("{name}: unreadable assembly.json");
            unread.push(name);
            continue;
        };
        // Live's multi-level BOM (live 11-15 19:49: GET …/bom?indented=true&multiLevel=true).
        if let Some(bom) = read(&asm_dir.join("bom.json")) {
            asm["liveBom"] = bom;
        }
        // Its subassemblies' own properties (live 11-17: studios/<element>.asm-metadata.json, by configuration).
        for e in std::fs::read_dir(dir.join("studios")).into_iter().flatten().filter_map(|e| e.ok()) {
            let file = e.file_name().to_string_lossy().to_string();
            if let Some(element) = file.strip_suffix(".asm-metadata.json")
                && let Some(m) = read(&e.path())
            {
                asm["subAssemblyMetadata"][element] = m;
            }
        }
        // Live's mate messages and unresolved connectors (live / live2 11-15: `mate-messages.json`).
        if let Some(m) = read(&asm_dir.join("mate-messages.json")).or_else(|| read(&asm_dir.join("mate-statuses.json"))) {
            asm["liveMateMessages"] = m;
        }
        // Studios no instance uses whose sketch a Frame elsewhere takes as its profile: built too, with no parts.
        // (Studios whose sketches the assembly inserts, "Sketch 1 <1>": built without parts, asm-keyboard-pattern's a66ca5.)
        let sketch_sources: std::collections::HashSet<String> = std::iter::once(&asm["rootAssembly"])
            .chain(asm["subAssemblies"].as_array().into_iter().flatten())
            .flat_map(|l| l["instances"].as_array().into_iter().flatten())
            .filter(|i| i["type"] == "Feature")
            .filter_map(|i| i["elementId"].as_str().map(str::to_string))
            .collect();
        let profile_sources: std::collections::HashSet<String> = std::fs::read_dir(dir.join("studios"))
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|e| read(&e.path()))
            .flat_map(|s| s["features"].as_array().cloned().unwrap_or_default())
            .flat_map(|f| f["parameters"].as_array().cloned().unwrap_or_default())
            .filter(|p| p["parameterId"] == "profileSketch")
            .filter_map(|p| p["namespace"].as_str()?.split("::").find_map(|x| x.strip_prefix('e')).map(str::to_string))
            .collect();
        // The Part Studios its Derived features take parts from (derived/<element id>/, laid out as a Part Studio
        // corpus document), for every studio's translator.
        let mut derived = serde_json::Map::new();
        for d in std::fs::read_dir(dir.join("derived")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("features.json").is_file()) {
            let Some(element) = d.file_name().map(|n| n.to_string_lossy().to_string()) else { continue };
            if let Some((doc, lines, refs)) = read_model(&d) {
                derived.insert(element, json!({ "doc": doc, "live": lines, "refs": refs }));
            }
        }
        // Feature Studios fetched beside the studios (<element>.fs, laid out as a Part Studio corpus'): the ones the
        // studios' own import from other elements (live, dx 11-15 19:19: asm-bjr-config's Kerf Compensation and Text).
        let mut fetched = json!({});
        read_studios(&dir, &mut fetched);
        let mut studios = Vec::new();
        for e in std::fs::read_dir(dir.join("studios")).into_iter().flatten().filter_map(|e| e.ok()) {
            let file = e.file_name().to_string_lossy().to_string();
            let Some(element) = file.strip_suffix(".json").filter(|s| !s.ends_with(".parts") && !s.ends_with(".mass") && !s.ends_with(".sketches") && !s.ends_with(".metadata")) else { continue };
            if only_studios.as_ref().is_some_and(|o| !o.contains(element)) {
                continue;
            }
            // Live's per-feature lines (<element>.live.jsonl, live's layout, 1842).
            let live: Vec<Value> = std::fs::read_to_string(dir.join("studios").join(format!("{element}.live.jsonl"))).map(|t| t.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|l| l.get("index").is_some()).collect()).unwrap_or_default();
            // Its parts: <element>.parts.json, else the last state of live's lines (a suppressed feature's line lists
            // none: the one before it).
            let last_state = || live.iter().rev().find(|l| l["status"] != "SUPPRESSED").map(|l| l["parts"].clone()).filter(|p| p.as_array().is_some_and(|a| !a.is_empty()));
            // Else (live's later fetches: <element>.mass.json only) the parts the assembly's instances name ("Part 1 <2>"
            // → "Part 1"), at every level.
            let from_instances = || {
                let levels = std::iter::once(&asm["rootAssembly"]).chain(asm["subAssemblies"].as_array().into_iter().flatten());
                let mut seen = std::collections::BTreeMap::new();
                for i in levels.flat_map(|l| l["instances"].as_array().into_iter().flatten()).filter(|i| i["elementId"] == element) {
                    if let (Some(pid), Some(name)) = (i["partId"].as_str(), i["name"].as_str()) {
                        seen.entry(pid.to_string()).or_insert_with(|| name.rsplit_once(" <").map_or(name, |(n, _)| n).to_string());
                    }
                }
                // With live's volume band (m³) from <element>.mass.json, to find the part when ours has another name.
                let mass = read(&dir.join("studios").join(format!("{element}.mass.json")));
                let band = |p: &str| mass.as_ref().and_then(|m| m["bodies"][p]["volume"].as_array().cloned()).filter(|v| v.len() >= 3).map(|v| serde_json::json!([v[1], v[2]]));
                // And its centroid (m), to find it when its volume is off (asm-infento-subs' "7\" Wheel asm").
                let centroid = |p: &str| mass.as_ref().and_then(|m| m["bodies"][p]["centroid"].as_array().cloned()).filter(|c| c.len() >= 3).map(|c| serde_json::json!(c[..3]));
                // Every final part of the studio (the instanced ones named), for the part ids' creation order.
                let mut list: Vec<Value> = seen.iter().map(|(p, n)| serde_json::json!({ "partId": p, "name": n, "volume": band(p), "centroid": centroid(p) })).collect();
                for p in mass.as_ref().and_then(|m| m["bodies"].as_object()).into_iter().flat_map(|b| b.keys()) {
                    if !seen.contains_key(p) {
                        list.push(serde_json::json!({ "partId": p, "volume": band(p), "centroid": centroid(p) }));
                    }
                }
                (!seen.is_empty()).then_some(Value::Array(list))
            };
            let (Some(mut features), Some(mut parts)) = (read(&e.path()), read(&dir.join("studios").join(format!("{element}.parts.json"))).or_else(last_state).or_else(from_instances).or_else(|| (profile_sources.contains(element) || sketch_sources.contains(element)).then(|| json!([])))) else { continue };
            // Live's lines list no composite parts (asm-infento-subs 1dc32b's Seatboard, Ducktail board, 7" Wheel asm):
            // those of its metadata, with their volume band and centroid from <element>.mass.json.
            if let (Some(list), Some(m)) = (parts.as_array_mut(), read(&dir.join("studios").join(format!("{element}.metadata.json")))) {
                let mass = read(&dir.join("studios").join(format!("{element}.mass.json")));
                let configs = &m["configurations"];
                let items = configs["default"]["items"].as_array().or_else(|| configs.as_object()?.values().next()?["items"].as_array()).cloned().unwrap_or_default();
                for it in items.iter().filter(|it| it["partType"] == "composite") {
                    let Some(pid) = it["partId"].as_str() else { continue };
                    if list.iter().any(|p| p["partId"] == pid) {
                        continue;
                    }
                    let name = it["properties"].as_array().into_iter().flatten().find(|p| p["name"] == "Name").and_then(|p| p["value"].as_str());
                    let body = mass.as_ref().map(|m| &m["bodies"][pid]);
                    let volume = body.and_then(|b| b["volume"].as_array()).filter(|v| v.len() >= 3).map(|v| json!([v[1], v[2]]));
                    let centroid = body.and_then(|b| b["centroid"].as_array()).filter(|c| c.len() >= 3).map(|c| json!(c[..3]));
                    list.push(json!({ "partId": pid, "name": name, "volume": volume, "centroid": centroid, "bodyType": "composite" }));
                }
            }
            if !live.is_empty() {
                features["live"] = Value::Array(live.clone());
            }
            add_imported_studios(&mut features, &fetched);
            if let Ok(refs) = std::fs::read_to_string(dir.join("studios").join(format!("{element}.refs.jsonl"))) {
                features["refs"] = json!(refs);
            }
            // Its sketches' bodies at the final state (live 2267).
            if let Some(sk) = read(&dir.join("studios").join(format!("{element}.sketches.json"))) {
                features["sketchBodies"] = sk;
            }
            // Its features' own in-context entities (live 19:20: `<element>.context.jsonl`).
            if let Ok(t) = std::fs::read_to_string(dir.join("studios").join(format!("{element}.context.jsonl"))) {
                features["contextEntities"] = t.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).collect();
            }
            // Live's frames of its in-feature mate connectors (live 2632: `{ "connectors": { sub id: frame } }`).
            // Its parts' properties as the user set them (live's GET /metadata per configuration: `{ "configurations":
            // { <fullConfiguration>: { "items": [...] } } }`).
            if let Some(m) = read(&dir.join("studios").join(format!("{element}.metadata.json"))) {
                features["partMetadata"] = m;
            }
            if let Some(c) = read(&dir.join("studios").join(format!("{element}.connectors.json"))) {
                features["connectorFrames"] = c["connectors"].clone();
            }
            // The features that first make its parts, where live's lines don't list them (live 3043: `{ "first": { part
            // id: { "featureId" } } }`).
            if let Some(f) = read(&dir.join("studios").join(format!("{element}.first.json"))) {
                features["firstMakers"] = f["first"].clone();
            }
            // Imported files (live's studios/foreign/foreign.json: blob element → file) as the Part Studio corpus'
            // `foreignFiles`.
            // (And imports/<foreign id>.json's, as the Part Studio corpus': asm-scissor-lift fddd23's Import 1 of the motor
            // STEP, fetched for Assembly 3, wasn't built.) A studio's own entries stay.
            if features["foreignFiles"].is_null() {
                if let Some(Value::Object(files)) = read(&dir.join("studios/foreign/foreign.json")) {
                    let foreign = dir.join("studios/foreign");
                    for (k, v) in &files {
                        if let Some(path) = v["path"].as_str() {
                            features["foreignFiles"][k] = json!({ "path": foreign.join(path).to_string_lossy() });
                        }
                    }
                }
                import_files(&dir, &mut features);
            }
            if features["derivedSources"].is_null() && !derived.is_empty() {
                features["derivedSources"] = Value::Object(derived.clone());
            }
            studios.push((element.to_string(), features, parts));
        }
        studios.sort_by(|a, b| a.0.cmp(&b.0));
        // (A Derived from another Part Studio of the same corpus: `fetched_derived_sources` gives it that studio, once for
        // all; copied into each studio here, with its own sources, asm-scissor-lift took 18 GB before its first feature.)
        let mut ctx = Ctx::new();
        let path = scratch(&format!("asm-{name}"));
        let r = rebuild_assembly(&mut ctx, &path, &asm, &studios);
        // NOSHAPE_PARITY_SAVE=<dir>: keep each rebuilt assembly there as <name>.noshape (qa's heavy-assembly feel runs).
        if let Some(keep) = std::env::var_os("NOSHAPE_PARITY_SAVE").map(PathBuf::from) {
            drop(ctx);
            std::fs::create_dir_all(&keep).unwrap();
            let made = [path.clone(), path.with_extension("noshape")].into_iter().find(|p| p.is_file());
            for (from, ext) in made.iter().flat_map(|m| ["", "-wal", "-shm"].map(|ext| (PathBuf::from(format!("{}{ext}", m.display())), ext))) {
                if from.is_file() {
                    std::fs::copy(&from, keep.join(format!("{name}.noshape{ext}"))).unwrap();
                }
            }
        }
        docs += 1;
        if r.differences.is_empty() && r.untranslated.is_empty() {
            matching += 1;
        }
        mates += r.mates;
        mates_matching += r.mates_matching;
        occurrences += r.occurrences;
        occurrences_matching += r.occurrences_matching;
        bom_rows += r.bom_rows;
        bom_matching += r.bom_matching;
        println!("{name}: {}/{} occurrences placed as live, {}/{} mates as live, {}/{} BOM rows as live", r.occurrences_matching, r.occurrences, r.mates_matching, r.mates, r.bom_matching, r.bom_rows);
        for d in &r.differences {
            println!("  difference: {d}");
        }
        for u in &r.untranslated {
            println!("  untranslated: {u}");
        }
        for d in &r.live_defects {
            println!("  live defect: {d}");
        }
    }
    println!("assemblies: {matching}/{docs} as live, occurrences {occurrences_matching}/{occurrences}, mates {mates_matching}/{mates}, BOM rows {bom_matching}/{bom_rows}");
    assert!(unread.is_empty(), "not measured: {}", unread.join(", "));
    assert!(docs > 0, "no assembly measured");
}

/// A sketch inserted into an assembly (live's instance of type "Feature", asm-keyboard-pattern's "Sketch 1 <1>"): ours
/// of that sketch, placed as live's occurrence.
#[test]
fn a_sketch_instance_is_inserted_as_lives() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] }] });
    let asm = json!({ "rootAssembly": {
        "instances": [{ "id": "IS", "name": "Sketch 1 <1>", "type": "Feature", "featureId": "FS1", "elementId": "E1" }],
        "occurrences": [{ "path": ["IS"], "fixed": false, "transform": [1, 0, 0, 0.01, 0, 1, 0, 0, 0, 0, 1, 0.02, 0, 0, 0, 1] }] },
        "features": { "features": [], "featureStates": {} } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("sketch-instance.noshape"), &asm, &[("E1".into(), studio, json!([]))]);
    assert!(r.untranslated.is_empty() && r.differences.is_empty(), "{r:?}");
    assert_eq!((r.occurrences_matching, r.occurrences), (1, 1), "{r:?}");
}

/// An assembly rebuilt from live's definition: a cylinder's two instances,
/// the first fixed, the second stacked on it by a Revolute (connectors at the
/// centres of the top and bottom edges) and turned 30° after: placed, fixed
/// and mated as live, the turn kept.
#[test]
fn an_assembly_is_rebuilt_as_lives() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let connector = |id: &str, instance: &str, z: f64| json!({ "btType": "BTMMateConnector-66", "featureId": id, "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "CENTER", "path": [instance],
          "entityQuery": format!("query=qContainsPoint(qEverything(EntityType.EDGE), vector(4, 0, {z}) * millimeter);") }] }] });
    let (c, s) = (std::f64::consts::FRAC_PI_6.cos(), std::f64::consts::FRAC_PI_6.sin());
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Part 1 <2>", "type": "Part", "partId": "JHD", "elementId": "E1" }],
            "occurrences": [
                { "path": ["IA"], "fixed": true, "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] },
                { "path": ["IB"], "fixed": false, "transform": [c, -s, 0, 0, s, c, 0, 0, 0, 0, 1, 0.02, 0, 0, 0, 1] }] },
        "features": { "features": [{ "btType": "BTMMate-64", "featureId": "M1", "name": "Revolute 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "REVOLUTE" },
            { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": "MA" }, { "featureId": "MB" }] }],
            "mateConnectors": [connector("MA", "IA", 20.0), connector("MB", "IB", 0.0)] }],
          "featureStates": { "M1": { "featureStatus": "OK" } } } });
    let mut ctx = Ctx::new();
    let (off_studio, off_parts) = (studio.clone(), parts.clone());
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert!(r.untranslated.is_empty() && r.differences.is_empty(), "{r:?}");
    assert_eq!((r.occurrences_matching, r.occurrences, r.mates_matching, r.mates), (2, 2, 1, 1));
    // Live's multi-level BOM: one row, the cylinder twice; another quantity is a difference.
    let bom = |quantity: u32| json!({ "root": { "bom": { "bomTable": { "items": [{ "itemSource": { "indentLevel": 0 }, "name": "Part 1", "quantity": quantity, "partNumber": "", "description": "", "material": { "displayName": "" } }] } } } });
    let mut with_bom = asm.clone();
    with_bom["liveBom"] = bom(2);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-bom.noshape"), &with_bom, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.bom_matching, r.bom_rows), (1, 1), "{r:?}");
    with_bom["liveBom"] = bom(3);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-bom3.noshape"), &with_bom, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.bom_matching, r.bom_rows), (0, 1), "{r:?}");
    assert!(r.differences.iter().any(|d| d.starts_with("BOM row 1 ")), "{r:?}");
    // Part 1 <2> an instance of a pattern live can't compute: live's BOM leaves it out, ours counts it (a live
    // defect, asm-pattern-std's Linear pattern 5); with the pattern OK, ×1 against ours' ×2 stays a difference.
    with_bom["liveBom"] = bom(1);
    with_bom["rootAssembly"]["patterns"] = json!([{ "id": "PAT1", "name": "Linear pattern 1", "seedToPatternInstances": { "IA": ["IB"] } }]);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-bom-pattern-ok.noshape"), &with_bom, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.bom_matching, r.live_defects.len()), (0, 0), "{r:?}");
    with_bom["liveMateMessages"] = json!({ "PAT1": { "name": "Linear pattern 1", "status": "ERROR", "message": "Linear pattern 1 has error: Failed to compute pattern direction." } });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-bom-pattern.noshape"), &with_bom, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.bom_matching, r.bom_rows, r.live_defects.len()), (1, 1, 1), "{r:?}");
    // Its state only in the feature list's, under the feature's own id (asm-pattern-std: Man5… in the tree, M26C… listed).
    with_bom["liveMateMessages"] = Value::Null;
    let features = with_bom["features"].clone();
    with_bom["features"]["features"].as_array_mut().unwrap().push(json!({ "name": "Linear pattern 1", "featureId": "FPAT1" }));
    with_bom["features"]["featureStates"]["FPAT1"] = json!({ "featureStatus": "ERROR" });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-bom-pattern-state.noshape"), &with_bom, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.bom_matching, r.bom_rows, r.live_defects.len()), (1, 1, 1), "{r:?}");
    with_bom["features"] = features;
    with_bom["rootAssembly"]["patterns"] = Value::Null;
    // The properties the user set on the part (live's metadata): its row's part number, description and material.
    let prop = |name: &str, value: Value| json!({ "name": name, "value": value, "propertySource": 3 });
    let mut with_meta = off_studio.clone();
    with_meta["partMetadata"] = json!({ "configurations": { "default": { "items": [{ "partId": "JHD", "properties": [
        prop("Name", json!("Pin")), prop("Part number", json!("PN-1")), prop("Description", json!("Turned")), prop("Material", json!({ "displayName": "Steel ", "libraryName": "Onshape Material Library" })),
        { "name": "Vendor", "value": "Not the user's", "propertySource": 1 }] }] } } });
    with_bom["liveBom"] = json!({ "root": { "bom": { "bomTable": { "items": [{ "itemSource": { "indentLevel": 0 }, "name": "Pin", "quantity": 2, "partNumber": "PN-1", "description": "Turned", "material": { "displayName": "Steel " } }] } } } });
    // (Live's wire part, a Helix's "Curve 1", is no part of ours: it doesn't rename ours.)
    let with_curve = json!([{ "partId": "JHD", "name": "Part 1", "bodyType": "solid" }, { "partId": "JiD", "name": "Curve 1", "bodyType": "wire" }]);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-meta.noshape"), &with_bom, &[("E1".into(), with_meta, with_curve)]);
    assert_eq!((r.bom_matching, r.bom_rows), (1, 1), "{r:?}");
    // Live's Revolute in error with its connectors unresolved (red in its dialog, or its tooltip's message): ours
    // leaves those ends unresolved too, the mate in error as live's (lead 11-18: a reference live can't resolve is
    // never ours to find); without either, ours solving it is a difference.
    let mut defect = asm.clone();
    defect["features"]["featureStates"]["M1"]["featureStatus"] = json!("ERROR");
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-defect0.noshape"), &defect, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.mates_matching, r.live_defects.len()), (0, 0), "{r:?}");
    defect["liveMateMessages"] = json!({ "M1": { "name": "Revolute 1", "status": "ERROR", "message": null, "redFields": ["Mate connector of Part 1 <2>"] } });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-defect.noshape"), &defect, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.mates_matching, r.mates, r.live_defects.len(), r.occurrences_matching), (1, 1, 0, 2), "{r:?}");
    defect["liveMateMessages"] = json!({ "M1": { "name": "Revolute 1", "status": "ERROR", "message": "Mate cannot resolve mate connectors." } });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-defect2.noshape"), &defect, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.mates_matching, r.live_defects.len(), r.occurrences_matching), (1, 0, 2), "{r:?}");
    // An instance of a part live can't resolve (its partId empty): a live defect, not an occurrence counted.
    let mut lost = asm.clone();
    lost["rootAssembly"]["instances"].as_array_mut().unwrap().push(json!({ "id": "IC", "name": "Part 1 <3>", "type": "Part", "partId": "", "elementId": "E1" }));
    lost["rootAssembly"]["occurrences"].as_array_mut().unwrap().push(json!({ "path": ["IC"], "fixed": false, "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] }));
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-lost.noshape"), &lost, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.occurrences_matching, r.occurrences, r.live_defects.len()), (2, 2, 1), "{r:?}");
    // A connector on a patterned instance: live's path starts with the pattern's id, its occurrence's doesn't.
    let mut patterned = asm.clone();
    patterned["rootAssembly"]["patterns"] = json!([{ "id": "PAT1" }]);
    patterned["features"]["features"][0]["mateConnectors"][1]["parameters"][0]["queries"][0]["path"] = json!(["PAT1", "IB"]);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-patterned.noshape"), &patterned, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert_eq!((r.mates_matching, r.mates), (1, 1), "{r:?}");
    // A connector the mate holds on the assembly's Origin (live: its Z axis picked in the mate's dialog): translated.
    let mut on_origin = asm.clone();
    on_origin["features"]["features"][0]["mateConnectors"][0] = json!({ "btType": "BTMMateConnector-66", "featureId": "MA", "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "queryData": "ORIGIN_Z", "featureId": "Origin" }] }] });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-origin.noshape"), &on_origin, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert!(!r.untranslated.iter().any(|u| u.contains("connectors not translated")), "{r:?}");
    assert_eq!(r.mates, 1, "{r:?}");
    // A connector on a part's own origin (live's PART_ORIGIN, no entity: asm-corexy's Fastened on imported parts):
    // translated, its frame the part's.
    let mut part_origin = asm.clone();
    part_origin["features"]["features"][0]["mateConnectors"][0]["parameters"][0]["queries"][0] = json!({ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "PART_ORIGIN", "path": ["IA"], "entityQuery": "", "deterministicIds": [""] });
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-part-origin.noshape"), &part_origin, &[("E1".into(), off_studio.clone(), off_parts.clone())]);
    assert!(!r.untranslated.iter().any(|u| u.contains("connectors not translated") || u.contains("MA")), "{r:?}");
    assert_eq!(r.mates, 1, "{r:?}");
    // A place the Revolute doesn't allow: freed there, ours solves it back
    // onto the mate, 10 mm.
    let mut off = asm.clone();
    off["rootAssembly"]["occurrences"][1]["transform"][11] = json!(0.03);
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-assembly-off.noshape"), &off, &[("E1".into(), off_studio, off_parts)]);
    assert!(r.differences.iter().any(|d| d.starts_with("Part 1 <2>: freed at live's place, our mates move it 10.000000 mm")), "{r:?}");
}

/// Standard content one fetched studio holds at two sizes (its instances' configuration variables): each size its
/// own BOM row, named and with the material as live's (asm-bjr-config's cap screws M2.5 x 8 / M2 x 5 of one studio).
#[test]
fn standard_content_sizes_name_their_rows() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.002, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "#Length" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Screw x 10" }]);
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let instance = |id: &str, name: &str, length: &str| json!({ "id": id, "name": name, "type": "Part", "partId": "JHD", "elementId": "E1", "isStandardContent": true, "configuration": format!("Length={length}+meter"), "fullConfiguration": format!("Length={length}+meter") });
    let row = |name: &str, length: &str| json!({ "itemSource": { "indentLevel": 0, "elementId": "E1", "partId": "JHD", "fullConfiguration": format!("Length={length}+meter") }, "name": name, "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "Steel" } });
    let asm = json!({
        "rootAssembly": {
            "instances": [instance("IA", "Screw x 10 <1>", "0.01"), instance("IB", "Screw x 20 <1>", "0.02")],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row("Screw x 10", "0.01"), row("Screw x 20", "0.02")] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("standard-sizes.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (2, 2), "{r:?}");
}

/// Live's two parts of one name ("Part 1" twice, alike in volume: asm-robotic-arm 07d06e's) go to two parts of ours, not
/// both to our "Part 1": each instance its own BOM row, as live's.
#[test]
fn alike_named_live_parts_take_two_of_ours() {
    let circle = |id: &str, x: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [circle("c1", 0.0), circle("c2", 0.02)], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let v = std::f64::consts::PI * 0.004 * 0.004 * 0.02;
    let parts = json!([{ "partId": "JHD", "name": "Part 1", "volume": [v * 0.999, v * 1.001] }, { "partId": "JiD", "name": "Part 1", "volume": [v * 0.999, v * 1.001] }]);
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let row = json!({ "itemSource": { "indentLevel": 0 }, "name": "Part 1", "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } });
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Part 1 <2>", "type": "Part", "partId": "JiD", "elementId": "E1" }],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row.clone(), row] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("alike-named-parts.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (2, 2), "{r:?}");
}

/// Live's "Part 2" whose volume fits only our "Part 1", which live's "Part 1" already took (asm-isaac-ball c3fdd4: ours
/// 4 mm³ over live's each): it is our "Part 2" by its name, not our "Part 1" twice.
#[test]
fn a_live_part_fitting_only_a_taken_part_of_ours_goes_by_its_name() {
    let circle = |id: &str, x: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let sketch = |f: &str, name: &str, c: Value| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": f, "name": name,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": [c], "constraints": [] });
    let extrude = |f: &str, name: &str, of: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": f, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": of, "entityType": "FACE" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        sketch("FS1", "Sketch 1", circle("c1", 0.0)), extrude("FE1", "Extrude 1", "FS1", "20 mm"),
        sketch("FS2", "Sketch 2", circle("c2", 0.03)), extrude("FE2", "Extrude 2", "FS2", "20.005 mm"),
    ] });
    // Ours: Part 1 v, Part 2 v * 1.00025. Live's Part 1 fits neither, live's Part 2 only our Part 1.
    let v = std::f64::consts::PI * 0.004 * 0.004 * 0.02;
    let parts = json!([{ "partId": "JGD", "name": "Part 1", "volume": [v * 0.9996, v * 0.9998] }, { "partId": "JpD", "name": "Part 2", "volume": [v * 0.99995, v * 1.0001] }]);
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let row = |n: &str| json!({ "itemSource": { "indentLevel": 0 }, "name": n, "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } });
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JGD", "elementId": "E1" }, { "id": "IB", "name": "Part 2 <1>", "type": "Part", "partId": "JpD", "elementId": "E1" }],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row("Part 1"), row("Part 2")] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("fit-of-a-taken-part.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (2, 2), "{r:?}");
}

/// Two parts one Extrude made, named by live, with live's per-feature lines but no volume band (asm-pattern-std
/// 36b90f's AR-S1-108.2 / AR-S2-108.2): each is ours by the volume of live's line, not one part of ours for both.
#[test]
fn parts_of_one_extrude_are_ours_by_live_lines_volume() {
    let circle = |id: &str, x: f64, r: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let cylinder = |r: f64| std::f64::consts::PI * r * r * 0.02;
    let parts = json!([{ "partId": "JHD", "name": "Small", "volume": cylinder(0.004) }, { "partId": "JHH", "name": "Big", "volume": cylinder(0.006) }]);
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [circle("c1", 0.03, 0.006), circle("c2", 0.0, 0.004)], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ], "live": [{ "index": 1, "name": "Extrude 1", "featureId": "FE1", "status": "OK", "parts": parts.clone() }] });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let row = |n: &str| json!({ "itemSource": { "indentLevel": 0 }, "name": n, "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } });
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Small <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Big <1>", "type": "Part", "partId": "JHH", "elementId": "E1" }],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row("Small"), row("Big")] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("one-extrude-two-parts.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (2, 2), "{r:?}");
}

/// Live parts alike in volume whose fits are all one part of ours another took (asm-welding-config 9c7704: JTD
/// "Part 2" 31,472 mm³ and JqH "Part 6" 31,465 mm³ both fit our Part 2; ours for JqH, 0.4 % over after its fillets, the
/// other body of its Extrude 8): ours is the free part its feature made, not the taken one twice.
#[test]
fn a_live_part_whose_fits_are_taken_is_the_free_part_its_feature_made() {
    let circle = |id: &str, x: f64, r: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let sketch = |f: &str, name: &str, c: Vec<Value>| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": f, "name": name,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": c, "constraints": [] });
    let extrude = |f: &str, name: &str, of: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": f, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": of, "entityType": "FACE" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    // Ours: Part 1 v (Extrude 1); Extrude 2's v * 1.004 and a small one. Live's Part 3 (Extrude 2's) fits only our Part 1.
    let v = std::f64::consts::PI * 0.004 * 0.004 * 0.02;
    let small = std::f64::consts::PI * 0.002 * 0.002 * 0.02008;
    let parts = json!([
        { "partId": "JAD", "name": "Part 1", "volume": [v * 0.9999, v * 1.0001] },
        { "partId": "JBD", "name": "Part 2", "volume": [small * 0.9999, small * 1.0001] },
        { "partId": "JCD", "name": "Part 3", "volume": [v * 0.9998, v * 1.00005] }]);
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        sketch("FS1", "Sketch 1", vec![circle("c1", 0.0, 0.004)]), extrude("FE1", "Extrude 1", "FS1", "20 mm"),
        sketch("FS2", "Sketch 2", vec![circle("c2", 0.03, 0.004), circle("c3", 0.06, 0.002)]), extrude("FE2", "Extrude 2", "FS2", "20.08 mm"),
    ], "live": [
        { "index": 1, "name": "Extrude 1", "featureId": "FE1", "status": "OK", "parts": [{ "partId": "JAD", "name": "Part 1" }] },
        { "index": 3, "name": "Extrude 2", "featureId": "FE2", "status": "OK", "parts": [{ "partId": "JAD", "name": "Part 1" }, { "partId": "JBD", "name": "Part 2" }, { "partId": "JCD", "name": "Part 3" }] }] });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let row = |n: &str| json!({ "itemSource": { "indentLevel": 0 }, "name": n, "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } });
    let instance = |id: &str, name: &str, part: &str| json!({ "id": id, "name": name, "type": "Part", "partId": part, "elementId": "E1" });
    let asm = json!({
        "rootAssembly": {
            "instances": [instance("IA", "Part 1 <1>", "JAD"), instance("IB", "Part 2 <1>", "JBD"), instance("IC", "Part 3 <1>", "JCD")],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }, { "path": ["IC"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row("Part 1"), row("Part 2"), row("Part 3")] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("fits-taken-free-of-its-feature.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (3, 3), "{r:?}");
}

/// A live part whose first feature leaves only a sliver in ours, our part of it coming from a later feature and off
/// live's volume band (asm-tvc-mount's Inner Ring, 11789 mm³ in live, ours 4 % short; the first feature's 0.014 mm³
/// "Part 3" took it and three mates lost their ends): ours is the part nearest live's volume, never the sliver.
#[test]
fn a_live_part_is_never_ours_by_a_sliver() {
    let circle = |id: &str, x: f64, r: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let sketch = |f: &str, name: &str, c: Value| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": f, "name": name,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": [c], "constraints": [] });
    let extrude = |f: &str, name: &str, of: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": f, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": of, "entityType": "FACE" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    // Ours: a 0.0008 mm³ sliver from Extrude 1, the 2262 mm³ ring from Extrude 2; live's ring 4 % more.
    let ring = std::f64::consts::PI * 0.006 * 0.006 * 0.02 * 1.04;
    let parts = json!([{ "partId": "JHD", "name": "Ring", "volume": [ring * 0.9995, ring * 1.0005] }]);
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        sketch("FS1", "Sketch 1", circle("c1", 0.05, 0.0005)), extrude("FE1", "Extrude 1", "FS1", "0.001 mm"),
        sketch("FS2", "Sketch 2", circle("c2", 0.0, 0.006)), extrude("FE2", "Extrude 2", "FS2", "20 mm"),
    ], "live": [{ "index": 1, "name": "Extrude 1", "featureId": "FE1", "status": "OK", "parts": [{ "partId": "JHD", "name": "Ring" }] }] });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let asm = json!({
        "rootAssembly": { "instances": [{ "id": "IA", "name": "Ring <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }], "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} } });
    let mut ctx = Ctx::new();
    rebuild_assembly(&mut ctx, &scratch("never-a-sliver.noshape"), &asm, &[("E1".into(), studio, parts)]);
    let run = |ctx: &mut Ctx, tool: &str, args: Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap().value;
    let list = run(&mut ctx, "assembly_list", json!({ "tab": "Assembly 1" }));
    let source = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Ring <1>").unwrap_or_else(|| panic!("no Ring <1>: {list}"))["source"].clone();
    let q = run(&mut ctx, "query_parts", json!({ "tab": source["part_studio"] }));
    let volume = q["parts"].as_array().unwrap().iter().find(|p| p["id"] == source["part"]).and_then(|p| p["volume"].as_f64()).unwrap_or_else(|| panic!("{source} in {q}"));
    assert!(volume > 2000.0, "the ring, not the sliver: {volume} mm³ ({source})");
}

/// A live part whose feature leaves only a sliver in ours and nothing else of ours fits it (asm-suspension's Knuckle:
/// our 805e29's fillets fail, the 378159 mm³ part a broken body): ours is that sliver, inserted and placed, rather than
/// no instance at all.
#[test]
fn a_live_part_with_only_a_sliver_of_ours_is_still_inserted() {
    let circle = |id: &str, x: f64, r: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let sketch = |f: &str, name: &str, c: Value| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": f, "name": name,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": [c], "constraints": [] });
    let extrude = |f: &str, name: &str, of: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": f, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": of, "entityType": "FACE" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    // Ours: Extrude 1 makes a 0.0008 mm³ sliver where live's Knuckle is 1000 mm³; Extrude 2 the pin, as live's.
    let pin = std::f64::consts::PI * 0.006 * 0.006 * 0.02;
    let parts = json!([
        { "partId": "JKD", "name": "Pin", "volume": [pin * 0.9995, pin * 1.0005] },
        { "partId": "JHD", "name": "Knuckle", "volume": [1e-6 * 0.9995, 1e-6 * 1.0005] },
    ]);
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        sketch("FS1", "Sketch 1", circle("c1", 0.05, 0.0005)), extrude("FE1", "Extrude 1", "FS1", "0.001 mm"),
        sketch("FS2", "Sketch 2", circle("c2", 0.0, 0.006)), extrude("FE2", "Extrude 2", "FS2", "20 mm"),
    ], "live": [
        { "index": 1, "name": "Extrude 1", "featureId": "FE1", "status": "OK", "parts": [{ "partId": "JHD", "name": "Knuckle" }] },
        { "index": 3, "name": "Extrude 2", "featureId": "FE2", "status": "OK", "parts": [{ "partId": "JHD", "name": "Knuckle" }, { "partId": "JKD", "name": "Pin" }] },
    ] });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let asm = json!({
        "rootAssembly": { "instances": [
            { "id": "IA", "name": "Knuckle <1>", "type": "Part", "partId": "JHD", "elementId": "E1" },
            { "id": "IB", "name": "Pin <1>", "type": "Part", "partId": "JKD", "elementId": "E1" },
        ], "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} } });
    let mut ctx = Ctx::new();
    rebuild_assembly(&mut ctx, &scratch("only-a-sliver.noshape"), &asm, &[("E1".into(), studio, parts)]);
    let run = |ctx: &mut Ctx, tool: &str, args: Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap().value;
    let list = run(&mut ctx, "assembly_list", json!({ "tab": "Assembly 1" }));
    let source = |name: &str| list["instances"].as_array().unwrap().iter().find(|i| i["name"] == name).unwrap_or_else(|| panic!("no {name}: {list}"))["source"].clone();
    let (knuckle, pin) = (source("Knuckle <1>"), source("Pin <1>"));
    let q = run(&mut ctx, "query_parts", json!({ "tab": knuckle["part_studio"] }));
    let volume = |of: &Value| q["parts"].as_array().unwrap().iter().find(|p| p["id"] == of["part"]).and_then(|p| p["volume"].as_f64()).unwrap_or_else(|| panic!("{of} in {q}"));
    assert!(volume(&knuckle) < 0.01, "the Knuckle is ours' sliver: {} mm³", volume(&knuckle));
    assert!(volume(&pin) > 2000.0, "the pin is ours' pin: {} mm³", volume(&pin));
}

/// A subassembly rebuilt from live's definition: "Sub" holds the cylinder (fixed inside it); the root has a fixed
/// cylinder and Sub's instance, turned 30° and stacked on it by a Revolute from the root cylinder's top edge to the
/// nested cylinder's bottom edge (its connector's path through Sub). Every occurrence, the nested one too, placed as
/// live's; the mate as live's.
/// An assembly's own mate connector on its origin ("Assembly XY plane": Origin's ORIGIN_Z, as live's clamp-pattern
/// has three of them) is made in ours under its name, and a mate to it is translated and holds: a cylinder standing
/// on the XY plane (its bottom rim's centre, Planar, flipped).
#[test]
fn a_mate_to_an_assembly_origin_connector_is_translated() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let origin = json!({ "btType": "BTMMateConnector-66", "featureType": "mateConnector", "featureId": "MXY", "name": "Assembly XY plane", "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "queryData": "ORIGIN_Z", "featureId": "Origin" }] }] });
    let rim = json!({ "btType": "BTMMateConnector-66", "featureId": "MB", "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "CENTER", "path": ["IA"],
          "entityQuery": "query=qContainsPoint(qEverything(EntityType.EDGE), vector(4, 0, 0) * millimeter);" }] }] });
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }],
            "occurrences": [{ "path": ["IA"], "fixed": false, "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] }] },
        "features": { "features": [origin, { "btType": "BTMMate-64", "featureId": "M1", "name": "Planar 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "PLANAR" },
            { "btType": "BTMParameterBoolean-144", "parameterId": "primaryAxisAlignment", "value": true },
            { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": "MB" }, { "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "featureId": "MXY" }] }],
            "mateConnectors": [rim] }],
          "featureStates": { "M1": { "featureStatus": "OK" } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("origin-connector.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert!(r.untranslated.is_empty() && r.differences.is_empty(), "{r:?}");
    assert_eq!((r.occurrences_matching, r.occurrences, r.mates_matching, r.mates), (1, 1, 1, 1));
}

/// Two live parts alike in volume (asm-tvc-mount's SG90 import, no centroid) take ours in order; each instance's mate
/// connector (its query, else live's point), on the other of ours, swaps them: both pins' Planar mates to the
/// assembly's XY plane resolve and hold.
#[test]
fn alike_parts_are_settled_by_their_mate_connectors() {
    let circle = |id: &str, x: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [circle("c1", 0.0), circle("c2", 0.03)], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let v = std::f64::consts::PI * 0.004 * 0.004 * 0.02;
    let parts = json!([{ "partId": "JHD", "name": "Pin", "volume": [v * 0.999, v * 1.001] }, { "partId": "JiD", "name": "Pin", "volume": [v * 0.999, v * 1.001] }]);
    let origin = json!({ "btType": "BTMMateConnector-66", "featureType": "mateConnector", "featureId": "MXY", "name": "Assembly XY plane", "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "queryData": "ORIGIN_Z", "featureId": "Origin" }] }] });
    // Its query, or (an import's, not read) live's point: the mate's matedEntities.
    let query = |x: f64, readable: bool| if readable { format!("query=qContainsPoint(qEverything(EntityType.EDGE), vector({}, 0, 0) * millimeter);", x * 1e3 + 4.0) } else { "query=qCompressed(1.0,\"%B5$unread\",id);".to_string() };
    let rim = |id: &str, instance: &str, x: f64, readable: bool| json!({ "btType": "BTMMateConnector-66", "featureId": id, "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "CENTER", "path": [instance], "entityQuery": query(x, readable) }] }] });
    let mated = |instance: &str, x: f64| json!({ "matedOccurrence": [instance], "mateConnectorCS": { "origin": [x, 0.0, 0.0], "xAxis": [1.0, 0.0, 0.0], "yAxis": [0.0, 1.0, 0.0], "zAxis": [0.0, 0.0, 1.0] } });
    let origin_cs = json!({ "matedOccurrence": [], "mateConnectorCS": { "origin": [0.0, 0.0, 0.0], "xAxis": [1.0, 0.0, 0.0], "yAxis": [0.0, 1.0, 0.0], "zAxis": [0.0, 0.0, 1.0] } });
    let planar = |id: &str, name: &str, connector: Value| json!({ "btType": "BTMMate-64", "featureId": id, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "PLANAR" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "primaryAxisAlignment", "value": true },
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": connector["featureId"] }, { "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "featureId": "MXY" }] }],
        "mateConnectors": [connector] });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    // JHD (listed first, so first in order) is the pin at x = 30 mm by its connector, JiD the one at 0.
    for readable in [true, false] {
        let asm = json!({
            "rootAssembly": {
                "instances": [{ "id": "IA", "name": "Pin <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Pin <2>", "type": "Part", "partId": "JiD", "elementId": "E1" }],
                "occurrences": [{ "path": ["IA"], "fixed": false, "transform": at }, { "path": ["IB"], "fixed": false, "transform": at }],
                "features": [{ "id": "M1", "featureData": { "matedEntities": [mated("IA", 0.03), origin_cs.clone()] } }, { "id": "M2", "featureData": { "matedEntities": [mated("IB", 0.0), origin_cs.clone()] } }] },
            "features": { "features": [origin.clone(), planar("M1", "Planar 1", rim("MA", "IA", 0.03, readable)), planar("M2", "Planar 2", rim("MB", "IB", 0.0, readable))],
              "featureStates": { "M1": { "featureStatus": "OK" }, "M2": { "featureStatus": "OK" } } } });
        let mut ctx = Ctx::new();
        let r = rebuild_assembly(&mut ctx, &scratch(&format!("alike-parts-by-connector-{readable}.noshape")), &asm, &[("E1".into(), studio.clone(), parts.clone())]);
        assert_eq!((r.mates_matching, r.mates), (2, 2), "readable query {readable}: {r:?}");
    }
}

/// Two parts touching on a circle (a pin extruded up from the XY plane, another down): a connector found by live's
/// point alone (its query not read) takes the circle of its own instance's part, not the other's at the same place
/// (asm-tvc-mount's Cylindrical 1 on the SG90's pin): both Planar mates to the XY plane resolve.
#[test]
fn a_connector_at_lives_point_takes_its_own_parts_entity() {
    let extrude = |id: &str, name: &str, opposite: bool| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": id, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "oppositeDirection", "value": opposite },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] });
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        extrude("FE1", "Extrude 1", false), extrude("FE2", "Extrude 2", true)] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }, { "partId": "JiD", "name": "Part 2" }]);
    let origin = json!({ "btType": "BTMMateConnector-66", "featureType": "mateConnector", "featureId": "MXY", "name": "Assembly XY plane", "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "queryData": "ORIGIN_Z", "featureId": "Origin" }] }] });
    let rim = |id: &str, instance: &str| json!({ "btType": "BTMMateConnector-66", "featureId": id, "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "CENTER", "path": [instance], "entityQuery": "query=qCompressed(1.0,\"%B5$unread\",id);" }] }] });
    let planar = |id: &str, name: &str, connector: Value| json!({ "btType": "BTMMate-64", "featureId": id, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "PLANAR" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "primaryAxisAlignment", "value": true },
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": connector["featureId"] }, { "btType": "BTMFeatureQueryWithOccurrence-157", "path": [], "featureId": "MXY" }] }],
        "mateConnectors": [connector] });
    let cs = |path: Value| json!({ "matedOccurrence": path, "mateConnectorCS": { "origin": [0.0, 0.0, 0.0], "xAxis": [1.0, 0.0, 0.0], "yAxis": [0.0, 1.0, 0.0], "zAxis": [0.0, 0.0, 1.0] } });
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Part 2 <1>", "type": "Part", "partId": "JiD", "elementId": "E1" }],
            "occurrences": [{ "path": ["IA"], "fixed": false, "transform": at }, { "path": ["IB"], "fixed": false, "transform": at }],
            "features": [{ "id": "M1", "featureData": { "matedEntities": [cs(json!(["IA"])), cs(json!([]))] } }, { "id": "M2", "featureData": { "matedEntities": [cs(json!(["IB"])), cs(json!([]))] } }] },
        "features": { "features": [origin, planar("M1", "Planar 1", rim("MA", "IA")), planar("M2", "Planar 2", rim("MB", "IB"))],
          "featureStates": { "M1": { "featureStatus": "OK" }, "M2": { "featureStatus": "OK" } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("connector-own-part.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.mates_matching, r.mates), (2, 2), "{r:?}");
}

/// Live's Between entities mate connector (asm-suspension's Lower Control Arm Mate connector 1): halfway between a
/// block's bottom front edge's midpoint and its top back edge's, so a Revolute holds the other block's bottom edge
/// there, 5 mm back and 10 mm up (on the first edge alone it sat 11 mm off live).
#[test]
fn a_between_entities_connector_is_halfway_between_its_two_entities() {
    let line = |id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
    };
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [line("r0", (0.0, 0.0), (0.02, 0.0)), line("r1", (0.02, 0.0), (0.02, 0.01)), line("r2", (0.02, 0.01), (0.0, 0.01)), line("r3", (0.0, 0.01), (0.0, 0.0))],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let edge = |instance: &str, at: [f64; 3], inference: Option<&str>| {
        let mut q = json!({ "btType": "BTMInferenceQueryWithOccurrence-1083", "path": [instance], "entityQuery": format!("query=qContainsPoint(qEverything(EntityType.EDGE), vector({}, {}, {}) * millimeter);", at[0], at[1], at[2]) });
        if let Some(i) = inference {
            q["inferenceType"] = json!(i);
        }
        q
    };
    let between = json!({ "btType": "BTMMateConnector-66", "featureType": "mateConnector", "featureId": "MC1", "name": "Mate connector 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "originType", "value": "BETWEEN_ENTITIES" },
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [edge("IA", [10.0, 0.0, 0.0], Some("MID_POINT"))] },
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originAdditionalQuery", "queries": [edge("IA", [10.0, 10.0, 20.0], None)] }] });
    let mid = json!({ "btType": "BTMMateConnector-66", "featureId": "MB", "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [edge("IB", [10.0, 0.0, 0.0], Some("MID_POINT"))] }] });
    let cs = |instance: &str, o: [f64; 3]| json!({ "matedOccurrence": [instance], "mateConnectorCS": { "origin": o, "xAxis": [0.0, 1.0, 0.0], "yAxis": [0.0, 0.0, 1.0], "zAxis": [1.0, 0.0, 0.0] } });
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IB", "name": "Part 1 <2>", "type": "Part", "partId": "JHD", "elementId": "E1" }],
            "occurrences": [
                { "path": ["IA"], "fixed": true, "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] },
                { "path": ["IB"], "fixed": false, "transform": [1, 0, 0, 0, 0, 1, 0, 0.005, 0, 0, 1, 0.01, 0, 0, 0, 1] }],
            "features": [{ "id": "M1", "featureData": { "matedEntities": [cs("IA", [0.01, 0.005, 0.01]), cs("IB", [0.01, 0.0, 0.0])] } }] },
        "features": { "features": [between, { "btType": "BTMMate-64", "featureId": "M1", "name": "Revolute 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "REVOLUTE" },
            { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": "MC1" }, { "featureId": "MB" }] }],
            "mateConnectors": [mid] }],
          "featureStates": { "M1": { "featureStatus": "OK" } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("between-entities-connector.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert!(r.untranslated.is_empty() && r.differences.is_empty(), "{r:?}");
    assert_eq!((r.occurrences_matching, r.occurrences, r.mates_matching, r.mates), (2, 2, 1, 1), "{r:?}");
}

#[test]
fn a_subassembly_is_rebuilt_as_lives() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let connector = |id: &str, path: Value, z: f64| json!({ "btType": "BTMMateConnector-66", "featureId": id, "implicit": true, "parameters": [
        { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "originQuery", "queries": [{ "btType": "BTMInferenceQueryWithOccurrence-1083", "inferenceType": "CENTER", "path": path,
          "entityQuery": format!("query=qContainsPoint(qEverything(EntityType.EDGE), vector(4, 0, {z}) * millimeter);") }] }] });
    let (c, s) = (std::f64::consts::FRAC_PI_6.cos(), std::f64::consts::FRAC_PI_6.sin());
    let turned = json!([c, -s, 0, 0, s, c, 0, 0, 0, 0, 1, 0.02, 0, 0, 0, 1]);
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }, { "id": "IS", "name": "Sub <1>", "type": "Assembly", "elementId": "SUB1" }],
            "occurrences": [
                { "path": ["IA"], "fixed": true, "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] },
                { "path": ["IS"], "fixed": false, "transform": turned },
                { "path": ["IS", "IC"], "fixed": true, "transform": turned }] },
        "subAssemblies": [{ "elementId": "SUB1", "instances": [{ "id": "IC", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }], "features": [] }],
        "subAssemblyFeatures": { "SUB1": { "features": [] } },
        "features": { "features": [{ "btType": "BTMMate-64", "featureId": "M1", "name": "Revolute 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "mateType", "value": "REVOLUTE" },
            { "btType": "BTMParameterQueryWithOccurrenceList-67", "parameterId": "mateConnectorsQuery", "queries": [{ "featureId": "MA" }, { "featureId": "MB" }] }],
            "mateConnectors": [connector("MA", json!(["IA"]), 20.0), connector("MB", json!(["IS", "IC"]), 0.0)] }],
          "featureStates": { "M1": { "featureStatus": "OK" } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("rebuilt-subassembly.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert!(r.untranslated.is_empty() && r.differences.is_empty(), "{r:?}");
    assert_eq!((r.occurrences_matching, r.occurrences, r.mates_matching, r.mates), (3, 3, 1, 1));
}

/// A subassembly's own properties come from live's metadata of it, else its BOM row: its part number, and "Show
/// Assembly only", so its part has no row under it (asm-xdev-subs' FXAA3-10-F43-SET); excluded from all BOMs, no row.
#[test]
fn a_subassemblys_properties_are_lives_bom_rows() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IS", "name": "Clamp set <1>", "type": "Assembly", "elementId": "SUB1" }],
            "occurrences": [{ "path": ["IS"], "fixed": true, "transform": at }, { "path": ["IS", "IC"], "fixed": true, "transform": at }] },
        "subAssemblies": [{ "elementId": "SUB1", "instances": [{ "id": "IC", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }], "features": [] }],
        "subAssemblyFeatures": { "SUB1": { "features": [] } },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [
            { "itemSource": { "indentLevel": 0, "elementId": "SUB1", "partId": "" }, "name": "Clamp set", "quantity": 1, "partNumber": "CS-10", "description": "A clamp set", "vendor": "MISUMI", "bomBehavior": "Show Assembly only", "material": "N/A" }] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("subassembly-properties.noshape"), &asm, &[("E1".into(), studio.clone(), parts.clone())]);
    assert_eq!((r.bom_matching, r.bom_rows), (1, 1), "{r:?}");
    assert!(r.differences.is_empty(), "{r:?}");
    // Excluded from all BOMs by live's metadata of it (live's BOM has no row to say so: DC12_X430_DUMMY_ASSY_ASM): no
    // row of it or its part, beside the root's own part.
    let mut excluded = asm.clone();
    excluded["rootAssembly"]["instances"].as_array_mut().unwrap().push(json!({ "id": "IA", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }));
    excluded["rootAssembly"]["occurrences"].as_array_mut().unwrap().push(json!({ "path": ["IA"], "fixed": true, "transform": at }));
    excluded["subAssemblyMetadata"] = json!({ "SUB1": { "default": { "picked": { "Name": "Clamp set", "Exclude from all BOMs": true, "Subassembly BOM behavior": { "value": "0", "label": "Show Assembly and components" } } } } });
    excluded["liveBom"] = json!({ "root": { "bom": { "bomTable": { "items": [{ "itemSource": { "indentLevel": 0 }, "name": "Part 1", "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } }] } } } });
    let r = rebuild_assembly(&mut ctx, &scratch("subassembly-excluded.noshape"), &excluded, &[("E1".into(), studio, parts)]);
    assert_eq!((r.bom_matching, r.bom_rows), (1, 1), "{r:?}");
    assert!(r.differences.is_empty(), "{r:?}");
}

/// A part id only a configuration gives (asm-xdev-subs' "Hinge Plate", JaD at v1_1_3, JcD at the default) is ours by
/// the body the default part of its name has: both instances inserted, the BOM's two rows as live's.
#[test]
fn a_configurations_own_part_id_takes_its_named_body() {
    let circle = |id: &str, x: f64| json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": x, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let values: Vec<Value> = [("Default", "10 mm"), ("Long", "20 mm")].iter().map(|(o, v)| json!({ "btType": "BTMConfiguredValueByEnum-1923", "enumName": "List_abc_conf", "enumValue": o,
        "value": { "btType": "BTMParameterQuantity-147", "parameterId": "", "expression": v } })).collect();
    let depth = json!({ "btType": "BTMParameterConfigured-2222", "parameterId": "depth", "configurationParameterId": "List_abc", "values": values });
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [circle("c1", 0.0), circle("c2", 0.03)], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" }, depth] }
    ], "configuration": { "configurationParameters": [{ "btType": "BTMConfigurationParameterEnum-105", "parameterId": "List_abc", "parameterName": "Size", "defaultValue": "Default",
        "options": [{ "option": "Default", "optionName": "Default" }, { "option": "Long", "optionName": "Long" }] }] } });
    let v = std::f64::consts::PI * 0.004 * 0.004 * 0.01;
    let parts = json!([{ "partId": "JHD", "name": "Mount", "volume": [v * 0.999, v * 1.001] }, { "partId": "JcD", "name": "Hinge Plate", "volume": [v * 0.999, v * 1.001] }]);
    let at = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let instance = |id: &str, name: &str, pid: &str| json!({ "id": id, "name": name, "type": "Part", "partId": pid, "elementId": "E1", "configuration": "List_abc=Long", "fullConfiguration": "List_abc=Long" });
    let row = |n: &str| json!({ "itemSource": { "indentLevel": 0 }, "name": n, "quantity": 1, "partNumber": "", "description": "", "material": { "displayName": "" } });
    let asm = json!({
        "rootAssembly": {
            "instances": [instance("IA", "Mount <1>", "JHD"), instance("IB", "Hinge Plate <1>", "JaD")],
            "occurrences": [{ "path": ["IA"], "fixed": true, "transform": at }, { "path": ["IB"], "fixed": true, "transform": at }] },
        "features": { "features": [], "featureStates": {} },
        "liveBom": { "root": { "bom": { "bomTable": { "items": [row("Mount"), row("Hinge Plate")] } } } } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("configuration-part-by-name.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!((r.occurrences_matching, r.occurrences, r.bom_matching, r.bom_rows), (2, 2, 2, 2), "{r:?}");
}

/// A subassembly used twice whose inner subassembly's part sits turned over in the second use while that inner
/// subassembly's own occurrence doesn't turn (live's flexible subassemblies: asm-xdev-subs' SFRRGA3-29-P25 in Latch
/// pusher linkage <1>): the inner one placed where its part lands, every occurrence as live's.
#[test]
fn a_nested_subassembly_is_placed_where_its_parts_land() {
    let studio = json!({ "units": { "lengthUnit": "MILLIMETER" }, "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "c1", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.004, "xCenter": 0.01, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "featureId": "FS1", "entityType": "FACE" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "20 mm" }] }
    ] });
    let parts = json!([{ "partId": "JHD", "name": "Part 1" }]);
    let at = |x: f64| json!([1, 0, 0, x, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
    // Turned 180° about Z at x = 100 mm: the part's axis (10 mm off the origin) lands at x = 90 mm.
    let turned = json!([-1, 0, 0, 0.1, 0, -1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IO1", "name": "Outer <1>", "type": "Assembly", "elementId": "SUBO" }, { "id": "IO2", "name": "Outer <2>", "type": "Assembly", "elementId": "SUBO" }],
            "occurrences": [
                { "path": ["IO1"], "fixed": true, "transform": at(0.0) }, { "path": ["IO2"], "fixed": true, "transform": at(0.1) },
                { "path": ["IO1", "II"], "fixed": false, "transform": at(0.0) }, { "path": ["IO2", "II"], "fixed": false, "transform": at(0.1) },
                { "path": ["IO1", "II", "IC"], "fixed": false, "transform": at(0.0) }, { "path": ["IO2", "II", "IC"], "fixed": false, "transform": turned }] },
        "subAssemblies": [
            { "elementId": "SUBO", "instances": [{ "id": "II", "name": "Inner <1>", "type": "Assembly", "elementId": "SUBI" }], "features": [] },
            { "elementId": "SUBI", "instances": [{ "id": "IC", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }], "features": [] }],
        "subAssemblyFeatures": { "SUBO": { "features": [] }, "SUBI": { "features": [] } },
        "features": { "features": [], "featureStates": {} } });
    let mut ctx = Ctx::new();
    let r = rebuild_assembly(&mut ctx, &scratch("nested-flexible.noshape"), &asm, &[("E1".into(), studio.clone(), parts.clone())]);
    assert_eq!(r.occurrences_matching, r.occurrences, "{r:?}");

    // Three levels, the inner subassembly used twice in the middle one, its part turned in the second use only
    // (asm-xdev-subs' FXAA3-7-F5-SET <2> in linkage in Latch pusher linkage): the middle tab's own place of that part is
    // in, so the second inner subassembly stays where its occurrence is (not turned a second time).
    let asm = json!({
        "rootAssembly": {
            "instances": [{ "id": "IT", "name": "Top <1>", "type": "Assembly", "elementId": "SUBT" }],
            "occurrences": [
                { "path": ["IT"], "fixed": true, "transform": at(0.0) }, { "path": ["IT", "IO"], "fixed": false, "transform": at(0.0) },
                { "path": ["IT", "IO", "II"], "fixed": false, "transform": at(0.0) }, { "path": ["IT", "IO", "II", "IC"], "fixed": false, "transform": at(0.0) },
                { "path": ["IT", "IO", "IJ"], "fixed": false, "transform": at(0.1) }, { "path": ["IT", "IO", "IJ", "IC"], "fixed": false, "transform": turned }] },
        "subAssemblies": [
            { "elementId": "SUBT", "instances": [{ "id": "IO", "name": "Outer <1>", "type": "Assembly", "elementId": "SUBO" }], "features": [] },
            { "elementId": "SUBO", "instances": [{ "id": "II", "name": "Inner <1>", "type": "Assembly", "elementId": "SUBI" }, { "id": "IJ", "name": "Inner <2>", "type": "Assembly", "elementId": "SUBI" }], "features": [] },
            { "elementId": "SUBI", "instances": [{ "id": "IC", "name": "Part 1 <1>", "type": "Part", "partId": "JHD", "elementId": "E1" }], "features": [] }],
        "subAssemblyFeatures": { "SUBT": { "features": [] }, "SUBO": { "features": [] }, "SUBI": { "features": [] } },
        "features": { "features": [], "featureStates": {} } });
    let r = rebuild_assembly(&mut ctx, &scratch("nested-flexible-3.noshape"), &asm, &[("E1".into(), studio, parts)]);
    assert_eq!(r.occurrences_matching, r.occurrences, "{r:?}");
}

/// A sketch on Top of `entities` (Onshape JSON) and one Extrude of `region`
/// 10 mm, with live's part after it.
fn one_extrude(sketch: &str, entities: Value, region: Value, live_part: Value) -> (Value, Vec<Value>) {
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": sketch, "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": entities, "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [region] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] }
    ] });
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [] }), json!({ "index": 1, "status": "OK", "parts": [live_part] })];
    (features, live)
}

fn circle(id: &str, r: f64, (x, y): (f64, f64)) -> Value {
    json!({ "btType": "BTMSketchCurve-4", "entityId": id, "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": r, "xCenter": x, "yCenter": y, "xDir": 1.0, "yDir": 0.0, "clockwise": false } })
}

fn segment(id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Value {
    let l = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
    json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": l,
        "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": x0, "pntY": y0, "dirX": (x1 - x0) / l, "dirY": (y1 - y0) / l } })
}

/// Onshape's region query names the curves that only touch the region too
/// (here the two lines tangent to its outer circle, by their vertices):
/// the region whose own curves are all named, the most of them: the ring,
/// not the hole's disc or the lobe the lines close (live: learning-center-ivan).
#[test]
fn a_region_named_with_the_lines_touching_it() {
    let sketch = "FcAQM9TMEDshhBS_0";
    let packed = "%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS8$TOPOLOGYS8$entitiesA3A2C0M6Sb$derivedFromC0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FcAQM9TMEDshhBS_0wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc$L18uNGDHmDjdR0A1M2R1R2R3A2A2C0M5R4A2R10C0M5R5R6R7R8R9RbRcRdReSc$7fY3O8MfyPDcR5C7S6$VERTEXR7R8R9CcA1S-d.7$imprintRcS9$INTERSECTD-1A2C0M5R4A2R10C0M5R5R6R7R8R9RbRcRdReSc$GbI0NZ1o7OALR5R14R7R8R9R16RcR17D1R5R6R7R8R9R16RcS7$IMPRINTR1fA2C0M6R4R10R0A1M2R1R2R3A2A2R18R1fA2R1eR19R5R6R7R8R9R16RcR24R1fA2C0M5R4C0M5R5R6R7R8R9RbRcRdReSc$43UfA2RP5hC0R5R6R7R8R9R16RcR24R19R5C7S4$FACER7R8R9R16RcR24";
    let entities = json!([
        circle("L18uNGDHmDjd", 0.0175, (0.0, 0.0)),
        circle("43UfA2RP5hC0", 0.01, (0.0, 0.0)),
        // Tangent at ±60°, meeting at (35, 0) mm.
        segment("GbI0NZ1o7OAL", (0.00875, 0.0175 * 0.75f64.sqrt()), (0.035, 0.0)),
        segment("7fY3O8MfyPDc", (0.035, 0.0), (0.00875, -0.0175 * 0.75f64.sqrt())),
    ]);
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JGu"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let ring = std::f64::consts::PI * (0.0175 * 0.0175 - 0.01 * 0.01) * 0.01;
    let (features, live) = one_extrude(sketch, entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 4, "edges": 4, "vertices": 0, "volume": ring }));
    let r = run_model("touching-lines", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A half ring whose text fits both halves of its circles is the one at live's place (asm-infento-subs' Extrude 9: the
/// half inside the block was taken, its area the same, so the bearing block came out 16.8 cm³ too small).
#[test]
fn a_half_ring_is_the_half_at_lives_place() {
    let sketch = "FTJqClctlslwXHL_4";
    let packed = "&1da$eJxlUNtygjAQ/Zntow5BEH1ECBrlopu0o08OkkzNVAUBa+3XN2rtONOnzWbPZc++jFxYnFR9SVxObJC6yfcb/X7KW10ewrzNfZLY/yfiUik+AJHNszgbr8xTHVrdatX4xLcDK+nzDUhV608lo7rcmx+X53fQ5Uoe5UD/Gu4ADcfUULa6acv68isfIPUFy1IzKCtV35yZHNnApE84Id0+RGJ6DHZFu2t25+UkXjtnXaus4kM4XlPdhCTwGRXBZE1TwcSKK2g+VFts7wswyQv43mYsjqbJwhlEaF0zI0Ebe4806Nyqiy720cMBDnGDBUpUvOgScGeMfaV2vC39VwuJ9ZDgLmQYUjS1rM05QgvdwON9eKMo6PKuFBQmTEd2PdD7qtaHFguzPkuF4dFAhB3y5EqMLfeAJXM0CCTqJuhA5Af0CYJ27wfSB5VG";
    let entities = json!([
        segment("5KIIxN2LhoAU.0", (0.036, -0.02), (0.036, 0.02)),
        circle("SIX3lQtSob0p", 0.02, (0.036, 0.0)),
        circle("1E6BtxqIs3qV", 0.004, (0.036, 0.0)),
        circle("zhOILFJMQ48F", 0.0115, (0.036, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["J1G"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let (big, small) = (0.02f64, 0.0115f64);
    let area = std::f64::consts::FRAC_PI_2 * (big * big - small * small);
    let off = 2.0 * (big.powi(3) - small.powi(3)) / (3.0 * area);
    for side in [1.0, -1.0] {
        let (lo, hi) = (f64::min(0.036, 0.036 + side * big), f64::max(0.036, 0.036 + side * big));
        let part = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": area * 0.01, "centroid": [0.036 + side * off, 0.0, 0.005] });
        let (features, live) = one_extrude(sketch, entities.clone(), region.clone(), part);
        let refs = json!({ "index": 1, "id": "J1G", "kind": "SKETCH_REGION", "bodyType": "SKETCH", "area": area, "point": [0.036 + side * 0.01, 0.0, 0.0], "box": [[lo, -0.02, 0.0], [hi, 0.02, 0.0]] }).to_string();
        let r = run_model(&format!("half-ring{side}"), &features, &live, &refs);
        assert_eq!((r.matching, r.compared), (2, 2), "{side}: first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    }
}

/// A packed query of the region of `sketch` beside one whole curve (`edge`, 12 characters), on its `side`.
fn packed_beside(sketch: &str, edge: &str, side: &str) -> Value {
    let packed = format!("%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS8$TOPOLOGYS8$entitiesA1A2C0M5Sb$derivedFromC0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6${sketch}wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc${edge}R5R6R7R8R9CcA1S-d.7$imprintRcS7$IMPRINTD{side}R5C7S4$FACER7R8R9R12RcR13");
    json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["KHOB"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") })
}

/// Live asm-welding-config 9c7704's Extrude 8: the outline of one sketch and the disc of another, equal to the outline's
/// own at the same place. The disc is the sketch's the query's text names, whichever was drawn first: two parts.
#[test]
fn a_disc_two_sketches_share_is_the_one_the_query_names() {
    let (disc, outline) = ("FosVLlFrLSxVhMl_4", "FfbtJIhtRa5FNDW_4");
    let sketch = |id: &str, name: &str, entities: Value| {
        json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": id, "name": name,
            "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
            "entities": entities, "constraints": [] })
    };
    let round = std::f64::consts::PI * 0.005 * 0.005;
    let corner = |i: usize| [(-0.02, -0.02), (0.02, -0.02), (0.02, 0.02), (-0.02, 0.02)][i % 4];
    let sides = (0..4).map(|i| segment(&format!("side{i}"), corner(i), corner(i + 1)));
    let holed: Vec<Value> = sides.chain([circle("hole", 0.005, (0.0, 0.0))]).collect();
    let beside = packed_beside(disc, "7bMDdY93ujYO", "1");
    // asm-infento-subs 74d3d6's Extrude 34: told apart by an edge extruded from the other sketch, so named first.
    let packed = format!("%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS8$TOPOLOGYS8$entitiesA1A2C0M5Sb$derivedFromC0M6R0A1M2R1S13$ORIGINAL_DEPENDENCYS9$originalsA1C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6${outline}wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc.4$h6yeP9yv7p3TseedR7R8R9RaS7$isStartFRbCeA1S11.9$FKfcGCxUh8SMsU0_9opExtrudeReS8$CAP_EDGER7R8R9RaRbCeA1S11.7${disc}imprintReS7$IMPRINTD1R7C9S4$FACER9RaRbR1cReR1d");
    let extruded = json!({ "btType": "BTMIndividualQuery-138", "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let ring = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JnG"], "featureId": outline });
    let extrude = |named: &Value| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [ring, named] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] });
    let top = |k: usize| json!({ "index": k, "id": "JDC", "kind": "PLANE", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0] });
    let refs = [
        top(0),
        top(1),
        json!({ "index": 2, "id": "JnG", "kind": "SKETCH_REGION", "point": [0.015, 0.0, 0.0], "measure": 0.0016 - round }),
        json!({ "index": 2, "id": "JnC", "kind": "SKETCH_REGION", "point": [0.0, 0.0, 0.0], "measure": round }),
    ];
    let refs = refs.map(|r| r.to_string()).join("\n");
    for (name, disc_first, mut named) in [("first", true, beside.clone()), ("second", false, beside), ("extruded-first", true, extruded.clone()), ("extruded-second", false, extruded)] {
        named["deterministicIds"] = json!(["JnC"]);
        let mut sketches = [sketch(disc, "Sketch 10", json!([circle("disc", 0.005, (0.0, 0.0))])), sketch(outline, "Sketch 11", json!(holed))];
        if !disc_first {
            sketches.reverse();
        }
        let features = json!({ "features": [sketches[0], sketches[1], extrude(&named)] });
        let mut ctx = Ctx::new();
        let mut t = Translator::open(&mut ctx, &scratch(&format!("shared-disc-{name}.noshape")), &features, parse_refs(&refs)).unwrap();
        for k in 0..3 {
            let s = t.step(k);
            assert!(s.ours.is_some() && s.problems.is_empty(), "{name}: {}: {:?}", s.name, s.problems);
        }
        let parts = t.call("query_parts", json!({})).unwrap();
        assert_eq!(parts["parts"].as_array().unwrap().len(), 2, "the disc's sketch {name}");
    }
}

/// Live asm-infento-subs 1dc32b's Extrude 3: a packed region query naming one circle, its number the region's side of it:
/// 1 the disc inside (with a hole in it), -1 the ring round it. Its Extrude 28's too, round a disc without a hole, which
/// that circle alone bounds.
#[test]
fn a_packed_region_named_by_a_circle_and_its_side() {
    let sketch = "FsdfEUd4SQ3i1wH_0";
    let area = |r: f64| std::f64::consts::PI * r * r;
    let ring = area(0.035) - area(0.025);
    for (name, hole, side, area, sides) in [
        ("packed-circle-inside", Some(0.0035), "1", area(0.025) - area(0.0035), 2),
        ("packed-circle-outside", Some(0.0035), "-1", ring, 2),
        ("packed-disc-inside", None, "1", area(0.025), 1),
        ("packed-disc-outside", None, "-1", ring, 2),
    ] {
        let mut entities = vec![circle("Z9hlJmrpWrFI", 0.025, (0.0, 0.0)), circle("KsdrS9IrBbQi", 0.035, (0.0, 0.0))];
        entities.extend(hole.map(|r| circle("8JhyrxqBMmd7", r, (0.0175, 0.0))));
        let part = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": sides + 2, "edges": 2 * sides, "vertices": 0, "volume": area * 0.01 });
        let (features, live) = one_extrude(sketch, json!(entities), packed_beside(sketch, "Z9hlJmrpWrFI", side), part);
        let r = run_model(name, &features, &live, "");
        assert_eq!((r.matching, r.compared), (2, 2), "{name}: first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    }
}

/// Live asm-infento-subs 1dc32b's Extrude 10: a packed region query naming one spline of a mirrored pair, its number the
/// region's side of it as the spline runs (1 left, -1 right); the middle region was taken for one of the two outer ones.
#[test]
fn a_packed_region_named_by_a_spline_and_its_side() {
    let sketch = "Fbctk8LRby8kHCH_2";
    let spline = |id: &str, x: f64| json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "isConstruction": false, "startParam": 0.0, "endParam": 1.0,
        "geometry": { "btType": "BTCurveGeometryInterpolatedSpline-116", "isPeriodic": false, "interpolationPoints": [2.0 * x, 0.03, x, 0.02, 2.0 * x, 0.01] } });
    let entities = json!([
        segment("bottomAAAAAA", (-0.02, 0.01), (0.02, 0.01)),
        segment("rightAAAAAAA", (0.02, 0.01), (0.02, 0.03)),
        segment("topAAAAAAAAA", (0.02, 0.03), (-0.02, 0.03)),
        segment("leftAAAAAAAA", (-0.02, 0.03), (-0.02, 0.01)),
        spline("aOLJ4nlHTOsw", -0.01),
        spline("JSAXG552y3FS", 0.01),
    ]);
    for (name, edge, side, x) in [("packed-spline-left", "aOLJ4nlHTOsw", "-1", -1.0), ("packed-spline-right", "JSAXG552y3FS", "1", 1.0)] {
        let (mut features, mut live) = one_extrude(sketch, entities.clone(), packed_beside(sketch, edge, side), json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 4, "edges": 6, "vertices": 4 }));
        features["sketches"] = json!({ "sketches": [{ "featureId": sketch, "sketchMatrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] }] });
        let part = &mut live.last_mut().unwrap()["parts"][0];
        part["bbox"] = json!({ "min": [f64::min(0.01 * x, 0.02 * x), 0.01, 0.0], "max": [f64::max(0.01 * x, 0.02 * x), 0.03, 0.01] });
        let r = run_model(name, &features, &live, "");
        assert_eq!((r.matching, r.compared), (2, 2), "{name}: first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    }
}

/// Live asm-infento-subs 1dc32b's Extrude 14: a packed region query naming one arc of a slot wider than the arc's circle,
/// 1 the slot's inside, -1 what lies round it; the fork outside the wheel's slot was cut away instead of the slot.
#[test]
fn a_packed_region_named_by_an_arc_and_its_side() {
    let sketch = "FhMUrQsMwIOnNgT_2";
    let arc = |id: &str, x: f64, from: f64| {
        let mut e = circle(id, 0.003, (x, 0.017));
        e["btType"] = json!("BTMSketchCurveSegment-155");
        e["startParam"] = json!(from);
        e["endParam"] = json!(from + std::f64::consts::FRAC_PI_2);
        e
    };
    let entities = json!([
        segment("bottomAAAAAA", (-0.02, 0.0), (0.02, 0.0)),
        segment("rightAAAAAAA", (0.02, 0.0), (0.02, 0.04)),
        segment("topAAAAAAAAA", (0.02, 0.04), (-0.02, 0.04)),
        segment("leftAAAAAAAA", (-0.02, 0.04), (-0.02, 0.0)),
        segment("slotRightAAA", (0.012, 0.0), (0.012, 0.017)),
        arc("ZK6GGi1RLAgO", 0.009, 0.0),
        segment("slotTopAAAAA", (0.009, 0.02), (-0.009, 0.02)),
        arc("srCbY4xoApwh", -0.009, std::f64::consts::FRAC_PI_2),
        segment("slotLeftAAAA", (-0.012, 0.017), (-0.012, 0.0)),
    ]);
    let slot = 0.024 * 0.02 - (2.0 - std::f64::consts::FRAC_PI_2) * 0.003 * 0.003;
    for (name, side, area, sides) in [("packed-arc-inside", "1", slot, 6), ("packed-arc-outside", "-1", 0.04 * 0.04 - slot, 10)] {
        let part = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": sides + 2, "edges": 3 * sides, "vertices": 2 * sides, "volume": area * 0.01 });
        let (features, live) = one_extrude(sketch, entities.clone(), packed_beside(sketch, "ZK6GGi1RLAgO", side), part);
        let r = run_model(name, &features, &live, "");
        assert_eq!((r.matching, r.compared), (2, 2), "{name}: first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    }
}

/// A polygon (Onshape's: a construction circle, a `.seed` side and its
/// `.pattern.0.i.0` copies) named by five of its sides, inside a rectangle
/// whose region has those sides too: the hexagon, its sixth side its own
/// and its circle not a boundary (live: clamp-guillem's Extrusión 3, its
/// packed query).
#[test]
fn a_polygon_region_named_by_some_sides() {
    let sketch = "FBJ3ApNA1lPHSK2_2";
    let packed = "&34e$eJytkk1vozAQhv+M9wiKIYRwNGAS2vARG6nNCTnYSr1tgBinu9lfX0Oy3a162D1UlizbM+8zHr3zLfTA9izUJfModACXAzvu5eHMtOzamGmGYOZ8jlSXXtAlqIqy2BSrnTmKVkstxYAWyIlmhrYHXCj5KniiuuP0wq5Jl1EcMoDfL3QOcLzCRvIkB92pyw0fEYyqtMhNoOuFmiqnPHRAyhGkENoLkIR3LupzBF/KNb13aueHVKLoaQBOY1cTiAN6j6toXeO8SqsdFWB4Frp5un4g5bSx5+DZfUCM/xKR78NBCE48siA+WZIgakwxi9s+kMdeyVaThvogzUqS5lUMr+2S+bS/i8ieNIQTQS3o2r4NzbIgAz3TWqh2Bv/KhI5JhS6B3n+gLBiMoBvO+RrM/Gsw3r8wCzIbx4kY71xQkHSV5mhTx7jEeYzzaGdc65Q8yJa9DAh+rDu5YCy3BEhmZbylw/5xcye2p9ca3n7UgND9vtzB6pE8HP3fUuOVHKhmSid/KAFIsqapTjJb58FBNrKGXY9/anXmwthrRg+V9TiTn1uKLWNe5JuZTVCEP8beAHJP+kk=";
    let h = 0.004 * 0.75f64.sqrt();
    let corners = [(0.0095, 0.008 + h), (0.0055, 0.008 + h), (0.0035, 0.008), (0.0055, 0.008 - h), (0.0095, 0.008 - h), (0.0115, 0.008)];
    let mut circle = circle("k3WAadzeC771.cCircle", h, (0.0075, 0.008));
    circle["isConstruction"] = json!(true);
    let mut entities = vec![circle];
    for i in 0..6 {
        let id = if i == 0 { "k3WAadzeC771.seed".to_string() } else { format!("k3WAadzeC771.pattern.0.{i}.0") };
        entities.push(segment(&id, corners[i], corners[(i + 1) % 6]));
    }
    let rect = |n: &str, x0: f64, y0: f64, x1: f64, y1: f64| [segment(&format!("{n}.b"), (x0, y0), (x1, y0)), segment(&format!("{n}.r"), (x1, y0), (x1, y1)), segment(&format!("{n}.t"), (x1, y1), (x0, y1)), segment(&format!("{n}.l"), (x0, y1), (x0, y0))];
    entities.extend(rect("outer", -0.01, -0.01, 0.03, 0.03));
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JNO"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let area = 1.5 * 3f64.sqrt() * 0.004 * 0.004;
    let (features, live) = one_extrude(sketch, json!(entities), region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 8, "edges": 18, "vertices": 12, "volume": area * 0.01 }));
    let r = run_model("polygon-sides", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A band around a rectangle (an offset U closed by a line), named by the
/// rectangle's sides too: the curves leave both regions open, the box of
/// the part it made tells the band (live: clamp-guillem's Extrusión 5, its
/// packed query; 61 × 43 mm, the rectangle 55 × 40).
#[test]
fn a_region_told_by_the_part_it_made() {
    let sketch = "FhVqhD0CLcpmSXX_2";
    let packed = "&384$eJyNUl13mjAY/jPvLuWYIKCXCNFyVsW9ic7upgdJWtIVQYxb/feLuFl7Vrrd5CR53ucr8GnswZeDao4zjxMKUu+zcqMfD5nR1TbOTBaSGf0bEcda8SGIdJHeptM7u1Vbo41W+9APadS3ahuQqtE/lJw0VdneZOeh44k8zoBdDnwALJ4ySyn03lTN8bd8hCwUSTq3QFWrpnVO5JhCIkPCCXF8mBSrXRH3o9u8Lvl6fU9/6kalNR/B7tSqFZLAPzMR3dyzuUjEHVew/65MXpwDJJLnjgvrb2lSiMN0unsemqpGD30McIijKLdePekEoMu60VuDOQ8gmS0wmYu4R851cdCuFxZuMEeJiveI6wzgWT2YK5BQixIXifcfbA8a/Vi8Q4//5Z07BJ4q92UVfb15UH5GuyP43SIwmz8tm3wZ+kuywP7ph0CCFN2Q/vEP3Q/y+7CpjKlKJEOkdigKuA8rhoKtr7LYL2bfkyFnkUCiLsq0U1nadv1WEenouhXNbKsPq55YHUWQBkjyTtnXXEhJ15R617xtPoBJGLG32C9XiAik";
    let mm = |x: f64| x / 1000.0;
    let entities = json!([
        segment("XZOIhTuGGql8.bottom", (0.0, 0.0), (mm(-55.0), 0.0)),
        segment("XZOIhTuGGql8.top", (0.0, mm(40.0)), (mm(-55.0), mm(40.0))),
        segment("XZOIhTuGGql8.left", (0.0, 0.0), (0.0, mm(40.0))),
        segment("XZOIhTuGGql8.right", (mm(-55.0), 0.0), (mm(-55.0), mm(40.0))),
        segment("jo3xVCWHfe6a.0", (mm(3.0), 0.0), (mm(3.0), mm(43.0))),
        segment("jo3xVCWHfe6a.1", (mm(3.0), mm(43.0)), (mm(-58.0), mm(43.0))),
        segment("jo3xVCWHfe6a.2", (mm(-58.0), 0.0), (mm(-58.0), mm(43.0))),
        segment("MNjUrcUA6U1P", (mm(3.0), 0.0), (mm(-58.0), 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JVG"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let band = (61.0 * 43.0 - 55.0 * 40.0) * 1e-6 * 0.01;
    let (features, mut live) = one_extrude(sketch, entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 10, "edges": 24, "vertices": 16, "volume": band }));
    live[1]["bodies"] = json!([{ "id": "JHD", "type": "SOLID", "faces": [{ "id": "JHG", "box": { "min": [mm(-58.0), 0.0, 0.0], "max": [mm(3.0), mm(43.0), 0.01] } }] }]);
    let r = run_model("band-by-box", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A region named by a circle and one chord across it is the piece they
/// alone bound, not the middle the other chord closes too (live:
/// stef-radijator-nlukic's Extrude 1, its packed query for the left piece).
#[test]
fn a_region_bounded_by_exactly_the_named_curves() {
    let packed = "&228$eJxlkFlTwjAUhf/M9VGmCXThsbQBK5TiTXTgiQlNRqJCSykg/npTtnF5Su5yTr6Tu54LTztdHVOXEwrKbOVqYV53sjbFOpa1DElK/0/EsdQ8AJFNslE2mNmrXtemNnob0pBGTurxBShdmb1W/apY2Y7L5Xnp2Ih7Etit4B1g8YBZydJs66I6XuwjZKFIsrEdFKWuTi8nqkchUSHhhLQ86Cs5DUY+3+y6Xnu4mTsHU+ms5F3YNKlORgr4kInoYc7GIhEzrmH7rut8eQZIFM+h/pTZM/3ah7EJ0GkyI0GK7Wsa7IS24zQx0EUPfQywiwvMUaG2+oXx2lTi9OPw9njVcxcyjBnas6jsX8QOupHPPXhhKNj07BHlNsm9avlgVmVl1jXmlj0ZC6tjkYjvyRUASftGRmzlxsSikO6FhTQwJEfq/ABsmtyHJJ2gtbSzk5nbmNE/a0gDJPpE2IF+GLHfs28IR6ms";
    let r = 0.004 * 2f64.sqrt();
    let entities = json!([
        circle("txaOU2zvADi8", r, (0.0, 0.0)),
        segment("mN49CmAY11hO", (0.004, 0.004), (0.004, -0.004)),
        segment("bi632aRXlwjJ", (-0.004, 0.004), (-0.004, -0.004)),
        circle("sFSOufala2gL.0", r + 0.005, (0.0, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["KGOB"], "queryString": format!("query=qCompressed(1.0,\"{packed}\",id);") });
    let piece = (r * r * (0.004 / r).acos() - 0.004 * (r * r - 0.004 * 0.004).sqrt()) * 0.01;
    let (features, live) = one_extrude("FdaX8L7Squ963Kq_0", entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 4, "edges": 6, "vertices": 4, "volume": piece }));
    let r = run_model("chord-piece", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// The written-out form of a region query (makeQuery(… "IMPRINT",
/// EntityType.FACE …) naming a rectangle by its bottom side; live:
/// learning-center-devon's Extrude 1).
#[test]
fn a_written_out_region_query() {
    let sketch = "FdHX57YE0MI7PDU_0";
    let side = |s: &str| format!("2i9coyYI-wWEe-o83F-jBj8-nmqTMMu2mK71.{s}");
    let entities = json!([
        segment(&side("bottom"), (0.0, 0.0), (0.04, 0.0)),
        segment(&side("right"), (0.04, 0.0), (0.04, 0.02)),
        segment(&side("top"), (0.04, 0.02), (0.0, 0.02)),
        segment(&side("left"), (0.0, 0.02), (0.0, 0.0)),
    ]);
    let text = format!("query=makeQuery(id+\"{sketch}.imprint\",\"IMPRINT\",EntityType.FACE,{{\"disambiguationData\":[topologyDisambiguation([[makeQuery(id+\"{sketch}.imprint\",\"IMPRINT\",EntityType.EDGE,{{\"derivedFrom\":sketchEntityQuery(id+\"{sketch}.wireOp\",EntityType.EDGE,\"{}\")}}),-1.0]])]}});", side("bottom"));
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JGC"], "queryString": text });
    let (features, live) = one_extrude(sketch, entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.02 * 0.01 }));
    let r = run_model("written-out", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// Two regions named by id alone that make one part (a board a line splits
/// in two; cf-point-pattern): the regions inside the part's box that fill
/// it, not the third rectangle beside it.
#[test]
fn regions_by_id_that_make_one_part() {
    let rect = |n: &str, x0: f64, x1: f64| [segment(&format!("{n}.b"), (x0, 0.0), (x1, 0.0)), segment(&format!("{n}.r"), (x1, 0.0), (x1, 0.01)), segment(&format!("{n}.t"), (x1, 0.01), (x0, 0.01)), segment(&format!("{n}.l"), (x0, 0.01), (x0, 0.0))];
    let split = segment("split", (0.02, 0.0), (0.02, 0.01));
    let entities: Vec<Value> = rect("a", 0.0, 0.04).into_iter().chain([split]).chain(rect("b", 0.05, 0.06)).collect();
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JR1", "JR2"], "featureId": "FS1", "filterInnerLoops": true, "queryString": "" });
    let (features, mut live) = one_extrude("FS1", json!(entities), region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.01 * 0.01 }));
    live[1]["bodies"] = json!([{ "id": "JHD", "type": "SOLID", "faces": [{ "id": "JHG", "box": { "min": [0.0, 0.0, 0.0], "max": [0.04, 0.01, 0.01] } }] }]);
    let r = run_model("regions-one-part", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A face named by id alone whose live area is a tessellation's (0.04 % low)
/// among faces of one area: a Ø40 × 10 mm cylinder's side (2π·20·10) and its
/// end discs (π·20²) are all 1256.64 mm²; the side is the one whose centroid
/// is live's box centre (cf-o-ring-generator's grooves). Offset surface 1 copies
/// it: a 20 mm-radius sheet 10 mm tall, not a flat disc.
#[test]
fn a_face_by_id_among_faces_of_one_area() {
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [circle("c", 0.02, (0.0, 0.0))], "constraints": [] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JR1"], "featureId": "FS1", "filterInnerLoops": true, "queryString": "" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] },
        { "btType": "BTMFeature-134", "featureType": "offsetSurface", "featureId": "FO1", "name": "Offset surface 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "surfacesAndFaces", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JHI"], "queryString": "" }] },
            { "btType": "BTMParameterQuantity-147", "parameterId": "offset", "expression": "0 mm" }] }
    ] });
    let a = 2.0 * std::f64::consts::PI * 0.02 * 0.01 * (1.0 - 4e-4);
    let face = |id: &str, z0: f64, z1: f64| json!({ "id": id, "area": a, "box": { "min": [-0.02, -0.02, z0], "max": [0.02, 0.02, z1] } });
    let solid = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 3, "edges": 2, "vertices": 0, "volume": std::f64::consts::PI * 0.02 * 0.02 * 0.01 });
    let body = json!([{ "id": "JHD", "type": "SOLID", "faces": [face("JHG", 0.0, 0.0), face("JHI", 0.0, 0.01), face("JHK", 0.01, 0.01)] }]);
    let sheet = json!({ "name": "Surface 1", "bodyType": "SHEET", "faces": 1, "edges": 2, "vertices": 0, "bbox": { "min": [-0.02, -0.02, 0.0], "max": [0.02, 0.02, 0.01] } });
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": [solid.clone()], "bodies": body.clone() }),
        json!({ "index": 2, "status": "OK", "parts": [solid, sheet], "bodies": body }),
    ];
    let r = run_model("face-of-one-area", &features, &live, "");
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A region named by id alone added to a part (no new body): placed by the
/// cap it made, a new face flat along the sketch's normal
/// (cf-sheet-metal-model-plus's Extrude 2).
#[test]
fn a_region_by_id_added_to_a_part() {
    let rect = |n: &str, x0: f64, x1: f64| [segment(&format!("{n}.b"), (x0, 0.0), (x1, 0.0)), segment(&format!("{n}.r"), (x1, 0.0), (x1, 0.01)), segment(&format!("{n}.t"), (x1, 0.01), (x0, 0.01)), segment(&format!("{n}.l"), (x0, 0.01), (x0, 0.0))];
    let sketch = |id: &str, name: &str, entities: Vec<Value>| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": id, "name": name,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": entities, "constraints": [] });
    let extrude = |id: &str, name: &str, region: &str, op: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": id, "name": name, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "value": op },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": [region], "queryString": "" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    let features = json!({ "features": [
        sketch("FS1", "Sketch 1", rect("a", 0.0, 0.04).to_vec()),
        extrude("FE1", "Extrude 1", "JR1", "NEW", "10 mm"),
        sketch("FS2", "Sketch 2", rect("b", 0.04, 0.05).into_iter().chain(rect("c", 0.06, 0.07)).collect()),
        extrude("FE2", "Extrude 2", "JR2", "ADD", "20 mm"),
    ] });
    let face = |id: &str, lo: [f64; 3], hi: [f64; 3]| json!({ "id": id, "box": { "min": lo, "max": hi } });
    let block = vec![face("JF1", [0.0, 0.0, 0.0], [0.04, 0.01, 0.0]), face("JF2", [0.0, 0.0, 0.01], [0.04, 0.01, 0.01])];
    let grown: Vec<Value> = block.iter().cloned().chain([face("JF3", [0.04, 0.0, 0.02], [0.05, 0.01, 0.02]), face("JF4", [0.05, 0.0, 0.0], [0.05, 0.01, 0.02])]).collect();
    // The block, then an L-shaped prism.
    let part = |(v, f, e, n): (f64, u32, u32, u32)| json!([{ "name": "Part 1", "bodyType": "SOLID", "faces": f, "edges": e, "vertices": n, "volume": v }]);
    let (one, two) = ((0.04 * 0.01 * 0.01, 6, 12, 8), (0.04 * 0.01 * 0.01 + 0.01 * 0.01 * 0.02, 8, 18, 12));
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": part(one), "bodies": [{ "id": "JHD", "type": "SOLID", "faces": block.clone() }] }),
        json!({ "index": 2, "status": "OK", "type": "newSketch", "parts": part(one), "bodies": [{ "id": "JHD", "type": "SOLID", "faces": block }] }),
        json!({ "index": 3, "status": "OK", "parts": part(two), "bodies": [{ "id": "JHD", "type": "SOLID", "faces": grown }] }),
    ];
    let r = run_model("region-added", &features, &live, "");
    assert_eq!((r.matching, r.compared), (4, 4), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A sketch arc live names by its edge (arc length midpoint and length, live's sketch bodies) is that arc of ours, as a
/// line is (asm-hand-drill-pinslot's Gear Selector Pin: its sweep path's sketch fillet arcs, "not all connected").
#[test]
fn a_sketch_arc_is_found_by_lives_midpoint_and_length() {
    let arc = json!({ "btType": "BTMSketchCurveSegment-155", "entityId": "arc", "isConstruction": false, "startParam": 0.0, "endParam": std::f64::consts::FRAC_PI_2,
        "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.01, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } });
    let features = json!({ "features": [{ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": [arc, segment("line", (0.01, 0.0), (0.02, 0.0))], "constraints": [] }] });
    let h = 0.01 * std::f64::consts::FRAC_1_SQRT_2;
    let refs = parse_refs(&json!({ "index": 1, "id": "JA", "kind": "EDGE", "bodyType": "SKETCH", "point": [h, h, 0.0], "length": 0.005 * std::f64::consts::PI }).to_string());
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("sketch-arc-ref.noshape"), &features, refs).unwrap();
    assert!(t.step(0).ours.is_some());
    let found = t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JA"], "queryString": "" })).unwrap();
    let sketch = t.call("feature_list", json!({})).unwrap()["features"][0]["id"].clone();
    let entities = t.call("sketch_get", json!({ "sketch": sketch })).unwrap()["entities"].clone();
    let kind = entities.as_array().unwrap().iter().find(|e| e["id"] == found[0]).map(|e| e["type"].clone());
    assert_eq!(kind, Some(json!("arc")), "{found:?}");
}

/// An id live's bodies lines give as a sketch's edge is that sketch's line where a later refs line names it without
/// saying so, not the part's edge of its length beside it (exercise-chino's Sketch 3 ends its slot on Side sketch's JFV).
#[test]
fn a_sketch_edge_stays_the_sketchs_in_later_refs() {
    let sketch = |id: &str, entities: Vec<Value>| json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": id, "name": id,
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
        "entities": entities, "constraints": [] });
    let (a, b, c, d) = ((0.0, 0.002), (0.02, 0.002), (0.02, 0.005), (0.0, 0.005));
    let features = json!({ "features": [
        sketch("FS1", vec![segment("line", (0.0, 0.0), (0.02, 0.0))]),
        sketch("FS2", vec![segment("r1", a, b), segment("r2", b, c), segment("r3", c, d), segment("r4", d, a)]),
    ] });
    let mut refs = refs_from_bodies(&[json!({ "index": 0, "type": "newSketch", "bodies": [{ "type": "SKETCH", "ids": ["JS"], "edges": [{ "id": "JA", "length": 0.02, "midPoint": [0.01, 0.0, 0.0] }] }] })]);
    refs.extend(parse_refs(&json!({ "index": 2, "id": "JA", "kind": "EDGE", "body": "JS", "curveType": "LINE", "point": [0.01, 0.0, 0.0], "length": 0.02 }).to_string()));
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("sketch-edge-later.noshape"), &features, refs).unwrap();
    assert!(t.step(0).ours.is_some() && t.step(1).ours.is_some());
    let ids: Vec<Value> = t.call("feature_list", json!({})).unwrap()["features"].as_array().unwrap().iter().map(|f| f["id"].clone()).collect();
    let region = t.call("sketch_get", json!({ "sketch": ids[1] })).unwrap()["regions"][0]["id"].clone();
    t.call("feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "10 mm" } })).unwrap();
    let found = t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JA"], "queryString": "" })).unwrap();
    let entities = t.call("sketch_get", json!({ "sketch": ids[0] })).unwrap()["entities"].clone();
    assert!(entities.as_array().unwrap().iter().any(|e| e["id"] == found[0] && e["type"] == "line"), "{found:?}");
}

/// An extrude's cap edge named by its sketch's circle, which a dimension solved to another size than its stored
/// geometry (knob-kraut's Sketch 2: stored Ø8.8, `#rod_diameter` 9.1 mm): found by the solved circle (Sketch 3's
/// Concentric to Extrude 2's end cap edge).
#[test]
fn a_cap_edge_follows_its_circles_solved_size() {
    let q = |id: &str, v: &str| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FBiiKdrNhQZPCD6_1", "name": "Sketch 2",
          "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }],
          "entities": [{ "btType": "BTMSketchCurve-4", "entityId": "a8Nqda5ccAdd", "isConstruction": false, "geometry": { "btType": "BTCurveGeometryCircle-115", "radius": 0.0044, "xCenter": 0.0, "yCenter": 0.0, "xDir": 1.0, "yDir": 0.0, "clockwise": false } }],
          "constraints": [{ "btType": "BTMSketchConstraint-2", "constraintType": "DIAMETER", "parameters": [{ "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": "a8Nqda5ccAdd" }, q("length", "9.1 mm")] }] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "F9VR8HWoxlFeNmq_1", "name": "Extrude 2", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterEnum-145", "parameterId": "domain", "value": "MODEL" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": [], "featureId": "FBiiKdrNhQZPCD6_1", "queryString": "query = qSketchRegion(id + \"FBiiKdrNhQZPCD6_1\", true);" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" }, q("depth", "60 mm")] }
    ] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("cap-edge-solved-circle.noshape"), &features, Default::default()).unwrap();
    assert!(t.step(0).ours.is_some() && t.step(1).ours.is_some());
    let cap = "query=qCompressed(1.0,\"%B5$QueryM5Sb$derivedFromC0M6S12$disambiguationDataA1M2S12$disambiguationTypeS13$ORIGINAL_DEPENDENCYS9$originalsA1C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S11.6$FBiiKdrNhQZPCD6_1wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc$a8Nqda5ccAddR5R6R7R8S7$isStartFR9CcA1S11.9$F9VR8HWoxlFeNmq_1opExtrudeRcS8$CAP_EDGER5R6R7R8R9CcA1S-15.7.9$booleanopBooleanRcS4$COPY\",id);";
    let found = t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": [], "queryString": cap })).unwrap();
    let edges = t.call("query_entities", json!({ "kind": "edges", "curve": "circle" })).unwrap();
    let edge = edges["edges"].as_array().unwrap().iter().find(|e| e["id"] == found[0]).cloned().unwrap_or_default();
    assert_eq!((edge["radius"].as_f64().map(|r| (r * 1e6).round() / 1e6), edge["center"][2].as_f64().map(f64::round)), (Some(4.55), Some(60.0)), "{found:?} {edges}");
}

/// A face none of ours near live's point matches in area (live's is its tessellation's, here 1 % off), whose point
/// (its box's centre, on its axis) is nearer many other faces: ours of about its area with the centroid in live's box,
/// the bore, not the nearest (asm-hand-drill-pinslot studio e53bba's groove wall, Extrude 11's end).
#[test]
fn a_bore_live_names_off_its_area_is_found_in_its_box() {
    let mut ctx = Ctx::new();
    let refs = parse_refs(&json!({ "index": 0, "id": "JW", "kind": "FACE", "point": [0.0, 0.0, 0.005], "area": 1.01 * 2.0 * std::f64::consts::PI * 0.01 * 0.01, "box": [[-0.01, -0.01, 0.0], [0.01, 0.01, 0.01]] }).to_string());
    let mut t = Translator::open(&mut ctx, &scratch("bore-ref.noshape"), &json!({ "features": [] }), refs).unwrap();
    // Nine pins round the axis, nearer its point than the bore of the ring round them.
    let pins = t.call("sketch_create", json!({ "plane": "plane:top" })).unwrap()["sketch"].clone();
    for i in 0..9 {
        let a = std::f64::consts::TAU * i as f64 / 9.0;
        let (x, y) = (2.0 * a.cos(), 2.0 * a.sin());
        t.call("sketch_draw", json!({ "sketch": pins, "tool": "circle", "points": [[x, y], [x + 0.5, y]] })).unwrap();
    }
    let ring = t.call("sketch_create", json!({ "plane": "plane:top" })).unwrap()["sketch"].clone();
    for r in [10, 12] {
        t.call("sketch_draw", json!({ "sketch": ring, "tool": "circle", "points": [[0, 0], [r, 0]] })).unwrap();
    }
    for (sketch, keep) in [(&pins, None), (&ring, Some(std::f64::consts::PI * 44.0))] {
        let regions = t.call("sketch_get", json!({ "sketch": sketch })).unwrap()["regions"].clone();
        let ids: Vec<Value> = regions.as_array().unwrap().iter().filter(|r| keep.is_none_or(|a| (r["area"].as_f64().unwrap() - a).abs() < 1e-3)).map(|r| r["id"].clone()).collect();
        t.call("feature_add", json!({ "type": "extrude", "params": { "entities": ids, "depth": "10 mm" } })).unwrap();
    }
    let found = t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JW"], "queryString": "" })).unwrap();
    let faces = t.call("query_entities", json!({ "kind": "faces", "surface": "cylinder" })).unwrap()["faces"].clone();
    let face = faces.as_array().unwrap().iter().find(|f| f["id"] == found[0]).cloned().unwrap_or_default();
    assert_eq!(face["radius"].as_f64().map(|r| (r * 1e6).round() / 1e6), Some(10.0), "{found:?}");
}

/// In a sketch's line in live.jsonl the parts before it are still faces
/// (an extrude up to one of them: clamp-hms, cf-hose-routing); only the
/// sketch's own body's faces are its regions.
#[test]
fn a_sketch_line_keeps_the_parts_faces() {
    let face = |id: &str| json!({ "id": id, "area": 0.0002, "box": { "min": [0.0, 0.0, 0.0], "max": [0.02, 0.01, 0.0] } });
    let part = json!({ "id": "JHD", "type": "SOLID", "faces": [face("JHO")] });
    let lines = [
        json!({ "index": 0, "type": "extrude", "bodies": [part.clone()] }),
        json!({ "index": 1, "type": "newSketch", "bodies": [part, { "id": "JS", "type": "SHEET", "faces": [face("JR1")] }] }),
    ];
    let refs = refs_from_bodies(&lines);
    assert_eq!(refs[&(2, "JHO".to_string())].kind, "FACE");
    assert_eq!(refs[&(2, "JR1".to_string())].kind, "SKETCH_REGION");
}

/// A region named by id alone, placed from the sketch's line in live.jsonl
/// (its region faces: area and box): of two rectangles, the one named
/// (cf-sheet-metal-model-plus's Extrude 2).
#[test]
fn a_region_by_id_from_the_sketch_line() {
    let rect = |n: &str, x0: f64, x1: f64| [segment(&format!("{n}.b"), (x0, 0.0), (x1, 0.0)), segment(&format!("{n}.r"), (x1, 0.0), (x1, 0.01)), segment(&format!("{n}.t"), (x1, 0.01), (x0, 0.01)), segment(&format!("{n}.l"), (x0, 0.01), (x0, 0.0))];
    let entities: Vec<Value> = rect("a", 0.0, 0.02).into_iter().chain(rect("b", 0.03, 0.06)).collect();
    let region = json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JR2"], "queryString": "" });
    let (features, mut live) = one_extrude("FS1", json!(entities), region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.03 * 0.01 * 0.01 }));
    live[0]["type"] = json!("newSketch");
    live[0]["bodies"] = json!([{ "id": "JS", "type": "SHEET", "faces": [
        { "id": "JR1", "area": 0.0002, "box": { "min": [0.0, 0.0, 0.0], "max": [0.02, 0.01, 0.0] } },
        { "id": "JR2", "area": 0.0003, "box": { "min": [0.03, 0.0, 0.0], "max": [0.06, 0.01, 0.0] } }] }]);
    let r = run_model("region-by-id", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A sketch region query live's UI fetch gives without its text (only its
/// btType, featureId and filterInnerLoops) is qSketchRegion of that sketch
/// (cf-point-pattern's Extrude 1).
#[test]
fn a_sketch_region_query_without_its_text() {
    let entities = json!([segment("b", (0.0, 0.0), (0.04, 0.0)), segment("r", (0.04, 0.0), (0.04, 0.02)), segment("t", (0.04, 0.02), (0.0, 0.02)), segment("l", (0.0, 0.02), (0.0, 0.0))]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "deterministicIds": ["JGC"], "featureId": "FS1", "filterInnerLoops": true, "queryString": "" });
    let (features, live) = one_extrude("FS1", entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.02 * 0.01 }));
    let r = run_model("region-no-text", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A sketch on an Extrude's end cap named in the written-out form
/// (makeQuery(… ".opExtrude", "CAP_FACE" … "isStart":false); live:
/// learning-center-devon's Sketch 2) lies on our Extrude's end cap.
#[test]
fn a_written_out_cap_face_query() {
    let sketch = "FdHX57YE0MI7PDU_0";
    let side = |s: &str| format!("2i9coyYI-wWEe-o83F-jBj8-nmqTMMu2mK71.{s}");
    let entities = json!([
        segment(&side("bottom"), (0.0, 0.0), (0.04, 0.0)),
        segment(&side("right"), (0.04, 0.0), (0.04, 0.02)),
        segment(&side("top"), (0.04, 0.02), (0.0, 0.02)),
        segment(&side("left"), (0.0, 0.02), (0.0, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sketch, "queryString": format!("query = qSketchRegion(id + \"{sketch}\", false);") });
    let block = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.02 * 0.01 });
    let (mut features, mut live) = one_extrude(sketch, entities, region, block.clone());
    let sides = ["bottom", "top", "left", "right"].map(|s| format!("sketchEntityQuery(id+\"{sketch}.wireOp\",EntityType.EDGE,\"{}\")", side(s))).join(",");
    let cap = format!("query=makeQuery(id+\"FE1.opExtrude\",\"CAP_FACE\",EntityType.FACE,{{\"disambiguationData\":[originalSetDisambiguation([{sides}])],\"isStart\":false}});");
    features["features"].as_array_mut().unwrap().push(json!({ "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2",
        "parameters": [{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JHK"], "queryString": cap }] }],
        "entities": [circle("c", 0.005, (0.02, 0.01))], "constraints": [] }));
    live.push(json!({ "index": 2, "status": "OK", "parts": [block] }));
    let r = run_model("written-out-cap", &features, &live, "");
    assert_eq!((r.matching, r.compared), (3, 3), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A fillet on a chamfer's edge named in the written-out form (makeQuery(… ".opChamfer", "BLEND_EDGE" … "blendedInto":
/// [the face it runs on]); live: asm-bjr-config 5b44a0's Fillet 1) takes our chamfer's edge on that face, not the sketch
/// curve nested in the query (whose swept edge the chamfer consumed: "Select edges or faces to fillet.").
#[test]
fn a_written_out_blend_edge_is_the_chamfers_edge_on_its_face() {
    let sketch = "FdHX57YE0MI7PDU_0";
    let side = |s: &str| format!("2i9coyYI-wWEe-o83F-jBj8-nmqTMMu2mK71.{s}");
    let entities = json!([
        segment(&side("bottom"), (0.0, 0.0), (0.04, 0.0)),
        segment(&side("right"), (0.04, 0.0), (0.04, 0.02)),
        segment(&side("top"), (0.04, 0.02), (0.0, 0.02)),
        segment(&side("left"), (0.0, 0.02), (0.0, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sketch, "queryString": format!("query = qSketchRegion(id + \"{sketch}\", false);") });
    let block = json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.04 * 0.02 * 0.01 });
    let (mut features, mut live) = one_extrude(sketch, entities, region, block);
    let entity = |s: &str| format!("sketchEntityQuery(id+\"{sketch}.wireOp\",EntityType.EDGE,\"{}\")", side(s));
    let sides = ["bottom", "top", "left", "right"].map(entity).join(",");
    let end_cap = format!("makeQuery(id+\"FE1.opExtrude\",\"CAP_FACE\",EntityType.FACE,{{\"disambiguationData\":[originalSetDisambiguation([{sides}])],\"isStart\":false}})");
    let top_edge = format!("query=makeQuery(id+\"FE1.opExtrude\",\"CAP_EDGE\",EntityType.EDGE,{{\"disambiguationData\":[originalSetDisambiguation([{}])],\"isStart\":false}});", entity("top"));
    let swept_top = format!("makeQuery(id+\"FE1.opExtrude\",\"SWEPT_FACE\",EntityType.FACE,{{\"disambiguationData\":[originalSetDisambiguation([{}])]}})", entity("top"));
    let blend = format!("{{var subQ0={};query=makeQuery(id+\"FC1.opChamfer\",\"BLEND_EDGE\",EntityType.EDGE,{{\"blendedFrom\":[{swept_top}],\"blendedInto\":[{end_cap}]}});}}", entity("top"));
    let list = |id: &str, q: String| json!({ "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": [id], "queryString": q }] });
    let fs = features["features"].as_array_mut().unwrap();
    fs.push(json!({ "btType": "BTMFeature-134", "featureType": "chamfer", "featureId": "FC1", "name": "Chamfer 1", "parameters": [list("JNC", top_edge),
        { "btType": "BTMParameterEnum-145", "parameterId": "chamferType", "value": "EQUAL_OFFSETS" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "width", "expression": "2 mm" }] }));
    fs.push(json!({ "btType": "BTMFeature-134", "featureType": "fillet", "featureId": "FF1", "name": "Fillet 1", "parameters": [list("JRF", blend),
        { "btType": "BTMParameterQuantity-147", "parameterId": "radius", "expression": "1 mm" }] }));
    // The chamfer: 2 × 2 mm off the 40 mm edge; the fillet: r 1 mm where the cap meets the 45° face (r²(tan(π/8) − π/8) × 40 mm).
    let chamfered = 0.04 * 0.02 * 0.01 - 0.5 * 0.002 * 0.002 * 0.04;
    let filleted = chamfered - 0.001f64.powi(2) * ((std::f64::consts::PI / 8.).tan() - std::f64::consts::PI / 8.) * 0.04;
    live.push(json!({ "index": 2, "status": "OK", "parts": [{ "name": "Part 1", "bodyType": "SOLID", "faces": 7, "edges": 15, "vertices": 10, "volume": chamfered }] }));
    live.push(json!({ "index": 3, "status": "OK", "parts": [{ "name": "Part 1", "bodyType": "SOLID", "faces": 8, "edges": 18, "vertices": 12, "volume": filleted }] }));
    let r = run_model("written-out-blend-edge", &features, &live, "");
    assert_eq!((r.matching, r.compared), (4, 4), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A part named by id alone (live's UI fetch lists bodies by id) is ours
/// whose box is nearest live's, not the first whose box holds its centre:
/// a disc in a ring's hole is the disc (exercise-jan's pattern copies
/// inside the part they ring).
#[test]
fn a_part_by_id_is_the_one_with_its_box() {
    let pi = std::f64::consts::PI;
    let region = |sk: &str| json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": sk, "queryString": format!("query = qSketchRegion(id + \"{sk}\", true);") });
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }]);
    let extrude = |id: &str, sk: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": id, "name": id, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [region(sk)] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": top, "entities": [circle("o", 0.03, (0.0, 0.0)), circle("i", 0.02, (0.0, 0.0))], "constraints": [] },
        extrude("FE1", "FS1"),
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": top, "entities": [circle("d", 0.005, (0.0, 0.0))], "constraints": [] },
        extrude("FE2", "FS2"),
        { "btType": "BTMFeature-134", "featureType": "deleteBodies", "featureId": "FD", "name": "Delete part 1", "parameters": [
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JHH"], "queryString": "" }] }] }
    ] });
    let ring = json!({ "partId": "JHD", "name": "Part 1", "bodyType": "SOLID", "faces": 4, "edges": 4, "vertices": 0, "volume": pi * (0.03 * 0.03 - 0.02 * 0.02) * 0.01, "bbox": { "min": [-0.03, -0.03, 0.0], "max": [0.03, 0.03, 0.01] } });
    let disc = json!({ "partId": "JHH", "name": "Part 2", "bodyType": "SOLID", "faces": 3, "edges": 2, "vertices": 0, "volume": pi * 0.005 * 0.005 * 0.01, "bbox": { "min": [-0.005, -0.005, 0.0], "max": [0.005, 0.005, 0.01] } });
    let ids = |id: &str| json!({ "id": id, "type": "SOLID", "faces": [{ "id": format!("{id}f") }], "edges": [{ "id": format!("{id}e") }], "vertexCount": 0 });
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": [ring], "bodies": [ids("JHD")] }),
        json!({ "index": 2, "status": "OK", "parts": [ring], "bodies": [ids("JHD")] }),
        json!({ "index": 3, "status": "OK", "parts": [ring, disc], "bodies": [ids("JHD"), ids("JHH")] }),
        json!({ "index": 4, "status": "OK", "parts": [ring], "bodies": [ids("JHD")] }),
    ];
    let r = run_model("part-by-id", &features, &live, "");
    assert_eq!((r.matching, r.compared), (5, 5), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// An Import feature: live's file (imports/<foreign id>) imported as the
/// Import dialog does, into a Part Studio of its own (live: cf-wiring); a
/// file that is live's export of the Part Studio isn't turned Y-up again.
#[test]
fn an_import_feature_imports_lives_file() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kernel/tests/data/shell/closed-spline-live.x_t");
    let features = json!({ "features": [{ "btType": "BTMFeature-134", "featureType": "importForeign", "featureId": "FI", "name": "Import 1", "parameters": [
        { "btType": "BTMParameterForeignId-146", "parameterId": "foreignId", "foreignId": "f00" },
        { "btType": "BTMParameterBoolean-144", "parameterId": "yAxisIsUp", "value": true }] }],
        "foreignFiles": { "f00": { "path": file.to_string_lossy(), "placed": true } } });
    let live = vec![json!({ "index": 0, "status": "OK", "parts": [{ "name": "Part 1", "bodyType": "SOLID", "faces": 3, "edges": 2, "vertices": 0 }] })];
    let r = run_model("import-feature", &features, &live, "");
    assert_eq!((r.matching, r.compared), (1, 1), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
    // Its regeneration is timed in the import's Part Studio, not the document's first, empty one (c2-gamma-imported
    // read 0 ms).
    assert_eq!(r.timed, ["Import 1"], "{:?}", r.regen_ms);
}

/// qSketchRegion(…, true) leaves out every region inside another's hole,
/// rings nested in a bore too (live: bearing-block-takumi).
#[test]
fn filter_inner_loops_leaves_out_what_a_hole_holds() {
    let entities = json!([
        segment("b", (-0.03, -0.02), (0.03, -0.02)),
        segment("r", (0.03, -0.02), (0.03, 0.02)),
        segment("t", (0.03, 0.02), (-0.03, 0.02)),
        segment("l", (-0.03, 0.02), (-0.03, -0.02)),
        circle("bore", 0.008, (0.0, 0.0)),
        circle("mid", 0.006, (0.0, 0.0)),
        circle("pin", 0.004, (0.0, 0.0)),
    ]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "filterInnerLoops": true, "queryString": "query = qSketchRegion(id + \"FS1\", true);" });
    let plate = (0.06 * 0.04 - std::f64::consts::PI * 0.008 * 0.008) * 0.01;
    let (features, live) = one_extrude("FS1", entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 7, "edges": 14, "vertices": 8, "volume": plate }));
    let r = run_model("inner-loops", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// qSketchRegion(…, true) leaves out a letter's counter as any region in a hole: a text "o" extrudes as a ring,
/// with `false` as a disc (live: cf-fix-pcb's "Embossed Letters", 17 of the sketch's 23 regions).
#[test]
fn filter_inner_loops_leaves_out_a_letters_counter() {
    let text = json!({ "btType": "BTMSketchTextEntity-1761", "entityId": "t", "isConstruction": false, "baselineStartX": 0.0, "baselineStartY": 0.0,
        "baselineDirectionX": 0.01, "baselineDirectionY": 0.0, "ascent": 0.01, "parameters": [
            { "btType": "BTMParameterString-149", "parameterId": "fontName", "value": "OpenSans-Regular.ttf" },
            { "btType": "BTMParameterString-149", "parameterId": "text", "value": "o" },
            { "btType": "BTMParameterBoolean-144", "parameterId": "mirrorHorizontal", "value": false },
            { "btType": "BTMParameterBoolean-144", "parameterId": "mirrorVertical", "value": false }] });
    // Ours as the first difference against a part no extrude makes: (faces, volume).
    let ours = |filter: bool| {
        let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "filterInnerLoops": filter, "queryString": format!("query = qSketchRegion(id + \"FS1\", {filter});") });
        let (features, live) = one_extrude("FS1", json!([text.clone()]), region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 1, "edges": 1, "vertices": 1, "volume": 1.0 }));
        let first = run_model(&format!("letter-counter-{filter}"), &features, &live, "").first.unwrap_or_default();
        let faces = first.split("\"Part 1\": ").nth(1).and_then(|r| r.split('/').next()).and_then(|n| n.parse::<u32>().ok());
        let volume = first.split("volume ").nth(1).and_then(|r| r.split(' ').next()).and_then(|v| v.parse::<f64>().ok());
        (faces.unwrap_or_else(|| panic!("{first}")), volume.unwrap_or_else(|| panic!("{first}")))
    };
    let ((ring_faces, ring), (disc_faces, disc)) = (ours(true), ours(false));
    assert!(ring_faces > disc_faces && ring < 0.9 * disc, "ring {ring_faces} faces {ring} mm³, disc {disc_faces} faces {disc} mm³");
}

/// A line live solved a hair off horizontal (a patterned hexagon's edge in
/// exercise-anthony) stays where live has it: our line tool's inferred
/// Horizontal is dropped, so the triangle's volume is live's.
#[test]
fn a_line_just_off_horizontal_is_not_snapped() {
    let (a, b, c) = ((0.0, 0.0), (0.02, 0.00001), (0.01, 0.015));
    let lines = json!([segment("l1", a, b), segment("l2", b, c), segment("l3", c, a)]);
    let area = 0.5 * ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0));
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "queryString": "query = qSketchRegion(id + \"FS1\", false);" });
    let (mut features, live) = one_extrude("FS1", lines, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 5, "edges": 9, "vertices": 6, "volume": area * 0.01 }));
    let solve = |id: &str, p: (f64, f64), q: (f64, f64)| json!({ "id": id, "entityType": "lineSegment", "startPoint": [p.0, p.1], "endPoint": [q.0, q.1] });
    features["sketches"] = json!({ "sketches": [{ "featureId": "FS1", "transformMatrix": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        "geomEntities": [solve("l1", a, b), solve("l2", b, c), solve("l3", c, a)] }] });
    let r = run_model("off-horizontal", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}; untranslated: {:?}", r.first, r.untranslated);
}

/// A sketch whose frame isn't live's is a difference (here live's Top sketch
/// turned 90°: x along +Y), and none where it is.
#[test]
fn a_sketch_frame_unlike_lives_is_a_difference() {
    let (mut features, mut live) = one_extrude("FS1", json!([circle("c", 0.01, (0.0, 0.0))]), json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "queryString": "query = qSketchRegion(id + \"FS1\", false);" }), json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 3, "edges": 2, "vertices": 0, "volume": std::f64::consts::PI * 1e-6 }));
    let frame = |x: [f64; 3], y: [f64; 3]| json!({ "sketches": [{ "featureId": "FS1", "transformMatrix": [x[0], y[0], 0.0, 0.0, x[1], y[1], 0.0, 0.0, x[2], y[2], 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] }] });
    features["sketches"] = frame([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let r = run_model("frame-same", &features, &live, "");
    assert_eq!((r.matching, r.compared), (2, 2), "first difference: {:?}", r.first);
    features["sketches"] = frame([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    live[0]["parts"] = json!([]);
    let r = run_model("frame-turned", &features, &live, "");
    assert!(r.first.as_deref().is_some_and(|f| f.contains("feature 0 \"Sketch 1\"") && f.contains("sketch frame")), "{:?}", r.first);
}


/// A later sketch's constraint to another sketch's line (live gives that line's id with the sketch's wire body):
/// the line itself, not the part's edge of its length 5 mm beside it (exercise-chino's Sketch 1 to Side sketch).
#[test]
fn a_constraint_to_another_sketchs_line_takes_that_line() {
    let line = |id: &str, a: [f64; 2], b: [f64; 2]| {
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": a[0], "pntY": a[1], "dirX": (b[0] - a[0]) / l, "dirY": (b[1] - a[1]) / l } })
    };
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }]);
    let on_line = |p: &str| json!({ "btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "parameters": [
        { "btType": "BTMParameterString-149", "parameterId": "localFirst", "value": p },
        { "btType": "BTMParameterQueryList-148", "parameterId": "externalSecond", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JT"], "queryString": "" }] }] });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": top, "constraints": [],
          "entities": [line("b", [0.0, 0.0], [0.02, 0.0]), line("r", [0.02, 0.0], [0.02, 0.005]), line("t", [0.02, 0.005], [0.0, 0.005]), line("l", [0.0, 0.005], [0.0, 0.0])] },
        { "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE1", "name": "Extrude 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "queryString": "" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
            { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": "10 mm" }] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS2", "name": "Sketch 2", "parameters": top, "constraints": [], "entities": [line("u", [0.0, 0.01], [0.02, 0.01])] },
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS3", "name": "Sketch 3", "parameters": top,
          "entities": [line("s", [0.002, 0.01], [0.008, 0.01])], "constraints": [on_line("s.start"), on_line("s.end")] }
    ] });
    // Sketch 2's wire body: its line JT (20 mm, middle (10, 10, 0) mm); the part's edge at y = 5 mm is 20 mm too.
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": [] }),
        json!({ "index": 2, "status": "OK", "parts": [], "bodies": [{ "type": "SKETCH", "ids": ["JS"], "vertices": [], "faces": [], "edges": [{ "id": "JT", "length": 0.02, "midPoint": [0.01, 0.01, 0.0] }] }] }),
        json!({ "index": 3, "status": "OK", "parts": [] }),
    ];
    let mut ctx = Ctx::new();
    let path = scratch("sketch-line-ref.noshape");
    let mut t = Translator::open(&mut ctx, &path, &features, refs_from_bodies(&live)).unwrap();
    for k in 0..3 {
        let s = t.step(k);
        assert!(s.ours.is_some(), "{k}: {:?}", s.problems);
    }
    let s = t.step(3);
    assert!(s.problems.is_empty(), "{:?}", s.problems);
    let g = t.call("sketch_get", json!({ "sketch": s.ours.unwrap() })).unwrap();
    let k = if g["units"]["length"] == "mm" { 1e-3 } else { 1.0 };
    let ys: Vec<f64> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "point").filter_map(|e| e["at"][1].as_f64()).map(|y| y * k).collect();
    assert!(!ys.is_empty() && ys.iter().all(|y| (y - 0.01).abs() < 1e-9), "{ys:?} {g}");
}

/// A written-out cap vertex (`makeQuery(id+"F….opExtrude","CAP_VERTEX",…, two sketch lines …, "isStart":false)`;
/// cf-transform-pattern's Transform pattern 2): our extrude's end-cap vertex over the lines' shared corner.
#[test]
fn a_written_out_cap_vertex_query() {
    let line = |id: &str, a: [f64; 2], b: [f64; 2]| {
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": a[0], "pntY": a[1], "dirX": (b[0] - a[0]) / l, "dirY": (b[1] - a[1]) / l } })
    };
    let entities = json!([line("b", [0.0, 0.0], [0.02, 0.0]), line("r", [0.02, 0.0], [0.02, 0.01]), line("t", [0.02, 0.01], [0.0, 0.01]), line("l", [0.0, 0.01], [0.0, 0.0])]);
    let region = json!({ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "queryString": "" });
    let (mut features, mut live) = one_extrude("FS1", entities, region, json!({ "name": "Part 1", "bodyType": "SOLID", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.02 * 0.01 * 0.01 }));
    let text = "query=makeQuery(id+\"FE1.opExtrude\",\"CAP_VERTEX\",EntityType.VERTEX,{\"disambiguationData\":[originalSetDisambiguation([sketchEntityQuery(id+\"FS1.wireOp\",EntityType.EDGE,\"t\"),sketchEntityQuery(id+\"FS1.wireOp\",EntityType.EDGE,\"r\")])],\"isStart\":false});";
    features["features"].as_array_mut().unwrap().push(json!({ "btType": "BTMFeature-134", "featureType": "mateConnector", "featureId": "FM1", "name": "Mate connector 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "originType", "value": "ON_ENTITY" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "originQuery", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JIc"], "queryString": text }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "entityInferenceType", "value": "POINT" }] }));
    live.push(json!({ "index": 2, "status": "OK", "parts": [] }));
    let mut ctx = Ctx::new();
    let path = scratch("cap-vertex.noshape");
    let mut t = Translator::open(&mut ctx, &path, &features, Default::default()).unwrap();
    for k in 0..2 {
        assert!(t.step(k).ours.is_some());
    }
    let s = t.step(2);
    assert!(s.problems.is_empty(), "{:?}", s.problems);
    let f = t.call("feature_get", json!({ "feature": s.ours.unwrap() })).unwrap();
    let picked = f["params"]["originQuery"][0].as_str().unwrap().to_string();
    let corner = t.call("query_entities", json!({ "kind": "vertices", "near": [20.0, 10.0, 10.0], "limit": 1 })).unwrap();
    assert_eq!(corner["vertices"][0]["id"].as_str(), Some(picked.as_str()), "{corner}");
}

/// Two parts with a face in one place (each the same rectangle extruded, 10 and 20 mm: their bottoms): a reference
/// to live's face on the 20 mm part takes ours on our 20 mm part (cf-fill-pattern's hole is in its sheet metal
/// part and its solid; the pattern goes on the one live's is on).
#[test]
fn a_face_two_parts_have_is_the_one_on_lives_part() {
    let line = |id: &str, a: [f64; 2], b: [f64; 2]| {
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        json!({ "btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": l,
            "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": a[0], "pntY": a[1], "dirX": (b[0] - a[0]) / l, "dirY": (b[1] - a[1]) / l } })
    };
    let top = json!([{ "btType": "BTMParameterQueryList-148", "parameterId": "sketchPlane", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"] }] }]);
    let extrude = |fid: &str, depth: &str| json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": fid, "name": fid, "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "bodyType", "value": "SOLID" },
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualSketchRegionQuery-140", "featureId": "FS1", "queryString": "" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "value": "BLIND" },
        { "btType": "BTMParameterQuantity-147", "parameterId": "depth", "expression": depth }] });
    let features = json!({ "features": [
        { "btType": "BTMSketch-151", "featureType": "newSketch", "featureId": "FS1", "name": "Sketch 1", "parameters": top, "constraints": [],
          "entities": [line("b", [0.0, 0.0], [0.02, 0.0]), line("r", [0.02, 0.0], [0.02, 0.01]), line("t", [0.02, 0.01], [0.0, 0.01]), line("l", [0.0, 0.01], [0.0, 0.0])] },
        extrude("FE1", "10 mm"),
        extrude("FE2", "20 mm"),
        { "btType": "BTMFeature-134", "featureType": "mateConnector", "featureId": "FM1", "name": "Mate connector 1", "parameters": [
            { "btType": "BTMParameterEnum-145", "parameterId": "originType", "value": "ON_ENTITY" },
            { "btType": "BTMParameterQueryList-148", "parameterId": "originQuery", "queries": [{ "btType": "BTMIndividualQuery-138", "deterministicIds": ["JBOT"], "queryString": "" }] },
            { "btType": "BTMParameterEnum-145", "parameterId": "entityInferenceType", "value": "CENTROID" }] }
    ] });
    // Live after Extrude 2: both parts, the bottom face JBOT on the 20 mm one (JB2).
    let face = |id: &str| json!({ "id": id, "area": 0.0002, "box": { "min": [0.0, 0.0, 0.0], "max": [0.02, 0.01, 0.0] } });
    let side = json!({ "id": "JS", "area": 0.0002, "box": { "min": [0.0, 0.0, 0.0], "max": [0.02, 0.0, 0.01] } });
    let live = vec![
        json!({ "index": 0, "status": "OK", "parts": [] }),
        json!({ "index": 1, "status": "OK", "parts": [] }),
        json!({ "index": 2, "status": "OK", "parts": [], "bodies": [
            { "id": "JB1", "type": "SOLID", "faces": [face("JOTHER"), side, { "id": "JTOP1", "area": 0.0002, "box": { "min": [0.0, 0.0, 0.01], "max": [0.02, 0.01, 0.01] } }] },
            { "id": "JB2", "type": "SOLID", "faces": [face("JBOT"), { "id": "JTOP2", "area": 0.0002, "box": { "min": [0.0, 0.0, 0.02], "max": [0.02, 0.01, 0.02] } }] }] }),
        json!({ "index": 3, "status": "OK", "parts": [] }),
    ];
    let mut ctx = Ctx::new();
    let path = scratch("face-two-parts-have.noshape");
    let mut t = Translator::open(&mut ctx, &path, &features, refs_from_bodies(&live)).unwrap();
    for k in 0..3 {
        assert!(t.step(k).ours.is_some());
    }
    let s = t.step(3);
    let f = t.call("feature_get", json!({ "feature": s.ours.unwrap() })).unwrap();
    let picked = f["params"]["originQuery"][0].as_str().unwrap_or_else(|| panic!("{f}")).to_string();
    let parts = t.call("query_parts", json!({})).unwrap();
    let tall = parts["parts"].as_array().unwrap().iter().find(|p| p["bounding_box"]["max"][2].as_f64().is_some_and(|z| z > 15.0)).expect("the 20 mm part")["id"].as_str().unwrap().to_string();
    let on_tall = t.call("query_entities", json!({ "kind": "faces", "part": tall, "limit": 20 })).unwrap();
    assert!(on_tall["faces"].as_array().unwrap().iter().any(|x| x["id"] == picked.as_str()), "{picked} not on {tall}: {on_tall}");
}

/// Live measures its procedural blend faces' area 0.22 % low (c2-extension-spring's Curvature rounds: PARITY-SUITES.md):
/// a part's area may exceed live's band by that share of our faces on other surfaces, not more, and not below it.
#[test]
fn area_allows_lives_short_reading_of_blend_faces() {
    let part = |area: f64, freeform: Option<f64>| PartState { name: "Spring".into(), faces: 12, edges: 30, vertices: 20, area: Some(area), area_band: Some([206.37e-6, 206.372e-6]), freeform_area: freeform, ..Default::default() };
    let live = [part(206.371e-6, None)];
    // Ours 0.027 mm² over, with 12.5 mm² of rounds: 0.22 % of them is 0.0275.
    assert!(differences(&live, &[part(206.398e-6, Some(12.5e-6))]).is_empty());
    assert!(!differences(&live, &[part(206.398e-6, None)]).is_empty(), "no rounds: live's band");
    assert!(!differences(&live, &[part(206.41e-6, Some(12.5e-6))]).is_empty(), "past the rounds' share");
    assert!(!differences(&live, &[part(206.34e-6, Some(12.5e-6))]).is_empty(), "under live's band: not widened");
}

/// A Fill's plate face may be 1e-3 of its own area either way from live's (live's adaptive plate: DECISIONS 917fe68915,
/// c2-surfaces-lofts-projected's Fill 5 at 1525.70 against 1525.86 mm²); the rest of the part stays exact, and a part
/// without Fill faces too (body-draft-naming's Fillet 2 corner patch, 0.6 % off).
#[test]
fn area_allows_lives_plate_fit_of_fill_faces() {
    let part = |area: f64, fill: Option<f64>| PartState { name: "Surface 6".into(), body_type: "sheet".into(), faces: 1, edges: 6, vertices: 6, area: Some(area * 1e-6), fill_area: fill.map(|a| a * 1e-6), ..Default::default() };
    let live = [part(1525.856345, None)];
    assert!(differences(&live, &[part(1525.70, Some(1525.70))]).is_empty());
    assert!(differences(&live, &[part(1527.3, Some(1525.70))]).is_empty(), "above by under 1e-3");
    assert!(!differences(&live, &[part(1525.70, None)]).is_empty(), "no Fill face: exact");
    assert!(!differences(&live, &[part(1524.0, Some(1525.70))]).is_empty(), "past 1e-3 of the plate");
    assert!(!differences(&live, &[part(1525.70, Some(100.0))]).is_empty(), "only the Fill faces' share");
}

/// Standard content of an assembly corpus whose Part Studio live didn't fetch is found by its part name.
#[test]
fn standard_content_is_found_by_its_part_name() {
    for name in ["Hex socket head cap screw M3x0.50 x 8", "Socket button head cap screw 1/4-20 x 0.625", "Type B narrow flat washer 1/4", "PZ Pan head screw M2x0.40 x 3", "Chamfered plain washer normal M5", "Cup point hex socket set screw M4x0.7 x 4", "Socket button head cap screw #10-32 x 1.75"] {
        let spec = standard_spec_by_part_name(name).unwrap_or_else(|| panic!("{name}: not found"));
        assert_eq!(spec.part_name(), name);
    }
    assert!(standard_spec_by_part_name("Hex socket head cap screw M3x0.50 x 7.3").is_none());
    // Threaded partly: live's thread length after the length (asm-pattern-std's screws).
    for (name, thread) in [("Hex socket head cap screw M12x1.75 x 60 x 36", "36"), ("Hex socket head cap screw M12x1.75 x 60", "60"), ("Hex head bolt grade A & B M12x1.75 x 60", "60")] {
        let spec = standard_spec_by_part_name(name).unwrap_or_else(|| panic!("{name}: not found"));
        assert_eq!((spec.length.as_deref(), spec.thread_length().as_deref(), spec.part_name().as_str()), (Some("60"), Some(thread), name));
    }
}

/// Live's sketch bodies at a studio's final state (`<element>.sketches.json`, live 2267) are references from their
/// sketch feature on: a face is one of the sketch's regions, an edge and a point keep their positions.
#[test]
fn live_sketch_bodies_are_the_sketches_regions() {
    let features = vec![json!({ "featureId": "FExtrude" }), json!({ "featureId": "FSketch" })];
    let file = json!({ "sketches": [{ "featureId": "FSketch", "name": "Sketch 1", "bodies": [{ "id": "JFD", "type": "SKETCH",
        "faces": [{ "id": "JGC", "area": 0.005, "box": { "min": [0.0, -0.04, -0.04], "max": [0.0, 0.04, 0.04] }, "surface": { "type": "PLANE", "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] } }],
        "edges": [{ "id": "JFN", "length": 0.055, "midPoint": [0.0, -0.0275, 0.0] }],
        "vertices": [{ "id": "JFE", "point": [0.0, -0.055, 0.0] }] }] }, { "featureId": "FGone", "bodies": [] }] });
    let refs = refs_from_sketches(&file, &features);
    let face = &refs[&(2, "JGC".to_string())];
    assert_eq!((face.kind.as_str(), face.sketch, face.sketch_file, face.normal), ("SKETCH_REGION", true, true, Some([1.0, 0.0, 0.0])));
    assert_eq!(refs[&(2, "JFN".to_string())].measure, Some(0.055));
    assert_eq!(refs[&(2, "JFE".to_string())].point, Some([0.0, -0.055, 0.0]));
    assert!(refs.keys().all(|(k, _)| *k == 2), "{:?}", refs.keys());
    // A refs.js line naming that region (SKETCH_REGION, no area) takes the sketches file's region and area, keeping the
    // parameter live evaluated it for; the file's other bodies come under it.
    let mut all = parse_refs(r#"{"index":0,"id":"JGC","kind":"SKETCH_REGION","bodyType":"SKETCH","parameter":"entities"}"#);
    add_sketch_refs(&mut all, &file, &features);
    let region = &all[&(0, "JGC".to_string())];
    assert_eq!((region.sketch_file, region.measure, region.parameters.as_slice()), (true, Some(0.005), ["entities".to_string()].as_slice()));
    assert!(all.contains_key(&(2, "JFN".to_string())));
}

/// P1 CANCEL-LATENCY over the corpus (T2 probe): each Part Studio of each `.noshape` in NOSHAPE_CANCEL_DOCS (a dir,
/// e.g. one NOSHAPE_PARITY_SAVE filled) regenerated once whole, then again cancelled at NOSHAPE_CANCEL_FRACTIONS of
/// that time (default 0.1,0.3,0.5,0.7,0.9); prints the time from the cancel until the worker is free (the result
/// dropped too) and the feature running then.
#[test]
#[ignore = "T2: probe (NOSHAPE_CANCEL_DOCS)"]
fn cancel_latency_probe() {
    use noshape_model::regen::RegenCancel;
    let Some(dir) = std::env::var_os("NOSHAPE_CANCEL_DOCS") else { return };
    let fractions: Vec<f64> = std::env::var("NOSHAPE_CANCEL_FRACTIONS").unwrap_or("0.1,0.3,0.5,0.7,0.9".into()).split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let mut docs: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "noshape")).collect();
    docs.sort();
    let mut worst: Vec<(f64, String)> = Vec::new();
    for path in docs {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let Ok(session) = noshape_ops::session::Session::open(&path) else { continue };
        let tabs: Vec<_> = session.doc.tabs.iter().filter(|t| matches!(t.content, noshape_model::document::TabContent::PartStudio(_))).map(|t| t.id).collect();
        drop(session);
        for tab in tabs {
            let mut doc = noshape_ops::doc::OpenDoc::new(noshape_ops::session::Session::open(&path).unwrap());
            let t0 = std::time::Instant::now();
            let Ok(full) = doc.regenerate(tab, None) else { continue };
            let total = t0.elapsed().as_secs_f64();
            if total < 0.3 {
                continue;
            }
            // Each feature's start, from its time in the whole run.
            let mut starts: Vec<(f64, String)> = Vec::new();
            let mut at = 0.0;
            let names: std::collections::HashMap<_, _> = noshape_ops::doc::studio(doc.doc(), tab).unwrap().features.iter().map(|f| (f.id, f.name.clone())).collect();
            for f in &full.display.features {
                starts.push((at, names.get(&f.id).cloned().unwrap_or_default()));
                at += f.time_ms as f64 / 1e3;
            }
            drop(full);
            for &fr in &fractions {
                let mut doc = noshape_ops::doc::OpenDoc::new(noshape_ops::session::Session::open(&path).unwrap());
                let cancel = RegenCancel::default();
                let c2 = cancel.clone();
                let (latency, cancelled) = std::thread::scope(|s| {
                    let h = s.spawn(move || {
                        let r = doc.regenerate_with(tab, None, |o| o.cancel = Some(c2));
                        let returned = std::time::Instant::now();
                        let cancelled = r.as_ref().is_ok_and(|r| r.cancelled);
                        drop(r);
                        drop(doc);
                        (std::time::Instant::now(), returned, cancelled)
                    });
                    std::thread::sleep(std::time::Duration::from_secs_f64(total * fr));
                    let aborted = std::time::Instant::now();
                    cancel.abort();
                    // NOSHAPE_CANCEL_GDB=<ms>: every thread's stack (sudo gdb) when the worker still runs that long after
                    // the cancel.
                    if let Some(ms) = std::env::var("NOSHAPE_CANCEL_GDB").ok().and_then(|v| v.parse::<u64>().ok()) {
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                        if !h.is_finished() {
                            // (To a file: gdb stops this process, which then can't drain a pipe.)
                            let file = format!("/tmp/cancel-stacks-{}-{name}-{fr}.txt", std::process::id());
                            let cmd = format!("sudo -n gdb -p {} -batch -ex 'thread apply all bt 90' > {file} 2>&1", std::process::id());
                            let _ = std::process::Command::new("sh").args(["-c", &cmd]).status();
                            println!("STACKS {file}");
                        }
                    }
                    let (done, returned, cancelled) = h.join().unwrap();
                    println!("  returned {:.0} ms after the cancel, dropped {:.0} ms later", returned.saturating_duration_since(aborted).as_secs_f64() * 1e3, done.saturating_duration_since(returned).as_secs_f64() * 1e3);
                    (done.saturating_duration_since(aborted).as_secs_f64() * 1e3, cancelled)
                });
                let running = starts.iter().rev().find(|(s, _)| *s <= total * fr).map(|x| x.1.clone()).unwrap_or_default();
                println!("CANCEL {name} tab {tab:?} at {:.2} s of {total:.2}: {latency:.0} ms{} ({running})", total * fr, if cancelled { "" } else { ", ran to the end" });
                worst.push((latency, format!("{name} at {:.2} s ({running})", total * fr)));
            }
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, what) in worst.iter().take(15) {
        println!("WORST {ms:.0} ms: {what}");
    }
}

/// An Extrude of a face of the assembly's (its in-context sub-feature, asm-isaac-ball 1b88ff's Extrude 3): live's
/// face rebuilt from its edges (`<element>.context.jsonl`), extruded as live.
#[test]
fn an_extrude_of_an_in_context_face_extrudes_lives_face() {
    let q = |id: &str, v: Value| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let extrude = json!({ "btType": "BTMFeature-134", "featureType": "extrude", "featureId": "FE", "name": "Extrude 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "enumName": "NewBodyOperationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "deterministicIds": ["JPC"], "queryString": "", "entityType": "FACE", "featureId": "FSUB" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "endBound", "enumName": "BoundingType", "value": "BLIND" },
        q("depth", json!("9 mm"))],
        "subFeatures": [{ "btType": "BTMFeature-134", "featureType": "importForeign", "featureId": "FSUB", "parameters": [{ "btType": "BTMParameterBoolean-144", "parameterId": "isInContext", "value": true }] }] });
    let base = json!({ "subFeature": "FSUB", "body": "JPD" });
    let line = |id: &str, a: [f64; 3], b: [f64; 3]| { let mut l = base.clone(); l["id"] = json!(id); l["kind"] = json!("EDGE"); l["curveType"] = json!("LINE"); l["start"] = json!(a); l["end"] = json!(b); l };
    let mut face = base.clone();
    face["kind"] = json!("FACE");
    face["surfaceType"] = json!("PLANE");
    face["id"] = json!("JPC");
    face["origin"] = json!([0.006, 0.004, 0.01]);
    face["normal"] = json!([0.0, 0.0, 1.0]);
    face["xAxis"] = json!([1.0, 0.0, 0.0]);
    let (a, b, c, d) = ([0.0, 0.0, 0.01], [0.012, 0.0, 0.01], [0.012, 0.008, 0.01], [0.0, 0.008, 0.01]);
    let features = json!({ "features": [extrude], "contextEntities": [face, line("JPB", a, b), line("JPN", d, a), line("JPJ", c, d), line("JPF", b, c)] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("in-context-extrude.noshape"), &features, Default::default()).unwrap();
    let s = t.step(0);
    assert!(s.ours.is_some() && s.problems.is_empty(), "{:?}", s.problems);
    t.finish();
    let p = t.call("query_parts", json!({})).unwrap();
    let parts = p["parts"].as_array().cloned().unwrap_or_default();
    assert_eq!(parts.len(), 1, "{p}");
    assert!((parts[0]["volume"].as_f64().unwrap() - 12.0 * 8.0 * 9.0).abs() < 1e-3, "{p}");
}

/// A cylindrical face of the assembly's (its in-context sub-feature, asm-corexy 771e5f's pulleys a Belt goes round):
/// live's face rebuilt from its two circles, thickened as a 1 mm tube 7.6 mm long round a 6 mm radius.
#[test]
fn an_in_context_cylinder_face_is_rebuilt_from_its_circles() {
    let q = |id: &str, v: Value| json!({ "btType": "BTMParameterQuantity-147", "parameterId": id, "expression": v });
    let thicken = json!({ "btType": "BTMFeature-134", "featureType": "thicken", "featureId": "FT", "name": "Thicken 1", "parameters": [
        { "btType": "BTMParameterEnum-145", "parameterId": "operationType", "enumName": "NewBodyOperationType", "value": "NEW" },
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [{ "btType": "BTMIndividualCreatedByQuery-137", "deterministicIds": ["JHC"], "queryString": "", "entityType": "FACE", "featureId": "FSUB" }] },
        q("thickness1", json!("1 mm")), q("thickness2", json!("0 mm"))],
        "subFeatures": [{ "btType": "BTMFeature-134", "featureType": "importForeign", "featureId": "FSUB", "parameters": [{ "btType": "BTMParameterBoolean-144", "parameterId": "isInContext", "value": true }] }] });
    let circle = |id: &str, z: f64| json!({ "subFeature": "FSUB", "body": "JHD", "id": id, "kind": "EDGE", "curveType": "CIRCLE", "axis": [0, 0, -1], "center": [0.25, 0.2487, z], "radius": 0.006, "start": [0.244, 0.2487, z], "end": [0.244, 0.2487, z], "mid": [0.256, 0.2487, z] });
    let features = json!({ "features": [thicken], "contextEntities": [
        { "subFeature": "FSUB", "body": "JHD", "id": "JHD", "kind": "BODY", "bodyType": "SHEET" },
        { "subFeature": "FSUB", "body": "JHD", "id": "JHC", "kind": "FACE", "surfaceType": "CYLINDER", "area": 2.0 * std::f64::consts::PI * 0.006 * 0.0076 },
        circle("JHB", 0.0444), circle("JHF", 0.052)] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("in-context-cylinder.noshape"), &features, Default::default()).unwrap();
    let s = t.step(0);
    assert!(s.ours.is_some() && s.problems.is_empty() && s.status.as_deref() == Some("Ok"), "{:?} {:?} {:?}", s.status, s.message, s.problems);
    t.finish();
    let p = t.call("query_parts", json!({})).unwrap();
    let parts = p["parts"].as_array().cloned().unwrap_or_default();
    assert_eq!(parts.len(), 1, "{p}");
    let v = parts[0]["volume"].as_f64().unwrap();
    let tube = |r1: f64, r2: f64| std::f64::consts::PI * (r2 * r2 - r1 * r1) * 7.6;
    assert!((v - tube(6.0, 7.0)).abs() < 1e-3 || (v - tube(5.0, 6.0)).abs() < 1e-3, "{p}");
}

/// A Point-Plane through a point of the assembly's (its in-context sub-feature a point body, asm-keyboard-pattern
/// studio 2bb133's Plane 1): live's vertex imported as a point body, the plane through it.
#[test]
fn a_plane_through_an_in_context_point_builds() {
    let plane = json!({ "btType": "BTMFeature-134", "featureType": "cPlane", "featureId": "FP", "name": "Plane 1", "parameters": [
        { "btType": "BTMParameterQueryList-148", "parameterId": "entities", "queries": [
            { "btType": "BTMIndividualQuery-138", "deterministicIds": ["JDC"], "queryString": "" },
            { "btType": "BTMIndividualCreatedByQuery-137", "deterministicIds": ["IF"], "queryString": "", "entityType": "VERTEX", "featureId": "FSUB" }] },
        { "btType": "BTMParameterEnum-145", "parameterId": "cplaneType", "enumName": "CPlaneType", "value": "PLANE_POINT" }],
        "subFeatures": [{ "btType": "BTMFeature-134", "featureType": "importForeign", "featureId": "FSUB", "parameters": [{ "btType": "BTMParameterBoolean-144", "parameterId": "isInContext", "value": true }] }] });
    let features = json!({ "features": [plane], "contextEntities": [
        { "subFeature": "FSUB", "body": "JFD", "id": "JFD", "kind": "BODY", "bodyType": "POINT" },
        { "subFeature": "FSUB", "body": "JFD", "id": "IF", "kind": "VERTEX", "point": [0.004, -0.011, -0.007] }] });
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("in-context-point.noshape"), &features, Default::default()).unwrap();
    let s = t.step(0);
    assert!(s.ours.is_some() && s.problems.is_empty() && s.status.as_deref() == Some("Ok"), "{:?} {:?} {:?}", s.status, s.message, s.problems);
}

/// The B-spline surfaces (IGES 128) of an IGES file whose written parameter range is reversed or runs off its knots:
/// "<DE>: <why>".
fn iges_bsurface_range_faults(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let section = |c: u8| text.lines().filter(move |l| l.len() >= 73 && l.as_bytes()[72] == c);
    let d: Vec<&str> = section(b'D').collect();
    let mut params: HashMap<usize, String> = HashMap::new();
    for l in section(b'P') {
        params.entry(l[64..72].trim().parse().unwrap_or(0)).or_default().push_str(&l[..64]);
    }
    let mut faults = Vec::new();
    for (i, pair) in d.chunks(2).enumerate() {
        if pair[0][..8].trim() != "128" {
            continue;
        }
        let de = 2 * i + 1;
        let p = params.get(&de).map(String::as_str).unwrap_or_default();
        let v: Vec<f64> = p.split(';').next().unwrap_or_default().split(',').skip(1).filter_map(|x| x.trim().replace('D', "E").parse().ok()).collect();
        let n = |k: usize| v.get(k).copied().unwrap_or(f64::NAN) as usize;
        let (k1, k2, m1, m2) = (n(0), n(1), n(2), n(3));
        let (s, t) = (&v[9..9 + k1 + m1 + 2], &v[9 + k1 + m1 + 2..9 + k1 + m1 + k2 + m2 + 4]);
        let b = &v[v.len() - 4..];
        let off = |a: f64, z: f64, lo: f64, hi: f64| a >= z || a < lo - 1e-9 * (1.0 + hi - lo) || z > hi + 1e-9 * (1.0 + hi - lo);
        if off(b[0], b[1], s[m1], s[k1 + 1]) || off(b[2], b[3], t[m2], t[k2 + 1]) {
            faults.push(format!("{de}: U {}..{} on knots {}..{}, V {}..{} on knots {}..{}", b[0], b[1], s[m1], s[k1 + 1], b[2], b[3], t[m2], t[k2 + 1]));
        }
    }
    faults
}

/// c2-rings-loft's Extruded ring in IGES: live read no part from ours (corpus-gaps-1125 "Data exchange", live xours
/// 1125), its face on a periodic loft band written V 0.0471..0.0032 (the face across the seam; its u 8e-6 past the
/// band's open end had skipped the re-cut). Every B-surface's range runs forward inside its knots.
#[test]
#[ignore = "T2: live's corpus from /root/parity/models (other people's work, never in the repo)"]
fn rings_iges_bsurfaces_run_forward_inside_their_knots() {
    let dir = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into())).join("c2-rings-loft");
    let Some((features, live, refs)) = read_model(&dir) else { return };
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("rings-iges.noshape"), &features, live_refs(&live, &refs)).expect("opened");
    for k in 0..t.len() {
        t.step(k);
    }
    let file = scratch("rings-iges.igs");
    t.call("export_parts", json!({ "format": "IGES", "file": file })).expect("exported");
    let faults = iges_bsurface_range_faults(&file);
    let _ = std::fs::remove_file(&file);
    assert!(faults.is_empty(), "{faults:#?}");
}

fn face_areas(body: &noshape_kernel::Shape) -> Vec<f64> {
    body.faces().iter().map(|f| f.area().unwrap() * 1e6).collect()
}

/// The bodies of `model`'s first `steps` features, built as in a studio with the older revolve edges, then as in one saved
/// now. None without the parity models.
fn bodies_by_the_studios_rule(model: &str, steps: usize) -> Option<[Vec<noshape_kernel::Shape>; 2]> {
    let dir = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into())).join(model);
    let (features, live, refs) = read_model(&dir)?;
    let mut all = live_refs(&live, &refs);
    add_sketch_refs(&mut all, &features["sketchBodies"], features["features"].as_array().map(Vec::as_slice).unwrap_or_default());
    let mut ctx = Ctx::new();
    let file = scratch(&format!("{model}-rule.noshape"));
    let mut t = Translator::open(&mut ctx, &file, &features, all).expect("opened");
    for k in 0..steps {
        t.step(k);
    }
    drop(t);
    let od = ctx.doc(file.to_str()).unwrap();
    let tab = noshape_ops::doc::find_tab(od.doc(), "Part Studio 1").unwrap();
    let noshape_model::document::TabContent::PartStudio(ps) = &od.doc().tab(tab).unwrap().content else { panic!("not a Part Studio") };
    let out = [true, false].map(|older| {
        let mut ps = ps.clone();
        ps.legacy_revolve_edge_directions = older;
        let out = noshape_model::regen::Regenerator::new().regenerate(&ps, &Default::default(), &od.doc().settings.units, &Default::default());
        out.context.bodies.iter().map(|b| b.shape.clone()).collect()
    });
    let _ = std::fs::remove_file(&file);
    Some(out)
}

/// c2-surf-workshop-pipe's sheet after its two Boundary surfaces: 4303.46 mm² in live, within 0.1 % in a studio saved now;
/// in one with the older revolve edges (its save of 28 November) v0.4.110's 4444.6924, where live's blend put its Bottom at
/// 2402 mm² for 720.
#[test]
#[ignore = "T2: live's corpus from /root/parity/models (other people's work, never in the repo)"]
fn pipe_boundary_surfaces_follow_the_studios_rule() {
    let Some(rules) = bodies_by_the_studios_rule("c2-surf-workshop-pipe", 19) else { return };
    let [older, newer] = rules.map(|bodies| bodies.iter().map(|b| face_areas(b).iter().sum::<f64>()).fold(0.0, f64::max));
    assert!((older - 4444.692437).abs() < 1e-3, "{older} mm², v0.4.110 4444.692437");
    assert!((newer - 4303.46).abs() < 4.3, "{newer} mm², live 4303.46");
}

/// c2-surf-workshop-singularities' Boundary surface, held in curvature to a split loft and its mirror image: 964.14 mm² in
/// live, joined to both. The split's edges are fitted in pieces, whose errors the blend must neither take for another bend at
/// its corners (986) nor leave on the patch's rim.
#[test]
#[ignore = "T2: live's corpus from /root/parity/models (other people's work, never in the repo)"]
fn singularities_boundary_surface_is_lives() {
    let Some([_, newer]) = bodies_by_the_studios_rule("c2-surf-workshop-singularities", 14) else { return };
    let sheet = newer.iter().find(|b| b.faces().len() == 3).expect("one sheet of three faces");
    assert_eq!(sheet.edges().len(), 10, "joined to both neighbours");
    let patch = face_areas(sheet).into_iter().fold(f64::MAX, f64::min);
    assert!((patch - 964.14).abs() < 1.4, "{patch} mm², live 964.14");
}

/// Live (bool/rings-shell-edit-1123 chain-2132): c2-rings-loft's "Extruded ring" diameter 20.5 → 21.32 mm. Its two
/// R3.137 arcs are held only by their ends on the trimmed ellipse and a mirror; live keeps their radius (3.1374) and
/// Extrude 1 is 989.9879 mm³.
#[test]
#[ignore = "T2: live's corpus from /root/parity/models (other people's work, never in the repo)"]
fn rings_extruded_ring_diameter_edit_solves_as_live() {
    let dir = PathBuf::from(std::env::var("NOSHAPE_PARITY_MODELS").unwrap_or_else(|_| "/root/parity/models".into())).join("c2-rings-loft");
    let Some((features, live, refs)) = read_model(&dir) else { return };
    let mut all = live_refs(&live, &refs);
    add_sketch_refs(&mut all, &features["sketchBodies"], features["features"].as_array().map(Vec::as_slice).unwrap_or_default());
    let mut ctx = Ctx::new();
    let mut t = Translator::open(&mut ctx, &scratch("rings-edit.noshape"), &features, all).expect("opened");
    for k in 0..3 {
        t.step(k);
    }
    let sketch = t.ours("FpcvM1Dv9WD6z1p_0").expect("Extruded ring").to_string();
    let g = t.call("sketch_get", json!({ "sketch": sketch })).expect("sketch_get");
    let text = g.to_string();
    let mut dims = Vec::new();
    fn walk(v: &Value, out: &mut Vec<Value>) {
        match v {
            Value::Object(m) => {
                if m.get("id").and_then(Value::as_str).is_some_and(|i| i.starts_with("dim:")) {
                    out.push(v.clone());
                }
                m.values().for_each(|x| walk(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    walk(&g, &mut dims);
    let dia = dims.iter().find(|d| d.to_string().contains("20.5")).unwrap_or_else(|| panic!("the Ø20.5 dimension in {dims:?}"));
    let id = dia["id"].as_str().unwrap().to_string();
    t.call("sketch_set_dimension", json!({ "sketch": sketch, "dimension": id, "value": "21.32 mm" })).expect("set");
    let after = t.call("sketch_get", json!({ "sketch": sketch })).expect("sketch_get");
    let arcs: Vec<&Value> = after["entities"].as_array().into_iter().flatten().filter(|e| e["type"] == "arc").collect();
    let near = |v: &Value, x: f64, y: f64| (v[0].as_f64().unwrap_or(f64::NAN) - x).hypot(v[1].as_f64().unwrap_or(f64::NAN) - y) < 1e-5;
    let kept = arcs.iter().any(|a| near(&a["center"], -6.054333, 14.216775) && near(&a["start"], -7.730992, 11.564972) && near(&a["end"], -2.917313, 14.265185));
    assert!(kept, "the free arc (live centre (-6.054333, 14.216775), r 3.137394) in {arcs:#?}\nbefore: {}", text.chars().take(2000).collect::<String>());
    // Live's evVolume is ~3e-5 below the exact profile x 8 mm at both diameters (989.9879 / 1094.4938); ours is exact.
    let mass = t.call("query_mass_properties", json!({})).expect("mass");
    let v = mass["volume"].as_f64().unwrap_or(f64::NAN);
    assert!((v / 989.9879 - 1.0).abs() < 1e-4, "Extrude 1's volume (live 989.9879 mm³): {mass}");
}
