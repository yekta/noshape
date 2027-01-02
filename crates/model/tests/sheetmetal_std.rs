//! Built-in sheet metal features run by the standard library
//! (custom/std_feature.rs) against live's numbers (behaviours.md "G34";
//! docs/parity/workflow-sheet-metal.md SM1, SM3).

use glam::DVec3;
use noshape_model::configuration::ConfigValues;
use noshape_model::display::{BodyKind, FeatureStatus};
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, FeatureId, Reference};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};

fn mm(x: f64) -> f64 {
    x * 1e-3
}

fn expr(s: &str) -> ParamValue {
    ParamValue::Expr(ExprValue::new(s))
}

fn en(s: &str) -> ParamValue {
    ParamValue::Enum(s.into())
}

struct Studio {
    ps: PartStudio,
    units: UnitPrefs,
}

impl Studio {
    fn new() -> Self {
        noshape_model::custom::std_feature::set_std_sheet_metal(true);
        Self { ps: PartStudio::new(), units: UnitPrefs::default() }
    }

    fn add(&mut self, ty: &str, set: impl FnOnce(&mut ParamValues)) -> FeatureId {
        let mut f = self.ps.new_feature(ty, &self.units).unwrap_or_else(|| panic!("unknown feature {ty}"));
        set(&mut f.params);
        let id = f.id;
        self.ps.features.push(f);
        id
    }

    /// Regenerate; every feature must succeed (warnings allowed, suppressed ones too).
    fn ok(&mut self) -> RegenResult {
        let r = Regenerator::new().regenerate(&self.ps, &ConfigValues::default(), &self.units, &RegenOptions::default());
        for (f, s) in self.ps.features.iter().zip(&r.display.features) {
            // With std's FeatureScript notices (the failing call's stack).
            // (A model that can't be unfolded is a warning on live's server, its geometry kept, listed as failed.)
            let unfold = s.message.as_deref() == Some(noshape_model::regen::features::sheetmetal_ops::CANNOT_UNFOLD);
            assert!(unfold || matches!(s.status, FeatureStatus::Ok | FeatureStatus::Info | FeatureStatus::Warning | FeatureStatus::Suppressed), "{} ({}) failed: {:?} {:?}", f.name, f.type_id, s.message, noshape_model::custom::run::output_of(f.id).map(|o| o.notices));
        }
        r
    }

    /// A rectangle (0,0)–(w,h) mm on Top as a sketch; its region.
    fn rectangle(&mut self, w: f64, h: f64) -> Reference {
        self.rectangle_on(DatumPlane::Top, w, h)
    }

    /// A rectangle (0,0)–(w,h) mm on a default plane as a sketch; its region.
    fn rectangle_on(&mut self, plane: DatumPlane, w: f64, h: f64) -> Reference {
        self.rectangle_between(plane, (0.0, 0.0), (w, h))
    }

    /// A rectangle from corner to corner (mm) on a default plane as a sketch; its region.
    fn rectangle_between(&mut self, plane: DatumPlane, a: (f64, f64), b: (f64, f64)) -> Reference {
        let mut sk = noshape_sketch::Sketch::new();
        let p = [a, (b.0, a.1), b, (a.0, b.1)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
        let sketch = self.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(plane)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        let r = self.ok();
        let sk = r.display.sketches.iter().find(|s| s.feature == sketch).expect("sketch");
        let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
        Reference::SketchRegion { sketch, key }
    }
}

/// The sheet metal part (the one solid).
fn part(r: &RegenResult) -> usize {
    r.context.bodies.iter().position(|b| b.kind == BodyKind::Solid).expect("a part")
}

/// The part's edge through `p` (mm).
fn edge_at(r: &RegenResult, p: DVec3) -> Reference {
    let b = &r.context.bodies[part(r)];
    for (i, e) in b.shape.edges().iter().enumerate() {
        let v = noshape_kernel::make_vertex(p * 1e-3).unwrap();
        if noshape_kernel::distance(&v, e).is_ok_and(|d| d.distance < 1e-9) {
            return Reference::Edge((*b.edges[i]).clone());
        }
    }
    panic!("no edge at {p:?}");
}

fn volume_mm3(r: &RegenResult) -> f64 {
    r.context.bodies[part(r)].shape.volume().unwrap() * 1e9
}

/// Live hm1227-sm-flange-split: an 80 mm edge with a flange, a notch before the flange switched on later. The wall stands
/// on both pieces of the edge (30 mm each), and over the whole edge again without the notch.
#[test]
fn a_flange_stands_on_both_pieces_of_an_edge_a_notch_splits() {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let notch = s.rectangle_between(DatumPlane::Top, (30.0, -10.0), (50.0, 10.0));
    let cut = s.add("extrude", |p| {
        p.set("operationType", en("REMOVE"));
        p.set("entities", ParamValue::Query(vec![notch]));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("symmetric", ParamValue::Bool(true));
    });
    let volume = |s: &mut Studio, with_notch: bool| {
        s.ps.features.iter_mut().find(|f| f.id == cut).unwrap().suppressed = !with_notch;
        let r = s.ok();
        (volume_mm3(&r), r)
    };
    let (notched, _) = volume(&mut s, true);
    let (plate, r) = volume(&mut s, false);
    let edge = edge_at(&r, DVec3::new(40.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("15 mm"));
    });
    let (whole, _) = volume(&mut s, false);
    let (split, _) = volume(&mut s, true);
    assert!((split - notched - (whole - plate) * 60.0 / 80.0).abs() < 0.01, "the walls: {} mm³ of {}", split - notched, whole - plate);
    assert!((volume(&mut s, false).0 - whole).abs() < 1e-3);
}

/// G34: a 60 × 40 plate, 2 mm, bend radius 2, 20 mm flanges on the top
/// edges at y = 0 and x = 0 (live: 8511.4987 mm³, 24 faces; qa5 SM1).
fn g34() -> Studio {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(30.0, 0.0, 2.0)), edge_at(&r, DVec3::new(0.0, 20.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("20 mm"));
    });
    s
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flanges_on_adjacent_edges_match_live() {
    let r = g34().ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    assert!((volume_mm3(&r) - 8511.4987).abs() < 1e-3 && faces == 24, "{} mm³, {} faces", volume_mm3(&r), faces);
}

/// ui-parity start sm-box (live2 brv-flat.json, 11-19): Flange 1 on the plate's front top edge, then Flange 2 on its
/// right top edge (automatic miter): the corner vertex (60, -2, 4) and every face on it were created by Flange 1 (last
/// modified by Flange 2), so the vertex's feature is Flange 1 (live's related row, chip "Vertex of Flange 1").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_face_a_later_flange_exposes_keeps_its_walls_creator() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let front = edge_at(&r, DVec3::new(20.0, 0.0, 2.0));
    let f1 = s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![front])));
    let r = s.ok();
    let right = edge_at(&r, DVec3::new(60.0, 25.0, 2.0));
    s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![right])));
    let r = s.ok();
    let Reference::Vertex(v) = vertex_at(&r, DVec3::new(60.0, -2.0, 4.0)) else { unreachable!() };
    let noshape_model::reference::TopoName::Vertex { faces, .. } = &v else { panic!("{v:?}") };
    let creators: Vec<_> = faces.iter().map(|f| f.creator()).collect();
    assert!(creators.iter().all(|c| *c == Some(f1)), "{creators:?} (Flange 1 {f1:?})");
}

/// Live2 q-sm-creators-1119 A-rect: sm-box (Flange 1 front, Flange 2 right) and a Rectangle Corner at the vertex nearest
/// (60, 0, 2): the corner relief's cut faces are Corner 1's; the trimmed walls and the bend ends keep their flange.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_corner_reliefs_cut_faces_are_the_corner_features() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let front = edge_at(&r, DVec3::new(20.0, 0.0, 2.0));
    let f1 = s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![front])));
    let r = s.ok();
    let right = edge_at(&r, DVec3::new(60.0, 25.0, 2.0));
    let f2 = s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![right])));
    let r = s.ok();
    let b = &r.context.bodies[part(&r)];
    let at = DVec3::new(60.0, 0.0, 2.0) * 1e-3;
    let near = b.shape.vertices().iter().enumerate().filter_map(|(i, v)| Some((i, v.vertex_point().ok()?.distance(at)))).min_by(|a, b| a.1.total_cmp(&b.1)).expect("a vertex").0;
    let v = Reference::Vertex((*b.vertices[near]).clone());
    let corner = s.add("sheetMetalCorner", |p| {
        p.set("corner", ParamValue::Query(vec![v]));
        p.set("cornerStyle", en("RECTANGLE"));
    });
    let r = s.ok();
    let pins = [
        ((56.8611727, -1.0, 4.5694137), corner),
        ((56.8611727, 2.5694137, 1.0), corner),
        ((57.4305863, 3.1388273, 1.0), corner),
        ((61.0, 3.1388273, 4.5694137), corner),
        ((60.0, -1.0, 15.0694137), f1),
        ((61.0, 2.0, 15.0694137), f2),
        ((56.8611727, 0.0194052, 2.0194052), f1),
        ((59.9805948, 3.1388273, 2.0194052), f2),
    ];
    let got: Vec<_> = pins.iter().map(|((x, y, z), _)| creator_at(&r, DVec3::new(*x, *y, *z))).collect();
    let want: Vec<_> = pins.iter().map(|(_, f)| Some(*f)).collect();
    assert_eq!(got, want, "Corner 1 {corner:?}, Flange 1 {f1:?}, Flange 2 {f2:?}");
    let sh = &r.context.bodies[part(&r)].shape;
    assert_eq!((sh.faces().len(), sh.edges().len(), sh.vertices().len()), (28, 62, 36), "live's faces, edges, vertices");
}

/// The index of the part's face through `p` (mm), within 1 µm.
fn face_index_at(r: &RegenResult, p: DVec3) -> usize {
    let b = &r.context.bodies[part(r)];
    let v = noshape_kernel::make_vertex(p * 1e-3).unwrap();
    b.shape.faces().iter().position(|f| noshape_kernel::distance(&v, f).is_ok_and(|d| d.distance < 1e-6)).unwrap_or_else(|| panic!("no face at {p:?}"))
}
fn creator_at(r: &RegenResult, p: DVec3) -> Option<FeatureId> {
    let b = &r.context.bodies[part(r)];
    let v = noshape_kernel::make_vertex(p * 1e-3).unwrap();
    let Some(i) = b.shape.faces().iter().position(|f| noshape_kernel::distance(&v, f).is_ok_and(|d| d.distance < 1e-6)) else {
        let all: Vec<String> = b.shape.faces().iter().zip(&b.faces).map(|(f, n)| format!("{:?} {:.2} {:?}", f.centroid().unwrap_or_default() * 1e3, f.area().unwrap_or(0.0) * 1e6, n.creator())).collect();
        panic!("no face at {p:?}:\n{}", all.join("\n"));
    };
    b.faces[i].creator()
}

/// Live2 q-sm-creators-1119 B0 / B1: a partial Flange 1 on the plate's front edge (10 mm in from each end) makes its
/// Obround reliefs' cut faces; then a Rectangle Bend relief at each bend end: the second one creates the cut faces at
/// BOTH ends (each rebuilds every relief), the walls and bends stay Flange 1's (the bend's end too, on the relief's plane).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn the_latest_bend_relief_creates_every_reliefs_cut_faces() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let front = edge_at(&r, DVec3::new(30.0, 0.0, 2.0));
    let f1 = s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![front]));
        p.set("isPartialFlange", ParamValue::Bool(true));
        p.set("firstBoundType", en("BLIND"));
        p.set("firstBoundOffset", expr("10 mm"));
        p.set("hasSecondBound", ParamValue::Bool(true));
        p.set("secondBoundType", en("BLIND"));
        p.set("secondBoundOffset", expr("10 mm"));
    });
    let r = s.ok();
    let got = |r: &RegenResult, pts: &[(f64, f64, f64)]| pts.iter().map(|&(x, y, z)| creator_at(r, DVec3::new(x, y, z))).collect::<Vec<_>>();
    assert_eq!(got(&r, &[(7.875, 2.0, 1.0), (10.0, 3.0, 1.0), (52.125, 2.0, 1.0), (50.0, 3.0, 1.0)]), vec![Some(f1); 4], "the flange's own Obround reliefs");
    let relief = |s: &mut Studio, x: f64| {
        let r = s.ok();
        let end = vertex_at(&r, DVec3::new(x, -2.0, 4.0));
        s.add("sheetMetalBendRelief", |p| {
            p.set("bendRelief", ParamValue::Query(vec![end]));
            p.set("bendReliefStyle", en("RECTANGLE"));
        })
    };
    relief(&mut s, 50.0);
    let cuts = [(7.875, 2.53125, 1.0), (10.0, 3.53125, 1.0), (52.125, 2.53125, 1.0), (50.0, 3.53125, 1.0)];
    let r = s.ok();
    let before: Vec<_> = cuts[2..].iter().map(|&(x, y, z)| { let b = &r.context.bodies[part(&r)]; b.faces[face_index_at(&r, DVec3::new(x, y, z))].clone() }).collect();
    let br2 = relief(&mut s, 10.0);
    let r = s.ok();
    assert_eq!(got(&r, &cuts), vec![Some(br2); 4], "both ends' cut faces (Bend relief 2 {br2:?}, Flange 1 {f1:?})");
    // Bend relief 1's cut faces' names still find them (saved documents' sketch planes: qa compat 11-20, rocker-enclosure, dogbone).
    let found: Vec<Vec<(usize, usize)>> = before.iter().map(|n| r.context.bodies.find_untracked(noshape_model::regen::context::LookupKind::Face, n)).collect();
    let want: Vec<Vec<(usize, usize)>> = cuts[2..].iter().map(|&(x, y, z)| vec![(part(&r), face_index_at(&r, DVec3::new(x, y, z)))]).collect();
    assert_eq!(found, want, "Bend relief 1's cut faces by their names before Bend relief 2");
    assert_eq!(got(&r, &[(10.0, -1.0, 14.5), (30.0, -2.0, 14.5), (50.0, 0.0194052, 2.0194052)]), vec![Some(f1); 3], "the wall's end and side, the bend's end");
}

/// A Sized rectangle bend relief ends its depth past the bend's tangent line (live c2-cov-sm-bend-relief: a 100 x 60 x
/// 1.6 plate, R 2.3, a partial Inner flange 20 mm in from both ends, 11843.613306 mm³; Rectangle - Sized 6 mm at its
/// x 20 end cuts the slot to 8.3 mm in, 11835.365146 mm³; ours was 6.85 mm, 3.944 mm³ more).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_sized_relief_runs_its_depth_past_the_bend_as_live() {
    // Live c2-cov-sm-bend-relief: 6 mm deep, both end 8.3 mm in (the rectangle's far face, the obround's round tip).
    for (style, live) in [("SIZED_RECTANGLE", 11835.365146), ("SIZED_OBROUND", 11835.861306)] {
        let mut s = Studio::new();
        let region = s.rectangle(100.0, 60.0);
        s.add("sheetMetalStart", |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("1.6 mm"));
            p.set("radius", expr("2.3 mm"));
        });
        let r = s.ok();
        let front = edge_at(&r, DVec3::new(50.0, 0.0, 1.6));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![front]));
            p.set("flangeAlignment", en("INNER"));
            p.set("distance", expr("25 mm"));
            p.set("isPartialFlange", ParamValue::Bool(true));
            p.set("firstBoundType", en("BLIND"));
            p.set("firstBoundOffset", expr("20 mm"));
            p.set("hasSecondBound", ParamValue::Bool(true));
            p.set("secondBoundType", en("BLIND"));
            p.set("secondBoundOffset", expr("20 mm"));
        });
        let r = s.ok();
        assert!((volume_mm3(&r) - 11843.613306).abs() < 1e-3, "Flange 1: {} mm³", volume_mm3(&r));
        let b = &r.context.bodies[part(&r)];
        let at = DVec3::new(20.0, -1.6, 3.9) * 1e-3;
        let i = (0..b.vertices.len()).min_by(|&x, &y| {
            let d = |k: usize| b.shape.vertices()[k].vertex_point().map_or(f64::INFINITY, |q| q.distance(at));
            d(x).total_cmp(&d(y))
        }).unwrap();
        let end = Reference::Vertex((*b.vertices[i]).clone());
        s.add("sheetMetalBendRelief", |p| {
            p.set("bendRelief", ParamValue::Query(vec![end]));
            p.set("bendReliefStyle", en(style));
            p.set("bendReliefDepth", expr("6 mm"));
            p.set("extendBendRelief", ParamValue::Bool(true));
        });
        let r = s.ok();
        assert!((volume_mm3(&r) - live).abs() < 1e-3, "{style}: {} mm³", volume_mm3(&r));
    }
}

/// A flange leaves the plate's other top edges their references (std rebuilds
/// the part: its faces kept their names only by being on the old ones), so in
/// the Flange dialog's preview the next edge can still be picked (the preview's
/// own geometry can't).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flange_keeps_the_other_edges_references() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let side = edge_at(&r, DVec3::new(0.0, 20.0, 2.0));
    let edge = edge_at(&r, DVec3::new(30.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    assert_eq!(edge_at(&r, DVec3::new(0.0, 20.0, 2.0)), side);
}

/// qa5 3.2: a default Hem on G34's top edge at x = 60 (live: 9378.1835 mm³,
/// 33 faces: 27 plane, 6 cylinder).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn hem_on_g34_matches_live() {
    let mut s = g34();
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(60.0, 20.0, 2.0));
    s.add("sheetMetalHem", |p| p.set("edges", ParamValue::Query(vec![edge])));
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    let bodies: Vec<String> = r.context.bodies.iter().chain(r.context.fs_hidden_bodies.iter()).map(|b| format!("{:?} {:?} {} faces {:.4} mm³", b.kind, b.shape.bounding_box(true).map(|x| (x.min * 1e3, x.max * 1e3)), b.shape.faces().len(), b.shape.volume().unwrap_or(0.0) * 1e9)).collect();
    assert!((volume_mm3(&r) - 9378.1835).abs() < 1e-3 && faces == 33, "{} mm³, {} faces: {:#?} bodies {bodies:#?} hem {:?} {:?}", volume_mm3(&r), faces, face_report(&r), r.display.features.last().map(|f| (f.status, f.message.clone())), s.ps.features.last().and_then(|f| noshape_model::custom::run::output_of(f.id)).map(|o| o.notices));
}

/// The part's face through `p` (mm).
fn face_at(r: &RegenResult, p: DVec3) -> Reference {
    let b = &r.context.bodies[part(r)];
    for (i, f) in b.shape.faces().iter().enumerate() {
        let v = noshape_kernel::make_vertex(p * 1e-3).unwrap();
        if noshape_kernel::distance(&v, f).is_ok_and(|d| d.distance < 1e-9) {
            return Reference::Face((*b.faces[i]).clone());
        }
    }
    panic!("no face at {p:?}");
}

/// Live request 1614 (a): the same Tab merged into the plate's bottom face
/// (z = 0, coplanar with the sketch) is accepted too: 8911.4987 mm³, 28
/// faces (row 4.3).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn tab_merges_into_the_bottom_face() {
    let mut s = g34();
    let r = s.ok();
    let bottom = face_at(&r, DVec3::new(30.0, 20.0, 0.0));
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(20.0, 40.0), (40.0, 40.0), (40.0, 50.0), (20.0, 50.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("sheetMetalTab", |p| {
        p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("booleanUnionScope", ParamValue::Query(vec![bottom]));
    });
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    assert!((volume_mm3(&r) - 8911.4987).abs() < 1e-3 && faces == 28, "{} mm³, {faces} faces: {:#?}", volume_mm3(&r), face_report(&r));
}

/// Live request 1604, qa5: one Flange (y = 0, x = 0), a Hem on x = 60, a Tab
/// merged into the plate, a Corner at (2, 2, 2): Joint A (the rip, its edge
/// untouched since the Flange), Bend B (x = 0), Bend C (y = 0), Hem D (the
/// Hem rebuilt the plate, so its edges, then made its own; the same after
/// the Hem alone, request 1614).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn qa5_letters_follow_live() {
    use noshape_model::sheetmetal::BendKind;
    let mut s = g34();
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(60.0, 20.0, 2.0));
    s.add("sheetMetalHem", |p| p.set("edges", ParamValue::Query(vec![edge])));
    let r = s.ok();
    // The Hem alone already gives these letters (live request 1614 (b)).
    let order = |r: &RegenResult| {
        let data = r.context.sheet_metal.get(&r.context.bodies[part(r)].id).expect("data");
        let bend = |hem: bool, along_x: bool| data.bends.iter().find(|b| matches!(b.kind, BendKind::Hem) == hem && (hem || (b.axis.x.abs() > 0.9) == along_x)).map(|b| b.birth).expect("bend");
        assert_eq!(data.rips.len(), 1);
        (data.rips[0].birth, bend(false, false), bend(false, true), bend(true, false))
    };
    let (rip, x0, y0, hem) = order(&r);
    assert!(rip < x0 && x0 < y0 && y0 < hem, "Hem alone: rip {rip}, x = 0 {x0}, y = 0 {y0}, hem {hem}");
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(20.0, 40.0), (40.0, 40.0), (40.0, 50.0), (20.0, 50.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("sheetMetalTab", |p| {
        p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("booleanUnionScope", ParamValue::Query(vec![top]));
    });
    let r = s.ok();
    let v = vertex_at(&r, DVec3::new(2.0, 2.0, 2.0));
    s.add("sheetMetalCorner", |p| p.set("corner", ParamValue::Query(vec![v])));
    let (rip, x0, y0, hem) = order(&s.ok());
    assert!(rip < x0 && x0 < y0 && y0 < hem, "rip {rip}, x = 0 {x0}, y = 0 {y0}, hem {hem}");
}

/// qa5 SM2: a Tab (Sketch 2 on Top: x 20..40, y 40..50) merged into the
/// plate's top face (live: OK, like sm8 dom/fs-smprobe3-8.txt; ours said
/// "The tab must lie in the plane of a sheet metal wall").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn tab_merges_into_the_top_face() {
    let mut s = g34();
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(20.0, 40.0), (40.0, 40.0), (40.0, 50.0), (20.0, 50.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("sheetMetalTab", |p| {
        p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("booleanUnionScope", ParamValue::Query(vec![top]));
    });
    let r = s.ok();
    // The tab adds 20 × 10 × 2 mm to the part.
    assert!((volume_mm3(&r) - (8511.4987 + 400.0)).abs() < 1e-3, "{} mm³ {:#?}", volume_mm3(&r), face_report(&r));
}

