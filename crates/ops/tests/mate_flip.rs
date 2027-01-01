//! Live behaviours "qa4 round 5 s3 mate flip" (qa4 MATE-FLIP-AXIAL): a fixed
//! 100×60×10 plate (z 0..10) and a Ø10×40 pin at (80, 0, 0) mm; the pin's
//! top-face connector is mated to the plate's top-face connector.
//! - Revolute, Cylindrical and Planar by default align the Z axes: the pin
//!   hangs through the plate, t (0, 0, −30), Z (0, 0, 1).
//! - Flip primary axis turns it over: t (0, 0, 50), Z (0, 0, −1).
//! - The pin laid on its side first (its Z perpendicular to the plate's)
//!   gets the default result too; started upside down (Z opposed) it keeps
//!   that pose: the flip is set automatically, t (0, 0, 50), Z (0, 0, −1)
//!   (live "skb (10-25) axial mate default flip").

use noshape_ops::Ctx;
use noshape_ops::registry;
use serde_json::{Value, json};

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

fn studio(ctx: &mut Ctx, tab: &str, draw: Value, depth: &str) {
    let sk = call(ctx, "sketch_create", json!({ "plane": "plane:top", "tab": tab }))["sketch"].as_str().unwrap().to_string();
    let mut d = draw;
    d["sketch"] = json!(sk);
    d["tab"] = json!(tab);
    call(ctx, "sketch_draw", d);
    let region = call(ctx, "sketch_get", json!({ "sketch": sk, "tab": tab }))["regions"][0]["id"].as_str().unwrap().to_string();
    call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": depth }, "tab": tab }));
}

/// The face of `inst` whose world normal is `n`.
fn face(ctx: &mut Ctx, inst: &str, n: [f64; 3]) -> String {
    let faces = call(ctx, "assembly_entities", json!({ "instance": inst, "kind": "faces" }));
    let f = faces["faces"].as_array().unwrap().iter().find(|f| (0..3).all(|k| (f["normal"][k].as_f64().unwrap_or(9.0) - n[k]).abs() < 1e-6)).expect("face");
    f["id"].as_str().unwrap().to_string()
}

/// The pin's translation (mm) and Z axis after a mate.
#[derive(Clone, Copy, Debug)]
enum Start {
    Upright,
    Side,
    UpsideDown,
}

fn mate(kind: &str, flip: Option<bool>, start: Start) -> ([f64; 3], [f64; 3]) {
    let dir = std::env::temp_dir().join(format!("noshape-mate-flip-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{kind}-{flip:?}-{start:?}.noshape"));
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
    call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
    studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "40 mm");
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
    call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
    let (t, top) = match start {
        Start::Upright => (json!({ "instance": "Part 1 <2>", "translation": [80, 0, 0] }), [0.0, 0.0, 1.0]),
        Start::Side => (json!({ "instance": "Part 1 <2>", "translation": [80, 0, 0], "axis": [1, 0, 0], "angle": "90 deg" }), [0.0, -1.0, 0.0]),
        Start::UpsideDown => (json!({ "instance": "Part 1 <2>", "translation": [80, 0, 40], "axis": [1, 0, 0], "angle": "180 deg" }), [0.0, 0.0, -1.0]),
    };
    call(&mut ctx, "assembly_transform", t);
    let a = face(&mut ctx, "Part 1 <2>", top);
    let b = face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]);
    let mut args = json!({ "type": kind, "a": { "instance": "Part 1 <2>", "entity": a, "inference": "centroid" }, "b": { "instance": "Part 1 <1>", "entity": b, "inference": "centroid" } });
    if let Some(f) = flip {
        args["flip_primary"] = json!(f);
    }
    call(&mut ctx, "assembly_mate", args);
    let list = call(&mut ctx, "assembly_list", json!({}));
    let pin = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 1 <2>").unwrap().clone();
    let t: Vec<f64> = pin["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let q: Vec<f64> = pin["rotation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let zax = [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)];
    let _ = std::fs::remove_file(&path);
    ([t[0], t[1], t[2]], zax)
}

fn near(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < tol)
}

#[test]
fn axial_mates_default_align_and_flip_turns_over() {
    for kind in ["revolute", "cylindrical", "planar"] {
        // The op's flip_primary is the dialog's Flip primary axis (live's
        // primaryAxisAlignment): true turns the moving part over.
        let (t, z) = mate(kind, None, Start::Upright);
        assert!(near(t, [0.0, 0.0, -30.0], 1e-2) && near(z, [0.0, 0.0, 1.0], 1e-6), "{kind} default: t {t:?} Z {z:?}");
        let (t, z) = mate(kind, Some(true), Start::Upright);
        assert!(near(t, [0.0, 0.0, 50.0], 1e-2) && near(z, [0.0, 0.0, -1.0], 1e-6), "{kind} flipped: t {t:?} Z {z:?}");
    }
    for kind in ["revolute", "fastened"] {
        let (t, z) = mate(kind, None, Start::Side);
        assert!(near(t, [0.0, 0.0, -30.0], 1e-2) && near(z, [0.0, 0.0, 1.0], 1e-6), "{kind} from the side: t {t:?} Z {z:?}");
    }
    for kind in ["revolute", "planar"] {
        let (t, z) = mate(kind, None, Start::UpsideDown);
        assert!(near(t, [0.0, 0.0, 50.0], 1e-2) && near(z, [0.0, 0.0, -1.0], 1e-6), "{kind} from upside down: t {t:?} Z {z:?}");
    }
}

