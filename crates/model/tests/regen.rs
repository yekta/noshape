use glam::DVec2;
use noshape_model::configuration::ConfigValues;
use noshape_model::display::FeatureStatus;
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, Reference};
use noshape_model::regen::{RegenOptions, Regenerator};
use noshape_model::sketch_feature::SketchData;
use noshape_units::{ExprValue, UnitPrefs};

fn rect_with_hole(w: f64, h: f64, r: f64) -> SketchData {
    let mut sk = noshape_sketch::Sketch::new();
    let p = [DVec2::new(0.0, 0.0), DVec2::new(w, 0.0), DVec2::new(w, h), DVec2::new(0.0, h)];
    let pts: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
    for i in 0..4 {
        sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
    }
    sk.add_circle(DVec2::new(w / 2.0, h / 2.0), r);
    SketchData { sketch: sk, ..Default::default() }
}

fn studio_with_block() -> (PartStudio, UnitPrefs) {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(rect_with_hole(0.1, 0.05, 0.01))));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    (ps, units).tap(|(ps, units)| {
        // Extrude the outer region (the one with the hole).
        let mut reg = Regenerator::new();
        let r = reg.regenerate(ps, &ConfigValues::default(), units, &RegenOptions::default());
        let sk = &r.display.sketches[0];
        assert_eq!(sk.regions.len(), 2, "rectangle with circle = 2 regions");
        let outer = sk.regions.iter().max_by(|a, b| a.area.partial_cmp(&b.area).unwrap()).unwrap();
        let mut ex = ps.new_feature("extrude", units).unwrap();
        ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key: outer.key.clone() }]));
        ex.params.set("depth", ParamValue::Expr(ExprValue::new("25 mm")));
        ps.features.push(ex);
    })
}

trait Tap: Sized {
    fn tap(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
}
impl<T> Tap for T {}

#[test]
fn sketch_extrude_fillet_and_edit_upstream() {
    let (mut ps, units) = studio_with_block();
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    for s in &r.display.features {
        assert_eq!(s.status, FeatureStatus::Ok, "{:?}", s.message);
    }
    assert_eq!(r.display.bodies.len(), 1);
    let body = &r.context.bodies[0];
    let vol = body.shape.volume().unwrap();
    let expected = 0.1 * 0.05 * 0.025 - std::f64::consts::PI * 0.01f64.powi(2) * 0.025;
    assert!((vol - expected).abs() < 1e-9, "volume {vol} vs {expected}");
    assert_eq!(body.faces.len(), 7, "4 sides + 2 caps + hole");
    assert!(!r.display.bodies[0].mesh.indices.is_empty());

    // Fillet the 4 top outer edges: edges between the end cap and the side faces.
    let top_edges: Vec<Reference> = body
        .edges
        .iter()
        .filter(|e| {
            let s = format!("{e:?}");
            s.contains("CapEnd") && s.contains("Side") && s.contains("entity: ") && !s.contains("entity: 5")
        })
        .map(|e| Reference::Edge((**e).clone()))
        .collect();
    assert_eq!(top_edges.len(), 4, "top outer edges: {:#?}", body.edges);
    let mut fillet = ps.new_feature("fillet", &units).unwrap();
    fillet.params.set("entities", ParamValue::Query(top_edges));
    fillet.params.set("radius", ParamValue::Expr(ExprValue::new("3 mm")));
    ps.features.push(fillet);
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    assert_eq!(r.display.features[2].status, FeatureStatus::Ok, "{:?}", r.display.features[2].message);
    let filleted = r.context.bodies[0].faces.len();
    assert_eq!(filleted, 11, "7 faces + 4 blends");

    // Edit upstream: make the block wider. The fillet must still find its edges.
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        let ids: Vec<_> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
        // Move the two right-hand corners.
        let p1 = d.sketch.point(ids[1]).unwrap();
        let p2 = d.sketch.point(ids[2]).unwrap();
        d.sketch.set_point(ids[1], p1 + DVec2::new(0.05, 0.0)).unwrap();
        d.sketch.set_point(ids[2], p2 + DVec2::new(0.05, 0.0)).unwrap();
    }
    let t = std::time::Instant::now();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    eprintln!("full regen after upstream edit: {:?}", t.elapsed());
    for s in &r.display.features {
        assert_eq!(s.status, FeatureStatus::Ok, "after edit: {:?}", s.message);
    }
    assert_eq!(r.context.bodies[0].faces.len(), 11);

    // Re-regenerating with no change hits the cache entirely.
    let t = std::time::Instant::now();
    let _ = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    eprintln!("cached regen: {:?}", t.elapsed());
}

#[test]
fn failed_feature_does_not_break_downstream() {
    let (mut ps, units) = studio_with_block();
    let mut bad = ps.new_feature("fillet", &units).unwrap();
    bad.params.set("entities", ParamValue::Query(vec![]));
    ps.features.push(bad);
    let mut shell = ps.new_feature("shell", &units).unwrap();
    shell.params.set("isHollow", ParamValue::Bool(true));
    let body = noshape_model::reference::BodyId { feature: ps.features[1].id, index: 0 };
    shell.params.set("parts", ParamValue::Query(vec![Reference::Body(body)]));
    shell.params.set("thickness", ParamValue::Expr(ExprValue::new("2 mm")));
    ps.features.push(shell);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    assert_eq!(r.display.features[2].status, FeatureStatus::Error);
    assert_eq!(r.display.features[3].status, FeatureStatus::Ok, "{:?}", r.display.features[3].message);
}

#[test]
fn rollback_bar_limits_evaluation() {
    let (mut ps, units) = studio_with_block();
    ps.rollback = Some(1);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    assert_eq!(r.display.bodies.len(), 0);
    assert_eq!(r.display.features[1].status, FeatureStatus::RolledBack);
}

#[test]
fn paste_features_remaps_internal_references() {
    let (mut ps, units) = studio_with_block();
    let copied = ps.features.clone();
    let ids = ps.paste_features(&copied, ps.features.len());
    assert_eq!(ids.len(), 2);
    assert_eq!(ps.features[2].name, "Sketch 2");
    assert_eq!(ps.features[3].name, "Extrude 2");
    // The pasted extrude uses the pasted sketch.
    match &ps.features[3].params.query("entities")[0] {
        Reference::SketchRegion { sketch, .. } => assert_eq!(*sketch, ids[0]),
        r => panic!("unexpected {r:?}"),
    }
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    for s in &r.display.features {
        assert_eq!(s.status, FeatureStatus::Ok, "{:?}", s.message);
    }
    // Same profile in the same place: the second extrude is a second part.
    assert_eq!(r.display.bodies.len(), 2);

    let folder = ps.new_folder(&[ids[0], ids[1]], None);
    assert_eq!(ps.folder(folder).unwrap().name, "Folder 1");
    assert!(ps.features[2..].iter().all(|f| f.folder == Some(folder)));
    ps.dissolve_folder(folder);
    assert!(ps.features.iter().all(|f| f.folder.is_none()));
}

#[test]
fn part_properties_round_trip_through_json() {
    use noshape_model::partstudio::PartProperties;
    let (mut ps, _) = studio_with_block();
    let id = noshape_model::reference::BodyId { feature: ps.features[1].id, index: 0 };
    ps.part_properties.insert(id.clone(), PartProperties { name: Some("Plate".into()), ..Default::default() });
    let json = serde_json::to_string(&ps).expect("serializes");
    let back: PartStudio = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back.part_properties.get(&id).and_then(|p| p.name.clone()).as_deref(), Some("Plate"));
}