/// The flat pattern of G34 (std-built, live's placement: the plate stays at
/// x 0..60, y 0..40; bend lines on the bends' centres, up).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flat_pattern_keeps_the_model_placement() {
    let r = g34().ok();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let (lo, hi) = flat.bounds();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-7;
    // Live dom/qa5-sm-flat.dxf (the same flanges): cut lines out to -18.5553
    // (20 mm flange: 16 flat + the 4.5553 bend allowance), bend lines UP at
    // -0.2777 (the allowance's centre).
    assert!(near(lo.x * 1e3, -18.5553093477) && near(lo.y * 1e3, -18.5553093477) && near(hi.x * 1e3, 60.0) && near(hi.y * 1e3, 40.0), "{lo:?} {hi:?}");
    assert_eq!(flat.loops.len(), 1);
    let mut lines: Vec<String> = flat.bend_lines.iter().map(|l| format!("{:.4} {:.4} {:.4} {:.4} {}", l.a.x * 1e3, l.a.y * 1e3, l.b.x * 1e3, l.b.y * 1e3, l.up)).collect();
    lines.sort();
    assert_eq!(lines, ["-0.2777 2.0000 -0.2777 40.0000 true", "60.0000 -0.2777 2.0000 -0.2777 true"]);
}

/// qa5 SM14: the flat's DXF as live writes it (samples/qa5-sm-flat.dxf):
/// Release 14, Onshape's whole layer table, the outline on
/// SHEETMETAL_CUT_LINES and the bend centre lines on SHEETMETAL_BEND_LINES_UP.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flat_dxf_is_written_as_live() {
    let r = g34().ok();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let dxf = noshape_model::sheetmetal::flat_dxf::flat_dxf(&flat, &Default::default()).unwrap();
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf)).unwrap().read().unwrap();
    assert_eq!(doc.version, acadrust::DxfVersion::AC1014);
    assert_eq!(doc.layers.iter().count(), 48);
    let mut layers: Vec<String> = doc.entities().map(|e| format!("{} {}", e.as_entity().entity_type(), e.common().layer)).collect();
    layers.sort();
    layers.dedup_by(|a, b| a == b);
    assert_eq!(layers, ["LINE SHEETMETAL_BEND_LINES_UP", "LINE SHEETMETAL_CUT_LINES"]);
}

/// The part's vertex at `p` (mm).
fn vertex_at(r: &RegenResult, p: DVec3) -> Reference {
    let b = &r.context.bodies[part(r)];
    let i = b.shape.vertices().iter().position(|v| v.vertex_point().is_ok_and(|q| q.distance(p * 1e-3) < 1e-9)).unwrap_or_else(|| panic!("no vertex at {p:?}"));
    Reference::Vertex((*b.vertices[i]).clone())
}

/// qa5 SM3 / live G34a: a Closed corner at the inner bend corner (2, 2, 2)
/// (8535.0418 mm³, 23 faces: PLANE 17, CYLINDER 4, OTHER 2; the bends run
/// into the corner, cylinders r4 372.3144324 / r2 186.1572163 on the front,
/// and end in OTHER faces of 10.4192 mm² 0.02 mm apart across the diagonal).
/// Live's 8535.0418 is its /massproperties figure, 0.124 low on the spline
/// bend ends; its regeneration's evVolume is 8535.1655548 (request 1606).
/// Ours is within 0.004 of that (live's x(θ) is a 50-pole fit, request 1602).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn closed_corner_matches_live() {
    let mut s = g34();
    let r = s.ok();
    let v = vertex_at(&r, DVec3::new(2.0, 2.0, 2.0));
    s.add("sheetMetalCorner", |p| {
        p.set("corner", ParamValue::Query(vec![v]));
        p.set("cornerStyle", en("CLOSED"));
    });
    let r = s.ok();
    let report = face_report(&r);
    let count = |kind: &str| report.iter().filter(|f| f.starts_with(kind)).count();
    assert!((volume_mm3(&r) - 8535.1655548).abs() < 0.01 && (count("PLANE"), count("CYLINDER"), count("OTHER")) == (17, 4, 2), "{} mm³: {report:#?}", volume_mm3(&r));
}

/// Two straight hems closed at their corner (live c2-cov2-sm-hem-jog's "Hem straight opposite closed": OK, its flat with
/// both hems unfolded off their own edges, 45° cuts at the corner, live/skasm/hem-jog-1121 flat.png): each 0.01 mm hem
/// bend joins its wall in the flat; ours laid both hems flipped under the plate, "Collision in sheet metal flat pattern."
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn closed_straight_hems_unfold_off_their_edges() {
    let mut s = Studio::new();
    let region = s.rectangle(120.0, 80.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("1.5 mm"));
        p.set("radius", expr("1.5 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(60.0, 80.0, 1.5)), edge_at(&r, DVec3::new(0.0, 40.0, 1.5))];
    s.add("sheetMetalHem", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("hemType", en("STRAIGHT"));
        p.set("oppositeDirection", ParamValue::Bool(true));
        p.set("length", expr("8 mm"));
        p.set("hemAlignment", en("OUTER"));
        p.set("hemCornerType", en("CLOSED"));
    });
    let r = s.ok();
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Ok, None));
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let (lo, hi) = flat.bounds();
    // The plate at y 0.., the hems out past its top (y 80) and left (x 0) edges.
    assert!(!flat.collides && flat.bend_lines.len() == 2 && lo.y * 1e3 > -1e-6 && hi.y * 1e3 > 85.0 && lo.x * 1e3 < -5.0, "{lo:?} {hi:?}, {} bend lines", flat.bend_lines.len());
}

/// A sized round corner relief smaller than its corner's bend-allowance square isn't cut, and the corner warns (live
/// c2-cov2-sm-corner-break-relief-joint's Corner 2, 5 mm round at a 1.6 mm sheet's 2.3 mm bends: WARNING
/// SHEET_METAL_CORNER_UNDER_SIZED); one large enough is cut without a warning. A sized square one alike (live workflow 27:
/// 3 mm at sm-box's Flange 1 corner warns).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn an_under_sized_corner_relief_warns() {
    let cases = [("SIZED_ROUND", "roundReliefDiameter"), ("SIZED_RECTANGLE", "squareReliefWidth")].into_iter().flat_map(|(st, id)| [(st, id, "1 mm", true), (st, id, "12 mm", false)]);
    for (style, id, diameter, warns) in cases {
        let mut s = g34();
        let r = s.ok();
        let before = volume_mm3(&r);
        let v = vertex_at(&r, DVec3::new(2.0, 2.0, 2.0));
        s.add("sheetMetalCorner", |p| {
            p.set("corner", ParamValue::Query(vec![v]));
            p.set("cornerStyle", en(style));
            p.set(id, expr(diameter));
        });
        let r = s.ok();
        let last = r.display.features.last().unwrap();
        let text = noshape_model::regen::custom_features::error_text("SHEET_METAL_CORNER_UNDER_SIZED");
        assert_ne!(text, "SHEET_METAL_CORNER_UNDER_SIZED");
        if warns {
            assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Warning, Some(text.as_str())), "{style} {diameter}");
        } else {
            assert!(last.status == FeatureStatus::Ok && volume_mm3(&r) < before - 1.0, "{style} {diameter}: {:?} {:?}, {} mm³ (before {before})", last.status, last.message, volume_mm3(&r));
        }
    }
}

/// Live2 round-relief-1227 (8, 10, 12, 15 mm in two takes): a sized round corner relief on G34's corner builds at every size
/// from 8 to 15 mm, one part of 25 faces and 53 edges. The volumes are what live's own faces enclose (its plates' areas, and
/// three times the inner cylinders'); its evVolume is 0.09 to 0.16 mm³ less, only on these corners, whose walls are lofted.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_sized_round_corner_relief_builds_at_every_size_as_live() {
    let mut wrong = Vec::new();
    for (d, live) in [(8, 8468.3312), (10, 8426.4535), (11, 8401.9844), (12, 8375.1610), (13, 8345.9826), (15, 8280.5552)] {
        let mut s = g34();
        let r = s.ok();
        let v = vertex_at(&r, DVec3::new(2.0, 2.0, 2.0));
        s.add("sheetMetalCorner", |p| {
            p.set("corner", ParamValue::Query(vec![v]));
            p.set("cornerStyle", en("SIZED_ROUND"));
            p.set("roundReliefDiameter", expr(&format!("{d} mm")));
        });
        let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
        let last = r.display.features.last().unwrap();
        let volume = volume_mm3(&r);
        let counts: Vec<(usize, usize)> = r.display.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| (b.face_refs.len(), b.edge_refs.len())).collect();
        if last.status != FeatureStatus::Ok || (volume - live).abs() > 0.01 || counts != [(25, 53)] {
            wrong.push(format!("{d} mm: {:?} {:?}, {volume:.4} mm³ (live {live}), (faces, edges) {counts:?}", last.status, last.message));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live G34 (b): after (a)'s Closed corner, a Joint on the corner rip picked
/// as the front wall's end edge, Rip, Butt joint - Direction 1: the front
/// wall runs through to x = −2 (its faces 992 mm²), Direction 2 the left one
/// (672 mm²); both bends are re-closed against the through wall, each end
/// one Bézier in the flat (live 1670 / 1676 / 1680): regen evVolume HIGH
/// 8601.820762 / 8601.821483 mm³, 23 faces, the through bend's end face
/// 13.3875875 mm², the other's 10.9812215.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn butt_joint_after_a_closed_corner_matches_live() {
    for (style, live, through) in [("BUTT", 8601.820762198602, 992.0), ("BUTT2", 8601.821482534566, 672.0)] {
        let mut s = g34();
        let r = s.ok();
        let v = vertex_at(&r, DVec3::new(2.0, 2.0, 2.0));
        s.add("sheetMetalCorner", |p| {
            p.set("corner", ParamValue::Query(vec![v]));
            p.set("cornerStyle", en("CLOSED"));
        });
        let r = s.ok();
        let end = edge_at(&r, DVec3::new(0.02, 0.0, 12.0));
        s.add("sheetMetalJoint", |p| {
            p.set("entity", ParamValue::Query(vec![end]));
            p.set("jointType", en("RIP"));
            p.set("hasStyle", ParamValue::Bool(true));
            p.set("jointStyle", en(style));
        });
        let r = s.ok();
        let areas: Vec<f64> = r.context.bodies[part(&r)].shape.faces().iter().map(|f| f.area().unwrap_or(0.0) * 1e6).collect();
        let has = |a: f64, tol: f64| areas.iter().any(|x| (x - a).abs() < tol);
        let n = areas.iter().filter(|x| (*x - through).abs() < 1e-3).count();
        eprintln!("{style}: {} mm³ (live {live}), {} faces", volume_mm3(&r), areas.len());
        assert!((volume_mm3(&r) - live).abs() < 0.01 && n == 2 && areas.len() == 23 && has(13.3875875, 1e-3) && has(10.9812215, 1e-3), "{style}: {} mm³ (live {live}), {n} faces of {through} mm²: {:#?}", volume_mm3(&r), face_report(&r));
        // The flat (live flat1676-butt-D1.dxf): the bend centre lines stop
        // where the bend ends cross them.
        if style == "BUTT" {
            let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
            let ends: Vec<glam::DVec2> = flat.bend_lines.iter().flat_map(|l| [l.a * 1e3, l.b * 1e3]).collect();
            for want in [glam::DVec2::new(0.171619, -0.277655), glam::DVec2::new(-0.277655, 0.908308)] {
                assert!(ends.iter().any(|e| e.distance(want) < 1e-3), "{want:?} not among {ends:?}");
            }
        }
    }
}

/// Live 1680: the butt joint after a Closed corner at another minimal gap,
/// bend radius and thickness. The flat's 45° plate-corner cut runs from
/// (P, R) to (R, P) with P = R + (K T + gap) / √2 (live's DXFs), and the
/// volume is live's Mass properties figure (its /massproperties accuracy:
/// 0.1 under its evVolume in the default case).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn butt_joint_plate_point_follows_gap_radius_and_thickness() {
    for (t, r_bend, gap, p_live, v_live) in [(2.0, 2.0, 0.1, 2.707107, 8598.152), (2.0, 4.0, 0.02, 4.650538, 8413.152), (1.0, 2.0, 0.02, 2.332340, 4307.62)] {
        let mut s = Studio::new();
        let region = s.rectangle(60.0, 40.0);
        s.add("sheetMetalStart", |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr(&format!("{t} mm")));
            p.set("radius", expr(&format!("{r_bend} mm")));
            p.set("minimalClearance", expr(&format!("{gap} mm")));
        });
        let r = s.ok();
        let edges = vec![edge_at(&r, DVec3::new(30.0, 0.0, t)), edge_at(&r, DVec3::new(0.0, 20.0, t))];
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(edges));
            p.set("distance", expr("20 mm"));
        });
        let r = s.ok();
        // The inner bend corner: the vertex nearest (R, R, T).
        let b = &r.context.bodies[part(&r)];
        let corner = DVec3::new(r_bend, r_bend, t) * 1e-3;
        let i = (0..b.vertices.len()).min_by(|x, y| {
            let d = |k: usize| b.shape.vertices()[k].vertex_point().map_or(f64::INFINITY, |q| q.distance(corner));
            d(*x).total_cmp(&d(*y))
        });
        let v = Reference::Vertex((*b.vertices[i.unwrap()]).clone());
        s.add("sheetMetalCorner", |p| {
            p.set("corner", ParamValue::Query(vec![v]));
            p.set("cornerStyle", en("CLOSED"));
        });
        let r = s.ok();
        let end = edge_at(&r, DVec3::new(gap, 0.0, 12.0));
        s.add("sheetMetalJoint", |p| {
            p.set("entity", ParamValue::Query(vec![end]));
            p.set("jointType", en("RIP"));
            p.set("hasStyle", ParamValue::Bool(true));
            p.set("jointStyle", en("BUTT"));
        });
        let r = s.ok();
        let case = format!("T {t} R {r_bend} gap {gap}");
        assert!((volume_mm3(&r) - v_live).abs() < 0.2, "{case}: {} mm³ (live {v_live})", volume_mm3(&r));
        let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
        let pts: Vec<glam::DVec2> = flat.loops.iter().flatten().map(|p| *p * 1e3).collect();
        for want in [glam::DVec2::new(p_live, r_bend), glam::DVec2::new(r_bend, p_live)] {
            assert!(pts.iter().any(|q| q.distance(want) < 1e-5), "{case}: {want:?} not on the flat's outline");
        }
    }
}

/// The part's faces: type, area (mm²) and a point on each (mm), for failures.
fn face_report(r: &RegenResult) -> Vec<String> {
    r.context.bodies[part(r)]
        .shape
        .faces()
        .iter()
        .map(|f| {
            let kind = match f.face_surface() {
                Ok(noshape_kernel::Surface::Plane(_)) => "PLANE",
                Ok(noshape_kernel::Surface::Cylinder { .. }) => "CYLINDER",
                _ => "OTHER",
            };
            let [u0, u1, v0, v1] = f.uv_bounds().unwrap_or_default();
            let p = f.point_at_uv((u0 + u1) * 0.5, (v0 + v1) * 0.5).unwrap_or_default() * 1e3;
            let c = f.centroid().unwrap_or_default() * 1e3;
            format!("{kind} {:.7} at ({:.3}, {:.3}, {:.3}) centroid ({:.5}, {:.5}, {:.5})", f.area().unwrap_or(0.0) * 1e6, p.x, p.y, p.z, c.x, c.y, c.z)
        })
        .collect()
}

/// Bend (sheetMetalBend) of the 60 × 40 plate along a sketch line across
/// it at x = 30, 90°: two walls and a bend, flat as long as the plate.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn bend_keeps_flat_length() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("3 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(30.0), mm(-10.0))), sk.add_point(glam::DVec2::new(mm(30.0), mm(50.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    s.add("sheetMetalBend", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![top]));
        p.set("bendAngle", expr("90 deg"));
    });
    let r = s.ok();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let size = flat.size() * 1e3;
    assert!((size.x.max(size.y) - 60.0).abs() < 1e-6 && (size.x.min(size.y) - 40.0).abs() < 1e-6, "{size:?}");
    // Its arc is a bend, not a hem, in the table (live workflow 11: "Bend B", qa SM-TABLE-HEM-NAME).
    let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
    assert!(data.bends.iter().all(|b| matches!(b.kind, noshape_model::sheetmetal::BendKind::Bend)), "{:?}", data.bends.iter().map(|b| &b.kind).collect::<Vec<_>>());
}

/// Corner break: a 5 mm fillet at a free corner of a 60 × 40 × 2 plate
/// (std applies it in the flat: the definition corner becomes an arc).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_fillets_a_free_corner() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let v = vertex_at(&r, DVec3::new(60.0, 40.0, 2.0));
    s.add("sheetMetalCornerBreak", |p| {
        p.set("entities", ParamValue::Query(vec![v]));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let expected = 60.0 * 40.0 * 2.0 - (25.0 - std::f64::consts::PI * 25.0 / 4.0) * 2.0;
    assert!((volume_mm3(&r) - expected).abs() < 1e-6, "{} mm³ vs {expected}", volume_mm3(&r));
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    assert!((flat.area() * 1e6 - expected / 2.0).abs() < 1e-4, "flat area {}", flat.area() * 1e6);
}

/// Corner breaks of half a side each take that side whole, their arcs meeting on it (live c2-sm-side-cuts-tab's Corner
/// break 1: R21 on a 42 mm edge): both corners of a 60 × 10 × 2 plate's end at R5.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_breaks_of_half_a_side_meet_on_it() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 10.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let corners = vec![vertex_at(&r, DVec3::new(60.0, 0.0, 2.0)), vertex_at(&r, DVec3::new(60.0, 10.0, 2.0))];
    s.add("sheetMetalCornerBreak", |p| {
        p.set("entities", ParamValue::Query(corners));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let expected = 60.0 * 10.0 * 2.0 - 2.0 * (25.0 - std::f64::consts::PI * 25.0 / 4.0) * 2.0;
    assert!((volume_mm3(&r) - expected).abs() < 1e-6, "{} mm³ vs {expected}", volume_mm3(&r));
}

/// A corner break on a plate with a flange at the tip of a tab, its other arm reaching further out than the tab's bend
/// line: the plate keeps all of that arm, the break takes only its corner (c2-sm-side-cuts-tab's Corner break 3 cut the
/// floor round Flange 2's tab in two).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_corner_break_keeps_the_plate_past_a_flanges_bend_line() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [(0.0, 0.0), (40.0, 0.0), (40.0, 15.0), (60.0, 15.0), (60.0, 10.0), (80.0, 10.0), (80.0, 15.0), (100.0, 15.0), (100.0, 40.0), (0.0, 40.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..pts.len() {
        sk.add_line_between(pts[i], pts[(i + 1) % pts.len()]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|x| x.feature == sketch).unwrap().regions[0].key.clone();
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(70.0, 10.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let before = volume_mm3(&r);
    let corner = vec![vertex_at(&r, DVec3::new(100.0, 40.0, 2.0))];
    s.add("sheetMetalCornerBreak", |p| {
        p.set("entities", ParamValue::Query(corner));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count(), 1);
    let expected = before - 25.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 2.0;
    assert!((volume_mm3(&r) - expected).abs() < 1e-6, "{} mm³ vs {expected}", volume_mm3(&r));
}

/// A part mirror (Add) of a flanged plate across its side merges the two plates: the mirrored flange's bend beside
/// the merged plate keeps its joint, not a rip (c2-sm-side-cuts-tab's Mirror 1: two mirrored bends turned rips).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_mirrored_flange_beside_a_merged_plate_keeps_its_bend() {
    use noshape_model::sheetmetal::BendKind;
    let mut s = Studio::new();
    let region = s.rectangle(40.0, 30.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(40.0, 15.0, 2.0)), edge_at(&r, DVec3::new(20.0, 30.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let (before, body) = (volume_mm3(&r), r.context.bodies[part(&r)].id.clone());
    s.add("mirror", |p| {
        p.set("patternType", en("PART"));
        p.set("entities", ParamValue::Query(vec![Reference::Body(body)]));
        p.set("mirrorPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count(), 1);
    assert!((volume_mm3(&r) - 2.0 * before).abs() < 1e-6, "{} mm³ vs {}", volume_mm3(&r), 2.0 * before);
    let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
    let bends = data.bends.iter().filter(|b| matches!(b.kind, BendKind::Bend)).count();
    // The flanges' corners are rips, the y = 30 bend one across the plane.
    assert_eq!((bends, data.rips.len()), (3, 2));
}

/// A Fillet R 5 of both corners of a sheet metal part's 10 mm wide end (std: corner breaks) meet: the end is one
/// half-round, both corners off (live config-assembly 08590a's Fillet 2 on the arm: 32 faces before and after, 32.19 mm³
/// less at 3 mm).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_breaks_meeting_across_an_end_make_one_half_round() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 10.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("3 mm"));
        p.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let count = |r: &RegenResult| {
        let s = &r.context.bodies[part(r)].shape;
        (s.faces().len(), s.edges().len(), s.vertices().len())
    };
    let (faces, edges, vertices) = count(&r);
    let corners = vec![edge_at(&r, DVec3::new(60.0, 0.0, 1.5)), edge_at(&r, DVec3::new(60.0, 10.0, 1.5))];
    s.add("fillet", |p| {
        p.set("entities", ParamValue::Query(corners));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let expected = (600.0 - 2.0 * (25.0 - std::f64::consts::PI * 25.0 / 4.0)) * 3.0;
    assert!((volume_mm3(&r) - expected).abs() < 1e-6, "{} mm³ vs {expected}", volume_mm3(&r));
    // The end face, its two corner edges and its lines gone for one round face, its tangent lines and two whole arcs.
    assert_eq!(count(&r), (faces, edges, vertices), "faces / edges / vertices");
}

/// A Fillet of the top corners of a U's two walls (std: corner breaks): their thickness edges lie on one line, each
/// corner is rounded (config-assembly 08590a's Fillet 3 on the Latch: both rounded, 343.36 mm³ less, as live).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_breaks_on_collinear_wall_corners_round_both() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(30.0, 0.0, 2.0)), edge_at(&r, DVec3::new(30.0, 40.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let before = volume_mm3(&r);
    // The walls' top corners at x 60: their edges through the thickness, along y, the highest there.
    let shape = &r.context.bodies[part(&r)].shape;
    let top = shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| (i.start.x - 0.06).abs() < 1e-9 && (i.end.x - 0.06).abs() < 1e-9).map(|i| i.start.z.max(i.end.z)).fold(f64::MIN, f64::max);
    let corners: Vec<Reference> = shape
        .edges()
        .iter()
        .filter_map(|e| e.edge_info().ok())
        .filter(|i| (i.start.x - 0.06).abs() < 1e-9 && (i.end.x - 0.06).abs() < 1e-9 && (i.start.z - top).abs() < 1e-9 && (i.end.z - top).abs() < 1e-9 && (i.length - 0.002).abs() < 1e-9)
        .map(|i| edge_at(&r, (i.start + i.end) * 500.0))
        .collect();
    assert_eq!(corners.len(), 2, "the two walls' top corner edges");
    s.add("fillet", |p| {
        p.set("entities", ParamValue::Query(corners));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let cut = 2.0 * (25.0 - std::f64::consts::PI * 25.0 / 4.0) * 2.0;
    assert!((before - volume_mm3(&r) - cut).abs() < 1e-6, "{before} - {} mm³ vs {cut}", volume_mm3(&r));
}

/// Corner break of a slot's corners (live c2-sm-corner-break: a louver panel's slots, a flange on one side of each):
/// each corner rounded in the flat, the slot pulled back from its flange's bend as before.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_break_rounds_a_slots_corners_beside_its_flange() {
    let mut s = plate("2 mm");
    s.ok();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(glam::DVec2::new(mm(20.0), mm(10.0)), glam::DVec2::new(mm(40.0), mm(30.0)));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(30.0, 30.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("10 mm"));
    });
    let r = s.ok();
    let before = volume_mm3(&r);
    let corners = vec![vertex_at(&r, DVec3::new(20.0, 10.0, 2.0)), vertex_at(&r, DVec3::new(40.0, 10.0, 2.0))];
    s.add("sheetMetalCornerBreak", move |p| {
        p.set("entities", ParamValue::Query(corners.clone()));
        p.set("blendType", en("FILLET"));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count(), 1, "one part: {:#?}", face_report(&r));
    let rounds = r.context.bodies[part(&r)].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 5e-3).abs() < 1e-9)).count();
    assert_eq!(rounds, 2, "{:#?}", face_report(&r));
    // Each rounded corner fills (r² − πr²/4) × t of the slot.
    let filled = 2.0 * (25.0 - std::f64::consts::PI * 25.0 / 4.0) * 2.0;
    assert!((volume_mm3(&r) - before - filled).abs() < 1e-3, "{} mm³ after, {before} before", volume_mm3(&r));
}

/// Live (qa5 workflow 27): Bend of a 60 × 40 × 2 plate, radius 2, along a
/// line (30,0)→(30,40) on its top: 4812.566370614357 mm³, 14 faces; x < 30
/// stays, the wall rises at x 29.7223453..31.7223453.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn bend_matches_live() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(30.0), 0.0)), sk.add_point(glam::DVec2::new(mm(30.0), mm(40.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    s.add("sheetMetalBend", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![top]));
    });
    let r = s.ok();
    let body = &r.context.bodies[part(&r)];
    assert!((volume_mm3(&r) - 4812.566370614357).abs() < 1e-6, "{} mm³", volume_mm3(&r));
    assert_eq!(body.faces.len(), 14);
    let bb = body.shape.bounding_box(true).unwrap();
    // Within the box's tolerance gap (1e-7 m).
    let near = |a: f64, b: f64| (a * 1e3 - b).abs() < 2e-4;
    assert!(near(bb.min.x, 0.0) && near(bb.max.x, 31.7223453) && near(bb.max.z, 31.7223453), "{bb:?}");
}