/// A Width mate in any pick order (api benchmark F19): the block's two X
/// faces and the base's two X faces, given as the documented roles or both
/// block faces first: the block is centred between the base's faces and the
/// mate solves (live: OK in every order).
#[test]
fn width_mate_solves_in_any_face_order() {
    let dir = std::env::temp_dir().join(format!("noshape-width-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (k, order) in ["ab|cd", "ba|cd", "ab|dc", "ba|dc", "documented"].iter().enumerate() {
        let path = dir.join(format!("width-{k}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
        call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "block" }));
        studio(&mut ctx, "block", json!({ "tool": "corner_rectangle", "points": [[-10, -10], [10, 10]] }), "10 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "block", "part": "Part 1" }));
        call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <2>", "translation": [17, 5, 10] }));
        let (bl, br) = (face(&mut ctx, "Part 1 <2>", [-1.0, 0.0, 0.0]), face(&mut ctx, "Part 1 <2>", [1.0, 0.0, 0.0]));
        let (wl, wr) = (face(&mut ctx, "Part 1 <1>", [-1.0, 0.0, 0.0]), face(&mut ctx, "Part 1 <1>", [1.0, 0.0, 0.0]));
        let c = |inst: &str, f: &str| json!({ "instance": inst, "entity": f });
        let (blk, base) = ("Part 1 <2>", "Part 1 <1>");
        let picks = match *order {
            "ab|cd" => [c(blk, &bl), c(blk, &br), c(base, &wl), c(base, &wr)],
            "ba|cd" => [c(blk, &br), c(blk, &bl), c(base, &wl), c(base, &wr)],
            "ab|dc" => [c(blk, &bl), c(blk, &br), c(base, &wr), c(base, &wl)],
            "ba|dc" => [c(blk, &br), c(blk, &bl), c(base, &wr), c(base, &wl)],
            _ => [c(blk, &bl), c(base, &wl), c(base, &wr), c(blk, &br)],
        };
        let [a, b, cc, d] = picks;
        let r = call(&mut ctx, "assembly_mate", json!({ "type": "width", "a": a, "b": b, "c": cc, "d": d }));
        assert_eq!(r["mate_ok"], json!(true), "{order}: {r}");
        let list = call(&mut ctx, "assembly_list", json!({}));
        let block = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 1 <2>").unwrap().clone();
        let x = block["translation"][0].as_f64().unwrap();
        assert!(x.abs() < 1e-6, "{order}: centred, x {x}");
        let _ = std::fs::remove_file(&path);
    }
}

/// Live UI (behaviours "skasm (2026-10-28) UI mate with nothing fixed:
/// exact flip"): between free parts the first-picked instance moves onto the
/// second, keeping its pose, whichever it is; the other keeps its placement
/// exactly. (REST-made mates moved the smaller part: those skip the UI's flip.)
#[test]
fn new_mate_between_free_parts_moves_the_first_pick() {
    for plate_first in [false, true] {
        let dir = std::env::temp_dir().join(format!("noshape-free-mate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("free-{plate_first}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
        call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
        studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "40 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
        call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <1>", "translation": [5, -7, 3] }));
        call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <2>", "translation": [80, 0, 0] }));
        // The pin's bottom face on the plate's top face: the Zs are opposed already.
        let pin = json!({ "instance": "Part 1 <2>", "entity": face(&mut ctx, "Part 1 <2>", [0.0, 0.0, -1.0]), "inference": "centroid" });
        let plate = json!({ "instance": "Part 1 <1>", "entity": face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]), "inference": "centroid" });
        let (a, b) = if plate_first { (plate, pin) } else { (pin, plate) };
        call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "a": a, "b": b }));
        let list = call(&mut ctx, "assembly_list", json!({}));
        let t = |name: &str| -> [f64; 3] {
            let i = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == name).unwrap();
            let v: Vec<f64> = i["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            [v[0], v[1], v[2]]
        };
        if plate_first {
            // The plate's top centre (0, 0, 10) onto the pin's bottom centre (80, 0, 0).
            assert!(near(t("Part 1 <1>"), [80.0, 0.0, -10.0], 1e-6), "the plate at {:?}", t("Part 1 <1>"));
            assert!(near(t("Part 1 <2>"), [80.0, 0.0, 0.0], 1e-9), "the pin moved to {:?}", t("Part 1 <2>"));
        } else {
            assert!(near(t("Part 1 <1>"), [5.0, -7.0, 3.0], 1e-9), "the plate moved to {:?}", t("Part 1 <1>"));
            assert!(near(t("Part 1 <2>"), [5.0, -7.0, 13.0], 1e-6), "the pin at {:?}", t("Part 1 <2>"));
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// The same between two parts of one Part Studio (live's REST run moved the
/// later part, Part 2, whichever came first; the UI moves the first pick).
#[test]
fn new_mate_between_parts_of_one_studio_moves_the_first_pick() {
    for plate_first in [false, true] {
        let dir = std::env::temp_dir().join(format!("noshape-later-mate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("later-{plate_first}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-10, -10], [10, 10]] }), "20 mm");
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[100, -30], [200, 30]] }), "10 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <1>", "translation": [20, 60, 30] }));
        // The block's bottom face on the plate's top face: the Zs are opposed already.
        let block = json!({ "instance": "Part 1 <1>", "entity": face(&mut ctx, "Part 1 <1>", [0.0, 0.0, -1.0]), "inference": "centroid" });
        let plate = json!({ "instance": "Part 2 <1>", "entity": face(&mut ctx, "Part 2 <1>", [0.0, 0.0, 1.0]), "inference": "centroid" });
        let (a, b) = if plate_first { (plate, block) } else { (block, plate) };
        call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "a": a, "b": b }));
        let list = call(&mut ctx, "assembly_list", json!({}));
        let t = |name: &str| -> [f64; 3] {
            let i = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == name).unwrap();
            let v: Vec<f64> = i["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            [v[0], v[1], v[2]]
        };
        if plate_first {
            assert!(near(t("Part 1 <1>"), [20.0, 60.0, 30.0], 1e-9), "the block moved to {:?}", t("Part 1 <1>"));
            // The plate's top centre (150, 0, 10) onto the block's bottom centre (20, 60, 30).
            assert!(near(t("Part 2 <1>"), [-130.0, 60.0, 20.0], 1e-6), "the plate at {:?}", t("Part 2 <1>"));
        } else {
            // The block's bottom centre onto the plate's top centre (150, 0, 10).
            assert!(near(t("Part 1 <1>"), [150.0, 0.0, 10.0], 1e-6), "the block at {:?}", t("Part 1 <1>"));
            assert!(near(t("Part 2 <1>"), [0.0, 0.0, 0.0], 1e-9), "the plate moved to {:?}", t("Part 2 <1>"));
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// A new mate from the assembly Origin (picked first) to a free part moves
/// the part: the origin never moves.
#[test]
fn new_mate_from_the_origin_moves_the_part() {
    let dir = std::env::temp_dir().join(format!("noshape-origin-mate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("origin.noshape");
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
    studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "40 mm");
    call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
    call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <1>", "translation": [30, 20, 10] }));
    let pin = json!({ "instance": "Part 1 <1>", "entity": face(&mut ctx, "Part 1 <1>", [0.0, 0.0, -1.0]), "inference": "centroid" });
    let r = call(&mut ctx, "assembly_mate", json!({ "type": "fastened", "a": { "origin": true }, "b": pin }));
    assert_eq!(r["mate_ok"], json!(true), "{r}");
    let list = call(&mut ctx, "assembly_list", json!({}));
    let i = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 1 <1>").unwrap();
    let t: Vec<f64> = i["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(t.iter().all(|v| v.abs() < 1e-6), "the pin's bottom centre on the origin: {t:?}");
    let _ = std::fs::remove_file(&path);
}

/// The edge (or face) of `inst` whose midpoint is `at` (mm).
fn entity_at(ctx: &mut Ctx, inst: &str, kind: &str, at: [f64; 3]) -> String {
    let list = call(ctx, "assembly_entities", json!({ "instance": inst, "kind": kind }));
    let key = if kind == "edges" { "midpoint" } else { "centroid" };
    let e = list[kind].as_array().unwrap().iter().find(|e| (0..3).all(|k| (e[key][k].as_f64().unwrap_or(1e9) - at[k]).abs() < 1e-6)).unwrap_or_else(|| panic!("no {kind} at {at:?}"));
    e["id"].as_str().unwrap().to_string()
}

/// Live "skb (10-24) linear pattern edge direction": an assembly linear
/// pattern runs along the picked edge's B-rep direction (a planar face's
/// normal). A block drawn (0,0)-(40,0)-(40,20)-(0,20) and extruded 10 mm:
/// its bottom front edge runs +X, its top back edge −X, its vertical edge
/// at (40, 0) −Z, the top face +Z.
#[test]
fn linear_pattern_follows_the_edge_direction() {
    let dir = std::env::temp_dir().join(format!("noshape-pattern-dir-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases: [(&str, [f64; 3], [f64; 3]); 4] = [("edges", [20.0, 0.0, 0.0], [10.0, 0.0, 0.0]), ("edges", [20.0, 20.0, 10.0], [-10.0, 0.0, 0.0]), ("edges", [40.0, 0.0, 5.0], [0.0, 0.0, -10.0]), ("faces", [20.0, 10.0, 10.0], [0.0, 0.0, 10.0])];
    let mut bad = Vec::new();
    for (k, (kind, at, want)) in cases.iter().enumerate() {
        let path = dir.join(format!("p{k}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top", "tab": "Part Studio 1" }))["sketch"].as_str().unwrap().to_string();
        call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tab": "Part Studio 1", "tool": "line", "points": [[0, 0], [40, 0], [40, 20], [0, 20], [0, 0]] }));
        let region = call(&mut ctx, "sketch_get", json!({ "sketch": sk, "tab": "Part Studio 1" }))["regions"][0]["id"].as_str().unwrap().to_string();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "10 mm" }, "tab": "Part Studio 1" }));
        call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
        studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [2, 0]] }), "10 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
        let e = entity_at(&mut ctx, "Part 1 <1>", kind, *at);
        call(&mut ctx, "assembly_pattern", json!({ "kind": "linear", "seeds": ["Part 1 <2>"], "direction": { "instance": "Part 1 <1>", "entity": e }, "distance": "10 mm", "count": 2 }));
        let list = call(&mut ctx, "assembly_list", json!({}));
        let copy = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 1 <3>").expect("the copy").clone();
        let t: Vec<f64> = copy["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        if !near([t[0], t[1], t[2]], *want, 1e-6) {
            bad.push(format!("{kind} at {at:?}: copy at {t:?}, live {want:?}"));
        }
        let _ = std::fs::remove_file(&path);
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live ("skasm (2026-10-27) follow-up: which part moves — append", (1) and
/// (2)): the pin (Part 2 here) Revolute'd into the plate's hole with nothing
/// fixed and flipPrimary false was turned over onto the plate (t (314.7456,
/// 96.6098, 20), rotationZ −157.48°, made over REST); editing the mate to Flip primary axis
/// moves the pin back to its own upright orientation (R identity, its axis
/// through the hole), and an Offset Z of 5 mm then moves it 5 mm along the
/// hole connector's Z; the plate keeps its placement exactly throughout.
#[test]
fn editing_a_mate_between_free_parts_moves_the_pin_back_upright() {
    let dir = std::env::temp_dir().join(format!("noshape-edit-flip-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("edit-flip.noshape");
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top", "tab": "Part Studio 1" }))["sketch"].as_str().unwrap().to_string();
    call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tab": "Part Studio 1", "tool": "corner_rectangle", "points": [[100, 0], [160, 40]] }));
    call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tab": "Part Studio 1", "tool": "circle", "points": [[130, 20], [135, 20]] }));
    let regions = call(&mut ctx, "sketch_get", json!({ "sketch": sk, "tab": "Part Studio 1" }))["regions"].clone();
    let ring = regions.as_array().unwrap().iter().max_by(|a, b| a["area"].as_f64().partial_cmp(&b["area"].as_f64()).unwrap()).unwrap()["id"].as_str().unwrap().to_string();
    call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [ring], "depth": "10 mm" }, "tab": "Part Studio 1" }));
    studio(&mut ctx, "Part Studio 1", json!({ "tool": "circle", "points": [[200, 0], [205, 0]] }), "30 mm");
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
    call(&mut ctx, "assembly_transform", json!({ "instance": "Part 2 <1>", "translation": [-50, 60, 40] }));
    let pin = json!({ "instance": "Part 2 <1>", "entity": entity_at(&mut ctx, "Part 2 <1>", "faces", [150.0, 60.0, 55.0]), "inference": "mid_axis" });
    let plate = json!({ "instance": "Part 1 <1>", "entity": entity_at(&mut ctx, "Part 1 <1>", "faces", [130.0, 20.0, 5.0]), "inference": "mid_axis" });
    // Flipped (the model's Z axes opposed): the pin turns over onto the plate.
    let r = call(&mut ctx, "assembly_mate", json!({ "type": "revolute", "a": pin, "b": plate, "flip_primary": true }));
    let mate = r["mate"].as_str().unwrap().to_string();
    let pose = |ctx: &mut Ctx, name: &str| -> (Vec<f64>, Vec<f64>) {
        let list = call(ctx, "assembly_list", json!({}));
        let i = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == name).unwrap().clone();
        let f = |k: &str| i[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<f64>>();
        (f("translation"), f("rotation"))
    };
    let upright = |q: &[f64]| q[0].abs() < 1e-9 && q[1].abs() < 1e-9 && q[2].abs() < 1e-9;
    let plate0 = pose(&mut ctx, "Part 1 <1>");
    assert!(near([plate0.0[0], plate0.0[1], plate0.0[2]], [0.0; 3], 1e-12) && upright(&plate0.1), "the plate stays: {plate0:?}");
    let (t, q) = pose(&mut ctx, "Part 2 <1>");
    assert!(near([t[0], t[1], t[2]], [-70.0, 20.0, 20.0], 1e-6) && (q[0].abs() - 1.0).abs() < 1e-9, "turned over: t {t:?}, q {q:?}");
    // Live's REST mate left it turned about Z × w instead (rz −157.48°, the
    // pose the edit started from there); the same mate holds there too.
    call(&mut ctx, "assembly_transform", json!({ "instance": "Part 2 <1>", "translation": [314.745604269, 96.609801613, 20], "axis": [0.195284380652, -0.980746659782, 0], "angle": "180 deg" }));
    call(&mut ctx, "assembly_mate", json!({ "mate": mate, "flip_primary": false }));
    let (t, q) = pose(&mut ctx, "Part 2 <1>");
    assert_eq!(pose(&mut ctx, "Part 1 <1>"), plate0, "the plate stays");
    assert!(upright(&q) && near([t[0], t[1], t[2]], [-70.0, 20.0, -10.0], 1e-6), "flipped back upright: t {t:?}, q {q:?}");
    call(&mut ctx, "assembly_mate", json!({ "mate": mate, "offset": { "z": "5 mm" } }));
    let (t, q) = pose(&mut ctx, "Part 2 <1>");
    assert_eq!(pose(&mut ctx, "Part 1 <1>"), plate0, "the plate stays");
    assert!(upright(&q) && near([t[0], t[1], t[2]], [-70.0, 20.0, -15.0], 1e-6), "offset 5 mm: t {t:?}, q {q:?}");
    let _ = std::fs::remove_file(&path);
}

