//! Sheet metal (flange, hem, tab, bend, joints, reliefs, corner breaks,
//! flat pattern) and frames (frame, trim, gusset, end cap, cut list).

use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, FeatureId, Reference, Role, TopoName};
use noshape_model::regen::features::frames::cut_list;
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sheetmetal::{FlatPattern, flat_pattern_for};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};
use std::f64::consts::PI;

struct Studio {
    ps: PartStudio,
    units: UnitPrefs,
    reg: Regenerator,
}

fn expr(s: &str) -> ParamValue {
    ParamValue::Expr(ExprValue::new(s))
}

fn en(s: &str) -> ParamValue {
    ParamValue::Enum(s.into())
}

impl Studio {
    fn new() -> Self {
        // Sheet metal runs by std, as in the app (the host's natives).
        noshape_model::custom::register();
        Self { ps: PartStudio::new(), units: UnitPrefs::default(), reg: Regenerator::new() }
    }

    fn regen(&mut self) -> RegenResult {
        self.reg.regenerate(&self.ps, &ConfigValues::default(), &self.units, &RegenOptions::default())
    }

    fn add(&mut self, ty: &str, set: impl FnOnce(&mut ParamValues)) -> FeatureId {
        let mut f = self.ps.new_feature(ty, &self.units).unwrap_or_else(|| panic!("unknown feature {ty}"));
        set(&mut f.params);
        let id = f.id;
        self.ps.features.push(f);
        id
    }

    fn sketch(&mut self, plane: Reference, sk: noshape_sketch::Sketch) -> FeatureId {
        self.add("sketch", |p| {
            p.set("sketchPlane", ParamValue::Query(vec![plane]));
            p.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        })
    }

    /// Regenerate and assert every feature succeeded.
    fn ok(&mut self) -> RegenResult {
        let r = self.regen();
        for (f, s) in self.ps.features.iter().zip(&r.display.features) {
            assert!(matches!(s.status, FeatureStatus::Ok | FeatureStatus::Info | FeatureStatus::Warning), "{} ({}) failed: {:?}", f.name, f.type_id, s.message);
        }
        r
    }

    fn last_status(&mut self) -> (FeatureStatus, String) {
        let r = self.regen();
        let s = r.display.features.last().unwrap();
        (s.status, s.message.clone().unwrap_or_default())
    }
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn mm(v: f64) -> f64 {
    v * 1e-3
}

fn polyline(sk: &mut noshape_sketch::Sketch, pts: &[(f64, f64)], closed: bool) -> Vec<u32> {
    let ids: Vec<_> = pts.iter().map(|&(x, y)| sk.add_point(DVec2::new(mm(x), mm(y)))).collect();
    let n = if closed { ids.len() } else { ids.len() - 1 };
    (0..n).map(|i| sk.add_line_between(ids[i], ids[(i + 1) % ids.len()]).unwrap().0).collect()
}

fn entities(sketch: FeatureId, ids: &[u32]) -> ParamValue {
    ParamValue::Query(ids.iter().map(|&e| Reference::SketchEntity { sketch, entity: e }).collect())
}

fn edge_at(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    for (i, e) in b.shape.edges().iter().enumerate() {
        let (a, c) = e.endpoints().unwrap();
        if ((a + c) * 0.5 - p).length() < 1e-7 {
            return Reference::Edge((*b.edges[i]).clone());
        }
    }
    panic!("no edge at {p:?}");
}

fn face_at(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    for (i, f) in b.shape.faces().iter().enumerate() {
        if (f.centroid().unwrap() - p).length() < 1e-7 {
            return Reference::Face((*b.faces[i]).clone());
        }
    }
    panic!("no face at {p:?}");
}

fn vertex_at(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    for (i, v) in b.shape.vertices().iter().enumerate() {
        if (v.vertex_point().unwrap() - p).length() < 1e-7 {
            return Reference::Vertex((*b.vertices[i]).clone());
        }
    }
    panic!("no vertex at {p:?}");
}

fn flat(r: &RegenResult, bi: usize) -> FlatPattern {
    flat_pattern_for(&r.context, &r.context.bodies[bi].id).expect("flat pattern")
}

fn volume(r: &RegenResult, bi: usize) -> f64 {
    r.context.bodies[bi].shape.volume().unwrap()
}

/// Developed length of a bend: BA = angle * (R + K*T).
fn ba(angle: f64, r: f64, k: f64, t: f64) -> f64 {
    angle * (r + k * t)
}

fn set_model(p: &mut ParamValues, t: &str, r: &str) {
    p.set("thickness", expr(t));
    p.set("radius", expr(r));
    p.set("kFactor", expr("0.45"));
}

/// Sheet metal extrude of a sketch polyline (mm), depth 20, T 2, R 3.
fn extrude_model(pts: &[(f64, f64)]) -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, pts, false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("EXTRUDE"));
        p.set("sketchCurves", entities(sid, &ids));
        p.set("depth", expr("20 mm"));
        set_model(p, "2 mm", "3 mm");
    });
    s
}

/// Thickened 60 x 40 x 2 mm plate on the Top plane (z from 0 to 2 mm).
fn plate() -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches[0].regions[0].key.clone();
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        set_model(p, "2 mm", "3 mm");
    });
    s
}

/// Flat extent perpendicular to / along the first bend line.
fn across_along(f: &FlatPattern) -> (f64, f64) {
    let bl = &f.bend_lines[0];
    let along = (bl.b - bl.a).normalize();
    let perp = DVec2::new(-along.y, along.x);
    let ext = |d: DVec2| {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in f.loops.iter().flatten() {
            lo = lo.min(p.dot(d));
            hi = hi.max(p.dot(d));
        }
        hi - lo
    };
    (ext(perp), ext(along))
}

fn sorted_size(f: &FlatPattern) -> (f64, f64) {
    let s = f.size();
    (s.x.max(s.y), s.x.min(s.y))
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn l_bracket_flat_length() {
    let mut s = extrude_model(&[(0.0, 0.0), (50.0, 0.0), (50.0, 30.0)]);
    let r = s.ok();
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).expect("sheet metal data");
    assert_eq!(data.walls.len(), 2);
    assert_eq!(data.bends.len(), 1);
    let (t, rad, k) = (mm(2.0), mm(3.0), 0.45);
    // Live ("fs (10-23 05:00)"): material outside the L by default, the sketch is
    // the inner face, walls lose R each: flat 80.126106 x 20, 3211.3274122872 mm³.
    let expected = (mm(50.0) - rad) + (mm(30.0) - rad) + ba(PI / 2.0, rad, k, t);
    assert!(near(volume(&r, 0) * 1e9, 3_211.327_412_287_2, 1e-6), "volume {}", volume(&r, 0) * 1e9);
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.min.y, -t, 1e-7) && near(bb.max.x, mm(52.0), 1e-7), "material outside: {bb:?}");
    let fp = flat(&r, 0);
    let (len, width) = sorted_size(&fp);
    assert!(near(len, expected, 1e-7), "flat length {len} vs {expected}");
    assert!(near(width, mm(20.0), 1e-9), "flat width {width}");
    assert!(near(fp.area(), expected * mm(20.0), 1e-10), "flat area {}", fp.area());
    assert_eq!(fp.bend_lines.len(), 1);
    assert!(fp.warnings.is_empty(), "{:?}", fp.warnings);
    // Bend line runs across the width.
    let bl = &fp.bend_lines[0];
    assert!(near((bl.b - bl.a).length(), mm(20.0), 1e-9));

    // Opposite direction: material inside, the sketch is the outer face, walls lose
    // R + T each (live: 76.126106 x 20, 3051.3274122872 mm³).
    let mut s = extrude_model(&[(0.0, 0.0), (50.0, 0.0), (50.0, 30.0)]);
    s.ps.features.last_mut().unwrap().params.set("oppositeDirection", ParamValue::Bool(true));
    let r = s.ok();
    assert!(near(volume(&r, 0) * 1e9, 3_051.327_412_287_2, 1e-6), "volume {}", volume(&r, 0) * 1e9);
    let expected = (mm(50.0) - (rad + t)) + (mm(30.0) - (rad + t)) + ba(PI / 2.0, rad, k, t);
    let (len, _) = sorted_size(&flat(&r, 0));
    assert!(near(len, expected, 1e-7), "flat length {len} vs {expected}");
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn u_channel_flat_length_and_export() {
    let mut s = extrude_model(&[(0.0, 30.0), (0.0, 0.0), (50.0, 0.0), (50.0, 30.0)]);
    let r = s.ok();
    let (t, rad, k) = (mm(2.0), mm(3.0), 0.45);
    // Material outside (the default, as live's L): the sketch is the inner face.
    let expected = (mm(30.0) - rad) + (mm(50.0) - 2.0 * rad) + (mm(30.0) - rad) + 2.0 * ba(PI / 2.0, rad, k, t);
    let fp = flat(&r, 0);
    let (len, width) = sorted_size(&fp);
    assert!(near(len, expected, 1e-7), "flat length {len} vs {expected}");
    assert!(near(width, mm(20.0), 1e-9));
    assert_eq!(fp.bend_lines.len(), 2);
    assert_eq!(fp.loops.len(), 1, "one outline loop");
    // Sheet geometry + exporters.
    let g = fp.to_sheet_geometry();
    assert!(g.lines.iter().any(|l| l.closed));
    assert_eq!(g.lines.iter().filter(|l| l.style == noshape_model::drawing::sheet::LineStyle::Hidden).count(), 2);
    assert!(g.texts.iter().all(|t| t.text.starts_with("UP") || t.text.starts_with("DOWN")));
    let dxf = noshape_model::drawing::export::to_dxf(&g);
    assert!(dxf.contains("HIDDEN") && (dxf.contains("UP") || dxf.contains("DOWN")));
    let svg = noshape_model::drawing::export::to_svg(&g);
    assert!(svg.contains("<svg"));
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flange_outer_alignment_volume_and_flat() {
    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("flangeAlignment", en("OUTER"));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let (t, rad, k) = (mm(2.0), mm(3.0), 0.45);
    let base = mm(60.0) * (mm(40.0) - (rad + t)) * t;
    let bend = PI / 4.0 * ((rad + t).powi(2) - rad.powi(2)) * mm(60.0);
    let wall = (mm(20.0) - (rad + t)) * t * mm(60.0);
    let v = volume(&r, 0);
    assert!(near(v, base + bend + wall, 1e-12), "volume {v} vs {}", base + bend + wall);
    // Outer face of the flange is flush with the original edge (y = 40).
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.y, mm(40.0), 1e-7) && near(bb.max.z, mm(20.0), 1e-7), "{bb:?}");
    let fp = flat(&r, 0);
    let (len, width) = across_along(&fp);
    let expected = (mm(40.0) - (rad + t)) + ba(PI / 2.0, rad, k, t) + (mm(20.0) - (rad + t));
    assert!(near(len, expected, 1e-7), "flat {len} vs {expected}");
    assert!(near(width, mm(60.0), 1e-9));
    // Seen from the definition (top) side, as live shows Thicken models (SM1), the flange bends up.
    assert!(fp.bend_lines[0].up);
}

