//! Booleans with patterned tools (rotated or translated copies of one tool), timed: noshape's way (whatever
//! op_boolean does) against OCCT's alone on the same inputs, each case's faces and volume the same both ways.
//! T2 (seconds to minutes each); `tools/tiers/perf.sh -n 1 -p noshape-kernel --test all -- bool_patterns::
//! --ignored --nocapture --test-threads=1` on vibe3. NOSHAPE_KERNEL_PROFILE=1 adds each case's kernel and OCCT steps.

use glam::DVec3;
use noshape_kernel as k;
use std::f64::consts::{PI, TAU};
use std::time::Instant;

/// Cuts (or fuses) `tools` from `object` both ways; prints and compares.
fn bench(name: &str, op: k::BooleanOp, object: &k::Shape, tools: &[k::Shape], opts: &k::BooleanOptions) -> f64 {
    bench_within(name, op, object, tools, opts, 1e-9)
}

/// `bench`, the volumes the same to `volume_tol` relative. Our volume.
fn bench_within(name: &str, op: k::BooleanOp, object: &k::Shape, tools: &[k::Shape], opts: &k::BooleanOptions, volume_tol: f64) -> f64 {
    let run = |rust: Option<bool>| {
        k::set_rust_boolean(rust);
        let t = Instant::now();
        let r = k::boolean(op, std::slice::from_ref(object), tools, opts).unwrap_or_else(|e| panic!("{name}: {e}"));
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let path = k::last_boolean_path();
        // (Where noshape's Boolean declined: why.)
        let path = if path != "rust" && rust.is_none() && !k::last_rust_decline().is_empty() { format!("{path}: {}", k::last_rust_decline()) } else { path };
        k::set_rust_boolean(None);
        let v: f64 = r.shape.volume().unwrap_or(0.0);
        (ms, path, v, r.shape.count(k::ShapeType::Face), r.shape.is_valid())
    };
    let ours = run(None);
    k::kernel_profile_mark(&format!("{name} (ours)"));
    // (NOSHAPE_PATTERNS_OURS=1: noshape's way alone, not compared.)
    if std::env::var_os("NOSHAPE_PATTERNS_OURS").is_some() {
        eprintln!("pattern {name}: {:.1} ms ({}); {:.6e} m³, {} faces, valid {}", ours.0, ours.1, ours.2, ours.3, ours.4);
        return ours.2;
    }
    let occt = run(Some(false));
    k::kernel_profile_mark(&format!("{name} (OCCT)"));
    eprintln!("pattern {name}: {:.1} ms ({}), OCCT {:.1} ms ({}, {:.1}x); {:.6e} m³, {} faces, valid {}; {} tools (OCCT's: {:.6e} m³, {} faces, valid {})", ours.0, ours.1, occt.0, occt.1, occt.0 / ours.0, ours.2, ours.3, ours.4, tools.len(), occt.2, occt.3, occt.4);
    // (Where OCCT's result isn't valid, ours must be: not the same as it.)
    assert!(ours.4 || !occt.4, "{name}: not valid");
    if occt.4 {
        assert_eq!(ours.3, occt.3, "{name}: faces");
        assert!((ours.2 - occt.2).abs() <= volume_tol * occt.2.abs(), "{name}: volume {} against OCCT's {} ({})", ours.2, occt.2, occt.1);
    }
    ours.2
}

fn rotated(tool: &k::Shape, axis_origin: DVec3, axis: DVec3, n: usize) -> Vec<k::Shape> {
    (0..n).map(|i| k::transform(tool, &k::Transform::Rotate { origin: axis_origin, axis, angle: TAU * i as f64 / n as f64 }, true).unwrap().shape).collect()
}

fn z_frame(o: DVec3) -> k::Plane {
    k::Plane::new(o, DVec3::Z, DVec3::X)
}

/// Whether this is the process to run test `name` in: one of its own with `envs` set, started here otherwise. A setting
/// holds for a whole process, so the tests side by side with it in this one would get it too.
fn alone(name: &str, envs: &[(&str, &str)]) -> bool {
    const ALONE: &str = "NOSHAPE_TEST_ALONE";
    if std::env::var(ALONE).is_ok_and(|n| n == name) {
        return true;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(ALONE, name)
        .envs(envs.iter().copied())
        .status()
        .unwrap();
    assert!(status.success(), "{name} in a process of its own: {status}");
    false
}

/// 24 through holes on a circle in a plate.
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn holes_on_a_circle_in_a_plate() {
    let plate = k::make_box_corners(DVec3::new(-0.05, -0.05, 0.0), DVec3::new(0.05, 0.05, 0.01)).unwrap();
    let hole = k::make_cylinder(&z_frame(DVec3::new(0.035, 0.0, -0.001)), 0.003, 0.012, TAU).unwrap();
    bench("holes on a circle", k::BooleanOp::Cut, &plate, &rotated(&hole, DVec3::ZERO, DVec3::Z, 24), &k::BooleanOptions::default());
}

/// 24 radial holes into a cylinder's side.
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn radial_holes_in_a_cylinder() {
    let cyl = k::make_cylinder(&z_frame(DVec3::ZERO), 0.025, 0.05, TAU).unwrap();
    let hole = k::make_cylinder(&k::Plane::new(DVec3::new(0.015, 0.0, 0.025), DVec3::X, DVec3::Y), 0.002, 0.015, TAU).unwrap();
    bench("radial holes", k::BooleanOp::Cut, &cyl, &rotated(&hole, DVec3::ZERO, DVec3::Z, 24), &k::BooleanOptions::default());
}

/// 12 radial holes into a cylinder: the pattern's rotation found, one period's places, crossings, pieces and
/// classification for the rest; as OCCT's.
#[test]
fn radial_holes_by_one_period() {
    let cyl = k::make_cylinder(&z_frame(DVec3::ZERO), 0.025, 0.05, TAU).unwrap();
    let hole = k::make_cylinder(&k::Plane::new(DVec3::new(0.015, 0.0, 0.025), DVec3::X, DVec3::Y), 0.002, 0.015, TAU).unwrap();
    bench("radial holes, 12", k::BooleanOp::Cut, &cyl, &rotated(&hole, DVec3::ZERO, DVec3::Z, 12), &k::BooleanOptions::default());
}

/// 400 fins (a 20 × 20 grid of thin boxes) fused onto a plate's top, each reaching into it.
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn four_hundred_fins_on_a_plate() {
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.2, 0.2, 0.01)).unwrap();
    let fin = k::make_box_corners(DVec3::new(0.004, 0.002, 0.008), DVec3::new(0.006, 0.008, 0.03)).unwrap();
    let tools: Vec<k::Shape> = (0..400).map(|i| k::transform(&fin, &k::Transform::Translate(DVec3::new(0.01 * (i % 20) as f64, 0.01 * (i / 20) as f64, 0.0)), true).unwrap().shape).collect();
    bench("400 fins", k::BooleanOp::Fuse, &plate, &tools, &k::BooleanOptions::default());
}

/// A 10 × 10 grid of pockets in a plate's top.
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn a_grid_of_pockets() {
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.2, 0.2, 0.02)).unwrap();
    let pocket = k::make_box_corners(DVec3::new(0.005, 0.005, 0.014), DVec3::new(0.015, 0.015, 0.021)).unwrap();
    let tools: Vec<k::Shape> = (0..100).map(|i| k::transform(&pocket, &k::Transform::Translate(DVec3::new(0.02 * (i % 10) as f64, 0.02 * (i / 10) as f64, 0.0)), true).unwrap().shape).collect();
    bench("pocket grid", k::BooleanOp::Cut, &plate, &tools, &k::BooleanOptions::default());
}

/// 40 slots around a disc's rim (gear-like teeth between them).
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn slots_around_a_disc() {
    let disc = k::make_cylinder(&z_frame(DVec3::ZERO), 0.03, 0.01, TAU).unwrap();
    let slot = k::make_box_corners(DVec3::new(0.025, -0.0015, -0.001), DVec3::new(0.032, 0.0015, 0.011)).unwrap();
    bench("gear slots", k::BooleanOp::Cut, &disc, &rotated(&slot, DVec3::ZERO, DVec3::Z, 40), &k::BooleanOptions::default());
}

/// A V-groove swept along a helix round a cylinder, `n` of them by rotation, and with `mirrored` their mirror
/// images too (a diamond knurl's two families).
fn helical(n: usize, mirrored: bool) -> (k::Shape, Vec<k::Shape>) {
    let frame = z_frame(DVec3::ZERO);
    let (r, h) = (0.025, 0.04);
    let pitch = 2.0 * r * std::f64::consts::PI * 60f64.to_radians().tan();
    let cyl = k::make_cylinder(&frame, r, h, TAU).unwrap();
    let helix = k::make_helix(&frame, r, pitch, h, false, 0.0).unwrap();
    let (depth, half) = (0.0008, 0.0008 * 40f64.to_radians().tan() / 30f64.to_radians().cos());
    let p = |t: f64, d: f64| DVec3::new(r + d, t, 0.0);
    let face = k::make_face_from_wire(&k::make_polyline(&[p(half, 0.0), p(0.0, depth), p(-half, 0.0), p(0.0, -depth)], true).unwrap(), true).unwrap();
    let tool = k::sweep(&face, &helix, &k::SweepOptions::default()).unwrap().shape;
    let mut tools = rotated(&tool, DVec3::ZERO, DVec3::Z, n);
    if mirrored {
        let mirror = k::Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X);
        let m: Vec<k::Shape> = tools.iter().map(|t| k::transform(t, &k::Transform::Mirror(mirror), true).unwrap().shape).collect();
        tools.extend(m);
    }
    (cyl, tools)
}

/// 12 helical grooves (a 12-start thread's).
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn helical_grooves() {
    let (cyl, tools) = helical(12, false);
    bench("helical grooves", k::BooleanOp::Cut, &cyl, &tools, &k::BooleanOptions::default());
}

/// 16 helical grooves each way, crossing (a small diamond knurl).
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn crossing_helical_grooves() {
    let (cyl, tools) = helical(16, true);
    // (OCCT's groove faces are 0.5 % small, its body 1.6e-5 off.)
    let v = bench_within("crossing helical grooves", k::BooleanOp::Cut, &cyl, &tools, &k::BooleanOptions::default(), 1e-4);
    // (Integrated from the grooves' cross-section turning with the height.)
    assert!((v - 7.779327e-5).abs() < 1e-6 * v, "{v} m³");
}

/// The B94.6 diamond knurl's cut as the Feature Studio feature makes it (core's
/// custom_features::knurl_feature_b94_on_a_cylinder): 148 grooves, recorded (tests/data/patterns).
#[test]
#[ignore = "T2: timed pattern Booleans (minutes)"]
fn the_b94_diamond_knurl() {
    // (OCCT's pave filler grows ~4–8 GB on it: past the default budget on a small machine.) Its steps too.
    if !alone("bool_patterns::the_b94_diamond_knurl", &[("NOSHAPE_BOOLEAN_MEMORY_MB", "16000"), ("NOSHAPE_KERNEL_PROFILE", "1")]) {
        return;
    }
    // At the model's working scale (millimetres), as the feature runs.
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/patterns");
    let c = k::bool_corpus::load(&dir, "d14b48a8ddf91647").expect("the recorded knurl");
    // (The volume to 1e-7: the_b94_knurl_by_noshapes_boolean.)
    bench_within("B94.6 diamond knurl", c.op, &c.objects[0], &c.tools, &c.opts, 1e-7);
}

/// A fill pattern's holes: a plate cut by 40 x 40 cylinders through it, its first column notches in its side (so not
/// the holes' own path) (cf-fill-pattern's 1739: its faces' pieces asked against each cylinder's coplanar caps one
/// pair at a time, 7.9 s; and OCCT's check of its faces with 1739 wires each, 0.8 s).
#[test]
#[ignore = "T2: timed pattern Booleans"]
fn a_fill_pattern_of_holes_in_a_plate() {
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.2, 0.2, 0.004)).unwrap();
    let hole = k::make_cylinder(&z_frame(DVec3::new(0.0, 0.0025, 0.0)), 0.0015, 0.004, TAU).unwrap();
    let holes: Vec<k::Shape> = (0..1600).map(|i| k::transform(&hole, &k::Transform::Translate(DVec3::new(0.005 * (i % 40) as f64, 0.005 * (i / 40) as f64, 0.0)), true).unwrap().shape).collect();
    bench("fill pattern of 1600 holes", k::BooleanOp::Cut, &plate, &holes, &k::BooleanOptions::default());
}

/// A face cut by disks on its plane (a fill pattern's region less its instances, its 1735 disks: OCCT's 0.9 s, ours
/// 0.16 s): the face's pieces on no disk, as OCCT's, history too: the face's untouched edges and vertices Kept by 25
/// disks, Modified by 72 (64 or more: OCCT's path cuts scaled copies of the inputs).
#[test]
fn a_face_cut_by_disks_on_its_plane_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let top = |s: &k::Shape, z: f64| s.faces().into_iter().find(|f| (f.centroid().unwrap().z - z).abs() < 1e-9).expect("its top");
    let face = top(&k::make_box_corners(DVec3::ZERO, DVec3::new(0.06, 0.04, 0.01)).unwrap(), 0.01);
    let near = |a: &std::collections::BTreeMap<String, Vec<Vec<f64>>>, b: &std::collections::BTreeMap<String, Vec<Vec<f64>>>| {
        a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| v.len() == w.len() && v.iter().all(|x| w.iter().any(|y| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| (p - q).abs() <= 1e-9)))))
    };
    for (nx, ny, r) in [(5, 5, 0.002), (9, 8, 0.001)] {
        let disks: Vec<k::Shape> = (0..nx * ny).map(|i| top(&k::make_cylinder(&z_frame(DVec3::new(0.06 * ((i % nx) as f64 + 0.5) / nx as f64, 0.04 * ((i / nx) as f64 + 0.5) / ny as f64, 0.0)), r, 0.01, TAU).unwrap(), 0.01)).collect();
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&face), &disks, &k::BooleanOptions::default()).expect("the cut");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{}", k::last_rust_decline());
        assert!((ours.shape.area().unwrap() - occt.shape.area().unwrap()).abs() <= 1e-12);
        assert_eq!(ours.shape.count(k::ShapeType::Edge), occt.shape.count(k::ShapeType::Edge));
        assert!(near(&placed_records(&ours), &placed_records(&occt)), "{} disks, history: ours {:?}\nOCCT's {:?}", disks.len(), placed_records(&ours).keys().filter(|k| k.starts_with("arg0")).collect::<Vec<_>>(), placed_records(&occt).keys().filter(|k| k.starts_with("arg0")).collect::<Vec<_>>());
    }
}

/// A plate and its top face cut by 30 slots (a louver's sheet: planar faces of lines, checked without BRepCheck's
/// wire pairs) are taken by noshape's Boolean, valid and as OCCT's.
#[test]
fn slots_through_a_plate_and_its_face_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.12, 0.08, 0.002)).unwrap();
    let face = plate.faces().into_iter().find(|f| (f.centroid().unwrap().z - 0.002).abs() < 1e-9).expect("its top");
    let slot = k::make_box_corners(DVec3::new(0.005, 0.005, -0.001), DVec3::new(0.015, 0.009, 0.003)).unwrap();
    let slots: Vec<k::Shape> = (0..30).map(|i| k::transform(&slot, &k::Transform::Translate(DVec3::new(0.02 * (i % 5) as f64, 0.012 * (i / 5) as f64, 0.0)), true).unwrap().shape).collect();
    for (name, object) in [("plate", &plate), ("face", &face)] {
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(object), &slots, &k::BooleanOptions::default()).expect("the cut");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{name}: {}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "{name}: valid");
        assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "{name}: edges");
        assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "{name}: faces");
        assert!((ours.area().unwrap() - occt.area().unwrap()).abs() <= 1e-12, "{name}: area");
    }
}

/// A plate cut by 24 round holes and 6 slots, and its top face by the same (planar faces of lines and arcs, checked
/// without BRepCheck's wire pairs): noshape's Boolean, valid and as OCCT's.
#[test]
fn round_holes_and_slots_through_a_plate_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.12, 0.08, 0.002)).unwrap();
    let face = plate.faces().into_iter().find(|f| (f.centroid().unwrap().z - 0.002).abs() < 1e-9).expect("its top");
    let mut tools: Vec<k::Shape> = (0..24).map(|i| k::make_cylinder(&z_frame(DVec3::new(0.01 + 0.02 * (i % 6) as f64, 0.01 + 0.012 * (i / 6) as f64, -0.001)), 0.003, 0.004, TAU).unwrap()).collect();
    for i in 0..6 {
        let (x, y) = (0.01 + 0.02 * i as f64, 0.065);
        let ends: Vec<k::Shape> = [x - 0.004, x + 0.004].iter().map(|&cx| k::make_cylinder(&z_frame(DVec3::new(cx, y, -0.001)), 0.002, 0.004, TAU).unwrap()).collect();
        let mid = k::make_box_corners(DVec3::new(x - 0.004, y - 0.002, -0.001), DVec3::new(x + 0.004, y + 0.002, 0.003)).unwrap();
        tools.push(k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&mid), &ends, &k::BooleanOptions { unify: true, ..Default::default() }).unwrap().shape);
    }
    for (name, object) in [("plate", &plate), ("face", &face)] {
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(object), &tools, &k::BooleanOptions::default()).expect("the cut");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{name}: {}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "{name}: valid");
        assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "{name}: edges");
        assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "{name}: faces");
        assert!((ours.area().unwrap() - occt.area().unwrap()).abs() <= 1e-12, "{name}: area");
    }
}

/// A sprocket's teeth cut by 26 copies of one tool, each the whole rim (a ring past the disc's edge) and a notch
/// below it: every tool's rim faces on all the others'. Taken by noshape's Boolean (it declined "a piece on two
/// solids"; the infento assembly's Circular pattern 4, OCCT 9 s), valid and as OCCT's.
#[test]
fn teeth_cut_by_copies_of_the_whole_rim_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let disc = k::make_cylinder(&z_frame(DVec3::ZERO), 0.03, 0.003, TAU).unwrap();
    let outer = k::make_cylinder(&z_frame(DVec3::new(0.0, 0.0, -0.001)), 0.034, 0.004, TAU).unwrap();
    let inner = k::make_cylinder(&z_frame(DVec3::new(0.0, 0.0, -0.001)), 0.028, 0.004, TAU).unwrap();
    let ring = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&outer), std::slice::from_ref(&inner), &k::BooleanOptions::default()).unwrap().shape;
    let notch = k::make_box_corners(DVec3::new(0.026, -0.0015, -0.001), DVec3::new(0.029, 0.0015, 0.003)).unwrap();
    let tool = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&ring), std::slice::from_ref(&notch), &k::BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    let tools = rotated(&tool, DVec3::ZERO, DVec3::Z, 26);
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&disc), &tools, &k::BooleanOptions::default()).expect("the cut");
        let path = k::last_boolean_path();
        k::set_rust_boolean(None);
        (r.shape, path)
    };
    let ((ours, path), (occt, _)) = (run(true), run(false));
    assert_eq!(path, "rust", "{}", k::last_rust_decline());
    assert!(ours.is_valid() && occt.is_valid(), "valid");
    assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "edges");
    assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "faces");
    assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-15, "volume");
    assert!((ours.area().unwrap() - occt.area().unwrap()).abs() <= 1e-12, "area");
}

/// Three copies of one tool in the same place (an extrude of overlaid copies of one sketch region: the infento
/// assembly's Extrude 42, five sprockets fused): cut as one tool, each copy's sub-shapes with the first's history.
#[test]
fn copies_of_a_tool_in_one_place_cut_as_one() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.03, 0.005)).unwrap();
    let pin = || k::make_cylinder(&z_frame(DVec3::new(0.02, 0.015, -0.001)), 0.004, 0.007, TAU).unwrap();
    let cut = |tools: &[k::Shape]| k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), tools, &k::BooleanOptions::default()).unwrap();
    let (one, three) = (cut(&[pin()]), cut(&[pin(), pin(), pin()]));
    assert_eq!(three.shape.count(k::ShapeType::Face), one.shape.count(k::ShapeType::Face));
    assert!((three.shape.volume().unwrap() - one.shape.volume().unwrap()).abs() <= 1e-15);
    let of = |r: &k::OpResult, arg: u32| {
        let mut v: Vec<String> = r.history.records.iter().filter(|h| h.arg == arg).map(|h| format!("{:?}{} {:?} {:?}{}", h.input_kind, h.input_index, h.relation, h.output_kind, h.output_index)).collect();
        v.sort();
        v
    };
    assert!(!of(&one, 1).is_empty());
    for arg in 1..4 {
        assert_eq!(of(&three, arg), of(&one, 1), "tool {arg}");
    }
}

/// A result's history records, each output by where it lies (a face by its centroid and area, an edge by its ends
/// and length, a vertex by its point: none by a curve's parameters), grouped by what they say.
fn placed_records(r: &k::OpResult) -> std::collections::BTreeMap<String, Vec<Vec<f64>>> {
    let mut out: std::collections::BTreeMap<String, Vec<Vec<f64>>> = Default::default();
    for h in &r.history.records {
        let x = r.shape.sub_shape(h.output_kind, h.output_index as usize).ok();
        let at = match (h.output_kind, &x) {
            (k::ShapeType::Face, Some(x)) => {
                let c = x.centroid().unwrap_or_default();
                vec![c.x, c.y, c.z, x.area().unwrap_or(0.0)]
            }
            (k::ShapeType::Edge, Some(x)) => {
                let i = x.edge_info().unwrap();
                vec![i.start.x, i.start.y, i.start.z, i.end.x, i.end.y, i.end.z, x.length().unwrap_or(0.0)]
            }
            (k::ShapeType::Vertex, Some(x)) => x.vertex_point().unwrap_or_default().to_array().to_vec(),
            _ => Vec::new(),
        };
        out.entry(format!("arg{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).or_default().push(at);
    }
    out
}

/// The B94.6 knurl's patterned cut is taken by noshape's Boolean alone, as recorded (a decline fails here instead of
/// running OCCT: 2afca924 made the grooves' faces on one surface coincident, read a point past a neighbour's patch as
/// on its edge and declined, and the knurl ran OCCT's path, 16 s → 138 s, unseen until vibe3's hourly times, 11-01).
#[test]
fn the_b94_knurl_is_cut_by_noshapes_boolean() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/patterns");
    let c = k::bool_corpus::load(&dir, "d14b48a8ddf91647").expect("the recorded knurl");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined the knurl: {why} ({e})"));
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
    assert!(r.shape.is_valid());
}

/// A fuse whose tools' edges end inside a face (12 slabs on a plate, recorded): noshape's Boolean takes it, the
/// edges in the result's faces as OCCT's builder leaves them (INTERNAL), its faces and edges as OCCT's.
#[test]
fn edges_ending_inside_a_face_stay_in_it() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "5fc0970a688d0fb9").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert_eq!((r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge)), (c.summary.faces, c.summary.edges));
    assert!(r.shape.is_valid());
    let inner = r.shape.sub_shapes(k::ShapeType::Face).iter().flat_map(|f| f.children()).flat_map(|w| w.children()).filter(|e| matches!(e.orientation(), k::Orientation::Internal)).count();
    assert!(inner > 0, "no INTERNAL edge");
}

/// Nine seats apart, a pattern's checked glue reaching into the part (bool-corpus 58c61d5ddca8047a, recorded): fused at
/// once by noshape's Boolean, as any pattern of fewer than 16 copies (lead 11-25), its faces stay split where the seats
/// reach in (65, the trimmed fuse's 56: a gate exception at the Boolean only); the feature's unify gives the recorded
/// 56 faces and the same volume.
#[test]
fn nine_seats_apart_fused_at_once_unify_to_the_recorded_faces() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "58c61d5ddca8047a").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let u = k::unify_same_domain(&r.shape).expect("unified").shape;
    assert!(u.is_valid());
    assert_eq!(u.count(k::ShapeType::Face), c.summary.faces);
    let v = u.volume().unwrap();
    assert!((v / c.summary.volume - 1.0).abs() < 1e-9, "{v} vs {}", c.summary.volume);
}

/// Arguments sharing sub-shapes (cf-box-dovetail-joint's Box Joint: a common of the part and a tool made from its
/// faces, recorded): noshape's Boolean takes it, keeping what they share and nothing else meets as it was and remaking
/// what the other argument's faces meet: OCCT's result and history (each shared vertex, edge and face Kept or Modified
/// as OCCT's).
#[test]
fn arguments_sharing_sub_shapes_keep_them_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "dc62e056b997b78b").expect("the recorded common");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert_eq!(k::bool_corpus::Summary::of(&r).differences(&c.summary), Vec::<String>::new());
}

/// A spur gear's tooth gaps cut from its blank (cf-spur-gear, recorded: 20 tools, a pattern's copies turned 1e-5 rad
/// off the blank's axis, their rims of the blank's radius): noshape's Boolean takes it, the rims on one axis within
/// the tolerance and the blank's circles on the tools' rims (were OCCT's ellipses 4.5 km long, declined, OCCT 1.4 s):
/// OCCT's result, its history's places within 2 µm of OCCT's run here.
#[test]
fn a_gears_tooth_gaps_turned_a_hair_off_its_axis_cut_its_rim() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "53c631d536b07bba").expect("the recorded cut");
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's cut");
    k::set_rust_boolean(None);
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let d = k::bool_corpus::Summary::of(&r).differences(&c.summary);
    assert!(d.iter().all(|x| x == "history differs"), "{d:?}");
    assert!(crate::brep_replay::same_records(&crate::brep_replay::records(&r), &crate::brep_replay::records(&o)), "history unlike OCCT's");
}

/// A row of seats fused onto a rod along the row (c2-impeller-loft's Extrude Bohrungssitz: seats on a flange, its
/// round along them), the first seat past the rod's end, the others crossing its top: each seat's section with the
/// rod its own (was the first's moved to it, none: the seats' walls whole, a non-manifold result, declined): OCCT's.
#[test]
fn a_row_of_seats_on_a_rod_past_the_first_cross_it() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let rod = k::make_cylinder(&k::Plane::new(DVec3::new(6.0, 39.2, -3.2) * mm, DVec3::X, DVec3::Y), 0.8 * mm, 76.4 * mm, TAU).unwrap();
    let seat = k::make_cylinder(&z_frame(DVec3::new(-19.0, 35.0, -5.0) * mm), 4.75 * mm, 5.0 * mm, TAU).unwrap();
    let seats: Vec<k::Shape> = (0..3).map(|i| k::transform(&seat, &k::Transform::Translate(DVec3::X * 50.0 * mm * i as f64), true).unwrap().shape).collect();
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&rod), &seats, &opts).expect("OCCT's fuse");
    k::set_rust_boolean(None);
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&rod), &seats, &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    for kind in [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex] {
        assert_eq!(r.shape.count(kind), o.shape.count(kind), "{kind:?}");
    }
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!(r.shape.is_valid() && (v - w).abs() <= 1e-7 * w, "valid {}, volume {v} against OCCT's {w}", r.shape.is_valid());
}

/// Three rings revolved whole (a recorded fuse of a revolve's regions), each two tori, the inner one the ring's hollow:
/// tori whose frames are left-handed (normals in where their faces aren't reversed) are told solid or void by where
/// their normal points; voids in a result of several solids noshape's Boolean leaves to OCCT: three solids (were six,
/// three inside out: the revolve failed).
#[test]
fn whole_torus_shells_in_left_handed_frames_are_voids_where_their_normals_point_in() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "2b68c8a5422a54b2").expect("the recorded fuse");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("fused");
    assert_eq!(r.shape.count(k::ShapeType::Solid), 3);
    assert!(!r.shape.has_inside_out_solid());
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "volume {v}");
}

