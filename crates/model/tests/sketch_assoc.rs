//! Associative sketch geometry: intersection curves follow the model, and
//! sketch text regenerates its glyph outlines from the text box.

use glam::DVec2;
use noshape_model::configuration::ConfigValues;
use noshape_model::display::{FeatureStatus, PlaneFrame};
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{DatumPlane, Reference};
use noshape_model::regen::features::sketch::{add_section_curves, section_face};
use noshape_model::regen::{RegenOptions, Regenerator};
use noshape_model::sketch_feature::{IntersectionLink, SketchData};
use noshape_sketch::EntityId;
use noshape_units::{ExprValue, UnitPrefs};

/// Centered 100 x 50 mm block, 25 mm tall (extruded up from Top).
fn block() -> (PartStudio, UnitPrefs) {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::new(-0.05, -0.025), DVec2::new(0.05, 0.025));
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    let mut reg = Regenerator::new();
    let r = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let key = r.display.sketches[0].regions[0].key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("25 mm")));
    ps.features.push(ex);
    (ps, units)
}

fn regen(ps: &PartStudio, units: &UnitPrefs) -> noshape_model::regen::RegenResult {
    let mut reg = Regenerator::new();
    let r = reg.regenerate(ps, &ConfigValues::default(), units, &RegenOptions::default());
    for f in &r.display.features {
        assert_eq!(f.status, FeatureStatus::Ok, "{:?}: {:?}", f.id, f.message);
    }
    r
}

#[test]
fn intersection_curves_follow_the_model() {
    let (mut ps, units) = block();
    let r = regen(&ps, &units);
    // The top cap of the block crosses the Front plane (y = 0) along a line.
    let body = &r.context.bodies[0];
    let cap = body.faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face");
    let face_ref = Reference::Face((**cap).clone());
    let faces = noshape_model::regen::measure::resolve_shapes(&r.context, &face_ref);
    let frame = PlaneFrame::FRONT;
    let curves = section_face(&faces[0], &frame).unwrap();
    assert_eq!(curves.len(), 1, "{curves:?}");
    let mut sk = noshape_sketch::Sketch::new();
    let ids = add_section_curves(&mut sk, &curves);
    assert_eq!(ids.len(), 1);
    let data = SketchData { sketch: sk, intersections: vec![IntersectionLink { face: face_ref, entities: ids.iter().map(|e| e.0).collect() }], ..Default::default() };
    let mut s2 = ps.new_feature("sketch", &units).unwrap();
    s2.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
    s2.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let s2_id = s2.id;
    ps.features.push(s2);

    let line_height = |r: &noshape_model::regen::RegenResult| -> (f64, f64) {
        let s = r.context.sketches.iter().find(|s| s.feature == s2_id).unwrap();
        let c = s.sketch.curve(ids[0]).unwrap();
        let (a, b) = (s.frame.to_world(c.start_point()), s.frame.to_world(c.end_point()));
        ((a.z + b.z) * 0.5, (a - b).length())
    };
    let r = regen(&ps, &units);
    let (z, len) = line_height(&r);
    assert!((z - 0.025).abs() < 1e-9 && (len - 0.1).abs() < 1e-9, "z {z} len {len}");

    // Make the block taller and wider: the intersection line follows.
    if let Some(ParamValue::Expr(e)) = ps.features[1].params.0.get_mut("depth") {
        *e = ExprValue::new("40 mm");
    }
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        let pts: Vec<EntityId> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
        for p in &pts[1..3] {
            let q = d.sketch.point(*p).unwrap();
            d.sketch.set_point(*p, q + DVec2::new(0.02, 0.0)).unwrap();
        }
    }
    let r = regen(&ps, &units);
    let (z, len) = line_height(&r);
    assert!((z - 0.04).abs() < 1e-9, "line moved up with the cap: z {z}");
    assert!((len - 0.12).abs() < 1e-9, "line follows the wider block: {len}");
    let warn = r.display.features.iter().find(|f| f.id == s2_id).and_then(|f| f.message.clone());
    assert!(warn.as_ref().is_none_or(|m| !m.contains("intersection")), "{warn:?}");
}

