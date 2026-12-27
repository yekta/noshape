//! Kernel inputs that crashed the process in qa's fuzzed documents (tickets
//! FILLET-SEGV, FILLET-SEGV-BLEND, DRAFT-SEGV-DOC, SHELL-SLAB-GPF), captured
//! with NOSHAPE_DUMP_OPS (common.cpp `dump_op`): each op must return, Ok or
//! an error, and leave the kernel usable. fillet-blend-segv still crashes
//! inside OCCT's surface/restriction blend and returns through the crash
//! guard; the others return without it (OCCT patch 0002).

use noshape_kernel::*;
use std::path::Path;

/// (input shape, its face / edge arguments, the op's parameter line).
fn load(name: &str) -> (Shape, Vec<Shape>, Vec<String>) {
    let crash = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/crash");
    let (dir, name) = match Path::new(name).parent() {
        Some(d) if !d.as_os_str().is_empty() => (d.to_path_buf(), Path::new(name).file_name().unwrap().to_str().unwrap()),
        _ => (crash, name),
    };
    let s = read_brep(&dir.join(format!("{name}.brep"))).unwrap();
    let (faces, edges) = (s.faces(), s.edges());
    let text = std::fs::read_to_string(dir.join(format!("{name}.txt"))).unwrap();
    let mut subs = Vec::new();
    let mut params = Vec::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.as_slice() {
            ["face", i] => subs.push(faces[i.parse::<usize>().unwrap()].clone()),
            ["edge", i] => subs.push(edges[i.parse::<usize>().unwrap()].clone()),
            _ => params = w.iter().map(|x| x.to_string()).collect(),
        }
    }
    (s, subs, params)
}

fn after(p: &[String], key: &str, n: usize) -> Vec<f64> {
    let i = p.iter().position(|x| x == key).unwrap_or_else(|| panic!("no {key} in {p:?}"));
    p[i + 1..i + 1 + n].iter().map(|x| x.parse().unwrap()).collect()
}

fn v3(v: &[f64]) -> DVec3 {
    DVec3::new(v[0], v[1], v[2])
}

/// Runs the captured op; returns its outcome as text (the op must return).
fn replay(name: &str) -> String {
    replay_as(name, true)
}