/// Live 1907 (AGENT-FLIP-PRIMARY-INVERTED): a Ø10 × 30 pin Revolute'd into a
/// fixed 40 × 40 × 20 block's Ø10 hole on both cylinders' mid-axis connectors
/// lands unturned, its centre on the hole's: (−60, 0, −5) mm, live's default
/// mate and its `primaryAxisAlignment: false` alike, ours by default and with
/// the op's `flip_primary` false (as live's field).
#[test]
fn a_pin_revoluted_into_a_fixed_block_lands_as_live() {
    for flip in [None, Some(false)] {
        let dir = std::env::temp_dir().join(format!("noshape-flip1907-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("f.noshape");
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        let sk = call(&mut ctx, "sketch_create", json!({ "plane": "plane:top", "tab": "Part Studio 1" }))["sketch"].as_str().unwrap().to_string();
        call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tab": "Part Studio 1", "tool": "corner_rectangle", "points": [[-20, -20], [20, 20]] }));
        call(&mut ctx, "sketch_draw", json!({ "sketch": sk, "tab": "Part Studio 1", "tool": "circle", "points": [[0, 0], [5, 0]] }));
        let regions = call(&mut ctx, "sketch_get", json!({ "sketch": sk, "tab": "Part Studio 1" }))["regions"].clone();
        let ring = regions.as_array().unwrap().iter().max_by(|a, b| a["area"].as_f64().partial_cmp(&b["area"].as_f64()).unwrap()).unwrap()["id"].as_str().unwrap().to_string();
        call(&mut ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [ring], "depth": "20 mm" }, "tab": "Part Studio 1" }));
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "circle", "points": [[60, 0], [65, 0]] }), "30 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 2" }));
        call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        let pin = json!({ "instance": "Part 2 <1>", "entity": entity_at(&mut ctx, "Part 2 <1>", "faces", [60.0, 0.0, 15.0]), "inference": "mid_axis" });
        let hole = json!({ "instance": "Part 1 <1>", "entity": entity_at(&mut ctx, "Part 1 <1>", "faces", [0.0, 0.0, 10.0]), "inference": "mid_axis" });
        let mut args = json!({ "type": "revolute", "a": pin, "b": hole });
        if let Some(f) = flip {
            args["flip_primary"] = json!(f);
        }
        call(&mut ctx, "assembly_mate", args);
        let list = call(&mut ctx, "assembly_list", json!({}));
        assert_eq!(list["mates"][0]["flip_primary"], json!(false), "read back as live's primaryAxisAlignment");
        let i = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 2 <1>").unwrap().clone();
        let f = |k: &str| i[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<f64>>();
        let (t, q) = (f("translation"), f("rotation"));
        assert!(near([t[0], t[1], t[2]], [-60.0, 0.0, -5.0], 1e-6) && q[0].abs() < 1e-9 && q[1].abs() < 1e-9 && q[2].abs() < 1e-9, "flip {flip:?}: t {t:?} q {q:?}");
        let _ = std::fs::remove_file(&path);
    }
}