/// A feature using a text's regions still has its picks (live text23-pin-wrap-split s39: Wrap's ✓ hides the text's
/// sketch): the regions are the glyphs', which the stored sketch doesn't hold.
#[test]
fn picks_of_text_regions_exist() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut data = SketchData::default();
    data.add_text("AB", "Liberation Sans", false, false, DVec2::new(0.0, 0.0), 0.01).unwrap();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    let sid = sketch.id;
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    ps.features.push(sketch);
    let r = regen(&ps, &units);
    let regions: Vec<Reference> = r.display.sketches[0].regions.iter().map(|x| Reference::SketchRegion { sketch: sid, key: x.key.clone() }).collect();
    assert!(!regions.is_empty(), "the text's regions");
    let mut wrap = ps.new_feature("wrap", &units).unwrap();
    wrap.params.set("source", ParamValue::Query(regions));
    assert!(noshape_model::interaction::sketch_picks_exist(&ps.features, &wrap, sid));
}

#[test]
fn sketch_text_regenerates_glyph_regions() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut data = SketchData::default();
    let tid = data.add_text("IO", "Liberation Sans", false, false, DVec2::new(0.0, 0.0), 0.01).unwrap();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    ps.features.push(sketch);
    let r = regen(&ps, &units);
    // "I" is one region, "O" a ring plus its counter: three regions;
    // outlines are shown but no glyph points.
    let d = &r.display.sketches[0];
    assert_eq!(d.regions.len(), 3, "regions of IO");
    assert!(d.points.iter().all(|p| noshape_sketch::text::glyph_text_id(EntityId(p.entity)).is_none()));
    let glyph_curves = d.curves.iter().filter(|c| noshape_sketch::text::glyph_text_id(EntityId(c.entity)).is_some()).count();
    assert!(glyph_curves > 3);
    let keys: Vec<Vec<u32>> = d.regions.iter().map(|r| r.key.clone()).collect();

    // Regenerating again yields the same region keys (stable references).
    let r2 = regen(&ps, &units);
    let keys2: Vec<Vec<u32>> = r2.display.sketches[0].regions.iter().map(|r| r.key.clone()).collect();
    assert_eq!(keys, keys2);

    // Editing the text regenerates the outlines; bold widens the box.
    let width_before = {
        let s = &r.context.sketches[0];
        let t = &s.sketch;
        let data = match ps.features[0].params.0.get("sketch") {
            Some(ParamValue::Sketch(d)) => d.clone(),
            _ => unreachable!(),
        };
        t.curve(EntityId(data.texts[0].box_lines[0])).unwrap().length()
    };
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        d.update_text(tid, |t| {
            t.text = "IOI".into();
            t.bold = true;
        })
        .unwrap();
    }
    let r = regen(&ps, &units);
    assert_eq!(r.display.sketches[0].regions.len(), 4, "regions of IOI");
    let data = match ps.features[0].params.0.get("sketch") {
        Some(ParamValue::Sketch(d)) => d.clone(),
        _ => unreachable!(),
    };
    let w = r.context.sketches[0].sketch.curve(EntityId(data.texts[0].box_lines[0])).unwrap().length();
    assert!(w > width_before * 1.2, "box width follows the text: {w} vs {width_before}");

    // Deleting the box removes the text.
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        let line = EntityId(d.texts[0].box_lines[0]);
        d.sketch.remove_entities(&[line]);
        d.prune_texts();
        assert!(d.texts.is_empty());
        assert_eq!(d.sketch.entity_count(), 0, "rest of the box removed");
    }
    let r = regen(&ps, &units);
    assert!(r.display.sketches[0].regions.is_empty());
}

#[test]
fn sketch_on_a_face_lies_in_the_face_plane() {
    let (mut ps, units) = block();
    let r = regen(&ps, &units);
    let cap = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    let mut s2 = ps.new_feature("sketch", &units).unwrap();
    s2.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*cap).clone())]));
    let id = s2.id;
    ps.features.push(s2);
    let r = regen(&ps, &units);
    let f = r.context.sketches.iter().find(|s| s.feature == id).unwrap().frame;
    assert!((f.origin.z - 0.025).abs() < 1e-12, "sketch origin on the top face: {:?}", f.origin);
    assert!(f.origin.x.abs() < 1e-12 && f.origin.y.abs() < 1e-12, "world origin projected onto the face: {:?}", f.origin);
}