/// Arguments sharing a corner where only faces on one plane of each meet it (a recorded fuse): OCCT keeps or remakes
/// such a shape as its rounding falls (here keeps; at the mirror image of another such corner it remakes). noshape's
/// Boolean takes it: OCCT's result, the shared shapes remade at their places (Modified where OCCT says Kept: lead 11-17).
#[test]
fn a_shared_corner_by_coplanar_faces_is_remade_in_place() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "4006f865627b319d").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let d = k::bool_corpus::Summary::of(&r).differences(&c.summary);
    assert!(d.iter().all(|x| x == "history differs"), "{d:?}");
    let args: Vec<&k::Shape> = c.objects.iter().chain(&c.tools).collect();
    let mut remade = 0;
    for h in r.history.records.iter().filter(|h| h.relation == k::Relation::Modified && h.input_kind == k::ShapeType::Vertex) {
        let shared = args.iter().filter(|a| a.sub_shapes(k::ShapeType::Vertex).contains(&args[h.arg as usize].sub_shape(k::ShapeType::Vertex, h.input_index as usize).unwrap())).count() > 1;
        let at = |s: &k::Shape, i: u32| s.sub_shape(k::ShapeType::Vertex, i as usize).unwrap().vertex_point().unwrap();
        assert!((at(args[h.arg as usize], h.input_index) - at(&r.shape, h.output_index)).length() < 1e-9, "a vertex moved");
        remade += shared as usize;
    }
    assert!(remade > 0, "no shared vertex remade");
}

/// A plane containing an extrusion's direction cuts it along rulings: noshape's own section, exact lines, as
/// Parasolid's (OCCT's marching bowed them: a user's window cut through an imported Mac mini's corner wall read 10.0012
/// mm for 10). A prism on a profile with a B-spline side, cut by a box whose side plane contains the prism's direction
/// and crosses that side: the cut's edge on it is a line, as tall as the prism.
#[test]
fn a_plane_along_an_extrusion_cuts_it_in_straight_lines() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec3::new(x, y, 0.0) * mm;
    let side = k::make_bspline(&[p(0.0, 0.0), p(5.0, 6.0), p(15.0, 6.0), p(20.0, 0.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let base = k::make_bspline(&[p(20.0, 0.0), p(0.0, 0.0)], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let face = k::make_face_from_wire(&k::make_wire(&[side, base]).unwrap(), true).unwrap();
    let prism = k::extrude(&face, DVec3::Z * 10.0 * mm).unwrap().shape;
    let cutter = k::make_box_corners(DVec3::new(8.0, -5.0, -1.0) * mm, DVec3::new(30.0, 10.0, 20.0) * mm).unwrap();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&prism), std::slice::from_ref(&cutter), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let ruling: Vec<k::Shape> = r
        .shape
        .edges()
        .into_iter()
        .filter(|e| e.edge_info().is_ok_and(|i| (i.start.x - 8.0 * mm).abs() < 1e-9 && (i.end.x - 8.0 * mm).abs() < 1e-9 && i.start.y > 1.0 * mm && (i.start.z - i.end.z).abs() > 5.0 * mm))
        .collect();
    assert_eq!(ruling.len(), 1, "the cut's edge on the B-spline side");
    let info = ruling[0].edge_info().unwrap();
    assert!(matches!(info.curve, k::Curve::Line { .. }), "{:?}", info.curve);
    assert!((info.length - 10.0 * mm).abs() <= 1e-12, "{} m", info.length);
}

/// A prism whose B-spline side crosses a cylinder along it twice 0.3 mm apart at a shallow angle (chamfer 26's profile
/// and tool, exact): a ruling at each crossing. OCCT's 2D intersector found both on Linux and only the end one on
/// macOS, so noshape's own section lost the other there (chamfer 26: 37 faces on macOS, 36 on Linux and in OCCT's).
#[test]
fn a_profile_crossing_a_cylinder_twice_close_by_is_cut_at_both() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |y: f64, z: f64| DVec3::new(0.0, y, z);
    let side = k::make_bspline(
        &[p(-0.004131576713407853, -0.0632092458037898), p(-0.0031165199699751916, -0.06175847678015433), p(-0.00051378915369193, -0.06143502173284563), p(7.536715972778328e-18, -0.043473091273635724), p(-0.0029075902162917825, -0.043015840360873574)],
        None,
        &[0.023242099894566604, 0.36784616245842827, 1.0232333714689639],
        &[4, 1, 4],
        3,
        false,
    )
    .unwrap();
    let line = |a: DVec3, b: DVec3| k::make_bspline(&[a, b], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let (a, b) = (p(-0.0029075902162917825, -0.043015840360873574), p(-0.004131576713407853, -0.0632092458037898));
    let (c, d) = (p(-0.010, a.z), p(-0.010, b.z));
    let face = k::make_face_from_wire(&k::make_wire(&[side, line(a, c), line(c, d), line(d, b)]).unwrap(), true).unwrap();
    let prism = k::extrude(&face, DVec3::NEG_X * 60.0 * mm).unwrap().shape;
    let r = 0.009473091273635603;
    let tool = k::make_cylinder(&k::Plane::new(DVec3::new(10.0 * mm, 1.691355389077387e-17, -0.03400000000000009), DVec3::NEG_X, DVec3::Z), r, 80.0 * mm, TAU).unwrap();
    k::set_rust_boolean_only(true);
    let res = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&prism), std::slice::from_ref(&tool), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let res = res.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let ruling_at = |y: f64, z: f64| {
        res.shape.edges().into_iter().any(|e| {
            e.edge_info().is_ok_and(|i| {
                matches!(i.curve, k::Curve::Line { .. }) && (i.start.x - i.end.x).abs() > 50.0 * mm && [i.start, i.end].iter().all(|q| (q.y - y).abs() < 1e-8 && (q.z - z).abs() < 1e-8)
            })
        })
    };
    assert!(ruling_at(-0.0029075902162917825, -0.043015840360873574), "the ruling at the profile's end");
    assert!(ruling_at(-0.0026103883314493, -0.043106334794563), "the ruling where the profile crosses the circle 0.3 mm before its end");
}

/// A sheet metal part's fuse of its flanges and bends (c2-sm-corner-break, 8 tools, recorded): a flange's face 20 um
/// off a tool's (the tolerance 1e-5, four times that the grey band) is apart from it, as OCCT's: noshape's Boolean
/// takes it (it declined), OCCT's result and history.
#[test]
fn a_face_just_past_the_tolerance_off_another_is_apart() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "773bcfdd61290a9f").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert_eq!(k::bool_corpus::Summary::of(&r).differences(&c.summary), Vec::<String>::new());
}

/// OCCT's own Boolean asks noshape for some sections (patch 0028's hook): a plane containing an extrusion's direction
/// gets the rulings, exact lines (an imported Mac mini's wall cut by a window's side: 10.0012 mm for 10 before); a plane
/// across one is OCCT's own (our curves there made it build broken gear cuts). A prism on a profile with a B-spline side,
/// sectioned by a box whose side contains the prism's direction: that edge a line, as tall as the prism.
#[test]
fn occts_section_along_an_extrusion_is_straight() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec3::new(x, y, 0.0) * mm;
    let side = k::make_bspline(&[p(0.0, 0.0), p(5.0, 6.0), p(15.0, 6.0), p(20.0, 0.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let base = k::make_bspline(&[p(20.0, 0.0), p(0.0, 0.0)], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let face = k::make_face_from_wire(&k::make_wire(&[side, base]).unwrap(), true).unwrap();
    let prism = k::extrude(&face, DVec3::Z * 10.0 * mm).unwrap().shape;
    let cutter = k::make_box_corners(DVec3::new(8.0, -5.0, -1.0) * mm, DVec3::new(30.0, 10.0, 20.0) * mm).unwrap();
    let r = k::section(&prism, &cutter).unwrap();
    let ruling: Vec<k::Shape> = r
        .shape
        .edges()
        .into_iter()
        .filter(|e| e.edge_info().is_ok_and(|i| (i.start.x - 8.0 * mm).abs() < 1e-9 && (i.end.x - 8.0 * mm).abs() < 1e-9 && i.start.y > 1.0 * mm && (i.start.z - i.end.z).abs() > 5.0 * mm))
        .collect();
    assert_eq!(ruling.len(), 1, "the section's edge on the B-spline side");
    let info = ruling[0].edge_info().unwrap();
    assert!(matches!(info.curve, k::Curve::Line { .. }), "{:?}", info.curve);
    assert!((info.length - 10.0 * mm).abs() <= 1e-12, "{} m", info.length);
}

/// A spur gear's cut of 9 tooth gaps (cf-spur-gear, recorded) by OCCT's own Boolean: its result as noshape's (the volume
/// recorded). With the hook answering a plane across the teeth's extrusions OCCT built 80 faces and 50 % more volume.
#[test]
fn occts_gear_cut_keeps_its_volume() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "2d4e1d455718dd9d").expect("the recorded cut");
    k::set_rust_boolean(Some(false));
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    k::set_rust_boolean(None);
    let r = r.expect("OCCT's cut");
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against {}", r.shape.is_valid(), c.summary.volume);
}

/// A sheet metal enclosure's fuse (qa4 S1: the flanges, bends and hem, recorded): noshape's Boolean's result valid and
/// OCCT's volume. A bend on a trimmed left-handed cylinder came out the other way round: invalid, 7 mm³ more
/// (RUST-SM-CUT-VOLUME).
#[test]
fn a_sheet_metal_enclosure_fuse_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "02215ef9a303de5c").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// An argument with an edge inside a face (INTERNAL, recorded cut): noshape's Boolean takes it (the edge kept inside the
/// face's piece it lies in, splitting nothing; here in a piece the cut removes), as OCCT's: faces, edges, vertices.
#[test]
fn an_input_edge_inside_a_face_stays_in_it() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "818552c996311f5e").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
    assert!(r.shape.is_valid());
    let internal = |s: &k::Shape| s.sub_shapes(k::ShapeType::Face).iter().flat_map(|f| f.children()).flat_map(|w| w.children()).any(|e| matches!(e.orientation(), k::Orientation::Internal));
    assert!(c.objects.iter().chain(&c.tools).any(internal), "no INTERNAL edge in the arguments");
}

/// A fuse whose plane-cylinder sections OCCT gives round the other way (its ellipses' axes against ours, recorded):
/// noshape's Boolean takes it on OCCT's curves, valid, OCCT's volume and counts.
#[test]
fn an_ellipse_round_the_other_way() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "1310d7e980382436").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// An imported pin whose cylinder's seam is a straight B-spline (c2-wire-clip-imported's Boolean 2: the pin fused
/// with the clip it sits in, recorded): the seam's points map to either side of the cylinder's angle range, one
/// curve each side, as OCCT's. noshape's Boolean takes it, valid, OCCT's faces and volume (to 1e-6: the two
/// results' differences are empty both ways, their volume integrals 1.5e-7 apart).
#[test]
fn a_cylinder_seamed_by_a_b_spline() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "8a96c79ddef0cbf5").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// Two identical imported clips 2.5 um apart, each fused in with the rest (c2-wire-clip-imported's and c2-gamma-imported's
/// Boolean 2, recorded): one clip's round leaves its flat along the other's flush flat, within the tolerances for its
/// first 40 um (its arc's part up to the other's edge, on that flat, as OCCT's common block), and a pin's strip dips
/// 9 nm into a floor (its side from the faces holding it). noshape's Boolean takes it, valid, its volume to 1e-8.
/// Live fills the four walled-in 5 um slits between the two bodies' flats (60.7424 mm², captured 11-27), and keeps
/// the 50 um strip by the round open: OCCT's volume and these four, OCCT's faces and edges and each fill's four sides,
/// its four edges across the gap collapsed (live's one vertex at each step a fill's end leaves at a wall), less the two
/// 5 um crescents where two holes meet off-centre (live's one circle there).
#[test]
fn clips_a_few_micrometres_apart() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "678f4bf258e12c94").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    let filled = c.summary.volume + 60.7424e-6 * 5e-6;
    assert!(r.shape.is_valid() && (v - filled).abs() <= 1e-8 * c.summary.volume, "valid {}, volume {v} against {filled} (OCCT's {} and the slits)", r.shape.is_valid(), c.summary.volume);
    assert_eq!((r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge)), (c.summary.faces + 14, c.summary.edges + 26));
}

/// Three made-up wall slabs at a tube's elbow (a half tube, one 1 mm shorter on it with 47 um tolerant edges, a leaning
/// ring): the ring's corner splits the tolerant edge 18 um off it, and the precise one along the same line too (whole,
/// they were two edges leaving a vertex in one direction). The shorter slab lies in the longer: the body is the other
/// two's fuse, 210.0340 mm³ (OCCT's of the three is invalid or without the ring).
#[test]
fn a_tolerant_edges_split_splits_the_precise_edge_along_it() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "bb40c744b6b571b8").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap() * 1e9;
    assert!(r.shape.is_valid() && (v - 210.0340).abs() < 0.01, "valid {}, volume {v} mm³", r.shape.is_valid());
    assert_eq!(r.shape.solids().len(), 1);
}

/// A quarter tube cut by a made-up wedge swept about its axis: one rail of the wedge's ruled sides lies in the plane of
/// the tube's flat side, so each meets that plane along one straight ruling (OCCT finds no curve there and leaves the
/// tube whole). 6 mm of the tube's wall between the wedge's first side and that plane goes: 32.5000 of 172.7876 mm³.
#[test]
fn a_wedge_whose_ruling_lies_in_a_flat_side() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "wedge-about-a-tube").expect("the tube and the wedge");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap() * 1e9;
    assert!(r.shape.is_valid() && (v - 140.2876).abs() < 1e-3, "valid {}, volume {v} mm³", r.shape.is_valid());
}

/// The B94.6 knurl's cut through noshape's Boolean (its grooves' end caps share the cylinder's end planes and each
/// other's: a piece on the object and a tool, or on two tools, taken), as OCCT's: faces, edges, vertices, validity,
/// every history record (each output where OCCT's is, within 2 µm; an edge's ends within 20 µm, below), the volume
/// to 1e-7 (OCCT computes each groove's sections apart, ours turns one period's: OCCT's edges lie on ours within
/// 2e-8 m, their curves parameterized otherwise). OCCT unscaled (NOSHAPE_BOOL_NO_SCALE): op_boolean's scaled path
/// for 64+ tools makes the vertices it keeps anew, its history then saying Modified (the cylinder's seam vertex).
#[test]
#[ignore = "T2: the knurl's cut both ways (minutes)"]
fn the_b94_knurl_by_noshapes_boolean() {
    if !alone("bool_patterns::the_b94_knurl_by_noshapes_boolean", &[("NOSHAPE_BOOLEAN_MEMORY_MB", "16000")]) {
        return;
    }
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/patterns");
    let c = k::bool_corpus::load(&dir, "d14b48a8ddf91647").expect("the recorded knurl");
    let ours = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    assert_eq!(k::last_boolean_path(), "rust", "declined: {}", k::last_rust_decline());
    k::set_rust_boolean(Some(false));
    // SAFETY: this process runs only this test (`alone`).
    unsafe { std::env::set_var("NOSHAPE_BOOL_NO_SCALE", "1") };
    let occt = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    // SAFETY: this process runs only this test (`alone`).
    unsafe { std::env::remove_var("NOSHAPE_BOOL_NO_SCALE") };
    k::set_rust_boolean(None);
    let occt = occt.unwrap();
    for kind in [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex] {
        assert_eq!(ours.shape.count(kind), occt.shape.count(kind), "{kind:?}");
    }
    assert!(ours.shape.is_valid() && occt.shape.is_valid());
    let (v, w) = (ours.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-7 * w, "volume {v} against OCCT's {w}");
    let (a, b) = (placed_records(&ours), placed_records(&occt));
    let mut differ = Vec::new();
    for key in a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>() {
        let (xs, ys) = (a.get(key).cloned().unwrap_or_default(), b.get(key).cloned().unwrap_or_default());
        let mut used = vec![false; ys.len()];
        for x in &xs {
            // (An edge's ends within 20 µm: where the two families of grooves cross on the pattern's mirror planes
            // their curves meet nearly tangent, and OCCT's crossing lies 11 µm along them from ours (ours on the
            // plane, OCCT's 2e-9 m off it); its length, and everything else, within 2 µm.)
            let close = |y: &[f64]| x.iter().zip(y).enumerate().all(|(i, (p, q))| (p - q).abs() <= if x.len() == 7 && i < 6 { 2e-5 } else { 2e-6 });
            // (Its ends either way round.)
            let near = |y: &Vec<f64>| y.len() == x.len() && (close(y) || (y.len() == 7 && close(&[&y[3..6], &y[0..3], &y[6..]].concat())));
            match (0..ys.len()).find(|&j| !used[j] && near(&ys[j])) {
                Some(j) => used[j] = true,
                None => differ.push(format!("ours only: {key} {x:?}")),
            }
        }
        differ.extend((0..ys.len()).filter(|&j| !used[j]).map(|j| format!("OCCT's only: {key} {:?}", ys[j])));
    }
    assert!(differ.is_empty(), "{} records differ:\n{}", differ.len(), differ[..differ.len().min(40)].join("\n"));
}

/// Tools that are rigid copies are found from their geometry (noshape_brep::pattern): a circle of holes is one
/// family turning by 15°; the B94.6 knurl's 148 grooves two families of 74 (the pattern and its mirror), each
/// turning by 360° / 74 about the cylinder's axis.
#[test]
fn copies_among_patterned_tools() {
    use noshape_brep::pattern::families;
    let hole = k::make_cylinder(&z_frame(DVec3::new(0.035, 0.0, -0.001)), 0.003, 0.012, TAU).unwrap();
    let holes: Vec<_> = rotated(&hole, DVec3::ZERO, DVec3::Z, 24).iter().map(|t| k::brep_body(t).unwrap()).collect();
    let fams = families(&holes.iter().collect::<Vec<_>>(), 1e-7);
    assert_eq!(fams.len(), 1);
    let (_, axis, angle) = fams[0][1].1.rotation().expect("a rotation");
    assert!(axis.cross(DVec3::Z).length() < 1e-9 && (angle - TAU / 24.0).abs() < 1e-9, "{axis} {angle}");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/patterns");
    let c = k::bool_corpus::load(&dir, "d14b48a8ddf91647").expect("the recorded knurl");
    let grooves: Vec<_> = c.tools.iter().map(|t| k::brep_body(t).unwrap()).collect();
    let fams = families(&grooves.iter().collect::<Vec<_>>(), 1e-7);
    assert_eq!(fams.iter().map(|f| f.len()).collect::<Vec<_>>(), [74, 74]);
    for f in &fams {
        let (_, axis, angle) = f[1].1.rotation().expect("a rotation");
        assert!(axis.cross(DVec3::Z).length() < 1e-9, "{axis}");
        let turns = angle / (TAU / 74.0);
        assert!((turns - turns.round()).abs() < 1e-6, "{angle}");
    }
}

/// qa MIRROR-HANG-402 (live request 1629): a Part mirror (across Top), Add with Merge with all, over 11 overlapping
/// copies of a 38-face free-form fuzz part: live one solid of 243267.537 mm³ in ~2 s. OCCT's one fuse of all 12 ran
/// ~220 s and failed (BOPAlgo_AlertBuilderFailed); fused two at a time in a balanced tree it is live's solid. The
/// STEP's parts in its order: its 38-face body shifted along x (exact copies) and its 3-face body.
#[test]
#[ignore = "T2: ~30 s"]
fn overlapping_free_form_parts_merge_like_onshape() {
    let _ = k::set_working_scale(1000.0);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/mirror/hang402-parts.brep");
    let bodies = k::read_brep(&path).unwrap().solids();
    let parts: Vec<k::Shape> = [Some(18.0), Some(16.0), Some(14.0), Some(12.0), Some(10.0), None, Some(32.0), Some(24.0), Some(16.0), Some(8.0), Some(0.0)]
        .into_iter()
        .map(|dx| match dx {
            Some(dx) => bodies[0].translated(DVec3::new(dx * 1e-3, 0.0, 0.0)).unwrap(),
            None => bodies[1].clone(),
        })
        .collect();
    assert_eq!(parts.len(), 11);
    let pick = parts.iter().position(|p| (p.bounding_box(false).unwrap().min.x + 0.052).abs() < 5e-4).unwrap();
    let mirrored = parts[pick].transformed(&k::Transform::Mirror(k::Plane::from_normal(DVec3::ZERO, DVec3::Z))).unwrap();
    let t0 = std::time::Instant::now();
    let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&mirrored), &parts, &k::BooleanOptions::default()).unwrap();
    let v = k::volume_properties(&r.shape).unwrap().mass * 1e9;
    eprintln!("{:?} ({}): {v:.6} mm³, {} solids, {} faces", t0.elapsed(), k::last_boolean_path(), r.shape.count(k::ShapeType::Solid), r.shape.count(k::ShapeType::Face));
    assert_eq!(r.shape.count(k::ShapeType::Solid), 1);
    assert!((v - 243267.537419).abs() < 0.01, "{v}");
    // Live: 15 faces once the regen's unify merges them.
    let u = k::unify_same_domain(&r.shape).unwrap().shape;
    assert_eq!(u.count(k::ShapeType::Face), 15);
}

/// A cut by 24 grooves crossing in pairs whose floors lie on one plane facing one way (recorded): noshape's Boolean
/// keeps one of the coinciding floor pieces, as OCCT's same-domain faces (it dropped both: a non-manifold result),
/// valid, OCCT's volume and counts.
#[test]
fn crossing_grooves_with_one_floor() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "50004ac95f2ebada").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// noshape's Boolean alone on a recorded case: valid, OCCT's volume and counts.
fn as_recorded(name: &str) {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// noshape's Boolean alone on a recorded knurl: valid, OCCT's counts, its volume within `rel` (OCCT's sections are
/// approximations).
fn knurl_as_recorded(name: &str, rel: f64) {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= rel * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// The Ø25 × 24 CP12 45° / 30° knurl (recorded, 74 grooves): two split points of a section a micrometre apart across
/// it, both within its reach, are one vertex (an 11 nm piece of it joined them: a wire crossing itself, an invalid
/// result past the 2000 faces the build checks).
#[test]
#[ignore = "T2: a 74-groove knurl, its 2592 faces checked"]
fn a_25_by_24_knurl() {
    knurl_as_recorded("3c8b721535de27b6", 1e-8);
}

/// The Ø25 × 25 CP20 45° / 45° knurl (recorded, 124 grooves): section pieces made straight between their vertices
/// get their curves on the faces by projection (the section's curves, by its own parameters, were put on the line's:
/// cylinder pieces open on the cylinder, the result invalid and 0.6 % of its volume off).
#[test]
#[ignore = "T2: a 124-groove knurl, its 12464 faces checked"]
fn a_25_by_25_knurl() {
    knurl_as_recorded("ae71f76b6e894374", 1e-6);
}

/// A cut leaving two lumps that touch along a line (asm-infento-subs' Extrude 13, recorded: a wheel house's sides cut
/// by two tools whose arcs are tangent to its step's plane there; live makes them two parts): noshape's Boolean pairs
/// the four faces at that edge across the material and takes it, two solids sharing the edge, OCCT's counts and volume.
#[test]
fn lumps_touching_along_a_line_are_two_solids() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "c8039d7caebe0624").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.solids().len(), 2);
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// A revolved cavity touching a plate's top face along a circle (c2-housing-draft's Rotieren 1, recorded; live 2342: the
/// circle is a zero-thickness edge between the top face and the torus-like walls, ribs cutting it into four arcs):
/// noshape's Boolean takes the cut, valid, with live's volume (to its accuracy); the document's merges after it give
/// live's Part 1, 36/79/44 (the parity suite).
#[test]
fn a_cavity_touching_a_face_along_a_circle_cut_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "39bba82f912dcab3").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let v = r.shape.volume().unwrap() * 1e9;
    assert!((v - 1294.124).abs() < 0.01, "volume {v} mm3, live 1294.124");
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
}

/// A tyre's treads cut by 32 tools (asm-infento-subs' Boolean 2, recorded): each tool's flat face meets its arc
/// tangentially along a knife edge, which pierces the tyre's side torus; OCCT breaks the torus's section with the arc
/// 42 um before that edge, and the flat's section, within the tolerance of it there, was split at that break and
/// merged with it: one curve on three faces (OCCT's own result has an edge on three faces there; live's is manifold).
/// noshape's Boolean takes the cut, valid and manifold, OCCT's volume (to its area times 1e-7).
#[test]
fn a_tyres_treads_cut_at_a_tangent_knife_edge() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "38ca533e88b7e299").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let shared = r.shape.edge_faces().unwrap().into_iter().map(|mut fs| {
        fs.sort_unstable();
        fs.dedup();
        fs.len()
    });
    assert_eq!(shared.max(), Some(2), "an edge on more than two faces");
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// A snap hook's body and its Fillet 5 tools (recorded, cf-snap-hook): faces of revolution whose profiles are circles
/// (OCCT keeps them revolutions, not tori) against tori and each other on their axes, whose sections OCCT marched in
/// 35-38 B-spline pieces a pair (our Boolean 57-69 ms, now 21-23): noshape's are the circles where the profiles cross,
/// exact; the fuse as OCCT's (its counts, its volume to its area times 1e-7).
#[test]
fn a_face_of_revolution_and_tori_on_its_axis_meet_in_circles() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "45eceb506fe3caa0").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// A shaft's cuts by spline cutters whose rims touch it at their corners (cf-straight-spline, 8 and 12 cutters,
/// recorded): OCCT's sections there in pieces up to 16 um long beside each corner, a vertex on the cutter's edge at
/// each or a decline; ours, every cutter's corner one vertex, faces, edges and volume as OCCT's.
#[test]
fn cutters_whose_rims_touch_a_shaft_at_their_corners_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for name in ["71dac1decbc5653c", "f901b748bdc19fac", "1abdab7d91d58819"] {
        let c = k::bool_corpus::load(&dir, name).expect("a case");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})"));
        assert!(r.shape.is_valid(), "{name}");
        let counts = [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| r.shape.count(t));
        assert_eq!(counts, [c.summary.faces, c.summary.edges, c.summary.vertices], "{name}");
        let v = r.shape.volume().unwrap();
        assert!((v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "{name}: volume {v} against OCCT's {}", c.summary.volume);
    }
}

/// A document's cuts by a pattern of cutters (cf-straight-spline, recorded): noshape's Boolean declines the first late
/// (a seam off its line, found after OCCT's sections), so in the same feature the next cut goes straight to OCCT's;
/// OCCT's results both. Another feature tries noshape's again, whatever an earlier one had declined.
#[test]
fn a_late_decline_sends_the_like_straight_to_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let (a, b) = (k::bool_corpus::load(&dir, "951b506a4120e56c").expect("a case"), k::bool_corpus::load(&dir, "b47c832e5fd5a8e0").expect("a case"));
    let run = |c: &k::bool_corpus::Case| {
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the cut");
        let v = r.shape.volume().unwrap();
        assert!((v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "volume {v} against OCCT's {}", c.summary.volume);
        (k::last_boolean_path(), k::last_rust_decline())
    };
    k::DeclineScope::default().run(|| {
        assert_eq!(run(&a).1, "a seam off a ruling");
        assert_eq!(run(&b).1, "not tried (an earlier path took it)");
    });
    k::DeclineScope::default().run(|| assert_eq!(run(&b).1, "a seam off a ruling"));
}

/// Parity documents' fuses of flat sheets whose tools share edges (recorded): OCCT's route grouped the tools as apart
/// (their meshes' check misses flat faces sharing an edge) and left them as they were against each other, 47 edges
/// after merging faces where noshape's Boolean, one fuse of them all, gave 16. Now not grouped: either noshape's result
/// is OCCT's or it declines.
#[test]
fn sheet_fuses_with_touching_tools_as_occts_or_declined() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for name in ["ac1b1ab0f9cd1895", "342606d0dfa32eef"] {
        let c = k::bool_corpus::load(&dir, name).expect("a case");
        k::set_rust_boolean(Some(false));
        let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's fuse");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let path = k::last_boolean_path();
        k::set_rust_boolean_only(false);
        k::set_rust_boolean(None);
        if path != "rust" {
            continue;
        }
        let r = r.expect("noshape's fuse");
        let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
        assert_eq!(counts(&r.shape), counts(&o.shape), "{name}: noshape's fuse took it, unlike OCCT's");
        assert_eq!(k::bool_corpus::Summary::of(&r).history, k::bool_corpus::Summary::of(&o).history, "{name}: history unlike OCCT's");
    }
}

/// cf-straight-spline's first cut by a pattern of 8 spline cutters (recorded): noshape's Boolean takes it (it declined
/// as invalid: an edge's range a rounding past its curve on a face), OCCT's volume.
#[test]
fn a_straight_spline_cut_taken() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "171341672da7c4f9").expect("a case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the cut");
    assert_eq!(k::last_boolean_path(), "rust", "declined: {}", k::last_rust_decline());
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "volume {v} against OCCT's {}", c.summary.volume);
}

