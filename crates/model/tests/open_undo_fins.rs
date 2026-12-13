//! Open and undo on the user's fin plate (qa4's v0.4.8 gate, core-workflow
//! (a)): opening took ~20 s and undoing "delete Linear pattern 2" ~18 s where
//! a regeneration takes ~3 s. The app regenerates twice per change (preview
//! meshes, then refined; part_studio/mod.rs `schedule_regen`) with one
//! Regenerator per Part Studio; this replays open, delete and undo that way
//! and prints the time of each pass. `NOSHAPE_PATTERN_N` (default 100),
//! `NOSHAPE_PERF=1 RUST_LOG=perf=info` for the breakdown.

use glam::DVec2;
use noshape_model::configuration::ConfigValues;
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, FeatureId, Reference};
use noshape_model::regen::custom_features::{CompiledStudio, CustomFeatureProvider};
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};
use std::time::Instant;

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

/// The regenerations' options, with a fixed Feature Studio provider as the app passes its document's: without one the
/// whole results' key reads the process's latest compiled document (its File tabs: `DocumentScripts::from_document`),
/// which other tests of this binary set at any moment, and the state undo goes back to is then looked up under
/// another key (land queue 12-13, twice: "undo to state 0: 1 features evaluated").
fn opts(preview_meshes: bool) -> RegenOptions {
    RegenOptions { preview_meshes, custom_features: Some(std::sync::Arc::new(NoScripts)), ..Default::default() }
}