#[test]
fn text_style_edit_regenerates_with_a_cached_regenerator() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut data = SketchData::default();
    let tid = data.add_text("Hi", "Liberation Sans", false, false, DVec2::new(0.0, 0.0), 0.01).unwrap();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    ps.features.push(sketch);
    let mut reg = Regenerator::new();
    let width = |r: &noshape_model::regen::RegenResult| -> f64 {
        let s = &r.context.sketches[0].sketch;
        let ids: Vec<EntityId> = s.entities().filter(|e| noshape_sketch::text::glyph_text_id(e.id).is_some() && e.kind() != noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
        s.entities_bbox(&ids).size().x
    };
    let r1 = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let w1 = width(&r1);
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        d.update_text(tid, |t| t.bold = true).unwrap();
        d.sketch.solve();
    }
    let r2 = reg.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let w2 = width(&r2);
    assert!(w2 > w1 * 1.02, "bold glyphs are wider after regen: {w1} -> {w2}");
}

/// An empty sketch on a frame's face (a 60 x 40 mm plate with a 40 x 20 mm opening, 10 mm): the face and the
/// opening's inside are both sketch faces, as live's (asm-robotic-arm's Sketch 3: JPG the frame's face, JPC inside
/// it, which its Extrude 4 picks), neither of them qSketchRegion's.
#[test]
fn a_sketch_on_a_face_with_a_hole_has_the_holes_inside_too() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::ZERO, DVec2::new(0.06, 0.04));
    sk.corner_rectangle(DVec2::new(0.01, 0.01), DVec2::new(0.05, 0.03));
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    let regions = regen(&ps, &units).display.sketches[0].regions.clone();
    let ring = regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("the frame's region").key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key: ring }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("10 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let top = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*top).clone())]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: noshape_sketch::Sketch::new(), ..Default::default() })));
    let id = f.id;
    ps.features.push(f);
    let r = regen(&ps, &units);
    let s = r.context.sketches.iter().find(|s| s.feature == id).unwrap();
    let mut areas: Vec<f64> = s.regions.iter().map(|g| g.area() * 1e6).collect();
    areas.sort_by(f64::total_cmp);
    assert!(areas.len() == 2 && (areas[0] - 800.0).abs() < 1e-6 && (areas[1] - 1600.0).abs() < 1e-6, "{areas:?}");
    assert!(s.imprinted.iter().all(|i| *i), "{:?}", s.imprinted);
}