/// A Regenerator seeded with another's results ([`Regenerator::snapshot`], the app's fresh one after a cancel)
/// evaluates only the features after the edit, with the same result as the one it came from; the source keeps
/// working.
#[test]
fn a_snapshot_regenerates_only_what_changed() {
    let (mut ps, units) = studio_with_block();
    let (config, opts) = (ConfigValues::default(), RegenOptions::default());
    let mut reg = Regenerator::new();
    let first = reg.regenerate(&ps, &config, &units, &opts);
    assert_eq!(first.evaluated.len(), 2, "sketch and extrude");
    let mut seeded = reg.snapshot();
    let mut fillet = ps.new_feature("fillet", &units).unwrap();
    let edge = first.context.bodies[0].edges.iter().find(|e| format!("{e:?}").contains("CapEnd")).expect("a top edge").clone();
    fillet.params.set("entities", ParamValue::Query(vec![Reference::Edge((*edge).clone())]));
    fillet.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    let fid = fillet.id;
    ps.features.push(fillet);
    let a = seeded.regenerate(&ps, &config, &units, &opts);
    assert_eq!(a.evaluated, vec![fid], "the seeded Regenerator evaluated only the fillet");
    let b = reg.regenerate(&ps, &config, &units, &opts);
    assert_eq!(b.evaluated, vec![fid]);
    let faces = |r: &noshape_model::regen::RegenResult| r.context.bodies.iter().map(|b| b.faces.len()).collect::<Vec<_>>();
    assert_eq!(faces(&a), faces(&b), "the same part both ways");
    assert_eq!(faces(&a), [8], "the block's 7 faces and the blend");
    assert!((a.context.bodies[0].shape.volume().unwrap() - b.context.bodies[0].shape.volume().unwrap()).abs() < 1e-12);
}

/// Each feature's regeneration key comes from the document alone: two regenerators, and the studio after a save and
/// reopen (a JSON round trip), give the same keys; an edit changes its feature's key and those after it, not those
/// before (the persistent result cache looks results up by them).
#[test]
fn regeneration_keys_come_from_the_document_alone() {
    let (mut ps, units) = studio_with_block();
    let keys = |ps: &PartStudio| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &RegenOptions::default()).keys;
    let a = keys(&ps);
    assert_eq!(a.len(), 2);
    assert_ne!(a[0].1, a[1].1);
    assert_eq!(a, keys(&ps));
    let reopened: PartStudio = serde_json::from_str(&serde_json::to_string(&ps).unwrap()).unwrap();
    assert_eq!(a, keys(&reopened));
    ps.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("30 mm")));
    let b = keys(&ps);
    assert_eq!(a[0], b[0]);
    assert_ne!(a[1].1, b[1].1);
    // Up to the rollback bar only.
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions { upto: Some(1), ..Default::default() });
    assert_eq!(r.keys, b[..1]);
}

/// A regenerated context stored and read back (the persistent regeneration cache) is the same: its bodies (ids,
/// names, kinds, face names, volumes), sketches, planes and variables; bytes cut short or changed never read back.
#[test]
fn a_context_reads_back_as_it_was_stored() {
    use noshape_model::regen::persist;
    let (ps, units) = studio_with_block();
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let ctx = &*r.context;
    let bytes = persist::encode(ctx).expect("a plain context is stored");
    let back = persist::decode(&bytes).expect("and read back");
    let (a, b) = (ctx.bodies.untracked(), back.bodies.untracked());
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!((&x.id, &x.name, x.kind, &x.faces, &x.edges, &x.vertices, x.color), (&y.id, &y.name, y.kind, &y.faces, &y.edges, &y.vertices, y.color));
        let (vx, vy) = (x.shape.volume().unwrap(), y.shape.volume().unwrap());
        assert!((vx - vy).abs() <= 1e-12 * vx.abs().max(1e-9), "{vx} vs {vy}");
        assert_eq!(x.shape.faces().len(), y.shape.faces().len());
    }
    assert_eq!(ctx.sketches.len(), back.sketches.len());
    assert_eq!(ctx.planes, back.planes);
    assert_eq!(ctx.variables, back.variables);
    // Written again, the same bytes.
    assert_eq!(persist::encode(&back).unwrap(), bytes);
    // Cut short or changed: nothing (the feature regenerates).
    assert!(persist::decode(&bytes[..bytes.len() / 2]).is_none());
    for at in [0, bytes.len() / 3, bytes.len() - 1] {
        let mut bad = bytes.clone();
        bad[at] ^= 0xff;
        assert!(persist::decode(&bad).is_none(), "a byte changed at {at}");
    }
}

#[derive(Debug, Default)]
struct MemStore(std::sync::Mutex<std::collections::HashMap<noshape_model::regen::RegenKey, Vec<u8>>>);

impl noshape_model::regen::ResultStore for MemStore {
    fn get(&self, key: noshape_model::regen::RegenKey) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(&key).cloned()
    }
    fn put(&self, key: noshape_model::regen::RegenKey, bytes: Vec<u8>) {
        self.0.lock().unwrap().insert(key, bytes);
    }
    fn get_blob(&self, hash: &[u8; 16]) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(&u128::from_le_bytes(*hash)).cloned()
    }
    fn put_blob(&self, hash: &[u8; 16], bytes: Vec<u8>) {
        self.0.lock().unwrap().insert(u128::from_le_bytes(*hash), bytes);
    }
    fn has_blob(&self, hash: &[u8; 16]) -> bool {
        self.0.lock().unwrap().contains_key(&u128::from_le_bytes(*hash))
    }
}

/// A document without Feature Studios or File tabs. (With no provider the tabs of whichever document was compiled last count
/// in the result's key, another test's here.)
#[derive(Debug)]
struct NoStudios;

impl noshape_model::custom::CustomFeatureProvider for NoStudios {
    fn studio(&self, _tab: &str) -> Option<std::sync::Arc<noshape_model::custom::CompiledStudio>> {
        None
    }
}

/// A regeneration kept in a [`ResultStore`] reopens from it without evaluating a feature, with the same parts and
/// states; a missing, cut-short, changed or other studio's entry is never used (it regenerates instead).
#[test]
fn a_kept_regeneration_reopens_without_evaluating() {
    use noshape_model::regen::{ResultStore, persist};
    let (ps, units) = studio_with_block();
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert!(!first.from_store && first.evaluated.len() == 2);
    let key = first.result_key.expect("a full run has a key");
    store.put(key, persist::encode_result(&first.context, &first.display.features).unwrap());
    let parts = |r: &noshape_model::regen::RegenResult| {
        r.context.bodies.untracked().iter().map(|b| (b.id.clone(), b.faces.clone(), (b.shape.volume().unwrap() * 1e12).round())).collect::<Vec<_>>()
    };
    // A new session: the store's result, nothing evaluated.
    let again = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert!(again.from_store && again.evaluated.is_empty());
    assert_eq!(parts(&first), parts(&again));
    assert_eq!(first.display.features.iter().map(|s| (s.id, s.status)).collect::<Vec<_>>(), again.display.features.iter().map(|s| (s.id, s.status)).collect::<Vec<_>>());
    assert_eq!(first.display.bodies.len(), again.display.bodies.len());
    // Damaged entries: regenerated, the same parts.
    let good = store.get(key).unwrap();
    for bad in [good[..good.len() - 1].to_vec(), { let mut b = good.clone(); b[good.len() / 2] ^= 1; b }, Vec::new()] {
        store.put(key, bad);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
        assert!(!r.from_store && r.evaluated.len() == 2);
        assert_eq!(parts(&first), parts(&r));
    }
    // Another studio's result under this key (a collision): its features don't match, so it isn't used.
    let (mut other, _) = studio_with_block();
    other.features.truncate(1);
    let o = Regenerator::new().regenerate(&other, &ConfigValues::default(), &units, &RegenOptions::default());
    store.put(key, persist::encode_result(&o.context, &o.display.features).unwrap());
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert!(!r.from_store);
    assert_eq!(parts(&first), parts(&r));
    // An edit: another key, regenerated.
    let mut edited = ps.clone();
    edited.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("30 mm")));
    let e = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &opts);
    assert!(!e.from_store && e.result_key != Some(key));
}