/// SM16 (live qa5 4.2): picking a Tab's profile runs std's editing logic,
/// which fills "Flange to merge" with the wall the profile lies on and sets
/// the subtraction offset to the model's minimal clearance (0.02 mm).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn tab_editing_logic_fills_merge_face_and_offset() {
    let mut s = g34();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(20.0, 40.0), (40.0, 40.0), (40.0, 50.0), (20.0, 50.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("sheetMetalTab", |p| p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }])));
    let index = s.ps.features.len() - 1;
    let new = s.ps.features[index].params.clone();
    let changed = noshape_model::custom::std_feature::editing_logic(&s.ps, index, &ConfigValues::default(), &s.units, &RegenOptions::default(), &ParamValues::default(), &new, &["tabFaces".to_string()], true).expect("editing logic");
    assert!(matches!(changed.get("booleanUnionScope"), Some(ParamValue::Query(q)) if !q.is_empty()), "{changed:?}");
    match changed.get("booleanOffset") {
        Some(ParamValue::Expr(e)) => assert_eq!(e.text, "0.02 mm"),
        v => panic!("booleanOffset {v:?} in {changed:?}"),
    }
}

/// SM-MODIFY-JOINT (live behaviours "ui (10-24 b)"): the table's Radius
/// cell on G34's first bend adds a Modify joint (Joint = the bend's face,
/// Bend, Use model bend radius off, 3 mm) that regenerates OK: the bend's
/// faces are then r 3 / r 5.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn modify_joint_changes_a_bend_radius() {
    let mut s = g34();
    let r = s.ok();
    let bend = face_at(&r, DVec3::new(30.0, 2.0 - 2.0f64.sqrt(), 4.0 - 2.0f64.sqrt()));
    s.add("sheetMetalJoint", |p| {
        p.set("entity", ParamValue::Query(vec![bend]));
        p.set("jointType", en("BEND"));
        p.set("useDefaultRadius", ParamValue::Bool(false));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[part(&r)];
    let mut radii: Vec<f64> = b.shape.faces().iter().filter_map(|f| match f.face_surface().ok()? {
        noshape_kernel::Surface::Cylinder { radius, .. } => Some((radius * 1e3 * 1e6).round() / 1e6),
        _ => None,
    }).collect();
    radii.sort_by(f64::total_cmp);
    assert!(volume_mm3(&r) > 8000.0 && radii.contains(&3.0) && radii.contains(&5.0), "{} mm³, radii {radii:?}: {:#?}", volume_mm3(&r), face_report(&r));
}

/// The same with G34's flanges as two Flange features (the sheet metal
/// table's e2e test builds it that way).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn modify_joint_after_two_flange_features() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    for at in [DVec3::new(30.0, 0.0, 2.0), DVec3::new(0.0, 20.0, 2.0)] {
        let r = s.ok();
        let e = edge_at(&r, at);
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![e]));
            p.set("distance", expr("20 mm"));
        });
    }
    let r = s.ok();
    eprintln!("two flanges: {} mm³", volume_mm3(&r));
    let bend = face_at(&r, DVec3::new(30.0, 2.0 - 2.0f64.sqrt(), 4.0 - 2.0f64.sqrt()));
    s.add("sheetMetalJoint", |p| {
        p.set("entity", ParamValue::Query(vec![bend]));
        p.set("jointType", en("BEND"));
        p.set("useDefaultRadius", ParamValue::Bool(false));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[part(&r)];
    assert!(volume_mm3(&r) > 8000.0 && b.shape.faces().len() > 20, "{} mm³: {:#?}", volume_mm3(&r), face_report(&r));
}

/// The part std rebuilds keeps its name and colour (qa: after G34's two
/// flanges the part came out orange, std's miter tools having taken the
/// colours before it).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flanges_keep_the_part_name_and_colour() {
    let mut s = g34();
    let flange = s.ps.features.pop().unwrap();
    let before = s.ok();
    s.ps.features.push(flange);
    let after = s.ok();
    let look = |r: &RegenResult| r.display.bodies.iter().map(|b| (b.id.clone(), b.name.clone(), b.color)).collect::<Vec<_>>();
    assert_eq!(look(&after), look(&before));
}

/// Live (psui, ui-parity sm-box): a sheet metal part is the studio's first colour, light blue, after its flanges too.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_sheet_metal_part_takes_the_first_colour() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let colours = |r: &RegenResult| r.context.bodies.iter().map(|b| (b.name.clone(), b.kind, b.color)).collect::<Vec<_>>();
    let r = s.ok();
    assert_eq!(colours(&r), [("Part 1".to_string(), BodyKind::Solid, 0)]);
    for at in [DVec3::new(20.0, 0.0, 2.0), DVec3::new(60.0, 25.0, 2.0)] {
        let r = s.ok();
        let e = edge_at(&r, at);
        s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![e])));
    }
    assert_eq!(colours(&s.ok()), [("Part 1".to_string(), BodyKind::Solid, 0)]);
}

/// A studio whose sheet metal was saved while it ran natively keeps running
/// it natively (P1: by std its Flange and Hem lost their edges, "Select edges
/// to flange.", and the part was the bare plate again).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn sheet_metal_saved_natively_stays_native() {
    let mut s = Studio::new();
    s.ps.legacy_sheet_metal = true;
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(30.0, 0.0, 2.0)), edge_at(&r, DVec3::new(0.0, 20.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("20 mm"));
    });
    // The native flanges (qa5 SM1's 8383.1217; std's are live's 8511.4987).
    let r = s.ok();
    assert!((volume_mm3(&r) - 8383.1217).abs() < 1e-3, "{} mm³", volume_mm3(&r));
}

/// SM-FACES (P3; live "fs (10-23 05:00)"): Sheet metal model › Extrude of an
/// open L (0,0)–(50,0)–(50,30), Blind 20, thickness 2, R3: 3211.3274 mm³ and
/// 14 faces (12 plane, 2 cylinder): each end keeps its wall / bend / wall
/// pieces.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn extruded_l_keeps_its_end_faces_in_pieces() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (50.0, 0.0), (50.0, 30.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let lines = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[1], p[2]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("20 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    eprintln!("PROBE {} mm3 {} faces {:#?}", volume_mm3(&r), faces, face_report(&r));
    assert!((volume_mm3(&r) - 3211.3274).abs() < 1e-3 && faces == 14, "{} mm³, {} faces", volume_mm3(&r), faces);
}

/// qa SMM-EXTRUDE-CLOSED-PROFILE (live "qa (11-19): sheet metal extrude of a closed rectangle"): Sheet metal model ›
/// Extrude of a closed 100 × 60 rectangle, Blind 25, defaults (1.6 / 2.3 mm): one closed box, bends at all 4 corners
/// (32 faces, 12843.115 mm³), the feature's row red "Sheet metal model cannot be unfolded." (no flat).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn an_extruded_closed_rectangle_is_a_box_that_cannot_unfold() {
    // Its 4 lines, or the whole sketch clicked in the list ("Edges of Sketch 1"; ours said "Failed to extrude selections").
    for whole in [false, true] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
        let lines: Vec<_> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        s.ok();
        let curves = if whole { vec![Reference::Sketch(sketch)] } else { lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect() };
        s.add("sheetMetalStart", |pv| {
            pv.set("process", en("EXTRUDE"));
            pv.set("sketchCurves", ParamValue::Query(curves));
            pv.set("depth", expr("25 mm"));
        });
        let r = s.ok();
        let last = r.display.features.last().unwrap();
        // (A WARNING on the server that the list draws as failed, as sm-rip-1118.)
        assert_eq!((last.status, last.drawn_failed, last.message.as_deref()), (FeatureStatus::Warning, true, Some(noshape_model::regen::features::sheetmetal_ops::CANNOT_UNFOLD)), "whole {whole}");
        let faces = r.context.bodies[part(&r)].shape.faces().len();
        assert!((volume_mm3(&r) - 12843.115).abs() < 1e-3 && faces == 32, "whole {whole}: {} mm³, {} faces", volume_mm3(&r), faces);
    }
}

/// A Hem on a box that cannot unfold keeps the warning (live c2-sm-hem-flange's Hem 1, behaviours "skasm 15:34
/// (11-20)": WARNING SHEET_METAL_COULD_NOT_UNFOLD; ours said the flat's collision, an INFO).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_hem_on_a_box_that_cannot_unfold_keeps_the_warning() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let lines: Vec<_> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("25 mm"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(50.0, 0.0, 25.0));
    s.add("sheetMetalHem", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("hemType", en("STRAIGHT"));
    });
    let r = s.ok();
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Warning, Some(noshape_model::regen::features::sheetmetal_ops::CANNOT_UNFOLD)));
}

/// Sheet metal model › Extrude of a line, a tangent arc and a line: the arc is a rolled wall (no bend), developed in
/// the flat between the two walls at the rolled k-factor, not left out with the walls on each other (live
/// c2-sm-tablet-stand's Sheet metal model 1: OK; ours said "Collision in sheet metal flat pattern.").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn an_extruded_arc_is_a_rolled_wall_in_the_flat() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (40.0, 0.0), (46.0, 6.0), (46.0, 36.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let c = sk.add_point(glam::DVec2::new(mm(40.0), mm(6.0)));
    let curves = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_arc_between(c, p[1], p[2]).unwrap(), sk.add_line_between(p[2], p[3]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(curves.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("18 mm"));
        pv.set("thickness", expr("3 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    assert_eq!(r.display.features.last().map(|f| f.status), Some(FeatureStatus::Ok), "{:?}", r.display.features.last().map(|f| &f.message));
    let body = &r.context.bodies[part(&r)];
    let faces = body.shape.faces();
    let radii = faces.iter().filter_map(|f| match f.face_surface() {
        Ok(noshape_kernel::Surface::Cylinder { radius, .. }) => Some(radius),
        _ => None,
    });
    let inner = radii.fold(f64::INFINITY, f64::min) * 1e3;
    let fp = noshape_model::sheetmetal::flat_pattern_for(&r.context, &body.id).expect("flat");
    let (lo, hi) = fp.bounds();
    let size = (hi - lo) * 1e3;
    let want = 40.0 + 30.0 + std::f64::consts::FRAC_PI_2 * (inner + 0.5 * 3.0);
    assert!((size.x.max(size.y) - want).abs() < 1e-3 && (size.x.min(size.y) - 18.0).abs() < 1e-3, "flat {size:?}, want {want} × 18");
}

/// A rolled wall's faces keep the new-face names documents saved before its exact arcs hold: a curl's end caps are
/// ordered by the boxes their B-spline arcs gave, after its outer cylinder (c2-sm-tablet-stand's Sketch 3 lost its
/// references when the exact arcs' tighter boxes put a cap first).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_rolled_walls_faces_keep_their_names_with_exact_arcs() {
    use noshape_model::reference::{Role, TopoName};
    fn ordinal(n: &TopoName) -> Option<u32> {
        match n {
            TopoName::Face { role: Role::New(i), .. } => Some(*i),
            TopoName::Face { role: Role::Generated(g) | Role::Copy { of: g, .. }, .. } => ordinal(g),
            _ => None,
        }
    }
    let mut s = Studio::new();
    s.ps.legacy_sheet_metal_names = true;
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (40.0, 0.0), (40.0, 12.0), (0.0, 12.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let c = sk.add_point(glam::DVec2::new(mm(40.0), mm(6.0)));
    let curves = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_arc_between(c, p[1], p[2]).unwrap(), sk.add_line_between(p[2], p[3]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(curves.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("18 mm"));
        pv.set("thickness", expr("3 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let body = &r.context.bodies[part(&r)];
    // The curl's outer cylinder and end caps (beyond the walls' ends at x 40 mm): their boxes' centres tie in x and y.
    let mut outer = (0.0, None);
    let mut caps = Vec::new();
    for (i, f) in body.shape.faces().iter().enumerate() {
        match f.face_surface() {
            Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if radius > outer.0 => outer = (radius, ordinal(&body.faces[i])),
            Ok(noshape_kernel::Surface::Plane(_)) if f.bounding_box(false).unwrap().center().x > mm(40.0) => caps.push(ordinal(&body.faces[i])),
            _ => {}
        }
    }
    let outer = outer.1.expect("the curl's outer cylinder is a new face");
    assert_eq!(caps.len(), 2);
    assert!(caps.iter().all(|c| c.is_some_and(|c| c > outer)), "outer cylinder New({outer}), caps {caps:?}: the caps come after it");
}

/// A sheet of a 30 mm wall up from (0, 0) and a 50 mm one along x, 20 mm deep, bent at 2.3 mm.
fn bent_sheet(thickness: &str) -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 30.0), (0.0, 0.0), (50.0, 0.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let lines = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[1], p[2]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("20 mm"));
        pv.set("thickness", expr(thickness));
        pv.set("radius", expr("2.3 mm"));
    });
    s
}

fn set_thickness(s: &mut Studio, thickness: &str) {
    s.ps.features.iter_mut().find(|f| f.type_id == "sheetMetalStart").unwrap().params.set("thickness", expr(thickness));
}

/// A bent sheet's faces keep their names when its thickness passes its bend's radius (they were numbered by place: the
/// wall's side and the bend's outside passed each other, and picks on them went to the other one).
#[test]
fn a_bent_sheets_faces_keep_their_names_when_it_gets_thicker() {
    let faces = |t: &str| {
        let r = bent_sheet(t).ok();
        let b = r.context.bodies[part(&r)].clone();
        let of = b.shape.faces().into_iter().zip(b.faces.iter().cloned());
        of.map(|(f, n)| (n, f.bounding_box(false).unwrap().center() * 1e3, f.is_planar(), f.normal_at_point(f.centroid().unwrap()).unwrap())).collect::<Vec<_>>()
    };
    let (thin, thick) = (faces("1.6 mm"), faces("3 mm"));
    assert_eq!((thin.len(), thick.len()), (14, 14));
    for (name, at, flat, normal) in &thin {
        let (_, to, still_flat, now) = thick.iter().find(|(n, ..)| n == name).unwrap_or_else(|| panic!("no face {name:?} in the thicker sheet"));
        assert!(flat == still_flat && at.distance(*to) < 3.0 && normal.dot(*now) > 0.9, "{name:?}: at {at:?} facing {normal:?}, then at {to:?} facing {now:?}");
    }
}

/// A Flange and a Hem on either edge of a wall's end stay there when the sheet's thickness passes its bend's radius, as
/// built with that thickness ("Select edges to flange." on the edge inside the bend).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn flanges_and_hems_hold_when_the_thickness_passes_the_bend_radius() {
    let build = |t: &str, ty: &str, last: bool| {
        let mut s = bent_sheet(t);
        let r = s.ok();
        let b = &r.context.bodies[part(&r)];
        let mid = |e: &noshape_kernel::Shape| e.endpoints().map(|(a, b)| (a + b) * 0.5e3).unwrap();
        let mut ends: Vec<(f64, Reference)> = b.shape.edges().iter().zip(&b.edges).filter(|(e, _)| (mid(e).y - 30.0).abs() < 1e-6 && (mid(e).z.abs() - 10.0).abs() < 1e-6).map(|(e, n)| (mid(e).x, Reference::Edge((**n).clone()))).collect();
        assert_eq!(ends.len(), 2);
        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let edge = ends.swap_remove(last as usize).1;
        s.add(ty, |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set(if ty == "sheetMetalHem" { "length" } else { "distance" }, expr("14 mm"));
        });
        s
    };
    for ty in ["sheetMetalFlange", "sheetMetalHem"] {
        for last in [false, true] {
            for (from, to) in [("1.6 mm", "3 mm"), ("3 mm", "1.6 mm")] {
                let mut s = build(from, ty, last);
                s.ok();
                set_thickness(&mut s, to);
                let (changed, built) = (volume_mm3(&s.ok()), volume_mm3(&build(to, ty, last).ok()));
                assert!((changed - built).abs() < 1e-3, "{ty} {last}, {from} to {to}: {changed} mm³, built with it {built}");
            }
        }
    }
}

/// Move face on an active sheet metal part runs std's sheet metal aware Move face: the model's end edge moves and
/// the part is rebuilt from it, its walls' and bend's side faces kept apart (the native offset merged the coplanar
/// ones: c2-sm-tablet-stand's Move face 1, 17 faces vs live 20).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn moving_a_sheet_metal_end_face_keeps_its_walls_and_bend_apart() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (40.0, 0.0), (40.0, 30.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let curves = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[1], p[2]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(curves.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("18 mm"));
        pv.set("thickness", expr("3 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let body = &r.context.bodies[part(&r)];
    let faces = body.shape.faces();
    let end = faces.iter().position(|f| f.is_planar() && f.centroid().is_ok_and(|c| c.x.abs() < 1e-9)).expect("the end face at x = 0");
    let before = (faces.len(), volume_mm3(&r));
    let end = Reference::Face((*body.faces[end]).clone());
    s.add("moveFace", |pv| {
        pv.set("moveFaces", ParamValue::Query(vec![end]));
        pv.set("moveFaceType", en("OFFSET"));
        pv.set("offsetDistance", expr("1 mm"));
    });
    let r = s.ok();
    assert_eq!(r.display.features.last().map(|f| f.status), Some(FeatureStatus::Ok), "{:?}", r.display.features.last().map(|f| &f.message));
    let body = &r.context.bodies[part(&r)];
    let lo = body.shape.bounding_box(true).unwrap().min;
    assert_eq!(body.shape.faces().len(), before.0);
    assert!((volume_mm3(&r) - before.1 - 54.0).abs() < 1e-3, "volume {} -> {}", before.1, volume_mm3(&r));
    assert!((lo.x * 1e3 + 1.0).abs() < 1e-4, "x from {}", lo.x * 1e3);
}

/// A 60 × 40 plate (Thicken 2 mm, bend radius `radius` mm).
fn plate(radius: &str) -> Studio {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    let radius = radius.to_string();
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr(&radius));
    });
    s
}

/// A Flange bent 30° (under 45°) unfolds into the flat's plane: the
/// unfold turned such a wall the wrong way (the rect → triangle loft's
/// 33.8° bend stood its walls up out of the flat). The flat is the sheet:
/// the plate, the 20 mm flange and the bend's developed strip, R 2, K 0.45.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_shallow_flange_unfolds_flat() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(30.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
        p.set("bendAngle", expr("30 deg"));
    });
    let r = s.ok();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let n = flat.frame.normal.normalize();
    // Live (qa5 sm-091, psui SM4k): a face per wall and per bend zone.
    assert_eq!(flat.shape.as_ref().expect("flat shape").faces().len(), 3, "plate, bend zone, flange");
    // The flat view names each edge, so a hovered face outlines only its own (psui SM4k).
    let shown = noshape_model::regen::flat_view_display(&flat, [0.5; 4]).expect("flat view");
    let edges = &shown.bodies[0].edge_refs;
    assert!(edges.len() > 4 && edges.iter().collect::<std::collections::HashSet<_>>().len() == edges.len(), "{edges:?}");
    for f in flat.shape.as_ref().expect("flat shape").faces() {
        let p = f.face_plane().ok().flatten().expect("a planar flat face");
        assert!(p.unit_normal().cross(n).length() < 1e-9, "a flat face off the flat's plane: {:?}", p.unit_normal());
    }
    // Plate and flange less their pull-backs, plus the strip: volume / 2 mm
    // less the strip's neutral-line shortfall (K 0.45 against the middle:
    // 30° × 60 mm × 0.05 × 2 mm).
    let (sheet, area) = (volume_mm3(&r) / 2.0, flat.area() * 1e6);
    let short = std::f64::consts::FRAC_PI_6 * 60.0 * 0.05 * 2.0;
    assert!((sheet - area - short).abs() < 0.01, "flat {area} mm² vs sheet {sheet} less {short}");
}