/// A sketch on a face imprints the face's edges, as live 11-03 (core's probe in "live 1812 drawing scale", a 60 x 40 x
/// 10 mm block from (0, 0) on Top, sketches on its top face): the face's pieces are sketch faces, the sketch's own
/// regions are split by the face's edges, and only those are qSketchRegion's; off the face, what the sketch's curves
/// close with its edges is a sketch face too; Disable imprinting leaves the sketch's own. A region picked before it was split still extrudes whole.
#[test]
fn a_sketch_on_a_face_imprints_the_faces_edges() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::ZERO, DVec2::new(0.06, 0.04));
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    let key = regen(&ps, &units).display.sketches[0].regions[0].key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("10 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let top = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    // (live: sketch faces' areas, mm², and how many are qSketchRegion's)
    type Case = (&'static str, fn(&mut noshape_sketch::Sketch, &dyn Fn(f64, f64) -> DVec2), bool, &'static [f64], usize);
    let cases: [Case; 8] = [
        ("circle inside", |s, mm| { s.add_circle(mm(20.0, 20.0), 0.005); }, false, &[78.5398, 2321.4602], 1),
        // Off the face, two lines closing a triangle with its edge (live: c2-duct-multipart's Sketch 5, JVC / JVG).
        ("lines closed by an edge", |s, mm| { s.add_line(mm(0.0, 40.0), mm(0.0, 60.0)); s.add_line(mm(0.0, 60.0), mm(20.0, 40.0)); }, false, &[200.0, 2400.0], 0),
        ("line across", |s, mm| { s.add_line(mm(30.0, -10.0), mm(30.0, 50.0)); }, false, &[1200.0, 1200.0], 0),
        ("line from edge to edge", |s, mm| { s.add_line(mm(30.0, 0.0), mm(30.0, 40.0)); }, false, &[1200.0, 1200.0], 0),
        ("circle over an edge", |s, mm| { s.add_circle(mm(0.0, 20.0), 0.008); }, false, &[100.531, 100.531, 2299.469], 2),
        ("line inside", |s, mm| { s.add_line(mm(10.0, 10.0), mm(50.0, 30.0)); }, false, &[2400.0], 0),
        ("corner cut", |s, mm| { s.add_line(mm(0.0, 30.0), mm(10.0, 40.0)); }, false, &[50.0, 2350.0], 0),
        ("circle inside, Disable imprinting", |s, mm| { s.add_circle(mm(20.0, 20.0), 0.005); }, true, &[78.5398], 1),
    ];
    for (what, draw, disable, areas, regions) in cases {
        let mut s = noshape_sketch::Sketch::new();
        draw(&mut s, &mm);
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*top).clone())]));
        f.params.set("disableImprinting", ParamValue::Bool(disable));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() })));
        let id = f.id;
        let mut p = ps.clone();
        p.features.push(f);
        let r = regen(&p, &units);
        let s = r.context.sketches.iter().find(|s| s.feature == id).unwrap();
        let mut ours: Vec<f64> = s.regions.iter().map(|g| g.area() * 1e6).collect();
        ours.sort_by(f64::total_cmp);
        assert_eq!(ours.len(), areas.len(), "{what}: {ours:?}");
        for (a, b) in ours.iter().zip(areas) {
            assert!((a - b).abs() < 1e-3, "{what}: {ours:?}, live {areas:?}");
        }
        let own = (0..s.regions.len()).filter(|&i| !s.imprinted.get(i).copied().unwrap_or(false)).count();
        assert_eq!(own, regions, "{what}: qSketchRegion's");
    }
    // On another sketch's region (live 1747, "Face of Sketch 1"): its boundary is imprinted the same way.
    let mut s = noshape_sketch::Sketch::new();
    s.add_line(mm(30.0, -10.0), mm(30.0, 50.0));
    let mut f = ps.new_feature("sketch", &units).unwrap();
    let block_region = match ps.features[1].params.0.get("entities") {
        Some(ParamValue::Query(q)) => q[0].clone(),
        _ => unreachable!(),
    };
    f.params.set("sketchPlane", ParamValue::Query(vec![block_region]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() })));
    let id = f.id;
    let mut p = ps.clone();
    p.features.push(f);
    let r = regen(&p, &units);
    let s = r.context.sketches.iter().find(|s| s.feature == id).unwrap();
    assert_eq!(s.regions.iter().map(|g| (g.area() * 1e6).round()).collect::<Vec<_>>(), [1200.0, 1200.0], "on a sketch region");
    // The circle over the edge, its whole region picked before imprinting: 8 mm of it, half of it over the edge.
    let mut s = noshape_sketch::Sketch::new();
    let c = s.add_circle(mm(0.0, 20.0), 0.008);
    let whole = noshape_model::regen::eval::encode_region_key(&s.regions()[0].id);
    assert!(s.regions()[0].entities() == vec![c]);
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*top).clone())]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() })));
    let id = f.id;
    ps.features.push(f);
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: id, key: whole }]));
    ex.params.set("operationType", ParamValue::Enum("NEW".into()));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("5 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let v = r.context.bodies.iter().map(|b| b.shape.volume().unwrap() * 1e9).find(|v| (v - 24000.0).abs() > 1.0).expect("the new part");
    assert!((v - std::f64::consts::PI * 64.0 * 5.0).abs() < 1e-3, "the whole circle: {v} mm³");
}