/// cf-planetary-gears' cut of a gear's 42 tooth gaps (recorded, one tool of 254 faces): OCCT's result, and no slower
/// than twice OCCT's time here (the point deep inside the gear's face took 35 distances to each of its 294 curves per
/// probe curve: 7 s a face, 12.8 s against OCCT's 0.5 s).
#[test]
#[ignore = "T2: timed against OCCT"]
fn a_gears_tooth_gaps_cut_as_fast_as_occts() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "8420b23460cb82ee").expect("the recorded case");
    let timed = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let t = std::time::Instant::now();
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let (ms, path) = (t.elapsed().as_secs_f64() * 1e3, k::last_boolean_path());
        k::set_rust_boolean(None);
        (r.expect("the cut"), ms, path)
    };
    let _ = timed(true);
    let (ours, ms, path) = timed(true);
    let (_, occt_ms, _) = timed(false);
    assert_eq!(path, "rust");
    let v = ours.shape.volume().unwrap();
    assert!(ours.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "volume {v} against OCCT's {}", c.summary.volume);
    assert_eq!(ours.shape.count(k::ShapeType::Face), c.summary.faces);
    assert!(ms <= 2.0 * occt_ms, "{ms:.0} ms, OCCT {occt_ms:.0} ms");
}

/// c2-config-parts-screws' Sweep 1 cut (recorded): a screw's thread by its helical sweep, the shank's cylinder along a
/// 0.4 mm wide B-spline flat's edge; OCCT's sections there are 0.6 and 4 mm loose and brought onto both faces point
/// by point. Ours, live's volume (8.5195e-8 m3; OCCT's own cut 8.648e-8, 30 faces), and no slower than OCCT's: each
/// point's step past the flat's edge is stopped on it (OCCT's projection searched the whole flat each time: 3.5 s).
/// OCCT's cut may be refused ("a face of the result came out inside out"): only its time counts here.
#[test]
#[ignore = "T2: timed against OCCT"]
fn a_screws_thread_cut_as_fast_as_occts() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "b95e3b8868eedcd0").expect("the recorded case");
    let timed = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let t = std::time::Instant::now();
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let (ms, path) = (t.elapsed().as_secs_f64() * 1e3, k::last_boolean_path());
        k::set_rust_boolean(None);
        (r, ms, path)
    };
    let _ = timed(true);
    let (ours, ms, path) = timed(true);
    let ours = ours.expect("our cut");
    let (_, occt_ms, _) = timed(false);
    assert_eq!(path, "rust");
    let v = ours.shape.volume().unwrap();
    assert!(ours.shape.is_valid() && (v - 8.5195e-8).abs() <= 1e-4 * 8.5195e-8, "volume {v}");
    assert_eq!(ours.shape.count(k::ShapeType::Face), c.summary.faces);
    assert!(ms <= occt_ms, "{ms:.0} ms, OCCT {occt_ms:.0} ms");
}

/// The Ø25 × 10 CP30 45° / 30° knurl (recorded, 186 grooves): where the cylinder's sections with two grooves' flanks
/// cross (exactly), the flanks' own section, 99 times slower at its end, passes 40 nm off, 17 um before its end; its
/// foot there (the end the nearest sample, Newton's step out of the range) read as its end, 3.8 um off, so it wasn't
/// split there and a flank's strip outside the cylinder joined its piece inside ("a non-manifold result").
#[test]
#[ignore = "T2: a 186-groove knurl, its 17762 faces"]
fn a_25_by_10_knurl_at_30_tpi() {
    knurl_as_recorded("cdf1714d75779e72", 1e-7);
}

/// Ten crossing grooves of the Ø25 × 25 CP20 and four of the Ø25 × 10 CP30 knurl, both once left to OCCT (minutes for our
/// seconds; the second's four grooves not cut at all): the first's three sections through one point are split there on
/// all three faces, the second's cylinder 3.3 um inside the grooves' ridges is not on them.
#[test]
fn a_few_grooves_of_the_25_mm_knurls_are_cut_by_noshapes_boolean() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let near = |t: &k::Shape| {
        let m = t.centroid().unwrap();
        m.y.atan2(m.x).to_degrees().abs() < 5.0
    };
    for (name, few, volume, faces) in [("ae71f76b6e894374", None, 1.22343182255743e-5, 47), ("cdf1714d75779e72", Some(near), 4.906694845404778e-6, 34)] {
        let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
        let tools: Vec<k::Shape> = match few {
            Some(near) => c.tools.iter().filter(|t| near(t)).cloned().collect(),
            None => [&c.tools[..2], &c.tools[c.tools.len() / 2 + 16..][..8]].concat(),
        };
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})"));
        let v = r.shape.volume().unwrap();
        assert!(r.shape.is_valid() && (v - volume).abs() <= 1e-7 * volume, "{name}: valid {}, volume {v:.15e}", r.shape.is_valid());
        assert_eq!(r.shape.count(k::ShapeType::Face), faces, "{name}");
    }
}

/// The Ø25 × 71 CP12 45° / 30° knurl (recorded, 74 grooves): two mirrored grooves' flanks meet in a 32 um curve at the
/// cylinder's end (from their bottom edges' crossing to their ridges') beside the long one OCCT's section gives; it
/// is asked again from between their edges' crossings no curve ends at.
#[test]
#[ignore = "T2: a 74-groove knurl, its 7254 faces"]
fn a_25_by_71_knurl() {
    knurl_as_recorded("5c6ea633a4c1e420", 1e-7);
}

/// The Ø10 × 71 CP12 80° / 30° knurl (recorded, 30 grooves): a ray from a tooth's top crosses a groove's flank at the
/// corner of a patch an eighth of the flank long, which Newton's steps from the patch's middle leave for the
/// surface's continuation (the tooth's top read as inside the groove).
#[test]
#[ignore = "T2: a 30-groove knurl, 13 s"]
fn a_10_by_71_knurl() {
    knurl_as_recorded("613d362cd8436f28", 1e-7);
}

/// cf-spur-gear's cut of 20 tooth gaps from the blank (recorded): each gap's B-spline face lies on the blank's
/// cylinder, which its seam splits where the face isn't; those coincident pieces, all dropped, need no partners (it
/// declined "coincident pieces differ": OCCT's 4.2 s instead of 0.25 s).
#[test]
fn a_gear_blanks_seam_under_a_tooth_gaps_face() {
    as_recorded("9bcf777667a133d5");
}

/// prize-wheel-tim's Revolve 1 (recorded: a Ø9.8 sphere knob fused onto the wheel's top): OCCT's result. A ray's
/// crossing with the sphere came out at u 3e-5 below 0, outside its face until taken a whole turn over; the sliver of
/// the wheel's side under the sphere's section was kept ("a non-manifold result" after ~90 ms, then OCCT's 15 ms).
#[test]
fn a_sphere_knob_fused_onto_a_wheel_as_occt() {
    as_recorded("b2a1c0a5aff95e9f");
}

/// A box's common with a sphere about one of its corners (recorded, bool-corpus): the sphere's octant, as OCCT's. The
/// three arcs meet at the sphere's pole: its degenerate edge in pieces between their angles, as a cone's apex ("a
/// non-manifold result": the sphere's face wasn't split).
#[test]
fn a_spheres_octant_through_its_pole_as_occt() {
    as_recorded("cdd336b4ea3c7cca");
}

/// A Shell's fuse of its slabs (recorded, seed 3000-3029 fuzz): a slab's side meets a cylinder along two rulings that
/// the other slabs' faces cut in four. Each piece was a line through its own ends (2e-7 off the ruling, turned up to
/// 1e-5 rad from the next), so the model's unify left each ruling in four; one line for the row, as OCCT's: unified,
/// OCCT's 11 faces and 24 edges.
#[test]
fn a_rulings_pieces_unify_into_one_edge_as_occt() {
    as_recorded("2ea446eed7c25a01");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "2ea446eed7c25a01").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    k::set_rust_boolean_only(false);
    let u = k::unify_same_domain(&r.expect("noshape's Boolean").shape).expect("unified").shape;
    assert_eq!([u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)], [11, 24]);
}

/// A Ø6 hole cut down the axis of a plate's R4 corner round, through the corner ball's pole (asm's isaac-ball Fastened 43,
/// recorded): OCCT's section of the hole's wall and one bottom round is empty, and OCCT's result keeps pieces inside the
/// hole (an edge of four faces, the whole π r² h removed). Ours: the section found over the surfaces, the exact volume
/// (the rounded corner's material inside r 3, integrated: 302.234 mm³), no edge bounding more than two faces.
#[test]
fn a_hole_down_a_corner_rounds_axis_through_its_ball() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "0ea218c03ac1f745").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let removed = c.objects[0].volume().unwrap() - r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (removed - 302.234e-9).abs() <= 1e-3 * 1e-9, "valid {}, removed {} mm³", r.shape.is_valid(), removed * 1e9);
    let most = r.shape.edge_faces().unwrap().into_iter().map(|mut f| { f.sort_unstable(); f.dedup(); f.len() }).max();
    assert_eq!((r.shape.count(k::ShapeType::Face), most), (11, Some(2)));
}

/// prize-wheel-tim's fuse of three tools with flats at x ±1.2 mm into the hub under its sphere knob (recorded): OCCT's
/// result. The sphere's sections by the flats lie outside the sphere's face: the two faces' parts of a section were
/// apart, and an edge was made backwards between their ends (a 0.2 mm arc splitting a flat; "no point inside a face
/// piece" after ~17 ms, then OCCT's).
#[test]
fn tools_under_a_sphere_knob_fused_as_occt() {
    as_recorded("1b25a77bc927a450");
}

/// cf-fix-pcb's fuse of imported boards (recorded, five of its 51 tools: two of them the same board): their flat faces
/// are B-spline surfaces, read as the planes they are, so the boards' faces lying on each other are found as planes'
/// (one face's piece on the other's was "a piece's point on another solid's face"; OCCT's tree of fuses, 4.3 s).
#[test]
fn boards_with_b_spline_faces_fused_as_occt() {
    as_recorded("042819da42a6ddf5");
}

/// cf-spur-gear's Boolean 1 (recorded: a 186-face gear fused with one tool): OCCT's result. A flank face's angles run
/// over its cylinder's seam angle (3.4 .. 9.1) in the input already; its piece kept them and was declined as across
/// the seam ("a piece across its surface's seam angle" after the whole Boolean, then OCCT's 0.45 s).
#[test]
fn a_gear_fused_as_occt() {
    as_recorded("cef7972794e2ae06");
}

/// cf-fix-pcb's glued fuse of embossed letters onto the board: one letter's trim by the board (recorded: an e-like
/// glyph standing on the board's top face): OCCT's result. A ray from the board's piece under the letter's counter
/// crossed the counter's wall, a 3 mm extruded face over u 0 .. 1, where Newton's steps stall at rounding (3e-14 in u)
/// without counting as converged: the crossing unseen, the piece taken as inside the letter ("a non-manifold result").
#[test]
fn a_letter_on_a_board_cut_as_occt() {
    as_recorded("63881743af8b072f");
}

/// motor-mount-jack's Extrude 3 (recorded: a boss fused onto the tube with four elliptic slots through it): OCCT's
/// result. Each slot is a hole in the tube's cylinders: the region bounded by its loop alone is outside the face, no
/// point deep inside it sought (86 ms against OCCT's 31 before, with the slot walls' ray patches).
#[test]
fn a_tube_with_slots_fused_as_occt() {
    as_recorded("e104843a9d579bfb");
}

/// A common keeping a piece of an argument's half circle from its start (recorded): the piece's range from the
/// edge's own start (its angle a rounding below it went a turn on: "an edge outside its face's range").
#[test]
fn a_piece_of_an_arc_from_its_start() {
    as_recorded("2e30111c66d9ea88");
}

/// A common through a fillet's torus whose closed edge (a whole circle) is cut in two (recorded): each half's ends on
/// the torus at their own ends of the circle's curve there (both halves were mapped onto one: "two edges leave a
/// vertex in one direction").
#[test]
fn halves_of_a_closed_edge_on_a_torus() {
    as_recorded("9f434299c9a0048f");
}

/// A block one side of which has a 0.1 mm loop in it, so that its top's outline crosses itself, a corner cut off away
/// from the loop: the top keeps the fault it was given, as OCCT's does, and that isn't taken for the Boolean's.
#[test]
fn an_outline_that_already_crosses_itself_is_cut() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "outline-crosses-itself").expect("the case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let count = [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| r.shape.count(t));
    assert_eq!(count, [9, 21, 14]);
    let cut = c.objects[0].volume().unwrap() - r.shape.volume().unwrap();
    assert!((cut - 75e-9).abs() < 1e-10, "{cut}");
}

/// noshape's Boolean alone on a recorded case, its result valid and against OCCT's on the same inputs now: the same
/// counts, its volume within `rel`.
fn valid_as_occt(name: &str, rel: f64) -> k::Shape {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
    // (A Shell's slab Boolean as Shell runs it, tolerant slabs too.)
    k::set_boolean_slab(c.path.starts_with("direct"));
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    k::set_boolean_slab(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    // (A fuzz part's volume can be negative: a solid turned inside out, both alike.)
    assert!((v - w).abs() <= rel * w.abs(), "volume {v} against OCCT's {w}");
    r.shape
}

/// A valve body's conical seat cut in two by a tool (c2-valve-config, recorded): merging faces after ours leaves the
/// two cone pieces one face as after OCCT's (its unify depends on the faces' order; the cone's pieces are tried in
/// others, as a cylinder's), 37 faces.
#[test]
fn a_cone_cut_in_two_merges_as_after_occts() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "378e9493f981dca8").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    let merged = |s: &k::Shape| {
        let u = k::unify_same_domain(s).expect("merged").shape;
        (u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge))
    };
    assert_eq!(merged(&r.shape), merged(&o.shape));
    assert_eq!(merged(&r.shape).0, 37);
}

/// Two knurl grooves of opposite hands crossing 44 µm above the cylinder's end face, where both tools' caps lie (the
/// user's Ø25 × 25 B94.6 knurl at 45° / 45°, its tools 28 and 61; recorded): their flanks meet in 94 µm curves from
/// the ridges' crossing to the bottom edges', which OCCT's face/face misses; asked again from between where the
/// faces' edges cross, they are found (none: "a non-manifold result"). OCCT's cut of the two removes nothing here,
/// so the result is against each groove's own cut: the two remove their volumes but for where they cross.
#[test]
fn grooves_crossing_just_above_the_end() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "cd1c58431ab4a62c").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    let one: Vec<f64> = c.tools.iter().map(|t| k::boolean(c.op, &c.objects, std::slice::from_ref(t), &c.opts).expect("one groove's cut").shape.volume().unwrap()).collect();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v0 = c.objects[0].volume().unwrap();
    let want = v0 - one.iter().map(|v| v0 - v).sum::<f64>();
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid());
    // (Where they cross: a sliver of ~1e-4 mm³.)
    assert!(v >= want && v - want <= 1e-3 * 1e-9, "volume {v}, the two grooves' own {want}");
    // (The cylinder's two pieces sharing an edge one face: USD's merge, its pieces on the merged cylinder itself.)
    assert_eq!(r.shape.count(k::ShapeType::Face), 8);
}

/// Two grooves of the Ø25 × 34 knurl at 45° / 45° (its tools 30 and 51; recorded) crossing 37 µm above the end face,
/// mirror images there: their flanks' sections from the bottom edges' crossing to the end plane are 70 µm from the
/// ones at the crossing height, and were taken for one place (merged within ten chords' reach) and not asked for
/// ("a non-manifold result"). OCCT's cut of the two leaves 29 mm³ here; against each groove's own cut and their
/// overlap in the cylinder by OCCT ((object ∩ one) ∩ the other: 0.088501 mm³).
#[test]
fn grooves_crossing_37_um_above_the_end() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "ddaa5365e6d5f85e").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    // (Each groove's cut unmerged: its cylinder's merged face is nanometres off in its p-curves, 1.4e-4 mm³.)
    let alone = k::BooleanOptions { unify: false, ..c.opts };
    let one: Vec<f64> = c.tools.iter().map(|t| k::boolean(c.op, &c.objects, std::slice::from_ref(t), &alone).expect("one groove's cut").shape.volume().unwrap()).collect();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v0 = c.objects[0].volume().unwrap();
    let want = v0 - one.iter().map(|v| v0 - v).sum::<f64>() + 0.088501e-9;
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid());
    // (OCCT's overlap to 1e-6 mm³, the single cuts ours: within 1e-4 mm³, 6e-9 of the part.)
    assert!((v - want).abs() <= 1e-4 * 1e-9, "volume {v}, the grooves' own and their overlap {want}");
}

/// A piece a few tolerances across (recorded: the Ø25 × 43 knurl at 45° / 45°, its tools 17 and 55): their end caps'
/// corners overlap in a 3 µm diamond on the end plane, whose first point was 0.64 µm from the other cap's edge ("a
/// piece's point near a coincident face's boundary"); a point farther in. OCCT's volume (it splits the cylinder's
/// face at its seam where ours keeps one face, so not its counts).
#[test]
fn a_piece_a_few_tolerances_across() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "83c6823917494739").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!(r.shape.is_valid() && (v - w).abs() <= 1e-9 * w, "valid {}, volume {v} against OCCT's {w}", r.shape.is_valid());
}

/// A ray crossing a groove's twisted helical flank twice in one of its Bézier pieces (recorded: the Ø10 × 25 knurl
/// at 80° / 30°, its tools 3 and 16): the crossings' search stopped at the first, the count came out odd and a
/// sliver of the cylinder by the end face was taken as inside a groove ("a non-manifold result"). Every start in
/// such a piece now, and the nearest crossing's side has to agree with the count.
#[test]
fn a_ray_crossing_a_twisted_flank_twice() {
    valid_as_occt("5074542e7423ed66", 1e-8);
}

/// Two coplanar sheets overlapping in a strip, one's arc tangent to the other's edge at a vertex 0.4 µm off the
/// tangent point (recorded, fuzz seed 1195): the two leave the vertex 2e-5 apart in angle, which ordered them the
/// wrong way round it and lost the face's main piece ("coincident pieces differ"); within a micrometre over their
/// radii they leave it as one, ordered by how they turn.
#[test]
fn an_arc_tangent_to_an_edge_at_a_vertex() {
    valid_as_occt("c8f89e0180653cee", 1e-9);
}

/// Two knurl grooves crossing at the cylinder's seam 0.8 mm above its end (recorded: the Ø25 × 24 knurl at 45° /
/// 30°, its tools 13 and 50): sections crossing within their tolerance of a section's end, the crossings a
/// micrometre apart one vertex ("an invalid result" before).
#[test]
fn grooves_crossing_at_the_seam() {
    valid_as_occt("13187a9d1dd709bc", 1e-9);
}

/// A Shell common whose part has a face of nominal tolerance 1e-5 (its real one 1e-7) and many vertices and edges of
/// 1e-4 (recorded, Shell's fuzz): the tolerant face checked alone against the other argument (nothing in its grey
/// band), the vertices and edges by their own rule ("a tolerant input": every tolerant sub-shape was checked, and
/// past 64 of them declined).
#[test]
fn a_part_with_a_tolerant_face_and_many_tolerant_vertices() {
    valid_as_occt("611959b22ab84eae", 1e-9);
}

/// A drafted plane a few degrees off a hole's axis cutting its cylinder (recorded, fuzz seed 1194's draft): OCCT's
/// long ellipse, taken down to |n · a| = 1e-3 now ("a plane nearly along a cylinder" below 0.25 before).
#[test]
fn a_plane_a_few_degrees_off_a_cylinders_axis() {
    valid_as_occt("a9a9f9b663091ab2", 1e-9);
}

/// Two coplanar sheets, a vertex of one of tolerance 1e-4 lying 1e-4 from the other's edge (recorded, fuzz seed
/// 1195's mirror): on that edge by the sum of the two's tolerances, while the edges' crossing there, a new point,
/// wasn't merged into it (the sum with a new point's tolerance, its curves', is that reach too): "coincident pieces
/// differ".
#[test]
fn a_tolerant_vertex_at_its_reach_from_an_edge() {
    valid_as_occt("760ca2f4c60b4f9a", 1e-9);
}

/// Two sheets on one torus, its axis one way for one and the other way for the other (recorded, fuzz seed 1203's
/// mirror asking whether two fillet faces overlap): taken as two coplanar sheets are ("sheets that meet").
#[test]
fn a_common_of_two_sheets_on_one_torus() {
    valid_as_occt("1fcd43055b140300", 1e-9);
}

/// Two sheets on one cylinder (a hole's wall in two pieces; recorded, fuzz seed 1192's mirror: model-core asks
/// whether faces overlap by their common): taken as two coplanar sheets are ("sheets that meet").
#[test]
fn a_common_of_two_sheets_on_one_cylinder() {
    valid_as_occt("0dd37c751e8ee2b3", 1e-9);
}

/// Slivers a micrometre wide between two end caps whose edges nearly meet for 330 µm (recorded: the Ø10 × 25 knurl
/// at 45° / 30°, CP30, its tools 21 and 58): every point of one is in the grey band of the other cap's boundary ("a
/// piece's point near a coincident face's boundary"); on the cap's side or not by a curve of it that is a piece of
/// the cap's edge. OCCT's cut of the two keeps one groove; against each groove's own cut and their overlap in the
/// cylinder by OCCT (0.004729 mm³).
#[test]
fn slivers_between_two_caps() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "92dea237e4b5764e").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    let one: Vec<f64> = c.tools.iter().map(|t| k::boolean(c.op, &c.objects, std::slice::from_ref(t), &c.opts).expect("one groove's cut").shape.volume().unwrap()).collect();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v0 = c.objects[0].volume().unwrap();
    let want = v0 - one.iter().map(|v| v0 - v).sum::<f64>() + 0.004729e-9;
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid());
    assert!((v - want).abs() <= 1e-4 * 1e-9, "volume {v}, the grooves' own and their overlap {want}");
}

/// Knurl grooves whose end caps are a hair off the cylinder's end planes (recorded: the Ø100 × 10 knurl at 45° / 30°,
/// its tools 1 and 146, caps 2.3e-8 and 2.8e-5 rad off, within 2.4e-8 of the planes): past the parallel test they
/// weren't coplanar, and the end faces' pieces over the caps were taken as on them by the rays ("a piece's point on
/// another solid's face"); the caps are put on the end planes.
#[test]
fn caps_a_hair_off_the_end_planes() {
    valid_as_occt("9adf79ad7434d5d3", 1e-9);
}

/// A mirror fuse whose face has a hole touching its outer boundary at one vertex (fuzz seed 1144): a wire each side of
/// that vertex, as OCCT's builder makes them (one wire through it twice was invalid: BadOrientationOfSubshape).
#[test]
fn a_hole_touching_the_boundary_is_its_own_wire() {
    valid_as_occt("e02980a2afe11ac3", 1e-9);
}

/// A Shell's common whose new edge on a slightly tilted plane runs through a tolerant vertex off it (fuzz seed 1144):
/// declined to OCCT, whose section runs on the planes' exact intersection (ours, its tolerance raised, was valid but
/// 0.036 % off in volume, and a later sheet metal extrude crashed on it).
#[test]
fn an_edge_through_a_tolerant_vertex_off_a_plane_declines() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "b997c4c389ff7abe").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    assert!(r.is_err() && why == "an edge off a plane past its tolerance", "taken, or declined otherwise: {why}");
}

/// Two coplanar faces overlapping, their common (model-core's face-overlap test; recorded): the object's pieces on the
/// tool's face, as OCCT's (it declined "sheets that meet").
#[test]
fn a_common_of_two_overlapping_coplanar_faces() {
    as_recorded("0b6e553b104c603b");
}

/// Shell's slab fuse (recorded): a part's vertex where its hole's or fillet's arc ends lies inside coincident edges of
/// two slabs. OCCT's history says Deleted for it (its copy, made for the edges, merges again with a section's vertex
/// there, and PrepareHistory follows one same-domain link only); between planes it says Modified. Ours as OCCT's:
/// each record (input, relation, output kind) as many times.
#[test]
fn a_vertex_at_an_arc_inside_two_slabs_edges_is_deleted_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "a18c862ab40aa82b").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    let counts = |x: &k::OpResult| placed_records(x).into_iter().map(|(key, v)| (key, v.len())).collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(counts(&r), counts(&o));
}

/// Shell's slab common on a part with a cone cut by a plane (recorded): its edges on the hyperbola and the face
/// extruded from it taken as cubic B-splines through the conic at its own parameters (it declined "a conic edge",
/// then "an extruded face"); valid, OCCT's counts and volume.
#[test]
fn hyperbola_edges_and_a_face_extruded_from_one() {
    valid_as_occt("6abd9f7169b73894", 1e-9);
}

/// A Shell's common (qa's cli-shell-gpf, Shell 2; recorded) with a vertex 44 um off its face's plane, its tolerance
/// 0.12 mm: declined to OCCT (taken with the merged vertex at the first one's point it came out 3.3e-7 off OCCT's in
/// volume, and the Shell failed: RUST-SHELL-GPF-REGRESS; at OCCT's merged vertex's point, the slab's, the part's face
/// and the slab's split differently).
#[test]
fn a_tolerant_vertex_off_its_faces_plane_declines() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "54630d70bb1b6e23").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    assert!(r.is_err() && why == "coincident pieces differ", "taken, or declined otherwise: {why}");
}

/// Shell's slab fuse (recorded) with tolerant vertices off their faces' planes within their own tolerances (up to
/// 1 mm taken, as OCCT's): valid, OCCT's counts and volume.
#[test]
fn a_tolerant_vertex_off_its_faces_plane() {
    valid_as_occt("952c2efc54541e86", 1e-9);
}

/// Shell's slab common (recorded): two of the slab's vertices (tolerance 0.1 mm) 0.14 mm apart and the part's point
/// within both, one vertex as OCCT's (its vertices interfering in a chain merge as one), the slab's edge between the
/// two OCCT's micro edge, deleted (it declined "a point near two vertices"); valid, OCCT's counts and volume.
#[test]
fn a_group_of_vertices_one_vertex() {
    valid_as_occt("d6d166ba28b54cd2", 1e-9);
}

/// Shell's fuse of a part with 47 slabs (recorded; free-form faces among them: op_boolean's tree of fuses two at a
/// time): OCCT's path keeps every tool's volume, the union's 6.1536e-5 m³ (the tree's leaves were group_disjoint's
/// compounds of tools apart, and OCCT's fuses of those lost a slab's: 5.755e-5).
#[test]
fn occts_tree_of_fuses_keeps_every_tool() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "bf976715f0288163").expect("the recorded case");
    k::set_rust_boolean(Some(false));
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's Boolean");
    k::set_rust_boolean(None);
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "volume {v} against the union's {}", c.summary.volume);
}

/// Holes through a boss in a mirrored plate, fused (recorded): each hole's wall is one cylinder in faces of both
/// inputs whose seams are half a turn apart, the plate's halves left-handed. noshape's Boolean takes them (it declined
/// "their seams apart"), and the model's unify gives each wall one face, ours and OCCT's alike, as live (1767: the
/// second hole with a tube in it, 12 faces; OCCT's own unify left 14).
#[test]
fn holes_through_a_boss_in_a_mirrored_plate_unify_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for (name, faces) in [("38b2cd00e7f8e88c", 9), ("fd7ef1286d0cf8d5", 12)] {
        let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})"));
        k::set_rust_boolean(Some(false));
        let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
        k::set_rust_boolean(None);
        for (who, x) in [("ours", &r), ("OCCT's", &o)] {
            let u = k::unify_same_domain(&x.shape).expect("unified").shape;
            assert!(u.is_valid(), "{name}: {who} unified invalid");
            assert_eq!(u.count(k::ShapeType::Face), faces, "{name}: {who} unified");
            assert!((u.volume().unwrap() - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "{name}: {who} volume");
        }
    }
}

/// Shell's fuse of 35 slabs (6e9bc680), our result (tests/data/unify): a part of a cylinder's wall in faces of two
/// inputs whose frames differ, one loop round them. The model's unify gives OCCT's counts (14 faces, 30 edges), valid
/// (it stopped at 15 faces, 39 edges on ours).
#[test]
fn a_part_of_a_wall_in_two_inputs_faces_unifies_as_occts() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/half-wall-in-two-inputs.brep");
    let ours = k::read_brep(&path).expect("our result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!((u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)), (14, 30));
}