/// Live tangent-one-entity-1123: a Tangent given one entity is made, in error ("Tangent mate needs two entities.", as
/// ✓ after one pick); given its second entity it then holds.
#[test]
fn a_tangent_with_one_entity_is_made_in_error() {
    let dir = std::env::temp_dir().join(format!("noshape-tangent-one-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.noshape");
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
    call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
    studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "40 mm");
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
    call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
    call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <2>", "translation": [80, 0, 0], "axis": [1, 0, 0], "angle": "90 deg" }));
    let faces = call(&mut ctx, "assembly_entities", json!({ "instance": "Part 1 <2>", "kind": "faces", "surface": "cylinder" }));
    let cyl = faces["faces"][0]["id"].as_str().unwrap().to_string();
    call(&mut ctx, "assembly_mate", json!({ "type": "tangent", "a": { "instance": "Part 1 <2>", "entity": cyl } }));
    let list = call(&mut ctx, "assembly_list", json!({}));
    let m = &list["mates"][0];
    assert_eq!((m["name"].clone(), m["ok"].clone(), m["message"].clone()), (json!("Tangent 1"), json!(false), json!("Tangent mate needs two entities.")), "{m}");
    let top = face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]);
    call(&mut ctx, "assembly_mate", json!({ "mate": "Tangent 1", "b": { "instance": "Part 1 <1>", "entity": top } }));
    let list = call(&mut ctx, "assembly_list", json!({}));
    assert_eq!(list["mates"][0]["ok"], json!(true), "its second entity given: {}", list["mates"][0]);
    let _ = std::fs::remove_file(&path);
}