/// A boss on a plate, grown until it meets the plate's side and passes it: a pin drawn on the boss keeps the names of
/// its faces and edges, and the piece of the boss's top beside the circle stays picked, though the kernel holds the
/// top's edges in another order then (they were numbered by it).
#[test]
fn a_new_size_keeps_the_names_of_what_is_drawn_on_a_face() {
    let units = UnitPrefs::default();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let rectangle = |b: DVec2| {
        let mut s = noshape_sketch::Sketch::new();
        s.corner_rectangle(mm(10.0, 5.0), b);
        ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() }))
    };
    let mut ps = PartStudio::new();
    let add = |ps: &mut PartStudio, plane: Reference, sketch: ParamValue, depth: &str, imprinted: bool| {
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![plane]));
        f.params.set("sketch", sketch);
        let id = f.id;
        ps.features.push(f);
        let r = regen(ps, &units);
        let drawn = r.context.sketches.iter().find(|s| s.feature == id).unwrap();
        let i = (0..drawn.regions.len()).find(|&i| drawn.imprinted.get(i).copied().unwrap_or(false) == imprinted).expect("the region");
        let key = noshape_model::regen::eval::encode_region_key(&drawn.regions[i].id);
        let mut e = ps.new_feature("extrude", &units).unwrap();
        e.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: id, key }]));
        e.params.set("depth", ParamValue::Expr(ExprValue::new(depth)));
        if ps.features.len() > 1 {
            e.params.set("operationType", ParamValue::Enum("ADD".into()));
            e.params.set("defaultScope", ParamValue::Bool(true));
        }
        let made = e.id;
        ps.features.push(e);
        made
    };
    let top = |ps: &PartStudio, of: noshape_model::reference::FeatureId| {
        let r = regen(ps, &units);
        let n = r.context.bodies[0].faces.iter().find(|n| n.creator() == Some(of) && format!("{n:?}").contains("CapEnd")).expect("its top");
        Reference::Face((**n).clone())
    };
    let mut plate = noshape_sketch::Sketch::new();
    plate.corner_rectangle(DVec2::ZERO, mm(60.0, 40.0));
    let plate = ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: plate, ..Default::default() }));
    let plate = add(&mut ps, Reference::Plane(DatumPlane::Top), plate, "10 mm", false);
    let on = top(&ps, plate);
    let boss = add(&mut ps, on, rectangle(mm(40.0, 20.0)), "8 mm", false);
    for imprinted in [false, true] {
        let mut ps = ps.clone();
        let on = top(&ps, boss);
        let mut circle = noshape_sketch::Sketch::new();
        circle.add_circle(mm(20.0, 12.0), 0.004);
        let pin = add(&mut ps, on, ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: circle, ..Default::default() })), "5 mm", imprinted);
        let names = |ps: &PartStudio, width: f64| {
            let mut ps = ps.clone();
            ps.features[2].params.set("sketch", rectangle(mm(10.0 + width, 20.0)));
            let r = regen(&ps, &units);
            let b = &r.context.bodies[0];
            let of_pin = |n: &noshape_model::reference::TopoName| n.creator() == Some(pin);
            let faces: std::collections::BTreeSet<String> = b.faces.iter().filter(|n| of_pin(n)).map(|n| format!("{n:?}")).collect();
            let edges: std::collections::BTreeSet<String> =
                b.edges.iter().filter(|n| matches!(&***n, noshape_model::reference::TopoName::Edge { faces, .. } if faces.iter().all(|f| of_pin(f)))).map(|n| format!("{n:?}")).collect();
            (faces, edges, b.shape.volume().unwrap() * 1e9)
        };
        let (faces, edges, _) = names(&ps, 30.0);
        for width in [20.0, 45.0, 50.0, 55.0] {
            let (f, e, volume) = names(&ps, width);
            assert_eq!(f, faces, "the pin's faces at {width} mm, imprinted {imprinted}");
            assert_eq!(e, edges, "the pin's edges at {width} mm, imprinted {imprinted}");
            let circle = std::f64::consts::PI * 16.0;
            let area = if imprinted { width * 15.0 - circle } else { circle };
            let beyond = (width - 50.0).max(0.0) * 15.0 * 8.0;
            let expected = 24000.0 + (width.min(50.0) * 15.0 * 8.0) + beyond + area * 5.0;
            assert!((volume - expected).abs() < 1e-3, "{width} mm, imprinted {imprinted}: {volume} mm³, not {expected}");
        }
    }
}