/// Shell's fuse of 38 slabs (37e806ac), our result (tests/data/unify): faces on one cylinder whose frames differ, a
/// B-spline edge of their boundary a rounding past its curve's end. The model's unify doesn't fail (the merge's
/// projection of that edge threw: unify_same_domain failed), valid, the volume kept.
#[test]
fn a_b_spline_edge_past_its_curves_end_unifies() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/b-spline-edge-past-its-curve.brep");
    let ours = k::read_brep(&path).expect("our result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    let (v, w) = (u.volume().unwrap(), ours.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w.abs(), "volume {v} against {w}");
}

/// c2-config-parts-screws' Revolve 9 (tests/data/unify): the unify of a thread left invalid by Sweep 1's cut. USD's
/// wire through its faces never closed and grew to 15 GB; bounded by work (OCCT patch 0032), the unify returns the
/// shape as it came, at once.
#[test]
fn a_wire_that_never_closes_leaves_the_unify_its_input() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/thread-wire-never-closes.brep");
    let s = k::read_brep(&path).expect("the thread");
    let u = k::unify_same_domain(&s).expect("unified").shape;
    assert_eq!((u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)), (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge)));
}

/// asm-isaac-ball 850efe's Extrude 5 fuse (recorded, tests/data/unify): two bosses' coaxial cylinders of one radius left
/// in pieces (part's and tool's, with 0.4 mm² triangles where a sloped face meets them). USD merges them, the volume
/// changed by 3e-9 of it (their edges'), its pieces on the merged surfaces themselves: kept, live's 36 faces (it was 44).
#[test]
fn coaxial_cylinder_pieces_of_one_radius_unify_as_live() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify");
    let c = k::bool_corpus::load(&dir, "coaxial-cylinder-pieces").expect("the recorded fuse");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("fused").shape;
    let u = k::unify_same_domain(&r).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!(u.count(k::ShapeType::Face), 36);
    let (v0, v1) = (r.volume().unwrap(), u.volume().unwrap());
    assert!((v1 - v0).abs() <= 1e-8 * v0, "volume {v0} -> {v1}");
}

/// 850efe's Extrude 6 fuse (recorded, tests/data/unify): two r4 bands of coaxial pieces, slots cut at both ends on two
/// of their rulings' angles, one band's pieces on trimmed cylinders (Extrude 2's). Each merged into one face: live's
/// 28 faces (OCCT's 31; it was 33, the bands' seams crossing the slots' sides and their merged faces' volume off).
#[test]
fn slotted_coaxial_cylinder_bands_unify_as_live() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify");
    let c = k::bool_corpus::load(&dir, "coaxial-cylinders-slotted").expect("the recorded fuse");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("fused").shape;
    let u = k::unify_same_domain(&r).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!(u.count(k::ShapeType::Face), 28);
    let (v0, v1) = (c.summary.volume, u.volume().unwrap());
    assert!((v1 - v0).abs() <= 1e-8 * v0, "volume {v0} -> {v1}");
}

/// Shell's fuse of 38 slabs (1b121fc3), our result (tests/data/unify): walls on one cylinder in faces of one frame
/// that USD leaves apart (its result depending on the faces' order and wires' starts). Merged after it as those whose
/// frames differ, valid (it stopped at 33 / 80 on ours); the three pieces of one 45-deg cone one face (OCCT 0039: 32 / 77
/// before): 30 faces, 71 edges.
#[test]
fn walls_usd_leaves_apart_are_merged_after_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/walls-usd-leaves-apart.brep");
    let ours = k::read_brep(&path).expect("our result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!((u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)), (30, 71));
}

/// c2-sm-louver's Linear pattern 3 fuse (bool's trace, 11-06), its result (tests/data/unify): 1382 faces, invalid (ten
/// overlapping copies of the panel from an upstream sheet-metal difference). Unify merges as USD does (1173 faces).
#[test]
fn an_invalid_fuse_result_unifies_as_usd() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/louver-fuse-invalid.brep");
    let ours = k::read_brep(&path).expect("the fuse's result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert_eq!((ours.count(k::ShapeType::Face), u.count(k::ShapeType::Face)), (1382, 1173), "USD's merges as before");
}

/// The same unify timed: it took 124-156 s (the cylinder-patch merge checked the whole shape for each of ~300 pairs, an
/// invalid input never passing, and its three reordered tries did it again); ~1.2 s now on a quiet vibe5. A wall-clock
/// bound, so T2 (a loaded host took past 30 s, main red 11-12 16:58).
#[test]
#[ignore = "T2: timing"]
fn an_invalid_fuse_result_unifies_in_bounded_time() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/louver-fuse-invalid.brep");
    let ours = k::read_brep(&path).expect("the fuse's result");
    let t = std::time::Instant::now();
    k::unify_same_domain(&ours).expect("unified");
    let secs = t.elapsed().as_secs_f64();
    assert!(secs < 30.0, "unify took {secs:.1} s");
}

/// DRAFT-NONDETERMINISTIC (qa's cli-draft-hang2): the face deletion in a Draft's fallback (faces 5, 14, 15 of the
/// dumped shape) timed: past its 10 s CPU budget here, under it on vibe5, so the Draft's result depended on the machine.
#[test]
#[ignore = "T2 probe: timing"]
fn draft_fallback_face_deletion_probe() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/draft-defeature-slow.brep");
    let s = k::read_brep(&path).expect("the shape");
    let faces: Vec<k::Shape> = [5usize, 14, 15].iter().map(|&i| s.sub_shape(k::ShapeType::Face, i).unwrap()).collect();
    let t = std::time::Instant::now();
    let r = k::delete_faces(&s, &faces);
    println!("delete faces: {:?} in {:.2} s", r.as_ref().map(|r| r.shape.count(k::ShapeType::Face)).map_err(|e| e.to_string()), t.elapsed().as_secs_f64());
}

/// Shell's common with hyperbola edges (14218a58), our result (tests/data/unify): walls on one cylinder USD leaves
/// apart, merged after it. Their merge once left the shape invalid and was dropped (OCCT's 42 faces); with the group's
/// curves projected in its surface's own frame each wall is one face, valid, the volume kept; the three pieces of one
/// 45-deg cone one face of their area (OCCT 0039: 33 / 80 before): 30 faces, 71 edges.
#[test]
fn walls_usd_leaves_apart_are_merged_valid() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/hyperbola-edges-walls.brep");
    let ours = k::read_brep(&path).expect("our result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!((u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)), (30, 71));
    let (v, vo) = (u.volume().unwrap(), ours.volume().unwrap());
    assert!((v - vo).abs() <= 1e-9 * vo.abs(), "volume {v} against {vo}");
}

/// qa's cli-shell-gpf part fused with its mirror (11ed9bd7), our result (tests/data/unify): each Ø12 hole's wall in
/// three faces of the two inputs (frames apart). The model's unify gives each one face, OCCT's counts (33 faces;
/// live 1767: a hole's wall one face, mirrored or not); the merge's volume check is on the faces it changes (the whole
/// solid's integral was 2.9e-7 off with itself and refused it: 37 faces).
#[test]
fn a_part_fused_with_its_mirror_unifies_its_holes() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/part-fused-with-its-mirror.brep");
    let ours = k::read_brep(&path).expect("our result");
    let u = k::unify_same_domain(&ours).expect("unified").shape;
    assert!(u.is_valid(), "unified invalid");
    assert_eq!(u.count(k::ShapeType::Face), 33);
}

/// A cylinder cut by a box whose side runs along its axis but for a 1e-9 rad tilt (Shell's slabs of a part's walls:
/// |n · a| 2.4e-9): along it within a tenth of the tolerance over the face, its two rulings (it declined "a plane
/// nearly along a cylinder"; OCCT's ellipse there is r / |n · a| long). Taken, valid, OCCT's volume and counts.
#[test]
fn a_plane_along_a_cylinder_but_for_rounding() {
    let _ = k::set_working_scale(1000.0);
    let cyl = k::make_cylinder(&z_frame(DVec3::ZERO), 0.005, 0.02, TAU).unwrap();
    let block = k::make_box_corners(DVec3::new(0.002, -0.01, -0.005), DVec3::new(0.01, 0.01, 0.025)).unwrap();
    let block = k::transform(&block, &k::Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Y, angle: 1e-9 }, true).unwrap().shape;
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&cyl), std::slice::from_ref(&block), &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&cyl), std::slice::from_ref(&block), &opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.count(k::ShapeType::Face), o.shape.count(k::ShapeType::Face));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
}

/// Shell's slab common on a part with a vertex inside a face (INTERNAL, on no wire; recorded): left out, as OCCT's
/// result keeps none in the faces it splits either (it declined "a vertex in a face"); valid, OCCT's counts and volume.
#[test]
fn a_vertex_inside_a_face() {
    valid_as_occt("a7bdd15ba4f8613a", 1e-9);
}

/// A Shell slab's common (recorded) with a thin piece whose middle is within the Boolean's tolerance of its face's
/// boundary but clear of the nearest edges' own: in, as OCCT's (it declined "a piece's point near its face's
/// boundary"). Valid, OCCT's counts and volume.
#[test]
fn a_sliver_between_exact_edges_of_a_tolerant_slab() {
    valid_as_occt("d0e9929845ef66b4", 1e-9);
}

/// Shell's slab common with a plane at an angle to a cone steeper than its rulings (recorded): a hyperbola, its axes
/// from where the plane meets the two rulings in the plane of the axis and its normal, drawn on the cone point by
/// point (it declined "a plane at an angle to a cone"); valid, OCCT's counts and volume.
#[test]
fn a_plane_steeper_than_a_cones_rulings() {
    valid_as_occt("45794f15a71f879f", 1e-9);
}

/// A cone tilted 0.2 rad cut by a box whose side is a plane steeper than its rulings exactly through its apex: where the
/// plane meets the two rulings in the plane of the axis and its normal is the apex for both (0 along each; it
/// declined "a plane at an angle to a cone"); its two rulings there. Taken, valid, OCCT's volume and counts.
#[test]
fn a_steep_plane_exactly_through_a_cones_apex() {
    let _ = k::set_working_scale(1000.0);
    let cone = k::make_cone(&z_frame(DVec3::ZERO), 0.0, 0.005, 0.01, TAU).unwrap();
    let cone = k::transform(&cone, &k::Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Y, angle: 0.2 }, true).unwrap().shape;
    let block = k::make_box_corners(DVec3::new(0.0, -0.01, -0.01), DVec3::new(0.02, 0.01, 0.02)).unwrap();
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&cone), std::slice::from_ref(&block), &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&cone), std::slice::from_ref(&block), &opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
}

/// Two coaxial cones sharing their apex 4 mm below both faces, the narrower cut from the wider (qa's fuzz seed 1846: a
/// Shell's): their surfaces meet only at the apex, which neither face reaches, so no section (it declined "cones meeting
/// at an apex"). Taken, valid, OCCT's counts and volume.
#[test]
fn coaxial_cones_whose_common_apex_lies_off_both_faces() {
    let _ = k::set_working_scale(1000.0);
    let wide = k::make_cone(&z_frame(DVec3::ZERO), 0.006, 0.012, 0.004, TAU).unwrap();
    let narrow = k::make_cone(&z_frame(DVec3::ZERO), 0.002, 0.004, 0.004, TAU).unwrap();
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&wide), std::slice::from_ref(&narrow), &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&wide), std::slice::from_ref(&narrow), &opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
}

/// A 265° revolve with a torus face in common with a half-space through its axis 0.955° off its end cap (qa's fuzz seed
/// 1192, a Fillet's Boolean, recorded): OCCT's section on the torus near the cap lies a turn up in v; moved by whole turns
/// into the face's parameters, it cuts the face there (it was outside, the cut face a slit: "a non-manifold result").
/// Valid, OCCT's counts and volume.
#[test]
fn a_half_space_through_a_revolves_axis_beside_its_torus_end() {
    valid_as_occt("9b6188a28c438ccf", 1e-9);
}

/// A cut of a threaded rod (recorded): its cylinder's faces between the thread's turns go round between rulings at one
/// angle (helical strips, no seam), th0 there with the rulings its loop runs up on the far side (it declined "a
/// cylinder face without curved edges"); a piece's end a tolerance round the axis past a turn is not across the
/// seam (3e-7 rad on Ø9.4). Valid, OCCT's counts and volume.
#[test]
fn a_threaded_rods_helical_faces() {
    // (Within live's band: our cone sections lie on the thread to 1e-11 m where OCCT's walked ones are up to 1e-6 off.)
    valid_as_occt("308a667d2f24d313", 1e-6);
}

/// Shell's slab common on a part with countersinks (cone apexes) and tilted holes (ellipse edges) (recorded): each
/// ellipse edge takes its own minor radius (the body's minor radii skipped the apex edges, so an ellipse after one read
/// another edge's: 0 there made it "a degenerate edge between two vertices", else a wrong ellipse); valid, OCCT's
/// counts and volume.
#[test]
fn ellipse_edges_after_a_cones_apex() {
    valid_as_occt("b200c5bfa89fcb3d", 1e-9);
}

/// A Ø10 × 10 diamond knurl, 12 TPI 45° / 45° (recorded; 30 grooves): split points of a curve nearer along it than
/// the tolerance are one vertex, as OCCT's pave (two crossings a micrometre apart across a section joined by an 11 nm
/// piece of it: "an invalid result"). Valid, and the volume of OCCT's cut groove by groove (6.77883e-7 m³; its one
/// cut of all of them is invalid, 1.16e-6).
#[test]
fn a_ten_millimetre_knurl() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "5099e897b3caf1fa").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let v = r.shape.volume().unwrap();
    assert!((v - 6.77883072e-7).abs() <= 1e-5 * 6.77883072e-7, "volume {v}");
}

/// cf-straight-spline's SAE Straight-Sided Spline feature (recorded): a shaft cut by four slots and their run-outs
/// with the model's many-tools options, unified as the model does; faces and shown edges / vertices.
fn spline_shaft(n: u32) -> (k::Shape, (usize, usize, usize)) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let target = k::read_brep(&dir.join(format!("spline-shaft-{n}-target.brep"))).expect("the shaft");
    let tools = k::read_brep(&dir.join(format!("spline-shaft-{n}-tools.brep"))).expect("the cutters").solids();
    let opts = k::BooleanOptions { glue: k::Glue::ShiftChecked, obb: true, parallel: true, ..Default::default() };
    let r = k::boolean(k::BooleanOp::Cut, &[target], &tools, &opts).expect("cut");
    let s = k::unify_same_domain(&r.shape).expect("unified").shape;
    let t = s.shown_topology().expect("shown topology");
    let counts = (s.count(k::ShapeType::Face), t.edges.iter().filter(|&&x| x).count(), t.vertices.iter().filter(|&&x| x).count());
    (s, counts)
}

/// The first shaft (live: Part 1 31 / 77 / 48, 38747.8297 mm³): the run-out across the shaft cylinder's seam was two
/// edges (the seam's vertex between them; live's faces have no seams): the seam moved to a run-out's vertex.
#[test]
fn a_spline_shafts_run_out_across_its_seam_is_one_edge() {
    let (s, counts) = spline_shaft(1);
    assert!(s.is_valid());
    assert_eq!(counts, (31, 77, 48));
    let v = s.volume().unwrap() * 1e9;
    assert!((v / 38747.8297 - 1.0).abs() < 1e-6, "{v}");
}

/// prize-wheel-tim's knob (live 20 / 49 / 32): a Ø3.76 pin with a slot 2.4 wide and 0.2 deep across its top. Where
/// the cylinder's seam is, it splits an arc of the top (one edge too many); it moves to a slot corner, whose short
/// edge up the slot's wall runs on from the new seam, and the arc is whole. Either seam: 13 edges, 8 vertices shown.
#[test]
fn a_pins_seam_moves_to_a_slot_corner_with_an_edge_along_it() {
    let mm = 1e-3;
    for x_dir in [DVec3::X, DVec3::Y] {
        let pin = k::make_cylinder(&k::Plane::new(DVec3::ZERO, DVec3::Z, x_dir), 1.88 * mm, 20.0 * mm, TAU).unwrap();
        let slot = k::make_box_corners(DVec3::new(-1.2, -3.0, 19.8) * mm, DVec3::new(1.2, 3.0, 21.0) * mm).unwrap();
        let cut = k::cut(&pin, &slot).unwrap().shape;
        let u = k::unify_same_domain(&cut).unwrap().shape;
        assert!(u.is_valid());
        let shown = u.shown_topology().unwrap();
        let counts = (u.count(k::ShapeType::Face), shown.edges.iter().filter(|e| **e).count(), shown.vertices.iter().filter(|v| **v).count());
        assert_eq!(counts, (7, 13, 8), "seam along {x_dir}");
        let v = u.volume().unwrap();
        let want = std::f64::consts::PI * 1.88 * 1.88 * 20.0 * mm.powi(3) - cut_slot_volume(1.88, 1.2, 0.2) * mm.powi(3);
        assert!((v / want - 1.0).abs() < 1e-6, "{v} vs {want}");
    }
}

/// The volume a slot `2 w` wide and `d` deep takes off the top of a pin of radius `r` (the circle's chord strip).
fn cut_slot_volume(r: f64, w: f64, d: f64) -> f64 {
    let half = (r * r - w * w).sqrt();
    2.0 * (w * half + r * r * (w / r).asin()) * d
}

/// The second shaft (live: Part 2 31 / 77 / 48, 52687.29 mm³): each slot's flat side and its run-out's cone touch
/// along the profile edge, and OCCT's cut by all eight kept the cone's half inside the slot (an edge on three faces:
/// "would result in non-manifold body", where live builds it): cut by the tools fused instead.
#[test]
fn a_spline_shafts_run_outs_tangent_to_its_slots_cut_manifold() {
    let (s, counts) = spline_shaft(2);
    assert!(s.is_valid());
    let ef = s.edge_faces().unwrap();
    assert!(ef.iter().all(|f| {
        let mut f = f.clone();
        f.sort_unstable();
        f.dedup();
        f.len() <= 2
    }));
    assert_eq!(counts, (31, 77, 48));
    let v = s.volume().unwrap() * 1e9;
    assert!((v / 52687.29 - 1.0).abs() < 1e-6, "{v}");
}

/// motor-mount-jack's Extrude 3 cut (recorded before its unify): a tube with a slot of two ellipses and lines. The
/// seam move took the ellipses' tangent lines for a seam's split and hopped from vertex to vertex: 3.4 s (17 ms
/// before). Quick, and each cylinder's 3 mm band at z -3..0 joins its slotted wall as one face, the slot a hole in it
/// (live's Extrude 3: the outer cylinder z -3..114 one face, JQC).
#[test]
fn a_slot_of_ellipses_and_tangent_lines_keeps_its_seam_quickly() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify/motor-mount-slots.brep");
    let s = k::read_brep(&path).expect("the cut");
    let t = Instant::now();
    let u = k::unify_same_domain(&s).expect("unified").shape;
    let ms = t.elapsed().as_secs_f64() * 1e3;
    assert!(u.is_valid());
    assert!(ms < 1000.0, "{ms:.0} ms");
    assert_eq!((s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge)), (9, 21));
    assert_eq!((u.count(k::ShapeType::Face), u.count(k::ShapeType::Edge)), (7, 15));
    assert!((u.volume().unwrap() / s.volume().unwrap() - 1.0).abs() < 1e-9);
}

/// SEAM-MOVER-UNIFY-VOLUME (bool's corpus4 0662365385035891, a fuse): noshape's and OCCT's results are one part (their
/// volumes equal to 1e-15), and unified they must stay one: the unify moves each one's cylinder seam to another vertex,
/// and the volume integral read the wall whose u ran on [5.30, 11.58] 8.6e-6 off. Both unified agree to 1e-9, and
/// either unified twice gives the same volume, bit for bit.
#[test]
fn equal_results_unify_to_equal_volumes() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/unify");
    let c = k::bool_corpus::load(&dir, "seam-mover-0662365385035891").expect("the case");
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse").shape;
        k::set_rust_boolean(None);
        r
    };
    let unified_volume = |s: &k::Shape| k::unify_same_domain(s).expect("unified").shape.volume().unwrap();
    let (ours, occt) = (run(true), run(false));
    let (vo, vc) = (unified_volume(&ours), unified_volume(&occt));
    assert!((vo / vc - 1.0).abs() < 1e-9, "ours unified {vo}, OCCT's {vc}");
    assert_eq!(unified_volume(&ours).to_bits(), vo.to_bits());
    assert_eq!(unified_volume(&occt).to_bits(), vc.to_bits());
}

/// A plate with two holes split by a planar face across it (Split part; cf-fix-pcb's Fix PCB splits its board so):
/// noshape's Boolean (the plate's common and cut with the half-space) as OCCT's Splitter: two valid solids of its
/// volumes, the plate's faces Modified, kept or gone alike, the plane face into the cut faces.
#[test]
fn a_plate_split_by_a_plane_as_occts_splitter() {
    let _ = k::set_working_scale(1000.0);
    let opts = k::BooleanOptions::default();
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.02, 0.006)).unwrap();
    let hole = |x: f64| k::make_cylinder(&z_frame(DVec3::new(x, 0.01, -0.001)), 0.003, 0.008, TAU).unwrap();
    let plate = k::boolean(k::BooleanOp::Cut, &[plate], &[hole(0.01), hole(0.03)], &opts).unwrap().shape;
    let slab = k::make_box_corners(DVec3::new(-0.01, -0.01, 0.002), DVec3::new(0.05, 0.03, 0.003)).unwrap();
    let tool = (0..slab.count(k::ShapeType::Face))
        .map(|i| slab.sub_shape(k::ShapeType::Face, i).unwrap())
        .find(|f| (f.centroid().unwrap().z - 0.002).abs() < 1e-9)
        .expect("the slab's bottom face");
    let ours = k::split(std::slice::from_ref(&plate), std::slice::from_ref(&tool), &opts).unwrap();
    k::set_rust_boolean(Some(false));
    let occt = k::split(std::slice::from_ref(&plate), std::slice::from_ref(&tool), &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(ours.shape.is_valid());
    let vols = |s: &k::Shape| {
        let mut v: Vec<f64> = s.sub_shapes(k::ShapeType::Solid).iter().map(|x| x.volume().unwrap()).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let (a, b) = (vols(&ours.shape), vols(&occt.shape));
    assert_eq!(a.len(), 2);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() <= 1e-9 * y, "volume {x} against OCCT's {y}");
    }
    // (Which input faces each says Modified / Deleted; OCCT shares a cut face between the two solids, ours gives
    // each its own, so the images' counts differ there.)
    let rel = |r: &k::OpResult| {
        let mut v: Vec<(u32, u32, String)> = r.history.records.iter().filter(|h| h.input_kind == k::ShapeType::Face).map(|h| (h.arg, h.input_index, format!("{:?}", h.relation))).collect();
        v.sort();
        v.dedup();
        v
    };
    assert_eq!(rel(&ours), rel(&occt));
}

/// The plate split by a shallow cylindrical face across it (a curved split tool, c2-knifehandle's Fillet 2 splits
/// so): ours (the plate's common and cut with the face swept up past it) as OCCT's Splitter: two valid solids of its
/// volumes sharing their cut faces, the plate's faces Modified, kept or gone alike.
#[test]
fn a_plate_split_by_a_curved_face_as_occts_splitter() {
    let _ = k::set_working_scale(1000.0);
    let opts = k::BooleanOptions::default();
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.02, 0.006)).unwrap();
    let hole = |x: f64| k::make_cylinder(&z_frame(DVec3::new(x, 0.01, -0.001)), 0.003, 0.008, TAU).unwrap();
    let plate = k::boolean(k::BooleanOp::Cut, &[plate], &[hole(0.01), hole(0.03)], &opts).unwrap().shape;
    // (A 0.3 rad strip of a 0.5 m cylinder along y, its top at z = 3 mm over the plate's middle.)
    let frame = k::Plane::new(DVec3::new(0.02, -0.01, -0.497), DVec3::Y, DVec3::new(-0.15f64.sin(), 0.0, 0.15f64.cos()));
    let cyl = k::make_cylinder(&frame, 0.5, 0.04, 0.3).unwrap();
    let tool = (0..cyl.count(k::ShapeType::Face))
        .map(|i| cyl.sub_shape(k::ShapeType::Face, i).unwrap())
        .max_by(|a, b| a.centroid().unwrap().z.total_cmp(&b.centroid().unwrap().z))
        .expect("the strip's curved face");
    let ours = k::split(std::slice::from_ref(&plate), std::slice::from_ref(&tool), &opts).unwrap();
    k::set_rust_boolean(Some(false));
    let occt = k::split(std::slice::from_ref(&plate), std::slice::from_ref(&tool), &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(ours.shape.is_valid());
    let vols = |s: &k::Shape| {
        let mut v: Vec<f64> = s.sub_shapes(k::ShapeType::Solid).iter().map(|x| x.volume().unwrap()).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let (a, b) = (vols(&ours.shape), vols(&occt.shape));
    assert_eq!(a.len(), 2);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() <= 1e-7 * y, "volume {x} against OCCT's {y}");
    }
    assert_eq!(ours.shape.count(k::ShapeType::Face), occt.shape.count(k::ShapeType::Face), "the cut faces shared as OCCT's");
    let rel = |r: &k::OpResult| {
        let mut v: Vec<(u32, u32, String)> = r.history.records.iter().filter(|h| h.input_kind == k::ShapeType::Face).map(|h| (h.arg, h.input_index, format!("{:?}", h.relation))).collect();
        v.sort();
        v.dedup();
        v
    };
    assert_eq!(rel(&ours), rel(&occt));
}

/// c2-sm-louver's Mirror 2 (from skasm): the mirrored half's bend-end cutter is inside out (its volume below zero, a
/// mirror's image not turned back). Ours declines it first ("an inside-out tool", no section computed), not after
/// 0.35 s of work ("no clean ray"); OCCT then cuts it as it is.
#[test]
fn an_inside_out_tool_declined_first() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let read = |n: &str| k::Shape::from_brep_bytes(&std::fs::read(dir.join(n)).unwrap()).unwrap();
    let (bend, cutter) = (read("louver-mirror2-bend.brep"), read("louver-mirror2-cutter.brep"));
    assert!(cutter.volume().unwrap() < 0.0);
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&bend), std::slice::from_ref(&cutter), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    assert!(r.is_err());
    assert_eq!(why, "an inside-out tool");
    let o = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&bend), std::slice::from_ref(&cutter), &k::BooleanOptions::default()).expect("OCCT's");
    assert!(o.shape.is_valid());
}

/// A part cut by 12 copies of a filleted tool (parity56 1abdab7d, recorded): its tools' tori and spheres taken as
/// copies of one another made ours give 123 edges where OCCT gives 117 (a vertex 16 um from each tool's corner).
#[test]
fn copies_of_a_filleted_tool_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "1abdab7d91d58819").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the cut");
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w.abs(), "volume {v} against OCCT's {w}");
}

/// A plate cut by two long rods through it 20 mm apart, tilted to cross 100 mm below it (big cutters of a pattern
/// meeting past the part, as c2-valve-config's handles): ours one rod at a time, the same as OCCT's cut by both (its
/// faces, volume, and which input faces it says Modified, kept or Deleted).
#[test]
fn rods_meeting_below_a_plate_cut_one_at_a_time_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.02, 0.01)).unwrap();
    let rod = |x: f64, lean: f64| {
        let a = DVec3::new(lean, 0.0, 1.0).normalize();
        let c = DVec3::new(x, 0.01, 0.005);
        k::make_cylinder(&k::Plane::new(c - a * 0.15, a, DVec3::Y), 0.003, 0.3, TAU).unwrap()
    };
    let tools = [rod(0.01, -0.1), rod(0.03, 0.1)];
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let ours = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let ours = ours.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(ours.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&ours.shape), counts(&occt.shape));
    let (v, w) = (ours.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
    let rel = |r: &k::OpResult| {
        let mut v: Vec<(u32, u32, String)> = r.history.records.iter().filter(|h| h.input_kind == k::ShapeType::Face).map(|h| (h.arg, h.input_index, format!("{:?}", h.relation))).collect();
        v.sort();
        v.dedup();
        v
    };
    assert_eq!(rel(&ours), rel(&occt));
}