/// OPS-TANGENT-MATE: a Tangent between two faces of one part is made (live's REST and dialog take it), flagged "Mate is
/// invalid." (live errors-1123 mates), and keeps each face under its connector as the dialog does (its chips "Face of …").
#[test]
fn a_tangent_on_one_part_is_made_in_error_on_its_faces() {
    let dir = std::env::temp_dir().join(format!("noshape-tangent-same-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.noshape");
    let _ = std::fs::remove_file(&path);
    let mut ctx = Ctx::new();
    call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
    studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
    call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
    let (top, side) = (face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]), face(&mut ctx, "Part 1 <1>", [1.0, 0.0, 0.0]));
    call(&mut ctx, "assembly_mate", json!({ "type": "tangent", "a": { "instance": "Part 1 <1>", "entity": top }, "b": { "instance": "Part 1 <1>", "entity": side } }));
    let list = call(&mut ctx, "assembly_list", json!({}));
    let m = &list["mates"][0];
    assert_eq!((m["name"].clone(), m["ok"].clone(), m["message"].clone()), (json!("Tangent 1"), json!(false), json!("Mate is invalid.")), "{m}");
    let doc = ctx.doc(path.to_str()).unwrap().doc().clone();
    let tab = noshape_ops::doc::find_tab(&doc, "Assembly 1").unwrap();
    let Some(noshape_model::document::TabContent::Assembly(asm)) = doc.tab(tab).map(|t| &t.content) else { panic!("Assembly 1") };
    let on_face = |r: &noshape_model::reference::Reference| matches!(r, noshape_model::reference::Reference::Implicit { on, .. } if matches!(**on, noshape_model::reference::Reference::Face(_)));
    assert!(on_face(&asm.mates[0].a.reference) && on_face(&asm.mates[0].b.reference), "{:?} / {:?}", asm.mates[0].a.reference, asm.mates[0].b.reference);
    let _ = std::fs::remove_file(&path);
}