/// A context with maps keyed by a part (an appearance, a Transform's placement) is kept too: JSON's keys are strings
/// only, and such a studio (infento's) was never stored, regenerating on every open.
#[test]
fn a_regeneration_with_part_keyed_maps_is_kept() {
    use noshape_model::regen::persist;
    let (ps, units) = studio_with_block();
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let mut ctx = (*first.context).clone();
    let id = ctx.bodies.untracked()[0].id.clone();
    ctx.part_appearance.insert(id.clone(), [0.2, 0.4, 0.6, 1.0]);
    ctx.placements.insert(id, glam::DMat4::from_translation(glam::DVec3::new(0.01, 0.0, 0.0)));
    let bytes = persist::encode_result(&ctx, &first.display.features).expect("encoded");
    let (back, states) = persist::decode_result(&bytes).expect("decoded");
    assert_eq!(back.part_appearance, ctx.part_appearance);
    assert_eq!(back.placements, ctx.placements);
    assert_eq!(states.len(), first.display.features.len());
}

/// An arrow that can be dragged without end is kept with its limits. (JSON has no infinity: such a feature's state and its
/// studio's whole result never read back, so a studio with a Ruled or Boundary surface regenerated on every open.)
#[test]
fn a_feature_with_endless_arrows_is_kept() {
    use noshape_model::display::FeatureManipulator as M;
    use noshape_model::regen::persist;
    let (ps, units) = studio_with_block();
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let mut states = first.display.features.clone();
    let (o, x) = (glam::DVec3::ZERO, glam::DVec3::X);
    let linear = |min, max| M::Linear { base: o, direction: x, offset: 0.01, min, max, secondary: false, tangential: false, primary: None };
    let angular = |min, max| M::Angular { axis_origin: o, axis_direction: x, rotation_origin: o, angle: 0.5, min, max, secondary: false, primary: None };
    let (least, most) = (f64::NEG_INFINITY, f64::INFINITY);
    states[1].manipulators = [linear(least, most), linear(0.0, most), linear(least, 2.0), angular(least, most), angular(-1.0, 1.0)].into_iter().enumerate().map(|(i, m)| (format!("arrow {i}"), m)).collect();
    let state = persist::decode_feature_state(&persist::encode_feature_state(&states[1], &first.context).unwrap()).expect("a state read back").state;
    assert_eq!(state.manipulators, states[1].manipulators);
    let (_, back) = persist::decode_result(&persist::encode_result(&first.context, &states).unwrap()).expect("a result read back");
    assert_eq!(back[1].manipulators, states[1].manipulators);
}

/// An open composite read back is still made of its members' own shapes: the next feature doesn't count it as changed.
#[test]
fn a_kept_open_composite_still_holds_its_members() {
    use noshape_model::regen::persist;
    let (mut ps, units) = studio_with_block();
    let open = |ps: &PartStudio, opts: &RegenOptions| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, opts);
    let part = open(&ps, &RegenOptions::default()).context.bodies.untracked()[0].id.clone();
    let mut composite = ps.new_feature("compositePart", &units).unwrap();
    composite.params.set("bodies", ParamValue::Query(vec![Reference::Body(part)]));
    let id = composite.id;
    ps.features.push(composite);
    let mut plane = ps.new_feature("cPlane", &units).unwrap();
    plane.params.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    ps.features.push(plane);
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let first = open(&ps, &opts);
    persist::keep_now(store.clone(), &first);
    let whole = open(&ps, &opts);
    assert!(whole.from_store);
    ps.features[3].name = "Other plane".into();
    let kept = open(&ps, &opts);
    assert_eq!(kept.evaluated, vec![ps.features[3].id]);
    for r in [&first, &whole, &kept] {
        let bodies = r.context.bodies.untracked();
        let (member, composite) = (bodies.iter().find(|b| b.composite.is_none()).unwrap(), bodies.iter().find(|b| b.id.feature == id).unwrap());
        assert!(member.shape.faces().iter().all(|f| composite.shape.index_of(f, noshape_kernel::ShapeType::Face).is_some()));
        assert_eq!(r.context.bodies.modified(), first.context.bodies.modified());
    }
}

/// A pattern's instances share one shape, so one mesh serves them all: read back they still do, each exactly where it
/// was. (Each came back as a shape of its own: a reopened studio of 1000 instances meshed and uploaded 1000 parts.)
#[test]
fn kept_pattern_instances_still_share_their_shape() {
    use noshape_model::regen::persist;
    let (ps, units) = studio_with_block();
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let mut ctx = (*first.context).clone();
    let seed = ctx.bodies.untracked()[0].clone();
    for k in 1..4 {
        let shape = seed.shape.translated(glam::DVec3::new(0.1 / 3.0 * k as f64, 0.007, 0.0)).unwrap();
        assert!(shape.is_partner(&seed.shape));
        let id = noshape_model::reference::BodyId { index: k, ..seed.id.clone() };
        let feature = id.feature;
        ctx.bodies.push(std::sync::Arc::new(noshape_model::regen::context::Body::new(id, format!("Part {}", k + 1), seed.kind, shape, seed.faces.clone(), 0, feature)));
    }
    let store = std::sync::Arc::new(MemStore::default());
    let entry = persist::encode_context(store.clone(), &mut Default::default(), &ctx).expect("kept");
    let whole = persist::encode_result(&ctx, &first.display.features).expect("kept");
    for back in [persist::decode_context(store, &entry).expect("read"), persist::decode_result(&whole).expect("read").0] {
        let (was, now) = (ctx.bodies.untracked(), back.bodies.untracked());
        assert_eq!(now.len(), 4);
        for (a, b) in was.iter().zip(now) {
            assert!(b.shape.is_partner(&now[0].shape), "one shape for all");
            assert_eq!(a.shape.location(), b.shape.location(), "not a digit moved");
            assert_eq!(a.shape.volume().unwrap(), b.shape.volume().unwrap());
        }
    }
}