/// The same rods with the caller's word that its tools touch on the part (a blend's pieces along a chain): cut by both
/// at once, never one at a time, still OCCT's faces and volume.
#[test]
fn rods_said_to_touch_cut_at_once_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.02, 0.01)).unwrap();
    let rod = |x: f64, lean: f64| {
        let a = DVec3::new(lean, 0.0, 1.0).normalize();
        let c = DVec3::new(x, 0.01, 0.005);
        k::make_cylinder(&k::Plane::new(c - a * 0.15, a, DVec3::Y), 0.003, 0.3, TAU).unwrap()
    };
    let tools = [rod(0.01, -0.1), rod(0.03, 0.1)];
    let opts = k::BooleanOptions { tools_touch: true, ..Default::default() };
    k::set_rust_boolean_only(true);
    let ours = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let ours = ours.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &k::BooleanOptions::default()).unwrap();
    k::set_rust_boolean(None);
    assert!(ours.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&ours.shape), counts(&occt.shape));
    let (v, w) = (ours.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
}

/// Two rods crossing inside a plate (and past it): not one at a time (the second meets the first's walls), the cut by
/// both at once, as OCCT's.
#[test]
fn rods_crossing_inside_a_plate_cut_at_once_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.02, 0.01)).unwrap();
    let rod = |lean: f64| {
        let a = DVec3::new(lean, 0.0, 1.0).normalize();
        let c = DVec3::new(0.02, 0.01, 0.005);
        k::make_cylinder(&k::Plane::new(c - a * 0.15, a, DVec3::Y), 0.003, 0.3, TAU).unwrap()
    };
    let tools = [rod(-0.5), rod(0.5)];
    let opts = k::BooleanOptions::default();
    let ours = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &opts).unwrap();
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(ours.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&ours.shape), counts(&occt.shape));
    let (v, w) = (ours.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
}

/// Two solids meeting on one planar face each, the same outline (a part split on a plane and fused again: cf-part-
/// draft's drafted gear halves on z 0): the two shells sewn along it, without a Boolean; OCCT's counts (no unify) and
/// the sum of the volumes. Shifted half off the other's face, they aren't glued. (Planes and cylinders go to
/// noshape's Boolean first: switched off here, the glued fuse comes before OCCT's.)
#[test]
fn cylinders_meeting_on_a_whole_face_fuse_glued() {
    k::set_rust_boolean(Some(false));
    let (r, h) = (0.01, 0.02);
    let up = k::make_cylinder(&z_frame(DVec3::ZERO), r, h, TAU).unwrap();
    let down = k::make_cylinder(&z_frame(DVec3::new(0.0, 0.0, -h)), r, h, TAU).unwrap();
    let f = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&up), &[down], &k::BooleanOptions::default()).unwrap();
    assert_eq!(k::last_boolean_path(), "glued");
    assert!(f.shape.is_valid());
    assert_eq!((f.shape.count(k::ShapeType::Solid), f.shape.count(k::ShapeType::Face)), (1, 4));
    let v = f.shape.volume().unwrap();
    assert!((v / (2.0 * std::f64::consts::PI * r * r * h) - 1.0).abs() < 1e-9, "{v}");
    let aside = k::make_cylinder(&z_frame(DVec3::new(r, 0.0, -h)), r, h, TAU).unwrap();
    let g = k::boolean(k::BooleanOp::Fuse, &[up], &[aside], &k::BooleanOptions::default()).unwrap();
    assert_ne!(k::last_boolean_path(), "glued");
    assert!(g.shape.is_valid());
    k::set_rust_boolean(None);
}

/// A plate's edge cut by a whole cylinder and a half of it (two region tools of one circle, the half across the whole
/// one's seam): the half's arc on the plate's faces split where the whole one's is, at the seam; taken by noshape's
/// Boolean, valid and as OCCT's.
#[test]
fn a_cylinder_and_a_half_of_it_across_its_seam_cut_a_plate_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let plate = k::make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.03, 0.005)).unwrap();
    let o = DVec3::new(0.038, 0.015, -0.001);
    let whole = k::make_cylinder(&k::Plane::new(o, DVec3::Z, -DVec3::X), 0.004, 0.007, TAU).unwrap();
    let half = k::make_cylinder(&k::Plane::new(o, DVec3::Z, DVec3::Y), 0.004, 0.007, TAU / 2.0).unwrap();
    let tools = [whole, half];
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &k::BooleanOptions::default()).expect("the cut");
        let path = k::last_boolean_path();
        k::set_rust_boolean(None);
        (r.shape, path)
    };
    let ((ours, path), (occt, _)) = (run(true), run(false));
    assert_eq!(path, "rust", "{}", k::last_rust_decline());
    assert!(ours.is_valid() && occt.is_valid(), "valid");
    assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "edges");
    assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "faces");
    assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-15, "volume");
}

/// The same with the lower half the upper's mirror image: a mirrored plane's axes are left-handed, its face's normal
/// the other way (asm-isaac-ball's GearLab herringbone gear: its half fused with its mirror image went to OCCT, 9 s).
#[test]
fn a_cylinder_and_its_mirror_image_fuse_glued() {
    k::set_rust_boolean(Some(false));
    let (r, h) = (0.01, 0.02);
    let up = k::make_cylinder(&z_frame(DVec3::ZERO), r, h, TAU).unwrap();
    let down = up.transformed(&k::Transform::Mirror(z_frame(DVec3::ZERO))).unwrap();
    let f = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&up), &[down], &k::BooleanOptions::default());
    let path = k::last_boolean_path();
    k::set_rust_boolean(None);
    let f = f.unwrap();
    assert_eq!(path, "glued");
    assert!(f.shape.is_valid());
    assert_eq!((f.shape.count(k::ShapeType::Solid), f.shape.count(k::ShapeType::Face)), (1, 4));
    let v = f.shape.volume().unwrap();
    assert!((v / (2.0 * std::f64::consts::PI * r * r * h) - 1.0).abs() < 1e-9, "{v}");
}

/// A bridge and its mirror image across the plane its two feet stand on: two pairs of faces on the plane, each pair
/// one outline (asm-isaac-ball's Gear Lab: a herringbone's core section and each tooth's end, 14 s of OCCT's): glued,
/// OCCT's counts and twice the volume.
#[test]
fn a_bridge_and_its_mirror_image_fuse_glued_on_both_feet() {
    let p = |x: f64, y: f64| glam::DVec2::new(x, y) * 1e-3;
    let pts = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 5.0), p(20.0, 5.0), p(20.0, 0.0), p(30.0, 0.0), p(30.0, 10.0), p(0.0, 10.0)];
    let segs: Vec<k::Segment2d> = (0..pts.len()).map(|i| k::Segment2d::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect();
    let face = k::make_face_2d(&k::Plane::xy(), &segs, &[]).unwrap();
    let up = k::extrude(&face, DVec3::new(0.0, 0.0, 8e-3)).unwrap().shape;
    let down = up.transformed(&k::Transform::Mirror(k::Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X))).unwrap();
    k::set_rust_boolean(Some(false));
    let f = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&up), &[down], &k::BooleanOptions::default());
    let path = k::last_boolean_path();
    k::set_rust_boolean(None);
    let f = f.unwrap();
    assert_eq!(path, "glued");
    assert!(f.shape.is_valid());
    // Each half's 8 sides and 2 caps, its two feet gone.
    assert_eq!((f.shape.count(k::ShapeType::Solid), f.shape.count(k::ShapeType::Face)), (1, 16));
    let v = f.shape.volume().unwrap();
    assert!((v / (2.0 * up.volume().unwrap()) - 1.0).abs() < 1e-9, "{v}");
}

/// A part and its mirror image glued on two pairs of faces on the plane, whose pocket walls also meet their tops on the
/// plane (qa's crash957 Mirror 1, recorded): not glued, the two halves' arcs there one edge each as OCCT's fuse leaves
/// them (glued, each was doubled and the document's Chamfer 3 lost its edges).
#[test]
fn mirrored_halves_touching_along_arcs_off_the_glued_faces_fuse_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "839309b67d2ac658").expect("the recorded fuse");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("fused");
    assert_ne!(k::last_boolean_path(), "glued");
    let s = &r.shape;
    assert_eq!((s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex)), (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = s.volume().unwrap();
    assert!(s.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "volume {v}");
}

/// c2-valve-config's Extrude 2 (recorded): a valve body cut by a handle whose end plane crosses the seat cone's axis
/// past its apex, and whose face's section with the body's chamfer cone (OCCT's, of 0.206 mm) ends 0.2065 mm off where
/// it leaves the cone's rim: no section on the other nappe, the section's end the rim's vertex (OCCT's bound pave);
/// taken, as OCCT's (it declined "a plane through a cone's apex", then "an invalid result" from a 0.2 mm sliver).
#[test]
fn a_valve_handle_cut_past_a_cones_apex_as_occt() {
    valid_as_occt("81493b18e2677a24", 1e-9);
}

/// c2-valve-config's Circular pattern 1 (recorded): the valve body cut by 7 handle tools at once. Where the -90°
/// handle's countersink meets the 0.036 mm chamfer strip over the flat at y = -70 mm, live keeps two vertices on each
/// side, joined by a 0.0712 mm edge (REQUESTS 2210: (±2.9371, -70, 0.0356) and (±2.9318, -69.9386, 0) mm); OCCT joins
/// them on one side only, an edge and a vertex fewer. Ours is live's: OCCT's faces and volume, one edge and one
/// vertex more, the short edge on both sides (the gate's recorded exception).
#[test]
fn a_valve_handles_pattern_keeps_both_short_edges_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "42cf72780eec3242").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's").shape;
    k::set_rust_boolean(None);
    assert!(r.is_valid());
    assert_eq!(r.count(k::ShapeType::Face), o.count(k::ShapeType::Face));
    assert_eq!((r.count(k::ShapeType::Edge), r.count(k::ShapeType::Vertex)), (o.count(k::ShapeType::Edge) + 1, o.count(k::ShapeType::Vertex) + 1));
    let (v, w) = (r.volume().unwrap(), o.volume().unwrap());
    assert!((v - w).abs() <= 1e-8 * w, "volume {v} against OCCT's {w}");
    for x in [-1.0, 1.0] {
        let at = DVec3::new(x * 2.93442e-3, -69.96929e-3, 0.01778e-3);
        let short = r.edges().into_iter().any(|e| (e.length().unwrap() - 0.07117e-3).abs() < 0.5e-6 && e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5 - at).length() < 5e-6));
        assert!(short, "no 0.0712 mm edge at x {}", x * 2.934);
    }
}

/// cf-snap-hook's Snap Hook 2 (recorded): a hook fused to a body whose rounds are arcs turned about an axis (tori
/// OCCT keeps as surfaces of revolution): the arcs as B-splines at their own parameters, as an extrusion's, so the
/// revolutions are noshape's free-form faces and the fuse ours, as OCCT's (it declined "a face of revolution"; OCCT
/// 0.96 s, ours ~11 ms).
#[test]
fn a_fuse_with_revolved_arcs_as_occt() {
    valid_as_occt("4a77bf0cde101133", 1e-9);
}

/// c2-housing-draft's Rotieren 1 (recorded): a housing cut by an arc revolved about an axis in its plane (a spindle
/// torus, its outer part, OCCT keeping it as a surface of revolution), its sections with the housing's planes along that
/// axis our own, exact point by point: valid, its faces, edges and vertices as recorded (live's 41 faces; OCCT's own
/// cut gives 42), the volume within 1e-6 (OCCT's sections, recorded, run 4 nm off the revolution).
#[test]
fn a_cut_by_a_revolved_arcs_spindle_torus_as_recorded() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "4361c232e43fc0c1").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let got = k::bool_corpus::Summary::of(&r);
    let want = &c.summary;
    assert!(got.valid, "valid");
    assert_eq!((got.faces, got.edges, got.vertices), (want.faces, want.edges, want.vertices));
    assert!((got.volume - want.volume).abs() <= 1e-6 * want.volume, "volume {} against {}", got.volume, want.volume);
}

/// asm-pattern-std's Extrude 11 (recorded): two parts each fused with an up-to-surface extrusion whose cylinder sectors
/// continue the parts' own round ends, one sector's frame 178 m along the axis and edges a Boolean's B-spline curves.
/// Unified, each part's sectors of one cylinder are one face, as live's 14 faces, 36 edges and 24 vertices a part.
#[test]
fn an_extrusions_cylinder_sectors_merge_with_the_parts_own_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "e8447726ce927741").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse");
    let u = k::unify_same_domain(&r.shape).expect("the unify").shape;
    assert!(u.is_valid(), "valid");
    let solids = u.sub_shapes(k::ShapeType::Solid);
    assert_eq!(solids.len(), 2, "two parts");
    for s in &solids {
        assert_eq!((s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex)), (14, 36, 24), "live's faces, edges, vertices");
    }
    let (v, w) = (u.volume().unwrap(), r.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against the fuse's {w}");
}

/// cf-snap-hook's rounds at its four pegs' bases (recorded): each round's ring fused to the plate (glued, op_boolean's
/// scaled inputs), its inner face on the peg's revolved face and its edge there a full circle from the peg's seam. As
/// OCCT's (it declined "an edge on another argument's free-form face"), its history too: on scaled copies OCCT has the
/// plate's untouched faces, edges and vertices Modified.
#[test]
fn rounds_fused_onto_revolved_pegs_as_occt() {
    valid_as_occt("091580a4fbed1e01", 1e-9);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "091580a4fbed1e01").expect("the recorded case");
    let history = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse");
        k::set_rust_boolean(None);
        let mut v: Vec<String> = r.history.records.iter().map(|h| format!("{} {:?}{} {:?}", h.arg, h.input_kind, h.input_index, h.relation)).collect();
        v.sort();
        v
    };
    k::set_rust_boolean_only(true);
    let ours = history(true);
    k::set_rust_boolean_only(false);
    assert_eq!(ours, history(false));
}

/// The same pegs turned by a cut (recorded, Fillet 5): each tool's ring between the peg's cylinder and its revolved
/// profile, the tool's circle at the top merged with the plate's going the other way round. As OCCT's (it declined
/// "a non-manifold result": the revolved face's loop ran the plate's way).
#[test]
fn pegs_cut_to_revolved_profiles_as_occt() {
    valid_as_occt("c22ea361e07d301a", 1e-9);
}

/// A Shell's slab fuse of 23 tools (shfall a7ab967d, recorded): coincident planar faces of two tools on y = 0, the
/// later one's kept as OCCT's fuse of several tools keeps it (brep_replay's reference). The earlier one's plane left an
/// extra vertex on the straight edge along y 0, z 6 after the merge (P1 SHFALL-A7AB-EXTRA-VERTEX; OCCT through
/// op_boolean's own path leaves it too). Ours: valid, OCCT's counts and volume, and after unify_same_domain no vertex left
/// at (-2, 0, 6) mm, 51 edges.
#[test]
fn a_slab_fuse_merges_its_corner_edge_whole() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "a7ab967d0e6d4517").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's").shape;
    k::set_rust_boolean(None);
    assert!(r.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r), counts(&o));
    let (v, w) = (r.volume().unwrap(), o.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
    let u = k::unify_same_domain(&r).unwrap().shape;
    assert_eq!(counts(&u), [22, 51, 33], "after the merge");
    let split = u.sub_shapes(k::ShapeType::Vertex).iter().any(|v| v.vertex_point().is_ok_and(|p| (p - DVec3::new(-0.002, 0.0, 0.006)).length() < 1e-7));
    assert!(!split, "the corner along y 0, z 6 split at x -2 mm");
}

/// cf-surface-pattern's Surface Pattern 3 (recorded): 85 spheres cut from a 7-face curved part. OCCT's sections of the
/// spheres with the part's B-spline faces are up to 0.24 mm off them (its result invalid: six pieces, one inside out);
/// ours refined onto both faces, and the triangles of a few hundredths of a millimetre where three sections cross
/// classified from their neighbours. Ours: valid, and at 2000 points (seeded) in the part's box inside exactly where
/// the point is in the part and in no sphere.
#[test]
#[ignore = "T2: 85 sphere sections and 2000 classified points (~20 s release)"]
fn spheres_cut_from_a_curved_part_as_its_points_say() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "990256f0cd39b8eb").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(r.is_valid());
    let spheres: Vec<(DVec3, f64)> = c.tools.iter().flat_map(|t| t.faces()).filter_map(|f| match f.face_surface() {
        Ok(k::Surface::Sphere { center, radius, .. }) => Some((center, radius)),
        _ => None,
    }).collect();
    assert_eq!(spheres.len(), 85);
    let t = &c.objects[0];
    let b = t.bounding_box(true).unwrap();
    let mut seed: u64 = 12345;
    let mut rnd = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..2000 {
        let q = DVec3::new(b.min.x + (b.max.x - b.min.x) * rnd(), b.min.y + (b.max.y - b.min.y) * rnd(), b.min.z + (b.max.z - b.min.z) * rnd());
        let want = matches!(t.classify_point(q, 1e-7), Ok(k::PointClass::Inside)) && spheres.iter().all(|&(c, r)| (q - c).length() >= r);
        assert_eq!(matches!(r.classify_point(q, 1e-7), Ok(k::PointClass::Inside)), want, "at {:.3?} mm", q * 1e3);
    }
}

/// A 0.4 mm round touching a Ø46 mm tube's wall from inside all round (a user's rib rounds: a torus coaxial with the
/// cylinder, R + r its radius to 2e-14 m): the two meet along the one circle they touch, noshape's own section (OCCT's
/// marching took 4.9 s a pair on Windows there and broke the circle into five pieces). Fused, the tube; cut, the
/// tube less the round; both valid, as OCCT's own sections give them.
#[test]
fn a_round_touching_a_coaxial_tube_meets_it_along_one_circle() {
    let _ = k::set_working_scale(1000.0);
    let (r, h, big, small) = (0.023 - 1.7e-14, 0.04, 0.0226, 0.0004);
    let tube = k::make_cylinder(&k::Plane::new(DVec3::ZERO, DVec3::Y, DVec3::Z), r, h, TAU).unwrap();
    let round = k::make_torus(&k::Plane::new(DVec3::new(0.0, 0.02, 0.0), DVec3::Y, DVec3::Z), big, small, TAU).unwrap();
    let tube_v = std::f64::consts::PI * r * r * h;
    let round_v = 2.0 * std::f64::consts::PI * std::f64::consts::PI * big * small * small;
    for (op, counts, volume) in [(k::BooleanOp::Fuse, [4, 5, 3], tube_v), (k::BooleanOp::Cut, [5, 6, 3], tube_v - round_v)] {
        let out = k::boolean(op, std::slice::from_ref(&tube), std::slice::from_ref(&round), &k::BooleanOptions::default()).unwrap().shape;
        assert!(out.is_valid(), "{op:?}");
        assert_eq!([k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| out.count(t)), counts, "{op:?}");
        let v = out.volume().unwrap();
        assert!((v - volume).abs() <= 1e-6 * volume, "{op:?}: {v} against {volume}");
    }
}

/// A body standing on a base of revolution (a Mac mini body on its base): the base's bottom round, a torus 1 mm high,
/// stays as it was, though a box of its samples grown by a tenth of its size reached the body 5 mm above (it declined
/// "no point inside a face piece"; a curved face's box is now within its control points' hull): noshape's Boolean takes
/// the fuse, OCCT's result.
#[test]
fn a_body_standing_on_a_curved_base_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |r: f64, z: f64| DVec3::new(r, 0.0, z) * mm;
    let line = |a: DVec3, b: DVec3| k::make_bspline(&[a, b], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let side = k::make_bspline(&[p(20.0, 0.0), p(26.0, 2.0), p(22.0, 4.0), p(15.0, 5.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let wire = k::make_wire(&[line(p(0.0, 0.0), p(20.0, 0.0)), side, line(p(15.0, 5.0), p(0.0, 5.0)), line(p(0.0, 5.0), p(0.0, 0.0))]).unwrap();
    let base = k::revolve(&k::make_face_from_wire(&wire, true).unwrap(), DVec3::ZERO, DVec3::Z, TAU).unwrap().shape;
    let bottom: Vec<k::Shape> = base.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Circle { radius, .. } if (radius - 20.0 * mm).abs() < 1e-9))).collect();
    assert_eq!(bottom.len(), 1, "the base's bottom edge");
    let base = k::fillet(&base, &bottom, 1.0 * mm).unwrap().shape;
    let body = k::make_box_corners(DVec3::new(-30.0, -30.0, 5.0) * mm, DVec3::new(30.0, 30.0, 15.0) * mm).unwrap();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&body), std::slice::from_ref(&base), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&body), std::slice::from_ref(&base), &k::BooleanOptions::default()).unwrap();
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    assert_eq!(k::bool_corpus::Summary::of(&r).differences(&k::bool_corpus::Summary::of(&o)), Vec::<String>::new());
}

/// A part whose edges are offset curves (a profile offset inwards, as Move face's of a hat's legs on an imported Mac
/// mini's corners: six of its Booleans declined "a curved edge" and went to OCCT) fused with a box across it: the
/// offset curves a B-spline through them at their own parameters (fitted a span of their basis at a time), noshape's
/// Boolean takes the fuse, OCCT's result (equivalent), the edges it keeps still offset curves.
#[test]
fn offset_curve_edges_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec3::new(x, y, 0.0) * mm;
    let side = k::make_bspline(&[p(0.0, 0.0), p(2.0, 6.0), p(8.0, 9.0), p(14.0, 6.0), p(20.0, 0.0)], None, &[0.0, 0.5, 1.0], &[4, 1, 4], 3, false).unwrap();
    let base = k::make_bspline(&[p(20.0, 0.0), p(0.0, 0.0)], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let face = k::make_face_from_wire(&k::make_wire(&[side, base]).unwrap(), true).unwrap();
    let inner = k::offset_wire_2d(&face, -mm, k::JoinType::Arc, false).unwrap();
    let moved = k::extrude(&k::make_face_from_wire(&inner, true).unwrap(), DVec3::Z * 10.0 * mm).unwrap().shape;
    let offsets = |s: &k::Shape| s.edges().iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Offset))).count();
    assert!(offsets(&moved) > 0, "Move face's offset curves");
    let cutter = k::make_box_corners(DVec3::new(8.0, -5.0, 4.0) * mm, DVec3::new(30.0, 20.0, 20.0) * mm).unwrap();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&moved), std::slice::from_ref(&cutter), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&moved), std::slice::from_ref(&cutter), &k::BooleanOptions::default()).unwrap();
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    // (Its section with the box's floor is the offset profile there exactly, through the curve's B-spline within 1e-9 m;
    // OCCT's is marched: the volumes agree to the faces' area times 1e-7, as brep_replay's equivalent results.)
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-7 * o.shape.area().unwrap(), "volume {v} against OCCT's {w}");
    assert_eq!(offsets(&r.shape), offsets(&o.shape), "the offset curves kept");
}

/// A cut whose part has an arc shorter than the tolerance between two vertices (recorded, bool-corpus): noshape's
/// Boolean takes it, the arc straight between its vertices inside it (it declined "a tiny arc"), OCCT's result and
/// history.
#[test]
fn an_arc_shorter_than_the_tolerance_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "175cf82eaa55aca3").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert_eq!(k::bool_corpus::Summary::of(&r).differences(&c.summary), Vec::<String>::new());
}

/// learning-center-michael's Fillet 2 (recorded: a part cut by its hole rims' rings, tori, round a box's corners):
/// OCCT's section of a round and a ring, both tangent to the top plane at a corner, runs 8 um out over the round's
/// straight edge for its last 23 um and back into the corner (OCCT's own curve on the round hooks so too). No vertex
/// there, as OCCT's (its curve's start merged into the crossing 0.7 um on, OCCT's pave): noshape's Boolean takes the
/// cut ("a non-manifold result" before), OCCT's result and history.
#[test]
fn a_section_hooking_over_an_edge_into_a_corner_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "41701bb23cc08305").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    k::set_rust_boolean(None);
    // (The history's hash rounds centroids: each record's input and relation instead, as OCCT's.)
    let mut d = k::bool_corpus::Summary::of(&r).differences(&k::bool_corpus::Summary::of(&o));
    d.retain(|x| x != "history differs");
    assert_eq!(d, Vec::<String>::new());
    let records = |x: &k::OpResult| {
        let mut v: Vec<String> = x.history.records.iter().map(|h| format!("{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).collect();
        v.sort();
        v
    };
    assert_eq!(records(&r), records(&o));
}

/// learning-center-michael's Fillet 2, its second cut (recorded): the part less its hole rims' rings (tori) and the
/// mitres' balls (a box less a sphere, the sphere's pole at the corner, its equator ending on the sphere's seam).
/// noshape's Boolean takes the cut (`fillet_by_tools` now asks it first, not OCCT straight away), OCCT's result and
/// history.
#[test]
fn a_fillets_ball_and_ring_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "f71e381ddc082e34").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    k::set_rust_boolean(None);
    let mut d = k::bool_corpus::Summary::of(&r).differences(&k::bool_corpus::Summary::of(&o));
    d.retain(|x| x != "history differs");
    assert_eq!(d, Vec::<String>::new());
    let records = |x: &k::OpResult| {
        let mut v: Vec<String> = x.history.records.iter().map(|h| format!("{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).collect();
        v.sort();
        v
    };
    assert_eq!(records(&r), records(&o));
}

/// c2-impeller-loft's flange fuse (recorded): the Shell's offset wall carries two edges inside it, apart from each
/// other. In one wire they were BRepCheck's NotConnected, the face unorientable ("an invalid result", and the part
/// studio's later fuses of the feature then went straight to OCCT). A wire each: noshape's Boolean takes the fuse,
/// valid, OCCT's result and history.
#[test]
fn a_face_with_two_edges_inside_it_apart_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "1556cc26fa37b9d7").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    k::set_rust_boolean(None);
    let mut d = k::bool_corpus::Summary::of(&r).differences(&k::bool_corpus::Summary::of(&o));
    d.retain(|x| x != "history differs");
    assert_eq!(d, Vec::<String>::new());
    let records = |x: &k::OpResult| {
        let mut v: Vec<String> = x.history.records.iter().map(|h| format!("{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).collect();
        v.sort();
        v
    };
    assert_eq!(records(&r), records(&o));
}

/// c2-fan-blade-sweep's Sweep 1: a helical thread whose base runs 0.1 mm inside the bolt's 3 mm shaft. OCCT's section
/// of the shaft's cylinder with each flank stopped at its last crossing of the seam, a turn short of the shaft's end,
/// so OCCT's common came out empty and its fuse two solids. Asked again of a cylinder long enough to hold the flank, the
/// sections reach the end: noshape's Boolean fuses them as live (one Bolt, 2,156.42 mm3, overlap 26.27 mm3).
#[test]
fn a_thread_sunk_into_a_shaft_fuses_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let read = |n: &str| k::read_step(&dir.join(n), k::LengthUnit::Meter).expect("the STEP").remove(0).shape;
    let (bolt, thread) = (read("fan-blade-bolt.step"), read("fan-blade-thread.step"));
    let mm3 = |s: &k::Shape| s.volume().unwrap() * 1e9;
    k::set_rust_boolean_only(true);
    let fuse = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&bolt), std::slice::from_ref(&thread), &k::BooleanOptions::default());
    let common = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&bolt), std::slice::from_ref(&thread), &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let (fuse, common) = (fuse.unwrap_or_else(|e| panic!("declined: {why} ({e})")), common.unwrap_or_else(|e| panic!("declined: {why} ({e})")));
    assert!(fuse.shape.is_valid());
    assert_eq!(fuse.shape.count(k::ShapeType::Solid), 1);
    assert!((mm3(&fuse.shape) - 2156.42).abs() < 0.1, "fuse {} mm3, live 2156.42", mm3(&fuse.shape));
    assert!((mm3(&common.shape) - 26.27).abs() < 0.1, "overlap {} mm3, live 26.27", mm3(&common.shape));
}

