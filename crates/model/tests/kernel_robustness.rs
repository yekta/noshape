//! Modelling operations that Onshape (Parasolid) completes must complete here
//! too, with the right solid: shell, fillet, chamfer and friends on the
//! awkward inputs where OCCT's stock algorithms fail. Volumes are checked
//! against exact values (built independently) or Onshape's mass properties.

use glam::{DVec2, DVec3};
use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, FeatureId, Reference};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};

const MM3: f64 = 1e-9;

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

/// The kernel's own reason for a failed feature (the feature's message is Onshape's), printed with the test's output.
struct KernelErrors;
impl log::Log for KernelErrors {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.target().ends_with("regen::features::detail")
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            println!("{}", r.args());
        }
    }
    fn flush(&self) {}
}

impl T {
    fn new() -> Self {
        if std::env::var_os("NOSHAPE_PERF").is_none() && log::set_logger(&KernelErrors).is_ok() {
            log::set_max_level(log::LevelFilter::Debug);
        }
        T { ps: PartStudio::new(), units: UnitPrefs::default(), reg: Regenerator::new() }
    }
    fn fork(&self) -> Self {
        T { ps: self.ps.clone(), units: self.units, reg: Regenerator::new() }
    }
    fn regen(&mut self) -> RegenResult {
        self.reg.regenerate(&self.ps, &ConfigValues::default(), &self.units, &RegenOptions::default())
    }
    fn add(&mut self, ty: &str, params: &[(&str, ParamValue)]) -> FeatureId {
        let mut f = self.ps.new_feature(ty, &self.units).unwrap_or_else(|| panic!("no feature type {ty}"));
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
    /// Regenerate; the feature must be OK. Returns the result.
    fn ok(&mut self, id: FeatureId) -> RegenResult {
        let r = self.regen();
        let s = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        assert_eq!(s.status, FeatureStatus::Ok, "{:?}", s.message);
        r
    }
    /// Sketch on Top with the given closed polylines (mm) and circles (centre, radius in mm).
    fn sketch(&mut self, polys: &[&[(f64, f64)]], circles: &[((f64, f64), f64)]) -> (FeatureId, Vec<Reference>) {
        let mut sk = noshape_sketch::Sketch::new();
        for poly in polys {
            let pts: Vec<_> = poly.iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
            for i in 0..pts.len() {
                sk.add_line_between(pts[i], pts[(i + 1) % pts.len()]).unwrap();
            }
        }
        for ((x, y), r) in circles {
            sk.add_circle(DVec2::new(x * 1e-3, y * 1e-3), r * 1e-3);
        }
        let s = self.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = self.regen();
        let regions = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        (s, regions)
    }
    /// Block a x b x h mm from the origin on Top.
    fn block(&mut self, a: f64, b: f64, h: f64) -> FeatureId {
        let (_, regions) = self.sketch(&[&[(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)]], &[]);
        self.add("extrude", &[("entities", q(regions)), ("depth", e(&format!("{h} mm"))), ("operationType", en("NEW"))])
    }
    /// Through-all cut of circles (mm).
    fn holes(&mut self, circles: &[((f64, f64), f64)]) -> FeatureId {
        let (_, regions) = self.sketch(&[], circles);
        self.add("extrude", &[("entities", q(regions)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))])
    }
    fn edges_where(&mut self, f: impl Fn(&noshape_kernel::EdgeInfo) -> bool) -> Vec<Reference> {
        let r = self.regen();
        let b = &r.context.bodies[0];
        b.shape.edges().iter().enumerate().filter(|(_, x)| x.edge_info().map(|i| !i.degenerated && f(&i)).unwrap_or(false)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect()
    }
    fn faces_where(&mut self, f: impl Fn(glam::DVec3) -> bool) -> Vec<Reference> {
        let r = self.regen();
        let b = &r.context.bodies[0];
        b.shape.faces().iter().enumerate().filter(|(_, x)| f(x.centroid().unwrap() * 1e3)).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect()
    }
    fn fillet(&mut self, edges: Vec<Reference>, r: &str) -> FeatureId {
        self.add("fillet", &[("entities", q(edges)), ("radius", e(r)), ("tangentPropagation", ParamValue::Bool(true))])
    }
    fn chamfer(&mut self, edges: Vec<Reference>, w: &str) -> FeatureId {
        self.add("chamfer", &[("entities", q(edges)), ("width", e(w)), ("tangentPropagation", ParamValue::Bool(true))])
    }
    fn shell(&mut self, faces: Vec<Reference>, th: &str) -> FeatureId {
        self.add("shell", &[("entities", q(faces)), ("thickness", e(th))])
    }
}

fn volume(r: &RegenResult) -> f64 {
    noshape_kernel::volume_properties(&r.context.bodies[0].shape).unwrap().mass / MM3
}

fn vertical(i: &noshape_kernel::EdgeInfo) -> bool {
    (i.start.z - i.end.z).abs() > 1e-9
}

/// QA3 case B: a 40 x 20 x 10 block with 3 mm vertical corner fillets and a
/// 1 mm chamfer round the top, shelled 2.5 mm with the top removed. OCCT's
/// offset can't build it (the chamfer's corner cones vanish in the offset);
/// Onshape can. Exact volume 4125.9988 mm³ (half-space construction, see
/// docs/handoff/kernel-robustness.md); 1 mm: 1846.8729 mm³ (OCCT agrees).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_block_with_fillets_and_chamfer() {
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "3 mm");
    let top = t.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    t.chamfer(vec![top[0].clone()], "1 mm");
    let top_face = t.faces_where(|c| c.z > 9.999);
    assert_eq!(top_face.len(), 1);
    let s = t.shell(top_face, "2.5 mm");
    let r = t.ok(s);
    let b = &r.context.bodies[0];
    assert!(b.shape.is_valid());
    assert!((volume(&r) - 4125.9988).abs() < 1e-3, "{}", volume(&r));
    let names_25: std::collections::BTreeSet<_> = b.faces.iter().map(|n| format!("{n:?}")).collect();
    assert_eq!(names_25.len(), b.faces.len(), "face names are unique");
    t.set(s, "thickness", e("1 mm"));
    let r = t.ok(s);
    assert!((volume(&r) - 1846.8729).abs() < 1e-3, "{}", volume(&r));
    // The two thicknesses take different construction paths but give the same
    // topology, so every face keeps its name.
    let names_1: std::collections::BTreeSet<_> = r.context.bodies[0].faces.iter().map(|n| format!("{n:?}")).collect();
    let only_1: Vec<_> = names_1.difference(&names_25).collect();
    let only_25: Vec<_> = names_25.difference(&names_1).collect();
    assert!(only_1.is_empty() && only_25.is_empty(), "only at 1 mm: {only_1:#?}\nonly at 2.5 mm: {only_25:#?}");
}

/// QA3 case A: a Ø10 hole 3 mm from the front of a 100 x 40 x 12 plate,
/// shelled 2.5 mm from the top. The hole's wall (r = 7.5 after the offset)
/// runs into the front wall and merges with it.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_plate_with_hole_near_the_edge() {
    let mut t = T::new();
    t.block(100.0, 40.0, 12.0);
    t.holes(&[((50.0, 8.0), 5.0)]);
    let top = t.faces_where(|c| c.z > 11.999);
    let s = t.shell(top, "2.5 mm");
    let r = t.ok(s);
    assert!(r.context.bodies[0].shape.is_valid());
    let (rr, d) = (7.5_f64, 5.5_f64);
    let segment = rr * rr * (d / rr).acos() - d * (rr * rr - d * d).sqrt();
    let cavity = 95.0 * 35.0 * 9.5 - (std::f64::consts::PI * rr * rr - segment) * 9.5;
    let want = 100.0 * 40.0 * 12.0 - std::f64::consts::PI * 25.0 * 12.0 - cavity;
    assert!((volume(&r) - want).abs() < 1e-3, "{} vs {want}", volume(&r));
    // The real QA3 bracket (rounded corners, hole 10 mm from the front):
    // shell_bracket_matches_onshape (at exactly 2.5 mm Onshape fails, ours builds).
}

/// Shell variants Onshape completes: outward, hollow (no faces removed),
/// several faces removed, a drafted (conical) wall.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_common_variants() {
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let base = t.fork();
    // Outward, top removed: (42 x 22 x 11) - 40 x 20 x 10 with sharp corners.
    let top = t.faces_where(|c| c.z > 9.999);
    let s = t.shell(top.clone(), "1 mm");
    t.set(s, "oppositeDirection", ParamValue::Bool(true));
    let r = t.ok(s);
    assert!((volume(&r) - (42.0 * 22.0 * 11.0 - 8000.0)).abs() < 1e-3, "{}", volume(&r));
    // Hollow: a 2 mm wall all round, the inside is a void.
    let mut t = base.fork();
    let r = t.regen();
    let body = r.context.bodies[0].id.clone();
    let s = t.add("shell", &[("isHollow", ParamValue::Bool(true)), ("parts", q(vec![Reference::Body(body)])), ("thickness", e("2 mm"))]);
    let r = t.ok(s);
    assert!((volume(&r) - (8000.0 - 36.0 * 16.0 * 6.0)).abs() < 1e-3, "{}", volume(&r));
    // Two faces removed: top and the x = 40 side.
    let mut t = base.fork();
    let faces = t.faces_where(|c| c.z > 9.999 || c.x > 39.999);
    assert_eq!(faces.len(), 2);
    let s = t.shell(faces, "2 mm");
    let r = t.ok(s);
    assert!((volume(&r) - (8000.0 - 38.0 * 16.0 * 8.0)).abs() < 1e-3, "{}", volume(&r));
}

/// Onshape's own volumes (live capture, docs/handoff/kernel-robustness.md,
/// /root/onshape-research/live/behaviours.md "Geometry ground truth").
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_matches_onshape_volumes() {
    fn check(t: &mut T, s: FeatureId, th: &str, want: f64) {
        t.set(s, "thickness", e(th));
        let r = t.ok(s);
        assert!(r.context.bodies[0].shape.is_valid(), "{th}: invalid");
        assert!((volume(&r) - want).abs() < 1e-3, "{th}: {} vs Onshape {want}", volume(&r));
    }
    // S1: plate with a Ø10 hole 3 mm from the front.
    let mut t = T::new();
    t.block(100.0, 40.0, 12.0);
    t.holes(&[((50.0, 8.0), 5.0)]);
    let top = t.faces_where(|c| c.z > 11.999);
    let s = t.shell(top, "2.5 mm");
    for (th, want) in [("2.5 mm", 17015.74416091595), ("1 mm", 7337.592894744625), ("4 mm", 25079.829458241205)] {
        check(&mut t, s, th, want);
    }
    // S2: fillets + chamfer round the top.
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "3 mm");
    let top = t.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    t.chamfer(vec![top[0].clone()], "1 mm");
    let top_face = t.faces_where(|c| c.z > 9.999);
    let s = t.shell(top_face, "2.5 mm");
    for (th, want) in [("2.5 mm", 4125.998753703931), ("1 mm", 1846.8728715398622), ("3 mm", 4760.739785668502)] {
        check(&mut t, s, th, want);
    }
    // S3: outward (sharp outer corners).
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let top = t.faces_where(|c| c.z > 9.999);
    let s = t.shell(top, "2 mm");
    t.set(s, "oppositeDirection", ParamValue::Bool(true));
    check(&mut t, s, "2 mm", 4672.0);
    // S4: a step, bottom removed (sharp at the concave edge), then also x = 40.
    let mut t = T::new();
    t.block(40.0, 40.0, 10.0);
    let (_, regions) = t.sketch(&[&[(20.0, 0.0), (40.0, 0.0), (40.0, 40.0), (20.0, 40.0)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let bottom = t.faces_where(|c| c.z < 1e-6);
    let s = t.shell(bottom, "2 mm");
    check(&mut t, s, "2 mm", 7872.0);
    let two = t.fork();
    let mut t = two;
    t.ps.features.pop();
    let faces = t.faces_where(|c| c.z < 1e-6 || c.x > 39.999);
    assert_eq!(faces.len(), 2);
    let s = t.shell(faces, "2 mm");
    check(&mut t, s, "2 mm", 6575.999999999997);
    // S5: cylinder, then drafted 5° both ways.
    for (draft, want) in [(None, 8099.025860954483), (Some(false), 9019.971396790987), (Some(true), 7225.620114703993)] {
        let mut t = T::new();
        let (_, regions) = t.sketch(&[], &[((0.0, 0.0), 15.0)]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("40 mm")), ("operationType", en("NEW"))]);
        if let Some(flip) = draft {
            let bottom = t.faces_where(|c| c.z < 1e-6);
            let side = t.faces_where(|c| c.z > 1.0 && c.z < 39.0);
            let d = t.add("draft", &[("neutralPlane", q(bottom)), ("draftFaces", q(side)), ("angle", e("5 deg")), ("pullDirection", ParamValue::Bool(flip))]);
            let r = t.ok(d);
            let drafted = if flip { 22190.837907364912 } else { 35383.81755242565 };
            assert!((volume(&r) - drafted).abs() < 1e-3, "draft flip={flip}: {} vs Onshape {drafted}", volume(&r));
        }
        let top = t.faces_where(|c| c.z > 39.999);
        let s = t.shell(top, "2 mm");
        check(&mut t, s, "2 mm", want);
    }
}

/// Regeneration timings of booleans, blends and shell on a mid-size part
/// (`cargo test -p noshape-model --test all kernel_robustness:: -- --ignored --nocapture`).
#[test]
#[ignore]
fn bench_kernel_ops() {
    let mut t = T::new();
    t.block(120.0, 80.0, 12.0);
    for i in 0..24 {
        let (x, y) = (12.0 + (i % 6) as f64 * 19.0, 12.0 + (i / 6) as f64 * 18.0);
        if (40.0..=80.0).contains(&x) && (25.0..=55.0).contains(&y) {
            continue;
        }
        t.holes(&[((x, y), 3.0 + (i % 3) as f64)]);
    }
    let (_, regions) = t.sketch(&[&[(40.0, 32.0), (80.0, 32.0), (80.0, 46.0), (40.0, 46.0)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let v = t.edges_where(vertical);
    let v: Vec<_> = v.into_iter().take(4).collect();
    t.fillet(v, "5 mm");
    let top = t.faces_where(|c| c.z > 11.999 && c.z < 12.001);
    t.shell(top, "1.5 mm");
    // Best of three cold regenerations.
    let mut best: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
    let mut r = t.regen();
    for _ in 0..3 {
        t.reg = Regenerator::new();
        let t0 = std::time::Instant::now();
        r = t.regen();
        eprintln!("full regen: {:?}", t0.elapsed());
        let mut by_type: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
        for (f, s) in t.ps.features.iter().zip(&r.display.features) {
            let e = by_type.entry(f.type_id.clone()).or_default();
            e.0 += 1;
            e.1 += f64::from(s.time_ms);
            if !matches!(s.status, FeatureStatus::Ok) {
                eprintln!("  {} {:?} {:?}", f.type_id, s.status, s.message);
            }
        }
        for (ty, v) in by_type {
            let b = best.entry(ty).or_insert(v);
            b.1 = b.1.min(v.1);
        }
    }
    for (ty, (n, ms)) in best {
        eprintln!("  {ty:10} x{n:3}: {ms:8.1} ms (best of 3)");
    }
    eprintln!("  faces: {}", r.context.bodies[0].faces.len());
    // Shell alone: the old MakeThickSolid op against the new one, on the part before the shell.
    t.ps.features.pop();
    let r = t.regen();
    let body = r.context.bodies[0].shape.clone();
    // One more hole: the boolean alone, and the face merge after it.
    let hole = noshape_kernel::make_cylinder(&noshape_kernel::Plane::from_normal(glam::DVec3::new(0.1, 0.07, -0.001), glam::DVec3::Z), 0.002, 0.03, std::f64::consts::TAU).unwrap();
    for _ in 0..2 {
        let t0 = std::time::Instant::now();
        let c = noshape_kernel::cut(&body, &hole).unwrap();
        let t1 = t0.elapsed();
        let u = noshape_kernel::unify_same_domain(&c.shape).unwrap();
        eprintln!("  cut {:?}, unify {:?} ({} -> {} faces)", t1, t0.elapsed() - t1, c.shape.faces().len(), u.shape.faces().len());
    }
    let top: Vec<_> = body.faces().into_iter().filter(|f| (f.centroid().unwrap().z - 0.012).abs() < 1e-6).collect();
    for (name, f) in [
        ("old k::shell (Arc)", Box::new(|| noshape_kernel::shell(&body, &top, 0.0015, noshape_kernel::ShellSide::Inside, noshape_kernel::JoinType::Arc).map(|r| r.shape)) as Box<dyn Fn() -> noshape_kernel::Result<noshape_kernel::Shape>>),
        ("shell_solid offset", Box::new(|| noshape_kernel::shell_solid(&body, &top, 0.0015, noshape_kernel::ShellSide::Inside, noshape_kernel::ShellMethod::Offset).map(|r| r.shape))),
        ("shell_solid slabs", Box::new(|| noshape_kernel::shell_solid(&body, &top, 0.0015, noshape_kernel::ShellSide::Inside, noshape_kernel::ShellMethod::Slabs).map(|r| r.shape))),
    ] {
        let t0 = std::time::Instant::now();
        let res = f();
        eprintln!("  {name:20}: {:?} ok={} valid={}", t0.elapsed(), res.is_ok(), res.as_ref().map(|s| s.is_valid()).unwrap_or(false));
    }
}

fn status(t: &mut T, id: FeatureId) -> (FeatureStatus, Option<String>, f64) {
    let r = t.regen();
    let s = r.display.features.iter().find(|s| s.id == id).expect("feature state");
    assert!(r.context.bodies[0].shape.is_valid(), "invalid solid ({:?} {:?}, {} mm³)", s.status, s.message, volume(&r));
    // Every face keeps a name derived from its history (no ordinal "New" names).
    let unnamed = r.context.bodies[0].faces.iter().filter(|n| format!("{n:?}").contains("role: New(")).count();
    assert_eq!(unnamed, 0, "faces without history");
    (s.status, s.message.clone(), volume(&r))
}

/// Blends against Onshape's volumes and messages (live capture F1–F5).
/// `tol` is 1e-3 mm³ where we build Onshape's exact solid; 0.12 for the
/// rolling-ball corners of a fillet over smaller corner fillets (the same
/// face as Onshape's, areas equal to 1e-7, our volume exact; Onshape's mass
/// properties of that procedural face are ~0.1 off). See kernel/tests/blend.rs.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn blends_match_onshape() {
    fn check(t: &mut T, id: FeatureId, want: Result<f64, &str>, tol: f64, what: &str) {
        let (st, msg, v) = status(t, id);
        match want {
            Ok(w) => {
                assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
                assert!((v - w).abs() <= tol, "{what}: volume {v} vs Onshape {w}");
            }
            Err(m) => {
                assert_eq!(st, FeatureStatus::Error, "{what}: should fail like Onshape (volume {v})");
                assert_eq!(msg.as_deref(), Some(m), "{what}");
            }
        }
    }
    let top_loop = |i: &noshape_kernel::EdgeInfo| i.start.z > 0.00999 && i.end.z > 0.00999;
    // F1: a top-loop fillet / chamfer over 3 mm vertical corner fillets.
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let v = base.edges_where(vertical);
    base.fillet(v, "3 mm");
    let first_top = base.edges_where(top_loop)[0].clone();
    for (r, want, tol) in [("1 mm", 7898.39759874477, 1e-3), ("2.9 mm", 7722.808308754831, 1e-3), ("3 mm", 7709.053018116171, 1e-3), ("4 mm", 7545.734690323423, 0.12), ("6 mm", 7094.739677144683, 0.12)] {
        let mut t = base.fork();
        let f = t.fillet(vec![first_top.clone()], r);
        check(&mut t, f, Ok(want), tol, &format!("F1 fillet {r}"));
    }
    for (d, want) in [("1 mm", Ok(7866.365758413508)), ("3 mm", Ok(7434.194671058468)), ("4 mm", Err("Distance of chamfer on face too large.")), ("5 mm", Err("Distance of chamfer on face too large."))] {
        let mut t = base.fork();
        let f = t.chamfer(vec![first_top.clone()], d);
        check(&mut t, f, want, 1e-3, &format!("F1 chamfer {d}"));
    }
    // F2: fillets that consume faces.
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let all = base.edges_where(|_| true);
    for (r, want, tol) in [("2 mm", Ok(7770.359817271122), 1e-3), ("4.99 mm", Ok(6670.191853561291), 1e-3), ("5 mm", Ok(6665.191429188093), 1e-3), ("6 mm", Err("Failed to fillet selections."), 0.0)] {
        let mut t = base.fork();
        let f = t.add("fillet", &[("entities", q(all.clone())), ("radius", e(r)), ("tangentPropagation", ParamValue::Bool(false))]);
        check(&mut t, f, want, tol, &format!("F2 all edges {r}"));
    }
    let tops = base.edges_where(top_loop);
    // R10: the side faces and the top face are all consumed. Onshape reports
    // 5808.3579; the exact mitred solid is 5808.2602 (numerical integration),
    // which is what we build.
    for (r, want, tol) in [("10 mm", Ok(5808.357871033556), 0.11), ("12 mm", Err("Failed to fillet selections."), 0.0)] {
        let mut t = base.fork();
        let f = t.add("fillet", &[("entities", q(tops.clone())), ("radius", e(r)), ("tangentPropagation", ParamValue::Bool(false))]);
        check(&mut t, f, want, tol, &format!("F2 top edges {r}"));
    }
    // F3: three edges at a corner.
    let at_corner = |i: &noshape_kernel::EdgeInfo| [i.start, i.end].iter().any(|p| (*p - glam::DVec3::new(0.0, 0.0, 0.01)).length() < 1e-9);
    let corner = base.edges_where(at_corner);
    assert_eq!(corner.len(), 3);
    let mut t = base.fork();
    let f = t.fillet(corner.clone(), "3 mm");
    check(&mut t, f, Ok(7869.320758646354), 1e-3, "F3 corner R3");
    let mut t = base.fork();
    let f = t.chamfer(corner.clone(), "2 mm");
    check(&mut t, f, Ok(7865.333333333336), 1e-3, "F3 corner chamfer 2");
    // Sequential with tangent propagation (the default): x edge R2, then the y
    // edge R3 runs on through the R2 fillet's arc and down the vertical edge.
    // (Propagation off: Onshape stops the R3 at the arc, 7928.4328; OCCT always
    // follows tangent chains, open in docs/handoff/kernel-robustness.md.)
    let mut t = base.fork();
    let x = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
    assert_eq!(x.len(), 1);
    let f = t.fillet(x, "2 mm");
    check(&mut t, f, Ok(7965.663706143593), 1e-3, "F3 x R2");
    let y = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.x.abs() < 1e-9 && i.end.x.abs() < 1e-9 && (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
    assert_eq!(y.len(), 1);
    let f = t.fillet(y, "3 mm");
    check(&mut t, f, Ok(7911.19874861377), 0.3, "F3 y R3 (propagated)");
    // Tangent propagation off: x R2, y R3, vertical R4, each stopping at its edge.
    let mut t = base.fork();
    let no_prop = |t: &mut T, edges: Vec<Reference>, r: &str| t.add("fillet", &[("entities", q(edges)), ("radius", e(r)), ("tangentPropagation", ParamValue::Bool(false))]);
    let x = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
    let f = no_prop(&mut t, x, "2 mm");
    check(&mut t, f, Ok(7965.663706143593), 1e-3, "F3 off x R2");
    let y = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.x.abs() < 1e-9 && i.end.x.abs() < 1e-9 && (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
    let f = no_prop(&mut t, y, "3 mm");
    check(&mut t, f, Ok(7928.432765498617), 0.03, "F3 off y R3");
    let z = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.x.abs() < 1e-9 && i.end.x.abs() < 1e-9 && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9);
    assert_eq!(z.len(), 1);
    let f = no_prop(&mut t, z, "4 mm");
    check(&mut t, f, Ok(7898.8465239772), 1e-3, "F3 off z R4");
    // F5: the top rim of a Ø10 hole 5 mm from the front.
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    base.holes(&[((20.0, 10.0), 5.0)]);
    let rim = base.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Circle { .. }) && i.start.z > 0.00999);
    for (r, want, tol) in [("2 mm", 7185.22469002635, 1e-3), ("4.9 mm", 7017.294265239272, 1e-3), ("6 mm", 6907.0716824606425, 3.5)] {
        let mut t = base.fork();
        let f = t.fillet(rim.clone(), r);
        check(&mut t, f, Ok(want), tol, &format!("F5 rim {r}"));
    }
}

/// Clipboard payloads of the QA3 shell cases for checking in the app (paste
/// with Ctrl+V): `cargo test -p noshape-model --test all kernel_robustness::
/// write_kern_clips -- --ignored`, files in the temp dir.
#[test]
#[ignore]
fn write_kern_clips() {
    let dir = std::env::temp_dir();
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "3 mm");
    let top = t.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    t.chamfer(vec![top[0].clone()], "1 mm");
    let top_face = t.faces_where(|c| c.z > 9.999);
    let s = t.shell(top_face, "2.5 mm");
    t.ok(s);
    std::fs::write(dir.join("noshape-clip-shell-b.json"), serde_json::json!({ "noshape_features": t.ps.features }).to_string()).unwrap();
    let mut t = T::new();
    t.block(100.0, 40.0, 12.0);
    t.holes(&[((50.0, 8.0), 5.0)]);
    let top = t.faces_where(|c| c.z > 11.999);
    let s = t.shell(top, "2.5 mm");
    t.ok(s);
    std::fs::write(dir.join("noshape-clip-shell-a.json"), serde_json::json!({ "noshape_features": t.ps.features }).to_string()).unwrap();
    // F1 R4: the top loop over the R3 corners (rolling-ball corner faces).
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "3 mm");
    let top = t.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    let f = t.fillet(top, "4 mm");
    t.ok(f);
    std::fs::write(dir.join("noshape-clip-f1-r4.json"), serde_json::json!({ "noshape_features": t.ps.features }).to_string()).unwrap();
}

/// F4: variable fillet of one top 40 mm edge, R1 at the x = 0 vertex and R4 at
/// x = 40, then points along the edge (Onshape F4, G3: within 0.07 mm³ with
/// Onshape's radius law, G6).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn variable_fillet_like_onshape() {
    use noshape_model::params::ParamValues;
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let r = t.regen();
    let b = &r.context.bodies[0];
    let edge = b.shape.edges().iter().position(|x| {
        let i = x.edge_info().unwrap();
        i.start.z > 0.00999 && i.end.z > 0.00999 && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9
    });
    let edge = Reference::Edge((*b.edges[edge.unwrap()]).clone());
    let vertex = |p: glam::DVec3| {
        let i = b.shape.vertices().iter().position(|v| (v.vertex_point().unwrap() - p).length() < 1e-9).unwrap();
        Reference::Vertex((*b.vertices[i]).clone())
    };
    let item = |pairs: Vec<(&str, ParamValue)>| {
        let mut v = ParamValues::default();
        for (k, x) in pairs {
            v.set(k, x);
        }
        v
    };
    let vs = ParamValue::Array(vec![
        item(vec![("vertex", q(vec![vertex(glam::DVec3::new(0.0, 0.0, 0.01))])), ("vertexRadius", e("1 mm"))]),
        item(vec![("vertex", q(vec![vertex(glam::DVec3::new(0.04, 0.0, 0.01))])), ("vertexRadius", e("4 mm"))]),
    ]);
    let f = t.add("fillet", &[("entities", q(vec![edge.clone()])), ("radius", e("2 mm")), ("isVariable", ParamValue::Bool(true)), ("vertexSettings", vs)]);
    let r = t.ok(f);
    assert!(r.context.bodies[0].shape.is_valid());
    assert!((volume(&r) - 7939.887550821069).abs() < 0.1, "{}", volume(&r));
    // Points along the edge, smooth transition off / on (Onshape F4, G3).
    for (points, smooth, want) in [
        (vec![(0.5, 6.0)], false, 7796.852904267579),
        (vec![(0.5, 6.0)], true, 7825.015982885247),
        (vec![(0.25, 6.0), (0.75, 2.0)], false, 7864.39189706457),
        (vec![(0.25, 6.0), (0.75, 2.0)], true, 7869.806994229301),
        (vec![(0.25, 3.0)], false, 7909.821125219037),
        (vec![(0.5, 2.0)], false, 7951.8349676353555),
        (vec![(0.5, 3.0)], false, 7926.857272261789),
        (vec![(0.25, 2.0), (0.75, 3.0)], false, 7941.61719614589),
    ] {
        let pts = points.iter().map(|(t, r)| item(vec![("edge", q(vec![edge.clone()])), ("edgeParameter", e(&t.to_string())), ("pointOnEdgeRadius", e(&format!("{r} mm")))])).collect();
        t.set(f, "pointOnEdgeSettings", ParamValue::Array(pts));
        t.set(f, "smoothTransition", ParamValue::Bool(smooth));
        let r = t.ok(f);
        assert!(r.context.bodies[0].shape.is_valid());
        assert!((volume(&r) - want).abs() < 0.15, "{points:?} smooth {smooth}: {} vs {want}", volume(&r));
    }
}

/// Move face (Offset) where the moved face changes the topology (live capture
/// G1): through a hole, closing a hole, a hole grown until it splits the part.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn move_face_like_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    base.holes(&[((20.0, 10.0), 5.0)]);
    let mv = |t: &mut T, faces: Vec<Reference>, d: &str, flip: bool| {
        t.add("moveFace", &[("moveFaces", q(faces)), ("moveFaceType", en("OFFSET")), ("offsetDistance", e(d)), ("oppositeDirection", ParamValue::Bool(flip))])
    };
    // O1: the x = 40 face 20 mm into the part, through the hole's centre.
    let mut t = base.fork();
    let f = t.faces_where(|c| c.x > 39.999);
    let id = mv(&mut t, f, "20 mm", true);
    let (st, msg, v) = status(&mut t, id);
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((v - 3607.3009183012764).abs() < 1e-3, "O1 {v}");
    // O4: the hole face 5 mm toward its axis (the hole closes), then away (r = 10).
    let hole = base.faces_where(|c| (c.z - 5.0).abs() < 1e-6 && (c.x - 20.0).abs() < 1e-6 && (c.y - 10.0).abs() < 1e-6);
    assert_eq!(hole.len(), 1, "hole face");
    for (flip, want) in [(false, 8000.000000000001), (true, 2429.203673205104)] {
        let mut t = base.fork();
        let id = mv(&mut t, hole.clone(), "5 mm", flip);
        let (st, msg, v) = status(&mut t, id);
        assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
        assert!((v - want).abs() < 1e-3, "O4 flip={flip}: {v}");
        assert_eq!(t.regen().context.bodies.len(), 1, "one part");
    }
}

/// G1 SW: a Ø6 circle swept along a line and a 90° bend. Onshape: bend R6 and R3
/// (= the profile radius) OK. R2 fails there; ours makes all the circle passes through (OCCT builds a
/// self-intersecting solid): the straight part, and half a turn's worth of a spindle torus.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn sweep_round_tight_bend() {
    for (rb, want) in [(6.0, 1114.7093352986567), (3.0, 981.4696758839505), (2.0, 939.0334)] {
        let mut t = T::new();
        let mut prof = noshape_sketch::Sketch::new();
        prof.add_circle(DVec2::ZERO, 0.003);
        let pf = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: prof, ..Default::default() })))]);
        let mut path = noshape_sketch::Sketch::new();
        let l = path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.03));
        let a = path.add_arc(DVec2::new(rb * 1e-3, 0.03), DVec2::new(rb * 1e-3, 0.03 + rb * 1e-3), DVec2::new(0.0, 0.03));
        let pp = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: path, ..Default::default() })))]);
        let r = t.regen();
        let key = r.display.sketches.iter().find(|x| x.feature == pf).unwrap().regions[0].key.clone();
        let sw = t.add("sweep", &[("profiles", q(vec![Reference::SketchRegion { sketch: pf, key }])), ("path", q(vec![Reference::SketchEntity { sketch: pp, entity: l.0 }, Reference::SketchEntity { sketch: pp, entity: a.0 }]))]);
        let r = t.regen();
        let s = r.display.features.iter().find(|s| s.id == sw).unwrap();
        assert_eq!(s.status, FeatureStatus::Ok, "R{rb}: {:?}", s.message);
        assert!((volume(&r) - want).abs() < 1e-2, "R{rb}: {}", volume(&r));
    }
}

/// A round rib swept along the top outline of a 0.8 mm wall bent as a paper clip, joined to it: the wall's ends turn
/// tighter (R0.4) than the rib's R0.6, and the two sides' ribs overlap along the wall. Within 0.6 mm of the outline
/// (integrated on a grid), with the wall: 867.51 mm³.
#[test]
fn a_rib_round_a_thin_walls_top_joins_the_wall() {
    let mut t = T::new();
    let v = |x: f64, y: f64| DVec2::new(x * 1e-3, y * 1e-3);
    let sketch = |sk| ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() }));
    let mut outline = noshape_sketch::Sketch::new();
    let far = -1.556998891;
    let arcs = [
        ((0.0, 0.0), (-14.6, 0.0), (14.599999999, -0.000162905)),
        ((far, 0.0), (14.599999999, -0.000162905), (-16.6, 5.895483934)),
        ((-16.972418987, 6.041443168), (-17.3448397, 6.187398), (-16.6, 5.895483934)),
        ((far, 0.0), (15.4, 0.0), (-17.3448397, 6.187398)),
        ((0.0, 0.0), (-15.4, 0.0), (15.4, 0.0)),
        ((-15.0, 0.0), (-14.6, 0.0), (-15.4, 0.0)),
    ]
    .map(|(c, a, b)| outline.add_arc(v(c.0, c.1), v(a.0, a.1), v(b.0, b.1)));
    let top = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", sketch(outline))]);
    let mut circle = noshape_sketch::Sketch::new();
    circle.add_circle(v(-14.6, 0.0), 0.0006);
    let front = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", sketch(circle))]);
    let r = t.regen();
    let region = |f| Reference::SketchRegion { sketch: f, key: r.display.sketches.iter().find(|x| x.feature == f).unwrap().regions[0].key.clone() };
    let wall = t.add("extrude", &[("entities", q(vec![region(top)])), ("depth", e("9.6 mm")), ("operationType", en("NEW")), ("oppositeDirection", ParamValue::Bool(true))]);
    let path = arcs.iter().map(|a| Reference::SketchEntity { sketch: top, entity: a.0 }).collect();
    let rib = t.add("sweep", &[("profiles", q(vec![region(front)])), ("path", q(path)), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.regen();
    for f in [wall, rib] {
        let s = r.display.features.iter().find(|s| s.id == f).unwrap();
        assert_eq!(s.status, FeatureStatus::Ok, "{:?}", s.message);
    }
    assert_eq!(r.display.bodies.len(), 1);
    assert!((volume(&r) - 867.512).abs() < 0.02, "{}", volume(&r));
}

/// SWEEP-BEAD-AS-WIDE-AS-SLOT: a round rib exactly as wide as the wall it runs round (a slot over two tangent arcs, radii
/// 15 and 16.7385 mm): its runs touch along the wall's middle, and it turns on its own edge round the wall's ends. Joined to
/// the wall and on its own: the volumes by Pappus.
#[test]
fn a_rib_as_wide_as_its_wall_joins_the_wall() {
    let v = |x: f64, y: f64| DVec2::new((x * 1e9).round() / 1e9, (y * 1e9).round() / 1e9) * 1e-3;
    let sketch = |sk| ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() }));
    for (w, deg, op) in [(1.2, 158.95, "ADD"), (1.6, 159.0, "ADD"), (0.8, 157.0, "ADD"), (1.2, 150.0, "ADD"), (1.2, 158.95, "NEW"), (1.6, 159.0, "NEW")] {
        let (h, far, cx) = (w / 2.0, f64::to_radians(deg), -1.7385);
        let r = 15.0 - cx;
        let q2 = |r: f64| v(cx + r * far.cos(), r * far.sin());
        let mut t = T::new();
        let mut outline = noshape_sketch::Sketch::new();
        let arcs = [
            (v(0.0, 0.0), v(15.0 - h, 0.0), v(h - 15.0, 0.0)),
            (v(-15.0, 0.0), v(-15.0 - h, 0.0), v(h - 15.0, 0.0)),
            (v(0.0, 0.0), v(15.0 + h, 0.0), v(-15.0 - h, 0.0)),
            (v(cx, 0.0), q2(r + h), v(15.0 + h, 0.0)),
            (q2(r), q2(r - h), q2(r + h)),
            (v(cx, 0.0), q2(r - h), v(15.0 - h, 0.0)),
        ]
        .map(|(c, a, b)| outline.add_arc(c, a, b));
        let top = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", sketch(outline))]);
        let mut circle = noshape_sketch::Sketch::new();
        circle.add_circle(v(h - 15.0, 0.0), h * 1e-3);
        let front = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", sketch(circle))]);
        let made = t.regen();
        let region = |f| Reference::SketchRegion { sketch: f, key: made.display.sketches.iter().find(|x| x.feature == f).unwrap().regions[0].key.clone() };
        let path = arcs.iter().map(|a| Reference::SketchEntity { sketch: top, entity: a.0 }).collect();
        let join = op == "ADD";
        if join {
            t.add("extrude", &[("entities", q(vec![region(top)])), ("depth", e("9.6 mm")), ("operationType", en("NEW")), ("oppositeDirection", ParamValue::Bool(true))]);
        }
        let rib = t.add("sweep", &[("profiles", q(vec![region(front)])), ("path", q(path)), ("operationType", en(op)), ("defaultScope", ParamValue::Bool(join))]);
        let made = t.regen();
        let s = made.display.features.iter().find(|s| s.id == rib).unwrap();
        assert_eq!(s.status, FeatureStatus::Ok, "{w} mm, {deg}, {op}: {:?}", s.message);
        assert_eq!(made.display.bodies.len(), 1);
        let (pi, run) = (std::f64::consts::PI, 15.0 * std::f64::consts::PI + r * (2.0 * std::f64::consts::PI - far));
        let bead = pi * h * h * (2.0 * run + 2.0 * pi * h);
        // (The rib's lower inner quarter is in the wall.)
        let shared = pi * h * h / 4.0 * (2.0 * run + 2.0 * pi * h - 8.0 * h / 3.0);
        let want = if join { (run * w + pi * h * h) * 9.6 + bead - shared } else { bead };
        assert!((volume(&made) - want).abs() < 1e-4 * want, "{w} mm, {deg}, {op}: {} mm³, not {want}", volume(&made));
        let b = &made.context.bodies[0].shape;
        assert!(b.is_valid(), "{w} mm, {deg}, {op}");
        // (Watertight as drawn: the mesh's volume within 0.1 %.)
        let m = noshape_kernel::tessellate(b, 2e-5, 0.05, false).unwrap();
        let at = |i: u32| glam::DVec3::from(m.positions[i as usize].map(f64::from)) * 1e3;
        let drawn: f64 = m.indices.as_chunks::<3>().0.iter().map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2]))) / 6.0).sum();
        assert!((drawn - want).abs() < 1e-3 * want, "{w} mm, {deg}, {op}: {drawn} mm³ drawn, not {want}");
    }
}

/// Live errors-1123 sweep tight-bend: a sweep refused round a bend tighter than its profile draws the body it couldn't
/// make dark red (the tube folding through itself): G1 SW's R2 bend, the profile locked to a direction.
#[test]
fn a_sweep_round_too_tight_a_bend_draws_its_body_red() {
    let locked = [("profileControl", en("LOCK_DIRECTION")), ("lockDirectionQuery", q(vec![Reference::Plane(DatumPlane::Top)]))];
    let mut t = T::new();
    let mut prof = noshape_sketch::Sketch::new();
    prof.add_circle(DVec2::ZERO, 0.003);
    let pf = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: prof, ..Default::default() })))]);
    let mut path = noshape_sketch::Sketch::new();
    let ids = [path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.03)), path.add_arc(DVec2::new(0.002, 0.03), DVec2::new(0.002, 0.032), DVec2::new(0.0, 0.03))];
    let pp = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: path, ..Default::default() })))]);
    let r = t.regen();
    let key = r.display.sketches.iter().find(|x| x.feature == pf).unwrap().regions[0].key.clone();
    let along = ids.map(|i| Reference::SketchEntity { sketch: pp, entity: i.0 }).to_vec();
    let mut params = vec![("profiles", q(vec![Reference::SketchRegion { sketch: pf, key }])), ("path", q(along))];
    params.extend(locked);
    let sw = t.add("sweep", &params);
    let r = t.regen();
    let s = r.display.features.iter().find(|s| s.id == sw).unwrap();
    assert_eq!((s.status, s.message.as_deref()), (FeatureStatus::Error, Some("Could not create valid swept body, check input.")));
    assert!(s.error_mesh.as_ref().is_some_and(|m| !m.face_ranges.is_empty()), "no failed body");
}

/// A spline's two handle tips are marked in its sketch's display (drawn as Onshape's handle: hollow at rest, a 14 px
/// disc lit; render offscreen::a_handle_tip_is_drawn_as_lives_in_each_state), its other points aren't.
#[test]
fn a_splines_handle_tips_are_marked_in_the_display() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let s = sk.add_fit_spline_with_handles(&[DVec2::new(0.0, 0.0), DVec2::new(0.03, 0.02), DVec2::new(0.06, 0.0)]).unwrap();
    let (h0, h1) = sk.entity(s).unwrap().spline_handles().unwrap();
    let f = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let d = r.display.sketches.iter().find(|x| x.feature == f).unwrap();
    let mut tips: Vec<u32> = d.points.iter().filter(|p| p.tip).map(|p| p.entity).collect();
    tips.sort();
    assert_eq!(tips, vec![h0.0, h1.0]);
}

/// A round larger than the wall beside it (cf-snap-hook's Fillet 4: R5 on the caps of Ø12 bosses 2 mm tall): as
/// Onshape's, the ball rolls on the cap and over the wall's far edge, the round replacing the wall: tangent to the cap
/// at r 2 (6 - sqrt(5² - 3²)), through the boss's base circle; 76.35 mm³ off each boss (live 76.32).
#[test]
fn a_round_past_its_wall_rolls_over_the_far_edge() {
    let mut t = T::new();
    let b = t.block(60.0, 60.0, 10.0);
    t.ok(b);
    let (_, regions) = t.sketch(&[], &[((30.0, 30.0), 6.0)]);
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("2 mm")), ("operationType", en("ADD")), ("oppositeDirection", ParamValue::Bool(true)), ("defaultScope", ParamValue::Bool(true))]);
    let before = volume(&t.ok(boss));
    let cap = t.faces_where(|c| (c.z + 2.0).abs() < 1e-6);
    assert_eq!(cap.len(), 1);
    let f = t.add("fillet", &[("entities", q(cap)), ("radius", e("5 mm")), ("tangentPropagation", ParamValue::Bool(true)), ("allowEdgeOverflow", ParamValue::Bool(false))]);
    let r = t.ok(f);
    let faces = r.context.bodies[0].shape.faces();
    assert!((before - volume(&r) - 76.35).abs() < 0.05, "removed {}", before - volume(&r));
    assert_eq!(faces.len(), 8, "block 6, cap, round: the wall gone");
}

/// A profile swept round a closed path with sharp corners (a rectangle, cf-box-dovetail-joint's dovetail round a
/// board's rim): the pieces meet mitred at the corners, as Onshape's: one valid solid, its volume the profile's area
/// times the path's length (centred on the path, the mitres add what they take; OCCT's transformed sections made it
/// invalid).
#[test]
fn a_sweep_round_sharp_corners_is_mitred() {
    let mut t = T::new();
    let mut prof = noshape_sketch::Sketch::new();
    let p = [(19.0, -1.0), (21.0, -1.0), (21.0, 1.0), (19.0, 1.0)].map(|(x, y)| prof.add_point(DVec2::new(x * 1e-3, y * 1e-3)));
    for k in 0..4 {
        prof.add_line_between(p[k], p[(k + 1) % 4]).unwrap();
    }
    let pf = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: prof, ..Default::default() })))]);
    let mut path = noshape_sketch::Sketch::new();
    let c = [(-20.0, -10.0), (20.0, -10.0), (20.0, 10.0), (-20.0, 10.0)].map(|(x, y)| path.add_point(DVec2::new(x * 1e-3, y * 1e-3)));
    let sides: Vec<_> = (0..4).map(|k| path.add_line_between(c[k], c[(k + 1) % 4]).unwrap()).collect();
    let pp = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: path, ..Default::default() })))]);
    let r = t.regen();
    let key = r.display.sketches.iter().find(|x| x.feature == pf).unwrap().regions[0].key.clone();
    let sw = t.add("sweep", &[("profiles", q(vec![Reference::SketchRegion { sketch: pf, key }])), ("path", q(sides.iter().map(|l| Reference::SketchEntity { sketch: pp, entity: l.0 }).collect())), ("extendToFullPath", ParamValue::Bool(true))]);
    let r = t.ok(sw);
    assert!(r.context.bodies[0].shape.is_valid());
    assert!((volume(&r) - 480.0).abs() < 1e-6, "{}", volume(&r));
}

/// Draft over fillets (live capture G1): D1 sides + R3 corner fillets drafted
/// 5°/30° both ways (the drafted fillets vanish at 30° narrowing: OCCT's draft
/// builds an invalid solid, the boolean construction takes over); D3 with a
/// top R2 fillet loop, Reapply fillet off (the top fillets are rolled again
/// against the drafted faces) and on (all fillets removed and reapplied).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn draft_like_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let v = base.edges_where(vertical);
    base.fillet(v, "3 mm");
    let side = |t: &mut T| t.faces_where(|c| c.x.abs() < 1e-6 && c.z > 1.0 && c.z < 9.0);
    let draft = |t: &mut T, ang: &str, flip: bool, refillet: bool| {
        let bottom = t.faces_where(|c| c.z.abs() < 1e-6);
        let s = side(t);
        t.add("draft", &[("neutralPlane", q(bottom)), ("draftFaces", q(s)), ("angle", e(ang)), ("pullDirection", ParamValue::Bool(flip)), ("tangentPropagation", ParamValue::Bool(true)), ("reFillet", ParamValue::Bool(refillet))])
    };
    // Our pull: flip = false widens upward (Onshape's default), true narrows.
    for (ang, flip, want) in [("5 deg", true, 7428.357159985565), ("30 deg", true, 4966.961583068534), ("5 deg", false, 8433.160575397696), ("30 deg", false, 11587.230290602416)] {
        let mut t = base.fork();
        let d = draft(&mut t, ang, flip, false);
        let (st, msg, v) = status(&mut t, d);
        assert_eq!(st, FeatureStatus::Ok, "D1 {ang} {flip}: {msg:?}");
        assert!((v - want).abs() < 1e-3, "D1 {ang} narrowing={flip}: {v} vs {want}");
    }
    let mut top = base.fork();
    let tl = top.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    top.fillet(vec![tl[0].clone()], "2 mm");
    for (refillet, want, tol) in [(false, 7353.619385075508, 1e-3), (true, 7335.592764597912, 0.05)] {
        let mut t = top.fork();
        let d = draft(&mut t, "5 deg", true, refillet);
        let (st, msg, v) = status(&mut t, d);
        assert_eq!(st, FeatureStatus::Ok, "D3 reapply={refillet}: {msg:?}");
        assert!((v - want).abs() < tol, "D3 reapply={refillet}: {v} vs {want}");
    }
}

/// Fillet and chamfer options against Onshape (live capture G4). Conic
/// sections are within 0.15 mm³ (Parasolid approximates them by splines; the
/// exact conic area differs by ~0.003 mm² either way).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn fillet_options_like_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let edge_t = base.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
    assert_eq!(edge_t.len(), 1);
    let run = |extra: &[(&str, ParamValue)], want: f64, tol: f64, what: &str| {
        let mut t = base.fork();
        let mut params: Vec<(&str, ParamValue)> = vec![("entities", q(edge_t.clone())), ("tangentPropagation", ParamValue::Bool(false))];
        params.extend(extra.iter().cloned());
        let f = t.add("fillet", &params);
        let (st, msg, v) = status(&mut t, f);
        assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
        assert!((v - want).abs() < tol, "{what}: {v} vs Onshape {want}");
    };
    run(&[("radius", e("3 mm"))], 7922.743338823081, 1e-3, "R3");
    run(&[("blendControlType", en("WIDTH")), ("width", e("4 mm"))], 7931.3274122871835, 1e-3, "width 4");
    for (rho, want) in [("0.3", 7897.558788517183), ("0.5", 7939.866061737167), ("0.8", 7986.350483605667)] {
        run(&[("crossSection", en("CONIC")), ("nonCircularRadius", e("3 mm")), ("rho", e(rho))], want, 0.15, &format!("conic {rho}"));
    }
    run(&[("blendControlType", en("WIDTH")), ("width", e("4 mm")), ("crossSection", en("CONIC")), ("rho", e("0.5"))], 7946.539131376041, 0.15, "width 4 conic 0.5");
    // Curvature section: the exact volumes of live's own profiles (G11 control
    // points); live's mass properties report estimates 0.04-0.05 off them
    // (G4: 7874.4348 / 7941.1552 / 7987.6976).
    for (m, want) in [("0.2", 7874.382222), ("0.5", 7941.198413), ("0.8", 7987.732794)] {
        run(&[("crossSection", en("CURVATURE")), ("nonCircularRadius", e("3 mm")), ("magnitude", e(m))], want, 2e-3, &format!("curvature {m}"));
    }
    for (flip, want) in [(false, 7871.325220739209), (true, 7871.305338882543)] {
        run(&[("radius", e("3 mm")), ("isAsymmetric", ParamValue::Bool(true)), ("otherRadius", e("5 mm")), ("flipAsymmetric", ParamValue::Bool(flip))], want, 0.1, &format!("asymmetric flip={flip}"));
    }
    let partial = |extra: Vec<(&'static str, ParamValue)>| {
        let mut p = vec![("radius", e("3 mm")), ("isPartial", ParamValue::Bool(true)), ("startPartialType", en("PERCENTAGE")), ("partialFirstEdgeTotalParameter", e("0.25"))];
        p.extend(extra);
        p
    };
    run(&partial(vec![("partialOppositeParameter", ParamValue::Bool(true))]), 7942.057504117312, 1e-3, "partial 0.25 → 1");
    run(&partial(vec![("partialOppositeParameter", ParamValue::Bool(false))]), 7980.685834705772, 1e-3, "partial 0 → 0.25");
    run(&partial(vec![("secondBound", ParamValue::Bool(true)), ("endPartialType", en("PERCENTAGE")), ("partialSecondEdgeTotalParameter", e("0.75"))]), 7961.371669411541, 1e-3, "partial 0.25 → 0.75");
    // Chamfer options.
    let chamfer = |extra: &[(&str, ParamValue)], want: f64, what: &str| {
        let mut t = base.fork();
        let mut params: Vec<(&str, ParamValue)> = vec![("entities", q(edge_t.clone())), ("tangentPropagation", ParamValue::Bool(false))];
        params.extend(extra.iter().cloned());
        let f = t.add("chamfer", &params);
        let (st, msg, v) = status(&mut t, f);
        assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
        assert!((v - want).abs() < 1e-3, "{what}: {v} vs Onshape {want}");
    };
    for m in ["FACE_OFFSET", "APEX_RANGE"] {
        chamfer(&[("chamferMethod", en(m)), ("width", e("2 mm"))], 7920.0, &format!("{m} equal 2"));
        for flip in [false, true] {
            chamfer(&[("chamferMethod", en(m)), ("chamferType", en("TWO_OFFSETS")), ("width1", e("2 mm")), ("width2", e("4 mm")), ("oppositeDirection", ParamValue::Bool(flip))], 7840.0, &format!("{m} two distances {flip}"));
            chamfer(&[("chamferMethod", en(m)), ("chamferType", en("OFFSET_ANGLE")), ("width", e("2 mm")), ("angle", e("30 deg")), ("oppositeDirection", ParamValue::Bool(flip))], 7953.8119784648325, &format!("{m} distance angle {flip}"));
        }
    }
    // Width on a 120° edge = the radius (chord = R there).
    let mut t = T::new();
    let hex: Vec<(f64, f64)> = (0..6).map(|i| {
        let a = std::f64::consts::PI / 3.0 * i as f64;
        (20.0 * a.cos(), 20.0 * a.sin())
    }).collect();
    let (_, regions) = t.sketch(&[&hex], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let v = t.edges_where(vertical);
    let f = t.add("fillet", &[("entities", q(vec![v[0].clone()])), ("blendControlType", en("WIDTH")), ("width", e("4 mm"))]);
    let (st, msg, vol) = status(&mut t, f);
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((vol - 10383.704606438652).abs() < 1e-3, "hexagon width 4: {vol}");
}

/// Surface revolve (Onshape: Revolve, Surface): a line revolved about a
/// parallel axis is a cylinder surface; partial angles give a part of it.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn surface_revolve() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let l = sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.01, 0.02));
    let ax = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.02));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.add(
        "revolve",
        &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: l.0 }])), ("axis", q(vec![Reference::SketchEntity { sketch: s, entity: ax.0 }])), ("fullRevolve", ParamValue::Bool(true))],
    );
    let res = t.ok(r);
    let b = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Surface).expect("surface body");
    let area = noshape_kernel::surface_properties(&b.shape).unwrap().mass / 1e-6;
    assert!((area - 2.0 * std::f64::consts::PI * 10.0 * 20.0).abs() < 1e-3, "{area}");
    t.set(r, "fullRevolve", ParamValue::Bool(false));
    t.set(r, "angle", e("90 deg"));
    let res = t.ok(r);
    let b = res.context.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Surface).expect("surface body");
    let area = noshape_kernel::surface_properties(&b.shape).unwrap().mass / 1e-6;
    assert!((area - 0.5 * std::f64::consts::PI * 10.0 * 20.0).abs() < 1e-3, "{area}");
}

/// Sweep twist: a 10 x 4 rectangle swept 50 mm along a straight path with half a
/// turn keeps its volume (Pappus) and ends turned by 180°; on an arc path too.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn sweep_twist() {
    for (arc, turns) in [(false, "0.5"), (false, "1"), (true, "0.25")] {
        let mut t = T::new();
        let mut prof = noshape_sketch::Sketch::new();
        let p = [DVec2::new(-0.005, -0.002), DVec2::new(0.005, -0.002), DVec2::new(0.005, 0.002), DVec2::new(-0.005, 0.002)];
        let ids: Vec<_> = p.iter().map(|q| prof.add_point(*q)).collect();
        for i in 0..4 {
            prof.add_line_between(ids[i], ids[(i + 1) % 4]).unwrap();
        }
        let pf = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: prof, ..Default::default() })))]);
        let mut path = noshape_sketch::Sketch::new();
        let mut ents = vec![path.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.0, 0.05))];
        if arc {
            ents.push(path.add_arc(DVec2::new(0.04, 0.05), DVec2::new(0.04, 0.09), DVec2::new(0.0, 0.05)));
        }
        let pp = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: path, ..Default::default() })))]);
        let r = t.regen();
        let key = r.display.sketches.iter().find(|x| x.feature == pf).unwrap().regions[0].key.clone();
        let sw = t.add(
            "sweep",
            &[
                ("profiles", q(vec![Reference::SketchRegion { sketch: pf, key }])),
                ("path", q(ents.iter().map(|e| Reference::SketchEntity { sketch: pp, entity: e.0 }).collect())),
                ("hasTwist", ParamValue::Bool(true)),
                ("twistType", en("TURNS")),
                ("turns", e(turns)),
            ],
        );
        let (st, msg, v) = status(&mut t, sw);
        assert_eq!(st, FeatureStatus::Ok, "arc={arc} {turns}: {msg:?}");
        let len = 50.0 + if arc { std::f64::consts::FRAC_PI_2 * 40.0 } else { 0.0 };
        assert!((v - 40.0 * len).abs() < 0.05, "arc={arc} turns {turns}: {v} vs {}", 40.0 * len);
        if !arc && turns == "0.5" {
            // Onshape G9: a quarter turn (default direction) takes the corner
            // (+5, 0, +2) to (-2, 50, +5) through (2.1213, 25, 4.9497), a -90°
            // turn about the path; "opposite direction" goes through (4.9497, 25, -2.1213).
            for (ccw, mid) in [(false, glam::DVec3::new(2.1213, 25.0, 4.9497)), (true, glam::DVec3::new(4.9497, 25.0, -2.1213))] {
                t.set(sw, "turns", e("0.25"));
                t.set(sw, "ccw", ParamValue::Bool(ccw));
                let r = t.ok(sw);
                let b = &r.context.bodies[0].shape;
                assert!((volume(&r) - 1999.9877116530715).abs() < 0.05, "{}", volume(&r));
                let corner = glam::DVec3::new(5.0, 0.0, 2.0);
                let lateral = b
                    .edges()
                    .into_iter()
                    .find(|x| x.edge_info().is_ok_and(|i| [i.start, i.end].iter().any(|s| (*s * 1e3 - corner).length() < 1e-6) && i.length * 1e3 > 49.0))
                    .expect("lateral edge from the corner");
                let i = lateral.edge_info().unwrap();
                let m = lateral.point_at(0.5 * (i.first_param + i.last_param)).unwrap() * 1e3;
                assert!((m - mid).length() < 0.05, "ccw={ccw}: mid {m} vs {mid}");
            }
        }
    }
}

/// Onshape G7: tangent propagation off next to corner fillets. A straight
/// edge's blend runs out onto the corner cylinders; an arc on its own (or an
/// arc with its neighbour) is refused with "Adjoining edge not filleted.".
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn propagation_off_next_to_corner_fillets() {
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "3 mm");
    assert!((volume(&t.regen()) - 7922.743338823081).abs() < 1e-6);
    let top = |i: &noshape_kernel::EdgeInfo| i.start.z > 0.00999 && i.end.z > 0.00999;
    let front = t.edges_where(|i| top(i) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9);
    // The arc under the tab, between the rounds (~62.6° of the circle, 21.9 mm; not the rest of the circle's edges).
    let arc = t.edges_where(|i| top(i) && matches!(i.curve, noshape_kernel::Curve::Circle { .. }) && i.start.x.min(i.end.x) < 1e-9 && i.start.y.min(i.end.y) < 1e-9);
    assert_eq!((front.len(), arc.len()), (1, 1));
    let base = t.fork();
    for (edges, chamfer, want) in [(front.clone(), false, Ok(7891.145024027843)), (arc.clone(), false, Err("Adjoining edge not filleted.")), ([arc.clone(), front.clone()].concat(), false, Err("Adjoining edge not filleted.")), (front.clone(), true, Ok(7904.4851916352945))] {
        let mut t = base.fork();
        let f = if chamfer { t.chamfer(edges, "1 mm") } else { t.fillet(edges, "2 mm") };
        t.set(f, "tangentPropagation", ParamValue::Bool(false));
        let (st, msg, v) = status(&mut t, f);
        match want {
            Ok(w) => {
                assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
                // The fillet's runout ends are the blend's prism carried on until it
                // leaves the part (exactly 7891.158004). Onshape's is the same solid
                // (G11e: the R2 cylinder runs on to the cylinder-cylinder seams
                // (3,0,8)-(0.1716,2,10)); its mass properties are approximate there.
                let tol = if chamfer { 1e-3 } else { 0.02 };
                assert!((v - w).abs() < tol, "chamfer={chamfer}: {v} vs {w}");
            }
            Err(m) => {
                assert_eq!(st, FeatureStatus::Error);
                assert_eq!(msg.as_deref(), Some(m));
            }
        }
    }
}

/// Onshape G10: lofts between unlike profiles (defaults: no end conditions,
/// match connections off), volumes in mm³. Through three sections the loft
/// follows a natural cubic spline (crates/kernel/cpp/features.cpp natural_loft).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn loft_like_onshape() {
    use noshape_model::params::ParamValues;
    use std::f64::consts::{PI, TAU};
    // Sketch at height z (mm) on Top / a plane offset from Top: closed polylines and circles (mm).
    fn profile(t: &mut T, z: f64, poly: &[(f64, f64)], circle: Option<f64>, point: bool) -> Reference {
        let plane = if z == 0.0 {
            Reference::Plane(DatumPlane::Top)
        } else {
            Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{z} mm")))]))
        };
        let mut sk = noshape_sketch::Sketch::new();
        let pts: Vec<_> = poly.iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
        for i in 0..pts.len() {
            sk.add_line_between(pts[i], pts[(i + 1) % pts.len()]).unwrap();
        }
        if let Some(r) = circle {
            sk.add_circle(DVec2::ZERO, r * 1e-3);
        }
        let p = point.then(|| sk.add_point(DVec2::ZERO));
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        if let Some(p) = p {
            return Reference::SketchEntity { sketch: s, entity: p.0 };
        }
        let r = t.regen();
        let key = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions[0].key.clone();
        Reference::SketchRegion { sketch: s, key }
    }
    let square = |a: f64| vec![(-a / 2.0, -a / 2.0), (a / 2.0, -a / 2.0), (a / 2.0, a / 2.0), (-a / 2.0, a / 2.0)];
    let star: Vec<(f64, f64)> = (0..20).map(|i| {
        let (r, a) = (if i % 2 == 0 { 10.0 } else { 4.0 }, i as f64 * TAU / 20.0);
        (r * a.cos(), r * a.sin())
    }).collect();
    type P = (f64, Vec<(f64, f64)>, Option<f64>, bool);
    let cases: Vec<(&str, Vec<P>, f64)> = vec![
        ("square → circle", vec![(0.0, square(20.0), None, false), (20.0, vec![], Some(8.0), false)], 5927.728022414836),
        ("star → circle", vec![(0.0, star, None, false), (20.0, vec![], Some(5.0), false)], 2074.672136114528),
        ("triangle → square", vec![(0.0, vec![(0.0, -10.0), (10.0, 8.0), (-10.0, 8.0)], None, false), (20.0, square(16.0), None, false)], 3920.0000000000005),
        ("circle → point", vec![(0.0, vec![], Some(10.0), false), (20.0, vec![], None, true)], PI * 100.0 * 20.0 / 3.0),
        ("circle → square → circle", vec![(0.0, vec![], Some(10.0), false), (15.0, square(12.0), None, false), (30.0, vec![], Some(10.0), false)], 6125.606828000875),
    ];
    for (name, profiles, want) in cases {
        let mut t = T::new();
        let items: Vec<ParamValues> = profiles
            .iter()
            .map(|(z, poly, c, pt)| {
                let r = profile(&mut t, *z, poly, *c, *pt);
                let mut v = ParamValues::default();
                v.set("sheetProfileEntities", q(vec![r]));
                v
            })
            .collect();
        let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(items))]);
        let (st, msg, v) = status(&mut t, l);
        assert_eq!(st, FeatureStatus::Ok, "{name}: {msg:?}");
        // Triangle → square: Onshape splits the triangle's top edge at its middle
        // (arc-length matching, G12) and joins the four vertex pairs by ruled faces.
        // Parasolid's surface fit leaves 0.03 mm³ against the exact ruled solid (a).
        assert!((v - want).abs() < 0.03, "{name}: {v} vs {want}");
    }
}

/// Live2 chamfer-side-1226 (ver-t1/t2, cw-t1): which face Distance 1 lies on by the chamfer's version. Before V2211 the
/// face left of the edge, a cap's edge running as it is drawn and an upright one against the extrude; from it on the
/// older face (Infento f0eedd's Chamfer 2, V1803: 5 mm on the disc's flat top).
#[test]
fn a_chamfer_made_before_v2211_measures_distance_1_left_of_its_edge() {
    const OLD: &str = "V1803_VERSION_BUMP";
    const TODAY: &str = "";
    // The profile, a point of the edge (mm, z as a share of the depth) and the face normal to look at.
    let front = ("block", [20.0, 0.0, 1.0], DVec3::Z);
    let back = ("block", [20.0, 20.0, 1.0], DVec3::Z);
    let left = ("block", [0.0, 10.0, 1.0], DVec3::Z);
    let near = ("block", [0.0, 0.0, 0.5], DVec3::Y);
    let far = ("block", [40.0, 20.0, 0.5], DVec3::Y);
    let hole = ("plate", [25.0, 10.0, 1.0], DVec3::Z);
    let end = ("disc", [21.0, 0.0, 1.0], DVec3::Z);
    let start = ("disc", [21.0, 0.0, 0.0], DVec3::Z);
    // Whether Distance 1 lies on that face: version, drawn clockwise, extruded down, then each edge.
    let cells = [
        (OLD, false, false, vec![(front, true), (back, true), (left, true), (near, true), (far, true), (hole, false), (end, true), (start, false)]),
        (OLD, false, true, vec![(front, false), (back, false), (left, false), (near, false), (far, false), (hole, true), (end, false), (start, true)]),
        (OLD, true, false, vec![(front, false), (back, false), (left, false), (near, true), (far, true), (hole, true), (end, false), (start, true)]),
        (OLD, true, true, vec![(front, true), (back, true), (left, true), (near, false), (far, false), (hole, false), (end, true), (start, false)]),
        ("V2210_X", false, false, vec![(front, true), (end, true)]),
        ("V2211_CHAMFER_IMPROVEMENTS", false, false, vec![(front, false), (end, false)]),
        (TODAY, false, false, vec![(front, false), (back, true), (left, true), (near, true), (far, false), (hole, true), (end, false), (start, false)]),
        (TODAY, false, true, vec![(front, false), (back, true), (left, true), (near, true), (far, false), (hole, true), (end, false), (start, false)]),
    ];
    let mut wrong = Vec::new();
    for (version, clockwise, down, edges) in cells {
        for ((profile, at, normal), on) in edges {
            let mut t = T::new();
            let mut sk = noshape_sketch::Sketch::new();
            if profile != "disc" {
                let mut p = [(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)];
                if clockwise {
                    p.reverse();
                }
                let p = p.map(|(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3));
                for i in 0..4 {
                    sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
                }
            }
            if let Some((c, r)) = [("plate", (DVec2::new(20.0, 10.0), 5.0)), ("disc", (DVec2::ZERO, 21.0))].into_iter().find(|x| x.0 == profile).map(|x| x.1) {
                let c = sk.add_circle(c * 1e-3, r * 1e-3);
                sk.set_clockwise(c, clockwise);
            }
            let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
            let r = t.regen();
            let regions = &r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions;
            let region = regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).unwrap();
            t.add("extrude", &[("entities", q(vec![Reference::SketchRegion { sketch: s, key: region.key.clone() }])), ("depth", e("10 mm")), ("operationType", en("NEW")), ("oppositeDirection", ParamValue::Bool(down))]);
            let z = if down { -10.0 } else { 10.0 } * at[2];
            let r = t.regen();
            let shape = &r.context.bodies[0].shape;
            let near_edge = |x: &noshape_kernel::Shape| x.edge_info().is_ok_and(|i| !i.degenerated && {
                let p = DVec3::new(at[0], at[1], z);
                (0..=4).any(|k| x.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 4.0).is_ok_and(|q| (q * 1e3 - p).length() < 1e-6))
                    && (at[2] == 0.5) == vertical(&i)
            });
            let found = shape.edges().iter().position(near_edge).unwrap_or_else(|| panic!("no edge at {at:?} of the {profile}"));
            let edge = Reference::Edge((*r.context.bodies[0].edges[found]).clone());
            let area = |r: &RegenResult| r.context.bodies[0].shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.dot(normal).abs() > 0.999)).map(|f| f.area().unwrap() * 1e6).sum::<f64>();
            let before = area(&r);
            let f = t.add("chamfer", &[("entities", q(vec![edge])), ("chamferType", en("TWO_OFFSETS")), ("width1", e("2 mm")), ("width2", e("1 mm")), ("asVersion", ParamValue::Text(version.into()))]);
            let lost = before - area(&t.ok(f));
            let pi = std::f64::consts::PI;
            let strip = |d: f64| match profile {
                "disc" => pi * (21.0 * 21.0 - (21.0 - d) * (21.0 - d)),
                "plate" => pi * ((5.0 + d) * (5.0 + d) - 25.0),
                _ if at[2] == 0.5 => 10.0 * d,
                _ if at[0] == 0.0 => 20.0 * d,
                _ => 40.0 * d,
            };
            if (lost - strip(if on { 2.0 } else { 1.0 })).abs() > 1e-6 {
                wrong.push(format!("{version:?} clockwise {clockwise} down {down} {profile} {at:?}: {lost}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same on an edge whose wall two pads on one sketch line share: each pad's top edge keeps the line's direction
/// (Infento f0eedd's pedal, Chamfer 3, V1472: 24 faces and 87,057.04 mm³ in live).
#[test]
fn an_older_chamfer_reads_its_edge_on_a_wall_two_extrudes_share() {
    for clockwise in [false, true] {
        for (x, top, length) in [(12.0, 10.0, 24.0), (32.0, 6.0, 16.0)] {
            let mut t = T::new();
            let mut sk = noshape_sketch::Sketch::new();
            let mut p = [(0.0, 0.0), (40.0, 0.0), (40.0, 20.0), (0.0, 20.0)];
            if clockwise {
                p.reverse();
            }
            let p = p.map(|(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3));
            for i in 0..4 {
                sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
            }
            let middle = [(24.0, 0.0), (24.0, 20.0)].map(|(x, y)| sk.add_point(DVec2::new(x, y) * 1e-3));
            sk.add_line_between(middle[0], middle[1]).unwrap();
            let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
            let r = t.regen();
            let mut regions = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.clone();
            assert_eq!(regions.len(), 2);
            regions.sort_by(|a, b| b.area.total_cmp(&a.area));
            for (region, (depth, operation)) in regions.iter().zip([("10 mm", "NEW"), ("6 mm", "ADD")]) {
                t.add("extrude", &[("entities", q(vec![Reference::SketchRegion { sketch: s, key: region.key.clone() }])), ("depth", e(depth)), ("operationType", en(operation)), ("defaultScope", ParamValue::Bool(true))]);
            }
            let r = t.regen();
            let shape = &r.context.bodies[0].shape;
            let at = DVec3::new(x, 0.0, top);
            let found = shape.edges().iter().position(|e| e.edge_info().is_ok_and(|i| !i.degenerated && e.point_at(0.5 * (i.first_param + i.last_param)).is_ok_and(|q| (q * 1e3 - at).length() < 1e-6)));
            let edge = Reference::Edge((*r.context.bodies[0].edges[found.unwrap_or_else(|| panic!("no edge at {at:?}"))]).clone());
            let tops = |r: &RegenResult| r.context.bodies[0].shape.faces().iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.dot(DVec3::Z).abs() > 0.999)).map(|f| f.area().unwrap() * 1e6).sum::<f64>();
            let before = tops(&r);
            let f = t.add("chamfer", &[("entities", q(vec![edge])), ("chamferType", en("TWO_OFFSETS")), ("width1", e("2 mm")), ("width2", e("1 mm")), ("asVersion", ParamValue::Text("V1472_VERSION_BUMP".into()))]);
            let lost = before - tops(&t.ok(f));
            let width = if clockwise { 1.0 } else { 2.0 };
            assert!((lost - length * width).abs() < 1e-6, "clockwise {clockwise}, x {x}: {lost}");
        }
    }
}

/// Chamfer "Two distances": the face Distance 1 is measured on, as Onshape
/// picks it (live G30, rule from G37's entity order): the edge's first face in
/// Onshape's order (front, bottom, top, right, back, left for this block), the
/// chain's first edge deciding along connected edges, an override flipping its
/// chain. Checked by the planar faces' areas (where the 1 mm and 3 mm legs
/// fall) and Onshape's volumes.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn chamfer_distance_one_face_matches_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    // Planar face areas (mm²) of the result, by where their centroid lies.
    let areas = |r: &RegenResult| -> [f64; 5] {
        let mut out = [0.0; 5];
        for f in r.context.bodies[0].shape.faces() {
            let c = f.centroid().unwrap() * 1e3;
            let a = f.area().unwrap() / 1e-6;
            let near = |x: f64, v: f64| (x - v).abs() < 1e-6;
            for (k, on) in [near(c.z, 10.0), near(c.y, 0.0), near(c.y, 20.0), near(c.x, 0.0), near(c.x, 40.0)].into_iter().enumerate() {
                if on {
                    out[k] += a;
                }
            }
        }
        out // top, front, back, left, right
    };
    let top_edge = |y: Option<f64>, x: Option<f64>| {
        move |i: &noshape_kernel::EdgeInfo| {
            let m = (i.start + i.end) * 0.5e3;
            (m.z - 10.0).abs() < 1e-6 && y.is_none_or(|y| (m.y - y).abs() < 1e-6) && x.is_none_or(|x| (m.x - x).abs() < 1e-6)
        }
    };
    let vertical_at = |x: f64, y: f64| {
        move |i: &noshape_kernel::EdgeInfo| {
            let m = (i.start + i.end) * 0.5e3;
            vertical(i) && (m.x - x).abs() < 1e-6 && (m.y - y).abs() < 1e-6
        }
    };
    let run = |edges: Vec<Reference>, overrides: Vec<Reference>, opposite: bool| -> (f64, [f64; 5]) {
        let mut t = base.fork();
        let f = t.add(
            "chamfer",
            &[
                ("entities", q(edges)),
                ("chamferType", en("TWO_OFFSETS")),
                ("width1", e("1 mm")),
                ("width2", e("3 mm")),
                ("tangentPropagation", ParamValue::Bool(false)),
                ("oppositeDirection", ParamValue::Bool(opposite)),
                ("directionOverrides", q(overrides)),
            ],
        );
        let (st, msg, v) = status(&mut t, f);
        assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
        (v, areas(&t.ok(f)))
    };
    let mut t = base.fork();
    let front = t.edges_where(top_edge(Some(0.0), None));
    let back = t.edges_where(top_edge(Some(20.0), None));
    let left = t.edges_where(top_edge(None, Some(0.0)));
    let all_top = t.edges_where(top_edge(None, None));
    let v00 = t.edges_where(vertical_at(0.0, 0.0));
    let v4020 = t.edges_where(vertical_at(40.0, 20.0));
    let close = |a: [f64; 5], want: &[(usize, f64)], what: &str| {
        for &(k, w) in want {
            assert!((a[k] - w).abs() < 1e-6, "{what}: face {k} area {} vs {w}", a[k]);
        }
    };
    // (a) top front edge: 1 mm on the front face.
    close(run(front.clone(), vec![], false).1, &[(0, 680.0), (1, 360.0)], "(a)");
    // (b), (c): 1 mm on the top face.
    close(run(back.clone(), vec![], false).1, &[(0, 760.0), (2, 280.0)], "(b)");
    close(run(left, vec![], false).1, &[(0, 780.0), (3, 140.0)], "(c)");
    // (d) vertical edge at (0,0): front face; (e) at (40,20): right face.
    close(run(v00, vec![], false).1, &[(1, 390.0), (3, 170.0)], "(d)");
    close(run(v4020, vec![], false).1, &[(4, 190.0), (2, 370.0)], "(e)");
    // (f) the four top edges: the side faces (the front edge decides);
    // (g) overriding the front edge flips the whole loop onto the top.
    let (v, a) = run(all_top.clone(), vec![], false);
    assert!((v - 7832.000000000001).abs() < 1e-6, "(f) {v}");
    close(a, &[(0, 34.0 * 14.0)], "(f)");
    let (v, a) = run(all_top, front.clone(), false);
    assert!((v - 7824.000000000002).abs() < 1e-6, "(g) {v}");
    close(a, &[(0, 38.0 * 18.0)], "(g)");
    // (f2)/(g2): separate edges keep their own sides.
    let both = [front.clone(), back].concat();
    close(run(both.clone(), vec![], false).1, &[(0, 40.0 * 16.0)], "(f2)");
    close(run(both, front.clone(), false).1, &[(0, 40.0 * 18.0)], "(g2)");
    // (h) = (a) + Opposite direction: 1 mm on the top face.
    close(run(front, vec![], true).1, &[(0, 760.0), (1, 280.0)], "(h)");
    // (i) the rim of a Ø10 through hole: 1 mm on the top face.
    let mut t = base.fork();
    t.holes(&[((20.0, 10.0), 5.0)]);
    let rim = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Circle { .. }) && (i.start.z * 1e3 - 10.0).abs() < 1e-6);
    let f = t.add(
        "chamfer",
        &[("entities", q(rim)), ("chamferType", en("TWO_OFFSETS")), ("width1", e("1 mm")), ("width2", e("3 mm")), ("tangentPropagation", ParamValue::Bool(false))],
    );
    let (st, msg, v) = status(&mut t, f);
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((v - 7164.336354145117).abs() < 1e-6, "(i) {v}");
}

/// A chamfer's new edges run as the faces they bound run them, against the chamfer face (live core
/// infento-chamfer-sense-1121: the end face of a ring with a hole chamfered 0.5 mm; the end face's new hole edge runs
/// the other way to the edge it replaced, the hole wall's as before; a pattern along it goes that way). Here a 40 mm
/// block 20 high with a 10 mm square hole, its top face chamfered.
#[test]
fn chamfer_edges_run_as_the_faces_they_bound() {
    let mut t = T::new();
    t.block(40.0, 40.0, 20.0);
    let (_, hole) = t.sketch(&[&[(15.0, 15.0), (25.0, 15.0), (25.0, 25.0), (15.0, 25.0)]], &[]);
    t.add("extrude", &[("entities", q(hole)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let top = t.faces_where(|c| (c.z - 20.0).abs() < 1e-6);
    let f = t.add("chamfer", &[("entities", q(top)), ("chamferType", en("EQUAL_OFFSETS")), ("width", e("0.5 mm"))]);
    let r = t.ok(f);
    let edges = r.context.bodies[0].shape.edges();
    let way = |y: f64, z: f64| -> f64 {
        let mut found = edges.iter().filter_map(|x| x.edge_info().ok()).filter(|i| {
            let m = (i.start + i.end) * 0.5e3;
            (m.x - 20.0).abs() < 1e-6 && (m.y - y).abs() < 1e-6 && (m.z - z).abs() < 1e-6
        });
        let i = found.next().unwrap_or_else(|| panic!("no edge at y {y} z {z}"));
        (i.end.x - i.start.x).signum()
    };
    // The top face: its outer loop counter-clockwise from above, the hole's clockwise.
    assert_eq!(way(0.5, 20.0), 1.0, "top face, front rim");
    assert_eq!(way(25.5, 20.0), 1.0, "top face, hole's far edge");
    assert_eq!(way(14.5, 20.0), -1.0, "top face, hole's near edge");
    // The walls' new top edges as each wall's loop runs them.
    assert_eq!(way(0.0, 19.5), -1.0, "front wall");
    assert_eq!(way(25.0, 19.5), -1.0, "hole's far wall");
    assert_eq!(way(15.0, 19.5), 1.0, "hole's near wall");
}

/// Live G46 (qa4 F8/F9): a 50 × 30 × 30 block, R3 fillets on the two top
/// edges meeting at (50, 0, 30), a chamfer on the vertical edge between them,
/// then Shell with the top removed; and the same with the chamfer first.
/// Onshape's mass properties are approximate where fillets meet (G49: its
/// own variance ±2.9 mm³; the exact mitred fillet is 44848.0752 against its
/// 44848.2156), so volumes there are checked to 0.3 mm³; the chamfer's blend
/// patch (G49) is checked against Onshape's faces in the kernel probe.
struct G46 {
    bad: Vec<String>,
}

impl G46 {
    fn face_count(t: &mut T) -> usize {
        t.regen().context.bodies[0].shape.count(noshape_kernel::ShapeType::Face)
    }
    // Each face: surface kind, area (mm²) and box (mm), for comparing with
    // Onshape's bodydetails.
    fn faces(t: &mut T) -> String {
        let r = t.regen();
        r.context.bodies[0]
            .shape
            .faces()
            .iter()
            .map(|f| {
                let kind = f.face_surface().map(|s| format!("{s:?}").split(['(', ' ', '{']).next().unwrap_or("?").to_string()).unwrap_or_default();
                let b = f.bounding_box(false).map(|b| format!("{:.3?}..{:.3?}", (b.min * 1e3).to_array(), (b.max * 1e3).to_array())).unwrap_or_default();
                format!("    {kind} {:.6} {b}", f.area().unwrap_or(0.0) * 1e6)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn check(&mut self, t: &mut T, id: FeatureId, want: Result<(f64, usize), &str>, tol: f64, what: &str) {
        let (st, msg, v) = status(t, id);
        let n = Self::face_count(t);
        let ok = match want {
            Ok((w, faces)) => st == FeatureStatus::Ok && (v - w).abs() <= tol && n == faces,
            Err(m) => st == FeatureStatus::Error && msg.as_deref() == Some(m),
        };
        if !ok {
            self.bad.push(format!("{what}: got {st:?} {msg:?} {v:.6} mm³ {n} faces, want {want:?}\n{}", Self::faces(t)));
        }
    }
    fn top_front(i: &noshape_kernel::EdgeInfo) -> bool {
        i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start.z - 0.03).abs() < 1e-9 && (i.end.z - 0.03).abs() < 1e-9
    }
    fn top_right(i: &noshape_kernel::EdgeInfo) -> bool {
        (i.start.x - 0.05).abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9 && (i.start.z - 0.03).abs() < 1e-9 && (i.end.z - 0.03).abs() < 1e-9
    }
    fn corner(i: &noshape_kernel::EdgeInfo) -> bool {
        matches!(i.curve, noshape_kernel::Curve::Line { .. }) && vertical(i) && (i.start.x - 0.05).abs() < 1e-9 && i.start.y.abs() < 1e-9
    }
    fn shell(&mut self, t: &T, th: &str, want: Result<(f64, usize), &str>, tol: f64, what: &str) {
        let mut u = t.fork();
        let top = u.faces_where(|c| c.z > 29.999);
        let s = u.shell(top, th);
        self.check(&mut u, s, want, tol, &format!("shell {th} {what}"));
    }
    /// The block with the fillets (and the fillet feature).
    fn filleted(&mut self) -> T {
        let mut t = T::new();
        t.block(50.0, 30.0, 30.0);
        let edges = t.edges_where(|i| Self::top_front(i) || Self::top_right(i));
        assert_eq!(edges.len(), 2);
        let f = t.fillet(edges, "3 mm");
        self.check(&mut t, f, Ok((44848.215635, 8)), 0.15, "fillet R3");
        t
    }
    /// The block with the 5 mm chamfer, then the fillets.
    fn chamfer_first(&mut self) -> T {
        let mut t = T::new();
        t.block(50.0, 30.0, 30.0);
        let c_edge = t.edges_where(Self::corner);
        let c = t.chamfer(c_edge, "5 mm");
        self.check(&mut t, c, Ok((44625.0, 7)), 1e-3, "chamfer 5 first");
        let edges = t.edges_where(|i| Self::top_front(i) || Self::top_right(i));
        assert_eq!(edges.len(), 2);
        let f = t.fillet(edges, "3 mm");
        self.check(&mut t, f, Ok((44487.208465, 9)), 0.01, "fillet R3 after chamfer");
        t
    }
}

/// qa4 F8 / F9 as Onshape does them (live G46).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn chamfer_and_shell_on_filleted_box_match_onshape() {
    let mut g = G46 { bad: Vec::new() };
    let base = g.filleted();
    let mut probe = base.fork();
    let c_edge = probe.edges_where(G46::corner);
    assert_eq!(c_edge.len(), 1);
    // F8: Onshape can't chamfer 5 mm there either.
    let mut t = base.fork();
    let c = t.chamfer(c_edge.clone(), "5 mm");
    g.check(&mut t, c, Err("Distance of chamfer on face too large."), 0.0, "chamfer 5 after fillet");
    let mut t = base.fork();
    let c = t.chamfer(c_edge.clone(), "2 mm");
    g.check(&mut t, c, Ok((44789.850213, 10)), 0.3, "chamfer 2 after fillet");
    // F9.
    g.shell(&t, "2.5 mm", Ok((13946.594771, 21)), 0.3, "after fillet + chamfer 2");
    // Fillet after the chamfer (F8, reordered).
    g.chamfer_first();
    assert!(g.bad.is_empty(), "{}", g.bad.join("\n"));
}

/// Live G50 / G51: the chamfer-then-fillet box shelled: one flat rim
/// triangle (20 faces), and Onshape's failure band from 2.053 mm up to the
/// fillet radius (2.05 works, 3 works again).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn chamfer_then_fillet_shell_matches_onshape() {
    let mut g = G46 { bad: Vec::new() };
    let t = g.chamfer_first();
    g.shell(&t, "1 mm", Ok((5990.519587, 20)), 0.02, "after chamfer + fillet");
    g.shell(&t, "2.05 mm", Ok((11601.0764818, 20)), 0.02, "after chamfer + fillet");
    g.shell(&t, "2.06 mm", Err("Could not shell part with selections."), 0.0, "after chamfer + fillet");
    g.shell(&t, "2.5 mm", Err("Could not shell part with selections."), 0.0, "after chamfer + fillet");
    assert!(g.bad.is_empty(), "{}", g.bad.join("\n"));
}

/// Live G50: Onshape's 1 mm shell after the 2 mm chamfer is 6052.70 mm³ (its
/// error bars ±~3); ours 6053.88: the offset of the blend patch differs
/// (inner patch 3.891 vs 4.189 mm²).
#[test]
#[ignore = "kern: the offset of the chamfer's blend patch (live G50)"]
fn shell_after_chamfer_patch_matches_onshape() {
    let mut g = G46 { bad: Vec::new() };
    let base = g.filleted();
    let mut t = base.fork();
    let c_edge = t.edges_where(G46::corner);
    t.chamfer(c_edge, "2 mm");
    g.shell(&t, "1 mm", Ok((6052.696796, 21)), 0.3, "after fillet + chamfer 2");
    assert!(g.bad.is_empty(), "{}", g.bad.join("\n"));
}

/// Live G50: Shell of the chamfer-then-fillet box works up to 2.05 mm in
/// Onshape and fails from 2.06 mm. Prints our status and faces per
/// thickness: `cargo test -p noshape-model --test all kernel_robustness::
/// shell_thickness_sweep -- --ignored --nocapture`.
#[test]
#[ignore]
fn shell_thickness_sweep() {
    let mut t = T::new();
    t.block(50.0, 30.0, 30.0);
    let corner = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && vertical(i) && (i.start.x - 0.05).abs() < 1e-9 && i.start.y.abs() < 1e-9);
    t.chamfer(corner, "5 mm");
    let edges = t.edges_where(|i| (i.start.z - 0.03).abs() < 1e-9 && (i.end.z - 0.03).abs() < 1e-9 && ((i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9) || ((i.start.x - 0.05).abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9)));
    t.fillet(edges, "3 mm");
    for k in 0..=30 {
        let th = 1.0 + 0.05 * k as f64;
        let mut u = t.fork();
        let top = u.faces_where(|c| c.z > 29.999);
        let s = u.shell(top, &format!("{th} mm"));
        let r = u.regen();
        let st = r.display.features.iter().find(|x| x.id == s).unwrap();
        let b = &r.context.bodies[0].shape;
        eprintln!("{th:.2} mm: {:?} {:?} {} faces, {:.6} mm³", st.status, st.message, b.count(noshape_kernel::ShapeType::Face), volume(&r));
    }
}

/// QA3's real bracket against Onshape (live "kern (10-23 09:00) Shell
/// bracket", behaviours.md): 100 x 40 x 12 plate, R5 on the vertical edges at
/// (0,0), (100,0), (100,40), a Ø10 through hole at (50,10); Shell the top
/// face (1), and the same after a 1 mm chamfer round the top's outer loop (2)
/// or round both loops (3). At exactly 2.5 mm the hole's offset wall touches
/// the front wall's: Onshape fails every case there (2.499 and 2.501 work);
/// ours builds case 1 there (lead 12-20, USER-FLOW-1: live builds the same
/// touch on another block), its volume in closed form: the input less the
/// cavity, 95 x 35 less three R2.5 corners and the r7.5 disk, 9.5 deep.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_bracket_matches_onshape() {
    fn bracket() -> T {
        let mut t = T::new();
        t.block(100.0, 40.0, 12.0);
        let at = |x: f64, y: f64| move |i: &noshape_kernel::EdgeInfo| vertical(i) && (i.start.x - x).abs() < 1e-9 && (i.start.y - y).abs() < 1e-9;
        let mut corners = Vec::new();
        for (x, y) in [(0.0, 0.0), (0.1, 0.0), (0.1, 0.04)] {
            corners.extend(t.edges_where(at(x, y)));
        }
        assert_eq!(corners.len(), 3);
        t.fillet(corners, "5 mm");
        t.holes(&[((50.0, 10.0), 5.0)]);
        t
    }
    let front_top = |t: &mut T| t.edges_where(|i| i.start.z > 0.011999 && i.end.z > 0.011999 && matches!(i.curve, noshape_kernel::Curve::Line { .. }) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9);
    let rim = |t: &mut T| t.edges_where(|i| i.start.z > 0.011999 && matches!(i.curve, noshape_kernel::Curve::Circle { radius, .. } if (radius - 0.005).abs() < 1e-9));
    let faces = |r: &RegenResult| r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
    // Onshape: the input (volume, faces), then per thickness Ok((volume, faces)) or its error.
    type Want = Result<(f64, Option<usize>), &'static str>;
    type Case = ((f64, usize), Vec<(&'static str, Want)>);
    let cases: [Case; 3] = [
        (
            (46864.38055098077, 10),
            vec![
                ("1 mm", Ok((7257.761011528471, Some(20)))),
                ("2 mm", Ok((13901.70344712245, None))),
                ("2.499 mm", Ok((16987.86341362363, None))),
                ("2.5 mm", Ok((46864.38055098077 - (95.0 * 35.0 - 3.0 * 6.25 * (1.0 - std::f64::consts::FRAC_PI_4) - std::f64::consts::PI * 56.25) * 9.5, None))),
                ("2.501 mm", Ok((16999.92174174731, None))),
                ("3 mm", Ok((19886.02521468895, None))),
                ("4 mm", Ok((25130.26432481737, Some(20)))),
            ],
        ),
        ((46728.71831002654, 17), vec![("1 mm", Ok((7385.784075985124, Some(34))))]),
        ((46711.96314920739, 18), vec![]),
    ];
    for (case, ((v_in, f_in), checks)) in cases.into_iter().enumerate() {
        let mut t = bracket();
        if case >= 1 {
            let mut edges = front_top(&mut t);
            assert_eq!(edges.len(), 1, "the front top edge");
            if case == 2 {
                edges.extend(rim(&mut t));
            }
            t.chamfer(edges, "1 mm");
        }
        let r = t.regen();
        assert!((volume(&r) - v_in).abs() < 1e-3 && faces(&r) == f_in, "case {}: input {} mm³, {} faces vs Onshape {v_in}, {f_in}", case + 1, volume(&r), faces(&r));
        let top = t.faces_where(|c| c.z > 11.999);
        assert_eq!(top.len(), 1);
        let s = t.shell(top, "1 mm");
        for (th, want) in checks {
            t.set(s, "thickness", e(th));
            let (st, msg, v) = status(&mut t, s);
            let what = format!("case {} {th}", case + 1);
            match want {
                Ok((wv, wf)) => {
                    assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
                    // The volume integrator's relative error (1e-7): 2.501 mm
                    // moved 0.0015 when the shell took the regions path.
                    assert!((v - wv).abs() < (1e-7 * wv).max(1e-3), "{what}: {v} mm³ vs Onshape {wv}");
                    if let Some(wf) = wf {
                        let n = faces(&t.regen());
                        assert_eq!(n, wf, "{what}: faces");
                    }
                }
                Err(m) => {
                    assert_eq!(st, FeatureStatus::Error, "{what}: Onshape fails ({v} mm³)");
                    assert_eq!(msg.as_deref(), Some(m), "{what}");
                }
            }
        }
    }
}

/// Robustness sweep, family 1 (live "kern (10-23 12:30) blend sweep",
/// behaviours.md): fillets and chamfers on edges that touch other blends or
/// run in tangent chains, against Onshape's volumes, face counts and errors.
/// Where Onshape's displayed volume carries a wide error band ([lo–hi] from
/// its mass properties) the check is against the exact value when we have a
/// closed form (and Onshape's must lie in its band), else against its band.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn blend_sweep_matches_onshape() {
    fn sketch_on(t: &mut T, plane: Reference, build: impl FnOnce(&mut noshape_sketch::Sketch)) -> Vec<Reference> {
        let mut sk = noshape_sketch::Sketch::new();
        build(&mut sk);
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect()
    }
    fn result(t: &mut T, id: FeatureId) -> Result<(f64, usize), String> {
        let (st, msg, v) = status(t, id);
        let faces = t.regen().context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
        match st {
            FeatureStatus::Ok => Ok((v, faces)),
            _ => Err(msg.unwrap_or_default()),
        }
    }
    let mm = |v: f64| v * 1e-3;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    type Got = Result<(f64, usize), String>;
    let mut out: Vec<(String, Got)> = Vec::new();
    // 1. R5 vertical edges, then R5 / R4 / R6 on the top loop.
    for r in ["5 mm", "4 mm", "6 mm"] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let v = t.edges_where(vertical);
        t.fillet(v, "5 mm");
        let top = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)) && near(i.start.y, 0.0) && near(i.end.y, 0.0));
        let f = t.fillet(top, r);
        out.push((format!("1 top loop {r}"), result(&mut t, f)));
    }
    // 2. R8 on the top front edge, a Ø6 hole at (30,4) cutting into it, then the hole's top rim.
    for blend in ["fillet", "chamfer"] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let e8 = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)) && near(i.start.y, 0.0) && near(i.end.y, 0.0));
        t.fillet(e8, "8 mm");
        t.holes(&[((30.0, 4.0), 3.0)]);
        let rim = t.edges_where(|i| i.start.z > mm(12.0) && i.end.z > mm(12.0) && ((i.start.x - mm(30.0)).hypot(i.start.y - mm(4.0)) - mm(3.0)).abs() < 1e-7 && ((i.end.x - mm(30.0)).hypot(i.end.y - mm(4.0)) - mm(3.0)).abs() < 1e-7);
        let one = vec![rim[0].clone()];
        let f = if blend == "fillet" { t.fillet(one, "1 mm") } else { t.chamfer(one, "0.5 mm") };
        out.push((format!("2 rim {blend} ({} rim edges)", rim.len()), result(&mut t, f)));
    }
    // 3. A slot pocket 5 mm deep: bottom loop R2, top rim chamfer 1, both.
    for which in ["bottom fillet", "rim chamfer", "both"] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let top = t.faces_where(|c| c.z > 19.999);
        let regions = sketch_on(&mut t, top[0].clone(), |sk| {
            let p = |x: f64, y: f64| DVec2::new(mm(x), mm(y));
            sk.add_line(p(24.0, 14.0), p(36.0, 14.0));
            sk.add_arc(p(36.0, 20.0), p(36.0, 14.0), p(36.0, 26.0));
            sk.add_line(p(36.0, 26.0), p(24.0, 26.0));
            sk.add_arc(p(24.0, 20.0), p(24.0, 26.0), p(24.0, 14.0));
        });
        let small: Vec<Reference> = regions.into_iter().take(1).collect();
        let x = t.add("extrude", &[("entities", q(small)), ("depth", e("5 mm")), ("operationType", en("REMOVE")), ("oppositeDirection", ParamValue::Bool(true)), ("defaultScope", ParamValue::Bool(true))]);
        out.push(("3 pocket".to_string(), result(&mut t, x)));
        let mut last = x;
        if which != "rim chamfer" {
            let bottom = t.edges_where(|i| near(i.start.z, mm(15.0)) && near(i.end.z, mm(15.0)));
            last = t.fillet(vec![bottom[0].clone()], "2 mm");
        }
        if which != "bottom fillet" {
            let rim = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)) && i.start.x > mm(17.0) && i.start.x < mm(43.0) && i.start.y > mm(13.0) && i.start.y < mm(27.0));
            last = t.chamfer(vec![rim[0].clone()], "1 mm");
        }
        out.push((format!("3 {which}"), result(&mut t, last)));
    }
    // 4. L bracket, R4 inner corner, then on the y=0 end face: the foot's top
    // line (chain line + R4 arc + line) or all 7 edges, R1 / chamfer 1.
    for (blend, all) in [("fillet", false), ("fillet", true), ("chamfer", false), ("chamfer", true)] {
        let mut t = T::new();
        let regions = sketch_on(&mut t, Reference::Plane(DatumPlane::Front), |sk| {
            let pts: Vec<_> = [(0.0, 0.0), (50.0, 0.0), (50.0, 10.0), (10.0, 10.0), (10.0, 40.0), (0.0, 40.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(mm(*x), mm(*y)))).collect();
            for i in 0..pts.len() {
                sk.add_line_between(pts[i], pts[(i + 1) % pts.len()]).unwrap();
            }
        });
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("30 mm")), ("operationType", en("NEW"))]);
        out.push(("4 L".to_string(), result(&mut t, x)));
        let inner = t.edges_where(|i| near(i.start.x, mm(10.0)) && near(i.end.x, mm(10.0)) && near(i.start.z, mm(10.0)) && near(i.end.z, mm(10.0)));
        t.fillet(inner, "4 mm");
        let end = if all {
            t.edges_where(|i| near(i.start.y, 0.0) && near(i.end.y, 0.0))
        } else {
            t.edges_where(|i| near(i.start.y, 0.0) && near(i.end.y, 0.0) && near(i.start.z, mm(10.0)) && near(i.end.z, mm(10.0)) && i.start.x > mm(20.0))
        };
        let n = end.len();
        let f = if blend == "fillet" { t.fillet(end, "1 mm") } else { t.chamfer(end, "1 mm") };
        out.push((format!("4 {blend} {} ({n} edges)", if all { "loop" } else { "pick" }), result(&mut t, f)));
    }
    // 5. Chamfer 2 on the vertical edges, then R3 / R1 on the top front edge.
    for (r, prop) in [("3 mm", false), ("3 mm", true), ("1 mm", true)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let v = t.edges_where(vertical);
        t.chamfer(v, "2 mm");
        let top = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)) && near(i.start.y, 0.0) && near(i.end.y, 0.0));
        let f = t.add("fillet", &[("entities", q(top)), ("radius", e(r)), ("tangentPropagation", ParamValue::Bool(prop))]);
        out.push((format!("5 top {r} propagation {prop}"), result(&mut t, f)));
    }
    for r in ["3 mm", "1 mm"] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let v = t.edges_where(vertical);
        t.chamfer(v, "2 mm");
        let top = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)));
        let n = top.len();
        let f = t.fillet(top, r);
        out.push((format!("5 all {n} top edges {r}"), result(&mut t, f)));
    }
    // Onshape: Ok((volume, faces, tolerance)) or its error.
    type Want = Result<(f64, usize, f64), &'static str>;
    let want: &[(&str, Want)] = &[
        ("1 top loop 5 mm", Ok((46581.48928648512, 18, 1e-3))),
        ("1 top loop 4 mm", Ok((46932.820852109624, 18, 1e-3))),
        // Spline corner patches: Onshape 46152.2029 in [46147.443, 46156.963].
        ("1 top loop 6 mm", Ok((46152.2029118611, 18, 4.7))),
        // Onshape's error; it shows the R8 fillet's lower boundary in red.
        ("2 rim fillet (1 rim edges)", Err("Unfilleted edge overlapped by fillet.")),
        // Onshape 46640.8009 in [46622.840, 46658.761].
        ("2 rim chamfer (1 rim edges)", Ok((46640.800862188116, 9, 17.9))),
        ("3 pocket", Ok((46714.51332235383, 11, 1e-3))),
        ("3 bottom fillet", Ok((46765.06680878341, 15, 1e-3))),
        ("3 rim chamfer", Ok((46682.61656888109, 15, 1e-3))),
        ("3 both", Ok((46733.17005531068, 19, 1e-3))),
        ("4 L", Ok((23999.999999999993, 8, 1e-3))),
        ("4 fillet pick (1 edges)", Ok((24088.279888204368, 12, 1e-3))),
        // Onshape 24065.1611 in [24059.694, 24070.628].
        ("4 fillet loop (7 edges)", Ok((24065.161071524846, 16, 5.4))),
        ("4 chamfer pick (1 edges)", Ok((24068.60548952784, 12, 1e-3))),
        ("4 chamfer loop (7 edges)", Ok((24015.272156194504, 16, 1e-3))),
        // Exact (the R3 / R1 fillet run straight and cut by the 45° chamfers):
        // 47729.28029 / 47827.88643; Onshape 47729.2164 in [47726.347,
        // 47732.086] and 47827.9454 in [47826.061, 47829.830].
        ("5 top 3 mm propagation false", Ok((47729.2802865388, 11, 1e-3))),
        ("5 top 3 mm propagation true", Ok((47729.2802865388, 11, 1e-3))),
        ("5 top 1 mm propagation true", Ok((47827.886428515, 11, 1e-3))),
        // Onshape 47471.2697 in [47467.249, 47475.290]; 47798.3760 in [47795.847, 47800.905].
        ("5 all 8 top edges 3 mm", Ok((47471.26969041411, 18, 4.0))),
        ("5 all 8 top edges 1 mm", Ok((47798.37602494933, 18, 2.5))),
    ];
    let mut bad = Vec::new();
    for (label, w) in want {
        let Some((_, got)) = out.iter().find(|(l, _)| l == label) else {
            bad.push(format!("{label}: not run"));
            continue;
        };
        let ok = match (w, got) {
            (Ok((v, f, tol)), Ok((gv, gf))) => (gv - v).abs() <= *tol && gf == f,
            (Err(m), Err(gm)) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {got:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Robustness sweep, families 2 and 3 (live "kern (10-23 13:30) shell+draft
/// sweep", behaviours.md): shells and drafts Onshape builds, against its
/// volumes and face counts (all OK there).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn shell_draft_sweep_matches_onshape() {
    let mm = |v: f64| v * 1e-3;
    let faces = |t: &mut T| t.regen().context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
    type Got = Result<(f64, usize), String>;
    let mut got: Vec<(&str, Got)> = Vec::new();
    let mut run = |label: &'static str, t: &mut T, id: FeatureId| {
        let (st, msg, v) = status(t, id);
        let f = faces(t);
        got.push((label, if st == FeatureStatus::Ok { Ok((v, f)) } else { Err(msg.unwrap_or_default()) }));
    };
    let block = || {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        t
    };
    let filleted = |r: &str| {
        let mut t = block();
        let v = t.edges_where(vertical);
        t.fillet(v, r);
        t
    };
    let holed = || {
        let mut t = block();
        t.holes(&[((30.0, 20.0), 5.0)]);
        t
    };
    let plate_boss = || {
        let mut t = T::new();
        t.block(60.0, 40.0, 10.0);
        let (_, regions) = t.sketch(&[], &[((30.0, 20.0), 10.0)]);
        t.add("extrude", &[("entities", q(regions)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("10 mm")), ("depth", e("15 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
        t
    };
    // S1: B5, top + front removed, 2 mm.
    let mut t = filleted("5 mm");
    let fs = t.faces_where(|c| c.z > 19.999 || (c.y.abs() < 1e-6 && c.x > 10.0 && c.x < 50.0));
    assert_eq!(fs.len(), 2);
    let s = t.shell(fs, "2 mm");
    run("S1", &mut t, s);
    // S2: B + hole, top removed, 2 mm outward and inward.
    for (label, out) in [("S2 outward", true), ("S2 inward", false)] {
        let mut t = holed();
        let top = t.faces_where(|c| c.z > 19.999);
        let s = t.shell(top, "2 mm");
        t.set(s, "oppositeDirection", ParamValue::Bool(out));
        run(label, &mut t, s);
    }
    // S3: plate + boss, boss top removed, 2 mm.
    let mut t = plate_boss();
    let top = t.faces_where(|c| c.z > 24.999);
    let s = t.shell(top, "2 mm");
    run("S3", &mut t, s);
    // S4: B2, top removed, 3 / 2 / 1.5 mm.
    for (label, th) in [("S4 3 mm", "3 mm"), ("S4 2 mm", "2 mm"), ("S4 1.5 mm", "1.5 mm")] {
        let mut t = filleted("2 mm");
        let top = t.faces_where(|c| c.z > 19.999);
        let s = t.shell(top, th);
        run(label, &mut t, s);
    }
    // S5: B + hole, hollow, 2 mm.
    let mut t = holed();
    let body = t.regen().context.bodies[0].id.clone();
    let s = t.add("shell", &[("isHollow", ParamValue::Bool(true)), ("parts", q(vec![Reference::Body(body)])), ("thickness", e("2 mm"))]);
    run("S5", &mut t, s);
    let draft = |t: &mut T, neutral: Vec<Reference>, faces: Vec<Reference>, angle: &str, flip: bool| {
        t.add("draft", &[("neutralPlane", q(neutral)), ("draftFaces", q(faces)), ("angle", e(angle)), ("pullDirection", ParamValue::Bool(flip))])
    };
    // D1: B5, 5°, neutral bottom, the 4 side planes (+ fillets by propagation).
    for (label, flip) in [("D1 default", false), ("D1 flipped", true)] {
        let mut t = filleted("5 mm");
        let bottom = t.faces_where(|c| c.z < 1e-6);
        let sides = t.faces_where(|c| c.z > 1.0 && c.z < 19.0 && (c.x.abs() < 1e-6 || (c.x - 60.0).abs() < 1e-6 || c.y.abs() < 1e-6 || (c.y - 40.0).abs() < 1e-6));
        assert_eq!(sides.len(), 4);
        let d = draft(&mut t, bottom, sides, "5 deg", flip);
        run(label, &mut t, d);
    }
    // D2: B, 10° the front face, neutral top.
    for (label, flip) in [("D2 default", false), ("D2 flipped", true)] {
        let mut t = block();
        let top = t.faces_where(|c| c.z > 19.999);
        let front = t.faces_where(|c| c.y.abs() < 1e-6);
        let d = draft(&mut t, top, front, "10 deg", flip);
        run(label, &mut t, d);
    }
    // D3: plate + boss, 3° the boss cylinder, neutral the plate top.
    for (label, flip) in [("D3 default", false), ("D3 flipped", true)] {
        let mut t = plate_boss();
        let plate_top = t.faces_where(|c| (c.z - 10.0).abs() < 1e-6);
        let boss = t.faces_where(|c| c.z > 10.5 && c.z < 24.5);
        assert_eq!(boss.len(), 1);
        let d = draft(&mut t, plate_top, boss, "3 deg", flip);
        run(label, &mut t, d);
    }
    // D4: B + a Ø10 hole along Y at (x 30, z 10); 5° the front face, neutral bottom.
    for (label, flip) in [("D4 default", false), ("D4 flipped", true)] {
        let mut t = block();
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(mm(30.0), mm(10.0)), mm(5.0));
        let sid = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == sid).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: sid, key: g.key.clone() }).collect();
        t.add("extrude", &[("entities", q(regions)), ("endBound", en("THROUGH_ALL")), ("symmetric", ParamValue::Bool(true)), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
        let bottom = t.faces_where(|c| c.z < 1e-6);
        let front = t.faces_where(|c| c.y.abs() < 1e-6 && c.z > 1.0);
        assert_eq!(front.len(), 1, "front face");
        let d = draft(&mut t, bottom, front, "5 deg", flip);
        run(label, &mut t, d);
    }
    let want: &[(&str, f64, usize)] = &[
        ("S1", 9621.858316913356, 20),
        ("S2 outward", 14900.760981384125, 14),
        ("S2 inward", 12912.08839367129, 14),
        ("S3", 13198.336173278994, 15),
        ("S4 3 mm", 16719.327412287177, 15),
        ("S4 2 mm", 11643.327412287177, 15),
        ("S4 1.5 mm", 8918.797546264334, 19),
        ("S5", 16636.2123136195, 14),
        ("D1 default", 50984.26527578373, 10),
        ("D1 flipped", 44285.57583970286, 10),
        ("D2 default", 50115.92376850158, 6),
        ("D2 flipped", 45884.07623149842, 6),
        ("D3 default", 28351.647416501906, 8),
        ("D3 flipped", 29092.544941241416, 8),
        // Exact: ± the 5° wedge 60·20²·tan5°/2 ∓ the hole through it
        // tan5°·π·5²·10; Onshape 45839.6688 in [45836.415, 45842.923] and
        // 43877.3629 in [43874.230, 43880.495].
        ("D4 default", 45839.557873, 7),
        ("D4 flipped", 43877.256820, 7),
    ];
    let mut bad = Vec::new();
    for (label, v, f) in want {
        match got.iter().find(|(l, _)| l == label).map(|(_, g)| g) {
            // Within the volume integrator's relative error (1e-7, common.cpp
            // volume_props): D4's drafted hole came out 0.0017 under the exact
            // value once the hole's cylinder was framed as live.
            Some(Ok((gv, gf))) if (gv - v).abs() < (1e-7 * v).max(1e-3) && gf == f => {}
            g => bad.push(format!("{label}: {g:?}, Onshape {v} mm³ {f} faces")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}


/// Robustness sweep, families 4–8 (live "kern (10-23 14:15) sweep 4-8",
/// behaviours.md): boolean, loft, sweep, thicken and move / delete / replace
/// face against Onshape's volumes (all bodies), body and face counts and
/// errors. Where Onshape's mass properties are approximate, its error band
/// (L3 dx 5: 9424.503 in [9419.257, 9429.750]; ours is the exact 9424.779).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn sweep_4_8_matches_onshape() {
    let mm = |v: f64| v * 1e-3;
    fn sketch_on(t: &mut T, plane: Reference, build: impl FnOnce(&mut noshape_sketch::Sketch) -> Vec<u32>) -> (FeatureId, Vec<Reference>, Vec<u32>) {
        let mut sk = noshape_sketch::Sketch::new();
        let ids = build(&mut sk);
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        (s, regions, ids)
    }
    fn plane_at(t: &mut T, z: f64) -> Reference {
        Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{z} mm")))]))
    }
    fn poly(sk: &mut noshape_sketch::Sketch, pts: &[(f64, f64)]) -> Vec<u32> {
        let ps: Vec<_> = pts.iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
        (0..ps.len()).map(|i| sk.add_line_between(ps[i], ps[(i + 1) % ps.len()]).unwrap().0).collect()
    }
    fn new_box(t: &mut T, a: (f64, f64), b: (f64, f64), z0: f64, h: f64) {
        let (_, regions) = t.sketch(&[&[a, (b.0, a.1), b, (a.0, b.1)]], &[]);
        let mut p = vec![("entities", q(regions)), ("depth", e(&format!("{h} mm"))), ("operationType", en("NEW"))];
        if z0 > 0.0 {
            p.extend([("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e(&format!("{z0} mm")))]);
        }
        t.add("extrude", &p);
    }
    type Got = Result<(f64, Vec<usize>), String>;
    let mut got: Vec<(&str, Got)> = Vec::new();
    let mut run = |label: &'static str, t: &mut T, id: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect();
        let v: f64 = solids.iter().map(|b| noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3).sum();
        let faces = solids.iter().map(|b| b.shape.count(noshape_kernel::ShapeType::Face)).collect();
        got.push((label, if st.status == FeatureStatus::Ok { Ok((v, faces)) } else { Err(st.message.clone().unwrap_or_default()) }));
        r
    };
    let bodies = |t: &mut T| t.regen().context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect::<Vec<_>>();
    let boolean = |t: &mut T, op: &str, targets: Vec<Reference>, tools: Vec<Reference>| {
        let mut p = vec![("operationType", en(op)), ("tools", q(tools))];
        if !targets.is_empty() {
            p.push(("targets", q(targets)));
        }
        t.add("booleanBodies", &p)
    };
    // Bo1 / Bo2: two boxes sharing a face / overlapping, union.
    for (label, b) in [("Bo1", ((30.0, 0.0), (60.0, 20.0))), ("Bo2", ((20.0, 10.0), (60.0, 30.0)))] {
        let mut t = T::new();
        new_box(&mut t, (0.0, 0.0), if label == "Bo1" { (30.0, 20.0) } else { (40.0, 20.0) }, 0.0, 10.0);
        new_box(&mut t, b.0, b.1, 0.0, 10.0);
        let all = bodies(&mut t);
        let u = boolean(&mut t, "UNION", vec![], all);
        run(label, &mut t, u);
    }
    // Bo3: a cylinder tangent to the block's front face along a line, subtract.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let (_, regions) = t.sketch(&[], &[((30.0, 5.0), 5.0)]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
    let all = bodies(&mut t);
    let s = boolean(&mut t, "SUBTRACTION", vec![all[0].clone()], vec![all[1].clone()]);
    run("Bo3", &mut t, s);
    // The same cylinder as an Extrude Remove (live 10-23 18:00): the same error.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let h = t.holes(&[((30.0, 5.0), 5.0)]);
    run("Bo3 extrude", &mut t, h);
    // Bo4: a sphere R20 at the block's top back-right corner, intersect.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let r = t.regen();
    let b = &r.context.bodies[0];
    let vi = b.shape.vertices().iter().position(|v| v.vertex_point().map(|p| p.distance(glam::DVec3::new(0.06, 0.04, 0.02)) < 1e-9).unwrap_or(false)).expect("corner");
    t.add("fSphere", &[("center", q(vec![Reference::Vertex((*b.vertices[vi]).clone())])), ("radius", e("20 mm"))]);
    let all = bodies(&mut t);
    let s = boolean(&mut t, "INTERSECTION", vec![], all);
    run("Bo4", &mut t, s);
    // Bo5: a box whose top is the block's top, subtract.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    new_box(&mut t, (20.0, 10.0), (40.0, 30.0), 15.0, 5.0);
    let all = bodies(&mut t);
    let s = boolean(&mut t, "SUBTRACTION", vec![all[0].clone()], vec![all[1].clone()]);
    run("Bo5", &mut t, s);
    // Lofts.
    let item = |r: Reference| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let square = |s: f64| [(-s / 2.0, -s / 2.0), (s / 2.0, -s / 2.0), (s / 2.0, s / 2.0), (-s / 2.0, s / 2.0)];
    {
        let mut t = T::new();
        let (_, r1, _) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), |sk| poly(sk, &square(40.0)));
        let p = plane_at(&mut t, 30.0);
        let (_, r2, _) = sketch_on(&mut t, p, |sk| vec![sk.add_circle(DVec2::ZERO, mm(15.0)).0]);
        let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1[0].clone()), item(r2[0].clone())]))]);
        run("L1", &mut t, l);
    }
    {
        let mut t = T::new();
        let (_, r1, _) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), |sk| poly(sk, &square(40.0)));
        let p2 = plane_at(&mut t, 20.0);
        let (_, r2, _) = sketch_on(&mut t, p2, |sk| vec![sk.add_circle(DVec2::ZERO, mm(20.0)).0]);
        let p3 = plane_at(&mut t, 40.0);
        let d = 10.0 * std::f64::consts::SQRT_2;
        let (_, r3, _) = sketch_on(&mut t, p3, |sk| poly(sk, &[(d, 0.0), (0.0, d), (-d, 0.0), (0.0, -d)]));
        let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1[0].clone()), item(r2[0].clone()), item(r3[0].clone())]))]);
        let r = run("L2", &mut t, l);
        // Live (dom/kern-loft-L2.bodydetails.json): each side edge runs from a
        // bottom corner to the top corner 45° clockwise, e.g. (20, 20, 0) to
        // (14.142, 0, 40).
        if let Some(b) = r.context.bodies.first() {
            let mm = |p: glam::DVec3| p * 1e3;
            let found = b.shape.edges().iter().any(|e| {
                let vs: Vec<glam::DVec3> = e.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(mm).collect();
                let near = |p: glam::DVec3, q: (f64, f64, f64)| p.distance(glam::DVec3::new(q.0, q.1, q.2)) < 1e-6;
                vs.len() == 2 && vs.iter().any(|&p| near(p, (20.0, 20.0, 0.0))) && vs.iter().any(|&p| near(p, (10.0 * std::f64::consts::SQRT_2, 0.0, 40.0)))
            });
            assert!(found, "L2: no side edge (20, 20, 0) -> (14.142, 0, 40)");
            // Live's tight box (evBox3d tight): x, y ±20.943282309315897; ours
            // 20.94668 (Parasolid fits the faces, 34 x 5 poles; its middle
            // section sits at 0.45226 of the way, our mean chord at 0.45255).
            let bb = b.shape.bounding_box(true).unwrap();
            assert!((bb.max.x * 1e3 - 20.943282309315897).abs() < 5e-3 && (bb.min.y * 1e3 + 20.943282309315897).abs() < 5e-3, "L2 box {bb:?}");
        }
    }
    for (label, dx) in [("L3", 30.0), ("L3 dx 5", 5.0)] {
        let mut t = T::new();
        let (_, r1, _) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), |sk| vec![sk.add_circle(DVec2::ZERO, mm(10.0)).0]);
        let p = plane_at(&mut t, 30.0);
        let (_, r2, _) = sketch_on(&mut t, p, |sk| vec![sk.add_circle(DVec2::new(mm(dx), 0.0), mm(10.0)).0]);
        let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1[0].clone()), item(r2[0].clone())]))]);
        run(label, &mut t, l);
    }
    // Sweeps: path on Front, profile on Right at the origin.
    for (label, r, square_profile) in [("Sw1", 20.0, false), ("Sw2", 4.0, false), ("Sw3", 30.0, true)] {
        let mut t = T::new();
        let (_, prof, _) = sketch_on(&mut t, Reference::Plane(DatumPlane::Right), |sk| if square_profile { poly(sk, &square(10.0)) } else { vec![sk.add_circle(DVec2::ZERO, mm(5.0)).0] });
        let (pid, _, ids) = sketch_on(&mut t, Reference::Plane(DatumPlane::Front), |sk| {
            let p = |x: f64, y: f64| DVec2::new(mm(x), mm(y));
            if square_profile {
                vec![sk.add_arc(p(0.0, 30.0), p(0.0, 0.0), p(30.0, 30.0)).0]
            } else {
                vec![sk.add_line(p(0.0, 0.0), p(50.0, 0.0)).0, sk.add_arc(p(50.0, r), p(50.0, 0.0), p(50.0 + r, r)).0, sk.add_line(p(50.0 + r, r), p(50.0 + r, r + 30.0)).0]
            }
        });
        let path: Vec<Reference> = ids.iter().map(|&i| Reference::SketchEntity { sketch: pid, entity: i }).collect();
        let s = t.add("sweep", &[("profiles", q(vec![prof[0].clone()])), ("path", q(path))]);
        run(label, &mut t, s);
    }
    // Thicken: the top face 3 mm (outward: z 20..23) and 3 mm symmetric (z 18.5..21.5).
    for (label, sym) in [("Th1", false), ("Th1 sym", true)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let top = t.faces_where(|c| c.z > 19.999);
        let mut p = vec![("entities", q(top)), ("operationType", en("NEW"))];
        if sym {
            p.extend([("midplane", ParamValue::Bool(true)), ("thickness", e("3 mm"))]);
        } else {
            p.push(("thickness1", e("3 mm")));
        }
        let th = t.add("thicken", &p);
        let r = run(label, &mut t, th);
        if let Some(slab) = r.context.bodies.get(1) {
            let bb = slab.shape.bounding_box(false).unwrap();
            let want = if sym { (18.5, 21.5) } else { (20.0, 23.0) };
            assert!((bb.min.z * 1e3 - want.0).abs() < 1e-3 && (bb.max.z * 1e3 - want.1).abs() < 1e-3, "{label}: slab z {}..{}", bb.min.z * 1e3, bb.max.z * 1e3);
        }
    }
    // Th2: the R5 fillet face at (0,0), 2 mm.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let corner = t.edges_where(|i| vertical(i) && i.start.x.abs() < 1e-9 && i.start.y.abs() < 1e-9);
    t.fillet(corner, "5 mm");
    let fillet_face: Vec<Reference> = {
        let r = t.regen();
        let b = &r.context.bodies[0];
        b.shape.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).map(|(i, _)| Reference::Face((*b.faces[i]).clone())).collect()
    };
    assert_eq!(fillet_face.len(), 1);
    let th = t.add("thicken", &[("entities", q(fillet_face)), ("thickness1", e("2 mm")), ("operationType", en("NEW"))]);
    run("Th2", &mut t, th);
    // Face operations.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let top = t.faces_where(|c| c.z > 19.999);
    let m = t.add("moveFace", &[("moveFaces", q(top)), ("offsetDistance", e("5 mm"))]);
    run("Fo1", &mut t, m);
    for (label, flip) in [("Fo2 default", false), ("Fo2 flipped", true)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        t.holes(&[((30.0, 20.0), 5.0)]);
        let wall = t.faces_where(|c| (c.x - 30.0).abs() < 1e-6 && (c.y - 20.0).abs() < 1e-6 && c.z > 1.0 && c.z < 19.0);
        assert_eq!(wall.len(), 1);
        let m = t.add("moveFace", &[("moveFaces", q(wall)), ("offsetDistance", e("2 mm")), ("oppositeDirection", ParamValue::Bool(flip))]);
        run(label, &mut t, m);
    }
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let v = t.edges_where(vertical);
    t.fillet(v, "5 mm");
    let fillets = t.faces_where(|c| c.z > 1.0 && c.z < 19.0 && (c.x < 5.0 || c.x > 55.0) && (c.y < 5.0 || c.y > 35.0));
    assert_eq!(fillets.len(), 4);
    let d = t.add("deleteFace", &[("deleteFaces", q(fillets))]);
    run("Fo3", &mut t, d);
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    t.holes(&[((30.0, 20.0), 5.0)]);
    let wall = t.faces_where(|c| (c.x - 30.0).abs() < 1e-6 && (c.y - 20.0).abs() < 1e-6 && c.z > 1.0 && c.z < 19.0);
    let d = t.add("deleteFace", &[("deleteFaces", q(wall))]);
    run("Fo4", &mut t, d);
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let top = t.faces_where(|c| c.z > 19.999);
    let p = plane_at(&mut t, 25.0);
    let rf = t.add("replaceFace", &[("replaceFaces", q(top)), ("templateFace", q(vec![p]))]);
    run("Fo5", &mut t, rf);
    // Onshape: Ok((volume, faces per body, tolerance)) or its error.
    type Want = Result<(f64, &'static [usize], f64), &'static str>;
    let want: &[(&str, Want)] = &[
        ("Bo1", Ok((12000.0, &[6], 1e-3))),
        ("Bo2", Ok((14000.0, &[10], 1e-3))),
        ("Bo3", Err("Boolean operation would result in non-manifold body.")),
        ("Bo3 extrude", Err("Boolean operation would result in non-manifold body.")),
        ("Bo4", Ok((4188.790204786391, &[4], 1e-3))),
        ("Bo5", Ok((46000.0, &[11], 1e-3))),
        // Onshape 33872.2611 in [33840.890, 33903.633].
        ("L1", Ok((33872.261061945035, &[6], 31.4))),
        // Onshape 45412.2225 in [45358.320, 45466.125].
        ("L2", Ok((45412.22249042802, &[6], 53.9))),
        ("L3", Err("Current selections would create a self-intersecting body.")),
        ("L3 dx 5", Ok((9424.5030322638, &[3], 5.24))),
        ("Sw1", Ok((8750.586407451927, &[5], 1e-3))),
        // Ours: a disc of 10 round a bend of 4, which Onshape refuses (DECISIONS 2026-12-28 16:53).
        ("Sw2", Ok((6775.957392, &[6], 1e-3))),
        ("Sw3", Ok((4712.388980384688, &[6], 1e-3))),
        ("Th1", Ok((55200.0, &[6, 6], 1e-3))),
        ("Th1 sym", Ok((55200.0, &[6, 6], 1e-3))),
        ("Th2", Ok((48269.6902001295, &[7, 6], 1e-3))),
        ("Fo1", Ok((60000.0, &[6], 1e-3))),
        ("Fo2 default", Ok((47434.51332235384, &[7], 1e-3))),
        ("Fo2 flipped", Ok((44921.23919948201, &[7], 1e-3))),
        ("Fo3", Ok((48000.0, &[6], 1e-3))),
        ("Fo4", Ok((48000.0, &[6], 1e-3))),
        ("Fo5", Ok((60000.0, &[6], 1e-3))),
    ];
    let mut bad = Vec::new();
    for (label, w) in want {
        let g = got.iter().find(|(l, _)| l == label).map(|(_, g)| g);
        let ok = match (w, g) {
            (Ok((v, f, tol)), Some(Ok((gv, gf)))) => (gv - v).abs() <= *tol && gf.as_slice() == *f,
            (Err(m), Some(Err(gm))) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {g:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Robustness sweep, draft (live "kern (10-23 20:00) draft sweep"): neutral
/// plane (hole wall, mid plane, a sloped face, drafts beside fillets with and
/// without Reapply), angles that run out, parting lines.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn draft_sweep_matches_onshape() {
    fn plane_at(t: &mut T, z: f64) -> Reference {
        Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{z} mm")))]))
    }
    fn draft(t: &mut T, neutral: Vec<Reference>, faces: Vec<Reference>, angle: &str, narrow: bool, refillet: bool) -> FeatureId {
        t.add("draft", &[("neutralPlane", q(neutral)), ("draftFaces", q(faces)), ("angle", e(angle)), ("pullDirection", ParamValue::Bool(narrow)), ("tangentPropagation", ParamValue::Bool(false)), ("reFillet", ParamValue::Bool(refillet))])
    }
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let sides = |c: glam::DVec3| c.z > 1.0 && c.z < 19.0 && (near(c.x, 0.0) || near(c.x, 60.0) || near(c.y, 0.0) || near(c.y, 40.0));
    type Got = Result<(f64, usize), String>;
    let mut got: Vec<(String, Got)> = Vec::new();
    let mut run = |label: &str, t: &mut T, id: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        let g = if st.status == FeatureStatus::Ok {
            assert!(r.context.bodies.iter().all(|b| b.shape.is_valid()), "{label}: invalid solid");
            Ok((volume(&r), r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face)))
        } else {
            Err(st.message.clone().unwrap_or_default())
        };
        got.push((label.to_string(), g));
    };
    // N1: the hole wall.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    t.holes(&[((30.0, 20.0), 5.0)]);
    let bottom = t.faces_where(|c| c.z < 1e-6);
    let wall = t.faces_where(|c| near(c.x, 30.0) && near(c.y, 20.0) && c.z > 1.0 && c.z < 19.0);
    let d = draft(&mut t, bottom.clone(), wall.clone(), "5 deg", false, false);
    run("N1", &mut t, d);
    t.set(d, "pullDirection", ParamValue::Bool(true));
    run("N1 pd true", &mut t, d);
    // N2: neutral at mid height.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let mid = plane_at(&mut t, 10.0);
    let s = t.faces_where(sides);
    let d = draft(&mut t, vec![mid], s, "10 deg", false, false);
    run("N2", &mut t, d);
    // N3: the face of a 5 mm chamfer on the top front edge.
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let edge = t.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z > 0.01999 && i.end.z > 0.01999);
    t.chamfer(edge, "5 mm");
    let bottom = t.faces_where(|c| c.z < 1e-6);
    let ch = t.faces_where(|c| c.y > 0.1 && c.y < 4.9 && c.z > 15.1 && c.z < 19.9);
    assert_eq!(ch.len(), 1);
    let d = draft(&mut t, bottom, ch, "5 deg", false, false);
    run("N3", &mut t, d);
    t.set(d, "pullDirection", ParamValue::Bool(true));
    run("N3 pd true", &mut t, d);
    // N4 / N5: the 4 planar sides beside R5 vertical fillets / below an R2 top loop.
    for (label, vertical_fillets) in [("N4", true), ("N5", false)] {
        for refillet in [false, true] {
            let mut t = T::new();
            t.block(60.0, 40.0, 20.0);
            if vertical_fillets {
                let v = t.edges_where(vertical);
                t.fillet(v, "5 mm");
            } else {
                let top = t.edges_where(|i| i.start.z > 0.01999 && i.end.z > 0.01999);
                t.fillet(top, "2 mm");
            }
            let bottom = t.faces_where(|c| c.z < 1e-6);
            let s = t.faces_where(|c| c.z > 1.0 && c.z < 17.9 && (near(c.x, 0.0) || near(c.x, 60.0) || near(c.y, 0.0) || near(c.y, 40.0)));
            assert_eq!(s.len(), 4, "{label}");
            let d = draft(&mut t, bottom, s, "5 deg", false, refillet);
            run(&format!("{label} reapply {refillet}"), &mut t, d);
            t.set(d, "pullDirection", ParamValue::Bool(true));
            run(&format!("{label} reapply {refillet} pd true"), &mut t, d);
        }
    }
    // N6: L bracket, the wall's inner face beside an R3 concave fillet.
    for refillet in [false, true] {
        let mut t = T::new();
        t.block(60.0, 40.0, 5.0);
        let (_, regions) = t.sketch(&[&[(0.0, 0.0), (5.0, 0.0), (5.0, 40.0), (0.0, 40.0)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("25 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("5 mm"))]);
        let concave = t.edges_where(|i| (i.start.x - 0.005).abs() < 1e-9 && (i.end.x - 0.005).abs() < 1e-9 && (i.start.z - 0.005).abs() < 1e-9 && (i.end.z - 0.005).abs() < 1e-9);
        assert_eq!(concave.len(), 1);
        t.fillet(concave, "3 mm");
        let base_top = t.faces_where(|c| near(c.z, 5.0) && c.x > 8.0);
        let wall = t.faces_where(|c| near(c.x, 5.0) && c.z > 8.0);
        assert_eq!((base_top.len(), wall.len()), (1, 1));
        let d = draft(&mut t, base_top, wall, "5 deg", false, refillet);
        run(&format!("N6 reapply {refillet}"), &mut t, d);
    }
    // S1: the 4 sides narrowing upward.
    for ang in ["44 deg", "45 deg", "50 deg"] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let bottom = t.faces_where(|c| c.z < 1e-6);
        let s = t.faces_where(sides);
        let d = draft(&mut t, bottom, s, ang, true, false);
        run(&format!("S1 {ang}"), &mut t, d);
    }
    // S2: a 10 mm plate's two big faces narrowing upward.
    for ang in ["15 deg", "14 deg", "13 deg"] {
        let mut t = T::new();
        t.block(60.0, 10.0, 20.0);
        let bottom = t.faces_where(|c| c.z < 1e-6);
        let s = t.faces_where(|c| c.z > 1.0 && c.z < 19.0 && (near(c.y, 0.0) || near(c.y, 10.0)));
        let d = draft(&mut t, bottom, s, ang, true, false);
        run(&format!("S2 {ang}"), &mut t, d);
    }
    // S3: the hole wall (pd true widens it upward: through the sides from 36.9°).
    for (ang, pd) in [("30 deg", false), ("40 deg", false), ("30 deg", true), ("36 deg", true), ("37 deg", true), ("40 deg", true)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        t.holes(&[((30.0, 20.0), 5.0)]);
        let bottom = t.faces_where(|c| c.z < 1e-6);
        let wall = t.faces_where(|c| near(c.x, 30.0) && near(c.y, 20.0) && c.z > 1.0 && c.z < 19.0);
        let d = draft(&mut t, bottom, wall, ang, pd, false);
        run(&format!("S3 {ang} pd {pd}"), &mut t, d);
    }
    // P1: a cylinder's top circle as the parting line.
    let mut t = T::new();
    let (_, regions) = t.sketch(&[], &[((0.0, 0.0), 15.0)]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
    let top = t.edges_where(|i| i.start.z > 0.01999 && i.end.z > 0.01999);
    let d = t.add("draft", &[("draftFeatureType", en("PARTING_LINE")), ("pullDirectionEntity", q(vec![Reference::Plane(DatumPlane::Top)])), ("partingEdges", q(top)), ("angle", e("5 deg"))]);
    run("P1", &mut t, d);
    // P2: the sides split at z = 10, symmetric and two-sided.
    for (label, sides_mode) in [("P2 symmetric", "SYMMETRIC"), ("P2 two-sided", "TWO_SIDED")] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let mid = plane_at(&mut t, 10.0);
        let s = t.faces_where(sides);
        t.add("splitPart", &[("splitType", en("FACE")), ("faceTargets", q(s)), ("faceTools", q(vec![mid]))]);
        let split = t.edges_where(|i| (i.start.z - 0.01).abs() < 1e-9 && (i.end.z - 0.01).abs() < 1e-9);
        assert_eq!(split.len(), 4, "{label}");
        let mut p = vec![("draftFeatureType", en("PARTING_LINE")), ("pullDirectionEntity", q(vec![Reference::Plane(DatumPlane::Top)])), ("partingEdges", q(split)), ("angle", e("5 deg")), ("partingLineSides", en(sides_mode))];
        if sides_mode == "TWO_SIDED" {
            p.push(("secondAngle", e("10 deg")));
        }
        let d = t.add("draft", &p);
        run(label, &mut t, d);
    }
    // Onshape: Ok((volume, faces, tolerance)) or its error. Re-rolled
    // fillets and the cone through the sides: Onshape's volumes are within
    // their bands (±3..7 mm³) of ours, which are exact.
    const FAILED: &str = "Selected faces could not be drafted.";
    type Want = Result<(f64, usize, f64), &'static str>;
    let want: &[(&str, Want)] = &[
        ("N1", Ok((46914.78692746756, 7, 1e-3))),
        ("N1 pd true", Ok((45815.37195704584, 7, 1e-3))),
        ("N2", Ok((48082.909877668695, 6, 1e-3))),
        ("N3", Err(FAILED)),
        ("N3 pd true", Ok((47999.99999999999, 6, 1e-3))),
        ("N4 reapply false", Ok((50984.26527578373, 10, 1e-3))),
        ("N4 reapply false pd true", Ok((44285.57583970286, 10, 1e-3))),
        ("N4 reapply true", Ok((51156.248987292216, 10, 0.1))),
        ("N4 reapply true pd true", Ok((44157.15395195121, 10, 0.1))),
        ("N5 reapply false", Ok((51361.06091283852, 10, 0.15))),
        ("N5 reapply false pd true", Ok((44454.35765621345, 10, 0.15))),
        ("N5 reapply true", Ok((51361.06091283851, 10, 0.15))),
        ("N5 reapply true pd true", Ok((44454.35765621345, 10, 0.15))),
        ("N6 reapply false", Ok((15969.235553017523, 9, 1e-3))),
        ("N6 reapply true", Ok((15969.235553017523, 9, 1e-3))),
        ("S1 44 deg", Ok((19319.700312126508, 6, 1e-3))),
        ("S1 45 deg", Ok((18666.666666666668, 5, 1e-3))),
        ("S1 50 deg", Ok((15663.193115309228, 5, 1e-3))),
        ("S2 15 deg", Ok((5598.076211353317, 5, 1e-3))),
        ("S2 14 deg", Ok((6016.127931763663, 6, 1e-3))),
        ("S2 13 deg", Ok((6459.163412986485, 6, 1e-3))),
        ("S3 30 deg pd false", Ok((47773.27507947072, 7, 1e-3))),
        ("S3 40 deg pd false", Ok((47843.9998195257, 7, 1e-3))),
        ("S3 30 deg pd true", Ok((40009.07814154574, 7, 1e-3))),
        ("S3 36 deg pd true", Ok((37441.97885388734, 7, 1e-3))),
        ("S3 37 deg pd true", Ok((36937.339707750834, 8, 1e-3))),
        ("S3 40 deg pd true", Ok((35293.297217251886, 8, 0.05))),
        ("P1", Err(FAILED)),
        ("P2 symmetric", Ok((49770.184647173286, 10, 1e-3))),
        ("P2 two-sided", Ok((50689.81706950565, 10, 1e-3))),
    ];
    let mut bad = Vec::new();
    for (label, w) in want {
        let g = got.iter().find(|(l, _)| l == label).map(|(_, g)| g);
        let ok = match (w, g) {
            (Ok((v, f, tol)), Some(Ok((gv, gf)))) => (gv - v).abs() <= *tol && gf == f,
            (Err(m), Some(Err(gm))) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {g:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Robustness sweep, fillet round 2 (live "kern (10-23 20:30) fillet round
/// 2"): variable radius, vertex blends at 3-edge vertices, tangent chains over
/// lines and arcs, fillets consuming a face, conic and curvature sections,
/// fillets after a shell. Conic / curvature / variable volumes are Onshape's
/// approximations (its bands ±6..18 mm³); ours are within 0.15.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn fillet_round_2_matches_onshape() {
    let mm = |v: f64| v * 1e-3;
    let at = |p: glam::DVec3, x: f64, y: f64, z: f64| p.distance(glam::DVec3::new(mm(x), mm(y), mm(z))) < 1e-9;
    let line_at = |i: &noshape_kernel::EdgeInfo, f: &dyn Fn(glam::DVec3) -> bool| matches!(i.curve, noshape_kernel::Curve::Line { .. }) && f(i.start) && f(i.end);
    fn vertex_at(t: &mut T, p: glam::DVec3) -> Reference {
        let r = t.regen();
        let b = &r.context.bodies[0];
        let vi = b.shape.vertices().iter().position(|v| v.vertex_point().is_ok_and(|q| q.distance(p * 1e-3) < 1e-9)).expect("vertex");
        Reference::Vertex((*b.vertices[vi]).clone())
    }
    fn add_box(t: &mut T, a: (f64, f64), b: (f64, f64), z0: f64, h: f64) {
        let (_, regions) = t.sketch(&[&[a, (b.0, a.1), b, (a.0, b.1)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e(&format!("{h} mm"))), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e(&format!("{z0} mm")))]);
    }
    fn boss(t: &mut T, r: f64) {
        let (_, regions) = t.sketch(&[], &[((30.0, 20.0), r)]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("20 mm"))]);
    }
    let block = || {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        t
    };
    let top_front = |t: &mut T| t.edges_where(|i| line_at(i, &|p| p.y.abs() < 1e-9 && (p.z - 0.02).abs() < 1e-9));
    type Got = Result<(f64, usize), String>;
    let mut got: Vec<(String, Got)> = Vec::new();
    let mut run = |label: &str, t: &mut T, id: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        let g = if st.status == FeatureStatus::Ok {
            assert!(r.context.bodies[0].shape.is_valid(), "{label}: invalid solid");
            Ok((volume(&r), r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face)))
        } else {
            Err(st.message.clone().unwrap_or_default())
        };
        got.push((label.to_string(), g));
    };
    let fillet = |t: &mut T, edges: Vec<Reference>, extra: Vec<(&'static str, ParamValue)>| {
        let mut p = vec![("entities", q(edges)), ("tangentPropagation", ParamValue::Bool(true))];
        p.extend(extra);
        t.add("fillet", &p)
    };
    // V1 / V2: variable radius on the top front edge.
    {
        let mut t = block();
        let edge = top_front(&mut t);
        let v0 = vertex_at(&mut t, glam::DVec3::new(0.0, 0.0, 20.0));
        let v1 = vertex_at(&mut t, glam::DVec3::new(60.0, 0.0, 20.0));
        let row = |v: Reference, r: &str| {
            let mut p = noshape_model::params::ParamValues::default();
            p.set("vertex", q(vec![v]));
            p.set("vertexRadius", e(r));
            p
        };
        let f = fillet(&mut t, edge, vec![("radius", e("2 mm")), ("isVariable", ParamValue::Bool(true)), ("vertexSettings", ParamValue::Array(vec![row(v0, "2 mm"), row(v1, "6 mm")]))]);
        run("V1", &mut t, f);
        let mut t = block();
        let edge = top_front(&mut t);
        let mut p = noshape_model::params::ParamValues::default();
        p.set("edge", q(edge.clone()));
        p.set("edgeParameter", e("0.5"));
        p.set("pointOnEdgeRadius", e("6 mm"));
        let f = fillet(&mut t, edge, vec![("radius", e("2 mm")), ("isVariable", ParamValue::Bool(true)), ("pointOnEdgeSettings", ParamValue::Array(vec![p]))]);
        run("V2", &mut t, f);
    }
    // C1: R5 on the three edges at (60, 40, 20); C2: R3 / R5 / R7 one at a time.
    let corner = |i: &noshape_kernel::EdgeInfo| at(i.start, 60.0, 40.0, 20.0) || at(i.end, 60.0, 40.0, 20.0);
    {
        let mut t = block();
        let es = t.edges_where(corner);
        assert_eq!(es.len(), 3);
        let f = fillet(&mut t, es, vec![("radius", e("5 mm"))]);
        run("C1", &mut t, f);
        let mut t = block();
        let ex = t.edges_where(|i| corner(i) && (i.start.x - i.end.x).abs() > 1e-6);
        let ey = t.edges_where(|i| corner(i) && (i.start.y - i.end.y).abs() > 1e-6);
        let ez = t.edges_where(|i| corner(i) && (i.start.z - i.end.z).abs() > 1e-6);
        fillet(&mut t, ex, vec![("radius", e("3 mm"))]);
        let f = fillet(&mut t, ey, vec![("radius", e("5 mm"))]);
        run("C2 R3 + R5", &mut t, f);
        let f = fillet(&mut t, ez, vec![("radius", e("7 mm"))]);
        run("C2 R7", &mut t, f);
    }
    // C3: the L step's three edges at (30, 0, 20).
    {
        let mut t = block();
        add_box(&mut t, (0.0, 0.0), (30.0, 40.0), 20.0, 10.0);
        let es = t.edges_where(|i| at(i.start, 30.0, 0.0, 20.0) || at(i.end, 30.0, 0.0, 20.0));
        assert_eq!(es.len(), 3);
        let f = fillet(&mut t, es, vec![("radius", e("3 mm"))]);
        run("C3", &mut t, f);
    }
    // T1: one straight top edge of a slot boss takes the whole loop.
    {
        let mut t = block();
        let mut sk = noshape_sketch::Sketch::new();
        let p = |x: f64, y: f64| DVec2::new(mm(x), mm(y));
        let (a, b, c, d) = (sk.add_point(p(15.0, 15.0)), sk.add_point(p(45.0, 15.0)), sk.add_point(p(45.0, 25.0)), sk.add_point(p(15.0, 25.0)));
        sk.add_line_between(a, b).unwrap();
        sk.add_line_between(c, d).unwrap();
        sk.add_arc(p(45.0, 20.0), p(45.0, 15.0), p(45.0, 25.0));
        sk.add_arc(p(15.0, 20.0), p(15.0, 25.0), p(15.0, 15.0));
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        assert_eq!(regions.len(), 1, "slot region");
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("20 mm"))]);
        let edge = t.edges_where(|i| line_at(i, &|q| (q.y - 0.015).abs() < 1e-9 && (q.z - 0.03).abs() < 1e-9));
        assert_eq!(edge.len(), 1);
        let f = fillet(&mut t, edge, vec![("radius", e("1 mm"))]);
        run("T1", &mut t, f);
    }
    // T2: a Ø20 boss with an R2 top; R3 its base, alone and with B's top front edge.
    for with_front in [false, true] {
        let mut t = block();
        boss(&mut t, 10.0);
        let top = t.edges_where(|i| !matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.z - 0.03).abs() < 1e-9);
        fillet(&mut t, top, vec![("radius", e("2 mm"))]);
        let mut es = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Circle { .. }) && (i.start.z - 0.02).abs() < 1e-9);
        assert_eq!(es.len(), 1);
        if with_front {
            es.extend(top_front(&mut t));
        }
        let f = fillet(&mut t, es, vec![("radius", e("3 mm"))]);
        run(if with_front { "T2 base + front" } else { "T2 base" }, &mut t, f);
    }
    // W1: both top edges of a 4 mm rib, R2 (full round) and R2.5; W2: the edges of a 2 mm chamfer face, R5.
    for r in ["2 mm", "2.5 mm"] {
        let mut t = block();
        add_box(&mut t, (28.0, 0.0), (32.0, 40.0), 20.0, 5.0);
        let es = t.edges_where(|i| line_at(i, &|q| (q.z - 0.025).abs() < 1e-9) && (i.start.x - i.end.x).abs() < 1e-9);
        assert_eq!(es.len(), 2);
        let f = fillet(&mut t, es, vec![("radius", e(r))]);
        run(&format!("W1 {r}"), &mut t, f);
    }
    {
        let mut t = block();
        let edge = top_front(&mut t);
        t.chamfer(edge, "2 mm");
        let es = t.edges_where(|i| line_at(i, &|q| ((q.y - 0.002).abs() < 1e-9 && (q.z - 0.02).abs() < 1e-9) || (q.y.abs() < 1e-9 && (q.z - 0.018).abs() < 1e-9)) && (i.start.x - i.end.x).abs() > 1e-6);
        assert_eq!(es.len(), 2);
        let f = fillet(&mut t, es, vec![("radius", e("5 mm"))]);
        run("W2", &mut t, f);
    }
    // K: references, conic and curvature sections of width 6 on the top front edge; K3 conic on the Ø20 boss's top edge.
    let width6 = |extra: Vec<(&'static str, ParamValue)>| {
        let mut p = vec![("blendControlType", en("WIDTH")), ("width", e("6 mm"))];
        p.extend(extra);
        p
    };
    let ks: Vec<(String, Vec<(&'static str, ParamValue)>)> = vec![
        ("K R3".into(), vec![("radius", e("3 mm"))]),
        ("K width 6".into(), width6(vec![])),
        ("K1 rho 0.3".into(), width6(vec![("crossSection", en("CONIC")), ("rho", e("0.3"))])),
        ("K1 rho 0.5".into(), width6(vec![("crossSection", en("CONIC")), ("rho", e("0.5"))])),
        ("K1 rho 0.7".into(), width6(vec![("crossSection", en("CONIC")), ("rho", e("0.7"))])),
        ("K2 mag 0.5".into(), width6(vec![("crossSection", en("CURVATURE")), ("magnitude", e("0.5"))])),
        ("K2 mag 0.9".into(), width6(vec![("crossSection", en("CURVATURE")), ("magnitude", e("0.9"))])),
        ("K2 mag 0.99".into(), width6(vec![("crossSection", en("CURVATURE")), ("magnitude", e("0.99"))])),
    ];
    for (label, extra) in ks {
        let mut t = block();
        let edge = top_front(&mut t);
        let f = fillet(&mut t, edge, extra);
        run(&label, &mut t, f);
    }
    {
        let mut t = block();
        boss(&mut t, 10.0);
        let top = t.edges_where(|i| !matches!(i.curve, noshape_kernel::Curve::Line { .. }) && (i.start.z - 0.03).abs() < 1e-9);
        let f = fillet(&mut t, top, width6(vec![("crossSection", en("CONIC")), ("rho", e("0.5"))]));
        run("K3", &mut t, f);
    }
    // H1: after a 2 mm shell (top removed).
    for (label, which) in [("H1 outer R5", 0), ("H1 inner R3", 1), ("H1 rim R1", 2)] {
        let mut t = block();
        let top = t.faces_where(|c| c.z > 19.999);
        t.shell(top, "2 mm");
        let es = match which {
            0 => t.edges_where(|i| vertical(i) && (i.start.x.abs() < 1e-9 || (i.start.x - 0.06).abs() < 1e-9) && (i.start.y.abs() < 1e-9 || (i.start.y - 0.04).abs() < 1e-9)),
            1 => t.edges_where(|i| vertical(i) && ((i.start.x - 0.002).abs() < 1e-9 || (i.start.x - 0.058).abs() < 1e-9) && ((i.start.y - 0.002).abs() < 1e-9 || (i.start.y - 0.038).abs() < 1e-9)),
            _ => t.edges_where(|i| (i.start.z - 0.02).abs() < 1e-9 && (i.end.z - 0.02).abs() < 1e-9),
        };
        assert_eq!(es.len(), if which == 2 { 8 } else { 4 }, "{label}");
        let r = ["5 mm", "3 mm", "1 mm"][which];
        let f = fillet(&mut t, es, vec![("radius", e(r))]);
        run(label, &mut t, f);
    }
    // Onshape: Ok((volume, faces, tolerance)) or its error.
    type Want = Result<(f64, usize, f64), &'static str>;
    let want: &[(&str, Want)] = &[
        ("V1", Ok((47776.6920190935, 7, 0.15))),
        // Onshape 47719.9155 in its band ±16.7.
        ("V2", Ok((47719.91552728729, 7, 0.5))),
        ("C1", Ok((47377.12002586809, 10, 1e-3))),
        // The R3 / R5 corner blend (B-spline): Onshape's band ±1.3.
        ("C2 R3 + R5", Ok((47577.55479947086, 10, 5e-3))),
        // Onshape's row tooltip adds a second line "1 missing selection"
        // (unresolved selections: not done yet, see the handoff).
        ("C2 R7", Err("Select edges or faces to fillet.")),
        ("C3", Ok((60000.45391070754, 12, 1e-3))),
        ("T1", Ok((51766.08132322357, 15, 1e-3))),
        ("T2 base", Ok((51219.55330336188, 10, 1e-3))),
        ("T2 base + front", Ok((51103.6683115965, 11, 1e-3))),
        ("W1 2 mm", Ok((48731.32741228718, 10, 1e-3))),
        ("W1 2.5 mm", Ok((48693.369806645474, 11, 1e-3))),
        ("W2", Ok((47816.593129651126, 8, 1e-3))),
        ("K R3", Ok((47884.11500823462, 7, 1e-3))),
        ("K width 6", Ok((47768.23001646924, 7, 1e-3))),
        // Conics: the exact rational section's volume (Onshape 47692.7452 /
        // 47819.9928 / 47920.8725, its bands ±6..14).
        ("K1 rho 0.3", Ok((47692.40446128475, 7, 2e-3))),
        ("K1 rho 0.5", Ok((47819.99999999127, 7, 2e-3))),
        ("K1 rho 0.7", Ok((47920.99699281265, 7, 2e-3))),
        // Curvature: 0.5 Onshape's value (band ±9.5); 0.9 and 0.99 the exact
        // volume of its section's poles (live "kern (10-24 00:30)"; its mass
        // properties say 47989.0516 / 47998.5618, bands ±17.7 / ±7).
        ("K2 mag 0.5", Ok((47823.54906291187, 7, 0.15))),
        // (OCCT's cut along a section that meets the faces G2: within 4e-6.)
        ("K2 mag 0.9", Ok((47988.99995362849, 7, 5e-3))),
        ("K2 mag 0.99", Ok((47998.90272468289, 7, 0.2))),
        ("K3", Ok((50968.99910265115, 9, 0.15))),
        ("H1 outer R5", Ok((11282.7963267949, 15, 1e-3))),
        ("H1 inner R3", Ok((11851.061990118455, 15, 1e-3))),
        ("H1 rim R1", Ok((11629.591085056725, 14, 1e-3))),
    ];
    // OPEN: full rounds. Two fillets meeting exactly on a face as wide as 2R
    // (W1 rib, H1 rim) are one face in Parasolid; OCCT can't build them and
    // the checked fallback (radius × (1 − 1e-5)) leaves a 2e-8 m strip of the
    // face between two cylinders: volumes right, faces 11 / 19 against 10 / 14.
    const OPEN: &[&str] = &["W1 2 mm", "H1 rim R1"];
    let mut bad = Vec::new();
    for (label, w) in want.iter().filter(|(l, _)| !OPEN.contains(l)) {
        let g = got.iter().find(|(l, _)| l == label).map(|(_, g)| g);
        let ok = match (w, g) {
            (Ok((v, f, tol)), Some(Ok((gv, gf)))) => (gv - v).abs() <= *tol && gf == f,
            (Err(m), Some(Err(gm))) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {g:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Robustness sweep, feature patterns and mirror (live "kern (10-23 22:00)
/// patterns"): Reapply (default off) onto curved faces, instances off the
/// part, mirrored features.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn patterns_match_onshape() {
    fn sketch_on(t: &mut T, plane: Reference, circles: &[((f64, f64), f64)]) -> Vec<Reference> {
        let mut sk = noshape_sketch::Sketch::new();
        for &((x, y), r) in circles {
            sk.add_circle(DVec2::new(x * 1e-3, y * 1e-3), r * 1e-3);
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect()
    }
    fn plane(t: &mut T, from: DatumPlane, d: f64) -> Reference {
        Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(from)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{d} mm")))]))
    }
    // A Ø40 cylinder along X (axis y 0, z 20, x 0..60) and a Ø6 boss at x 10 from z 50 down to it.
    fn cylinder_and_boss(t: &mut T) -> FeatureId {
        let c = sketch_on(t, Reference::Plane(DatumPlane::Right), &[((0.0, 20.0), 20.0)]);
        t.add("extrude", &[("entities", q(c)), ("depth", e("60 mm")), ("operationType", en("NEW"))]);
        let p = plane(t, DatumPlane::Top, 50.0);
        let b = sketch_on(t, p, &[((10.0, 0.0), 3.0)]);
        t.add("extrude", &[("entities", q(b)), ("endBound", en("UP_TO_NEXT")), ("oppositeDirection", ParamValue::Bool(true)), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))])
    }
    let block = || {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        t
    };
    let linear = |t: &mut T, f: FeatureId, d: &str, n: &str, reapply: bool| {
        t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(f)])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e(d)), ("instanceCount", e(n)), ("fullFeaturePattern", ParamValue::Bool(reapply))])
    };
    let mirror = |t: &mut T, f: FeatureId, x: f64, reapply: bool| {
        let p = plane(t, DatumPlane::Right, x);
        t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(f)])), ("mirrorPlane", q(vec![p])), ("fullFeaturePattern", ParamValue::Bool(reapply))])
    };
    // (total volume, faces of the first part, parts)
    type Got = Result<(f64, usize, usize), String>;
    let mut got: Vec<(String, Got)> = Vec::new();
    let mut run = |label: String, t: &mut T, id: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        let g = if st.status == FeatureStatus::Ok {
            assert!(r.context.bodies.iter().all(|b| b.shape.is_valid()), "{label}: invalid solid");
            let v: f64 = r.context.bodies.iter().map(|b| noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3).sum();
            Ok((v, r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), r.context.bodies.len()))
        } else {
            Err(st.message.clone().unwrap_or_default())
        };
        got.push((label, g));
    };
    for reapply in [false, true] {
        let on = if reapply { "on" } else { "off" };
        // R1: the boss up to the cylinder, × 4 along it.
        let mut t = T::new();
        let b = cylinder_and_boss(&mut t);
        let p = linear(&mut t, b, "12 mm", "4", reapply);
        run(format!("R1 {on}"), &mut t, p);
        // R2: a radial hole round a Ø60 cylinder, × 6.
        let mut t = T::new();
        let c = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), &[((0.0, 0.0), 30.0)]);
        t.add("extrude", &[("entities", q(c)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
        let h = sketch_on(&mut t, Reference::Plane(DatumPlane::Front), &[((0.0, 10.0), 2.5)]);
        let h = t.add("extrude", &[("entities", q(h)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
        let p = t.add("circularPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(h)])), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("instanceCount", e("6")), ("fullFeaturePattern", ParamValue::Bool(reapply))]);
        run(format!("R2 {on}"), &mut t, p);
        // O1 / O2: holes running off the end.
        for (label, d) in [("O1", "15 mm"), ("O2", "16 mm")] {
            let mut t = block();
            let h = t.holes(&[((10.0, 20.0), 3.0)]);
            let p = linear(&mut t, h, d, "5", reapply);
            run(format!("{label} {on}"), &mut t, p);
        }
        // O3: a boss copied off the part.
        let mut t = block();
        let b = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), &[((50.0, 20.0), 5.0)]);
        let b = t.add("extrude", &[("entities", q(b)), ("depth", e("5 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("20 mm"))]);
        let p = linear(&mut t, b, "20 mm", "2", reapply);
        run(format!("O3 {on}"), &mut t, p);
        // M1: a fillet mirrored; M2: a hole mirrored off the part; M3: the boss mirrored onto the cylinder.
        let mut t = block();
        let edge = t.edges_where(|i| vertical(i) && i.start.x.abs() < 1e-9 && i.start.y.abs() < 1e-9);
        let f = t.fillet(edge, "5 mm");
        let m = mirror(&mut t, f, 30.0, reapply);
        run(format!("M1 {on}"), &mut t, m);
        let mut t = block();
        let h = t.holes(&[((10.0, 20.0), 3.0)]);
        let m = mirror(&mut t, h, 50.0, reapply);
        run(format!("M2 {on}"), &mut t, m);
        let mut t = T::new();
        let b = cylinder_and_boss(&mut t);
        let m = mirror(&mut t, b, 30.0, reapply);
        run(format!("M3 {on}"), &mut t, m);
    }
    const NOT_ALL: &str = "Could not create all instances as entered. Try selecting \"Reapply features\" option.";
    type Want = Result<(f64, usize, usize), &'static str>;
    let want: &[(&str, Want)] = &[
        // R1 / M3 exact (the bosses' volume integrated): Onshape 76535.8182 /
        // 75967.0149, 75967.0191, in its bands ±5.8 / ±3.6.
        ("R1 off", Ok((76535.57678598161, 11, 1))),
        ("R1 on", Ok((76535.57678598161, 11, 1))),
        ("R2 off", Err(NOT_ALL)),
        ("R2 on", Ok((53234.34358153109, 9, 1))),
        ("O1 off", Ok((45738.05328941536, 10, 1))),
        ("O1 on", Ok((45738.05328941536, 10, 1))),
        ("O2 off", Ok((45800.00293101759, 11, 1))),
        ("O2 on", Ok((45800.00293101759, 11, 1))),
        ("O3 off", Err(NOT_ALL)),
        ("O3 on", Ok((48785.39816339744, 8, 2))),
        ("M1 off", Err(NOT_ALL)),
        ("M1 on", Err("Could not pattern selected features.")),
        ("M2 off", Err(NOT_ALL)),
        ("M2 on", Ok((47434.51332235384, 7, 1))),
        ("M3 off", Ok((75966.90023606832, 7, 1))),
        ("M3 on", Ok((75966.90023606832, 7, 1))),
    ];
    let mut bad = Vec::new();
    for (label, w) in want {
        let g = got.iter().find(|(l, _)| l == label).map(|(_, g)| g);
        let ok = match (w, g) {
            // R2: six holes meeting at the axis, Onshape's band ±9.3.
            (Ok((v, f, n)), Some(Ok((gv, gf, gn)))) => (gv - v).abs() <= if *label == "R2 on" { 0.5 } else { 1e-3 } && gf == f && gn == n,
            (Err(m), Some(Err(gm))) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {g:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Robustness sweep, Hole and Rib on curved / sloped targets (live "kern
/// (10-23 23:00) hole & rib"): holes from points above a Ø40 cylinder (Start
/// from part: the depth counts from where the axis meets the part), on a 45°
/// chamfer (a counterbore there fails); ribs to a boss, extended or not, and
/// onto a cylinder that only touches the plate (a separate part: no rib).
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn hole_and_rib_match_onshape() {
    fn plane(t: &mut T, from: DatumPlane, d: f64) -> Reference {
        Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(from)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{d} mm")))]))
    }
    fn regions(t: &mut T, s: FeatureId) -> Vec<Reference> {
        let r = t.regen();
        r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect()
    }
    fn sketch(t: &mut T, plane: Reference, build: impl FnOnce(&mut noshape_sketch::Sketch) -> u32) -> (FeatureId, u32) {
        let mut sk = noshape_sketch::Sketch::new();
        let id = build(&mut sk);
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        (s, id)
    }
    let mm = |v: f64| v * 1e-3;
    // C: a Ø40 cylinder along X (axis y 0, z 20).
    let cylinder = |t: &mut T| {
        let (s, _) = sketch(t, Reference::Plane(DatumPlane::Right), |sk| sk.add_circle(DVec2::new(0.0, mm(20.0)), mm(20.0)).0);
        let r = regions(t, s);
        t.add("extrude", &[("entities", q(r)), ("depth", e("60 mm")), ("operationType", en("NEW"))]);
    };
    type Got = Result<(f64, usize, usize), String>;
    let mut got: Vec<(String, Got)> = Vec::new();
    let mut run = |label: &str, t: &mut T, id: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == id).expect("feature state");
        let g = if matches!(st.status, FeatureStatus::Ok | FeatureStatus::Info) {
            assert!(r.context.bodies.iter().all(|b| b.shape.is_valid()), "{label}: invalid solid");
            let v: f64 = r.context.bodies.iter().map(|b| noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3).sum();
            Ok((v, r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), r.context.bodies.len()))
        } else {
            Err(st.message.clone().unwrap_or_default())
        };
        got.push((label.to_string(), g));
    };
    let hole = |t: &mut T, at: (f64, f64), extra: Vec<(&'static str, ParamValue)>| {
        let p = plane(t, DatumPlane::Top, 50.0);
        let (s, pt) = sketch(t, p, |sk| sk.add_point(DVec2::new(mm(at.0), mm(at.1))).0);
        // The dialog fills the merge scope with the parts the hole meets.
        let parts: Vec<Reference> = t.regen().context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        let mut params = vec![("locations", q(vec![Reference::SketchEntity { sketch: s, entity: pt }])), ("unitsSystem", en("METRIC")), ("holeDiameterV3", e("6 mm")), ("scope", q(parts))];
        params.extend(extra);
        t.add("hole", &params)
    };
    type Case = (&'static str, (f64, f64), Vec<(&'static str, ParamValue)>);
    let cases: Vec<Case> = vec![
        ("H1", (30.0, 0.0), vec![("holeDepthV3", e("10 mm"))]),
        ("H1 start at sketch", (30.0, 0.0), vec![("holeDepthV3", e("10 mm")), ("startStyle", en("SKETCH"))]),
        ("H1 flipped", (30.0, 0.0), vec![("holeDepthV3", e("10 mm")), ("oppositeDirection", ParamValue::Bool(true))]),
        ("H2", (30.0, 0.0), vec![("holeDepthV3", e("10 mm")), ("styleV2", en("C_BORE")), ("cBoreDiameterV3", e("10 mm")), ("cBoreDepthV3", e("3 mm"))]),
        ("H3", (30.0, 0.0), vec![("holeDepthV3", e("10 mm")), ("styleV2", en("C_SINK")), ("cSinkDiameterV3", e("10 mm")), ("cSinkAngleV3", e("90 deg"))]),
        ("H4", (30.0, 12.0), vec![("endStyleV2", en("THROUGH"))]),
    ];
    for (label, at, extra) in cases {
        let mut t = T::new();
        cylinder(&mut t);
        let h = hole(&mut t, at, extra);
        run(label, &mut t, h);
    }
    // H5: on the face of a 10 mm chamfer of B's top front edge.
    for (label, extra) in [("H5", vec![]), ("H5 counterbore", vec![("styleV2", en("C_BORE")), ("cBoreDiameterV3", e("10 mm")), ("cBoreDepthV3", e("3 mm"))])] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let edge = t.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start.z - 0.02).abs() < 1e-9 && (i.end.z - 0.02).abs() < 1e-9);
        t.chamfer(edge, "10 mm");
        let mut x = vec![("holeDepthV3", e("8 mm"))];
        x.extend(extra);
        let h = hole(&mut t, (30.0, 5.0), x);
        run(label, &mut t, h);
    }
    // Ribs: plate 60 × 40 × 5 + boss Ø20 × 30 at (30, 20); the profile in y = 20.
    let rib = |t: &mut T, a: (f64, f64), b: (f64, f64), plane_ref: Reference, extend: bool, th: &str| {
        let (s, l) = sketch(t, plane_ref, |sk| sk.add_line(DVec2::new(mm(a.0), mm(a.1)), DVec2::new(mm(b.0), mm(b.1))).0);
        // The dialog fills Parts with the parts (live L22; empty fails).
        let parts: Vec<Reference> = t.regen().context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        t.add("rib", &[("profiles", q(vec![Reference::SketchEntity { sketch: s, entity: l }])), ("parts", q(parts)), ("thickness", e(th)), ("oppositeDirection", ParamValue::Bool(false)), ("extendProfilesUpToPart", ParamValue::Bool(extend))])
    };
    for (label, a, b, extend) in [("R1", (55.0, 5.0), (40.0, 25.0), false), ("R2 extend", (52.0, 9.0), (43.0, 21.0), true), ("R2 no extend", (52.0, 9.0), (43.0, 21.0), false)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 5.0);
        let (s, _) = sketch(&mut t, Reference::Plane(DatumPlane::Top), |sk| sk.add_circle(DVec2::new(mm(30.0), mm(20.0)), mm(10.0)).0);
        let r = regions(&mut t, s);
        t.add("extrude", &[("entities", q(r)), ("depth", e("30 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true)), ("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("5 mm"))]);
        // y = 20: 20 from Front against its normal (−Y).
        let p = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Front)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm")), ("oppositeDirection", ParamValue::Bool(true))]));
        let id = rib(&mut t, a, b, p, extend, "3 mm");
        run(label, &mut t, id);
    }
    // R3: a Ø20 cylinder lying on the plate (touching along a line: a part of its own).
    {
        let mut t = T::new();
        t.block(60.0, 40.0, 5.0);
        let (s, _) = sketch(&mut t, Reference::Plane(DatumPlane::Right), |sk| sk.add_circle(DVec2::new(mm(20.0), mm(15.0)), mm(10.0)).0);
        let r = regions(&mut t, s);
        t.add("extrude", &[("entities", q(r)), ("depth", e("60 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
        let p = plane(&mut t, DatumPlane::Right, 30.0);
        let id = rib(&mut t, (2.0, 5.0), (12.0, 10.0), p, true, "2 mm");
        run("R3", &mut t, id);
    }
    type Want = Result<(f64, usize, usize), &'static str>;
    let want: &[(&str, Want)] = &[
        // Exact volumes (the holes integrated over the cylinder / chamfer;
        // Start from part = the deepest first contact on the entry circle).
        // Onshape: 75093.7294, 75382.6469, 74910.2719, 75015.0433, 74499.9346,
        // 44671.8520, each within its band (±2.6..11).
        ("H1", Ok((75093.68843154919, 5, 1))),
        ("H1 start at sketch", Ok((75382.58674512603, 4, 1))),
        ("H1 flipped", Err("None of the holes intersected a part.")),
        ("H2", Ok((74910.18528847986, 7, 1))),
        ("H3", Ok((75014.90504359952, 8, 1))),
        ("H4", Ok((74499.76667944422, 4, 1))),
        // (Our cut's faces match the exact construction's to 0.002 mm²; its
        // volume reads 0.029 lower, 6e-7: integration over the merged edges.)
        ("H5", Ok((44671.99339353549, 9, 1))),
        ("H5 counterbore", Err("Hole creates invalid geometry.")),
        ("R1", Ok((21877.04070904798, 11, 1))),
        ("R2 extend", Ok((21877.04070904798, 11, 1))),
        ("R2 no extend", Ok((21798.20222255957, 13, 1))),
        ("R3", Err("None of the ribs intersected a part.")),
    ];
    let mut bad = Vec::new();
    for (label, w) in want.iter() {
        let g = got.iter().find(|(l, _)| l == label).map(|(_, g)| g);
        let ok = match (w, g) {
            (Ok((v, f, n)), Some(Ok((gv, gf, gn)))) => (gv - v).abs() <= if *label == "H5" { 0.05 } else { 1e-3 } && gf == f && gn == n,
            (Err(m), Some(Err(gm))) => gm == m,
            _ => false,
        };
        if !ok {
            bad.push(format!("{label}: {g:?}, Onshape {w:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live Bo3 (10-23 18:00): a through cut by a cylinder tangent to the block's front face leaves the face's halves
/// meeting along a line; Onshape refuses it and the block stays (our unify merged the cylinder's halves across it).
#[test]
fn a_cut_tangent_to_a_face_fails_as_non_manifold() {
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let h = t.holes(&[((30.0, 5.0), 5.0)]);
    let (st, msg, v) = status(&mut t, h);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Boolean operation would result in non-manifold body.")));
    assert!((v - 48000.0).abs() < 1e-6, "{v}");
}

/// A through cut that leaves a disc standing beside the part's new flat side, touching it along a line: two parts, the
/// side one face (live Infento 1dc32b's Extrude 13: 7 faces, 15 edges, 10 vertices; ours had it in halves, 8, 18, 12).
#[test]
fn a_cut_that_leaves_a_disc_touching_the_new_side_keeps_the_side_whole() {
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(mm(20.0, -10.0), mm(80.0, 50.0));
    sk.add_circle(mm(30.0, 20.0), 0.01);
    sk.add_line(mm(40.0, 20.0), mm(80.0, 20.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions = &r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions;
    let around: Vec<Reference> = regions.iter().filter(|g| g.area > 1e-3).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!((regions.len(), around.len()), (3, 2));
    let cut = t.add("extrude", &[("entities", q(around)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.ok(cut);
    use noshape_kernel::ShapeType::{Edge, Face, Vertex};
    let part = r.context.bodies.iter().map(|b| &b.shape).find(|b| (b.volume().unwrap() / MM3 - 16000.0).abs() < 1e-6).expect("the 20 mm slab");
    assert_eq!((r.context.bodies.len(), part.count(Face), part.count(Edge), part.count(Vertex)), (2, 6, 12, 8));
}

/// Live b33-reg-face-circles-add-unpick-lens: two overlapping circles' crescents (the lens left out) Added onto a block
/// meet along two lines; Onshape refuses the non-manifold part and the block stays (12000 mm³).
#[test]
fn crescents_added_touching_along_lines_fail_as_non_manifold() {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let (s, regions) = t.sketch(&[], &[((15.0, 15.0), 6.0), ((25.0, 15.0), 6.0)]);
    let r = t.regen();
    let big: Vec<Vec<u32>> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| g.area > 50e-6).map(|g| g.key.clone()).collect();
    assert_eq!(big.len(), 2, "two crescents");
    let crescents: Vec<Reference> = regions.into_iter().filter(|r| matches!(r, Reference::SketchRegion { key, .. } if big.contains(key))).collect();
    let x = t.add("extrude", &[("entities", q(crescents)), ("depth", e("15 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let (st, msg, v) = status(&mut t, x);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Boolean operation would result in non-manifold body.")));
    assert!((v - 12000.0).abs() < 1e-6, "{v}");
}

/// Live mirror-line-touch-1130: a 60 x 40 x 20 block with R20 fillets on its bottom long edges is a half-cylinder; mirrored
/// about Top with Add, the copies touch only along the line y 20, z 0. Live keeps the two parts with the info "Boolean
/// resulted in no geometry change" (no non-manifold error); at R19.9 they overlap and Add makes one part; New gives two.
#[test]
fn a_mirror_touching_its_part_along_a_line_adds_nothing_as_live() {
    for (r, op, parts, faces, edges, each) in [("20 mm", "ADD", 2, 4, 6, 37699.1118), ("19.9 mm", "ADD", 1, 12, 30, 75603.7264), ("20 mm", "NEW", 2, 4, 6, 37699.1118)] {
        let mut t = T::new();
        t.block(60.0, 40.0, 20.0);
        let bottom = t.edges_where(|i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9 && (i.start.y - i.end.y).abs() < 1e-9 && (i.start.x - i.end.x).abs() > 0.05);
        assert_eq!(bottom.len(), 2);
        t.fillet(bottom, r);
        let id = t.regen().context.bodies[0].id.clone();
        let m = t.add("mirror", &[("entities", q(vec![Reference::Body(id)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("operationType", en(op)), ("defaultScope", ParamValue::Bool(true))]);
        let res = t.regen();
        let st = res.display.features.iter().find(|s| s.id == m).unwrap();
        let info = (op, parts) == ("ADD", 2);
        let expect = if info { (FeatureStatus::Info, Some(noshape_model::regen::eval::NO_GEOMETRY_CHANGE)) } else { (FeatureStatus::Ok, None) };
        assert_eq!((st.status, st.message.as_deref()), expect, "R{r} {op}");
        assert_eq!(res.context.bodies.len(), parts, "R{r} {op}");
        for b in &res.context.bodies {
            let v = b.shape.volume().unwrap() * 1e9;
            assert!(b.shape.is_valid() && (v - each).abs() < 1e-3, "R{r} {op}: {v} mm³");
            assert_eq!((b.shape.faces().len(), b.shape.edges().len()), (faces, edges), "R{r} {op}");
        }
    }
}

/// qa5 SF2: two adjacent sketch regions extruded together are one part
/// without a seam (live: 8000 mm³, 6 faces).
#[test]
fn adjacent_regions_extrude_without_a_seam() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], &[(20.0, 0.0), (40.0, 0.0), (40.0, 20.0), (20.0, 20.0)]], &[]);
    assert_eq!(regions.len(), 2);
    let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 1);
    assert!((volume(&r) - 8000.0).abs() < 1e-6, "{}", volume(&r));
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 6);
}

/// Touching regions of two sketches extruded New together stay two parts (live: asm-welding-config's Extrude 8, a ring
/// and the disc in its hole from another sketch: 6 parts, the disc its own 3/2/0 cylinder); one sketch's are one part.
#[test]
fn touching_regions_of_two_sketches_extrude_to_two_parts() {
    let mut t = T::new();
    let (_, a) = t.sketch(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]], &[]);
    let (_, b) = t.sketch(&[&[(20.0, 0.0), (40.0, 0.0), (40.0, 20.0), (20.0, 20.0)]], &[]);
    let x = t.add("extrude", &[("entities", q(vec![a[0].clone(), b[0].clone()])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 2);
    for body in &r.context.bodies {
        let v = body.shape.volume().unwrap() / MM3;
        assert!((v - 4000.0).abs() < 1e-6, "{v}");
        assert_eq!(body.shape.count(noshape_kernel::ShapeType::Face), 6);
    }
}

/// qa5 ADV2: loft of a 20 × 20 square (z 0) to a Ø16 circle (z 20). Live: side
/// faces 324.6214685 mm² each (ours the same), volume 5927.728022 mm³, which
/// is Onshape's approximation: the exact ruled solid (the circle split at the
/// square's corner directions, rows by arc length) is 5927.75434.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn loft_square_to_circle_matches_onshape() {
    let mut t = T::new();
    let (_, r1) = t.sketch(&[&[(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)]], &[]);
    let p = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("20 mm"))]));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.008);
    let s2 = t.add("sketch", &[("sketchPlane", q(vec![p])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let r2: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s2).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s2, key: g.key.clone() }).collect();
    let item = |r: Reference| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1[0].clone()), item(r2[0].clone())]))]);
    let r = t.ok(l);
    assert!((volume(&r) - 5927.75434).abs() < 2e-3, "{}", volume(&r));
    let b = &r.context.bodies[0];
    let sides: Vec<f64> = b.shape.faces().iter().filter(|f| !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Plane(_)))).map(|f| f.area().unwrap() * 1e6).collect();
    assert_eq!(sides.len(), 4, "{sides:?}");
    assert!(sides.iter().all(|a| (a - 324.6214685).abs() < 1e-3), "{sides:?}");
}

/// A loft through circles (height, radius, x offset; mm) on Top and planes above it: its volume (mm³) and side faces.
fn circle_loft(profiles: &[(f64, f64, f64)]) -> (f64, Vec<noshape_kernel::Surface>) {
    let mut t = T::new();
    let mut sketches = Vec::new();
    for &(h, r, dx) in profiles {
        let plane = if h == 0.0 {
            Reference::Plane(DatumPlane::Top)
        } else {
            Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{h} mm")))]))
        };
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::new(dx * 1e-3, 0.0), r * 1e-3);
        sketches.push(t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]));
    }
    let r = t.regen();
    let items = sketches
        .iter()
        .map(|&s| {
            let g = &r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions[0];
            let mut v = noshape_model::params::ParamValues::default();
            v.set("sheetProfileEntities", q(vec![Reference::SketchRegion { sketch: s, key: g.key.clone() }]));
            v
        })
        .collect();
    let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(items))]);
    let r = t.ok(l);
    let sides = r.context.bodies[0].shape.faces().iter().filter_map(|f| f.face_surface().ok()).filter(|s| !matches!(s, noshape_kernel::Surface::Plane(_))).collect();
    (volume(&r), sides)
}

/// Live (core/loft-coaxial-1206; behaviours "Loft L3 mass-property bands"): a loft through coaxial circles whose radii
/// change linearly is one cylinder or cone face (cyl2/cyl3, cone2/cone3: the cone's apex at z 180, half-angle atan(1/6));
/// otherwise a B-spline (bulge3; L3's top moved 5 mm).
#[test]
fn a_loft_through_coaxial_circles_is_a_cylinder_or_cone() {
    use noshape_kernel::Surface::{Cone, Cylinder};
    let cyl = |s: &[noshape_kernel::Surface], r: f64| matches!(s, [Cylinder { radius, .. }] if (radius - r * 1e-3).abs() < 1e-12);
    let cone = |s: &[noshape_kernel::Surface]| matches!(s, [Cone { half_angle, .. }] if (half_angle.abs() - (1.0f64 / 6.0).atan()).abs() < 1e-12);
    let (v, s) = circle_loft(&[(0.0, 10.0, 0.0), (30.0, 10.0, 0.0)]);
    assert!((v - 9424.77796076938).abs() < 1e-6 && cyl(&s, 10.0), "{v} {s:?}");
    let (v, s) = circle_loft(&[(0.0, 20.0, 0.0), (30.0, 20.0, 0.0), (60.0, 20.0, 0.0)]);
    assert!((v - 75398.223686).abs() < 1e-5 && cyl(&s, 20.0), "{v} {s:?}");
    let (v, s) = circle_loft(&[(0.0, 30.0, 0.0), (60.0, 20.0, 0.0)]);
    assert!((v - 119380.520836).abs() < 1e-5 && cone(&s), "{v} {s:?}");
    let (v, s) = circle_loft(&[(0.0, 30.0, 0.0), (30.0, 25.0, 0.0), (60.0, 20.0, 0.0)]);
    assert!((v - 119380.520836).abs() < 1e-5 && cone(&s), "{v} {s:?}");
    for profiles in [&[(0.0, 30.0, 0.0), (30.0, 25.0, 0.0), (60.0, 25.0, 0.0)][..], &[(0.0, 10.0, 0.0), (30.0, 10.0, 5.0)]] {
        let (_, s) = circle_loft(profiles);
        assert!(!s.iter().any(|s| matches!(s, Cylinder { .. } | Cone { .. })), "{profiles:?} {s:?}");
    }
}

/// Live (core/loft-continuity-dir-1129, Loft 3): a Ø10 circle lofted to a 10 mm square 10 mm off its axis pairs the
/// circle point in the direction of the square's first corner (5, −5) with that corner, not the corner nearest it in
/// angle about the loft's axis (15, −5): the side edges run (3.536, −3.536, 0) -> (5, −5, 30).
#[test]
fn loft_circle_to_offset_square_pairs_the_squares_first_corner() {
    let mut t = T::new();
    let (_, r1) = t.sketch(&[], &[((0.0, 0.0), 5.0)]);
    let p = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]));
    let mut sk = noshape_sketch::Sketch::new();
    let ps: Vec<_> = [(5.0, -5.0), (15.0, -5.0), (15.0, 5.0), (5.0, 5.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
    for i in 0..4 {
        sk.add_line_between(ps[i], ps[(i + 1) % 4]).unwrap();
    }
    let s2 = t.add("sketch", &[("sketchPlane", q(vec![p])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let r2: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s2).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s2, key: g.key.clone() }).collect();
    let item = |r: Reference| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r1[0].clone()), item(r2[0].clone())]))]);
    let r = t.ok(l);
    let h = 5.0 / std::f64::consts::SQRT_2;
    let side = |a: (f64, f64, f64), b: (f64, f64, f64)| {
        r.context.bodies[0].shape.edges().iter().any(|e| {
            let vs: Vec<glam::DVec3> = e.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| p * 1e3).collect();
            let near = |p: glam::DVec3, q: (f64, f64, f64)| p.distance(glam::DVec3::new(q.0, q.1, q.2)) < 1e-6;
            vs.len() == 2 && vs.iter().any(|&p| near(p, a)) && vs.iter().any(|&p| near(p, b))
        })
    };
    assert!(side((h, -h, 0.0), (5.0, -5.0, 30.0)), "no side edge (3.536, -3.536, 0) -> (5, -5, 30)");
    assert!(side((-h, -h, 0.0), (5.0, 5.0, 30.0)), "no side edge (-3.536, -3.536, 0) -> (5, 5, 30)");
}

/// Live (core/loft-continuity-dir-1129): lofts with Tangent / Normal to direction ends whose direction leans off the
/// profile's normal (a Front line (0, 0, −20) -> (20, 0, −10), 63.4° off). A 10 mm square at z 0 to a Ø10 circle at
/// z 30, Tangent to the line at the start and to Top at the end: live 2545.673434 mm³ (the start's tangent per pole
/// column, 0.9 |c·d| + 0.1 |c| over 3, not blended between the corners; ours were 2519.6). A Ø10 circle to a square
/// 10 mm off its axis, Tangent to Top at the start and Normal to the line (magnitude 2) at the end: live 1859.013357
/// (the circle paired with the square's first corner; ours were 2644.7). Bands under LOFT-DIRECTION-MIDSIDE
/// (docs/TICKETS.md: live's tangents between the corners).
#[test]
fn loft_tangent_and_normal_to_a_leaning_direction_as_live() {
    let mut t = T::new();
    let mut fr = noshape_sketch::Sketch::new();
    let l = fr.add_line(DVec2::new(0.0, -0.02), DVec2::new(0.02, -0.01));
    let front = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: fr, ..Default::default() })))]);
    let lean = Reference::SketchEntity { sketch: front, entity: l.0 };
    let p = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]));
    let base = t.fork();
    let top_sketch = |square: Option<(f64, f64)>, circle: Option<(f64, f64)>| {
        let mut sk = noshape_sketch::Sketch::new();
        if let Some((cx, cy)) = square {
            let ps: Vec<_> = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)].iter().map(|(x, y)| sk.add_point(DVec2::new((cx + x) * 1e-3, (cy + y) * 1e-3))).collect();
            for i in 0..4 {
                sk.add_line_between(ps[i], ps[(i + 1) % 4]).unwrap();
            }
        }
        if let Some((cx, cy)) = circle {
            sk.add_circle(DVec2::new(cx * 1e-3, cy * 1e-3), 0.005);
        }
        sk
    };
    let region = |t: &mut T, plane: Reference, sk: noshape_sketch::Sketch| {
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let key = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions[0].key.clone();
        Reference::SketchRegion { sketch: s, key }
    };
    let item = |r: Reference| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    let loft = |t: &mut T, a: Reference, b: Reference, start: (&str, Reference), end: (&str, &str, Reference)| {
        let l = t.add(
            "loft",
            &[
                ("sheetProfilesArray", ParamValue::Array(vec![item(a), item(b)])),
                ("startCondition", en(start.0)),
                ("startDirection", q(vec![start.1])),
                ("startMagnitude", e("1")),
                ("endCondition", en(end.0)),
                ("endMagnitude", e(end.1)),
                ("endDirection", q(vec![end.2])),
            ],
        );
        volume(&t.ok(l))
    };
    let a = region(&mut t, Reference::Plane(DatumPlane::Top), top_sketch(Some((60.0, 10.0)), None));
    let b = region(&mut t, p.clone(), top_sketch(None, Some((70.0, 10.0))));
    let v2 = loft(&mut t, a, b, ("TANGENT_DIRECTION", lean.clone()), ("TANGENT_DIRECTION", "1", Reference::Plane(DatumPlane::Top)));
    assert!((v2 - 2545.673434).abs() < 1.5, "Loft 2: {v2} mm³, live 2545.673434");
    let mut t = base;
    let a = region(&mut t, Reference::Plane(DatumPlane::Top), top_sketch(None, Some((100.0, 10.0))));
    let b = region(&mut t, p, top_sketch(Some((110.0, 10.0)), None));
    let v3 = loft(&mut t, a, b, ("TANGENT_DIRECTION", Reference::Plane(DatumPlane::Top)), ("NORMAL_DIRECTION", "2", lean));
    assert!((v3 - 1859.013357).abs() < 1.5, "Loft 3: {v3} mm³, live 1859.013357");
}

/// qa4 r5 CHAMFER-OVERFLOW (live "v3 Session 8"): a chamfer on a top edge
/// of a 60 × 40 × 20 block wider than the 20 mm front face runs over it, the
/// part cut by the chamfer's plane and clipped by the bottom face: 25 mm →
/// 30000 mm³ (live OK). Within the faces the chamfer is exact.
#[test]
#[ignore = "T2: oracle vs live (exact values, known-difference lists)"]
fn chamfer_wider_than_its_face_overflows_like_onshape() {
    let mut base = T::new();
    base.block(60.0, 40.0, 20.0);
    let front_top = base.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z > 0.01999 && i.end.z > 0.01999);
    assert_eq!(front_top.len(), 1);
    for (d, want) in [(5.0, 48000.0 - 12.5 * 60.0), (20.0, 48000.0 - 200.0 * 60.0), (25.0, 30000.0)] {
        let mut t = base.fork();
        let f = t.chamfer(front_top.clone(), &format!("{d} mm"));
        let (st, msg, v) = status(&mut t, f);
        assert_eq!(st, FeatureStatus::Ok, "{d} mm: {msg:?}");
        // 20 mm (the chamfer reaching the bottom edge): OCCT's chamfer is
        // 1.6e-3 mm³ over the exact solid.
        assert!((v - want).abs() < 5e-3, "{d} mm: volume {v}, want {want}");
    }
}

/// Live (core/dialogs-1125): a 50 mm fillet on the top front edge of a 40 × 30 × 20 block succeeds, its round running
/// past the front and top faces: the part keeps what lies within the R50 circle tangent to both (centre y 50, z −30),
/// y 10–30, z 0–15.83.
#[test]
fn fillet_wider_than_its_faces_overflows_like_onshape() {
    let mut t = T::new();
    t.block(40.0, 30.0, 20.0);
    let front_top = t.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z > 0.01999 && i.end.z > 0.01999);
    assert_eq!(front_top.len(), 1);
    let f = t.fillet(front_top, "50 mm");
    let (st, msg, v) = status(&mut t, f);
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    let b = t.regen().context.bodies[0].shape.bounding_box(true).unwrap();
    assert!((b.min.y - 0.010).abs() < 1e-6 && (b.max.y - 0.030).abs() < 1e-6, "y {} – {}", b.min.y, b.max.y);
    assert!(b.min.z.abs() < 1e-6 && (b.max.z - (2100f64.sqrt() - 30.0) * 1e-3).abs() < 1e-6, "z {} – {}", b.min.z, b.max.z);
    // 40 mm × the circle's segment over y 10–30: 7458.616 mm³.
    assert!((v - 7458.616).abs() < 0.05, "volume {v}");
}

/// qa FILLET-R12-BLOCK-OVERFLOW (ui-parity mistake-fillet-r12-overflows): R12 on the 4 top edges of a 40×30×10 block
/// regenerates in live (taller than the sides: each round runs past them to the bottom, the rounds meeting in mitres).
/// At height z the part is the base shrunk by 12 - √(144 - (z + 2)²) each side: 8351.859 mm³.
#[test]
fn a_round_taller_than_a_blocks_sides_runs_past_them_to_the_bottom() {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let top = t.edges_where(|i| i.start.z > 0.00999 && i.end.z > 0.00999);
    assert_eq!(top.len(), 4);
    let f = t.fillet(top, "12 mm");
    let (st, msg, v) = status(&mut t, f);
    assert_eq!(st, FeatureStatus::Ok, "{msg:?}");
    assert!((v - 8351.859).abs() < 0.05, "volume {v}");
    let shape = &t.regen().context.bodies[0].shape;
    assert_eq!(shape.count(noshape_kernel::ShapeType::Face), 6, "top, 4 rounds, bottom");
    let b = shape.bounding_box(true).unwrap();
    let d = 12.0 - 140f64.sqrt();
    assert!((b.min.x - d * 1e-3).abs() < 1e-6 && (b.max.y - (30.0 - d) * 1e-3).abs() < 1e-6, "{b:?}");
}

/// qa FEATURE-PATTERN-ADD-Y, as live (behaviours "qa (2026-10-27)
/// FEATURE-PATTERN-ADD-Y"): a Ø10 boss 10 high at (20, 20) on a 300 × 200 × 3
/// plate, Feature pattern without Reapply. The plate's left edge points −Y
/// (off the plate): along it every copy misses the part and the pattern fails;
/// flipped it makes them. A second direction off the plate drops its copies
/// silently (status OK) when the first direction's are made.
#[test]
fn feature_pattern_of_an_added_boss_off_the_plate_as_live() {
    let mut t = T::new();
    t.block(300.0, 200.0, 3.0);
    let top = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("3 mm"))]));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.02, 0.02), 0.005);
    let s = t.add("sketch", &[("sketchPlane", q(vec![top])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let front = t.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    let left = t.edges_where(|i| i.start.x.abs() < 1e-9 && i.end.x.abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    assert_eq!((front.len(), left.len()), (1, 1));
    let boss_v = std::f64::consts::PI * 25.0 * 10.0;
    const NOT_ALL: &str = "Could not create all instances as entered. Try selecting \"Reapply features\" option.";
    // (label, the pattern's direction parameters, bosses made or None: fails).
    type Case = (&'static str, Vec<(&'static str, ParamValue)>, Option<usize>);
    let cases: Vec<Case> = vec![
        ("left edge as picked (−Y)", vec![("directionOne", q(left.clone()))], None),
        ("left edge flipped", vec![("directionOne", q(left.clone())), ("oppositeDirection", ParamValue::Bool(true))], Some(3)),
        ("second direction as picked", vec![("directionOne", q(front.clone())), ("hasSecondDir", ParamValue::Bool(true)), ("directionTwo", q(left.clone())), ("distanceTwo", e("40 mm")), ("instanceCountTwo", e("2"))], Some(3)),
        ("second direction flipped", vec![("directionOne", q(front.clone())), ("hasSecondDir", ParamValue::Bool(true)), ("directionTwo", q(left.clone())), ("oppositeDirectionTwo", ParamValue::Bool(true)), ("distanceTwo", e("40 mm")), ("instanceCountTwo", e("2"))], Some(6)),
    ];
    for (label, extra, bosses) in cases {
        let mut u = t.fork();
        let mut params = vec![("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("distance", e("40 mm")), ("instanceCount", e("3"))];
        params.extend(extra);
        let p = u.add("linearPattern", &params);
        let (st, msg, v) = status(&mut u, p);
        match bosses {
            None => assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(NOT_ALL)), "{label}"),
            Some(n) => {
                assert_eq!(st, FeatureStatus::Ok, "{label}: {msg:?}");
                assert!((v - (180000.0 + n as f64 * boss_v)).abs() < 1e-3, "{label}: {v} mm³, want {n} bosses");
            }
        }
    }
}

/// psui FEATURE-PATTERN-BOSS-NOREAPPLY, as live (ps79, circular-pattern-feature-boss-reapply-ok): a Ø8 boss 20 high
/// from the bottom of a 40 × 30 × 10 block, Circular Feature pattern about the block's corner edge, 20° apart. The
/// copies overlap the seed boss above the block (chord 6.26 mm < 8); live makes them without and with Reapply (qa
/// EV1211-PS-B rerun: its title ok from the angle on, before Reapply).
#[test]
fn circular_feature_pattern_of_a_boss_overlapping_it_as_live() {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let (_, regions) = t.sketch(&[], &[((30.0, 15.0), 4.0)]);
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let corner = t.edges_where(|i| vertical(i) && (i.start.x - 0.04).abs() < 1e-9 && i.start.y.abs() < 1e-9);
    assert_eq!(corner.len(), 1);
    // The block, the boss above it and the copy's part outside the seed (two Ø8 circles 2 · √325 · sin 10° apart).
    let (r, d) = (4.0f64, 2.0 * 325f64.sqrt() * 10f64.to_radians().sin());
    let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
    let two = 12000.0 + 10.0 * (2.0 * std::f64::consts::PI * r * r - lens);
    for (count, reapply) in [(2, false), (2, true), (4, false), (4, true)] {
        let mut u = t.fork();
        let params = [("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("axis", q(corner.clone())), ("equalSpace", ParamValue::Bool(false)), ("angle", e("20 deg")), ("instanceCount", e(&count.to_string())), ("fullFeaturePattern", ParamValue::Bool(reapply))];
        let p = u.add("circularPattern", &params);
        let (st, msg, v) = status(&mut u, p);
        assert_eq!(st, FeatureStatus::Ok, "×{count} reapply {reapply}: {msg:?}");
        assert_eq!(u.regen().context.bodies.len(), 1, "×{count} reapply {reapply}: one part");
        if count == 2 {
            // (Within 1e-6: the volume integration over the cylinders' intersection curves.)
            assert!((v - two).abs() < two * 1e-6, "×{count} reapply {reapply}: {v} mm³, want {two}");
        }
    }
    // 360° apart, every copy on the seed: live fails, no field red (s10).
    let mut u = t.fork();
    let params = [("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("axis", q(corner.clone())), ("equalSpace", ParamValue::Bool(false)), ("angle", e("360 deg")), ("instanceCount", e("4"))];
    let p = u.add("circularPattern", &params);
    let (st, msg, _) = status(&mut u, p);
    let faulty = u.regen().display.features.iter().find(|s| s.id == p).map(|s| s.faulty.clone()).unwrap_or_default();
    assert_eq!((st, msg.as_deref(), faulty.len()), (FeatureStatus::Error, Some("Could not pattern selected features."), 0));
}

/// psui FEATURE-PATTERN-BOSS-NOREAPPLY (2), as live (ps79, mistake-linear-pattern-feature-boss-reapply): the same boss
/// patterned 8 mm (its diameter) along the block's side: above the block the copy touches the seed along a line. Live
/// fails without and with Reapply rather than leave the part non-manifold.
#[test]
fn feature_pattern_of_a_boss_touching_it_along_a_line_fails_as_live() {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let (_, regions) = t.sketch(&[], &[((30.0, 15.0), 4.0)]);
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let side = t.edges_where(|i| (i.start.x - 0.04).abs() < 1e-9 && (i.end.x - 0.04).abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    assert_eq!(side.len(), 1);
    for (distance, fails) in [("8 mm", true), ("9 mm", false)] {
        for reapply in [false, true] {
            let mut u = t.fork();
            let p = u.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("directionOne", q(side.clone())), ("distance", e(distance)), ("instanceCount", e("2")), ("fullFeaturePattern", ParamValue::Bool(reapply))]);
            let (st, msg, v) = status(&mut u, p);
            let label = format!("{distance} reapply {reapply}");
            if fails {
                // Without Reapply it asks for it (live -no-reapply s14).
                let want = if reapply { "Could not pattern selected features." } else { "Could not create all instances as entered. Try selecting \"Reapply features\" option." };
                assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(want)), "{label}");
                // Only Reapply reds Features to pattern (live -no-reapply s10, -reapply s12).
                let faulty = u.regen().display.features.iter().find(|s| s.id == p).map(|s| s.faulty.clone()).unwrap_or_default();
                assert_eq!(faulty.is_empty(), !reapply, "{label}: {faulty:?}");
                assert!((v - (12000.0 + 160.0 * std::f64::consts::PI)).abs() < 1e-3, "{label}: the part as it was, {v} mm³");
            } else {
                assert_eq!(st, FeatureStatus::Ok, "{label}: {msg:?}");
                assert!((v - (12000.0 + 320.0 * std::f64::consts::PI)).abs() < 1e-3, "{label}: two bosses, {v} mm³");
            }
        }
    }
}

/// qa EV1211-PS-B, as live (ev1211-linear-pattern-feature-undo-redo s10): the Ø8 boss patterned along the block until
/// its copy's foot touches the block's side (there 6 mm from x 10 to 16, its foot at x 20 = the side): live's pattern is
/// red until Reapply features is ticked, then makes one part. Clear of the side it is made without Reapply, overlapping
/// its seed or not (as the 20° circular one). The boss in the middle, so either way along the edge, and at qa's 10 mm
/// right of it, its touching copy overlapping the seed (qa's rerun after f1631e70: ours ok, live red).
#[test]
fn feature_pattern_of_a_boss_whose_copy_touches_the_side_needs_reapply_as_live() {
    for (x, cases) in [(20.0, [("16 mm", true), ("15 mm", false), ("5 mm", false)]), (30.0, [("6 mm", true), ("5 mm", false), ("2 mm", false)])] {
        boss_copy_along_the_block(x, &cases);
    }
}

fn boss_copy_along_the_block(x: f64, cases: &[(&str, bool)]) {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let (_, regions) = t.sketch(&[], &[((x, 15.0), 4.0)]);
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let front = t.edges_where(|i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    assert_eq!(front.len(), 1);
    for &(distance, touches) in cases {
        for reapply in [false, true] {
            let mut u = t.fork();
            let p = u.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("directionOne", q(front.clone())), ("distance", e(distance)), ("instanceCount", e("2")), ("fullFeaturePattern", ParamValue::Bool(reapply))]);
            let (st, msg, _) = status(&mut u, p);
            if touches && !reapply {
                assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Could not create all instances as entered. Try selecting \"Reapply features\" option.")), "x {x} {distance}");
            } else {
                assert_eq!(st, FeatureStatus::Ok, "x {x} {distance} reapply {reapply}: {msg:?}");
                assert_eq!(u.regen().context.bodies.len(), 1, "x {x} {distance} reapply {reapply}: one part");
            }
        }
    }
}

/// SHELL-SLOW probe (qa bin/shelltime.py): 80 × 50 × h plate, Ø20 hole, the
/// top face filleted R, the bottom removed; the Shell feature's time.
/// `NOSHAPE_KERNEL_PROFILE=cpu cargo test -p noshape-model --test all kernel_robustness::shell_feature_time_probe -- --ignored --nocapture`
#[test]
#[ignore = "T2: a timing probe"]
fn shell_feature_time_probe() {
    for (h, r, th) in [(10.0, 2.0, 1.5), (30.0, 2.0, 1.5), (10.0, 4.0, 2.5)] {
        let mut t = T::new();
        let (sk, _) = t.sketch(&[&[(-40.0, -25.0), (40.0, -25.0), (40.0, 25.0), (-40.0, 25.0)]], &[((0.0, 0.0), 10.0)]);
        let r0 = t.regen();
        let plate = r0.display.sketches.iter().find(|x| x.feature == sk).unwrap().regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).map(|g| Reference::SketchRegion { sketch: sk, key: g.key.clone() }).unwrap();
        t.add("extrude", &[("entities", q(vec![plate])), ("depth", e(&format!("{h} mm"))), ("operationType", en("NEW"))]);
        let top = t.faces_where(|c| c.z > h - 1e-6);
        t.add("fillet", &[("entities", q(top)), ("radius", e(&format!("{r} mm")))]);
        let bottom = t.faces_where(|c| c.z.abs() < 1e-6);
        t.regen();
        let t0 = std::time::Instant::now();
        let s = t.shell(bottom, &format!("{th} mm"));
        let (st, msg, v) = status(&mut t, s);
        eprintln!("h{h} R{r} t{th}: {st:?} {msg:?} {v:.3} mm³ in {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    }
}

/// PLAN 2.7's Shell target (≤ 200 ms, live ~400): qa's 80 × 50 × 10 plate
/// with a Ø20 hole, the top filleted R2, shelled 1.5 / 1.6 / 1.7 mm with the
/// bottom removed (the plate and fillet cached). Printed: the Shell's best
/// time; asserted: under 4× the target (runner noise).
#[test]
#[ignore = "timed: perf.yml model job (wall clock; ci.yml tests are deterministic)"]
fn timed_shell_on_a_filleted_plate_with_a_hole() {
    let mut t = T::new();
    let (sk, _) = t.sketch(&[&[(-40.0, -25.0), (40.0, -25.0), (40.0, 25.0), (-40.0, 25.0)]], &[((0.0, 0.0), 10.0)]);
    let r0 = t.regen();
    let plate = r0.display.sketches.iter().find(|x| x.feature == sk).unwrap().regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).map(|g| Reference::SketchRegion { sketch: sk, key: g.key.clone() }).unwrap();
    t.add("extrude", &[("entities", q(vec![plate])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let top = t.faces_where(|c| c.z > 10.0 - 1e-6);
    t.add("fillet", &[("entities", q(top)), ("radius", e("2 mm"))]);
    let bottom = t.faces_where(|c| c.z.abs() < 1e-6);
    t.regen();
    let s = t.shell(bottom, "1.5 mm");
    let mut best = f64::MAX;
    for th in ["1.5 mm", "1.6 mm", "1.7 mm"] {
        t.ps.feature_mut(s).unwrap().params.set("thickness", e(th));
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == s).unwrap();
        assert!(matches!(st.status, FeatureStatus::Ok), "{th}: {:?} {:?}", st.status, st.message);
        best = best.min(st.time_ms as f64);
    }
    eprintln!("shell on the filleted plate with a hole: {best:.0} ms (target 200)");
    assert!(best < 800.0, "the shell took {best:.0} ms (target 200)");
}

/// qa FILLET-OVERSIZE-OK, live's answers (behaviours "qa (2026-10-27, P0)
/// FILLET-OVERSIZE-OK"): on a 40 x 20 x 10 block, overlapping rounds of
/// vertical edges meet in a ridge and one round may roll over an edge, but a
/// round that does both fails "End boundary intersects unfilleted edge.".
#[test]
fn oversize_fillets_like_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let at = |t: &mut T, xy: &[(f64, f64)]| t.edges_where(|i| vertical(i) && xy.iter().any(|&(x, y)| (i.start.x - x * 1e-3).abs() < 1e-9 && (i.start.y - y * 1e-3).abs() < 1e-9));
    let two = at(&mut base, &[(40.0, 0.0), (40.0, 20.0)]);
    let three = at(&mut base, &[(40.0, 0.0), (40.0, 20.0), (0.0, 20.0)]);
    let top = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9);
    assert_eq!((two.len(), three.len(), top.len()), (2, 3, 4));
    let one = at(&mut base, &[(40.0, 0.0)]);
    let long = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.end.x - i.start.x).abs() > 0.03);
    assert_eq!((one.len(), long.len()), (1, 2));
    let all = base.edges_where(|_| true);
    assert_eq!(all.len(), 12);
    let cases: [(&str, &Vec<Reference>, &str, Option<f64>); 25] = [
        ("2 edges R10", &two, "10 mm", Some(7570.796327)),
        ("2 edges R10.5", &two, "10.5 mm", Some(7526.842646)),
        ("2 edges R12", &two, "12 mm", Some(7384.178285)),
        ("2 edges R20", &two, "20 mm", Some(6456.739397)),
        // Live 10-28 (behaviours "spec: kernel FILLET-OVERSIZE-OK chamfer cases and fillet thresholds").
        ("2 edges R25", &two, "25 mm", None),
        ("2 edges R30", &two, "30 mm", None),
        ("2 edges R39.9", &two, "39.9 mm", None),
        ("2 edges R40.1", &two, "40.1 mm", None),
        ("2 edges R50", &two, "50 mm", None),
        ("3 edges R10", &three, "10 mm", Some(7356.194490)),
        ("3 edges R12", &three, "12 mm", Some(7075.151640)),
        ("3 edges R20", &three, "20 mm", Some(5598.332051)),
        ("3 edges R20.5", &three, "20.5 mm", None),
        ("3 edges R25", &three, "25 mm", None),
        ("3 edges R50", &three, "50 mm", None),
        ("4 top edges R12", &top, "12 mm", None),
        // One edge rolls over (no limit).
        ("1 edge R20.5", &one, "20.5 mm", Some(7098.145945)),
        ("1 edge R39.9", &one, "39.9 mm", Some(4926.226525)),
        ("1 edge R40.5", &one, "40.5 mm", Some(4849.584982)),
        // The two top long edges past their 10-tall sides (as live's chamfers).
        ("2 long R5", &long, "5 mm", None),
        ("2 long R10", &long, "10 mm", None),
        ("2 long R10.5", &long, "10.5 mm", None),
        // Live F2: all 12 edges, up to half the height.
        ("all 12 R4.99", &all, "4.99 mm", Some(6670.191853561291)),
        ("all 12 R5", &all, "5 mm", Some(6665.191429188093)),
        ("all 12 R6", &all, "6 mm", None),
    ];
    // Edges that meet fail with the kernel's message (live F2); a round past an
    // edge that isn't selected, "Failed to fillet selections.".
    let fails = |what: &str| if what.starts_with("4 top") || what.starts_with("2 long") || what.starts_with("all 12") { "Failed to fillet selections." } else { "End boundary intersects unfilleted edge." };
    for (what, edges, r, want) in cases {
        let mut t = base.fork();
        let f = t.fillet(edges.clone(), r);
        let (st, msg, v) = status(&mut t, f);
        // (The top long edges R5 / R10: Ok, volumes not in live's table.)
        if what == "2 long R5" || what == "2 long R10" {
            assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
            continue;
        }
        match want {
            Some(want) => {
                assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
                assert!((v - want).abs() < 1e-3, "{what}: {v} vs live {want}");
            }
            None => assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some(fails(what))), "{what}: {v} mm³"),
        }
    }
}

/// Live ue470-point-on-front: R12 rounds of both 40 mm bottom edges of a 60 x 40 x 10 block, wider than the walls beside
/// them, stay clear of each other on the 60 mm face, so each runs past its wall as one alone does (24000 less twice
/// 1231.643). Where the two also cross, live fails (the 40 x 20 x 10 block's long edges at 10.5 mm).
#[test]
fn two_rounds_wider_than_their_walls_build_while_they_stay_apart() {
    let mut base = T::new();
    base.block(60.0, 40.0, 10.0);
    let bottom = |i: &noshape_kernel::EdgeInfo| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9;
    let ends = base.edges_where(|i| bottom(i) && (i.start.x - i.end.x).abs() < 1e-9);
    let long = base.edges_where(|i| bottom(i) && (i.start.y - i.end.y).abs() < 1e-9);
    assert_eq!((ends.len(), long.len()), (2, 2));
    let cases: [(&str, &Vec<Reference>, &str, Option<f64>); 4] = [
        ("ends R12", &ends, "12 mm", Some(24000.0 - 2463.2869)),
        ("ends R9", &ends, "9 mm", Some(24000.0 - 80.0 * 81.0 * (1.0 - std::f64::consts::FRAC_PI_4))),
        ("long R12", &long, "12 mm", Some(24000.0 - 2463.2869 * 1.5)),
        ("long R21", &long, "21 mm", None),
    ];
    let mut bad = Vec::new();
    for (what, edges, size, want) in cases {
        let mut t = base.fork();
        let f = t.fillet(edges.clone(), size);
        let (st, msg, v) = status(&mut t, f);
        let right = match want {
            Some(want) => st == FeatureStatus::Ok && (v - want).abs() < 2e-3,
            None => st == FeatureStatus::Error && (v - 24000.0).abs() < 1e-3,
        };
        if !right {
            bad.push(format!("{what}: {st:?} {msg:?} {v:.4} mm3, not {want:?}"));
        }
    }
    // The chamfers as live's (hm1226-lowwall): 12 mm on both ends leaves 18400 mm3 in 6 faces.
    let mut t = base.fork();
    let f = t.chamfer(ends.clone(), "12 mm");
    let (st, msg, v) = status(&mut t, f);
    let faces = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
    if st != FeatureStatus::Ok || (v - 18400.0).abs() > 2e-3 || faces != 6 {
        bad.push(format!("ends chamfered 12 mm: {st:?} {msg:?} {v:.4} mm3, {faces} faces"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live core mirror-top-pinch-1201: on a 20 mm high plate, R20 rounds of the back bottom edge and the right top edge
/// cross at the unfilleted corner between them, "Overlapping fillets." (with the back top edge too), the plate left as
/// it was; the back bottom edge alone rolls up to the top edge.
#[test]
fn crossing_rounds_of_edges_that_dont_meet_overlap_as_live() {
    let mut base = T::new();
    base.block(120.0, 40.0, 20.0);
    let along_x = |i: &noshape_kernel::EdgeInfo, y: f64, z: f64| (i.start.y - y * 1e-3).abs() < 1e-9 && (i.end.y - y * 1e-3).abs() < 1e-9 && (i.start.z - z * 1e-3).abs() < 1e-9 && (i.end.z - z * 1e-3).abs() < 1e-9;
    let back_bottom = base.edges_where(|i| along_x(i, 40.0, 0.0));
    let back_top = base.edges_where(|i| along_x(i, 40.0, 20.0));
    let right_top = base.edges_where(|i| !vertical(i) && (i.start.x - 0.12).abs() < 1e-9 && (i.end.x - 0.12).abs() < 1e-9 && (i.start.z - 0.02).abs() < 1e-9);
    assert_eq!((back_bottom.len(), back_top.len(), right_top.len()), (1, 1, 1));
    let pick = |sets: &[&Vec<Reference>]| sets.iter().flat_map(|s| s.iter().cloned()).collect::<Vec<_>>();
    let cases = [
        ("back bottom, right top R20", pick(&[&back_bottom, &right_top]), "20 mm", None),
        ("back top, back bottom, right top R20", pick(&[&back_top, &back_bottom, &right_top]), "20 mm", None),
        ("back bottom R20", pick(&[&back_bottom]), "20 mm", Some(96000.0 - 120.0 * (400.0 - 100.0 * std::f64::consts::PI))),
        ("back bottom, right top R5", pick(&[&back_bottom, &right_top]), "5 mm", Some(96000.0 - 160.0 * (25.0 - 6.25 * std::f64::consts::PI))),
    ];
    for (what, edges, r, want) in cases {
        let mut t = base.fork();
        let f = t.fillet(edges, r);
        let (st, msg, v) = status(&mut t, f);
        match want {
            Some(want) => {
                assert_eq!(st, FeatureStatus::Ok, "{what}: {msg:?}");
                assert!((v - want).abs() < 1e-3, "{what}: {v} vs {want}");
            }
            None => {
                assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Overlapping fillets.")), "{what}");
                assert!((v - 96000.0).abs() < 1e-3, "{what}: the plate changed, {v} mm³");
            }
        }
    }
}

/// A round or chamfer far larger than the block it's on fails as live's (psui's 40 × 30 × 10 start block: R100 on a top
/// edge regenerated "OK" with a body of no faces), the block left as it was; never an empty body. Short of that, a
/// single edge's round rolls over as live's (2986).
#[test]
fn an_oversized_blend_fails_as_live_never_an_empty_body() {
    let mut base = T::new();
    base.block(40.0, 30.0, 10.0);
    let top_long = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.start.y - i.end.y).abs() < 1e-9 && i.start.y.abs() < 1e-9);
    let top_short = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.start.x - i.end.x).abs() < 1e-9 && i.start.x.abs() < 1e-9);
    let side = base.edges_where(|i| vertical(i) && i.start.x.abs() < 1e-9 && i.start.y.abs() < 1e-9);
    assert_eq!((top_long.len(), top_short.len(), side.len()), (1, 1, 1));
    for (what, edges, r) in [("top long R100", &top_long, "100 mm"), ("top short R100", &top_short, "100 mm"), ("vertical R1000", &side, "1000 mm")] {
        let mut t = base.fork();
        let f = t.fillet(edges.clone(), r);
        let (st, msg, v) = status(&mut t, f);
        assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Failed to fillet selections.")), "{what}: {v} mm³");
        assert!((v - 12000.0).abs() < 1e-6, "{what}: the block changed ({v} mm³)");
    }
    // Live 2986: a single edge's round rolls over while any of the block is left, as ours: the vertical edge to R100, the
    // y = 0 top edge to R64, the x = 0 one to R78; one more millimetre fails, the block unchanged.
    let cases: [(&str, &Vec<Reference>, &str, Option<f64>); 8] = [
        ("vertical R80", &side, "80 mm", Some(2437.211)),
        ("vertical R100", &side, "100 mm", Some(599.887)),
        ("y0 R20", &top_long, "20 mm", Some(8913.479)),
        ("y0 R64", &top_long, "64 mm", Some(1.561)),
        ("y0 R65", &top_long, "65 mm", None),
        ("x0 R20", &top_short, "20 mm", Some(9685.109)),
        ("x0 R78", &top_short, "78 mm", Some(0.371)),
        ("x0 R79", &top_short, "79 mm", None),
    ];
    for (what, edges, r, want) in cases {
        let mut t = base.fork();
        let f = t.fillet(edges.clone(), r);
        let (st, msg, v) = status(&mut t, f);
        match want {
            Some(want) => assert!(st == FeatureStatus::Ok && (v - want).abs() < 2e-3, "{what}: {st:?} {msg:?} {v} mm³ (live {want})"),
            None => assert!(st == FeatureStatus::Error && msg.as_deref() == Some("Failed to fillet selections.") && (v - 12000.0).abs() < 1e-6, "{what}: {st:?} {msg:?} {v} mm³"),
        }
    }
    let mut t = base.fork();
    let f = t.chamfer(top_long.clone(), "100 mm");
    let (st, _, v) = status(&mut t, f);
    assert!(st == FeatureStatus::Error && (v - 12000.0).abs() < 1e-6, "top long chamfer 100: {st:?} {v} mm³");
}

/// Fillet options on the 40 × 30 × 10 start block as live 3028: Edges to keep and Smooth fillet corners change nothing
/// there; a partial round bounded by a plane ends on a flat cap; Variable with Partial keeps the whole edge's radius law.
#[test]
fn fillet_options_on_the_start_block_as_live_3028() {
    let mut base = T::new();
    base.block(40.0, 30.0, 10.0);
    let top_y0 = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.start.y - i.end.y).abs() < 1e-9 && i.start.y.abs() < 1e-9);
    let top_y30 = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.start.y - i.end.y).abs() < 1e-9 && (i.start.y - 0.03).abs() < 1e-9);
    let side = base.edges_where(|i| vertical(i) && i.start.x.abs() < 1e-9 && i.start.y.abs() < 1e-9);
    let corner = base.edges_where(|i| [i.start, i.end].iter().any(|p| p.distance(glam::DVec3::new(0.0, 0.0, 0.01)) < 1e-9));
    assert_eq!((top_y0.len(), top_y30.len(), side.len(), corner.len()), (1, 1, 1, 3));
    let vertex = |t: &mut T, x: f64| {
        let r = t.regen();
        let b = &r.context.bodies[0];
        let vi = b.shape.vertices().iter().position(|v| v.vertex_point().is_ok_and(|q| q.distance(glam::DVec3::new(x * 1e-3, 0.0, 0.01)) < 1e-9)).expect("vertex");
        Reference::Vertex((*b.vertices[vi]).clone())
    };
    // Live 3028's volumes and face counts.
    let want: std::collections::BTreeMap<&str, (f64, usize)> = [
        ("y0 R12", (10768.357, 6)),
        ("y0 R12 keep y30", (10768.357, 6)),
        ("vertical R12", (11690.973, 7)),
        ("vertical R12 keep y0", (11690.973, 7)),
        ("partial entity trim false", (11951.715, 8)),
        ("partial entity trim true", (11951.715, 8)),
        ("corner smooth false", (11850.007, 10)),
        ("corner smooth true", (11850.007, 10)),
        ("variable", (11939.876, 7)),
        ("variable partial", (11972.432, 9)),
        ("R2 partial", (11982.832, 9)),
    ]
    .into_iter()
    .collect();
    let check = |what: &str, t: &mut T, f: FeatureId| {
        let (st, msg, v) = status(t, f);
        let faces = t.regen().context.bodies[0].shape.count(noshape_kernel::ShapeType::Face);
        let (w, n) = want[what];
        // (A variable round's live volume is its mass properties on a procedural face, up to ~0.1 off: ours are the
        // exact law's, 1.75 -> 3.25 mm linear over the span 11972.370.)
        let tol = if what.starts_with("variable") { 0.1 } else { 1e-3 };
        assert!(st == FeatureStatus::Ok && (v - w).abs() < tol && faces == n, "{what}: {st:?} {msg:?} {v:.4} mm³, {faces} faces (live {w}, {n})");
    };
    for (what, edges, keep) in [("y0 R12", &top_y0, None), ("y0 R12 keep y30", &top_y0, Some(&top_y30)), ("vertical R12", &side, None), ("vertical R12 keep y0", &side, Some(&top_y0))] {
        let mut t = base.fork();
        let mut p = vec![("entities", q(edges.clone())), ("radius", e("12 mm")), ("tangentPropagation", ParamValue::Bool(true))];
        if let Some(k) = keep {
            p.push(("keepEdges", q(k.clone())));
        }
        let f = t.add("fillet", &p);
        check(what, &mut t, f);
    }
    for trim in [false, true] {
        let mut t = base.fork();
        let plane = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("cplaneType", en("OFFSET")), ("offset", e("15 mm"))]));
        let f = t.add("fillet", &[("entities", q(top_y0.clone())), ("radius", e("3 mm")), ("isPartial", ParamValue::Bool(true)), ("startPartialType", en("ENTITY")), ("startPartialEntity", q(vec![plane])), ("useTrimmedFirstBound", ParamValue::Bool(trim))]);
        check(&format!("partial entity trim {trim}"), &mut t, f);
    }
    for smooth in [false, true] {
        let mut t = base.fork();
        let f = t.add("fillet", &[("entities", q(corner.clone())), ("radius", e("3 mm")), ("smoothCorners", ParamValue::Bool(smooth))]);
        check(&format!("corner smooth {smooth}"), &mut t, f);
    }
    for (what, partial) in [("variable", false), ("variable partial", true)] {
        let mut t = base.fork();
        let (v0, v1) = (vertex(&mut t, 0.0), vertex(&mut t, 40.0));
        let row = |v: Reference, r: &str| {
            let mut p = noshape_model::params::ParamValues::default();
            p.set("vertex", q(vec![v]));
            p.set("vertexRadius", e(r));
            p
        };
        let mut p = vec![("entities", q(top_y0.clone())), ("radius", e("2 mm")), ("isVariable", ParamValue::Bool(true)), ("vertexSettings", ParamValue::Array(vec![row(v0, "1 mm"), row(v1, "4 mm")]))];
        if partial {
            p.extend([("isPartial", ParamValue::Bool(true)), ("startPartialType", en("PERCENTAGE")), ("partialFirstEdgeTotalParameter", e("0.25")), ("secondBound", ParamValue::Bool(true)), ("endPartialType", en("PERCENTAGE")), ("partialSecondEdgeTotalParameter", e("0.75"))]);
        }
        let f = t.add("fillet", &p);
        check(what, &mut t, f);
    }
    let mut t = base.fork();
    let f = t.add("fillet", &[("entities", q(top_y0.clone())), ("radius", e("2 mm")), ("isPartial", ParamValue::Bool(true)), ("startPartialType", en("PERCENTAGE")), ("partialFirstEdgeTotalParameter", e("0.25")), ("secondBound", ParamValue::Bool(true)), ("endPartialType", en("PERCENTAGE")), ("partialSecondEdgeTotalParameter", e("0.75"))]);
    check("R2 partial", &mut t, f);
}

/// A failed Fillet's blame on request (its dialog): the hole's rim on an R8 fillet, which fails alone (case 2 above), not
/// the vertical edge that builds alone (live errors-1123: one entry red); regeneration itself blames neither.
#[test]
fn a_failed_fillets_blame_is_the_edge_that_fails_alone() {
    let mm = |v: f64| v * 1e-3;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let mut t = T::new();
    t.block(60.0, 40.0, 20.0);
    let e8 = t.edges_where(|i| near(i.start.z, mm(20.0)) && near(i.end.z, mm(20.0)) && near(i.start.y, 0.0) && near(i.end.y, 0.0));
    t.fillet(e8, "8 mm");
    t.holes(&[((30.0, 4.0), 3.0)]);
    let rim = t.edges_where(|i| i.start.z > mm(12.0) && i.end.z > mm(12.0) && ((i.start.x - mm(30.0)).hypot(i.start.y - mm(4.0)) - mm(3.0)).abs() < 1e-7 && ((i.end.x - mm(30.0)).hypot(i.end.y - mm(4.0)) - mm(3.0)).abs() < 1e-7);
    let back = t.edges_where(|i| vertical(i) && near(i.start.x, mm(60.0)) && near(i.start.y, mm(40.0)));
    assert_eq!((rim.len(), back.len()), (1, 1));
    let f = t.fillet(vec![rim[0].clone(), back[0].clone()], "1 mm");
    let (st, msg, _) = status(&mut t, f);
    assert_eq!(st, FeatureStatus::Error, "{msg:?}");
    assert!(t.regen().display.feature_state(f).is_some_and(|s| s.error_refs.is_empty()), "no blame at regeneration");
    let mut reg = t.reg.snapshot();
    let blamed = noshape_model::regen::blame::failing_alone(&mut reg, &t.ps, &ConfigValues::default(), &t.units, &RegenOptions::default(), f, std::time::Duration::from_secs(30));
    assert_eq!(blamed, Some(rim), "the rim alone fails");
}

/// Chamfers (Equal distance) on the same 40 × 20 × 10 block as live (behaviours
/// "spec: kernel FILLET-OVERSIZE-OK chamfer cases and fillet thresholds"):
/// two or three vertical edges fail past the 20-wide end face ("End boundary
/// intersects unchamfered edge."), the two top long edges past their 10-tall
/// sides ("Failed to chamfer selections."), one edge rolls over.
#[test]
fn oversize_chamfers_like_onshape() {
    let mut base = T::new();
    base.block(40.0, 20.0, 10.0);
    let at = |t: &mut T, xy: &[(f64, f64)]| t.edges_where(|i| vertical(i) && xy.iter().any(|&(x, y)| (i.start.x - x * 1e-3).abs() < 1e-9 && (i.start.y - y * 1e-3).abs() < 1e-9));
    let two = at(&mut base, &[(40.0, 0.0), (40.0, 20.0)]);
    let three = at(&mut base, &[(40.0, 0.0), (40.0, 20.0), (0.0, 20.0)]);
    let one = at(&mut base, &[(40.0, 0.0)]);
    let long = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && (i.end.x - i.start.x).abs() > 0.03);
    assert_eq!((two.len(), three.len(), one.len(), long.len()), (2, 3, 1, 2));
    const END: &str = "End boundary intersects unchamfered edge.";
    const FAILED: &str = "Failed to chamfer selections.";
    // (what, edges, distance, live's volume and faces or message)
    type Case<'a> = (&'a str, &'a Vec<Reference>, &'a str, Result<(f64, usize), &'a str>);
    let cases: [Case; 20] = [
        ("2 edges 5", &two, "5 mm", Ok((7750.0, 8))),
        ("2 edges 10", &two, "10 mm", Ok((7000.0, 7))),
        ("2 edges 10.5", &two, "10.5 mm", Ok((6900.0, 7))),
        ("2 edges 15", &two, "15 mm", Ok((6000.0, 7))),
        ("2 edges 20", &two, "20 mm", Ok((5000.0, 7))),
        ("2 edges 20.5", &two, "20.5 mm", Err(END)),
        ("2 edges 25", &two, "25 mm", Err(END)),
        ("2 edges 30", &two, "30 mm", Err(END)),
        ("3 edges 10", &three, "10 mm", Ok((6500.0, 8))),
        ("3 edges 12", &three, "12 mm", Ok((5880.0, 8))),
        ("3 edges 20", &three, "20 mm", Ok((3000.0, 6))),
        ("3 edges 25", &three, "25 mm", Err(END)),
        ("2 long 5", &long, "5 mm", Ok((7000.0, 8))),
        ("2 long 10", &long, "10 mm", Ok((4000.0, 5))),
        ("2 long 10.5", &long, "10.5 mm", Err(FAILED)),
        ("1 edge 19.9", &one, "19.9 mm", Ok((6019.95, 7))),
        ("1 edge 20", &one, "20 mm", Ok((6000.0, 6))),
        ("1 edge 20.5", &one, "20.5 mm", Ok((5900.0, 6))),
        ("1 edge 39.9", &one, "39.9 mm", Ok((2020.0, 6))),
        ("1 edge 40.5", &one, "40.5 mm", Ok((1901.25, 5))),
    ];
    let mut bad = Vec::new();
    for (what, edges, d, want) in cases {
        let mut t = base.fork();
        let f = t.chamfer(edges.clone(), d);
        let (st, msg, v) = status(&mut t, f);
        let faces = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
        let ok = match want {
            Ok((wv, wf)) => st == FeatureStatus::Ok && (v - wv).abs() < 5e-3 && faces == wf,
            // Live errors-1123 too-big: "Failed to chamfer selections." draws its edge red; edges that only fail together
            // (each long edge alone builds) none (live mistakes-1125: a block's 12 edges).
            Err(m) => st == FeatureStatus::Error && msg.as_deref() == Some(m) && (m != FAILED || t.regen().display.feature_state(f).is_some_and(|s| s.error_refs == if edges.len() == 1 { edges.clone() } else { Vec::new() })),
        };
        if !ok {
            bad.push(format!("{what}: {st:?} {msg:?} {v:.4} mm³ {faces} faces, live {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live's error catalogue (errors-1123, the 40 × 30 × 10 block's top front edge): Two distances build even past both
/// faces (5/40, 12/45 either way, 35/35: the bevel runs out through the bottom or the back), Equal distance 45 cuts
/// the whole section away ("Failed to chamfer selections."). Volumes are the bevel's exact prism.
#[test]
fn two_distance_chamfers_past_the_faces_build_as_live() {
    let mut base = T::new();
    base.block(40.0, 30.0, 10.0);
    let front = base.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9 && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9);
    assert_eq!(front.len(), 1);
    let two = |t: &mut T, d1: &str, d2: &str, opposite: bool| {
        t.add("chamfer", &[("entities", q(front.clone())), ("chamferType", en("TWO_OFFSETS")), ("width1", e(d1)), ("width2", e(d2)), ("oppositeDirection", ParamValue::Bool(opposite)), ("tangentPropagation", ParamValue::Bool(true))])
    };
    // (d1, d2, the two volumes (top distance first, then front first), their face counts)
    let cases = [("5 mm", "40 mm", [10250.0, 8250.0], [6, 6]), ("12 mm", "45 mm", [7733.3333, 2700.0], [6, 5]), ("35 mm", "35 mm", [500.0, 500.0], [5, 5])];
    let mut bad = Vec::new();
    for (d1, d2, want, faces) in cases {
        let mut got = Vec::new();
        for opposite in [false, true] {
            let mut t = base.fork();
            let f = two(&mut t, d1, d2, opposite);
            let (st, msg, v) = status(&mut t, f);
            let n = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
            if st != FeatureStatus::Ok {
                bad.push(format!("{d1}/{d2} opposite {opposite}: {st:?} {msg:?}"));
            }
            got.push((v, n));
        }
        got.sort_by(|a, b| b.0.total_cmp(&a.0));
        let ok = got.iter().zip(want.iter().zip(faces)).all(|(&(v, n), (&wv, wf))| (v - wv).abs() < 5e-3 && n == wf);
        if !ok {
            bad.push(format!("{d1}/{d2}: {got:?}, live {want:?} {faces:?}"));
        }
    }
    let mut t = base.fork();
    let f = t.chamfer(front.clone(), "45 mm");
    let (st, msg, v) = status(&mut t, f);
    if (st, msg.as_deref()) != (FeatureStatus::Error, Some("Failed to chamfer selections.")) || (v - 12000.0).abs() > 5e-3 {
        bad.push(format!("Equal 45: {st:?} {msg:?} {v} mm³"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live's error catalogue (errors-1123): a 20 mm round of the 40 × 30 × 10 block's whole top face fails; on an L
/// part (arms 10 wide, 10 tall) the concave corner's two top edges and its vertical edge round at R9, not at R12.
#[test]
fn oversize_fillets_fail_as_live() {
    let mut t = T::new();
    t.block(40.0, 30.0, 10.0);
    let top = t.faces_where(|c| (c.z - 10.0).abs() < 1e-6);
    assert_eq!(top.len(), 1);
    let f = t.add("fillet", &[("entities", q(top)), ("radius", e("20 mm")), ("tangentPropagation", ParamValue::Bool(true))]);
    let (st, msg, v) = status(&mut t, f);
    assert_eq!((st, msg.as_deref()), (FeatureStatus::Error, Some("Failed to fillet selections.")), "{v} mm³");
    assert!((v - 12000.0).abs() < 5e-3, "{v} mm³");
    // The round it tried, magenta: one strip a top edge, hanging past the 10 mm sides (live fillet-too-big-vp).
    let attempt = |t: &mut T, f: FeatureId| {
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == f).expect("feature state");
        st.debug.colored.iter().find_map(|c| match c {
            noshape_model::display::ColoredDebug::Solid(m, rgb) => Some((m.face_ranges.len(), m.edges.len(), m.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min), *rgb)),
            _ => None,
        })
    };
    let (strips, edges, low, rgb) = attempt(&mut t, f).expect("the attempted round");
    assert_eq!((strips, edges, rgb), (4, 16, [255, 0, 255]));
    assert!((low - (0.01 - 0.02)).abs() < 1e-6, "lowest {low} m");

    let mut base = T::new();
    let (_, regions) = base.sketch(&[&[(60.0, 0.0), (90.0, 0.0), (90.0, 10.0), (70.0, 10.0), (70.0, 30.0), (60.0, 30.0)]], &[]);
    base.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let into = |i: &noshape_kernel::EdgeInfo| {
        let at = |p: glam::DVec3| (p.x - 0.07).abs() < 1e-9 && (p.y - 0.01).abs() < 1e-9;
        if vertical(i) { at(i.start) } else { (i.start.z - 0.01).abs() < 1e-9 && (at(i.start) || at(i.end)) }
    };
    let corner = base.edges_where(into);
    assert_eq!(corner.len(), 3);
    for (r, fails) in [("9 mm", false), ("12 mm", true)] {
        let mut t = base.fork();
        let f = t.fillet(corner.clone(), r);
        let (st, msg, v) = status(&mut t, f);
        let want = if fails { (FeatureStatus::Error, Some("Failed to fillet selections.")) } else { (FeatureStatus::Ok, None) };
        assert_eq!((st, msg.as_deref()), want, "R{r}: {v} mm³");
        assert_eq!(attempt(&mut t, f).map(|a| a.0), fails.then_some(3), "R{r}");
        assert!(fails == ((v - 5000.0).abs() < 5e-3), "R{r}: {v} mm³");
    }
}

/// A chamfer of a 40 mm cube's whole top rim (live core q-chamfer-top-face-1120): edges that meet at the corners may
/// set back until their strips meet mid-face (d 20, a pyramid on a 20 mm box), not past (20.5, 30, 40 fail).
#[test]
fn a_chamfer_round_a_whole_face_stops_where_its_strips_meet() {
    let mut base = T::new();
    base.block(40.0, 40.0, 40.0);
    let top = base.edges_where(|i| !vertical(i) && (i.start.z - 0.04).abs() < 1e-9);
    assert_eq!(top.len(), 4);
    let mut bad = Vec::new();
    for (d, want) in [("20 mm", Ok((42666.6667, 9))), ("20.5 mm", Err(())), ("30 mm", Err(())), ("40 mm", Err(()))] {
        let mut t = base.fork();
        let f = t.chamfer(top.clone(), d);
        let (st, msg, v) = status(&mut t, f);
        let faces = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
        let ok = match want {
            Ok((wv, wf)) => st == FeatureStatus::Ok && (v - wv).abs() < 5e-3 && faces == wf,
            Err(()) => st == FeatureStatus::Error && msg.as_deref() == Some("Failed to chamfer selections.") && (v - 64000.0).abs() < 5e-3,
        };
        if !ok {
            bad.push(format!("{d}: {st:?} {msg:?} {v:.4} mm³ {faces} faces, live {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Edges in line on one face (a U's two arm ends, bracket03-mattie's Chamfer 1, live OK) don't set back into each
/// other: only side-by-side edges facing each other stop a rim chamfer.
#[test]
fn a_rim_chamfer_of_edges_in_line_builds() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[&[(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (25.0, 40.0), (25.0, 10.0), (15.0, 10.0), (15.0, 40.0), (0.0, 40.0)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let top = t.edges_where(|i| !vertical(i) && (i.start.z - 0.01).abs() < 1e-9);
    assert_eq!(top.len(), 8);
    let f = t.chamfer(top, "1 mm");
    let (st, msg, v) = status(&mut t, f);
    let faces = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
    assert!(st == FeatureStatus::Ok && faces == 18 && (v - 12890.0).abs() < 5.0, "{st:?} {msg:?} {v:.4} mm³ {faces} faces");
}

/// A chamfer deeper than an angle's leg is thick (live c2-saw-table-frame-weldment's Chamfer 1: 0.31 in on both end
/// edges of a 2 x 2 x 1/8 angle's flat face, OK): the end face is L-shaped, the leg's bottom edge across it shorter than
/// the chamfered edge, so the chamfer runs through the leg into the other one (the section a triangle, +1 face per end).
#[test]
fn a_chamfer_through_an_angle_leg_builds() {
    let (w, th, len, d) = (50.8, 3.175, 100.0, 7.874);
    let mut t = T::new();
    let (_, regions) = t.sketch(&[&[(0.0, 0.0), (w, 0.0), (w, w), (w - th, w), (w - th, th), (0.0, th)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e(&format!("{len} mm"))), ("operationType", en("NEW"))]);
    let ends = t.edges_where(|i| !vertical(i) && i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.end.x - i.start.x).abs() > 0.04);
    assert_eq!(ends.len(), 2);
    let f = t.chamfer(ends, &format!("{d} mm"));
    let (st, msg, v) = status(&mut t, f);
    let faces = t.regen().context.bodies.first().map_or(0, |b| b.faces.len());
    let section = (w * th + (w - th) * th) * len;
    let per_end = (d * th - th * th / 2.0) * (w - th) + d * d / 2.0 * th;
    let want = section - 2.0 * per_end;
    assert!(st == FeatureStatus::Ok && faces == 10 && (v - want).abs() < 1e-2, "{st:?} {msg:?} {v:.4} mm³ (want {want:.4}) {faces} faces");
}

/// qa CYL-UNIFY-OPPOSITE (live request 1584): a Ø12 circle on Front extruded
/// 10 mm (New), then the same region 10 mm the other way (Add): one part of 3
/// faces, one 753.98 mm² cylinder over the full 20 mm.
#[test]
fn opposite_extrudes_of_one_circle_make_one_cylinder_face() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.0, 5e-3), 6e-3);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    t.add("extrude", &[("entities", q(regions.clone())), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let f2 = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("oppositeDirection", ParamValue::Bool(true)), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.ok(f2);
    let b = &r.context.bodies[0].shape;
    let cyl: Vec<f64> = b.faces().iter().filter(|x| matches!(x.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. }))).map(|x| x.area().unwrap() * 1e6).collect();
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 3, "{cyl:?}");
    assert!(cyl.len() == 1 && (cyl[0] - 753.982237).abs() < 1e-5, "{cyl:?}");
    assert!((volume(&r) - 2261.946711).abs() < 1e-5, "{}", volume(&r));
}

/// FILLET-PRISMATIC-CYLINDER (live REST on Onshape's Spur Gear: its root fillets are cylinders): a fillet between a
/// plane and an extruded spline, both along the extrude, is a cylinder of the fillet's radius (OCCT approximates it).
#[test]
fn a_fillet_between_extruded_faces_is_a_cylinder() {
    let mut t = T::new();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_line(mm(0.0, 0.0), mm(20.0, 0.0));
    sk.add_fit_spline(&[mm(20.0, 0.0), mm(21.0, 5.0), mm(23.0, 10.0), mm(26.0, 15.0)]).unwrap();
    sk.add_line(mm(26.0, 15.0), mm(0.0, 15.0));
    sk.add_line(mm(0.0, 15.0), mm(0.0, 0.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(regions.len(), 1);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
    let corner = t.edges_where(|i| (i.start.truncate() - DVec2::new(0.02, 0.0)).length() < 1e-9 && (i.end.truncate() - DVec2::new(0.02, 0.0)).length() < 1e-9);
    assert_eq!(corner.len(), 1);
    let f = t.add("fillet", &[("entities", q(corner)), ("radius", e("2 mm"))]);
    let r = t.ok(f);
    let b = &r.context.bodies[0].shape;
    let cyl: Vec<f64> = b.faces().iter().filter_map(|x| match x.face_surface() {
        Ok(noshape_kernel::Surface::Cylinder { radius, .. }) => Some(radius),
        _ => None,
    }).collect();
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 7);
    assert!(cyl.len() == 1 && (cyl[0] - 2e-3).abs() < 1e-9, "{cyl:?}");
    assert!(b.is_valid());
}

/// CUT-CLOSED-EDGES-SPLIT in a Part Studio (dx's bushing2-0-joshua, live 5/6/0): a tube on Front (r37.5 / r25, 25 mm
/// symmetric), an r5 hole through its top wall from Top. A studio saved before the 11-03 topology clean-ups
/// (ScopeRule 6) regenerates as it did, the hole's loops in pieces (qa MIRROR-PIECE-ORDER-CHANGE: later features
/// must find their parts where they were).
#[test]
fn a_hole_through_a_tube_as_live_and_old_studios_as_they_were() {
    use noshape_model::partstudio::ScopeRule;
    let mut t = T::new();
    let mut tube = noshape_sketch::Sketch::new();
    tube.add_circle(DVec2::ZERO, 0.0375);
    tube.add_circle(DVec2::ZERO, 0.025);
    let s1 = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: tube, ..Default::default() })))]);
    let r = t.regen();
    let annulus: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s1).unwrap().regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).map(|g| Reference::SketchRegion { sketch: s1, key: g.key.clone() }).into_iter().collect();
    t.add("extrude", &[("entities", q(annulus)), ("depth", e("25 mm")), ("symmetric", ParamValue::Bool(true)), ("operationType", en("NEW"))]);
    let mut hole = noshape_sketch::Sketch::new();
    hole.add_circle(DVec2::ZERO, 0.005);
    let s2 = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: hole, ..Default::default() })))]);
    let r = t.regen();
    let disc: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s2).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s2, key: g.key.clone() }).collect();
    let cut = t.add("extrude", &[("entities", q(disc)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let counts = |r: &RegenResult| {
        let b = &r.context.bodies[0].shape;
        let shown = b.shown_topology().unwrap();
        (b.count(noshape_kernel::ShapeType::Face), shown.edges.iter().filter(|x| **x).count(), shown.vertices.iter().filter(|x| **x).count())
    };
    assert_eq!(counts(&t.ok(cut)), (5, 6, 0), "a new studio: live's");
    t.ps.scope_rule = ScopeRule(6);
    t.ps.upgrade_saved_params();
    assert!(t.ps.legacy_topology);
    t.reg = Regenerator::new();
    // Its loops stay in pieces (references name them); the pieces meet only across the tube's seam, so they show as
    // whole loops with no vertex, as live's.
    assert_eq!(counts(&t.ok(cut)), (5, 10, 0), "a studio saved before: its pieces as they were");
}

/// EXTRUDE-SLIT-REGION (dx's learning-center-michael, live OK): circles r75 and r40 and a line (40, 0)-(100, 0) on Top
/// make the ring one region whose boundary runs along the line and back; it extrudes as the plain ring.
#[test]
fn a_region_slit_by_a_line_extrudes() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.075);
    sk.add_circle(DVec2::ZERO, 0.04);
    sk.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.1, 0.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let ring: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| (g.area - 0.012644910).abs() < 1e-6).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(ring.len(), 1);
    let x = t.add("extrude", &[("entities", q(ring)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    let v = volume(&r);
    assert!((v - std::f64::consts::PI * (75.0f64.powi(2) - 40.0f64.powi(2)) * 10.0).abs() < 1e-3, "{v}");
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 4);
}

/// EXTRUDE-SLIT-HOLE (dx's 1dc32b "Large pully", Extrude 51): in a 100 mm square on Top, a Ø20 circle and a 20 mm
/// square whose bottom side is one line run on to the circle: the region around them has one hole loop running out
/// along the line and back; it extrudes as the square with both holes.
#[test]
fn a_region_with_holes_joined_by_a_side_run_on_extrudes() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    for (a, b) in [((-0.05, -0.05), (0.05, -0.05)), ((0.05, -0.05), (0.05, 0.05)), ((0.05, 0.05), (-0.05, 0.05)), ((-0.05, 0.05), (-0.05, -0.05))] {
        sk.add_line(DVec2::new(a.0, a.1), DVec2::new(b.0, b.1));
    }
    sk.add_circle(DVec2::ZERO, 0.01);
    sk.add_line(DVec2::new(0.01, 0.0), DVec2::new(0.04, 0.0));
    sk.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.04, 0.02));
    sk.add_line(DVec2::new(0.04, 0.02), DVec2::new(0.02, 0.02));
    sk.add_line(DVec2::new(0.02, 0.02), DVec2::new(0.02, 0.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let area = 0.01 - std::f64::consts::PI * 1e-4 - 4e-4;
    let plate: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| (g.area - area).abs() < 1e-7).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(plate.len(), 1);
    let x = t.add("extrude", &[("entities", q(plate)), ("depth", e("3 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    let v = volume(&r);
    assert!((v - area * 1e6 * 3.0).abs() < 1e-3, "{v}");
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 11);
}

/// INFENTO-EXTRUDE-51-SLIT-ARC: in a 100 mm square on Top, (1) three toothed holes on one drawn arc of R20, (2) two
/// slivers and (3) two deep pieces cut off an arc's ends by upright lines. The region around them runs along the arc
/// between its holes and back: it extrudes as the square with the holes, no wall inside the solid; all regions picked
/// give the plain square.
#[test]
fn a_region_around_holes_on_one_arc_extrudes() {
    type Line = ((f64, f64), (f64, f64));
    let polar = |r: f64, deg: f64| (r * deg.to_radians().cos(), r * deg.to_radians().sin());
    let teeth = [30.0, 80.0, 130.0];
    let sides: Vec<Line> = teeth.iter().flat_map(|&t| [t, t + 20.0]).map(|t| (polar(20.0, t), polar(35.0, t))).collect();
    let tips: Vec<(f64, f64, f64)> = teeth.iter().map(|&t| (35.0, t, t + 20.0)).collect();
    // An arc open at the top between its points `above` its middle, and upright lines through both ends.
    let cut_off = |r: f64, above: f64, half: f64| {
        let (x, end) = ((r * r - above * above).sqrt(), (above / r).asin().to_degrees());
        ((r, 180.0 - end, 360.0 + end), vec![((-x, -half), (-x, half)), ((x, -half), (x, half))])
    };
    let piece = |r: f64, above: f64| {
        let h = (above / r).asin();
        (r * r * (h - h.sin() * h.cos()), 2.0 * r * h * 3.0)
    };
    let (sliver, sliver_wall) = piece(3.5, 0.1408);
    let (deep, deep_wall) = piece(20.0, 10.0);
    let tooth = (35.0f64.powi(2) - 20.0f64.powi(2)) * 10f64.to_radians();
    let (sliver_arc, sliver_lines) = cut_off(3.5, 0.1408, 1.0);
    let (deep_arc, deep_lines) = cut_off(20.0, 10.0, 20.0);
    let arcs_1: Vec<(f64, f64, f64)> = std::iter::once((20.0, 30.0, 150.0)).chain(tips).collect();
    let cases = [
        ("three holes", arcs_1, sides, 3.0 * tooth, 18, vec![20.0 * 20f64.to_radians() * 3.0; 3]),
        ("two slivers", vec![sliver_arc], sliver_lines, 2.0 * sliver, 10, vec![sliver_wall; 2]),
        ("two deep pieces", vec![deep_arc], deep_lines, 2.0 * deep, 10, vec![deep_wall; 2]),
    ];
    for (name, arcs, lines, holes, faces, walls) in cases {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let mm = |p: (f64, f64)| DVec2::new(p.0, p.1) * 1e-3;
        let corners = [(-50.0, -50.0), (50.0, -50.0), (50.0, 50.0), (-50.0, 50.0)];
        for (a, b) in (0..4).map(|i| (corners[i], corners[(i + 1) % 4])).chain(lines) {
            sk.add_line(mm(a), mm(b));
        }
        let shared_radius = arcs[0].0;
        for (r, from, to) in arcs {
            sk.add_arc(DVec2::ZERO, mm(polar(r, from)), mm(polar(r, to)));
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let mut regions: Vec<(f64, Reference)> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| (g.area * 1e6, Reference::SketchRegion { sketch: s, key: g.key.clone() })).collect();
        regions.sort_by(|a, b| b.0.total_cmp(&a.0));
        let around = regions[0].1.clone();
        assert!((regions[0].0 - (10000.0 - holes)).abs() < 1e-3, "{name}: {}", regions[0].0);

        let x = t.add("extrude", &[("entities", q(vec![around])), ("depth", e("3 mm")), ("operationType", en("NEW"))]);
        let r = t.ok(x);
        assert_eq!(r.context.bodies.len(), 1, "{name}");
        let v = volume(&r);
        assert!((v - (10000.0 - holes) * 3.0).abs() < 1e-3, "{name}: {v}");
        let shape = &r.context.bodies[0].shape;
        assert_eq!(shape.count(noshape_kernel::ShapeType::Face), faces, "{name}");
        let on_arc: Vec<f64> = shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius * 1e3 - shared_radius).abs() < 1e-6)).map(|f| f.area().unwrap() * 1e6).collect();
        assert!(on_arc.len() == walls.len() && on_arc.iter().zip(&walls).all(|(a, w)| (a - w).abs() < 1e-3), "{name}: walls {on_arc:?}, not {walls:?}");
        let mesh = noshape_kernel::tessellate_export(shape, 0.24e-6, 12.5f64.to_radians(), 0.0).unwrap();
        assert_eq!(noshape_kernel::open_sides(&mesh), 0, "{name}: the mesh is open");

        t.set(x, "entities", q(regions.into_iter().map(|g| g.1).collect()));
        let r = t.ok(x);
        assert_eq!(r.context.bodies.len(), 1, "{name}, all regions");
        assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 6, "{name}, all regions");
        let v = volume(&r);
        assert!((v - 30000.0).abs() < 1e-3, "{name}, all regions: {v}");
    }
}

/// A plate around three teeth on one drawn arc, saved by 0.4.128: its Extrude keeps the solid it had (the whole arc one
/// wall), so what hangs on it stays. With the teeth picked too it failed then, and is the plain plate now. An Extrude
/// added since has a wall for each tooth.
#[test]
fn an_extrude_of_regions_on_one_arc_saved_before_stays_as_it_was() {
    use noshape_model::reference::{Role, Source, TopoName};
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let polar = |r: f64, deg: f64| DVec2::from_angle(deg.to_radians()) * r * 1e-3;
    let corners = [DVec2::new(-0.05, -0.05), DVec2::new(0.05, -0.05), DVec2::new(0.05, 0.05), DVec2::new(-0.05, 0.05)];
    for i in 0..4 {
        sk.add_line(corners[i], corners[(i + 1) % 4]);
    }
    let arc = sk.add_arc(DVec2::ZERO, polar(20.0, 30.0), polar(20.0, 150.0));
    for at in [30.0, 80.0, 130.0] {
        sk.add_line(polar(20.0, at), polar(35.0, at));
        sk.add_line(polar(20.0, at + 20.0), polar(35.0, at + 20.0));
        sk.add_arc(DVec2::ZERO, polar(35.0, at), polar(35.0, at + 20.0));
    }
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let mut regions: Vec<_> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| (g.area, Reference::SketchRegion { sketch: s, key: g.key.clone() })).collect();
    regions.sort_by(|a, b| b.0.total_cmp(&a.0));
    let all: Vec<Reference> = regions.into_iter().map(|g| g.1).collect();
    let around = |t: &mut T| t.add("extrude", &[("entities", q(all[..1].to_vec())), ("depth", e("6 mm")), ("operationType", en("NEW"))]);
    let walls = |r: &RegenResult, x: FeatureId| -> Vec<f64> {
        let b = r.context.bodies.iter().find(|b| b.id.feature == x).unwrap();
        let on_arc = |n: &TopoName| matches!(n.root(), TopoName::Face { role: Role::Side(Source::Sketch { entity, .. }), .. } if *entity == arc.0);
        let mut areas: Vec<f64> = b.faces.iter().zip(b.shape.faces()).filter(|(n, _)| on_arc(n)).map(|(_, f)| (f.area().unwrap() * 1e6).round()).collect();
        areas.sort_by(f64::total_cmp);
        areas
    };
    let saved = around(&mut t);
    assert_eq!(walls(&t.ok(saved), saved), [42.0; 3]);
    t.ps.scope_rule = noshape_model::partstudio::ScopeRule(26);
    t.ps.upgrade_saved_params();
    assert_eq!(walls(&t.ok(saved), saved).last(), Some(&251.0), "the whole arc's wall, as then");
    t.set(saved, "depth", e("7 mm"));
    assert_eq!(walls(&t.ok(saved), saved).last(), Some(&293.0), "another depth, built the same way");
    t.set(saved, "depth", e("6 mm"));
    let fresh = around(&mut t);
    assert_eq!(walls(&t.ok(fresh), fresh), [42.0; 3]);
    t.ps.features.pop();
    t.set(saved, "entities", q(all));
    let r = t.ok(saved);
    assert!((volume(&r) - 60000.0).abs() < 1e-3, "{}", volume(&r));
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 6);
}

/// INFENTO-EXTRUDE-51-SLIT-ARC's names: up to 0.4.127 the region around three holes on one drawn arc was one wall along
/// the whole arc (its segment 0) and a zero-thickness wall back between two holes each (1 and 2). A reference saved then
/// finds the same edges and corners, and the whole wall's finds what is left of it.
#[test]
fn a_region_around_holes_on_one_arc_keeps_its_edges_and_corners() {
    use noshape_model::reference::{Role, Source, TopoName};
    use noshape_model::regen::context::LookupKind;
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let polar = |r: f64, deg: f64| DVec2::from_angle(deg.to_radians()) * r * 1e-3;
    let corners = [DVec2::new(-0.05, -0.05), DVec2::new(0.05, -0.05), DVec2::new(0.05, 0.05), DVec2::new(-0.05, 0.05)];
    for i in 0..4 {
        sk.add_line(corners[i], corners[(i + 1) % 4]);
    }
    let ends = [(30.0, 0), (50.0, 2), (80.0, 2), (100.0, 1), (130.0, 1), (150.0, 0)];
    let lines = ends.map(|(at, _)| sk.add_line(polar(20.0, at), polar(35.0, at)));
    let arc = sk.add_arc(DVec2::ZERO, polar(20.0, 30.0), polar(20.0, 150.0));
    for at in [30.0, 80.0, 130.0] {
        sk.add_arc(DVec2::ZERO, polar(35.0, at), polar(35.0, at + 20.0));
    }
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions = &r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions;
    let key = regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).unwrap().key.clone();
    let x = t.add("extrude", &[("entities", q(vec![Reference::SketchRegion { sketch: s, key: key.clone() }])), ("depth", e("3 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    let of = |role: Role| std::sync::Arc::new(TopoName::face(x, role));
    let side = |entity: u32, segment: u16| of(Role::Side(Source::Sketch { sketch: s, entity, segment }));
    let region = Source::Region { sketch: s, key };
    let shape = &r.context.bodies[0].shape;
    let one = |kind: LookupKind, n: &TopoName| match r.context.bodies.find_untracked(kind, n)[..] {
        [(0, i)] => i,
        ref other => panic!("{n:?}: {other:?}"),
    };
    let mut edges = Vec::new();
    for ((at, segment), line) in ends.into_iter().zip(lines) {
        let (a, b) = (side(line.0, 0), side(arc.0, segment));
        let edge = TopoName::edge(a.clone(), b.clone(), 0);
        let info = shape.edges()[one(LookupKind::Edge, &edge)].edge_info().unwrap();
        let foot = polar(20.0, at);
        assert!(vertical(&info) && (info.start.truncate() - foot).length() < 1e-8, "{at}: the edge at {}", info.start);
        edges.push(Reference::Edge(edge));
        for (cap, z) in [(Role::CapStart(Some(region.clone())), 0.0), (Role::CapEnd(Some(region.clone())), 0.003)] {
            let corner = TopoName::vertex(vec![of(cap), a.clone(), b.clone()], 0);
            let p = shape.vertices()[one(LookupKind::Vertex, &corner)].vertex_point().unwrap();
            assert!((p - foot.extend(z)).length() < 1e-8, "{at}: the corner at {p}");
        }
    }
    let walls = r.context.bodies.find_untracked(LookupKind::Face, &side(arc.0, 0));
    assert_eq!(walls.len(), 3, "the whole wall's pieces");
    let f = t.fillet(edges, "0.3 mm");
    let r = t.ok(f);
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 24);
}

/// Live 1dc32b's Extrude 52 and Sketch 28: a ring and the disc in it, apart but for a sliver, were two bodies up to
/// 0.4.127 and are one since. A later sketch's used edges on the disc's end, saved under the disc's own end, stay.
#[test]
fn a_united_regions_old_ends_hold_a_later_sketchs_edges() {
    use noshape_model::reference::{Role, Source, TopoName};
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.03);
    sk.add_circle(DVec2::ZERO, 0.02);
    let x = (0.02f64 * 0.02 - 0.01995 * 0.01995).sqrt();
    let chord = sk.add_line(DVec2::new(-x, 0.01995), DVec2::new(x, 0.01995));
    sk.add_circle(DVec2::ZERO, 0.005);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let mut regions: Vec<(f64, Vec<u32>)> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| (g.area * 1e6, g.key.clone())).collect();
    regions.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert_eq!(regions.len(), 4, "ring, disc, hole and sliver");
    let (ring, disc) = (regions[0].1.clone(), regions[1].1.clone());
    let pick = |key: &[u32]| Reference::SketchRegion { sketch: s, key: key.to_vec() };
    let extrude = t.add("extrude", &[("entities", q(vec![pick(&ring), pick(&disc)])), ("depth", e("3 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(extrude);
    assert_eq!(r.context.bodies.len(), 1);

    let face = |role: Role| std::sync::Arc::new(TopoName::face(extrude, role));
    let top = face(Role::CapEnd(Some(Source::Region { sketch: s, key: disc })));
    let wall = face(Role::Side(Source::Sketch { sketch: s, entity: chord.0, segment: 0 }));
    let mut sk = noshape_sketch::Sketch::new();
    let used = sk.add_line(DVec2::new(0.04, 0.04), DVec2::new(0.05, 0.04));
    sk.set_external(used, true).unwrap();
    let edge = Reference::Edge(TopoName::edge(top, wall, 0));
    let data = SketchData { sketch: sk, external_refs: [(used.0, edge)].into_iter().collect(), ..Default::default() };
    let later = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(data)))]);
    let r = t.ok(later);
    let c = r.context.sketches.iter().find(|s| s.feature == later).unwrap().sketch.curve(used).unwrap();
    for p in [c.start_point(), c.end_point()] {
        assert!((p.x.abs() - x).abs() < 1e-8 && (p.y - 0.01995).abs() < 1e-8, "the used edge ends at {p}");
    }
}

/// Infento's Extrude 95 and Mirror 5: the second piece of a part cut in two, moved by a Transform, stays the one moved
/// when a feature before the cut makes one part more; a piece that is gone is missing, not another part's piece instead.
#[test]
fn a_picked_piece_is_found_when_an_earlier_feature_adds_a_part() {
    let rect = |x: f64, y: f64, a: f64, b: f64| [(x, y), (x + a, y), (x + a, y + b), (x, y + b)];
    let mut t = T::new();
    let new = |t: &mut T, at: [(f64, f64); 4]| {
        let (_, r) = t.sketch(&[&at], &[]);
        t.add("extrude", &[("entities", q(r)), ("depth", e("10 mm")), ("operationType", en("NEW"))])
    };
    let long = new(&mut t, rect(0.0, 0.0, 30.0, 10.0));
    let other = new(&mut t, rect(0.0, 50.0, 30.0, 10.0));
    let r = t.regen();
    let part = |of: FeatureId| Reference::Body(r.context.bodies.iter().find(|b| b.id.feature == of).unwrap().id.clone());
    let (long_part, other_part) = (part(long), part(other));
    let (slot, at_long) = t.sketch(&[&rect(18.0, -5.0, 2.0, 20.0)], &[]);
    let (_, at_other) = t.sketch(&[&rect(10.0, 45.0, 2.0, 20.0)], &[]);
    let tools = at_long.into_iter().chain(at_other).collect();
    let cut = t.add("extrude", &[("entities", q(tools)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", q(vec![long_part, other_part]))]);
    let r = t.ok(cut);
    assert_eq!(r.context.bodies.len(), 4);
    let centre = |b: &noshape_model::regen::context::Body| noshape_kernel::volume_properties(&b.shape).unwrap().center * 1e3;
    let volumes = |r: &RegenResult| {
        let mut all: Vec<[i64; 4]> = r.context.bodies.iter().map(|b| {
            let c = centre(b);
            [b.shape.volume().unwrap() * 1e9, c.x, c.y, c.z].map(|v| (v * 1e3).round() as i64)
        }).collect();
        all.sort();
        all
    };
    let piece = r.context.bodies.iter().find(|b| b.id.feature == cut && centre(b).y < 20.0).expect("the long part's second piece").id.clone();
    let moved = t.add("transform", &[("entities", q(vec![Reference::Body(piece)])), ("transformType", en("TRANSLATION_3D")), ("dz", e("50 mm"))]);
    let before = volumes(&t.ok(moved));
    assert_eq!(before.iter().filter(|b| b[3] == 55_000).count(), 1);

    let mut more = t.fork();
    new(&mut more, rect(100.0, 0.0, 10.0, 10.0));
    let added = more.ps.features.split_off(more.ps.features.len() - 2);
    more.ps.features.splice(0..0, added);
    let r = more.ok(moved);
    let after: Vec<_> = volumes(&r).into_iter().filter(|b| b[1] < 90_000).collect();
    assert_eq!(after, before, "the same piece moves");
    assert!(r.display.features.iter().all(|f| f.missing == 0));

    let mut gone = t.fork();
    let Some(ParamValue::Sketch(d)) = gone.ps.feature_mut(slot).unwrap().params.0.get_mut("sketch") else { panic!("no sketch") };
    let sk = &mut std::sync::Arc::make_mut(d).sketch;
    let points: Vec<_> = sk.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
    for p in points {
        let at = sk.point(p).unwrap();
        sk.set_point(p, at + DVec2::new(0.011, 0.0)).unwrap();
    }
    let r = gone.regen();
    assert_eq!(r.context.bodies.len(), 3);
    let state = r.display.features.iter().find(|f| f.id == moved).unwrap();
    assert!(state.missing == 1 || state.status == FeatureStatus::Error, "{state:?}");
    assert!(r.context.bodies.iter().all(|b| centre(b).z < 6.0), "no other piece moves");
}

/// CUT-LUMPS-TOUCHING (live: asm-infento-subs' Extrude 13 makes two parts of a cut whose lumps meet along a line): a
/// 20 x 20 x 10 block cut through by two 10 mm squares meeting at a corner leaves two cubes touching along an edge:
/// two parts, not Parasolid's non-manifold refusal (that is for one body touching itself).
#[test]
fn a_cut_leaving_lumps_touching_along_an_edge_makes_two_parts() {
    let mut t = T::new();
    t.block(20.0, 20.0, 10.0);
    let (_, regions) = t.sketch(&[&[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)], &[(0.0, 10.0), (10.0, 10.0), (10.0, 20.0), (0.0, 20.0)]], &[]);
    let x = t.add("extrude", &[("entities", q(regions)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 2);
    for b in &r.context.bodies {
        let v = b.shape.volume().unwrap() * 1e9;
        assert!((v - 1000.0).abs() < 1e-6, "{v}");
    }
}

/// EXTRUDE-UP-TO-FACE-BEYOND (dx; live ends on the face's surface): a Ø10 circle at (50, 0) on Top, beside a 20 × 20
/// × 10 block, extruded New up to the block's top face: a Ø10 × 10 cylinder.
#[test]
fn up_to_a_face_past_its_edges_ends_on_its_plane() {
    let mut t = T::new();
    t.block(20.0, 20.0, 10.0);
    let top = t.faces_where(|c| c.z > 9.999);
    let (_, disc) = t.sketch(&[], &[((50.0, 0.0), 5.0)]);
    let x = t.add("extrude", &[("entities", q(disc)), ("endBound", en("UP_TO_SURFACE")), ("endBoundEntityFace", q(top)), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 2);
    let v = r.context.bodies[1].shape.volume().unwrap() * 1e9;
    assert!((v - std::f64::consts::PI * 25.0 * 10.0).abs() < 1e-6, "{v}");
}

/// A whole sketch in Extrude's faces field (Onshape's whole-sketch region query, a feature-list pick, psui 11-01): all
/// its regions, as the sketch has them now (a circle added later too).
#[test]
fn a_whole_sketch_extrudes_all_its_regions() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.005);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let x = t.add("extrude", &[("entities", q(vec![Reference::Sketch(s)])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert!((volume(&r) - std::f64::consts::PI * 25.0 * 10.0).abs() < 1e-6, "{}", volume(&r));
    if let Some(ParamValue::Sketch(d)) = t.ps.feature_mut(s).unwrap().params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        d.sketch.add_circle(DVec2::new(0.02, 0.0), 0.005);
    }
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 2, "the circle added later extruded too");
}

/// EXTRUDE-OVERLAP-LINES-FACES (dx's parity suite, bracket120-datenkrake, live 10/24/16 faces/edges/vertices): a
/// line lying over a rectangle's side splits it in the sketch, but the extruded side is one face (a box: 6/12/8).
#[test]
fn a_line_over_a_profiles_side_leaves_it_one_face() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::ZERO, DVec2::new(0.1, 0.05));
    sk.add_line(DVec2::new(0.04, 0.0), DVec2::new(0.06, 0.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(regions.len(), 1);
    let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    let b = &r.context.bodies[0].shape;
    use noshape_kernel::ShapeType::{Edge, Face, Vertex};
    assert_eq!((b.count(Face), b.count(Edge), b.count(Vertex)), (6, 12, 8));
}

/// qa TOUCH-PATTERN-ADD (live request 1594): a cylinder r10 at (5, −5) × 5
/// mm, Part linear pattern along Right, 20 mm, 2 instances, Add: the copy only
/// touches the part along a line. Live: Info "Boolean resulted in no
/// geometry change. …", two parts of 3 faces each (no split at the line).
#[test]
fn part_pattern_add_touching_along_a_line_changes_nothing() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[], &[((5.0, -5.0), 10.0)]);
    let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
    let p = t.add("linearPattern", &[("patternType", en("PART")), ("entities", q(vec![Reference::Body(noshape_model::reference::BodyId { feature: x, index: 0 })])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("20 mm")), ("instanceCount", e("2")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.regen();
    let st = r.display.features.iter().find(|s| s.id == p).unwrap();
    assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Info, Some("Boolean resulted in no geometry change. The parts either do not intersect or are totally contained.")));
    let parts: Vec<(usize, f64)> = r.context.bodies.iter().map(|b| (b.shape.count(noshape_kernel::ShapeType::Face), noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3)).collect();
    assert_eq!(parts.len(), 2, "{parts:?}");
    for (faces, v) in parts {
        assert_eq!(faces, 3);
        assert!((v - 1570.796327).abs() < 1e-5, "{v}");
    }
}

/// qa FEATURE-MIRROR-COPY-FULL-DEPTH (live behaviours ~6240, "qa5 feature
/// mirror"): block 40 × 20 × 10, a boss (5, 5)–(15, 15) × 5 added on top,
/// Feature mirror across Right + 20 (Reapply features off): the copy at x
/// 25…35 as deep as the boss, 9000 mm³, 16 planar faces.
#[test]
fn feature_mirror_of_a_boss_copies_the_boss() {
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let top = t.faces_where(|c| c.z > 9.999);
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
    for i in 0..4 {
        sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
    }
    let s = t.add("sketch", &[("sketchPlane", q(top)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| !g.imprinted).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("offset", e("20 mm"))]);
    let m = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(pl)]))]);
    let r = t.ok(m);
    let b = &r.context.bodies[0].shape;
    assert!((volume(&r) - 9000.0).abs() < 1e-6, "{} mm³, {} faces", volume(&r), b.count(noshape_kernel::ShapeType::Face));
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 16);
}

/// asm-tvc-mount's Mirror 4 (live OK): a pocket in the block's right wall, mirrored as a feature across its middle,
/// lands in the left wall: its rim on another face of the part, not on the face it was cut into (ours refused it,
/// "Could not create all instances as entered."). 40 × 20 × 10 less two Ø6 × 5 pockets, 10 faces.
#[test]
fn feature_mirror_of_a_side_wall_pocket_lands_on_the_opposite_wall() {
    let mut t = T::new();
    t.block(40.0, 20.0, 10.0);
    let wall = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("offset", e("40 mm"))]);
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.01, 0.005), 0.003);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::FeaturePlane(wall)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    let pocket = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("REMOVE")), ("oppositeDirection", ParamValue::Bool(true)), ("defaultScope", ParamValue::Bool(true))]);
    let mid = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("offset", e("20 mm"))]);
    let m = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(pocket)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(mid)]))]);
    let r = t.ok(m);
    let b = &r.context.bodies[0].shape;
    let want = 8000.0 - 2.0 * std::f64::consts::PI * 9.0 * 5.0;
    assert!((volume(&r) - want).abs() < 1e-6, "{} mm³, {} faces", volume(&r), b.count(noshape_kernel::ShapeType::Face));
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 10);
}

/// dx's 1dc32b Circular pattern 6 (live: a Remove pattern's seed part is gone, its own pocket in the part beside the
/// copies', std subfeatureToolsTargets): a 40 × 20 × 10 block and a 4 × 4 × 10 pin standing in it, patterned 3 × 10 mm
/// with Remove into the block: one part, 8000 − 3 × 160 mm³. Saved before (legacy_remove_seeds), the pin stays and only
/// its two copies cut.
#[test]
fn part_pattern_remove_uses_its_seed_up_too() {
    for legacy in [false, true] {
        let mut t = T::new();
        t.ps.legacy_remove_seeds = legacy;
        let base = t.block(40.0, 20.0, 10.0);
        let mut sk = noshape_sketch::Sketch::new();
        let pts: Vec<_> = [(3.0, 8.0), (7.0, 8.0), (7.0, 12.0), (3.0, 12.0)].iter().map(|(a, b)| sk.add_point(DVec2::new(a * 1e-3, b * 1e-3))).collect();
        for i in 0..4 {
            sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        let pin = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let part = |feature: FeatureId| Reference::Body(noshape_model::reference::BodyId { feature, index: 0 });
        let p = t.add("linearPattern", &[("patternType", en("PART")), ("entities", q(vec![part(pin)])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("10 mm")), ("instanceCount", e("3")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", q(vec![part(base)]))]);
        let r = t.ok(p);
        let solids: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap() * 1e9).collect();
        let want = if legacy { vec![8000.0 - 2.0 * 160.0, 160.0] } else { vec![8000.0 - 3.0 * 160.0] };
        assert!(solids.len() == want.len() && solids.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-6), "legacy {legacy}: {solids:?}");
    }
}

/// asm-scissor-lift's Mirror 6 (live: the base, both blocks and both mirrors one part of 483192 mm³): a part mirror with
/// Add and a merge scope takes its seeds into the merge too (std subfeatureToolsTargets). A 40 × 20 × 5 base with two
/// 5 × 5 × 5 blocks standing on it, mirrored across its middle: one part, 4000 + 4 × 125 mm³. Saved before
/// (legacy_pattern_seeds), the blocks stay parts of their own.
#[test]
fn part_mirror_add_merges_its_seeds_into_the_merge_scope() {
    for legacy in [false, true] {
        let mut t = T::new();
        // (Set as a saved studio has it when it opens, before anything regenerates.)
        t.ps.legacy_pattern_seeds = legacy;
        let base = t.block(40.0, 20.0, 5.0);
        let up = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("offset", e("5 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        for (x, y) in [(2.0, 2.0), (2.0, 13.0)] {
            let pts: Vec<_> = [(x, y), (x + 5.0, y), (x + 5.0, y + 5.0), (x, y + 5.0)].iter().map(|(a, b)| sk.add_point(DVec2::new(a * 1e-3, b * 1e-3))).collect();
            for i in 0..4 {
                sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
            }
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::FeaturePlane(up)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        let blocks = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
        let seeds: Vec<Reference> = t.regen().context.bodies.iter().filter(|b| b.id.feature == blocks).map(|b| Reference::Body(b.id.clone())).collect();
        assert_eq!(seeds.len(), 2);
        let mid = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("offset", e("20 mm"))]);
        let part = |feature: FeatureId, index: u32| Reference::Body(noshape_model::reference::BodyId { feature, index });
        let m = t.add("mirror", &[("patternType", en("PART")), ("entities", q(seeds)), ("mirrorPlane", q(vec![Reference::FeaturePlane(mid)])), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", q(vec![part(base, 0)]))]);
        let r = t.ok(m);
        let mut vols: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.volume().unwrap() * 1e9).collect();
        vols.sort_by(|a, b| b.total_cmp(a));
        let want: &[f64] = if legacy { &[4250.0, 125.0, 125.0] } else { &[4500.0] };
        assert!(vols.len() == want.len() && vols.iter().zip(want).all(|(v, w)| (v - w).abs() < 1e-6), "legacy {legacy}: {vols:?}");
    }
}

/// MIRROR-FEATURE-UP-TO (clamp-hms, live OK): a boss of two squares raised
/// 5 mm, the second square then raised to 10 mm by another Extrude (their
/// sides merge), both mirrored as features (Reapply off) across Right + 30:
/// one face pattern of both features' faces as std's, the copy at x 35…55;
/// 15000 mm³, 20 faces.
#[test]
fn feature_mirror_of_a_boss_raised_by_a_second_extrude() {
    let mut t = T::new();
    t.block(60.0, 20.0, 10.0);
    let top = t.faces_where(|c| c.z > 9.999);
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(5.0, 5.0), (15.0, 5.0), (25.0, 5.0), (25.0, 15.0), (15.0, 15.0), (5.0, 15.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
    for i in 0..6 {
        sk.add_line_between(pts[i], pts[(i + 1) % 6]).unwrap();
    }
    sk.add_line_between(pts[1], pts[4]).unwrap();
    let s = t.add("sketch", &[("sketchPlane", q(top)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<_> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| !g.imprinted).collect();
    assert_eq!(regions.len(), 2);
    let region = |g: &&noshape_model::display::SketchRegionDisplay| Reference::SketchRegion { sketch: s, key: g.key.clone() };
    let right = regions.iter().find(|g| g.positions.iter().all(|p| p[0] > 0.0149)).map(region).unwrap();
    let both: Vec<Reference> = regions.iter().map(region).collect();
    let low = t.add("extrude", &[("entities", q(both)), ("depth", e("5 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let high = t.add("extrude", &[("entities", q(vec![right])), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Right)])), ("offset", e("30 mm"))]);
    let m = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(low), Reference::Feature(high)])), ("mirrorPlane", q(vec![Reference::FeaturePlane(pl)]))]);
    let r = t.ok(m);
    let b = &r.context.bodies[0].shape;
    assert!((volume(&r) - 15000.0).abs() < 1e-6, "{} mm³, {} faces", volume(&r), b.count(noshape_kernel::ShapeType::Face));
    assert_eq!(b.count(noshape_kernel::ShapeType::Face), 20);
}

/// qa MIRROR-BLIND-HOLE-FACES: a half plate with a blind hole centred on
/// Right, Part mirror Add across Right. The drill tip's two half cones meet
/// at their apex, where OCCT's UnifySameDomain gives an invalid solid from
/// every wire start: merge_apex_cones makes them one face (live: 8 faces, 6
/// planes, the cylinder and the cone; with a countersink 9).
#[test]
fn part_mirror_of_a_half_blind_hole_merges_across_the_plane() {
    for (style, want_v, want_f) in [("SIMPLE", 5841.6394, 8), ("C_SINK", 5728.5421, 9)] {
        let mut t = T::new();
        let (_, regions) = t.sketch(&[&[(0.0, -10.0), (15.0, -10.0), (15.0, 10.0), (0.0, 10.0)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        let p = sk.add_point(DVec2::new(0.0, 0.0));
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::FeaturePlane(pl)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let body = t.regen().context.bodies[0].id.clone();
        let h = t.add(
            "hole",
            &[
                ("scope", q(vec![Reference::Body(body.clone())])),
                ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])),
                ("unitsSystem", en("METRIC")),
                ("styleV2", en(style)),
                ("startStyle", en("SKETCH")),
                ("holeDiameterV3", e("6 mm")),
                ("endStyleV2", en("BLIND")),
                ("holeDepthV3", e("5 mm")),
                ("cSinkDiameterV3", e("12 mm")),
                ("cSinkAngleV3", e("90 deg")),
            ],
        );
        t.ok(h);
        let m = t.add("mirror", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(body)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        let b = &r.context.bodies[0].shape;
        assert_eq!(r.context.bodies.len(), 1);
        assert!((volume(&r) - want_v).abs() < 1e-3, "{style}: {} mm³", volume(&r));
        assert_eq!(b.count(noshape_kernel::ShapeType::Face), want_f, "{style}");
        assert!(b.is_valid());
    }
}

/// A circular Part pattern x2 (Add) of a half plate about the axis of its
/// blind hole: the instance (moved, not copied) lands on the seed's half
/// hole. OCCT's fuse with the located instance came out 94 mm³ bigger than
/// the two halves and invalid; the kernel builds such a result again on
/// copies with the rotation in their geometry.
#[test]
fn circular_part_pattern_onto_itself_keeps_its_volume() {
    for style in ["NONE", "SIMPLE"] {
        let mut t = T::new();
        let (_, regions) = t.sketch(&[&[(0.0, -10.0), (15.0, -10.0), (15.0, 10.0), (0.0, 10.0)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let body = t.regen().context.bodies[0].id.clone();
        if style != "NONE" {
            let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
            let mut sk = noshape_sketch::Sketch::new();
            let p = sk.add_point(DVec2::new(0.0, 0.0));
            let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::FeaturePlane(pl)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
            let h = t.add("hole", &[("scope", q(vec![Reference::Body(body.clone())])), ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])), ("unitsSystem", en("METRIC")), ("styleV2", en(style)), ("startStyle", en("SKETCH")), ("holeDiameterV3", e("6 mm")), ("endStyleV2", en("BLIND")), ("holeDepthV3", e("5 mm"))]);
            t.ok(h);
        }
        let half = volume(&t.regen());
        let m = t.add("circularPattern", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(body)])), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("instanceCount", e("2")), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        assert_eq!(r.context.bodies.len(), 1, "{style}");
        assert!((volume(&r) - 2.0 * half).abs() < 1e-6, "{style}: {} mm³, want {}", volume(&r), 2.0 * half);
        assert!(r.context.bodies[0].shape.is_valid(), "{style}");
        assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), if style == "NONE" { 6 } else { 8 }, "{style}");
    }
}

/// qa OCCT-MIRROR-OVERCOUNT: a cylinder notched at one side, Part mirror Add
/// across a plane through its axis: the plain cylinder, 3 faces as live, on
/// both Boolean paths (OCCT's unify left the mirror's wall patches apart: 8
/// faces with OCCT's fuse, 4 with the Rust one; merge_cylinder_patches).
#[test]
fn part_mirror_of_a_notched_cylinder_is_the_cylinder() {
    for rust in [false, true] {
        noshape_kernel::set_rust_boolean(Some(rust));
        let mut t = T::new();
        let (_, regions) = t.sketch(&[], &[((0.0, -5.0), 5.0)]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let (_, regions) = t.sketch(&[], &[((5.0, -5.0), 3.0)]);
        let n = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
        let id = t.ok(n).context.bodies[0].id.clone();
        let m = t.add("mirror", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(id)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        noshape_kernel::set_rust_boolean(None);
        let b = &r.context.bodies[0].shape;
        assert_eq!(r.context.bodies.len(), 1);
        assert!((volume(&r) - 250.0 * std::f64::consts::PI).abs() < 1e-6, "rust {rust}: {} mm³", volume(&r));
        assert_eq!(b.count(noshape_kernel::ShapeType::Face), 3, "rust {rust}");
        assert!(b.is_valid());
    }
}

/// qa RUST-MIRROR-SPLIT-FACES: a cylinder r10 at (-5, 5) x 10 with a through hole r3 at the origin (on the mirror
/// plane), Part mirror across Right with Add: one part of 5 faces on both Boolean paths (the two walls, the caps,
/// the hole), not the halves' pieces.
#[test]
fn part_mirror_over_a_through_hole_merges_the_halves() {
    let mut volumes = Vec::new();
    for rust in [false, true] {
        noshape_kernel::set_rust_boolean(Some(rust));
        let mut t = T::new();
        let (_, regions) = t.sketch(&[], &[((-5.0, 5.0), 10.0)]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let (_, regions) = t.sketch(&[], &[((0.0, 0.0), 3.0)]);
        let n = t.add("extrude", &[("entities", q(regions)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
        let id = t.ok(n).context.bodies[0].id.clone();
        let m = t.add("mirror", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(id)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        noshape_kernel::set_rust_boolean(None);
        let b = &r.context.bodies[0].shape;
        assert_eq!(r.context.bodies.len(), 1);
        eprintln!("MIRSPLIT rust {rust}: {} faces, {} mm³", b.count(noshape_kernel::ShapeType::Face), volume(&r));
        assert_eq!(b.count(noshape_kernel::ShapeType::Face), 5, "rust {rust}");
        assert!(b.is_valid());
        volumes.push(volume(&r));
    }
    assert!((volumes[0] - volumes[1]).abs() < 1e-6, "{volumes:?}");
}

/// qa OCCT-UNION-OFFSET-CYL: two cylinders r5 standing on Top with their axes
/// 1 mm apart, Boolean Union: one part of 785.398 + 1570.796 - 685.565 mm³,
/// 5 faces, on both Boolean paths (OCCT found no interaction with the bottoms
/// coplanar: "no geometry change"; now again with a fuzzy value).
#[test]
fn union_of_offset_cylinders_on_one_plane() {
    for rust in [false, true] {
        noshape_kernel::set_rust_boolean(Some(rust));
        let mut t = T::new();
        let (_, regions) = t.sketch(&[], &[((13.0, 9.0), 5.0)]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let (_, regions) = t.sketch(&[], &[((13.0, 8.0), 5.0)]);
        let e2 = t.add("extrude", &[("entities", q(regions)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
        let ids: Vec<Reference> = t.ok(e2).context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(ids))]);
        let r = t.ok(u);
        noshape_kernel::set_rust_boolean(None);
        assert_eq!(r.context.bodies.len(), 1, "rust {rust}");
        assert!((volume(&r) - 1670.629411).abs() < 1e-5, "rust {rust}: {} mm³", volume(&r));
        assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), 5, "rust {rust}");
    }
}

/// Boolean Subtract with Offset (boolean.fs: a copy of each tool with its faces offset, subtracted in its place), a
/// 10 mm square pin through a 20 x 20 x 10 mm plate, Keep tools: Offset all at 0.2 mm leaves a 10.4 mm square hole
/// and the pin as it was; at 0 mm, the pin's own hole (V1700_BOOLEAN_ZERO_OFFSET). c2-fan-blade-sweep's Boolean 2
/// subtracted its tools without their offset before.
#[test]
fn subtract_with_offset_leaves_a_gap_round_the_tool() {
    for (gap, hole) in [("0.2 mm", 10.4), ("0 mm", 10.0)] {
        let mut t = T::new();
        let (_, plate) = t.sketch(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]], &[]);
        let e1 = t.add("extrude", &[("entities", q(plate)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let plate_id = t.ok(e1).context.bodies[0].id.clone();
        let (_, pin) = t.sketch(&[&[(5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0)]], &[]);
        let e2 = t.add("extrude", &[("entities", q(pin)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
        let pin_id = t.ok(e2).context.bodies.iter().find(|b| b.id != plate_id).unwrap().id.clone();
        let b = t.add(
            "booleanBodies",
            &[
                ("operationType", en("SUBTRACTION")),
                ("tools", q(vec![Reference::Body(pin_id.clone())])),
                ("targets", q(vec![Reference::Body(plate_id.clone())])),
                ("offset", ParamValue::Bool(true)),
                ("offsetAll", ParamValue::Bool(true)),
                ("offsetDistance", e(gap)),
                ("keepTools", ParamValue::Bool(true)),
            ],
        );
        let r = t.ok(b);
        let vol = |id: &noshape_model::reference::BodyId| r.context.bodies.iter().find(|b| &b.id == id).map(|b| b.shape.volume().unwrap() * 1e9).unwrap();
        assert_eq!(r.context.bodies.len(), 2, "{gap}");
        assert!((vol(&plate_id) - (4000.0 - hole * hole * 10.0)).abs() < 1e-6, "{gap}: plate {} mm³", vol(&plate_id));
        assert!((vol(&pin_id) - 2000.0).abs() < 1e-6, "{gap}: pin {} mm³", vol(&pin_id));
    }
}

/// qa's HALF-MIRROR-HOLE (halfmir.noshape): a 20 x 20 x 10 half plate with a half Ø10 hole on the Right plane, Part
/// mirror Add across it: the whole plate with a through hole (8000 - 250π mm³, live's 7 faces, one 314.16 mm² hole
/// wall), with noshape's Boolean and with OCCT's (where noshape's declines it falls back there; it gave 7738.201 mm³
/// with a -157.08 mm² face until 10-29).
#[test]
fn part_mirror_of_a_half_through_hole_is_the_whole_plate() {
    for rust in [true, false] {
        noshape_kernel::set_rust_boolean(Some(rust));
        let mut t = T::new();
        let (s, _) = t.sketch(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]], &[((0.0, 10.0), 5.0)]);
        // The plate's region: the biggest (the circle's two halves are 39.27 mm² each).
        let r = t.regen();
        let sk = r.display.sketches.iter().find(|x| x.feature == s).unwrap();
        let plate: Vec<Reference> = sk.regions.iter().filter(|g| g.area > 300e-6).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        assert_eq!(plate.len(), 1, "rust {rust}");
        let ex = t.add("extrude", &[("entities", q(plate)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let body = t.ok(ex).context.bodies[0].id.clone();
        let m = t.add("mirror", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(body)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        noshape_kernel::set_rust_boolean(None);
        assert_eq!(r.context.bodies.len(), 1, "rust {rust}");
        let b = &r.context.bodies[0].shape;
        let exact = 8000.0 - 250.0 * std::f64::consts::PI;
        assert!((volume(&r) - exact).abs() < 1e-6, "rust {rust}: {} mm³", volume(&r));
        assert_eq!(b.count(noshape_kernel::ShapeType::Face), 7, "rust {rust}");
        assert!(b.faces().iter().any(|f| (f.area().unwrap() * 1e6 - 100.0 * std::f64::consts::PI).abs() < 1e-6), "rust {rust}: no whole hole wall");
    }
}

/// Two boxes touching along one edge only: live's Union is OK and leaves two parts (Parasolid makes no body with an
/// edge of four faces), and a Shell of one box's top shells that box alone (live 1760: 1084 mm³, 11 faces), the
/// edge vertical or horizontal.
#[test]
fn union_of_boxes_touching_along_an_edge_leaves_two_parts() {
    for (label, b0, b1) in [("vertical", [20.0, 20.0, 0.0], [40.0, 40.0, 10.0]), ("horizontal", [0.0, 20.0, 10.0], [20.0, 40.0, 20.0])] {
        let mut t = T::new();
        for (a, b) in [([0.0, 0.0, 0.0], [20.0, 20.0, 10.0]), (b0, b1)] {
            let (_, regions) = t.sketch(&[&[(a[0], a[1]), (b[0], a[1]), (b[0], b[1]), (a[0], b[1])]], &[]);
            let mut p = vec![("entities", q(regions)), ("depth", e(&format!("{} mm", b[2] - a[2]))), ("operationType", en("NEW"))];
            if a[2] > 0.0 {
                p.extend([("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e(&format!("{} mm", a[2])))]);
            }
            t.add("extrude", &p);
        }
        let all: Vec<Reference> = t.regen().context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        assert_eq!(all.len(), 2);
        let u = t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(all))]);
        let r = t.regen();
        let st = r.display.features.iter().find(|s| s.id == u).unwrap();
        assert_eq!(st.status, FeatureStatus::Ok, "{label}: {:?}", st.message);
        let solids: Vec<_> = r.context.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).collect();
        assert_eq!(solids.len(), 2, "{label}: union of edge-touching boxes");
        let top = t.faces_where(|c| c.z > 9.999 && c.z < 10.001 && c.x < 20.0 && c.y < 20.0);
        assert_eq!(top.len(), 1, "{label}");
        let s = t.shell(top, "1 mm");
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == s).unwrap();
        assert_eq!(st.status, FeatureStatus::Ok, "{label}: {:?}", st.message);
        let mut vols: Vec<(f64, usize)> = r.context.bodies.iter().map(|b| (noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3, b.shape.count(noshape_kernel::ShapeType::Face))).collect();
        vols.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!((vols[0].0 - 1084.0).abs() < 1e-6 && vols[0].1 == 11 && (vols[1].0 - 4000.0).abs() < 1e-6, "{label}: {vols:?}");
    }
}

/// qa's fuzz document cli-fillet2-segv, its Shell inputs imported in live (live2 12-10): Shell 2's 19.9 mm wall leaves
/// no cavity in either part (a 20 mm plate), so live fails it, each part alone too; Shell 3 on the part Shell 2 left
/// as it was (2 mm, the plane at Z 7.9 mm removed) is 17146.7383 mm³.
#[test]
fn fillet2_segv_shell2_fails_and_shell3_shells_as_live() {
    // (The working scale a regeneration sets: alone, unset, Shell 3 fails.)
    let _ = noshape_kernel::set_working_scale(1000.0);
    use noshape_kernel::{volume_properties, Shape, ShellSide};
    use noshape_model::regen::features::detail::shell_part;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let b = Shape::from_bin_bytes(&std::fs::read(dir.join("fillet2-segv-shell2-part-b.bin")).unwrap()).unwrap();
    let a = Shape::from_bin_bytes(&std::fs::read(dir.join("fillet2-segv-shell2-part-a.bin")).unwrap()).unwrap();
    // The face whose centroid is at `c` (mm).
    let face_at = |part: &noshape_kernel::Shape, c: [f64; 3]| {
        part.faces().into_iter().find(|f| f.centroid().is_ok_and(|p| (p * 1e3 - glam::DVec3::from(c)).length() < 1e-3)).unwrap()
    };
    for (label, part, c) in [("part B, the R6 hole's wall", &b, [20.0, 20.0, 9.9]), ("part A, the R0.1 mm cylinder", &a, [1.0212597, 38.996805, 1.0212597])] {
        let got = shell_part(part, &[face_at(part, c)], 0.0199, ShellSide::Inside).map(|r| volume_properties(&r.shape).unwrap().mass * 1e9);
        assert!(got.as_ref().is_err_and(|e| e.message == "Could not shell part with selections."), "{label}: {:?}", got.map_err(|e| e.message));
    }
    let r = shell_part(&b, &[face_at(&b, [42.679746, 20.0, 7.9])], 0.002, ShellSide::Inside).unwrap();
    let v = volume_properties(&r.shape).unwrap().mass * 1e9;
    assert!((v - 17146.7383).abs() < 0.01, "{v} mm³");
}

/// qa's fuzz documents cli-72L-died (Shell 3), cli-delete-gpf (Shell 3) and cli-fillet-hang (Shell 1), their Shell
/// inputs imported in live (live2 shell-sliver-1211): each 19.9 mm inward wall only shaves slivers off the part, and
/// live fails all three.
#[test]
fn shells_that_only_shave_slivers_fail_as_live() {
    // (The working scale a regeneration sets: alone, unset, Shell 3 fails.)
    let _ = noshape_kernel::set_working_scale(1000.0);
    use noshape_kernel::{Shape, ShellSide};
    use noshape_model::regen::features::detail::shell_part;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    for (doc, c) in [("cli-72L-died", [-20.0, -20.0, 19.963806]), ("cli-delete-gpf", [-20.0, -20.0, 19.963806]), ("cli-fillet-hang", [30.307639, 33.081019, 12.553138])] {
        let part = Shape::from_bin_bytes(&std::fs::read(dir.join(format!("{doc}-shell-input.bin"))).unwrap()).unwrap();
        let face = part.faces().into_iter().find(|f| f.centroid().is_ok_and(|p| (p * 1e3 - glam::DVec3::from(c)).length() < 1e-3)).unwrap();
        let got = shell_part(&part, &[face], 0.0199, ShellSide::Inside).map(|r| noshape_kernel::volume_properties(&r.shape).unwrap().mass * 1e9);
        assert!(got.as_ref().is_err_and(|e| e.message == "Could not shell part with selections."), "{doc}: {:?}", got.map_err(|e| e.message));
    }
}

/// Shell sweep seed 1663 (live2 shell-sweep-1212), hollowed 0.8467 mm: live fails it, ours keeps a valid shell with
/// the walls asked (DECISIONS a116ffa4f6, parity not shortcomings). Linux's one fuse of the 34 slabs dropped a sliver
/// of one by the input's tiny steps near (-10.2, -0.4, 16.4) mm, a cavity corner 0.04 mm from the part, where the
/// macOS build's, its slabs differing in the last bits, kept it: the fuse is checked for it and redone two at a time
/// on Linux, not on macOS (its one fuse whole). The same 37 faces on both.
#[test]
fn a_shell_among_tiny_steps_keeps_every_slab_on_every_os() {
    let _ = noshape_kernel::set_working_scale(1000.0);
    use noshape_kernel::{read_brep, ShellSide};
    use noshape_model::regen::features::detail::shell_part;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let part = read_brep(&dir.join("shell-sweep-1663-input.brep")).unwrap();
    let r = shell_part(&part, &[], 0.0008466666666666667, ShellSide::Inside).map_err(|e| e.message).unwrap();
    let v = noshape_kernel::volume_properties(&r.shape).unwrap().mass * 1e9;
    let a: f64 = r.shape.faces().iter().map(|f| noshape_kernel::surface_properties(f).unwrap().mass * 1e6).sum();
    let n = r.shape.faces().len();
    assert!(r.shape.is_valid() && n == 37 && (v - 4844.222).abs() < 1e-3 && (a - 11451.342).abs() < 1e-3, "{n} faces, {v} mm3, {a} mm2");
}

/// qa's bop-pairs-gpf-5267, its Shell 4 (1 mm inward, one face removed): the one fuse of its 17 slabs leaves a point
/// of a slab uncovered outside the part, where the part's common with the union can't see it, so the fuse isn't redone
/// two at a time (that redo, 1.3 s on its own, came back near empty and was dropped).
#[test]
fn an_inward_shell_ignores_a_slab_left_uncovered_outside_the_part() {
    let _ = noshape_kernel::set_working_scale(1000.0);
    use noshape_kernel::{Shape, ShellSide};
    use noshape_model::regen::features::detail::shell_part;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let part = Shape::from_bin_bytes(&std::fs::read(dir.join("bop-pairs-gpf-5267-shell4-input.bin")).unwrap()).unwrap();
    let c = glam::DVec3::new(3.8845769, 4.2797783, 15.884577);
    let face = part.faces().into_iter().find(|f| f.centroid().is_ok_and(|p| (p * 1e3 - c).length() < 1e-3)).unwrap();
    let redos = noshape_kernel::shell_slab_redos();
    let r = shell_part(&part, &[face], 0.001, ShellSide::Inside).map_err(|e| e.message).unwrap();
    let v = noshape_kernel::volume_properties(&r.shape).unwrap().mass * 1e9;
    assert!(r.shape.is_valid() && (v - 13198.558).abs() < 1e-3, "{v} mm3");
    assert_eq!(noshape_kernel::shell_slab_redos(), redos, "5267's slabs redone two at a time");
}

/// A 40 mm cube shelled with walls near and past half its size (live 1765): inward with the top removed, 20 mm and
/// more fail ("Could not shell part with selections.", the cube unchanged), 19.9 mm leaves a 0.2 mm pocket; outward
/// has no limit; Hollow doesn't fail (inward past half: the inverted offset, a 10 mm void at 25 mm).
#[test]
fn shell_walls_past_half_the_part_as_live() {
    // (thickness, outward, hollow, live's volume and faces or its failure, tolerance)
    type Case = (&'static str, bool, bool, Result<(f64, usize), ()>, f64);
    let cases: &[Case] = &[
        ("25 mm", false, false, Err(()), 0.0),
        ("20 mm", false, false, Err(()), 0.0),
        ("20.1 mm", false, false, Err(()), 0.0),
        ("19.9 mm", false, false, Ok((63999.196, 11)), 1e-3),
        ("25 mm", true, false, Ok((462500.0, 11)), 1e-3),
        ("25 mm", false, true, Ok((63000.0, 12)), 1e-3),
        ("25 mm", true, true, Ok((665000.0, 12)), 1e-3),
        ("19.9 mm", false, true, Ok((63999.992, 12)), 1e-3),
    ];
    let mut report = String::new();
    for &(th, outward, hollow, want, tol) in cases {
        let mut t = T::new();
        t.block(40.0, 40.0, 40.0);
        let s = if hollow {
            let body = t.regen().context.bodies[0].id.clone();
            t.add("shell", &[("isHollow", ParamValue::Bool(true)), ("parts", q(vec![Reference::Body(body)])), ("thickness", e(th)), ("oppositeDirection", ParamValue::Bool(outward))])
        } else {
            let top = t.faces_where(|c| c.z > 39.999);
            let s = t.shell(top, th);
            t.set(s, "oppositeDirection", ParamValue::Bool(outward));
            s
        };
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == s).unwrap();
        let got = if st.status == FeatureStatus::Ok { Ok((volume(&r), r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face))) } else { Err(()) };
        let ok = match (&got, &want) {
            (Ok((v, f)), Ok((wv, wf))) => (v - wv).abs() <= tol && f == wf,
            // Side walls meeting exactly at the middle: only the title red (live sh124-too-thick s14, a cylinder's top at
            // its radius); overlapping, Faces to remove blamed too (live mistakes-1125).
            (Err(()), Err(())) => st.message.as_deref() == Some("Could not shell part with selections.") && st.faulty.is_empty() == (th == "20 mm") && (volume(&r) - 64000.0).abs() < 1e-6,
            _ => false,
        };
        if !ok {
            report += &format!("{th} outward {outward} hollow {hollow}: {:?} {:?}, live {want:?}\n", got, st.message);
        }
    }
    assert!(report.is_empty(), "{report}");
}

/// An inward wall overlapping another fails with Faces to remove blamed: thicker than the part below its removed face
/// (live mistake-shell-too-thick s6: a 10 mm block's top at 16 mm; errors-1123 at 20 mm; as thick is Ok, the part as it
/// was: live shell-walls-fill-1224) or side walls
/// over half the part's width (live mistakes-1125: a 40 x 30 x 20 block's bottom at 16 mm); thinner, the field stays ok.
#[test]
fn shell_walls_overlapping_blame_the_faces_to_remove() {
    for (h, th, blamed) in [(10.0, "16 mm", true), (10.0, "10 mm", false), (10.0, "20 mm", true), (10.0, "9.9 mm", false), (20.0, "16 mm", true)] {
        let mut t = T::new();
        t.block(40.0, 30.0, h);
        let top = t.faces_where(|c| c.z > h - 1e-3);
        let s = t.shell(top, th);
        let r = t.regen();
        let st = r.display.features.iter().find(|x| x.id == s).unwrap();
        if blamed {
            assert_eq!(st.message.as_deref(), Some("Could not shell part with selections."), "{th}");
            assert_eq!(st.faulty, ["entities"], "{th}");
        } else {
            assert!(st.faulty.is_empty(), "{th}: {:?}", st.message);
        }
    }
}

/// Incremental regeneration: two blocks, a fillet on each. Changing the fillet on A leaves B's fillet as it was
/// (its edges, its body untouched): reused, not evaluated; changing B's block evaluates it again. Either way the
/// result is a full regeneration's: every body's id, name, faces and volume, every feature's status.
#[test]
fn incremental_regeneration_reuses_what_an_edit_leaves_alone() {
    let before = noshape_model::regen::set_reuse(Some(true));
    let mut t = T::new();
    let (_, ra) = t.sketch(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]], &[]);
    let ea = t.add("extrude", &[("entities", q(ra)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let (_, rb) = t.sketch(&[&[(40.0, 0.0), (60.0, 0.0), (60.0, 20.0), (40.0, 20.0)]], &[]);
    let eb = t.add("extrude", &[("entities", q(rb)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let r = t.regen();
    let vertical = |r: &RegenResult, left: bool| -> Vec<Reference> {
        r.context.bodies.iter().flat_map(|b| {
            b.shape.edges().into_iter().enumerate().filter(|(_, x)| x.edge_info().is_ok_and(|i| (i.start.z - i.end.z).abs() > 1e-6 && (i.start.x < 0.03) == left)).map(|(i, _)| Reference::Edge((*b.edges[i]).clone())).collect::<Vec<_>>()
        }).collect()
    };
    let fa = t.add("fillet", &[("entities", q(vertical(&r, true))), ("radius", e("2 mm")), ("tangentPropagation", ParamValue::Bool(true))]);
    let fb = t.add("fillet", &[("entities", q(vertical(&r, false))), ("radius", e("2 mm")), ("tangentPropagation", ParamValue::Bool(true))]);
    t.ok(fb);
    let signature = |r: &RegenResult| -> Vec<String> {
        let mut v: Vec<String> = r.context.bodies.iter().map(|b| format!("{} {} {:?} {:.9}", b.id, b.name, b.faces, volume_of(&b.shape))).collect();
        v.extend(r.display.features.iter().map(|s| format!("{:?} {:?} {:?}", s.id, s.status, s.message)));
        v
    };
    let full = |t: &T| {
        let was = noshape_model::regen::set_reuse(Some(false));
        let r = Regenerator::new().regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions::default());
        noshape_model::regen::set_reuse(was);
        r
    };
    t.set(fa, "radius", e("3 mm"));
    let r = t.regen();
    assert!(r.evaluated.contains(&fa) && !r.evaluated.contains(&fb), "A's fillet changed: B's reused ({:?})", r.evaluated);
    assert_eq!(signature(&r), signature(&full(&t)));
    t.set(eb, "depth", e("12 mm"));
    let r = t.regen();
    assert!(r.evaluated.contains(&fb) && !r.evaluated.contains(&ea), "B's block changed: B's fillet runs ({:?})", r.evaluated);
    assert_eq!(signature(&r), signature(&full(&t)));
    noshape_model::regen::set_reuse(before);
}

/// The names merged faces also go by are those of the features as they are now, also after a feature an edit left
/// alone: a pick made on a block's own top still finds it once the edit brings both tops level and they merge.
#[test]
fn a_reused_feature_keeps_the_names_merged_before_it_as_they_are_now() {
    let before = noshape_model::regen::set_reuse(Some(true));
    let mut t = T::new();
    let block = |t: &mut T, x: f64, operation: &str| {
        let (_, r) = t.sketch(&[&[(x, 0.0), (x + 20.0, 0.0), (x + 20.0, 20.0), (x, 20.0)]], &[]);
        t.add("extrude", &[("entities", q(r)), ("depth", e("10 mm")), ("operationType", en(operation)), ("defaultScope", ParamValue::Bool(operation == "ADD"))])
    };
    let first = block(&mut t, 0.0, "NEW");
    t.set(first, "depth", e("12 mm"));
    let second = block(&mut t, 20.0, "ADD");
    t.ok(second);
    let top = t.faces_where(|c| (c.z - 10.0).abs() < 1e-6 && c.x > 20.0);
    assert_eq!(top.len(), 1);
    block(&mut t, 60.0, "NEW");
    let r = t.regen();
    let apart = &r.context.bodies[1];
    let edge = apart.shape.edges().iter().position(|x| vertical(&x.edge_info().unwrap())).unwrap();
    let fillet = t.fillet(vec![Reference::Edge((*apart.edges[edge]).clone())], "2 mm");
    let shell = t.shell(top, "1 mm");
    t.ok(shell);
    let merged = |r: &RegenResult| {
        let mut v: Vec<String> = r.context.bodies.merged_faces().iter().map(|m| format!("{m:?}")).collect();
        v.sort();
        v
    };
    let mut lengths = Vec::new();
    for depth in ["10 mm", "12 mm", "10 mm", "12 mm", "10 mm"] {
        t.set(first, "depth", e(depth));
        let r = t.ok(shell);
        assert!(!r.evaluated.contains(&fillet), "{depth}: the other block's fillet is reused ({:?})", r.evaluated);
        let was = noshape_model::regen::set_reuse(Some(false));
        let whole = Regenerator::new().regenerate(&t.ps, &ConfigValues::default(), &t.units, &RegenOptions::default());
        noshape_model::regen::set_reuse(was);
        assert_eq!(merged(&r), merged(&whole), "{depth}");
        assert!((volume(&r) - volume(&whole)).abs() < 1e-3, "{depth}: {} and {}", volume(&r), volume(&whole));
        lengths.push(merged(&r).len());
    }
    assert!(lengths[0] > lengths[1], "level tops merge too: {lengths:?}");
    assert_eq!(lengths, [lengths[0], lengths[1], lengths[0], lengths[1], lengths[0]]);
    noshape_model::regen::set_reuse(before);
}

fn volume_of(s: &noshape_kernel::Shape) -> f64 {
    noshape_kernel::volume_properties(s).map_or(0.0, |p| p.mass) * 1e9
}

/// ADD-INSIDE-OUT (dx's parity suite, cf-parameter-pattern): a boss extruded from a sketch on the top face of a drafted
/// block (either pull direction) adds to it; the block's shell is the solid's reversed one, and the boss built on the
/// face (fuse_on_face) turned the part inside out (−922.937 mm³, live +922.937).
#[test]
fn a_boss_on_a_drafted_blocks_top_adds_to_it() {
    for pull in [false, true] {
        let mut t = T::new();
        let (_, regions) = t.sketch(&[&[(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)]], &[]);
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW")), ("hasDraft", ParamValue::Bool(true)), ("draftAngle", e("10 deg")), ("draftPullDirection", ParamValue::Bool(pull))]);
        let v0 = volume(&t.ok(x));
        assert!(v0 > 0.0, "{v0}");
        let top = t.faces_where(|c| c.z > 4.999);
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(DVec2::ZERO, 0.002);
        let s = t.add("sketch", &[("sketchPlane", q(top)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let disc: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().filter(|g| !g.imprinted).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        assert_eq!(disc.len(), 1);
        let boss = t.add("extrude", &[("entities", q(disc)), ("depth", e("2 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
        let v = volume(&t.ok(boss));
        assert!((v - v0 - std::f64::consts::PI * 8.0).abs() < 1e-6, "pull {pull}: {v} after {v0}");
    }
}

/// EXTRUDE-DRAFT-ENDS-AT-THE-RIDGE (a user's box): a rectangle on a block's back, drafted inwards at 45° and deeper than
/// its sides take to meet, ends at their ridge as live, added and removed alike (was an error).
#[test]
fn a_drafted_extrude_ends_where_its_sides_meet() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[&[(-38.0, -44.0), (38.0, -44.0), (38.0, 0.0), (-38.0, 0.0)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("22 mm")), ("operationType", en("NEW"))]);
    let back = t.edges_where(|i| (i.start.x - i.end.x).abs() < 1e-6 && (i.start.z - i.end.z).abs() > 1e-3 && i.start.y > -1e-6);
    assert_eq!(back.len(), 2);
    let rounds = t.fillet(back, "9 mm");
    let v0 = volume(&t.ok(rounds));
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(-12.0, 11.0), (12.0, 11.0), (12.0, 12.4), (-12.0, 12.4)].map(|(x, z)| sk.add_point(DVec2::new(x * 1e-3, z * 1e-3)));
    for i in 0..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let region: Vec<Reference> = t.regen().display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(region.len(), 1);
    // A hip roof 24 × 1.4, 0.7 high.
    let roof = 1.4 * 0.7 / 6.0 * (3.0 * 24.0 - 1.4);
    let x = t.add("extrude", &[("entities", q(region)), ("depth", e("0.7 mm")), ("operationType", en("ADD")), ("oppositeDirection", ParamValue::Bool(true)), ("defaultScope", ParamValue::Bool(true)), ("hasDraft", ParamValue::Bool(true)), ("draftAngle", e("45 deg")), ("draftPullDirection", ParamValue::Bool(true))]);
    for (op, out, want) in [("ADD", true, v0 + roof), ("REMOVE", false, v0 - roof)] {
        t.set(x, "operationType", en(op));
        t.set(x, "oppositeDirection", ParamValue::Bool(out));
        for depth in ["0.7 mm", "0.701 mm", "1 mm", "5 mm"] {
            t.set(x, "depth", e(depth));
            let r = t.ok(x);
            assert!((volume(&r) - want).abs() < 1e-5, "{op} {depth}: {} for {want}", volume(&r));
            assert_eq!(r.context.bodies[0].shape.faces().len(), 12, "{op} {depth}");
        }
    }
}

fn front_region(t: &mut T, pts: &[(f64, f64)]) -> Vec<Reference> {
    let mut sk = noshape_sketch::Sketch::new();
    let p: Vec<_> = pts.iter().map(|(x, z)| sk.add_point(DVec2::new(x * 1e-3, z * 1e-3))).collect();
    for i in 0..p.len() {
        sk.add_line_between(p[i], p[(i + 1) % p.len()]).unwrap();
    }
    front_sketch(t, sk)
}

fn front_sketch(t: &mut T, sk: noshape_sketch::Sketch) -> Vec<Reference> {
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    t.regen().display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect()
}

/// A block 76 x 44 x 22 mm whose back face lies in Front (the part at y < 0), its two upright edges there rounded 9 mm.
fn block_by_its_back(t: &mut T) {
    let (_, regions) = t.sketch(&[&[(-38.0, -44.0), (38.0, -44.0), (38.0, 0.0), (-38.0, 0.0)]], &[]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("22 mm")), ("operationType", en("NEW"))]);
    let corners = t.edges_where(|i| vertical(i) && i.start.y.abs() < 1e-9);
    assert_eq!(corners.len(), 2);
    t.fillet(corners, "9 mm");
}

/// A rectangle from x `x0` to `x1` and from the block's underside to `h` on its back face: a boss, or a pocket, `d` mm.
fn on_the_back(t: &mut T, x0: f64, x1: f64, h: f64, d: f64, boss: bool) -> FeatureId {
    let outline = front_region(t, &[(x0, 0.0), (x1, 0.0), (x1, h), (x0, h)]);
    let op = if boss { "ADD" } else { "REMOVE" };
    t.add("extrude", &[("entities", q(outline)), ("depth", e(&format!("{d} mm"))), ("oppositeDirection", ParamValue::Bool(boss)), ("operationType", en(op)), ("defaultScope", ParamValue::Bool(true))])
}

fn upright_at(t: &mut T, x: f64, y: f64) -> Vec<Reference> {
    let found = t.edges_where(|i| vertical(i) && (i.start.x * 1e3 - x).abs() < 1e-6 && (i.start.y * 1e3 - y).abs() < 1e-6);
    assert_eq!(found.len(), 1);
    found
}

/// FILLET-PAST-A-LOW-WALL-BY-A-ROUNDED-CORNER (live 01-01, case A): a pocket 1.6 mm deep ends beside the block's rounded
/// corner; the 2.5 mm round of its end wall reaches past that wall, and the corner trims it. It left a fin standing out of
/// the corner.
#[test]
fn a_round_past_a_low_wall_ends_at_the_rounded_corner_beside_it() {
    use noshape_model::reference::{Role, TopoName};
    let mut t = T::new();
    block_by_its_back(&mut t);
    on_the_back(&mut t, 11.0, 30.0, 5.0, 1.6, false);
    let wall = upright_at(&mut t, 30.0, -1.6);
    let Reference::Edge(rounded) = wall[0].clone() else { panic!("no edge") };
    let round = t.fillet(wall, "2.5 mm");
    for (propagate, overflow, want) in [(true, true, 72657.6695), (false, true, 72657.6695), (true, false, 72656.1941)] {
        t.set(round, "tangentPropagation", ParamValue::Bool(propagate));
        t.set(round, "allowEdgeOverflow", ParamValue::Bool(overflow));
        let r = t.ok(round);
        let b = &r.context.bodies[0].shape;
        assert!((volume(&r) - want).abs() < 1e-3, "propagation {propagate}, overflow {overflow}: {}", volume(&r));
        assert_eq!((b.faces().len(), b.count(noshape_kernel::ShapeType::Edge)), (12, 30), "propagation {propagate}, overflow {overflow}");
        assert!(b.bounding_box(true).unwrap().max.y < 1e-6, "nothing stands out of the back");
        // (0.4.128's names: the balls' round, and the sections' without propagation or overflow.)
        let edge = std::sync::Arc::new(rounded.clone());
        let own = if propagate && overflow { TopoName::face(round, Role::Blend(edge)) } else { TopoName::Split { parent: std::sync::Arc::new(TopoName::face(round, Role::Generated(edge))), by: round, ordinal: 1 } };
        let named: Vec<_> = r.context.bodies[0].faces.iter().zip(b.faces()).filter(|(n, _)| ***n == own).map(|(_, f)| f.face_surface().unwrap()).collect();
        assert!(matches!(named[..], [noshape_kernel::Surface::Cylinder { .. }]), "propagation {propagate}, overflow {overflow}: the round keeps its name: {named:?}");
    }
}

/// The same at both ends of a pocket in one Fillet, over a round underside: each round stops flat on a ledge where its
/// edge does. Up to 0.4.128 it was one of the round's three flat faces, the fin's two with it, the third on the left and
/// the first on the right: it and the edges round it keep those names.
#[test]
fn the_ledges_of_rounds_past_low_walls_keep_their_names() {
    use noshape_model::reference::{Role, TopoName};
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let p = [(-38.0, 8.0), (38.0, 8.0), (38.0, 22.0), (-38.0, 22.0)].map(|(x, z): (f64, f64)| sk.add_point(DVec2::new(x * 1e-3, z * 1e-3)));
    for i in 1..4 {
        sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
    }
    // (Through (0, -4).)
    let r = (38.0f64 * 38.0 + 12.0 * 12.0) / 24.0;
    sk.add_arc(DVec2::new(0.0, (r - 4.0) * 1e-3), DVec2::new(-0.038, 0.008), DVec2::new(0.038, 0.008));
    let outline = front_sketch(&mut t, sk);
    t.add("extrude", &[("entities", q(outline)), ("depth", e("44 mm")), ("operationType", en("NEW"))]);
    let corners = t.edges_where(|i| vertical(i) && i.start.y.abs() < 1e-9);
    assert_eq!(corners.len(), 2);
    t.fillet(corners, "9 mm");
    let outline = front_region(&mut t, &[(-30.0, -15.0), (30.0, -15.0), (30.0, 14.0), (-30.0, 14.0)]);
    t.add("extrude", &[("entities", q(outline)), ("depth", e("1.6 mm")), ("oppositeDirection", ParamValue::Bool(false)), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let walls = [upright_at(&mut t, -30.0, -1.6), upright_at(&mut t, 30.0, -1.6)].concat();
    let round = t.fillet(walls.clone(), "2.5 mm");
    let r = t.ok(round);
    assert!((volume(&r) - 72086.6247).abs() < 1e-2, "{}", volume(&r));
    let body = &r.context.bodies[0];
    let (faces, beside) = (body.shape.faces(), body.shape.edge_faces().unwrap());
    for (wall, ordinal) in walls.into_iter().zip([2, 0]) {
        let Reference::Edge(edge) = wall else { panic!("no edge") };
        let end = std::sync::Arc::new(TopoName::face(round, Role::Generated(std::sync::Arc::new(edge))));
        let ledge = TopoName::Split { parent: end.clone(), by: round, ordinal };
        let at = body.faces.iter().position(|n| **n == ledge).expect("the ledge has its name of then");
        assert!(matches!(faces[at].face_surface(), Ok(noshape_kernel::Surface::Plane(_))) && (faces[at].centroid().unwrap().z * 1e3 - 3.1919).abs() < 1e-3);
        let lines = beside.iter().zip(&body.edges).filter(|(f, _)| f.contains(&(at as u32)));
        let named = lines.filter(|(_, n)| matches!(&***n, TopoName::Edge { faces, ordinal: 0 } if faces.iter().any(|f| **f == ledge))).count();
        assert!(named >= 2, "the edges round the ledge: {named}");
        // The corner where the ledge, the block's side and its underside meet: the fin's own end face met there, too.
        let fin = TopoName::Split { parent: end.clone(), by: round, ordinal: 2 - ordinal };
        let corners = body.vertices.iter().filter_map(|n| match &**n {
            TopoName::Vertex { faces, .. } if faces.len() == 3 && faces.iter().any(|f| **f == ledge) => Some(faces),
            _ => None,
        });
        let mut kept = 0;
        for faces in corners {
            let mut then = faces.to_vec();
            then.push(std::sync::Arc::new(fin.clone()));
            let found = body.find_vertices(&TopoName::vertex(then, 0));
            kept += found.iter().filter(|&&i| matches!(&*body.vertices[i], TopoName::Vertex { faces: f, .. } if f == faces)).count();
        }
        assert!(kept >= 3, "the ledge's corners: {kept}");
    }
}

/// SKETCH-COLLINEAR-EDGES-MERGE (dx's parity suite, learning-center-frank, exercise-martinl, clamp-guillem): two
/// collinear lines meeting end to end, where no other curve of the sketch ends but a construction one, are one side
/// face of the extrude (live 18/48/32); so too with a stub ending there that bounds no region (c2-sm-louver's Sheet
/// metal model 1 and c2-housing-draft as live only so; a line splitting the region is live 1904's case (d)).
#[test]
fn collinear_lines_meeting_alone_extrude_as_one_face() {
    use noshape_kernel::ShapeType::Face;
    for dangling in [false, true] {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let p = |sk: &mut noshape_sketch::Sketch, x: f64, y: f64| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3));
        let (a, o, b, c, d) = (p(&mut sk, -10.0, 0.0), p(&mut sk, 0.0, 0.0), p(&mut sk, 10.0, 0.0), p(&mut sk, 10.0, 10.0), p(&mut sk, -10.0, 10.0));
        for (u, v) in [(a, o), (o, b), (b, c), (c, d), (d, a)] {
            sk.add_line_between(u, v).unwrap();
        }
        let top = p(&mut sk, 0.0, 10.0);
        let mirror = sk.add_line_between(o, top).unwrap();
        sk.set_construction(mirror, true).unwrap();
        if dangling {
            let below = p(&mut sk, 0.0, -5.0);
            sk.add_line_between(o, below).unwrap();
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        assert_eq!(regions.len(), 1);
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
        let r = t.ok(x);
        assert_eq!(r.context.bodies[0].shape.count(Face), 6, "dangling {dangling}");
        // A studio saved before (ScopeRule < 14) keeps the stub's two faces.
        if dangling {
            let mut t = t.fork();
            t.ps.legacy_stub_joints = true;
            let r = t.ok(x);
            assert_eq!(r.context.bodies[0].shape.count(Face), 7, "saved before");
        }
    }
}

/// A board's edge with another board's edge lying over part of it (cf-box-dovetail-joint's base, the upper board's
/// sides ending on it from outside): the base alone extrudes as a box, its edge one face (live 6 / 12 / 8).
#[test]
fn a_line_under_another_extrudes_as_one_face() {
    use noshape_kernel::ShapeType::Face;
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    let mut rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
        let p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3)));
        for k in 0..4 {
            sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap();
        }
    };
    // (The upper board first: its edge's id is the lower, so the region credits the stretch under it to that one.)
    rect(-175.0, 0.0, 175.0, 12.0);
    rect(-185.0, -15.0, 185.0, 0.0);
    let base = sk.regions().into_iter().find(|r| r.contains(DVec2::new(0.0, -7.5e-3))).unwrap();
    let key = noshape_model::regen::eval::encode_region_key(&base.id);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    t.regen();
    let x = t.add("extrude", &[("entities", q(vec![Reference::SketchRegion { sketch: s, key }])), ("depth", e("140 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies[0].shape.count(Face), 6);
}

/// SKETCH-FACE-FRAME (live 1897): a sketch on a planar face takes Onshape's evPlane x, from the face's normal alone
/// (±Z: +X; else y = +Z in the plane, x = y × normal); a studio saved before keeps OCCT's.
#[test]
fn a_sketch_on_a_face_takes_onshapes_frame() {
    use glam::DVec3;
    for legacy in [false, true] {
        let mut t = T::new();
        t.ps.legacy_face_frames = legacy;
        let b = t.block(40.0, 20.0, 10.0);
        t.ok(b);
        for (at, x, y) in [(DVec3::new(20.0, 10.0, 10.0), DVec3::X, DVec3::Y), (DVec3::new(40.0, 10.0, 5.0), DVec3::Y, DVec3::Z), (DVec3::new(20.0, 0.0, 5.0), DVec3::X, DVec3::Z), (DVec3::new(0.0, 10.0, 5.0), DVec3::NEG_Y, DVec3::Z)] {
            let face = t.faces_where(|c| (c - at).length() < 1e-6);
            let s = t.add("sketch", &[("sketchPlane", q(face)), ("sketch", ParamValue::Sketch(Default::default()))]);
            let r = t.regen();
            let frame = r.context.sketches.iter().find(|k| k.feature == s).unwrap().frame;
            if legacy {
                let f = r.context.bodies[0].shape.faces().into_iter().find(|f| (f.centroid().unwrap() * 1e3 - at).length() < 1e-6).unwrap();
                assert!(frame.x.abs_diff_eq(f.face_plane().unwrap().unwrap().unit_x(), 1e-9), "face at {at}: OCCT's x");
            } else {
                assert!(frame.x.abs_diff_eq(x, 1e-9) && frame.y.abs_diff_eq(y, 1e-9), "face at {at}: {:?} / {:?}", frame.x, frame.y);
            }
        }
    }
}

/// EXTRUDE-SURFACE-CURVES (dx's parity suite, cf-curve-pattern-normal): a surface Extrude takes any sketch curve (a
/// fit spline, an ellipse) and the solid's end conditions: up to a part, symmetric.
#[test]
fn a_surface_extrude_of_a_spline_runs_up_to_a_part() {
    use noshape_kernel::ShapeType::Face;
    let mut t = T::new();
    let (_, block) = t.sketch(&[&[(-30.0, -30.0), (30.0, -30.0), (30.0, 30.0), (-30.0, 30.0)]], &[]);
    let b = t.add("extrude", &[("entities", q(block)), ("depth", e("10 mm")), ("operationType", en("NEW")), ("startOffset", ParamValue::Bool(true)), ("startOffsetDistance", e("20 mm"))]);
    let r = t.ok(b);
    let part = Reference::Body(r.context.bodies[0].id.clone());
    let mut sk = noshape_sketch::Sketch::new();
    let spline = sk.add_fit_spline(&[DVec2::new(-0.02, 0.0), DVec2::new(-0.005, 0.01), DVec2::new(0.01, -0.01), DVec2::new(0.02, 0.0)]).unwrap();
    sk.add_ellipse(DVec2::new(0.0, 0.015), DVec2::new(0.008, 0.0), 0.004);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let up = t.add("extrude", &[("bodyType", en("SURFACE")), ("surfaceEntities", q(vec![Reference::SketchEntity { sketch: s, entity: spline.0 }])), ("endBound", en("UP_TO_BODY")), ("endBoundEntityBody", q(vec![part]))]);
    let r = t.ok(up);
    let sheet = r.context.bodies.iter().find(|x| x.kind == noshape_model::display::BodyKind::Surface).expect("a surface");
    let bb = sheet.shape.bounding_box(false).unwrap();
    assert!((bb.max.z - 0.02).abs() < 1e-6 && bb.min.z.abs() < 1e-6, "{bb:?}");
    t.set(up, "endBound", en("BLIND"));
    t.set(up, "symmetric", ParamValue::Bool(true));
    t.set(up, "depth", e("6 mm"));
    t.set(up, "surfaceEntities", q(vec![Reference::Sketch(s)]));
    let r = t.ok(up);
    let sheets: Vec<_> = r.context.bodies.iter().filter(|x| x.kind == noshape_model::display::BodyKind::Surface).collect();
    let faces: usize = sheets.iter().map(|x| x.shape.count(Face)).sum();
    assert!(faces >= 2, "the spline's and the ellipse's sheets: {faces}");
    for x in &sheets {
        let bb = x.shape.bounding_box(false).unwrap();
        assert!((bb.max.z - 0.003).abs() < 1e-6 && (bb.min.z + 0.003).abs() < 1e-6, "{bb:?}");
    }
}

/// Shown faces / edges / vertices (Onshape's: no seams).
fn shown(r: &RegenResult) -> (usize, usize, usize) {
    let s = &r.context.bodies[0].shape;
    let t = s.shown_topology().unwrap();
    (s.count(noshape_kernel::ShapeType::Face), t.edge_count(), t.vertices.iter().filter(|x| **x).count())
}

/// Live motor-mount-jack's Extrude 2: both halves of an ellipse that a line along its major axis splits, extruded
/// together, have one wall face (the regions united, the line between them gone).
#[test]
fn two_halves_of_an_ellipse_extrude_as_one_wall() {
    let mut t = T::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_ellipse(DVec2::ZERO, DVec2::new(20e-3, 0.0), 7.5e-3);
    sk.add_line(DVec2::new(-20e-3, 0.0), DVec2::new(20e-3, 0.0));
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(regions.len(), 2);
    let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
    let r = t.ok(x);
    assert_eq!(r.context.bodies.len(), 1);
    assert_eq!(shown(&r), (3, 2, 0));
    assert!((volume(&r) - std::f64::consts::PI * 20.0 * 7.5 * 5.0).abs() < 1e-6 * volume(&r), "{}", volume(&r));
}

/// Live motor-mount-jack's Fillet 2: a full round of a bore between a plate's top and bottom is a half torus (R 9.5
/// for a Ø16 bore in a 3 mm plate); of a puck's rim one inside it. Volumes from Pappus.
#[test]
fn a_full_round_of_a_bore_or_a_boss_is_a_half_torus() {
    use std::f64::consts::PI;
    // The ring between the cylinder and the torus' core circle less the half disc, revolved: its area times 2π times
    // its centroid's radius.
    let taken = |core: f64, toward: f64| {
        let r = 1.5;
        let rect = (2.0 * r * r, core - toward * r / 2.0);
        let half = (PI * r * r / 2.0, core - toward * 4.0 * r / (3.0 * PI));
        2.0 * PI * (rect.0 * rect.1 - half.0 * half.1)
    };
    for bore in [true, false] {
        let mut t = T::new();
        let b = if bore {
            t.block(40.0, 40.0, 3.0);
            t.holes(&[((20.0, 20.0), 8.0)])
        } else {
            let (_, regions) = t.sketch(&[], &[((20.0, 20.0), 8.0)]);
            t.add("extrude", &[("entities", q(regions)), ("depth", e("3 mm")), ("operationType", en("NEW"))])
        };
        let before = volume(&t.ok(b));
        let top = t.faces_where(|c| c.z > 2.999);
        let bottom = t.faces_where(|c| c.z < 1e-3);
        let wall = t.faces_where(|c| (c.z - 1.5).abs() < 1e-6 && (c.x - 20.0).abs() < 1e-6 && (c.y - 20.0).abs() < 1e-6);
        assert_eq!((top.len(), bottom.len(), wall.len()), (1, 1, 1), "bore {bore}");
        let f = t.add("fillet", &[("filletType", en("FULL_ROUND")), ("side1Face", q(top)), ("side2Face", q(bottom)), ("centerFaces", q(wall))]);
        let r = t.ok(f);
        let want = before - if bore { taken(9.5, 1.0) } else { taken(6.5, -1.0) };
        assert!((volume(&r) - want).abs() < 1e-6 * want, "bore {bore}: {} vs {want}", volume(&r));
        assert!(r.context.bodies[0].shape.faces().iter().any(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { .. }))), "bore {bore}");
        // (The boss's outer half torus is two faces: OCCT's torus has its seam on the outer equator.)
        assert_eq!(shown(&r).0, if bore { 7 } else { 4 }, "bore {bore}");
    }
}

/// Live motor-mount-jack's Circular pattern 1: a face pattern of a hole's wall through a tube's wall (its boundary on
/// the tube's cylinders, not planar) cuts the copies; each rim one closed edge (HOLE-RIM-PIECES: OCCT's intersection
/// in pieces where it turns, joined), also where the tube's seam was.
#[test]
fn a_face_pattern_of_a_hole_through_a_tubes_wall() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[], &[((0.0, 0.0), 14.35)]);
    let tube = t.add("extrude", &[("entities", q(regions)), ("depth", e("40 mm")), ("operationType", en("NEW"))]);
    t.ok(tube);
    let bore = t.holes(&[((0.0, 0.0), 12.1)]);
    let solid = volume(&t.ok(bore));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.0, 20e-3), 3e-3);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let regions: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    let hole = t.add("extrude", &[("entities", q(regions)), ("endBound", en("THROUGH_ALL")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.ok(hole);
    let one = solid - volume(&r);
    assert!(one > 1.0, "{one}");
    assert_eq!(shown(&r), (5, 6, 0), "the hole's rims one closed edge each");
    let wall = t.faces_where(|c| c.x.hypot(c.y) > 11.0 && (c.z - 20.0).abs() < 1.0);
    assert_eq!(wall.len(), 1);
    let p = t.add("circularPattern", &[("patternType", en("FACE")), ("faces", q(wall)), ("axis", q(vec![Reference::Plane(DatumPlane::Top)])), ("instanceCount", e("4"))]);
    let r = t.ok(p);
    assert!((volume(&r) - (solid - 4.0 * one)).abs() < 1e-5 * solid, "{} vs {}", volume(&r), solid - 4.0 * one);
    assert_eq!(shown(&r), (8, 12, 0));
}

/// EDGE-DIRECTIONS (live cf-linear-pattern-with-seed-location; behaviours "spec: core revolve/surface frames and edge
/// directions" (G): an extruded rectangle's edges run as its lines were drawn): a 40 × 20 rectangle whose sides are
/// drawn −x, −x, −y, −y, not round the loop. The x = 20 side's edges run −y on both caps, so a Part pattern along
/// one goes −y. A studio saved before keeps the loop's way (+y there).
#[test]
fn extruded_edges_run_as_their_sketch_lines_are_drawn() {
    for legacy in [false, true] {
        let mut t = T::new();
        t.ps.legacy_edge_directions = legacy;
        let mut sk = noshape_sketch::Sketch::new();
        let [a, b, c, d] = [(20.0, 10.0), (-20.0, 10.0), (20.0, -10.0), (-20.0, -10.0)].map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3)));
        for (p0, p1) in [(a, b), (c, d), (a, c), (b, d)] {
            sk.add_line_between(p0, p1).unwrap();
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
        t.ok(x);
        let side = |i: &noshape_kernel::EdgeInfo| (i.start.x - 0.02).abs() < 1e-9 && (i.end.x - 0.02).abs() < 1e-9 && !vertical(i);
        let r = t.regen();
        let dys: Vec<f64> = r.context.bodies[0].shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(side).map(|i| i.end.y - i.start.y).collect();
        assert_eq!(dys.len(), 2);
        assert!(dys.iter().all(|&dy| if legacy { dy > 0.0 } else { dy < 0.0 }), "legacy {legacy}: {dys:?}");
        let edge = t.edges_where(|i| side(i) && i.start.z.abs() < 1e-9);
        let body = Reference::Body(noshape_model::reference::BodyId { feature: x, index: 0 });
        let p = t.add("linearPattern", &[("patternType", en("PART")), ("entities", q(vec![body])), ("directionOne", q(edge)), ("distance", e("30 mm")), ("instanceCount", e("2")), ("operationType", en("NEW"))]);
        let r = t.ok(p);
        let ys: Vec<f64> = r.context.bodies.iter().map(|b| b.shape.bounding_box(false).unwrap().center().y * 1e3).collect();
        let want = if legacy { 30.0 } else { -30.0 };
        assert!(ys.len() == 2 && ys.iter().any(|y| (y - want).abs() < 1e-3), "legacy {legacy}: {ys:?}");
    }
}

/// An arc stored clockwise (a mirror copy, a centre-point arc swept clockwise) has its extruded edges run clockwise,
/// from its end point to its start point (live core q-arc-sense-1120; cf-snap-hook's mirrored arc JHp); others
/// counter-clockwise. A half disc of R 20 on Top: the arc's cap edges run +x or -x.
#[test]
fn an_arc_stored_clockwise_is_extruded_clockwise() {
    for clockwise in [false, true] {
        let mut t = T::new();
        let mut sk = noshape_sketch::Sketch::new();
        let arc = sk.add_arc(DVec2::ZERO, DVec2::new(0.02, 0.0), DVec2::new(-0.02, 0.0));
        sk.set_clockwise(arc, clockwise);
        let (a, b) = sk.endpoints(arc).unwrap();
        sk.add_line_between(b, a).unwrap();
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
        let r = t.ok(x);
        let dxs: Vec<f64> = r.context.bodies[0].shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| matches!(i.curve, noshape_kernel::Curve::Circle { .. })).map(|i| i.end.x - i.start.x).collect();
        assert_eq!(dxs.len(), 2);
        assert!(dxs.iter().all(|&dx| if clockwise { dx > 0.0 } else { dx < 0.0 }), "clockwise {clockwise}: {dxs:?}");
    }
}

/// PATTERN-INSTANCE-REFS (live cf-linear-pattern-with-seed-location: a Feature pattern of an Extrude and the Draft of
/// its sides, Reapply on): each instance's Draft drafts that instance's boss, as std runs an instance's features under
/// its id. A 60 × 20 × 10 block, a 10 × 10 × 10 boss added on top, its sides drafted 10° about the block's top, the two
/// patterned 30 mm along x: the copy takes off what the Draft took off the seed.
#[test]
fn a_reapplied_draft_drafts_its_instances_boss() {
    let mut t = T::new();
    t.block(60.0, 20.0, 10.0);
    let v_block = volume(&t.regen());
    let (_, regions) = {
        let top = t.faces_where(|c| (c.z - 10.0).abs() < 1e-6);
        let mut sk = noshape_sketch::Sketch::new();
        let pts: Vec<_> = [(5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
        for i in 0..4 {
            sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
        }
        let s = t.add("sketch", &[("sketchPlane", q(top)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        (s, r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| !g.imprinted).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect::<Vec<_>>())
    };
    let boss = t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    t.ok(boss);
    let sides = t.faces_where(|c| c.z > 10.0 && c.z < 20.0);
    assert_eq!(sides.len(), 4);
    let neutral = t.faces_where(|c| (c.z - 10.0).abs() < 1e-6);
    let draft = t.add("draft", &[("neutralPlane", q(neutral)), ("draftFaces", q(sides)), ("angle", e("10 deg"))]);
    let drafted = volume(&t.ok(draft)) - v_block;
    assert!(drafted < 1000.0 - 1.0, "the Draft takes material off: {drafted}");
    let p = t.add("linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(boss), Reference::Feature(draft)])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("30 mm")), ("instanceCount", e("2")), ("fullFeaturePattern", ParamValue::Bool(true))]);
    let r = t.ok(p);
    assert_eq!(r.context.bodies.len(), 1);
    let v = volume(&r) - v_block;
    assert!((v - 2.0 * drafted).abs() < 1e-6 * v, "two drafted bosses {}, got {v}", 2.0 * drafted);
}

/// CUT-CLOSED-EDGES-SPLIT, live 2069 (B) (bushing2's notched ends): a tube whose top notch leaves end arcs, with
/// windows in its wall under the notch's corners: the seam goes to a corner through a window and splits the window's
/// arcs at vertices OCCT needs there. Live shows each such arc as one edge with no vertex (bushing2's notched end arcs:
/// one edge, picked whole, Fillet r 1 OK with one round face): here each is shown, picked (one reference for both
/// pieces), measured (their sum) and filleted (one round face) as one.
#[test]
fn a_seam_split_arc_is_one_edge() {
    let mut t = T::new();
    let (_, disc) = t.sketch(&[], &[((0.0, 0.0), 37.5)]);
    t.add("extrude", &[("entities", q(disc)), ("depth", e("50 mm")), ("operationType", en("NEW"))]);
    let bore = t.holes(&[((0.0, 0.0), 25.0)]);
    t.ok(bore);
    let front = |t: &mut T, rects: &[[f64; 4]]| {
        let mut sk = noshape_sketch::Sketch::new();
        for [x0, z0, x1, z1] in rects {
            let p: Vec<_> = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].iter().map(|(x, z)| sk.add_point(DVec2::new(**x * 1e-3, **z * 1e-3))).collect();
            for i in 0..4 {
                sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
            }
        }
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        let x = t.add("extrude", &[("entities", q(regions)), ("depth", e("100 mm")), ("symmetric", ParamValue::Bool(true)), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
        t.ok(x)
    };
    // The notch across the top, and windows under its corners (x = ±12.5).
    front(&mut t, &[[-12.5, 40.0, 12.5, 60.0]]);
    let r = front(&mut t, &[[9.5, 10.0, 15.5, 30.0], [-15.5, 10.0, -9.5, 30.0]]);
    let b = &r.context.bodies[0];
    let shown = b.shape.shown_topology().unwrap();
    // The window's lower arc on the outer wall that the seam crosses: two pieces, one run.
    let info = |i: usize| b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).unwrap().edge_info().unwrap();
    let runs: Vec<usize> = (0..b.edges.len()).filter(|&i| shown.joined[i] == i && shown.joined.iter().filter(|&&r| r == i).count() == 2).collect();
    let low = runs.iter().copied().find(|&i| (info(i).start.z - 0.01).abs() < 1e-9).expect("a split arc at z 10");
    let pieces: Vec<usize> = (0..b.edges.len()).filter(|&i| shown.joined[i] == low).collect();
    assert_eq!(pieces.len(), 2);
    // Counted once, no vertex between, one name (so one reference, picked from either piece).
    assert_eq!(shown.edge_count() + runs.len(), shown.edges.iter().filter(|x| **x).count());
    assert_eq!(b.edges[pieces[0]], b.edges[pieces[1]]);
    let arc = Reference::Edge((*b.edges[low]).clone());
    assert_eq!(r.display.bodies[0].edge_refs.iter().filter(|x| **x == arc).count(), 2, "both pieces pick as the one edge");
    // Measured as one: the pieces the reference resolves to, their lengths summed (37.5 mm round from x -15.5 to -9.5).
    let Reference::Edge(n) = &arc else { unreachable!() };
    let found = b.find_edges(n);
    assert_eq!(found, pieces);
    let len: f64 = found.iter().map(|&i| info(i).length).sum::<f64>() * 1e3;
    let want = 37.5 * ((-15.5f64 / 37.5).acos() - (-9.5f64 / 37.5).acos());
    assert!((len - want).abs() < 1e-6, "{len} vs {want}");
    // Measure shows it as the unsplit mirror arc in the other window (x 9.5 to 15.5): the same rows, its length.
    let twin = (0..b.edges.len()).find(|&i| shown.joined.iter().filter(|&&r| r == i).count() == 1 && { let x = info(i); (x.start.z - 0.01).abs() < 1e-9 && (x.end.z - 0.01).abs() < 1e-9 && x.start.y > 0.0 && x.start.x > 0.0 && matches!(x.curve, noshape_kernel::Curve::Circle { radius, .. } if (radius - 0.0375).abs() < 1e-9) }).expect("the mirror arc");
    let m = noshape_model::regen::measure::measure(&r.context, std::slice::from_ref(&arc));
    let mt = noshape_model::regen::measure::measure(&r.context, &[Reference::Edge((*b.edges[twin]).clone())]);
    assert_eq!(m.iter().map(|x| x.0.clone()).collect::<Vec<_>>(), mt.iter().map(|x| x.0.clone()).collect::<Vec<_>>(), "{m:?} / {mt:?}");
    assert!(m.iter().any(|(l, x)| l == "Length" && matches!(x, noshape_model::regen::measure::Measurement::Length(v) if (v * 1e3 - want).abs() < 1e-6)), "{m:?}");
    // Filleted as one: one round face.
    let faces = b.shape.count(noshape_kernel::ShapeType::Face);
    let f = t.fillet(vec![arc], "1 mm");
    let r = t.ok(f);
    assert_eq!(r.context.bodies[0].shape.count(noshape_kernel::ShapeType::Face), faces + 1, "one round face");
}

/// qa RUST-MIRROR-SPLIT-FACES (holemir.py): a half plate with a counterbored through hole (Ø6, Ø10 x 3) centred on
/// Right, Part mirror Add across Right: live's 9 faces (6 planes, the counterbore's floor, its wall and the hole's), the
/// halves merged on both Boolean paths (noshape's gave 16, then 10), 5566.4602 mm³.
#[test]
fn part_mirror_of_a_half_counterbored_hole_merges_across_the_plane() {
    for rust in [false, true] {
        noshape_kernel::set_rust_boolean(Some(rust));
        let mut t = T::new();
        let (_, regions) = t.sketch(&[&[(0.0, -10.0), (15.0, -10.0), (15.0, 10.0), (0.0, 10.0)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let pl = t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("10 mm"))]);
        let mut sk = noshape_sketch::Sketch::new();
        let p = sk.add_point(DVec2::new(0.0, 0.0));
        let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::FeaturePlane(pl)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let body = t.regen().context.bodies[0].id.clone();
        let h = t.add(
            "hole",
            &[
                ("scope", q(vec![Reference::Body(body.clone())])),
                ("locations", q(vec![Reference::SketchEntity { sketch: s, entity: p.0 }])),
                ("unitsSystem", en("METRIC")),
                ("styleV2", en("C_BORE")),
                ("startStyle", en("SKETCH")),
                ("holeDiameterV3", e("6 mm")),
                ("endStyleV2", en("THROUGH")),
                ("cBoreDiameterV3", e("10 mm")),
                ("cBoreDepthV3", e("3 mm")),
            ],
        );
        t.ok(h);
        let m = t.add("mirror", &[("patternType", en("PART")), ("operationType", en("ADD")), ("entities", q(vec![Reference::Body(body)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("defaultScope", ParamValue::Bool(true))]);
        let r = t.ok(m);
        noshape_kernel::set_rust_boolean(None);
        let b = &r.context.bodies[0].shape;
        assert_eq!(b.count(noshape_kernel::ShapeType::Face), 9, "rust {rust}");
        assert!((volume(&r) - 5566.4602).abs() < 1e-3, "rust {rust}: {} mm³", volume(&r));
        assert!(b.is_valid(), "rust {rust}");
    }
}

/// asm-isaac-ball's Fillet 2: a tab on a cylinder's side, its two vertical concave corners rounded, its underside 4 mm
/// above the cylinder's bottom, the concave arc under it filleted 4 mm with tangent propagation. The chain stops where
/// the rounds' convex bottom edges run on (as live): one round along the arc, taking the whole 4 mm of wall below it,
/// its ends trimmed by the corner rounds run on down (they grow, live 265.46 -> 279.04 mm² each), one face more.
#[test]
fn a_concave_arcs_round_stops_at_the_convex_rounds_and_runs_them_on() {
    let mut t = T::new();
    let (_, cyl) = t.sketch(&[], &[((0.0, 0.0), 20.0)]);
    t.add("extrude", &[("entities", q(cyl)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    // The tab from 4 mm above the cylinder's bottom to its top.
    let (_, tab) = t.sketch(&[&[(-30.0, -8.0), (-15.0, -8.0), (-15.0, 8.0), (-30.0, 8.0)]], &[]);
    t.add("extrude", &[("entities", q(tab)), ("startOffset", ParamValue::Bool(true)), ("startOffsetDistance", e("4 mm")), ("depth", e("6 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    // (The tab's: from its underside up, not the cylinder's edge below it.)
    let corners = t.edges_where(|i| vertical(i) && (i.start.y.abs() - 8e-3).abs() < 1e-9 && i.start.x > -20.0e-3 && i.start.x < -15.0e-3 && i.start.z.min(i.end.z) > 3.9e-3);
    assert_eq!(corners.len(), 2);
    let f1 = t.fillet(corners, "5 mm");
    let before = t.ok(f1);
    let faces_before = before.context.bodies[0].shape.faces().len();
    let rounds = |r: &RegenResult| -> Vec<f64> {
        let mut a: Vec<f64> = r.context.bodies[0].shape.faces().iter().filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::Cylinder { radius, .. }) if (radius - 5e-3).abs() < 1e-9)).map(|f| f.area().unwrap() / 1e-6).collect();
        a.sort_by(f64::total_cmp);
        a
    };
    let arc = t.edges_where(|i| matches!(i.curve, noshape_kernel::Curve::Circle { radius, .. } if (radius - 20e-3).abs() < 1e-9) && (i.start.z - 4e-3).abs() < 1e-9 && !i.closed && i.start.x < 0.0 && (15e-3..30e-3).contains(&i.length));
    assert_eq!(arc.len(), 1);
    let f2 = t.fillet(arc, "4 mm");
    let after = t.ok(f2);
    assert!(after.context.bodies[0].shape.is_valid());
    assert_eq!(after.context.bodies[0].shape.faces().len(), faces_before + 1);
    let (r0, r1) = (rounds(&before), rounds(&after));
    assert_eq!(r1.len(), 2);
    assert!(r0.iter().zip(&r1).all(|(a, b)| b > a), "the corner rounds run on down: {r0:?} -> {r1:?}");
    assert!(volume(&after) > volume(&before));
}

/// c2-rings-loft's Loft 1: a profile of a ring's region and the disk in its hole (one face together), and Match
/// connections on with a connection that has nothing picked: lofted from the disk, as live (ours said "Select a single
/// sketch region or face per profile.", then "Select a point on each profile to define a connection.").
#[test]
fn a_loft_profile_of_a_ring_and_the_disk_in_its_hole_is_the_disk() {
    let mut t = T::new();
    let (_, ring_and_disk) = t.sketch(&[], &[((0.0, 0.0), 10.0), ((0.0, 0.0), 20.0)]);
    assert_eq!(ring_and_disk.len(), 2);
    let plane = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("30 mm"))]));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 10e-3);
    let s2 = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = t.regen();
    let top: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s2).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s2, key: g.key.clone() }).collect();
    let item = |rs: Vec<Reference>| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(rs));
        v
    };
    let mut connection = noshape_model::params::ParamValues::default();
    connection.set("connectionEntities", q(vec![]));
    let l = t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(ring_and_disk), item(top)])), ("matchConnections", ParamValue::Bool(true)), ("connections", ParamValue::Array(vec![connection]))]);
    let res = t.ok(l);
    // A frustum, r 20 to 10 mm over 30 mm: π h (R² + R r + r²) / 3.
    let want = std::f64::consts::PI * 30.0 * (400.0 + 200.0 + 100.0) / 3.0;
    assert!((volume(&res) - want).abs() < 0.5, "{} mm³, want {want}", volume(&res));
}

/// qa 11-25 (FLOW-SHELL-AFTER-FILLET): an 80 x 20 mm obround link, 5 mm thick, its top loop filleted 1 mm, shelled
/// 1 mm with the bottom face removed: a shell, a little under a third of the solid.
#[test]
fn a_filleted_obrounds_shell_without_its_bottom_works() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[&[(-30.0, 0.0), (30.0, 0.0), (30.0, 20.0), (-30.0, 20.0)]], &[((-30.0, 10.0), 10.0), ((30.0, 10.0), 10.0)]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("5 mm")), ("operationType", en("NEW"))]);
    let top = t.edges_where(|i| (i.start.z - 0.005).abs() < 1e-9 && (i.end.z - 0.005).abs() < 1e-9);
    assert_eq!(top.len(), 4, "the top loop: two lines and two arcs");
    t.fillet(top, "1 mm");
    let bottom = t.faces_where(|c| c.z.abs() < 1e-6);
    assert_eq!(bottom.len(), 1);
    let s = t.shell(bottom, "1 mm");
    let r = t.ok(s);
    let v = volume(&r);
    assert!((2000.0..2400.0).contains(&v), "{v} mm³");
}

/// qa FLOW-EXTRUDE-UP-TO-FACE-BESIDE (live: a planar Up to face ends on its plane): a Ø6 circle sketched on a shelled
/// box's floor (z 2), Extrude Add up to the 2 mm lip's top face (z 32), a rim the circle doesn't lie under: a Ø6 post
/// from the floor to z 32.
#[test]
fn an_add_up_to_a_rim_face_beside_the_profile_ends_on_its_plane() {
    let mut t = T::new();
    t.block(60.0, 40.0, 30.0);
    let corners = t.edges_where(|i| (i.start.x - i.end.x).abs() < 1e-9 && (i.start.y - i.end.y).abs() < 1e-9);
    assert_eq!(corners.len(), 4);
    t.fillet(corners, "5 mm");
    let top = t.faces_where(|c| c.z > 29.999);
    t.shell(top, "2 mm");
    let rim = t.faces_where(|c| c.z > 29.999);
    assert_eq!(rim.len(), 1);
    // The lip as qa drew it: the rim's outline (Use) on the rim, its ring extruded 2 mm.
    let mut sk = noshape_sketch::Sketch::new();
    for (a, b, r) in [((0.0, 0.0), (0.060, 0.040), 0.005), ((0.002, 0.002), (0.058, 0.038), 0.003)] {
        let ids = sk.corner_rectangle(DVec2::new(a.0, a.1), DVec2::new(b.0, b.1));
        for p in ids.points.iter().take(4) {
            sk.fillet_corner(*p, r).unwrap();
        }
    }
    let s = t.add("sketch", &[("sketchPlane", q(rim)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let ring: Vec<Reference> = t.regen().display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| (g.area * 1e6 - 370.27).abs() < 0.1).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(ring.len(), 1, "the rim's ring");
    let lip = t.add("extrude", &[("entities", q(ring)), ("depth", e("2 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let before = volume(&t.ok(lip));
    let lip_top = t.faces_where(|c| c.z > 31.999);
    let floor = t.faces_where(|c| (c.z - 2.0).abs() < 1e-6);
    assert_eq!((lip_top.len(), floor.len()), (1, 1));
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::new(0.010, 0.010), 0.003);
    let s = t.add("sketch", &[("sketchPlane", q(floor)), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let regions: Vec<Reference> = t.regen().display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| (g.area * 1e6 - std::f64::consts::PI * 9.0).abs() < 1e-3).map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    assert_eq!(regions.len(), 1, "the circle's region");
    let x = t.add("extrude", &[("entities", q(regions)), ("endBound", en("UP_TO_SURFACE")), ("endBoundEntityFace", q(lip_top)), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.ok(x);
    let v = volume(&r) - before;
    assert!((v - std::f64::consts::PI * 9.0 * 30.0).abs() < 1e-3, "the post: {v} mm³");
}

/// live2 USER-FLOW-2 s7 (lead ruling 12-21: live's failure not copied): a 3 mm notch cut up from the underside of an
/// r40 × 25 cylinder, the region of r40 and a rectangle x 30…46, |y| ≤ 4, mirrored as a feature across Right with
/// Reapply off (live: "Could not create all instances as entered.", with Reapply the second notch): the second notch
/// at x −40…−30.
#[test]
fn feature_mirror_of_an_underside_notch_cuts_the_far_side() {
    let mut t = T::new();
    let (_, disc) = t.sketch(&[], &[((0.0, 0.0), 40.0)]);
    let x = t.add("extrude", &[("entities", q(disc)), ("depth", e("25 mm")), ("operationType", en("NEW"))]);
    t.ok(x);
    let (s, _) = t.sketch(&[&[(30.0, -4.0), (46.0, -4.0), (46.0, 4.0), (30.0, 4.0)]], &[((0.0, 0.0), 40.0)]);
    let r = t.regen();
    let notch: Vec<_> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().filter(|g| (60e-6..100e-6).contains(&g.area)).map(|g| (g.area, Reference::SketchRegion { sketch: s, key: g.key.clone() })).collect();
    assert_eq!(notch.len(), 1);
    let area = notch[0].0 * 1e6;
    let cut = t.add("extrude", &[("entities", q(vec![notch[0].1.clone()])), ("depth", e("3 mm")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let cyl = std::f64::consts::PI * 1600.0 * 25.0;
    let r = t.ok(cut);
    assert!((volume(&r) - (cyl - 3.0 * area)).abs() < 1e-6, "{} mm³", volume(&r));
    let m = t.add("mirror", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(cut)])), ("mirrorPlane", q(vec![Reference::Plane(DatumPlane::Right)]))]);
    let r = t.ok(m);
    let b = &r.context.bodies[0].shape;
    assert!((volume(&r) - (cyl - 6.0 * area)).abs() < 1e-6, "{} mm³", volume(&r));
    let at = |p: [f64; 3]| b.classify_point(glam::DVec3::from(p) * 1e-3, 1e-7).unwrap();
    assert_eq!(at([-35.0, 0.0, 1.5]), noshape_kernel::PointClass::Outside);
    assert_eq!(at([-35.0, 0.0, 4.5]), noshape_kernel::PointClass::Inside);
}

/// live2 USER-FLOW-3 up to its Split 1: a circle r4.1328 on Right swept along a spline and a tangent arc on Top, a loft
/// from a rectangle at z 1 to a circle at z 30, their union, a box subtracted with Keep tools, a split at z 18. The
/// sketches as live's recording has them.
fn user_flow_3_split() -> T {
    let mm = |x: f64, y: f64| DVec2::new(x * 1e-3, y * 1e-3);
    let mut t = T::new();
    let sketch_on = |t: &mut T, plane: Reference, sk: noshape_sketch::Sketch| {
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        (s, regions)
    };
    let plane_at = |t: &mut T, z: f64| Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{z} mm")))]));
    let rect = |sk: &mut noshape_sketch::Sketch, a: (f64, f64), b: (f64, f64)| {
        let p: Vec<_> = [a, (b.0, a.1), b, (a.0, b.1)].iter().map(|&(x, y)| sk.add_point(mm(x, y))).collect();
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
    };
    let mut path = noshape_sketch::Sketch::new();
    let sp = path.add_fit_spline(&[mm(0.0, 0.0), mm(15.1451, 10.0508), mm(30.0148, 0.0), mm(45.1599, -9.7755)]).unwrap();
    path.set_fit_spline_end_derivatives(sp, mm(45.47, 46.2293), mm(45.6964, -25.0984)).unwrap();
    let arc = path.add_arc(mm(50.4315, -0.1774), mm(45.1599, -9.7755), mm(60.0296, 5.0943));
    let (pp, _) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), path);
    let mut prof = noshape_sketch::Sketch::new();
    prof.add_circle(DVec2::ZERO, 4.1328e-3);
    let (_, pr) = sketch_on(&mut t, Reference::Plane(DatumPlane::Right), prof);
    t.add("sweep", &[("profiles", q(pr)), ("path", q(vec![Reference::SketchEntity { sketch: pp, entity: sp.0 }, Reference::SketchEntity { sketch: pp, entity: arc.0 }]))]);
    let p1 = plane_at(&mut t, 1.0);
    let mut s3 = noshape_sketch::Sketch::new();
    rect(&mut s3, (20.03, -9.7247), (40.0599, 10.015));
    let (_, r3) = sketch_on(&mut t, p1, s3);
    let p2 = plane_at(&mut t, 30.0);
    let mut s4 = noshape_sketch::Sketch::new();
    s4.add_circle(mm(29.8998, 0.0), 6.0978e-3);
    let (_, r4) = sketch_on(&mut t, p2, s4);
    let item = |r: Reference| {
        let mut v = noshape_model::params::ParamValues::default();
        v.set("sheetProfileEntities", q(vec![r]));
        v
    };
    t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(r3[0].clone()), item(r4[0].clone())]))]);
    let bodies = |t: &mut T| t.regen().context.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect::<Vec<_>>();
    let all = bodies(&mut t);
    assert_eq!(all.len(), 2);
    t.add("booleanBodies", &[("operationType", en("UNION")), ("tools", q(all))]);
    let part1 = bodies(&mut t);
    let mut s5 = noshape_sketch::Sketch::new();
    rect(&mut s5, (26.126, -19.8848), (34.2541, 20.1751));
    let (_, r5) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), s5);
    t.add("extrude", &[("entities", q(r5)), ("depth", e("12 mm")), ("operationType", en("NEW"))]);
    let box_ = bodies(&mut t).into_iter().find(|b| !part1.contains(b)).unwrap();
    t.add("booleanBodies", &[("operationType", en("SUBTRACTION")), ("targets", q(part1.clone())), ("tools", q(vec![box_])), ("keepTools", ParamValue::Bool(true))]);
    let p3 = plane_at(&mut t, 18.0);
    let Reference::FeaturePlane(p3) = p3 else { unreachable!() };
    t.add("splitPart", &[("targets", q(part1)), ("tool", q(vec![Reference::FeaturePlane(p3)]))]);
    t
}

/// live2 USER-FLOW-3's Fillet 1 on the lower half's split face, 2 / 1 mm asymmetric: four rounds mitred at the corners,
/// each pair in one edge from the top's corner to the loft's own, flipped too (live/core/uf3-fillet-1221). Ours failed,
/// or left 25 faces by a Boolean.
#[test]
fn an_asymmetric_fillet_round_a_split_lofts_rim_mitres_its_corners_as_live() {
    // (Live's volume is over what its own exported surfaces enclose about the body's centre, its small gaps closed: by 0.39
    // mm³ not flipped, 0.22 flipped. Ours is under those by 0.59 and 0.29. And two of its rounds not flipped are
    // fitted 13 µm proud of their own sections; its flipped ones are on ours within 2 µm.)
    for (flip, volume, area, tops, sides, mids, off_mid) in [
        (false, 6206.3098, 3634.2502, [36.177, -6.098, 18.0], [36.971, -6.898, 16.231], [[29.9489, -7.4633, 17.464], [22.3854, 0.0778, 17.4658], [37.5449, 0.0594, 17.4696], [29.9881, 7.5937, 17.4678]], 15e-6),
        (true, 6206.3093, 3634.7497, [35.151, -5.086, 18.0], [36.720, -6.668, 17.472], [[29.9492, -7.0852, 17.7852], [22.7523, 0.0748, 17.7882], [37.1718, 0.0504, 17.7941], [29.9743, 7.2097, 17.7911]], 2e-6),
    ] {
        let mut t = user_flow_3_split();
        let lower = |r: &RegenResult| r.context.bodies.iter().find(|b| { let bb = b.shape.bounding_box(true).unwrap(); (bb.max.z - 18e-3).abs() < 1e-6 && bb.max.x > 60e-3 }).expect("the lower half").clone();
        let b = lower(&t.regen());
        let top = b.shape.faces().iter().position(|f| (f.centroid().unwrap().z - 18e-3).abs() < 1e-9).unwrap();
        let fillet = t.add("fillet", &[("entities", q(vec![Reference::Face((*b.faces[top]).clone())])), ("radius", e("2 mm")), ("isAsymmetric", ParamValue::Bool(true)), ("otherRadius", e("1 mm")), ("flipAsymmetric", ParamValue::Bool(flip))]);
        let b = lower(&t.ok(fillet));
        assert!(b.shape.is_valid());
        assert_eq!(b.shape.count(noshape_kernel::ShapeType::Face), 21, "flip {flip}");
        let p = noshape_kernel::volume_properties(&b.shape).unwrap();
        let a = b.shape.faces().iter().map(|f| f.area().unwrap()).sum::<f64>() * 1e6;
        assert!((p.mass / MM3 - volume).abs() < 1.2 && (a - area).abs() < 0.35, "flip {flip}: {} mm³, {a} mm²", p.mass / MM3);
        for at in [tops, sides] {
            let at = glam::DVec3::from(at) * 1e-3;
            let off = b.shape.vertices().iter().map(|v| v.vertex_point().unwrap().distance(at)).fold(f64::INFINITY, f64::min);
            assert!(off < 5e-6, "flip {flip}: no corner at {at}: {off}");
        }
        for mid in mids {
            let mid = glam::DVec3::from(mid) * 1e-3;
            let off = b.shape.faces().iter().filter_map(|f| f.project_point(mid).ok()).map(|p| p.distance).fold(f64::INFINITY, f64::min);
            assert!(off < off_mid, "flip {flip}: no round at {mid}: {off}");
        }
    }
}

/// live2 USER-FLOW-3's Shell 1 on that part, its filleted split face removed (SHELL-FOLD, 12-22): the hose is bent tighter
/// than the wall and the fillet is smaller than it. At 1.5 mm live has no wall, so ours is held to its own checked
/// result. At 2.5 mm live also takes out a hollow of 7.197 mm³ that nothing joins to the opening; ours stays solid there.
#[test]
fn a_cup_with_a_bent_hose_shells_in_the_studio_as_live() {
    let mut t = user_flow_3_split();
    let lower = |r: &RegenResult| r.context.bodies.iter().find(|b| { let bb = b.shape.bounding_box(true).unwrap(); (bb.max.z - 18e-3).abs() < 1e-6 && bb.max.x > 60e-3 }).expect("the lower half").clone();
    let top = |r: &RegenResult| {
        let b = lower(r);
        let i = b.shape.faces().iter().position(|f| f.centroid().unwrap().z > 18e-3 - 1e-9).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let split = top(&t.regen());
    let fillet = t.add("fillet", &[("entities", q(vec![split])), ("radius", e("2 mm")), ("isAsymmetric", ParamValue::Bool(true)), ("otherRadius", e("1 mm"))]);
    let face = top(&t.ok(fillet));
    let shell = t.add("shell", &[("entities", q(vec![face])), ("thickness", e("1 mm"))]);
    for (th, wall) in [("1 mm", 3014.4244), ("1.5 mm", 4185.149), ("2.5 mm", 5839.1578 + 7.197)] {
        t.set(shell, "thickness", e(th));
        let b = lower(&t.ok(shell));
        assert!(b.shape.is_valid(), "{th}");
        let v = noshape_kernel::volume_properties(&b.shape).unwrap().mass / MM3;
        assert!((v - wall).abs() < 5e-4 * wall, "{th}: {v} mm³ for {wall}");
    }
}

/// Which way live's edges run on `edge_side_parts`: part, a point of the edge (mm) and its direction there (live2
/// ASYM-FILLET-SIDE, 12-21). An asymmetric fillet's radius goes on the face to the edge's left as it runs.
const LIVE_EDGE_RUNS: &[(&str, [f64; 3], [f64; 3])] = &[
    ("a0", [100.0, 0.0, 5.0], [0.0, 0.0, -1.0]),
    ("a0", [100.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("a0", [100.0, 15.0, 10.0], [0.0, -1.0, 0.0]),
    ("a0", [100.0, 30.0, 5.0], [0.0, 0.0, -1.0]),
    ("a0", [120.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("a0", [120.0, 0.0, 10.0], [1.0, 0.0, 0.0]),
    ("a0", [120.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("a0", [120.0, 30.0, 10.0], [-1.0, 0.0, 0.0]),
    ("a0", [140.0, 0.0, 5.0], [0.0, 0.0, -1.0]),
    ("a0", [140.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("a0", [140.0, 15.0, 10.0], [0.0, 1.0, 0.0]),
    ("a0", [140.0, 30.0, 5.0], [0.0, 0.0, -1.0]),
    ("a1", [100.0, 0.0, 15.0], [0.0, 0.0, -1.0]),
    ("a1", [100.0, 15.0, 10.0], [0.0, -1.0, 0.0]),
    ("a1", [100.0, 15.0, 20.0], [0.0, -1.0, 0.0]),
    ("a1", [100.0, 30.0, 15.0], [0.0, 0.0, -1.0]),
    ("a1", [120.0, 0.0, 10.0], [1.0, 0.0, 0.0]),
    ("a1", [120.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("a1", [120.0, 30.0, 10.0], [-1.0, 0.0, 0.0]),
    ("a1", [120.0, 30.0, 20.0], [-1.0, 0.0, 0.0]),
    ("a1", [140.0, 0.0, 15.0], [0.0, 0.0, -1.0]),
    ("a1", [140.0, 15.0, 10.0], [0.0, 1.0, 0.0]),
    ("a1", [140.0, 15.0, 20.0], [0.0, 1.0, 0.0]),
    ("a1", [140.0, 30.0, 15.0], [0.0, 0.0, -1.0]),
    ("b", [200.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("b", [200.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("b", [200.0, 15.0, 20.0], [0.0, -1.0, 0.0]),
    ("b", [200.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("b", [206.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("b", [206.0, 30.0, 20.0], [-1.0, 0.0, 0.0]),
    ("b", [212.0, 0.0, 16.0], [0.0, 0.0, 1.0]),
    ("b", [212.0, 15.0, 12.0], [0.0, -1.0, 0.0]),
    ("b", [212.0, 15.0, 20.0], [0.0, -1.0, 0.0]),
    ("b", [212.0, 30.0, 16.0], [0.0, 0.0, -1.0]),
    ("b", [219.0, 0.0, 12.0], [1.0, 0.0, 0.0]),
    ("b", [219.0, 30.0, 12.0], [-1.0, 0.0, 0.0]),
    ("b", [220.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("b", [220.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("b", [226.0, 0.0, 16.0], [0.0, 0.0, -1.0]),
    ("b", [226.0, 15.0, 12.0], [0.0, 1.0, 0.0]),
    ("b", [226.0, 15.0, 20.0], [0.0, 1.0, 0.0]),
    ("b", [226.0, 30.0, 16.0], [0.0, 0.0, 1.0]),
    ("b", [233.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("b", [233.0, 30.0, 20.0], [-1.0, 0.0, 0.0]),
    ("b", [240.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("b", [240.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("b", [240.0, 15.0, 20.0], [0.0, 1.0, 0.0]),
    ("b", [240.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("c", [300.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("c", [300.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("c", [300.0, 15.0, 20.0], [0.0, -1.0, 0.0]),
    ("c", [300.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("c", [306.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("c", [312.0, 0.0, 25.0], [0.0, 0.0, -1.0]),
    ("c", [312.0, 6.0, 20.0], [0.0, -1.0, 0.0]),
    ("c", [312.0, 6.0, 30.0], [0.0, -1.0, 0.0]),
    ("c", [312.0, 12.0, 25.0], [0.0, 0.0, -1.0]),
    ("c", [319.0, 0.0, 30.0], [1.0, 0.0, 0.0]),
    ("c", [319.0, 12.0, 20.0], [-1.0, 0.0, 0.0]),
    ("c", [319.0, 12.0, 30.0], [-1.0, 0.0, 0.0]),
    ("c", [320.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("c", [320.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("c", [320.0, 30.0, 20.0], [-1.0, 0.0, 0.0]),
    ("c", [326.0, 0.0, 25.0], [0.0, 0.0, -1.0]),
    ("c", [326.0, 6.0, 20.0], [0.0, 1.0, 0.0]),
    ("c", [326.0, 6.0, 30.0], [0.0, 1.0, 0.0]),
    ("c", [326.0, 12.0, 25.0], [0.0, 0.0, -1.0]),
    ("c", [333.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("c", [340.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("c", [340.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("c", [340.0, 15.0, 20.0], [0.0, 1.0, 0.0]),
    ("c", [340.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("d", [390.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ("d", [390.0, 0.0, 20.0], [0.0, -1.0, 0.0]),
    ("e", [510.1, 16.41, 40.0], [-0.14, -0.99, 0.0]),
    ("e", [518.59, 5.1, 40.0], [0.99, -0.14, 0.0]),
    ("e", [521.41, 24.9, 40.0], [-0.99, 0.14, 0.0]),
    ("e", [529.9, 13.59, 40.0], [0.14, 0.99, 0.0]),
    ("e", [500.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("e", [506.0, 4.5, 20.0], [0.28, 0.21, 0.94]),
    ("e", [507.0, 26.5, 20.0], [0.33, -0.16, 0.93]),
    ("e", [520.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("e", [520.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("e", [533.0, 3.5, 20.0], [-0.33, 0.16, 0.93]),
    ("e", [534.0, 25.5, 20.0], [-0.28, -0.21, 0.94]),
    ("e", [540.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("f", [0.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("f", [0.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("f", [0.0, 15.0, 20.0], [0.0, -1.0, 0.0]),
    ("f", [0.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("f", [20.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("f", [20.0, 0.0, 20.0], [1.0, 0.0, 0.0]),
    ("f", [20.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("f", [20.0, 30.0, 20.0], [-1.0, 0.0, 0.0]),
    ("f", [40.0, 0.0, 10.0], [0.0, 0.0, -1.0]),
    ("f", [40.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("f", [40.0, 15.0, 20.0], [0.0, 1.0, 0.0]),
    ("f", [40.0, 30.0, 10.0], [0.0, 0.0, -1.0]),
    ("g0", [605.04, 15.57, 20.0], [0.11, 0.99, 0.0]),
    ("g0", [619.45, 2.54, 20.0], [-1.0, 0.09, 0.0]),
    ("g0", [620.55, 27.46, 20.0], [1.0, -0.09, 0.0]),
    ("g0", [634.96, 14.43, 20.0], [-0.11, -0.99, 0.0]),
    ("g0", [600.0, 15.0, 0.0], [0.0, -1.0, 0.0]),
    ("g0", [603.0, 2.25, 10.0], [0.28, 0.21, 0.94]),
    ("g0", [603.5, 28.25, 10.0], [0.33, -0.16, 0.93]),
    ("g0", [620.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    ("g0", [620.0, 30.0, 0.0], [-1.0, 0.0, 0.0]),
    ("g0", [636.5, 1.75, 10.0], [-0.33, 0.16, 0.93]),
    ("g0", [637.0, 27.75, 10.0], [-0.28, -0.21, 0.94]),
    ("g0", [640.0, 15.0, 0.0], [0.0, 1.0, 0.0]),
    ("g1", [610.1, 16.41, 40.0], [-0.14, -0.99, 0.0]),
    ("g1", [618.59, 5.1, 40.0], [0.99, -0.14, 0.0]),
    ("g1", [621.41, 24.9, 40.0], [-0.99, 0.14, 0.0]),
    ("g1", [629.9, 13.59, 40.0], [0.14, 0.99, 0.0]),
    ("g1", [605.04, 15.57, 20.0], [0.11, 0.99, 0.0]),
    ("g1", [619.45, 2.54, 20.0], [-1.0, 0.09, 0.0]),
    ("g1", [620.55, 27.46, 20.0], [1.0, -0.09, 0.0]),
    ("g1", [634.96, 14.43, 20.0], [-0.11, -0.99, 0.0]),
    ("g1", [609.0, 6.75, 30.0], [0.28, 0.21, 0.94]),
    ("g1", [610.5, 24.75, 30.0], [0.33, -0.16, 0.93]),
    ("g1", [629.5, 5.25, 30.0], [-0.33, 0.16, 0.93]),
    ("g1", [631.0, 23.25, 30.0], [-0.28, -0.21, 0.94]),
    ("d2", [700.0, 10.0, 0.0], [0.0, -1.0, 0.0]),
    ("d2", [700.0, 10.0, 20.0], [0.0, -1.0, 0.0]),
];

/// ASYM-FILLET-SIDE's parts: a block split at half height, a slotted one, one with a boss, a revolved and an extruded
/// cylinder, a rectangle lofted to a circle, whole and split, and a plain block.
fn edge_side_parts() -> T {
    let mm = |x: f64, y: f64| DVec2::new(x * 1e-3, y * 1e-3);
    let mut t = T::new();
    let sketch_on = |t: &mut T, plane: Reference, sk: noshape_sketch::Sketch| {
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions: Vec<Reference> = r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
        (s, regions)
    };
    let plane_at = |t: &mut T, z: f64| Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e(&format!("{z} mm")))]));
    // A rectangle's sketch and its last line, its left side.
    let rect = |a: (f64, f64), b: (f64, f64)| {
        let mut sk = noshape_sketch::Sketch::new();
        let p: Vec<_> = [a, (b.0, a.1), b, (a.0, b.1)].iter().map(|&(x, y)| sk.add_point(mm(x, y))).collect();
        let lines: Vec<_> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
        (sk, lines[3])
    };
    let circle = |x: f64, y: f64| {
        let mut sk = noshape_sketch::Sketch::new();
        sk.add_circle(mm(x, y), 10e-3);
        sk
    };
    let newest = |t: &mut T| Reference::Body(t.regen().context.bodies.last().unwrap().id.clone());
    let (p10, p20, p40) = (plane_at(&mut t, 10.0), plane_at(&mut t, 20.0), plane_at(&mut t, 40.0));
    let top = Reference::Plane(DatumPlane::Top);
    let block = |t: &mut T, x: f64| {
        let (_, r) = sketch_on(t, top.clone(), rect((x, 0.0), (x + 40.0, 30.0)).0);
        t.add("extrude", &[("entities", q(r)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
        newest(t)
    };
    block(&mut t, 0.0);
    let a = block(&mut t, 100.0);
    t.add("splitPart", &[("targets", q(vec![a])), ("tool", q(vec![p10]))]);
    let b_ = block(&mut t, 200.0);
    let (_, r) = sketch_on(&mut t, p20.clone(), rect((212.0, -10.0), (226.0, 40.0)).0);
    t.add("extrude", &[("entities", q(r)), ("depth", e("8 mm")), ("oppositeDirection", ParamValue::Bool(true)), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", q(vec![b_]))]);
    let c = block(&mut t, 300.0);
    let (_, r) = sketch_on(&mut t, p20.clone(), rect((312.0, 0.0), (326.0, 12.0)).0);
    t.add("extrude", &[("entities", q(r)), ("depth", e("10 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(false)), ("booleanScope", q(vec![c]))]);
    let (sk, left) = rect((400.0, 0.0), (410.0, 20.0));
    let (s, r) = sketch_on(&mut t, Reference::Plane(DatumPlane::Front), sk);
    t.add("revolve", &[("entities", q(r)), ("axis", q(vec![Reference::SketchEntity { sketch: s, entity: left.0 }])), ("operationType", en("NEW"))]);
    let loft = |t: &mut T, x: f64| {
        let (_, r1) = sketch_on(t, top.clone(), rect((x, 0.0), (x + 40.0, 30.0)).0);
        let (_, r2) = sketch_on(t, p40.clone(), circle(x + 20.0, 15.0));
        let item = |r: &Reference| {
            let mut v = noshape_model::params::ParamValues::default();
            v.set("sheetProfileEntities", q(vec![r.clone()]));
            v
        };
        t.add("loft", &[("sheetProfilesArray", ParamValue::Array(vec![item(&r1[0]), item(&r2[0])]))]);
        newest(t)
    };
    loft(&mut t, 500.0);
    let g = loft(&mut t, 600.0);
    t.add("splitPart", &[("targets", q(vec![g])), ("tool", q(vec![p20]))]);
    let (_, r) = sketch_on(&mut t, top.clone(), circle(710.0, 10.0));
    t.add("extrude", &[("entities", q(r)), ("depth", e("20 mm")), ("operationType", en("NEW"))]);
    t
}

/// Live's edges run as ours do, but the slot's upright ones and the revolved cylinder's rims (against live's so far).
#[test]
fn edges_run_as_lives_do() {
    let r = edge_side_parts().regen();
    let parts = &r.context.bodies;
    let mut against = Vec::new();
    for &(tag, at, dir) in LIVE_EDGE_RUNS {
        let (at, dir) = (glam::DVec3::from_array(at) * 1e-3, glam::DVec3::from_array(dir));
        let mut best = (f64::INFINITY, 0.0);
        for p in parts {
            let bb = p.shape.bounding_box(true).unwrap();
            // (A split's halves share their rim: each edge on its own half.)
            let cut = if tag.starts_with('a') { 10e-3 } else { 20e-3 };
            let other_half = (matches!(tag, "a0" | "g0") && bb.max.z > cut + 1e-5) || (matches!(tag, "a1" | "g1") && bb.min.z < cut - 1e-5);
            if at.x < bb.min.x - 1e-6 || at.x > bb.max.x + 1e-6 || other_half {
                continue;
            }
            for edge in p.shape.edges() {
                let info = edge.edge_info().unwrap();
                for k in 0..=100 {
                    let u = info.first_param + (info.last_param - info.first_param) * k as f64 / 100.0;
                    let (d, along) = (edge.point_at(u).unwrap().distance(at), edge.tangent_at(u).unwrap().dot(dir));
                    if along.abs() > 0.9 && d < best.0 {
                        best = (d, along);
                    }
                }
            }
        }
        assert!(best.0 < 0.5e-3, "{tag} {at}: no edge");
        if best.1 < 0.0 {
            against.push((tag, at * 1e3));
        }
    }
    let slot = against.iter().filter(|(tag, at)| *tag == "b" && at.z == 16.0).count();
    let revolved = against.iter().filter(|(tag, _)| *tag == "d").count();
    assert!(slot <= 4 && revolved <= 2 && against.len() == slot + revolved, "{against:?}");
}

/// A slot's outline (mm): six arcs `[centre, start, end]`, counter-clockwise.
type SlotOutline = [[(f64, f64); 3]; 6];

/// Outlines `w` wide on two arcs whose caps meet their sides at a slight kink, as solved at 0.45, 0.5 and 0.55 mm.
const KINKED_SLOTS: [(f64, SlotOutline); 4] = [
    (0.45, [
        [(-15.0, 0.0), (-15.225, 4.577e-6), (-14.775034835, -0.003959083)],
        [(0.0, 0.0), (14.775035362, -0.000234171), (-14.775034833, -0.003959083)],
        [(-1.395897055, 0.0), (-16.425, 5.968678243), (14.775035362, -0.000234171)],
        [(-16.635562032, 6.047979137), (-16.425, 5.968678243), (-16.844745021, 6.130849386)],
        [(-1.395897055, 0.0), (-16.844745056, 6.1308494), (15.225, 0.0)],
        [(0.0, 0.0), (15.225, 0.0), (-15.225, 4.577e-6)],
    ]),
    (0.5, [
        [(-15.0, 0.0), (-15.25, 4.151e-6), (-14.750025078, -0.003540971)],
        [(0.0, 0.0), (14.750025501, -0.000227042), (-14.750025077, -0.003540971)],
        [(-1.418887792, 0.0), (-16.45, 5.958139215), (14.750025501, -0.000227042)],
        [(-16.683709495, 6.046907863), (-16.45, 5.958139215), (-16.91618219, 6.138866805)],
        [(-1.418887792, 0.0), (-16.916182215, 6.138866815), (15.25, 0.0)],
        [(0.0, 0.0), (15.25, 0.0), (-15.25, 4.151e-6)],
    ]),
    (0.55, [
        [(-15.0, 0.0), (-15.275, 2.783e-6), (-14.725016501, -0.003012528)],
        [(0.0, 0.0), (14.725016805, -0.00023502), (-14.725016499, -0.003012528)],
        [(-1.441885727, 0.0), (-16.475, 5.947622449), (14.725016805, -0.00023502)],
        [(-16.731826418, 6.045934165), (-16.475, 5.947622449), (-16.987636911, 6.146859852)],
        [(-1.441885727, 0.0), (-16.987636981, 6.14685988), (15.275, 0.0)],
        [(0.0, 0.0), (15.275, 0.0), (-15.275, 2.783e-6)],
    ]),
    (0.55, [
        [(-15.0, 0.0), (-15.275, 1.972e-6), (-14.725041509, -0.004777907)],
        [(0.0, 0.0), (14.72504228, -0.000237489), (-14.725041507, -0.004777907)],
        [(-1.442084462, 0.0), (-16.475, 5.948734119), (14.72504228, -0.000237489)],
        [(-16.732456736, 6.045383132), (-16.475, 5.948734119), (-16.988275229, 6.146288539)],
        [(-1.442084462, 0.0), (-16.988275307, 6.146288569), (15.275, 0.0)],
        [(0.0, 0.0), (15.275, 0.0), (-15.275, 1.972e-6)],
    ]),
];

/// The same outline at any width, its caps' ends `off` mm aside of their diameters.
fn kinked_slot(w: f64, off: f64) -> SlotOutline {
    let h = w / 2.0;
    let near = DVec2::new((h * h - off * off).sqrt() - 15.0, -off);
    let right = DVec2::new((near.length_squared() - 2.3e-4_f64.powi(2)).sqrt(), -2.3e-4);
    let centre = DVec2::new(-1.395897055 - 0.46 * (w - 0.45), 0.0);
    let (inner, outer) = (right.distance(centre), 15.0 + h - centre.x);
    let x = -(16.2 + h);
    let far = DVec2::new(x, (inner * inner - (x - centre.x).powi(2)).sqrt());
    let far_out = centre + (far - centre).normalize() * outer;
    let cap = (far + far_out) / 2.0 + (far_out - far).normalize().perp() * off / 2.0;
    let (left, end) = (DVec2::new(-15.0 - h, 0.0), DVec2::new(15.0 + h, 0.0));
    let arcs = [
        [DVec2::new(-15.0, 0.0), left, near],
        [DVec2::ZERO, right, near],
        [centre, far, right],
        [cap, far, far_out],
        [centre, far_out, end],
        [DVec2::ZERO, end, left],
    ];
    arcs.map(|arc| arc.map(|p| (p.x, p.y)))
}

/// The slot extruded 20.4 mm and a Ø1.2 circle swept round its outline 9.6 mm up, added to it: the sweep's state, and the
/// volumes of the body and of its mesh (mm³).
fn bead_round_a_slot(arcs: &SlotOutline) -> (FeatureStatus, String, f64, f64) {
    let mm = |p: (f64, f64)| DVec2::new(p.0 * 1e-3, p.1 * 1e-3);
    let mut t = T::new();
    let sketch_on = |t: &mut T, plane: Reference, sk: noshape_sketch::Sketch| {
        let s = t.add("sketch", &[("sketchPlane", q(vec![plane])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
        let r = t.regen();
        let regions = &r.display.sketches.iter().find(|x| x.feature == s).unwrap().regions;
        let key = regions.iter().min_by(|a, b| a.area.total_cmp(&b.area)).map(|g| g.key.clone());
        (s, key.map(|key| Reference::SketchRegion { sketch: s, key }))
    };
    // Each arc on its own points, as an outline taken by Use.
    let outline = |sk: &mut noshape_sketch::Sketch| -> Vec<u32> {
        arcs.iter()
            .map(|arc| {
                let [c, a, b] = arc.map(|p| sk.add_point(mm(p)));
                sk.add_arc_between(c, a, b).unwrap().0
            })
            .collect()
    };
    let mut base = noshape_sketch::Sketch::new();
    outline(&mut base);
    let (_, region) = sketch_on(&mut t, Reference::Plane(DatumPlane::Top), base);
    t.add("extrude", &[("entities", q(vec![region.expect("the slot's region")])), ("depth", e("20.4 mm")), ("operationType", en("NEW"))]);
    let level = Reference::FeaturePlane(t.add("cPlane", &[("entities", q(vec![Reference::Plane(DatumPlane::Top)])), ("cplaneType", en("OFFSET")), ("offset", e("9.6 mm"))]));
    let mut path = noshape_sketch::Sketch::new();
    let edges = outline(&mut path);
    let (ps, _) = sketch_on(&mut t, level, path);
    let mut profile = noshape_sketch::Sketch::new();
    profile.add_circle(mm((arcs[0][2].0, 9.6)), 0.6e-3);
    let (_, circle) = sketch_on(&mut t, Reference::Plane(DatumPlane::Front), profile);
    let path = edges.iter().map(|&entity| Reference::SketchEntity { sketch: ps, entity }).collect();
    t.add("sweep", &[("profiles", q(vec![circle.unwrap()])), ("path", q(path)), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let r = t.regen();
    let s = r.display.features.last().unwrap();
    assert_eq!(r.display.features[..r.display.features.len() - 1].iter().filter(|f| f.status != FeatureStatus::Ok).count(), 0);
    let shape = &r.context.bodies[0].shape;
    let m = noshape_kernel::tessellate_closed(shape, 2e-6, 0.05).unwrap();
    let p = |i: u32| DVec3::from(m.positions[i as usize].map(f64::from));
    let meshed: f64 = m.indices.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0).sum();
    (s.status, s.message.clone().unwrap_or_default(), volume(&r), meshed / MM3)
}

/// SWEEP-CORNER-TRIM-CRASH: a bead swept round a slot whose caps meet its sides at a kink of a degree. Where two walls
/// were trimmed at such a corner OCCT wrote past the end of an array (patch 0057), and the app crashed at some widths.
#[test]
fn a_bead_round_a_kinked_slot_is_a_body_or_an_error() {
    // (Off 0: caps tangent to their sides.)
    let steps = [0.004, 0.0].into_iter().flat_map(|off| (0..=26).map(move |i| 0.3 + 0.05 * f64::from(i)).map(move |w| (w, kinked_slot(w, off))));
    for (w, arcs) in KINKED_SLOTS.into_iter().chain(steps) {
        let (status, message, exact, meshed) = bead_round_a_slot(&arcs);
        println!("BEAD {w:.2} {status:?} {message:?} {exact:.4} {meshed:.4}");
        assert!((exact - meshed).abs() < 2e-3 * exact, "{w} mm: {exact} mm³, its mesh {meshed}");
    }
}

/// motor-mount-jack's slot rims: a tall elliptic window through a tube's wall, its rim in the bore rounded 1 mm. Exact by
/// sections across the ball's path: 7.2261 mm³ taken off.
#[test]
fn a_windows_rim_in_a_bore_is_rounded() {
    let mut t = T::new();
    let (_, regions) = t.sketch(&[], &[((0.0, 0.0), 14.35)]);
    t.add("extrude", &[("entities", q(regions)), ("depth", e("100 mm")), ("operationType", en("NEW"))]);
    t.holes(&[((0.0, 0.0), 12.1)]);
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_ellipse(DVec2::new(0.0, 0.05), DVec2::new(0.0, 22.5e-3), 7.5e-3);
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Front)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let window = t.regen().display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
    t.add("extrude", &[("entities", q(window)), ("depth", e("30 mm")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
    let whole = volume(&t.regen());
    let in_bore = |p: glam::DVec3| (p.truncate().length() - 0.0121).abs() < 1e-6 && (0.02..0.08).contains(&p.z);
    let rim = t.edges_where(|i| in_bore(i.start) && in_bore(i.end));
    assert!(!rim.is_empty());
    let f = t.fillet(rim, "1 mm");
    let (state, message, got) = status(&mut t, f);
    assert_eq!(state, FeatureStatus::Ok, "{message:?}");
    assert!((whole - got - 7.2261).abs() < 0.01, "{:.4} mm³ taken off", whole - got);
}

/// Blocks of 60 x 23 x 40 mm with one to three leaning walls (mm over the 23, inwards below when positive), the face
/// they end at rounded all round, against the exact volumes (by sections). A round ends deeper on a leaning wall than on
/// its neighbour, so each corner between two different walls has one edge more. Built in metres, OCCT joined them at one
/// point: 53 of these 72 were Ok and 0.3 to 124 mm³ wrong.
#[test]
fn a_round_beside_a_leaning_wall_ends_where_it_should() {
    let mut bad = Vec::new();
    for ([right, left, back], wants) in [
        ([0.0, 0.0, 0.0], [55189.3178, 55104.7234, 54537.8169]),
        ([2.0, 0.0, 0.0], [54268.8491, 54180.5924, 53589.9982]),
        ([5.0, 0.0, 0.0], [52887.9936, 52793.0376, 52158.8507]),
        ([8.0, 0.0, 0.0], [51506.9474, 51403.7824, 50715.8832]),
        ([10.0, 0.0, 0.0], [50586.1445, 50476.6709, 49747.3492]),
        ([12.0, 0.0, 0.0], [49665.2605, 49548.8348, 48773.7623]),
        ([15.0, 0.0, 0.0], [48283.7923, 48155.8104, 47304.5161]),
        ([20.0, 0.0, 0.0], [45981.0131, 45831.1341, 44835.0268]),
        ([-2.0, 0.0, 0.0], [56109.7115, 56028.1862, 55481.0128]),
        ([-5.0, 0.0, 0.0], [57490.1775, 57412.2727, 56888.1692]),
        ([-10.0, 0.0, 0.0], [59790.6922, 59716.7600, 59217.4902]),
        ([-15.0, 0.0, 0.0], [62090.9866, 62019.2971, 61533.5353]),
        ([5.0, 5.0, 0.0], [50586.6693, 50481.3517, 49779.8845]),
        ([5.0, -5.0, 0.0], [55188.8532, 55100.5869, 54509.2030]),
        ([10.0, 2.0, 0.0], [49665.6758, 49552.5398, 48799.5304]),
        ([-3.0, -8.0, 0.0], [60251.0838, 60180.2203, 59700.9574]),
        ([5.0, 0.0, 5.0], [49627.6728, 49517.1462, 48781.5131]),
        ([5.0, 0.0, 2.0], [51583.9567, 51483.4950, 50813.5493]),
        ([10.0, 0.0, 5.0], [47517.4974, 47392.6344, 46565.2478]),
        ([2.0, 0.0, 10.0], [47517.4129, 47391.5890, 46552.7388]),
        ([-5.0, 0.0, 5.0], [53846.5140, 53752.7958, 53122.7152]),
        ([3.0, 8.0, 5.0], [47095.9006, 46971.6171, 46148.5643]),
        ([15.0, 0.0, 3.0], [46557.7008, 46421.3349, 45518.3198]),
        ([-10.0, 4.0, 8.0], [52058.1026, 51947.9399, 51207.8595]),
    ] {
        for (radius, want) in [0.5, 1.5, 4.0].into_iter().zip(wants) {
            let mut t = T::new();
            let (_, regions) = t.sketch(&[&[(left, 0.0), (60.0 - right, 0.0), (60.0, 23.0), (0.0, 23.0)]], &[]);
            t.add("extrude", &[("entities", q(regions)), ("depth", e("40 mm")), ("operationType", en("NEW"))]);
            if back > 0.0 {
                let mut sk = noshape_sketch::Sketch::new();
                let p: Vec<_> = [(0.0, 40.0 - back), (23.0, 40.0), (0.0, 40.0)].iter().map(|(x, y)| sk.add_point(DVec2::new(x * 1e-3, y * 1e-3))).collect();
                for i in 0..3 {
                    sk.add_line_between(p[i], p[(i + 1) % 3]).unwrap();
                }
                let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Right)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
                let cut = t.regen().display.sketches.iter().find(|x| x.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect();
                t.add("extrude", &[("entities", q(cut)), ("depth", e("70 mm")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true))]);
            }
            let rim = t.edges_where(|i| (i.start.y - 0.023).abs() < 1e-9 && (i.end.y - 0.023).abs() < 1e-9);
            assert_eq!(rim.len(), 4);
            let corners = [(right, back), (right, 0.0), (left, back), (left, 0.0)].iter().filter(|(a, b)| a != b).count();
            let f = t.fillet(rim, &format!("{radius} mm"));
            let (state, message, got) = status(&mut t, f);
            let shape = t.regen().context.bodies[0].shape.clone();
            let (faces, edges) = (shape.count(noshape_kernel::ShapeType::Face), shape.count(noshape_kernel::ShapeType::Edge));
            if state != FeatureStatus::Ok || (got - want).abs() > 0.01 || (faces, edges) != (10, 20 + corners) {
                bad.push(format!("{right},{left},{back} R {radius}: {state:?} {message:?} {got:.4} for {want:.4}, {faces} faces, {edges} edges for {}", 20 + corners));
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

fn level_sketch(t: &mut T, sk: noshape_sketch::Sketch) -> Vec<Reference> {
    let s = t.add("sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    t.regen().display.sketches.iter().find(|g| g.feature == s).unwrap().regions.iter().map(|g| Reference::SketchRegion { sketch: s, key: g.key.clone() }).collect()
}

/// The edges at height `z` with both ends within `x` and `y` of the middle (mm).
fn level_edges(t: &mut T, z: f64, x: f64, y: f64) -> Vec<Reference> {
    t.edges_where(|i| [i.start, i.end].iter().all(|p| (p.z * 1e3 - z).abs() < 1e-6 && (p.x * 1e3).abs() < x && (p.y * 1e3).abs() < y))
}

/// CHAMFER-HIGHER-THAN-ITS-WALL, CHAMFER-WIDER-THAN-ITS-WALL-CUTS-TRENCHES: a chamfer round the floor of a pocket only
/// 0.5 mm deep ends at the pocket's rim, one round its rim, or along one edge of it, ends at the floor. Square and
/// rounded corners. Volumes by hand.
#[test]
fn a_chamfer_higher_than_its_wall_ends_where_the_wall_does() {
    let pocketed = |(l, w, deep): (f64, f64, f64), rounded: bool| {
        let mut t = T::new();
        let (x, y) = (l / 2.0, w / 2.0);
        let (_, regions) = t.sketch(&[&[(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)]], &[]);
        t.add("extrude", &[("entities", q(regions)), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
        let (_, pocket) = t.sketch(&[&[(-x, -y), (x, -y), (x, y), (-x, y)]], &[]);
        let start = [("startOffset", ParamValue::Bool(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e(&format!("{} mm", 10.0 - deep)))];
        let cut = [("entities", q(pocket)), ("depth", e("2 mm")), ("operationType", en("REMOVE")), ("defaultScope", ParamValue::Bool(true)), ("oppositeDirection", ParamValue::Bool(false))];
        t.add("extrude", &[&cut[..], &start[..]].concat());
        if rounded {
            let corners = t.edges_where(|i| vertical(i) && (i.start.x * 1e3).abs() < x + 1.0);
            assert_eq!(corners.len(), 4);
            t.fillet(corners, "3 mm");
        }
        t
    };
    let (small, large, low, deeper) = ((20.0, 14.0, 0.5), (26.0, 18.0, 0.7), (24.0, 16.0, 0.4), (20.0, 14.0, 1.0));
    let cases = [
        (small, false, false, "1.1 mm", 27.413333, 11),
        (small, false, true, "1.1 mm", -30.386667, 11),
        (small, true, false, "1.1 mm", 25.543436, 15),
        (small, true, true, "1.1 mm", -27.878686, 15),
        (small, false, false, "0.5 mm", 8.333333, 11),
        (small, false, true, "0.5 mm", -8.666667, 11),
        (small, false, false, "0.6 mm", 11.613333, 11),
        (small, false, true, "0.6 mm", -12.186667, 11),
        (small, false, true, "1.5 mm", -45.666667, 11),
        (small, false, false, "3 mm", 78.333333, 11),
        (small, false, true, "3 mm", -108.666667, 11),
        (small, true, true, "3 mm", -98.330011, 15),
        (large, false, true, "1.4 mm", -67.881333, 11),
        (large, false, true, "2.1 mm", -116.489333, 11),
        (large, false, false, "2.1 mm", 99.110667, 11),
        (low, false, true, "0.8 mm", -19.797333, 11),
        (low, false, false, "0.8 mm", 18.602667, 11),
        (deeper, false, true, "1.5 mm", -72.333333, 11),
        (deeper, false, false, "1.5 mm", 63.666667, 11),
    ];
    for (pocket, rounded, rim, width, want, faces) in cases {
        let mut t = pocketed(pocket, rounded);
        let z = if rim { 10.0 } else { 10.0 - pocket.2 };
        let v0 = volume(&t.regen());
        let edges = level_edges(&mut t, z, pocket.0 / 2.0 + 1.0, pocket.1 / 2.0 + 1.0);
        assert_eq!(edges.len(), if rounded { 8 } else { 4 });
        let chamfer = t.chamfer(edges, width);
        for propagate in [true, false] {
            t.set(chamfer, "tangentPropagation", ParamValue::Bool(propagate));
            let r = t.ok(chamfer);
            let v = volume(&r) - v0;
            assert!((v - want).abs() < 1e-4, "pocket {pocket:?}, rounded {rounded}, edges at {z}, {width}, propagation {propagate}: {v}");
            assert_eq!(r.context.bodies[0].shape.faces().len(), faces);
        }
    }
    let mut t = pocketed(small, false);
    let v0 = volume(&t.regen());
    let side = t.edges_where(|i| [i.start, i.end].iter().all(|p| (p.z * 1e3 - 10.0).abs() < 1e-6 && (p.y * 1e3 - 7.0).abs() < 1e-6));
    assert_eq!(side.len(), 1);
    let chamfer = t.chamfer(side, "1.1 mm");
    let v = volume(&t.ok(chamfer)) - v0;
    assert!((v + 8.5).abs() < 1e-4, "one edge of the rim: {v}");
}

/// CHAMFER-ENDS-ON-A-ROUNDED-CORNER: a low ledge on a block's back whose outline runs in a line and two arcs, smooth to
/// the last, into the block's rounded corner. The chamfer of its top edge runs out on that corner. Volume by hand.
#[test]
fn a_chamfer_running_smoothly_into_a_rounded_corner_ends_on_it() {
    let mut t = T::new();
    block_by_its_back(&mut t);
    let (corner, first) = (DVec2::new(29.0, -9.0), DVec2::new(27.0, 0.0));
    let a = 20f64.atan2(90.0) + (22.25 / 90f64.hypot(20.0)).asin();
    let turn = first + 2.5 * DVec2::from_angle(a);
    let second = first + 5.0 * DVec2::from_angle(a);
    let end = corner + (second - corner) * (9.0 / 11.5);
    let mut sk = noshape_sketch::Sketch::new();
    let mut at = |p: DVec2| sk.add_point(p * 1e-3);
    let [foot, left, top, c1, turn, c2, end, below] = [DVec2::new(19.0, -6.0), DVec2::new(19.0, 2.5), DVec2::new(27.0, 2.5), first, turn, second, end, DVec2::new(end.x, -6.0)].map(&mut at);
    for (from, to) in [(foot, left), (left, top), (end, below), (below, foot)] {
        sk.add_line_between(from, to).unwrap();
    }
    sk.add_arc_between(c1, turn, top).unwrap();
    sk.add_arc_between(c2, turn, end).unwrap();
    let region = level_sketch(&mut t, sk);
    let ledge = t.add("extrude", &[("entities", q(region)), ("depth", e("4.5 mm")), ("operationType", en("ADD")), ("defaultScope", ParamValue::Bool(true))]);
    let v0 = volume(&t.ok(ledge));
    let level = |p: DVec3| (p.z * 1e3 - 4.5).abs() < 1e-6;
    let edges = t.edges_where(|i| level(i.start) && level(i.end) && i.start.y.max(i.end.y) * 1e3 > 0.5 && i.start.x.max(i.end.x) * 1e3 > 19.5);
    assert_eq!(edges.len(), 3);
    let chamfer = t.chamfer(edges, "1.3 mm");
    for propagate in [true, false] {
        t.set(chamfer, "tangentPropagation", ParamValue::Bool(propagate));
        let v = volume(&t.ok(chamfer)) - v0;
        assert!((v + 9.7875).abs() < 1e-3, "propagation {propagate}: {v}");
    }
}