/// Live (skb 10-25, l.15801): a model edge used in a sketch on a face is a line in the edge's place; it follows the
/// model when the block grows, and the sketch's plane rises with the face.
#[test]
fn a_used_edge_follows_the_model_and_the_face_sketch_rises_with_it() {
    let (mut ps, units) = block();
    let r = regen(&ps, &units);
    let body = &r.context.bodies[0];
    let cap = body.faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    let frame = PlaneFrame { origin: glam::DVec3::new(0.0, 0.0, 0.025), ..PlaneFrame::TOP };
    // The cap's front edge (y = -25 mm), projected as Use does.
    let (edge, line) = body.edges.iter().find_map(|n| {
        let shape = noshape_model::regen::measure::resolve_shapes(&r.context, &Reference::Edge((**n).clone())).into_iter().next()?;
        let c = noshape_model::regen::features::sketch::project_edge(&shape, &frame)?;
        let (a, b) = (frame.to_world(c.start_point()), frame.to_world(c.end_point()));
        ((a.y + 0.025).abs() < 1e-9 && (b.y + 0.025).abs() < 1e-9 && (a.z - 0.025).abs() < 1e-9 && (b.z - 0.025).abs() < 1e-9 && (a - b).length() > 0.05).then(|| ((**n).clone(), c))
    }).expect("the top front edge");
    let mut sk = noshape_sketch::Sketch::new();
    let used = sk.add_line(line.start_point(), line.end_point());
    sk.set_external(used, true).unwrap();
    let data = SketchData { sketch: sk, external_refs: [(used.0, Reference::Edge(edge))].into_iter().collect(), ..Default::default() };
    let mut s2 = ps.new_feature("sketch", &units).unwrap();
    s2.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*cap).clone())]));
    s2.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let s2_id = s2.id;
    ps.features.push(s2);
    let used_line = |r: &noshape_model::regen::RegenResult| {
        let s = r.context.sketches.iter().find(|s| s.feature == s2_id).unwrap();
        let c = s.sketch.curve(used).unwrap();
        let (a, b) = (s.frame.to_world(c.start_point()), s.frame.to_world(c.end_point()));
        (a.z.max(b.z), (a - b).length(), a.y.max(b.y))
    };
    let (z, len, y) = used_line(&regen(&ps, &units));
    assert!((z - 0.025).abs() < 1e-9 && (len - 0.1).abs() < 1e-9 && (y + 0.025).abs() < 1e-9, "z {z} len {len} y {y}");

    // A taller (40 mm) and wider (120 mm) block: the line rises with the face and lengthens.
    if let Some(ParamValue::Expr(e)) = ps.features[1].params.0.get_mut("depth") {
        *e = ExprValue::new("40 mm");
    }
    if let Some(ParamValue::Sketch(d)) = ps.features[0].params.0.get_mut("sketch") {
        let d = std::sync::Arc::make_mut(d);
        let pts: Vec<EntityId> = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
        for p in &pts[1..3] {
            let q = d.sketch.point(*p).unwrap();
            d.sketch.set_point(*p, q + DVec2::new(0.02, 0.0)).unwrap();
        }
    }
    let r = regen(&ps, &units);
    let (z, len, y) = used_line(&r);
    assert!((z - 0.04).abs() < 1e-9, "the used line rose with the face: z {z}");
    assert!((len - 0.12).abs() < 1e-9 && (y + 0.025).abs() < 1e-9, "it follows the wider block: len {len} y {y}");
}

/// Live (skasm plane-use-1125 (10)): a used edge whose source is gone (its extrude suppressed) stays where it was, as
/// free geometry drawn blue (not external), and the sketch warns.
#[test]
fn a_lost_used_edge_stays_as_free_geometry() {
    let (mut ps, units) = block();
    let r = regen(&ps, &units);
    let frame = PlaneFrame::TOP;
    let (edge, line) = r.context.bodies[0].edges.iter().find_map(|n| {
        let shape = noshape_model::regen::measure::resolve_shapes(&r.context, &Reference::Edge((**n).clone())).into_iter().next()?;
        let c = noshape_model::regen::features::sketch::project_edge(&shape, &frame)?;
        let (a, b) = (frame.to_world(c.start_point()), frame.to_world(c.end_point()));
        ((a.y + 0.025).abs() < 1e-9 && (b.y + 0.025).abs() < 1e-9 && (a - b).length() > 0.05).then(|| ((**n).clone(), c))
    }).expect("a front edge");
    let mut sk = noshape_sketch::Sketch::new();
    let used = sk.add_line(line.start_point(), line.end_point());
    sk.set_external(used, true).unwrap();
    let data = SketchData { sketch: sk, external_refs: [(used.0, Reference::Edge(edge))].into_iter().collect(), ..Default::default() };
    let mut s2 = ps.new_feature("sketch", &units).unwrap();
    s2.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    s2.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let s2_id = s2.id;
    ps.features.push(s2);
    let shown = |r: &noshape_model::regen::RegenResult| {
        let d = r.display.sketches.iter().find(|s| s.feature == s2_id).unwrap();
        let c = d.curves.iter().find(|c| c.entity == used.0).unwrap();
        (c.external, c.state)
    };
    assert!(regen(&ps, &units).context.sketches.iter().any(|s| s.feature == s2_id));
    assert!(shown(&regen(&ps, &units)).0, "used: external");
    ps.features[1].suppressed = true;
    let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
    let f = r.display.features.iter().find(|f| f.id == s2_id).unwrap();
    assert_eq!((f.status, f.message.as_deref()), (FeatureStatus::Warning, Some("Some external references are missing.")));
    let (external, state) = shown(&r);
    assert!(!external && state == noshape_model::display::SketchEntityState::Under, "lost: free, {state:?}");
    let s = r.context.sketches.iter().find(|s| s.feature == s2_id).unwrap();
    let c = s.sketch.curve(used).unwrap();
    assert!((c.start_point() - line.start_point()).length() < 1e-9 && (c.end_point() - line.end_point()).length() < 1e-9, "kept where it was");
    // Live used22-box-failed s54: it measures as its last geometry.
    let m = noshape_model::regen::measure::measure(&r.context, &[Reference::SketchEntity { sketch: s2_id, entity: used.0 }]);
    assert!(m.iter().any(|(n, _)| n == "Length"), "measured: {m:?}");
}