/// Live SM1 ("qa5 sheet metal" (2)-(4), (8), (10)): Thicken of (0,0)-(60,40) on
/// Top, t 2, r 2; Flange 20 mm on the top edges y = 0 and x = 0 (Inner); Hem on
/// the top edge x = 60. The sheet metal table lists Bend B, Bend C and Hem D as
/// Up, and the flat DXF (samples/qa5-sm-flat.dxf, model x / y) has its 3 bend
/// lines on SHEETMETAL_BEND_LINES_UP, the flanges' at x = -0.27765 and y = -0.27765 mm.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn sm1_bends_are_up_in_table_flat_notes_and_dxf() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let key = s.regen().display.sketches[0].regions[0].key.clone();
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        set_model(p, "2 mm", "2 mm");
    });
    let r = s.ok();
    let (e1, e2) = (edge_at(&r, 0, DVec3::new(mm(30.0), 0.0, mm(2.0))), edge_at(&r, 0, DVec3::new(0.0, mm(20.0), mm(2.0))));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![e1, e2]));
        p.set("flangeAlignment", en("INNER"));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    // The plate's top edge at x = 60 (the flange shortened it).
    let b = &r.context.bodies[0];
    let hem = b.shape.edges().iter().position(|e| e.endpoints().is_ok_and(|(a, c)| [a, c].iter().all(|q| near(q.x, mm(60.0), 1e-9) && near(q.z, mm(2.0), 1e-9))));
    let hem = Reference::Edge((*b.edges[hem.expect("top edge at x = 60")]).clone());
    s.add("sheetMetalHem", move |p| p.set("edges", ParamValue::Query(vec![hem])));
    let r = s.ok();
    // Table (the panel's Bend direction column shows these flags).
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 3);
    assert!(fp.bend_lines.iter().all(|b| b.up), "{:?}", fp.bend_lines.iter().map(|b| (b.a, b.b, b.up)).collect::<Vec<_>>());
    // The flanges' bend lines lie where live's do (the flat in model x / y).
    let c = mm(2.0) - 0.5 * (PI / 2.0) * (mm(2.0) + 0.45 * mm(2.0));
    let lines: Vec<(DVec2, DVec2)> = fp.bend_lines.iter().map(|b| (b.a, b.b)).collect();
    assert!(lines.iter().any(|(a, b)| near(a.x, c, 1e-7) && near(b.x, c, 1e-7)), "x = 0 flange at x = {c}: {lines:?}");
    assert!(lines.iter().any(|(a, b)| near(a.y, c, 1e-7) && near(b.y, c, 1e-7)), "y = 0 flange at y = {c}: {lines:?}");
    // Flat view notes.
    let g = fp.to_sheet_geometry();
    let notes: Vec<&str> = g.texts.iter().map(|t| t.text.as_str()).filter(|t| t.starts_with("UP") || t.starts_with("DOWN")).collect();
    assert!(notes.len() == 3 && notes.iter().all(|n| n.starts_with("UP ")), "{notes:?}");
    // DXF layers.
    let dxf = noshape_model::sheetmetal::flat_dxf::flat_dxf(&fp, &noshape_model::sheetmetal::flat_dxf::FlatExport::default()).unwrap();
    let dxf = String::from_utf8_lossy(&dxf);
    let entities = &dxf[dxf.find("ENTITIES").unwrap()..];
    let entities = &entities[..entities.find("ENDSEC").unwrap()];
    let on = |layer: &str| entities.lines().filter(|l| l.trim() == layer).count();
    assert_eq!((on("SHEETMETAL_BEND_LINES_UP"), on("SHEETMETAL_BEND_LINES_DOWN")), (3, 0));
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn two_flanges_make_u_channel_and_adjacent_flanges_share_corner() {
    let mut s = plate();
    let r = s.ok();
    let e1 = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    let e2 = edge_at(&r, 0, DVec3::new(mm(30.0), 0.0, mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![e1, e2]));
        p.set("flangeAlignment", en("OUTER"));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let (t, rad, k) = (mm(2.0), mm(3.0), 0.45);
    let fp = flat(&r, 0);
    let (len, _) = across_along(&fp);
    let expected = (mm(40.0) - 2.0 * (rad + t)) + 2.0 * ba(PI / 2.0, rad, k, t) + 2.0 * (mm(20.0) - (rad + t));
    assert!(near(len, expected, 1e-7), "U flat {len} vs {expected}");
    assert_eq!(fp.bend_lines.len(), 2);

    // Adjacent edges in one feature: flanges are shortened at the corner.
    let mut s = plate();
    let r = s.ok();
    let e1 = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    let e2 = edge_at(&r, 0, DVec3::new(mm(60.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![e1, e2]));
        p.set("flangeAlignment", en("OUTER"));
        p.set("distance", expr("15 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap();
    assert_eq!(data.bends.len(), 2);
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 2);
    assert!(fp.area() > mm(60.0) * mm(40.0) * 0.8);
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn hem_straight_and_rolled() {
    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalHem", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("hemType", en("STRAIGHT"));
        p.set("length", expr("10 mm"));
    });
    let r = s.ok();
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap();
    assert_eq!(data.bends.len(), 1);
    assert!(near(data.bends[0].angle, PI, 1e-12));
    let (t, k) = (mm(2.0), 0.45);
    let rad = data.minimal_clearance * 0.5;
    let fp = flat(&r, 0);
    let (len, _) = across_along(&fp);
    let expected = (mm(40.0) - (rad + t)) + ba(PI, rad, k, t) + (mm(10.0) - (rad + t));
    assert!(near(len, expected, 1e-7), "hem flat {len} vs {expected}");
    // The hem folds back over the plate: total height = 2T + gap (the box is padded by 1e-7).
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, 2.0 * t + 2.0 * rad, 1e-6), "{bb:?}");

    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), 0.0, mm(2.0)));
    s.add("sheetMetalHem", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("hemType", en("ROLLED"));
        p.set("innerRadius", expr("3 mm"));
        p.set("angle", expr("270 deg"));
    });
    let r = s.ok();
    let fp = flat(&r, 0);
    let (len, _) = across_along(&fp);
    // A rolled hem is a bend: the bend K factor (the Rolled K factor is for rolled walls).
    let expected = (mm(40.0) - mm(5.0)) + ba(1.5 * PI, mm(3.0), 0.45, mm(2.0));
    assert!(near(len, expected, 1e-7), "rolled flat {len} vs {expected}");

    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), 0.0, mm(2.0)));
    s.add("sheetMetalHem", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("hemType", en("TEAR_DROP"));
        p.set("innerRadius", expr("2 mm"));
        p.set("length", expr("12 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap();
    assert!(data.bends[0].angle > PI && data.bends[0].angle < 1.5 * PI);
    flat(&r, 0);
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn bend_feature_keeps_flat_length() {
    let mut s = plate();
    let mut sk = noshape_sketch::Sketch::new();
    let line = polyline(&mut sk, &[(30.0, -10.0), (30.0, 50.0)], false);
    let lid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(30.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalBend", move |p| {
        p.set("bendReference", entities(lid, &line));
        p.set("face", ParamValue::Query(vec![top]));
        p.set("bendAngle", expr("90 deg"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    // One bend: inner radius 3, outer 5 (T 2).
    let mut radii: Vec<f64> = r.context.bodies[0].shape.faces().iter().filter_map(|f| match f.face_surface().unwrap() {
        noshape_kernel::Surface::Cylinder { radius, .. } => Some(radius),
        _ => None,
    }).collect();
    radii.sort_by(f64::total_cmp);
    assert!(radii.len() == 2 && near(radii[0], mm(3.0), 1e-9) && near(radii[1], mm(5.0), 1e-9), "{radii:?}");
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 1);
    let (len, width) = sorted_size(&fp);
    assert!(near(len, mm(60.0), 1e-7), "bent plate flat {len}");
    assert!(near(width, mm(40.0), 1e-9));
    // Folded: one side rises above the plate.
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(bb.max.z > mm(20.0), "{bb:?}");
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn convert_box_with_bends_and_joints() {
    // An open box (top excluded) converted with its front and back bottom
    // edges as bends: walls outward (live G34d), every other corner an
    // edge-joint rip, so the left and right walls come off as their own parts.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches[0].regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        p.set("depth", expr("25 mm"));
    });
    let r = s.ok();
    let body = r.context.bodies[0].id.clone();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    let front_edge = edge_at(&r, 0, DVec3::new(mm(50.0), 0.0, 0.0));
    let back_edge = edge_at(&r, 0, DVec3::new(mm(50.0), mm(50.0), 0.0));
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("CONVERT"));
        p.set("partToConvert", ParamValue::Query(vec![Reference::Body(body)]));
        p.set("facesToExclude", ParamValue::Query(vec![top]));
        p.set("bends", ParamValue::Query(vec![front_edge, back_edge]));
        set_model(p, "2 mm", "3 mm");
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 3, "bottom with front and back; left; right");
    let main = (0..3).find(|&i| r.context.sheet_metal.get(&r.context.bodies[i].id).unwrap().bends.len() == 2).expect("the bent part");
    let data = r.context.sheet_metal.get(&r.context.bodies[main].id).unwrap().clone();
    assert_eq!(data.walls.len(), 3, "bottom, front, back");
    // Rips to the left and right walls: at the bottom and both side walls.
    assert_eq!(data.rips.len(), 6);
    assert!(data.rips.iter().all(|x| x.b == usize::MAX && x.other.is_some()));
    for i in 0..3 {
        let d = r.context.sheet_metal.get(&r.context.bodies[i].id).unwrap();
        assert!(!d.walls.is_empty() && d.rips.iter().all(|x| x.a < d.walls.len()), "part {i}");
    }
    let fp = flat(&r, main);
    assert_eq!(fp.bend_lines.len(), 2);
    // The walls' definition faces are the box's: bends of inner radius 3 at
    // its edges.
    let expected = mm(50.0 - 2.0 * 3.0) + 2.0 * ba(PI / 2.0, mm(3.0), 0.45, mm(2.0)) + 2.0 * mm(25.0 - 3.0);
    let along = fp.bend_lines.iter().map(|b| (b.b - b.a).normalize()).next().unwrap();
    let perp = DVec2::new(-along.y, along.x);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in fp.loops.iter().flatten() {
        let d = p.dot(perp);
        lo = lo.min(d);
        hi = hi.max(d);
    }
    assert!(near(hi - lo, expected, 1e-7), "strip {} vs {expected}", hi - lo);
    // Modify joint: change the radius of the second bend.
    let bend_face = data.bends[1].inner_faces[0].clone();
    s.add("sheetMetalJoint", move |p| {
        p.set("entity", ParamValue::Query(vec![Reference::Face((*bend_face).clone())]));
        p.set("jointType", en("BEND"));
        p.set("useDefaultRadius", ParamValue::Bool(false));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let main = (0..3).find(|&i| r.context.sheet_metal.get(&r.context.bodies[i].id).unwrap().bends.len() == 2).expect("the bent part");
    let data = r.context.sheet_metal.get(&r.context.bodies[main].id).unwrap().clone();
    assert!(data.bends.iter().any(|b| near(b.radius, mm(5.0), 1e-12)));
    assert_eq!(r.context.bodies[main].shape.count(noshape_kernel::ShapeType::Solid), 1);
    // Make joint where the front wall meets the right wall: they already
    // meet at a rip.
    let b = &r.context.bodies[main];
    let rip_face = b.faces.iter().position(|n| data.rips.iter().any(|x| x.has_face(n))).expect("a rip face on the bent part");
    let pick = Reference::Face((*b.faces[rip_face]).clone());
    s.add("sheetMetalMakeJoint", move |p| {
        p.set("entities", ParamValue::Query(vec![pick]));
        p.set("joint", en("BEND"));
    });
    let (st, msg) = s.last_status();
    assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "An internal edge cannot be used to create a joint."));
}

/// Corner break chamfers by two offsets and by an offset and angle on a plate on Top (live
/// c2-cov2-sm-corner-break-relief-joint's Plate D: 4 / 8, opposite, take 8 along the y = 0 side; 6 mm at 30° runs
/// 6 mm along the x side, 3.464 mm along the other).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_chamfers_take_their_distances_on_lives_sides() {
    let mut s = plate();
    let r = s.ok();
    let v = vertex_at(&r, 0, DVec3::new(mm(60.0), 0.0, mm(2.0)));
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("CHAMFER"));
        p.set("chamferType", en("TWO_OFFSETS"));
        p.set("width1", expr("4 mm"));
        p.set("width2", expr("8 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    let v = vertex_at(&r, 0, DVec3::new(mm(60.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("CHAMFER"));
        p.set("chamferType", en("OFFSET_ANGLE"));
        p.set("width", expr("6 mm"));
        p.set("angle", expr("30 deg"));
    });
    let r = s.ok();
    let side = 6.0 * 30f64.to_radians().tan();
    for p in [(52.0, 0.0), (60.0, 4.0), (60.0, 34.0), (60.0 - side, 40.0)] {
        vertex_at(&r, 0, DVec3::new(mm(p.0), mm(p.1), mm(2.0)));
    }
    let expected = (60.0 * 40.0 - 16.0 - 3.0 * side) * 2.0;
    assert!(near(volume(&r, 0) * 1e9, expected, 1e-6), "{} vs {expected}", volume(&r, 0) * 1e9);
}

