//! Feature evaluation engine: feature patterns that re-apply features,
//! thin extrude / revolve / sweep / loft, two-sided and up-to end types,
//! query variables, hole table edit logic and Edit curve control points.

use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::{BodyKind, FeatureStatus};
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{BodyId, DatumPlane, FeatureId, Reference, Role, Source, TopoName};
use noshape_model::regen::context::{Body, Context, LookupKind};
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
    fn set_sketch(&mut self, id: FeatureId, sk: noshape_sketch::Sketch) {
        self.set(id, "sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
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
    /// Offset plane parallel to Top.
    fn top_plane(&mut self, z: &str) -> FeatureId {
        self.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(z))])
    }
    fn ok(&mut self) -> RegenResult {
        let r = self.regen();
        for (i, s) in r.display.features.iter().enumerate() {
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
    ctx.bodies.iter().filter(|b| b.kind == BodyKind::Solid).filter_map(|b| b.shape.volume().ok()).sum()
}

fn near(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-12)
}

/// Edge of a body nearest to a point.
fn edge_near(b: &Body, p: DVec3) -> Reference {
    let (i, _) = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let v = noshape_kernel::make_vertex(p).unwrap();
            let d = noshape_kernel::distance(&v, e).unwrap().distance;
            // Prefer edges through the point; break ties by midpoint distance.
            let info = e.edge_info().unwrap();
            let m = e.point_at((info.first_param + info.last_param) * 0.5).unwrap();
            (i, d * 1e3 + m.distance(p))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    Reference::Edge((*b.edges[i]).clone())
}

fn copies(b: &Arc<Body>) -> usize {
    b.faces.iter().filter(|n| format!("{n:?}").contains("Copy")).count()
}

// ------------------------------------------------------------------ feature pattern (reapply)

const BLOCK_V: f64 = 0.1 * 0.02 * 0.01;

/// Block 100x20x10 mm with a cut cylinder pocket at (10, 10) mm, r = 3 mm,
/// 5 mm deep. Returns (pocket sketch, cut).
fn pocket_setup(t: &mut T) -> (FeatureId, FeatureId) {
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let pl = t.top_plane("10 mm");
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.01, 0.01), 0.003));
    let r = t.regions(cs)[0].clone();
    let cut = t.extrude(r, "5 mm", "REMOVE");
    t.set(cut, "oppositeDirection", b(true));
    (cs, cut)
}

fn feature_pattern(t: &mut T, feats: Vec<FeatureId>, count: &str, reapply: bool) -> FeatureId {
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(feats.into_iter().map(Reference::Feature).collect())),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])),
            ("distance", e("20 mm")),
            ("instanceCount", e(count)),
            ("fullFeaturePattern", b(reapply)),
        ],
    )
}

/// A region picked twice is extruded once, as live's query (a set) has it: with the region it touches, one face across
/// both (c2-impeller-loft's Extrude 4: two queries of one region; its prism made twice and fused).
#[test]
fn a_region_picked_twice_extrudes_once() {
    let mut t = T::new();
    let mut sk = rect(0.0, 0.0, 0.02, 0.01);
    let (a, b) = (sk.add_point(DVec2::new(0.01, 0.0)), sk.add_point(DVec2::new(0.01, 0.01)));
    sk.add_line_between(a, b).unwrap();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = t.regions(s);
    assert_eq!(r.len(), 2);
    let x = t.extrude(r[0].clone(), "5 mm", "NEW");
    t.set(x, "entities", q(vec![r[0].clone(), r[0].clone()]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert_eq!(res.context.bodies[0].shape.faces().len(), 6);
    assert!(near(total_volume(&res.context), 0.01 * 0.01 * 0.005, 1e-9));
    t.set(x, "entities", q(vec![r[0].clone(), r[1].clone(), r[0].clone()]));
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert_eq!(res.context.bodies[0].shape.faces().len(), 6);
    assert!(near(total_volume(&res.context), 0.02 * 0.01 * 0.005, 1e-9));
}

/// A plate (40 x 30 x 10 mm) of a whole sketch that also has a circle beside it, and that sketch with the circle moved
/// across the plate's far side.
fn plate_and_circle(t: &mut T) -> (FeatureId, noshape_sketch::Sketch) {
    let with = |x: f64| {
        let mut sk = rect(0.0, 0.0, 0.04, 0.03);
        sk.add_circle(DVec2::new(x, 0.015), 0.008);
        sk
    };
    let s = t.sketch(Reference::Plane(DatumPlane::Top), with(0.06));
    t.extrude(Reference::Sketch(s), "10 mm", "NEW");
    (s, with(0.04))
}

/// An edge and a face picked on the end of an extruded whole sketch stay picked when a changed size makes its curves
/// cross, which gives the region they stand on another name.
#[test]
fn picks_on_a_whole_sketchs_end_stay_when_its_curves_come_to_cross() {
    let mut t = T::new();
    let (s, crossed) = plate_and_circle(&mut t);
    let res = t.ok();
    let plate = res.context.bodies.iter().find(|b| b.shape.faces().len() == 6).unwrap().clone();
    let top = plate.faces.iter().enumerate().find(|(i, _)| plate.shape.faces()[*i].face_plane().unwrap().is_some_and(|p| p.origin.z > 0.0099 && p.unit_normal().z.abs() > 0.99)).unwrap().1.clone();
    let boss = t.sketch(Reference::Face((*top).clone()), circle(DVec2::new(0.02, 0.015), 0.003));
    let disc = t.regions(boss)[0].clone();
    t.add("fillet", &[("entities", q(vec![edge_near(&plate, DVec3::new(0.0, 0.015, 0.01))])), ("radius", e("2 mm"))]);
    t.extrude(disc, "5 mm", "ADD");
    let volume = total_volume(&t.ok().context);
    let (disc, half) = (PI * 0.008 * 0.008 * 0.01, 0.5);
    t.set_sketch(s, crossed);
    let res = t.ok();
    assert!(res.display.features.iter().all(|f| f.missing == 0));
    assert!(near(total_volume(&res.context), volume - disc * half, 1e-6), "{} vs {}", total_volume(&res.context), volume - disc * half);
}

/// A pick on an end that a later feature cut away is gone, though another region of the sketch, along the same line, has
/// an end there still.
#[test]
fn a_pick_on_an_end_cut_away_stays_gone() {
    let mut t = T::new();
    let mut sk = rect(0.0, 0.0, 0.04, 0.03);
    for x in [0.01, 0.024] {
        let (a, c) = (sk.add_point(DVec2::new(x, 0.0)), sk.add_point(DVec2::new(x, 0.03)));
        sk.add_line_between(a, c).unwrap();
    }
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let strips = t.regions(s);
    let (right, left) = (strips[0].clone(), strips[2].clone());
    let x = t.extrude(right.clone(), "10 mm", "NEW");
    t.set(x, "entities", q(vec![right, left.clone()]));
    let ends: Vec<TopoName> = t.ok().context.bodies.iter().flat_map(|b| b.faces.iter()).map(|n| (**n).clone()).collect();
    let Reference::SketchRegion { key, .. } = left else { panic!("a region") };
    let end = TopoName::Face { feature: x, role: Role::CapEnd(Some(Source::Region { sketch: s, key })) };
    assert!(ends.contains(&end), "{ends:?}");
    let cut = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.015, 0.04));
    let r = t.regions(cut)[0].clone();
    t.extrude(r, "20 mm", "REMOVE");
    let on = t.sketch(Reference::Face(end), circle(DVec2::new(0.005, 0.015), 0.003));
    let res = t.regen();
    assert_eq!(res.display.features.iter().find(|f| f.id == on).unwrap().missing, 1);
}

/// A whole sketch (its feature-list row) extrudes its outer regions around their holes: a plate with a circle in it
/// becomes a plate with a hole, not a solid plate (qa EXTRUDE-PRESELECTED-SKETCH-FILLS-HOLE; live qSketchRegion(…, true)).
/// A disc in that hole holding a smaller circle is left out too.
#[test]
fn a_whole_sketch_extrudes_around_its_holes() {
    let mut t = T::new();
    let mut sk = rect(0.0, 0.0, 0.04, 0.03);
    sk.add_circle(DVec2::new(0.02, 0.015), 0.006);
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    assert_eq!(t.regions(s).len(), 2);
    t.extrude(Reference::Sketch(s), "10 mm", "NEW");
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let plate = (0.04 * 0.03 - std::f64::consts::PI * 0.006 * 0.006) * 0.01;
    assert!(near(total_volume(&res.context), plate, 1e-9), "{} vs {plate}", total_volume(&res.context));
    assert_eq!(res.context.bodies[0].shape.faces().len(), 7);

    let mut t = T::new();
    let mut sk = rect(0.0, 0.0, 0.04, 0.03);
    sk.add_circle(DVec2::new(0.02, 0.015), 0.008);
    sk.add_circle(DVec2::new(0.02, 0.015), 0.004);
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    assert_eq!(t.regions(s).len(), 3);
    t.extrude(Reference::Sketch(s), "10 mm", "NEW");
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let plate = (0.04 * 0.03 - std::f64::consts::PI * 0.008 * 0.008) * 0.01;
    assert!(near(total_volume(&res.context), plate, 1e-9), "{} vs {plate}", total_volume(&res.context));
}

/// A drafted Through all cut patterned with Reapply (c2-valve-config's Circular pattern 1): each hole is the cone's
/// frustum through the block (its cutters reach just past the part, not 2 m on, where they flared into each other).
#[test]
fn reapplied_drafted_through_all_holes() {
    let mut t = T::new();
    let (_, cut) = pocket_setup(&mut t);
    t.set(cut, "endBound", en("THROUGH_ALL"));
    t.set(cut, "hasDraft", b(true));
    t.set(cut, "draftAngle", e("10 deg"));
    feature_pattern(&mut t, vec![cut], "4", true);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    assert!(res.context.bodies[0].shape.is_valid());
    // Radius 3 mm at the top, 10 mm down at 10 deg (narrowing or widening).
    let frustum = |s: f64| {
        let (r0, h) = (0.003, 0.01);
        let r1 = r0 + s * h * 10f64.to_radians().tan();
        PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
    };
    let removed = BLOCK_V - total_volume(&res.context);
    assert!(near(removed, 4.0 * frustum(1.0), 1e-6) || near(removed, 4.0 * frustum(-1.0), 1e-6), "{removed}");
}

#[test]
fn reapplied_pocket_pattern_follows_seed_edits() {
    let mut t = T::new();
    let (cs, cut) = pocket_setup(&mut t);
    feature_pattern(&mut t, vec![cut], "4", true);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    let pocket = |r: f64, d: f64| PI * r * r * d;
    let removed = BLOCK_V - total_volume(&res.context);
    assert!(near(removed, 4.0 * pocket(0.003, 0.005), 1e-3), "{removed}");
    // Wall + floor of three instances are named as copies.
    assert_eq!(copies(&res.context.bodies[0]), 6);
    // Editing the seed sketch updates every instance.
    t.set_sketch(cs, circle(DVec2::new(0.01, 0.01), 0.004));
    let res = t.ok();
    let removed = BLOCK_V - total_volume(&res.context);
    assert!(near(removed, 4.0 * pocket(0.004, 0.005), 1e-3), "{removed}");
    // ... and so does editing the seed feature.
    t.set(cut, "depth", e("7 mm"));
    let res = t.ok();
    let removed = BLOCK_V - total_volume(&res.context);
    assert!(near(removed, 4.0 * pocket(0.004, 0.007), 1e-3), "{removed}");
}

#[test]
fn reapplied_boss_pattern_and_mirror() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let pl = t.top_plane("10 mm");
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.01, 0.01), 0.003));
    let r = t.regions(cs)[0].clone();
    let boss = t.extrude(r, "5 mm", "ADD");
    let boss_v = PI * 0.003f64.powi(2) * 0.005;
    feature_pattern(&mut t, vec![boss], "3", true);
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1, "bosses merge into the part");
    assert!(near(total_volume(&res.context), BLOCK_V + 3.0 * boss_v, 1e-4), "{}", total_volume(&res.context));
    // Mirror of the boss across x = 50 mm (Reapply is the Mirror default).
    let mp = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("50 mm"))]);
    t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(mp)]))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), BLOCK_V + 4.0 * boss_v, 1e-4), "{}", total_volume(&res.context));
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb.max.z - 0.015).abs() < 1e-6);
}

#[test]
fn reapplied_instance_references_survive_edits() {
    let mut t = T::new();
    let (cs, cut) = pocket_setup(&mut t);
    let fp = feature_pattern(&mut t, vec![cut], "3", true);
    let res = t.ok();
    let body = res.context.bodies[0].clone();
    // Rim edge of the third pocket (x = 50 mm).
    let rim = edge_near(&body, DVec3::new(0.05, 0.01 + 0.003, 0.01));
    assert!(format!("{rim:?}").contains("Copy"), "{rim:?}");
    t.add("chamfer", &[("entities", q(vec![rim])), ("width", e("0.5 mm"))]);
    let res = t.ok();
    let f0 = res.context.bodies[0].faces.len();
    // Upstream edits: seed depth, then the seed sketch.
    t.set(cut, "depth", e("6 mm"));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), f0);
    t.set_sketch(cs, circle(DVec2::new(0.01, 0.01), 0.0035));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), f0);
    // The geometric path names instances the same way: the chamfer still resolves.
    t.set(fp, "fullFeaturePattern", b(false));
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), f0);
}

/// Bosses standing flush with a block's front wall, each overlapping the one before: the wall stays one face, and its
/// edges go by the same names however many there are. A pick an older version made by a piece's name is still found.
#[test]
fn a_wall_that_patterned_bosses_join_keeps_its_name_at_every_count() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let top = t.top_plane("10 mm");
    let s = t.sketch(Reference::FeaturePlane(top), rect(0.01, 0.0, 0.015, 0.008));
    let r = t.regions(s)[0].clone();
    let boss = t.extrude(r, "3 mm", "ADD");
    let foot = edge_near(&t.ok().context.bodies[0], DVec3::new(0.015, 0.004, 0.01));
    let fillet = t.add("fillet", &[("entities", q(vec![foot])), ("radius", e("0.5 mm"))]);
    let pattern = feature_pattern(&mut t, vec![boss, fillet], "4", true);
    t.set(pattern, "distance", e("4 mm"));
    let edges = |t: &mut T, count: usize| {
        t.set(pattern, "instanceCount", e(&count.to_string()));
        let res = t.ok();
        let edge = |p| edge_near(&res.context.bodies[0], p);
        [edge(DVec3::new(0.005, 0.0, 0.01)), edge(DVec3::new(0.07, 0.0, 0.01)), edge(DVec3::new(0.05, 0.0, 0.0))]
    };
    let at_4 = edges(&mut t, 4);
    for count in [2, 3, 5, 6] {
        assert_eq!(edges(&mut t, count), at_4, "{count} bosses");
    }
    let (Reference::Edge(right), Reference::Edge(bottom)) = (&at_4[1], &at_4[2]) else { panic!("{at_4:?}") };
    let (TopoName::Edge { faces: of_right, .. }, TopoName::Edge { faces: of_bottom, .. }) = (right, bottom) else { panic!("{at_4:?}") };
    let wall = of_right.iter().find(|f| of_bottom.contains(f)).unwrap();
    let mut removed = |count: usize, pick: TopoName| {
        t.set(pattern, "instanceCount", e(&count.to_string()));
        let plain = total_volume(&t.ok().context);
        t.add("fillet", &[("entities", q(vec![Reference::Edge(pick)])), ("radius", e("0.8 mm"))]);
        let filleted = total_volume(&t.ok().context);
        t.ps.features.pop();
        (plain - filleted) * 1e9
    };
    for (count, pieces) in [(4, 3), (4, 1), (3, 3), (6, 3)] {
        let piece = (0..pieces).fold(wall.clone(), |parent, _| Arc::new(TopoName::Split { parent, by: pattern, ordinal: 1 }));
        let old = right.renamed(&|n| (*n == **wall).then(|| piece.clone())).unwrap();
        let (by_old, by_new) = (removed(count, old), removed(count, right.clone()));
        assert!(by_new > 8.0 && (by_old - by_new).abs() < 1e-6, "{count} bosses, {pieces} pieces deep: {by_old}, {by_new}");
    }
}

/// The same wall with one boss and its mirrored copy overlapping it: one name wherever the mirror plane stands, and a
/// pick by the piece's old name finds that one edge or none.
#[test]
fn a_wall_that_a_mirrored_boss_joins_keeps_its_name_wherever_the_plane_stands() {
    let mut t = T::new();
    t.block(-0.05, 0.0, 0.05, 0.02, "10 mm");
    let top = t.top_plane("10 mm");
    let s = t.sketch(Reference::FeaturePlane(top), rect(-0.001, 0.0, 0.005, 0.008));
    let r = t.regions(s)[0].clone();
    let boss = t.extrude(r, "3 mm", "ADD");
    let plane = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("0.5 mm"))]);
    let mirror = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(plane)])), ("fullFeaturePattern", b(true))]);
    let edges = |t: &mut T, offset: &str| {
        t.set(plane, "offset", e(offset));
        let res = t.ok();
        [0.01, 0.0].map(|z| edge_near(&res.context.bodies[0], DVec3::new(0.03, 0.0, z)))
    };
    let named = edges(&mut t, "0.5 mm");
    for offset in ["0 mm", "1 mm", "1.5 mm"] {
        assert_eq!(edges(&mut t, offset), named, "the plane at {offset}");
    }
    let [Reference::Edge(right), Reference::Edge(bottom)] = &named else { panic!("{named:?}") };
    let (TopoName::Edge { faces: of_right, .. }, TopoName::Edge { faces: of_bottom, .. }) = (right, bottom) else { panic!("{named:?}") };
    let wall = of_right.iter().find(|f| of_bottom.contains(f)).unwrap();
    let piece = Arc::new(TopoName::Split { parent: wall.clone(), by: mirror, ordinal: 1 });
    let old = right.renamed(&|n| (*n == **wall).then(|| piece.clone())).unwrap();
    for offset in ["0.5 mm", "1.5 mm"] {
        t.set(plane, "offset", e(offset));
        let plain = total_volume(&t.ok().context);
        let mut removed = |pick: TopoName| {
            t.add("chamfer", &[("entities", q(vec![Reference::Edge(pick)])), ("width", e("0.8 mm"))]);
            let chamfered = total_volume(&t.ok().context);
            t.ps.features.pop();
            (plain - chamfered) * 1e9
        };
        let (by_old, by_new) = (removed(old.clone()), removed(right.clone()));
        assert!(by_new > 10.0 && (by_old - by_new).abs() < 1e-6, "the plane at {offset}: {by_old}, {by_new}");
    }
    // Apart, the bosses leave three edges where the old pick's one was: none of them is surely the one picked.
    t.set(plane, "offset", e("9 mm"));
    let chamfer = t.add("chamfer", &[("entities", q(vec![Reference::Edge(old)])), ("width", e("0.8 mm"))]);
    let res = t.regen();
    assert_eq!(res.display.features.iter().find(|st| st.id == chamfer).unwrap().missing, 1);
}