/// A body or sketch that features leave alone is written once for all their contexts, and a context is read only with
/// every one of its own there and unchanged.
#[test]
fn contexts_share_the_bodies_and_sketches_they_have_in_common() {
    use noshape_model::regen::{context::Context, persist};
    let (ps, units) = studio_of_six();
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let ctx = (*first.context).clone();
    let (bodies, sketches) = (ctx.bodies.untracked().len(), ctx.sketches.len());
    assert!(bodies > 0 && sketches > 0);
    let store = std::sync::Arc::new(MemStore::default());
    let mut memo = Default::default();
    let entry = persist::encode_context(store.clone(), &mut memo, &ctx).expect("kept");
    let written = store.0.lock().unwrap().len();
    let later = Context { next_part: ctx.next_part + 1, ..ctx.clone() };
    let later_entry = persist::encode_context(store.clone(), &mut memo, &later).expect("kept");
    persist::encode_context(store.clone(), &mut Default::default(), &later).expect("kept");
    assert_eq!(store.0.lock().unwrap().len(), written, "nothing new");

    let told = |ctx: &Context| (ctx.bodies.untracked().iter().map(|b| (b.id.clone(), b.faces.clone(), b.edges.clone())).collect::<Vec<_>>(), serde_json::to_value(&ctx.sketches).unwrap());
    let back = persist::decode_context(store.clone(), &later_entry).expect("read");
    assert_eq!((told(&back), back.next_part), (told(&ctx), ctx.next_part + 1));

    let keys: Vec<_> = store.0.lock().unwrap().keys().copied().collect();
    let mut needed = 0;
    for key in keys {
        let was = store.0.lock().unwrap()[&key].clone();
        let mut damaged = was.clone();
        *damaged.last_mut().unwrap() ^= 1;
        store.0.lock().unwrap().insert(key, damaged);
        let changed = persist::decode_context(store.clone(), &entry);
        store.0.lock().unwrap().remove(&key);
        let missing = persist::decode_context(store.clone(), &entry);
        store.0.lock().unwrap().insert(key, was);
        // (A shape may come from this session's own.)
        assert_eq!(changed.is_none(), missing.is_none());
        needed += missing.is_none() as usize;
        assert!(missing.is_none_or(|c| told(&c) == told(&ctx)));
    }
    // (Each body's and sketch's own entry, and the shapes of both.)
    assert!(needed >= bodies + sketches, "{needed}");
}

/// Two bodies with a face in common (a later feature that loosens it changes both) still have it in common when their
/// context or the whole result is read back.
#[test]
fn kept_bodies_still_share_a_face_they_had_in_common() {
    use noshape_model::regen::{context::Body, persist};
    let (ps, units) = studio_with_block();
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let mut ctx = (*first.context).clone();
    let seed = ctx.bodies.untracked()[0].clone();
    let sheet = noshape_kernel::Shape::compound(&seed.shape.faces()[..2]);
    let id = noshape_model::reference::BodyId { index: 1, ..seed.id.clone() };
    let feature = id.feature;
    ctx.bodies.push(std::sync::Arc::new(Body::new(id, "Sheet".into(), seed.kind, sheet, Vec::new(), 0, feature)));
    let store = std::sync::Arc::new(MemStore::default());
    let entry = persist::encode_context(store.clone(), &mut Default::default(), &ctx).expect("kept");
    let whole = persist::encode_result(&ctx, &first.display.features).expect("kept");
    for back in [persist::decode_context(store, &entry).expect("read"), persist::decode_result(&whole).expect("read").0] {
        let [body, sheet] = back.bodies.untracked() else { panic!("two bodies") };
        for face in sheet.shape.faces() {
            assert!(body.shape.faces().iter().any(|f| f.is_same(&face)));
        }
    }
}

/// The directory store: kept, read back, another build's entry not read, a missing key nothing, past its cap the
/// least recently used gone.
#[test]
fn a_directory_store_keeps_results_per_build_within_its_cap() {
    use noshape_model::regen::ResultStore;
    use noshape_model::regen::persist::DirStore;
    let d = std::env::temp_dir().join(format!("noshape-dir-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let s = DirStore::new(d.clone(), "a", 1 << 20);
    assert!(s.get(7).is_none());
    s.put(7, vec![1, 2, 3]);
    assert_eq!(s.get(7), Some(vec![1, 2, 3]));
    assert!(DirStore::new(d.clone(), "b", 1 << 20).get(7).is_none());
    let small = DirStore::new(d.clone(), "a", 5);
    std::thread::sleep(std::time::Duration::from_millis(20));
    small.put(8, vec![4, 5, 6]);
    assert!(small.get(7).is_none(), "the older entry went");
    assert_eq!(small.get(8), Some(vec![4, 5, 6]));
    let _ = std::fs::remove_dir_all(&d);
}

/// A full store lets go of what nothing needs: a body that an entry written now refers to counts as used now, however
/// long ago it was stored (without that, a board's oldest bodies went first and none of its entries could be read).
#[test]
fn a_full_store_keeps_the_old_bodies_new_entries_need() {
    use noshape_model::regen::ResultStore;
    use noshape_model::regen::persist::DirStore;
    let d = std::env::temp_dir().join(format!("noshape-store-bodies-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let s = DirStore::new(d.clone(), "a", 2500);
    let (needed, unneeded) = ([1; 16], [2; 16]);
    s.put_blob(&needed, vec![1; 1000]);
    s.put_blob(&unneeded, vec![2; 1000]);
    for (file, minutes) in [("01", 60), ("02", 30)] {
        let file = std::fs::File::options().write(true).open(d.join(format!("{}-a.brep", file.repeat(16)))).unwrap();
        file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(minutes * 60)).unwrap();
    }
    assert!(s.has_blob(&needed), "the entry about to be written asks for it");
    s.put(7, vec![3; 1000]);
    assert!(s.get_blob(&needed).is_some(), "the body the new entry needs stays");
    assert!(s.get_blob(&unneeded).is_none(), "the one nothing asked for went");
    assert!(s.get(7).is_some());
    let _ = std::fs::remove_dir_all(&d);
}

/// The store stays within its bound through many small writes, its own and another process's.
#[test]
fn a_store_stays_within_its_cap_over_many_writes() {
    use noshape_model::regen::ResultStore;
    use noshape_model::regen::persist::DirStore;
    let d = std::env::temp_dir().join(format!("noshape-store-many-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let size = || std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum::<u64>();
    let (s, other) = (DirStore::new(d.clone(), "a", 20_000), DirStore::new(d.clone(), "b", 20_000));
    for i in 0..600 {
        s.put(i, vec![0; 100]);
        assert!(size() <= 20_000, "write {i}");
    }
    assert!(size() > 15_000, "no more goes than has to");
    other.put(0, vec![0; 15_000]);
    for i in 600..900 {
        s.put(i, vec![0; 100]);
    }
    assert!(size() <= 20_000, "what another process wrote is counted too");
    let _ = std::fs::remove_dir_all(&d);
}

/// After a reopen from the store, an edit evaluates only the edited feature and those after it: the ones before come
/// from their kept entries (their shapes kept once, by content). A damaged entry or shape is never used.
#[test]
fn an_edit_after_reopening_runs_from_the_edit_on() {
    use noshape_model::regen::persist;
    let (ps, units) = studio_with_block();
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let first = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts);
    assert_eq!(first.fresh.len(), 2);
    persist::keep_now(store.clone(), &first);
    let mut edited = ps.clone();
    edited.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("30 mm")));
    let parts = |r: &noshape_model::regen::RegenResult| {
        r.context.bodies.untracked().iter().map(|b| (b.id.clone(), b.faces.clone(), (b.shape.volume().unwrap() * 1e12).round())).collect::<Vec<_>>()
    };
    let fresh = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &RegenOptions::default());
    // A new session: the sketch from its entry, only the extrude evaluated.
    let r = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &opts);
    assert_eq!(r.evaluated, vec![edited.features[1].id]);
    assert_eq!(parts(&r), parts(&fresh));
    assert_eq!(r.display.features.iter().map(|s| s.status).collect::<Vec<_>>(), fresh.display.features.iter().map(|s| s.status).collect::<Vec<_>>());
    // The states kept but the contexts damaged: the extrude's input can't be read, so everything runs again.
    let saved = store.0.lock().unwrap().clone();
    for f in &first.fresh {
        if let Some(v) = store.0.lock().unwrap().get_mut(&persist::context_key(f.key)) {
            let n = v.len() / 2;
            v[n] ^= 1;
        }
    }
    let r = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &opts);
    assert_eq!(r.evaluated.len(), 2);
    assert_eq!(parts(&r), parts(&fresh));
    *store.0.lock().unwrap() = saved;
    // Every kept entry and shape damaged: everything evaluated again, the same parts.
    let keys: Vec<_> = store.0.lock().unwrap().keys().copied().collect();
    for k in keys {
        if let Some(v) = store.0.lock().unwrap().get_mut(&k) {
            let n = v.len() / 2;
            if n > 0 {
                v[n] ^= 1;
            }
        }
    }
    let r = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &opts);
    assert_eq!(r.evaluated.len(), 2);
    assert_eq!(parts(&r), parts(&fresh));
}