/// Corner breaks with conic and asymmetric fillets are rational conics about the corner (live c2-cov2-sm-corner-break-
/// relief-joint: R 4 / other 9 flipped at a plate's (800, 60) corner runs 9 along x = 800 and takes 7.7229 mm²; a quarter
/// ellipse takes 7.7257, within 1e-6 of the part).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_conic_and_asymmetric_fillets() {
    let mut s = plate();
    let r = s.ok();
    let v = vertex_at(&r, 0, DVec3::new(0.0, mm(40.0), mm(2.0)));
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("4 mm"));
        p.set("isAsymmetric", ParamValue::Bool(true));
        p.set("otherRadius", expr("9 mm"));
        p.set("flipAsymmetric", ParamValue::Bool(true));
    });
    let r = s.ok();
    let v = vertex_at(&r, 0, DVec3::new(mm(60.0), 0.0, mm(2.0)));
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("FILLET"));
        p.set("crossSection", en("CONIC"));
        p.set("radius", expr("6 mm"));
        p.set("rho", expr("0.3"));
    });
    let r = s.ok();
    // This plate's first side at (0, 40) is y = 40 (its chamfers: 8 along y = 0 at (60, 0)).
    for p in [(9.0, 40.0), (0.0, 36.0), (54.0, 0.0), (60.0, 6.0)] {
        vertex_at(&r, 0, DVec3::new(mm(p.0), mm(p.1), mm(2.0)));
    }
    // The conic's corner area at w = rho / (1 - rho) = 3/7, numerically.
    let expected = (60.0 * 40.0 - 36.0 * (1.0 - std::f64::consts::FRAC_PI_4) - 10.253184624) * 2.0;
    assert!(near(volume(&r, 0) * 1e9, expected, 1e-4), "{} vs {expected}", volume(&r, 0) * 1e9);
}

/// A corner break's Curvature section is the Fillet feature's: 6 mm at magnitude 0.7 takes 2.4128 mm² of a square corner
/// (live c2-cov2-sm-corner-break-relief-joint's Corner break fillet curvature; an arc takes 7.7257). By Width too.
/// The saved document's Part 10 in live: 8970.7177 mm³ after it and 8959.1333 after Corner break fillet asymmetric; ours
/// since v0.4.120 8970.7050 and 8959.1165 (up to v0.4.118: 8962.731 and 8951.142).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_curvature_fillets() {
    let mut s = plate();
    for (corner, control) in [((0.0, 40.0), "RADIUS"), ((60.0, 0.0), "WIDTH")] {
        let r = s.ok();
        let v = vertex_at(&r, 0, DVec3::new(mm(corner.0), mm(corner.1), mm(2.0)));
        s.add("sheetMetalCornerBreak", move |p| {
            p.set("entities", ParamValue::Query(vec![v]));
            p.set("blendType", en("FILLET"));
            p.set("blendControlType", en(control));
            p.set("crossSection", en("CURVATURE"));
            p.set("radius", expr("6 mm"));
            p.set("filletWidth", expr("6 mm * sqrt(2)"));
            p.set("magnitude", expr("0.7"));
        });
    }
    let r = s.ok();
    for p in [(6.0, 40.0), (0.0, 34.0), (54.0, 0.0), (60.0, 6.0)] {
        vertex_at(&r, 0, DVec3::new(mm(p.0), mm(p.1), mm(2.0)));
    }
    let expected = (60.0 * 40.0 - 2.0 * 2.412834) * 2.0;
    // (Live's curve is within 0.004 mm² of the Fillet's.)
    assert!(near(volume(&r, 0) * 1e9, expected, 0.02), "{} vs {expected}", volume(&r, 0) * 1e9);
}