/// What was made from the wall before it kept its name goes by the piece's in saved picks: a fillet's face (holes at the
/// centres of two rounded corners), its edges, a copy of the part. Each is found as the very same face or edge.
#[test]
fn a_pick_made_from_a_walls_old_name_is_still_found() {
    let mut t = T::new();
    t.block(-0.05, 0.0, 0.05, 0.02, "10 mm");
    let top = t.top_plane("10 mm");
    let s = t.sketch(Reference::FeaturePlane(top), rect(-0.001, 0.0, 0.005, 0.008));
    let r = t.regions(s)[0].clone();
    let boss = t.extrude(r, "3 mm", "ADD");
    let plane = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("0.5 mm"))]);
    let mirror = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(plane)])), ("fullFeaturePattern", b(true))]);
    let body = t.ok().context.bodies[0].clone();
    let corners = [0.05, -0.05].map(|x| edge_near(&body, DVec3::new(x, 0.0, 0.005)));
    let below = edge_near(&body, DVec3::new(0.03, 0.0, 0.0));
    let Reference::Edge(TopoName::Edge { faces, .. }) = &below else { panic!("{below:?}") };
    let fillet = t.add("fillet", &[("entities", q(corners.to_vec())), ("radius", e("5 mm"))]);
    let body = t.ok().context.bodies[0].clone();
    let front = body.shape.faces().iter().position(|f| f.centroid().is_ok_and(|c| c.y.abs() < 1e-9)).unwrap();
    let wall = body.faces[front].clone();
    assert!(faces.contains(&wall), "{faces:?}");
    let piece = Arc::new(TopoName::Split { parent: wall.clone(), by: mirror, ordinal: 1 });
    let old = |n: &TopoName| n.renamed_throughout(&|n| (*n == *wall).then(|| piece.clone()));

    let face_at = |x: f64, y: f64, z: f64| {
        let p = noshape_kernel::make_vertex(DVec3::new(x, y, z)).unwrap();
        let i = body.shape.faces().iter().position(|f| noshape_kernel::distance(&p, f).unwrap().distance < 1e-9).unwrap();
        (*body.faces[i]).clone()
    };
    let d = 0.005 * (1.0 - 0.5f64.sqrt());
    let at = [0.05 - d, -0.05 + d].map(|x| {
        let round = face_at(x, d, 0.005);
        assert_eq!(round.creator(), Some(fillet));
        let connector = t.add("mateConnector", &[("allowOwnerEntity", b(false)), ("originQuery", q(vec![Reference::Face(face_at(-0.03, 0.012, 0.01))])), ("entityInferenceType", en("CENTER")), ("secondaryOriginQuery", q(vec![Reference::Face(old(&round).unwrap())]))]);
        Reference::MateConnector { feature: connector, index: 0 }
    });
    t.add("hole", &[("locations", q(at.to_vec())), ("unitsSystem", en("METRIC")), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("4 mm"))]);
    let res = t.ok();
    let centres: Vec<DVec3> = res.context.connectors.iter().map(|c| c.origin).collect();
    for (c, x) in centres.iter().zip([0.045, -0.045]) {
        assert!(c.distance(DVec3::new(x, 0.005, 0.01)) < 1e-9, "{centres:?}");
    }
    // By hand: the block, the two bosses' 9 mm together, less two rounded corners and two holes.
    let volume = 20000.0 + 9.0 * 8.0 * 3.0 - 2.0 * (25.0 - 6.25 * PI) * 10.0 - 2.0 * 4.0 * PI * 10.0;
    assert_eq!((res.context.bodies.len(), res.context.bodies[0].faces.len()), (1, 14));
    assert!(near(total_volume(&res.context) * 1e9, volume, 1e-7), "{} for {volume}", total_volume(&res.context) * 1e9);

    t.add("linearPattern", &[("patternType", en("PART")), ("entities", q(vec![Reference::Body(body.id.clone())])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("200 mm")), ("instanceCount", e("2")), ("operationType", en("NEW"))]);
    let bodies = t.ok().context.bodies.clone();
    let mut compared = [0, 0];
    for b in bodies.iter() {
        for (k, (kind, names)) in [(LookupKind::Face, &b.faces), (LookupKind::Edge, &b.edges)].into_iter().enumerate() {
            for (n, old) in names.iter().filter_map(|n| old(n).map(|o| (n, o))) {
                assert_eq!(bodies.find_untracked(kind, &old), bodies.find_untracked(kind, n), "{n:?}");
                compared[k] += 1;
            }
        }
    }
    assert!(bodies.len() == 2 && compared[0] >= 6 && compared[1] >= 20, "{compared:?}");
}

/// A pattern of a boss and the chamfer of its top: each copy's boss chamfered as if alone, then added (live 2513:
/// c2-rings-loft's overlapping tips each keep their own chamfer faces).
#[test]
fn reapplied_chamfered_bosses_that_overlap_are_each_chamfered_alone() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.012, "2 mm");
    let pl = t.top_plane("2 mm");
    let cs = t.sketch(Reference::FeaturePlane(pl), rect(0.002, 0.001, 0.012, 0.011));
    let r = t.regions(cs)[0].clone();
    let boss = t.extrude(r, "10 mm", "ADD");
    let res = t.ok();
    let top = |x: f64, y: f64| edge_near(&res.context.bodies[0], DVec3::new(x, y, 0.012));
    let edges = vec![top(0.007, 0.001), top(0.012, 0.006), top(0.007, 0.011), top(0.002, 0.006)];
    let chamfer = t.add("chamfer", &[("entities", q(edges)), ("width", e("2 mm"))]);
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(boss), Reference::Feature(chamfer)])),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])),
            ("distance", e("8 mm")),
            ("instanceCount", e("2")),
            ("fullFeaturePattern", b(true)),
        ],
    );
    let res = t.ok();
    assert_eq!(res.context.bodies.len(), 1);
    // Plate 960 mm³; each chamfered boss 800 + ∫₀² (10 − 2t)² dt = 930.667 mm³, overlapping by 160 + ∫₀¹ (2 − 2t)(10 − 2t) dt
    // = 169.333 mm³.
    let v = total_volume(&res.context) * 1e9;
    assert!((v - (960.0 + 2.0 * (800.0 + 392.0 / 3.0) - (160.0 + 28.0 / 3.0))).abs() < 1e-3, "{v}");
}

#[test]
fn reapply_reevaluates_up_to_next_per_instance() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    // Roof: high over x < 50 mm, low over x > 50 mm.
    let p30 = t.top_plane("30 mm");
    let s1 = t.sketch(Reference::FeaturePlane(p30), rect(0.0, 0.0, 0.05, 0.02));
    let r1 = t.regions(s1)[0].clone();
    t.extrude(r1, "10 mm", "NEW");
    let p20 = t.top_plane("20 mm");
    let s2 = t.sketch(Reference::FeaturePlane(p20), rect(0.05, 0.0, 0.1, 0.02));
    let r2 = t.regions(s2)[0].clone();
    t.extrude(r2, "20 mm", "NEW");
    // Pillar from the block top up to the next part.
    let p10 = t.top_plane("10 mm");
    let cs = t.sketch(Reference::FeaturePlane(p10), circle(DVec2::new(0.03, 0.01), 0.003));
    let r = t.regions(cs)[0].clone();
    let pillar = t.add("extrude", &[("entities", q(vec![r])), ("endBound", en("UP_TO_NEXT")), ("operationType", en("NEW"))]);
    let fp = t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(pillar)])),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])),
            ("distance", e("40 mm")),
            ("instanceCount", e("2")),
            ("fullFeaturePattern", b(true)),
        ],
    );
    let res = t.ok();
    let area = PI * 0.003f64.powi(2);
    let pillars: Vec<f64> = res.context.bodies.iter().filter(|b| b.id.feature == pillar || b.id.feature == fp).map(|b| b.shape.volume().unwrap()).collect();
    assert_eq!(pillars.len(), 2);
    assert!(pillars.iter().any(|v| near(*v, area * 0.02, 1e-4)), "seed pillar 20 mm: {pillars:?}");
    assert!(pillars.iter().any(|v| near(*v, area * 0.01, 1e-4)), "instance pillar 10 mm: {pillars:?}");
    // Without Reapply the instance is a copy of the seed (20 mm).
    t.set(fp, "fullFeaturePattern", b(false));
    let res = t.ok();
    let pillars: Vec<f64> = res.context.bodies.iter().filter(|b| b.id.feature == pillar || b.id.feature == fp).map(|b| b.shape.volume().unwrap()).collect();
    assert!(pillars.iter().all(|v| near(*v, area * 0.02, 1e-4)), "{pillars:?}");
}

/// Up to next reaches a surface as well as a part (std's BoundingType: "the next solid body or surface body";
/// c2-surf-workshop-split's surface Extrude 1 up to its Boundary surface, ours "Parts or Surfaces must be present").
#[test]
fn up_to_next_reaches_a_surface() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let line = sk.add_line(DVec2::new(-0.05, 0.03), DVec2::new(0.05, 0.03)).0;
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let line = Reference::SketchEntity { sketch: s, entity: line };
    t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![line])), ("depth", e("100 mm")), ("symmetric", b(true))]);
    let cs = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.003));
    let r = t.regions(cs)[0].clone();
    let pillar = t.add("extrude", &[("entities", q(vec![r])), ("endBound", en("UP_TO_NEXT")), ("operationType", en("NEW"))]);
    let res = t.ok();
    let v: Vec<f64> = res.context.bodies.iter().filter(|b| b.id.feature == pillar).map(|b| b.shape.volume().unwrap()).collect();
    assert!(v.len() == 1 && near(v[0], PI * 0.003f64.powi(2) * 0.03, 1e-6), "{v:?}");
}

/// A surface Loft between two open curves in one plane builds the patch between them (live: c2-surf-intro-boundary's
/// source's Loft 3, the car's rear panel between two edges in y = 254 mm); closed profiles in one plane stay
/// "Could not determine loft direction.".
#[test]
fn surface_loft_between_coplanar_open_curves() {
    let mut t = T::new();
    let mut item = |x: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(x, 0.0), DVec2::new(x, 0.01)).0;
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::SketchEntity { sketch: s, entity: l }]));
        v
    };
    let (a, c) = (item(0.0), item(0.02));
    let loft = t.add("loft", &[("bodyType", en("SURFACE")), ("wireProfilesArray", ParamValue::Array(vec![a, c]))]);
    let res = t.ok();
    let area: f64 = res.context.bodies.iter().filter(|b| b.id.feature == loft).flat_map(|b| b.shape.faces()).map(|f| f.area().unwrap()).sum();
    assert!(near(area, 0.02 * 0.01, 1e-6), "{area}");
}

/// Live errors-1123 loft guides-empty: Guides on with a guide whose box is empty builds the loft, with an info; with no
/// guide yet (lf115-guides s14: Guides just ticked) it builds with none.
#[test]
fn a_loft_with_guides_on_and_none_picked_builds_with_an_info() {
    let mut t = T::new();
    let mut item = |x: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(x, 0.0), DVec2::new(x, 0.01)).0;
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::SketchEntity { sketch: s, entity: l }]));
        v
    };
    let (a, c) = (item(0.0), item(0.02));
    let none = t.add("loft", &[("bodyType", en("SURFACE")), ("wireProfilesArray", ParamValue::Array(vec![a.clone(), c.clone()])), ("addGuides", b(true))]);
    let mut guide = ParamValues::default();
    guide.set("guideEntities", q(vec![]));
    let loft = t.add("loft", &[("bodyType", en("SURFACE")), ("wireProfilesArray", ParamValue::Array(vec![a, c])), ("addGuides", b(true)), ("guidesArray", ParamValue::Array(vec![guide]))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|x| x.id == none).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Ok, None));
    let st = r.display.features.iter().find(|x| x.id == loft).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Info, Some("Some selections could not be used as guides, check that selections are not construction entities.")));
    assert!(r.context.bodies.iter().any(|b| b.id.feature == loft));
}

/// qa SURFACE-LOFT-GUIDE-FAILS (live workflow 12): a surface Loft between two lines (Top, y -20, and Front, z 20, both x
/// -10..50 mm) with a guide line on Right meeting each at x 0, mid-length: live builds the surface (here a flat strip,
/// 60 x 20 sqrt 2 mm).
#[test]
fn a_surface_loft_whose_guide_meets_its_profiles_mid_length() {
    let mut t = T::new();
    let mut line = |plane: DatumPlane, a: DVec2, b: DVec2| {
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(a, b).0;
        let s = t.sketch(Reference::Plane(plane), sk);
        Reference::SketchEntity { sketch: s, entity: l }
    };
    let p1 = line(DatumPlane::Top, DVec2::new(-0.01, -0.02), DVec2::new(0.05, -0.02));
    let p2 = line(DatumPlane::Front, DVec2::new(-0.01, 0.02), DVec2::new(0.05, 0.02));
    let g = line(DatumPlane::Right, DVec2::new(-0.02, 0.0), DVec2::new(0.0, 0.02));
    let item = |id: &str, r: Reference| {
        let mut v = ParamValues::default();
        v.set(id, q(vec![r]));
        v
    };
    let loft = t.add(
        "loft",
        &[
            ("bodyType", en("SURFACE")),
            ("wireProfilesArray", ParamValue::Array(vec![item("wireProfileEntities", p1), item("wireProfileEntities", p2)])),
            ("addGuides", ParamValue::Bool(true)),
            ("guidesArray", ParamValue::Array(vec![item("guideEntities", g)])),
        ],
    );
    let res = t.ok();
    let area: f64 = res.context.bodies.iter().filter(|b| b.id.feature == loft).flat_map(|b| b.shape.faces()).map(|f| f.area().unwrap()).sum();
    assert!(near(area, 0.06 * 0.02 * 2f64.sqrt(), 1e-6), "{} mm2", area * 1e6);
}

/// A surface Sweep cuts its path only at its profile's own plane (c2-surf-workshop-mutualtrim's Sweep 1: the profile's
/// sketch on Plane 1, the path cut where it crossed Top, 3476.71 mm2 of live's 8896.85).
#[test]
fn surface_sweep_keeps_the_path_past_the_top_plane() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let path = sk.add_line(DVec2::new(0.0, 0.01), DVec2::new(0.0, -0.03)).0;
    let ps = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let p10 = t.top_plane("10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let prof = sk.add_line(DVec2::new(-0.01, 0.0), DVec2::new(0.01, 0.0)).0;
    let ss = t.sketch(Reference::FeaturePlane(p10), sk);
    let sweep = t.add(
        "sweep",
        &[
            ("bodyType", en("SURFACE")),
            ("surfaceProfiles", q(vec![Reference::SketchEntity { sketch: ss, entity: prof }])),
            ("path", q(vec![Reference::SketchEntity { sketch: ps, entity: path }])),
        ],
    );
    let res = t.ok();
    let a: f64 = res.context.bodies.iter().filter(|b| b.id.feature == sweep).flat_map(|b| b.shape.faces()).map(|f| f.area().unwrap()).sum();
    assert!(near(a, 0.02 * 0.04, 1e-9), "{a}");
}

#[test]
fn reapply_respects_feature_list_order() {
    // Boss then a hole through the boss, selected in reverse order.
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.02, "10 mm");
    let pl = t.top_plane("10 mm");
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.01, 0.01), 0.004));
    let r = t.regions(cs)[0].clone();
    let boss = t.extrude(r, "5 mm", "ADD");
    let pl2 = t.top_plane("15 mm");
    let hs = t.sketch(Reference::FeaturePlane(pl2), circle(DVec2::new(0.01, 0.01), 0.002));
    let hr = t.regions(hs)[0].clone();
    let hole = t.extrude(hr, "5 mm", "REMOVE");
    t.set(hole, "oppositeDirection", b(true));
    feature_pattern(&mut t, vec![hole, boss], "2", true);
    let res = t.ok();
    let ring = PI * (0.004f64.powi(2) - 0.002f64.powi(2)) * 0.005;
    assert!(near(total_volume(&res.context), BLOCK_V + 2.0 * ring, 1e-4), "{}", total_volume(&res.context));
}

// ------------------------------------------------------------------ thin

fn thin_extrude(t: &mut T, wall: Vec<Reference>, params: &[(&str, ParamValue)]) -> FeatureId {
    let mut all: Vec<(&str, ParamValue)> = vec![("bodyType", en("THIN")), ("wallShape", q(wall)), ("depth", e("10 mm"))];
    all.extend(params.iter().cloned());
    t.add("extrude", &all)
}

#[test]
fn thin_extrude_closed_and_open_profiles() {
    // Closed rectangle region, wall outside.
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.04, 0.02));
    let r = t.regions(s)[0].clone();
    let x = thin_extrude(&mut t, vec![r], &[("thickness1", e("2 mm"))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), (0.044 * 0.024 - 0.04 * 0.02) * 0.01, 1e-6), "{}", total_volume(&res.context));
    // Flip wall: inside.
    t.set(x, "flipWall", b(true));
    let res = t.ok();
    assert!(near(total_volume(&res.context), (0.04 * 0.02 - 0.036 * 0.016) * 0.01, 1e-6), "{}", total_volume(&res.context));
    // Mid plane.
    t.set(x, "midplane", b(true));
    t.set(x, "thickness", e("2 mm"));
    let res = t.ok();
    assert!(near(total_volume(&res.context), (0.042 * 0.022 - 0.038 * 0.018) * 0.01, 1e-6), "{}", total_volume(&res.context));
    // Wall faces have distinct names.
    let names = &res.context.bodies[0].faces;
    let mut u = names.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), names.len());

    // Open line (live "psb (10-24 e)"): thickness 1 on the right of its
    // direction seen down the sketch normal, thickness 2 left.
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let l = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.04, 0.0));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    thin_extrude(&mut t, vec![Reference::SketchEntity { sketch: s, entity: l.0 }], &[("thickness1", e("2 mm")), ("thickness2", e("1 mm"))]);
    let res = t.ok();
    assert!(near(total_volume(&res.context), 0.04 * 0.003 * 0.01, 1e-6), "{}", total_volume(&res.context));
    let bb = res.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb.min.y + 0.002).abs() < 1e-7 && (bb.max.y - 0.001).abs() < 1e-7, "{bb:?}");

    // Open L polyline turning left: wall on the outside of the corner.
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (0.04, 0.0), (0.04, 0.03)].iter().map(|(x, y)| sk.add_point(DVec2::new(*x, *y))).collect();
    let l1 = sk.add_line_between(p[0], p[1]).unwrap();
    let l2 = sk.add_line_between(p[1], p[2]).unwrap();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    thin_extrude(&mut t, vec![Reference::SketchEntity { sketch: s, entity: l1.0 }, Reference::SketchEntity { sketch: s, entity: l2.0 }], &[("thickness1", e("2 mm"))]);
    let res = t.ok();
    let area = 0.042 * 0.002 + 0.002 * 0.03;
    assert!(near(total_volume(&res.context), area * 0.01, 1e-6), "{}", total_volume(&res.context));
}