/// A Tangent's flip is its own (live's flipAlignment, the dialog's button alone): a Ø10 × 40 pin laid on its side
/// under the fixed plate's top face (z 10) rests on it, its axis at z 15, by default and unflipped (live
/// asm-cov-tangent: flipAlignment false, the pin on the plate); flipped it sinks to the face's inside, axis at z 5.
/// A pin that stands or leans falls the other way about: into the plate, onto it flipped (live hm1228-asm-tangent-*).
#[test]
fn a_tangent_mate_lays_a_pin_on_the_face_unless_flipped() {
    let lying = [(90, None, 15.0), (90, Some(false), 15.0), (90, Some(true), 5.0)];
    let standing = [(0, None, 5.0), (0, Some(true), 15.0), (20, None, 5.0)];
    for (tilt, flip, z) in lying.into_iter().chain(standing) {
        let dir = std::env::temp_dir().join(format!("noshape-tangent-flip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("t-{flip:?}.noshape"));
        let _ = std::fs::remove_file(&path);
        let mut ctx = Ctx::new();
        call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() }));
        studio(&mut ctx, "Part Studio 1", json!({ "tool": "corner_rectangle", "points": [[-50, -30], [50, 30]] }), "10 mm");
        call(&mut ctx, "tab_create", json!({ "kind": "partstudio", "name": "pin" }));
        studio(&mut ctx, "pin", json!({ "tool": "circle", "points": [[0, 0], [5, 0]] }), "40 mm");
        call(&mut ctx, "assembly_insert", json!({ "source": "Part Studio 1", "part": "Part 1" }));
        call(&mut ctx, "assembly_insert", json!({ "source": "pin", "part": "Part 1" }));
        call(&mut ctx, "assembly_set_state", json!({ "instances": ["Part 1 <1>"], "fixed": true }));
        call(&mut ctx, "assembly_transform", json!({ "instance": "Part 1 <2>", "translation": [80, 0, 0], "axis": [1, 0, 0], "angle": format!("{tilt} deg") }));
        let faces = call(&mut ctx, "assembly_entities", json!({ "instance": "Part 1 <2>", "kind": "faces", "surface": "cylinder" }));
        let cyl = faces["faces"][0]["id"].as_str().unwrap().to_string();
        let top = face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]);
        let mut args = json!({ "type": "tangent", "a": { "instance": "Part 1 <2>", "entity": cyl }, "b": { "instance": "Part 1 <1>", "entity": top } });
        if let Some(f) = flip {
            args["flip_primary"] = json!(f);
        }
        call(&mut ctx, "assembly_mate", args);
        let list = call(&mut ctx, "assembly_list", json!({}));
        assert_eq!(list["mates"][0]["ok"], json!(true), "{flip:?}: {}", list["mates"][0]);
        assert_eq!(list["mates"][0]["flip_primary"], json!(flip.unwrap_or(false)), "read back as given");
        let pin = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 1 <2>").unwrap().clone();
        let t = pin["translation"][2].as_f64().unwrap();
        assert!((t - z).abs() < 1e-6, "flip {flip:?}: pin axis at z {t} mm, expected {z}");
        let _ = std::fs::remove_file(&path);
    }
}

/// Live asm41-tangent s5, s9 (and hm1228-asm-tangent-raised s32): a pin extruded beside a block, its side Tangent to the
/// block's top: the pin falls to (-3.38, 16.97, 26.72), its Z to (0.195, -0.981, 0), flipped to
/// (112.04, 39.96, 13.28), turned half about its axis.
#[test]
fn a_tangent_lays_an_extruded_pin_where_live_does() {
    let starts: Value = serde_json::from_str(include_str!("../../../tests/ui-parity/starts.json")).unwrap();
    let z_to = [0.1953, -0.9807, 0.0];
    for (flip, to, x_to) in [(false, [-3.3797, 16.9733, 26.7171], [0.9619, 0.1915, -0.1953]), (true, [112.044, 39.956, 13.283], [-0.9619, -0.1915, 0.1953])] {
        let path = std::env::temp_dir().join(format!("noshape-tangent-live-{flip}-{}.noshape", std::process::id()));
        let mut ctx = Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, &path, &starts["pin-block-apart"]).unwrap();
        let faces = call(&mut ctx, "assembly_entities", json!({ "instance": "Part 2 <1>", "kind": "faces", "surface": "cylinder" }));
        let side = faces["faces"][0]["id"].as_str().unwrap().to_string();
        let top = face(&mut ctx, "Part 1 <1>", [0.0, 0.0, 1.0]);
        call(&mut ctx, "assembly_mate", json!({ "type": "tangent", "flip_primary": flip,
            "a": { "instance": "Part 2 <1>", "entity": side }, "b": { "instance": "Part 1 <1>", "entity": top } }));
        let list = call(&mut ctx, "assembly_list", json!({}));
        let pin = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 2 <1>").unwrap().clone();
        let n = |k: &str, i: usize| pin[k][i].as_f64().unwrap();
        let (x, y, z, w) = (n("rotation", 0), n("rotation", 1), n("rotation", 2), n("rotation", 3));
        let axis = [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)];
        let about = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)];
        let at = [0, 1, 2].map(|i| n("translation", i));
        let _ = std::fs::remove_file(&path);
        assert!(near(about, x_to, 2e-4), "flipped {flip}: turned about its axis, X {about:?}, live {x_to:?}");
        assert!(near(at, to, 2e-3) && near(axis, z_to, 2e-4), "flipped {flip}: at {at:?}, Z {axis:?}, live {to:?}, {z_to:?}");
    }
}