/// A box with an R 15 vertical corner converted, its top excluded, one bend at the front's foot (corner-break model F):
/// the floor and the rolled corner stop the minimal clearance short of their arc rip (live: Part 6 15/31/18,
/// 15956.448 mm³, box max x 1099.98, y 59.98).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_curved_rip_is_pulled_back_by_the_clearance() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(1000.0, 0.0), (1100.0, 0.0), (1100.0, 60.0), (1000.0, 60.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches[0].regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        p.set("depth", expr("40 mm"));
    });
    let r = s.ok();
    let corner = edge_at(&r, 0, DVec3::new(mm(1100.0), mm(60.0), mm(20.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![corner]));
        p.set("radius", expr("15 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let top = b.shape.faces().iter().position(|f| (f.centroid().unwrap().z - mm(40.0)).abs() < 1e-9).map(|i| Reference::Face((*b.faces[i]).clone())).expect("the top");
    let body = b.id.clone();
    let foot = edge_at(&r, 0, DVec3::new(mm(1050.0), 0.0, 0.0));
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("CONVERT"));
        p.set("partToConvert", ParamValue::Query(vec![Reference::Body(body)]));
        p.set("facesToExclude", ParamValue::Query(vec![top]));
        p.set("bends", ParamValue::Query(vec![foot]));
        set_model(p, "1.6 mm", "2.3 mm");
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 3, "floor with front; back with the corner and right; left");
    let main = (0..3).find(|&i| r.context.sheet_metal.get(&r.context.bodies[i].id).unwrap().bends.len() == 1).expect("the bent part");
    let b = &r.context.bodies[main];
    let bb = b.shape.bounding_box(false).unwrap();
    assert!(near(bb.max.x, mm(1099.98), 1e-6) && near(bb.max.y, mm(59.98), 1e-6), "{:?}", bb.max);
    assert_eq!(b.faces.len(), 15);
    assert!(near(volume(&r, main) * 1e9, 15956.448, 1e-3), "{}", volume(&r, main) * 1e9);
    // The rolled corner stops as far above the floor (live Part 7: 14 faces, 9900.876 mm³, z from 0.02).
    let corner = (0..3).find(|&i| near(volume(&r, i) * 1e9, 9900.876, 1.0)).expect("the part with the rolled corner");
    let b = &r.context.bodies[corner];
    assert!(near(b.shape.bounding_box(false).unwrap().min.z, mm(0.02), 1e-6));
    assert_eq!(b.faces.len(), 14);
    assert!(near(volume(&r, corner) * 1e9, 9900.876, 1e-3), "{}", volume(&r, corner) * 1e9);
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_and_relief_and_tab() {
    // Corner break fillet on a plate corner.
    let mut s = plate();
    let r = s.ok();
    let v = vertex_at(&r, 0, DVec3::new(0.0, 0.0, mm(2.0)));
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let t = mm(2.0);
    let expected = mm(60.0) * mm(40.0) * t - (mm(5.0).powi(2) - PI * mm(5.0).powi(2) / 4.0) * t;
    assert!(near(volume(&r, 0), expected, 1e-13), "corner break volume {}", volume(&r, 0));
    let fp = flat(&r, 0);
    assert!(near(fp.area(), expected / t, 1e-10), "flat area {}", fp.area());

    // Partial flange gets automatic bend reliefs at both ends.
    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("flangeAlignment", en("OUTER"));
        p.set("distance", expr("20 mm"));
        p.set("isPartialFlange", ParamValue::Bool(true));
        p.set("firstBoundOffset", expr("10 mm"));
        p.set("hasSecondBound", ParamValue::Bool(true));
        p.set("secondBoundOffset", expr("10 mm"));
    });
    let r = s.ok();
    // The automatic bend reliefs (Obround, width scale 1.0625: 2.125 mm) cut
    // the plate beside both flange ends, x 7.875 and 52.125.
    let relief_sides: Vec<f64> = r.context.bodies[0]
        .shape
        .faces()
        .iter()
        .filter_map(|f| {
            let bb = f.bounding_box(true).ok()?;
            let n = f.face_plane().ok()??.unit_normal();
            (n.x.abs() > 1.0 - 1e-9 && bb.max.z < mm(2.0) + 1e-6 && bb.min.y > mm(30.0)).then_some((bb.min.x + bb.max.x) * 0.5 * 1e3)
        })
        .collect();
    assert!(relief_sides.iter().any(|x| (x - 7.875).abs() < 1e-6) && relief_sides.iter().any(|x| (x - 52.125).abs() < 1e-6), "relief sides at {relief_sides:?}");
    let v = volume(&r, 0);
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Solid), 1);
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 1);

    // Bend relief override at one end of the bend.
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap().clone();
    let b = &data.bends[0];
    let end_pt = b.origin + b.axis * b.s0;
    let near_vertex = {
        let body = &r.context.bodies[0];
        let mut best = (f64::INFINITY, 0usize);
        for (i, vv) in body.shape.vertices().iter().enumerate() {
            let d = (vv.vertex_point().unwrap() - end_pt).length();
            if d < best.0 {
                best = (d, i);
            }
        }
        Reference::Vertex((*body.vertices[best.1]).clone())
    };
    s.add("sheetMetalBendRelief", move |p| {
        p.set("bendRelief", ParamValue::Query(vec![near_vertex]));
        p.set("bendReliefStyle", en("SIZED_RECTANGLE"));
        p.set("bendReliefDepth", expr("6 mm"));
    });
    let r2 = s.ok();
    assert!(volume(&r2, 0) < v - 1e-12, "relief override removes material");

    // Tab: a rectangle overlapping the plate edge, in the bottom face plane.
    let mut s = plate();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(20.0, 30.0), (40.0, 30.0), (40.0, 55.0), (20.0, 55.0)], true);
    let tid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == tid).unwrap();
    let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).unwrap().key.clone();
    // "Flange to merge": the plate face the dialog's editing logic fills in
    // (std sheetMetalTabEditingLogic; live qa5 4.2), here its bottom face, in
    // the sketch plane.
    let merge = face_at(&r, 0, DVec3::new(mm(30.0), mm(20.0), 0.0));
    s.add("sheetMetalTab", move |p| {
        p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch: tid, key }]));
        p.set("booleanUnionScope", ParamValue::Query(vec![merge]));
    });
    let r = s.ok();
    let expected = mm(60.0) * mm(40.0) * t + mm(20.0) * mm(15.0) * t;
    assert!(near(volume(&r, 0), expected, 1e-13), "tab volume {}", volume(&r, 0));
    let fp = flat(&r, 0);
    assert!(near(fp.area(), expected / t, 1e-10), "tab flat area {}", fp.area());
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn finish_sheet_metal_deactivates() {
    let mut s = plate();
    let r = s.ok();
    // Finish needs its parts (live: "Select one or more sheet metal parts.").
    let part = Reference::Body(r.context.bodies[0].id.clone());
    s.add("sheetMetalEnd", move |p| p.set("sheetMetalParts", ParamValue::Query(vec![part])));
    let r = s.ok();
    assert!(!r.context.sheet_metal.values().next().unwrap().active);
    // The flat pattern stays available.
    flat(&r, 0);
    // A flange on the finished part's edge (picked after Finish, as in the
    // dialog): std getSMDefinitionEdgesForFlangeTypeFeature's
    // SHEET_METAL_ACTIVE_EDGE_NEEDED.
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| p.set("edges", ParamValue::Query(vec![edge])));
    let (st, msg) = s.last_status();
    assert_eq!(st, FeatureStatus::Error);
    assert_eq!(msg, "Selected edges should be from active sheet metal models.");
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flange_names_are_stable_across_upstream_edits() {
    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
    });
    let r1 = s.ok();
    let names1: Vec<_> = r1.context.bodies[0].faces.iter().filter(|n| matches!(&***n, TopoName::Face { role: Role::Side(_), .. })).cloned().collect();
    // Change the flange length: same face names.
    s.ps.features.last_mut().unwrap().params.set("distance", expr("25 mm"));
    let r2 = s.ok();
    for n in &names1 {
        assert!(!r2.context.bodies[0].find_faces(n).is_empty(), "lost {n:?}");
    }
}

// ------------------------------------------------------------------ frames

fn frame_on(s: &mut Studio, sid: FeatureId, ids: &[u32], profile: &str, corner: &str) -> FeatureId {
    let ids = ids.to_vec();
    let profile = profile.to_string();
    let corner = corner.to_string();
    s.add("frame", move |p| {
        p.set("profileSketch", ParamValue::Text(profile));
        p.set("selections", entities(sid, &ids));
        p.set("defaultCornerType", en(&corner));
    })
}

/// Frame members are numbered as std sweeps them (live ui-parity frame-l, end-cap-*): from the first selected edge to
/// the path's end, then back from it; the first selected line is Part 1 even when the path runs into it.
#[test]
fn frame_members_are_numbered_from_the_first_selected_edge() {
    for first_selected_is_x in [true, false] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        // (0, -60) → (0, 0) → (100, 0): the path runs into the line along X.
        let ids = polyline(&mut sk, &[(0.0, -60.0), (0.0, 0.0), (100.0, 0.0)], false);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let order = if first_selected_is_x { [ids[1], ids[0]] } else { [ids[0], ids[1]] };
        frame_on(&mut s, sid, &order, "SHS 40x40x3", "MITER");
        let r = s.ok();
        let part1 = r.context.bodies.iter().find(|b| b.name == "Part 1").expect("Part 1");
        let bb = part1.shape.bounding_box(true).unwrap();
        assert_eq!(bb.max.x > 0.05, first_selected_is_x, "Part 1 {bb:?}");
    }
}

/// Frame › Sketch profile › Libraries (live D134): ISO › Rectangular tube › 30mm x 30mm x 2mm, Rounded, along a 200 mm
/// line: the tube's section (outer corners r 4, inner r 2) times the length; ANSI's round bar by its inch size.
#[test]
fn frame_with_a_library_profile() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "frame-library:ISO/Rectangular tube\tSize=30mm x 30mm x 2mm;Rounded=true", "MITER");
    let r = s.ok();
    let section = 900.0 - 676.0 - (4.0 - std::f64::consts::PI) * (16.0 - 4.0);
    assert!(near(volume(&r, 0) * 1e9, section * 200.0, 1e-3), "volume {}", volume(&r, 0) * 1e9);
    s.ps.features.last_mut().unwrap().params.set("profileSketch", ParamValue::Text("frame-library:ANSI/Round bar\tSize=1/2in (0.5)".into()));
    let r = s.ok();
    let d = 12.7;
    assert!(near(volume(&r, 0) * 1e9, std::f64::consts::PI * d * d / 4.0 * 200.0, 1e-3), "volume {}", volume(&r, 0) * 1e9);
}

/// Frame's manipulators as std's createFrameManipulators (audit-part-studio M15): on a straight 200 mm member of
/// SHS 40x40, the nine alignment points of the profile's box around the centre (chosen) at the member's middle and
/// the angle arc 40 mm out; a click on a corner runs std's change function, which picks it (index 0).
#[test]
fn frame_alignment_points_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let frame = frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    let m = &r.display.feature_state(frame).expect("state").manipulators;
    let Some((_, M::Points { points, index })) = m.iter().find(|(k, _)| k == "points") else { panic!("{m:?}") };
    let mid = DVec3::new(mm(100.0), 0.0, 0.0);
    assert!(points.len() == 9 && *index == Some(4) && (points[4] - mid).length() < 1e-9, "{m:?}");
    assert!(points.iter().all(|p| near(p.x, mm(100.0), 1e-9)) && points.iter().map(|p| (*p - mid).length()).fold(0.0, f64::max) > mm(28.0), "{points:?}");
    let Some((_, M::Angular { axis_direction, rotation_origin, .. })) = m.iter().find(|(k, _)| k == "angleManipulator") else { panic!("{m:?}") };
    assert!(axis_direction.x.abs() > 0.999 && near((*rotation_origin - mid).length(), mm(40.0), 1e-9), "{m:?}");
    let moved = M::Points { points: points.clone(), index: Some(0) };
    let f = s.ps.features.iter().find(|f| f.id == frame).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "frame", f.id, &f.name, &s.units, &f.params, "points", &moved).expect("std's change function ran");
    let i = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &std::collections::BTreeMap::new()).integer("index").unwrap();
    assert_eq!(i, 0, "{changed:?}");
}