/// A Thin wall that is one sketch circle edge: OCCT's 2D wire offset
/// (BRepOffsetAPI_MakeOffset) segfaulted on it, so the circle is offset
/// directly. Outward, inward (Flip wall), both sides, and too thick inward
/// (an error, not a crash).
#[test]
fn thin_wall_of_a_lone_circle_edge() {
    let run = |params: &[(&str, ParamValue)]| {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let c = sk.add_circle(DVec2::ZERO, 0.01);
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        thin_extrude(&mut t, vec![Reference::SketchEntity { sketch: s, entity: c.0 }], params);
        let res = t.regen();
        let st = res.display.features.last().unwrap().clone();
        (st.status, total_volume(&res.context))
    };
    let ring = |r1: f64, r2: f64| PI * (r2 * r2 - r1 * r1) * 0.01;
    let (st, v) = run(&[("thickness1", e("2 mm"))]);
    assert!(st == FeatureStatus::Ok && near(v, ring(0.01, 0.012), 1e-7), "{st:?} {v}");
    let (st, v) = run(&[("thickness1", e("2 mm")), ("flipWall", b(true))]);
    assert!(st == FeatureStatus::Ok && near(v, ring(0.008, 0.01), 1e-7), "{st:?} {v}");
    let (st, v) = run(&[("midplane", b(true)), ("thickness", e("4 mm"))]);
    assert!(st == FeatureStatus::Ok && near(v, ring(0.008, 0.012), 1e-7), "{st:?} {v}");
    let (st, _) = run(&[("thickness1", e("15 mm")), ("flipWall", b(true))]);
    assert_eq!(st, FeatureStatus::Error);
}

#[test]
fn thin_revolve_sweep_and_loft() {
    // Revolve: a line at x = 10 mm on the Front plane, full turn about Z.
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let l = sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.01, 0.02));
    let s = t.sketch(Reference::Plane(DatumPlane::Front), sk);
    let rv = t.add(
        "revolve",
        &[("bodyType", en("THIN")), ("wallShape", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("thickness1", e("2 mm"))],
    );
    let res = t.ok();
    let v = total_volume(&res.context);
    let inner = PI * (0.01f64.powi(2) - 0.008f64.powi(2)) * 0.02;
    let outer = PI * (0.012f64.powi(2) - 0.01f64.powi(2)) * 0.02;
    assert!(near(v, inner, 1e-4) || near(v, outer, 1e-4), "{v}");
    t.set(rv, "flipWall", b(true));
    let v2 = total_volume(&t.ok().context);
    assert!(near(v + v2, inner + outer, 1e-4), "{v} + {v2}");

    // Sweep: a circle wall along a line.
    let mut t = T::new();
    let prof = t.sketch(Reference::Plane(DatumPlane::Front), circle(DVec2::ZERO, 0.005));
    let mut path = noshape_sketch::Sketch::new();
    let pl = path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.1));
    let path_id = t.sketch(Reference::Plane(DatumPlane::Top), path);
    let r = t.regions(prof)[0].clone();
    t.add("sweep", &[("bodyType", en("THIN")), ("wallShape", q(vec![r])), ("thickness1", e("1 mm")), ("path", q(vec![Reference::SketchEntity { sketch: path_id, entity: pl.0 }]))]);
    let res = t.ok();
    // (Swept against its plane's normal the wall goes inside, as a circle's: live q-thin-wall-side-1119, sw405-thin-tips.)
    let v = total_volume(&res.context);
    assert!(near(v, PI * (0.005f64.powi(2) - 0.004f64.powi(2)) * 0.1, 2e-3), "{v}");

    // Loft: two circles 30 mm apart, thickened.
    let mut t = T::new();
    let c1 = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::ZERO, 0.01));
    let p30 = t.top_plane("30 mm");
    let c2 = t.sketch(Reference::FeaturePlane(p30), circle(DVec2::ZERO, 0.01));
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(c1), item(c2)])), ("thickness1", e("1 mm"))]);
    let res = t.ok();
    let v = total_volume(&res.context);
    let a = PI * (0.011f64.powi(2) - 0.01f64.powi(2)) * 0.03;
    let b2 = PI * (0.01f64.powi(2) - 0.009f64.powi(2)) * 0.03;
    assert!(near(v, a, 2e-3) || near(v, b2, 2e-3), "{v}");
}

/// Live 1668 (i): a thin loft between two 4 × 4 squares 20 mm apart is the
/// wall between each square and its offset (sharp corners), outwards by
/// default: ((4 + 2t)² − 16) · 20 mm³, 10 faces; flipped, inwards. Thickening
/// the lofted tube had creased its corners (16 faces, 1137 mm³ at 5 mm).
#[test]
fn thin_loft_of_squares_walls_them_as_live() {
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    for (t1, flip, mm3) in [("5 mm", false, 3600.0), ("30 mm", false, 81600.0), ("1 mm", true, 240.0)] {
        let mut t = T::new();
        let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.004, 0.004));
        let p20 = t.top_plane("20 mm");
        let b2 = t.sketch(Reference::FeaturePlane(p20), rect(0.0, 0.0, 0.004, 0.004));
        t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2)])), ("thickness1", e(t1)), ("flipWall", b(flip))]);
        let res = t.ok();
        let body = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let v = total_volume(&res.context) * 1e9;
        assert!((v - mm3).abs() < 1e-6 && body.shape.faces().len() == 10, "{t1} flip {flip}: {v} mm³, {} faces", body.shape.faces().len());
    }
}

/// Live c2-opt-loft-periodic-trim-thin's Loft 2: a thin loft from a 30 × 30 square to a 20 × 20 one 40 mm up, 2 mm
/// outward with Trim ends, walls each side 2 mm off along its normal: 8712.2577 mm³, 10 faces, 24 line edges (the
/// squares offset 2 mm in their planes had 8640 mm³ and curved corner edges).
#[test]
fn thin_loft_of_a_tapered_square_offsets_its_sides_as_live() {
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    let mut t = T::new();
    let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.015, -0.015, 0.015, 0.015));
    let p40 = t.top_plane("40 mm");
    let b2 = t.sketch(Reference::FeaturePlane(p40), rect(-0.01, -0.01, 0.01, 0.01));
    t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2)])), ("thickness1", e("2 mm")), ("trimEnds", b(true))]);
    let res = t.ok();
    let body = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
    let v = total_volume(&res.context) * 1e9;
    let lines = body.shape.edges().iter().filter(|e| matches!(e.edge_info().map(|i| i.curve), Ok(noshape_kernel::Curve::Line { .. }))).count();
    assert!((v - 8712.257748298569).abs() < 1e-3, "{v} mm³");
    assert_eq!((body.shape.faces().len(), body.shape.edges().len(), lines), (10, 24, 24));
    // Without Trim ends (c2-opt-loft-periodic-trim-thin's Loft 4, 20 to 10 mm): the flat sides offset along their
    // normals, each end a cap ruled from the profile's edge to its offset, the top past its plane: live 16/32/16.
    let mut t = T::new();
    let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
    let p40 = t.top_plane("40 mm");
    let b2 = t.sketch(Reference::FeaturePlane(p40), rect(-0.005, -0.005, 0.005, 0.005));
    t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2)])), ("thickness1", e("2 mm")), ("trimEnds", b(false))]);
    let res = t.ok();
    let body = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
    let v = total_volume(&res.context) * 1e9;
    let bb = body.shape.bounding_box(true).unwrap();
    assert!((v - 5477.354649).abs() < 1e-3, "{v} mm³");
    let planes = body.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_)))).count();
    let lines = body.shape.edges().iter().filter(|e| matches!(e.edge_info().map(|i| i.curve), Ok(noshape_kernel::Curve::Line { .. }))).count();
    assert_eq!((body.shape.faces().len(), body.shape.edges().len(), body.shape.vertices().len(), planes, lines), (16, 32, 16, 16, 32));
    assert!((bb.max.z - 0.040248069).abs() < 1e-8 && (bb.max.x - 0.011984556).abs() < 1e-8 && bb.min.z.abs() < 1e-9, "{bb:?}");
}

/// Live (behaviours "skasm (2026-10-31, P2 feature-sweep Loft 8)" (a)): a thin loft from a 20 x 20 square to a
/// Ø16 circle 20 mm up, 1 mm outward with Trim ends: the lofted surface offset along its normals, mitred where its
/// faces crease, cut by the profiles' planes: 1370.1046656 mm³ (evVolume HIGH), 10 faces, z 0 … 20, x and y to
/// ±11.028116. The profiles' in-plane offsets lofted gave 1372.21. Ours continues the faces past the creases as their
/// own profile curves continue (Parasolid's continuation differs a little): 0.021 mm³ under.
#[test]
fn thin_loft_square_to_circle_is_the_offset_surface_as_live() {
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    // (Trim ends, live volume and our band, faces, top, x / y extent): (a) cut by the profile planes; (b) ruled
    // end caps, the top past its plane, the faces continued past the creases along the profiles' end tangents as live
    // (1368.568: outer faces 359.7105 against live's 359.707 each, caps 20.9738 / 13.3413 against 20.9704 / 13.3412).
    // (c) Thickness 2 = 0.5 (no Trim ends): the inside moved in along the normals as well, below z 0. Its faces are
    // live's (inner 307.0511 / 307.0509, caps 30.7265 / 30.7258, outer as (b)); the volume 2000.006 is 0.24 under
    // live's evVolume HIGH, which itself moves 0.73 between its accuracies there (default 2000.978).
    for (trim, t2, want, band, faces, bottom, top, xy) in [
        (true, "0 mm", 1370.1046656, 0.03, 10, 0.0, 0.02, 0.011028116),
        (false, "0 mm", 1368.5713598, 0.01, 16, 0.0, 0.020293574, 0.010994825),
        (false, "0.5 mm", 2000.2502190, 0.3, 16, -0.000101113, 0.020293574, 0.010994825),
    ] {
        let mut t = T::new();
        let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
        let p20 = t.top_plane("20 mm");
        let b2 = t.sketch(Reference::FeaturePlane(p20), circle(DVec2::ZERO, 0.008));
        t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2)])), ("thickness1", e("1 mm")), ("thickness2", e(t2)), ("trimEnds", ParamValue::Bool(trim))]);
        let res = t.ok();
        let body = res.context.bodies.iter().find(|b| b.kind == BodyKind::Solid).unwrap();
        let v = total_volume(&res.context) * 1e9;
        let bb = body.shape.bounding_box(true).unwrap();
        assert!((v - want).abs() < band, "trim {trim}: {v} mm³");
        assert_eq!(body.shape.faces().len(), faces, "trim {trim}");
        assert!((bb.min.z - bottom).abs() < 2e-6 && (bb.max.z - top).abs() < 2e-6, "trim {trim}: {bb:?}");
        assert!((bb.max.x - xy).abs() < 2e-6 && (bb.max.y - xy).abs() < 2e-6, "trim {trim}: {bb:?}");
    }
}

/// Live 1728: the thin loft's wall flipped inside (Flip wall). Trim ends can't trim it ("Failed to trim result body…");
/// without, the loft's faces are its outside and the caps run from them to the inner offset: (b) square → Ø16
/// 1228.1703 mm³, z −0.192548 … 20, (d) square → Ø16 → square 2334.8631, z −0.282954 … 40.282954; 16 faces, the box the
/// profiles' ±10.
#[test]
fn thin_loft_flipped_inside_is_the_inner_offset_as_live() {
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    for (three, trim, want, lo, hi) in [(false, true, None, 0.0, 0.0), (false, false, Some(1228.1703084), -0.000192548, 0.02), (true, false, Some(2334.8631279), -0.000282954, 0.040282954)] {
        let mut t = T::new();
        let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
        let p20 = t.top_plane("20 mm");
        let b2 = t.sketch(Reference::FeaturePlane(p20), circle(DVec2::ZERO, 0.008));
        let mut profiles = vec![item(a), item(b2)];
        if three {
            let p40 = t.top_plane("40 mm");
            profiles.push(item(t.sketch(Reference::FeaturePlane(p40), rect(-0.01, -0.01, 0.01, 0.01))));
        }
        let loft = t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(profiles)), ("thickness1", e("1 mm")), ("flipWall", ParamValue::Bool(true)), ("trimEnds", ParamValue::Bool(trim))]);
        let res = t.regen();
        let st = res.display.features.iter().find(|f| f.id == loft).unwrap();
        let Some(want) = want else {
            assert_eq!(st.message.as_deref(), Some("Failed to trim result body, try deselecting \"Trim ends\" option."), "{:?}", st.status);
            continue;
        };
        assert_eq!(st.status, FeatureStatus::Ok, "three {three}: {:?}", st.message);
        let body = res.context.bodies.iter().find(|b| b.kind == BodyKind::Solid).unwrap();
        let v = total_volume(&res.context) * 1e9;
        let bb = body.shape.bounding_box(true).unwrap();
        // NOSHAPE_FACES=1: each face's kind and area (mm²), against live 1728's per-face areas.
        if std::env::var_os("NOSHAPE_FACES").is_some() {
            let precise = noshape_kernel::mass_properties(&body.shape).map(|m| m.mass * 1e9);
            let bound = noshape_kernel::mass_property_bounds(&body.shape, noshape_kernel::PropsKind::Volume).map(|m| m.mass * 1e9);
            eprintln!("three {three}: {v:.7} mm³, precise {precise:?}, bound {bound:?}");
            for f in body.shape.faces() {
                eprintln!("  {:.7} {}", f.area().unwrap_or(0.0) * 1e6, format!("{:?}", f.face_surface()).chars().take(40).collect::<String>());
            }
        }
        assert!((v - want).abs() < 0.4, "three {three}: {v} mm³");
        assert_eq!(body.shape.faces().len(), 16, "three {three}");
        assert!((bb.min.z - lo).abs() < 2e-6 && (bb.max.z - hi).abs() < 2e-6, "three {three}: {bb:?}");
        assert!((bb.max.x - 0.01).abs() < 2e-6 && (bb.max.y - 0.01).abs() < 2e-6, "three {three}: {bb:?}");
        // The outside is the loft's: its square's and circle's edges lines and arcs, its corners lines (live's Loft
        // thin flip wall of c2-cov2-transform-curvepattern-split-moveface-draft-loft: 4 circle, 8 line, 20 other).
        if !three {
            let curves: Vec<_> = body.shape.edges().iter().filter_map(|e| e.edge_curve().ok()).collect();
            let lines = curves.iter().filter(|c| matches!(c, noshape_kernel::Curve::Line { .. })).count();
            let circles = curves.iter().filter(|c| matches!(c, noshape_kernel::Curve::Circle { .. })).count();
            assert_eq!((lines, circles), (8, 4));
        }
    }
}

/// Live (d): a thin loft square 20 → Ø16 → square 20 (z 0 / 20 / 40), 1 mm, Trim ends off: the lofted surface
/// (cubic along the loft) offset along its normals, mitred, with ruled end caps: 2584.5331 mm³, 16 faces (the profiles'
/// offsets lofted were 2592.06).
#[test]
fn thin_loft_through_three_profiles_is_the_offset_surface_as_live() {
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    let mut t = T::new();
    let a = t.sketch(Reference::Plane(DatumPlane::Top), rect(-0.01, -0.01, 0.01, 0.01));
    let p20 = t.top_plane("20 mm");
    let b2 = t.sketch(Reference::FeaturePlane(p20), circle(DVec2::ZERO, 0.008));
    let p40 = t.top_plane("40 mm");
    let c3 = t.sketch(Reference::FeaturePlane(p40), rect(-0.01, -0.01, 0.01, 0.01));
    t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2), item(c3)])), ("thickness1", e("1 mm")), ("trimEnds", ParamValue::Bool(false))]);
    let res = t.ok();
    let body = res.context.bodies.iter().find(|b| b.kind == BodyKind::Solid).unwrap();
    let v = total_volume(&res.context) * 1e9;
    let bb = body.shape.bounding_box(true).unwrap();
    eprintln!("(d): {v} mm³, {} faces, {bb:?}", body.shape.faces().len());
    assert!((v - 2584.5331344).abs() < 0.4, "{v} mm³");
    assert_eq!(body.shape.faces().len(), 16);
    assert!((bb.max.x - 0.010988936).abs() < 2e-6 && (bb.max.y - 0.010988936).abs() < 2e-6, "{bb:?}");
}

/// A thin loft between two open L-shaped chains (10 + 10 mm legs, 20 mm
/// apart, 1 mm) is the wall of each chain offset in its plane, lofted: 380
/// mm³ on the L's inside (the mitred corner overlaps), 420 outside, 8 faces;
/// thickening the creased sheet gave 343 / 330. Live 1677: Flip wall off
/// grows to the right of the drawing direction, the L's outside (420; 5 mm:
/// 2500 / 1500).
#[test]
fn thin_loft_of_open_l_chains_walls_them() {
    let l_chain = || {
        let mut sk = noshape_sketch::Sketch::new();
        let (a, b, c) = (sk.add_point(DVec2::new(0.0, 0.0)), sk.add_point(DVec2::new(0.01, 0.0)), sk.add_point(DVec2::new(0.01, 0.01)));
        sk.add_line_between(a, b).unwrap();
        sk.add_line_between(b, c).unwrap();
        sk
    };
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    for (t1, flip, mm3) in [("1 mm", false, 420.0), ("1 mm", true, 380.0), ("5 mm", false, 2500.0), ("5 mm", true, 1500.0)] {
        let mut t = T::new();
        let a = t.sketch(Reference::Plane(DatumPlane::Top), l_chain());
        let p20 = t.top_plane("20 mm");
        let b2 = t.sketch(Reference::FeaturePlane(p20), l_chain());
        t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(vec![item(a), item(b2)])), ("thickness1", e(t1)), ("flipWall", b(flip))]);
        let res = t.ok();
        let body = res.context.bodies.iter().find(|b| b.kind == BodyKind::Solid).unwrap();
        let v = total_volume(&res.context) * 1e9;
        assert!((v - mm3).abs() < 1e-6 && body.shape.faces().len() == 8, "{t1} flip {flip}: {v} mm³, {} faces", body.shape.faces().len());
    }
}