/// c2-rings-loft's Circular pattern 1 (recorded): 8 ring copies fused onto the ring with checked glue. They reach into
/// it and overlap one another too, so trimmed by it they still don't just touch: OCCT's fuse_trimmed fails there and
/// OCCT runs the plain fuse. So does noshape's Boolean now (it went to OCCT): OCCT's counts, volume and history.
#[test]
fn pattern_copies_overlapping_one_another_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "1b9ae499ee4c1570").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    k::set_rust_boolean(None);
    let counts = |s: &k::Shape| [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-7 * o.shape.area().unwrap(), "volume {v} against OCCT's {w}");
    let records = |x: &k::OpResult| {
        let mut v: Vec<String> = x.history.records.iter().map(|h| format!("{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).collect();
        v.sort();
        v
    };
    assert_eq!(records(&r), records(&o));
}

/// cf-surface-pattern's Surface Pattern 3 (recorded: a part cut by 85 stamp bodies): near a target's vertex of 4.9 um
/// a tool's face has two sections between the same two vertices, 2-6 um apart (with the target's face and with another
/// tool's): one edge within both curves' errors and the vertices' tolerance, as OCCT's existing pave block (left as two,
/// a sliver lens became slits inside one piece that spanned another tool's boundary: "a non-manifold result").
/// noshape's Boolean takes the cut: valid, one solid, OCCT's faces, the volume to its area times 1e-7.
#[test]
#[ignore = "T2: an 85-tool cut, 2-8 s"]
fn sections_between_the_same_vertices_within_their_errors_are_one() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "7ecd5a8b6e7c4f6b").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.count(k::ShapeType::Solid), 1);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// A cut of a Shell's slabs (recorded): a section leaves a vertex of a free-form face nearly tangent to two of its arcs
/// and runs within the tolerance of each for 5 um; where they part is no vertex (OCCT's pave is the vertex alone).
/// noshape's Boolean takes the cut with OCCT's recorded counts and volume (to its area times 1e-7).
#[test]
fn a_section_leaving_a_vertex_along_an_arc_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "29f3147a12e35a8e").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// A fuse in a ring's pattern (c2-rings-loft's Circular pattern 2, recorded): an arc of a free-form face, split by the
/// tool, ends on the face's seam; its last piece's curve on the face ran back to the arc's start (its end's place
/// taken on the seam's other side), so two curves left a vertex one way and a face was lost. Its ends are the edge's
/// own parameters: noshape's Boolean takes the fuse, OCCT's result (its counts, the volume to its area times 1e-7).
#[test]
fn an_arc_ending_on_a_seam_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "e31206c047fd9e14").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert!(r.shape.is_valid());
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-7 * o.shape.area().unwrap(), "volume {v} against OCCT's {w}");
}

/// A box cut by four variable rounds (c2-tpd-fillet-variable's Fillet 1, recorded): each round's arcs against the box's
/// planes, its ends lying in them and its sides tangent to them, sections noshape's own and exact (OCCT marched 62 such
/// pairs at 12 ms each): the cut as OCCT's, its counts, its volume to its area times 1e-7.
#[test]
fn variable_rounds_against_a_boxs_planes_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "f735e4f9be568ce0").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// c2-rings-loft's Circular pattern 2: eight blocks of planes fused onto a ring of tori, each plane against a torus
/// face sectioned on noshape's own (the tube's circle met at each angle round the axis: OCCT's marching was most of the
/// fuse), the result as OCCT's.
#[test]
fn prongs_fused_onto_a_rings_tori_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "9be424409871783b").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// c2-config-parts-sprockets' Circular pattern 1: a sprocket's disc, its rim rounded by torus faces, cut by 15 tooth gaps
/// whose cylinders run along the tori's axis, each such pair sectioned on noshape's own (OCCT's marching was most of
/// the cut): the result as OCCT's once unified (OCCT's marching splits four of its sections in two: 8 more vertices
/// between the same two faces, which the pattern's unify joins).
#[test]
fn a_sprockets_tooth_gaps_cut_through_its_rounded_rim_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "28812809b9ec0a38").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let points = |s: &k::Shape| s.vertices().iter().map(|v| v.vertex_point().unwrap()).collect::<Vec<_>>();
    let theirs = points(&occt.shape);
    assert!(points(&r.shape).iter().all(|p| theirs.iter().any(|q| (*q - *p).length() <= 1e-7)), "a vertex OCCT's result hasn't");
    let (r, occt) = (k::unify_same_domain(&r.shape).unwrap().shape, k::unify_same_domain(&occt.shape).unwrap().shape);
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&r), counts(&occt));
    let (v, vo) = (r.volume().unwrap(), occt.volume().unwrap());
    assert!((v - vo).abs() <= 1e-7 * r.area().unwrap(), "volume {v} against OCCT's {vo}");
}

/// c2-config-parts-nuts' Sweep 1: the thread cut out of the nut, its 7-turn B-spline faces against the nut's chamfer
/// cones and rounds (40 pairs with no section, each ~7 ms of OCCT's marching before, now proved apart by their hulls'
/// pieces in the cones' and tori's axis frames): ours, as recorded before (OCCT's own differs from live).
#[test]
fn a_nuts_thread_cut_keeps_its_result_with_its_chamfers_proved_apart() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "2c326fc9abc73f28").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&r.shape), (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "volume {v} against {}", c.summary.volume);
}

/// Parts of one torus fused (as a private document's rib ends): a half ring and a quarter of it, their torus faces one
/// surface whose faces' own parameters hold different parts of it ("a piece's point on another solid's face" before),
/// the quarter's end circle lying on the half's torus face across that face's seam ("an edge on another argument's
/// free-form face" before): ours, as OCCT's.
#[test]
fn parts_of_one_torus_fused_as_occt() {
    let o = DVec3::new(0.0, 0.0108, 0.04);
    let half = k::make_torus(&k::Plane::new(o, DVec3::NEG_Y, DVec3::X), 0.0226, 0.0004, std::f64::consts::PI).unwrap();
    // (The quarter from the half's start, and turned a fifth of a turn on: its own parameters start inside the half.)
    for turn in [0.0, 0.2 * std::f64::consts::PI] {
        let x = DVec3::new(turn.cos(), 0.0, turn.sin());
        let quarter = k::make_torus(&k::Plane::new(o, DVec3::NEG_Y, x), 0.0226, 0.0004, std::f64::consts::FRAC_PI_2).unwrap();
        let opts = k::BooleanOptions::default();
        k::set_rust_boolean_only(true);
        let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&half), std::slice::from_ref(&quarter), &opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("turned {turn}: noshape's Boolean declined: {why} ({e})"));
        k::set_rust_boolean(Some(false));
        let occt = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&half), &[quarter], &opts).unwrap();
        k::set_rust_boolean(None);
        assert!(r.shape.is_valid());
        let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
        assert_eq!(counts(&r.shape), counts(&occt.shape), "turned {turn}");
        let (v, vo) = (r.shape.volume().unwrap(), occt.shape.volume().unwrap());
        assert!((v - vo).abs() <= 1e-7 * r.shape.area().unwrap(), "turned {turn}: volume {v} against OCCT's {vo}");
    }
}

/// A straight half-round rib fused onto the end of a half ring (a private document's rib pattern): the rib's end arc
/// lies on the ring's torus face, across that face's seam, its middle point exactly on it ("an edge on another
/// argument's free-form face" before: the seam's crossing missed): ours, as OCCT's.
#[test]
fn a_rib_fused_onto_a_rings_end_across_its_seam_as_occt() {
    let o = DVec3::new(0.0, 0.0084, 0.04);
    let ring = k::make_torus(&k::Plane::new(o, DVec3::NEG_Y, DVec3::X), 0.0226, 0.0004, std::f64::consts::PI).unwrap();
    let c = DVec3::new(-0.0226, 0.0084, 0.04);
    let arc = k::make_arc(c, DVec3::Z, DVec3::NEG_X, 0.0004, -std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2).unwrap();
    let line = k::make_line(c - DVec3::Y * 0.0004, c + DVec3::Y * 0.0004).unwrap();
    let face = k::make_face_from_wire(&k::make_wire(&[arc, line]).unwrap(), true).unwrap();
    let rib = k::extrude(&face, DVec3::new(0.0, 0.0, -0.005)).unwrap().shape;
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&rib), std::slice::from_ref(&ring), &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Fuse, &[rib], &[ring], &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&r.shape), counts(&occt.shape));
    let (v, vo) = (r.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - vo).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {vo}");
}

/// A spring's wire fused with its mirror image (c2-extension-spring's Mirror 1, recorded): their swept faces meet
/// tangent across the 1 mm edge on the mirror plane, where OCCT's sections are seven lines 2-4 um apart along it (each
/// 100 tolerances long, corner to corner: "a short section from a corner" before). Sections along an edge of both faces
/// are that edge: the fuse ours, as OCCT's, its counts, its volume to its area times 1e-7.
#[test]
fn a_wire_fused_with_its_mirror_image_across_their_tangent_edge_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "84884726765ed48b").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = (r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge), r.shape.count(k::ShapeType::Vertex));
    assert_eq!(counts, (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * r.shape.area().unwrap(), "volume {v} against OCCT's {}", c.summary.volume);
}

/// Fuses of sheets that are shells (parity documents' and the corpus's, recorded): OCCT's result keeps each input
/// shell's pieces in shells, a shell per connected group (BOPAlgo_BOP::BuildShape); ours builds them so ("a sheet
/// of shells" before): the same counts, shells and faces turned as OCCT's. cf-setback-fillet's corner patch takes the
/// fillet's arcs, its own edges' curves on it 40 um off them: an invalid result's tolerances corrected as OCCT's
/// builder ends (CorrectTolerances), then valid.
#[test]
fn sheets_of_shells_fused_into_shells_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let shells = |s: &k::Shape| {
        let mut v: Vec<(k::ShapeType, usize, usize)> = s
            .children()
            .iter()
            .map(|c| {
                let f = c.sub_shapes(k::ShapeType::Face);
                (c.shape_type(), f.len(), f.iter().filter(|f| f.orientation() == k::Orientation::Reversed).count())
            })
            .collect();
        v.sort_unstable();
        v
    };
    for name in ["f86094f20fca17ec", "00e97ff4a645b20f", "58750beef4286269"] {
        let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})"));
        k::set_rust_boolean(Some(false));
        let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
        k::set_rust_boolean(None);
        assert!(r.shape.is_valid(), "{name}: noshape's result invalid");
        let counts = |s: &k::Shape| [k::ShapeType::Shell, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
        assert_eq!(counts(&r.shape), counts(&o.shape), "{name}: shells, faces, edges, vertices");
        assert_eq!(shells(&r.shape), shells(&o.shape), "{name}: shells' faces and those reversed");
    }
}

/// c2-rings-loft's slots cut across its ring's 1 mm wall and its rounds (3 of them, recorded): their planes
/// lie nearly along the rounds' arcs, so a section crosses a round within one of the exact plane / round sections'
/// samples, or caps a fold between two (it found none, and ours declined "a non-manifold result": the 51-slot cut 5 s
/// on OCCT). Such a pair is OCCT's section now; the cut ours, as OCCT's. (Its volume 474.543498 mm³ with the planes'
/// sections ours, the same fitted within 1e-7 to 1e-10; OCCT's sections' approximation gives 474.5435035, 1.2e-8 off.)
#[test]
fn slots_across_a_rings_rounds_cut_as_occt() {
    valid_as_occt("d3b24561b7688e74", 2e-8);
}

/// cf-fill-pattern's probes (recorded, 140 of them): an instance's circle in common with a boundary's line, edges
/// alone, crossing at points: OCCT's common is empty, every input edge and vertex removed. Ours the same, without
/// OCCT ("an argument without solids" before).
#[test]
fn a_circle_and_a_line_crossing_have_no_common() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "00d2e5fe3c9f93b0").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert_eq!(k::bool_corpus::Summary::of(&r), c.summary, "OCCT's result and history");
}

/// Sheet metal's coplanar sheets (c2-sm-corner-break, recorded): a flat face fused with three strips lying 0.86 mm
/// over its edge, unified into one face; and a flat face in common with a box whose face it lies on. Coinciding pieces
/// are OCCT's same-domain faces ("coplanar sheets" before): the same counts as OCCT's.
#[test]
fn coplanar_sheets_fused_and_on_a_box_as_occt() {
    valid_as_occt("05812712d8ae43d8", 1e-9);
    valid_as_occt("040e7d4edf9355a0", 1e-9);
}

/// asm-hand-drill-pinslot's Sweep 1 (recorded): a thread swept along a helix with Add into its shaft, its inner face a
/// B-spline on the shaft's r 4.1 mm cylinder. OCCT's plain fuse cut the shaft in three (invalid); again with glue for
/// touching shapes it is one valid solid as live's (4896.29 mm³; ours 4896.37, the two volumes' sum).
#[test]
#[ignore = "T2: OCCT's fuses of the 20-turn thread take ~12 s"]
fn a_thread_on_its_shafts_cylinder_fuses_into_one_solid() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "d70c6b5d26213daf").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse");
    assert_eq!(r.shape.count(k::ShapeType::Solid), 1, "one solid");
    assert!(r.shape.is_valid(), "valid");
    let v = r.shape.volume().unwrap() * 1e9;
    assert!((v - 4896.29).abs() <= 0.2, "volume {v} mm³ against live's 4896.29");
}

/// c2-config-parts-nuts' Sweep 1 (tests/data/thread: the nut's blank and core's thread, a cylinder face per turn): one
/// turn's helices fall 2.6e-8 rad short of a whole turn. That gap was taken for the face's start, both its rulings fell
/// on one side, and the bore's strip between turns was swallowed (non-manifold). Ours valid, 42 faces (OCCT's invalid).
#[test]
fn a_nuts_thread_turns_cut_its_bore_between_them() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/thread");
    let blank = k::read_brep(&dir.join("nut-blank.brep")).expect("the blank");
    let thread = k::read_brep(&dir.join("nut-thread-turns.brep")).expect("the thread");
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, &[blank], &[thread], &k::BooleanOptions::default());
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let s = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(s.is_valid(), "valid");
    assert_eq!((s.solids().len(), s.count(k::ShapeType::Face)), (1, 42));
    assert!(s.edge_faces().unwrap().iter().all(|f| f.len() <= 2), "manifold");
    let v = s.volume().unwrap() * 1e9;
    assert!((v - 135.267625).abs() <= 1e-4, "volume {v} mm³");
}

/// asm-bjr-config st-5d8bc1's Extrude 55 (recorded, two of its 130 up-to letters fused into the vanity plate): a
/// letter's rim, an ellipse on the plate's round hole, runs across the hole's seam; split there as a circle's is ("an
/// ellipse across a cylinder's seam" before). OCCT's volume and counts.
#[test]
fn a_letters_ellipse_across_a_holes_seam_fused_as_occt() {
    as_recorded("b4090756879b0e47");
}

/// The same plate with two up-to wedges far apart on its tilted plane and sketch plane (recorded): a wedge's 0.3 mm
/// triangle under the plate's 11 um tolerance, its region's point moved deeper landed outside the face's bound ("a face
/// lost"); kept where it was, in it. OCCT's volume and counts.
#[test]
fn a_tiny_wedge_face_under_a_tolerant_plate_fused_as_occt() {
    as_recorded("aa98f49ccc3b40f2");
}

/// asm-hand-drill-pinslot's e53bba Extrude 9 (recorded, with Extrude 8's end merged into its band): the unify joins the
/// r12.07 band and its end round onto one face, the end across the band's seam angle; OCCT's merge kept the end's arc as
/// that face's seam, a closed edge along a circle (noshape's Boolean then declined the part, "a seam off a ruling", and
/// OCCT's next fuse came out invalid). The seam moves to a plain stretch of the band: no arc used twice, valid, 202 faces.
#[test]
fn a_band_merged_round_onto_its_end_has_a_straight_seam() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "057b2c9828530384").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse").shape;
    let u = k::unify_same_domain(&r).expect("the unify").shape;
    assert!(u.is_valid());
    assert_eq!(u.faces().len(), 202);
    let b = k::brep_body(&u).expect("a body of ours");
    for (fi, f) in b.faces.iter().enumerate() {
        let mut uses = std::collections::HashMap::new();
        for x in f.loops.iter().flatten() {
            *uses.entry(x.edge).or_insert(0) += 1;
        }
        for (&e, &n) in &uses {
            assert!(n < 2 || matches!(b.edges[e as usize].curve, noshape_brep::Curve::Line), "face {fi} uses curved edge {e} twice");
        }
    }
}

/// asm-hand-drill-pinslot's e53bba Extrude 11 (recorded): an up-to extrude's tool ending on the part's own cylinder, 3 of
/// its 14 mm³ inside the part. OCCT's plain fuse is invalid there, and its glue for touching shapes added the whole
/// tool (2780.97 mm³ for 2777.99; the volumes add up): that fallback is only taken where the tool's points are on or
/// outside the part.
#[test]
fn a_tool_reaching_into_the_part_is_not_glued_on() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "b23b1d286fe7d731").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    assert_ne!(k::last_boolean_path(), "occt_glued");
    if let Ok(r) = r {
        let v = r.shape.volume().unwrap_or(0.0) * 1e9;
        assert!(!(r.shape.is_valid() && (v - 2780.97).abs() < 0.01), "the whole tool added: {v} mm³");
    }
}

/// c2-hunting-knife's Chamfer 1 cut (recorded): two chamfer tools along the blade's edge, end to end, their B-spline
/// faces all but tangent to the blade's grind face. Tool 0's edge lies on that face within 0.4 um but runs on past the
/// blade's tip (0.2 mm off the surface there); OCCT's sections of the tool's faces with it come in pieces with gaps.
/// Ours takes the edge as on the face up to where it leaves it, and the sections along it as that edge: the same faces
/// and volume as OCCT's, two vertices fewer (OCCT's ends of its section pieces; the feature matches live either way).
#[test]
fn a_chamfer_tool_along_a_blades_face_cuts_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "343b971ef15af720").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "valid");
    assert_eq!(r.shape.count(k::ShapeType::Face), o.shape.count(k::ShapeType::Face), "faces");
    assert_eq!(r.shape.count(k::ShapeType::Vertex) + 2, o.shape.count(k::ShapeType::Vertex), "vertices");
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-7 * w, "volume {v} against OCCT's {w}");
}

/// cf-setback-fillet's corner patch fused onto the part: OCCT's section runs 0.46 um from the patch's edge, which lies
/// on the other face's surface all along there (OCCT's edge on that face, no touching point): no vertex in OCCT's
/// result, so it isn't "a section touching a face's boundary" but ours, as OCCT's.
#[test]
fn a_section_beside_an_edge_lying_on_the_other_face_fused_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "a00aec8a0f783a25").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Solid, k::ShapeType::Shell, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape), "solids, shells, faces, edges, vertices");
    let volume = |s: &k::Shape| k::volume_properties(s).unwrap().mass;
    let (vr, vo) = (volume(&r.shape), volume(&o.shape));
    assert!((vr - vo).abs() <= 1e-9 * vo.abs(), "volume {vr} against OCCT's {vo}");
}

/// A parity model's fuse of a part with ten tools: three tool planes tilted from the part's by up to 8e-5 rad and
/// within the tolerance of them over their faces' box: coincident faces, as OCCT's, not a section line along them.
#[test]
fn nearly_parallel_planes_within_tolerance_coincident_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "662e373b7d0bcf1d").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Solid, k::ShapeType::Shell, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape), "solids, shells, faces, edges, vertices");
    let volume = |s: &k::Shape| k::volume_properties(s).unwrap().mass;
    let (vr, vo) = (volume(&r.shape), volume(&o.shape));
    assert!((vr - vo).abs() <= 1e-7 * vo.abs(), "volume {vr} against OCCT's {vo}");
}

/// c2-sm-louver's sheet cuts: a flat tool sheet on one of the object sheet's planes, the object's other faces walls
/// whose planes the tool doesn't reach: those faces untouched, the one under the tool cut as OCCT's.
#[test]
fn a_sheet_cut_by_a_sheet_on_one_of_its_faces_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for name in ["158ea991926156d0", "d59307c67f1b5b21"] {
        let c = k::bool_corpus::load(&dir, name).expect("the recorded case");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})"));
        k::set_rust_boolean(Some(false));
        let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
        k::set_rust_boolean(None);
        let counts = |s: &k::Shape| [k::ShapeType::Shell, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
        assert_eq!(counts(&r.shape), counts(&o.shape), "{name}: shells, faces, edges, vertices");
        let area = |s: &k::Shape| k::surface_properties(s).unwrap().mass;
        let (ar, ao) = (area(&r.shape), area(&o.shape));
        assert!((ar - ao).abs() <= 1e-9 * ao, "{name}: area {ar} against OCCT's {ao}");
    }
}

/// c2-rings-loft's wedge cut (Chamfer 1): its torus faces' own extents worked out in closed form (OCCT's optimal box
/// was two thirds of the cut's time), the faces apart across a slab told as before: as OCCT's.
#[test]
fn a_rings_wedge_cut_through_its_tori_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "78cd8309c8ccd7ac").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape), "solids, faces, edges, vertices");
    let volume = |s: &k::Shape| k::volume_properties(s).unwrap().mass;
    let (vr, vo) = (volume(&r.shape), volume(&o.shape));
    assert!((vr - vo).abs() <= 1e-8 * vo.abs(), "volume {vr} against OCCT's {vo}");
}

/// c2-loft-paths' Loft 5 fuse (recorded): its loft's B-spline face boxed from its Bezier patches (OCCT's optimal box
/// searched it for 150 ms), its faces resting on the other's planes and apart across slabs told as before: as OCCT's.
#[test]
fn a_loft_fused_on_its_b_spline_faces_own_extents_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "45d0ad5e9bb13a78").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape), "solids, faces, edges, vertices");
    let volume = |s: &k::Shape| k::volume_properties(s).unwrap().mass;
    let (vr, vo) = (volume(&r.shape), volume(&o.shape));
    assert!((vr - vo).abs() <= 1e-8 * vo.abs(), "volume {vr} against OCCT's {vo}");
}

/// c2-impeller-loft's Boolean Flansch+Gehäuse (recorded): the flange, its inner wall extruded from the shell's inner
/// wall's top edge, fused with the shell. Where the shell's wall slopes away under that edge, the flange's wall stands
/// in the cavity, a strip 0.04-0.27 mm proud; live keeps it (its wall pieces and two 6.8 mm² slivers at the bottom,
/// 59,137.89 mm³). OCCT's fuse lost them (26.6 mm³ short). Ours: the flange's edge on the shell's wall is the wall's
/// own edge (2.3 um off the wall), OCCT's sections along it cut where they turn off down the walls' crossing.
#[test]
fn a_flange_drawn_from_a_shells_wall_fused_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "7519a27ac8f397d0").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(r.is_valid());
    let v = r.volume().unwrap() * 1e9;
    assert!((v - 59_137.89).abs() <= 1.0, "volume {v} mm³, live 59,137.89");
    let slivers = r.faces().iter().filter(|f| (6.0..7.5).contains(&(f.area().unwrap() * 1e6))).count();
    assert_eq!(slivers, 2, "live's two 6.8 mm² slivers");
}

/// Two imported parts stacked (c2-gamma-imported's Boolean 2, two of its 24 bodies clipped to 8 mm round a bolt hole):
/// the hole's wall in each a whole band of one cylinder, the two cylinders framed a quarter turn apart and placed by
/// their parts' locations. OCCT's fuse keeps a band each and its unify can't merge them; ours merges the two bands
/// into one face (live one face a hole): 3 cylinder faces, not 4.
#[test]
fn stacked_holes_framed_apart_unify_into_one_wall() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let pair = k::Shape::from_brep_bytes(&std::fs::read(dir.join("stacked-holes-framed-apart.brep")).unwrap()).unwrap();
    let parts = pair.children();
    k::set_rust_boolean(Some(false));
    let fused = k::boolean(k::BooleanOp::Fuse, &parts[..1], &parts[1..], &k::BooleanOptions::default());
    k::set_rust_boolean(None);
    let fused = fused.unwrap().shape;
    let u = k::unify_same_domain(&fused).unwrap().shape;
    assert!(u.is_valid());
    let cylinders = |s: &k::Shape| s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. }))).count();
    assert_eq!((cylinders(&fused), cylinders(&u)), (4, 3));
    let (v, vf) = (u.volume().unwrap(), fused.volume().unwrap());
    assert!((v - vf).abs() <= 1e-9 * vf.abs(), "volume {v} against the fuse's {vf}");
}

/// A post with a slot cut down its side whose wall lies on the post's seam (the private dock's funnel: its cable slot
/// at the seam angle), then cut again across: the wall's edge belongs on the seam's other side in the face's
/// parameters, where its loop is ("a face lost" before). Ours, as OCCT's.
#[test]
fn a_slot_wall_on_the_seam_cut_as_occt() {
    let opts = k::BooleanOptions::default();
    let post = k::make_cylinder(&k::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.016, 0.008, std::f64::consts::TAU).unwrap();
    // (The slot: x 5..20 mm, y 0..3 mm, so its wall y = 0 runs along the seam at angle 0, the face's material on the
    // seam's far side, the end of its turn.)
    let slot = k::make_box_corners(DVec3::new(0.005, 0.0, 0.0001), DVec3::new(0.02, 0.003, 0.01)).unwrap();
    k::set_rust_boolean(Some(false));
    let slotted = k::boolean(k::BooleanOp::Cut, &[post], &[slot], &opts).unwrap().shape;
    k::set_rust_boolean(None);
    // (A groove on the post's far side: the face is split, away from the seam.)
    let groove = k::make_box_corners(DVec3::new(-0.02, -0.002, 0.003), DVec3::new(-0.01, 0.002, 0.004)).unwrap();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&slotted), std::slice::from_ref(&groove), &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Cut, &[slotted], &[groove], &opts).unwrap();
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&r.shape), counts(&occt.shape));
    let (v, vo) = (r.shape.volume().unwrap(), occt.shape.volume().unwrap());
    assert!((v - vo).abs() <= 1e-9 * vo, "volume {v} against OCCT's {vo}");
}

/// c2-fan-blade-sweep's blade cut by its two bolts (recorded fb562f41): each thread root a cylinder strip between two
/// helices of a whole turn, whose angles cover the circle up to a rounding (a gap of 0 there, or one across the circle
/// on the mirrored bolt). Taken by noshape's Boolean (OCCT's took 1.1 s), as OCCT's: 64 faces, 175 edges, its volume.
#[test]
fn bolts_with_whole_turn_thread_roots_cut_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "fb562f4133ea3624").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(r.is_valid());
    assert_eq!((r.count(k::ShapeType::Face), r.count(k::ShapeType::Edge)), (64, 175));
    let v = r.volume().unwrap();
    assert!((v - 8.782836552303072e-5).abs() <= 1e-9 * v, "volume {v}, OCCT's 8.782836552303072e-5");
}

/// c2-impeller-loft's mirrored halves fused (recorded b4a6c1dc): their r 32.5 mm circle on the mirror plane is two arcs
/// in one and a whole circle in the other. The circle's piece past the free-form face ends on the face edge it leaves
/// across by that edge's own nearest point, not its curve's (an arc of the same circle is 0 from it anywhere): ours,
/// as OCCT's (1.5 s), 33 faces and 94,807.144265 mm³.
#[test]
fn mirrored_halves_sharing_a_circle_fuse_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "b4a6c1dc9b48ebea").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(r.is_valid());
    assert_eq!(r.count(k::ShapeType::Face), 33);
    let v = r.volume().unwrap() * 1e9;
    assert!((v - 94_807.144265).abs() <= 1e-4, "volume {v} mm³, OCCT's 94,807.144265");
}

/// c2-loft-paths-guides' Mirror 1 (recorded 41b45987): two lofts mirrored across x 0 fused, their caps' circle shared.
/// OCCT's sections along the circle are 0.2-2.3 um off its arcs, within their own 5.1 um tolerance: on the arcs. An arc
/// past the other half's loft face ends at that face's corner (the face's edge on the same circle is 0 from it
/// anywhere); the vertices along the arcs and caps are no edge's crossings, not generated by them. Ours, as OCCT's
/// (187 ms): its counts, volume and history.
#[test]
fn mirrored_lofts_sharing_their_caps_circle_fuse_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "41b45987b725ab31").expect("the recorded case");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid(), "noshape's result invalid");
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [27, 74, 50]);
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
    let records = |x: &k::OpResult| {
        let mut v: Vec<String> = x.history.records.iter().map(|h| format!("{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind)).collect();
        v.sort();
        v
    };
    assert_eq!(records(&r), records(&o));
}

/// c2-impeller-loft's Boolean 1 (recorded a1af84e6): the stern tube's two 0.31 mm strips and Part 3's two sides are
/// extruded from pieces of one sketch spline (and of its mirror), the tube one way and Part 3 the other. The unify after
/// the fuse makes each strip one face with its side, as live's (q2985b: JdK / JdG): two faces extruded along x, not
/// four.
#[test]
fn unify_merges_faces_extruded_from_pieces_of_one_spline() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "a1af84e65cf472ea").expect("the recorded case");
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("the fuse").shape;
    let u = k::unify_same_domain(&r).expect("the unify").shape;
    assert!(u.is_valid());
    let along_x = |s: &k::Shape| s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(k::Surface::Extrusion { direction }) if direction.x.abs() > 1.0 - 1e-9)).count();
    assert_eq!(along_x(&r), 4);
    assert_eq!(along_x(&u), 2);
}