#[test]
fn cut_list_override_with_no_column_fails_on_it() {
    // Live cl100-empty-column: Add Column Override with nothing typed turns the Cut list red on that row's Column
    // (std FRAME_CUTLIST_COLUMN_EMPTY) and makes no composite part.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (50.0, 0.0), (50.0, 50.0), (0.0, 50.0)], true);
    let block = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches.iter().find(|x| x.feature == block).unwrap().regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: block, key }]));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let part = Reference::Body(r.context.bodies[0].id.clone());
    let row = |column: &str| {
        let mut o = ParamValues::default();
        o.set("column", ParamValue::Text(column.into()));
        o
    };
    s.add("cutlist", move |p| {
        p.set("frames", ParamValue::Query(vec![part]));
        p.set("columnOverrides", ParamValue::Array(vec![row("Material"), row("")]));
    });
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error, "{:?}", st.message);
    assert_eq!(st.faulty, vec!["columnOverrides.1.column".to_string()]);
    assert!(r.context.bodies.iter().all(|b| b.composite.is_none()));
    s.ps.features.last_mut().unwrap().params.set("columnOverrides", ParamValue::Array(vec![row("Material")]));
    assert_eq!(s.last_status(), (FeatureStatus::Ok, String::new()));
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_rectangle_mitered_cut_list() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 100.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 4);
    let area = mm(40.0).powi(2) - mm(34.0).powi(2);
    let total: f64 = (0..4).map(|i| volume(&r, i)).sum();
    assert!(near(total, area * mm(600.0), 1e-12), "frame volume {total}");
    let rows = cut_list(&r.context, None);
    assert_eq!(rows.len(), 2, "{rows:?}");
    let mut lens: Vec<f64> = rows.iter().map(|x| x.length.unwrap()).collect();
    lens.sort_by(f64::total_cmp);
    assert!(near(lens[0], mm(140.0), 1e-7) && near(lens[1], mm(240.0), 1e-7), "{lens:?}");
    for row in &rows {
        assert_eq!(row.qty, 2);
        assert!(near(row.angle1.unwrap(), PI / 4.0, 1e-6) && near(row.angle2.unwrap(), PI / 4.0, 1e-6), "{row:?}");
        assert!(row.description.contains("SHS 40x40x3"));
    }
    s.add("cutlist", |p| p.set("selectAllFrames", ParamValue::Bool(true)));
    let r = s.ok();
    // Std createOpenComposite: an open composite of the four frames ("Composite part 1", live 2299).
    let c = r.context.bodies.iter().find(|b| b.composite.is_some()).expect("the cut list's composite part");
    assert_eq!((c.name.as_str(), c.composite.as_ref().map(|c| (c.members.len(), c.closed))), ("Composite part 1", Some((4, false))));
    // A selected part that isn't a frame is a row with no data in std (cutlist.fs buildUngroupedRows), no warning, and
    // goes in the composite (c2-hgr-riser-weldment's Cut list 2 takes the Foot).
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(400.0, 0.0), (450.0, 0.0), (450.0, 50.0), (400.0, 50.0)], true);
    let block = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches.iter().find(|x| x.feature == block).unwrap().regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: block, key }]));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let picked: Vec<Reference> = [0, r.context.bodies.len() - 1].iter().map(|&i| Reference::Body(r.context.bodies[i].id.clone())).collect();
    assert!(r.context.bodies.last().is_some_and(|b| b.composite.is_none() && !r.context.frame_members.contains_key(&b.id)));
    s.add("cutlist", move |p| {
        p.set("selectAllFrames", ParamValue::Bool(false));
        p.set("frames", ParamValue::Query(picked));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Ok, String::new()));
    let r = s.ok();
    let c = r.context.bodies.iter().rfind(|b| b.composite.is_some()).unwrap();
    assert_eq!(c.composite.as_ref().map(|c| c.members.len()), Some(2));
    // A Tag with no sketch (std doTagProfile).
    s.add("tag", |_| {});
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select a single sketch feature. The selected feature must create sketch regions.".to_string()));
}

/// Gusset's manipulators as std's (audit-part-studio M15): in an L of SHS 40x40 butted at (200, 0), a 30 mm
/// triangular gusset on the inner corner edge: the offset arrow along the edge from where the gusset sits, and the
/// length arrow across the plate, 30 mm; dragging the length to 45 mm runs std's change function.
#[test]
fn gusset_manipulators_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "BUTT");
    let r = s.ok();
    let corner_edge = edge_at(&r, 1, DVec3::new(mm(180.0), mm(20.0), 0.0));
    let g = s.add("gusset", move |p| {
        p.set("edges", ParamValue::Query(vec![corner_edge]));
        p.set("length", expr("30 mm"));
        p.set("thickness", expr("5 mm"));
    });
    let r = s.ok();
    let m = &r.display.feature_state(g).expect("state").manipulators;
    let Some((_, M::Linear { direction, offset, .. })) = m.iter().find(|(k, _)| k == "Offset manipulator") else { panic!("{m:?}") };
    assert!(direction.z.abs() > 0.999 && offset.abs() < 1e-12, "along the vertical edge, no offset: {m:?}");
    let Some((key, length @ M::Linear { offset, .. })) = m.iter().find(|(k, _)| k == "Length manipulator") else { panic!("{m:?}") };
    assert!(near(*offset, mm(30.0), 1e-12), "{m:?}");
    let mut moved = length.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = mm(45.0);
    }
    let f = s.ps.features.iter().find(|f| f.id == g).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "gusset", f.id, &f.name, &s.units, &f.params, key, &moved).expect("std's change function ran");
    let l = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &std::collections::BTreeMap::new()).length("length").unwrap();
    assert!(near(l, mm(45.0), 1e-9), "length {l}");
}

/// Live ui-parity gusset-rectangle-aligned: a gusset set to Aligned with no alignment entity fails (std
/// getAlignedOffset), its Alignment entity field at fault.
#[test]
fn an_aligned_gusset_needs_its_alignment_entity() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "BUTT");
    let r = s.ok();
    let corner_edge = edge_at(&r, 1, DVec3::new(mm(180.0), mm(20.0), 0.0));
    s.add("gusset", move |p| {
        p.set("edges", ParamValue::Query(vec![corner_edge]));
        p.set("gussetType", ParamValue::Enum("RECTANGLE".into()));
        p.set("gussetPosition", ParamValue::Enum("ALIGNED".into()));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select a linear edge to align to.".to_string()));
    // An alignment edge whose line misses the first edge's (live gu78-aligned-flip): both fields at fault.
    let b0 = &r.context.bodies[0];
    let along_x = b0.shape.edges().iter().position(|e| e.endpoints().is_ok_and(|(a, c)| near(a.y, mm(-20.0), 1e-7) && near(c.y, mm(-20.0), 1e-7) && near(a.z, c.z, 1e-9) && (a.x - c.x).abs() > mm(50.0))).expect("a long edge along x at y -20");
    let skew = Reference::Edge((*b0.edges[along_x]).clone());
    s.ps.features.last_mut().unwrap().params.set("alignedReference", ParamValue::Query(vec![skew]));
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Unable to find intersection point between first edge and alignment entity.")));
    assert_eq!(st.faulty, vec!["edges".to_string(), "alignedReference".to_string()]);
}

/// End cap's Offset grows a slotted profile's outline with sharp corners where its pieces meet off-tangent, the slot's
/// grooves and walls overgrown (live ec73-offset, end-cap-live-1201: 8020 1001, Offset 2 mm: 18 faces, 48 edges,
/// 4072.051 mm³, box ±14.7 from x 95 to 100).
#[test]
fn end_cap_offset_grows_a_slotted_profile_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "frame-library:8020/1001", "MITER");
    let r = s.ok();
    let b = &r.context.bodies[0];
    let i = b.shape.faces().iter().position(|f| near(f.centroid().unwrap().x, mm(100.0), 1e-7)).expect("the end face");
    let end = Reference::Face((*b.faces[i]).clone());
    s.add("endcap", move |p| {
        p.set("faces", ParamValue::Query(vec![end]));
        p.set("thickness", expr("5 mm"));
        p.set("offsetDistance", expr("2 mm"));
    });
    let r = s.ok();
    let cap = &r.context.bodies[1].shape;
    assert_eq!((cap.faces().len(), cap.edges().len()), (18, 48));
    let v = cap.volume().unwrap() * 1e9;
    assert!((v - 4072.051).abs() < 0.05, "{v} mm³ (live 4072.051)");
    let b = cap.bounding_box(true).unwrap();
    assert!(near(b.min.x, mm(95.0), 1e-7) && near(b.max.x, mm(100.0), 1e-7), "{b:?}");
    for c in [b.min.y, b.min.z, -b.max.y, -b.max.z] {
        assert!(near(c, mm(-14.7), 1e-6), "{b:?}");
    }
}

/// Live gu126-not-corner: a gusset on a tube's edge along its length, off its end faces, fails with the Edges field
/// at fault (SWEPT_EDGE_SELECTED).
#[test]
fn a_gusset_on_a_swept_edge_marks_its_edges() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "BUTT");
    let r = s.ok();
    let b0 = &r.context.bodies[0];
    let along_x = b0.shape.edges().iter().position(|e| e.endpoints().is_ok_and(|(a, c)| near(a.y, mm(-20.0), 1e-7) && near(c.y, mm(-20.0), 1e-7) && near(a.z, c.z, 1e-9) && (a.x - c.x).abs() > mm(50.0))).expect("an edge along x");
    let swept = Reference::Edge((*b0.edges[along_x]).clone());
    s.add("gusset", move |p| {
        p.set("edges", ParamValue::Query(vec![swept]));
    });
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Only edges adjacent to frame segment start or end faces are allowed.")));
    assert_eq!(st.faulty, vec!["edges".to_string()]);
}