/// [`replay`]; `describe` false: the op only (profiling).
fn replay_as(name: &str, describe: bool) -> String {
    let (s, subs, p) = load(name);
    if p[0] == "project_along" {
        let parts = s.children();
        return match project_curves(&parts[0], &parts[1], Some(v3(&after(&p, "dir", 3)))) {
            Ok(r) => format!("ok edges {} length {:.9e}", r.edges().len(), r.edges().iter().map(|e| e.length().unwrap_or(0.0)).sum::<f64>()),
            Err(e) => format!("error {e}"),
        };
    }
    let r = match p[0].as_str() {
        "fillet" => {
            let radii: Vec<f64> = p[p.iter().position(|x| x == "radii").unwrap() + 1..].iter().map(|x| x.parse().unwrap()).collect();
            if p[2] == "1" { fillet_checked(&s, &subs, &radii) } else { fillet(&s, &subs, radii[0]) }
        }
        "draft" => {
            let plane = Plane::new(v3(&after(&p, "origin", 3)), v3(&after(&p, "normal", 3)), v3(&after(&p, "xdir", 3)));
            draft(&s, &subs, v3(&after(&p, "pull", 3)), &plane, after(&p, "angle", 1)[0])
        }
        "shell" => {
            let side = if p[4] == "1" { ShellSide::Outside } else { ShellSide::Inside };
            // NOSHAPE_REPLAY_METHOD: 1 offset only, 2 slabs only (compare paths).
            let method = match std::env::var("NOSHAPE_REPLAY_METHOD").as_deref() {
                Ok("1") => ShellMethod::Offset,
                Ok("2") => ShellMethod::Slabs,
                _ => ShellMethod::Auto,
            };
            shell_solid(&s, &subs, after(&p, "thickness", 1)[0], side, method)
        }
        "prism_until" => {
            let parts = s.children();
            extrude_up_to(&parts[0], v3(&after(&p, "dir", 3)), &parts[1], after(&p, "start_offset", 1)[0])
        }
        "blend_direct" => {
            let parts = s.children();
            blend_direct(&parts[0], &parts[1..], &subs)
        }
        "chamfer" => {
            let (d1, d2) = (after(&p, "d1", 1)[0], after(&p, "d2", 1)[0]);
            let spec = match after(&p, "mode", 1)[0] as u8 {
                0 => ChamferSpec::Equal(d1),
                1 => ChamferSpec::TwoDistances(d1, d2),
                _ => ChamferSpec::DistanceAngle(d1, d2),
            };
            let (edges, faces) = subs.split_at(if matches!(spec, ChamferSpec::Equal(_)) { subs.len() } else { subs.len() / 2 });
            if p[2] == "1" { chamfer_checked(&s, edges, spec, faces) } else { chamfer(&s, edges, spec, faces) }
        }
        "unify" => unify_same_domain(&s),
        "defeature" => delete_faces(&s, &subs),
        "offset" => offset_faces(&s, &subs, after(&p, "offset", 1)[0]),
        other => panic!("unknown op {other}"),
    };
    // NOSHAPE_REPLAY_OUT=<file>: the result written there as BRep (comparing platforms: c2-impeller-loft's fillet-28).
    if let (Ok(r), Ok(out)) = (&r, std::env::var("NOSHAPE_REPLAY_OUT")) {
        noshape_kernel::io::write_brep(&r.shape, Path::new(&out)).expect("write the result");
    }
    match r {
        Ok(_) if !describe => "ok".into(),
        Ok(r) => format!("ok valid {} volume {:.9e} faces {}", r.shape.is_valid(), r.shape.volume().unwrap_or(0.0), r.shape.faces().len()),
        Err(e) => format!("error {e}"),
    }
}

// fillet-blend-segv returns only through the crash guard (signals; structured exceptions on Windows,
// cpp/seh.cpp).
#[test]
fn crashing_kernel_inputs_return() {
    let _ = set_working_scale(1000.0);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/crash");
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).filter_map(|e| e.file_name().to_str()?.strip_suffix(".brep").map(str::to_string)).collect();
    names.sort();
    assert!(!names.is_empty());
    for n in &names {
        // Uncaptured: the last line names the input if one kills the process.
        let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("crash input {n}\n").as_bytes());
        eprintln!("{n}: {}", replay(n));
    }
    // The kernel still works.
    let b = make_box_corners(DVec3::ZERO, DVec3::ONE).unwrap();
    assert!((b.volume().unwrap() - 1.0).abs() < 1e-12);
}