/// Live (skasm spline-image-1125 (4)): a spline whose end was dropped on its own start, not closed, warns.
#[test]
fn a_spline_ending_on_its_own_start_warns_as_live() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut data = SketchData::default();
    let s = data.sketch.add_fit_spline_with_handles(&[DVec2::new(0.0, 0.0), DVec2::new(0.03, 0.02), DVec2::new(0.06, 0.0), DVec2::new(0.09, 0.02)]).unwrap();
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data.clone())));
    let id = sketch.id;
    ps.features.push(sketch);
    let message = |ps: &PartStudio| {
        let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &RegenOptions::default());
        r.display.features.iter().find(|f| f.id == id).map(|f| (f.status, f.message.clone()))
    };
    assert_eq!(message(&ps), Some((FeatureStatus::Ok, None)));
    let fresh = data.clone();
    let end = data.sketch.entity(s).unwrap().point_refs()[3];
    data.sketch.set_point(end, DVec2::ZERO).unwrap();
    ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    let degenerate = Some((FeatureStatus::Warning, Some("Some of the geometry intersects itself or is degenerate.".to_string())));
    assert_eq!(message(&ps), degenerate);
    // Live sp466-handle-shorten s33: the start handle's tip dropped on the start.
    let mut data = fresh;
    let Some(noshape_sketch::Geometry::FitSpline { handles: Some((h0, _)), .. }) = data.sketch.entity(s).map(|e| e.geometry.clone()) else { panic!("handles") };
    data.sketch.set_point(h0, DVec2::ZERO).unwrap();
    ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data.clone())));
    assert_eq!(message(&ps), degenerate);
    // Dropped there by a drag: held by a third COINCIDENT, its arm of no length.
    data.sketch.add_handle_arms(s);
    let start = data.sketch.entity(s).unwrap().point_refs()[0];
    data.sketch.add_constraint(noshape_sketch::ConstraintKind::Coincident { a: h0, b: start }).unwrap();
    ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
    assert_eq!(message(&ps), degenerate);
}

/// A face's closed curved edge is imprinted too (asm-isaac-ball a04711's Sketch 1 on an in-context face with a full
/// ellipse hole: live splits the slot by its edges; ours had dropped the whole imprint for that one periodic edge). A
/// 60 x 40 mm block with an elliptical hole (6 x 4 mm semi-axes about (15, 20)), a line across its top at x = 30: the
/// hole's inside is a piece of its own.
#[test]
fn a_face_with_an_elliptical_hole_imprints_the_hole() {
    let units = UnitPrefs::default();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::ZERO, mm(60.0, 40.0));
    sk.add_ellipse(mm(15.0, 20.0), mm(6.0, 0.0), 0.004);
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    let regions = regen(&ps, &units).display.sketches[0].regions.clone();
    let plate = regions.iter().max_by(|a, b| a.area.total_cmp(&b.area)).expect("the plate's region").key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key: plate }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("10 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let top = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    let mut s = noshape_sketch::Sketch::new();
    s.add_line(mm(30.0, -10.0), mm(30.0, 50.0));
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*top).clone())]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() })));
    let id = f.id;
    ps.features.push(f);
    let r = regen(&ps, &units);
    let s = r.context.sketches.iter().find(|s| s.feature == id).unwrap();
    let mut areas: Vec<f64> = s.regions.iter().map(|g| g.area() * 1e6).collect();
    areas.sort_by(f64::total_cmp);
    let hole = std::f64::consts::PI * 6.0 * 4.0;
    let want = [hole, 1200.0 - hole, 1200.0];
    assert!(areas.len() == 3 && areas.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3), "{areas:?}, want {want:?}");
}

