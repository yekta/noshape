//! Batch C features: sheet metal Jog, Form, Corner, Sheet metal loft, Wrap,
//! Isocline, Constrained surface and Derived placement.

use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, FeatureId, Reference};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sheetmetal::{FlatPattern, flat_pattern_for};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};
use std::f64::consts::PI;

struct Studio {
    ps: PartStudio,
    units: UnitPrefs,
    reg: Regenerator,
    opts: RegenOptions,
}

fn expr(s: &str) -> ParamValue {
    ParamValue::Expr(ExprValue::new(s))
}

fn en(s: &str) -> ParamValue {
    ParamValue::Enum(s.into())
}

fn q(r: Reference) -> ParamValue {
    ParamValue::Query(vec![r])
}

impl Studio {
    fn new() -> Self {
        // Sheet metal runs by std, as in the app (the host's natives).
        noshape_model::custom::register();
        Self { ps: PartStudio::new(), units: UnitPrefs::default(), reg: Regenerator::new(), opts: RegenOptions::default() }
    }

    fn regen(&mut self) -> RegenResult {
        self.reg.regenerate(&self.ps, &ConfigValues::default(), &self.units, &self.opts)
    }

    fn add(&mut self, ty: &str, set: impl FnOnce(&mut ParamValues)) -> FeatureId {
        let mut f = self.ps.new_feature(ty, &self.units).unwrap_or_else(|| panic!("unknown feature {ty}"));
        set(&mut f.params);
        // A connector's owner as the dialog fills it.
        if ty == "mateConnector" && f.params.bool("allowOwnerEntity") && f.params.query("ownerPart").is_empty()
            && let Some(origin) = f.params.query("originQuery").first().cloned()
            && let Some(o) = noshape_model::regen::features::refgeom::connector_owner(&self.regen().display, &origin)
        {
            f.params.set("ownerPart", ParamValue::Query(vec![Reference::Body(o)]));
        }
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

    /// Regenerate and assert every feature succeeded (warnings allowed).
    fn ok(&mut self) -> RegenResult {
        let r = self.regen();
        for (f, s) in self.ps.features.iter().zip(&r.display.features) {
            // With std's FeatureScript notices (std-run features: the failing call's stack).
            assert!(
                matches!(s.status, FeatureStatus::Ok | FeatureStatus::Warning | FeatureStatus::Info),
                "{} ({}) failed: {:?} {:?}",
                f.name,
                f.type_id,
                s.message,
                noshape_model::custom::run::output_of(f.id).map(|o| o.notices)
            );
        }
        r
    }

    fn last_status(&mut self) -> (FeatureStatus, String) {
        let r = self.regen();
        let s = r.display.features.last().unwrap();
        (s.status, s.message.clone().unwrap_or_default())
    }

    fn region(&mut self, sketch: FeatureId) -> Reference {
        let r = self.regen();
        let sk = r.display.sketches.iter().find(|s| s.feature == sketch).expect("sketch");
        let key = sk.regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
        Reference::SketchRegion { sketch, key }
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

fn face_at(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    for (i, f) in b.shape.faces().iter().enumerate() {
        if (f.centroid().unwrap() - p).length() < 1e-7 {
            return Reference::Face((*b.faces[i]).clone());
        }
    }
    panic!("no face at {p:?}");
}

fn flat(r: &RegenResult, bi: usize) -> FlatPattern {
    flat_pattern_for(&r.context, &r.context.bodies[bi].id).expect("flat pattern")
}

fn volume(r: &RegenResult, bi: usize) -> f64 {
    r.context.bodies[bi].shape.volume().unwrap()
}

fn cylinder_radii(r: &RegenResult, bi: usize) -> Vec<f64> {
    let faces = r.context.bodies[bi].shape.faces();
    faces.iter().filter_map(|f| match f.face_surface().unwrap() {
        noshape_kernel::Surface::Cylinder { radius, .. } => Some(radius),
        _ => None,
    }).collect()
}

fn sorted_size(f: &FlatPattern) -> (f64, f64) {
    let s = f.size();
    (s.x.max(s.y), s.x.min(s.y))
}

fn set_model(p: &mut ParamValues, t: &str, r: &str) {
    p.set("thickness", expr(t));
    p.set("radius", expr(r));
    p.set("kFactor", expr("0.45"));
}

/// Thickened 100 x 40 x 2 mm plate on the Top plane (z from 0 to 2 mm).
fn plate() -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 40.0), (0.0, 40.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", q(region));
        set_model(p, "2 mm", "3 mm");
    });
    s
}

/// Jog of the plate along x = 60 mm (the side with the face center is held).
fn jogged(set: impl FnOnce(&mut ParamValues)) -> Studio {
    let mut s = plate();
    let mut sk = noshape_sketch::Sketch::new();
    let line = polyline(&mut sk, &[(60.0, -10.0), (60.0, 50.0)], false);
    let lid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalJog", move |p| {
        p.set("bendReference", entities(lid, &line));
        p.set("face", q(top));
        p.set("bendAngle", expr("90 deg"));
        p.set("bendOffset", expr("15 mm"));
        p.set("bendOffsetAnchor", en("NOMINAL"));
        set(p);
    });
    s
}

#[test]
fn jog_offsets_wall_and_keeps_flat_length() {
    let mut s = jogged(|_| {});
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    // Two bends (inner radius 3, outer 5) between the held, middle and jogged walls.
    let mut radii = cylinder_radii(&r, 0);
    radii.sort_by(f64::total_cmp);
    assert_eq!(radii.len(), 4, "{radii:?}");
    assert!(radii.iter().zip([3.0, 3.0, 5.0, 5.0]).all(|(&a, b)| near(a, mm(b), 1e-9)), "{radii:?}");
    let (t, k) = (mm(2.0), 0.45);
    // Flat pattern: preserve material keeps the original length.
    let fp = flat(&r, 0);
    let (len, width) = sorted_size(&fp);
    assert!(near(len, mm(100.0), 1e-7), "jog flat length {len}");
    assert!(near(width, mm(40.0), 1e-9));
    assert_eq!(fp.bend_lines.len(), 2);
    assert!(fp.warnings.is_empty(), "{:?}", fp.warnings);
    // Folded: the far wall is offset by the jog (nominal 15 mm).
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(2.0) + mm(15.0), 1e-6), "{bb:?}");
    // Volume: bends are full annular sectors; the flat strip they replace has
    // the developed length (K factor), so V = flat volume + 2 * theta * T^2 * W * (0.5 - K).
    let w = mm(40.0);
    let expected = mm(100.0) * w * t + 2.0 * (PI / 2.0) * t * t * w * (0.5 - k);
    assert!(near(volume(&r, 0), expected, 1e-12), "volume {} vs {expected}", volume(&r, 0));

    // Offset anchors: inside adds the thickness.
    let mut s = jogged(|p| p.set("bendOffsetAnchor", en("INSIDE")));
    let r = s.ok();
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(2.0) + mm(17.0), 1e-6), "inside anchor {bb:?}");

    // Thickness bounding type: 5 x T = 10 mm nominal.
    let mut s = jogged(|p| {
        p.set("offsetType", en("THICKNESS"));
        p.set("thicknessFactor", expr("5"));
    });
    let r = s.ok();
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(12.0), 1e-6), "thickness factor {bb:?}");
}

#[test]
fn jog_preserve_material_off_and_errors() {
    let mut s = jogged(|p| p.set("preserveMaterial", ParamValue::Bool(false)));
    let r = s.ok();
    let (t, rad, k) = (mm(2.0), mm(3.0), 0.45);
    let ba = (PI / 2.0) * (rad + k * t);
    // Adjacent bends at 90 deg give 2R + T; the wall between = 15 - 8 = 7 mm.
    let wall = mm(15.0) - (2.0 * rad + t);
    // Far end stays at x = 100: folded extent along x unchanged.
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.x, mm(100.0), 1e-6), "far end moved: {bb:?}");
    let fp = flat(&r, 0);
    let (len, _) = sorted_size(&fp);
    // Material added = developed jog length - its horizontal extent.
    // Along the reference (top) side the jog spans R (bend 1, inner) + R + T (bend 2, outer).
    let horiz = 2.0 * rad + t;
    let extra = 2.0 * ba + wall - horiz;
    assert!(near(len, mm(100.0) + extra, 1e-6), "flat {len} vs {}", mm(100.0) + extra);

    // Too small an offset for 90° bends (std applyEditLogicForBendAngle): the angle drops to make the bends
    // adjacent, cos = 1 - 3 / (2R + T) = 5/8, with an Info.
    let mut s = jogged(|p| p.set("bendOffset", expr("3 mm")));
    let (st, msg) = s.last_status();
    assert_eq!((st, msg.as_str()), (FeatureStatus::Info, "Updating bend angle in order to accommodate the specified jog offset."));
    let r = s.ok();
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z - bb.min.z, mm(3.0) + t, 1e-6), "{bb:?}");
    // The two bends meet with no wall between: in the flat their zones follow each other, the plate's length kept
    // (they lay 0.73 mm over each other, the end wall laid out on its own).
    // Live (behaviours "skasm (11-14) reduced-angle jog flat"): 8014.3306 mm³, x 0 … 99.2588 mm.
    assert!(near(volume(&r, 0) * 1e9, 8014.3306, 1e-4), "volume {} mm³", volume(&r, 0) * 1e9);
    assert!(near(bb.max.x, mm(99.2588), 1e-6), "{bb:?}");
    let fp = flat(&r, 0);
    let (len, width) = sorted_size(&fp);
    assert!(near(len, mm(100.0), 1e-6) && near(width, mm(40.0), 1e-9), "flat {len} x {width}");
    assert!(near(fp.area(), mm(100.0) * mm(40.0), 1e-9), "flat area {}", fp.area());
}

/// Derived provider over pre-regenerated studios (tab id -> context).
struct Tabs(std::collections::HashMap<String, std::sync::Arc<noshape_model::regen::context::Context>>);

impl std::fmt::Debug for Tabs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tabs")
    }
}

impl noshape_model::regen::derived::DerivedProvider for Tabs {
    fn context(&self, tab: &str) -> Option<std::sync::Arc<noshape_model::regen::context::Context>> {
        self.0.get(tab).cloned()
    }
    fn version(&self, _tab: &str) -> u64 {
        1
    }
}

fn circle_sketch(s: &mut Studio, r_mm: f64) -> FeatureId {
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(r_mm));
    s.sketch(Reference::Plane(DatumPlane::Top), sk)
}

/// Form tool studio: a tube boss, radii 4 to 5, 3 mm high, rooted through
/// the 2 mm sheet (added; std Form registers only tools that intersect the
/// sheet), over a hole of radius 4 through the sheet (removed), tagged as a
/// form; `flat`: with a flat sketch on Top (the Tag's flatFormSketch): the
/// hole's circle (a tear) and a construction circle r 6 (an outline).
fn form_studio(tag: bool) -> std::sync::Arc<noshape_model::regen::context::Context> {
    form_studio_with(tag, false)
}

fn form_studio_with(tag: bool, flat: bool) -> std::sync::Arc<noshape_model::regen::context::Context> {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(5.0));
    sk.add_circle(DVec2::ZERO, mm(4.0));
    let a = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let ring = {
        let r = s.regen();
        let sk = r.display.sketches.iter().find(|x| x.feature == a).expect("sketch");
        let key = sk.regions.iter().min_by(|x, y| x.area.total_cmp(&y.area)).expect("region").key.clone();
        Reference::SketchRegion { sketch: a, key }
    };
    s.add("extrude", move |p| {
        p.set("entities", q(ring));
        p.set("depth", expr("3 mm"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionDepth", expr("2 mm"));
    });
    let b = circle_sketch(&mut s, 4.0);
    let rb = s.region(b);
    s.add("extrude", move |p| {
        p.set("entities", q(rb));
        p.set("depth", expr("5 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let profile = flat.then(|| {
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, mm(4.0));
        let outline = sk.add_circle(DVec2::ZERO, mm(6.0));
        sk.set_construction(outline, true).unwrap();
        s.sketch(Reference::Plane(DatumPlane::Top), sk)
    });
    if tag {
        let (add, rem) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
        s.add("tag", move |p| {
            p.set("tagPurpose", en("FORM"));
            p.set("positivePart", q(Reference::Body(add)));
            p.set("negativePart", q(Reference::Body(rem)));
            if let Some(f) = profile {
                p.set("flatFormSketch", q(Reference::Sketch(f)));
            }
        });
    }
    s.ok().context
}

/// Live tg110-form-add: a Form tag whose origin (made at the Origin) lies outside its part warns, naming Form origin
/// mate connector (std tag.fs's faultyParameters), the field the dialog then draws red.
#[test]
fn a_form_tags_origin_outside_its_part_warns_on_its_field() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(70.0), mm(10.0)), mm(5.0));
    let c = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let rc = s.region(c);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("10 mm"));
    });
    let part = s.ok().context.bodies[0].id.clone();
    s.add("tag", move |p| {
        p.set("tagPurpose", en("FORM"));
        p.set("positivePart", q(Reference::Body(part)));
    });
    let r = s.ok();
    let st = r.display.features.last().expect("the tag");
    assert_eq!((st.status, st.message.as_deref(), st.faulty.clone()), (FeatureStatus::Warning, Some("Form origin mate connector is outside the bounding box of parts to add and remove."), vec!["cSysMateConnector".to_string()]));
}

/// Live hm1225-tag-two-sketches: two sketches in a Form tag's Sketch for flat view are its error, naming that field
/// only, though the tag's origin also lies outside its part.
#[test]
fn a_form_tag_with_two_flat_sketches_asks_for_a_single_one() {
    let mut s = Studio::new();
    let mut sketches = Vec::new();
    for x in [70.0, 72.0] {
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(x), mm(10.0)), mm(5.0));
        sketches.push(s.sketch(Reference::Plane(DatumPlane::Top), sk));
    }
    let profile = s.region(sketches[0]);
    s.add("extrude", move |p| {
        p.set("entities", q(profile));
        p.set("depth", expr("10 mm"));
    });
    let part = s.ok().context.bodies[0].id.clone();
    s.add("tag", move |p| {
        p.set("tagPurpose", en("FORM"));
        p.set("positivePart", q(Reference::Body(part)));
        p.set("flatFormSketch", ParamValue::Query(sketches.into_iter().map(Reference::Sketch).collect()));
    });
    let r = s.regen();
    let st = r.display.features.last().expect("the tag");
    assert_eq!((st.status, st.message.as_deref(), st.faulty.clone()), (FeatureStatus::Error, Some("Select a single sketch feature."), vec!["flatFormSketch".to_string()]));
}

/// A form studio's own flat sketch (the Tag's "Sketch for flat view"): the
/// flat shows only it, its geometry a tear, its construction an outline,
/// centred on the form's point (live 1623's rule, on a user's studio).
#[test]
fn a_form_studios_flat_sketch_is_its_flat() {
    let mut s = plate();
    s.opts.derived = Some(std::sync::Arc::new(Tabs([("form".to_string(), form_studio_with(true, true))].into_iter().collect())));
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(mm(30.0), mm(20.0)));
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("2 mm"));
    });
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let top = face_at(&s.ok(), 0, DVec3::new(mm(50.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalFormed", move |p| {
        p.set("formPartStudio", ParamValue::Text("form".into()));
        p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: p1.0 }]));
        p.set("targetFaces", q(top));
    });
    let r = s.ok();
    let fp = flat(&r, 0);
    assert_eq!(fp.forms.len(), 1);
    let f = &fp.forms[0];
    let radius = |tear: bool| f.curves.iter().filter(|c| c.1 == tear).flat_map(|c| c.0.iter().map(|p| (*p - f.center).length())).fold(0.0, f64::max);
    assert!(f.loops.is_empty() && near(radius(true), mm(4.0), 1e-6) && near(radius(false), mm(6.0), 1e-6), "loops {}, tear r {}, outline r {}", f.loops.len(), radius(true), radius(false));
    // The form's sketch isn't shown in the Part Studio.
    let form_sketches: Vec<_> = r.display.sketches.iter().filter(|x| r.context.hidden_sketches.contains(&x.feature)).collect();
    assert!(!form_sketches.is_empty() && form_sketches.iter().all(|x| x.hidden), "{} form sketches", form_sketches.len());
}

#[test]
fn form_adds_and_cuts_and_shows_in_flat() {
    let mut s = plate();
    s.opts.derived = Some(std::sync::Arc::new(Tabs([("form".to_string(), form_studio(true))].into_iter().collect())));
    // Two locations on the top face.
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(mm(30.0), mm(20.0)));
    let p2 = sk.add_point(DVec2::new(mm(70.0), mm(20.0)));
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("2 mm"));
    });
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let r = s.ok();
    let v0 = volume(&r, 0);
    // The face the dialog's editing logic fills in for these locations (std formedEditLogic).
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalFormed", move |p| {
        p.set("formPartStudio", ParamValue::Text("form".into()));
        p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: p1.0 }, Reference::SketchEntity { sketch: sid, entity: p2.0 }]));
        p.set("targetFaces", q(top));
    });
    let r = s.ok();
    let t = mm(2.0);
    let expected = v0 + 2.0 * (PI * (mm(5.0).powi(2) - mm(4.0).powi(2)) * mm(3.0) - PI * mm(4.0).powi(2) * t);
    assert!(near(volume(&r, 0), expected, 1e-12), "form volume {} vs {expected}", volume(&r, 0));
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(5.0), 1e-6), "{bb:?}");
    // Flat: same outline as the plate, plus two form outlines with center marks.
    let fp = flat(&r, 0);
    assert!(near(fp.area(), mm(100.0) * mm(40.0), 1e-10), "flat area {}", fp.area());
    assert_eq!(fp.forms.len(), 2);
    for f in &fp.forms {
        assert!(!f.loops.is_empty());
        let l = &f.loops[0];
        let r_avg = l.iter().map(|p| (*p - f.center).length()).sum::<f64>() / l.len() as f64;
        assert!(near(r_avg, mm(5.0), 1e-5), "outline radius {r_avg}");
    }
    // Both stand out along +z: "up" when the flat is seen from +z (a
    // drawing's flat view draws up forms always, down ones with hidden lines).
    for f in &fp.forms {
        assert_eq!(f.up, fp.frame.normal.z > 0.0, "form direction vs the flat's viewing side {:?}", fp.frame.normal);
    }
    let g = fp.to_sheet_geometry();
    assert!(g.lines.iter().any(|l| l.style == noshape_model::drawing::sheet::LineStyle::Centerline));
    // Untagged studio: no form tools (std derive finds no Tag-marked parts).
    let mut s2 = plate();
    s2.opts.derived = Some(std::sync::Arc::new(Tabs([("form".to_string(), form_studio(false))].into_iter().collect())));
    let mut sk = noshape_sketch::Sketch::new();
    let p1 = sk.add_point(DVec2::new(mm(30.0), mm(20.0)));
    let pl = s2.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("2 mm"));
    });
    let sid = s2.sketch(Reference::FeaturePlane(pl), sk);
    let top = face_at(&s2.ok(), 0, DVec3::new(mm(50.0), mm(20.0), mm(2.0)));
    s2.add("sheetMetalFormed", move |p| {
        p.set("formPartStudio", ParamValue::Text("form".into()));
        p.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: p1.0 }]));
        p.set("targetFaces", q(top));
    });
    assert_eq!(
        s2.last_status(),
        (FeatureStatus::Error, "Failed to import form tools. Check configuration parameters and use Tag feature to mark the tool bodies.".to_string())
    );
    // Missing studio / location off the part.
    let mut s3 = plate();
    s3.add("sheetMetalFormed", |p| p.set("formPartStudio", ParamValue::Text("nope".into())));
    assert_eq!(s3.last_status().0, FeatureStatus::Error);
}

/// Live G34 c2: one Sheet metal model thickening two sketches' regions (a
/// plate on Top, a wall on Front touching its side) gives two parts, 8400
/// mm³, and no message (std's thicken took sketch regions the host didn't
/// call modifiable for in-context faces: "In-context faces are not
/// connected.").
#[test]
fn thickening_two_sketches_regions_reports_nothing() {
    let mut s = Studio::new();
    let mut a = noshape_sketch::Sketch::new();
    polyline(&mut a, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let a = s.sketch(Reference::Plane(DatumPlane::Top), a);
    let mut b = noshape_sketch::Sketch::new();
    polyline(&mut b, &[(0.0, 0.0), (60.0, 0.0), (60.0, 30.0), (0.0, 30.0)], true);
    let b = s.sketch(Reference::Plane(DatumPlane::Front), b);
    let (ra, rb) = (s.region(a), s.region(b));
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", ParamValue::Query(vec![ra, rb]));
        set_model(p, "2 mm", "2 mm");
    });
    assert_eq!(s.last_status(), (FeatureStatus::Ok, String::new()));
    let r = s.ok();
    let parts: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap() * 1e9).collect();
    assert!(parts.len() == 2 && near(parts.iter().sum::<f64>(), 8400.0, 1e-6), "{parts:?}");
}

/// Plate with flanges on two adjacent edges (x = 100 and y = 40), ripped at the corner.
fn two_flanges() -> Studio {
    let mut s = plate();
    let r = s.ok();
    let e1 = edge_mid(&r, DVec3::new(mm(100.0), mm(20.0), mm(2.0)));
    let e2 = edge_mid(&r, DVec3::new(mm(50.0), mm(40.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![e1, e2]));
        p.set("distance", expr("20 mm"));
    });
    s
}

fn edge_mid(r: &RegenResult, p: DVec3) -> Reference {
    let b = &r.context.bodies[0];
    for (i, e) in b.shape.edges().iter().enumerate() {
        let (a, c) = e.endpoints().unwrap();
        if ((a + c) * 0.5 - p).length() < 1e-7 {
            return Reference::Edge((*b.edges[i]).clone());
        }
    }
    panic!("no edge at {p:?}");
}

#[test]
fn corner_relief_cuts_folded_and_flat() {
    let mut s = two_flanges();
    let r = s.ok();
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap().clone();
    assert_eq!(data.bends.len(), 2, "two flange bends");
    let v0 = volume(&r, 0);
    let a0 = flat(&r, 0).area();
    // Vertex nearest to the corner of the two bends.
    let b = &data.bends[0];
    let corner = DVec3::new(mm(100.0), mm(40.0), mm(2.0));
    let _ = b;
    let body = &r.context.bodies[0];
    let mut best = (f64::INFINITY, 0usize);
    for (i, v) in body.shape.vertices().iter().enumerate() {
        let d = (v.vertex_point().unwrap() - corner).length();
        if d < best.0 {
            best = (d, i);
        }
    }
    let vref = Reference::Vertex((*body.vertices[best.1]).clone());
    s.add("sheetMetalCorner", move |p| {
        p.set("corner", q(vref));
        p.set("cornerStyle", en("SIZED_ROUND"));
        p.set("roundReliefDiameter", expr("12 mm"));
    });
    let r = s.ok();
    assert!(volume(&r, 0) < v0 - 1e-12, "relief removes material");
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Solid), 1);
    let fp = flat(&r, 0);
    assert!(fp.area() < a0 - 1e-8, "flat shows the relief: {} vs {a0}", fp.area());
    // A single bend end is not a corner.
    let mut s = plate();
    let r = s.ok();
    let e = edge_mid(&r, DVec3::new(mm(100.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| p.set("edges", ParamValue::Query(vec![e])));
    let r = s.ok();
    let body = &r.context.bodies[0];
    let v = body.shape.vertices().iter().position(|v| (v.vertex_point().unwrap() - DVec3::new(mm(100.0), mm(40.0), mm(2.0))).length() < mm(6.0)).unwrap();
    let vref = Reference::Vertex((*body.vertices[v]).clone());
    s.add("sheetMetalCorner", move |p| p.set("corner", q(vref)));
    let (st, msg) = s.last_status();
    assert_eq!(st, FeatureStatus::Error, "{msg}");
}

#[test]
fn sheet_metal_loft_hopper_flattens() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = polyline(&mut sk, &[(-40.0, -30.0), (40.0, -30.0), (40.0, 30.0), (-40.0, 30.0)], true);
    let s1 = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("50 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let b = polyline(&mut sk, &[(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)], true);
    let s2 = s.sketch(Reference::FeaturePlane(pl), sk);
    s.add("sheetMetalLoft", move |p| {
        p.set("profile1", entities(s1, &a));
        p.set("profile2", entities(s2, &b));
        set_model(p, "1 mm", "2 mm");
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Solid), 1);
    let data = r.context.sheet_metal.get(&r.context.bodies[0].id).unwrap();
    assert_eq!(data.walls.len(), 4);
    assert_eq!(data.bends.len(), 3, "three bends and one rip");
    assert_eq!(data.rips.len(), 1);
    // Facet areas of the reference surface (trapezoids).
    let slant_x = (mm(50.0).powi(2) + mm(15.0).powi(2)).sqrt();
    let slant_y = (mm(50.0).powi(2) + mm(20.0).powi(2)).sqrt();
    let facets = 2.0 * (mm(80.0) + mm(40.0)) * 0.5 * slant_x + 2.0 * (mm(60.0) + mm(30.0)) * 0.5 * slant_y;
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 3);
    assert!(fp.warnings.is_empty(), "{:?}", fp.warnings);
    assert!(fp.area() > facets * 0.9 && fp.area() < facets * 1.05, "flat area {} vs facets {facets}", fp.area());
}

#[test]
fn sheet_metal_loft_rectangle_to_triangle() {
    // Rectangle (4 sides) to triangle (3), dialog defaults (live, behaviours.md "fs (10-23 10:30)"): one part,
    // 49 faces (10 cylinders: 5 bends; 2 ruled bend ends where a bend meets a
    // profile at a slant), the seam a rip; the regen's evVolume 17452.918948
    // mm³ (request 1612; /massproperties under-reports spline faces).
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = polyline(&mut sk, &[(-40.0, -30.0), (40.0, -30.0), (40.0, 30.0), (-40.0, 30.0)], true);
    let s1 = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("50 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let b = polyline(&mut sk, &[(-20.0, -15.0), (20.0, -15.0), (0.0, 15.0)], true);
    let s2 = s.sketch(Reference::FeaturePlane(pl), sk);
    s.add("sheetMetalLoft", move |p| {
        p.set("profile1", entities(s1, &a));
        p.set("profile2", entities(s2, &b));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let v = volume(&r, 0) * 1e9;
    let radii = cylinder_radii(&r, 0);
    assert_eq!((r.context.bodies[0].faces.len(), radii.len()), (49, 10), "faces; volume {v}; radii {radii:?}");
    assert!(radii.iter().all(|&x| near(x, mm(2.3), 1e-9) || near(x, mm(3.9), 1e-9)), "{radii:?}");
    // Ours 17452.9223 (the two ruled ends are lofted through 35 sections).
    assert!(near(v, 17_452.918_948, 5e-3), "volume {v}");
    // The flat: five bend lines, its area the sheet's (volume / thickness,
    // less a little: the bends' neutral line, K 0.45, is under their middle;
    // 10885.5 mm², 2.6 % more while a 33.8° bend unfolded the wrong way),
    // the slanted ends' strips running between the walls' corners.
    let fp = flat(&r, 0);
    assert_eq!(fp.bend_lines.len(), 5);
    assert!(fp.warnings.is_empty(), "{:?}", fp.warnings);
    let sheet = v / 1.6;
    assert!((fp.area() * 1e6 - sheet).abs() < sheet * 3e-3, "flat area {} mm² vs {sheet}", fp.area() * 1e6);
}

#[test]
fn sheet_metal_loft_line_to_arc_folds_least() {
    // Live c2-sm-loft-basic: a line on Right to a 4-facet arc 8 in away. The walk folding least: the line's triangle
    // flat on Top, then the arc's facets fanned from the line's far end (live walls' normals and areas below); each
    // bend's end on the arc's plane a ruled face. (Live's apex, where the four bends meet, has three more ruled
    // ends: not yet ours.)
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_line(DVec2::ZERO, DVec2::new(mm(203.2), 0.0)).0;
    let s1 = s.sketch(Reference::Plane(DatumPlane::Right), sk);
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Right)));
        p.set("offset", expr("8 in"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let b = sk.add_arc_angles(DVec2::new(-0.020060199085093725, 0.2999814751065999), 0.30065145433618845, -1.5040242790506346, -0.8268284448875443).0;
    let s2 = s.sketch(Reference::FeaturePlane(pl), sk);
    s.add("sheetMetalLoft", move |p| {
        p.set("profile1", entities(s1, &[a]));
        p.set("profile2", entities(s2, &[b]));
        p.set("chordalTolerance", expr("0.05 in"));
        p.set("minimalClearance", expr("0.001 in"));
        p.set("defaultCornerStyle", en("RECTANGLE"));
        p.set("defaultCornerReliefScale", expr("1.2"));
        p.set("defaultBendReliefStyle", en("OBROUND"));
        p.set("defaultBendReliefDepthScale", expr("2"));
        p.set("defaultBendReliefScale", expr("1.0625"));
        p.set("defaultRoundReliefDiameter", expr("0.25 in"));
        p.set("defaultSquareReliefWidth", expr("0.25 in"));
        p.set("kFactorRolled", expr("0.5"));
        set_model(p, "0.0625 in", "0.09 in");
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let faces = r.context.bodies[0].shape.faces();
    let planes: Vec<(DVec3, f64)> = faces.iter().filter_map(|f| match f.face_surface().unwrap() {
        noshape_kernel::Surface::Plane(pl) => Some((pl.normal, f.area().unwrap() * 1e6)),
        _ => None,
    }).collect();
    let walls = [(DVec3::Z, 20_574.64), (DVec3::new(0.149156, 0.149156, -0.977499), 5_095.26), (DVec3::new(0.263448, 0.304114, -0.915484), 5_249.6), (DVec3::new(0.326459, 0.444857, -0.833982), 5_378.61), (DVec3::new(0.343403, 0.575326, -0.742344), 5_459.84)];
    for (n, area) in walls {
        let n = n.normalize();
        let sides = planes.iter().filter(|(m, x)| m.dot(n).abs() > 1.0 - 1e-5 && (x - area).abs() < area * 2e-3).count();
        assert_eq!(sides, 2, "live's wall {n:?} {area} mm² on both sides: {planes:?}");
    }
    assert_eq!(cylinder_radii(&r, 0).len(), 8, "four bends");
    let ruled = faces.iter().filter(|f| !matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Plane(_) | noshape_kernel::Surface::Cylinder { .. }));
    assert_eq!(ruled.filter(|f| f.centroid().unwrap().x > mm(202.0)).count(), 4, "a ruled end per bend on the arc's plane");
}

/// Cylinder of radius 20 mm around Z, 60 mm long centered at z = 0, and a
/// 10 x 20 mm rectangle sketched on the tangent plane x = 20 mm.
fn cylinder_and_tool() -> (Studio, Reference) {
    let mut s = Studio::new();
    let c = circle_sketch(&mut s, 20.0);
    let rc = s.region(c);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("60 mm"));
        p.set("symmetric", ParamValue::Bool(true));
    });
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Right)));
        p.set("offset", expr("20 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-5.0, -10.0), (5.0, -10.0), (5.0, 10.0), (-5.0, 10.0)], true);
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let region = s.region(sid);
    (s, region)
}

fn cylinder_face(r: &RegenResult, bi: usize) -> Reference {
    let b = &r.context.bodies[bi];
    let i = b.shape.faces().iter().position(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).expect("cylindrical face");
    Reference::Face((*b.faces[i]).clone())
}

fn total_area(r: &RegenResult, bi: usize) -> f64 {
    r.context.bodies[bi].shape.faces().iter().map(|f| f.area().unwrap()).sum()
}

/// Wrap's manipulators as std's addWrapManipulators (audit-part-studio M12): the 10 x 20 tool rolled onto the Ø40
/// cylinder, shifted 4 mm in U and 5 mm in V and turned 10°: the V arrow along the axis, the U arc about it (4 / 20
/// rad) and the angle arc about the surface normal; a V drag to 8 mm runs std's change function, and the wrap moves
/// 3 mm the way the arrow points.
#[test]
fn wrap_manipulators_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let (mut s, region) = cylinder_and_tool();
    let r = s.ok();
    let target = cylinder_face(&r, 0);
    let w = s.add("wrap", move |p| {
        p.set("resultType", en("SURFACE"));
        p.set("source", q(region));
        p.set("destination", q(target));
        p.set("uShift", expr("4 mm"));
        p.set("vShift", expr("5 mm"));
        p.set("angle", expr("10 deg"));
    });
    let r = s.ok();
    let m = r.display.feature_state(w).expect("state").manipulators.clone();
    let get = |k: &str| m.iter().find(|(key, _)| key == k).map(|(_, x)| x.clone()).unwrap_or_else(|| panic!("{k}: {m:?}"));
    let M::Linear { base, direction, offset, .. } = get("vShiftManipulator") else { panic!("{m:?}") };
    assert!(direction.z.abs() > 0.999 && (offset - mm(5.0)).abs() < 1e-12 && near(base.truncate().length(), mm(20.0), 1e-9), "{m:?}");
    let M::Angular { axis_origin, axis_direction, rotation_origin, angle, .. } = get("uShiftAngleManipulator") else { panic!("{m:?}") };
    assert!(axis_origin.truncate().length() < 1e-9 && axis_direction.z.abs() > 0.999 && near(rotation_origin.truncate().length(), mm(20.0), 1e-9) && near(angle, 0.2, 1e-9), "{m:?}");
    let M::Angular { axis_origin, axis_direction, angle, .. } = get("angleManipulator") else { panic!("{m:?}") };
    let radial = axis_origin.truncate().extend(0.0).normalize();
    assert!(axis_direction.dot(radial).abs() > 0.999 && near(angle, 10f64.to_radians(), 1e-9), "{m:?}");
    let centre = |r: &RegenResult| {
        let b = r.context.bodies.iter().find(|b| b.id.feature == w).unwrap().shape.bounding_box(false).unwrap();
        (b.min + b.max) * 0.5
    };
    let before_centre = centre(&r);
    let f = s.ps.features.iter().find(|f| f.id == w).unwrap().clone();
    let mut moved = get("vShiftManipulator");
    if let M::Linear { offset, .. } = &mut moved {
        *offset = mm(8.0);
    }
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "wrap", f.id, &f.name, &s.units, &f.params, "vShiftManipulator", &moved).expect("std's change function ran");
    let p = &mut s.ps.features.iter_mut().find(|f| f.id == w).unwrap().params;
    assert!(changed.get("vShift").is_some(), "{changed:?}");
    for k in ["vShift", "vShiftOppositeDirection"] {
        if let Some(v) = changed.get(k) {
            p.set(k, v.clone());
        }
    }
    let r = s.ok();
    let shift = centre(&r) - before_centre;
    assert!((shift - direction * mm(3.0)).length() < 1e-7, "moved {shift:?} for {direction:?}");
}

/// A curved region wrapped 0.1 mm thick and added (c2-wrap-text-cylinders' Wrap 1): its curves within 1e-7 of the
/// cylinder (OCCT's default 1e-5 grew to 0.12 mm once thickened, wider than the wall, and the fuse lost the glyphs),
/// the wall on the cylinder's surface: one valid part, the disc's top and side added.
#[test]
fn a_thin_wrap_of_a_curved_region_adds_it() {
    let mut s = Studio::new();
    let c = circle_sketch(&mut s, 20.0);
    let rc = s.region(c);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("60 mm"));
        p.set("symmetric", ParamValue::Bool(true));
    });
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Right)));
        p.set("offset", expr("20 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(-6.0), 0.0), mm(4.0));
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let region = s.region(sid);
    let r = s.ok();
    let v0 = volume(&r, 0);
    let target = cylinder_face(&r, 0);
    s.add("wrap", move |p| {
        p.set("resultType", en("SOLID"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("source", q(region));
        p.set("destination", q(target));
        p.set("thickness", expr("0.1 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1, "added to the cylinder");
    let b = &r.context.bodies[0].shape;
    assert!(b.is_valid(), "wrapped part invalid");
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 5);
    assert!(b.max_edge_tolerance() <= 1e-6, "edge tolerance {}", b.max_edge_tolerance());
    // The disc's area over the 20 mm radius, swept 0.1 mm out: area * ((R+t)^2 - R^2) / (2 R).
    let added = PI * mm(4.0).powi(2) * (mm(20.1).powi(2) - mm(20.0).powi(2)) / (2.0 * mm(20.0));
    assert!(near(volume(&r, 0) - v0, added, added * 1e-4), "wrap added {} vs {added}", volume(&r, 0) - v0);
}

#[test]
fn wrap_surface_solid_and_split() {
    let (mut s, region) = cylinder_and_tool();
    let r = s.ok();
    let target = cylinder_face(&r, 0);
    let (reg2, t2) = (region.clone(), target.clone());
    let w = s.add("wrap", move |p| {
        p.set("resultType", en("SURFACE"));
        p.set("source", q(reg2));
        p.set("destination", q(t2));
    });
    let r = s.ok();
    let surf = r.context.bodies.iter().position(|b| b.id.feature == w).expect("wrapped surface");
    assert_eq!(r.context.bodies[surf].kind, noshape_model::display::BodyKind::Surface);
    let a = total_area(&r, surf);
    assert!(near(a, mm(10.0) * mm(20.0), 1e-10), "wrapped area {a}");
    for v in r.context.bodies[surf].shape.vertices() {
        let p = v.vertex_point().unwrap();
        assert!(near((p.x * p.x + p.y * p.y).sqrt(), mm(20.0), 1e-7), "vertex off the cylinder {p:?}");
    }
    // Rolled in place: the tangent line x = 20, y = 0 stays.
    let on = r.context.bodies[surf].shape.faces()[0].project_point(DVec3::new(mm(20.0), 0.0, 0.0)).unwrap();
    assert!(on.distance < 1e-7, "tangent line moved: {}", on.distance);
    // Stable names across regenerations.
    let names: Vec<_> = r.context.bodies[surf].faces.clone();
    let r2 = s.ok();
    let surf2 = r2.context.bodies.iter().position(|b| b.id.feature == w).unwrap();
    assert_eq!(names, r2.context.bodies[surf2].faces);

    // A cylindrical face as a tool fails: Onshape has no unwrap (live L20).
    let wf = Reference::Face((*r.context.bodies[surf].faces[0]).clone());
    let t3 = cylinder_face(&r, 0);
    s.add("wrap", move |p| {
        p.set("resultType", en("SURFACE"));
        p.set("source", q(wf));
        p.set("destination", q(t3));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select planar faces or sketch regions to wrap.".to_string()));

    // Solid: thickened outward and added to the cylinder.
    let (mut s, region) = cylinder_and_tool();
    let r = s.ok();
    let v0 = volume(&r, 0);
    let target = cylinder_face(&r, 0);
    s.add("wrap", move |p| {
        p.set("resultType", en("SOLID"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("source", q(region));
        p.set("destination", q(target));
        p.set("thickness", expr("2 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1, "added to the cylinder");
    // Annular sector: angle = 10/20 rad, (R+t)^2 - R^2 over 2, times the 20 mm height.
    let added = 0.5 * (mm(10.0) / mm(20.0)) * (mm(22.0).powi(2) - mm(20.0).powi(2)) * mm(20.0);
    assert!(near(volume(&r, 0) - v0, added, added * 1e-4), "wrap solid added {} vs {added}", volume(&r, 0) - v0);

    // Split: the rectangle's edges imprint on the cylinder face.
    let (mut s, region) = cylinder_and_tool();
    let r = s.ok();
    let n0 = r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
    let target = cylinder_face(&r, 0);
    s.add("wrap", move |p| {
        p.set("resultType", en("IMPRINT"));
        p.set("source", q(region));
        p.set("destination", q(target));
    });
    let r = s.ok();
    assert!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face) > n0, "split adds faces");
    assert!(near(volume(&r, 0), PI * mm(20.0).powi(2) * mm(60.0), 1e-12));

    // Planar target for planar tools is an error.
    let (mut s, region) = cylinder_and_tool();
    s.add("wrap", move |p| {
        p.set("source", q(region));
        p.set("destination", q(Reference::Plane(DatumPlane::Top)));
    });
    assert_eq!(s.last_status().0, FeatureStatus::Error);
}

#[test]
fn wrap_surface_of_two_regions_is_two_surfaces() {
    // Two rectangles apart, as the letters of "AB": live's Surfaces (2).
    let mut s = Studio::new();
    let c = circle_sketch(&mut s, 20.0);
    let rc = s.region(c);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("60 mm"));
        p.set("symmetric", ParamValue::Bool(true));
    });
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Right)));
        p.set("offset", expr("20 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-8.0, -10.0), (-2.0, -10.0), (-2.0, 10.0), (-8.0, 10.0)], true);
    polyline(&mut sk, &[(2.0, -10.0), (6.0, -10.0), (6.0, 10.0), (2.0, 10.0)], true);
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let r = s.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == sid).expect("sketch").regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
    assert_eq!(regions.len(), 2);
    let target = cylinder_face(&s.ok(), 0);
    let w = s.add("wrap", move |p| {
        p.set("resultType", en("SURFACE"));
        p.set("source", ParamValue::Query(regions));
        p.set("destination", q(target));
    });
    let r = s.ok();
    let surfs: Vec<usize> = (0..r.context.bodies.len()).filter(|&i| r.context.bodies[i].id.feature == w).collect();
    assert_eq!(surfs.len(), 2, "one surface per piece");
    let mut areas: Vec<f64> = surfs.iter().map(|&i| total_area(&r, i)).collect();
    areas.sort_by(f64::total_cmp);
    assert!(near(areas[0], mm(4.0) * mm(20.0), 1e-10) && near(areas[1], mm(6.0) * mm(20.0), 1e-10), "areas {areas:?}");
    assert!(surfs.iter().all(|&i| r.context.bodies[i].kind == noshape_model::display::BodyKind::Surface));
}

/// Live cv50-isoparametric-fillet: auto-spaced isolines on the front R5 fillet of a 40 x 30 x 20 block run end to end
/// over the face, each trimmed to it: U gives its two edges and the middle (40, 37.0711, 30 mm); V only the middle
/// quarter circle (7.854 mm), its ends being the mitres' corner points, and the info "Some curves could not be created."
#[test]
fn isoparametric_curves_run_end_to_end_trimmed_to_the_face() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let edges: Vec<Reference> = [(20.0, 0.0), (40.0, 15.0), (20.0, 30.0), (0.0, 15.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let front = b.shape.faces().iter().position(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. }) && f.bounding_box(true).unwrap().max.y < mm(5.1)).unwrap();
    let front = Reference::Face((*b.faces[front]).clone());
    s.add("isoparametricCurve", move |p| {
        p.set("face", q(front));
        p.set("equalSpacing", ParamValue::Bool(true));
        p.set("nCurves", expr("3"));
    });
    let lengths = |r: &RegenResult| -> Vec<f64> {
        let mut l: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| b.shape.edges().iter().map(|e| e.length().unwrap()).sum::<f64>() * 1e3).collect();
        l.sort_by(f64::total_cmp);
        l
    };
    let u = lengths(&s.ok());
    s.ps.features.last_mut().unwrap().params.set("directionType", en("V_DIRECTION"));
    let v = lengths(&s.ok());
    assert!(u.len() == 3 && [30.0, 37.0711, 40.0].iter().zip(&u).all(|(a, b)| (a - b).abs() < 1e-3), "U curves {u:?} mm, live 30, 37.0711, 40 (V {v:?})");
    assert!(v.len() == 1 && (v[0] - 7.854).abs() < 1e-3, "V curves {v:?} mm, live one of 7.854");
    assert_eq!(s.last_status(), (FeatureStatus::Info, "Some curves could not be created.".to_string()));
    // Live iso72-point: a position's Select point ticked with nothing picked turns the title red; std warns and skips
    // it, so beside a Location it is only a warning.
    let item = |point: bool| {
        let mut v = ParamValues::default();
        v.set("selectPoint", ParamValue::Bool(point));
        v.set("uvValue", expr("0.5"));
        v
    };
    let set = |s: &mut Studio, items: Vec<ParamValues>| {
        let p = &mut s.ps.features.last_mut().unwrap().params;
        p.set("equalSpacing", ParamValue::Bool(false));
        p.set("uvParamList", ParamValue::Array(items));
    };
    set(&mut s, vec![item(true)]);
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select point to create isoparametric curve.".to_string()));
    set(&mut s, vec![item(false), item(true)]);
    assert_eq!(s.last_status(), (FeatureStatus::Warning, "Select point to create isoparametric curve.".to_string()));
}

/// Live ip117 (isoparametric-curve-depth-live-1203.json): auto-spaced isolines leave out a closed one along the face's
/// boundary, as the degenerate ones: a cylinder's V at 3 makes only its middle circle, a cone's V at 4 its two inner
/// circles (no apex, no base), both "Some curves could not be created."; round a closed direction they are n apart, the
/// seam's one made (a torus's U at 3: three tube circles 120° apart).
#[test]
fn isoparametric_curves_leave_out_closed_boundary_ones_as_live() {
    let run = |entity: &dyn Fn(&mut noshape_sketch::Sketch) -> u32, dir: &'static str, n: &'static str| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let e = entity(&mut sk);
        let ax = sk.add_line(DVec2::ZERO, DVec2::new(0.0, mm(30.0))).0;
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        s.add("revolve", move |p| {
            p.set("bodyType", en("SURFACE"));
            p.set("surfaceEntities", q(Reference::SketchEntity { sketch: sid, entity: e }));
            p.set("axis", q(Reference::SketchEntity { sketch: sid, entity: ax }));
        });
        let r = s.ok();
        let face = Reference::Face((*r.context.bodies[0].faces[0]).clone());
        s.add("isoparametricCurve", move |p| {
            p.set("face", q(face));
            p.set("directionType", en(dir));
            p.set("equalSpacing", ParamValue::Bool(true));
            p.set("nCurves", expr(n));
        });
        let r = s.ok();
        let mut wires: Vec<(f64, DVec3, bool)> = r
            .context
            .bodies
            .iter()
            .filter(|b| b.kind == noshape_model::display::BodyKind::Wire)
            .map(|b| {
                let edges = b.shape.edges();
                let circles = edges.iter().all(|e| matches!(e.edge_curve(), Ok(noshape_kernel::Curve::Circle { .. })));
                (edges.iter().map(|e| e.length().unwrap()).sum::<f64>() * 1e3, b.shape.bounding_box(false).unwrap().center() * 1e3, circles)
            })
            .collect();
        wires.sort_by(|a, b| a.0.total_cmp(&b.0));
        (wires, s.last_status().0)
    };
    let (cyl, status) = run(&|sk| sk.add_line(DVec2::new(mm(10.0), 0.0), DVec2::new(mm(10.0), mm(20.0))).0, "V_DIRECTION", "3");
    assert!(cyl.len() == 1 && (cyl[0].0 - 62.8319).abs() < 1e-3 && (cyl[0].1.z - 10.0).abs() < 1e-6 && cyl[0].2, "cylinder {cyl:?}, live one 62.8319 mm circle at z 10");
    assert_eq!(status, FeatureStatus::Info);
    let (cone, status) = run(&|sk| sk.add_line(DVec2::new(0.0, mm(20.0)), DVec2::new(mm(10.0), 0.0)).0, "V_DIRECTION", "4");
    assert!(cone.len() == 2 && (cone[0].0 - 20.944).abs() < 1e-3 && (cone[1].0 - 41.8879).abs() < 1e-3 && cone.iter().all(|w| w.2), "cone {cone:?}, live 20.944 and 41.8879 mm circles");
    assert_eq!(status, FeatureStatus::Info);
    let (torus, status) = run(&|sk| sk.add_circle(DVec2::new(mm(10.0), mm(10.0)), mm(4.0)).0, "U_DIRECTION", "3");
    assert!(torus.len() == 3 && torus.iter().all(|w| (w.0 - 25.1327).abs() < 1e-3 && w.2), "torus {torus:?}, live three 25.1327 mm tube circles");
    let c: Vec<DVec3> = torus.iter().map(|w| w.1).collect();
    assert!((0..3).all(|i| (c[i] - c[(i + 1) % 3]).length() > 10.0), "torus circles 120° apart: {c:?}");
    assert_eq!(status, FeatureStatus::Ok);
}

/// Live os119: Offset surface of a R 10 r 4 torus 2 mm out is one 2368.7051 mm² face (tube r 6); 4 mm in (its tube
/// radius) or 12 mm out (the tube past the axis) fails.
#[test]
fn a_torus_offset_fails_past_its_tube_centre_or_axis_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(10.0), mm(10.0)), mm(4.0));
    let ax = sk.add_line(DVec2::ZERO, DVec2::new(0.0, mm(30.0))).0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("revolve", move |p| {
        p.set("entities", q(region));
        p.set("axis", q(Reference::SketchEntity { sketch: sid, entity: ax }));
    });
    let r = s.ok();
    let face = Reference::Face((*r.context.bodies[0].faces[0]).clone());
    s.add("offsetSurface", move |p| {
        p.set("surfacesAndFaces", q(face));
        p.set("offset", expr("2 mm"));
    });
    let r = s.ok();
    let sheet = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Surface).expect("the offset torus");
    let area = sheet.shape.area().unwrap() * 1e6;
    assert!((area - 2368.7051).abs() < 1e-2, "{area} mm², live 2368.7051");
    for (offset, flip) in [("4 mm", true), ("12 mm", false)] {
        let f = s.ps.features.last_mut().unwrap();
        f.params.set("offset", expr(offset));
        f.params.set("oppositeDirection", ParamValue::Bool(flip));
        assert_eq!(s.last_status(), (FeatureStatus::Error, "Could not offset selected faces as requested.".to_string()), "{offset} flip {flip}");
    }
}

/// Live th122-cyl-flip-10: Thicken of a r 10 cylinder's face 10 mm in (its radius, flipped) fails THICKEN_FAILED, the
/// part unchanged; 9 mm in is made.
#[test]
fn a_cylinder_thickened_in_by_its_radius_fails_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(10.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let side = b.shape.faces().iter().position(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).unwrap();
    let side = Reference::Face((*b.faces[side]).clone());
    s.add("thicken", move |p| {
        p.set("entities", q(side));
        p.set("thickness1", expr("10 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Failed to thicken all selections.".to_string()));
    s.ps.features.last_mut().unwrap().params.set("thickness1", expr("9 mm"));
    let status = s.last_status();
    assert!(status.0 != FeatureStatus::Error, "9 mm in: {status:?}");
}

/// A half disc's straight edge rounded with Allow edge overflow off: the disc is 10 mm wide there, though its corners all
/// lie on the edge (c2-impeller-loft's flange, "Failed to fillet selections."). What a R2 takes off a R10 half disc:
/// the integral of 2 sqrt(100 - t2) (2 - sqrt(4t - t2)) over t in 0..2, 17.1389 mm3.
#[test]
fn a_half_discs_straight_edge_rounds_with_overflow_off() {
    for overflow in [true, false] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_line(DVec2::new(0.0, mm(-10.0)), DVec2::new(0.0, mm(10.0)));
        sk.add_arc(DVec2::ZERO, DVec2::new(0.0, mm(-10.0)), DVec2::new(0.0, mm(10.0)));
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("5 mm"));
        });
        let r = s.ok();
        let (before, edge) = (volume(&r, 0), edge_near(&r, 0, DVec3::new(0.0, 0.0, mm(5.0))));
        s.add("fillet", move |p| {
            p.set("entities", q(edge));
            p.set("radius", expr("2 mm"));
            p.set("allowEdgeOverflow", ParamValue::Bool(overflow));
        });
        let r = s.ok();
        let off = (before - volume(&r, 0)) * 1e9;
        assert!((off - 17.1389).abs() < 0.01, "overflow {overflow}: {off} mm3 off");
        assert_eq!(r.context.bodies[0].shape.faces().len(), 5, "overflow {overflow}");
    }
}

#[test]
fn feature_mirror_of_an_extrude_and_its_fillet_picked_fillet_first() {
    // Live mi54-feature-fillet: Fillet 1 alone about the Right plane errors; Fillet 1 then Extrude 1 gives Part 2.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    let ext = s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let edge = edge_near(&r, 0, DVec3::new(mm(40.0), 0.0, mm(5.0)));
    let fil = s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("radius", expr("4 mm"));
    });
    s.ok();
    let mut mirror = |feats: Vec<Reference>| {
        s.add("mirror", move |p| {
            p.set("patternType", en("FEATURE"));
            p.set("instanceFunction", ParamValue::Query(feats));
            p.set("mirrorPlane", q(Reference::Plane(DatumPlane::Right)));
            p.set("fullFeaturePattern", ParamValue::Bool(false));
        });
        let st = s.last_status();
        let r = s.regen();
        s.ps.features.pop();
        (st, r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap() * 1e9).collect::<Vec<f64>>())
    };
    assert_eq!(mirror(vec![Reference::Feature(fil)]).0.0, FeatureStatus::Error);
    let (st, vols) = mirror(vec![Reference::Feature(fil), Reference::Feature(ext)]);
    assert!(st.0 == FeatureStatus::Ok && vols.len() == 2 && vols.iter().all(|v| (v - 11965.6637).abs() < 1e-3), "{st:?} {vols:?}");
}

#[test]
fn isocline_curves_and_split() {
    let mut s = Studio::new();
    let c = circle_sketch(&mut s, 20.0);
    let rc = s.region(c);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("30 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let sides: Vec<Reference> = b.shape.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect();
    s.add("isocline", move |p| {
        p.set("faces", ParamValue::Query(sides));
        p.set("direction", q(Reference::Plane(DatumPlane::Right)));
        p.set("angle", expr("30 deg"));
    });
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    assert_eq!(edges.len(), 2, "two lines at +-60 deg");
    for e in &edges {
        assert!(near(e.length().unwrap(), mm(30.0), 1e-7));
        let (a, _) = e.endpoints().unwrap();
        assert!(near(a.x.abs(), mm(10.0), 1e-6), "{a:?}");
    }
    // Split the face along the isoclines.
    let n0 = r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
    s.ps.features.last_mut().unwrap().params.set("split", ParamValue::Bool(true));
    let r = s.ok();
    assert!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face) > n0, "split faces");
    assert!(r.context.bodies.iter().all(|b| b.kind != noshape_model::display::BodyKind::Wire));
    // No isocline: error in curve mode.
    s.ps.features.last_mut().unwrap().params.set("split", ParamValue::Bool(false));
    s.ps.features.last_mut().unwrap().params.set("direction", q(Reference::Plane(DatumPlane::Top)));
    s.ps.features.last_mut().unwrap().params.set("angle", expr("30 deg"));
    assert_eq!(s.last_status().0, FeatureStatus::Error);
}

/// Live il118-cone-front-30: a cone's isoclines from the Front plane are two lines through its apex, one curve
/// ("Curves (1)"); a cylinder's two lines are two.
#[test]
fn a_cones_isoclines_meet_at_its_apex_in_one_curve() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ax = sk.add_line(DVec2::ZERO, DVec2::new(0.0, mm(20.0))).0;
    sk.add_line(DVec2::new(0.0, mm(20.0)), DVec2::new(mm(10.0), 0.0));
    sk.add_line(DVec2::new(mm(10.0), 0.0), DVec2::ZERO);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("revolve", move |p| {
        p.set("entities", q(region));
        p.set("axis", q(Reference::SketchEntity { sketch: sid, entity: ax }));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let cone: Vec<Reference> = b.shape.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cone { .. })).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect();
    assert_eq!(cone.len(), 1);
    for angle in ["30 deg", "3 deg"] {
        let cone = cone.clone();
        s.add("isocline", move |p| {
            p.set("faces", ParamValue::Query(cone));
            p.set("direction", q(Reference::Plane(DatumPlane::Front)));
            p.set("angle", expr(angle));
        });
        let r = s.ok();
        let wires: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).collect();
        let edges: usize = wires.iter().map(|b| b.shape.edges().len()).sum();
        assert_eq!((wires.len(), edges), (1, 2), "{angle}: one curve of two lines through the apex");
        s.ps.features.pop();
    }
}

#[test]
fn constrained_surface_from_points_and_mesh() {
    // Points of a dome-like patch: sketch points on three planes.
    let mut s = Studio::new();
    let f = |x: f64, y: f64| 10.0 - 0.01 * (x * x + y * y);
    let mut ids = Vec::new();
    let mut planes = Vec::new();
    for (k, y) in [-20.0f64, 0.0, 20.0].into_iter().enumerate() {
        let pl = s.add("cPlane", move |p| {
            p.set("entities", q(Reference::Plane(DatumPlane::Front)));
            // Offsets are not negative (Onshape bounds): flip instead.
            p.set("offset", expr(&format!("{} mm", y.abs())));
            p.set("oppositeDirection", ParamValue::Bool(y > 0.0));
        });
        planes.push(pl);
        let mut sk = noshape_sketch::Sketch::new();
        let pts: Vec<_> = [-20.0f64, 0.0, 20.0].into_iter().map(|x| sk.add_point(DVec2::new(mm(x), mm(f(x, y))))).collect();
        let sid = s.sketch(Reference::FeaturePlane(pl), sk);
        ids.push((sid, pts));
        let _ = k;
    }
    let items: Vec<ParamValues> = ids
        .iter()
        .flat_map(|(sid, pts)| {
            pts.iter().map(move |e| {
                let mut v = ParamValues::default();
                v.set("vertex", q(Reference::SketchEntity { sketch: *sid, entity: e.0 }));
                v
            })
        })
        .collect();
    s.add("constrainedSurface", move |p| {
        p.set("vertices", ParamValue::Array(items));
        p.set("computeDeviation", ParamValue::Bool(true));
    });
    let r = s.ok();
    let surf = r.context.bodies.len() - 1;
    assert_eq!(r.context.bodies[surf].kind, noshape_model::display::BodyKind::Surface);
    // The surface passes through the points.
    let face = &r.context.bodies[surf].shape.faces()[0];
    let mut worst: f64 = 0.0;
    for (sid, pts) in &ids {
        let sk = r.context.sketches.iter().find(|x| x.feature == *sid).unwrap();
        for e in pts {
            let p = sk.frame.to_world(sk.sketch.point(*e).unwrap());
            worst = worst.max(face.project_point(p).unwrap().distance);
        }
    }
    assert!(worst < 1e-5, "deviation {worst}");
    // Live cs105-tol-small: the feature stays ok and the disabled Maximum deviation field shows the value.
    let st = r.display.features.last().unwrap();
    assert!(st.status == FeatureStatus::Ok && st.message.is_none(), "{:?} {:?}", st.status, st.message);
    assert!(matches!(st.computed("maxDeviation"), Some(noshape_model::display::ComputedValue::Length(d)) if *d < 1e-5), "{:?}", st.computed);

    // Mesh mode: fit the top face vertices of a box-shaped mesh-like part.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("5 mm"));
    });
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(15.0), mm(10.0), mm(5.0)));
    s.add("constrainedSurface", move |p| {
        p.set("csType", en("MESH"));
        p.set("meshes", q(top));
    });
    let r = s.ok();
    let surf = r.context.bodies.len() - 1;
    let a = total_area(&r, surf);
    assert!(near(a, mm(30.0) * mm(20.0), 1e-9), "mesh fit area {a}");
    let bb = r.context.bodies[surf].shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(5.0), 1e-5) && near(bb.min.z, mm(5.0), 1e-5), "planar fit {bb:?}");
}

#[test]
fn derived_placed_at_mate_connectors() {
    // Source studio: a 10 mm cube-ish block with a mate connector on its top face center.
    let mut src = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], true);
    let sid = src.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = src.region(sid);
    src.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = src.ok();
    let top = face_at(&r, 0, DVec3::new(mm(5.0), mm(5.0), mm(10.0)));
    src.add("mateConnector", move |p| {
        p.set("originQuery", q(top));
        p.set("entityInferenceType", en("CENTROID"));
    });
    let src_ctx = src.ok().context;
    assert_eq!(src_ctx.connectors.len(), 1);
    let mc_name = src_ctx.connectors[0].name.clone();

    // Target: two points -> two instances at the base origin; then placed by
    // the source mate connector.
    let mut s = Studio::new();
    s.opts.derived = Some(std::sync::Arc::new(Tabs([("src".to_string(), src_ctx)].into_iter().collect())));
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_point(DVec2::new(mm(50.0), 0.0));
    let b = sk.add_point(DVec2::new(mm(-50.0), mm(20.0)));
    let pts = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let d = s.add("importDerived", move |p| {
        p.set("partStudio", ParamValue::Text("src".into()));
        p.set("location", ParamValue::Query(vec![Reference::SketchEntity { sketch: pts, entity: a.0 }, Reference::SketchEntity { sketch: pts, entity: b.0 }]));
    });
    let r = s.ok();
    let derived: Vec<_> = r.context.bodies.iter().filter(|x| x.id.feature == d).collect();
    assert_eq!(derived.len(), 2, "one instance per location");
    let bb0 = derived[0].shape.bounding_box(true).unwrap();
    let bb1 = derived[1].shape.bounding_box(true).unwrap();
    assert!(near(bb0.min.x, mm(50.0), 1e-6) && near(bb0.min.z, 0.0, 1e-6), "{bb0:?}");
    assert!(near(bb1.min.x, mm(-50.0), 1e-6) && near(bb1.min.y, mm(20.0), 1e-6), "{bb1:?}");
    assert_ne!(derived[0].faces[0], derived[1].faces[0], "instances have distinct names");
    // Live (ui 10-22 b): both parts keep the source name, each location gets
    // the source's sketch, and 2+ locations is an info (the bubble).
    assert_eq!(derived[0].name, derived[1].name);
    assert_eq!(r.context.derived_sketches.iter().filter(|(f, _)| *f == d).count(), 2);
    let (st, msg) = s.last_status();
    assert_eq!(st, FeatureStatus::Info);
    assert_eq!(msg, noshape_model::regen::features::importing::DERIVED_NO_INSTANCING);

    // Base mate connector (top face center) on the point: the block hangs below it.
    s.ps.features.last_mut().unwrap().params.set("placement", en("AT_MATE_CONNECTOR"));
    s.ps.features.last_mut().unwrap().params.set("mateConnectorId", ParamValue::Text(mc_name));
    let r = s.ok();
    let derived: Vec<_> = r.context.bodies.iter().filter(|x| x.id.feature == d).collect();
    let bb0 = derived[0].shape.bounding_box(true).unwrap();
    assert!(near(bb0.max.z, 0.0, 1e-6) && near(bb0.min.z, mm(-10.0), 1e-6), "{bb0:?}");
    assert!(near((bb0.min.x + bb0.max.x) * 0.5, mm(50.0), 1e-6), "{bb0:?}");
    // std's mate connector points (audit-part-studio M15): the source's connector where the first instance puts it
    // (on the first point), chosen.
    let m = &r.display.feature_state(d).expect("state").manipulators;
    let [(key, noshape_model::display::FeatureManipulator::Points { points, index })] = m.as_slice() else { panic!("{m:?}") };
    assert!(key == "mateConnectorManipulator" && *index == Some(0) && points.len() == 1 && (points[0] - DVec3::new(mm(50.0), 0.0, 0.0)).length() < 1e-9, "{m:?}");
    // Unknown connector name: clear error.
    s.ps.features.last_mut().unwrap().params.set("mateConnectorId", ParamValue::Text("nope".into()));
    let (st, msg) = s.last_status();
    assert_eq!(st, FeatureStatus::Error);
    assert!(msg.contains("nope"), "{msg}");
}

/// Feature clipboard payloads for manual UI checks (paste with Ctrl+V):
/// `cargo test -p noshape-model --test all features_c::write_clips -- --ignored`.
#[test]
#[ignore]
fn write_clips() {
    let dir = std::env::temp_dir();
    let save = |s: &mut Studio, name: &str| {
        s.ok();
        let v = serde_json::json!({ "noshape_features": s.ps.features });
        std::fs::write(dir.join(name), v.to_string()).unwrap();
    };
    let mut s = jogged(|_| {});
    save(&mut s, "noshape-clip-jog.json");
    let mut s = two_flanges();
    let r = s.ok();
    let body = &r.context.bodies[0];
    let corner = DVec3::new(mm(100.0), mm(40.0), mm(2.0));
    let i = (0..body.shape.vertices().len()).min_by(|&a, &b| {
        let d = |k: usize| (body.shape.vertices()[k].vertex_point().unwrap() - corner).length();
        d(a).total_cmp(&d(b))
    });
    let vref = Reference::Vertex((*body.vertices[i.unwrap()]).clone());
    s.add("sheetMetalCorner", move |p| {
        p.set("corner", q(vref));
        p.set("cornerStyle", en("SIZED_ROUND"));
        p.set("roundReliefDiameter", expr("12 mm"));
    });
    save(&mut s, "noshape-clip-corner.json");
    let (mut s, region) = cylinder_and_tool();
    let r = s.ok();
    let target = cylinder_face(&r, 0);
    s.add("wrap", move |p| {
        p.set("resultType", en("SOLID"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("source", q(region));
        p.set("destination", q(target));
        p.set("thickness", expr("2 mm"));
    });
    save(&mut s, "noshape-clip-wrap.json");
}

fn vertex_near(r: &RegenResult, p: DVec3) -> Reference {
    let b = &r.context.bodies[0];
    let i = (0..b.shape.vertices().len())
        .min_by(|&x, &y| {
            let d = |k: usize| (b.shape.vertices()[k].vertex_point().unwrap() - p).length();
            d(x).total_cmp(&d(y))
        })
        .unwrap();
    Reference::Vertex((*b.vertices[i]).clone())
}

#[test]
fn rip_diagonal_on_flat_plate_is_a_no_op() {
    // Live (behaviours.md "fs (10-23 13:30)"): a corner-to-corner Rip across a single flat wall regenerates OK
    // but changes nothing: 1 part, 8000 mm³, 6 planar faces, no joint. Its probe ("fs (10-23 17:30)"): std's
    // split works and the edge is a rip; a rip between coplanar pieces of a wall leaves no gap.
    let mut s = plate();
    let r = s.ok();
    let (a, b) = (vertex_near(&r, DVec3::new(0.0, 0.0, mm(2.0))), vertex_near(&r, DVec3::new(mm(100.0), mm(40.0), mm(2.0))));
    s.add("sheetMetalRip", move |p| p.set("vertices", ParamValue::Query(vec![a, b])));
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1, "the diagonal rip leaves one part");
    let full = mm(100.0) * mm(40.0) * mm(2.0);
    assert!(near(volume(&r, 0), full, 1e-15), "volume unchanged: {}", volume(&r, 0));
    assert_eq!(r.context.bodies[0].faces.len(), 6, "faces unchanged");
    assert!(flat(&r, 0).bend_lines.is_empty());
    assert!(r.context.sheet_metal.get(&r.context.bodies[0].id).is_none_or(|d| d.rips.is_empty()), "no joint in the table");
    // An odd number of vertices (live: "Select pairs of vertices.").
    let mut s = plate();
    let r = s.ok();
    let a = vertex_near(&r, DVec3::new(0.0, 0.0, mm(2.0)));
    s.add("sheetMetalRip", move |p| p.set("vertices", ParamValue::Query(vec![a])));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select pairs of vertices.".to_string()));
}

#[test]
fn rip_diagonal_between_bends_leaves_the_part() {
    // Live c2-cov-sm-rip: a corner-to-corner Rip across a wall between two bends leaves the part as it was (46 / 100 /
    // 56, 30098.8156 mm3 before and after); the bends' ends stay square, not along the rip.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 30.0), (0.0, 0.0), (60.0, 0.0), (60.0, 30.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("EXTRUDE"));
        p.set("sketchCurves", entities(sid, &ids));
        p.set("depth", expr("40 mm"));
        set_model(p, "2 mm", "3 mm");
    });
    let r = s.ok();
    let (before, faces) = (volume(&r, 0), r.context.bodies[0].faces.len());
    let (a, b) = (vertex_near(&r, DVec3::ZERO), vertex_near(&r, DVec3::new(mm(60.0), 0.0, mm(40.0))));
    s.add("sheetMetalRip", move |p| p.set("vertices", ParamValue::Query(vec![a, b])));
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    assert!(near(volume(&r, 0), before, 1e-15), "volume {} vs {before}", volume(&r, 0));
    assert_eq!(r.context.bodies[0].faces.len(), faces);
}

#[test]
fn recognize_refuses_a_finished_sheet_metal_part() {
    // Finish leaves the part's sheet metal attributes (std sheetMetalEnd only deactivates its model): std Recognize
    // refuses it.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (50.0, 0.0), (50.0, 30.0)], false);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("EXTRUDE"));
        p.set("sketchCurves", entities(sid, &ids));
        p.set("depth", expr("20 mm"));
        set_model(p, "2 mm", "3 mm");
    });
    let part = Reference::Body(s.ok().context.bodies[0].id.clone());
    s.add("sheetMetalEnd", move |p| p.set("sheetMetalParts", ParamValue::Query(vec![part])));
    let id = s.ok().context.bodies[0].id.clone();
    s.add("sheetMetalRecognize", move |p| p.set("bodies", q(Reference::Body(id))));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "This feature cannot be used on sheet metal parts.".to_string()));
}

#[test]
fn recognize_bends_a_sharp_corner_at_its_radius() {
    // Live c2-cov-sm-recognize: a sharp L (60 x 40, 2 mm, 50 deep) recognized at radius 2 mm bends its corner: inner
    // radius 2, outer 4, 14 faces, 9671.238898 mm3.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 2.0), (2.0, 2.0), (2.0, 40.0), (0.0, 40.0)], true);
    let a = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(a);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("50 mm"));
    });
    let id = s.ok().context.bodies[0].id.clone();
    s.add("sheetMetalRecognize", move |p| {
        p.set("bodies", q(Reference::Body(id)));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    assert_eq!(r.context.bodies[0].shape.faces().len(), 14);
    let mut radii = cylinder_radii(&r, 0);
    radii.sort_by(f64::total_cmp);
    assert!(radii.len() == 2 && near(radii[0], mm(2.0), 1e-9) && near(radii[1], mm(4.0), 1e-9), "{radii:?}");
    assert!(near(volume(&r, 0), 9671.238898e-9, 1e-14), "volume {}", volume(&r, 0));
}

#[test]
fn unfold_with_nothing_selected_says_so_as_std() {
    let mut s = plate();
    s.ok();
    s.add("sheetMetalUnfold", |_| {});
    assert_eq!(s.last_status(), (FeatureStatus::Error, "No part selected to unfold.".into()));
    s.add("sheetMetalUnfold", |p| p.set("unfoldAll", ParamValue::Bool(false)));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "No bend or rolled wall selected to unfold.".into()));
}

#[test]
fn unfold_then_refold_restores_the_part() {
    let mut s = plate();
    let r = s.ok();
    let e = edge_mid(&r, DVec3::new(mm(100.0), mm(20.0), mm(2.0)));
    s.add("sheetMetalFlange", move |p| {
        p.set("edges", ParamValue::Query(vec![e]));
        p.set("distance", expr("20 mm"));
    });
    let r = s.ok();
    let v0 = volume(&r, 0);
    let bb0 = r.context.bodies[0].shape.bounding_box(true).unwrap();
    let f0 = flat(&r, 0).size();
    let id = r.context.bodies[0].id.clone();
    s.add("sheetMetalUnfold", move |p| p.set("partToUnfold", q(Reference::Body(id.clone()))));
    let r = s.ok();
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(bb.max.z - bb.min.z < mm(2.0) + 1e-6, "unfolded part is flat: {bb:?}");
    let f1 = flat(&r, 0).size();
    assert!(near(f1.x, f0.x, 1e-7) && near(f1.y, f0.y, 1e-7), "flat unchanged {f1:?} vs {f0:?}");
    assert!(near(bb.max.x - bb.min.x, f0.x.max(f0.y), 1e-6), "in-model flat length {bb:?}");
    let id = r.context.bodies[0].id.clone();
    s.add("sheetMetalRefold", move |p| p.set("toRefold", q(Reference::Body(id))));
    let r = s.ok();
    let bb2 = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((bb2.max - bb0.max).length() < 1e-6 && (bb2.min - bb0.min).length() < 1e-6, "refolded {bb2:?} vs {bb0:?}");
    assert!(near(volume(&r, 0), v0, 1e-12), "refold volume {} vs {v0}", volume(&r, 0));
}

/// Transform, Translate by line with the top front edge clicked at its middle (live tr96-line): the point resolves to
/// nothing, so the chip is "Missing Edge point" and the feature fails with Part 1 unmoved.
#[test]
fn a_transform_line_from_an_edge_point_is_missing() {
    use noshape_model::reference::Inference;
    let mut s = block();
    let r = s.ok();
    let (id, edge) = (r.context.bodies[0].id.clone(), edge_near(&r, 0, DVec3::new(0.05, 0.0, 0.025)));
    let point = Reference::Implicit { on: Box::new(edge), inference: Inference::Midpoint };
    let picked = point.clone();
    s.add("transform", move |pv| {
        pv.set("entities", ParamValue::Query(vec![Reference::Body(id)]));
        pv.set("transformType", ParamValue::Enum("TRANSLATION_ENTITY".into()));
        pv.set("transformLine", ParamValue::Query(vec![picked]));
    });
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!((st.status, st.missing_refs.clone()), (FeatureStatus::Error, vec![point]));
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(bb.min.x, 0.0, 1e-9) && near(bb.max.z, 0.025, 1e-9), "unmoved: {bb:?}");
}

/// 100 x 50 x 25 mm block on the Top plane.
fn block() -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 50.0), (0.0, 50.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("25 mm"));
    });
    s
}

fn top_plane_at(s: &mut Studio, z_mm: f64) -> FeatureId {
    s.add("cPlane", move |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr(&format!("{z_mm} mm")));
    })
}

#[test]
fn replace_face_extends_and_trims() {
    for (z, expect) in [(35.0, 35.0), (15.0, 15.0)] {
        let mut s = block();
        let pl = top_plane_at(&mut s, z);
        let r = s.ok();
        let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
        s.add("replaceFace", move |p| {
            p.set("replaceFaces", q(top));
            p.set("templateFace", q(Reference::FeaturePlane(pl)));
        });
        let r = s.ok();
        let v = mm(100.0) * mm(50.0) * mm(expect);
        assert!(near(volume(&r, 0), v, 1e-12), "replace to z = {z}: {} vs {v}", volume(&r, 0));
        assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 6, "neighbours merged");
    }
    // Offset from the template.
    let mut s = block();
    let pl = top_plane_at(&mut s, 30.0);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("replaceFace", move |p| {
        p.set("replaceFaces", q(top));
        p.set("templateFace", q(Reference::FeaturePlane(pl)));
        p.set("offset", expr("5 mm"));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0), mm(100.0) * mm(50.0) * mm(35.0), 1e-12));
}

/// A neighbour leaning off the replace direction is carried on in its own plane to the template, not walled square
/// (live: c2-curve-pattern-composite's bars on the arc reach their leaning end caps' planes, box within 5 µm): the
/// block's 5 mm end chamfer (x + z = 120 mm) meets the top raised to z = 35 at x = 85, and its cut down to z = 15 the
/// chamfer goes.
#[test]
fn replace_face_carries_a_leaning_neighbour_on_to_the_template() {
    for (z, expect) in [(35.0, 124375.0 + 50.0 * (1200.0 - 300.0)), (15.0, 100.0 * 50.0 * 15.0)] {
        let mut s = block();
        let r = s.ok();
        let e = edge_near(&r, 0, DVec3::new(mm(100.0), mm(25.0), mm(25.0)));
        s.add("chamfer", move |p| {
            p.set("entities", q(e));
            p.set("width", expr("5 mm"));
        });
        let pl = top_plane_at(&mut s, z);
        let r = s.ok();
        let top = face_at(&r, 0, DVec3::new(mm(47.5), mm(25.0), mm(25.0)));
        s.add("replaceFace", move |p| {
            p.set("replaceFaces", q(top));
            p.set("templateFace", q(Reference::FeaturePlane(pl)));
        });
        let r = s.ok();
        let v = expect * 1e-9;
        assert!(near(volume(&r, 0), v, 1e-12), "replace to z = {z}: {} vs {v}", volume(&r, 0));
        assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), if z > 25.0 { 7 } else { 6 }, "to z = {z}");
    }
}

/// The block with a 60 x 30 mm pocket `depth` deep from its top, its floor's edges filleted r 3 mm.
fn filleted_pocket(depth: f64) -> Studio {
    let mut s = block();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(20.0, 10.0), (80.0, 10.0), (80.0, 40.0), (20.0, 40.0)], true);
    let pl = top_plane_at(&mut s, 25.0);
    let ps = s.sketch(Reference::FeaturePlane(pl), sk);
    let pr = s.region(ps);
    s.add("extrude", move |p| {
        p.set("entities", q(pr));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("depth", expr(&format!("{depth} mm")));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    let z = mm(25.0 - depth);
    let edges: Vec<Reference> = [(50.0, 10.0), (50.0, 40.0), (20.0, 25.0), (80.0, 25.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), z))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("radius", expr("3 mm"));
    });
    s
}

/// Live er391-fail-edit-fix s3: a 100 mm fillet on one edge of a block fails with its edge red and its field at fault;
/// on two edges neither.
#[test]
fn a_too_big_fillet_on_one_edge_blames_its_field() {
    for n in [1, 2] {
        // Live's block, 40 x 30 x 10 mm.
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let r = s.ok();
        let edges: Vec<Reference> = [(20.0, 0.0), (20.0, 30.0)][..n].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(10.0)))).collect();
        let picked = edges.clone();
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(edges));
            p.set("radius", expr("100 mm"));
        });
        assert_eq!(s.last_status().0, FeatureStatus::Error, "{n} edges");
        let st = s.regen().display.features.last().unwrap().clone();
        let (want_refs, want_faulty) = if n == 1 { (picked, vec!["entities".to_string()]) } else { (Vec::new(), Vec::new()) };
        assert_eq!((st.error_refs, st.faulty), (want_refs, want_faulty), "{n} edges");
    }
}

/// Live hm1215-fillet-a s146: a 5 mm Fillet on the tangent edge between a 3 mm Fillet's face and the block's top fails
/// with "Could not fillet smooth edges.", its field ok and nothing blamed.
#[test]
fn a_fillet_of_a_smooth_edge_fails_without_blame() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let front = edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![front]));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let tangent = edge_near(&r, 0, DVec3::new(mm(20.0), mm(3.0), mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![tangent]));
        p.set("radius", expr("5 mm"));
    });
    let st = s.regen().display.features.last().unwrap().clone();
    assert_eq!((st.status, st.message.as_deref(), st.error_refs.len(), st.faulty.len()), (FeatureStatus::Error, Some("Could not fillet smooth edges."), 0, 0));
}

/// Live fillet-smooth-mix-1217's block, 40 x 30 x 10 mm with Fillet 1 R5 on its front right vertical edge, and a fillet
/// of `picks` (edges at these points) at `radius`: its status, message, volume (mm³) and faces.
fn smooth_mix(picks: &[DVec3], radius: &str, propagate: bool) -> (FeatureStatus, Option<String>, f64, usize) {
    smooth_mix_in(false, picks, radius, propagate)
}

/// [`smooth_mix`] in a studio saved before ScopeRule 24 (`legacy`) or a new one.
fn smooth_mix_in(legacy: bool, picks: &[DVec3], radius: &str, propagate: bool) -> (FeatureStatus, Option<String>, f64, usize) {
    let mut s = Studio::new();
    s.ps.legacy_smooth_picks = legacy;
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let corner = edge_near(&r, 0, DVec3::new(mm(40.0), 0.0, mm(5.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![corner]));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let picks: Vec<Reference> = picks.iter().map(|&at| edge_near(&r, 0, at)).collect();
    let radius = radius.to_string();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr(&radius));
        p.set("tangentPropagation", ParamValue::Bool(propagate));
    });
    let r = s.regen();
    let st = r.display.features.last().unwrap().clone();
    (st.status, st.message, volume(&r, 0) * 1e9, r.context.bodies[0].shape.faces().len())
}

/// The smooth edge of [`smooth_mix`]'s Fillet 1 to the front face, picked with another edge `other`: built as `other`
/// alone, `live` mm³.
fn smooth_mix_as_alone(other: DVec3, radius: &str, propagate: bool, live: f64) {
    let smooth = DVec3::new(mm(35.0), 0.0, mm(5.0));
    let alone = smooth_mix(&[other], radius, propagate);
    let mixed = smooth_mix(&[smooth, other], radius, propagate);
    assert_eq!((mixed.0, mixed.1.as_deref()), (FeatureStatus::Ok, None), "{radius} propagate {propagate}");
    assert!(near(mixed.2, alone.2, 1e-6) && mixed.3 == alone.3, "{radius} propagate {propagate}: {mixed:?} vs alone {alone:?}");
    assert!(near(mixed.2, live, 0.01), "{radius} propagate {propagate}: {} mm³ vs live {live}", mixed.2);
}

/// Live fillet-smooth-mix-1217: Fillet 1's smooth edge to the front face picked with other edges gives the other picks'
/// result alone, without a warning, and picked alone fails with "Could not fillet smooth edges.".
#[test]
fn a_smooth_edge_among_fillet_picks_is_dropped() {
    let (status, message, v, _) = smooth_mix(&[DVec3::new(mm(35.0), 0.0, mm(5.0))], "2 mm", true);
    assert_eq!((status, message.as_deref()), (FeatureStatus::Error, Some("Could not fillet smooth edges.")));
    assert!(near(v, 11946.35, 0.01), "smooth alone leaves Fillet 1's {v} mm³");
    let (back, front) = (DVec3::new(mm(20.0), mm(30.0), mm(10.0)), DVec3::new(mm(20.0), 0.0, mm(10.0)));
    smooth_mix_as_alone(back, "2 mm", true, 11912.01);
    smooth_mix_as_alone(front, "4.5 mm", true, 11658.34);
}

/// Live fillet-smooth-mix-1217: the smooth edge with the back edge at 25 mm, or the front edge at 4.5 mm without tangent
/// propagation, builds as the other edge alone (rounding the smooth edge too fails).
#[test]
fn a_smooth_edge_with_a_25_mm_back_round_is_dropped() {
    smooth_mix_as_alone(DVec3::new(mm(20.0), mm(30.0), mm(10.0)), "25 mm", true, 7537.54);
    smooth_mix_as_alone(DVec3::new(mm(20.0), 0.0, mm(10.0)), "4.5 mm", false, 11782.73);
}

/// A studio saved before ScopeRule 24 rounds a smooth pick with its sharp ones, as it did: with the 25 mm back round it
/// fails (saved documents keep their results, DECISIONS 5b3a84a737); the smooth pick alone fails as in a new one.
#[test]
fn a_smooth_pick_among_sharp_ones_is_rounded_in_a_studio_saved_before() {
    let (smooth, back) = (DVec3::new(mm(35.0), 0.0, mm(5.0)), DVec3::new(mm(20.0), mm(30.0), mm(10.0)));
    assert_eq!(smooth_mix_in(true, &[smooth, back], "25 mm", true).0, FeatureStatus::Error);
    let (status, message, ..) = smooth_mix_in(true, &[smooth], "2 mm", true);
    assert_eq!((status, message.as_deref()), (FeatureStatus::Error, Some("Could not fillet smooth edges.")));
}

/// A groove's floor edges picked with its rim round's tangent edges: rounded as the floor edges alone, the smooth picks
/// dropped (live smooth-mix-1217b A and B: 14 faces, 44922.743339 mm³); the tangent edges alone fail (C).
#[test]
fn a_grooves_floor_round_drops_its_rim_rounds_tangent_picks() {
    let run = |picks: &[(f64, f64)]| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("20 mm"));
        });
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(-5.0, 15.0), (65.0, 15.0), (65.0, 25.0), (-5.0, 25.0)], true);
        let pl = top_plane_at(&mut s, 20.0);
        let gs = s.sketch(Reference::FeaturePlane(pl), sk);
        let groove = s.region(gs);
        s.add("extrude", move |p| {
            p.set("entities", q(groove));
            p.set("operationType", en("REMOVE"));
            p.set("defaultScope", ParamValue::Bool(true));
            p.set("depth", expr("5 mm"));
            p.set("oppositeDirection", ParamValue::Bool(true));
        });
        let r = s.ok();
        let rims: Vec<Reference> = [15.0, 25.0].iter().map(|&y| edge_near(&r, 0, DVec3::new(mm(30.0), mm(y), mm(20.0)))).collect();
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(rims));
            p.set("radius", expr("2 mm"));
        });
        let r = s.ok();
        let picks: Vec<Reference> = picks.iter().map(|&(y, z)| edge_near(&r, 0, DVec3::new(mm(30.0), mm(y), mm(z)))).collect();
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr("1 mm"));
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap().clone();
        (st.status, st.message, volume(&r, 0) * 1e9, r.context.bodies[0].shape.faces().len())
    };
    let (floor, tangent) = ([(15.0, 15.0), (25.0, 15.0)], [(15.0, 18.0), (25.0, 18.0)]);
    let both = run(&[floor[0], floor[1], tangent[0], tangent[1]]);
    let alone = run(&floor);
    for (take, got) in [("A", &both), ("B", &alone)] {
        assert_eq!((got.0, got.1.as_deref(), got.3), (FeatureStatus::Ok, None, 14), "{take}: {got:?}");
        assert!(near(got.2, 44922.743339, 0.01), "{take}: {} mm³", got.2);
    }
    let smooth = run(&tangent);
    assert_eq!((smooth.0, smooth.1.as_deref()), (FeatureStatus::Error, Some("Could not fillet smooth edges.")));
}

/// An edge whose faces are tangent at its middle only isn't a smooth edge: a loft through three profiles whose corner
/// at x 10 mm is straight in the middle one and bent 17° in the end ones.
#[test]
fn an_edge_tangent_only_at_its_middle_is_not_smooth() {
    let mut s = Studio::new();
    let mut profiles = Vec::new();
    for (z, h) in [(0.0, 3.0), (10.0, 0.0), (20.0, 3.0)] {
        let plane = if z > 0.0 {
            Reference::FeaturePlane(s.add("cPlane", move |p| {
                p.set("entities", q(Reference::Plane(DatumPlane::Top)));
                p.set("offset", expr(&format!("{z} mm")));
            }))
        } else {
            Reference::Plane(DatumPlane::Top)
        };
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (10.0, 0.0), (20.0, h), (20.0, 10.0), (0.0, 10.0)], true);
        let sid = s.sketch(plane, sk);
        profiles.push(s.region(sid));
    }
    s.add("loft", move |p| {
        p.set("sheetProfilesArray", ParamValue::Array(profiles.iter().map(|r| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(r.clone()));
            v
        }).collect()));
    });
    let r = s.ok();
    let corner = edge_near(&r, 0, DVec3::new(mm(10.0), 0.0, mm(10.0)));
    // (Its faces' normals at its middle and near its end.)
    let shape = &r.context.bodies[0].shape;
    let ei = r.context.bodies[0].edges.iter().position(|e| Reference::Edge((**e).clone()) == corner).unwrap();
    let (faces, ef) = (shape.faces(), shape.edge_faces().unwrap());
    let dot = |z: f64| {
        let n: Vec<DVec3> = ef[ei].iter().map(|&f| {
            let pr = faces[f as usize].project_point(DVec3::new(mm(10.0), 0.0, mm(z))).unwrap();
            faces[f as usize].normal_at_uv(pr.u, pr.v).unwrap().normalize()
        }).collect();
        n[0].dot(n[1])
    };
    assert!(dot(10.0) > 1.0 - 1e-9 && dot(2.0) < 0.999, "normals' dot {} at its middle, {} near its end", dot(10.0), dot(2.0));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![corner]));
        p.set("radius", expr("1 mm"));
    });
    let st = s.regen().display.features.last().unwrap().clone();
    assert_ne!(st.message.as_deref(), Some("Could not fillet smooth edges."), "{:?}", st.status);
}

/// Replace face rolls the fillets round the replaced face again against the template (live: c2-replace-face-exercise's
/// pocket floor, its fillets to the walls rolled at the new floor): as the pocket cut to the template.
#[test]
fn replace_face_rolls_its_fillets_again() {
    let reference = filleted_pocket(10.0).ok();
    let mut s = filleted_pocket(15.0);
    let pl = top_plane_at(&mut s, 15.0);
    let r = s.ok();
    let faces = r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
    let floor = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(10.0)));
    s.add("replaceFace", move |p| {
        p.set("replaceFaces", q(floor));
        p.set("templateFace", q(Reference::FeaturePlane(pl)));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0), volume(&reference, 0), 1e-12), "{} vs the pocket cut to it {}", volume(&r, 0), volume(&reference, 0));
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), faces, "the fillets rolled again, none added");
    assert_eq!(cylinder_radii(&r, 0).iter().filter(|&&x| (x - mm(3.0)).abs() < 1e-9).count(), cylinder_radii(&reference, 0).iter().filter(|&&x| (x - mm(3.0)).abs() < 1e-9).count());
}

/// Replace face of a drafted pocket's floor with a cylinder: its corners, where the floor fillets meet the corner's,
/// rolled again as spheres, as live (c2-replace-face-exercise's Replace face 1: one or two of OCCT's four were
/// patches, by the order its fillets were added, the part lopsided and +19 mm³). The pocket is symmetric, so is the
/// part.
#[test]
fn replace_face_onto_a_cylinder_rolls_every_corner_as_a_sphere() {
    let mut s = block();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(20.0, 10.0), (80.0, 10.0), (80.0, 40.0), (20.0, 40.0)], true);
    let pl = top_plane_at(&mut s, 25.0);
    let ps = s.sketch(Reference::FeaturePlane(pl), sk);
    let pr = s.region(ps);
    s.add("extrude", move |p| {
        p.set("entities", q(pr));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("depth", expr("15 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
        p.set("hasDraft", ParamValue::Bool(true));
        p.set("draftAngle", expr("10 deg"));
    });
    let r = s.ok();
    let nearest = |r: &RegenResult, p: DVec3| -> Reference {
        let b = &r.context.bodies[0];
        let v = noshape_kernel::make_vertex(p).unwrap();
        let d = |e: &noshape_kernel::Shape| noshape_kernel::distance(&v, e).map(|d| d.distance).unwrap_or(1.0);
        let edges = b.shape.edges();
        let i = (0..edges.len()).min_by(|&i, &j| d(&edges[i]).total_cmp(&d(&edges[j]))).unwrap();
        Reference::Edge((*b.edges[i]).clone())
    };
    let t = 15.0 * 10f64.to_radians().tan();
    let at = [(50.0, 10.0 + t, 10.0), (50.0, 40.0 - t, 10.0), (20.0 + t, 25.0, 10.0), (80.0 - t, 25.0, 10.0), (20.0 + t / 2.0, 10.0 + t / 2.0, 17.5), (80.0 - t / 2.0, 10.0 + t / 2.0, 17.5), (20.0 + t / 2.0, 40.0 - t / 2.0, 17.5), (80.0 - t / 2.0, 40.0 - t / 2.0, 17.5)];
    let edges: Vec<Reference> = at.iter().map(|&(x, y, z)| nearest(&r, DVec3::new(mm(x), mm(y), mm(z)))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("radius", expr("3 mm"));
    });
    // The template: a cylinder along Y, R 100 mm, 3 mm over the floor's middle.
    let mut sk = noshape_sketch::Sketch::new();
    let arc = sk.add_arc_angles(DVec2::new(mm(50.0), mm(113.0)), mm(100.0), -2.0 * PI / 3.0, -PI / 3.0).0;
    let ts = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    s.add("extrude", move |p| {
        p.set("bodyType", en("SURFACE"));
        p.set("surfaceEntities", entities(ts, &[arc]));
        p.set("depth", expr("200 mm"));
        p.set("symmetric", ParamValue::Bool(true));
    });
    let r = s.ok();
    let floor = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(10.0)));
    let template = Reference::Face((*r.context.bodies[1].faces[0]).clone());
    s.add("replaceFace", move |p| {
        p.set("replaceFaces", q(floor));
        p.set("templateFace", q(template));
        p.set("oppositeSense", ParamValue::Bool(true));
    });
    let r = s.ok();
    let part = &r.context.bodies[0].shape;
    let spheres = part.faces().iter().filter(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Sphere { .. })).count();
    assert_eq!(spheres, 4, "the pocket's corners");
    let c = noshape_kernel::volume_properties(part).unwrap().center;
    assert!((c.x - mm(50.0)).abs() < 1e-8 && (c.y - mm(25.0)).abs() < 1e-8, "centre {c:?}");
}

/// Live c2-genesis-trunk-hanger: a side face tilted by Move face keeps its edges' directions (Parasolid tilts the face,
/// its top edge runs as before), so a Move face rotating about that edge turns as live.
#[test]
fn move_face_rotate_keeps_the_tilted_faces_edge_directions() {
    // The top edge of the x = 0 side: along y at z 25, the one nearest x 0.
    let top_left = |r: &RegenResult| -> DVec3 {
        let edges = r.context.bodies[0].shape.edges();
        let (a, b) = edges
            .iter()
            .filter_map(|e| e.endpoints().ok())
            .filter(|(a, b)| (a.z - mm(25.0)).abs() < 1e-9 && (b.z - mm(25.0)).abs() < 1e-9 && (a.x - b.x).abs() < 1e-9 && (a.x + b.x).abs() < mm(30.0))
            .min_by(|x, y| x.0.x.abs().total_cmp(&y.0.x.abs()))
            .expect("the top left edge");
        (b - a).normalize()
    };
    for angle in ["20 deg", "-20 deg"] {
        let mut s = block();
        let r = s.ok();
        let before = top_left(&r);
        let left = face_at(&r, 0, DVec3::new(0.0, mm(25.0), mm(12.5)));
        let axis = edge_mid(&r, DVec3::new(0.0, mm(25.0), 0.0));
        s.add("moveFace", move |p| {
            p.set("moveFaces", q(left));
            p.set("moveFaceType", en("ROTATE"));
            p.set("axis", q(axis));
            p.set("angle", expr(angle));
        });
        let r = s.ok();
        let t = mm(25.0) * 20f64.to_radians().tan();
        let v = mm(100.0) * mm(50.0) * mm(25.0);
        let got = volume(&r, 0);
        assert!(near(got, v + 0.5 * mm(50.0) * mm(25.0) * t, 1e-12) || near(got, v - 0.5 * mm(50.0) * mm(25.0) * t, 1e-12), "{angle}: {got}");
        assert!(top_left(&r).dot(before) > 1.0 - 1e-9, "{angle}: the tilted face's top edge runs {:?}, before {before:?}", top_left(&r));
    }
}

/// Move face Rotate that turns a side past the face it's turned about (100 degrees about its bottom edge) is an error, as
/// live's (mf132-rotate-100): the plane is the one 80 degrees the other way gives, with the part on its wrong side.
#[test]
fn move_face_rotated_past_its_neighbour_is_an_error() {
    for angle in ["100 deg", "-100 deg", "260 deg"] {
        let mut s = block();
        let r = s.ok();
        let left = face_at(&r, 0, DVec3::new(0.0, mm(25.0), mm(12.5)));
        let axis = edge_mid(&r, DVec3::new(0.0, mm(25.0), 0.0));
        s.add("moveFace", move |p| {
            p.set("moveFaces", q(left));
            p.set("moveFaceType", en("ROTATE"));
            p.set("axis", q(axis));
            p.set("angle", expr(angle));
        });
        assert_eq!(s.last_status(), (FeatureStatus::Error, "Could not transform selected faces as requested.".to_string()), "{angle}");
    }
}

/// Live c2-genesis-trunk-hanger Split 4: the straight edges a plane splits into faces run toward the + side of their
/// largest component, whichever way the face looks (its edges along y run +y on faces tilted either way).
#[test]
fn split_face_by_a_plane_runs_its_new_edges_up() {
    let mut s = block();
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Right)));
        p.set("offset", expr("50 mm"));
    });
    let r = s.ok();
    let faces: Vec<Reference> = [(25.0, 25.0), (25.0, 0.0), (0.0, 12.5), (50.0, 12.5)].iter().map(|&(y, z)| face_at(&r, 0, DVec3::new(mm(50.0), mm(y), mm(z)))).collect();
    s.add("splitPart", move |p| {
        p.set("splitType", en("FACE"));
        p.set("faceTargets", ParamValue::Query(faces));
        p.set("faceTools", q(Reference::FeaturePlane(pl)));
    });
    let r = s.ok();
    let new: Vec<DVec3> = r.context.bodies[0].shape.edges().iter().filter_map(|e| e.endpoints().ok()).filter(|(a, b)| (a.x - mm(50.0)).abs() < 1e-9 && (b.x - mm(50.0)).abs() < 1e-9).map(|(a, b)| b - a).collect();
    assert_eq!(new.len(), 4, "a new edge on each split face");
    for d in new {
        assert!(d.y > 1e-9 || d.z > 1e-9, "a new edge runs {d:?}");
    }
}

#[test]
fn move_face_rotate_up_to_translate_and_create() {
    // Rotate the top face about its back edge by 10 degrees (tilts down to the front).
    let mut s = block();
    let mut sk = noshape_sketch::Sketch::new();
    let ax = polyline(&mut sk, &[(0.0, 50.0), (100.0, 50.0)], false);
    let pl = top_plane_at(&mut s, 25.0);
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("moveFace", move |p| {
        p.set("moveFaces", q(top));
        p.set("moveFaceType", en("ROTATE"));
        p.set("axis", entities(sid, &ax));
        p.set("angle", expr("10 deg"));
    });
    let r = s.ok();
    let drop = mm(50.0) * (10f64).to_radians().tan();
    let v = mm(100.0) * (mm(50.0) * mm(25.0) - 0.5 * mm(50.0) * drop);
    let v2 = mm(100.0) * (mm(50.0) * mm(25.0) + 0.5 * mm(50.0) * drop);
    let got = volume(&r, 0);
    assert!(near(got, v, 1e-11) || near(got, v2, 1e-11), "rotated volume {got} vs {v} / {v2}");

    // Offset up to a plane.
    let mut s = block();
    let pl = top_plane_at(&mut s, 40.0);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("moveFace", move |p| {
        p.set("moveFaces", q(top));
        p.set("limitType", en("UP_TO_ENTITY"));
        p.set("limitQuery", q(Reference::FeaturePlane(pl)));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0), mm(100.0) * mm(50.0) * mm(40.0), 1e-12), "up to {}", volume(&r, 0));

    // Translate a hole sideways (non-planar face).
    let mut s = block();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(30.0), mm(25.0)), mm(5.0));
    let pl = top_plane_at(&mut s, 25.0);
    let hs = s.sketch(Reference::FeaturePlane(pl), sk);
    let hr = s.region(hs);
    s.add("extrude", move |p| {
        p.set("entities", q(hr));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("endBound", en("THROUGH_ALL"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    let v0 = volume(&r, 0);
    let b = &r.context.bodies[0];
    let holes: Vec<Reference> = b.shape.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect();
    assert!(!holes.is_empty());
    s.add("moveFace", move |p| {
        p.set("moveFaces", ParamValue::Query(holes));
        p.set("moveFaceType", en("TRANSLATE"));
        p.set("direction", q(Reference::Plane(DatumPlane::Right)));
        p.set("translationDistance", expr("20 mm"));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0), v0, 1e-12), "hole moved, same volume");
    let cyl = r.context.bodies[0].shape.faces().into_iter().find(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { .. })).unwrap();
    let c = cyl.bounding_box(true).unwrap().center();
    assert!(near(c.x, mm(50.0), 1e-6) || near(c.x, mm(10.0), 1e-6), "hole center {c:?}");

    // Create: offset copy of the top face as a new surface.
    let mut s = block();
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("moveFace", move |p| {
        p.set("outputType", en("CREATE"));
        p.set("surfacesAndFaces", q(top));
        p.set("offsetDistance", expr("5 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let surf = &r.context.bodies[1];
    assert_eq!(surf.kind, noshape_model::display::BodyKind::Surface);
    let bb = surf.shape.bounding_box(true).unwrap();
    assert!(near(bb.max.z, mm(30.0), 1e-6), "{bb:?}");
}

/// FILLET-FULLROUND-GENERAL: a full round on a drafted rib (sides not parallel): every section the circle tangent to
/// both sides and the top, a cylinder along the rib. Section (-5, 0) (5, 0) (3, 20) (-3, 20), 40 long: r = 60 / (20.0998
/// - 2) mm, centre 20 - r up.
#[test]
fn a_full_round_on_a_drafted_rib_is_tangent_to_both_sides_and_the_top() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-5.0, 0.0), (5.0, 0.0), (3.0, 20.0), (-3.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("40 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    // The faces by their outward normals: sides tilt out, top +Z.
    let pick = |want: DVec3| -> Reference {
        let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want.normalize()) > 0.999)).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let (s1, s2, top) = (pick(DVec3::new(-20.0, 0.0, 2.0)), pick(DVec3::new(20.0, 0.0, 2.0)), pick(DVec3::Z));
    let v0 = volume(&r, 0);
    s.add("fillet", move |p| {
        p.set("filletType", en("FULL_ROUND"));
        p.set("side1Face", q(s1));
        p.set("side2Face", q(s2));
        p.set("centerFaces", q(top));
    });
    let r = s.ok();
    let len = (20.0f64 * 20.0 + 2.0 * 2.0).sqrt();
    let rr = 60.0 / (len - 2.0);
    assert!(r.context.bodies[0].shape.faces().iter().any(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { radius, .. } if near(radius, mm(rr), 1e-9))));
    // Removed: between the sides above the tangent points, less the arc's segment above the centre.
    let c = 20.0 - rr;
    let n = DVec2::new(20.0, 2.0) / len;
    let t = DVec2::new(n.x * rr, c + n.y * rr);
    let corner = |y: f64| 5.0 - 2.0 * y / 20.0;
    // The trapezoid between y = t.y and 20, less the circle's part above y = t.y (a segment of half-angle acos(n.y)).
    let trapezoid = (corner(t.y) + corner(20.0)) * (20.0 - t.y);
    let half = (n.y).acos();
    let segment = rr * rr * (half - half.sin() * half.cos());
    let removed = (trapezoid - segment) * 40.0;
    assert!(near(v0 - volume(&r, 0), mm(1.0).powi(3) * removed, 1e-6), "{} vs {}", (v0 - volume(&r, 0)) * 1e9, removed);
}

/// A full round on a low ridge whose slopes meet 1.4 mm over its 6 mm top (live depth batch 3's "ridge", 11-26): one
/// part, the top rounded between the slopes. Section (-20, 0) (20, 0) (3, 8) (-3, 8), 30 long: r = 24 / (L - 17) mm
/// with L = 353^0.5, centre 8 - r up.
#[test]
fn a_full_round_on_a_ridge_whose_slopes_meet_just_over_its_top_keeps_one_part() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-20.0, 0.0), (20.0, 0.0), (3.0, 8.0), (-3.0, 8.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("30 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let pick = |want: DVec3| -> Reference {
        let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want.normalize()) > 0.999)).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let (s1, s2, top) = (pick(DVec3::new(-8.0, 0.0, 17.0)), pick(DVec3::new(8.0, 0.0, 17.0)), pick(DVec3::Z));
    let v0 = volume(&r, 0);
    s.add("fillet", move |p| {
        p.set("filletType", en("FULL_ROUND"));
        p.set("side1Face", q(s1));
        p.set("side2Face", q(s2));
        p.set("centerFaces", q(top));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let len = 353.0f64.sqrt();
    let rr = 24.0 / (len - 17.0);
    assert!(r.context.bodies[0].shape.faces().iter().any(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { radius, .. } if near(radius, mm(rr), 1e-9))));
    let n = DVec2::new(8.0, 17.0) / len;
    let t = DVec2::new(n.x * rr, 8.0 - rr + n.y * rr);
    let half_width = |z: f64| (160.0 - 17.0 * z) / 8.0;
    let trapezoid = (half_width(t.y) + half_width(8.0)) * (8.0 - t.y);
    let half = n.y.acos();
    let segment = rr * rr * (half - half.sin() * half.cos());
    let removed = (trapezoid - segment) * 30.0;
    assert!(near(v0 - volume(&r, 0), mm(1.0).powi(3) * removed, 1e-6), "{} vs {}", (v0 - volume(&r, 0)) * 1e9, removed);
}

/// Live (depth batch 3, fillet-full-round-ok): a Full round marks the first of its three selections still empty, First
/// side face, then Second side face, then Faces to round.
#[test]
fn a_full_round_names_its_first_empty_selection() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    // (12 mm tall: the R10 round stays on its sides, live ev1212-fillet-full-round s84.)
    polyline(&mut sk, &[(-10.0, 0.0), (10.0, 0.0), (10.0, 12.0), (-10.0, 12.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("30 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let pick = |want: DVec3| -> Reference {
        let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want) > 0.999)).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let (s1, s2, top) = (pick(DVec3::NEG_X), pick(DVec3::X), pick(DVec3::Z));
    let picks = [s1, s2, top];
    s.add("fillet", |f| f.set("filletType", en("FULL_ROUND")));
    for (n, want) in [(0, Some("side1Face")), (1, Some("side2Face")), (2, Some("centerFaces")), (3, None)] {
        let params = &mut s.ps.features.last_mut().unwrap().params;
        for (k, id) in ["side1Face", "side2Face", "centerFaces"].iter().enumerate() {
            params.set(id, ParamValue::Query(picks[..n].get(k).cloned().into_iter().collect()));
        }
        let st = s.regen().display.features.last().unwrap().clone();
        match want {
            Some(field) => assert_eq!((st.message.as_deref(), st.faulty), (Some("Select a first side face, a second side face, and one or more faces to round."), vec![field.to_string()]), "{n} picked"),
            None => assert!(st.message.is_none(), "{:?}", st.message),
        }
    }
}

/// Live ev1212-fillet-full-round-undo-redo s80-83: a full round that fails on its faces has its three fields at fault
/// (here a block's front face to round between its front and back).
#[test]
fn a_full_round_that_fails_blames_its_three_fields() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let pick = |want: DVec3| -> Reference {
        let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want) > 0.999)).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let (front, back, center) = (pick(DVec3::NEG_Y), pick(DVec3::Y), pick(DVec3::NEG_Y));
    s.add("fillet", move |f| {
        f.set("filletType", en("FULL_ROUND"));
        f.set("side1Face", ParamValue::Query(vec![front]));
        f.set("side2Face", ParamValue::Query(vec![back]));
        f.set("centerFaces", ParamValue::Query(vec![center]));
    });
    let st = s.regen().display.features.last().unwrap().clone();
    assert_eq!(st.status, FeatureStatus::Error, "{:?}", st.message);
    assert_eq!(st.faulty, vec!["side1Face", "side2Face", "centerFaces"], "{:?}", st.message);
}

/// Live ev1212-fillet-full-round-undo-redo s84: the top of a 30 mm wide block rounded between its front and back (R15)
/// fails 10 mm tall, the round past the sides' bottom edges, its three fields at fault; 20 mm tall it builds.
#[test]
fn a_full_round_taller_than_its_sides_fails() {
    for (depth, fails) in [("10 mm", true), ("20 mm", false)] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(depth));
        });
        let r = s.ok();
        let b = &r.context.bodies[0];
        let pick = |want: DVec3| -> Reference {
            let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want) > 0.999)).unwrap();
            Reference::Face((*b.faces[i]).clone())
        };
        let (front, back, top) = (pick(DVec3::NEG_Y), pick(DVec3::Y), pick(DVec3::Z));
        s.add("fillet", move |f| {
            f.set("filletType", en("FULL_ROUND"));
            f.set("side1Face", ParamValue::Query(vec![front]));
            f.set("side2Face", ParamValue::Query(vec![back]));
            f.set("centerFaces", ParamValue::Query(vec![top]));
        });
        let st = s.regen().display.features.last().unwrap().clone();
        let faulty: Vec<&str> = if fails { vec!["side1Face", "side2Face", "centerFaces"] } else { Vec::new() };
        assert_eq!((st.status == FeatureStatus::Error, st.faulty), (fails, faulty.iter().map(|f| f.to_string()).collect::<Vec<_>>()), "{depth}: {:?}", st.message);
    }
}

/// Live 2306 E: a full round on a rib tapering along its length (Top (0,−5) (40,−3) (40,3) (0,5), 20 up; sides the two
/// slanted long faces, center the top) is one CONE, 6,119.2357 mm³ (the drafted rib above: 6,251.0565).
#[test]
fn a_full_round_on_a_tapered_rib_is_a_cone_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, -5.0), (40.0, -3.0), (40.0, 3.0), (0.0, 5.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let pick = |want: DVec3| -> Reference {
        let i = b.shape.faces().iter().position(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().dot(want.normalize()) > 0.999)).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let (s1, s2, top) = (pick(DVec3::new(2.0, -40.0, 0.0)), pick(DVec3::new(2.0, 40.0, 0.0)), pick(DVec3::Z));
    s.add("fillet", move |p| {
        p.set("filletType", en("FULL_ROUND"));
        p.set("side1Face", q(s1));
        p.set("side2Face", q(s2));
        p.set("centerFaces", q(top));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert_eq!(shape.faces().len(), 6);
    let cones: Vec<f64> = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cone { .. }))).map(|f| f.area().unwrap() * 1e6).collect();
    assert!(cones.len() == 1 && (cones[0] - 503.1114).abs() < 1e-3, "{cones:?}");
    let v = volume(&r, 0) * 1e9;
    assert!((v - 6119.2357).abs() < 1e-2, "{v} mm³, live 6119.2357");
}

#[test]
fn full_round_fillet_parting_draft_swept_blend() {
    // Full round on a 100 x 10 x 25 rib: the top becomes a half cylinder of R5.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 10.0), (0.0, 10.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("25 mm"));
    });
    let r = s.ok();
    let (s1, s2, top) = (
        face_at(&r, 0, DVec3::new(mm(50.0), 0.0, mm(12.5))),
        face_at(&r, 0, DVec3::new(mm(50.0), mm(10.0), mm(12.5))),
        face_at(&r, 0, DVec3::new(mm(50.0), mm(5.0), mm(25.0))),
    );
    s.add("fillet", move |p| {
        p.set("filletType", en("FULL_ROUND"));
        p.set("side1Face", q(s1));
        p.set("side2Face", q(s2));
        p.set("centerFaces", q(top));
    });
    let r = s.ok();
    let v = mm(100.0) * (mm(10.0) * mm(20.0) + PI * mm(5.0).powi(2) * 0.5);
    assert!(near(volume(&r, 0), v, 1e-12), "full round volume {} vs {v}", volume(&r, 0));
    assert!(r.context.bodies[0].shape.faces().iter().any(|f| matches!(f.face_surface().unwrap(), noshape_kernel::Surface::Cylinder { radius, .. } if near(radius, mm(5.0), 1e-9))));

    // Parting line draft: the bottom edges of the block, sides drafted 5 deg (one sided).
    let mut s = block();
    let r = s.ok();
    let b = &r.context.bodies[0];
    let bottom: Vec<Reference> = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let (a, c) = e.endpoints().unwrap();
            a.z.abs() < 1e-9 && c.z.abs() < 1e-9
        })
        .map(|(i, _)| Reference::Edge((*b.edges[i]).clone()))
        .collect();
    assert_eq!(bottom.len(), 4);
    s.add("draft", move |p| {
        p.set("draftFeatureType", en("PARTING_LINE"));
        p.set("pullDirectionEntity", q(Reference::Plane(DatumPlane::Top)));
        p.set("partingEdges", ParamValue::Query(bottom));
        p.set("angle", expr("5 deg"));
    });
    let r = s.ok();
    let (h, tn) = (mm(25.0), 5f64.to_radians().tan());
    let a1 = mm(100.0) * mm(50.0);
    let a2 = (mm(100.0) - 2.0 * h * tn) * (mm(50.0) - 2.0 * h * tn);
    let am = (mm(100.0) - h * tn) * (mm(50.0) - h * tn);
    let v = h / 6.0 * (a1 + a2 + 4.0 * am);
    assert!(near(volume(&r, 0), v, 1e-11), "parting draft volume {} vs {v}", volume(&r, 0));

    // Swept profile face blend along a spine parallel to the edge = rolling ball.
    let mut s = block();
    let r = s.ok();
    let (side, top) = (face_at(&r, 0, DVec3::new(mm(50.0), 0.0, mm(12.5))), face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0))));
    let spine = edge_mid(&r, DVec3::new(mm(50.0), 0.0, mm(25.0)));
    s.add("faceBlend", move |p| {
        p.set("side1", q(side));
        p.set("side2", q(top));
        p.set("crossSection", en("SWEPT_PROFILE"));
        p.set("spine", q(spine));
        // (A spine blend refuses tangent propagation, the default: live 2333.)
        p.set("propagation", ParamValue::Bool(false));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let v = mm(100.0) * mm(50.0) * mm(25.0) - mm(100.0) * (mm(5.0).powi(2) - PI * mm(5.0).powi(2) / 4.0);
    assert!(near(volume(&r, 0), v, 1e-12), "swept blend volume {}", volume(&r, 0));
}

/// Live (live2 11-17 range-error): a value a variable gives that is out of its parameter's range is
/// PARAMETER_OUT_OF_RANGE at regeneration ("Error regenerating: a parameter is out of range."; c2-config-parts-standoffs'
/// Hole 2), while a typed one is the dialog's "A parameter value is not valid." (an Extrude's depth past 500 m).
#[test]
fn a_variables_value_out_of_range_is_out_of_range() {
    for (depth, words) in [("#h * 200000", "Error regenerating: a parameter is out of range."), ("1000 m", "A parameter value is not valid.")] {
        let mut s = Studio::new();
        s.add("assignVariable", |p| {
            p.set("name", ParamValue::Text("h".into()));
            p.set("variableType", en("LENGTH"));
            p.set("lengthValue", expr("5 mm"));
        });
        let c = circle_sketch(&mut s, 4.0);
        let rc = s.region(c);
        s.add("extrude", move |p| {
            p.set("entities", q(rc));
            p.set("depth", expr(depth));
        });
        assert_eq!(s.last_status(), (FeatureStatus::Error, words.to_string()), "{depth}");
    }
}

/// Live (skasm variables-1125 (3)): a length Variable valued `5 deg` fails naming its value, the sketch dimensioned by
/// it warns "Some dimension expressions could not be evaluated." and the Extrude by it can't find it.
#[test]
fn a_length_variable_valued_in_degrees_fails_as_live() {
    let mut s = Studio::new();
    let var = s.add("assignVariable", |p| {
        p.set("name", ParamValue::Text("a".into()));
        p.set("variableType", en("LENGTH"));
        p.set("lengthValue", expr("5 deg"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let c = sk.add_circle(DVec2::ZERO, mm(4.0));
    let cid = sk.add_constraint(noshape_sketch::ConstraintKind::Radius { curve: c, value: mm(4.0) }).unwrap();
    let mut data = SketchData { sketch: sk, ..Default::default() };
    data.dimension_exprs.insert(cid.0, ExprValue::new("#a"));
    let sketch = s.add("sketch", |p| {
        p.set("sketchPlane", q(Reference::Plane(DatumPlane::Top)));
        p.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    });
    let rc = s.region(sketch);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("#a"));
    });
    let r = s.regen();
    let status = |id: FeatureId| {
        let i = s.ps.features.iter().position(|f| f.id == id).unwrap();
        let f = &r.display.features[i];
        (f.status, f.message.clone().unwrap_or_default())
    };
    assert_eq!(status(var), (FeatureStatus::Error, "Cannot use 5 deg (angle) as length.".to_string()));
    assert_eq!(status(sketch), (FeatureStatus::Warning, "Some dimension expressions could not be evaluated.".to_string()));
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.clone().unwrap_or_default()), (FeatureStatus::Error, "Variable not found, is suppressed, or has not been set.".to_string()));
}

/// The user's path of 2026-12-28, scaled: an upper arc of exactly 180° and a lower one of 207°, tangent at the right.
/// Returns the arcs (lower, upper) and the path's length.
fn two_arc_path(sk: &mut noshape_sketch::Sketch) -> (noshape_sketch::EntityId, noshape_sketch::EntityId, f64) {
    let (c, r, joint) = (DVec2::new(mm(-2.5), 0.0), mm(32.5), DVec2::new(mm(30.0), 0.0));
    let turned = 207f64.to_radians();
    let lower = sk.add_arc(c, c + DVec2::from_angle(-turned) * r, joint);
    let upper = sk.add_arc(DVec2::ZERO, joint, -joint);
    for id in [lower, upper] {
        sk.set_clockwise(id, true);
        sk.set_construction(id, true).unwrap();
    }
    let (a, b) = (sk.endpoints(lower).unwrap().1, sk.endpoints(upper).unwrap().0);
    sk.add_constraint(noshape_sketch::ConstraintKind::Coincident { a, b }).unwrap();
    sk.add_constraint(noshape_sketch::ConstraintKind::Tangent { a: lower, b: upper }).unwrap();
    for id in [lower, upper] {
        sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: id }).unwrap();
    }
    (lower, upper, r * turned + mm(30.0) * PI)
}

/// SKETCH-SLOT-CAP-FOLDS-IN: a slot round two tangent arcs, its width a variable, keeps both ends round outwards at every
/// value the variable takes.
#[test]
fn a_slot_round_two_arcs_follows_its_width_variable() {
    let mut s = Studio::new();
    let var = s.add("assignVariable", |p| {
        p.set("name", ParamValue::Text("w".into()));
        p.set("variableType", en("LENGTH"));
        p.set("lengthValue", expr("0.8 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let (lower, upper, length) = two_arc_path(&mut sk);
    let (_, caps) = sk.slot_chains(&[upper, lower], mm(0.8)).unwrap();
    let width = sk.add_constraint(noshape_sketch::ConstraintKind::Diameter { curve: caps[0], value: mm(0.8) }).unwrap();
    let mut data = SketchData { sketch: sk, ..Default::default() };
    data.dimension_exprs.insert(width.0, ExprValue::new("#w"));
    let sketch = s.add("sketch", |p| {
        p.set("sketchPlane", q(Reference::Plane(DatumPlane::Top)));
        p.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    });
    let region = s.region(sketch);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("5 mm"));
    });
    for w in [0.8, 3.0, 0.4, 4.0, 1.2, 0.8] {
        let i = s.ps.features.iter().position(|f| f.id == var).unwrap();
        s.ps.features[i].params.set("lengthValue", expr(&format!("{w} mm")));
        let r = s.ok();
        let want = (length * mm(w) + PI * mm(w).powi(2) / 4.0) * mm(5.0);
        assert!(near(volume(&r, 0), want, want * 1e-5), "#w = {w}: {} mm³, not {}", volume(&r, 0) * 1e9, want * 1e9);
    }
}

/// Slots round paths without a size, all as wide as one variable says, which sets a line's length too: every path stays at
/// each value, as when one slot's width is typed.
#[test]
fn slots_on_one_width_variable_leave_their_paths() {
    let mut s = Studio::new();
    let var = s.add("assignVariable", |p| {
        p.set("name", ParamValue::Text("w".into()));
        p.set("variableType", en("LENGTH"));
        p.set("lengthValue", expr("1.2 mm"));
    });
    let at = |x: f64, r: f64, turned: f64| DVec2::new(mm(x), 0.0) + DVec2::from_angle(f64::to_radians(turned)) * mm(r);
    let mut data = SketchData::default();
    let sk = &mut data.sketch;
    let mut path = |arcs: &[(f64, f64, f64, f64)]| {
        let ids: Vec<_> = arcs.iter().map(|&(x, r, from, to)| sk.add_arc(DVec2::new(mm(x), 0.0), at(x, r, from), at(x, r, to))).collect();
        if let [upper, lower] = ids[..] {
            let (a, b) = (sk.endpoints(upper).unwrap().0, sk.endpoints(lower).unwrap().1);
            sk.add_constraint(noshape_sketch::ConstraintKind::Coincident { a, b }).unwrap();
        }
        let (_, caps) = sk.slot_chains(&ids, mm(1.2)).unwrap();
        let width = sk.add_constraint(noshape_sketch::ConstraintKind::Diameter { curve: caps[0], value: mm(1.2) }).unwrap();
        (ids, width)
    };
    let slots = [path(&[(0.0, 15.0, 0.0, 270.0)]), path(&[(70.0, 15.0, 0.0, 90.0)]), path(&[(200.0, 30.0, 0.0, 180.0), (197.5, 32.5, 153.0, 360.0)])];
    data.dimension_exprs.extend(slots.iter().map(|(_, width)| (width.0, ExprValue::new("#w"))));
    // A line's length changes with them.
    let bar = data.sketch.add_line(at(0.0, 60.0, -90.0), at(12.0, 60.0, -90.0));
    let length = data.sketch.add_constraint(noshape_sketch::ConstraintKind::Length { curve: bar, value: mm(12.0) }).unwrap();
    data.dimension_exprs.insert(length.0, ExprValue::new("#w * 10"));
    let arcs: Vec<_> = slots.iter().flat_map(|(ids, _)| ids.clone()).collect();
    let sketch = s.add("sketch", |p| {
        p.set("sketchPlane", q(Reference::Plane(DatumPlane::Top)));
        p.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    });
    let places = |r: &RegenResult| -> Vec<DVec2> {
        let sk = &r.context.sketches.iter().find(|x| x.feature == sketch).unwrap().sketch;
        arcs.iter().flat_map(|a| sk.entity(*a).unwrap().point_refs()).map(|p| sk.point(p).unwrap()).collect()
    };
    let drawn = places(&s.ok());
    for w in [0.3, 4.0, 0.8, 1.2] {
        let i = s.ps.features.iter().position(|f| f.id == var).unwrap();
        s.ps.features[i].params.set("lengthValue", expr(&format!("{w} mm")));
        let r = s.ok();
        let moved = places(&r).iter().zip(&drawn).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
        assert!(moved < 1e-9, "#w = {w}: a path moved by {} mm", moved * 1e3);
        let long = r.context.sketches.iter().find(|x| x.feature == sketch).and_then(|x| x.sketch.curve(bar)).unwrap().length();
        assert!(near(long, mm(w) * 10.0, 1e-9), "#w = {w}: the line is {} mm", long * 1e3);
        let regions = &r.display.sketches.iter().find(|x| x.feature == sketch).unwrap().regions;
        for turned in [mm(15.0) * 1.5 * PI, mm(15.0) * 0.5 * PI, mm(30.0) * PI + mm(32.5) * 207f64.to_radians()] {
            let want = turned * mm(w) + PI * mm(w).powi(2) / 4.0;
            assert!(regions.iter().any(|x| near(x.area, want, want * 1e-5)), "#w = {w}: no slot of {} mm²", want * 1e6);
        }
    }
}

/// A slot saved with both caps outside, round two arcs, one arc or a line, with a circle drawn on its end: it opens as it was
/// saved, to the curves' order, and the part's sides keep their names.
#[test]
fn a_saved_slot_with_its_caps_outside_opens_as_it_was() {
    use noshape_model::reference::{Role, TopoName};
    for path in ["two arcs", "one arc", "a line"] {
        let mut sk = noshape_sketch::Sketch::new();
        let ids = match path {
            "two arcs" => {
                let (lower, upper, _) = two_arc_path(&mut sk);
                vec![lower, upper]
            }
            "one arc" => vec![sk.add_arc(DVec2::ZERO, DVec2::new(mm(30.0), 0.0), DVec2::new(mm(-30.0), 0.0))],
            _ => vec![sk.add_line(DVec2::ZERO, DVec2::new(mm(30.0), mm(5.0)))],
        };
        let (_, caps) = sk.slot_chains(&ids, mm(0.8)).unwrap();
        sk.add_constraint(noshape_sketch::ConstraintKind::Diameter { curve: caps[0], value: mm(0.8) }).unwrap();
        for cap in caps {
            let end = sk.entity(cap).unwrap().center().unwrap();
            let disc = sk.add_circle(sk.point(end).unwrap(), mm(0.4));
            let centre = sk.entity(disc).unwrap().center().unwrap();
            sk.add_constraint(noshape_sketch::ConstraintKind::Coincident { a: centre, b: end }).unwrap();
        }
        sk.solve();
        let mut s = Studio::new();
        let sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let shown = s.regen();
        let picked: Vec<Reference> = shown.display.sketches.iter().find(|x| x.feature == sketch).unwrap().regions.iter().map(|r| Reference::SketchRegion { sketch, key: r.key.clone() }).collect();
        s.add("extrude", move |p| {
            p.set("entities", ParamValue::Query(picked));
            p.set("depth", expr("5 mm"));
        });
        let named = |r: &RegenResult| {
            let side = |n: &TopoName| matches!(n, TopoName::Face { role: Role::Side(_), .. });
            r.context.bodies[0].faces.iter().filter(|n| side(n)).map(|n| format!("{n:?}")).collect::<std::collections::BTreeSet<_>>()
        };
        let (before, saved) = (named(&s.ok()), serde_json::to_string(&s.ps).unwrap());
        s.ps = serde_json::from_str(&saved).unwrap();
        s.reg = Regenerator::new();
        assert_eq!(serde_json::to_string(&s.ps).unwrap(), saved, "{path}: as it was saved");
        assert_eq!(named(&s.ok()), before, "{path}: the part's sides keep their names");
    }
}

/// The same slot as saved until 0.4.121, its end cap folded in, with the circle the user drew on that end and both regions
/// extruded: opened now the cap is outside and the part is as it was. Without the circle the part gets its round end.
#[test]
fn a_saved_slot_with_a_folded_cap_opens_with_its_part() {
    use noshape_sketch::{ConstraintKind, EntityId, EntityKind, Geometry, Sketch};
    for (circle, width_on_end) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut sk = Sketch::new();
        let (lower, upper, length) = two_arc_path(&mut sk);
        let sides = [0.4, -0.4].map(|d| {
            let made = sk.offset(&[lower, upper], mm(d)).unwrap();
            for c in &made.constraints_added {
                if sk.constraint(*c).is_some_and(|k| matches!(k.kind, ConstraintKind::Distance { .. })) {
                    sk.remove_constraint(*c).unwrap();
                }
            }
            [lower, upper].map(|source| {
                let centre = |sk: &Sketch, id: EntityId| sk.point(sk.entity(id).unwrap().center().unwrap()).unwrap();
                made.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc) && (centre(&sk, *e) - centre(&sk, source)).length() < 1e-9).unwrap()
            })
        });
        let ends = |sk: &Sketch, id: EntityId| sk.endpoints(id).unwrap();
        let free = ends(&sk, lower).0;
        let (a, b) = (ends(&sk, sides[0][0]).0, ends(&sk, sides[1][0]).0);
        let start_cap = sk.add_arc_between(free, a, b).unwrap();
        let end = ends(&sk, upper).1;
        let (a, b) = (ends(&sk, sides[0][1]).1, ends(&sk, sides[1][1]).1);
        let end_cap = sk.add_arc_between(end, a, b).unwrap();
        sk.add_constraint(ConstraintKind::Equal { a: start_cap, b: end_cap }).unwrap();
        let (wide, other) = if width_on_end { (end_cap, start_cap) } else { (start_cap, end_cap) };
        sk.add_constraint(ConstraintKind::Equal { a: wide, b: other }).unwrap();
        sk.add_constraint(ConstraintKind::Diameter { curve: wide, value: mm(0.8) }).unwrap();
        if circle {
            let disc = sk.add_circle(sk.point(end).unwrap(), mm(0.4));
            let centre = sk.entity(disc).unwrap().center().unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: centre, b: end }).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a, b: disc }).unwrap();
        }
        let mut s = Studio::new();
        let sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let shown = s.regen();
        let regions = &shown.display.sketches.iter().find(|x| x.feature == sketch).unwrap().regions;
        assert_eq!(regions.len(), if circle { 2 } else { 1 }, "circle {circle}");
        // The slot, short of its end by the folded half, and the disc that fills it.
        let picked: Vec<Reference> = regions.iter().map(|r| Reference::SketchRegion { sketch, key: r.key.clone() }).collect();
        s.add("extrude", move |p| {
            p.set("entities", ParamValue::Query(picked));
            p.set("depth", expr("5 mm"));
        });
        let round = (length * mm(0.8) + PI * mm(0.4).powi(2)) * mm(5.0);
        let before = s.ok();
        let want = if circle { round } else { round - PI * mm(0.4).powi(2) * mm(5.0) };
        assert!(near(volume(&before, 0), want, want * 1e-5), "circle {circle}, as saved: {} mm³, not {}", volume(&before, 0) * 1e9, want * 1e9);
        // What sketches on the part refer to: the user's used the edge of the round end, the circle's.
        let named = |r: &RegenResult| {
            let side = |n: &noshape_model::reference::TopoName| matches!(n, noshape_model::reference::TopoName::Face { role: noshape_model::reference::Role::Side(_), .. });
            r.context.bodies[0].faces.iter().filter(|n| side(n)).map(|n| format!("{n:?}")).collect::<std::collections::BTreeSet<_>>()
        };
        for opening in 1..3 {
            s.ps = serde_json::from_str(&serde_json::to_string(&s.ps).unwrap()).unwrap();
            s.reg = Regenerator::new();
            let ParamValue::Sketch(opened) = s.ps.features[0].params.get("sketch").unwrap() else { panic!("a sketch") };
            let Some(Geometry::Arc { start, .. }) = opened.sketch.entity(end_cap).map(|e| e.geometry.clone()) else { panic!("the cap") };
            assert_eq!(start, b, "the cap turned round");
            let after = s.ok();
            assert_eq!(after.context.bodies.len(), 1, "circle {circle}: one part");
            assert!(near(volume(&after, 0), round, round * 1e-5), "circle {circle}, opened: {} mm³, not {}", volume(&after, 0) * 1e9, round * 1e9);
            assert_eq!(named(&after), named(&before), "circle {circle}, opening {opening}: the part's sides keep their names");
        }
    }
}

/// Live (vt469-type-select): an Extrude whose Depth is `#width` after width turned into an angle (0 deg) names the
/// value: "Cannot use 0 deg (angle) as length.".
#[test]
fn a_depth_given_an_angle_variable_names_its_value_as_live() {
    let mut s = Studio::new();
    s.add("assignVariable", |p| {
        p.set("name", ParamValue::Text("width".into()));
        p.set("variableType", en("ANGLE"));
        p.set("angleValue", expr("0 deg"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(4.0));
    let sketch = s.add("sketch", |p| {
        p.set("sketchPlane", q(Reference::Plane(DatumPlane::Top)));
        p.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    });
    let rc = s.region(sketch);
    s.add("extrude", move |p| {
        p.set("entities", q(rc));
        p.set("depth", expr("#width"));
    });
    let r = s.regen();
    let last = r.display.features.last().unwrap();
    assert_eq!((last.status, last.message.clone().unwrap_or_default()), (FeatureStatus::Error, "Cannot use 0 deg (angle) as length.".to_string()));
}

/// Live (live2 feature-dialogs-1119): a Linear pattern's Instance count of 2.5 is refused ("Enter a valid expression.",
/// the field marked); 1 + 2 is 3.
#[test]
fn a_count_that_is_not_whole_is_not_a_valid_expression() {
    for (count, ok) in [("2.5", false), ("1 + 2", true)] {
        let mut s = Studio::new();
        s.add("linearPattern", |p| p.set("instanceCount", expr(count)));
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        assert_eq!(st.message.as_deref() == Some("Enter a valid expression."), !ok, "{count}: {:?}", st.message);
        if !ok {
            assert_eq!(st.faulty, vec!["instanceCount".to_string()]);
        }
    }
}

#[test]
fn flat_spiral_planes_and_ruled_overrides() {
    // Height 0 (a flat spiral) is out of Onshape's range (live L32).
    let mut s = Studio::new();
    s.add("helix", |p| {
        p.set("axisType", en("AXIS"));
        p.set("axis", q(Reference::Plane(DatumPlane::Top)));
        p.set("startRadius", expr("10 mm"));
        p.set("height", expr("0 mm"));
        p.set("endRadToggle", ParamValue::Bool(true));
        p.set("endRadius", expr("30 mm"));
        p.set("revolutions", expr("3"));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "A parameter value is not valid.".to_string()));

    // Mid plane between two intersecting planes (Top and Right): the bisector.
    let mut s = Studio::new();
    s.add("cPlane", |p| {
        p.set("cplaneType", en("MID_PLANE"));
        p.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Right)]));
    });
    let r = s.ok();
    let n = r.context.planes.last().unwrap().frame.normal;
    assert!(near(n.z.abs(), 0.5f64.sqrt(), 1e-9) && near(n.x.abs(), 0.5f64.sqrt(), 1e-9), "bisector normal {n:?}");

    // Tangent plane to a cylinder face, parallel to the Right plane.
    let (mut s, _) = cylinder_and_tool();
    let r = s.ok();
    let cyl = cylinder_face(&r, 0);
    s.add("cPlane", move |p| {
        p.set("cplaneType", en("TANGENT_PLANE"));
        p.set("entities", ParamValue::Query(vec![cyl, Reference::Plane(DatumPlane::Right)]));
    });
    let r = s.ok();
    let f = r.context.planes.last().unwrap().frame;
    assert!(near((f.origin.x.powi(2) + f.origin.y.powi(2)).sqrt(), mm(20.0), 1e-6), "on the cylinder {f:?}");
    assert!(near(f.origin.x, mm(20.0), 1e-9) && near(f.normal.x, 1.0, 1e-9), "tangent on the +X side {f:?}");

    // Ruled surface along Z with one end overridden to X.
    let mut s = block();
    let r = s.ok();
    let edge = edge_mid(&r, DVec3::new(mm(50.0), 0.0, mm(25.0)));
    let v = vertex_near(&r, DVec3::new(mm(100.0), 0.0, mm(25.0)));
    let mut item = ParamValues::default();
    item.set("vertex", q(v));
    item.set("overrideType", en("ALIGNED_WITH_VECTOR"));
    item.set("axisOverride", q(Reference::Plane(DatumPlane::Right)));
    item.set("distanceOverride", expr("10 mm"));
    s.add("ruledSurface", move |p| {
        p.set("edges", q(edge));
        p.set("ruledType", en("ALIGNED_WITH_VECTOR"));
        p.set("axis", q(Reference::Plane(DatumPlane::Top)));
        p.set("distance", expr("10 mm"));
        p.set("vertexOverrides", ParamValue::Array(vec![item]));
    });
    let r = s.ok();
    let surf = &r.context.bodies[1];
    let has = |p: DVec3| surf.shape.vertices().iter().any(|x| (x.vertex_point().unwrap() - p).length() < 1e-6);
    assert!(has(DVec3::new(mm(110.0), 0.0, mm(25.0))), "override end rules along X");
    assert!(has(DVec3::new(0.0, 0.0, mm(35.0))), "other end rules along Z");
}

/// A Normal ruled surface from a sketch line lying on a reference face: before V2923 (std's
/// RULED_SURFACE_PROJECTED_EDGES) it rules from the sketch plane's normal, turned by the angle about the line (live:
/// c2-surf-intro-ruled's Ruled surface 1, V2180: 20 deg off the Right plane's normal, not off the body's face); from
/// V2923 the face it lies on is its reference. Front-plane line along the block's front top edge, 10 mm, 20 deg.
#[test]
fn a_normal_ruled_surface_from_a_sketch_edge_takes_its_versions_reference() {
    let ruled_far = |version: Option<&str>| {
        let mut s = block();
        let mut sk = noshape_sketch::Sketch::new();
        let line = polyline(&mut sk, &[(20.0, 25.0), (80.0, 25.0)], false);
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        let top = face_at(&s.ok(), 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
        let version = version.map(str::to_string);
        s.add("ruledSurface", move |p| {
            p.set("edges", entities(sid, &line));
            p.set("ruledType", en("NORMAL"));
            p.set("referenceFaces", q(top));
            p.set("angle", expr("20 deg"));
            p.set("distance", expr("10 mm"));
            if let Some(v) = version {
                p.set("asVersion", ParamValue::Text(v));
            }
        });
        let r = s.ok();
        let surf = r.context.bodies.last().unwrap();
        let far: Vec<DVec3> = surf.shape.vertices().iter().map(|v| v.vertex_point().unwrap()).filter(|p| p.y.abs() > mm(1.0)).collect();
        assert_eq!(far.len(), 2, "{far:?}");
        far[0]
    };
    let (c, s) = (mm(10.0) * 20f64.to_radians().cos(), mm(10.0) * 20f64.to_radians().sin());
    let old = ruled_far(Some("V2180_REVERT_FIT_TOLERANCE"));
    assert!(near(old.y, -c, 1e-9) && near(old.z, mm(25.0) - s, 1e-9), "V2180: from the Front plane's normal (-y) {old:?}");
    let new = ruled_far(None);
    assert!(near(new.y.abs(), s, 1e-9) && near(new.z, mm(25.0) + c, 1e-9), "current: from the top face's normal (+z) {new:?}");
}

/// A ruled surface from a free-form edge rules each point of the edge to its own far point, as live (c2-surf-intro-ruled's
/// Ruled surface 1: 6471.2 mm² against live's 6477.0, its far edge interpolated by chord length): a V2180 Normal ruled
/// surface 20 deg off the Front plane's normal, 10 mm, from an unevenly spaced fit spline, its area that of the exact
/// ruled surface (the edge's points and rulings integrated).
#[test]
fn a_ruled_surface_from_a_spline_rules_matching_points() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let points: Vec<DVec2> = [(0.0, 0.0), (4.0, 2.0), (9.0, 5.0), (60.0, 30.0), (90.0, 0.0), (95.0, -3.0)].iter().map(|&(x, y)| DVec2::new(mm(x), mm(y))).collect();
    let spline = sk.add_fit_spline(&points).unwrap();
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    s.add("ruledSurface", move |p| {
        p.set("edges", q(Reference::SketchEntity { sketch: sid, entity: spline.0 }));
        p.set("ruledType", en("NORMAL"));
        p.set("angle", expr("20 deg"));
        p.set("distance", expr("10 mm"));
        p.set("asVersion", ParamValue::Text("V2180_REVERT_FIT_TOLERANCE".into()));
    });
    let r = s.ok();
    let sheet = &r.context.bodies.last().unwrap().shape;
    let base = sheet.edges().into_iter().find(|e| e.length().unwrap() > mm(50.0) && [0.0, 0.5, 1.0].iter().all(|f| {
        let i = e.edge_info().unwrap();
        e.point_at(i.first_param + (i.last_param - i.first_param) * f).unwrap().y.abs() < 1e-9
    }));
    let base = base.expect("the base edge on the Front plane");
    let (info, angle, d, m) = (base.edge_info().unwrap(), 20f64.to_radians(), mm(10.0), 4000);
    let rows: Vec<(DVec3, DVec3)> = (0..=m)
        .map(|i| {
            let u = info.first_param + (info.last_param - info.first_param) * i as f64 / m as f64;
            let t = base.tangent_at(u).unwrap().normalize();
            (base.point_at(u).unwrap(), glam::DQuat::from_axis_angle(t, angle) * DVec3::NEG_Y * d)
        })
        .collect();
    let exact: f64 = rows.windows(2).map(|w| ((w[1].0 + w[1].1) - w[0].0).cross((w[0].0 + w[0].1) - w[1].0).length() / 2.0).sum();
    let area = sheet.area().unwrap();
    assert!((area - exact).abs() < exact * 2e-5, "area {} mm² vs the exact ruled surface's {} mm²", area * 1e6, exact * 1e6);
}

/// Ruled surface's top-level manipulators as std's addTopLevelManipulator (audit-part-studio M12): along Top from
/// the block's front top edge, its far end overridden: the distance arrow at the free end, up Z, 10 mm; a drag to
/// -20 mm runs std's change function (20 mm, opposite); Angle from vector adds the angle arc about the edge.
#[test]
fn ruled_surface_manipulators_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    let mut s = block();
    let r = s.ok();
    let edge = edge_mid(&r, DVec3::new(mm(50.0), 0.0, mm(25.0)));
    let v = vertex_near(&r, DVec3::new(mm(100.0), 0.0, mm(25.0)));
    let mut item = ParamValues::default();
    item.set("vertex", q(v));
    item.set("overrideType", en("ALIGNED_WITH_VECTOR"));
    item.set("axisOverride", q(Reference::Plane(DatumPlane::Right)));
    item.set("distanceOverride", expr("10 mm"));
    let ruled = s.add("ruledSurface", move |p| {
        p.set("edges", q(edge));
        p.set("ruledType", en("ALIGNED_WITH_VECTOR"));
        p.set("axis", q(Reference::Plane(DatumPlane::Top)));
        p.set("distance", expr("10 mm"));
        p.set("vertexOverrides", ParamValue::Array(vec![item]));
    });
    let r = s.ok();
    let state = r.display.feature_state(ruled).expect("state");
    let [(key, M::Linear { base, direction, offset, .. })] = state.manipulators.as_slice() else { panic!("{:?}", state.manipulators) };
    assert_eq!(key, "depthManipulator.T.-1");
    assert!((*base - DVec3::new(0.0, 0.0, mm(25.0))).length() < 1e-9 && direction.z > 0.999 && (offset - mm(10.0)).abs() < 1e-12, "{:?}", state.manipulators);
    let mut moved = state.manipulators[0].1.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = mm(-20.0);
    }
    let f = s.ps.features.iter().find(|f| f.id == ruled).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "ruledSurface", f.id, &f.name, &s.units, &f.params, key, &moved).expect("std's change function ran");
    assert_eq!(changed.get("oppositeDirection"), Some(&ParamValue::Bool(true)), "{changed:?}");
    let d = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &std::collections::BTreeMap::new()).length("distance").unwrap();
    assert!((d - mm(20.0)).abs() < 1e-9, "distance {d}");
    let p = &mut s.ps.features.iter_mut().find(|f| f.id == ruled).unwrap().params;
    p.set("ruledType", en("ANGLE_FROM_VECTOR"));
    p.set("angleFromVector", expr("30 deg"));
    let r = s.ok();
    let m = &r.display.feature_state(ruled).expect("state").manipulators;
    let Some((_, M::Angular { axis_direction, angle, .. })) = m.iter().find(|(k, _)| k == "angleManipulator.T.-1") else { panic!("{m:?}") };
    assert!(axis_direction.x.abs() > 0.999 && (angle - 30f64.to_radians()).abs() < 1e-9, "{m:?}");
}

/// qa5 SK1: a sketch whose dimensions can't all be met is in error (live:
/// its title and feature row red), keeping its last solved shape.
#[test]
fn an_unsolvable_sketch_is_in_error() {
    use noshape_sketch::ConstraintKind;
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_point(DVec2::new(0.0, 0.0));
    let b = sk.add_point(DVec2::new(0.03, 0.0));
    let line = sk.add_line_between(a, b).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::HorizontalDistance { a, b, value: 0.03 }).unwrap();
    let len = sk.add_reference(ConstraintKind::Length { curve: line, value: 0.03 }).unwrap();
    sk.set_driving(len, true).unwrap();
    // The editor keeps a value the sketch can't meet (live: label reads it).
    sk.set_dimension_value(len, 0.02).unwrap();
    s.sketch(Reference::Plane(noshape_model::reference::DatumPlane::Top), sk);
    let (status, _) = s.last_status();
    assert_eq!(status, FeatureStatus::Error);
}


/// Live/moveFace.fs: the faces are checked before the axis, a 0 offset
/// leaves the part as it is, and Delete face of every face has Onshape's text.
#[test]
fn move_and_delete_face_onshape_errors() {
    let mut s = block();
    s.add("moveFace", |p| p.set("moveFaceType", en("ROTATE")));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select faces to move.".to_string()));

    let mut s = block();
    let r = s.ok();
    let v0 = volume(&r, 0);
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("moveFace", move |p| {
        p.set("moveFaces", q(top));
        p.set("offsetDistance", expr("0 mm"));
    });
    assert!(near(volume(&s.ok(), 0), v0, 1e-12));

    let mut s = block();
    let r = s.ok();
    let pts = [(50.0, 25.0, 25.0), (50.0, 25.0, 0.0), (50.0, 0.0, 12.5), (50.0, 50.0, 12.5), (0.0, 25.0, 12.5), (100.0, 25.0, 12.5)];
    let faces: Vec<Reference> = pts.iter().map(|&(x, y, z)| face_at(&r, 0, DVec3::new(mm(x), mm(y), mm(z)))).collect();
    s.add("deleteFace", move |p| p.set("deleteFaces", ParamValue::Query(faces)));
    // Live: every face of the part deleted removes it, with no message.
    let r = s.ok();
    assert!(r.context.bodies.is_empty());
}

/// Live L19 (thicken): both thicknesses 0 read "Invalid input selections.".
/// (L17, two perpendicular faces of a block giving one L-shaped part of
/// 2560 mm³ with a square corner, needs the kernel's intersection join.)
#[test]
fn thicken_as_live() {
    let mut s2 = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s2.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s2.region(sid);
    s2.add("thicken", move |p| {
        p.set("entities", q(region));
        p.set("thickness1", expr("0 mm"));
        p.set("thickness2", expr("0 mm"));
    });
    assert_eq!(s2.last_status(), (FeatureStatus::Error, "Invalid input selections.".to_string()));

    // Live L17: the top and front faces of a 40 × 20 × 10 block, New, 2 mm:
    // one part, the slabs and a 40 × 2 × 2 square corner between them
    // (1600 + 800 + 160 = 2560 mm³), 8 faces.
    let mut s3 = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s3.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s3.region(sid);
    s3.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s3.ok();
    let top = face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0)));
    let front = face_at(&r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0)));
    s3.add("thicken", move |p| {
        p.set("entities", ParamValue::Query(vec![top, front]));
        p.set("thickness1", expr("2 mm"));
        p.set("operationType", ParamValue::Enum("NEW".into()));
    });
    let r = s3.ok();
    assert_eq!(r.context.bodies.len(), 2, "the block and one thickened part");
    let v = volume(&r, 1) * 1e9;
    assert!((v - 2560.0).abs() < 1e-6, "{v} mm³");
    assert_eq!(r.context.bodies[1].shape.count(noshape_kernel::ShapeType::Face), 8);
}

/// A cylinder's side thickened 6 mm out (c2-surfaces-lofts-projected's Thicken 1 of cylinder strips): the offset's
/// edges are circles and lines, as live's, not OCCT's B-spline approximations.
#[test]
fn a_thickened_cylinder_has_circle_and_line_edges() {
    let mut s = Studio::new();
    let sid = circle_sketch(&mut s, 20.0);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("25 mm"));
    });
    let r = s.ok();
    let side = cylinder_face(&r, 0);
    s.add("thicken", move |p| {
        p.set("entities", ParamValue::Query(vec![side]));
        p.set("thickness1", expr("6 mm"));
        p.set("operationType", ParamValue::Enum("NEW".into()));
    });
    let r = s.ok();
    let ring = &r.context.bodies[1].shape;
    let kinds: Vec<noshape_kernel::Curve> = ring.edges().iter().map(|e| e.edge_info().unwrap().curve).collect();
    assert!(kinds.iter().all(|c| matches!(c, noshape_kernel::Curve::Line { .. } | noshape_kernel::Curve::Circle { .. })), "{kinds:?}");
    let v = ring.volume().unwrap() * 1e9;
    let exact = std::f64::consts::PI * (26.0f64.powi(2) - 20.0f64.powi(2)) * 25.0;
    assert!((v - exact).abs() < 1e-6 * exact, "{v} mm³, {exact}");
}

/// Live errors-1123 th-cyl-in / th-cyl-both: an r 4 cylinder thickened 6 mm toward its axis fails ("Failed to thicken
/// all selections."); 3 mm in builds.
#[test]
fn a_cylinder_thickened_past_its_axis_fails() {
    for (t1, t2, ok) in [("0 mm", "6 mm", false), ("2 mm", "6 mm", false), ("0 mm", "3 mm", true)] {
        let mut s = Studio::new();
        let sid = circle_sketch(&mut s, 4.0);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let r = s.ok();
        let side = cylinder_face(&r, 0);
        let blamed = side.clone();
        s.add("thicken", move |p| {
            p.set("entities", ParamValue::Query(vec![side]));
            p.set("thickness1", expr(t1));
            p.set("thickness2", expr(t2));
            p.set("operationType", ParamValue::Enum("NEW".into()));
        });
        let st = s.last_status();
        if ok {
            assert_eq!(st.0, FeatureStatus::Ok, "{t1} / {t2}: {st:?}");
        } else {
            assert_eq!(st, (FeatureStatus::Error, "Failed to thicken all selections.".to_string()), "{t1} / {t2}");
            // Live errors-1123 th-cyl-in: the face drawn red.
            assert_eq!(s.regen().display.features.last().unwrap().error_refs, vec![blamed], "{t1} / {t2}");
        }
    }
}

/// A pick that doesn't fit turns its field red and stays orange itself: live errors-1123 mi-cylplane; one point of a 3D
/// fit spline by std (fitSpline.fs passes no entities), as Plane's in live hover-matrix-1128 plane-vertex.
#[test]
fn a_pick_that_does_not_fit_reddens_only_its_field() {
    let mut s = Studio::new();
    let sid = circle_sketch(&mut s, 4.0);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let (side, part) = (cylinder_face(&r, 0), Reference::Body(r.context.bodies[0].id.clone()));
    let mut blame = |ty: &str, set: &dyn Fn(&mut ParamValues)| {
        s.add(ty, |p| set(p));
        let st = s.regen().display.features.last().unwrap().clone();
        assert_eq!(st.status, FeatureStatus::Error, "{ty}");
        (st.faulty, st.error_refs)
    };
    let mirror = blame("mirror", &|p| {
        p.set("patternType", en("PART"));
        p.set("entities", q(part.clone()));
        p.set("mirrorPlane", q(side.clone()));
    });
    assert_eq!(mirror, (vec!["mirrorPlane".to_string()], Vec::new()));
    let spline = blame("fitSpline", &|p| p.set("vertices", q(Reference::Origin)));
    assert_eq!(spline, (vec!["vertices".to_string()], Vec::new()));
}

/// Live L7: Flip alignment against a plane facing the same way as the
/// replaced face fails ("Could not replace faces as requested.").
#[test]
fn replace_face_flip_alignment_as_live() {
    let mut s = block();
    let pl = top_plane_at(&mut s, 30.0);
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("replaceFace", move |p| {
        p.set("replaceFaces", q(top));
        p.set("templateFace", q(Reference::FeaturePlane(pl)));
        p.set("oppositeSense", ParamValue::Bool(true));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Could not replace faces as requested.".to_string()));
}

/// Live ui-parity batch 56 (docs/parity/replace-composite-live-1201.json, the surfaces start): a box x 30..50, y -10..10,
/// z 0..5, Surface 1 the plane z 10 beside it, Surface 2 the plane y 0 across it. The front face onto Surface 2 (Flip
/// alignment ticked, as picking it does): 1000 mm³; Offset 1 mm goes along Surface 2's own normal (900), flipped 1100;
/// 12 mm past the back face fails, flipped 2200. The top onto Surface 1 beside the box: 4000. The front and the right
/// face (square to Surface 2) together fail.
#[test]
fn replace_face_onto_sheets_as_live() {
    let sheet = |s: &mut Studio, plane: DatumPlane, a: (f64, f64), b: (f64, f64), depth: &'static str, symmetric: bool| {
        let mut sk = noshape_sketch::Sketch::new();
        let e = polyline(&mut sk, &[a, b], false);
        let sid = s.sketch(Reference::Plane(plane), sk);
        let ents: Vec<Reference> = e.iter().map(|&e| Reference::SketchEntity { sketch: sid, entity: e }).collect();
        s.add("extrude", move |p| {
            p.set("bodyType", en("SURFACE"));
            p.set("surfaceEntities", ParamValue::Query(ents));
            p.set("depth", expr(depth));
            p.set("symmetric", ParamValue::Bool(symmetric));
        });
    };
    // As the start (tests/ui-parity/starts.json "surfaces"): Surface 1 (0) the plane z 10 over x -20..20, y -20..20;
    // Surface 2 (1) the plane y 0, x -60..60, z 0..20; Part 1 (2). Faces by their centroids.
    let run = |faces: &[DVec3], template: (usize, DVec3), offset: &'static str, flip: bool| -> (FeatureStatus, f64) {
        let mut s = Studio::new();
        sheet(&mut s, DatumPlane::Front, (-20.0, 10.0), (20.0, 10.0), "40 mm", true);
        sheet(&mut s, DatumPlane::Right, (0.0, 0.0), (0.0, 20.0), "120 mm", true);
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(30.0, -10.0), (50.0, -10.0), (50.0, 10.0), (30.0, 10.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("5 mm"));
        });
        let r = s.ok();
        assert_eq!(r.context.bodies.len(), 3);
        let normal = |bi: usize, p: DVec3| {
            let b = &r.context.bodies[bi];
            b.shape.faces().into_iter().find(|f| (f.centroid().unwrap() - p).length() < 1e-7).expect("face").normal_at_point(p).unwrap()
        };
        let picks: Vec<Reference> = faces.iter().map(|&p| face_at(&r, 2, p)).collect();
        let tpl = face_at(&r, template.0, template.1);
        // As picking the template does (std replaceFace's edit logic): Flip alignment when the normals oppose.
        let opposite = normal(2, faces[0]).dot(normal(template.0, template.1)) < 0.0;
        s.add("replaceFace", move |p| {
            p.set("replaceFaces", ParamValue::Query(picks));
            p.set("templateFace", q(tpl));
            p.set("oppositeSense", ParamValue::Bool(opposite));
            p.set("offset", expr(offset));
            p.set("oppositeDirection", ParamValue::Bool(flip));
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap().status;
        (st, volume(&r, 2) * 1e9)
    };
    let front = DVec3::new(mm(40.0), mm(-10.0), mm(2.5));
    let right = DVec3::new(mm(50.0), 0.0, mm(2.5));
    let top = DVec3::new(mm(40.0), 0.0, mm(5.0));
    let (s1, s2) = ((0, DVec3::new(0.0, 0.0, mm(10.0))), (1, DVec3::new(0.0, 0.0, mm(10.0))));
    for (what, faces, template, offset, flip, want) in [
        ("front onto Surface 2", vec![front], s2, "0 mm", false, Some(1000.0)),
        ("offset 1", vec![front], s2, "1 mm", false, Some(900.0)),
        ("offset 1 flipped", vec![front], s2, "1 mm", true, Some(1100.0)),
        ("offset 12 past the back", vec![front], s2, "12 mm", false, None),
        ("offset 12 flipped", vec![front], s2, "12 mm", true, Some(2200.0)),
        ("top onto Surface 1 beside", vec![top], s1, "0 mm", false, Some(4000.0)),
        ("front and right", vec![front, right], s2, "0 mm", false, None),
    ] {
        let (st, v) = run(&faces, template, offset, flip);
        match want {
            Some(want) => assert!(st == FeatureStatus::Ok && (v - want).abs() < 1e-3, "{what}: {st:?} {v}"),
            None => assert!(st == FeatureStatus::Error && (v - 2000.0).abs() < 1e-3, "{what}: {st:?} {v}"),
        }
    }
}

/// Live (qa5 workflow 27, BEND1 / JOG1): a 60 × 40 × 2 plate, radius 2, and
/// a line (30,0)→(30,40) on its top through the middle. The side along line
/// direction × face normal (x > 30) moves; Jog's default offset is 5 mm.
#[test]
fn bend_and_jog_move_the_side_live_moves() {
    let build = |ty: &'static str| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("sheetMetalStart", move |p| {
            p.set("process", en("THICKEN"));
            p.set("regions", q(region));
            set_model(p, "2 mm", "2 mm");
        });
        let mut sk = noshape_sketch::Sketch::new();
        let line = polyline(&mut sk, &[(30.0, 0.0), (30.0, 40.0)], false);
        let lid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let r = s.ok();
        let top = face_at(&r, 0, DVec3::new(mm(30.0), mm(20.0), mm(2.0)));
        s.add(ty, move |p| {
            p.set("bendReference", entities(lid, &line));
            p.set("face", q(top));
        });
        s.ok()
    };
    let r = build("sheetMetalBend");
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(volume(&r, 0), 4812.566370614357e-9, 1e-15), "bend volume {}", volume(&r, 0));
    assert_eq!(r.context.bodies[0].faces.len(), 14);
    // x < 30 stays flat; the wall rises at x 29.7223453..31.7223453.
    // Within the box's tolerance gap (std-built bodies carry 1e-7 m).
    assert!(near(bb.min.x, 0.0, 2e-7) && near(bb.max.x, mm(31.7223453), 2e-7) && near(bb.max.z, mm(31.7223453), 2e-7), "{bb:?}");
    let r = build("sheetMetalJog");
    let bb = r.context.bodies[0].shape.bounding_box(true).unwrap();
    assert!(near(volume(&r, 0), 4825.132741228719e-9, 1e-15), "jog volume {}", volume(&r, 0));
    assert_eq!(r.context.bodies[0].faces.len(), 22);
    // Inside anchor: raised plate z 7..9; preserve material pulls its end in to 55.889.
    assert!(near(bb.min.x, 0.0, 2e-7) && near(bb.max.z, mm(9.0), 2e-7) && near(bb.max.x, mm(55.889), 1e-6), "{bb:?}");
}

/// patternUtils.fs / curvePattern.fs: what is patterned is checked first, and
/// the path / distance errors read like Onshape's.
#[test]
fn pattern_errors_as_onshape() {
    let mut s = block();
    s.add("linearPattern", |p| p.set("patternType", en("FEATURE")));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select features to pattern.".to_string()));
    let mut s = block();
    s.add("mirror", |p| p.set("patternType", en("FEATURE")));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select features to mirror.".to_string()));
    let mut s = block();
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(50.0), mm(25.0), mm(25.0)));
    s.add("curvePattern", move |p| {
        p.set("patternType", en("FACE"));
        p.set("faces", q(top));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select a path to pattern along.".to_string()));
}

/// Live "lp wall over" (behaviours "URGENT (10-22): Feature pattern…"): a
/// 0.5 mm wall overhanging the block's end by 1 mm, Feature pattern 2 mm × 2.
/// Reapply features off fails with Onshape's text and keeps only the seed;
/// on, the second wall adds its 21 mm³ of overhang.
#[test]
fn feature_pattern_of_overhanging_wall_as_live() {
    let build = |reapply: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0), (100.0, 20.0), (0.0, 20.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(-1.0, 0.0), (21.0, 0.0), (21.0, 11.0), (-1.0, 11.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Right), sk);
        let region = s.region(sid);
        let wall = s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("0.5 mm"));
            p.set("operationType", en("ADD"));
            p.set("defaultScope", ParamValue::Bool(true));
        });
        s.add("linearPattern", move |p| {
            p.set("patternType", en("FEATURE"));
            p.set("instanceFunction", q(Reference::Feature(wall)));
            p.set("directionOne", q(Reference::Plane(DatumPlane::Right)));
            p.set("distance", expr("2 mm"));
            p.set("instanceCount", expr("2"));
            p.set("fullFeaturePattern", ParamValue::Bool(reapply));
        });
        s
    };
    let mut off = build(false);
    let r = off.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Could not create all instances as entered. Try selecting \"Reapply features\" option.")));
    assert!(near(volume(&r, 0), mm(100.0) * mm(20.0) * mm(10.0) + mm(0.5) * 21e-6 * 2.0, 1e-9), "{}", volume(&r, 0));
    let mut on = build(true);
    let r = on.ok();
    assert!(near(volume(&r, 0) * 1e9, 20042.0, 1e-6), "{}", volume(&r, 0) * 1e9);
}

/// Live "Contrast: a failed EXTRUDE" (10-22): Up to face on a face the
/// profile can't reach reads Onshape's text, not the kernel's.
#[test]
fn failed_extrude_reads_onshape_text() {
    let mut s = block();
    let r = s.ok();
    let side = face_at(&r, 0, DVec3::new(0.0, mm(25.0), mm(12.5)));
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(120.0, 10.0), (130.0, 10.0), (130.0, 20.0), (120.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    let blamed = region.clone();
    let x = s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("endBound", en("UP_TO_SURFACE"));
        p.set("endBoundEntityFace", q(side));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Failed to extrude selections, check input.".to_string()));
    // Live ut460-face: an Up to failure turns only the title red; errors-1123 depth0: a Blind one draws its region red.
    let blames = |s: &mut Studio| s.regen().display.features.last().unwrap().error_refs.clone();
    assert_eq!(blames(&mut s), Vec::new(), "up to a face it can't reach");
    for (k, v, msg, red) in [("endBound", en("BLIND"), "Failed to extrude selections, check input.", true), ("endBound", en("UP_TO_NEXT"), "Up to next termination problem, consider switching it to up to part.", false)] {
        let p = &mut s.ps.features.iter_mut().find(|f| f.id == x).unwrap().params;
        p.set(k, v);
        p.set("depth", expr("0 mm"));
        assert_eq!(s.last_status(), (FeatureStatus::Error, msg.to_string()));
        assert_eq!(blames(&mut s), if red { vec![blamed.clone()] } else { Vec::new() }, "{msg}");
    }
}

/// Up to next with part of its profile meeting no part refuses, New or Intersect (live seed 18:
/// EXTRUDE_UPTO_NEXT_NO_DIVISION for a circle sticking out past the block's side); one wholly over the block stops at it.
#[test]
fn up_to_next_with_part_of_the_profile_meeting_no_part_refuses() {
    for (centre, op, ok) in [(95.0, "NEW", false), (95.0, "INTERSECT", false), (50.0, "NEW", true)] {
        let mut s = block();
        let pl = top_plane_at(&mut s, 35.0);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(centre), mm(25.0)), mm(10.0));
        let sid = s.sketch(Reference::FeaturePlane(pl), sk);
        let circle = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(circle));
            p.set("endBound", en("UP_TO_NEXT"));
            p.set("oppositeDirection", ParamValue::Bool(true));
            p.set("operationType", en(op));
        });
        if !ok {
            assert_eq!(s.last_status(), (FeatureStatus::Error, "Up to next termination problem, consider switching it to up to part.".to_string()), "{op} at {centre}");
            continue;
        }
        let r = s.ok();
        let new = r.context.bodies.iter().map(|b| b.shape.volume().unwrap()).fold(f64::MAX, f64::min);
        assert!(near(new, std::f64::consts::PI * mm(10.0).powi(2) * mm(10.0), 1e-12), "{new}");
    }
}

/// Up to next from the block's top toward a disc above a gap (live B559 up-to-next, retaken 12-12): a profile wholly
/// under the disc reaches its underside, New, Add with Merge with all, or from a 1 mm starting offset, as live's; one
/// partly outside it refuses (EXTRUDE_UPTO_NEXT_NO_DIVISION), live's "Up to next termination problem".
#[test]
fn up_to_next_reaches_a_part_across_a_gap() {
    for (centre, op, start, ok) in [(50.0, "NEW", 0.0, true), (50.0, "ADD", 0.0, true), (50.0, "NEW", 1.0, true), (60.0, "NEW", 0.0, false)] {
        let mut s = block();
        let above = top_plane_at(&mut s, 45.0);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(50.0), mm(25.0)), mm(12.0));
        let sid = s.sketch(Reference::FeaturePlane(above), sk);
        let disc = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(disc));
            p.set("depth", expr("5 mm"));
            p.set("operationType", en("NEW"));
        });
        let top = top_plane_at(&mut s, 25.0);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(centre), mm(25.0)), mm(5.0));
        let sid = s.sketch(Reference::FeaturePlane(top), sk);
        let circle = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(circle));
            p.set("endBound", en("UP_TO_NEXT"));
            p.set("operationType", en(op));
            p.set("defaultScope", ParamValue::Bool(true));
            if start > 0.0 {
                p.set("startOffset", ParamValue::Bool(true));
                p.set("startOffsetDistance", expr(&format!("{start} mm")));
            }
        });
        if !ok {
            assert_eq!(s.last_status(), (FeatureStatus::Error, "Up to next termination problem, consider switching it to up to part.".to_string()), "{op} at {centre}");
            continue;
        }
        let r = s.ok();
        let vols: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap()).collect();
        let pin = std::f64::consts::PI * mm(5.0).powi(2) * mm(20.0 - start);
        let (block, disc) = (mm(100.0) * mm(50.0) * mm(25.0), std::f64::consts::PI * mm(12.0).powi(2) * mm(5.0));
        let want: Vec<f64> = match (op, start > 0.0) {
            ("ADD", _) => vec![block + pin + disc],
            _ => vec![block, disc, pin],
        };
        let mut got = vols.clone();
        got.sort_by(f64::total_cmp);
        let mut want = want;
        want.sort_by(f64::total_cmp);
        assert!(got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| near(*a, *b, 1e-12)), "{op} at {centre} start {start}: {vols:?}");
    }
}

/// Up to next from a profile on a part's own face (live seed 18's in-face region): out of the part nothing is ahead and
/// it refuses (EXTRUDE_UPTO_NEXT_NO_DIVISION); flipped into the part it stops at the far face.
#[test]
fn up_to_next_from_a_parts_face_refuses_outward_and_crosses_it_flipped() {
    for (op, flip) in [("INTERSECT", false), ("NEW", false), ("INTERSECT", true), ("NEW", true)] {
        let mut s = block();
        let top = top_plane_at(&mut s, 25.0);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(50.0), mm(25.0)), mm(10.0));
        let sid = s.sketch(Reference::FeaturePlane(top), sk);
        let circle = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(circle));
            p.set("endBound", en("UP_TO_NEXT"));
            p.set("oppositeDirection", ParamValue::Bool(flip));
            p.set("operationType", en(op));
            p.set("defaultScope", ParamValue::Bool(true));
        });
        if !flip {
            assert_eq!(s.last_status(), (FeatureStatus::Error, "Up to next termination problem, consider switching it to up to part.".to_string()), "{op}");
            continue;
        }
        let r = s.ok();
        let pin = std::f64::consts::PI * mm(10.0).powi(2) * mm(25.0);
        let small = r.context.bodies.iter().map(|b| b.shape.volume().unwrap()).fold(f64::MAX, f64::min);
        assert!(near(small, pin, 1e-12), "{op}: {small}");
    }
}

/// Live's texts (err18, docs/parity/error-wording.md): Up to next with nothing ahead, a revolve whose axis crosses
/// its profile, and a loft of two profiles sketched on one plane.
#[test]
fn up_to_next_revolve_and_loft_failures_read_onshape_text() {
    let mut s = block();
    s.ok();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(100.0), mm(100.0)), mm(5.0));
    let far = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let circle = s.region(far);
    let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
    let c = circle.clone();
    t.add("extrude", move |p| {
        p.set("entities", q(c));
        p.set("endBound", en("UP_TO_NEXT"));
        p.set("operationType", en("NEW"));
    });
    assert_eq!(t.last_status(), (FeatureStatus::Error, "Up to next termination problem, consider switching it to up to part.".to_string()));

    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(60.0, 40.0), (70.0, 40.0), (70.0, 50.0), (60.0, 50.0)], true);
    let rs = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let square = s.region(rs);
    // (The axis in a sketch of its own, as live's: in the square's sketch it would split the region.)
    let mut sk = noshape_sketch::Sketch::new();
    let ax = sk.add_line(DVec2::new(mm(65.0), mm(30.0)), DVec2::new(mm(65.0), mm(60.0))).0;
    let axs = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
    let sq = square.clone();
    t.add("revolve", move |p| {
        p.set("entities", q(sq));
        p.set("axis", q(Reference::SketchEntity { sketch: axs, entity: ax }));
    });
    assert_eq!(t.last_status(), (FeatureStatus::Error, "Revolve would create self-intersecting part.".to_string()));

    // (An axis normal to the profile: live's REVOLVE_PERPENDICULAR, rv131-axis-normal.)
    let mut sk = noshape_sketch::Sketch::new();
    let up = sk.add_line(DVec2::new(mm(65.0), mm(0.0)), DVec2::new(mm(65.0), mm(30.0))).0;
    let ups = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
    let sq = square.clone();
    t.add("revolve", move |p| {
        p.set("entities", q(sq));
        p.set("axis", q(Reference::SketchEntity { sketch: ups, entity: up }));
    });
    assert_eq!(t.last_status(), (FeatureStatus::Error, "Revolved face is perpendicular to axis.".to_string()));

    s.add("loft", move |p| {
        p.set("sheetProfilesArray", ParamValue::Array([circle, square].into_iter().map(|r| {
            let mut v = ParamValues::default();
            v.set("sheetProfileEntities", q(r));
            v
        }).collect()));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Could not determine loft direction.".to_string()));
}

/// sweep.fs: "Lock profile direction" checks its direction before the
/// wall and the path (live p1audit sweep-lockdir: "Direction to lock" pink).
#[test]
fn sweep_checks_the_lock_direction_first() {
    for body in ["SOLID", "THIN"] {
        let mut s = block();
        s.add("sweep", move |p| {
            p.set("bodyType", en(body));
            p.set("profileControl", en("LOCK_DIRECTION"));
        });
        assert_eq!(s.last_status(), (FeatureStatus::Error, "Select direction to lock.".to_string()));
    }
}

/// sweep.fs: a thin sweep checks its wall before the path.
#[test]
fn thin_sweep_checks_the_wall_first() {
    let mut s = block();
    s.add("sweep", |p| p.set("bodyType", en("THIN")));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select faces or sketch regions to sweep.".to_string()));
    let st = s.regen();
    assert_eq!(st.display.features.last().unwrap().faulty, vec!["wallShape".to_string()]);
    let mut s = block();
    s.add("sweep", |_| {});
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Select entities for sweep path.".to_string()));
}

/// Live since 12-12 (live2 sw1212-sweep-open, 5 cases): a Solid sweep with neither profiles nor path marks both
/// fields; with profiles, the path alone.
#[test]
fn an_empty_solid_sweep_marks_both_fields() {
    let mut s = block();
    s.add("sweep", |_| {});
    let r = s.regen();
    assert_eq!(r.display.features.last().unwrap().faulty, vec!["profiles".to_string(), "path".to_string()]);
    let mut s = block();
    s.add("sweep", |p| p.set("bodyType", en("SURFACE")));
    let r = s.regen();
    assert!(!r.display.features.last().unwrap().faulty.contains(&"profiles".to_string()));
}

/// Live depth batch 3 (sweep-thin-edge-no-trim-ok, 11-26): a 40 x 30 x 10 block's front top edge swept Thin along its
/// right top edge, Thickness 1 5 mm, Trim ends off, Add: the wall is the block's top swept up or down 5 mm; one part.
/// With Trim ends on, sweep.fs finds no planes to trim to: its warning, the same wall.
#[test]
fn a_thin_sweep_of_an_edge_along_an_edge_square_to_it() {
    let block = || {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        s
    };
    for trim in [false, true] {
        let mut s = block();
        let r = s.ok();
        let v0 = volume(&r, 0);
        let (wall, path) = (edge_near(&r, 0, DVec3::new(0.02, 0.0, 0.01)), edge_near(&r, 0, DVec3::new(0.04, 0.01, 0.01)));
        let part = Reference::Body(r.context.bodies[0].id.clone());
        s.add("sweep", move |p| {
            p.set("bodyType", en("THIN"));
            p.set("operationType", en("ADD"));
            p.set("booleanScope", q(part));
            p.set("wallShape", q(wall));
            p.set("path", q(path));
            p.set("thickness1", expr("5 mm"));
            p.set("thickness2", expr("0 mm"));
            p.set("trimEnds", ParamValue::Bool(trim));
        });
        if trim {
            assert_eq!(s.last_status(), (FeatureStatus::Warning, "Failed to find planes to trim to. Try deselecting \"Trim ends\" option.".to_string()));
        }
        let r = s.ok();
        assert_eq!(r.context.bodies.len(), 1);
        let added = (volume(&r, 0) - v0) * 1e9;
        assert!(near(added, 0.0, 1e-6) || near(added, 40.0 * 30.0 * 5.0, 1e-6), "{added}");
    }
}

fn edge_near(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    let v = noshape_kernel::make_vertex(p).unwrap();
    for (i, e) in b.shape.edges().iter().enumerate() {
        if noshape_kernel::distance(&v, e).is_ok_and(|d| d.distance < 1e-9) {
            return Reference::Edge((*b.edges[i]).clone());
        }
    }
    panic!("no edge at {p:?}");
}

/// Live L1/L2 ("psb L1-4 draft"): block 40×20×10, side faces split at z=5,
/// parting edges at z=5, pull = Top. One sided 3°: 7921.8461 mm³ (upper
/// faces narrow upward); first Opposite direction: 8079.0694 (same faces);
/// Two sided 3° / 10°: 8348.7418; second Opposite off: 7819.7608.
#[test]
fn parting_line_draft_sides_as_live() {
    let run = |sides: &str, opposite: bool, second_opposite: bool| -> f64 {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let z5 = top_plane_at(&mut s, 5.0);
        let r = s.ok();
        let sides_at = |r: &RegenResult, z: f64| vec![face_at(r, 0, DVec3::new(mm(20.0), 0.0, mm(z))), face_at(r, 0, DVec3::new(mm(20.0), mm(20.0), mm(z))), face_at(r, 0, DVec3::new(0.0, mm(10.0), mm(z))), face_at(r, 0, DVec3::new(mm(40.0), mm(10.0), mm(z)))];
        let targets = sides_at(&r, 5.0);
        s.add("splitPart", move |p| {
            p.set("splitType", en("FACE"));
            p.set("faceTargets", ParamValue::Query(targets));
            p.set("faceTools", q(Reference::FeaturePlane(z5)));
        });
        let r = s.ok();
        let edges = vec![
            edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0))),
            edge_near(&r, 0, DVec3::new(mm(20.0), mm(20.0), mm(5.0))),
            edge_near(&r, 0, DVec3::new(0.0, mm(10.0), mm(5.0))),
            edge_near(&r, 0, DVec3::new(mm(40.0), mm(10.0), mm(5.0))),
        ];
        let sides = sides.to_string();
        s.add("draft", move |p| {
            p.set("draftFeatureType", en("PARTING_LINE"));
            p.set("partingEdges", ParamValue::Query(edges));
            p.set("pullDirectionEntity", q(Reference::Plane(DatumPlane::Top)));
            p.set("partingLineSides", en(&sides));
            p.set("angle", expr("3 deg"));
            p.set("secondAngle", expr("10 deg"));
            p.set("pullDirection", ParamValue::Bool(opposite));
            p.set("secondPullDirection", ParamValue::Bool(second_opposite));
        });
        volume(&s.ok(), 0) * 1e9
    };
    for (sides, opp, opp2, want) in [("ONE_SIDED", false, true, 7921.8461), ("ONE_SIDED", true, true, 8079.0694), ("TWO_SIDED", false, true, 8348.7418), ("TWO_SIDED", true, true, 8191.5184), ("TWO_SIDED", false, false, 7819.7608)] {
        let v = run(sides, opp, opp2);
        assert!((v - want).abs() < 1e-3, "{sides} opposite {opp} second {opp2}: {v} vs live {want}");
    }
}

/// A Two sided parting line Draft on the 40 × 30 × 10 block's bottom front edge, pull up (psui DR99): the bottom
/// face is square to the pull (live fails, DRAFT_FAILED), so only the front face drafts, by the second angle (std:
/// faces along the pull take `secondAngle`, 3° by default), widening upward: 12000 + ½·40·10·10·tan 3° mm³, six
/// faces, one bottom.
#[test]
fn two_sided_parting_draft_beside_a_face_square_to_the_pull() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(20.0), mm(15.0), mm(10.0)));
    let edge = edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, 0.0));
    s.add("draft", move |p| {
        p.set("draftFeatureType", en("PARTING_LINE"));
        p.set("partingEdges", ParamValue::Query(vec![edge]));
        p.set("pullDirectionEntity", ParamValue::Query(vec![top]));
        p.set("partingLineSides", en("TWO_SIDED"));
        p.set("angle", expr("6 deg"));
    });
    let r = s.ok();
    let want = 12000.0 + 0.5 * 40.0 * 10.0 * 10.0 * 3f64.to_radians().tan();
    assert!((volume(&r, 0) * 1e9 - want).abs() < 1e-3, "{} vs {want}", volume(&r, 0) * 1e9);
    let faces = r.context.bodies[0].shape.faces();
    assert_eq!(faces.len(), 6);
    assert_eq!(faces.iter().filter(|f| f.centroid().is_ok_and(|c| c.z.abs() < 1e-9)).count(), 1, "one bottom face");
}

/// A One sided parting line Draft's manipulators as std's (audit-part-studio M8): on the 40 × 20 × 10 block's
/// top front edge with the pull up, the front face (away from the pull) is drafted: its angle arc turns about the
/// edge's middle (axis −X) from an inch below it, its flip arrow sits a quarter along the front face's coedge (x 10)
/// pointing down into it; std's draftManipulatorChange turns an arc dragged to −5° into Opposite direction and 5°.
#[test]
fn parting_line_draft_manipulators_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let edge = edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)));
    s.add("draft", move |p| {
        p.set("draftFeatureType", en("PARTING_LINE"));
        p.set("partingEdges", ParamValue::Query(vec![edge]));
        p.set("pullDirectionEntity", q(Reference::Plane(DatumPlane::Top)));
        p.set("partingLineSides", en("ONE_SIDED"));
        // The dialog's draftEditLogic picks the steeper face (the front): not the more along one.
        p.set("alongPull", ParamValue::Bool(false));
        p.set("angle", expr("3 deg"));
    });
    let draft = s.ps.features.last().unwrap().clone();
    let before = r.context.clone();
    let m = noshape_model::interaction::draft_parting_manipulators(&before, &draft.params, &s.units);
    let keys: Vec<&str> = m.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["flipManipulator", "angleManipulator"], "{m:?}");
    use noshape_model::display::FeatureManipulator as M;
    let M::Flip { base, direction, .. } = &m[0].1 else { panic!("{m:?}") };
    assert!((*base - DVec3::new(mm(10.0), 0.0, mm(10.0))).length() < 1e-9 && direction.z < -0.999, "{m:?}");
    let M::Angular { axis_origin, axis_direction, rotation_origin, angle, .. } = &m[1].1 else { panic!("{m:?}") };
    assert!((*axis_origin - DVec3::new(mm(20.0), 0.0, mm(10.0))).length() < 1e-9 && axis_direction.x < -0.999, "{m:?}");
    assert!((*rotation_origin - DVec3::new(mm(20.0), 0.0, mm(10.0 - 25.4))).length() < 1e-9 && (angle - 3f64.to_radians()).abs() < 1e-12, "{m:?}");
    let mut moved = m[1].1.clone();
    if let M::Angular { angle, .. } = &mut moved {
        *angle = -5f64.to_radians();
    }
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "draft", draft.id, &draft.name, &s.units, &draft.params, "angleManipulator", &moved).expect("std's change function ran");
    assert_eq!(changed.get("pullDirection"), Some(&ParamValue::Bool(true)), "{changed:?}");
    let a = match changed.get("angle") {
        Some(ParamValue::Expr(e)) => noshape_units::evaluate_as(&e.text, noshape_units::Dim::ANGLE, &s.units, &noshape_units::EmptyScope).unwrap().value,
        other => panic!("angle: {other:?}"),
    };
    assert!((a - 5f64.to_radians()).abs() < 1e-9, "{changed:?}");
}

/// A partial fillet's bound handle as std's (audit-part-studio M5): Position 0.25 on the 40 mm top front edge, Opposite
/// direction on: the arrow's tip is the bound's point, its offset 10 mm (0.25 of the edge) back along the edge; std's
/// filletManipulatorChange turns the arrow dragged to 20 mm into Start position 0.5.
#[test]
fn partial_fillet_manipulator_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let edge = edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("radius", expr("2 mm"));
        p.set("isPartial", ParamValue::Bool(true));
        p.set("partialFirstEdgeTotalParameter", expr("0.25"));
        p.set("partialOppositeParameter", ParamValue::Bool(true));
    });
    let fillet = s.ps.features.last().unwrap().clone();
    let m = noshape_model::interaction::partial_fillet_manipulators(&r.context, &fillet.params, &s.units);
    use noshape_model::display::FeatureManipulator as M;
    let [(key, M::Linear { base, direction, offset, max, .. })] = m.as_slice() else { panic!("one bound arrow: {m:?}") };
    assert_eq!(key, "partialPointOnEdgeManipulator.0");
    let tip = *base + *direction * *offset;
    assert!((tip.z - mm(10.0)).abs() < 1e-9 && tip.y.abs() < 1e-9 && ((tip.x - mm(10.0)).abs() < 1e-9 || (tip.x - mm(30.0)).abs() < 1e-9), "tip {tip}");
    assert!((offset - mm(10.0)).abs() < 1e-9 && (max - mm(40.0)).abs() < 1e-9 && direction.x.abs() > 0.999, "{m:?}");
    let mut moved = m[0].1.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = mm(20.0);
    }
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*r.context).clone(), "fillet", fillet.id, &fillet.name, &s.units, &fillet.params, key, &moved).expect("std's change function ran");
    let f = match changed.get("partialFirstEdgeTotalParameter") {
        Some(ParamValue::Expr(e)) => noshape_units::evaluate_as(&e.text, noshape_units::Dim::UNITLESS, &s.units, &noshape_units::EmptyScope).unwrap().value,
        other => panic!("{other:?} in {changed:?}"),
    };
    assert!((f - 0.5).abs() < 1e-9, "{changed:?}");
}

/// draft.fs: parting edges on two parts draft each part (two frustums);
/// a parting line stepped to two heights (front/back at z 5, ends at z 3)
/// hinges each face about its own edge.
#[test]
fn parting_line_draft_on_two_parts_and_steps() {
    let tn = 5f64.to_radians().tan();
    let draft = |s: &mut Studio, edges: Vec<Reference>| {
        s.add("draft", move |p| {
            p.set("draftFeatureType", en("PARTING_LINE"));
            p.set("pullDirectionEntity", q(Reference::Plane(DatumPlane::Top)));
            p.set("partingEdges", ParamValue::Query(edges));
            p.set("angle", expr("5 deg"));
        });
    };
    let mut s = Studio::new();
    for x0 in [0.0, 40.0] {
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(x0, 0.0), (x0 + 20.0, 0.0), (x0 + 20.0, 20.0), (x0, 20.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
            p.set("operationType", en("NEW"));
        });
    }
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let mut bottom = Vec::new();
    for (bi, x0) in [(0, 0.0), (1, 40.0)] {
        for p in [(x0 + 10.0, 0.0), (x0 + 10.0, 20.0), (x0, 10.0), (x0 + 20.0, 10.0)] {
            bottom.push(edge_near(&r, bi, DVec3::new(mm(p.0), mm(p.1), 0.0)));
        }
    }
    draft(&mut s, bottom);
    let r = s.ok();
    let h = mm(10.0);
    let side = |d: f64| mm(20.0) - d;
    let v = h / 6.0 * (side(0.0).powi(2) + side(2.0 * h * tn).powi(2) + 4.0 * side(h * tn).powi(2));
    for bi in 0..2 {
        assert!(near(volume(&r, bi), v, 1e-11), "part {bi}: {} vs {v}", volume(&r, bi));
    }

    // Stepped: block 40×20×10, front/back split at z 5, ends at z 3.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    for (z, faces) in [(5.0, [(20.0, 0.0), (20.0, 20.0)]), (3.0, [(0.0, 10.0), (40.0, 10.0)])] {
        let plane = top_plane_at(&mut s, z);
        let r = s.ok();
        let targets: Vec<Reference> = faces.iter().map(|p| face_at(&r, 0, DVec3::new(mm(p.0), mm(p.1), mm(5.0)))).collect();
        s.add("splitPart", move |p| {
            p.set("splitType", en("FACE"));
            p.set("faceTargets", ParamValue::Query(targets));
            p.set("faceTools", q(Reference::FeaturePlane(plane)));
        });
    }
    let r = s.ok();
    let edges = vec![
        edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0))),
        edge_near(&r, 0, DVec3::new(mm(20.0), mm(20.0), mm(5.0))),
        edge_near(&r, 0, DVec3::new(0.0, mm(10.0), mm(3.0))),
        edge_near(&r, 0, DVec3::new(mm(40.0), mm(10.0), mm(3.0))),
    ];
    draft(&mut s, edges);
    let r = s.ok();
    // Each upper face leans in from its own parting edge: the section at z
    // is (40 − 2·max(0, z − 3)·tan) × (20 − 2·max(0, z − 5)·tan).
    let area = |z: f64| (mm(40.0) - 2.0 * (z - mm(3.0)).max(0.0) * tn) * (mm(20.0) - 2.0 * (z - mm(5.0)).max(0.0) * tn);
    let simpson = |a: f64, b: f64| (b - a) / 6.0 * (area(a) + 4.0 * area((a + b) / 2.0) + area(b));
    let v = simpson(0.0, mm(3.0)) + simpson(mm(3.0), mm(5.0)) + simpson(mm(5.0), mm(10.0));
    assert!(near(volume(&r, 0), v, 1e-11), "stepped: {} vs {v}", volume(&r, 0));
}

/// FSW-draft (live "psb (10-25 m) curved parting line draft"): parting
/// lines off any plane perpendicular to the pull, a 30° sloped ellipse and a
/// saddle on a Ø20 × 20 cylinder, draft the faces beside them into ruled
/// draft surfaces (every normal 5° off the plane perpendicular to the pull),
/// with live's volumes, 4 faces, and live's sample points on the drafted
/// faces.
#[test]
#[ignore = "T2: 44 s"]
fn parting_line_draft_on_curves_as_live() {
    use noshape_kernel as k;
    let cylinder = || k::make_cylinder(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), mm(10.0), mm(20.0), 2.0 * PI).unwrap();
    let split = |cutter: k::Shape| -> String {
        let halves = k::split(&[cylinder()], &[cutter], &k::BooleanOptions::default()).unwrap().shape.solids();
        assert_eq!(halves.len(), 2);
        let joined = k::fuse_all(&halves, &k::BooleanOptions { unify: false, ..Default::default() }).unwrap().shape;
        String::from_utf8(joined.to_brep_bytes().unwrap()).unwrap()
    };
    let n = DVec3::new(0.0, -0.5, 3f64.sqrt() / 2.0);
    let sloped = split(k::make_plane_face(&k::Plane::from_normal(DVec3::new(0.0, 0.0, mm(10.0)), n), -0.05, 0.05, -0.05, 0.05).unwrap());
    let saddle_tool = k::make_cylinder(&k::Plane::from_normal(DVec3::new(mm(-30.0), 0.0, mm(25.0)), DVec3::X), mm(15.0), mm(60.0), 2.0 * PI).unwrap();
    let side = saddle_tool.faces().into_iter().find(|f| !f.is_planar()).unwrap();
    let saddle = split(side);
    // (case, live volume mm³, faces, live samples on the drafted faces)
    let live: &[(&str, f64, usize, &[[f64; 3]])] = &[
        ("A1", 5974.3440838, 4, &[[5.799460875479449, -7.975248451182833, 6.919026107587454], [1.1926223897340549e-15, 9.860903456816864, 17.363383455612777], [-5.79946087547943, -7.975248451182982, 6.91902610758754], [5.485933910552797, -7.515611939173613, 13.278549162453533], [1.0842021724855044e-15, 9.304517284084328, 23.722906510478868], [-5.4859339105527525, -7.515611939173795, 13.278549162453675], [5.172406945626143, -7.0559754271643955, 19.638072217319614], [1.0299920638612292e-15, 8.748131111351793, 30.082429565344956], [-5.172406945626071, -7.055975427164608, 19.638072217319806]]),
        ("A2", 6616.0458993, 4, &[[6.583067134073691, -9.12403017582056, -8.975498526468815], [1.3552527156068805e-15, 11.251494174430329, 1.4688588215564908], [-6.583067134073806, -9.124030175820488, -8.975498526468872], [6.269634015245872, -8.664531243982609, -2.617879028540042], [1.3010426069826053e-15, 10.695274541350182, 7.826478319485273], [-6.269634015245962, -8.664531243982552, -2.6178790285400324], [5.956200896418054, -8.205032312144658, 3.7397404693887335], [1.1926223897340549e-15, 10.139054908270037, 14.184097817414063], [-5.956200896418117, -8.205032312144617, 3.739740469388809]]),
        ("A3", 6948.9073276, 4, &[[6.583067134073694, -9.124030175820566, -8.975498526468913], [1.4094628242311558e-15, 11.251494174430338, 1.4688588215563936], [-6.583067134073812, -9.124030175820497, -8.97549852646897], [6.269634015245897, -8.664531243982644, -2.6178790285405444], [1.3010426069826053e-15, 10.695274541350226, 7.826478319484774], [-6.2696340152459875, -8.66453124398259, -2.617879028540534], [5.956200896418101, -8.205032312144724, 3.7397404693878205], [1.2468324983583301e-15, 10.139054908270117, 14.184097817413148], [-5.956200896418162, -8.205032312144683, 3.7397404693878946], [6.643239073128212, -9.080417254266479, 19.634770155408805], [1.3552527156068805e-15, 11.251579995664752, 30.079127503434147], [-6.64323907312823, -9.080417254266365, 19.634770155409004], [6.303062870276137, -8.640301843119216, 13.276714683613811], [1.2468324983583301e-15, 10.695322219813717, 23.721072031639146], [-6.3030628702761575, -8.640301843119124, 13.276714683613951], [5.962886667424062, -8.200186431971956, 6.918659211818821], [1.3010426069826053e-15, 10.139064443962685, 17.363016559844144], [-5.962886667424085, -8.200186431971883, 6.918659211818906]]),
        ("A4", 7312.6949679, 4, &[[6.583067134073696, -9.124030175820568, -8.975498526468947], [1.4094628242311558e-15, 11.25149417443034, 1.4688588215563594], [-6.583067134073812, -9.124030175820499, -8.975498526469], [6.269634015245908, -8.66453124398266, -2.617879028540732], [1.2468324983583301e-15, 10.695274541350244, 7.826478319484586], [-6.269634015245996, -8.664531243982603, -2.6178790285407216], [5.956200896418117, -8.205032312144748, 3.7397404693874847], [1.2468324983583301e-15, 10.139054908270145, 14.18409781741281], [-5.95620089641818, -8.205032312144708, 3.7397404693875607], [7.479375637452052, -10.037783915771223, 19.62953842484463], [1.5720931501039814e-15, 12.521545134912301, 30.073895772869875], [-7.479375637452168, -10.037783915771186, 19.629538424844217], [6.767583183789376, -9.172172210621829, 13.27380816663398], [1.4094628242311558e-15, 11.400858408284588, 23.718165514659237], [-6.767583183789465, -9.17217221062181, 13.27380816663364], [6.055790730126701, -8.306560505472433, 6.918077908423329], [1.2468324983583301e-15, 10.280171681656872, 17.3624352564486], [-6.055790730126762, -8.30656050547243, 6.918077908423057]]),
        ("B", 6099.8617685, 4, &[[-7.97661043759583, 5.882822453894209, 12.238347129987373], [9.911175892762973, 0.021198333822605595, 11.015020315051162], [-7.97854786103948, -5.880089448434165, 12.237180837686914], [-7.6844212331077975, 5.680836635500913, 16.298367459477838], [9.555970859944113, 0.020483295330935177, 15.07504064454163], [-7.686294075732567, -5.6782012169390095, 16.297201167177374], [-7.3922320286197625, 5.478850817107615, 20.358387788968304], [9.200765827125256, 0.01976825683926476, 19.1350609740321], [-7.394040290425652, -5.47631298544385, 20.357221496667837]]),
    ];
    for &(case, volume_mm3, n_faces, samples) in live {
        let mut s = Studio::new();
        let brep = if case == "B" { saddle.clone() } else { sloped.clone() };
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let edges: Vec<Reference> = b
            .shape
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                let i = e.edge_info().unwrap();
                let mid = e.point_at((i.first_param + i.last_param) * 0.5).unwrap();
                mid.z > mm(1.0) && mid.z < mm(19.0) && !matches!(i.curve, k::Curve::Line { .. })
            })
            .map(|(i, _)| Reference::Edge((*b.edges[i]).clone()))
            .collect();
        assert!(!edges.is_empty(), "{case}");
        s.add("draft", move |p| {
            p.set("draftFeatureType", en("PARTING_LINE"));
            p.set("pullDirectionEntity", q(Reference::Plane(DatumPlane::Top)));
            p.set("partingEdges", ParamValue::Query(edges));
            p.set("partingLineSides", en(match case {
                "A3" => "SYMMETRIC",
                "A4" => "TWO_SIDED",
                _ => "ONE_SIDED",
            }));
            p.set("alongPull", ParamValue::Bool(case != "A2"));
            p.set("angle", expr("5 deg"));
            p.set("secondAngle", expr("10 deg"));
        });
        let r = s.ok();
        let b = &r.context.bodies[0];
        assert!(b.shape.is_valid(), "{case}");
        let v = volume(&r, 0) * 1e9;
        eprintln!("{case}: {v:.7} mm³ (live {volume_mm3})");
        assert_eq!(b.shape.faces().len(), n_faces, "{case}");
        // The drafted faces are B-splines (live: SPLINE).
        let drafted: Vec<k::Shape> = b.shape.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(k::Surface::BSpline { .. }))).collect();
        // Live's samples within the part lie on our drafted faces (some are
        // beyond the trimmed face), where the normal is 5° (10°) off the
        // plane perpendicular to the pull.
        let (lo, hi) = (b.shape.bounding_box(true).unwrap().min.z, b.shape.bounding_box(true).unwrap().max.z);
        let mut checked = 0;
        for p in samples {
            let pt = DVec3::new(mm(p[0]), mm(p[1]), mm(p[2]));
            if pt.z < lo + mm(0.5) || pt.z > hi - mm(0.5) {
                continue;
            }
            // Exact where the curve is level; ~1.3e-5 mm where it slopes:
            // live's surface is Parasolid's fit within its 1e-5 mm precision.
            let off = drafted.iter().map(|f| f.project_point(pt).unwrap().distance).fold(f64::MAX, f64::min);
            assert!(off < mm(5e-5), "{case}: live sample {p:?} is {off} m off our faces");
            checked += 1;
        }
        assert!(checked >= 3, "{case}: {checked} samples inside");
        // Their normals are all 5° (A4: 5° and 10°) off the plane perpendicular to the pull.
        assert_eq!(drafted.len(), if matches!(case, "A3" | "A4") { 2 } else { 1 }, "{case}");
        for f in &drafted {
            let bb = f.uv_bounds().unwrap();
            let nz: Vec<f64> = [(0.1, 0.1), (0.5, 0.5), (0.9, 0.3), (0.3, 0.8)].iter().map(|(fu, fv)| f.normal_at_uv(bb[0] + fu * (bb[1] - bb[0]), bb[2] + fv * (bb[3] - bb[2])).unwrap().normalize().z.abs()).collect();
            let ok = |deg: f64| nz.iter().all(|z| (z - deg.to_radians().sin()).abs() < 1e-6);
            assert!(ok(5.0) || (case == "A4" && ok(10.0)), "{case}: normals {nz:?}");
        }
        // That fit tolerance over the drafted faces: ~4e-6 of the volume.
        assert!((v - volume_mm3).abs() < 0.05, "{case}: {v} mm³ vs live {volume_mm3}");
    }
}

/// Live L12 ("psb L12-13 sweep"): a Ø10 circle at the middle of a 100 mm
/// line sweeps the half toward the path's start (3926.9908 mm³), the other
/// half with the path's Opposite direction, the whole path (7853.9816) with
/// Extend to full path.
#[test]
fn sweep_from_the_middle_of_the_path_as_live() {
    let run = |opposite: bool, extend: bool| -> (f64, f64) {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let path = polyline(&mut sk, &[(0.0, 0.0), (100.0, 0.0)], false);
        let path_sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let x50 = s.add("cPlane", |p| {
            p.set("entities", q(Reference::Plane(DatumPlane::Right)));
            p.set("offset", expr("50 mm"));
        });
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, 0.005);
        let profile_sketch = s.sketch(Reference::FeaturePlane(x50), sk);
        let region = s.region(profile_sketch);
        s.add("sweep", move |p| {
            p.set("profiles", q(region));
            p.set("path", ParamValue::Query(path.iter().map(|&e| Reference::SketchEntity { sketch: path_sketch, entity: e }).collect()));
            p.set("pathOppositeDirection", ParamValue::Bool(opposite));
            p.set("extendToFullPath", ParamValue::Bool(extend));
        });
        let r = s.ok();
        let bb = r.context.bodies[0].shape.bounding_box(false).unwrap();
        (volume(&r, 0) * 1e9, (bb.min.x + bb.max.x) * 0.5 * 1e3)
    };
    let (v, cx) = run(false, false);
    assert!((v - 3926.9908).abs() < 1e-3 && (cx - 25.0).abs() < 1e-6, "{v} centred at x {cx}");
    let (v, cx) = run(true, false);
    assert!((v - 3926.9908).abs() < 1e-3 && (cx - 75.0).abs() < 1e-6, "{v} centred at x {cx}");
    let (v, _) = run(false, true);
    assert!((v - 7853.9816).abs() < 1e-3, "{v}");
}

/// A circle swept along a spline ends in circles, as live's (c2-surfaces-lofts-projected's Sweep 2: OCCT's sweep left
/// them B-splines): a 3 mm circle on Right along a spline on Top from the origin, its two end edges circles of 3 mm
/// round its caps' centres, the solid valid.
#[test]
fn a_circle_swept_along_a_spline_ends_in_circles() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let points: Vec<DVec2> = [(0.0, 0.0), (30.0, 10.0), (60.0, -5.0), (90.0, 0.0)].iter().map(|&(x, y)| DVec2::new(mm(x), mm(y))).collect();
    let spline = sk.add_fit_spline(&points).unwrap();
    let path_sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(3.0));
    let profile_sketch = s.sketch(Reference::Plane(DatumPlane::Right), sk);
    let region = s.region(profile_sketch);
    s.add("sweep", move |p| {
        p.set("profiles", q(region));
        p.set("path", q(Reference::SketchEntity { sketch: path_sketch, entity: spline.0 }));
    });
    let r = s.ok();
    let b = &r.context.bodies[0].shape;
    assert!(b.is_valid());
    let caps: Vec<DVec3> = b.faces().iter().filter(|f| f.is_planar()).map(|f| f.centroid().unwrap()).collect();
    assert_eq!(caps.len(), 2);
    let circles: Vec<(DVec3, f64)> = b.edges().iter().filter_map(|e| if let Ok(noshape_kernel::Curve::Circle { center, radius, .. }) = e.edge_curve() { Some((center, radius)) } else { None }).collect();
    assert_eq!(circles.len(), 2, "{:?}", b.edges().iter().map(|e| e.edge_curve()).collect::<Vec<_>>());
    for (c, radius) in circles {
        assert!((radius - mm(3.0)).abs() < 1e-9 && caps.iter().any(|p| (*p - c).length() < 1e-6), "{c} r {radius}, caps {caps:?}");
    }
}

/// An Extrude with draft of a closed spline (OCCT's draft fails on its side, as on a gear's involutes): built, three
/// faces, narrowing from the sketch, its volume Steiner's for the convex profile (A·h − L·tanα·h²/2 + π·tan²α·h³/3).
#[test]
fn a_drafted_extrude_of_a_spline_narrows_as_steiner() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let mut points: Vec<DVec2> = (0..8).map(|k| f64::from(k) * std::f64::consts::TAU / 8.0).map(|t| DVec2::new(mm(20.0 * t.cos()), mm(10.0 * t.sin()))).collect();
    // A closed fit spline lists its first point again at the end.
    points.push(points[0]);
    sk.add_closed_fit_spline(&points).unwrap();
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
        p.set("hasDraft", ParamValue::Bool(true));
        p.set("draftAngle", expr("3 deg"));
        p.set("draftPullDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    let b = &r.context.bodies[0].shape;
    assert!(b.is_valid());
    let faces = b.faces();
    assert_eq!(faces.len(), 3);
    let cap = |z: f64| faces.iter().find(|f| f.is_planar() && (f.centroid().unwrap().z - mm(z)).abs() < 1e-9).unwrap_or_else(|| panic!("a cap at z {z}"));
    let (base, top) = (cap(0.0), cap(10.0));
    let a = base.area().unwrap() / mm(1.0).powi(2);
    assert!(top.area().unwrap() / mm(1.0).powi(2) < a, "narrowing from the sketch");
    let l: f64 = base.edges().iter().map(|e| e.length().unwrap() / mm(1.0)).sum();
    let (h, t) = (10.0, 3f64.to_radians().tan());
    let want = a * h - l * t * h * h / 2.0 + std::f64::consts::PI * t * t * h * h * h / 3.0;
    let v = volume(&r, 0) * 1e9;
    assert!((v - want).abs() < 1e-4 * want, "{v} mm³ vs Steiner {want}");
}

/// A profile on a closed path sweeps the whole loop whichever way the path runs (cf-snap-hook's Sweep 1: a lip round
/// a case's rim, its profile's plane crossing the rim twice): a 2 mm square on Right round a 40 × 20 mm rectangle
/// that starts at a corner, 4 mm² × 120 mm, not half of it.
#[test]
fn a_profile_on_a_closed_path_sweeps_the_whole_loop() {
    for opposite in [false, true] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let path = polyline(&mut sk, &[(-20.0, -10.0), (20.0, -10.0), (20.0, 10.0), (-20.0, 10.0)], true);
        let path_sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(-11.0, -1.0), (-9.0, -1.0), (-9.0, 1.0), (-11.0, 1.0)], true);
        let profile_sketch = s.sketch(Reference::Plane(DatumPlane::Right), sk);
        let region = s.region(profile_sketch);
        s.add("sweep", move |p| {
            p.set("profiles", q(region));
            p.set("path", entities(path_sketch, &path));
            p.set("pathOppositeDirection", ParamValue::Bool(opposite));
        });
        let r = s.ok();
        assert!(r.context.bodies[0].shape.is_valid());
        let v = volume(&r, 0) * 1e9;
        assert!((v - 480.0).abs() < 1e-6, "opposite {opposite}: {v} mm³");
    }
}

/// Live core q-guided-loft (11-17): lines (0,0)-(40,0) and (0,60)-(40,60) on Top lofted as a surface along 3-point arcs
/// via (-8, 30, 10) and (48, 30, 10). Defaults: one face of 3269.1654 mm², straight across between the guides (z 10 at
/// x 4 and x 20, y 30). Both guides Normal to guide fail BSURF_INCONSISTENT_CONDITIONS_ERROR; guide 1 Tangent to guide,
/// or Start Normal to profile with the guides, LOFT_START_OR_END_CONDITIONS_WITH_GUIDES_FAILED.
#[test]
fn a_guided_loft_with_guide_and_end_conditions_as_live() {
    let mm = |v: f64| v * 1e-3;
    let run = |g1: &str, g2: &str, start: Option<(&str, &str)>| -> Result<(f64, f64, f64), String> {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p1 = sk.add_line(DVec2::ZERO, DVec2::new(mm(40.0), 0.0)).0;
        let p2 = sk.add_line(DVec2::new(0.0, mm(60.0)), DVec2::new(mm(40.0), mm(60.0))).0;
        let ends = [(0.0, 0.0), (0.0, 60.0), (40.0, 0.0), (40.0, 60.0)].map(|(x, y)| sk.add_point(DVec2::new(mm(x), mm(y))).0);
        let top = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let up = s.add("cPlane", |p| {
            p.set("entities", q(Reference::Plane(DatumPlane::Top)));
            p.set("offset", expr("10 mm"));
        });
        let mut sk = noshape_sketch::Sketch::new();
        let mids = [(-8.0, 30.0), (48.0, 30.0)].map(|(x, y)| sk.add_point(DVec2::new(mm(x), mm(y))).0);
        let mid = s.sketch(Reference::FeaturePlane(up), sk);
        let pt = |sketch: FeatureId, entity: u32| Reference::SketchEntity { sketch, entity };
        // Each arc on the plane through its three points.
        let mut guides = Vec::new();
        for (k, (a, m, b)) in [(DVec3::ZERO, DVec3::new(-8.0, 30.0, 10.0), DVec3::new(0.0, 60.0, 0.0)), (DVec3::new(40.0, 0.0, 0.0), DVec3::new(48.0, 30.0, 10.0), DVec3::new(40.0, 60.0, 0.0))].into_iter().enumerate() {
            let plane = s.add("cPlane", |p| {
                p.set("cplaneType", en("THREE_POINT"));
                p.set("entities", ParamValue::Query(vec![pt(top, ends[2 * k]), pt(mid, mids[k]), pt(top, ends[2 * k + 1])]));
            });
            // (A sketch's own frame on the plane: read from an empty one.)
            let probe = s.sketch(Reference::FeaturePlane(plane), noshape_sketch::Sketch::new());
            let r = s.ok();
            let f = r.context.sketch(probe).expect("sketch").frame;
            let uv = |w: DVec3| DVec2::new((w * 1e-3 - f.origin).dot(f.x), (w * 1e-3 - f.origin).dot(f.y));
            let (a, m, b) = (uv(a), uv(m), uv(b));
            // The circle through the three, and the arc from a to b counter-clockwise through m (else b to a).
            let d = 2.0 * (a.x * (m.y - b.y) + m.x * (b.y - a.y) + b.x * (a.y - m.y));
            let c = DVec2::new(
                (a.length_squared() * (m.y - b.y) + m.length_squared() * (b.y - a.y) + b.length_squared() * (a.y - m.y)) / d,
                (a.length_squared() * (b.x - m.x) + m.length_squared() * (a.x - b.x) + b.length_squared() * (m.x - a.x)) / d,
            );
            let ang = |p: DVec2| (p - c).y.atan2((p - c).x);
            let tau = std::f64::consts::TAU;
            let ccw = (ang(m) - ang(a)).rem_euclid(tau) < (ang(b) - ang(a)).rem_euclid(tau);
            let mut sk = noshape_sketch::Sketch::new();
            let e = if ccw { sk.add_arc(c, a, b) } else { sk.add_arc(c, b, a) }.0;
            let g = s.sketch(Reference::FeaturePlane(plane), sk);
            guides.push(pt(g, e));
        }
        let item = |id: &str, r: Reference| {
            let mut v = ParamValues::default();
            v.set(id, ParamValue::Query(vec![r]));
            v
        };
        let guide = |r: Reference, c: &str| {
            let mut v = item("guideEntities", r);
            v.set("guideDerivativeType", en(c));
            v
        };
        let gs = vec![guide(guides[0].clone(), g1), guide(guides[1].clone(), g2)];
        s.add("loft", |p| {
            p.set("bodyType", en("SURFACE"));
            p.set("wireProfilesArray", ParamValue::Array(vec![item("wireProfileEntities", pt(top, p1)), item("wireProfileEntities", pt(top, p2))]));
            p.set("addGuides", ParamValue::Bool(true));
            p.set("guidesArray", ParamValue::Array(gs));
            if let Some((c, m)) = start {
                p.set("startCondition", en(c));
                p.set("startMagnitude", expr(m));
            }
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        if st.status != FeatureStatus::Ok {
            return Err(st.message.clone().unwrap_or_default());
        }
        let faces: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Surface).flat_map(|b| b.shape.faces()).collect();
        let area = faces.iter().map(|f| f.area().unwrap()).sum::<f64>() * 1e6;
        // Where the lines x 20 / x 4, y 30 (parallel to Z) meet it.
        let z_at = |x: f64| faces.iter().find_map(|f| f.project_point(DVec3::new(mm(x), mm(30.0), mm(10.0))).ok().filter(|p| (p.point.truncate() - DVec2::new(mm(x), mm(30.0))).length() < 1e-6).map(|p| p.point.z / 1e-3));
        Ok((area, z_at(20.0).unwrap_or(f64::NAN), z_at(4.0).unwrap_or(f64::NAN)))
    };
    let (area, z20, z4) = run("DEFAULT", "DEFAULT", None).unwrap();
    // (Both are fitted surfaces: within 1.5e-5 of live's area.)
    assert!((area - 3269.1654).abs() < 0.05 && (z20 - 10.0).abs() < 1e-4 && (z4 - 10.0).abs() < 1e-4, "{area} mm², z {z20} / {z4}");
    let inconsistent = "Inconsistent boundary conditions will result in poor surface quality.";
    let conflict = "The selected end condition or guide constraint may be in conflict.";
    for (g1, g2, start, want) in [
        ("NORMAL_TO_GUIDE", "NORMAL_TO_GUIDE", None, inconsistent),
        ("TANGENT_TO_GUIDE", "DEFAULT", None, conflict),
        ("DEFAULT", "DEFAULT", Some(("NORMAL_TO_PROFILE", "1")), conflict),
        ("DEFAULT", "DEFAULT", Some(("NORMAL_TO_PROFILE", "2")), conflict),
    ] {
        assert_eq!(run(g1, g2, start).err().as_deref(), Some(want), "{g1} {g2} {start:?}");
    }
}

/// Live q-thin-wall-side-1119: a closed wall's Thickness 1 goes along its edge's direction × the path's from the wall: an
/// R 17 circle on Right (counter-clockwise about +X) swept 60 mm along -X from its centre is R 16-17 inside (6220.354
/// mm3), along +X R 17-18 outside (6597.345), and at the end of a path running -X onto it outside too.
#[test]
fn a_thin_sweeps_closed_wall_side_follows_its_direction_and_the_paths() {
    let run = |a: f64, b: f64| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let c = sk.add_circle(DVec2::ZERO, 0.017).0;
        let wall = s.sketch(Reference::Plane(DatumPlane::Right), sk);
        let mut sk = noshape_sketch::Sketch::new();
        let e = sk.add_line(DVec2::new(a, 0.0), DVec2::new(b, 0.0)).0;
        let path = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        s.add("sweep", |p| {
            p.set("bodyType", en("THIN"));
            p.set("wallShape", q(Reference::SketchEntity { sketch: wall, entity: c }));
            p.set("path", q(Reference::SketchEntity { sketch: path, entity: e }));
            p.set("thickness1", expr("1 mm"));
            p.set("thickness2", expr("0 mm"));
        });
        let r = s.ok();
        r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap()).sum::<f64>() * 1e9
    };
    for (a, b, live) in [(0.0, -0.06, 6220.354), (0.0, 0.06, 6597.345), (0.06, 0.0, 6597.345)] {
        let v = run(a, b);
        assert!((v - live).abs() < 0.01, "path {a} -> {b}: {v} vs live {live}");
    }
}

/// Live q-sweep-normals-1119: a surface swept from an open profile faces along the profile's direction × the path's
/// from it: a 10 mm line on Top swept 20 mm up (+Z) faces -Y running +X, +Y running -X.
#[test]
fn a_surface_swept_from_a_line_faces_along_its_direction_times_the_paths() {
    for (a, b, want) in [(0.0, 0.01, DVec3::NEG_Y), (0.01, 0.0, DVec3::Y)] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let e = sk.add_line(DVec2::new(a, 0.0), DVec2::new(b, 0.0)).0;
        let profile = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::ZERO, DVec2::new(0.0, 0.02)).0;
        let path = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        s.add("sweep", |p| {
            p.set("bodyType", en("SURFACE"));
            p.set("surfaceProfiles", q(Reference::SketchEntity { sketch: profile, entity: e }));
            p.set("path", q(Reference::SketchEntity { sketch: path, entity: l }));
        });
        let r = s.ok();
        let faces: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Surface).flat_map(|b| b.shape.faces()).collect();
        let [f] = faces.as_slice() else { panic!("one face: {}", faces.len()) };
        let pr = f.project_point(DVec3::new(0.005, 0.0, 0.01)).unwrap();
        let n = f.normal_at_uv(pr.u, pr.v).unwrap();
        assert!(n.dot(want) > 1.0 - 1e-9, "line {a} -> {b}: {n:?}");
    }
}

/// A surface swept from a closed profile faces out of its tube as live's (q-sweep-normals-1119: manualblend's Sweep 2,
/// its path against its sketch's normal; cpcurves' Main pipe along it): a Ø20 circle on Top swept 20 mm up or down.
#[test]
fn a_surface_swept_from_a_circle_faces_out_of_its_tube() {
    for up in [1.0, -1.0] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let c = sk.add_circle(DVec2::ZERO, 0.01).0;
        let profile = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.01, 0.02 * up)).0;
        let path = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        s.add("sweep", |p| {
            p.set("bodyType", en("SURFACE"));
            p.set("surfaceProfiles", q(Reference::SketchEntity { sketch: profile, entity: c }));
            p.set("path", q(Reference::SketchEntity { sketch: path, entity: l }));
        });
        let r = s.ok();
        let faces: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Surface).flat_map(|b| b.shape.faces()).collect();
        let at = DVec3::new(-0.01, 0.0, 0.01 * up);
        let f = faces.iter().find(|f| f.project_point(at).is_ok_and(|p| p.point.distance(at) < 1e-7)).expect("the tube's face there");
        let pr = f.project_point(at).unwrap();
        let n = f.normal_at_uv(pr.u, pr.v).unwrap();
        assert!(n.dot(DVec3::NEG_X) > 1.0 - 1e-9, "up {up}: {n:?}");
    }
}

/// Live "psb (10-24 c) thin sweep": a Ø20 circle (or a 20 mm line) on Top
/// swept Thin 50 up, Thickness 1 = 2: outward / on −y; Flip wall inward;
/// Mid plane both sides; Scale 2 keeps the wall 2 thick normal to the cone;
/// an oblique path trims the ends to z 0 / 50 (or leaves them square to the
/// path); an arc bends it; too thick fails with the trim / thicken text.
#[test]
fn thin_sweep_as_live() {
    enum Path {
        Up,
        Oblique,
        Arc,
    }
    let run = |wall: &str, path: Path, set: &dyn Fn(&mut ParamValues)| -> Result<(f64, noshape_kernel::BoundingBox), String> {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let line = if wall == "line" { Some(sk.add_line(DVec2::new(-0.01, 0.0), DVec2::new(0.01, 0.0)).0) } else { None };
        let circle = if wall == "line" { None } else { Some(sk.add_circle(DVec2::ZERO, 0.01)) };
        let wall_sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let wall_ref = match (line, circle, wall) {
            (Some(l), _, _) => Reference::SketchEntity { sketch: wall_sketch, entity: l },
            (_, _, "region") => s.region(wall_sketch),
            (_, Some(c), _) => Reference::SketchEntity { sketch: wall_sketch, entity: c.0 },
            _ => unreachable!(),
        };
        let mut sk = noshape_sketch::Sketch::new();
        let (plane, e) = match path {
            // Front: sketch x = X, y = Z; Right: sketch x = world Y, y = Z.
            Path::Up => (DatumPlane::Front, sk.add_line(DVec2::ZERO, DVec2::new(0.0, 0.05)).0),
            Path::Oblique => (DatumPlane::Right, sk.add_line(DVec2::ZERO, DVec2::new(0.02, 0.05)).0),
            Path::Arc => (DatumPlane::Front, sk.add_arc(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.04), DVec2::ZERO).0),
        };
        let path_sketch = s.sketch(Reference::Plane(plane), sk);
        s.add("sweep", |p| {
            p.set("bodyType", en("THIN"));
            p.set("wallShape", q(wall_ref));
            p.set("path", q(Reference::SketchEntity { sketch: path_sketch, entity: e }));
            p.set("thickness1", expr("2 mm"));
            p.set("thickness2", expr("0 mm"));
            set(p);
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        if st.status != FeatureStatus::Ok {
            return Err(st.message.clone().unwrap_or_default());
        }
        Ok((volume(&r, 0) * 1e9, r.context.bodies[0].shape.bounding_box(true).unwrap()))
    };
    let none = |_: &mut ParamValues| {};
    let near_v = |r: Result<(f64, noshape_kernel::BoundingBox), String>, want: f64, tol: f64| {
        let (v, bb) = r.unwrap();
        assert!((v - want).abs() < tol, "{v} vs live {want}");
        bb
    };
    let bb = near_v(run("circle", Path::Up, &none), 6911.5038, 1e-3);
    assert!((bb.max.x - 0.012).abs() < 1e-6, "outward: {bb:?}");
    near_v(run("circle", Path::Up, &|p| p.set("flipWall", ParamValue::Bool(true))), 5654.8668, 1e-3);
    near_v(
        run("circle", Path::Up, &|p| {
            p.set("midplane", ParamValue::Bool(true));
            p.set("thickness", expr("4 mm"));
        }),
        12566.3706,
        1e-3,
    );
    let bb = near_v(run("line", Path::Up, &none), 2000.0, 1e-3);
    assert!((bb.min.y + 0.002).abs() < 1e-6 && bb.max.y.abs() < 1e-6, "on −y: {bb:?}");
    near_v(run("region", Path::Up, &none), 6911.5038, 1e-3);
    near_v(
        run("circle", Path::Up, &|p| {
            p.set("hasScale", ParamValue::Bool(true));
            p.set("scaleFactor", expr("2"));
        }),
        10264.8766,
        1e-2,
    );
    // The exact solid is 7204.1553 (ring 144.0831 × 50; live's end faces
    // read 144.08306): live's volume carries its offset approximation.
    let bb = near_v(run("circle", Path::Oblique, &none), 7204.0248, 0.2);
    assert!(bb.min.z.abs() < 1e-6 && (bb.max.z - 0.05).abs() < 1e-6, "trimmed to z 0..50: {bb:?}");
    let bb = near_v(run("circle", Path::Oblique, &|p| p.set("trimEnds", ParamValue::Bool(false))), 7203.9915, 0.2);
    assert!(bb.min.z < -0.0007, "square to the path: {bb:?}");
    near_v(run("circle", Path::Arc, &none), 8685.2519, 1e-2);
    let thick = |p: &mut ParamValues| {
        p.set("thickness1", expr("15 mm"));
        p.set("flipWall", ParamValue::Bool(true));
    };
    assert_eq!(run("circle", Path::Up, &thick).unwrap_err(), "Failed to trim result body, try deselecting \"Trim ends\" option.");
    let thick_untrimmed = |p: &mut ParamValues| {
        thick(p);
        p.set("trimEnds", ParamValue::Bool(false));
    };
    assert_eq!(run("circle", Path::Up, &thick_untrimmed).unwrap_err(), "Failed to thicken swept body, check thickness.");
}

/// Live "psb (10-24 e) thin sides": an open wall's Thickness 1 lies on
/// d × D (d the line as drawn, D the feature's positive direction: the
/// sketch normal for Extrude whatever Opposite says, the turning direction
/// about the axis as drawn for Revolve).
#[test]
fn thin_sides_as_live() {
    let bbox = |s: &mut Studio| {
        let r = s.ok();
        r.context.bodies[0].shape.bounding_box(false).unwrap()
    };
    let extrude = |plane: DatumPlane, a: (f64, f64), b: (f64, f64), opposite: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(mm(a.0), mm(a.1)), DVec2::new(mm(b.0), mm(b.1))).0;
        let sid = s.sketch(Reference::Plane(plane), sk);
        s.add("extrude", move |p| {
            p.set("bodyType", en("THIN"));
            p.set("wallShape", q(Reference::SketchEntity { sketch: sid, entity: l }));
            p.set("depth", expr("50 mm"));
            p.set("thickness1", expr("2 mm"));
            p.set("thickness2", expr("0 mm"));
            p.set("oppositeDirection", ParamValue::Bool(opposite));
        });
        bbox(&mut s)
    };
    let span = |lo: f64, hi: f64, want: (f64, f64)| (lo - mm(want.0)).abs() < 1e-6 && (hi - mm(want.1)).abs() < 1e-6;
    let bb = extrude(DatumPlane::Top, (-10.0, 0.0), (10.0, 0.0), false);
    assert!(span(bb.min.y, bb.max.y, (-2.0, 0.0)), "E1 {bb:?}");
    let bb = extrude(DatumPlane::Top, (10.0, 0.0), (-10.0, 0.0), false);
    assert!(span(bb.min.y, bb.max.y, (0.0, 2.0)), "E2 {bb:?}");
    let bb = extrude(DatumPlane::Top, (-10.0, 0.0), (10.0, 0.0), true);
    assert!(span(bb.min.y, bb.max.y, (-2.0, 0.0)) && span(bb.min.z, bb.max.z, (-50.0, 0.0)), "E5 {bb:?}");
    let bb = extrude(DatumPlane::Front, (-10.0, 0.0), (10.0, 0.0), false);
    assert!(span(bb.min.z, bb.max.z, (-2.0, 0.0)), "E6 {bb:?}");
    // Revolve on Front (sketch x = X, y = Z) about a sketch line along Z.
    let revolve = |a: (f64, f64), b: (f64, f64), axis_up: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(DVec2::new(mm(a.0), mm(a.1)), DVec2::new(mm(b.0), mm(b.1))).0;
        let (p, q2) = if axis_up { (DVec2::ZERO, DVec2::new(0.0, mm(30.0))) } else { (DVec2::new(0.0, mm(30.0)), DVec2::ZERO) };
        let ax = sk.add_line(p, q2).0;
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        s.add("revolve", move |p| {
            p.set("bodyType", en("THIN"));
            p.set("wallShape", q(Reference::SketchEntity { sketch: sid, entity: l }));
            p.set("axis", q(Reference::SketchEntity { sketch: sid, entity: ax }));
            p.set("thickness1", expr("2 mm"));
            p.set("thickness2", expr("0 mm"));
        });
        bbox(&mut s)
    };
    let bb = revolve((10.0, 0.0), (20.0, 0.0), true);
    assert!(span(bb.min.z, bb.max.z, (0.0, 2.0)), "R1 {bb:?}");
    let bb = revolve((10.0, 0.0), (20.0, 0.0), false);
    assert!(span(bb.min.z, bb.max.z, (-2.0, 0.0)), "R3 {bb:?}");
    let bb = revolve((-10.0, 0.0), (-20.0, 0.0), true);
    assert!(span(bb.min.z, bb.max.z, (0.0, 2.0)), "R5 {bb:?}");
}

/// Live "psb (10-24 g) body draft": block 40×20×10, pull +Z, parting Top,
/// 5°: the top stays, the bottom grows by 10·tan 5° (8535.1377); Plane
/// corners bevel them (8530.0348); Symmetric about z 5 (8265.0174); only
/// the front face (8174.9773); the top edges held (= Parts); a Ø20 cylinder
/// becomes a cone (3424.4619); and the error texts.
#[test]
fn body_draft_as_live() {
    let run = |cylinder: bool, set: &dyn Fn(&mut ParamValues, &RegenResult, FeatureId, FeatureId)| -> Result<(f64, usize), (String, Vec<String>)> {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        if cylinder {
            sk.add_circle(DVec2::ZERO, mm(10.0));
        } else {
            polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
        }
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        let ext = s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let z5 = top_plane_at(&mut s, 5.0);
        let r = s.ok();
        s.add("bodyDraft", |p| {
            p.set("pullDirection", q(Reference::Plane(DatumPlane::Top)));
            p.set("partingObject", q(Reference::Plane(DatumPlane::Top)));
            p.set("angle", expr("5 deg"));
            p.set("bodies", q(Reference::Body(r.context.bodies[0].id.clone())));
            set(p, &r, ext, z5);
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        if st.status != FeatureStatus::Ok {
            return Err((st.message.clone().unwrap_or_default(), st.faulty.clone()));
        }
        Ok((volume(&r, 0) * 1e9, r.context.bodies[0].shape.faces().len()))
    };
    let ok = |r: Result<(f64, usize), (String, Vec<String>)>, v: f64, faces: usize| {
        let (got, n) = r.unwrap();
        assert!((got - v).abs() < 1e-3 && n == faces, "{got} ({n} faces) vs live {v} ({faces})");
    };
    let none = |_: &mut ParamValues, _: &RegenResult, _: FeatureId, _: FeatureId| {};
    ok(run(false, &none), 8535.137669482949, 6);
    ok(run(false, &|p, _, _, _| p.set("cornerType", en("PLANE"))), 8530.034825319246, 10);
    ok(
        run(false, &|p, _, _, z5| {
            p.set("bothSides", ParamValue::Bool(true));
            p.set("partingObject", q(Reference::FeaturePlane(z5)));
        }),
        8265.017412659625,
        10,
    );
    ok(
        run(false, &|p, r, _, _| {
            p.set("selectionType", en("FACES"));
            p.set("faces", q(face_at(r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0)))));
        }),
        8174.977327051848,
        6,
    );
    ok(
        run(false, &|p, r, _, _| {
            p.set("selectionType", en("EDGES"));
            let top = [(20.0, 0.0), (20.0, 20.0), (0.0, 10.0), (40.0, 10.0)].iter().map(|(x, y)| edge_near(r, 0, DVec3::new(mm(*x), mm(*y), mm(10.0)))).collect();
            p.set("topEdges", ParamValue::Query(top));
        }),
        8535.137669482949,
        6,
    );
    ok(run(true, &none), 3424.4619250637747, 3);
    // Live request 1664 (c): parted at the top face with the pull up, nothing
    // lies on the pull side: an info, the part as it was; flipped, drafted.
    let top_face = |p: &mut ParamValues, r: &RegenResult| p.set("partingObject", q(face_at(r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0)))));
    assert_eq!(run(false, &|p, r, _, _| top_face(p, r)).unwrap_err().0, "The draft has no effect for the given angle.");
    ok(
        run(false, &|p, r, _, _| {
            top_face(p, r);
            p.set("flipPullDirection", ParamValue::Bool(true));
        }),
        8535.137669482947,
        6,
    );
    // Live bd77-edges-hold: an edge held at the parting has nothing to turn, either way the pull goes.
    for flip in [false, true] {
        let held = run(false, &|p, r, _, _| {
            top_face(p, r);
            p.set("selectionType", en("EDGES"));
            p.set("topEdges", q(edge_near(r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)))));
            p.set("flipPullDirection", ParamValue::Bool(flip));
        });
        assert_eq!(held.unwrap_err().0, "The draft has no effect for the given angle.", "flip {flip}");
    }
    // Live 1672: parted at Plane z5, not symmetric: only the half on the pull
    // side is drafted, a ledge at z5 (8132.508706 mm³, 11 faces), either way.
    for flip in [false, true] {
        ok(
            run(false, &|p, _, _, z5| {
                p.set("partingObject", q(Reference::FeaturePlane(z5)));
                p.set("flipPullDirection", ParamValue::Bool(flip));
            }),
            8132.508706,
            11,
        );
    }
    let fails = |r: Result<(f64, usize), (String, Vec<String>)>, text: &str, field: &str| {
        let (msg, faulty) = r.unwrap_err();
        assert_eq!((msg.as_str(), faulty), (text, vec![field.to_string()]));
    };
    fails(run(false, &|p, _, _, _| p.set("bodies", ParamValue::Query(vec![]))), "Select parts to draft.", "bodies");
    fails(run(false, &|p, _, _, _| p.set("pullDirection", ParamValue::Query(vec![]))), "Body draft pull direction is invalid.", "pullDirection");
    fails(run(false, &|p, _, _, _| p.set("draftOnSelf", ParamValue::Bool(true))), "Selected parts could not be drafted.", "bodies");
    ok(
        run(false, &|p, r, _, _| {
            p.set("selectionType", en("FACES"));
            p.set("faces", q(face_at(r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0)))));
            p.set("draftOnSelf", ParamValue::Bool(true));
        }),
        8000.0,
        6,
    );
    fails(
        run(false, &|p, r, _, _| {
            p.set("selectionType", en("EDGES"));
            p.set("topEdges", q(edge_near(r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)))));
            p.set("partingObject", ParamValue::Query(vec![]));
        }),
        "Parting entity is invalid.",
        "partingObject",
    );
}

/// A face OCCT can't delete (a block's top: its sides never meet above it) beside one it can (a blind hole from below):
/// the feature fails, as live's "Could not delete selected faces.", never a part with the top left as if deleted
/// (c2-impeller-loft's Delete face 2: OCCT out of its work bound on one face, the other deleted, reported Ok).
#[test]
fn delete_face_fails_when_a_face_stays() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.02, 0.01), 0.004);
    let hsk = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(hsk);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("5 mm"));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    let hole = vec![face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(2.5))), face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(5.0)))];
    // The hole alone deletes.
    let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
    let faces = hole.clone();
    t.add("deleteFace", move |p| p.set("deleteFaces", ParamValue::Query(faces)));
    let v = volume(&t.ok(), 0) * 1e9;
    assert!((v - 8000.0).abs() < 1e-3, "{v}");
    // With the top: an error.
    let mut faces = hole;
    faces.push(face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0))));
    s.add("deleteFace", move |p| p.set("deleteFaces", ParamValue::Query(faces)));
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Could not delete selected faces.".to_string()));
}

/// Live L11 ("psb L10-11 delete face"): block 40×20×10 with an R3 fillet on
/// the top front edge, a Ø8×5 boss with an R1 fillet at its base. Deleting
/// the boss (side + top) with Heal removes its base fillet too (7922.7433 =
/// the filleted block), also on an imported copy (fillets are recognised
/// from the geometry); without Delete fillet faces it can't heal.
#[test]
fn delete_face_removes_fillets_by_geometry_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let front_top = edge_near(&r, 0, DVec3::new(mm(20.0), 0.0, mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", q(front_top));
        p.set("radius", expr("3 mm"));
    });
    let z10 = top_plane_at(&mut s, 10.0);
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.02, 0.01), 0.004);
    let bsk = s.sketch(Reference::FeaturePlane(z10), sk);
    let region = s.region(bsk);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("5 mm"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    let base = edge_near(&r, 0, DVec3::new(mm(24.0), mm(10.0), mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", q(base));
        p.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let boss = |r: &RegenResult| vec![face_at(r, 0, DVec3::new(mm(20.0), mm(10.0), mm(13.0))), face_at(r, 0, DVec3::new(mm(20.0), mm(10.0), mm(15.0)))];
    let filleted_block = 8000.0 - 40.0 * (9.0 - 9.0 * PI / 4.0);
    // Ours.
    for include in [true, false] {
        let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
        let faces = boss(&r);
        t.add("deleteFace", move |p| {
            p.set("deleteFaces", ParamValue::Query(faces));
            p.set("includeFillet", ParamValue::Bool(include));
        });
        if include {
            let v = volume(&t.ok(), 0) * 1e9;
            assert!((v - filleted_block).abs() < 1e-3, "{v} vs {filleted_block}");
        } else {
            assert_eq!(t.last_status(), (FeatureStatus::Error, "Could not delete selected faces.".to_string()));
        }
    }
    // An imported copy: no fillet history.
    let brep = String::from_utf8(r.context.bodies[0].shape.to_brep_bytes().unwrap()).unwrap();
    let mut t = Studio::new();
    t.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let ri = t.ok();
    let faces = boss(&ri);
    t.add("deleteFace", move |p| p.set("deleteFaces", ParamValue::Query(faces)));
    let v = volume(&t.ok(), 0) * 1e9;
    assert!((v - filleted_block).abs() < 1e-3, "imported: {v} vs {filleted_block}");
}

/// A pipe's straight piece deleted with its fillets (c2-surf-workshop-britatap's Delete face 2): the bend tangent to it
/// meets it across the pipe, not along a rail, so it's no fillet and stays (live deletes the one face).
#[test]
fn delete_face_keeps_a_pipe_bend_tangent_across_it() {
    use noshape_kernel as k;
    let m = |x: f64, y: f64, z: f64| DVec3::new(mm(x), mm(y), mm(z));
    let disk = |c: DVec3, axis: DVec3| k::make_face_from_wire(&k::make_wire(&[k::make_circle(c, axis, mm(5.0)).unwrap()]).unwrap(), true).unwrap();
    let a = k::extrude(&disk(m(0.0, 0.0, 0.0), DVec3::Z), m(0.0, 0.0, 20.0)).unwrap().shape;
    let bend = k::revolve(&disk(m(0.0, 0.0, 20.0), DVec3::Z), m(15.0, 0.0, 20.0), DVec3::Y, PI / 2.0).unwrap().shape;
    let b = k::extrude(&disk(m(15.0, 0.0, 35.0), DVec3::X), m(20.0, 0.0, 0.0)).unwrap().shape;
    let tube = k::fuse(&k::fuse(&a, &bend).unwrap().shape, &b).unwrap().shape;
    assert_eq!(tube.faces().len(), 5);
    let brep = String::from_utf8(tube.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let straight = face_at(&r, 0, m(0.0, 0.0, 10.0));
    s.add("deleteFace", move |p| {
        p.set("deleteFaces", ParamValue::Query(vec![straight]));
        p.set("healType", en("VOID"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies[0].shape.faces().len(), 4);
}

/// Split keeps one side of a sheet cut by a curved sheet whose ends it reaches round (c2-surf-workshop-britatap's Split
/// 3: Keep front, the head kept but for its notch, as live): a U-shaped plane cut by a half cylinder, the far corner of
/// its outer piece behind the cylinder between its ends. That corner put both pieces behind, the sheet gone.
#[test]
fn split_keeps_the_front_of_a_sheet_reaching_round_the_tool() {
    use noshape_kernel as k;
    let m = |x: f64, y: f64, z: f64| DVec3::new(mm(x), mm(y), mm(z));
    let corners = [(5.0, -30.0), (60.0, -30.0), (60.0, 30.0), (-90.0, 30.0), (-90.0, 0.0), (-80.0, 0.0), (-80.0, 22.0), (5.0, 22.0)];
    let edges: Vec<_> = (0..corners.len()).map(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
        k::make_line(m(a.0, a.1, 0.0), m(b.0, b.1, 0.0)).unwrap()
    }).collect();
    let sheet = k::make_face_from_wire(&k::make_wire(&edges).unwrap(), true).unwrap();
    let arc = k::make_arc(m(0.0, 0.0, -10.0), DVec3::Z, DVec3::X, mm(20.0), -PI / 2.0, PI / 2.0).unwrap();
    let tool = k::extrude(&arc, m(0.0, 0.0, 20.0)).unwrap().shape;
    let mut s = Studio::new();
    for shape in [sheet, tool] {
        let brep = String::from_utf8(shape.to_brep_bytes().unwrap()).unwrap();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    }
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let (target, tool) = (r.context.bodies[0].id.clone(), r.context.bodies[1].id.clone());
    let outward = r.context.bodies[1].shape.faces()[0].normal_at_point(m(20.0, 0.0, 0.0)).unwrap().x > 0.0;
    s.add("splitPart", move |p| {
        p.set("targets", ParamValue::Query(vec![Reference::Body(target)]));
        p.set("tool", ParamValue::Query(vec![Reference::Body(tool)]));
        p.set("keepBothSides", ParamValue::Bool(false));
        p.set("keepFront", ParamValue::Bool(true));
        p.set("keepTools", ParamValue::Bool(false));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1, "one piece of the sheet");
    // The cap the half cylinder cuts off: a 20 mm circle's segment 5 mm from its centre; the rest of 4280 mm².
    let cap = 400.0 * 0.25f64.acos() - 5.0 * 375f64.sqrt();
    let area = r.context.bodies[0].shape.area().unwrap() * 1e6;
    let want = if outward { 4280.0 - cap } else { cap };
    assert!((area - want).abs() < 1e-3, "{area} mm², want {want}");
}

/// Live L27: Tangency on a row of sketch curves builds the fill anyway, as
/// a WARNING "Could not meet tangency constraints at highlighted points.".
#[test]
fn fill_tangency_on_curves_is_a_warning() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let ids = polyline(&mut sk, &[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let mut row = ParamValues::default();
    row.set("entities", ParamValue::Query(ids.iter().map(|&e| Reference::SketchEntity { sketch: sid, entity: e }).collect()));
    row.set("continuity", en("G1"));
    s.add("fill", move |p| p.set("edges", ParamValue::Array(vec![row])));
    let r = s.regen();
    let st = r.display.features.last().unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Warning, Some("Could not meet tangency constraints at highlighted points.")));
    assert_eq!(r.context.bodies.len(), 1);
}

/// Live 1762: a Fill of a planar loop held at position is a plane (a 60 × 40 rectangle 2400 mm², a D of two lines
/// and an arc 1879.5595 mm²), not a plate B-spline.
#[test]
fn fill_of_a_planar_loop_is_a_plane() {
    let rect = |sk: &mut noshape_sketch::Sketch| polyline(sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let d = |sk: &mut noshape_sketch::Sketch| {
        let p: Vec<_> = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0), (25.0, 20.0)].iter().map(|&(x, y)| sk.add_point(DVec2::new(mm(x), mm(y)))).collect();
        vec![
            sk.add_line_between(p[0], p[1]).unwrap().0,
            sk.add_arc_between(p[4], p[1], p[2]).unwrap().0,
            sk.add_line_between(p[2], p[3]).unwrap().0,
            sk.add_line_between(p[3], p[0]).unwrap().0,
        ]
    };
    for (draw, live) in [(&rect as &dyn Fn(&mut noshape_sketch::Sketch) -> Vec<u32>, 2400.0), (&d, 1879.5595)] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let ids = draw(&mut sk);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let mut row = ParamValues::default();
        row.set("entities", entities(sid, &ids));
        s.add("fill", move |p| p.set("edges", ParamValue::Array(vec![row])));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let faces = b.shape.faces();
        assert_eq!(faces.len(), 1);
        assert!(matches!(faces[0].face_surface(), Ok(noshape_kernel::Surface::Plane(_))), "{:?}", faces[0].face_surface());
        let area = b.shape.area().unwrap() * 1e6;
        assert!((area - live).abs() < 1e-3, "{area} mm², live {live}");
    }
}

/// Live 1762 FP3: a Fill of the top loop of a block whose top is a cylinder (a Front profile with an arc rising 5 mm
/// through (0, 20), (30, 25), (60, 20), extruded 40) is that cylinder, 2444.2004 mm².
#[test]
fn fill_of_a_loop_on_a_cylinder_is_the_cylinder() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (0.0, 20.0)].iter().map(|&(x, y)| sk.add_point(DVec2::new(mm(x), mm(y)))).collect();
    sk.add_line_between(p[0], p[1]).unwrap();
    sk.add_line_between(p[1], p[2]).unwrap();
    // The arc's centre: (30, 25 - 92.5).
    let c = sk.add_point(DVec2::new(mm(30.0), mm(25.0 - 92.5)));
    sk.add_arc_between(c, p[2], p[3]).unwrap();
    sk.add_line_between(p[3], p[0]).unwrap();
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("40 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let top: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.endpoints().is_ok_and(|(a, z)| a.z > mm(19.99) && z.z > mm(19.99))).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect();
    assert_eq!(top.len(), 4);
    let mut row = ParamValues::default();
    row.set("entities", ParamValue::Query(top));
    s.add("fill", move |p| p.set("edges", ParamValue::Array(vec![row])));
    let r = s.ok();
    let sheet = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Surface).expect("a fill sheet");
    let faces = sheet.shape.faces();
    assert!(matches!(faces[0].face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. })), "{:?}", faces[0].face_surface());
    let area = sheet.shape.area().unwrap() * 1e6;
    assert!((area - 2444.2004).abs() < 1e-3, "{area} mm²");
}

/// Live L38 ("psb L37-39 mate connector"): on a block's top face, reorient
/// "+Y" turns X to −Y; a move goes along the reoriented/flipped frame; the
/// rotation comes last and doesn't change the move. L37: no owner fails.
#[test]
fn mate_connector_frame_order_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    let block = s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let top = face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0)));
    let owner = Reference::Body(noshape_model::reference::BodyId { feature: block, index: 0 });
    let run = |set: &dyn Fn(&mut ParamValues)| -> (DVec3, DVec3, DVec3) {
        let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
        let (top, owner) = (top.clone(), owner.clone());
        t.add("mateConnector", move |p| {
            p.set("originQuery", q(top));
            p.set("ownerPart", q(owner));
            set(p);
        });
        let c = t.ok().context.connectors[0].clone();
        (c.origin * 1e3, c.x, c.z)
    };
    let close = |a: DVec3, b: DVec3| (a - b).length() < 1e-6;
    let (o, x, _) = run(&|p| p.set("secondaryAxisType", en("PLUS_Y")));
    assert!(close(o, DVec3::new(20.0, 10.0, 10.0)) && close(x, DVec3::new(0.0, -1.0, 0.0)), "{o} {x}");
    let (o, x, _) = run(&|p| {
        p.set("secondaryAxisType", en("PLUS_Y"));
        p.set("transform", ParamValue::Bool(true));
        p.set("translationX", expr("10 mm"));
        p.set("rotation", expr("90 deg"));
    });
    assert!(close(o, DVec3::new(20.0, 0.0, 10.0)) && close(x, DVec3::new(1.0, 0.0, 0.0)), "{o} {x}");
    let (o, _, z) = run(&|p| {
        p.set("flipPrimary", ParamValue::Bool(true));
        p.set("transform", ParamValue::Bool(true));
        p.set("translationZ", expr("10 mm"));
    });
    assert!(close(o, DVec3::new(20.0, 10.0, 0.0)) && close(z, DVec3::new(0.0, 0.0, -1.0)), "{o} {z}");
    // No owner and nothing to own it (live L37: an empty studio).
    let mut e = Studio::new();
    e.add("mateConnector", |p| p.set("originQuery", q(Reference::Origin)));
    assert_eq!(e.last_status(), (FeatureStatus::Error, "Cannot determine owner of mate connector.".to_string()));
    // Owned by a sketch (its point picked as the owner, as asm-keyboard-pattern's 7f71cc): the sketch's body owns it.
    let mut k = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pt = sk.add_point(DVec2::new(mm(5.0), mm(3.0)));
    let sid = k.sketch(Reference::Plane(DatumPlane::Top), sk);
    let at = Reference::SketchEntity { sketch: sid, entity: pt.0 };
    k.add("mateConnector", move |p| {
        p.set("originQuery", q(at.clone()));
        p.set("ownerPart", q(at));
    });
    let r = k.ok();
    assert_eq!(r.context.connector_owners.iter().map(|(_, b)| b.clone()).collect::<Vec<_>>(), [noshape_model::reference::sketch_body_id(sid)]);
}

/// Live (qa5 "sm loft", SML1): Sheet metal loft, Add, from a 60 × 40 × 2
/// plate's top edge at y = 40 (radius 2) to a line (0,70)–(60,70) on a plane
/// 30 mm up: one body of 9805.52442264952 mm³, 14 faces; the plate trimmed
/// to y = 39.2116736 by a 43.0248° bend; the line on the wall's outer face.
#[test]
fn sheet_metal_loft_add_bends_onto_the_plate() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("sheetMetalStart", move |p| {
        p.set("process", en("THICKEN"));
        p.set("regions", q(region));
        set_model(p, "2 mm", "2 mm");
    });
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("30 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let line = polyline(&mut sk, &[(0.0, 70.0), (60.0, 70.0)], false);
    let s2 = s.sketch(Reference::FeaturePlane(pl), sk);
    let r = s.ok();
    let body = &r.context.bodies[0];
    let ei = body.shape.edges().iter().position(|e| e.endpoints().is_ok_and(|(a, b)| ((a + b) * 0.5 - DVec3::new(mm(30.0), mm(40.0), mm(2.0))).length() < 1e-9)).unwrap();
    let edge = Reference::Edge((*body.edges[ei]).clone());
    let part = Reference::Body(body.id.clone());
    s.add("sheetMetalLoft", move |p| {
        p.set("surfaceOperationType", en("ADD"));
        p.set("profile1", q(edge));
        p.set("profile2", entities(s2, &line));
        p.set("booleanScope", q(part));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1, "{:?}", r.context.bodies.iter().map(|b| (b.kind, b.shape.volume().unwrap_or(0.0) * 1e9, b.faces.len())).collect::<Vec<_>>());
    let b = &r.context.bodies[0];
    assert!(near(volume(&r, 0), 9805.52442264952e-9, 1e-15), "volume {}", volume(&r, 0) * 1e9);
    assert_eq!(b.faces.len(), 14);
    let data = r.context.sheet_metal.get(&b.id).unwrap();
    assert_eq!((data.walls.len(), data.bends.len()), (2, 1));
}

/// Face blends on an L bracket (a 40 × 5 base and a wall leaning at `angle`
/// to it, 30 deep) as live (psb 10-26 b): volumes, the blend face's type
/// and where it touches each side (x, z in mm).
#[test]
fn face_blend_variants_as_live() {
    use noshape_kernel::Surface;
    let s3 = 3f64.sqrt();
    // (case, angle, params, live volume mm³, blend face: 'c' cylinder, 'p' plane, 's' spline, live touch points)
    type Case = (&'static str, u32, &'static [(&'static str, &'static str)], f64, char, [(f64, f64); 2]);
    let cases: &[Case] = &[
        ("FB1", 90, &[("asymmetric", "true"), ("secondRadius", "6 mm")], 9904.440680582753, 's', [(11.0, 5.0), (5.0, 9.0)]),
        ("FB1s", 90, &[("asymmetric", "true"), ("secondRadius", "6 mm"), ("switchAsymmetric", "true")], 9904.275085834035, 's', [(9.0, 5.0), (5.0, 11.0)]),
        ("FB2a", 90, &[("crossSectionShape", "CONIC"), ("rho", "0.5")], 9830.006692532796, 's', [(9.0, 5.0), (5.0, 9.0)]),
        ("FB2b", 90, &[("crossSectionShape", "CONIC"), ("rho", "0.8")], 9768.217268772429, 's', [(9.0, 5.0), (5.0, 9.0)]),
        ("FB3", 90, &[("crossSectionShape", "CURVATURE"), ("magnitude", "0.5")], 9828.421602052736, 's', [(9.0, 5.0), (5.0, 9.0)]),
        ("FB3b", 90, &[("crossSectionShape", "CURVATURE"), ("magnitude", "0.2")], 9917.298277252374, 's', [(9.0, 5.0), (5.0, 9.0)]),
        ("FB4", 90, &[("blendControlType", "WIDTH"), ("width", "6 mm")], 9865.884991765379, 'c', [(9.2426407, 5.0), (5.0, 9.2426407)]),
        ("FB4r", 90, &[("blendControlType", "WIDTH"), ("width", "6 mm"), ("asymmetric", "true"), ("widthRatio", "1.5")], 9856.776031419187, 's', [(8.3282012, 5.0), (5.0, 9.9923018)]),
        ("FB5", 90, &[("crossSectionShape", "CHAMFER")], 9990.0, 'p', [(9.0, 5.0), (5.0, 9.0)]),
        ("A135_G1", 135, &[], 8260.326950723696, 'c', [(6.6568542, 5.0), (3.8284271, 6.1715729)]),
        ("A135_G4", 135, &[("crossSectionShape", "CURVATURE"), ("magnitude", "0.5")], 8259.549952527617, 's', [(6.6568542, 5.0), (3.8284271, 6.1715729)]),
        ("A135_G5", 135, &[("crossSectionShape", "CONIC"), ("rho", "0.8")], 8252.217828529532, 's', [(6.6568542, 5.0), (3.8284271, 6.1715729)]),
        ("A135_G6", 135, &[("crossSectionShape", "CHAMFER")], 8279.116882454315, 'p', [(6.6568542, 5.0), (3.8284271, 6.1715729)]),
        ("A135_G7", 135, &[("blendControlType", "WIDTH"), ("width", "6 mm")], 8289.66571712116, 'c', [(8.2471766, 5.0), (2.7038994, 7.2961006)]),
        ("A60_G1", 60, &[], 8926.805774412007, 'c', [(11.9282032, 5.0), (8.4641016, 11.0)]),
        ("A60_G2", 60, &[("asymmetric", "true"), ("secondRadius", "6 mm")], 9109.366306219343, 's', [(14.2376043, 5.0), (9.0414519, 12.0)]),
        ("A60_G2s", 60, &[("asymmetric", "true"), ("secondRadius", "6 mm"), ("switchAsymmetric", "true")], 9109.356781369284, 's', [(13.0829038, 5.0), (9.6188022, 13.0)]),
        ("A60_G3", 60, &[("blendControlType", "WIDTH"), ("width", "6 mm"), ("asymmetric", "true"), ("widthRatio", "1.5")], 8840.266392326057, 's', [(10.5630359, 5.0), (8.1788777, 10.5059776)]),
        ("A60_G4", 60, &[("crossSectionShape", "CURVATURE"), ("magnitude", "0.5")], 8801.814807214252, 's', [(11.9282032, 5.0), (8.4641016, 11.0)]),
        ("A60_G5", 60, &[("crossSectionShape", "CONIC"), ("rho", "0.8")], 8645.079765214492, 's', [(11.9282032, 5.0), (8.4641016, 11.0)]),
        ("A60_G6", 60, &[("crossSectionShape", "CHAMFER")], 9221.614502078108, 'p', [(11.9282032, 5.0), (8.4641016, 11.0)]),
        ("A60_G7", 60, &[("blendControlType", "WIDTH"), ("width", "6 mm")], 8844.623383647333, 'c', [(11.0, 5.0), (8.0, 10.1961524)]),
    ];
    let bracket = |angle: u32| -> (Studio, (f64, f64)) {
        let (poly, wall): (Vec<(f64, f64)>, (f64, f64)) = match angle {
            90 => (vec![(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (5.0, 5.0), (5.0, 30.0), (0.0, 30.0)], (5.0, 17.5)),
            135 => (vec![(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (5.0, 5.0), (-10.0, 20.0), (-15.0, 20.0), (0.0, 5.0)], (-2.5, 12.5)),
            _ => (vec![(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (5.0, 5.0), (15.0, 5.0 + 10.0 * s3), (10.0, 5.0 + 10.0 * s3), (0.0, 5.0)], (10.0, 5.0 + 5.0 * s3)),
        };
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &poly, true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("30 mm"));
        });
        (s, wall)
    };
    // The planar face whose centroid is at (x, z) mm.
    let face_xz = |r: &RegenResult, x: f64, z: f64| -> Reference {
        let b = &r.context.bodies[0];
        let i = b.shape.faces().iter().position(|f| f.is_planar() && {
            let c = f.centroid().unwrap();
            (c.x - mm(x)).abs() < 1e-9 && (c.z - mm(z)).abs() < 1e-9
        });
        Reference::Face((*b.faces[i.unwrap_or_else(|| panic!("no face at x {x} z {z}"))]).clone())
    };
    let blend = |s: &mut Studio, wall: (f64, f64), ps: &[(&'static str, &'static str)]| {
        let r = s.ok();
        let (side1, side2) = (face_xz(&r, 22.5, 5.0), face_xz(&r, wall.0, wall.1));
        let ps = ps.to_vec();
        s.add("faceBlend", move |p| {
            p.set("side1", q(side1));
            p.set("side2", q(side2));
            p.set("radius", expr("4 mm"));
            for (k, v) in ps {
                match v {
                    "true" | "false" => p.set(k, ParamValue::Bool(v == "true")),
                    _ if v.chars().next().is_some_and(|c| c.is_ascii_uppercase()) => p.set(k, en(v)),
                    _ => p.set(k, expr(v)),
                }
            }
        });
    };
    for &(case, angle, ps, live, kind, touch) in cases {
        let (mut s, wall) = bracket(angle);
        eprintln!("DBG case {case}");
        blend(&mut s, wall, ps);
        let r = s.ok();
        let b = &r.context.bodies[0];
        let v = volume(&r, 0) * 1e9;
        // Live's mass properties of spline faces are approximate (FB1 and its
        // mirror FB1s differ by 0.17 mm³); planes and cylinders agree exactly.
        let tol = if kind == 's' { 0.25 } else { 1e-6 };
        assert!(near(v, live, tol), "{case}: volume {v} vs live {live}");
        let faces = b.shape.faces();
        assert_eq!(faces.len(), if angle == 90 { 9 } else { 10 }, "{case}: faces");
        let curved: Vec<Surface> = faces.iter().filter(|f| !f.is_planar()).map(|f| f.face_surface().unwrap()).collect();
        match kind {
            'p' => assert!(curved.is_empty(), "{case}: {curved:?}"),
            'c' => assert!(curved.len() == 1 && matches!(curved[0], Surface::Cylinder { .. }), "{case}: {curved:?}"),
            _ => assert!(curved.len() == 1 && !matches!(curved[0], Surface::Cylinder { .. }), "{case}: {curved:?}"),
        }
        for (x, z) in touch {
            let hit = b.shape.vertices().iter().any(|v| {
                let p = v.vertex_point().unwrap();
                (p.x - mm(x)).abs() < 1e-9 && (p.z - mm(z)).abs() < 1e-9
            });
            assert!(hit, "{case}: no vertex at x {x} z {z}");
        }
    }
    // Live: asymmetric at 135° puts a touch point behind the corner.
    for ps in [&[("asymmetric", "true"), ("secondRadius", "6 mm")][..], &[("blendControlType", "WIDTH"), ("width", "6 mm"), ("asymmetric", "true"), ("widthRatio", "1.5")][..]] {
        let (mut s, wall) = bracket(135);
        blend(&mut s, wall, ps);
        assert_eq!(s.last_status(), (FeatureStatus::Error, "Provided dimension is too small.".to_string()));
    }
    // Live FB6: sides on different parts.
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (0.0, 5.0)], true);
    polyline(&mut sk, &[(20.0, 10.0), (25.0, 10.0), (25.0, 30.0), (20.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let r = s.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
    s.add("extrude", move |p| {
        p.set("entities", ParamValue::Query(regions));
        p.set("depth", expr("30 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let at = |bi: usize, x: f64, z: f64| {
        let b = &r.context.bodies[bi];
        let i = b.shape.faces().iter().position(|f| {
            let c = f.centroid().unwrap();
            (c.x - mm(x)).abs() < 1e-9 && (c.z - mm(z)).abs() < 1e-9
        });
        i.map(|i| Reference::Face((*b.faces[i]).clone()))
    };
    let side1 = at(0, 20.0, 5.0).or_else(|| at(1, 20.0, 5.0)).unwrap();
    let side2 = at(0, 20.0, 20.0).or_else(|| at(1, 20.0, 20.0)).unwrap();
    s.add("faceBlend", move |p| {
        p.set("side1", q(side1));
        p.set("side2", q(side2));
        p.set("radius", expr("6 mm"));
    });
    assert_eq!(s.last_status(), (FeatureStatus::Error, "Cannot attach blended face. Select \"Detach\" to create a separate surface.".to_string()));
    // Both sides marked (live rv565-restore-block s77).
    assert_eq!(s.regen().display.features.last().unwrap().faulty, vec!["side1".to_string(), "side2".to_string()]);
}

/// Face blend sides on two solid parts that overlap: the parts are joined, then blended (c2-surfaces-lofts-projected's
/// Face blend 1 on Thicken 1's two slabs: live 1 part); parts apart can't attach (FB6 above).
#[test]
fn a_face_blend_across_overlapping_parts_joins_them() {
    let mut s = Studio::new();
    let box_part = |s: &mut Studio, pts: &[(f64, f64)]| {
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, pts, true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        let r = s.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
        s.add("extrude", move |p| {
            p.set("entities", ParamValue::Query(regions));
            p.set("operationType", ParamValue::Enum("NEW".into()));
            p.set("depth", expr("30 mm"));
        });
    };
    box_part(&mut s, &[(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (0.0, 5.0)]);
    box_part(&mut s, &[(20.0, 0.0), (25.0, 0.0), (25.0, 30.0), (20.0, 30.0)]);
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 2);
    let at = |x: f64, z: f64| {
        r.context.bodies.iter().find_map(|b| {
            let i = b.shape.faces().iter().position(|f| {
                let c = f.centroid().unwrap();
                (c.x - mm(x)).abs() < 1e-9 && (c.z - mm(z)).abs() < 1e-9
            })?;
            Some(Reference::Face((*b.faces[i]).clone()))
        })
    };
    let (side1, side2) = (at(20.0, 5.0).unwrap(), at(20.0, 15.0).unwrap());
    s.add("faceBlend", move |p| {
        p.set("side1", q(side1));
        p.set("side2", q(side2));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    // The union (6000 + 4500 - 750 mm³) and one 2 mm round's corner along the 30 mm edge.
    let expected = 9750.0 + (4.0 - std::f64::consts::PI) * 30.0;
    assert!(near(volume(&r, 0) * 1e9, expected, 1e-3), "{} mm³, expected {expected}", volume(&r, 0) * 1e9);
}

/// Decal (std decal.fs): a 200 × 100 image on a 40 × 20 × 10 block's top
/// face, 25 wide with the aspect kept, centred on the face, image X along
/// world X; on a side face the image's up is world Z; shifted off the face
/// it fails like std.
#[test]
fn decal_places_its_image_as_std() {
    use noshape_model::regen::context::DecalMapping;
    use noshape_model::{Document, TabContent};
    let mut doc = Document::new();
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&[0, 0, 0, 200, 0, 0, 0, 100, 8, 2, 0, 0, 0]);
    let img = doc.add_tab("logo.png", TabContent::File(noshape_model::file_tab::FileTab::new("logo.png", &png, 0)));
    let run = |face_p: DVec3, image: bool, u_shift: &str| -> (Option<noshape_model::regen::context::DecalRecord>, FeatureStatus, String) {
        let mut s = Studio::new();
        s.opts.custom_features = Some(noshape_model::custom::DocumentScripts::from_document(&doc));
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let r = s.ok();
        let face = face_at(&r, 0, face_p);
        let tab = if image { img.to_string() } else { String::new() };
        let u_shift = u_shift.to_string();
        s.add("decal", move |p| {
            p.set("image", ParamValue::Text(tab));
            p.set("face", q(face));
            p.set("uShift", expr(&u_shift));
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        (r.context.decals.last().cloned(), st.status, st.message.clone().unwrap_or_default())
    };
    let (d, st, msg) = run(DVec3::new(mm(20.0), mm(10.0), mm(10.0)), true, "0 mm");
    assert_eq!(st, FeatureStatus::Ok, "{msg}");
    let d = d.unwrap();
    let DecalMapping::Planar { origin, x, z, .. } = d.mapping else { panic!("{:?}", d.mapping) };
    assert!((origin - DVec3::new(mm(20.0), mm(10.0), mm(10.0))).length() < 1e-12 && (x - DVec3::X).length() < 1e-12 && (z - DVec3::Z).length() < 1e-12, "{:?}", d.mapping);
    // 25 × 12.5: the centre is (½, ½), the right edge's middle (1, ½), the top (½, 1).
    let uv = |p: DVec3| d.uv_at(p);
    let close = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
    assert!(close(uv(origin), [0.5, 0.5]));
    assert!(close(uv(origin + DVec3::X * mm(12.5)), [1.0, 0.5]), "{:?}", uv(origin + DVec3::X * mm(12.5)));
    assert!(close(uv(origin + DVec3::Y * mm(6.25)), [0.5, 1.0]), "{:?}", uv(origin + DVec3::Y * mm(6.25)));
    // The +X side: image X along world Y, up along world Z.
    let (d, st, msg) = run(DVec3::new(mm(40.0), mm(10.0), mm(5.0)), true, "0 mm");
    assert_eq!(st, FeatureStatus::Ok, "{msg}");
    let DecalMapping::Planar { x, y, .. } = d.unwrap().mapping else { panic!() };
    assert!((x - DVec3::Y).length() < 1e-12 && (y - DVec3::Z).length() < 1e-12, "side x {x:?} y {y:?}");
    // No image; shifted off the face.
    let (_, st, msg) = run(DVec3::new(mm(20.0), mm(10.0), mm(10.0)), false, "0 mm");
    assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "Select image for decal"));
    let (_, st, msg) = run(DVec3::new(mm(20.0), mm(10.0), mm(10.0)), true, "40 mm");
    assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "Decal is not on target face."));
}

/// Decal's manipulators as std's addDecalManipulators (audit-part-studio M15): the 25 x 12.5 image on the block's
/// top shifted 5 mm along U: the U arrow ending at the decal's origin, the V arrow, the scale arrow a fifth of the
/// way to the top right corner and the angle arc a quarter width out; dragging the scale arrow its own distance on
/// runs std's change function, which doubles the size.
#[test]
fn decal_manipulators_as_std() {
    use noshape_model::display::FeatureManipulator as M;
    use noshape_model::{Document, TabContent};
    let mut doc = Document::new();
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend_from_slice(&[0, 0, 0, 200, 0, 0, 0, 100, 8, 2, 0, 0, 0]);
    let img = doc.add_tab("logo.png", TabContent::File(noshape_model::file_tab::FileTab::new("logo.png", &png, 0)));
    let mut s = Studio::new();
    s.opts.custom_features = Some(noshape_model::custom::DocumentScripts::from_document(&doc));
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let face = face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0)));
    let tab = img.to_string();
    let d = s.add("decal", move |p| {
        p.set("image", ParamValue::Text(tab));
        p.set("face", q(face));
        p.set("uShift", expr("5 mm"));
        // As std's editing logic keeps them: the image's aspect.
        p.set("width", expr("25 mm"));
        p.set("height", expr("12.5 mm"));
    });
    let r = s.ok();
    let m = r.display.feature_state(d).expect("state").manipulators.clone();
    let get = |k: &str| m.iter().find(|(key, _)| key == k).map(|(_, x)| x.clone()).unwrap_or_else(|| panic!("{k}: {m:?}"));
    let origin = DVec3::new(mm(25.0), mm(10.0), mm(10.0));
    let M::Linear { base, direction, offset, .. } = get("uShiftManipulator") else { panic!() };
    assert!((base + direction * offset - origin).length() < 1e-12 && (direction - DVec3::X).length() < 1e-12 && near(offset, mm(5.0), 1e-12), "{m:?}");
    let M::Linear { direction, .. } = get("vShiftManipulator") else { panic!() };
    assert!((direction - DVec3::Y).length() < 1e-12, "{m:?}");
    let scale @ M::Linear { base, .. } = get("scaleManipulator") else { panic!() };
    let diagonal = DVec3::new(mm(12.5), mm(6.25), 0.0);
    assert!((base - (origin + diagonal * 0.2)).length() < 1e-12, "{m:?}");
    let M::Angular { axis_direction, rotation_origin, .. } = get("angleManipulator") else { panic!() };
    assert!(axis_direction.z < -0.999 && (rotation_origin - (origin + DVec3::X * mm(6.25))).length() < 1e-12, "{m:?}");
    assert!(m.iter().all(|(k, _)| k != "imageOriginManipulator"), "no placement origin, no points");
    let mut moved = scale.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = diagonal.length() * 0.2;
    }
    let f = s.ps.features.iter().find(|f| f.id == d).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "decal", f.id, &f.name, &s.units, &f.params, "scaleManipulator", &moved).expect("std's change function ran");
    let vars = std::collections::BTreeMap::new();
    let w = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &vars).length("width").unwrap();
    assert!(near(w, mm(50.0), 1e-9), "width {w}");
}

/// Face blend between faces without a common edge (live psb 10-26 b GA/GC):
/// an L bracket with a 2 mm inside chamfer, and one with a groove (x 5..10,
/// z 2..5) between base and wall; side 1 the base top, side 2 the wall.
/// Flip side 2 puts the blend in the corner (the default sides fail like
/// live); the chamfer is consumed and the groove filled.
#[test]
fn face_blend_without_a_common_edge_as_live() {
    let run = |poly: &[(f64, f64)], base: (f64, f64), wall: (f64, f64), r: &str, flips: [bool; 2]| -> (RegenResult, FeatureStatus, String) {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, poly, true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("30 mm"));
        });
        let r0 = s.ok();
        let at = |x: f64, z: f64| {
            let b = &r0.context.bodies[0];
            let i = b.shape.faces().iter().position(|f| {
                let c = f.centroid().unwrap();
                (c.x - mm(x)).abs() < 1e-9 && (c.z - mm(z)).abs() < 1e-9
            });
            Reference::Face((*b.faces[i.unwrap()]).clone())
        };
        let (side1, side2) = (at(base.0, base.1), at(wall.0, wall.1));
        let r = r.to_string();
        s.add("faceBlend", move |p| {
            p.set("side1", q(side1));
            p.set("side2", q(side2));
            p.set("radius", expr(&r));
            p.set("flipSide1", ParamValue::Bool(flips[0]));
            p.set("flipSide2", ParamValue::Bool(flips[1]));
        });
        let res = s.regen();
        let st = res.display.features.last().unwrap();
        let (status, msg) = (st.status, st.message.clone().unwrap_or_default());
        (res, status, msg)
    };
    let ga: &[(f64, f64)] = &[(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (7.0, 5.0), (5.0, 7.0), (5.0, 30.0), (0.0, 30.0)];
    let gc: &[(f64, f64)] = &[(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (10.0, 5.0), (10.0, 2.0), (5.0, 2.0), (5.0, 30.0), (0.0, 30.0)];
    for (case, poly, base, wall, r, live, touch) in [("GA_R4f2", ga, (23.5, 5.0), (5.0, 18.5), "4 mm", 9853.008881569225, 9.0), ("GC_R8f2", gc, (25.0, 5.0), (5.0, 16.0), "8 mm", 10162.0355262769, 13.0)] {
        let (res, st, msg) = run(poly, base, wall, r, [false, true]);
        assert_eq!(st, FeatureStatus::Ok, "{case}: {msg}");
        let v = volume(&res, 0) * 1e9;
        assert!(near(v, live, 1e-6), "{case}: volume {v} vs live {live}");
        let b = &res.context.bodies[0];
        assert_eq!(b.shape.faces().len(), 9, "{case}: faces");
        assert_eq!(cylinder_radii(&res, 0).len(), 1, "{case}: one cylinder");
        for (x, z) in [(touch, 5.0), (5.0, touch)] {
            assert!(b.shape.vertices().iter().any(|q| {
                let p = q.vertex_point().unwrap();
                (p.x - mm(x)).abs() < 1e-9 && (p.z - mm(z)).abs() < 1e-9
            }), "{case}: no vertex at x {x} z {z}");
        }
    }
    // Live's messages (psb 10-26 b, tooltips): default flips put side 2 on
    // the wrong side here, Flip side 1 puts side 1 wrong.
    let gb: &[(f64, f64)] = &[(0.0, 0.0), (40.0, 0.0), (40.0, 5.0), (7.0, 5.0), (5.0, 9.0), (5.0, 30.0), (0.0, 30.0)];
    let gd: &[(f64, f64)] = &[(0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (10.0, 5.0), (10.0, 2.0), (5.0, 2.0), (5.0, 30.0), (0.0, 30.0)];
    type Geo<'a> = (&'a [(f64, f64)], (f64, f64), (f64, f64));
    let geo = |g: &str| -> Geo {
        match g {
            "GA" => (ga, (23.5, 5.0), (5.0, 18.5)),
            "GB" => (gb, (23.5, 5.0), (5.0, 19.5)),
            "GC" => (gc, (25.0, 5.0), (5.0, 16.0)),
            _ => (gd, (15.0, 5.0), (5.0, 16.0)),
        }
    };
    const LARGE: &str = "Provided dimension is too large.";
    const SIDE2: &str = "Side 2 direction is invalid.";
    let live: &[(&str, &str, [bool; 2], &str)] = &[
        ("GA", "1 mm", [false, false], "Failed to blend faces."),
        ("GA", "2 mm", [false, false], SIDE2),
        ("GA", "4 mm", [false, false], SIDE2),
        ("GA", "4 mm", [true, true], "Side 1 direction is invalid."),
        ("GA", "4 mm", [true, false], "Both side 1 and side 2 directions are invalid."),
        ("GB", "2 mm", [false, false], "Failed to blend faces."),
        ("GB", "2 mm", [false, true], "Provided dimension is too small."),
        ("GB", "2 mm", [true, true], LARGE),
        ("GB", "2 mm", [true, false], LARGE),
        ("GC", "1 mm", [false, false], LARGE),
        ("GC", "2 mm", [false, false], LARGE),
        ("GC", "3 mm", [false, false], LARGE),
        ("GC", "4 mm", [false, false], LARGE),
        ("GC", "4.5 mm", [false, false], LARGE),
        ("GC", "5 mm", [false, false], SIDE2),
        ("GC", "6 mm", [false, false], SIDE2),
        ("GC", "7 mm", [false, false], SIDE2),
        ("GC", "8 mm", [false, false], SIDE2),
        ("GC", "10 mm", [false, false], SIDE2),
        ("GC", "30 mm", [false, false], LARGE),
        ("GC", "3 mm", [false, true], "Provided dimension is too small."),
        ("GC", "8 mm", [true, true], "Side 1 direction is invalid."),
        ("GD", "17 mm", [false, false], LARGE),
        ("GD", "17 mm", [true, false], LARGE),
        ("GD", "17 mm", [true, true], LARGE),
    ];
    let mut bad = Vec::new();
    for &(g, r, flips, want) in live {
        let (poly, base, wall) = geo(g);
        let (_, st, msg) = run(poly, base, wall, r, flips);
        if st != FeatureStatus::Error || msg != want {
            bad.push(format!("{g} r {r} flips {flips:?}: {st:?} {msg:?}, live {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Face blends between a plate's top and a boss's side (live psb 10-26 b
/// NP1/NC/NE: a 40 × 40 × 5 plate, a boss 20 high at (20, 20): a Ø16
/// cylinder, a cone drafted 10° outward, an ellipse 10 × 6), and across a
/// 1 mm chamfer at the cylinder's foot (NP2, no common edge).
#[test]
#[ignore = "T2: 30 s of face blends"]
fn face_blend_on_curved_faces_as_live() {
    face_blend_on_curved_faces(false);
}

/// The elliptic boss of [`face_blend_on_curved_faces_as_live`] (live NE):
/// rolling ball, conic and asymmetric as live (9 faces).
#[test]
#[ignore = "T2: 5 s of face blends"]
fn face_blend_on_an_elliptic_boss_as_live() {
    face_blend_on_curved_faces(true);
}

/// The elliptic boss's curvature section (live NE, 11850.666 mm³): OCCT's
/// fuse with the lofted filler, which only touches the boss, came back empty
/// ("Failed to blend faces."); the kernel's boolean now retries such a fuse
/// with OCCT's glue.
#[test]
fn face_blend_curvature_on_an_elliptic_boss_as_live() {
    face_blend_on_curved_faces_curvature();
}

fn face_blend_on_curved_faces_curvature() {
    face_blend_on_curved_faces_filtered(true, true);
}

fn face_blend_on_curved_faces(ellipse: bool) {
    face_blend_on_curved_faces_filtered(ellipse, false);
}

fn face_blend_on_curved_faces_filtered(ellipse: bool, curvature_only: bool) {
    let build = |boss: &str, chamfer: bool| -> Studio {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("5 mm"));
        });
        let pl = top_plane_at(&mut s, 5.0);
        let mut sk = noshape_sketch::Sketch::new();
        if boss == "ell" {
            sk.add_ellipse(DVec2::new(mm(20.0), mm(20.0)), DVec2::new(mm(10.0), 0.0), mm(6.0));
        } else {
            sk.add_circle(DVec2::new(mm(20.0), mm(20.0)), mm(8.0));
        }
        let sid = s.sketch(Reference::FeaturePlane(pl), sk);
        let region = s.region(sid);
        let cone = boss == "cone";
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("20 mm"));
            p.set("operationType", en("ADD"));
            p.set("defaultScope", ParamValue::Bool(true));
            if cone {
                p.set("hasDraft", ParamValue::Bool(true));
                p.set("draftAngle", expr("10 deg"));
            }
        });
        if chamfer {
            let r = s.ok();
            let b = &r.context.bodies[0];
            let foot = b.shape.edges().iter().position(|e| matches!(e.edge_info().unwrap().curve, noshape_kernel::Curve::Circle { center, .. } if (center - DVec3::new(mm(20.0), mm(20.0), mm(5.0))).length() < 1e-9)).unwrap();
            let e = Reference::Edge((*b.edges[foot]).clone());
            s.add("chamfer", move |p| {
                p.set("entities", q(e));
                p.set("width", expr("1 mm"));
            });
        }
        s
    };
    let run = |boss: &str, chamfer: bool, ps: &[(&'static str, &'static str)]| -> (RegenResult, FeatureStatus, String) {
        let mut s = build(boss, chamfer);
        let r = s.ok();
        let b = &r.context.bodies[0];
        let faces = b.shape.faces();
        let top = faces.iter().position(|f| f.is_planar() && (f.centroid().unwrap().z - mm(5.0)).abs() < 1e-9).unwrap();
        let side = (0..faces.len()).filter(|i| !faces[*i].is_planar()).max_by(|x, y| faces[*x].area().unwrap().total_cmp(&faces[*y].area().unwrap())).unwrap();
        let (side1, side2) = (Reference::Face((*b.faces[top]).clone()), Reference::Face((*b.faces[side]).clone()));
        let ps = ps.to_vec();
        s.add("faceBlend", move |p| {
            p.set("side1", q(side1));
            p.set("side2", q(side2));
            p.set("radius", expr("3 mm"));
            for (k, v) in ps {
                match v {
                    "true" | "false" => p.set(k, ParamValue::Bool(v == "true")),
                    _ if v.chars().next().is_some_and(|c| c.is_ascii_uppercase()) => p.set(k, en(v)),
                    _ => p.set(k, expr(v)),
                }
            }
        });
        let res = s.regen();
        let st = res.display.features.last().unwrap();
        let (status, msg) = (st.status, st.message.clone().unwrap_or_default());
        (res, status, msg)
    };
    let conic: &[(&str, &str)] = &[("crossSectionShape", "CONIC"), ("rho", "0.8")];
    let asym: &[(&str, &str)] = &[("asymmetric", "true"), ("secondRadius", "5 mm")];
    let curv: &[(&str, &str)] = &[("crossSectionShape", "CURVATURE"), ("magnitude", "0.5")];
    // (boss, chamfer, params, live volume mm³, tolerance: exact for live's
    // tori, live's spline volumes are approximate)
    type Case<'a> = (&'a str, bool, &'a [(&'a str, &'a str)], f64, f64);
    let cases: &[Case] = &[
        ("cyl", false, &[], 12126.454190269484, 1e-3),
        ("cyl", false, conic, 12039.098545064344, 0.3),
        ("cyl", false, asym, 12205.795285870454, 0.3),
        ("cyl", false, curv, 12100.650259847143, 0.3),
        ("cyl", false, &[("blendControlType", "WIDTH"), ("width", "4 mm")], 12114.35016657624, 1e-3),
        ("cone", false, &[], 14216.073832931994, 1e-3),
        ("cone", false, conic, 14079.803858074943, 0.3),
        // Live's asymmetric volumes run below the exact ones (planar FB1:
        // 0.07, FB1s: 0.24 mm³); here 0.30.
        ("cone", false, asym, 14348.18813667932, 0.4),
        ("cone", false, curv, 14168.507538229507, 0.3),
        // The ellipse: live's volumes (11877.2380437, 11788.1882055,
        // 11957.1335869, 11850.6663925) are its mass properties of the
        // swept side, 0.22–0.59 above the exact ones: the section's area ×
        // the perimeter + 2π × its first moment (∮κ ds = 2π), which on the
        // cylinder give live's torus to 1e-10.
        ("ell", false, &[], 11876.64972941147, 0.01),
        ("ell", false, conic, 11787.964738547293, 0.01),
        ("ell", false, asym, 11956.844326144315, 0.01),
        ("ell", false, curv, 11850.41619051624, 0.01),
        // Across the chamfer with Flip side 2: the chamfer goes, as NP1.
        ("cyl", true, &[("flipSide2", "true")], 12126.454190269484, 1e-3),
    ];
    let mut bad = Vec::new();
    let is_curvature = |ps: &[(&str, &str)]| ps.iter().any(|p| p.1 == "CURVATURE");
    for &(boss, chamfer, ps, live, tol) in cases.iter().filter(|c| (c.0 == "ell") == ellipse && (!ellipse || is_curvature(c.2) == curvature_only)) {
        let (res, st, msg) = run(boss, chamfer, ps);
        if st != FeatureStatus::Ok {
            bad.push(format!("{boss} chamfer={chamfer} {ps:?}: {st:?} {msg}"));
            continue;
        }
        let v = volume(&res, 0) * 1e9;
        let faces = res.context.bodies[0].shape.faces().len();
        if !near(v, live, tol) || faces != 9 {
            let kinds: Vec<String> = res.context.bodies[0].shape.faces().iter().map(|f| format!("{:?} {:.3}", f.face_surface().map(|s| format!("{s:?}").chars().take(20).collect::<String>()), f.area().unwrap() * 1e6)).collect();
            bad.push(format!("{boss} chamfer={chamfer} {ps:?}: volume {v} vs live {live}, {faces} faces {kinds:?}"));
        }
    }
    // Across the chamfer with the default flips (side 2 on the wrong side)
    // and with Flip side 1 (both wrong): live's messages.
    for (r, flip1, want) in [("1 mm", false, "Failed to blend faces."), ("2 mm", false, "Provided dimension is too large."), ("3 mm", false, "Provided dimension is too large."), ("5 mm", false, "Provided dimension is too large."), ("8 mm", false, "Provided dimension is too large."), ("12 mm", false, "Provided dimension is too large."), ("3 mm", true, "Provided dimension is too large.")].into_iter().filter(|_| !ellipse) {
        let ps: Vec<(&'static str, &'static str)> = vec![("radius", r), ("flipSide1", if flip1 { "true" } else { "false" })];
        let (_, st, msg) = run("cyl", true, &ps);
        if st != FeatureStatus::Error || msg != want {
            bad.push(format!("chamfer r {r} flip1={flip1}: {st:?} {msg:?}, live {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A face blend between two curved walls a round already joins (c2-surfaces-lofts-projected's Face blend 2): the round
/// goes and the blend is the corner's own fillet. A profile's concave corner between two arcs, extruded 10 mm and
/// filleted 2 mm, then face-blended 3 mm (Flip side 2, as there) is the corner filleted 3 mm (the gap between the walls was looked for on the
/// cap they are closest at: "Failed to blend faces.").
#[test]
fn face_blend_across_a_round_between_curved_walls() {
    let build = |fillet: &'static str, blend: Option<[bool; 2]>| -> RegenResult {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let pt = |sk: &mut noshape_sketch::Sketch, x: f64, y: f64| sk.add_point(DVec2::new(mm(x), mm(y)));
        let ps = [(-30.0, -30.0), (30.0, -30.0), (30.0, -10.0), (0.0, -10.0), (0.0, 30.0), (-30.0, 30.0)].map(|(x, y)| pt(&mut sk, x, y));
        let (ca, cb) = (pt(&mut sk, 15.0, -40.0), pt(&mut sk, -30.0, 10.0));
        sk.add_line_between(ps[0], ps[1]).unwrap();
        sk.add_line_between(ps[1], ps[2]).unwrap();
        sk.add_arc_between(ca, ps[2], ps[3]).unwrap();
        sk.add_arc_between(cb, ps[3], ps[4]).unwrap();
        sk.add_line_between(ps[4], ps[5]).unwrap();
        sk.add_line_between(ps[5], ps[0]).unwrap();
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let r = s.ok();
        let b = &r.context.bodies[0];
        let corner = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.truncate() - DVec2::new(0.0, mm(-10.0))).length() < 1e-9 && (i.end.truncate() - DVec2::new(0.0, mm(-10.0))).length() < 1e-9)).unwrap();
        let e = Reference::Edge((*b.edges[corner]).clone());
        s.add("fillet", move |p| {
            p.set("entities", q(e));
            p.set("radius", expr(fillet));
        });
        let Some(flips) = blend else { return s.ok() };
        let r = s.ok();
        let b = &r.context.bodies[0];
        let wall = |rc: f64| {
            let i = b.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - mm(rc)).abs() < 1e-6)).unwrap();
            Reference::Face((*b.faces[i]).clone())
        };
        let (side1, side2) = (wall(1125f64.sqrt()), wall(1300f64.sqrt()));
        s.add("faceBlend", move |p| {
            p.set("side1", q(side1));
            p.set("side2", q(side2));
            p.set("flipSide1", ParamValue::Bool(flips[0]));
            p.set("flipSide2", ParamValue::Bool(flips[1]));
            p.set("radius", expr("3 mm"));
        });
        s.regen()
    };
    let want = build("3 mm", None);
    let got = build("2 mm", Some([false, true]));
    let st = got.display.features.last().unwrap();
    assert_eq!(st.status, FeatureStatus::Ok, "{:?}", st.message);
    let (v, w) = (volume(&got, 0) * 1e9, volume(&want, 0) * 1e9);
    let (nf, wf) = (got.context.bodies[0].shape.faces().len(), want.context.bodies[0].shape.faces().len());
    assert!(near(v, w, 1e-4) && nf == wf, "volume {v} mm³, {nf} faces; the 3 mm fillet {w}, {wf}");
}

/// Live (behaviours "dx (2026-10-27, P3) flat pattern line styles in a
/// drawing"): a counterbore shows in the flat as its through hole and its
/// head's circle, "up" when the head is on the side the flat is seen from.
#[test]
fn counterbore_head_shows_in_flat() {
    // From the top (the side the flat is seen from), then from the bottom.
    for from_top in [true, false] {
        let mut s = plate();
        let mut sk = noshape_sketch::Sketch::new();
        let p = sk.add_point(DVec2::new(mm(50.0), mm(20.0)));
        let sid = if from_top {
            let pl = s.add("cPlane", |p| {
                p.set("entities", q(Reference::Plane(DatumPlane::Top)));
                p.set("offset", expr("2 mm"));
            });
            s.sketch(Reference::FeaturePlane(pl), sk)
        } else {
            s.sketch(Reference::Plane(DatumPlane::Top), sk)
        };
        let part = s.ok().context.bodies[0].id.clone();
        s.add("hole", move |h| {
            h.set("scope", q(Reference::Body(part)));
            h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: p.0 }]));
            h.set("oppositeDirection", ParamValue::Bool(!from_top));
            h.set("unitsSystem", en("METRIC"));
            h.set("styleV2", en("C_BORE"));
            h.set("endStyleV2", en("THROUGH"));
            h.set("holeDiameterV3", expr("4 mm"));
            h.set("cBoreDiameterV3", expr("8 mm"));
            h.set("cBoreDepthV3", expr("1 mm"));
        });
        let r = s.ok();
        let fp = flat(&r, 0);
        let radii: Vec<f64> = fp.loops.iter().skip(1).map(|l| l.iter().map(|p| (*p - DVec2::new(mm(50.0), mm(20.0))).length()).sum::<f64>() / l.len() as f64).collect();
        assert_eq!(radii.len(), 1, "{radii:?}");
        assert!(near(radii[0], mm(2.0), 1e-4), "the through hole: {radii:?}");
        assert_eq!(fp.heads.len(), 1, "{:?}", fp.heads);
        assert!(near(fp.heads[0].radius, mm(4.0), 1e-6), "{:?}", fp.heads);
        assert_eq!(fp.heads[0].up, from_top == (fp.frame.normal.z > 0.0), "from top {from_top}: {:?} {:?}", fp.heads, fp.frame.normal);
    }
}

/// Helix › Turns and pitch's direction flip as std's (audit-part-studio M9): about the Top plane's normal, 4 turns
/// of 5 mm, the flip sits at the helix's end (z 20 mm) along +Z; std's helixManipulatorChange turns a click on it
/// into Opposite direction, and the flip then sits at z −20 mm, still along +Z, flipped.
#[test]
fn helix_turns_and_pitch_flip_as_std() {
    let mut s = Studio::new();
    s.add("helix", |p| {
        p.set("axisType", en("AXIS"));
        p.set("axis", q(Reference::Plane(DatumPlane::Top)));
        p.set("pathType", en("TURNS_PITCH"));
        p.set("startRadius", expr("10 mm"));
        p.set("revolutions", expr("4"));
        p.set("helicalPitch", expr("5 mm"));
    });
    let r = s.ok();
    let helix = s.ps.features.last().unwrap().clone();
    let vars = std::collections::BTreeMap::new();
    let m = noshape_model::interaction::helix_manipulators(&r.context, &helix.params, &s.units, &vars);
    use noshape_model::display::FeatureManipulator as M;
    let [(key, M::Flip { base, direction, flipped, .. })] = m.as_slice() else { panic!("{m:?}") };
    assert_eq!(key, "directionManipulator");
    assert!((*base - DVec3::new(0.0, 0.0, mm(20.0))).length() < 1e-9 && direction.z > 0.999 && !flipped, "{m:?}");
    let mut moved = m[0].1.clone();
    if let M::Flip { flipped, .. } = &mut moved {
        *flipped = true;
    }
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*r.context).clone(), "helix", helix.id, &helix.name, &s.units, &helix.params, key, &moved).expect("std's change function ran");
    assert_eq!(changed.get("oppositeDirection"), Some(&ParamValue::Bool(true)), "{changed:?}");
    let mut params = helix.params.clone();
    params.set("oppositeDirection", ParamValue::Bool(true));
    let m = noshape_model::interaction::helix_manipulators(&r.context, &params, &s.units, &vars);
    let [(_, M::Flip { base, direction, flipped, .. })] = m.as_slice() else { panic!("{m:?}") };
    assert!((*base - DVec3::new(0.0, 0.0, mm(-20.0))).length() < 1e-9 && direction.z > 0.999 && *flipped, "{m:?}");
}

/// Fit spline's magnitude arrows as std's addFitSplineManipulators (audit-part-studio M12): through (0, 0), (20, 10)
/// and (40, 0) mm on Top with the start along a line up +Y, one arrow at the first point along it, its offset the
/// magnitude times the points' box diagonal / 3; dragging it to twice that runs std's change function: magnitude 2.
#[test]
fn fit_spline_magnitude_arrow_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.01), DVec2::new(0.04, 0.0)].map(|p| sk.add_point(p));
    let up = sk.add_line(DVec2::new(-0.01, -0.01), DVec2::new(-0.01, 0.0)).0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    let fit = s.add("fitSpline", |p| {
        p.set("vertices", ParamValue::Query(pts.iter().map(|p| se(p.0)).collect()));
        p.set("startDirection", q(se(up)));
    });
    let r = s.ok();
    let state = r.display.feature_state(fit).expect("state");
    use noshape_model::display::FeatureManipulator as M;
    let [(key, M::Linear { base, direction, offset, .. })] = state.manipulators.as_slice() else { panic!("{:?}", state.manipulators) };
    assert_eq!(key, "startManipulator");
    let span = 0.04f64.hypot(0.01);
    assert!(base.length() < 1e-9 && direction.y.abs() > 0.999 && (offset - span / 3.0).abs() < 1e-9, "{:?}", state.manipulators);
    let mut moved = state.manipulators[0].1.clone();
    if let M::Linear { offset, .. } = &mut moved {
        *offset = 2.0 * span / 3.0;
    }
    let f = s.ps.features.iter().find(|f| f.id == fit).unwrap().clone();
    let before = Regenerator::new().regenerate(&s.ps, &ConfigValues::default(), &s.units, &RegenOptions { upto: Some(s.ps.features.len() - 1), ..Default::default() }).context;
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*before).clone(), "fitSpline", f.id, &f.name, &s.units, &f.params, key, &moved).expect("std's change function ran");
    let m = noshape_model::regen::eval::EvalCtx::new(f.id, "", &changed, &s.units, (*before).clone(), &std::collections::BTreeMap::new()).real("startMagnitude").unwrap();
    assert!((m.abs() - 2.0).abs() < 1e-9, "startMagnitude {m}");
}

/// A fit spline's end direction may be a sketch region: its sketch's normal, the magnitude's sign turning it (live
/// c2-surf-workshop-cpcurves' 3D fit spline 1: a region's normal, magnitude -2, the end tangent against it; ours "Cannot
/// evaluate tangency for end condition.").
#[test]
fn fit_spline_ends_along_a_sketch_region_normal() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.01), DVec2::new(0.04, 0.0)].map(|p| sk.add_point(p));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let mut sq = noshape_sketch::Sketch::new();
    sq.corner_rectangle(DVec2::new(0.05, 0.0), DVec2::new(0.06, 0.01));
    let sq = s.sketch(Reference::Plane(DatumPlane::Front), sq);
    let region = s.region(sq);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    let fit = s.add("fitSpline", |p| {
        p.set("vertices", ParamValue::Query(pts.iter().map(|p| se(p.0)).collect()));
        p.set("endDirection", q(region));
        p.set("endMagnitude", ParamValue::Expr(ExprValue::new("-2")));
    });
    let r = s.ok();
    let state = r.display.feature_state(fit).expect("state");
    use noshape_model::display::FeatureManipulator as M;
    let [(key, M::Linear { direction, offset, .. })] = state.manipulators.as_slice() else { panic!("{:?}", state.manipulators) };
    // Front's normal is -Y; the arrow runs back from the end along it, its offset the signed magnitude's.
    assert_eq!(key, "endManipulator");
    assert!(direction.y > 0.999 && *offset < 0.0, "{:?}", state.manipulators);
}

/// A fit spline starting along a curved edge leaves along the edge's tangent where it comes nearest the start (std's
/// getEndCondition; c2-surf-workshop-cpcurves' 3D fit spline 4 starts along a sketch spline it ends on, ours failed
/// "Cannot evaluate tangency for end condition.").
#[test]
fn fit_spline_starts_along_a_curved_edge() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    // A quarter arc about the origin from (20, 0) to (0, 20) mm; the spline from its end, out to (-10, 40, 0).
    let arc = sk.add_arc(DVec2::ZERO, DVec2::new(0.02, 0.0), DVec2::new(0.0, 0.02));
    let (end, far) = (sk.add_point(DVec2::new(0.0, 0.02)), sk.add_point(DVec2::new(-0.01, 0.04)));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    s.add("fitSpline", |p| {
        p.set("vertices", ParamValue::Query(vec![se(end.0), se(far.0)]));
        p.set("startDirection", q(se(arc.0)));
    });
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    let [e] = edges.as_slice() else { panic!("one edge: {}", edges.len()) };
    let i = e.edge_info().unwrap();
    let t = e.tangent_at(i.first_param).unwrap().normalize();
    // The arc runs counter-clockwise: at (0, 20) its tangent is -X.
    assert!(t.dot(DVec3::NEG_X) > 1.0 - 1e-9, "{t:?}");
}

/// Fit spline through edges follows them exactly: a 20 mm line, a tangent R10 quarter arc and a 20 mm line (live core
/// approx-knots-1210's chain; an interpolation through their samples rippled off the lines, and its approximation
/// dipped to -0.012 mm, live -0.0078).
#[test]
fn fit_spline_through_edges_follows_them_exactly() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let a = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.0)).0;
    let b = sk.add_arc(DVec2::new(0.02, 0.01), DVec2::new(0.02, 0.0), DVec2::new(0.03, 0.01)).0;
    let c = sk.add_line(DVec2::new(0.03, 0.01), DVec2::new(0.03, 0.03)).0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    s.add("fitSpline", move |p| {
        p.set("fitType", ParamValue::Enum("EDGES".into()));
        p.set("edges", ParamValue::Query([a, b, c].map(|e| Reference::SketchEntity { sketch: sid, entity: e }).to_vec()));
    });
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    let [e] = edges.as_slice() else { panic!("one edge: {}", edges.len()) };
    let i = e.edge_info().unwrap();
    let off = |p: DVec3| {
        let first = DVec3::new(p.x.clamp(0.0, 0.02), 0.0, 0.0).distance(p);
        let arc = (DVec2::new(p.x, p.y) - DVec2::new(0.02, 0.01)).length() - 0.01;
        let arc = if p.x >= 0.02 && p.y <= 0.01 { arc.hypot(p.z) } else { f64::INFINITY };
        let last = DVec3::new(0.03, p.y.clamp(0.01, 0.03), 0.0).distance(p);
        first.min(arc).min(last)
    };
    let worst = (0..=400).map(|k| off(e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 400.0).unwrap())).fold(0.0, f64::max);
    assert!(worst < 1e-9, "{worst} m off the edges");
    assert!((e.length().unwrap() - (0.04 + 0.005 * std::f64::consts::PI)).abs() < 1e-9);
}

/// A fit spline with only an end direction leaves its start free (natural), as std's opFitSpline: through (0, 0) and
/// (40, 20) mm on Top, ending along Front's normal (live c2-surf-intro-examples' 3D fit spline 2: 171.648 mm, as
/// the natural start gives; OCCT's interpolation gave the start a zero derivative, 170.589 mm, and Fill 1 failed
/// its boundary).
#[test]
fn fit_spline_with_only_an_end_direction_starts_free() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.04, 0.02)].map(|p| sk.add_point(p));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    s.add("fitSpline", |p| {
        p.set("vertices", ParamValue::Query(pts.iter().map(|p| se(p.0)).collect()));
        p.set("endDirection", q(Reference::Plane(DatumPlane::Front)));
    });
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    let [e] = edges.as_slice() else { panic!("one edge: {}", edges.len()) };
    let b = e.edge_bspline().unwrap();
    // The cubic from a to d ending with derivative ±(the magnitude 1 times the points' box diagonal) along Front's
    // normal (std), its start natural (second derivative zero) rather than at rest.
    let (a, d) = (DVec3::ZERO, DVec3::new(0.04, 0.02, 0.0));
    let span = 0.04f64.hypot(0.02);
    let poles = |sign: f64| {
        let p2 = d - DVec3::Y * sign * span / 3.0;
        [a, (a + p2) / 2.0, p2, d]
    };
    let near = |q: [DVec3; 4]| b.degree == 3 && b.poles.len() == 4 && b.poles.iter().zip(q).all(|(p, q)| p.distance(q) < 1e-9);
    assert!(near(poles(1.0)) || near(poles(-1.0)), "{:?}", b.poles);
}

/// A fit spline with both end directions takes std's derivatives at both ends: the magnitude times the points' box
/// diagonal on [0, 1] (c2-surf-intro-boundary's 3D fit spline 1 bulged to x 32.70 under OCCT's interpolation, live
/// 33.94, and Boundary surface 1 failed).
#[test]
fn fit_spline_with_both_end_directions_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.04, 0.02)].map(|p| sk.add_point(p));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    s.add("fitSpline", |p| {
        p.set("vertices", ParamValue::Query(pts.iter().map(|p| se(p.0)).collect()));
        p.set("startDirection", q(Reference::Plane(DatumPlane::Right)));
        p.set("endDirection", q(Reference::Plane(DatumPlane::Front)));
    });
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    let [e] = edges.as_slice() else { panic!("one edge: {}", edges.len()) };
    let b = e.edge_bspline().unwrap();
    // The Hermite cubic from a to d: derivatives ±X and ±Y times the box diagonal, so poles a + d0 / 3 and d - d1 / 3.
    let (a, d) = (DVec3::ZERO, DVec3::new(0.04, 0.02, 0.0));
    let span = 0.04f64.hypot(0.02);
    let fits = |q: [DVec3; 4]| b.degree == 3 && b.poles.len() == 4 && b.poles.iter().zip(q).all(|(p, q)| p.distance(q) < 1e-9);
    let ok = [1.0, -1.0].iter().any(|&sx| [1.0, -1.0].iter().any(|&sy| fits([a, a + DVec3::X * sx * span / 3.0, d - DVec3::Y * sy * span / 3.0, d])));
    assert!(ok, "{:?}", b.poles);
}

/// A fit spline through two vertices with no end directions is a line, as live's (its edge reads LINE: asm-rack-pinion's
/// Transform 1 turns a gear about one; a spline of ours there read as another straight edge).
#[test]
fn fit_spline_through_two_vertices_is_a_line() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.01)].map(|p| sk.add_point(p));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    let fit = s.add("fitSpline", |p| p.set("vertices", ParamValue::Query(pts.iter().map(|p| se(p.0)).collect())));
    let r = s.ok();
    let edges: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
    let [e] = edges.as_slice() else { panic!("one edge: {}", edges.len()) };
    let i = e.edge_info().unwrap();
    assert!(matches!(i.curve, noshape_kernel::Curve::Line { .. }), "{:?}", i.curve);
    assert!((i.length - 0.02f64.hypot(0.01)).abs() < 1e-9, "{}", i.length);
    // A document saved while it was a spline (v0.4.44) names its edge and ends by index alone: they still resolve,
    // the ends in the same order.
    use noshape_model::reference::{Source, TopoName};
    let wire = |i: u32| TopoName::Wire { feature: fit, source: Source::Index(i) };
    let (params, vars) = (ParamValues::default(), std::collections::BTreeMap::new());
    let ev = noshape_model::regen::eval::EvalCtx::new(fit, "", &params, &s.units, (*r.context).clone(), &vars);
    let [(bi, ei)] = ev.resolve_edges(&[Reference::Edge(wire(0))])[..] else { panic!("the saved edge reference doesn't resolve") };
    assert!((ev.edge_shape(bi, ei).unwrap().edge_info().unwrap().length - i.length).abs() < 1e-12);
    let start = ev.resolve_vertex_point(&Reference::Vertex(wire(0x8_0000))).expect("the saved start reference");
    let end = ev.resolve_vertex_point(&Reference::Vertex(wire(0x8_0001))).expect("the saved end reference");
    assert!(start.length() < 1e-12 && ((end - start).length() - i.length).abs() < 1e-12, "{start} {end}");
}

/// A fit spline matching curvature at its start needs a start direction, an edge (std fitSpline.fs getEndCondition;
/// psui's fit-spline-match-curvature: live marks Start direction): none, or the Top plane, is an error there.
#[test]
fn fit_spline_matching_curvature_needs_an_edge_direction() {
    for (direction, want) in [(None, "Cannot match curvature if direction is not defined."), (Some(Reference::Plane(DatumPlane::Top)), "Can match curvature only if direction is defined by an edge.")] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let pts = [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.01), DVec2::new(0.04, 0.0)].map(|p| sk.add_point(p));
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
        let vertices: Vec<Reference> = pts.iter().map(|p| se(p.0)).collect();
        s.add("fitSpline", move |p| {
            p.set("vertices", ParamValue::Query(vertices));
            p.set("matchStartCurvature", ParamValue::Bool(true));
            if let Some(d) = direction {
                p.set("startDirection", ParamValue::Query(vec![d]));
            }
        });
        let r = s.regen();
        let st = r.display.features.last().unwrap();
        assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some(want)));
        assert_eq!(st.faulty, vec!["startDirection".to_string()]);
    }
}

/// Move curve boundary's distance arrow (audit-part-studio M10; moveCurveBoundary.fs addExtendCurveManipulator):
/// a composite curve from (0, 30) to (20, 30) to (20, 50) mm on Top, the help point at (40, 0) nearest its start:
/// the arrow starts there pointing −X, so its tip at 10 mm is the extended end (std's arrow base); Opposite
/// direction moves it to the other end, pointing +Y; none without a help point.
#[test]
fn move_curve_boundary_arrow_at_the_growing_end() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let c = sk.add_point(DVec2::new(0.04, 0.0));
    let l0 = sk.add_line(DVec2::new(0.0, 0.03), DVec2::new(0.02, 0.03)).0;
    let l1 = sk.add_line(DVec2::new(0.02, 0.03), DVec2::new(0.02, 0.05)).0;
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let se = |e: u32| Reference::SketchEntity { sketch: sid, entity: e };
    let comp = s.add("compositeCurve", |p| p.set("edges", ParamValue::Query(vec![se(l0), se(l1)])));
    let r = s.ok();
    s.add("trimCurve", |p| {
        p.set("moveBoundaryType", en("EXTEND"));
        p.set("wires", ParamValue::Query(vec![Reference::Body(noshape_model::reference::BodyId { feature: comp, index: 0 })]));
        p.set("extensionDistance", expr("10 mm"));
        p.set("helpPoint", ParamValue::Query(vec![se(c.0)]));
    });
    let mut params = s.ps.features.last().unwrap().params.clone();
    let units = s.units;
    let anchor = |params: &ParamValues| noshape_model::interaction::move_curve_boundary_anchor(&r.context, params, &units);
    let (base, dir) = anchor(&params).expect("an arrow");
    assert!((base - DVec3::new(0.0, mm(30.0), 0.0)).length() < 1e-9 && dir.x < -0.999, "{base} {dir}");
    let after = s.ok();
    let tip = base + dir * mm(10.0);
    let body = after.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Wire && b.shape.vertices().iter().any(|v| v.vertex_point().is_ok_and(|q| (q - tip).length() < 1e-9)));
    assert!(body.is_some(), "the tip is the extended end");
    params.set("flipHeuristics", ParamValue::Bool(true));
    let (base, dir) = anchor(&params).expect("an arrow");
    assert!((base - DVec3::new(mm(20.0), mm(50.0), 0.0)).length() < 1e-9 && dir.y > 0.999, "{base} {dir}");
    params.set("helpPoint", ParamValue::Query(Vec::new()));
    assert!(anchor(&params).is_none());
}

/// Face blend's side flips as std's (audit-part-studio M11; faceBlend.fs addFlipManipulators): the 40 × 20 × 10
/// block's top and front faces meet at a convex edge, so neither side is aligned: each arrow sits at its face's
/// middle pointing into the part (top −Z, front +Y); std's faceBlendManipulatorChanges turns a click on side 1's
/// into Flip side 1.
#[test]
fn face_blend_side_flips_as_std() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let (top, front) = (face_at(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(10.0))), face_at(&r, 0, DVec3::new(mm(20.0), 0.0, mm(5.0))));
    s.add("faceBlend", move |p| {
        p.set("side1", ParamValue::Query(vec![top]));
        p.set("side2", ParamValue::Query(vec![front]));
        p.set("radius", expr("2 mm"));
    });
    let fb = s.ps.features.last().unwrap().clone();
    let m = noshape_model::interaction::face_blend_manipulators(&r.context, &fb.params, &s.units);
    use noshape_model::display::FeatureManipulator as M;
    let [(k1, M::Flip { base: b1, direction: d1, flipped: false, .. }), (k2, M::Flip { base: b2, direction: d2, flipped: false, .. })] = m.as_slice() else { panic!("{m:?}") };
    assert_eq!((k1.as_str(), k2.as_str()), ("side1FlipManipulator", "side2FlipManipulator"));
    assert!((*b1 - DVec3::new(mm(20.0), mm(10.0), mm(10.0))).length() < 1e-9 && d1.z < -0.999, "{m:?}");
    assert!((*b2 - DVec3::new(mm(20.0), 0.0, mm(5.0))).length() < 1e-9 && d2.y > 0.999, "{m:?}");
    let mut moved = m[0].1.clone();
    if let M::Flip { flipped, .. } = &mut moved {
        *flipped = true;
    }
    let changed = noshape_model::custom::std_feature::manipulator_change_in((*r.context).clone(), "faceBlend", fb.id, &fb.name, &s.units, &fb.params, k1, &moved).expect("std's change function ran");
    assert_eq!(changed.get("flipSide1"), Some(&ParamValue::Bool(true)), "{changed:?}");
}

/// Live (clamp-hms's Hole): a mate connector on a planar face with CENTER and a round face as its secondary entity (a
/// rounded corner beside the face) sits where the round face's axis meets the face's plane, Z the face's normal; the
/// round face's own edges (it resolves to them too) don't decide it.
#[test]
fn mate_connector_at_the_center_of_a_rounded_corner() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let corner = edge_near(&r, 0, DVec3::new(mm(40.0), mm(30.0), mm(5.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![corner]));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    // The top face (the plane at z = 10) and the rounded corner (the 5 mm cylinder).
    let b = &r.context.bodies[0];
    let pick = |want: &dyn Fn(&noshape_kernel::Surface) -> bool| {
        let faces = b.shape.faces();
        let i = faces.iter().position(|f| f.face_surface().is_ok_and(|x| want(&x))).expect("the face");
        Reference::Face((*b.faces[i]).clone())
    };
    let top = pick(&|x| matches!(x, noshape_kernel::Surface::Plane(p) if near(p.origin.z, mm(10.0), 1e-9) && p.unit_normal().z.abs() > 0.999));
    let round = pick(&|x| matches!(x, noshape_kernel::Surface::Cylinder { radius, .. } if near(*radius, mm(5.0), 1e-9)));
    s.add("mateConnector", move |p| {
        p.set("originQuery", q(top));
        p.set("entityInferenceType", en("CENTER"));
        p.set("secondaryOriginQuery", q(round));
    });
    let c = s.ok().context.connectors[0].clone();
    assert!(c.origin.distance(DVec3::new(mm(35.0), mm(25.0), mm(10.0))) < 1e-9 && c.z.distance(DVec3::Z) < 1e-9, "{:?} z {:?}", c.origin, c.z);
}

/// Live 2050: a connector at the MID_POINT of an edge with a secondary edge sits at the secondary's midpoint, along
/// the origin edge (a block's top front edge, the right top edge as the secondary).
#[test]
fn mate_connector_at_the_mid_point_of_a_secondary_edge() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let front = edge_near(&r, 0, DVec3::new(mm(20.0), mm(0.0), mm(10.0)));
    let right = edge_near(&r, 0, DVec3::new(mm(40.0), mm(15.0), mm(10.0)));
    s.add("mateConnector", move |p| {
        p.set("originQuery", ParamValue::Query(vec![front]));
        p.set("entityInferenceType", en("MID_POINT"));
        p.set("secondaryOriginQuery", ParamValue::Query(vec![right]));
    });
    let c = s.ok().context.connectors[0].clone();
    assert!(c.origin.distance(DVec3::new(mm(40.0), mm(15.0), mm(10.0))) < 1e-9 && c.z.x.abs() > 1.0 - 1e-9, "{:?} z {:?}", c.origin, c.z);
}

/// c2-rings-loft's Fillet 1 and Chamfer 1 on its ring as imported (live's numbers): R2 on the two rims where the
/// slanted sides cut the bore (the rounds meet at the ring's narrow bottom and run out onto its outside), then 1 mm
/// on the four notch arcs (each chamfer through the strip of side beside it and on past the arc's ends until it
/// leaves the part), where OCCT's chain fails, and its chamfer goes round the corners.
#[test]
fn ring_rims_round_and_notch_arcs_chamfer_as_live() {
    let counts = |r: &RegenResult| {
        let s = &r.context.bodies[0].shape;
        let shown = s.shown_topology().unwrap();
        (s.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count())
    };
    let ellipses = |r: &RegenResult, major_mm: f64| -> Vec<Reference> {
        let b = &r.context.bodies[0];
        b.shape
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.edge_info().unwrap().curve, noshape_kernel::Curve::Ellipse { major_radius, .. } if near(major_radius, mm(major_mm), 1e-6)))
            .map(|(i, _)| Reference::Edge((*b.edges[i]).clone()))
            .collect()
    };
    let brep = include_str!("data/rings-loft-ring.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let rims = ellipses(&r, 10.296052);
    assert_eq!(rims.len(), 2);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(rims));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    assert_eq!(counts(&r), (9, 21, 14));
    let v = volume(&r, 0) * 1e9;
    assert!((716.426..722.479).contains(&v), "{v} (live 719.453)");
    let arcs = ellipses(&r, 3.151490);
    assert_eq!(arcs.len(), 4);
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(arcs));
        p.set("width", expr("1 mm"));
    });
    let r = s.ok();
    assert_eq!(counts(&r), (17, 45, 30));
    let v = volume(&r, 0) * 1e9;
    assert!((703.105..708.601).contains(&v), "{v} (live 705.853)");
}

/// c2-surf-workshop-knifehandle's Fillet 1: a 4.5 mm conic (rho 0.5) round on the rim where the lofted handle meets its
/// cap, both free-form: the round's tool with its sides on those faces made OCCT's cut invalid. One clean round: this older
/// handle's rim has no bump tighter than the ball (the document's own has two, its round 4 faces, 6 and 10 in all, as live's).
#[test]
fn a_conic_round_on_a_lofted_handles_rim_cuts_valid() {
    let brep = include_str!("data/knifehandle-handle.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let faces = b.shape.faces();
    assert_eq!(faces.len(), 2);
    let on_both = |e: &noshape_kernel::Shape| {
        // (The loft's tip is a degenerated edge.)
        let Ok(i) = e.edge_info() else { return false };
        let Ok(q) = e.point_at(0.5 * (i.first_param + i.last_param)) else { return false };
        faces.iter().all(|f| f.contains_point(q, mm(1e-3)).unwrap_or(false))
    };
    let rim: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| on_both(e)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect();
    assert!(!rim.is_empty());
    let before = volume(&r, 0);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(rim));
        p.set("crossSection", ParamValue::Enum("CONIC".into()));
        p.set("nonCircularRadius", expr("4.5 mm"));
        p.set("rho", expr("0.5"));
    });
    let r = s.ok();
    let body = &r.context.bodies[0].shape;
    assert!(body.is_valid());
    assert_eq!(body.count(noshape_kernel::ShapeType::Solid), 1);
    assert_eq!(body.faces().len(), 3);
    assert!(body.faces().iter().all(|f| f.area().unwrap() > 1e-4), "a sliver");
    let removed = (before - volume(&r, 0)) * 1e9;
    assert!(removed > 100.0 && removed < 200.0, "removed {removed} mm³ (live 166.9 from its handle)");
}

/// c2-rings-loft's Fillet 1 and Chamfer 1 with Extrude 1 9.6 mm deep, its ring as built (live's numbers): R2 on the
/// bore's two closed rims where the slanted sides cut it, the sides 1 mm apart at the bottom: one round per rim, the two
/// meeting there, and the bore one face (OCCT made three pieces of each round and kept more of the bore).
#[test]
fn ring_rims_round_one_face_each_where_they_meet_at_the_bottom() {
    let ellipses = |r: &RegenResult, minor_mm: f64| -> Vec<Reference> {
        let b = &r.context.bodies[0];
        b.shape
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.edge_info().unwrap().curve, noshape_kernel::Curve::Ellipse { minor_radius, .. } if near(minor_radius, mm(minor_mm), 1e-6)))
            .map(|(i, _)| Reference::Edge((*b.edges[i]).clone()))
            .collect()
    };
    let brep = include_str!("data/rings-loft-ring-9_6.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let rims = ellipses(&r, 10.25);
    assert_eq!(rims.len(), 2);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(rims));
        p.set("radius", expr("2 mm"));
    });
    let r = s.ok();
    let arcs = ellipses(&r, 3.137394);
    assert_eq!(arcs.len(), 4);
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(arcs));
        p.set("width", expr("1 mm"));
    });
    let r = s.ok();
    let body = &r.context.bodies[0].shape;
    assert!(body.is_valid());
    let faces = body.faces();
    let areas = |pick: &dyn Fn(&noshape_kernel::Surface) -> bool| -> Vec<f64> { faces.iter().filter(|f| f.face_surface().is_ok_and(|s| pick(&s))).map(|f| f.area().unwrap() * 1e6).collect() };
    let bore = areas(&|s| matches!(s, noshape_kernel::Surface::Cylinder { radius, .. } if near(*radius, mm(10.25), 1e-6)));
    let (rounds, chamfers): (Vec<f64>, Vec<f64>) = areas(&|s| matches!(s, noshape_kernel::Surface::BSpline { .. })).into_iter().partition(|a| *a > 100.0);
    assert_eq!(faces.len(), 17);
    assert!(bore.len() == 1 && (bore[0] - 153.624).abs() < 0.01, "bore {bore:?} (live 153.624)");
    assert!(rounds.len() == 2 && rounds.iter().all(|a| (a - 171.817).abs() < 0.01), "rounds {rounds:?} (live 171.817)");
    assert!(chamfers.len() == 4 && chamfers.iter().all(|a| (a - 9.797).abs() < 0.01), "chamfers {chamfers:?} (live 9.797)");
}

/// c2-rings-loft's Chamfer 1 after the "Extruded ring" Ø20.5 -> 21.32 edit (live bool rings-shell-edit-1123): Fillet 1's
/// rounds now cross the strips of side beside the notch arcs, so each arc is two pieces with a round's edge between,
/// and the 1 mm chamfers of the pieces overlap there: live fails "Overlapping chamfers." and the ring stays as it was
/// (13 faces), which is all Shell 1 then gets.
#[test]
fn notch_arc_chamfers_that_overlap_fail_as_live() {
    let brep = include_str!("data/rings-loft-ring-21_32.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let before = volume(&r, 0);
    let arcs: Vec<Reference> = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.edge_info().unwrap().curve, noshape_kernel::Curve::Ellipse { minor_radius, .. } if near(minor_radius, mm(3.070296), 1e-6)))
        .map(|(i, _)| Reference::Edge((*b.edges[i]).clone()))
        .collect();
    assert_eq!((b.shape.faces().len(), arcs.len()), (13, 8));
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(arcs));
        p.set("width", expr("1 mm"));
    });
    let (status, message) = s.last_status();
    assert_eq!((status, message.as_str()), (FeatureStatus::Error, "Overlapping chamfers."));
    let r = s.regen();
    assert_eq!(r.context.bodies[0].shape.faces().len(), 13);
    assert!((volume(&r, 0) - before).abs() < 1e-15, "{} mm³, before {}", volume(&r, 0) * 1e9, before * 1e9);
}

/// A helical sweep cut into a cylinder: (the rod, the groove's helix over `turns` from the rod's base circle, the
/// regenerated result). The groove starts below the base (it opens there) and ends inside the rod.
fn helical_cut(outer: f64, inner: Option<f64>, profile: &[(f64, f64)], turns: &str, height: &str) -> (Studio, RegenResult) {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(outer));
    if let Some(r) = inner {
        sk.add_circle(DVec2::ZERO, mm(r));
    }
    let rod = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    // (A tube: the ring between the circles, the smaller region.)
    let region = if inner.is_some() {
        let r = s.regen();
        let sk = r.display.sketches.iter().find(|x| x.feature == rod).expect("sketch");
        let key = sk.regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).expect("region").key.clone();
        Reference::SketchRegion { sketch: rod, key }
    } else {
        s.region(rod)
    };
    s.add("extrude", |p| {
        p.set("entities", q(region));
        p.set("depth", expr("40 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let ring = sk.add_circle(DVec2::ZERO, mm(outer));
    let base = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let (turns, height) = (turns.to_string(), height.to_string());
    s.add("helix", move |p| {
        p.set("axisType", en("CIRCLE"));
        p.set("edge", q(Reference::SketchEntity { sketch: base, entity: ring.0 }));
        p.set("pathType", en("TURNS"));
        p.set("revolutions", expr(&turns));
        p.set("height", expr(&height));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, profile, true);
    let groove = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let groove = s.region(groove);
    let r = s.ok();
    let helix = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| Reference::Body(b.id.clone())).expect("the helix");
    s.add("sweep", move |p| {
        p.set("profiles", q(groove));
        p.set("path", q(helix));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    (s, r)
}

/// The faces of radius `radius` mm a part's cylinder became (its pieces) and the faces shown (pieces of one face once).
fn strips(r: &RegenResult, radius: f64) -> (Vec<usize>, usize) {
    let b = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
    let faces = b.shape.faces();
    let pieces = (0..faces.len()).filter(|&i| matches!(faces[i].face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius: x, .. }) if near(x, mm(radius), 1e-9))).collect();
    (pieces, b.shape.shown_topology().unwrap().face_count())
}

/// A threaded rod (live c2-helical-sweep's Sweep 1: one helical strip of its cylinder): the V groove cut along
/// a 10-turn helix leaves the rod's cylinder a strip OCCT splits at its seam every turn; it is one face, as live's:
/// shown, named, found, measured and listed as one, and its reference still finds it after the rod changes.
#[test]
fn a_threaded_rods_helical_strip_is_one_face() {
    let (mut s, r) = helical_cut(10.0, None, &[(10.8, -0.8), (8.8, 0.0), (10.8, 0.8)], "10", "25 mm");
    let (pieces, shown) = strips(&r, 10.0);
    assert!(pieces.len() > 5, "OCCT's pieces: {pieces:?}");
    // Top, bottom, the strip, the groove's two flanks, its start (the profile half above the base) and its end.
    assert_eq!(shown, 7);
    let b = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
    assert!(pieces.iter().all(|&i| std::sync::Arc::ptr_eq(&b.faces[i], &b.faces[pieces[0]])), "one name");
    let strip = Reference::Face((*b.faces[pieces[0]]).clone());
    let Reference::Face(n) = &strip else { unreachable!() };
    assert_eq!(b.find_faces(n), pieces);
    // Kept in the result store and read back (a reopen, an edit after one): still one name, found whole.
    let back = noshape_model::regen::persist::decode(&noshape_model::regen::persist::encode(&r.context).unwrap()).unwrap();
    let kept = back.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
    assert!(pieces.iter().all(|&i| std::sync::Arc::ptr_eq(&kept.faces[i], &kept.faces[pieces[0]])), "one name read back");
    assert_eq!(kept.find_faces(n), pieces);
    assert_eq!(kept.faces, b.faces);
    let total: f64 = pieces.iter().map(|&i| b.shape.faces()[i].area().unwrap()).sum();
    let m = noshape_model::regen::measure::measure(&r.context, std::slice::from_ref(&strip));
    assert!(m.iter().any(|(l, x)| l == "Area" && matches!(x, noshape_model::regen::measure::Measurement::Area(a) if near(*a, total, 1e-12))), "{m:?}");
    // Persistent: the rod 45 mm tall, the strip's reference still all of its pieces.
    let rod = s.ps.features.iter().position(|f| f.type_id == "extrude").unwrap();
    s.ps.features[rod].params.set("depth", expr("45 mm"));
    let r = s.ok();
    let b = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
    let (pieces, shown) = strips(&r, 10.0);
    assert_eq!(shown, 7);
    assert_eq!(b.find_faces(n), pieces);
}

/// A coil spring cut from a tube by a slot swept along a helix through its wall: the tube's outer and inner cylinders
/// each one helical strip, one face each.
#[test]
fn a_coil_springs_helical_strips_are_one_face_each() {
    let (_, r) = helical_cut(10.0, Some(8.0), &[(7.5, -0.6), (10.5, -0.6), (10.5, 0.6), (7.5, 0.6)], "8", "30 mm");
    for radius in [10.0, 8.0] {
        let (pieces, _) = strips(&r, radius);
        assert!(pieces.len() > 4, "R {radius}: OCCT's pieces {pieces:?}");
        let b = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        assert!(pieces.iter().all(|&i| std::sync::Arc::ptr_eq(&b.faces[i], &b.faces[pieces[0]])), "R {radius}: one name");
    }
    // The strips, the slot's two sides, its two walls, its end, the top and bottom: each once.
    let (_, shown) = strips(&r, 10.0);
    assert_eq!(shown, 8);
}

/// cf-surface-pattern's Fillet 1 on its Part 5 as imported (live 2202 / 2227): R 2.54 on the ellipse where the slanted
/// top meets the nose's cylinder. Its ends run on tangentially into the side edges, which live leaves out (a picked
/// face's edges aren't propagated; with the edge picked and propagation off the same): the round runs straight on
/// past each end between the side plane and the top's plane (a cylinder) until the sweep below trims it.
#[test]
fn a_rounded_arc_runs_straight_on_past_its_ends_as_live() {
    let counts = |r: &RegenResult| {
        let s = &r.context.bodies[0].shape;
        let shown = s.shown_topology().unwrap();
        (s.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count())
    };
    for pick_face in [true, false] {
        let brep = include_str!("data/surface-pattern-part5.brep").to_string();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        assert_eq!(counts(&r), (7, 13, 8));
        let b = &r.context.bodies[0];
        let ellipse = b.shape.edges().iter().position(|e| matches!(e.edge_info().unwrap().curve, noshape_kernel::Curve::Ellipse { .. })).expect("the ellipse");
        let ef = b.shape.edge_faces().unwrap();
        let faces = b.shape.faces();
        let top = ef[ellipse].iter().map(|&f| f as usize).find(|&f| faces[f].face_plane().unwrap().is_some()).expect("the top");
        let pick = if pick_face { Reference::Face((*b.faces[top]).clone()) } else { Reference::Edge((*b.edges[ellipse]).clone()) };
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![pick]));
            p.set("radius", expr("0.1 in"));
            p.set("tangentPropagation", ParamValue::Bool(pick_face));
        });
        let r = s.ok();
        assert_eq!(counts(&r), (10, 22, 14));
        let v = volume(&r, 0) * 1e9;
        assert!((2882.48..2885.36).contains(&v), "{v} (live 2883.9207)");
        // The run-on rounds: cylinders R 2.54 along the side planes.
        let runs = r.context.bodies[0].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if near(radius, mm(2.54), 1e-9))).count();
        assert_eq!(runs, 2);
    }
}

/// cf-snap-hook's Fillet 5 on its case as Fillet 4 leaves it (live's: the bosses' R5 rounds are tori running from
/// their caps down to the floor): R1 on the four circles where those tori meet the floor. Each round is one torus (live
/// adds 4 faces), not OCCT's sixteen B-spline pieces an edge, which Shell 1 then took 27 s over.
#[test]
fn rounds_where_boss_tori_meet_the_floor_are_tori_as_live() {
    let brep = include_str!("data/snap-hook-case.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    assert_eq!(b.shape.faces().len(), 26);
    let ef = b.shape.edge_faces().unwrap();
    let faces = b.shape.faces();
    // The circles between a boss's torus (its axis inside its tube) and the floor plane.
    let feet: Vec<Reference> = (0..ef.len())
        .filter(|&e| {
            let kinds: Vec<_> = ef[e].iter().map(|&f| faces[f as usize].face_surface().unwrap()).collect();
            kinds.len() == 2 && kinds.iter().any(|k| matches!(k, noshape_kernel::Surface::Torus { major_radius, minor_radius, .. } if major_radius < minor_radius)) && kinds.iter().any(|k| matches!(k, noshape_kernel::Surface::Plane(p) if p.origin.z.abs() < 1e-9 && p.normal.z.abs() > 1.0 - 1e-9))
        })
        .map(|e| Reference::Edge((*b.edges[e]).clone()))
        .collect();
    assert_eq!(feet.len(), 4);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(feet));
        p.set("radius", expr("1 mm"));
        p.set("allowEdgeOverflow", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid());
    assert_eq!(shape.faces().len(), 30);
    let v = volume(&r, 0) * 1e9;
    assert!((401925.0..401926.7).contains(&v), "{v} (live 401925.861)");
    let rounds = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { minor_radius, .. }) if near(minor_radius, mm(1.0), 1e-9))).count();
    assert_eq!(rounds, 4);
}

/// R2 round 1 mm bosses standing into the R3 round between a plate and its wall, the plate's side 6 mm off their axis
/// (as c2-impeller-loft's Fillet Bohrungssitz Ansaugflasch): the ball rolls over the boss's rim. Where the wall's round stays
/// below the rim, it rolls on that round too; where it rises over the rim, the torus runs on into it. Volumes integrated apart.
#[test]
fn rounds_of_bosses_standing_into_a_round_roll_over_their_rims() {
    use noshape_kernel as k;
    // (With its bore's rim picked too, that round's ring gone from it: 17.242 mm³. With the rim of a mushroom,
    // where the ball meets the plate: the fillet fails as all the picks together do, the boss's own round not kept.)
    for (off, fill, faces, bore) in [(2.3_f64, 21.645, [1, 1], 0.0), (0.3, 11.66, [1, 0], 0.0), (2.3, 21.645 - 17.242, [2, 1], 2.75), (2.3, 0.0, [0, 0], 0.0)] {
        let wall = -4.75 - off;
        let at = |y: f64, z: f64| DVec3::new(mm(-20.0), mm(y), mm(z));
        let mid = 3.0 - 3.0 * (0.5_f64).sqrt();
        let lines = [at(wall, 3.0), at(wall, 8.0), at(-20.0, 8.0), at(-20.0, -4.0), at(6.0, -4.0), at(6.0, 0.0), at(wall + 3.0, 0.0)];
        let mut edges: Vec<k::Shape> = lines.windows(2).map(|p| k::make_line(p[0], p[1]).unwrap()).collect();
        edges.push(k::make_arc_3pts(at(wall + 3.0, 0.0), at(wall + mid, mid), at(wall, 3.0)).unwrap());
        let block = k::extrude(&k::make_face_from_wire(&k::make_wire(&edges).unwrap(), true).unwrap(), DVec3::X * mm(40.0)).unwrap().shape;
        let boss = k::make_cylinder(&k::Plane::from_normal(DVec3::Z * mm(-2.0), DVec3::Z), mm(4.75), mm(3.0), 2.0 * PI).unwrap();
        let mut part = k::fuse(&block, &boss).unwrap().shape;
        let bored = bore > 0.0;
        if bored {
            let bore = k::make_cylinder(&k::Plane::from_normal(DVec3::Z * mm(-5.0), DVec3::Z), mm(bore), mm(8.0), 2.0 * PI).unwrap();
            part = k::cut(&part, &bore).unwrap().shape;
        }
        let mushroom = fill == 0.0;
        if mushroom {
            let cone = k::make_cone(&k::Plane::from_normal(DVec3::new(mm(14.0), mm(1.0), 0.0), DVec3::Z), mm(1.0), mm(3.0), mm(3.0), 2.0 * PI).unwrap();
            part = k::fuse(&part, &cone).unwrap().shape;
        }
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let (b, before) = (&r.context.bodies[0], volume(&r, 0) * 1e9);
        let on_plate = |e: &k::Shape| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Circle { radius, .. } if near(radius, mm(4.75), 1e-9)) && near(i.start.z, 0.0, 1e-9) && near(i.end.z, 0.0, 1e-9));
        let edges = b.shape.edges();
        let on_bore = |e: &k::Shape| bored && e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Circle { radius, .. } if near(radius, mm(bore), 1e-9)) && near(i.start.z, mm(1.0), 1e-9));
        let on_cap = |e: &k::Shape| mushroom && e.edge_info().is_ok_and(|i| near(i.start.z, mm(3.0), 1e-9) && near(i.end.z, mm(3.0), 1e-9) && i.start.x > mm(10.0) && i.start.x < mm(18.0));
        let picks: Vec<Reference> = (0..edges.len()).filter(|&i| on_plate(&edges[i]) || on_bore(&edges[i]) || on_cap(&edges[i])).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
        assert!(!picks.is_empty());
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr("2 mm"));
            p.set("tangentPropagation", ParamValue::Bool(true));
            p.set("allowEdgeOverflow", ParamValue::Bool(false));
        });
        if mushroom {
            let r = s.regen();
            let st = r.display.features.last().unwrap();
            assert_eq!((st.status, st.message.as_deref(), st.error_refs.len()), (FeatureStatus::Error, Some("Unfilleted edge overlapped by fillet."), 0));
            assert!((volume(&r, 0) * 1e9 - before).abs() < 1e-6);
            continue;
        }
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid());
        let added = volume(&r, 0) * 1e9 - before;
        assert!((added - fill).abs() < 0.05, "{off}: {added} ({fill})");
        let count = |f: &dyn Fn(&k::Surface) -> bool| shape.faces().iter().filter(|x| x.face_surface().is_ok_and(|s| f(&s))).count();
        let kinds = [count(&|s| matches!(s, k::Surface::Torus { .. })), count(&|s| matches!(s, k::Surface::BSpline { .. }))];
        assert_eq!(kinds, faces, "{off}");
    }
}

/// A R30 tube on a plate, a boss at 60, 180 and 300 deg about it `d` from its axis, revolved from `profile` (radius from its
/// own axis, height); then R0.8 where the tube meets the plate and the bosses. What the round adds (mm3) and the part.
fn round_a_tube_among_bosses(d: f64, profile: &[(f64, f64)], arc: [(f64, f64); 3]) -> (f64, noshape_kernel::Shape) {
    use noshape_kernel as k;
    let at = |(x, z): (f64, f64)| DVec3::new(mm(d + x), 0.0, mm(z));
    let mut edges: Vec<k::Shape> = profile.windows(2).map(|p| k::make_line(at(p[0]), at(p[1])).unwrap()).collect();
    edges.push(k::make_arc_3pts(at(arc[0]), at(arc[1]), at(arc[2])).unwrap());
    let face = k::make_face_from_wire(&k::make_wire(&edges).unwrap(), true).unwrap();
    let boss = k::revolve(&face, at((0.0, 0.0)), DVec3::Z, 2.0 * PI).unwrap().shape;
    let up = |z: f64| k::Plane::from_normal(DVec3::Z * mm(z), DVec3::Z);
    let mut part = k::make_cylinder(&up(-5.0), mm(60.0), mm(5.0), 2.0 * PI).unwrap();
    for i in 0..3 {
        let turn = k::Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Z, angle: f64::from(2 * i + 1) * PI / 3.0 };
        part = k::fuse(&part, &boss.transformed(&turn).unwrap()).unwrap().shape;
    }
    part = k::fuse(&part, &k::make_cylinder(&up(-2.0), mm(30.0), mm(42.0), 2.0 * PI).unwrap()).unwrap().shape;
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let before = b.shape.clone();
    let edges = b.shape.edges();
    let foot = |p: DVec3| near(p.truncate().length(), mm(30.0), 1e-7) && p.z < mm(3.0);
    let picks: Vec<Reference> = (0..edges.len())
        .filter(|&i| edges[i].edge_info().is_ok_and(|e| foot(e.start) && foot(e.end)))
        .map(|i| Reference::Edge((*b.edges[i]).clone()))
        .collect();
    // (The tube's seam splits one of the plate's three.)
    assert_eq!(picks.len(), 7);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("0.8 mm"));
        p.set("tangentPropagation", ParamValue::Bool(true));
        p.set("allowEdgeOverflow", ParamValue::Bool(false));
    });
    let r = s.ok();
    let after = r.context.bodies[0].shape.clone();
    (k::volume_change(&before, &after).unwrap() * 1e9, after)
}

/// How far (mm) `shape` lies at most from the arcs of the R0.8 ball between [`round_a_tube_among_bosses`]' tube and a boss's
/// R5 round about a circle of radius `big`, held on the boss's rim (its radius and height) where its contact would pass that.
fn off_the_ball(shape: &noshape_kernel::Shape, d: f64, big: f64, rim: (f64, f64)) -> f64 {
    let axis = DVec2::new(d, 0.0);
    let turn = glam::DQuat::from_rotation_z(PI / 3.0);
    // (From the middle of the boss to where the ball touches the plate: a point every fifteenth.)
    let last = ((30.8 * 30.8 + d * d - big * big) / (2.0 * 30.8 * d)).acos();
    let mut worst = 0.0_f64;
    for i in 0..15 {
        let c = DVec2::from_angle(last * f64::from(i) / 15.0) * 30.8;
        let (out, q) = ((c - axis).normalize(), (c - axis).length());
        let on_rim = big - (big - q) * (5.0 / 4.2) < rim.0;
        let z = if on_rim { rim.1 + (0.64 - (q - rim.0).powi(2)).sqrt() } else { 5.0 - (4.2_f64.powi(2) - (big - q).powi(2)).sqrt() };
        let (ball, ring) = (c.extend(z), (axis + out * big).extend(5.0));
        let floor = if on_rim { (axis + out * rim.0).extend(rim.1) } else { ring + (ball - ring) * (5.0 / 4.2) };
        let wall = (c * (30.0 / 30.8)).extend(z);
        for w in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let p = ball + (floor - ball).lerp(wall - ball, w).normalize() * 0.8;
            let v = noshape_kernel::make_vertex(turn * p * 1e-3).unwrap();
            worst = worst.max(noshape_kernel::distance(shape, &v).unwrap().distance * 1e3);
        }
    }
    worst
}

/// The bosses' R5 rounds run into the tube (as c2-impeller-loft's Fillet Flansch zum Stroemungskanal): the ball climbs them,
/// tangent to both. The volume integrated apart.
#[test]
fn a_round_of_a_tube_on_a_plate_runs_over_the_bosses_rounds() {
    let mid = 5.0 * (0.5_f64).sqrt();
    let profile = [(4.0, 5.0), (4.0, 12.0), (0.0, 12.0), (0.0, -2.0), (9.0, -2.0), (9.0, 0.0)];
    let (added, shape) = round_a_tube_among_bosses(36.5, &profile, [(9.0, 0.0), (9.0 - mid, 5.0 - mid), (4.0, 5.0)]);
    assert!(shape.is_valid());
    // (The volumes themselves come to 1e-7 of the part's 170000 mm3.)
    assert!((added - 35.639).abs() < 0.035, "{added}");
    let off = off_the_ball(&shape, 36.5, 9.0, (4.0, 5.0));
    assert!(off < 5e-4, "{off} mm off the ball");
    // Before: the plate, its rim and bottom, three rounds, walls and tops, the tube and its top; then a round an edge.
    assert_eq!(shape.faces().len(), 21);
}

/// The bosses cut off below by a flat seat, a sharp rim round it: past the rim the ball holds on it, tangent to the tube
/// alone (live c2-impeller-loft's #43 adds 33.75 mm3, so integrated 33.759). The volume integrated apart.
#[test]
fn a_round_of_a_tube_on_a_plate_holds_on_the_bosses_seats_rims() {
    let height = |x: f64| 5.0 - (25.0 - (8.0 - x) * (8.0 - x)).sqrt();
    let rim = (4.5, height(4.5));
    let profile = [rim, (0.0, rim.1), (0.0, -2.0), (8.0, -2.0), (8.0, 0.0)];
    let (added, shape) = round_a_tube_among_bosses(35.0, &profile, [(8.0, 0.0), (6.0, height(6.0)), rim]);
    assert!(shape.is_valid());
    assert!((added - 31.8266).abs() < 0.035, "{added}");
    let off = off_the_ball(&shape, 35.0, 8.0, rim);
    assert!(off < 5e-4, "{off} mm off the ball");
}

/// R3 between a plate and a spout under it: a tube that opens in a bell into an ellipsoid's side, round its nose and back (as
/// c2-impeller-loft's Fillet Ansaugflansch zum Gehaeuse): the ball rolls round the whole run, past a flat cut off the
/// nose. The spout is round about its axis in the plate's face, so the volume is integrated apart, from the balls' reach.
#[test]
fn a_round_along_a_tube_its_transition_and_a_free_form_wall_goes_round_the_nose() {
    use noshape_kernel as k;
    let (a, joint, centre) = (30.0_f64, 19.4_f64, 25.0_f64);
    let start = (5.0 - centre) / a;
    let b = joint / (1.0 - start * start).sqrt();
    let nose = centre + a;
    let levels: Vec<f64> = (0..=16).map(|i| f64::from(i) * -0.5).collect();
    let spline = |p: &[DVec3]| k::make_interpolated_spline(p, &[], false).unwrap();
    // The spout's outline at each level from x 5 round the nose.
    let wall = |z: f64| {
        let small = (1.0 - z * z / (b * b)).sqrt();
        let turn = (start / small).acos();
        let at = |t: f64| DVec3::new(mm(centre + a * small * (turn * t).cos()), mm(b * small * (turn * t).sin()), mm(z));
        let p: Vec<DVec3> = (0..=40).map(|i| at(1.0 - f64::from(i) / 20.0)).collect();
        k::make_wire(&[spline(&p), k::make_line(p[40], p[0]).unwrap()]).unwrap()
    };
    let starts: Vec<DVec3> = levels.iter().map(|&z| DVec3::new(mm(5.0), mm((joint * joint - z * z).sqrt()), mm(z))).collect();
    let spout = k::loft_tool(&levels.iter().map(|&z| wall(z)).collect::<Vec<_>>(), false, &starts, true).unwrap().shape;
    let end = k::Plane::new(DVec3::new(mm(-40.0), 0.0, 0.0), DVec3::X, -DVec3::Z);
    let slab = k::make_box_corners(DVec3::new(mm(-40.0), mm(-20.0), mm(-8.0)), DVec3::new(mm(5.0), mm(20.0), 0.0)).unwrap();
    let below = |x: &k::Shape| k::common(x, &slab).unwrap().shape;
    let tube = below(&k::make_cylinder(&end, mm(12.0), mm(40.0), 2.0 * PI).unwrap());
    // The transition: a bell from the tube's own direction.
    let up = |x: f64, y: f64| DVec3::new(mm(x), 0.0, mm(y));
    let bell = k::make_bspline(&[up(0.0, 12.0), up(1.4, 12.0), up(3.9, 15.0), up(5.0, joint)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let line = |a: DVec3, b: DVec3| k::make_line(a, b).unwrap();
    let profile = k::make_wire(&[bell, line(up(5.0, joint), up(5.0, 0.0)), line(up(5.0, 0.0), up(0.0, 0.0)), line(up(0.0, 0.0), up(0.0, 12.0))]).unwrap();
    let transition = below(&k::revolve(&k::make_face_from_wire(&profile, true).unwrap(), DVec3::ZERO, DVec3::X, 2.0 * PI).unwrap().shape);
    let off = k::make_box_corners(DVec3::new(mm(nose - 0.1), mm(-5.0), mm(-9.0)), DVec3::new(mm(nose + 5.0), mm(5.0), 0.0)).unwrap();
    let side = k::cut(&spout, &off).unwrap().shape;
    let plate = k::make_box_corners(DVec3::new(mm(-40.0), mm(-35.0), 0.0), DVec3::new(mm(80.0), mm(35.0), mm(6.0))).unwrap();
    let part = [transition, side, plate].iter().fold(tube, |a, b| k::fuse(&a, b).unwrap().shape);
    assert!(part.is_valid());
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let (b, before) = (&r.context.bodies[0], volume(&r, 0) * 1e9);
    // The spout's edges on the plate, not its far end's.
    let edges = b.shape.edges();
    let on_plate = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.max.z.abs() < 1e-7 && x.min.z.abs() < 1e-7 && x.max.y.abs().max(x.min.y.abs()) < mm(34.0) && x.max.x > mm(-39.0));
    let picks: Vec<Reference> = (0..edges.len()).filter(|&i| on_plate(&edges[i])).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
    assert_eq!(picks.len(), 7);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("3 mm"));
        p.set("tangentPropagation", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
    let added = volume(&r, 0) * 1e9 - before;
    // (The ball's reach is 360.04 mm³; the patches where the bell leaves the tube fill a little less.)
    assert!((357.0..360.1).contains(&added), "{added}");
}

/// A boss's foot 1 mm from a plate's side, R3 round it (live overedge-1227): with Allow edge overflow the side, carried on
/// up in its own plane, trims the round.
#[test]
fn a_foots_round_past_a_plates_edge_is_trimmed_by_its_side() {
    use noshape_kernel as k;
    let plate = k::make_box_corners(DVec3::new(0.0, 0.0, -10.0) * 1e-3, DVec3::new(40.0, 40.0, 0.0) * 1e-3).unwrap();
    let axis = k::Plane::new(DVec3::new(9.0, 20.0, 0.0) * 1e-3, DVec3::Z, DVec3::X);
    let part = k::fuse(&plate, &k::make_cylinder(&axis, mm(8.0), mm(12.0), 2.0 * PI).unwrap()).unwrap().shape;
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let foot = b.shape.edges().iter().position(|e| e.bounding_box(true).is_ok_and(|x| x.max.z.abs() < 1e-6 && x.min.z.abs() < 1e-6 && (x.max.x - x.min.x - mm(16.0)).abs() < 1e-5)).unwrap();
    let pick = Reference::Edge((*b.edges[foot]).clone());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![pick]));
        p.set("radius", expr("3 mm"));
        p.set("allowEdgeOverflow", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
    let v = shape.volume().unwrap() * 1e9;
    assert!((v - 18515.2532).abs() < 0.1, "{v} mm3");
    let at_side = |f: &k::Shape| f.bounding_box(true).is_ok_and(|x| x.max.x < 1e-6);
    let sides: Vec<f64> = shape.faces().iter().filter(|f| at_side(f)).map(|f| f.area().unwrap() * 1e6).collect();
    assert!(sides.len() == 1 && (sides[0] - 404.8248).abs() < 0.01, "{sides:?}");
    assert_eq!((shape.faces().len(), shape.shown_topology().unwrap().edge_count()), (9, 17));
}

/// The same without Allow edge overflow (live overedge-1227): the side stays as it is and the ball rolls over its edge, one
/// more round face between the two points where the first one's edge meets it.
#[test]
fn a_foots_round_rolls_over_a_plates_edge_without_overflow() {
    use noshape_kernel as k;
    let plate = k::make_box_corners(DVec3::new(0.0, 0.0, -10.0) * 1e-3, DVec3::new(40.0, 40.0, 0.0) * 1e-3).unwrap();
    let axis = k::Plane::new(DVec3::new(9.0, 20.0, 0.0) * 1e-3, DVec3::Z, DVec3::X);
    let part = k::fuse(&plate, &k::make_cylinder(&axis, mm(8.0), mm(12.0), 2.0 * PI).unwrap()).unwrap().shape;
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let level = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.max.z.abs() < 1e-6 && x.min.z.abs() < 1e-6 && (x.max.x - x.min.x - mm(16.0)).abs() < 1e-5);
    let pick = Reference::Edge((*b.edges[b.shape.edges().iter().position(level).unwrap()]).clone());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![pick]));
        p.set("radius", expr("3 mm"));
        p.set("allowEdgeOverflow", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
    let v = shape.volume().unwrap() * 1e9;
    assert!((v - 18509.8110).abs() < 0.02, "{v} mm3");
    let areas: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
    for round in [216.6691, 34.5972] {
        assert!(areas.iter().any(|a| (a - round).abs() < 3e-3), "{areas:?}, live's round {round}");
    }
    assert_eq!((areas.len(), areas.iter().filter(|a| (**a - 400.0).abs() < 1e-3).count(), shape.shown_topology().unwrap().edge_count()), (10, 4, 20));
}

/// The rim of a lofted post's flat end rounded is one face: OCCT's in metres is cut
/// across at two places a strip wide, each made one corner known to the round's size only (bool 12-28).
#[test]
fn a_lofted_posts_rim_rounds_as_one_face() {
    use noshape_kernel as k;
    let ring = |&(z, a, b, turn): &(f64, f64, f64, f64)| -> Vec<DVec3> { (0..12).map(|i| 2.0 * PI * i as f64 / 12.0 + turn).map(|t| DVec3::new(a * t.cos(), b * t.sin(), z) * 1e-3).collect() };
    let rings: Vec<Vec<DVec3>> = [(0.0, 30.0, 20.0, 0.0), (20.0, 26.0, 17.0, 0.1), (40.0, 18.0, 14.0, 0.2)].iter().map(ring).collect();
    let starts: Vec<DVec3> = rings.iter().map(|r| r[0]).collect();
    let wires: Vec<k::Shape> = rings.iter().map(|r| k::make_wire(&[k::make_interpolated_spline(r, &[], true).unwrap()]).unwrap()).collect();
    let post = k::loft_tool(&wires, false, &starts, true).unwrap().shape;
    let above = k::make_box_corners(DVec3::new(-80.0, -80.0, 25.0) * 1e-3, DVec3::new(80.0, 80.0, 80.0) * 1e-3).unwrap();
    let part = k::cut(&post, &above).unwrap().shape;
    assert!(part.is_valid() && part.faces().len() == 3, "{}", part.faces().len());
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    for radius in ["0.6 mm", "1.2 mm", "2.5 mm"] {
        let brep = brep.clone();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let rim = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.min.z > mm(24.9));
        let pick = Reference::Edge((*b.edges[b.shape.edges().iter().position(rim).unwrap()]).clone());
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![pick]));
            p.set("radius", expr(radius));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
        assert_eq!(shape.faces().len(), 4, "{radius}");
        assert!(shape.max_edge_tolerance() < 1e-5, "{radius}: {} mm", shape.max_edge_tolerance() * 1e3);
    }
}

/// A round or a chamfer deeper than a 1 mm wall opens the hollow behind it (volumes by integral), where OCCT's left the
/// hollow's corner standing out through the new face. One the wall holds leaves the hollow closed.
#[test]
fn a_blend_deeper_than_its_wall_opens_the_hollow() {
    use noshape_kernel as k;
    let block = |a: f64, b: f64, top: f64| k::make_box_corners(DVec3::splat(a) * 1e-3, DVec3::new(b, b, top) * 1e-3).unwrap();
    for (top, kind, size, volume, faces) in [
        (39.0, "fillet", "2 mm", 9128.0 - 34.3363, 13),
        (39.0, "fillet", "8 mm", 8729.3547, 13),
        (39.0, "chamfer", "4 mm", 8884.0, 13),
        (40.0, "fillet", "8 mm", 7684.0 - 394.6785, 12),
        (40.0, "chamfer", "4 mm", 7442.0, 12),
    ] {
        let part = k::cut(&block(0.0, 40.0, 40.0), &block(1.0, 39.0, top)).unwrap().shape;
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let upright = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.max.x.abs() < 1e-6 && x.max.y.abs() < 1e-6 && x.max.z > mm(39.9));
        let pick = Reference::Edge((*b.edges[b.shape.edges().iter().position(upright).unwrap()]).clone());
        s.add(kind, move |p| {
            p.set("entities", ParamValue::Query(vec![pick]));
            p.set(if kind == "fillet" { "radius" } else { "width" }, expr(size));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
        let v = shape.volume().unwrap() * 1e9;
        assert!((v - volume).abs() < 0.01, "{kind} {size}, hollow up to {top}: {v} mm3, by integral {volume}");
        assert_eq!(shape.faces().len(), faces, "{kind} {size}, hollow up to {top}");
    }
}

/// The same foot nearer its round's size from the side, the round only some um past the edge: no lip stands out of the
/// plate's side (DIN 444's M36 eye bolt kept one of 4 um on a Mac, where the sliver wasn't cut off).
#[test]
fn a_foots_round_some_um_past_a_plates_edge_leaves_no_lip() {
    use noshape_kernel as k;
    let mut wrong = Vec::new();
    for past in [0.5, 2.0, 4.0, 10.0, 50.0] {
        let plate = k::make_box_corners(DVec3::new(0.0, 0.0, -10.0) * 1e-3, DVec3::new(40.0, 40.0, 0.0) * 1e-3).unwrap();
        let axis = k::Plane::new(DVec3::new(11.0 - past * 1e-3, 20.0, 0.0) * 1e-3, DVec3::Z, DVec3::X);
        let part = k::fuse(&plate, &k::make_cylinder(&axis, mm(8.0), mm(12.0), 2.0 * PI).unwrap()).unwrap().shape;
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let foot = b.shape.edges().iter().position(|e| e.bounding_box(true).is_ok_and(|x| x.max.z.abs() < 1e-6 && x.min.z.abs() < 1e-6 && (x.max.x - x.min.x - mm(16.0)).abs() < 1e-5)).unwrap();
        let pick = Reference::Edge((*b.edges[foot]).clone());
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![pick]));
            p.set("radius", expr("3 mm"));
            p.set("allowEdgeOverflow", ParamValue::Bool(true));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        let (lip, added) = (-shape.bounding_box(true).unwrap().min.x * 1e6, (shape.volume().unwrap() - part.volume().unwrap()) * 1e9);
        // (The round's whole ring but for the sliver past the side: 105.2156 mm³.)
        if !shape.is_valid() || shape.open_edges().unwrap() != 0 || lip > 0.3 || (added - 105.2156).abs() > 0.1 {
            wrong.push(format!("{past} um past: valid {}, a lip of {lip:.3} um, {added:.4} mm³ added, {} faces", shape.is_valid(), shape.faces().len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A hole cut a hair off the line where a plate's flat top runs into an arc, its rim rounded: the line leaves the rim
/// beside the seam of the hole's wall, and the rounds' cuts end there on that wall. (Live many-rims-hole-1227: two rim
/// edges, 10 faces, 23 edges, 31165.4343 mm3 at -0.04 and 31165.4408 at 0.04.)
#[test]
fn a_holes_rim_split_beside_its_walls_seam_rounds() {
    use noshape_kernel as k;
    let p = |y: f64, z: f64| DVec2::new(mm(y), mm(z));
    let end = 0.1f64.asin();
    let foot = (200.0 * end.sin(), 200.0 * end.cos() - 180.0);
    for off in [-0.04, -0.02, 0.02, 0.04] {
        let mut s = Studio::new();
        let mut outline = noshape_sketch::Sketch::new();
        polyline(&mut outline, &[(0.0, 20.0), (-20.0, 20.0), (-20.0, 0.0), (20.0, 0.0), foot], false);
        outline.add_arc(p(0.0, -180.0), p(foot.0, foot.1), p(0.0, 20.0));
        let mut hole = noshape_sketch::Sketch::new();
        hole.add_circle(p(0.0, off), mm(3.0));
        for (plane, sk, depth, op) in [(DatumPlane::Right, outline, "40 mm", "NEW"), (DatumPlane::Top, hole, "90 mm", "REMOVE")] {
            let sid = s.sketch(Reference::Plane(plane), sk);
            let region = s.region(sid);
            s.add("extrude", move |p| {
                p.set("entities", q(region));
                p.set("depth", expr(depth));
                p.set("symmetric", ParamValue::Bool(true));
                p.set("operationType", en(op));
                p.set("defaultScope", ParamValue::Bool(true));
            });
        }
        let r = s.ok();
        let b = &r.context.bodies[0];
        let rim = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.min.z > mm(19.9) && x.min.x > mm(-3.1) && x.max.x < mm(3.1));
        let picks: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| rim(e)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect();
        assert_eq!(picks.len(), 2, "{off}");
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr("0.7 mm"));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0, "{off}");
        let shown = shape.shown_topology().unwrap();
        assert_eq!((shown.face_count(), shown.edge_count()), (10, 23), "{off}");
        let v = shape.volume().unwrap() * 1e9;
        assert!((v - 31165.4375).abs() < 0.05, "{off}: {v} mm3");
    }
}

/// The whole top face of an L plate with a flush 45° gusset (live gusset-1227): the two foot rounds meet round the
/// gusset's corner in a mitre, and the outline's rounds run over their ends in tori.
#[test]
fn two_foot_rounds_at_a_gussets_corner_meet_in_a_mitre_with_the_whole_face_picked() {
    use noshape_kernel as k;
    type Extruded = (&'static [(f64, f64)], &'static str, &'static str);
    for (whole_face, faces, edges, volume) in [(false, 12, 30, 72758.2148), (true, 18, 43, 72597.3847)] {
        let mut s = Studio::new();
        let outlines: [Extruded; 2] = [
            (&[(0.0, 0.0), (60.0, 0.0), (60.0, 10.0), (10.0, 10.0), (10.0, 50.0), (0.0, 50.0)], "70 mm", "NEW"),
            (&[(10.0, 10.0), (40.0, 10.0), (10.0, 40.0)], "6 mm", "ADD"),
        ];
        for (outline, depth, op) in outlines {
            let mut sk = noshape_sketch::Sketch::new();
            polyline(&mut sk, outline, true);
            let sid = s.sketch(Reference::Plane(DatumPlane::Right), sk);
            let region = s.region(sid);
            s.add("extrude", move |p| {
                p.set("entities", q(region));
                p.set("depth", expr(depth));
                p.set("operationType", en(op));
                p.set("defaultScope", ParamValue::Bool(true));
            });
        }
        let r = s.ok();
        let b = &r.context.bodies[0];
        let near = |p: DVec3, at: [f64; 3]| (p - DVec3::from_array(at) * 1e-3).length() < 1e-6;
        let picks: Vec<Reference> = if whole_face {
            let level = |f: &k::Shape| f.bounding_box(true).is_ok_and(|x| (x.min.z - mm(10.0)).abs() < 1e-6 && (x.max.z - mm(10.0)).abs() < 1e-6);
            b.shape.faces().iter().enumerate().filter(|(_, f)| level(f)).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect()
        } else {
            let foot = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| near((x.min + x.max) * 0.5, [6.0, 25.0, 10.0]) || near((x.min + x.max) * 0.5, [3.0, 40.0, 10.0]));
            b.shape.edges().iter().enumerate().filter(|(_, e)| foot(e)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect()
        };
        assert_eq!(picks.len(), if whole_face { 1 } else { 2 });
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr("3 mm"));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
        let v = shape.volume().unwrap() * 1e9;
        assert!((v - volume).abs() < 0.05, "whole face {whole_face}: {v} mm3");
        assert_eq!((shape.faces().len(), shape.shown_topology().unwrap().edge_count()), (faces, edges), "whole face {whole_face}");
    }
}

/// A pocket's long edge beside a 0.29 mm bevel, 1 mm round, its far end on a wall that leans over it: the round runs past
/// the bevel, trimmed by the pocket's side, and on into the wall, not cut off square in a step before it.
#[test]
fn a_round_past_a_narrow_bevel_ends_on_the_leaning_wall_it_runs_into() {
    use noshape_kernel as k;
    let prism = |points: &[DVec3], by: DVec3| -> k::Shape {
        let at = |i: usize| points[i % points.len()] * 1e-3;
        let sides: Vec<k::Shape> = (0..points.len()).map(|i| k::make_line(at(i), at(i + 1)).unwrap()).collect();
        k::extrude(&k::make_face_from_wire(&k::make_wire(&sides).unwrap(), true).unwrap(), by * 1e-3).unwrap().shape
    };
    let bevel = 1.0 - 0.5f64.sqrt();
    let xz = [(-20.0, 0.0), (20.0, 0.0), (20.0, 10.0 - bevel), (20.0 - bevel, 10.0), (-20.0, 10.0)].map(|(x, z)| DVec3::new(x, -1.0, z));
    let yz = [(-1.0, 0.0), (45.0, 0.0), (35.0, 10.0), (-1.0, 10.0)].map(|(y, z)| DVec3::new(-25.0, y, z));
    let block = [(-30.0, -10.0), (30.0, -10.0), (30.0, 20.0), (-30.0, 20.0)].map(|(x, z)| DVec3::new(x, 0.0, z));
    let pocket = k::common(&prism(&xz, DVec3::Y * 60.0), &prism(&yz, DVec3::X * 50.0)).unwrap().shape;
    let part = k::cut(&prism(&block, DVec3::Y * 60.0), &pocket).unwrap().shape;
    let (v0, n0) = (part.volume().unwrap(), part.faces().len());
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let mid = DVec3::new(20.0 - bevel, 17.5, 10.0) * 1e-3;
    let picks: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.bounding_box(true).is_ok_and(|x| ((x.min + x.max) * 0.5 - mid).length() < 1e-6)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect();
    assert_eq!(picks.len(), 1);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("1 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid());
    // The pocket's corner outside the ball's circle, each point of it as long as the pocket is at its height.
    let (n, left) = (20000, 20.0 - 0.5f64.sqrt());
    let want: f64 = (0..n)
        .map(|i| {
            let (x, dx) = (left + (20.0 - left) * (i as f64 + 0.5) / n as f64, (20.0 - left) / n as f64);
            let (top, arc) = (10.0f64.min(30.0 - bevel - x), 9.0 + (1.0 - (x - left).powi(2)).sqrt());
            (top - arc) * (45.0 - (top + arc) / 2.0) * dx
        })
        .sum();
    let got = (shape.volume().unwrap() - v0) * 1e9;
    assert!((got - want).abs() < 1e-4, "{got} mm3, not {want}");
    assert_eq!(shape.faces().len(), n0, "the bevel gone, a round in its place, no step");
}

/// Thirteen R3 dimples in a lofted body, their rims rounded together (live rims52-1227's part: all 52 in about a second).
/// One rim the fast build declined (a ring starting beside its hole's seam, a tool running all round its hole, a rim
/// left in two edges) sent every rim to OCCT, over the time limit. (FILLET-MANY-RIMS.)
#[test]
fn the_round_rims_of_many_dimples_in_a_lofted_face_build_together() {
    use noshape_kernel as k;
    let ring = |&(x, a, b): &(f64, f64, f64)| -> Vec<DVec3> {
        let on = |v: f64, r: f64| r * v.abs().powf(2.0 / 2.4).copysign(v);
        (0..80).map(|i| PI + 2.0 * PI * i as f64 / 80.0).map(|t| DVec3::new(x, on(t.cos(), a), on(t.sin(), b)) * 1e-3).collect()
    };
    let rings: Vec<Vec<DVec3>> = [(-70.0, 34.0, 22.0), (-25.0, 40.0, 27.0), (25.0, 39.0, 26.0), (70.0, 32.0, 20.0)].iter().map(ring).collect();
    let starts: Vec<DVec3> = rings.iter().map(|r| r[0]).collect();
    let wires: Vec<k::Shape> = rings.iter().map(|r| k::make_wire(&[k::make_interpolated_spline(r, &[], true).unwrap()]).unwrap()).collect();
    let mut part = k::loft_tool(&wires, false, &starts, true).unwrap().shape;
    let dimples = (0..12).map(|i| (-54.0 + 9.0 * (i / 4) as f64, -13.5 + 9.0 * (i % 4) as f64)).chain([(9.0, -4.5)]);
    for (x, y) in dimples {
        let axis = k::Plane::new(DVec3::new(x, y, 17.0) * 1e-3, DVec3::Z, DVec3::NEG_X);
        part = k::cut(&part, &k::make_cylinder(&axis, mm(3.0), mm(23.0), 2.0 * PI).unwrap()).unwrap().shape;
    }
    let part = k::unify_same_domain(&part).unwrap().shape;
    let (v0, n0) = (part.volume().unwrap(), part.faces().len());
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let (edges, ef) = (b.shape.edges(), b.shape.edge_faces().unwrap());
    let rim = |i: usize| ef[i].len() == 2 && edges[i].bounding_box(true).is_ok_and(|x| x.min.z > mm(17.5) && x.max.x - x.min.x < mm(6.5) && x.max.y - x.min.y < mm(6.5));
    let picks: Vec<Reference> = (0..edges.len()).filter(|&i| rim(i)).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
    assert!(picks.len() >= 13, "{}", picks.len());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("0.7 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
    assert_eq!(shape.faces().len(), n0 + 13);
    // (Live's 52 take 117.696 mm³, 2.26 each.)
    let each = (v0 - shape.volume().unwrap()) * 1e9 / 13.0;
    assert!((2.0..2.6).contains(&each), "{each} mm3 a rim");
}

/// A recess, conical or round, from below into the bulging side of a lofted body: OCCT leaves its smooth rim in two edges,
/// which the app shows, and live rounds, as one (live freeform-rim-1228: one closed edge, one round, a face and an edge
/// more). The round's volume is the integral of its section along the ball's path. (LETTERING-CUT-SLOWER.)
#[test]
fn the_round_of_a_recess_in_a_lofted_face_is_one_face() {
    use noshape_kernel as k;
    // Straight sides, and a spline through (-20, 0), (0, -deep) and (20, 0), its ends' derivatives (20, -30) and (20, 30).
    let outline = |z: f64, deep: f64| {
        let at = |x: f64, y: f64| DVec3::new(mm(x), mm(y), mm(z));
        let poles = [at(-20.0, 0.0), at(-50.0 / 3.0, -5.0), at(0.0, 5.0 - 2.0 * deep), at(50.0 / 3.0, -5.0), at(20.0, 0.0)];
        let bulge = k::make_bspline(&poles, None, &[0.0, 0.5, 1.0], &[4, 1, 4], 3, false).unwrap();
        let side = |a: DVec3, b: DVec3| k::make_line(a, b).unwrap();
        k::make_wire(&[bulge, side(poles[4], at(20.0, 20.0)), side(at(20.0, 20.0), at(-20.0, 20.0)), side(at(-20.0, 20.0), poles[0])]).unwrap()
    };
    let wires = [outline(0.0, 8.0), outline(20.0, 12.0), outline(40.0, 8.0)];
    let starts = [0.0, 20.0, 40.0].map(|z| DVec3::new(mm(-20.0), 0.0, mm(z)));
    let body = k::loft_tool(&wires, false, &starts, false).unwrap().shape;
    let foot = k::Plane::new(DVec3::new(0.0, mm(-30.0), mm(20.0)), DVec3::Y, DVec3::X);
    let cone = k::make_cone(&foot, mm(10.5), mm(3.0), mm(30.0), 2.0 * PI).unwrap();
    for (tool, taken) in [(cone, 5.1956), (k::make_cylinder(&foot, mm(6.0), mm(30.0), 2.0 * PI).unwrap(), 9.6994)] {
        let part = k::cut(&body, &tool).unwrap().shape;
        let (v0, n0) = (part.volume().unwrap(), part.faces().len());
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let (faces, ef) = (b.shape.faces(), b.shape.edge_faces().unwrap());
        let wall = |f: &u32| matches!(faces[*f as usize].face_surface(), Ok(k::Surface::Cone { .. } | k::Surface::Cylinder { .. }));
        let lofted = |f: &u32| matches!(faces[*f as usize].face_surface(), Ok(k::Surface::BSpline { .. }));
        let rim: Vec<usize> = (0..ef.len()).filter(|&i| ef[i].iter().any(wall) && ef[i].iter().any(lofted)).collect();
        assert_eq!(rim.len(), 2, "in two pieces");
        assert_eq!(b.edges[rim[0]], b.edges[rim[1]], "shown as one edge");
        let pick = Reference::Edge((*b.edges[rim[0]]).clone());
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![pick]));
            p.set("radius", expr("0.8 mm"));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
        assert_eq!(shape.faces().len(), n0 + 1, "one round");
        let got = (v0 - shape.volume().unwrap()) * 1e9;
        assert!((got - taken).abs() < 0.01, "{got} mm3, not {taken}");
        // Tangent along both its edges.
        let (faces, edges, ef) = (shape.faces(), shape.edges(), shape.edge_faces().unwrap());
        let spline = |f: u32| matches!(faces[f as usize].face_surface(), Ok(k::Surface::BSpline { .. }));
        let of_round = |e: usize| match ef[e][..] {
            [a, b] if a != b => [a, b].iter().any(|&f| spline(f) && faces[f as usize].area().unwrap() < 1e-4),
            _ => false,
        };
        let mut worst: f64 = 0.0;
        for e in (0..edges.len()).filter(|&e| of_round(e)) {
            let i = edges[e].edge_info().unwrap();
            for q in 0..40 {
                let p = edges[e].point_at(i.first_param + (i.last_param - i.first_param) * (q as f64 + 0.5) / 40.0).unwrap();
                let n = [0, 1].map(|j| faces[ef[e][j] as usize].normal_at_point(p).unwrap().normalize());
                let off = n[0].cross(n[1]).length().asin().to_degrees();
                worst = worst.max(off);
            }
        }
        // (Measured 0.0219 degrees on macOS, 0.0433 on Linux.)
        assert!(worst < 0.09, "{worst} degrees");
    }
}

/// A lofted body cut level at z 17.4 and a lofted post out of its side, whose foot comes to 1.5 mm from the cut's sharp
/// edge (live overedge-1227, the free-form part): with Allow edge overflow the cut's plane, carried on, trims the round;
/// without it the plane stays and the round rolls over its edge. (FILLET-R3-REFUSED-SINCE-113.)
#[test]
fn a_lofted_posts_round_past_a_sharp_edge_is_trimmed_by_the_face_there() {
    use noshape_kernel as k;
    // A closed outline |x/a|^n + |y/b|^n = 1 from angle `from` on.
    let outline = |a: f64, b: f64, n: f64, count: usize, from: f64| -> Vec<DVec2> {
        let on = |v: f64, r: f64| r * v.abs().powf(2.0 / n).copysign(v);
        (0..count).map(|i| from + 2.0 * PI * i as f64 / count as f64).map(|t| DVec2::new(on(t.cos(), a), on(t.sin(), b))).collect()
    };
    let loft = |rings: Vec<Vec<DVec3>>| {
        let starts: Vec<DVec3> = rings.iter().map(|r| r[0]).collect();
        let wires: Vec<k::Shape> = rings.iter().map(|r| k::make_wire(&[k::make_interpolated_spline(r, &[], true).unwrap()]).unwrap()).collect();
        k::loft_tool(&wires, false, &starts, true).unwrap().shape
    };
    let body = loft([(-30.0, 34.0, 26.0), (-10.0, 40.0, 30.0), (12.0, 38.0, 31.0), (32.0, 30.0, 24.0)].iter().map(|&(z, a, b)| outline(a, b, 2.4, 16, PI).iter().map(|p| p.extend(z) * 1e-3).collect()).collect());
    let above = k::make_box_corners(DVec3::new(-80.0, -80.0, 17.4) * 1e-3, DVec3::new(80.0, 80.0, 77.4) * 1e-3).unwrap();
    let body = k::cut(&body, &above).unwrap().shape;
    let post = loft([(20.0, 14.4, 12.6), (38.0, 15.3, 13.05), (50.0, 17.1, 14.4), (60.0, 18.0, 14.4)].iter().map(|&(x, a, b)| outline(a, b, 20.0, 80, 0.0).iter().map(|p| DVec3::new(x, p.x + 2.0, p.y + 2.0 + 0.12 * (x - 20.0)) * 1e-3).collect()).collect());
    let part = k::fuse(&body, &post).unwrap().shape;
    assert!(part.is_valid() && part.faces().len() == 5, "{}", part.faces().len());
    let flat = |f: &k::Shape| f.bounding_box(true).is_ok_and(|x| x.min.z > mm(17.399));
    let cut = |s: &k::Shape| s.faces().iter().filter(|f| flat(f)).map(|f| f.area().unwrap() * 1e6).sum::<f64>();
    let before = cut(&part);
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let rounded = |radius: &str, overflow: bool| {
        let brep = brep.clone();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        // The post's foot: neither on the post's end nor on the body's.
        let at_an_end = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.min.x > mm(59.0) || x.max.z < mm(-29.0) || x.min.z > mm(17.3));
        let (edges, ef) = (b.shape.edges(), b.shape.edge_faces().unwrap());
        let picks: Vec<Reference> = (0..edges.len()).filter(|&i| !at_an_end(&edges[i]) && ef[i].len() == 2).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
        assert_eq!(picks.len(), 1);
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr(radius));
            p.set("allowEdgeOverflow", ParamValue::Bool(overflow));
        });
        let r = s.ok();
        let shape = r.context.bodies[0].shape.clone();
        assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
        shape
    };
    let areas = |s: &k::Shape| s.faces().iter().map(|f| f.area().unwrap() * 1e6).collect::<Vec<f64>>();
    // (Live's, in mm²: what the cut gains on its 3606.4196, and the round. At 3 mm a strip of 0.2 mm² may stay by itself.)
    for (radius, gain, round, most) in [("3 mm", 32.8338, 367.4551, 7), ("2 mm", 11.3206, 259.5120, 6)] {
        let shape = rounded(radius, true);
        let gained = cut(&shape) - before;
        assert!((gained - gain).abs() < 0.03 * gain, "{radius}: the cut gained {gained} mm2, live {gain}");
        let areas = areas(&shape);
        assert!(areas.iter().any(|a| (a - round).abs() < 0.01 * round), "{radius}: {areas:?}, live's round {round}");
        assert!((6..=most).contains(&areas.len()), "{radius}: {} faces", areas.len());
    }
    let shape = rounded("3 mm", false);
    let areas = areas(&shape);
    assert!((cut(&shape) - before).abs() < 0.01 && areas.len() == 7, "{areas:?}");
    for round in [313.5252, 65.1861] {
        assert!(areas.iter().any(|a| (a - round).abs() < 0.01 * round), "{areas:?}, live's round {round}");
    }
}

/// A lofted post out of a lofted body's side, its flank nearly level with the body's (149 to 172 degrees along it) and its corners tight:
/// one closed edge between two free-form faces, R3 round it (FILLET-CLOSED-FOOT-NEARLY-LEVEL). The round's tool only touches
/// both faces, so its fuse wove in and out of them and the fillet was refused; and at stations crowded in the corners it
/// strayed 2 mm off them (live overedge-1227: 6 faces, 142.618 mm³ more).
#[test]
fn a_round_where_a_post_leaves_a_lofted_body_nearly_level_follows_the_ball() {
    use noshape_kernel as k;
    // A closed outline |x/a|^n + |y/b|^n = 1 from angle `from` on.
    let outline = |a: f64, b: f64, n: f64, count: usize, from: f64| -> Vec<DVec2> {
        let on = |v: f64, r: f64| r * v.abs().powf(2.0 / n).copysign(v);
        (0..count).map(|i| from + 2.0 * PI * i as f64 / count as f64).map(|t| DVec2::new(on(t.cos(), a), on(t.sin(), b))).collect()
    };
    let loft = |rings: Vec<Vec<DVec3>>| {
        let starts: Vec<DVec3> = rings.iter().map(|r| r[0]).collect();
        let wires: Vec<k::Shape> = rings.iter().map(|r| k::make_wire(&[k::make_interpolated_spline(r, &[], true).unwrap()]).unwrap()).collect();
        k::loft_tool(&wires, false, &starts, true).unwrap().shape
    };
    let body = loft([(-30.0, 34.0, 26.0), (-10.0, 40.0, 30.0), (12.0, 38.0, 31.0), (32.0, 30.0, 24.0)].iter().map(|&(z, a, b)| outline(a, b, 2.4, 16, PI).iter().map(|p| p.extend(z) * 1e-3).collect()).collect());
    let post = loft([(20.0, 14.4, 12.6), (38.0, 15.3, 13.05), (50.0, 17.1, 14.4), (60.0, 18.0, 14.4)].iter().map(|&(x, a, b)| outline(a, b, 20.0, 80, 0.0).iter().map(|p| DVec3::new(x, p.x + 12.5, p.y + 2.0 + 0.12 * (x - 20.0)) * 1e-3).collect()).collect());
    let part = k::fuse(&body, &post).unwrap().shape;
    assert!(part.is_valid() && part.faces().len() == 5, "{}", part.faces().len());
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    // The post's edge on the body: neither on the post's end nor on the body's.
    let at_an_end = |e: &k::Shape| e.bounding_box(true).is_ok_and(|x| x.min.x > mm(59.0) || x.max.z < mm(-29.0) || x.min.z > mm(31.0));
    let edges = b.shape.edges();
    let picks: Vec<Reference> = (0..edges.len()).filter(|&i| !at_an_end(&edges[i]) && b.shape.edge_faces().unwrap()[i].len() == 2).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
    assert_eq!(picks.len(), 1);
    let v0 = volume(&r, 0) * 1e9;
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("3 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.open_edges().unwrap() == 0);
    assert_eq!(shape.faces().len(), 6);
    let more = volume(&r, 0) * 1e9 - v0;
    assert!((more - 142.618).abs() < 0.5, "{more}");
    // The round is the one face off the part: a ball on it at each point touches the body and the post.
    let at = |p: [f32; 3]| DVec3::from(p.map(f64::from));
    let off = |q: DVec3, of: &k::Shape| k::distance(&k::make_vertex(q).unwrap(), of).unwrap().distance * 1e3;
    let meshes = shape.faces().iter().map(|f| k::tessellate(f, 1e-5, 0.1, false).unwrap()).collect::<Vec<_>>();
    let round: Vec<&k::Tessellation> = meshes.iter().filter(|m| m.positions.iter().step_by(5).any(|&p| off(at(p), &part) > 0.01)).collect();
    assert_eq!(round.len(), 1);
    let mut worst = 0.0_f64;
    for (&p, &n) in round[0].positions.iter().zip(&round[0].normals).step_by(7) {
        let centre = at(p) + at(n) * mm(3.0);
        worst = worst.max((off(centre, &body) - 3.0).abs()).max((off(centre, &post) - 3.0).abs());
    }
    assert!(worst < 0.01, "{worst} mm off the ball");
}

/// The round of a Ø12 shaft into a Ø24 ball with flats 14 apart (as live's DIN 444 eye bolts): its R3 ball touches the
/// ball sphere past the flats' edges, so it rolls over them there. The torus ran on past the flats, a bump of 0.2 mm.
#[test]
fn a_round_into_a_ball_with_flats_rolls_over_their_edges() {
    use noshape_kernel as k;
    let (ball, flat, shaft) = (12.0_f64, 7.0_f64, 6.0_f64);
    // (The ball's seam clear of the flats, then through their rims.)
    for seam in [DVec3::X, DVec3::Y] {
        let sphere = k::make_sphere(&k::Plane::new(DVec3::ZERO, DVec3::Z, seam), mm(ball), 2.0 * PI).unwrap();
        let slab = k::make_box_corners(DVec3::new(mm(-20.0), mm(-flat), mm(-20.0)), DVec3::new(mm(20.0), mm(flat), mm(20.0))).unwrap();
        let stem = k::make_cylinder(&k::Plane::from_normal(DVec3::new(0.0, 0.0, mm(-30.0)), DVec3::Z), mm(shaft), mm(30.0), 2.0 * PI).unwrap();
        let part = k::fuse(&k::common(&sphere, &slab).unwrap().shape, &stem).unwrap().shape;
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let neck = mm(-(ball * ball - shaft * shaft).sqrt());
        // (In one piece, or in arcs where the ball's seam meets it.)
        let edges = b.shape.edges();
        let on_neck = |e: &k::Shape| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Circle { radius, .. } if near(radius, mm(shaft), 1e-9)) && near(i.start.z, neck, 1e-9) && near(i.end.z, neck, 1e-9));
        let picks: Vec<Reference> = (0..edges.len()).filter(|&i| on_neck(&edges[i])).map(|i| Reference::Edge((*b.edges[i]).clone())).collect();
        let v0 = volume(&r, 0) * 1e9;
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set("radius", expr("3 mm"));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid());
        // The space a 3 mm ball can't reach, summed apart from the kernel: 14.5258 mm³.
        let added = volume(&r, 0) * 1e9 - v0;
        assert!(near(added, 14.5258, 0.005), "seam {seam}: {added}");
        // Two pieces of the torus, one over each flat's edge; nothing past the flats.
        assert_eq!(shape.faces().len(), b.shape.faces().len() + 4);
        let bb = shape.bounding_box(true).unwrap();
        assert!(near(bb.max.y, mm(flat), 1e-6) && near(bb.min.y, mm(-flat), 1e-6), "{bb:?}");
    }
}

/// A stand-in for a user's dock (AppleWatchDock, "Fis Gecidi R"): a puck pocket (floor 9.8 mm) in a ring wall
/// (r 13.95 / 15.95), a trench (|x| < 5.5, z 2 to 9.9) under the wall, a cable slot (|x| < 3) through it: the wall's
/// underside over the trench is 0.1 above the floor. R 0.8 on the trench's mouth edges.
fn dock_passage() -> (Studio, Vec<Reference>) {
    use noshape_kernel as k;
    let frame = k::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X);
    let disc = k::make_cylinder(&frame, mm(15.95), mm(18.0), 2.0 * PI).unwrap();
    let pocket = k::make_cylinder(&k::Plane::new(DVec3::new(0.0, 0.0, mm(9.8)), DVec3::Z, DVec3::X), mm(13.95), mm(10.0), 2.0 * PI).unwrap();
    let trench = k::make_box_corners(DVec3::new(mm(-5.5), mm(6.45), mm(2.0)), DVec3::new(mm(5.5), mm(20.0), mm(9.9))).unwrap();
    let slot = k::make_box_corners(DVec3::new(mm(-3.0), mm(6.45), mm(9.0)), DVec3::new(mm(3.0), mm(20.0), mm(19.0))).unwrap();
    let mut body = disc;
    for tool in [pocket, trench, slot] {
        body = k::cut(&body, &tool).unwrap().shape;
    }
    let path = std::env::temp_dir().join(format!("dock-passage-{}-{:?}.brep", std::process::id(), std::thread::current().id()));
    k::write_brep(&body, &path).unwrap();
    let brep = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).ok();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let rc = |r: f64, x: f64| DVec3::new(mm(x), (mm(r).powi(2) - mm(x).powi(2)).sqrt(), 0.0);
    // Edges by a point on them: the wall's underside arcs (inner, outer), the inner 0.1 steps, the outer mouth's sides,
    // the trench's far end.
    let mut at = Vec::new();
    for sx in [-1.0, 1.0] {
        at.push(rc(13.95, sx * 4.25) + DVec3::Z * mm(9.9));
        at.push(rc(15.95, sx * 4.25) + DVec3::Z * mm(9.9));
        at.push(rc(13.95, sx * 5.5) + DVec3::Z * mm(9.85));
        at.push(rc(15.95, sx * 5.5) + DVec3::Z * mm(6.0));
        at.push(DVec3::new(mm(sx * 5.5), mm(6.45), mm(6.0)));
    }
    let edges = b.shape.edges();
    let picks: Vec<Reference> = at
        .iter()
        .map(|&p| {
            let v = k::make_vertex(p).unwrap();
            let e = edges.iter().position(|e| k::distance(e, &v).is_ok_and(|d| d.distance < 1e-7)).unwrap_or_else(|| panic!("no edge at {p:?}"));
            Reference::Edge((*b.edges[e]).clone())
        })
        .collect();
    (s, picks)
}

/// The user's fillet: OCCT's corners where the step's rounds meet were 0.5 mm off (vertices with 0.53 mm tolerance
/// overlapping each other: a self-intersecting body on every later feature).
#[test]
fn rounds_over_a_tenth_mm_step_leave_a_valid_body() {
    let (mut s, picks) = dock_passage();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("0.8 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid());
    assert!(!shape.self_intersects());
}

/// cf-snap-hook's Fillet 6 (live 84/160/80 faces/edges/vertices): R10 on the case's lip, a closed tangent loop of eight
/// concave edges (arcs between coaxial drafted walls, one line between planes). OCCT's round of the loop left a 0.1 mm
/// sliver face where each two arcs meet (90 faces): the loop's rounds are built exact instead, a torus an arc, a
/// cylinder the line.
#[test]
fn a_tangent_loop_of_concave_rounds_has_no_slivers_as_live() {
    let brep = include_str!("data/snap-hook-lip.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let counts = |sh: &noshape_kernel::Shape| {
        let t = sh.shown_topology().unwrap();
        (sh.faces().len(), t.edge_count(), t.vertices.iter().filter(|v| **v).count())
    };
    assert_eq!(counts(&b.shape), (76, 144, 72));
    let picks: Vec<Reference> = [93, 96, 98, 100, 102, 104, 106, 107].iter().map(|&e| Reference::Edge((*b.edges[e]).clone())).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("radius", expr("10 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid());
    assert_eq!(counts(shape), (84, 160, 80));
    let r10 = |x: f64| near(x, mm(10.0), 1e-9);
    let kinds: Vec<_> = shape.faces().iter().map(|f| f.face_surface().unwrap()).collect();
    let tori = kinds.iter().filter(|k| matches!(k, noshape_kernel::Surface::Torus { minor_radius, .. } if r10(*minor_radius))).count();
    let cylinders = kinds.iter().filter(|k| matches!(k, noshape_kernel::Surface::Cylinder { radius, .. } if r10(*radius))).count();
    assert_eq!((tori, cylinders), (7, 1));
}

/// A chamfer stopped at its selection (tangent propagation off, the edge running on into an arc) sets back its
/// distance along each face, at a drafted wall's 100° as at 90°: a stadium (lines y = ±5, x −10..10, ends r 5) drafted
/// 10°, 10 high, its top front line chamfered 1 mm.
#[test]
fn a_chamfer_stopped_at_its_selection_sets_back_its_distance_on_a_drafted_wall() {
    let lines_at = |shape: &noshape_kernel::Shape| -> Vec<(DVec3, DVec3)> {
        shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. })).map(|i| (i.start, i.end)).collect()
    };
    let top = mm(10.0);
    // Two distances: 1 and 2 mm, one on each face. Distance and angle: 1 mm at 45° to the reference face, its other
    // distance 1 sin 45° / sin 55° (the top and the drafted wall meet at 80°).
    let da = 45f64.to_radians().sin() / 55f64.to_radians().sin();
    for (extra, sizes) in [
        (vec![("width", expr("1 mm"))], [1.0, 1.0]),
        (vec![("chamferType", en("TWO_OFFSETS")), ("width1", expr("1 mm")), ("width2", expr("2 mm"))], [1.0, 2.0]),
        (vec![("chamferType", en("OFFSET_ANGLE")), ("width", expr("1 mm")), ("angle", expr("45 deg"))], [1.0, da]),
    ] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_line(DVec2::new(mm(-10.0), mm(-5.0)), DVec2::new(mm(10.0), mm(-5.0)));
        sk.add_arc(DVec2::new(mm(10.0), 0.0), DVec2::new(mm(10.0), mm(-5.0)), DVec2::new(mm(10.0), mm(5.0)));
        sk.add_line(DVec2::new(mm(10.0), mm(5.0)), DVec2::new(mm(-10.0), mm(5.0)));
        sk.add_arc(DVec2::new(mm(-10.0), 0.0), DVec2::new(mm(-10.0), mm(5.0)), DVec2::new(mm(-10.0), mm(-5.0)));
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
            p.set("hasDraft", ParamValue::Bool(true));
            p.set("draftAngle", expr("10 deg"));
        });
        let r = s.ok();
        let b = &r.context.bodies[0];
        let front = lines_at(&b.shape).into_iter().find(|(a, c)| (a.z - top).abs() < 1e-9 && (c.z - top).abs() < 1e-9 && a.y < 0.0).unwrap();
        let y0 = front.0.y;
        let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.z - top).abs() < 1e-9 && (i.end.z - top).abs() < 1e-9 && i.start.y < 0.0)).unwrap();
        let edge = Reference::Edge((*b.edges[e]).clone());
        s.add("chamfer", move |p| {
            p.set("entities", q(edge));
            p.set("tangentPropagation", ParamValue::Bool(false));
            for (k, v) in extra {
                p.set(k, v);
            }
        });
        let r = s.ok();
        let lines = lines_at(&r.context.bodies[0].shape);
        // On the top in from the old edge; down the wall along its 10° slope.
        let wall = (DVec3::new(0.0, mm(-5.0), 0.0) - DVec3::new(0.0, y0, top)).normalize();
        let has = |d_top: f64, d_wall: f64| {
            let want_wall = DVec3::new(0.0, y0, top) + wall * mm(d_wall);
            lines.iter().any(|(a, c)| (a.z - top).abs() < 1e-9 && (c.z - top).abs() < 1e-9 && (a.y - (y0 + mm(d_top))).abs() < 1e-7)
                && lines.iter().any(|(a, c)| (a.z - want_wall.z).abs() < 1e-7 && (c.z - want_wall.z).abs() < 1e-7 && (a.y - want_wall.y).abs() < 1e-7)
        };
        assert!(has(sizes[0], sizes[1]) || has(sizes[1], sizes[0]), "{sizes:?}: {lines:?}");
        // It stops at the selection: the back top edge stays.
        assert!(lines.iter().any(|(a, c)| (a.z - top).abs() < 1e-9 && (c.z - top).abs() < 1e-9 && (a.y + y0).abs() < 1e-9), "{sizes:?}: {lines:?}");
    }
}

/// Tangent propagation off stops two distances on several edges too: a stadium's two straight top edges chamfered 1 / 2
/// mm run straight out into its end cylinders, which keep their r 5 arcs on the top (qa's CHAMFER-ASYM-NO-PROPAGATION;
/// OCCT ran the chamfer on round them).
#[test]
fn two_distance_chamfers_on_several_edges_stop_at_the_selection() {
    let top = mm(10.0);
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_line(DVec2::new(mm(-10.0), mm(-5.0)), DVec2::new(mm(10.0), mm(-5.0)));
    sk.add_arc(DVec2::new(mm(10.0), 0.0), DVec2::new(mm(10.0), mm(-5.0)), DVec2::new(mm(10.0), mm(5.0)));
    sk.add_line(DVec2::new(mm(10.0), mm(5.0)), DVec2::new(mm(-10.0), mm(5.0)));
    sk.add_arc(DVec2::new(mm(-10.0), 0.0), DVec2::new(mm(-10.0), mm(5.0)), DVec2::new(mm(-10.0), mm(-5.0)));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let b = &r.context.bodies[0];
    let picked: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.z - top).abs() < 1e-9 && (i.end.z - top).abs() < 1e-9)).map(|(k, _)| Reference::Edge((*b.edges[k]).clone())).collect();
    assert_eq!(picked.len(), 2);
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("tangentPropagation", ParamValue::Bool(false));
        p.set("chamferType", en("TWO_OFFSETS"));
        p.set("width1", expr("1 mm"));
        p.set("width2", expr("2 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let tops: Vec<_> = shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| (i.start.z - top).abs() < 1e-9 && (i.end.z - top).abs() < 1e-9).collect();
    let listed: Vec<String> = tops.iter().map(|i| format!("{:?} {:.4} mm {:.3?}..{:.3?}", std::mem::discriminant(&i.curve), i.length / mm(1.0), i.start / mm(1.0), i.end / mm(1.0))).collect();
    // The end arcs on the top stay r 5 (live G7: the section runs straight out and trims the neighbours), each cut back
    // at both ends where the chamfer's plane leaves the top d in from the edge: by acos((5 - d) / 5).
    let cut = |d: f64| ((5.0 - d) / 5.0).acos();
    let arcs: Vec<f64> = tops.iter().filter(|i| matches!(i.curve, noshape_kernel::Curve::Circle { radius, .. } if near(radius, mm(5.0), 1e-9))).map(|i| i.length / mm(1.0)).collect();
    let fits = |l: f64| [1.0, 2.0].iter().any(|a| [1.0, 2.0].iter().any(|b| (l - 5.0 * (PI - cut(*a) - cut(*b))).abs() < 1e-4));
    assert!(arcs.len() == 2 && arcs.iter().all(|l| fits(*l)), "{arcs:?} mm: {listed:#?}");
    // Each chamfer's line on the top 1 or 2 mm in from its edge.
    let ins: Vec<f64> = tops.iter().filter(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. })).map(|i| (mm(5.0) - i.start.y.abs()) / mm(1.0)).collect();
    assert!(ins.len() == 2 && ins.iter().all(|d| (d - 1.0).abs() < 1e-6 || (d - 2.0).abs() < 1e-6), "{ins:?} mm in");
}

/// A fillet's edges that don't meet run on at the chain's ends alone, not at the gap between them (only a chamfer
/// stopped at its selection does that): rust-zero-solid-f197's Fillet 1, R25 on a shelled box's top edge and a far
/// corner's, failed since 6910009d2. Both are rounded (the first one's tool was cut down to its
/// stub in the wall past its end, and up to 0.4.114 its edge stayed sharp, 16122.149 mm³), and the tube standing in the
/// first round stays open: its inside, 105.118 mm³ of the round's section, isn't filled.
#[test]
fn fillet_edges_apart_run_on_only_at_the_chains_ends() {
    let brep = include_str!("data/rustzero-fillet1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let at = |i: &noshape_kernel::EdgeInfo, p: [f64; 3], q: [f64; 3]| {
        let (p, q) = (DVec3::from(p) * mm(1.0), DVec3::from(q) * mm(1.0));
        ((i.start - p).length() < 1e-7 && (i.end - q).length() < 1e-7) || ((i.start - q).length() < 1e-7 && (i.end - p).length() < 1e-7)
    };
    let picked: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| at(&i, [59.0, 39.0, -1.0], [1.0, 39.0, -1.0]) || at(&i, [59.0, 1.0, -1.0], [59.0, 1.0, -20.0]))).map(|(k, _)| Reference::Edge((*b.edges[k]).clone())).collect();
    assert_eq!(picked.len(), 2);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("25 mm"));
        p.set("tangentPropagation", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let v = volume(&r, 0) * 1e9;
    assert!((v - 23659.511).abs() < 0.05, "{v} mm³, {} faces", shape.faces().len());
    assert_eq!(shape.classify_point(DVec3::new(20.0, 20.0, -2.0) * mm(1.0), 1e-9).unwrap(), noshape_kernel::PointClass::Outside, "the tube's inside");
}

/// Distance and angle past 90° at an acute edge (std allows 0.1-179.9°; OCCT stops below 90°): a 60° wedge, 2 mm at
/// 100° to the reference face takes the triangle with sides 2 and 2 sin 100° / sin 20° along the faces.
#[test]
fn a_distance_and_angle_chamfer_leans_past_90_degrees_at_an_acute_edge() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let h = 30.0 * 60f64.to_radians().tan();
    polyline(&mut sk, &[(0.0, 0.0), (30.0, 0.0), (0.0, h)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let v0 = volume(&r, 0);
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.x - mm(30.0)).abs() < 1e-9 && (i.end.x - mm(30.0)).abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9)).unwrap();
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("chamfer", move |p| {
        p.set("entities", q(edge));
        p.set("chamferType", en("OFFSET_ANGLE"));
        p.set("width", expr("2 mm"));
        p.set("angle", expr("100 deg"));
    });
    let r = s.ok();
    let other = 2.0 * 100f64.to_radians().sin() / 20f64.to_radians().sin();
    let removed = 0.5 * 2.0 * other * 60f64.to_radians().sin() * 20.0;
    let got = (v0 - volume(&r, 0)) * 1e9;
    assert!((got - removed).abs() < 1e-6, "{got} mm³, want {removed}");
}

/// Live (11-08): a chamfer on the edge between a shaft's flat (x = 6) and its round (r = 10), 20 long, in every type
/// and both measurements. Tangent measures along the faces' tangent lines from where they meet; Offset's angle is to
/// the line from the chamfer's side to the edge. Volumes in mm³.
#[test]
fn a_chamfer_on_a_round_face_measures_as_live() {
    type Case<'a> = (&'a str, Vec<(&'a str, ParamValue)>, [f64; 2]);
    let cases: Vec<Case> = vec![
        ("equal 2", vec![], [5353.017918, 5355.154098]),
        ("two 2/3", vec![("chamferType", en("TWO_OFFSETS")), ("width1", expr("2 mm")), ("width2", expr("3 mm"))], [5335.898119, 5336.988307]),
        ("two 2/3 opp", vec![("chamferType", en("TWO_OFFSETS")), ("width1", expr("2 mm")), ("width2", expr("3 mm")), ("oppositeDirection", ParamValue::Bool(true))], [5331.207197, 5341.570071]),
        ("da 2/30", vec![("chamferType", en("OFFSET_ANGLE")), ("angle", expr("30 deg"))], [5351.799056, 5360.025994]),
        ("da 2/30 opp", vec![("chamferType", en("OFFSET_ANGLE")), ("angle", expr("30 deg")), ("oppositeDirection", ParamValue::Bool(true))], [5351.803438, 5358.484771]),
    ];
    for (m, method) in ["FACE_OFFSET", "APEX_RANGE"].into_iter().enumerate() {
        for (name, extra, live) in &cases {
            let mut s = Studio::new();
            let mut sk = noshape_sketch::Sketch::new();
            sk.add_circle(DVec2::ZERO, mm(10.0));
            let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
            let region = s.region(sid);
            s.add("extrude", move |p| {
                p.set("entities", q(region));
                p.set("depth", expr("20 mm"));
            });
            let mut sk = noshape_sketch::Sketch::new();
            polyline(&mut sk, &[(6.0, -20.0), (20.0, -20.0), (20.0, 20.0), (6.0, 20.0)], true);
            let cut = s.sketch(Reference::Plane(DatumPlane::Top), sk);
            let cut_region = s.region(cut);
            s.add("extrude", move |p| {
                p.set("entities", q(cut_region));
                p.set("depth", expr("40 mm"));
                p.set("operationType", en("REMOVE"));
                p.set("defaultScope", ParamValue::Bool(true));
                p.set("endBound", en("THROUGH_ALL"));
            });
            let r = s.ok();
            let b = &r.context.bodies[0];
            let edges = b.shape.edges();
            let v = noshape_kernel::make_vertex(DVec3::new(mm(6.0), mm(8.0), mm(10.0))).unwrap();
            let e = edges.iter().position(|e| noshape_kernel::distance(e, &v).is_ok_and(|d| d.distance < 1e-7)).unwrap();
            let edge = Reference::Edge((*b.edges[e]).clone());
            let extra = extra.clone();
            s.add("chamfer", move |p| {
                p.set("entities", q(edge));
                p.set("width", expr("2 mm"));
                p.set("chamferMethod", en(method));
                for (k, v) in extra {
                    p.set(k, v);
                }
            });
            let r = s.regen();
            let v = volume(&r, 0) * 1e9;
            assert!((v - live[m]).abs() < 1e-3, "{method} {name}: {v:.6} mm³, live {}", live[m]);
        }
    }
}

/// c2-hunting-knife's Fillet 2 on the blade as Extrude 2 leaves it (live's numbers): R3 on a 0.95 mm concave line
/// whose end meets the grind face, overflow on. The round runs on past that end across the half-blade to its side
/// (y -2) and the grind face is extended below the floor to meet it, one face: 17/46/30, +0.396 mm³, the grind face
/// out to x -3.1588 (OCCT's own patch there left an invalid solid: "Failed to fillet selections.").
#[test]
fn a_round_running_off_its_edge_meets_the_grind_face_extended_as_live() {
    let brep = include_str!("data/knife-fillet2-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(0.951580), 1e-6) && near(i.start.x, mm(-4.0), 1e-9))).expect("the edge");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("radius", expr("3 mm"));
        p.set("allowEdgeOverflow", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (17, 46, 30));
    let added = volume(&r, 0) * 1e9 - before;
    assert!((0.385..0.405).contains(&added), "{added} mm³ (live 0.3955)");
    let grind = shape.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::BSpline { .. }))).expect("the grind face");
    let x_max = grind.bounding_box(true).unwrap().max.x / mm(1.0);
    assert!((x_max - -3.1588).abs() < 2e-3, "grind face to x {x_max} (live -3.1588)");
}

/// asm-welding-config's Fillet 5 (Part Studio 5c8dc1) on Part 2 as Extrude 6 leaves it (live's 32 faces, 15029.7 mm³):
/// R 0.1 in on both plates' outer outlines, picked as live's three edges, tangent chains of 8. Each chain's ends run up
/// to the plate's top corner, under the tube's rounded rim (r 19.05), where OCCT's fillet fails. Live (q-weld-f5): 42
/// faces, 16 of them the rounds (one an edge), 14709.66 mm³; each top round ends on the tube's bottom plane (890 mm², one
/// face) along a quarter circle and never reaches the rim's torus.
#[test]
fn a_plates_outline_round_ending_under_a_tubes_rim_as_live() {
    let brep = include_str!("data/welding-fillet5-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let pick = |x: f64, y: f64, z: f64, len: f64| {
        let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(len), mm(1e-3)) && i.start.distance(DVec3::new(mm(x), mm(y), mm(z))) < mm(1e-3))).expect("the edge");
        Reference::Edge((*b.edges[e]).clone())
    };
    let picked = vec![pick(14.942, -11.817, -6.35, 7.7222), pick(14.942, -11.946, -14.622, 19.2479), pick(-14.942, -11.946, -14.622, 19.2479)];
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("0.1 in"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let v = volume(&r, 0) * 1e9;
    assert!((14695.33..14724.13).contains(&v), "{v} mm³ (live 14709.73)");
    let top = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if near(radius, mm(2.54), 1e-9))).map(|f| f.bounding_box(true).unwrap().max.z).fold(f64::MIN, f64::max);
    assert!(near(top, mm(-6.35), mm(1e-3)), "rounds up to z {} mm", top / mm(1.0));
    assert_eq!(shape.faces().len(), 42);
    let bottom = shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| near(p.origin.z, mm(-6.35), mm(1e-6)) && p.normal.z.abs() > 0.999)).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect::<Vec<_>>();
    assert!(bottom.len() == 1 && (bottom[0] - 890.0).abs() < 1.0, "the tube's bottom: {bottom:?} mm² (live one face, 890)");
}

/// c2-surf-workshop-knifehandle's Fillet 2 on the Blade as Chamfer 1 leaves it: a conic round (R 0.6, rho 0.5) of the top
/// face's two long edges. Where it fails, it says so in Onshape's words, never a kernel's (qa compat 11-19: "Geometry
/// operation failed: invalid input…" once its rolling balls' inside-out tools were declined).
#[test]
fn a_failed_conic_round_of_a_blades_top_edges_reads_onshape_text() {
    let brep = include_str!("data/knifehandle-fillet2-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let picks: Vec<Reference> = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.edge_info().is_ok_and(|i| near(i.length, mm(235.892), mm(0.01))))
        .map(|(k, _)| Reference::Edge((*b.edges[k]).clone()))
        .collect();
    assert_eq!(picks.len(), 2, "the top face's long edges");
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("crossSection", en("CONIC"));
        p.set("nonCircularRadius", expr("0.6 mm"));
        p.set("rho", expr("0.5"));
    });
    let (status, message) = s.last_status();
    assert!(status == FeatureStatus::Ok || message == "Failed to fillet selections.", "{status:?} {message:?}");
}

/// A conic fillet at Rho 0 builds (live ui-parity fv51-conic-rho-bounds: OK; std FILLET_RHO_BOUNDS [0, 0.99999]): the
/// shoulder on the chord, the section is the chord, a block's edge cut as by a 5 mm chamfer.
#[test]
fn a_conic_fillet_at_rho_0_is_the_chord() {
    let mut s = block();
    let r = s.ok();
    let before = volume(&r, 0);
    let e = edge_near(&r, 0, DVec3::new(mm(50.0), 0.0, mm(25.0)));
    s.add("fillet", move |p| {
        p.set("entities", q(e));
        p.set("crossSection", en("CONIC"));
        p.set("nonCircularRadius", expr("5 mm"));
        p.set("rho", expr("0"));
    });
    let r = s.ok();
    let cut = before - volume(&r, 0);
    assert!(near(cut, mm(5.0) * mm(5.0) / 2.0 * mm(100.0), 1e-12), "{} mm3", cut * 1e9);
}

/// c2-surf-workshop-knifehandle's Fillet 3 on the Blade as Split 1 leaves it: a conic round (R 1, rho 0.6) of the blade
/// tip's 4 mm edge, the curved spine on one side. Live: one face, 6/12/8, 1.59 mm³ off between its mass properties
/// (15805.89 -> 15804.30 mm³, their accuracy some tenths); our tangent-plane sections put the contact off the spine and
/// left the tool's flat side as a seventh face.
#[test]
fn a_conic_round_beside_a_curved_face_lies_on_it_as_live() {
    let brep = include_str!("data/knifehandle-fillet3-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(4.0), mm(1e-3)) && i.start.x < mm(-218.0))).expect("the tip edge");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("crossSection", en("CONIC"));
        p.set("nonCircularRadius", expr("1 mm"));
        p.set("rho", expr("0.6"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (6, 12, 8));
    let removed = before - volume(&r, 0) * 1e9;
    assert!((1.2..1.8).contains(&removed), "{removed} mm³ off (live 1.59)");
}

/// c2-surf-workshop-knifehandle's Fillet 2 on the Blade as Chamfer 1 leaves it (live 7/15/10, 10423.338 mm³): a conic
/// round (R 0.6, rho 0.5) of the top face's two long edges (235.89 mm, the blade's curved top), tangent propagation on. Live
/// (q-knifehandle-f2-1119): 11/27/18, 10392.312 mm³; the two long rounds (236.448 mm² each) and, carried on past the
/// tip by the propagation, two small ones (0.595 mm²) running ~1.3 mm on over the tip's free-form faces. This input's tip
/// is our Sweep 2's (its tip face 2.045 mm², live's 1.850; 3.5 mm³ more blade): ours 0.643 mm² small rounds, 30.43 mm³ off.
#[test]
fn a_conic_round_of_a_blades_long_top_edges_as_live() {
    let brep = include_str!("data/knifehandle-fillet2-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let picks: Vec<Reference> = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.edge_info().is_ok_and(|i| near(i.length, mm(235.892), mm(0.01))))
        .map(|(k, _)| Reference::Edge((*b.edges[k]).clone()))
        .collect();
    assert_eq!(picks.len(), 2, "the top face's long edges");
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("crossSection", en("CONIC"));
        p.set("nonCircularRadius", expr("0.6 mm"));
        p.set("rho", expr("0.5"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    let counts = (shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count());
    let removed = before - volume(&r, 0) * 1e9;
    let areas: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).filter(|a| (a - 236.448).abs() < 0.05 || (a - 0.595).abs() < 0.1).collect();
    assert_eq!(counts, (11, 27, 18), "removed {removed} mm³, rounds {areas:?} mm²");
    // 0.7 under KNIFEHANDLE-TIP-SWEEP (docs/TICKETS.md: the input's tip isn't live's); back to 0.6 when fixed.
    assert!((removed - 31.026).abs() < 0.7, "{removed} mm³ off (live 31.026)");
    assert_eq!(areas.len(), 4, "rounds {areas:?} mm² (live 236.448 x 2, 0.595 x 2)");
}

/// c2-surf-workshop-knifehandle's Chamfer 1 on the Blade as Move face 2 leaves it (live 6/12/8, 10679.728 mm³): OFFSET_ANGLE
/// 1.5 mm at 26 deg on the two bottom edges (247.649 mm, the flanks meeting the narrow bottom face). Live: 7/15/10,
/// 10423.841 mm³, each flank's edge bevelled; the bevels run on up the curving tip onto its round, which keeps 1.847 mm²
/// (run on straight: 2.045), the bevels 319.341 / 319.363 mm². Then Fillet 2 (live 11/27/18, the tip's faces 0.595 x 2
/// and 0.653 mm²).
#[test]
fn an_offset_angle_chamfer_of_a_blades_bottom_edges_as_live() {
    let brep = include_str!("data/knifehandle-chamfer1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let picks: Vec<Reference> = b
        .shape
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.edge_info().is_ok_and(|i| near(i.length, mm(247.649), mm(0.01))))
        .map(|(k, _)| Reference::Edge((*b.edges[k]).clone()))
        .collect();
    assert_eq!(picks.len(), 2, "the bottom edges");
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("chamferType", en("OFFSET_ANGLE"));
        p.set("width", expr("1.5 mm"));
        p.set("angle", expr("26 deg"));
        p.set("tangentPropagation", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    let counts = (shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count());
    let after = volume(&r, 0) * 1e9;
    assert_eq!(counts, (7, 15, 10), "{before} -> {after} mm³");
    // (This input, ours, is 0.57 mm³ under live's; the bevels at 96 sections take 257.23.)
    assert!((before - after - 255.887).abs() < 1.5, "{before} -> {after} mm³ (live 10679.728 -> 10423.841)");
    let areas: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect();
    let tip: Vec<f64> = areas.iter().copied().filter(|a| *a < 5.0).collect();
    let bevels: Vec<f64> = areas.iter().copied().filter(|a| (a - 319.35).abs() < 2.0).collect();
    assert!(tip.len() == 1 && (tip[0] - 1.847).abs() < 0.1, "the tip's round {tip:?} mm² (live 1.847)");
    assert!(bevels.len() == 2 && bevels.iter().all(|a| (a - 319.352).abs() < 0.2), "bevels {bevels:?} mm² (live 319.341 / 319.363)");
    // Fillet 2 after it (see a_conic_round_of_a_blades_long_top_edges_as_live): its run-on rounds over this tip as live's.
    let b = &r.context.bodies[0];
    let picks: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| near(i.length, mm(235.892), mm(0.01)))).map(|(k, _)| Reference::Edge((*b.edges[k]).clone())).collect();
    assert_eq!(picks.len(), 2, "the top face's long edges");
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picks));
        p.set("crossSection", en("CONIC"));
        p.set("nonCircularRadius", expr("0.6 mm"));
        p.set("rho", expr("0.5"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (11, 27, 18));
    let mut small: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).filter(|a| *a < 1.0).collect();
    small.sort_by(f64::total_cmp);
    let live = [0.595, 0.595, 0.653];
    assert!(small.len() == 3 && small.iter().zip(live).all(|(a, l)| (a - l).abs() < 0.05), "the tip's faces {small:?} mm² (live {live:?})");
}

/// asm-isaac-ball's e54410 Chamfer 1 (feature 51) on its part as Extrude 22 leaves it: TWO_OFFSETS 2 / 5 mm on the R 10.5
/// arc (28.96 mm) where an arch's top (a cylinder, axis X) meets the side plane x -4; its ends at z 0 beside 0.19 mm
/// ledges. OCCT's chamfer fails. Live (q-isaac-e54410-ch1): one cone, 2 mm on the plane and 5 on the cylinder, run on
/// round the axis past each end onto the side planes y 9.5 / 30.5 (63.003 mm²) and the ledges; 47 faces, -137.998 mm³.
#[test]
fn an_arch_rims_chamfer_runs_on_round_its_axis_as_live() {
    let brep = include_str!("data/isaac-e54410-chamfer1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(28.96), mm(0.01)) && near(i.start.x, mm(-4.0), mm(1e-3)) && near(i.end.x, mm(-4.0), mm(1e-3)))).expect("the arc");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("chamferType", en("TWO_OFFSETS"));
        p.set("width1", expr("2 mm"));
        p.set("width2", expr("5 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let dv = volume(&r, 0) * 1e9 - before;
    assert!((dv + 137.998).abs() < 0.05, "{dv} mm³ (live -137.998)");
    assert_eq!(shape.faces().len(), 47);
    let cones = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cone { .. }))).count();
    assert_eq!(cones, 1);
    let sides = shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.y.abs() > 0.999) && (f.area().unwrap() / (mm(1.0) * mm(1.0)) - 63.003).abs() < 0.01).count();
    assert_eq!(sides, 2, "the side planes the chamfer ends on (live 63.003 mm² each)");
}

/// crash957's Chamfer 3 (live chamfer3-957-faces): 2 mm on an arc where a plane meets a hole's r 12.722 cylinder, from
/// where a second r 12.722 cylinder 1.3 mm over crosses it (a 5.85° kink, so nothing propagates) to a knife edge on a
/// 45° face. OCCT's chamfer fails. Live: one cone triangle of 0.857311 mm² ending on the other cylinder and the 45°
/// face, no face split or gone, one face more, -1.147563 mm³.
#[test]
fn an_arcs_chamfer_between_two_offset_cylinders_ends_on_them_as_live() {
    use noshape_kernel::{Plane, common, cut, make_box, make_cylinder};
    // (The hole: where the two cylinders overlap, A its wall below z 0 and B above; the block's corner cut at 45°.)
    let (r, c) = (mm(12.721961), mm(0.648988));
    let a = make_cylinder(&Plane::new(DVec3::new(0.0, mm(-1.0), c), DVec3::Y, DVec3::NEG_X), r, mm(22.0), std::f64::consts::TAU).unwrap();
    let b = make_cylinder(&Plane::new(DVec3::new(0.0, mm(-1.0), -c), DVec3::Y, DVec3::NEG_X), r, mm(22.0), std::f64::consts::TAU).unwrap();
    let hole = common(&a, &b).unwrap().shape;
    let block = make_box(&Plane::new(DVec3::new(mm(-20.0), 0.0, mm(20.0)), DVec3::Y, DVec3::X), mm(40.0), mm(40.0), mm(20.0)).unwrap();
    let n = DVec3::new(1.0, 0.0, -1.0).normalize();
    let along = DVec3::new(1.0, 0.0, 1.0).normalize();
    let origin = DVec3::new(mm(15.641984), mm(-5.0), 0.0) - along * mm(40.0);
    let beyond = make_box(&Plane::new(origin, n, DVec3::Y), mm(30.0), mm(80.0), mm(40.0)).unwrap();
    let part = cut(&cut(&block, &beyond).unwrap().shape, &hole).unwrap().shape;
    assert_eq!(part.count(noshape_kernel::ShapeType::Solid), 1);
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r0 = s.ok();
    let before = volume(&r0, 0) * 1e9;
    let b = &r0.context.bodies[0];
    let faces = b.shape.faces().len();
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(3.766608), mm(0.01)) && near(i.start.y, 0.0, mm(1e-4)) && near(i.end.y, 0.0, mm(1e-4)))).expect("the arc");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("width", expr("2 mm"));
        p.set("tangentPropagation", ParamValue::Bool(true));
    });
    let r1 = s.ok();
    let shape = &r1.context.bodies[0].shape;
    let dv = volume(&r1, 0) * 1e9 - before;
    assert!((dv + 1.147563).abs() < 0.005, "{dv} mm³ (live -1.147563)");
    let areas = |sh: &noshape_kernel::Shape| sh.faces().iter().map(|f| format!("{:.4}", f.area().unwrap() / (mm(1.0) * mm(1.0)))).collect::<Vec<_>>();
    assert_eq!(shape.faces().len(), faces + 1, "faces (mm²) {:?} -> {:?} (live: no face split or gone, one more)", areas(&b.shape), areas(shape));
    let cones: Vec<f64> = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cone { .. }))).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect();
    assert!(cones.len() == 1 && (cones[0] - 0.857311).abs() < 0.005, "the chamfer's faces {cones:?} mm² (live one cone, 0.857311)");
}

/// c2-impeller-loft's Fillet 4 on its part as feature 32 leaves it (live geo-1118): r 5 on the 54.87 mm B-spline rim
/// of a 4 mm flange, overflow off. The ball is wider than the flange's side, so the round takes that whole side and
/// rests on its top edge: one face from z -4 to 0, live's 372.45 mm² and 270.11 mm³ off (this input's side is 2.1 mm
/// shorter along its top than live's: 371.2 mm², 268.3 mm³). At the rim's ends the floor turns away too; the round runs
/// on there to the end faces. The 0.47 mm² sliver at x 6 beside the rim stays as it is (OCCT's fillet fails).
#[test]
fn a_round_wider_than_a_curved_flange_takes_its_side_as_live() {
    let input = noshape_kernel::Shape::from_bin_bytes(include_bytes!("data/impeller-fillet4-input.bin")).unwrap();
    let brep = String::from_utf8(input.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(54.8675), mm(1e-3)) && near((i.start.z + i.end.z) * 0.5, mm(-4.0), mm(1e-3)))).expect("the rim");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("radius", expr("5 mm"));
        p.set("allowEdgeOverflow", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let off = before - volume(&r, 0) * 1e9;
    assert!((off - 270.108).abs() < 2.5, "{off} mm³ off (live 270.108)");
    let area = |f: &noshape_kernel::Shape| f.area().unwrap() / mm(1.0).powi(2);
    let round = shape.faces().into_iter().find(|f| (area(f) - 372.4474).abs() < 2.0).expect("the round (live 372.45 mm²)");
    let bb = round.bounding_box(true).unwrap();
    assert!(near(bb.min.z, mm(-4.0), mm(0.01)) && near(bb.max.z, mm(0.0), mm(0.01)), "the round spans z {} .. {} mm", bb.min.z / mm(1.0), bb.max.z / mm(1.0));
    assert!(shape.faces().iter().any(|f| (area(f) - 0.4707).abs() < 0.005), "the sliver at x 6 stays");
}

/// c2-hunting-knife's Chamfer 1 on the blade as Fillet 2 leaves it (live 2462): offset 0.45 mm, angle 22.5°, opposite
/// direction, on the grind face's two edges with the cutting edge's strips (a B-spline and a line, tangent), which
/// OCCT's chamfer can't build. Live's section keeps constant offsets from the two faces (0.2445 / 0.472 mm, the asked
/// distance and angle at the middle of the longest edge), so the strips left vary: 0.011 mm at the straight end, 0.044
/// where the edges meet, 0.055 on the curve; one face per edge.
/// c2-rings-loft's Chamfer 3 (live): a hexagonal prism 26 across flats and 26 tall, 10 mm equal chamfers on alternate
/// edges, three at the top and the three between them at the bottom. Each chamfer runs past its edge's ends into the
/// sides beside it (OCCT's won't): the prism cut by the six planes, its top and bottom triangles.
#[test]
fn chamfers_running_past_their_edges_ends_cut_the_prism_as_live() {
    let mut s = Studio::new();
    let r = 13.0 / (std::f64::consts::PI / 6.0).cos();
    let pts: Vec<(f64, f64)> = (0..6).map(|k| { let a = std::f64::consts::PI / 6.0 + k as f64 * std::f64::consts::PI / 3.0; (r * a.cos(), r * a.sin()) }).collect();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &pts, true);
    let hex = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(hex);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("13 mm"));
        p.set("hasSecondDirection", ParamValue::Bool(true));
        p.set("secondDirectionDepth", expr("13 mm"));
    });
    let res = s.ok();
    let b = &res.context.bodies[0];
    let mid = |x: f64, y: f64, z: f64| {
        let at = DVec3::new(mm(x), mm(y), mm(z));
        let edges = b.shape.edges();
        let i = (0..edges.len()).min_by(|&i, &j| { let m = |k: usize| edges[k].endpoints().map_or(f64::INFINITY, |(a, c)| ((a + c) * 0.5).distance(at)); m(i).total_cmp(&m(j)) }).unwrap();
        Reference::Edge((*b.edges[i]).clone())
    };
    let edges = vec![mid(-6.5, 11.26, 13.0), mid(-6.5, -11.26, 13.0), mid(13.0, 0.0, 13.0), mid(6.5, 11.26, -13.0), mid(6.5, -11.26, -13.0), mid(-13.0, 0.0, -13.0)];
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("width", expr("10 mm"));
    });
    let res = s.ok();
    let sh = &res.context.bodies[0].shape;
    let shown = sh.shown_topology().unwrap();
    assert_eq!((sh.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (14, 36, 24));
    let v = volume(&res, 0) * 1e9;
    assert!((v - 9761.261001).abs() < 0.01, "{v} mm³ (live 9761.261001)");
}

#[test]
fn a_distance_angle_chamfer_keeps_constant_offsets_as_live() {
    let brep = include_str!("data/knife-chamfer1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    // The grind face's edges with the strips at y -0.25: the line along the bottom and the curve up to the tip.
    let edges: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| near(i.start.y, mm(-0.25), 1e-9) && near(i.end.y, mm(-0.25), 1e-9) && i.length > mm(40.0))).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect();
    assert_eq!(edges.len(), 2);
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("chamferType", en("OFFSET_ANGLE"));
        p.set("width", expr("0.45 mm"));
        p.set("angle", expr("22.5 deg"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    let r = s.ok();
    let sh = &r.context.bodies[0].shape;
    assert_eq!(sh.faces().len(), 19);
    // The bottom strip's 0.011 mm end at the slope one vertex, as live's JZQ: 50 edges, 32 vertices.
    let shown = sh.shown_topology().unwrap();
    assert_eq!((shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (50, 32));
    // The strips' widths: where each strip meets a chamfer face, |y| (their other edge is the mid plane, y 0).
    let faces = sh.faces();
    let ef = sh.edge_faces().unwrap();
    let strip = |i: usize| { let b = faces[i].bounding_box(true).unwrap(); b.min.y > mm(-0.1) && b.max.x - b.min.x > mm(30.0) && faces[i].area().unwrap() < mm(1.0) * mm(10.0) };
    let chamfer = |i: usize| matches!(faces[i].face_surface(), Ok(noshape_kernel::Surface::BSpline { .. })) && faces[i].area().unwrap() < mm(1.0) * mm(100.0);
    let mut at: Vec<(f64, f64)> = Vec::new();
    for (i, e) in sh.edges().iter().enumerate() {
        let fs = &ef[i];
        if fs.len() == 2 && ((strip(fs[0] as usize) && chamfer(fs[1] as usize)) || (strip(fs[1] as usize) && chamfer(fs[0] as usize))) {
            let x = e.edge_info().unwrap();
            for k in 0..=400 {
                let p = e.point_at(x.first_param + (x.last_param - x.first_param) * k as f64 / 400.0).unwrap();
                at.push((p.x / mm(1.0), -p.y / mm(1.0)));
            }
        }
    }
    for (x, live) in [(-7.8078, 0.01105), (-28.9001, 0.02745), (-49.9924, 0.04385), (-76.3178, 0.05501), (-101.3669, 0.04988)] {
        let w = at.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())).map(|p| p.1).unwrap();
        assert!((w - live).abs() < 0.002, "strip at x {x}: {w} mm (live {live})");
    }
}

/// A kernel-built part imported (as BREP), its one edge between the faces `a` and `b` (by a point on each) chamfered
/// `d` mm equally: the chamfer face's area in mm².
fn rim_chamfer_area(part: noshape_kernel::Shape, a: DVec3, b: DVec3, d: &str) -> (usize, f64) {
    let path = std::env::temp_dir().join(format!("noshape-rim-chamfer-{}-{}.brep", std::process::id(), a.x.to_bits() ^ b.y.to_bits()));
    noshape_kernel::write_brep(&part, &path).unwrap();
    let brep = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b0 = &r.context.bodies[0];
    let faces = b0.shape.faces();
    let on = |q: DVec3| faces.iter().position(|f| f.contains_point(q, 1e-9).unwrap_or(false)).unwrap();
    let (fa, fb) = (on(a), on(b));
    let ef = b0.shape.edge_faces().unwrap();
    let e = ef.iter().position(|f| f.len() == 2 && f.contains(&(fa as u32)) && f.contains(&(fb as u32))).expect("the rim");
    let edge = Reference::Edge((*b0.edges[e]).clone());
    let d = d.to_string();
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("width", expr(&d));
    });
    let r = s.ok();
    let sh = &r.context.bodies[0].shape;
    let new: Vec<f64> = sh.faces().iter().filter(|f| !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_) | noshape_kernel::Surface::Cylinder { .. }))).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect();
    (sh.faces().len(), new.iter().sum())
}

/// Live 2441: an equal-distance chamfer on an edge whose faces' angle varies is the chord of one rolling ball, its
/// radius putting the setback at the asked distance at the edge's middle: a Ø10 hole tilted 30° through a block's top
/// (the angle 60°..120°, the ball √3 mm, 97.880 mm²) and a Ø20 cylinder cut by a plane tilted 30° (1/√3 mm, 52.661 mm²).
#[test]
fn equal_chamfers_on_tilted_rims_roll_one_ball_as_live() {
    use noshape_kernel::{Plane, cut, make_box, make_cylinder};
    let n = DVec3::new(0.0, -(30f64.to_radians()).sin(), 30f64.to_radians().cos());
    let block = make_box(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), mm(40.0), mm(40.0), mm(20.0)).unwrap();
    let p = DVec3::splat(mm(20.0));
    let hole = make_cylinder(&Plane::new(p - n * mm(40.0), n, DVec3::X), mm(5.0), mm(80.0), std::f64::consts::TAU).unwrap();
    let a = cut(&block, &hole).unwrap().shape;
    let (faces, area) = rim_chamfer_area(a, DVec3::new(mm(1.0), mm(1.0), mm(20.0)), p - n * mm(5.0) + DVec3::new(mm(5.0), 0.0, 0.0), "1 mm");
    assert_eq!(faces, 8);
    assert!((area - 97.88025).abs() < 0.05, "tilted hole: {area} mm² (live 97.880)");
    let cyl = make_cylinder(&Plane::new(DVec3::new(mm(100.0), 0.0, 0.0), DVec3::Z, DVec3::X), mm(10.0), mm(30.0), std::f64::consts::TAU).unwrap();
    let x = DVec3::X;
    let y = n.cross(x);
    let top = make_box(&Plane::new(DVec3::new(mm(100.0), 0.0, mm(20.0)) - x * mm(50.0) - y * mm(50.0), n, x), mm(100.0), mm(100.0), mm(60.0)).unwrap();
    let b = cut(&cyl, &top).unwrap().shape;
    let (faces, area) = rim_chamfer_area(b, DVec3::new(mm(100.0), 0.0, mm(20.0)), DVec3::new(mm(110.0), 0.0, mm(5.0)), "1 mm");
    assert_eq!(faces, 4);
    assert!((area - 52.66144).abs() < 0.05, "tilted top: {area} mm² (live 52.661)");
}

/// Live c2-hunting-knife's Chamfer 2 (Offset, 0.75 mm and 45° on the wall of a Ø5 hole through a blade whose sides are
/// tilted 0.5° about Z, the wall picked): each rim's chamfer keeps constant offsets from the wall and the side, sized
/// at the rim's middle as Parasolid's ellipse runs (halfway from its start, the major axis's end the hole's axis points
/// to on the side); the two rims' middles fall on opposite sides of the hole, so their chamfers differ: live's JiC
/// 18.856481 and JiG 19.444938 mm² (ours ~1 µm wider on the side: 18.869 / 19.458). Not the same on both rims, as a
/// constant setback (OCCT's 19.161 each) would be.
#[test]
fn an_offset_chamfer_of_a_holes_two_tilted_rims_sizes_each_at_its_own_middle_as_live() {
    use noshape_kernel::{Plane, cut, extrude, make_cylinder, make_face_from_wire, make_line, make_wire};
    let k = 0.008727 / 0.999962;
    let (top, bottom) = (|x: f64| 1.701397 - k * (x - 27.5), |x: f64| -1.657763 + k * (x - 32.5));
    let corners = [(20.0, bottom(20.0)), (40.0, bottom(40.0)), (40.0, top(40.0)), (20.0, top(20.0))].map(|(x, y)| DVec3::new(mm(x), mm(y), mm(-8.0)));
    let lines: Vec<_> = (0..4).map(|i| make_line(corners[i], corners[(i + 1) % 4]).unwrap()).collect();
    let slab = extrude(&make_face_from_wire(&make_wire(&lines).unwrap(), true).unwrap(), DVec3::new(0.0, 0.0, mm(10.0))).unwrap().shape;
    let axis = DVec3::new(mm(30.0), mm(-10.0), mm(-3.231827));
    let hole = make_cylinder(&Plane::new(axis, DVec3::Y, DVec3::X), mm(2.5), mm(20.0), std::f64::consts::TAU).unwrap();
    let part = cut(&slab, &hole).unwrap().shape;
    let path = std::env::temp_dir().join(format!("noshape-knife-chamfer2-{}.brep", std::process::id()));
    noshape_kernel::write_brep(&part, &path).unwrap();
    let brep = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let wall = b.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).unwrap();
    let face = Reference::Face((*b.faces[wall]).clone());
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(vec![face]));
        p.set("chamferMethod", en("FACE_OFFSET"));
        p.set("chamferType", en("OFFSET_ANGLE"));
        p.set("width", expr("0.75 mm"));
        p.set("angle", expr("45 deg"));
    });
    let r = s.ok();
    let sh = &r.context.bodies[0].shape;
    let area = |up: bool| {
        sh.faces().iter().filter(|f| !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_) | noshape_kernel::Surface::Cylinder { .. }))).filter(|f| (f.centroid().unwrap().y > 0.0) == up).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).sum::<f64>()
    };
    let (pos, neg) = (area(true), area(false));
    assert!((pos - 18.856481).abs() < 0.02 && (neg - 19.444938).abs() < 0.02, "the rims' chamfers {pos} / {neg} mm² (live 18.856 / 19.445)");
    assert!((neg - pos - 0.588457).abs() < 0.002, "their difference {} mm² (live 0.588)", neg - pos);
}

/// The same hole's rims chamfered with Two distances 0.75 / 0.4 (live 2675 on c2-hunting-knife): Distance 1 goes down the
/// hole's wall and Distance 2 onto the side, on both rims, whether the wall or its two rim edges are picked (live's
/// faces 14.534829 and 14.291051 mm² either way).
#[test]
fn a_two_distance_chamfer_of_a_holes_rims_puts_distance_1_down_the_wall_whatever_is_picked_as_live() {
    use noshape_kernel::{Plane, cut, extrude, make_cylinder, make_face_from_wire, make_line, make_wire};
    let k = 0.008727 / 0.999962;
    let (top, bottom) = (|x: f64| 1.701397 - k * (x - 27.5), |x: f64| -1.657763 + k * (x - 32.5));
    let corners = [(20.0, bottom(20.0)), (40.0, bottom(40.0)), (40.0, top(40.0)), (20.0, top(20.0))].map(|(x, y)| DVec3::new(mm(x), mm(y), mm(-8.0)));
    let lines: Vec<_> = (0..4).map(|i| make_line(corners[i], corners[(i + 1) % 4]).unwrap()).collect();
    let slab = extrude(&make_face_from_wire(&make_wire(&lines).unwrap(), true).unwrap(), DVec3::new(0.0, 0.0, mm(10.0))).unwrap().shape;
    let axis = DVec3::new(mm(30.0), mm(-10.0), mm(-3.231827));
    let hole = make_cylinder(&Plane::new(axis, DVec3::Y, DVec3::X), mm(2.5), mm(20.0), std::f64::consts::TAU).unwrap();
    let brep = String::from_utf8(cut(&slab, &hole).unwrap().shape.to_brep_bytes().unwrap()).unwrap();
    for pick_edges in [false, true] {
        let mut s = Studio::new();
        let blob = brep.clone();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(blob)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let wall = b.shape.faces().iter().position(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).unwrap();
        let picked: Vec<Reference> = if pick_edges {
            b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| i.closed)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect()
        } else {
            vec![Reference::Face((*b.faces[wall]).clone())]
        };
        assert_eq!(picked.len(), if pick_edges { 2 } else { 1 });
        s.add("chamfer", move |p| {
            p.set("entities", ParamValue::Query(picked));
            p.set("chamferMethod", en("FACE_OFFSET"));
            p.set("chamferType", en("TWO_OFFSETS"));
            p.set("width1", expr("0.75 mm"));
            p.set("width2", expr("0.4 mm"));
        });
        let r = s.ok();
        let sh = &r.context.bodies[0].shape;
        let area = |up: bool| {
            sh.faces().iter().filter(|f| !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_) | noshape_kernel::Surface::Cylinder { .. }))).filter(|f| (f.centroid().unwrap().y > 0.0) == up).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).sum::<f64>()
        };
        let (pos, neg) = (area(true), area(false));
        assert!((pos - 14.291051).abs() < 0.02 && (neg - 14.534829).abs() < 0.02, "pick edges {pick_edges}: the rims' chamfers {pos} / {neg} mm² (live 14.291 / 14.535)");
    }
}

/// c2-impeller-loft's Fillet 1 in small (live 2479): an R10 round where a Ø20 tube leaves a wall tilted 30° from square
/// to it, the tube ending 15 mm past the wall at its axis: at the top (a 60° corner) the ball would touch the tube
/// 17.3 mm along it, past its end, and rolls over the end's rim instead (overflow off): live's JWO, the ball touching
/// the wall and the rim, between JWK's two balls that touch the tube at the rim. Both faces are the exact rolling
/// ball's: each point's ball centre is R off the wall and 2R off the tube's axis or R off the rim.
#[test]
fn a_round_over_a_tube_end_rolls_the_ball_over_the_rim_as_live() {
    use noshape_kernel as nk;
    let tilt = 30f64.to_radians();
    let up = DVec3::new(tilt.sin(), 0.0, tilt.cos());
    let out = DVec3::new(tilt.cos(), 0.0, -tilt.sin());
    let corner = DVec3::new(0.1, 0.0, -0.034);
    let across = (-out).cross(up).normalize();
    let wall = nk::make_box(&nk::Plane::new(corner - up * 0.1 - across * 0.06, -out, up), 0.2, 0.12, 0.06).unwrap();
    // (The tube's seam under the round and in the band over the rim.)
    for seam in [-DVec3::Z, DVec3::Z] {
        let tube = nk::make_cylinder(&nk::Plane::new(DVec3::new(0.0, 0.0, -0.034), DVec3::X, seam), 0.01, 0.115, std::f64::consts::TAU).unwrap();
        let part = nk::fuse(&wall, &tube).unwrap().shape;
        let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
        let r = s.ok();
        let b = &r.context.bodies[0];
        let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| i.closed && i.start.x < mm(114.0))).expect("the loop");
        let edge = Reference::Edge((*b.edges[e]).clone());
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![edge]));
            p.set("radius", expr("10 mm"));
            p.set("allowEdgeOverflow", ParamValue::Bool(false));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid());
        let blends: Vec<_> = shape.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(nk::Surface::BSpline { .. }))).collect();
        assert_eq!(blends.len(), 2, "the round on the tube and the round over the rim");
        let off_wall = |c: DVec3| (c - corner).dot(out);
        let off_axis = |c: DVec3| DVec3::new(0.0, c.y, c.z + 0.034).length();
        let off_rim = |c: DVec3| DVec3::new(c.x - 0.115, 0.0, off_axis(c) - 0.01).length();
        let (mut worst, mut on_rim, mut on_tube) = (0.0f64, 0, 0);
        for f in &blends {
            let [u0, u1, v0, v1] = f.uv_bounds().unwrap();
            for i in 0..=8 {
                for j in 0..=8 {
                    let (u, v) = (u0 + (u1 - u0) * i as f64 / 8.0, v0 + (v1 - v0) * j as f64 / 8.0);
                    let c = f.point_at_uv(u, v).unwrap() + f.normal_at_uv(u, v).unwrap().normalize() * 0.01;
                    let (tube_err, rim_err) = ((off_axis(c) - 0.02).abs(), (off_rim(c) - 0.01).abs());
                    if rim_err < tube_err { on_rim += 1 } else { on_tube += 1 }
                    worst = worst.max((off_wall(c) - 0.01).abs().max(tube_err.min(rim_err)));
                }
            }
        }
        assert!(on_rim > 0 && on_tube > 0, "balls on the rim {on_rim}, on the tube {on_tube}");
        assert!(worst < 2e-5, "seam {seam}: a blend point's ball off the rolling ball by {} mm", worst / mm(1.0));
    }
}

/// A face a unify merges after a boolean goes by the names its other parents would have given it (an older version
/// picked among them by the result's order, which its geometry can move): a reference made under one of them still
/// finds it (hat15's SSD pad sketches, made in v0.4.43, lost their plane in v0.4.44; fuzz slow1151's pattern direction
/// on a copy's face). A boolean's own naming took the target's face first, so a tool's name there is no alias (qa
/// rust-zero-solid-f197 drafted a part inside out on one).
#[test]
fn a_merged_face_is_found_by_another_parents_name() {
    let mut s = Studio::new();
    let rect = |s: &mut Studio, pts: &[(f64, f64)]| {
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, pts, true);
        let id = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        s.region(id)
    };
    let block = rect(&mut s, &[(0.0, 0.0), (30.0, 0.0), (30.0, 10.0), (0.0, 10.0)]);
    s.add("extrude", |p| {
        p.set("entities", q(block));
        p.set("depth", expr("10 mm"));
    });
    // A groove across the top: its two sides, pieces of the block's top.
    let groove = rect(&mut s, &[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)]);
    s.add("extrude", |p| {
        p.set("entities", q(groove));
        p.set("startOffset", ParamValue::Bool(true));
        p.set("startOffsetDistance", expr("5 mm"));
        p.set("depth", expr("10 mm"));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    let right = face_at(&r, 0, DVec3::new(mm(25.0), mm(5.0), mm(10.0)));
    let left = face_at(&r, 0, DVec3::new(mm(5.0), mm(5.0), mm(10.0)));
    // Filled again: the two sides and the filler's top are one face.
    let fill = rect(&mut s, &[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)]);
    let filler = s.add("extrude", |p| {
        p.set("entities", q(fill));
        p.set("startOffset", ParamValue::Bool(true));
        p.set("startOffsetDistance", expr("5 mm"));
        p.set("depth", expr("5 mm"));
        p.set("operationType", en("NEW"));
    });
    let r = s.ok();
    let filler_top = face_at(&r, 1, DVec3::new(mm(15.0), mm(5.0), mm(10.0)));
    let f = s.ps.features.iter_mut().find(|f| f.id == filler).unwrap();
    f.params.set("operationType", en("ADD"));
    f.params.set("defaultScope", ParamValue::Bool(true));
    let r = s.ok();
    assert_eq!(r.context.bodies.len(), 1);
    let named = |n: &Reference| r.context.bodies[0].faces.iter().any(|x| Reference::Face((**x).clone()) == *n);
    assert_eq!(named(&left) as u8 + named(&right) as u8, 1, "the top keeps one side's name");
    let other = if named(&left) { right } else { left };
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(12.0, 2.0), (18.0, 2.0), (18.0, 8.0), (12.0, 8.0)], true);
    s.sketch(other, sk);
    let r = s.ok();
    let plane = r.display.sketches.last().map(|k| k.frame.origin.z);
    assert!(plane.is_some_and(|z| near(z, mm(10.0), 1e-12)), "{plane:?}");
    // The filler's own top too: the unify's result could have put it first.
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(12.0, 2.0), (18.0, 2.0), (18.0, 8.0), (12.0, 8.0)], true);
    s.sketch(filler_top, sk);
    let r = s.ok();
    let plane = r.display.sketches.last().map(|k| k.frame.origin.z);
    assert!(plane.is_some_and(|z| near(z, mm(10.0), 1e-12)), "{plane:?}");
}

/// A feature whose result is a solid turned inside out (a negative volume) fails, the part never kept (qa
/// rust-zero-solid-f197's Draft 5 kept Part 1 at −41,157.74 mm³): here an import of a box whose faces point in.
#[test]
fn an_inside_out_part_is_never_kept() {
    let inside_out = noshape_kernel::make_box_corners(DVec3::ZERO, DVec3::new(mm(10.0), mm(20.0), mm(30.0))).unwrap().reversed().unwrap();
    assert!(inside_out.has_inside_out_solid());
    let brep = String::from_utf8(inside_out.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.regen();
    let volumes: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.shape.volume().unwrap()).collect();
    assert!(volumes.iter().all(|v| *v > 0.0), "{volumes:?} ({:?} {:?})", r.display.features[0].status, r.display.features[0].message);
}

/// Move face Rotate of a curved face moves it in place, its neighbours re-trimmed to it (c2-surf-workshop-knifehandle's
/// Move face 1 / 2: a blade's B-spline side turned 0.3°, 2 s and an error through delete-and-rebuild, live 16 ms): a
/// 10 mm prism whose right side is an arc (a cylinder through (10, 0), (12, 5), (10, 10)) turned 2° about the vertical
/// line through (10, 0) has the volume of the turned circle's profile.
#[test]
fn move_face_rotate_turns_a_curved_face_in_place() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = |x: f64, y: f64| DVec2::new(mm(x), mm(y));
    sk.add_line(p(10.0, 10.0), p(0.0, 10.0));
    sk.add_line(p(0.0, 10.0), p(0.0, 0.0));
    sk.add_line(p(0.0, 0.0), p(10.0, 0.0));
    sk.add_arc(p(4.75, 5.0), p(10.0, 0.0), p(10.0, 10.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let mut ax = noshape_sketch::Sketch::new();
    let axis = polyline(&mut ax, &[(10.0, 0.0), (10.0, 10.0)], false);
    let axis_sketch = s.sketch(Reference::Plane(DatumPlane::Front), ax);
    let r = s.ok();
    let side = cylinder_face(&r, 0);
    s.add("moveFace", move |p| {
        p.set("moveFaces", q(side));
        p.set("moveFaceType", en("ROTATE"));
        p.set("axis", entities(axis_sketch, &axis));
        p.set("angle", expr("2 deg"));
    });
    let r = s.ok();
    // The profile's area: x from 0 to the turned circle's right side, y from 0 to 10 (Simpson).
    let area = |turn: f64| {
        let (r0, c, pv) = (7.25, DVec2::new(4.75, 5.0), DVec2::new(10.0, 0.0));
        let c = pv + DVec2::from_angle(turn).rotate(c - pv);
        let x = |y: f64| c.x + (r0 * r0 - (y - c.y) * (y - c.y)).sqrt();
        let n = 2000;
        let h = 10.0 / n as f64;
        (0..=n).map(|i| x(i as f64 * h) * h / 3.0 * if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>()
    };
    let got = volume(&r, 0) * 1e9;
    let want: Vec<f64> = [2f64, -2.0].iter().map(|a| area(a.to_radians()) * 10.0).collect();
    assert!(want.iter().any(|w| (got - w).abs() < 1e-6 * w), "rotated volume {got} mm³ vs {want:?}");
    assert_eq!(r.context.bodies[0].shape.faces().len(), 6);
}

/// A mate connector at the middle of a straight edge of an extrude's start cap points along the sketch line it was
/// drawn as, from its start to its end, whichever way the part's edge runs (c2-surf-workshop-knifehandle's Move face 1
/// turns about one: the other way, its face left the part).
#[test]
fn a_connector_on_a_cap_edge_points_along_its_sketch_line() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts = [(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)];
    polyline(&mut sk, &pts, true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        let mid = DVec3::new(mm(a.0 + b.0) * 0.5, mm(a.1 + b.1) * 0.5, 0.0);
        let edge = edge_near(&r, 0, mid);
        let mut t = Studio { ps: s.ps.clone(), ..Studio::new() };
        t.add("mateConnector", move |p| {
            p.set("originQuery", q(edge));
            p.set("entityInferenceType", en("MID_POINT"));
        });
        let z = t.ok().context.connectors[0].z;
        let want = DVec3::new(b.0 - a.0, b.1 - a.1, 0.0).normalize();
        assert!((z - want).length() < 1e-9, "edge {i}: z {z} vs the line's {want}");
    }
}

/// A sweep's start cap lies on its planar profile's own plane, so a sweep added to a part whose face lies there merges
/// its cap into that face (asm-isaac-ball's GearLab helical gear: its teeth's caps a hair off the gear's ends stayed
/// 80 faces of their own, 363 faces, live 283): a square swept along a helix from a block's y = 0 face leaves one face
/// there.
#[test]
fn a_helical_sweeps_start_cap_merges_with_the_face_it_starts_on() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, -20.0), (40.0, -20.0), (40.0, 20.0), (0.0, 20.0)], true);
    let block = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let region = s.region(block);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("15 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    let ring = sk.add_circle(DVec2::ZERO, mm(20.0));
    let base = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    s.add("helix", move |p| {
        p.set("axisType", en("CIRCLE"));
        p.set("edge", q(Reference::SketchEntity { sketch: base, entity: ring.0 }));
        p.set("pathType", en("TURNS"));
        p.set("revolutions", expr("0.25"));
        p.set("height", expr("10 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(18.0, -2.0), (22.0, -2.0), (22.0, 2.0), (18.0, 2.0)], true);
    let square = s.sketch(Reference::Plane(DatumPlane::Front), sk);
    let square = s.region(square);
    let r = s.ok();
    let helix = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| Reference::Body(b.id.clone())).expect("the helix");
    s.add("sweep", move |p| {
        p.set("profiles", q(square));
        p.set("path", q(helix));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    let b = r.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
    let on_front = b.shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(p)) if p.unit_normal().y.abs() > 1.0 - 1e-12 && p.origin.y.abs() < 1e-9)).count();
    assert_eq!(on_front, 1, "the block's face and the cap one face");
}

/// Face pattern of a pocket whose opening lies on a cylinder split into two faces (c2-config-parts-pulleys' tooth
/// groove: its rim's cylinder and the chamfers at its ends, "Failed to create pattern"): the opening is capped on the
/// cylinder; 4 pockets round the axis take 4 × the seed's volume.
#[test]
fn face_pattern_caps_a_pocket_on_a_split_cylinder() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(20.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let z10 = top_plane_at(&mut s, 10.0);
    let r = s.ok();
    let side = cylinder_face(&r, 0);
    s.add("splitPart", move |p| {
        p.set("splitType", en("FACE"));
        p.set("faceTargets", q(side));
        p.set("faceTools", q(Reference::FeaturePlane(z10)));
    });
    // A 6 × 10 mm pocket into the side at y = ±20, 2 mm deep at its middle (to |y| = 18).
    let back = s.add("cPlane", move |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Front)));
        p.set("offset", expr("25 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-3.0, 5.0), (3.0, 5.0), (3.0, 15.0), (-3.0, 15.0)], true);
    let pocket = s.sketch(Reference::FeaturePlane(back), sk);
    let region = s.region(pocket);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("operationType", en("REMOVE"));
        p.set("defaultScope", ParamValue::Bool(true));
        p.set("symmetric", ParamValue::Bool(true));
        p.set("depth", expr("14 mm"));
    });
    let r = s.ok();
    let v_seed = volume(&r, 0);
    let rr: f64 = mm(20.0);
    let prim = |x: f64| (x * (rr * rr - x * x).sqrt() + rr * rr * (x / rr).asin()) / 2.0;
    let seed_pocket = mm(10.0) * ((prim(mm(3.0)) - prim(mm(-3.0))) - mm(18.0) * mm(6.0));
    assert!(near(v_seed, PI * rr * rr * mm(20.0) - seed_pocket, 1e-12), "seed {} vs {}", v_seed * 1e9, (PI * rr * rr * mm(20.0) - seed_pocket) * 1e9);
    let faces: Vec<Reference> = r.context.bodies[0]
        .shape
        .faces()
        .iter()
        .enumerate()
        .filter(|(_, f)| f.centroid().is_ok_and(|c| c.y.abs() > mm(17.0) && c.y.abs() < mm(19.5) && c.x.abs() <= mm(3.0) + 1e-9))
        .map(|(i, _)| Reference::Face((*r.context.bodies[0].faces[i]).clone()))
        .collect();
    assert_eq!(faces.len(), 5, "the pocket's faces");
    let mut ax = noshape_sketch::Sketch::new();
    let axis = polyline(&mut ax, &[(0.0, 0.0), (0.0, 10.0)], false);
    let axis_sketch = s.sketch(Reference::Plane(DatumPlane::Front), ax);
    s.add("circularPattern", move |p| {
        p.set("patternType", en("FACE"));
        p.set("faces", ParamValue::Query(faces));
        p.set("axis", entities(axis_sketch, &axis));
        p.set("instanceCount", expr("4"));
    });
    let v = volume(&s.ok(), 0);
    assert!(near(v, PI * rr * rr * mm(20.0) - 4.0 * seed_pocket, 1e-12), "{} mm³", v * 1e9);
}

/// asm-isaac-ball's a2e4a2 Chamfer 2 on Part 1 as Extrude 11 leaves it: Two offsets 5.5 / 6 on a slot's concave 7 mm
/// corner that a hole runs through. Live (q-isaac-ch2): the corner filled, +40.31 mm³ (the 5.5 x 6 x 7 prism less the
/// hole), one chamfer plane of 19.888 mm² the hole pierces, 53 faces (OCCT's took 568 mm³ off).
#[test]
fn a_concave_chamfer_a_hole_runs_through_fills_the_corner_as_live() {
    let brep = include_str!("data/isaac-chamfer2-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(7.0), mm(1e-3)) && i.start.distance(DVec3::new(mm(-208.904), mm(13.25), mm(80.177))) < mm(1e-2))).expect("the corner");
    let edge = Reference::Edge((*b.edges[e]).clone());
    s.add("chamfer", move |p| {
        p.set("entities", ParamValue::Query(vec![edge]));
        p.set("chamferType", en("TWO_OFFSETS"));
        p.set("width1", expr("5.5 mm"));
        p.set("width2", expr("6 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert_eq!(shape.faces().len(), 53);
    let v = volume(&r, 0) * 1e9;
    assert!((41577.89..41610.15).contains(&v), "{v} mm³ (live 41594.47)");
    let slanted: Vec<f64> = shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.x.abs() > 0.5 && p.normal.z.abs() > 0.5)).map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect();
    assert!(slanted.len() == 1 && (slanted[0] - 19.888).abs() < 0.01, "chamfer faces {slanted:?} mm² (live 19.888)");
}

/// c2-surf-intro's derived car (Part Studio b7635b) Fillet 1: 0.6 in on the right top edge of a closed 5-face solid of
/// lofts, tangent propagation on (with it the left top edge, the two meeting tangent at the nose). Live: 7/14/9,
/// 1289903.86 mm³, 81479.51 mm² (ours was "Failed to fillet selections.": OCCT's fillet came out inside out).
#[test]
fn a_cars_top_edges_round_along_their_tangent_chain_as_live() {
    let brep = include_str!("data/car-fillet1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let lens: Vec<f64> = b.shape.edges().iter().map(|e| e.edge_info().map(|i| i.length * 1e3).unwrap_or(0.0)).collect();
    assert!((lens[2] - 296.776).abs() < 0.01, "{lens:?}");
    let picked: Vec<Reference> = [2].into_iter().map(|k| Reference::Edge((*b.edges[k]).clone())).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("0.6 in"));
        p.set("tangentPropagation", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (7, 14, 9));
    // The round's ends on the rear face: its ball rolls on the sides carried on tangentially past it (live x ±33.941).
    let rear: Vec<f64> = shape.vertices().iter().map(|v| v.vertex_point().unwrap() * 1e3).filter(|p| (p.y - 254.0).abs() < 1e-3 && p.z > 25.0).map(|p| p.x).collect();
    assert!(rear.len() == 2 && rear.iter().all(|x| (x.abs() - 33.941).abs() < 0.002), "{rear:?} (live ±33.941)");
    let area: f64 = shape.faces().iter().map(|f| f.area().unwrap() * 1e6).sum();
    assert!((area - 81479.51).abs() < 1.0, "{area} mm² (live 81479.51)");
    // (The loft under it is already 2.1 mm² of area off live's Loft 4: its volume within 0.03 %.)
    let v = volume(&r, 0) * 1e9;
    assert!((v - 1289903.86).abs() < 1289903.86 * 3e-4, "{v} mm³ (live 1289903.86)");
}

/// asm-suspension's Joint (805e29) Fillet 1 on the Knuckle as Extrude 3 leaves it: r 40 on four concave lines where
/// parallel cylinders meet, each round a cylinder. Live: 17/34/16, 395393.54 mm³, its edges exact: 8 lines along the
/// rounds and circles on the end planes (ours were OCCT's B-splines, the faces already cylinders).
#[test]
fn rounds_between_parallel_cylinders_have_exact_edges_as_live() {
    let brep = include_str!("data/suspension-knuckle-fillet1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let picked: Vec<Reference> = b.shape.edges().iter().enumerate().filter(|(_, e)| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && near(i.length, mm(60.0), mm(1e-3)) && near(i.start.y.abs(), mm(13.642), mm(1e-2)))).map(|(k, _)| Reference::Edge((*b.edges[k]).clone())).collect();
    assert_eq!(picked.len(), 4);
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("40 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (17, 34, 16));
    let v = volume(&r, 0) * 1e9;
    assert!((v - 395393.54).abs() < 0.05, "{v} mm³");
    let ef = shape.edge_faces().unwrap();
    let kinds: Vec<_> = shape.edges().iter().enumerate().filter(|(k, _)| ef[*k].len() == 2).filter_map(|(_, e)| e.edge_info().ok()).map(|i| i.curve).collect();
    assert!(kinds.iter().all(|c| matches!(c, noshape_kernel::Curve::Line { .. } | noshape_kernel::Curve::Circle { .. })), "{kinds:?}");
    assert_eq!(kinds.iter().filter(|c| matches!(c, noshape_kernel::Curve::Line { .. })).count(), 8);
}

/// asm-suspension's Lower Control Arm (studio dbd26f) Fillet 3: R 7.5 on 31 edges where two plates meet a bushing tube
/// (R 22.5), their edges already rounded R 7.5. Live (q-susp-lca-f3): 17/43/26 -> 70/156/86, 1763356.88 mm³; at each of
/// the 8 plate / tube corners one 3-sided canal face of 158.817 mm² (OCCT's patch 241.32 mm²), the plate-edge rounds run
/// on to the tube (3890.94 mm²), the tube one face of 33232.9 mm².
#[test]
fn rounds_running_into_a_tube_close_on_canals_as_live() {
    let brep = include_str!("data/suspension-lca-fillet3-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    let picked: Vec<Reference> = [3, 5, 7, 9].into_iter().chain(17..=43).map(|k| Reference::Edge((*b.edges[k]).clone())).collect();
    let part = b.shape.clone();
    let was = part.to_brep_bytes().unwrap();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("7.5 mm"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1);
    let shown = shape.shown_topology().unwrap();
    let areas: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() / (mm(1.0) * mm(1.0))).collect();
    let count = |a: f64, tol: f64| areas.iter().filter(|x| (**x - a).abs() < tol).count();
    assert_eq!(count(158.817, 0.1), 8, "canals {:?}", areas.iter().filter(|a| (150.0..250.0).contains(*a)).collect::<Vec<_>>());
    assert_eq!(count(3890.94, 0.1), 2, "plate-edge rounds run on to the tube");
    assert_eq!(count(33232.9, 1.0), 1, "the tube");
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (70, 156, 86));
    let v = volume(&r, 0) * 1e9;
    assert!((v - 1763356.88).abs() < 12.0, "{v} mm³ (live 1763356.88)");
    assert!(part.to_brep_bytes().unwrap() == was, "the part before the round was changed");
}

/// c2-surf-workshop-mutualtrim's Fillet 1: the edge where its two mutually trimmed surfaces meet, a curvature round
/// (3 mm, 0.4), stays one surface. Live: 3/6/4, faces 302.42, 1663.35, 7349.65 mm² (ours was "Failed to fillet
/// selections.": its touch curves split the sheet into faces of no area).
#[test]
fn a_surfaces_round_between_its_trimmed_halves_stays_a_surface_as_live() {
    let brep = include_str!("data/mutualtrim-fillet1-input.brep").to_string();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    assert_eq!((b.shape.solids().len(), b.shape.faces().len()), (0, 2));
    let lens: Vec<f64> = b.shape.edges().iter().map(|e| e.edge_info().map(|i| i.length * 1e3).unwrap_or(0.0)).collect();
    let k = lens.iter().position(|l| (l - 156.023).abs() < 0.01).expect("the trimmed halves' common edge");
    let picked = vec![Reference::Edge((*b.edges[k]).clone())];
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("1 mm"));
        p.set("nonCircularRadius", expr("3 mm"));
        p.set("crossSection", en("CURVATURE"));
        p.set("magnitude", expr("0.4"));
        p.set("tangentPropagation", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().is_empty() && shape.shells().len() == 1);
    let shown = shape.shown_topology().unwrap();
    assert_eq!((shape.faces().len(), shown.edge_count(), shown.vertices.iter().filter(|v| **v).count()), (3, 6, 4));
    let mut areas: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
    areas.sort_by(f64::total_cmp);
    // (The curvature round's section is ours, not Parasolid's: within 0.5 %.)
    for (a, live) in areas.iter().zip([302.42, 1663.35, 7349.65]) {
        assert!((a - live).abs() < live * 5e-3, "{areas:?} mm² (live 302.42, 1663.35, 7349.65)");
    }
}

/// Live c2-cov-external-thread: a thread's chamfer and undercut are std's. A Ø6.35 × 30 mm rod, ANSI 1/4-20 Blind
/// 12 mm with a 0.5 mm × 30° chamfer at its top: 5 faces / 4 edges, 946.1501 mm³; a Ø8 × 25 mm rod, ISO M8 Up to
/// next with a 6.5 × 3 mm undercut: 5 faces / 4 edges, 1205.3898 mm³. On a Ø6.2 rod the 1/4 thread's size is no
/// exact match, said once (ui-parity external-thread-chamfer-undercut: our check and std's each said it).
#[test]
fn an_external_threads_chamfer_and_undercut_cut_the_rod() {
    // (rod radius mm, height, standard, thread parameters, live mm³, message)
    type Case<'a> = (f64, &'a str, [&'a str; 2], &'a [(&'a str, ParamValue)], Option<f64>, &'a str);
    let chamfer = [("depthType", en("Blind")), ("threadDepth", expr("12 mm")), ("addChamfer", ParamValue::Bool(true)), ("chamferWidth", expr("0.5 mm")), ("chamferAngle", expr("30 deg"))];
    let cases: [Case; 3] = [
        (3.175, "30 mm", ["ANSI", "1/4"], &chamfer, Some(946.1501126534241), ""),
        (4.0, "25 mm", ["ISO", "M8"], &[("depthType", en("UpToNext")), ("addUndercut", ParamValue::Bool(true)), ("undercutDiameter", expr("6.5 mm")), ("undercutLength", expr("3 mm"))], Some(1205.389831274235), ""),
        (3.1, "30 mm", ["ANSI", "1/4"], &chamfer, None, "Exact match for thread size not found."),
    ];
    for (r, h, standard, set, live, said) in cases {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, mm(r));
        let sketch = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sketch);
        s.add("extrude", |p| {
            p.set("entities", q(region));
            p.set("depth", expr(h));
        });
        let res = s.regen();
        let top = mm(h.trim_end_matches(" mm").parse().unwrap());
        let edge = edge_near(&res, 0, DVec3::new(mm(r), 0.0, top));
        s.add("externalThread", |p| {
            p.set("entities", q(edge));
            p.set("branchOfStandard", ParamValue::Lookup(standard.iter().map(|x| x.to_string()).collect()));
            for (k, v) in set {
                p.set(k, v.clone());
            }
        });
        let (status, message) = s.last_status();
        assert_ne!(status, FeatureStatus::Error, "{standard:?}: {message}");
        assert_eq!(message, said, "{standard:?} on Ø{}", 2.0 * r);
        let res = s.regen();
        let b = &res.context.bodies[0];
        assert_eq!((b.shape.faces().len(), b.shape.shown_topology().unwrap().edge_count()), (5, 4), "{standard:?}");
        // Every shown edge a circle, as live's (the undercut's offset edges too).
        let shown = b.shape.shown_topology().unwrap().edges;
        let odd: Vec<String> = b.shape.edges().iter().zip(&shown).filter(|(_, s)| **s).map(|(e, _)| e.edge_curve()).filter(|c| !matches!(c, Ok(noshape_kernel::Curve::Circle { .. }) | Ok(noshape_kernel::Curve::Line { .. }))).map(|c| format!("{c:?}").chars().take(60).collect()).collect();
        assert!(odd.is_empty(), "{standard:?}: {odd:?}");
        if let Some(live) = live {
            assert!(near(volume(&res, 0) * 1e9, live, 1e-3), "{standard:?}: {} mm³, live {live}", volume(&res, 0) * 1e9);
        }
    }
}

/// Live errors-1123's boss-block: block x -20..20, y -15..15, z 0..10, an Ø8 boss at x 10 to z 20.
fn boss_block() -> Studio {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(10.0), 0.0), mm(4.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
        p.set("operationType", ParamValue::Enum("ADD".into()));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    s
}

/// The face of part `bi` nearest `p`.
fn face_nearest(r: &RegenResult, bi: usize, p: DVec3) -> Reference {
    let b = &r.context.bodies[bi];
    let off = |f: &noshape_kernel::Shape| f.project_point(p).unwrap().point.distance(p);
    let i = b.shape.faces().iter().enumerate().min_by(|x, y| off(x.1).total_cmp(&off(y.1))).unwrap().0;
    Reference::Face((*b.faces[i]).clone())
}

/// The imported `brep`'s face nearest `at` (mm) moved by `d` mm along its normal: the volume the part gained (mm³), or None where the
/// feature fails.
fn face_moved(brep: &str, at: [f64; 3], d: f64) -> Option<f64> {
    part_with_face_moved(brep, at, d).map(|(before, part)| part.volume().unwrap() * 1e9 - before)
}

/// The imported `brep`'s volume (mm³), and the part with its face nearest `at` moved by `d` mm.
fn part_with_face_moved(brep: &str, at: [f64; 3], d: f64) -> Option<(f64, noshape_kernel::Shape)> {
    let mut s = Studio::new();
    let brep = brep.to_string();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let before = volume(&r, 0) * 1e9;
    let face = face_nearest(&r, 0, DVec3::from(at) * 1e-3);
    s.add("moveFace", move |p| {
        p.set("moveFaces", ParamValue::Query(vec![face]));
        p.set("offsetDistance", expr(&format!("{} mm", d.abs())));
        p.set("oppositeDirection", ParamValue::Bool(d < 0.0));
    });
    if s.last_status().0 == FeatureStatus::Error {
        return None;
    }
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid() && shape.solids().len() == 1, "{at:?} by {d} mm");
    Some((before, shape.clone()))
}

/// The end of a bar with a groove whose rounds touch each other, moved out and in: every round goes on along the bar, and
/// the volume changes by the end's area times the distance. With the rounds removed and rolled again only the bar's own
/// corner came back (c2-config-parts-linear-rail: 12 of 12 lost, 78 mm³ more instead of 5.5).
#[test]
fn a_grooved_bars_end_moves_along_its_touching_rounds() {
    use noshape_kernel::{Plane, Segment2d, extrude, make_face_2d};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};
    let at = |x: f64, y: f64| DVec2::new(mm(x), mm(y));
    let turn = 20f64.to_radians();
    // From the wall (x 10) round into the groove and round into its slanted floor, up to z `mid`; mirrored above.
    let (a, b) = (DVec2::new(9.0, 3.0), DVec2::new(9.0, 3.0) + 3.0 * DVec2::from_angle(FRAC_PI_3));
    let floor = b - 2.0 * DVec2::from_angle(turn);
    let apex = floor + DVec2::new(-turn.sin(), turn.cos());
    let up = |p: DVec2| DVec2::new(p.x, 2.0 * apex.y - p.y);
    let arc = |c: DVec2, r: f64, from: f64, to: f64| Segment2d::Arc { center: at(c.x, c.y), radius: mm(r), start_angle: from, end_angle: to };
    let line = |p: DVec2, q: DVec2| Segment2d::Line { a: at(p.x, p.y), b: at(q.x, q.y) };
    let top = up(DVec2::ZERO).y;
    let profile = [
        line(DVec2::new(1.0, 0.0), DVec2::new(10.0, 0.0)),
        line(DVec2::new(10.0, 0.0), DVec2::new(10.0, 3.0)),
        arc(a, 1.0, 0.0, FRAC_PI_3),
        arc(b, 2.0, PI + turn, PI + FRAC_PI_3),
        line(floor, apex),
        line(apex, up(floor)),
        arc(up(b), 2.0, PI - FRAC_PI_3, PI - turn),
        arc(up(a), 1.0, -FRAC_PI_3, 0.0),
        line(DVec2::new(10.0, top - 3.0), DVec2::new(10.0, top)),
        line(DVec2::new(10.0, top), DVec2::new(0.0, top)),
        line(DVec2::new(0.0, top), DVec2::new(0.0, 1.0)),
        arc(DVec2::ONE, 1.0, PI, PI + FRAC_PI_2),
    ];
    let end = make_face_2d(&Plane::from_normal(DVec3::ZERO, DVec3::Z), &profile, &[]).unwrap();
    let bar = extrude(&end, DVec3::Z * mm(30.0)).unwrap().shape;
    let brep = String::from_utf8(bar.to_brep_bytes().unwrap()).unwrap();
    let area = end.area().unwrap() * 1e6;
    for d in [0.1, 1.0, -0.1, -1.0] {
        let got = face_moved(&brep, [4.0, 5.0, 30.0], d);
        assert!(got.is_some_and(|g| (g - area * d).abs() < 1e-3), "{d} mm: {got:?}, not {}", area * d);
    }
}

/// Faces beside chamfers and rounds (qa's cli-chamfer-hang-pre and cli-delete-crash) moved 0.1 mm: with their corners looked for
/// from where they were, the first two came out 1160 mm³ bigger instead of 68 smaller and the fourth 1171 mm³ smaller instead of
/// 3.8 bigger, valid each. The third and the fifth only build that way.
#[test]
fn a_moved_face_adds_or_takes_what_it_sweeps() {
    let ribs = include_str!("data/move-face-chamfered-ribs.brep");
    let block = include_str!("data/move-face-mirrored-block.brep");
    let cases = [
        (ribs, [-60.0, 20.0, -11.5], -0.1, -68.0),
        (ribs, [60.0, 20.0, 11.5], -0.1, -68.0),
        (ribs, [0.0, 20.0, -20.0], 0.1, 457.380),
        (block, [22.6805, 24.2207, 0.0], 0.1, 3.82),
        (block, [0.0035, 21.0164, -18.0], -0.1, -355.576),
    ];
    let mut wrong = Vec::new();
    for (brep, at, d, want) in cases {
        let got = face_moved(brep, at, d);
        if !got.is_some_and(|g| (g - want).abs() < 0.01) {
            wrong.push((at, got, want));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The top of a block with a chamfered edge moved in as deep as the chamfer and deeper: the chamfer is gone and the side
/// behind it goes on to the top (live hm1226-mfoff-cham: 6 faces, 25325.194 and 22875.935 mm³), no wall round its place.
/// Less deep, or out, the chamfer stays.
#[test]
fn a_chamfer_a_moved_top_swallows_is_gone() {
    use noshape_kernel::{ChamferSpec, Plane, chamfer, draft, make_box_corners};
    let b = make_box_corners(DVec3::ZERO, DVec3::new(mm(40.0), mm(30.0), mm(20.0))).unwrap();
    let top = Plane::from_normal(DVec3::Z * mm(20.0), DVec3::Z);
    let sides: Vec<_> = b.faces().into_iter().filter(|f| f.face_plane().unwrap().unwrap().unit_normal().z.abs() < 0.5).collect();
    let block = draft(&b, &sides, DVec3::Z, &top, 5f64.to_radians()).unwrap().shape;
    let middle = |e: &noshape_kernel::Shape| {
        let i = e.edge_info().unwrap();
        e.point_at((i.first_param + i.last_param) / 2.0).unwrap()
    };
    let long: Vec<_> = block.edges().into_iter().filter(|e| (middle(e) - DVec3::new(mm(20.0), 0.0, mm(20.0))).length() < 1e-6).collect();
    let part = chamfer(&block, &long, ChamferSpec::Equal(mm(1.0)), &[]).unwrap().shape;
    assert_eq!(part.faces().len(), 7);
    let brep = String::from_utf8(part.to_brep_bytes().unwrap()).unwrap();
    // The block from `z` under its old top down.
    let below = |z: f64| {
        let (t, to) = (5f64.to_radians().tan(), |k: i32| 20f64.powi(k) - z.powi(k));
        1200.0 * to(1) + 70.0 * t * to(2) + 4.0 * t * t * to(3) / 3.0
    };
    for d in [-1.0, -3.0] {
        let (_, r) = part_with_face_moved(&brep, [20.0, 16.0, 20.0], d).unwrap();
        let v = r.volume().unwrap() * 1e9;
        assert!(r.faces().len() == 6 && (v - below(-d)).abs() < 1e-3, "{d} mm: {} faces, {v} mm³, not {}", r.faces().len(), below(-d));
    }
    for d in [-0.5, 1.0] {
        assert_eq!(part_with_face_moved(&brep, [20.0, 16.0, 20.0], d).unwrap().1.faces().len(), 7, "{d} mm");
    }
}

/// Moving or deleting a part's faces leaves the part itself as it was, to the last tolerance: the feature before it still
/// holds that part, and a second Move face after a deleted first one came out otherwise than in a fresh session (c2-housing-draft:
/// an Error).
#[test]
fn moving_or_deleting_faces_never_writes_into_the_part() {
    use noshape_kernel::{Shape, Transform, delete_faces, tweak_faces, tweak_faces_anywhere};
    let parts = [include_str!("data/move-face-chamfered-ribs.brep"), include_str!("data/move-face-mirrored-block.brep"), include_str!("data/move-face-across-ribs.brep")];
    // (Less the shapes' "checked" flags, which a look at their validity sets.)
    let text = |s: &Shape| -> Vec<String> {
        let flags = |l: &str| l.len() == 7 && l.bytes().all(|b| b == b'0' || b == b'1');
        let all = String::from_utf8(s.to_brep_bytes().unwrap()).unwrap();
        all.lines().map(|l| if flags(l) { format!("{}-{}", &l[..2], &l[3..]) } else { l.to_string() }).collect()
    };
    let (mut built, mut left_alone, mut anew) = ([0; 3], 0, 0);
    for brep in parts {
        let part = Shape::from_brep_bytes(brep.as_bytes()).unwrap();
        let was = text(&part);
        let corners = |f: &Shape| -> Vec<u64> { f.vertices().iter().map(Shape::hash_code).collect() };
        for f in part.faces().iter().filter(|f| f.is_planar()).take(12) {
            let n = f.face_plane().unwrap().unwrap().unit_normal();
            let by = Transform::Matrix(glam::DMat4::from_translation(n * mm(0.1)));
            let one = std::slice::from_ref(f);
            for (i, r) in [tweak_faces(&part, one, &by), tweak_faces_anywhere(&part, one, &by), delete_faces(&part, one)].into_iter().enumerate() {
                built[i] += usize::from(r.is_ok());
                // Moved, the faces that don't meet the moved one stay the part's own and keep their display meshes, but for the
                // few OCCT's modifier makes anew.
                if let (0, Ok(r)) = (i, &r) {
                    let now: Vec<u64> = r.shape.faces().iter().map(Shape::hash_code).collect();
                    let moved = corners(f);
                    for g in part.faces().iter().filter(|g| corners(g).iter().all(|c| !moved.contains(c))) {
                        let own = now.contains(&g.hash_code());
                        left_alone += usize::from(own);
                        anew += usize::from(!own);
                    }
                }
                assert!(text(&part) == was, "way {i} on the face at {:?}", f.centroid().unwrap() * 1e3);
            }
        }
    }
    assert!(built.iter().all(|&n| n > 5) && left_alone > 50 && anew * 20 < left_alone, "{built:?} {left_alone} {anew}");
}

/// A large slanted face whose neighbours run across it (qa's cli-draft-segv) moved out by each distance adds its own area
/// times the distance; moved in it builds too. At 1 and 3 mm its first tweak left an edge behind and the feature failed.
#[test]
fn a_face_with_edges_ending_on_it_moves_by_its_area() {
    let brep = include_str!("data/move-face-across-ribs.brep");
    for (mm_out, inward) in [(0.1, false), (1.0, false), (3.0, false), (0.1, true), (1.0, true), (3.0, true)] {
        let mut s = Studio::new();
        s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep.into())));
        let r = s.ok();
        let before = volume(&r, 0) * 1e9;
        let face = face_nearest(&r, 0, DVec3::new(mm(1.0988), mm(17.37), mm(-35.2754)));
        s.add("moveFace", move |p| {
            p.set("moveFaces", ParamValue::Query(vec![face]));
            p.set("offsetDistance", expr(&format!("{mm_out} mm")));
            p.set("oppositeDirection", ParamValue::Bool(inward));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.solids().len() == 1, "{mm_out} mm, inward {inward}");
        let (moved, by) = (volume(&r, 0) * 1e9 - before, 2648.974566 * mm_out);
        println!("{mm_out} mm, inward {inward}: {} faces, {moved:.4} mm³", shape.faces().len());
        if inward {
            assert!(moved < -0.95 * by && moved > -by, "{mm_out} mm in: {moved} mm³ (the face sweeps {by})");
        } else {
            assert!((moved - by).abs() < 1e-3 * by, "{mm_out} mm out: {moved} mm³ (the face sweeps {by})");
        }
    }
}

/// Live errors-1123 move-face on boss-block (block x -20..20, y -15..15, z 0..10, Ø8 boss at x 10 to z 20): the +x side
/// offset 40 mm in leaves nothing and fails ("Could not offset selected faces as requested."); the top offset 10 or
/// 15 mm in builds; the boss's cylinder offset 4 or 6 mm in builds with the boss gone.
#[test]
fn move_face_on_the_boss_block_as_live() {
    let side = Some(DVec3::new(mm(20.0), 0.0, mm(5.0)));
    let top = Some(DVec3::new(0.0, mm(10.0), mm(10.0)));
    for (case, at, dist, ok, vol) in [("side-through", side, "40 mm", false, None), ("zero", top, "10 mm", true, None), ("collapse", top, "15 mm", true, None), ("cyl-r0", None, "4 mm", true, Some(12000.0)), ("cyl-neg", None, "6 mm", true, Some(12000.0))] {
        let mut s = boss_block();
        let r = s.ok();
        let face = match at {
            Some(p) => face_nearest(&r, 0, p),
            None => cylinder_face(&r, 0),
        };
        s.add("moveFace", move |p| {
            p.set("moveFaces", ParamValue::Query(vec![face]));
            p.set("offsetDistance", expr(dist));
            p.set("oppositeDirection", ParamValue::Bool(true));
        });
        let st = s.last_status();
        if !ok {
            assert_eq!(st, (FeatureStatus::Error, "Could not offset selected faces as requested.".to_string()), "{case}");
            continue;
        }
        assert_eq!(st.0, FeatureStatus::Ok, "{case}: {st:?}");
        let Some(live) = vol else { continue };
        let r = s.regen();
        assert_eq!(r.context.bodies.len(), 1, "{case}");
        assert!(near(volume(&r, 0) * 1e9, live, 1e-3), "{case}: {} mm³", volume(&r, 0) * 1e9);
    }
}

fn block_side(r: &RegenResult) -> Reference {
    face_nearest(r, 0, DVec3::new(mm(-20.0), 0.0, mm(5.0)))
}

/// A boss's whole wall removed alone can't open the part: an error, the part marked (live sh124-cyl-side; seed 1223's
/// (d)/(e)). With another face removed that isn't next to it, it stays whole (live seed 1223's Shell 2, (c)): as if that
/// face alone.
#[test]
fn shell_keeps_a_boss_wall_whole_as_live() {
    let shell = |faces: fn(&RegenResult) -> Vec<Reference>| {
        let mut s = boss_block();
        let faces = faces(&s.ok());
        s.add("shell", move |p| {
            p.set("entities", ParamValue::Query(faces));
            p.set("thickness", expr("1 mm"));
        });
        s
    };
    let mut wall = shell(|r| vec![cylinder_face(r, 0)]);
    assert_eq!(wall.last_status(), (FeatureStatus::Error, "Could not shell part with selections.".to_string()));
    let st = wall.regen().display.features.last().cloned().unwrap();
    assert_eq!(st.error_parts.len(), 1);
    let mut both = shell(|r| vec![cylinder_face(r, 0), block_side(r)]);
    let mut alone = shell(|r| vec![block_side(r)]);
    let (rb, ra) = (both.ok(), alone.ok());
    assert!(near(volume(&rb, 0), volume(&ra, 0), 1e-12), "{} vs {} mm³", volume(&rb, 0) * 1e9, volume(&ra, 0) * 1e9);
    assert_eq!(rb.context.bodies[0].shape.faces().len(), ra.context.bodies[0].shape.faces().len());
}

/// Walls that just touch along a sheet leave the part as it was; along a line, or any thicker, the Shell is an error (live
/// shell-walls-fill-1224, shell-walls-touch-1224).
#[test]
fn shell_whose_walls_touch_keeps_the_part_as_live() {
    for (a, b, h, front, t, ok) in [
        (60.0, 40.0, 3.0, true, "1.5 mm", true), (60.0, 40.0, 3.0, true, "1.51 mm", false), (60.0, 40.0, 3.0, false, "3 mm", true),
        (60.0, 40.0, 3.0, false, "4 mm", false), (40.0, 30.0, 60.0, false, "15 mm", true), (40.0, 40.0, 40.0, false, "20 mm", false),
    ] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(&format!("{h} mm")));
        });
        let r = s.ok();
        let was = volume(&r, 0);
        let at = if front { DVec3::new(mm(a / 2.0), 0.0, mm(h / 2.0)) } else { DVec3::new(mm(a / 2.0), mm(b / 2.0), mm(h)) };
        let face = face_nearest(&r, 0, at);
        s.add("shell", move |p| {
            p.set("entities", ParamValue::Query(vec![face]));
            p.set("thickness", expr(t));
        });
        let status = s.last_status();
        assert_eq!(status.0 == FeatureStatus::Ok, ok, "{a} x {b} x {h} at {t}: {status:?}");
        if ok {
            assert!(near(volume(&s.ok(), 0), was, 1e-9), "{a} x {b} x {h} at {t}");
        }
    }
}

/// Live seed 1223 (b) (live/bool/shell-1223-1209): a block x 0..12.12, y ±5.88, z ±7.44 with an r 5.37 boss from
/// z 4.5 to 23.13 shelled 1.5 mm outward without the boss's wall and the block's top next to it: an error.
#[test]
fn shell_outward_without_a_boss_wall_and_the_top_next_to_it_errors_as_live() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-5.88, -7.44), (5.88, -7.44), (5.88, 7.44), (-5.88, 7.44)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Right), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("12.1158 mm"));
    });
    let pl = s.add("cPlane", |p| {
        p.set("entities", q(Reference::Plane(DatumPlane::Top)));
        p.set("offset", expr("4.5 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(mm(0.19), mm(2.99)), mm(5.37));
    let sid = s.sketch(Reference::FeaturePlane(pl), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("18.6267 mm"));
        p.set("operationType", ParamValue::Enum("ADD".into()));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    assert!(near(volume(&r, 0) * 1e9, 3693.0759, 1e-4), "{} mm³", volume(&r, 0) * 1e9);
    let faces = vec![face_nearest(&r, 0, DVec3::new(mm(-5.18), mm(2.99), mm(15.0))), face_nearest(&r, 0, DVec3::new(mm(10.0), 0.0, mm(7.44)))];
    s.add("shell", move |p| {
        p.set("entities", ParamValue::Query(faces));
        p.set("thickness", expr("1.5 mm"));
        p.set("oppositeDirection", ParamValue::Bool(true));
    });
    assert_eq!(s.last_status().0, FeatureStatus::Error, "{:?}", s.last_status());
}

/// Live errors-1123 lp-dist0: an Add part pattern 0 mm apart changes nothing: an info ("Boolean resulted in no geometry
/// change. …") and its instances drawn dark red over the part.
#[test]
fn an_add_pattern_changing_nothing_draws_its_instances_red() {
    let mut s = boss_block();
    let part = s.ok().context.bodies[0].id.clone();
    s.add("linearPattern", move |p| {
        p.set("entities", q(Reference::Body(part)));
        p.set("directionOne", q(Reference::Plane(DatumPlane::Right)));
        p.set("distance", expr("0 mm"));
        p.set("instanceCount", expr("3"));
        p.set("operationType", en("ADD"));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let res = s.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.clone().unwrap_or_default()), (FeatureStatus::Info, "Boolean resulted in no geometry change. The parts either do not intersect or are totally contained.".to_string()));
    let m = st.error_mesh.as_ref().expect("the instances");
    let (lo, hi) = m.positions.iter().map(|p| p[2] as f64).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    assert!((lo - 0.0).abs() < 1e-6 && (hi - mm(20.0)).abs() < 1e-6, "{lo} {hi}");
}

/// Live appearance-1123 Q5: a Split's pieces keep their part's name and colour (new ids); a pattern's copies its
/// colour, not its name.
#[test]
fn split_pieces_and_pattern_copies_keep_their_parts_appearance() {
    use noshape_model::partstudio::{Appearance, PartProperties};
    let red = [1.0, 0.0, 0.0, 1.0];
    let props = PartProperties { name: Some("Red block".into()), appearance: Some(Appearance { color: red }), ..Default::default() };
    let mut s = boss_block();
    let part = s.ok().context.bodies[0].id.clone();
    s.ps.part_properties.insert(part.clone(), props.clone());
    let p1 = part.clone();
    s.add("splitPart", move |p| {
        p.set("targets", q(Reference::Body(p1)));
        p.set("tool", q(Reference::Plane(DatumPlane::Right)));
    });
    let res = s.regen();
    let parts: Vec<(String, [f32; 4])> = res.display.bodies.iter().map(|b| (b.name.clone(), b.color)).collect();
    assert_eq!(parts, vec![("Red block".to_string(), red); 2]);
    assert!(res.display.bodies.iter().all(|b| b.id != part), "new ids");
    let mut s = boss_block();
    let part = s.ok().context.bodies[0].id.clone();
    s.ps.part_properties.insert(part.clone(), props);
    s.add("linearPattern", move |p| {
        p.set("entities", q(Reference::Body(part)));
        p.set("directionOne", q(Reference::Plane(DatumPlane::Right)));
        p.set("distance", expr("60 mm"));
        p.set("instanceCount", expr("2"));
        p.set("operationType", en("NEW"));
    });
    let res = s.regen();
    let parts: Vec<(&str, [f32; 4])> = res.display.bodies.iter().map(|b| (b.name.as_str(), b.color)).collect();
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert_eq!(parts[0], ("Red block", red));
    assert!(parts[1].0 != "Red block" && parts[1].1 == red, "{parts:?}");
}

/// Live errors-1123 mi-cylplane / cv-path-face: a pick its field doesn't take (the boss's cylinder as Mirror plane, the
/// block's top face as Curve pattern's path) is a missing selection: left out, the feature's own empty-input error and
/// "1 missing selection".
#[test]
fn a_pick_its_field_refuses_is_missing() {
    let mut s = boss_block();
    let r = s.ok();
    let part = r.context.bodies[0].id.clone();
    let (cyl, top) = (cylinder_face(&r, 0), face_nearest(&r, 0, DVec3::new(mm(0.0), mm(-5.0), mm(10.0))));
    let (p1, c1) = (part.clone(), cyl.clone());
    let m = s.add("mirror", move |p| {
        p.set("entities", q(Reference::Body(p1)));
        p.set("mirrorPlane", ParamValue::Query(vec![c1]));
    });
    let (t1, p2) = (top.clone(), part);
    let c = s.add("curvePattern", move |p| {
        p.set("entities", q(Reference::Body(p2)));
        p.set("edges", ParamValue::Query(vec![t1]));
        p.set("instanceCount", expr("3"));
    });
    let res = s.regen();
    let state = |id| res.display.feature_state(id).map(|st| (st.status, st.message.clone().unwrap_or_default(), st.missing, st.missing_refs.clone())).unwrap();
    assert_eq!(state(m), (FeatureStatus::Error, "Select a mirror plane.".to_string(), 1, vec![cyl]));
    assert_eq!(state(c), (FeatureStatus::Error, "Select a path to pattern along.".to_string(), 1, vec![top]));
}

/// Live errors-1123 mirror mi-face-off: the boss's faces mirrored about the block's -x side land off the part ("Pattern
/// could not be created on the same part."), the mirrored faces drawn dark red beside the block.
#[test]
fn a_face_mirror_off_the_part_draws_its_copies_red() {
    let mut s = boss_block();
    let r = s.ok();
    let faces = vec![cylinder_face(&r, 0), face_nearest(&r, 0, DVec3::new(mm(10.0), 0.0, mm(20.0)))];
    let plane = face_nearest(&r, 0, DVec3::new(mm(-20.0), 0.0, mm(5.0)));
    s.add("mirror", move |p| {
        p.set("patternType", en("FACE"));
        p.set("faces", ParamValue::Query(faces));
        p.set("mirrorPlane", ParamValue::Query(vec![plane]));
    });
    let res = s.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.clone().unwrap_or_default()), (FeatureStatus::Error, "Pattern could not be created on the same part.".to_string()));
    let m = st.error_mesh.as_ref().expect("error geometry");
    let (lo, hi) = m.positions.iter().map(|p| p[0] as f64).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    // The boss (x 6..14) mirrored about x -20: x -54..-46.
    assert!((lo - mm(-54.0)).abs() < 1e-6 && (hi - mm(-46.0)).abs() < 1e-6, "{lo} {hi}");
}

/// Live errors-1123 hole ho-offpart: a hole at a point 60 mm beside the block, scope the part, fails ("None of the holes
/// intersected a part.") and draws its hole body dark red at the point.
#[test]
fn a_hole_off_its_part_draws_its_body_red() {
    let mut s = boss_block();
    let mut sk = noshape_sketch::Sketch::new();
    let p = sk.add_point(DVec2::new(mm(80.0), 0.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let part = s.ok().context.bodies[0].id.clone();
    s.add("hole", move |h| {
        h.set("scope", q(Reference::Body(part)));
        h.set("locations", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: p.0 }]));
        h.set("unitsSystem", en("METRIC"));
        h.set("holeDiameterV3", expr("5 mm"));
    });
    let res = s.regen();
    let st = res.display.features.last().unwrap();
    assert_eq!((st.status, st.message.clone().unwrap_or_default()), (FeatureStatus::Error, "None of the holes intersected a part.".to_string()));
    let m = st.error_mesh.as_ref().expect("the hole body");
    let (lo, hi) = m.positions.iter().map(|p| p[0] as f64).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    assert!((lo - mm(77.5)).abs() < 1e-6 && (hi - mm(82.5)).abs() < 1e-6, "{lo} {hi}");
}

/// Live cv50-offset-curve-top-loop: Offset curve of the 4 tangent edges round the top face of a 40 x 30 x 20 block with
/// R5 fillets, no targets, runs down the fillets: 3 mm is one curve of 12 edges, 122.5857 mm (each offset extended
/// 2.8232 mm to the mitres); at 12 mm (on the walls) and 25 mm each edge is a curve of its own (30, 20, 30, 20 mm).
#[test]
fn offset_curve_runs_down_the_fillets_round_a_top_face() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let edges: Vec<Reference> = [(20.0, 0.0), (40.0, 15.0), (20.0, 30.0), (0.0, 15.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("radius", expr("5 mm"));
    });
    let r = s.ok();
    let picks: Vec<Reference> = [(20.0, 5.0), (35.0, 15.0), (20.0, 25.0), (5.0, 15.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
    let mut curves = |n: usize, d: &'static str| -> Vec<Vec<f64>> {
        let pk = picks[..n].to_vec();
        s.add("offsetCurveOnFace", move |p| {
            p.set("edges", ParamValue::Query(pk));
            p.set("distance", expr(d));
        });
        let r = s.ok();
        s.ps.features.pop();
        r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| b.shape.edges().iter().map(|e| e.length().unwrap() * 1e3).collect()).collect()
    };
    let loop3 = curves(4, "3 mm");
    let total: f64 = loop3.iter().flatten().sum();
    assert!(loop3.len() == 1 && loop3[0].len() == 12 && (total - 122.5857).abs() < 1e-3, "3 mm: {loop3:?}, live one curve of 12 edges, 122.5857 mm");
    assert_eq!(loop3[0].iter().filter(|l| (*l - 2.8232).abs() < 1e-3).count(), 8, "the corner pieces {loop3:?}");
    let mut apart: Vec<f64> = curves(4, "12 mm").iter().map(|c| c.iter().sum()).collect();
    apart.sort_by(f64::total_cmp);
    assert!(apart.len() == 4 && [20.0, 20.0, 30.0, 30.0].iter().zip(&apart).all(|(a, b)| (a - b).abs() < 1e-6), "12 mm: {apart:?}, live 30, 20, 30, 20");
    assert_eq!((curves(1, "25 mm").len(), curves(2, "25 mm").len(), curves(4, "25 mm").len()), (1, 2, 4), "live at 25 mm: a curve per edge");
}

/// A tab's side edge offset 30 mm (geodesic) round the tab, past its 20 mm face: where the tab stands out of the plate the
/// walk runs round its end onto its far side, through the plate onto the plate's side, three curves (live
/// c2-surfaces-lofts-projected "Offset curve 1": 40 mm round a 22 mm tab, three curves, 11.54, 25 and 12.82 mm).
#[test]
fn offset_curve_walks_round_a_tab_onto_its_far_side_and_the_plate() {
    let mut s = Studio::new();
    let box_on_top = |s: &mut Studio, pts: &[(f64, f64)], depth: &'static str, add: bool| {
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, pts, true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(depth));
            p.set("symmetric", ParamValue::Bool(true));
            if add {
                p.set("operationType", en("ADD"));
                p.set("defaultScope", ParamValue::Bool(true));
            }
        });
    };
    box_on_top(&mut s, &[(0.0, -20.0), (30.0, -20.0), (30.0, 20.0), (0.0, 20.0)], "10 mm", false);
    box_on_top(&mut s, &[(30.0, -2.5), (50.0, -2.5), (50.0, 2.5), (30.0, 2.5)], "30 mm", true);
    let r = s.ok();
    let edge = edge_near(&r, 0, DVec3::new(mm(50.0), mm(-2.5), mm(3.0)));
    s.add("offsetCurveOnFace", move |p| {
        p.set("edges", q(edge));
        p.set("distance", expr("30 mm"));
    });
    let r = s.ok();
    let mut got: Vec<(f64, [f64; 3])> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).map(|e| {
        let (a, b) = e.endpoints().unwrap();
        let m = (a + b) * 0.5e3;
        (e.length().unwrap() * 1e3, [m.x, m.y, m.z])
    }).collect();
    got.sort_by(|a, b| a.1[2].total_cmp(&b.1[2]));
    let want = [(10.0, [35.0, 2.5, -10.0]), (10.0, [30.0, -12.5, 0.0]), (10.0, [35.0, 2.5, 10.0])];
    assert!(got.len() == 3 && got.iter().zip(&want).all(|((l, m), (wl, wm))| (l - wl).abs() < 0.01 && (0..3).all(|j| (m[j] - wm[j]).abs() < 1e-3)), "{got:?}, want {want:?}");
}

/// Two sharp top edges of a block meeting at a corner, offset 25 mm down its 20 mm sides: both run over the bottom rim
/// and cross there, one curve (live oc125-p1-loop "Curves (1)"; cv50's filleted loop at 25 mm, whose ends don't cross,
/// a curve each).
#[test]
fn offset_curve_joins_offsets_crossing_past_the_rim() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(10.0, -30.0), (50.0, -30.0), (50.0, 0.0), (10.0, 0.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let r = s.ok();
    let edges: Vec<Reference> = [(28.0, -30.0), (50.0, -15.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
    s.add("offsetCurveOnFace", move |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("25 mm"));
    });
    let r = s.ok();
    let wires: Vec<Vec<f64>> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| b.shape.edges().iter().map(|e| e.length().unwrap() * 1e3).collect()).collect();
    // Ours: each trimmed where they cross at (45, -25, 0).
    let total: f64 = wires.iter().flatten().sum();
    assert!(wires.len() == 1 && wires[0].len() == 2 && (total - 60.0).abs() < 1e-6, "{wires:?}");
}

/// measure-matrix's Part 1 (a 40 x 30 x 20 block with a vertical R 10 round) offset 25 mm from its whole top loop: down
/// the 20 mm sides and 5 mm in across the bottom, the round's arc an R 5 one there (live oc125-p1-loop-flip s24: OK).
#[test]
fn offset_curve_of_a_rounded_loop_runs_past_the_rim() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(10.0, -30.0), (50.0, -30.0), (50.0, 0.0), (10.0, 0.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("20 mm"));
    });
    let e = edge_near(&s.ok(), 0, DVec3::new(mm(10.0), mm(-30.0), mm(10.0)));
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(vec![e]));
        p.set("radius", expr("10 mm"));
    });
    let r = s.ok();
    let edges: Vec<Reference> = [(28.0, -30.0), (50.0, -15.0), (30.0, 0.0), (10.0, -10.0), (12.928932, -27.071068)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
    s.add("offsetCurveOnFace", move |p| {
        p.set("edges", ParamValue::Query(edges));
        p.set("distance", expr("25 mm"));
    });
    let r = s.ok();
    let wires: Vec<&noshape_kernel::Shape> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| &b.shape).collect();
    let total: f64 = wires.iter().flat_map(|w| w.edges()).map(|e| e.length().unwrap() * 1e3).sum();
    let top = wires.iter().filter_map(|w| w.bounding_box(true).ok()).map(|b| b.max.z).fold(f64::MIN, f64::max);
    // 25 + 20 + 30 + 15 mm of lines and the R 5 quarter.
    assert!(!wires.is_empty() && (total - (90.0 + 2.5 * std::f64::consts::PI)).abs() < 0.01 && top.abs() < 1e-7, "{} wires, {total} mm, top z {top}", wires.len());
}

/// measure-matrix's Part 1's whole top loop offset 3 mm down its sides with Gap fill Linear or Round: the offsets meet
/// at the corners, no gaps, the same curve either way, one closed wire of 5 edges, 135.708 mm (live
/// oc125-p1-loop-round-out s43: Round OK).
#[test]
fn offset_curve_of_a_rounded_loop_fills_its_corner_gaps_round() {
    let wire_len = |gap: &'static str| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(10.0, -30.0), (50.0, -30.0), (50.0, 0.0), (10.0, 0.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("20 mm"));
        });
        let e = edge_near(&s.ok(), 0, DVec3::new(mm(10.0), mm(-30.0), mm(10.0)));
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![e]));
            p.set("radius", expr("10 mm"));
        });
        let r = s.ok();
        let edges: Vec<Reference> = [(28.0, -30.0), (50.0, -15.0), (30.0, 0.0), (10.0, -10.0), (12.928932, -27.071068)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(20.0)))).collect();
        s.add("offsetCurveOnFace", move |p| {
            p.set("edges", ParamValue::Query(edges));
            p.set("distance", expr("3 mm"));
            p.set("gapFill", en(gap));
        });
        let r = s.ok();
        let wires: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).collect();
        let lens: Vec<Vec<f64>> = wires.iter().map(|b| b.shape.edges().iter().map(|e| e.length().unwrap() * 1e3).collect()).collect();
        // Live 12-10 (caps-1210): one closed wire of 5 edges.
        assert!(lens.len() == 1 && lens[0].len() == 5, "{gap}: {lens:?}");
        lens.iter().flatten().sum::<f64>()
    };
    let (linear, round) = (wire_len("LINEAR"), wire_len("ROUND"));
    // 30 + 30 + 40 + 20 mm of lines and the R 10 quarter.
    assert!((linear - (120.0 + 5.0 * std::f64::consts::PI)).abs() < 0.01 && (round - linear).abs() < 1e-6, "linear {linear} mm, round {round} mm");
}

/// The R 10 round's top arc alone, as live oc125-p1-arc-flip: unflipped it runs down the round (25 mm, the default, is
/// ✓ green there: 20 mm down and 5 mm onto the bottom, an r 5 quarter at z 0 as the r 10 cylinder's top circle ends an
/// r 5 circle (live oc125-cyl-top-25)); 3 mm flipped, the r 7 quarter on the top face (live 10.9951 mm).
#[test]
fn offset_curve_of_a_round_arc_runs_down_the_round_or_flipped_across_the_top() {
    let wire = |dist: &'static str, flip: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(10.0, -30.0), (50.0, -30.0), (50.0, 0.0), (10.0, 0.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("20 mm"));
        });
        let e = edge_near(&s.ok(), 0, DVec3::new(mm(10.0), mm(-30.0), mm(10.0)));
        s.add("fillet", move |p| {
            p.set("entities", ParamValue::Query(vec![e]));
            p.set("radius", expr("10 mm"));
        });
        let arc = edge_near(&s.ok(), 0, DVec3::new(mm(12.928932), mm(-27.071068), mm(20.0)));
        s.add("offsetCurveOnFace", move |p| {
            p.set("edges", ParamValue::Query(vec![arc]));
            p.set("distance", expr(dist));
            p.set("oppositeDirection", ParamValue::Bool(flip));
        });
        let r = s.ok();
        let es: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).flat_map(|b| b.shape.edges()).collect();
        assert_eq!(es.len(), 1, "{dist} flip {flip}");
        let b = es[0].bounding_box(false).unwrap();
        (es[0].length().unwrap() * 1e3, b.min.z * 1e3, b.max.z * 1e3)
    };
    let (down, across) = (wire("25 mm", false), wire("3 mm", true));
    assert!((down.0 - 2.5 * std::f64::consts::PI).abs() < 0.01 && down.1.abs() < 0.01 && down.2.abs() < 0.01, "{down:?}");
    assert!((across.0 - 10.9951).abs() < 0.01 && (across.1 - 20.0).abs() < 0.01 && (across.2 - 20.0).abs() < 0.01, "{across:?}");
}

/// A conic round (R 3.5, rho 0.35) of an L step's three edges at a mixed corner (the step's inside edge concave, the
/// tread's and riser's top edges convex) and on round the riser's back edge, as live rounds c2-genesis-trunk-hanger's six
/// such corners in "3.7" (live conic-fillet-corners-1201): the concave round runs out to the side, and the convex rounds
/// run on round it along one four-sided corner face (live 40.115128 mm²: three conic cross-sections 3.5 back from the
/// vertex and a 10.87 mm edge on the side), no planar caps left in the faces' planes.
#[test]
fn a_conic_round_of_a_mixed_corner_runs_the_convex_rounds_round_the_concave_one() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (8.0, 10.0), (8.0, 25.0), (0.0, 25.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let edges: Vec<Reference> = [(8.0, 10.0, 5.0), (14.0, 10.0, 10.0), (8.0, 17.5, 10.0), (4.0, 25.0, 10.0)].iter().map(|&(x, y, z)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(z)))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("crossSection", en("CONIC"));
        p.set("radius", expr("3.5 mm"));
        p.set("nonCircularRadius", expr("3.5 mm"));
        p.set("rho", expr("0.35"));
        p.set("tangentPropagation", ParamValue::Bool(true));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert!(shape.is_valid());
    let areas: Vec<(bool, f64)> = shape.faces().iter().map(|f| (f.is_planar(), f.area().unwrap() * 1e6)).collect();
    let corner: Vec<f64> = areas.iter().filter(|(p, a)| !p && (a - 40.115).abs() < 0.5).map(|(_, a)| *a).collect();
    assert!(corner.len() == 1 && (corner[0] - 40.115128).abs() < 0.01, "the corner face (live 40.115128 mm²): {areas:?}");
    assert!(!areas.iter().any(|(p, a)| *p && ((a - 12.25).abs() < 1e-3 || (a - 3.1019).abs() < 1e-3)), "caps left: {areas:?}");
}

/// Geodesic Offset curve on curved edges (live oc125): a cylinder's top circle 25 mm runs down its 20 mm side and 5 mm
/// across the bottom; an ellipse's edge 2 mm onto its top or down its side; 7 mm in folds past the 6 mm minor radius
/// (OFFSET_CURVE_ON_FACE_FAILED); two parts' circles give a wire each.
#[test]
fn offset_curve_curved_edges() {
    let extrude = |s: &mut Studio, center: DVec2, ellipse: bool, depth: &'static str| {
        let mut sk = noshape_sketch::Sketch::new();
        if ellipse {
            sk.add_ellipse(center, DVec2::new(mm(12.0), 0.0), mm(6.0));
        } else {
            sk.add_circle(center, mm(10.0));
        }
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(depth));
        });
    };
    let offset = |s: &mut Studio, edges: Vec<Reference>, d: &'static str, flip: bool| {
        s.add("offsetCurveOnFace", move |p| {
            p.set("edges", ParamValue::Query(edges));
            p.set("distance", expr(d));
            p.set("oppositeDirection", ParamValue::Bool(flip));
        });
        let (status, msg) = s.last_status();
        let r = s.regen();
        let wires: Vec<f64> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Wire).map(|b| b.shape.edges().iter().map(|e| e.length().unwrap() / mm(1.0)).sum()).collect();
        let faulty = r.display.features.last().map(|f| f.faulty.clone()).unwrap_or_default();
        (status, msg, wires, faulty)
    };
    let cylinder = |d: &'static str, flip: bool| {
        let mut s = Studio::new();
        extrude(&mut s, DVec2::ZERO, false, "20 mm");
        let e = edge_near(&s.ok(), 0, DVec3::new(0.0, mm(10.0), mm(20.0)));
        offset(&mut s, vec![e], d, flip)
    };
    let (status, msg, wires, _) = cylinder("25 mm", false);
    assert!(status == FeatureStatus::Ok && wires.len() == 1 && near(wires[0], 31.4146, 0.01), "{status:?} {msg} {wires:?}");
    let (status, msg, wires, _) = cylinder("3 mm", true);
    assert!(status == FeatureStatus::Ok && wires.len() == 1 && near(wires[0], 43.9807, 0.01), "{status:?} {msg} {wires:?}");

    let ellipse = |d: &'static str, flip: bool| {
        let mut s = Studio::new();
        extrude(&mut s, DVec2::ZERO, true, "10 mm");
        let e = edge_near(&s.ok(), 0, DVec3::new(0.0, mm(6.0), mm(10.0)));
        offset(&mut s, vec![e], d, flip)
    };
    let (status, msg, wires, _) = ellipse("2 mm", true);
    assert!(status == FeatureStatus::Ok && wires.len() == 1 && near(wires[0], 45.5659, 0.01), "{status:?} {msg} {wires:?}");
    // Down the side: the edge itself 2 mm lower.
    let (status, msg, wires, _) = ellipse("2 mm", false);
    assert!(status == FeatureStatus::Ok && wires.len() == 1 && near(wires[0], 58.1307, 0.01), "{status:?} {msg} {wires:?}");
    // The op fails, no field at fault (live oc125-ell-flip-7: the title red, Edges not); at the 25 mm default too, down
    // the 10 mm side and past the bottom's fold (live oc125-ell-flip-2 s6).
    for (d, flip) in [("7 mm", true), ("25 mm", false)] {
        let (status, msg, wires, faulty) = ellipse(d, flip);
        assert!(status == FeatureStatus::Error && msg == "Could not compute offset with given parameters." && wires.is_empty() && faulty.is_empty(), "{d}: {status:?} {msg} {wires:?} {faulty:?}");
    }

    let mut s = Studio::new();
    extrude(&mut s, DVec2::ZERO, false, "20 mm");
    extrude(&mut s, DVec2::new(mm(40.0), 0.0), false, "20 mm");
    let r = s.ok();
    let edges = vec![edge_near(&r, 0, DVec3::new(0.0, mm(10.0), mm(20.0))), edge_near(&r, 1, DVec3::new(mm(40.0), mm(10.0), mm(20.0)))];
    let (status, msg, wires, _) = offset(&mut s, edges, "3 mm", true);
    assert!(status == FeatureStatus::Ok && wires.len() == 2 && wires.iter().all(|&w| near(w, 43.9823, 0.01)), "{status:?} {msg} {wires:?}");
}

/// Live B472 (live/core/b472-too-big-1208): on a 40 x 30 x 10 block, a 12 mm Fillet or Chamfer of the top face's rim
/// (two of its edges and the face) is no error, though the sides are 10 tall: each edge's round (axis 12 under the top)
/// or chamfer runs on past the bottom, the four meeting in ridges, the sides gone. With the back face picked too, the
/// feature fails and the block stays.
#[test]
fn a_top_rim_blend_past_the_sides_runs_on_and_meets_in_ridges() {
    let block = || {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        let r = s.ok();
        let mut picks: Vec<Reference> = [(20.0, 0.0), (40.0, 15.0)].iter().map(|&(x, y)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(10.0)))).collect();
        picks.push(face_at(&r, 0, DVec3::new(mm(20.0), mm(15.0), mm(10.0))));
        (s, picks, face_at(&r, 0, DVec3::new(mm(20.0), mm(30.0), mm(5.0))))
    };
    // (Live's volume, faces, cylinders and box: the cylinders' axes 2 mm under the bottom, at z 0 0.1678 mm in. The
    // rounds' exact volume is 8351.858 mm³, live's 0.16 over it: its band.)
    for (kind, field, want, band, cylinders, inset) in [("fillet", "radius", 8352.0178, 0.2, 4, 12.0 - (144.0f64 - 4.0).sqrt()), ("chamfer", "width", 4493.3333, 1e-3, 0, 2.0)] {
        let (mut s, picks, _) = block();
        s.add(kind, move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set(field, expr("12 mm"));
        });
        let r = s.ok();
        let b = &r.context.bodies[0].shape;
        assert!(near(volume(&r, 0) * 1e9, want, band), "{kind}: {} mm³, live {want}", volume(&r, 0) * 1e9);
        assert_eq!(b.faces().len(), 6, "{kind}");
        assert_eq!(cylinder_radii(&r, 0).iter().filter(|&&x| near(x, mm(12.0), 1e-9)).count(), cylinders, "{kind}");
        let bb = b.bounding_box(true).unwrap();
        let want_box = (DVec3::new(mm(inset), mm(inset), 0.0), DVec3::new(mm(40.0 - inset), mm(30.0 - inset), mm(10.0)));
        assert!((bb.min - want_box.0).abs().max_element() < 1e-7 && (bb.max - want_box.1).abs().max_element() < 1e-7, "{kind}: {bb:?}");
    }
    for (kind, field) in [("fillet", "radius"), ("chamfer", "width")] {
        let (mut s, mut picks, back) = block();
        picks.push(back);
        s.add(kind, move |p| {
            p.set("entities", ParamValue::Query(picks));
            p.set(field, expr("12 mm"));
        });
        assert_eq!(s.last_status().0, FeatureStatus::Error, "{kind} with the back face");
        assert!(near(volume(&s.regen(), 0) * 1e9, 12000.0, 1e-6), "{kind} with the back face: the block stays");
    }
}

/// A concave round ending in a slanted end face runs into it, the end face growing over the round's section, as live's
/// (c2-genesis-trunk-hanger's "3.7": the grooves' conic rounds trimmed by the 20° end planes, no caps at their ends).
#[test]
fn a_concave_round_ending_in_a_slanted_face_runs_into_it() {
    let mut grown = Vec::new();
    for lean in [0.0, 7.28, -7.28] {
        let mut s = Studio::new();
        // Two blocks on Top, 30 and 40 mm high, their ends on one line leaning `lean` mm over 20: a step whose concave
        // edge (y 10, z 30) ends in the slanted end face.
        for (pts, depth, op) in [(vec![(lean * 0.5, 10.0), (40.0, 10.0), (40.0, 20.0), (0.0, 20.0)], "30 mm", "NEW"), (vec![(lean, 0.0), (40.0, 0.0), (40.0, 10.0), (lean * 0.5, 10.0)], "40 mm", "ADD")] {
            let mut sk = noshape_sketch::Sketch::new();
            polyline(&mut sk, &pts, true);
            let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
            let region = s.region(sid);
            s.add("extrude", move |p| {
                p.set("entities", q(region));
                p.set("operationType", en(op));
                p.set("defaultScope", ParamValue::Bool(true));
                p.set("depth", expr(depth));
            });
        }
        let r = s.ok();
        let slant = DVec3::new(-20.0, -lean, 0.0).normalize();
        let end_area = |r: &RegenResult| -> f64 {
            let shape = &r.context.bodies[0].shape;
            shape.faces().iter().filter(|f| f.is_planar() && f.centroid().is_ok_and(|c| f.normal_at_point(c).is_ok_and(|n| n.normalize().dot(slant) > 1.0 - 1e-9))).map(|f| f.area().unwrap()).sum()
        };
        let (a0, v0) = (end_area(&r), volume(&r, 0));
        assert_eq!(r.context.bodies.len(), 1, "lean {lean}: one part");
        let edge = edge_near(&r, 0, DVec3::new(mm(20.0), mm(10.0), mm(30.0)));
        s.add("fillet", move |p| {
            p.set("entities", q(edge));
            p.set("crossSection", en("CONIC"));
            p.set("nonCircularRadius", expr("3.5 mm"));
            p.set("rho", expr("0.35"));
        });
        let r = s.ok();
        let shape = &r.context.bodies[0].shape;
        assert!(shape.is_valid() && shape.count(noshape_kernel::ShapeType::Solid) == 1, "lean {lean}: one valid solid");
        // No cap where the round's tool ended square at the edge's end.
        let capped = shape.faces().iter().any(|f| f.is_planar() && f.centroid().is_ok_and(|c| f.normal_at_point(c).is_ok_and(|n| n.normalize().x.abs() > 1.0 - 1e-9 && n.normalize().dot(slant) < 1.0 - 1e-9) && c.x < mm(20.0)));
        assert!(!capped, "lean {lean}: no square cap at the slanted end");
        grown.push((lean, end_area(&r) - a0, (volume(&r, 0) - v0) / mm(40.0)));
    }
    // The end face grows by the round's section seen along the edge (its area, from the square end's volume over the
    // 40 mm edge), over the slant.
    let section = grown[0].2;
    assert!(section > 0.0);
    for (lean, da, _) in grown {
        let expected = section * (400.0 + lean * lean).sqrt() / 20.0;
        assert!(near(da, expected, expected * 1e-4), "lean {lean}: the end face grew {:.6} mm², not {:.6}", da * 1e6, expected * 1e6);
    }
}

/// Two lines' conic rounds on one face, their other faces meeting concave (an L block's top edges at its inside corner,
/// as c2-genesis-trunk-hanger's "3.7" rounds the groove's wall and floor edges on the end plane): each round runs on
/// past the corner and is cut only by the other's wall, under both walls what both would cut, no caps or slivers left
/// in the three faces there (trunk-hanger's 3.7 to live's 69/179/112, live trunk-hanger-37-ends-1209).
#[test]
fn conic_rounds_at_an_inside_corner_cut_each_other_by_the_walls() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    // (The inside corner's wall x 8 running on into a quarter ellipse: a chain the rounds' sections loft along.)
    polyline(&mut sk, &[(8.0, 25.0), (8.0, 10.0), (20.0, 10.0), (20.0, 0.0), (0.0, 0.0), (0.0, 31.0)], false);
    sk.add_elliptical_arc(DVec2::new(0.0, mm(25.0)), DVec2::new(mm(8.0), 0.0), mm(6.0), 0.0, PI / 2.0);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let r = s.ok();
    let v0 = volume(&r, 0);
    let edges: Vec<Reference> = [(14.0, 10.0, 10.0), (8.0, 17.5, 10.0), (5.656854, 29.242641, 10.0)].iter().map(|&(x, y, z)| edge_near(&r, 0, DVec3::new(mm(x), mm(y), mm(z)))).collect();
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(edges));
        p.set("crossSection", en("CONIC"));
        p.set("radius", expr("3.5 mm"));
        p.set("nonCircularRadius", expr("3.5 mm"));
        p.set("rho", expr("0.35"));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    let areas: Vec<(bool, f64)> = shape.faces().iter().map(|f| (f.is_planar(), f.area().unwrap() * 1e6)).collect();
    assert!(shape.is_valid() && shape.count(noshape_kernel::ShapeType::Solid) == 1);
    // The block's 8 faces and the 3 rounds; without the rule the two rounds ended square at the corner, a 3.1019 mm² cap
    // each in the walls' planes (13 faces, 113.927 mm³ off).
    let caps: Vec<f64> = areas.iter().filter(|(p, a)| *p && (a - 3.1019).abs() < 1e-3).map(|(_, a)| *a).collect();
    assert!(shape.faces().len() == 11 && caps.is_empty(), "{areas:?}");
    let off = (v0 - volume(&r, 0)) * 1e9;
    assert!(near(off, 119.153152, 1e-3), "{off} mm³ off");
}

/// A round bigger than a circular edge's radius on the face inside it fails as live does, "Radius of fillet on face too
/// large." (live2 917bbff2, error-recovery s67: a 40×30×10 block with an r4 boss 6 mm up, its top rim R15), R4 and R1
/// build; the block's own 10 mm top front edge stays Ok at R15 and R50 (live accepts both, rolling past the front face).
#[test]
fn a_round_bigger_than_a_boss_rim_on_its_top_face_is_too_large() {
    let mk = |boss: bool| {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &[(0.0, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0)], true);
        let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("10 mm"));
        });
        if boss {
            let mut sk = noshape_sketch::Sketch::new();
            sk.add_circle(DVec2::new(mm(30.0), mm(22.0)), mm(4.0));
            let c = s.sketch(Reference::Plane(DatumPlane::Top), sk);
            let rc = s.region(c);
            s.add("extrude", move |p| {
                p.set("entities", q(rc));
                p.set("depth", expr("16 mm"));
                p.set("operationType", en("ADD"));
                p.set("defaultScope", ParamValue::Bool(true));
            });
        }
        s
    };
    let front = DVec3::new(mm(20.0), 0.0, mm(10.0));
    let rim = DVec3::new(mm(34.0), mm(22.0), mm(16.0));
    for (boss, at, r, fails) in [(false, front, 15.0, false), (false, front, 50.0, false), (true, rim, 15.0, true), (true, rim, 4.0, false), (true, rim, 1.0, false)] {
        let mut s = mk(boss);
        let res = s.ok();
        let b = &res.context.bodies[0];
        let v = noshape_kernel::make_vertex(at).unwrap();
        let k = b.shape.edges().iter().position(|e| noshape_kernel::distance(&v, e).is_ok_and(|d| d.distance < 1e-7)).expect("edge");
        let pick = Reference::Edge((*b.edges[k]).clone());
        s.add("fillet", move |p| {
            p.set("entities", q(pick));
            p.set("radius", expr(&format!("{r} mm")));
        });
        let (st, msg) = s.last_status();
        if fails {
            assert_eq!((st, msg.as_str()), (FeatureStatus::Error, "Radius of fillet on face too large."), "boss {boss} R{r}");
        } else {
            assert_eq!(st, FeatureStatus::Ok, "boss {boss} R{r}: {msg:?}");
        }
    }
}

/// c2-impeller-loft's Fillet Stevenrohr zum Halter (Fillet 29) on its part as feature 28 leaves it (live, features 28
/// -> 29): r 2 on the tube's two edges with face 30 (Fillet 3's B-spline) and with the plane x 5 at each side, meeting
/// at V corners. The two concave rounds cross along live's crease JhJ: from the tube at (7, ±0.6343, -44.544) to face 30
/// at (5.0258, ±1.1412, -42.6547), 0.026 mm past its edge on its surface carried on, 2.9963 mm long, through
/// (5.752, ±0.519, -43.75).
#[test]
fn the_v_corner_rounds_of_impeller_fillet_29_cross_along_lives_crease() {
    let shape = noshape_kernel::Shape::from_bin_bytes(include_bytes!("data/impeller-fillet29-input.bin")).unwrap();
    let edge = |y: f64, len: f64| shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(len), mm(1e-4)) && i.start.distance(DVec3::new(mm(5.000003), mm(y), mm(-44.122231))) < mm(1e-4))).expect("the edge");
    for sy in [-1.0, 1.0] {
        let pts = noshape_model::regen::features::blend_section::v_corner_crease(&shape, [edge(0.278921 * sy, 5.748026), edge(0.278921 * sy, 0.355654)], mm(2.0)).unwrap().expect("the crease");
        let live = |x: f64, y: f64, z: f64| DVec3::new(mm(x), mm(y * sy), mm(z));
        let (first, last) = (pts[0], pts[pts.len() - 1]);
        assert!(first.distance(live(7.0, 0.6343, -44.544)) < mm(1e-3), "starts at {:.4?} mm (live (7, {}0.6343, -44.544))", first * 1e3, sy);
        assert!(last.distance(live(5.0258, 1.1412, -42.6547)) < mm(1e-3), "ends at {:.4?} mm (live (5.0258, {}1.1412, -42.6547))", last * 1e3, sy);
        let length: f64 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!(near(length, mm(2.9963), mm(3e-3)), "{} mm long (live 2.9963)", length / mm(1.0));
        let mid = live(5.752, 0.519, -43.75);
        let off = pts.windows(2).map(|w| {
            let d = w[1] - w[0];
            (mid - (w[0] + d * ((mid - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0))).length()
        }).fold(f64::INFINITY, f64::min);
        assert!(off < mm(5e-3), "passes {} mm from live's (5.752, {}0.519, -43.75)", off / mm(1.0), sy);
    }
}

/// c2-impeller-loft's Fillet 29 (r 2 on the tube's edges with face 30 and with the plane x 5, meeting at two V corners)
/// builds live's 39 faces (35 before): each corner's two rounds, face 30 carried on up to the plane's round, the far
/// wall grown under the tube's round. Areas and boxes as live's (features 28 -> 29).
#[test]
fn impeller_fillet_29_builds_lives_v_corner_faces() {
    let input = noshape_kernel::Shape::from_bin_bytes(include_bytes!("data/impeller-fillet29-input.bin")).unwrap();
    let brep = String::from_utf8(input.to_brep_bytes().unwrap()).unwrap();
    let mut s = Studio::new();
    s.add("importForeign", move |p| p.set("blobData", ParamValue::Text(brep)));
    let r = s.ok();
    let b = &r.context.bodies[0];
    assert_eq!(b.shape.faces().len(), 35);
    let pick = |y: f64, len: f64| {
        let e = b.shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| near(i.length, mm(len), mm(1e-4)) && i.start.distance(DVec3::new(mm(5.000003), mm(y), mm(-44.122231))) < mm(1e-4))).expect("the edge");
        Reference::Edge((*b.edges[e]).clone())
    };
    let picked = vec![pick(-0.278921, 0.355654), pick(-0.278921, 5.748026), pick(0.278921, 5.748026), pick(0.278921, 0.355654)];
    s.add("fillet", move |p| {
        p.set("entities", ParamValue::Query(picked));
        p.set("radius", expr("2 mm"));
        // (Overflow off, as the document.)
        p.set("allowEdgeOverflow", ParamValue::Bool(false));
    });
    let r = s.ok();
    let shape = &r.context.bodies[0].shape;
    assert_eq!((shape.faces().len(), shape.solids().len(), shape.is_valid()), (39, 1, true));
    // The front face's three arcs (52.683 mm each) stay three, as live's JJV, JJd and JJh.
    let arcs = shape.edges().iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, noshape_kernel::Curve::Circle { .. }) && near(i.length, mm(52.683), mm(1e-3)))).count();
    assert_eq!(arcs, 3, "the front face's arcs");
    // (Live's new faces: area mm², box min and max in mm; ours within 0.5 % and 0.015 mm.)
    let live = [
        (8.9186, [0.704, 0.49, -46.774], [7.0, 1.335, -42.655]),
        (2.7077, [5.0, 0.0, -44.544], [7.0, 1.372, -41.682]),
        (8.9186, [0.704, -1.335, -46.774], [7.0, -0.49, -42.655]),
        (2.7077, [5.0, -1.372, -44.544], [7.0, 0.0, -41.682]),
        (171.6372, [0.704, 0.0, -46.774], [60.013, 1.019, -43.902]),
        (171.6027, [0.704, -1.019, -46.774], [60.013, 0.0, -43.902]),
        (8.0037, [1.252, 1.141, -45.067], [5.026, 2.908, -41.78]),
        (7.9946, [1.252, -2.908, -45.067], [5.026, -1.141, -41.78]),
        (88.2560, [5.0, -8.199, -42.426], [5.0, 8.199, -25.801]),
    ];
    let faces: Vec<(f64, DVec3, DVec3)> = shape.faces().iter().map(|f| {
        let bx = f.bounding_box(true).unwrap();
        (f.area().unwrap() / mm(1.0).powi(2), bx.min / mm(1.0), bx.max / mm(1.0))
    }).collect();
    for (area, lo, hi) in live {
        let (lo, hi) = (DVec3::from(lo), DVec3::from(hi));
        let got = faces.iter().find(|(_, a, b)| (*a - lo).abs().max_element() < 0.015 && (*b - hi).abs().max_element() < 0.015);
        let Some(&(a, _, _)) = got else { panic!("no face in live's box {lo:?} {hi:?} (live {area} mm²)") };
        assert!((a - area).abs() < 0.005 * area, "{a:.4} mm² in box {lo:?} {hi:?} (live {area})");
    }
}

/// Probe: a plate's end face moved 50 mm through a hollow tube.
/// A plate x 60..160, y ±40, z 20..24, then `blocks` (x, y) z 10..34 added, then `rods` (x from, length, radius,
/// operation) along x round y 0, z 15.
type Span = (f64, f64);

fn plate_with(blocks: &[(Span, Span)], rods: &[(f64, f64, f64, &'static str)]) -> Studio {
    let mut s = Studio::new();
    let rect = |x: (f64, f64), y: (f64, f64)| [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    for (i, &(x, y)) in std::iter::once(&((60.0, 160.0), (-40.0, 40.0))).chain(blocks).enumerate() {
        let mut sk = noshape_sketch::Sketch::new();
        polyline(&mut sk, &rect(x, y), true);
        let plane = Reference::FeaturePlane(top_plane_at(&mut s, if i == 0 { 20.0 } else { 10.0 }));
        let sid = s.sketch(plane, sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(if i == 0 { "4 mm" } else { "24 mm" }));
            p.set("operationType", en(if i == 0 { "NEW" } else { "ADD" }));
            p.set("defaultScope", ParamValue::Bool(true));
        });
    }
    for &(x0, len, r, op) in rods {
        let pl = s.add("cPlane", move |p| {
            p.set("entities", q(Reference::Plane(DatumPlane::Right)));
            p.set("offset", expr(&format!("{x0} mm")));
        });
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(0.0, mm(15.0)), mm(r));
        let sid = s.sketch(Reference::FeaturePlane(pl), sk);
        let region = s.region(sid);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr(&format!("{len} mm")));
            p.set("operationType", en(op));
            p.set("defaultScope", ParamValue::Bool(true));
        });
    }
    s
}

/// Move face of a plate's end face 50 mm out (live 12-17 c307; c2-impeller-loft's Move face 2, the loft rising into a
/// plate's end face).
#[test]
fn a_face_moved_out_over_the_parts_own_material_fills_it() {
    // A rod r 8 rising into the end face (to z 23), r 6 further out (to z 21): live's extension is a full slab over
    // both, not the end face's notch carried along. A channel cut through the end face stays (live too).
    let rods = plate_with(&[], &[(50.0, 20.0, 8.0, "ADD"), (5.0, 45.0, 6.0, "ADD")]);
    let channel = plate_with(&[((5.0, 160.0), (40.0, 50.0)), ((5.0, 55.0), (-30.0, 40.0))], &[(5.0, 65.0, 8.0, "REMOVE")]);
    for (name, mut s, before, after, faces) in [("rods", rods, 40849.643, 56408.605, 11), ("channel", channel, 144190.806, 147460.318, 18)] {
        let r = s.ok();
        assert!(near(volume(&r, 0) * 1e9, before, 1e-2), "{name} before: {}", volume(&r, 0) * 1e9);
        let b = &r.context.bodies[0];
        let at_60 = |f: &noshape_kernel::Shape| f.bounding_box(true).is_ok_and(|bb| (bb.min.x - mm(60.0)).abs() < 1e-9 && (bb.max.x - mm(60.0)).abs() < 1e-9 && bb.min.y < mm(-39.0));
        let end = Reference::Face((*b.faces[b.shape.faces().iter().position(at_60).unwrap()]).clone());
        s.add("moveFace", move |p| {
            p.set("moveFaces", q(end));
            p.set("moveFaceType", en("TRANSLATE"));
            p.set("direction", q(Reference::Plane(DatumPlane::Right)));
            p.set("translationDistance", expr("50 mm"));
            p.set("oppositeDirection", ParamValue::Bool(true));
        });
        let r = s.ok();
        assert!(near(volume(&r, 0) * 1e9, after, 1e-2), "{name} after: {} vs live {after}", volume(&r, 0) * 1e9);
        assert_eq!(r.context.bodies[0].shape.faces().len(), faces, "{name}");
    }
}

/// A sketch's arc on a face's arc of one circle joins it, one side face (live c2-fan-blade-sweep's Sketch 5; only two of
/// the face's arcs meeting keep a side each, c2-impeller-loft's tube). A disc R10 with a strip y 0..2 mm added (its top
/// face's circle in two arcs, meeting the strip at (10, 0)), a circle R10 sketched on that face and extruded 5 mm: the
/// face's two arcs and the sketch's two pieces across the strip, one side; that body's top face extruded 5 mm, one side
/// again. Saved before (ScopeRule < 23), the same.
#[test]
fn a_sketch_arc_on_a_faces_arc_of_its_circle_joins_it() {
    let mut s = Studio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(10.0));
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
    });
    let mut sk = noshape_sketch::Sketch::new();
    polyline(&mut sk, &[(-20.0, 0.0), (20.0, 0.0), (20.0, 2.0), (-20.0, 2.0)], true);
    let sid = s.sketch(Reference::Plane(DatumPlane::Top), sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("10 mm"));
        p.set("operationType", ParamValue::Enum("ADD".into()));
        p.set("defaultScope", ParamValue::Bool(true));
    });
    let r = s.ok();
    let top = face_nearest(&r, 0, DVec3::new(0.0, mm(-5.0), mm(10.0)));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, mm(10.0));
    let sid = s.sketch(top, sk);
    let region = s.region(sid);
    s.add("extrude", move |p| {
        p.set("entities", q(region));
        p.set("depth", expr("5 mm"));
    });
    let r = s.ok();
    let faces = |r: &RegenResult, bi: usize| {
        let b = &r.context.bodies[bi];
        let shown = b.shape.shown_topology().unwrap().faces_joined.iter().collect::<std::collections::BTreeSet<_>>().len();
        let names = b.faces.iter().map(|n| format!("{n:?}")).collect::<std::collections::BTreeSet<_>>().len();
        (shown, names)
    };
    assert_eq!(faces(&r, 1), (3, 3), "the sketched disc");
    let cap = face_nearest(&r, 1, DVec3::new(0.0, mm(-5.0), mm(15.0)));
    s.add("extrude", move |p| {
        p.set("entities", q(cap));
        p.set("depth", expr("5 mm"));
    });
    let r = s.ok();
    assert_eq!(faces(&r, 2), (3, 3), "its top face");
    // A studio saved before keeps its faces, so later features find what they found.
    s.ps.legacy_imprint_arcs = true;
    s.reg = Regenerator::new();
    let r = s.ok();
    assert_eq!((faces(&r, 1), faces(&r, 2)), ((3, 3), (3, 3)), "saved before");
}

/// The upright edge of a corner whose two other edges are rounded R3 already: a sphere closes the corner for R3, a torus
/// (tube R3) for R5, inside a pocket as outside a block. Volumes and faces: live, corner-three-rounds-1222.
#[test]
fn the_third_edge_of_a_corner_rounds_after_the_other_two() {
    for (inside, r_mm, live, faces) in [
        (true, 3.0, 30149.99341, 13),
        (true, 5.0, 30217.00805, 13),
        (true, 0.8, 30115.90443, 13),
        (false, 3.0, 47792.06410, 10),
        (false, 5.0, 47690.71316, 10),
    ] {
        let mut s = Studio::new();
        let sketch = |s: &mut Studio, a: f64, b: f64| {
            let mut sk = noshape_sketch::Sketch::new();
            polyline(&mut sk, &[(a, a), (b, a), (b, b), (a, b)], true);
            let id = s.sketch(Reference::Plane(DatumPlane::Top), sk);
            s.region(id)
        };
        let region = sketch(&mut s, 0.0, 40.0);
        s.add("extrude", move |p| {
            p.set("entities", q(region));
            p.set("depth", expr("30 mm"));
        });
        if inside {
            let region = sketch(&mut s, 10.0, 40.0);
            s.add("extrude", move |p| {
                p.set("operationType", en("REMOVE"));
                p.set("entities", q(region));
                p.set("depth", expr("40 mm"));
                p.set("symmetric", ParamValue::Bool(true));
                p.set("defaultScope", ParamValue::Bool(true));
            });
        }
        let round = |s: &mut Studio, picks: &[DVec3], r_mm: f64| {
            let r = s.ok();
            let picks: Vec<Reference> = picks.iter().map(|&p| edge_mid(&r, p * 1e-3)).collect();
            s.add("fillet", move |p| {
                p.set("entities", ParamValue::Query(picks));
                p.set("radius", expr(&format!("{r_mm} mm")));
                p.set("tangentPropagation", ParamValue::Bool(true));
            });
        };
        let (two, third) = if inside {
            ([DVec3::new(10.0, 25.0, 20.0), DVec3::new(25.0, 10.0, 20.0)], DVec3::new(10.0, 10.0, 8.5))
        } else {
            ([DVec3::new(40.0, 20.0, 30.0), DVec3::new(20.0, 40.0, 30.0)], DVec3::new(40.0, 40.0, 13.5))
        };
        round(&mut s, &two, 3.0);
        round(&mut s, &[third], r_mm);
        let r = s.regen();
        let (v, n) = (volume(&r, 0) * 1e9, r.context.bodies[0].shape.faces().len());
        assert!(near(v, live, 0.02) && n == faces, "inside {inside} R{r_mm}: {v} mm3, {n} faces, {:?}", r.display.features.last().map(|f| (f.status, f.message.clone())));
    }
}

/// Which of an edge's faces a two distances chamfer measures Distance 1 on (live hm1226-chmerge): an L profile extruded 30 mm,
/// a second extrude filling its step up to the top or 15 mm high, so faces of both lie in one plane; the edges round the
/// top one at a time. A face merged of both counts as the older one's.
#[test]
fn distance_one_on_faces_merged_of_two_extrudes() {
    let l = [(0.0, 0.0), (40.0, 0.0), (40.0, 10.0), (20.0, 10.0), (20.0, 20.0), (0.0, 20.0)];
    let mut wrong = Vec::new();
    for (name, start, blind) in [("from the origin", 0, false), ("from (40, 10)", 2, false), ("blind", 0, true)] {
        let mut s = Studio::new();
        let mut sk = noshape_sketch::Sketch::new();
        let pts: Vec<_> = (0..6).map(|i| l[(start + i) % 6]).collect();
        polyline(&mut sk, &pts, true);
        let k = s.sketch(Reference::Plane(DatumPlane::Front), sk);
        let region = s.region(k);
        s.add("extrude", |p| {
            p.set("entities", q(region));
            p.set("depth", expr("30 mm"));
        });
        let r = s.ok();
        let y = r.context.bodies[0].shape.bounding_box(true).unwrap();
        let y = [y.min.y, y.max.y];
        let (step, top) = (face_nearest(&r, 0, DVec3::new(mm(30.0), y[0] / 2.0 + y[1] / 2.0, mm(10.0))), face_nearest(&r, 0, DVec3::new(mm(10.0), y[0] / 2.0 + y[1] / 2.0, mm(20.0))));
        s.add("extrude", |p| {
            p.set("entities", q(step));
            p.set("operationType", en("ADD"));
            p.set("defaultScope", ParamValue::Bool(true));
            if blind {
                p.set("depth", expr("15 mm"));
            } else {
                p.set("endBound", en("UP_TO_SURFACE"));
                p.set("endBoundEntityFace", q(top));
            }
        });
        let r = s.ok();
        let mid = y[0] / 2.0 + y[1] / 2.0;
        // (Edge's middle, live's area of the top after 3 mm x 1 mm, the top's height.)
        let picks: Vec<(DVec3, f64, f64)> = if blind {
            let mut v = vec![(DVec3::new(0.0, mid, mm(20.0)), 510.0, 20.0), (DVec3::new(mm(40.0), mid, mm(25.0)), 570.0, 25.0)];
            for e in y {
                v.extend([(DVec3::new(mm(10.0), e, mm(20.0)), 580.0, 20.0), (DVec3::new(mm(30.0), e, mm(25.0)), 580.0, 25.0)]);
            }
            v
        } else {
            let x40 = if start == 0 { 1170.0 } else { 1110.0 };
            let mut v = vec![(DVec3::new(0.0, mid, mm(20.0)), 1110.0, 20.0), (DVec3::new(mm(40.0), mid, mm(20.0)), x40, 20.0)];
            v.extend(y.map(|e| (DVec3::new(mm(20.0), e, mm(20.0)), 1160.0, 20.0)));
            v
        };
        for (at, want, z) in &picks {
            let edge = edge_near(&r, 0, *at);
            let id = s.add("chamfer", |p| {
                p.set("entities", q(edge));
                p.set("chamferType", en("TWO_OFFSETS"));
                p.set("width1", expr("3 mm"));
                p.set("width2", expr("1 mm"));
            });
            let c = s.ok();
            let left: f64 = c.context.bodies[0].shape.faces().iter().filter(|f| f.is_planar() && (f.centroid().unwrap().z - mm(*z)).abs() < 1e-9).map(|f| f.area().unwrap() * 1e6).sum();
            if (left - want).abs() > 1e-3 {
                wrong.push(format!("{name}, edge at {:.1}: {left:.3}, live {want}", *at * 1e3));
            }
            s.ps.features.retain(|f| f.id != id);
        }
        if start != 0 || blind {
            continue;
        }
        // The edge picked first decides for all of the edges it is joined to (live hm1226-chmerge-c, two takes).
        let [x0, x40, front, back] = [picks[0].0, picks[1].0, picks[2].0, picks[3].0];
        for (picked, want) in [(vec![back, x0, front, x40], 1064.0), (vec![x0, front, x40, back], 816.0), (vec![back, x40, front], 1092.0)] {
            let edges: Vec<Reference> = picked.iter().map(|p| edge_near(&r, 0, *p)).collect();
            let id = s.add("chamfer", |p| {
                p.set("entities", ParamValue::Query(edges));
                p.set("chamferType", en("TWO_OFFSETS"));
                p.set("width1", expr("3 mm"));
                p.set("width2", expr("1 mm"));
            });
            let c = s.ok();
            let left: f64 = c.context.bodies[0].shape.faces().iter().filter(|f| f.is_planar() && (f.centroid().unwrap().z - mm(20.0)).abs() < 1e-9).map(|f| f.area().unwrap() * 1e6).sum();
            if (left - want).abs() > 1e-3 {
                wrong.push(format!("{} edges, first {:.1}: {left:.3}, live {want}", picked.len(), picked[0] * 1e3));
            }
            s.ps.features.retain(|f| f.id != id);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