/// Live (behaviours "skasm (2026-10-31, P2 feature-sweep Loft 8)"): a thin
/// loft's Trim ends fails ("Failed to trim result body, try deselecting
/// "Trim ends" option.") with a wall on both sides of a square → Ø16 loft (c) or
/// through three profiles (d); without Trim ends both build. (Between two circles
/// a two-sided wall trims: live lf115-thin-two, ops e2e.)
#[test]
fn thin_loft_trim_ends_refuses_two_sided_walls_and_three_profiles() {
    let failed = |t: &mut T| {
        let res = t.regen();
        res.display.features.last().and_then(|f| f.message.clone())
    };
    let item = |s: FeatureId| {
        let mut v = ParamValues::default();
        v.set("wireProfileEntities", q(vec![Reference::Sketch(s)]));
        v
    };
    for (three, t2) in [(false, "0.5 mm"), (true, "0 mm")] {
        let mut t = T::new();
        let base = if three { circle(DVec2::ZERO, 0.01) } else { rect(-0.01, -0.01, 0.01, 0.01) };
        let mut profiles = vec![t.sketch(Reference::Plane(DatumPlane::Top), base)];
        let p30 = t.top_plane("30 mm");
        profiles.push(t.sketch(Reference::FeaturePlane(p30), circle(DVec2::ZERO, 0.008)));
        if three {
            let p60 = t.top_plane("60 mm");
            profiles.push(t.sketch(Reference::FeaturePlane(p60), circle(DVec2::ZERO, 0.01)));
        }
        let l = t.add("loft", &[("bodyType", en("THIN")), ("wireProfilesArray", ParamValue::Array(profiles.iter().map(|s| item(*s)).collect())), ("thickness1", e("1 mm")), ("thickness2", e(t2))]);
        assert_eq!(failed(&mut t).as_deref(), Some("Failed to trim result body, try deselecting \"Trim ends\" option."), "three {three}");
        t.set(l, "trimEnds", b(false));
        assert!(failed(&mut t).is_none(), "three {three}: without Trim ends it builds");
    }
}

// ------------------------------------------------------------------ end types

#[test]
fn extrude_second_direction_up_to_next() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let p50 = t.top_plane("50 mm");
    let s = t.sketch(Reference::FeaturePlane(p50), rect(0.005, 0.005, 0.015, 0.015));
    let r = t.regions(s)[0].clone();
    // A point at z = 70 mm for the up-to-vertex case below.
    let mut sk = noshape_sketch::Sketch::new();
    let pt = sk.add_point(DVec2::new(0.0, 0.0));
    let p70 = t.top_plane("70 mm");
    let ps = t.sketch(Reference::FeaturePlane(p70), sk);
    let x = t.extrude(r, "10 mm", "NEW");
    t.set(x, "hasSecondDirection", b(true));
    t.set(x, "secondDirectionBound", en("UP_TO_NEXT"));
    let res = t.ok();
    let nb = res.context.bodies.iter().find(|b| b.id.feature == x).unwrap();
    assert!(near(nb.shape.volume().unwrap(), 1e-4 * 0.05, 1e-6), "{}", nb.shape.volume().unwrap());
    let bb = nb.shape.bounding_box(true).unwrap();
    assert!((bb.min.z - 0.01).abs() < 1e-7 && (bb.max.z - 0.06).abs() < 1e-7, "{bb:?}");
    // Coplanar side faces of both halves are unified: a plain box (6 faces).
    assert_eq!(nb.faces.len(), 6);
    // First direction up to a vertex, second blind.
    t.set(x, "endBound", en("UP_TO_VERTEX"));
    t.set(x, "endBoundEntityVertex", q(vec![Reference::SketchEntity { sketch: ps, entity: pt.0 }]));
    t.set(x, "secondDirectionBound", en("BLIND"));
    t.set(x, "secondDirectionDepth", e("5 mm"));
    let res = t.ok();
    let nb = res.context.bodies.iter().find(|b| b.id.feature == x).unwrap();
    assert!(near(nb.shape.volume().unwrap(), 1e-4 * 0.025, 1e-6), "{}", nb.shape.volume().unwrap());
}

/// Up to next before a row of parts stops at the nearest part's face, and through a part's hole goes on to the next
/// (op_prism_until splits by the nearest faces first, more while the piece reaches the end or a face left out).
#[test]
fn extrude_up_to_next_before_a_row_of_parts() {
    let reach = |hole: bool| {
        let mut t = T::new();
        for k in 0..5 {
            let p = t.top_plane(&format!("{} mm", 10 + 20 * k));
            let s = t.sketch(Reference::FeaturePlane(p), rect(0.0, 0.0, 0.02, 0.02));
            let r = t.regions(s)[0].clone();
            t.extrude(r, "10 mm", "NEW");
        }
        if hole {
            // A 12 mm hole through the first part.
            let p = t.top_plane("10 mm");
            let s = t.sketch(Reference::FeaturePlane(p), rect(0.004, 0.004, 0.016, 0.016));
            let r = t.regions(s)[0].clone();
            t.extrude(r, "10 mm", "REMOVE");
        }
        let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.005, 0.005, 0.015, 0.015));
        let r = t.regions(s)[0].clone();
        let x = t.extrude(r, "10 mm", "NEW");
        t.set(x, "endBound", en("UP_TO_NEXT"));
        let res = t.ok();
        let nb = res.context.bodies.iter().find(|b| b.id.feature == x).unwrap();
        let bb = nb.shape.bounding_box(true).unwrap();
        (bb.min.z, bb.max.z, nb.shape.volume().unwrap(), nb.faces.len())
    };
    let (lo, hi, v, f) = reach(false);
    assert!(lo.abs() < 1e-7 && (hi - 0.01).abs() < 1e-7 && near(v, 1e-4 * 0.01, 1e-6) && f == 6, "{lo} {hi} {v} {f}");
    // The 10 mm square passes the hole and stops at the second part.
    let (lo, hi, v, f) = reach(true);
    assert!(lo.abs() < 1e-7 && (hi - 0.03).abs() < 1e-7 && near(v, 1e-4 * 0.03, 1e-6) && f == 6, "{lo} {hi} {v} {f}");
}

/// std extrude: both flips are against the sketch normal, so a flipped
/// first direction with a flipped second one extrudes the slab between the
/// two depths on one side (live: cf-sheet-metal-model-plus Extrude 1).
#[test]
fn extrude_second_direction_flip_is_against_the_normal() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.005, 0.005, 0.015, 0.015));
    let r = t.regions(s)[0].clone();
    let x = t.extrude(r, "50 mm", "NEW");
    t.set(x, "oppositeDirection", b(true));
    t.set(x, "hasSecondDirection", b(true));
    t.set(x, "secondDirectionDepth", e("25 mm"));
    t.set(x, "secondDirectionOppositeDirection", b(true));
    let z = |t: &mut T| {
        let res = t.ok();
        let nb = res.context.bodies.iter().find(|b| b.id.feature == x).unwrap();
        let bb = nb.shape.bounding_box(true).unwrap();
        (bb.min.z, bb.max.z, nb.shape.volume().unwrap())
    };
    let (lo, hi, v) = z(&mut t);
    assert!((lo + 0.05).abs() < 1e-7 && (hi + 0.025).abs() < 1e-7 && near(v, 1e-4 * 0.025, 1e-6), "{lo} {hi} {v}");
    t.set(x, "secondDirectionOppositeDirection", b(false));
    let (lo, hi, v) = z(&mut t);
    assert!((lo + 0.05).abs() < 1e-7 && (hi - 0.025).abs() < 1e-7 && near(v, 1e-4 * 0.075, 1e-6), "{lo} {hi} {v}");
}

/// Live errors-1123 revolve angle0: Full revolve off, Blind, 0° builds the full 360° ring, no error.
#[test]
fn a_blind_revolve_of_0_degrees_is_a_full_ring() {
    let mut t = T::new();
    let s = t.sketch(Reference::Plane(DatumPlane::Front), rect(0.01, 0.0, 0.02, 0.01));
    let r = t.regions(s)[0].clone();
    t.add("revolve", &[("entities", q(vec![r])), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("fullRevolve", b(false)), ("angle", e("0 deg"))]);
    let ring = PI * (0.02f64.powi(2) - 0.01f64.powi(2)) * 0.01;
    let v = total_volume(&t.ok().context);
    assert!(near(v, ring, 1e-6), "{v}");
}

#[test]
fn revolve_up_to_vertex_face_and_next() {
    let quarter = 0.25 * PI * (0.02f64.powi(2) - 0.01f64.powi(2)) * 0.01;
    let setup = |t: &mut T| -> FeatureId {
        let s = t.sketch(Reference::Plane(DatumPlane::Front), rect(0.01, 0.0, 0.02, 0.01));
        let r = t.regions(s)[0].clone();
        t.add("revolve", &[("entities", q(vec![r])), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("fullRevolve", b(false))])
    };
    // Up to vertex at +Y (90 degrees).
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.0, 0.015));
    let ps = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let rv = setup(&mut t);
    t.set(rv, "endBound", en("UP_TO_VERTEX"));
    t.set(rv, "endBoundEntityVertex", q(vec![Reference::SketchEntity { sketch: ps, entity: p.0 }]));
    let res = t.ok();
    assert!(near(total_volume(&res.context), quarter, 1e-6), "{}", total_volume(&res.context));
    // With a 30 degree offset: past the vertex (live c2-opt-revolve-thin-up-to: up to Right + 10 deg, 100 deg).
    t.set(rv, "endBoundHasOffset", b(true));
    t.set(rv, "endBoundOffset", e("30 deg"));
    let res = t.ok();
    assert!(near(total_volume(&res.context), quarter * 120.0 / 90.0, 1e-6), "{}", total_volume(&res.context));

    // Up to the Right plane (first hit at 90 degrees).
    let mut t = T::new();
    let rv = setup(&mut t);
    t.set(rv, "endBound", en("UP_TO_SURFACE"));
    t.set(rv, "endBoundEntityFace", q(vec![Reference::Plane(DatumPlane::Right)]));
    let res = t.ok();
    assert!(near(total_volume(&res.context), quarter, 1e-5), "{}", total_volume(&res.context));
    let names = &res.context.bodies[0].faces;
    assert!(names.iter().any(|n| format!("{n:?}").contains("CapEnd")), "{names:?}");

    // Up to next: a wall block at -X stops the revolve at 180 degrees... and
    // a blind second end position at 45 degrees, the start of the sweep
    // (std revolve.fs, live oracle_p1 R4).
    let mut t = T::new();
    t.block(-0.03, -0.001, -0.005, 0.001, "20 mm");
    let rv = setup(&mut t);
    t.set(rv, "endBound", en("UP_TO_NEXT"));
    t.set(rv, "hasStartBound", b(true));
    t.set(rv, "startBound", en("BLIND"));
    t.set(rv, "angleBack", e("45 deg"));
    let res = t.ok();
    let rbody = res.context.bodies.iter().find(|b| b.id.feature == rv).unwrap();
    let v = rbody.shape.volume().unwrap();
    // 45 .. ~(180 - asin(1/r)) degrees.
    let full = PI * (0.02f64.powi(2) - 0.01f64.powi(2)) * 0.01;
    assert!(v > full * (170.0 - 45.0) / 360.0 && v < full * (180.0 - 45.0) / 360.0, "{v} vs {full}");

    // A start up to the Right plane with a 15 degree offset, the end blind at 45: met turning the revolve's own way
    // (90 degrees), the revolve runs from 105 round to 405 (live c2-opt-revolve-start-bound Revolve 2: 300 degrees).
    let mut t = T::new();
    let rv = setup(&mut t);
    t.set(rv, "angle", e("45 deg"));
    t.set(rv, "hasStartBound", b(true));
    t.set(rv, "startBound", en("UP_TO_SURFACE"));
    t.set(rv, "startBoundEntityFace", q(vec![Reference::Plane(DatumPlane::Right)]));
    t.set(rv, "startBoundHasOffset", b(true));
    t.set(rv, "startBoundOffset", e("15 deg"));
    let res = t.ok();
    assert!(near(total_volume(&res.context), quarter * 4.0 * 300.0 / 360.0, 1e-5), "{}", total_volume(&res.context));
}

// ------------------------------------------------------------------ query variables

#[test]
fn query_variables_feed_query_parameters() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let edge = edge_near(&res.context.bodies[0], DVec3::new(0.02, 0.01, 0.01));
    t.add("queryVariable", &[("name", ParamValue::Text("rim".into())), ("selectionQuery", q(vec![edge]))]);
    t.add("fillet", &[("entities", q(vec![Reference::QueryVariable("rim".into())])), ("radius", e("2 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.bodies[0].faces.len(), 7);
    assert_eq!(res.context.query_variables.get("rim").map(|v| v.len()), Some(1));
    // Created by: every edge of the extrude, chamfered through the variable.
    let mut t = T::new();
    let (_, x2) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    t.add("queryVariable", &[("name", ParamValue::Text("#all".into())), ("selectionType", en("CREATED_BY")), ("createdByFeatures", q(vec![Reference::Feature(x2)])), ("entityType", en("EDGE"))]);
    t.add("chamfer", &[("entities", q(vec![Reference::QueryVariable("all".into())])), ("width", e("1 mm"))]);
    let res = t.ok();
    assert_eq!(res.context.query_variables.get("all").map(|v| v.len()), Some(12));
    assert_eq!(res.context.bodies[0].faces.len(), 26);
    let _ = x;
    // Unknown variables read as an empty selection.
    let mut t = T::new();
    t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    t.add("fillet", &[("entities", q(vec![Reference::QueryVariable("missing".into())])), ("radius", e("2 mm"))]);
    let res = t.regen();
    assert_eq!(res.display.features[2].status, FeatureStatus::Error);
}

/// std queryVariable.fs selection types beyond Selection / Created by: Edge
/// convexity on a block (12 convex edges), Tangent connected faces, and an
/// additional query (std's "addQ" fields) subtracting the top face's edges.
#[test]
fn query_variable_selection_types_as_std() {
    let mut t = T::new();
    let (_, _x) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let res = t.ok();
    let body = Reference::Body(res.context.bodies[0].id.clone());
    let top = res.context.bodies[0].faces.iter().map(|n| Reference::Face((**n).clone())).find(|f| {
        let fs = res.context.bodies[0].shape.faces();
        let i = res.context.bodies[0].faces.iter().position(|n| Reference::Face((**n).clone()) == *f).unwrap();
        fs[i].centroid().is_ok_and(|c| (c.z - 0.01).abs() < 1e-9)
    }).unwrap();
    t.add("queryVariable", &[("name", ParamValue::Text("convex".into())), ("selectionType", en("EDGE_CONVEXITY")), ("seedBodies", q(vec![body.clone()])), ("edgeConvexityType", en("CONVEX"))]);
    t.add("queryVariable", &[("name", ParamValue::Text("tangent".into())), ("selectionType", en("TANGENT_CONNECTED")), ("seedType", en("FACE")), ("seedFaces", q(vec![top.clone()]))]);
    let mut item = ParamValues::default();
    item.set("booleanOperation", en("SUBTRACTION"));
    item.set("addQselectionType", en("LOOP_CHAIN_CONNECTED"));
    item.set("addQseedEdgesOrFaces", q(vec![top]));
    t.add("queryVariable", &[
        ("name", ParamValue::Text("sides".into())),
        ("selectionType", en("EDGE_CONVEXITY")),
        ("seedBodies", q(vec![body])),
        ("edgeConvexityType", en("CONVEX")),
        ("addAdditionalQueries", b(true)),
        ("additionalQueries", ParamValue::Array(vec![item])),
    ]);
    let res = t.ok();
    let n = |k: &str| res.context.query_variables.get(k).map(|v| v.len());
    assert_eq!(n("convex"), Some(12));
    assert_eq!(n("tangent"), Some(1), "a block's top face has no tangent neighbours");
    assert_eq!(n("sides"), Some(8), "12 convex edges less the top face's loop of 4");
}

// ------------------------------------------------------------------ hole table edit logic

/// Live errors-1123 ho-huge: a Ø60 hole through all of a 40 x 30 x 10 block errors "The hole destroyed one or more
/// parts." and the block stays.
#[test]
fn a_hole_that_takes_the_whole_part_errors_and_keeps_it() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let pl = t.top_plane("10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.02, 0.015));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("60 mm"))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|x| x.id == h).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("The hole destroyed one or more parts.")));
    assert!(near(total_volume(&r.context), 0.04 * 0.03 * 0.01, 1e-9), "the block stays");
    // Its Ø60 hole body drawn dark red round the block.
    let m = st.error_mesh.as_ref().expect("the hole body");
    let (lo, hi) = m.positions.iter().map(|p| p[0] as f64).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    assert!((lo + 0.01).abs() < 1e-4 && (hi - 0.05).abs() < 1e-4, "{lo} {hi}");
}

#[test]
fn hole_dialog_table_values_then_edits() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    let pl = t.top_plane("25 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.03, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("endStyleV2", en("THROUGH"))]);
    // The dialog picks a Standard: table values are copied into the parameters.
    {
        let f = t.ps.feature_mut(h).unwrap();
        f.params.set("isoHoleTableEx", ParamValue::Lookup(vec!["Clearance".into(), "M6".into()]));
        assert!(noshape_model::features::hole_tables::apply_table_to_params(&mut f.params));
    }
    let d = t.ps.feature_mut(h).unwrap().params.expr("holeDiameterV3").unwrap().text.clone();
    let res = t.ok();
    let v0 = 0.1 * 0.05 * 0.025;
    let dm: f64 = d.trim_end_matches(" mm").parse::<f64>().unwrap() * 1e-3;
    assert!(near(v0 - total_volume(&res.context), PI * (dm / 2.0).powi(2) * 0.025, 1e-3));
    // A user edit after the table change wins.
    t.set(h, "holeDiameterV3", e("8 mm"));
    let res = t.ok();
    assert!(near(v0 - total_volume(&res.context), PI * 0.004f64.powi(2) * 0.025, 1e-3));
}

// ------------------------------------------------------------------ edit curve

/// Elevate on a sketch line: std's elevateDegree takes a Vector's sub-array as a Vector (it failed with "Error
/// regenerating.", ui-parity edit-curve-new-edit-reedit). The line becomes a degree 3 curve along the same line.
#[test]
fn edit_curve_elevates_a_line() {
    noshape_model::custom::register();
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let line = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.04, 0.0));
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("editCurve", &[("wire", q(vec![Reference::SketchEntity { sketch: s, entity: line.0 }])), ("elevate", b(true))]);
    let res = t.ok();
    let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
    let d = wire.shape.edges()[0].edge_bspline().unwrap();
    assert_eq!(d.degree, 3);
    assert!(d.poles.iter().all(|p| p.y.abs() < 1e-12 && p.z.abs() < 1e-12) && (wire.shape.length().unwrap() - 0.04).abs() < 1e-9, "{d:?}");
}

/// live ecb-*: Edit curve on a circle, an ellipse or an arc is the exact rational cubic from the input's start, a
/// closed one as two halves (poles 2 r off), a 90° arc as one span (weights (1 + 2 cos 45°) / 3).
#[test]
fn edit_curve_of_a_conic_is_its_exact_rational_cubic() {
    noshape_model::custom::register();
    let c = DVec2::new(0.09, -0.067);
    type Add = fn(&mut noshape_sketch::Sketch, DVec2) -> u32;
    let cases: [(&str, Add, DVec3, f64, usize); 3] = [
        ("circle", |sk, c| sk.add_circle(c, 0.006).0, DVec3::new(0.096, -0.067, 0.0), 2.0 * PI * 0.006, 7),
        ("ellipse", |sk, c| sk.add_ellipse(c, DVec2::new(0.012, 0.0), 0.006).0, DVec3::new(0.102, -0.067, 0.0), 0.058130689, 7),
        ("arc", |sk, c| sk.add_arc_angles(c, 0.012, 0.0, PI / 2.0).0, DVec3::new(0.102, -0.067, 0.0), PI / 2.0 * 0.012, 4),
    ];
    for (what, add, start, length, poles) in cases {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let id = add(&mut sk, c);
        let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
        t.add("editCurve", &[("wire", q(vec![Reference::SketchEntity { sketch: s, entity: id }]))]);
        let res = t.ok();
        let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
        let e = wire.shape.edges()[0].clone();
        let d = e.edge_bspline().unwrap();
        let w = d.weights.clone().unwrap_or_default();
        assert_eq!((d.degree, d.poles.len()), (3, poles), "{what}: {d:?}");
        assert!((e.length().unwrap() - length).abs() < 1e-6 * length.max(0.01), "{what}: length {}", e.length().unwrap());
        assert!((e.edge_info().unwrap().start - start).length() < 1e-9, "{what}: start {:?}", e.edge_info().unwrap().start);
        let mid = if poles == 4 { (1.0 + 2.0 * (PI / 4.0).cos()) / 3.0 } else { 1.0 / 3.0 };
        assert!((w.get(1).copied().unwrap_or(0.0) - mid).abs() < 1e-9, "{what}: weights {w:?}");
    }
}

/// A fit spline through vertices with no end directions is std's: centripetal parameters, natural ends (live's 5-point
/// 3D fit spline to 4 digits); its length and start direction from an independent natural cubic at those parameters.
#[test]
fn a_fit_spline_without_end_directions_is_centripetal_with_natural_ends() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.0, 0.0), (10.0, 10.0), (20.0, -5.0), (30.0, 0.0), (40.0, 8.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(*x, *y) * 1e-3)).collect();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    t.add("fitSpline", &[("vertices", q(pts.iter().map(|p| Reference::SketchEntity { sketch: s, entity: p.0 }).collect()))]);
    let res = t.ok();
    let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
    let e = wire.shape.edges()[0].clone();
    let length = e.length().unwrap();
    assert!((length - 58.013532e-3).abs() < 1e-8, "{} mm", length * 1e3);
    let i = e.edge_info().unwrap();
    let t0 = e.tangent_at(i.first_param).unwrap().normalize();
    assert!((t0.y.atan2(t0.x).to_degrees() - 58.7913).abs() < 1e-3, "{t0:?}");
}