/// Live (behaviours "skasm (2026-10-29) partial Outer / Inner flange",
/// request 1599 (a)): R3 plate, partial Flange on the top edge y = 40, 10 mm
/// in from both ends. Outer keeps the wall inside the outline (y 38..40),
/// Inner puts it outside (y 40..42); 22 faces each.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn partial_flange_outer_and_inner_as_live() {
    for (alignment, volume, y) in [("OUTER", 6027.561697411184, (38.0, 40.0)), ("INNER", 6204.561697411182, (40.0, 42.0))] {
        let mut s = plate("3 mm");
        let r = s.ok();
        let edge = edge_at(&r, DVec3::new(30.0, 40.0, 2.0));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("distance", expr("20 mm"));
            p.set("flangeAlignment", en(alignment));
            p.set("isPartialFlange", ParamValue::Bool(true));
            p.set("firstBoundType", en("BLIND"));
            p.set("firstBoundOffset", expr("10 mm"));
            p.set("hasSecondBound", ParamValue::Bool(true));
            p.set("secondBoundType", en("BLIND"));
            p.set("secondBoundOffset", expr("10 mm"));
        });
        let r = s.ok();
        let faces = r.context.bodies[part(&r)].shape.faces().len();
        let bb = r.context.bodies[part(&r)].shape.bounding_box(true).unwrap();
        assert!((volume_mm3(&r) - volume).abs() < 1e-3 && faces == 22 && (bb.max.y * 1e3 - y.1).abs() < 1e-3, "{alignment}: {} mm³, {faces} faces, box {:?}: {:#?}", volume_mm3(&r), (bb.min * 1e3, bb.max * 1e3), face_report(&r));
    }
}

/// Live (request 1599 (b)): on G34's two flanges a Joint › Rip, Butt joint -
/// Direction 1 makes the wall of the first-picked flange edge run through
/// the corner (its outer face then 992 mm² for the front wall, 672 for the
/// left one), Direction 2 the other; 8576.1387 mm³ either way, 24 faces;
/// which wall end is picked doesn't matter.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn butt_joint_direction_follows_the_first_picked_flange_edge() {
    for (y0_first, style, pick, front_through) in [(true, "BUTT", (0.02, 0.0), true), (true, "BUTT", (0.0, 0.02), true), (true, "BUTT2", (0.02, 0.0), false), (false, "BUTT", (0.02, 0.0), false), (false, "BUTT2", (0.0, 0.02), true)] {
        let mut s = plate("2 mm");
        let r = s.ok();
        let (y0, x0) = (edge_at(&r, DVec3::new(30.0, 0.0, 2.0)), edge_at(&r, DVec3::new(0.0, 20.0, 2.0)));
        let edges = if y0_first { vec![y0, x0] } else { vec![x0, y0] };
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(edges));
            p.set("distance", expr("20 mm"));
        });
        let r = s.ok();
        let end = edge_at(&r, DVec3::new(pick.0, pick.1, 12.0));
        s.add("sheetMetalJoint", |p| {
            p.set("entity", ParamValue::Query(vec![end]));
            p.set("jointType", en("RIP"));
            p.set("hasStyle", ParamValue::Bool(true));
            p.set("jointStyle", en(style));
        });
        let r = s.ok();
        let areas: Vec<f64> = r.context.bodies[part(&r)].shape.faces().iter().map(|f| f.area().unwrap_or(0.0) * 1e6).collect();
        let has = |a: f64| areas.iter().any(|x| (x - a).abs() < 1e-3);
        let case = format!("{} first, {style}, end at {pick:?}", if y0_first { "y = 0" } else { "x = 0" });
        assert!((volume_mm3(&r) - 8576.138684233867).abs() < 1e-3 && areas.len() == 24, "{case}: {} mm³, {} faces", volume_mm3(&r), areas.len());
        assert_eq!((has(992.0), has(672.0)), (front_through, !front_through), "{case}: {:#?}", face_report(&r));
    }
}

/// psui SM4i (the sheet metal table's Other joints Type / Style): Modify
/// joint on G34's corner rip restyles it and turns it into a bend, the rip
/// gone from the model data either way it ends up.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn modify_joint_restyles_a_rip_and_turns_it_into_a_bend() {
    use noshape_model::sheetmetal::BendKind;
    let joints = |r: &RegenResult| {
        let data = r.context.sheet_metal.get(&r.context.bodies[part(r)].id).expect("data");
        (data.rips.iter().map(|x| x.style.clone()).collect::<Vec<_>>(), data.bends.iter().filter(|b| matches!(b.kind, BendKind::Bend)).count())
    };
    let mut s = g34();
    let r = s.ok();
    assert_eq!(joints(&r), (vec!["EDGE".to_string()], 2));
    let end = edge_at(&r, DVec3::new(0.02, 0.0, 12.0));
    s.add("sheetMetalJoint", |p| {
        p.set("entity", ParamValue::Query(vec![end.clone()]));
        p.set("jointType", en("RIP"));
        p.set("hasStyle", ParamValue::Bool(true));
        p.set("jointStyle", en("BUTT"));
    });
    let r = s.ok();
    assert_eq!(joints(&r), (vec!["BUTT".to_string()], 2));
    s.ps.features.pop();
    s.add("sheetMetalJoint", |p| {
        p.set("entity", ParamValue::Query(vec![end]));
        p.set("jointType", en("BEND"));
        p.set("useDefaultRadius", ParamValue::Bool(true));
    });
    let r = s.ok();
    let (rips, bends) = joints(&r);
    assert!(rips.is_empty() && bends == 3, "rips {rips:?}, {bends} bends: {} mm³, {:#?}", volume_mm3(&r), face_report(&r));
}

/// A cut after the flanges keeps their bends (std cuts the definition sheet;
/// the joints' attributes ride on the split and untouched edges): g34, a
/// Ø10 hole through the plate at (30, 20).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_cut_after_flanges_keeps_the_bends() {
    let mut s = g34();
    s.ok();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(30.0), mm(20.0)), mm(5.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    let solids = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count();
    let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
    let hole = std::f64::consts::PI * 25.0 * 2.0;
    assert!(solids == 1 && data.bends.len() == 2 && (volume_mm3(&r) - (8511.4987 - hole)).abs() < 1e-3, "{solids} solids, {} bends, {} mm³", data.bends.len(), volume_mm3(&r));
}

/// qa4 round 4 S1 (live behaviours "qa4 round 4 s1"): 100 × 60 plate,
/// 1.5 mm, R 1.5; Flange 30 mm on y = 0, y = 60, x = 100: 20295.0752 mm³,
/// 34 faces; Hem on the y = 0 flange's top: 22074.8607, 43; a Ø12 circle on
/// Front at (50, 1.5) cut through all both ways slots the plate and both
/// long bends: 20805.4123, 61.
#[test]
pub(crate) fn qa4_s1_enclosure_as_live() {
    let mut s = Studio::new();
    let region = s.rectangle(100.0, 60.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("1.5 mm"));
        p.set("radius", expr("1.5 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(50.0, 0.0, 1.5)), edge_at(&r, DVec3::new(50.0, 60.0, 1.5)), edge_at(&r, DVec3::new(100.0, 30.0, 1.5))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("30 mm"));
    });
    let r = s.ok();
    let faces = |r: &RegenResult| r.context.bodies[part(r)].shape.faces().len();
    let flange = (volume_mm3(&r), faces(&r));
    let edge = edge_at(&r, DVec3::new(50.0, 0.0, 30.0));
    s.add("sheetMetalHem", |p| p.set("edges", ParamValue::Query(vec![edge])));
    let r = s.ok();
    let hem = (volume_mm3(&r), faces(&r));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(50.0), mm(1.5)), mm(6.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions[0].key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    let cut = (volume_mm3(&r), faces(&r));
    let fp = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let (lo, hi) = fp.bounds();
    // Live: the flat 128.9165 × 129.4650 (FLAT-ROT: not turned), 6 bend lines
    // (FLAT-SEG: the slot splits both long bends; the x = 100 bend; the hem).
    let size = (hi - lo) * 1e3;
    assert!((size.x - 128.9165).abs() < 1e-3 && (size.y - 129.4650).abs() < 1e-3 && fp.bend_lines.len() == 6, "flat {size:?}, {} bend lines", fp.bend_lines.len());
    let ok = |(v, n): (f64, usize), (lv, ln): (f64, usize)| (v - lv).abs() < 1e-3 && n == ln;
    assert!(ok(flange, (20295.0752, 34)) && ok(hem, (22074.8607, 43)) && ok(cut, (20805.4123, 61)), "flange {flange:?}, hem {hem:?}, cut {cut:?}: {:#?}", face_report(&r));
    // Live's table (behaviours "qa4 round 4 s1" (b)): Bend A (x = 100),
    // Hem D, Bend E, Bend F; Other joints Joint B, Joint C. A long bend the
    // slot split is one row: its pieces share the joint.
    use noshape_model::sheetmetal::BendKind;
    let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
    let long: Vec<_> = data.bends.iter().filter(|b| !matches!(b.kind, BendKind::Hem) && b.axis.x.abs() > 0.9).collect();
    let mut joints: Vec<_> = long.iter().map(|b| b.joint.clone().expect("joint id")).collect();
    joints.sort();
    joints.dedup();
    let birth = |j: &std::sync::Arc<str>| long.iter().filter(|b| b.joint.as_ref() == Some(j)).map(|b| b.birth).min().unwrap_or(0);
    let x100 = data.bends.iter().find(|b| b.axis.y.abs() > 0.9).map(|b| b.birth).expect("x = 100 bend");
    let hem_b = data.bends.iter().find(|b| matches!(b.kind, BendKind::Hem)).map(|b| b.birth).expect("hem");
    let rips: Vec<u64> = data.rips.iter().map(|r| r.birth).collect();
    let longs: Vec<u64> = joints.iter().map(birth).collect();
    assert!(
        long.len() == 4 && joints.len() == 2 && rips.len() == 2 && rips.iter().all(|&b| x100 < b && b < hem_b) && longs.iter().all(|&b| hem_b < b),
        "{} long pieces, {} joints; x = 100 {x100}, rips {rips:?}, hem {hem_b}, long {longs:?}",
        long.len(),
        joints.len()
    );
}

/// The Form dialog's editing logic (std formedEditLogic) fills Target
/// face(s) from the location: a point on the plate's top gives the top face
/// (live 1616 f-5: "Face of Sheet metal model 1").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn form_editing_logic_fills_the_target_face() {
    for on_face in [false, true] {
        let mut s = plate("2 mm");
        let r = s.ok();
        let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
        let plane = if on_face {
            top.clone()
        } else {
            let pl = s.add("cPlane", |p| {
                p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
                p.set("offset", expr("2 mm"));
            });
            Reference::FeaturePlane(pl)
        };
        // The point at world (30, 20, 2), in the sketch's own frame.
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![plane]));
            pv.set("sketch", ParamValue::Sketch(Default::default()));
        });
        let r = s.ok();
        let frame = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch").frame;
        let w = DVec3::new(mm(30.0), mm(20.0), mm(2.0)) - frame.origin;
        let mut sk = noshape_sketch::Sketch::new();
        let point = sk.add_point(glam::DVec2::new(w.dot(frame.x), w.dot(frame.y)));
        let f = s.ps.features.iter_mut().find(|f| f.id == sketch).expect("sketch feature");
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        s.ok();
        s.add("sheetMetalFormed", |p| {
            p.set("formPartStudio", ParamValue::Text("library:circle-emboss".into()));
            p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: point.0 }]));
        });
        let index = s.ps.features.len() - 1;
        let new = s.ps.features[index].params.clone();
        // As the dialog asks: the Form Part Studio picked first, then the location.
        let mut before = new.clone();
        before.set("locations", ParamValue::Query(Vec::new()));
        let specified = ["formPartStudio".to_string(), "locations".to_string()];
        let changed = noshape_model::custom::std_feature::editing_logic(&s.ps, index, &ConfigValues::default(), &s.units, &RegenOptions::default(), &before, &new, &specified, true).expect("editing logic");
        assert!(matches!(changed.get("targetFaces"), Some(ParamValue::Query(q)) if q.len() == 1), "on face {on_face}: {changed:?}");
    }
}

/// The form library's studios' tools (Add, Subtract material, mm³) in the
/// configurations live measured them in (dom/sm-forms-v4, currentConfiguration).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn library_form_tools_as_live() {
    let _ = Studio::new();
    // Live's figures are /massproperties: on the Louver's spheres and tori
    // 0.0006 over the exact 1975.3619777 (Pappus on its section), ours.
    for (form, values, add, sub, tol) in [
        ("circle-emboss", vec![], 273.79979, 217.909344, 1e-5),
        ("circle-extrusion", vec![], 15.177413, 38.48451, 1e-5),
        ("circle-knockout", vec![], 491.604683, 490.873852, 1e-5),
        ("countersink", vec![("clearance_hole", "1 mm"), ("angle", "60 deg")], 1.491592, 1.774456, 1e-5),
        ("slot-extrusion", vec![], 172.257045, 738.48451, 1e-5),
        // Slot tangents: live's Length = length - Width (its option id
        // `tangents`), so 105 mm to the tangents is the 100 mm above.
        ("slot-extrusion", vec![("Length to", "tangents"), ("length", "105 mm")], 172.257045, 738.48451, 1e-5),
        ("louver", vec![("height", "5 mm")], 1975.3626, 1889.368549, 1e-3),
        ("bridge-lance", vec![("length", "100 mm"), ("width", "1 mm")], 115.3687, 111.656854, 1e-4),
        ("lance", vec![("length", "100 mm"), ("width", "1 mm"), ("draft", "90 deg")], 107.853982, 107.853982, 1e-5),
        ("lance", vec![("length", "100 mm"), ("width", "1 mm"), ("draft", "90 deg"), ("Profile", "Straight")], 6.926991, 7.712389, 1e-5),
        // Too low for both bends at 60°: they meet at 48.19° with no wall (live c2-sheet-metal-forms' Form 6: its
        // strip 42.616 mm unbent, the sheet's volume unchanged).
        ("lance", vec![("thickness", "3 mm"), ("length", "30 mm"), ("height", "5 mm")], 2556.961804, 2556.961804, 1e-4),
        ("slot-emboss", vec![], 2310.669816, 1883.594769, 1e-3),
        ("slot-emboss", vec![("Length to", "slot_tangents")], 2208.826315, 1800.310497, 1e-3),
    ] {
        let studio = noshape_model::sheetmetal::forms::studio(form).expect("studio");
        let mut config = studio.configuration.defaults();
        config.0.extend(values.into_iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let r = Regenerator::new().regenerate(&studio, &config, &UnitPrefs::default(), &RegenOptions::default());
        let st: Vec<_> = r.display.features.iter().map(|f| (f.status, f.message.clone())).collect();
        let v: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
        assert!(v.len() == 2 && (v[0] - add).abs() < tol && (v[1] - sub).abs() < tol, "{form}: {v:?} vs {add} / {sub}; {st:?}");
    }
    // A knockout too small for its bridges: only the hole (live c2-sheet-metal-forms' Form 7 / 8, π r² t each).
    for (d, sub) in [("6 mm", 84.823002), ("3 mm", 21.205750)] {
        let studio = noshape_model::sheetmetal::forms::studio("circle-knockout").expect("studio");
        let mut config = studio.configuration.defaults();
        config.0.extend([("thickness".to_string(), "3 mm".to_string()), ("diameter".to_string(), d.to_string())]);
        let r = Regenerator::new().regenerate(&studio, &config, &UnitPrefs::default(), &RegenOptions::default());
        let st: Vec<_> = r.display.features.iter().map(|f| (f.status, f.message.clone())).collect();
        let v: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
        let failed = r.display.features.iter().any(|f| matches!(f.status, FeatureStatus::Error));
        assert!(v.len() == 1 && (v[0] - sub).abs() < 1e-5 && !failed, "Ø{d}: {v:?}; {st:?}");
    }
    // Every form builds both tools at its defaults.
    for form in noshape_model::sheetmetal::forms::FORMS {
        let studio = noshape_model::sheetmetal::forms::studio(form.id).expect("studio");
        let r = Regenerator::new().regenerate(&studio, &studio.configuration.defaults(), &UnitPrefs::default(), &RegenOptions::default());
        let v: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
        assert!(v.len() == 2 && v.iter().all(|x| *x > 0.0), "{}: {v:?}", form.id);
    }
}

/// The form library's Circle emboss with its defaults on a 2 mm plate (live
/// "live form emboss", behaviours "skasm (2026-10-30) Onshape sheet metal
/// forms library"): 9694.552619769172 mm³, 14 faces (PLANE 8, TORUS 4,
/// CONE 2), the top a 0.0147 mm disc.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn library_circle_emboss_as_live() {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(40.0, 30.0, 2.0));
    let mut sk = noshape_sketch::Sketch::new();
    let point = sk.add_point(glam::DVec2::new(mm(40.0), mm(30.0)));
    // On the top face itself, as live: its frame is x = +X, y = +Y from the
    // world origin's projection (request 1619), so the point is at (40, 30, 2).
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![top.clone()]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let f = s.ok().context.sketch(sketch).expect("sketch").frame;
    let at = (f.origin + f.x * mm(40.0) + f.y * mm(30.0)) * 1e3;
    assert!(at.distance(DVec3::new(40.0, 30.0, 2.0)) < 1e-6 && f.x.distance(DVec3::X) < 1e-9, "the point at {at:?}, x {:?}", f.x);
    s.add("sheetMetalFormed", |p| {
        p.set("formPartStudio", ParamValue::Text("library:circle-emboss".into()));
        p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: point.0 }]));
        p.set("targetFaces", ParamValue::Query(vec![top]));
    });
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces();
    let kinds = faces.iter().fold([0usize; 4], |mut n, f| {
        n[match f.face_surface() {
            Ok(noshape_kernel::Surface::Plane(_)) => 0,
            Ok(noshape_kernel::Surface::Torus { .. }) => 1,
            Ok(noshape_kernel::Surface::Cone { .. }) => 2,
            _ => 3,
        }] += 1;
        n
    });
    // The flat: the form's footprint (r 9.1569, live's DXF FORM_UP circle) once.
    let fp = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let radii: Vec<f64> = fp.forms.iter().flat_map(|f| f.curves.iter().filter(|c| !c.1).map(|(l, _)| l.iter().map(|p| (*p - f.center).length() * 1e3).fold(0.0, f64::max))).collect();
    assert!(fp.forms.iter().all(|f| f.loops.is_empty() && f.curves.iter().all(|c| !c.1)), "the emboss's flat: two outlines, no tear");
    // The form's flat sketch came in with its tools, never shown: only the
    // plate's and the location's are.
    let shown = r.display.sketches.iter().filter(|s| !s.hidden).count();
    assert!(shown == 2 && r.display.sketches.len() == 3, "{shown} shown sketches of {}", r.display.sketches.len());
    // Live's flat (and DXF with the form options): the r 9.1569 footprint
    // and the Form profile sketch's r 2.5 (Diameter 5) circle.
    assert!(radii.len() == 2 && radii.iter().filter(|r| (**r - 9.156854).abs() < 1e-3).count() == 1 && radii.iter().filter(|r| (**r - 2.5).abs() < 1e-5).count() == 1, "form loops {radii:?}");
    assert!((volume_mm3(&r) - 9694.552619769172).abs() < 1e-3 && kinds == [8, 4, 2, 0], "{} mm³, PLANE/TORUS/CONE/other {kinds:?}: {:#?}", volume_mm3(&r), face_report(&r));
}

/// The library's Louver, Bridge lance and Circle knockout at their defaults
/// on a 120 × 80 × 2 plate (R 2) at (60, 40) (live request 1623): volume
/// (live /massproperties), faces, and the flat sketch's tears and outlines
/// (extents in mm about the form's point, from live's DXF).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn library_forms_placed_as_live() {
    let mut bad = Vec::new();
    // (form, volume (live evVolume HIGH, request 1623 (c): the Louver's
    // /massproperties was 0.15 low), its tolerance, faces, tear extents,
    // outline extents).
    for (form, volume, tol, faces, tear, outline) in [
        ("louver", 19611.18705282609, 1e-4, 20, (100.0, 0.0), (100.0, 20.0)),
        ("bridge-lance", 19331.262255870253, 1e-4, 24, (63.313708, 20.0), (63.313708, 20.0)),
        ("circle-knockout", 19205.85213320318, 1e-4, 24, (24.919872, 25.0), (25.0, 2.0)),
    ] {
        let mut s = Studio::new();
        let region = s.rectangle(120.0, 80.0);
        s.add("sheetMetalStart", |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
            p.set("radius", expr("2 mm"));
        });
        let r = s.ok();
        let top = face_at(&r, DVec3::new(60.0, 40.0, 2.0));
        let mut sk = noshape_sketch::Sketch::new();
        let point = sk.add_point(glam::DVec2::new(mm(60.0), mm(40.0)));
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![top.clone()]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        s.add("sheetMetalFormed", |p| {
            p.set("formPartStudio", ParamValue::Text(format!("library:{form}")));
            p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: point.0 }]));
            p.set("targetFaces", ParamValue::Query(vec![top]));
        });
        let r = s.ok();
        let n = r.context.bodies[part(&r)].shape.faces().len();
        let fp = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
        let extents = |tear: bool| {
            let pts: Vec<glam::DVec2> = fp.forms.iter().flat_map(|f| f.curves.iter().filter(|c| c.1 == tear).flat_map(|c| c.0.iter().map(|p| *p - f.center))).collect();
            let (lo, hi) = pts.iter().fold((glam::DVec2::splat(f64::INFINITY), glam::DVec2::splat(f64::NEG_INFINITY)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let (a, b) = ((hi.x - lo.x) * 1e3, (hi.y - lo.y) * 1e3);
            if a >= b { (a, b) } else { (b, a) }
        };
        // The curves are tessellated to 1 µm (an arc's extreme between points).
        let near = |(a, b): (f64, f64), (x, y): (f64, f64)| (a - x.max(y)).abs() < 2e-3 && (b - x.min(y)).abs() < 2e-3;
        let (t, o) = (extents(true), extents(false));
        if !((volume_mm3(&r) - volume).abs() < tol && n == faces && near(t, tear) && near(o, outline)) {
            bad.push(format!("{form}: {} mm³ (live {volume}), {n} faces, tears {t:?}, outlines {o:?}: {:#?}", volume_mm3(&r), face_report(&r)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A cut on an active sheet metal part stays when a later sheet metal
/// feature rebuilds the part (Onshape cuts the definition sheet: std
/// handleSheetMetalCutAndAttribution). Plate 60 × 40, Ø10 hole at (30, 20)
/// by Extrude Remove through all, then a Flange on the y = 0 edge.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_cut_survives_a_later_flange() {
    let mut s = plate("2 mm");
    s.ok();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(30.0), mm(20.0)), mm(5.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    let hole = std::f64::consts::PI * 25.0 * 2.0;
    assert!((volume_mm3(&r) - (4800.0 - hole)).abs() < 1e-3, "after the cut {} mm³", volume_mm3(&r));
    let edge = edge_at(&r, DVec3::new(10.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let cylinders = r.context.bodies[part(&r)].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 5e-3).abs() < 1e-9)).count();
    assert_eq!(cylinders, 1, "the hole after the flange: {:#?}", face_report(&r));
    // And in the flat: the outline and the hole.
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    assert_eq!(flat.loops.len(), 2, "{:?}", flat.loops.iter().map(|l| l.len()).collect::<Vec<_>>());
    // Adding to an active sheet metal part is std's error (its own text).
    let mut s2 = plate("2 mm");
    s2.ok();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(30.0), mm(20.0)), mm(5.0));
    let sketch = s2.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s2.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
    s2.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("depth", expr("10 mm"));
    });
    let r = Regenerator::new().regenerate(&s2.ps, &ConfigValues::default(), &s2.units, &RegenOptions::default());
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Error, Some("Only Remove can be used with sheet metal. Add Finish sheet metal model to allow other operations.")), "{:?}", last.message);
}