/// Two balls cut from a ball, their centres off its axis and each other's (cf-surface-pattern's stamps: 609 sphere
/// pairs a cut, each OCCT's marching 2-4 ms): each section the circle of the two spheres, cut at either's seam, taken
/// by ours; OCCT's faces, edges, vertices and volume, the ball's less the two lenses. One circle rounds a tool's pole
/// (it crosses that sphere's seam once: one piece, a turn from there).
#[test]
fn balls_cut_from_a_ball_off_its_axis() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let frame = k::Plane::new(DVec3::ZERO, DVec3::new(0.3, 0.2, 1.0).normalize(), DVec3::new(1.0, 0.0, -0.3).normalize());
    let ball = k::make_sphere(&frame, 10.0 * mm, TAU).unwrap();
    let tools: Vec<(DVec3, f64)> = vec![(DVec3::new(12.0, 3.0, 1.0) * mm, 8.0 * mm), (DVec3::new(-9.0, -4.0, 5.0) * mm, 6.0 * mm)];
    let shapes: Vec<k::Shape> = tools.iter().map(|&(o, r)| k::make_sphere(&z_frame(o), r, TAU).unwrap()).collect();
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&ball), &shapes, &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    k::set_rust_boolean(Some(false));
    let o = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&ball), &shapes, &opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(r.shape.is_valid());
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), counts(&o.shape));
    let (ra, pi) = (10.0 * mm, std::f64::consts::PI);
    let lens = |d: f64, rb: f64| pi * (ra + rb - d).powi(2) * (d * d + 2.0 * d * rb - 3.0 * rb * rb + 2.0 * d * ra + 6.0 * ra * rb - 3.0 * ra * ra) / (12.0 * d);
    let want = 4.0 / 3.0 * pi * ra.powi(3) - tools.iter().map(|&(o, rb)| lens(o.length(), rb)).sum::<f64>();
    let (v, w) = (r.shape.volume().unwrap(), o.shape.volume().unwrap());
    assert!((v - w).abs() <= 1e-9 * w, "volume {v} against OCCT's {w}");
    // (GProp's integration over the spheres' pieces: 8.5e-9 off both ways.)
    assert!((v - want).abs() <= 2e-8 * want, "volume {v}, the ball less the lenses {want}");
}

/// The top of a ring (a torus, 27 / 14.5 mm, above z 4 mm: a round's tube without its equators, as
/// learning-center-michael's) cut by a box whose side runs along its axis off it, and by a ball on its outer equator:
/// noshape's Boolean (each section exact point by point round the axis), valid and as OCCT's.
#[test]
fn a_rings_top_cut_along_its_axis_and_by_a_ball_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let torus = k::make_torus(&z_frame(DVec3::ZERO), 0.027, 0.0145, TAU).unwrap();
    let slab = k::make_box_corners(DVec3::new(-0.05, -0.05, 0.004), DVec3::new(0.05, 0.05, 0.02)).unwrap();
    let ring = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&torus), std::slice::from_ref(&slab), &k::BooleanOptions::default()).expect("the ring's top").shape;
    let tools = [
        k::make_box_corners(DVec3::new(-0.05, 0.0205, -0.02), DVec3::new(0.05, 0.06, 0.03)).unwrap(),
        k::make_sphere(&z_frame(DVec3::new(0.0, 0.0415, 0.0)), 0.01, TAU).unwrap(),
    ];
    for tool in &tools {
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&ring), std::slice::from_ref(tool), &k::BooleanOptions::default()).expect("the cut");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "valid");
        assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "faces");
        assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "edges");
        let (v, w) = (ours.volume().unwrap(), occt.volume().unwrap());
        assert!((v - w).abs() <= 1e-6 * w, "volume {v} vs OCCT's {w}");
    }
}

/// A quadratic spline's prism (c2-rings-loft's Extrude 5: a sketch's splines extruded across the ring) cut by a big
/// cylinder lying across its direction and by a big ball, each crossing its walls midway: each ruling meets the quadric
/// at the roots of a quadratic, noshape's own sections exact point by point; the cut noshape's, valid and as OCCT's.
#[test]
fn a_spline_prism_cut_by_a_cylinder_across_it_and_by_a_ball_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec3::new(x, y, 0.0) * mm;
    let side = k::make_bspline(&[p(0.0, 0.0), p(10.0, 18.0), p(20.0, 0.0)], None, &[0.0, 1.0], &[3, 3], 2, false).unwrap();
    let base = k::make_bspline(&[p(20.0, 0.0), p(0.0, 0.0)], None, &[0.0, 1.0], &[2, 2], 1, false).unwrap();
    let face = k::make_face_from_wire(&k::make_wire(&[side, base]).unwrap(), true).unwrap();
    let prism = k::extrude(&face, DVec3::Z * 10.0 * mm).unwrap().shape;
    let tools = [
        k::make_cylinder(&k::Plane::new(DVec3::new(-5.0, 4.0, -25.0) * mm, DVec3::X, DVec3::Y), 30.0 * mm, 30.0 * mm, TAU).unwrap(),
        k::make_sphere(&z_frame(DVec3::new(10.0, 4.0, -26.0) * mm), 30.0 * mm, TAU).unwrap(),
    ];
    for tool in &tools {
        k::set_rust_boolean_only(true);
        let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&prism), std::slice::from_ref(tool), &k::BooleanOptions::default());
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let ours = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
        k::set_rust_boolean(Some(false));
        let occt = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&prism), std::slice::from_ref(tool), &k::BooleanOptions::default()).expect("OCCT's").shape;
        k::set_rust_boolean(None);
        assert!(ours.is_valid() && occt.is_valid(), "valid");
        assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "faces");
        assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "edges");
        let (v, w) = (ours.volume().unwrap(), occt.volume().unwrap());
        assert!((v - w).abs() <= 1e-6 * w, "volume {v} vs OCCT's {w}");
    }
}

/// A ring's top cut by a box whose side is drafted 3° off its axis (cf-snap-hook's drafted sides against its rounds):
/// the sections loops round the tube, each found by its angle round the tube; noshape's Boolean, valid and as OCCT's.
#[test]
fn a_rings_top_cut_by_a_side_drafted_off_its_axis_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let torus = k::make_torus(&z_frame(DVec3::ZERO), 0.027, 0.0145, TAU).unwrap();
    let slab = k::make_box_corners(DVec3::new(-0.05, -0.05, 0.004), DVec3::new(0.05, 0.05, 0.02)).unwrap();
    let ring = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&torus), std::slice::from_ref(&slab), &k::BooleanOptions::default()).expect("the ring's top").shape;
    let a = 3f64.to_radians();
    let n = DVec3::new(0.0, a.cos(), a.sin());
    let tool = k::make_box(&k::Plane::new(DVec3::new(-0.06, 0.01 - 0.05 * a.tan(), 0.05), n, DVec3::X), 0.12, 0.11, 0.06).unwrap();
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&ring), std::slice::from_ref(&tool), &k::BooleanOptions::default()).expect("the cut");
        let path = k::last_boolean_path();
        k::set_rust_boolean(None);
        (r.shape, path)
    };
    let ((ours, path), (occt, _)) = (run(true), run(false));
    assert_eq!(path, "rust", "{}", k::last_rust_decline());
    assert!(ours.is_valid() && occt.is_valid(), "valid");
    assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "faces");
    assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "edges");
    let (v, w) = (ours.volume().unwrap(), occt.volume().unwrap());
    assert!((v - w).abs() <= 1e-6 * w, "volume {v} vs OCCT's {w}");
}

/// c2-hunting-knife's Chamfer 1 cut (a recorded case): its blade faces and the chamfer's B-spline faces 21-40 um apart
/// across slanted gaps (their tolerances 0.1-5 um) are shown apart by their poles' hulls, not marched by OCCT; the
/// result is OCCT's.
#[test]
fn faces_apart_across_a_slanted_gap_cut_as_occt() {
    valid_as_occt("a3f92ad8f13ac4b1", 1e-8);
}

/// c2-config-parts-screws (recorded ba0d5547): a screw head's ring face round its socket's hex fused with six tools
/// whose arcs lie along the ring's hole, splitting it in six. The ring's point inside is taken on a ray from the rim
/// that passes through none of their vertices (through two, both arcs missed it, and the point fell in the hole: "a
/// face lost"). Ours, as OCCT's (199 ms).
#[test]
fn a_ring_whose_hole_six_tools_split_fuses_as_occt() {
    valid_as_occt("ba0d55475031e73a", 1e-9);
}

/// c2-surf-workshop-knifehandle's Fillet 3 (recorded 07e4d2ca): the blade cut by the round's cutter, whose section on a
/// cone face leaves one of the face's edges tangent to it and ends tangent to another. At both ends the two curves'
/// directions are a fit's 3e-4 rad apart, the wrong way round; ordered by where each first reaches a circle round
/// the vertex, the face keeps its two pieces ("a face lost" before). Ours, as OCCT's (Mac 64 ms, OCCT 474).
#[test]
fn a_section_tangent_to_a_face_edge_at_both_ends_cuts_as_occt() {
    valid_as_occt("07e4d2caf65fefc5", 1e-9);
}

/// c2-config-parts-screws (recorded 9031fbf1): a threaded screw cut by a drill wholly inside it under the head, and by
/// chamfers: one solid with a void. The thread's two B-spline faces wind round the shank, and their fans give the
/// screw's shell a negative volume as well as the void's; the shell whose box holds the other's is the solid's. Ours,
/// as OCCT's (176 ms).
#[test]
fn a_threaded_screw_with_a_drilled_void_cuts_as_occt() {
    valid_as_occt("9031fbf12575f4f3", 1e-7);
}

/// c2-hunting-knife's Mirror 1: the blade fused with its mirror image, a B-spline face and its image 21.6 um apart
/// across the mirror plane, their 5 um vertices 11 um apart: shown apart by the faces' own tolerances, not marched by
/// OCCT; the result is OCCT's.
#[test]
fn a_blade_and_its_mirror_image_fuse_as_occt() {
    valid_as_occt("682aa19d75e30e09", 1e-8);
}


/// A loft's B-spline side (circles of 10, 6 and 10 mm) cut by boxes whose planes cross it: noshape's Boolean (each
/// plane's sections of the side its own, fitted by least squares), valid and as OCCT's.
#[test]
fn a_lofts_side_cut_by_planes_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let ring = |z: f64, r: f64| k::make_wire(&[k::make_circle(DVec3::new(0.0, 0.0, z), DVec3::Z, r).unwrap()]).unwrap();
    let body = k::loft(&[ring(0.0, 0.010), ring(0.015, 0.006), ring(0.030, 0.010)], &k::LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
    for (lo, hi) in [(DVec3::new(-0.02, -0.02, 0.008), DVec3::new(0.003, 0.02, 0.022)), (DVec3::new(-0.004, -0.02, -0.01), DVec3::new(0.02, 0.0025, 0.012))] {
        let tool = k::make_box_corners(lo, hi).unwrap();
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&body), std::slice::from_ref(&tool), &k::BooleanOptions::default()).expect("the cut");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{lo:?}: {}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "{lo:?}: valid");
        assert_eq!(ours.count(k::ShapeType::Face), occt.count(k::ShapeType::Face), "{lo:?}: faces");
        assert_eq!(ours.count(k::ShapeType::Edge), occt.count(k::ShapeType::Edge), "{lo:?}: edges");
        let (v, w) = (ours.volume().unwrap(), occt.volume().unwrap());
        assert!((v - w).abs() <= 1e-6 * w, "{lo:?}: volume {v} vs OCCT's {w}");
    }
}

/// A recorded Boolean taken by noshape's Boolean with OCCT's faces, edges, vertices and volume (within `rel` of it: its
/// curves on free-form faces projected, OCCT's its own).
fn recorded_as_occt(hash: &str, rel: f64) {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, hash).expect("the recorded Boolean");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let counts = |k: k::ShapeType| r.shape.count(k);
    assert_eq!((counts(k::ShapeType::Face), counts(k::ShapeType::Edge), counts(k::ShapeType::Vertex)), (c.summary.faces, c.summary.edges, c.summary.vertices));
    assert!(r.shape.is_valid());
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= rel * c.summary.volume, "volume {v} vs OCCT's {}", c.summary.volume);
}

/// A thread's root strip (a B-spline 12 turns round a 4 mm bore, 5 samples a turn, 0.5 mm apart) cut where the bore's
/// end circle crosses its run-out, 44 um off the strip there (c2-config-parts-standoffs, recorded, OCCT's 889 ms):
/// points on the strip's edge found on their own turn, the circle in stretches between its crossings with the strip's
/// edges.
#[test]
fn a_thread_root_strip_cut_where_a_circle_crosses_its_run_out() {
    recorded_as_occt("dd85b48f7488742a", 1e-9);
}

/// The same thread's top end: the end face's circle grazes the run-out edge (within 0.8 um of it for 44 degrees) and
/// crosses it once, where OCCT's vertex is; no second vertex where it leaves the strip's surface beside it.
#[test]
fn a_circle_grazing_a_thread_run_out_edge_is_cut_where_it_crosses_it() {
    // (Within live's band: our cone sections lie on the thread to 1e-11 m where OCCT's walked ones are up to 1e-6 off.)
    recorded_as_occt("5608f6620712c5c8", 1e-6);
}

/// The thread's common with the part: its root strip lies on the bore, which OCCT's result keeps split at the bore's
/// seam on each turn (13 pieces); the bore's seam and end circles go into the strip stretch by stretch, between their
/// crossings with its edges (the volume within 2e-6: the stretches' curves on the strip are projected).
#[test]
fn a_thread_root_strip_on_a_bore_split_at_its_seam_each_turn() {
    recorded_as_occt("2a11cb1bac0e81cd", 2e-6);
}

/// A line's common with a solid bounded by B-spline faces and edges (recorded; OCCT's 21 ms): the line's pieces in it,
/// where it crosses those faces, as OCCT's (one edge); it declined "a line and a curved edge".
#[test]
fn a_line_through_a_free_form_solid_is_cut_as_occt() {
    recorded_as_occt("091cf0f95b46fa8a", 1e-9);
}

/// Two bolts cut from a base (c2-fan-blade-sweep's Boolean 2, recorded, OCCT's 748 ms): each bolt's 0.2 mm offset
/// thread crest, r 4.0000 to 4.0002 mm, runs through the r 4 rims of the bosses' countersinks. OCCT's sections there lie
/// within 0.2 um of the rims and its result has the rims' arcs: the rims go into the crest between their crossings
/// with its edges, at those sections' ends; the bolt's shank, cut into a helical band whose seam's line is in pieces
/// either side, keeps its angles from 0 (the volume within 1e-8: OCCT's sections on the cones are 5 um curves).
#[test]
fn a_thread_crest_through_countersink_rims_cut_as_occt() {
    recorded_as_occt("3e8c1e09636d4fd7", 1e-8);
}

/// A wedge of a cone cut into a counterbore above a bore whose seam's line is in pieces (a slot's side running along
/// it, the slot just past the seam, wider and reaching back before the seam at the bore's top), the wedge rising from
/// the bore's hole and ending at the seam's angle: it meets the bore's cylinder 1 mm above the bore's wall, outside it,
/// and nothing is removed; noshape's Boolean takes it as OCCT's (that piece of the seam's line was on the near side of
/// the bore's turn, its loop open on the far side, and the section's arc just before the seam was found inside it: it
/// declined "a section without ends"; an AppleWatchDock cut kept one face more than OCCT's).
#[test]
fn a_cone_over_a_bore_notched_at_its_seam_cuts_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let cut = |a: &k::Shape, b: &k::Shape| k::boolean(k::BooleanOp::Cut, std::slice::from_ref(a), std::slice::from_ref(b), &k::BooleanOptions::default()).unwrap().shape;
    let block = k::make_box_corners(mm(-20.0, -20.0, 0.0), mm(20.0, 20.0, 20.0)).unwrap();
    let counterbore = k::make_cylinder(&z_frame(mm(0.0, 0.0, 12.0)), 0.015, 0.009, TAU).unwrap();
    let bore = k::make_cylinder(&z_frame(mm(0.0, 0.0, -1.0)), 0.010, 0.022, TAU).unwrap();
    let slot = k::make_box_corners(mm(0.0, 0.0, 4.0), mm(25.0, 4.2, 13.0)).unwrap();
    let step = k::make_box_corners(mm(0.0, -2.2, 11.0), mm(25.0, 6.1, 13.0)).unwrap();
    k::set_rust_boolean(Some(false));
    let part = cut(&cut(&cut(&cut(&block, &counterbore), &bore), &slot), &step);
    k::set_rust_boolean(None);
    // (From 1.354 rad before the bore's seam up to it.)
    let turn: f64 = -1.354;
    let cone = k::make_cone(&k::Plane::new(mm(0.0, 0.0, 11.0), DVec3::Z, DVec3::new(turn.cos(), turn.sin(), 0.0)), 0.008, 0.014, 0.006, -turn).unwrap();
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&part), std::slice::from_ref(&cone), &k::BooleanOptions::default()).expect("the cut").shape;
        let path = (k::last_boolean_path(), k::last_rust_decline());
        k::set_rust_boolean(None);
        (r, path)
    };
    let ((ours, path), (occt, _)) = (run(true), run(false));
    assert_eq!(path.0, "rust", "{}", path.1);
    let counts = |s: &k::Shape| (s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex));
    assert_eq!(counts(&ours), counts(&occt));
    assert!(ours.is_valid());
    assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-9 * occt.volume().unwrap());
}

/// A fuse with a cylinder's face bounded by one closed B-spline round a patch of it, not going round (recorded; OCCT's
/// 87 ms): the face's angles from all those the curve passes (it declined "a cylinder face without curved edges").
#[test]
fn a_patch_of_a_cylinder_in_one_closed_curve_fuses_as_occt() {
    recorded_as_occt("34b7e564b3047b96", 1e-9);
}

/// The common of a cylinder's face and a plane's, two sheets crossing (recorded): nothing, as OCCT's (it declined
/// "sheets that meet").
#[test]
fn a_cylinder_sheet_and_a_plane_sheet_have_no_common() {
    recorded_as_occt("ec7cc4c1dd560d64", 1e-9);
}

/// A block's top rounded by a cut whose half-round hollow (r 2 mm) is tangent to the block's walls and top (recorded,
/// bool-corpus): on one end face the hollow's arc leaves the wall's end at 1e-8 - π and the wall at π, one direction;
/// that end face kept a corner piece only and the result declined "a non-manifold result".
#[test]
fn a_rounding_cut_tangent_to_a_blocks_walls_keeps_both_end_faces_as_occt() {
    recorded_as_occt("553beda0e7f5810f", 1e-9);
}

/// A Face Blend's ring round an elliptic boss fused on its plate (recorded): the ring's flat bottom a closed B-spline
/// with a seam, its inner wall the boss's copy, a closed B-spline across its seam. As OCCT's.
#[test]
fn a_blend_ring_round_an_elliptic_boss_fuses_as_occt() {
    recorded_as_occt("2284dd9ca29d00df", 1e-7);
}

/// The same with the asymmetric section (recorded): OCCT splits the ring's top edge on the boss at three points
/// nothing else is at; live keeps it whole (one closed edge, live/bool2/q-fb-ell-asym-1119; Parasolid has no seams).
/// Ours: OCCT's volume and faces, that edge in two only at the boss's and the ring's seams (as OCCT's on the other
/// sections), three edges and vertices fewer.
#[test]
fn an_asymmetric_blend_ring_keeps_its_edge_on_the_boss_whole_as_live() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "2a5740b0d124e53d").expect("the recorded Boolean");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    assert!(r.shape.is_valid());
    let counts = |k: k::ShapeType| r.shape.count(k);
    assert_eq!((counts(k::ShapeType::Face), counts(k::ShapeType::Edge), counts(k::ShapeType::Vertex)), (c.summary.faces, c.summary.edges - 3, c.summary.vertices - 3));
    let v = r.shape.volume().unwrap();
    assert!((v - c.summary.volume).abs() <= 1e-7 * c.summary.volume, "volume {v} vs OCCT's {}", c.summary.volume);
    // (The edges on the boss at z 8: two, between the seams, 51.054 mm in all.)
    let on_boss: Vec<_> = r.shape.edges().into_iter().filter_map(|e| e.edge_info().ok()).filter(|i| (i.start.z - 8e-3).abs() < 1e-9 && (i.end.z - 8e-3).abs() < 1e-9).collect();
    assert_eq!(on_boss.len(), 2, "{on_boss:?}");
    assert!((on_boss.iter().map(|i| i.length).sum::<f64>() - 51.054e-3).abs() < 1e-5);
}

/// A Shell's common (recorded): the part's B-spline arc and the rim of the tool's B-spline face are one curve (1e-17
/// apart, between the same vertices). As OCCT's: the arc whole, not split where its points fall a fraction of a
/// micrometre either side of the rim (ours made 13 vertices on each of four such arcs).
#[test]
fn an_edge_along_another_arguments_face_rim_stays_whole() {
    recorded_as_occt("f9b29e1da054394b", 1e-9);
}

/// Two plates sharing one edge, fused (recorded): they only touch along it, so OCCT keeps both solids as they were,
/// that edge shared by four faces, and every input Kept; ours did too only where nothing was shared ("a non-manifold
/// result": the shared edge was taken for one OCCT remakes).
#[test]
fn plates_sharing_an_edge_fuse_as_they_were() {
    recorded_as_occt("788f0e94f9c8c9d8", 1e-9);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "788f0e94f9c8c9d8").expect("the recorded Boolean");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    k::set_rust_boolean_only(false);
    let r = r.expect("ours");
    assert_eq!(r.shape.count(k::ShapeType::Solid), 2);
    let changed: Vec<_> = r.history.records.iter().filter(|h| h.relation != k::Relation::Kept).collect();
    assert!(changed.is_empty(), "{changed:?}");
}

/// c2-fan-blade-sweep (recorded before Boolean 2): a threaded rod whose cylinder is left as 9 strips between the
/// thread's helical cuts. They stay apart on unify: one face of them would go round 7.7 times, and the next cut on it
/// (Boolean 2's) came out OCCT's and invalid.
#[test]
fn a_threads_helical_land_stays_in_strips_on_unify() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "935abddf483b208a").expect("the recorded cut");
    let u = k::unify_same_domain(&c.objects[0]).expect("unified").shape;
    assert_eq!(u.count(k::ShapeType::Face), 25);
    for f in u.faces() {
        let b = f.uv_bounds().unwrap();
        assert!(!format!("{:?}", f.face_surface().unwrap()).starts_with("Cylinder") || b[1] - b[0] <= 2.0 * std::f64::consts::PI + 1e-6, "a face of {} turns", (b[1] - b[0]) / std::f64::consts::TAU);
    }
    let r = k::boolean(c.op, std::slice::from_ref(&u), &c.tools, &c.opts).expect("cut");
    let s = &r.shape;
    assert_eq!((s.count(k::ShapeType::Face), s.count(k::ShapeType::Edge), s.count(k::ShapeType::Vertex)), (c.summary.faces, c.summary.edges, c.summary.vertices));
    let v = s.volume().unwrap();
    assert!(s.is_valid() && (v - c.summary.volume).abs() <= 1e-9 * c.summary.volume, "volume {v}");
}

/// c2-impeller-loft's Extrude "Bohrungssitz Ansaugflansch" (recorded): 9 seats fused onto the impeller's 58-face part,
/// each seat's extruded face (z -5..0 mm) on the part's free-form wall's surface (z -4..0) and a millimetre past its
/// patch. The wall's bottom edge is imprinted on the seat's face and the coincident pieces then agree: taken by
/// noshape's Boolean, as OCCT's (97 faces; it declined "a piece's point on another solid's face", OCCT 1.8 s).
#[test]
fn impeller_seats_on_its_free_form_wall_fuse_as_occt() {
    valid_as_occt("23c0c38476a63ecf", 1e-7);
}

/// c2-impeller-loft's Boolean 3 fuse (recorded): a straight edge of the object runs on from a free-form face's edge,
/// over the face's surface 0.4 mm past the face's end, none of it in the face: noshape's Boolean takes it (it declined
/// "an edge on another argument's free-form face"), valid, OCCT's counts and volume.
#[test]
fn an_edge_over_a_free_form_surface_past_its_face_is_not_on_the_face() {
    valid_as_occt("9f5713b450447bee", 1e-7);
}

/// c2-impeller-loft's "Fillet Stevenrohr zum Halter" corner fuse (recorded): a round's edge lies on the next round's
/// surface past that face's end, touching its edge at one end only: noshape's Boolean takes it (it declined "a point
/// near two vertices"), valid, OCCT's counts and volume.
#[test]
fn an_edge_on_a_free_form_surface_beyond_its_face_is_not_in_the_face() {
    valid_as_occt("14e1533086b82c2d", 1e-7);
}

/// The same feature's fuse of its four rounds onto the body (recorded, 35 faces and four tools): a round's face on the
/// body's past its edge, a body face 2 degrees off tangent to a round's, sections reaching faces' edges along them:
/// noshape's Boolean takes it, valid, OCCT's counts, its volume within 2e-6 (OCCT 1.2-2.1 s on the Mac).
#[test]
fn halter_rounds_fused_onto_the_body() {
    valid_as_occt("ab68e0bb9994b1e9", 2e-6);
}

/// Another recording of that fuse: a round's edge lifts off the next round inside its face, 0.37 mm from the face's
/// edges; its end there is a new vertex, not one of those edges' grown to cover the gap (0.55 mm; OCCT's at most 44 um).
#[test]
fn halter_round_edge_leaving_a_round_inside_its_face() {
    let r = valid_as_occt("0386c2c03206f4f4", 2e-6);
    let worst = r.vertices().iter().map(|v| v.bounding_box(false).map_or(0.0, |b| (b.max - b.min).max_element() * 0.5)).fold(0.0, f64::max);
    assert!(worst < 1e-4, "a vertex's tolerance {worst}");
}

/// c2-genesis-trunk-hanger's fuse of a part and 30 small wedges (recorded, Fillet 1): a 0.5 mm sliver of one wedge's
/// flank lies 1.5 deg off another's face, and wedges' corners touch other wedges' walls along 0.28 mm edges: one solid
/// touching itself, those edges each in four faces of its one shell, as OCCT's.
#[test]
fn genesis_wedges_fused_touching_each_other_along_edges() {
    let r = valid_as_occt("ef2c54da896537d9", 1e-9);
    assert_eq!((r.count(k::ShapeType::Solid), r.count(k::ShapeType::Shell)), (1, 1));
    let four = r.edge_faces().unwrap().iter().filter(|f| f.len() == 4).count();
    assert_eq!(four, 2);
}

/// c2-impeller-loft's Fillet 3 fuse (recorded): a fillet tool's sections kiss the body's free-form bottom face's
/// edge four times, OCCT's vertex at each 0.1-0.3 um off; a body edge's vertex of 43 um on a tool cylinder's seam:
/// noshape's Boolean takes it, valid, OCCT's counts, its volume within 1e-6.
#[test]
fn impeller_fillet_sections_kissing_an_edge_are_cut_there() {
    valid_as_occt("d3b4c089d466ff7b", 1e-6);
}

/// c2-impeller-loft's Chamfer Stevenrohr Halterung cut (recorded): OCCT built a section edge's curve on the free-form
/// wall 0.2 mm off it and raised the edge's tolerance to 2.1e-4 (inputs 1.2e-5), every later Boolean on the part
/// slower. Projected again from the edge: the result as tight as its inputs, valid, its volume kept.
#[test]
fn a_section_edges_curve_off_a_free_form_face_is_projected_again() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "cc3caf4644ba152b").expect("the recorded cut");
    let loosest = c.objects.iter().chain(&c.tools).map(|s| s.max_edge_tolerance()).fold(0.0, f64::max);
    k::set_rust_boolean(Some(false));
    let o = k::boolean(c.op, &c.objects, &c.tools, &c.opts).expect("OCCT's");
    k::set_rust_boolean(None);
    assert!(o.shape.is_valid());
    assert!(o.shape.max_edge_tolerance() <= 2.0 * loosest, "{:e} m, inputs {loosest:e}", o.shape.max_edge_tolerance());
    assert!((o.shape.volume().unwrap() - c.summary.volume).abs() <= 1e-9 * c.summary.volume);
}