/// Everything a run made, but for how long it took.
fn made(r: &noshape_model::regen::RegenResult) -> String {
    let bodies = r.context.bodies.untracked().iter().map(|b| format!("{:?} {:?} {:?} {:.3}", b.id, b.kind, b.faces, b.shape.volume().unwrap_or(0.0) * 1e12));
    let sketches = r.context.sketches.iter().map(|s| format!("{:?}", s.feature));
    let variables = r.context.variables.iter().map(|v| format!("{v:?}"));
    let states = r.display.features.iter().map(|s| format!("{:?} {:?} {:?} {:?} {:?}", s.id, s.status, s.message, s.faulty, s.variable));
    bodies.chain(sketches).chain(variables).chain(states).collect::<Vec<_>>().join("\n")
}

/// A feature's kept state is used only where the feature would come out the same: not in a document whose features
/// evaluate as an older one's, not for a variable of another unit type, not after a feature that only looks the same.
#[test]
fn a_kept_feature_is_not_used_for_one_that_comes_out_otherwise() {
    use noshape_model::regen::persist;
    use noshape_units::{Dim, Quantity};
    let (mut ps, units) = studio_with_block();
    ps.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("#deep")));
    let mut plane = ps.new_feature("cPlane", &units).unwrap();
    plane.params.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    ps.features.push(plane);
    let store = std::sync::Arc::new(MemStore::default());
    let deep = |dim| std::collections::BTreeMap::from([("deep".to_string(), Quantity::new(0.025, dim))]);
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), document_variables: deep(Dim::LENGTH), ..Default::default() };
    let open = |ps: &PartStudio, opts: &RegenOptions| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, opts);
    let without = |opts: &RegenOptions| RegenOptions { store: None, ..opts.clone() };
    let first = open(&ps, &opts);
    assert_eq!(first.fresh.len(), 3);
    persist::keep_now(store.clone(), &first);
    // (Its last feature edited in each: the whole result kept is another studio's anyway.)
    let mut edited = ps.clone();
    edited.features[2].name = "Other plane".into();
    assert_eq!(open(&edited, &opts).evaluated, vec![edited.features[2].id], "the same features before the edit come from the store");

    let mut older = edited.clone();
    older.legacy_face_frames = true;
    let r = open(&older, &opts);
    assert_eq!(r.evaluated.len(), 3, "an older document's features are evaluated as an older document's");
    assert!(r.context.legacy_face_frames);

    let number = RegenOptions { document_variables: deep(Dim::UNITLESS), ..opts.clone() };
    for ps in [&ps, &edited] {
        let (kept, fresh) = (open(ps, &number), open(ps, &without(&number)));
        assert!(!kept.from_store);
        assert_eq!(made(&kept), made(&fresh), "#deep is a Number now");
    }

    // The sketch made anew just like the one before it; the plane after it doesn't ask for it.
    let mut anew = ps.clone();
    anew.features.remove(1);
    let kept = open(&anew, &opts);
    persist::keep_now(store.clone(), &kept);
    let mut copy = ps.new_feature("sketch", &units).unwrap();
    std::mem::swap(&mut copy.id, &mut anew.features[0].id);
    let (kept, fresh) = (open(&anew, &opts), open(&anew, &without(&opts)));
    assert!(!kept.from_store);
    assert_eq!(made(&kept), made(&fresh), "the sketch is the new one");
    let mut reg = Regenerator::new();
    let mut old = anew.clone();
    old.features[0].id = copy.id;
    reg.regenerate(&old, &ConfigValues::default(), &units, &without(&opts));
    assert_eq!(made(&reg.regenerate(&anew, &ConfigValues::default(), &units, &without(&opts))), made(&fresh), "within a session too");
}

/// An early feature changed: nothing kept after it is used, whatever it changes (a variable alone, here), and the
/// studio comes out as one that was never kept.
#[test]
fn an_early_change_throws_out_every_kept_result_after_it() {
    use noshape_model::regen::persist;
    let (block, units) = studio_with_block();
    let mut ps = block.clone();
    let mut var = ps.new_feature("assignVariable", &units).unwrap();
    var.params.set("name", ParamValue::Text("deep".into()));
    var.params.set("lengthValue", ParamValue::Expr(ExprValue::new("25 mm")));
    ps.features.insert(0, var);
    ps.features[2].params.set("depth", ParamValue::Expr(ExprValue::new("#deep")));
    let mut plane = ps.new_feature("cPlane", &units).unwrap();
    plane.params.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    ps.features.push(plane);
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let open = |ps: &PartStudio, opts: &RegenOptions| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, opts);
    persist::keep_now(store.clone(), &open(&ps, &opts));
    assert!(open(&ps, &opts).from_store);
    let ids: Vec<_> = ps.features.iter().map(|f| f.id).collect();
    let without = RegenOptions { store: None, ..opts.clone() };
    let before = made(&open(&ps, &without));
    ps.features[0].params.set("lengthValue", ParamValue::Expr(ExprValue::new("30 mm")));
    let (kept, fresh) = (open(&ps, &opts), open(&ps, &without));
    assert_eq!(kept.evaluated, ids, "the variable and everything after it");
    assert_eq!(made(&kept), made(&fresh));
    assert_ne!(made(&kept), before);
    for i in 0..ids.len() {
        let mut ps = ps.clone();
        ps.features[i].suppressed = true;
        let (kept, fresh) = (open(&ps, &opts), open(&ps, &without));
        assert_eq!(made(&kept), made(&fresh), "{} suppressed", ps.features[i].name);
    }
}

/// Crashes the first time it is asked for a Feature Studio.
#[derive(Debug, Default)]
struct CrashesOnce(std::sync::atomic::AtomicBool);