/// A Hole through an active sheet metal part stays when a later Flange
/// rebuilds it (std hole.fs: handleSheetMetalCutAndAttribution registers the
/// hole tools on the wall, cuttingToolBodyIds, for the rebuild to cut).
/// Ours: the native Hole cuts active sheet metal parts through std's
/// booleanBodies (its sheet metal aware Boolean cuts the definition), so the
/// hole lasts.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_hole_survives_a_later_flange() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let body = r.context.bodies[part(&r)].id.clone();
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(glam::DVec2::new(mm(30.0), mm(20.0)));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("hole", |h| {
        h.set("scope", ParamValue::Query(vec![Reference::Body(body)]));
        h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: p.0 }]));
        h.set("oppositeDirection", ParamValue::Bool(true));
        h.set("unitsSystem", en("METRIC"));
        h.set("styleV2", en("SIMPLE"));
        h.set("endStyleV2", en("THROUGH"));
        h.set("holeDiameterV3", expr("6 mm"));
    });
    let r = s.ok();
    let hole = std::f64::consts::PI * 9.0 * 2.0;
    assert!((volume_mm3(&r) - (4800.0 - hole)).abs() < 1e-3, "after the hole {} mm³", volume_mm3(&r));
    let edge = edge_at(&r, DVec3::new(10.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let cylinders = r.context.bodies[part(&r)].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 3e-3).abs() < 1e-9)).count();
    assert_eq!(cylinders, 1, "the hole after the flange: {:#?}", face_report(&r));
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    assert_eq!(flat.loops.len(), 2, "the hole in the flat too");
}

/// Live ("qa5 sm tools", Jog with all defaults: Blind 5 mm, anchor Inside,
/// Preserve material) on the Bend test's plate and line: 4825.132741228719
/// mm³, 22 faces (18 plane, 4 cylinder); the raised flange at z 7..9 ends
/// at x 55.8893813 (flat length kept).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn jog_matches_live() {
    let mut s = plate("2 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(30.0), 0.0)), sk.add_point(glam::DVec2::new(mm(30.0), mm(40.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    s.add("sheetMetalJog", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![top]));
    });
    let r = s.ok();
    let body = &r.context.bodies[part(&r)];
    let bb = body.shape.bounding_box(true).unwrap();
    let near = |a: f64, b: f64| (a * 1e3 - b).abs() < 2e-4;
    assert!((volume_mm3(&r) - 4825.132741228719).abs() < 1e-6 && body.faces.len() == 22 && near(bb.max.z, 9.0) && near(bb.max.x, 55.8893813), "{} mm³, {} faces, {bb:?}: {:#?}", volume_mm3(&r), body.faces.len(), face_report(&r));
}

/// Live (ui-parity jog-anchor-nominal): Jog offset anchor Nominal on the 2 mm plate (radius 2 mm, offset 5 mm)
/// leaves too little offset for 90°: std's editing logic sets the angle itself, acos(1 - 5 / 6) = 80.406°, and the
/// dialog shows it read-only in the angle's place.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_jog_offset_too_small_for_its_angle_shows_the_angle_it_sets() {
    let mut s = plate("2 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(30.0), 0.0)), sk.add_point(glam::DVec2::new(mm(30.0), mm(40.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    s.add("sheetMetalJog", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![top]));
        p.set("bendOffsetAnchor", en("NOMINAL"));
    });
    let index = s.ps.features.len() - 1;
    let new = s.ps.features[index].params.clone();
    let changed = noshape_model::custom::std_feature::editing_logic(&s.ps, index, &ConfigValues::default(), &s.units, &RegenOptions::default(), &ParamValues::default(), &new, &["bendOffsetAnchor".to_string()], true).expect("editing logic");
    assert!(changed.bool("bendAngleSetProgrammatically"), "{changed:?}");
    let mut values = new;
    for (k, v) in changed.0 {
        values.set(&k, v);
    }
    let jog = noshape_model::features::get("sheetMetalJog").unwrap();
    let shown = |id: &str| jog.params.iter().find(|p| p.id == id).is_some_and(|p| p.is_visible(&values));
    assert!(shown("bendAngleReadOnly") && !shown("bendAngle"));
    s.ps.features[index].params = values;
    let r = s.ok();
    let state = r.display.features.last().unwrap();
    assert!(matches!(state.computed("bendAngleReadOnly"), Some(noshape_model::display::ComputedValue::Text(t)) if t == "80.406°"), "{:?}", state.computed);
}

/// A Jog whose offset is one thickness (Nominal, radius = thickness): its two bends meet with no wall between, one's
/// inner cylinder on the other's outer, and every edge stays a line or a circle (live c2-sm-jog-panel's Jog 1: 8
/// circles and 28 lines; ours had 7 B-splines).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_jog_whose_bends_meet_keeps_exact_edges() {
    let mut s = plate("2 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(30.0), 0.0)), sk.add_point(glam::DVec2::new(mm(30.0), mm(40.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
    s.add("sheetMetalJog", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![top]));
        p.set("bendOffsetAnchor", en("NOMINAL"));
        p.set("bendOffset", expr("2 mm"));
    });
    let index = s.ps.features.len() - 1;
    let new = s.ps.features[index].params.clone();
    let changed = noshape_model::custom::std_feature::editing_logic(&s.ps, index, &ConfigValues::default(), &s.units, &RegenOptions::default(), &ParamValues::default(), &new, &["bendOffsetAnchor".to_string(), "bendOffset".to_string()], true).expect("editing logic");
    let mut values = new;
    for (k, v) in changed.0 {
        values.set(&k, v);
    }
    s.ps.features[index].params = values;
    let r = s.ok();
    let curves: Vec<_> = r.context.bodies[part(&r)].shape.edges().iter().filter_map(|e| e.edge_info().ok()).map(|i| i.curve).collect();
    let other = curves.iter().filter(|c| !matches!(c, noshape_kernel::Curve::Line { .. } | noshape_kernel::Curve::Circle { .. })).count();
    assert!(other == 0 && curves.len() > 20, "{other} of {} edges neither lines nor circles: {:?}", curves.len(), r.display.features.last().map(|f| (&f.status, &f.message)));
}

/// Live ("qa5 sm tools"): a Tab (60,10)–(75,30) beside the plate merges into
/// the plate (5400 mm³, 10 faces); without a flange to merge it fails "Select
/// a sheet metal wall to join the tab to." and adds nothing.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn tab_beside_the_plate_as_live() {
    for merge in [true, false] {
        let mut s = plate("2 mm");
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(60.0, 10.0), (75.0, 10.0), (75.0, 30.0), (60.0, 30.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
        let plane = s.add("cPlane", |pv| {
            pv.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            pv.set("offset", expr("2 mm"));
        });
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::FeaturePlane(plane)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        let r = s.ok();
        let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
        let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
        let top = face_at(&r, DVec3::new(30.0, 20.0, 2.0));
        s.add("sheetMetalTab", |p| {
            p.set("tabFaces", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
            p.set("booleanUnionScope", ParamValue::Query(if merge { vec![top] } else { Vec::new() }));
            p.set("booleanOffset", expr("0.02 mm"));
        });
        let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
        let last = r.display.features.last().unwrap();
        if merge {
            assert_eq!(last.status, FeatureStatus::Ok, "{:?}", last.message);
            assert!((volume_mm3(&r) - 5400.0).abs() < 1e-6 && r.context.bodies[part(&r)].faces.len() == 10, "{} mm³ {:#?}", volume_mm3(&r), face_report(&r));
        } else {
            assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Error, Some("Select a sheet metal wall to join the tab to.")));
            assert!((volume_mm3(&r) - 4800.0).abs() < 1e-6);
        }
    }
}

/// A Tab whose subtraction scope holds a bar older than the plate cuts the bar in two and still joins the plate, though
/// the bar's new piece moved the plate on in the list.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_tab_that_cuts_an_older_bar_in_two_joins_its_own_plate() {
    let mut s = Studio::new();
    let sketched = |s: &mut Studio, x: [f64; 2], y: [f64; 2]| {
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        let r = s.ok();
        let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
        let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
        Reference::SketchRegion { sketch, key }
    };
    let bar = sketched(&mut s, [65.0, 70.0], [0.0, 40.0]);
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![bar]));
        p.set("depth", expr("2 mm"));
    });
    let r = s.ok();
    let bar = r.context.bodies[0].id.clone();
    let region = sketched(&mut s, [0.0, 60.0], [0.0, 40.0]);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let tab = sketched(&mut s, [60.0, 75.0], [10.0, 30.0]);
    let r = s.ok();
    let plate = r.context.bodies.iter().find(|b| b.id != bar && b.kind == BodyKind::Solid).expect("the plate");
    let below = noshape_kernel::make_vertex(DVec3::new(30.0, 20.0, 0.0) * 1e-3).unwrap();
    let on = plate.shape.faces().iter().position(|f| noshape_kernel::distance(&below, f).is_ok_and(|d| d.distance < 1e-9)).expect("its lower face");
    let bottom = Reference::Face((*plate.faces[on]).clone());
    s.add("sheetMetalTab", |p| {
        p.set("tabFaces", ParamValue::Query(vec![tab]));
        p.set("booleanUnionScope", ParamValue::Query(vec![bottom]));
        p.set("booleanSubtractScope", ParamValue::Query(vec![Reference::Body(bar)]));
        p.set("booleanOffset", expr("0 mm"));
    });
    let r = s.ok();
    let mut volumes: Vec<i64> = r.context.bodies.iter().map(|b| (b.shape.volume().unwrap() * 1e9).round() as i64).collect();
    volumes.sort();
    assert_eq!(volumes, [100, 100, 5400], "the bar's two ends and the plate with its tab");
}

/// SM-CBORE-THEN-FLANGE: a counterbore Hole (Ø4 through, Ø8 × 1 from the
/// top) on an active sheet metal part stays when a later Flange rebuilds
/// it (its tool registered on the wall, as std's Hole does); the flat shows
/// the through hole and the head (live dx 10-27 flat pattern line styles).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_counterbore_survives_a_later_flange() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let body = r.context.bodies[part(&r)].id.clone();
    let plane = s.add("cPlane", |pv| {
        pv.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("offset", expr("2 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(glam::DVec2::new(mm(30.0), mm(20.0)));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::FeaturePlane(plane)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("hole", |h| {
        h.set("scope", ParamValue::Query(vec![Reference::Body(body)]));
        h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: p.0 }]));
        h.set("unitsSystem", en("METRIC"));
        h.set("styleV2", en("C_BORE"));
        h.set("endStyleV2", en("THROUGH"));
        h.set("holeDiameterV3", expr("4 mm"));
        h.set("cBoreDiameterV3", expr("8 mm"));
        h.set("cBoreDepthV3", expr("1 mm"));
    });
    let r = s.ok();
    let pi = std::f64::consts::PI;
    let cut = pi * 4.0 * 1.0 + pi * 16.0 * 1.0;
    let bodies: Vec<String> = r.context.bodies.iter().map(|b| format!("{:?} {:?} {:.3}", b.id, b.kind, b.shape.volume().unwrap_or(0.0) * 1e9)).collect();
    assert!((volume_mm3(&r) - (4800.0 - cut)).abs() < 1e-3, "after the hole {} mm³: {bodies:#?} {:?} {:?}", volume_mm3(&r), r.display.features.last().map(|f| (f.status, f.message.clone())), s.ps.features.last().and_then(|f| noshape_model::custom::run::output_of(f.id)).map(|o| o.notices));
    let edge = edge_at(&r, DVec3::new(10.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let radii: Vec<f64> = r.context.bodies[part(&r)].shape.faces().iter().filter_map(|f| match f.face_surface() { Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if radius < 5e-3 => Some(radius * 1e3), _ => None }).collect();
    assert!(radii.iter().any(|r| (r - 2.0).abs() < 1e-6) && radii.iter().any(|r| (r - 4.0).abs() < 1e-6), "the counterbore after the flange: {radii:?} {:#?}", face_report(&r));
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    assert_eq!(flat.loops.len(), 2, "outline and the through hole");
    assert_eq!(flat.heads.len(), 1, "{:?}", flat.heads);
    assert!((flat.heads[0].radius - 4e-3).abs() < 1e-6, "{:?}", flat.heads);
}

/// qa5 5.4 (live behaviours "qa5 sheet metal"): a Corner on a vertex that is
/// no sheet metal corner (the top of G34's front wall end) fails "Sheet metal
/// corner not found.".
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn corner_off_a_corner_fails_as_live() {
    let mut s = g34();
    let r = s.ok();
    let v = vertex_at(&r, DVec3::new(0.02, 0.0, 20.0));
    s.add("sheetMetalCorner", |p| p.set("corner", ParamValue::Query(vec![v])));
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Error, Some("Sheet metal corner not found.")));
}

/// Live request 1604: the table letters follow the order the joints'
/// definition edges appeared. One Flange on the y = 0 and x = 0 edges, in
/// either pick order: Bend A = y = 0, Bend B = x = 0, Joint C = the corner rip;
/// two Flange features: A = y = 0, B = x = 0, no joint.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn joint_births_follow_live_letters() {
    for (case, picks) in [("a", vec!["y0", "x0"]), ("b", vec!["x0", "y0"]), ("c", vec!["y0+", "x0+"])] {
        let mut s = plate("2 mm");
        let r = s.ok();
        let edge = |r: &RegenResult, w: &str| if w.starts_with("y0") { edge_at(r, DVec3::new(30.0, 0.0, 2.0)) } else { edge_at(r, DVec3::new(0.0, 20.0, 2.0)) };
        if case == "c" {
            for w in &picks {
                let r = s.ok();
                let e = edge(&r, w);
                s.add("sheetMetalFlange", |p| {
                    p.set("edges", ParamValue::Query(vec![e]));
                    p.set("distance", expr("20 mm"));
                });
            }
        } else {
            let edges: Vec<Reference> = picks.iter().map(|w| edge(&r, w)).collect();
            s.add("sheetMetalFlange", |p| {
                p.set("edges", ParamValue::Query(edges));
                p.set("distance", expr("20 mm"));
            });
        }
        let r = s.ok();
        let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
        let along_x = data.bends.iter().find(|b| b.axis.x.abs() > 0.9).expect("y = 0 bend").birth;
        let along_y = data.bends.iter().find(|b| b.axis.y.abs() > 0.9).expect("x = 0 bend").birth;
        assert!(along_x < along_y, "{case}: y = 0 bend {along_x}, x = 0 bend {along_y}");
        if case == "c" {
            assert!(data.rips.is_empty(), "{case}: {} rips", data.rips.len());
        } else {
            assert!(data.rips.len() == 1 && data.rips[0].birth > along_y, "{case}: rips {:?}", data.rips.iter().map(|r| r.birth).collect::<Vec<_>>());
        }
    }
}

/// SM-MAKE-JOINT-ONE-EDGE (live G34 c2): two walls thickened from regions
/// on Top and Front meet along x; each wall's part names its faces and edges
/// on its own (they were named alike, so the junction edge carried both
/// walls' association attributes), and Make joint on one junction edge says
/// what live says.
#[test]
fn two_thickened_walls_name_their_parts_apart() {
    let mut s = Studio::new();
    let top = s.rectangle_on(DatumPlane::Top, 60.0, 40.0);
    let front = s.rectangle_on(DatumPlane::Front, 60.0, 30.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![top, front]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).collect();
    assert_eq!(solids.len(), 2);
    let names: std::collections::HashSet<_> = solids.iter().flat_map(|b| b.edges.iter()).collect();
    assert_eq!(names.len(), solids.iter().map(|b| b.edges.len()).sum::<usize>(), "edge names shared between the two parts");
    let b = solids.iter().find(|b| b.shape.edges().iter().any(|e| noshape_kernel::distance(&noshape_kernel::make_vertex(DVec3::new(30.0, -2.0, 0.0) * 1e-3).unwrap(), e).is_ok_and(|d| d.distance < 1e-9))).expect("the front wall's part");
    let i = b.shape.edges().iter().position(|e| noshape_kernel::distance(&noshape_kernel::make_vertex(DVec3::new(30.0, -2.0, 0.0) * 1e-3).unwrap(), e).is_ok_and(|d| d.distance < 1e-9)).unwrap();
    let edge = Reference::Edge((*b.edges[i]).clone());
    s.add("sheetMetalMakeJoint", |p| p.set("entities", ParamValue::Query(vec![edge])));
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
    let st = r.display.features.last().unwrap();
    assert_eq!(st.message.as_deref(), Some("Cannot add joint joining selected entities."), "{:?}", st.status);
}

/// std's `addManipulators` reaches the feature state (audit-part-studio M15): Sheet metal model by Thicken adds its
/// "flip direction up" arrow (std addFlipDirectionUpManipulator: on the sheet's first face, unflipped), and a
/// click on it runs std's sheetMetalStartManipulatorChange, which sets Flip direction up.
#[test]
fn sheet_metal_model_adds_std_s_flip_manipulator() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    let start = s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let state = r.display.feature_state(start).expect("state");
    let [(key, m)] = state.manipulators.as_slice() else { panic!("one manipulator: {:?}", state.manipulators) };
    // On the definition sheet at its middle, pointing up (std's qCreatedBy(id, BODY) inside the feature: the sheet, not
    // the part built at its end; live smflip-1118: the arrow at the plate's middle, +z). The sheet is std's extrude's
    // START cap, `startDepth` -(clearance + thickness): the plate's top, the material below it.
    let noshape_model::display::FeatureManipulator::Flip { flipped, base, direction, .. } = m else { panic!("a flip arrow: {m:?}") };
    assert!(!flipped, "{m:?}");
    assert!((*base - glam::DVec3::new(0.03, 0.02, 0.002)).length() < 1e-6, "base {base:?}");
    assert!((direction.normalize() - glam::DVec3::Z).length() < 1e-9, "direction {direction:?}");
    let mut moved = m.clone();
    if let noshape_model::display::FeatureManipulator::Flip { flipped, .. } = &mut moved {
        *flipped = true;
    }
    let f = s.ps.features.iter().find(|f| f.id == start).unwrap();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), &f.type_id, f.id, &f.name, &s.units, &f.params, key, &moved).expect("std's change function ran");
    assert_eq!(changed.get("flipDirectionUp"), Some(&ParamValue::Bool(true)), "{changed:?}");
}

/// T2 tool: qa4's enclosure (std sheet metal through FeatureScript) once to warm up, then sampled into
/// NOSHAPE_SAMPLE_OUT, with its time.
#[test]
#[ignore = "T2 tool: NOSHAPE_SAMPLE_OUT"]
fn fs_sheet_metal_profile() {
    let out = std::env::var("NOSHAPE_SAMPLE_OUT").unwrap_or_else(|_| "/tmp/fs-sm.txt".into());
    qa4_s1_enclosure_as_live();
    let t = std::time::Instant::now();
    crate::sampler::sample(std::path::Path::new(&out), qa4_s1_enclosure_as_live);
    eprintln!("fs sheet metal warm: {:.2?}", t.elapsed());
}

/// SM-LOUVER-KERNEL-ABORT: the louver's tools build (an OCCT exception in a section noshape's Boolean asked for
/// terminated the process: a decline now, OCCT's Boolean builds them), live's volumes (dom/sm-forms-v4).
#[test]
fn the_louvers_tools_build() {
    let studio = noshape_model::sheetmetal::forms::studio("louver").expect("studio");
    let mut config = studio.configuration.defaults();
    config.0.insert("height".to_string(), "5 mm".to_string());
    let r = Regenerator::new().regenerate(&studio, &config, &UnitPrefs::default(), &RegenOptions::default());
    let st: Vec<_> = r.display.features.iter().map(|f| (f.status, f.message.clone())).collect();
    let v: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
    assert!(v.len() == 2 && (v[0] - 1975.3626).abs() < 1e-3 && (v[1] - 1889.368549).abs() < 1e-3, "{v:?}; {st:?}");
}