/// A gusset wider than its tubes and longer than the short tube's inner face stays OK, sticking out (live gu126-thick-25,
/// gu126-len-20 and gu126-offset-5 opened with Thickness 25 on 20 mm tubes, Length 20 past a 10 mm face).
#[test]
fn a_gusset_wider_than_its_tubes_and_past_a_short_one() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 40.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "BUTT");
    let r = s.ok();
    let corner_edge = edge_at(&r, 1, DVec3::new(mm(80.0), mm(20.0), 0.0));
    for (th, off) in [("50 mm", "0 mm"), ("50 mm", "10 mm")] {
        let e = corner_edge.clone();
        s.add("gusset", move |p| {
            p.set("edges", ParamValue::Query(vec![e]));
            p.set("length", expr("40 mm"));
            p.set("thickness", expr(th));
            p.set("offset", expr(off));
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        assert_eq!(st.status, FeatureStatus::Ok, "{th} {off}: {:?}", st.message);
        let v = volume(&r, r.context.bodies.len() - 1);
        assert!(near(v, mm(40.0).powi(2) * 0.5 * mm(50.0), 1e-13), "{th} {off}: gusset volume {v}");
        s.ps.features.pop();
    }
}

/// gu126-offset-5 at twice live's size: a mitred frame centred on a block's top edges, a gusset Length 16, Thickness 50
/// (wider than the 40 mm tubes, into the block below): OK in live.
#[test]
fn a_gusset_over_a_block_wider_than_its_tubes() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(20.0, -60.0), (100.0, -60.0), (100.0, 0.0), (20.0, 0.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let key = s.regen().display.sketches[0].regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        p.set("depth", expr("40 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(20.0, -60.0), (20.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    let bi = (1..r.context.bodies.len()).find(|&i| r.context.bodies[i].shape.edges().iter().any(|e| e.endpoints().is_ok_and(|(a, c)| near(a.x, mm(40.0), 1e-7) && near(a.y, mm(-20.0), 1e-7) && near(c.x, mm(40.0), 1e-7) && near(c.y, mm(-20.0), 1e-7)))).expect("a tube with the inner corner edge");
    let corner_edge = edge_at(&r, bi, DVec3::new(mm(40.0), mm(-20.0), 0.0));
    s.add("gusset", move |p| {
        p.set("edges", ParamValue::Query(vec![corner_edge]));
        p.set("length", expr("16 mm"));
        p.set("thickness", expr("50 mm"));
    });
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
}

/// End cap's manipulators as std's (audit-part-studio M15): a 5 mm cap on the free end at the origin of an SHS
/// 40x40 member: the thickness arrow from the end face, its tip on the cap's far face (x = -5 mm), and the side's
/// offset arrow; dragging the thickness to 8 mm runs std's change function (8 mm, the same side).
#[test]
fn end_cap_manipulators_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    let end = face_at(&r, 0, DVec3::new(0.0, 0.0, 0.0));
    let cap = s.add("endcap", move |p| {
        p.set("faces", ParamValue::Query(vec![end]));
        p.set("thickness", expr("5 mm"));
    });
    let r = s.ok();
    // std: without Opposite direction the member's end moves in by the thickness and the cap fills it (live
    // c2-cov-frame-endcap: the member ends at 494, its 6 mm cap at 494..500).
    let xs = |i: usize| r.context.bodies[i].shape.bounding_box(true).map(|b| (b.min.x, b.max.x)).expect("a box");
    assert!(near(xs(0).0, mm(5.0), 1e-7) && near(xs(0).1, mm(200.0), 1e-7), "member {:?}", xs(0));
    assert!(near(xs(1).0, 0.0, 1e-7) && near(xs(1).1, mm(5.0), 1e-7), "cap {:?}", xs(1));
    let m = &r.display.feature_state(cap).expect("state").manipulators;
    let Some((key, thick @ M::Linear { base, direction, offset, .. })) = m.iter().find(|(k, _)| k == "Thickness manipulator") else { panic!("{m:?}") };
    let tip = *base + *direction * *offset;
    assert!(near(tip.x, mm(5.0), 1e-9), "the tip on the member's new end (std): {m:?}");
    assert!(m.iter().any(|(k, x)| k == "Offset manipulator" && matches!(x, M::Linear { offset, .. } if offset.abs() < 1e-12)), "{m:?}");
    let mut moved = thick.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset *= 8.0 / 5.0;
    }
    let f = s.ps.features.iter().find(|f| f.id == cap).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "endcap", f.id, &f.name, &s.units, &f.params, key, &moved).expect("std's change function ran");
    let vars = std::collections::BTreeMap::new();
    let ev = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &vars);
    assert!(near(ev.length("thickness").unwrap(), mm(8.0), 1e-9), "{changed:?}");
    assert!(!ev.bool("thicknessDirection"), "{changed:?}");
}

/// A partial flange's bound handles as std's (live feel cov-1120 S1): on the flange edge, each at its bound (10 mm in
/// from either end of the 60 mm edge), keyed as std keys them; a drag of the start one to 28.9 mm runs std's
/// `flangeManipulatorChange`, which sets End conditions › Distance.
#[test]
fn partial_flange_bound_handles_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let mut s = plate();
    let r = s.ok();
    let edge = edge_at(&r, 0, DVec3::new(mm(30.0), mm(40.0), mm(2.0)));
    let flange = s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
        p.set("isPartialFlange", ParamValue::Bool(true));
        p.set("firstBoundOffset", expr("10 mm"));
        p.set("hasSecondBound", ParamValue::Bool(true));
        p.set("secondBoundOffset", expr("10 mm"));
    });
    let r = s.ok();
    let m = &r.display.feature_state(flange).expect("state").manipulators;
    let tip = |key: &str| match m.iter().find(|(k, _)| k == key) {
        Some((_, M::Linear { base, direction, offset, primary, .. })) => (*base + *direction * *offset, primary.clone()),
        _ => panic!("no {key}: {m:?}"),
    };
    let (start, end) = (tip("Partial flange on start edge manipulator"), tip("Partial flange on end edge manipulator"));
    let mut xs = [start.0.x / mm(1.0), end.0.x / mm(1.0)];
    xs.sort_by(f64::total_cmp);
    assert!(near(xs[0], 10.0, 1e-9) && near(xs[1], 50.0, 1e-9) && [start.0, end.0].iter().all(|p| near(p.y, mm(40.0), 1e-9)), "tips {start:?} {end:?}");
    assert_eq!((start.1.as_deref(), end.1.as_deref()), (Some("firstBoundOffset"), Some("secondBoundOffset")));
    assert!(m.iter().all(|(_, x)| matches!(x, M::Linear { tangential: true, .. })), "std's TANGENTIAL style: {m:?}");
    let (key, first) = m.iter().find(|(k, _)| k.contains("start")).cloned().unwrap();
    let mut moved = first.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = mm(28.9);
    }
    let f = s.ps.features.iter().find(|f| f.id == flange).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "sheetMetalFlange", f.id, &f.name, &s.units, &f.params, &key, &moved).expect("std's change function ran");
    let vars = std::collections::BTreeMap::new();
    let ev = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &vars);
    assert!(near(ev.length("firstBoundOffset").unwrap(), mm(28.9), 1e-9), "{changed:?}");
}

/// Frame trim to a plane through the member's axis cuts it lengthwise: std's FRAME_LENGTHWISE_TRIM, nothing trimmed
/// (live ft103-face-top, -face-front); a plane across it still trims.
#[test]
fn a_frame_trim_along_the_member_fails_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(-100.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    let (id0, whole) = (r.context.bodies[0].id.clone(), volume(&r, 0));
    for (plane, fails) in [(DatumPlane::Top, true), (DatumPlane::Front, true), (DatumPlane::Right, false)] {
        let id = id0.clone();
        let f = s.add("frameTrim", move |p| {
            p.set("trimType", en("FACE"));
            p.set("targets", ParamValue::Query(vec![Reference::Body(id)]));
            p.set("tool", ParamValue::Query(vec![Reference::Plane(plane)]));
        });
        let r = s.regen();
        let st = r.display.features.iter().find(|x| x.id == f).unwrap();
        let failed = st.status == FeatureStatus::Error && st.message.as_deref() == Some("Trim produces start face adjacent to an end face.");
        assert_eq!(failed, fails, "{plane:?}: {:?} {:?}", st.status, st.message);
        assert!(fails || volume(&r, 0) < whole, "{plane:?} trims nothing");
        s.ps.features.retain(|x| x.id != f);
    }
}