/// Replays one NOSHAPE_DUMP_OPS capture (fillet, draft, shell, prism_until, unify, defeature, offsetfaces, project_along, blend_direct) and times it:
/// `NOSHAPE_REPLAY=<dir>/<name> cargo test -p noshape-kernel --test all crash_inputs::replay_one -- --ignored --nocapture`.
#[test]
#[ignore = "T2: a tool; needs NOSHAPE_REPLAY"]
fn replay_one() {
    let _ = set_working_scale(1000.0);
    let Ok(name) = std::env::var("NOSHAPE_REPLAY") else { return };
    // NOSHAPE_REPLAY_REPEAT=n: n times (profiling); the last one's time.
    let n: usize = std::env::var("NOSHAPE_REPLAY_REPEAT").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    for _ in 1..n {
        replay_as(&name, false);
    }
    let t = std::time::Instant::now();
    let r = replay(&name);
    eprintln!("{name}: {r} in {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    kernel_profile_mark("replay");
}

/// A checked fillet of a valid part gives a valid solid or fails, never an invalid part: c2-impeller-loft's Fillet
/// Flansch zum Stroemungskanal (r 0.8 on 4 edges) came out an invalid 51-face part, its retries' shape fixes having
/// loosened the part they retried on. The capture is a parity model's, kept outside the repo:
/// `NOSHAPE_FILLET_VALID_INPUT=<dir>/<name>` (a NOSHAPE_DUMP_OPS fillet capture of a valid part).
#[test]
#[ignore = "T2: needs NOSHAPE_FILLET_VALID_INPUT (a capture outside the repo)"]
fn a_checked_fillet_of_a_valid_part_never_gives_an_invalid_one() {
    let _ = set_working_scale(1000.0);
    let Ok(name) = std::env::var("NOSHAPE_FILLET_VALID_INPUT") else { return };
    let (s, edges, p) = load(&name);
    assert!(s.is_valid(), "the capture's part is invalid");
    let radii: Vec<f64> = p[p.iter().position(|x| x == "radii").unwrap() + 1..].iter().map(|x| x.parse().unwrap()).collect();
    match fillet_checked(&s, &edges, &radii) {
        Ok(r) => assert!(r.shape.is_valid() && r.shape.count(ShapeType::Solid) == 1, "an invalid part: {} faces", r.shape.count(ShapeType::Face)),
        Err(e) => assert!(e.to_string().contains("fillet gave an invalid solid") || e.to_string().contains("fillet failed"), "{e}"),
    }
}

/// qa's tickets/cli-fillet-hang Fillet 2 (MAC-FILLET-HANG-INVALID-SOLID): R5 on seven edges of the part Fillet 1
/// (R19.9) and Shell 1 left beside a 20 mm wall, among them 0.1 and 0.2 mm slivers and two smooth edges. Along the
/// Shell's arcs, rational B-splines that are quarter circles, the first build was invalid (18 faces, 18 mm edge
/// tolerances) and came through Ok; on them made exact it is valid with live's 14 faces.
#[test]
fn a_fillet_along_a_shells_spline_quarter_circles_builds_on_exact_ones_as_live() {
    let _ = set_working_scale(1000.0);
    let (s, edges, p) = load("fillet-hang-fillet-2");
    let radii = after(&p, "radii", 1);
    let r = fillet_checked(&s, &edges, &radii).expect("live builds Fillet 2");
    assert!(r.shape.is_valid() && r.shape.count(ShapeType::Solid) == 1, "an invalid part");
    assert_eq!(r.shape.count(ShapeType::Face), 14, "live's faces");
}

/// qa's cli-draft-die Draft 5 (BLEND-RUST-DEFAULT-REGEN): a 0.1 mm chamfer face drafted 30° that OCCT's draft
/// can't do, so the draft wedges do it. The same solid with OCCT's blends and with noshape's (another frame for
/// the face's plane, other vertices at its 0.1 mm tolerance) gave no wedge on the first and +1.66 mm³ on the
/// second; the wedge (the face, 0.204 mm², times ~8.1 mm between its plane and the drafted one) is the same on
/// both now.
#[test]
fn draft_wedges_of_a_chamfer_sliver_are_the_same_on_both_inputs() {
    let _ = set_working_scale(1000.0);
    let mut got = Vec::new();
    for name in ["draft-die-occt-blends", "draft-die-noshape-blends"] {
        let (s, subs, p) = load(name);
        let plane = Plane::new(v3(&after(&p, "origin", 3)), v3(&after(&p, "normal", 3)), v3(&after(&p, "xdir", 3)));
        let r = draft_wedges(&s, &subs, v3(&after(&p, "pull", 3)), &plane, after(&p, "angle", 1)[0]).unwrap();
        assert!(r.shape.is_valid(), "{name}");
        let grown = (volume_properties(&r.shape).unwrap().mass - volume_properties(&s).unwrap().mass) * 1e9;
        got.push((grown, r.shape.count(ShapeType::Face)));
    }
    assert!((got[0].0 - got[1].0).abs() < 1e-6 && (got[0].0 - 1.6629).abs() < 1e-3, "{got:?}");
    assert_eq!((got[0].1, got[1].1), (25, 25));
}

/// Fuzz seed 1151's Draft (RUST-EXTRUDE-SCOPE-SLOW): OCCT's draft of this valid part left a vertex of tolerance
/// 1.3e154 in a result its checker called valid, and every later Boolean's classification on it ground for minutes
/// (an extrude's collision check: 7 min, then the extrude failed). The draft fails on it now, and the wedge draft
/// (draft_robust's fallback) builds it.
#[test]
fn a_draft_leaving_a_huge_tolerance_fails_and_the_wedges_build_it() {
    let _ = set_working_scale(1000.0);
    let (s, subs, p) = load("draft-huge-tolerance");
    let plane = Plane::new(v3(&after(&p, "origin", 3)), v3(&after(&p, "normal", 3)), v3(&after(&p, "xdir", 3)));
    let (pull, angle) = (v3(&after(&p, "pull", 3)), after(&p, "angle", 1)[0]);
    let e = draft(&s, &subs, pull, &plane, angle).expect_err("OCCT's draft taken with its huge tolerance");
    assert!(e.to_string().contains("tolerance"), "{e}");
    let r = draft_wedges(&s, &subs, pull, &plane, angle).expect("the wedge draft");
    assert!(r.shape.is_valid());
}

/// asm-bjr-config 5d8bc1's Kerf Compensation 1 (dx): a 1.5 mm triangular plate's three sides, three countersinks and
/// their bores offset out by 0.09 mm. OCCT's offset in metres came back empty ("Could not offset selected faces as
/// requested."); in millimetres it builds: 11 faces, the input's 3685.749 mm³ plus ~0.09 mm over ~483 mm² of faces.
#[test]
fn a_plates_sides_and_countersinks_offset_by_a_kerf() {
    let _ = set_working_scale(1000.0);
    let (s, subs, _) = load("kerf-offset");
    let r = offset_faces(&s, &subs, 0.00009).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.faces().len(), 11);
    let v = r.volume().unwrap() * 1e9;
    assert!((v - 3729.04).abs() < 0.01, "{v} mm³");
}