#[test]
fn an_approximated_composite_curve_shows_its_maximum_deviation() {
    // live cc87-approx-settings: the block's top front and right edges (40 + 30 mm), degree 5, 8 control points,
    // 0.1 mm, Keep start derivative: one B-spline of 68.3381 mm, Maximum deviation 1.915 mm. (Ours 68.349: how live
    // weighs a corner in its knots isn't known; its other readings there, 69.341 and 69.199, ours 0.012 and 0.005
    // short.)
    noshape_model::custom::register();
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.04, 0.0)).0;
    let c = sk.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.03)).0;
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let edges = q(vec![Reference::SketchEntity { sketch: s, entity: a }, Reference::SketchEntity { sketch: s, entity: c }]);
    t.add("compositeCurve", &[("edges", edges), ("approximate", b(true)), ("approximationDegree", e("5")), ("approximationMaxCPs", e("8")), ("approximationTolerance", e("0.1 mm")), ("keepStartDerivative", b(true)), ("approximationShowDeviation", b(true))]);
    let res = t.ok();
    let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
    let [edge] = wire.shape.edges().try_into().unwrap_or_else(|v: Vec<_>| panic!("{} edges", v.len()));
    let spline = edge.edge_bspline().unwrap();
    let len = edge.edge_info().unwrap().length;
    let dev = res.display.features.last().unwrap().computed("maxDeviation").cloned();
    assert_eq!((spline.degree, spline.poles.len()), (5, 8));
    assert!((len - 0.0683381).abs() < 1.5e-5, "{len}");
    let Some(noshape_model::display::ComputedValue::Length(d)) = dev else { panic!("{dev:?}") };
    assert!((d - 0.001915).abs() < 1e-5, "{d}");
}

#[test]
fn an_approximated_fit_spline_shows_its_maximum_deviation() {
    // live fs70-approx-tol: three corners of the block's top, Approximate, degree 2, 1 mm, Show deviation: a 90.9397 mm
    // degree-2 spline with 10 poles, Maximum deviation 0.566 mm.
    noshape_model::custom::register();
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.04, 0.03), (0.0, 0.03), (0.04, 0.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(*x, *y))).collect();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let vertices = q(pts.iter().map(|p| Reference::SketchEntity { sketch: s, entity: p.0 }).collect());
    t.add("fitSpline", &[("vertices", vertices), ("approximate", b(true)), ("approximationDegree", e("2")), ("approximationTolerance", e("1 mm")), ("approximationShowDeviation", b(true))]);
    let res = t.ok();
    let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
    let [edge] = wire.shape.edges().try_into().unwrap_or_else(|v: Vec<_>| panic!("{} edges", v.len()));
    let spline = edge.edge_bspline().unwrap();
    let len = edge.edge_info().unwrap().length;
    let dev = res.display.features.last().unwrap().computed("maxDeviation").cloned();
    assert_eq!((spline.degree, spline.poles.len()), (2, 10));
    assert!((len - 0.0909397).abs() < 1e-3, "{len}");
    // (Ours 0.822 mm: approximateSpline's fit isn't Parasolid's; the reading is the deviation of our fit.)
    let Some(noshape_model::display::ComputedValue::Length(d)) = dev else { panic!("{dev:?}") };
    assert!(d > 0.0004 && d < 0.001, "{d}");
}

#[test]
fn edit_curve_moves_control_points() {
    // std's editCurve runs on the FeatureScript host, as in the app.
    noshape_model::custom::register();
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.0, 0.0), (0.01, 0.01), (0.02, -0.005), (0.03, 0.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(*x, *y))).collect();
    let s = t.sketch(Reference::Plane(DatumPlane::Top), sk);
    let fs = t.add("fitSpline", &[("vertices", q(pts.iter().map(|p| Reference::SketchEntity { sketch: s, entity: p.0 }).collect()))]);
    let res = t.ok();
    let wire = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap().clone();
    let before = wire.shape.edges()[0].edge_bspline().unwrap();
    let mut item = ParamValues::default();
    item.set("index", e("1"));
    item.set("z", e("5 mm"));
    item.set("weight", e("2"));
    t.add("editCurve", &[("wire", q(vec![Reference::Body(wire.id.clone())])), ("editControlPoints", b(true)), ("controlPointEdits", ParamValue::Array(vec![item]))]);
    let res = t.ok();
    let edited = res.context.bodies.iter().find(|b| b.kind == BodyKind::Wire).unwrap();
    assert_eq!(edited.id, wire.id, "edited in place");
    let after = edited.shape.edges()[0].edge_bspline().unwrap();
    assert_eq!(after.poles.len(), before.poles.len());
    assert!((after.poles[1] - (before.poles[1] + DVec3::new(0.0, 0.0, 0.005))).length() < 1e-9, "{:?} vs {:?}", after.poles[1], before.poles[1]);
    assert!((after.weights.as_ref().unwrap()[1] - 2.0).abs() < 1e-9);
    assert!((after.poles[0] - before.poles[0]).length() < 1e-12);
    let _ = (fs, BodyId { feature: fs, index: 0 });
    // std editCurve.fs: the selected control point's triad sits at the point less its offset, offset by it; dragging
    // it (std's onEditCurveManipulatorChange) sets the edit's offsets.
    let ec = t.ps.features.last().unwrap().id;
    let mut sel = ParamValues::default();
    sel.set("indexValue", e("1"));
    t.set(ec, "selectedIndices", ParamValue::Array(vec![sel]));
    let res = t.ok();
    use noshape_model::display::FeatureManipulator as M;
    let m = &res.display.features.iter().find(|x| x.id == ec).unwrap().manipulators;
    let Some((key, M::Triad { base, offset })) = m.first() else { panic!("{m:?}") };
    assert!(key == "offsetManipulator" && (*base - before.poles[1]).length() < 1e-9 && (*offset - DVec3::new(0.0, 0.0, 0.005)).length() < 1e-9, "{m:?}");
    let f = t.ps.features.last().unwrap().clone();
    let at = t.ps.features.len() - 1;
    let ctx = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions { upto: Some(at), ..Default::default() }).context;
    let moved = M::Triad { base: *base, offset: DVec3::new(0.002, 0.0, 0.005) };
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*ctx).clone(), "editCurve", f.id, &f.name, &t.units, &f.params, key, &moved).expect("std's change function ran");
    let edit = &changed.array("controlPointEdits")[0];
    let x = edit.get("x").and_then(|v| if let ParamValue::Expr(x) = v { x.cached.map(|q| q.value) } else { None });
    assert!(x.is_some_and(|x| (x - 0.002).abs() < 1e-12), "{changed:?}");
}

// ------------------------------------------------------------------ hole records (drawing callouts)

#[test]
fn hole_feature_records_holes_for_callouts() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    let pl = t.top_plane("25 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(0.03, 0.02));
    let p2 = sk.add_point(DVec2::new(0.07, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }, Reference::SketchEntity { sketch: s, entity: p2.0 }]);
    t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("C_BORE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("6 mm")), ("holeDepthV3", e("12 mm")), ("cBoreDiameterV3", e("11 mm")), ("cBoreDepthV3", e("4 mm"))]);
    let res = t.ok();
    let holes = &res.context.holes;
    assert_eq!(holes.len(), 2);
    let h = &holes[0];
    assert!((h.diameter - 0.006).abs() < 1e-9 && h.cbore.is_some_and(|(d, dd)| (d - 0.011).abs() < 1e-9 && (dd - 0.004).abs() < 1e-9));
    assert!(!h.through && h.depth.is_some_and(|d| (d - 0.012).abs() < 1e-9));
    // The bore circle on the top face belongs to the hole; another radius does not.
    let top = h.start;
    assert!(h.matches_circle(top + h.dir * 0.004, 0.003, 1e-6));
    assert!(h.matches_circle(top, 0.0055, 1e-6));
    assert!(!h.matches_circle(top, 0.004, 1e-6));
}

/// std hole.fs: a counterbore as deep as the hole is too deep from V1900_EQUAL_HOLE_CBORE_FIX; a hole made before
/// (asm-infento-subs' 1dc32b Hole 2, asVersion V1472, 9 mm and 9 mm) builds, as in live.
#[test]
fn a_counterbore_as_deep_as_its_hole_builds_in_a_hole_made_before_v1900() {
    for (version, builds) in [("", false), ("V1472_FILL_VERTEX_MATCHING", true)] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
        let pl = t.top_plane("25 mm");
        let mut sk = noshape_sketch::Sketch::new();
        let p1 = sk.add_point(DVec2::new(0.03, 0.02));
        let s = t.sketch(Reference::FeaturePlane(pl), sk);
        let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }]);
        let h = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("C_BORE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("6 mm")), ("holeDepthV3", e("9 mm")), ("cBoreDiameterV3", e("11 mm")), ("cBoreDepthV3", e("9 mm")), ("asVersion", ParamValue::Text(version.into()))]);
        let res = t.regen();
        let st = res.display.features.iter().find(|x| x.id == h).unwrap();
        assert_eq!(st.status == FeatureStatus::Ok, builds, "{version:?}: {:?} {:?}", st.status, st.message);
    }
}

/// std hole.fs: a counterbore as wide as its hole is an error from V1900_EQUAL_HOLE_CBORE_FIX; a hole made before
/// (asm-infento-subs' f0eedd Hole 3, asVersion V1605, 8 mm and 8 mm) builds as a plain hole, as in live.
#[test]
fn a_counterbore_as_wide_as_its_hole_is_a_plain_hole_in_a_hole_made_before_v1900() {
    for (version, builds) in [("", false), ("V1605_RULED_SURFACE_BUMP", true)] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
        let pl = t.top_plane("25 mm");
        let mut sk = noshape_sketch::Sketch::new();
        let p1 = sk.add_point(DVec2::new(0.03, 0.02));
        let s = t.sketch(Reference::FeaturePlane(pl), sk);
        let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }]);
        let h = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("C_BORE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("8 mm")), ("holeDepthV3", e("12 mm")), ("cBoreDiameterV3", e("8 mm")), ("cBoreDepthV3", e("8 mm")), ("asVersion", ParamValue::Text(version.into()))]);
        let res = t.regen();
        let st = res.display.features.iter().find(|x| x.id == h).unwrap();
        assert_eq!(st.status == FeatureStatus::Ok, builds, "{version:?}: {:?} {:?}", st.status, st.message);
        if builds {
            // The block less an 8 mm by 12 mm hole and its 118° drill point.
            let v = total_volume(&res.context);
            let (r, pi) = (0.004, std::f64::consts::PI);
            let want = 0.1 * 0.05 * 0.025 - pi * r * r * 0.012 - pi * r * r * (r / 59f64.to_radians().tan()) / 3.0;
            assert!((v - want).abs() < 1e-9, "{v} vs {want}");
        }
    }
}

#[test]
fn cancelled_regeneration_is_discarded_and_superseded_one_is_reused() {
    use noshape_model::regen::RegenCancel;
    let mut t = T::new();
    let (_, cut) = pocket_setup(&mut t);
    feature_pattern(&mut t, vec![cut], "4", true);
    let run = |t: &mut T, cancel: Option<RegenCancel>| {
        let opts = RegenOptions { cancel, ..Default::default() };
        t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts)
    };
    // Aborted: nothing comes back.
    let abort = RegenCancel::default();
    abort.abort();
    let r = run(&mut t, Some(abort));
    assert!(r.cancelled && r.display.features.is_empty() && r.context.bodies.is_empty());
    // Superseded: the features run (and are cached) but no display is built.
    let stale = RegenCancel::default();
    stale.supersede();
    let r = run(&mut t, Some(stale));
    assert!(r.cancelled && r.display.features.is_empty());
    // The next run gives the same model as an uninterrupted one.
    let r = t.ok();
    assert!(!r.cancelled);
    let removed = BLOCK_V - total_volume(&r.context);
    assert!(near(removed, 4.0 * PI * 0.003 * 0.003 * 0.005, 1e-3), "{removed}");
}

#[test]
#[ignore = "timed: perf.yml model job (wall clock; ci.yml tests are deterministic)"]
fn timed_aborted_pattern_regeneration_stops_quickly() {
    use noshape_model::regen::RegenCancel;
    use std::time::{Duration, Instant};
    // A 1000-instance Feature pattern (Reapply features, which patterns
    // without error) of a rib through a block, the user's report: it takes
    // seconds, and an abort stops it (inside the kernel boolean), so a newer
    // edit doesn't wait behind it.
    let mut t = T::new();
    t.block(0.0, 0.0, 2.01, 0.02, "10 mm");
    let rs = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.002, 0.005, 0.003, 0.015));
    let r = t.regions(rs)[0].clone();
    let rib = t.extrude(r, "15 mm", "ADD");
    t.ok();
    let pattern = feature_pattern(&mut t, vec![rib], "1000", true);
    t.set(pattern, "distance", e("2 mm"));
    t.set(pattern, "operationType", en("ADD"));
    t.set(pattern, "defaultScope", ParamValue::Bool(true));
    let cancel = RegenCancel::default();
    let (latency, result) = std::thread::scope(|s| {
        let c = cancel.clone();
        let t = &mut t;
        let run = s.spawn(move || {
            let opts = RegenOptions { cancel: Some(c), ..Default::default() };
            let r = t.reg.regenerate(&t.ps, &ConfigValues::default(), &t.units, &opts);
            (Instant::now(), r)
        });
        std::thread::sleep(Duration::from_millis(1500));
        let at = Instant::now();
        cancel.abort();
        let (end, r) = run.join().unwrap();
        (end.saturating_duration_since(at), r)
    });
    // The whole pattern, uncancelled (upstream features come from the cache).
    let t0 = Instant::now();
    let r = t.ok();
    let full = t0.elapsed();
    assert!(!r.cancelled && r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count() == 1);
    eprintln!("stopped {latency:?} after the abort; the whole pattern takes {full:?}");
    if full < Duration::from_millis(2500) {
        // Too fast to abort part-way on this machine: nothing to measure.
        return;
    }
    assert!(result.cancelled, "the run finished before the abort: {:?}", result.display.features.iter().map(|f| (&f.status, &f.message)).collect::<Vec<_>>());
    // Relative to the work (machine load scales both): an abort 1.5 s in
    // stops within a fifth of the whole run.
    assert!(latency * 5 < full, "stopped {latency:?} after the abort; the whole pattern takes {full:?}");
}

/// The live "Pending state" setup as a feature clipboard payload (paste
/// with Ctrl+V; then set the pattern's count to 1000 in its dialog): a
/// 520 × 60 × 10 mm block, a 0.2 × 40 mm rib extruded 15 mm (Add) and a
/// Feature-type Linear pattern of it (Reapply features), 0.5 mm apart.
/// `cargo test -p noshape-model --test all engine::write_pending_pattern_clip -- --ignored`.
#[test]
#[ignore]
fn write_pending_pattern_clip() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.52, 0.06, "10 mm");
    let rs = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.005, 0.01, 0.0052, 0.05));
    let r = t.regions(rs)[0].clone();
    let rib = t.extrude(r, "15 mm", "ADD");
    // Reapply features: the rib passes through the block, whose faces it
    // merges with (a plain feature pattern would fail as in Onshape, G45).
    let pattern = feature_pattern(&mut t, vec![rib], "10", true);
    t.set(pattern, "distance", e("0.5 mm"));
    t.set(pattern, "operationType", en("ADD"));
    t.set(pattern, "defaultScope", ParamValue::Bool(true));
    t.ok();
    let v = serde_json::json!({ "noshape_features": t.ps.features });
    std::fs::write(std::env::temp_dir().join("noshape-pending-clip.json"), v.to_string()).unwrap();
}