/// Ordered groups whose members overlap along their length: std's FRAME_LENGTHWISE_TRIM whichever group is first
/// (live ft63-groups-overlap, -swap: Frame 2 on Frame 1's edge), nothing trimmed.
#[test]
fn a_group_trim_of_members_side_by_side_fails_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = polyline(&mut sk, &[(-100.0, 0.0), (100.0, 0.0)], false);
    let b = polyline(&mut sk, &[(-100.0, 20.0), (100.0, 20.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &[a[0], b[0]], "SHS 40x40x3", "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let ids = [r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone()];
    for order in [[0, 1], [1, 0]] {
        let ids = ids.clone();
        let f = s.add("frameTrim", move |p| {
            let g = |id: &noshape_model::reference::BodyId| {
                let mut v = ParamValues::default();
                v.set("frames", ParamValue::Query(vec![Reference::Body(id.clone())]));
                v
            };
            p.set("frameGroups", ParamValue::Array(order.iter().map(|&i| g(&ids[i])).collect()));
        });
        let r = s.regen();
        let st = r.display.features.iter().find(|x| x.id == f).unwrap();
        assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Trim produces start face adjacent to an end face.")), "{order:?}");
        s.ps.features.retain(|x| x.id != f);
    }
}

/// End cap on a member's wall is std's INVALID_CAP_FACE_SELECTED_ERROR at Faces (live ec73-side-face, ec123-perp: the
/// other member's top in front of the end); on its end it caps.
#[test]
fn an_end_cap_on_a_members_wall_fails_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(-100.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
    let r = s.ok();
    for (at, fails) in [(DVec3::new(0.0, 0.0, mm(20.0)), true), (DVec3::new(mm(100.0), 0.0, 0.0), false)] {
        let face = face_at(&r, 0, at);
        let f = s.add("endcap", move |p| {
            p.set("faces", ParamValue::Query(vec![face]));
            p.set("thickness", expr("5 mm"));
        });
        let r = s.regen();
        let st = r.display.features.iter().find(|x| x.id == f).unwrap();
        let failed = st.status == FeatureStatus::Error && st.message.as_deref() == Some("Invalid selection. Select either end or start face of frame segment to build a cap.");
        assert_eq!(failed, fails, "{at:?}: {:?} {:?}", st.status, st.message);
        s.ps.features.retain(|x| x.id != f);
    }
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_butt_endcap_gusset_and_trim() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "SHS 40x40x3", "BUTT");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let rows = cut_list(&r.context, None);
    let mut lens: Vec<f64> = rows.iter().map(|x| x.length.unwrap()).collect();
    lens.sort_by(f64::total_cmp);
    assert!(near(lens[0], mm(80.0), 1e-7) && near(lens[1], mm(220.0), 1e-7), "{lens:?}");
    assert!(rows.iter().all(|x| near(x.angle1.unwrap(), 0.0, 1e-9) && near(x.angle2.unwrap(), 0.0, 1e-9)));
    // End cap on the free end at the origin.
    let end = face_at(&r, 0, DVec3::new(0.0, 0.0, 0.0));
    s.add("endcap", move |p| {
        p.set("faces", ParamValue::Query(vec![end]));
        p.set("thickness", expr("5 mm"));
    });
    // Gusset in the inner corner.
    let corner_edge = edge_at(&r, 1, DVec3::new(mm(180.0), mm(20.0), 0.0));
    s.add("gusset", move |p| {
        p.set("edges", ParamValue::Query(vec![corner_edge]));
        p.set("length", expr("30 mm"));
        p.set("thickness", expr("5 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 4);
    assert!(near(volume(&r, 2), mm(40.0).powi(2) * mm(5.0), 1e-13), "end cap volume {}", volume(&r, 2));
    assert!(near(volume(&r, 3), mm(30.0).powi(2) * 0.5 * mm(5.0), 1e-13), "gusset volume {}", volume(&r, 3));
    let rows = cut_list(&r.context, None);
    assert!(rows.iter().any(|x| x.description.starts_with("End cap")));
    assert!(rows.iter().any(|x| x.description.starts_with("Gusset")));
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_trim_groups_and_face() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0)], false);
    let b = polyline(&mut sk, &[(100.0, -50.0), (100.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &[a[0], b[0]], "SHS 40x40x3", "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let (ida, idb) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
    s.add("frameTrim", move |p| {
        let g = |id: noshape_model::reference::BodyId| {
            let mut v = ParamValues::default();
            v.set("frames", ParamValue::Query(vec![Reference::Body(id)]));
            v
        };
        p.set("frameGroups", ParamValue::Array(vec![g(ida), g(idb)]));
    });
    let r = s.ok();
    let area = mm(40.0).powi(2) - mm(34.0).powi(2);
    assert!(near(volume(&r, 0), area * mm(200.0), 1e-12));
    assert!(near(volume(&r, 1), area * mm(80.0), 1e-12), "trimmed {}", volume(&r, 1));
    // Face trim with a plane at x = 150 mm keeps its front (x > 150 mm) unless flipped, as std's opSplitPart KEEP_FRONT.
    let id0 = r.context.bodies[0].id.clone();
    s.add("cPlane", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("offset", expr("150 mm"));
    });
    let r = s.ok();
    let plane_ref = r.context.planes.last().map(|p| p.reference.clone()).unwrap();
    s.add("frameTrim", move |p| {
        p.set("trimType", en("FACE"));
        p.set("targets", ParamValue::Query(vec![Reference::Body(id0)]));
        p.set("tool", ParamValue::Query(vec![plane_ref]));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0), area * mm(50.0), 1e-12), "face trimmed {}", volume(&r, 0));
    // A plane past the part, its back kept, cuts nothing: OK with std's FRAME_TRIM_FAILED info (live ft63-face-bounds).
    let id0 = r.context.bodies[0].id.clone();
    s.add("cPlane", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("offset", expr("300 mm"));
    });
    let r = s.ok();
    let plane_ref = r.context.planes.last().map(|p| p.reference.clone()).unwrap();
    let f = s.add("frameTrim", move |p| {
        p.set("trimType", en("FACE"));
        p.set("targets", ParamValue::Query(vec![Reference::Body(id0)]));
        p.set("tool", ParamValue::Query(vec![plane_ref]));
        p.set("flipTrim", ParamValue::Bool(true));
    });
    let r = s.regen();
    let st = r.display.features.iter().find(|x| x.id == f).unwrap();
    assert!(st.status == FeatureStatus::Info && st.message.as_deref() == Some("Failed to trim some segments."), "{:?} {:?}", st.status, st.message);
    assert!(near(volume(&r, 0), area * mm(50.0), 1e-12), "untrimmed {}", volume(&r, 0));
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_side_edges_run_along_the_path() {
    // std's sweep runs a straight member's long edges from the path's start to its end (an extrude's run back toward
    // its sketch): c2-hgr-riser-weldment's Linear pattern 1 steps along one, opposite, up a post swept down.
    for (from, to) in [((0.0, 0.0), (200.0, 0.0)), ((200.0, 0.0), (0.0, 0.0))] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let ids = polyline(&mut sk, &[from, to], false);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        frame_on(&mut s, sid, &ids, "SHS 40x40x3", "MITER");
        let r = s.ok();
        let along = DVec3::new(to.0 - from.0, to.1 - from.1, 0.0).normalize();
        let long: Vec<f64> = r.context.bodies[0]
            .shape
            .edges()
            .iter()
            .filter_map(|e| e.edge_info().ok())
            .filter(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.end - i.start).length() > mm(150.0))
            .map(|i| (i.end - i.start).normalize().dot(along))
            .collect();
        assert!(long.len() >= 8, "long edges of the tube: {}", long.len());
        assert!(long.iter().all(|d| *d > 1.0 - 1e-9), "path {from:?} -> {to:?}: senses {long:?}");
    }
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_profiles_and_curved_path() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let arc = sk.add_arc_angles(DVec2::ZERO, mm(100.0), 0.0, PI / 2.0).0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &[arc], "round tube 20x2", "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let area = PI * (mm(10.0).powi(2) - mm(8.0).powi(2));
    let v = volume(&r, 0);
    assert!(near(v, area * mm(100.0) * PI / 2.0, 1e-9 * v.max(1e-9) + 1e-12), "curved volume {v}");
    // Unknown profile: clear error.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, "nonsense 1x2", "MITER");
    let (st, msg) = s.last_status();
    assert_eq!(st, FeatureStatus::Error);
    assert!(msg.contains("Unknown frame profile"), "{msg}");
    // Angle, L, channel and I-beam profiles sweep along a line.
    for prof in ["L 40x40x4", "UPN 100", "IPE 100", "RHS 60x40x3", "Flat bar 40x10"] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0)], false);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        frame_on(&mut s, sid, &ids, prof, "MITER");
        let r = s.ok();
        assert_eq!(r.context.bodies.len(), 1, "{prof}");
        let rows = cut_list(&r.context, None);
        assert!(near(rows[0].length.unwrap(), mm(100.0), 1e-9), "{prof}: {rows:?}");
    }
}