/// c2-gamma-imported's precise clips (0.2 um) fused with an imported pin of 2.45 um a metre away: noshape's Boolean
/// judges each pair by its own two tolerances, so the pin's leave the clips' own nearby edges apart (by the largest
/// of all, two of one clip's edges a few micrometres apart were taken for one: "a non-manifold result"). Live fills
/// its four walled-in 5 um slits (clips_a_few_micrometres_apart): OCCT's faces and each fill's four sides, less the
/// two crescents where two holes meet.
#[test]
fn precise_parts_fused_with_a_far_tolerant_pin() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "d596e8faa25b6a23").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces + 14);
}

/// c2-gamma-imported's Boolean 1 with 4 of its tools: two precise clips (0.1 um) whose boxes each meet a different
/// imported pin of 2.45 um, the pins nowhere near where the clips meet: the clips are held to their own band there,
/// not the pins' (both of the clips' bands widened to 2.55 um took two of one clip's edges for one: "a non-manifold
/// result", and the whole 87-tool fuse went to OCCT, 6.7 s against ours' 1.1 s).
#[test]
fn precise_parts_each_meeting_another_tolerant_pin_keep_their_band() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "4b5c660c79719110").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// c2-gamma-imported's Boolean 1 with 32 of its tools (gamma's object, precise clips and tolerant pins): a precise
/// clip's arc a little off a tolerant part's cylinder axis and a 2.5 um chord across a quarter round's generators,
/// each lying on its cylinder within the two parts' band, get curves on it that follow them (the arc's was turned
/// 0.01 rad, the chord's 4 mm along the axis: "a face's curves don't close").
#[test]
fn an_off_axis_arc_and_a_chord_on_a_cylinder_get_curves_on_it_that_follow_them() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "3c7300ba68882d9d").expect("the recorded fuse");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
    assert_eq!(r.shape.count(k::ShapeType::Edge), c.summary.edges);
}

/// c2-rings-loft's Circular pattern 1: a ring of 6.1 um cut by 51 patterned tools of 0.1 um whose ends lie on one
/// plane: two tools' sections there are held to the ring's band, so one is cut where the other is (0.21 um off its
/// line: "two edges leave a vertex in one direction", and OCCT took 15 s).
#[test]
fn patterned_tools_on_one_plane_cut_a_tolerant_ring() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "11cf6fc2ad8bd55b").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// cf-surface-pattern's Surface Pattern 3: a part of 5 um cut by 85 patterned tools of 0.1 um: a section of the part
/// and one tool lies 5.12 um off another tool's free-form face, as far as the two bands add up to; projected onto it
/// within that, not that face's own 5.1 um (declined, and OCCT took 14 s). Ours has 5 edges and vertices more than
/// OCCT's.
#[test]
fn a_section_of_a_tolerant_part_lies_on_another_patterned_tools_face() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "be4f9303164aa29f").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// An Add cylinder (R3) along the top of a filleted, shelled box's back wall, its seam on the wall, running into the
/// box's corner rounds (qa BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX: OCCT's fuse kept the two solids apart or lost the
/// cylinder; recorded fuses x 0-20 flush with the box's side, x 1-20, x 40-60 flush with the other side): noshape's
/// fuse is one valid solid, the box's volume and the cylinder's outside it (integrated by slices across the axis).
#[test]
fn a_cylinder_along_a_shelled_boxs_wall_fuses_through_its_corner_rounds() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for (case, volume) in [("7bf937bee39bc4a9", 15587.680994e-9), ("1582a3d770492550", 15559.815055e-9), ("b81914460c3f4567", 15587.680994e-9)] {
        let c = k::bool_corpus::load(&dir, case).expect("the recorded fuse");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{case}: noshape's Boolean declined: {why} ({e})"));
        assert!(r.shape.is_valid(), "{case}");
        assert_eq!(r.shape.count(k::ShapeType::Solid), 1, "{case}");
        let v = r.shape.volume().unwrap();
        assert!((v / volume - 1.0).abs() < 1e-7, "{case}: volume {v}, {volume} expected");
    }
}

/// c2-config-parts-screws: the thread's run-out face goes round with rulings at two angles (where it wraps, one up and
/// one down, and its notch's inside it): the later fuses and cuts of the threaded part are ours (were declined "a
/// cylinder face without curved edges", OCCT's 120-430 ms).
#[test]
fn a_threads_run_out_face_with_a_notch_ruling_goes_round() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for case in ["ee3676ada5bc01b4", "83a40b8988a32682"] {
        let c = k::bool_corpus::load(&dir, case).expect("the recorded Boolean");
        k::set_rust_boolean_only(true);
        let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{case}: noshape's Boolean declined: {why} ({e})"));
        let v = r.shape.volume().unwrap();
        assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-7 * c.summary.volume, "{case}: valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
        assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces, "{case}");
    }
}

/// wrap-text-cylinders: letters wrapped on a cylinder fused to it, their rims on the cylinder arcs of circles at an
/// angle to its axis (on it along their stretch): ours, as OCCT's fuse.
#[test]
fn letters_wrapped_on_a_cylinder_with_rims_at_an_angle_fuse() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "4ff762870978a9d2").expect("the recorded Boolean");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-7 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// c2-loft-paths-guides: a boss lofted up from a slot's top face fused to it: the slot's top isn't on the boss's
/// wall though its whole outline is (its normal across the wall's), so the wall stays, as OCCT's fuse.
#[test]
fn a_boss_lofted_from_a_slots_top_fuses_to_it() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "b076c08cd02748a4").expect("the recorded Boolean");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-7 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    assert_eq!(r.shape.count(k::ShapeType::Face), c.summary.faces);
}

/// c2-impeller-loft's Fillet 3 cut (recorded): a tool's edges lie on an extrusion of the impeller, where OCCT's
/// projection made their curves 2.5 mm off and the result held only by raising them that far (0.03% of the volume
/// short). noshape's Boolean takes it from those edges' points instead: valid, OCCT's counts and volume.
#[test]
fn impeller_cut_takes_its_tools_edges_on_an_extrusion() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "a7c0bb71d1230b3b").expect("the recorded cut");
    k::set_rust_boolean_only(true);
    let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})"));
    let v = r.shape.volume().unwrap();
    assert!(r.shape.is_valid() && (v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "valid {}, volume {v} against OCCT's {}", r.shape.is_valid(), c.summary.volume);
    let counts = |s: &k::Shape| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t));
    assert_eq!(counts(&r.shape), [c.summary.faces, c.summary.edges, c.summary.vertices]);
}

/// A fuse whose plane cuts a cone in a hyperbola (recorded, fuzz seed 1860): OCCT's section there is an approximated
/// B-spline; noshape's Boolean takes its piece between the hyperbola's ends (it declined "a hyperbola unlike OCCT's
/// sections"), valid, OCCT's volume and counts.
#[test]
fn a_cones_hyperbola_takes_occts_approximated_section() {
    as_recorded("a9428017cd85aac6");
}

/// A box fused with a prism, a tilted cylinder through the prism's bottom and a wider slab whose bottom is coplanar
/// with the prism's: the cylinder's ellipse on the prism's bottom lies on the slab's, its curve there projected
/// (shfall's fuses declined "an ellipse on another face"). noshape's Boolean takes it, valid and as OCCT's.
#[test]
fn an_ellipse_on_a_coplanar_face_of_another_argument() {
    let _ = k::set_working_scale(1000.0);
    let prism = k::make_box_corners(DVec3::new(0.035, 0.0, 0.0), DVec3::new(0.06, 0.04, 0.03)).unwrap();
    let slab = k::make_box_corners(DVec3::ZERO, DVec3::new(0.06, 0.04, 0.0125)).unwrap();
    let object = k::make_box_corners(DVec3::new(0.0, 0.0, 0.0125), DVec3::new(0.025, 0.04, 0.03)).unwrap();
    let axis = DVec3::new(0.5, 0.0, 0.75f64.sqrt());
    for x in [0.035, 0.0475] {
        let cylinder = k::make_cylinder(&k::Plane::new(DVec3::new(x, 0.02, 0.0) - axis * 0.01, axis, axis.cross(DVec3::Y).normalize()), 0.01, 0.03, TAU).unwrap();
        let tools = [prism.clone(), cylinder, slab.clone()];
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&object), &tools, &k::BooleanOptions::default()).expect("the fuse");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{}", k::last_rust_decline());
        assert!(ours.shape.is_valid());
        // (Within the edges' tolerance band: the projected curve keeps within 0.4 um of the ellipse.)
        let (vo, vc) = (ours.shape.volume().unwrap(), occt.shape.volume().unwrap());
        assert!((vo - vc).abs() <= 1e-6 * vc, "at x {x}: ours {vo:e}, OCCT's {vc:e}");
        assert_eq!(ours.shape.count(k::ShapeType::Face), occt.shape.count(k::ShapeType::Face));
        assert_eq!(ours.shape.count(k::ShapeType::Edge), occt.shape.count(k::ShapeType::Edge));
    }
}

/// A cone from its apex as two halves mirrored across a plane through its axis (a countersink's mirrored Shell slabs),
/// fused: their faces on that plane gone, each half's apex its own degenerate edge; taken by noshape's Boolean, valid
/// and as OCCT's.
#[test]
fn two_half_cones_from_the_apex_fuse_with_an_apex_edge_each_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let o = DVec3::new(0.015, 0.006, 0.003);
    let half = |x: DVec3| k::make_cone(&k::Plane::new(o, DVec3::Z, x), 0.0, 0.003175, 0.0019, TAU / 2.0).unwrap();
    let (a, b) = (half(DVec3::X), half(-DVec3::X));
    let run = |rust: bool| {
        k::set_rust_boolean(Some(rust));
        let r = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&a), std::slice::from_ref(&b), &k::BooleanOptions::default()).expect("the fuse");
        let path = k::last_boolean_path();
        k::set_rust_boolean(None);
        (r.shape, path)
    };
    let ((ours, path), (occt, _)) = (run(true), run(false));
    assert_eq!(path, "rust", "{}", k::last_rust_decline());
    assert!(ours.is_valid() && occt.is_valid(), "valid");
    for kind in [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex] {
        assert_eq!(ours.count(kind), occt.count(kind), "{kind:?}");
    }
    assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-9 * occt.volume().unwrap(), "volume");
}

/// A countersink's cone and a narrower one opening the other way from its apex, in a slab round the apex (a user doc's
/// Shell slabs): of unlike slopes the cones meet at the apex alone, no section; taken by noshape's Boolean, valid and as
/// OCCT's, as the slab's halves fused and as the three cut from a block.
#[test]
fn cones_apex_to_apex_of_unlike_slopes_meet_at_the_apex_alone_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let o = DVec3::new(0.015, 0.006, 0.003);
    let cone = |n: DVec3, r: f64, h: f64, a: f64| k::make_cone(&k::Plane::new(o, n, DVec3::X), 0.0, r, h, a).unwrap();
    let half = |x: f64, n: DVec3, r: f64, h: f64| k::make_cone(&k::Plane::new(o, n, DVec3::X * x), 0.0, r, h, TAU / 2.0).unwrap();
    let (up, down) = ((DVec3::Z, 0.003175, 0.0019078), (-DVec3::Z, 0.0012876, 0.0021428));
    let mid = k::make_box_corners(DVec3::new(0.01, 0.001, 0.0025), DVec3::new(0.02, 0.011, 0.0035)).unwrap();
    let block = k::make_box_corners(DVec3::new(0.01, 0.001, 0.0), DVec3::new(0.02, 0.011, 0.005)).unwrap();
    let halves = vec![half(1.0, up.0, up.1, up.2), half(-1.0, up.0, up.1, up.2), half(1.0, down.0, down.1, down.2), half(-1.0, down.0, down.1, down.2)];
    let cases = [
        (k::BooleanOp::Fuse, mid.clone(), halves),
        (k::BooleanOp::Cut, block, vec![cone(up.0, up.1, up.2, TAU), cone(down.0, down.1, down.2, TAU), mid]),
    ];
    for (op, object, tools) in cases {
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(op, std::slice::from_ref(&object), &tools, &k::BooleanOptions::default()).expect("the Boolean");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{op:?}: {}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "{op:?} valid");
        for kind in [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex] {
            assert_eq!(ours.count(kind), occt.count(kind), "{op:?} {kind:?}");
        }
        assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-9 * occt.volume().unwrap(), "{op:?} volume");
    }
}

/// A drill point's cone in two halves (a user doc's Shell slabs, corpus6 620253d9), common with two slabs and with the
/// whole cone, coincident but for each input's own apex edge; and its tip's halves with a block apart, common with
/// the cone and a block: the tip is a lump of the halves' faces whose edges lie in two planes (its chords span
/// nothing). Taken by noshape's Boolean, valid and as OCCT's.
#[test]
fn a_cones_halves_common_with_slabs_and_with_the_cone_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let o = DVec3::new(0.015, 0.006, 0.003);
    let (r, h) = (0.0012876, 0.0021428);
    let half = |x: f64| k::make_cone(&k::Plane::new(o, -DVec3::Z, DVec3::X * x), 0.0, r, h, TAU / 2.0).unwrap();
    let occt = |op: k::BooleanOp, a: k::Shape, b: k::Shape| {
        k::set_rust_boolean(Some(false));
        let r = k::boolean(op, &[a], &[b], &k::BooleanOptions::default()).expect("the inputs").shape;
        k::set_rust_boolean(None);
        r
    };
    let halves = occt(k::BooleanOp::Fuse, half(1.0), half(-1.0));
    let cone = k::make_cone(&k::Plane::new(o, -DVec3::Z, DVec3::X), 0.0, r, h, TAU).unwrap();
    let mid = k::make_box_corners(DVec3::new(0.01, 0.001, 0.0025), DVec3::new(0.02, 0.011, 0.0035)).unwrap();
    let low = k::make_box_corners(DVec3::new(0.01, 0.001, 0.001), DVec3::new(0.02, 0.011, 0.0015)).unwrap();
    let slabs = occt(k::BooleanOp::Fuse, mid, low);
    // (The tip 0.5 mm long, its halves and a block apart, common with the cone and a block over the tool's.)
    let tip = |x: f64| k::make_cone(&k::Plane::new(o, -DVec3::Z, DVec3::X * x), 0.0, r * 0.0005 / h, 0.0005, TAU / 2.0).unwrap();
    let block = |x: f64| k::make_box_corners(DVec3::new(x, 0.0, 0.0), DVec3::new(x + 0.005, 0.002, 0.001)).unwrap();
    let tips = occt(k::BooleanOp::Fuse, occt(k::BooleanOp::Fuse, tip(1.0), tip(-1.0)), block(0.0));
    let cone_block = occt(k::BooleanOp::Fuse, cone.clone(), block(0.002));
    for (object, tool, name) in [(slabs, &halves, "slabs"), (cone, &halves, "cone"), (cone_block.clone(), &tips, "tips"), (tips.clone(), &cone_block, "tips swapped")] {
        let run = |rust: bool| {
            k::set_rust_boolean(Some(rust));
            let r = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&object), std::slice::from_ref(tool), &k::BooleanOptions::default()).expect("the Boolean");
            let path = k::last_boolean_path();
            k::set_rust_boolean(None);
            (r.shape, path)
        };
        let ((ours, path), (occt, _)) = (run(true), run(false));
        assert_eq!(path, "rust", "{name}: {}", k::last_rust_decline());
        assert!(ours.is_valid() && occt.is_valid(), "{name} valid");
        for kind in [k::ShapeType::Solid, k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex] {
            assert_eq!(ours.count(kind), occt.count(kind), "{name} {kind:?}");
        }
        assert!((ours.volume().unwrap() - occt.volume().unwrap()).abs() <= 1e-9 * occt.volume().unwrap(), "{name} volume");
    }
}

/// c2-impeller-loft's Chamfer Stevenrohr Halterung: the rim chamfer's tool cut back to the bore, its strip faces
/// (12 um wide where each spline tail meets the bore) removed, cut from the part's rim (kept near the tool):
/// noshape's Boolean takes it, as OCCT's (each tail's side crosses the bore along a section in line with a part's
/// edge that starts where it ends; a tool strip 6 um off a spline face, a ray's crossing 31 um ahead of its point).
#[test]
fn a_rim_chamfers_tool_along_a_bore_cuts_as_occt() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let body = k::io::read_brep(&dir.join("impeller-rim-body.brep")).unwrap();
    let tool = k::io::read_brep(&dir.join("impeller-rim-tool.brep")).unwrap();
    let tool = k::boolean::remove_strip_faces(&tool, 2e-5).unwrap().shape;
    assert!(tool.is_valid());
    assert_eq!(tool.count(k::ShapeType::Face), 7);
    let opts = k::BooleanOptions::default();
    k::set_rust_boolean(Some(false));
    let occt = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&body), std::slice::from_ref(&tool), &opts).unwrap().shape;
    k::set_rust_boolean(None);
    k::set_rust_boolean_only(true);
    let r = k::boolean(k::BooleanOp::Cut, &[body], &[tool], &opts);
    let why = k::last_rust_decline();
    k::set_rust_boolean_only(false);
    let r = r.unwrap_or_else(|e| panic!("noshape's Boolean declined: {why} ({e})")).shape;
    assert!(r.is_valid());
    assert_eq!((r.count(k::ShapeType::Face), r.count(k::ShapeType::Edge)), (occt.count(k::ShapeType::Face), occt.count(k::ShapeType::Edge)));
    let (v, w) = (r.volume().unwrap(), occt.volume().unwrap());
    assert!((v / w - 1.0).abs() < 1e-6, "{v} vs {w}");
    // The feature's merges after it: each section along the bore joins the part's edge it runs on from (ours exact
    // lines, OCCT's B-splines), the counts OCCT's (live's).
    let joined = |s: &k::Shape| {
        let un = k::boolean::unify_same_domain_precise(s).unwrap().shape;
        let ends: Vec<DVec3> = un.vertices().iter().map(|v| v.vertex_point().unwrap()).filter(|p| (p.x - 0.005).abs() < 1e-7 && (0.0025..0.003).contains(&p.y.abs())).collect();
        let j = k::boolean::join_edges_at(&un, &ends, 1e-8, 5e-3).unwrap().shape;
        assert!(j.is_valid());
        (un.count(k::ShapeType::Edge), j.count(k::ShapeType::Face), j.count(k::ShapeType::Edge), j.count(k::ShapeType::Vertex))
    };
    let (a, b) = (joined(&r), joined(&occt));
    assert_eq!(a, b);
    assert_eq!(b.2, b.0 - 2, "{b:?}");
}

/// c2-parting-line-draft-parting-line's Split 3: a part split by a sheet along its parting edge, an edge fitted onto the
/// sheet 0.1 to 3.4 µm off it. Their section lies along that edge, not beside it: each half has live's 13 faces, 34 edges
/// and 24 vertices (36 and 26 where it is split at the places it comes nearest).
#[test]
fn a_part_split_along_its_parting_edge_keeps_that_edge_whole() {
    let _ = k::set_working_scale(1000.0);
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/split/parting-line-draft-split-3.brep");
    let inputs = k::read_brep(std::path::Path::new(path)).unwrap();
    let sheet = inputs.sub_shapes(k::ShapeType::Face).pop().expect("the sheet");
    let halves = k::split(&inputs.solids(), &[sheet], &k::BooleanOptions::default()).unwrap().shape;
    assert!(halves.is_valid());
    let counts: Vec<_> = halves.solids().iter().map(|s| [k::ShapeType::Face, k::ShapeType::Edge, k::ShapeType::Vertex].map(|t| s.count(t))).collect();
    assert_eq!(counts, [[13, 34, 24]; 2]);
}

/// c2-tpd-fillet-variable's corner cut by a round's four tools (recorded): a piece whose point lies on a tool's face is
/// settled by its neighbour, however many threads look at the pieces and whichever ends first. At 1 and 2 threads it was
/// declined, at 12 in 4 of 12 runs, and OCCT's cut has a face and an edge more.
#[test]
fn a_piece_its_neighbour_settles_is_taken_on_any_number_of_threads() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    let c = k::bool_corpus::load(&dir, "4ae460f724133e45").expect("the recorded cut");
    for (threads, backwards) in [(1, false), (2, false), (12, false), (12, false), (12, false), (1, true)] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        noshape_brep::set_backwards(backwards);
        let (r, why) = pool.install(|| {
            k::set_rust_boolean_only(true);
            let r = k::boolean(c.op, &c.objects, &c.tools, &c.opts);
            let why = k::last_rust_decline();
            k::set_rust_boolean_only(false);
            (r, why)
        });
        noshape_brep::set_backwards(false);
        let r = r.unwrap_or_else(|e| panic!("{threads} threads, backwards {backwards}: declined: {why} ({e})"));
        assert!(r.shape.is_valid(), "{threads} threads");
        assert_eq!((r.shape.count(k::ShapeType::Face), r.shape.count(k::ShapeType::Edge)), (18, 43), "{threads} threads, backwards {backwards}");
        let v = r.shape.volume().unwrap();
        assert!((v - c.summary.volume).abs() <= 1e-6 * c.summary.volume, "{threads} threads: volume {v} against OCCT's {}", c.summary.volume);
    }
}

/// A cylinder's wall crossed by a plane 0.5 to 0.06 mrad off its axis (OCCT took such Booleans, seconds each in a
/// large part), and one a hair off its axis that passes it by.
#[test]
fn a_plane_nearly_along_a_cylinder_cuts_it() {
    let _ = k::set_working_scale(1000.0);
    let (r, h, off) = (0.005f64, 0.02f64, 0.002f64);
    let block = k::make_box_corners(DVec3::new(0.0, -0.02, -0.01), DVec3::new(0.03, 0.02, 0.03)).unwrap();
    let foot = k::make_box_corners(DVec3::new(-0.02, -0.02, -0.01), DVec3::new(0.0, 0.02, 0.005)).unwrap();
    let step = k::fuse(&block, &foot).unwrap().shape;
    let pin = |x: f64, t: f64| k::make_cylinder(&k::Plane::new(DVec3::new(x, 0.0, 0.0), DVec3::new(t.sin(), 0.0, t.cos()), DVec3::Y), r, h, TAU).unwrap();
    let ours = |f: &dyn Fn() -> k::Result<k::OpResult>| {
        k::set_rust_boolean_only(true);
        let got = f();
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        got.unwrap_or_else(|e| panic!("{e}: {why}")).shape
    };
    let whole = PI * r * r * h;
    for t in [5e-4f64, 1e-4, 6e-5] {
        // The pin's part past the block's face x = 0, from its axis' distance to it at each height (Simpson).
        let part = |z: f64| {
            let d = (off + z * t.sin()) / t.cos();
            r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
        };
        let n = 200;
        let out: f64 = (0..=n).map(|i| part(h * i as f64 / n as f64) * if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() * h / (3 * n) as f64;
        let p = pin(off, t);
        for (what, got, want) in [
            ("common", ours(&|| k::common(&block, &p)), whole - out),
            ("cut", ours(&|| k::cut(&p, &block)), out),
            ("fuse", ours(&|| k::fuse(&block, &p)), 0.03 * 0.04 * 0.04 + out),
        ] {
            assert!(got.is_valid(), "{what} at {t}");
            let v = got.volume().unwrap();
            // (The ellipse's ends on the pin's caps are off by the caps' tilt: far under the tolerance.)
            assert!((v - want).abs() <= 1e-6 * whole, "{what} at {t}: {v} for {want}");
        }
        // Clear of the step's riser by a millimetre, through its foot, turned off the axes (their boxes overlap).
        let turn = |s: &k::Shape| k::transform(s, &k::Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Y, angle: 0.7 }, true).unwrap().shape;
        let (step, p) = (turn(&step), turn(&pin(-0.006, t)));
        let v = ours(&|| k::cut(&step, &p)).volume().unwrap();
        let want = 0.03 * 0.04 * 0.04 + 0.02 * 0.04 * 0.015 - whole * 0.25;
        assert!((v - want).abs() <= 1e-4 * whole, "clear at {t}: {v} for {want}");
    }
}

/// A pin standing on a lying cylinder, their common edge a spline 5 µm loose, fused with a longer pin on the same axis:
/// its seam starts 6 µm to either side of that edge's vertex (the made face goes round by that much more than a turn), or
/// its rim crosses the edge 3 µm from one (each piece ends at the vertex it passes). As OCCT's, but for a
/// crossing OCCT merges into the vertex beside it.
#[test]
fn a_loose_edge_is_split_at_the_vertices_beside_it() {
    let _ = k::set_working_scale(1000.0);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/booleans");
    for name in ["loose-edge-crossed-twice", "loose-seam-ends-beside-a-vertex", "loose-edge-past-a-seams-end"] {
        let parts = k::Shape::from_brep_bytes(&std::fs::read(dir.join(format!("{name}.brep"))).unwrap()).unwrap().children();
        let (objects, tools) = parts.split_at(1);
        let opts = k::BooleanOptions::default();
        k::set_rust_boolean(Some(false));
        let o = k::boolean(k::BooleanOp::Fuse, objects, tools, &opts).expect("OCCT's fuse").shape;
        k::set_rust_boolean(None);
        k::set_rust_boolean_only(true);
        let r = k::boolean(k::BooleanOp::Fuse, objects, tools, &opts);
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {why} ({e})")).shape;
        assert!(r.is_valid(), "{name}");
        assert_eq!(r.count(k::ShapeType::Solid), 1, "{name}");
        assert_eq!(r.count(k::ShapeType::Face), o.count(k::ShapeType::Face), "{name}");
        let (e, f) = (r.count(k::ShapeType::Edge), o.count(k::ShapeType::Edge));
        assert!(e == f || e == f + 1, "{name}: {e} edges, OCCT's {f}");
        let (v, w) = (r.volume().unwrap(), o.volume().unwrap());
        assert!((v - w).abs() <= 1e-5 * w, "{name}: {v} for {w}");
    }
}

/// A cup split across by a curved face walled in on both sides (no half-space swept from it misses the solid): the
/// face's own pieces divide it, one step, both halves on the same piece.
#[test]
fn a_curved_face_splits_a_cup_by_its_own_piece() {
    let _ = k::set_working_scale(1000.0);
    let bx = |x0: f64, x1: f64, z: f64| k::make_box_corners(DVec3::new(x0, 0.0, 0.0), DVec3::new(x1, 0.02, z)).unwrap();
    let joined = |a: &k::Shape, b: &k::Shape| k::fuse(a, b).unwrap().shape.solids().pop().expect("one solid");
    let cup = joined(&joined(&bx(0.0, 0.06, 0.006), &bx(0.05, 0.06, 0.03)), &bx(0.0, 0.01, 0.03));
    // (A strip of a 0.1 m cylinder along y, bulging to x = 30 mm at the bar's middle.)
    let a = 0.075f64;
    let frame = k::Plane::new(DVec3::new(-0.07, -0.005, 0.003), DVec3::Y, DVec3::new(a.cos(), 0.0, a.sin()));
    let cyl = k::make_cylinder(&frame, 0.1, 0.03, 2.0 * a).unwrap();
    let tool = (0..cyl.count(k::ShapeType::Face))
        .map(|i| cyl.sub_shape(k::ShapeType::Face, i).unwrap())
        .max_by(|a, b| a.centroid().unwrap().x.total_cmp(&b.centroid().unwrap().x))
        .expect("the strip's curved face");
    // The bar left of the strip: 20 mm wide, the strip's sagitta taken over its 6 mm; the upright on it.
    let sagitta = 0.1 - (0.1f64 * 0.1 - 0.003 * 0.003).sqrt();
    let left = 0.02 * (0.006 * (0.03 - 0.1) + 0.003 * (0.1 - sagitta) + 0.1 * 0.1 * 0.03f64.asin()) + 4.8e-6;
    for sheet in [tool.clone(), tool.reversed().unwrap()] {
        k::set_rust_boolean_only(true);
        let r = k::split(std::slice::from_ref(&cup), &[sheet], &k::BooleanOptions::default());
        let why = k::last_rust_decline();
        k::set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("declined: {why} ({e})")).shape;
        assert!(r.is_valid());
        // The side of the surface's normal first, however the face is turned.
        let v: Vec<f64> = r.solids().iter().map(|h| h.volume().unwrap()).collect();
        assert_eq!(v.len(), 2);
        assert!((v[0] - (16.8e-6 - left)).abs() <= 1e-12 && (v[1] - left).abs() <= 1e-12, "{v:?}, left {left}");
        // One piece of the strip between them: a face of both.
        let faces: usize = r.solids().iter().map(|h| h.count(k::ShapeType::Face)).sum();
        assert_eq!(faces, r.count(k::ShapeType::Face) + 1);
    }
}