/// A ring sketched round a plate's bore, its inner circle on the bore's edge, extrudes as the ring alone when the whole
/// sketch is picked: the disc in it stays an inner loop although the face's edge keeps its circle (live: Infento
/// 1dc32b's Extrude 15, a 24 mm boss round an 8 mm bore). A ring the bore's edge splits stays whole (motor-mount-jack).
#[test]
fn a_ring_round_a_bore_leaves_the_bore_open() {
    let units = UnitPrefs::default();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.corner_rectangle(DVec2::ZERO, mm(60.0, 40.0));
    sk.add_circle(mm(20.0, 20.0), 0.004);
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let plate = sketch.id;
    ps.features.push(sketch);
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::Sketch(plate)]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("10 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let top = r.context.bodies[0].faces.iter().find(|n| format!("{n:?}").contains("CapEnd")).expect("top cap face").clone();
    for (inner, outer) in [(4.0, 12.0), (2.0, 12.0)] {
        let mut s = noshape_sketch::Sketch::new();
        s.add_circle(mm(20.0, 20.0), inner * 1e-3);
        s.add_circle(mm(20.0, 20.0), outer * 1e-3);
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Face((*top).clone())]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: s, ..Default::default() })));
        let ring = f.id;
        let mut p = ps.clone();
        p.features.push(f);
        let mut ex = p.new_feature("extrude", &units).unwrap();
        ex.params.set("entities", ParamValue::Query(vec![Reference::Sketch(ring)]));
        ex.params.set("depth", ParamValue::Expr(ExprValue::new("2 mm")));
        p.features.push(ex);
        let r = regen(&p, &units);
        let made: f64 = r.context.bodies.iter().skip(1).map(|b| b.shape.volume().unwrap() * 1e9).sum();
        let want = std::f64::consts::PI * (outer * outer - inner * inner) * 2.0;
        assert!((made - want).abs() < 1e-3, "a ring {inner} to {outer} mm: {made} mm3, want {want}");
    }
}

/// Live text23-pin-use-face s17: u on the top circle edge of a pin (a circle r5 through (5, 0) on Top, extruded 30 mm)
/// from the Front plane: one line, (5, 30) to (-5, 30), ending at the circle's start (its seam at -x, Parasolid's frame).
#[test]
fn a_circle_seen_edge_on_is_used_toward_its_start() {
    let units = UnitPrefs::default();
    let mut ps = PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(DVec2::ZERO, 0.005);
    let mut sketch = ps.new_feature("sketch", &units).unwrap();
    sketch.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    sketch.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
    let sketch_id = sketch.id;
    ps.features.push(sketch);
    let key = regen(&ps, &units).display.sketches[0].regions[0].key.clone();
    let mut ex = ps.new_feature("extrude", &units).unwrap();
    ex.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sketch_id, key }]));
    ex.params.set("depth", ParamValue::Expr(ExprValue::new("30 mm")));
    ps.features.push(ex);
    let r = regen(&ps, &units);
    let all: Vec<(DVec2, DVec2)> = r.context.bodies[0].edges.iter().filter_map(|n| {
        let shape = noshape_model::regen::measure::resolve_shapes(&r.context, &Reference::Edge((**n).clone())).into_iter().next()?;
        match noshape_model::regen::features::sketch::project_edge_any(&shape, &PlaneFrame::FRONT)? {
            noshape_model::regen::features::sketch::SectionCurve::Exact(c) => Some((c.start_point(), c.end_point())),
            _ => None,
        }
    }).collect();
    let lines: Vec<_> = all.iter().copied().filter(|(a, b)| (a.y - 0.03).abs() < 1e-9 && (b.y - 0.03).abs() < 1e-9).collect();
    assert_eq!(lines.len(), 1, "{all:?}");
    let (a, b) = lines[0];
    assert!((a - DVec2::new(0.005, 0.03)).length() < 1e-9 && (b - DVec2::new(-0.005, 0.03)).length() < 1e-9, "{a:?} -> {b:?}");
}
