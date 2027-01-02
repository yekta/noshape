//! Assembly evaluation tests with programmatic Part Studios.

use crate::prelude::*;
use super::analysis::{auto_exploded_view, bom, interference};
use super::eval::{AssemblyEvaluator, SolveOptions};
use super::solver::Frame;
use super::*;
use crate::configuration::ConfigValues;
use crate::document::{Document, DocumentSettings, TabContent, TabId};
use crate::params::ParamValue;
use crate::partstudio::PartStudio;
use crate::reference::{BodyId, DatumPlane, Inference, Reference};
use crate::regen::{RegenOptions, Regenerator};
use crate::sketch_feature::SketchData;
use glam::{DQuat, DVec2, DVec3};
use noshape_units::{ExprValue, UnitPrefs};

fn rect(sk: &mut noshape_sketch::Sketch, x0: f64, y0: f64, w: f64, h: f64) {
    let p = [DVec2::new(x0, y0), DVec2::new(x0 + w, y0), DVec2::new(x0 + w, y0 + h), DVec2::new(x0, y0 + h)];
    let pts: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
    for i in 0..4 {
        sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap();
    }
}

/// Studio with one extruded sketch; `region` picks the extruded region
/// (largest when true, smallest otherwise).
fn extruded_studio(sk: noshape_sketch::Sketch, depth: &str, largest: bool) -> PartStudio {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sid = sketch.id;
    ps.features.push(sketch);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let regions = &r.display.sketches[0].regions;
    let pick = if largest {
        regions.iter().max_by(|a, b| a.area.partial_cmp(&b.area).unwrap())
    } else {
        regions.iter().min_by(|a, b| a.area.partial_cmp(&b.area).unwrap())
    }
    .unwrap();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key: pick.key.clone() }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new(depth)));
    ps.features.push(ex);
    ps
}

/// 40 x 20 x 10 mm block with its corner at the origin.
fn block_studio() -> PartStudio {
    let mut sk = noshape_sketch::Sketch::new();
    rect(&mut sk, 0.0, 0.0, 0.04, 0.02);
    extruded_studio(sk, "10 mm", true)
}

/// 60 x 40 x 10 mm plate centered on the origin with a 5 mm radius hole at the center.
fn plate_with_hole() -> PartStudio {
    let mut sk = noshape_sketch::Sketch::new();
    rect(&mut sk, -0.03, -0.02, 0.06, 0.04);
    sk.add_circle(DVec2::ZERO, 0.005);
    extruded_studio(sk, "10 mm", true)
}

/// Pin: radius 5 mm, 30 mm long, centered on the origin.
fn pin_studio() -> PartStudio {
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.005);
    extruded_studio(sk, "30 mm", true)
}

struct Fixture {
    doc: Document,
    studios: Vec<TabId>,
}

fn doc_with(studios: Vec<PartStudio>) -> Fixture {
    let mut doc = Document { settings: DocumentSettings::default(), tabs: Vec::new() };
    let ids = studios.into_iter().enumerate().map(|(i, s)| doc.add_tab(&format!("Part Studio {}", i + 1), TabContent::PartStudio(s))).collect();
    Fixture { doc, studios: ids }
}

fn body_of(ev: &mut AssemblyEvaluator, doc: &Document, studio: TabId) -> (BodyId, std::sync::Arc<crate::regen::RegenResult>) {
    let r = ev.studio(doc, studio, &ConfigValues::default()).unwrap();
    assert!(!r.context.bodies.is_empty(), "studio produced no bodies: {:?}", r.display.features);
    (r.context.bodies[0].id.clone(), r)
}

fn face_with(r: &crate::regen::RegenResult, needle: &str) -> Reference {
    let b = &r.context.bodies[0];
    let n = b.faces.iter().find(|f| format!("{f:?}").contains(needle)).unwrap_or_else(|| panic!("no face containing {needle}: {:#?}", b.faces));
    Reference::Face((**n).clone())
}

/// Cylindrical face: side face of the circle (entity id of the circle is the last entity).
fn cylinder_face(r: &crate::regen::RegenResult) -> Reference {
    let b = &r.context.bodies[0];
    for (i, f) in b.faces.iter().enumerate() {
        let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        if matches!(face.face_surface(), Ok(noshape_kernel::Surface::Cylinder { .. })) {
            return Reference::Face((**f).clone());
        }
    }
    panic!("no cylindrical face");
}

fn part_instance(id: u64, name: &str, studio: TabId, body: BodyId, at: DVec3, fixed: bool) -> Instance {
    Instance {
        id: InstanceId(id),
        name: name.into(),
        source: InstanceSource::Part { studio, body, config: ConfigValues::default() },
        placement: Placement { translation: at.into(), rotation: [0.0, 0.0, 0.0, 1.0] },
        fixed,
        hidden: false,
        suppressed: false,
        lock: SubassemblyLock::Flexible,
        nested: Vec::new(),
        nested_deep: Vec::new(),
        best_tessellation: false,
        reference_designator: None,
        unsuppressed_if: None,
        contents: Default::default(),
    }
}

fn conn(instance: u64, on: Reference, inference: Inference) -> MateConnectorRef {
    MateConnectorRef::on(InstanceId(instance), vec![], Reference::Implicit { on: Box::new(on), inference })
}

fn mate(id: u64, t: MateType, a: MateConnectorRef, b: MateConnectorRef) -> Mate {
    Mate::new(MateId(id), format!("{} {id}", t.name()), t, a, b)
}

fn origin_of(r: &eval::AssemblyResult, id: u64) -> DVec3 {
    DVec3::from(r.solved.placement(InstanceId(id)).unwrap().translation)
}

#[test]
fn two_blocks_fastened_face_to_face() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let o = origin_of(&res, 2);
    assert!((o - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6, "B origin {o:?}");
    assert_eq!(res.solved.dof, 0);
    assert_eq!(res.nodes[1].dof, Some(0));
    assert_eq!(res.occurrences.len(), 2);
    // Display transform matches the solved placement.
    let t = res.occurrences[1].transform.transform_point3(DVec3::ZERO);
    assert!((t - o).length() < 1e-9);
    // Stacked blocks touch but do not interfere.
    assert!(interference(&res, 1e-12).overlaps.is_empty());
    // BOM: one row, quantity 2.
    let b = bom(&res);
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].quantity, 2);

    // Offset of 5 mm: the first connector (the fixed block's top, Z up)
    // moves +5 mm along its Z relative to the second, so the second block
    // sinks 5 mm into it (live assembly/740–748, oracle_asm F2).
    let mut asm2 = asm.clone();
    asm2.mates[0].offset_z = Some(ExprValue::new("5 mm"));
    let res = ev.evaluate(&f.doc, &asm2, &SolveOptions::default(), None);
    let o = origin_of(&res, 2);
    assert!((o.z - 0.005).abs() < 1e-6, "offset: {o:?}");

    // Same-orientation connectors (live assembly/740–748: the top faces of
    // two plates, Z axes aligned): the instance picked first ends +offset
    // along its connector's Z, whichever of the two is fixed.
    let top2 = face_with(&r, "CapEnd");
    for (first, second, expect) in [(2u64, 1u64, 0.01), (1, 2, -0.01)] {
        let mut m = mate(11, MateType::Revolute, conn(first, top2.clone(), Inference::Centroid), conn(second, top2.clone(), Inference::Centroid));
        m.flip_primary = true;
        m.offset_z = Some(ExprValue::new("10 mm"));
        let a = Assembly { mates: vec![m], ..asm.clone() };
        let res = ev.evaluate(&f.doc, &a, &SolveOptions::default(), None);
        assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
        let o = origin_of(&res, 2);
        assert!((o.z - expect).abs() < 1e-6, "{first} picked first: block 2 at {o:?}");
    }

    // Flip primary: Z axes agree, so B is turned upside down and sits below A's top face.
    let mut asm3 = asm.clone();
    asm3.mates[0].flip_primary = true;
    let res = ev.evaluate(&f.doc, &asm3, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    let p = res.solved.placement(InstanceId(2)).unwrap();
    let q = DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3]);
    assert!((q * DVec3::Z).z < -0.999, "flipped orientation {:?}", q * DVec3::Z);
}

#[test]
fn a_mate_being_defined_is_solved_alone_until_solve() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Block 3 already sits on block 2 (mate 11); the new mate 10 puts 2 on 1.
    let at2 = DVec3::new(0.07, 0.03, -0.02);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), at2, false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), at2 + DVec3::new(0.0, 0.0, 0.01), false),
        ],
        mates: vec![
            mate(11, MateType::Fastened, conn(2, top.clone(), Inference::Centroid), conn(3, bottom.clone(), Inference::Centroid)),
            mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid)),
        ],
        ..Default::default()
    };
    // Before Solve: only mate 10 moves block 2; block 3 stays, mate 11 reports ok.
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions { only_mate: Some(MateId(10)), ..Default::default() }, None);
    assert!((origin_of(&res, 2) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6, "{:?}", origin_of(&res, 2));
    assert!((origin_of(&res, 3) - (at2 + DVec3::new(0.0, 0.0, 0.01))).length() < 1e-9, "{:?}", origin_of(&res, 3));
    assert!(res.mates.iter().all(|m| m.ok));
    // The instance list's degrees of freedom are the whole assembly's with
    // the new mate: block 3 is fastened through block 2 to block 1.
    let dof = |id: u64| res.nodes.iter().find(|n| n.path == [InstanceId(id)]).and_then(|n| n.dof);
    assert_eq!((dof(2), dof(3)), (Some(0), Some(0)));
    // Solve (and accepting): every mate, so block 3 follows.
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!((origin_of(&res, 3) - DVec3::new(0.0, 0.0, 0.02)).length() < 1e-6, "{:?}", origin_of(&res, 3));
    // Dragging during the edit moves the connected group (live 587–589):
    // every mate is enforced while a drag is solved.
    let drag = SolveOptions { only_mate: Some(MateId(10)), drags: vec![(InstanceId(2), DVec3::ZERO, DVec3::new(0.0, 0.0, 0.01))], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &drag, None);
    assert!((origin_of(&res, 3) - DVec3::new(0.0, 0.0, 0.02)).length() < 1e-6, "{:?}", origin_of(&res, 3));
}

#[test]
fn implicit_connector_move_offsets_the_mate() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.07, 0.03, -0.02), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let z = |ev: &mut AssemblyEvaluator, asm: &Assembly| origin_of(&ev.evaluate(&f.doc, asm, &SolveOptions::default(), None), 2).z;
    let z0 = z(&mut ev, &asm);
    // The first connector moved 5 mm along its Z: the second part follows,
    // and the connector stays implicit (no assembly mate connector).
    asm.mates[0].a.moved = Some(Box::new(super::ConnectorMove { translation: [None, None, Some(noshape_units::ExprValue::new("5 mm"))], rotation_axis: 2, rotation: None, off: false }));
    let z1 = z(&mut ev, &asm);
    assert!((z1 - z0 - 0.005).abs() < 1e-6, "{z0} -> {z1}");
    assert!(asm.connectors.is_empty());
}

#[test]
fn revolute_pin_in_plate_hole() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let hole = cylinder_face(&rp);
    let pin_face = cylinder_face(&rq);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.05, 0.04, 0.02), false),
        ],
        mates: vec![mate(10, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(2, pin_face, Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert_eq!(res.nodes[1].dof, Some(1), "revolute leaves one DOF");
    // Pin axis passes through the hole axis (x = y = 0), mid-planes coincide (z = 5 mm).
    let pin_mid = res.occurrences[1].transform.transform_point3(DVec3::new(0.0, 0.0, 0.015));
    assert!(pin_mid.truncate().length() < 1e-6 && (pin_mid.z - 0.005).abs() < 1e-6, "pin mid {pin_mid:?}");
    // Pin and hole have equal radii: no interference.
    assert!(interference(&res, 1e-10).overlaps.is_empty());

    // Drive the revolute to 90 degrees: the pin's local X axis turns about the hole axis.
    let solved = res.prepared.solve(&SolveOptions { drive: Some((MateId(10), std::f64::consts::FRAC_PI_2)), ..Default::default() });
    assert!(solved.converged);
    let v0 = solved.mate_values[&MateId(10)][0];
    assert!((v0 - std::f64::consts::FRAC_PI_2).abs() < 1e-5, "driven angle {v0}");
    let p = solved.placement(InstanceId(2)).unwrap();
    assert!(DVec3::from(p.translation).truncate().length() < 1e-6, "pin stays on axis: {:?}", p.translation);

    // A revolute leaves the pin free to spin: dragging a point on its rim rotates it.
    let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::new(0.005, 0.0, 0.015), DVec3::new(0.0, 0.01, 0.005))], ..Default::default() });
    assert!(s.converged);
    let p = s.placement(InstanceId(2)).unwrap();
    assert!(DVec3::from(p.translation).truncate().length() < 1e-6, "drag keeps pin on axis: {:?}", p.translation);
}

#[test]
fn slider_respects_limits() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut m = mate(10, MateType::Slider, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid));
    // Live's sense (oracle_asm S1): B above A reads negative.
    m.limits = vec![("z".into(), Limits { min: Some(ExprValue::new("-20 mm")), max: Some(ExprValue::new("0 mm")) })];
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert_eq!(res.nodes[1].dof, Some(1));
    // Drag far beyond the max limit: stops at 20 mm above A's top face.
    let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::new(0.02, 0.01, 0.0), DVec3::new(0.03, 0.0, 0.08))], ..Default::default() });
    let o = DVec3::from(s.placement(InstanceId(2)).unwrap().translation);
    assert!(o.x.abs() < 1e-6 && o.y.abs() < 1e-6, "slides along Z only: {o:?}");
    assert!((o.z - 0.03).abs() < 1e-4, "clamped to max limit (10 mm top + 20 mm): {o:?}");
    // Drag inside the range: follows.
    let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::new(0.02, 0.01, 0.0), DVec3::new(0.02, 0.01, 0.025))], ..Default::default() });
    let o = DVec3::from(s.placement(InstanceId(2)).unwrap().translation);
    assert!((o.z - 0.025).abs() < 1e-3, "inside range: {o:?}");
}

/// Live asm/feel3-1118: a Revolute limited to 30°..60° (Part 1 fixed) stops exactly at 60° on a long drag one way and
/// at 30° the other way, with no message.
#[test]
fn a_revolute_drag_stops_at_its_limits() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut m = mate(10, MateType::Revolute, conn(2, bottom, Inference::Centroid), conn(1, top, Inference::Centroid));
    m.limits = vec![("rz".into(), Limits { min: Some(ExprValue::new("30 deg")), max: Some(ExprValue::new("60 deg")) })];
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let start = res.mates[0].values[0].to_degrees();
    assert!((30.0 - 1e-6..=60.0 + 1e-6).contains(&start), "starts inside the range: {start}");
    // Block <2>'s local origin, a bottom corner, in the world.
    let corner = DVec3::from(res.solved.placement(InstanceId(2)).unwrap().translation);
    let axis = DVec3::new(0.02, 0.01, 0.01);
    // As the view drags: each pointer step solved from the drag's start, seen from the top; the pointer 100° round.
    let start: std::collections::HashMap<InstanceId, Placement> = res.solved.placements.iter().cloned().collect();
    let drag_to = |turn: f64| {
        let target = axis + DQuat::from_rotation_z(turn.to_radians()) * (corner - axis);
        let opts = SolveOptions { drags: vec![(InstanceId(2), DVec3::ZERO, target)], drag_view: Some(DVec3::Z), start: Some(start.clone()), ..Default::default() };
        res.prepared.solve_drag(&opts, &[corner], true).0.mate_values[&MateId(10)][0].to_degrees()
    };
    let ends = [100.0, -100.0].map(drag_to);
    let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    assert!((lo - 30.0).abs() < 1e-3 && (hi - 60.0).abs() < 1e-3, "stops at 30° and 60°: {ends:?}");
    // Seen askew (live hm1222-userflow5 s178, asm433-rev-limits-drag-positive: exactly the limit).
    let view = DVec3::new(-0.433013, 0.75, -0.5);
    let far = DVec3::new(0.1, 0.05, 0.0);
    for turn in (-150..=150).step_by(10).filter(|t| !(-20..=20).contains(t)) {
        let target = axis + DQuat::from_rotation_z(f64::from(turn).to_radians()) * (corner + far - axis);
        let opts = SolveOptions { drags: vec![(InstanceId(2), far, target)], drag_view: Some(view), start: Some(start.clone()), ..Default::default() };
        let at = res.prepared.solve_drag(&opts, &[corner + far], true).0.mate_values[&MateId(10)][0].to_degrees();
        let inside = (-60..=-40).contains(&turn);
        assert!(inside || (at - 30.0).abs() < 1e-5 || (at - 60.0).abs() < 1e-5, "{turn}° askew stops at {at}");
    }
}

/// A drag step one solve lands takes that solve (a Slider's block pulled
/// along its axis); one the mates hold off its pointer reports it and takes
/// the substeps from the drag's start (`Prepared::solve_drag`).
#[test]
fn a_drag_step_lands_in_one_solve_when_it_can() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let m = mate(10, MateType::Slider, conn(1, face_with(&r, "CapEnd"), Inference::Centroid), conn(2, face_with(&r, "CapStart"), Inference::Centroid));
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let (local, from) = (DVec3::new(0.02, 0.01, 0.0), DVec3::new(0.02, 0.01, 0.02));
    let drag = |to: DVec3| SolveOptions { drags: vec![(InstanceId(2), local, to)], start: Some(start.clone()), skip_dof: true, ..Default::default() };
    // Along the axis, 10 mm (four substeps' worth): one solve lands it.
    let (s, landed) = res.prepared.solve_drag(&drag(DVec3::new(0.02, 0.01, 0.03)), &[from], true);
    assert!(landed);
    assert!((DVec3::from(s.placement(InstanceId(2)).unwrap().translation).z - 0.03).abs() < 1e-6);
    // Sideways: the Slider holds it off the pointer.
    let (s, landed) = res.prepared.solve_drag(&drag(DVec3::new(0.03, 0.01, 0.03)), &[from], true);
    assert!(!landed);
    let o = DVec3::from(s.placement(InstanceId(2)).unwrap().translation);
    assert!(o.x.abs() < 1e-6 && o.y.abs() < 1e-6, "slides along Z only: {o:?}");
    // The next step skips the single solve, with the same result.
    let (t, _) = res.prepared.solve_drag(&drag(DVec3::new(0.03, 0.01, 0.03)), &[from], false);
    assert!((DVec3::from(t.placement(InstanceId(2)).unwrap().translation) - o).length() < 1e-9);
}

/// Live asm/drag-feel-1122 (Slider): in an isometric view a Slider's part follows the pointer's component along its
/// axis on screen, all of it (the part's offset the pointer's: -155 px for -152), not the shorter 3D projection of a
/// point at the pointer's depth (2/3 of it here); the sideways component moves nothing.
#[test]
fn a_slider_drag_follows_the_pointer_on_screen_in_an_iso_view() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let m = mate(10, MateType::Slider, conn(1, face_with(&r, "CapEnd"), Inference::Centroid), conn(2, face_with(&r, "CapStart"), Inference::Centroid));
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let view = DVec3::new(-1.0, -1.0, -1.0).normalize();
    let up = (DVec3::Z - view * view.z).normalize();
    let right = up.cross(view);
    let (local, from) = (DVec3::new(0.02, 0.01, 0.0), DVec3::new(0.02, 0.01, 0.02));
    let dy = 0.01;
    let opts = SolveOptions { drags: vec![(InstanceId(2), local, from + up * dy + right * 0.004)], drag_view: Some(view), start: Some(start), skip_dof: true, ..Default::default() };
    let (s, _) = res.prepared.solve_drag(&opts, &[from], true);
    let moved = DVec3::from(s.placement(InstanceId(2)).unwrap().translation) - DVec3::new(0.0, 0.0, 0.02);
    assert!(moved.x.abs() < 1e-7 && moved.y.abs() < 1e-7, "along its axis only: {moved:?}");
    assert!((moved.dot(up) - dy).abs() < 1e-7, "the pointer's whole on-screen move along the axis: {} of {dy}", moved.dot(up));
}

/// Live hm1226-cylhold and -cylholdup: a block on a Cylindrical mate, held 8.7 mm from its axis at its centre's depth:
/// 5 to 140 px to the right (a pixel is 0.0648 mm) turn it 6.344° to its farthest reach on screen and lift it 0.555 mm, so
/// that the held point stays level there; straight up only slides it, 1.495 mm for 20 px.
#[test]
fn a_cylindrical_drag_turns_to_its_reach_and_slides_the_rest() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let m = mate(10, MateType::Cylindrical, conn(2, face_with(&r, "CapStart"), Inference::Centroid), conn(1, face_with(&r, "CapEnd"), Inference::Centroid));
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let rest = eval::placement_to_frame(&res.solved.placement(InstanceId(2)).unwrap());
    let view = DVec3::new(-0.433013, 0.75, -0.5).normalize();
    let up = DVec3::new(-0.25, 0.433013, 0.866025);
    let right = view.cross(up);
    let from = DVec3::new(0.02 + 0.00702, 0.01 + 0.00516, 0.0265);
    let pulled = |x_px: f64, y_px: f64| {
        let to = from + (right * x_px + up * y_px) * 0.064755e-3;
        let opts = SolveOptions { drags: vec![(InstanceId(2), rest.inverse().transform_point(from), to)], drag_view: Some(view), start: Some(start.clone()), skip_dof: true, ..Default::default() };
        let s = res.prepared.solve_drag(&opts, &[from], true).0;
        let now = eval::placement_to_frame(&s.placement(InstanceId(2)).unwrap());
        let x = now.rotation * rest.rotation.inverse() * DVec3::X;
        (x.y.atan2(x.x).to_degrees(), (now.origin.z - rest.origin.z) * 1e3)
    };
    for px in [5.0, 10.0, 25.0, 40.0, 80.0, 140.0] {
        let (turn, lift) = pulled(px, 0.0);
        assert!((turn + 6.344).abs() < 0.1 && (lift - 0.555).abs() < 0.01, "{px} px to the right: {turn}°, {lift} mm");
    }
    let (turn, lift) = pulled(0.0, 20.0);
    assert!(turn.abs() < 1e-3 && (lift - 1.495).abs() < 1e-3, "20 px up: {turn}°, {lift} mm");
}

/// Live asm drag probes 4 (request 1870): a block on a Ball to a fixed one
/// turns as an arcball about the ball's centre: dragged in the top view past
/// its reach, the grabbed point points at the pointer in plan and tilts by asin(d / R), whatever the distance (d: the
/// height of the part's centre over the ball's, where the point is held; R: the point's distance from the ball's centre).
#[test]
fn a_ball_drag_turns_as_an_arcball() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let m = mate(10, MateType::Ball, conn(1, face_with(&r, "CapEnd"), Inference::Centroid), conn(2, face_with(&r, "CapStart"), Inference::Centroid));
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false),
        ],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let pose0 = eval::placement_to_frame(&start[&InstanceId(2)]);
    // The ball's centre: the fixed block's top face centroid; the grabbed point: B's far top corner, held at B's centre.
    let grab_local = DVec3::new(0.04, 0.02, 0.005);
    let g0 = pose0.transform_point(grab_local);
    let centre = DVec3::new(0.02, 0.01, 0.01);
    let (r0, d) = (g0 - centre, (g0 - centre).z);
    let radius = r0.length();
    for far in [0.05, 0.2] {
        let to = g0 + DVec3::new(far, far * 0.5, 0.0);
        let opts = SolveOptions { drags: vec![(InstanceId(2), grab_local, to)], drag_view: Some(DVec3::Z), start: Some(start.clone()), skip_dof: true, ..Default::default() };
        let (s, landed) = res.prepared.solve_drag(&opts, &[g0], true);
        assert!(landed);
        let pose = eval::placement_to_frame(&s.placement(InstanceId(2)).unwrap());
        let g = pose.transform_point(grab_local) - centre;
        let plan = (to - centre).truncate().normalize();
        assert!((g.truncate().normalize() - plan).length() < 1e-9, "points at the pointer in plan: {g:?}");
        let tilt = (pose.rotation * DVec3::Z).angle_between(DVec3::Z);
        assert!((tilt - (d / radius).asin()).abs() < 1e-9, "{far}: tilt {}°", tilt.to_degrees());
    }
    // Seen askew (live hm1227-asm-balledit2 s18): pressed (5, -5, 10) mm off the ball, 200 px right and 60 up.
    let (view, up) = (DVec3::new(-0.433013, 0.75, -0.5), DVec3::new(-0.25, 0.433013, 0.866025));
    let pressed = centre + DVec3::new(0.005, -0.005, 0.01);
    let held = pressed + view * (centre + DVec3::Z * 0.005 - pressed).dot(view);
    let to = held + (view.cross(up) * 200.0 + up * 60.0) * 0.064755e-3;
    let opts = SolveOptions { drags: vec![(InstanceId(2), pose0.inverse().transform_point(held), to)], drag_view: Some(view), start: Some(start.clone()), skip_dof: true, ..Default::default() };
    let (s, _) = res.prepared.solve_drag(&opts, &[held], true);
    let turn = eval::placement_to_frame(&s.placement(InstanceId(2)).unwrap()).rotation * pose0.rotation.inverse();
    let live = DQuat::from_axis_angle(DVec3::new(-0.7403, 0.6720, 0.0189).normalize(), 44.782f64.to_radians());
    assert!(turn.angle_between(live) < 0.4f64.to_radians(), "{:.2}° off live's turn", turn.angle_between(live).to_degrees());
}

/// The centre of [`ball_dragged`]'s ball, live's view and up (hm1227-asm-balledit2 s18), and a pixel's move there.
fn ball_view() -> (DVec3, DVec3, DVec3, f64) {
    (DVec3::new(0.02, 0.01, 0.01), DVec3::new(-0.433013, 0.75, -0.5).normalize(), DVec3::new(-0.25, 0.433013, 0.866025).normalize(), 0.064755e-3)
}

/// A block on a Ball at the middle of a fixed block's top face, with these limits: its pose once dragged by a point from
/// a pose to a target. Without a drag, its rest pose.
fn ball_dragged(limits: Vec<(String, Limits)>) -> impl Fn(Option<(Frame, DVec3, DVec3)>) -> Frame {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut m = mate(10, MateType::Ball, conn(1, face_with(&r, "CapEnd"), Inference::Centroid), conn(2, face_with(&r, "CapStart"), Inference::Centroid));
    m.limits = limits;
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false)],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let rest: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    move |drag| {
        let Some((from, held, to)) = drag else {
            return eval::placement_to_frame(&rest[&InstanceId(2)]);
        };
        let mut start = rest.clone();
        start.insert(InstanceId(2), eval::frame_to_placement(&from));
        let opts = SolveOptions { drags: vec![(InstanceId(2), from.inverse().transform_point(held), to)], drag_view: Some(ball_view().1), start: Some(start), skip_dof: true, ..Default::default() };
        eval::placement_to_frame(&res.prepared.solve_drag(&opts, &[held], true).0.placement(InstanceId(2)).unwrap())
    }
}

/// Live hm1229-asm-draglim-ball2 t1: a Ball with a 30° cone, its part pulled 220 px up, right, left and down. At the limit
/// the part leans 30°, hardly turns about itself (31.6° in all at 60 px up, 30.1° at 220), and goes back with the pointer.
#[test]
fn a_ball_drag_past_its_cone_leans_at_the_limit() {
    let dragged = ball_dragged(vec![("cone".into(), Limits { min: None, max: Some(ExprValue::new("30 deg")) })]);
    let pose0 = dragged(None);
    let (centre, view, up, px_m) = ball_view();
    let pressed = centre + DVec3::new(0.005, -0.005, 0.01);
    let held = pressed + view * (centre + DVec3::Z * 0.01 - pressed).dot(view);
    let mut wrong = Vec::new();
    for (name, way) in [("up", up), ("right", view.cross(up)), ("left", -view.cross(up)), ("down", -up)] {
        for px in [20.0, 40.0, 60.0, 80.0, 120.0, 160.0, 220.0, 120.0, 0.0] {
            let pose = dragged(Some((pose0, held, held + way * (px * px_m))));
            let off = (pose.transform_point(pose0.inverse().transform_point(centre)) - centre).length();
            let tilt = (pose.rotation * DVec3::Z).angle_between(DVec3::Z).to_degrees();
            let turn = pose.rotation.angle_between(pose0.rotation).to_degrees();
            let at_limit = name != "up" || px < 60.0 || ((tilt - 30.0).abs() < 0.2 && turn < 32.5);
            let back = px > 0.0 || turn < 1e-6;
            if off > 1e-8 || tilt > 30.01 || !at_limit || !back {
                wrong.push(format!("{name} {px}: tilt {tilt:.2}°, turn {turn:.2}°, centre {:.6} mm off", off * 1e3));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A Ball past its 30° cone is steady, from rest and from a lean at the limit: the pointer goes out in eight directions, and
/// round the press at 100 px, a pixel at a time. The centre stays put and the lean within the limit; no pixel turns the
/// part much more than it turns a Ball without a limit; and inside the limit it stands as that one does.
#[test]
fn a_ball_past_its_cone_follows_the_pointer_without_a_jump() {
    let limited = ball_dragged(vec![("cone".into(), Limits { min: None, max: Some(ExprValue::new("30 deg")) })]);
    let free = ball_dragged(vec![]);
    let rest = limited(None);
    let (centre, view, up, px_m) = ball_view();
    let right = view.cross(up);
    let tilt = |p: &Frame| (p.rotation * DVec3::Z).angle_between(DVec3::Z).to_degrees();
    let apart = |a: &Frame, b: &Frame| a.rotation.angle_between(b.rotation).to_degrees();
    let held_on = |pose: &Frame| pose.transform_point(rest.inverse().transform_point(centre + DVec3::new(0.005, -0.005, 0.01)));
    let leaning = limited(Some((rest, held_on(&rest), held_on(&rest) + right * (150.0 * px_m))));
    assert!((tilt(&leaning) - 30.0).abs() < 0.2, "at the limit: {}", tilt(&leaning));
    let way = |deg: f64| right * deg.to_radians().cos() + up * deg.to_radians().sin();
    let mut paths: Vec<(String, Vec<DVec3>)> = (0..8).map(|k| k as f64 * 45.0).map(|deg| (format!("{deg}°"), (0..=220).map(|px| way(deg) * px as f64).collect())).collect();
    paths.push(("round".into(), (0..=628).map(|k| way(k as f64 * 360.0 / 628.0) * 100.0).collect()));
    let (mut wrong, mut inside, mut outside) = (Vec::new(), 0, 0);
    for (from_name, from) in [("rest", rest), ("the limit", leaning)] {
        let held = held_on(&from);
        for (name, path) in &paths {
            let mut last: Option<(Frame, Frame)> = None;
            for (k, by) in path.iter().enumerate() {
                let to = held + *by * px_m;
                let (l, f) = (limited(Some((from, held, to))), free(Some((from, held, to))));
                let off = (l.transform_point(rest.inverse().transform_point(centre)) - centre).length();
                let step = last.as_ref().map_or((0.0, 0.0), |(l0, f0)| (apart(l0, &l), apart(f0, &f)));
                let follows = tilt(&f) > 29.99 || apart(&l, &f) < 0.01;
                if off > 1e-8 || tilt(&l) > 30.01 || step.0 > (3.0 * step.1).max(3.0) || !follows {
                    wrong.push(format!("{from_name} {name} {k}: tilt {:.2}° (free {:.2}°), {:.2}° apart, step {:.2}° (free {:.2}°), centre {:.6} mm off", tilt(&l), tilt(&f), apart(&l, &f), step.0, step.1, off * 1e3));
                }
                *if tilt(&f) > 30.0 { &mut outside } else { &mut inside } += 1;
                last = Some((l, f));
            }
        }
    }
    assert!(inside > 100 && outside > 1000, "{inside} places inside the limit, {outside} past it");
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong[..wrong.len().min(30)].join("\n"));
}

/// Live hm1228-asm-draglim-planar t1: a Planar mate's X free from its start to 10 mm on, Y from its start to 10 mm back,
/// the part held 8.75 mm over its mate point and 2.2 mm beside it. It follows the pointer unturned as far as the limits let
/// it; past them the mate point stays at the limit and the part turns about it, to bring the held point nearest the pointer.
#[test]
fn a_planar_drag_past_its_limits_turns_about_the_mate_point() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let held_by = |limits: Vec<(String, Limits)>, at: DVec3| {
        let mut m = mate(10, MateType::Planar, conn(2, face_with(&r, "CapStart"), Inference::Centroid), conn(1, face_with(&r, "CapEnd"), Inference::Centroid));
        m.limits = limits;
        Assembly {
            instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), at, false)],
            mates: vec![m],
            ..Default::default()
        }
    };
    let rest = DVec3::new(0.0, 0.0, 0.01);
    let mut values_at = |x: f64, y: f64| ev.evaluate(&f.doc, &held_by(vec![], rest + DVec3::new(x, y, 0.0)), &SolveOptions::default(), None).mates[0].values;
    let (v0, vx, vy) = (values_at(0.0, 0.0), values_at(0.001, 0.0), values_at(0.0, 0.001));
    let range = |from: f64, ahead: bool| {
        let (lo, hi) = if ahead { (from, from + 0.01) } else { (from - 0.01, from) };
        Limits { min: Some(ExprValue::new(format!("{} mm", lo * 1e3))), max: Some(ExprValue::new(format!("{} mm", hi * 1e3))) }
    };
    assert!((vx[1] - v0[1]).abs() > 0.9e-3 && (vy[2] - v0[2]).abs() > 0.9e-3, "the mate's X and Y are the world's: {v0:?} {vx:?} {vy:?}");
    let asm = held_by(vec![("x".into(), range(v0[1], vx[1] > v0[1])), ("y".into(), range(v0[2], vy[2] < v0[2]))], rest);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let pose0 = eval::placement_to_frame(&start[&InstanceId(2)]);
    let mate_point = DVec3::new(0.02, 0.01, 0.01);
    let view = DVec3::new(-0.433013, 0.75, -0.5);
    let up = DVec3::new(-0.25, 0.433013, 0.866025);
    // The pointer's move, right and down in px of 0.064755 mm: the mate point's move in mm and the turn, in degrees.
    let pulled = |beside: DVec3, right_px: f64, down_px: f64| {
        let held = mate_point + beside * 1e-3;
        let to = held + (view.cross(up) * right_px - up * down_px) * 0.064755e-3;
        let opts = SolveOptions { drags: vec![(InstanceId(2), pose0.inverse().transform_point(held), to)], drag_view: Some(view), start: Some(start.clone()), skip_dof: true, ..Default::default() };
        let s = res.prepared.solve_drag(&opts, &[held], true).0;
        let now = eval::placement_to_frame(&s.placement(InstanceId(2)).unwrap());
        let x = now.rotation * pose0.rotation.inverse() * DVec3::X;
        let at = (now.transform_point(pose0.inverse().transform_point(mate_point)) - mate_point) * 1e3;
        (at, x.y.atan2(x.x).to_degrees())
    };
    let near = DVec3::new(-1.0825, 1.875, 8.75);
    for (right, down, (x, y), turn, by) in [
        (100.24, 28.94, (7.49, 0.0), 0.0, 0.5),
        (164.04, 47.36, (10.0, 0.0), -61.7, 3.0),
        (191.38, 55.25, (10.0, 0.0), -90.6, 3.0),
        (-24.7, -7.1, (0.0, 0.0), 38.1, 3.0),
        (-41.2, -11.9, (0.0, 0.0), 55.8, 3.0),
    ] {
        let (at, turned) = pulled(near, right, down);
        assert!((at - DVec3::new(x, y, 0.0)).length() < 0.06, "{right} px right: the mate point is {at:?} mm on, live's {x}, {y}");
        assert!((turned - turn).abs() < by, "{right} px right: turned {turned}°, live's {turn}°");
    }
}

/// Live hm1228-asm-draglim-pinlim t1: a Pin slot pulled past its slide's limit stays at it and turns with the pointer.
#[test]
fn a_pin_slot_drag_past_its_limit_turns_there() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut m = mate(10, MateType::PinSlot, conn(2, face_with(&r, "CapStart"), Inference::Centroid), conn(1, face_with(&r, "CapEnd"), Inference::Centroid));
    m.limits = vec![("x".into(), Limits { min: Some(ExprValue::new("-2 mm")), max: Some(ExprValue::new("2 mm")) })];
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false)],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let pose0 = eval::placement_to_frame(&start[&InstanceId(2)]);
    let pin = DVec3::new(0.02, 0.01, 0.01);
    let held = pin + DVec3::new(0.0, 0.008, 0.005);
    for by in [DVec3::new(0.03, 0.0, 0.0), DVec3::new(-0.03, 0.0, 0.0), DVec3::new(0.05, -0.02, 0.0)] {
        let opts = SolveOptions { drags: vec![(InstanceId(2), pose0.inverse().transform_point(held), held + by)], drag_view: Some(DVec3::Z), start: Some(start.clone()), skip_dof: true, ..Default::default() };
        let s = res.prepared.solve_drag(&opts, &[held], true).0;
        assert!((s.mate_values[&MateId(10)][1].abs() - 0.002).abs() < 1e-7, "{by:?}: the slide is at {} mm", s.mate_values[&MateId(10)][1] * 1e3);
        let now = eval::placement_to_frame(&s.placement(InstanceId(2)).unwrap());
        let centre = now.transform_point(pose0.inverse().transform_point(pin));
        let (arm, pull) = (now.transform_point(pose0.inverse().transform_point(held)) - centre, held + by - centre);
        assert!(arm.truncate().angle_to(pull.truncate()).abs() < 1e-3, "{by:?}: points at the pointer: {arm:?} {pull:?}");
    }
}

#[test]
fn interference_bom_and_explode() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.005), false),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.1, 0.0, 0.0), false),
        ],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let hits = interference(&res, 1e-12).overlaps;
    assert_eq!(hits.len(), 1, "{hits:?}");
    let expected = 0.04 * 0.02 * 0.005;
    assert!((hits[0].volume - expected).abs() < 1e-10, "{} vs {expected}", hits[0].volume);
    // The Interference detection dialog: only the instances to analyze, with
    // the overlap's box and mesh (live assembly/735–736).
    let rows = super::analysis::instance_interferences(&res, &[InstanceId(1), InstanceId(2)], false).overlaps;
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].a.clone(), rows[0].b.clone()), (vec![InstanceId(1)], vec![InstanceId(2)]));
    let (lo, hi) = rows[0].overlap.bounds;
    assert!(((hi - lo) - DVec3::new(0.04, 0.02, 0.005)).length() < 1e-6, "{lo:?} {hi:?}");
    assert!(!rows[0].overlap.indices.is_empty());
    let apart = super::analysis::instance_interferences(&res, &[InstanceId(1), InstanceId(3)], false);
    assert!(apart.overlaps.is_empty() && apart.not_computed.is_empty(), "{apart:?}");
    // A part without a shape: its pairs are named with the reason, not left out as if they didn't overlap; the one far
    // away needs no shape to tell.
    let mut broken = res.clone();
    broken.occurrences[1].body = BodyId { feature: crate::reference::FeatureId(u64::MAX), index: 0 };
    let why = "the part isn't in its Part Studio".to_string();
    let named = |c: Vec<super::analysis::NotComputed>| c.into_iter().map(|n| (n.a, n.b, n.reason)).collect::<Vec<_>>();
    let pair = vec![(vec![InstanceId(1)], vec![InstanceId(2)], why)];
    let checked = super::analysis::instance_interferences(&broken, &[InstanceId(1), InstanceId(2), InstanceId(3)], false);
    assert!(checked.overlaps.is_empty(), "{checked:?}");
    assert_eq!(named(checked.not_computed), pair);
    let checked = interference(&broken, 1e-12);
    assert!(checked.overlaps.is_empty(), "{checked:?}");
    assert_eq!(named(checked.not_computed), pair);
    let b = bom(&res);
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].quantity, 3);
    // Unconstrained instances keep 6 DOF; fixed keeps 0.
    assert_eq!(res.nodes[0].dof, Some(0));
    assert_eq!(res.nodes[2].dof, Some(6));

    // Exploded view moves instances apart (display only).
    let view = auto_exploded_view(&res, "Exploded view 1", 1.0);
    let mut asm2 = asm.clone();
    asm2.exploded_views.push(view);
    let ex = ev.evaluate(&f.doc, &asm2, &SolveOptions::default(), Some(0));
    let moved = ex.occurrences.iter().zip(res.occurrences.iter()).filter(|(a, b)| !a.transform.abs_diff_eq(b.transform, 1e-9)).count();
    assert!(moved >= 2, "exploded view should move instances");
    assert_eq!(ex.solved.placements, res.solved.placements, "explode does not change placements");
}

/// Four blocks: the second and the fourth fastened onto the first, the third onto the second by the mate called `bad`.
fn stack_with(bad: &str) -> (Fixture, Assembly, AssemblyEvaluator) {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    let block = |id: u64| part_instance(id, &format!("Block <{id}> of {bad}"), f.studios[0], body.clone(), DVec3::new(0.1 * (id - 1) as f64, 0.0, 0.0), id == 1);
    let on = |id: u64, name: &str, a: u64, af: &Reference, b: u64, bf: &Reference| Mate {
        name: name.into(),
        ..mate(id, MateType::Fastened, conn(a, af.clone(), Inference::Centroid), conn(b, bf.clone(), Inference::Centroid))
    };
    let asm = Assembly {
        instances: (1..=4).map(block).collect(),
        mates: vec![on(10, "first", 1, &top, 2, &bottom), on(11, bad, 2, &top, 3, &bottom), on(12, "last", 1, &bottom, 4, &top)],
        ..Default::default()
    };
    (f, asm, ev)
}

/// A crash while an assembly is prepared or solved is the error of the mate behind it: its part stays where it was, the
/// other mates hold, and without the mate all is well.
#[test]
fn a_crash_is_the_error_of_the_mate_behind_it() {
    use eval::crash::{CRASHED, Stage, crash_on_purpose};
    for (stage, bad) in [(Stage::Prepare, "crashes in prepare"), (Stage::Solve, "crashes in solve")] {
        let (f, asm, mut ev) = stack_with(bad);
        crash_on_purpose(stage, bad);
        for round in 0..2 {
            let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
            let states: Vec<_> = res.mates.iter().map(|m| (m.ok, m.inactive, m.message.as_deref())).collect();
            assert_eq!(states, [(true, false, None), (false, false, Some(CRASHED)), (true, false, None)], "{bad} {round}");
            assert!(res.has_errors() && !res.crashed && res.prepared.left_out);
            assert_eq!(res.occurrences.len(), 4);
            for (id, want) in [(1, DVec3::ZERO), (2, DVec3::new(0.0, 0.0, 0.01)), (3, DVec3::new(0.2, 0.0, 0.0)), (4, DVec3::new(0.0, 0.0, -0.01))] {
                assert!((origin_of(&res, id) - want).length() < 1e-9, "{bad} {id}: {:?}", origin_of(&res, id));
            }
            assert_eq!(res.nodes.iter().map(|n| n.dof).collect::<Vec<_>>(), [Some(0), Some(0), Some(6), Some(0)]);
        }
        let mut cured = asm.clone();
        cured.mates[1].suppressed = true;
        let res = ev.evaluate(&f.doc, &cured, &SolveOptions::default(), None);
        assert!(!res.has_errors() && !res.prepared.left_out, "{bad}");
    }
}

/// An instance that crashes the evaluation is in error and not shown; the others are.
#[test]
fn a_crash_is_the_error_of_the_instance_behind_it() {
    let (f, asm, mut ev) = stack_with("the instances' stack");
    eval::crash::crash_on_purpose(eval::crash::Stage::Prepare, "Block <3> of the instances' stack");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.nodes.iter().map(|n| n.error.is_some()).collect::<Vec<_>>(), [false, false, true, false]);
    assert_eq!(res.occurrences.iter().map(|o| o.path[0].0).collect::<Vec<_>>(), [1, 2, 4]);
    assert!((origin_of(&res, 4) - DVec3::new(0.0, 0.0, -0.01)).length() < 1e-9);
}

/// Past what leaving items out can cure, the evaluation is in error as a whole.
#[test]
fn a_crash_of_the_whole_evaluation_is_an_error() {
    let (f, asm, mut ev) = stack_with("the whole stack");
    eval::crash::crash_on_purpose(eval::crash::Stage::Whole, "the whole stack");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.crashed && res.has_errors() && res.occurrences.is_empty());
}

/// A crash in a drag's step leaves every part where the drag had it.
#[test]
fn a_drag_that_crashes_moves_nothing() {
    let (f, asm, mut ev) = stack_with("the dragged stack");
    let mut prepared = (*ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None).prepared).clone();
    prepared.faulty = true;
    let at = Placement { translation: [0.3, 0.1, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] };
    let start: std::collections::HashMap<_, _> = prepared.instances.iter().map(|(id, p)| (*id, if *id == InstanceId(3) { at } else { *p })).collect();
    let opts = SolveOptions { start: Some(start.clone()), drags: vec![(InstanceId(3), DVec3::ZERO, DVec3::splat(0.5))], ..Default::default() };
    let (solved, _) = prepared.solve_drag(&opts, &[DVec3::ZERO], true);
    assert!(solved.crashed);
    assert!(solved.placements.iter().all(|(id, p)| start[id] == *p));
}

/// A crash in a subassembly's own mates is the subassembly's error in the assembly above; what is beside it solves.
#[test]
fn a_crash_inside_a_subassembly_stays_there() {
    use eval::crash::{Stage, crash_on_purpose};
    for (stage, bad) in [(Stage::Prepare, "crashes in a sub's prepare"), (Stage::Solve, "crashes in a sub's solve")] {
        let (mut f, asm, mut ev) = stack_with(bad);
        crash_on_purpose(stage, bad);
        let sub = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(asm.clone())));
        let mut top = Assembly { instances: asm.instances.clone(), mates: vec![asm.mates[0].clone()], ..Default::default() };
        top.instances.push(Instance::new(InstanceId(9), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub, config: ConfigValues::default() }, Placement::default()));
        let res = ev.evaluate(&f.doc, &top, &SolveOptions::default(), None);
        assert!(res.mates[0].ok && (origin_of(&res, 2) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-9, "{bad}");
        assert_eq!(res.nodes[4].error.as_deref(), Some("Subassembly contains mate error"), "{bad}");
        assert_eq!(res.occurrences.len(), 8, "{bad}");
    }
}

#[test]
fn sub_assembly_and_nested_mate() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Sub-assembly: two blocks stacked.
    let sub = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid))],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    // Top: a fixed block and the sub-assembly fastened onto it by its upper block's top face.
    let top_asm = Assembly {
        instances: vec![
            part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            Instance {
                id: InstanceId(5),
                name: "Sub <1>".into(),
                source: InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() },
                placement: Placement { translation: [0.2, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] },
                fixed: false,
                hidden: false,
                suppressed: false,
                lock: SubassemblyLock::Flexible,
                nested: Vec::new(),
                nested_deep: Vec::new(),
                best_tessellation: false,
                reference_designator: None,
                unsuppressed_if: None,
        contents: Default::default(),
            },
        ],
        mates: vec![mate(
            20,
            MateType::Fastened,
            conn(1, top, Inference::Centroid),
            MateConnectorRef::on(InstanceId(5), vec![InstanceId(1)], Reference::Implicit { on: Box::new(bottom), inference: Inference::Centroid }),
        )],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &top_asm, &SolveOptions::default(), None);
    assert_eq!(res.occurrences.len(), 3);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert_eq!(res.nodes[1].children.len(), 2);
    assert_eq!(res.nodes[1].children[1].path, vec![InstanceId(5), InstanceId(2)]);
    // Sub's lower block sits on the base (z = 10 mm), its upper block at z = 20 mm.
    let lower = res.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(1)]).unwrap();
    let upper = res.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(2)]).unwrap();
    assert!((lower.transform.transform_point3(DVec3::ZERO) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6);
    assert!((upper.transform.transform_point3(DVec3::ZERO) - DVec3::new(0.0, 0.0, 0.02)).length() < 1e-6);
    assert_eq!(bom(&res)[0].quantity, 3);
}

/// A part fixed in a subassembly keeps its place in it when the subassembly is grouped, whichever member is picked first
/// (the offset between the members was left out, and added up with every edit), two levels deep too; a place stored
/// beside the subassembly's own, as such edits left behind, stays as stored.
#[test]
fn a_grouped_subassemblys_fixed_parts_stay_in_it() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let studio = f.studios[0];
    let part = |id: u64, at: DVec3, fixed: bool| part_instance(id, &format!("Block <{id}>"), studio, body.clone(), at, fixed);
    let holding = |id: u64, tab: TabId, at: DVec3, turn: f64, fixed: bool| {
        let q = DQuat::from_rotation_z(turn);
        let mut i = Instance::new(InstanceId(id), format!("Sub <{id}>"), InstanceSource::Assembly { assembly: tab, config: ConfigValues::default() }, Placement { translation: at.into(), rotation: [q.x, q.y, q.z, q.w] });
        i.fixed = fixed;
        i
    };
    let (p1, p2) = (DVec3::new(0.01, 0.002, 0.0), DVec3::new(0.07, 0.0, 0.003));
    let sub = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(Assembly { instances: vec![part(1, p1, true), part(2, p2, false)], ..Default::default() })));
    let inner = DVec3::new(0.0, 0.05, 0.004);
    let middle = f.doc.add_tab("Middle", TabContent::Assembly(Box::new(Assembly { instances: vec![holding(7, sub, inner, 0.0, true)], ..Default::default() })));
    let at = DVec3::new(-0.1, 0.01, 0.005);
    let stored = Placement { translation: [0.033, -0.02, 0.001], rotation: [0.0, 0.0, 0.0, 1.0] };
    for (deep, first) in [(false, 5), (false, 3), (true, 5), (true, 3)] {
        let mut asm = Assembly {
            instances: vec![part(3, DVec3::new(-0.12, 0.03, 0.005), false), holding(5, if deep { middle } else { sub }, at, 0.4, false)],
            groups: vec![Group { id: MateId(30), name: "Group 1".into(), instances: vec![InstanceId(first), InstanceId(8 - first)], suppressed: false, patterns: Vec::new(), hidden: false, offsets_left_out: false }],
            ..Default::default()
        };
        let path = |p: u64| if deep { vec![InstanceId(5), InstanceId(7), InstanceId(p)] } else { vec![InstanceId(5), InstanceId(p)] };
        let lift = if deep { inner } else { DVec3::ZERO };
        for (beside, fixed_at) in [(false, p1 + lift), (true, DVec3::from(stored.translation) + lift)] {
            if beside {
                match deep {
                    true => asm.instances[1].nested_deep = vec![(vec![InstanceId(7), InstanceId(1)], stored)],
                    false => asm.instances[1].nested = vec![(InstanceId(1), stored)],
                }
            }
            let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
            for (p, own) in [(1, fixed_at), (2, p2 + lift)] {
                let q = DVec3::from(res.solved.nested[&path(p)].translation);
                assert!((q - own).length() < 1e-12, "part {p}, deep {deep}, first {first}, stored beside {beside}: {q:?} is not {own:?}");
                let shown = res.occurrences.iter().find(|o| o.path == path(p)).unwrap().transform.transform_point3(DVec3::ZERO);
                let want = at + DQuat::from_rotation_z(0.4) * own;
                assert!((shown - want).length() < 1e-12, "part {p} shown, deep {deep}, first {first}, stored beside {beside}: {shown:?} is not {want:?}");
            }
            assert!((origin_of(&res, 5) - at).length() < 1e-12, "the subassembly, deep {deep}, first {first}");
        }
        // Saved by a version that left the offset out: the part stands where that version showed it.
        let mut old = serde_json::to_value(&asm.groups[0]).unwrap();
        old.as_object_mut().unwrap().remove("offsets_left_out");
        asm.groups[0] = serde_json::from_value(old).unwrap();
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        let own = DVec3::from(stored.translation) + lift;
        let want = if first == 5 { at + DQuat::from_rotation_z(0.4) * own } else { DVec3::new(-0.12, 0.03, 0.005) + own };
        let shown = res.occurrences.iter().find(|o| o.path == path(1)).unwrap().transform.transform_point3(DVec3::ZERO);
        assert!((shown - want).length() < 1e-12, "saved before, deep {deep}, first {first}: {shown:?} is not {want:?}");
    }
}

#[test]
fn group_moves_rigidly_and_gear_relation() {
    let f = doc_with(vec![block_studio(), plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Block 2 and 3 grouped; mating 2 onto 1 carries 3 along.
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), DVec3::new(0.1, 0.05, 0.0), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        groups: vec![Group { id: MateId(30), name: "Group 1".into(), instances: vec![InstanceId(2), InstanceId(3)], suppressed: false, patterns: Vec::new(), hidden: false, offsets_left_out: false }],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    let o2 = origin_of(&res, 2);
    let o3 = origin_of(&res, 3);
    assert!((o2 - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6, "{o2:?}");
    assert!((o3 - o2 - DVec3::new(0.0, 0.05, 0.0)).length() < 1e-6, "group offset kept: {o3:?}");

    // Gear: two pins revolute in the fixed plate's hole (same axis), 2:1.
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[2]);
    let hole = cylinder_face(&rp);
    let pf = cylinder_face(&rq);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[1], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[2], pin.clone(), DVec3::ZERO, false),
            part_instance(3, "Pin <2>", f.studios[2], pin, DVec3::ZERO, false),
        ],
        mates: vec![
            mate(10, MateType::Revolute, conn(1, hole.clone(), Inference::MidAxis), conn(2, pf.clone(), Inference::MidAxis)),
            mate(11, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(3, pf, Inference::MidAxis)),
        ],
        relations: vec![Relation { id: MateId(40), name: "Gear 1".into(), relation_type: RelationType::Gear, mates: [MateId(10), MateId(11)], ratio: ExprValue::new("2"), reverse: false, suppressed: false, base: None, mate_paths: Default::default() }],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok));
    assert!(res.relations[0].ok);
    let a0 = res.solved.mate_values[&MateId(10)][0];
    let b0 = res.solved.mate_values[&MateId(11)][0];
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let s = res.prepared.solve(&SolveOptions { drive: Some((MateId(10), a0 + 0.3)), start: Some(start), ..Default::default() });
    let a1 = s.mate_values[&MateId(10)][0];
    let b1 = s.mate_values[&MateId(11)][0];
    assert!((a1 - a0 - 0.3).abs() < 1e-4, "driver moved {a0} -> {a1}");
    assert!(((b1 - b0) + 2.0 * (a1 - a0)).abs() < 1e-3, "gear 2:1 opposite: da={} db={}", a1 - a0, b1 - b0);
}

#[test]
fn demo_assembly_is_mated() {
    let doc = crate::demo::demo_document();
    let asm = doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Assembly(a) => Some(a.clone()),
        _ => None,
    });
    let asm = asm.expect("demo assembly");
    assert_eq!(asm.instances.len(), 3);
    let mut ev = AssemblyEvaluator::new();
    let res = ev.evaluate(&doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    assert_eq!(res.nodes[2].dof, Some(1));
    assert_eq!(bom(&res).len(), 2);
    // The pin's Part Studio is configured (Change configuration… is offered):
    // the default is 40 mm long, "Long" 60 mm, and the mate keeps resolving.
    let pin_len = |res: &eval::AssemblyResult| {
        let (lo, hi) = res.occurrences.iter().find(|o| o.instance_name == "Pin <1>").unwrap().world_bounds().unwrap();
        (hi - lo).max_element()
    };
    assert!((pin_len(&res) - 0.04).abs() < 1e-6);
    let pin_studio = asm.instances[2].source.studio().unwrap();
    let TabContent::PartStudio(ps) = &doc.tab(pin_studio).unwrap().content else { panic!() };
    assert_eq!(ps.configuration.inputs.len(), 1);
    let mut asm2 = asm.clone();
    let mut long = ConfigValues::default();
    long.0.insert("Length".into(), "Long".into());
    assert!(asm2.set_instance_config(InstanceId(3), long));
    let res2 = ev.evaluate(&doc, &asm2, &SolveOptions::default(), None);
    assert!(res2.mates.iter().all(|m| m.ok), "{:?}", res2.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    assert!((pin_len(&res2) - 0.06).abs() < 1e-6, "{}", pin_len(&res2));
    // The second plate sits on top of the first (12 mm plates), turned about Z only.
    let p = res.solved.placement(InstanceId(2)).unwrap();
    assert!((p.translation[2] - 0.012).abs() < 1e-6, "{p:?}");
    let q = DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3]);
    assert!((q * DVec3::Z).z > 0.999, "plate 2 stays horizontal");
}

// ------------------------------------------------------------ new behaviors

fn quat_of(p: &Placement) -> DQuat {
    DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3])
}

#[test]
fn origin_mate_and_assembly_connectors() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Assembly connector on the origin moved by (10, 0, 5) mm, and one on block 1's top face.
    let mut on_origin = AsmMateConnector::new(MateId(50), "Mate connector 1".into(), MateConnectorRef::origin());
    on_origin.translation = [Some(ExprValue::new("10 mm")), None, Some(ExprValue::new("5 mm"))];
    let on_block = AsmMateConnector::new(MateId(51), "Mate connector 2".into(), conn(1, top, Inference::Centroid));
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.3, 0.2, 0.1), false),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(-0.2, 0.0, 0.0), false),
        ],
        mates: vec![
            // Block 1's bottom-face centroid fastened face-to-face onto the moved origin connector.
            mate(10, MateType::Fastened, MateConnectorRef::assembly_connector(MateId(50), InstanceId::ORIGIN), conn(1, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Fastened, MateConnectorRef::assembly_connector(MateId(51), InstanceId(1)), conn(2, bottom, Inference::Centroid)),
        ],
        connectors: vec![on_origin, on_block],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    // Bottom centroid (20, 10, 0) mm lands on (10, 0, 5) mm.
    let o1 = origin_of(&res, 1);
    assert!((o1 - DVec3::new(-0.01, -0.01, 0.005)).length() < 1e-6, "block 1 {o1:?}");
    assert!((quat_of(&res.solved.placement(InstanceId(1)).unwrap()) * DVec3::Z).z > 0.999999, "stands upright");
    // Block 2 stacks on block 1 through the connector on block 1's top face.
    let o2 = origin_of(&res, 2);
    assert!((o2 - (o1 + DVec3::new(0.0, 0.0, 0.01))).length() < 1e-6, "block 2 {o2:?}");
    assert_eq!(res.solved.dof, 0);
    assert_eq!(res.nodes[0].dof, Some(0), "mated to the origin: fully constrained");
    // Connector world frames are reported.
    let f50 = res.connector_frame(MateId(50)).unwrap();
    assert!((f50.origin - DVec3::new(0.01, 0.0, 0.005)).length() < 1e-9);
    let f51 = res.connector_frame(MateId(51)).unwrap();
    assert!((f51.origin - (o1 + DVec3::new(0.02, 0.01, 0.01))).length() < 1e-6, "{:?}", f51.origin);
    // Deleting the connector deletes the mate that uses it.
    let mut a2 = asm.clone();
    a2.remove_mate(MateId(51));
    assert_eq!(a2.mates.len(), 1);
    // Deleting block 1 removes its connector and both mates.
    let mut a3 = asm.clone();
    a3.remove_instance(InstanceId(1));
    assert!(a3.connectors.iter().all(|c| c.id != MateId(51)));
    assert!(a3.mates.is_empty());
}

#[test]
fn tangent_mates_keep_contact() {
    let f = doc_with(vec![block_studio(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (block, rb) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rp) = body_of(&mut ev, &f.doc, f.studios[1]);
    let top = face_with(&rb, "CapEnd");
    let bottom = face_with(&rb, "CapStart");
    let cyl = cylinder_face(&rp);
    let ent = |i: u64, r: Reference| MateConnectorRef::on(InstanceId(i), vec![], r);
    // Pin lying roughly on its side above the block.
    let lying = Placement { translation: [0.02, 0.0, 0.03], rotation: { let q = DQuat::from_rotation_x(1.3); [q.x, q.y, q.z, q.w] } };
    let mut pin_inst = part_instance(2, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, false);
    pin_inst.placement = lying;
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true), pin_inst],
        mates: vec![mate(10, MateType::Tangent, ent(1, top.clone()), ent(2, cyl.clone()))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let p = res.solved.placement(InstanceId(2)).unwrap();
    let axis = quat_of(&p) * DVec3::Z;
    assert!(axis.z.abs() < 1e-6, "cylinder axis parallel to the plane: {axis:?}");
    // Axis distance to the top face (z = 10 mm) equals the 5 mm radius.
    let axis_pt = DVec3::from(p.translation);
    assert!((axis_pt.z - 0.015).abs() < 1e-6, "rests on the face: {axis_pt:?}");
    assert_eq!(res.nodes[1].dof, Some(4), "plane-cylinder tangency removes 2 DOF");

    // Plane-plane: coplanar, opposed normals (3 DOF removed).
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], block.clone(), DVec3::new(0.01, 0.02, 0.03), false)],
        mates: vec![mate(10, MateType::Tangent, ent(1, top.clone()), ent(2, bottom.clone()))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let o = origin_of(&res, 2);
    assert!((o.z - 0.01).abs() < 1e-6, "{o:?}");
    assert_eq!(res.nodes[1].dof, Some(3));

    // Cylinder-cylinder: two parallel pins touching externally (axis distance 10 mm).
    let asm = Assembly {
        instances: vec![part_instance(1, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, true), part_instance(2, "Pin <2>", f.studios[1], pin.clone(), DVec3::new(0.03, 0.01, 0.0), false)],
        mates: vec![mate(10, MateType::Tangent, ent(1, cyl.clone()), ent(2, cyl.clone()))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let o = origin_of(&res, 2);
    assert!((o.truncate().length() - 0.01).abs() < 1e-6, "axis distance r1 + r2: {o:?}");
    // Mate connectors are rejected for tangent mates.
    let asm2 = Assembly { mates: vec![mate(10, MateType::Tangent, conn(1, cyl.clone(), Inference::MidAxis), MateConnectorRef::origin())], ..asm.clone() };
    let res = ev.evaluate(&f.doc, &asm2, &SolveOptions::default(), None);
    assert!(!res.mates[0].ok);
}

#[test]
fn width_mate_centers_tab() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Walls: block 1 (z 0..10 mm) and block 2 (z 30..40 mm), both fixed; the gap is z 10..30.
    let walls = vec![
        part_instance(1, "Wall <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
        part_instance(2, "Wall <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.03), true),
        part_instance(3, "Tab <1>", f.studios[0], body.clone(), DVec3::new(0.05, 0.0, 0.002), false),
    ];
    // Two tab connectors (tab's bottom and top faces): its mid-plane centers at z = 20 mm.
    let mut m = mate(10, MateType::Width, conn(3, bottom.clone(), Inference::Centroid), conn(1, top.clone(), Inference::Centroid));
    m.extra = vec![conn(2, bottom.clone(), Inference::Centroid), conn(3, top.clone(), Inference::Centroid)];
    let asm = Assembly { instances: walls.clone(), mates: vec![m.clone()], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let o = origin_of(&res, 3);
    assert!((o.z - 0.015).abs() < 1e-6, "tab centered: {o:?}");
    let p = res.solved.placement(InstanceId(3)).unwrap();
    assert!((quat_of(&p) * DVec3::Z).z.abs() > 1.0 - 1e-6, "tab stays parallel to the walls");
    // Tab may slide in the center plane and spin about its normal: 3 DOF left.
    assert_eq!(res.nodes[2].dof, Some(3));
    // Single tab connector (its top face) sits on the center plane.
    let mut m1 = m.clone();
    m1.a = conn(3, top.clone(), Inference::Centroid);
    m1.extra.truncate(1);
    let asm = Assembly { instances: walls, mates: vec![m1], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert!((origin_of(&res, 3).z - 0.01).abs() < 1e-6, "{:?}", origin_of(&res, 3));
}

#[test]
fn relation_measured_from_stored_reference() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let hole = cylinder_face(&rp);
    let pf = cylinder_face(&rq);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, false),
            part_instance(3, "Pin <2>", f.studios[1], pin, DVec3::ZERO, false),
        ],
        mates: vec![
            mate(10, MateType::Revolute, conn(1, hole.clone(), Inference::MidAxis), conn(2, pf.clone(), Inference::MidAxis)),
            mate(11, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(3, pf, Inference::MidAxis)),
        ],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    // Store the reference when the relation is created.
    let base = res.relation_base(&asm, RelationType::Gear, [MateId(10), MateId(11)]).expect("base");
    assert!((base[0] - res.solved.mate_values[&MateId(10)][0]).abs() < 1e-12);
    for (id, p) in &res.solved.placements {
        asm.instance_mut(*id).unwrap().placement = *p;
    }
    asm.relations.push(Relation { id: MateId(40), name: "Gear 1".into(), relation_type: RelationType::Gear, mates: [MateId(10), MateId(11)], ratio: ExprValue::new("2"), reverse: false, suppressed: false, base: Some(base), mate_paths: Default::default() });
    // Turn pin 1 by 0.2 rad in the stored placements (as an outside edit would):
    // the relation is enforced against the stored reference, not the new start.
    let p2 = asm.instance(InstanceId(2)).unwrap().placement;
    let q = DQuat::from_rotation_z(0.2) * quat_of(&p2);
    asm.instance_mut(InstanceId(2)).unwrap().placement.rotation = [q.x, q.y, q.z, q.w];
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.relations[0].ok, "{:?}", res.relations[0].message);
    let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    let da = wrap(res.solved.mate_values[&MateId(10)][0] - base[0]);
    let db = wrap(res.solved.mate_values[&MateId(11)][0] - base[1]);
    assert!(da.abs() > 0.01, "the start offset is kept: {da}");
    assert!(wrap(db + 2.0 * da).abs() < 1e-4, "absolute coupling: da={da} db={db}");
    // Incompatible mate types are reported.
    asm.relations[0].relation_type = RelationType::Linear;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(!res.relations[0].ok);
    assert!(res.relations[0].message.as_deref().unwrap_or("").contains("translational"));
    // Live E8: a second gear with another ratio on the same pair: no error.
    asm.relations[0].relation_type = RelationType::Gear;
    let mut g2 = asm.relations[0].clone();
    (g2.id, g2.name, g2.ratio) = (MateId(41), "Gear 2".into(), ExprValue::new("1"));
    asm.relations.push(g2);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.relations.iter().all(|r| r.ok && r.message.is_none()), "{:?}", res.relations);
    // Live E4: a suppressed mated instance makes the mate and its relations inactive.
    asm.instance_mut(InstanceId(3)).unwrap().suppressed = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m11 = res.mates.iter().find(|m| m.id == MateId(11)).unwrap();
    assert!(m11.inactive && m11.message.as_deref() == Some("One or more instances is suppressed"), "{m11:?}");
    assert!(res.relations.iter().all(|r| r.inactive && r.message.as_deref() == Some("One or more mates is inactive or suppressed")), "{:?}", res.relations);
    // Live E5: a suppressed mate: the relations are inactive, the mate has no reason.
    asm.instance_mut(InstanceId(3)).unwrap().suppressed = false;
    asm.mates[1].suppressed = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().find(|m| m.id == MateId(11)).unwrap().message.is_none());
    assert!(res.relations.iter().all(|r| r.inactive), "{:?}", res.relations);
    // Live E3: both instances fixed.
    asm.mates[1].suppressed = false;
    asm.instance_mut(InstanceId(3)).unwrap().fixed = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m11 = res.mates.iter().find(|m| m.id == MateId(11)).unwrap();
    assert!(!m11.ok && m11.message.as_deref() == Some("Mate is between fixed instances."), "{m11:?}");
    // Live E11: minimum limit 30 deg above the maximum 10 deg.
    asm.instance_mut(InstanceId(3)).unwrap().fixed = false;
    asm.mates[1].limits = vec![("rz".into(), Limits { min: Some(ExprValue::new("30 deg")), max: Some(ExprValue::new("10 deg")) })];
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m11 = res.mates.iter().find(|m| m.id == MateId(11)).unwrap();
    assert_eq!(m11.message.as_deref(), Some("Minimum mate limit should be smaller than maximum limit."));
    // Live errors-1123 mates: a Ball's cone angle of −10°.
    asm.mates[1].mate_type = MateType::Ball;
    asm.mates[1].limits = vec![("cone".into(), Limits { min: None, max: Some(ExprValue::new("-10 deg")) })];
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m11 = res.mates.iter().find(|m| m.id == MateId(11)).unwrap();
    assert_eq!((m11.ok, m11.message.as_deref()), (false, Some("Error regenerating.")));
}

fn x_axis_connector(id: u64) -> AsmMateConnector {
    // Assembly origin connector turned so its Z axis points along +X.
    let mut c = AsmMateConnector::new(MateId(id), format!("Mate connector {id}"), MateConnectorRef::origin());
    c.rotation_axis = 1;
    c.rotation = Some(ExprValue::new("90 deg"));
    c
}

/// qa5 A9 (live "qa5 assembly" 6): a linear pattern whose direction is a
/// part edge copies along that edge, not along the face normal.
/// qa5 A4 (live "qa5 assembly" 3): a Slider's Flip primary axis turns the
/// moving block over, like Fastened's.
#[test]
fn slider_flip_primary_turns_the_part_over() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false),
        ],
        mates: vec![mate(10, MateType::Slider, conn(2, bottom, Inference::Centroid), conn(1, top.clone(), Inference::Centroid))],
        ..Default::default()
    };
    let up = |asm: &Assembly, ev: &mut AssemblyEvaluator| {
        let res = ev.evaluate(&f.doc, asm, &SolveOptions::default(), None);
        assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
        let p = res.solved.placement(InstanceId(2)).unwrap();
        DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3]) * DVec3::Z
    };
    assert!(up(&asm, &mut ev).z > 0.999, "upright before the flip");
    asm.mates[0].flip_primary = true;
    let z = up(&asm, &mut ev);
    assert!(z.z < -0.999, "turned over after the flip: {z:?}");
    // qa5 A4: top face onto top face (the Z axes agree, the block sits in
    // the base); the flip turns it over, onto the base.
    asm.mates[0] = mate(10, MateType::Slider, conn(2, top.clone(), Inference::Centroid), conn(1, top, Inference::Centroid));
    asm.mates[0].flip_primary = true;
    assert!(up(&asm, &mut ev).z > 0.999, "Z axes agree: upright, in the base");
    asm.mates[0].flip_primary = false;
    let z = up(&asm, &mut ev);
    assert!(z.z < -0.999, "turned over onto the base after the flip: {z:?}");
    // The new mate's preview holds its free value at zero: the connectors
    // meet, so the turned-over block sits on the base (not below it).
    let opts = SolveOptions { hold_values: eval::new_mate_holds(&asm.mates[0], &UnitPrefs::default()), ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &opts, None);
    let (fa, fb) = (res.mates[0].frame_a.unwrap(), res.mates[0].frame_b.unwrap());
    assert!((fa.origin - fb.origin).length() < 1e-6, "connectors meet: {:?} {:?}", fa.origin, fb.origin);
}

#[test]
fn linear_pattern_along_an_edge() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // A straight edge of the 40 x 20 block running along X.
    let b = &r.context.bodies[0];
    let edge = b
        .edges
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
            noshape_kernel::Curve::Line { direction, .. } if direction.x.abs() > 0.99 => Some(Reference::Edge((**n).clone())),
            _ => None,
        })
        .unwrap();
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let direction = conn(1, edge, Inference::Midpoint).linear_direction();
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction, distance: ExprValue::new("25 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    // Plain solve, then while the seed's mate is being edited (qa5 P2-A4:
    // only that mate is solved, but the copies still follow their seed).
    for opts in [SolveOptions::default(), SolveOptions { only_mate: Some(MateId(10)), ..Default::default() }] {
        let res = ev.evaluate(&f.doc, &asm, &opts, None);
        assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
        let seed = origin_of(&res, 2);
        for (k, id) in created.iter().enumerate() {
            let d = DVec3::from(res.solved.placement(*id).unwrap().translation) - seed;
            assert!((d.x.abs() - 0.025 * (k + 1) as f64).abs() < 1e-6 && d.y.abs() < 1e-6 && d.z.abs() < 1e-6, "copy {k} along the edge (X), only_mate {:?}: {d:?}", opts.only_mate);
        }
    }
}

/// Live 2204: a linear pattern's second and third directions, each with its own Equal spacing and Centered.
#[test]
fn a_linear_pattern_fills_three_directions() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // The origin connector turned −90° about X: its Z along +Y.
    let mut y = AsmMateConnector::new(MateId(61), "Mate connector 61".into(), MateConnectorRef::origin());
    y.rotation_axis = 0;
    y.rotation = Some(ExprValue::new("-90 deg"));
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        connectors: vec![x_axis_connector(60), y],
        ..Default::default()
    };
    let dir = |id: u64| MateConnectorRef::assembly_connector(MateId(id), InstanceId::ORIGIN);
    let further = |d: MateConnectorRef, distance: &str, count: u32, equal_spacing: bool, centered: bool| LinearDirection { direction: d, distance: ExprValue::new(distance), count, opposite: false, equal_spacing, centered };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear {
            direction: dir(60),
            distance: ExprValue::new("25 mm"),
            count: 2,
            opposite: false,
            equal_spacing: false,
            // Second: 40 mm spread over 3 copies (20 mm apart), both ways from the seed.
            second: Some(further(dir(61), "40 mm", 3, true, true)),
            centered: false,
            // Third: along the first direction's own Z (the X connector's axis turned, here its own axis again).
            third: Some(Box::new(further(dir(60), "10 mm", 2, false, false))),
        },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    // 2 × (1 + 2·2) × 2 places, less the seed.
    assert_eq!(created.len(), 2 * 5 * 2 - 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    let seed = origin_of(&res, 2);
    let mut offsets: Vec<(i64, i64)> = created.iter().map(|id| {
        let d = DVec3::from(res.solved.placement(*id).unwrap().translation) - seed;
        ((d.length() * 1000.0).round() as i64, (d.dot(DVec3::Y) * 1000.0).round() as i64)
    }).collect();
    offsets.sort();
    // The second direction's copies at ±20 and ±40 mm.
    for want in [-40, -20, 20, 40] {
        assert!(offsets.iter().any(|(_, y)| *y == want), "a copy {want} mm along the second direction: {offsets:?}");
    }
    let indices: std::collections::HashSet<u64> = asm.patterns[0].generated.iter().map(|g| g.index).collect();
    assert_eq!(indices.len(), created.len(), "every copy's index is its own");
}

/// Live 2209: a pattern's Instance count configured to 5 in Long makes five instances there (no mates for the extra
/// ones), its suppression configured too; Default keeps two.
#[test]
fn a_configured_pattern_count_makes_its_copies_in_that_configuration() {
    use super::config::{param, ConfigTarget};
    use crate::configuration::ConfigValues;
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        connectors: vec![x_axis_connector(60)],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), distance: ExprValue::new("25 mm"), count: 2, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    asm.sync_pattern(MateId(70));
    asm.configuration.inputs.push(super::config::new_list_input("in1".into(), 1));
    asm.add_config_row("in1", "Long", "long".into());
    assert!(asm.configure_param("in1", ConfigTarget::Pattern(MateId(70)), param::COUNT));
    assert!(asm.configure_param("in1", ConfigTarget::Pattern(MateId(70)), param::UNSUPPRESSED));
    assert!(!asm.configure_param("in1", ConfigTarget::Pattern(MateId(70)), param::ANGLE), "a linear pattern has no Angle");
    asm.set_config_cell(0, "long", ParamValue::Expr(ExprValue::new("5")));
    let mut long = ConfigValues::default();
    long.0.insert("in1".into(), "long".into());
    let copies = |a: &Assembly| a.pattern(MateId(70)).unwrap().generated.len();
    assert_eq!(copies(&asm.configured(&ConfigValues::default())), 1);
    let l = asm.configured(&long);
    assert_eq!(copies(&l), 4, "five with the seed in Long");
    assert_eq!(l.mates.len(), 1, "no mates for the extra copies");
    assert_eq!(copies(&asm), 1, "the stored assembly keeps Default's");
    let res = ev.evaluate(&f.doc, &l, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    assert_eq!(res.occurrences.len(), 6);
    // Suppressed in Long.
    asm.set_config_cell(1, "long", ParamValue::Bool(false));
    assert!(asm.configured(&long).pattern(MateId(70)).unwrap().suppressed);
    assert!(!asm.configured(&ConfigValues::default()).pattern(MateId(70)).unwrap().suppressed);
    // Editing the pattern in Long (count 7, distance 30 mm): the count goes to Long's row, the distance (not
    // configured) to the pattern; Default keeps its 2.
    let mut edited = asm.configured(&long).pattern(MateId(70)).unwrap().clone();
    if let PatternKind::Linear { count, distance, .. } = &mut edited.kind {
        *count = 7;
        *distance = ExprValue::new("30 mm");
    }
    asm.store_pattern_edit(&mut edited, &long);
    let i = asm.patterns.iter().position(|p| p.id == MateId(70)).unwrap();
    asm.patterns[i].kind = edited.kind;
    let count_of = |a: &Assembly| match &a.pattern(MateId(70)).unwrap().kind {
        PatternKind::Linear { count, distance, .. } => (*count, distance.text.clone()),
        _ => unreachable!(),
    };
    assert_eq!(count_of(&asm), (2, "30 mm".to_string()), "the pattern keeps its own count");
    assert_eq!(count_of(&asm.configured(&long)), (7, "30 mm".to_string()));
}

/// A typed count's copies go and come with its value: the same instance at its place in the list, its mate waiting for it.
#[test]
fn copies_a_smaller_typed_count_hides_come_back_with_their_mates() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    let part = |id, name, at| part_instance(id, name, f.studios[0], body.clone(), at, false);
    let mut asm = Assembly { instances: vec![part(1, "Seed <1>", DVec3::ZERO)], connectors: vec![x_axis_connector(60)], ..Default::default() };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), distance: ExprValue::new("25 mm"), count: 4, opposite: false, equal_spacing: false, centered: false, second: None, third: None },
        seeds: vec![InstanceId(1)],
        generated: vec![],
        suppressed: false,
        typed: TypedCounts::of(["#n", "", ""]),
    });
    asm.sync_pattern(MateId(70));
    let fourth = asm.pattern(MateId(70)).unwrap().generated.last().unwrap().instance;
    asm.instances.push(part(90, "Lid <1>", DVec3::new(0.0, 0.1, 0.0)));
    asm.mates.push(mate(91, MateType::Fastened, conn(fourth.0, top, Inference::Centroid), conn(90, bottom, Inference::Centroid)));
    let before = asm.clone();
    let follow = |asm: &mut Assembly, n: f64| {
        let counts = asm.counts_to_follow(|text| (text == "#n").then_some(n));
        asm.follow_counts(&counts);
        counts.len()
    };
    assert_eq!(follow(&mut asm, 4.0), 0, "nothing to do at the count it has");
    follow(&mut asm, 2.0);
    assert_eq!((asm.instances.len(), asm.mates.len()), (3, 1), "the seed, one copy and the lid; the mate waits");
    let stored: Assembly = serde_json::from_str(&serde_json::to_string(&asm).unwrap()).unwrap();
    asm = stored;
    for refused in [0.0, 2.5, 2501.0] {
        assert_eq!(follow(&mut asm, refused), 0, "{refused} is no count");
    }
    follow(&mut asm, 4.0);
    assert!(asm == before, "the same copies at their places, with the mate");
    follow(&mut asm, 6.0);
    assert_eq!(asm.instances.len(), 7);
    let names: std::collections::BTreeSet<_> = asm.instances.iter().map(|i| i.id).collect();
    assert_eq!(names.len(), 7, "every instance has its own id");
}

/// Help "Assembly linear pattern" 7 / live qa5 dialog: Centered puts the
/// seed in the middle, `count` instances (with the seed) each way.
#[test]
fn centered_linear_pattern_goes_both_ways() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        connectors: vec![x_axis_connector(60)],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), distance: ExprValue::new("25 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: true, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    assert_eq!(created.len(), 4, "two each way");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    let seed = origin_of(&res, 2);
    let xs: Vec<f64> = created.iter().map(|id| (DVec3::from(res.solved.placement(*id).unwrap().translation) - seed).x).collect();
    // Numbered as live: along it, then back from the far end (asm-linear-pattern-centered-ok).
    for (x, want) in xs.iter().zip([0.025, 0.05, -0.05, -0.025]) {
        assert!((x - want).abs() < 1e-6, "{xs:?}");
    }
}

#[test]
fn linear_and_circular_instance_patterns() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        connectors: vec![x_axis_connector(60)],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), distance: ExprValue::new("50 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    assert_eq!(created.len(), 2);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    let seed = origin_of(&res, 2);
    assert!((seed - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6);
    for (k, id) in created.iter().enumerate() {
        let o = DVec3::from(res.solved.placement(*id).unwrap().translation);
        assert!((o - seed - DVec3::new(0.05 * (k + 1) as f64, 0.0, 0.0)).length() < 1e-6, "copy {k}: {o:?}");
        assert_eq!(res.solved.instance_dof[id], 0, "copies follow the seed");
    }
    assert_eq!(bom(&res)[0].quantity, 4);
    // Fewer instances: one copy removed.
    if let PatternKind::Linear { count, .. } = &mut asm.patterns[0].kind {
        *count = 2;
    }
    asm.sync_pattern(MateId(70));
    assert_eq!(asm.instances.len(), 3);
    assert_eq!(asm.patterns[0].generated.len(), 1);
    // Suppressing the pattern deactivates its copies.
    asm.patterns[0].suppressed = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.occurrences.len(), 2);
    asm.patterns[0].suppressed = false;

    // Circular: 4 copies of a free block about the origin Z axis, equally spaced over 360°.
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), false)],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(71),
        name: "Circular pattern 1".into(),
        kind: PatternKind::Circular { axis: MateConnectorRef::origin(), angle: ExprValue::new("360 deg"), count: 4, opposite: false, equal_spacing: true, centered: false },
        seeds: vec![InstanceId(1)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(71));
    assert_eq!(created.len(), 3);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let p = res.solved.placement(created[0]).unwrap();
    assert!((DVec3::from(p.translation) - DVec3::new(0.0, 0.1, 0.0)).length() < 1e-6, "{p:?}");
    assert!(((quat_of(&p) * DVec3::X) - DVec3::Y).length() < 1e-6);
    let p = res.solved.placement(created[1]).unwrap();
    assert!((DVec3::from(p.translation) - DVec3::new(-0.1, 0.0, 0.0)).length() < 1e-6, "{p:?}");
    // Dragging the seed carries the copies around.
    let s = res.prepared.solve(&SolveOptions { targets: vec![(InstanceId(1), Placement { translation: [0.2, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] })], ..Default::default() });
    let p = s.placement(created[0]).unwrap();
    assert!((DVec3::from(p.translation) - DVec3::new(0.0, 0.2, 0.0)).length() < 1e-5, "{p:?}");
    // Deleting the pattern deletes the copies.
    asm.remove_mate(MateId(71));
    assert_eq!(asm.instances.len(), 1);
}

#[test]
fn mirror_instances_across_connector_plane() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body, DVec3::new(0.05, 0.0, 0.0), true)],
        connectors: vec![x_axis_connector(60)],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Mirror 1".into(),
        kind: PatternKind::Mirror { plane: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), handed: false, derived: vec![], placement: vec![], mirrored_studios: vec![] },
        seeds: vec![InstanceId(1)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    assert_eq!(created.len(), 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let occ = res.occurrences.iter().find(|o| o.top() == created[0]).unwrap();
    let (lo, hi) = occ.world_bounds().unwrap();
    // Seed spans x 50..90 mm, y 0..20, z 0..10; the mirror image spans x -90..-50.
    assert!((lo - DVec3::new(-0.09, 0.0, 0.0)).length() < 1e-6 && (hi - DVec3::new(-0.05, 0.02, 0.01)).length() < 1e-6, "{lo:?} {hi:?}");
    // A proper rigid motion (no reflection in the stored placement).
    let p = res.solved.placement(created[0]).unwrap();
    assert!((quat_of(&p).length() - 1.0).abs() < 1e-9);
}

/// Live's Mirror strategy (behaviours "skb (10-23 15:30)" (2), (3)): a part's
/// symmetry is detected about its bounding box mid-planes; Transform with
/// Placement type Bounding box XY / Origin XY is the reflection completed by
/// the part's XY plane through its bounds' centre / its origin (a rotation
/// of 180° about Y for a mirror in X): Bounding box XY keeps the Z range,
/// Origin XY flips the copy below Z = 0.
#[test]
fn mirror_placement_types_and_symmetry() {
    use super::MirrorPlacement;
    let block = noshape_kernel::make_box_corners(DVec3::ZERO, DVec3::new(0.05, 0.02, 0.04)).unwrap();
    assert_eq!(super::eval::part_symmetry(&block), [true; 3]);
    let notch = noshape_kernel::make_box_corners(DVec3::ZERO, DVec3::new(0.01, 0.005, 0.01)).unwrap();
    let notched = noshape_kernel::cut(&block, &notch).unwrap().shape;
    assert_eq!(super::eval::part_symmetry(&notched), [false; 3]);
    // Fillets (tori, B-spline blends) don't spoil it: the top edges rounded.
    let rounded = with_feature(block_studio(), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let fr = doc_with(vec![rounded]);
    let mut evr = AssemblyEvaluator::new();
    let (rb, rr) = body_of(&mut evr, &fr.doc, fr.studios[0]);
    assert_eq!(super::eval::part_symmetry(&rr.context.body(&rb).unwrap().shape), [true, true, false]);
    // The demo parts: the plate (off-centre holes, top fillet) has none, the
    // pin every one, the flange X and Y.
    let doc = crate::demo::demo_document();
    for (tab, want) in [("Part Studio 1", [false; 3]), ("Pin", [true; 3]), ("Flange", [true, true, false])] {
        let t = doc.tabs.iter().find(|t| t.name == tab).unwrap();
        let r = AssemblyEvaluator::new().studio(&doc, t.id, &Default::default()).unwrap();
        assert_eq!(super::eval::part_symmetry(&r.context.bodies[0].shape), want, "{tab}");
    }
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    for (pl, z_lo, z_hi) in [(MirrorPlacement::BoxXY, 0.0, 0.01), (MirrorPlacement::OriginXY, -0.01, 0.0)] {
        let mut asm = Assembly {
            instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.05, 0.0, 0.0), true)],
            connectors: vec![x_axis_connector(60)],
            ..Default::default()
        };
        asm.patterns.push(InstancePattern {
            id: MateId(70),
            name: "Mirror 1".into(),
            kind: PatternKind::Mirror { plane: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), handed: false, derived: vec![], placement: vec![(InstanceId(1), pl)], mirrored_studios: vec![] },
            seeds: vec![InstanceId(1)],
            generated: vec![],
            suppressed: false,
            typed: Default::default(),
        });
        let created = asm.sync_pattern(MateId(70));
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        assert_eq!(res.prepared.mirror_symmetric.get(&InstanceId(1)), Some(&true));
        let occ = res.occurrences.iter().find(|o| o.top() == created[0]).unwrap();
        let (lo, hi) = occ.world_bounds().unwrap();
        assert!((lo - DVec3::new(-0.09, 0.0, z_lo)).length() < 1e-6 && (hi - DVec3::new(-0.05, 0.02, z_hi)).length() < 1e-6, "{pl:?}: {lo:?} {hi:?}");
        // 180° about Y.
        let q = quat_of(&res.solved.placement(created[0]).unwrap());
        assert!((q * DVec3::X + DVec3::X).length() < 1e-6 && (q * DVec3::Y - DVec3::Y).length() < 1e-6, "{pl:?}: {q:?}");
    }
}

/// Live's Mirror strategy › Update with Derived (behaviours "skb (10-23
/// 15:30)" (1), (4)): a "<Part Studio>-Mirrored" Part Studio with one
/// "Derived mirror" feature, inside the folder "Mirrored parts and
/// assemblies" at the end of the tab bar; a second Derived mirror of the same
/// source reuses it.
#[test]
fn derived_mirror_makes_one_mirrored_studio() {
    let mut f = doc_with(vec![block_studio()]);
    let src = f.studios[0];
    let name = f.doc.tab(src).unwrap().name.clone();
    let m = f.doc.ensure_mirrored_studio(src).unwrap();
    let tab = f.doc.tab(m).unwrap();
    assert_eq!(tab.name, format!("{name}-Mirrored"));
    let crate::document::TabContent::PartStudio(ps) = &tab.content else { panic!("a Part Studio") };
    assert_eq!(ps.features.len(), 1);
    assert_eq!((ps.features[0].type_id.as_str(), ps.features[0].name.as_str()), ("derivedMirror", "Derived mirror"));
    let folder = f.doc.parent_of(m).unwrap();
    assert_eq!(f.doc.folder(folder).unwrap().name, crate::document::MIRRORED_FOLDER);
    assert_eq!(f.doc.settings.tab_order.iter().rev().take(2).copied().collect::<Vec<_>>(), vec![m, folder]);
    assert_eq!(f.doc.ensure_mirrored_studio(src), Some(m));
    assert_eq!(f.doc.tabs.len(), 2);
}

/// Live (feel/mirror 69, 70): a Derived copy is the "-Mirrored" Part Studio's part, named for it ("Part 2-Mirrored
/// <1>"); back to Transform it is the seed's part with the seed's name again.
#[test]
fn a_derived_mirror_copy_is_named_for_the_mirrored_part() {
    let mut f = doc_with(vec![block_studio()]);
    let src = f.studios[0];
    let m = f.doc.ensure_mirrored_studio(src).unwrap();
    let mut asm = Assembly { instances: vec![part_instance(1, "Block <1>", src, BodyId { feature: crate::reference::FeatureId(1), index: 0 }, DVec3::ZERO, true)], connectors: vec![x_axis_connector(60)], ..Default::default() };
    let mirror = |derived: Vec<InstanceId>| PatternKind::Mirror { plane: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), handed: false, derived, placement: vec![], mirrored_studios: vec![(src, m)] };
    asm.patterns.push(InstancePattern { id: MateId(70), name: "Mirror 1".into(), kind: mirror(vec![InstanceId(1)]), seeds: vec![InstanceId(1)], generated: vec![], suppressed: false, typed: Default::default() });
    let copy = asm.sync_pattern(MateId(70))[0];
    let i = asm.instance(copy).unwrap();
    assert_eq!(i.name, "Block-Mirrored <1>");
    assert!(matches!(&i.source, InstanceSource::Part { studio, .. } if *studio == m));
    asm.patterns[0].kind = mirror(vec![]);
    asm.sync_pattern(MateId(70));
    let i = asm.instance(copy).unwrap();
    assert_eq!(i.name, "Block <2>");
    assert!(matches!(&i.source, InstanceSource::Part { studio, .. } if *studio == src));
}

/// 80 x 40 x 10 mm plate with two 5 mm holes at x = ±20 mm and a 3 mm hole at (0, 10).
fn plate_with_holes() -> PartStudio {
    let mut sk = noshape_sketch::Sketch::new();
    rect(&mut sk, -0.04, -0.02, 0.08, 0.04);
    sk.add_circle(DVec2::new(-0.02, 0.0), 0.005);
    sk.add_circle(DVec2::new(0.02, 0.0), 0.005);
    sk.add_circle(DVec2::new(0.0, 0.01), 0.003);
    extruded_studio(sk, "10 mm", true)
}

/// Live (behaviours "qa5 assembly" 5, qa5 A7): a seed mated on a hole's
/// circular top edge replicates once per other matching hole (through the
/// hole's face), on that hole's top edge; never onto the seed's own hole
/// (its other end) nor twice into one hole.
/// A circular edge's centre connector: a new one (`CenterRim`, "center") points out of the material as live's (1708:
/// top rims +z, bottom rims −z, the plate's hole and the pin alike); one saved before v0.4.45 (`Center`) keeps its
/// circle's own axis and one v0.4.45 saved (`CenterOutward`) its rule, so saved assemblies' mates solve as they did.
#[test]
fn circle_centre_connectors_point_out_and_saved_ones_keep_their_axis() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let units = UnitPrefs::default();
    for studio in &f.studios {
        let (body, r) = body_of(&mut ev, &f.doc, *studio);
        let b = &r.context.bodies[0];
        let rims: Vec<(Reference, DVec3, DVec3)> = b
            .edges
            .iter()
            .enumerate()
            .filter_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
                noshape_kernel::Curve::Circle { center, axis, .. } => Some((Reference::Edge((**n).clone()), center, axis.normalize())),
                _ => None,
            })
            .collect();
        assert_eq!(rims.len(), 2, "two rims");
        let mid = (rims[0].1.z + rims[1].1.z) * 0.5;
        for (edge, centre, axis) in &rims {
            let z = |inference| {
                let c = Reference::Implicit { on: Box::new(edge.clone()), inference };
                super::eval::resolve_connector_in(&r.context, Some(&body), &c, &units).expect("a connector").z()
            };
            let out = if centre.z > mid { DVec3::Z } else { DVec3::NEG_Z };
            assert!((z(Inference::CenterRim) - out).length() < 1e-9, "new: {:?} at z {}", z(Inference::CenterRim), centre.z);
            assert!((z(Inference::CenterOutward) - out).length() < 1e-9, "v0.4.45's: {:?} at z {}", z(Inference::CenterOutward), centre.z);
            // (On an extruded rim the edge's own sense already points out; they part on others, a countersink's.)
            assert!((z(Inference::Center) - out).length() < 1e-9 && axis.z.abs() > 0.999, "saved: {:?}", z(Inference::Center));
        }
    }
    // A document saved before reads its connectors as `Center`, one v0.4.45 saved as `CenterOutward`; a new one
    // writes `CenterRim`.
    assert_eq!(serde_json::from_str::<Inference>("\"Center\"").unwrap(), Inference::Center);
    assert_eq!(serde_json::from_str::<Inference>("\"CenterOutward\"").unwrap(), Inference::CenterOutward);
    assert_eq!(serde_json::to_string(&Inference::CenterRim).unwrap(), "\"CenterRim\"");
}

#[test]
fn replicate_from_a_hole_edge_matches_holes_once() {
    let f = doc_with(vec![plate_with_holes(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    // The top circular edge (the higher of the two) of the 5 mm hole at x = -20 mm.
    let b = &rp.context.bodies[0];
    let circles: Vec<(Reference, DVec3)> = b
        .edges
        .iter()
        .enumerate()
        .filter_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
            noshape_kernel::Curve::Circle { center, radius, .. } if (radius - 0.005).abs() < 1e-9 => Some((Reference::Edge((**n).clone()), center)),
            _ => None,
        })
        .collect();
    assert_eq!(circles.len(), 4, "two holes, two circles each");
    let top = circles.iter().map(|(_, c)| c.z).fold(f64::MIN, f64::max);
    let seed_edge = circles.iter().find(|(_, c)| c.x < 0.0 && (c.z - top).abs() < 1e-9).unwrap().0.clone();
    let other_top = circles.iter().find(|(_, c)| c.x > 0.0 && (c.z - top).abs() < 1e-9).unwrap().0.clone();
    let pf = cylinder_face(&rq);
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.0), false)],
        mates: vec![mate(10, MateType::Cylindrical, conn(1, seed_edge, Inference::Center), conn(2, pf, Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Replicate 1".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let targets = analysis::matched_targets(&res, &asm, &asm.patterns[0], &UnitPrefs::default()).unwrap();
    assert_eq!(targets.len(), 1, "only the other 5 mm hole: {:?}", targets.iter().map(|t| &t.1.reference).collect::<Vec<_>>());
    assert_eq!(targets[0].1.reference, Reference::Implicit { on: Box::new(other_top), inference: Inference::Center }, "on the other hole's top edge");
    let created = asm.sync_matched_pattern(MateId(80), targets);
    let res2 = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let o = DVec3::from(res2.solved.placement(created[0]).unwrap().translation);
    let s = DVec3::from(res2.solved.placement(InstanceId(2)).unwrap().translation);
    assert!((o - s - DVec3::new(0.04, 0.0, 0.0)).length() < 1e-6, "same relative height in the other hole: {o:?} vs seed {s:?}");

    // Live's dialog (help: Replicate 6–7): the edge seed with "Match edges on
    // plane" = the plate's top face finds the other hole's top edge only.
    let plate_top = face_with(&rp, "CapEnd");
    let scoped = |scope: ReplicateScope, entity: Option<Reference>| InstancePattern {
        id: MateId(81),
        name: "Replicate 2".into(),
        kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: Some(scope), scope_refs: vec![ScopeEntity { instance: InstanceId(1), path: vec![], entity }] },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    };
    let a0 = Assembly { patterns: vec![], ..asm.clone() };
    let a0 = { let mut a = a0; a.instances.retain(|i| i.id.0 <= 2); a.mates.retain(|m| m.id == MateId(10)); a };
    let r0 = ev.evaluate(&f.doc, &a0, &SolveOptions::default(), None);
    let t = analysis::matched_targets(&r0, &a0, &scoped(ReplicateScope::EdgesOnPlane, Some(plate_top.clone())), &UnitPrefs::default()).unwrap();
    assert_eq!(t.len(), 1, "edges on plane: {:?}", t.iter().map(|t| &t.1.reference).collect::<Vec<_>>());
    assert_eq!(t[0].1.reference, Reference::Implicit { on: Box::new(circles.iter().find(|(_, c)| c.x > 0.0 && (c.z - top).abs() < 1e-9).unwrap().0.clone()), inference: Inference::Center });
    // "Match edges on face" (live's default for an edge seed, behaviours "qa
    // (2026-10-27, P2 batch 2)" (4)) with the same face finds the same edge.
    let t = analysis::matched_targets(&r0, &a0, &scoped(ReplicateScope::EdgesOnFace, Some(plate_top.clone())), &UnitPrefs::default()).unwrap();
    assert_eq!(t.len(), 1, "edges on face: {:?}", t.iter().map(|t| &t.1.reference).collect::<Vec<_>>());
    // No selection yet: the dialog's "Parts to find match in" is required.
    let mut none = scoped(ReplicateScope::EdgesOnPlane, None);
    if let PatternKind::Replicate { scope_refs, .. } = &mut none.kind {
        scope_refs.clear();
    }
    assert!(analysis::matched_targets(&r0, &a0, &none, &UnitPrefs::default()).is_err());
    // A face seed (the hole's cylinder) with "Match faces in parts" = the plate.
    let hole_face = {
        let b = &rp.context.bodies[0];
        b.faces
            .iter()
            .enumerate()
            .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
                noshape_kernel::Surface::Cylinder { origin, radius, .. } if (radius - 0.005).abs() < 1e-9 && origin.x < 0.0 => Some(Reference::Face((**n).clone())),
                _ => None,
            })
            .unwrap()
    };
    let mut a1 = a0.clone();
    a1.mates[0] = mate(10, MateType::Cylindrical, conn(1, hole_face, Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis));
    let r1 = ev.evaluate(&f.doc, &a1, &SolveOptions::default(), None);
    let t = analysis::matched_targets(&r1, &a1, &scoped(ReplicateScope::FacesInParts, None), &UnitPrefs::default()).unwrap();
    assert_eq!(t.len(), 1, "faces in parts: the other 5 mm hole");
}

#[test]
fn replicate_on_matching_holes() {
    let f = doc_with(vec![plate_with_holes(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    // The 5 mm hole at x = -20 mm.
    let b = &rp.context.bodies[0];
    let hole = b
        .faces
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
            noshape_kernel::Surface::Cylinder { origin, radius, .. } if (radius - 0.005).abs() < 1e-9 && origin.x < 0.0 => Some(Reference::Face((**n).clone())),
            _ => None,
        })
        .unwrap();
    let pf = cylinder_face(&rq);
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.0), false)],
        mates: vec![mate(10, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(2, pf, Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Replicate 1".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let targets = analysis::matched_targets(&res, &asm, &asm.patterns[0], &UnitPrefs::default()).unwrap();
    assert_eq!(targets.len(), 1, "only the other 5 mm hole matches");
    let created = asm.sync_matched_pattern(MateId(80), targets);
    assert_eq!(created.len(), 1);
    assert_eq!(asm.mates.len(), 2);
    // qa5 A12: the copy's mate is listed under "Replicate 1", not at the top.
    assert_eq!(asm.pattern_mates(&asm.patterns[0]).count(), 1);
    assert_eq!(asm.listed_mate_count(), 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    let o = DVec3::from(res.solved.placement(created[0]).unwrap().translation);
    assert!((o.truncate() - glam::DVec2::new(0.02, 0.0)).length() < 1e-6, "copy in the matching hole: {o:?}");
    assert_eq!(res.solved.instance_dof[&created[0]], 1, "copy is revolute like the seed");
    // Including other instances of the plate: a second plate adds its two 5 mm holes.
    let mut a3 = asm.clone();
    let plate2 = Instance { id: InstanceId(50), name: "Plate <2>".into(), placement: Placement { translation: [0.0, 0.1, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] }, ..a3.instances[0].clone() };
    a3.instances.push(plate2);
    a3.remove_mate(MateId(80));
    a3.patterns.clear();
    a3.patterns.push(InstancePattern { id: MateId(81), name: "Replicate 2".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: true, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let r3 = ev.evaluate(&f.doc, &a3, &SolveOptions::default(), None);
    let t3 = analysis::matched_targets(&r3, &a3, &a3.patterns[0], &UnitPrefs::default()).unwrap();
    assert_eq!(t3.len(), 3, "other hole on plate 1 + both holes on plate 2");
    assert_eq!(t3.iter().filter(|(_, c, _)| c.instance == InstanceId(50)).count(), 2);
    // Copies numbered outward from the seed (qa REPLICATE-INSTANCE-ORDER, live mb11: <2> in the nearest hole).
    let at: Vec<glam::DVec2> = t3.iter().map(|(_, _, p)| DVec3::from(p.unwrap().translation).truncate()).collect();
    for (got, want) in at.iter().zip([glam::DVec2::new(0.02, 0.0), glam::DVec2::new(-0.02, 0.1), glam::DVec2::new(0.02, 0.1)]) {
        assert!((*got - want).length() < 1e-6, "copies nearest first: {at:?}");
    }
    // Dissolving keeps the instance and mate; deleting the seed mate removes the replicate.
    let mut a2 = asm.clone();
    a2.dissolve_pattern(MateId(80));
    assert_eq!((a2.instances.len(), a2.mates.len(), a2.patterns.len()), (3, 2, 0));
    asm.remove_mate(MateId(10));
    assert_eq!((asm.instances.len(), asm.mates.len(), asm.patterns.len()), (2, 0, 0));
}

#[test]
fn part_pattern_follows_studio_pattern() {
    // Plate with one hole, the hole face-patterned twice along X (30 mm) in the Part Studio.
    let units = UnitPrefs::default();
    let mut ps = plate_with_holes();
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let b = &r.context.bodies[0];
    let small = b
        .faces
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
            noshape_kernel::Surface::Cylinder { radius, .. } if (radius - 0.003).abs() < 1e-9 => Some(Reference::Face((**n).clone())),
            _ => None,
        })
        .unwrap();
    let mut pat = ps.new_feature("linearPattern", &units).unwrap();
    pat.params.set("patternType", ParamValue::Enum("FACE".into()));
    pat.params.set("faces", ParamValue::Query(vec![small.clone()]));
    pat.params.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
    pat.params.set("distance", ParamValue::Expr(ExprValue::new("10 mm")));
    pat.params.set("instanceCount", ParamValue::Expr(ExprValue::new("3")));
    ps.features.push(pat);
    let f = doc_with(vec![ps, pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    eprintln!("{:?}", rp.display.features.iter().map(|x| (&x.status, &x.message)).collect::<Vec<_>>());
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let pf = cylinder_face(&rq);
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.0), false)],
        mates: vec![mate(10, MateType::Revolute, conn(1, small, Inference::MidAxis), conn(2, pf, Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Part pattern 1".into(), kind: PatternKind::PartPattern { mate: MateId(10) }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let targets = analysis::matched_targets(&res, &asm, &asm.patterns[0], &units).unwrap();
    assert_eq!(targets.len(), 2, "one copy per patterned hole");
    let created = asm.sync_matched_pattern(MateId(80), targets);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    let mut xs: Vec<f64> = created.iter().map(|id| res.solved.placement(*id).unwrap().translation[0]).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((xs[0] - 0.01).abs() < 1e-6 && (xs[1] - 0.02).abs() < 1e-6, "{xs:?}");
}

/// Live's raw connector frames over the corpus's solved Fastened mates (asm-scissor-lift's Fastened 35): reorienting the
/// secondary axis to +Y turns the second connector's X onto the first's −Y when their Z axes are aligned (our flip on),
/// onto +Y when they are opposed (one sense for both turned scissor-lift's leadscrew chain 45°).
#[test]
fn a_fastened_secondary_axis_turns_with_the_flip() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    let units = UnitPrefs::default();
    for flip in [true, false] {
        let mut m = mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid));
        (m.flip_primary, m.reorient_secondary) = (flip, 1);
        let asm = Assembly {
            instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false)],
            mates: vec![m],
            ..Default::default()
        };
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
        let a = res.connector_world(&conn(1, top.clone(), Inference::Centroid), &units).unwrap();
        let b = res.connector_world(&conn(2, bottom.clone(), Inference::Centroid), &units).unwrap();
        let along = b.x().dot(a.y());
        assert!((along - if flip { -1.0 } else { 1.0 }).abs() < 1e-9, "flip {flip}: X onto Y {along}");
    }
}

/// Live mate-keys-1118 (pin-block's Revolute 1 edited, the pin free): Q turns the pin −90° about the mate's Z round the
/// connectors' origin (a second Q 180°), A turns it over there (mirrored about the hole's mid-plane); the edited mate
/// keeps its angle, so the free rotation doesn't absorb the turn.
#[test]
fn an_edited_revolutes_q_and_a_turn_the_free_part_as_live() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (hole, pin_face) = (cylinder_face(&rp), cylinder_face(&rq));
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.0, -0.01), false),
        ],
        mates: vec![mate(10, MateType::Revolute, conn(2, pin_face, Inference::MidAxis), conn(1, hole, Inference::MidAxis))],
        ..Default::default()
    };
    // Live's REST-made Revolute 1 has Flip primary axis on (the pin upright).
    asm.mates[0].flip_primary = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let pose = |res: &eval::AssemblyResult| {
        let p = res.solved.placement(InstanceId(2)).unwrap();
        let q = DQuat::from_xyzw(p.rotation[0], p.rotation[1], p.rotation[2], p.rotation[3]);
        (glam::DMat3::from_quat(q), DVec3::from(p.translation))
    };
    let (r0, t0) = pose(&res);
    assert!(r0.abs_diff_eq(glam::DMat3::IDENTITY, 1e-6) && t0.abs_diff_eq(DVec3::new(0.0, 0.0, -0.01), 1e-9), "in place: {r0:?} {t0:?}");
    let held = res.solved.mate_values[&MateId(10)][0];
    let mut edit = |asm: &mut Assembly, flip: bool, reorient: u8| {
        (asm.mates[0].flip_primary, asm.mates[0].reorient_secondary) = (flip, reorient);
        let opts = SolveOptions { hold_values: vec![(MateId(10), 0, held)], ..Default::default() };
        pose(&ev.evaluate(&f.doc, asm, &opts, None))
    };
    let (r1, _) = edit(&mut asm, true, 1);
    assert!(r1.abs_diff_eq(glam::DMat3::from_rotation_z(-std::f64::consts::FRAC_PI_2), 1e-6), "Q: −90° about Z: {r1:?}");
    let (r2, _) = edit(&mut asm, true, 2);
    assert!(r2.abs_diff_eq(glam::DMat3::from_diagonal(DVec3::new(-1.0, -1.0, 1.0)), 1e-6), "Q twice: 180°: {r2:?}");
    let (ra, ta) = edit(&mut asm, false, 0);
    // (A flip alone turns it about the connector's X; live's A is about Y, diag(−1, 1, −1): the mate dialog also turns the
    // held free angle half a turn, assembly-ui's a_in_an_edited_revolute_turns_the_free_part_over_about_y.)
    assert!((ra * DVec3::Z).z < -0.999, "A: turned over: {ra:?}");
    assert!((ta.z - 0.02).abs() < 1e-9, "A: mirrored about the hole's mid-plane: {ta:?}");
}

#[test]
fn snap_explode_progress_replace_and_config() {
    // The second studio is a copy of the first (same feature ids, so same face names).
    let s = block_studio();
    let f = doc_with(vec![s.clone(), s]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.05, 0.02), false)],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let units = UnitPrefs::default();
    // Snap block 2's bottom face onto block 1's top face: the frames aligned (live snapmode-1118), so block 2 turns
    // over, its bottom face on block 1's top and its body down inside block 1.
    let src = res.connector_world(&conn(2, bottom.clone(), Inference::Centroid), &units).unwrap();
    let dst = res.connector_world(&conn(1, top.clone(), Inference::Centroid), &units).unwrap();
    let np = eval::snap_placement(&asm.instances[1].placement, &src, &dst);
    let (q, t) = (DQuat::from_xyzw(np.rotation[0], np.rotation[1], np.rotation[2], np.rotation[3]), DVec3::from(np.translation));
    assert!((q * DVec3::Z).z < -0.999 && ((q * DVec3::new(0.02, 0.01, 0.0) + t) - DVec3::new(0.02, 0.01, 0.01)).length() < 1e-9, "{np:?}");
    // Top face onto top face: the same block lands on block 1 exactly (live: the tops flush).
    let src = res.connector_world(&conn(2, top.clone(), Inference::Centroid), &units).unwrap();
    let np = eval::snap_placement(&asm.instances[1].placement, &src, &dst);
    assert!(DVec3::from(np.translation).length() < 1e-9, "{np:?}");
    // (Block 2 stacked on block 1 for what follows, fastened bottom to top.)
    asm.instances[1].placement = Placement { translation: [0.0, 0.0, 0.01], rotation: [0.0, 0.0, 0.0, 1.0] };
    asm.mates.push(mate(10, MateType::Fastened, conn(2, bottom.clone(), Inference::Centroid), conn(1, top.clone(), Inference::Centroid)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    assert!((origin_of(&res, 2) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-9, "already in place");

    // Exploded view played halfway through its second step.
    let view = ExplodedView { name: "Explode 1".into(), steps: vec![ExplodeStep::translate(vec![InstanceId(2)], [0.0, 0.0, 0.04]), ExplodeStep::rotate(vec![InstanceId(2)], [0.0, 0.0, 1.0], std::f64::consts::PI, [0.0, 0.0, 0.0])], ..Default::default() };
    let mut r2 = res.clone();
    r2.apply_placements_progress(res.solved.clone(), Some((&view, 1.5)));
    let o = r2.occurrences[1].transform.transform_point3(DVec3::ZERO);
    assert!((o - DVec3::new(0.0, 0.0, 0.05)).length() < 1e-9, "after the first step, rotated 90° about the origin: {o:?}");
    let x = r2.occurrences[1].transform.transform_vector3(DVec3::X);
    assert!((x - DVec3::Y).length() < 1e-9, "{x:?}");
    r2.apply_placements_progress(res.solved.clone(), Some((&view, 0.5)));
    assert!((r2.occurrences[1].transform.transform_point3(DVec3::ZERO) - DVec3::new(0.0, 0.0, 0.03)).length() < 1e-9);

    // Replace block 2 by the second studio's block: same face names, so the mate keeps resolving.
    let (body2, _) = body_of(&mut ev, &f.doc, f.studios[1]);
    let replaced = asm.replace_instance(InstanceId(2), InstanceSource::Part { studio: f.studios[1], body: body2, config: ConfigValues::default() }, "Part 2", false);
    assert_eq!(replaced, vec![InstanceId(2)]);
    assert_eq!(asm.instances[1].name, "Part 2 <1>");
    // Replaced by a part of the same name: the instance keeps its name (live 843).
    let keep = asm.instances[1].source.clone();
    asm.replace_instance(InstanceId(2), keep, "Part 2", false);
    assert_eq!(asm.instances[1].name, "Part 2 <1>");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert_eq!(res.occurrences[1].studio, f.studios[1]);
    // Per-instance configuration is stored on the source.
    let mut cfg = ConfigValues::default();
    cfg.0.insert("Size".into(), "Large".into());
    assert!(asm.set_instance_config(InstanceId(2), cfg.clone()));
    assert!(matches!(&asm.instances[1].source, InstanceSource::Part { config, .. } if *config == cfg));
}

// ------------------------------------------------------------ remaining gaps

fn with_feature(mut ps: PartStudio, kind: &str, set: impl FnOnce(&mut crate::partstudio::Feature, &crate::regen::RegenResult)) -> PartStudio {
    let units = UnitPrefs::default();
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let mut f = ps.new_feature(kind, &units).unwrap();
    set(&mut f, &r);
    ps.features.push(f);
    ps
}

/// Edges of the first body whose name mentions `needle`.
fn edges_with(r: &crate::regen::RegenResult, needle: &str) -> Vec<Reference> {
    r.context.bodies[0].edges.iter().filter(|e| format!("{e:?}").contains(needle)).map(|e| Reference::Edge((**e).clone())).collect()
}

/// Face of the first body with a given surface kind.
fn face_of_kind(r: &crate::regen::RegenResult, pred: impl Fn(&noshape_kernel::Surface) -> bool) -> Reference {
    let b = &r.context.bodies[0];
    for (i, f) in b.faces.iter().enumerate() {
        let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        if face.face_surface().is_ok_and(|s| pred(&s)) {
            return Reference::Face((**f).clone());
        }
    }
    panic!("no face of the requested kind");
}

#[test]
fn explode_lines_and_step_reorder() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, regen) = body_of(&mut ev, &f.doc, f.studios[0]);
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false)],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let mut view = ExplodedView { name: "Explode 1".into(), steps: vec![ExplodeStep::translate(vec![InstanceId(2)], [0.0, 0.0, 0.05]), ExplodeStep::translate(vec![InstanceId(2)], [0.03, 0.0, 0.0])], ..Default::default() };
    // One line per step and instance, from the start to the exploded position.
    let lines = eval::explode_trails(&res, &view, f64::INFINITY);
    assert_eq!(lines.len(), 2);
    let c0 = DVec3::new(0.02, 0.01, 0.015);
    assert!((lines[0].0 - c0).length() < 1e-9 && (lines[0].1 - (c0 + DVec3::new(0.0, 0.0, 0.05))).length() < 1e-9, "{lines:?}");
    assert!((lines[1].0 - lines[0].1).length() < 1e-9, "the second line starts where the first ends");
    // Played halfway: only the first line, half long; the display result carries them.
    let mut r2 = res.clone();
    r2.apply_placements_progress(res.solved.clone(), Some((&view, 0.5)));
    assert_eq!(r2.explode_trails.len(), 1);
    assert!((r2.explode_trails[0].1.z - (c0.z + 0.025)).abs() < 1e-9);
    // ☐ Explode lines: none for that step; lines from a picked face start
    // at the face (its centroid), not the instance's center.
    let mut no_lines = view.clone();
    no_lines.steps[1].lines = false;
    assert_eq!(eval::explode_trails(&res, &no_lines, f64::INFINITY).len(), 1);
    let mut from_face = view.clone();
    from_face.steps[0].line_refs = vec![conn(2, face_with(&regen, "CapEnd"), Inference::Centroid)];
    let l = eval::explode_trails(&res, &from_face, f64::INFINITY);
    assert!((l[0].0.z - 0.02).abs() < 1e-9 && (l[0].1.z - 0.07).abs() < 1e-9, "from the top face: {l:?}");
    // A view with places of its own: the parts and the lines start there, the assembly's placements stay.
    let mut own = from_face.clone();
    own.start = vec![(InstanceId(2), Placement { translation: [0.0, 0.1, 0.0], ..Default::default() })];
    let mut r3 = res.clone();
    r3.apply_placements_progress(res.solved.clone(), Some((&own, 0.0)));
    let (from, was) = (r3.instance_bounds(InstanceId(2)).unwrap().0, res.instance_bounds(InstanceId(2)).unwrap().0);
    assert!((from - was - (DVec3::new(0.0, 0.1, 0.0) - DVec3::from(res.solved.placement(InstanceId(2)).unwrap().translation))).length() < 1e-9, "{from:?} {was:?}");
    assert_eq!(r3.solved.placements, res.solved.placements);
    r3.apply_placements_progress(res.solved.clone(), Some((&own, 1.0)));
    assert!((r3.explode_trails[0].0.y - l[0].0.y - (from - was).y).abs() < 1e-9, "the line starts at the part");
    assert_eq!(view.steps[0].display_name(0), "Explode step 1");
    // Reordering steps.
    assert!(view.move_step(1, 0));
    assert_eq!(view.steps[0].translation, [0.03, 0.0, 0.0]);
    assert!(!view.move_step(0, 5));
    let lines = eval::explode_trails(&res, &view, f64::INFINITY);
    assert!((lines[0].1 - (c0 + DVec3::new(0.03, 0.0, 0.0))).length() < 1e-9);
}

#[test]
fn named_position_restores_driving_mate_values() {
    let f = doc_with(vec![plate_with_hole(), pin_studio(), block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (block, rb) = body_of(&mut ev, &f.doc, f.studios[2]);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.05, 0.04, 0.02), false),
            part_instance(3, "Block <1>", f.studios[2], block, DVec3::new(0.0, 0.0, 0.05), false),
        ],
        mates: vec![
            mate(10, MateType::Revolute, conn(1, cylinder_face(&rp), Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis)),
            mate(11, MateType::Slider, conn(1, face_with(&rp, "CapEnd"), Inference::Centroid), conn(3, face_with(&rb, "CapStart"), Inference::Centroid)),
        ],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    // Turn the pin to 0.7 rad and slide the block 30 mm up, then save the position.
    let start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
    let s = res.prepared.solve(&SolveOptions { drive: Some((MateId(10), 0.7)), start: Some(start), ..Default::default() });
    let start: std::collections::HashMap<_, _> = s.placements.iter().cloned().collect();
    let s = res.prepared.solve(&SolveOptions { drive: Some((MateId(11), 0.03)), start: Some(start), ..Default::default() });
    let mut saved = res.clone();
    saved.apply_placements(s.clone(), None);
    let values = saved.named_position_values(&asm);
    assert_eq!(values.len(), 2, "revolute and slider values are stored");
    let np = NamedPosition { name: "Open".into(), key: None, placements: s.placements.clone(), mate_values: values, sub_positions: Vec::new() };
    // Move away (both mates back to 0), then restore: the stored values come back
    // even from placements that do not match them.
    for (id, p) in &res.solved.placements {
        asm.instance_mut(*id).unwrap().placement = *p;
    }
    let mut np_stale = np.clone();
    np_stale.placements = res.solved.placements.clone();
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let r = res.prepared.solve_named_position(&np_stale);
    assert!(r.converged);
    let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    assert!(wrap(r.mate_values[&MateId(10)][0] - 0.7).abs() < 1e-5, "pin angle restored: {:?}", r.mate_values[&MateId(10)]);
    assert!((r.mate_values[&MateId(11)][3] - 0.03).abs() < 1e-6, "slider distance restored: {:?}", r.mate_values[&MateId(11)]);
    // The restored positions still satisfy the mates (with their own free values).
    assert_eq!(r.mate_ok.values().filter(|ok| !**ok).count(), 0);
    // Old documents without stored values just use the placements.
    let old: NamedPosition = serde_json::from_str(r#"{"name":"Old","placements":[]}"#).unwrap();
    assert!(old.mate_values.is_empty());
}

/// A planar face of a studio's first part whose normal points along +Z (`up`) or −Z.
fn cap_face(r: &crate::regen::RegenResult, up: bool) -> Reference {
    let b = &r.context.bodies[0];
    let side = if up { 1.0 } else { -1.0 };
    let i = (0..b.faces.len()).find(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, *i).ok().and_then(|f| f.face_plane().ok().flatten()).is_some_and(|p| p.unit_normal().z * side > 0.99)).expect("a cap face");
    Reference::Face((*b.faces[i]).clone())
}

/// Replicate of two seeds (live: several instances replicated together): the pin in the matched hole and a second
/// pin Fastened to its end; each copy of the first gets a copy of the second where the seeds sit (it was cut to the
/// first seed).
#[test]
fn replicate_takes_several_seeds() {
    let f = doc_with(vec![plate_with_holes(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let b = &rp.context.bodies[0];
    let hole = b
        .faces
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
            noshape_kernel::Surface::Cylinder { origin, radius, .. } if (radius - 0.005).abs() < 1e-9 && origin.x < 0.0 => Some(Reference::Face((**n).clone())),
            _ => None,
        })
        .unwrap();
    let pf = cylinder_face(&rq);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin.clone(), DVec3::new(0.0, 0.05, 0.0), false),
            part_instance(3, "Pin <2>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.05), false),
        ],
        mates: vec![
            mate(10, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(2, pf, Inference::MidAxis)),
            mate(11, MateType::Fastened, conn(3, cap_face(&rq, false), Inference::Centroid), conn(2, cap_face(&rq, true), Inference::Centroid)),
        ],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok));
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Replicate 1".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2), InstanceId(3)], generated: vec![], suppressed: false, typed: Default::default() });
    let targets = analysis::matched_targets(&res, &asm, &asm.patterns[0], &UnitPrefs::default()).unwrap();
    // A target picked first and taken out again kept a number for each seed.
    let (mut later, code) = (asm.clone(), targets[0].0);
    let made = later.sync_matched_pattern(MateId(80), targets.clone());
    later.number_copies_as_matched(MateId(80), &made, &[code ^ 1, code]);
    let names: Vec<&str> = made.iter().map(|i| later.instance(*i).unwrap().name.as_str()).collect();
    assert_eq!(names, ["Pin <5>", "Pin <6>"]);
    let created = asm.sync_matched_pattern(MateId(80), targets);
    assert_eq!(created.len(), 2, "a copy of each seed");
    assert_eq!(asm.pattern_mates(&asm.patterns[0]).count(), 2, "the matched mate's copy and the Fastened's");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    let at = |i: InstanceId| DVec3::from(res.solved.placement(i).unwrap().translation);
    assert!((at(created[0]).truncate() - glam::DVec2::new(0.02, 0.0)).length() < 1e-6, "the pin's copy in the other hole: {:?}", at(created[0]));
    let seeds = at(InstanceId(3)) - at(InstanceId(2));
    assert!((seeds.length() - 0.03).abs() < 1e-6, "the seeds stacked: {seeds:?}");
    assert!((at(created[1]) - at(created[0]) - seeds).length() < 1e-6, "the second pin's copy against the first's as the seeds: {:?}", at(created[1]) - at(created[0]));
    // Synced again: nothing more.
    let targets = analysis::matched_targets(&res, &asm, &asm.patterns[0], &UnitPrefs::default()).unwrap();
    assert!(asm.sync_matched_pattern(MateId(80), targets).is_empty());
    assert_eq!(asm.mates.len(), 4);
}

#[test]
fn replicate_updates_when_target_geometry_changes() {
    let mut f = doc_with(vec![plate_with_holes(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let b = &rp.context.bodies[0];
    let hole = b
        .faces
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
            noshape_kernel::Surface::Cylinder { origin, radius, .. } if (radius - 0.005).abs() < 1e-9 && origin.x < 0.0 => Some(Reference::Face((**n).clone())),
            _ => None,
        })
        .unwrap();
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.0), false)],
        mates: vec![mate(10, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis))],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Replicate 1".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let units = UnitPrefs::default();
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    // A new pattern is stale until synced; afterwards it is up to date.
    let stale = analysis::stale_matched_patterns(&res, &asm, &units);
    assert_eq!(stale.len(), 1);
    for (id, t) in stale {
        asm.sync_matched_pattern(id, t);
    }
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(analysis::stale_matched_patterns(&res, &asm, &units).is_empty());
    assert_eq!(asm.patterns[0].generated.len(), 1);
    // The Part Studio gains two more 5 mm holes (sketch edited in place, same
    // features): the replicate is stale and re-syncs to three copies.
    if let TabContent::PartStudio(ps) = &mut f.doc.tabs[0].content
        && let Some(ParamValue::Sketch(sd)) = ps.features[0].params.get("sketch").cloned()
    {
        let mut sd = sd;
        let data = std::sync::Arc::make_mut(&mut sd);
        data.sketch.add_circle(DVec2::new(-0.02, 0.012), 0.005);
        data.sketch.add_circle(DVec2::new(0.02, 0.012), 0.005);
        ps.features[0].params.set("sketch", ParamValue::Sketch(sd));
    }
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let stale = analysis::stale_matched_patterns(&res, &asm, &units);
    assert_eq!(stale.len(), 1, "geometry changed: pattern is stale");
    assert_eq!(stale[0].1.len(), 3);
    for (id, t) in stale {
        asm.sync_matched_pattern(id, t);
    }
    assert_eq!(asm.patterns[0].generated.len(), 3);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    assert!(analysis::stale_matched_patterns(&res, &asm, &units).is_empty());
}

#[test]
fn handed_mirror_creates_mirrored_part() {
    let f = doc_with(vec![plate_with_holes()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let small = face_of_kind(&r, |s| matches!(s, noshape_kernel::Surface::Cylinder { radius, .. } if (radius - 0.003).abs() < 1e-9));
    // Mirror plane: the assembly XZ plane (connector Z along +Y).
    let mut plane = AsmMateConnector::new(MateId(60), "Mate connector 1".into(), MateConnectorRef::origin());
    plane.rotation_axis = 0;
    plane.rotation = Some(ExprValue::new("-90 deg"));
    let mut asm = Assembly { instances: vec![part_instance(1, "Plate <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), true)], connectors: vec![plane], ..Default::default() };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Mirror 1".into(),
        kind: PatternKind::Mirror { plane: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), handed: true, derived: vec![], placement: vec![], mirrored_studios: vec![] },
        seeds: vec![InstanceId(1)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let created = asm.sync_pattern(MateId(70));
    assert!(matches!(asm.instance(created[0]).unwrap().source, InstanceSource::MirroredPart { .. }));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    let occ = res.occurrences.iter().find(|o| o.top() == created[0]).unwrap();
    assert!(occ.mirrored);
    // The small hole (y = +10 mm on the seed, so world y = 110 mm) lands at
    // y = -110 mm: a true mirror image (a rigid copy would put it at -90 mm).
    let units = UnitPrefs::default();
    let w = res.connector_world(&conn(created[0].0, small.clone(), Inference::Centroid), &units).expect("mate connectors resolve on the mirrored part");
    assert!((w.origin.y + 0.11).abs() < 1e-6 && w.origin.x.abs() < 1e-6, "{:?}", w.origin);
    let (lo, hi) = occ.world_bounds().unwrap();
    assert!((lo.y + 0.12).abs() < 1e-6 && (hi.y + 0.08).abs() < 1e-6, "{lo:?} {hi:?}");
    // Kernel shape mirrored too (interference, measurements): same volume, same face names.
    let mb = occ.context.body(&occ.body).unwrap();
    assert_eq!(mb.faces.len(), r.context.bodies[0].faces.len());
    assert!((mb.shape.volume().unwrap() - r.context.bodies[0].shape.volume().unwrap()).abs() < 1e-12);
    // The BOM lists the mirrored part separately.
    let rows = bom(&res);
    assert_eq!(rows.len(), 2);
    assert!(rows[1].mirrored && rows[1].name.ends_with("(mirrored)"));
    // Turning the option off makes the copy a plain (rigid) part again. The
    // plate is symmetric (about its XY mid-plane), so Auto position's rigid
    // copy still lands as the mirror image (the small hole at y = -110 mm).
    if let PatternKind::Mirror { handed, .. } = &mut asm.patterns[0].kind {
        *handed = false;
    }
    asm.sync_pattern(MateId(70));
    assert!(matches!(asm.instance(created[0]).unwrap().source, InstanceSource::Part { .. }));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(!res.occurrences.iter().find(|o| o.top() == created[0]).unwrap().mirrored);
    let w = res.connector_world(&conn(created[0].0, small, Inference::Centroid), &units).unwrap();
    assert!((w.origin.y + 0.11).abs() < 1e-6, "rigid copy: {:?}", w.origin);
    // Live's Mirror strategy: Mirror action Derived for this seed alone.
    if let PatternKind::Mirror { derived, .. } = &mut asm.patterns[0].kind {
        derived.push(InstanceId(1));
    }
    asm.sync_pattern(MateId(70));
    assert!(matches!(asm.instance(created[0]).unwrap().source, InstanceSource::MirroredPart { .. }));
}

#[test]
fn replace_instance_matches_geometry_when_names_differ() {
    // A block whose features have other ids (a dummy sketch first), so no face names match.
    let units = UnitPrefs::default();
    let mut other = PartStudio::new();
    let mut dummy = other.new_feature("sketch", &units).unwrap();
    dummy.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
    other.features.push(dummy);
    let base = block_studio();
    for mut ft in base.features.clone() {
        let fresh = other.new_feature(&ft.type_id, &units).unwrap();
        ft.id = fresh.id;
        // Re-point the extrude's region query at the renumbered sketch.
        if let Some(ParamValue::Query(q)) = ft.params.get("entities").cloned() {
            let q: Vec<Reference> = q
                .into_iter()
                .map(|r| match r {
                    Reference::SketchRegion { sketch, key } if sketch == base.features[0].id => Reference::SketchRegion { sketch: other.features[1].id, key },
                    r => r,
                })
                .collect();
            ft.params.set("entities", ParamValue::Query(q));
        }
        other.features.push(ft);
    }
    let f = doc_with(vec![block_studio(), other]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (body2, r2) = body_of(&mut ev, &f.doc, f.studios[1]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    assert!(r2.context.bodies[0].find_faces(match &bottom {
        Reference::Face(n) => n,
        _ => unreachable!(),
    })
    .is_empty(), "names must differ for this test");
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let old = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(old.mates[0].ok);
    let ids = asm.replace_instance(InstanceId(2), InstanceSource::Part { studio: f.studios[1], body: body2.clone(), config: ConfigValues::default() }, "Block B", false);
    // Without remapping the mate loses its geometry; Replace instance keeps
    // it that way (live qa5 MT9: red, with live's message).
    let broken = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(!broken.mates[0].ok);
    assert_eq!(broken.mates[0].message.as_deref(), Some("Mate cannot resolve mate connectors."));
    let n = analysis::remap_replaced(&mut asm, &ids, &old, &r2.context, Some(&body2));
    assert_eq!(n, 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert!((origin_of(&res, 2) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6, "{:?}", origin_of(&res, 2));
    // The bottom face was matched (same type, nearest position and normal), not the top one.
    let Reference::Implicit { on, .. } = &asm.mates[0].b.reference else { panic!() };
    let bf = r2.context.bodies[0].find_faces(match &**on {
        Reference::Face(n) => n,
        _ => panic!(),
    })[0];
    let face = r2.context.bodies[0].shape.sub_shape(noshape_kernel::ShapeType::Face, bf).unwrap();
    assert!(face.centroid().unwrap().z.abs() < 1e-9);
}

#[test]
fn tangent_cones_tori_and_propagation() {
    // Pin with a 2 mm chamfer (cone) on its top edge, pin with a 2 mm fillet (torus).
    let chamfered = with_feature(pin_studio(), "chamfer", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("width", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let filleted = with_feature(pin_studio(), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let rounded_block = with_feature(block_studio(), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let f = doc_with(vec![block_studio(), chamfered, filleted, rounded_block]);
    let mut ev = AssemblyEvaluator::new();
    let (block, rb) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (cpin, rc) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (tpin, rt) = body_of(&mut ev, &f.doc, f.studios[2]);
    let (rblock, rr) = body_of(&mut ev, &f.doc, f.studios[3]);
    let top = face_with(&rb, "CapEnd");
    let cone = face_of_kind(&rc, |s| matches!(s, noshape_kernel::Surface::Cone { .. }));
    let torus = face_of_kind(&rt, |s| matches!(s, noshape_kernel::Surface::Torus { .. }));
    let ent = |i: u64, r: Reference| MateConnectorRef::on(InstanceId(i), vec![], r);
    let tilted = |at: DVec3, ang: f64| Placement { translation: at.into(), rotation: { let q = DQuat::from_rotation_x(ang); [q.x, q.y, q.z, q.w] } };

    // Cone lying on the block's top face: apex on the plane, 2 DOF removed.
    let mut p2 = part_instance(2, "Pin <1>", f.studios[1], cpin, DVec3::ZERO, false);
    p2.placement = tilted(DVec3::new(0.02, 0.01, 0.05), 2.0);
    let asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true), p2], mates: vec![mate(10, MateType::Tangent, ent(1, top.clone()), ent(2, cone.clone()))], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "cone: {:?}", res.mates[0].message);
    assert_eq!(res.nodes[1].dof, Some(4));

    // Torus (upside-down filleted pin) resting on the top face: the rounded tip touches it.
    let mut p3 = part_instance(2, "Pin <2>", f.studios[2], tpin, DVec3::ZERO, false);
    p3.placement = tilted(DVec3::new(0.02, 0.01, 0.06), std::f64::consts::PI);
    let asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true), p3], mates: vec![mate(10, MateType::Tangent, ent(1, top.clone()), ent(2, torus.clone()))], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "torus: {:?}", res.mates[0].message);
    let units = UnitPrefs::default();
    let tg = eval::tangent_geometry(&rt.context, None, &torus, &units).unwrap().transformed(&eval::matrix_frame(&res.occurrences[1].transform));
    let crate::assembly::solver::TangentGeom::Torus { center, axis, major, minor } = tg else { panic!("{tg:?}") };
    let lowest = center.z - (major * (1.0 - axis.z * axis.z).sqrt() + minor);
    assert!((lowest - 0.01).abs() < 1e-6, "the torus touches the face: {lowest}");
    assert!(axis.z.abs() > 0.99, "still nearly upright: {axis:?}");
    assert_eq!(res.nodes[1].dof, Some(5));

    // A vertex (point) on the cone surface.
    let corner = {
        let b = &rb.context.bodies[0];
        let i = (0..b.vertices.len()).find(|&i| b.shape.sub_shape(noshape_kernel::ShapeType::Vertex, i).unwrap().vertex_point().unwrap().length() < 1e-9).unwrap();
        Reference::Vertex((*b.vertices[i]).clone())
    };
    let asm = Assembly {
        instances: vec![part_instance(1, "Pin <1>", f.studios[1], rc.context.bodies[0].id.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], block.clone(), DVec3::new(0.01, 0.0, 0.035), false)],
        mates: vec![mate(10, MateType::Tangent, ent(1, cone.clone()), ent(2, corner.clone()))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "vertex on cone: {:?}", res.mates[0].message);
    let g = eval::tangent_geometry(&rc.context, None, &cone, &units).unwrap();
    let v = DVec3::from(res.solved.placement(InstanceId(2)).unwrap().translation);
    assert!(g.signed_distance(v).abs() < 1e-6, "vertex lies on the cone: {}", g.signed_distance(v));

    // Unsupported pairs are reported.
    let asm2 = Assembly { mates: vec![mate(10, MateType::Tangent, ent(1, cone.clone()), ent(2, face_with(&rb, "CapStart")))], ..asm.clone() };
    let mut asm2 = asm2;
    asm2.instances[1] = part_instance(2, "Pin <2>", f.studios[2], rt.context.bodies[0].id.clone(), DVec3::new(0.05, 0.0, 0.0), false);
    asm2.mates[0].b = ent(2, torus.clone());
    let res = ev.evaluate(&f.doc, &asm2, &SolveOptions::default(), None);
    assert!(!res.mates[0].ok && res.mates[0].message.as_deref().unwrap_or("").contains("not supported"));

    // Tangent propagation: a block corner held on the rounded block's top face
    // follows over the fillet onto the side face when dragged past the edge.
    let rtop = {
        let b = &rr.context.bodies[0];
        let i = b.faces.iter().position(|n| matches!(&**n, crate::reference::TopoName::Face { role: crate::reference::Role::CapEnd(_), .. })).unwrap();
        Reference::Face((*b.faces[i]).clone())
    };
    let chain = eval::tangent_chain(&rr.context, None, &rtop, &units);
    assert_eq!(chain.len(), 9, "top + 4 fillets + 4 sides");
    let mk = |prop: bool| {
        let mut m = mate(10, MateType::Tangent, ent(1, rtop.clone()), ent(2, corner.clone()));
        m.tangent_propagation = prop;
        Assembly { instances: vec![part_instance(1, "Rounded <1>", f.studios[3], rblock.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], block.clone(), DVec3::new(0.02, 0.01, 0.01), false)], mates: vec![m], ..Default::default() }
    };
    for prop in [true, false] {
        let asm = mk(prop);
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
        // Pull the corner outward and down in steps (like a drag).
        let mut start: std::collections::HashMap<_, _> = res.solved.placements.iter().cloned().collect();
        let mut v = DVec3::ZERO;
        for k in 1..=12 {
            let t = k as f64 / 12.0;
            let target = DVec3::new(0.02 + 0.04 * t, 0.01, 0.01 - 0.006 * t);
            let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::ZERO, target)], start: Some(start.clone()), ..Default::default() });
            start = s.placements.iter().cloned().collect();
            v = DVec3::from(s.placement(InstanceId(2)).unwrap().translation);
        }
        if prop {
            assert!((v.x - 0.04).abs() < 1e-5 && v.z < 0.0081, "on the side face: {v:?}");
        } else {
            assert!((v.z - 0.01).abs() < 1e-6 && v.x > 0.045, "stays on the (infinite) top plane: {v:?}");
        }
    }
}

struct TestExternal {
    docs: Vec<(String, std::sync::Arc<Document>, TabId)>,
}

impl eval::ExternalStudios for TestExternal {
    fn studio(&self, key: &str) -> Option<(std::sync::Arc<Document>, TabId)> {
        self.docs.iter().find(|(k, _, _)| k == key).map(|(_, d, t)| (d.clone(), *t))
    }
    /// Keys `<version>/<tab>`: the same version, another tab.
    fn sibling(&self, key: &str, tab: TabId) -> Option<String> {
        Some(format!("{}/{tab}", key.split('/').next()?))
    }
}

#[test]
fn assemblies_from_other_documents() {
    // Other document: Block <2> fastened on top of the fixed Block <1>.
    let mut o = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (obody, or) = body_of(&mut ev, &o.doc, o.studios[0]);
    let block = obody.clone();
    let sub = Assembly {
        instances: vec![part_instance(1, "Block <1>", o.studios[0], obody.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", o.studios[0], obody, DVec3::new(0.07, 0.03, -0.02), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, face_with(&or, "CapEnd"), Inference::Centroid), conn(2, face_with(&or, "CapStart"), Inference::Centroid))],
        ..Default::default()
    };
    let sub_tab = o.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(sub)));
    // Its block's part number there (ASM-BOM-EXTERNAL: the BOM shows it).
    if let TabContent::PartStudio(ps) = &mut o.doc.tabs[0].content {
        ps.part_properties.entry(block).or_default().part_number = Some("EXT-1".into());
    }
    let odoc = std::sync::Arc::new(o.doc.clone());
    let ext = TestExternal { docs: vec![(format!("ext:v1/{sub_tab}"), odoc.clone(), sub_tab), (format!("ext:v1/{}", o.studios[0]), odoc, o.studios[0])] };
    ev.set_external(std::sync::Arc::new(ext));
    // This document: a fixed block and the other document's assembly 0.2 m along X.
    let mut f = doc_with(vec![block_studio()]);
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let key = format!("ext:v1/{sub_tab}");
    let mut asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body, DVec3::ZERO, true)], ..Default::default() };
    let at = Placement { translation: [0.2, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] };
    asm.instances.push(Instance::new(InstanceId(2), "Assembly 1 <1>".into(), InstanceSource::External { key: key.clone(), body: None, config: ConfigValues::default() }, at));
    let top_tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(asm.clone())));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let node = &res.nodes[1];
    assert!(node.error.is_none(), "{:?}", node.error);
    assert_eq!(node.kind, eval::NodeKind::Assembly);
    assert_eq!(node.children.len(), 2);
    // Its parts sit where its own mates put them, carried by the instance.
    let top = res.occurrences.iter().find(|o| o.path == [InstanceId(2), InstanceId(2)]).expect("nested part");
    let (lo, _) = top.world_bounds().unwrap();
    assert!((lo.z - 0.01).abs() < 1e-6 && (lo.x - 0.2).abs() < 1e-6, "{lo:?}");
    assert!(top.external.as_deref().is_some_and(|k| k.starts_with("ext:v1/")), "{:?}", top.external);
    // Structured BOM: a subassembly row (its name there) with its parts.
    let settings = super::bom::BomSettings { bom_type: super::bom::BomType::Structured, ..Default::default() };
    let st = super::bom::lines(&f.doc, top_tab, &res, &settings);
    let summary: Vec<(String, usize, usize)> = st.iter().map(|l| (l.item.clone().unwrap_or_default(), l.depth, l.quantity)).collect();
    assert_eq!(summary, vec![("1".into(), 0, 1), ("2".into(), 0, 1), ("2.1".into(), 1, 2)]);
    assert_eq!(st[1].name, "Assembly 1");
    assert!(matches!(st[1].source, super::bom::BomSource::ExternalAssembly { .. }));
    assert!(matches!(st[2].source, super::bom::BomSource::External { .. }));
    assert_eq!(super::bom::cell(&f.doc, &res, &st[2], super::bom::BomColumn::PartNumber), super::bom::BomCell::Text("EXT-1".into()), "the part's number in its own document");
    // Reference updates re-point the whole subassembly; a missing version is reported.
    assert_eq!(asm.update_external(&key, "ext:gone"), 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[1].error.is_some());
}

#[test]
fn instances_from_other_documents() {
    // "Other document": two versions of a Part Studio, the block 10 mm then 25 mm thick.
    let v1 = doc_with(vec![block_studio()]);
    let mut v2 = v1.doc.clone();
    if let TabContent::PartStudio(ps) = &mut v2.tabs[0].content {
        ps.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("25 mm")));
    }
    let v2 = Fixture { doc: v2, studios: v1.studios.clone() };
    let ext = TestExternal { docs: vec![("ext:v1".into(), std::sync::Arc::new(v1.doc.clone()), v1.studios[0]), ("ext:v2".into(), std::sync::Arc::new(v2.doc.clone()), v2.studios[0])] };
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    ev.set_external(std::sync::Arc::new(ext));
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (_, er) = ev.external_studio("ext:v1", &ConfigValues::default()).expect("resolved");
    let ebody = er.context.bodies[0].id.clone();
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&er, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body, DVec3::ZERO, true),
            Instance { id: InstanceId(2), name: "Part 1 <1>".into(), source: InstanceSource::External { key: "ext:v1".into(), body: Some(ebody), config: ConfigValues::default() }, placement: Placement { translation: [0.1, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] }, fixed: false, hidden: false, suppressed: false, lock: SubassemblyLock::Flexible, nested: Vec::new(), nested_deep: Vec::new(), best_tessellation: false, contents: Default::default(), reference_designator: None, unsuppressed_if: None },
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[1].error.is_none(), "{:?}", res.nodes[1].error);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert_eq!(res.occurrences[1].external.as_deref(), Some("ext:v1"));
    assert_eq!(bom(&res).len(), 2, "external part is its own BOM row");
    // Update to the newer version: same feature ids, so the mate keeps resolving.
    assert_eq!(asm.update_external("ext:v1", "ext:v2"), 1);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[1].error.is_none(), "{:?}", res.nodes[1].error);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let (lo, hi) = res.occurrences[1].world_bounds().unwrap();
    assert!((hi.z - lo.z - 0.025).abs() < 1e-6, "the new version's geometry: {lo:?} {hi:?}");
    // A missing document is reported on the instance.
    asm.update_external("ext:v2", "ext:gone");
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[1].error.is_some());
    // Serialized form round-trips.
    let json = serde_json::to_string(&asm.instances[1].source).unwrap();
    assert_eq!(serde_json::from_str::<InstanceSource>(&json).unwrap(), asm.instances[1].source);
}

// ---------------------------------------------------------------- Onshape behaviours

#[test]
fn list_filter_colon_commands() {
    use super::ops::{FilterCommand, ListFilter, RowInfo, RowKind};
    let row = |kind, name, hidden, suppressed, error, has_limits| RowInfo { kind, name, error, warning: false, suppressed, hidden, has_limits };
    let f = ListFilter::parse(":part :hidden Bolt");
    assert_eq!(f.commands, vec![FilterCommand::Part, FilterCommand::Hidden]);
    assert_eq!(f.text, "bolt");
    assert!(f.matches(&row(RowKind::Part, "Hex bolt <2>", true, false, false, false)));
    assert!(!f.matches(&row(RowKind::Part, "Hex bolt <2>", false, false, false, false)), "shown parts do not pass :hidden");
    assert!(!f.matches(&row(RowKind::Assembly, "Bolt kit <1>", true, false, false, false)), ":part excludes subassemblies");
    assert!(!f.wants_mate_features());
    // :mate :errors (combinable), :matelimits, relations count as mates.
    let f = ListFilter::parse(":mate :errors");
    assert!(f.matches(&row(RowKind::Mate, "Revolute 1", false, false, true, false)));
    assert!(!f.matches(&row(RowKind::Mate, "Revolute 2", false, false, false, false)));
    assert!(f.matches(&row(RowKind::Relation, "Gear 1", false, false, true, false)));
    assert!(!f.wants_instances());
    let f = ListFilter::parse(":matelimits");
    assert!(f.matches(&row(RowKind::Mate, "Slider 1", false, false, false, true)));
    assert!(!f.matches(&row(RowKind::Mate, "Slider 2", false, false, false, false)));
    // Plain text matches names case-insensitively; unknown colon words are text.
    let f = ListFilter::parse("PIN");
    assert!(f.matches(&row(RowKind::Part, "Pin <1>", false, false, false, false)));
    assert!(ListFilter::parse(":shown").matches(&row(RowKind::Part, "A", false, false, false, false)));
    assert!(ListFilter::parse(":suppressed").matches(&row(RowKind::Mate, "M", false, true, false, false)));
    assert_eq!(ListFilter::parse(":nonsense").text, ":nonsense");
}

#[test]
fn copy_paste_duplicates_instances_with_their_mates() {
    use super::ops::InstanceClipboard;
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), true),
        ],
        mates: vec![
            mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Fastened, conn(2, top, Inference::Centroid), conn(3, bottom, Inference::Centroid)),
        ],
        ..Default::default()
    };
    let clip = InstanceClipboard::copy(&asm, &[InstanceId(2), InstanceId(3)]);
    assert_eq!(clip.instances.len(), 2);
    assert_eq!(clip.mates.len(), 1, "only the mate between copied instances comes along");
    let ids = clip.paste(&mut asm, [0.1, 0.0, 0.0]);
    assert_eq!(ids.len(), 2);
    assert_eq!(asm.instances.len(), 5);
    let a = asm.instance(ids[0]).unwrap();
    let b = asm.instance(ids[1]).unwrap();
    assert_eq!(a.name, "Block <4>");
    assert_eq!(b.name, "Block <5>");
    assert!(!b.fixed, "pasted instances are free");
    assert!((a.placement.translation[0] - 0.1).abs() < 1e-12);
    let m = asm.mates.last().unwrap();
    assert_eq!(m.name, "Fastened 1");
    assert_eq!((m.a.instance, m.b.instance), (ids[0], ids[1]), "mate remapped to the copies");
    // The pasted pair solves like the original.
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok));
}

#[test]
fn rename_hide_others_and_unfix_all() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), true),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    assert!(asm.rename(Some(InstanceId(2)), None, "  Base  "));
    assert_eq!(asm.instance(InstanceId(2)).unwrap().name, "Base");
    assert!(!asm.rename(Some(InstanceId(2)), None, "   "), "empty names are ignored");
    assert!(asm.rename(None, Some(MateId(10)), "Stack"));
    assert_eq!(asm.mate(MateId(10)).unwrap().name, "Stack");
    asm.hide_other_instances(&[InstanceId(3)]);
    assert_eq!(asm.instances.iter().map(|i| i.hidden).collect::<Vec<_>>(), vec![true, true, false]);
    asm.set_all_hidden(false);
    assert!(asm.instances.iter().all(|i| !i.hidden));
    assert_eq!(asm.fixed_instances().len(), 2);
    assert_eq!(asm.unfix_all(), 2);
    assert!(asm.instances.iter().all(|i| !i.fixed));
    asm.set_mates_hidden(&[MateId(10)], true);
    assert!(asm.mate(MateId(10)).unwrap().hidden);
    // Deleting a group member keeps the group until its last member goes.
    asm.groups.push(Group { id: MateId(20), name: "Group 1".into(), instances: vec![InstanceId(2), InstanceId(3)], suppressed: false, patterns: Vec::new(), hidden: false, offsets_left_out: false });
    asm.remove_instance(InstanceId(3));
    assert_eq!(asm.groups.len(), 1);
    assert_eq!(asm.groups[0].instances, vec![InstanceId(2)]);
    asm.remove_instance(InstanceId(2));
    assert!(asm.groups.is_empty());
    // Live 1681: a group can hold a pattern; its copies are members, and the
    // group goes with its pattern when nothing else is left in it.
    asm.patterns.push(InstancePattern {
        id: MateId(30),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN), distance: ExprValue::new("25 mm"), count: 2, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(1)],
        generated: vec![PatternInstance { seed: InstanceId(1), index: 1, instance: InstanceId(1), mate: None, target: None, more_mates: Vec::new() }],
        suppressed: false,
        typed: Default::default(),
    });
    asm.groups.push(Group { id: MateId(21), name: "Group 1".into(), instances: vec![], suppressed: false, patterns: vec![MateId(30)], hidden: false, offsets_left_out: false });
    assert_eq!(asm.group_members(&asm.groups[0]), vec![InstanceId(1)]);
    asm.remove_mate(MateId(30));
    assert!(asm.groups.is_empty());
}

#[test]
fn inference_points_match_onshape() {
    use super::eval::inference_candidates;
    let f = doc_with(vec![block_studio(), plate_with_hole()]);
    let mut ev = AssemblyEvaluator::new();
    let units = UnitPrefs::default();
    let (bb, rb) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pb, rp) = body_of(&mut ev, &f.doc, f.studios[1]);
    // Planar face of a block: centroid, 4 corners and 4 edge midpoints, all normal to the face.
    let top = face_with(&rb, "CapEnd");
    let pts = inference_candidates(&rb.context, Some(&bb), &top, &units);
    assert_eq!(pts.len(), 9, "{:#?}", pts.iter().map(|p| p.frame.origin).collect::<Vec<_>>());
    assert!(pts.iter().all(|p| (p.frame.z() - DVec3::Z).length() < 1e-9), "Z normal to the top face");
    assert!(pts.iter().any(|p| p.frame.origin.distance(DVec3::new(0.02, 0.01, 0.01)) < 1e-9), "centroid");
    assert!(pts.iter().any(|p| p.frame.origin.distance(DVec3::new(0.04, 0.02, 0.01)) < 1e-9), "corner");
    assert!(pts.iter().any(|p| p.frame.origin.distance(DVec3::new(0.02, 0.0, 0.01)) < 1e-9), "edge midpoint");
    // The bottom face points down.
    let bottom = face_with(&rb, "CapStart");
    let pts = inference_candidates(&rb.context, Some(&bb), &bottom, &units);
    assert!(pts.iter().all(|p| (p.frame.z() + DVec3::Z).length() < 1e-9));
    // Plate with a centered hole: the hole center (here also the centroid) is
    // offered once; the circle's seam vertex is not a point.
    let ptop = face_with(&rp, "CapEnd");
    let pts = inference_candidates(&rp.context, Some(&pb), &ptop, &units);
    assert_eq!(pts.len(), 9, "{:#?}", pts.iter().map(|p| p.frame.origin).collect::<Vec<_>>());
    assert!(pts.iter().filter(|p| p.frame.origin.truncate().length() < 1e-9).count() == 1, "hole center coincides with the centroid");
    // Cylindrical face: axis points at both ends and the middle, Z along the axis.
    let hole = cylinder_face(&rp);
    let pts = inference_candidates(&rp.context, Some(&pb), &hole, &units);
    let mut zs: Vec<f64> = pts.iter().map(|p| p.frame.origin.z).collect();
    zs.sort_by(f64::total_cmp);
    assert_eq!(zs.len(), 3);
    assert!((zs[0]).abs() < 1e-9 && (zs[1] - 0.005).abs() < 1e-9 && (zs[2] - 0.01).abs() < 1e-9, "{zs:?}");
    assert!(pts.iter().all(|p| p.frame.origin.truncate().length() < 1e-9 && p.frame.z().cross(DVec3::Z).length() < 1e-9));
    // Circular edge: its center only.
    let b = &rp.context.bodies[0];
    let circle = b
        .edges
        .iter()
        .enumerate()
        .find(|(i, _)| b.shape.sub_shape(noshape_kernel::ShapeType::Edge, *i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|inf| matches!(inf.curve, noshape_kernel::Curve::Circle { .. })))
        .map(|(_, n)| Reference::Edge((**n).clone()))
        .unwrap();
    assert_eq!(inference_candidates(&rp.context, Some(&pb), &circle, &units).len(), 1);
    // Linear edge: midpoint and both ends, Z along the edge.
    let line = b
        .edges
        .iter()
        .enumerate()
        .find(|(i, _)| b.shape.sub_shape(noshape_kernel::ShapeType::Edge, *i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|inf| matches!(inf.curve, noshape_kernel::Curve::Line { .. })))
        .map(|(_, n)| Reference::Edge((**n).clone()))
        .unwrap();
    let pts = inference_candidates(&rp.context, Some(&pb), &line, &units);
    assert_eq!(pts.len(), 3);
    let dir = (pts[1].frame.origin - pts[2].frame.origin).normalize();
    assert!(pts.iter().all(|p| p.frame.z().cross(dir).length() < 1e-9), "Z along the edge");
    // A connector picked from these points resolves to the same frame in the assembly.
    let asm = Assembly { instances: vec![part_instance(1, "Plate <1>", f.studios[1], pb, DVec3::new(0.1, 0.0, 0.0), true)], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let p = &inference_candidates(&rp.context, Some(&rp.context.bodies[0].id), &ptop, &units)[3];
    let w = res.connector_world(&p.connector(&[InstanceId(1)]), &units).unwrap();
    assert!(w.origin.distance(p.frame.origin + DVec3::new(0.1, 0.0, 0.0)) < 1e-9 && (w.z() - p.frame.z()).length() < 1e-9);
}

#[test]
fn inertia_moves_to_a_reference_frame() {
    use super::solver::Frame;
    // A 2 kg point-like body at (1, 2, 0) with no inertia of its own: about
    // the origin Ixx = m·y² = 8, Iyy = m·x² = 2, Izz = m·(x²+y²) = 10, Ixy = −m·x·y = −4.
    let i = analysis::inertia_about_frame(glam::DMat3::ZERO, 2.0, DVec3::new(1.0, 2.0, 0.0), &Frame { origin: DVec3::ZERO, rotation: DQuat::IDENTITY });
    assert!((i.x_axis.x - 8.0).abs() < 1e-12 && (i.y_axis.y - 2.0).abs() < 1e-12 && (i.z_axis.z - 10.0).abs() < 1e-12 && (i.y_axis.x + 4.0).abs() < 1e-12, "{i:?}");
    // A frame turned 90° about Z swaps the x and y moments.
    let j = analysis::inertia_about_frame(glam::DMat3::ZERO, 2.0, DVec3::new(1.0, 2.0, 0.0), &Frame { origin: DVec3::ZERO, rotation: DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2) });
    assert!((j.x_axis.x - 2.0).abs() < 1e-9 && (j.y_axis.y - 8.0).abs() < 1e-9, "{j:?}");
}

#[test]
fn face_section_properties_like_live() {
    // Live (behaviours "Face tab"): the 40×20 face of a 40×20×10 block gives
    // 800 mm², 120 mm, Lxx 26666.667, Lyy 106666.667, Lzz 133333.333 mm⁴.
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.05), false)], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let top = face_with(&r, "CapEnd");
    let s = analysis::face_section_properties(&res, &[(vec![InstanceId(1)], top.clone())], None).unwrap();
    let mm4 = 1e-12;
    assert!((s.area - 8e-4).abs() < 1e-10 && (s.perimeter - 0.12).abs() < 1e-9, "{s:?}");
    let mut m = [s.moments[0][0] / mm4, s.moments[1][1] / mm4];
    m.sort_by(f64::total_cmp);
    // Exact, as live's three decimals (qa FACE-MOMENT-DIGITS: the f32 mesh read 26666.664 / 106666.657).
    let near = |x: f64, want: f64| (x - want).abs() < 5e-4;
    assert!(near(m[0], 26666.667) && near(m[1], 106666.667), "{m:?}");
    // Lxy exactly 0, as live (qa FACE-MOMENT-LXY-ZERO: the app read -7.941e-11).
    assert!(near(s.polar / mm4, 133333.333) && s.moments[0][1] == 0.0, "{} {}", s.polar / mm4, s.moments[0][1] / mm4);
    assert!((s.centroid - DVec3::new(0.02, 0.01, 0.01)).length() < 1e-9);
    // About a connector on the corner (40, 20, 10) in world axes (live mc1-mc3): the parallel axis values, the product
    // +A·dx·dy; area and perimeter unchanged.
    let corner = super::solver::Frame::new(DVec3::new(0.04, 0.02, 0.01), glam::DQuat::IDENTITY);
    let c = analysis::face_section_properties(&res, &[(vec![InstanceId(1)], top.clone())], Some(&corner)).unwrap();
    let got = [c.moments[0][0], c.moments[0][1], c.moments[1][0], c.moments[1][1], c.polar].map(|v| v / mm4);
    for (g, want) in got.iter().zip([106666.667, 160000.0, 160000.0, 426666.667, 533333.333]) {
        assert!(near(*g, want), "{got:?}");
    }
    assert_eq!((c.area, c.perimeter), (s.area, s.perimeter));
    // The same face of the raised block is parallel but not coplanar: no values.
    assert!(analysis::face_section_properties(&res, &[(vec![InstanceId(1)], top.clone()), (vec![InstanceId(2)], top)], None).is_none());
}

#[test]
fn torus_face_inferences_lie_on_the_axis() {
    use super::eval::inference_candidates;
    // A fillet ring (pin with a 2 mm fillet on its top edge): one point, on the pin's axis at the height of the round's
    // middle, Z up (live2 hm1227-asm-mc-ring-far: a hole's rim rounded 6 mm, 18.243 of 20 mm), never sideways.
    let filleted = with_feature(pin_studio(), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let f = doc_with(vec![filleted]);
    let mut ev = AssemblyEvaluator::new();
    let (pin, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let torus = face_of_kind(&r, |s| matches!(s, noshape_kernel::Surface::Torus { .. }));
    let pts = inference_candidates(&r.context, Some(&pin), &torus, &UnitPrefs::default());
    let show = || pts.iter().map(|p| (p.frame.origin * 1e3, p.frame.z())).collect::<Vec<_>>();
    assert_eq!(pts.len(), 1, "{:#?}", show());
    let middle = DVec3::Z * (0.028 + 0.002 * std::f64::consts::FRAC_1_SQRT_2);
    assert!(pts[0].frame.origin.distance(middle) < 1e-6 && pts[0].frame.z().dot(DVec3::Z) > 1.0 - 1e-9, "{:#?}", show());
}

/// Live mate-turn-tie-1222 (REST mateConnectorCS): a fillet's mid-axis connector takes X from the world X across its
/// axis, along x the world Y, as the axis of an extruded cylinder does.
#[test]
fn a_fillet_along_x_takes_the_world_y_as_its_x() {
    let filleted = with_feature(block_studio(), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_with(r, "CapEnd")));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let f = doc_with(vec![filleted]);
    let mut ev = AssemblyEvaluator::new();
    let (block, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    for (along, want) in [(DVec3::X, DVec3::Y), (DVec3::Y, DVec3::X)] {
        let face = face_of_kind(&r, |s| matches!(s, noshape_kernel::Surface::Cylinder { axis, .. } if axis.normalize().dot(along).abs() > 1.0 - 1e-9));
        let on = Reference::Implicit { on: Box::new(face), inference: Inference::MidAxis };
        let c = super::eval::resolve_connector_in(&r.context, Some(&block), &on, &UnitPrefs::default()).expect("the fillet's connector");
        assert!(c.z().dot(along).abs() > 1.0 - 1e-9 && c.x().dot(want) > 1.0 - 1e-9, "along {along}: z {:?} x {:?}", c.z(), c.x());
    }
}

/// Live probe-mcq (11-27): on a fit spline's extruded side (a B-spline face) the connector snaps to its edges' ends and
/// midpoints, Z along the edge (a corner is its straight side's point, POINT), never the face's centroid.
#[test]
fn spline_face_inferences_are_its_edges_points() {
    use super::eval::inference_candidates;
    let mut sk = noshape_sketch::Sketch::new();
    let spline = sk.add_fit_spline(&[DVec2::new(0.04, 0.0), DVec2::new(0.052, 0.015), DVec2::new(0.04, 0.03)]).unwrap();
    let (a, b) = sk.endpoints(spline).unwrap();
    let (c, d) = (sk.add_point(DVec2::new(0.0, 0.03)), sk.add_point(DVec2::ZERO));
    for (p, q) in [(b, c), (c, d), (d, a)] {
        sk.add_line_between(p, q).unwrap();
    }
    let f = doc_with(vec![extruded_studio(sk, "20 mm", true)]);
    let mut ev = AssemblyEvaluator::new();
    let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let side = face_of_kind(&r, |s| matches!(s, noshape_kernel::Surface::BSpline { .. } | noshape_kernel::Surface::Bezier { .. } | noshape_kernel::Surface::Extrusion { .. }));
    let pts = inference_candidates(&r.context, Some(&part), &side, &UnitPrefs::default());
    let show = || pts.iter().map(|p| (p.reference.clone(), p.frame.origin * 1e3, p.frame.z())).collect::<Vec<_>>();
    assert!(pts.iter().all(|p| !matches!(&p.reference, Reference::Implicit { inference: Inference::Centroid, .. })), "{:#?}", show());
    let end = pts.iter().find(|p| p.frame.origin.distance(DVec3::new(0.04, 0.03, 0.0)) < 1e-7).unwrap_or_else(|| panic!("the spline's end: {:#?}", show()));
    // Live asm-mc-on-spline-face: "Edge of Part 1 <1>", the straight side's point, Z up that side.
    assert!(matches!(&end.reference, Reference::Implicit { inference: Inference::Vertex | Inference::VertexEnd, on } if matches!(**on, Reference::Edge(_))), "{:#?}", show());
    assert!(end.frame.z().dot(DVec3::Z) > 1.0 - 1e-6, "{:#?}", end.frame.z());
    // And as the spline's end, which a pointer nearer the spline takes: Z along the tangent, X the part's X off it
    // (live mated-frame-turn-1129: (0.6402, 0.7682, 0); asm-spline-fastened-block-to-spline-face's Fastened turns it to +z).
    let corner: Vec<_> = pts.iter().filter(|p| p.frame.origin.distance(end.frame.origin) < 1e-7).collect();
    assert_eq!(corner.len(), 2, "the corner as each edge's end: {:#?}", show());
    assert!(corner[1].frame.z().dot(DVec3::new(-0.768, 0.64, 0.0)) > 0.99 && corner[1].frame.x().dot(DVec3::new(0.64, 0.768, 0.0)) > 0.99, "z {:?} x {:?}", corner[1].frame.z(), corner[1].frame.x());
    // Live rq-1128 (spline-fillet-asm Part 1, a click near the top corner): the same vertical edge's other end, Z into
    // the edge (down), X +x.
    let top = pts.iter().find(|p| p.frame.origin.distance(DVec3::new(0.04, 0.03, 0.02)) < 1e-7).unwrap_or_else(|| panic!("the top corner: {:#?}", show()));
    assert!(matches!(&top.reference, Reference::Implicit { inference: Inference::Vertex | Inference::VertexEnd, on } if matches!(**on, Reference::Edge(_))), "{:#?}", show());
    assert!(top.frame.z().dot(-DVec3::Z) > 1.0 - 1e-6 && top.frame.x().dot(DVec3::X) > 1.0 - 1e-6, "z {:?} x {:?}", top.frame.z(), top.frame.x());
    // Edge midpoints run as the spline was drawn, the top one too (live2 hm1227-asm-mc-spline-sides).
    for (z, y) in [(0.0, 1.0), (0.02, 1.0)] {
        let mid = pts.iter().find(|p| (p.frame.origin - DVec3::new(0.052, 0.015, z)).length() < 2e-4).unwrap_or_else(|| panic!("the midpoint at z {z}: {:#?}", show()));
        assert!(mid.frame.z().dot(DVec3::Y * y) > 1.0 - 1e-6, "z {z}: {:#?}", mid.frame.z());
    }
    // Live asm-import-step-fastened-top-to-spline-face (s17): the spline's end at (40, 30, 0), Z along its tangent, X the
    // part's X off it (mated-frame-turn-1129: (0.6402, 0.7682, 0), which the Fastened turns MINUS_Y to +z).
    let b = &r.context.bodies[0];
    let bottom = (0..b.edges.len())
        .find(|&i| b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|n| !matches!(n.curve, noshape_kernel::Curve::Line { .. }) && n.start.z.abs() < 1e-9 && n.end.z.abs() < 1e-9))
        .map(|i| Reference::Edge((*b.edges[i]).clone()))
        .expect("the spline's bottom edge");
    let ends = inference_candidates(&r.context, Some(&part), &bottom, &UnitPrefs::default());
    let show = || ends.iter().map(|p| (p.frame.origin * 1e3, p.frame.z(), p.frame.x())).collect::<Vec<_>>();
    let end = ends.iter().find(|p| p.frame.origin.distance(DVec3::new(0.04, 0.03, 0.0)) < 1e-7).unwrap_or_else(|| panic!("{:#?}", show()));
    assert!(end.frame.z().dot(DVec3::new(-0.768, 0.64, 0.0)).abs() > 0.99, "{:#?}", show());
    assert!(end.frame.x().dot(DVec3::new(0.64, 0.768, 0.0)) > 0.99, "{:#?}", show());
    // Live asm-spline-fastened-block-to-spline-edge-ok: a point along it (its tip (52, 15, 0)) takes Z along the
    // tangent, +y, and X the part's X, +x.
    let tip = Reference::Implicit { on: Box::new(bottom.clone()), inference: Inference::Midpoint };
    for align in [None, Some(&bottom)] {
        let f = super::eval::resolve_connector_aligned(&r.context, Some(&part), &tip, align, &UnitPrefs::default()).expect("the tip's connector");
        assert!((f.origin - DVec3::new(0.052, 0.015, 0.0)).length() < 2e-4, "{:?}", f.origin * 1e3);
        assert!(f.z().dot(DVec3::Y).abs() > 1.0 - 1e-6 && f.x().dot(DVec3::X) > 1.0 - 1e-6, "align {}: z {:?} x {:?}", align.is_some(), f.z(), f.x());
    }
}

/// 40 x 30 mm, 20 mm high, two sides bulging along splines: the front drawn (0, 0) to (40, 0), the right (40, 30) to
/// (40, 0) (live2 hm1227-asm-mc-spline-sides).
fn spline_sides(set: impl FnOnce(&mut crate::partstudio::Feature)) -> PartStudio {
    let mut sk = noshape_sketch::Sketch::new();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    sk.add_fit_spline(&[mm(0.0, 0.0), mm(20.0, -10.0), mm(40.0, 0.0)]).unwrap();
    sk.add_fit_spline(&[mm(40.0, 30.0), mm(52.0, 15.0), mm(40.0, 0.0)]).unwrap();
    let (a, b, c) = (sk.add_point(mm(40.0, 30.0)), sk.add_point(mm(0.0, 30.0)), sk.add_point(DVec2::ZERO));
    sk.add_line_between(a, b).unwrap();
    sk.add_line_between(b, c).unwrap();
    let mut ps = extruded_studio(sk, "20 mm", true);
    set(ps.features.last_mut().unwrap());
    ps
}

/// Edges of the first body by their middles (mm), in that order.
fn edges_at(r: &crate::regen::RegenResult, middles: &[[f64; 3]]) -> Vec<Reference> {
    let b = &r.context.bodies[0];
    let middle = |i: usize| {
        let e = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).unwrap();
        let n = e.edge_info().unwrap();
        e.point_at((n.first_param + n.last_param) * 0.5).unwrap() * 1e3
    };
    let at = |m: &[f64; 3]| (0..b.edges.len()).min_by(|&i, &j| middle(i).distance(DVec3::from(*m)).total_cmp(&middle(j).distance(DVec3::from(*m)))).unwrap();
    middles.iter().map(|m| Reference::Edge((*b.edges[at(m)]).clone())).collect()
}

/// Live2 hm1227-asm-mc-spline-sides, -far: away from an edge's middle or end the connector takes the middle of the side's
/// first edge, the one on the sketch's plane or, once an edge was rounded, the one before the last rounded one,
/// counterclockwise from outside; Z runs as the edge itself does.
#[test]
fn a_connector_on_a_spline_side_takes_its_first_edge() {
    use super::eval::{inference_candidates, resolve_connector_aligned};
    let plain = || spline_sides(|_| ());
    let round = |ps: PartStudio, kind: &str, edges: &[[f64; 3]]| {
        with_feature(ps, kind, |f, r| {
            f.params.set("entities", ParamValue::Query(edges_at(r, edges)));
            f.params.set(if kind == "fillet" { "radius" } else { "width" }, ParamValue::Expr(ExprValue::new("2 mm")));
        })
    };
    let rim = |z: f64| [[20.0, -10.0, z], [52.0, 15.0, z], [20.0, 30.0, z], [0.0, 15.0, z]];
    let (top, bottom) = (rim(20.0), rim(0.0));
    let both = |a: &[[f64; 3]], b: &[[f64; 3]]| [a, b].concat();
    let (x, down, back) = (DVec3::X, -DVec3::Z, -DVec3::Y);
    let (on_plane, right_plain) = (([20.0, -10.0, 0.0], x), ([52.0, 15.0, 0.0], back));
    let cases = [
        ("plain", plain(), on_plane, right_plain),
        ("top", round(plain(), "fillet", &top), ([40.0, 0.0, 9.0], down), ([40.0, 30.0, 9.0], down)),
        ("bottom", round(plain(), "fillet", &bottom), ([0.0, 0.0, 11.0], down), ([40.0, 0.0, 11.0], down)),
        ("upright", round(plain(), "fillet", &[[0.0, 0.0, 10.0]]), ([20.63, -9.98, 20.0], x), right_plain),
        ("chamfer", round(plain(), "chamfer", &top), ([40.0, 0.0, 9.0], down), ([40.0, 30.0, 9.0], down)),
        ("down", spline_sides(|f| f.params.set("oppositeDirection", ParamValue::Bool(true))), on_plane, right_plain),
        ("symmetric", spline_sides(|f| f.params.set("symmetric", ParamValue::Bool(true))), ([20.0, -10.0, -10.0], x), ([52.0, 15.0, -10.0], back)),
        ("top, bottom", round(plain(), "fillet", &both(&top, &bottom)), ([0.0, 0.0, 10.0], down), ([40.0, 0.0, 10.0], down)),
        ("bottom, top", round(plain(), "fillet", &both(&bottom, &top)), ([40.0, 0.0, 10.0], down), ([40.0, 30.0, 10.0], down)),
        ("top then bottom", round(round(plain(), "fillet", &top), "fillet", &bottom), ([0.0, 0.0, 10.0], down), ([40.0, 0.0, 10.0], down)),
        ("bottom then top", round(round(plain(), "fillet", &bottom), "fillet", &top), ([40.0, 0.0, 10.0], down), ([40.0, 30.0, 10.0], down)),
    ];
    let mut wrong = Vec::new();
    for (name, ps, front, right) in cases {
        let f = doc_with(vec![ps]);
        let mut ev = AssemblyEvaluator::new();
        let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
        let b = &r.context.bodies[0];
        for (side, outward, (at, z)) in [("front", -DVec3::Y, front), ("right", DVec3::X, right)] {
            let face = (0..b.faces.len())
                .filter(|&i| matches!(b.faces[i].root(), crate::reference::TopoName::Face { role: crate::reference::Role::Side(_), .. }))
                .find(|&i| {
                    let s = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
                    !matches!(s.face_surface(), Ok(noshape_kernel::Surface::Plane(_))) && s.centroid().and_then(|c| s.normal_at_point(c)).unwrap().dot(outward) > 0.9
                })
                .unwrap_or_else(|| panic!("{name}: no {side} side"));
            let pts = inference_candidates(&r.context, Some(&part), &Reference::Face((*b.faces[face]).clone()), &UnitPrefs::default());
            let got = &pts[0].frame;
            if (got.origin * 1e3).distance(DVec3::from(at)) > 0.3 || got.z().dot(z) < 0.99 {
                let all: Vec<_> = pts.iter().map(|p| format!("{:.2}", p.frame.origin * 1e3)).collect();
                wrong.push(format!("{name}, {side}: {:.2} Z {:.2}, not {at:?} Z {z}; of {all:?}", got.origin * 1e3, got.z()));
            }
            let upright = pts.iter().find(|p| matches!(&p.reference, Reference::Implicit { inference: Inference::Midpoint, .. }) && p.frame.z().z.abs() > 0.99);
            let up = if name == "down" { 1.0 } else { -1.0 };
            if upright.is_some_and(|p| p.frame.z().z * up < 0.99) {
                wrong.push(format!("{name}, {side}: an upright runs away from the sketch"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");

    // Live2 -far, -far2, two takes (29 px to a mm up): the same edge wherever the pointer is, beside the other upright
    // too, unless a middle or an end is close.
    let f = doc_with(vec![round(plain(), "fillet", &top)]);
    let mut ev = AssemblyEvaluator::new();
    let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let b = &r.context.bodies[0];
    let far = edges_at(&r, &[[40.0, 30.0, 9.0]]).remove(0);
    let side = (0..b.faces.len())
        .map(|i| Reference::Face((*b.faces[i]).clone()))
        .find(|n| inference_candidates(&r.context, Some(&part), n, &UnitPrefs::default()).first().is_some_and(|p| p.reference == Reference::Implicit { on: Box::new(far.clone()), inference: Inference::Midpoint }))
        .expect("the right side");
    let pts = inference_candidates(&r.context, Some(&part), &side, &UnitPrefs::default());
    let on_screen = |p: DVec3| DVec2::new((p.x + p.y) * std::f64::consts::FRAC_1_SQRT_2, (p.x - p.y) * 0.408 - p.z * 0.816) * 35900.0;
    let s = super::inference::OnScreen { on: &side, points: pts.iter().map(|p| (&p.reference, Some(on_screen(p.frame.origin)))).collect() };
    let first = [40.0, 30.0, 9.0];
    for (at, want) in [
        ([52.0, 15.0, 9.0], first),
        ([52.0, 15.0, 11.0], first),
        ([44.5, 3.0, 9.0], first),
        ([49.5, 8.5, 9.0], first),
        ([44.5, 3.0, 16.5], first),
        ([44.5, 3.0, 1.5], first),
        ([52.0, 15.0, 16.5], [52.0, 15.0, 18.0]),
        ([52.0, 15.0, 1.5], [52.0, 15.0, 0.0]),
    ] {
        let got = super::inference::choose(&s, on_screen(DVec3::from(at) * 1e-3), false).map(|i| pts[i].frame.origin * 1e3);
        assert!(got.is_some_and(|p| p.distance(DVec3::from(want)) < 0.2), "at {at:?}: {got:?}, not {want:?}");
    }
    // Live asm-spline-fastened-block-to-spline-face-ok, -flip-on-spline-face-ok (12.3 px to a mm): one move onto the side
    // and a click takes the spline's bottom end, 37 px off, Z along its tangent.
    let in_take = |p: DVec3| DVec2::new(p.x * 0.866 + p.y * 0.5, p.x * 0.25 - p.y * 0.433 - p.z * 0.866) * 12312.0;
    let s = super::inference::OnScreen { on: &side, points: pts.iter().map(|p| (&p.reference, Some(in_take(p.frame.origin)))).collect() };
    let got = super::inference::choose(&s, in_take(DVec3::new(0.052, 0.015, 0.01)), true).map(|i| &pts[i].frame).expect("a point");
    assert!((got.origin * 1e3).distance(DVec3::new(40.0, 30.0, 0.0)) < 0.01 && got.z().dot(DVec3::new(-0.768, 0.64, 0.0)).abs() > 0.99, "{:?} Z {:?}", got.origin * 1e3, got.z());
    // A connector saved with the face alone keeps going round with the side's loop: up this edge.
    let on = Reference::Implicit { on: Box::new(far), inference: Inference::Midpoint };
    let z = |align: &Reference| resolve_connector_aligned(&r.context, Some(&part), &on, Some(align), &UnitPrefs::default()).expect("the connector").z();
    assert!(z(&side).z > 0.999 && z(pts[0].align.as_ref().expect("its alignment")).z < -0.999, "saved {}, new {}", z(&side), z(pts[0].align.as_ref().unwrap()));
}

/// Live2 hm1227-ps-mc-near, -topnear: a Part Studio's Mate connector picked at a point of a spline side is the one its
/// preview shows, Z along the edge and not the side's normal.
#[test]
fn a_part_studios_connector_on_a_spline_side_is_its_previews() {
    use super::eval::inference_candidates;
    use crate::partstudio::ConnectorOrigin;
    let rounded = with_feature(spline_sides(|_| ()), "fillet", |f, r| {
        f.params.set("entities", ParamValue::Query(edges_at(r, &[[20.0, -10.0, 20.0], [52.0, 15.0, 20.0], [20.0, 30.0, 20.0], [0.0, 15.0, 20.0]])));
        f.params.set("radius", ParamValue::Expr(ExprValue::new("2 mm")));
    });
    let mut wrong = Vec::new();
    for (name, ps, at, z) in [("plain", spline_sides(|_| ()), [52.0, 15.0, 0.0], -DVec3::Y), ("top rounded", rounded, [40.0, 30.0, 9.0], -DVec3::Z)] {
        let f = doc_with(vec![ps.clone()]);
        let mut ev = AssemblyEvaluator::new();
        let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
        let b = &r.context.bodies[0];
        let side = Reference::Face((*b.faces[(0..b.faces.len())
            .find(|&i| {
                let s = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
                !matches!(s.face_surface(), Ok(noshape_kernel::Surface::Plane(_)))
                    && matches!(b.faces[i].root(), crate::reference::TopoName::Face { role: crate::reference::Role::Side(_), .. })
                    && s.centroid().and_then(|c| s.normal_at_point(c)).unwrap().x > 0.9
            })
            .expect("the right side")])
            .clone());
        let pts = inference_candidates(&r.context, Some(&part), &side, &UnitPrefs::default());
        assert!(pts[0].frame.origin.distance(DVec3::from(at) * 1e-3) < 3e-4 && pts[0].frame.z().dot(z) > 0.99, "{name}: {:?}", pts[0].frame);
        assert!(pts.len() > 8, "{name}: the middles and ends of four edges");
        for p in &pts {
            let made = with_feature(ps.clone(), "mateConnector", |f, _| {
                ConnectorOrigin::inferred(&p.reference, p.align.as_ref()).apply(&mut f.params);
                f.params.set("ownerPart", ParamValue::Query(vec![Reference::Body(part.clone())]));
            });
            let r = Regenerator::new().regenerate(&made, &ConfigValues::default(), &UnitPrefs::default(), &RegenOptions::default());
            let c = r.context.connectors.last().unwrap_or_else(|| panic!("{name}: no connector: {:?}", r.display.features));
            if c.origin.distance(p.frame.origin) > 1e-7 || c.z.dot(p.frame.z()) < 1.0 - 1e-6 || c.x.dot(p.frame.x()) < 1.0 - 1e-6 {
                wrong.push(format!("{name}, {:.2} Z {:.2} X {:.2}: made {:.2} Z {:.2} X {:.2}", p.frame.origin * 1e3, p.frame.z(), p.frame.x(), c.origin * 1e3, c.z, c.x));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live mated-frame-turn-1129 (the connector of asm-import-step-fastened-top-to-spline-face-ok's Part 1 POINT at
/// (40, 30, 0)) and edge-pick-connectors-1129 (the arcs' X toward their centres at 45°): a curve's connector takes the
/// part's X off its tangent, wherever it bends (live's (0.6402, 0.7682, 0); the Fastened's x (0, 0, 1) is that frame
/// turned MINUS_Y).
#[test]
fn a_bent_spline_end_connector_takes_the_parts_x_off_its_tangent() {
    use super::eval::inference_candidates;
    let mut sk = noshape_sketch::Sketch::new();
    let spline = sk.add_fit_spline(&[DVec2::new(0.04, 0.0), DVec2::new(0.052, 0.015), DVec2::new(0.04, 0.03)]).unwrap();
    sk.set_fit_spline_end_derivatives(spline, DVec2::new(0.03, 0.03), DVec2::new(-0.03, 0.03)).unwrap();
    let (a, b) = sk.endpoints(spline).unwrap();
    let (c, d) = (sk.add_point(DVec2::new(0.0, 0.03)), sk.add_point(DVec2::ZERO));
    for (p, q) in [(b, c), (c, d), (d, a)] {
        sk.add_line_between(p, q).unwrap();
    }
    let f = doc_with(vec![extruded_studio(sk, "20 mm", true)]);
    let mut ev = AssemblyEvaluator::new();
    let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let b = &r.context.bodies[0];
    let bottom = (0..b.edges.len())
        .find(|&i| b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|n| !matches!(n.curve, noshape_kernel::Curve::Line { .. }) && n.start.z.abs() < 1e-9 && n.end.z.abs() < 1e-9))
        .map(|i| Reference::Edge((*b.edges[i]).clone()))
        .expect("the spline's bottom edge");
    let ends = inference_candidates(&r.context, Some(&part), &bottom, &UnitPrefs::default());
    let show = || ends.iter().map(|p| (p.frame.origin * 1e3, p.frame.z(), p.frame.x())).collect::<Vec<_>>();
    let end = ends.iter().find(|p| p.frame.origin.distance(DVec3::new(0.04, 0.03, 0.0)) < 1e-7).unwrap_or_else(|| panic!("{:#?}", show()));
    // Its end runs along (-1, 1) and bends toward (1, 1); X is the part's X off that tangent, (1, 1), not away from the bend.
    assert!(end.frame.x().dot(DVec3::new(1.0, 1.0, 0.0).normalize()) > 1.0 - 1e-4, "{:#?}", show());
}

/// Live edge-pick-connectors-1129 (e4): a rounded corner's arc picked as an edge: its midpoint, Z along the arc, X the
/// part's X off it, toward the centre here, (0.7071, 0.7071, 0), not away from it.
#[test]
fn an_arc_edges_midpoint_connector_takes_the_parts_x_off_its_tangent() {
    let mut sk = noshape_sketch::Sketch::new();
    let arc = sk.add_arc(DVec2::new(0.004, 0.004), DVec2::new(0.0, 0.004), DVec2::new(0.004, 0.0));
    let (a, b) = sk.endpoints(arc).unwrap();
    let corners = [sk.add_point(DVec2::new(0.03, 0.0)), sk.add_point(DVec2::new(0.03, 0.03)), sk.add_point(DVec2::new(0.0, 0.03))];
    for (p, q) in [(b, corners[0]), (corners[0], corners[1]), (corners[1], corners[2]), (corners[2], a)] {
        sk.add_line_between(p, q).unwrap();
    }
    let f = doc_with(vec![extruded_studio(sk, "20 mm", true)]);
    let mut ev = AssemblyEvaluator::new();
    let (part, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let body = &r.context.bodies[0];
    let top_arc = (0..body.edges.len())
        .find(|&i| body.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|n| matches!(n.curve, noshape_kernel::Curve::Circle { .. }) && (n.start.z - 0.02).abs() < 1e-9))
        .map(|i| Reference::Edge((*body.edges[i]).clone()))
        .expect("the top arc");
    let mid = Reference::Implicit { on: Box::new(top_arc), inference: Inference::Midpoint };
    let f = super::eval::resolve_connector_aligned(&r.context, Some(&part), &mid, None, &UnitPrefs::default()).expect("the arc's connector");
    let h = std::f64::consts::FRAC_1_SQRT_2;
    assert!((f.origin - DVec3::new(0.004 - 0.004 * h, 0.004 - 0.004 * h, 0.02)).length() < 1e-7, "{:?}", f.origin * 1e3);
    assert!(f.z().dot(DVec3::new(h, -h, 0.0)).abs() > 1.0 - 1e-6 && f.x().dot(DVec3::new(h, h, 0.0)) > 1.0 - 1e-6, "z {:?} x {:?}", f.z(), f.x());
}

#[test]
fn mate_reset_and_apply_limit_position() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut m = mate(10, MateType::Slider, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid));
    // Live's sense (oracle_asm S1): B above A reads negative.
    m.limits = vec![("z".into(), Limits { min: Some(ExprValue::new("-20 mm")), max: Some(ExprValue::new("0 mm")) })];
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.025), false)],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    // Apply limit position > Min Z: the slider value goes to -20 mm (20 mm up).
    let mut v = res.solved.mate_values[&MateId(10)];
    v[3] = -0.02;
    let s = res.prepared.solve(&SolveOptions { locks: vec![(MateId(10), v)], ..Default::default() });
    assert!((s.placement(InstanceId(2)).unwrap().translation[2] - 0.03).abs() < 1e-6);
    // Reset: back to the home position (value 0, faces touching).
    let s = res.prepared.solve(&SolveOptions { locks: vec![(MateId(10), [0.0; 4])], ..Default::default() });
    assert!((s.placement(InstanceId(2)).unwrap().translation[2] - 0.01).abs() < 1e-6);
}

#[test]
fn mate_rotation_offset_about_any_axis() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut m = mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid));
    m.rotation = Some(ExprValue::new("90 deg"));
    let mk = |m: Mate| Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.03), false)],
        mates: vec![m],
        ..Default::default()
    };
    let rot = |res: &eval::AssemblyResult| {
        let [x, y, z, w] = res.solved.placement(InstanceId(2)).unwrap().rotation;
        DQuat::from_xyzw(x, y, z, w)
    };
    // A new Fastened mate rotates about X (live, qa5 MT6); about Z the block
    // turns in the face plane, its Z stays up.
    assert_eq!(m.rotation_axis, 0);
    m.rotation_axis = 2;
    let res = ev.evaluate(&f.doc, &mk(m.clone()), &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    assert!((rot(&res) * DVec3::Z - DVec3::Z).length() < 1e-6);
    // About X: the block's Z axis tips into the face plane.
    m.rotation_axis = 0;
    let res = ev.evaluate(&f.doc, &mk(m), &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert!((rot(&res) * DVec3::Z).z.abs() < 1e-6, "{:?}", rot(&res) * DVec3::Z);
    // Picked moving block first, 45° about X: it turns +45° about world X (live asm-fastened-rotate-x-45-offset-ok s17,
    // ASM-MATE-ROTATION-SIGN), not the inverse.
    let mut m = mate(11, MateType::Fastened, conn(2, bottom, Inference::Centroid), conn(1, top, Inference::Centroid));
    m.rotation = Some(ExprValue::new("45 deg"));
    let res = ev.evaluate(&f.doc, &mk(m), &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let y = rot(&res) * DVec3::Y;
    assert!((y - DVec3::new(0.0, 0.5f64.sqrt(), 0.5f64.sqrt())).length() < 1e-6, "{y:?}");
}

#[test]
fn move_to_new_subassembly_and_dissolve_keep_positions() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![
            mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Revolute, conn(2, top, Inference::Centroid), conn(3, bottom, Inference::Centroid)),
        ],
        ..Default::default()
    };
    let world = |res: &eval::AssemblyResult| -> Vec<DVec3> {
        let mut v: Vec<DVec3> = res.occurrences.iter().map(|o| o.transform.transform_point3(DVec3::new(0.01, 0.005, 0.0))).collect();
        v.sort_by(|a, b| a.z.total_cmp(&b.z));
        v
    };
    let before = world(&ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None));
    let mut parent = asm.clone();
    let sub_tab = f.doc.add_tab("Assembly 2", TabContent::Assembly(Box::default()));
    let (sub, sub_id) = parent.move_to_new_subassembly(&[InstanceId(2), InstanceId(3)], sub_tab, "Assembly 2");
    assert_eq!(parent.instances.len(), 2);
    assert_eq!(parent.instance(sub_id).unwrap().name, "Assembly 2 <1>");
    assert_eq!(sub.instances.len(), 2);
    assert_eq!(sub.mates.len(), 1, "the revolute between the moved blocks moves along");
    let m = parent.mate(MateId(10)).unwrap();
    assert_eq!((m.b.instance, m.b.path.clone()), (sub_id, vec![InstanceId(2)]), "parent mate reaches into the subassembly");
    if let Some(t) = f.doc.tabs.iter_mut().find(|t| t.id == sub_tab) {
        t.content = TabContent::Assembly(Box::new(sub.clone()));
    }
    let res = ev.evaluate(&f.doc, &parent, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    let after = world(&res);
    for (a, b) in before.iter().zip(&after) {
        assert!(a.distance(*b) < 1e-6, "moved: {a:?} -> {b:?}");
    }
    // Dissolve: back to three top-level instances at the same places.
    let ids = parent.dissolve_subassembly(sub_id, &sub);
    assert_eq!(ids.len(), 2);
    assert_eq!(parent.instances.len(), 3);
    assert!(parent.instance(sub_id).is_none());
    assert_eq!(parent.mates.len(), 2);
    let m = parent.mate(MateId(10)).unwrap();
    assert!(m.b.path.is_empty() && ids.contains(&m.b.instance));
    let res = ev.evaluate(&f.doc, &parent, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok));
    for (a, b) in before.iter().zip(&world(&res)) {
        assert!(a.distance(*b) < 1e-6, "dissolve moved: {a:?} -> {b:?}");
    }
    assert_eq!(super::ops::next_assembly_tab_name(&f.doc), "Assembly 1");
}

/// ASM-PATTERN-SUBASSEMBLY (live request 1564): a pattern whose seed and
/// direction move to a new subassembly goes along with its copies and stays
/// healthy; Dissolve brings it back to the top level, still healthy. A
/// pattern whose direction stays behind isn't dependent.
#[test]
fn move_to_new_subassembly_takes_a_dependent_pattern() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let b = &r.context.bodies[0];
    let edge = b
        .edges
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
            noshape_kernel::Curve::Line { direction, .. } if direction.x.abs() > 0.99 => Some(Reference::Edge((**n).clone())),
            _ => None,
        })
        .unwrap();
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <1>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false)],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    asm.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: conn(1, edge, Inference::Midpoint).linear_direction(), distance: ExprValue::new("25 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    asm.sync_pattern(MateId(70));
    assert!(asm.dependent_patterns(&[InstanceId(2)]).is_empty(), "the direction's part stays: not dependent");
    assert_eq!(asm.dependent_patterns(&[InstanceId(1), InstanceId(2)]), vec![MateId(70)]);
    let world = |res: &eval::AssemblyResult| -> Vec<DVec3> {
        let mut v: Vec<DVec3> = res.occurrences.iter().map(|o| o.transform.transform_point3(DVec3::new(0.01, 0.005, 0.0))).collect();
        v.sort_by(|a, b| (a.x, a.y, a.z).partial_cmp(&(b.x, b.y, b.z)).unwrap());
        v
    };
    let before = world(&ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None));
    assert_eq!(before.len(), 4);
    let mut parent = asm.clone();
    let sub_tab = f.doc.add_tab("Assembly 2", TabContent::Assembly(Box::default()));
    let (sub, sub_id) = parent.move_to_new_subassembly(&[InstanceId(1), InstanceId(2)], sub_tab, "Assembly 2");
    assert!(parent.patterns.is_empty() && parent.mates.is_empty(), "pattern and mate moved");
    assert_eq!(parent.instances.len(), 1);
    assert_eq!((sub.instances.len(), sub.patterns.len(), sub.mates.len()), (4, 1, 1), "seed, base and both copies inside");
    if let Some(t) = f.doc.tabs.iter_mut().find(|t| t.id == sub_tab) {
        t.content = TabContent::Assembly(Box::new(sub.clone()));
    }
    let inner = ev.evaluate(&f.doc, &sub, &SolveOptions::default(), None);
    assert!(inner.pattern_errors.is_empty(), "{:?}", inner.pattern_errors);
    let res = ev.evaluate(&f.doc, &parent, &SolveOptions::default(), None);
    assert_eq!(world(&res).len(), 4);
    for (a, b) in before.iter().zip(&world(&res)) {
        assert!(a.distance(*b) < 1e-6, "moved: {a:?} -> {b:?}");
    }
    let ids = parent.dissolve_subassembly(sub_id, &sub);
    assert_eq!((ids.len(), parent.patterns.len(), parent.mates.len()), (4, 1, 1));
    let p = &parent.patterns[0];
    assert!(ids.contains(&p.seeds[0]) && p.generated.iter().all(|g| ids.contains(&g.instance) && g.seed == p.seeds[0]));
    let res = ev.evaluate(&f.doc, &parent, &SolveOptions::default(), None);
    assert!(res.pattern_errors.is_empty(), "{:?}", res.pattern_errors);
    assert_eq!(world(&res).len(), 4);
    for (a, b) in before.iter().zip(&world(&res)) {
        assert!(a.distance(*b) < 1e-6, "dissolve moved: {a:?} -> {b:?}");
    }
}

#[test]
fn hold_one_degree_of_freedom() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.0, -0.01), false)],
        mates: vec![mate(10, MateType::Cylindrical, conn(1, cylinder_face(&rp), Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let z0 = res.solved.placement(InstanceId(2)).unwrap().translation[2];
    // Animate the rotation only: the translation along the axis stays free (unchanged).
    let s = res.prepared.solve(&SolveOptions { hold_values: vec![(MateId(10), 0, 1.0)], ..Default::default() });
    assert!((s.mate_values[&MateId(10)][0] - 1.0).abs() < 1e-6);
    assert!((s.placement(InstanceId(2)).unwrap().translation[2] - z0).abs() < 1e-6);
    // Animate the translation only.
    let s = res.prepared.solve(&SolveOptions { hold_values: vec![(MateId(10), 3, 0.004)], ..Default::default() });
    assert!((s.mate_values[&MateId(10)][3] - 0.004).abs() < 1e-6, "{:?}", s.mate_values[&MateId(10)]);
}

#[test]
fn folders_and_display_states() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    // Folder around instances 3 and 2 (members keep the list order).
    let fid = asm.add_folder(&[InstanceId(3), InstanceId(2)], &[]);
    assert_eq!(asm.folders[0].name, "New folder");
    assert_eq!(asm.folders[0].instances, vec![InstanceId(2), InstanceId(3)]);
    assert_eq!(asm.folder_of_instance(InstanceId(3)).map(|f| f.id), Some(fid));
    assert!(asm.next_id() > fid.0, "folder ids are taken");
    // Moving an instance into another folder takes it out of the first.
    let f2 = asm.add_folder(&[InstanceId(3)], &[]);
    assert_eq!(asm.folders.iter().find(|f| f.id == f2).map(|f| f.name.as_str()), Some("New folder"));
    assert_eq!(asm.folders[0].instances, vec![InstanceId(2)]);
    assert!(asm.rename_folder(f2, "Fasteners"));
    // Mate folder; deleting the mate empties it.
    let mf = asm.add_folder(&[], &[MateId(10)]);
    assert!(asm.folders.iter().find(|f| f.id == mf).unwrap().is_mate_folder());
    // Display state: capture, change, apply.
    asm.instances[1].hidden = true;
    assert!(asm.save_display_state("Without block 2"));
    asm.set_all_hidden(false);
    // Live 1729: ⟳ only while the visibility differs from the state.
    assert!(!asm.matches_display_state(0));
    assert!(asm.apply_display_state(0));
    assert!(asm.instances[1].hidden && !asm.instances[0].hidden);
    assert!(asm.matches_display_state(0));
    // Drag and drop: reorder, joining the target's folder.
    asm.move_instance(InstanceId(1), Some(InstanceId(3)));
    assert_eq!(asm.instances.iter().map(|i| i.id.0).collect::<Vec<_>>(), vec![2, 1, 3]);
    assert_eq!(asm.folder_of_instance(InstanceId(1)).map(|f| f.id), Some(f2));
    asm.move_instance(InstanceId(1), None);
    assert_eq!(asm.instances.last().unwrap().id, InstanceId(1));
    assert!(asm.folder_of_instance(InstanceId(1)).is_none(), "dropped among unfoldered instances");
    asm.move_into_folder(InstanceId(1), fid);
    assert_eq!(asm.folder_of_instance(InstanceId(1)).map(|f| f.id), Some(fid));
    asm.move_into_folder(InstanceId(1), f2);
    // Unpack keeps contents, delete removes them.
    asm.unpack_folder(fid);
    assert_eq!(asm.instances.len(), 3);
    asm.delete_folder(f2);
    assert_eq!(asm.instances.len(), 1);
    assert!(asm.instance(InstanceId(3)).is_none());
    asm.remove_mate(MateId(10));
    assert!(asm.folders.iter().find(|f| f.id == mf).unwrap().features.is_empty());
}

/// Live 2204: with identically oriented mates and Reverse off, a relation's follower goes the opposite way to its
/// driver (Linear: B = -ratio·A).
#[test]
fn a_linear_relation_moves_its_follower_the_opposite_way() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
        ],
        mates: vec![
            mate(10, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(3, bottom.clone(), Inference::Centroid)),
        ],
        relations: vec![Relation { id: MateId(12), name: "Linear 1".into(), relation_type: RelationType::Linear, mates: [MateId(10), MateId(11)], ratio: ExprValue::new("1"), reverse: false, suppressed: false, base: None, mate_paths: Default::default() }],
        ..Default::default()
    };
    let z = |res: &eval::AssemblyResult, s: &eval::Solved, id: u64| {
        let _ = res;
        DVec3::from(s.placement(InstanceId(id)).unwrap().translation).z
    };
    for (reverse, sign) in [(false, -1.0), (true, 1.0)] {
        asm.relations[0].reverse = reverse;
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        let (a0, b0) = (z(&res, &res.solved, 2), z(&res, &res.solved, 3));
        let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::ZERO, DVec3::new(0.0, 0.0, a0 + 0.01))], ..Default::default() });
        let (da, db) = (z(&res, &s, 2) - a0, z(&res, &s, 3) - b0);
        assert!(da.abs() > 1e-3, "the driver moved: {da}");
        assert!((db - sign * da).abs() < 1e-4, "reverse {reverse}: driver {da}, follower {db}");
    }
}

/// ASM-FLEX-SUB-RIGID: a flexible subassembly with a relation stays flexible; the relation holds in the parent.
#[test]
fn a_flexible_subassembly_keeps_its_relations() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Blocks 2 and 3 slide on block 1; a Linear relation moves block 3 twice as far as block 2.
    let sub = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.015), false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.015), false),
        ],
        mates: vec![
            mate(10, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(3, bottom.clone(), Inference::Centroid)),
        ],
        relations: vec![Relation { id: MateId(12), name: "Linear 1".into(), relation_type: RelationType::Linear, mates: [MateId(10), MateId(11)], ratio: ExprValue::new("2"), reverse: false, suppressed: false, base: None, mate_paths: Default::default() }],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.0, 0.0, 0.01], rotation: [0.0, 0.0, 0.0, 1.0] });
    sub_inst.lock = SubassemblyLock::Flexible;
    let asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), sub_inst],
        mates: vec![mate(20, MateType::Fastened, conn(1, top, Inference::Centroid), MateConnectorRef::on(InstanceId(5), vec![InstanceId(1)], Reference::Implicit { on: Box::new(bottom), inference: Inference::Centroid }))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.prepared.flexible.contains(&InstanceId(5)), "a relation no longer makes it rigid");
    assert_eq!(res.solved.dof, 1, "two sliders and their relation: one freedom in all");
    let z = |s: &eval::Solved, child: u64| s.nested_world(&[InstanceId(5), InstanceId(child)]).unwrap().origin.z;
    let (z2, z3) = (z(&res.solved, 2), z(&res.solved, 3));
    // Drag block 2 up 10 mm from the parent: block 3 follows 20 mm.
    let s = res.prepared.solve(&SolveOptions { nested_drags: vec![(vec![InstanceId(5), InstanceId(2)], DVec3::ZERO, DVec3::new(0.0, 0.0, z2 + 0.01))], ..Default::default() });
    let (d2, d3) = (z(&s, 2) - z2, z(&s, 3) - z3);
    assert!(d2.abs() > 1e-3, "block 2 moved: {d2}");
    assert!((d3.abs() - 2.0 * d2.abs()).abs() < 1e-4, "block 3 moves twice as far: {d2} / {d3}");
}

/// ASM-FLEX-SUB-RIGID (live flexsub-1120): a flexible subassembly with an assembly linear pattern or a tangent mate
/// inside stays flexible: a drag from the parent moves the seed with its copy following, and the tangent part in its
/// plane.
#[test]
fn a_flexible_subassembly_keeps_its_patterns_and_tangent_mates() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let b = &r.context.bodies[0];
    let edge = b
        .edges
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
            noshape_kernel::Curve::Line { direction, .. } if direction.x.abs() > 0.99 => Some(Reference::Edge((**n).clone())),
            _ => None,
        })
        .unwrap();
    // Block 2 slides on block 1 (fixed), a linear pattern copies it 50 mm along X; block 3 lies on block 1's top (Tangent).
    let mut sub = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.015), false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), DVec3::new(0.0, 0.03, 0.012), false),
        ],
        mates: vec![
            mate(10, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Tangent, MateConnectorRef::on(InstanceId(1), vec![], top.clone()), MateConnectorRef::on(InstanceId(3), vec![], bottom.clone())),
        ],
        ..Default::default()
    };
    sub.patterns.push(InstancePattern {
        id: MateId(70),
        name: "Linear pattern 1".into(),
        kind: PatternKind::Linear { direction: conn(1, edge, Inference::Midpoint).linear_direction(), distance: ExprValue::new("50 mm"), count: 2, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
        seeds: vec![InstanceId(2)],
        generated: vec![],
        suppressed: false,
        typed: Default::default(),
    });
    let copy = sub.sync_pattern(MateId(70))[0];
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.0, 0.0, 0.01], rotation: [0.0, 0.0, 0.0, 1.0] });
    sub_inst.lock = SubassemblyLock::Flexible;
    let asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), sub_inst],
        mates: vec![mate(20, MateType::Fastened, conn(1, top, Inference::Centroid), MateConnectorRef::on(InstanceId(5), vec![InstanceId(1)], Reference::Implicit { on: Box::new(bottom), inference: Inference::Centroid }))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.prepared.flexible.contains(&InstanceId(5)), "a pattern or a tangent mate no longer makes it rigid");
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates);
    let at = |s: &eval::Solved, child: InstanceId| s.nested_world(&[InstanceId(5), child]).unwrap().origin;
    let (seed0, copy0) = (at(&res.solved, InstanceId(2)), at(&res.solved, copy));
    assert!((copy0 - seed0 - DVec3::new(0.05, 0.0, 0.0)).length() < 1e-6, "the copy 50 mm along X: {seed0:?} {copy0:?}");
    // Block 2 dragged up 10 mm from the parent: its copy goes with it.
    let s = res.prepared.solve(&SolveOptions { nested_drags: vec![(vec![InstanceId(5), InstanceId(2)], DVec3::ZERO, DVec3::new(0.0, 0.0, seed0.z + 0.01))], ..Default::default() });
    let (seed1, copy1) = (at(&s, InstanceId(2)), at(&s, copy));
    assert!((seed1.z - seed0.z - 0.01).abs() < 1e-3, "the seed moved up: {seed0:?} -> {seed1:?}");
    assert!((copy1 - seed1 - DVec3::new(0.05, 0.0, 0.0)).length() < 1e-6, "the copy followed: {seed1:?} {copy1:?}");
    // Block 3 dragged 15 mm along X: it slides on block 1's top.
    let p3 = at(&res.solved, InstanceId(3));
    assert!((p3.z - 0.02).abs() < 1e-6, "block 3 on block 1's top: {p3:?}");
    let s = res.prepared.solve(&SolveOptions { nested_drags: vec![(vec![InstanceId(5), InstanceId(3)], DVec3::ZERO, p3 + DVec3::new(0.015, 0.0, 0.0))], ..Default::default() });
    let q3 = at(&s, InstanceId(3));
    assert!((q3.x - p3.x - 0.015).abs() < 1e-3 && (q3.z - 0.02).abs() < 1e-6, "slid in the plane: {p3:?} -> {q3:?}");
}

#[test]
fn flexible_subassembly_moves_in_parent_and_locks() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Subassembly: block 2 slides up and down on block 1 (fixed in the subassembly).
    let sub = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.015), false)],
        mates: vec![mate(10, MateType::Slider, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid))],
        // Mate values in live's sense: 30 mm up reads -30 mm.
        named_positions: vec![NamedPosition { name: "Up".into(), key: None, placements: vec![], mate_values: vec![(MateId(10), [0.0, 0.0, 0.0, -0.03])], sub_positions: Vec::new() }],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.0, 0.0, 0.01], rotation: [0.0, 0.0, 0.0, 1.0] });
    sub_inst.lock = SubassemblyLock::Flexible;
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), sub_inst],
        mates: vec![mate(20, MateType::Fastened, conn(1, top, Inference::Centroid), MateConnectorRef::on(InstanceId(5), vec![InstanceId(1)], Reference::Implicit { on: Box::new(bottom), inference: Inference::Centroid }))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    assert!(res.prepared.flexible.contains(&InstanceId(5)));
    assert_eq!(res.solved.instance_dof.get(&InstanceId(5)).copied(), Some(1), "the slider inside stays free in the parent");
    let z_of = |res: &eval::AssemblyResult, s: &eval::Solved| {
        let _ = res;
        s.nested_world(&[InstanceId(5), InstanceId(2)]).unwrap().origin.z
    };
    // Starts where the subassembly has it (5 mm above block 1's top, block 1 on the base).
    assert!((z_of(&res, &res.solved) - 0.025).abs() < 1e-6, "{}", z_of(&res, &res.solved));
    // Drag block 2 of the subassembly upward: it slides, nothing else moves.
    let s = res.prepared.solve(&SolveOptions { nested_drags: vec![(vec![InstanceId(5), InstanceId(2)], DVec3::new(0.02, 0.01, 0.0), DVec3::new(0.0, 0.0, 0.05))], ..Default::default() });
    assert!((z_of(&res, &s) - 0.05).abs() < 1e-3, "{}", z_of(&res, &s));
    let w = s.nested_world(&[InstanceId(5), InstanceId(2)]).unwrap().origin;
    assert!(w.x.abs() < 1e-6 && w.y.abs() < 1e-6, "slides along Z only: {w:?}");
    assert!((DVec3::from(s.placement(InstanceId(5)).unwrap().translation) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-6, "subassembly frame stays on the base");
    // The display follows the nested placement.
    let mut r2 = res.clone();
    r2.apply_placements(s.clone(), None);
    let upper = r2.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(2)]).unwrap();
    assert!((upper.transform.transform_point3(DVec3::ZERO).z - 0.05).abs() < 1e-3);
    // Stored nested positions are used next time.
    asm.instances[1].nested = s.nested.iter().filter(|(k, _)| k.len() == 2 && k[0] == InstanceId(5)).map(|(k, p)| (k[1], *p)).collect();
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!((z_of(&res, &res.solved) - 0.05).abs() < 1e-3);
    // Locked at the current position: one rigid body, no DOF.
    asm.instances[1].lock = SubassemblyLock::Current;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.prepared.flexible.is_empty());
    assert_eq!(res.solved.instance_dof.get(&InstanceId(5)).copied(), Some(0));
    let upper = res.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(2)]).unwrap();
    assert!((upper.transform.transform_point3(DVec3::ZERO).z - 0.05).abs() < 1e-3, "locked where it was");
    // Following the named position "Up": block 2 is 30 mm above block 1's top.
    asm.instances[1].lock = SubassemblyLock::Named("Up".into());
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let upper = res.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(2)]).unwrap();
    assert!((upper.transform.transform_point3(DVec3::ZERO).z - 0.05).abs() < 1e-3, "{}", upper.transform.transform_point3(DVec3::ZERO).z);
    // The position renamed: the lock stays, also when a new one takes the old name; changed: the part moves; deleted: it
    // stays where the subassembly has it (live hm1226-nplock2).
    let upper = |ev: &mut AssemblyEvaluator, f: &Fixture, asm: &Assembly| {
        let res = ev.evaluate(&f.doc, asm, &SolveOptions::default(), None);
        res.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(2)]).unwrap().transform.transform_point3(DVec3::ZERO).z
    };
    let edit = |f: &mut Fixture, change: &dyn Fn(&mut Assembly)| match f.doc.tab_mut(sub_tab).map(|t| &mut t.content) {
        Some(TabContent::Assembly(a)) => change(a),
        _ => panic!("no subassembly"),
    };
    asm.instances[1].nested = vec![(InstanceId(2), Placement { translation: [0.0, 0.0, 0.012], ..Default::default() })];
    edit(&mut f, &|a| {
        a.named_positions[0].rename("Open".into());
        a.insert_named_position(1, NamedPosition { name: "Up".into(), key: None, placements: vec![], mate_values: vec![(MateId(10), [0.0, 0.0, 0.0, -0.002])], sub_positions: Vec::new() });
    });
    assert!((upper(&mut ev, &f, &asm) - 0.05).abs() < 1e-3, "renamed: {}", upper(&mut ev, &f, &asm));
    edit(&mut f, &|a| a.named_positions[0].mate_values[0].1[3] = -0.02);
    assert!((upper(&mut ev, &f, &asm) - 0.04).abs() < 1e-3, "changed: {}", upper(&mut ev, &f, &asm));
    edit(&mut f, &|a| {
        a.named_positions.remove(0);
        a.instances[1].placement.translation[2] = 0.03;
    });
    assert!((upper(&mut ev, &f, &asm) - 0.04).abs() < 1e-3, "deleted: {}", upper(&mut ev, &f, &asm));
}

#[test]
fn ball_mate_cone_limit() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut m = mate(10, MateType::Ball, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid));
    m.limits = vec![("cone".into(), Limits { min: None, max: Some(ExprValue::new("20 deg")) })];
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.01), false)],
        mates: vec![m],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    // Drag a far corner sideways: the block tips but no more than 20 degrees.
    let s = res.prepared.solve(&SolveOptions { drags: vec![(InstanceId(2), DVec3::new(0.0, 0.0, 0.01), DVec3::new(0.2, 0.0, 0.0))], ..Default::default() });
    let [x, y, z, w] = s.placement(InstanceId(2)).unwrap().rotation;
    let tilt = (DQuat::from_xyzw(x, y, z, w) * DVec3::Z).z.clamp(-1.0, 1.0).acos().to_degrees();
    assert!(tilt > 5.0 && tilt < 20.5, "tilt {tilt}");
}

#[test]
fn drop_instances_into_a_subassembly() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let sub_content = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true)], ..Default::default() };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub_content.clone())));
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.1, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] }),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false),
            part_instance(3, "Block <3>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.02), false),
        ],
        mates: vec![
            mate(10, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid)),
            mate(11, MateType::Fastened, conn(2, top, Inference::Centroid), conn(3, bottom, Inference::Centroid)),
        ],
        ..Default::default()
    };
    let world = |res: &eval::AssemblyResult, path: Vec<InstanceId>| res.occurrences.iter().find(|o| o.path == path).unwrap().transform.transform_point3(DVec3::ZERO);
    let before = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let (w2, w3) = (world(&before, vec![InstanceId(2)]), world(&before, vec![InstanceId(3)]));
    let mut sub = sub_content;
    let new = asm.move_into_subassembly(&[InstanceId(2), InstanceId(3)], InstanceId(5), &mut sub);
    assert_eq!(new.len(), 2);
    assert_eq!(sub.instances.len(), 3);
    assert_eq!(sub.mates.len(), 1, "the mate between the dropped blocks moves along");
    assert_eq!(asm.instances.len(), 2);
    let m = asm.mate(MateId(10)).unwrap();
    assert_eq!((m.b.instance, m.b.path.clone()), (InstanceId(5), vec![new[0]]));
    if let Some(t) = f.doc.tabs.iter_mut().find(|t| t.id == sub_tab) {
        t.content = TabContent::Assembly(Box::new(sub));
    }
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates.iter().map(|m| &m.message).collect::<Vec<_>>());
    assert!(world(&res, vec![InstanceId(5), new[0]]).distance(w2) < 1e-6);
    assert!(world(&res, vec![InstanceId(5), new[1]]).distance(w3) < 1e-6);
}

#[test]
fn measure_between_instances() {
    use crate::regen::measure::Measurement;
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let asm = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.0, 0.0, 0.03), false)],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    // Top of block 1 (z = 10 mm) to the bottom of block 2 (z = 30 mm): 20 mm, parallel.
    let m = analysis::measure_entities(&res, &[(vec![InstanceId(1)], top.clone()), (vec![InstanceId(2)], bottom)]);
    let d = m.iter().find_map(|(_, m)| if let Measurement::Distance { distance, .. } = m { Some(*distance) } else { None }).unwrap();
    assert!((d - 0.02).abs() < 1e-9, "{d}");
    let m = analysis::measure_entities(&res, &[(vec![InstanceId(2)], top.clone())]);
    assert!(m.iter().any(|(l, m)| l == "Area" && matches!(m, Measurement::Area(a) if (a - 0.0008).abs() < 1e-9)));
    // A pick on an instance that is gone after re-evaluation no longer exists
    // (qa4 round 5 s4: the readout kept "Area" after the part was undone).
    assert!(analysis::pick_exists(&res, &(vec![InstanceId(2)], top.clone())));
    let one = Assembly { instances: asm.instances[..1].to_vec(), ..Default::default() };
    let res = ev.evaluate(&f.doc, &one, &SolveOptions::default(), None);
    assert!(!analysis::pick_exists(&res, &(vec![InstanceId(2)], top.clone())));
    assert!(analysis::pick_exists(&res, &(vec![InstanceId(1)], top)));
}

#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn standard_content_parts_regenerate_with_mate_connectors() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    // Every component, reporting all that fail at once.
    let mut failures: Vec<String> = Vec::new();
    for c in CATALOGUE.iter() {
        let spec = StandardSpec::new(c);
        let name = format!("{} › {}", c.standard, spec.part_name());
        let r = match standard::regenerate(&spec) {
            Ok(r) => r,
            Err(e) => {
                let params = standard::part_studio(&spec).map(|ps| format!("{:?}", ps.features[0].params)).unwrap_or_default();
                failures.push(format!("{name}: {e}\n    {params}"));
                continue;
            }
        };
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        if !failed.is_empty() {
            failures.push(format!("{name}: {failed:?}"));
            continue;
        }
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = match body.shape.volume() {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{name}: volume: {e:?}"));
                continue;
            }
        };
        let d = c.diameter_m(c.size(&spec.size).unwrap());
        // (Retaining rings are thin: live's DIN 472 #28 is 0.01 d³.)
        let floor = if c.shape == standard::Shape::RetainingRing { 0.005 } else { 0.05 };
        if v <= d * d * d * floor {
            failures.push(format!("{name}: volume {v}"));
        }
        // Bolts: one connector under the head; nuts and washers: both faces (a nylon insert nut only its bottom one);
        // retaining rings: live's one mid-plane connector.
        let nylon = c.shape == standard::Shape::Nut && c.form.get("form") == Some(&5.0);
        let want = if c.shape.has_length() || matches!(c.shape, standard::Shape::RetainingRing | standard::Shape::ORing) || c.near_only.is_some() || nylon { 1 } else { 2 };
        if r.context.connectors.len() != want {
            failures.push(format!("{name}: {} connectors", r.context.connectors.len()));
            continue;
        }
        // On the axis, along it (where and which way: standard_content_frames_and_connectors_as_live).
        for m in &r.context.connectors {
            if m.origin.truncate().length() > 1e-9 || m.z.z.abs() < 1.0 - 1e-9 {
                failures.push(format!("{name}: a connector at {:?} along {:?}", m.origin, m.z));
            }
        }
    }
    assert!(failures.is_empty(), "{} of {} components fail:\n{}", failures.len(), CATALOGUE.len(), failures.join("\n"));
}

/// Inch cone point set screws at their shortest lengths, against live's bodies (11 faces, total area in mm2): the socket is
/// half as deep once its depth is over 3/4 of the length (3/4 x 0.5 and 1 x 0.75 keep the full one, through the cone), the
/// tip's cone 118 degrees.
#[test]
fn standard_content_shortest_cone_point_set_screws_as_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Cone point hex socket set screw").unwrap();
    for (size, area) in [("#3-48", 19.814336), ("#10-24", 70.786480), ("3/8-16", 282.243347), ("3/4-10", 1297.270431), ("7/8-9", 2197.659245), ("1-8", 2628.078620)] {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.length = spec.size_row().unwrap().lengths.first().cloned();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{size}: {e}"));
        let s = r.context.body(&standard::part_body(&r).unwrap()).unwrap().shape.clone();
        let ours: f64 = s.faces().iter().map(|f| f.area().unwrap()).sum::<f64>() * 1e6;
        assert_eq!((s.is_valid(), s.count(noshape_kernel::ShapeType::Solid), s.faces().len()), (true, 1, 11), "{size}");
        assert!((ours - area).abs() < 2e-5 * area, "{size}: {ours} mm2, live {area}");
    }
}

/// Sizes whose live table leaves no room for a feature build without it (the 3/4 button heads' fillet under the head, the
/// 7/16 nylon insert nuts' collar), and a metric thread's end chamfer goes down to d - 1.0825 P, as live's (M6: 4.9175).
#[test]
fn standard_content_sizes_without_room_and_metric_end_chamfers() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let build = |component: &str, size: &str| {
        let c = CATALOGUE.iter().find(|c| c.name == component).unwrap_or_else(|| panic!("no {component}"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{component} {size}: {e}"));
        let body = standard::part_body(&r).unwrap();
        r.context.body(&body).unwrap().shape.clone()
    };
    for (component, size) in [("Socket button head cap screw", "3/4-10"), ("Socket button head cap screw", "3/4-16"), ("Hex lock nut with nylon insert", "7/16-14"), ("Hex lock nut with nylon insert", "7/16-20")] {
        let s = build(component, size);
        assert!(s.is_valid() && s.volume().unwrap() > 0.0, "{component} {size}");
    }
    let bolt = build("Hex head bolt grade A & B ISO 4014", "M6");
    let end = bolt.bounding_box(true).unwrap().min.z;
    let radii: Vec<f64> = bolt.edges().iter().filter_map(|e| match e.edge_info().ok()?.curve {
        noshape_kernel::Curve::Circle { center, radius, .. } if (center.z - end).abs() < 1e-6 => Some(radius * 1e3),
        _ => None,
    }).collect();
    assert!(!radii.is_empty() && radii.iter().all(|r| (r - 4.9175 / 2.0).abs() < 1e-4), "{radii:?}");
}

/// Every size of every component builds, at its first and its longest length (qa EYE-BOLT-DIN444-NOT-GENERATED: the test
/// above takes each component's first size only).
#[test]
#[ignore = "T2: the whole catalogue, minutes"]
fn standard_content_every_size_builds() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let mut specs = Vec::new();
    for c in CATALOGUE.iter() {
        for s in &c.sizes {
            let mut spec = StandardSpec::new(c);
            spec.params.extend(s.when.clone());
            spec.set_size(&s.name);
            specs.push(spec.clone());
            if let Some(l) = s.lengths.last().filter(|l| Some(*l) != spec.length.as_ref()) {
                spec.length = Some(l.clone());
                specs.push(spec);
            }
        }
    }
    let build = |spec: &StandardSpec| {
        let name = format!("{} › {} × {:?}", spec.standard, spec.part_name(), spec.length);
        let r = match standard::regenerate(spec) {
            Ok(r) => r,
            Err(e) => return Some(format!("{name}: {e}")),
        };
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        let solid = standard::part_body(&r).and_then(|b| r.context.body(&b).map(|b| b.shape.is_valid() && b.shape.volume().is_ok_and(|v| v > 0.0)));
        (!failed.is_empty() || solid != Some(true)).then(|| format!("{name}: {failed:?}, solid {solid:?}"))
    };
    // (Plain threads: a script joins a thread of its own, whose Booleans need rayon's workers.)
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures: Vec<String> = std::thread::scope(|s| {
        let work = || std::iter::from_fn(|| specs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))).filter_map(build).collect::<Vec<_>>();
        let threads: Vec<_> = (0..std::thread::available_parallelism().map_or(2, |n| n.get())).map(|_| std::thread::Builder::new().stack_size(8 << 20).spawn_scoped(s, work).unwrap()).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(failures.is_empty(), "{} of {} parts fail:\n{}", failures.len(), specs.len(), failures.join("\n"));
}

#[test]
fn standard_content_auto_size_and_bom() {
    use super::standard::{self, CATALOGUE, StandardSpec, auto_size};
    let bolt = CATALOGUE.iter().find(|c| c.name == "Hex socket head cap screw ISO 4762").unwrap();
    let nut = CATALOGUE.iter().find(|c| c.name == "Hex nut grade A & B ISO 4032").unwrap();
    let washer = CATALOGUE.iter().find(|c| c.name == "Plain washer normal grade A ISO 7089").unwrap();
    // A 6.4 mm clearance hole: bolts round down, nuts round up; a 6 mm shaft takes an M6 washer.
    assert_eq!(auto_size(bolt, 0.0064), Some("M6"));
    assert_eq!(auto_size(bolt, 0.010), Some("M8"), "thinner than the hole (live sc17-auto-size-edge)");
    assert_eq!(auto_size(nut, 0.0064), Some("M8"));
    assert_eq!(auto_size(nut, 0.006), Some("M6"));
    assert_eq!(auto_size(washer, 0.006), Some("M6"));
    assert_eq!(auto_size(bolt, 0.001), None);
    assert_eq!(standard::length_value("1 1/4 in"), Some(1.25 * 0.0254));
    let mut spec = StandardSpec::new(bolt);
    // Live: a component opens on its first size and that size's first length
    // (ISO 4762: M1.6 x 2.5), metric lengths written bare.
    assert_eq!((spec.size.as_str(), spec.length.as_deref()), ("M1.6", Some("2.5")));
    spec.set_size("M6");
    assert_eq!(spec.length.as_deref(), Some("6"), "live's M6 list starts at 6");
    spec.length = Some("25".into());
    assert_eq!(spec.part_name(), "Hex socket head cap screw M6x1.00 x 25");
    // Threaded partly: its thread length after the length (live: "… M12x1.75 x 60 x 36"); fully, the length alone.
    let mut m12 = spec.clone();
    m12.set_size("M12");
    m12.length = Some("60".into());
    let threads = bolt.thread_lengths(m12.size_row().unwrap(), "60");
    let short = threads.iter().find(|t| t.as_str() != "60").expect("a partial thread at M12 x 60").clone();
    m12.params.insert(standard::THREAD_LENGTH.into(), short.clone());
    assert_eq!(m12.part_name(), format!("Hex socket head cap screw M12x1.75 x 60 x {short}"));
    m12.params.insert(standard::THREAD_LENGTH.into(), "60".into());
    assert_eq!(m12.part_name(), "Hex socket head cap screw M12x1.75 x 60");
    // Live's first option without a previous Thread length (q-stdthread 11-17): ISO 4762 M12 x 60 offers
    // [36, 60] and takes 36; ISO 4014 M12 x 60 offers [60, 30] and takes 60; ISO 4014 M6 x 40 offers [40, 18].
    m12.params.remove(standard::THREAD_LENGTH);
    assert_eq!((bolt.thread_lengths(m12.size_row().unwrap(), "60"), m12.thread_length().as_deref()), (vec!["36".to_string(), "60".into()], Some("36")));
    let iso4014 = CATALOGUE.iter().find(|c| c.name == "Hex head bolt grade A & B ISO 4014").unwrap();
    let mut hex = StandardSpec::new(iso4014);
    hex.set_size("M12");
    hex.length = Some("60".into());
    assert_eq!(hex.part_name(), "Hex head bolt grade A & B M12x1.75 x 60");
    // A Length change keeps the previous Thread length while offered, else takes the first option (live's
    // ISO 4014 probe: M12 x 100 / 30 -> 60 keeps 30; a list without it starts over).
    hex.length = Some("100".into());
    hex.params.insert(standard::THREAD_LENGTH.into(), "30".into());
    hex.keep_thread_length();
    hex.length = Some("60".into());
    hex.keep_thread_length();
    assert_eq!(hex.thread_length().as_deref(), Some("30"));
    hex.params.insert(standard::THREAD_LENGTH.into(), "45".into());
    hex.keep_thread_length();
    assert_eq!(hex.thread_length().as_deref(), Some("60"));
    hex.params.remove(standard::THREAD_LENGTH);
    hex.set_size("M6");
    hex.length = Some("40".into());
    assert_eq!(hex.part_name(), "Hex head bolt grade A & B M6x1.00 x 40");
    // Live's washer: 3/8, Series Narrow / Wide in the name and Description.
    let washer_a = CATALOGUE.iter().find(|c| c.name == "Type A flat washer").unwrap();
    let mut w = StandardSpec::new(washer_a);
    assert_eq!(w.description(), "Type A flat washer 3/8 Narrow Stainless Steel ");
    w.params.insert("Series".into(), "Wide".into());
    assert_eq!(w.part_name(), "Type A flat washer 3/8 Wide");
    assert!(standard::regenerate(&w).is_ok());
    // Live's ANSI default: "Countersunk Bolt #10-24 x 0.25", the Description adds the material.
    let bolt = StandardSpec::new(standard::default_component());
    assert_eq!(bolt.part_name(), "Countersunk Bolt #10-24 x 0.25");
    assert_eq!(bolt.description(), "Countersunk Bolt #10-24 x 0.25 Stainless Steel ");
    let mut long = spec.clone();
    long.length = Some("40".into());
    // Documents saved with "40 mm" load as live's "40".
    let old: StandardSpec = serde_json::from_str(&serde_json::to_string(&StandardSpec { length: Some("40 mm".into()), ..long.clone() }).unwrap()).unwrap();
    assert_eq!(old.length.as_deref(), Some("40"));
    let inst = |id: u64, spec: &StandardSpec, x: f64| Instance::new(InstanceId(id), format!("{} <{id}>", spec.part_name()), InstanceSource::Standard { spec: spec.clone() }, Placement { translation: [x, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] });
    let asm = Assembly { instances: vec![inst(1, &spec, 0.0), inst(2, &spec, 0.02), inst(3, &long, 0.04)], ..Default::default() };
    let doc = Document::new();
    let mut ev = AssemblyEvaluator::new();
    let res = ev.evaluate(&doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.occurrences.len(), 3);
    let rows = bom(&res);
    assert_eq!(rows.iter().map(|r| r.quantity).collect::<Vec<_>>(), vec![2, 1]);
    // The 40 mm screw reaches 15 mm further down than the 25 mm one.
    let low = |i: usize| res.occurrences[i].world_bounds().unwrap().0.z;
    assert!((low(0) - low(2) - 0.015).abs() < 1e-6, "{} {}", low(0), low(2));
}

#[test]
fn isolate_expands_by_distance_and_connectivity() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let at = |id: u64, x: f64| part_instance(id, &format!("Block <{id}>"), f.studios[0], body.clone(), DVec3::new(x, 0.0, 0.0), id == 1);
    // 1 - 2 - 3 mated in a chain; 4 sits right next to 1 but is not mated.
    let mut asm = Assembly { instances: vec![at(1, 0.0), at(2, 0.2), at(3, 0.4), at(4, 0.05)], ..Default::default() };
    let mc = |i: u64| MateConnectorRef::on(InstanceId(i), vec![], Reference::Origin);
    asm.mates.push(Mate::new(MateId(10), "Planar 1".into(), MateType::Planar, mc(1), mc(2)));
    asm.mates.push(Mate::new(MateId(11), "Planar 2".into(), MateType::Planar, mc(2), mc(3)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let by_distance = analysis::isolate_expansion(&res, &asm, &[InstanceId(1)], false);
    assert_eq!(by_distance.first(), Some(&vec![InstanceId(4)]));
    assert_eq!(by_distance.len(), 3);
    let by_mates = analysis::isolate_expansion(&res, &asm, &[InstanceId(1)], true);
    assert_eq!(by_mates, vec![vec![InstanceId(2)], vec![InstanceId(3)]]);
}

/// Typed triad values (Transform) on a Planar-mated part are kept exactly
/// (live, flip asm: a pin Planar-mated under a fixed plate, X typed
/// 23.456789 mm → x 0.023456789000000016 m, z −30 mm and the rotation
/// untouched; 5 mm typed along the mated Z → nothing moves).
#[test]
fn typed_transform_on_a_planar_mate_is_exact() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body, DVec3::new(0.08, 0.0, 0.0), false)], ..Default::default() };
    let on = |i: u64, r: &Reference| MateConnectorRef::on(InstanceId(i), vec![], r.clone());
    asm.mates.push(Mate::new(MateId(10), "Planar 1".into(), MateType::Planar, on(2, &bottom), on(1, &top)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let p0 = res.solved.placement(InstanceId(2)).unwrap();
    assert!((p0.translation[2] - 0.01).abs() < 1e-12, "{p0:?}");
    let start: std::collections::HashMap<InstanceId, Placement> = res.solved.placements.iter().cloned().collect();
    for (along, want) in [(DVec3::X, [p0.translation[0] + 0.023456789, p0.translation[1], p0.translation[2]]), (DVec3::Z, p0.translation)] {
        let moved = Placement { translation: (DVec3::from(p0.translation) + along * 0.023456789).into(), rotation: p0.rotation };
        let s = res.prepared.solve(&SolveOptions { targets: vec![(InstanceId(2), moved)], start: Some(start.clone()), ..Default::default() });
        let p = s.placement(InstanceId(2)).unwrap();
        for k in 0..3 {
            assert!((p.translation[k] - want[k]).abs() < 1e-15, "{along}: {:?} want {want:?}", p.translation);
        }
        assert!(quat_of(&p).angle_between(quat_of(&p0)) < 1e-14, "{along}: turned");
    }
}

#[test]
fn mate_connector_between_entities_and_realign() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let side = side_face(&r);
    let asm_with = |c: AsmMateConnector| Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true)], connectors: vec![c], ..Default::default() };
    let on = |r: &Reference| MateConnectorRef::on(InstanceId(1), vec![], r.clone());
    // Between the top and bottom faces: halfway up the block (z = 5 mm).
    let mut c = AsmMateConnector::new(MateId(5), "Mate connector 1".into(), on(&top));
    c.between = Some(on(&bottom));
    let res = ev.evaluate(&f.doc, &asm_with(c.clone()), &SolveOptions::default(), None);
    let fr = res.connector_frame(MateId(5)).unwrap();
    assert!((fr.origin - DVec3::new(0.02, 0.01, 0.005)).length() < 1e-9, "{:?}", fr.origin);
    // Realign: Z along a side face's normal (horizontal).
    c.primary_axis = Some(on(&side));
    let res = ev.evaluate(&f.doc, &asm_with(c.clone()), &SolveOptions::default(), None);
    let fr = res.connector_frame(MateId(5)).unwrap();
    assert!(fr.z().z.abs() < 1e-9 && (fr.z().length() - 1.0).abs() < 1e-9, "{:?}", fr.z());
    // A secondary axis parallel to the primary one is an error.
    c.secondary_axis = Some(on(&side));
    let res = ev.evaluate(&f.doc, &asm_with(c.clone()), &SolveOptions::default(), None);
    assert!(res.connector_frame(MateId(5)).is_none());
    // Realigned to another instance's face: live's error (mistake-asm-mate-connector-realign-edge).
    c.secondary_axis = None;
    c.primary_axis = Some(MateConnectorRef::on(InstanceId(2), vec![], side.clone()));
    let mut asm = asm_with(c);
    asm.instances.push(part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.1, 0.0), false));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let msg = res.connectors.iter().find(|c| c.id == MateId(5)).and_then(|c| c.message.clone());
    assert_eq!(msg.as_deref(), Some("Mate connector cannot be defined on multiple instances."));
}

/// A flexible subassembly's Between entities connector solved from the parent: halfway, as in the subassembly
/// (asm-suspension's Lower Control Arm, 47.5 mm off when its own solve dropped the second entity).
#[test]
fn a_flexible_subassembly_keeps_its_between_entities_connector() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    // Block 2's middle (between its top and bottom) fastened to block 1's top, the Z axes opposed: block 2 turned over
    // with its origin 15 mm up (20 mm with its top's centroid alone).
    let mut mc = AsmMateConnector::new(MateId(11), "Mate connector 1".into(), conn(2, top.clone(), Inference::Centroid));
    mc.between = Some(MateConnectorRef::on(InstanceId(2), vec![], bottom));
    let sub = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.03), false)],
        connectors: vec![mc],
        mates: vec![mate(10, MateType::Fastened, MateConnectorRef::assembly_connector(MateId(11), InstanceId(2)), conn(1, top, Inference::Centroid))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &sub, &SolveOptions::default(), None);
    assert!(res.mates[0].ok, "{:?}", res.mates[0].message);
    let z = DVec3::from(res.solved.placement(InstanceId(2)).unwrap().translation).z;
    assert!((z - 0.015).abs() < 1e-6, "in the subassembly: {z}");
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] });
    sub_inst.lock = SubassemblyLock::Flexible;
    let asm = Assembly { instances: vec![part_instance(1, "Base <1>", f.studios[0], body, DVec3::new(0.0, 0.0, -0.01), true), sub_inst], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.prepared.flexible.contains(&InstanceId(5)));
    let z = res.solved.nested_world(&[InstanceId(5), InstanceId(2)]).unwrap().origin.z;
    assert!((z - 0.015).abs() < 1e-6, "in the parent: {z}");
}

/// A planar side face of the block (normal horizontal).
fn side_face(r: &crate::regen::RegenResult) -> Reference {
    let b = &r.context.bodies[0];
    for (i, f) in b.faces.iter().enumerate() {
        let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        if let Ok(Some(p)) = face.face_plane()
            && p.normal.z.abs() < 1e-9
        {
            return Reference::Face((**f).clone());
        }
    }
    panic!("no side face");
}

#[test]
fn reorder_mate_features() {
    let mc = |i: u64| MateConnectorRef::on(InstanceId(i), vec![], Reference::Origin);
    let mut asm = Assembly::default();
    for (id, n) in [(1, "Fastened 1"), (2, "Revolute 1"), (3, "Slider 1")] {
        asm.mates.push(Mate::new(MateId(id), n.into(), MateType::Fastened, mc(10), mc(11)));
    }
    asm.connectors.push(AsmMateConnector::new(MateId(4), "Mate connector 1".into(), MateConnectorRef::origin()));
    assert!(asm.move_feature_before(MateId(3), MateId(1)));
    assert_eq!(asm.mates.iter().map(|m| m.id.0).collect::<Vec<_>>(), vec![3, 1, 2]);
    assert!(asm.move_feature_before(MateId(3), MateId(2)));
    assert_eq!(asm.mates.iter().map(|m| m.id.0).collect::<Vec<_>>(), vec![1, 3, 2]);
    // Different kinds don't mix.
    assert!(!asm.move_feature_before(MateId(4), MateId(1)));
}

#[test]
fn hole_connectors_through_a_filleted_rim() {
    use super::standard::hole_connectors;
    // The demo plate: holes with a filleted top edge.
    let mut doc = Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let tab = doc.tabs[0].id;
    let mut ev = AssemblyEvaluator::new();
    let r = ev.studio(&doc, tab, &ConfigValues::default()).unwrap();
    let b = &r.context.bodies[0];
    let units = UnitPrefs::default();
    // Small holes (radius 4.8 mm): their cylinder and the fillet around them.
    let mut cylinders = 0;
    for (i, f) in b.faces.iter().enumerate() {
        let face = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        let surf = face.face_surface().unwrap();
        let is_small_cyl = matches!(surf, noshape_kernel::Surface::Cylinder { radius, .. } if (radius - 0.0048).abs() < 1e-6);
        if !is_small_cyl {
            continue;
        }
        cylinders += 1;
        let holes = hole_connectors(&r.context, None, &Reference::Face((**f).clone()), DVec3::Z, &units);
        assert_eq!(holes.len(), 1);
        let (p, d) = &holes[0];
        assert!((d - 0.0096).abs() < 1e-9, "{d}");
        // The top end: on the top face (z = 12 mm), primary axis up.
        assert!((p.frame.origin.z - 0.012).abs() < 1e-9 && p.frame.z().z > 0.999, "{:?} {:?}", p.frame.origin, p.frame.z());
    }
    assert_eq!(cylinders, 2);
}

#[test]
fn best_available_tessellation_refines_only_flagged_instances() {
    let f = doc_with(vec![pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (pin, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[0], pin.clone(), DVec3::ZERO, true),
            part_instance(2, "Pin <2>", f.studios[0], pin, DVec3::new(0.05, 0.0, 0.0), false),
        ],
        ..Default::default()
    };
    let tris = |r: &eval::AssemblyResult, i: usize| r.occurrences[i].mesh.indices.len() / 3;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let normal = tris(&res, 0);
    assert_eq!(normal, tris(&res, 1));
    asm.instances[1].best_tessellation = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(tris(&res, 0), normal, "other instances keep the regular mesh");
    assert!(tris(&res, 1) > normal, "best available tessellation is finer: {} vs {normal}", tris(&res, 1));
    // The flag round-trips and is omitted when off.
    let json = serde_json::to_string(&asm.instances[0]).unwrap();
    assert!(!json.contains("best_tessellation"));
    let back: Instance = serde_json::from_str(&serde_json::to_string(&asm.instances[1]).unwrap()).unwrap();
    assert!(back.best_tessellation);
}

/// An open composite has no mesh of its own in its Part Studio (its members
/// are drawn): its instance is meshed at the display quality, finer only with
/// "Use best available tessellation", and the mesh is kept between evaluations
/// (robot-relations: a composite of an imported part re-meshed at Very fine on
/// every insert).
#[test]
fn an_open_composite_instance_is_meshed_once_at_the_display_quality() {
    let units = UnitPrefs::default();
    let mut ps = pin_studio();
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let pin = r.context.bodies[0].id.clone();
    let mut c = ps.new_feature("compositePart", &units).unwrap();
    c.params.set("bodies", ParamValue::Query(vec![Reference::Body(pin.clone())]));
    ps.features.push(c);
    let f = doc_with(vec![ps]);
    let mut ev = AssemblyEvaluator::new();
    let r = ev.studio(&f.doc, f.studios[0], &ConfigValues::default()).unwrap();
    let comp = r.display.bodies.iter().find(|b| b.composite.as_ref().is_some_and(|c| !c.closed)).expect("an open composite").id.clone();
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[0], pin, DVec3::ZERO, true),
            part_instance(2, "Composite part 1 <1>", f.studios[0], comp.clone(), DVec3::new(0.05, 0.0, 0.0), false),
            part_instance(3, "Composite part 1 <2>", f.studios[0], comp, DVec3::new(0.1, 0.0, 0.0), false),
        ],
        ..Default::default()
    };
    asm.instances[2].best_tessellation = true;
    let tris = |r: &eval::AssemblyResult, i: usize| r.occurrences[i].mesh.indices.len() / 3;
    let first = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(tris(&first, 1) > 0, "the composite is drawn");
    assert_eq!(tris(&first, 1), tris(&first, 0), "the display quality, as its member's");
    assert!(tris(&first, 2) > tris(&first, 1), "finer with the best tessellation: {} vs {}", tris(&first, 2), tris(&first, 1));
    let again = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(std::sync::Arc::ptr_eq(&first.occurrences[1].mesh, &again.occurrences[1].mesh), "kept, not re-meshed");
}

/// An open composite's faces and edges are its members': a mate connector on one of them resolves on the composite's
/// instance (asm-infento-subs' "7\" Wheel asm" composites: every mate on them read "Mate cannot resolve mate
/// connectors.").
#[test]
fn a_mate_on_an_open_composite_instance_resolves() {
    let units = UnitPrefs::default();
    let mut ps = pin_studio();
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let pin = r.context.bodies[0].id.clone();
    let mut c = ps.new_feature("compositePart", &units).unwrap();
    c.params.set("bodies", ParamValue::Query(vec![Reference::Body(pin.clone())]));
    ps.features.push(c);
    let f = doc_with(vec![ps]);
    let mut ev = AssemblyEvaluator::new();
    let r = ev.studio(&f.doc, f.studios[0], &ConfigValues::default()).unwrap();
    let comp = r.display.bodies.iter().find(|b| b.composite.as_ref().is_some_and(|c| !c.closed)).expect("an open composite").id.clone();
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Pin <1>", f.studios[0], pin, DVec3::ZERO, true), part_instance(2, "Composite part 1 <1>", f.studios[0], comp, DVec3::new(0.05, 0.0, 0.0), false)],
        ..Default::default()
    };
    let first = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let occ = &first.occurrences[1];
    let edge = occ.edge_refs.first().expect("its members' edges").clone();
    assert!(!eval::inference_candidates(&occ.context, Some(&occ.body), &edge, &units).is_empty(), "its edge offers connectors");
    let pin_edge = first.occurrences[0].edge_refs[0].clone();
    asm.mates.push(mate(10, MateType::Fastened, conn(1, pin_edge, Inference::CenterRim), conn(2, edge, Inference::CenterRim)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let st = res.mates.iter().find(|m| m.id == MateId(10)).unwrap();
    assert!(st.ok, "{:?}", st.message);
}

#[test]
fn sketch_instances_are_wire_occurrences_with_edges() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let r = ev.studio(&f.doc, f.studios[0], &ConfigValues::default()).unwrap();
    let sketch = r.context.sketches[0].feature;
    let asm = Assembly {
        instances: vec![Instance::new(InstanceId(1), "Sketch 1 <1>".into(), InstanceSource::Sketch { studio: f.studios[0], sketch, config: ConfigValues::default() }, Placement { translation: [0.1, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] })],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[0].error.is_none(), "{:?}", res.nodes[0].error);
    let occ = &res.occurrences[0];
    assert_eq!(occ.kind, crate::display::BodyKind::Wire);
    assert_eq!(occ.edge_refs.len(), 4, "the rectangle's four lines");
    assert_eq!(occ.mesh.edges.len(), 4, "drawable edge polylines");
    // The region fill (live assembly/123), one pickable face per region
    // (live 601).
    assert!(!occ.mesh.indices.is_empty(), "the sketch region is filled");
    assert_eq!(occ.mesh.face_ranges.len(), 1);
    assert!(matches!(occ.face_refs.as_slice(), [Reference::SketchRegion { .. }]), "{:?}", occ.face_refs);
    // Hovering inside the loop: the region centroid plus the rectangle's
    // 4 corners and 4 edge midpoints, all with Z along the sketch normal.
    let units = UnitPrefs::default();
    let pts = eval::inference_candidates(&occ.context, Some(&occ.body), &occ.face_refs[0], &units);
    assert_eq!(pts.len(), 9, "{pts:?}");
    let normal = r.context.sketches[0].frame.normal;
    assert!(pts.iter().all(|p| (p.frame.rotation * DVec3::Z).dot(normal) > 1.0 - 1e-6));
    // The centroid connector resolves for a mate.
    let mut asm3 = asm.clone();
    asm3.instances[0].fixed = true;
    asm3.connectors.push(crate::assembly::AsmMateConnector::new(MateId(6), "Mate connector 2".into(), pts[0].connector(&[InstanceId(1)])));
    let res3 = ev.evaluate(&f.doc, &asm3, &SolveOptions::default(), None);
    assert!(res3.connectors.iter().find(|c| c.id == MateId(6)).is_some_and(|c| c.local.is_some()), "the region centroid resolves");
    // Placed with its instance.
    let p = occ.transform.transform_point3(DVec3::ZERO);
    assert!((p.x - 0.1).abs() < 1e-9);
    // A mate connector on one of its edges resolves.
    let c = conn(1, occ.edge_refs[0].clone(), Inference::Midpoint);
    let mut asm2 = asm.clone();
    asm2.instances[0].fixed = true;
    asm2.connectors.push(crate::assembly::AsmMateConnector::new(MateId(5), "Mate connector 1".into(), c));
    let res = ev.evaluate(&f.doc, &asm2, &SolveOptions::default(), None);
    let mc = res.connectors.iter().find(|c| c.id == MateId(5)).expect("connector status");
    assert!(mc.local.is_some(), "the connector on the sketch edge resolves");
}

#[test]
fn dynamic_suppression_suppresses_while_the_expression_is_false() {
    let f = doc_with(vec![pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (pin, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[0], pin.clone(), DVec3::ZERO, true),
            part_instance(2, "Pin <2>", f.studios[0], pin, DVec3::new(0.05, 0.0, 0.0), false),
        ],
        ..Default::default()
    };
    let count = |ev: &mut AssemblyEvaluator, asm: &Assembly| ev.evaluate(&f.doc, asm, &SolveOptions::default(), None).occurrences.len();
    assert_eq!(count(&mut ev, &asm), 2);
    asm.instances[1].unsuppressed_if = Some("1 > 2".into());
    assert_eq!(count(&mut ev, &asm), 1, "false expression suppresses the instance");
    asm.instances[1].unsuppressed_if = Some("3 > 2".into());
    assert_eq!(count(&mut ev, &asm), 2);
    // An expression that doesn't evaluate leaves the instance as it is.
    asm.instances[1].unsuppressed_if = Some("#nope".into());
    assert_eq!(count(&mut ev, &asm), 2);
}

#[test]
fn dynamic_suppression_of_a_folder_suppresses_its_instances() {
    let f = doc_with(vec![pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (pin, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[0], pin.clone(), DVec3::ZERO, true),
            part_instance(2, "Pin <2>", f.studios[0], pin.clone(), DVec3::new(0.05, 0.0, 0.0), false),
            part_instance(3, "Pin <3>", f.studios[0], pin, DVec3::new(0.1, 0.0, 0.0), false),
        ],
        folders: vec![super::ListFolder { id: MateId(20), name: "New folder".into(), instances: vec![InstanceId(2), InstanceId(3)], features: Vec::new(), unsuppressed_if: None }],
        ..Default::default()
    };
    let count = |ev: &mut AssemblyEvaluator, asm: &Assembly| ev.evaluate(&f.doc, asm, &SolveOptions::default(), None).occurrences.len();
    assert_eq!(count(&mut ev, &asm), 3);
    asm.folders[0].unsuppressed_if = Some("1 > 2".into());
    assert_eq!(count(&mut ev, &asm), 1, "a false expression suppresses the folder's instances");
    asm.folders[0].unsuppressed_if = Some("3 > 2".into());
    assert_eq!(count(&mut ev, &asm), 3);
}

#[test]
fn dynamic_suppression_applies_to_mates() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    let inactive = |ev: &mut AssemblyEvaluator, asm: &Assembly| ev.evaluate(&f.doc, asm, &SolveOptions::default(), None).mates[0].inactive;
    assert!(!inactive(&mut ev, &asm));
    asm.mates[0].unsuppressed_if = Some("0".into());
    assert!(inactive(&mut ev, &asm), "a false expression suppresses the mate");
    asm.mates[0].unsuppressed_if = Some("1".into());
    assert!(!inactive(&mut ev, &asm));
}

/// Live 1723: relations (and patterns, assembly mate connectors) have
/// Dynamic suppression too; theirs is kept by id on the assembly.
#[test]
fn dynamic_suppression_applies_to_relations() {
    let f = doc_with(vec![block_studio()]);
    let mut asm = Assembly {
        relations: vec![Relation { id: MateId(40), name: "Gear 1".into(), relation_type: RelationType::Gear, mates: [MateId(10), MateId(11)], ratio: ExprValue::new("2"), reverse: false, suppressed: false, base: None, mate_paths: Default::default() }],
        ..Default::default()
    };
    asm.unsuppressed_if.insert(MateId(40), "0".into());
    assert!(super::eval::dynamically_suppressed(&f.doc, &asm).relations[0].suppressed, "a false expression suppresses the relation");
    asm.unsuppressed_if.insert(MateId(40), "1".into());
    assert!(!super::eval::dynamically_suppressed(&f.doc, &asm).relations[0].suppressed);
}

/// Live 1723: a part inside a subassembly instance hidden from the parent
/// (its nested row's Hide) is hidden there only, its sibling stays; the
/// state is kept on the parent's occurrence.
#[test]
fn a_nested_occurrence_is_hidden_from_the_parent() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let sub = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), true),
        ],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut top_asm = Assembly {
        instances: vec![Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement::default())],
        ..Default::default()
    };
    let hidden = |ev: &mut AssemblyEvaluator, a: &Assembly, id: u64| {
        let r = ev.evaluate(&f.doc, a, &SolveOptions::default(), None);
        let occ = r.occurrences.iter().find(|o| o.path == vec![InstanceId(5), InstanceId(id)]).unwrap().hidden;
        let node = r.nodes[0].children.iter().find(|n| n.path == vec![InstanceId(5), InstanceId(id)]).unwrap().hidden;
        assert_eq!(occ, node);
        occ
    };
    assert!(!hidden(&mut ev, &top_asm, 1));
    top_asm.set_occurrence(&[InstanceId(5), InstanceId(1)], |s| s.hidden = true);
    assert!(hidden(&mut ev, &top_asm, 1), "the occurrence is hidden");
    assert!(!hidden(&mut ev, &top_asm, 2), "its sibling is not");
    top_asm.set_occurrence(&[InstanceId(5), InstanceId(1)], |s| s.hidden = false);
    assert!(top_asm.occurrences.is_empty(), "back to the default: no entry kept");
}

/// Live hm1227-bom-mass: a subassembly's row and the top row show the sum of what they hold, one part without material
/// blanks every sum above it, and Flattened a row's mass is of one piece.
#[test]
fn bom_mass_sums_what_a_subassembly_holds() {
    use super::bom::{self, BomColumn, BomSettings, BomType};
    let mut f = doc_with(vec![block_studio(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (block, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, _) = body_of(&mut ev, &f.doc, f.studios[1]);
    let sub = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, true),
            part_instance(2, "Pin <2>", f.studios[1], pin.clone(), DVec3::new(0.05, 0.0, 0.0), true),
        ],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Assembly 2", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = part_instance(5, "Assembly 2 <1>", f.studios[0], block.clone(), DVec3::new(0.2, 0.0, 0.0), true);
    sub_inst.source = InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() };
    let top = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], block.clone(), DVec3::new(0.1, 0.0, 0.0), true),
            sub_inst,
        ],
        ..Default::default()
    };
    let top_tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(top.clone())));
    let res = ev.evaluate(&f.doc, &top, &SolveOptions::default(), None);
    let material = |doc: &mut Document, studio: TabId, body: &BodyId, name: &str, density: f64| {
        let Some(TabContent::PartStudio(ps)) = doc.tab_mut(studio).map(|t| &mut t.content) else { panic!("no Part Studio") };
        let p = ps.part_properties.entry(body.clone()).or_default();
        (p.material, p.density) = (Some(name.into()), Some(density));
    };
    let masses = |doc: &Document, bom_type: BomType| -> Vec<String> {
        let s = BomSettings { columns: vec![BomColumn::Name, BomColumn::Mass], show_top_level: true, bom_type, ..Default::default() };
        bom::lines(doc, top_tab, &res, &s).iter().map(|l| bom::cell(doc, &res, l, BomColumn::Mass).text()).collect()
    };
    material(&mut f.doc, f.studios[0], &block, "Aluminum", 2700.0);
    // Block, Assembly 2, its pin, the top row; pounds, as a new document's workspace units.
    assert_eq!(masses(&f.doc, BomType::Structured), ["0.048 lb", "No value", "No value", "No value"]);
    material(&mut f.doc, f.studios[1], &pin, "Steel", 7850.0);
    assert_eq!(masses(&f.doc, BomType::Structured), ["0.048 lb", "0.082 lb", "0.041 lb", "0.177 lb"]);
    assert_eq!(masses(&f.doc, BomType::Flattened), ["0.048 lb", "0.041 lb", "0.177 lb"]);
    f.doc.settings.units.other[2].0 = 1;
    assert_eq!(masses(&f.doc, BomType::Structured), ["21.6 g", "36.992 g", "18.496 g", "80.192 g"]);
    // The subassembly's Mass override is its mass.
    if let Some(TabContent::Assembly(a)) = f.doc.tab_mut(sub_tab).map(|t| &mut t.content) {
        a.properties.mass_override = Some(0.1);
    }
    assert_eq!(masses(&f.doc, BomType::Structured), ["21.6 g", "100 g", "18.496 g", "143.2 g"]);
}

#[test]
fn bom_flattened_structured_exclusion_and_cell_edits() {
    use super::bom::{self, BomColumn, BomSettings, BomType};
    let mut f = doc_with(vec![block_studio(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (block, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, _) = body_of(&mut ev, &f.doc, f.studios[1]);
    // Subassembly: two pins.
    let sub = Assembly {
        instances: vec![
            part_instance(1, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, true),
            part_instance(2, "Pin <2>", f.studios[1], pin.clone(), DVec3::new(0.05, 0.0, 0.0), true),
        ],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Assembly 2", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = part_instance(5, "Assembly 2 <1>", f.studios[0], block.clone(), DVec3::new(0.2, 0.0, 0.0), true);
    sub_inst.source = InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() };
    let top = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], block.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], block.clone(), DVec3::new(0.1, 0.0, 0.0), true),
            sub_inst,
        ],
        ..Default::default()
    };
    let top_tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(top.clone())));
    let res = ev.evaluate(&f.doc, &top, &SolveOptions::default(), None);
    let mut s = BomSettings::default();
    assert_eq!(s.columns, BomColumn::DEFAULT.to_vec(), "Item | Quantity | Part number | Description");

    // Flattened: block x2, pin x2 (the subassembly's parts).
    let flat = bom::lines(&f.doc, top_tab, &res, &s);
    let summary: Vec<(Option<String>, usize)> = flat.iter().map(|l| (l.item.clone(), l.quantity)).collect();
    assert_eq!(summary, vec![(Some("1".into()), 2), (Some("2".into()), 2)]);
    assert!(matches!(flat[1].source, bom::BomSource::Part { studio, .. } if studio == f.studios[1]));

    // Structured: block x2, Assembly 2 x1 with 2.1 pins x2.
    s.bom_type = BomType::Structured;
    let st = bom::lines(&f.doc, top_tab, &res, &s);
    let summary: Vec<(String, usize, usize)> = st.iter().map(|l| (l.item.clone().unwrap(), l.depth, l.quantity)).collect();
    assert_eq!(summary, vec![("1".into(), 0, 2), ("2".into(), 0, 1), ("2.1".into(), 1, 2)]);
    assert_eq!(st[1].name, "Assembly 2");
    assert!(st[1].has_children);

    // Suppress from this BOM: the rows below move up, listed with Show excluded/suppressed as "--*".
    let rows = |doc: &Document, s: &BomSettings| -> Vec<(String, usize)> { bom::lines(doc, top_tab, &res, s).into_iter().map(|l| (l.item.unwrap(), l.quantity)).collect() };
    let suppress = |doc: &mut Document, tab: TabId, ids: &[u64], on: bool| {
        let Some(TabContent::Assembly(a)) = doc.tab_mut(tab).map(|t| &mut t.content) else { panic!("an assembly") };
        a.bom.suppress(&ids.iter().map(|i| InstanceId(*i)).collect::<Vec<_>>(), on);
    };
    suppress(&mut f.doc, top_tab, &[1, 2], true);
    assert_eq!(rows(&f.doc, &s), [("1".to_string(), 1), ("1.1".to_string(), 2)]);
    s.show_excluded = true;
    assert_eq!(rows(&f.doc, &s), [("--*".to_string(), 2), ("1".to_string(), 1), ("1.1".to_string(), 2)], "at its own place");
    // Sorted: each level under its parent, numbered from the top, the suppressed row where its value puts it.
    let sorted = |descending: bool| {
        let lines = bom::sort(&f.doc, &res, bom::lines(&f.doc, top_tab, &res, &s), BomColumn::Quantity, descending);
        lines.into_iter().map(|l| (l.item.unwrap_or_default(), l.quantity)).collect::<Vec<_>>()
    };
    assert_eq!(sorted(false), [("1".to_string(), 1), ("1.1".to_string(), 2), ("--*".to_string(), 2)]);
    assert_eq!(sorted(true), [("--*".to_string(), 2), ("1".to_string(), 1), ("1.1".to_string(), 2)]);
    // Flattened, one of the part's two instances suppressed: one row, "1*", that counts the other.
    suppress(&mut f.doc, top_tab, &[2], false);
    s.bom_type = BomType::Flattened;
    assert_eq!(rows(&f.doc, &s), [("1*".to_string(), 1), ("2".to_string(), 2)]);
    let counted = bom::lines(&f.doc, top_tab, &res, &s).swap_remove(0);
    assert!(counted.instances == [vec![InstanceId(2)]] && !counted.suppressed);
    s.show_excluded = false;
    assert_eq!(rows(&f.doc, &s), [("1".to_string(), 1), ("2".to_string(), 2)]);
    s.show_excluded = true;
    s.bom_type = BomType::Structured;
    suppress(&mut f.doc, top_tab, &[1, 2], false);
    // The subassembly's own list counts where it is inserted.
    suppress(&mut f.doc, sub_tab, &[2], true);
    assert_eq!(rows(&f.doc, &s), [("1".to_string(), 2), ("2".to_string(), 1), ("2.1".to_string(), 1), ("--*".to_string(), 1)]);
    suppress(&mut f.doc, sub_tab, &[2], false);
    s.show_excluded = false;

    // Subassembly BOM behavior "Show Assembly only": one item in both types.
    if let Some(TabContent::Assembly(a)) = f.doc.tab_mut(sub_tab).map(|t| &mut t.content) {
        a.properties.bom_behavior = BomBehavior::AssemblyOnly;
    }
    assert_eq!(bom::lines(&f.doc, top_tab, &res, &s).len(), 2);
    s.bom_type = BomType::Flattened;
    let flat = bom::lines(&f.doc, top_tab, &res, &s);
    assert!(matches!(flat[1].source, bom::BomSource::Assembly { tab: t, .. } if t == sub_tab));
    if let Some(TabContent::Assembly(a)) = f.doc.tab_mut(sub_tab).map(|t| &mut t.content) {
        a.properties.bom_behavior = BomBehavior::AssemblyAndComponents;
    }

    // Editing a cell writes the part's Properties; the block row shows it.
    let flat = bom::lines(&f.doc, top_tab, &res, &s);
    assert!(bom::set_cell(&mut f.doc, &flat[0], BomColumn::PartNumber, "PRT-001", &[]));
    assert!(!bom::set_cell(&mut f.doc, &flat[0], BomColumn::PartNumber, "PRT-001", &[]), "unchanged");
    assert!(!bom::set_cell(&mut f.doc, &flat[0], BomColumn::Quantity, "5", &[]), "read-only");
    assert_eq!(bom::cell(&f.doc, &res, &flat[0], BomColumn::PartNumber), bom::BomCell::Text("PRT-001".into()));
    assert_eq!(bom::cell(&f.doc, &res, &flat[0], BomColumn::UnitOfMeasure).text(), "Each");
    assert_eq!(bom::cell(&f.doc, &res, &flat[0], BomColumn::Mass).text(), "No value");
    assert_eq!(bom::cell(&f.doc, &res, &flat[0], BomColumn::Material).text(), "- None -");
    assert_eq!(bom::cell(&f.doc, &res, &flat[0], BomColumn::Appearance).text(), "Default");

    // Exclude from all BOMs: gone, listed without an item number with
    // Show excluded/suppressed.
    if let Some(TabContent::PartStudio(ps)) = f.doc.tab_mut(f.studios[1]).map(|t| &mut t.content) {
        ps.part_properties.entry(pin.clone()).or_default().meta.exclude_from_bom = true;
    }
    assert_eq!(bom::lines(&f.doc, top_tab, &res, &s).len(), 1);
    s.show_excluded = true;
    let with = bom::lines(&f.doc, top_tab, &res, &s);
    assert_eq!(with.len(), 2);
    assert!(with[1].excluded && with[1].item.as_deref() == Some("--"), "excluded rows: Item -- at the end");
    s.show_excluded = false;

    // Top level assembly row at the bottom, its name as the Item.
    s.show_top_level = true;
    let with = bom::lines(&f.doc, top_tab, &res, &s);
    let last = with.last().unwrap();
    assert!(last.top_level && last.item.as_deref() == Some("Assembly 1"));
    assert!(bom::table_text(&f.doc, &res, &with, &s, true).lines().last().unwrap().starts_with("Assembly1,,"));
    s.show_top_level = false;

    // Columns: add, move, remove; Item stays first.
    s.add_column(BomColumn::Name);
    assert_eq!(s.columns.last(), Some(&BomColumn::Name));
    s.move_column(BomColumn::Name, -1);
    assert_eq!(s.columns[3], BomColumn::Name);
    s.move_column(BomColumn::Quantity, -1);
    assert_eq!(s.columns[1], BomColumn::Quantity, "nothing moves before Item");
    s.remove_column(BomColumn::Item);
    assert_eq!(s.columns[0], BomColumn::Item);
    s.remove_column(BomColumn::Name);

    // CSV export: header plus one row per line, quoted when needed.
    let lines = bom::lines(&f.doc, top_tab, &res, &s);
    assert!(bom::set_cell(&mut f.doc, &lines[0], BomColumn::Description, "Block, 40 mm", &[]));
    let csv = bom::table_text(&f.doc, &res, &lines, &s, true);
    let mut rows = csv.lines();
    assert_eq!(rows.next(), Some("Item,Quantity,Part number,Description"));
    assert_eq!(rows.next(), Some("1,2,PRT-001,\"Block, 40 mm\""));
    let tsv = bom::table_text(&f.doc, &res, &lines, &s, false);
    assert!(tsv.starts_with("Item\tQuantity\tPart number\tDescription\n1\t2\tPRT-001\tBlock, 40 mm\n"));
}

#[test]
fn a_configuration_variable_drives_a_mate_offset() {
    use crate::configuration::{ConfigInput, ConfigInputKind, ConfigValues};
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut fastened = mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid));
    fastened.offset_z = Some(ExprValue::new("#gap"));
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false),
        ],
        mates: vec![fastened],
        ..Default::default()
    };
    // Add configuration input › Configuration variable "gap", 5 mm.
    let kind = ConfigInputKind::Variable { kind: crate::configuration::VariableKind::Length, default: ExprValue::new("5 mm"), min: None, max: None };
    asm.configuration.inputs.push(ConfigInput { id: "gap".into(), name: "gap".into(), kind, visible_when: None, excluded: false });
    assert!(asm.has_configured(), "a configuration variable changes the assembly");
    let mut wide = ConfigValues::default();
    wide.0.insert("gap".into(), "12 mm".into());
    let z = |res: &super::eval::AssemblyResult| res.occurrences.iter().find(|o| o.path == vec![InstanceId(2)]).unwrap().transform.w_axis.z;
    let mut plain = asm.clone();
    plain.configuration = Default::default();
    plain.mates[0].offset_z = None;
    let none = ev.evaluate(&f.doc, &plain, &SolveOptions::default(), None);
    let stored = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let default = ev.evaluate(&f.doc, &asm.configured(&ConfigValues::default()), &SolveOptions::default(), None);
    let twelve = ev.evaluate(&f.doc, &asm.configured(&wide), &SolveOptions::default(), None);
    // The first connector is the fixed block's top: the offset moves the second block down by #gap.
    assert!((z(&none) - z(&stored) - 0.005).abs() < 1e-6, "the stored assembly uses the default: {} vs {}", z(&stored), z(&none));
    assert!((z(&none) - z(&default) - 0.005).abs() < 1e-6, "default 5 mm: {} vs {}", z(&default), z(&none));
    assert!((z(&none) - z(&twelve) - 0.012).abs() < 1e-6, "12 mm: {} vs {}", z(&twelve), z(&none));
    assert!(!twelve.has_errors(), "{:?}", twelve.mates);
}

#[test]
fn assembly_configurations_drive_suppression_and_mate_offsets() {
    use super::config::{param, ConfigTarget};
    use crate::configuration::{ConfigInputKind, ConfigValues};
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let bottom = face_with(&r, "CapStart");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.07, 0.03, -0.02), false),
            part_instance(3, "Block <3>", f.studios[0], body.clone(), DVec3::new(0.2, 0.0, 0.0), true),
        ],
        mates: vec![mate(10, MateType::Fastened, conn(1, top, Inference::Centroid), conn(2, bottom, Inference::Centroid))],
        ..Default::default()
    };
    // Configure Assembly: one List input "Configuration" with "Default".
    asm.configuration.inputs.push(super::config::new_list_input("in1".into(), 1));
    assert_eq!(asm.configuration.inputs[0].name, "Configuration");
    asm.add_config_row("in1", "Long", "long".into());
    let ConfigInputKind::List { options, .. } = &asm.configuration.inputs[0].kind else { panic!() };
    assert_eq!(options.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["Default", "Long"]);
    // Configure Revolute/Fastened 1 Unsuppressed + Offset, Block <3> suppression.
    assert!(asm.configure_param("in1", ConfigTarget::Mate(MateId(10)), param::UNSUPPRESSED));
    assert!(!asm.configure_param("in1", ConfigTarget::Mate(MateId(10)), param::UNSUPPRESSED), "once");
    assert!(asm.configure_param("in1", ConfigTarget::Mate(MateId(10)), param::OFFSET));
    assert!(asm.configure_param("in1", ConfigTarget::Mate(MateId(10)), param::OFFSET_Z));
    assert!(asm.configure_param("in1", ConfigTarget::Instance(InstanceId(3)), param::UNSUPPRESSED));
    // Every row starts at the current value.
    assert_eq!(asm.configuration.configured[0].values.get("long"), Some(&ParamValue::Bool(true)));
    // Long: the mate offset 10 mm, Block <3> suppressed.
    asm.set_config_cell(1, "long", ParamValue::Bool(true));
    asm.set_config_cell(2, "long", ParamValue::Expr(ExprValue::new("10 mm")));
    asm.set_config_cell(3, "long", ParamValue::Bool(false));
    let default = ConfigValues::default();
    let mut long = ConfigValues::default();
    long.0.insert("in1".into(), "long".into());
    let d = ev.evaluate(&f.doc, &asm.configured(&default), &SolveOptions::default(), None);
    let l = ev.evaluate(&f.doc, &asm.configured(&long), &SolveOptions::default(), None);
    assert_eq!(d.occurrences.len(), 3);
    assert_eq!(l.occurrences.len(), 2, "Block <3> suppressed in Long");
    let z = |res: &super::eval::AssemblyResult| res.occurrences.iter().find(|o| o.path == vec![InstanceId(2)]).unwrap().transform.w_axis.z;
    // The first connector is the fixed block's top: the second moves −10 mm.
    assert!((z(&d) - z(&l) - 0.01).abs() < 1e-6, "Long offsets the mate by 10 mm: {} vs {}", z(&l), z(&d));
    // Suppressing a configured feature changes only the current configuration.
    assert!(asm.set_configured_value(ConfigTarget::Mate(MateId(10)), param::UNSUPPRESSED, &long, ParamValue::Bool(false)));
    assert!(asm.configured(&long).mate(MateId(10)).unwrap().suppressed);
    assert!(!asm.configured(&default).mate(MateId(10)).unwrap().suppressed);
    // Editing a configured mate stores into the active row.
    let mut edited = asm.configured(&long).mate(MateId(10)).unwrap().clone();
    edited.offset_z = Some(ExprValue::new("12 mm"));
    asm.store_mate_edit(&mut edited, &long);
    assert_eq!(asm.configuration.configured[2].values.get("long"), Some(&ParamValue::Expr(ExprValue::new("12 mm"))));
    assert_eq!(edited.offset_z, None, "the mate itself keeps its own value");
    // A subassembly instance in a configuration.
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(asm.clone())));
    let mut inst = part_instance(5, "Sub <1>", f.studios[0], body.clone(), DVec3::ZERO, true);
    inst.source = InstanceSource::Assembly { assembly: sub_tab, config: long.clone() };
    let parent = Assembly { instances: vec![inst], ..Default::default() };
    let res = ev.evaluate(&f.doc, &parent, &SolveOptions::default(), None);
    assert_eq!(res.occurrences.len(), 2, "the subassembly instance uses its Long configuration");
    // Delete the input: its columns go too.
    asm.delete_config_input("in1");
    assert!(asm.configuration.is_empty() && asm.configuration.configured.is_empty());
}

#[test]
fn edit_in_context_snapshot_is_referenced_by_part_studio_features() {
    use crate::display::FeatureStatus;
    use crate::in_context;
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), true),
        ],
        ..Default::default()
    };
    let asm_tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(asm.clone())));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let name = |p: &super::eval::InstancePath| asm.instance(p[0]).map(|i| i.name.clone()).unwrap_or_default();
    let c = in_context::snapshot(&res, asm_tab, 1, "Assembly 1 context 1", &vec![InstanceId(1)], &name, false).expect("snapshot");
    assert_eq!(c.bodies.len(), 1, "the other instance");
    assert_eq!(c.bodies[0].instance, "Block <2>");
    let bodies = c.regen_bodies();
    assert_eq!(bodies.len(), 1);
    let bb = bodies[0].shape.bounding_box(false).unwrap();
    assert!((bb.min.x - 0.1).abs() < 1e-6, "placed relative to the primary instance: {:?}", bb.min);
    // A plane offset from a face of the context body.
    let face = Reference::Face((*bodies[0].faces[0]).clone());
    let units = UnitPrefs::default();
    let Some(TabContent::PartStudio(ps)) = f.doc.tab_mut(f.studios[0]).map(|t| &mut t.content) else { panic!() };
    ps.contexts.push(c);
    ps.active_context = Some(1);
    let mut plane = ps.new_feature("cPlane", &units).unwrap();
    plane.params.set("entities", ParamValue::Query(vec![face]));
    plane.params.set("offset", ParamValue::Expr(ExprValue::new("0 mm")));
    let pid = plane.id;
    ps.features.push(plane);
    assert_eq!(in_context::referenced_contexts(&ps.features), vec![1]);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let st = r.display.features.iter().find(|s| s.id == pid).unwrap();
    assert!(matches!(st.status, FeatureStatus::Ok), "{:?}", st.message);
    assert_eq!(r.context.bodies.len(), 1, "context bodies never stay in the Part Studio");
    assert!(r.context.bodies.iter().all(|b| !in_context::is_context_feature(b.id.feature)));
    // The shown context: its body joins the display (pickable, translucent).
    assert!(r.display.bodies.iter().all(|b| !in_context::is_context_feature(b.id.feature)), "not parts of the Part Studio");
    let shown = &r.display.context_bodies;
    assert_eq!(shown.len(), 1);
    assert!(shown[0].color[3] < 0.5 && !shown[0].face_refs.is_empty());
    ps.active_context = None;
    let r = reg.regenerate(ps, &ConfigValues::default(), &units, &RegenOptions::default());
    assert!(r.display.context_bodies.is_empty());
    let st = r.display.features.iter().find(|s| s.id == pid).unwrap();
    assert!(matches!(st.status, FeatureStatus::Ok), "the reference holds without the context shown");
}

/// A full revolve (about the sketch's Y axis, Front plane) of the region
/// built by `profile`, plus the axis line.
fn revolved_studio(profile: impl FnOnce(&mut noshape_sketch::Sketch)) -> PartStudio {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    profile(&mut sk);
    let axis = sk.add_line(DVec2::new(0.0, -0.05), DVec2::new(0.0, 0.05));
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sid = sketch.id;
    ps.features.push(sketch);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let key = r.display.sketches[0].regions.iter().max_by(|a, b| a.area.partial_cmp(&b.area).unwrap()).unwrap().key.clone();
    let mut f = ps.new_feature("revolve", &units).unwrap();
    f.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
    f.params.set("axis", ParamValue::Query(vec![Reference::SketchEntity { sketch: sid, entity: axis.0 }]));
    ps.features.push(f);
    ps
}

/// Live 2519 (c): the profile (0,0)→(5,0)→(5,2)→(3,4)→(3,20)→(0,20) mm on Front revolved about +Z: its plane rims
/// point out of their planes (z 0 −z, z 20 +z); its rims between curved faces (z 2 cylinder/cone, z 4 cone/cylinder)
/// along the revolve's circles' own normal, −z.
#[test]
fn revolved_rims_between_curved_faces_point_against_the_revolve_axis() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let studio = revolved_studio(|sk| {
        let p = [mm(0.0, 0.0), mm(5.0, 0.0), mm(5.0, 2.0), mm(3.0, 4.0), mm(3.0, 20.0), mm(0.0, 20.0)];
        let ids: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
        for i in 0..6 {
            sk.add_line_between(ids[i], ids[(i + 1) % 6]).unwrap();
        }
    });
    let f = doc_with(vec![studio]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let b = &r.context.bodies[0];
    let units = UnitPrefs::default();
    let mut seen = Vec::new();
    for (i, n) in b.edges.iter().enumerate() {
        let Ok(noshape_kernel::Curve::Circle { center, .. }) = b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).and_then(|e| e.edge_info()).map(|i| i.curve) else { continue };
        let c = Reference::Implicit { on: Box::new(Reference::Edge((**n).clone())), inference: Inference::CenterRim };
        let z = super::eval::resolve_connector_in(&r.context, Some(&body), &c, &units).expect("a connector").z();
        seen.push(((center.z * 1e3).round() as i64, z.z.round() as i64));
    }
    seen.sort();
    assert_eq!(seen, [(0, -1), (2, -1), (4, -1), (20, 1)], "(rim z mm, Z's z)");
}

/// A torus's axis points are on its axis, Z along it (asm-infento-subs' tyre, Fastened 24's MID_AXIS_POINT: live's Z
/// along the wheel's axis), not at its centroid along the normal there.
#[test]
fn a_torus_face_has_its_axis_points_on_its_axis() {
    use noshape_kernel::{ShapeType, Surface};
    // A 5 mm circle 20 mm off the axis (sketch Y on Front: world Z), revolved whole.
    let studio = revolved_studio(|sk| {
        sk.add_circle(DVec2::new(0.02, 0.0), 0.005);
    });
    let f = doc_with(vec![studio]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let b = &r.context.bodies[0];
    let torus = b.faces.iter().enumerate().find(|(i, _)| matches!(b.shape.sub_shape(ShapeType::Face, *i).and_then(|s| s.face_surface()), Ok(Surface::Torus { .. }))).map(|(_, n)| Reference::Face((**n).clone())).expect("a torus face");
    let units = UnitPrefs::default();
    for (inference, z) in [(Inference::MidAxis, 0.0), (Inference::TopAxis, 0.005), (Inference::BottomAxis, -0.005)] {
        let c = Reference::Implicit { on: Box::new(torus.clone()), inference };
        let f = super::eval::resolve_connector_in(&r.context, Some(&body), &c, &units).expect("a connector");
        assert!(f.z().z.abs() > 1.0 - 1e-9, "{inference:?}: Z along the axis, {:?}", f.z());
        // (Top and bottom by the axis's own sense, to the box's tolerance.)
        assert!(f.origin.truncate().length() < 1e-9 && (f.origin.z - z * f.z().z.signum()).abs() < 1e-6, "{inference:?} at {:?}", f.origin);
    }
}

/// Live (behaviours "core (2026-10-26) evSurfaceDefinition coordSystem of cylinder faces" (5) and case (f); asm-infento-
/// subs' Fastened 24: the tyre's MID_AXIS_POINT Z +X where ours was −X): a revolved face's connectors point against the
/// revolve's axis as drawn, a torus's and a cylinder's alike; a studio saved before (ScopeRule < 19) keeps ours.
#[test]
fn a_revolved_faces_connectors_point_against_the_axis_as_drawn() {
    use noshape_kernel::{ShapeType, Surface};
    let units = UnitPrefs::default();
    let torus = || revolved_studio(|sk| {
        sk.add_circle(DVec2::new(0.02, 0.0), 0.005);
    });
    let cylinder = || revolved_studio(|sk| {
        let p = [DVec2::new(0.01, 0.0), DVec2::new(0.02, 0.0), DVec2::new(0.02, 0.02), DVec2::new(0.01, 0.02)];
        let ids: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
        for i in 0..4 {
            sk.add_line_between(ids[i], ids[(i + 1) % 4]).unwrap();
        }
    });
    let mut legacy = torus();
    legacy.legacy_revolve_axes = true;
    // The axis is drawn up (sketch +Y on Front: world +Z).
    for (name, studio, want, kind) in [("torus", torus(), -1.0, "torus"), ("cylinder", cylinder(), -1.0, "cylinder"), ("saved before", legacy, 1.0, "torus")] {
        let f = doc_with(vec![studio]);
        let mut ev = AssemblyEvaluator::new();
        let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
        let b = &r.context.bodies[0];
        let faces: Vec<Reference> = b
            .faces
            .iter()
            .enumerate()
            .filter(|(i, _)| match b.shape.sub_shape(ShapeType::Face, *i).and_then(|s| s.face_surface()) {
                Ok(Surface::Torus { .. }) => kind == "torus",
                Ok(Surface::Cylinder { .. }) => kind == "cylinder",
                _ => false,
            })
            .map(|(_, n)| Reference::Face((**n).clone()))
            .collect();
        assert!(!faces.is_empty(), "{name}: no {kind} face");
        for face in faces {
            // (A torus's centroid connector is along its normal there.)
            let centroid = (kind == "cylinder").then_some(Inference::Centroid);
            for inference in [Inference::MidAxis, Inference::TopAxis].into_iter().chain(centroid) {
                let c = Reference::Implicit { on: Box::new(face.clone()), inference };
                let z = super::eval::resolve_connector_in(&r.context, Some(&body), &c, &units).expect("a connector").z();
                assert!((z.z - want).abs() < 1e-9, "{name} {inference:?}: Z {z:?} on {face:?}");
            }
        }
    }
}

#[test]
fn inference_points_on_cones_spheres_arcs_and_vertices() {
    use super::eval::inference_candidates;
    use noshape_kernel::{Surface, ShapeType};
    // Truncated cone: radius 10 mm at the bottom, 5 mm at 20 mm up, about
    // Y; the virtual sharp (apex) is 40 mm up, outside the part.
    let cone = revolved_studio(|sk| {
        let p = [DVec2::new(0.0, 0.0), DVec2::new(0.01, 0.0), DVec2::new(0.005, 0.02), DVec2::new(0.0, 0.02)];
        let ids: Vec<_> = p.iter().map(|q| sk.add_point(*q)).collect();
        for i in 0..4 {
            sk.add_line_between(ids[i], ids[(i + 1) % 4]).unwrap();
        }
    });
    // Sphere: half disc of radius 10 mm about Y.
    let sphere = revolved_studio(|sk| {
        sk.add_arc(DVec2::ZERO, DVec2::new(0.0, -0.01), DVec2::new(0.0, 0.01));
    });
    let f = doc_with(vec![cone, sphere, crate::demo_fab::revolve_studio(), block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let units = UnitPrefs::default();
    let face_of = |r: &crate::regen::RegenResult, want: fn(&Surface) -> bool| -> (BodyId, Reference) {
        for b in &r.context.bodies {
            for (i, n) in b.faces.iter().enumerate() {
                if b.shape.sub_shape(ShapeType::Face, i).ok().and_then(|s| s.face_surface().ok()).is_some_and(|k| want(&k)) {
                    return (b.id.clone(), Reference::Face((**n).clone()));
                }
            }
        }
        panic!("no such face")
    };
    // N4: conical face — bottom, middle and top of the axis; no virtual sharp (live audit 1943 (1)).
    let (cb, rc) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (_, cone_face) = face_of(&rc, |k| matches!(k, Surface::Cone { .. }));
    let pts = inference_candidates(&rc.context, Some(&cb), &cone_face, &units);
    assert_eq!(pts.len(), 3, "{:?}", pts.iter().map(|p| p.frame.origin).collect::<Vec<_>>());
    assert!(pts.iter().all(|p| p.frame.z().cross(DVec3::Z).length() < 1e-6), "Z along the cone axis");
    let mut zs: Vec<f64> = pts.iter().map(|p| p.frame.origin.z).collect();
    zs.sort_by(f64::total_cmp);
    assert!(zs.iter().zip([0.0, 0.01, 0.02]).all(|(z, w)| (z - w).abs() < 1e-6), "bottom, middle, top: {zs:?}");
    // N5: spherical face — its center.
    let (sb, rs) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (_, sphere_face) = face_of(&rs, |k| matches!(k, Surface::Sphere { .. }));
    let pts = inference_candidates(&rs.context, Some(&sb), &sphere_face, &units);
    assert_eq!(pts.len(), 1);
    assert!(pts[0].frame.origin.length() < 1e-6, "sphere center at the origin");
    // N8: an open arc edge — center, midpoint and both ends.
    let (ab, ra) = body_of(&mut ev, &f.doc, f.studios[2]);
    let b = ra.context.bodies.iter().find(|b| b.id == ab).unwrap();
    let arc = (0..b.edges.len())
        .find(|i| b.shape.sub_shape(ShapeType::Edge, *i).ok().and_then(|e| e.edge_info().ok()).is_some_and(|inf| !inf.closed && matches!(inf.curve, noshape_kernel::Curve::Circle { .. })))
        .map(|i| Reference::Edge((*b.edges[i]).clone()))
        .expect("an arc edge");
    let pts = inference_candidates(&ra.context, Some(&ab), &arc, &units);
    assert_eq!(pts.len(), 4, "center, midpoint, two ends: {:?}", pts.iter().map(|p| p.frame.origin).collect::<Vec<_>>());
    // N9: a block vertex — the point in the world axes (live behaviours "ui (10-26 b)": Z up, X along world X).
    let (bb, rb) = body_of(&mut ev, &f.doc, f.studios[3]);
    let blk = rb.context.bodies.iter().find(|b| b.id == bb).unwrap();
    let v = Reference::Vertex((*blk.vertices[0]).clone());
    let pts = inference_candidates(&rb.context, Some(&bb), &v, &units);
    assert_eq!(pts.len(), 1);
    assert!((pts[0].frame.z() - DVec3::Z).length() < 1e-9 && (pts[0].frame.x() - DVec3::X).length() < 1e-9, "{:?}", pts[0].frame);
}

#[test]
fn assembly_mass_properties_combine_parts_where_they_sit() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut b = part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.1, 0.0, 0.0), true);
    let q = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
    b.placement.rotation = [q.x, q.y, q.z, q.w];
    let asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), b], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m = super::analysis::assembly_mass_properties(&res, &[], &|_| Some(1000.0)).expect("parts");
    let p = &m.props;
    assert!((p.volume - 2.0 * 8e-6).abs() < 1e-12);
    let mass = 0.008;
    assert!((p.mass.unwrap() - 2.0 * mass).abs() < 1e-9);
    assert!((p.center_of_mass - DVec3::new(0.055, 0.015, 0.005)).length() < 1e-9, "{:?}", p.center_of_mass);
    let izz = 2.0 * (mass * (0.0016 + 0.0004) / 12.0 + mass * 0.00125);
    let ixx = mass * 0.0005 / 12.0 + mass * 0.0017 / 12.0 + 2.0 * mass * 0.000025;
    assert!((p.inertia.z_axis.z - izz).abs() < 1e-12, "Izz {}", p.inertia.z_axis.z);
    assert!((p.inertia.x_axis.x - ixx).abs() < 1e-12, "Ixx {}", p.inertia.x_axis.x);
    // One instance only, and a part without a material.
    let one = super::analysis::assembly_mass_properties(&res, &[InstanceId(2)], &|_| Some(1000.0)).unwrap();
    assert!((one.props.mass.unwrap() - mass).abs() < 1e-9);
    let missing = super::analysis::assembly_mass_properties(&res, &[], &|o| (o.top() == InstanceId(1)).then_some(1000.0)).unwrap();
    assert!(missing.props.mass.is_none());
    assert_eq!(missing.without_material.len(), 1);
    // A part's Mass override counts as its mass without a material (Onshape): each instance of the block weighs 1 kg
    // (it used to count as "no material").
    let mut doc = f.doc.clone();
    if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(f.studios[0]).map(|t| &mut t.content) {
        let p = ps.part_properties.entry(body.clone()).or_default();
        p.density = None;
        p.mass_override = Some(1.0);
    }
    let dens = super::analysis::part_densities(&doc, &asm, &res);
    let both = super::analysis::assembly_mass_properties(&res, &[], &|o| dens.get(&(o.path.clone(), o.body.clone())).copied().flatten()).unwrap();
    assert!(both.without_material.is_empty() && (both.props.mass.unwrap() - 2.0).abs() < 1e-9, "{:?}", both.props.mass);
    // Show calculation variance: every value gets a small, positive bound (live's floors: the centre's 1e-3 mm, one
    // bound for every inertia entry).
    let v = super::analysis::assembly_mass_variance(&res, &[], &|_| Some(1000.0)).expect("bounds");
    let small = |b: f64, x: f64| b > 0.0 && b <= 1e-3 * x.abs();
    assert!(small(v.volume, p.volume) && small(v.surface_area, p.surface_area) && small(v.mass.unwrap(), p.mass.unwrap()), "{v:?}");
    assert!((0..3).all(|i| (v.center_of_mass[i] - 1e-6).abs() < 1e-12), "{v:?}");
    let i = v.inertia.to_cols_array();
    assert!(small(i[0], p.inertia.z_axis.z) && i.iter().all(|x| *x == i[0]), "{v:?}");
}

#[test]
fn propagated_inputs_set_the_instances_configuration() {
    use super::config::{param, AsmConfiguredParam, ConfigTarget};
    use crate::configuration::ConfigValues;
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let mut asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body, DVec3::ZERO, true)], ..Default::default() };
    asm.configuration.inputs.push(super::config::new_list_input("size".into(), 1));
    asm.add_config_row("size", "Large", "large".into());
    // Input propagation: Block <1>'s own "size" follows the assembly's.
    let values = ["default", "large"].iter().map(|k| (k.to_string(), ParamValue::Text(k.to_string()))).collect();
    asm.configuration.configured.push(AsmConfiguredParam { input: "size".into(), target: ConfigTarget::Instance(InstanceId(1)), param: format!("{}size", param::INPUT_PREFIX), values });
    let key = |a: &Assembly| a.instances[0].source.clone().config_mut().and_then(|c| c.0.get("size").cloned());
    let mut cfg = ConfigValues::default();
    cfg.0.insert("size".into(), "large".into());
    assert_eq!(key(&asm.configured(&cfg)).as_deref(), Some("large"));
    cfg.0.insert("size".into(), "default".into());
    assert_eq!(key(&asm.configured(&cfg)).as_deref(), Some("default"));
}

/// The document's Part Studios as a Derived feature's sources (as the app's
/// `DocStudios`, without its caching).
#[derive(Debug)]
struct DocSources(Document);

impl crate::regen::derived::DerivedProvider for DocSources {
    fn context(&self, tab: &str) -> Option<std::sync::Arc<crate::regen::context::Context>> {
        let t = self.0.tabs.iter().find(|t| t.id.to_string() == tab)?;
        let TabContent::PartStudio(ps) = &t.content else { return None };
        Some(Regenerator::new().regenerate(ps, &ConfigValues::default(), &UnitPrefs::default(), &RegenOptions::default()).context)
    }
    fn version(&self, _tab: &str) -> u64 {
        0
    }
}

/// qa5 DER8: a Part Studio holding only derived parts lists them in Insert
/// (and they can be inserted): its regeneration finds the source studio.
#[test]
fn derived_parts_are_insertable() {
    let mut f = doc_with(vec![block_studio()]);
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut d = ps.new_feature("importDerived", &units).unwrap();
    d.params.set("partStudio", ParamValue::Text(f.studios[0].to_string()));
    ps.features.push(d);
    let derived_tab = f.doc.add_tab("Part Studio 2", TabContent::PartStudio(ps));
    // Without sources the derived feature can't make its part.
    let mut plain = AssemblyEvaluator::new();
    assert!(plain.studio(&f.doc, derived_tab, &ConfigValues::default()).unwrap().context.bodies.is_empty());
    let mut ev = AssemblyEvaluator::new();
    ev.set_studio_options(std::sync::Arc::new(|d: &Document| RegenOptions { derived: Some(std::sync::Arc::new(DocSources(d.clone()))), ..Default::default() }));
    let r = ev.studio(&f.doc, derived_tab, &ConfigValues::default()).unwrap();
    assert_eq!(r.context.bodies.len(), 1, "{:?}", r.display.features.iter().map(|x| (&x.status, &x.message)).collect::<Vec<_>>());
    assert!(!r.display.bodies.is_empty(), "listed in the Insert dialog");
}

/// [`DocSources`] that keeps what the evaluator offers and counts what it still has to regenerate itself.
struct OfferedSources {
    doc: DocSources,
    offered: std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<crate::regen::context::Context>>>,
    regenerated: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl std::fmt::Debug for OfferedSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OfferedSources")
    }
}

impl crate::regen::derived::DerivedProvider for OfferedSources {
    fn context(&self, tab: &str) -> Option<std::sync::Arc<crate::regen::context::Context>> {
        if let Some(c) = self.offered.lock().unwrap().get(tab) {
            return Some(c.clone());
        }
        self.regenerated.lock().unwrap().push(tab.to_string());
        let c = self.doc.context(tab)?;
        self.offered.lock().unwrap().insert(tab.to_string(), c.clone());
        Some(c)
    }
    fn offer(&self, tab: &str, _regen: &Regenerator, context: &std::sync::Arc<crate::regen::context::Context>) {
        self.offered.lock().unwrap().insert(tab.to_string(), context.clone());
    }
    fn version(&self, _tab: &str) -> u64 {
        0
    }
}

/// A cold open regenerates a studio's sources before it: one the assembly inserts too serves both, another is
/// regenerated once for all that derive from it, and studios that derive from each other don't hang it.
#[test]
fn derived_studios_wait_for_their_sources_once() {
    let mut f = doc_with(vec![block_studio(), plate_with_hole()]);
    let units = UnitPrefs::default();
    let derive = |from: &[TabId]| {
        let mut ps = PartStudio::new();
        for tab in from {
            let mut d = ps.new_feature("importDerived", &units).unwrap();
            d.params.set("partStudio", ParamValue::Text(tab.to_string()));
            ps.features.push(d);
        }
        ps
    };
    let (inserted, only_source) = (f.studios[0], f.studios[1]);
    let both = f.doc.add_tab("Both", TabContent::PartStudio(derive(&[only_source, inserted])));
    let plate = f.doc.add_tab("Plate", TabContent::PartStudio(derive(&[only_source])));
    let one = f.doc.add_tab("One", TabContent::PartStudio(PartStudio::new()));
    let other = f.doc.add_tab("Other", TabContent::PartStudio(derive(&[one])));
    let circle = derive(&[other]);
    f.doc.tab_mut(one).unwrap().content = TabContent::PartStudio(circle);

    let regenerated = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut ev = AssemblyEvaluator::new();
    let count = regenerated.clone();
    ev.set_studio_options(std::sync::Arc::new(move |d: &Document| RegenOptions {
        derived: Some(std::sync::Arc::new(OfferedSources { doc: DocSources(d.clone()), offered: Default::default(), regenerated: count.clone() })),
        ..Default::default()
    }));
    ev.prewarm(&f.doc, [both, plate, one, other, inserted].map(|t| (t, ConfigValues::default())).to_vec());
    assert_eq!(*regenerated.lock().unwrap(), [only_source.to_string()]);
    let bodies = |ev: &mut AssemblyEvaluator, tab| ev.studio(&f.doc, tab, &ConfigValues::default()).unwrap().context.bodies.len();
    assert_eq!((bodies(&mut ev, both), bodies(&mut ev, plate), bodies(&mut ev, inserted)), (2, 1, 1));
    assert_eq!(regenerated.lock().unwrap().len(), 1, "taken from the cache");
}

/// SPEED-ASM-OPEN: an assembly reopened from the store builds none of the studios its own only derive from
/// (asm-scissor-lift's took most of the 25 s it reopened in).
#[test]
fn studios_read_from_the_store_build_none_of_their_sources() {
    let dir = std::env::temp_dir().join(format!("noshape-asm-sources-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store: std::sync::Arc<dyn crate::regen::ResultStore> = std::sync::Arc::new(crate::regen::persist::DirStore { dir: dir.clone(), build: "test".into(), cap: 1 << 30 });
    let mut f = doc_with(vec![block_studio(), plate_with_hole()]);
    let mut tabs = Vec::new();
    for source in f.studios.clone() {
        let mut ps = PartStudio::new();
        let mut d = ps.new_feature("importDerived", &UnitPrefs::default()).unwrap();
        d.params.set("partStudio", ParamValue::Text(source.to_string()));
        ps.features.push(d);
        tabs.push(f.doc.add_tab("Derived", TabContent::PartStudio(ps)));
    }
    let open = || {
        let built = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let count = built.clone();
        let mut ev = AssemblyEvaluator::new();
        ev.set_studio_options(std::sync::Arc::new(move |d: &Document| RegenOptions {
            derived: Some(std::sync::Arc::new(OfferedSources { doc: DocSources(d.clone()), offered: Default::default(), regenerated: count.clone() })),
            ..Default::default()
        }));
        ev.set_result_store(Some(store.clone()));
        ev.prewarm(&f.doc, tabs.iter().map(|t| (*t, ConfigValues::default())).collect());
        let results: Vec<_> = tabs.iter().map(|t| ev.studio(&f.doc, *t, &ConfigValues::default()).unwrap()).collect();
        assert!(results.iter().all(|r| r.context.bodies.len() == 1));
        (built.lock().unwrap().len(), results.iter().filter(|r| r.from_store).count())
    };
    assert_eq!(open(), (2, 0), "the first opening builds both sources");
    crate::regen::persist::finish_keeping();
    assert_eq!(open(), (0, 2), "the second reads both studios and builds no source");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An evaluation makes the sources' regeneration options once, however many Part Studios need them (making them
/// clones the document and compiles its Feature Studios: per studio, asm-infento-subs' rebuild took 3× as long).
#[test]
fn an_evaluation_makes_the_sources_options_once() {
    let mut f = doc_with(vec![block_studio()]);
    let units = UnitPrefs::default();
    let mut derived = Vec::new();
    for n in 0..2 {
        let mut ps = PartStudio::new();
        let mut d = ps.new_feature("importDerived", &units).unwrap();
        d.params.set("partStudio", ParamValue::Text(f.studios[0].to_string()));
        ps.features.push(d);
        derived.push(f.doc.add_tab(&format!("Derived {n}"), TabContent::PartStudio(ps)));
    }
    let made = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut ev = AssemblyEvaluator::new();
    let counter = made.clone();
    ev.set_studio_options(std::sync::Arc::new(move |d: &Document| {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        RegenOptions { derived: Some(std::sync::Arc::new(DocSources(d.clone()))), ..Default::default() }
    }));
    let bodies: Vec<BodyId> = derived.iter().map(|t| body_of(&mut ev, &f.doc, *t).0).collect();
    made.store(0, std::sync::atomic::Ordering::Relaxed);
    let asm = Assembly {
        instances: vec![
            part_instance(1, "A <1>", derived[0], bodies[0].clone(), DVec3::ZERO, true),
            part_instance(2, "B <1>", derived[1], bodies[1].clone(), DVec3::new(0.1, 0.0, 0.0), true),
        ],
        ..Default::default()
    };
    ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(made.load(std::sync::atomic::Ordering::Relaxed), 1);
}

/// A part inserted from another document has what its Part Studio uses there: its Variable Studio's values and the
/// source of its Derived part (custom features the same way), the options for them made once for the document.
#[test]
fn a_part_of_another_document_finds_its_sources_there() {
    let units = UnitPrefs::default();
    let mut tall = block_studio();
    tall.features[1].params.set("depth", ParamValue::Expr(ExprValue::new("#h")));
    let mut o = doc_with(vec![tall, block_studio()]);
    let h = crate::variables::VariableDef {
        name: "h".into(),
        expr: ExprValue::new("25 mm"),
        kind: None,
        description: String::new(),
        description_expr: false,
        import: None,
        other_values: Default::default(),
    };
    o.doc.add_tab("Variable Studio 1", TabContent::VariableStudio(crate::variables::VariableStudio { variables: vec![h], ..Default::default() }));
    let mut tabs = vec![o.studios[0]];
    for name in ["Derived 1", "Derived 2"] {
        let mut ps = PartStudio::new();
        let mut d = ps.new_feature("importDerived", &units).unwrap();
        d.params.set("partStudio", ParamValue::Text(o.studios[1].to_string()));
        ps.features.push(d);
        tabs.push(o.doc.add_tab(name, TabContent::PartStudio(ps)));
    }
    let doc = std::sync::Arc::new(o.doc);
    let made = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = made.clone();
    let mut ev = AssemblyEvaluator::new();
    ev.set_external(std::sync::Arc::new(TestExternal { docs: tabs.iter().map(|t| (t.to_string(), doc.clone(), *t)).collect() }));
    ev.set_studio_options(std::sync::Arc::new(move |d: &Document| {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        RegenOptions { derived: Some(std::sync::Arc::new(DocSources(d.clone()))), ..Default::default() }
    }));
    let heights: Vec<f64> = tabs
        .iter()
        .map(|t| {
            let (_, r) = ev.external_studio(&t.to_string(), &ConfigValues::default()).expect("resolved");
            assert_eq!(r.context.bodies.len(), 1, "{:?}", r.display.features.iter().map(|x| (&x.status, &x.message)).collect::<Vec<_>>());
            let size = r.context.bodies[0].shape.bounding_box(false).expect("a block").size();
            size.z
        })
        .collect();
    assert!(heights.iter().zip([0.025, 0.01, 0.01]).all(|(a, b)| (a - b).abs() < 1e-6), "{heights:?}");
    assert_eq!(made.load(std::sync::atomic::Ordering::Relaxed), 1);
}

/// A new mate's Offset rotation defaults to "Rotate about X" (qa5 MT6: Fastened; live behaviours 1256, 19950:
/// Revolute too).
#[test]
fn a_new_mates_offset_rotates_about_x() {
    let c = |i: u64| MateConnectorRef::on(InstanceId(i), vec![], Reference::Origin);
    assert_eq!(Mate::new(MateId(1), "Fastened 1".into(), MateType::Fastened, c(1), c(2)).rotation_axis, 0);
    assert_eq!(Mate::new(MateId(2), "Revolute 1".into(), MateType::Revolute, c(1), c(2)).rotation_axis, 0);
}


/// ANSI tapping screws (ASME B18.6.4): every tip type regenerates (live's
/// component geometry: cones, blunt points, the D / G slots, the F flutes
/// and the BT / T quarter cut), and the BT cut's sphere has live's radius
/// (#8: c = (3L² − D²)/4L, R = L − c = 0.0883 in for L = 0.111, D = 0.164).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn tapping_screw_tips_regenerate() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Flat countersunk trim head tapping screw").expect("tapping screws in the catalogue");
    let mut spec = StandardSpec::new(c);
    spec.set_size("#8-#6");
    let tips: Vec<String> = c.params.iter().find(|p| p.label == "Tip type").unwrap().options.clone();
    assert_eq!(tips, ["A", "AB", "B", "BF", "BP", "BT", "C", "D", "F", "G", "T"]);
    for tip in &tips {
        spec.params.insert("Tip type".into(), tip.clone());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("tip {tip}: {e}"));
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        assert!(failed.is_empty(), "tip {tip}: {failed:?}");
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        assert!(body.shape.volume().unwrap() > 0.0, "tip {tip}");
        if tip == "BT" {
            let radii: Vec<f64> = (0..body.faces.len())
                .filter_map(|i| match body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
                    noshape_kernel::Surface::Sphere { radius, .. } => Some(radius / 0.0254),
                    _ => None,
                })
                .collect();
            assert!(radii.iter().any(|r| (r - 0.0883).abs() < 5e-4), "BT sphere radius (in): {radii:?}");
        }
    }
}

/// Tapping-screw Type III / Type VI recesses (live, behaviours.md "skb: Type
/// III / Type VI recess features"): a square / hexalobular wall with a 140°
/// cone bottom at the FSRules depth (the 0.002 in mouth fillet: see
/// `pan_head_tapping_screw_mouth_fillets`). Fillister #8: III 0.112 /
/// 0.075 in, VI Ø0.155 / Ø0.1094 / 0.055 in.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn tapping_screw_recesses_iii_and_vi() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for name in ["Fillister head tapping screw", "Oval countersunk head tapping screw"] {
        let c = CATALOGUE.iter().find(|c| c.name == name).expect("in the catalogue");
        let mut spec = StandardSpec::new(c);
        spec.set_size("#8");
        let mut volumes = Vec::new();
        for head in ["Type I", "Type III", "Type VI"] {
            spec.params.insert("Head type".into(), head.into());
            spec.fix_length();
            let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {head}: {e}"));
            let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
            assert!(failed.is_empty(), "{name} {head}: {failed:?}");
            let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
            volumes.push(body.shape.volume().unwrap());
            if head == "Type I" {
                continue;
            }
            let surfaces: Vec<noshape_kernel::Surface> = (0..body.faces.len()).filter_map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()).collect();
            // The 140° cone bottom (70° half angle) and the 0.002 in fillet.
            assert!(surfaces.iter().any(|s| matches!(s, noshape_kernel::Surface::Cone { half_angle, .. } if (half_angle.abs().to_degrees() - 70.0).abs() < 0.01)), "{name} {head}: cone bottom");
        }
        assert!(volumes.iter().all(|v| *v > 0.0), "{name}: {volumes:?}");
    }
}

/// Flat countersunk head tapping screw #8, Type VI (assembly.md LA54; live
/// skb-sc-geom): the 0.002 in mouth fillet on the Ø0.132 recess builds, 14
/// faces.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn flat_countersunk_type_vi_mouth_fillet() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Flat countersunk head tapping screw").expect("in the catalogue");
    let mut spec = StandardSpec::new(c);
    spec.set_size("#8");
    spec.params.insert("Head type".into(), "Type VI".into());
    spec.fix_length();
    let r = standard::regenerate(&spec).unwrap();
    let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
    let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(body.faces.len(), 14);
}

/// Pan head tapping screw #8, tip A (live skb-sc-geom): crown sphere
/// R 1.65·D = 0.2706 in, head Ø0.322 × 0.115 with an R0.015 edge fillet;
/// faces: Slot 10, Type III 19, Type VI 15.
#[test]
fn pan_head_tapping_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Pan head tapping screw").expect("in the catalogue");
    let mut spec = StandardSpec::new(c);
    spec.set_size("#8");
    spec.params.insert("Tip type".into(), "A".into());
    // Live: Type VI 15, Type III 19 with the 0.002 in mouth fillet (1 / 4
    // faces).
    for (head, faces) in [("Slot", 10), ("Type VI", 15), ("Type III", 19)] {
        spec.params.insert("Head type".into(), head.into());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{head}: {e}"));
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        assert!(failed.is_empty(), "{head}: {failed:?}");
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let surfaces: Vec<noshape_kernel::Surface> = (0..body.faces.len()).filter_map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()).collect();
        assert!(surfaces.iter().any(|s| matches!(s, noshape_kernel::Surface::Sphere { radius, .. } if (radius / 0.0254 - 0.2706).abs() < 1e-6)), "{head}: crown");
        assert!(surfaces.iter().any(|s| matches!(s, noshape_kernel::Surface::Torus { minor_radius, .. } if (minor_radius / 0.0254 - 0.015).abs() < 1e-6)), "{head}: edge fillet");
        let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for s in &surfaces {
            *kinds.entry(format!("{s:?}").split([' ', '(']).next().unwrap_or_default().to_string()).or_default() += 1;
        }
        assert_eq!(body.faces.len(), faces, "{head}: {kinds:?}");
    }
}

/// Live's Pan #8 Type VI 15 faces / Type III 19 faces include the 0.002 in
/// mouth fillet (1 / 4 TORUS-like faces).
#[test]
fn pan_head_tapping_screw_mouth_fillets() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Pan head tapping screw").expect("in the catalogue");
    let mut spec = StandardSpec::new(c);
    spec.set_size("#8");
    spec.params.insert("Tip type".into(), "A".into());
    for (head, faces) in [("Type VI", 15), ("Type III", 19)] {
        spec.params.insert("Head type".into(), head.into());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap();
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        assert_eq!(body.faces.len(), faces, "{head}");
    }
}

/// The remaining ANSI tapping screws (live, behaviours.md "skb (10-22 07:45)"):
/// #8 tip A face counts as live's geometry files (the 0.002 in mouth fillet
/// of Type III / VI included: FeatureScript's opFillet is the checked kernel
/// fillet). Flat countersunk: live's Type VI file (14 faces, its under-head
/// arc a torus); Slot / Type III counted the same way. Undercut heads stop the 41° cone at the head height with a flat
/// step; hex heads with a 30° top chamfer, the indent a Ø0.9 s dish; the hex
/// washer's disc under the hex.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn remaining_tapping_screws_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    // (head type, live's faces).
    type Heads = &'static [(&'static str, usize)];
    let cases: [(&str, Heads); 5] = [
        ("Flat countersunk head tapping screw", &[("Slot", 9), ("Type III", 18), ("Type VI", 14)]),
        ("Flat undercut countersunk head tapping screw", &[("Slot", 9), ("Type III", 18)]),
        ("Oval undercut countersunk head tapping screw", &[("Slot", 9), ("Type III", 18)]),
        ("Hex head tapping screw", &[("Plain", 16), ("Indent", 18), ("Slot", 20), ("Slot and indent", 24), ("Type VI", 27)]),
        ("Hex washer head tapping screw", &[("Plain", 18), ("Indent", 20), ("Slot", 22), ("Slot and indent", 26), ("Type VI", 29)]),
    ];
    let mut wrong = Vec::new();
    for (name, heads) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size("#8");
        spec.params.insert("Tip type".into(), "A".into());
        for (head, faces) in heads {
            spec.params.insert("Head type".into(), (*head).into());
            spec.params.remove("Threads/inch");
            spec.fix_length();
            let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {head}: {e}"));
            let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
            assert!(failed.is_empty(), "{name} {head}: {failed:?}");
            let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
            if body.faces.len() != *faces {
                wrong.push(format!("{name} {head}: {} faces, live {faces}", body.faces.len()));
            }
            // Flat countersunk Type VI: live's 14 (behaviours "skb (10-23
            // 03:30)") include the 0.002 in recess-mouth fillet, one OTHER
            // (B-spline) face of 0.00134 in².
            if name == "Flat countersunk head tapping screw" && *head == "Type VI" {
                let mouth: Vec<f64> = (0..body.faces.len())
                    .filter_map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok())
                    .filter(|f| matches!(f.face_surface(), Ok(noshape_kernel::Surface::BSpline { .. })))
                    .filter_map(|f| f.area().ok().map(|a| a / 0.0254 / 0.0254))
                    .collect();
                if mouth.len() != 1 || (mouth[0] - 0.00134).abs() > 0.000005 {
                    wrong.push(format!("{name} {head}: B-spline faces {mouth:?} in², live one of 0.00134"));
                }
            }
            // Overall height as live's geometry files (in; a slot can take the apex).
            let live_h = match (name, *head) {
                ("Flat undercut countersunk head tapping screw", _) => Some(1.25),
                ("Oval undercut countersunk head tapping screw", "Slot") => Some(1.3016),
                ("Oval undercut countersunk head tapping screw", "Type III") => Some(1.2963),
                ("Hex head tapping screw", _) => Some(1.36),
                ("Hex washer head tapping screw", _) => Some(1.391),
                _ => None,
            };
            if let Some(h) = live_h {
                let b = body.shape.bounding_box(true).unwrap();
                let got = (b.max.z - b.min.z) / 0.0254;
                if (got - h).abs() > 8e-4 {
                    wrong.push(format!("{name} {head}: height {got:.4} in, live {h}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}



/// Live's Type I (Phillips) recess (behaviours.md "skb (10-22 19:40)"): Hex #8
/// Type I = 63 faces, Hex washer 65; every face's area as live's face lists
/// (dom/skb-sc-typeI-facelists.json, in², sorted).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn hex_type_i_recess_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    const HEX: [f64; 63] = [4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 9.63e-05, 9.63e-05, 9.63e-05, 9.63e-05, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0002074, 0.0002074, 0.0002074, 0.0002074, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0025543, 0.0025543, 0.0025543, 0.0025543, 0.0053973, 0.0093266, 0.0129591, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.026083, 0.0330025, 0.0551999, 0.5420305];
    const HEX_WASHER: [f64; 65] = [4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 4.09e-05, 9.63e-05, 9.63e-05, 9.63e-05, 9.63e-05, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0001328, 0.0002074, 0.0002074, 0.0002074, 0.0002074, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.0009698, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.00117, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0018665, 0.0025543, 0.0025543, 0.0025543, 0.0025543, 0.0053973, 0.0093266, 0.0129591, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.0153244, 0.026083, 0.0338915, 0.0409883, 0.0551999, 0.0739908, 0.5420305];
    for (name, live) in [("Hex head tapping screw", &HEX[..]), ("Hex washer head tapping screw", &HEX_WASHER[..])] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap();
        let mut spec = StandardSpec::new(c);
        spec.set_size("#8");
        spec.params.insert("Tip type".into(), "A".into());
        spec.params.insert("Head type".into(), "Type I".into());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut areas: Vec<f64> = (0..body.faces.len()).map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() / 0.0254 / 0.0254).collect();
        areas.sort_by(f64::total_cmp);
        assert_eq!(areas.len(), live.len(), "{name}: {areas:?}");
        // Walls, floors, cone and head within 0.5 %; the 0.002 in fillets and the
        // arm ends they trim within 1.5 % (OCCT ends the fillets at the corners a
        // little differently from Parasolid).
        let off: Vec<(f64, f64)> = areas.iter().zip(live).filter(|(a, l)| (*a - *l).abs() > (l.abs() * 1.5e-2).max(2e-7)).map(|(a, l)| (*a, *l)).collect();
        assert!(off.is_empty(), "{name}: (ours, live) {off:?}");
    }
}

/// Live's Type I recipe on every other head (cross + kites cut from the floor
/// plane up through the head): every #8 regenerates, with the 20-edge mouth
/// fillet where OCCT makes it (flat tops; crowns need kern's checked fillet).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn type_i_recipe_regenerates_on_every_head() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, size) in [
        ("Pan head tapping screw", "#8"),
        ("Fillister head tapping screw", "#8"),
        ("Flat countersunk head tapping screw", "#8"),
        ("Flat undercut countersunk head tapping screw", "#8"),
        ("Oval countersunk head tapping screw", "#8"),
        ("Oval undercut countersunk head tapping screw", "#8"),
        ("Flat countersunk trim head tapping screw", "#8-#5"),
        ("Oval countersunk trim head tapping screw", "#8-#5"),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap();
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.params.insert("Tip type".into(), "A".into());
        spec.params.insert("Head type".into(), "Type I".into());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        assert!(failed.is_empty(), "{name}: {failed:?}");
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        // Recess 45 faces (25 while the crown's mouth fillet fails) + the head's own.
        assert!(body.faces.len() >= 29, "{name}: {} faces", body.faces.len());
        eprintln!("{name} Type I: {} faces", body.faces.len());
    }
}


/// Live's Type IA recess (behaviours.md "skb (10-22 19:40)", Pan #8): one arm
/// patterned 90°, the slot-angle core with its 28° cone, four 10° V-groove
/// wings, the 0.0059 in arm/core fillets: all 43 faces have live's areas.
#[test]
fn pan_type_ia_recess_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    const LIVE: [f64; 43] = [0.0003561, 0.0003561, 0.0003561, 0.0003561, 0.0003561, 0.0003561, 0.0003561, 0.0003561, 0.0003973, 0.0003973, 0.0003973, 0.0003973, 0.0003973, 0.0003973, 0.0003973, 0.0003973, 0.0005825, 0.0005825, 0.0005825, 0.0005825, 0.0014395, 0.0014395, 0.0014395, 0.0014395, 0.0014395, 0.0014395, 0.0014395, 0.0014395, 0.001689, 0.001689, 0.001689, 0.001689, 0.0024152, 0.0024152, 0.0024152, 0.0024152, 0.0075453, 0.014409, 0.0548267, 0.0551999, 0.0603092, 0.0675773, 0.5420305];
    let c = CATALOGUE.iter().find(|c| c.name == "Pan head tapping screw").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("#8");
    spec.params.insert("Tip type".into(), "A".into());
    spec.params.insert("Head type".into(), "Type IA".into());
    spec.params.remove("Threads/inch");
    spec.fix_length();
    let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{e}"));
    let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut areas: Vec<f64> = (0..body.faces.len()).map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() / 0.0254 / 0.0254).collect();
    areas.sort_by(f64::total_cmp);
    let near = |a: f64, l: f64| (a - l).abs() <= (l * 5e-3).max(2e-7);
    assert_eq!(areas.len(), LIVE.len(), "{areas:?}");
    let off: Vec<(f64, f64)> = areas.iter().zip(LIVE).filter(|(a, l)| !near(**a, *l)).map(|(a, l)| (*a, l)).collect();
    assert!(off.is_empty(), "(ours, live) {off:?}");
}

/// Live's Type IA recipe on every head that offers it (variants: wing length
/// L·1.25 / 1.125 / 1, V-groove or flat-floored wings, Fillister's one arm).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn type_ia_recipe_regenerates_on_every_head() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, size) in [
        ("Pan head tapping screw", "#8"),
        ("Fillister head tapping screw", "#8"),
        ("Flat countersunk head tapping screw", "#8"),
        ("Flat undercut countersunk head tapping screw", "#8"),
        ("Oval countersunk head tapping screw", "#8"),
        ("Oval undercut countersunk head tapping screw", "#8"),
        ("Flat countersunk trim head tapping screw", "#8-#5"),
        ("Oval countersunk trim head tapping screw", "#8-#5"),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap();
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.params.insert("Tip type".into(), "A".into());
        spec.params.insert("Head type".into(), "Type IA".into());
        spec.params.remove("Threads/inch");
        spec.fix_length();
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        assert!(failed.is_empty(), "{name}: {failed:?}");
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        assert!(body.faces.len() >= 20, "{name}: {} faces", body.faces.len());
        eprintln!("{name} Type IA: {} faces", body.faces.len());
    }
}



/// ANSI nuts and spring lock washers built from Onshape's own tables
/// (dom/skb-sc-comp) as live's B-rep (dom/skb-sc-geom, default size): face
/// types and total area (m²); lock nuts at live's smallest and largest size.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn ansi_nuts_and_lock_washers_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    type Case = (&'static str, &'static [(&'static str, usize)], f64);
    let cases: [Case; 7] = [
        ("Hex flat nut", &[("Cone", 8), ("Cylinder", 1), ("Plane", 8)], 7.898129e-3),
        ("Hex machine screw nut", &[("Cone", 14), ("Cylinder", 1), ("Plane", 8)], 4.520420e-5),
        ("Square nut", &[("Cone", 10), ("Cylinder", 1), ("Plane", 6)], 5.276197e-4),
        ("Hex slotted nut", &[("Cone", 19), ("Cylinder", 7), ("Plane", 25)], 4.755728e-4),
        ("Heavy hex slotted nut", &[("Cone", 13), ("Cylinder", 8), ("Plane", 31)], 6.322624e-4),
        ("Regular spring lock washer", &[("Cone", 2), ("Cylinder", 2), ("Plane", 2), ("Torus", 4)], 2.515125e-5),
        ("High collar spring lock washer", &[("Cone", 2), ("Cylinder", 2), ("Plane", 2), ("Torus", 4)], 2.258067e-5),
    ];
    // Lock nuts at the sizes live captured (their default bodies are placeholders).
    let sized: [(&str, &str, Case); 8] = [
        ("T-slot nut", "5/16", ("", &[("Cone", 2), ("Cylinder", 3), ("Plane", 14)], 8.159743e-4)),
        ("T-slot nut", "1-1/2", ("", &[("Cone", 2), ("Cylinder", 3), ("Plane", 14)], 1.994554e-2)),
        ("Hex lock nut", "#4-40", ("", &[("Cone", 8), ("Cylinder", 1), ("Plane", 8)], 1.082215e-4)),
        ("Hex lock nut", "4-4", ("", &[("Cone", 8), ("Cylinder", 1), ("Plane", 8)], 9.182168e-2)),
        ("Hex lock nut with nylon insert", "#2-56", ("", &[("Cone", 14), ("Cylinder", 3), ("Plane", 9), ("Torus", 1)], 1.379852e-4)),
        ("Hex lock nut with nylon insert", "1-1/2-6", ("", &[("Cone", 14), ("Cylinder", 3), ("Plane", 8), ("Torus", 1)], 1.237012e-2)),
        ("Hex thin lock nut with nylon insert", "#4-40", ("", &[("Cone", 14), ("Cylinder", 3), ("Plane", 9), ("Torus", 1)], 1.659259e-4)),
        ("Hex thin lock nut with nylon insert", "1-1/2-12", ("", &[("Cone", 14), ("Cylinder", 3), ("Plane", 9), ("Torus", 1)], 1.464824e-2)),
    ];
    let all = cases.iter().map(|(n, k, a)| (*n, None, *k, *a)).chain(sized.iter().map(|(n, size, (_, k, a))| (*n, Some(*size), *k, *a)));
    for (name, size, kinds, live_area) in all {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        if let Some(size) = size {
            spec.set_size(size);
        }
        let name = format!("{name} {}", spec.size);
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut got: std::collections::BTreeMap<String, usize> = Default::default();
        let mut area = 0.0;
        for i in 0..b.faces.len() {
            let f = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
            area += f.area().unwrap();
            *got.entry(format!("{:?}", f.face_surface().unwrap()).split([' ', '(']).next().unwrap().to_string()).or_default() += 1;
        }
        let want: std::collections::BTreeMap<String, usize> = kinds.iter().map(|(k, n)| (k.to_string(), *n)).collect();
        assert_eq!(got, want, "{name}");
        assert!((area / live_area - 1.0).abs() < 1e-3, "{name}: area {area} live {live_area}");
    }
}

/// DIN keys as live's B-rep (dom/skb-sc-geom, smallest and largest sizes):
/// along Y on the XY plane, round ends (Type A), tapered 1:100 from the -Y end.
#[test]
fn din_keys_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    // (DIN 6885-1's largest size, 440mm - 550mm, has no length list in live's
    // tables: its LENGTHS rows say "440mm - 500mm"; it is left out.)
    let cases: [(&str, &str, &str, usize, usize, f64); 5] = [
        ("DIN 6885-1 Parallel keys", "6mm - 8mm", "6", 2, 4, 5.084956e-5),
        ("DIN 6883 Tapered key", "22mm - 30mm", "20", 0, 6, 5.944080e-4),
        ("DIN 6883 Tapered key", "200mm - 230mm", "400", 0, 6, 5.440100e-2),
        ("DIN 6886 Stressed tapered key", "6mm - 8mm", "6", 2, 4, 5.042161e-5),
        ("DIN 6886 Stressed tapered key", "75mm - 85mm", "250", 2, 4, 1.748775e-2),
    ];
    for (name, size, length, cylinders, planes, live_area) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.length = Some(length.into());
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let (mut cyl, mut pl, mut area) = (0, 0, 0.0);
        for i in 0..b.faces.len() {
            let f = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
            area += f.area().unwrap();
            match f.face_surface().unwrap() {
                noshape_kernel::Surface::Cylinder { .. } => cyl += 1,
                noshape_kernel::Surface::Plane(_) => pl += 1,
                s => panic!("{name} {size}: {s:?}"),
            }
        }
        assert_eq!((cyl, pl), (cylinders, planes), "{name} {size}");
        assert!((area / live_area - 1.0).abs() < 1e-4, "{name} {size}: area {area} live {live_area}");
        // The thick end at -Y (live's taper falls towards +Y).
        let bb = b.shape.bounding_box(true).unwrap();
        assert!(bb.min.z.abs() < 1e-9 && (bb.max.y + bb.min.y).abs() < 1e-9, "{name} {size}: {bb:?}");
    }
    // Type AB (live's Extrude 1 regions): round at -Y, square at +Y.
    let c = CATALOGUE.iter().find(|c| c.name == "DIN 6885-1 Parallel keys").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.length = Some("6".into());
    spec.params.insert("Type".into(), "AB".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let round: Vec<f64> = (0..b.faces.len())
        .filter_map(|i| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().face_surface().unwrap() {
            noshape_kernel::Surface::Cylinder { origin, .. } => Some(origin.y),
            _ => None,
        })
        .collect();
    assert!(round.len() == 1 && round[0] < 0.0, "AB round end: {round:?}");
    // The chosen Type names the part as live ("Parallel key B x 2 x 2 x 6").
    let c = CATALOGUE.iter().find(|c| c.name == "DIN 6885-1 Parallel keys").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.length = Some("6".into());
    spec.params.insert("Type".into(), "B".into());
    assert_eq!(spec.part_name(), "Parallel key B x 2 x 2 x 6");
}

/// AS568 O-rings from live's table (inch: −001 is 0.029 in inside, 0.037 in
/// section) with live's four materials, Butyl first.
#[test]
fn as568_o_rings_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "AS568 D O-rings").unwrap();
    assert_eq!(c.materials(), ["Butyl", "Nitrile", "Silicone Rubber", "Teflon"]);
    let spec = StandardSpec::new(c);
    assert_eq!(spec.part_name(), "O-ring -001 (0.029 x 0.04)");
    assert!(spec.description().starts_with("O-ring -001 (0.029 x 0.04) Butyl"), "{}", spec.description());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let bb = b.shape.bounding_box(true).unwrap();
    // Outside diameter = inside + 2 sections; height = the section.
    assert!(((bb.max.x - bb.min.x) / 0.0254 - (0.029 + 2.0 * 0.037)).abs() < 1e-4, "{bb:?}");
    assert!(((bb.max.z - bb.min.z) / 0.0254 - 0.037).abs() < 1e-4, "{bb:?}");
    // ISO 3601-1: live's size names carry inside diameter x width (mm), shown
    // per size in the read-only Inside diameter / Width.
    let c = CATALOGUE.iter().find(|c| c.name == "ISO 3601-1:2012 O-rings for aerospace applications").unwrap();
    assert_eq!(c.materials(), ["Butyl", "Nitrile", "Silicone Rubber", "Teflon"]);
    let mut spec = StandardSpec::new(c);
    spec.set_size("-A0020 (2 x 1.8)");
    assert_eq!((spec.param("Inside diameter"), spec.param("Width")), ("2", "1.8"));
    let r = standard::regenerate(&spec).unwrap();
    let bb = r.context.body(&standard::part_body(&r).unwrap()).unwrap().shape.bounding_box(true).unwrap();
    assert!(((bb.max.x - bb.min.x) * 1e3 - (2.0 + 2.0 * 1.8)).abs() < 1e-3, "{bb:?}");
}

/// Sizes live lists but can't build (behaviours "skb (10-23 14:00)"): listed
/// in live's order with a message; no geometry.
#[test]
fn failing_standard_sizes_are_listed_with_live_errors() {
    use super::standard::CATALOGUE;
    let c = CATALOGUE.iter().find(|c| c.name == "Half dog point hex socket set screw").unwrap();
    let names = c.size_names();
    assert_eq!(&names[names.len() - 2..], ["1-8", "1-12"]);
    assert_eq!(c.failure("1-8"), Some("Not found."));
    assert!(c.size("1-8").is_none() && c.failure("7/8-9").is_none());
    let k = CATALOGUE.iter().find(|c| c.name == "DIN 6885-1 Parallel keys").unwrap();
    assert_eq!(k.size_names().last(), Some(&"440mm - 550mm"));
    assert_eq!(k.failure("440mm - 550mm"), Some("This size can't be built."));
}

/// NAS clinch nuts (live's raw /features): NASM 45938 with self-locking
/// threads (the tabs under the shank), NASM 45938/2 (hex on a pilot hex,
/// the bore's pilot end coned to the flats) and NASM 3214 (hex on a stepped
/// shank, Nut thickness rows); faces and total area (m²) of live's B-rep.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn nas_clinch_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let cases: [(&str, &str, usize, f64); 7] = [
        ("Self-locking clinch nut with self-locking threads NASM 45938", "1/4-20", 48, 5.543943691241644e-4),
        ("Self-locking clinch nut with self-locking threads NASM 45938", "3/8-16", 48, 1.0147442316561532e-3),
        ("Self-locking clinch nut without self-locking threads NASM 45938", "1/4-20", 37, 5.396039629105201e-4),
        ("Self-locking clinch nut without self-locking threads NASM 45938", "3/8-16", 37, 9.938981948384477e-4),
        ("Hex head self-locking clinch nut NASM 45938/2", "#6-32", 29, 2.3303731762714102e-4),
        ("Hex head self-locking clinch nut NASM 45938/2", "1/2-20", 29, 1.99182546955828e-3),
        ("Plain clinch flush nut NASM 3214", "#2-56", 15, 6.52275552151411e-5),
    ];
    for (name, size, faces, live_area) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        assert_eq!(spec.size, size, "{name}: size {size}");
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap()).sum();
        assert_eq!(b.faces.len(), faces, "{name} {size}");
        assert!((area / live_area - 1.0).abs() < 1e-4, "{name} {size}: area {area} live {live_area}");
    }
    let c = CATALOGUE.iter().find(|c| c.name == "Plain clinch flush nut NASM 3214").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("#6-32");
    spec.params.insert("Nut thickness".into(), "0.147".into());
    assert_eq!(spec.part_name(), "Plain clinch flush nut #6-32 x 0.147");
}

/// ANSI askew head bolt (live's raw /features): the 9.45° skewed square
/// head with its 25° corner cone, the shank filleted into it, the end
/// chamfer, the shank face split at the Thread length. Live's B-rep of 3/8-16
/// x 1 (thread 1): 15 faces, total area (m²).
#[test]
fn askew_head_bolt_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Askew head bolt").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("3/8-16");
    spec.length = Some("1".into());
    assert_eq!(c.thread_lengths(spec.size_row().unwrap(), "1.25"), ["1.25", "1"]);
    let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("askew: {e}"));
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap()).sum();
    assert_eq!(b.faces.len(), 15);
    assert!((area / 1.5118592461752917e-3 - 1.0).abs() < 1e-3, "askew area {area}");
}

/// B17.1 keys (live's raw /features + FSRules): parallel = the W x L x H box,
/// tapered = the side profile flat for W at +Y then 1/8 in per foot down to
/// -Y, extruded symmetric W; Type picks HEIGHT_SQR / HEIGHT_REC (only one
/// of them for narrow / wide keys). Faces and areas of live's B-rep at the
/// captures' lengths (8 in / 5 in).
#[test]
fn b17_keys_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let cases: [(&str, &str, &str, &str, usize, f64); 3] = [
        ("B17.1 Standard parallel key", "5/16 - 7/16", "Square", "8", 6, 1.9468207031250015e-3),
        ("B17.1 Standard parallel key", "26 - 30", "Rectangle", "8", 6, 1.6903192000000006e-1),
        ("B17.1 Tapered key", "5/16 - 7/16", "Square", "5", 7, 1.0561715809651172e-3),
    ];
    for (name, size, kind, length, faces, live_area) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        assert_eq!(spec.param("Type"), kind, "{name} {size}");
        spec.length = Some(length.into());
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap()).sum();
        assert_eq!(b.faces.len(), faces, "{name} {size}");
        assert!((area / live_area - 1.0).abs() < 1e-6, "{name} {size}: area {area} live {live_area}");
    }
    // Live's Length is a free text box: a typed length stays through size
    // changes and names the part ("… x 2.5").
    let c = CATALOGUE.iter().find(|c| c.name == "B17.1 Standard parallel key").unwrap();
    assert!(c.length_edit);
    let mut spec = StandardSpec::new(c);
    assert_eq!(spec.length.as_deref(), Some("1"));
    spec.length = Some("2.5".into());
    spec.set_size("26 - 30");
    assert_eq!(spec.part_name(), "Parallel key B17.1 7 x 5 x 2.5");
    let c = CATALOGUE.iter().find(|c| c.name == "B17.1 Tapered key").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("7/16 - 9/16");
    spec.params.insert("Type".into(), "Rectangle".into());
    assert_eq!(spec.part_name(), "Tapered key B17.1 0.125 x 0.09375 x 1");
    assert_eq!(c.failure("26 - 30"), Some("Not found."));
}

/// Retaining rings from live's raw /features (one sketch extruded symmetric):
/// faces and total area (m²) of live's B-rep at live's sizes, one mid-plane
/// connector.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn retaining_rings_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let cases: [(&str, &str, usize, f64); 19] = [
        ("External retaining ring DIN 471", "3", 16, 2.9818272413563026e-5),
        ("External retaining ring DIN 471", "20", 16, 4.335286134113179e-4),
        ("External retaining ring DIN 471", "300", 16, 2.9904218621879402e-2),
        ("External heavy retaining ring DIN 471", "15", 16, 3.8767709584080676e-4),
        ("External retaining ring ANSI", "1/8", 16, 1.7601329908219825e-5),
        ("External retaining ring ANSI", "10", 16, 2.9542221674196612e-2),
        // Internal rings by live's configuration (behaviours "skb (10-24)
        // rings / washers", dom/skb-sc-geom/*-cfg.json): A 12 faces, B 16, C 8.
        ("Internal retaining ring DIN 472", "8", 12, 9.06039056661354e-5),
        ("Internal retaining ring DIN 472", "20", 12, 3.530270066208348e-4),
        ("Internal retaining ring DIN 472", "50", 16, 1.736065747516791e-3),
        ("Internal retaining ring DIN 472", "165", 16, 1.2673866128864023e-2),
        ("Internal retaining ring DIN 472", "170", 8, 1.6487842814705427e-2),
        ("Internal retaining ring DIN 472", "300", 8, 3.598308846165846e-2),
        ("Internal heavy retaining ring DIN 472", "20", 12, 4.3285329774319357e-4),
        ("Internal heavy retaining ring DIN 472", "24", 12, 5.705149742541508e-4),
        ("Internal heavy retaining ring DIN 472", "25", 16, 6.296372798030354e-4),
        ("Internal heavy retaining ring DIN 472", "50", 16, 1.9563687460152457e-3),
        ("Internal heavy retaining ring DIN 472", "100", 16, 6.267662448717445e-3),
        ("Internal retaining ring ANSI", "1/4", 12, 4.179622202617048e-5),
        ("Internal retaining ring ANSI", "10", 16, 2.6929616519916714e-2),
    ];
    for (name, size, faces, live_area) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        assert_eq!(spec.size, size, "{name}: size {size}");
        let ps = standard::part_studio(&spec).unwrap();
        assert_eq!(ps.features.iter().filter(|f| f.type_id == "mateConnector").count(), 1, "{name}: one connector");
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap()).sum();
        assert_eq!(b.faces.len(), faces, "{name} {size}");
        assert!((area / live_area - 1.0).abs() < 1e-4, "{name} {size}: area {area} live {live_area}");
    }
}

/// ANSI internal/external tooth lock washers (live's raw /features): 8
/// inner slots and 16 (Type A) / 12 (Type B) outer teeth; the Outside
/// diameter select (FSRules DATA_AI_OUTSIDE_DIAMETER) sets OD and thickness.
/// Faces and volume (m³) of live's B-rep (bodydetails).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn internal_external_tooth_lock_washers_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    type Case<'a> = (&'a str, &'a str, Option<&'a str>, usize, Option<f64>);
    let cases: [Case; 3] = [
        ("Type A internal/external tooth lock washer", "#4", None, 98, Some(3.793605138737692e-8)),
        ("Type A internal/external tooth lock washer", "5/8", Some("1.975"), 98, Some(1.990116153548997e-6)),
        ("Type B internal/external tooth lock washer", "#4", None, 82, None),
    ];
    for (name, size, od, faces, live_volume) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        if let Some(od) = od {
            spec.params.insert("Outside diameter".into(), od.into());
        }
        assert_eq!(spec.param("Outside diameter"), od.unwrap_or("0.475"));
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        assert_eq!(b.faces.len(), faces, "{name} {size}");
        if let Some(v) = live_volume {
            let vol = b.shape.volume().unwrap();
            assert!((vol / v - 1.0).abs() < 1e-4, "{name} {size}: volume {vol} live {v}");
        }
    }
}

/// ANSI tooth lock washers from live's recipes (raw /features): straight
/// slots on radial lines, external from 1.05 (ID + OD) / 2, internal from the
/// bore to (ID + OD) / 2; faces and total area (m²) at live's sizes.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn tooth_lock_washers_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let cases: [(&str, &str, usize, f64); 10] = [
        ("Type A external tooth lock washer", "#3", 51, 4.713456e-5),
        ("Type A external tooth lock washer", "1", 51, 1.617386e-3),
        ("Type B external tooth lock washer", "#3", 43, 4.601603e-5),
        ("Type B external tooth lock washer", "1", 43, 1.599059e-3),
        ("Type A internal tooth lock washer", "#2", 43, 4.136907e-5),
        ("Type A internal tooth lock washer", "1-1/4", 43, 2.327614e-3),
        ("Type A heavy internal tooth lock washer", "1/4", 43, 2.951435e-4),
        ("Type A heavy internal tooth lock washer", "7/8", 43, 1.553333e-3),
        ("Type B internal tooth lock washer", "#2", 39, 4.083287e-5),
        ("Type B internal tooth lock washer", "1-1/4", 39, 2.313777e-3),
    ];
    for (name, size, faces, live_area) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        assert_eq!(spec.size, size, "{name}: size {size}");
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {size}: {e}"));
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap()).sum();
        assert_eq!(b.faces.len(), faces, "{name} {size}");
        assert!((area / live_area - 1.0).abs() < 1e-3, "{name} {size}: area {area} live {live_area}");
    }
}

/// Acorn high / low crown nuts 1/4-20 (live dom/skb-sc-geom, default): 26 faces
/// (CONE 14, PLANE 8, CYLINDER 2, TORUS 1, SPHERE 1); the crown's arc of
/// BODY_RADIUS is a spindle torus whose lemon part Parasolid reports with a
/// negative major radius (high: -3.429 / 8.636 mm, low: -1.143 / 6.35 mm), the
/// nose a sphere (1.524 / 2.794 mm).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn acorn_nut_crown_is_a_torus_like_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, major, minor, nose) in [("Acorn high crown nut", -3.429, 8.636, 1.524), ("Acorn low crown nut", -1.143, 6.35, 2.794)] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name} in the catalogue"));
        let mut spec = StandardSpec::new(c);
        spec.set_size("1/4-20");
        let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let body = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let surfaces: Vec<noshape_kernel::Surface> = (0..body.faces.len()).filter_map(|i| body.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()).collect();
        let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for s in &surfaces {
            *kinds.entry(format!("{s:?}").split([' ', '(']).next().unwrap_or_default().to_string()).or_default() += 1;
        }
        let want: std::collections::BTreeMap<String, usize> = [("Cone", 14), ("Plane", 8), ("Cylinder", 2), ("Torus", 1), ("Sphere", 1)].iter().map(|(k, n)| (k.to_string(), *n)).collect();
        assert_eq!(kinds, want, "{name}");
        let torus = surfaces.iter().find_map(|s| match s {
            noshape_kernel::Surface::Torus { major_radius, minor_radius, .. } => Some((*major_radius * 1e3, *minor_radius * 1e3)),
            _ => None,
        });
        let (a, b) = torus.unwrap();
        assert!((a - major).abs() < 1e-3 && (b - minor).abs() < 1e-3, "{name}: torus {a} / {b} mm, live {major} / {minor}");
        let sphere = surfaces.iter().find_map(|s| if let noshape_kernel::Surface::Sphere { radius, .. } = s { Some(*radius * 1e3) } else { None }).unwrap();
        assert!((sphere - nose).abs() < 1e-3, "{name}: nose {sphere} mm, live {nose}");
    }
}

/// DIN 985 nylon-insert thin nuts (qa: missing from the catalogue): live names
/// its sizes with the pitch ("M3x0.5", fine "M8x1", "M48X3"); each takes the
/// published table's row of its diameter (DIN 985:1987). Every size builds;
/// M8 is s 13 across the flats and 8 high (h max) as the table says.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn din_985_nuts_build_every_live_size() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Prevailing torque hex thin nut grade A & B DIN 985").expect("DIN 985 in the catalogue");
    let names: Vec<&str> = c.sizes.iter().map(|s| s.name.as_str()).collect();
    for want in ["M2x0.4", "M2.5x0.45", "M3x0.5", "M8x1.25", "M8x1", "M48X3"] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }
    // Live's B-rep (behaviours "skb (10-25) DIN 985"): 27 faces, their total
    // area and the volume (M48: the kernel's own integration once skipped
    // the internal edge the tangent collar leaves in each flat, -16 mm³).
    for (size, area, volume) in [("M2x0.4", 71.7929, Some(27.4414)), ("M8x1.25", 713.9754, Some(819.7291)), ("M8x1", 716.1122, Some(801.2191)), ("M48X3", 24805.5791, Some(149094.5953))] {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        assert_eq!(b.faces.len(), 27, "{size}");
        let total: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
        assert!((total - area).abs() < area * 1e-6 + 1e-3, "{size}: {total} mm², live {area}");
        if let Some(volume) = volume {
            let v = b.shape.volume().unwrap() * 1e9;
            assert!((v - volume).abs() < f64::max(1e-3, volume * 1e-7), "{size}: {v} mm³, live {volume}");
        }
    }
    let mut failures = Vec::new();
    for size in &names {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        match standard::regenerate(&spec) {
            Ok(r) if r.display.features.iter().all(|f| f.message.is_none()) => {}
            Ok(r) => failures.push(format!("{size}: {:?}", r.display.features.iter().filter_map(|f| f.message.clone()).collect::<Vec<_>>())),
            Err(e) => failures.push(format!("{size}: {e}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    let mut spec = StandardSpec::new(c);
    spec.set_size("M8x1.25");
    let r = standard::regenerate(&spec).unwrap();
    let bb = r.context.body(&standard::part_body(&r).unwrap()).unwrap().shape.bounding_box(true).unwrap();
    let (dx, dz) = ((bb.max.x - bb.min.x).min(bb.max.y - bb.min.y), bb.max.z - bb.min.z);
    assert!((dx - 0.013).abs() < 1e-6, "across flats {dx}");
    assert!((dz - 0.008).abs() < 1e-6, "height {dz}");
}

/// ISO 4762 socket head cap screw M6 x 20 against live's B-rep (dom/skb-sc-geom
/// Hex_socket_head_cap_screw_ISO_4762_M6, behaviours "skb (10-25) ISO 4762 /
/// ISO 10642 tables"): 23 faces, 755.5717 mm²; the head's top edge a 0.6 mm
/// torus, and under the head a cone from Ø6.8 over 0.68 mm (30.47°) with a
/// 0.25 mm torus at each end (majors 3.54299 and 3.25).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn iso_4762_cap_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::Surface;
    let c = CATALOGUE.iter().find(|c| c.name == "Hex socket head cap screw ISO 4762").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("M6");
    spec.length = Some("20".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let (mut total, mut tori, mut cones) = (0.0, 0, 0);
    for i in 0..b.faces.len() {
        let f = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        total += f.area().unwrap() * 1e6;
        match f.face_surface().unwrap() {
            Surface::Torus { .. } => tori += 1,
            Surface::Cone { .. } => cones += 1,
            _ => {}
        }
    }
    assert_eq!((b.faces.len(), tori, cones), (23, 3, 3));
    assert!((total - 755.5717).abs() < 1e-3, "{total} mm²");
    // Every size of live's table builds one solid.
    let mut failures = Vec::new();
    for size in c.sizes.iter().map(|s| s.name.clone()) {
        let mut spec = StandardSpec::new(c);
        spec.set_size(&size);
        match standard::regenerate(&spec) {
            Ok(r) if standard::part_body(&r).is_some() => {}
            Ok(r) => failures.push(format!("{size}: {:?}", r.display.features.iter().filter_map(|f| f.message.clone()).collect::<Vec<_>>())),
            Err(e) => failures.push(format!("{size}: {e}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// ISO 10642 socket countersunk head M6 x 20 against live's B-rep
/// (dom/skb-sc-geom Hex_socket_countersunk_head_screw_ISO_10642_M6): 20
/// faces, 601.1356 mm²; a Ø11.34 head with a 1.05 mm cylindrical rim over
/// the 90 degree cone, which a 0.25 mm torus (major 3.25) rounds into the
/// shank.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn iso_10642_countersunk_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Hex socket countersunk head screw ISO 10642").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("M6");
    spec.length = Some("20".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let total: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
    assert_eq!(b.faces.len(), 20);
    assert!((total - 601.1356).abs() < 1e-3, "{total} mm²");
    let mut failures = Vec::new();
    for size in c.sizes.iter().map(|s| s.name.clone()) {
        let mut spec = StandardSpec::new(c);
        spec.set_size(&size);
        match standard::regenerate(&spec) {
            Ok(r) if standard::part_body(&r).is_some() => {}
            Ok(r) => failures.push(format!("{size}: {:?}", r.display.features.iter().filter_map(|f| f.message.clone()).collect::<Vec<_>>())),
            Err(e) => failures.push(format!("{size}: {e}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Metric hex socket set screws against live's B-rep (behaviours "skb
/// (10-25) set screw sockets"): 12 faces each, a flat-bottomed socket
/// (shallow A on short screws), a 30 degree chamfer from the minor diameter
/// on top, and the flat or 120 degree cup point; live's volumes.
#[test]
fn iso_set_screws_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, size, len, volume) in [
        ("Flat point hex socket set screw ISO 4026", "M3", "4", 24.7018),
        ("Flat point hex socket set screw ISO 4026", "M6", "6", 144.1804),
        ("Flat point hex socket set screw ISO 4026", "M6", "30", 811.0731),
        ("Flat point hex socket set screw ISO 4026", "M12", "40", 4213.1173),
        ("Cup point hex socket set screw ISO 4029", "M6", "30", 799.7387),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap();
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.length = Some(len.into());
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = b.shape.volume().unwrap() * 1e9;
        assert_eq!(b.faces.len(), 12, "{name} {size}x{len}");
        assert!((v - volume).abs() < 1e-3, "{name} {size}x{len}: {v} mm³, live {volume}");
    }
}

/// ASME socket head cap screw 1/4-20 x 1 against live's B-rep (dom/skb-sc-geom
/// Socket_head_cap_screw_1-4-20, captured with the drilled(6) default: 27
/// faces, 909.9164 mm²): the 0.025 in 45 degree head chamfer, the 0.007 in
/// fillet torus under the head, the socket with its 120 degree drill point;
/// the plain Hex screw 21 faces.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn asme_socket_head_cap_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Socket head cap screw" && c.inch).unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("1/4-20");
    spec.length = Some("1".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    assert_eq!(b.faces.len(), 21);
    // Live's Drive type (REST FeatureScript on the component, DrillHole2/4/6):
    // Hex 21 faces 1178.4515 mm³; drilled(2) one hole, drilled(6) three.
    for (drive, faces, volume) in [("Hex", 21, 1178.4515), ("Hex drilled(2)", 23, 1173.2688), ("Hex drilled(6)", 27, 1162.9034)] {
        let mut spec = StandardSpec::new(c);
        spec.set_size("1/4-20");
        spec.length = Some("1".into());
        spec.params.insert("Drive type".into(), drive.into());
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = b.shape.volume().unwrap() * 1e9;
        assert_eq!(b.faces.len(), faces, "{drive}");
        // The capture is the drilled(6) screw: all 27 faces, 909.9164 mm².
        if drive == "Hex drilled(6)" {
            let total: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
            assert!((total - 909.9164).abs() < 1e-3, "{total} mm²");
        }
        // (Mass properties agree to a few 1e-6 of the volume with the holes'
        // cylinder intersections.)
        assert!((v - volume).abs() < volume * 5e-6, "{drive}: {v} mm³");
    }
    // A size without drilled heads offers only Hex.
    assert_eq!(c.size("#0-80").unwrap().values.get("Drive type").map(Vec::as_slice), Some(&["Hex".to_string()][..]));
}

/// ASME socket button and countersunk head cap screws against live's B-rep
/// and mass properties (dom/skb-sc-geom, behaviours "skb (10-26) ASME socket
/// button / countersunk heads"). Button: a sphere through the rim on top of
/// the HEAD_SIDE_HEIGHT cylinder, cut flat HEAD_DIAMETER / 2 across at the
/// head height; countersunk: an 82 degree cone tangent to the under-head
/// torus, its socket ending in a 140 degree drill point (the button's: 120).
/// Both end the bearing face at FILLET_TRANSITION_DIAMETER in a torus of
/// radius (FILLET_TRANSITION_DIAMETER - d) / 2.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn asme_socket_button_and_countersunk_screws_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, faces, cases) in [
        ("Socket button head cap screw", 21, [("#4-40", "0.5", 174.1654, 103.7091), ("1/4-20", "1", 777.9013, 1006.6053), ("1/2-13", "1.5", 2611.3755, 6423.2130)]),
        ("Socket countersunk head cap screw", 20, [("#4-40", "0.5", 166.5982, 97.2179), ("1/4-20", "1", 759.1454, 936.6143), ("1/2-13", "1.5", 2328.2045, 5392.5206)]),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
        for (size, length, area, volume) in cases {
            let mut spec = StandardSpec::new(c);
            spec.set_size(size);
            spec.length = Some(length.into());
            let r = standard::regenerate(&spec).unwrap();
            let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
            assert_eq!(b.faces.len(), faces, "{name} {size}");
            let total: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
            let v = b.shape.volume().unwrap() * 1e9;
            assert!((total - area).abs() < area * 1e-6, "{name} {size}: {total} mm²");
            assert!((v - volume).abs() < volume * 1e-6, "{name} {size}: {v} mm³");
        }
    }
}

/// ISO 7380 socket button head M6 x 20 against live's B-rep (dom/skb-sc-geom
/// M6x20, behaviours "skb (10-25) ISO 7380 dome"): 20 faces; the dome is a
/// sphere through the rim, cut flat at the head height (top plane out to
/// HEAD_TOP_DIA / 2 = 3 mm): sphere 111.4929, top 14.4179, hex walls 4.8036
/// each; 624.6237 mm² in all and 739.6215 mm³.
#[test]
fn iso_7380_button_head_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::Surface;
    let c = CATALOGUE.iter().find(|c| c.name == "Socket button head screw ISO 7380").unwrap();
    // Live's table brings M2, M2.5 and M18 too.
    for size in ["M2", "M2.5", "M18"] {
        assert!(c.size(size).is_some(), "{size}");
    }
    let mut spec = StandardSpec::new(c);
    spec.set_size("M6");
    spec.length = Some("20".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    assert_eq!(b.faces.len(), 20);
    let (mut total, mut sphere) = (0.0, 0.0);
    for i in 0..b.faces.len() {
        let f = b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap();
        let a = f.area().unwrap() * 1e6;
        total += a;
        if matches!(f.face_surface().unwrap(), Surface::Sphere { .. }) {
            sphere += a;
        }
    }
    assert!((sphere - 111.4929).abs() < 1e-3, "sphere {sphere} mm²");
    assert!((total - 624.6237).abs() < 1e-3, "{total} mm²");
    let v = b.shape.volume().unwrap() * 1e9;
    assert!((v - 739.6215).abs() < 1e-3, "{v} mm³");
}




/// Live's texts (docs/parity/workflow-assembly-sweep.md rows 1–5, 7, 8, 10, 12, 13, 28):
/// relations on mates of the wrong kind, a relation whose mate is gone or
/// failed, and a mate with both connectors on one instance.
#[test]
fn relation_and_mate_errors_use_live_texts() {
    use super::eval::relation_values;
    let err = |k, a, b| relation_values(k, a, b).unwrap_err();
    assert_eq!(err(RelationType::Gear, MateType::Slider, MateType::Revolute), "Gear relations require two rotational degrees of freedom.");
    assert_eq!(err(RelationType::RackAndPinion, MateType::Revolute, MateType::Revolute), "Rack and pinion relations require one translational degree of freedom and one rotational degree of freedom.");
    assert_eq!(err(RelationType::Screw, MateType::Revolute, MateType::Revolute), "Screw relations require one cylindrical mate.");
    assert_eq!(err(RelationType::Linear, MateType::Revolute, MateType::Revolute), "Linear relations require two translational degrees of freedom.");
    assert!(relation_values(RelationType::Gear, MateType::Revolute, MateType::Cylindrical).is_ok());

    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let hole = cylinder_face(&rp);
    let pf = cylinder_face(&rq);
    let gear = |mates: [MateId; 2]| Relation { id: MateId(40), name: "Gear 1".into(), relation_type: RelationType::Gear, mates, ratio: ExprValue::new("1"), reverse: false, suppressed: false, base: None, mate_paths: Default::default() };
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin.clone(), DVec3::ZERO, false),
            part_instance(3, "Pin <2>", f.studios[1], pin, DVec3::ZERO, false),
        ],
        mates: vec![
            mate(10, MateType::Revolute, conn(1, hole.clone(), Inference::MidAxis), conn(2, pf.clone(), Inference::MidAxis)),
            mate(11, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(3, pf.clone(), Inference::MidAxis)),
        ],
        relations: vec![gear([MateId(10), MateId(99)])],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.relations[0].message.as_deref(), Some("One or more mates in this relation do not exist."));
    // A mated instance fixed too: the mate fails, so does the relation.
    asm.relations = vec![gear([MateId(10), MateId(11)])];
    asm.instance_mut(InstanceId(3)).unwrap().fixed = true;
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.relations[0].message.as_deref(), Some("One or more mates in this relation are invalid."));
    // Both connectors on one instance.
    asm.instance_mut(InstanceId(3)).unwrap().fixed = false;
    asm.relations.clear();
    asm.mates.push(mate(12, MateType::Fastened, conn(2, pf.clone(), Inference::MidAxis), conn(2, pf.clone(), Inference::Centroid)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m12 = res.mates.iter().find(|m| m.id == MateId(12)).unwrap();
    assert_eq!(m12.message.as_deref(), Some("Mate connectors are on same instance."));
    // Two members of one group (row 13).
    asm.mates.pop();
    asm.groups.push(Group { id: MateId(50), name: "Group 1".into(), instances: vec![InstanceId(2), InstanceId(3)], suppressed: false, patterns: Vec::new(), hidden: false, offsets_left_out: false });
    asm.mates.push(mate(13, MateType::Fastened, conn(2, pf.clone(), Inference::Centroid), conn(3, pf.clone(), Inference::Centroid)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m13 = res.mates.iter().find(|m| m.id == MateId(13)).unwrap();
    assert_eq!(m13.message.as_deref(), Some("Mate cannot be added between member of same group."));
    // Tangent on the assembly Origin (row 10).
    asm.mates.pop();
    asm.groups.clear();
    asm.mates.push(mate(14, MateType::Tangent, conn(2, pf.clone(), Inference::Centroid), MateConnectorRef::on(InstanceId::ORIGIN, vec![], Reference::Origin)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m14 = res.mates.iter().find(|m| m.id == MateId(14)).unwrap();
    assert_eq!(m14.message.as_deref(), Some("Geometry is not supported for tangent mate."));
    // A Width mate with one width connector (row 8).
    asm.mates.pop();
    asm.mates.push(mate(15, MateType::Width, conn(2, pf.clone(), Inference::Centroid), conn(1, cylinder_face(&rp), Inference::Centroid)));
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let m15 = res.mates.iter().find(|m| m.id == MateId(15)).unwrap();
    assert_eq!(m15.message.as_deref(), Some("Two width mate connectors are required."));
    // The pin's part gone from its Part Studio (row 28, live E15): the
    // instance and the mate on its face.
    asm.mates.pop();
    let lost = BodyId { feature: crate::reference::FeatureId(9999), index: 0 };
    if let InstanceSource::Part { body, .. } = &mut asm.instance_mut(InstanceId(3)).unwrap().source {
        *body = lost;
    }
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let node = res.nodes.iter().find(|n| n.path == vec![InstanceId(3)]).expect("the instance row");
    assert_eq!(node.error.as_deref(), Some("Failed to resolve instance."));
    let m11 = res.mates.iter().find(|m| m.id == MateId(11)).unwrap();
    assert_eq!(m11.message.as_deref(), Some("Failed to resolve the instance for mate."));
}

/// Random assembly edits (seeded): mates of every type between random faces
/// and edges with random inferences, deleted mates, fixes, suppressions,
/// moves, drags and the mate-being-defined solve, each evaluated. Nothing
/// may panic and every solved placement stays finite. `ASM_FUZZ_SEEDS=a..b`
/// / `ASM_FUZZ_STEPS=n` widen it.
#[test]
#[ignore = "T2: fuzz"]
fn random_assembly_edits_never_panic() {
    let f = doc_with(vec![block_studio(), plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let parts: Vec<(TabId, BodyId, Vec<Reference>)> = f
        .studios
        .iter()
        .map(|&s| {
            let (b, r) = body_of(&mut ev, &f.doc, s);
            let body = &r.context.bodies[0];
            let refs = body.faces.iter().map(|n| Reference::Face((**n).clone())).chain(body.edges.iter().map(|n| Reference::Edge((**n).clone()))).collect();
            (s, b, refs)
        })
        .collect();
    let range = std::env::var("ASM_FUZZ_SEEDS").ok().and_then(|s| s.split_once("..").and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))).unwrap_or((1, 4));
    let steps: usize = std::env::var("ASM_FUZZ_STEPS").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    const TYPES: [MateType; 11] = [MateType::Fastened, MateType::Revolute, MateType::Slider, MateType::Planar, MateType::Cylindrical, MateType::PinSlot, MateType::Ball, MateType::Parallel, MateType::Tangent, MateType::Width, MateType::Fastened];
    const INFS: [Inference; 7] = [Inference::Centroid, Inference::Center, Inference::Midpoint, Inference::Vertex, Inference::TopAxis, Inference::MidAxis, Inference::BottomAxis];
    for seed in range.0..range.1 {
        eprintln!("seed {seed}");
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut rnd = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        let mut asm = Assembly::default();
        let mut next = 1u64;
        let mut log = Vec::new();
        for step in 0..steps {
            let t_step = std::time::Instant::now();
            let n = asm.instances.len();
            match if n < 2 { 0 } else { rnd(10) } {
                0 | 1 => {
                    let (s, b, _) = &parts[rnd(parts.len())];
                    let at = DVec3::new(rnd(200) as f64 - 100.0, rnd(200) as f64 - 100.0, rnd(100) as f64) * 1e-3;
                    asm.instances.push(part_instance(next, &format!("P <{next}>"), *s, b.clone(), at, n == 0));
                    log.push(format!("insert {next}"));
                    next += 1;
                }
                2..=4 => {
                    let t = TYPES[rnd(TYPES.len())];
                    let mut pick = |asm: &Assembly| {
                        let i = &asm.instances[rnd(asm.instances.len())];
                        let refs = &parts.iter().find(|p| matches!(&i.source, InstanceSource::Part { studio, .. } if *studio == p.0)).unwrap().2;
                        conn(i.id.0, refs[rnd(refs.len())].clone(), INFS[rnd(INFS.len())])
                    };
                    let (a, b) = (pick(&asm), pick(&asm));
                    let mut m = mate(next, t, a, b);
                    if t == MateType::Width {
                        m.extra = vec![pick(&asm), pick(&asm)];
                    }
                    m.flip_primary = rnd(2) == 0;
                    log.push(format!("mate {next} {t:?}"));
                    asm.mates.push(m);
                    next += 1;
                }
                5 if !asm.mates.is_empty() => {
                    let k = rnd(asm.mates.len());
                    log.push(format!("delete mate {}", asm.mates[k].id.0));
                    asm.mates.remove(k);
                }
                6 => {
                    let k = rnd(n);
                    asm.instances[k].fixed = !asm.instances[k].fixed;
                    log.push(format!("fix {}", asm.instances[k].id.0));
                }
                7 => {
                    let k = rnd(n);
                    asm.instances[k].suppressed = rnd(3) == 0;
                    log.push(format!("suppress {}", asm.instances[k].id.0));
                }
                // Groups: two instances (maybe already grouped or mated), or one gone.
                8 => {
                    let (a, b) = (asm.instances[rnd(n)].id, asm.instances[rnd(n)].id);
                    if a != b {
                        asm.groups.push(Group { id: MateId(next), name: format!("Group {next}"), instances: vec![a, b], suppressed: rnd(4) == 0, patterns: Vec::new(), hidden: false, offsets_left_out: false });
                        log.push(format!("group {next} {} {}", a.0, b.0));
                        next += 1;
                    }
                }
                9 if !asm.groups.is_empty() => {
                    let k = rnd(asm.groups.len());
                    log.push(format!("delete group {}", asm.groups[k].id.0));
                    asm.groups.remove(k);
                }
                _ => {}
            }
            let mut opts = SolveOptions::default();
            match rnd(4) {
                0 if !asm.instances.is_empty() => {
                    let i = asm.instances[rnd(asm.instances.len())].id;
                    opts.drags.push((i, DVec3::ZERO, DVec3::new(rnd(100) as f64, rnd(100) as f64, rnd(100) as f64) * 1e-3));
                }
                1 if !asm.mates.is_empty() => opts.only_mate = Some(asm.mates[rnd(asm.mates.len())].id),
                _ => {}
            }
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ev.evaluate(&f.doc, &asm, &opts, None)));
            let Ok(res) = res else { panic!("seed {seed} step {step} panicked; log: {log:?}") };
            if t_step.elapsed().as_secs_f64() > 2.0 {
                eprintln!("seed {seed} step {step}: evaluation took {:.1} s; log: {log:?}", t_step.elapsed().as_secs_f64());
            }
            for (id, p) in &res.solved.placements {
                assert!(p.translation.iter().chain(p.rotation.iter()).all(|v| v.is_finite()), "seed {seed} step {step}: {id:?} at {p:?}; log: {log:?}");
            }
            // Keep the solve, as the app does after an edit.
            for (id, p) in res.solved.placements.clone() {
                if let Some(i) = asm.instance_mut(id) {
                    i.placement = p;
                }
            }
        }
    }
}

/// Live (docs/parity/workflow-assembly-sweep.md row 9, E16): a mate
/// connector whose secondary axis is parallel to its primary axis fails with
/// Onshape's text.
#[test]
fn secondary_axis_parallel_to_the_primary_fails_as_live() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let top = face_with(&r, "CapEnd");
    let mut mc = AsmMateConnector::new(MateId(20), "Mate connector 1".into(), conn(1, top.clone(), Inference::Centroid));
    mc.secondary_axis = Some(conn(1, top, Inference::Centroid));
    let asm = Assembly { instances: vec![part_instance(1, "Block <1>", f.studios[0], body, DVec3::ZERO, true)], connectors: vec![mc], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert_eq!(res.connectors[0].message.as_deref(), Some("Failed to resolve mate connector. Secondary axis conflicts with primary axis."));
}

/// Live (docs/parity/workflow-assembly-sweep.md row 11): Replicate on a
/// plate whose only hole is the seed's says so in Onshape's words.
#[test]
fn replicate_with_nothing_to_match_says_so_as_live() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let mut asm = Assembly {
        instances: vec![part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true), part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.0, 0.05, 0.0), false)],
        mates: vec![mate(10, MateType::Revolute, conn(1, cylinder_face(&rp), Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    asm.patterns.push(InstancePattern { id: MateId(80), name: "Replicate 1".into(), kind: PatternKind::Replicate { mate: MateId(10), all_instances: false, scope: None, scope_refs: vec![] }, seeds: vec![InstanceId(2)], generated: vec![], suppressed: false, typed: Default::default() });
    let err = analysis::matched_targets(&res, &asm, &asm.patterns[0], &UnitPrefs::default()).unwrap_err();
    assert_eq!(err, "Selected target did not contain identical geometry.");
}

/// ISO 10512 fine-pitch prevailing torque nuts (missing from the catalogue,
/// skasm 10-27): live's table (dom/skb-sc-comp) through DIN 985's
/// prevailing-torque nut with live's bore (0.74 s), 90 degree countersinks and
/// 30 degree corner chamfers. Live's B-rep of M8 x 1 (behaviours "skasm
/// (2026-10-27) standard content gaps"): 27 faces, volume 935.290 –
/// 935.619 mm³ (/massproperties LOW bounds).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn iso_10512_nut_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Prevailing torque nut fine pitch ISO 10512").expect("ISO 10512 in the catalogue");
    let names: Vec<&str> = c.sizes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["M8 x 1", "M10 x 1", "M10 x 1.25", "M12 x 1.25", "M12 x 1.5", "M16 x 1.5", "M20 x 1.5", "M24 x 2", "M30 x 2", "M36 x 2"]);
    let mut spec = StandardSpec::new(c);
    spec.set_size("M8 x 1");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let v = b.shape.volume().unwrap() * 1e9;
    eprintln!("ISO 10512 M8 x 1: {} faces, {v} mm³", b.faces.len());
    assert_eq!(b.faces.len(), 27);
    assert!((935.290..=935.619).contains(&v), "{v} mm³, live 935.290 – 935.619");
    let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
    assert!((area - 804.0370).abs() < 1e-2, "{area} mm², live 804.0370");
    for size in &names {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        let r = standard::regenerate(&spec).unwrap();
        assert!(r.display.features.iter().all(|f| f.message.is_none()), "{size}");
    }
}

/// DIN 6908 conical spring lock washers (missing from the catalogue, skasm
/// 10-27): live's table; live builds a flat ring (M2.25: 2 planes, 2
/// cylinders, 12.149 mm³, behaviours "skasm (2026-10-27) standard content
/// gaps").
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn din_6908_washer_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Conical spring lock washer DIN 6908").expect("DIN 6908 in the catalogue");
    let names: Vec<&str> = c.sizes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["M2.25", "M2.75", "M3.2", "M3.6", "M4.55", "M5.5", "M7.4", "M9.3", "M11"]);
    let mut spec = StandardSpec::new(c);
    spec.set_size("M2.25");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let v = b.shape.volume().unwrap() * 1e9;
    assert_eq!(b.faces.len(), 4);
    assert!((12.144..=12.154).contains(&v), "{v} mm³, live 12.144 – 12.154");
}

/// ISO 10511 thin and ISO 7040 prevailing torque nuts on live's template
/// (behaviours "skasm (2026-10-27) standard content gaps", addendum 1488):
/// ISO 10512's (bore at the thread's minor diameter, 90 degree countersinks,
/// 30 degree corner chamfers on both faces, collar of diameter s with its
/// top rounded (h − m) 5/16 and its floor (h − m) 10/29 down) but the collar
/// bored 0.7 s as DIN 985. Live at the studios' defaults: 27 faces each;
/// M3 × 0.5 thin 69.461 – 69.504 mm³, 136.3028 mm²; M5 × 0.8 257.282 –
/// 257.396 mm³, 338.7503 mm².
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn iso_10511_and_7040_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, size, vol, live_area) in [("Prevailing torque nut thin ISO 10511", "M3", 69.461..=69.504, 136.3028), ("Prevailing torque nut ISO 7040", "M5", 257.282..=257.396, 338.7503)] {
        let c = CATALOGUE.iter().find(|c| c.name == name).expect(name);
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = b.shape.volume().unwrap() * 1e9;
        let area: f64 = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).sum();
        eprintln!("{name} {size}: {} faces, {v} mm³, {area} mm²", b.faces.len());
        assert_eq!(b.faces.len(), 27, "{name}");
        assert!(vol.contains(&v), "{name}: {v} mm³, live {vol:?}");
        assert!((area - live_area).abs() < 1e-2, "{name}: {area} mm², live {live_area}");
        for s in &c.sizes {
            let mut spec = StandardSpec::new(c);
            spec.set_size(&s.name);
            let r = standard::regenerate(&spec).unwrap();
            assert!(r.display.features.iter().all(|f| f.message.is_none()), "{name} {}", s.name);
        }
    }
}

/// Live's ANSI commercial taper pin B-rep (behaviours "skasm (2026-10-27)
/// standard content gaps (addendum): ANSI Commercial class taper pin B-rep",
/// request 1504): crowned ends (spheres of END_CROWN_RADIUS) and the 1:48
/// cone, three faces, centred on the origin along Z; volume and face areas.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn ansi_taper_pin_has_live_crowned_ends() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Commercial class taper pin").unwrap();
    for (size, length, vol, areas, zmax) in [("#7/0", "0.25", 11.855162..=11.865563, [1.73483, 2.08252, 30.35146], 3.34111), ("#4", "1", 761.465751..=761.632538, [28.04676, 33.74725, 485.6233], 13.44461)] {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.length = Some(length.into());
        assert_eq!(spec.part_name(), format!("Taper pin {size} x {length}"));
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = b.shape.volume().unwrap() * 1e9;
        let mut a: Vec<f64> = (0..b.faces.len()).map(|i| b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().area().unwrap() * 1e6).collect();
        a.sort_by(f64::total_cmp);
        let bb = b.shape.bounding_box(true).unwrap();
        eprintln!("{size} x {length}: {} faces {a:?}, {v} mm³, z {} .. {}", b.faces.len(), bb.min.z * 1e3, bb.max.z * 1e3);
        assert_eq!(b.faces.len(), 3, "{size}");
        assert!(vol.contains(&v), "{size}: {v} mm³, live {vol:?}");
        for (x, live) in a.iter().zip(areas) {
            assert!((x - live).abs() < 1e-3 * live, "{size}: face areas {a:?}, live {areas:?}");
        }
        assert!((bb.max.z * 1e3 - zmax).abs() < 1e-3 && (bb.min.z * 1e3 + zmax).abs() < 1e-3, "{size}: z {} .. {}, live +-{zmax}", bb.min.z * 1e3, bb.max.z * 1e3);
    }
}

/// DIN 923 slotted pan head screw with shoulder as live's component (behaviours
/// "skasm (2026-10-27) standard content gaps": M1.4 x 0.5 has 19 faces,
/// PLANE 8, CONE 4, CYLINDER 4, TORUS 3, 11.8897749 mm³ in 11.885 – 11.895);
/// the shoulder end at z = 0, the head above, the thread below; every size
/// regenerates.
#[test]
fn din_923_shoulder_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let c = CATALOGUE.iter().find(|c| c.name == "Slotted pan head screw with shoulder DIN 923").unwrap();
    assert_eq!(c.length_label(), "Shoulder length");
    let mut spec = StandardSpec::new(c);
    spec.set_size("M1.4");
    spec.length = Some("0.5".into());
    assert_eq!(spec.part_name(), "Slotted pan head screw with shoulder M1.4x0.30 x 0.5");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let v = b.shape.volume().unwrap() * 1e9;
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    let bb = b.shape.bounding_box(true).unwrap();
    assert_eq!(kinds, [("cone", 4), ("cylinder", 4), ("plane", 8), ("torus", 3)].into_iter().collect(), "{v} mm³");
    assert!((11.885..=11.895).contains(&v), "{v} mm³, live 11.8897749");
    assert!((bb.max.z * 1e3 - 1.4).abs() < 1e-6 && (bb.min.z * 1e3 + 2.2).abs() < 1e-6, "z {} .. {}", bb.min.z * 1e3, bb.max.z * 1e3);
    for s in &c.sizes {
        let mut spec = StandardSpec::new(c);
        spec.set_size(&s.name);
        let r = standard::regenerate(&spec).unwrap();
        assert!(standard::part_body(&r).is_some(), "{}", s.name);
    }
}

/// ISO 7379 socket head shoulder screw as live's component (behaviours
/// "skasm (2026-10-27) standard content gaps": 6.5 x 10 x M5 has 29 faces,
/// PLANE 17, CYLINDER 5, CONE 4, TORUS 3, 821.4534477 mm³ in 821.366 –
/// 821.541; live's name "Socket head shoulder screw 6.5 x 10 x M5x0.8").
#[test]
fn iso_7379_shoulder_screw_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let c = CATALOGUE.iter().find(|c| c.name == "Socket head shoulder screw ISO 7379").unwrap();
    let mut spec = StandardSpec::new(c);
    spec.set_size("6.5");
    assert_eq!(spec.length.as_deref(), Some("10"));
    assert_eq!(spec.part_name(), "Socket head shoulder screw 6.5 x 10 x M5x0.8");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let v = b.shape.volume().unwrap() * 1e9;
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 4), ("cylinder", 5), ("plane", 17), ("torus", 3)].into_iter().collect(), "{v} mm³");
    assert!((821.366..=821.541).contains(&v), "{v} mm³, live 821.4534477");
    for s in &c.sizes {
        let mut spec = StandardSpec::new(c);
        spec.set_size(&s.name);
        let r = standard::regenerate(&spec).unwrap();
        assert!(standard::part_body(&r).is_some(), "{}", s.name);
    }
}

/// DIN 7050 / 7051 / 967 cross recessed tapping screws with live's lists and
/// names ("Cross recessed flat head countersunk tapping screw ST2.2x4.5": the
/// length right after the size, as DIN EN ISO 7049's); every size regenerates.
#[test]
fn din_tapping_screws_have_live_lists_and_build() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, first, part) in [
        ("Cross recessed flat head countersunk tapping screw DIN 7050", "ST2.2", "Cross recessed flat head countersunk tapping screw ST2.2x4.5"),
        ("Cross recessed oval head raised countersunk tapping screw DIN 7051", "ST2.2", "Cross recessed oval head raised countersunk tapping screw ST2.2x4.5"),
        ("Cross recessed pan head tapping screw with collar DIN 967", "ST2.9", "Cross recessed pan head tapping screw with collar ST2.9x6.5"),
        ("Cross recessed pan head tapping screw DIN EN ISO 7049", "ST2.2", "Cross recessed pan head tapping screw ST2.2x4.5"),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).expect(name);
        let spec = StandardSpec::new(c);
        assert_eq!((spec.size.as_str(), spec.part_name()), (first, part.to_string()));
        for s in &c.sizes {
            let mut spec = StandardSpec::new(c);
            spec.set_size(&s.name);
            let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {}: {e}", s.name));
            assert!(standard::part_body(&r).is_some(), "{name} {}", s.name);
        }
    }
}

/// NAS 1129 self-clinching standoffs as live's components (behaviours
/// "skasm (2026-10-27) standard content gaps"): blind #2-56 x 0.312 = 17
/// faces (PLANE 11, CYLINDER 4, CONE 2), 101.0945282 mm³ in 101.073 –
/// 101.116, named with the hole depth; thru #2-56 = 18 faces (PLANE 11,
/// CYLINDER 5, CONE 2), named without the length; live's studio default
/// 96.4902037 mm³ has the minor diameter rounded to 0.067 in, the table's
/// 0.0667 gives 96.5725. Every size and length regenerates.
#[test]
fn nas_1129_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let faces = |b: &crate::regen::context::Body| {
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                _ => "other",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        kinds
    };
    for (name, length, part, kinds, vol) in [
        ("Self-clinching blind standoff NAS 1129", "0.312", "Self-clinching blind standoff #2-56 x 0.312 x 0.156", [("cone", 2), ("cylinder", 4), ("plane", 11)], 101.073..=101.116),
        ("Self-clinching thru standoff NAS 1129", "0.375", "Self-clinching thru standoff #2-56", [("cone", 2), ("cylinder", 5), ("plane", 11)], 96.55..=96.59),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap();
        let mut spec = StandardSpec::new(c);
        spec.length = Some(length.into());
        assert_eq!(spec.part_name(), part);
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let v = b.shape.volume().unwrap() * 1e9;
        assert_eq!(faces(b), kinds.into_iter().collect(), "{name}: {v} mm³");
        assert!(vol.contains(&v), "{name}: {v} mm³");
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{name} {} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{name} {} x {l}", s.name);
            }
        }
    }
}

/// NASM 45938/4 self-clinching flush nut as live's component (behaviours
/// "skasm (2026-10-27) standard content gaps": live's studio default, a 0.09 /
/// ax 0.0225, is 14 faces, PLANE 9, CONE 3, CYLINDER 2, 26.7785949 mm³ — the
/// same construction gives 27.1312 mm³ at the table's 0.091-UP row, ax
/// 0.028125); named with the chosen Sheet thickness's length ("… x 0.06",
/// "… x 0.09"); every size and Sheet thickness builds.
#[test]
fn nasm_45938_4_flush_nut_matches_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let c = CATALOGUE.iter().find(|c| c.name == "Self-clinching flush nut NASM 45938/4").unwrap();
    let mut spec = StandardSpec::new(c);
    assert_eq!(spec.part_name(), "Self-clinching flush nut #2-56 x 0.06");
    spec.params.insert("Sheet thickness".into(), "0.091-UP".into());
    assert_eq!(spec.part_name(), "Self-clinching flush nut #2-56 x 0.09");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let v = b.shape.volume().unwrap() * 1e9;
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 3), ("cylinder", 2), ("plane", 9)].into_iter().collect(), "{v} mm³");
    assert!((v - 27.131184).abs() < 1e-3, "{v} mm³");
    for s in &c.sizes {
        for t in s.values.get("Sheet thickness").into_iter().flatten() {
            let mut spec = StandardSpec::new(c);
            spec.set_size(&s.name);
            spec.params.insert("Sheet thickness".into(), t.clone());
            let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} {t}: {e}", s.name));
            assert!(standard::part_body(&r).is_some(), "{} {t}", s.name);
        }
    }
}

/// PEM® SO™ through-hole unthreaded standoffs as live's components and
/// dialog (behaviours "skasm (2026-10-29, P3) PEM® Insert dialog", request
/// 1591): the Material picks the part number's type code and the one finish;
/// names and descriptions as live's; Metric 3.1 x 6 = live's 23 faces (PLANE
/// 14, CYLINDER 7, CONE 2); every size and length of both builds.
#[test]
fn pem_so_unthreaded_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "SO™/SOS™/SOA™/SO4™ Through-hole unthreaded standoffs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    assert_eq!(metric.materials(), ["Stainless Steel", "Steel", "Aluminum", "Hardened Stainless Steel"]);
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM SOS-43.1-3".to_string(), "PEM SOS-43.1-3   Stainless Steel No finish".to_string()));
    spec.material = Some("Steel".into());
    assert_eq!(metric.finishes_for(spec.material()), ["Zinc plated"]);
    assert_eq!((spec.part_name(), spec.description()), ("PEM SO-43.1-3 ZI".to_string(), "PEM SO-43.1-3  ZI Steel Zinc plated".to_string()));
    spec.material = Some("Hardened Stainless Steel".into());
    assert_eq!(spec.part_name(), "PEM SO4-43.1-3");
    let mut spec = StandardSpec::new(metric);
    spec.set_size("3.6 (thick walled)");
    spec.length = Some("6".into());
    assert_eq!(spec.part_name(), "PEM SOS-83.6-6");
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(unified);
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM SO-4116-4 ZI");
    let mut spec = StandardSpec::new(metric);
    spec.length = Some("6".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 2), ("cylinder", 7), ("plane", 14)].into_iter().collect());
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® SO™ through-hole threaded standoffs (live's raw /features, crawl
/// names): "PEM SOS-M3-3", "PEM SOS-3.5M3-3" (thick walled), "PEM SO-440-4 ZI";
/// M3 x 10 (a 4 mm bore from the bottom) = live's studio default, 25 faces
/// (PLANE 15, CYLINDER 8, CONE 2); every size and length of both builds.
#[test]
fn pem_so_threaded_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "SO™/SOS™/SOA™/SO4™ Through-hole threaded standoffs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!(spec.part_name(), "PEM SOS-M3-3");
    spec.set_size("M3x0.50 (thick walled)");
    assert_eq!(spec.part_name(), "PEM SOS-3.5M3-3");
    let mut spec = StandardSpec::new(unified);
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM SO-440-4 ZI");
    let mut spec = StandardSpec::new(metric);
    spec.length = Some("10".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 2), ("cylinder", 8), ("plane", 15)].into_iter().collect());
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® BSO™ blind threaded standoffs (live's raw /features, crawl names):
/// "PEM BSOS-M3-6", "PEM BSOS-440-10"; M3 x 6 = live's studio default, 23
/// faces (PLANE 14, CYLINDER 7, CONE 2); every size and length builds.
#[test]
fn pem_bso_blind_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "BSO™/BSOS™/BSOA™/BSO4™ Blind threaded standoffs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    assert_eq!(StandardSpec::new(metric).part_name(), "PEM BSOS-M3-6");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM BSOS-440-10");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 2), ("cylinder", 7), ("plane", 14)].into_iter().collect());
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® TSO™ threaded standoffs for thin sheets (live's raw /features and
/// body details): "PEM TSOS-M25-200", "PEM TSOS-256-090"; M2.5 x 6 (STYLE A,
/// threaded through) = live's studio default, 24 faces (PLANE 14, CYLINDER 7,
/// CONE 3: both thread chamfers and the undercut's dc / 50); every size and
/// length builds (STYLE B lengths blind to a 118° point).
#[test]
fn pem_tso_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "TSO™/TSOS™/TSOA™/TSO4™ Threaded standoffs for thin sheets";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    assert_eq!(StandardSpec::new(metric).part_name(), "PEM TSOS-M25-200");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM TSOS-256-090");
    let mut spec = StandardSpec::new(metric);
    spec.length = Some("6".into());
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 3), ("cylinder", 7), ("plane", 14)].into_iter().collect());
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® TPS™ / TP4™ flush-head pilot pins (live's raw /features and body
/// details): the Type select names the part ("PEM TPS-3MM-8", "PEM
/// TP4-3MM-8", "PEM TPS-125-6"), the description as live's ("PEM TPS-3MM-8
/// Stainless Steel Passivated"); 3 x 8 = live's studio default, 17 faces
/// (CONE 5, CYLINDER 5, PLANE 4, TORUS 3); every size and length builds.
#[test]
fn pem_tps_pins_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "TPS™/TP4™ Flush-head pilot pins";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM TPS-3MM-8".to_string(), "PEM TPS-3MM-8   Stainless Steel Passivated".to_string()));
    spec.params.insert("Type".into(), "TP4™".into());
    assert_eq!(spec.part_name(), "PEM TP4-3MM-8");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM TPS-125-6");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 5), ("cylinder", 5), ("plane", 4), ("torus", 3)].into_iter().collect());
    // TPXS™: the same head, a 15° end taper (live 17 faces too).
    let tpxs = CATALOGUE.iter().find(|c| c.name == "TPXS™ Self-clinching pilot pins").unwrap();
    assert_eq!(StandardSpec::new(tpxs).part_name(), "PEM TPXS-3MM-16");
    let r = standard::regenerate(&StandardSpec::new(tpxs)).unwrap();
    assert_eq!(r.context.body(&standard::part_body(&r).unwrap()).unwrap().faces.len(), 17);
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® FH™ / FHS™ / FHA™ flush-head pins (live's raw /features and body
/// details): "PEM FHS-3MM-6" (stainless, Passivated), "PEM FH-3MM-6 ZI";
/// 3 x 6 = live's studio default, 82 faces (PLANE 39, CYLINDER 27, CONE 14,
/// TORUS 2: the 12 serration slots and the disc added back).
#[test]
fn pem_fh_pins_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "FH™/FHS™/FHA™ Flush-head pins";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM FHS-3MM-6".to_string(), "PEM FHS-3MM-6   Stainless Steel Passivated".to_string()));
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM FH-3MM-6 ZI");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM FHS-073-4");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 14), ("cylinder", 27), ("plane", 39), ("torus", 2)].into_iter().collect());
}

/// The slotted PEM® pins' and studs' every size, shortest and longest (T2: a
/// slotted part takes ~1–2 s to build).
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn pem_fh_pin_sizes_build() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for c in CATALOGUE.iter().filter(|c| c.name == "FH™/FHS™/FHA™ Flush-head pins" || c.name == "FH™/FHS™/FHA™ Flush-head studs" || c.name.starts_with("FH4™") || c.name.starts_with("FHL™") || c.name.starts_with("TFH™") || c.name.starts_with("HFLH™") || c.name.starts_with("HF") || c.name.starts_with("FHX™") || c.name.starts_with("SGPC™") || c.name.starts_with("S™/SS™") || c.name.starts_with("CLA™") || c.name.starts_with("SMPS™") || c.name.starts_with("SH™") || c.name.starts_with("S-RT™") || c.name.starts_with("SL™") || c.name == "H™ Nuts" || c.name.starts_with("HNL™")) {
        for s in &c.sizes {
            // (Nuts for thin sheets have no length.)
            let ls = if s.lengths.is_empty() { vec![None] } else { vec![s.lengths.first(), s.lengths.last()] };
            for l in ls {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = l.cloned();
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l:?}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l:?}", s.name);
            }
        }
    }
}

/// PEM® FH™ / FHS™ / FHA™ flush-head studs (live's raw /features and body
/// details): "PEM FHS-M2.5-6", "PEM FHS-256-4"; M8 offers no aluminum (live's
/// table); M2.5 x 6 = live's studio default, 82 faces (PLANE 39, CYLINDER 27,
/// CONE 14, TORUS 2).
#[test]
fn pem_fh_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "FH™/FHS™/FHA™ Flush-head studs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    assert_eq!(StandardSpec::new(metric).part_name(), "PEM FHS-M2.5-6");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM FHS-256-4");
    let mut spec = StandardSpec::new(metric);
    spec.set_size("M8x1.25");
    assert_eq!(metric.materials_for(spec.size_row()), ["Stainless Steel", "Steel"]);
    spec.material = Some("Aluminum".into());
    assert_eq!(spec.material(), "Stainless Steel", "a material the size lacks falls back");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 14), ("cylinder", 27), ("plane", 39), ("torus", 2)].into_iter().collect());
}

/// PEM® FH4™ / FHP™ flush-head studs for stainless sheets (live's raw
/// /features: FH studs' construction): "PEM FH4-M3-6", description "PEM
/// FH4-M3-6 Stainless Steel Passivated" (single spaces, live's crawl), FHP
/// for Hardened Stainless Steel, M6 stainless only; M3 x 6 = 82 faces.
#[test]
fn pem_fh4_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let name = "FH4™/FHP™ Flush-head studs for stainless steel sheets";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM FH4-M3-6".to_string(), "PEM FH4-M3-6 Stainless Steel Passivated".to_string()));
    spec.material = Some("Hardened Stainless Steel".into());
    assert_eq!(spec.part_name(), "PEM FHP-M3-6");
    spec.set_size("M6x1.00");
    assert_eq!(metric.materials_for(spec.size_row()), ["Stainless Steel"]);
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM FH4-440-4");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    assert_eq!(r.context.body(&standard::part_body(&r).unwrap()).unwrap().faces.len(), 82);
}

/// PEM® FHL™ / FHLS™ low-displacement head studs (live's body details): "PEM FHLS-M2.5-6", "PEM FHLS-256-4"; M2.5 x 6 = live's
/// studio default, 44 faces (PLANE 34, CYLINDER 5, CONE 4, TORUS 1).
#[test]
fn pem_fhl_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "FHL™/FHLS™ Flush, Low-displacement head studs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    assert_eq!(StandardSpec::new(metric).part_name(), "PEM FHLS-M2.5-6");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM FHLS-256-4");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 4), ("cylinder", 5), ("plane", 34), ("torus", 1)].into_iter().collect());
}

/// PEM® TFH™ / TFHS™ non-flush studs (live's raw /features and body details):
/// "PEM TFH-M3-6 ZI" / "PEM TFHS-M3-6" by material, "PEM TFHS-256-4"; M3 x 6 =
/// live's studio default, 53 faces (PLANE 27, CYLINDER 13, CONE 13).
#[test]
fn pem_tfh_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "TFH™/TFHS™ Non-flush studs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM TFH-M3-6 ZI");
    spec.material = Some("Stainless Steel".into());
    assert_eq!(spec.part_name(), "PEM TFHS-M3-6");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM TFHS-256-4");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 13), ("cylinder", 13), ("plane", 27)].into_iter().collect());
    // The thread start's split, from the head's underside: live's -2.44.
    let tops: Vec<f64> = (0..b.faces.len())
        .map(|i| b.shape.sub_shape(ShapeType::Face, i).unwrap())
        .filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. }))
        .map(|f| f.bounding_box(true).unwrap().max.z * 1e3)
        .collect();
    assert!(tops.iter().any(|z| (z - (-2.44)).abs() < 1e-3), "cylinder tops {tops:?}");
}

/// PEM® HFLH™ hard panel studs (live's raw /features and body details):
/// Hardened Alloy Steel only, "PEM HFLH-M5-15 ZI", description "PEM
/// HFLH-M5-15  ZI Hardened Alloy Steel Zinc plated", "PEM HFLH-032-8 ZI"; M5 x
/// 15 = live's studio default, 53 faces (PLANE 27, CYLINDER 12, TORUS 10, CONE
/// 4).
#[test]
fn pem_hflh_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let name = "HFLH™ Hard panel studs";
    let metric = CATALOGUE.iter().find(|c| c.name == name && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == name && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM HFLH-M5-15 ZI".to_string(), "PEM HFLH-M5-15  ZI Hardened Alloy Steel Zinc plated".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM HFLH-032-8 ZI");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 4), ("cylinder", 12), ("plane", 27), ("torus", 10)].into_iter().collect());
    // The thread start's split, from the head's underside: live's -3.95.
    let tops: Vec<f64> = (0..b.faces.len())
        .map(|i| b.shape.sub_shape(ShapeType::Face, i).unwrap())
        .filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. }))
        .map(|f| f.bounding_box(true).unwrap().max.z * 1e3)
        .collect();
    assert!(tops.iter().any(|z| (z - (-3.95)).abs() < 1e-3), "cylinder tops {tops:?}");
}

/// PEM® heavy-duty studs HFH™ / HFHS™ / HFHB™, HF109™, HFG8™, HFE™ / THFE™
/// (live's raw /features and body details): names by material ("PEM
/// HFHS-M5-15", "PEM HFH-M5-15 ZI", "PEM HFHB-M5-15 X"), one material for
/// HF109 / HFG8, HFE's Type select (THFE from M6, its own T_DIM); M5 x 15 =
/// live's studio default, 68 faces (PLANE 35, CYLINDER 19, CONE 12, TORUS 2).
#[test]
fn pem_heavy_duty_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let find = |name: &str, inch: bool| CATALOGUE.iter().find(|c| c.name.starts_with(name) && c.inch == inch).unwrap();
    let hfh = find("HFH™", false);
    let mut spec = StandardSpec::new(hfh);
    assert_eq!(spec.part_name(), "PEM HFHS-M5-15");
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM HFH-M5-15 ZI");
    spec.material = Some("Phosphor Bronze 510".into());
    assert_eq!(spec.part_name(), "PEM HFHB-M5-15 X");
    assert_eq!(StandardSpec::new(find("HFH™", true)).part_name(), "PEM HFHS-032-8");
    assert_eq!(StandardSpec::new(find("HF109", false)).part_name(), "PEM HF109-M5-15 ZI");
    assert_eq!(StandardSpec::new(find("HFG8", true)).part_name(), "PEM HFG8-032-8 ZI");
    let hfe = find("HFE™", false);
    let mut spec = StandardSpec::new(hfe);
    assert_eq!(spec.description(), "PEM HFE-M5-15  ZI Steel Zinc plated");
    assert_eq!(hfe.param_options(&hfe.params[0], spec.size_row()), ["HFE"]);
    spec.set_size("M6x1.00");
    spec.params.insert("Type".into(), "THFE".into());
    assert_eq!(spec.part_name(), "PEM THFE-M6-15 ZI");
    for (c, z) in [(hfh, -3.84), (find("HF109", false), -4.66), (hfe, -3.95)] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "other",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 12), ("cylinder", 19), ("plane", 35), ("torus", 2)].into_iter().collect(), "{}", c.name);
        // The thread start's split, from the head's underside (live's).
        let tops: Vec<f64> = (0..b.faces.len())
            .map(|i| b.shape.sub_shape(ShapeType::Face, i).unwrap())
            .filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. }))
            .map(|f| f.bounding_box(true).unwrap().max.z * 1e3)
            .collect();
        assert!(tops.iter().any(|t| (t - z).abs() < 1e-3), "{}: cylinder tops {tops:?}", c.name);
    }
}

/// PEM® FHX™ flush-head studs with the X-Press™ profile (live's raw
/// /features and body details): "PEM FH-X5-10 ZI", Hardened Carbon Steel /
/// Zinc Plated only; 5 mm x 10 = live's studio default, 85 faces (PLANE 39,
/// CYLINDER 28, CONE 16, TORUS 2).
#[test]
fn pem_fhx_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let c = CATALOGUE.iter().find(|c| c.name.starts_with("FHX™")).unwrap();
    let spec = StandardSpec::new(c);
    assert_eq!((spec.part_name(), spec.description()), ("PEM FH-X5-10 ZI".to_string(), "PEM FH-X5-10  ZI Hardened Carbon Steel Zinc Plated".to_string()));
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 16), ("cylinder", 28), ("plane", 39), ("torus", 2)].into_iter().collect());
}

/// PEM® SGPC™ swaging collar studs (live's raw /features and body details):
/// "PEM SGPC-M2.5-8", description "PEM SGPC-M2.5-8   Stainless Steel No
/// finish", "PEM SGPC-256-5"; M2.5 x 8 = live's studio default, 125 faces
/// (PLANE 61, CONE 58, CYLINDER 4, TORUS 2), the split at -2.9.
#[test]
fn pem_sgpc_studs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("SGPC™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("SGPC™") && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM SGPC-M2.5-8".to_string(), "PEM SGPC-M2.5-8   Stainless Steel No finish".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM SGPC-256-5");
    let r = standard::regenerate(&spec).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 58), ("cylinder", 4), ("plane", 61), ("torus", 2)].into_iter().collect());
    let tops: Vec<f64> = (0..b.faces.len())
        .map(|i| b.shape.sub_shape(ShapeType::Face, i).unwrap())
        .filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. }))
        .map(|f| f.bounding_box(true).unwrap().max.z * 1e3)
        .collect();
    assert!(tops.iter().any(|z| (z + 2.9).abs() < 1e-3), "cylinder tops {tops:?}");
}

/// PEM® DSOS™ / DSO™ threaded standoffs for close-to-edge applications
/// (live's raw /features and body details): "PEM DSOS-M3-6.35", "PEM
/// DSO-M3-6.35 ZI" for steel, "PEM DSOS-440-250"; M3 x 6.35 = live's studio
/// default, 97 faces (PLANE 88, CYLINDER 7, CONE 2).
#[test]
fn pem_dso_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("DSOS™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("DSOS™") && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!(spec.part_name(), "PEM DSOS-M3-6.35");
    spec.material = Some("Steel".into());
    assert_eq!(spec.part_name(), "PEM DSO-M3-6.35 ZI");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM DSOS-440-250");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "other",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 2), ("cylinder", 7), ("plane", 88)].into_iter().collect(), "{}", c.name);
    }
}

/// PEM® SOSG™ / SOAG™ grounding standoffs (live's raw /features and body
/// details): "PEM SOSG-3.5M3-3", "PEM SOAG-3.5M3-3" for aluminum, "PEM
/// SOSG-6440-4"; M3 x 3 = live's studio default, 115 faces (PLANE 108,
/// CYLINDER 5, CONE 2); every size and length builds.
#[test]
fn pem_sosg_standoffs_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("SOSG™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("SOSG™") && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!(spec.part_name(), "PEM SOSG-3.5M3-3");
    spec.material = Some("Aluminum".into());
    assert_eq!(spec.part_name(), "PEM SOAG-3.5M3-3");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM SOSG-6440-4");
    let r = standard::regenerate(&StandardSpec::new(metric)).unwrap();
    let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for i in 0..b.faces.len() {
        let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
            Surface::Plane(_) => "plane",
            Surface::Cone { .. } => "cone",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            _ => "other",
        };
        *kinds.entry(k).or_insert(0) += 1;
    }
    assert_eq!(kinds, [("cone", 2), ("cylinder", 5), ("plane", 108)].into_iter().collect());
    for c in [metric, unified] {
        for s in &c.sizes {
            for l in &s.lengths {
                let mut spec = StandardSpec::new(c);
                spec.set_size(&s.name);
                spec.length = Some(l.clone());
                let r = standard::regenerate(&spec).unwrap_or_else(|e| panic!("{} x {l}: {e}", s.name));
                assert!(standard::part_body(&r).is_some(), "{} x {l}", s.name);
            }
        }
    }
}

/// PEM® S™ / SS™ / CLS™ / CLSS™ / SP™ self-clinching nuts (live's raw
/// /features and body details): the Sheet thickness select (shank codes),
/// type codes by material and size ("PEM CLS-M2-0", "PEM S-M2-0 ZI", M5
/// "PEM SS-M5-0 ZI" / "PEM CLSS-M5-0", "PEM SP-M2-0"), M12 carbon steel only;
/// M8 / 5/16-18 at sheet 1.4 / 0.056 = live's studio defaults: 109 faces
/// (PLANE 92, CYLINDER 3, CONE 3, TORUS 2 and the "PEM" marking's 9 curved
/// walls, live's SWEEP: Open Sans 1.10's P 7 and M 2 segments).
#[test]
fn pem_s_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("S™/SS™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("S™/SS™") && c.inch).unwrap();
    assert_eq!(metric.length_label(), "Sheet thickness");
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM CLS-M2-0".to_string(), "PEM CLS-M2-0   Stainless Steel No finish".to_string()));
    spec.length = Some("1.4".into());
    assert_eq!(spec.part_name(), "PEM CLS-M2-2");
    spec.material = Some("Carbon Steel".into());
    assert_eq!(spec.part_name(), "PEM S-M2-2 ZI");
    spec.set_size("M5x0.80");
    assert_eq!(spec.part_name(), "PEM SS-M5-2 ZI");
    spec.material = Some("Stainless Steel".into());
    assert_eq!(spec.part_name(), "PEM CLSS-M5-2");
    spec.material = Some("Hardened Stainless Steel".into());
    spec.set_size("M2x0.40");
    assert_eq!(spec.part_name(), "PEM SP-M2-2");
    spec.set_size("M12x1.75");
    assert_eq!(metric.materials_for(spec.size_row()), ["Carbon Steel"]);
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM CLS-256-0");
    for (c, size, sheet) in [(metric, "M8x1.25", "1.4"), (unified, "5/16-18", "0.056")] {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.length = Some(sheet.into());
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 3), ("curved", 9), ("cylinder", 3), ("plane", 92), ("torus", 2)].into_iter().collect(), "{size}");
    }
}

/// PEM® CLA™ aluminum nuts and SMPS™ / SMPP™ nuts for thin sheets (live's
/// raw /features and body details): "PEM CLA-M2-1 Aluminum No finish", "PEM
/// SMPS-M2.5 Stainless Steel No finish" (no Sheet thickness select), "PEM
/// SMPP-M2.5"; at live's studio sizes 109 faces (CLA as S™; SMPS: chamfered
/// body edges, CONE 5, no TORUS).
#[test]
fn pem_cla_smps_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let find = |name: &str, inch: bool| CATALOGUE.iter().find(|c| c.name.starts_with(name) && c.inch == inch).unwrap();
    let (cla, smps) = (find("CLA™", false), find("SMPS™", false));
    let spec = StandardSpec::new(cla);
    assert_eq!(spec.description(), "PEM CLA-M2-1 Aluminum No finish");
    assert_eq!(StandardSpec::new(find("CLA™", true)).part_name(), "PEM CLA-256-1");
    let mut spec = StandardSpec::new(smps);
    assert!(smps.lengths(spec.size_row().unwrap()).is_empty());
    assert_eq!(spec.description(), "PEM SMPS-M2.5 Stainless Steel No finish");
    spec.material = Some("Hardened Stainless Steel".into());
    assert_eq!(spec.part_name(), "PEM SMPP-M2.5");
    assert_eq!(StandardSpec::new(find("SMPS™", true)).part_name(), "PEM SMPS-256");
    for (c, size, cones, torus) in [(cla, "M6x1.00", 3, 2), (find("CLA™", true), "#2-56", 3, 2), (smps, "M2.5x0.45", 5, 0), (find("SMPS™", true), "#2-56", 5, 0)] {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        let mut want: std::collections::BTreeMap<&str, i32> = [("cone", cones), ("curved", 9), ("cylinder", 3), ("plane", 92)].into_iter().collect();
        if torus > 0 {
            want.insert("torus", torus);
        }
        assert_eq!(kinds, want, "{} {size}", c.name);
    }
}

/// PEM® SH™ hard panel nuts (live's raw /features and body details): "PEM
/// SH-M6-1 X", description "PEM SH-M6-1  X Hardened Alloy Steel No finish",
/// "PEM SH-0420-1 X"; M6 / 1/4-20 = live's studio defaults: 148 faces (PLANE
/// 108, CYLINDER 3, CONE 5 and "PEM SH"'s 32 curved walls: P 7, M 2, S 23).
#[test]
fn pem_sh_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("SH™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("SH™") && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM SH-M6-1 X".to_string(), "PEM SH-M6-1  X Hardened Alloy Steel No finish".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM SH-0420-1 X");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 5), ("curved", 32), ("cylinder", 3), ("plane", 108)].into_iter().collect(), "{}", c.inch);
    }
}

/// PEM® S-RT™ free-running locknuts (live's raw /features and body details):
/// steel only, "PEM S-RTM3-0 ZI", M5 "PEM SS-RTM5-0 ZI", "PEM S-RT440-0 ZI";
/// at live's studio sizes 138 faces (PLANE 114, CYLINDER 3, CONE 3, TORUS 2,
/// "PEM RT"'s 16 curved walls).
#[test]
fn pem_s_rt_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("S-RT™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("S-RT™") && c.inch).unwrap();
    let mut spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM S-RTM3-0 ZI".to_string(), "PEM S-RTM3-0  ZI Steel Zinc plated".to_string()));
    spec.set_size("M5x0.8");
    assert_eq!(spec.part_name(), "PEM SS-RTM5-0 ZI");
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM S-RT440-0 ZI");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 3), ("curved", 16), ("cylinder", 3), ("plane", 114), ("torus", 2)].into_iter().collect(), "{}", c.inch);
    }
}

/// PEM® SL™ TRI-DENT® prevailing torque locknuts (live's raw /features and
/// body details): steel only, "PEM SL-M3-1 ZI", "PEM SL-440-1 ZI"; at live's
/// studio sizes 121 faces (PLANE 104 with the 3 triangular pockets, CYLINDER
/// 3, CONE 5, "PEM"'s 9 curved walls).
#[test]
fn pem_sl_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("SL™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("SL™") && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM SL-M3-1 ZI".to_string(), "PEM SL-M3-1  ZI Steel Zinc plated".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM SL-440-1 ZI");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 5), ("curved", 9), ("cylinder", 3), ("plane", 104)].into_iter().collect(), "{}", c.inch);
    }
}

/// PEM® H™ nuts (live's raw /features and body details): one size, steel
/// only, "PEM H-M10 ZI" / "PEM H-M10  ZI Steel Zinc plated", "PEM H-0616 ZI";
/// 109 faces (CYLINDER 51 with the ring's 24 scallops, PLANE 44, CONE 3,
/// TORUS 2, "PEM"'s 9 curved walls).
#[test]
fn pem_h_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name == "H™ Nuts" && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name == "H™ Nuts" && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM H-M10 ZI".to_string(), "PEM H-M10  ZI Steel Zinc plated".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM H-0616 ZI");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 3), ("curved", 9), ("cylinder", 51), ("plane", 44), ("torus", 2)].into_iter().collect(), "{}", c.inch);
    }
}

/// PEM® HNL™ prevailing torque locknuts (live's raw /features and body
/// details): carbon steel only, "PEM HNL-M6 LZ" / "PEM HNL-M6  LZ Carbon
/// Steel Zinc plated", "PEM HNL-0420 LZ"; M6 / 1/4-20 = live's studio
/// defaults: 120 faces (PLANE 54, CYLINDER 51, CONE 5 with the coned tabs,
/// TORUS 1, "PEM"'s 9 curved walls).
#[test]
fn pem_hnl_nuts_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    use noshape_kernel::{ShapeType, Surface};
    let metric = CATALOGUE.iter().find(|c| c.name.starts_with("HNL™") && !c.inch).unwrap();
    let unified = CATALOGUE.iter().find(|c| c.name.starts_with("HNL™") && c.inch).unwrap();
    let spec = StandardSpec::new(metric);
    assert_eq!((spec.part_name(), spec.description()), ("PEM HNL-M6 LZ".to_string(), "PEM HNL-M6  LZ Carbon Steel Zinc plated".to_string()));
    assert_eq!(StandardSpec::new(unified).part_name(), "PEM HNL-0420 LZ");
    for c in [metric, unified] {
        let r = standard::regenerate(&StandardSpec::new(c)).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let mut kinds = std::collections::BTreeMap::new();
        for i in 0..b.faces.len() {
            let k = match b.shape.sub_shape(ShapeType::Face, i).unwrap().face_surface().unwrap() {
                Surface::Plane(_) => "plane",
                Surface::Cone { .. } => "cone",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Torus { .. } => "torus",
                _ => "curved",
            };
            *kinds.entry(k).or_insert(0) += 1;
        }
        assert_eq!(kinds, [("cone", 5), ("curved", 9), ("cylinder", 51), ("plane", 54), ("torus", 1)].into_iter().collect(), "{}", c.inch);
    }
}

/// PEM®'s read-only rows (behaviours "skasm (2026-10-29) PEM® Insert
/// dialog"): Hole size follows Size ("4.22 (+.08)", 3.6 thick walled "7.12
/// (+.08)"), Recommended sheet material follows Material (Steel/Aluminum,
/// Aluminum, SO4 Stainless Steel); studs have no Recommended row.
#[test]
fn pem_hole_size_and_recommended_rows_as_live() {
    use super::standard::{CATALOGUE, StandardSpec};
    let so = CATALOGUE.iter().find(|c| c.name == "SO™/SOS™/SOA™/SO4™ Through-hole unthreaded standoffs" && !c.inch).unwrap();
    let mut spec = StandardSpec::new(so);
    assert_eq!(spec.size_row().unwrap().hole_size.as_deref(), Some("4.22 (+.08)"));
    spec.set_size("3.6 (thick walled)");
    assert_eq!(spec.size_row().unwrap().hole_size.as_deref(), Some("7.12 (+.08)"));
    let rec: Vec<_> = ["Stainless Steel", "Steel", "Aluminum", "Hardened Stainless Steel"].iter().map(|m| so.recommended(m)).collect();
    assert_eq!(rec, [Some("Steel/Aluminum"), Some("Steel/Aluminum"), Some("Aluminum"), Some("Stainless Steel")]);
    let cla = CATALOGUE.iter().find(|c| c.name.starts_with("CLA™") && !c.inch).unwrap();
    assert_eq!(cla.recommended("Aluminum"), Some("Aluminum"));
    let fh = CATALOGUE.iter().find(|c| c.name == "FH™/FHS™/FHA™ Flush-head studs" && !c.inch).unwrap();
    assert!(fh.sizes.iter().all(|s| s.hole_size.is_some()));
    assert_eq!(fh.recommended("Stainless Steel"), None);
}

/// ANSI commercial taper pins and slotted spring pins with live's whole size
/// lists (its FSRules tables, behaviours "skasm (2026-10-27) standard content
/// gaps": taper pins from #7/0, spring pins with 9/64, 5/8, 3/4); every size
/// regenerates.
#[test]
#[ignore = "T2: standard content vs live (P3 long tail; slow)"]
fn ansi_taper_and_spring_pin_sizes_match_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    for (name, live) in [
        ("Commercial class taper pin", &["#7/0", "#6/0", "#5/0", "#4/0", "#3/0", "#2/0", "#0", "#1", "#2", "#3", "#4", "#5", "#6", "#7", "#8", "#9", "#10", "#11", "#12", "#13", "#14"][..]),
        ("Slotted spring pin", &["1/16", "5/64", "3/32", "1/8", "9/64", "5/32", "3/16", "7/32", "1/4", "5/16", "3/8", "7/16", "1/2", "5/8", "3/4"][..]),
    ] {
        let c = CATALOGUE.iter().find(|c| c.name == name).expect(name);
        let names: Vec<&str> = c.sizes.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, live, "{name}");
        for s in &c.sizes {
            let mut spec = StandardSpec::new(c);
            spec.set_size(&s.name);
            let r = standard::regenerate(&spec).unwrap();
            assert!(r.display.features.iter().all(|f| f.message.is_none()), "{name} {}", s.name);
            assert!(standard::part_body(&r).is_some(), "{name} {}", s.name);
        }
    }
}

/// INSTANCE-NAME-STALE (live behaviours "Replace instance": the instance
/// name follows the part name + <n>): a renamed part renames its instances.
#[test]
fn instances_follow_their_part_name() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let asm = Assembly {
        instances: vec![part_instance(1, "Part 1 <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Part 1 <2>", f.studios[0], body.clone(), DVec3::X, false)],
        ..Default::default()
    };
    let tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(asm)));
    assert!(crate::assembly::follow_part_names(&mut f.doc, f.studios[0]).is_empty(), "no own names yet");
    if let Some(TabContent::PartStudio(ps)) = f.doc.tab_mut(f.studios[0]).map(|t| &mut t.content) {
        ps.part_properties.entry(body).or_default().name = Some("Pin".into());
    }
    assert_eq!(crate::assembly::follow_part_names(&mut f.doc, f.studios[0]), vec![tab]);
    let Some(TabContent::Assembly(a)) = f.doc.tab(tab).map(|t| &t.content) else { panic!() };
    assert_eq!(a.instances.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["Pin <1>", "Pin <2>"]);
}


/// Copy Flat pattern, pasted into an assembly (live request 1605): a Part
/// instance of the flat itself, "Flat pattern of Part 1", the sheet in its
/// flat place (80 × 60 plate, 2 mm: the flat view's solid, z −2 … 0).
#[test]
fn a_flat_pattern_instance_is_the_flat() {
    let units = UnitPrefs::default();
    let mut sk = noshape_sketch::Sketch::new();
    rect(&mut sk, 0.0, 0.0, 0.08, 0.06);
    let mut ps = PartStudio::new();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sid = sketch.id;
    ps.features.push(sketch);
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let key = r.display.sketches[0].regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).unwrap().key.clone();
    let mut sm = ps.new_feature("sheetMetalStart", &units).unwrap();
    sm.params.set("process", ParamValue::Enum("THICKEN".into()));
    sm.params.set("regions", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key }]));
    sm.params.set("thickness", ParamValue::Expr(ExprValue::new("2 mm")));
    ps.features.push(sm);
    let f = doc_with(vec![ps]);
    let mut ev = AssemblyEvaluator::new();
    let (part, _) = body_of(&mut ev, &f.doc, f.studios[0]);
    let flat = crate::sheetmetal::flat_body_id(&part);
    let asm = Assembly { instances: vec![part_instance(1, "Flat pattern of Part 1 <1>", f.studios[0], flat.clone(), DVec3::ZERO, true)], ..Default::default() };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.nodes[0].error.is_none(), "{:?}", res.nodes[0].error);
    let o = res.occurrences.iter().find(|o| o.body == flat).expect("the flat's occurrence");
    let b = o.local_bounds.expect("bounds");
    let size = (b.1 - b.0) * 1e3;
    assert!(o.body_name == "Flat pattern of Part 1" && (size - DVec3::new(80.0, 60.0, 2.0)).length() < 1e-3, "{} {size:?}", o.body_name);
}

/// The mate memo a preparation keeps between solves (each drag step reuses
/// the residuals and values of mates whose bodies didn't move) changes
/// nothing: drag steps through one preparation give exactly what fresh
/// preparations give for the same steps.
#[test]
fn the_mate_memo_changes_nothing() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    // Two stacks of three blocks, each block Planar on the one below.
    let mut asm = Assembly::default();
    for s in 0..2u64 {
        for k in 0..3u64 {
            let id = 1 + s * 3 + k;
            asm.instances.push(part_instance(id, &format!("Block <{id}>"), f.studios[0], body.clone(), DVec3::new(0.1 * s as f64, 0.0, 0.01 * k as f64), k == 0));
            if k > 0 {
                asm.mates.push(mate(100 + id, MateType::Planar, conn(id, bottom.clone(), Inference::Centroid), conn(id - 1, top.clone(), Inference::Centroid)));
            }
        }
    }
    let warm = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    let mut start: std::collections::HashMap<InstanceId, Placement> = warm.solved.placements.iter().cloned().collect();
    for step in 1..=5 {
        let opts = SolveOptions { drags: vec![(InstanceId(3), DVec3::ZERO, DVec3::new(0.003 * step as f64, 0.002, 0.03))], start: Some(start.clone()), skip_dof: true, ..Default::default() };
        let memo = warm.prepared.solve(&opts);
        let fresh = AssemblyEvaluator::new().evaluate(&f.doc, &asm, &SolveOptions::default(), None).prepared.solve(&opts);
        assert_eq!(memo.placements, fresh.placements, "step {step}");
        assert_eq!(memo.mate_ok, fresh.mate_ok, "step {step}");
        assert_eq!(memo.mate_values, fresh.mate_values, "step {step}");
        assert_eq!(memo.converged, fresh.converged, "step {step}");
        start = memo.placements.iter().cloned().collect();
    }
}

/// Live 1754: a patterned flexible subassembly's copies have no freedom of
/// their own. Their children keep the seed's positions (dragging a copy's
/// turning block turns every one, the seed's too), a mate on a copy's child
/// is solved by moving the seed's child (and so all copies), and with the
/// seed free to slide (Planar) a mate on a copy slides the whole pattern.
#[test]
fn a_patterned_flexible_subassembly_follows_its_seed() {
    let mut f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    let b = &r.context.bodies[0];
    let face_along = |n: DVec3| {
        b.faces
            .iter()
            .enumerate()
            .find_map(|(i, name)| match b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).ok()?.face_surface().ok()? {
                noshape_kernel::Surface::Plane(p) if p.normal.dot(n).abs() > 0.999 => Some(Reference::Face((**name).clone())),
                _ => None,
            })
            .unwrap()
    };
    let x_edge = b
        .edges
        .iter()
        .enumerate()
        .find_map(|(i, n)| match b.shape.sub_shape(noshape_kernel::ShapeType::Edge, i).ok()?.edge_info().ok()?.curve {
            noshape_kernel::Curve::Line { direction, .. } if direction.x.abs() > 0.99 => Some(Reference::Edge((**n).clone())),
            _ => None,
        })
        .unwrap();
    let centroid = |on: &Reference| Reference::Implicit { on: Box::new(on.clone()), inference: Inference::Centroid };
    // Sub: block 2 turns on block 1 (fixed) about their common Z.
    let sub = Assembly {
        instances: vec![part_instance(1, "Block <1>", f.studios[0], body.clone(), DVec3::ZERO, true), part_instance(2, "Block <2>", f.studios[0], body.clone(), DVec3::new(0.0, 0.0, 0.01), false)],
        mates: vec![mate(10, MateType::Revolute, conn(1, top.clone(), Inference::Centroid), conn(2, bottom.clone(), Inference::Centroid))],
        ..Default::default()
    };
    let sub_tab = f.doc.add_tab("Sub", TabContent::Assembly(Box::new(sub)));
    let mut sub_inst = Instance::new(InstanceId(5), "Sub <1>".into(), InstanceSource::Assembly { assembly: sub_tab, config: ConfigValues::default() }, Placement { translation: [0.0, 0.0, 0.01], rotation: [0.0, 0.0, 0.0, 1.0] });
    sub_inst.lock = SubassemblyLock::Flexible;
    // Top: the base fixed, the Sub on it (Fastened, or Planar for (D)), a
    // linear pattern of the Sub along the base's X edge, 3 instances 50 mm apart.
    let build = |seed_mate: MateType| {
        let mut asm = Assembly {
            instances: vec![part_instance(1, "Base <1>", f.studios[0], body.clone(), DVec3::ZERO, true), sub_inst.clone()],
            mates: vec![mate(20, seed_mate, conn(1, top.clone(), Inference::Centroid), MateConnectorRef::on(InstanceId(5), vec![InstanceId(1)], centroid(&bottom)))],
            ..Default::default()
        };
        asm.patterns.push(InstancePattern {
            id: MateId(70),
            name: "Linear pattern 1".into(),
            kind: PatternKind::Linear { direction: conn(1, x_edge.clone(), Inference::Midpoint).linear_direction(), distance: ExprValue::new("50 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: false, third: None },
            seeds: vec![InstanceId(5)],
            generated: vec![],
            suppressed: false,
            typed: Default::default(),
        });
        let copies = asm.sync_pattern(MateId(70));
        (asm, copies)
    };
    let (asm, copies) = build(MateType::Fastened);
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates);
    let turn = |s: &eval::Solved, sub: InstanceId| {
        let q = s.nested.get(&[sub, InstanceId(2)][..]).unwrap().rotation;
        (DQuat::from_xyzw(q[0], q[1], q[2], q[3]) * DVec3::X).truncate().angle_to(glam::DVec2::X)
    };
    let all = |s: &eval::Solved| [InstanceId(5), copies[0], copies[1]].map(|id| turn(s, id));
    // Drag a corner of copy 3's turning block round: every block 2 turns alike.
    let s = res.prepared.solve(&SolveOptions { nested_drags: vec![(vec![copies[1], InstanceId(2)], DVec3::new(0.04, 0.02, 0.01), DVec3::new(0.1, 0.06, 0.03))], ..Default::default() });
    let t = all(&s);
    assert!(t[0].abs() > 0.05, "the seed's block turned: {t:?}");
    assert!((t[0] - t[1]).abs() < 1e-6 && (t[0] - t[2]).abs() < 1e-6, "every copy turned with it: {t:?}");
    // (A) Parallel: copy 3's block 2's X face to the base's Y face: all turn 90°.
    let mut a = asm.clone();
    a.mates.push(mate(30, MateType::Parallel, MateConnectorRef::on(copies[1], vec![InstanceId(2)], centroid(&face_along(DVec3::X))), conn(1, face_along(DVec3::Y), Inference::Centroid)));
    let res_a = ev.evaluate(&f.doc, &a, &SolveOptions::default(), None);
    assert!(res_a.mates.iter().all(|m| m.ok), "{:?}", res_a.mates);
    let t = all(&res_a.solved);
    assert!((t[0].abs() - std::f64::consts::FRAC_PI_2).abs() < 1e-6, "the seed's block turned 90°: {t:?}");
    assert!((t[0] - t[1]).abs() < 1e-6 && (t[0] - t[2]).abs() < 1e-6, "and every copy's: {t:?}");
    // (C) A Planar pulling copy 3's block 1 onto a fixed second base 5 mm
    // higher, the seed Fastened: nothing moves; the new mate, the seed's
    // Fastened and the pattern are in error; the copies are red, the seed isn't.
    let mut c = asm.clone();
    c.instances.push(part_instance(9, "Base <2>", f.studios[0], body.clone(), DVec3::new(0.13, 0.0, 0.005), true));
    c.mates.push(mate(50, MateType::Planar, MateConnectorRef::on(copies[1], vec![InstanceId(1)], centroid(&top)), conn(9, top.clone(), Inference::Centroid)));
    let res_c = ev.evaluate(&f.doc, &c, &SolveOptions::default(), None);
    for id in [InstanceId(5), copies[0], copies[1]] {
        assert_eq!(res_c.solved.placement(id), res.solved.placement(id), "{id:?} didn't move");
    }
    assert_eq!(all(&res_c.solved), all(&res.solved));
    let msg = |id: u64| res_c.mates.iter().find(|m| m.id == MateId(id)).map(|m| (m.ok, m.message.clone()));
    let over = Some((false, Some("Mate overdefines the assembly.".to_string())));
    assert_eq!((msg(50), msg(20)), (over.clone(), over), "{:?}", res_c.mates);
    assert_eq!(res_c.pattern_errors, vec![(MateId(70), "Mate overdefines the assembly.".to_string())]);
    let node = |id: InstanceId| res_c.nodes.iter().find(|n| n.path == [id]).unwrap();
    assert_eq!(node(InstanceId(5)).error, None);
    for id in &copies {
        assert_eq!(node(*id).error.as_deref(), Some(""), "{id:?} red, no message of its own");
        assert!(node(*id).children.iter().all(|n| n.error.is_some()));
    }
    assert!(res_c.has_errors());
    // (D) The seed on a Planar; copy 3's block 1 Fastened on a second base
    // 30 mm further in X: the whole pattern slides 30 mm.
    let (mut d, copies_d) = build(MateType::Planar);
    d.instances.push(part_instance(9, "Base <2>", f.studios[0], body.clone(), DVec3::new(0.13, 0.0, 0.0), true));
    d.mates.push(mate(40, MateType::Fastened, MateConnectorRef::on(copies_d[1], vec![InstanceId(1)], centroid(&bottom)), conn(9, top.clone(), Inference::Centroid)));
    let res_d = ev.evaluate(&f.doc, &d, &SolveOptions::default(), None);
    assert!(res_d.mates.iter().all(|m| m.ok), "{:?}", res_d.mates);
    let at = |id: InstanceId| DVec3::from(res_d.solved.placement(id).unwrap().translation);
    let (seed, c2, c3) = (at(InstanceId(5)), at(copies_d[0]), at(copies_d[1]));
    assert!((c3.x - 0.13).abs() < 1e-6 && c3.y.abs() < 1e-6, "copy 3 on base 2: {c3:?}");
    assert!((seed.x - 0.03).abs() < 1e-6 && ((c2 - seed).x - 0.05).abs() < 1e-6 && ((c3 - seed).x - 0.1).abs() < 1e-6, "the seed and the pattern slid with it: {seed:?} {c2:?} {c3:?}");
    // The copies have no degrees of freedom of their own.
    assert_eq!(res.solved.instance_dof.get(&copies[1]).copied(), Some(0), "{:?}", res.solved.instance_dof);
}

/// Live 1764: consistent redundant mates are all OK (a Parallel agreeing with
/// a Planar, a Parallel closing a chain of Planars, a duplicate Planar). A
/// redundant mate that disagrees moves nothing: it and the mates it fights
/// read "Mate overdefines the assembly." and the group shows no degrees of
/// freedom; a Fastened its chain can't reach reads "Mate is not consistent.".
/// Each case adds its last mate to an assembly already solved (as live's
/// mates are added one at a time).
#[test]
fn redundant_mates_are_fine_until_they_disagree() {
    let f = doc_with(vec![block_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (body, r) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (top, bottom) = (face_with(&r, "CapEnd"), face_with(&r, "CapStart"));
    let planar = |id: u64, a: u64, b: u64| mate(id, MateType::Planar, conn(a, top.clone(), Inference::Centroid), conn(b, bottom.clone(), Inference::Centroid));
    // Top face to top face: Z to Z, so the default alignment (Z axes opposed)
    // disagrees with the stack, flipped it agrees.
    let parallel = |id: u64, a: u64, b: u64, agree: bool| {
        let mut m = mate(id, MateType::Parallel, conn(a, top.clone(), Inference::Centroid), conn(b, top.clone(), Inference::Centroid));
        m.flip_primary = agree;
        m
    };
    let base = Assembly {
        instances: vec![
            part_instance(1, "A <1>", f.studios[0], body.clone(), DVec3::ZERO, true),
            part_instance(2, "B <1>", f.studios[0], body.clone(), DVec3::new(0.06, 0.0, 0.0), false),
            part_instance(3, "C <1>", f.studios[0], body.clone(), DVec3::new(0.12, 0.0, 0.0), false),
        ],
        ..Default::default()
    };
    // Solve `first`, store its placements, then add `last` and solve again.
    let mut add = |first: Vec<Mate>, last: Mate| {
        let mut asm = base.clone();
        asm.mates = first;
        let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        assert!(res.mates.iter().all(|m| m.ok), "{:?}", res.mates);
        for (id, p) in &res.solved.placements {
            if let Some(i) = asm.instances.iter_mut().find(|i| i.id == *id) {
                i.placement = *p;
            }
        }
        let before = res.solved.placements.clone();
        asm.mates.push(last);
        (ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None), before)
    };
    let status = |res: &eval::AssemblyResult| res.mates.iter().map(|m| (m.id.0, m.message.clone())).collect::<Vec<_>>();
    let over = || Some("Mate overdefines the assembly.".to_string());
    // (1) Planar, then an agreeing Parallel: both OK, B still slides.
    let (res, _) = add(vec![planar(10, 1, 2)], parallel(11, 1, 2, true));
    assert_eq!(status(&res), vec![(10, None), (11, None)]);
    assert_eq!(res.solved.instance_dof.get(&InstanceId(2)), Some(&3));
    // (6) A duplicate Planar: both OK.
    let (res, _) = add(vec![planar(10, 1, 2)], planar(11, 1, 2));
    assert_eq!(status(&res), vec![(10, None), (11, None)]);
    // (4) A chain closed by an agreeing Parallel: all OK.
    let (res, _) = add(vec![planar(10, 1, 2), planar(20, 2, 3)], parallel(30, 1, 3, true));
    assert_eq!(status(&res), vec![(10, None), (20, None), (30, None)]);
    // (3) A disagreeing Parallel: nothing moves, both red, no DOF.
    let (res, before) = add(vec![planar(10, 1, 2)], parallel(11, 1, 2, false));
    assert_eq!(res.solved.placements, before, "nothing moved");
    assert_eq!(status(&res), vec![(10, over()), (11, over())]);
    assert_eq!(res.solved.instance_dof.get(&InstanceId(2)), Some(&0));
    assert!(res.has_errors());
    // (4') The chain closed by a disagreeing Parallel: nothing moves; Planar 2
    // and the Parallel red, the ground-side Planar 1 OK; no DOF on B or C.
    let (res, before) = add(vec![planar(10, 1, 2), planar(20, 2, 3)], parallel(30, 1, 3, false));
    assert_eq!(res.solved.placements, before, "nothing moved");
    assert_eq!(status(&res), vec![(10, None), (20, over()), (30, over())]);
    assert_eq!((res.solved.instance_dof.get(&InstanceId(2)), res.solved.instance_dof.get(&InstanceId(3))), (Some(&0), Some(&0)));
    // (5) A Fastened from C's bottom to A's top, which the Planars hold
    // 20 mm higher: "Mate is not consistent.", both Planars red, nothing moves.
    let fastened = mate(40, MateType::Fastened, conn(1, top.clone(), Inference::Centroid), conn(3, bottom.clone(), Inference::Centroid));
    let (res, before) = add(vec![planar(10, 1, 2), planar(20, 2, 3)], fastened);
    assert_eq!(res.solved.placements, before, "nothing moved");
    assert_eq!(status(&res), vec![(10, over()), (20, over()), (40, Some("Mate is not consistent.".to_string()))]);
}

/// Live errors-1123 mates (qa ERR-MATE-SOLVE-MOVES / ERR-MATE-OVERDEF-BOTH): a pin on Revolute 1 in a plate's hole,
/// then a second mate from the pin's mid axis to the plate's side face (made over REST): nothing moves, reopened in its
/// dialog (the one-mate preview) or solved, and both mates read "Mate overdefines the assembly.".
#[test]
fn an_overdefining_mate_moves_nothing_and_both_mates_are_red() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (hole, pin_face) = (cylinder_face(&rp), cylinder_face(&rq));
    let b = &rp.context.bodies[0];
    let side = (0..b.faces.len())
        .find(|&i| matches!(b.shape.sub_shape(noshape_kernel::ShapeType::Face, i).unwrap().face_surface(), Ok(noshape_kernel::Surface::Plane(p)) if p.normal.z.abs() < 1e-9))
        .map(|i| Reference::Face((*b.faces[i]).clone()))
        .expect("a side face");
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.05, 0.04, 0.02), false),
        ],
        mates: vec![mate(10, MateType::Revolute, conn(1, hole, Inference::MidAxis), conn(2, pin_face.clone(), Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    asm.instances[1].placement = res.solved.placement(InstanceId(2)).unwrap();
    let (before, turned) = (DVec3::from(asm.instances[1].placement.translation), DQuat::from_array(asm.instances[1].placement.rotation));
    let units = f.doc.settings.units;
    for t in [MateType::Revolute, MateType::Slider, MateType::Cylindrical, MateType::Parallel, MateType::Planar, MateType::Ball] {
        let mut a = asm.clone();
        let m = mate(11, t, conn(2, pin_face.clone(), Inference::MidAxis), conn(1, side.clone(), Inference::Centroid));
        let preview = SolveOptions { only_mate: Some(m.id), hold_values: eval::new_mate_holds(&m, &units), ..Default::default() };
        a.mates.push(m);
        for (what, opts) in [("solved", SolveOptions::default()), ("previewed", preview)] {
            let res = ev.evaluate(&f.doc, &a, &opts, None);
            let p = res.solved.placement(InstanceId(2)).unwrap();
            assert!((DVec3::from(p.translation) - before).length() < 1e-9 && DQuat::from_array(p.rotation).angle_between(turned) < 1e-9, "{t:?} {what}: the pin moved to {p:?}");
            let status: Vec<_> = res.mates.iter().map(|s| (s.ok, s.message.as_deref())).collect();
            assert_eq!(status, vec![(false, Some("Mate overdefines the assembly.")); 2], "{t:?} {what}");
        }
    }
}

/// Live errors-1123 mates "CREATING vs COMMITTED" (qa ERR-MATE-CREATING-REV-RED / ERR-MATE-OVERDEF-BOTH): with Revolute 1
/// kept, a new Slider or Fastened from the pin's top to the plate's top previews the pin dropped flush, no mate in
/// error; a new Tangent of the same two planes is in error at once, Revolute 1 too, and nothing moves.
#[test]
fn a_new_mate_previews_alone_but_a_new_tangent_checks_every_mate() {
    let f = doc_with(vec![plate_with_hole(), pin_studio()]);
    let mut ev = AssemblyEvaluator::new();
    let (plate, rp) = body_of(&mut ev, &f.doc, f.studios[0]);
    let (pin, rq) = body_of(&mut ev, &f.doc, f.studios[1]);
    let (plate_top, pin_top) = (face_with(&rp, "CapEnd"), face_with(&rq, "CapEnd"));
    let mut asm = Assembly {
        instances: vec![
            part_instance(1, "Plate <1>", f.studios[0], plate, DVec3::ZERO, true),
            part_instance(2, "Pin <1>", f.studios[1], pin, DVec3::new(0.05, 0.04, 0.02), false),
        ],
        mates: vec![mate(10, MateType::Revolute, conn(1, cylinder_face(&rp), Inference::MidAxis), conn(2, cylinder_face(&rq), Inference::MidAxis))],
        ..Default::default()
    };
    let res = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
    assert!(res.mates[0].ok);
    asm.instances[1].placement = res.solved.placement(InstanceId(2)).unwrap();
    let before = DVec3::from(asm.instances[1].placement.translation);
    let units = f.doc.settings.units;
    // (The plate free too, the dialog holding one of the two parts: the Tangent still checks every mate.)
    let mut free = asm.clone();
    free.instances[0].fixed = false;
    // (The dialog picks a Tangent's faces as inferred connectors; the agent API passes them bare.)
    let cases = [(MateType::Slider, &asm, None, true), (MateType::Fastened, &asm, None, true), (MateType::Tangent, &asm, None, false), (MateType::Tangent, &free, Some(1), false), (MateType::Tangent, &free, Some(2), false),
        (MateType::Tangent, &asm, None, true), (MateType::Tangent, &free, Some(1), true), (MateType::Tangent, &free, Some(2), true)];
    for (t, asm, hold, inferred) in cases {
        let mut a = asm.clone();
        let m = match t {
            MateType::Tangent if !inferred => mate(11, t, MateConnectorRef::on(InstanceId(2), vec![], pin_top.clone()), MateConnectorRef::on(InstanceId(1), vec![], plate_top.clone())),
            _ => mate(11, t, conn(2, pin_top.clone(), Inference::Centroid), conn(1, plate_top.clone(), Inference::Centroid)),
        };
        let preview = SolveOptions { only_mate: Some(m.id), new_mate: true, hold: hold.map(InstanceId).into_iter().collect(), hold_values: eval::new_mate_holds(&m, &units), ..Default::default() };
        a.mates.push(m);
        let res = ev.evaluate(&f.doc, &a, &preview, None);
        let p = DVec3::from(res.solved.placement(InstanceId(2)).unwrap().translation);
        let plate_at = DVec3::from(res.solved.placement(InstanceId(1)).unwrap().translation);
        assert!(plate_at.length() < 1e-9, "{t:?} hold {hold:?} inferred {inferred}: the plate moved to {plate_at}");
        let status: Vec<_> = res.mates.iter().map(|s| s.ok).collect();
        if t == MateType::Tangent {
            assert!((p - before).length() < 1e-9, "{t:?} hold {hold:?} inferred {inferred}: the pin moved {before} -> {p}");
            assert_eq!(status, vec![false, false], "{t:?} hold {hold:?} inferred {inferred}: {:?}", res.mates.iter().map(|s| s.message.clone()).collect::<Vec<_>>());
        } else {
            let (fa, fb) = res.solved.mate_frames[&MateId(11)];
            assert!(fa.origin.distance(fb.origin) < 1e-9 && p.truncate().distance(before.truncate()) < 1e-9 && (p - before).length() > 1e-3, "{t:?}: the pin moves along its axis, its top flush with the plate's: {before} -> {p}");
            assert_eq!(status, vec![true, true], "{t:?}: {:?}", res.mates.iter().map(|s| s.message.clone()).collect::<Vec<_>>());
        }
    }
}

/// Live 2979: each family's frame (its height range) and mate connectors (height, Z up), in live's order.
#[test]
fn standard_content_frames_and_connectors_as_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    // (component, size, length, z range (mm; None: our head or washer shape differs), connectors (z mm, Z up))
    type Case = (&'static str, &'static str, Option<&'static str>, Option<(f64, f64)>, &'static [(f64, bool)]);
    let cases: [Case; 11] = [
        ("Hex head bolt grade A & B ISO 4014", "M6", Some("60"), Some((-60.0, 4.0)), &[(0.0, true)]),
        ("Hex socket head cap screw ISO 4762", "M6", Some("20"), Some((-26.0, 0.0)), &[(-6.0, true)]),
        ("Socket button head screw ISO 7380", "M6", Some("20"), Some((-23.3, 0.0)), &[(-3.3, true)]),
        ("Hex socket countersunk head screw ISO 10642", "M6", Some("20"), Some((-20.0, 0.0)), &[(-6.72, true)]),
        ("PH Pan head screw ISO 7045", "M6", Some("20"), None, &[(-4.6, true)]),
        ("Flat point hex socket set screw ISO 4026", "M6", Some("6"), Some((0.0, 6.0)), &[(6.0, true)]),
        ("Hex nut grade A & B ISO 4032", "M6", None, Some((-2.6, 2.6)), &[(2.6, false), (-2.6, true)]),
        ("Prevailing torque nut ISO 7040", "M6", None, Some((-2.45, 5.55)), &[(-2.45, true)]),
        ("Plain washer normal grade A ISO 7089", "M6", None, Some((-0.8, 0.8)), &[(0.8, false), (-0.8, true)]),
        ("External retaining ring DIN 471", "3", None, Some((-0.2, 0.2)), &[(0.0, true)]),
        ("Internal retaining ring DIN 472", "21", None, Some((-0.5, 0.5)), &[(0.0, true)]),
    ];
    for (name, size, len, range, connectors) in cases {
        let c = CATALOGUE.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("{name}"));
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        if let Some(l) = len {
            spec.length = Some(l.into());
        }
        let r = standard::regenerate(&spec).unwrap();
        let b = r.context.body(&standard::part_body(&r).unwrap()).unwrap();
        let bb = b.shape.bounding_box(true).unwrap();
        if let Some((lo, hi)) = range {
            assert!((bb.min.z * 1e3 - lo).abs() < 1e-3 && (bb.max.z * 1e3 - hi).abs() < 2e-3, "{name}: z {} .. {}", bb.min.z * 1e3, bb.max.z * 1e3);
        }
        // (Live lists a nut's or washer's top one first; ours keep the bottom as connector 0.)
        let ours: Vec<(f64, bool)> = r.context.connectors.iter().map(|m| (m.origin.z * 1e3, m.z.z > 0.0)).collect();
        assert_eq!(ours.len(), connectors.len(), "{name}: {ours:?}");
        for (want_z, want_up) in connectors {
            assert!(ours.iter().any(|(z, up)| (z - want_z).abs() < 1e-6 && up == want_up), "{name}: {ours:?}, live {connectors:?}");
        }
    }
}

/// Live's DIN 444 eye bolts (qa EYE-BOLT-DIN444-NOT-GENERATED: M5 to M16 failed, the eye drawn as wide as the shank):
/// every size and Type is one part, a ball about the origin down to the Length below it; four as live's bodydetails (but for
/// M30 B's flats, which touch its shank along a line: live's rounds over the flats are cut in two there, 14 faces; ours clear it by 1 µm).
#[test]
fn eye_bolts_din_444_as_live() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let c = CATALOGUE.iter().find(|c| c.name == "Eye bolt DIN 444").unwrap();
    let build = |size: &str, ty: &str, len: Option<&str>| {
        let mut spec = StandardSpec::new(c);
        spec.set_size(size);
        spec.params.insert("Type".into(), ty.into());
        if let Some(l) = len {
            spec.length = Some(l.into());
        }
        let r = match standard::regenerate(&spec) {
            Ok(r) => r,
            Err(e) => return (vec![e.to_string()], None, spec, Vec::new()),
        };
        let failed: Vec<_> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        let connectors: Vec<(f64, bool)> = r.context.connectors.iter().map(|m| (m.origin.z * 1e3, m.z.z > 0.0)).collect();
        (failed, standard::part_body(&r).and_then(|b| r.context.body(&b).map(|b| b.shape.clone())), spec, connectors)
    };
    let mut wrong = Vec::new();
    for s in &c.sizes {
        for ty in ["A", "B"] {
            let (failed, shape, spec, connectors) = build(&s.name, ty, None);
            let Some(shape) = shape.filter(|_| failed.is_empty()) else {
                wrong.push(format!("{} {ty}: {failed:?}", s.name));
                continue;
            };
            let bb = shape.bounding_box(true).unwrap();
            let len: f64 = spec.length.as_deref().unwrap().parse().unwrap();
            let (faces, got) = (shape.faces().len(), [bb.min.z * 1e3, bb.max.z * 1e3, bb.max.x * 1e3, bb.max.y * 1e3]);
            let want = [-len, s.dims["dk"] / 2.0, s.dims["dk"] / 2.0, s.dims[if ty == "A" { "s" } else { "s@Type=B" }] / 2.0];
            let near = -s.dims[if ty == "A" { "mc" } else { "mc@Type=B" }];
            if connectors.len() != 1 || (connectors[0].0 - near).abs() > 1e-5 || !connectors[0].1 {
                wrong.push(format!("{} {ty}: connectors {connectors:?}, live {near} up", s.name));
            }
            if ![9, 12].contains(&faces) {
                wrong.push(format!("{} {ty}: {faces} faces, not 9 or 12", s.name));
            }
            if !shape.is_valid() || got.iter().zip(want).any(|(g, w)| (g - w).abs() > 2e-3) {
                wrong.push(format!("{} {ty}: {got:?}, not {want:?}", s.name));
            }
        }
    }
    for (size, ty, len, faces, area) in [("M5", "A", "20", 9, 734.1897), ("M16", "A", "70", 12, 6260.6115), ("M30", "B", "120", 12, 18855.5849), ("M36", "B", "160", 12, 29080.8946)] {
        let Some(shape) = build(size, ty, Some(len)).1 else { continue };
        let mut a: Vec<f64> = shape.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
        a.sort_by(f64::total_cmp);
        let sum = a.iter().sum::<f64>();
        if a.len() != faces || (sum - area).abs() > 1e-4 * area {
            wrong.push(format!("{size}: {} faces of {sum:.4} mm², live {faces} of {area}", a.len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An assembly saved before 12-22 with a DIN 444 M20: every connector its mates could sit on (the flat plate's faces and
/// edges, by name) still finds a place on the bolt as now, those of the pin's hole on its axis.
#[test]
fn connectors_saved_on_the_old_eye_bolt_still_resolve() {
    use super::standard::{self, CATALOGUE, StandardSpec};
    let saved: Vec<(Reference, Option<Reference>)> = serde_json::from_str(include_str!("test-data/eye-bolt-m20-connectors.json")).unwrap();
    let c = CATALOGUE.iter().find(|c| c.name == "Eye bolt DIN 444").unwrap();
    let mut lost = Vec::new();
    for s in &c.sizes {
        for ty in ["A", "B"] {
            let mut spec = StandardSpec::new(c);
            spec.set_size(&s.name);
            spec.params.insert("Type".into(), ty.into());
            let r = standard::regenerate(&spec).unwrap();
            let id = standard::part_body(&r).unwrap();
            for (on, align) in &saved {
                let name = serde_json::to_string(on).unwrap();
                let at = super::eval::resolve_connector_aligned(&r.context, Some(&id), on, align.as_ref(), &UnitPrefs::default()).map(|f| f.origin);
                let hole = name.contains("CenterRim") && name.contains("\"entity\":3,");
                if at.is_none_or(|p| hole && p.x.hypot(p.z) > 1e-9) {
                    lost.push(format!("{} {ty}: {name} at {at:?}", s.name));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{} of {} lost:\n{}", lost.len(), saved.len() * 2 * c.sizes.len(), lost.join("\n"));
}

/// Parallel limits X, Y and Z distance and the axial Z angle, in live's order (live2: its eight limit rows).
#[test]
fn parallel_limits_its_three_distances_and_the_axial_angle() {
    assert_eq!(eval::limit_keys(MateType::Parallel), ["x", "y", "z", "rz"]);
}

/// Live2 audit-1119 (m2–m14): an "<assembly>-Mirrored" assembly's "Derived mirror" node holds its source's instances
/// mirrored in the source's XY plane. Transform: the same part placed as its mirror image (a block, symmetric in its own
/// planes); Derived: the "-Mirrored" Part Studio's part ("Block-Mirrored <1>").
#[test]
fn a_derived_mirror_holds_its_assemblys_instances_mirrored_in_xy() {
    let mut f = doc_with(vec![block_studio()]);
    let src = f.studios[0];
    let mut ev = AssemblyEvaluator::new();
    let (body, _) = body_of(&mut ev, &f.doc, src);
    let source = Assembly { instances: vec![part_instance(1, "Block <1>", src, body, DVec3::new(0.01, 0.02, 0.03), true)], ..Default::default() };
    let source_tab = f.doc.add_tab("Assembly 1", TabContent::Assembly(Box::new(source)));
    let mirrored = f.doc.ensure_mirrored_studio(src).unwrap();
    let world_box = |o: &super::eval::PartOccurrence| {
        let (lo, hi) = o.local_bounds.unwrap();
        let pts: Vec<DVec3> = (0..8).map(|k| o.transform.transform_point3(DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z }))).collect();
        (pts.iter().copied().reduce(DVec3::min).unwrap(), pts.iter().copied().reduce(DVec3::max).unwrap())
    };
    for derived in [false, true] {
        let node = Instance {
            source: InstanceSource::DerivedMirror { assembly: source_tab, derived: if derived { vec![InstanceId(1)] } else { vec![] }, placement: vec![], mirrored_studios: vec![(src, mirrored)] },
            lock: SubassemblyLock::Current,
            ..part_instance(1, "Derived mirror", src, BodyId { feature: crate::reference::FeatureId(0), index: 0 }, DVec3::ZERO, true)
        };
        let asm = Assembly { instances: vec![node], ..Default::default() };
        let mut ev = AssemblyEvaluator::new();
        ev.set_studio_options(std::sync::Arc::new(|d: &Document| RegenOptions { derived: Some(std::sync::Arc::new(DocSources(d.clone()))), ..Default::default() }));
        let r = ev.evaluate(&f.doc, &asm, &SolveOptions::default(), None);
        assert_eq!(r.occurrences.len(), 1, "derived {derived}");
        let o = &r.occurrences[0];
        assert_eq!(o.studio, if derived { mirrored } else { src });
        let (lo, hi) = world_box(o);
        let want = (DVec3::new(0.01, 0.02, -0.04), DVec3::new(0.05, 0.04, -0.03));
        assert!(lo.distance(want.0) < 1e-6 && hi.distance(want.1) < 1e-6, "derived {derived}: {lo} .. {hi}");
        assert!(o.transform.determinant() > 0.0, "a rigid placement");
        let child = &r.nodes[0].children[0];
        assert_eq!(child.name, if derived { "Block-Mirrored <1>" } else { "Block <1>" });
    }
}

/// SPEED-ASM-OPEN (lead 11-22): an evaluator with the app's result store keeps its Part Studios' regenerations there;
/// another one (the document reopened) reads them back instead of evaluating the features, the same parts.
#[test]
fn part_studio_regenerations_are_kept_across_sessions() {
    let dir = std::env::temp_dir().join(format!("noshape-asm-results-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store: std::sync::Arc<dyn crate::regen::ResultStore> = std::sync::Arc::new(crate::regen::persist::DirStore { dir: dir.clone(), build: "test".into(), cap: 1 << 30 });
    let f = doc_with(vec![block_studio()]);
    let open = || {
        let mut ev = AssemblyEvaluator::new();
        ev.set_result_store(Some(store.clone()));
        ev.studio(&f.doc, f.studios[0], &ConfigValues::default()).unwrap()
    };
    let first = open();
    assert!(!first.from_store && first.context.bodies.len() == 1, "evaluated");
    // (Kept off the evaluating thread.)
    let t0 = std::time::Instant::now();
    let again = loop {
        let r = open();
        if r.from_store || t0.elapsed() > std::time::Duration::from_secs(20) {
            break r;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(again.from_store, "read back from the store");
    let ids = |r: &crate::regen::RegenResult| r.context.bodies.iter().map(|b| b.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&again), ids(&first), "the same parts");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pattern gives its copies the same ids each time it is evaluated, and none that another pattern's copy had.
#[test]
fn a_patterns_copies_have_ids_of_their_own() {
    let body = BodyId { feature: crate::reference::FeatureId(1), index: 0 };
    let mut asm = Assembly { instances: vec![part_instance(1, "Block <1>", TabId(1), body, DVec3::ZERO, true)], connectors: vec![x_axis_connector(60)], ..Default::default() };
    let direction = MateConnectorRef::assembly_connector(MateId(60), InstanceId::ORIGIN);
    for id in [70, 71] {
        let kind = PatternKind::Linear { direction: direction.clone(), distance: ExprValue::new("25 mm"), count: 3, opposite: false, equal_spacing: false, second: None, centered: false, third: None };
        asm.patterns.push(InstancePattern { id: MateId(id), name: format!("Linear pattern {id}"), kind, seeds: vec![InstanceId(1)], generated: vec![], suppressed: false, typed: Default::default() });
    }
    let sync = |asm: &mut Assembly, id: u64, n: u32| {
        let p = asm.patterns.iter_mut().find(|p| p.id == MateId(id)).unwrap();
        if let PatternKind::Linear { count, .. } = &mut p.kind {
            *count = n;
        }
        asm.sync_pattern(MateId(id));
        asm.pattern(MateId(id)).unwrap().generated.iter().map(|g| g.instance).collect::<Vec<_>>()
    };
    let other = sync(&mut asm, 70, 2);
    let mut again = asm.clone();
    let copies = sync(&mut asm, 71, 3);
    assert_eq!(copies, sync(&mut again, 71, 3), "evaluated again");
    sync(&mut asm, 71, 2);
    let more = sync(&mut asm, 70, 3);
    assert_eq!((more[0], copies.contains(&more[1])), (other[0], false));
}