#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn frame_sketch_profile_tangent_merge_and_limit_ends() {
    // Profile sketch of this Part Studio (20 x 20 tube, 2 mm wall): only the
    // ring region is material.
    let mut s = Studio::new();
    let mut psk = noshape_sketch::Sketch::new();
    polyline(&mut psk, &[(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)], true);
    polyline(&mut psk, &[(-8.0, -8.0), (8.0, -8.0), (8.0, 8.0), (-8.0, 8.0)], true);
    let pid = s.sketch(Reference::Plane(DatumPlane::Right), psk);
    let pname = s.ps.features.iter().find(|f| f.id == pid).unwrap().name.clone();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &ids, &pname, "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    for i in 0..2 {
        assert!(near(volume(&r, i), mm(144.0) * 1e-3 * mm(100.0), 1e-12), "sketch profile volume {}", volume(&r, i));
    }
    let rows = cut_list(&r.context, None);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].qty, 2);
    assert!(near(rows[0].length.unwrap(), mm(110.0), 1e-7));

    // Line - arc - line: tangent segments merge into one part.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p0 = sk.add_point(DVec2::new(0.0, 0.0));
    let p1 = sk.add_point(DVec2::new(mm(100.0), 0.0));
    let p2 = sk.add_point(DVec2::new(mm(150.0), mm(50.0)));
    let p3 = sk.add_point(DVec2::new(mm(150.0), mm(150.0)));
    let l0 = sk.add_line_between(p0, p1).unwrap().0;
    let c = sk.add_point(DVec2::new(mm(100.0), mm(50.0)));
    let a = sk.add_arc_between(c, p1, p2).unwrap().0;
    let l1 = sk.add_line_between(p2, p3).unwrap().0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    frame_on(&mut s, sid, &[l0, a, l1], "CHS 21.3x2.3", "MITER");
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let area = PI * (mm(10.65).powi(2) - mm(8.35).powi(2));
    let path = mm(200.0) + PI / 2.0 * mm(50.0);
    assert!(near(volume(&r, 0), area * path, area * path * 1e-4), "merged volume {}", volume(&r, 0));

    // Limit frame ends: the free end nearest a plane is extended to it.
    let mut s = Studio::new();
    s.add("cPlane", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("offset", expr("120 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let pref = r.context.planes.last().map(|p| p.reference.clone()).unwrap();
    s.add("frame", move |p| {
        p.set("profileSketch", ParamValue::Text("SHS 20x20x2".into()));
        p.set("selections", entities(sid, &ids));
        p.set("trim", ParamValue::Bool(true));
        p.set("trimPlanes", ParamValue::Query(vec![pref]));
    });
    let r = s.ok();
    let rows = cut_list(&r.context, None);
    assert!(near(rows[0].length.unwrap(), mm(120.0), 1e-7), "{rows:?}");

    // Closed loop with butt corners: every member runs through at one end
    // and butts at the other (pinwheel), keeping the path lengths.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 100.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    frame_on(&mut s, sid, &ids, "RHS 60x40x3", "COPED_BUTT");
    let r = s.ok();
    let total: f64 = (0..4).map(|i| volume(&r, i)).sum();
    let area = mm(60.0) * mm(40.0) - mm(54.0) * mm(34.0);
    assert!(near(total, area * mm(600.0), 1e-12), "pinwheel volume {total}");
}

/// Convert of a 60 × 20 × 1 plate with every field at its default, as Sheet
/// metal model and as Flex PCB model (live request 1621, qa5 PCB-CONVERT):
/// each face a wall 1.6 mm thick outward, all 12 edges rips trimming 0.02 mm:
/// 6 separate parts (1914.88256 ×2, 92.09856 ×2, 30.65856 ×2 mm³).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn convert_a_plate_with_defaults_makes_six_walls() {
    for ty in ["sheetMetalStart", "pcbStart"] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (0.0, 20.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = s.regen();
        let key = r.display.sketches[0].regions[0].key.clone();
        s.add("extrude", move |p| {
            p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
            p.set("depth", expr("1 mm"));
        });
        let r = s.ok();
        let body = r.context.bodies[0].id.clone();
        s.add(ty, move |p| {
            p.set("process", en("CONVERT"));
            p.set("partToConvert", ParamValue::Query(vec![Reference::Body(body)]));
        });
        let r = s.ok();
        let mut v: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap() * 1e9).collect();
        v.sort_by(f64::total_cmp);
        let want = [30.65856, 30.65856, 92.09856, 92.09856, 1914.88256, 1914.88256];
        assert!(v.len() == 6 && v.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{ty}: {v:?}");
    }
}

/// Convert like Onshape (live G34d): the top and +X faces of a 40 x 30 x 20
/// block (the other four excluded), 1 mm thick, bend radius 1 mm, minimal gap
/// 0.02 mm. Walls are built outward from the faces; with no bend edges they
/// meet at an edge-joint rip (each stops 0.02 short of the other's face, the
/// outer corner open) and become two parts.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn convert_rips_and_bends_like_onshape() {
    let block_inward = |bend: bool, inward: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = s.regen();
        let key = r.display.sketches[0].regions[0].key.clone();
        s.add("extrude", move |p| {
            p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
            p.set("depth", expr("20 mm"));
        });
        let r = s.ok();
        let body = r.context.bodies[0].id.clone();
        let exclude: Vec<Reference> = [(20.0, 15.0, 0.0), (0.0, 15.0, 10.0), (20.0, 0.0, 10.0), (20.0, 30.0, 10.0)]
            .iter()
            .map(|&(x, y, z)| face_at(&r, 0, DVec3::new(mm(x), mm(y), mm(z))))
            .collect();
        let bends = if bend { vec![edge_at(&r, 0, DVec3::new(mm(40.0), mm(15.0), mm(20.0)))] } else { Vec::new() };
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("CONVERT"));
            p.set("partToConvert", ParamValue::Query(vec![Reference::Body(body)]));
            p.set("facesToExclude", ParamValue::Query(exclude));
            p.set("bends", ParamValue::Query(bends));
            set_model(p, "1 mm", "1 mm");
            p.set("oppositeDirection", ParamValue::Bool(inward));
        });
        s
    };
    let block = |bend: bool| block_inward(bend, false);
    let bbox = |r: &RegenResult, bi: usize| r.context.bodies[bi].shape.bounding_box(true).unwrap();
    let mm3 = |v: f64| v * 1e9;
    // Find the body whose box starts at x = 0 (the top wall) and the other.
    let walls = |r: &RegenResult| {
        assert_eq!(r.context.bodies.len(), 2, "two parts");
        if bbox(r, 0).min.x < mm(1.0) { (0, 1) } else { (1, 0) }
    };

    // No bends: an edge-joint rip, two parts.
    let mut s = block(false);
    let r = s.ok();
    let (top, side) = walls(&r);
    assert!(near(mm3(volume(&r, top)), 1199.4, 1e-6) && near(mm3(volume(&r, side)), 599.4, 1e-6), "{} {}", mm3(volume(&r, top)), mm3(volume(&r, side)));
    let (bt, bs) = (bbox(&r, top), bbox(&r, side));
    assert!(near(bt.max.x, mm(39.98), 1e-6) && near(bt.min.z, mm(20.0), 1e-6) && near(bt.max.z, mm(21.0), 1e-6), "{bt:?}");
    assert!(near(bs.min.x, mm(40.0), 1e-6) && near(bs.max.x, mm(41.0), 1e-6) && near(bs.max.z, mm(19.98), 1e-6), "{bs:?}");
    for bi in [top, side] {
        assert!(r.context.sheet_metal.contains_key(&r.context.bodies[bi].id), "both parts are sheet metal");
    }
    // Make joint on the walls' facing ends: they already meet at a joint.
    let end_top = face_at(&r, top, DVec3::new(mm(39.98), mm(15.0), mm(20.5)));
    let end_side = face_at(&r, side, DVec3::new(mm(40.5), mm(15.0), mm(19.98)));
    s.add("sheetMetalMakeJoint", move |p| {
        p.set("entities", ParamValue::Query(vec![end_top, end_side]));
        p.set("joint", en("BEND"));
    });
    let (st, msg) = s.last_status();
    assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "An internal edge cannot be used to create a joint."));

    // Material inward (live c2-sm-corner-break's converted box): each wall stops short of the other's inner face by the
    // clearance, the corner square left open.
    let r = block_inward(false, true).ok();
    let (top, side) = walls(&r);
    assert!(near(mm3(volume(&r, top)), 1169.4, 1e-6) && near(mm3(volume(&r, side)), 569.4, 1e-6), "{} {}", mm3(volume(&r, top)), mm3(volume(&r, side)));
    let (bt, bs) = (bbox(&r, top), bbox(&r, side));
    assert!(near(bt.max.x, mm(38.98), 1e-6) && near(bs.max.z, mm(18.98), 1e-6), "{bt:?} {bs:?}");

    // The edge as a bend: one part (Onshape 1810.6858347057712, 14 faces).
    let mut s = block(true);
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    assert!(near(mm3(volume(&r, 0)), 1810.6858347057712, 1e-6), "{}", mm3(volume(&r, 0)));
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 14);
    // The bend changed to a rip (Joint): edge joint, butt joint either way.
    for (style, total, top_x, side_z) in [("EDGE", 1798.8, 39.98, 19.98), ("BUTT", 1829.4, 41.0, 19.98), ("BUTT2", 1829.4, 39.98, 21.0)] {
        let mut s2 = block(true);
        let r = s2.ok();
        let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap().clone();
        let bf = data.bends[0].inner_faces[0].clone();
        s2.add("sheetMetalJoint", move |p| {
            p.set("entity", ParamValue::Query(vec![Reference::Face((*bf).clone())]));
            p.set("jointType", en("RIP"));
            p.set("hasStyle", ParamValue::Bool(true));
            p.set("jointStyle", en(style));
        });
        let r = s2.ok();
        let (top, side) = walls(&r);
        let v = mm3(volume(&r, top) + volume(&r, side));
        assert!(near(v, total, 1e-6), "{style}: {v}");
        assert!(near(bbox(&r, top).max.x, mm(top_x), 1e-6) && near(bbox(&r, side).max.z, mm(side_z), 1e-6), "{style}: {:?} {:?}", bbox(&r, top), bbox(&r, side));
    }
}


/// live fr121-*: a 20 mm tube errors on a closed edge (an r 6 or r 10 circle, FRAME_CANDIDATE_FACES) and where the
/// profile reaches past the path's centre of curvature (the 12 x 6 ellipse, the spline: FRAME_SWEEP_FAILED); an
/// r 12 quarter arc sweeps. Live's texts (behaviours "Frame error texts"): "Cannot identify frame segment start and
/// end faces." and "Failed to sweep along specified path.".
#[test]
fn a_frame_on_a_closed_or_too_tight_curve_fails_as_live() {
    type Add = fn(&mut noshape_sketch::Sketch) -> u32;
    let (no_caps, failed) = ("Cannot identify frame segment start and end faces.", "Failed to sweep along specified path.");
    let cases: [(&str, Add, &str); 7] = [
        ("circle r6", |sk| sk.add_circle(DVec2::new(mm(90.0), mm(-67.0)), mm(6.0)).0, no_caps),
        ("circle r10", |sk| sk.add_circle(DVec2::new(mm(80.0), mm(-15.0)), mm(10.0)).0, no_caps),
        ("ellipse 12x6", |sk| sk.add_ellipse(DVec2::new(mm(330.0), mm(-10.0)), DVec2::new(mm(12.0), 0.0), mm(6.0)).0, failed),
        ("spline", |sk| {
            let pts = [(105.0, -75.0), (115.0, -60.0), (125.0, -72.0), (135.0, -58.0)].map(|(x, y)| DVec2::new(mm(x), mm(y)));
            sk.add_fit_spline(&pts).unwrap().0
        }, failed),
        ("arc r10", |sk| sk.add_arc_angles(DVec2::new(mm(65.0), mm(-70.0)), mm(10.0), 0.0, PI / 2.0).0, ""),
        ("arc r12", |sk| sk.add_arc_angles(DVec2::new(mm(65.0), mm(-70.0)), mm(12.0), 0.0, PI / 2.0).0, ""),
        ("arc r25", |sk| sk.add_arc_angles(DVec2::ZERO, mm(25.0), 0.0, PI / 2.0).0, ""),
    ];
    for (what, add, want) in cases {
        let ok = want.is_empty();
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let id = add(&mut sk);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        frame_on(&mut s, sid, &[id], "SHS 20x20x2", "MITER");
        let (st, msg) = s.last_status();
        assert_eq!(st == FeatureStatus::Ok, ok, "{what}: {st:?} {msg}");
        assert!(ok || msg == want, "{what}: {msg}");
        if what == "arc r10" {
            // The tube's inner wall on the arc's axis (live merge-off Part 12: 2261.9467 mm³, 3 cylinders, 6 planes).
            let r = s.regen();
            let v = volume(&r, 0);
            assert!(near(v, mm(2261.9467) * 1e-6, v * 1e-5), "{what}: {v}");
            let faces = r.context.bodies[0].shape.faces();
            let cyl = faces.iter().filter(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).count();
            let planes = faces.iter().filter(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Plane { .. })).count();
            assert_eq!((cyl, planes, faces.len()), (3, 6, 9), "{what}");
        }
    }
}

/// Merge tangent segments on a block's top loop past a filleted corner (live fr121-top-loop): the right line, the
/// fillet's arc and the back line make one closed composite part; the front line stays a part of its own.
#[test]
fn a_tangent_run_of_a_blocks_top_loop_is_a_closed_composite() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.regen();
    let key = r.display.sketches[0].regions[0].key.clone();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let corner = edge_at(&r, 0, DVec3::new(mm(60.0), mm(40.0), mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![corner]));
        p.set("radius", expr("10 mm"));
    });
    let r = s.ok();
    let at = |x: f64, y: f64| edge_at(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)));
    let picks = vec![at(30.0, 0.0), at(60.0, 15.0), at(55.0, 35.0), at(25.0, 40.0)];
    s.add("frame", move |p| {
        p.set("profileSketch", ParamValue::Text("SHS 20x20x2".into()));
        p.set("selections", ParamValue::Query(picks));
    });
    let r = s.ok();
    let composites: Vec<_> = r.context.bodies.iter().filter_map(|b| b.composite.as_ref()).map(|c| (c.members.len(), c.closed)).collect();
    assert_eq!(composites, [(3, true)]);
    assert_eq!(r.context.bodies.len(), 3, "the block, the front line's part and the composite");
}