#[derive(Debug)]
struct NoScripts;
impl CustomFeatureProvider for NoScripts {
    fn studio(&self, _: &str) -> Option<std::sync::Arc<CompiledStudio>> {
        None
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

fn add(ps: &mut PartStudio, units: &UnitPrefs, ty: &str, params: &[(&str, ParamValue)]) -> FeatureId {
    let mut f = ps.new_feature(ty, units).unwrap();
    for (k, v) in params {
        f.params.set(k, v.clone());
    }
    let id = f.id;
    ps.features.push(f);
    id
}

fn sketch_region(ps: &mut PartStudio, units: &UnitPrefs, sk: noshape_sketch::Sketch) -> Reference {
    let s = add(ps, units, "sketch", &[("sketchPlane", q(vec![Reference::Plane(DatumPlane::Top)])), ("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })))]);
    let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), units, &opts(false));
    let d = r.display.sketches.iter().find(|x| x.feature == s).unwrap();
    Reference::SketchRegion { sketch: s, key: d.regions[0].key.clone() }
}

/// pattern_second.rs's model with Reapply: plate (2n+10) × 20 × 10 mm, a fin
/// on top patterned ×n (LP1), the same under the plate (LP2).
fn model(n: usize) -> (PartStudio, FeatureId) {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let plate = sketch_region(&mut ps, &units, rect(0.0, 0.0, (2 * n + 10) as f64 * 1e-3, 0.02));
    add(&mut ps, &units, "extrude", &[("entities", q(vec![plate])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let pattern = |ps: &mut PartStudio, f: FeatureId| {
        add(ps, &units, "linearPattern", &[("patternType", en("FEATURE")), ("instanceFunction", q(vec![Reference::Feature(f)])), ("directionOne", q(vec![Reference::Plane(DatumPlane::Right)])), ("distance", e("2 mm")), ("instanceCount", e(&n.to_string())), ("operationType", en("ADD")), ("defaultScope", b(true)), ("fullFeaturePattern", b(true))])
    };
    let top = sketch_region(&mut ps, &units, rect(0.002, 0.0, 0.003, 0.02));
    let w1 = add(&mut ps, &units, "extrude", &[("entities", q(vec![top])), ("operationType", en("ADD")), ("defaultScope", b(true)), ("startOffset", b(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("10 mm")), ("depth", e("5 mm"))]);
    pattern(&mut ps, w1);
    let bottom = sketch_region(&mut ps, &units, rect(0.002, 0.0, 0.003, 0.02));
    let w2 = add(&mut ps, &units, "extrude", &[("entities", q(vec![bottom])), ("operationType", en("ADD")), ("defaultScope", b(true)), ("oppositeDirection", b(true)), ("depth", e("5 mm"))]);
    let lp2 = pattern(&mut ps, w2);
    (ps, lp2)
}

/// One app change: the preview pass, then the refine pass if asked for.
fn change(regen: &mut Regenerator, ps: &PartStudio, what: &str) -> f64 {
    let units = UnitPrefs::default();
    let config = ConfigValues::default();
    let t = Instant::now();
    let r: RegenResult = regen.regenerate(ps, &config, &units, &opts(true));
    let preview = t.elapsed().as_secs_f64();
    let refine = if r.needs_refine {
        let t = Instant::now();
        regen.regenerate(ps, &config, &units, &opts(false));
        t.elapsed().as_secs_f64()
    } else {
        0.0
    };
    let name = |id: FeatureId| ps.features.iter().find(|f| f.id == id).map_or(String::new(), |f| f.name.clone());
    let slowest = r.display.features.iter().max_by(|a, b| a.time_ms.total_cmp(&b.time_ms)).map(|f| format!("{} {:.0} ms", name(f.id), f.time_ms)).unwrap_or_default();
    eprintln!("{what}: preview {preview:.2} s + refine {refine:.2} s = {:.2} s (slowest feature: {slowest})", preview + refine);
    preview + refine
}

/// Undo past the per-feature cache's depth (qa REGEN-SPEED: the third Ctrl+Z after three edits re-evaluated every
/// feature, PLAN 2.6's budget 50 ms): each of the last runs' results comes back whole, nothing evaluated, its meshes
/// the same; a full result serves the app's preview pass.
#[test]
fn undoing_three_edits_back_evaluates_nothing() {
    let units = UnitPrefs::default();
    let config = ConfigValues::default();
    let mut ps = PartStudio::new();
    let plate = sketch_region(&mut ps, &units, rect(0.0, 0.0, 0.04, 0.02));
    let ex = add(&mut ps, &units, "extrude", &[("entities", q(vec![plate])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let boss = sketch_region(&mut ps, &units, rect(0.01, 0.005, 0.02, 0.015));
    add(&mut ps, &units, "extrude", &[("entities", q(vec![boss])), ("depth", e("5 mm")), ("operationType", en("ADD")), ("defaultScope", b(true)), ("startOffset", b(true)), ("startOffsetBound", en("BLIND")), ("startOffsetDistance", e("10 mm"))]);
    let mut regen = Regenerator::new();
    // The app's passes: preview meshes, then refined.
    let mut app = |ps: &PartStudio| {
        let r = regen.regenerate(ps, &config, &units, &opts(true));
        if r.needs_refine { regen.regenerate(ps, &config, &units, &opts(false)) } else { r }
    };
    let mut states = vec![ps.clone()];
    let mut shown = vec![app(&ps)];
    for depth in ["11 mm", "9 mm", "13 mm"] {
        let mut next = states.last().unwrap().clone();
        next.features.iter_mut().find(|f| f.id == ex).unwrap().params.set("depth", e(depth));
        shown.push(app(&next));
        states.push(next);
    }
    for k in (0..3).rev() {
        let r = app(&states[k]);
        assert!(r.evaluated.is_empty(), "undo to state {k}: {} features evaluated", r.evaluated.len());
        assert!(std::sync::Arc::ptr_eq(&r.display.bodies[0].mesh, &shown[k].display.bodies[0].mesh), "undo to state {k}: its mesh");
        assert!(!r.needs_refine);
    }
}

/// The same with the dialog's runs between (qa REGEN-SPEED: the third Ctrl+Z still re-evaluated 29 features in the
/// app): each edit typed in two steps, each step previewed and refined, the original state still a lookup three
/// undos back.
#[test]
fn undoing_three_typed_edits_back_evaluates_nothing() {
    let units = UnitPrefs::default();
    let config = ConfigValues::default();
    let mut ps = PartStudio::new();
    let plate = sketch_region(&mut ps, &units, rect(0.0, 0.0, 0.04, 0.02));
    let ex = add(&mut ps, &units, "extrude", &[("entities", q(vec![plate])), ("depth", e("10 mm")), ("operationType", en("NEW"))]);
    let mut regen = Regenerator::new();
    let mut app = |ps: &PartStudio| {
        let r = regen.regenerate(ps, &config, &units, &opts(true));
        if r.needs_refine { regen.regenerate(ps, &config, &units, &opts(false)) } else { r }
    };
    let mut states = vec![ps.clone()];
    app(&ps);
    for typed in [["1 mm", "11 mm", "11.5 mm"], ["9 mm", "9.5 mm", "9.25 mm"], ["1 mm", "13 mm", "13.5 mm"]] {
        let mut next = states.last().unwrap().clone();
        for depth in typed {
            next.features.iter_mut().find(|f| f.id == ex).unwrap().params.set("depth", e(depth));
            app(&next);
        }
        states.push(next);
    }
    // Another document's Feature Studios compiled meanwhile, as the other tests of this binary do at any moment.
    let _ = noshape_model::custom::DocumentScripts::from_document(&noshape_model::Document::new());
    for k in (0..3).rev() {
        let r = app(&states[k]);
        assert!(r.evaluated.is_empty(), "undo to state {k}: {} features evaluated", r.evaluated.len());
    }
}

/// Undoing a delete takes the feature and the body's mesh from the cache
/// (nothing evaluated or meshed); once its upstream changed it is
/// evaluated again.
#[test]
#[ignore = "T2: big model / perf"]
fn undoing_a_delete_reuses_the_deleted_feature() {
    let (ps, lp2) = model(3);
    let (units, config) = (UnitPrefs::default(), ConfigValues::default());
    let mut regen = Regenerator::new();
    let mut result = |ps: &PartStudio| regen.regenerate(ps, &config, &units, &opts(false));
    let first = result(&ps);
    assert_eq!(first.evaluated.len(), ps.features.len());
    let mut deleted = ps.clone();
    deleted.features.retain(|f| f.id != lp2);
    assert!(result(&deleted).evaluated.is_empty(), "deleting the last feature evaluates nothing");
    let undone = result(&ps);
    assert!(undone.evaluated.is_empty(), "undo: Linear pattern 2 comes from the cache");
    assert!(std::sync::Arc::ptr_eq(&undone.display.bodies[0].mesh, &first.display.bodies[0].mesh), "undo: the body's mesh comes from the cache");
    let mut run = |ps: &PartStudio| result(ps).evaluated;
    // Delete again, edit the wall it patterns, put it back: evaluated again.
    run(&deleted);
    let wall = deleted.features.last().unwrap().id;
    let mut edited = deleted.clone();
    edited.features.last_mut().unwrap().params.set("depth", e("6 mm"));
    assert_eq!(run(&edited), vec![wall]);
    let mut back = ps.clone();
    let i = back.features.iter().position(|f| f.id == wall).unwrap();
    back.features[i] = edited.features.last().unwrap().clone();
    assert_eq!(run(&back), vec![lp2], "Linear pattern 2's upstream changed");
}

/// Undoing and redoing an edit takes every feature, and the body's mesh,
/// from the cache.
#[test]
#[ignore = "T2: big model / perf"]
fn undoing_an_edit_reuses_the_previous_evaluation() {
    let (ps, _) = model(3);
    let (units, config) = (UnitPrefs::default(), ConfigValues::default());
    let mut regen = Regenerator::new();
    let mut result = |ps: &PartStudio| regen.regenerate(ps, &config, &units, &opts(false));
    let first = result(&ps);
    let mut edited = ps.clone();
    let plate = edited.features.iter().position(|f| f.type_id == "extrude").unwrap();
    edited.features[plate].params.set("depth", e("12 mm"));
    // (Incremental regeneration reuses those that read nothing it changed.)
    let ran = result(&edited).evaluated;
    assert!(ran.contains(&edited.features[plate].id) && ran.len() <= edited.features.len() - plate, "the edit regenerates from it: {ran:?}");
    let undone = result(&ps);
    assert!(undone.evaluated.is_empty(), "undo: {:?} evaluated", undone.evaluated);
    assert!(std::sync::Arc::ptr_eq(&undone.display.bodies[0].mesh, &first.display.bodies[0].mesh), "undo: the body's mesh comes from the cache");
    assert!(result(&edited).evaluated.is_empty(), "redo");
}

/// Planar bodies with straight edges are meshed once, at the final quality,
/// even in the preview pass: no refine pass follows.
#[test]
#[ignore = "T2: big model / perf"]
fn planar_bodies_need_no_refine_pass() {
    let (ps, _) = model(3);
    let (units, config) = (UnitPrefs::default(), ConfigValues::default());
    let preview = Regenerator::new().regenerate(&ps, &config, &units, &opts(true));
    let fine = Regenerator::new().regenerate(&ps, &config, &units, &opts(false));
    assert!(!preview.needs_refine);
    let (p, f) = (&preview.display.bodies[0].mesh, &fine.display.bodies[0].mesh);
    assert_eq!((p.positions.len(), p.indices.len()), (f.positions.len(), f.indices.len()));
}

#[test]
#[ignore]
fn fins_open_and_undo_cost_about_one_regeneration() {
    let _ = env_logger::builder().is_test(true).try_init();
    let n = std::env::var("NOSHAPE_PATTERN_N").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let (ps, lp2) = model(n);
    let units = UnitPrefs::default();
    let t = Instant::now();
    Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts(false));
    let one = t.elapsed().as_secs_f64();
    eprintln!("×{n}: one regeneration (cold, final meshes) {one:.2} s");
    let mut regen = Regenerator::new();
    let open = change(&mut regen, &ps, "open");
    let mut deleted = ps.clone();
    deleted.features.retain(|f| f.id != lp2);
    let delete = change(&mut regen, &deleted, "delete LP2");
    let undo = change(&mut regen, &ps, "undo");
    eprintln!("×{n}: open {:.1}×, delete {:.1}×, undo {:.1}× one regeneration", open / one, delete / one, undo / one);
}