/// Live 2005 B2 (behaviours.md "P1 FS-NATIVE-OPDERIP"): on the same two-flange plate, a Bend through the ripped
/// corner's region, line (80, 60) → (100, 40) on Top, the plate's bottom as its face, is refused: "Metal is
/// connected on both sides of the bend." (no derip; std's own check). T1.
#[test]
fn a_bend_through_a_ripped_corner_is_refused() {
    let mut s = Studio::new();
    let region = s.rectangle(100.0, 60.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(100.0, 30.0, 2.0)), edge_at(&r, DVec3::new(50.0, 60.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("30 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let (a, b) = (sk.add_point(glam::DVec2::new(mm(80.0), mm(60.0))), sk.add_point(glam::DVec2::new(mm(100.0), mm(40.0))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let bottom = face_at(&r, DVec3::new(50.0, 30.0, 0.0));
    s.add("sheetMetalBend", move |p| {
        p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
        p.set("face", ParamValue::Query(vec![bottom]));
    });
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
    let st = r.display.features.last().expect("the bend");
    assert!(matches!(st.status, FeatureStatus::Error) && st.message.as_deref().is_some_and(|m| m.contains("Metal is connected on both sides of the bend.")), "{:?} {:?}", st.status, st.message);
}

/// Live 2005 T2 (behaviours.md "P1 FS-NATIVE-OPDERIP"): a 100 × 60 plate with 30 mm flanges on its x = 100 and
/// y = 60 edges (a corner rip between them); a Tab sketched on the x-flange's outer face, y 50 → 62, z 10 → 20,
/// merged into that flange, fills the corner from that flange only: std derips the corner (@opDerip: each wall's
/// side of the rip edge moves onto its part face, so they come apart), then the Tab extends the x-wall; the other
/// keeps its edge and the clearance stays. 21196.5854 mm³, 28 faces. T1.
#[test]
fn a_tab_into_a_ripped_corner_fills_it_from_its_flange() {
    let mut s = Studio::new();
    let region = s.rectangle(100.0, 60.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edges = vec![edge_at(&r, DVec3::new(100.0, 30.0, 2.0)), edge_at(&r, DVec3::new(50.0, 60.0, 2.0))];
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("30 mm"));
    });
    let r = s.ok();
    let base = volume_mm3(&r);
    let wall = face_at(&r, DVec3::new(102.0, 30.0, 15.0));
    // The sketch on the flange's outer face; its rectangle placed through the face's frame.
    let sketch_on = |s: &mut Studio, sk: noshape_sketch::Sketch| {
        s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![wall.clone()]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        })
    };
    let probe = sketch_on(&mut s, noshape_sketch::Sketch::new());
    let r = s.ok();
    let frame = r.display.sketches.iter().find(|x| x.feature == probe).expect("sketch").frame;
    s.ps.features.retain(|f| f.id != probe);
    let to2 = |p: DVec3| glam::DVec2::new((p - frame.origin).dot(frame.x), (p - frame.origin).dot(frame.y));
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [(50.0, 10.0), (62.0, 10.0), (62.0, 20.0), (50.0, 20.0)].map(|(y, z)| sk.add_point(to2(DVec3::new(mm(102.0), mm(y), mm(z)))));
    for i in 0..4 {
        sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
    }
    let sketch = sketch_on(&mut s, sk);
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    // The rectangle's regions: not the face's outline, which the sketch imprints (and which is the biggest).
    let tab: Vec<Reference> = sk.regions.iter().filter(|g| !g.imprinted).map(|g| Reference::SketchRegion { sketch, key: g.key.clone() }).collect();
    assert!(!tab.is_empty(), "the rectangle's regions");
    s.add("sheetMetalTab", |p| {
        p.set("tabFaces", ParamValue::Query(tab));
        p.set("booleanUnionScope", ParamValue::Query(vec![wall.clone()]));
    });
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    assert!((base - 21156.1854).abs() < 1e-3, "base {base} mm³");
    assert!((volume_mm3(&r) - 21196.5854).abs() < 1e-3 && faces == 28, "{} mm³, {faces} faces: {:#?}", volume_mm3(&r), face_report(&r));
}

/// A wall, a bend and a rolled wall (cf-sheet-metal-model-plus's Up to Part, live 2031): Sheet metal model › Extrude
/// of a line (0,0)–(20,0) and an arc about (30,0) from (20,0) to (30,10), 15 mm, thickness 2, R1: one part, its bend
/// beside the rolled wall the definition edge's fillet (a cylinder meeting both). The material lies outside the
/// corner, so the definition curve has the R1 fillet and turns 0 in all: the section is 2 × its length,
/// 19.045549 + 11 (π/2 − atan(1/√120)), and the part 1059.6878 mm³ in 14 faces.
#[test]
fn a_bend_beside_a_rolled_wall() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (20.0, 0.0), (30.0, 10.0), (30.0, 0.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let line = sk.add_line_between(p[0], p[1]).unwrap();
    let arc = sk.add_arc_between(p[3], p[2], p[1]).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query([line, arc].iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("15 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let parts = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    let phi = (1.0f64 / 120f64.sqrt()).atan();
    let want = 2.0 * (30.0 - 120f64.sqrt() + 11.0 * (std::f64::consts::FRAC_PI_2 - phi)) * 15.0;
    assert!(parts == 1 && faces == 14 && (volume_mm3(&r) - want).abs() < 1e-3, "{parts} parts, {faces} faces, {} mm³ (want {want}): {:#?}", volume_mm3(&r), face_report(&r));
}

/// Move face › Offset of an active sheet metal part's end (c2-sm-tablet-stand's Move face 1): std's sheet metal move
/// face lengthens the model's wall, the part stays active sheet metal, a Flange on it then works (natively the part's
/// solid was offset, its sheet metal lost: "Selected edges should be from active sheet metal models.").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn move_face_offsets_a_sheet_metal_wall() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let end = face_at(&r, DVec3::new(60.0, 20.0, 1.0));
    s.add("moveFace", |p| {
        p.set("moveFaces", ParamValue::Query(vec![end]));
        p.set("moveFaceType", en("OFFSET"));
        p.set("offsetDistance", expr("1 mm"));
    });
    let r = s.ok();
    let active = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).is_some_and(|d| d.active);
    assert!(active && (volume_mm3(&r) - 61.0 * 40.0 * 2.0).abs() < 1e-6, "{active}, {} mm³", volume_mm3(&r));
    let e = edge_at(&r, DVec3::new(30.0, 0.0, 2.0));
    s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![e])));
    s.ok();
}

/// A curved wall tangent to both its walls (c2-sm-tablet-stand's Sheet metal model 1: a line, an R6 sketch fillet, a
/// line; TANGENT joints, no bend): its flat lays the three in a row, the arc developed, no collision (live OK).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_rolled_wall_tangent_to_its_walls_flattens_in_a_row() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (50.0, 0.0), (60.0, 10.0), (50.0, 10.0), (60.0, 40.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let first = sk.add_line_between(p[0], p[1]).unwrap();
    let arc = sk.add_arc_between(p[3], p[1], p[2]).unwrap();
    let last = sk.add_line_between(p[2], p[4]).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query([first, arc, last].iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("18 mm"));
        pv.set("thickness", expr("3 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("flat");
    let (lo, hi) = flat.bounds();
    // 50 + 30 mm of walls and the R10 arc developed at its neutral radius, 10 + 0.5 × 3 (kFactorRolled), by 18.
    let length = 80.0 + std::f64::consts::FRAC_PI_2 * 11.5;
    let size = (hi - lo) * 1e3;
    assert!(!flat.collides && flat.loops.len() == 1 && (size.x - length).abs() < 1e-6 && (size.y - 18.0).abs() < 1e-6, "{size:?}, {} loops, collides {}", flat.loops.len(), flat.collides);
}

/// The same with a second bend of the other hand after the rolled wall: on to (40,0), a 45° turn the material lies
/// inside of (its definition radius 3). The definition curve: 19.045549 + (π/2 − φ) + 10 (π/2 − φ − θ) +
/// 3 (θ + π/4) + (10√2 − 1.3766489), φ = atan(1/√120), θ = 0.1647326 (the R3 fillet's tangent on the arc), turning
/// −π/4 in all: the section 2 L − 2 (π/4), 1455.1802 mm³.
#[test]
fn bends_of_both_hands_beside_a_rolled_wall() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (20.0, 0.0), (30.0, 10.0), (30.0, 0.0), (40.0, 0.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let line = sk.add_line_between(p[0], p[1]).unwrap();
    let arc = sk.add_arc_between(p[3], p[2], p[1]).unwrap();
    let last = sk.add_line_between(p[2], p[4]).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query([line, arc, last].iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("15 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let parts = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    let (phi, theta) = ((1.0f64 / 120f64.sqrt()).atan(), 0.1647326f64);
    let q = std::f64::consts::FRAC_PI_4;
    let length = 30.0 - 120f64.sqrt() + (std::f64::consts::FRAC_PI_2 - phi) + 10.0 * (std::f64::consts::FRAC_PI_2 - phi - theta) + 3.0 * (theta + q) + (200f64.sqrt() - 1.3766489);
    let want = (2.0 * length - 2.0 * q) * 15.0;
    assert!(parts == 1 && (volume_mm3(&r) - want).abs() < 1e-2, "{parts} parts, {faces} faces, {} mm³ (want {want}): {:#?}", volume_mm3(&r), face_report(&r));
}

/// A bend beside a spline rolled wall (cf-sheet-metal-model-plus's Up to Part, live 2031: its bends there are exact
/// cylinders): a line (0,0)–(20,0) and a fit spline through (20,0), (23,6), (30,10), 15 mm, thickness 2, R1: one part,
/// 14 faces, the bend's two a cylinder each (the kernel's own fillet against the spline is a B-spline), no slivers.
#[test]
fn a_bend_beside_a_spline_rolled_wall_is_a_cylinder() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (20.0, 0.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let line = sk.add_line_between(p[0], p[1]).unwrap();
    let spline = sk.add_fit_spline(&[(20.0, 0.0), (23.0, 6.0), (30.0, 10.0)].map(|(x, y)| glam::DVec2::new(mm(x), mm(y)))).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query([line, spline].iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("15 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let parts = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count();
    let shape = &r.context.bodies[part(&r)].shape;
    let faces = shape.faces();
    let cylinders = faces.iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).count();
    let slivers = faces.iter().filter(|f| f.area().is_ok_and(|a| a < 1e-6)).count();
    assert!(parts == 1 && faces.len() == 14 && cylinders == 2 && slivers == 0, "{parts} parts, {} faces, {cylinders} cylinders, {slivers} slivers, {} mm³: {:#?}", faces.len(), volume_mm3(&r), face_report(&r));
}

/// A part pattern of an active sheet metal part is std's sheet metal pattern: an Add of the 60 × 40 plate's copy
/// 60 mm along x joins it into the one 120 × 40 sheet metal part (c2-sm-louver's Linear pattern 1, 278 faces as
/// live's); a plain part's Add into active sheet metal is std's error, as Extrude's.
#[test]
fn a_pattern_of_active_sheet_metal_is_stds() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let body = r.context.bodies[part(&r)].id.clone();
    let along_x = |p: &mut ParamValues| {
        p.set("patternType", en("PART"));
        p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("distance", expr("60 mm"));
        p.set("instanceCount", expr("2"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
    };
    s.add("linearPattern", |p| {
        along_x(p);
        p.set("entities", ParamValue::Query(vec![Reference::Body(body.clone())]));
    });
    let r = s.ok();
    let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).collect();
    assert_eq!(solids.len(), 1, "one part");
    assert!((volume_mm3(&r) - 9600.0).abs() < 1e-3, "{} mm³", volume_mm3(&r));
    assert!(r.context.sheet_metal.get(&solids[0].id).is_some_and(|d| d.active), "still active sheet metal");

    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(100.0), mm(20.0)), mm(5.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let sk = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch");
    let key = sk.regions[0].key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("NEW"));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let pin = r.context.bodies.iter().find(|b| b.kind == BodyKind::Solid && !r.context.sheet_metal.contains_key(&b.id)).expect("the pin").id.clone();
    s.add("linearPattern", |p| {
        along_x(p);
        p.set("entities", ParamValue::Query(vec![Reference::Body(pin)]));
    });
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.as_deref()), (FeatureStatus::Error, Some("Only Remove can be used with sheet metal. Add Finish sheet metal model to allow other operations.")), "{:?}", last.message);
}

/// Live q-sm-pattern-1119: an 80 x 60 plate (Thicken 2) with a Ø6 sheet metal Hole at (25, 30) and a Circle emboss at
/// (55, 30), 9638.003952 mm³; a Linear pattern of the part (x2, 100 mm) and a Mirror of it about Right each make a
/// second sheet metal part, formed and holed as the first: the copy carries its form (std's wall pattern copies the
/// seed wall's attribute; its form tools move with the copy, `moved_tools`).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_pattern_or_mirror_of_sheet_metal_carries_its_form_and_hole() {
    for mirror in [false, true] {
        let mut s = Studio::new();
        let region = s.rectangle(80.0, 60.0);
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
        });
        let r = s.ok();
        let body = r.context.bodies[part(&r)].id.clone();
        let top = face_at(&r, DVec3::new(40.0, 10.0, 2.0));
        let mut sk = noshape_sketch::Sketch::new();
        let (hole_at, form_at) = (sk.add_point(glam::DVec2::new(mm(25.0), mm(30.0))), sk.add_point(glam::DVec2::new(mm(55.0), mm(30.0))));
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![top.clone()]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        s.ok();
        s.add("hole", |h| {
            h.set("scope", ParamValue::Query(vec![Reference::Body(body.clone())]));
            h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: hole_at.0 }]));
            h.set("unitsSystem", en("METRIC"));
            h.set("styleV2", en("SIMPLE"));
            h.set("endStyleV2", en("THROUGH"));
            h.set("holeDiameterV3", expr("6 mm"));
        });
        s.add("sheetMetalFormed", |p| {
            p.set("formPartStudio", ParamValue::Text("library:circle-emboss".into()));
            p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: form_at.0 }]));
            p.set("targetFaces", ParamValue::Query(vec![top]));
        });
        let r = s.ok();
        assert!((volume_mm3(&r) - 9638.003952).abs() < 1e-3, "the formed plate {} mm³", volume_mm3(&r));
        let body = r.context.bodies[part(&r)].id.clone();
        if mirror {
            s.add("mirror", |p| {
                p.set("patternType", en("PART"));
                p.set("mirrorPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
                p.set("entities", ParamValue::Query(vec![Reference::Body(body)]));
            });
        } else {
            s.add("linearPattern", |p| {
                p.set("patternType", en("PART"));
                p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
                p.set("distance", expr("100 mm"));
                p.set("instanceCount", expr("2"));
                p.set("entities", ParamValue::Query(vec![Reference::Body(body)]));
            });
        }
        let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
        let last = r.display.features.last().unwrap();
        assert_eq!(last.status, FeatureStatus::Ok, "mirror {mirror}: {:?}", last.message);
        let solids: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
        assert!(solids.len() == 2 && solids.iter().all(|v| (v - 9638.003952).abs() < 1e-3), "mirror {mirror}: each part as live's 9638.003952 mm³: {solids:?}");
        // Each part's flat as the other's: the outline and the hole, the same forms.
        let flats: Vec<(usize, usize)> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| noshape_model::sheetmetal::flat_pattern_for(&r.context, &b.id).map(|f| (f.loops.len(), f.forms.len())).expect("its flat")).collect();
        assert!(flats.len() == 2 && flats[0] == flats[1] && flats[0] == (2, 1), "mirror {mirror}: (loops, forms) per flat {flats:?}");
    }
}

/// How a hole through a sheet metal plate is copied in the tests below.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Copies {
    Feature,
    Reapplied,
    Face,
    Mirror,
    MirrorFace,
}

/// An 80 x 60 plate of 2 mm with a Ø6 hole (Extrude, Remove) at (15, 15), copied twice along X 20 mm apart (or mirrored
/// about the plate's middle); then what `later` adds. The holes the part and its flat must have are returned with it.
fn plate_of_copied_holes(copies: Copies, later: &str) -> (Studio, usize) {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
    });
    let hole = plate_hole(&mut s, 15.0, 15.0);
    let picked = if matches!(copies, Copies::Face | Copies::MirrorFace) {
        let r = s.ok();
        let faces = r.context.bodies[part(&r)].faces.iter().filter(|n| n.creator() == Some(hole)).map(|n| Reference::Face((**n).clone())).collect();
        [("patternType", en("FACE")), ("faces", ParamValue::Query(faces))]
    } else {
        [("patternType", en("FEATURE")), ("instanceFunction", ParamValue::Query(vec![Reference::Feature(hole)]))]
    };
    let mut holes = if matches!(copies, Copies::Mirror | Copies::MirrorFace) {
        s.add("cPlane", |p| {
            p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
            p.set("cplaneType", en("OFFSET"));
            p.set("offset", expr("40 mm"));
        });
        let middle = s.ps.features.last().unwrap().id;
        s.add("mirror", |p| {
            picked.into_iter().for_each(|(k, v)| p.set(k, v));
            p.set("mirrorPlane", ParamValue::Query(vec![Reference::FeaturePlane(middle)]));
        });
        2
    } else {
        s.add("linearPattern", |p| {
            picked.into_iter().for_each(|(k, v)| p.set(k, v));
            p.set("fullFeaturePattern", ParamValue::Bool(copies == Copies::Reapplied));
            p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
            p.set("distance", expr("20 mm"));
            p.set("instanceCount", expr("3"));
        });
        3
    };
    let copied = s.ps.features.len() - 1;
    for what in later.split(", ") {
        match what {
            "a hole" => {
                plate_hole(&mut s, 15.0, 45.0);
                holes += 1;
            }
            "a second pattern" => {
                let second = plate_hole(&mut s, 15.0, 45.0);
                s.add("linearPattern", |p| {
                    p.set("patternType", en("FEATURE"));
                    p.set("instanceFunction", ParamValue::Query(vec![Reference::Feature(second)]));
                    p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
                    p.set("distance", expr("25 mm"));
                    p.set("instanceCount", expr("2"));
                });
                holes += 2;
            }
            "a flange" => {
                let r = s.ok();
                let edge = edge_at(&r, DVec3::new(80.0, 30.0, 2.0));
                s.add("sheetMetalFlange", |p| {
                    p.set("edges", ParamValue::Query(vec![edge]));
                    p.set("distance", expr("20 mm"));
                });
            }
            "the copies last" => {
                let f = s.ps.features.remove(copied);
                s.ps.features.push(f);
            }
            "3 mm thick" => s.ps.features.iter_mut().find(|f| f.type_id == "sheetMetalStart").unwrap().params.set("thickness", expr("3 mm")),
            _ => {}
        }
    }
    (s, holes)
}

/// A Ø6 hole through a plate on Top (Extrude, Remove, Through all both ways).
fn plate_hole(s: &mut Studio, x: f64, y: f64) -> FeatureId {
    let r = s.ok();
    let body = r.context.bodies[part(&r)].id.clone();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(mm(x), mm(y)), mm(3.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|k| k.feature == sketch).expect("sketch").regions[0].key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("symmetric", ParamValue::Bool(true));
        p.set("defaultScope", ParamValue::Bool(false));
        p.set("booleanScope", ParamValue::Query(vec![Reference::Body(body)]));
    })
}

/// The part's Ø6 holes, those of its flat and its volume.
fn holes_of(s: &mut Studio) -> (usize, usize, f64) {
    let r = s.ok();
    let b = &r.context.bodies[part(&r)];
    let round = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 3e-3).abs() < 1e-9)).count();
    let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &b.id).expect("flat");
    (round, flat.loops.len() - 1, volume_mm3(&r))
}

/// The holes copied on sheet metal stay through a later feature, in the part and in its flat (they were cut in the built
/// part only, and its next feature built it again without them).
fn copied_holes_stay(copies: &[Copies], later: &[&str]) {
    for &later in later {
        // (The same plate with no hole at all: what the flange and the thickness make of it.)
        let (mut plain, _) = plate_of_copied_holes(Copies::Feature, later);
        plain.ps.features.retain(|f| !matches!(f.type_id.as_str(), "extrude" | "linearPattern" | "cPlane"));
        let whole = holes_of(&mut plain).2;
        let t = if later.contains("3 mm") { 3.0 } else { 2.0 };
        for &c in copies {
            let (mut s, holes) = plate_of_copied_holes(c, later);
            let (round, flat, volume) = holes_of(&mut s);
            assert_eq!((round, flat), (holes, holes), "{c:?}, then {later}: holes in the part and in its flat");
            let expected = whole - holes as f64 * std::f64::consts::PI * 9.0 * t;
            assert!((volume - expected).abs() < 1e-3, "{c:?}, then {later}: {volume} mm³, not {expected}");
        }
    }
}

#[test]
fn holes_copied_on_sheet_metal_stay_when_a_hole_follows() {
    copied_holes_stay(&[Copies::Feature, Copies::Reapplied, Copies::Mirror], &["a hole"]);
}

#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn holes_copied_on_sheet_metal_stay_through_later_features() {
    let all = [Copies::Feature, Copies::Reapplied, Copies::Face, Copies::Mirror, Copies::MirrorFace];
    copied_holes_stay(&all, &["nothing", "a hole", "a flange", "a second pattern", "a hole, 3 mm thick", "a flange, 3 mm thick", "a hole, the copies last", "a flange, the copies last"]);
}

/// A copied hole that would reach into a bend is left out with all the pattern's others (live 2027-01-02, 14 mm x 3: the
/// bend's round faces start 2 mm before the flange); up to the bend they are all made.
#[test]
fn a_hole_copied_into_a_bend_takes_the_others_with_it() {
    let pattern = |distance: &str| {
        let mut s = Studio::new();
        let region = s.rectangle(80.0, 60.0);
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
            p.set("radius", expr("2 mm"));
        });
        let r = s.ok();
        let edge = edge_at(&r, DVec3::new(80.0, 30.0, 2.0));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("distance", expr("20 mm"));
        });
        let hole = plate_hole(&mut s, 44.0, 15.0);
        let sketch = s.ps.features[s.ps.features.len() - 2].id;
        s.add("linearPattern", |p| {
            p.set("patternType", en("FEATURE"));
            p.set("instanceFunction", ParamValue::Query(vec![Reference::Feature(sketch), Reference::Feature(hole)]));
            p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
            p.set("distance", expr(distance));
            p.set("instanceCount", expr("3"));
        });
        holes_of(&mut s).0
    };
    assert_eq!([pattern("15.4 mm"), pattern("15.6 mm")], [3, 1]);
}

/// A hole is copied on a plate with a hem too (the hem's round face in the definition kept the copies out).
#[test]
fn a_hole_is_copied_on_a_hemmed_plate() {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(0.0, 30.0, 2.0));
    s.add("sheetMetalHem", |p| p.set("edges", ParamValue::Query(vec![edge])));
    let whole = holes_of(&mut s).2;
    let hole = plate_hole(&mut s, 30.0, 30.0);
    s.add("linearPattern", |p| {
        p.set("patternType", en("FEATURE"));
        p.set("instanceFunction", ParamValue::Query(vec![Reference::Feature(hole)]));
        p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
        p.set("distance", expr("15 mm"));
        p.set("instanceCount", expr("3"));
    });
    let (round, flat, volume) = holes_of(&mut s);
    assert_eq!((round, flat), (3, 3));
    assert!((whole - volume - 3.0 * std::f64::consts::PI * 9.0 * 2.0).abs() < 1e-3, "{volume} of {whole} mm³");
}

/// An 80 × 60 × 2 plate, picks taken from it, then the rectangle cut out through all.
fn plate_cut_after_picks<const N: usize>(corners: [(f64, f64); 2], pick: impl Fn(&RegenResult) -> [Reference; N]) -> (Studio, RegenResult, [Reference; N]) {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
    });
    let picks = pick(&s.ok());
    let mut sk = noshape_sketch::Sketch::new();
    let [(x0, y0), (x1, y1)] = corners;
    let p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch").regions[0].key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    (s, r, picks)
}