impl noshape_model::custom::CustomFeatureProvider for CrashesOnce {
    fn studio(&self, _tab: &str) -> Option<std::sync::Arc<noshape_model::custom::CompiledStudio>> {
        assert!(self.0.swap(true, std::sync::atomic::Ordering::SeqCst), "crashed (on purpose)");
        None
    }
    fn version(&self, _tab: &str) -> u64 {
        1
    }
    fn part_studios(&self, _tab: &str) -> Vec<String> {
        Vec::new()
    }
}

/// A feature a crash or a time budget cut short may come out next time: neither it nor anything after it is kept.
#[test]
fn a_feature_cut_short_is_not_kept() {
    use noshape_model::regen::persist;
    noshape_model::custom::register();
    let (mut ps, units) = studio_with_block();
    let mut custom = ps.new_feature("cube", &units).unwrap();
    custom.type_id = noshape_model::custom::type_id(noshape_model::document::TabId::new_random(), "gone");
    ps.features.insert(1, custom);
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(CrashesOnce::default())), ..Default::default() };
    let open = |ps: &PartStudio| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &opts);
    let first = open(&ps);
    assert_eq!(first.display.features[1].message.as_deref(), Some("Internal error while regenerating this feature"));
    assert_eq!(first.fresh.len(), 1, "the sketch before it is kept");
    persist::keep_now(store.clone(), &first);
    let again = open(&ps);
    assert!(!again.from_store);
    assert_eq!(again.evaluated, vec![ps.features[1].id, ps.features[2].id]);
    assert_ne!(again.display.features[1].message, first.display.features[1].message);
    persist::keep_now(store.clone(), &again);
    assert!(open(&ps).from_store);
}

/// A variable, a block as deep as it and planes: six features.
fn studio_of_six() -> (PartStudio, UnitPrefs) {
    let (mut ps, units) = studio_with_block();
    let mut var = ps.new_feature("assignVariable", &units).unwrap();
    var.params.set("name", ParamValue::Text("deep".into()));
    var.params.set("lengthValue", ParamValue::Expr(ExprValue::new("25 mm")));
    ps.features.insert(0, var);
    ps.features[2].params.set("depth", ParamValue::Expr(ExprValue::new("#deep")));
    for at in [DatumPlane::Top, DatumPlane::Front, DatumPlane::Right] {
        let mut plane = ps.new_feature("cPlane", &units).unwrap();
        plane.params.set("entities", ParamValue::Query(vec![Reference::Plane(at)]));
        ps.features.push(plane);
    }
    (ps, units)
}

/// A result a session answers from memory has nothing left to keep; one it had to make has what is new in it.
#[test]
fn a_result_asked_for_again_is_not_written_again() {
    use noshape_model::regen::persist;
    let (ps, units) = studio_of_six();
    let store = std::sync::Arc::new(MemStore::default());
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let mut session = Regenerator::new();
    let mut keep = |ps: &PartStudio| {
        store.0.lock().unwrap().clear();
        let r = session.regenerate(ps, &ConfigValues::default(), &units, &opts);
        persist::keep_now(store.clone(), &r);
        (made(&r), store.0.lock().unwrap().len())
    };
    let (first, written) = keep(&ps);
    assert!(written > 12, "the whole result, six states and six contexts: {written}");
    assert_eq!(keep(&ps), (first.clone(), 0));
    let mut edited = ps.clone();
    edited.features[5].suppressed = true;
    let (_, after) = keep(&edited);
    assert!(after > 0 && after < written, "the new result, and nothing of the features before the edit: {after}");
    assert_eq!(keep(&ps), (first, 0), "back again");
}