/// qa4 core workflow (data loss): a sketch dimension typed as a bare
/// number keeps its size when the workspace units change (live stores the
/// unit on commit; older documents get it pinned on the change).
#[test]
fn workspace_unit_change_keeps_unitless_sketch_dimensions() {
    use noshape_model::document::{Document, TabContent};
    let mut t = T::new();
    let mut sk = rect(0.0, 0.0, 0.02, 0.02);
    let bottom = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
    let cid = sk.add_reference(noshape_sketch::ConstraintKind::Length { curve: bottom, value: 0.02 }).unwrap();
    sk.set_driving(cid, true).unwrap();
    let mut data = SketchData { sketch: sk, ..Default::default() };
    data.dimension_exprs.insert(cid.0, ExprValue::new("25"));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(data)))]);
    let r = t.regions(s)[0].clone();
    t.extrude(r, "10 mm", "NEW");
    let mm = total_volume(&t.ok().context);
    // Without the pin, inch units re-solve the sketch 25.4 times larger.
    let mut unpinned = T { ps: t.ps.clone(), units: UnitPrefs { length: noshape_units::LengthUnit::Inch, ..UnitPrefs::default() }, reg: Regenerator::new() };
    assert!(!near(total_volume(&unpinned.ok().context), mm, 1e-3), "the test needs the unit to matter");
    let mut doc = Document::new();
    let tab = doc.tabs.iter_mut().find(|x| matches!(x.content, TabContent::PartStudio(_))).unwrap();
    tab.content = TabContent::PartStudio(t.ps.clone());
    let changed = noshape_model::quantity_text::pin_sketch_units(&mut doc, &UnitPrefs::default());
    assert_eq!(changed.len(), 1);
    let TabContent::PartStudio(ps) = &doc.tabs.iter().find(|x| matches!(x.content, TabContent::PartStudio(_))).unwrap().content else { unreachable!() };
    let Some(ParamValue::Sketch(d)) = ps.features[0].params.get("sketch") else { panic!() };
    assert_eq!(d.dimension_exprs[&cid.0].text, "25 mm");
    t.ps = ps.clone();
    t.units = UnitPrefs { length: noshape_units::LengthUnit::Inch, ..UnitPrefs::default() };
    let inch = total_volume(&t.ok().context);
    assert!(near(inch, mm, 1e-9), "the part keeps its size: {inch} vs {mm}");
    // Unitless expressions are wrapped (live "(10+5) mm"); units and variables stay.
    use noshape_model::quantity_text::commit_text;
    let e = noshape_units::EmptyScope;
    assert_eq!(commit_text("10+5", noshape_units::Dim::LENGTH, &UnitPrefs::default(), &e), "(10+5) mm");
    assert_eq!(commit_text("1 in", noshape_units::Dim::LENGTH, &UnitPrefs::default(), &e), "1 in");
    assert_eq!(commit_text("#var", noshape_units::Dim::LENGTH, &UnitPrefs::default(), &e), "#var");
}

// ------------------------------------------------------------------ qa4 F12

/// qa4 F12: a Feature linear pattern of a Hole (two holes on the part)
/// copies the holes; editing the block's depth keeps the part. (qa4's third
/// location was the projected origin; live psb 10-21 f: the origin is never
/// a location, fixed as F10.)
#[test]
fn feature_pattern_of_hole_copies_the_holes() {
    let mut t = T::new();
    let (_, x1) = t.block(0.01, 0.01, 0.06, 0.05, "30 mm");
    let pl = t.top_plane("30 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [sk.add_point(DVec2::new(0.025, 0.025)), sk.add_point(DVec2::new(0.025, 0.035))];
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(pts.iter().map(|p| Reference::SketchEntity { sketch: s, entity: p.0 }).collect());
    let h = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC"))]);
    let one = |t: &mut T, h: f64| {
        let r = t.regen();
        let v = total_volume(&r.context);
        (0.05 * 0.04 * h - v) / 2.0
    };
    let hole = one(&mut t, 0.03);
    assert!(hole > 0.0);
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(h)])),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])),
            ("distance", e("10 mm")),
            ("instanceCount", e("2")),
        ],
    );
    for depth in [30.0, 25.0] {
        t.set(x1, "depth", e(&format!("{depth} mm")));
        t.set(pl, "offset", e(&format!("{depth} mm")));
        let r = t.ok();
        let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect();
        assert_eq!(solids.len(), 1, "depth {depth}");
        let removed = 0.05 * 0.04 * depth * 1e-3 - total_volume(&r.context);
        // Within 1e-4: a part's volume is integrated to 1e-7 of the whole
        // (~0.006 mm³ here), so the difference of two of them is no closer.
        assert!(near(removed, 4.0 * hole, 1e-4), "depth {depth}: removed {removed}, 4 holes {}", 4.0 * hole);
    }
}

/// qa PATTERN-HOLE-NOREAPPLY (v0.4.18): a Feature pattern (Reapply off) of two through holes copies them (qa's
/// wf-block: 6649.8854 mm³ in v0.4.17); the copy check read the far rim as concave once edges were handed out
/// FORWARD, and the pattern failed with "Could not create all instances as entered".
#[test]
fn feature_pattern_of_through_holes_without_reapply_copies_them() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let pl = t.top_plane("10 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [sk.add_point(DVec2::new(0.008, 0.006)), sk.add_point(DVec2::new(0.008, 0.014))];
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(pts.iter().map(|p| Reference::SketchEntity { sketch: s, entity: p.0 }).collect());
    let h = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("6 mm"))]);
    let one = (0.04 * 0.02 * 0.01 - total_volume(&t.ok().context)) / 2.0;
    let pattern = feature_pattern(&mut t, vec![h], "2", false);
    let r = t.ok();
    assert_eq!(r.display.features.iter().find(|f| f.id == pattern).unwrap().status, FeatureStatus::Ok);
    let removed = 0.04 * 0.02 * 0.01 - total_volume(&r.context);
    assert!(near(removed, 4.0 * one, 1e-4), "removed {removed}, 4 holes {}", 4.0 * one);
}

/// qa PATTERN-AFTER-INSERTED-CHAMFER (live session-1118): a Ø10 hole through a 10 mm plate with a 1 mm chamfer on its
/// rim, the plate shelled 2 mm with the top open (a boss round the hole), then a Feature pattern of the hole (no
/// reapply) 3 × 20 mm: live's instances cut the 2 mm floor. The hole's rim, now the chamfer's, lands in the empty tray
/// at the instances; ours refused the pattern ("Could not create all instances…").
#[test]
fn feature_pattern_of_a_chamfered_hole_in_a_tray_cuts_the_floor() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "10 mm");
    let pl = t.top_plane("10 mm");
    let cs = t.sketch(Reference::FeaturePlane(pl), circle(DVec2::new(0.02, 0.025), 0.005));
    let r = t.regions(cs)[0].clone();
    let cut = t.extrude(r, "10 mm", "REMOVE");
    t.set(cut, "oppositeDirection", b(true));
    t.set(cut, "endBound", en("THROUGH_ALL"));
    let body = t.ok().context.bodies[0].clone();
    t.add("chamfer", &[("entities", q(vec![edge_near(&body, DVec3::new(0.02, 0.03, 0.01))])), ("width", e("1 mm"))]);
    let body = t.ok().context.bodies[0].clone();
    let top = body.shape.faces().iter().position(|f| (f.centroid().unwrap().z - 0.01).abs() < 1e-9 && f.area().unwrap() > 1e-3).expect("top face");
    t.add("shell", &[("entities", q(vec![Reference::Face((*body.faces[top]).clone())])), ("thickness", e("2 mm"))]);
    let before = total_volume(&t.ok().context);
    feature_pattern(&mut t, vec![cut], "3", false);
    let res = t.ok();
    let floor_hole = std::f64::consts::PI * 0.005 * 0.005 * 0.002;
    assert!(near(before - total_volume(&res.context), 2.0 * floor_hole, 1e-6), "{} removed", (before - total_volume(&res.context)) * 1e9);
}

/// qa4 F12: a Feature-type linear pattern of a Hole cuts holes into the
/// part (it doesn't turn it into a shell with cylinders), and keeps doing so
/// after the block's depth changes.
#[test]
fn feature_pattern_of_a_hole_keeps_the_part() {
    hole_pattern_case();
    // qa4's case: the projected origin also counted as a location (F10,
    // fixed: it doesn't any more), a hole on the block's corner whose faces
    // merge with the block's sides. Never a silently wrecked part: the
    // pattern reports Onshape's error (G45) and the part stays as it was.
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "30 mm");
    let pl = t.top_plane("30 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(0.02, 0.025));
    let p0 = sk.add_point(DVec2::new(0.0, 0.0));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }, Reference::SketchEntity { sketch: s, entity: p0.0 }]);
    let hole = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("6 mm")), ("holeDepthV3", e("12 mm"))]);
    let before = total_volume(&t.ok().context);
    let pattern = feature_pattern(&mut t, vec![hole], "2", false);
    t.set(pattern, "distance", e("10 mm"));
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert!(matches!(st.status, FeatureStatus::Error), "the pattern reports its failure: {:?}", st.message);
    assert!(near(total_volume(&r.context), before, 1e-9), "and the part is unchanged");
}

/// Live "qa4 round 5 v2 s1 follow-up" (2): a Ø6 through Hole at (3, 10) on
/// the block's top, tangent to the x = 0 face, fails with hole.fs's
/// HOLE_CUT_FAIL text and cuts nothing. A Reapply pattern of it along −y
/// (4 mm × 4) is OK and silently skips the tangent copies (y 6, 2): only
/// the one at y −2 notches the front face (a 3.0975 mm² segment × 15 mm).
#[test]
fn tangent_hole_fails_and_its_reapplied_pattern_cuts_the_good_copies() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.08, 0.05, "15 mm");
    let pl = t.top_plane("15 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(0.003, 0.01));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }]);
    let hole = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("6 mm"))]);
    let block = 0.08 * 0.05 * 0.015;
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert!(matches!(st.status, FeatureStatus::Error), "{:?}", st.status);
    assert_eq!(st.message.as_deref(), Some("Hole creates invalid geometry."));
    assert!(near(total_volume(&r.context), block, 1e-9));
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(hole)])),
            // The Front plane's normal is −y.
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Front)])),
            ("distance", e("4 mm")),
            ("instanceCount", e("4")),
            ("fullFeaturePattern", b(true)),
        ],
    );
    let r = t.regen();
    let st = r.display.features.last().unwrap();
    assert!(matches!(st.status, FeatureStatus::Ok), "{:?}: {:?}", st.status, st.message);
    let notch = (9.0 * (2.0f64 / 3.0).acos() - 2.0 * 5f64.sqrt()) * 15.0 * 1e-9;
    let removed = block - total_volume(&r.context);
    assert!(near(removed, notch, 1e-6), "removed {} mm³, live 46.462", removed * 1e9);
}

fn hole_pattern_case() {
    let mut t = T::new();
    let (_, block) = t.block(0.0, 0.0, 0.1, 0.05, "30 mm");
    let pl = t.top_plane("30 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(0.02, 0.025));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }]);
    let hole = t.add("hole", &[("locations", locs), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("6 mm")), ("holeDepthV3", e("12 mm"))]);
    let one = BLOCK_V3 - total_volume(&t.ok().context);
    let pattern = feature_pattern(&mut t, vec![hole], "2", false);
    t.set(pattern, "distance", e("10 mm"));
    let check = |t: &mut T, depth_mm: f64| {
        let r = t.ok();
        let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).collect();
        assert_eq!(solids.len(), 1, "one part");
        let v = total_volume(&r.context);
        let block = 0.1 * 0.05 * depth_mm * 1e-3;
        assert!(near(block - v, 2.0 * one, 1e-3), "two holes cut: removed {} vs {}", block - v, 2.0 * one);
    };
    check(&mut t, 30.0);
    t.set(block, "depth", e("25 mm"));
    t.set(pl, "offset", e("25 mm"));
    check(&mut t, 25.0);
}

const BLOCK_V3: f64 = 0.1 * 0.05 * 0.03;

/// The live "Pending state" model at ×1000 (Reapply features): every rib
/// fuses into the block, one part (the app showed 911 parts, 10-21).
#[test]
#[ignore]
fn pending_pattern_clip_at_1000_is_one_part() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.52, 0.06, "10 mm");
    let rs = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.005, 0.01, 0.0052, 0.05));
    let r = t.regions(rs)[0].clone();
    let rib = t.extrude(r, "15 mm", "ADD");
    let pattern = feature_pattern(&mut t, vec![rib], "1000", true);
    t.set(pattern, "distance", e("0.5 mm"));
    t.set(pattern, "operationType", en("ADD"));
    t.set(pattern, "defaultScope", ParamValue::Bool(true));
    let r = t.ok();
    let solids = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count();
    assert_eq!(solids, 1, "every rib fuses into the block");
}

/// Live "Pattern face merging" ("fins 1000") as a feature clipboard payload:
/// a 100 × 2000 × 40 mm block, a 1 mm fin flush with its front face, 40 mm
/// high on top, and a Feature linear pattern of it (Reapply features, 2 mm,
/// 2 instances; type 1000 in the dialog as live did).
/// `cargo test -p noshape-model --test all engine::write_fins_clip -- --ignored`.
#[test]
#[ignore]
fn write_fins_clip() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 2.0, "40 mm");
    let fs = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.1, 0.001));
    let r = t.regions(fs)[0].clone();
    let fin = t.extrude(r, "40 mm", "ADD");
    t.set(fin, "startOffset", b(true));
    t.set(fin, "startOffsetBound", en("BLIND"));
    t.set(fin, "startOffsetDistance", e("40 mm"));
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(fin)])),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Front)])),
            ("oppositeDirection", b(true)),
            ("distance", e("2 mm")),
            ("instanceCount", e("2")),
            ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)),
            ("fullFeaturePattern", b(true)),
        ],
    );
    t.ok();
    let v = serde_json::json!({ "noshape_features": t.ps.features });
    std::fs::write(std::env::temp_dir().join("noshape-fins-clip.json"), v.to_string()).unwrap();
}

/// qa5 ADV10: a Feature linear pattern with a second direction makes the
/// full grid (3 × 3 holes), not only the first row.
#[test]
fn feature_pattern_second_direction_makes_the_grid() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.1, "20 mm");
    let pl = t.top_plane("20 mm");
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(0.02, 0.02));
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }])), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("6 mm")), ("holeDepthV3", e("10 mm"))]);
    let one = 0.1 * 0.1 * 0.02 - total_volume(&t.ok().context);
    t.add(
        "linearPattern",
        &[
            ("patternType", en("FEATURE")),
            ("instanceFunction", q(vec![Reference::Feature(h)])),
            ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])),
            ("distance", e("20 mm")),
            ("instanceCount", e("3")),
            ("hasSecondDir", b(true)),
            ("directionTwo", q(vec![Reference::Plane(DatumPlane::Front)])),
            ("oppositeDirectionTwo", b(true)),
            ("distanceTwo", e("20 mm")),
            ("instanceCountTwo", e("3")),
        ],
    );
    let removed = 0.1 * 0.1 * 0.02 - total_volume(&t.ok().context);
    assert!(near(removed, 9.0 * one, 1e-6), "removed {removed}, 9 holes {}", 9.0 * one);
}

/// qa4 F12, the path after a Part pattern (v0.4.5 release blocker): block,
/// two top-edge fillets, a chamfer on the vertical edge between them, a Hole
/// at two sketch points on the top face, a Part pattern of Part 1 (40 mm × 3)
/// and then a Feature pattern of the Hole along Part 1's bottom edge
/// (10 mm × 2). Live copies the holes on Part 1 only, and an Extrude 1 edit
/// keeps every part. Ours split off a sliver part, then lost Part 1 silently.
#[test]
fn feature_pattern_of_a_hole_after_a_part_pattern_keeps_the_parts() {
    for (w, along_x) in [(0.1, false), (0.1, true), (0.03, true), (0.03, false)] {
        f12_case(w, along_x);
    }
}

fn f12_case(w: f64, along_x: bool) {
    let d = 0.05;
    let mut t = T::new();
    let (_, block) = t.block(0.0, 0.0, w, d, "30 mm");
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    t.add("fillet", &[("entities", q(vec![f12_edge(&part, DVec3::new(w / 2.0, 0.0, 0.03)), f12_edge(&part, DVec3::new(w, d / 2.0, 0.03))])), ("radius", e("3 mm"))]);
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    t.add("chamfer", &[("entities", q(vec![f12_edge(&part, DVec3::new(w, 0.0, 0.015))])), ("width", e("2 mm"))]);
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    let top = part
        .shape
        .faces()
        .iter()
        .enumerate()
        .find(|(_, f)| (f.centroid().unwrap().z - 0.03).abs() < 1e-6)
        .map(|(i, _)| Reference::Face((*part.faces[i]).clone()))
        .expect("top face");
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(w * 0.25, d * 0.5));
    let p2 = sk.add_point(DVec2::new(w * 0.5, d * 0.3));
    let s = t.sketch(top, sk);
    let locs = q(vec![Reference::SketchEntity { sketch: s, entity: p1.0 }, Reference::SketchEntity { sketch: s, entity: p2.0 }]);
    let pre = total_volume(&r.context);
    let hole = t.add("hole", &[("locations", locs), ("scope", q(vec![Reference::Body(part.id.clone())]))]);
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    let holes = pre - total_volume(&r.context);
    assert!(holes > 0.0, "the Hole cuts");
    let dir = if along_x { DVec3::new(w / 2.0, 0.0, 0.0) } else { DVec3::new(w, d / 2.0, 0.0) };
    t.add(
        "linearPattern",
        &[("patternType", en("PART")), ("entities", q(vec![Reference::Body(part.id.clone())])), ("directionOne", q(vec![f12_edge(&part, DVec3::new(w / 2.0, 0.0, 0.0))])), ("distance", e("40 mm")), ("instanceCount", e("3"))],
    );
    let r = t.ok();
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count(), 3, "Part pattern: three parts");
    let part = r.context.bodies.iter().find(|b| b.id == part.id).expect("Part 1").clone();
    let before = total_volume(&r.context);
    let de = f12_edge(&part, dir);
    t.add(
        "linearPattern",
        &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(hole)])), ("directionOne", q(vec![de])), ("distance", e("10 mm")), ("instanceCount", e("2"))],
    );
    let check = |t: &mut T, before: f64, what: &str| {
        let r = t.regen();
        let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).collect();
        let names: Vec<_> = solids.iter().map(|b| (b.name.clone(), b.shape.volume().unwrap_or(0.0))).collect();
        // Live cuts every copy, also the one running into the fillet (OCCT
        // used to return an empty cut there, on the corrupt corner OCCT's own
        // chamfer left; the chamfer is Parasolid's blend patch now).
        for (i, s) in r.display.features.iter().enumerate() {
            assert!(matches!(s.status, FeatureStatus::Ok), "{what} (w {w}, x {along_x}): feature {i} ({}) {:?}: {:?}", t.ps.features[i].type_id, s.status, s.message);
        }
        assert_eq!(solids.len(), 3, "{what} (w {w}, x {along_x}): still three parts: {names:?}");
        assert!(solids.iter().any(|b| b.id == part.id), "{what}: Part 1 kept: {names:?}");
        let removed = before - total_volume(&r.context);
        assert!(removed > 0.5 * holes && removed < 1.05 * holes, "{what} (w {w}, x {along_x}): the copies cut two more holes from Part 1: {removed} vs {holes}; {names:?}");
    };
    check(&mut t, before, "Feature pattern");
    t.set(block, "depth", e("25 mm"));
    // Volumes after the edit: the same pattern on a 25 mm block.
    let before25 = before - w * d * 0.005 * 3.0;
    check(&mut t, before25, "Extrude 1 → 25 mm");
}