/// An edge picked before a cut renamed it is found by a Flange and by a custom feature's sheet metal field: its attribute
/// goes by its name now (cf-sheet-metal-overcut-dogbone's Fold SM 1: "Cannot resolve entities."). A field for walls alone
/// refuses it as before.
#[test]
fn an_edge_picked_before_a_cut_renamed_it_stays_picked() {
    let (mut s, r, [picked]) = plate_cut_after_picks([(30.0, -10.0), (50.0, 10.0)], |r| [edge_at(r, DVec3::new(40.0, 0.0, 2.0))]);
    let now = [15.0, 65.0].map(|x| edge_at(&r, DVec3::new(x, 0.0, 2.0)));
    assert!(!now.contains(&picked), "the cut renamed the edge: {picked:?}, now {now:?}");

    let mut doc = noshape_model::Document::new();
    let source = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");
annotation { "Feature Type Name" : "Picked" }
export const picked = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
        annotation { "Name" : "Edge or face", "Filter" : SheetMetalDefinitionEntityType.FACE || SheetMetalDefinitionEntityType.EDGE }
        definition.side is Query;
        annotation { "Name" : "Wall", "Filter" : SheetMetalDefinitionEntityType.FACE }
        definition.wall is Query;
    }
    {
        throw regenError("edge " ~ !isQueryEmpty(context, definition.side) ~ ", wall " ~ !isQueryEmpty(context, definition.wall));
    });
"#;
    let fs = doc.add_tab("Feature Studio 1", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(source)));
    let opts = RegenOptions { custom_features: Some(noshape_model::custom::DocumentScripts::from_document(&doc)), ..Default::default() };
    s.add(&noshape_model::custom::type_id(fs, "picked"), |p| {
        p.set("side", ParamValue::Query(vec![picked.clone()]));
        p.set("wall", ParamValue::Query(vec![picked.clone()]));
    });
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &opts);
    assert_eq!(r.display.features.last().unwrap().message.as_deref(), Some("edge true, wall false"));
    s.ps.features.pop();

    s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![picked])));
    let r = s.ok();
    let data = r.context.sheet_metal.get(&r.context.bodies[part(&r)].id).expect("data");
    assert!(!data.bends.is_empty(), "the edge flanged");
}

/// Picks that don't suit a Flange stay refused after a cut: a wall's face, and an edge the cut took away.
#[test]
fn a_flange_refuses_a_wall_face_and_an_edge_cut_away() {
    let wall = |r: &RegenResult| {
        let b = &r.context.bodies[part(r)];
        let top = b.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| (c.z - mm(2.0)).abs() < 1e-9)).expect("top");
        Reference::Face((*b.faces[top]).clone())
    };
    let refused = |mut s: Studio, pick: Reference| {
        s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![pick])));
        let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
        let f = r.display.features.last().unwrap();
        assert_eq!((f.status, f.message.as_deref()), (FeatureStatus::Error, Some("Select edges to flange.")));
    };
    let (s, _, [picked]) = plate_cut_after_picks([(-10.0, 25.0), (90.0, 35.0)], |r| [wall(r)]);
    refused(s, picked);
    let (s, _, [picked]) = plate_cut_after_picks([(-10.0, -10.0), (90.0, 10.0)], |r| [edge_at(r, DVec3::new(40.0, 0.0, 2.0))]);
    refused(s, picked);
}

/// A cut through all across a sheet metal plate leaves two sheet metal parts (live c2-sm-rocker-enclosure-sm's Extrude 3
/// splits its part in two; std's eachSheetStillExists: each piece of the definition sheet is still tracked, with walls).
#[test]
#[ignore = "T2: sheet metal std"]
fn a_cut_across_a_sheet_metal_plate_leaves_two_parts() {
    let mut s = Studio::new();
    let region = s.rectangle(80.0, 60.0);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
    });
    s.ok();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(-10.0, 25.0), (90.0, 25.0), (90.0, 35.0), (-10.0, 35.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch").regions[0].key.clone();
    s.add("extrude", |p| {
        p.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionBound", en("THROUGH_ALL"));
    });
    let r = s.ok();
    let solids: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| b.shape.volume().unwrap_or(0.0) * 1e9).collect();
    assert!(solids.len() == 2 && solids.iter().all(|v| (v - 4000.0).abs() < 1e-3), "two 80 × 25 × 2 parts: {solids:?}");
}

/// A plate with a hole and an emboss (live q-sm-pattern-1119's plate): its flat has the hole's loop and the
/// emboss's outline, whichever comes first (the hole took the form's outline off the flat).
#[test]
#[ignore = "T2: sheet metal std (form studio)"]
fn a_flat_keeps_its_form_beside_a_hole() {
    for hole_first in [true, false] {
        let mut s = Studio::new();
        let region = s.rectangle(80.0, 60.0);
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
        });
        let r = s.ok();
        let body = r.context.bodies[part(&r)].id.clone();
        let top = face_at(&r, DVec3::new(40.0, 10.0, 2.0));
        let mut sk = noshape_sketch::Sketch::new();
        let (hole_at, form_at) = (sk.add_point(glam::DVec2::new(mm(25.0), mm(30.0))), sk.add_point(glam::DVec2::new(mm(55.0), mm(30.0))));
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![top.clone()]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        s.ok();
        let hole = |s: &mut Studio| {
            s.add("hole", |h| {
                h.set("scope", ParamValue::Query(vec![Reference::Body(body.clone())]));
                h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: hole_at.0 }]));
                h.set("unitsSystem", en("METRIC"));
                h.set("styleV2", en("SIMPLE"));
                h.set("endStyleV2", en("THROUGH"));
                h.set("holeDiameterV3", expr("6 mm"));
            });
        };
        if hole_first {
            hole(&mut s);
        }
        s.add("sheetMetalFormed", |p| {
            p.set("formPartStudio", ParamValue::Text("library:circle-emboss".into()));
            p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: form_at.0 }]));
            p.set("targetFaces", ParamValue::Query(vec![top.clone()]));
        });
        if !hole_first {
            hole(&mut s);
        }
        let r = s.ok();
        assert!((volume_mm3(&r) - 9638.003952).abs() < 1e-3, "hole first {hole_first}: the formed plate {} mm³", volume_mm3(&r));
        let flat = noshape_model::sheetmetal::flat_pattern_for(&r.context, &r.context.bodies[part(&r)].id).expect("its flat");
        assert!(flat.loops.len() == 2 && !flat.forms.is_empty(), "hole first {hole_first}: loops {} forms {}", flat.loops.len(), flat.forms.len());
    }
}

/// SM-FACES with the L's first leg drawn as two collinear lines (c2-sm-louver's Louver, live 22 faces): the two are
/// one wall, unified apart from the rest, so its ends stay in wall / bend / wall pieces: the L's 3211.3274 mm³ and
/// 14 faces (a unify of the whole part made each end one face: 10).
#[test]
fn collinear_walls_keep_the_ends_in_pieces() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (25.0, 0.0), (50.0, 0.0), (50.0, 30.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let lines: Vec<_> = p.windows(2).map(|w| sk.add_line_between(w[0], w[1]).unwrap()).collect();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("20 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let faces = r.context.bodies[part(&r)].shape.faces().len();
    assert!((volume_mm3(&r) - 3211.3274).abs() < 1e-3 && faces == 14, "{} mm³, {faces} faces: {:#?}", volume_mm3(&r), face_report(&r));
}

/// An Outer flange on a plate's edge that meets a tangent arc at one end (asm-config-assembly's Flange 1: a bracket
/// whose bottom edge runs into an R20 arc): std moves that edge in by the thickness and bend radius for its alignment,
/// the arc kept and a straight step joining it to the moved edge, so the flange is as wide as the edge, as live's (its
/// two 26 x 21 mm flange faces; ours refused "Only straight edges next to a changed edge can be changed yet", so the
/// flange failed with "Cannot create flange with selected alignment").
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn an_outer_flange_beside_a_tangent_arc_moves_its_edge() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (-20.0, 20.0)].iter().map(|&(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y)))).collect();
    for i in 0..3 {
        sk.add_line_between(p[i], p[i + 1]).unwrap();
    }
    let c = sk.add_point(glam::DVec2::new(0.0, mm(20.0)));
    sk.add_arc_between(c, p[3], p[0]).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|g| g.feature == sketch).unwrap().regions[0].key.clone();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("THICKEN"));
        pv.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        pv.set("thickness", expr("3 mm"));
        pv.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let before = volume_mm3(&r);
    let edge = edge_at(&r, DVec3::new(15.0, 0.0, 3.0));
    s.add("sheetMetalFlange", |pv| {
        pv.set("edges", ParamValue::Query(vec![edge]));
        pv.set("distance", expr("25 mm"));
        pv.set("flangeAlignment", en("OUTER"));
    });
    let r = s.ok();
    assert!(volume_mm3(&r) > before + 100.0, "the flange: {} mm³ for the plate's {before}: {:#?}", volume_mm3(&r), face_report(&r));
    // The flange's two faces as wide as the edge (30 mm), 21 mm long (25 less the thickness and bend radius).
    let walls = r.context.bodies[part(&r)].shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some() && f.area().is_ok_and(|a| (a * 1e6 - 30.0 * 21.0).abs() < 1e-3)).count();
    assert_eq!(walls, 2, "{:#?}", face_report(&r));
}

/// An Inner flange on a plate's top edge that steps 0.275 mm to a tab at its end (c2-sm-louver's Flange 3: the tab's
/// edge just off the flange's): the bend ends with the flange at the step, relieved there, not run on past the tab
/// (ours ran it 32 mm out past the plate's end, a second flange); a flange on the opposite edge then regenerates, the
/// tab's side 2.286 mm off it unrelieved.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn an_inner_flange_beside_a_stepped_tab_ends_at_the_step() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 2.286), (12.7, 2.286), (12.7, 0.0), (60.0, 0.0), (60.0, 40.0), (12.7, 40.0), (12.7, 39.725), (0.0, 39.725)].iter().map(|&(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y)))).collect();
    for i in 0..p.len() {
        sk.add_line_between(p[i], p[(i + 1) % p.len()]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|g| g.feature == sketch).unwrap().regions[0].key.clone();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("THICKEN"));
        pv.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        pv.set("thickness", expr("1.628 mm"));
        pv.set("radius", expr("1.628 mm"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(36.0, 40.0, 1.628));
    s.add("sheetMetalFlange", |pv| {
        pv.set("edges", ParamValue::Query(vec![edge]));
        pv.set("distance", expr("20 mm"));
        pv.set("flangeAlignment", en("INNER"));
    });
    let r = s.ok();
    let bb = r.context.bodies[part(&r)].shape.bounding_box(true).unwrap();
    assert!(bb.min.x > -1e-9, "the part reaches x {} mm: {:#?}", bb.min.x * 1e3, face_report(&r));
    // A second Inner flange on the plate's opposite edge (the louver's Flange 4): the part's end faces at the step stay
    // that edge's, not the step's, so std moves that edge alone ("Cannot create flange with selected alignment").
    let edge = edge_at(&r, DVec3::new(36.0, 0.0, 1.628));
    s.add("sheetMetalFlange", |pv| {
        pv.set("edges", ParamValue::Query(vec![edge]));
        pv.set("distance", expr("20 mm"));
        pv.set("flangeAlignment", en("INNER"));
    });
    let r = s.ok();
    // The tab's bottom 2.286 mm off that edge is a side of its own, not a moved-in edge: no relief trims it (live's
    // Flange 4 keeps the tab's 20.676 mm² strip).
    let b = &r.context.bodies[part(&r)].shape;
    let strip = b.faces().into_iter().find(|f| f.face_plane().ok().flatten().is_some_and(|pl| pl.unit_normal().y < -0.999 && (pl.origin.y * 1e3 - 2.286).abs() < 1e-6));
    let area = strip.and_then(|f| f.area().ok()).unwrap_or(0.0) * 1e6;
    assert!((area - 12.7 * 1.628).abs() < 1e-3, "the tab's bottom strip: {area} mm²: {:#?}", face_report(&r));
}

/// A flange aligned at its bend on a plate with a hole (c2-sm-louver's Flange 9: its wall has holes): std moves the
/// plate's edge back to align the flange, the hole staying as it is ("Cannot create flange with selected alignment"
/// while ours couldn't change an edge of a face with holes).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_bend_aligned_flange_on_a_plate_with_a_hole() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)].iter().map(|&(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y)))).collect();
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    sk.add_circle(glam::DVec2::new(mm(30.0), mm(20.0)), mm(5.0));
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|g| g.feature == sketch).unwrap().regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).unwrap().key.clone();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("THICKEN"));
        pv.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(30.0, 40.0, 2.0));
    s.add("sheetMetalFlange", |pv| {
        pv.set("edges", ParamValue::Query(vec![edge]));
        pv.set("distance", expr("20 mm"));
        pv.set("flangeAlignment", en("BEND"));
    });
    let r = s.ok();
    assert!(r.context.bodies[part(&r)].shape.faces().iter().any(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. })) && f.area().is_ok_and(|a| (a * 1e6 - std::f64::consts::PI * 10.0 * 2.0).abs() < 1e-3)), "the hole's wall");
}

/// A bend relief's round is centred (depth scale - 1) × R past the bend's tangent line, also on a bend that isn't 90°
/// (live 2254: c2-sm-louver's Flange 3, depth scale 1, the round centred on the tangent line 0.51 mm past the tab).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_bend_reliefs_round_is_centred_on_the_tangent_line() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (12.7, 40.0), (12.7, 39.725), (0.0, 39.725)].iter().map(|&(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y)))).collect();
    for i in 0..p.len() {
        sk.add_line_between(p[i], p[(i + 1) % p.len()]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|g| g.feature == sketch).unwrap().regions[0].key.clone();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("THICKEN"));
        pv.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        pv.set("thickness", expr("1.628 mm"));
        pv.set("radius", expr("1.628 mm"));
        pv.set("defaultBendReliefDepthScale", expr("1"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(36.0, 40.0, 1.628));
    s.add("sheetMetalFlange", |pv| {
        pv.set("edges", ParamValue::Query(vec![edge]));
        pv.set("distance", expr("20 mm"));
        pv.set("flangeAlignment", en("INNER"));
        pv.set("bendAngle", expr("50 deg"));
    });
    let r = s.ok();
    let cylinders: Vec<(DVec3, DVec3, f64)> = r.context.bodies[part(&r)].shape.faces().iter().filter_map(|f| match f.face_surface() {
        Ok(noshape_kernel::Surface::Cylinder { origin, axis, radius, .. }) => Some((origin, axis, radius)),
        _ => None,
    }).collect();
    let bend = cylinders.iter().find(|c| c.1.x.abs() > 0.999 && (c.2 - mm(1.628)).abs() < 1e-9).expect("the bend's inner face");
    let round = cylinders.iter().find(|c| c.1.z.abs() > 0.999 && (c.2 - mm(1.628 * 1.0625 / 2.0)).abs() < 1e-9).unwrap_or_else(|| panic!("the relief's round: {:#?}", face_report(&r)));
    assert!((round.0.y - bend.0.y).abs() < 1e-7, "the round at y {} mm, the tangent line at {} mm", round.0.y * 1e3, bend.0.y * 1e3);
}

/// A part pattern (New) of a sheet metal part with a flange copies it whole (c2-sm-louver's Linear pattern 2: live's
/// ten copies 56 faces each as the seed; ours came out as a plate and loose flange walls).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_pattern_of_a_flanged_part_copies_it_whole() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 2.286), (12.7, 2.286), (12.7, 0.0), (60.0, 0.0), (60.0, 40.0), (12.7, 40.0), (12.7, 39.725), (0.0, 39.725)].iter().map(|&(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y)))).collect();
    for i in 0..p.len() {
        sk.add_line_between(p[i], p[(i + 1) % p.len()]).unwrap();
    }
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|g| g.feature == sketch).unwrap().regions[0].key.clone();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("THICKEN"));
        pv.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        pv.set("thickness", expr("1.628 mm"));
        pv.set("radius", expr("1.628 mm"));
    });
    let r = s.ok();
    for at in [DVec3::new(36.0, 40.0, 1.628), DVec3::new(36.0, 0.0, 1.628)] {
        let edge = edge_at(&r, at);
        s.add("sheetMetalFlange", |pv| {
            pv.set("edges", ParamValue::Query(vec![edge]));
            pv.set("distance", expr("20 mm"));
            pv.set("flangeAlignment", en("INNER"));
        });
    }
    let r = s.ok();
    let seed = &r.context.bodies[part(&r)];
    let (faces, volume) = (seed.shape.faces().len(), volume_mm3(&r));
    let body = seed.id.clone();
    s.add("linearPattern", |p| {
        p.set("patternType", en("PART"));
        p.set("entities", ParamValue::Query(vec![Reference::Body(body.clone())]));
        p.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        p.set("distance", expr("100 mm"));
        p.set("instanceCount", expr("2"));
        p.set("operationType", en("NEW"));
    });
    let r = s.ok();
    let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| (b.shape.faces().len(), b.shape.volume().unwrap_or(0.0) * 1e9)).collect();
    assert!(solids.len() == 2 && solids.iter().all(|&(f, v)| f == faces && (v - volume).abs() < 1e-3), "the seed {faces} faces, {volume} mm³; the parts {solids:?}");
}

/// An L of two sketch lines on `plane`, Extrude-type Sheet metal model as live 2468 made its probes (c2-sm-louver's
/// "Side": opposite direction, flip direction up; depth 50, 2 mm thick, R 2, K 0.45): its flat body's box in mm.
fn probe_flat_box(plane: DatumPlane, pts: [(f64, f64); 3]) -> ([f64; 3], [f64; 3]) {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = pts.map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let lines = [sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[1], p[2]).unwrap()];
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(plane)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    s.ok();
    s.add("sheetMetalStart", |pv| {
        pv.set("process", en("EXTRUDE"));
        pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
        pv.set("depth", expr("50 mm"));
        pv.set("thickness", expr("2 mm"));
        pv.set("radius", expr("2 mm"));
        pv.set("kFactor", expr("0.45"));
        pv.set("oppositeDirection", ParamValue::Bool(true));
        pv.set("flipDirectionUp", ParamValue::Bool(true));
    });
    let r = s.ok();
    let part = &r.context.bodies[part(&r)];
    let flat = noshape_model::sheetmetal::flat_body(&r.context, &noshape_model::sheetmetal::flat_body_id(&part.id), &part.name).expect("the flat body");
    let b = flat.shape.bounding_box(false).expect("its box");
    let r3 = |v: DVec3| [v.x, v.y, v.z].map(|c| (c * 1e6).round() / 1e3);
    (r3(b.min), r3(b.max))
}

/// Live 2468: the flat lies where its fixed face (the first sketch segment's) puts it: (p·x, p·y, (p − o)·n) with
/// that face's plane frame, so under z = 0 with in-plane coordinates kept (SM Front: (−y, z, −x); SM Top: (x, z, −y)).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn the_flat_lies_where_its_first_wall_puts_it() {
    let front = probe_flat_box(DatumPlane::Front, [(0.0, 30.0), (0.0, 0.0), (40.0, 0.0)]);
    assert_eq!(front, ([0.0, -36.555, -2.0], [50.0, 30.0, 0.0]), "SM Front");
    let top = probe_flat_box(DatumPlane::Top, [(100.0, 0.0), (140.0, 0.0), (140.0, 30.0)]);
    assert_eq!(top, ([100.0, 0.0, -2.0], [166.555, 50.0, 0.0]), "SM Top");
    // Its sketch line off the origin: still under z = 0, y 0…50 (z = 80 − y).
    let (lo, hi) = probe_flat_box(DatumPlane::Top, [(200.0, 80.0), (240.0, 80.0), (240.0, 110.0)]);
    assert_eq!((lo[1], lo[2], hi[1], hi[2]), (0.0, -2.0, 50.0, 0.0), "SM Top offset: {lo:?} {hi:?}");
    // The wall drawn first is the fixed one: x = −y, x −30…40.555.
    let (lo, hi) = probe_flat_box(DatumPlane::Top, [(340.0, 30.0), (340.0, 0.0), (300.0, 0.0)]);
    assert_eq!((lo[0], lo[2], hi[0], hi[2]), (-30.0, -2.0, 40.555, 0.0), "SM Top wall-first: {lo:?} {hi:?}");
}

/// The flat's +z is the model's up: the definition face's normal with Flip direction up, else its reverse (std
/// pcbEnd's hold plane). A plate thickened up from Top with a flange on its far edge (y 40) lies as seen from Top, under
/// z 0 (live skasm 11-19 thickened flat placement: x 0...100, y 0...78.56, z -2...0 for a 100 x 60 plate); thickened down
/// (Opposite direction) it is turned over, y < 0, above z 0 (live: y -78.56...0, z 0...2), and so with Flip direction up
/// (c2-sm-louver's flat face S2E6G at z +2.032 facing +z).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_thickened_plates_flat_lies_by_its_up_side() {
    for (flip, down) in [(false, false), (true, false), (false, true)] {
        let mut s = Studio::new();
        let region = s.rectangle(60.0, 40.0);
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
            p.set("radius", expr("2 mm"));
            p.set("flipDirectionUp", ParamValue::Bool(flip));
            p.set("oppositeDirection", ParamValue::Bool(down));
        });
        let r = s.ok();
        let edge = edge_at(&r, DVec3::new(30.0, 40.0, if down { 0.0 } else { 2.0 }));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("distance", expr("20 mm"));
        });
        let r = s.ok();
        let part = &r.context.bodies[part(&r)];
        let flat = noshape_model::sheetmetal::flat_body(&r.context, &noshape_model::sheetmetal::flat_body_id(&part.id), &part.name).expect("the flat body");
        let b = flat.shape.bounding_box(false).expect("its box");
        let (lo, hi) = (b.min * 1e3, b.max * 1e3);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
        assert!(near(lo.x, 0.0) && near(hi.x, 60.0), "flip {flip} down {down}: x {lo} {hi}");
        if flip || down {
            assert!(near(hi.y, 0.0) && lo.y < -55.0 && near(lo.z, 0.0) && near(hi.z, 2.0), "flip {flip} down {down}: turned over {lo} {hi}");
        } else {
            assert!(near(lo.y, 0.0) && hi.y > 55.0 && near(lo.z, -2.0) && near(hi.z, 0.0), "as seen from Top {lo} {hi}");
        }
    }
}