/// A context is kept only where the features since the last one took long: an edit goes on from the last one before it,
/// or from the one before that where it's damaged, with the same result; a quick studio keeps its whole result alone.
#[test]
fn contexts_are_kept_by_the_work_they_save() {
    use noshape_model::regen::{ResultStore, persist};
    use std::time::Duration;
    let (ps, units) = studio_of_six();
    let dir = std::env::temp_dir().join(format!("noshape-kept-steps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = |name: &str| std::sync::Arc::new(persist::DirStore::new(dir.join(name), "a", 1 << 30).keeping_every(Duration::from_secs(250)));
    let opts = |store: &std::sync::Arc<persist::DirStore>| RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let open = |ps: &PartStudio, opts: &RegenOptions| Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, opts);
    let slow = store("slow");
    let mut first = open(&ps, &opts(&slow));
    first.fresh.iter_mut().for_each(|f| f.cost = Duration::from_secs(100));
    persist::keep_now(slow.clone(), &first);
    let kept: Vec<_> = first.fresh.iter().map(|f| (slow.has(persist::feature_key(f.key)), slow.has(persist::context_key(f.key)))).collect();
    assert_eq!(kept, [(true, false), (true, false), (true, true), (true, false), (true, false), (true, true)]);

    let mut edited = ps.clone();
    edited.features[5].name = "Other plane".into();
    let ids: Vec<_> = ps.features.iter().map(|f| f.id).collect();
    let without = made(&open(&edited, &RegenOptions { store: None, ..opts(&slow) }));
    let r = open(&edited, &opts(&slow));
    assert_eq!(r.evaluated, ids[3..]);
    assert_eq!(made(&r), without);
    std::fs::write(dir.join("slow").join(format!("{:032x}-a.result", persist::context_key(first.fresh[2].key))), b"cut short").unwrap();
    let r = open(&edited, &opts(&slow));
    assert_eq!(r.evaluated, ids);
    assert_eq!(made(&r), without);

    let quick = store("quick");
    persist::keep_now(quick.clone(), &open(&ps, &opts(&quick)));
    assert_eq!(std::fs::read_dir(dir.join("quick")).unwrap().count(), 1);
    assert!(open(&ps, &opts(&quick)).from_store);
    let another_build = std::sync::Arc::new(persist::DirStore::new(dir.join("quick"), "b", 1 << 30));
    assert!(!open(&ps, &opts(&another_build)).from_store);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A store that can't be written (its folder's name taken by a file, or a full disk: every write fails) or read costs
/// the time it would have saved and nothing else.
#[test]
fn a_store_that_cannot_be_written_only_costs_time() {
    use noshape_model::regen::{ResultStore, persist};
    let (ps, units) = studio_with_block();
    let dir = std::env::temp_dir().join(format!("noshape-unwritable-results-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let taken = dir.join("taken");
    std::fs::write(&taken, b"a file").unwrap();
    // (Every name a write would use is a folder: creating the file fails, as on a full disk.)
    let full = dir.join("full");
    let open = |store: Option<std::sync::Arc<dyn ResultStore>>| {
        let opts = RegenOptions { store, custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
        Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts)
    };
    let fresh = made(&open(None));
    for at in [taken.clone(), taken.join("below"), full.clone()] {
        let store: std::sync::Arc<dyn ResultStore> = std::sync::Arc::new(persist::DirStore::new(at.clone(), "a", 1 << 30));
        if at == full {
            persist::keep_now(store.clone(), &open(Some(store.clone())));
            for entry in std::fs::read_dir(&full).unwrap().flatten() {
                std::fs::remove_file(entry.path()).unwrap();
                std::fs::create_dir(entry.path()).unwrap();
            }
        }
        for _ in 0..2 {
            let r = open(Some(store.clone()));
            assert!(!r.from_store && r.evaluated.len() == 2);
            assert_eq!(made(&r), fresh);
            persist::keep(store.clone(), &r);
            persist::finish_keeping();
        }
    }
    assert_eq!(std::fs::read(&taken).unwrap(), b"a file");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A [`MemStore`] whose rounds the test starts, which can stop taking anything after a number of writes (a process
/// killed there) or hold its writers.
#[derive(Debug, Default)]
struct RoundStore {
    kept: MemStore,
    round_now: std::sync::atomic::AtomicBool,
    writes_left: std::sync::Mutex<Option<usize>>,
    held: std::sync::Mutex<()>,
}

impl RoundStore {
    fn takes_one(&self) -> bool {
        drop(self.held.lock().unwrap());
        match &mut *self.writes_left.lock().unwrap() {
            Some(0) => false,
            Some(n) => {
                *n -= 1;
                true
            }
            None => true,
        }
    }
}

impl noshape_model::regen::ResultStore for RoundStore {
    fn get(&self, key: noshape_model::regen::RegenKey) -> Option<Vec<u8>> {
        self.kept.get(key)
    }
    fn put(&self, key: noshape_model::regen::RegenKey, bytes: Vec<u8>) {
        if self.takes_one() {
            self.kept.put(key, bytes);
        }
    }
    fn get_blob(&self, hash: &[u8; 16]) -> Option<Vec<u8>> {
        self.kept.get_blob(hash)
    }
    fn put_blob(&self, hash: &[u8; 16], bytes: Vec<u8>) {
        if self.takes_one() {
            self.kept.put_blob(hash, bytes);
        }
    }
    fn has_blob(&self, hash: &[u8; 16]) -> bool {
        self.kept.has_blob(hash)
    }
    fn round(&self) -> std::time::Duration {
        if self.round_now.load(std::sync::atomic::Ordering::SeqCst) { std::time::Duration::ZERO } else { std::time::Duration::from_secs(3600) }
    }
}

/// Regenerates `ps` into `store`, a round kept after each feature of `rounds`, and stops before feature `stop`.
fn interrupted(ps: &PartStudio, units: &UnitPrefs, store: &std::sync::Arc<RoundStore>, rounds: &'static [usize], stop: usize) {
    use std::sync::atomic::Ordering::SeqCst;
    let ids: Vec<_> = ps.features.iter().map(|f| f.id).collect();
    let cancel = noshape_model::regen::RegenCancel::default();
    let (stopping, watched) = (cancel.clone(), store.clone());
    cancel.on_evaluate(move |id| {
        let i = ids.iter().position(|x| *x == id).unwrap();
        noshape_model::regen::persist::finish_keeping();
        watched.round_now.store(rounds.contains(&i), SeqCst);
        if i == stop {
            stopping.abort();
        }
    });
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), cancel: Some(cancel), ..Default::default() };
    let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), units, &opts);
    assert_eq!(r.cancelled, stop < ps.features.len());
    noshape_model::regen::persist::finish_keeping();
    store.round_now.store(false, SeqCst);
}

/// An app closed during a long rebuild: the next opening goes on after the last round kept and ends as a rebuild that
/// nothing interrupted; an edit before that round's last feature goes back to the round before it.
#[test]
fn an_interrupted_rebuild_goes_on_where_its_last_round_ended() {
    let (ps, units) = studio_of_six();
    let ids: Vec<_> = ps.features.iter().map(|f| f.id).collect();
    let open = |ps: &PartStudio, store: Option<std::sync::Arc<RoundStore>>| {
        let opts = RegenOptions { store: store.map(|s| s as _), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
        Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &opts)
    };
    let fresh = made(&open(&ps, None));
    let cases: [(&'static [usize], usize, usize); 4] = [(&[1, 3], 5, 4), (&[1], 5, 2), (&[2], 4, 3), (&[], 5, 0)];
    for (rounds, stop, from) in cases {
        let store = std::sync::Arc::new(RoundStore::default());
        interrupted(&ps, &units, &store, rounds, stop);
        let r = open(&ps, Some(store.clone()));
        assert!(!r.from_store);
        assert_eq!(r.evaluated, ids[from..], "rounds after {rounds:?}");
        assert_eq!(made(&r), fresh, "rounds after {rounds:?}");
    }
    let store = std::sync::Arc::new(RoundStore::default());
    interrupted(&ps, &units, &store, &[1, 4], 5);
    for (edited, from) in [(5, 5), (4, 2), (3, 2), (2, 2), (1, 0), (0, 0)] {
        let mut ps = ps.clone();
        ps.features[edited].suppressed = true;
        let r = open(&ps, Some(store.clone()));
        assert_eq!(r.evaluated, ids[from..], "feature {edited} edited");
        assert_eq!(made(&r), made(&open(&ps, None)), "feature {edited} edited");
    }
}

/// What a run an edit stopped had evaluated is kept with the next run's result, which takes it from memory.
#[test]
fn a_cancelled_runs_features_are_kept_with_the_next_ones() {
    use noshape_model::regen::{RegenCancel, persist};
    let (ps, units) = studio_of_six();
    let store = std::sync::Arc::new(MemStore::default());
    let opts = |cancel| RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), cancel, ..Default::default() };
    let cancel = RegenCancel::default();
    let (stopping, last) = (cancel.clone(), ps.features[4].id);
    cancel.on_evaluate(move |id| {
        if id == last {
            stopping.abort();
        }
    });
    let mut reg = Regenerator::new();
    assert!(reg.regenerate(&ps, &ConfigValues::default(), &units, &opts(Some(cancel))).cancelled);
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &opts(None));
    assert_eq!(r.evaluated.len(), 2, "the rest from memory");
    persist::keep_now(store.clone(), &r);
    let mut edited = ps.clone();
    edited.features[5].suppressed = true;
    let r = Regenerator::new().regenerate(&edited, &ConfigValues::default(), &units, &opts(None));
    assert_eq!(r.evaluated, vec![ps.features[5].id]);
    let mut edited = ps.clone();
    edited.features[3].suppressed = true;
    assert_eq!(reg.regenerate(&edited, &ConfigValues::default(), &units, &opts(None)).fresh.len(), 3, "once only");
}

/// A process killed at any write of a round: what earlier rounds kept stays usable and nothing half-kept is used.
#[test]
fn a_rebuild_killed_at_any_write_comes_out_whole() {
    let (ps, units) = studio_of_six();
    let open = |store: Option<std::sync::Arc<RoundStore>>| {
        let opts = RegenOptions { store: store.map(|s| s as _), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
        Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts)
    };
    let fresh = made(&open(None));
    let mut least = usize::MAX;
    for writes in 0.. {
        let store = std::sync::Arc::new(RoundStore { writes_left: std::sync::Mutex::new(Some(writes)), ..Default::default() });
        interrupted(&ps, &units, &store, &[1, 3, 4], 5);
        let all = store.writes_left.lock().unwrap().is_some_and(|n| n > 0);
        let r = open(Some(store.clone()));
        assert_eq!(made(&r), fresh, "killed after {writes} writes");
        assert!(r.evaluated.len() <= least, "killed after {writes} writes: {} evaluated, {least} before", r.evaluated.len());
        least = r.evaluated.len();
        if all {
            break;
        }
    }
    assert_eq!(least, 1);
}