/// Like `edge_near`, skipping degenerate edges (the hole's cone tip).
fn f12_edge(b: &Body, p: DVec3) -> Reference {
    let v = noshape_kernel::make_vertex(p).unwrap();
    let (i, _) = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let d = noshape_kernel::distance(&v, e).ok()?.distance;
            let info = e.edge_info().ok()?;
            let m = e.point_at((info.first_param + info.last_param) * 0.5).ok()?;
            Some((i, d * 1e3 + m.distance(p)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    Reference::Edge((*b.edges[i]).clone())
}

/// qa5's "qa5 bool" studio: Part 1 block (0,0)–(40,20)×10 mm, Part 2
/// cylinder Ø10 centred (40,10) ×20 (New, overlapping Part 1's x=40 face),
/// Part 3 block (60,0)–(80,20)×10.
fn qa5_bool() -> (T, [BodyId; 3]) {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.02, "10 mm");
    let cs = t.sketch(Reference::Plane(DatumPlane::Top), circle(DVec2::new(0.04, 0.01), 0.005));
    let r = t.regions(cs)[0].clone();
    t.extrude(r, "20 mm", "NEW");
    t.block(0.06, 0.0, 0.08, 0.02, "10 mm");
    let r = t.ok();
    let ids: Vec<BodyId> = r.context.bodies.iter().map(|b| b.id.clone()).collect();
    assert_eq!(ids.len(), 3);
    (t, [ids[0].clone(), ids[1].clone(), ids[2].clone()])
}

fn parts(r: &RegenResult) -> Vec<(BodyId, String, f64)> {
    r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| (b.id.clone(), b.name.clone(), b.shape.volume().unwrap() * 1e9)).collect()
}

/// qa5 BOOL1: a Boolean union of two parts apart (Part 1 + Part 3) leaves
/// both parts as they were (live) and never touches Part 2.
#[test]
fn union_of_parts_apart_keeps_every_part() {
    for keep in [false, true] {
        let (mut t, [p1, p2, p3]) = qa5_bool();
        t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p3.clone())])), ("keepTools", b(keep))]);
        let r = t.regen();
        let st = r.display.features.last().unwrap();
        assert!(matches!(st.status, FeatureStatus::Info), "keep {keep}: the union succeeds with a note: {:?}", st.message);
        assert_eq!(st.message.as_deref(), Some("Boolean resulted in no geometry change. The parts either do not intersect or are totally contained."));
        let ps = parts(&r);
        assert_eq!(ps.len(), 3, "keep {keep}: {ps:?}");
        let vol = |id: &BodyId| ps.iter().find(|p| p.0 == *id).map(|p| p.2).unwrap_or_else(|| panic!("keep {keep}: {id:?} gone: {ps:?}"));
        assert!((vol(&p1) - 8000.0).abs() < 1e-6, "{ps:?}");
        assert!((vol(&p2) - 25.0 * PI * 20.0).abs() < 1e-6, "Part 2 untouched: {ps:?}");
        assert!((vol(&p3) - 4000.0).abs() < 1e-6, "{ps:?}");
        assert_eq!(ps.iter().map(|p| p.1.as_str()).collect::<Vec<_>>(), ["Part 1", "Part 2", "Part 3"]);
    }
}

/// qa5 BOOL3 (live "qa5 booleans"): an Extrude Add whose tool touches Part
/// 1, the pin and Part 3: Merge with all makes one part of the tool and
/// every part ("Part 1", 14785.398163 mm³); the scope Part 1 + Part 3 makes
/// those two and the tool one part (14000) and the pin stays; an empty
/// scope fails ("No merge scope selected.").
#[test]
fn add_into_several_parts_is_one_union() {
    for case in ["empty", "all", "p1p3"] {
        let (mut t, [p1, p2, p3]) = qa5_bool();
        let s = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.03, 0.005, 0.07, 0.015));
        let reg = t.regions(s)[0].clone();
        let x = t.extrude(reg, "10 mm", "ADD");
        t.set(x, "defaultScope", b(false));
        match case {
            "all" => t.set(x, "defaultScope", b(true)),
            "p1p3" => t.set(x, "booleanScope", q(vec![Reference::Body(p1.clone()), Reference::Body(p3.clone())])),
            _ => {}
        }
        if case == "empty" {
            // Live: the feature fails, "No merge scope selected.", and the
            // parts stay as they were.
            let r = t.regen();
            let st = r.display.features.last().unwrap();
            assert!(matches!(st.status, FeatureStatus::Error) && st.message.as_deref() == Some("No merge scope selected."), "{:?}", st.message);
            assert_eq!(parts(&r).len(), 3);
            continue;
        }
        let r = t.ok();
        let ps = parts(&r);
        if case == "p1p3" {
            assert_eq!(ps.len(), 2, "{case}: {ps:?}");
            let merged = ps.iter().find(|p| p.0 == p1).expect("Part 1 kept");
            assert!((merged.2 - 14000.0).abs() < 1e-5, "{case}: {ps:?}");
            let pin = ps.iter().find(|p| p.0 == p2).expect("the pin stays");
            assert!((pin.2 - 25.0 * PI * 20.0).abs() < 1e-6, "{case}: {ps:?}");
        } else {
            assert_eq!(ps.len(), 1, "{case}: one part: {ps:?}");
            assert_eq!(ps[0].0, p1, "{case}: it is Part 1");
            // (Within 1e-7 of it: the pin's seam moved off its loop changes the integral by 4e-8.)
            assert!((ps[0].2 / 14785.398163 - 1.0).abs() < 1e-7, "{case}: {ps:?}");
            assert!(!ps.iter().any(|p| p.0 == p2 || p.0 == p3), "{case}: merged into Part 1");
        }
    }
}

/// An Add joins the parts its tool meets, not the parts that only touch those (c2-bottle-split's Revolve 2: the cap
/// joins the neck, not the bottle the neck was split from). Part 1 (0..10) and Part 2 (10..20) touch face to face;
/// the Add over 15..25 makes Part 2 1500 mm³ and leaves Part 1 its 1000.
#[test]
fn add_joins_only_the_parts_its_tool_meets() {
    let mut t = T::new();
    let s1 = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.0, 0.0, 0.01, 0.01));
    let r1 = t.regions(s1)[0].clone();
    t.extrude(r1, "10 mm", "NEW");
    let s2 = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.01, 0.0, 0.02, 0.01));
    let r2 = t.regions(s2)[0].clone();
    t.extrude(r2, "10 mm", "NEW");
    let ids: Vec<BodyId> = parts(&t.ok()).into_iter().map(|p| p.0).collect();
    assert_eq!(ids.len(), 2);
    let s3 = t.sketch(Reference::Plane(DatumPlane::Top), rect(0.015, 0.0, 0.025, 0.01));
    let r3 = t.regions(s3)[0].clone();
    let x = t.extrude(r3, "10 mm", "ADD");
    t.set(x, "defaultScope", b(true));
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert!(ps.iter().any(|p| p.0 == ids[0] && (p.2 - 1000.0).abs() < 1e-6), "Part 1 as it was: {ps:?}");
    assert!(ps.iter().any(|p| p.0 == ids[1] && (p.2 - 1500.0).abs() < 1e-6), "Part 2 with the tool: {ps:?}");
}

/// Live "qa5 booleans": Union Part 1 + Part 2 is one part of 9178.097 mm³
/// keeping the first pick's id, name and colour, and the old Part 3 is then
/// "Part 2"; Subtract (tools Part 2, targets Part 1) leaves Part 1 7607.301;
/// Intersect makes a new part (new id and colour) of 392.699.
#[test]
fn boolean_results_and_names_as_live() {
    let (mut t, [p1, p2, p3]) = qa5_bool();
    let color = |r: &RegenResult, id: &BodyId| r.context.bodies.iter().find(|b| b.id == *id).map(|b| b.color);
    let c1 = color(&t.ok(), &p1);
    let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p2.clone())]))]);
    let r = t.ok();
    let ps = parts(&r);
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert_eq!((ps[0].0.clone(), ps[0].1.as_str()), (p1.clone(), "Part 1"));
    // (Within 1e-6 of it: the pin's seam moved to its corner on the block's edge leaves the volume integral, to 1e-7
    // by its own measure, 2.8e-7 off; the shape's exact, mass properties' 1e-12 integral reads 9178.0972451.)
    assert!((ps[0].2 / 9178.097245 - 1.0).abs() < 1e-6, "{ps:?}");
    assert_eq!(color(&r, &p1), c1);
    assert_eq!((ps[1].0.clone(), ps[1].1.as_str()), (p3.clone(), "Part 2"), "the old Part 3 renumbers");
    t.ps.features.retain(|f| f.id != u);

    let s = t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("tools", q(vec![Reference::Body(p2.clone())])), ("targets", q(vec![Reference::Body(p1.clone())]))]);
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert!((ps.iter().find(|p| p.0 == p1).unwrap().2 - 7607.300919).abs() < 1e-4, "{ps:?}");
    t.ps.features.retain(|f| f.id != s);

    t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p2.clone())]))]);
    let r = t.ok();
    let ps = parts(&r);
    assert_eq!(ps.len(), 2, "{ps:?}");
    let new = ps.iter().find(|p| p.0 != p3).unwrap();
    assert!(new.0 != p1 && new.0 != p2, "a new part: {ps:?}");
    assert!((new.2 - 392.699082).abs() < 1e-4, "{ps:?}");
    assert_ne!(color(&r, &new.0), c1, "with a new colour");
}

/// Intersect ignores Targets, left hidden from a Subtract before (live ev1212-bool-subtract-targets-then-intersect
/// s18): one tool with Part 1 in Targets fails as one part does; the same with two tools intersects them.
#[test]
fn intersect_ignores_subtracts_targets() {
    let (mut t, [p1, p2, _]) = qa5_bool();
    let one = t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![Reference::Body(p2.clone())])), ("targets", q(vec![Reference::Body(p1.clone())]))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|x| x.id == one).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Need at least two parts or surfaces for a Boolean operation.")));
    t.ps.features.retain(|f| f.id != one);
    t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p2.clone())])), ("targets", q(vec![Reference::Body(p1.clone())]))]);
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert!(ps.iter().any(|p| (p.2 - 392.699082).abs() < 1e-4), "{ps:?}");
}

/// Live appearance-1123 Q5 Subtract: the tool's faces left in the target are the Boolean's (the target's colour, not
/// the tool's face or feature appearances); a studio saved before (ScopeRule < 20) keeps the tool's names.
#[test]
fn subtract_cut_faces_are_the_booleans() {
    for legacy in [false, true] {
        let (mut t, [p1, p2, _]) = qa5_bool();
        // (As on load: set before the studio's first regeneration, a cached context keeps the flag it was made with.)
        (t.ps.legacy_cut_face_names, t.reg) = (legacy, Regenerator::new());
        let s = t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("tools", q(vec![Reference::Body(p2.clone())])), ("targets", q(vec![Reference::Body(p1.clone())]))]);
        let r = t.ok();
        let target = r.context.bodies.iter().find(|b| b.id == p1).expect("the target");
        let creators: Vec<_> = target.faces.iter().filter_map(|n| n.creator()).collect();
        assert_eq!(creators.contains(&s), !legacy, "{creators:?}");
        assert_eq!(creators.contains(&p2.feature), legacy, "{creators:?}");
    }
}

/// Live NAME2 / BOOL2 ("qa5 booleans"): a union keeps the first-picked
/// part's id and colour (the pin picked first); Intersect with ☑ Keep tools
/// keeps all three parts and adds the common volume as a new part, last.
#[test]
fn union_pick_order_and_intersect_keep_tools() {
    let (mut t, [p1, p2, p3]) = qa5_bool();
    let color = |r: &RegenResult, id: &BodyId| r.context.bodies.iter().find(|b| b.id == *id).map(|b| b.color);
    let c2 = color(&t.ok(), &p2);
    let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p2.clone()), Reference::Body(p1.clone())]))]);
    let r = t.ok();
    let ps = parts(&r);
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert!(ps.iter().any(|p| p.0 == p2 && (p.2 / 9178.097245 - 1.0).abs() < 1e-6), "the pin's id holds the union: {ps:?}");
    assert_eq!(color(&r, &p2), c2);
    t.ps.features.retain(|f| f.id != u);

    t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p2.clone())])), ("keepTools", b(true))]);
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 4, "{ps:?}");
    assert_eq!(ps[..3].iter().map(|p| p.0.clone()).collect::<Vec<_>>(), [p1, p2, p3], "the tools stay: {ps:?}");
    assert!((ps[3].2 - 392.699082).abs() < 1e-4 && ps[3].1 == "Part 4", "{ps:?}");
}

/// Union with ☑ Keep tools (live: asm-hand-drill-pinslot's Gear 5 Connector studio, two Spur gears united, three parts
/// after it): the union is a new part, last ("Part 4", its own colour), and the tools stay as they were, so a later
/// Delete part of the tools leaves it.
#[test]
fn union_keep_tools_makes_a_new_part() {
    let (mut t, [p1, p2, p3]) = qa5_bool();
    let before = parts(&t.ok());
    t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p2.clone()), Reference::Body(p1.clone())])), ("keepTools", b(true))]);
    let r = t.ok();
    let ps = parts(&r);
    assert_eq!(ps.len(), 4, "{ps:?}");
    assert_eq!(ps[..3], before[..], "the tools stay: {ps:?}");
    assert!((ps[3].2 - 9178.097245).abs() < 1e-4 && ps[3].1 == "Part 4" && ![p1.clone(), p2.clone(), p3].contains(&ps[3].0), "{ps:?}");
    let color = |id: &BodyId| r.context.bodies.iter().find(|b| b.id == *id).map(|b| b.color);
    assert_ne!(color(&ps[3].0), color(&p2), "its own colour");
    t.add("deleteBodies", &[("entities", q(vec![Reference::Body(p1), Reference::Body(p2)]))]);
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 2, "{ps:?}");
    assert!(ps.iter().any(|p| (p.2 - 9178.097245).abs() < 1e-4), "the union stays: {ps:?}");
}

/// Union with ☑ Keep tools of parts some apart (live bu486-union-apart-l: four parts, two touching, five after it): the
/// touching ones' union is the one new part; a part apart from the rest isn't copied.
#[test]
fn union_keep_tools_copies_no_part_apart() {
    let (mut t, [p1, p2, p3]) = qa5_bool();
    let before = parts(&t.ok());
    t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p1), Reference::Body(p2), Reference::Body(p3)])), ("keepTools", b(true))]);
    let ps = parts(&t.ok());
    assert_eq!(ps.len(), 4, "{ps:?}");
    assert_eq!(ps[..3], before[..], "the tools stay: {ps:?}");
    assert!((ps[3].2 - 9178.097245).abs() < 1e-4, "{ps:?}");
}

/// Intersect of two parts that don't touch (Part 1 and Part 3): with ☑ Keep tools nothing changes (qa5 INT2);
/// without it both parts go, with no message (live errors-1123 intersect-no-overlap).
#[test]
fn intersect_of_parts_apart_makes_nothing() {
    for keep in [true, false] {
        let (mut t, [p1, p2, p3]) = qa5_bool();
        let before = parts(&t.ok());
        let f = t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p3.clone())])), ("keepTools", b(keep))]);
        let r = t.regen();
        let ps = parts(&r);
        let ids: Vec<_> = ps.iter().map(|p| p.0.clone()).collect();
        if keep {
            assert_eq!(ids, before.iter().map(|p| p.0.clone()).collect::<Vec<_>>());
        } else {
            assert_eq!(ids, vec![p2.clone()], "{ps:?}");
            assert_eq!(r.display.features.iter().find(|x| x.id == f).unwrap().message, None);
        }
    }
}

/// qa BOOL-TOUCH-INFO: Intersect of two blocks that only touch face to
/// face: both parts go (live), Info "The parts either do not intersect or
/// are totally contained."; ☑ Keep tools keeps them.
#[test]
fn intersect_of_parts_touching_face_to_face_deletes_both() {
    for keep in [false, true] {
        let mut t = T::new();
        t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
        t.block(0.02, 0.0, 0.04, 0.02, "10 mm");
        let ids: Vec<BodyId> = t.ok().context.bodies.iter().map(|b| b.id.clone()).collect();
        assert_eq!(ids.len(), 2);
        let f = t.add("booleanBodies", &[("operationType", en("INTERSECTION")), ("tools", q(ids.iter().cloned().map(Reference::Body).collect())), ("keepTools", b(keep))]);
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == f).unwrap();
        assert_eq!(st.message.as_deref(), Some("The parts either do not intersect or are totally contained."), "keep {keep}");
        assert_eq!(parts(&r).len(), if keep { 2 } else { 0 }, "keep {keep}");
    }
}

