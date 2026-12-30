//! Integration tests for the batch A feature evaluators: sweep, loft,
//! thicken, enclose, rib, hole, external thread, draft, face blend, modify
//! fillet, split, patterns, mirror, transform, copy, delete/move face.

use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{BodyId, DatumPlane, FeatureId, Reference, Role, TopoName};
use noshape_model::regen::context::{Body, Context};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};
use std::sync::Arc;

const PI: f64 = std::f64::consts::PI;

struct T {
    ps: PartStudio,
    units: UnitPrefs,
    reg: Regenerator,
}

fn e(s: &str) -> ParamValue {
    ParamValue::Expr(ExprValue::new(s))
}
fn q(v: Vec<Reference>) -> ParamValue {
    ParamValue::Query(v)
}
fn en(s: &str) -> ParamValue {
    ParamValue::Enum(s.into())
}
fn b(v: bool) -> ParamValue {
    ParamValue::Bool(v)
}

impl T {
    fn new() -> Self {
        // Sheet metal runs by std, as in the app (the host's natives).
        noshape_model::custom::register();
        T { ps: PartStudio::new(), units: UnitPrefs::default(), reg: Regenerator::new() }
    }
    fn regen(&mut self) -> RegenResult {
        self.reg.regenerate(&self.ps, &ConfigValues::default(), &self.units, &RegenOptions::default())
    }
    fn add(&mut self, ty: &str, params: &[(&str, ParamValue)]) -> FeatureId {
        // A Hole needs a Merge scope (live L56): the parts so far, as the
        // dialog fills it, unless the test gives one.
        let scope = (ty == "hole" && !params.iter().any(|(k, _)| *k == "scope")).then(|| {
            let r = self.regen();
            r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone())).collect::<Vec<_>>()
        });
        let mut f = self.ps.new_feature(ty, &self.units).unwrap_or_else(|| panic!("no feature type {ty}"));
        if let Some(scope) = scope {
            f.params.set("scope", ParamValue::Query(scope));
        }
        for (k, v) in params {
            f.params.set(k, v.clone());
        }
        let id = f.id;
        self.ps.features.push(f);
        id
    }
    fn set(&mut self, id: FeatureId, k: &str, v: ParamValue) {
        self.ps.feature_mut(id).unwrap().params.set(k, v);
    }
    fn sketch(&mut self, plane: Reference, sk: noshape_sketch::Sketch) -> FeatureId {
        self.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))])
    }
    /// Region keys of a sketch, largest first.
    fn regions(&mut self, sketch: FeatureId) -> Vec<Reference> {
        let r = self.regen();
        let s = r.display.sketches.iter().find(|s| s.feature == sketch).expect("sketch displayed");
        let mut regs: Vec<_> = s.regions.iter().collect();
        regs.sort_by(|a, b| b.area.partial_cmp(&a.area).unwrap());
        regs.iter().map(|x| Reference::SketchRegion { sketch, key: x.key.clone() }).collect()
    }
    fn extrude(&mut self, region: Reference, depth: &str, op: &str) -> FeatureId {
        // Add / Remove merge with what they touch ("Merge with all").
        self.add("extrude", &[("entities", q(vec![region])), ("depth", e(depth)), ("operationType", en(op)), ("defaultScope", ParamValue::Bool(op != "NEW"))])
    }
    /// Block [x0,x1]x[y0,y1]x[0,h] on the Top plane.
    fn block(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, h: &str) -> (FeatureId, FeatureId) {
        let s = self.sketch(Reference::Plane(DatumPlane::Top), rect(x0, y0, x1, y1));
        let r = self.regions(s)[0].clone();
        let x = self.extrude(r, h, "NEW");
        (s, x)
    }
    fn ok(&mut self) -> RegenResult {
        let r = self.regen();
        for (i, s) in r.display.features.iter().enumerate() {
            // An info (a blue bubble, e.g. a Hole's "Parameters have been
            // overridden.") is still a successful regeneration.
            assert!(matches!(s.status, FeatureStatus::Ok | FeatureStatus::Info), "feature {i} ({}) {:?}: {:?}", self.ps.features[i].type_id, s.status, s.message);
        }
        r
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> noshape_sketch::Sketch {
    let mut sk = noshape_sketch::Sketch::new();
    let p = [DVec2::new(x0, y0), DVec2::new(x1, y0), DVec2::new(x1, y1), DVec2::new(x0, y1)];
    let pts: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
    for i in 0..4 {
        sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
    }
    sk
}

fn circle(c: DVec2, r: f64) -> noshape_sketch::Sketch {
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(c, r);
    sk
}

fn total_volume(ctx: &Context) -> f64 {
    ctx.bodies.iter().filter_map(|b| b.shape.volume().ok()).sum()
}

fn solids(ctx: &Context) -> Vec<&Arc<Body>> {
    ctx.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect()
}

fn near(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-12)
}

/// Face of a body whose outward plane normal is `n` (first match).
fn face_with_normal(b: &Body, n: DVec3) -> Reference {
    for (i, f) in b.shape.faces().iter().enumerate() {
        if let Ok(Some(pl)) = f.face_plane()
            && pl.unit_normal().dot(n) > 0.999
        {
            return Reference::Face((*b.faces[i]).clone());
        }
    }
    panic!("no face with normal {n:?}");
}

/// Edge of a body nearest to a point.
fn edge_near(b: &Body, p: DVec3) -> Reference {
    let (i, _) = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let (a, c) = e.endpoints().unwrap();
            (i, ((a + c) * 0.5).distance(p))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    Reference::Edge((*b.edges[i]).clone())
}

fn body_ref(id: &BodyId) -> Reference {
    Reference::Body(id.clone())
}

/// A sketch on a face of a part a Transform moved within the face's plane is in the frame of the face where it is: its
/// origin the world origin's projection there, not moved 50 mm up with the part (live asm-rack-pinion's Sketch 4 on
/// the SpurGear's face Transform 1 turned about its normal). A move that tilts the face takes the face's frame from
/// before with it (live c2-sm-hem-plus's Sketch 3, the parity model).
#[test]
fn a_sketch_on_a_parts_face_moved_in_its_plane_keeps_the_faces_frame() {
    for legacy in [false, true] {
        let mut t = T::new();
        t.ps.legacy_moved_face_frames = legacy;
        t.block(0.0, 0.0, 0.02, 0.01, "10 mm");
        let r = t.ok();
        let part = solids(&r.context)[0].id.clone();
        t.add("transform", &[("entities", q(vec![body_ref(&part)])), ("transformType", en("TRANSLATION_3D")), ("dz", e("50 mm"))]);
        let r = t.ok();
        let front = face_with_normal(solids(&r.context)[0], DVec3::NEG_Y);
        let sketch = t.sketch(front, circle(DVec2::ZERO, 0.002));
        let r = t.ok();
        let frame = r.context.sketch(sketch).expect("sketch").frame;
        let want = DVec3::ZERO;
        assert!(frame.origin.distance(want) < 1e-9, "legacy {legacy}: origin {:?}", frame.origin);
    }
}

// ------------------------------------------------------------------ solid

#[test]
fn sweep_circle_along_line() {
    let mut t = T::new();
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), circle(DVec2::ZERO, 0.005));
    let mut path = noshape_sketch::Sketch::new();
    let l = path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.1));
    let path_id = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let r = t.regions(prof)[0].clone();
    t.add("sweep", &[("profiles", q(vec![r])), ("path", q(vec![Reference::SketchEntity { sketch: path_id, entity: l.0 }]))]);
    let res = t.ok();
    let v = total_volume(&res.context);
    assert!(near(v, PI * 0.005f64.powi(2) * 0.1, 1e-3), "sweep volume {v}");
    assert_eq!(res.context.bodies[0].faces.len(), 3);
}

/// A path leaving the profile along the profile's own plane sweeps it into itself: live refuses it (sw93-path-apart: the
/// front face along the top back edge, SWEEP_SELF_INT, no part).
#[test]
fn a_sweep_along_the_profiles_own_plane_intersects_itself() {
    let mut t = T::new();
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), rect(0.0, 0.0, 0.04, 0.01));
    let mut path = noshape_sketch::Sketch::new();
    let l = path.add_line(DVec2::new(0.0, 0.03), DVec2::new(0.04, 0.03));
    let path_id = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let r = t.regions(prof)[0].clone();
    t.add("sweep", &[("profiles", q(vec![r])), ("path", q(vec![Reference::SketchEntity { sketch: path_id, entity: l.0 }]))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Result of sweep intersects itself, adjust path or profile selections.")));
}

/// Live's sw93-twist-flip: a twisted sweep Added about the block's own edge: live's union is non-manifold and the part
/// stays as it was (OCCT's union comes out empty).
#[test]
fn a_twisted_sweep_about_the_parts_edge_is_non_manifold() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), rect(0.0, 0.0, 0.04, 0.01));
    let mut path = noshape_sketch::Sketch::new();
    let l = path.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.03));
    let path_id = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let r = t.regions(prof)[0].clone();
    t.add("sweep", &[("profiles", q(vec![r])), ("path", q(vec![Reference::SketchEntity { sketch: path_id, entity: l.0 }])), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("hasTwist", ParamValue::Bool(true)), ("turns", e("1"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error, "{:?}", st.message);
    assert_eq!(st.message.as_deref(), Some("Boolean operation would result in non-manifold body."));
    assert_eq!(res.context.bodies.len(), 1);
    assert!((total_volume(&res.context) * 1e9 - 12000.0).abs() < 1e-6);
}

/// Live's sw93-twist-flip as clicked: the block's front face along its top right edge, the path flipped, Twist on: the
/// union is non-manifold and the part stays as it was (OCCT's union was the block alone, the tool dropped).
#[test]
fn a_twisted_sweep_along_the_parts_flipped_edge_is_non_manifold() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let res = t.regen();
    let b = &res.context.bodies[0];
    let (face, edge) = (face_with_normal(b, DVec3::NEG_Y), edge_near(b, DVec3::new(0.04, 0.015, 0.01)));
    t.add("sweep", &[("profiles", q(vec![face])), ("path", q(vec![edge])), ("pathOppositeDirection", ParamValue::Bool(true)), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("hasTwist", ParamValue::Bool(true)), ("turns", e("1"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Boolean operation would result in non-manifold body.")));
    assert_eq!(res.context.bodies.len(), 1);
    assert!((total_volume(&res.context) * 1e9 - 12000.0).abs() < 1e-6);
}

/// Two touching regions picked together sweep as one, its side faces where they met one face where they lie on one
/// plane, as live (c2-genesis-trunk-hanger's Sweep 1: 73 faces, were 100): a 20 x 10 rectangle halved by a line, both
/// halves swept 100 mm, one box of 6 faces.
#[test]
fn sweep_of_touching_regions_is_one_body_with_merged_sides() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let c = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.0), DVec2::new(0.02, 0.01), DVec2::new(0.0, 0.01)];
    for i in 0..4 {
        sk.add_line(c[i], c[(i + 1) % 4]);
    }
    sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.01, 0.01));
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let mut path = noshape_sketch::Sketch::new();
    let l = path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.1));
    let path_id = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let regions = t.regions(prof);
    assert_eq!(regions.len(), 2, "the two halves");
    t.add("sweep", &[("profiles", q(regions)), ("path", q(vec![Reference::SketchEntity { sketch: path_id, entity: l.0 }]))]);
    let res = t.ok();
    let v = total_volume(&res.context);
    assert!(near(v, 0.02 * 0.01 * 0.1, 1e-6), "sweep volume {v}");
    assert_eq!(res.context.bodies.len(), 1);
    assert_eq!(res.context.bodies[0].faces.len(), 6);
}

/// A loft to a sketch point, Tangent to profile at that end, takes the point's sketch plane and arrives in it: a dome
/// (live c2-loft-paths-guides Loft 1: a Ø101.6 circle to a point 101.6 mm above it, 12.7 mm off its axis, magnitude 1:
/// 370677.72 mm³ within live's own mass-property band of ±3875.5 mm³ on the part; ThruSections' cone 274566, a
/// quadratic column 411851).
#[test]
fn a_loft_to_a_sketch_point_tangent_to_its_plane() {
    let mut t = T::new();
    let mut base = noshape_sketch::Sketch::new();
    base.add_circle(DVec2::ZERO, 0.0508);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), base);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("101.6 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let id = sk.add_point(DVec2::new(0.0, 0.0127));
    let tip = Reference::SketchEntity { sketch: t.sketch(Reference::FeaturePlane(pl), sk), entity: id.0 };
    let r1 = t.regions(s1)[0].clone();
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(tip)])), ("endCondition", en("TANGENT_TO_PROFILE")), ("endMagnitude", e("1"))]);
    let res = t.ok();
    let v = total_volume(&res.context) * 1e9;
    assert!((v - 370677.72).abs() < 3875.5, "loft volume {v} mm³");
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, 0.1016, 1e-7), "{bb:?}");
}

/// The same dome from a part's face, added to the part (live c2-loft-paths-guides Loft 1 from Extrude 1's top face):
/// its side face stays valid (a reversed face's seam got its two pcurves swapped: "unorientable", the cone's 274568
/// mm³), and its apex is a vertex.
#[test]
fn a_loft_from_a_parts_face_to_a_point_tangent_to_its_plane() {
    let mut t = T::new();
    let mut base = noshape_sketch::Sketch::new();
    base.add_circle(DVec2::ZERO, 0.0508);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Front), base);
    let r1 = t.regions(s1)[0].clone();
    t.add("extrude", &[("entities", q(vec![r1])), ("depth", e("20 in")), ("symmetric", ParamValue::Bool(true))]);
    let res = t.ok();
    let b = &res.context.bodies[0];
    let top = b.shape.faces().iter().position(|f| f.is_planar() && f.centroid().is_ok_and(|c| c.y > 0.25)).expect("the top face");
    let top = Reference::Face((*b.faces[top]).clone());
    let pl = t.add("cPlane", &[("entities", q(vec![top.clone()])), ("cplaneType", en("OFFSET")), ("offset", e("4 in"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let id = sk.add_point(DVec2::new(0.0, -0.0127));
    let tip = Reference::SketchEntity { sketch: t.sketch(Reference::FeaturePlane(pl), sk), entity: id.0 };
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(top), item(tip)])), ("endCondition", en("TANGENT_TO_PROFILE")), ("endMagnitude", e("1")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let res = t.ok();
    let cylinder = std::f64::consts::PI * 50.8 * 50.8 * 508.0;
    let v = total_volume(&res.context) * 1e9 - cylinder;
    assert!((v - 370677.72).abs() < 3875.5, "loft volume {v} mm³");
    let shown = res.context.bodies[0].shape.shown_topology().unwrap();
    let count = |f: &[bool]| f.iter().filter(|s| **s).count();
    assert_eq!((res.context.bodies[0].faces.len(), count(&shown.edges), count(&shown.vertices)), (3, 2, 1), "live 3/2/1: the dome's apex is a vertex");
}

/// The loft-guides start lofted with its two guide lines on Front (live batch 568, es233-loft3): they lie on the cone
/// between the r 30 and r 20 circles, so the loft is that cone (r 30, 9.46°, 9554.78 mm²), 3 faces, and offers Section
/// view.
#[test]
fn a_loft_of_coaxial_circles_guided_along_its_cone_is_a_cone() {
    let mut t = T::new();
    let circle = |t: &mut T, plane: Reference, r: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, r);
        let s = t.sketch(plane, sk);
        t.regions(s)[0].clone()
    };
    let r1 = circle(&mut t, Reference::Plane(DatumPlane::Top), 0.03);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("60 mm"))]);
    let r2 = circle(&mut t, Reference::FeaturePlane(pl), 0.02);
    let mut sk = noshape_sketch::Sketch::new();
    let lines = [sk.add_line(DVec2::new(0.03, 0.0), DVec2::new(0.02, 0.06)), sk.add_line(DVec2::new(-0.03, 0.0), DVec2::new(-0.02, 0.06))];
    let s3 = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let item = |key: &str, r: Reference| {
        let mut v = ParamValues::default();
        v.set(key, q(vec![r]));
        v
    };
    let guides = lines.iter().map(|l| item("guideEntities", Reference::SketchEntity { sketch: s3, entity: l.0 })).collect();
    let profiles = vec![item("sheetProfileEntities", r1), item("sheetProfileEntities", r2)];
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(profiles)), ("addGuides", b(true)), ("guidesArray", ParamValue::Array(guides))]);
    let res = t.ok();
    let body = &res.context.bodies[0];
    assert_eq!(body.faces.len(), 3);
    let side = body.shape.faces().into_iter().find(|f| !f.is_planar()).unwrap();
    assert!(matches!(side.face_surface(), Ok(noshape_kernel::Surface::Cone { .. })), "{:?}", side.face_surface());
    let area = side.area().unwrap() * 1e6;
    assert!((area - 9554.78).abs() < 0.01, "{area}");
}

#[test]
fn loft_between_squares() {
    let mut t = T::new();
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
    let s2 = t.sketch(Reference::FeaturePlane(pl), rect(-0.005, -0.005, 0.005, 0.005));
    let r1 = t.regions(s1)[0].clone();
    let r2 = t.regions(s2)[0].clone();
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let point = |t: &mut T, plane: Reference, p: DVec2| {
        let mut sk = noshape_sketch::Sketch::new();
        let id = sk.add_point(p);
        Reference::SketchEntity { sketch: t.sketch(plane, sk), entity: id.0 }
    };
    let bottom = point(&mut t, Reference::Plane(DatumPlane::Top), DVec2::new(-0.01, -0.01));
    let top = point(&mut t, Reference::FeaturePlane(pl), DVec2::new(-0.005, -0.005));
    // Opposite corners, and the top square's corners a quarter turn on.
    let bottom2 = point(&mut t, Reference::Plane(DatumPlane::Top), DVec2::new(0.01, 0.01));
    let top2 = point(&mut t, Reference::FeaturePlane(pl), DVec2::new(0.005, 0.005));
    let top_turned = point(&mut t, Reference::FeaturePlane(pl), DVec2::new(0.005, -0.005));
    let top2_turned = point(&mut t, Reference::FeaturePlane(pl), DVec2::new(-0.005, 0.005));
    let loft = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)]))]);
    let res = t.ok();
    let v = total_volume(&res.context);
    let expect = 0.03 / 3.0 * (4e-4 + 1e-4 + 2e-4);
    assert!(near(v, expect, 1e-3), "loft volume {v} vs {expect}");
    assert_eq!(res.context.bodies[0].faces.len(), 6);
    // loft.fs LOFT_CONNECTION_MATCHING: a connection needs a point on each
    // profile.
    let connections = |rows: Vec<Vec<Reference>>| {
        ParamValue::Array(
            rows.into_iter()
                .map(|refs| {
                    let mut v = ParamValues::default();
                    v.set("connectionEntities", q(refs));
                    v
                })
                .collect(),
        )
    };
    let connection = |refs: Vec<Reference>| connections(vec![refs]);
    t.set(loft, "matchConnections", b(true));
    t.set(loft, "connections", connection(vec![bottom.clone()]));
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Select a point on each profile to define a connection.")));
    t.set(loft, "connections", connection(vec![bottom.clone(), top.clone()]));
    let v = total_volume(&t.ok().context);
    assert!(near(v, expect, 1e-3), "loft volume {v} vs {expect}");
    // Two connections: corner to corner as before, or a quarter turn.
    t.set(loft, "connections", connections(vec![vec![bottom.clone(), top], vec![bottom2.clone(), top2]]));
    let res = t.ok();
    assert!(near(total_volume(&res.context), expect, 1e-3));
    assert_eq!(res.context.bodies[0].faces.len(), 6);
    t.set(loft, "connections", connections(vec![vec![bottom, top_turned], vec![bottom2, top2_turned]]));
    let res = t.ok();
    let body = &res.context.bodies[0];
    let (a, z) = (DVec3::new(-0.01, -0.01, 0.0), DVec3::new(0.005, -0.005, 0.03));
    let seam = body.shape.edges().iter().any(|e| e.endpoints().is_ok_and(|(p, q)| (p.distance(a) < 1e-9 && q.distance(z) < 1e-9) || (p.distance(z) < 1e-9 && q.distance(a) < 1e-9)));
    assert!(seam, "a side edge runs from the bottom corner to the turned top corner");
    assert!(total_volume(&res.context) < expect, "a twisted loft is thinner in the middle");
}

/// std's opLoft takes curved faces as profiles (GearLab's bevel gear lofts its teeth through filled 3D outlines): two
/// cylinder patches (R 20, ±30°, 10 high), one 15 mm along x of the other, loft to their sheared prism, 20 × 10 × 15.
#[test]
fn a_loft_through_two_curved_faces() {
    let mut t = T::new();
    let mut faces = Vec::new();
    for dx in [0.0, 0.015] {
        let (r, a) = (0.02, 30f64.to_radians());
        let c = DVec2::new(dx, 0.0);
        let mut sk = noshape_sketch::Sketch::new();
        let arc = sk.add_arc(c, c + DVec2::new(a.cos(), -a.sin()) * r, c + DVec2::new(a.cos(), a.sin()) * r);
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: arc.0 }])), ("depth", e("10 mm"))]);
        let res = t.ok();
        let body = res.context.bodies.last().unwrap();
        assert!(body.shape.faces()[0].face_plane().unwrap().is_none(), "a cylinder patch");
        faces.push(Reference::Face((*body.faces[0]).clone()));
    }
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(faces.into_iter().map(item).collect()))]);
    let res = t.ok();
    let solid = res.context.bodies.iter().find(|b| b.shape.volume().is_ok_and(|v| v > 0.0)).expect("a solid loft");
    let v = solid.shape.volume().unwrap() * 1e9;
    assert!(near(v, 3000.0, 1e-4), "volume {v} mm³");
    assert_eq!(solid.shape.faces().len(), 6);
}

/// A surface Extrude makes one surface per chain of curves meeting end to end, as live (c2-surf-intro-simple's
/// Extrude 1): a rectangle's 4 sides one 4-face tube, an arc apart from it one face of its own.
#[test]
fn a_surface_extrude_makes_one_surface_per_chain_of_curves() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let c = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.0), DVec2::new(0.02, 0.01), DVec2::new(0.0, 0.01)];
    let mut picks: Vec<u32> = (0..4).map(|i| sk.add_line(c[i], c[(i + 1) % 4]).0).collect();
    picks.push(sk.add_arc(DVec2::new(0.05, 0.0), DVec2::new(0.06, 0.0), DVec2::new(0.04, 0.0)).0);
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let refs = picks.into_iter().map(|entity| Reference::SketchEntity { sketch: s, entity }).collect();
    t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(refs)), ("depth", e("10 mm"))]);
    let res = t.ok();
    let mut faces: Vec<usize> = res.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Surface).map(|b| b.shape.faces().len()).collect();
    faces.sort();
    assert_eq!(faces, vec![1, 4], "a surface for the arc and one for the rectangle");
}

/// A surface Extrude in two directions runs its side edges from the second end to the first, as live's
/// (c2-surf-intro-boundary's Tail fin surface: its side edge J1F goes from x -33.94 to +33.94, and 3D fit spline 1
/// leaves along it): a 20 mm line on Top, 10 mm up and 5 mm down, its side edges run up from z -5 to z 10.
#[test]
fn a_two_direction_surface_extrude_runs_its_side_edges_from_the_second_end() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let line = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.0));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("extrude", &[
        ("bodyType", en("SURFACE")),
        ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: line.0 }])),
        ("depth", e("10 mm")),
        ("hasSecondDirection", ParamValue::Bool(true)),
        ("secondDirectionBound", en("BLIND")),
        ("secondDirectionDepth", e("5 mm")),
        ("secondDirectionOppositeDirection", ParamValue::Bool(true)),
    ]);
    let res = t.ok();
    let body = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Surface).expect("a surface");
    let mut sides = 0;
    for edge in body.shape.edges() {
        let i = edge.edge_info().unwrap();
        let (a, b) = if edge.orientation() == noshape_kernel::Orientation::Reversed { (i.end, i.start) } else { (i.start, i.end) };
        if (a.z - b.z).abs() < 1e-9 {
            continue;
        }
        sides += 1;
        assert!((a.z + 0.005).abs() < 1e-9 && (b.z - 0.01).abs() < 1e-9, "side edge from z {} to z {}", a.z, b.z);
    }
    assert_eq!(sides, 2);
}

/// Live ev1212-bool-union-then-chamfer-undo-redo s136: after a Boolean union of two overlapping blocks, an edge the
/// union made (Extrude 2's side across Extrude 1's top) is "Edge of Boolean 1", not Extrude 2's: the Boolean records
/// the edges between faces of the two parts that lie on none of their edges, and no edge either part had already
/// (the coplanar bottoms merge: their outline stays each block's).
#[test]
fn a_unions_new_edges_are_the_booleans() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.03, 0.02, "10 mm");
    let (_, b) = t.block(0.02, 0.01, 0.04, 0.03, "20 mm");
    let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![body_ref(&BodyId { feature: a, index: 0 }), body_ref(&BodyId { feature: b, index: 0 })]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1, "one part");
    let body = &res.context.bodies[0];
    let made: Vec<_> = res.context.edge_owners.iter().filter(|(_, f)| *f == u).map(|(r, _)| r.clone()).collect();
    let shapes = body.shape.edges();
    let mut mids = Vec::new();
    for (name, e) in body.edges.iter().zip(&shapes) {
        let info = e.edge_info().unwrap();
        let m = e.point_at(0.5 * (info.first_param + info.last_param)).unwrap() * 1e3;
        if made.contains(&Reference::Edge((**name).clone())) {
            mids.push((m.x.round() as i64, m.y.round() as i64, m.z.round() as i64));
        }
    }
    mids.sort();
    // Extrude 2's sides across Extrude 1's top (z 10), and where the blocks' sides meet below it.
    assert_eq!(mids, vec![(20, 15, 10), (20, 20, 5), (25, 10, 10), (30, 10, 5)], "the union's edges");
    assert_eq!(made.len(), res.context.edge_owners.len(), "only Boolean 1's");
}

/// A union edge that is only part of a long edge a part had (Extrude 2's 40 mm top edge, of which x 30-60 mm stays,
/// its midpoint at x 45, not the old edge's 40) is no edge the union made: the old-edge check measures each new edge
/// only against the old edges whose boxes hold its midpoint, and a point on an old edge is always in that edge's box.
/// Every edge of the union is checked against the full answer (the distance to all of the parts' edges).
#[test]
fn a_unions_edge_on_part_of_a_long_old_edge_is_not_the_booleans() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.03, 0.02, "10 mm");
    let (_, b) = t.block(0.02, 0.005, 0.06, 0.015, "10 mm");
    let before = t.ok();
    let old = noshape_kernel::Shape::compound(&before.context.bodies.iter().flat_map(|b| b.shape.edges()).collect::<Vec<_>>());
    let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![body_ref(&BodyId { feature: a, index: 0 }), body_ref(&BodyId { feature: b, index: 0 })]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1, "one part");
    let body = &res.context.bodies[0];
    let made: Vec<_> = res.context.edge_owners.iter().filter(|(_, f)| *f == u).map(|(r, _)| r.clone()).collect();
    let mut partial = 0;
    for (name, e) in body.edges.iter().zip(&body.shape.edges()) {
        let info = e.edge_info().unwrap();
        let m = e.point_at(0.5 * (info.first_param + info.last_param)).unwrap();
        let on_old = noshape_kernel::distance(&old, &noshape_kernel::make_vertex(m).unwrap()).unwrap().distance < 1e-7;
        let is_made = made.contains(&Reference::Edge((**name).clone()));
        assert!(!(on_old && is_made), "an edge on an old edge is the union's: mid {:?} mm", m * 1e3);
        let mm = m * 1e3;
        if (mm.x - 45.0).abs() < 1e-6 && (mm.z - 10.0).abs() < 1e-6 && ((mm.y - 5.0).abs() < 1e-6 || (mm.y - 15.0).abs() < 1e-6) {
            assert!(on_old && !is_made, "Extrude 2's top edge past Extrude 1 (mid {mm:?} mm) stays Extrude 2's");
            partial += 1;
        }
    }
    assert_eq!(partial, 2, "both of Extrude 2's long top edges keep a part past Extrude 1");
}

/// std boolean.fs: a Union of surfaces makes a solid where they close (makeSolid; live c2-surf-workshop-knifehandle's
/// Boolean 1): two hemispheres revolved apart are one solid sphere.
#[test]
fn a_union_of_surfaces_that_close_is_a_solid() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let axis = sk.add_line(DVec2::new(0.0, -0.02), DVec2::new(0.0, 0.02));
    let top = sk.add_arc(DVec2::ZERO, DVec2::new(0.01, 0.0), DVec2::new(0.0, 0.01));
    let bottom = sk.add_arc(DVec2::ZERO, DVec2::new(0.0, -0.01), DVec2::new(0.01, 0.0));
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let ent = |entity| Reference::SketchEntity { sketch: s, entity };
    let halves: Vec<FeatureId> = [top, bottom]
        .into_iter()
        .map(|arc| t.add("revolve", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![ent(arc.0)])), ("axis", q(vec![ent(axis.0)])), ("revolveType", en("FULL"))]))
        .collect();
    t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(halves.iter().map(|&f| body_ref(&BodyId { feature: f, index: 0 })).collect()))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1, "one part");
    let b = &res.context.bodies[0];
    assert_eq!(b.kind, noshape_model::display::BodyKind::Solid);
    let v = 4.0 / 3.0 * std::f64::consts::PI * 1e-6;
    assert!((b.shape.volume().unwrap() - v).abs() < 1e-6 * v, "{} vs {v}", b.shape.volume().unwrap());
}

/// std Loft (loft.fs): a connection on edges sits at each edge's connectionEdgeParameters (std's editing logic puts a
/// new pick at 0.5, its connection manipulator "connection,edge" moves it along the edge's tangent), and, as live
/// 1810, adds no vertex, edge or face: between parallel edges the side face stays a plane (the frustum, 7000 mm³, 6
/// faces, 12 edges), one connection isn't snapped to a vertex, and the bottom front edge to the top right edge turns
/// the loft (5000 mm³).
#[test]
fn loft_connections_take_each_edges_parameter_as_std() {
    let mut t = T::new();
    let square = |h: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        let p: Vec<_> = [DVec2::new(-h, -h), DVec2::new(h, -h), DVec2::new(h, h), DVec2::new(-h, h)].iter().map(|q| sk.add_point(*q)).collect();
        let lines: Vec<_> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
        (sk, lines)
    };
    let (s1, l1) = square(0.01);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), s1);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
    let (s2, l2) = square(0.005);
    let s2 = t.sketch(Reference::FeaturePlane(pl), s2);
    let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let loft = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)]))]);
    let before = t.ps.features.iter().position(|f| f.id == loft).unwrap();
    let old = t.ps.features[before].params.clone();
    let mut new = old.clone();
    // Two connections: the front edges and the back ones.
    let conn = |i: usize| {
        let mut c = ParamValues::default();
        c.set("connectionEntities", q(vec![Reference::SketchEntity { sketch: s1, entity: l1[i].0 }, Reference::SketchEntity { sketch: s2, entity: l2[i].0 }]));
        c
    };
    new.set("matchConnections", b(true));
    new.set("connections", ParamValue::Array(vec![conn(0), conn(2)]));
    // std's editing logic: the edges in step with their parameters, each at 0.5.
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(before), ..Default::default() }).context;
    let f = t.ps.features[before].clone();
    let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "loft", f.id, &f.name, &t.units, &old, &new, &["connections".to_string()], false).expect("std's editing logic ran");
    for (k, v) in changed.0 {
        new.set(&k, v);
    }
    let c = &new.array("connections")[0];
    assert_eq!(c.get("connectionEdgeParameters"), Some(&ParamValue::Text("fs:[0.5,0.5]".into())), "{c:?}");
    assert_eq!(c.query("connectionEdgeQueries").len(), 2);
    t.ps.feature_mut(loft).unwrap().params = new.clone();
    let res = t.ok();
    let seam = |res: &RegenResult, a: DVec3, z: DVec3| {
        res.context.bodies[0].shape.edges().iter().any(|e| e.endpoints().is_ok_and(|(p, q)| (p.distance(a) < 1e-7 && q.distance(z) < 1e-7) || (p.distance(z) < 1e-7 && q.distance(a) < 1e-7)))
    };
    // Live 1810: a connection adds no vertex, edge or face: the frustum, 6 faces, 12 edges, 7000 mm³.
    let n = (res.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), res.context.bodies[0].shape.edges().len(), total_volume(&res.context) * 1e9);
    assert!(n.0 == 6 && n.1 == 12 && (n.2 - 7000.0).abs() < 1e-6 && !seam(&res, DVec3::new(0.0, -0.01, 0.0), DVec3::new(0.0, -0.005, 0.03)), "{n:?}");
    // The bottom edge's manipulator dragged 5 mm along it: std's change function moves its parameter to 0.75.
    let m = &res.display.features.iter().find(|s| s.id == loft).unwrap().manipulators;
    use noshape_model::display::FeatureManipulator as M;
    let Some((key, M::Linear { base, direction, .. })) = m.first() else { panic!("{m:?}") };
    assert_eq!((key.as_str(), m.len()), ("0,0", 4), "{m:?}");
    assert!((*base - DVec3::new(0.0, -0.01, 0.0)).length() < 1e-9 && direction.x.abs() > 0.999, "{m:?}");
    let at = *base + *direction * 0.005;
    let mut moved = m[0].1.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = 0.005;
    }
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*ctx).clone(), "loft", f.id, &f.name, &t.units, &new, key, &moved).expect("std's change function ran");
    for (k, v) in changed.0 {
        new.set(&k, v);
    }
    assert_eq!(new.array("connections")[0].get("connectionEdgeParameters"), Some(&ParamValue::Text("fs:[0.75,0.5]".into())));
    t.ps.feature_mut(loft).unwrap().params = new;
    let res = t.ok();
    let shape = |res: &RegenResult| (res.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), res.context.bodies[0].shape.edges().len(), total_volume(&res.context) * 1e9);
    let (f, e, v) = shape(&res);
    assert!(f == 6 && e == 12 && (v - 7000.0).abs() < 1e-6 && !seam(&res, at, DVec3::new(0.0, -0.005, 0.03)), "{f} faces, {e} edges, {v} mm³");
    // One connection (live 1810 (a)): [0.75, 0.5] on the front edges, the plain frustum; the bottom front edge to the
    // top right edge, a quarter turn: 5000 mm³.
    for (top_edge, ts, want) in [(0, "fs:[0.75,0.5]", 7000.0), (1, "fs:[0.5,0.5]", 5000.0)] {
        let mut p = t.ps.feature_mut(loft).unwrap().params.clone();
        let mut c = ParamValues::default();
        let refs = vec![Reference::SketchEntity { sketch: s1, entity: l1[0].0 }, Reference::SketchEntity { sketch: s2, entity: l2[top_edge].0 }];
        c.set("connectionEntities", q(refs.clone()));
        c.set("connectionEdgeQueries", q(refs));
        c.set("connectionEdgeParameters", ParamValue::Text(ts.into()));
        p.set("connections", ParamValue::Array(vec![c]));
        t.ps.feature_mut(loft).unwrap().params = p;
        let (f, e, v) = shape(&t.ok());
        assert!(f == 6 && e == 12 && (v - want).abs() < 1e-6, "one connection to top edge {top_edge}: {f} faces, {e} edges, {v} mm³ (live {want})");
    }
}

/// Live 2378: a Loft made before FeatureScript V414 takes its start step per pole column as (0.9 (c·n)² + 0.1 |c|²) /
/// |c| (c2-impeller-loft's Loft Gehäuse: 257,007 mm³ through V413, 263,071 from V414); its asVersion says which. A
/// circle lofted to a circle on a perpendicular plane (live 2276 (G)) shows it: V413's differs, V414's is today's.
#[test]
fn a_loft_takes_its_start_rule_from_its_version() {
    let run = |version: &str| -> f64 {
        let mut t = T::new();
        let s1 = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.01));
        let s2 = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(0.0, 0.015), 0.01));
        let item = |r: Reference| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(vec![r]));
            v
        };
        let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
        t.add(
            "loft",
            &[
                ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
                ("startCondition", en("NORMAL_TO_PROFILE")),
                ("startMagnitude", e("1")),
                ("asVersion", ParamValue::Text(version.into())),
            ],
        );
        total_volume(&t.ok().context) * 1e9
    };
    let (today, v414, v413) = (run(""), run("V414_ASYMMETRIC_CHAMFER_MIRROR_BUG"), run("V413_SOMETHING"));
    assert!((v414 - today).abs() < 1e-9 * today, "V414 {v414} vs today {today}");
    assert!((v413 - today).abs() > 1e-3 * today, "V413 {v413} vs today {today}");
}

/// Live "psb (10-24) loft end derivative" and its follow-up: two-profile
/// lofts from □20 on Top with end conditions (Normal: 3·ΔCP1 = m·(0.9 h +
/// 0.1 chord) at each corner column, blended along each face).
#[test]
fn loft_end_conditions_as_live() {
    enum Top {
        Square(f64, f64),
        Circle,
    }
    let run = |top: Top, h: &str, start: (&str, &str), end: (&str, &str)| -> f64 {
        let mut t = T::new();
        let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(h))]);
        let top = match top {
            Top::Circle => {
                let mut sk = noshape_sketch::Sketch::new();
                sk.add_circle(DVec2::ZERO, 0.008);
                sk
            }
            Top::Square(x0, half) => rect(x0 - half, -half, x0 + half, half),
        };
        let s2 = t.sketch(Reference::FeaturePlane(pl), top);
        let item = |r: Reference| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(vec![r]));
            v
        };
        let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
        t.add(
            "loft",
            &[
                ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
                ("startCondition", en(start.0)),
                ("startMagnitude", e(start.1)),
                ("endCondition", en(end.0)),
                ("endMagnitude", e(end.1)),
            ],
        );
        total_volume(&t.ok().context) * 1e9
    };
    let free = ("DEFAULT", "1");
    let normal = ("NORMAL_TO_PROFILE", "1");
    let bad = std::cell::RefCell::new(Vec::new());
    let check = |got: f64, want: f64, tol: f64| {
        if (got - want).abs() >= tol {
            bad.borrow_mut().push(format!("{got} vs live {want}"));
        }
    };
    // Live's interior columns carry a small bump past the corner rule
    // (1.5e-5 of the volume): squares within 0.2 mm³, circles within 1.
    check(run(Top::Square(0.0, 0.005), "20 mm", normal, free), 5476.391496416564, 0.2);
    check(run(Top::Square(0.004, 0.005), "20 mm", normal, free), 5479.304562064179, 0.2);
    check(run(Top::Square(0.0, 0.005), "40 mm", normal, free), 10945.311932775581, 0.2);
    // Tangent to profile: the corners follow live; its interior columns
    // differ, within 0.7 %. Live "psb (10-24 h)": the side faces are 3-span
    // cubics in u whose start derivative leans toward the corner diagonals
    // and shortens mid-edge (inward part 1.5703 vs the chord's 5/3), which
    // is no per-column, energy-minimising or corner-blend rule tried.
    check(run(Top::Square(0.0, 0.005), "20 mm", ("TANGENT_TO_PROFILE", "1"), free), 3926.4566141311925, 30.0);
    check(run(Top::Circle, "20 mm", ("NORMAL_TO_PROFILE", "0.5"), free), 6184.16161905679, 1.0);
    check(run(Top::Circle, "20 mm", ("NORMAL_TO_PROFILE", "3"), free), 7468.467388370618, 1.0);
    check(run(Top::Circle, "20 mm", normal, normal), 5946.864721235933, 1.0);
    // Normal at the circle: its step per pole column, as live 2318's impeller face (each row to 1e-3 mm), 1.1 mm³
    // over this volume (2e-4).
    check(run(Top::Circle, "20 mm", free, normal), 5441.702609683057, 1.5);
    check(run(Top::Circle, "20 mm", ("TANGENT_TO_PROFILE", "2"), free), 4925.191602878886, 30.0);
    assert!(bad.borrow().is_empty(), "{:?}", bad.borrow());
}

/// Live core loft-t2p-1210 (c2-cov2-transform...draft-loft's "Loft tangent to profile normal direction"): □20 on Top to
/// a circle R8 30 mm up, Tangent to profile at the square, Normal direction (Top) at the circle, and each end Free in
/// turn: a side face per square edge (6/12/8) whatever the ends, though the sides meet tangent at the square's corners
/// at both ends. (Live's sides have one double interior v knot ours don't yet: volumes within 1 %.)
#[test]
fn loft_square_tangent_to_profile_to_circle_keeps_a_side_per_edge_as_live() {
    let run = |start: &str, end: &str| -> (usize, usize, f64) {
        let mut t = T::new();
        let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, 0.008);
        let s2 = t.sketch(Reference::FeaturePlane(pl), sk);
        let item = |r: Reference| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(vec![r]));
            v
        };
        let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
        t.add(
            "loft",
            &[
                ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
                ("startCondition", en(start)),
                ("startMagnitude", e("1")),
                ("endCondition", en(end)),
                ("endMagnitude", e("1")),
                ("endDirection", q(vec![Reference::Plane(DatumPlane::Top)])),
            ],
        );
        let res = t.ok();
        let shape = &res.context.bodies[0].shape;
        (shape.count(noshape_kernel::ShapeType::Face), shape.edges().len(), total_volume(&res.context) * 1e9)
    };
    for (start, end, live) in [("TANGENT_TO_PROFILE", "NORMAL_DIRECTION", 8878.2043), ("TANGENT_TO_PROFILE", "DEFAULT", 8123.8296), ("DEFAULT", "NORMAL_DIRECTION", 9671.0894)] {
        let (faces, edges, volume) = run(start, end);
        assert_eq!((faces, edges), (6, 12), "{start} -> {end}");
        assert!((volume - live).abs() < 0.01 * live, "{start} -> {end}: {volume} mm³, live {live}");
    }
}

/// Live "psb (10-24 f) loft path": □20 on Top to □20 on a plane x 40
/// (centred at z 40), along a quarter arc R40 from the origin: the loft runs
/// through Section count sections (5: 25100.80, 10: 25128.64; the exact
/// sweep is 25132.74).
#[test]
fn loft_path_as_live() {
    let run = |count: &str| -> f64 {
        let mut t = T::new();
        let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("40 mm"))]);
        // Right offset: sketch x = world Y, y = Z.
        let s2 = t.sketch(Reference::FeaturePlane(pl), rect(-0.01, 0.03, 0.01, 0.05));
        let mut sk = noshape_sketch::Sketch::new();
        // Front: sketch x = X, y = Z; centre (40, 0), from the origin up and over.
        let arc = sk.add_arc(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.04), DVec2::ZERO);
        let path = t.sketch(Reference::Plane(DatumPlane::Front), sk);
        let item = |r: Reference| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(vec![r]));
            v
        };
        let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
        t.add(
            "loft",
            &[
                ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
                ("addSections", b(true)),
                ("spine", q(vec![Reference::SketchEntity { sketch: path, entity: arc.0 }])),
                ("sectionCount", e(count)),
            ],
        );
        total_volume(&t.ok().context) * 1e9
    };
    // Ours still follows the exact sweep (25132.7) instead of Parasolid's
    // natural cubic through the sampled sections (P3, temporary: within
    // 0.13 %).
    let (v5, v10) = (run("5"), run("10"));
    assert!((v5 - 25100.80426973474).abs() < 35.0, "{v5}");
    assert!((v10 - 25128.64307495251).abs() < 5.0, "{v10}");
}

/// A loft along a path through three profiles (live c2-loft-guide-curves-wave-washer; ours was "Loft path with more
/// than two profiles is not supported yet"): □20 at z 0, □30 at z 20, □20 at z 40 along a straight path, 5 sections:
/// it runs through the middle square.
#[test]
fn a_path_loft_runs_through_a_middle_profile() {
    let mut t = T::new();
    let plane = |t: &mut T, z: &str| t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(z))]);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
    let p2 = plane(&mut t, "20 mm");
    let s2 = t.sketch(Reference::FeaturePlane(p2), rect(-0.015, -0.015, 0.015, 0.015));
    let p3 = plane(&mut t, "40 mm");
    let s3 = t.sketch(Reference::FeaturePlane(p3), rect(-0.01, -0.01, 0.01, 0.01));
    let mut sk = noshape_sketch::Sketch::new();
    // Front: sketch x = X, y = Z.
    let line = sk.add_line(DVec2::ZERO, DVec2::new(0.0, 0.04)).0;
    let path = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let (r1, r2, r3) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone(), t.regions(s3)[0].clone());
    t.add(
        "loft",
        &[
            ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2), item(r3)])),
            ("addSections", b(true)),
            ("spine", q(vec![Reference::SketchEntity { sketch: path, entity: line }])),
            ("sectionCount", e("5")),
        ],
    );
    let res = t.ok();
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.x, 0.015, 1e-6) && near(bb.max.z, 0.04, 1e-7), "{bb:?}");
    assert!(total_volume(&res.context) > 0.02 * 0.02 * 0.04, "{}", total_volume(&res.context));
}

/// A loft of two profiles along a straight path square to both is the plain loft, wherever the path lies along its
/// line (live c2-loft-paths-guides' Loft 2: a line along the axis beyond both profiles; ours "Could not create loft").
#[test]
fn a_straight_path_square_to_two_profiles_past_them_lofts_them_plainly() {
    let mut t = T::new();
    let mut c1 = noshape_sketch::Sketch::new();
    c1.add_circle(DVec2::ZERO, 0.01);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), c1);
    let p2 = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("50 mm"))]);
    let mut c2 = noshape_sketch::Sketch::new();
    c2.add_circle(DVec2::ZERO, 0.005);
    let s2 = t.sketch(Reference::FeaturePlane(p2), c2);
    let mut sk = noshape_sketch::Sketch::new();
    // Front: sketch x = X, y = Z; the line from z 80 to 120 mm, 10 mm off the axis.
    let line = sk.add_line(DVec2::new(0.01, 0.08), DVec2::new(0.01, 0.12)).0;
    let path = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
    t.add(
        "loft",
        &[
            ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
            ("addSections", b(true)),
            ("spine", q(vec![Reference::SketchEntity { sketch: path, entity: line }])),
            ("sectionCount", e("5")),
        ],
    );
    let res = t.ok();
    let frustum = std::f64::consts::PI * 0.05 / 3.0 * (0.01f64.powi(2) + 0.01 * 0.005 + 0.005f64.powi(2));
    assert!(near(total_volume(&res.context), frustum, 1e-3), "{} vs {frustum}", total_volume(&res.context));
    assert_eq!(res.context.bodies[0].faces.len(), 3);
}

/// A sweep along lines that run on from each other on one line sweeps them as one edge: one side face (live
/// c2-surf-workshop-cpcurves' Main pipe, three layout lines: one face per wall; ours one per line).
#[test]
fn a_sweep_along_collinear_lines_has_one_side_face() {
    let mut t = T::new();
    let mut c = noshape_sketch::Sketch::new();
    c.add_circle(DVec2::ZERO, 0.005);
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), c);
    let mut sk = noshape_sketch::Sketch::new();
    // Front: sketch x = X, y = Z; up the z axis in two pieces.
    let l1 = sk.add_line(DVec2::ZERO, DVec2::new(0.0, 0.02)).0;
    let l2 = sk.add_line(DVec2::new(0.0, 0.02), DVec2::new(0.0, 0.05)).0;
    let path = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r1 = t.regions(s1)[0].clone();
    t.add("sweep", &[("profiles", q(vec![r1])), ("path", q(vec![Reference::SketchEntity { sketch: path, entity: l1 }, Reference::SketchEntity { sketch: path, entity: l2 }]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 3, "one side face and two caps");
    assert!(near(total_volume(&res.context), std::f64::consts::PI * 0.005f64.powi(2) * 0.05, 1e-6));
}

#[test]
fn thicken_region_and_face() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.04, 0.02));
    let r = t.regions(s)[0].clone();
    t.add("thicken", &[("entities", q(vec![r])), ("thickness1", e("5 mm"))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.04 * 0.02 * 0.005, 1e-6), "thicken volume {} faces {}", total_volume(&res.context), res.context.bodies[0].faces.len());
    // Thicken the top face of the new part with Add: the part grows.
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    t.add("thicken", &[("entities", q(vec![top])), ("thickness1", e("3 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(near(total_volume(&res.context), 0.04 * 0.02 * 0.008, 1e-6));
}

#[test]
fn enclose_body() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.02, 0.02, "20 mm");
    t.add("enclose", &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("keepTools", b(true))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    assert!(near(total_volume(&res.context), 2.0 * 8e-6, 1e-6));
}

/// Enclose over two sheets that cross in a small loop which just reaches the bottom plane (the kernel's test
/// `sheets_crossing_in_a_small_loop_enclose_bodies_that_mesh`): every part is valid, with a closed mesh.
#[test]
fn enclose_over_sheets_that_cross_in_a_small_loop() {
    use noshape_kernel as k;
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let sheet = |nu: usize, nv: usize, poles: Vec<DVec3>| {
        let ends = |n: usize| [vec![0.0; n], vec![1.0; n]].concat();
        let (u_knots, v_knots, u_degree, v_degree) = (ends(nu), ends(nv), nu as u32 - 1, nv as u32 - 1);
        k::make_bspline_surface(&k::BSplineSurfaceData { poles, nu, nv, weights: None, u_knots, v_knots, u_degree, v_degree, u_periodic: false, v_periodic: false }, &[], false).unwrap()
    };
    // x = s (k² (z + d)(1 - z / 10) - y²) over y -4 to 4 and z -5 to 25, as a Bézier surface's poles.
    let (s, k, z0, dz) = (0.3, 0.1, -5.0, 30.0);
    let d = (0.006f64 / k).powi(2);
    let g = |z: f64| s * k * k * (z + d) * (1.0 - z / 10.0);
    let slope = |z: f64| s * k * k * (1.0 - (2.0 * z + d) / 10.0);
    let along = [g(z0), g(z0) + slope(z0) * dz / 3.0, g(z0 + dz) - slope(z0 + dz) * dz / 3.0, g(z0 + dz)];
    let bulge = [-1.0, 1.0, -1.0].iter().enumerate().flat_map(|(i, a)| (0..4).map(move |j| (i, a, j))).map(|(i, a, j)| mm(a * s * 16.0 + along[j], 4.0 * i as f64 - 4.0, z0 + dz * j as f64 / 3.0)).collect();
    let wall = [(-6.0, z0), (-6.0, z0 + dz), (6.0, z0), (6.0, z0 + dz)].iter().map(|&(y, z)| mm(0.0, y, z)).collect();
    let mut shapes = vec![sheet(3, 4, bulge), sheet(2, 2, wall)];
    for (o, n) in [(DVec3::ZERO, DVec3::Z), (mm(0.0, 0.0, 20.0), DVec3::Z), (mm(0.0, 3.0, 0.0), DVec3::Y), (mm(0.0, -3.0, 0.0), DVec3::Y)] {
        shapes.push(k::make_plane_face(&k::Plane::from_normal(o, n), -0.1, 0.1, -0.1, 0.1).unwrap());
    }
    let mut t = T::new();
    let mut picks = Vec::new();
    for s in &shapes {
        let brep = String::from_utf8(s.to_brep_bytes().unwrap()).unwrap();
        let x = t.add("importForeign", &[("blobData", ParamValue::Text(brep))]);
        picks.push(body_ref(&BodyId { feature: x, index: 0 }));
    }
    t.add("enclose", &[("entities", q(picks))]);
    let res = t.ok();
    let mut volume = 0.0;
    for part in &res.context.bodies {
        assert!(part.shape.is_valid());
        let mesh = k::tessellate_closed(&part.shape, 5e-6, 0.2).unwrap();
        let corner = |i: u32| DVec3::from(mesh.positions[i as usize].map(f64::from)) * 1e3;
        volume += mesh.indices.as_chunks::<3>().0.iter().map(|t| corner(t[0]).dot(corner(t[1]).cross(corner(t[2]))) / 6.0).sum::<f64>();
    }
    // 109.218 mm³ between the sheets; the mesh is within 5 µm of 120 mm² of them.
    assert!((volume - 109.218).abs() < 0.6, "{volume}");
}

/// A failed Shell marks the whole part (live feedback-gaps item 5: every edge red, faces tinted; std's shelled body is
/// the error entity): a 10 mm block hollowed 20 mm fails with the block as its error part.
#[test]
fn a_failed_shell_shows_its_part_as_the_error() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    let part = body_ref(&BodyId { feature: x, index: 0 });
    t.add("shell", &[("isHollow", b(true)), ("parts", q(vec![part])), ("thickness", e("20 mm"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    // The part is in the result: highlighted in place, not a ghost.
    assert_eq!(st.error_parts, vec![BodyId { feature: x, index: 0 }]);
    assert!(st.error_mesh.is_none());
}

/// Enclose of a hollowed part is its cavity, not the part again with the cavity filled (cf-lighten's Lighten encloses
/// its shelled tools to get their insides, live): a 20 mm block hollowed 2 mm encloses a 16 mm cube.
#[test]
fn enclose_of_a_hollowed_part_is_its_cavity() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.02, 0.02, "20 mm");
    let part = body_ref(&BodyId { feature: x, index: 0 });
    t.add("shell", &[("isHollow", b(true)), ("parts", q(vec![part.clone()])), ("thickness", e("2 mm"))]);
    t.add("enclose", &[("entities", q(vec![part])), ("keepTools", b(true))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    let mut v: Vec<f64> = res.context.bodies.iter().map(|b| noshape_kernel::volume_properties(&b.shape).unwrap().mass).collect();
    v.sort_by(f64::total_cmp);
    // The hollowed part (8000 - 4096 mm³) and the cavity (4096 mm³), not the filled block (8000).
    assert!(near(v[0], 0.02f64.powi(3) - 0.016f64.powi(3), 1e-6) && near(v[1], 0.016f64.powi(3), 1e-6), "{v:?}");
}

/// qa ENCLOSE-NO-REGION-MSG: Enclose of the three default planes: live L30
/// "Selections do not enclose a region." (was "Failed to create a part from
/// enclosed region.").
#[test]
fn enclose_of_the_default_planes_says_no_region() {
    let mut t = T::new();
    t.add("enclose", &[("entities", q(vec![Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right)]))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Selections do not enclose a region.")));
}

#[test]
fn rib_in_l_bracket() {
    let mut t = T::new();
    // L profile on the Front plane (x right, z up), extruded symmetric.
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [(0.0, 0.0), (0.1, 0.0), (0.1, 0.01), (0.01, 0.01), (0.01, 0.1), (0.0, 0.1)];
    let ids: Vec<_> = pts.iter().map(|p| sk.add_point(DVec2::new(p.0, p.1))).collect();
    for i in 0..ids.len() {
        sk.add_line_between(ids[i], ids[(i + 1) % ids.len()]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "50 mm", "NEW");
    t.set(x, "symmetric", b(true));
    let base = t.ok();
    let v0 = total_volume(&base.context);
    let mut rs = noshape_sketch::Sketch::new();
    let l = rs.add_line(DVec2::new(0.01, 0.06), DVec2::new(0.06, 0.01));
    let rsk = t.sketch(Reference::Plane(DatumPlane::Front), rs);
    // Live L22: no Parts is an error (the dialog fills them).
    let rib = t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: rsk, entity: l.0 }])), ("thickness", e("5 mm"))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!(st.message.as_deref(), Some("Select parts where the rib will be fitted into."));
    t.set(rib, "parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let v = total_volume(&res.context);
    assert!(near(v - v0, 0.05 * 0.05 * 0.5 * 0.005, 2e-3), "rib volume {}", v - v0);
    // Turned away from the corner its ends still run into the part, but the part doesn't split it: rib.fs's no
    // intersection (live depth batch 3's mistake-rib-flipped-misses on its bracket, 11-26).
    t.set(rib, "oppositeDirection", b(false));
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("None of the ribs intersected a part.")));
}

/// std ribEditLogic: once a profile is picked, the direction that reaches a part is chosen and Parts filled with it.
/// Drawn from the base to the wall, the default direction points away from the L's corner.
#[test]
fn a_new_ribs_direction_and_parts_come_from_stds_editing_logic() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [(0.0, 0.0), (0.1, 0.0), (0.1, 0.01), (0.01, 0.01), (0.01, 0.1), (0.0, 0.1)];
    let ids: Vec<_> = pts.iter().map(|p| sk.add_point(DVec2::new(p.0, p.1))).collect();
    for i in 0..ids.len() {
        sk.add_line_between(ids[i], ids[(i + 1) % ids.len()]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "50 mm", "NEW");
    t.set(x, "symmetric", b(true));
    let v0 = total_volume(&t.ok().context);
    let mut rs = noshape_sketch::Sketch::new();
    let l = rs.add_line(DVec2::new(0.06, 0.01), DVec2::new(0.01, 0.06));
    let rsk = t.sketch(Reference::Plane(DatumPlane::Front), rs);
    let rib = t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: rsk, entity: l.0 }])), ("thickness", e("5 mm"))]);
    let at = t.ps.features.iter().position(|f| f.id == rib).unwrap();
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
    let f = t.ps.features[at].clone();
    let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "rib", f.id, &f.name, &t.units, &ParamValues::default(), &f.params, &["profiles".to_string()], true).expect("std's editing logic ran");
    let mut params = f.params.clone();
    for (k, v) in changed.0 {
        params.set(&k, v);
    }
    assert_eq!((params.bool("oppositeDirection"), params.query("parts").len()), (false, 1), "{params:?}");
    t.ps.feature_mut(rib).unwrap().params = params;
    let v = total_volume(&t.ok().context);
    assert!(near(v - v0, 0.05 * 0.05 * 0.5 * 0.005, 2e-3), "rib volume {}", v - v0);
}

#[test]
fn primitives() {
    let mut t = T::new();
    t.add("cube", &[("sideLength", e("10 mm"))]);
    t.add("fSphere", &[("center", q(vec![Reference::Origin])), ("radius", e("20 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    let v = total_volume(&res.context);
    assert!(near(v, 1e-6 + 4.0 / 3.0 * PI * 0.02f64.powi(3), 1e-3), "{v}");
    // std fSphere: no center point is the origin, not an error.
    t.add("fSphere", &[("radius", e("5 mm"))]);
    let res = t.ok();
    let bb = res.context.bodies[2].shape.bounding_box(true).unwrap();
    assert!((bb.min + bb.max).length() < 1e-9 && near(bb.max.x, 0.005, 1e-4), "{bb:?}");
}

// ------------------------------------------------------------------ hole

/// Block 100x50x25 mm, plane on its top face, sketch with one point.
fn hole_setup(t: &mut T) -> (FeatureId, u32) {
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("25 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.03, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    (s, p.0)
}

fn hole_with(params: &[(&str, ParamValue)]) -> (f64, usize) {
    let mut t = T::new();
    let (s, p) = hole_setup(&mut t);
    let v0 = 0.1 * 0.05 * 0.025;
    let mut all: Vec<(&str, ParamValue)> = vec![("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])), ("unitsSystem", en("METRIC"))];
    all.extend(params.iter().cloned());
    t.add("hole", &all);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    (v0 - total_volume(&res.context), res.context.bodies[0].faces.len())
}

#[test]
fn hole_simple_blind_flat() {
    let (removed, faces) = hole_with(&[("holeDiameterV3", e("10 mm")), ("holeDepthV3", e("10 mm")), ("tipAngleStyle", en("FLAT"))]);
    assert!(near(removed, PI * 0.005f64.powi(2) * 0.01, 1e-3), "{removed}");
    assert_eq!(faces, 8);
}

#[test]
fn hole_blind_with_tip() {
    let (removed, _) = hole_with(&[("holeDiameterV3", e("10 mm")), ("holeDepthV3", e("10 mm"))]);
    let tip = 0.005 / (59f64.to_radians()).tan();
    let expect = PI * 0.005f64.powi(2) * (0.01 + tip / 3.0);
    assert!(near(removed, expect, 1e-3), "{removed} vs {expect}");
}

#[test]
fn hole_through_counterbore() {
    let (removed, _) = hole_with(&[
        ("styleV2", en("C_BORE")),
        ("endStyleV2", en("THROUGH")),
        ("holeDiameterV3", e("6 mm")),
        ("cBoreDiameterV3", e("12 mm")),
        ("cBoreDepthV3", e("5 mm")),
    ]);
    let expect = PI * 0.003f64.powi(2) * 0.02 + PI * 0.006f64.powi(2) * 0.005;
    assert!(near(removed, expect, 1e-3), "{removed} vs {expect}");
}

#[test]
fn hole_countersink_through() {
    let (removed, _) = hole_with(&[
        ("styleV2", en("C_SINK")),
        ("endStyleV2", en("THROUGH")),
        ("holeDiameterV3", e("6 mm")),
        ("cSinkDiameterV3", e("12 mm")),
        ("cSinkAngleV3", e("90 deg")),
    ]);
    // Cone frustum of height 3 mm from r=6 to r=3, then the shaft.
    let h = 0.003;
    let frustum = PI * h / 3.0 * (0.006f64.powi(2) + 0.003f64.powi(2) + 0.006 * 0.003);
    let expect = frustum + PI * 0.003f64.powi(2) * (0.025 - h);
    assert!(near(removed, expect, 1e-3), "{removed} vs {expect}");
}

/// A tapped hole cuts its Diameter, which the standard sets to the tap drill
/// (holetables.gen.fs: M5 × 0.8 holeDiameter = tapDrillDiameter = 4.2 mm, as
/// the dialog copies it); the tap drill only replaces it with a fastener fit
/// (hole.fs `hasClearance`), so an edited Diameter is what gets cut.
#[test]
fn hole_tapped_cuts_its_diameter() {
    let path = || ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M5".into()]);
    let (removed, _) = hole_with(&[("isoHoleTableEx", path()), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("4.2 mm"))]);
    assert!(near(removed, PI * 0.0021f64.powi(2) * 0.025, 1e-3), "{removed}");
    let (removed, _) = hole_with(&[("isoHoleTableEx", path()), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("4.5 mm"))]);
    assert!(near(removed, PI * 0.00225f64.powi(2) * 0.025, 1e-3), "{removed}");
}

/// Up to next into a bore across the hole: the shaft runs to where all of it is out, not to where its axis is (the
/// bore lies deeper beside the axis), so no web is left beside it and the tip is in the bore (live asm-tvc-mount 7bc9d8's
/// Ø3.2 hole into a Ø29 bore: one face more, no vertices).
#[test]
fn a_hole_up_to_next_into_a_bore_leaves_no_web_beside_it() {
    let mut t = T::new();
    let (s, p) = hole_setup(&mut t);
    let bore = t.sketch(Reference::Plane(DatumPlane::Front), circle(DVec2::new(0.03, 0.0125), 0.008));
    let region = t.regions(bore)[0].clone();
    t.add("extrude", &[("entities", q(vec![region])), ("operationType", en("REMOVE")), ("defaultScope", b(true)), ("endBound", en("THROUGH_ALL")), ("hasSecondDirection", b(true)), ("secondDirectionBound", en("THROUGH_ALL"))]);
    let before = t.ok().context.bodies[0].faces.len();
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])), ("unitsSystem", en("METRIC")), ("holeDiameterV3", e("3.2 mm")), ("endStyleV2", en("UP_TO_NEXT"))]);
    let r = t.ok();
    let part = &r.context.bodies[0];
    let cones = part.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cone { .. }))).count();
    assert_eq!((part.faces.len(), cones), (before + 1, 0));
}

/// A hole started from the part reaches no higher than its own entry: the same part's tube 8 mm above the start stays
/// whole (qa session-ps2-1119: Hole 1 on a flange top under a swept tube drilled a slug up through the tube, 231.39 mm³
/// more than live's).
#[test]
fn a_hole_from_the_part_leaves_its_part_above_the_start_whole() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "8 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("8 mm"))]);
    // A post at the far end up to a Ø8 tube along X at z 16..24 over the hole.
    let post = t.sketch(Reference::FeaturePlane(pl), rect(0.08, 0.015, 0.09, 0.025));
    let r = t.regions(post)[0].clone();
    t.extrude(r, "12 mm", "ADD");
    let tube = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(0.02, 0.02), 0.004));
    let r = t.regions(tube)[0].clone();
    t.extrude(r, "100 mm", "ADD");
    let before = t.ok();
    assert_eq!(before.context.bodies.len(), 1, "one part");
    let v0 = total_volume(&before.context);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.03, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("holeDiameterV3", e("6.35 mm")), ("holeDepthV3", e("12 mm"))]);
    let r = t.ok();
    let removed = v0 - total_volume(&r.context);
    // Through the 8 mm slab, nothing of the tube.
    let want = PI * 0.003175f64.powi(2) * 0.008;
    assert!(near(removed, want, 1e-3), "{} mm3 removed, {} through the slab", removed * 1e9, want * 1e9);
}

#[test]
fn hole_up_to_next_from_part() {
    let (removed, _) = hole_with(&[("holeDiameterV3", e("8 mm")), ("endStyleV2", en("UP_TO_NEXT")), ("tipAngleStyle", en("FLAT"))]);
    assert!(near(removed, PI * 0.004f64.powi(2) * 0.025, 1e-3), "{removed}");
}

#[test]
fn external_thread_is_cosmetic() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.004));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "20 mm", "NEW");
    let res = t.ok();
    let v0 = total_volume(&res.context);
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.004, 0.0, 0.02));
    let faces0 = res.context.bodies[0].shape.faces().len();
    t.add("externalThread", &[("entities", q(vec![edge]))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), v0, 1e-9));
    // Live (ADV7): "Split face" (on by default) splits the cylinder where the
    // 10 mm thread ends: 3 → 4 faces, one boundary circle at z = 10 mm.
    let b = &res.context.bodies[0];
    assert_eq!(b.shape.faces().len(), faces0 + 1);
    let split = noshape_kernel::make_vertex(DVec3::new(0.004, 0.0, 0.01)).unwrap();
    assert!(b.shape.edges().iter().any(|e| noshape_kernel::distance(&split, e).is_ok_and(|d| d.distance < 1e-9)), "no edge at z = 10 mm");
}

/// Live 2389: a thread's Split face is kept apart by later features' unifies (c2-fan-blade-sweep: External thread 1
/// splits a boss's cylinder at its depth, Extrude 7 adds a boss on its cap: live keeps the thread's band). A Ø8
/// cylinder threaded 10 mm (4 faces), a Ø4 boss added on its end cap: 6 faces, the cylinder still in two.
#[test]
fn a_threads_split_face_stays_split_through_a_later_boolean() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.004));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "20 mm", "NEW");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.004, 0.0, 0.02));
    t.add("externalThread", &[("entities", q(vec![edge])), ("branchOfStandard", ParamValue::Lookup(vec!["ISO".into(), "M8".into()]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].shape.faces().len(), 4);
    let cap = face_with_normal(&res.context.bodies[0], DVec3::Z);
    let s = t.sketch(cap, circle(DVec2::ZERO, 0.002));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "2 mm", "ADD");
    t.set(x, "booleanScope", q(vec![Reference::Body(res.context.bodies[0].id.clone())]));
    let res = t.ok();
    let b = &res.context.bodies[0];
    let cylinders = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 0.004).abs() < 1e-9)).count();
    assert_eq!((b.shape.faces().len(), cylinders), (6, 2));
}

/// An Add whose tool misses its merge scope still goes through the union, which leaves the tool's faces on one surface
/// as one (live asm-welding-config 9bdeb5 Extrude 4: a region's side along four collinear sketch lines is one face, the
/// new part 6/12/8; the lines meet another region's there).
#[test]
fn an_add_that_misses_its_part_makes_a_part_whose_collinear_sides_are_one_face() {
    let mut t = T::new();
    let (_, plate) = t.block(0.1, 0.0, 0.12, 0.02, "5 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.004), DVec2::new(0.0, 0.01), DVec2::new(0.02, 0.01), DVec2::new(0.02, 0.0)];
    for i in 0..pts.len() {
        sk.add_line(pts[i], pts[(i + 1) % pts.len()]);
    }
    // A smaller region beside it, meeting its left side at (0, 4 mm).
    sk.add_line(DVec2::new(0.0, 0.004), DVec2::new(-0.01, 0.004));
    sk.add_line(DVec2::new(-0.01, 0.004), DVec2::new(-0.01, 0.01));
    sk.add_line(DVec2::new(-0.01, 0.01), DVec2::new(0.0, 0.01));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "5 mm", "ADD");
    t.set(x, "booleanScope", q(vec![body_ref(&BodyId { feature: plate, index: 0 })]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    let made = res.context.bodies.iter().find(|b| b.shape.bounding_box(false).unwrap().max.x < 0.05).unwrap();
    assert_eq!(made.shape.faces().len(), 6);
}

/// std externalThread.fs checkNonMatchingSize (live: c2-fan-blade-sweep's source, External thread 1 on a Ø6.8 boss,
/// ISO M7: "Exact match for thread size not found."): the standard's size nearest the cylinder against the chosen one.
#[test]
fn an_external_thread_says_when_its_size_isnt_the_cylinders() {
    let status = |diameter: f64, size: &str| {
        let mut t = T::new();
        let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, diameter / 2.0));
        let r = t.regions(s)[0].clone();
        t.extrude(r, "20 mm", "NEW");
        let res = t.ok();
        let edge = edge_near(&res.context.bodies[0], DVec3::new(diameter / 2.0, 0.0, 0.02));
        t.add("externalThread", &[("entities", q(vec![edge])), ("branchOfStandard", ParamValue::Lookup(vec!["ISO".into(), size.into()]))]);
        let res = t.ok();
        let st = res.display.features.last().unwrap().clone();
        (st.status, st.message.unwrap_or_default())
    };
    assert_eq!(status(0.008, "M8"), (FeatureStatus::Ok, String::new()));
    assert_eq!(status(0.0079, "M8"), (FeatureStatus::Info, "Exact match for thread size not found.".to_string()));
    assert_eq!(status(0.008, "M6"), (FeatureStatus::Info, "Non-matching thread size selected.".to_string()));
}

/// ui-parity et52-length-past: a Blind thread longer than its cylinder errors on Length; as long as it builds.
#[test]
fn an_external_thread_longer_than_its_cylinder_errors_on_length() {
    let status = |depth: &str| {
        let mut t = T::new();
        let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.004));
        let r = t.regions(s)[0].clone();
        t.extrude(r, "20 mm", "NEW");
        let res = t.ok();
        let edge = edge_near(&res.context.bodies[0], DVec3::new(0.004, 0.0, 0.02));
        t.add("externalThread", &[("entities", q(vec![edge])), ("branchOfStandard", ParamValue::Lookup(vec!["ISO".into(), "M8".into()])), ("depthType", en("Blind")), ("threadDepth", e(depth))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        (st.status, st.message.unwrap_or_default(), st.faulty)
    };
    assert_eq!(status("40 mm"), (FeatureStatus::Error, "Thread length is greater than cylinder length.".to_string(), vec!["threadDepth".to_string()]));
    assert_eq!(status("20 mm"), (FeatureStatus::Ok, String::new(), vec![]));
}

/// Live workflow 21: a corner rectangle (0,0) -> (5,30) mm on Front, revolved in full about its left edge.
fn revolved_pin(t: &mut T) -> RegenResult {
    let mut sk = noshape_sketch::Sketch::new();
    let left = sk.corner_rectangle(DVec2::ZERO, DVec2::new(0.005, 0.03)).curves[3];
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = t.regions(s)[0].clone();
    t.add("revolve", &[("entities", q(vec![r])), ("axis", q(vec![Reference::SketchEntity { sketch: s, entity: left.0 }])), ("revolveType", en("FULL"))]);
    t.ok()
}

/// Live workflow 21 (psui): the rectangle's left edge runs up from its first corner, so the revolved cylinder's z runs
/// down (z against the axis as drawn): live's Helix on it starts at the bottom.
#[test]
fn a_revolve_about_a_rectangles_left_edge_turns_its_cylinder_down() {
    let mut t = T::new();
    let res = revolved_pin(&mut t);
    let axes: Vec<DVec3> = res.context.bodies[0].shape.faces().iter().filter_map(|f| match f.face_surface() {
        Ok(noshape_kernel::Surface::Cylinder { axis, .. }) => Some(axis),
        _ => None,
    }).collect();
    assert_eq!(axes.len(), 1);
    assert!((axes[0] - DVec3::NEG_Z).length() < 1e-9, "cylinder z {:?}", axes[0]);
}

/// Live feat19-revolve-angle-typed and std adjustAngle: an angle typed past a turn or below 0 is taken within one turn.
#[test]
fn a_revolve_angle_is_taken_within_one_turn() {
    let volume = |typed: &str| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let left = sk.corner_rectangle(DVec2::ZERO, DVec2::new(0.005, 0.03)).curves[3];
        let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
        let r = t.regions(s)[0].clone();
        t.add("revolve", &[("entities", q(vec![r])), ("axis", q(vec![Reference::SketchEntity { sketch: s, entity: left.0 }])), ("fullRevolve", b(false)), ("angle", e(typed))]);
        total_volume(&t.ok().context) / (std::f64::consts::PI * 0.005f64.powi(2) * 0.03)
    };
    for (typed, part) in [("-30 deg", 330.0), ("400 deg", 40.0), ("360 deg", 360.0), ("90 deg", 90.0)] {
        assert!((volume(typed) - part / 360.0).abs() < 1e-6, "{typed}: {} of a turn", volume(typed));
    }
}

/// qa THREAD-ON-REVOLVED-CYLINDER (live workflow 21): a Front rectangle 0,0-5,30 mm revolved about its left edge, an
/// External thread with its defaults (ANSI 3/8, Blind 10 mm, Split face) on the top edge: live builds it, "Exact match
/// for thread size not found.", the cylinder split 10 mm down.
#[test]
fn an_external_thread_on_a_revolved_cylinder() {
    let mut t = T::new();
    let res = revolved_pin(&mut t);
    let faces0 = res.context.bodies[0].shape.faces().len();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.005, 0.0, 0.03));
    t.add("externalThread", &[("entities", q(vec![edge])), ("branchOfStandard", ParamValue::Lookup(vec!["ANSI".into(), "3/8".into()]))]);
    let res = t.ok();
    let st = res.display.features.last().unwrap().clone();
    assert_eq!((st.status, st.message.unwrap_or_default()), (FeatureStatus::Info, "Exact match for thread size not found.".to_string()));
    let b = &res.context.bodies[0];
    assert_eq!(b.shape.faces().len(), faces0 + 1);
    let split = noshape_kernel::make_vertex(DVec3::new(0.005, 0.0, 0.02)).unwrap();
    assert!(b.shape.edges().iter().any(|e| noshape_kernel::distance(&split, e).is_ok_and(|d| d.distance < 1e-9)), "no edge at z = 20 mm");
}

// ------------------------------------------------------------------ detail extras

#[test]
fn draft_side_face() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let res = t.ok();
    let v0 = total_volume(&res.context);
    let side = face_with_normal(&res.context.bodies[0], DVec3::X);
    t.add("draft", &[("neutralPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("draftFaces", q(vec![side])), ("angle", e("5 deg"))]);
    let res = t.ok();
    let v = total_volume(&res.context);
    let dv = 0.5 * 0.02 * (0.02 * 5f64.to_radians().tan()) * 0.04;
    assert!(near((v - v0).abs(), dv, 1e-3), "draft volume change {} vs {dv}", v - v0);
}

/// Live USER-FLOW-3 s286, s387: a part's history holds every feature that changed it (a Union that added no face of
/// its own), a face's every feature that gave it another surface (a Draft); a Transform changes the part, not each face.
#[test]
fn features_that_changed_a_part_or_a_face_are_their_history() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.03, 0.02, "10 mm");
    let (_, b) = t.block(0.02, 0.01, 0.04, 0.03, "20 mm");
    let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![body_ref(&BodyId { feature: a, index: 0 }), body_ref(&BodyId { feature: b, index: 0 })]))]);
    let res = t.ok();
    let part = res.context.bodies[0].id.clone();
    assert_eq!(res.display.modified_bodies, vec![(part.clone(), u)], "the union changed the part it kept");
    assert!(res.display.reshaped_faces.is_empty(), "{:?}", res.display.reshaped_faces);
    let side = face_with_normal(&res.context.bodies[0], -DVec3::X);
    let d = t.add("draft", &[("neutralPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("draftFaces", q(vec![side.clone()])), ("angle", e("5 deg"))]);
    let res = t.ok();
    let Reference::Face(name) = &side else { panic!("a face: {side:?}") };
    assert_eq!(res.display.reshaped_faces, vec![(name.clone(), d)], "only the drafted face");
    assert_eq!(res.display.modified_bodies, vec![(part.clone(), u), (part.clone(), d)]);
    let tr = t.add("transform", &[("entities", q(vec![body_ref(&part)])), ("transformType", en("TRANSLATION_3D")), ("dz", e("5 mm"))]);
    let res = t.ok();
    assert_eq!(res.display.modified_bodies.last(), Some(&(part, tr)), "the moved part");
    assert_eq!(res.display.reshaped_faces.len(), 1, "no face of it: {:?}", res.display.reshaped_faces);
}

/// Live ev1214-session-boolean s153 (SPLIT-PART-RELATED-ROWS): Boolean 1 unites two parts, Boolean 2 intersects the
/// result with a third: the part it makes still has Boolean 1 in its history.
#[test]
fn an_intersected_part_keeps_its_tools_history() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.03, 0.02, "10 mm");
    let (_, b) = t.block(0.02, 0.01, 0.04, 0.03, "20 mm");
    let (_, c) = t.block(0.01, 0.0, 0.035, 0.025, "15 mm");
    let part = |feature| BodyId { feature, index: 0 };
    let union = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![body_ref(&part(a)), body_ref(&part(b))]))]);
    let common = t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![body_ref(&part(a)), body_ref(&part(c))]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), vec![part(common)], "one new part");
    assert_eq!(res.display.modified_bodies, vec![(part(a), union), (part(common), union)]);
}

/// qa DRAFT-BLOWUP-0415, live request 1626: a neutral-plane Draft of a face
/// parallel to the pull (a 120 × 40 × 20 block's bottom about its end face)
/// turns the face about their common line, 30° over 120 mm: the part grows by
/// that wedge, or (flipped) is cut down to it, as in live.
#[test]
fn draft_of_a_face_parallel_to_the_pull_as_live() {
    for (flip, want, faces) in [(false, 262276.8775, 6), (true, 13856.4065, 5)] {
        let mut t = T::new();
        t.block(-0.06, 0.0, 0.06, 0.04, "20 mm");
        let res = t.ok();
        let bottom = face_with_normal(&res.context.bodies[0], DVec3::NEG_Z);
        let end = face_with_normal(&res.context.bodies[0], DVec3::NEG_X);
        t.add("draft", &[("neutralPlane", q(vec![end])), ("draftFaces", q(vec![bottom])), ("angle", e("30 deg")), ("pullDirection", b(flip))]);
        let res = t.ok();
        let v = total_volume(&res.context) * 1e9;
        assert!((v - want).abs() < 1e-3, "flip {flip}: {v} vs live {want}");
        assert_eq!(res.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), faces, "flip {flip}");
    }
}

/// A face parallel to the neutral plane (its normal along the pull) can't be drafted: the draft fails, with or
/// without fillets round it to roll again (draft-hang's Draft 7 removed its fillet first, 2 s, then failed).
#[test]
fn draft_of_a_face_square_to_the_pull_fails_with_or_without_fillets() {
    for fillets in [false, true] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.04, "20 mm");
        let res = t.ok();
        if fillets {
            let body = &res.context.bodies[0];
            let top_edges: Vec<Reference> = [DVec3::new(0.03, 0.0, 0.02), DVec3::new(0.03, 0.04, 0.02), DVec3::new(0.0, 0.02, 0.02), DVec3::new(0.06, 0.02, 0.02)].iter().map(|p| edge_near(body, *p)).collect();
            t.add("fillet", &[("entities", q(top_edges)), ("radius", e("3 mm"))]);
        }
        let res = t.ok();
        let body = &res.context.bodies[0];
        let top = face_with_normal(body, DVec3::Z);
        let bottom = face_with_normal(body, DVec3::NEG_Z);
        let d = t.add("draft", &[("neutralPlane", q(vec![bottom])), ("draftFaces", q(vec![top])), ("angle", e("5 deg")), ("reFillet", b(true))]);
        let t0 = std::time::Instant::now();
        let res = t.regen();
        let st = res.display.features.iter().find(|f| f.id == d).unwrap();
        eprintln!("fillets {fillets}: {:?} {:?} in {:.0} ms", st.status, st.message, t0.elapsed().as_secs_f64() * 1e3);
        assert_eq!(st.message.as_deref(), Some("Selected faces could not be drafted."), "fillets {fillets}: {:?}", st.status);
    }
}

#[test]
fn face_blend_adjacent_faces() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let res = t.ok();
    let b0 = res.context.bodies[0].clone();
    let top = face_with_normal(&b0, DVec3::Z);
    let side = face_with_normal(&b0, DVec3::X);
    let fb = t.add("faceBlend", &[("side1", q(vec![top])), ("side2", q(vec![side])), ("radius", e("4 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 7);
    let removed = 0.04 * 0.04 * 0.02 - total_volume(&res.context);
    assert!(near(removed, (1.0 - PI / 4.0) * 0.004f64.powi(2) * 0.04, 1e-3));
    // Live fb90-r2-flip: Side 1 flipped turns the top away from the side: FACE_BLEND_WRONG_LEFT_WALL_SENSE, the part
    // as it was.
    t.set(fb, "flipSide1", b(true));
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert!(st.status == FeatureStatus::Error && st.message.as_deref() == Some("Side 1 direction is invalid."), "{:?}", st.message);
    assert_eq!(res.context.bodies[0].faces.len(), 6);
    // Live fb90-r20: a radius twice the side's height touches no side wall: FACE_BLEND_DIMENSION_TOO_LARGE, both
    // sides red, the part as it was.
    t.set(fb, "flipSide1", b(false));
    t.set(fb, "radius", e("40 mm"));
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref(), st.faulty.clone()), (FeatureStatus::Error, Some("Provided dimension is too large."), vec!["side1".to_string(), "side2".to_string()]));
    assert_eq!(res.context.bodies[0].faces.len(), 6);
}

/// Face blend's Adjacent propagation carries the blend on only along edges as convex or concave as the picked faces'
/// (live c2-cov2-face-blend-partial-fillet's Face blend 3: an L's inner corner, R 6 Curvature 0.8, stays one round, 9
/// faces, 18024.575 mm³; ours went on round the wall's top and bottom edges too, 16 faces). Live's B-spline fit of the
/// section adds 0.04 mm³ to the exact profile.
#[test]
fn adjacent_propagation_keeps_an_l_corners_blend_in_the_corner() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(0.0, 0.0), (0.06, 0.0), (0.06, 0.01), (0.01, 0.01), (0.01, 0.04), (0.0, 0.04)].map(|(x, y)| sk.add_point(DVec2::new(x, y)));
    for i in 0..6 {
        sk.add_line_between(p[i], p[(i + 1) % 6]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = t.regions(s)[0].clone();
    t.extrude(r, "20 mm", "NEW");
    let res = t.ok();
    let b0 = solids(&res.context)[0];
    let face_at = |p: DVec3| {
        let i = b0.shape.faces().iter().position(|f| f.contains_point(p, 1e-9).unwrap_or(false)).expect("a face there");
        Reference::Face((*b0.faces[i]).clone())
    };
    let (wall_x, wall_y) = (face_at(DVec3::new(0.01, 0.025, 0.01)), face_at(DVec3::new(0.035, 0.01, 0.01)));
    t.add("faceBlend", &[("side1", q(vec![wall_y])), ("side2", q(vec![wall_x])), ("radius", e("6 mm")), ("crossSectionShape", en("CURVATURE")), ("magnitude", e("0.8")), ("propagation", b(true)), ("propagationType", en("ADJACENT"))]);
    let res = t.ok();
    let part = solids(&res.context)[0];
    let v = part.shape.volume().unwrap();
    assert!(part.faces.len() == 9 && near(v, 18024.575e-9, 5e-6), "{} faces, {} mm³", part.faces.len(), v * 1e9);
}

/// An asymmetric fillet's radius goes on the face the edge has on its left as it runs, the other radius on the other
/// (live c2-opt-fillet-partial-asym-smooth's Fillet 2: a block's top back edge, 3 / 6 mm, sets back 3 on the top and 6
/// down the back; flipped, c2-cov2-face-blend-partial-fillet's Fillet 2, the other way round). Ours went by the faces'
/// order in the kernel: the other way round.
#[test]
fn an_asymmetric_fillets_radius_lies_on_the_top_of_a_blocks_back_edge() {
    for flip in [false, true] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.04, "20 mm");
        let res = t.ok();
        let edge = edge_near(solids(&res.context)[0], DVec3::new(0.03, 0.04, 0.02));
        t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("3 mm")), ("isAsymmetric", b(true)), ("otherRadius", e("6 mm")), ("flipAsymmetric", b(flip))]);
        let res = t.ok();
        let part = solids(&res.context)[0];
        let area = |n: DVec3| {
            let i = part.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|pl| pl.unit_normal().dot(n) > 0.999)).expect("the face");
            part.shape.faces()[i].area().unwrap() * 1e6
        };
        let (top, back) = if flip { (6.0, 3.0) } else { (3.0, 6.0) };
        let (want_top, want_back) = (60.0 * (40.0 - top), 60.0 * (20.0 - back));
        assert!((area(DVec3::Z) - want_top).abs() < 1e-6 && (area(DVec3::Y) - want_back).abs() < 1e-6, "flip {flip}: top {} back {}", area(DVec3::Z), area(DVec3::Y));
    }
}

/// A partial fillet's chain of tangent edges starts at the picked edge's free end (std's path leads with it): live
/// c2-cov2-face-blend-partial-fillet's Fillet 3, R 3 on a block's back vertical edge under a 4 / 8 round of its top back
/// edge, from a plane 8 mm up to 4 mm before the chain's far end, runs up the edge, over the round's end and along the
/// top's side edge to 4 mm from the front. Ours measured from the front end and rounded the edge from 8 mm down to 4.
#[test]
fn a_partial_fillets_propagated_chain_runs_from_the_picked_edges_free_end() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.06, 0.04, "20 mm");
    let res = t.ok();
    let edge = edge_near(solids(&res.context)[0], DVec3::new(0.03, 0.04, 0.02));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("4 mm")), ("isAsymmetric", b(true)), ("otherRadius", e("8 mm")), ("flipAsymmetric", b(true))]);
    let plane = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("8 mm"))]);
    let res = t.ok();
    let edge = edge_near(solids(&res.context)[0], DVec3::new(0.06, 0.04, 0.008));
    let partial = [("isPartial", b(true)), ("startPartialType", en("ENTITY")), ("startPartialEntity", q(vec![Reference::FeaturePlane(plane)])), ("secondBound", b(true)), ("endPartialType", en("OFFSET")), ("endPartialOffset", e("4 mm"))];
    let mut params = vec![("entities", q(vec![edge])), ("radius", e("3 mm")), ("tangentPropagation", b(true))];
    params.extend(partial);
    t.add("fillet", &params);
    let res = t.ok();
    let part = solids(&res.context)[0];
    // The round's faces at the right end: from 8 mm up, to 4 mm from the front.
    let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
    for f in part.shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_none()) {
        let bb = f.bounding_box(true).unwrap();
        if bb.min.x > 0.055 {
            (lo, hi) = (lo.min(bb.min), hi.max(bb.max));
        }
    }
    assert!((lo.z - 0.008).abs() < 1e-5 && (lo.y - 0.004).abs() < 1e-5 && (hi.z - 0.02).abs() < 1e-5, "round from {lo:?} to {hi:?}");
}

/// FILLET-PARTIAL-PLANE: a partial fillet's end can be a datum plane (std: a face, which a plane is in Onshape, or a
/// point): the round stops where the edge crosses it. The Right plane halves the block's top front edge.
#[test]
fn a_partial_fillet_ends_at_a_datum_plane() {
    let mut t = T::new();
    t.block(-0.02, 0.0, 0.02, 0.04, "20 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.0, 0.0, 0.02));
    let v0 = total_volume(&res.context);
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("4 mm")), ("isPartial", b(true)), ("startPartialType", ParamValue::Enum("ENTITY".into())), ("startPartialEntity", q(vec![Reference::Plane(DatumPlane::Right)]))]);
    let res = t.ok();
    let removed = v0 - total_volume(&res.context);
    let full = (1.0 - PI / 4.0) * 0.004f64.powi(2) * 0.04;
    assert!(near(removed, full / 2.0, 1e-2), "{removed} of {full}");
}

/// FACEBLEND-EMPTY-OPTIONS: a ticked Tangent hold lines / Conic hold lines / Cliff edges / Caps / Limits / Help point
/// box with nothing picked blends as without it (std reads only what is picked).
#[test]
fn face_blend_options_ticked_with_nothing_picked_blend_as_usual() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let res = t.ok();
    let b0 = res.context.bodies[0].clone();
    let top = face_with_normal(&b0, DVec3::Z);
    let side = face_with_normal(&b0, DVec3::X);
    let flags = ["tangentHoldLines", "conicHoldLines", "hasCliffEdges", "hasCaps", "hasLimits", "hasHelpPoint"];
    let mut params: Vec<(&str, ParamValue)> = vec![("side1", q(vec![top])), ("side2", q(vec![side])), ("radius", e("4 mm"))];
    params.extend(flags.iter().map(|f| (*f, b(true))));
    t.add("faceBlend", &params);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 7);
    let removed = 0.04 * 0.04 * 0.02 - total_volume(&res.context);
    assert!(near(removed, (1.0 - PI / 4.0) * 0.004f64.powi(2) * 0.04, 1e-3));
}

/// Live 2233: Face blend with a tangent hold line. A block 100 × 60 × 20, its top split by a line from (−50, 25) to
/// (50, 22); side 1 the top's two pieces, side 2 the y = 30 face. Each section is the circle touching the top at the
/// hold line and the side (r 5 → 8 along x); the radius only caps it: r 6 holds where the line is nearer than 6, a
/// plain r 6 round beyond; r 2 ignores the line. Live's volumes in mm³ and faces.
#[test]
fn a_face_blend_follows_its_tangent_hold_line_as_live() {
    let mut out = Vec::new();
    for (radius, hold, live, faces) in [("20 mm", true, 119077.0709, 7), ("6 mm", true, 119267.9291, 9), ("2 mm", true, 119914.1593, 8), ("5 mm", false, 119463.4954, 8)] {
        let mut t = T::new();
        t.block(-0.05, -0.03, 0.05, 0.03, "20 mm");
        let res = t.ok();
        let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(-0.05, 0.025), DVec2::new(0.05, 0.022));
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(vec![top])), ("faceTools", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }]))]);
        let res = t.ok();
        let b0 = &res.context.bodies[0];
        let tops: Vec<Reference> = b0.shape.faces().iter().enumerate().filter(|(_, f)| f.face_plane().ok().flatten().is_some_and(|p| p.normal.dot(DVec3::Z) > 0.999)).map(|(i, _)| Reference::Face((*b0.faces[i]).clone())).collect();
        assert_eq!(tops.len(), 2);
        let side = face_with_normal(b0, DVec3::Y);
        let line = edge_near(b0, DVec3::new(0.0, 0.0235, 0.02));
        t.add("faceBlend", &[("side1", q(tops)), ("side2", q(vec![side])), ("radius", e(radius)), ("tangentHoldLines", b(hold)), ("tangentEdges", q(vec![line]))]);
        let res = t.ok();
        let v = total_volume(&res.context) * 1e9;
        // (Live's held blend removes 0.14 mm³ more than circles at every x would: (1 − π/4)∫d² = 922.79 mm³.)
        out.push(format!("r {radius} hold {hold}: {v:.4} mm³ (live {live}), {} faces (live {faces})", res.context.bodies[0].faces.len()));
        if (v - live).abs() >= 0.5 || res.context.bodies[0].faces.len() != faces {
            panic!("{out:#?}");
        }
    }
}

/// A stadium-shaped plate (sides 60 long, ends R 25, 20 high) with a stadium pocket inset 8 mm (5 deep): a face blend
/// from its top to its walls held by the pocket's rim (a hold line on the top's boundary with another face, as
/// c2-variable-fillet-faceblend's) takes the whole top, a round of 8 all round. One blend face per rim edge and wall, as
/// live's; the volume a corner of 8 less its quarter circle swept along the walls (Pappus round the ends).
#[test]
fn a_face_blend_held_by_a_pockets_rim_takes_the_whole_top() {
    let slot = |r: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        let p = [DVec2::new(-0.03, -r), DVec2::new(0.03, -r), DVec2::new(0.03, r), DVec2::new(-0.03, r)];
        let pts: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
        let (c1, c2) = (sk.add_point(DVec2::new(0.03, 0.0)), sk.add_point(DVec2::new(-0.03, 0.0)));
        sk.add_line_between(pts[0], pts[1]).unwrap();
        sk.add_arc_between(c1, pts[1], pts[2]).unwrap();
        sk.add_line_between(pts[2], pts[3]).unwrap();
        sk.add_arc_between(c2, pts[3], pts[0]).unwrap();
        sk
    };
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), slot(0.025));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "20 mm", "NEW");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(pl), slot(0.017));
    let r = t.regions(s)[0].clone();
    let pocket = t.extrude(r, "5 mm", "REMOVE");
    t.set(pocket, "oppositeDirection", b(true));
    let res = t.ok();
    let b0 = &res.context.bodies[0];
    let (top, wall) = (face_with_normal(b0, DVec3::Z), face_with_normal(b0, -DVec3::Y));
    // (By each edge's middle point: the pocket's end arcs share their chords' middles with the plate's.)
    let rim: Vec<Reference> = [DVec3::new(0.0, -0.017, 0.02), DVec3::new(0.0, 0.017, 0.02), DVec3::new(0.047, 0.0, 0.02), DVec3::new(-0.047, 0.0, 0.02)]
        .into_iter()
        .map(|p| {
            let edges = b0.shape.edges();
            let mid = |e: &noshape_kernel::Shape| e.edge_info().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param))).map_or(f64::INFINITY, |m| m.distance(p));
            let i = (0..edges.len()).min_by(|&a, &b| mid(&edges[a]).total_cmp(&mid(&edges[b]))).unwrap();
            Reference::Edge((*b0.edges[i]).clone())
        })
        .collect();
    t.add("faceBlend", &[("side1", q(vec![top])), ("side2", q(vec![wall])), ("radius", e("20 mm")), ("propagation", b(true)), ("propagationType", en("TANGENT")), ("tangentHoldLines", b(true)), ("tangentEdges", q(rim))]);
    let res = t.ok();
    let (d, rr) = (0.008, 0.025);
    let corner = d * d * (1.0 - PI / 4.0);
    let c = d * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI);
    let plate = 0.06 * 2.0 * rr * 0.02 + PI * rr * rr * 0.02 - (0.06 * 2.0 * 0.017 + PI * 0.017f64.powi(2)) * 0.005;
    let want = plate - corner * (2.0 * 0.06 + 2.0 * PI * (rr - c));
    let v = total_volume(&res.context);
    assert!(near(v, want, 2e-4), "{} mm³, want {}", v * 1e9, want * 1e9);
    assert_eq!(res.context.bodies[0].faces.len(), 14);
}

/// Live 2306 A–C: a 40 × 30 × 20 block, Face blend R 4 from its top (side 1) to its front (side 2). Adjacent
/// propagation (or Custom past 90°) walks round all four top edges; Tangent or Custom 45° only the front one.
/// Detached leaves the block and adds the blend as a surface; attached Long / No trim are refused.
#[test]
fn face_blend_propagation_detach_and_trim_as_live() {
    let run = |extra: Vec<(&str, ParamValue)>| {
        let mut t = T::new();
        t.block(-0.02, -0.015, 0.02, 0.015, "20 mm");
        let res = t.ok();
        let b0 = &res.context.bodies[0];
        let mut params = vec![("side1", q(vec![face_with_normal(b0, DVec3::Z)])), ("side2", q(vec![face_with_normal(b0, -DVec3::Y)])), ("radius", e("4 mm"))];
        params.extend(extra);
        t.add("faceBlend", &params);
        t.regen()
    };
    let solid = |res: &RegenResult| {
        let st = res.display.features.last().unwrap();
        assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
        let b = &res.context.bodies[0];
        (b.shape.volume().unwrap() * 1e9, b.faces.len())
    };
    let near_mm3 = |(v, faces): (f64, usize), want: f64, want_faces: usize| (v - want).abs() < 1e-3 && faces == want_faces;
    let prop = |kind: &str| vec![("propagation", b(true)), ("propagationType", en(kind))];
    for (what, extra, want, faces) in [
        ("tangent", prop("TANGENT"), 23862.6548, 7),
        ("adjacent", prop("ADJACENT"), 23543.8346, 10),
        ("custom 45", [prop("CUSTOM"), vec![("propagationAngle", e("45 deg"))]].concat(), 23862.6548, 7),
        ("custom 95", [prop("CUSTOM"), vec![("propagationAngle", e("95 deg"))]].concat(), 23543.8346, 10),
        ("short", vec![("trim", en("SHORT"))], 23862.6548, 7),
    ] {
        let got = solid(&run(extra));
        assert!(near_mm3(got, want, faces), "{what}: {got:?}, live {want} mm³ {faces} faces");
    }
    for trim in ["LONG", "NO_TRIM"] {
        let res = run(vec![("trim", en(trim))]);
        let st = res.display.features.last().unwrap();
        assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Cannot attach long and no-trim blends to solid parts.")), "{trim}");
        assert_eq!(st.faulty, vec!["side1".to_string(), "side2".to_string()], "{trim}: live marks both sides");
    }
    let res = run(vec![("detach", b(true))]);
    assert!(near_mm3(solid(&res), 24000.0, 6), "detached: the block stays");
    let sheet = &res.context.bodies[1];
    assert_eq!(sheet.kind, noshape_model::display::BodyKind::Surface);
    assert_eq!(sheet.faces.len(), 1);
    assert!((sheet.shape.area().unwrap() * 1e6 - 251.3274).abs() < 1e-3, "{}", sheet.shape.area().unwrap() * 1e6);
    // No trim runs on past both ends by the radius: x −24…24.
    let res = run(vec![("detach", b(true)), ("trim", en("NO_TRIM"))]);
    let sheet = &res.context.bodies[1].shape;
    let bb = sheet.bounding_box(true).unwrap();
    assert!((sheet.area().unwrap() * 1e6 - 301.5929).abs() < 1e-3 && (bb.min.x + 0.024).abs() < 1e-6 && (bb.max.x - 0.024).abs() < 1e-6, "{} {bb:?}", sheet.area().unwrap() * 1e6);
}

/// Live 2306 D / 2321: Face blend R 5 between two Extrude Surface walls 20 up (wall 1 (0,0)-(40,0), normal -y; wall 2
/// (0,0)-(0,30) touching it or (5,5)-(5,30) apart, normal +x): one sheet, each wall trimmed at the round, or live's
/// direction errors. Areas in mm².
#[test]
fn a_face_blend_between_two_surface_walls_as_live() {
    let run = |wall2: [(f64, f64); 2], flips: [bool; 2]| {
        let mut t = T::new();
        let mut walls = Vec::new();
        for [a, b] in [[(0.0, 0.0), (40.0, 0.0)], wall2] {
            let mut sk = noshape_sketch::Sketch::new();
            let ln = sk.add_line(DVec2::new(a.0, a.1) * 1e-3, DVec2::new(b.0, b.1) * 1e-3);
            let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
            t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: ln.0 }])), ("depth", e("20 mm"))]);
            let res = t.ok();
            let body = res.context.bodies.last().unwrap();
            walls.push((Reference::Face((*body.faces[0]).clone()), body.shape.faces()[0].face_plane().unwrap().unwrap().normal));
        }
        assert!(walls[0].1.dot(-DVec3::Y) > 0.999 && walls[1].1.dot(DVec3::X) > 0.999, "the walls' normals as live's: {:?}", (walls[0].1, walls[1].1));
        t.add("faceBlend", &[("side1", q(vec![walls[0].0.clone()])), ("side2", q(vec![walls[1].0.clone()])), ("radius", e("5 mm")), ("flipSide1", b(flips[0])), ("flipSide2", b(flips[1]))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap();
        match st.status {
            FeatureStatus::Ok => {
                assert_eq!(res.context.bodies.len(), 1);
                let sheet = &res.context.bodies[0].shape;
                Ok((sheet.faces().len(), sheet.area().unwrap() * 1e6))
            }
            _ => Err(st.message.clone().unwrap_or_default()),
        }
    };
    let touching = [(0.0, 0.0), (0.0, 30.0)];
    let apart = [(5.0, 5.0), (5.0, 30.0)];
    let bad = |m: &str| Err::<(usize, f64), String>(m.to_string());
    for (what, wall2, flips, want) in [
        ("touching", touching, [false, false], bad("Side 1 direction is invalid.")),
        ("touching flip 2", touching, [false, true], bad("Both side 1 and side 2 directions are invalid.")),
        ("touching both", touching, [true, true], bad("Side 2 direction is invalid.")),
        ("touching flip 1", touching, [true, false], Ok((3, 1357.0796))),
        ("apart", apart, [false, false], Ok((3, 1257.0796))),
        ("apart flip 1", apart, [true, false], bad("Both side 1 and side 2 directions are invalid.")),
        ("apart both", apart, [true, true], bad("Both side 1 and side 2 directions are invalid.")),
        ("apart flip 2", apart, [false, true], Ok((2, 657.0796))),
    ] {
        let got = run(wall2, flips);
        let same = match (&got, &want) {
            (Ok((f, a)), Ok((wf, wa))) => f == wf && (a - wa).abs() < 1e-3,
            (Err(m), Err(w)) => m == w,
            _ => false,
        };
        assert!(same, "{what}: {got:?}, live {want:?}");
    }
}

/// Live 2325 A-C. A 40 × 20 × 10 block, variable fillet (default 2 mm) on its top front edge: a vertex setting off the
/// chain warns and fillets at the default; a point at radius 0 fails; the closed top loop with one vertex setting
/// warns and fillets constant; end settings at the default are a plain cylinder. B: Face blend side 1 the front, side 2
/// the top, Adjacent: the front's four edges. C: one Fillet R 6 over two parts, one too thin for it: both filleted.
#[test]
fn variable_fillet_messages_and_fillets_over_two_parts_as_live() {
    let block = || {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        let res = t.ok();
        (t, res.context.bodies[0].clone())
    };
    let vertex = |body: &Body, p: DVec3| {
        let vi = body.shape.vertices().iter().position(|v| v.vertex_point().is_ok_and(|q| q.distance(p) < 1e-9)).expect("vertex");
        Reference::Vertex((*body.vertices[vi]).clone())
    };
    let row = |v: Reference, r: &str| {
        let mut p = ParamValues::default();
        p.set("vertex", q(vec![v]));
        p.set("vertexRadius", e(r));
        p
    };
    let front_top = DVec3::new(0.02, 0.0, 0.01);
    let run = |edges: Vec<Reference>, rows: Vec<ParamValues>, points: Vec<ParamValues>, mut t: T| {
        t.add("fillet", &[("entities", q(edges)), ("radius", e("2 mm")), ("isVariable", b(true)), ("tangentPropagation", b(false)), ("vertexSettings", ParamValue::Array(rows)), ("pointOnEdgeSettings", ParamValue::Array(points))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        let b0 = &res.context.bodies[0];
        let cylinders = b0.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).count();
        (st.status, st.message, b0.shape.volume().unwrap() * 1e9, b0.faces.len(), cylinders)
    };
    let near_mm3 = |v: f64, w: f64| (v - w).abs() < 1e-3;
    // (1) a setting on a bottom vertex.
    let (t, b0) = block();
    let (st, msg, v, faces, cyl) = run(vec![edge_near(&b0, front_top)], vec![row(vertex(&b0, DVec3::ZERO), "3 mm")], vec![], t);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Warning, Some("Some selected vertices are not on an edge chain.")));
    assert!(near_mm3(v, 7965.6637) && faces == 7 && cyl == 1, "(1) {v} {faces} {cyl}");
    // (2) a point at 0.5 with radius 0.
    let (t, b0) = block();
    let mut point = ParamValues::default();
    point.set("edge", q(vec![edge_near(&b0, front_top)]));
    point.set("edgeParameter", e("0.5"));
    point.set("pointOnEdgeRadius", e("0 mm"));
    let (st, msg, ..) = run(vec![edge_near(&b0, front_top)], vec![], vec![point], t);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Failed to fillet selections.")));
    // (2b) a point added with no Edge yet: an error with no message (live fv51-variable-point-on-edge s17).
    let (t, b0) = block();
    let mut point = ParamValues::default();
    point.set("edgeParameter", e("0.5"));
    point.set("pointOnEdgeRadius", e("2 mm"));
    let (st, msg, ..) = run(vec![edge_near(&b0, front_top)], vec![], vec![point], t);
    assert_eq!((st, msg.as_deref().unwrap_or_default()), (FeatureStatus::Error, ""));
    // (3) the closed top loop with one vertex setting.
    let (t, b0) = block();
    let top: Vec<Reference> = [DVec3::new(0.02, 0.0, 0.01), DVec3::new(0.04, 0.01, 0.01), DVec3::new(0.02, 0.02, 0.01), DVec3::new(0.0, 0.01, 0.01)].into_iter().map(|p| edge_near(&b0, p)).collect();
    let (st, msg, v, faces, cyl) = run(top, vec![row(vertex(&b0, DVec3::new(0.0, 0.0, 0.01)), "3 mm")], vec![], t);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Warning, Some("At least two vertices need to be selected for variable fillet on closed edge chains.")));
    assert!(near_mm3(v, 7900.0589) && faces == 10 && cyl == 4, "(3) {v} {faces} {cyl}");
    // (4) both ends at the default.
    let (t, b0) = block();
    let rows = vec![row(vertex(&b0, DVec3::new(0.0, 0.0, 0.01)), "2 mm"), row(vertex(&b0, DVec3::new(0.04, 0.0, 0.01)), "2 mm")];
    let (st, _, v, faces, cyl) = run(vec![edge_near(&b0, front_top)], rows, vec![], t);
    assert!(st == FeatureStatus::Ok && near_mm3(v, 7965.6637) && faces == 7 && cyl == 1, "(4) {st:?} {v} {faces} {cyl}");
    // B: the front as side 1, the top as side 2, Adjacent.
    let mut t = T::new();
    t.block(-0.02, -0.015, 0.02, 0.015, "20 mm");
    let res = t.ok();
    let b0 = &res.context.bodies[0];
    t.add("faceBlend", &[("side1", q(vec![face_with_normal(b0, -DVec3::Y)])), ("side2", q(vec![face_with_normal(b0, DVec3::Z)])), ("radius", e("4 mm")), ("propagation", b(true)), ("propagationType", en("ADJACENT"))]);
    let res = t.ok();
    let v = res.context.bodies[0].shape.volume().unwrap() * 1e9;
    assert!(near_mm3(v, 23612.5068) && res.context.bodies[0].faces.len() == 10, "B {v} {}", res.context.bodies[0].faces.len());
    // C: R 6 on the top front edge of a 10 mm and a 5 mm block.
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    t.block(0.04, 0.0, 0.06, 0.02, "5 mm");
    let res = t.ok();
    let edges = vec![edge_near(&res.context.bodies[0], DVec3::new(0.01, 0.0, 0.01)), edge_near(&res.context.bodies[1], DVec3::new(0.05, 0.0, 0.005))];
    t.add("fillet", &[("entities", q(edges)), ("radius", e("6 mm"))]);
    let res = t.ok();
    let got: Vec<(f64, usize)> = res.context.bodies.iter().map(|b| (b.shape.volume().unwrap() * 1e9, b.faces.len())).collect();
    assert!(got.len() == 2 && near_mm3(got[0].0, 3845.4867) && got[0].1 == 7 && near_mm3(got[1].0, 1846.0446) && got[1].1 == 6, "C {got:?}");
}

/// Live 2333: Face blend's checks (std's checkParameters) in std's order, each an error with the part unchanged. Block
/// A 40 × 30 × 20 at the origin, block B 20 × 20 × 20 at x 60; R 4, side 1 A's top, side 2 A's front unless told.
#[test]
fn face_blend_checks_as_live() {
    let top = |body: &Body| face_with_normal(body, DVec3::Z);
    let front = |body: &Body| face_with_normal(body, -DVec3::Y);
    type Case = fn(&Body, &Body) -> Vec<(&'static str, ParamValue)>;
    let cases: Vec<(Case, &str)> = vec![
        (|a, b| vec![("side1", q(vec![face_with_normal(a, DVec3::Z), face_with_normal(b, DVec3::Z)]))], "Side 1 faces are from different bodies."),
        (|a, b| vec![("side2", q(vec![face_with_normal(a, -DVec3::Y), face_with_normal(b, -DVec3::Y)]))], "Side 2 faces are from different bodies."),
        (|_, _| vec![("crossSection", en("SWEPT_PROFILE"))], "Select spine of blend."),
        (|a, _| vec![("crossSection", en("SWEPT_PROFILE")), ("spine", q(vec![edge_near(a, DVec3::new(0.02, 0.0, 0.02))])), ("propagation", b(true)), ("propagationType", en("TANGENT"))], "Spine face blends are incompatible with tangent propagation."),
        (|a, _| vec![("crossSection", en("SWEPT_PROFILE")), ("spine", q(vec![edge_near(a, DVec3::new(0.02, 0.0, 0.02))])), ("propagation", b(true)), ("propagationType", en("CUSTOM")), ("propagationAngle", e("0 deg"))], "Spine face blends with propagation require a non-zero propagation angle."),
        (|a, _| vec![("blendControlType", en("WIDTH")), ("width", e("6 mm")), ("tangentHoldLines", b(true)), ("tangentEdges", q(vec![edge_near(a, DVec3::new(0.02, 0.0, 0.02))]))], "Face blend with width control type cannot have hold lines or cliff edges."),
        (|a, _| vec![("tangentHoldLines", b(true)), ("tangentEdges", q(vec![edge_near(a, DVec3::new(0.02, 0.03, 0.0))]))], "Hold lines and cliff edges must belong to a wall."),
    ];
    for (extra, want) in cases {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.03, "20 mm");
        t.block(0.06, 0.0, 0.08, 0.02, "20 mm");
        let res = t.ok();
        let (block_a, block_b) = (&res.context.bodies[0], &res.context.bodies[1]);
        let mut params: Vec<(&str, ParamValue)> = vec![("side1", q(vec![top(block_a)])), ("side2", q(vec![front(block_a)])), ("radius", e("4 mm"))];
        for (k, v) in extra(block_a, block_b) {
            params.retain(|(p, _)| *p != k);
            params.push((k, v));
        }
        t.add("faceBlend", &params);
        let res = t.regen();
        let st = res.display.features.last().unwrap();
        assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some(want)));
        assert!(near(res.context.bodies[0].shape.volume().unwrap(), 0.04 * 0.03 * 0.02, 1e-9));
    }
}

/// Two distances on pins from one extrude measure Distance 1 from each pin's own sides (live c2-fan-blade-sweep's
/// connector: four 0.7 mm pins, Chamfer 1 0.4 / 0.2 mm, 0.4 down each pin's sides; with it on a pin's top two
/// opposite chamfers need 0.8 mm of a 0.7 mm top and fail). Two 0.7 mm pins 2 mm up out of a plate.
#[test]
fn two_distance_chamfers_on_pins_of_one_extrude_measure_from_each_pins_sides() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.01, 0.005, "2 mm");
    let mut sk = noshape_sketch::Sketch::new();
    for x in [0.002, 0.006] {
        let c = [DVec2::new(x, 0.002), DVec2::new(x + 0.0007, 0.002), DVec2::new(x + 0.0007, 0.0027), DVec2::new(x, 0.0027)];
        let pts: Vec<_> = c.iter().map(|q| sk.add_point(*q)).collect();
        for i in 0..4 {
            sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
        }
    }
    let up = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("2 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(up), sk);
    let res = t.regen();
    let sketch = res.display.sketches.iter().find(|x| x.feature == s).unwrap();
    let regions: Vec<Reference> = sketch.regions.iter().filter(|r| (r.area - 0.49e-6).abs() < 1e-9).map(|r| Reference::SketchRegion { sketch: s, key: r.key.clone() }).collect();
    assert_eq!(regions.len(), 2);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("2 mm")), ("operationType", en("ADD")), ("defaultScope", b(true))]);
    let res = t.ok();
    let b0 = &res.context.bodies[0];
    let before = b0.shape.volume().unwrap();
    let tops: Vec<Reference> = b0.shape.faces().iter().enumerate().filter(|(_, f)| f.face_plane().ok().flatten().is_some_and(|p| (p.origin.z - 0.004).abs() < 1e-9 && p.normal.z.abs() > 0.999)).map(|(i, _)| Reference::Face((*b0.faces[i]).clone())).collect();
    assert_eq!(tops.len(), 2);
    t.add("chamfer", &[("entities", q(tops)), ("chamferType", en("TWO_OFFSETS")), ("width1", e("0.4 mm")), ("width2", e("0.2 mm")), ("tangentPropagation", b(true))]);
    let res = t.ok();
    let removed = (before - res.context.bodies[0].shape.volume().unwrap()) * 1e9;
    let per_pin = 0.5 * 0.2 * 0.4 * 4.0 * (0.7 - 2.0 * 0.2 / 3.0);
    assert!((removed - 2.0 * per_pin).abs() < 1e-6, "{removed} mm³, want {}", 2.0 * per_pin);
}

/// A picked face's fillet leaves the face's tangent edges alone (live 2202: cf-surface-pattern's Fillet 1 blends the
/// picked top's sharp edges, not its 0° edge to the cut face): a block's top, one of its edges already rounded 3 mm,
/// filleted 1 mm as a face. The 3 mm round stays (its edge with the top was a fillet of a smooth edge: OCCT fails).
#[test]
fn a_picked_faces_fillet_leaves_its_tangent_edges() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.04, 0.02, 0.02));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("3 mm"))]);
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    t.add("fillet", &[("entities", q(vec![top])), ("radius", e("1 mm")), ("tangentPropagation", b(false))]);
    let res = t.ok();
    let rounds: Vec<f64> = res.context.bodies[0].shape.faces().iter().filter_map(|f| match f.face_surface() {
        Ok(noshape_kernel::Surface::Cylinder { radius, .. }) => Some(radius),
        _ => None,
    }).collect();
    assert!(rounds.iter().any(|r| (r - 0.003).abs() < 1e-9), "{rounds:?}");
    assert!(rounds.iter().any(|r| (r - 0.001).abs() < 1e-9), "{rounds:?}");
}

#[test]
fn modify_fillet_radius_and_remove() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.04, 0.02, 0.02));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("3 mm"))]);
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    let fillet_face = b.faces.iter().enumerate().find(|(i, _)| b.shape.faces()[*i].face_plane().unwrap().is_none()).map(|(_, n)| Reference::Face((**n).clone())).unwrap();
    let m = t.add("modifyFillet", &[("faces", q(vec![fillet_face.clone()])), ("radius", e("6 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 7);
    let removed = 0.04 * 0.04 * 0.02 - total_volume(&res.context);
    assert!(near(removed, (1.0 - PI / 4.0) * 0.006f64.powi(2) * 0.04, 1e-3), "{removed}");
    // The new fillet face keeps the original name.
    assert!(res.context.bodies[0].find_faces(match &fillet_face {
        Reference::Face(n) => n,
        _ => unreachable!(),
    })
    .len()
        == 1);
    t.set(m, "modifyFilletType", en("REMOVE_FILLET"));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 6);
    assert!(near(total_volume(&res.context), 0.04 * 0.04 * 0.02, 1e-6));
}

#[test]
fn empty_features_fail_clearly() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    t.add("bodyDraft", &[]);
    t.add("replaceFace", &[]);
    let res = t.regen();
    // Live "psb (10-24 g)" E1.
    assert_eq!(res.display.features[2].status, FeatureStatus::Error);
    assert_eq!(res.display.features[2].message.as_deref(), Some("Select parts to draft."));
    assert_eq!(res.display.features[3].status, FeatureStatus::Error);
}

// ------------------------------------------------------------------ split

#[test]
fn split_part_by_plane() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.1, 0.04, "20 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
    let sp = t.add("splitPart", &[("targets", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("tool", q(vec![Reference::FeaturePlane(pl)]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    // Live ("qa5 booleans"): both pieces are new parts, the front piece
    // (positive x side) first.
    let b0 = &res.context.bodies[0];
    assert!(res.context.bodies.iter().all(|b| b.id != BodyId { feature: x, index: 0 }));
    assert_eq!(b0.color, res.context.bodies[1].color, "both keep the source colour");
    assert!(near(b0.shape.volume().unwrap(), 0.07 * 0.04 * 0.02, 1e-6));
    assert!(near(res.context.bodies[1].shape.volume().unwrap(), 0.03 * 0.04 * 0.02, 1e-6));
    t.set(sp, "keepBothSides", b(false));
    t.set(sp, "keepFront", b(false));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(near(total_volume(&res.context), 0.03 * 0.04 * 0.02, 1e-6));
}

#[test]
fn split_face_with_sketch_line() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.04, "20 mm");
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    let mut sk = noshape_sketch::Sketch::new();
    let l = sk.add_line(DVec2::new(0.05, -0.01), DVec2::new(0.05, 0.05));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(vec![top])), ("faceTools", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 7);
}

/// Live ex220-two-faces: Extrude of the block's top face and then its right face fails (std extrudes along the first
/// face's normal, which the right face lies along): EXTRUDE_FAILED with Merge scope in error and the faces not (s8), Part
/// 1 unchanged. Top and bottom together don't fail.
#[test]
fn extrude_of_faces_lying_along_the_first_ones_normal_fails() {
    let run = |second: DVec3| {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
        let res = t.ok();
        let faces = vec![face_with_normal(&res.context.bodies[0], DVec3::Z), face_with_normal(&res.context.bodies[0], second)];
        t.add("extrude", &[("entities", q(faces)), ("depth", e("5 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        (st.status, st.message.unwrap_or_default(), st.faulty, st.error_refs.len(), res.context.bodies.len(), res.context.bodies[0].faces.len())
    };
    assert_eq!(run(DVec3::X), (FeatureStatus::Error, "Failed to extrude selections, check input.".to_string(), vec!["booleanScope".to_string()], 0, 1, 6));
    assert_ne!(run(-DVec3::Z).0, FeatureStatus::Error);
}

/// Live ut460-face: an Extrude of Part 2's top face Up to Part 1's side face (parallel to the direction) fails with only
/// its title red, the faces' field not (errors-1123 depth0: a failed Blind draws its region red).
#[test]
fn a_failed_up_to_face_extrude_blames_no_face() {
    let run = |up_to: bool| {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
        t.block(0.06, 0.0, 0.08, 0.02, "10 mm");
        let res = t.ok();
        let top = face_with_normal(&res.context.bodies[1], DVec3::Z);
        let side = face_with_normal(&res.context.bodies[0], DVec3::X);
        let end = if up_to { [("endBound", en("UP_TO_SURFACE")), ("endBoundEntityFace", q(vec![side]))] } else { [("endBound", en("BLIND")), ("depth", e("0 mm"))] };
        let mut params = vec![("entities", q(vec![top])), ("operationType", en("NEW"))];
        params.extend(end);
        t.add("extrude", &params);
        let st = t.regen().display.features.last().unwrap().clone();
        (st.status, st.error_refs.len())
    };
    assert_eq!(run(true), (FeatureStatus::Error, 0));
    assert_eq!(run(false), (FeatureStatus::Error, 1));
}

/// A Face split only splits faces the tool crosses fully (live depth batch 209, sp209-face-extends): Part 2's front
/// face (y 10, x 30..50) splits Part 1's right face (x 40) but crosses its top face only from x 30 to 40: INFO, the
/// top face whole.
#[test]
fn split_face_by_a_face_crossing_it_part_way_is_info() {
    let split = |normal: DVec3| {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
        t.block(0.03, 0.01, 0.05, 0.02, "15 mm");
        let res = t.ok();
        let target = face_with_normal(&res.context.bodies[0], normal);
        let tool = face_with_normal(&res.context.bodies[1], -DVec3::Y);
        t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(vec![target])), ("faceTools", q(vec![tool]))]);
        let res = t.ok();
        let st = res.display.features.last().unwrap().clone();
        (st.status, res.context.bodies[0].faces.len())
    };
    assert_eq!(split(DVec3::X), (FeatureStatus::Ok, 7));
    assert_eq!(split(DVec3::Z), (FeatureStatus::Info, 6));
}

/// A curve over one of the target faces only splits that one (c2-hunting-knife's Split 3, live OK): a slot's two
/// round ends, a Front line at z 5 over the right one (x 25..40) projected along the sketch normal: the right end
/// splits in two (7 faces), the miss on the left end is no error.
#[test]
fn split_face_curve_over_one_of_the_faces() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let (r, l) = (0.03, 0.0);
    sk.add_line(DVec2::new(l, 0.005), DVec2::new(r, 0.005));
    sk.add_line(DVec2::new(l, -0.005), DVec2::new(r, -0.005));
    sk.add_arc(DVec2::new(r, 0.0), DVec2::new(r, -0.005), DVec2::new(r, 0.005));
    sk.add_arc(DVec2::new(l, 0.0), DVec2::new(l, 0.005), DVec2::new(l, -0.005));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = t.regions(s)[0].clone();
    t.extrude(region, "10 mm", "NEW");
    let res = t.ok();
    let body = &res.context.bodies[0];
    let ends: Vec<Reference> = body.shape.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).map(|(i, _)| Reference::Face((*body.faces[i]).clone())).collect();
    assert_eq!(ends.len(), 2);
    let mut tool = noshape_sketch::Sketch::new();
    let line = tool.add_line(DVec2::new(0.025, 0.005), DVec2::new(0.04, 0.005));
    let ts = t.sketch(Reference::Plane(DatumPlane::Front), tool);
    t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(ends)), ("faceTools", q(vec![Reference::SketchEntity { sketch: ts, entity: line.0 }]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].shape.faces().len(), 7);
}

/// Normal to target splits only the picked face, not the coplanar ones the line runs on over (live
/// c2-cov2-transform-curvepattern-split-moveface-draft-loft's Split face normal to target on face: a top face split in
/// two halves, a line across both splits the picked half: 8 faces, 18 edges, 12 vertices).
#[test]
fn split_face_normal_to_target_splits_only_the_picked_face() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "20 mm");
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    let line = |t: &mut T, a: DVec2, b: DVec2| {
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(a, b).0;
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        Reference::SketchEntity { sketch: s, entity: l }
    };
    let across = line(&mut t, DVec2::new(-0.005, 0.01), DVec2::new(0.045, 0.01));
    let split = |t: &mut T, face: Reference, tool: Reference| {
        t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(vec![face])), ("faceTools", q(vec![tool])), ("projectionType", en("NORMAL_TO_TARGET"))]);
    };
    split(&mut t, top, across);
    let res = t.ok();
    let body = &res.context.bodies[0];
    let half = body.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| near(c.z, 0.02, 1e-9) && c.y > 0.01)).unwrap();
    let half = Reference::Face((*body.faces[half]).clone());
    let down = line(&mut t, DVec2::new(0.02, -0.005), DVec2::new(0.02, 0.025));
    split(&mut t, half, down);
    let res = t.ok();
    let shape = &res.context.bodies[0].shape;
    assert_eq!((shape.faces().len(), shape.edges().len(), shape.vertices().len()), (8, 18, 12));
}

// ------------------------------------------------------------------ patterns

fn x_axis_dir() -> Reference {
    Reference::Plane(DatumPlane::Right)
}

/// A hole's face as a circular pattern's axis: evAxis follows the face's sense, against the hole's surface frame (live
/// c2-opt-pattern-skip-centred: a hole cut up from Top through all, frame (0, 0, -1), evAxis (0, 0, +1)), so index 1
/// sits 60° counter-clockwise from the seed seen from above.
#[test]
fn a_circular_pattern_about_a_hole_turns_as_live() {
    let mut t = T::new();
    let (_, plate) = t.block(0.0, 0.0, 0.1, 0.06, "5 mm");
    let top = Reference::Plane(DatumPlane::Top);
    let s = t.sketch(top.clone(), circle(DVec2::new(0.088, 0.015), 0.003));
    let hole = t.regions(s).pop().unwrap();
    t.add("extrude", &[("entities", q(vec![hole])), ("operationType", en("REMOVE")), ("defaultScope", b(true)), ("endBound", en("THROUGH_ALL"))]);
    let s = t.sketch(top, circle(DVec2::new(0.088, 0.024), 0.0015));
    let pin = t.regions(s).pop().unwrap();
    let pin = t.extrude(pin, "8 mm", "NEW");
    let res = t.ok();
    let body = res.context.bodies.iter().find(|x| x.id.feature == plate).unwrap();
    let side = body.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).expect("the hole's face");
    let axis = Reference::Face((*body.faces[side]).clone());
    let cp = t.add(
        "circularPattern",
        &[("entities", q(vec![body_ref(&BodyId { feature: pin, index: 0 })])), ("axis", q(vec![axis])), ("angle", e("60 deg")), ("instanceCount", e("2"))],
    );
    let at = |res: &RegenResult| -> Vec<DVec2> {
        let mut c: Vec<DVec2> = solids(&res.context).iter().filter(|x| x.id.feature == cp).map(|x| x.shape.centroid().unwrap().truncate()).collect();
        c.sort_by(|p, r| p.x.total_cmp(&r.x));
        c
    };
    let c = at(&t.ok());
    assert_eq!(c.len(), 1);
    assert!(c[0].distance(DVec2::new(0.088 - 0.009 * 30f64.to_radians().cos(), 0.0195)) < 1e-7, "{c:?}");
    // Centred with index 1 skipped: -1 at 30°, nothing at 150°.
    let mut item = ParamValues::default();
    item.set("index", e("1"));
    t.set(cp, "isCentered", b(true));
    t.set(cp, "skipInstances", b(true));
    t.set(cp, "skippedInstances", ParamValue::Array(vec![item]));
    let c = at(&t.ok());
    assert_eq!(c.len(), 1);
    assert!(c[0].distance(DVec2::new(0.088 + 0.009 * 30f64.to_radians().cos(), 0.0195)) < 1e-7, "{c:?}");
}

#[test]
fn linear_part_pattern_new_add_and_skip() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    let lp = t.add(
        "linearPattern",
        &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("3"))],
    );
    let res = t.ok();
    assert_eq!(solids(&res.context).len(), 3);
    assert!(near(total_volume(&res.context), 3e-6, 1e-6));
    // Skip instance 1.
    let mut item = ParamValues::default();
    item.set("index1", e("1"));
    item.set("index2", e("0"));
    t.set(lp, "skipInstances", b(true));
    t.set(lp, "skippedInstances", ParamValue::Array(vec![item]));
    let res = t.ok();
    assert_eq!(solids(&res.context).len(), 2);
    // linearPattern.fs TOGGLE_POINTS: the seed's box centre and each
    // instance's, 20 mm apart along x, instance 1 shown skipped.
    let pts = &res.display.features.last().unwrap().toggle_points;
    assert_eq!(pts.iter().map(|p| (p.index, p.seed, p.selected)).collect::<Vec<_>>(), vec![((0, 0), true, false), ((1, 0), false, true), ((2, 0), false, false)]);
    assert!(near(pts[2].pos[0] - pts[0].pos[0], 0.04, 1e-9));
    // Add with overlapping instances merges into one part.
    t.set(lp, "skipInstances", b(false));
    t.set(lp, "distance", e("5 mm"));
    t.set(lp, "operationType", en("ADD"));
    t.set(lp, "defaultScope", ParamValue::Bool(true));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(near(total_volume(&res.context), 0.02 * 0.01 * 0.01, 1e-6));
    // Add with Merge with all off and nothing in the merge scope: the instances merge with the seed (std
    // subfeatureToolsTargets; live cf-sheet-metal-hem's Derived source, Circular pattern 1).
    t.set(lp, "defaultScope", ParamValue::Bool(false));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(near(total_volume(&res.context), 0.02 * 0.01 * 0.01, 1e-6));
}

/// A part pattern of one instance still takes the seed into the merge scope's other parts (std subfeatureToolsTargets;
/// live c2-extension-spring's Linear pattern 2: one spring of both halves).
#[test]
fn a_part_pattern_of_one_merges_its_seed_as_live() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    let (_, b) = t.block(0.005, 0.0, 0.015, 0.01, "10 mm");
    let (_, c) = t.block(0.05, 0.0, 0.06, 0.01, "10 mm");
    let lp = t.add(
        "linearPattern",
        &[
            ("entities", q(vec![body_ref(&BodyId { feature: b, index: 0 })])),
            ("directionOne", q(vec![x_axis_dir()])),
            ("distance", e("20 mm")),
            ("instanceCount", e("1")),
            ("operationType", en("ADD")),
            ("defaultScope", ParamValue::Bool(true)),
        ],
    );
    let res = t.ok();
    let ids: Vec<u64> = res.context.bodies.iter().map(|x| x.id.feature.0).collect();
    assert_eq!(ids, vec![a.0, c.0], "the seed joins the part it meets, which keeps its identity");
    assert!(near(noshape_kernel::volume_properties(&res.context.bodies[0].shape).unwrap().mass, 0.015 * 0.01 * 0.01, 1e-9));
    // A seed apart from the other parts stays as it is.
    t.set(lp, "entities", q(vec![body_ref(&BodyId { feature: c, index: 0 })]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 3);
    assert_eq!(res.context.bodies[2].id.feature, c);
    // Remove: the seed cuts the parts it meets and goes.
    t.set(lp, "entities", q(vec![body_ref(&BodyId { feature: b, index: 0 })]));
    t.set(lp, "operationType", en("REMOVE"));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    assert!(near(noshape_kernel::volume_properties(&res.context.bodies[0].shape).unwrap().mass, 0.005 * 0.01 * 0.01, 1e-9));
}

/// A sheet split by a sheet across it comes apart in two (OCCT keeps the halves in one shell, joined along the cut:
/// c2-surf-workshop-manualblend's Split 1 reported "does not split"; live 2 pieces of each).
#[test]
fn a_surface_split_by_a_surface_across_it_comes_apart() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    // Front: sketch x = X, y = Z. An L sheet (one shell): z = 0 over x ±20 mm and x = 20 mm up 5 mm; a sheet x = 0,
    // z ±10 mm; all 40 mm deep.
    let a = sk.add_line(DVec2::new(-0.02, 0.0), DVec2::new(0.02, 0.0)).0;
    let c = sk.add_line(DVec2::new(0.02, 0.0), DVec2::new(0.02, 0.005)).0;
    let b = sk.add_line(DVec2::new(0.0, -0.01), DVec2::new(0.0, 0.01)).0;
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let xa = t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: a }, Reference::SketchEntity { sketch: s, entity: c }])), ("depth", e("40 mm"))]);
    let xb = t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: b }])), ("depth", e("40 mm"))]);
    t.add("splitPart", &[("targets", q(vec![body_ref(&BodyId { feature: xa, index: 0 })])), ("tool", q(vec![body_ref(&BodyId { feature: xb, index: 0 })])), ("keepTools", ParamValue::Bool(true))]);
    let res = t.ok();
    let mut areas: Vec<f64> = res.context.bodies.iter().map(|b| noshape_kernel::surface_properties(&b.shape).unwrap().mass * 1e6).collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), 3, "two pieces and the tool: {areas:?}");
    assert!(areas.iter().zip([800.0, 800.0, 1000.0]).all(|(a, b)| (a - b).abs() < 1e-6), "{areas:?}");
}

#[test]
fn circular_and_mirror_part_pattern() {
    let mut t = T::new();
    let (_, x) = t.block(0.02, -0.005, 0.03, 0.005, "10 mm");
    let id = BodyId { feature: x, index: 0 };
    let axis = edge_axis_z();
    t.add("circularPattern", &[("entities", q(vec![body_ref(&id)])), ("axis", q(vec![axis])), ("instanceCount", e("4"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 4);
    let c: DVec3 = res.context.bodies.iter().map(|b| noshape_kernel::volume_properties(&b.shape).unwrap().center).sum::<DVec3>() / 4.0;
    assert!(c.truncate().length() < 1e-9, "instances evenly around the axis: {c:?}");
    // Live (qa5 P1-13): the instances keep the seed's colour.
    let seed = res.context.bodies[0].color;
    assert!(res.context.bodies.iter().all(|b| b.color == seed), "{:?}", res.context.bodies.iter().map(|b| b.color).collect::<Vec<_>>());
    t.add("mirror", &[("entities", q(vec![body_ref(&id)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 5);
    let last = res.context.bodies.last().unwrap();
    let bb = last.shape.bounding_box(true).unwrap();
    assert!((bb.min.x + 0.03).abs() < 1e-6 && (bb.max.x + 0.02).abs() < 1e-6, "{bb:?}");
}

/// The Z axis as a direction/axis reference (Top plane normal).
fn edge_axis_z() -> Reference {
    Reference::Plane(DatumPlane::Top)
}

#[test]
fn curve_pattern_along_line() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let l = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.1, 0.0));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add(
        "curvePattern",
        &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("edges", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("instanceCount", e("5"))],
    );
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 5);
    let maxx = res.context.bodies.iter().map(|b| b.shape.bounding_box(true).unwrap().max.x).fold(0.0, f64::max);
    assert!((maxx - 0.11).abs() < 1e-6, "{maxx}");
}

/// Block with a cut cylinder pocket at (10, 10) mm, r = 3 mm, 5 mm deep.
fn pocket_setup(t: &mut T) -> (FeatureId, FeatureId, FeatureId) {
    let (s, x) = t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.01, 0.01), 0.003));
    let r = t.regions(cs)[0].clone();
    let cut = t.extrude(r, "5 mm", "REMOVE");
    t.set(cut, "oppositeDirection", b(true));
    let _ = (s, x);
    (s, x, cut)
}

#[test]
fn feature_and_face_pattern_of_pocket() {
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    let res = t.ok();
    let pocket = PI * 0.003f64.powi(2) * 0.005;
    assert!(near(0.1 * 0.02 * 0.01 - total_volume(&res.context), pocket, 1e-3));
    let fp = t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("4"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let removed = 0.1 * 0.02 * 0.01 - total_volume(&res.context);
    assert!(near(removed, 4.0 * pocket, 1e-3), "{removed}");
    // Face pattern of the pocket's faces gives the same result.
    let faces: Vec<Reference> = {
        t.ps.features.pop();
        let res = t.ok();
        let b = &res.context.bodies[0];
        b.faces.iter().filter(|n| n.creator() == Some(cut)).map(|n| Reference::Face((**n).clone())).collect()
    };
    assert_eq!(faces.len(), 2, "pocket wall + floor");
    let _ = fp;
    t.add("linearPattern", &[("patternType", en("FACE")), ("faces", q(faces)), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("30 mm")), ("instanceCount", e("2"))]);
    let res = t.ok();
    let removed = 0.1 * 0.02 * 0.01 - total_volume(&res.context);
    assert!(near(removed, 2.0 * pocket, 1e-3), "{removed}");
}

/// A face pattern whose copy would touch the part along a line with no edge there fails as live's (mistake-linear-
/// pattern-face-boss: a boss of diameter 8 copied 8 along, the two cylinders touching: a non-manifold part); 10 along,
/// the copy stands apart and the pattern works.
#[test]
fn a_face_pattern_whose_copy_touches_the_part_along_a_line_fails() {
    let mut t = T::new();
    t.block(-0.02, -0.015, 0.02, 0.015, "10 mm");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.01, 0.0), 0.004));
    let r = t.regions(s)[0].clone();
    let boss = t.extrude(r, "20 mm", "ADD");
    let res = t.ok();
    let v0 = total_volume(&res.context);
    let faces: Vec<Reference> = res.context.bodies[0].faces.iter().filter(|n| n.creator() == Some(boss)).map(|n| Reference::Face((**n).clone())).collect();
    assert_eq!(faces.len(), 2, "the boss' side and top");
    let p = t.add("linearPattern", &[("patternType", en("FACE")), ("faces", q(faces)), ("directionOne", q(vec![Reference::Plane(DatumPlane::Front)])), ("distance", e("8 mm")), ("instanceCount", e("2"))]);
    let res = t.regen();
    let f = res.display.features.last().unwrap();
    assert_eq!((&f.status, f.message.as_deref()), (&FeatureStatus::Error, Some("Failed to create pattern, check input.")));
    assert!(near(total_volume(&res.context), v0, 1e-9));
    t.set(p, "distance", e("10 mm"));
    let res = t.ok();
    let added = total_volume(&res.context) - v0;
    assert!(near(added, std::f64::consts::PI * 0.004f64.powi(2) * 0.01, 1e-6), "{added}");
}

/// A feature pattern of a Boolean subtraction repeats the pocket its tool left in the target (asm-pattern-std 36b90f's
/// Linear pattern 1 of Boolean 1, live OK; ours "Selected features do not create any geometry that may be patterned.").
#[test]
fn feature_pattern_of_a_boolean_subtraction() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.01, 0.01), 0.003));
    let r = t.regions(cs)[0].clone();
    let pin = t.extrude(r, "5 mm", "NEW");
    t.set(pin, "oppositeDirection", b(true));
    let block = Reference::Body(BodyId { feature: x, index: 0 });
    let tool = Reference::Body(BodyId { feature: pin, index: 0 });
    let cut = t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("tools", q(vec![tool])), ("targets", q(vec![block])), ("keepTools", b(true))]);
    let pocket = PI * 0.003f64.powi(2) * 0.005;
    let solid = 0.1 * 0.02 * 0.01;
    let res = t.ok();
    assert!(near(total_volume(&res.context), solid, 1e-6), "the kept pin fills the pocket");
    let lp = t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("2"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2, "the block and the kept pin");
    let removed = solid + pocket - total_volume(&res.context);
    assert!(near(removed, 2.0 * pocket, 1e-3), "{removed}");
    // That pattern re-applied 40 mm on (36b90f's Linear pattern 6 of Linear pattern 5): its copy there too, 3 pockets.
    t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(lp)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("40 mm")), ("instanceCount", e("2")), ("fullFeaturePattern", b(true))]);
    let res = t.ok();
    let removed = solid + pocket - total_volume(&res.context);
    assert!(near(removed, 3.0 * pocket, 1e-3), "{removed}");
}

/// A `w` x `h` mm rectangle round the origin, its corners rounded by `r`.
fn rounded_outline(sk: &mut noshape_sketch::Sketch, w: f64, h: f64, r: f64) {
    let (x, y) = (w / 2.0, h / 2.0);
    let ends = [(r - x, -y), (x - r, -y), (x, r - y), (x, y - r), (x - r, y), (r - x, y), (-x, y - r), (-x, r - y)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
    let centers = [(x - r, r - y), (x - r, y - r), (r - x, y - r), (r - x, r - y)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
    for i in 0..4 {
        sk.add_line(ends[2 * i], ends[2 * i + 1]);
        sk.add_arc(centers[i], ends[2 * i + 1], ends[(2 * i + 2) % 8]);
    }
}

/// A rib or a groove all round a post (or a rib all round a bore), with its foot rounded, patterned: each copy adds or
/// removes as much as the first, with Reapply features or without (a rib's copies came without their rounds, a groove's
/// not at all).
#[test]
fn a_rib_or_a_groove_all_round_patterns_with_its_rounds() {
    // The post's outline (or the bore's, in a round shaft), the ring's other one, the ring's foot on the front.
    let post = (40.0, 16.0, 2.5);
    for (op, ring, foot, bored) in [("ADD", (41.4, 17.4, 3.2), 8.0, false), ("REMOVE", (38.6, 14.6, 1.8), 7.3, false), ("ADD", (38.6, 14.6, 1.8), 8.0, true)] {
        for reapply in [true, false] {
            let mut t = T::new();
            let mut sk = noshape_sketch::Sketch::new();
            rounded_outline(&mut sk, post.0, post.1, post.2);
            if bored {
                sk.add_circle(DVec2::ZERO, 30e-3);
            }
            let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
            let body = t.regions(id).remove(0);
            t.extrude(body, "40 mm", "NEW");
            let plain = t.ok().context.bodies[0].shape.volume().unwrap();
            let level = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e("5 mm"))]);
            let mut sk = noshape_sketch::Sketch::new();
            rounded_outline(&mut sk, post.0, post.1, post.2);
            rounded_outline(&mut sk, ring.0, ring.1, ring.2);
            let id = t.sketch(Reference::FeaturePlane(level), sk);
            let region = t.regions(id).pop().unwrap();
            let ring = t.extrude(region, "1.6 mm", op);
            let one = t.ok().context.bodies[0].shape.volume().unwrap() - plain;
            assert!((one * 1e9).abs() > 50.0 && (one * 1e9).abs() < 200.0 && (one > 0.0) == (op == "ADD"), "{op}, bored {bored}: the ring {}", one * 1e9);
            let feet = [5.0, 6.6].map(|z| edge_near(&t.ok().context.bodies[0], DVec3::new(0.0, -foot, z) * 1e-3));
            let round = t.add("fillet", &[("entities", q(feet.to_vec())), ("radius", e("0.4 mm")), ("tangentPropagation", b(true)), ("allowEdgeOverflow", b(true))]);
            let first = t.ok().context.bodies[0].shape.volume().unwrap() - plain;
            let copied = [ring, round].map(Reference::Feature).to_vec();
            t.add(
                "linearPattern",
                &[
                    ("patternType", en("FEATURE")),
                    ("instanceFunction", q(copied)),
                    ("directionOne", q(vec![Reference::Plane(DatumPlane::Top)])),
                    ("distance", e("5 mm")),
                    ("instanceCount", e("5")),
                    ("fullFeaturePattern", b(reapply)),
                ],
            );
            let r = t.ok();
            let all = r.context.bodies[0].shape.volume().unwrap() - plain;
            assert_eq!(r.context.bodies.len(), 1);
            assert!(r.context.bodies[0].shape.is_valid());
            assert!((all - 5.0 * first).abs() < 1e-4 * first.abs(), "{op}, bored {bored}, reapply {reapply}: {} mm3 for five of {}", all * 1e9, first * 1e9);
            if !reapply {
                continue;
            }
            // Each copy's faces are named as the first's, but for which copy it is.
            let mut copies = std::collections::BTreeMap::<String, Vec<String>>::new();
            for name in r.context.bodies[0].faces.iter().map(|n| format!("{n:?}")) {
                let Some((_, rest)) = name.split_once("instance: ") else { continue };
                let code = rest.split(',').next().unwrap();
                copies.entry(code.to_string()).or_default().push(name.replace(&format!("instance: {code},"), "instance: _,"));
            }
            copies.values_mut().for_each(|n| n.sort());
            assert_eq!(copies.len(), 4);
            assert!(copies.values().all(|n| Some(n) == copies.values().next()), "{op}, bored {bored}: {copies:#?}");
        }
    }
}

/// A groove all round a post with its foot rounded, patterned past a pocket in the post's back, or past another part
/// standing in it: every copy as if made alone, stopping at the pocket and cutting the other part too.
#[test]
fn copies_of_a_groove_come_as_if_made_alone() {
    let groove = |t: &mut T, at: f64| {
        let level = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e(&format!("{at} mm")))]);
        let mut sk = noshape_sketch::Sketch::new();
        rounded_outline(&mut sk, 40.0, 16.0, 2.5);
        rounded_outline(&mut sk, 38.6, 14.6, 1.8);
        let id = t.sketch(Reference::FeaturePlane(level), sk);
        let region = t.regions(id).pop().unwrap();
        let ring = t.extrude(region, "1.6 mm", "REMOVE");
        let feet = [at, at + 1.6].map(|z| edge_near(&t.ok().context.bodies[0], DVec3::new(0.0, -7.3, z) * 1e-3));
        let round = t.add("fillet", &[("entities", q(feet.to_vec())), ("radius", e("0.4 mm")), ("tangentPropagation", b(true)), ("allowEdgeOverflow", b(true))]);
        [ring, round]
    };
    let post = |behind: f64, op: &str| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        rounded_outline(&mut sk, 40.0, 16.0, 2.5);
        let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let body = t.regions(id).remove(0);
        t.extrude(body, "40 mm", "NEW");
        let level = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e("18 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        let c = [(-6.0, behind), (6.0, behind), (6.0, 12.0), (-6.0, 12.0)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
        for i in 0..4 {
            sk.add_line(c[i], c[(i + 1) % 4]);
        }
        let id = t.sketch(Reference::FeaturePlane(level), sk);
        let region = t.regions(id).remove(0);
        t.extrude(region, "10 mm", op);
        t
    };
    for (behind, op) in [(5.0, "REMOVE"), (7.5, "NEW")] {
        let mut alone = post(behind, op);
        for at in [5.0, 10.0, 15.0, 20.0, 25.0, 30.0] {
            groove(&mut alone, at);
        }
        let mut t = post(behind, op);
        let seeds = groove(&mut t, 5.0);
        t.add(
            "linearPattern",
            &[
                ("patternType", en("FEATURE")),
                ("instanceFunction", q(seeds.map(Reference::Feature).to_vec())),
                ("directionOne", q(vec![Reference::Plane(DatumPlane::Top)])),
                ("distance", e("5 mm")),
                ("instanceCount", e("6")),
                ("fullFeaturePattern", b(true)),
            ],
        );
        let (got, want) = (t.ok().context, alone.ok().context);
        assert_eq!(got.bodies.len(), want.bodies.len());
        for (got, want) in got.bodies.iter().zip(want.bodies.iter()) {
            assert!(got.shape.is_valid());
            assert_eq!(got.faces.len(), want.faces.len(), "{op}");
            let (got, want) = (got.shape.volume().unwrap(), want.shape.volume().unwrap());
            assert!((got - want).abs() * 1e9 < 1e-3, "{op}: {} mm3, made one by one {}", got * 1e9, want * 1e9);
        }
    }
}

/// A round (or a chamfer) of one edge, the next side turned 1.5 to 7 degrees away: with tangent propagation or without it runs
/// straight on past the corner and that side cuts it off, the next edge left sharp (live hm1227-asm-mc-spline-sides, two
/// spline sides meeting at 2.94 degrees; OCCT rounded the next edge too up to 5.7 degrees). Turned out of the part (a negative
/// angle) that side, carried back, cuts the round off (live corner-1227: 3 degrees, at the top 38.162 mm before the corner).
#[test]
fn a_round_stops_at_a_slight_corner_beside_an_edge_left_out() {
    let blend = |t: &mut T, kind: &str, at: DVec3, propagation: bool| {
        let edge = edge_near(&t.ok().context.bodies[0], at);
        t.add(kind, &[("entities", q(vec![edge])), (if kind == "fillet" { "radius" } else { "width" }, e("2 mm")), ("tangentPropagation", b(propagation))]);
        let body = t.ok().context.bodies[0].clone();
        assert!(body.shape.is_valid());
        body
    };
    for (kind, angle, propagation) in [("fillet", 1.5f64, false), ("fillet", 3.0, false), ("fillet", 3.0, true), ("fillet", 5.0, false), ("fillet", 7.0, true), ("chamfer", 3.0, false), ("chamfer", 3.0, true), ("fillet", -1.5, false), ("fillet", -3.0, false), ("fillet", -3.0, true), ("fillet", -5.0, false), ("fillet", -7.0, true), ("chamfer", -3.0, false)] {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let (sin, cos) = angle.to_radians().sin_cos();
        let end = 40.0 + 30.0 * cos;
        let corners = [(0.0, 0.0), (40.0, 0.0), (end, 30.0 * sin), (end, 40.0), (0.0, 40.0)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
        for i in 0..5 {
            sk.add_line(corners[i], corners[(i + 1) % 5]);
        }
        let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = t.regions(id).pop().unwrap();
        t.extrude(region, "20 mm", "NEW");
        let side = |b: &Body| {
            let q = DVec3::new(40.0 + 15.0 * cos, 15.0 * sin, 10.0) * 1e-3;
            let i = b.shape.faces().iter().position(|f| f.contains_point(q, 1e-7).unwrap_or(false)).unwrap();
            b.faces[i].clone()
        };
        let next = side(&t.ok().context.bodies[0]);
        let block = t.ok().context.bodies[0].shape.volume().unwrap();
        let body = blend(&mut t, kind, DVec3::new(20.0, 0.0, 20.0) * 1e-3, propagation);
        // At `y` in from the front the section takes `h` off the top, as far as the next side (or the block's end).
        let taken: f64 = (0..2000)
            .map(|i| {
                let y = (i as f64 + 0.5) * 1e-3;
                let h = if kind == "fillet" { 2.0 - (4.0 - (2.0 - y).powi(2)).sqrt() } else { 2.0 - y };
                h * 1e-3 * end.min(40.0 + y * cos / sin).max(0.0)
            })
            .sum();
        let off = (block - body.shape.volume().unwrap()) * 1e9;
        assert!((off - taken).abs() < 1e-2, "{kind} at {angle} degrees: {off} mm3 taken, {taken} expected");
        assert_eq!(body.shape.faces().len(), 8, "{kind} at {angle} degrees");
        assert_eq!(side(&body), next, "{kind} at {angle} degrees: the next side is no longer the same face");
        if (angle, kind) == (-3.0, "fillet") {
            let end = DVec3::new(40.0 - 2.0 / 3f64.to_radians().tan(), 2.0, 20.0) * 1e-3;
            assert!(body.shape.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| p.distance(end) < 1e-7)));
        }
    }
    // Two spline sides that meet at 2.94 degrees: the second one's far upright edge keeps its 20 mm.
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    sk.add_fit_spline(&[p(0.0, 0.0), p(20.0, -10.0), p(40.0, 0.0)]).unwrap();
    sk.add_fit_spline(&[p(40.0, 30.0), p(52.0, 15.0), p(40.0, 0.0)]).unwrap();
    sk.add_line(p(40.0, 30.0), p(0.0, 30.0));
    sk.add_line(p(0.0, 30.0), p(0.0, 0.0));
    let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = t.regions(id).pop().unwrap();
    t.extrude(region, "20 mm", "NEW");
    let front = edge_near(&t.ok().context.bodies[0], DVec3::new(20.0, 0.0, 20.0) * 1e-3);
    t.add("fillet", &[("entities", q(vec![front])), ("radius", e("2 mm")), ("tangentPropagation", b(false))]);
    let body = t.ok().context.bodies[0].clone();
    assert!(body.shape.is_valid());
    let upright = DVec3::new(40.0, 30.0, 10.0) * 1e-3;
    assert!(body.shape.edges().iter().any(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5).distance(upright) < 1e-6)));
}

/// The four edges of a narrow face between a 25 degree tip and a blunt inward edge, 0.5 mm (live hm1228-fillet-tipface,
/// REST: 2119.1548 mm³, 12 faces; the fillet failed): the tip's round and the face's end rounds meet in mitres.
#[test]
fn a_narrow_face_at_a_sharp_tip_is_rounded_all_round() {
    let corners = [(0.0, 0.0), (3.408484, 1.603911), (20.55183, 11.904672), (20.55183, 0.0)].map(|p| DVec2::new(p.0, p.1));
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    for i in 0..4 {
        sk.add_line(corners[i] * 1e-3, corners[(i + 1) % 4] * 1e-3);
    }
    let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = t.regions(id).pop().unwrap();
    t.extrude(region, "18 mm", "NEW");
    let body = t.ok().context.bodies[0].clone();
    let edge = |p: DVec2, z: f64| edge_near(&body, DVec3::new(p.x, p.y, z) * 1e-3);
    let middle = (corners[0] + corners[1]) / 2.0;
    let picks = vec![edge(corners[0], 9.0), edge(corners[1], 9.0), edge(middle, 18.0), edge(middle, 0.0)];
    t.add("fillet", &[("entities", q(picks)), ("radius", e("0.5 mm")), ("tangentPropagation", b(false))]);
    let shape = &t.ok().context.bodies[0].shape;
    assert!(shape.is_valid());
    let made = (shape.volume().unwrap() * 1e9, shape.faces().len());
    assert!((made.0 - 2119.1548).abs() < 2e-3 && made.1 == 12, "{made:?}");
}

/// Rounds of a block beside a pocket whose wall is thinner than their radius: an upright corner edge and the top edge
/// it meets, alone and with the other rims, come out as the two rounds do apart, meeting in a mitre (Infento's 74d3d6
/// Fillet 10, which failed).
#[test]
fn rounds_meeting_beside_a_wall_thinner_than_their_radius_meet_in_a_mitre() {
    let block = [(11.5, 0.0), (70.0, 0.0), (70.0, 13.0), (11.5, 13.0)];
    let pocket = [(11.0, 9.339), (45.0, 9.339), (45.0, 14.0), (11.0, 14.0)];
    let made = |picks: &[(f64, f64, f64)]| {
        let mut t = extruded_both_ways(&[(DatumPlane::Front, &block, "NEW", "44 mm"), (DatumPlane::Front, &pocket, "REMOVE", "40 mm")]);
        if !picks.is_empty() {
            let body = t.ok().context.bodies[0].clone();
            let edges = picks.iter().map(|&(x, y, z)| edge_near(&body, DVec3::new(x, y, z) * 1e-3)).collect();
            t.add("fillet", &[("entities", q(edges)), ("radius", e("3 mm")), ("tangentPropagation", b(false))]);
        }
        let shape = &t.ok().context.bodies[0].shape;
        assert!(shape.is_valid());
        (shape.volume().unwrap() * 1e9, shape.faces().len())
    };
    let (upright, top) = ((11.5, -22.0, 6.5), (40.75, -22.0, 13.0));
    let below = [upright, (40.75, -22.0, 0.0), (40.75, 22.0, 0.0), (70.0, 0.0, 0.0), (11.5, 0.0, 0.0)];
    let above = [top, (70.0, 0.0, 13.0), (40.75, 22.0, 13.0)];
    let plain = made(&[]);
    for (one, other) in [(&below[..1], &above[..1]), (&below[..], &above[..])] {
        let (first, second, both) = (made(one), made(other), made(&[one, other].concat()));
        // (What both rounds take off, over the 2 mm wall.)
        let volume = first.0 + second.0 - plain.0 + 2.5827;
        assert!((both.0 - volume).abs() < 5e-3 && both.1 + plain.1 == first.1 + second.1, "{both:?}, not {volume}; apart {first:?} and {second:?} of {plain:?}");
    }
}

/// The same picks with a chamfer: the slight corner is chamfered as any other (live hm1228-chamfer-shallow's volumes and
/// faces; it was left sharp with an Ok).
#[test]
fn a_blocks_edges_with_a_slight_corner_among_them_are_all_chamfered() {
    for (degrees, all, volume, faces) in [(2.0f64, true, 7796.0182, 32), (2.0, false, 7871.6664, 14), (5.0, true, 7691.6415, 32), (5.0, false, 7766.7726, 14)] {
        let out = 20.0 * degrees.to_radians().tan();
        let corners = [(0.0, 0.0), (20.0, 0.0), (40.0, out), (40.0, 20.0), (0.0, 20.0)].map(|p| DVec2::new(p.0, p.1));
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        for i in 0..5 {
            sk.add_line(corners[i] * 1e-3, corners[(i + 1) % 5] * 1e-3);
        }
        let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = t.regions(id).pop().unwrap();
        t.extrude(region, "10 mm", "NEW");
        let body = t.ok().context.bodies[0].clone();
        let edge = |p: DVec2, z: f64| edge_near(&body, DVec3::new(p.x, p.y, z) * 1e-3);
        let mut picks = Vec::new();
        for i in 0..5 {
            let middle = (corners[i] + corners[(i + 1) % 5]) / 2.0;
            picks.push(edge(middle, 10.0));
            if all {
                picks.push(edge(middle, 0.0));
            }
            if all || i == 1 {
                picks.push(edge(corners[i], 5.0));
            }
        }
        t.add("chamfer", &[("entities", q(picks)), ("width", e("1 mm")), ("tangentPropagation", b(false))]);
        let shape = &t.ok().context.bodies[0].shape;
        assert!(shape.is_valid(), "{degrees} degrees, all {all}");
        let made = (shape.volume().unwrap() * 1e9, shape.faces().len());
        assert!((made.0 - volume).abs() < 1e-3 && made.1 == faces, "{degrees} degrees, all {all}: {made:?}, live {volume} with {faces} faces");
    }
}

/// Every edge of a block, one of its sides turned by a few degrees halfway, and its top edges with the edge at that turn:
/// that edge is rounded too (v0.4.113 left it sharp with an Ok up to 5.7 degrees, OCCT's bound for tangent faces; v0.4.120
/// refused the fillet). The volumes are exact, and live's (shallow-pick-1228). That edge alone is smooth to live at 0.05
/// degrees and rounded from 0.3 on.
#[test]
fn a_blocks_edges_with_a_slight_corner_among_them_are_all_rounded() {
    let (r, height) = (1.0f64, 10.0f64);
    for degrees in [0.05f64, 0.3, 1.0, 2.0, 3.0, 5.0, 7.0, -0.05, -0.3, -1.0, -2.0, -3.0, -5.0, -7.0] {
        let out = 20.0 * degrees.to_radians().tan();
        let corners = [(0.0, 0.0), (20.0, 0.0), (40.0, out), (40.0, 20.0), (0.0, 20.0)].map(|p| DVec2::new(p.0, p.1));
        for all in [true, false] {
            let mut t = T::new();
            let mut sk = noshape_sketch::Sketch::new();
            for i in 0..5 {
                sk.add_line(corners[i] * 1e-3, corners[(i + 1) % 5] * 1e-3);
            }
            let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
            let region = t.regions(id).pop().unwrap();
            t.extrude(region, "10 mm", "NEW");
            if all {
                let edge = edge_near(&t.ok().context.bodies[0], DVec3::new(20.0, 0.0, height / 2.0) * 1e-3);
                t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("1 mm")), ("tangentPropagation", b(false))]);
                let regen = t.regen();
                let st = regen.display.features.last().unwrap();
                let smooth = (st.status, st.message.as_deref()) == (FeatureStatus::Error, Some("Could not fillet smooth edges."));
                assert!(if degrees.abs() < 0.1 { smooth } else { st.status == FeatureStatus::Ok }, "{degrees} degrees, alone: {:?} {:?}", st.status, st.message);
                t.ps.features.pop();
            }
            let mut picks = Vec::new();
            let (mut area, mut around, mut turns) = (0.0, 0.0, 0.0);
            for i in 0..5 {
                let (a, c, d) = (corners[(i + 4) % 5], corners[i], corners[(i + 1) % 5]);
                let (middle, body) = ((c + d) / 2.0, &t.ok().context.bodies[0]);
                let edge = |p: DVec2, z: f64| edge_near(body, DVec3::new(p.x, p.y, z) * 1e-3);
                picks.push(edge(middle, height));
                if all {
                    picks.push(edge(middle, 0.0));
                }
                if all || i == 1 {
                    picks.push(edge(c, height / 2.0));
                }
                // (The outline's area and length with its corners rounded, and how fast the length shrinks as it moves in.)
                let turn = (c - a).perp_dot(d - c).atan2((c - a).dot(d - c));
                let tan = (turn / 2.0).tan();
                area += c.perp_dot(d) / 2.0;
                around += c.distance(d);
                if all || i == 1 {
                    area -= r * r * (tan - turn / 2.0);
                    around -= r * (2.0 * tan - turn);
                    turns += turn / 2.0;
                } else {
                    turns += tan;
                }
            }
            t.add("fillet", &[("entities", q(picks)), ("radius", e("1 mm")), ("tangentPropagation", b(false))]);
            let pi = std::f64::consts::PI;
            let ends = if all { 2.0 } else { 1.0 };
            let exact = area * height - ends * (around * r * r * (1.0 - pi / 4.0) - turns * r.powi(3) * (5.0 / 3.0 - pi / 2.0));
            let shape = &t.ok().context.bodies[0].shape;
            let (volume, faces) = (shape.volume().unwrap() * 1e9, shape.faces().len());
            assert!(shape.is_valid(), "{degrees} degrees, all {all}");
            // (At 0.05 degrees that edge's round is a strip 0.9 µm wide, which may be left out.)
            let full = if all { 32 } else { 14 };
            assert!((volume - exact).abs() < 5e-3 && (faces == full || degrees.abs() < 0.1 && faces >= full - 3), "{degrees} degrees, all {all}: {volume:.4} mm³ for {exact:.4}, {faces} faces");
        }
    }
}

/// Two spline sides that meet smoothly, only the first one's top edge picked (live hm1227-asm-mc-spline-sides, case 2):
/// the round runs on along that edge's tangent and leaves through the second side, whose far upright keeps its 20 mm.
#[test]
fn a_splines_round_runs_straight_on_at_a_smooth_joint() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let front = sk.add_fit_spline(&[p(0.0, 0.0), p(20.0, -10.0), p(40.0, 0.0)]).unwrap();
    sk.set_fit_spline_end_derivatives(front, p(30.0, -20.0), p(30.0, 20.0)).unwrap();
    let right = sk.add_fit_spline(&[p(40.0, 30.0), p(52.0, 15.0), p(40.0, 0.0)]).unwrap();
    sk.set_fit_spline_end_derivatives(right, p(30.0, -20.0), p(-30.0, -20.0)).unwrap();
    sk.add_line(p(40.0, 30.0), p(0.0, 30.0));
    sk.add_line(p(0.0, 30.0), p(0.0, 0.0));
    let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = t.regions(id).pop().unwrap();
    t.extrude(region, "20 mm", "NEW");
    let before = t.ok().context.bodies[0].shape.volume().unwrap();
    let front = edge_near(&t.ok().context.bodies[0], DVec3::new(20.0, 0.0, 20.0) * 1e-3);
    t.add("fillet", &[("entities", q(vec![front])), ("radius", e("2 mm")), ("tangentPropagation", b(false))]);
    let body = t.ok().context.bodies[0].clone();
    assert!(body.shape.is_valid());
    assert_eq!(body.shape.faces().len(), 7);
    let removed = (before - body.shape.volume().unwrap()) * 1e9;
    // (44.022 by calculation; the kernel's volume beside an extruded spline is up to 3 mm³ off.)
    assert!((removed - 44.022).abs() < 3.5, "{removed} mm³ off");
    let edges = body.shape.edges();
    for at in [DVec3::new(45.26, 4.01, 19.22), DVec3::new(19.91, -10.0, 18.0), DVec3::new(50.11, 20.57, 20.0)] {
        let v = noshape_kernel::make_vertex(at * 1e-3).unwrap();
        let off = edges.iter().filter_map(|e| noshape_kernel::distance(&v, e).ok()).map(|d| d.distance * 1e3).fold(f64::MAX, f64::min);
        assert!(off < 0.02, "the nearest edge {off} mm from {at}");
    }
    for at in [DVec3::new(0.0, 0.0, 9.0), DVec3::new(40.0, 0.0, 9.0), DVec3::new(40.0, 30.0, 10.0)] {
        assert!(edges.iter().any(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5 * 1e3).distance(at) < 1e-2)), "the upright at {at}");
    }
}

#[test]
fn pattern_instance_references_survive_upstream_edit() {
    let mut t = T::new();
    let (s, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    t.add(
        "linearPattern",
        &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("30 mm")), ("instanceCount", e("3"))],
    );
    let res = t.ok();
    // An edge on the top of instance 2 (second copy).
    let inst = res.context.bodies.iter().find(|b| b.shape.bounding_box(true).unwrap().min.x > 0.05).unwrap().clone();
    let edge = edge_near(&inst, DVec3::new(0.07, 0.005, 0.01));
    assert!(format!("{edge:?}").contains("Copy"), "{edge:?}");
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("2 mm"))]);
    let res = t.ok();
    let filleted = res.context.bodies.iter().filter(|b| b.faces.len() == 7).count();
    assert_eq!(filleted, 1);
    // Upstream edit: make the seed wider. The fillet still finds its edge.
    if let Some(ParamValue::Sketch(d)) = t.ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        let ids: Vec<_> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
        for id in [ids[1], ids[2]] {
            let p = d.sketch.point(id).unwrap();
            d.sketch.set_point(id, p + DVec2::new(0.005, 0.0)).unwrap();
        }
    }
    let _ = s;
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 3);
    assert_eq!(res.context.bodies.iter().filter(|b| b.faces.len() == 7).count(), 1);
    assert!(near(res.context.bodies[0].shape.volume().unwrap(), 0.015 * 0.01 * 0.01, 1e-6));
}

/// The inner edge along the chamfer of a box with 0.5 mm walls, rounded wider than the chamfer: the wall's inner face
/// ends the round, which doesn't come out again on the wall's outer side (live/core/fin-thin-wall-1227).
#[test]
fn a_round_inside_a_thin_wall_stays_inside_it() {
    // (Radius in mm, overflow, live's faces and what the round adds in mm³.)
    let cases = [(3.0, true, 13, 4.4753), (3.0, false, 13, 1.5397), (1.0, true, 13, 0.6160), (0.4, true, 14, 0.0998)];
    let mut wrong = Vec::new();
    for (r, overflow, faces, more) in cases {
        let mut t = T::new();
        let id = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, -0.015, 0.04, 0.015));
        let region = t.regions(id)[0].clone();
        t.extrude(region, "20 mm", "NEW");
        let top = edge_near(&t.ok().context.bodies[0].clone(), DVec3::new(0.04, 0.0, 0.02));
        t.add("chamfer", &[("entities", q(vec![top])), ("width", e("0.5 mm"))]);
        let bottom = face_with_normal(&t.ok().context.bodies[0].clone(), -DVec3::Z);
        t.add("shell", &[("entities", q(vec![bottom])), ("thickness", e("0.5 mm"))]);
        let shell = t.ok().context.bodies[0].clone();
        let inner = edge_near(&shell, DVec3::new(0.04 - 0.0005 * 2f64.sqrt(), 0.0, 0.0195));
        t.add("fillet", &[("entities", q(vec![inner])), ("radius", e(&format!("{r} mm"))), ("allowEdgeOverflow", b(overflow))]);
        let res = t.ok();
        let shape = &res.context.bodies[0].shape;
        let ours = (shape.faces().len(), (shape.volume().unwrap() - shell.shape.volume().unwrap()) * 1e9);
        if !shape.is_valid() || ours.0 != faces || (ours.1 - more).abs() > 1e-3 {
            wrong.push(format!("{r} mm, overflow {overflow}: {ours:?}, live {:?}", (faces, more)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The upright edge at a ledge's inner end rounded wider than the ledge, a 0.3 mm rib standing at its other end: the
/// rib's inner face ends the round, whether or not the plate carries on behind it; a rib too low for that ends it on its
/// top, and one the round would roll over is an error (live/core/ledge-rib-1227).
#[test]
fn a_round_wider_than_its_ledge_ends_at_a_thin_rib() {
    // (The rib's height, the plate's end, overflow, live's faces, edges and what the round adds in mm³.)
    let cases = [
        (1.0, 20.0, true, 12, 30, 56.2469),
        (1.0, 7.3, true, 10, 24, 56.2469),
        (5.0, 7.3, true, 10, 24, 56.2469),
        (1.0, 20.0, false, 12, 30, 45.9525),
        (1.0, 7.3, false, 10, 24, 45.9525),
        (0.1, 20.0, true, 11, 27, 56.4839),
        (0.086, 20.0, true, 11, 27, 56.5927),
        (0.086, 20.0, false, 12, 30, 45.9525),
        // (An error in live, the part as it was.)
        (0.08, 20.0, true, 12, 30, 0.0),
        (0.05, 20.0, true, 12, 30, 0.0),
    ];
    let mut wrong = Vec::new();
    for (h, end, overflow, faces, edges, more) in cases {
        let mut p = vec![(0.0, 0.0), (end, 0.0)];
        if end > 7.3 {
            p.extend([(end, 10.0), (7.3, 10.0)]);
        }
        p.extend([(7.3, 10.0 + h), (7.0, 10.0 + h), (7.0, 10.0), (5.0, 10.0), (5.0, 20.0), (0.0, 20.0)]);
        let mut sk = noshape_sketch::Sketch::new();
        let corners: Vec<_> = p.iter().map(|(x, y)| DVec2::new(*x, *y) * 1e-3).collect();
        for i in 0..corners.len() {
            sk.add_line(corners[i], corners[(i + 1) % corners.len()]);
        }
        let mut t = T::new();
        let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = t.regions(id)[0].clone();
        t.extrude(region, "30 mm", "NEW");
        let before = t.ok().context.bodies[0].clone();
        let edge = edge_near(&before, DVec3::new(0.005, 0.01, 0.015));
        t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("3 mm")), ("allowEdgeOverflow", b(overflow))]);
        let failed = more == 0.0;
        let res = if failed { t.regen() } else { t.ok() };
        let shape = &res.context.bodies[0].shape;
        let ours = (shape.faces().len(), shape.edges().len(), (shape.volume().unwrap() - before.shape.volume().unwrap()) * 1e9);
        let as_live = !failed || res.display.features.last().unwrap().status == FeatureStatus::Error;
        if !as_live || !shape.is_valid() || (ours.0, ours.1) != (faces, edges) || (ours.2 - more).abs() > 1e-3 {
            wrong.push(format!("rib {h} mm, plate to {end}, overflow {overflow}: {ours:?}, live {:?}", (faces, edges, more)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A chamfered cylinder's circle rounded wider than its chamfer (live's round-wider-chamfer-1225): with overflow on the
/// ball stays on the cylinder and on the chamfer carried on, the chamfer is gone and the end face cut further in; off, it
/// rolls on the end face's circle. The chamfer's other circle is the same the other way round.
#[test]
fn a_round_wider_than_the_chamfer_beside_it_takes_all_of_it() {
    // (Chamfer and radius in mm, overflow, live's volume in mm³ and the end face's radius in mm.)
    let cases = [
        (0.125, 0.4, true, 5, 225.98509, 2.875),
        (0.125, 0.45, true, 4, 225.96808, 2.8749),
        (0.125, 0.5, true, 4, 225.94925, 2.8738),
        (0.125, 1.0, true, 4, 225.68608, 2.8422),
        (0.125, 1.0, false, 4, 225.82906, 2.875),
        (1.0, 2.0, true, 5, 216.26, 2.0),
    ];
    let mut wrong = Vec::new();
    let part = |w: f64| {
        let mut t = T::new();
        let id = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.003));
        let region = t.regions(id)[0].clone();
        t.extrude(region, "8 mm", "NEW");
        let rim = edge_near(&t.ok().context.bodies[0].clone(), DVec3::new(0.003, 0.0, 0.0));
        t.add("chamfer", &[("entities", q(vec![rim])), ("width", e(&format!("{w} mm")))]);
        t
    };
    // (The part's circle of a radius.)
    let circle_of = |b: &Body, r: f64| {
        let i = b.shape.edges().iter().position(|x| x.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Circle { center, radius, .. } if center.z < 4e-3 && (radius - r).abs() < 1e-9))).unwrap();
        Reference::Edge((*b.edges[i]).clone())
    };
    let circles = |b: &Body| -> Vec<(f64, f64)> {
        b.shape.edges().iter().filter_map(|x| x.edge_info().ok()).filter(|i| i.closed).filter_map(|i| if let noshape_kernel::Curve::Circle { center, radius, .. } = i.curve { Some((center.z * 1e3, radius * 1e3)) } else { None }).collect()
    };
    for (w, r, overflow, faces, volume, end) in cases {
        let mut t = part(w);
        let upper = circle_of(&t.ok().context.bodies[0].clone(), 0.003);
        t.add("fillet", &[("entities", q(vec![upper])), ("radius", e(&format!("{r} mm"))), ("allowEdgeOverflow", b(overflow))]);
        let res = t.regen();
        let body = &res.context.bodies[0];
        let ours = (body.shape.faces().len(), body.shape.volume().unwrap() * 1e9, circles(body).iter().find(|c| c.0.abs() < 1e-6).map_or(0.0, |c| c.1));
        if res.display.features.last().unwrap().status == FeatureStatus::Error || ours.0 != faces || (ours.1 - volume).abs() > 2e-3 || (ours.2 - end).abs() > 1.5e-4 {
            wrong.push(format!("{w} mm, {r} mm, overflow {overflow}: {ours:?}, live {:?}", (faces, volume, end)));
        }
    }
    let mut t = part(0.125);
    let lower = circle_of(&t.ok().context.bodies[0].clone(), 0.002875);
    t.add("fillet", &[("entities", q(vec![lower])), ("radius", e("1 mm"))]);
    let res = t.regen();
    let body = &res.context.bodies[0];
    let up = circles(body).iter().map(|c| c.0).filter(|z| *z < 4.0).fold(0.0, f64::max);
    if body.shape.faces().len() != 4 || (up - 0.1578).abs() > 1e-4 {
        wrong.push(format!("the chamfer's lower circle: {} faces, up to {up}", body.shape.faces().len()));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn feature_pattern_references_survive_upstream_edit() {
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("3"))]);
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    // Rim edge of the third pocket (instance 2 -> code 4).
    let rim = edge_near(&b, DVec3::new(0.05 + 0.003, 0.01, 0.01));
    assert!(format!("{rim:?}").contains("Copy"), "{rim:?}");
    t.add("chamfer", &[("entities", q(vec![rim])), ("width", e("0.5 mm"))]);
    let res = t.ok();
    let f0 = res.context.bodies[0].faces.len();
    // Upstream: make the pocket deeper.
    t.set(cut, "depth", e("7 mm"));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), f0);
}

// ------------------------------------------------------------------ transform / copy

#[test]
fn transform_move_copy_rotate_scale() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
    let id = BodyId { feature: x, index: 0 };
    let tr = t.add("transform", &[("entities", q(vec![body_ref(&id)])), ("transformType", en("TRANSLATION_3D")), ("dx", e("5 mm")), ("dz", e("2 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert_eq!(res.context.bodies[0].id, id);
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb.min.x - 0.005).abs() < 1e-6 && (bb.min.z - 0.002).abs() < 1e-6, "{bb:?}");
    t.set(tr, "makeCopy", b(true));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
    t.set(tr, "makeCopy", b(false));
    t.set(tr, "transformType", en("SCALE_UNIFORMLY"));
    t.set(tr, "scale", e("2"));
    // std transformCopy.fs: Scale needs its point (TRANSFORM_SCALE_SELECTION).
    t.set(tr, "scalePoint", q(vec![Reference::Origin]));
    let res = t.ok();
    assert!(near(total_volume(&res.context), 8e-6, 1e-6));
    t.set(tr, "transformType", en("ROTATION"));
    // No axis yet: std's evAxis error names its own field "axis", so the dialog's entries don't turn red (live
    // fields-list-1122 fields-rotate, qa FEEL-TRANSFORM-CHIP-RED).
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!((st.message.as_deref(), st.faulty.iter().map(|s| s.as_str()).collect::<Vec<_>>()), (Some("Cannot resolve entities."), vec!["axis"]));
    t.set(tr, "transformAxis", q(vec![edge_axis_z()]));
    t.set(tr, "angle", e("90 deg"));
    let res = t.ok();
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb.max.x).abs() < 1e-6 && (bb.min.x + 0.01).abs() < 1e-6, "{bb:?}");
    let cp = t.add("copyPart", &[("entities", q(vec![]))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!(st.message.as_deref(), Some("Select parts to copy."));
    t.set(cp, "entities", q(vec![body_ref(&id)]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 2);
}

/// Live dlg-1121 (each feature added by REST with no parameters): the message and the fields at fault.
#[test]
fn empty_features_say_what_live_says() {
    let cases: [(&str, &str, &[&str]); 7] = [
        ("copyPart", "Select parts to copy.", &["entities"]),
        ("nameEntity", "Invalid input selections.", &["entity"]),
        ("sheetMetalRecognize", "Cannot resolve entities.", &["bodies"]),
        ("sheetMetalUnfold", "No part selected to unfold.", &["partToUnfold"]),
        ("assignVariable", "Variable name must be a letter followed by a string of letters or numbers.", &["name"]),
        ("cPoint", "Cannot resolve entities.", &["edge"]),
        ("importForeign", "Parasolid data import failed.", &[]),
    ];
    for (ty, message, faulty) in cases {
        let mut t = T::new();
        t.add(ty, &[]);
        let st = t.regen().display.features.last().cloned().unwrap();
        assert_eq!((st.status, st.message.as_deref(), st.faulty.iter().map(|s| s.as_str()).collect::<Vec<_>>()), (FeatureStatus::Error, Some(message), faulty.to_vec()), "{ty}");
    }
}

/// Import's Unit list in std's `LengthUnitNames` order, Meter by default (live dlg-1121 featurespecs).
#[test]
fn import_units_in_std_order() {
    let unit = noshape_model::features::get("importForeign").and_then(|t| t.param("unit")).expect("unit");
    let noshape_model::params::ParamKind::Enum { options, default } = &unit.kind else { panic!("enum") };
    assert_eq!((options.iter().map(|o| o.0).collect::<Vec<_>>(), *default), (vec!["Centimeter", "Foot", "Inch", "Millimeter", "Meter", "Yard"], "Meter"));
}

// ------------------------------------------------------------------ direct edit

#[test]
fn delete_face_heal_cap_void() {
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    let wall: Vec<Reference> = b.faces.iter().filter(|n| n.creator() == Some(cut)).map(|n| Reference::Face((**n).clone())).collect();
    let d = t.add("deleteFace", &[("deleteFaces", q(wall))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.1 * 0.02 * 0.01, 1e-6));
    assert_eq!(res.context.bodies[0].faces.len(), 6);
    // Cap the block's top face instead.
    let top = face_with_normal(&b, DVec3::Z);
    t.set(d, "deleteFaces", q(vec![top.clone()]));
    t.set(d, "healType", en("CAP"));
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.1 * 0.02 * 0.01 - PI * 0.003f64.powi(2) * 0.005, 1e-4));
    t.set(d, "healType", en("VOID"));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].kind, noshape_model::display::BodyKind::Surface);
}

/// Live core delete-face-cap-1201: Cap gives a face deleted alone back as it was (a hole's wall, the top), caps a blind
/// hole's wall and floor together by a plane (the hole filled), and fails on the top with a through hole's wall.
#[test]
fn delete_face_cap_keeps_a_lone_face_and_caps_a_group_by_one_plane() {
    let block = 0.1 * 0.02 * 0.01;
    let pocket = PI * 0.003f64.powi(2) * 0.005;
    let cases = [
        (false, "wall", Some(block - pocket)),
        (false, "wall and floor", Some(block)),
        (false, "top", Some(block - pocket)),
        (true, "wall", Some(block - 2.0 * pocket)),
        (true, "wall and top", None),
        (true, "top", Some(block - 2.0 * pocket)),
    ];
    for (through, what, want) in cases {
        let mut t = T::new();
        let (_, x, cut) = pocket_setup(&mut t);
        if through {
            t.set(cut, "depth", e("10 mm"));
        }
        let b = t.ok().context.bodies[0].clone();
        let faces = b.shape.faces();
        let up = |i: usize| matches!(faces[i].face_plane(), Ok(Some(pl)) if pl.unit_normal().dot(DVec3::Z).abs() > 0.999);
        let pick = |keep: &dyn Fn(usize) -> bool| -> Vec<Reference> { b.faces.iter().enumerate().filter(|(i, _)| keep(*i)).map(|(_, n)| Reference::Face((**n).clone())).collect() };
        let wall = pick(&|i| b.faces[i].creator() == Some(cut) && !up(i));
        let floor = pick(&|i| b.faces[i].creator() == Some(cut) && up(i));
        let top = pick(&|i| b.faces[i].creator() == Some(x) && up(i) && faces[i].centroid().is_ok_and(|c| c.z > 0.009));
        assert_eq!((wall.len(), floor.len(), top.len()), (1, usize::from(!through), 1), "{through} {what}");
        let del = match what {
            "wall and floor" => [wall, floor].concat(),
            "wall and top" => [wall, top].concat(),
            "top" => top,
            _ => wall,
        };
        let d = t.add("deleteFace", &[("deleteFaces", q(del)), ("healType", en("CAP"))]);
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == d).unwrap();
        match want {
            Some(v) => {
                assert_eq!(st.status, FeatureStatus::Ok, "{through} {what}: {:?}", st.message);
                assert!(near(total_volume(&r.context), v, 1e-6), "{through} {what}: {}", total_volume(&r.context));
            }
            None => assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Could not delete selected faces.")), "{through} {what}"),
        }
    }
}

/// qa BODY-NAME-BY-TYPE (live request 1547): Delete face › Leave open turns
/// "Part 1" into "Surface 1" (the same body), and the next new solid is
/// "Part 1" again.
#[test]
fn a_part_left_open_is_named_as_a_surface() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let b = t.ok().context.bodies[0].clone();
    let top = face_with_normal(&b, DVec3::Z);
    t.add("deleteFace", &[("deleteFaces", q(vec![top])), ("healType", en("VOID"))]);
    let res = t.ok();
    assert_eq!((res.context.bodies[0].id.clone(), res.context.bodies[0].name.as_str()), (b.id.clone(), "Surface 1"));
    t.block(0.06, 0.0, 0.08, 0.02, "10 mm");
    let res = t.ok();
    let names: Vec<&str> = res.context.bodies.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["Surface 1", "Part 1"]);
}

/// Move face's Offset of a plane moves it along its normal, its sloping neighbours running on to it (c2-impeller-loft's
/// Flansch (vorne) verbreitern): a 20 mm block drafted 10° grown 5 mm at its top is the frustum 15 mm high.
#[test]
fn move_face_offset_of_a_plane_between_sloping_sides() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    t.set(x, "hasDraft", b(true));
    t.set(x, "draftAngle", e("10 deg"));
    let res = t.ok();
    // The side at height h: 20 mm narrowed or widened by the draft on both sides.
    let frustum = |h: f64, s: f64| {
        let k = 2.0 * s * 10f64.to_radians().tan();
        let side = |z: f64| 0.02 - k * z;
        h * (side(0.0).powi(2) + side(0.0) * side(h) + side(h).powi(2)) / 3.0
    };
    let v = total_volume(&res.context);
    let s = if near(v, frustum(0.01, 1.0), 1e-9) { 1.0 } else { -1.0 };
    assert!(near(v, frustum(0.01, s), 1e-9), "drafted block {v}");
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    t.add("moveFace", &[("moveFaces", q(vec![top])), ("offsetDistance", e("5 mm"))]);
    let res = t.ok();
    let body = &res.context.bodies[0];
    assert!(body.shape.is_valid());
    assert_eq!(body.faces.len(), 6);
    let v = total_volume(&res.context);
    assert!(near(v, frustum(0.015, s), 1e-9), "grown {v}, expected {}", frustum(0.015, s));
}

/// Move face's Offset of a flange's face a tube runs along (tangent to it, so OCCT can neither move nor offset it):
/// grown by its prism, walls on its walls' surfaces (asm-scissor-lift 404ddb's Move face 1, live 14 faces). The face's
/// centroid is in its bore: the slab's side is probed off a point on it.
#[test]
fn move_face_offset_of_a_flange_face_a_tube_runs_along() {
    let mut t = T::new();
    let mut ring = circle(DVec2::ZERO, 0.014);
    ring.add_circle(DVec2::ZERO, 0.00525);
    let s = t.sketch(Reference::Plane(DatumPlane::Front), ring);
    let r = t.regions(s)[0].clone();
    t.extrude(r, "5 mm", "NEW");
    let s = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(-0.014, 0.0), 0.014));
    let r = t.regions(s)[0].clone();
    let tube = t.extrude(r, "118 mm", "ADD");
    t.set(tube, "symmetric", b(true));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let before = total_volume(&res.context);
    let face = face_with_normal(&res.context.bodies[0], DVec3::Y);
    t.add("moveFace", &[("moveFaces", q(vec![face])), ("offsetDistance", e("5 mm"))]);
    let res = t.ok();
    let body = &res.context.bodies[0];
    assert!(body.shape.is_valid());
    let grown = std::f64::consts::PI * (0.014f64.powi(2) - 0.00525f64.powi(2)) * 0.005;
    let v = total_volume(&res.context);
    assert!(near(v - before, grown, 1e-6), "grown {} mm3, expected {}", (v - before) * 1e9, grown * 1e9);
    let bb = body.shape.bounding_box(true).unwrap();
    assert!((bb.max.y - 0.005).abs() < 1e-6, "{bb:?}");
    // The flange's wall, grown on its own cylinder: one face (thickened, its new strip was a face apart).
    let wall = body.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { axis, radius, .. }) if axis.cross(DVec3::Y).length() < 1e-9 && (radius - 0.014).abs() < 1e-9)).count();
    assert_eq!(wall, 1, "faces {}", body.faces.len());
}

/// A plate's cutout: a flat side meeting an r 75 arc wall through an r 5 round, the arc meeting the far side through
/// another. The flat side offset 15 mm in, Reapply fillet on: the round is rolled again between it and the arc run on
/// up to it, as live (asm-scissor-lift Studio 9cbb0e's Move face 2 removed the arc too, as a round between the two
/// rounds, and failed). The same as the cutout drawn 15 mm higher.
#[test]
fn move_face_offset_rolls_a_round_again_on_the_arc_wall_it_runs_along() {
    let plate = |side: f64, rounds: bool| {
        let mut t = T::new();
        let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.1, -0.02, 0.1, 0.13));
        let r = t.regions(s)[0].clone();
        t.extrude(r, "7 mm", "NEW");
        let (c, rad) = (DVec2::new(0.0, 0.04), 0.075);
        let x_at = |y: f64| (rad * rad - (y - c.y) * (y - c.y)).sqrt();
        let mut sk = noshape_sketch::Sketch::new();
        let p: Vec<_> = [DVec2::new(0.008, 0.02), DVec2::new(0.008, side), DVec2::new(x_at(side), side), DVec2::new(x_at(0.02), 0.02)].iter().map(|q| sk.add_point(*q)).collect();
        let centre = sk.add_point(c);
        sk.add_line_between(p[0], p[1]).unwrap();
        sk.add_line_between(p[1], p[2]).unwrap();
        sk.add_arc_between(centre, p[3], p[2]).unwrap();
        sk.add_line_between(p[3], p[0]).unwrap();
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = t.regions(s)[0].clone();
        let cut = t.extrude(r, "7 mm", "REMOVE");
        t.set(cut, "symmetric", b(true));
        let res = t.ok();
        let body = solids(&res.context)[0];
        let corners: Vec<Reference> = [DVec3::new(x_at(side), side, 0.0035), DVec3::new(x_at(0.02), 0.02, 0.0035)].iter().map(|q| edge_near(body, *q)).collect();
        if rounds {
            t.add("fillet", &[("entities", q(corners)), ("radius", e("5 mm"))]);
        }
        t
    };
    for rounds in [true, false] {
        let mut t = plate(0.095, rounds);
        let res = t.ok();
        let body = solids(&res.context)[0];
        let side = body.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|pl| pl.unit_normal().dot(-DVec3::Y) > 0.999) && f.project_point(DVec3::new(0.03, 0.095, 0.0035)).is_ok_and(|q| q.distance < 1e-9)).expect("the cutout's flat side");
        let faces = body.faces.len();
        t.add("moveFace", &[("moveFaces", q(vec![Reference::Face((*body.faces[side]).clone())])), ("offsetDistance", e("15 mm")), ("oppositeDirection", b(true))]);
        let res = t.ok();
        let body = solids(&res.context)[0];
        assert!(body.shape.is_valid(), "rounds {rounds}");
        let want = plate(0.11, rounds).ok();
        let (v, w) = (total_volume(&res.context), total_volume(&want.context));
        assert!(near(v, w, 1e-7), "rounds {rounds}: {} mm3 vs the cutout drawn higher {} mm3", v * 1e9, w * 1e9);
        assert_eq!(body.faces.len(), faces, "rounds {rounds}");
        let r5 = body.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 0.005).abs() < 1e-9)).count();
        assert_eq!(r5, if rounds { 2 } else { 0 });
    }
}

/// Two notches' floors tilted apart between slightly tilted walls, offset 1 mm out together: each floor moves along its
/// own normal and the walls follow, as the outline drawn so (asm-scissor-lift Studio b58244's Move face 6: OCCT's offset
/// came out invalid, the booleans' slabs fell short of the walls; the Move face failed).
#[test]
fn move_face_offset_of_floors_facing_two_ways() {
    let outline = |pts: &[DVec2], rounds: bool| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let ids: Vec<_> = pts.iter().map(|p| sk.add_point(*p * 0.001)).collect();
        for i in 0..ids.len() {
            sk.add_line_between(ids[i], ids[(i + 1) % ids.len()]).unwrap();
        }
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = t.regions(s)[0].clone();
        t.extrude(r, "10 mm", "NEW");
        if rounds {
            let res = t.ok();
            let corners: Vec<Reference> = [4usize, 5, 8, 9].iter().map(|&i| edge_near(solids(&res.context)[0], DVec3::new(pts[i].x * 0.001, pts[i].y * 0.001, 0.005))).collect();
            t.add("fillet", &[("entities", q(corners)), ("radius", e("1 mm"))]);
        }
        t
    };
    let v = |x: f64, y: f64| DVec2::new(x, y);
    let pts = [v(30.0, -38.0), v(72.0, -38.0), v(72.0, 29.33), v(61.96, 29.33), v(61.96, 24.92), v(56.62, 23.97), v(56.62, 29.33), v(46.09, 29.33), v(46.48, 21.14), v(40.99, 21.91), v(41.15, 29.33), v(30.0, 29.33)];
    let floors = [4usize, 8];
    // The outline with each floor (pts[i] to pts[i + 1]) moved 1 mm along its outward normal, met again by its walls.
    let mut moved = pts;
    for &i in &floors {
        let (a, b) = (pts[i], pts[i + 1]);
        let n = DVec2::new(b.y - a.y, a.x - b.x).normalize();
        let meet = |p: DVec2, q: DVec2| {
            let (d, e) = (b - a, q - p);
            let t = ((p - (a + n)).perp_dot(e)) / d.perp_dot(e);
            a + n + d * t
        };
        moved[i] = meet(pts[i - 1], pts[i]);
        moved[i + 1] = meet(pts[i + 1], pts[i + 2]);
    }
    for rounds in [false, true] {
        let mut t = outline(&pts, rounds);
        let res = t.ok();
        let body = solids(&res.context)[0];
        let picked: Vec<Reference> = floors
            .iter()
            .map(|&i| {
                let m = (pts[i] + pts[i + 1]) * 0.0005;
                let fi = body.shape.faces().iter().position(|f| f.is_planar() && f.project_point(DVec3::new(m.x, m.y, 0.005)).is_ok_and(|q| q.distance < 1e-9)).expect("a floor");
                Reference::Face((*body.faces[fi]).clone())
            })
            .collect();
        t.add("moveFace", &[("moveFaces", q(picked)), ("offsetDistance", e("1 mm"))]);
        let res = t.ok();
        let body = solids(&res.context)[0];
        assert!(body.shape.is_valid(), "rounds {rounds}");
        let want = outline(&moved, rounds).ok();
        let (got, w) = (total_volume(&res.context), total_volume(&want.context));
        assert!(near(got, w, 1e-9), "rounds {rounds}: {} mm3 vs the outline drawn so {} mm3", got * 1e9, w * 1e9);
        assert_eq!(body.faces.len(), solids(&want.context)[0].faces.len(), "rounds {rounds}");
    }
}

#[test]
fn move_face_offset_and_translate() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    let m = t.add("moveFace", &[("moveFaces", q(vec![top])), ("offsetDistance", e("5 mm"))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.02 * 0.02 * 0.015, 1e-6));
    t.set(m, "moveFaceType", en("TRANSLATE"));
    t.set(m, "direction", q(vec![edge_axis_z()]));
    t.set(m, "translationDistance", e("2 mm"));
    t.set(m, "oppositeDirection", b(true));
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.02 * 0.02 * 0.008, 1e-6));
    t.set(m, "moveFaceType", en("ROTATE"));
    let res = t.regen();
    assert_eq!(res.display.features[2].status, FeatureStatus::Error);
}

/// Move face Translate of pieces a Split cut from one face slides them along it (live c2-config-parts-screws' Move face
/// 3: a socket's cone pieces moved up its bore, hex walls between them): a drilled hole's tip split by a hexagon whose
/// corners are on the bore, the 6 pieces outside it moved 5 mm up the bore. Ours left them where they were (Reapply
/// fillet moved only planes) and, without it, failed.
#[test]
fn move_face_translate_slides_split_pieces_along_a_bore() {
    use std::f64::consts::PI;
    let mut t = T::new();
    let (s, p) = hole_setup(&mut t);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])), ("unitsSystem", en("METRIC")), ("holeDiameterV3", e("10 mm")), ("holeDepthV3", e("10 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let corners: Vec<_> = (0..6).map(|i| sk.add_point(DVec2::new(0.03, 0.02) + DVec2::from_angle(i as f64 * PI / 3.0) * 0.005)).collect();
    let lines: Vec<_> = (0..6).map(|i| sk.add_line_between(corners[i], corners[(i + 1) % 6]).unwrap()).collect();
    let hex = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let res = t.ok();
    let cone = |b: &Body, i: usize| matches!(b.shape.faces()[i].face_surface(), Ok(noshape_kernel::Surface::Cone { .. }));
    let tip = res.context.bodies[0].shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cone { .. }))).expect("the hole's tip");
    t.add("splitPart", &[
        ("splitType", en("FACE")),
        ("faceTargets", q(vec![Reference::Face((*res.context.bodies[0].faces[tip]).clone())])),
        ("faceTools", q(lines.iter().map(|l| Reference::SketchEntity { sketch: hex, entity: l.0 }).collect())),
    ]);
    let res = t.ok();
    let b = &res.context.bodies[0];
    let axis_dist = |i: usize| (b.shape.faces()[i].centroid().unwrap().truncate() - DVec2::new(0.03, 0.02)).length();
    let pieces: Vec<Reference> = (0..b.faces.len()).filter(|&i| cone(b, i) && axis_dist(i) > 0.004).map(|i| Reference::Face((*b.faces[i]).clone())).collect();
    // The cone's seam halves one of the 6.
    assert_eq!(pieces.len(), 7);
    let (v0, n0) = (total_volume(&res.context), b.faces.len());
    t.add("moveFace", &[("moveFaces", q(pieces)), ("moveFaceType", en("TRANSLATE")), ("direction", q(vec![edge_axis_z()])), ("translationDistance", e("5 mm"))]);
    let res = t.ok();
    let b = &res.context.bodies[0];
    // The pieces' footprint (the circle less the hexagon) 5 mm deep is filled; 6 flat walls more, the seam's halves one.
    let filled = (PI - 1.5 * 3f64.sqrt()) * 0.005f64.powi(2) * 0.005;
    assert!(near(v0 - total_volume(&res.context), -filled, 1e-5), "{} vs {}", v0 - total_volume(&res.context), -filled);
    assert_eq!(b.faces.len(), n0 + 5);
    let walls = b.shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|pl| pl.unit_normal().z.abs() < 1e-9) && f.area().is_ok_and(|a| (a - 0.005 * 0.005).abs() < 1e-9)).count();
    assert_eq!(walls, 6);
}

/// References saved when OCCT's offset made a Move face Offset name every face the Offset of the one it was
/// (IMPELLER-MOVE-FACE-2-REF): a fillet on the edge between two sides by those names still finds it.
#[test]
fn move_face_offset_keeps_references_by_occts_offset_names() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let b = &res.context.bodies[0];
    let (Reference::Face(top), Reference::Face(bottom)) = (face_with_normal(b, DVec3::Z), face_with_normal(b, -DVec3::Z)) else { panic!("faces") };
    let Some(TopoName::Edge { faces: [x, y], ordinal }) = b.edges.iter().map(|n| (**n).clone()).find(|n| matches!(n, TopoName::Edge { faces: [x, y], .. } if ![x, y].iter().any(|f| ***f == top || ***f == bottom))) else { panic!("an upright edge") };
    let top_ref = face_with_normal(b, DVec3::Z);
    let m = t.add("moveFace", &[("moveFaces", q(vec![top_ref])), ("offsetDistance", e("5 mm"))]);
    let offset = |f: &std::sync::Arc<TopoName>| std::sync::Arc::new(TopoName::face(m, Role::Offset(f.clone())));
    let edge = Reference::Edge(TopoName::edge(offset(&x), offset(&y), ordinal));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("1 mm"))]);
    let res = t.regen();
    let f = &res.display.features[3];
    assert_eq!((&f.status, f.message.as_deref()), (&FeatureStatus::Ok, None));
}

/// A sketch on a face saved before a Move face that offsets it was added or worked (c2-impeller-loft saved by v0.4.72:
/// Sketch Bohrung Flansch on Extrude 6's end, Move face 1 then Error, now Ok and naming the end the Offset of the one
/// it was) still finds the face where the Move face left it.
#[test]
fn a_sketch_on_a_face_a_move_face_before_it_offsets_follows_the_face() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let Reference::Face(top) = face_with_normal(&res.context.bodies[0], DVec3::Z) else { panic!("the top") };
    t.add("moveFace", &[("moveFaces", q(vec![Reference::Face(top.clone())])), ("offsetDistance", e("5 mm"))]);
    let res = t.ok();
    assert!(!res.context.bodies[0].faces.iter().any(|n| **n == top), "the top keeps its name: nothing to test");
    let s = t.sketch(Reference::Face(top), circle(DVec2::new(0.01, 0.01), 0.002));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "3 mm", "ADD");
    let res = t.ok();
    let z = res.context.bodies[0].shape.bounding_box(false).unwrap().max.z;
    assert!((z - 0.018).abs() < 1e-6, "{z}");
}

/// References saved when OCCT's offset made a Move face Offset of planes facing two ways (v0.4.71: every face the
/// Offset of the one it was) still find their vertices (c2-sm-hem-plus's Transform 1 by two vertices failed once those
/// planes were moved one way at a time, their neighbours keeping their names).
#[test]
fn move_face_offset_of_planes_facing_two_ways_keeps_occts_vertex_names() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let b = &res.context.bodies[0];
    let id = b.id.clone();
    let vertices: Vec<TopoName> = b.vertices.iter().map(|n| (**n).clone()).collect();
    let (top, side) = (face_with_normal(b, DVec3::Z), face_with_normal(b, DVec3::X));
    let m = t.add("moveFace", &[("moveFaces", q(vec![top, side])), ("offsetDistance", e("1 mm"))]);
    let offset = |f: &std::sync::Arc<TopoName>| std::sync::Arc::new(TopoName::face(m, Role::Offset(f.clone())));
    let picked: Vec<Reference> = vertices
        .iter()
        .take(2)
        .map(|v| match v {
            TopoName::Vertex { faces, ordinal } => Reference::Vertex(TopoName::vertex(faces.iter().map(offset).collect(), *ordinal)),
            other => panic!("a vertex name: {other:?}"),
        })
        .collect();
    t.add("transform", &[("entities", q(vec![body_ref(&id)])), ("transformType", en("TRANSLATION_DISTANCE")), ("transformDirection", q(picked)), ("distance", e("5 mm"))]);
    let res = t.regen();
    let f = &res.display.features[3];
    assert_eq!((&f.status, f.message.as_deref()), (&FeatureStatus::Ok, None));
    assert!(near(total_volume(&res.context), 0.021 * 0.02 * 0.011, 1e-9));
}

/// References saved when the booleans made a Move face Offset (OCCT's offset failed: v0.4.58's c2-impeller-loft
/// Flansch (vorne) verbreitern) named the moved face's neighbours as they were: a fillet on the edge between two of them
/// still finds it (it lost 2 of its edges: "2 missing selections").
#[test]
fn move_face_offset_keeps_references_to_its_neighbours_old_names() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let b = &res.context.bodies[0];
    let (Reference::Face(top), Reference::Face(bottom)) = (face_with_normal(b, DVec3::Z), face_with_normal(b, -DVec3::Z)) else { panic!("faces") };
    // An upright edge: between two sides, both beside the top.
    let upright = b.edges.iter().find(|n| matches!(&***n, TopoName::Edge { faces: [x, y], .. } if ![x, y].iter().any(|f| ***f == top || ***f == bottom))).expect("an upright edge");
    let edge = Reference::Edge((**upright).clone());
    let top_ref = face_with_normal(b, DVec3::Z);
    t.add("moveFace", &[("moveFaces", q(vec![top_ref])), ("offsetDistance", e("5 mm"))]);
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("1 mm"))]);
    let res = t.regen();
    let f = &res.display.features[3];
    assert_eq!((&f.status, f.message.as_deref()), (&FeatureStatus::Ok, None));
}

/// A face moved through the far side of the part fails with Onshape's
/// texts (was: Ok with an empty part, or an inverted 1333 mm³ one).
#[test]
fn move_face_through_the_part_fails() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    let m = t.add("moveFace", &[("moveFaces", q(vec![top])), ("offsetDistance", e("15 mm")), ("oppositeDirection", b(true))]);
    let res = t.regen();
    assert_eq!((&res.display.features[2].status, res.display.features[2].message.as_deref()), (&FeatureStatus::Error, Some("Could not offset selected faces as requested.")), "{} m³", total_volume(&res.context));
    t.set(m, "moveFaceType", en("TRANSLATE"));
    t.set(m, "direction", q(vec![edge_axis_z()]));
    t.set(m, "translationDistance", e("15 mm"));
    let res = t.regen();
    assert_eq!((&res.display.features[2].status, res.display.features[2].message.as_deref()), (&FeatureStatus::Error, Some("Could not transform selected faces as requested.")), "{} m³", total_volume(&res.context));
}

#[test]
fn sweep_along_line_and_arc() {
    let mut t = T::new();
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), circle(DVec2::ZERO, 0.003));
    // Path on Top: line along +Y then a tangent quarter arc turning to +X.
    let mut path = noshape_sketch::Sketch::new();
    let l = path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.05));
    let a = path.add_arc(DVec2::new(0.02, 0.05), DVec2::new(0.02, 0.07), DVec2::new(0.0, 0.05));
    let pid = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let r = t.regions(prof)[0].clone();
    t.add("sweep", &[("profiles", q(vec![r])), ("path", q(vec![Reference::SketchEntity { sketch: pid, entity: l.0 }, Reference::SketchEntity { sketch: pid, entity: a.0 }]))]);
    let res = t.ok();
    let len = 0.05 + 0.5 * PI * 0.02;
    let v = total_volume(&res.context);
    assert!(near(v, PI * 0.003f64.powi(2) * len, 2e-3), "{v}");
}

#[test]
fn mirror_feature_pattern_of_pocket() {
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("50 mm"))]);
    t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(pl)]))]);
    let res = t.ok();
    let removed = 0.1 * 0.02 * 0.01 - total_volume(&res.context);
    assert!(near(removed, 2.0 * PI * 0.003f64.powi(2) * 0.005, 1e-3), "{removed}");
    assert_eq!(res.context.bodies[0].faces.len(), 6 + 4);
}

/// hole.fs: a blind hole started from a sketch plane above the part that
/// ends before reaching it cuts nothing and fails ("None of the holes
/// intersected a part."); the counterbore check comes before the points.
#[test]
fn hole_misses_and_order_as_onshape() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("40 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.03, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("startStyle", en("SKETCH")), ("holeDepthV3", e("5 mm"))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("None of the holes intersected a part.")));

    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    t.add("hole", &[("unitsSystem", en("METRIC")), ("styleV2", en("C_BORE")), ("holeDiameterV3", e("10 mm")), ("cBoreDiameterV3", e("8 mm"))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!(st.message.as_deref(), Some("The counterbore diameter must be larger than the hole diameter."));
}

/// Block 40×20×10 with a sketch point at (20, 10) on its top.
fn hole_block(t: &mut T) -> (FeatureId, u32) {
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.02, 0.01));
    (t.sketch(Reference::FeaturePlane(pl), sk), p.0)
}

/// Live L47, L61 ("psb L46-61 hole"): a countersink deeper than its blind
/// hole is allowed (6969.1508 mm³ left); Up to next with a 2 mm offset puts
/// the tip's apex 2 mm before the bottom (shaft 6.0923 deep) and the Depth
/// field reads 4.092.
#[test]
fn hole_countersink_and_offset_as_live() {
    let mut t = T::new();
    let (s, p) = hole_block(&mut t);
    t.add("hole", &[
        ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])),
        ("unitsSystem", en("METRIC")),
        ("tableSynced", b(true)),
        ("styleV2", en("C_SINK")),
        ("holeDiameterV3", e("5 mm")),
        ("cSinkDiameterV3", e("20 mm")),
        ("cSinkAngleV3", e("90 deg")),
        ("holeDepthV3", e("2 mm")),
    ]);
    let r = t.ok();
    // The frustum Ø20 → Ø5 over 7.5 mm leaves 6969.165; live reports
    // 6969.1508 (0.014 mm³ apart).
    let v = total_volume(&r.context) * 1e9;
    assert!((v - 6969.1508).abs() < 0.02, "{v}");

    let mut t = T::new();
    let (s, p) = hole_block(&mut t);
    t.add("hole", &[
        ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])),
        ("unitsSystem", en("METRIC")),
        ("tableSynced", b(true)),
        ("holeDiameterV3", e("6.35 mm")),
        ("endStyleV2", en("UP_TO_NEXT")),
        ("offset", b(true)),
        ("offsetDistance", e("2 mm")),
    ]);
    let r = t.ok();
    let shown = r.display.features.last().unwrap().computed.iter().find(|(k, _)| k == "holeDepthComputedV3").map(|(_, v)| v.clone());
    match shown {
        Some(noshape_model::display::ComputedValue::Length(d)) => assert!((d * 1e3 - 4.0923).abs() < 1e-3, "{d}"),
        other => panic!("{other:?}"),
    }
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(bb.min.z.abs() < 1e-9);
}

/// Live L53: a location off the part fails the whole hole.
#[test]
fn hole_point_off_the_part_fails_the_hole() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_point(DVec2::new(0.01, 0.01));
    let off = sk.add_point(DVec2::new(0.08, 0.01));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }, Reference::SketchEntity { sketch: s, entity: off.0 }])), ("unitsSystem", en("METRIC")), ("tableSynced", b(true))]);
    let st = t.regen().display.features.last().cloned().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Hole creates invalid geometry.")));
}

/// Live L59: the Hole table lists a part's holes, one row per distinct
/// hole (A, B) with its count.
#[test]
fn hole_table_groups_holes_per_part() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_point(DVec2::new(0.01, 0.01));
    let b2 = sk.add_point(DVec2::new(0.02, 0.01));
    let c = sk.add_point(DVec2::new(0.03, 0.01));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let pt = |e: noshape_sketch::EntityId| Reference::SketchEntity { sketch: s, entity: e.0 };
    t.add("hole", &[("locations", q(vec![pt(a), pt(b2)])), ("unitsSystem", en("METRIC")), ("tableSynced", b(true)), ("holeDiameterV3", e("5 mm")), ("holeDepthV3", e("5 mm"))]);
    t.add("hole", &[("locations", q(vec![pt(c)])), ("unitsSystem", en("METRIC")), ("tableSynced", b(true)), ("holeDiameterV3", e("3 mm")), ("endStyleV2", en("THROUGH"))]);
    let r = t.ok();
    let units = UnitPrefs::default();
    let tables = noshape_model::interaction::hole_table(&r.context, &units);
    assert_eq!(tables.len(), 1);
    let rows: Vec<(String, String, String, String)> = tables[0].rows.iter().map(|r| (r.text("tag").into(), r.text("size").into(), r.text("angle").into(), r.text("qty").into())).collect();
    assert_eq!(rows, [("A".into(), "⌀5 mm ↧ 5 mm".into(), "118 deg".into(), "2".into()), ("B".into(), "⌀3 mm THRU".into(), "".into(), "1".into())]);
}

/// Live L49/L50: Tapped M6 × 1.00, Blind. A new size gives Tap clearance 0 (Depth = Tapped depth);
/// Depth 20 → clearance 15; clearance 2 → Tapped depth 18; Depth 25 →
/// clearance 7; Depth 8 → Tapped depth 1.
#[test]
fn tapped_hole_depths_stay_linked_as_live() {
    use noshape_model::features::hole_tables::link_tapped_depths;
    let units = UnitPrefs::default();
    let mut v = ParamValues::default();
    v.set("unitsSystem", ParamValue::Enum("METRIC".into()));
    v.set("styleV2", ParamValue::Enum("SIMPLE".into()));
    v.set("endStyleV2", ParamValue::Enum("BLIND".into()));
    v.set("showTappedDepth", ParamValue::Bool(true));
    v.set("isoHoleTableEx", ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M5".into()]));
    v.set("holeDepthV3", ParamValue::Expr(ExprValue::new("5 mm")));
    v.set("tappedDepthV3", ParamValue::Expr(ExprValue::new("5 mm")));
    v.set("tapClearance", ParamValue::Expr(ExprValue::new("3")));
    let step = |v: &mut ParamValues, id: &str, text: &str| -> Vec<(String, String)> {
        let prev = v.clone();
        if id == "size" {
            v.set("isoHoleTableEx", ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M6".into(), "1.00 mm".into()]));
        } else {
            v.set(id, ParamValue::Expr(ExprValue::new(text)));
        }
        let out: Vec<(String, String)> = link_tapped_depths(&prev, v, &units).into_iter().map(|(k, p)| (k.to_string(), match &p { ParamValue::Expr(e) => e.text.clone(), _ => String::new() })).collect();
        for (k, t) in &out {
            v.set(Box::leak(k.clone().into_boxed_str()), ParamValue::Expr(ExprValue::new(t.as_str())));
        }
        out
    };
    assert_eq!(step(&mut v, "size", ""), [("tapClearance".to_string(), "0".to_string())]);
    assert_eq!(step(&mut v, "holeDepthV3", "20 mm"), [("tapClearance".to_string(), "15".to_string())]);
    assert_eq!(step(&mut v, "tapClearance", "2"), [("tappedDepthV3".to_string(), "18 mm".to_string())]);
    assert_eq!(step(&mut v, "holeDepthV3", "25 mm"), [("tapClearance".to_string(), "7".to_string())]);
    assert_eq!(step(&mut v, "holeDepthV3", "8 mm"), [("tappedDepthV3".to_string(), "1 mm".to_string())]);
}

/// Live hole17-metric-tapped-m6-ok: Drilled → the remembered Tapped M5 × 0.80 with Depth 12 and Tapped depth 2.92
/// keeps both and makes the clearance 11.35; M6 × 1.00 makes it 9.08.
#[test]
fn a_new_tap_size_rederives_the_clearance_as_live() {
    use noshape_model::features::hole_tables::link_tapped_depths;
    let units = UnitPrefs::default();
    let mut v = ParamValues::default();
    v.set("unitsSystem", ParamValue::Enum("METRIC".into()));
    v.set("styleV2", ParamValue::Enum("SIMPLE".into()));
    v.set("endStyleV2", ParamValue::Enum("BLIND".into()));
    v.set("isoHoleTableEx", ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M5".into(), "0.80 mm (Coarse)".into()]));
    v.set("holeDepthV3", ParamValue::Expr(ExprValue::new("12 mm")));
    v.set("tappedDepthV3", ParamValue::Expr(ExprValue::new("2.92 mm")));
    v.set("tapClearance", ParamValue::Expr(ExprValue::new("0")));
    let texts = |out: Vec<(&'static str, ParamValue)>| -> Vec<(String, String)> { out.into_iter().map(|(k, p)| (k.to_string(), match &p { ParamValue::Expr(e) => e.text.clone(), _ => String::new() })).collect() };
    let prev = v.clone();
    v.set("showTappedDepth", ParamValue::Bool(true));
    assert_eq!(texts(link_tapped_depths(&prev, &v, &units)), [("tapClearance".to_string(), "11.35".to_string())]);
    v.set("tapClearance", ParamValue::Expr(ExprValue::new("11.35")));
    let prev = v.clone();
    v.set("isoHoleTableEx", ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M6".into(), "1.00 mm (Coarse)".into()]));
    assert_eq!(texts(link_tapped_depths(&prev, &v, &units)), [("tapClearance".to_string(), "9.08".to_string())]);
}

/// Live L52: Drilled 1/4 with Diameter 0.3 in reads "Parameters have been
/// overridden. Check input."; changing only the counterbore doesn't.
#[test]
fn hole_overridden_parameters_info() {
    let info = |extra: &[(&str, ParamValue)]| -> Option<String> {
        let mut t = T::new();
        let (s, p) = hole_block(&mut t);
        let mut ps: Vec<(&str, ParamValue)> = vec![("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])), ("unitsSystem", en("INCH")), ("tableSynced", b(true))];
        ps.extend(extra.iter().cloned());
        t.add("hole", &ps);
        let r = t.ok();
        let st = r.display.features.last().unwrap();
        (st.status == FeatureStatus::Info).then(|| st.message.clone().unwrap_or_default())
    };
    let path = |k: &str| (k.to_string(), ParamValue::Lookup(vec!["Drilled".into(), "1/4 (0.25)".into()]));
    let (k1, p1) = path("ansiHoleTableEx");
    assert_eq!(info(&[(Box::leak(k1.clone().into_boxed_str()), p1.clone()), ("holeDiameterV3", e("0.3 in"))]).as_deref(), Some("Parameters have been overridden. Check input."));
    // Never synced from the table (a REST-built hole, the 30-feature part's "Ø 6 mm THRU" with Drill size 1/4): the
    // same info (live H1–H5, HOLE-SIZE-NO-DIAMETER).
    assert_eq!(info(&[(Box::leak(k1.into_boxed_str()), p1), ("holeDiameterV3", e("6 mm")), ("tableSynced", b(false))]).as_deref(), Some("Parameters have been overridden. Check input."));
    let (k2, p2) = path("ansiHoleTable");
    assert_eq!(info(&[(Box::leak(k2.into_boxed_str()), p2), ("styleV2", en("C_BORE")), ("holeDiameterV3", e("0.25 in")), ("cBoreDiameterV3", e("0.5 in")), ("cBoreDepthV3", e("0.1 in"))]), None);
}

/// Live L41: a Feature pattern of a sketch only copies the sketch to each
/// instance (no part); Reapply on adds the blue info.
#[test]
fn feature_pattern_of_a_sketch_copies_it() {
    for reapply in [false, true] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
        let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.01, 0.01), 0.003));
        let fp = t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(s)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("3")), ("fullFeaturePattern", b(reapply))]);
        let res = t.ok();
        let st = res.display.features.last().unwrap();
        assert_eq!(st.status, if reapply { FeatureStatus::Info } else { FeatureStatus::Ok }, "{:?}", st.message);
        assert_eq!(solids(&res.context).len(), 1);
        let src = res.context.sketches.iter().find(|k| k.feature == s).unwrap().frame.origin;
        let copies: Vec<_> = res.context.sketches.iter().filter(|k| res.context.sketch_copies.iter().any(|(p, c)| *p == fp && *c == k.feature)).collect();
        assert_eq!(copies.len(), 2);
        for (i, c) in copies.iter().enumerate() {
            assert!((c.frame.origin - src).abs_diff_eq(DVec3::X * 0.02 * (i + 1) as f64, 1e-9), "{:?}", c.frame.origin);
            assert_eq!(c.regions.len(), 1);
        }
        // A copy's region can be extruded like the sketch's.
        let r = t.regions(copies[1].feature)[0].clone();
        t.extrude(r, "5 mm", "NEW");
        let res = t.ok();
        assert_eq!(solids(&res.context).len(), 2);
    }
}

/// Live L22 ("psb L22-24 rib"): an open box 40×20×10 (walls 2) and ribs on
/// its mid plane, 2.5 mm, parallel to the sketch plane, with and without
/// "Extend profiles to part".
#[test]
fn rib_extend_profiles_as_live() {
    let run = |a: (f64, f64), b2: (f64, f64), extend: bool| -> Result<f64, String> {
        let mut t = T::new();
        let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
        let r = t.regions(ps)[0].clone();
        let cut = t.extrude(r, "8 mm", "REMOVE");
        t.set(cut, "oppositeDirection", b(true));
        let v0 = total_volume(&t.ok().context);
        assert!((v0 * 1e9 - 3392.0).abs() < 1e-6, "{}", v0 * 1e9);
        let mid = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Front)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm")), ("oppositeDirection", b(true))]);
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(a.0, a.1), DVec2::new(b2.0, b2.1));
        let s = t.sketch(Reference::FeaturePlane(mid), sk);
        t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e("2.5 mm")), ("extendProfilesUpToPart", b(extend))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap();
        match st.status {
            FeatureStatus::Ok => Ok(total_volume(&res.context) * 1e9),
            _ => Err(st.message.clone().unwrap_or_default()),
        }
    };
    let ok = |r: Result<f64, String>, v: f64| {
        let got = r.unwrap();
        assert!((got - v).abs() < 1e-3, "{got} vs {v}");
    };
    ok(run((0.01, 0.008), (0.03, 0.008), false), 3692.0);
    ok(run((0.01, 0.008), (0.03, 0.008), true), 3932.0);
    ok(run((0.002, 0.01), (0.038, 0.01), false), 4112.0);
    ok(run((0.002, 0.015), (0.038, 0.015), false), 4562.0);
    assert_eq!(run((0.002, 0.015), (0.038, 0.015), true), Err("Failed to create a rib from a selected profile.".into()));
}

/// std rib.fs endNeedsExtension (live c2-lora-enclosure-ribs' Ribs: 177 faces as live): a profile end on a face it
/// points into runs into that part, an end on an edge too (a boss's top rim) and one a micron short of the face (its
/// x 35 rib, 0.61 um short of the wall). An open box 40 x 20 x 10 (walls 2), a boss R3 at (20, 10) on its floor, a 1 mm
/// rib from the wall to the boss on the top plane: the same part as a profile drawn into both.
#[test]
fn a_rib_ending_on_a_rim_or_just_short_of_a_wall_runs_into_it() {
    let run = |x0: f64, x1: f64| -> (f64, usize) {
        let mut t = T::new();
        let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        let plane = |t: &mut T, mm: &str| t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(mm))]);
        let top = plane(&mut t, "10 mm");
        let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
        let r = t.regions(ps)[0].clone();
        let cut = t.extrude(r, "8 mm", "REMOVE");
        t.set(cut, "oppositeDirection", b(true));
        let floor = plane(&mut t, "2 mm");
        let bs = t.sketch(Reference::FeaturePlane(floor), circle(DVec2::new(0.02, 0.01), 0.003));
        let r = t.regions(bs)[0].clone();
        t.extrude(r, "8 mm", "ADD");
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(x0, 0.01), DVec2::new(x1, 0.01));
        let s = t.sketch(Reference::FeaturePlane(top), sk);
        t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e("1 mm")), ("ribExtrusionDirection", en("NORMAL_TO_SKETCH_PLANE")), ("oppositeDirection", b(true))]);
        let res = t.ok();
        assert_eq!(res.context.bodies.len(), 1);
        let b = &res.context.bodies[0];
        (b.shape.volume().unwrap() * 1e9, b.shape.count(noshape_kernel::ShapeType::Face))
    };
    let (v, faces) = run(0.001, 0.02);
    // The box 3392, the boss 72 pi, the rib 8 high over y 9.5..10.5 from the wall (x 2) to the boss (x 20 - sqrt(9 - u²)).
    let rib = 8.0 * (18.0 - (0.5 * 8.75f64.sqrt() + 9.0 * (1.0f64 / 6.0).asin()));
    assert!((v - (3392.0 + 72.0 * std::f64::consts::PI + rib)).abs() < 0.05, "{v}");
    for (x0, x1) in [(0.002, 0.017), (0.002 + 0.61e-6, 0.017)] {
        let (w, f) = run(x0, x1);
        assert!((w - v).abs() < 1e-6 && f == faces, "{x0} -> {x1}: {w} mm3, {f} faces; drawn into both: {v}, {faces}");
    }
}

/// Live L24 (request 1620): an L of two lines (one along the rim) normal to
/// the mid plane: only the leg that spans the pocket becomes a rib (x 19..21,
/// y 10..18, z 2..10 at 2 mm); the rim leg goes as excess (qa RIB-CHAIN-NORMAL).
#[test]
fn rib_of_an_l_normal_to_its_plane_as_live() {
    let run = |thickness: &str, merge: bool| -> Vec<(f64, usize, DVec3, DVec3)> {
        let mut t = T::new();
        let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
        let r = t.regions(ps)[0].clone();
        let cut = t.extrude(r, "8 mm", "REMOVE");
        t.set(cut, "oppositeDirection", b(true));
        let mid = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Front)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm")), ("oppositeDirection", b(true))]);
        let mut sk = noshape_sketch::Sketch::new();
        let p0 = sk.add_point(DVec2::new(0.002, 0.01));
        let p1 = sk.add_point(DVec2::new(0.02, 0.01));
        let p2 = sk.add_point(DVec2::new(0.02, 0.002));
        let a = sk.add_line_between(p0, p1).unwrap();
        let l = sk.add_line_between(p1, p2).unwrap();
        let s = t.sketch(Reference::FeaturePlane(mid), sk);
        let profiles = q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }, Reference::SketchEntity { sketch: s, entity: l.0 }]);
        t.add("rib", &[("profiles", profiles), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e(thickness)), ("ribExtrusionDirection", en("NORMAL_TO_SKETCH_PLANE")), ("mergeRibs", b(merge))]);
        let res = t.ok();
        res.context
            .bodies
            .iter()
            .map(|b| {
                let bb = b.shape.bounding_box(true).unwrap();
                (b.shape.volume().unwrap() * 1e9, b.shape.count(noshape_kernel::ShapeType::Face), bb.min * 1e3, bb.max * 1e3)
            })
            .collect()
    };
    let merged = run("2 mm", true);
    assert_eq!(merged.len(), 1);
    assert!((merged[0].0 - 3520.0).abs() < 1e-6, "{merged:?}");
    let apart = run("2 mm", false);
    assert_eq!(apart.len(), 2, "{apart:?}");
    let (v, faces, lo, hi) = apart[1];
    assert!((v - 128.0).abs() < 1e-6 && faces == 6, "{apart:?}");
    assert!((lo - DVec3::new(19.0, 10.0, 2.0)).length() < 1e-6 && (hi - DVec3::new(21.0, 18.0, 10.0)).length() < 1e-6, "{lo} {hi}");
    let thick = run("2.5 mm", true);
    assert!((thick[0].0 - 3552.0).abs() < 1e-6, "{thick:?}");
}

/// Unmerged ribs are a part each where they cross too (rib.fs: one body per profile, no Boolean; live
/// c2-genesis-trunk-hanger's Rib 2, five 6-face boxes): the + across the open box's pocket, Merge ribs off: the box and
/// two 6-face ribs, 576 and 256 mm³.
#[test]
fn crossing_ribs_unmerged_are_a_part_each() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
    let r = t.regions(ps)[0].clone();
    let cut = t.extrude(r, "8 mm", "REMOVE");
    t.set(cut, "oppositeDirection", b(true));
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_line(DVec2::new(0.002, 0.01), DVec2::new(0.038, 0.01));
    let c = sk.add_line(DVec2::new(0.02, 0.002), DVec2::new(0.02, 0.018));
    let s = t.sketch(Reference::FeaturePlane(top), sk);
    let profiles = q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }, Reference::SketchEntity { sketch: s, entity: c.0 }]);
    t.add("rib", &[("profiles", profiles), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e("2 mm")), ("ribExtrusionDirection", en("NORMAL_TO_SKETCH_PLANE")), ("oppositeDirection", b(true)), ("mergeRibs", b(false))]);
    let res = t.ok();
    let mut ribs: Vec<(i64, usize)> = res.context.bodies.iter().skip(1).map(|b| ((b.shape.volume().unwrap() * 1e9).round() as i64, b.shape.faces().len())).collect();
    ribs.sort();
    assert_eq!((res.context.bodies.len(), ribs), (3, vec![(256, 6), (576, 6)]));
}

/// Crossing ribs as rib.fs builds them: each against the part as it was, all merged at once (one Boolean): two ribs
/// across the open box's pocket in a +, 2 mm, down to its floor: 576 + 256 - 32 mm³ more.
#[test]
fn crossing_ribs_merge_as_one() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
    let r = t.regions(ps)[0].clone();
    let cut = t.extrude(r, "8 mm", "REMOVE");
    t.set(cut, "oppositeDirection", b(true));
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_line(DVec2::new(0.002, 0.01), DVec2::new(0.038, 0.01));
    let c = sk.add_line(DVec2::new(0.02, 0.002), DVec2::new(0.02, 0.018));
    let s = t.sketch(Reference::FeaturePlane(top), sk);
    let profiles = q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }, Reference::SketchEntity { sketch: s, entity: c.0 }]);
    t.add("rib", &[("profiles", profiles), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e("2 mm")), ("ribExtrusionDirection", en("NORMAL_TO_SKETCH_PLANE")), ("oppositeDirection", b(true))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let v = total_volume(&res.context) * 1e9;
    assert!((v - (3392.0 + 576.0 + 256.0 - 32.0)).abs() < 1e-6, "{v}");
}

/// rib.fs cuts each rib against all the selected parts at once (c2-genesis-trunk-hanger's Rib 1): a rib across the open
/// box's pocket, through an r 3 boss standing in it as a part of its own, stops at the boss on either side. Unmerged,
/// two ribs of 448 and 128 mm³ less half the boss's share each (8 mm × the r 3 circle's 2 mm wide strip), not one
/// 576 mm³ rib through the boss; merged, the box, the boss and both ribs are one part.
#[test]
fn a_rib_stops_at_every_selected_part() {
    let strip = 8.0 * 2.0 * (8f64.sqrt() + 9.0 * (1.0f64 / 3.0).asin());
    for merge in [false, true] {
        let mut t = T::new();
        let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let ps = t.sketch(Reference::FeaturePlane(top), rect(0.002, 0.002, 0.038, 0.018));
        let r = t.regions(ps)[0].clone();
        let cut = t.extrude(r, "8 mm", "REMOVE");
        t.set(cut, "oppositeDirection", b(true));
        let floor = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("2 mm"))]);
        let bs = t.sketch(Reference::FeaturePlane(floor), circle(DVec2::new(0.03, 0.01), 0.003));
        let br = t.regions(bs)[0].clone();
        let boss = t.extrude(br, "8 mm", "NEW");
        let mut sk = noshape_sketch::Sketch::new();
        let a = sk.add_line(DVec2::new(0.002, 0.01), DVec2::new(0.038, 0.01));
        let s = t.sketch(Reference::FeaturePlane(top), sk);
        let parts = q(vec![Reference::Body(BodyId { feature: x, index: 0 }), Reference::Body(BodyId { feature: boss, index: 0 })]);
        t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }])), ("parts", parts), ("thickness", e("2 mm")), ("ribExtrusionDirection", en("NORMAL_TO_SKETCH_PLANE")), ("oppositeDirection", b(true)), ("mergeRibs", b(merge))]);
        let res = t.ok();
        if merge {
            let v = total_volume(&res.context) * 1e9;
            let want = 3392.0 + 72.0 * std::f64::consts::PI + 576.0 - strip;
            assert_eq!(res.context.bodies.len(), 1);
            assert!((v - want).abs() < 1e-3, "{v} vs {want}");
            continue;
        }
        let mut ribs: Vec<(f64, usize)> = res.context.bodies.iter().skip(2).map(|b| (b.shape.volume().unwrap() * 1e9, b.shape.faces().len())).collect();
        ribs.sort_by(|p, q| p.0.total_cmp(&q.0));
        assert_eq!(res.context.bodies.len(), 4);
        for ((v, faces), want) in ribs.iter().zip([128.0 - strip / 2.0, 448.0 - strip / 2.0]) {
            assert!((v - want).abs() < 1e-3 && *faces == 6, "{ribs:?}");
        }
    }
}

/// qa RIB-CLOSED-PROFILE-MSG: a closed profile parallel to the sketch plane
/// fails with rib.fs's RIB_ONLY_OPEN_PROFILES, before anything else.
#[test]
fn rib_of_a_closed_profile_parallel_to_its_plane_says_why() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let c = sk.add_circle(DVec2::new(0.02, 0.005), 0.003);
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: c.0 }])), ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])), ("thickness", e("2 mm"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Only open sketch profiles can be used when rib direction is parallel to sketch plane."));
}

/// rib.fs applyDraft, live G33c (a U channel: plate 60×40×5, walls 5 thick
/// and 30 high at both ends): the 4 mm rib from a line at z 25 across the
/// channel, drafted 3°, widens toward the plate (27048.155585660817 mm³;
/// 26000 without draft). Normal to a sketch plane at z 15 drafts too.
#[test]
fn rib_draft_as_live() {
    let run = |normal: bool, draft: Option<bool>| -> f64 {
        let mut t = T::new();
        let (_, x) = t.block(0.0, -0.02, 0.06, 0.02, "5 mm");
        for x0 in [0.0, 0.055] {
            let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(x0, -0.02, x0 + 0.005, 0.02));
            let r = t.regions(s)[0].clone();
            t.extrude(r, "30 mm", "ADD");
        }
        assert!((total_volume(&t.ok().context) * 1e9 - 22000.0).abs() < 1e-6);
        let mut sk = noshape_sketch::Sketch::new();
        let (plane, l) = if normal {
            let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("15 mm"))]);
            (Reference::FeaturePlane(pl), sk.add_line(DVec2::new(0.005, 0.0), DVec2::new(0.055, 0.0)))
        } else {
            // Front: sketch x = X, y = Z.
            (Reference::Plane(DatumPlane::Front), sk.add_line(DVec2::new(0.005, 0.025), DVec2::new(0.055, 0.025)))
        };
        let s = t.sketch(plane, sk);
        let rib = t.add(
            "rib",
            &[
                ("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])),
                ("parts", q(vec![Reference::Body(BodyId { feature: x, index: 0 })])),
                ("thickness", e("4 mm")),
                ("ribExtrusionDirection", en(if normal { "NORMAL_TO_SKETCH_PLANE" } else { "PARALLEL_TO_SKETCH_PLANE" })),
                ("hasDraft", b(draft.is_some())),
                ("draftAngle", e("3 deg")),
                ("draftOpposite", b(draft == Some(true))),
            ],
        );
        // The arrow as offered: whichever side reaches the plate.
        let mut msgs = Vec::new();
        for flip in [true, false] {
            t.set(rib, "oppositeDirection", b(flip));
            let res = t.regen();
            let st = res.display.features.last().unwrap();
            if st.status == FeatureStatus::Ok {
                return total_volume(&res.context) * 1e9;
            }
            msgs.push(st.message.clone());
        }
        panic!("no rib (normal {normal}, draft {draft:?}): {msgs:?}");
    };
    let near_v = |got: f64, want: f64| assert!((got - want).abs() < 1e-6, "{got} vs {want}");
    near_v(run(false, None), 26000.0);
    near_v(run(false, Some(false)), 27048.155585660817);
    // Opposite: narrower toward the plate, 4 − 2·20·tan 3° at z 5.
    near_v(run(false, Some(true)), 22000.0 + 50.0 * 20.0 * (4.0 - 20.0 * 3f64.to_radians().tan()));
    near_v(run(true, None), 24000.0);
    near_v(run(true, Some(false)), 22000.0 + 50.0 * 10.0 * (4.0 + 10.0 * 3f64.to_radians().tan()));
}

/// Live "lp wall over" (behaviours "URGENT (10-22)") with 5 instances, as
/// the user's shot of 2026-10-23 and live 2256–2262: the failing Feature
/// pattern carries a ghost of every instance it couldn't make (the wall's
/// tool body and the floor and end face it merged into, moved there).
#[test]
fn failed_feature_pattern_shows_its_instances() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    // Right plane: sketch x = world Y, y = Z.
    let s = t.sketch(Reference::Plane(DatumPlane::Right), rect(-0.001, 0.0, 0.021, 0.011));
    let r = t.regions(s)[0].clone();
    let w = t.extrude(r, "0.5 mm", "ADD");
    let res = t.regen();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.05, 0.0, 0.0));
    t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(w)])), ("directionOne", q(vec![edge])), ("distance", e("2 mm")), ("instanceCount", e("5"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    let m = st.error_mesh.as_ref().expect("error geometry");
    // 4 ghosts × (the wall's 6 faces + the floor it merged into; the end
    // face it merged into is just the wall's own end face).
    assert_eq!(m.face_ranges.len(), 28);
    let xs: Vec<f32> = m.positions.iter().map(|p| p[0]).collect();
    let (lo, hi) = xs.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    // 2 to 8 mm along the edge (its direction either way), the floor's
    // copies running the block's length.
    let fwd = (lo - 0.002).abs() < 1e-6 && (hi - 0.108).abs() < 1e-6;
    let back = (lo + 0.008).abs() < 1e-6 && (hi - 0.098).abs() < 1e-6;
    assert!(fwd || back, "{lo} {hi}");
    // Reapply on: no error, no error geometry.
    let lp = t.ps.features.last().unwrap().id;
    t.set(lp, "fullFeaturePattern", b(true));
    let res = t.regen();
    assert!(res.display.features.last().unwrap().error_mesh.is_none());
}

/// Live L56/L57: two stacked parts and a point on the top one. A hole with
/// no Merge scope fails "No target parts selected for hole." on the scope
/// and reports the parts it reaches (the dialog's default): Blind 5 the top
/// part, 15 both. Holes saved before that rule cut every part.
#[test]
fn hole_merge_scope_as_live() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(top), rect(0.0, 0.0, 0.04, 0.02));
    let r = t.regions(s)[0].clone();
    let bx = t.extrude(r, "10 mm", "NEW");
    let top2 = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.02, 0.01));
    let ps = t.sketch(Reference::FeaturePlane(top2), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: ps, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("scope", q(vec![])), ("holeDiameterV3", e("5 mm")), ("holeDepthV3", e("5 mm"))]);
    let reached = |t: &mut T| {
        let r = t.regen();
        let st = r.display.features.last().unwrap().clone();
        assert_eq!(st.message.as_deref(), Some("No target parts selected for hole."));
        assert_eq!(st.faulty, vec!["scope".to_string()]);
        st.touched.iter().map(|b| b.feature).collect::<Vec<_>>()
    };
    assert_eq!(reached(&mut t), vec![bx]);
    t.set(h, "holeDepthV3", e("15 mm"));
    let mut both = reached(&mut t);
    both.sort();
    let mut want = vec![a, bx];
    want.sort();
    assert_eq!(both, want);
    // With the scope the dialog fills in, the hole cuts both parts.
    t.set(h, "scope", q(vec![Reference::Body(BodyId { feature: a, index: 0 }), Reference::Body(BodyId { feature: bx, index: 0 })]));
    let res = t.ok();
    assert!(res.display.features.last().unwrap().touched.len() == 2);
    // A hole saved before the rule (no scope) is upgraded on load and cuts as before.
    t.set(h, "scope", q(vec![]));
    t.ps.scope_rule = noshape_model::partstudio::ScopeRule(3);
    t.ps.upgrade_saved_params();
    assert!(t.ps.features.iter().find(|f| f.id == h).unwrap().params.bool("legacyAllParts"));
    t.ok();
}

/// Live B452 (hole-gap-plates): two plates 10 mm apart and a point on the upper one. Up to next stops at the upper
/// plate (depth 5 mm, Merge scope that plate); Through all and Blind 25 reach both.
#[test]
fn hole_over_a_gap_reaches_as_live() {
    let mut t = T::new();
    let (_, lower) = t.block(0.0, 0.0, 0.04, 0.03, "5 mm");
    let at = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("15 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(at), rect(0.0, 0.0, 0.04, 0.03));
    let r = t.regions(s)[0].clone();
    let upper = t.extrude(r, "5 mm", "NEW");
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.02, 0.015));
    let ps = t.sketch(Reference::FeaturePlane(top), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: ps, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("scope", q(vec![])), ("holeDiameterV3", e("5 mm")), ("holeDepthV3", e("25 mm"))]);
    let mut both = vec![lower, upper];
    both.sort();
    for (end, want) in [("UP_TO_NEXT", vec![upper]), ("THROUGH", both.clone()), ("BLIND", both.clone())] {
        t.set(h, "endStyleV2", en(end));
        let r = t.regen();
        let st = r.display.features.last().unwrap().clone();
        assert_eq!(st.message.as_deref(), Some("No target parts selected for hole."), "{end}");
        let mut got: Vec<_> = st.touched.iter().map(|b| b.feature).collect();
        got.sort();
        assert_eq!(got, want, "{end}: the parts it reaches");
    }
    t.set(h, "endStyleV2", en("UP_TO_NEXT"));
    t.set(h, "scope", q(vec![Reference::Body(BodyId { feature: upper, index: 0 })]));
    let r = t.ok();
    match r.display.features.last().unwrap().computed.iter().find(|(k, _)| k == "holeDepthComputedV3").map(|(_, v)| v.clone()) {
        Some(noshape_model::display::ComputedValue::Length(d)) => assert!((d * 1e3 - 5.0).abs() < 1e-6, "{d}"),
        other => panic!("{other:?}"),
    }
}

/// Sheet metal saved before std ran it (ScopeRule < 5) stays native on load;
/// other old studios and new ones run std.
#[test]
fn sheet_metal_saved_natively_is_marked_on_load() {
    use noshape_model::partstudio::{PartStudio, ScopeRule};
    let mut t = T::new();
    t.add("sheetMetalStart", &[]);
    let mut old = t.ps.clone();
    old.scope_rule = ScopeRule(4);
    old.upgrade_saved_params();
    assert!(old.legacy_sheet_metal);
    // Saved again and loaded: still native.
    let mut again: PartStudio = serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();
    again.upgrade_saved_params();
    assert!(again.legacy_sheet_metal);
    let mut plain = PartStudio::new();
    plain.scope_rule = ScopeRule(4);
    plain.upgrade_saved_params();
    assert!(!plain.legacy_sheet_metal);
    t.ps.upgrade_saved_params();
    assert!(!t.ps.legacy_sheet_metal, "a studio saved under std");
}

/// Live L40/L42: instances off the part. A face pattern fails "Pattern
/// could not be created on the same part." and makes no part; a Feature
/// pattern (Reapply off) skips an off-part instance silently and fails when
/// every instance is off.
#[test]
fn pattern_instances_off_the_part_as_live() {
    let pocket = PI * 0.003f64.powi(2) * 0.005;
    let v0 = 0.1 * 0.02 * 0.01;
    // Face pattern of the pocket, instance 2 at x = 105 (off the 100 mm block).
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    let res = t.ok();
    let body = &res.context.bodies[0];
    let faces: Vec<Reference> = body.faces.iter().filter(|n| n.creator() == Some(cut)).map(|n| Reference::Face((**n).clone())).collect();
    t.add("linearPattern", &[("patternType", en("FACE")), ("faces", q(faces)), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("95 mm")), ("instanceCount", e("2"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Pattern could not be created on the same part."));
    assert!(st.faulty.is_empty());
    assert_eq!(res.context.bodies.len(), 1);
    // Feature pattern, 50 mm × 3: x = 60 cut, x = 110 off the part, silently.
    let mut t = T::new();
    let (_, _, cut) = pocket_setup(&mut t);
    t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("50 mm")), ("instanceCount", e("3"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(near(v0 - total_volume(&res.context), 2.0 * pocket, 1e-3));
    // Toward −x every instance is off the part: an error.
    let lp = t.ps.features.last().unwrap().id;
    t.set(lp, "distance", e("20 mm"));
    t.set(lp, "instanceCount", e("2"));
    t.set(lp, "oppositeDirection", b(true));
    let res = t.regen();
    assert_eq!(res.display.features.last().unwrap().status, FeatureStatus::Error);
    assert_eq!(res.context.bodies.len(), 1);
}

/// linearPattern.fs / circularPattern.fs: skipping the seed (index 0) or an
/// index past the count is an info, the seed's first.
#[test]
fn pattern_skip_instance_infos() {
    let msg = |items: Vec<i64>| -> Option<String> {
        let mut t = T::new();
        let (_, _, cut) = pocket_setup(&mut t);
        let rows = items
            .iter()
            .map(|i| {
                let mut v = ParamValues::default();
                v.set("index1", e(&i.to_string()));
                v.set("index2", e("0"));
                v
            })
            .collect();
        t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("directionOne", q(vec![x_axis_dir()])), ("distance", e("20 mm")), ("instanceCount", e("3")), ("skipInstances", b(true)), ("skippedInstances", ParamValue::Array(rows))]);
        let r = t.regen();
        let st = r.display.features.last().unwrap();
        (st.status == FeatureStatus::Info).then(|| st.message.clone().unwrap_or_default())
    };
    assert_eq!(msg(vec![1]), None);
    assert_eq!(msg(vec![5]).as_deref(), Some("Index is outside patterned instance count."));
    assert_eq!(msg(vec![5, 0]).as_deref(), Some("Original pattern instance will not be skipped."));
}

/// path.fs / curvePattern.fs: the path starts at the end nearer the seed
/// (a line drawn the other way gives the same instances), and a start away
/// from the seed gives the info.
#[test]
fn curve_pattern_start_as_fs() {
    let run = |a: (f64, f64), b2: (f64, f64)| {
        let mut t = T::new();
        let (_, x) = t.block(0.0, 0.0, 0.01, 0.01, "10 mm");
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(a.0, a.1), DVec2::new(b2.0, b2.1));
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        t.add("curvePattern", &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("edges", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("instanceCount", e("5"))]);
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        let maxx = res.context.bodies.iter().map(|b| b.shape.bounding_box(true).unwrap().max.x).fold(0.0, f64::max);
        (st.status, st.message, maxx)
    };
    let (st, msg, maxx) = run((0.1, 0.0), (0.0, 0.0));
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((maxx - 0.11).abs() < 1e-6, "{maxx}");
    let (st, msg, _) = run((0.05, 0.0), (0.15, 0.0));
    assert_eq!(st, FeatureStatus::Info);
    assert_eq!(msg.as_deref(), Some("For best results ensure that the path start point and pattern seed are touching."));
}

/// curvePattern.fs, Distance spacing on a closed path (qa5 L45b): the limit
/// is checked on the exact path length with the gap back to the start (live
/// L45: 25 mm × 3 on a 100 mm circle is OK, 25 mm × 4 is not), and instance i
/// sits at path parameter d·i / (L − d), so 10 mm × 3 lands at 40° and 80°.
#[test]
fn curve_pattern_distance_on_closed_path_as_fs() {
    use noshape_model::display::BodyKind;
    let r = 0.1 / std::f64::consts::TAU;
    let run = |d: &str, n: &str| {
        let mut t = T::new();
        let (_, x) = t.block(r - 0.005, -0.005, r + 0.005, 0.005, "10 mm");
        let mut sk = noshape_sketch::Sketch::new();
        let c = sk.add_circle(DVec2::ZERO, r);
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        t.add(
            "curvePattern",
            &[
                ("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])),
                ("edges", q(vec![Reference::SketchEntity { sketch: s, entity: c.0 }])),
                ("spacingType", en("DISTANCE")),
                ("distance", e(d)),
                ("instanceCount", e(n)),
            ],
        );
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        let mut angles: Vec<f64> = res
            .context
            .bodies
            .iter()
            .filter(|b| b.kind == BodyKind::Solid)
            .map(|b| {
                let bb = b.shape.bounding_box(true).unwrap();
                let m = (bb.min + bb.max) * 0.5;
                m.y.atan2(m.x).to_degrees().rem_euclid(360.0)
            })
            .collect();
        angles.sort_by(f64::total_cmp);
        (st, angles)
    };
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.2);
    let (st, angles) = run("25 mm", "3");
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    assert!(near(&angles, &[0.0, 120.0, 240.0]), "{angles:?}");
    let (st, angles) = run("10 mm", "3");
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    assert!(near(&angles, &[0.0, 40.0, 80.0]), "{angles:?}");
    let (st, _) = run("25 mm", "4");
    assert_eq!(st.message.as_deref(), Some("Cannot create a curve pattern when the entered distance is larger than the path length."));
    assert_eq!(st.faulty, vec!["distance".to_string()]);
}

/// curvePattern.fs places instances on the exact path (evPathTangentLines), not on a polyline through it: on a quarter
/// arc of R20, 6 instances sit every 18° at radius 20 mm (live c2-curve-pattern-composite: bars along arcs were 0.5 µm
/// off, 0.7 mm³ each, from the chords).
#[test]
fn curve_pattern_instances_lie_on_the_exact_arc() {
    use noshape_model::display::BodyKind;
    let r = 0.02;
    let mut t = T::new();
    let (_, x) = t.block(r - 0.005, -0.005, r + 0.005, 0.005, "10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_arc(DVec2::ZERO, DVec2::new(r, 0.0), DVec2::new(0.0, r));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("curvePattern", &[("entities", q(vec![body_ref(&BodyId { feature: x, index: 0 })])), ("edges", q(vec![Reference::SketchEntity { sketch: s, entity: a.0 }])), ("instanceCount", e("6"))]);
    let res = t.regen();
    let st = res.display.features.last().unwrap().clone();
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    let mut centres: Vec<DVec2> = res
        .context
        .bodies
        .iter()
        .filter(|b| b.kind == BodyKind::Solid)
        .map(|b| {
            let bb = b.shape.bounding_box(true).unwrap();
            let m = (bb.min + bb.max) * 0.5;
            DVec2::new(m.x, m.y)
        })
        .collect();
    centres.sort_by(|a, b| a.y.atan2(a.x).total_cmp(&b.y.atan2(b.x)));
    assert_eq!(centres.len(), 6);
    for (k, c) in centres.iter().enumerate() {
        assert!((c.length() - r).abs() < 1e-9, "instance {k}: radius {}", c.length());
        assert!((c.y.atan2(c.x).to_degrees() - 18.0 * k as f64).abs() < 1e-6, "instance {k}: {}°", c.y.atan2(c.x).to_degrees());
    }
}

/// hole.fs HOLE_TAP_TOO_DEEP: a tapped depth past the hole's depth in the part is an info (the hole leaves the 10 mm
/// block; Depth = Tapped depth + Tap clearance × pitch, or HOLE_INCONSISTENT_TAP_INFO warns instead).
#[test]
fn hole_tapped_depth_readjusted_info() {
    let msg = |depth: &str, tapped: &str| -> Option<String> {
        let mut t = T::new();
        let (s, p) = hole_block(&mut t);
        t.add(
            "hole",
            &[
                ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p }])),
                ("unitsSystem", en("METRIC")),
                ("isoHoleTableEx", ParamValue::Lookup(vec!["Tapped".into(), "Straight tap".into(), "M6".into(), "1.00 mm (Coarse)".into(), "None".into()])),
                ("showTappedDepth", b(true)),
                ("holeDepthV3", e(depth)),
                ("tappedDepthV3", e(tapped)),
                ("tapClearance", e("1")),
            ],
        );
        let r = t.regen();
        let st = r.display.features.last().unwrap();
        (st.status == FeatureStatus::Info).then(|| st.message.clone().unwrap_or_default())
    };
    assert_eq!(msg("7 mm", "6 mm"), None);
    assert_eq!(msg("12 mm", "11 mm").as_deref(), Some("Tapped depth readjusted. Tapped depth input is greater than minimum computed Hole depth. Learn more"));
}

/// draft.fs: a parting edge along the pull direction fails on the field.
#[test]
fn draft_parting_edge_parallel_to_pull() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let res = t.ok();
    // A vertical edge of the block, pull along +Z.
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.0, 0.0, 0.005));
    t.add("draft", &[("draftFeatureType", en("PARTING_LINE")), ("pullDirectionEntity", q(vec![Reference::Plane(DatumPlane::Top)])), ("partingEdges", q(vec![edge]))]);
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!(st.message.as_deref(), Some("Parting edge cannot be parallel to pull direction."));
    assert_eq!(st.faulty, vec!["partingEdges".to_string()]);
    let _ = x;
}

/// A one-sided parting line at the block's bottom edge with Switch face off has no face on its side: DRAFT_FAILED, the
/// part unchanged (live dr99-pl-flip); on its pull side it drafts the front face.
#[test]
fn draft_parting_line_with_no_face_on_its_side_fails() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let res = t.ok();
    let whole = res.context.bodies[0].shape.volume().unwrap();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.02, 0.0, 0.0));
    for along in [true, false] {
        t.add("draft", &[("draftFeatureType", en("PARTING_LINE")), ("pullDirectionEntity", q(vec![Reference::Plane(DatumPlane::Top)])), ("partingEdges", q(vec![edge.clone()])), ("alongPull", ParamValue::Bool(along))]);
        let r = t.regen();
        let st = r.display.features.last().unwrap();
        let changed = (r.context.bodies[0].shape.volume().unwrap() - whole).abs() > 1e-12;
        assert_eq!((st.status == FeatureStatus::Error, changed), (!along, along), "{along}: {:?}", st.message);
        t.ps.features.pop();
    }
}

/// helix.fs: a start point must be level with the axis start (error on the
/// field); an end point sets the revolutions and pitch shown read-only.
#[test]
fn helix_points_as_fs() {
    let point_at = |t: &mut T, z: &str, xy: (f64, f64)| {
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(z))]);
        let mut sk = noshape_sketch::Sketch::new();
        let p = sk.add_point(DVec2::new(xy.0, xy.1));
        let s = t.sketch(Reference::FeaturePlane(pl), sk);
        Reference::SketchEntity { sketch: s, entity: p.0 }
    };
    let mut t = T::new();
    let off = point_at(&mut t, "5 mm", (0.01, 0.0));
    t.add("helix", &[("axisType", en("AXIS")), ("axis", q(vec![edge_axis_z()])), ("startType", en("START_POINT")), ("startPoint", q(vec![off])), ("height", e("20 mm"))]);
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!(st.message.as_deref(), Some("Start point and axis start should be coplanar normal to helix direction."));
    assert_eq!(st.faulty, vec!["startPoint".to_string()]);
    // End point 20 mm up, a quarter turn round: 3.25 or 4.25 revolutions.
    let mut t = T::new();
    let end = point_at(&mut t, "20 mm", (0.0, 0.01));
    t.add("helix", &[("axisType", en("AXIS")), ("axis", q(vec![edge_axis_z()])), ("startRadius", e("10 mm")), ("endType", en("END_POINT")), ("endPoint", q(vec![end])), ("revolutions", e("4"))]);
    let r = t.ok();
    let st = r.display.features.last().unwrap();
    let revs = st.computed.iter().find(|(k, _)| k == "actualRevolutions").map(|(_, v)| v.clone());
    let pitch = st.computed.iter().find(|(k, _)| k == "actualPitch").map(|(_, v)| v.clone());
    let Some(noshape_model::display::ComputedValue::Text(n)) = revs else { panic!("{revs:?}") };
    let n: f64 = n.parse().unwrap();
    assert!((n.fract() - 0.25).abs() < 1e-6 || (n.fract() - 0.75).abs() < 1e-6, "{n}");
    let Some(noshape_model::display::ComputedValue::Length(p)) = pitch else { panic!("{pitch:?}") };
    assert!((p - 0.02 / n).abs() < 1e-9);
}

/// An end point on the helix's axis (live 2421 / 2440): helix.fs measures the end's angle in the axis frame, and on
/// the axis that is the frame's x (0°), whatever float noise the point carries. Pitch 1.5 mm, 14 mm: live's reads.
#[test]
fn helix_end_point_on_its_axis_turns_as_live() {
    for (start, ccw, want) in [("0 deg", false, 9.0), ("90 deg", false, 8.75), ("180 deg", false, 8.5), ("90 deg", true, 9.25)] {
        let mut t = T::new();
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("14 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        // (On the axis but for 1e-17 m, as a point placed through other features' transforms lands.)
        let p = sk.add_point(DVec2::new(1e-17, -2e-17));
        let s = t.sketch(Reference::FeaturePlane(pl), sk);
        let end = Reference::SketchEntity { sketch: s, entity: p.0 };
        let hand = if ccw { "CCW" } else { "CW" };
        t.add("helix", &[("axisType", en("AXIS")), ("axis", q(vec![edge_axis_z()])), ("startRadius", e("3 mm")), ("pathType", en("PITCH")), ("helicalPitch", e("1.5 mm")), ("startAngle", e(start)), ("handedness", en(hand)), ("endType", en("END_POINT")), ("endPoint", q(vec![end]))]);
        let r = t.ok();
        let st = r.display.features.last().unwrap();
        let Some(noshape_model::display::ComputedValue::Text(n)) = st.computed.iter().find(|(k, _)| k == "actualRevolutions").map(|(_, v)| v.clone()) else { panic!("{:?}", st.computed) };
        assert!((n.parse::<f64>().unwrap() - want).abs() < 1e-9, "start {start}, {hand}: {n} turns, live {want}");
    }
}

/// hole.fs holeScopeFlipHeuristics input: a point under a part, the hole
/// pointing away from it, reports that part behind it.
#[test]
fn hole_reports_parts_behind() {
    let mut t = T::new();
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let s0 = t.sketch(Reference::FeaturePlane(pl), rect(0.0, 0.0, 0.04, 0.02));
    let r = t.regions(s0)[0].clone();
    let x = t.extrude(r, "10 mm", "NEW");
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.02, 0.01));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("scope", q(vec![]))]);
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert!(st.touched.is_empty(), "{:?}", st.touched);
    assert_eq!(st.touched_behind.iter().map(|b| b.feature).collect::<Vec<_>>(), vec![x]);
    // Flipped, it reaches the part.
    let h = t.ps.features.last().unwrap().id;
    t.set(h, "oppositeDirection", b(true));
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!(st.touched.iter().map(|b| b.feature).collect::<Vec<_>>(), vec![x]);
    assert!(st.touched_behind.is_empty());
}

/// Live "psb (10-23) flush wall pattern": a 0.5 mm wall on the block's end
/// face (x = 0), Feature pattern of it into the block (+x), 2 mm, Reapply
/// off. W1 (flush, outward) fails from 3 instances and with 2 moves the end
/// face to x = 1.5; W2 (inward, adds nothing) has no geometry; W3 (overhang)
/// fails at 2.
#[test]
fn feature_pattern_of_a_flush_wall_as_live() {
    const SWITCH: &str = "Could not create all instances as entered. Try selecting \"Reapply features\" option.";
    // (status, message, volume mm³, min x) of the pattern run into the block.
    let run = |height_y: f64, height_z: f64, outward: bool, kind: &str, count: &str| -> (FeatureStatus, Option<String>, f64, f64) {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
        // Right plane: sketch x = world Y, y = Z; its normal is +X (into the block).
        let s = t.sketch(Reference::Plane(DatumPlane::Right), rect(0.0, 0.0, height_y, height_z));
        let r = t.regions(s)[0].clone();
        let w = t.extrude(r, "0.5 mm", "ADD");
        t.set(w, "oppositeDirection", b(outward));
        let res = t.regen();
        let edge = edge_near(&res.context.bodies[0], DVec3::new(0.05, 0.0, 0.01));
        let feats = ("instanceFunction", q(vec![Reference::Feature(w)]));
        let pat = match kind {
            "linear" => t.add("linearPattern", &[("patternType", en("FEATURE")), feats, ("directionOne", q(vec![edge])), ("distance", e("2 mm")), ("instanceCount", e(count))]),
            "curve" => t.add("curvePattern", &[("patternType", en("FEATURE")), feats, ("edges", q(vec![edge])), ("spacingType", en("DISTANCE")), ("distance", e("2 mm")), ("instanceCount", e(count))]),
            _ => {
                // Live: the axis is a sketch line along Z through (50, 10).
                let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("50 mm"))]);
                let mut sk = noshape_sketch::Sketch::new();
                let l = sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.01, 0.01));
                let s = t.sketch(Reference::FeaturePlane(pl), sk);
                let axis = Reference::SketchEntity { sketch: s, entity: l.0 };
                t.add("circularPattern", &[("patternType", en("FEATURE")), feats, ("axis", q(vec![axis])), ("angle", e("2 deg")), ("equalSpace", b(false)), ("instanceCount", e(count))])
            }
        };
        // The edge's own orientation decides the sign: take the run whose
        // copies (or ghosts) lie in the block.
        let mut seen = Vec::new();
        for flip in [false, true] {
            t.set(pat, "oppositeDirection", b(flip));
            let r = t.regen();
            let st = r.display.features.last().unwrap().clone();
            let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
            let v = total_volume(&r.context) * 1e9;
            let into = kind == "circular"
                || match &st.error_mesh {
                    Some(m) => m.positions.iter().all(|p| p[0] > -1e-6),
                    None => bb.min.x > -1e-9 || st.status != FeatureStatus::Ok,
                };
            if into {
                return (st.status, st.message, v, bb.min.x);
            }
            seen.push((st.status, st.message, v, bb.min.x));
        }
        panic!("no run into the block ({kind} ×{count}, {height_y} {height_z} {outward}): {seen:?}");
    };
    let (st, msg, v, _) = run(0.02, 0.01, true, "linear", "5");
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(SWITCH)));
    assert!((v - 20100.0).abs() < 1e-6, "{v}");
    assert_eq!(run(0.02, 0.01, true, "linear", "3").0, FeatureStatus::Error);
    let (st, msg, v, minx) = run(0.02, 0.01, true, "linear", "2");
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((v - 19700.0).abs() < 1e-6, "{v}");
    assert!((minx - 0.0015).abs() < 1e-9, "{minx}");
    let (st, msg, _, _) = run(0.02, 0.01, false, "linear", "5");
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Selected features do not create any geometry that may be patterned.")));
    let (st, msg, _, _) = run(0.025, 0.01, true, "linear", "2");
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(SWITCH)));
    // Live "psb (10-24) flush wall follow-up": W4 (inward, overhanging) and
    // W5 (taller than the block) fail at ×2 too; the curve pattern along
    // the same edge is the linear one; the circular one fails even at ×2.
    let fail = |v0: f64, (st, msg, v, _): (FeatureStatus, Option<String>, f64, f64)| {
        assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(SWITCH)));
        assert!((v - v0).abs() < 1e-6, "{v}");
    };
    fail(20025.0, run(0.025, 0.01, false, "linear", "2"));
    fail(20150.0, run(0.02, 0.015, true, "linear", "2"));
    fail(20100.0, run(0.02, 0.01, true, "circular", "2"));
    fail(20125.0, run(0.025, 0.01, true, "circular", "2"));
    fail(20100.0, run(0.02, 0.01, true, "curve", "5"));
    fail(20125.0, run(0.025, 0.01, true, "curve", "2"));
    let (st, msg, v, minx) = run(0.02, 0.01, true, "curve", "2");
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((v - 19700.0).abs() < 1e-6 && (minx - 0.0015).abs() < 1e-9, "{v} {minx}");
}

/// replaceFace.fs: several "Faces to replace with" make one template (the
/// two sloped faces under a roof), so the replaced top follows both.
#[test]
fn replace_face_with_two_faces() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    // Roof on Front (sketch x = X, y = Z): an inverted V underside at z 20..25.
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.0, 0.02), (0.02, 0.025), (0.04, 0.02), (0.04, 0.03), (0.0, 0.03)].iter().map(|p| sk.add_point(DVec2::new(p.0, p.1))).collect();
    for i in 0..pts.len() {
        sk.add_line_between(pts[i], pts[(i + 1) % pts.len()]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = t.regions(s)[0].clone();
    let roof = t.extrude(r, "20 mm", "NEW");
    t.set(roof, "oppositeDirection", b(true));
    let res = t.ok();
    let a_body = res.context.bodies.iter().find(|b| b.id.feature == a).unwrap();
    let top = face_with_normal(a_body, DVec3::Z);
    let roof_body = res.context.bodies.iter().find(|b| b.id.feature == roof).unwrap();
    let slopes: Vec<Reference> = roof_body
        .faces
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            let f = roof_body.shape.sub_shape(noshape_kernel::ShapeType::Face, *i).unwrap();
            let n = f.normal_at_point(f.centroid().unwrap()).unwrap();
            n.z < -0.5 && n.z > -0.999
        })
        .map(|(_, n)| Reference::Face((**n).clone()))
        .collect();
    assert_eq!(slopes.len(), 2);
    // replaceFaceEditLogic: the template faces the other way (its normals
    // point down), so Flip alignment is set, also with several faces.
    t.add("replaceFace", &[("replaceFaces", q(vec![top])), ("templateFace", q(slopes)), ("oppositeSense", b(true))]);
    let res = t.ok();
    let a_body = res.context.bodies.iter().find(|b| b.id.feature == a).unwrap();
    let v = a_body.shape.volume().unwrap();
    assert!((v * 1e9 - 18000.0).abs() < 1e-3, "{}", v * 1e9);
}

/// helix.fs drawConstructionEnds: "Show start and end profiles" gives two
/// circles (start and end radius) and their centres as debug geometry.
#[test]
fn helix_start_end_profiles() {
    let mut t = T::new();
    t.add("helix", &[("axisType", en("AXIS")), ("axis", q(vec![edge_axis_z()])), ("startRadius", e("10 mm")), ("height", e("20 mm")), ("showStartEndProfiles", b(true))]);
    let r = t.ok();
    let d = &r.display.features.last().unwrap().debug;
    assert_eq!(d.lines.len(), 2);
    assert_eq!(d.points.len(), 2);
    let radius = |pl: &Vec<[f32; 3]>, c: [f32; 3]| ((pl[0][0] - c[0]).powi(2) + (pl[0][1] - c[1]).powi(2)).sqrt();
    assert!((radius(&d.lines[0], d.points[0]) - 0.01).abs() < 1e-6);
    assert!((d.points[1][2] - d.points[0][2] - 0.02).abs() < 1e-6);
    // Off: nothing.
    let h = t.ps.features.last().unwrap().id;
    t.set(h, "showStartEndProfiles", b(false));
    assert!(t.ok().display.features.last().unwrap().debug.lines.is_empty());
}

/// draftEditLogic (flipAlongPull): the block's top front edge with the pull
/// up drafts the vertical front face below it, so "Switch face" goes off.
#[test]
fn draft_first_parting_edge_picks_the_steeper_face() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.02, 0.0, 0.01));
    let mut p = ParamValues::default();
    p.set("pullDirectionEntity", q(vec![Reference::Plane(DatumPlane::Top)]));
    p.set("partingEdges", q(vec![edge]));
    assert_eq!(noshape_model::interaction::draft_switch_face(&res.context, &p, &t.units), Some(false));
}

/// moveFace.fs "Reapply fillet" (default on): moving the top face up 5 mm
/// rolls the R2 fillet on its edge again at R2 (not stretched).
#[test]
fn move_face_reapplies_fillets() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.02, 0.0, 0.01));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("2 mm"))]);
    let res = t.ok();
    let top = face_with_normal(&res.context.bodies[0], DVec3::Z);
    t.add("moveFace", &[("moveFaces", q(vec![top])), ("moveFaceType", en("OFFSET")), ("offsetDistance", e("5 mm"))]);
    let res = t.ok();
    let v = total_volume(&res.context) * 1e9;
    let want = 40.0 * 20.0 * 15.0 - 40.0 * (4.0 - PI);
    assert!((v - want).abs() < 1e-3, "{v} vs {want}");
    let cyl = res.context.bodies[0].shape.faces().iter().filter_map(|f| f.face_surface().ok()).find_map(|s| if let noshape_kernel::Surface::Cylinder { radius, .. } = s { Some(radius) } else { None });
    assert!(cyl.is_some_and(|r| (r - 0.002).abs() < 1e-9), "{cyl:?}");
}

/// qa5 ADV9 (live "qa5 bracket" step 8): a Feature mirror (Reapply off) of
/// a gusset whose side merged into the bracket's end face is OK: the mirror
/// takes that face to the other end, unlike G45's rib patterned within its
/// merged faces' planes.
#[test]
fn feature_mirror_of_a_gusset_as_live() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.08, 0.05, "8 mm");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.08, 0.008));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "60 mm", "ADD");
    // Right plane: sketch x = world Y, y = Z.
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.008, 0.008), (0.03, 0.008), (0.008, 0.04)].iter().map(|p| sk.add_point(DVec2::new(p.0, p.1))).collect();
    for i in 0..3 {
        sk.add_line_between(pts[i], pts[(i + 1) % 3]).unwrap();
    }
    let gs = t.sketch(Reference::Plane(DatumPlane::Right), sk);
    let r = t.regions(gs)[0].clone();
    let gus = t.extrude(r, "5 mm", "ADD");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("40 mm"))]);
    t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(gus)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(pl)]))]);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let v = total_volume(&res.context) * 1e9;
    assert!((v - 68800.0).abs() < 1e-3, "{v}");
}

/// qa5 P1-10 (live part-studio/234–235): Extrude › Remove of a circle on Top
/// under a plate (z 0..5), Merge scope Part 1, going down away from the part:
/// the cut misses, a blue info "Selected tools and targets do not
/// intersect." (the dialog shows it as the bubble); flipped, it cuts.
#[test]
fn remove_that_misses_the_part_reports_the_info() {
    let mut t = T::new();
    let (_, plate) = t.block(-0.03, -0.02, 0.03, 0.02, "5 mm");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.005));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "10 mm", "REMOVE");
    t.set(x, "defaultScope", b(false));
    t.set(x, "booleanScope", q(vec![body_ref(&BodyId { feature: plate, index: 0 })]));
    for (opposite, status, message) in [(true, FeatureStatus::Info, Some("Selected tools and targets do not intersect.")), (false, FeatureStatus::Ok, None)] {
        t.set(x, "oppositeDirection", b(opposite));
        let res = t.regen();
        let st = res.display.features.iter().find(|f| f.id == x).unwrap();
        assert_eq!((st.status, st.message.as_deref()), (status, message), "opposite {opposite}");
    }
}

/// Live b32-ext-intersect-overlap: Extrude › Intersect of a rectangle on Top, Merge scope Part 1 (a block on Top), going
/// down from the block's bottom face: it only touches the block, which goes, with live's info "The parts either do not
/// intersect or are totally contained." (Part 2, outside the scope, stays); going up it cuts the block down.
#[test]
fn intersect_only_touching_its_scope_part_removes_it_with_the_info() {
    let mut t = T::new();
    let (_, block) = t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    t.block(0.03, 0.01, 0.05, 0.02, "15 mm");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.02, 0.005, 0.045, 0.025));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "12 mm", "INTERSECT");
    t.set(x, "defaultScope", b(false));
    t.set(x, "booleanScope", q(vec![body_ref(&BodyId { feature: block, index: 0 })]));
    for (opposite, status, message, volumes) in [
        (true, FeatureStatus::Info, Some("The parts either do not intersect or are totally contained."), vec![3000.0]),
        (false, FeatureStatus::Ok, None, vec![3000.0, 4000.0]),
    ] {
        t.set(x, "oppositeDirection", b(opposite));
        let res = t.regen();
        let st = res.display.features.iter().find(|f| f.id == x).unwrap();
        assert_eq!((st.status, st.message.as_deref()), (status, message), "opposite {opposite}");
        let mut got: Vec<f64> = solids(&res.context).iter().map(|b| b.shape.volume().unwrap() * 1e9).collect();
        got.sort_by(f64::total_cmp);
        assert_eq!(got.len(), volumes.len(), "opposite {opposite}: {got:?}");
        assert!(got.iter().zip(&volumes).all(|(g, v)| (g - v).abs() < 1e-3), "opposite {opposite}: {got:?}");
    }
}

/// qa5 boolean set (workflow-booleans "Extrude Remove, Merge with all"): a
/// Remove going down from Top, under a block and a cylinder whose bottom
/// circle the tool's sides touch tangentially, misses everything: live's info
/// "Selected tools and targets do not intersect.", and the cylinder keeps its
/// edges (the touching tool doesn't split its rim).
#[test]
fn remove_touching_a_part_tangentially_reports_the_miss() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.04, 0.01), 0.005));
    let r = t.regions(s)[0].clone();
    let cyl = t.extrude(r, "20 mm", "NEW");
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.03, 0.005, 0.07, 0.015));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "10 mm", "REMOVE");
    t.set(x, "defaultScope", b(true));
    t.set(x, "oppositeDirection", b(true));
    let res = t.regen();
    let st = res.display.features.iter().find(|f| f.id == x).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Info, Some("Selected tools and targets do not intersect.")));
    let c = res.context.bodies.iter().find(|b| b.id.feature == cyl).unwrap();
    assert_eq!((c.shape.count(noshape_kernel::ShapeType::Face), c.shape.count(noshape_kernel::ShapeType::Edge)), (3, 3));
}

/// A surface loft through a sketch region whose circle is drawn as 4 arcs keeps the arcs' joints as the section's
/// vertices, as live (c2-surf-intro-simple's Loft 1: 98/94/81/87° arcs, not 4 quarter circles).
#[test]
fn surface_loft_through_a_region_keeps_its_arcs() {
    let mut t = T::new();
    let r = 10e-3;
    let at = |deg: f64| DVec2::new(r * deg.to_radians().cos(), r * deg.to_radians().sin());
    let joints = [0.0, 100.0, 190.0, 280.0];
    let mut sk = noshape_sketch::Sketch::new();
    for i in 0..4 {
        sk.add_arc(DVec2::ZERO, at(joints[i]), at(if i == 3 { 360.0 } else { joints[i + 1] }));
    }
    let circle = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let plane = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]);
    let square = t.sketch(Reference::FeaturePlane(plane), rect(-6e-3, -6e-3, 6e-3, 6e-3));
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![r]));
        v
    };
    let profiles = vec![item(t.regions(circle)[0].clone()), item(t.regions(square)[0].clone())];
    let loft = t.add("loft", &[("bodyType", en("SURFACE")), ("wireProfilesArray", ParamValue::Array(profiles))]);
    let res = t.regen();
    let st = res.display.features.iter().find(|f| f.id == loft).unwrap();
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    let body = res.context.bodies.iter().find(|b| b.id.feature == loft).unwrap();
    assert_eq!(body.shape.count(noshape_kernel::ShapeType::Face), 4);
    let verts: Vec<DVec3> = body.shape.edges().iter().flat_map(|e| { let (a, b) = e.endpoints().unwrap(); [a, b] }).collect();
    for deg in joints {
        let p = at(deg).extend(0.0);
        assert!(verts.iter().any(|v| v.distance(p) < 1e-9), "no vertex at the {deg}° joint");
    }
}

/// Live "psb (10-26 c)": surface lofts along guides. Arcs in x = 0 and
/// x = 30; the guide a 40 long block edge (LG1/LG2: Trim guides on stops at
/// the profiles, off runs on to x = 40), a 50 long sheet edge (LG4) or an
/// arc in y = 0 (LG5); LG3 trims straight profiles at two guides. Continuity
/// either holds (the same surface) or conflicts.
#[test]
fn loft_guides_trims_and_continuity_as_live() {
    use noshape_model::display::BodyKind;
    let mm = |v: f64| v * 1e-3;
    // An arc in a Right-offset sketch (sketch x = world Y, y = Z).
    let arc = |t: &mut T, plane: Reference, c: (f64, f64), a: (f64, f64), b: (f64, f64)| -> Reference {
        let mut sk = noshape_sketch::Sketch::new();
        let e = sk.add_arc(DVec2::new(mm(c.0), mm(c.1)), DVec2::new(mm(a.0), mm(a.1)), DVec2::new(mm(b.0), mm(b.1)));
        let s = t.sketch(plane, sk);
        Reference::SketchEntity { sketch: s, entity: e.0 }
    };
    let line = |t: &mut T, plane: Reference, a: (f64, f64), b: (f64, f64)| -> Reference {
        let mut sk = noshape_sketch::Sketch::new();
        let e = sk.add_line(DVec2::new(mm(a.0), mm(a.1)), DVec2::new(mm(b.0), mm(b.1)));
        let s = t.sketch(plane, sk);
        Reference::SketchEntity { sketch: s, entity: e.0 }
    };
    let x30 = |t: &mut T| Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]));
    let edge_at = |t: &mut T, p: DVec3| -> Reference {
        let r = t.regen();
        for b in &r.context.bodies {
            for (i, ed) in b.shape.edges().iter().enumerate() {
                let (a, c) = ed.endpoints().unwrap();
                if ((a + c) * 0.5 - p).length() < 1e-9 {
                    return Reference::Edge((*b.edges[i]).clone());
                }
            }
        }
        panic!("no edge at {p:?}");
    };
    let loft = |t: &mut T, profiles: [Reference; 2], guides: Vec<(Reference, &str)>, trims: [Option<bool>; 2]| {
        let item = |r: &Reference| {
            let mut v = ParamValues::default();
            v.set("wireProfileEntities", q(vec![r.clone()]));
            v
        };
        let guide = |(r, c): &(Reference, &str)| {
            let mut v = ParamValues::default();
            v.set("guideEntities", q(vec![r.clone()]));
            v.set("guideDerivativeType", en(c));
            v
        };
        let mut ps = vec![
            ("bodyType", en("SURFACE")),
            ("wireProfilesArray", ParamValue::Array(profiles.iter().map(item).collect())),
            ("addGuides", b(true)),
            ("guidesArray", ParamValue::Array(guides.iter().map(guide).collect())),
        ];
        if let Some(v) = trims[0] {
            ps.push(("trimGuidesByProfiles", b(v)));
        }
        if let Some(v) = trims[1] {
            ps.push(("trimProfiles", b(v)));
        }
        t.add("loft", &ps);
    };
    // The loft's area (mm²), or its error.
    let result = |t: &mut T| -> Result<f64, String> {
        let r = t.regen();
        let s = r.display.features.last().unwrap();
        if s.status != FeatureStatus::Ok {
            return Err(s.message.clone().unwrap_or_default());
        }
        let b = r.context.bodies.iter().rev().find(|b| b.kind == BodyKind::Surface).unwrap();
        Ok(b.shape.faces().iter().map(|f| f.area().unwrap()).sum::<f64>() * 1e6)
    };
    // LG1 / LG2: arcs through (0,10) (10,14) (20,10), the block's top front edge.
    let lg1 = |cont: &str, trim: Option<bool>| {
        let mut t = T::new();
        t.block(0.0, 0.0, mm(40.0), mm(20.0), "10 mm");
        let a = arc(&mut t, Reference::Plane(DatumPlane::Right), (10.0, -0.5), (20.0, 10.0), (0.0, 10.0));
        let p = x30(&mut t);
        let b2 = arc(&mut t, p, (10.0, -0.5), (20.0, 10.0), (0.0, 10.0));
        let g = edge_at(&mut t, DVec3::new(mm(20.0), 0.0, mm(10.0)));
        loft(&mut t, [a, b2], vec![(g, cont)], [trim, None]);
        result(&mut t)
    };
    let near_area = |got: Result<f64, String>, want: f64, tol: f64, case: &str| {
        let got = got.unwrap_or_else(|m| panic!("{case}: {m}"));
        assert!((got - want).abs() < tol, "{case}: area {got} vs live {want}");
    };
    // Live: a cylinder, x 0..30 (r 14.5).
    near_area(lg1("DEFAULT", None), 662.0810962, 1e-4, "LG1n");
    near_area(lg1("DEFAULT", Some(true)), 662.0810962, 1e-4, "LG2on");
    // Live's surface run on to x = 40 is a spline fit (882.7494955); the
    // cylinder it fits is 882.7748.
    near_area(lg1("DEFAULT", Some(false)), 882.7494955, 0.05, "LG2off");
    let conflict = Err("The selected end condition or guide constraint may be in conflict.".to_string());
    assert_eq!(lg1("MATCH_TANGENT", None), conflict, "LG1t");
    assert_eq!(lg1("MATCH_CURVATURE", None), conflict, "LG1c");
    let planar = Err("Only planar guides are valid for Normal/Tangent to guide continuity.".to_string());
    assert_eq!(lg1("NORMAL_TO_GUIDE", None), planar, "LG1nt");
    assert_eq!(lg1("TANGENT_TO_GUIDE", None), planar, "LG1tt");

    // LG4 / LG5: quarter arcs R10 at x 0 and R15 at x 30 leaving (y 0, z 10)
    // along +Y; the guide a horizontal sheet's edge or an arc in y = 0.
    let lg45 = |sheet: bool, cont: &str| {
        let mut t = T::new();
        let a = arc(&mut t, Reference::Plane(DatumPlane::Right), (0.0, 20.0), (0.0, 10.0), (10.0, 20.0));
        let p = x30(&mut t);
        let b2 = arc(&mut t, p, (0.0, 25.0), (0.0, 10.0), (15.0, 25.0));
        let g = if sheet {
            // Front: sketch x = X, y = Z; extruded 10 toward -Y.
            let l = line(&mut t, Reference::Plane(DatumPlane::Front), (-5.0, 10.0), (45.0, 10.0));
            t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![l])), ("depth", e("10 mm"))]);
            edge_at(&mut t, DVec3::new(mm(20.0), 0.0, mm(10.0)))
        } else {
            arc(&mut t, Reference::Plane(DatumPlane::Front), (15.0, -16.125), (30.0, 10.0), (0.0, 10.0))
        };
        loft(&mut t, [a, b2], vec![(g, cont)], [None, None]);
        result(&mut t)
    };
    // Live's surface only fits its profiles here (its R15 edge is 23.56118
    // long, the arc 23.56194); ours runs through them, as live's does with
    // Match curvature (590.89566): within 0.03 mm².
    near_area(lg45(true, "DEFAULT"), 590.8767528, 0.03, "LG4n");
    near_area(lg45(true, "MATCH_TANGENT"), 590.8767528, 0.03, "LG4t");
    near_area(lg45(true, "MATCH_CURVATURE"), 590.89566, 0.01, "LG4c");
    near_area(lg45(false, "DEFAULT"), 550.3797286, 0.03, "LG5n");
    near_area(lg45(false, "NORMAL_TO_GUIDE"), 550.3797286, 0.03, "LG5nt");
    assert_eq!(lg45(false, "TANGENT_TO_GUIDE"), conflict, "LG5tt");
    // A guide that is a sketch curve has no face to match.
    assert_eq!(lg45(false, "MATCH_TANGENT"), Err("A guide has no adjacent faces to match tangent or curvature to.".to_string()), "no face");

    // LG3: lines y −25..25 at (x 0, z 10) and (x 30, z 15), guides in y = 0
    // and y = −20 (Front offset 20) from z 10 to 15: one plane.
    let lg3 = |trim: bool| {
        let mut t = T::new();
        let a = line(&mut t, Reference::Plane(DatumPlane::Right), (-25.0, 10.0), (25.0, 10.0));
        let p = x30(&mut t);
        let b2 = line(&mut t, p, (-25.0, 15.0), (25.0, 15.0));
        let g1 = line(&mut t, Reference::Plane(DatumPlane::Front), (0.0, 10.0), (30.0, 15.0));
        let f20 = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Front)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]));
        let g2 = line(&mut t, f20, (0.0, 10.0), (30.0, 15.0));
        loft(&mut t, [a, b2], vec![(g1, "DEFAULT"), (g2, "DEFAULT")], [None, Some(trim)]);
        let r = result(&mut t);
        let planar = t.regen().context.bodies.iter().rev().find(|b| b.kind == BodyKind::Surface).is_some_and(|b| b.shape.faces().iter().all(|f| f.is_planar()));
        (r, planar)
    };
    let (off, planar_off) = lg3(false);
    near_area(off, 1520.6906326, 1e-4, "LG3off");
    let (on, planar_on) = lg3(true);
    near_area(on, 608.2762530, 1e-4, "LG3on");
    assert!(planar_off && planar_on, "LG3: live's loft face is a plane");
}

/// Studios saved before noshape's own blends (ScopeRule < 6) keep OCCT's fillets and chamfers on load, so they
/// regenerate as they did (BLEND-RUST-DEFAULT-REGEN); new ones blend with noshape's where it builds them exactly.
#[test]
fn blends_saved_with_occt_stay_occt() {
    use noshape_model::partstudio::{PartStudio, ScopeRule};
    if std::env::var_os("NOSHAPE_BLEND_RUST").is_some() {
        return;
    }
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "20 mm");
    let res = t.ok();
    let b0 = res.context.bodies[0].clone();
    let top: Vec<Reference> = [DVec3::new(0.02, 0.0, 0.02), DVec3::new(0.04, 0.015, 0.02), DVec3::new(0.02, 0.03, 0.02), DVec3::new(0.0, 0.015, 0.02)].iter().map(|p| edge_near(&b0, *p)).collect();
    t.add("fillet", &[("entities", q(top)), ("radius", e("2 mm"))]);
    noshape_kernel::reset_blend_decline();
    let new_res = t.ok();
    assert_eq!(noshape_kernel::last_blend_decline(), "", "a new studio: noshape's fillet");
    let mut old = t.ps.clone();
    old.scope_rule = ScopeRule(5);
    old.upgrade_saved_params();
    assert!(old.legacy_blends);
    let again: PartStudio = serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert!(again.legacy_blends, "kept when saved again");
    t.ps = old;
    noshape_kernel::reset_blend_decline();
    let old_res = t.ok();
    assert_eq!(noshape_kernel::last_blend_decline(), "not tried", "a studio saved before: OCCT's fillet");
    assert!(near(total_volume(&new_res.context), total_volume(&old_res.context), 1e-9));
    let mut fresh = PartStudio::new();
    fresh.upgrade_saved_params();
    assert!(!fresh.legacy_blends, "nothing to keep");
}

/// The dialog's preselection probe (std booleanStepEditLogic's touched parts) runs only for the feature the caller asks
/// it of (`RegenOptions::touch_probe`, a new feature's dialog; live runs it in the dialog only): a box standing on a
/// block reports the block then, nothing in a plain regeneration, and the cached result of either isn't the other's.
#[test]
fn the_touched_parts_probe_runs_only_when_asked() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(top), rect(0.01, 0.005, 0.02, 0.015));
    let r = t.regions(s)[0].clone();
    let bx = t.extrude(r, "5 mm", "NEW");
    let touched = |t: &mut T, probe: Option<FeatureId>| {
        let opts = RegenOptions { touch_probe: probe, ..RegenOptions::default() };
        let r = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
        r.display.features.iter().find(|f| f.id == bx).unwrap().touched.iter().map(|b| b.feature).collect::<Vec<_>>()
    };
    assert_eq!(touched(&mut t, None), Vec::<FeatureId>::new());
    assert_eq!(touched(&mut t, Some(bx)), vec![a]);
    assert_eq!(touched(&mut t, None), Vec::<FeatureId>::new());
    assert_eq!(touched(&mut t, Some(bx)), vec![a]);
}

/// An extrude through an imported STL part touches it (live import24-stl-boolean-union s31: the dialog opens on Add):
/// the probe tests the mesh part's facets.
#[test]
fn an_extrude_through_a_mesh_part_touches_it() {
    let path = std::env::temp_dir().join(format!("noshape-feata-meshtouch-{}.stl", std::process::id()));
    let bx = noshape_kernel::make_box(&noshape_kernel::Plane::xy(), 0.03, 0.02, 0.01).unwrap();
    noshape_kernel::write_stl(&bx, &path, 1e-4, noshape_kernel::StlFormat::Binary).unwrap();
    let mesh = noshape_kernel::read_mesh_bodies(&path, noshape_kernel::LengthUnit::Meter).unwrap();
    let _ = std::fs::remove_file(&path);
    let brep = String::from_utf8(mesh.to_brep_bytes().unwrap()).unwrap();
    let mut t = T::new();
    let imp = t.add("importForeign", &[("blobData", ParamValue::Text(brep))]);
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.015, 0.005, 0.025, 0.015));
    let r = t.regions(s)[0].clone();
    let ex = t.extrude(r, "25 mm", "NEW");
    let opts = RegenOptions { touch_probe: Some(ex), ..RegenOptions::default() };
    let res = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
    assert!(res.context.bodies.iter().any(|b| b.shape.is_mesh()), "the import is a mesh part");
    let st = res.display.features.iter().find(|f| f.id == ex).unwrap();
    assert_eq!(st.touched.iter().map(|b| b.feature).collect::<Vec<_>>(), vec![imp]);
}

/// import24-stl-boolean-union's own file (uip-box.stl, 30 x 20 x 10 mm, read in mm) and its circle (20,10) r5 on Top:
/// the Extrude's probe touches the mesh part (live s31: the dialog opens on Add).
#[test]
fn an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity/files/uip-box.stl");
    let mesh = noshape_kernel::read_mesh_bodies(&path, noshape_kernel::LengthUnit::Millimeter).unwrap();
    let brep = String::from_utf8(mesh.to_brep_bytes().unwrap()).unwrap();
    let mut t = T::new();
    let imp = t.add("importForeign", &[("blobData", ParamValue::Text(brep))]);
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.02, 0.01), 0.005));
    let r = t.regions(s)[0].clone();
    let ex = t.extrude(r, "25 mm", "NEW");
    let opts = RegenOptions { touch_probe: Some(ex), ..RegenOptions::default() };
    let res = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
    let b = res.context.bodies.iter().find(|b| b.shape.is_mesh()).expect("the import is a mesh part");
    let bb = b.shape.bounding_box(false).unwrap();
    let st = res.display.features.iter().find(|f| f.id == ex).unwrap();
    assert_eq!(st.touched.iter().map(|b| b.feature).collect::<Vec<_>>(), vec![imp], "{bb:?} {:?}", b.kind);
    // The dialog then turns to Add into it: that preview builds and still touches it (else the dialog went back to New).
    let part = st.touched[0].clone();
    t.set(ex, "operationType", en("ADD"));
    t.set(ex, "defaultScope", ParamValue::Bool(false));
    t.set(ex, "booleanScope", q(vec![Reference::Body(part.clone())]));
    let res = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
    let st = res.display.features.iter().find(|f| f.id == ex).unwrap();
    assert_eq!((st.status, st.faulty.clone(), st.touched.clone()), (noshape_model::display::FeatureStatus::Ok, Vec::<String>::new(), vec![part]), "{:?}", st.message);
}

/// A block's front face swept along its own edge fills the block: the probe reports the block (live
/// mistake-sweep-add-no-change: the dialog turns to Add).
#[test]
fn a_part_face_swept_through_its_part_touches_it() {
    let mut t = T::new();
    let (_, a) = t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let res = t.ok();
    let front = face_with_normal(&res.context.bodies[0], -DVec3::Y);
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.04, 0.01, 0.01));
    let sw = t.add("sweep", &[("profiles", q(vec![front])), ("path", q(vec![edge]))]);
    let opts = RegenOptions { touch_probe: Some(sw), ..RegenOptions::default() };
    let r = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
    let st = r.display.features.iter().find(|f| f.id == sw).unwrap();
    assert_eq!(st.status, noshape_model::display::FeatureStatus::Ok, "{:?}", st.message);
    assert_eq!(st.touched.iter().map(|b| b.feature).collect::<Vec<_>>(), vec![a]);
}

/// c2-rings-loft's Fillet 1: a ring with sides slanted 5.4° (3.35 mm of bore at its bottom, 1 mm of side) rounded
/// R2 on both rims, where OCCT's chain fails: each rim's round as if alone, the two meeting at the bottom and running
/// out onto its bottom face, the bore left above where they meet (live's topology there, 7/14/8 to 9/21/14).
#[test]
fn rounds_of_slanted_rims_meet_and_run_out_as_live() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(3.25, -20.0), (4.75, -20.0), (8.546, 20.0), (-0.546, 20.0)].iter().map(|&(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3)).collect();
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "40 mm", "NEW");
    t.set(x, "symmetric", b(true));
    let mut sk = rect(-0.013, -0.01125, 0.013, 0.015);
    sk.add_circle(DVec2::ZERO, 0.01025);
    let s = t.sketch(Reference::Plane(DatumPlane::Right), sk);
    let ring = t.regions(s)[0].clone();
    let i = t.extrude(ring, "30 mm", "INTERSECT");
    t.set(i, "symmetric", b(true));
    let res = t.ok();
    let body = solids(&res.context)[0].clone();
    let shown = body.shape.shown_topology().unwrap();
    assert_eq!((body.shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (7, 14, 8));
    let rim_at = |p: DVec3| {
        let v = noshape_kernel::make_vertex(p).unwrap();
        let es = body.shape.edges();
        let i = (0..es.len()).min_by(|&a, &b| noshape_kernel::distance(&es[a], &v).unwrap().distance.total_cmp(&noshape_kernel::distance(&es[b], &v).unwrap().distance)).unwrap();
        Reference::Edge((*body.edges[i]).clone())
    };
    let rims = vec![rim_at(DVec3::new(7.621e-3, 0.0, 10.25e-3)), rim_at(DVec3::new(0.379e-3, 0.0, 10.25e-3))];
    t.add("fillet", &[("entities", q(rims)), ("radius", e("2 mm"))]);
    let res = t.ok();
    let after = solids(&res.context);
    assert_eq!(after.len(), 1);
    let s = &after[0].shape;
    assert!(s.is_valid());
    let shown = s.shown_topology().unwrap();
    assert_eq!((s.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (9, 21, 14));
    // The bore: only above where the rounds meet.
    let bore = s.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 0.01025).abs() < 1e-9)).expect("the bore");
    let bb = bore.bounding_box(true).unwrap();
    assert!(bb.min.z > -0.009 && bb.max.z > 0.0102, "{bb:?}");
    // Both rounds are faces of the fillet, named for their rims.
    let blends = after[0].faces.iter().filter(|n| format!("{n:?}").contains("Blend")).count();
    assert_eq!(blends, 2, "{:?}", after[0].faces);
}

/// A Curvature fillet of a concave corner adds material (c2-extension-spring's Fillet 1: R 0.5, magnitude 0.5, its
/// slot's two inner corners, 1 mm deep: live 51.800 -> 51.882 mm³, 0.041 mm³ a corner; a circular R 0.5 adds 0.054).
#[test]
fn a_curvature_fillet_of_a_concave_corner_adds_material() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (5.0, 5.0), (5.0, 10.0), (0.0, 10.0)].iter().map(|&(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3)).collect();
    for i in 0..6 {
        sk.add_line_between(p[i], p[(i + 1) % 6]).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = t.regions(s)[0].clone();
    t.extrude(r, "1 mm", "NEW");
    let res = t.ok();
    let before = total_volume(&res.context);
    let body = solids(&res.context)[0].clone();
    let corner = edge_near(&body, DVec3::new(5e-3, 5e-3, 0.5e-3));
    t.add("fillet", &[("entities", q(vec![corner])), ("radius", e("0.5 mm")), ("nonCircularRadius", e("0.5 mm")), ("crossSection", en("CURVATURE")), ("magnitude", e("0.5"))]);
    let res = t.ok();
    let added = (total_volume(&res.context) - before) * 1e9;
    assert!(added > 0.03 && added < 0.054, "{added} mm³ added (live about 0.041)");
}

/// A Curvature round run across a tighter round's end (setback 9 mm over a 7.24 mm round, whose curve bends tighter
/// than 9 mm): its sections fold back there, and its corner is three-sided, as live c2-body-draft-naming's Fillet 2 (the
/// same corner: live's Fill 1 of its three edges is its corner face, 121.947 mm², edges 11.778, 14.741 and 14.741 mm;
/// its two neighbours 14.362 mm² smaller than the sections' union). Ours a G1 fill, as our Fill (120.35 mm²).
#[test]
fn a_round_across_a_tighter_rounds_end_folds_and_holds() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.022, "46 mm");
    let res = t.ok();
    let body = solids(&res.context)[0].clone();
    let top = edge_near(&body, DVec3::new(0.02, 0.0, 0.046));
    t.add("fillet", &[("entities", q(vec![top])), ("radius", e("7.24264 mm")), ("nonCircularRadius", e("7.24264 mm")), ("crossSection", en("CURVATURE")), ("magnitude", e("0.5"))]);
    let res = t.ok();
    let before = total_volume(&res.context);
    let body = solids(&res.context)[0].clone();
    let side = edge_near(&body, DVec3::new(0.04, 0.0, 0.02));
    t.add("fillet", &[("entities", q(vec![side])), ("radius", e("9 mm")), ("nonCircularRadius", e("9 mm")), ("crossSection", en("CURVATURE")), ("magnitude", e("0.5"))]);
    let res = t.ok();
    let after = solids(&res.context);
    assert_eq!(after.len(), 1);
    assert!(after[0].shape.is_valid());
    assert_eq!(after[0].shape.open_edges().unwrap(), 0);
    let removed = (before - total_volume(&res.context)) * 1e9;
    assert!(removed > 835.0 && removed < 850.0, "{removed} mm³ removed (the sections' union 827.0, live's corner about 842.3)");
    let c = DVec3::new(0.04, 0.009, 0.037);
    let corner = after[0].shape.faces().into_iter().find(|f| f.edges().len() == 3 && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| p.distance(c) < 1e-9))).expect("a three-sided corner at C");
    let mut lengths: Vec<f64> = corner.edges().iter().map(|e| e.length().unwrap() * 1e3).collect();
    lengths.sort_by(f64::total_cmp);
    assert!((lengths[0] - 11.778).abs() < 1e-3 && lengths[1..].iter().all(|l| (l - 14.7414).abs() < 1e-3), "{lengths:?}");
    let area = corner.area().unwrap() * 1e6;
    assert!((area - 121.947).abs() < 2.0, "{area} mm²");
}

/// A Curvature round wider than the face beside it runs on across it and is trimmed by the face beyond (live
/// c2-extension-spring's Fillet 2: R 1.5 on one corner of a 1 mm wide arm's end, one round across the end).
#[test]
fn a_round_wider_than_the_end_beside_it_runs_across_it() {
    let mut t = T::new();
    let (_, _) = t.block(0.0, 0.0, 0.01, 0.001, "1 mm");
    let res = t.ok();
    let before = total_volume(&res.context);
    let body = solids(&res.context)[0].clone();
    let corner = edge_near(&body, DVec3::new(0.01, 0.001, 0.5e-3));
    t.add("fillet", &[("entities", q(vec![corner])), ("radius", e("1.5 mm")), ("nonCircularRadius", e("1.5 mm")), ("crossSection", en("CURVATURE")), ("magnitude", e("0.5"))]);
    let res = t.ok();
    let after = solids(&res.context);
    assert_eq!(after.len(), 1);
    assert!(after[0].shape.is_valid());
    // The end face is gone: the round runs from the side 1.5 mm back to the far side.
    assert_eq!(after[0].shape.faces().len(), 6);
    let removed = (before - total_volume(&res.context)) * 1e9;
    assert!(removed > 0.3 && removed < 1.0, "{removed} mm³");
}

/// A variable round along a block's top front edge, steep (15 -> 5 -> 40 -> 5 -> 40 mm) and past the 25 mm wall's
/// height, where OCCT's variable fillet fails: its sections lofted along the edge and cut, the round running down onto
/// the floor (live c2-tpd-fillet-variable's Fillet 1: radii 5-40 mm on a 25 mm block).
#[test]
fn variable_rounds_taller_than_their_walls_run_onto_the_floor() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.14, 0.08, "25 mm");
    let res = t.ok();
    let before = total_volume(&res.context);
    let body = solids(&res.context)[0].clone();
    let edge = edge_near(&body, DVec3::new(0.07, 0.0, 0.025));
    let vertex = |p: DVec3| {
        let vi = body.shape.vertices().iter().position(|v| v.vertex_point().is_ok_and(|q| q.distance(p) < 1e-9)).expect("vertex");
        Reference::Vertex((*body.vertices[vi]).clone())
    };
    let row = |v: Reference, r: &str| {
        let mut p = ParamValues::default();
        p.set("vertex", q(vec![v]));
        p.set("vertexRadius", e(r));
        p
    };
    let rows = vec![
        row(vertex(DVec3::new(0.0, 0.0, 0.025)), "15 mm"),
        row(vertex(DVec3::new(0.14, 0.0, 0.025)), "40 mm"),
    ];
    // Steep along the front edge, as the document's points (5 mm between 25s and 40s).
    let point = |f: &str, r: &str| {
        let mut p = ParamValues::default();
        p.set("edge", q(vec![edge.clone()]));
        p.set("edgeParameter", e(f));
        p.set("pointOnEdgeRadius", e(r));
        p
    };
    let points = vec![point("0.25", "5 mm"), point("0.5", "40 mm"), point("0.75", "5 mm")];
    t.add("fillet", &[("entities", q(vec![edge.clone()])), ("radius", e("15 mm")), ("isVariable", b(true)), ("tangentPropagation", b(true)), ("vertexSettings", ParamValue::Array(rows)), ("pointOnEdgeSettings", ParamValue::Array(points))]);
    let res = t.ok();
    let after = solids(&res.context);
    assert_eq!(after.len(), 1);
    assert!(after[0].shape.is_valid());
    // At most the unclipped quarter-round spandrel along the edge, (1 - pi/4) r^2 (about 21,000 mm³), less where the
    // round is clipped at the floor.
    let removed = (before - total_volume(&res.context)) * 1e9;
    assert!(removed > 8000.0 && removed < 21100.0, "{removed} mm³");
    let floor_front = after[0].shape.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9)).map(|e| e.edge_info().unwrap().length).fold(0.0, f64::max);
    assert!(floor_front < 0.14 - 1e-3, "{floor_front}");
}

/// Up to a cylindrical face a profile reaches past: the whole cylinder bounds it, as live's (c2-rings-loft's Extrude
/// 3: up to the bore, of which its rounds left only the top). A 10 x 10 profile on Top up to a half cylinder (R 10, axis
/// x, 30 mm up, its y > 0 half cut away): 10 x the integral of 30 - sqrt(100 - y^2) over y in [-5, 5].
/// EXTRUDE-UP-TO-FACE-OFFSET (asm-suspension's Knuckle Extrude 2, live 379,335 mm³): a second direction flipped as the
/// first runs the same way (std's isStartBoundOpposite false), and the extrude lies between its two ends: Through all
/// one way and Up to the block's top face offset 20 mm the same way removes the circle's last 20 mm of the 30 mm block,
/// not all 30 from the sketch.
#[test]
fn a_second_direction_the_same_way_extrudes_between_the_ends() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.04, 0.04));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "30 mm", "NEW");
    let res = t.ok();
    let body = solids(&res.context)[0].clone();
    let top = body.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.z.abs() > 0.99 && (p.origin.z - 0.03).abs() < 1e-9)).expect("the top face");
    let face = Reference::Face((*body.faces[top]).clone());
    let s = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.02, 0.02), 0.01));
    let r = t.regions(s)[0].clone();
    t.add("extrude", &[
        ("entities", q(vec![r])),
        ("operationType", en("REMOVE")),
        ("defaultScope", b(true)),
        ("endBound", en("THROUGH_ALL")),
        ("hasSecondDirection", b(true)),
        ("secondDirectionBound", en("UP_TO_SURFACE")),
        ("secondDirectionOppositeDirection", b(false)),
        ("secondDirectionBoundEntityFace", q(vec![face])),
        ("hasSecondDirectionOffset", b(true)),
        ("secondDirectionOffsetDistance", e("20 mm")),
    ]);
    let res = t.ok();
    let v = solids(&res.context)[0].shape.volume().unwrap() * 1e9;
    let want = 40.0 * 40.0 * 30.0 - std::f64::consts::PI * 100.0 * 20.0;
    assert!((v - want).abs() < 1e-3, "{v} mm³, want {want}");
}

#[test]
fn up_to_a_cylinder_face_takes_the_whole_cylinder() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(0.0, 0.03), 0.01));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "40 mm", "NEW");
    t.set(x, "symmetric", b(true));
    let s = t.sketch(Reference::Plane(DatumPlane::Right), rect(0.0, 0.0, 0.02, 0.05));
    let r = t.regions(s)[0].clone();
    let cut = t.extrude(r, "60 mm", "REMOVE");
    t.set(cut, "symmetric", b(true));
    let res = t.ok();
    let body = solids(&res.context)[0].clone();
    let half = body.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).expect("the half cylinder");
    let face = Reference::Face((*body.faces[half]).clone());
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.005, -0.005, 0.005, 0.005));
    let r = t.regions(s)[0].clone();
    t.add("extrude", &[("entities", q(vec![r])), ("operationType", en("NEW")), ("endBound", en("UP_TO_SURFACE")), ("endBoundEntityFace", q(vec![face]))]);
    let res = t.ok();
    let block = solids(&res.context).into_iter().find(|b| b.shape.bounding_box(true).is_ok_and(|bb| bb.min.z.abs() < 1e-9)).expect("the up-to block").clone();
    let v = block.shape.volume().unwrap() * 1e9;
    assert!((v - 2043.39).abs() < 0.01, "{v} mm³");
}

/// Up to a B-spline face with a hole where the profile reaches it (c2-hunting-knife's Extrude 10: the handle pin, up to
/// the handle's side, through the pin's hole in it): the extrude ends on the face's surface.
#[test]
fn up_to_a_bspline_face_ends_on_its_surface_through_a_hole_in_it() {
    let mut t = T::new();
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.02, -0.02, 0.02, 0.02));
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
    let s2 = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::ZERO, 0.015));
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)]))]);
    let hole = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(0.0, 0.015), 0.003));
    let r = t.regions(hole)[0].clone();
    let cut = t.extrude(r, "100 mm", "REMOVE");
    t.set(cut, "symmetric", b(true));
    let res = t.ok();
    let body = solids(&res.context)[0].clone();
    let x = |f: &noshape_kernel::Shape| f.bounding_box(false).map_or(f64::MIN, |bb| (bb.min.x + bb.max.x) / 2.0);
    let faces = body.shape.faces();
    let side = (0..faces.len()).filter(|&i| matches!(faces[i].face_surface(), Ok(noshape_kernel::Surface::BSpline { .. }))).max_by(|&a, &b| x(&faces[a]).total_cmp(&x(&faces[b]))).expect("the +x side");
    assert!(faces[side].wires().len() > 1, "the hole is in the side face");
    let face = Reference::Face((*body.faces[side]).clone());
    let pin = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(0.0, 0.015), 0.003));
    let r = t.regions(pin)[0].clone();
    t.add("extrude", &[("entities", q(vec![r])), ("operationType", en("NEW")), ("endBound", en("UP_TO_SURFACE")), ("endBoundEntityFace", q(vec![face]))]);
    let res = t.ok();
    let pin = solids(&res.context).into_iter().find(|b| b.shape.bounding_box(true).is_ok_and(|bb| bb.min.x.abs() < 1e-9)).expect("the pin").clone();
    let bb = pin.shape.bounding_box(true).unwrap();
    assert!(bb.max.x > 0.015 && bb.max.x < 0.02, "the pin ends on the side, x {} mm", bb.max.x * 1e3);
}

/// A profile whose end is two arcs of one circle (c2-fan-blade-sweep's "klammer": a 26 mm wide rectangle with R13
/// fillets on both right corners, its right side gone) extrudes to one half cylinder there, as live's 6 faces; whichever
/// curve is drawn first, so also when the profile's loop starts between the two arcs (asm-tvc-mount 7bc9d8's Inner Ring).
#[test]
fn a_profiles_two_arcs_of_one_circle_extrude_to_one_face() {
    for first in 0..5 {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p = |x: f64, y: f64| DVec2::new(x * 1e-3, y * 1e-3);
        let a = sk.add_point(p(60.0, 0.0));
        let b = sk.add_point(p(73.0, 0.0));
        let c = sk.add_point(p(86.0, 13.0));
        let d = sk.add_point(p(73.0, 26.0));
        let e = sk.add_point(p(60.0, 26.0));
        let o = sk.add_point(p(73.0, 13.0));
        for k in 0..5 {
            match (first + k) % 5 {
                0 => sk.add_line_between(a, b).map(|_| ()),
                1 => sk.add_arc_between(o, b, c).map(|_| ()),
                2 => sk.add_arc_between(o, c, d).map(|_| ()),
                3 => sk.add_line_between(d, e).map(|_| ()),
                _ => sk.add_line_between(e, a).map(|_| ()),
            }
            .unwrap();
        }
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = t.regions(s)[0].clone();
        t.extrude(r, "5 mm", "NEW");
        let res = t.ok();
        let b = &res.context.bodies[0];
        assert_eq!((b.shape.faces().len(), b.shape.edges().len(), b.shape.vertices().len()), (6, 12, 8), "drawn from curve {first}");
    }
}

/// A blind start offset runs along the sketch's normal whatever Opposite direction says (std processStartOffsetData:
/// the extrude axis before it turns; live c2-fan-blade-sweep's Extrude 4: 0.1 mm behind its sketch, then 6 mm the
/// other way).
#[test]
fn a_start_offset_ignores_opposite_direction() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.01, 0.01));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "6 mm", "NEW");
    t.set(x, "startOffset", b(true));
    t.set(x, "startOffsetBound", en("BLIND"));
    t.set(x, "startOffsetDistance", e("1 mm"));
    t.set(x, "oppositeDirection", b(true));
    let res = t.ok();
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb.max.z - 0.001).abs() < 1e-9 && (bb.min.z + 0.005).abs() < 1e-9, "{bb:?}");
}

/// std booleanStepEditLogic: a Sweep whose tool is the part itself (its front face along its right top edge) merges
/// into it, Add (live ui-parity sweep-new-edit-reedit): our evCollision found neither solid inside the other.
#[test]
fn a_sweep_rebuilding_the_part_adds_to_it() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    let front = face_with_normal(&b, DVec3::NEG_Y);
    let path = edge_near(&b, DVec3::new(0.04, 0.015, 0.01));
    let sw = t.add("sweep", &[("profiles", q(vec![front.clone()]))]);
    let at = t.ps.features.iter().position(|f| f.id == sw).unwrap();
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
    let f = t.ps.features[at].clone();
    let old = f.params.clone();
    let mut new = old.clone();
    new.set("path", q(vec![path]));
    let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "sweep", f.id, &f.name, &t.units, &old, &new, &["profiles".to_string(), "path".to_string()], true).expect("std's editing logic ran");
    assert_eq!(changed.get("operationType"), Some(&ParamValue::Enum("ADD".into())), "{changed:?}");
    assert_eq!(changed.query("booleanScope"), [Reference::Body(b.id.clone())]);
}

/// Along its top back edge, in the front face's plane, the sweep meets itself (SWEEP_SELF_INT): std's heuristic finds
/// no tool and the operation stays New (live sw93-path-apart s18), also with the right edge beside it, in either order
/// (sw210-reverse-chain s14). Along the right edge and down the corner it adds to the block (sw93-chain).
#[test]
fn a_sweep_along_its_own_plane_stays_new() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    let front = face_with_normal(&b, DVec3::NEG_Y);
    let [back, right, corner] = [(0.02, 0.03, 0.01), (0.04, 0.015, 0.01), (0.04, 0.03, 0.005)].map(|(x, y, z)| edge_near(&b, DVec3::new(x, y, z)));
    let sw = t.add("sweep", &[("profiles", q(vec![front.clone()]))]);
    let at = t.ps.features.iter().position(|f| f.id == sw).unwrap();
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
    let f = t.ps.features[at].clone();
    let old = f.params.clone();
    let cases = [("back", vec![back.clone()], "NEW"), ("back, right", vec![back.clone(), right.clone()], "NEW"), ("right, back", vec![right.clone(), back], "NEW"), ("right, corner", vec![right, corner], "ADD")];
    for (name, path, want) in cases {
        let mut new = old.clone();
        new.set("path", q(path));
        let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "sweep", f.id, &f.name, &t.units, &old, &new, &["profiles".to_string(), "path".to_string()], true).expect("std's editing logic ran");
        let op = changed.get("operationType").cloned().unwrap_or(ParamValue::Enum("NEW".into()));
        assert_eq!(op, ParamValue::Enum(want.into()), "{name}: {changed:?}");
    }
}

/// A thin Sweep of the front face along its right top edge: its inward 5 mm walls of the 10 mm face meet, std's heuristic
/// can't build the tool and the operation stays New; with Mid plane the wall builds and it turns Add (live sw405-thin-tips,
/// -mid).
#[test]
fn a_thin_sweep_whose_walls_meet_stays_new() {
    for (mid, want) in [(false, "NEW"), (true, "ADD")] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
        let res = t.ok();
        let blk = res.context.bodies[0].clone();
        let front = face_with_normal(&blk, DVec3::NEG_Y);
        let path = edge_near(&blk, DVec3::new(0.04, 0.015, 0.01));
        let sw = t.add("sweep", &[("bodyType", en("THIN")), ("wallShape", q(vec![front.clone()])), ("thickness1", e("5 mm")), ("thickness", e("5 mm")), ("midplane", b(mid))]);
        let at = t.ps.features.iter().position(|f| f.id == sw).unwrap();
        let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
        let f = t.ps.features[at].clone();
        let old = f.params.clone();
        let mut new = old.clone();
        new.set("path", q(vec![path]));
        let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "sweep", f.id, &f.name, &t.units, &old, &new, &["wallShape".to_string(), "path".to_string()], true).expect("std's editing logic ran");
        let op = changed.get("operationType").cloned().unwrap_or(en("NEW"));
        assert_eq!(op, en(want), "mid plane {mid}: {changed:?}");
    }
}

/// A Part mirror of a centred block about Right picks Add, as live, with or without a boss off the plane (psui's
/// mirror-part-entities-mate-connector step 11): the copy's block lies on the part's from the same side, an overlap.
#[test]
fn a_part_mirror_onto_its_own_block_adds_with_a_boss_too() {
    for boss in [false, true] {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p: Vec<_> = [(-0.02, -0.015), (0.02, -0.015), (0.02, 0.015), (-0.02, 0.015)].iter().map(|&(x, y)| sk.add_point(DVec2::new(x, y))).collect();
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
        let s1 = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r1 = t.regions(s1)[0].clone();
        let e1 = t.add("extrude", &[("entities", q(vec![r1])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        if boss {
            let mut sk = noshape_sketch::Sketch::new();
            sk.add_circle(DVec2::new(0.01, 0.0), 0.004);
            let s2 = t.sketch(Reference::Plane(DatumPlane::Top), sk);
            let r2 = t.regions(s2)[0].clone();
            t.add("extrude", &[("entities", q(vec![r2])), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", b(true))]);
        }
        let part = Reference::Body(noshape_model::reference::BodyId { feature: e1, index: 0 });
        let m = t.add("mirror", &[("patternType", en("PART")), ("entities", q(vec![part]))]);
        let at = t.ps.features.iter().position(|f| f.id == m).unwrap();
        let old = t.ps.features[at].params.clone();
        let mut new = old.clone();
        new.set("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)]));
        let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
        let f = t.ps.features[at].clone();
        let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "mirror", f.id, &f.name, &t.units, &old, &new, &["mirrorPlane".to_string()], true).expect("std's editing logic ran");
        assert_eq!(changed.get("operationType"), Some(&ParamValue::Enum("ADD".into())), "boss {boss}: {changed:?}");
    }
}

/// A surface extrude's cylinder keeps the sweep's frame, a solid extrude's points back from its far cap (live
/// core/q-cylframe: Ø2.54 circle on Top, 1.524 mm; the sheet origin 0, z +1, x +x; the solid origin at 1.524 mm, z -1,
/// x -x), so a Linear pattern about the sheet's face steps along the extrude (dx's c2-loft-guide-curves-driven-pattern).
#[test]
fn a_surface_extrudes_cylinder_keeps_the_sweeps_frame() {
    let frame = |surface: bool| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let c = sk.add_circle(DVec2::ZERO, 0.00127);
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        if surface {
            t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: c.0 }])), ("depth", e("1.524 mm"))]);
        } else {
            let r = t.regions(s)[0].clone();
            t.extrude(r, "1.524 mm", "NEW");
        }
        let res = t.ok();
        let shape = &res.context.bodies[0].shape;
        let seam = shape.edges().iter().filter_map(|e| e.edge_info().ok()).find(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. })).map(|i| i.start);
        shape.faces().iter().find_map(|f| match f.face_surface() {
            Ok(noshape_kernel::Surface::Cylinder { origin, axis, x_dir, .. }) => Some((origin, axis, x_dir, seam)),
            _ => None,
        })
    };
    let close = |a: DVec3, b: DVec3| a.distance(b) < 1e-12;
    let (o, z, x, seam) = frame(true).unwrap();
    assert!(close(o, DVec3::ZERO) && close(z, DVec3::Z) && close(x, DVec3::X), "sheet {o} {z} {x}");
    // (Its seam on the frame's x.)
    assert!(seam.is_some_and(|p| (p.x - 0.00127).abs() < 1e-12 && p.y.abs() < 1e-12), "seam {seam:?}");
    let (o, z, x, _) = frame(false).unwrap();
    assert!(close(o, DVec3::new(0.0, 0.0, 0.001524)) && close(z, -DVec3::Z) && close(x, -DVec3::X), "solid {o} {z} {x}");
}

/// Subtract with Offset on a tool's free-form face (c2-fan-blade-sweep's Boolean 2: thread flanks): the face moved as
/// its exact offset before the cut. A 40 x 40 x 10 mm block less a 20 mm tall tool whose back is an extruded fit
/// spline, that face offset 1 mm: the cut grows by about the spline's length x 1 mm x the block's 10 mm.
#[test]
fn subtract_with_offset_moves_a_tools_spline_face() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let run = |offset: bool| {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.04, "10 mm");
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_line(mm(10.0, 10.0), mm(30.0, 10.0));
        sk.add_line(mm(30.0, 10.0), mm(30.0, 20.0));
        sk.add_fit_spline(&[mm(30.0, 20.0), mm(23.0, 24.0), mm(17.0, 21.0), mm(10.0, 23.0)]).unwrap();
        sk.add_line(mm(10.0, 23.0), mm(10.0, 10.0));
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = t.regions(s)[0].clone();
        t.add("extrude", &[("entities", q(vec![region])), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
        let r = t.ok();
        let (block, tool) = (&r.context.bodies[0], &r.context.bodies[1]);
        let spline = tool.shape.faces().iter().position(|f| !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_)))).unwrap();
        let area = tool.shape.faces()[spline].area().unwrap();
        let mut p = vec![
            ("operationType", en("SUBTRACTION")),
            ("targets", q(vec![Reference::Body(block.id.clone())])),
            ("tools", q(vec![Reference::Body(tool.id.clone())])),
        ];
        if offset {
            p.extend([("offset", b(true)), ("offsetDistance", e("1 mm")), ("entitiesToOffset", q(vec![Reference::Face((*tool.faces[spline]).clone())]))]);
        }
        t.add("booleanBodies", &p);
        let r = t.ok();
        (total_volume(&r.context), area)
    };
    let (plain, area) = run(false);
    let (moved, _) = run(true);
    // (The spline's length from its face's area over the tool's 20 mm; the offset curve is a little longer or shorter.)
    let want = area / 0.02 * 1e-3 * 0.01;
    assert!(((plain - moved) - want).abs() < 0.05 * want, "{} mm3 more cut, about {}", (plain - moved) * 1e9, want * 1e9);
}

/// A sketch region picked in the Part Studio measures as its face (live extrude-up-to-next-ok s1: "Area").
#[test]
fn a_sketch_region_measures_its_area() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.02, 0.01));
    let region = t.regions(s)[0].clone();
    let r = t.regen();
    let m = noshape_model::regen::measure::measure(&r.context, &[region]);
    assert!(m.iter().any(|(l, x)| l == "Area" && matches!(x, noshape_model::regen::measure::Measurement::Area(a) if (a - 2e-4).abs() < 1e-12)), "{m:?}");
}

/// Live measure-matrix: an arc edge short of a full circle reads its Radius (arc#0, "Radius: 10.000 mm"), a full
/// circle its Diameter; the Origin selected in the Part Studio measures nothing, so Origin + a vertex reads the
/// vertex's Point (origin#0, #9).
#[test]
fn an_arc_measures_its_radius_and_the_origin_measures_nothing() {
    use noshape_model::regen::measure::{Measurement, measure};
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "10 mm");
    let r = t.ok();
    let edge = edge_near(&r.context.bodies[0], DVec3::new(0.04, 0.04, 0.005));
    t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("5 mm"))]);
    let r = t.ok();
    let b = &r.context.bodies[0];
    let arc = b.shape.edges().iter().position(|e| matches!(e.edge_curve(), Ok(noshape_kernel::Curve::Circle { .. }))).expect("the fillet's arc");
    let m = measure(&r.context, &[Reference::Edge((*b.edges[arc]).clone())]);
    assert!(matches!(m.first(), Some((l, Measurement::Radius(x))) if l == "Radius" && (x - 0.005).abs() < 1e-9), "{m:?}");
    assert!(measure(&r.context, &[Reference::Origin]).is_empty());
    let vertex = Reference::Vertex((*b.vertices[0]).clone());
    let alone = measure(&r.context, std::slice::from_ref(&vertex));
    assert!(matches!(alone.first(), Some((l, Measurement::Point(_))) if l == "Point"), "{alone:?}");
    assert_eq!(format!("{:?}", measure(&r.context, &[Reference::Origin, vertex])), format!("{alone:?}"));
}

/// Subtract with Offset on and no faces picked fails as boolean.fs BOOLEAN_OFFSET_NO_FACES (live
/// boolean-subtract-offset-ok s8); Offset all offsets every face instead.
#[test]
fn subtract_offset_with_no_faces_fails() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.04, "10 mm");
    t.block(0.01, 0.01, 0.03, 0.03, "20 mm");
    let r = t.ok();
    let (block, tool) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
    let cut = t.add("booleanBodies", &[
        ("operationType", en("SUBTRACTION")),
        ("targets", q(vec![Reference::Body(block)])),
        ("tools", q(vec![Reference::Body(tool)])),
        ("offset", b(true)),
        ("offsetDistance", e("1 mm")),
    ]);
    let res = t.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Select faces to offset.")));
    t.set(cut, "offsetAll", b(true));
    t.ok();
}

/// A loft along a path runs through its sections like a loft through three or more profiles: sides meeting smoothly
/// are one face (live c2-loft-paths-guides' Loft 3: two slots along an arc, one side face; ours 4), and its side stays
/// on the path's side of the first profile (spaced by section, it ran 0.96 mm back past Loft 3's start and the fuse
/// with Mirror 1's copy dropped the loft).
#[test]
fn a_path_loft_of_two_slots_has_one_side_face() {
    let slot = |c: DVec2| {
        let (h, r) = (0.005, 0.005);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_line(c + DVec2::new(-h, -r), c + DVec2::new(h, -r));
        sk.add_arc(c + DVec2::new(h, 0.0), c + DVec2::new(h, -r), c + DVec2::new(h, r));
        sk.add_line(c + DVec2::new(h, r), c + DVec2::new(-h, r));
        sk.add_arc(c + DVec2::new(-h, 0.0), c + DVec2::new(-h, r), c + DVec2::new(-h, -r));
        sk
    };
    let mut t = T::new();
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), slot(DVec2::ZERO));
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("40 mm"))]);
    // Right offset: sketch x = world Y, y = Z.
    let s2 = t.sketch(Reference::FeaturePlane(pl), slot(DVec2::new(0.0, 0.04)));
    let mut sk = noshape_sketch::Sketch::new();
    // Front: sketch x = X, y = Z; centre (40, 0), from the origin up and over.
    let arc = sk.add_arc(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.04), DVec2::ZERO);
    let path = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let (r1, r2) = (t.regions(s1)[0].clone(), t.regions(s2)[0].clone());
    t.add(
        "loft",
        &[
            ("sheetProfilesArray", ParamValue::Array(vec![item(r1), item(r2)])),
            ("addSections", b(true)),
            ("spine", q(vec![Reference::SketchEntity { sketch: path, entity: arc.0 }])),
            ("sectionCount", e("5")),
        ],
    );
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 3, "one side face and the two slots");
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(bb.min.z > -1e-6, "the side below the first profile's plane: {} mm", bb.min.z * 1e3);
}

/// A surface mirrored with Add joins its mirror where they meet (live c2-surf-workshop-singularities' Mirror 3: one
/// sheet of the extruded face and its mirror, 2/7/6); with New the mirror is a surface of its own.
#[test]
fn a_surface_mirrored_with_add_joins_its_mirror() {
    for (op, bodies, faces) in [("ADD", 1, 2), ("NEW", 2, 1)] {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let ln = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.03, 0.01));
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let x = t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: ln.0 }])), ("depth", e("20 mm"))]);
        let id = BodyId { feature: x, index: 0 };
        t.add("mirror", &[("entities", q(vec![body_ref(&id)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("operationType", en(op)), ("defaultScope", b(false)), ("booleanScope", q(vec![body_ref(&id)]))]);
        let res = t.ok();
        assert_eq!(res.context.bodies.len(), bodies, "{op}");
        assert!(res.context.bodies.iter().all(|b| b.kind == noshape_model::display::BodyKind::Surface && b.shape.faces().len() == faces), "{op}");
    }
}

/// Live split-default-names-1123: Part 1 (x 0..40) split by Part 2's (x 30..50) x = 30 face: the untouched part (same id)
/// is now "Part 1", the pieces new parts "Part 2" (x 30..40: it keeps the x = 40 face, the block's first face not both
/// keep, live split-order-1123) and "Part 3" (x 0..30). Renamed, Part 2 keeps its number.
#[test]
fn split_pieces_take_the_default_names_after_the_parts_before_them() {
    for renamed in [false, true] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
        t.block(0.03, 0.0, 0.05, 0.02, "10 mm");
        let r = t.ok();
        let (p1, p2) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
        let face = face_with_normal(&r.context.bodies[1], DVec3::NEG_X);
        if renamed {
            t.ps.part_properties.insert(p2.clone(), noshape_model::partstudio::PartProperties { name: Some("Orange block".into()), ..Default::default() });
        }
        t.add("splitPart", &[("targets", q(vec![body_ref(&p1)])), ("tool", q(vec![face])), ("keepTools", b(true)), ("keepBothSides", b(true))]);
        let r = t.ok();
        let xs: Vec<(String, f64)> = r.context.bodies.iter().map(|b| (b.name.clone(), b.shape.bounding_box(true).unwrap().min.x * 1e3)).collect();
        assert_eq!(r.context.bodies[0].id, p2, "{xs:?}");
        assert!(r.context.bodies.iter().all(|b| b.id != p1), "{xs:?}");
        let names: Vec<&str> = r.display.bodies.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, [if renamed { "Orange block" } else { "Part 1" }, "Part 2", "Part 3"], "{xs:?}");
        assert!((xs[1].1 - 30.0).abs() < 1e-6 && xs[2].1.abs() < 1e-6, "Part 2 is x 30..40, Part 3 x 0..30: {xs:?}");
    }
}

/// Live split-order-1123: the first piece keeps the block's first face (y = 0, z = 0, z = 10, x = 40, y = 30, x = 0)
/// that not both keep, whichever way the tool faces (the -x face case: split_pieces_take_the_default_names…): x cuts
/// the +x piece, y = 20 the y 0..20 one, z = 3 the z 0..3 one.
#[test]
fn the_first_split_piece_keeps_the_targets_first_face_not_both_keep() {
    // (Front faces -y: y = 20 is its offset the opposite way.)
    for (base, at, opposite, axis, first_min) in [(DatumPlane::Right, 10.0, false, 0, 10.0), (DatumPlane::Right, 30.0, false, 0, 30.0), (DatumPlane::Front, 20.0, true, 1, 0.0), (DatumPlane::Top, 3.0, false, 2, 0.0)] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
        let part = t.ok().context.bodies[0].id.clone();
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(base)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{at} mm"))), ("oppositeDirection", b(opposite))]);
        t.add("splitPart", &[("targets", q(vec![body_ref(&part)])), ("tool", q(vec![Reference::FeaturePlane(pl)])), ("keepBothSides", b(true))]);
        let r = t.ok();
        let mins: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.bounding_box(true).unwrap().min[axis] * 1e3).collect();
        assert_eq!(mins.len(), 2, "{base:?} {at}");
        assert!((mins[0] - first_min).abs() < 1e-6, "{base:?} {at}: {mins:?}");
    }
}

/// A part two Extrudes made, split at the first one's top (c2-body-draft-naming's Split 2): the piece with the earlier
/// Extrude's faces is Part 1 (live), though the tool faces the boss.
#[test]
fn a_split_part_two_extrudes_made_puts_the_first_extrudes_piece_first() {
    {
        let mut t = T::new();
        let part = {
            t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
            t.ok().context.bodies[0].id.clone()
        };
        let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let s = t.sketch(Reference::FeaturePlane(top), rect(0.01, 0.01, 0.03, 0.02));
        let r = t.regions(s)[0].clone();
        t.extrude(r, "15 mm", "ADD");
        let at = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        t.add("splitPart", &[("targets", q(vec![body_ref(&part)])), ("tool", q(vec![Reference::FeaturePlane(at)])), ("keepBothSides", b(true))]);
        let r = t.ok();
        let zs: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.bounding_box(true).unwrap().min.z * 1e3).collect();
        assert_eq!(zs.len(), 2, "{zs:?}");
        assert!(zs[0].abs() < 1e-6 && (zs[1] - 10.0).abs() < 1e-6, "the block first, then the boss: {zs:?}");
        let names: Vec<&str> = r.display.bodies.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["Part 1", "Part 2"]);
    }
}

/// A document saved by v0.4.71 names a split piece by its Body id (c2-duct-multipart's Split 2 and Mirror 1 name Split
/// 1's pieces): numbering a part several features made by which made its faces first leaves the ids as they were.
#[test]
fn a_split_part_two_extrudes_made_keeps_its_pieces_ids() {
    let mut t = T::new();
    let part = {
        t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
        t.ok().context.bodies[0].id.clone()
    };
    let top = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(top), rect(0.01, 0.01, 0.03, 0.02));
    let r = t.regions(s)[0].clone();
    t.extrude(r, "15 mm", "ADD");
    let at = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
    let split = t.add("splitPart", &[("targets", q(vec![body_ref(&part)])), ("tool", q(vec![Reference::FeaturePlane(at)])), ("keepBothSides", b(true))]);
    let r = t.ok();
    let boss = BodyId { feature: split, index: 0 };
    let ids: Vec<(BodyId, f64)> = r.context.bodies.iter().map(|b| (b.id.clone(), b.shape.bounding_box(true).unwrap().min.z * 1e3)).collect();
    assert!(ids.iter().any(|(id, z)| *id == boss && (z - 10.0).abs() < 1e-6), "piece 0 is the boss, as v0.4.71 made it: {ids:?}");
    assert!(ids.iter().any(|(id, z)| *id == BodyId { feature: split, index: 1 } && z.abs() < 1e-6), "{ids:?}");
}

/// A loft from a 20 mm block's top face to a 20 mm square 20 mm above it and 10 mm along x, Match tangent / Match
/// curvature to the block's sides at the start and Normal to profile at the end (live c2-opt-loft-continuity Loft 1,
/// the same pair mirrored: Match tangent to vertical faces is Normal to profile there): Match tangent's side edges are
/// that cubic, 22.744284 mm; Match curvature's are degree 5, straight at the block, 23.004309 mm.
#[test]
fn a_loft_matches_tangent_and_curvature_to_a_blocks_sides() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(pl), rect(0.01, 0.0, 0.03, 0.02));
    let square = t.regions(s)[0].clone();
    let res = t.ok();
    let block = &res.context.bodies[0];
    let top = face_with_normal(block, DVec3::Z);
    let sides = [DVec3::X, -DVec3::X, DVec3::Y, -DVec3::Y].into_iter().map(|n| face_with_normal(block, n)).collect();
    let item = |r: Reference| {
        let mut v = ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let loft = t.add("loft", &[
        ("sheetProfilesArray", ParamValue::Array(vec![item(top), item(square)])),
        ("startCondition", en("MATCH_TANGENT")),
        ("adjacentFacesStart", q(sides)),
        ("startMagnitude", e("1")),
        ("endCondition", en("NORMAL_TO_PROFILE")),
        ("endMagnitude", e("1")),
    ]);
    let side_edges = |t: &mut T| -> Vec<f64> {
        let r = t.ok();
        let body = r.context.bodies.iter().find(|b| b.id.feature == loft).expect("the loft's body");
        body.shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| (i.start.z - i.end.z).abs() > 1e-9).map(|i| i.length * 1e3).collect()
    };
    let l = side_edges(&mut t);
    assert!(l.len() == 4 && l.iter().all(|l| (l - 22.744284).abs() < 1e-5), "Match tangent: {l:?}");
    t.set(loft, "startCondition", en("MATCH_CURVATURE"));
    let l = side_edges(&mut t);
    assert!(l.len() == 4 && l.iter().all(|l| (l - 23.004309).abs() < 1e-5), "Match curvature: {l:?}");
}


/// std booleanStepEditLogic runs opRevolve: about an axis normal to the face it fails as the feature does, and the
/// operation stays New (live rv131-axis-normal s7-s11); about the face's own edge it touches the block, Add.
#[test]
fn a_revolve_about_an_axis_normal_to_its_face_stays_new() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let res = t.ok();
    let b = res.context.bodies[0].clone();
    let top = face_with_normal(&b, DVec3::Z);
    let rv = t.add("revolve", &[("entities", q(vec![top.clone()]))]);
    let at = t.ps.features.iter().position(|f| f.id == rv).unwrap();
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
    let f = t.ps.features[at].clone();
    let old = f.params.clone();
    for (axis, want) in [(DVec3::new(0.0, 0.0, 0.005), "NEW"), (DVec3::new(0.02, 0.0, 0.01), "ADD")] {
        let mut new = old.clone();
        new.set("axis", q(vec![edge_near(&b, axis)]));
        let changed = noshape_model::custom::std_feature::editing_logic_in((*ctx).clone(), "revolve", f.id, &f.name, &t.units, &old, &new, &["entities".to_string(), "axis".to_string()], true).expect("std's editing logic ran");
        let op = changed.get("operationType").cloned().unwrap_or_else(|| old.get("operationType").cloned().unwrap());
        assert_eq!(op, ParamValue::Enum(want.into()), "axis at {axis}: {changed:?}");
    }
}

/// Live ev1214-session-boolean-failures (live2): a Boolean or Split that does nothing never turns red: the row is OK
/// (Info, or no message) and the message shows in the dialog. Part 1 and Part 2 apart, 10 mm high: Union keeps both
/// ("no geometry change"), Subtract consumes the tool ("tools and targets do not intersect"), Intersect leaves no part
/// and no message, Split by a plane that misses keeps the part ("does not split selected parts").
#[test]
fn a_boolean_or_split_that_misses_is_never_an_error() {
    let parts = |t: &mut T| {
        let (_, a) = t.block(0.01, 0.0, 0.03, 0.02, "10 mm");
        let (_, b) = t.block(0.06, 0.0, 0.08, 0.02, "10 mm");
        (body_ref(&BodyId { feature: a, index: 0 }), body_ref(&BodyId { feature: b, index: 0 }))
    };
    let check = |t: &mut T, f: FeatureId, msg: Option<&str>, n: usize, what: &str| {
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == f).unwrap();
        assert_ne!(st.status, FeatureStatus::Error, "{what}: {:?}", st.message);
        assert_eq!(st.message.as_deref(), msg, "{what}");
        assert_eq!(r.context.bodies.len(), n, "{what}: parts after it");
    };
    let mut t = T::new();
    let (p1, p2) = parts(&mut t);
    let f = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![p1, p2]))]);
    check(&mut t, f, Some("Boolean resulted in no geometry change. The parts either do not intersect or are totally contained."), 2, "Union apart");
    let mut t = T::new();
    let (p1, p2) = parts(&mut t);
    let f = t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("tools", q(vec![p2])), ("targets", q(vec![p1]))]);
    check(&mut t, f, Some("Selected tools and targets do not intersect."), 1, "Subtract miss");
    let mut t = T::new();
    let (p1, p2) = parts(&mut t);
    let f = t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![p1, p2]))]);
    check(&mut t, f, None, 0, "Intersect apart");
    let mut t = T::new();
    let (p1, p2) = parts(&mut t);
    let f = t.add("splitPart", &[("targets", q(vec![p1, p2])), ("tool", q(vec![Reference::Plane(DatumPlane::Right)]))]);
    check(&mut t, f, Some("Selected entity does not split selected parts."), 2, "Split by a plane that misses");
}

/// A rounded block of 40 x 30 mm with a groove 0.8 mm wide and deep round it, only the groove floor's four corner faces
/// picked: the round runs on along the straight floors, also where its radius is half the groove's width and leaves no
/// floor. Added: 2 (1 - pi/4) r2 along the floor's outline, moved out to that section's centroid.
#[test]
fn a_grooves_corner_faces_round_the_whole_groove() {
    fn rounded(w: f64, h: f64, r: f64) -> noshape_sketch::Sketch {
        let mut sk = noshape_sketch::Sketch::new();
        let (x, y) = (w / 2.0 - r, h / 2.0 - r);
        let at = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
        for (a, b) in [((-x, -y - r), (x, -y - r)), ((x + r, -y), (x + r, y)), ((x, y + r), (-x, y + r)), ((-x - r, y), (-x - r, -y))] {
            sk.add_line(at(a.0, a.1), at(b.0, b.1));
        }
        for (c, a, b) in [((x, -y), (x, -y - r), (x + r, -y)), ((x, y), (x + r, y), (x, y + r)), ((-x, y), (-x, y + r), (-x - r, y)), ((-x, -y), (-x - r, -y), (-x, -y - r))] {
            sk.add_arc(at(c.0, c.1), at(a.0, a.1), at(b.0, b.1));
        }
        sk
    }
    let mut t = T::new();
    for (i, (w, h, r, from, depth)) in [(40.0, 30.0, 8.0, "0 mm", "5 mm"), (38.4, 28.4, 7.2, "5 mm", "0.8 mm"), (40.0, 30.0, 8.0, "5.8 mm", "5 mm")].into_iter().enumerate() {
        let s = t.sketch(Reference::Plane(DatumPlane::Top), rounded(w, h, r));
        let region = t.regions(s)[0].clone();
        let x = t.extrude(region, depth, if i == 0 { "NEW" } else { "ADD" });
        t.set(x, "startOffset", b(true));
        t.set(x, "startOffsetDistance", e(from));
    }
    let r = t.ok();
    let body = &r.context.bodies[0];
    let before = body.shape.volume().unwrap();
    let corners: Vec<_> = body
        .shape
        .faces()
        .iter()
        .zip(&body.faces)
        .filter(|(f, _)| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 0.0072).abs() < 1e-9))
        .map(|(_, n)| Reference::Face((**n).clone()))
        .collect();
    assert_eq!((r.context.bodies.len(), corners.len()), (1, 4));
    let f = t.add("fillet", &[("entities", q(corners)), ("radius", e("0.4 mm"))]);
    for (radius, added) in [("0.4 mm", 8.36437), ("0.3 mm", 4.69952)] {
        t.set(f, "radius", e(radius));
        let v = (t.ok().context.bodies[0].shape.volume().unwrap() - before) * 1e9;
        assert!((v - added).abs() < 0.002, "{radius}: {v} mm3 added, not {added}");
    }
    t.set(f, "tangentPropagation", b(false));
    let st = t.regen().display.features.pop().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Adjoining edge not filleted.")));
}

/// A block of 40 x 20 x 10 mm with its upright edges rounded R3, one corner's face picked for an R2 round: with Tangent
/// propagation on, the whole top and bottom outline, off, refused (live fillet-face-chain-1223).
#[test]
fn a_picked_corner_face_rounds_the_whole_outline() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let mut upright = |x: f64, y: f64| {
        let r = t.regen().context.bodies[0].clone();
        let at = DVec3::new(x, y, 0.005);
        let i = r.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5 - at).length() < 1e-9)).unwrap();
        Reference::Edge((*r.edges[i]).clone())
    };
    let picks = [(0.0, 0.0), (0.04, 0.0), (0.04, 0.02), (0.0, 0.02)].map(|(x, y)| upright(x, y)).to_vec();
    t.add("fillet", &[("entities", q(picks)), ("radius", e("3 mm"))]);
    let r = t.ok();
    let b0 = &r.context.bodies[0];
    let corner = b0.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).unwrap();
    let f = t.add("fillet", &[("entities", q(vec![Reference::Face((*b0.faces[corner]).clone())])), ("radius", e("2 mm"))]);
    let r = t.ok();
    let shape = &r.context.bodies[0].shape;
    let v = shape.volume().unwrap() * 1e9;
    assert!(shape.faces().len() == 26 && (v - 7730.387).abs() < 0.01, "{} faces, {v} mm3", shape.faces().len());
    t.set(f, "tangentPropagation", b(false));
    assert_eq!(t.regen().display.features.last().unwrap().status, FeatureStatus::Error);
    // A flat side picked: the same outline.
    let front = b0.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().y < -0.9)).unwrap();
    t.set(f, "entities", q(vec![Reference::Face((*b0.faces[front]).clone())]));
    t.set(f, "tangentPropagation", b(true));
    let r = t.ok();
    let shape = &r.context.bodies[0].shape;
    let v = shape.volume().unwrap() * 1e9;
    assert!(shape.faces().len() == 26 && (v - 7730.387).abs() < 0.01, "a flat side: {} faces, {v} mm3", shape.faces().len());
}

/// The same block's flat front picked without Tangent propagation: its top and bottom edges alone, each round run out on
/// both corners (live fillet-face-chain-1223: 12 faces, 7859.564 mm³ to its 0.02 %, the rounds 117.2151 mm² each).
#[test]
fn a_picked_flat_side_alone_runs_out_on_the_round_corners() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let mut upright = |x: f64, y: f64| {
        let r = t.regen().context.bodies[0].clone();
        let at = DVec3::new(x, y, 0.005);
        let i = r.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5 - at).length() < 1e-9)).unwrap();
        Reference::Edge((*r.edges[i]).clone())
    };
    let picks = [(0.0, 0.0), (0.04, 0.0), (0.04, 0.02), (0.0, 0.02)].map(|(x, y)| upright(x, y)).to_vec();
    t.add("fillet", &[("entities", q(picks)), ("radius", e("3 mm"))]);
    let r = t.ok();
    let b0 = &r.context.bodies[0];
    let front = b0.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().y < -0.9)).unwrap();
    t.add("fillet", &[("entities", q(vec![Reference::Face((*b0.faces[front]).clone())])), ("radius", e("2 mm")), ("tangentPropagation", b(false))]);
    let r = t.ok();
    let shape = &r.context.bodies[0].shape;
    let v = shape.volume().unwrap() * 1e9;
    let rounds: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() * 1e6).filter(|a| (a - 117.2151).abs() < 1e-3).collect();
    assert!(shape.faces().len() == 12 && rounds.len() == 2 && (v - 7859.564).abs() < 0.02, "{} faces, {} rounds, {v} mm3", shape.faces().len(), rounds.len());
}

/// The same on a 60 x 34 x 14 mm block with corners of R5, R4, R8 and R6, one with a radius over the corner's (live
/// fillet-flat-off-1223: its volumes to their 3 ppm, the two rounds' areas).
#[test]
fn a_picked_flat_side_runs_out_on_corners_of_other_sizes() {
    let cases = [
        (DVec3::NEG_Y, "3 mm", 27923.128, 263.6790),
        (DVec3::X, "3 mm", 28032.661, 130.8853),
        (DVec3::NEG_Y, "4.5 mm", 27649.938, 400.8768),
    ];
    for (side, radius, volume, round) in cases {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.034, "14 mm");
        for (x, y, r) in [(0.0, 0.0, "5 mm"), (0.06, 0.0, "4 mm"), (0.06, 0.034, "8 mm"), (0.0, 0.034, "6 mm")] {
            let b = t.regen().context.bodies[0].clone();
            let at = DVec3::new(x, y, 0.007);
            let i = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) * 0.5 - at).length() < 1e-9)).unwrap();
            t.add("fillet", &[("entities", q(vec![Reference::Edge((*b.edges[i]).clone())])), ("radius", e(r))]);
        }
        let r = t.ok();
        let b0 = &r.context.bodies[0];
        assert!((b0.shape.volume().unwrap() * 1e9 - 28136.376).abs() < 0.02);
        let i = b0.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().dot(side) > 0.9)).unwrap();
        t.add("fillet", &[("entities", q(vec![Reference::Face((*b0.faces[i]).clone())])), ("radius", e(radius)), ("tangentPropagation", b(false))]);
        let r = t.ok();
        let shape = &r.context.bodies[0].shape;
        let v = shape.volume().unwrap() * 1e9;
        let rounds = shape.faces().iter().filter(|f| (f.area().unwrap() * 1e6 - round).abs() < 1e-3).count();
        assert!(shape.faces().len() == 12 && rounds == 2 && (v - volume).abs() < 0.1, "{side:?} {radius}: {} faces, {rounds} rounds, {v} mm3", shape.faces().len());
    }
}

/// The round corner between two picked sides is rounded too without tangent propagation, from edges as from faces; the
/// half circles between a boss's two straight edges aren't (live fillet-gap-arc-1224).
#[test]
fn a_corner_left_out_between_two_picked_sides_is_rounded() {
    let block = || {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.034, "14 mm");
        for (x, y, r) in [(0.0, 0.0, "5 mm"), (0.06, 0.0, "4 mm"), (0.06, 0.034, "8 mm"), (0.0, 0.034, "6 mm")] {
            let b = t.regen().context.bodies[0].clone();
            t.add("fillet", &[("entities", q(vec![edge_near(&b, DVec3::new(x, y, 0.007))])), ("radius", e(r))]);
        }
        t
    };
    let sides = [DVec3::NEG_Y, DVec3::X, DVec3::Y];
    // Each blend face's area, once above and once below, mm² (live's own volumes are 6 ppm off where rounds run out).
    let cases: [(usize, &str, usize, f64, &[f64]); 2] = [
        (2, "3 mm", 16, 27814.513, &[252.8019, 120.0082, 21.5394]),
        (3, "3 mm", 20, 27593.777328, &[252.8019, 103.6726, 230.6494, 21.5394, 51.1482]),
    ];
    let blend = |shape: &noshape_kernel::Shape, area: f64| shape.faces().iter().filter(|f| (f.area().unwrap() * 1e6 - area).abs() < 1e-3).count();
    for (n, radius, faces, volume, areas) in cases {
        let mut t = block();
        let b0 = t.ok().context.bodies[0].clone();
        let picks = sides[..n].iter().map(|d| face_with_normal(&b0, *d)).collect();
        t.add("fillet", &[("entities", q(picks)), ("radius", e(radius)), ("tangentPropagation", b(false))]);
        let r = t.ok();
        let shape = &r.context.bodies[0].shape;
        let v = shape.volume().unwrap() * 1e9;
        assert!(shape.faces().len() == faces && (v - volume).abs() < 0.2, "{n} faces {radius}: {} faces, {v} mm3", shape.faces().len());
        for &a in areas {
            assert_eq!(blend(shape, a), 2, "{n} faces {radius}: {a} mm2");
        }
    }
    let mut t = block();
    let b0 = t.ok().context.bodies[0].clone();
    let picks = [DVec3::new(0.0305, 0.0, 0.014), DVec3::new(0.06, 0.015, 0.014)].map(|at| edge_near(&b0, at));
    t.add("fillet", &[("entities", q(picks.to_vec())), ("radius", e("3 mm")), ("tangentPropagation", b(false))]);
    let r = t.ok();
    let shape = &r.context.bodies[0].shape;
    let v = shape.volume().unwrap() * 1e9;
    assert!(shape.faces().len() == 13 && (v - 27975.408199).abs() < 0.1, "two edges: {} faces, {v} mm3", shape.faces().len());
    let mut t = T::new();
    t.block(0.0, 0.0, 0.06, 0.034, "14 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(20.0, 13.0), (40.0, 13.0), (40.0, 21.0), (20.0, 21.0)].map(|(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3));
    let c = [20.0, 40.0].map(|x| sk.add_point(DVec2::new(x, 17.0) * 1e-3));
    sk.add_line_between(p[0], p[1]).unwrap();
    sk.add_line_between(p[2], p[3]).unwrap();
    sk.add_arc_between(c[1], p[1], p[2]).unwrap();
    sk.add_arc_between(c[0], p[3], p[0]).unwrap();
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("14 mm"))]);
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let region = t.regions(s).remove(0);
    t.extrude(region, "10 mm", "ADD");
    let b0 = t.ok().context.bodies[0].clone();
    let picks = [13.0, 21.0].map(|y| edge_near(&b0, DVec3::new(0.03, y * 1e-3, 0.024)));
    t.add("fillet", &[("entities", q(picks.to_vec())), ("radius", e("1.5 mm")), ("tangentPropagation", b(false))]);
    let r = t.ok();
    let shape = &r.context.bodies[0].shape;
    let v = shape.volume().unwrap() * 1e9;
    assert!(shape.faces().len() == 13 && (v - 30640.598287).abs() < 0.1, "a boss's two edges: {} faces, {v} mm3", shape.faces().len());
}

/// A 20 x 1.5 x 10 mm plate with half-round ends, one flat side picked for an R1 round with Tangent propagation: run on round
/// the whole outline the two sides' rounds would overlap, so only the side's own edges are rounded, as without propagation.
#[test]
fn a_picked_face_whose_tangent_edges_cant_be_rounded_rounds_its_own() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let at = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    sk.add_line(at(-10.0, -0.75), at(10.0, -0.75));
    sk.add_arc(at(10.0, 0.0), at(10.0, -0.75), at(10.0, 0.75));
    sk.add_line(at(10.0, 0.75), at(-10.0, 0.75));
    sk.add_arc(at(-10.0, 0.0), at(-10.0, 0.75), at(-10.0, -0.75));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = t.regions(s)[0].clone();
    t.extrude(region, "10 mm", "NEW");
    let b0 = t.ok().context.bodies[0].clone();
    let side = b0.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| (c - DVec3::new(0.0, -0.00075, 0.005)).length() < 1e-9)).unwrap();
    let f = t.add("fillet", &[("entities", q(vec![Reference::Face((*b0.faces[side]).clone())])), ("radius", e("1 mm"))]);
    for (radius, on, faces, volume) in [("0.7 mm", true, 14, 308.4746), ("0.7 mm", false, 8, 313.2956), ("1 mm", true, 8, 308.6897), ("1 mm", false, 8, 308.6897)] {
        t.set(f, "radius", e(radius));
        t.set(f, "tangentPropagation", b(on));
        let r = t.ok();
        let shape = &r.context.bodies[0].shape;
        let v = shape.volume().unwrap() * 1e9;
        assert!(shape.faces().len() == faces && (v - volume).abs() < 0.001, "{radius}, propagation {on}: {} faces, {v} mm3", shape.faces().len());
    }
}

/// The end face of a plate running into a round boss (qa's neg972-before-mirror): its three edges are rounded, the one at
/// the boss by a ball that touches the boss itself, not the plane tangent to it at the edge.
#[test]
fn a_plates_end_beside_a_round_boss_is_rounded_onto_the_boss() {
    // (The plate on either side of its end face: the corner at the boss wide or narrow.)
    for (y0, y1, out) in [(-0.008, 0.016, -1.0), (-0.032, -0.008, 1.0)] {
        let mut t = T::new();
        t.block(-0.060, y0, -0.020, y1, "4 mm");
        let id = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(-0.020, -0.020), 0.014));
        let region = t.regions(id)[0].clone();
        let boss = t.extrude(region, "20 mm", "ADD");
        t.set(boss, "symmetric", b(true));
        let body = t.ok().context.bodies[0].clone();
        let end = body.shape.faces().iter().position(|f| f.is_planar() && f.centroid().is_ok_and(|c| (c.y + 0.008).abs() < 1e-9)).expect("the plate's end");
        let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
        for propagate in [true, false] {
            t.add("fillet", &[("entities", q(vec![Reference::Face((*body.faces[end]).clone())])), ("radius", e("1 mm")), ("tangentPropagation", b(propagate))]);
            let round = t.ok().context.bodies[0].clone();
            // (The ball on the boss and the end face: 15 mm from the boss's axis, 1 mm off the face.)
            let up: f64 = 0.012 + out * 0.001;
            let axis = DVec2::new(-0.020 - (0.015f64.powi(2) - up.powi(2)).sqrt(), -0.020 + up);
            let on_the_boss = round.shape.faces().iter().any(|f| {
                matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { origin, radius, .. }) if (radius - 1e-3).abs() < 1e-9 && origin.truncate().distance(axis) < 1e-8)
            });
            let change = volume(&round) - volume(&body);
            assert!(on_the_boss && round.shape.is_valid() && round.shape.open_edges() == Ok(0), "plate to {out}, propagation {propagate}: {} faces, {change} mm3", round.shape.faces().len());
            t.ps.features.pop();
        }
    }
}

/// A duct with a lip (live's fillet-face-chain-duct-1224), its side and front outlines in mm: the edge of the lip's
/// underside on the end face goes on in line as a slanted face's.
fn duct_with_a_lip(side: &[Point], front: &[Point]) -> T {
    extruded_both_ways(&[(DatumPlane::Right, side, "NEW", "1400 mm"), (DatumPlane::Front, front, "INTERSECT", "1400 mm")])
}

/// A plane, the outline on it in mm, the operation and the depth.
type Outline<'a> = (DatumPlane, &'a [Point], &'a str, &'a str);
type Point = (f64, f64);

fn extruded_both_ways(outlines: &[Outline]) -> T {
    let mut t = T::new();
    for &(plane, points, operation, depth) in outlines {
        let mut sk = noshape_sketch::Sketch::new();
        let at: Vec<DVec2> = points.iter().map(|p| DVec2::new(p.0, p.1) * 1e-3).collect();
        for i in 0..at.len() {
            sk.add_line(at[i], at[(i + 1) % at.len()]);
        }
        let id = t.sketch(Reference::Plane(plane), sk);
        let region = t.regions(id)[0].clone();
        let x = t.extrude(region, depth, operation);
        t.set(x, "symmetric", b(true));
    }
    t
}

/// The slanted face of a rib between a base and a wall: its long edges' rounds end on the two rounds at its feet, and the
/// base and the wall go on past them uncut.
#[test]
fn a_ribs_slanted_face_is_rounded_without_cutting_into_the_base_past_it() {
    let bracket = [(0.0, 0.0), (50.0, 0.0), (50.0, 8.0), (8.0, 8.0), (8.0, 60.0), (0.0, 60.0)];
    let mut t = extruded_both_ways(&[(DatumPlane::Right, &bracket, "NEW", "80 mm"), (DatumPlane::Right, &[(8.0, 8.0), (30.0, 8.0), (8.0, 40.0)], "ADD", "5 mm")]);
    let body = t.ok().context.bodies[0].clone();
    let slanted = body.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| c.distance(DVec3::new(0.0, 0.019, 0.024)) < 1e-6)).expect("the rib's slanted face");
    t.add("fillet", &[("entities", q(vec![Reference::Face((*body.faces[slanted]).clone())])), ("radius", e("1 mm")), ("tangentPropagation", b(true))]);
    let r = t.ok();
    let round = &r.context.bodies[0].shape;
    for x in [-0.00245, 0.00245] {
        for at in [DVec3::new(x, 0.04, 0.00795), DVec3::new(x, 0.00795, 0.05)] {
            assert_eq!(round.classify_point(at, 1e-9).unwrap(), noshape_kernel::PointClass::Inside, "cut at {at}");
        }
    }
}

const SMALL_DUCT: ([Point; 8], [Point; 6]) = (
    [(-20.0, 0.0), (20.0, 0.0), (20.0, 16.0), (62.0, 50.0), (72.0, 50.0), (67.0, 70.0), (46.0, 70.0), (-20.0, 16.0)],
    [(0.0, 0.0), (-40.0, 0.0), (-40.0, 16.0), (-90.0, 50.0), (-90.0, 70.0), (0.0, 70.0)],
);

/// The lip's underside with tangent propagation: its four edges and the one going on in line are rounded. At the vertex
/// of four edges the ball rolls round the inner edge's round (a torus) and straight on along the wall below it (a small
/// cylinder), up to the round of the edge in line. The inner edge and the edge in line alone the same.
#[test]
fn a_lips_underside_is_rounded_with_the_edge_in_line_beside_it() {
    let big = (
        [(-120.0, 0.0), (120.0, 0.0), (120.0, 95.0), (410.0, 330.0), (455.0, 330.0), (432.0, 445.0), (305.0, 445.0), (-120.0, 95.0)],
        [(0.0, 0.0), (-250.0, 0.0), (-250.0, 95.0), (-610.0, 330.0), (-610.0, 445.0), (0.0, 445.0)],
    );
    // (The duct, the whole face or two edges picked, radius in mm: live's faces; the change in mm³ integrated from live's
    // surfaces, whose areas are ours: live's own figure is off by 1e-6 of the part.)
    let cases = [(SMALL_DUCT, true, 1.0, 20, -38.3675), (SMALL_DUCT, false, 1.0, 17, -2.7084), (big, true, 1.0, 20, -226.8), (big, true, 5.0, 20, -5675.62), (big, false, 1.0, 17, -12.375)];
    let mut wrong = Vec::new();
    for ((side, front), whole, r, faces, change) in cases {
        let mut t = duct_with_a_lip(&side, &front);
        let body = t.ok().context.bodies[0].clone();
        // (The end face's x, the inner edge's y, the underside's z.)
        let [x, y, z] = [front[3].0, side[3].0, side[3].1].map(|v| v * 1e-3);
        let picks = if whole {
            let under = body.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| (c.z - z).abs() < 1e-9)).expect("the lip's underside");
            vec![Reference::Face((*body.faces[under]).clone())]
        } else {
            // (The slanted edge starts on the back's plane.)
            let (low, high) = (side[7], side[6]);
            let back = (low.0 + (high.0 - low.0) * (z * 1e3 - low.1) / (high.1 - low.1)) * 1e-3;
            vec![edge_near(&body, DVec3::new(x / 2.0, y, z)), edge_near(&body, DVec3::new(x, (back + y) / 2.0, z))]
        };
        t.add("fillet", &[("entities", q(picks)), ("radius", e(&format!("{r} mm"))), ("tangentPropagation", b(true))]);
        let res = t.regen();
        let round = &res.context.bodies[0];
        let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
        let ours = (round.shape.faces().len(), volume(round) - volume(&body));
        let tori = round.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { major_radius, .. }) if (major_radius - 2e-3 * r).abs() < 1e-9)).count();
        if res.display.features.last().unwrap().status == FeatureStatus::Error || ours.0 != faces || (ours.1 - change).abs() > 5e-4 * change.abs() || tori != if whole { 2 } else { 1 } {
            wrong.push(format!("end at {x}, whole face {whole}, {r} mm: {ours:?}, {tori} tori, right {:?}", (faces, change)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The edge of a lip that goes on in line as a slanted face's edge, picked alone: as live (fillet-face-chain-duct-1224),
/// its round ends at the wall beside the lip, extended, and leaves the edge that goes on as it is.
#[test]
fn a_lips_round_stops_where_its_edge_goes_on_in_line_with_another_face() {
    let mut t = duct_with_a_lip(&SMALL_DUCT.0, &SMALL_DUCT.1);
    let body = t.ok().context.bodies[0].clone();
    let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
    let edge = edge_near(&body, DVec3::new(-0.09, 0.067, 0.05));
    t.add("fillet", &[("entities", q(vec![edge.clone()])), ("radius", e("1 mm")), ("tangentPropagation", b(false))]);
    let r = t.ok();
    let round = &r.context.bodies[0];
    let (faces, less) = (round.shape.faces().len(), volume(round) - volume(&body));
    // (1 - pi/4) r2 over the length left by the wall and the slanted back, integrated by hand
    assert!(faces == 13 && (less + 2.0748).abs() < 1e-3, "{faces} faces, {less} mm3");
    for end in [DVec3::new(-0.09, 0.06323529, 0.051), DVec3::new(-0.09, 0.07175, 0.051), DVec3::new(-0.089, 0.062, 0.05), DVec3::new(-0.089, 0.072, 0.05)] {
        assert!(round.shape.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| p.distance(end) < 1e-7)), "no corner at {end}");
    }
    // Both edges, picked or by propagation: live refuses, ours rounded the slanted face's alone without a word.
    let slanted = edge_near(&body, DVec3::new(-0.09, 0.04178, 0.05));
    for (picks, propagate) in [(vec![slanted.clone()], false), (vec![slanted.clone(), edge.clone()], false), (vec![edge.clone()], true), (vec![slanted], true)] {
        let last = t.ps.features.last().unwrap().id;
        t.set(last, "entities", q(picks.clone()));
        t.set(last, "tangentPropagation", b(propagate));
        let r = t.regen();
        let refused = r.display.features.last().unwrap().status == FeatureStatus::Error;
        let round = &r.context.bodies[0];
        let (faces, less) = (round.shape.faces().len(), volume(round) - volume(&body));
        assert!(refused == (picks.len() > 1 || propagate), "{} picks, propagation {propagate}: refused {refused}, {faces} faces, {less} mm3", picks.len());
    }
}

/// A block's top edge whose side leans by an angle over one half (live's line-edges-tilt-1225): both halves are rounded
/// together only where their rounds end within 0.01 mm of each other and the sides are less than 7 degrees apart, ours
/// always, each half a cylinder up to the joint; the half that sticks out further, picked alone, is rounded on over the
/// other.
#[test]
fn two_halves_of_an_edge_over_a_leaning_side_are_both_rounded() {
    // (Degrees, radius in mm, the upright and the leaning half picked: live's faces and change in mm³, None: refused.)
    type Case = (f64, f64, [bool; 2], Option<(usize, f64)>);
    let (both, upright, leaning) = ([true, true], [true, false], [false, true]);
    let cases: [Case; 14] = [
        (15.0, 2.0, both, None),
        (-15.0, 2.0, both, None),
        (2.0, 2.0, both, None),
        (0.5, 1.0, both, None),
        (0.5, 0.838238, both, None),
        (0.1, 6.0, both, None),
        (8.0, 0.02, both, None),
        (0.5, 0.789408, both, Some((10, -10.6117))),
        (0.1, 4.0, both, Some((10, -274.2145))),
        (2.0, 0.2, both, Some((10, -0.6645))),
        (15.0, 2.0, upright, Some((9, -34.3363))),
        (15.0, 2.0, leaning, Some((9, -31.4876))),
        (-15.0, 2.0, upright, Some((9, -59.8426))),
        (-15.0, 2.0, leaning, Some((9, -61.9084))),
    ];
    let mut wrong = Vec::new();
    for (degrees, r, picked, live) in cases {
        let mut t = T::new();
        let foot = -20.0 * degrees.to_radians().tan();
        for (foot, opposite, operation) in [(0.0, true, "NEW"), (foot, false, "ADD")] {
            let at = [(foot, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0)].map(|(x, y): (f64, f64)| DVec2::new(x, y) * 1e-3);
            let mut sk = noshape_sketch::Sketch::new();
            for i in 0..4 {
                sk.add_line(at[i], at[(i + 1) % 4]);
            }
            let id = t.sketch(Reference::Plane(DatumPlane::Right), sk);
            let region = t.regions(id)[0].clone();
            let x = t.extrude(region, "40 mm", operation);
            t.set(x, "oppositeDirection", b(opposite));
        }
        let body = t.ok().context.bodies[0].clone();
        let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
        let halves = [-0.02, 0.02].map(|x| edge_near(&body, DVec3::new(x, 0.0, 0.02)));
        let picks = halves.into_iter().zip(picked).filter(|(_, p)| *p).map(|(h, _)| h).collect();
        t.add("fillet", &[("entities", q(picks)), ("radius", e(&format!("{r} mm"))), ("tangentPropagation", b(false))]);
        let r2 = t.regen();
        let refused = r2.display.features.last().unwrap().status == FeatureStatus::Error;
        let round = &r2.context.bodies[0];
        let ours = (!refused).then(|| (round.shape.faces().len(), volume(round) - volume(&body)));
        // (Each half's section, between its faces' angle and the ball. Live's volume of the two is up to 0.8 % off its
        // own faces' areas.)
        let section = |angle: f64| r * r * (1.0 / (angle / 2.0).tan() - (std::f64::consts::PI - angle) / 2.0);
        let right = std::f64::consts::FRAC_PI_2;
        let (want, tol) = match live {
            Some(l) if picked != both => (l, 2e-3),
            _ => ((10, -40.0 * (section(right) + section(right + degrees.to_radians()))), 1e-4 * r),
        };
        let as_live = live.is_none_or(|l| l.0 == want.0 && (l.1 - want.1).abs() < 0.01 * l.1.abs());
        if !as_live || ours.is_none_or(|o| o.0 != want.0 || (o.1 - want.1).abs() > tol) {
            wrong.push(format!("{degrees} degrees, {r} mm, {picked:?}: {ours:?}, want {want:?}, live {live:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The limit of a round's tries counts the work of every thread: a bracket's inner corner takes the same steps with
/// OCCT's pool of one thread and of eight (counted on the calling thread alone, a pick near the limit failed by chance).
#[test]
fn a_rounds_work_counts_the_same_on_one_thread_and_on_eight() {
    const INSIDE: &str = "NOSHAPE_TEST_ROUND_WORK";
    if std::env::var_os(INSIDE).is_some() {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let at = [(-60.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (0.7164, 42.9813), (-60.0, 42.9813)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
        for i in 0..at.len() {
            sk.add_line(at[i], at[(i + 1) % at.len()]);
        }
        let id = t.sketch(Reference::Plane(DatumPlane::Right), sk);
        let region = t.regions(id)[0].clone();
        let x = t.extrude(region, "40 mm", "NEW");
        t.set(x, "symmetric", b(true));
        let picks = [(0.0, 0.02, 0.02), (0.02, 0.04, 0.02), (-0.02, 0.04, 0.02)].map(|p| edge_near(&t.ok().context.bodies[0], DVec3::from(p)));
        t.add("fillet", &[("entities", q(picks.to_vec())), ("radius", e("2 mm"))]);
        eprintln!("work: faces {}", t.ok().context.bodies[0].shape.faces().len());
        return;
    }
    let name = std::thread::current().name().expect("a test's thread").to_string();
    let run = |threads: &str| {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([&name, "--exact", "--nocapture", "--test-threads", "1"])
            .envs([(INSIDE, "1"), ("NOSHAPE_OCCT_THREADS", threads), ("NOSHAPE_BOP_PARALLEL", "1"), ("NOSHAPE_WORK_TRACE", "1")])
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{threads} threads: {said}");
        assert!(said.lines().any(|l| l == "work: faces 13"), "{threads} threads: {said}");
        let steps = said.lines().filter_map(|l| l.strip_prefix("work: fillet.try ")?.split(' ').next()?.parse::<u64>().ok()).sum::<u64>();
        assert!(steps > 0, "{threads} threads, no try counted: {said}");
        steps as f64
    };
    // (Up to 2 % apart from run to run: OCCT's maps are ordered by address.)
    let one = run("1");
    for _ in 0..3 {
        let eight = run("8");
        assert!((eight / one - 1.0).abs() < 0.1, "{eight} steps on eight threads, {one} on one");
    }
}

/// A groove round a post, its two feet rounded, its rims within two radii of them, and a pattern of them: no round reaches
/// a rim (a shaft's end on them), so none has its ball tools made to look for one it runs past (each of a pattern's copies paid for them: a watch
/// dock's took ten times as long). A boss's foot 1 mm from a plate's side does.
#[test]
fn a_grooves_rounds_and_their_pattern_make_no_tools_to_look_for_an_overflow() {
    const INSIDE: &str = "NOSHAPE_TEST_GROOVE_FEET";
    let outline = |t: &mut T, plane: Reference, sizes: &[(f64, f64, f64)]| {
        let mut sk = noshape_sketch::Sketch::new();
        for &(w, h, r) in sizes {
            let (x, y) = (w / 2.0, h / 2.0);
            let p = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
            let ends = [(r - x, -y), (x - r, -y), (x, r - y), (x, y - r), (x - r, y), (r - x, y), (-x, y - r), (-x, r - y)].map(|q| p(q.0, q.1));
            let centers = [(x - r, r - y), (x - r, y - r), (r - x, y - r), (r - x, r - y)].map(|q| p(q.0, q.1));
            for i in 0..4 {
                sk.add_line(ends[2 * i], ends[2 * i + 1]);
                sk.add_arc(centers[i], ends[2 * i + 1], ends[(2 * i + 2) % 8]);
            }
        }
        let id = t.sketch(plane, sk);
        t.regions(id).pop().unwrap()
    };
    if std::env::var_os(INSIDE).is_some() {
        let mut t = T::new();
        let post = outline(&mut t, Reference::Plane(DatumPlane::Top), &[(39.8, 15.8, 2.4)]);
        t.extrude(post, "40 mm", "NEW");
        let level = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e("5 mm"))]);
        let ring = outline(&mut t, Reference::FeaturePlane(level), &[(39.8, 15.8, 2.4), (38.4, 14.4, 1.7)]);
        let groove = t.extrude(ring, "1.6 mm", "REMOVE");
        let feet = [5.0, 6.6].map(|z| edge_near(&t.ok().context.bodies[0], DVec3::new(0.0, -7.2, z) * 1e-3));
        let round = t.add("fillet", &[("entities", q(feet.to_vec())), ("radius", e("0.4 mm")), ("tangentPropagation", b(true)), ("allowEdgeOverflow", b(true))]);
        let copied = [groove, round].map(Reference::Feature).to_vec();
        t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(copied)), ("directionOne", q(vec![Reference::Plane(DatumPlane::Top)])), ("distance", e("5 mm")), ("instanceCount", e("5")), ("fullFeaturePattern", b(true))]);
        let r = t.ok();
        let grooved = r.context.bodies[0].shape.volume().unwrap() * 1e9;
        // (A shaft's groove as deep as the radius: its rounds end on its sharp rims.)
        let mut t = T::new();
        for (sizes, depth, op) in [(&[10.0][..], "20 mm", "NEW"), (&[10.0, 9.0][..], "4 mm", "REMOVE")] {
            let mut sk = noshape_sketch::Sketch::new();
            for r in sizes {
                sk.add_circle(DVec2::ZERO, r * 1e-3);
            }
            let plane = if op == "NEW" { Reference::Plane(DatumPlane::Top) } else { Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e("8 mm"))])) };
            let id = t.sketch(plane, sk);
            let region = t.regions(id).pop().unwrap();
            t.extrude(region, depth, op);
        }
        let shaft = t.ok().context.bodies[0].clone();
        let feet: Vec<Reference> = shaft.shape.edges().iter().zip(&shaft.edges).filter(|(e, _)| e.length().is_ok_and(|l| (l * 1e3 - 18.0 * PI).abs() < 1e-3)).map(|(_, n)| Reference::Edge((**n).clone())).collect();
        assert_eq!(feet.len(), 2, "the shaft's groove's feet");
        t.add("fillet", &[("entities", q(feet)), ("radius", e("1 mm")), ("allowEdgeOverflow", b(true))]);
        let (rounded, section) = (t.ok().context.bodies[0].shape.volume().unwrap() * 1e9, 1.0 - PI / 4.0);
        let want = PI * (2000.0 - 19.0 * 4.0) + 2.0 * 2.0 * PI * (9.0 * section + 5.0 / 6.0 - PI / 4.0);
        assert!((rounded - want).abs() < 1e-3, "the shaft: {rounded} mm3, want {want}");
        eprintln!("grooves: {grooved} mm3");
        let mut t = T::new();
        for (circle, depth, op) in [(false, "10 mm", "NEW"), (true, "22 mm", "ADD")] {
            let mut sk = noshape_sketch::Sketch::new();
            if circle {
                sk.add_circle(DVec2::new(9.0, 20.0) * 1e-3, 8e-3);
            } else {
                let at = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)].map(|p| DVec2::new(p.0, p.1) * 1e-3);
                for i in 0..4 {
                    sk.add_line(at[i], at[(i + 1) % 4]);
                }
            }
            let id = t.sketch(Reference::Plane(DatumPlane::Top), sk);
            let region = t.regions(id)[0].clone();
            t.extrude(region, depth, op);
        }
        let foot = edge_near(&t.ok().context.bodies[0], DVec3::new(17.0, 20.0, 10.0) * 1e-3);
        t.add("fillet", &[("entities", q(vec![foot])), ("radius", e("3 mm")), ("allowEdgeOverflow", b(true))]);
        eprintln!("boss: {} mm3", t.ok().context.bodies[0].shape.volume().unwrap() * 1e9);
        return;
    }
    let name = std::thread::current().name().expect("a test's thread").to_string();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([&name, "--exact", "--nocapture", "--test-threads", "1"])
        .envs([(INSIDE, "1"), ("NOSHAPE_BLEND_DEBUG", "1")])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{said}");
    let (grooves, boss) = said.split_once("grooves: ").expect("the grooves' volume");
    let made = |s: &str| s.lines().filter(|l| l.starts_with("foot overflow: ball tools for")).count();
    assert_eq!(made(grooves), 0, "tools made for the grooves' rounds");
    assert!(made(boss) > 0, "no tools made for the boss's round");
    let mm3 = |s: &str| s.split(' ').next().unwrap().parse::<f64>().unwrap();
    let pi = std::f64::consts::PI;
    let area = |w: f64, h: f64, r: f64| w * h - (4.0 - pi) * r * r;
    // (A round's section, and how far from the wall its centroid runs round a corner.)
    let (section, out) = ((1.0 - pi / 4.0) * 0.16, 0.4 * (5.0 / 6.0 - pi / 4.0) / (1.0 - pi / 4.0));
    let foot = section * (92.0 + 2.0 * pi * (1.7 + out));
    let want = area(39.8, 15.8, 2.4) * 40.0 - 5.0 * ((area(39.8, 15.8, 2.4) - area(38.4, 14.4, 1.7)) * 1.6 - 2.0 * foot);
    assert!((mm3(boss) - want).abs() < 1e-3, "{} mm3, want {want}", mm3(boss));
    let plate = boss.split_once("boss: ").expect("the boss's volume").1;
    assert!((mm3(plate) - 18515.2532).abs() < 0.1, "{plate}");
}

/// The corner of an L-bracket's inner edge and the edges beside it on one leg, all of live's fillet-l-corner-1224: the
/// concave round first, then the ball rolls round it and off the part along the other leg's side, a torus the leg's wall
/// cuts. An arc of the inner round picked alone rolls off at both ends; the leg's edge alone would run into the other leg.
/// (Volumes integrated by hand: live's readout is up to 0.1 mm³ off where the far edge is rounded too, its STEP isn't.)
#[test]
fn a_brackets_inner_corner_is_rounded_as_in_live() {
    let square = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (20.0, 50.0), (0.0, 50.0)];
    let open = [(-60.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (0.7164, 42.9813), (-60.0, 42.9813)];
    let sharp = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (35.0, 45.9808), (0.0, 45.9808)];
    let (inner, side, other, far) = (DVec3::new(0.0, 0.02, 0.02), DVec3::new(0.02, 0.04, 0.02), DVec3::new(-0.02, 0.04, 0.02), DVec3::new(0.0, 0.06, 0.02));
    let on_arc = 0.022 - 0.002 * 0.5f64.sqrt();
    let arc = DVec3::new(0.02, on_arc, on_arc);
    let (face, both) = (vec![inner, side, other, far], vec![inner, side, other]);
    // (Profile, inner edge rounded first, picks, radius in mm, propagation off and on: faces, tori and change in mm³.)
    type Live = Option<(usize, usize, f64)>;
    let same = |faces: usize, tori: usize, change: f64| [Some((faces, tori, change)); 2];
    type Case = ([(f64, f64); 6], bool, Vec<DVec3>, u32, [Live; 2]);
    let cases: Vec<Case> = vec![
        (square, false, face.clone(), 2, same(14, 2, -72.7147)),
        (square, false, vec![inner, side], 2, same(11, 1, -2.7881)),
        (square, false, both.clone(), 2, same(13, 2, -39.9124)),
        (square, false, vec![side], 2, same(9, 0, -34.3363)),
        (square, false, face.clone(), 5, same(14, 2, -492.3624)),
        (square, true, vec![side], 2, [None, Some((12, 1, -59.9540))]),
        (square, true, vec![side, arc], 2, [Some((11, 1, -37.1244)), Some((12, 1, -59.9540))]),
        (square, true, vec![arc], 2, [Some((10, 1, -5.7107)), Some((12, 1, -59.9540))]),
        (open, false, face.clone(), 2, same(14, 2, -101.1549)),
        (open, false, both.clone(), 2, same(13, 2, -68.3526)),
        (sharp, false, face, 2, same(14, 2, 2.8394)),
        (sharp, false, both, 2, same(13, 2, 35.6418)),
    ];
    let mut wrong = Vec::new();
    for (i, (profile, rounded, picks, radius, live)) in cases.into_iter().enumerate() {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let at = profile.map(|p| DVec2::new(p.0, p.1) * 1e-3);
        for i in 0..at.len() {
            sk.add_line(at[i], at[(i + 1) % at.len()]);
        }
        let id = t.sketch(Reference::Plane(DatumPlane::Right), sk);
        let region = t.regions(id)[0].clone();
        let x = t.extrude(region, "40 mm", "NEW");
        t.set(x, "symmetric", b(true));
        if rounded {
            let edge = edge_near(&t.ok().context.bodies[0], inner);
            t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("2 mm"))]);
        }
        let body = t.ok().context.bodies[0].clone();
        let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
        let edges: Vec<_> = picks.iter().map(|p| edge_near(&body, *p)).collect();
        let round = t.add("fillet", &[("entities", q(edges)), ("radius", e(&format!("{radius} mm"))), ("tangentPropagation", b(false))]);
        for (propagation, live) in [false, true].into_iter().zip(live) {
            t.set(round, "tangentPropagation", b(propagation));
            let r = t.regen();
            let ours = (r.display.features.last().unwrap().status != FeatureStatus::Error).then(|| {
                let b = &r.context.bodies[0];
                let tori = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { .. }))).count();
                (b.shape.faces().len(), tori, volume(b) - volume(&body))
            });
            let alike = match (ours, live) {
                (Some(a), Some(b)) => (a.0, a.1) == (b.0, b.1) && (a.2 - b.2).abs() < 1e-3,
                (a, b) => a.is_none() && b.is_none(),
            };
            if !alike {
                wrong.push(format!("case {i}, propagation {propagation}: {ours:?}, live {live:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A plate's top edge and the foot of the wall beside it, the wall standing out past the plate's front: as live
/// (duct-1227), the foot's round rolls on round the edge's and down until the front ends it, one torus piece, no notch.
#[test]
fn a_foot_round_rolls_on_round_the_plates_edge_beside_a_wall_that_stands_out() {
    for (radius, propagation) in [(3.0f64, false), (3.0, true), (2.0, false)] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.04, "20 mm");
        let id = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.0, 0.04));
        let region = t.regions(id)[0].clone();
        t.extrude(region, "40 mm", "ADD");
        let body = t.ok().context.bodies[0].clone();
        assert!((body.shape.volume().unwrap() * 1e9 - 68000.0).abs() < 1e-6);
        let edges = vec![edge_near(&body, DVec3::new(0.03, 0.0, 0.02)), edge_near(&body, DVec3::new(0.0, 0.02, 0.02))];
        t.add("fillet", &[("entities", q(edges)), ("radius", e(&format!("{radius} mm"))), ("tangentPropagation", b(propagation))]);
        let b = t.ok().context.bodies[0].clone();
        assert!(b.shape.is_valid());
        // (By hand: the edge's round 60 long, the foot's 40 less the radius, the torus piece 0.563111 r³. Live at 3 mm: 67970.7807.)
        let quarter = (1.0 - std::f64::consts::FRAC_PI_4) * radius * radius;
        let exact = 68000.0 - 60.0 * quarter + (40.0 - radius) * quarter + 0.563111 * radius.powi(3);
        let volume = b.shape.volume().unwrap() * 1e9;
        assert!((volume - exact).abs() < 2e-3, "{radius} mm, propagation {propagation}: {volume}, {exact} expected");
        let tori = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { .. }))).count();
        assert_eq!((b.shape.faces().len(), b.shape.edges().len(), tori), (12, 29, 1), "{radius} mm, propagation {propagation}");
    }
}

/// One edge of a groove's rim where it crosses a chamfered hole, picked alone: as live (rail-edge-fillet-1224), its round
/// runs on along the groove past the hole's wall and the rim's other edge, one face down to the underside.
#[test]
fn a_rim_edge_beside_a_hole_is_rounded_past_the_hole() {
    // (Live's new face in mm²; the volume from the same geometry integrated by hand: live's own, some 0.003 mm³ off in 4738,
    // is too coarse for it.)
    // (OCCT's cut left the edge sharp, Ok, at 0.5 and 2 mm.)
    // (0.1 mm: 0.1997 in live; OCCT's stopped at the hole. The volume is as good as the kernel's in 4738 mm³.)
    let cases = [("0.1 mm", 0.19966, -0.001581), ("1 mm", 2.1372, -0.10855), ("0.5 mm", 1.0981, -0.03311), ("1.5 mm", 3.1219, -0.21116), ("2 mm", 4.0697, -0.33536)];
    for ((radius, area, change), propagation) in cases.into_iter().flat_map(|c| [(c, false), (c, true)]) {
        let mut t = T::new();
        t.block(-0.02, -0.01, 0.02, 0.01, "6 mm");
        let hole = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.00175));
        let region = t.regions(hole)[0].clone();
        let cut = t.extrude(region, "50 mm", "REMOVE");
        t.set(cut, "symmetric", b(true));
        let rim = edge_near(&t.ok().context.bodies[0], DVec3::new(0.00175, 0.0, 0.0));
        t.add("chamfer", &[("entities", q(vec![rim])), ("width", e("0.15 mm"))]);
        let groove = t.sketch(Reference::Plane(DatumPlane::Right), circle(DVec2::new(-0.001804, -0.00031), 0.000508));
        let region = t.regions(groove)[0].clone();
        let cut = t.extrude(region, "90 mm", "REMOVE");
        t.set(cut, "symmetric", b(true));
        let body = t.ok().context.bodies[0].clone();
        let volume = |b: &Body| b.shape.volume().unwrap() * 1e9;
        let (faces, before) = (body.shape.faces().len(), volume(&body));
        let edge = edge_near(&body, DVec3::new(-0.001015, -0.001495, 0.000093));
        t.add("fillet", &[("entities", q(vec![edge])), ("radius", e(radius)), ("tangentPropagation", b(propagation))]);
        let r = t.ok();
        let round = &r.context.bodies[0];
        let less = volume(round) - before;
        let areas: Vec<f64> = round.shape.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
        let fits = areas.iter().any(|a| (a - area).abs() < area * 2e-3);
        assert!(areas.len() == faces + 1 && fits && (less - change).abs() < (1e-3 * change.abs()).max(5e-5), "{radius}, propagation {propagation}: {faces} faces, now {areas:.4?} mm2, {less} mm3");
    }
}

/// A round wider than the corners it runs round: as live (fillet-tight-corner-1224), the sharp
/// block's round and then the corner's edge with the corner's own radius.
#[test]
fn a_round_wider_than_its_corners_runs_round_them() {
    let cases = [
        ("4.5 mm", true, true, 26, 26642.3434),
        ("6 mm", true, true, 26, 25508.365865),
        ("8.5 mm", true, false, 18, 25544.959769),
        ("4.5 mm", false, true, 16, 27407.000032),
        ("6 mm", false, true, 16, 26833.852273),
        ("8.5 mm", false, false, 13, 26827.322074),
    ];
    for (radius, propagate, faces_picked, faces, volume) in cases {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.06, 0.034, "14 mm");
        for (x, y, r) in [(0.0, 0.0, "5 mm"), (0.06, 0.0, "4 mm"), (0.06, 0.034, "8 mm"), (0.0, 0.034, "6 mm")] {
            let b = t.regen().context.bodies[0].clone();
            t.add("fillet", &[("entities", q(vec![edge_near(&b, DVec3::new(x, y, 0.007))])), ("radius", e(r))]);
        }
        let b0 = t.ok().context.bodies[0].clone();
        let picks = if faces_picked {
            vec![face_with_normal(&b0, DVec3::NEG_Y), face_with_normal(&b0, DVec3::X)]
        } else {
            [DVec3::new(0.0305, 0.0, 0.014), DVec3::new(0.06, 0.015, 0.014)].map(|at| edge_near(&b0, at)).to_vec()
        };
        t.add("fillet", &[("entities", q(picks)), ("radius", e(radius)), ("tangentPropagation", b(propagate))]);
        let r = t.ok();
        let shape = &r.context.bodies[0].shape;
        let v = shape.volume().unwrap() * 1e9;
        assert_eq!(shape.faces().len(), faces, "{radius}");
        // (Live's figure for 4.5 mm without propagation is 0.2 mm³ less than its own exported solid holds.)
        assert!(shape.is_valid());
        assert!((v - volume).abs() < 1e-5 * volume, "{radius}: {v}");
    }
}

/// A plate's tab with its under edges chamfered away and its slanted corners rounded: the ellipses where those rounds
/// run into the plate's side, as live's asm-scissor-lift (Studio 37a1a7's Fillet 3): each round takes the ellipse and
/// the wall's edge above it, 4.3725 mm³ and two faces, never the outward edge below.
#[test]
fn a_slanted_tabs_corner_is_rounded_into_the_plate() {
    for picks in [1, 2] {
        let mut t = T::new();
        t.block(0.0, -0.04, 0.04, 0.04, "5 mm");
        let tab = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.005, -0.0225, 0.0, 0.0225));
        let region = t.regions(tab)[0].clone();
        t.extrude(region, "5 mm", "ADD");
        let near = |t: &mut T, at: &[DVec3]| -> Vec<Reference> {
            let body = t.ok().context.bodies[0].clone();
            at.iter().map(|p| edge_near(&body, *p * 1e-3)).collect()
        };
        let under = near(&mut t, &[DVec3::new(-5.0, 0.0, 0.0), DVec3::new(-2.5, 22.5, 0.0), DVec3::new(-2.5, -22.5, 0.0)]);
        t.add("chamfer", &[("entities", q(under)), ("width", e("5 mm"))]);
        let corners = near(&mut t, &[DVec3::new(-2.5, 20.0, 2.5), DVec3::new(-2.5, -20.0, 2.5)]);
        t.add("fillet", &[("entities", q(corners)), ("radius", e("4 mm"))]);
        let of = |b: &Body| (b.shape.faces().len(), b.shape.edges().len(), b.shape.volume().unwrap() * 1e9);
        let before = of(&t.ok().context.bodies[0]);
        assert_eq!(before.0, 12);
        let ellipses = [DVec3::new(0.0, 17.666, 1.0578), DVec3::new(0.0, -17.666, 1.0578)];
        let ellipses = near(&mut t, &ellipses[..picks]);
        t.add("fillet", &[("entities", q(ellipses)), ("radius", e("2 mm")), ("tangentPropagation", b(true))]);
        let r = t.ok();
        let after = of(&r.context.bodies[0]);
        assert!(r.context.bodies[0].shape.is_valid());
        let (faces, edges, gained) = (after.0 - before.0, after.1 - before.1, after.2 - before.2);
        assert!(faces == 2 * picks && edges == 6 * picks && (gained - 4.3725 * picks as f64).abs() < 0.01 * picks as f64, "{picks} picked: {faces} faces, {edges} edges, {gained:.4} mm3");
    }
}

/// Replace a curved face with the surface its neighbour lies on: the neighbour runs on over it to the wall, and a round
/// between the two rolls again on it, as the outline drawn so (live, asm-scissor-lift Studio 2d82a0's Replace face 1;
/// slabs left two steps beside the round, 1.4 mm³ too much).
#[test]
fn a_curved_face_replaced_by_its_neighbours_surface_is_run_over() {
    let r = 0.05;
    let (centre, meet) = (DVec2::new(0.0, r), DVec2::new(0.01, r - (r * r - 0.01f64 * 0.01).sqrt()));
    let turned = |degrees: f64| {
        let tilt = (0.01 / r).asin() + degrees.to_radians();
        meet + DVec2::new(-tilt.sin(), tilt.cos()) * r
    };
    let below = |c: DVec2, x: f64| DVec2::new(x, c.y - (r * r - (x - c.x) * (x - c.x)).sqrt());
    let part = |other: Option<DVec2>, rounds: usize| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let (corner, far) = (below(other.unwrap_or(centre), -0.005), below(centre, 0.03));
        let mut p: Vec<_> = [corner, DVec2::new(-0.005, 0.02), DVec2::new(0.03, 0.02), far].iter().map(|q| sk.add_point(*q)).collect();
        for k in 0..3 {
            sk.add_line_between(p[k], p[k + 1]).unwrap();
        }
        let c = sk.add_point(centre);
        if let Some(other) = other {
            p.push(sk.add_point(meet));
            let o = sk.add_point(other);
            sk.add_arc_between(o, p[0], p[4]).unwrap();
            sk.add_arc_between(c, p[4], p[3]).unwrap();
        } else {
            sk.add_arc_between(c, p[0], p[3]).unwrap();
        }
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = t.regions(s)[0].clone();
        t.extrude(region, "10 mm", "NEW");
        for at in [corner, far].iter().take(rounds) {
            let edge = edge_near(&t.ok().context.bodies[0], at.extend(0.005));
            t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("4 mm"))]);
        }
        t
    };
    // (At 1.8 degrees, the lift's, the two faces are all but smooth.)
    for (rounds, degrees) in [(0, 3.0), (1, 3.0), (0, 1.8), (1, 1.8), (2, 1.8)] {
        let other = turned(degrees);
        let mut t = part(Some(other), rounds);
        let body = t.ok().context.bodies[0].clone();
        let face_at = |p: DVec2| {
            let f = body.shape.faces().iter().position(|f| f.project_point(p.extend(0.005)).is_ok_and(|q| q.distance < 1e-8)).unwrap();
            q(vec![Reference::Face((*body.faces[f]).clone())])
        };
        t.add("replaceFace", &[("replaceFaces", face_at(below(other, 0.005))), ("templateFace", face_at(below(centre, 0.02)))]);
        let res = t.ok();
        let (got, want) = (&res.context.bodies[0], part(None, rounds).ok().context.bodies[0].clone());
        assert!(got.shape.is_valid(), "{rounds} rounds, {degrees} degrees");
        assert_eq!(got.faces.len(), want.faces.len(), "{rounds} rounds, {degrees} degrees");
        let (v, w) = (got.shape.volume().unwrap(), want.shape.volume().unwrap());
        assert!((v - w).abs() < 1e-13, "{rounds} rounds, {degrees} degrees: {} mm³, drawn so {} mm³", v * 1e9, w * 1e9);
    }
}