/// After a Bend the flat's frame is the folding piece's own bottom face (live behaviours "skasm flat fixed piece"): a
/// 60 x 40 x 2 plate with a 15 mm Flange, bent 90 degrees on a line x = c; the piece with the Flange stays put (the
/// dialog's holdOtherSide, std applyEditLogicForHoldOther), the flat (x, y) boxes as live's ff-a, ff-b, ff-d, ff-e.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_bent_plates_flat_lies_by_its_folding_piece() {
    for (c, flange_x, hold, want) in [(30.0, 60.0, true, [-40.0, -31.72, 0.0, 41.83]), (10.0, 60.0, true, [-40.0, -11.72, 0.0, 61.83]), (50.0, 60.0, true, [-40.0, -51.72, 0.0, 21.83]), (10.0, 0.0, false, [0.0, -51.72, 40.0, 21.83])] {
        let mut s = Studio::new();
        let region = s.rectangle(60.0, 40.0);
        s.add("sheetMetalStart", |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", ParamValue::Query(vec![region]));
            p.set("thickness", expr("2 mm"));
            p.set("radius", expr("2 mm"));
        });
        let r = s.ok();
        let edge = edge_at(&r, DVec3::new(flange_x, 20.0, 2.0));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("distance", expr("15 mm"));
        });
        let mut sk = noshape_sketch::Sketch::new();
        let (a, b) = (sk.add_point(glam::DVec2::new(mm(c), 0.0)), sk.add_point(glam::DVec2::new(mm(c), mm(40.0))));
        let line = sk.add_line_between(a, b).unwrap().0;
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        let r = s.ok();
        let top = face_at(&r, DVec3::new(45.0, 20.0, 2.0));
        s.add("sheetMetalBend", move |p| {
            p.set("bendReference", ParamValue::Query(vec![Reference::SketchEntity { sketch, entity: line }]));
            p.set("face", ParamValue::Query(vec![top]));
            p.set("bendAngle", expr("90 deg"));
            p.set("holdOtherSide", ParamValue::Bool(hold));
        });
        let r = s.ok();
        let part = &r.context.bodies[part(&r)];
        let flat = noshape_model::sheetmetal::flat_body(&r.context, &noshape_model::sheetmetal::flat_body_id(&part.id), &part.name).expect("the flat body");
        let b = flat.shape.bounding_box(false).expect("its box");
        let (lo, hi) = (b.min * 1e3, b.max * 1e3);
        let got = [lo.x, lo.y, hi.x, hi.y];
        assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.01) && (lo.z + 2.0).abs() < 1e-3 && hi.z.abs() < 1e-3, "bend x {c}, flange x {flange_x}: {lo} {hi}, live {want:?}");
    }
}

/// The lowest vertex of the part's bend faces at x (mm): a bend's end.
fn bend_end_at(r: &RegenResult, x: f64) -> Reference {
    let b = &r.context.bodies[part(r)];
    let mut ends: Vec<DVec3> = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).flat_map(|f| f.vertices()).filter_map(|v| v.vertex_point().ok()).map(|p| p * 1e3).filter(|p| (p.x - x).abs() < 1e-6).collect();
    ends.sort_by(|a, b| a.z.total_cmp(&b.z).then(a.y.total_cmp(&b.y)));
    vertex_at(r, *ends.first().unwrap_or_else(|| panic!("no bend end at x = {x}")))
}

/// Bend relief only edits a relief there is (live, behaviours psui sm-060…066 and the bend-relief-new-edit-reedit
/// recording): a flange along the plate's whole edge runs its bend out to the sheet's side, no corner there, so
/// "Selection is not a bend relief."; a partial flange's bend ends inside the plate's edge, a relief's corner.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn bend_relief_takes_only_a_bend_end_with_a_relief() {
    for (partial, x, ok) in [(false, 60.0, false), (true, 50.0, true)] {
        let mut s = plate("2 mm");
        let r = s.ok();
        let edge = edge_at(&r, DVec3::new(30.0, 40.0, 2.0));
        s.add("sheetMetalFlange", |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("distance", expr("20 mm"));
            if partial {
                p.set("isPartialFlange", ParamValue::Bool(true));
                p.set("firstBoundType", en("BLIND"));
                p.set("firstBoundOffset", expr("10 mm"));
                p.set("hasSecondBound", ParamValue::Bool(true));
                p.set("secondBoundType", en("BLIND"));
                p.set("secondBoundOffset", expr("10 mm"));
            }
        });
        let r = s.ok();
        let corner = bend_end_at(&r, x);
        s.add("sheetMetalBendRelief", |p| p.set("bendRelief", ParamValue::Query(vec![corner])));
        let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
        let last = r.display.features.last().expect("Bend relief's status");
        if ok {
            assert!(matches!(last.status, FeatureStatus::Ok), "partial flange's end: {:?} {:?}", last.status, last.message);
        } else {
            assert!(matches!(last.status, FeatureStatus::Error) && last.message.as_deref() == Some("Selection is not a bend relief."), "whole-edge flange's end: {:?} {:?}", last.status, last.message);
        }
    }
}

/// A flange on a plate's edge whose free side runs on past the bend's end (here an R 20 arc tangent to the edge) tears
/// the plate at the flange's square end: the plate keeps its corner, the bend ends square (live config-assembly
/// 08590a's Flange 1: planar bend ends at the flange's side). 3 mm, R 1,
/// 25 mm Outer: the plate less the 26 × 4 mm strip, the quarter annulus R 1–4 and the 21 mm flange along 26 mm.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_flange_beside_a_side_running_on_tears_the_plate() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (26.0, 0.0), (26.0, 20.0), (-20.0, 20.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    for i in 0..3 {
        sk.add_line_between(p[i], p[i + 1]).unwrap();
    }
    let c = sk.add_point(glam::DVec2::new(0.0, mm(20.0)));
    sk.add_arc_between(c, p[3], p[0]).unwrap();
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    let key = r.display.sketches.iter().find(|x| x.feature == sketch).expect("sketch").regions[0].key.clone();
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch, key }]));
        p.set("thickness", expr("3 mm"));
        p.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(13.0, 0.0, 0.0));
    s.add("sheetMetalFlange", |p| {
        p.set("edges", ParamValue::Query(vec![edge]));
        p.set("flangeAlignment", en("OUTER"));
        p.set("distance", expr("25 mm"));
    });
    let r = s.ok();
    let got = volume_mm3(&r);
    let b = &r.context.bodies[part(&r)];
    for f in b.shape.faces() {
        assert!(matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_) | noshape_kernel::Surface::Cylinder { .. })), "a face neither planar nor cylindrical: {:?} (volume {got:.6} mm³)", f.face_surface());
    }
    let region = 46.0 * 20.0 - (400.0 - std::f64::consts::PI * 100.0);
    let want = (region - 26.0 * 4.0) * 3.0 + std::f64::consts::PI / 4.0 * 15.0 * 26.0 + 21.0 * 26.0 * 3.0;
    assert!((got - want).abs() < 1e-3, "volume {got:.6} mm³, want {want:.6}");
    // In the flat the plate's corner, past its bend edge, meets the flange's end (live's info).
    let st = r.display.features.last().expect("Flange's status");
    assert!(matches!(st.status, FeatureStatus::Info) && st.message.as_deref() == Some("Collision in sheet metal flat pattern."), "{:?} {:?}", st.status, st.message);
}

/// A partial flange with a Tear relief: in the flat the plate beyond the flange's end touches only the bend's own strip,
/// no collision (live fs sm5d, all OK).
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_partial_flange_with_a_tear_relief_has_no_flat_collision() {
    let mut s = plate("2 mm");
    let r = s.ok();
    let edge = edge_at(&r, DVec3::new(30.0, 40.0, 2.0));
    let model = s.ps.features.iter().find(|f| f.type_id == "sheetMetalStart").map(|f| f.id).expect("model");
    if let Some(f) = s.ps.features.iter_mut().find(|f| f.id == model) {
        f.params.set("defaultBendReliefStyle", en("TEAR"));
    }
    for alignment in ["OUTER", "INNER", "MIDDLE"] {
        let mut s = Studio { ps: s.ps.clone(), units: s.units };
        let edge = edge.clone();
        s.add("sheetMetalFlange", move |p| {
            p.set("edges", ParamValue::Query(vec![edge]));
            p.set("flangeAlignment", en(alignment));
            p.set("distance", expr("20 mm"));
            p.set("isPartialFlange", ParamValue::Bool(true));
            p.set("firstBoundType", en("BLIND"));
            p.set("firstBoundOffset", expr("10 mm"));
            p.set("hasSecondBound", ParamValue::Bool(true));
            p.set("secondBoundType", en("BLIND"));
            p.set("secondBoundOffset", expr("10 mm"));
        });
        let r = s.ok();
        let st = r.display.features.last().expect("Flange's status");
        assert!(matches!(st.status, FeatureStatus::Ok), "{alignment}: {:?} {:?}", st.status, st.message);
    }
}

/// Live (skasm-q1627 / q2202, ui-parity sm-box): a sheet metal face, edge or vertex is labelled after the feature that
/// made its definition entity as it is now: after Flange 2, the plate's top still reads Sheet metal model 1, Flange 2's
/// wall Flange 2, Flange 1's vertices, bend 1 and the corners where the flanges meet Flange 1.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn sheet_metal_entities_are_labelled_after_their_definition_entitys_feature() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    let model = s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    let mut flanges = Vec::new();
    for at in [DVec3::new(20.0, 0.0, 2.0), DVec3::new(60.0, 25.0, 2.0)] {
        let r = s.ok();
        let e = edge_at(&r, at);
        flanges.push(s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![e]))));
    }
    let r = s.ok();
    let owner = |e: &Reference| r.context.sheet_metal.values().find_map(|d| d.label_owners.iter().find(|(x, _)| x == e).map(|(_, f)| *f));
    assert_eq!(owner(&face_at(&r, DVec3::new(30.0, 21.0, 2.0))), Some(model), "the plate's top");
    assert_eq!(owner(&face_at(&r, DVec3::new(62.0, 21.0, 14.5))), Some(flanges[1]), "Flange 2's outer wall");
    assert_eq!(owner(&vertex_at(&r, DVec3::new(0.0, -2.0, 25.0))), Some(flanges[0]), "Flange 1's top corner");
    // Bend 1 and the corner vertices where the flanges meet: their definition entities are the plate's edge and
    // corner as Flange 1's boolean joined them to the flange, new entities of Flange 1's (live skasm-q2202).
    let s2 = std::f64::consts::SQRT_2;
    assert_eq!(owner(&face_at(&r, DVec3::new(30.0, 2.0 - s2, 4.0 - s2))), Some(flanges[0]), "bend 1");
    assert_eq!(owner(&vertex_at(&r, DVec3::new(60.0, -2.0, 4.0))), Some(flanges[0]), "corner (60, -2, 4)");
    assert_eq!(owner(&vertex_at(&r, DVec3::new(60.0, 0.0, 4.0))), Some(flanges[0]), "corner (60, 0, 4)");
}

/// Live (skasm-q1627, sm-box after Flange 2): two flanges added one after the other on adjacent edges. Flange 2's bend
/// pulls the plate back to x 58, so Flange 1's bend ends there (cylinders 364.42 / 182.21 mm²) and Flange 1's wall runs
/// on to x 60 over a 2 × 2 mm corner face at z 4: 23 faces.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn a_second_flange_beside_the_first_ends_its_bend_at_the_plate() {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    for at in [DVec3::new(20.0, 0.0, 2.0), DVec3::new(60.0, 25.0, 2.0)] {
        let r = s.ok();
        let e = edge_at(&r, at);
        s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![e])));
    }
    let r = s.ok();
    let faces = face_report(&r);
    let has = |kind: &str, area: f64| faces.iter().any(|f| f.starts_with(kind) && f.split(' ').nth(1).and_then(|a| a.parse::<f64>().ok()).is_some_and(|a| (a - area).abs() < 0.01));
    assert!(faces.len() == 23 && has("CYLINDER", 364.42) && has("CYLINDER", 182.21) && has("PLANE", 4.0), "{faces:#?}");
}

/// The part's straight edge along x nearest `(y, z)` mm (within 10 mm).
fn x_edge_near(r: &RegenResult, y: f64, z: f64) -> Reference {
    let b = &r.context.bodies[part(r)];
    let (v10, v50) = (noshape_kernel::make_vertex(DVec3::new(10.0, y, z) * 1e-3).unwrap(), noshape_kernel::make_vertex(DVec3::new(50.0, y, z) * 1e-3).unwrap());
    let along_x = |e: &noshape_kernel::Shape| {
        let (a, c) = (noshape_kernel::distance(&v10, e).ok()?, noshape_kernel::distance(&v50, e).ok()?);
        let straight = (a.point_b.x * 1e3 - 10.0).abs() < 1e-6 && (c.point_b.x * 1e3 - 50.0).abs() < 1e-6 && (a.distance - c.distance).abs() < 1e-9;
        (straight && a.distance < 10e-3).then_some(a.distance)
    };
    let i = b.shape.edges().iter().enumerate().filter_map(|(i, e)| along_x(e).map(|d| (i, d))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
    Reference::Edge((*b.edges[i.unwrap_or_else(|| panic!("no edge along x near ({y}, {z})"))]).clone())
}

/// The highest straight edge along x on the y < 1 mm side (a y = 0 flange wall's top), the outer one first.
fn top_x_edge(r: &RegenResult) -> Reference {
    let b = &r.context.bodies[part(r)];
    let (v10, v50) = (noshape_kernel::make_vertex(DVec3::new(0.010, 0.0, 0.0)).unwrap(), noshape_kernel::make_vertex(DVec3::new(0.050, 0.0, 0.0)).unwrap());
    let at = |e: &noshape_kernel::Shape| {
        let (a, c) = (noshape_kernel::distance(&v10, e).ok()?, noshape_kernel::distance(&v50, e).ok()?);
        let straight = (a.point_b.x - 0.010).abs() < 1e-9 && (c.point_b.x - 0.050).abs() < 1e-9 && (a.point_b.y - c.point_b.y).abs() < 1e-9 && (a.point_b.z - c.point_b.z).abs() < 1e-9;
        (straight && a.point_b.y < 1e-3).then_some(a.point_b)
    };
    let edges = b.shape.edges();
    let i = edges.iter().enumerate().filter_map(|(i, e)| at(e).map(|p| (i, p))).max_by(|a, b| a.1.z.total_cmp(&b.1.z).then(b.1.y.total_cmp(&a.1.y))).map(|(i, _)| i);
    Reference::Edge((*b.edges[i.expect("a straight edge along x")]).clone())
}

/// The last feature's (status, message) after a regeneration that may fail.
fn last_message(s: &Studio) -> (FeatureStatus, Option<String>) {
    let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
    let f = r.display.features.last().unwrap();
    (f.status, f.message.clone())
}

/// A 60 × 40 × 2 mm plate with a line across it at x = 30 (Sketch 2; live errors-1123 plate-bend), or `line` instead.
fn plate_bend(line: [(f64, f64); 2]) -> (Studio, Reference, RegenResult) {
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("1 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let [a, b] = line.map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
    let line = sk.add_line_between(a, b).unwrap().0;
    let sketch = s.add("sketch", |pv| {
        pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let r = s.ok();
    (s, Reference::SketchEntity { sketch, entity: line }, r)
}

/// Live errors-1123 (sheet-metal.md): Flange, Hem and Bend failures give live's messages, word for word.
#[test]
#[ignore = "T2: sheet metal / frames (P3), long std regenerations"]
fn sheet_metal_failures_say_what_live_says() {
    let failed = |m: &str| (FeatureStatus::Error, Some(m.to_string()));
    let joint = |op: &str| format!("Cannot create {op} on an edge that is a joint, fillet, chamfer, or internal to the sheet metal model.");
    let mut seen = Vec::new();
    let mut check = |case: &str, got: (FeatureStatus, Option<String>), want: (FeatureStatus, Option<String>)| seen.push((case.to_string(), got.clone(), got == want, want));
    // Flange / Hem on g34 (Flange 1 on y = 0's top edge, its bend along x).
    // The joint edge: Flange 1's bend's straight edge on the wall's inner side, (30, 0, 4).
    for (ty, op, empty) in [("sheetMetalFlange", "flange", true), ("sheetMetalFlange", "flange", false), ("sheetMetalHem", "hem", true), ("sheetMetalHem", "hem", false)] {
        let mut s = g34();
        let r = s.ok();
        let edges = if empty { vec![] } else { vec![x_edge_near(&r, -1.0, 3.0)] };
        s.add(ty, |p| p.set("edges", ParamValue::Query(edges)));
        let want = if empty { format!("Select edges to {op}.") } else { joint(op) };
        check(&format!("{op} {}", if empty { "empty" } else { "joint" }), last_message(&s), failed(&want));
    }
    // Hem 30 mm on Flange 1's top edge folds back into the base (live u-hm-long); the other way is fine.
    for opposite in [false, true] {
        let mut s = g34();
        let r = s.ok();
        let top = top_x_edge(&r);
        s.add("sheetMetalHem", |p| {
            p.set("edges", ParamValue::Query(vec![top]));
            p.set("length", expr("30 mm"));
            p.set("oppositeDirection", ParamValue::Bool(opposite));
        });
        let got = last_message(&s);
        if opposite {
            check("hem long opposite", (got.0, None), (FeatureStatus::Ok, None));
        } else {
            check("hem long", got, failed("Cannot create hem."));
            let r = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions::default());
            let hem = r.display.features.last().unwrap().error_mesh.clone().expect("the hem it couldn't make");
            assert!(!hem.indices.is_empty() && !hem.edges.is_empty());
        }
    }
    // The same on sm-box (qa's ERR-SM-HEM-LONG: Flange 1 and Flange 2 apart, default distances): live "Cannot create hem."
    let mut s = Studio::new();
    let region = s.rectangle(60.0, 40.0);
    s.add("sheetMetalStart", |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![region]));
        p.set("thickness", expr("2 mm"));
        p.set("radius", expr("2 mm"));
    });
    for at in [DVec3::new(20.0, 0.0, 2.0), DVec3::new(60.0, 25.0, 2.0)] {
        let r = s.ok();
        let e = edge_at(&r, at);
        s.add("sheetMetalFlange", |p| p.set("edges", ParamValue::Query(vec![e])));
    }
    let r = s.ok();
    let top = top_x_edge(&r);
    s.add("sheetMetalHem", |p| {
        p.set("edges", ParamValue::Query(vec![top]));
        p.set("length", expr("30 mm"));
    });
    check("hem long on sm-box", last_message(&s), failed("Cannot create hem."));
    // Bend.
    let divide = "The bend line did not divide the sheet metal into at least two parts.";
    let (mut s, line, r) = plate_bend([(30.0, 0.0), (30.0, 40.0)]);
    let top = face_at(&r, DVec3::new(15.0, 20.0, 2.0));
    s.add("sheetMetalBend", |p| p.set("face", ParamValue::Query(vec![top.clone()])));
    check("bend no line", last_message(&s), failed("Select a line."));
    s.ps.features.pop();
    s.add("sheetMetalBend", |p| p.set("bendReference", ParamValue::Query(vec![line.clone()])));
    check("bend no face", last_message(&s), failed("Select a planar sheet metal face."));
    s.ps.features.pop();
    let bend = |s: &mut Studio, line: &Reference, top: &Reference, radius: Option<&str>| {
        let (line, top) = (line.clone(), top.clone());
        s.add("sheetMetalBend", move |p| {
            p.set("bendReference", ParamValue::Query(vec![line]));
            p.set("face", ParamValue::Query(vec![top]));
            if let Some(r) = radius {
                p.set("useDefaultRadius", ParamValue::Bool(false));
                p.set("bendRadius", expr(r));
            }
        });
    };
    bend(&mut s, &line, &top, Some("100 mm"));
    check("bend radius 100", last_message(&s), failed(divide));
    s.ps.features.pop();
    // (Live's bd-twice, Bend 2 on Bend 1's line and face, "Select a planar sheet metal face.": ERR-SM-BEND-WORDS, open.)
    for (case, l) in [("bend off the plate", [(80.0, 0.0), (80.0, 40.0)]), ("bend on the plate's edge", [(0.0, 0.0), (60.0, 0.0)])] {
        let (mut s, line, r) = plate_bend(l);
        let top = face_at(&r, DVec3::new(15.0, 20.0, 2.0));
        bend(&mut s, &line, &top, None);
        check(case, last_message(&s), failed(divide));
    }
    let wrong: Vec<String> = seen.iter().filter(|c| !c.2).map(|(case, got, _, want)| format!("{case}: {got:?}, live {want:?}")).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Finish flex PCB model unfolds the part it finishes (live c2-cov2-flex-pcb: a 40 / 25 / 40 mm path 30 mm deep, 0.2 mm
/// thick, bends of 1 mm, K factor 0, lies flat from x 0 to 104.142 with its walls and bends as faces of their own; ours
/// stayed folded). With Unfold selected only the picked bend opens. The saved document's part is live's since v0.4.120:
/// 624.849556 mm³, 6302.1522 mm² (folded, up to v0.4.118: 626.734512, 6321.127).
#[test]
fn finish_flex_pcb_unfolds_the_part_as_live() {
    for selected in [false, true] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(0.0, 0.0), (40.0, 0.0), (40.0, 25.0), (0.0, 25.0)].map(|(x, y)| sk.add_point(glam::DVec2::new(mm(x), mm(y))));
        let lines: Vec<_> = (0..3).map(|k| sk.add_line_between(p[k], p[k + 1]).unwrap()).collect();
        let sketch = s.add("sketch", |pv| {
            pv.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            pv.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        });
        s.ok();
        s.add("pcbStart", |pv| {
            pv.set("process", en("EXTRUDE"));
            pv.set("sketchCurves", ParamValue::Query(lines.iter().map(|e| Reference::SketchEntity { sketch, entity: e.0 }).collect()));
            pv.set("depth", expr("30 mm"));
            pv.set("thickness", expr("0.2 mm"));
            pv.set("radius", expr("1 mm"));
            pv.set("kFactor", expr("0"));
        });
        let r = s.ok();
        let id = r.context.bodies[part(&r)].id.clone();
        let hold = face_at(&r, DVec3::new(20.0, 0.0, 15.0));
        let bend = face_at(&r, DVec3::new(39.0 + 0.5f64.sqrt(), 1.0 - 0.5f64.sqrt(), 15.0));
        s.add("pcbEnd", |pv| {
            pv.set("unfoldType", en(if selected { "UNFOLD_SELECTED" } else { "UNFOLD_ALL" }));
            pv.set("entitiesToUnfold", ParamValue::Query(vec![bend]));
            pv.set("holdEntity", ParamValue::Query(vec![hold]));
            pv.set("pcbPart", ParamValue::Query(vec![Reference::Body(id)]));
        });
        let r = s.ok();
        let shape = &r.context.bodies[part(&r)].shape;
        let b = shape.bounding_box(true).expect("its box");
        let (lo, hi, faces, vol) = (b.min * 1e3, b.max * 1e3, shape.faces().len(), volume_mm3(&r));
        let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
        assert!(near(lo.x, 0.0) && near(lo.y, -0.2) && near(lo.z, 0.0) && near(hi.z, 30.0) && faces == 22, "selected {selected}: {lo} {hi}, {faces} faces");
        if selected {
            assert!(near(hi.x, 39.0 + std::f64::consts::FRAC_PI_2 + 23.0 + 1.2) && near(hi.y, 40.0), "one bend opened {lo} {hi}");
        } else {
            assert!(near(hi.x, 104.141593) && near(hi.y, 0.0) && near(vol, 624.849556), "flat {lo} {hi}, {vol} mm³");
        }
    }
}