/// Live "fail preview 2": Fillet 1 (2 mm on the top front edge of a
/// 40 x 30 x 20 mm block) edited to 50 mm regenerates OK in Onshape, the
/// volume going from 24000 to 7458.6158 mm³ (wider than both faces: the
/// block cut by the ball's sweep).
#[test]
fn fillet_wider_than_its_faces_regenerates_like_onshape() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.04, 0.03, "20 mm");
    let r = t.ok();
    let edge = edge_near(&r.context.bodies[0], DVec3::new(0.02, 0.0, 0.02));
    let fillet = t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("2 mm"))]);
    t.ok();
    t.set(fillet, "radius", e("50 mm"));
    let r = t.ok();
    let v = total_volume(&r.context) * 1e9;
    assert!((v - 7458.6158).abs() < 1e-3, "{v}");
    assert_eq!(r.context.bodies.iter().filter(|b| b.kind == BodyKind::Solid).count(), 1);
}

/// Live (qa4 round 5 v3 s8, REORDER-INVALID / ERR-MISSING-REGION): an
/// Extrude moved above its sketch (its region now missing) fails with its
/// own empty-input message and one missing selection.
#[test]
fn extrude_above_its_sketch_misses_its_region() {
    let mut t = T::new();
    let (s, x) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let i = t.ps.features.iter().position(|f| f.id == x).unwrap();
    let f = t.ps.features.remove(i);
    let j = t.ps.features.iter().position(|g| g.id == s).unwrap();
    t.ps.features.insert(j, f);
    let r = t.regen();
    let st = r.display.features.iter().find(|st| st.id == x).unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Select face or sketch region to extrude."));
    assert_eq!(st.missing, 1);
    assert_eq!(noshape_model::regen::missing_text(st.missing), "1 missing selection");
}

/// Live ("(7) Dragging feature rows", REORDER-MISSING-MSG): a Transform moved above the feature that made its part
/// fails like an empty one (its own empty-selection message, not "Cannot resolve entities.") with one missing
/// selection.
#[test]
fn transform_above_its_part_misses_its_part() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let part = BodyId { feature: x, index: 0 };
    let tr = t.add("transform", &[("entities", q(vec![Reference::Body(part)]))]);
    let empty = t.add("transform", &[]);
    let r = t.regen();
    let empty_msg = r.display.features.iter().find(|st| st.id == empty).unwrap().message.clone();
    assert!(empty_msg.is_some(), "an empty Transform fails");
    // Move the Transform to the top of the list.
    let i = t.ps.features.iter().position(|f| f.id == tr).unwrap();
    let f = t.ps.features.remove(i);
    t.ps.features.insert(0, f);
    let r = t.regen();
    let st = r.display.features.iter().find(|st| st.id == tr).unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message, empty_msg);
    assert_eq!(st.missing, 1);
}

/// Live USER-FLOW-3 s471: a Boolean whose tool's feature is deleted fails with its own message and one missing
/// selection.
#[test]
fn boolean_tool_of_deleted_feature_is_missing() {
    let (mut t, [p1, p2, _]) = qa5_bool();
    let b = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(vec![Reference::Body(p1.clone()), Reference::Body(p2.clone())]))]);
    t.ok();
    t.ps.features.retain(|f| f.id != p2.feature);
    let r = t.regen();
    let st = r.display.features.iter().find(|x| x.id == b).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Need at least two parts or surfaces for a Boolean operation.")));
    assert_eq!(noshape_model::regen::missing_text(st.missing), "1 missing selection");
}

/// Live ("(7) Dragging feature rows"): a Chamfer dragged above the Extrude its edge comes from fails with its own
/// empty-selection message and "1 missing selection" (with the row's warning triangle); so does a Fillet whose edge
/// an earlier fillet consumed (live L20, "Fillet R7 z did not regenerate properly: Select edges or faces to fillet.
/// 1 missing selection").
#[test]
fn a_feature_above_the_one_that_made_its_edge_misses_its_edge() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.03, "20 mm");
    let r = t.ok();
    let edge = edge_near(&r.context.bodies[0], DVec3::new(0.02, 0.0, 0.02));
    let fillet = t.add("fillet", &[("entities", q(vec![edge.clone()])), ("radius", e("2 mm"))]);
    let again = t.add("fillet", &[("entities", q(vec![edge])), ("radius", e("1 mm"))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|st| st.id == again).unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Select edges or faces to fillet."));
    assert_eq!(st.missing, 1);
    // The first fillet moved above the Extrude.
    let i = t.ps.features.iter().position(|f| f.id == fillet).unwrap();
    let f = t.ps.features.remove(i);
    let j = t.ps.features.iter().position(|g| g.id == x).unwrap();
    t.ps.features.insert(j, f);
    let r = t.regen();
    let st = r.display.features.iter().find(|st| st.id == fillet).unwrap();
    assert_eq!(st.status, FeatureStatus::Error);
    assert_eq!(st.message.as_deref(), Some("Select edges or faces to fillet."));
    assert_eq!(st.missing, 1);
    // The second one now finds its edge.
    assert_eq!(r.display.features.iter().find(|st| st.id == again).unwrap().status, FeatureStatus::Ok);
}


/// Live evaluates only the parameters the dialog shows: an Extrude on Blind whose hidden Up to face still holds a
/// deleted feature's face reads Ok, no missing selection (hat15 "SSD pad 45° feet", 0.4.89); on Up to face it is one.
#[test]
fn a_stale_up_to_face_pick_under_blind_is_no_missing_selection() {
    let mut t = T::new();
    let (sb, xb) = t.block(0.05, 0.0, 0.07, 0.02, "10 mm");
    let (_, xc) = t.block(0.0, 0.0, 0.02, 0.02, "10 mm");
    let r = t.ok();
    let b = r.context.bodies.iter().find(|b| b.id.feature == xb).unwrap();
    t.set(xc, "endBoundEntityFace", q(vec![Reference::Face((*b.faces[0]).clone())]));
    t.ps.features.retain(|f| f.id != xb && f.id != sb);
    let r = t.regen();
    let st = r.display.features.iter().find(|st| st.id == xc).unwrap();
    assert_eq!(st.status, FeatureStatus::Ok);
    assert_eq!(st.missing, 0);
    t.set(xc, "endBound", en("UP_TO_SURFACE"));
    let r = t.regen();
    assert_eq!(r.display.features.iter().find(|st| st.id == xc).unwrap().missing, 1);
}

/// Live ("psui (2026-10-28, P1) feature list: a sketch whose plane face is gone"): a sketch on the block's top face
/// dragged above the Extrude that makes the face fails with "Select a sketch plane." and one missing selection.
#[test]
fn a_sketch_above_the_extrude_of_its_face_misses_its_plane() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.04, "10 mm");
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    let top = part
        .shape
        .faces()
        .iter()
        .enumerate()
        .find(|(_, f)| (f.centroid().unwrap().z - 0.01).abs() < 1e-6)
        .map(|(i, _)| Reference::Face((*part.faces[i]).clone()))
        .expect("top face");
    let s2 = t.sketch(top, rect(0.01, 0.01, 0.02, 0.02));
    let st = |r: &RegenResult| r.display.features.iter().find(|st| st.id == s2).unwrap().clone();
    assert_eq!(st(&t.regen()).status, FeatureStatus::Ok);
    let i = t.ps.features.iter().position(|f| f.id == s2).unwrap();
    let f = t.ps.features.remove(i);
    let j = t.ps.features.iter().position(|g| g.id == x).unwrap();
    t.ps.features.insert(j, f);
    let s = st(&t.regen());
    assert_eq!(s.status, FeatureStatus::Error);
    assert_eq!(s.message.as_deref(), Some("Select a sketch plane."));
    assert_eq!(s.missing, 1);
}

/// Live (B387 er387-sketch-ref-gone): with the Extrude that makes its face deleted, a sketch on the block's top face
/// fails with "Select a sketch plane." and one missing selection, not on the face's old plane.
#[test]
fn a_sketch_on_a_deleted_extrudes_face_misses_its_plane() {
    let mut t = T::new();
    let (_, x) = t.block(0.0, 0.0, 0.04, 0.04, "10 mm");
    let r = t.ok();
    let part = r.context.bodies[0].clone();
    let top = part
        .shape
        .faces()
        .iter()
        .enumerate()
        .find(|(_, f)| (f.centroid().unwrap().z - 0.01).abs() < 1e-6)
        .map(|(i, _)| Reference::Face((*part.faces[i]).clone()))
        .expect("top face");
    let s2 = t.sketch(top, rect(0.01, 0.01, 0.02, 0.02));
    let st = |r: &RegenResult| r.display.features.iter().find(|st| st.id == s2).unwrap().clone();
    assert_eq!(st(&t.regen()).status, FeatureStatus::Ok);
    t.ps.features.retain(|f| f.id != x);
    let r = t.regen();
    let s = st(&r);
    assert_eq!(s.status, FeatureStatus::Error);
    assert_eq!(s.message.as_deref(), Some("Select a sketch plane."));
    assert_eq!(s.missing, 1);
    assert!(r.context.bodies.iter().all(|b| b.kind != BodyKind::Solid), "no parts left");
}

/// A counterbored hole on a bore already there (asm-infento-subs' 1dc32b Hole 2, live OK): its Ø1 axis meets nothing,
/// its Ø12 counterbore cuts the bore's mouth. A 100 × 50 × 25 block with a Ø6 hole through it, then a Ø1 hole 9 mm
/// deep with a Ø12 × 4 counterbore on the same axis: the ring around the bore removed.
#[test]
fn a_counterbored_hole_on_a_bore_already_there_cuts_its_counterbore() {
    let mut t = T::new();
    t.block(0.0, 0.0, 0.1, 0.05, "25 mm");
    let pl = t.top_plane("25 mm");
    let at = |sk: &mut noshape_sketch::Sketch| sk.add_point(DVec2::new(0.05, 0.025));
    let mut sk = noshape_sketch::Sketch::new();
    let p = at(&mut sk);
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("styleV2", en("SIMPLE")), ("endStyleV2", en("THROUGH")), ("holeDiameterV3", e("6 mm"))]);
    let before = t.ok().context.bodies[0].shape.volume().unwrap();
    let mut sk = noshape_sketch::Sketch::new();
    let p = at(&mut sk);
    let s = t.sketch(Reference::FeaturePlane(pl), sk);
    let h = t.add("hole", &[("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("styleV2", en("C_BORE")), ("endStyleV2", en("BLIND")), ("holeDiameterV3", e("1 mm")), ("holeDepthV3", e("9 mm")), ("cBoreDiameterV3", e("12 mm")), ("cBoreDepthV3", e("4 mm"))]);
    let res = t.regen();
    let st = res.display.features.iter().find(|x| x.id == h).unwrap();
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    let removed = (before - res.context.bodies[0].shape.volume().unwrap()) * 1e9;
    let ring = std::f64::consts::PI * (36.0 - 9.0) * 4.0;
    assert!((removed - ring).abs() < 1e-3, "{removed} mm³, the ring {ring}");
}

/// psui DEPTH-EXTRUDE-UP-TO-PART-OVERLAP (live depth batch 1 extrude-up-to-part-overlap-ok, geometry live 11-27): a
/// 40 × 30 × 10 block and a 20 × 10 × 15 one standing in its right edge; the first's top face extruded New up to the
/// second: live makes a third part of the face's run through the second only (x 30..40, y 10..20, z 10..15, 500 mm³).
/// Ours failed ("Failed to extrude selections, check input.").
#[test]
fn up_to_a_part_standing_in_some_of_the_face_makes_its_run_through_the_part() {
    let mut t = T::new();
    let (_, x1) = t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let (_, x2) = t.block(0.03, 0.01, 0.05, 0.02, "15 mm");
    let r = t.ok();
    let p1 = r.context.bodies.iter().find(|b| b.id.feature == x1).unwrap();
    let top = p1.shape.faces().iter().position(|f| (f.centroid().unwrap().z - 0.01).abs() < 1e-9).expect("top face");
    let p2 = r.context.bodies.iter().find(|b| b.id.feature == x2).unwrap();
    let up = t.add("extrude", &[("entities", q(vec![Reference::Face((*p1.faces[top]).clone())])), ("operationType", en("NEW")), ("endBound", en("UP_TO_BODY")), ("endBoundEntityBody", q(vec![Reference::Body(p2.id.clone())]))]);
    let r = t.ok();
    assert_eq!(r.context.bodies.len(), 3);
    let p3 = r.context.bodies.iter().find(|b| b.id.feature == up).expect("Part 3");
    let (v, bb) = (p3.shape.volume().unwrap(), p3.shape.bounding_box(false).unwrap());
    let box_near = |a: DVec3, b: DVec3| (a - b).abs().max_element() < 1e-6;
    assert!(near(v, 0.01 * 0.01 * 0.005, 1e-6) && box_near(bb.min, DVec3::new(0.03, 0.01, 0.01)) && box_near(bb.max, DVec3::new(0.04, 0.02, 0.015)), "{v} {bb:?}");
    assert_eq!(p3.shape.faces().len(), 6);
}

/// The same with the second block at z 12..15, a gap over the face: live fails (EXTRUDE_FAILED, 11-27).
#[test]
fn up_to_a_part_over_some_of_the_face_with_a_gap_fails() {
    let mut t = T::new();
    let (_, x1) = t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let (_, x2) = t.block(0.03, 0.01, 0.05, 0.02, "3 mm");
    t.set(x2, "startOffset", b(true));
    t.set(x2, "startOffsetBound", en("BLIND"));
    t.set(x2, "startOffsetDistance", e("12 mm"));
    let r = t.ok();
    let p1 = r.context.bodies.iter().find(|b| b.id.feature == x1).unwrap();
    let top = p1.shape.faces().iter().position(|f| (f.centroid().unwrap().z - 0.01).abs() < 1e-9).expect("top face");
    let p2 = r.context.bodies.iter().find(|b| b.id.feature == x2).unwrap();
    assert!((p2.shape.bounding_box(false).unwrap().min.z - 0.012).abs() < 1e-6, "the second block from z 12");
    let up = t.add("extrude", &[("entities", q(vec![Reference::Face((*p1.faces[top]).clone())])), ("operationType", en("NEW")), ("endBound", en("UP_TO_BODY")), ("endBoundEntityBody", q(vec![Reference::Body(p2.id.clone())]))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|f| f.id == up).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Failed to extrude selections, check input.")));
}

/// Live ut460-face s28 / ut460-part s31: Part 2's top face extruded up to Part 1's right face (parallel to the extrude)
/// or up to Part 1 (not in its path) fails with Merge scope in error, not the faces' field.
#[test]
fn up_to_a_face_or_part_out_of_reach_faults_merge_scope() {
    let mut t = T::new();
    let (_, x1) = t.block(0.0, 0.0, 0.04, 0.04, "20 mm");
    let (_, x2) = t.block(0.06, 0.0, 0.08, 0.02, "10 mm");
    let r = t.ok();
    let p1 = r.context.bodies.iter().find(|b| b.id.feature == x1).unwrap();
    let right = p1.shape.faces().iter().position(|f| (f.centroid().unwrap().x - 0.04).abs() < 1e-9).expect("right face");
    let p2 = r.context.bodies.iter().find(|b| b.id.feature == x2).unwrap();
    let top = p2.shape.faces().iter().position(|f| (f.centroid().unwrap().z - 0.01).abs() < 1e-9).expect("top face");
    let entities = q(vec![Reference::Face((*p2.faces[top]).clone())]);
    let ends = [("UP_TO_SURFACE", "endBoundEntityFace", Reference::Face((*p1.faces[right]).clone())), ("UP_TO_BODY", "endBoundEntityBody", Reference::Body(p1.id.clone()))];
    for (bound, field, target) in ends {
        let up = t.add("extrude", &[("entities", entities.clone()), ("operationType", en("ADD")), ("endBound", en(bound)), (field, q(vec![target]))]);
        let r = t.regen();
        let st = r.display.features.iter().find(|f| f.id == up).unwrap();
        assert_eq!((st.status, st.message.as_deref(), &st.faulty[..]), (FeatureStatus::Error, Some("Failed to extrude selections, check input."), &["booleanScope".to_string()][..]), "{bound}");
        t.ps.features.retain(|f| f.id != up);
    }
}

/// psui DEPTH-PATTERN-REMOVE-OWN-PART (live depth batch 2 mistake-linear-pattern-remove-own-part): a block, a Linear
/// pattern of it (its only part), Remove, ☑ Merge with all: live's pattern is in error "No merge scope selected." (std
/// subfeatureToolsTargets: the merge scope less the seeds); ours cut the copy out of the block.
#[test]
fn a_remove_pattern_of_the_only_part_has_no_merge_scope() {
    let mut t = T::new();
    let (_, x1) = t.block(0.0, 0.0, 0.04, 0.03, "10 mm");
    let r = t.ok();
    let part = Reference::Body(r.context.bodies.iter().find(|b| b.id.feature == x1).unwrap().id.clone());
    let p = t.add("linearPattern", &[("patternType", en("PART")), ("entities", q(vec![part])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("20 mm")), ("instanceCount", e("2")), ("operationType", en("REMOVE")), ("defaultScope", b(true))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|f| f.id == p).unwrap();
    assert_eq!((st.status, st.message.as_deref(), st.faulty.clone()), (FeatureStatus::Error, Some("No merge scope selected."), vec!["booleanScope".to_string()]));
    assert!(near(total_volume(&r.context), 0.04 * 0.03 * 0.01, 1e-9), "the block as it was");
}

/// A feature comes out the same after another like it was built and deleted as in a fresh session: the late decline of
/// noshape's Boolean in the deleted one once sent the next one's cut to OCCT's (c2-config-parts-linear-rail's 1 mm
/// fillet, refused until the document was opened again).
#[test]
fn a_deleted_feature_leaves_the_next_ones_boolean_alone() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kernel/tests/data/booleans");
    let c = noshape_kernel::bool_corpus::load(&dir, "951b506a4120e56c").expect("a recorded cut");
    let solids: Vec<_> = c.objects.iter().chain(&c.tools).flat_map(|s| s.solids()).collect();
    let brep = String::from_utf8(noshape_kernel::Shape::compound(&solids).to_brep_bytes().unwrap()).unwrap();
    let mut t = T::new();
    t.add("importForeign", &[("blobData", ParamValue::Text(brep))]);
    let r = t.ok();
    let bodies: Vec<Reference> = r.context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
    assert_eq!(bodies.len(), 1 + c.tools.iter().map(|t| t.solids().len()).sum::<usize>());
    let mut cut = || {
        let f = t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("tools", q(bodies[1..].to_vec())), ("targets", q(bodies[..1].to_vec()))]);
        let r = t.ok();
        t.ps.features.retain(|g| g.id != f);
        (noshape_kernel::last_rust_decline(), r.context.bodies[0].shape.volume().unwrap())
    };
    let (first, again) = (cut(), cut());
    assert_eq!(first.0, "a seam off a ruling");
    assert_eq!(first, again);
}