/// A round that still writes never holds the regeneration: the features finished meanwhile go to a later one.
#[test]
fn a_slow_store_never_holds_the_rebuild() {
    let (ps, units) = studio_of_six();
    let store = std::sync::Arc::new(RoundStore::default());
    store.round_now.store(true, std::sync::atomic::Ordering::SeqCst);
    let opts = RegenOptions { store: Some(store.clone()), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let held = store.held.lock().unwrap();
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| done.send(Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &opts)).unwrap());
        let r = ended.recv_timeout(std::time::Duration::from_secs(120));
        drop(held);
        assert_eq!(r.expect("it waited for the store").evaluated.len(), 6);
    });
    noshape_model::regen::persist::finish_keeping();
}

/// Live q-extrude-part-order-1119 (A, B, D, E): a New extrude numbers its parts in the sketch's drawing order, either
/// pick order: circles drawn left then right, right then left, middle / left / right; rectangles bottom then top. Their ids
/// stay the pick order's.
#[test]
fn a_new_extrudes_parts_follow_the_sketchs_drawing_order() {
    let circle = |sk: &mut noshape_sketch::Sketch, x: f64, y: f64| {
        sk.add_circle(DVec2::new(x, y), 0.005);
    };
    let rect = |sk: &mut noshape_sketch::Sketch, x: f64, y: f64| {
        let p: Vec<_> = [(-0.01, -0.005), (0.01, -0.005), (0.01, 0.005), (-0.01, 0.005)].iter().map(|(dx, dy)| sk.add_point(DVec2::new(x + dx, y + dy))).collect();
        for i in 0..4 {
            sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap();
        }
    };
    type Draw = fn(&mut noshape_sketch::Sketch, f64, f64);
    type Case = (&'static str, Draw, Vec<(f64, f64)>);
    let cases: [Case; 4] = [
        ("A", circle, vec![(-0.02, 0.0), (0.02, 0.0)]),
        ("B", circle, vec![(0.02, 0.0), (-0.02, 0.0)]),
        ("D", circle, vec![(0.0, 0.0), (-0.02, 0.0), (0.02, 0.0)]),
        ("E", rect, vec![(0.0, -0.02), (0.0, 0.02)]),
    ];
    for (case, draw, at) in cases {
        let units = UnitPrefs::default();
        let mut ps = PartStudio::new();
        let mut sk = noshape_sketch::Sketch::new();
        for &(x, y) in &at {
            draw(&mut sk, x, y);
        }
        let mut sketch = ps.new_feature("sketch", &units).unwrap();
        sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        let sketch_id = sketch.id;
        ps.features.push(sketch);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let centre = |k: &noshape_model::display::SketchRegionDisplay| {
            let n = k.positions.len() as f64;
            k.positions.iter().fold(DVec2::ZERO, |a, p| a + DVec2::new(p[0] as f64, p[1] as f64)) / n
        };
        let region_at = |x: f64, y: f64| {
            let k = r.display.sketches[0].regions.iter().min_by(|a, b| centre(a).distance(DVec2::new(x, y)).total_cmp(&centre(b).distance(DVec2::new(x, y)))).unwrap();
            Reference::SketchRegion { sketch: sketch_id, key: k.key.clone() }
        };
        // Picked right to left, top to bottom: never the drawing order.
        let mut picks = at.clone();
        picks.sort_by(|a, b| (b.0 + b.1).total_cmp(&(a.0 + a.1)));
        let mut ex = ps.new_feature("extrude", &units).unwrap();
        ex.params.set("entities", ParamValue::Query(picks.iter().map(|&(x, y)| region_at(x, y)).collect()));
        ex.params.set("depth", ParamValue::Expr(ExprValue::new("10 mm")));
        ps.features.push(ex);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let parts: Vec<(String, (i64, i64))> = r.display.bodies.iter().map(|b| {
            let (lo, hi) = b.bounds.unwrap();
            let c = (lo + hi) * 0.5e3;
            (b.name.clone(), (c.x.round() as i64, c.y.round() as i64))
        }).collect();
        let want: Vec<(String, (i64, i64))> = at.iter().enumerate().map(|(i, &(x, y))| (format!("Part {}", i + 1), ((x * 1e3).round() as i64, (y * 1e3).round() as i64))).collect();
        assert_eq!(parts, want, "case {case}");
        // Ids stay the pick order's (saved documents hold them; qa compat 11-20, learning-center-michael).
        let picked: Vec<(i64, i64)> = picks.iter().map(|&(x, y)| ((x * 1e3).round() as i64, (y * 1e3).round() as i64)).collect();
        for (b, (_, at)) in r.display.bodies.iter().zip(&parts) {
            let k = picked.iter().position(|p| p == at).unwrap();
            assert_eq!(b.id.index, k as u32 * 64, "case {case}: {} at {at:?}", b.name);
        }
    }
}

/// Kept results hold formatted numbers (a sketch's dimensions, an error's): with the other decimal sign they are made
/// again, in the session that made them and from a store. (Alone in a process of its own: the sign is the program's.)
#[test]
fn a_kept_result_goes_with_its_decimal_sign() {
    use noshape_model::regen::{RegenResult, persist};
    const INSIDE: &str = "NOSHAPE_TEST_DECIMAL_SIGN";
    if std::env::var_os(INSIDE).is_none() {
        let name = std::thread::current().name().expect("a test's thread").to_string();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([&name, "--exact", "--nocapture", "--test-threads", "1"])
            .env(INSIDE, "1")
            .output()
            .unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let (mut ps, units) = studio_with_block();
    let mut data = rect_with_hole(0.1, 0.05, 0.01);
    let hole = data.sketch.entities().find(|e| matches!(e.geometry, noshape_sketch::Geometry::Circle { .. })).unwrap().id;
    data.sketch.add_constraint(noshape_sketch::ConstraintKind::Diameter { curve: hole, value: 0.0205 }).unwrap();
    ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let opts = |store: Option<std::sync::Arc<MemStore>>| RegenOptions { store: store.map(|s| s as _), custom_features: Some(std::sync::Arc::new(NoStudios)), ..Default::default() };
    let run = |reg: &mut Regenerator, store: Option<std::sync::Arc<MemStore>>| reg.regenerate(&ps, &ConfigValues::default(), &units, &opts(store));
    let texts = |r: &RegenResult| r.context.sketches.iter().flat_map(|s| s.dimension_text.values().cloned()).collect::<Vec<_>>();

    let (whole, features) = (std::sync::Arc::new(MemStore::default()), std::sync::Arc::new(MemStore::default()));
    let mut session = Regenerator::new();
    let with_points = run(&mut session, None);
    persist::keep_now(whole.clone(), &with_points);
    persist::keep_now(features.clone(), &RegenResult { result_key: None, ..with_points.clone() });
    assert!(run(&mut Regenerator::new(), Some(whole.clone())).from_store);

    noshape_units::set_comma_decimal(true);
    let fresh = texts(&run(&mut Regenerator::new(), None));
    assert!(fresh.len() == 1 && fresh[0].contains(','), "{fresh:?}");
    assert_ne!(texts(&with_points), fresh);
    assert_eq!(texts(&run(&mut session, None)), fresh, "in the same session");
    assert_eq!(texts(&run(&mut Regenerator::new(), Some(whole))), fresh, "from the whole result");
    assert_eq!(texts(&run(&mut Regenerator::new(), Some(features))), fresh, "from its features");
}