#[test]
fn open_edges_of_an_open_solid() {
    let open = read_brep(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/open-box.brep")).unwrap();
    assert_eq!(open.open_edges().unwrap(), 4);
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    assert_eq!(cube.open_edges().unwrap(), 0);
    let cylinder = make_cylinder(&Plane::xy(), 0.005, 0.01, std::f64::consts::TAU).unwrap();
    assert_eq!(cylinder.open_edges().unwrap(), 0, "a seam bounds one face twice");
}

/// A cut's result with `shape` for its own.
fn cut_result(shape: &Shape, history: History) -> OpResult {
    OpResult { shape: shape.clone(), history }
}

#[test]
fn a_cut_leaving_an_open_edge_is_impossible() {
    let open = read_brep(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/open-box.brep")).unwrap();
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let corner = make_box_corners(DVec3::splat(0.008), DVec3::splat(0.012)).unwrap();
    let left = cut_result(&open, History::default());
    assert_eq!(boolean::impossible_cut(&[cube], std::slice::from_ref(&corner), &left), Some("the cut left an open edge"));
    assert_ne!(boolean::impossible_cut(&[open], &[corner], &left), Some("the cut left an open edge"), "its object was open");
}

/// cli-suppress-stall's Chamfer 6, wider than its faces: three of its six tools fold through themselves and OCCT's cut is
/// wrong, which no tolerance mends, so it fails after one try (three more took 0.7 s to the same error).
#[test]
fn a_wrong_cut_by_a_folded_tool_is_not_tried_again() {
    let inputs = Shape::from_bin_bytes(include_bytes!("data/crash/folded-chamfer-tools.bin")).unwrap();
    let (objects, tools) = (inputs.children()[0].children(), inputs.children()[1].children());
    // (610,000 steps; with the three more tries 1,480,000.)
    let (r, spent) = noshape_kernel::with_work("a cut by folded tools", 1_000_000, || boolean(BooleanOp::Cut, &objects, &tools, &BooleanOptions { tools_touch: true, takes_open: true, ..Default::default() }));
    assert!(!spent, "tried again");
    assert!(r.is_err_and(|e| e.to_string().contains("the cut isn't its object less its tools")));
}

/// c2-genesis-trunk-hanger's Fillet "3", its corner tools off its part: OCCT leaves the cut open, and a blend, which looks
/// for that itself and cuts again by its radius' tolerance, gets it back as it is; any other cut is tried again, then fails.
#[test]
fn an_open_cut_goes_back_to_who_asks_for_it() {
    let inputs = Shape::from_bin_bytes(include_bytes!("data/crash/open-corner-cut.bin")).unwrap();
    let (objects, tools) = (inputs.children()[0].children(), inputs.children()[1].children());
    let cut = |takes_open| boolean(BooleanOp::Cut, &objects, &tools, &BooleanOptions { takes_open, tools_touch: true, ..Default::default() });
    assert!(cut(true).is_ok_and(|r| r.shape.count(ShapeType::Solid) > 0));
    match cut(false) {
        Err(e) => assert!(e.to_string().contains("the cut left an open edge"), "{e}"),
        Ok(r) => assert_eq!(r.shape.open_edges().unwrap(), 0),
    }
}

/// The volumes of a plate and a tool from `data`, of OCCT's union and of the plate less the tool, in mm³, both valid;
/// the union `by` this path. (noshape's own Boolean, which builds them too, is off.)
fn joined_and_cut(data: &[u8], by: &str) -> [f64; 4] {
    let both = Shape::from_bin_bytes(data).unwrap().children();
    let volume = |s: &Shape| 1e9 * s.volume().unwrap();
    let run = |op| {
        set_rust_boolean(Some(false));
        let r = boolean(op, &both[..1], &both[1..], &BooleanOptions::default()).unwrap().shape;
        set_rust_boolean(None);
        assert!(r.is_valid(), "{op:?}");
        if op == BooleanOp::Fuse {
            assert_eq!(last_boolean_path(), by);
        }
        volume(&r)
    };
    [volume(&both[0]), volume(&both[1]), run(BooleanOp::Fuse), run(BooleanOp::Cut)]
}

/// A comb of thin ribs sunk into a wavy plate: OCCT dropped the crossings of the ribs' 0.46 mm edges with the plate's
/// spline face (patch 0055), and the union was both bodies laid into one another, valid, 13.74 mm³ in it twice; the cut
/// took nothing.
#[test]
fn a_comb_sunk_into_a_wavy_plate_is_joined_and_cut_right() {
    let [plate, comb, joined, cut] = joined_and_cut(include_bytes!("data/crash/comb-in-a-wavy-plate.bin"), "occt");
    assert!((joined - plate - 496.876).abs() < 0.05, "{:.3} mm³ added", joined - plate);
    assert!((joined - cut - comb).abs() < 0.05, "{:.3} mm³ added, {:.3} taken of {comb:.3}", joined - plate, plate - cut);
}

/// A bar whose edge dips through a wavy plate twice, 2 mm apart, in one piece of OCCT's search but on two of the face's:
/// the second crossing was lost (patch 0055), both results left open.
#[test]
fn an_edge_that_meets_a_wavy_face_twice_close_together_is_cut_at_both() {
    let [plate, bar, joined, cut] = joined_and_cut(include_bytes!("data/crash/bar-along-waves.bin"), "occt");
    assert!((plate - cut - 281.13).abs() < 0.2, "{:.3} mm³ taken", plate - cut);
    assert!((joined - cut - bar).abs() < 0.2, "{:.3} mm³ added, {:.3} taken of {bar:.3}", joined - plate, plate - cut);
}

/// A tooth's edge meets the plate 9.5 µm from its corner, within the two's tolerances: OCCT's union was the plate alone,
/// valid, and is made again with a fuzzy value (joined_wrong).
#[test]
fn a_union_that_lost_its_tool_is_made_again() {
    let [plate, comb, joined, cut] = joined_and_cut(include_bytes!("data/crash/comb-in-a-wavy-plate-near-its-corner.bin"), "occt_fuzzy");
    assert!((joined - plate - 895.0).abs() < 0.5, "{:.3} mm³ added", joined - plate);
    assert!((joined - cut - comb).abs() < 0.2, "{:.3} mm³ added, {:.3} taken of {comb:.3}", joined - plate, plate - cut);
}

/// A long bar whose edge runs along a wavy plate's face within its tolerance between two crossings: a union that still
/// isn't its inputs together keeps its body and names the two and the place.
#[test]
fn a_union_unlike_its_inputs_after_every_try_names_them() {
    let both = Shape::from_bin_bytes(include_bytes!("data/crash/bar-grazing-waves.bin")).unwrap().children();
    set_rust_boolean(Some(false));
    let joined = boolean(BooleanOp::Fuse, &both[..1], &both[1..], &BooleanOptions::default()).unwrap().shape;
    let told = noshape_kernel::last_union_unlike();
    assert_eq!(told.is_some(), boolean::result_differs(BooleanOp::Fuse, &both[..1], &both[1..], &joined, 96));
    assert!(told.is_none_or(|w| w.face != w.other && w.face < 2 && w.other < 2), "{told:?}");
    boolean(BooleanOp::Cut, &both[..1], &both[1..], &BooleanOptions { unjudged: true, ..Default::default() }).unwrap();
    assert_eq!(noshape_kernel::last_union_unlike(), None);
    set_rust_boolean(None);
}

/// A union without its tool, or with it laid into the object uncut (13.74 mm³ in it twice), is told from the right one.
#[test]
fn a_union_unlike_its_inputs_together_is_told() {
    let both = Shape::from_bin_bytes(include_bytes!("data/crash/comb-in-a-wavy-plate.bin")).unwrap().children();
    let differs = |r: &Shape| boolean::result_differs(BooleanOp::Fuse, &both[..1], &both[1..], r, 32);
    assert!(!differs(&boolean(BooleanOp::Fuse, &both[..1], &both[1..], &BooleanOptions::default()).unwrap().shape));
    assert!(differs(&both[0]), "the comb is missing");
    assert!(differs(&Shape::compound(&both)), "laid into one another");
}

#[test]
fn a_cut_adding_volume_is_impossible() {
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let corner = make_box_corners(DVec3::splat(0.008), DVec3::splat(0.012)).unwrap();
    let more = make_box_corners(DVec3::ZERO, DVec3::new(0.01, 0.01, 0.0101)).unwrap();
    assert_eq!(boolean::impossible_cut(&[cube], &[corner], &cut_result(&more, History::default())), Some("the cut added volume"));
}

#[test]
fn a_cut_taking_nothing_with_a_tools_face_is_impossible() {
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let corner = make_box_corners(DVec3::splat(0.008), DVec3::splat(0.012)).unwrap();
    let right = cut(&cube, &corner).unwrap();
    assert_eq!(boolean::impossible_cut(std::slice::from_ref(&cube), std::slice::from_ref(&corner), &right), None);
    let nothing = "the cut has a tool's face but took nothing away";
    let same = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let mut history = right.history.clone();
    history.records.retain(|h| h.output_kind == ShapeType::Face && h.arg == 1);
    for h in &mut history.records {
        h.output_index = 0;
    }
    let kept = cut_result(&same, history);
    assert_eq!(boolean::impossible_cut(std::slice::from_ref(&cube), &[corner], &kept), Some(nothing));
    // (A tool only touching it takes nothing, rightly; a 10 um one takes 1e-6 mm³.)
    let beside = make_box_corners(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.02, 0.01, 0.01)).unwrap();
    let tiny = make_box_corners(DVec3::splat(0.00999), DVec3::splat(0.012)).unwrap();
    for tool in [beside, tiny] {
        for rust in [true, false] {
            set_rust_boolean(Some(rust));
            let r = cut(&cube, &tool);
            set_rust_boolean(None);
            assert_eq!(boolean::impossible_cut(std::slice::from_ref(&cube), std::slice::from_ref(&tool), &r.unwrap()), None);
        }
    }
}

#[test]
fn a_cut_taking_more_than_its_tools_volume_is_impossible() {
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let small = make_box_corners(DVec3::splat(0.0095), DVec3::splat(0.0105)).unwrap();
    let big = make_box_corners(DVec3::splat(0.008), DVec3::splat(0.011)).unwrap();
    let why = |tool: &Shape, r: &OpResult| boolean::impossible_cut(std::slice::from_ref(&cube), std::slice::from_ref(tool), r);
    let too_much = cut(&cube, &big).unwrap();
    assert_eq!(why(&small, &cut(&cube, &small).unwrap()), None);
    assert_eq!(why(&small, &too_much), Some("the cut took away more than its tools' volume"), "8 mm³ gone for a 1 mm³ tool");
    let enclosed = make_box_corners(DVec3::splat(0.004), DVec3::splat(0.006)).unwrap();
    assert_eq!(why(&enclosed, &cut(&cube, &enclosed).unwrap()), None, "all of an enclosed tool's volume");
    let alike = make_box_corners(DVec3::splat(5e-8), DVec3::splat(0.01 - 5e-8)).unwrap();
    let nothing = cut_result(&Shape::compound(&[]), History::default());
    assert_eq!(why(&alike, &nothing), None, "a tool its object's size but for a tolerance takes all of it");
    let sheet = make_plane_face(&Plane::xy(), 0.0, 0.01, 0.0, 0.01).unwrap();
    assert_eq!(why(&sheet, &too_much), None, "a sheet tool isn't judged");
}

#[test]
fn a_cut_unlike_its_object_less_its_tools_is_told() {
    let cube = make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
    let corner = make_box_corners(DVec3::splat(0.007), DVec3::splat(0.012)).unwrap();
    let bigger = make_box_corners(DVec3::splat(0.006), DVec3::splat(0.012)).unwrap();
    let differs = |tool: &Shape, r: &Shape| boolean::cut_differs(std::slice::from_ref(&cube), std::slice::from_ref(tool), r, 16);
    let right = cut(&cube, &corner).unwrap().shape;
    assert!(!differs(&corner, &right));
    assert!(differs(&corner, &cube), "nothing taken");
    assert!(differs(&corner, &cut(&cube, &bigger).unwrap().shape), "64 mm³ gone where 27 meet the tool of 125");
    let hole = make_cylinder(&Plane::xy(), 0.003, 0.02, std::f64::consts::TAU).unwrap();
    assert!(!differs(&hole, &cut(&cube, &hole).unwrap().shape), "a hole's quarter at a corner");
    let beside = make_box_corners(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.02, 0.01, 0.01)).unwrap();
    assert!(!differs(&beside, &cube), "a tool only touching it");
    let open = read_brep(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/open-box.brep")).unwrap();
    let far = open.bounding_box(true).unwrap();
    let whole = make_box_corners(far.min, far.max).unwrap();
    let tool = make_box_corners(far.max - far.size() * 0.1, far.max + far.size()).unwrap();
    assert!(boolean::cut_differs(&[whole], &[tool], &open, 16), "lines go in and never out");
}