/// Live hm0101-asm-tangent-fixed, -walls2, -ends, -ends2: pins Ø10 × 30 drawn on Front, Right and Top, extruded either
/// way, each Tangent to a flat face it stands square to. The axis falls to normal × v, the pin in front of the face;
/// on an Extrude's end face that looks the way its sketch plane does, the other way and behind it. The far end's rim
/// point on the sketch's +x side keeps its place. Opposite direction: the other side, turned half about the same axis.
#[test]
fn a_tangent_lays_a_standing_pin_on_any_face_where_live_does() {
    use glam::{DMat3, DQuat, DVec3};
    let features = |plane: Value, name: &str, shape: Value, params: Value| {
        let mut p = json!({ "entities": [format!("{name} region 0")], "endBound": "BLIND", "operationType": "NEW" });
        p.as_object_mut().unwrap().extend(params.as_object().unwrap().clone());
        [json!({ "type": "newSketch", "name": name, "plane": plane, "shapes": [shape] }), json!({ "type": "extrude", "params": p })]
    };
    let offset = |name: &str, of: &str, by: f64| json!({ "type": "cPlane", "name": name, "params": { "entities": [of], "cplaneType": "OFFSET", "offset": format!("{} mm", by.abs()), "oppositeDirection": by < 0.0 } });
    let square = |x: f64| json!({ "corner_rectangle": [[x - 20.0, -20], [x + 20.0, 20]] });
    let blocks = [
        ("Top", 0.0, json!({ "depth": "20 mm" })),
        ("Front", 0.0, json!({ "depth": "20 mm" })),
        ("Top", 120.0, json!({ "depth": "20 mm", "oppositeDirection": true })),
        ("x 20", 0.0, json!({ "depth": "20 mm" })),
        ("Top", 0.0, json!({ "depth": "20 mm", "symmetric": true })),
    ];
    // The pin's plane, its centre there, whether it's extruded the other way; the block, its face's normal, whether that
    // face is taken the other way round; live's transform (rows, mm).
    type Pin = (&'static str, [f64; 2], bool, usize, [f64; 3], bool, [[f64; 4]; 3]);
    let pins: [Pin; 16] = [
        ("Front", [60.0, 40.0], false, 0, [0.0, -1.0, 0.0], false, [[0.918585, 0.285334, 0.273472, 2.913139], [-0.285334, 0.0, 0.958428, -46.217091], [0.273472, -0.958428, 0.081415, -9.785147]]),
        ("x 60", [0.0, 40.0], false, 0, [1.0, 0.0, 0.0], false, [[0.0, 0.831219, -0.555945, 47.237818], [-0.831219, 0.309075, 0.462112, 59.779822], [0.555945, 0.462112, 0.690925, -39.982638]]),
        ("Top", [60.0, 0.0], true, 0, [0.0, 0.0, 1.0], true, [[-0.961864, -0.191525, -0.195284, 112.043989], [-0.191525, -0.038136, 0.980747, 39.956248], [-0.195284, 0.980747, 0.0, 26.717063]]),
        ("x -60", [0.0, 40.0], true, 0, [-1.0, 0.0, 0.0], false, [[0.0, -0.831219, 0.555945, -47.2378], [-0.831219, -0.309075, -0.462112, -52.8706], [0.555945, -0.462112, -0.690925, 115.362]]),
        ("Front", [60.0, 80.0], true, 0, [0.0, 1.0, 0.0], false, [[-0.918585, 0.285334, -0.273472, 128.84], [0.285334, 0.0, -0.958428, 84.5542], [-0.273472, -0.958428, -0.081415, 130.307]]),
        ("Top", [60.0, 0.0], true, 0, [0.0, 0.0, -1.0], false, [[-0.961864, -0.191525, -0.195284, 112.044], [-0.191525, -0.038136, 0.980747, 39.9562], [-0.195284, 0.980747, 0.0, 6.71706]]),
        ("x -10", [0.0, 40.0], true, 0, [1.0, 0.0, 0.0], false, [[0.0, 0.831219, -0.555945, 47.2378], [0.831219, -0.309075, -0.462112, 55.1879], [-0.555945, -0.462112, -0.690925, 43.0886]]),
        ("x 90", [0.0, 40.0], true, 0, [1.0, 0.0, 0.0], false, [[0.0, 0.831219, -0.555945, 47.2378], [0.831219, -0.309075, -0.462112, -27.934], [-0.555945, -0.462112, -0.690925, 98.6832]]),
        ("Front", [-60.0, 40.0], false, 1, [0.0, -1.0, 0.0], true, [[0.918585, -0.285334, 0.273472, -23.9767], [0.285334, 0.0, -0.958428, 40.4572], [0.273472, 0.958428, 0.081415, 80.5372]]),
        ("Front", [60.0, 50.0], true, 1, [0.0, 1.0, 0.0], false, [[-0.918585, 0.285334, -0.273472, 120.636], [0.285334, 0.0, -0.958428, 35.8014], [-0.273472, -0.958428, -0.081415, 97.8646]]),
        ("Top", [70.0, -60.0], false, 2, [0.0, 0.0, 1.0], true, [[0.961864, 0.191525, 0.195284, 8.49314], [0.191525, 0.038136, -0.980747, -42.6538], [-0.195284, 0.980747, 0.0, 67.5147]]),
        ("Top", [180.0, 0.0], true, 2, [0.0, 0.0, -1.0], false, [[-0.961864, -0.191525, -0.195284, 347.468], [-0.191525, -0.038136, 0.980747, 62.9392], [-0.195284, 0.980747, 0.0, 10.1512]]),
        ("Right", [60.0, 0.0], false, 3, [1.0, 0.0, 0.0], true, [[0.0, -0.831219, 0.555945, 84.8731], [0.831219, 0.309075, 0.462112, 19.9735], [-0.555945, 0.462112, 0.690925, -13.3589]]),
        ("Right", [-60.0, 0.0], true, 3, [-1.0, 0.0, 0.0], false, [[0.0, -0.831219, 0.555945, -34.8731], [-0.831219, -0.309075, -0.462112, -100.026], [0.555945, -0.462112, -0.690925, -13.3589]]),
        ("Top", [120.0, 60.0], false, 4, [0.0, 0.0, 1.0], true, [[0.961864, 0.191525, 0.195284, -12.583], [0.191525, 0.038136, -0.980747, 63.1937], [-0.195284, 0.980747, 0.0, -30.4107]]),
        ("Top", [120.0, -60.0], true, 4, [0.0, 0.0, -1.0], false, [[-0.961864, -0.191525, -0.195284, 218.264], [-0.191525, -0.038136, 0.980747, -10.8404], [-0.195284, 0.980747, 0.0, 67.2789]]),
    ];
    let mut list = vec![offset("x 20", "plane:right", 20.0), offset("x 60", "plane:right", 60.0), offset("x -60", "plane:right", -60.0), offset("x -10", "plane:right", -10.0), offset("x 90", "plane:right", 90.0)];
    for (i, (plane, x, params)) in blocks.iter().enumerate() {
        list.extend(features(json!(plane), &format!("Block {i}"), square(*x), params.clone()));
    }
    for (i, (plane, [x, y], opposite, ..)) in pins.iter().enumerate() {
        list.extend(features(json!(plane), &format!("Pin {i}"), json!({ "circle": [[x, y], [x + 5.0, *y]] }), json!({ "depth": "30 mm", "oppositeDirection": opposite })));
    }
    let instances: Vec<Value> = (0..blocks.len() + pins.len()).map(|i| json!({ "part": format!("Part {}", i + 1), "fixed": i < blocks.len() })).collect();
    let start = json!({ "units": "mm", "features": list, "assembly": { "instances": instances, "mates": [] } });
    for flip in [false, true] {
        let path = std::env::temp_dir().join(format!("noshape-tangent-standing-{flip}-{}.noshape", std::process::id()));
        let mut ctx = Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, &path, &start).unwrap();
        for (i, &(_, _, _, block, normal, ..)) in pins.iter().enumerate() {
            let (pin, block) = (format!("Part {} <1>", blocks.len() + i + 1), format!("Part {} <1>", block + 1));
            let faces = call(&mut ctx, "assembly_entities", json!({ "instance": pin, "kind": "faces", "surface": "cylinder" }));
            let side = faces["faces"][0]["id"].as_str().unwrap().to_string();
            let flat = face(&mut ctx, &block, normal);
            call(&mut ctx, "assembly_mate", json!({ "type": "tangent", "flip_primary": flip, "a": { "instance": pin, "entity": side }, "b": { "instance": block, "entity": flat } }));
        }
        let list = call(&mut ctx, "assembly_list", json!({}));
        let _ = std::fs::remove_file(&path);
        for (i, &(plane, at, opposite, _, normal, turned, live)) in pins.iter().enumerate() {
            let name = format!("Part {} <1>", blocks.len() + i + 1);
            let pin = list["instances"].as_array().unwrap().iter().find(|p| p["name"] == name.as_str()).unwrap();
            let n = |k: &str, j: usize| pin[k][j].as_f64().unwrap();
            let got = DMat3::from_quat(DQuat::from_xyzw(n("rotation", 0), n("rotation", 1), n("rotation", 2), n("rotation", 3)).normalize());
            let got_at = DVec3::new(n("translation", 0), n("translation", 1), n("translation", 2));
            let row = |j: usize| DVec3::new(live[j][0], live[j][1], live[j][2]);
            let (mut to, mut to_at) = (DMat3::from_cols(row(0), row(1), row(2)).transpose(), DVec3::new(live[0][3], live[1][3], live[2][3]));
            if flip {
                let along = match plane {
                    "Top" => DVec3::Z,
                    "Front" => DVec3::NEG_Y,
                    _ => DVec3::X,
                };
                let origin = match plane {
                    "Top" => DVec3::new(at[0], at[1], 0.0),
                    "Front" => DVec3::new(at[0], 0.0, at[1]),
                    p => DVec3::new(p.strip_prefix("x ").map_or(0.0, |x| x.parse().unwrap()), at[0], at[1]),
                };
                let centre = origin + along * if opposite { -15.0 } else { 15.0 };
                let over = to * centre + to_at + DVec3::from(normal) * if turned { 10.0 } else { -10.0 };
                to = DMat3::from_axis_angle((to * along).normalize(), std::f64::consts::PI) * to;
                to_at = over - to * centre;
            }
            let off = (0..3).map(|j| (got.col(j) - to.col(j)).length()).fold(0.0, f64::max);
            assert!(off < 1e-4 && (got_at - to_at).length() < 2e-3, "pin {i} on {plane}, flipped {flip}: turn off by {off}, at {got_at:?}, live {to_at:?}");
        }
    }
}
