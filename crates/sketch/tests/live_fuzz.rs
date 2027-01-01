//! Sketch solver fuzz against live Onshape (user 11-02): random but
//! plausible sketches (rectangles, polygons, line-arc-line chains, slots,
//! circles; random relations and dimensions near the drawn values, some
//! redundant or conflicting), each built the same way in ours and as
//! Onshape REST JSON (BTMSketch entities and constraints, lengths in metres)
//! for live to post. A batch file (`fixtures/live_fuzz/sketch-N.json`) holds
//! the cases with our answers; live's answers come back as
//! `sketch-N.live.json` and `live_matches` compares them (T2).
//!
//! Write batch n: `LIVE_FUZZ_WRITE=<n> cargo test -p noshape-sketch --test all live_fuzz::write_batch -- --ignored`.
use noshape_sketch::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
    fn chance(&mut self, p: f64) -> bool {
        self.next() < p
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Line,
    Arc,
    Circle,
    /// Fit spline or conic (named endpoints only).
    Free,
}

/// One case built in both forms.
struct Case {
    sk: Sketch,
    /// Named points (`l1.start`, `a2.center`) -> ours.
    points: Vec<(String, EntityId)>,
    /// Named curves -> ours, kind.
    curves: Vec<(String, EntityId, Kind)>,
    /// Constraint names -> ours (None: ours refused it).
    cons: Vec<(String, Option<ConstraintId>)>,
    /// What each constraint is (for the reader).
    spec: Vec<Value>,
    os_entities: Vec<Value>,
    os_constraints: Vec<Value>,
    /// Generator version 2 (batch 3 on, seeds from 201): splines in the form
    /// Onshape solves (live 1772), no relation repeated.
    v2: bool,
}

const MM: f64 = 1e-3;

fn s(id: &str, v: &str) -> Value {
    json!({"btType": "BTMParameterString-149", "parameterId": id, "value": v})
}
fn q(id: &str, mm: f64) -> Value {
    json!({"btType": "BTMParameterQuantity-147", "parameterId": id, "expression": format!("{mm:.6} mm"), "isInteger": false, "value": 0, "units": ""})
}
fn dir(v: &str) -> Value {
    json!({"btType": "BTMParameterEnum-145", "parameterId": "direction", "enumName": "DimensionDirection", "value": v})
}

impl Case {
    fn new() -> Case {
        Case { sk: Sketch::new(), points: Vec::new(), curves: Vec::new(), cons: Vec::new(), spec: Vec::new(), os_entities: Vec::new(), os_constraints: Vec::new(), v2: false }
    }
    fn point(&self, name: &str) -> EntityId {
        self.points.iter().find(|(n, _)| n == name).unwrap().1
    }
    fn curve(&self, name: &str) -> EntityId {
        self.curves.iter().find(|(n, _, _)| n == name).unwrap().1
    }
    fn pos(&self, name: &str) -> DVec2 {
        self.sk.point(self.point(name)).unwrap()
    }
    fn line(&mut self, a: DVec2, b: DVec2) -> String {
        let id = format!("l{}", self.curves.len() + 1);
        let e = self.sk.add_line(a * MM, b * MM);
        let Some(Geometry::Line { start, end }) = self.sk.entity(e).map(|x| x.geometry.clone()) else { unreachable!() };
        self.points.push((format!("{id}.start"), start));
        self.points.push((format!("{id}.end"), end));
        self.curves.push((id.clone(), e, Kind::Line));
        let d = (b - a) * MM;
        let l = d.length();
        self.os_entities.push(json!({"btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": l,
            "geometry": {"btType": "BTCurveGeometryLine-117", "pntX": a.x * MM, "pntY": a.y * MM, "dirX": d.x / l, "dirY": d.y / l}}));
        id
    }
    /// CCW arc from angle `a0` to `a1` (radians).
    fn arc(&mut self, c: DVec2, r: f64, a0: f64, a1: f64) -> String {
        let id = format!("a{}", self.curves.len() + 1);
        let e = self.sk.add_arc_angles(c * MM, r * MM, a0, a1);
        let Some(Geometry::Arc { center, start, end }) = self.sk.entity(e).map(|x| x.geometry.clone()) else { unreachable!() };
        self.points.push((format!("{id}.start"), start));
        self.points.push((format!("{id}.end"), end));
        self.points.push((format!("{id}.center"), center));
        self.curves.push((id.clone(), e, Kind::Arc));
        let a1 = if a1 <= a0 { a1 + std::f64::consts::TAU } else { a1 };
        self.os_entities.push(json!({"btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "centerId": format!("{id}.center"), "startParam": a0, "endParam": a1,
            "geometry": {"btType": "BTCurveGeometryCircle-115", "radius": r * MM, "xCenter": c.x * MM, "yCenter": c.y * MM, "xDir": 1.0, "yDir": 0.0, "clockwise": false}}));
        id
    }
    /// Open interpolating spline through `pts` (natural ends).
    fn spline(&mut self, pts: &[DVec2]) -> String {
        let id = format!("p{}", self.curves.len() + 1);
        let mm: Vec<DVec2> = pts.iter().map(|p| *p * MM).collect();
        let e = self.sk.add_fit_spline(&mm).unwrap();
        let (a, b) = self.sk.endpoints(e).unwrap();
        self.points.push((format!("{id}.start"), a));
        self.points.push((format!("{id}.end"), b));
        self.curves.push((id.clone(), e, Kind::Free));
        let flat: Vec<f64> = mm.iter().flat_map(|p| [p.x, p.y]).collect();
        if !self.v2 {
            self.os_entities.push(json!({"btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 1.0,
                "geometry": {"btType": "BTCurveGeometryInterpolatedSpline-116", "isPeriodic": false, "interpolationPoints": flat, "startDerivativeX": 0.0, "startDerivativeY": 0.0, "endDerivativeX": 0.0, "endDerivativeY": 0.0, "startHandleX": 0.0, "startHandleY": 0.0, "endHandleX": 0.0, "endHandleY": 0.0, "derivatives": {}}}));
            return id;
        }
        // Live 1772's working form: internal point ids, the point count, the
        // ends tied to the first / last internal points, and real end
        // derivatives (ours: the natural ends', per unit of a 0–1 parameter).
        let (d0, d1) = match self.sk.curve(e) {
            Some(Curve2::Nurbs(nb)) => {
                let (a, b) = nb.domain();
                (nb.eval_ders(a)[1] * (b - a), nb.eval_ders(b)[1] * (b - a))
            }
            _ => (DVec2::X, DVec2::X),
        };
        let n = mm.len();
        let mut internal: Vec<String> = (0..n).map(|k| format!("{id}.{k}.internal")).collect();
        internal.push(format!("{id}.startHandle"));
        internal.push(format!("{id}.endHandle"));
        self.os_entities.push(json!({"btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 1.0,
            "internalIds": internal,
            "parameters": [
                {"btType": "BTMParameterBoolean-144", "parameterId": "geometryIsPeriodic", "value": false},
                {"btType": "BTMParameterQuantity-147", "parameterId": "splinePointCount", "expression": format!("{n}.0"), "isInteger": false, "value": 0, "units": ""}
            ],
            "geometry": {"btType": "BTCurveGeometryInterpolatedSpline-116", "isPeriodic": false, "interpolationPoints": flat, "startDerivativeX": d0.x, "startDerivativeY": d0.y, "endDerivativeX": d1.x, "endDerivativeY": d1.y, "startHandleX": 0.0, "startHandleY": 0.0, "endHandleX": 0.0, "endHandleY": 0.0, "derivatives": {}}}));
        for (end, k) in [("start", 0), ("end", n - 1)] {
            self.os_constraints.push(json!({"btType": "BTMSketchConstraint-2", "constraintType": "COINCIDENT", "entityId": format!("{id}.{end}.tie"), "parameters": [s("localFirst", &format!("{id}.{end}")), s("localSecond", &format!("{id}.{k}.internal"))]}));
        }
        id
    }
    fn conic(&mut self, a: DVec2, ctrl: DVec2, b: DVec2, rho: f64) -> String {
        let id = format!("q{}", self.curves.len() + 1);
        let e = self.sk.add_conic(a * MM, ctrl * MM, b * MM, rho).unwrap();
        let (pa, pb) = self.sk.endpoints(e).unwrap();
        self.points.push((format!("{id}.start"), pa));
        self.points.push((format!("{id}.end"), pb));
        self.curves.push((id.clone(), e, Kind::Free));
        self.os_entities.push(json!({"btType": "BTMSketchCurveSegment-155", "entityId": id, "startPointId": format!("{id}.start"), "endPointId": format!("{id}.end"), "startParam": 0.0, "endParam": 1.0,
            "geometry": {"btType": "BTCurveGeometryConic-2284", "rho": rho, "points": [a.x * MM, a.y * MM, ctrl.x * MM, ctrl.y * MM, b.x * MM, b.y * MM]}}));
        id
    }
    /// Angle from line `a` to line `b`, counter-clockwise (degrees).
    fn angle(&mut self, a: &str, b: &str, deg: f64) {
        let (x, y) = (self.curve(a), self.curve(b));
        self.con(ConstraintKind::Angle { a: x, b: y, value: deg.to_radians() }, "ANGLE", vec![s("localFirst", a), s("localSecond", b),
            json!({"btType": "BTMParameterQuantity-147", "parameterId": "angle", "expression": format!("{deg:.6} deg"), "isInteger": false, "value": 0, "units": ""}),
            json!({"btType": "BTMParameterBoolean-144", "parameterId": "clockwise", "value": false}),
            json!({"btType": "BTMParameterBoolean-144", "parameterId": "aligned", "value": true}),
            json!({"btType": "BTMParameterBoolean-144", "parameterId": "flipped", "value": false})], json!({"first": a, "second": b, "deg": deg}));
    }
    fn circle(&mut self, c: DVec2, r: f64) -> String {
        let id = format!("c{}", self.curves.len() + 1);
        let e = self.sk.add_circle(c * MM, r * MM);
        let Some(Geometry::Circle { center, .. }) = self.sk.entity(e).map(|x| x.geometry.clone()) else { unreachable!() };
        self.points.push((format!("{id}.center"), center));
        self.curves.push((id.clone(), e, Kind::Circle));
        self.os_entities.push(json!({"btType": "BTMSketchCurve-4", "entityId": id, "centerId": format!("{id}.center"),
            "geometry": {"btType": "BTCurveGeometryCircle-115", "radius": r * MM, "xCenter": c.x * MM, "yCenter": c.y * MM, "xDir": 1.0, "yDir": 0.0, "clockwise": false}}));
        id
    }
    /// A constraint in both forms: ours (`kind`), Onshape's type and parameters.
    fn con(&mut self, kind: ConstraintKind, os_type: &str, params: Vec<Value>, spec: Value) {
        let name = format!("k{}", self.cons.len() + 1);
        let ours = self.sk.add_constraint(kind).ok();
        self.cons.push((name.clone(), ours));
        let mut sp = spec;
        sp["id"] = json!(name);
        sp["type"] = json!(os_type);
        self.spec.push(sp);
        self.os_constraints.push(json!({"btType": "BTMSketchConstraint-2", "constraintType": os_type, "entityId": name, "parameters": params}));
    }
    /// Removes constraints from the newest back while the sketch is
    /// over-defined (v2 batches; the shapes' own constraints never are).
    fn drop_overdefining(&mut self) {
        loop {
            let mut probe = self.sk.clone();
            let rep = probe.solve();
            let Some(&last) = rep.conflicting().iter().max() else { return };
            let Some(k) = self.cons.iter().position(|(_, o)| *o == Some(last)) else { return };
            self.sk.remove_constraint(last).unwrap();
            self.cons.remove(k);
            self.spec.remove(k);
            // Onshape constraints: the spline ties are extra entries; find by id.
            let name = format!("k{}", k + 1);
            if let Some(i) = self.os_constraints.iter().position(|x| x["entityId"] == name.as_str()) {
                self.os_constraints.remove(i);
            }
            // Keep the k-numbering dense: rename the later ones.
            for (j, entry) in self.cons.iter_mut().enumerate().skip(k) {
                entry.0 = format!("k{}", j + 1);
            }
            for (j, sp) in self.spec.iter_mut().enumerate().skip(k) {
                sp["id"] = json!(format!("k{}", j + 1));
            }
            let mut j = 0;
            for oc in self.os_constraints.iter_mut() {
                if oc["entityId"].as_str().is_some_and(|x| x.starts_with('k')) {
                    j += 1;
                    oc["entityId"] = json!(format!("k{j}"));
                }
            }
        }
    }

    fn coincident(&mut self, a: &str, b: &str) {
        let (x, y) = (self.point(a), self.point(b));
        self.con(ConstraintKind::Coincident { a: x, b: y }, "COINCIDENT", vec![s("localFirst", a), s("localSecond", b)], json!({"first": a, "second": b}));
    }
    fn on_curve(&mut self, p: &str, c: &str) {
        if self.v2 && self.spec.iter().any(|k| k["type"] == "COINCIDENT" && k["first"] == p && k["second"] == c) {
            return;
        }
        let (x, y) = (self.point(p), self.curve(c));
        self.con(ConstraintKind::Coincident { a: x, b: y }, "COINCIDENT", vec![s("localFirst", p), s("localSecond", c)], json!({"first": p, "second": c}));
    }
    fn pair(&mut self, os: &str, a: &str, b: &str) {
        // v2: a relation already there (either order) isn't added again.
        if self.v2 && self.spec.iter().any(|k| k["type"] == os && ((k["first"] == a && k["second"] == b) || (k["first"] == b && k["second"] == a))) {
            return;
        }
        let (x, y) = (self.curve(a), self.curve(b));
        let kind = match os {
            "PARALLEL" => ConstraintKind::Parallel { a: x, b: y },
            "PERPENDICULAR" => ConstraintKind::Perpendicular { a: x, b: y },
            "EQUAL" => ConstraintKind::Equal { a: x, b: y },
            "TANGENT" => ConstraintKind::Tangent { a: x, b: y },
            "CONCENTRIC" => ConstraintKind::Concentric { a: x, b: y },
            _ => unreachable!(),
        };
        self.con(kind, os, vec![s("localFirst", a), s("localSecond", b)], json!({"first": a, "second": b}));
    }
    fn hv(&mut self, horizontal: bool, l: &str) {
        let x = self.curve(l);
        let (kind, os) = if horizontal { (ConstraintKind::Horizontal { a: x, b: None }, "HORIZONTAL") } else { (ConstraintKind::Vertical { a: x, b: None }, "VERTICAL") };
        self.con(kind, os, vec![s("localFirst", l)], json!({"first": l}));
    }
    fn length(&mut self, l: &str, mm: f64) {
        let x = self.curve(l);
        self.con(ConstraintKind::Length { curve: x, value: mm * MM }, "LENGTH", vec![s("localFirst", l), dir("MINIMUM"), q("length", mm)], json!({"first": l, "mm": mm}));
    }
    /// Distance between two named points, or a point and a line.
    fn distance(&mut self, a: &str, b: &str, mm: f64) {
        let x = self.points.iter().find(|(n, _)| n == a).map(|p| p.1).unwrap_or_else(|| self.curve(a));
        let y = self.points.iter().find(|(n, _)| n == b).map(|p| p.1).unwrap_or_else(|| self.curve(b));
        self.con(ConstraintKind::Distance { a: x, b: y, value: mm * MM, mode: DistanceMode::Center }, "DISTANCE", vec![s("localFirst", a), s("localSecond", b), dir("MINIMUM"), q("length", mm)], json!({"first": a, "second": b, "mm": mm}));
    }
    /// Makes a curve construction geometry.
    fn construction(&mut self, c: &str) {
        let x = self.curve(c);
        self.sk.set_construction(x, true).unwrap();
        if let Some(e) = self.os_entities.iter_mut().find(|e| e["entityId"] == c) {
            e["isConstruction"] = json!(true);
        }
    }
    /// Points `a` and `b` symmetric about the line `axis`.
    fn symmetric(&mut self, a: &str, b: &str, axis: &str) {
        let (x, y, z) = (self.point(a), self.point(b), self.curve(axis));
        // (Onshape's type is MIRROR: live 1806.)
        self.con(ConstraintKind::Symmetric { a: x, b: y, axis: z }, "MIRROR", vec![s("localFirst", a), s("localSecond", b), s("localMirror", axis)], json!({"first": a, "second": b, "mirror": axis}));
    }
    /// Point `p` at the midpoint of line `l`.
    fn midpoint(&mut self, p: &str, l: &str) {
        let (x, y) = (self.point(p), self.curve(l));
        // (The UI's form, localEntity1 / localEntity2: live 1806.)
        self.con(ConstraintKind::Midpoint { point: x, curve: y }, "MIDPOINT", vec![s("localEntity1", p), s("localEntity2", l)], json!({"first": p, "second": l}));
    }
    fn radius(&mut self, c: &str, mm: f64, diameter: bool) {
        let x = self.curve(c);
        let (kind, os, v) = if diameter { (ConstraintKind::Diameter { curve: x, value: 2.0 * mm * MM }, "DIAMETER", 2.0 * mm) } else { (ConstraintKind::Radius { curve: x, value: mm * MM }, "RADIUS", mm) };
        self.con(kind, os, vec![s("localFirst", c), q("length", v)], json!({"first": c, "mm": v}));
    }
}

/// Batch 4 on (seeds 301 on): everyday profiles as a regeneration meets
/// them after a dimension's new value (a variable, a configuration): a
/// dimensioned corner rectangle, a filleted rectangle, a slot, an L-bracket,
/// a bolt circle; each drawn solved, then one or two of its dimensions set
/// 0.75–1.35 times what the drawing measures.
fn everyday(seed: u64) -> Case {
    use std::f64::consts::{FRAC_PI_2, PI};
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
    for _ in 0..4 {
        r.next();
    }
    let mut c = Case::new();
    c.v2 = true;
    let v = DVec2::new;
    let shapes = 1 + r.below(2);
    for k in 0..shapes {
        let o = v(k as f64 * 80.0 + r.range(-10.0, 10.0), r.range(-10.0, 10.0));
        // Each dimension at the drawing's value, or changed.
        let mut changes = 1 + r.below(2);
        let mut f = |r: &mut Rng| if changes > 0 && r.chance(0.6) {
            changes -= 1;
            r.range(0.75, 1.35)
        } else {
            1.0
        };
        // (Batch 6 on, seed 381: three more kinds; batch 7 on, seed 421,
        // three more; batch 8 on, seed 461, three more; batch 10 on, seed
        // 541, three more; batch 12 on, seed 621, three more; batch 13 on,
        // seed 661, three more; batch 14 on, seed 701, three more; batch 15
        // on, seed 741, three more; batch 16 on, seed 781, three more; batch
        // 17 on, seed 821, three more; batch 18 on, seed 861, three more;
        // batch 19 on, seed 901, three more; batch 20 on, seed 941, three
        // more; batch 21 on, seed 981, three more; batch 22 on, seed 1021,
        // three more.)
        match r.below(if seed >= 1021 { 50 } else if seed >= 981 { 47 } else if seed >= 941 { 44 } else if seed >= 901 { 41 } else if seed >= 861 { 38 } else if seed >= 821 { 35 } else if seed >= 781 { 32 } else if seed >= 741 { 29 } else if seed >= 701 { 26 } else if seed >= 661 { 23 } else if seed >= 621 { 20 } else if seed >= 541 { 17 } else if seed >= 461 { 14 } else if seed >= 421 { 11 } else if seed >= 381 { 8 } else { 5 }) {
            // Corner rectangle (live's tool constraints), width and height.
            0 => {
                let (w, h) = (r.range(15.0, 50.0), r.range(10.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                c.pair("PERPENDICULAR", &l[2], &l[3]);
                c.pair("PARALLEL", &l[0], &l[2]);
                c.pair("PARALLEL", &l[3], &l[1]);
                c.hv(true, &l[2]);
                let (fw, fh) = (f(&mut r), f(&mut r));
                c.length(&l[0], w * fw);
                if r.chance(0.8) {
                    c.length(&l[1], h * fh);
                }
            }
            // Rectangle with its four corners filleted (Equal arcs).
            1 => {
                let (w, h, rad) = (r.range(25.0, 50.0), r.range(18.0, 35.0), r.range(2.0, 6.0));
                let corners = [o + v(w, 0.0), o + v(w, h), o + v(0.0, h), o];
                let mut lines = Vec::new();
                let mut arcs = Vec::new();
                let pts = [(o + v(rad, 0.0), o + v(w - rad, 0.0)), (o + v(w, rad), o + v(w, h - rad)), (o + v(w - rad, h), o + v(rad, h)), (o + v(0.0, h - rad), o + v(0.0, rad))];
                for i in 0..4 {
                    lines.push(c.line(pts[i].0, pts[i].1));
                    let cc = corners[i] + match i { 0 => v(-rad, rad), 1 => v(-rad, -rad), 2 => v(rad, -rad), _ => v(rad, rad) };
                    let a0 = -FRAC_PI_2 + i as f64 * FRAC_PI_2;
                    arcs.push(c.arc(cc, rad, a0, a0 + FRAC_PI_2));
                }
                for i in 0..4 {
                    c.coincident(&format!("{}.end", lines[i]), &format!("{}.start", arcs[i]));
                    c.coincident(&format!("{}.end", arcs[i]), &format!("{}.start", lines[(i + 1) % 4]));
                    c.pair("TANGENT", &lines[i], &arcs[i]);
                    c.pair("TANGENT", &arcs[i], &lines[(i + 1) % 4]);
                    c.hv(i % 2 == 0, &lines[i]);
                }
                for i in 1..4 {
                    c.pair("EQUAL", &arcs[0], &arcs[i]);
                }
                let fr = f(&mut r);
                c.radius(&arcs[0], rad * fr, false);
                if r.chance(0.7) {
                    let fw = f(&mut r);
                    c.length(&lines[0], (w - 2.0 * rad) * fw);
                }
            }
            // Slot: two arcs, two lines; centre distance and radius.
            2 => {
                let (len, rad) = (r.range(15.0, 40.0), r.range(3.0, 9.0));
                let l1 = c.line(o + v(0.0, -rad), o + v(len, -rad));
                let a2 = c.arc(o + v(len, 0.0), rad, -FRAC_PI_2, FRAC_PI_2);
                let l3 = c.line(o + v(len, rad), o + v(0.0, rad));
                let a4 = c.arc(o, rad, FRAC_PI_2, 3.0 * FRAC_PI_2);
                c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
                c.coincident(&format!("{a2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
                c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
                for (a, b) in [(&l1, &a2), (&a2, &l3), (&l3, &a4), (&a4, &l1)] {
                    c.pair("TANGENT", a, b);
                }
                c.pair("EQUAL", &a2, &a4);
                c.hv(true, &l1);
                let (fl, fr) = (f(&mut r), f(&mut r));
                c.distance(&format!("{a4}.center"), &format!("{a2}.center"), len * fl);
                c.radius(&a2, rad * fr, false);
            }
            // L-bracket: six H / V lines, four lengths.
            3 => {
                let (w, h, t1, t2) = (r.range(25.0, 50.0), r.range(20.0, 40.0), r.range(4.0, 10.0), r.range(4.0, 10.0));
                let p = [o, o + v(w, 0.0), o + v(w, t1), o + v(t2, t1), o + v(t2, h), o + v(0.0, h)];
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[5], h * fs[1]);
                c.length(&l[1], t1 * fs[2]);
                c.length(&l[4], (h - t1) * fs[3]);
            }
            // Bolt circle: a big circle, three or four equal holes at a
            // distance from its centre.
            4 => {
                let (big, rad, n) = (r.range(15.0, 30.0), r.range(1.5, 4.0), 3 + r.below(2));
                let pcd = big * r.range(0.55, 0.75);
                let cb = c.circle(o, big);
                let holes: Vec<String> = (0..n).map(|i| c.circle(o + DVec2::from_angle(PI / 2.0 + i as f64 * 2.0 * PI / n as f64) * pcd, rad)).collect();
                for hh in &holes[1..] {
                    c.pair("EQUAL", &holes[0], hh);
                }
                let (fb, fp, fr) = (f(&mut r), f(&mut r), f(&mut r));
                c.radius(&cb, big * fb, true);
                c.radius(&holes[0], rad * fr, true);
                for hh in &holes {
                    c.distance(&format!("{cb}.center"), &format!("{hh}.center"), pcd * fp);
                }
            }
            // Washer: two concentric circles, both diameters.
            5 => {
                let (outer, inner) = (r.range(10.0, 25.0), r.range(3.0, 8.0));
                let co = c.circle(o, outer);
                let ci = c.circle(o + v(r.range(-0.5, 0.5), r.range(-0.5, 0.5)), inner);
                c.pair("CONCENTRIC", &co, &ci);
                let (fo, fi) = (f(&mut r), f(&mut r));
                c.radius(&co, outer * fo, true);
                c.radius(&ci, inner * fi, true);
            }
            // Plate with a hole: an H / V rectangle, width and height, a
            // circle's diameter and its centre's distances to the left and
            // bottom sides.
            6 => {
                let (w, h) = (r.range(30.0, 50.0), r.range(20.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let (dx, dy, rad) = (w * r.range(0.3, 0.7), h * r.range(0.3, 0.7), r.range(2.0, 5.0));
                let hole = c.circle(o + v(dx, dy), rad);
                let fs: Vec<f64> = (0..5).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[1], h * fs[1]);
                c.radius(&hole, rad * fs[2], true);
                c.distance(&format!("{hole}.center"), &l[3], dx * fs[3]);
                c.distance(&format!("{hole}.center"), &l[0], dy * fs[4]);
            }
            // Rectangle centred on a Vertical construction line: its bottom
            // corners Symmetric about it; width and height.
            8 => {
                let (w, h) = (r.range(20.0, 50.0), r.range(12.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let axis = c.line(o + v(w / 2.0, -6.0), o + v(w / 2.0, h + 6.0));
                c.construction(&axis);
                c.hv(false, &axis);
                c.symmetric(&format!("{}.start", l[0]), &format!("{}.end", l[0]), &axis);
                let (fw, fh) = (f(&mut r), f(&mut r));
                c.length(&l[0], w * fw);
                c.length(&l[1], h * fh);
            }
            // Triangle: a Horizontal base, its length, the left side's
            // length and the angle between them.
            9 => {
                let (b, side, deg) = (r.range(25.0, 50.0), r.range(15.0, 35.0), r.range(35.0, 75.0));
                let top = o + DVec2::from_angle(deg.to_radians()) * side;
                let l1 = c.line(o, o + v(b, 0.0));
                let l2 = c.line(o + v(b, 0.0), top);
                // (The left side drawn up from the base's start: the angle
                // from the base to it is the inner one, counter-clockwise.)
                let l3 = c.line(o, top);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{l3}.end"));
                c.coincident(&format!("{l3}.start"), &format!("{l1}.start"));
                c.hv(true, &l1);
                let (fb, fs, fa) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l1, b * fb);
                c.length(&l3, side * fs);
                // (Between 25° and 85°.)
                c.angle(&l1, &l3, (deg * fa).clamp(25.0, 85.0));
            }
            // Plate with a centred hole: an H / V rectangle, width and
            // height, a hole at the midpoint of its construction diagonal.
            10 => {
                let (w, h) = (r.range(30.0, 50.0), r.range(20.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let diag = c.line(o, o + v(w, h));
                c.construction(&diag);
                c.coincident(&format!("{diag}.start"), &format!("{}.start", l[0]));
                c.coincident(&format!("{diag}.end"), &format!("{}.start", l[2]));
                let rad = r.range(2.0, 6.0);
                let hole = c.circle(o + v(w / 2.0, h / 2.0), rad);
                c.midpoint(&format!("{hole}.center"), &diag);
                let (fw, fh, fr) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l[0], w * fw);
                c.length(&l[1], h * fh);
                c.radius(&hole, rad * fr, true);
            }
            // Hexagon as the polygon tool draws it: six Equal sides, their
            // corners on a construction circle, one side Horizontal; the
            // circle's diameter.
            11 => {
                let rad = r.range(8.0, 20.0);
                let p: Vec<DVec2> = (0..6).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - PI / 6.0 + i as f64 * PI / 3.0) * rad).collect();
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..6 {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let fr = f(&mut r);
                c.radius(&circle, rad * fr, true);
            }
            // Rectangle with a chamfered corner: H / V sides, the chamfer's
            // two legs Equal (a distance from the corner each way); width,
            // height and one leg.
            12 => {
                let (w, h) = (r.range(25.0, 50.0), r.range(18.0, 35.0));
                let ch = r.range(3.0, 7.0);
                let p = [o, o + v(w - ch, 0.0), o + v(w, ch), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..5).map(|i| c.line(p[i], p[(i + 1) % 5])).collect();
                for i in 0..5 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 5]));
                }
                c.hv(true, &l[0]);
                c.hv(false, &l[2]);
                c.hv(true, &l[3]);
                c.hv(false, &l[4]);
                c.angle(&l[0], &l[1], 45.0);
                let (fw, fh, fc) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l[4], h * fh);
                c.length(&l[3], w * fw);
                c.length(&l[1], ch * std::f64::consts::SQRT_2 * fc);
            }
            // Parallelogram: Horizontal base and top, the sides Parallel;
            // the base's length, a side's length and the angle between them.
            13 => {
                let (b, side, deg) = (r.range(25.0, 50.0), r.range(12.0, 30.0), r.range(50.0, 80.0));
                let d = DVec2::from_angle(deg.to_radians()) * side;
                let p = [o, o + v(b, 0.0), o + v(b, 0.0) + d, o + d];
                let l1 = c.line(p[0], p[1]);
                let l2 = c.line(p[1], p[2]);
                let l3 = c.line(p[2], p[3]);
                // (The left side drawn up from the base's start: the angle is
                // the inner one, counter-clockwise.)
                let l4 = c.line(p[0], p[3]);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{l4}.end"));
                c.coincident(&format!("{l4}.start"), &format!("{l1}.start"));
                c.hv(true, &l1);
                c.hv(true, &l3);
                c.pair("PARALLEL", &l2, &l4);
                let (fb, fs, fa) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l1, b * fb);
                c.length(&l4, side * fs);
                c.angle(&l1, &l4, (deg * fa).clamp(35.0, 85.0));
            }
            // Isosceles triangle: a Horizontal base, the two legs Equal;
            // the base's and a leg's lengths.
            14 => {
                let (b, hgt) = (r.range(20.0, 45.0), r.range(12.0, 30.0));
                let p = [o, o + v(b, 0.0), o + v(b / 2.0, hgt)];
                let l: Vec<String> = (0..3).map(|i| c.line(p[i], p[(i + 1) % 3])).collect();
                for i in 0..3 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 3]));
                }
                c.hv(true, &l[0]);
                c.pair("EQUAL", &l[1], &l[2]);
                let leg = (b * b / 4.0 + hgt * hgt).sqrt();
                let (fb, fl) = (f(&mut r), f(&mut r));
                c.length(&l[0], b * fb);
                // (A leg never under half the new base and a little.)
                c.length(&l[1], (leg * fl).max(b * fb * 0.55));
            }
            // Rectangle with its top-right corner rounded: H / V sides, the
            // arc Tangent to both; width, height and the radius.
            15 => {
                let (w, h, rad) = (r.range(25.0, 50.0), r.range(18.0, 35.0), r.range(3.0, 8.0));
                let l1 = c.line(o, o + v(w, 0.0));
                let l2 = c.line(o + v(w, 0.0), o + v(w, h - rad));
                let a3 = c.arc(o + v(w - rad, h - rad), rad, 0.0, FRAC_PI_2);
                let l4 = c.line(o + v(w - rad, h), o + v(0.0, h));
                let l5 = c.line(o + v(0.0, h), o);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
                c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
                c.coincident(&format!("{l4}.end"), &format!("{l5}.start"));
                c.coincident(&format!("{l5}.end"), &format!("{l1}.start"));
                c.pair("TANGENT", &l2, &a3);
                c.pair("TANGENT", &a3, &l4);
                c.hv(true, &l1);
                c.hv(false, &l2);
                c.hv(true, &l4);
                c.hv(false, &l5);
                let (fw, fh, fr) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l1, w * fw);
                c.length(&l5, h * fh);
                c.radius(&a3, (rad * fr).min(h * fh * 0.4), false);
            }
            // Flange: a circle with two Equal holes at the ends of a
            // Horizontal construction line through its centre (the centre
            // at the line's midpoint); both diameters and the holes' spacing.
            16 => {
                let (rb, rh) = (r.range(18.0, 30.0), r.range(2.0, 4.0));
                let half = rb * r.range(0.45, 0.7);
                let big = c.circle(o, rb);
                let cl = c.line(o + v(-half, 0.0), o + v(half, 0.0));
                c.construction(&cl);
                let h1 = c.circle(o + v(-half, 0.0), rh);
                let h2 = c.circle(o + v(half, 0.0), rh);
                c.coincident(&format!("{h1}.center"), &format!("{cl}.start"));
                c.coincident(&format!("{h2}.center"), &format!("{cl}.end"));
                c.midpoint(&format!("{big}.center"), &cl);
                c.hv(true, &cl);
                c.pair("EQUAL", &h1, &h2);
                let (fb, fs, fh) = (f(&mut r), f(&mut r), f(&mut r));
                c.radius(&big, rb * fb, true);
                c.length(&cl, (2.0 * half * fs).min(rb * fb * 1.5));
                c.radius(&h1, rh * fh, true);
            }
            // T profile: eight H / V lines, the flange's two overhangs
            // Equal; the flange's width and thickness, the stem's width and
            // height.
            17 => {
                let (w, t, sw, sh) = (r.range(30.0, 50.0), r.range(4.0, 8.0), r.range(6.0, 12.0), r.range(15.0, 30.0));
                let x0 = (w - sw) / 2.0;
                let p = [o + v(x0, 0.0), o + v(x0 + sw, 0.0), o + v(x0 + sw, sh), o + v(w, sh), o + v(w, sh + t), o + v(0.0, sh + t), o + v(0.0, sh), o + v(x0, sh)];
                let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
                for i in 0..8 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                c.pair("EQUAL", &l[2], &l[6]);
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.length(&l[4], w * fs[0]);
                c.length(&l[3], t * fs[1]);
                c.length(&l[0], (sw * fs[2]).min(w * fs[0] * 0.6));
                c.length(&l[1], sh * fs[3]);
            }
            // U bend (a sweep path): two Vertical legs joined over the top
            // by an arc Tangent to both; the legs' lengths and the radius.
            18 => {
                let (h1, h2, rad) = (r.range(15.0, 35.0), r.range(10.0, 30.0), r.range(5.0, 12.0));
                let l1 = c.line(o, o + v(0.0, h1));
                let a2 = c.arc(o + v(rad, h1), rad, 0.0, PI);
                let l3 = c.line(o + v(2.0 * rad, h1), o + v(2.0 * rad, h1 - h2));
                c.coincident(&format!("{l1}.end"), &format!("{a2}.end"));
                c.coincident(&format!("{a2}.start"), &format!("{l3}.start"));
                c.pair("TANGENT", &l1, &a2);
                c.pair("TANGENT", &a2, &l3);
                c.hv(false, &l1);
                c.hv(false, &l3);
                let (f1, f2, fr) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l1, h1 * f1);
                c.length(&l3, h2 * f2);
                c.radius(&a2, rad * fr, false);
            }
            // Stepped shaft's half profile (for a Revolve): six H / V lines
            // on a Horizontal axis line; both radii, the first step's
            // length and the whole length.
            19 => {
                let (r1, r2, l1, len) = (r.range(6.0, 12.0), r.range(3.0, 5.5), r.range(10.0, 25.0), r.range(35.0, 60.0));
                let p = [o, o + v(0.0, r1), o + v(l1, r1), o + v(l1, r2), o + v(len, r2), o + v(len, 0.0)];
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.hv(i % 2 == 1, &l[i]);
                }
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.length(&l[0], r1 * fs[0]);
                c.length(&l[4], (r2 * fs[1]).min(r1 * fs[0] * 0.8));
                c.length(&l[1], l1 * fs[2]);
                c.length(&l[5], (len * fs[3]).max(l1 * fs[2] * 1.3));
            }
            // Plate with two holes: an H / V rectangle, width and height,
            // two Equal holes, the first's diameter and distances to the
            // left and bottom sides, the second's to the right and bottom.
            20 => {
                let (w, h) = (r.range(35.0, 60.0), r.range(20.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let (dx, dy, rad) = (w * r.range(0.15, 0.3), h * r.range(0.3, 0.7), r.range(2.0, 4.0));
                let h1 = c.circle(o + v(dx, dy), rad);
                let h2 = c.circle(o + v(w - dx, dy), rad);
                c.pair("EQUAL", &h1, &h2);
                let fs: Vec<f64> = (0..6).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[1], h * fs[1]);
                c.radius(&h1, rad * fs[2], true);
                c.distance(&format!("{h1}.center"), &l[3], dx * fs[3]);
                c.distance(&format!("{h1}.center"), &l[0], dy * fs[4]);
                c.distance(&format!("{h2}.center"), &l[1], dx * fs[5]);
                c.distance(&format!("{h2}.center"), &l[0], dy);
            }
            // Hex nut: the polygon tool's hexagon and a hole Concentric with
            // its construction circle; both diameters.
            21 => {
                let rad = r.range(8.0, 20.0);
                let p: Vec<DVec2> = (0..6).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - PI / 6.0 + i as f64 * PI / 3.0) * rad).collect();
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..6 {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let hole_r = rad * r.range(0.3, 0.55);
                let hole = c.circle(o, hole_r);
                c.pair("CONCENTRIC", &hole, &circle);
                let (fr, fh) = (f(&mut r), f(&mut r));
                c.radius(&circle, rad * fr, true);
                c.radius(&hole, (hole_r * fh).min(rad * fr * 0.7), true);
            }
            // L-bracket with its inner corner filleted: H / V lines, the
            // arc Tangent to both inner sides; width, height, both
            // thicknesses and the radius.
            22 => {
                let (w, h, t1, t2, rad) = (r.range(30.0, 50.0), r.range(25.0, 40.0), r.range(5.0, 10.0), r.range(5.0, 10.0), r.range(2.0, 5.0));
                let l1 = c.line(o, o + v(w, 0.0));
                let l2 = c.line(o + v(w, 0.0), o + v(w, t1));
                let l3 = c.line(o + v(w, t1), o + v(t2 + rad, t1));
                let a4 = c.arc(o + v(t2 + rad, t1 + rad), rad, PI, 1.5 * PI);
                let l5 = c.line(o + v(t2, t1 + rad), o + v(t2, h));
                let l6 = c.line(o + v(t2, h), o + v(0.0, h));
                let l7 = c.line(o + v(0.0, h), o);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{a4}.end"));
                c.coincident(&format!("{a4}.start"), &format!("{l5}.start"));
                c.coincident(&format!("{l5}.end"), &format!("{l6}.start"));
                c.coincident(&format!("{l6}.end"), &format!("{l7}.start"));
                c.coincident(&format!("{l7}.end"), &format!("{l1}.start"));
                c.pair("TANGENT", &l3, &a4);
                c.pair("TANGENT", &a4, &l5);
                for (l, hz) in [(&l1, true), (&l2, false), (&l3, true), (&l5, false), (&l6, true), (&l7, false)] {
                    c.hv(hz, l);
                }
                let fs: Vec<f64> = (0..5).map(|_| f(&mut r)).collect();
                c.length(&l1, w * fs[0]);
                c.length(&l7, h * fs[1]);
                c.length(&l2, t1 * fs[2]);
                c.length(&l6, t2 * fs[3]);
                c.radius(&a4, (rad * fs[4]).min(t1 * fs[2]).min(t2 * fs[3]), false);
            }
            // Isosceles trapezoid: Horizontal base and top, the legs Equal;
            // the base's and top's lengths and the height.
            23 => {
                let (b, t, h) = (r.range(30.0, 50.0), r.range(12.0, 25.0), r.range(12.0, 25.0));
                let p = [o, o + v(b, 0.0), o + v((b + t) / 2.0, h), o + v((b - t) / 2.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                c.hv(true, &l[0]);
                c.hv(true, &l[2]);
                c.pair("EQUAL", &l[1], &l[3]);
                let fs: Vec<f64> = (0..3).map(|_| f(&mut r)).collect();
                c.length(&l[0], b * fs[0]);
                c.length(&l[2], (t * fs[1]).min(b * fs[0] * 0.8));
                c.distance(&format!("{}.start", l[2]), &l[0], h * fs[2]);
            }
            // Slot with a hole at each end: the slot's two arcs, a circle
            // Concentric with each, the circles Equal; centre distance, the
            // slot's radius and a hole's diameter.
            24 => {
                let (len, rad) = (r.range(20.0, 40.0), r.range(5.0, 9.0));
                let l1 = c.line(o + v(0.0, -rad), o + v(len, -rad));
                let a2 = c.arc(o + v(len, 0.0), rad, -FRAC_PI_2, FRAC_PI_2);
                let l3 = c.line(o + v(len, rad), o + v(0.0, rad));
                let a4 = c.arc(o, rad, FRAC_PI_2, 3.0 * FRAC_PI_2);
                c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
                c.coincident(&format!("{a2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
                c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
                for (a, b) in [(&l1, &a2), (&a2, &l3), (&l3, &a4), (&a4, &l1)] {
                    c.pair("TANGENT", a, b);
                }
                c.pair("EQUAL", &a2, &a4);
                c.hv(true, &l1);
                let hole = rad * r.range(0.3, 0.6);
                let h1 = c.circle(o, hole);
                let h2 = c.circle(o + v(len, 0.0), hole);
                c.pair("CONCENTRIC", &h1, &a4);
                c.pair("CONCENTRIC", &h2, &a2);
                c.pair("EQUAL", &h1, &h2);
                let (fl, fr, fh) = (f(&mut r), f(&mut r), f(&mut r));
                c.distance(&format!("{a4}.center"), &format!("{a2}.center"), len * fl);
                c.radius(&a2, rad * fr, false);
                c.radius(&h1, (2.0 * hole * fh).min(rad * fr * 1.4), true);
            }
            // Gusset: a right triangle, Horizontal base and Vertical leg, a
            // hole at distances from both; both legs' lengths and the hole's
            // diameter.
            25 => {
                let (b, h) = (r.range(25.0, 45.0), r.range(25.0, 45.0));
                let l1 = c.line(o, o + v(b, 0.0));
                let l2 = c.line(o + v(b, 0.0), o + v(0.0, h));
                let l3 = c.line(o + v(0.0, h), o);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{l1}.start"));
                c.hv(true, &l1);
                c.hv(false, &l3);
                let (dx, dy, rad) = (b * 0.25, h * 0.25, r.range(2.0, 4.0));
                let hole = c.circle(o + v(dx, dy), rad);
                let fs: Vec<f64> = (0..3).map(|_| f(&mut r)).collect();
                c.length(&l1, b * fs[0]);
                c.length(&l3, h * fs[1]);
                c.radius(&hole, rad * fs[2], true);
                c.distance(&format!("{hole}.center"), &l3, dx);
                c.distance(&format!("{hole}.center"), &l1, dy);
            }
            // Rectangle with both top corners rounded: H / V sides, two
            // Equal arcs Tangent to their sides; width, height and a radius.
            26 => {
                let (w, h, rad) = (r.range(25.0, 50.0), r.range(18.0, 35.0), r.range(3.0, 7.0));
                let l1 = c.line(o, o + v(w, 0.0));
                let l2 = c.line(o + v(w, 0.0), o + v(w, h - rad));
                let a3 = c.arc(o + v(w - rad, h - rad), rad, 0.0, FRAC_PI_2);
                let l4 = c.line(o + v(w - rad, h), o + v(rad, h));
                let a5 = c.arc(o + v(rad, h - rad), rad, FRAC_PI_2, PI);
                let l6 = c.line(o + v(0.0, h - rad), o);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
                c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
                c.coincident(&format!("{l4}.end"), &format!("{a5}.start"));
                c.coincident(&format!("{a5}.end"), &format!("{l6}.start"));
                c.coincident(&format!("{l6}.end"), &format!("{l1}.start"));
                for (a, b) in [(&l2, &a3), (&a3, &l4), (&l4, &a5), (&a5, &l6)] {
                    c.pair("TANGENT", a, b);
                }
                c.pair("EQUAL", &a3, &a5);
                for (l, hz) in [(&l1, true), (&l2, false), (&l4, true), (&l6, false)] {
                    c.hv(hz, l);
                }
                let fs: Vec<f64> = (0..3).map(|_| f(&mut r)).collect();
                c.length(&l1, w * fs[0]);
                c.length(&l6, h * fs[1] - (rad * fs[2]).min(h * fs[1] * 0.4));
                c.radius(&a3, (rad * fs[2]).min(h * fs[1] * 0.4), false);
            }
            // C channel: eight H / V lines; the outer width and height, the
            // web's and the flanges' thickness (the flanges' inner sides
            // Equal).
            27 => {
                let (w, h, tw, tf) = (r.range(20.0, 35.0), r.range(30.0, 50.0), r.range(3.0, 7.0), r.range(3.0, 7.0));
                let p = [o, o + v(w, 0.0), o + v(w, tf), o + v(tw, tf), o + v(tw, h - tf), o + v(w, h - tf), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
                for i in 0..8 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                c.pair("EQUAL", &l[1], &l[5]);
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[7], h * fs[1]);
                c.length(&l[1], (tf * fs[2]).min(h * fs[1] * 0.3));
                c.distance(&format!("{}.start", l[3]), &l[7], (tw * fs[3]).min(w * fs[0] * 0.6));
            }
            // Equilateral triangle: three Equal sides, the base Horizontal;
            // the base's length.
            28 => {
                let a = r.range(20.0, 40.0);
                let p = [o, o + v(a, 0.0), o + v(a / 2.0, a * 3f64.sqrt() / 2.0)];
                let l: Vec<String> = (0..3).map(|i| c.line(p[i], p[(i + 1) % 3])).collect();
                for i in 0..3 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 3]));
                }
                c.hv(true, &l[0]);
                c.pair("EQUAL", &l[0], &l[1]);
                c.pair("EQUAL", &l[1], &l[2]);
                let fa = f(&mut r);
                c.length(&l[0], a * fa);
            }
            // Lever: a big and a small arc joined by two lines Tangent to
            // both, the centres level; the centre distance and both radii.
            29 => {
                let (d, r1) = (r.range(30.0, 60.0), r.range(8.0, 15.0));
                let r2 = r1 * r.range(0.4, 0.8);
                let (c1, c2) = (o, o + v(d, 0.0));
                let nx = (r1 - r2) / d;
                let th = (1.0 - nx * nx).sqrt().atan2(nx);
                let n = DVec2::from_angle(th);
                let nb = v(n.x, -n.y);
                let a1 = c.arc(c1, r1, th, 2.0 * PI - th);
                let l2 = c.line(c1 + nb * r1, c2 + nb * r2);
                let a3 = c.arc(c2, r2, -th, th);
                let l4 = c.line(c2 + n * r2, c1 + n * r1);
                c.coincident(&format!("{a1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
                c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
                c.coincident(&format!("{l4}.end"), &format!("{a1}.start"));
                for (a, b) in [(&a1, &l2), (&l2, &a3), (&a3, &l4), (&l4, &a1)] {
                    c.pair("TANGENT", a, b);
                }
                let axis = c.line(c1, c2);
                c.construction(&axis);
                c.coincident(&format!("{axis}.start"), &format!("{a1}.center"));
                c.coincident(&format!("{axis}.end"), &format!("{a3}.center"));
                c.hv(true, &axis);
                let (fd, f1, f2) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&axis, d * fd);
                c.radius(&a1, r1 * f1, false);
                c.radius(&a3, (r2 * f2).min(r1 * f1 * 0.9), false);
            }
            // Z profile: eight H / V lines, the flanges Equal in width and in
            // thickness; a flange's width and thickness, the web's height and
            // its thickness (a Distance from the top flange's corner).
            30 => {
                let (a, h, t) = (r.range(10.0, 25.0), r.range(30.0, 50.0), r.range(3.0, 6.0));
                let p = [o + v(-a, 0.0), o + v(t, 0.0), o + v(t, h - t), o + v(t + a, h - t), o + v(t + a, h), o + v(0.0, h), o + v(0.0, t), o + v(-a, t)];
                let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
                for i in 0..8 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                c.pair("EQUAL", &l[0], &l[4]);
                c.pair("EQUAL", &l[3], &l[7]);
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                let tw = (t * fs[3]).min(a * fs[0] * 0.5);
                c.length(&l[0], a * fs[0] + tw);
                c.length(&l[1], h * fs[1] - t);
                c.length(&l[7], (t * fs[2]).min(h * fs[1] * 0.25));
                c.distance(&format!("{}.start", l[5]), &l[1], tw);
            }
            // Pentagon as the polygon tool draws it: five Equal sides, their
            // corners on a construction circle, the bottom side Horizontal;
            // the circle's diameter.
            31 => {
                let rad = r.range(8.0, 20.0);
                let p: Vec<DVec2> = (0..5).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - PI / 5.0 + i as f64 * 2.0 * PI / 5.0) * rad).collect();
                let l: Vec<String> = (0..5).map(|i| c.line(p[i], p[(i + 1) % 5])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..5 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 5]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..5 {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let fr = f(&mut r);
                c.radius(&circle, rad * fr, true);
            }
            // L-bracket with a hole in its foot: six H / V lines, four lengths,
            // the hole's diameter and its centre's distances to the foot's end
            // and to the bottom.
            32 => {
                let (w, h, t1, t2) = (r.range(30.0, 50.0), r.range(20.0, 40.0), r.range(8.0, 12.0), r.range(4.0, 10.0));
                let p = [o, o + v(w, 0.0), o + v(w, t1), o + v(t2, t1), o + v(t2, h), o + v(0.0, h)];
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                let (dx, rad) = ((w - t2) / 2.0, t1 * 0.25);
                let hole = c.circle(o + v(w - dx, t1 / 2.0), rad);
                let fs: Vec<f64> = (0..6).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[5], h * fs[1]);
                c.length(&l[1], t1 * fs[2]);
                c.length(&l[4], (h - t1) * fs[3]);
                c.radius(&hole, rad * fs[4], true);
                c.distance(&format!("{hole}.center"), &l[1], dx * fs[5]);
                c.distance(&format!("{hole}.center"), &l[0], t1 / 2.0);
            }
            // Rectangle with all four corners chamfered alike: H / V sides,
            // the chamfers Equal, the first at 45° to the bottom, the others
            // Parallel or Perpendicular to it; the bottom's and the left
            // side's lengths and a chamfer's.
            33 => {
                let (w, h, ch) = (r.range(25.0, 50.0), r.range(18.0, 35.0), r.range(2.0, 5.0));
                let p = [o + v(ch, 0.0), o + v(w - ch, 0.0), o + v(w, ch), o + v(w, h - ch), o + v(w - ch, h), o + v(ch, h), o + v(0.0, h - ch), o + v(0.0, ch)];
                let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
                for i in 0..8 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
                }
                c.hv(true, &l[0]);
                c.hv(false, &l[2]);
                c.hv(true, &l[4]);
                c.hv(false, &l[6]);
                c.angle(&l[0], &l[1], 45.0);
                c.pair("PERPENDICULAR", &l[1], &l[3]);
                c.pair("PARALLEL", &l[1], &l[5]);
                c.pair("PERPENDICULAR", &l[1], &l[7]);
                for k in [3, 5, 7] {
                    c.pair("EQUAL", &l[1], &l[k]);
                }
                let (fw, fh, fc) = (f(&mut r), f(&mut r), f(&mut r));
                c.length(&l[0], (w - 2.0 * ch) * fw);
                c.length(&l[6], (h - 2.0 * ch) * fh);
                c.length(&l[1], ch * std::f64::consts::SQRT_2 * fc);
            }
            // V with a circle in it: two lines from one point, the first
            // Horizontal, the angle between them, both lengths, a circle
            // Tangent to both and its radius.
            34 => {
                let (l1, l2, th, rad) = (r.range(30.0, 50.0), r.range(30.0, 50.0), r.range(40.0, 80.0), r.range(3.0, 7.0));
                let dir = DVec2::from_angle(th.to_radians());
                let a = c.line(o, o + v(l1, 0.0));
                let b = c.line(o, o + dir * l2);
                c.coincident(&format!("{a}.start"), &format!("{b}.start"));
                c.hv(true, &a);
                let half = (th / 2.0).to_radians();
                let circle = c.circle(o + DVec2::from_angle(half) * (rad / half.sin()), rad);
                c.pair("TANGENT", &a, &circle);
                c.pair("TANGENT", &b, &circle);
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.angle(&a, &b, (th * fs[0]).clamp(30.0, 100.0));
                c.length(&a, l1 * fs[1]);
                c.length(&b, l2 * fs[2]);
                c.radius(&circle, rad * fs[3], false);
            }
            // Right triangle with its right-angle corner filleted: a
            // Horizontal and a Vertical leg, the hypotenuse, the arc Tangent
            // to both legs; both legs' lengths and the radius.
            35 => {
                let (a, b, rad) = (r.range(25.0, 45.0), r.range(20.0, 40.0), r.range(3.0, 7.0));
                let l1 = c.line(o + v(rad, 0.0), o + v(a, 0.0));
                let l2 = c.line(o + v(a, 0.0), o + v(0.0, b));
                let l3 = c.line(o + v(0.0, b), o + v(0.0, rad));
                let a4 = c.arc(o + v(rad, rad), rad, PI, 1.5 * PI);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{l3}.start"));
                c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
                c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
                c.pair("TANGENT", &l3, &a4);
                c.pair("TANGENT", &a4, &l1);
                c.hv(true, &l1);
                c.hv(false, &l3);
                let fs: Vec<f64> = (0..3).map(|_| f(&mut r)).collect();
                c.length(&l1, (a - rad) * fs[0]);
                c.length(&l3, (b - rad) * fs[1]);
                c.radius(&a4, (rad * fs[2]).min((a - rad) * fs[0] * 0.5), false);
            }
            // Octagon as the polygon tool draws it: eight Equal sides, their
            // corners on a construction circle, the bottom side Horizontal;
            // the circle's diameter.
            36 => {
                let rad = r.range(8.0, 20.0);
                let p: Vec<DVec2> = (0..8).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - PI / 8.0 + i as f64 * PI / 4.0) * rad).collect();
                let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..8 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..8 {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let fr = f(&mut r);
                c.radius(&circle, rad * fr, true);
            }
            // Plate with a slot: a corner rectangle (live's tool constraints),
            // width and height; inside it a Horizontal slot, its centre
            // distance and radius, its left arc's centre dimensioned from the
            // left and bottom sides.
            37 => {
                let (w, h) = (r.range(40.0, 60.0), r.range(25.0, 40.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                c.pair("PERPENDICULAR", &l[2], &l[3]);
                c.pair("PARALLEL", &l[0], &l[2]);
                c.pair("PARALLEL", &l[3], &l[1]);
                c.hv(true, &l[2]);
                let (len, rad) = (w * r.range(0.3, 0.45), h * r.range(0.1, 0.18));
                let s0 = o + v(w * 0.25, h * 0.5);
                let m1 = c.line(s0 + v(0.0, -rad), s0 + v(len, -rad));
                let m2 = c.arc(s0 + v(len, 0.0), rad, -FRAC_PI_2, FRAC_PI_2);
                let m3 = c.line(s0 + v(len, rad), s0 + v(0.0, rad));
                let m4 = c.arc(s0, rad, FRAC_PI_2, 3.0 * FRAC_PI_2);
                c.coincident(&format!("{m1}.end"), &format!("{m2}.start"));
                c.coincident(&format!("{m2}.end"), &format!("{m3}.start"));
                c.coincident(&format!("{m3}.end"), &format!("{m4}.start"));
                c.coincident(&format!("{m4}.end"), &format!("{m1}.start"));
                for (a, b) in [(&m1, &m2), (&m2, &m3), (&m3, &m4), (&m4, &m1)] {
                    c.pair("TANGENT", a, b);
                }
                c.pair("EQUAL", &m2, &m4);
                c.hv(true, &m1);
                let fs: Vec<f64> = (0..6).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[1], h * fs[1]);
                c.distance(&format!("{m4}.center"), &format!("{m2}.center"), len * fs[2]);
                c.radius(&m2, rad * fs[3], false);
                c.distance(&format!("{m4}.center"), &l[3], w * 0.25 * fs[4]);
                c.distance(&format!("{m4}.center"), &l[0], h * 0.5 * fs[5]);
            }
            // Tombstone: a Horizontal bottom, two Vertical sides and a
            // half-circle arc over them, Tangent to both; the bottom's and a
            // side's lengths.
            38 => {
                let (w, h) = (r.range(20.0, 40.0), r.range(15.0, 35.0));
                let rad = w / 2.0;
                let l1 = c.line(o, o + v(w, 0.0));
                let l2 = c.line(o + v(w, 0.0), o + v(w, h));
                let a3 = c.arc(o + v(rad, h), rad, 0.0, PI);
                let l4 = c.line(o + v(0.0, h), o);
                c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
                c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
                c.coincident(&format!("{l4}.end"), &format!("{l1}.start"));
                c.pair("TANGENT", &l2, &a3);
                c.pair("TANGENT", &a3, &l4);
                c.hv(true, &l1);
                c.hv(false, &l2);
                c.hv(false, &l4);
                let (fw, fh) = (f(&mut r), f(&mut r));
                c.length(&l1, w * fw);
                c.length(&l4, h * fh);
            }
            // Link with holes: a lever (two arcs, two tangent lines, the
            // centres on a Horizontal construction line) with a hole
            // Concentric with each arc; the centre distance, the big radius
            // and both holes' diameters.
            39 => {
                let (d, r1) = (r.range(30.0, 60.0), r.range(8.0, 14.0));
                let r2 = r1 * r.range(0.5, 0.85);
                let (c1, c2) = (o, o + v(d, 0.0));
                let nx = (r1 - r2) / d;
                let th = (1.0 - nx * nx).sqrt().atan2(nx);
                let n = DVec2::from_angle(th);
                let nb = v(n.x, -n.y);
                let a1 = c.arc(c1, r1, th, 2.0 * PI - th);
                let l2 = c.line(c1 + nb * r1, c2 + nb * r2);
                let a3 = c.arc(c2, r2, -th, th);
                let l4 = c.line(c2 + n * r2, c1 + n * r1);
                c.coincident(&format!("{a1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
                c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
                c.coincident(&format!("{l4}.end"), &format!("{a1}.start"));
                for (a, b) in [(&a1, &l2), (&l2, &a3), (&a3, &l4), (&l4, &a1)] {
                    c.pair("TANGENT", a, b);
                }
                let axis = c.line(c1, c2);
                c.construction(&axis);
                c.coincident(&format!("{axis}.start"), &format!("{a1}.center"));
                c.coincident(&format!("{axis}.end"), &format!("{a3}.center"));
                c.hv(true, &axis);
                let h1 = c.circle(c1, r1 * 0.5);
                let h2 = c.circle(c2, r2 * 0.5);
                c.pair("CONCENTRIC", &a1, &h1);
                c.pair("CONCENTRIC", &a3, &h2);
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                c.length(&axis, d * fs[0]);
                c.radius(&a1, r1 * fs[1], false);
                c.radius(&h1, r1 * 0.5 * fs[2].min(fs[1]), true);
                c.radius(&h2, (r2 * 0.5 * fs[3]).min(r1 * fs[1] * 0.45), true);
            }
            // Plate with two holes in a row: a corner rectangle, width and
            // height; two Equal holes level with each other, the first's
            // diameter and distances to the left and bottom sides, their
            // spacing.
            40 => {
                let (w, h) = (r.range(40.0, 60.0), r.range(20.0, 35.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                c.pair("PERPENDICULAR", &l[2], &l[3]);
                c.pair("PARALLEL", &l[0], &l[2]);
                c.pair("PARALLEL", &l[3], &l[1]);
                c.hv(true, &l[2]);
                let (x0, y0, gap, rad) = (w * 0.25, h * 0.5, w * 0.5, h * 0.12);
                let k1 = c.circle(o + v(x0, y0), rad);
                let k2 = c.circle(o + v(x0 + gap, y0), rad);
                c.pair("EQUAL", &k1, &k2);
                let level = c.line(o + v(x0, y0), o + v(x0 + gap, y0));
                c.construction(&level);
                c.coincident(&format!("{level}.start"), &format!("{k1}.center"));
                c.coincident(&format!("{level}.end"), &format!("{k2}.center"));
                c.hv(true, &level);
                let fs: Vec<f64> = (0..6).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[1], h * fs[1]);
                c.radius(&k1, rad * fs[2], true);
                c.distance(&format!("{k1}.center"), &l[3], x0 * fs[3]);
                c.distance(&format!("{k1}.center"), &l[0], y0 * fs[4]);
                c.length(&level, gap * fs[5]);
            }
            // The polygon tool's triangle (41) or square (42): Equal sides,
            // their corners on a construction circle, the bottom side
            // Horizontal; the circle's diameter.
            k @ (41 | 42) => {
                let n = if k == 41 { 3 } else { 4 };
                let rad = r.range(8.0, 20.0);
                let step = 2.0 * PI / n as f64;
                let p: Vec<DVec2> = (0..n).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - step / 2.0 + i as f64 * step) * rad).collect();
                let l: Vec<String> = (0..n).map(|i| c.line(p[i], p[(i + 1) % n])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..n {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % n]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..n {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let fr = f(&mut r);
                c.radius(&circle, rad * fr, true);
            }
            // Rounded plate with a hole: an H / V rectangle with its four
            // corners filleted (Equal arcs), its width, height and radius;
            // a hole's diameter and distances from the left and bottom sides.
            43 => {
                let (w, h, rad) = (r.range(30.0, 50.0), r.range(20.0, 35.0), r.range(2.0, 5.0));
                let corners = [o + v(w, 0.0), o + v(w, h), o + v(0.0, h), o];
                let mut lines = Vec::new();
                let mut arcs = Vec::new();
                let pts = [(o + v(rad, 0.0), o + v(w - rad, 0.0)), (o + v(w, rad), o + v(w, h - rad)), (o + v(w - rad, h), o + v(rad, h)), (o + v(0.0, h - rad), o + v(0.0, rad))];
                for i in 0..4 {
                    lines.push(c.line(pts[i].0, pts[i].1));
                    let cc = corners[i] + match i { 0 => v(-rad, rad), 1 => v(-rad, -rad), 2 => v(rad, -rad), _ => v(rad, rad) };
                    let a0 = -FRAC_PI_2 + i as f64 * FRAC_PI_2;
                    arcs.push(c.arc(cc, rad, a0, a0 + FRAC_PI_2));
                }
                for i in 0..4 {
                    c.coincident(&format!("{}.end", lines[i]), &format!("{}.start", arcs[i]));
                    c.coincident(&format!("{}.end", arcs[i]), &format!("{}.start", lines[(i + 1) % 4]));
                    c.pair("TANGENT", &lines[i], &arcs[i]);
                    c.pair("TANGENT", &arcs[i], &lines[(i + 1) % 4]);
                    c.hv(i % 2 == 0, &lines[i]);
                }
                for i in 1..4 {
                    c.pair("EQUAL", &arcs[0], &arcs[i]);
                }
                let hole_r = h * 0.12;
                let hole = c.circle(o + v(w * 0.35, h * 0.5), hole_r);
                let fs: Vec<f64> = (0..6).map(|_| f(&mut r)).collect();
                c.radius(&arcs[0], rad * fs[0], false);
                c.length(&lines[0], (w - 2.0 * rad) * fs[1]);
                c.length(&lines[3], (h - 2.0 * rad) * fs[2]);
                c.radius(&hole, hole_r * fs[3], true);
                c.distance(&format!("{hole}.center"), &lines[3], w * 0.35 * fs[4]);
                c.distance(&format!("{hole}.center"), &lines[0], h * 0.5 * fs[5]);
            }
            // The polygon tool's hexagon with a concentric hole: Equal sides
            // on a construction circle, the bottom side Horizontal; the
            // circle's and the hole's diameters.
            44 => {
                let rad = r.range(10.0, 20.0);
                let step = PI / 3.0;
                let p: Vec<DVec2> = (0..6).map(|i| o + DVec2::from_angle(-FRAC_PI_2 - step / 2.0 + i as f64 * step) * rad).collect();
                let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
                let circle = c.circle(o, rad);
                c.construction(&circle);
                for i in 0..6 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
                    c.on_curve(&format!("{}.start", l[i]), &circle);
                }
                for i in 1..6 {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                c.hv(true, &l[0]);
                let hole_r = rad * 0.45;
                let hole = c.circle(o, hole_r);
                c.pair("CONCENTRIC", &hole, &circle);
                let (fr, fh) = (f(&mut r), f(&mut r));
                c.radius(&circle, rad * fr, true);
                c.radius(&hole, (hole_r * fh).min(rad * fr * 0.7), true);
            }
            // A gusset: a right triangle with Horizontal and Vertical legs,
            // the legs' lengths; a hole near the corner, its diameter and
            // distances from both legs.
            45 => {
                let (w, h) = (r.range(25.0, 45.0), r.range(25.0, 45.0));
                let a = c.line(o, o + v(w, 0.0));
                let b = c.line(o + v(w, 0.0), o + v(0.0, h));
                let d = c.line(o + v(0.0, h), o);
                c.coincident(&format!("{a}.end"), &format!("{b}.start"));
                c.coincident(&format!("{b}.end"), &format!("{d}.start"));
                c.coincident(&format!("{d}.end"), &format!("{a}.start"));
                c.hv(true, &a);
                c.hv(false, &d);
                let hole_r = w.min(h) * 0.08;
                let (hx, hy) = (w * 0.25, h * 0.25);
                let hole = c.circle(o + v(hx, hy), hole_r);
                let fs: Vec<f64> = (0..5).map(|_| f(&mut r)).collect();
                c.length(&a, w * fs[0]);
                c.length(&d, h * fs[1]);
                c.radius(&hole, hole_r * fs[2], true);
                c.distance(&format!("{hole}.center"), &d, hx * fs[3]);
                c.distance(&format!("{hole}.center"), &a, hy * fs[4]);
            }
            // A plus-shaped plate: 12 lines, Horizontal / Vertical, the four
            // arm widths Equal and the four arm ends Equal; its overall
            // width and an arm's width.
            46 => {
                let (span, arm) = (r.range(30.0, 50.0), r.range(8.0, 14.0));
                let (a0, a1) = ((span - arm) / 2.0, (span + arm) / 2.0);
                let p = [
                    v(a0, 0.0), v(a1, 0.0), v(a1, a0), v(span, a0), v(span, a1), v(a1, a1),
                    v(a1, span), v(a0, span), v(a0, a1), v(0.0, a1), v(0.0, a0), v(a0, a0),
                ];
                let l: Vec<String> = (0..12).map(|i| c.line(o + p[i], o + p[(i + 1) % 12])).collect();
                for i in 0..12 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 12]));
                    c.hv(i % 2 == 0, &l[i]);
                }
                // The arm ends (0, 3, 6, 9) Equal; the arms' sides Equal.
                for i in [3, 6, 9] {
                    c.pair("EQUAL", &l[0], &l[i]);
                }
                for i in [2, 4, 5, 7, 8, 10, 11] {
                    c.pair("EQUAL", &l[1], &l[i]);
                }
                let (fs, fa) = (f(&mut r), f(&mut r));
                let arm2 = (arm * fa).min(span * fs * 0.6);
                c.length(&l[0], arm2);
                c.distance(&l[9], &l[3], span * fs);
            }
            // A plate with two slots: a corner rectangle (live's tool
            // constraints), width and height; two Horizontal slots one above
            // the other, their arcs all Equal and their straight sides Equal;
            // the lower slot's centre distance and radius, its left centre
            // from the left and bottom sides, the upper's left centre from
            // the lower's.
            47 => {
                let (w, h) = (r.range(45.0, 65.0), r.range(35.0, 50.0));
                let p = [o, o + v(w, 0.0), o + v(w, h), o + v(0.0, h)];
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                c.pair("PERPENDICULAR", &l[2], &l[3]);
                c.pair("PARALLEL", &l[0], &l[2]);
                c.pair("PARALLEL", &l[3], &l[1]);
                c.hv(true, &l[2]);
                let (len, rad) = (w * r.range(0.3, 0.45), h * r.range(0.07, 0.11));
                let mut slots: Vec<[String; 4]> = Vec::new();
                for s0 in [o + v(w * 0.25, h * 0.3), o + v(w * 0.25, h * 0.7)] {
                    let m1 = c.line(s0 + v(0.0, -rad), s0 + v(len, -rad));
                    let m2 = c.arc(s0 + v(len, 0.0), rad, -FRAC_PI_2, FRAC_PI_2);
                    let m3 = c.line(s0 + v(len, rad), s0 + v(0.0, rad));
                    let m4 = c.arc(s0, rad, FRAC_PI_2, 3.0 * FRAC_PI_2);
                    c.coincident(&format!("{m1}.end"), &format!("{m2}.start"));
                    c.coincident(&format!("{m2}.end"), &format!("{m3}.start"));
                    c.coincident(&format!("{m3}.end"), &format!("{m4}.start"));
                    c.coincident(&format!("{m4}.end"), &format!("{m1}.start"));
                    for (a, b) in [(&m1, &m2), (&m2, &m3), (&m3, &m4), (&m4, &m1)] {
                        c.pair("TANGENT", a, b);
                    }
                    c.pair("EQUAL", &m2, &m4);
                    c.hv(true, &m1);
                    slots.push([m1, m2, m3, m4]);
                }
                c.pair("EQUAL", &slots[0][1], &slots[1][1]);
                c.pair("EQUAL", &slots[0][0], &slots[1][0]);
                let fs: Vec<f64> = (0..7).map(|_| f(&mut r)).collect();
                c.length(&l[0], w * fs[0]);
                c.length(&l[1], h * fs[1]);
                c.distance(&format!("{}.center", slots[0][3]), &format!("{}.center", slots[0][1]), len * fs[2]);
                c.radius(&slots[0][1], rad * fs[3], false);
                c.distance(&format!("{}.center", slots[0][3]), &l[3], w * 0.25 * fs[4]);
                c.distance(&format!("{}.center", slots[0][3]), &l[0], h * 0.3 * fs[5]);
                c.distance(&format!("{}.center", slots[1][3]), &format!("{}.center", slots[0][3]), h * 0.4 * fs[6]);
            }
            // A bolt-circle flange: an outer circle, a concentric bore and a
            // construction bolt circle; four Equal holes centred on it, on a
            // Horizontal and a Vertical construction line through the
            // centre; the four diameters.
            48 => {
                let (ro, rb) = (r.range(20.0, 35.0), r.range(5.0, 9.0));
                let rp = (ro + rb) / 2.0;
                let rh = (ro - rb) * 0.15;
                let outer = c.circle(o, ro);
                let bore = c.circle(o, rb);
                let pitch = c.circle(o, rp);
                c.construction(&pitch);
                c.pair("CONCENTRIC", &bore, &outer);
                c.pair("CONCENTRIC", &pitch, &outer);
                let hx = c.line(o + v(-rp, 0.0), o + v(rp, 0.0));
                let vy = c.line(o + v(0.0, -rp), o + v(0.0, rp));
                c.construction(&hx);
                c.construction(&vy);
                c.hv(true, &hx);
                c.hv(false, &vy);
                c.midpoint(&format!("{outer}.center"), &hx);
                c.midpoint(&format!("{outer}.center"), &vy);
                let at = [v(rp, 0.0), v(0.0, rp), v(-rp, 0.0), v(0.0, -rp)];
                let ends = [format!("{hx}.end"), format!("{vy}.end"), format!("{hx}.start"), format!("{vy}.start")];
                let holes: Vec<String> = at.iter().map(|d| c.circle(o + *d, rh)).collect();
                for (k, hole) in holes.iter().enumerate() {
                    c.coincident(&format!("{hole}.center"), &ends[k]);
                    c.on_curve(&format!("{hole}.center"), &pitch);
                }
                for k in 1..4 {
                    c.pair("EQUAL", &holes[0], &holes[k]);
                }
                let fs: Vec<f64> = (0..4).map(|_| f(&mut r)).collect();
                let (ro2, rb2) = (ro * fs[0], (rb * fs[1]).min(ro * fs[0] * 0.4));
                let rp2 = ((rp * fs[2]).max(rb2 * 1.6)).min(ro2 * 0.8);
                c.radius(&outer, ro2, true);
                c.radius(&bore, rb2, true);
                c.radius(&pitch, rp2, true);
                c.radius(&holes[0], (rh * fs[3]).min((ro2 - rp2).min(rp2 - rb2) * 0.6), true);
            }
            // A keyed shaft: an arc of the shaft's circle closed by a
            // keyway's two Vertical sides and Horizontal bottom, the sides
            // symmetric about a Vertical construction line through the
            // centre; the shaft's radius, the key width and the depth from
            // the keyway's bottom to the centre.
            49 => {
                let rad = r.range(10.0, 20.0);
                let (kw, depth) = (rad * r.range(0.3, 0.5), rad * r.range(0.55, 0.75));
                let top_y = (rad * rad - kw * kw / 4.0).sqrt();
                let a0 = top_y.atan2(kw / 2.0);
                let arc = c.arc(o, rad, a0, PI - a0);
                let s1 = c.line(o + v(-kw / 2.0, top_y), o + v(-kw / 2.0, depth));
                let bot = c.line(o + v(-kw / 2.0, depth), o + v(kw / 2.0, depth));
                let s2 = c.line(o + v(kw / 2.0, depth), o + v(kw / 2.0, top_y));
                c.coincident(&format!("{arc}.end"), &format!("{s1}.start"));
                c.coincident(&format!("{s1}.end"), &format!("{bot}.start"));
                c.coincident(&format!("{bot}.end"), &format!("{s2}.start"));
                c.coincident(&format!("{s2}.end"), &format!("{arc}.start"));
                c.hv(false, &s1);
                c.hv(false, &s2);
                c.hv(true, &bot);
                let axis = c.line(o, o + v(0.0, rad));
                c.construction(&axis);
                c.hv(false, &axis);
                c.coincident(&format!("{axis}.start"), &format!("{arc}.center"));
                c.symmetric(&format!("{s1}.end"), &format!("{s2}.start"), &axis);
                let fs: Vec<f64> = (0..3).map(|_| f(&mut r)).collect();
                let rad2 = rad * fs[0];
                c.radius(&arc, rad2, true);
                c.length(&bot, (kw * fs[1]).min(rad2 * 0.8));
                c.distance(&format!("{arc}.center"), &bot, (depth * fs[2]).min(rad2 * 0.85).max(rad2 * 0.3));
            }
            // D shape: a Horizontal chord and an arc over it, the chord's
            // length and the arc's radius.
            _ => {
                let len = r.range(15.0, 30.0);
                let rad = len * r.range(0.55, 0.9);
                let hgt = (rad * rad - len * len / 4.0).sqrt();
                let l1 = c.line(o + v(-len / 2.0, 0.0), o + v(len / 2.0, 0.0));
                let start = (-hgt).atan2(len / 2.0);
                let a2 = c.arc(o + v(0.0, hgt), rad, start, PI - start);
                c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
                c.coincident(&format!("{a2}.end"), &format!("{l1}.start"));
                c.hv(true, &l1);
                let (fl, fr) = (f(&mut r), f(&mut r));
                c.length(&l1, len * fl);
                // (Never under half the new chord.)
                c.radius(&a2, (rad * fr).max(len * fl * 0.55), false);
            }
        }
    }
    c
}

/// A random plausible sketch; `rich` adds splines, conics and angles (batch 2 on).
fn generate(seed: u64, rich: bool) -> Case {
    if seed >= 301 {
        return everyday(seed);
    }
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
    for _ in 0..4 {
        r.next();
    }
    let mut c = Case::new();
    c.v2 = seed >= 201;
    let shapes = 1 + r.below(3);
    for k in 0..shapes {
        let o = DVec2::new(k as f64 * 60.0 + r.range(-5.0, 5.0), r.range(-5.0, 5.0));
        match r.below(if rich { 7 } else { 5 }) {
            // Rectangle: 4 lines, corners coincident, some sides horizontal / vertical.
            0 => {
                let (w, h) = (r.range(10.0, 40.0), r.range(8.0, 30.0));
                let tilt = if r.chance(0.3) { r.range(-0.08, 0.08) } else { 0.0 };
                let p: Vec<DVec2> = [DVec2::ZERO, DVec2::new(w, 0.0), DVec2::new(w, h), DVec2::new(0.0, h)].iter().map(|v| o + DVec2::from_angle(tilt).rotate(*v)).collect();
                let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
                for i in 0..4 {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
                }
                for (i, line) in l.iter().enumerate() {
                    if r.chance(0.7) {
                        c.hv(i % 2 == 0, line);
                    }
                }
            }
            // Polygon of 3–5 sides.
            1 => {
                let n = 3 + r.below(3);
                let rad = r.range(10.0, 25.0);
                let p: Vec<DVec2> = (0..n).map(|i| o + DVec2::from_angle(std::f64::consts::TAU * i as f64 / n as f64 + r.range(-0.2, 0.2)) * rad * r.range(0.8, 1.2)).collect();
                let l: Vec<String> = (0..n).map(|i| c.line(p[i], p[(i + 1) % n])).collect();
                for i in 0..n {
                    c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % n]));
                }
            }
            // Line, tangent arc, line.
            2 => {
                let rad = r.range(5.0, 15.0);
                let l1 = c.line(o + DVec2::new(-20.0, 0.0), o);
                let a = c.arc(o + DVec2::new(0.0, rad), rad, -std::f64::consts::FRAC_PI_2, 0.0);
                let l2 = c.line(o + DVec2::new(rad, rad), o + DVec2::new(rad, rad + 20.0));
                c.coincident(&format!("{l1}.end"), &format!("{a}.start"));
                c.coincident(&format!("{a}.end"), &format!("{l2}.start"));
                c.pair("TANGENT", &l1, &a);
                c.pair("TANGENT", &a, &l2);
            }
            // Slot: two lines and two arcs, tangent.
            3 => {
                let (len, rad) = (r.range(15.0, 35.0), r.range(4.0, 10.0));
                let l1 = c.line(o + DVec2::new(0.0, -rad), o + DVec2::new(len, -rad));
                let a1 = c.arc(o + DVec2::new(len, 0.0), rad, -std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                let l2 = c.line(o + DVec2::new(len, rad), o + DVec2::new(0.0, rad));
                let a2 = c.arc(o, rad, std::f64::consts::FRAC_PI_2, 3.0 * std::f64::consts::FRAC_PI_2);
                c.coincident(&format!("{l1}.end"), &format!("{a1}.start"));
                c.coincident(&format!("{a1}.end"), &format!("{l2}.start"));
                c.coincident(&format!("{l2}.end"), &format!("{a2}.start"));
                c.coincident(&format!("{a2}.end"), &format!("{l1}.start"));
                for (x, y) in [(&l1, &a1), (&a1, &l2), (&l2, &a2), (&a2, &l1)] {
                    c.pair("TANGENT", x, y);
                }
            }
            // Fit spline over a horizontal line closing it.
            5 => {
                let (w, h) = (r.range(15.0, 35.0), r.range(5.0, 15.0));
                let n = 3 + r.below(2);
                let pts: Vec<DVec2> = (0..n).map(|i| {
                    let t = i as f64 / (n - 1) as f64;
                    o + DVec2::new(w * t, if i == 0 || i == n - 1 { 0.0 } else { h * r.range(0.6, 1.2) })
                }).collect();
                let p = c.spline(&pts);
                let l = c.line(o + DVec2::new(w, 0.0), o);
                c.coincident(&format!("{p}.end"), &format!("{l}.start"));
                c.coincident(&format!("{l}.end"), &format!("{p}.start"));
                if r.chance(0.7) {
                    c.hv(true, &l);
                }
            }
            // Conic closed by a line.
            6 => {
                let (w, h) = (r.range(15.0, 35.0), r.range(5.0, 15.0));
                let q = c.conic(o, o + DVec2::new(w * r.range(0.3, 0.7), h), o + DVec2::new(w, 0.0), (r.range(0.3, 0.7) * 100.0).round() / 100.0);
                let l = c.line(o + DVec2::new(w, 0.0), o);
                c.coincident(&format!("{q}.end"), &format!("{l}.start"));
                c.coincident(&format!("{l}.end"), &format!("{q}.start"));
                if r.chance(0.7) {
                    c.hv(true, &l);
                }
            }
            // Circle, sometimes with a concentric one.
            _ => {
                let rad = r.range(5.0, 15.0);
                let c1 = c.circle(o, rad);
                if r.chance(0.5) {
                    let c2 = c.circle(o + DVec2::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0)), rad * r.range(0.3, 0.7));
                    c.pair("CONCENTRIC", &c1, &c2);
                }
            }
        }
    }
    let lines: Vec<String> = c.curves.iter().filter(|x| x.2 == Kind::Line).map(|x| x.0.clone()).collect();
    let round: Vec<String> = c.curves.iter().filter(|x| matches!(x.2, Kind::Arc | Kind::Circle)).map(|x| x.0.clone()).collect();
    let pts: Vec<String> = c.points.iter().map(|x| x.0.clone()).collect();
    // Relations the drawing nearly has already (a designer's next click):
    // Parallel / Perpendicular for lines within 15° of it, Equal for lengths
    // or radii within 30 %, a point onto a line it is within 3 mm of.
    let dir_of = |c: &Case, l: &str| (c.pos(&format!("{l}.end")) - c.pos(&format!("{l}.start"))).normalize();
    let len_of = |c: &Case, l: &str| (c.pos(&format!("{l}.end")) - c.pos(&format!("{l}.start"))).length();
    let rad_of = |c: &Case, k: &str| match c.sk.entity(c.curve(k)).map(|e| e.geometry.clone()) {
        Some(Geometry::Circle { radius, .. }) => radius,
        Some(Geometry::Arc { center, start, .. }) => (c.sk.point(start).unwrap() - c.sk.point(center).unwrap()).length(),
        _ => unreachable!(),
    };
    for _ in 0..12 {
        if c.cons.len() >= 60 {
            break;
        }
        match r.below(4) {
            0 | 1 if lines.len() >= 2 => {
                let (a, b) = (lines[r.below(lines.len())].clone(), lines[r.below(lines.len())].clone());
                if a == b {
                    continue;
                }
                let cos = dir_of(&c, &a).dot(dir_of(&c, &b)).abs();
                let ratio = len_of(&c, &a) / len_of(&c, &b);
                if rich && cos < 0.9 && cos > 0.1 && r.chance(0.5) {
                    // The drawn angle from a to b (counter-clockwise, a and b
                    // swapped when it is negative), give or take 10 %.
                    let (u, v) = (dir_of(&c, &a), dir_of(&c, &b));
                    let th = u.perp_dot(v).atan2(u.dot(v));
                    let (a, b, th) = if th < 0.0 { (b, a, -th) } else { (a, b, th) };
                    c.angle(&a, &b, (th.to_degrees() * r.range(0.9, 1.1) * 1000.0).round() / 1000.0);
                } else if cos > 15f64.to_radians().cos() && r.chance(0.5) {
                    c.pair("PARALLEL", &a, &b);
                } else if cos < 15f64.to_radians().sin() && r.chance(0.5) {
                    c.pair("PERPENDICULAR", &a, &b);
                } else if (0.77..1.3).contains(&ratio) {
                    c.pair("EQUAL", &a, &b);
                }
            }
            2 if round.len() >= 2 => {
                let (a, b) = (round[r.below(round.len())].clone(), round[r.below(round.len())].clone());
                if a != b && (0.77..1.3).contains(&(rad_of(&c, &a) / rad_of(&c, &b))) {
                    c.pair("EQUAL", &a, &b);
                }
            }
            _ if !lines.is_empty() && pts.len() > 2 => {
                let (p, l) = (pts[r.below(pts.len())].clone(), lines[r.below(lines.len())].clone());
                let (a, b, x) = (c.pos(&format!("{l}.start")), c.pos(&format!("{l}.end")), c.pos(&p));
                let off = (x - a).perp_dot((b - a).normalize()).abs() / MM;
                if !p.starts_with(&format!("{l}.")) && off < 3.0 {
                    c.on_curve(&p, &l);
                }
            }
            _ => {}
        }
    }
    // Dimensions near the drawn values (one in five a second, conflicting one).
    for _ in 0..1 + r.below(5) {
        let f = r.range(0.8, 1.25);
        match r.below(3) {
            0 if !lines.is_empty() => {
                let l = lines[r.below(lines.len())].clone();
                let v = (c.pos(&format!("{l}.end")) - c.pos(&format!("{l}.start"))).length() / MM;
                c.length(&l, (v * f * 1000.0).round() / 1000.0);
            }
            1 if !round.is_empty() => {
                let k = round[r.below(round.len())].clone();
                let rad = match c.sk.entity(c.curve(&k)).map(|e| e.geometry.clone()) {
                    Some(Geometry::Circle { radius, .. }) => radius / MM,
                    Some(Geometry::Arc { center, start, .. }) => (c.sk.point(start).unwrap() - c.sk.point(center).unwrap()).length() / MM,
                    _ => unreachable!(),
                };
                let d = r.chance(0.5);
                c.radius(&k, (rad * f * 1000.0).round() / 1000.0, d);
            }
            _ if pts.len() >= 2 => {
                let (a, b) = (pts[r.below(pts.len())].clone(), pts[r.below(pts.len())].clone());
                let d = (c.pos(&a) - c.pos(&b)).length() / MM;
                if d > 1.0 {
                    c.distance(&a, &b, (d * f * 1000.0).round() / 1000.0);
                }
            }
            _ => {}
        }
    }
    // v2: a relation or random dimension that over-defines is taken back
    // (the batch measures least change; the deliberate one below stays).
    if c.v2 {
        c.drop_overdefining();
    }
    // One case in four over-defines on purpose: a second dimension on a
    // dimensioned line or curve, at a different value (or the same: redundant).
    if r.chance(0.25) {
        let dimensioned: Vec<Value> = c.spec.iter().filter(|x| matches!(x["type"].as_str(), Some("LENGTH" | "RADIUS" | "DIAMETER"))).cloned().collect();
        if !dimensioned.is_empty() {
            let d = &dimensioned[r.below(dimensioned.len())];
            let (k, mm) = (d["first"].as_str().unwrap().to_string(), d["mm"].as_f64().unwrap());
            let v = if r.chance(0.5) { mm } else { (mm * r.range(0.85, 1.15) * 1000.0).round() / 1000.0 };
            match d["type"].as_str() {
                Some("LENGTH") => c.length(&k, v),
                Some("RADIUS") => c.radius(&k, v, false),
                _ => c.radius(&k, v / 2.0, true),
            }
        }
    }
    c
}

/// Ours: the solve's status, each constraint's state, DOF, each curve's
/// state (Onshape's black / blue / red), the solved points and radii (mm).
fn ours(c: &mut Case) -> Value {
    // As a regeneration solves a sketch (live posts it whole).
    let rep = c.sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
    let name_of = |id: ConstraintId| c.cons.iter().find(|(_, o)| *o == Some(id)).map(|(n, _)| n.clone());
    let conflicting: Vec<String> = rep.conflicting().iter().filter_map(|id| name_of(*id)).collect();
    let redundant: Vec<String> = rep.redundant.iter().filter_map(|id| name_of(*id)).collect();
    let refused: Vec<String> = c.cons.iter().filter(|(_, o)| o.is_none()).map(|(n, _)| n.clone()).collect();
    let state = |s: Option<&ConstraintState>| match s {
        Some(ConstraintState::FullyConstrained) => "fully",
        Some(ConstraintState::UnderConstrained) => "under",
        Some(ConstraintState::OverConstrained) => "over",
        None => "?",
    };
    let curves: BTreeMap<String, &str> = c.curves.iter().map(|(n, id, _)| (n.clone(), state(rep.entity_states.get(id)))).collect();
    let mut points = json!(ours_points(c));
    // A fit spline's interpolation points by live's name (REST /sketches), its ends included.
    for (n, e, _) in &c.curves {
        if let Some(Geometry::FitSpline { points: fit, .. }) = c.sk.entity(*e).map(|x| x.geometry.clone()) {
            let at = |id: EntityId| c.sk.point(id).map(|p| p / MM).map(|p| json!([(p.x * 1e6).round() / 1e6, (p.y * 1e6).round() / 1e6]));
            points[format!("{n}.interpolationPoints")] = json!(fit.iter().filter_map(|p| at(*p)).collect::<Vec<_>>());
        }
    }
    let radii: BTreeMap<String, f64> = c.curves.iter().filter_map(|(n, id, k)| match (k, c.sk.entity(*id).map(|e| e.geometry.clone())) {
        (Kind::Circle, Some(Geometry::Circle { radius, .. })) => Some((n.clone(), (radius / MM * 1e6).round() / 1e6)),
        _ => None,
    }).collect();
    let status = match &rep.status {
        SolveStatus::Solved => "solved".to_string(),
        SolveStatus::Overconstrained { .. } => "overconstrained".to_string(),
        SolveStatus::Failed { reason } => format!("failed: {reason}"),
    };
    json!({"status": status, "conflicting": conflicting, "redundant": redundant, "refused": refused, "dof": rep.dof, "curves": curves, "points": points, "radii": radii})
}

/// The named points' positions (mm, 6 decimals).
fn ours_points(c: &Case) -> BTreeMap<String, [f64; 2]> {
    let at = |id: EntityId| {
        let p = c.sk.point(id).unwrap() / MM;
        [(p.x * 1e6).round() / 1e6, (p.y * 1e6).round() / 1e6]
    };
    let mut out: BTreeMap<String, [f64; 2]> = c.points.iter().map(|(n, id)| (n.clone(), at(*id))).collect();
    // A conic's start, control and end by live's names (REST /sketches), not among the generator's points.
    for (n, e, _) in &c.curves {
        if let Some(Geometry::Conic { start, control, end, .. }) = c.sk.entity(*e).map(|x| x.geometry.clone()) {
            for (k, p) in [start, control, end].into_iter().enumerate() {
                out.insert(format!("{n}.{k}.internal"), at(p));
            }
        }
    }
    out
}

fn batch(n: usize, first_seed: u64, rich: bool) -> Value {
    let cases: Vec<Value> = (0..n as u64).map(|k| {
        let seed = first_seed + k;
        let mut c = generate(seed, rich);
        let ours = ours(&mut c);
        // A drag on solved cases: the first line's start (or a curve's
        // center) moved 5 mm in X and 3 mm in Y, as one pointer drag.
        let drag = (ours["status"] == "solved").then(|| {
            let name = c.points.iter().map(|p| p.0.clone()).find(|n| n.ends_with(".start")).unwrap_or_else(|| c.points[0].0.clone());
            let to = c.pos(&name) / MM + DVec2::new(5.0, 3.0);
            let mut d = Case { sk: c.sk.clone(), points: c.points.clone(), curves: c.curves.clone(), cons: c.cons.clone(), spec: Vec::new(), os_entities: Vec::new(), os_constraints: Vec::new(), v2: c.v2 };
            d.sk.drag(&[(DragHandle::Point(d.point(&name)), to * MM)]);
            let after = ours_points(&d);
            json!({"point": name, "to": [to.x, to.y], "ours": after})
        });
        json!({"case": format!("s{seed}"), "seed": seed, "constraints": c.spec, "onshape": {"entities": c.os_entities, "constraints": c.os_constraints}, "ours": ours, "drag": drag})
    }).collect();
    json!({"units": "mm (Onshape JSON: metres, radians)", "plane": "Top", "cases": cases})
}

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live_fuzz").join(name)
}

/// Writes batch 1 (seeds 1–20) when LIVE_FUZZ_WRITE is set; otherwise checks
/// the stored batch still has ours' answers (the generator is deterministic).
#[test]
#[ignore = "T2: live fuzz batch"]
fn write_batch() {
    // (LIVE_FUZZ_WRITE=<n>: batch n only.)
    let only = std::env::var("LIVE_FUZZ_WRITE").ok().and_then(|v| v.parse::<usize>().ok());
    for (n, first, rich) in BATCHES {
        if only.is_none_or(|o| o == n) {
            check_batch(n, first, rich);
        }
    }
}

/// The batches: (number, first seed, rich).
const BATCHES: [(usize, u64, bool); 22] = [(1, 1, false), (2, 101, true), (3, 201, true), (4, 301, true), (5, 341, true), (6, 381, true), (7, 421, true), (8, 461, true), (9, 501, true), (10, 541, true), (11, 581, true), (12, 621, true), (13, 661, true), (14, 701, true), (15, 741, true), (16, 781, true), (17, 821, true), (18, 861, true), (19, 901, true), (20, 941, true), (21, 981, true), (22, 1021, true)];

/// Batch 8's s464 / s475 stay as live answered: a component the pass can't
/// close (a hexagon) takes the least change on its own, the rounded
/// rectangle / L-shaped outline beside it stays as the pass placed it
/// (before, the whole sketch fell back: 12 / 77 mm off). T1: the fixtures'
/// answers, no live.
#[test]
fn a_component_the_pass_cant_close_leaves_the_others_placed() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-8.live.json")).unwrap()).unwrap();
    for seed in [464, 475] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 10's s548 stays as live answered: a rectangle with one rounded
/// corner, its width and radius changed: the left, bottom and top lines keep
/// their places, the right side (placed before the arc) shortens as the arc
/// grows into the corner (the side slides; 53 mm off before). T1.
#[test]
fn a_rounded_corners_new_radius_shortens_the_side_placed_before_it() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-10.live.json")).unwrap()).unwrap();
    let ours = batch(1, 548, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s548"]);
    assert!(d.is_empty(), "s548: {}", d.join("; "));
    // s547: only the radius changes: both straight sides stay, the arc grows
    // into the corner (its ends slide along them).
    let ours = batch(1, 547, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s547"]);
    assert!(d.is_empty(), "s547: {}", d.join("; "));
    // s556: height and width change: the bottom-left corner stays, the new
    // height goes up from the bottom before the right side is carried out.
    let ours = batch(1, 556, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s556"]);
    assert!(d.is_empty(), "s556: {}", d.join("; "));
}

/// Batch 12's s622 / s645 stay as live answered: a T profile's right flange
/// gets thinner: the top comes down, the left flange's side (undimensioned)
/// shortens and its underside keeps its level (it was carried down whole,
/// the stem's left side taking the change: 3 mm off before). T1.
#[test]
fn a_thinner_flange_keeps_the_other_undersides_level() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-12.live.json")).unwrap()).unwrap();
    for seed in [622, 645] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 12's s633 stays as live answered: a stepped shaft's first length
/// and end radius change: the step and the shoulder (both undimensioned)
/// follow their resized neighbours together, meeting where those put them
/// (the step kept its length and the whole profile fell back: 12 mm off). T1.
#[test]
fn a_stepped_shafts_step_and_shoulder_follow_together() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-12.live.json")).unwrap()).unwrap();
    let ours = batch(1, 633, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s633"]);
    assert!(d.is_empty(), "s633: {}", d.join("; "));
}

/// Batch 13's s662 / s680 stay as live answered: an L-bracket with a filleted
/// inner corner, its width and height changed, keeps its lower-left corner
/// (the short right side was kept and the bracket shifted: 45 mm off). T1.
#[test]
fn a_filleted_l_bracket_keeps_its_lower_left_corner() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-13.live.json")).unwrap()).unwrap();
    for seed in [662, 680] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 14's s710 / s711 stay as live answered: a U bend's arc between two
/// alike legs at one level grows about its centre, both legs moving out (the
/// left leg stayed); an isosceles trapezoid's new height, dimensioned from
/// its top's corner to its base, keeps the top (the base stayed: 8 mm). T1.
#[test]
fn a_u_bend_grows_about_its_arc_and_a_trapezoid_keeps_its_top() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-14.live.json")).unwrap()).unwrap();
    for seed in [710, 711] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// A point-to-line Distance inside one loop keeps the member with a Length of
/// its own (fuzz s747: a C channel's new web keeps the outer side; probes 14
/// q5 / q6 either way the Distance runs, q8 a rectangle's height keeps its
/// dimensioned bottom). T1.
#[test]
fn a_distance_in_a_loop_keeps_the_dimensioned_side() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-15.live.json")).unwrap()).unwrap();
    let ours = batch(1, 747, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s747"]);
    assert!(d.is_empty(), "s747: {}", d.join("; "));
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-14.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes14().into_iter().filter(|(n, _)| ["q5", "q6", "q8"].iter().any(|q| n.starts_with(&format!("{q} ")))).collect());
    assert_eq!(b["cases"].as_array().unwrap().len(), 3);
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
}

/// s811 (batch 16) stays as live answered: a lever's centre distance (a
/// construction line) and its big radius shrink: the line keeps its start, the
/// small arc's centre comes in with it, then the arcs, then the tangent lines.
/// T1.
#[test]
fn a_lever_hangs_on_its_centre_line() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-16.live.json")).unwrap()).unwrap();
    let ours = batch(1, 811, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s811"]);
    assert!(d.is_empty(), "s811: {}", d.join("; "));
}

/// A V with a circle Tangent to both legs, its angle changed: the slanted leg
/// turns about the old corner, the circle keeps its contact on it, the
/// Horizontal leg moves to stay tangent; a new radius keeps that contact too
/// (live probes 17 w1 / w2; fuzz s845, s877, s904). T1.
#[test]
fn a_v_turns_about_its_circle() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-17.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes17().into_iter().filter(|(n, _)| n.starts_with("w1 ") || n.starts_with("w2 ")).collect());
    assert_eq!(b["cases"].as_array().unwrap().len(), 2);
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
    for (file, seed) in [("sketch-17.live.json", 845), ("sketch-18.live.json", 877), ("sketch-19.live.json", 904)] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(file)).unwrap()).unwrap();
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// A rounded-corner rectangle made wider, taller or both keeps its lower-left
/// corner (live probes 19; fuzz s830 / s893). T1.
#[test]
fn a_rounded_rectangle_keeps_its_lower_left_corner() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-19.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes19());
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
    for (file, seed) in [("sketch-17.live.json", 830), ("sketch-18.live.json", 893)] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(file)).unwrap()).unwrap();
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Live probes 4 (fuzz s115): a rectangle tied to a separate, dimensioned
/// line keeps its lower left corner as a lone one does, all 8 cases. T1.
#[test]
fn a_rectangle_tied_to_a_separate_line_keeps_its_lower_left_corner() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-4.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes4());
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
}

/// s892 (batch 18) stays as live answered: a Z's bottom flange narrows and
/// its web thickens: the flange keeps its outer end and carries the web, the
/// thickness after (the Distance's dimensioned side isn't kept first when a
/// line joined to it resizes). T1.
#[test]
fn a_z_flange_carries_its_web() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-18.live.json")).unwrap()).unwrap();
    let ours = batch(1, 892, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s892"]);
    assert!(d.is_empty(), "s892: {}", d.join("; "));
}

/// s875 (batch 18) stays as live answered: the polygon tool's octagon with a
/// new diameter scales about its circle's centre (Equal chords on a circle
/// also fit star or skewed polygons). T1.
#[test]
fn a_polygon_scales_about_its_circle() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-18.live.json")).unwrap()).unwrap();
    let ours = batch(1, 875, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s875"]);
    assert!(d.is_empty(), "s875: {}", d.join("; "));
}

/// An L-bracket's rounded inner corner: a new radius alone, a new foot
/// thickness alone, and both: the foot comes down first, then the fillet grows
/// (live probes 17 v1-v3; fuzz s835). T1.
#[test]
fn a_rounded_l_resizes_its_foot_before_its_fillet() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-17.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes17().into_iter().filter(|(n, _)| n.starts_with('v')).collect());
    assert_eq!(b["cases"].as_array().unwrap().len(), 3);
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-17.live.json")).unwrap()).unwrap();
    let ours = batch(1, 835, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s835"]);
    assert!(d.is_empty(), "s835: {}", d.join("; "));
}

/// A T's resized stem keeps its side whose height is dimensioned and the
/// flange recentres (live probes 17 u1-u5; fuzz s838 / s841 / s857). (Fuzz
/// s784, a T beside a rectangle, keeps the other side: not followed.) T1.
#[test]
fn a_t_stem_keeps_its_dimensioned_side() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-17.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes17().into_iter().filter(|(n, _)| n.starts_with('u')).collect());
    assert_eq!(b["cases"].as_array().unwrap().len(), 5);
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-17.live.json")).unwrap()).unwrap();
    for seed in [838, 841, 857] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// A trapezoid keeps its shorter side, whichever way its height's Distance
/// runs, upright or inverted, drawn from either side (live probes 14 q1-q4,
/// probes 15); a new length of the longer side centres it under the shorter
/// one (q2, r6, fuzz s753); both sides resizing keep the shorter side's
/// dimensioned corner (s713). T1.
#[test]
fn a_trapezoid_keeps_its_shorter_side() {
    for (n, list) in [(14, probes14()), (15, probes15())] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(&format!("sketch-probe-{n}.live.json"))).unwrap()).unwrap();
        let b = probe_batch(list.into_iter().filter(|(name, _)| name.contains("trapezoid")).collect());
        for case in b["cases"].as_array().unwrap() {
            let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
            assert!(d.is_empty(), "probes {n} {}: {}", case["case"], d.join("; "));
        }
    }
    for (file, seed) in [("sketch-14.live.json", 713), ("sketch-15.live.json", 753)] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(file)).unwrap()).unwrap();
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// s653 / s725 (batches 12 / 14) stay as live answered: a T's top widens and
/// its flange thins: the stem stays whole, the Equal overhangs centre the top
/// on it and the top comes down (the pass couldn't place it; least change
/// moved the stem too). T1.
#[test]
fn a_t_keeps_its_stem_when_its_top_widens() {
    for (file, seed) in [("sketch-12.live.json", 653), ("sketch-14.live.json", 725)] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(file)).unwrap()).unwrap();
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 22's keyed shafts s1043 / s1044 stay as live answered: the keyway's
/// bottom, its ends mirrored about the axis from the shaft's centre, narrows
/// about that axis; the centre stays and the walls lengthen to the bigger
/// circle (ours moved the whole key, centre included, 3 mm). T1.
#[test]
fn a_keyway_narrows_about_the_shafts_axis() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-22.live.json")).unwrap()).unwrap();
    for seed in [1043, 1044] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 22's s1057, a keyed shaft whose circle shrinks: the centre and the
/// keyway stay, the circle's ends go down the keyway's walls (ours moved the
/// whole key 0.6 mm). The axis line's free end is 0.003 mm off live's. T1.
#[test]
fn a_shrinking_shaft_keeps_its_centre_and_keyway() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-22.live.json")).unwrap()).unwrap();
    let ours = batch(1, 1057, true);
    let d: Vec<String> = differences(&ours["cases"][0], &live["cases"]["s1057"]).into_iter().filter(|x| !x.starts_with("l5.end")).collect();
    assert!(d.is_empty(), "s1057: {}", d.join("; "));
}

/// Batch 15's s754 / s769 stay as live answered: a rectangle's two rounded
/// top corners (Equal arcs) grow: the bottom and the top keep their levels,
/// the sides shorten and the top shrinks from both ends (the top's far end
/// was held at the other arc's old radius and the loop fell back). T1.
#[test]
fn both_rounded_top_corners_grow_into_the_rectangle() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-15.live.json")).unwrap()).unwrap();
    for seed in [754, 769] {
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Batch 10's s555 stays as live answered: an isosceles triangle's leg
/// length changed: the base stays, the apex goes straight up (the leg and
/// its Equal partner placed together, the base held; 16 mm off before). T1.
#[test]
fn an_isosceles_triangles_new_leg_keeps_the_base() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-10.live.json")).unwrap()).unwrap();
    let ours = batch(1, 555, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s555"]);
    assert!(d.is_empty(), "s555: {}", d.join("; "));
}

/// Batch 3's s240 stays as live answered: a rectangle with relations only
/// whose diagonal Distance changes scales about the Distance's first point,
/// beside a second rectangle tied to it by a Perpendicular (53 mm off
/// before). T1.
#[test]
fn a_free_rectangles_new_diagonal_scales_it_about_its_first_point() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-3.live.json")).unwrap()).unwrap();
    let ours = batch(1, 240, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s240"]);
    assert!(d.is_empty(), "s240: {}", d.join("; "));
}

/// Cases in batch `n` (batch 3 on: 40, where positions match least).
fn batch_size(n: usize) -> usize {
    if n >= 3 { 40 } else { 20 }
}

/// Equal JSON, numbers within 1e-12 (m): each OS's libm rounds the generator's trigonometry differently in the last digit.
fn same_within(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap_or(f64::NAN) - y.as_f64().unwrap_or(f64::NAN)).abs() <= 1e-12,
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_within(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same_within(v, w))),
        _ => a == b,
    }
}

/// Batch `n` (20 seeds from `first`): written when LIVE_FUZZ_WRITE is set,
/// else checked unchanged.
fn check_batch(n: usize, first: u64, rich: bool) {
    let b = batch(batch_size(n), first, rich);
    let path = fixture(&format!("sketch-{n}.json"));
    // LIVE_FUZZ_WRITE=<n>: (re)write batch n only (a batch sent to live stays as sent).
    if std::env::var("LIVE_FUZZ_WRITE").is_ok_and(|v| v == n.to_string()) {
        std::fs::write(&path, serde_json::to_string_pretty(&b).unwrap()).unwrap();
    }
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    // (A fit spline's end derivatives as sent are ours of the day: they
    // moved with centripetal splines, the case didn't.)
    let sent = |c: &Value| {
        let mut o = c["onshape"].clone();
        for e in o["entities"].as_array_mut().into_iter().flatten() {
            if let Some(g) = e["geometry"].as_object_mut() {
                for k in ["startDerivativeX", "startDerivativeY", "endDerivativeX", "endDerivativeY"] {
                    g.remove(k);
                }
            }
        }
        o
    };
    for (x, y) in b["cases"].as_array().unwrap().iter().zip(stored["cases"].as_array().unwrap()) {
        assert!(same_within(&sent(x), &sent(y)), "{}: the generator changed", x["case"]);
    }
    let count = b["cases"].as_array().unwrap().len();
    let solved = b["cases"].as_array().unwrap().iter().filter(|c| c["ours"]["status"] == "solved").count();
    println!("batch {}: {count} cases, {solved} solved by ours", path.display());
}

/// Differences of ours from live on one case (empty: a match). Positions
/// match within 1e-3 mm; a constraint is in error in both or neither; each
/// curve's state (fully / under / over) is the same where live gave one.
/// Ours against live: every difference.
fn differences(case: &Value, live: &Value) -> Vec<String> {
    let (mut d, s) = split_differences(case, live);
    d.extend(s);
    d
}

/// Ours against live: the differences that count, and where under-defined geometry settled elsewhere (a point or
/// radius of a curve live calls under-defined: known, not counted in live_matches, DECISIONS 11-16).
fn split_differences(case: &Value, live: &Value) -> (Vec<String>, Vec<String>) {
    let (mut out, mut settled) = (Vec::new(), Vec::new());
    let ours = &case["ours"];
    let under = |n: &str| live["curves"][n.split('.').next().unwrap_or(n)].as_str().is_some_and(|st| st.starts_with("under"));
    // (A point ours doesn't name differs.)
    let close = |a: &Value, b: &Value| {
        let c = |v: &Value, k: usize| v[k].as_f64().unwrap_or(f64::NAN);
        (c(a, 0) - c(b, 0)).hypot(c(a, 1) - c(b, 1)) < 1e-3
    };
    if let Some(pts) = live["points"].as_object() {
        for (n, p) in pts {
            // A list of points (a spline's interpolation points): each.
            if let Some(list) = p.as_array().filter(|l| l.first().is_some_and(Value::is_array)) {
                let mine = ours["points"][n].as_array();
                if !mine.is_some_and(|m| m.len() == list.len() && m.iter().zip(list).all(|(a, b)| close(a, b))) {
                    (if under(n) { &mut settled } else { &mut out }).push(format!("{n}: ours {} live {p}", ours["points"][n]));
                }
                continue;
            }
            if !close(&ours["points"][n], p) {
                (if under(n) { &mut settled } else { &mut out }).push(format!("{n}: ours {} live {p}", ours["points"][n]));
            }
        }
    }
    if let Some(radii) = live["radii"].as_object() {
        for (n, v) in radii {
            if (ours["radii"][n].as_f64().unwrap_or(f64::NAN) - v.as_f64().unwrap()).abs() >= 1e-3 {
                (if under(n) { &mut settled } else { &mut out }).push(format!("{n} radius: ours {} live {v}", ours["radii"][n]));
            }
        }
    }
    let ours_red: Vec<&str> = ours["conflicting"].as_array().unwrap().iter().chain(ours["refused"].as_array().unwrap()).filter_map(|v| v.as_str()).collect();
    if let Some(cons) = live["constraints"].as_object() {
        let live_red: Vec<&str> = cons.iter().filter(|(_, m)| m.as_str() != Some("OK")).map(|(k, _)| k.as_str()).collect();
        let mut a = ours_red.clone();
        let mut b = live_red.clone();
        a.sort_unstable();
        b.sort_unstable();
        if a != b {
            out.push(format!("in error: ours {a:?} live {b:?}"));
        }
    }
    if let Some(curves) = live["curves"].as_object() {
        for (n, st) in curves {
            // "under  (pixel mix …)": the colour read under the label.
            // ("under?": too faint to be sure, but neither black nor red: under-defined.)
            let st = st.as_str().and_then(|x| x.split_whitespace().next()).unwrap_or("").trim_end_matches('?');
            if ours["curves"][n] != st {
                out.push(format!("{n}: ours {} live {st}", ours["curves"][n]));
            }
        }
    }
    (out, settled)
}

/// The sum of the named points' distances from live's (mm).
fn position_error(case: &Value, live: &Value) -> f64 {
    let Some(pts) = live["points"].as_object() else { return 0.0 };
    let at = |v: &Value, i: usize| v[i].as_f64().unwrap_or(f64::NAN);
    pts.iter().map(|(n, p)| (at(&case["ours"]["points"][n], 0) - at(p, 0)).hypot(at(&case["ours"]["points"][n], 1) - at(p, 1))).sum()
}

/// Live's UI drag of a case against ours dragged to where live's point
/// ended (live's pointer lands within a pixel of the target, 0.2 mm).
fn drag_differences(seed: u64, rich: bool, case: &Value, live: &Value) -> Vec<String> {
    let (Some(name), Some(ld)) = (case["drag"]["point"].as_str(), live["drag"].as_object()) else { return Vec::new() };
    let Some(to) = ld.get(name) else { return Vec::new() };
    let mut c = generate(seed, rich);
    c.sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
    let target = DVec2::new(to[0].as_f64().unwrap(), to[1].as_f64().unwrap()) * MM;
    // In 25 pointer steps, as live's UI drag (and the editor's drags).
    let from = c.sk.point(c.point(name)).unwrap();
    for k in 1..=25 {
        let at = from + (target - from) * (k as f64 / 25.0);
        c.sk.drag(&[(DragHandle::Point(c.point(name)), at)]);
    }
    let after = ours_points(&c);
    ld.iter()
        .filter(|(n, p)| after.get(*n).is_none_or(|o| (o[0] - p[0].as_f64().unwrap()).hypot(o[1] - p[1].as_f64().unwrap()) >= 1e-3))
        .map(|(n, p)| format!("drag {n}: ours {:?} live {p}", after.get(n)))
        .collect()
}

/// Live's defect (DECISIONS 11-16: s8, s10, s11): with redundant constraints in the sketch, it calls under-defined
/// curves fully defined. True when that is all that differs: such a curve's status and where it settled.
fn redundant_called_fully(case: &Value, live: &Value, counted: &[String]) -> bool {
    let fully: Vec<&str> = live["curves"].as_object().into_iter().flatten().filter(|(n, st)| st.as_str().is_some_and(|x| x.starts_with("fully")) && case["ours"]["curves"][n.as_str()] == "under").map(|(n, _)| n.as_str()).collect();
    let redundant = case["ours"]["redundant"].as_array().is_some_and(|r| !r.is_empty());
    redundant && !fully.is_empty() && counted.iter().all(|d| fully.iter().any(|n| d.starts_with(&format!("{n}:")) || d.starts_with(&format!("{n}."))))
}

/// Ours against live's answers (`sketch-N.live.json`, written by live:
/// `{"cases": {"s1": {"solved": bool, "points": {...}, "radii": {...}, "constraints": {...}, "curves": {...}, "drag": {...}}}}`).
/// Fails on any counted difference. Not counted (DECISIONS 11-16): live's defects (a case it can't solve; under-defined
/// curves it calls fully defined beside redundant constraints) and where under-defined geometry settles, in the solve
/// or after a drag (FUZZ_SETTLES=1 lists them), until a general rule for live's least change is found.
#[test]
#[ignore = "T2: live fuzz batch vs live"]
fn live_matches() {
    let (mut cases, mut status_ok, mut exact, mut defects) = (0, 0, 0, 0);
    let mut report = Vec::new();
    let mut positions = Vec::new();
    let mut settles = Vec::new();
    for (n, first, rich) in BATCHES {
        let Ok(live) = std::fs::read_to_string(fixture(&format!("sketch-{n}.live.json"))) else { continue };
        // Ours as the solver stands now (the batch file keeps ours as sent);
        // FUZZ_ONLY=<seed> for one case.
        let ours = match std::env::var("FUZZ_ONLY").ok().and_then(|v| v.parse::<u64>().ok()) {
            Some(seed) if (first..first + batch_size(n) as u64).contains(&seed) => batch(1, seed, rich),
            Some(_) => continue,
            None => batch(batch_size(n), first, rich),
        };
        let live: Value = serde_json::from_str(&live).unwrap();
        for case in ours["cases"].as_array().unwrap() {
            let name = case["case"].as_str().unwrap();
            let Some(l) = live["cases"].get(name) else { continue };
            // Not an answer: Onshape refused the posted spline JSON's form
            // (batch 2, to be reposted).
            if l["message"].as_str().is_some_and(|m| m.contains("could not be updated after solve")) {
                continue;
            }
            cases += 1;
            // Live defects (DECISIONS 11-16): a case live fails to solve at all.
            if l["solved"] == false {
                defects += 1;
                continue;
            }
            // Where free geometry settles, in the solve (under-defined) or after a drag: known, not counted until a
            // general rule for live's least change and drag model is found (DECISIONS 11-16; no per-case rules).
            let (d, mut s) = split_differences(case, l);
            if redundant_called_fully(case, l, &d) {
                defects += 1;
                continue;
            }
            let solved = case["ours"]["status"] == "solved";
            match l["solved"].as_bool() {
                Some(ls) if ls != solved => report.push(format!("{name}: ours {}, live {}", case["ours"]["status"], l["message"])),
                _ => status_ok += 1,
            }
            s.extend(drag_differences(case["seed"].as_u64().unwrap(), rich, case, l));
            if !s.is_empty() {
                settles.push(format!("{name} ({} settle elsewhere, {:.2} mm): {}", s.len(), position_error(case, l), s.join("; ")));
            }
            if d.is_empty() {
                exact += 1;
            } else {
                positions.push(format!("{name} ({} differ, {:.2} mm): {}", d.len(), position_error(case, l), d.join("; ")));
            }
        }
    }
    let counted = cases - defects;
    println!("live fuzz (sketch): {cases} cases answered, {defects} live defects (unsolvable, or under-defined curves called fully defined beside redundant constraints), {counted} counted: solvability matches {status_ok}, everything else matches {exact}; {} settle elsewhere (known, not counted)", settles.len());
    let wide = std::env::var("FUZZ_WIDE").map_or(300, |_| 4000);
    for p in &positions {
        println!("  {}", p.chars().take(wide).collect::<String>());
    }
    if std::env::var_os("FUZZ_SETTLES").is_some() {
        for p in &settles {
            println!("  known: {}", p.chars().take(wide).collect::<String>());
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
    // Every counted case matches (DECISIONS 11-16): a difference now is a regression.
    assert!(positions.is_empty(), "{} counted cases differ from live", positions.len());
}

/// Probes of live's least change (after batch 1, where under-defined
/// geometry landed elsewhere in ours): each a minimal sketch with one
/// constraint or dimension the drawing doesn't meet, so what moves shows
/// live's rule.
fn probes() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    add("p1 lone line, length 20 -> 15", &|c| {
        let l = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.length(&l, 15.0);
    });
    add("p2 lone horizontal line, length 20 -> 15", &|c| {
        let l = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &l);
        c.length(&l, 15.0);
    });
    add("p3 L, first line 20 -> 15", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(20.0, 0.0), v(20.0, 10.0));
        c.coincident(&format!("{a}.end"), &format!("{b}.start"));
        c.length(&a, 15.0);
    });
    add("p4 L, second line 10 -> 5", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(20.0, 0.0), v(20.0, 10.0));
        c.coincident(&format!("{a}.end"), &format!("{b}.start"));
        c.length(&b, 5.0);
    });
    add("p5 concentric(big first, small second), big created first", &|c| {
        let a = c.circle(v(0.0, 0.0), 10.0);
        let b = c.circle(v(1.0, 1.0), 4.0);
        c.pair("CONCENTRIC", &a, &b);
    });
    add("p6 concentric(small, big), big created first", &|c| {
        let a = c.circle(v(0.0, 0.0), 10.0);
        let b = c.circle(v(1.0, 1.0), 4.0);
        c.pair("CONCENTRIC", &b, &a);
    });
    add("p7 concentric(small first, big second), small created first", &|c| {
        let a = c.circle(v(0.0, 0.0), 4.0);
        let b = c.circle(v(1.0, 1.0), 10.0);
        c.pair("CONCENTRIC", &a, &b);
    });
    add("p8 concentric, the second circle dimensioned", &|c| {
        let a = c.circle(v(0.0, 0.0), 10.0);
        let b = c.circle(v(1.0, 1.0), 4.0);
        c.pair("CONCENTRIC", &a, &b);
        c.radius(&b, 4.0, false);
    });
    add("p9 rectangle with H / V, width 20 -> 25", &|c| {
        let p = [v(0.0, 0.0), v(20.0, 0.0), v(20.0, 10.0), v(0.0, 10.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        for (i, x) in l.iter().enumerate() {
            c.hv(i % 2 == 0, x);
        }
        c.length(&l[0], 25.0);
    });
    add("p10 line, tangent arc, line: first line 20 -> 15", &|c| {
        let l1 = c.line(v(-20.0, 0.0), v(0.0, 0.0));
        let a = c.arc(v(0.0, 6.0), 6.0, -std::f64::consts::FRAC_PI_2, 0.0);
        let l2 = c.line(v(6.0, 6.0), v(6.0, 26.0));
        c.coincident(&format!("{l1}.end"), &format!("{a}.start"));
        c.coincident(&format!("{a}.end"), &format!("{l2}.start"));
        c.pair("TANGENT", &l1, &a);
        c.pair("TANGENT", &a, &l2);
        c.length(&l1, 15.0);
    });
    add("p11 parallel(first flat, second tilted)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(0.0, 5.0), v(20.0, 7.0));
        c.pair("PARALLEL", &a, &b);
    });
    add("p12 parallel(second tilted, first flat)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(0.0, 5.0), v(20.0, 7.0));
        c.pair("PARALLEL", &b, &a);
    });
    add("p13 equal(20 long, 10 long)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(0.0, 5.0), v(10.0, 5.0));
        c.pair("EQUAL", &a, &b);
    });
    add("p14 equal(10 long, 20 long)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(0.0, 5.0), v(10.0, 5.0));
        c.pair("EQUAL", &b, &a);
    });
    out
}

/// Second probes: structure (a line keeps its start, dangling geometry
/// moves) against position (values at zero kept, smaller kept): the first
/// probes' cases away from the origin, drawn the other way, created in the
/// other order.
fn probes2() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    add("q1 lone line far from the origin (100,50)->(120,50), length 15", &|c| {
        let l = c.line(v(100.0, 50.0), v(120.0, 50.0));
        c.length(&l, 15.0);
    });
    add("q2 lone line drawn right to left (20,0)->(0,0), length 15", &|c| {
        let l = c.line(v(20.0, 0.0), v(0.0, 0.0));
        c.length(&l, 15.0);
    });
    add("q3 lone line (-20,0)->(0,0), length 15", &|c| {
        let l = c.line(v(-20.0, 0.0), v(0.0, 0.0));
        c.length(&l, 15.0);
    });
    add("q4 L far from the origin, first line 20 -> 15", &|c| {
        let a = c.line(v(100.0, 50.0), v(120.0, 50.0));
        let b = c.line(v(120.0, 50.0), v(120.0, 60.0));
        c.coincident(&format!("{a}.end"), &format!("{b}.start"));
        c.length(&a, 15.0);
    });
    add("q5 equal, the 10 mm line created first", &|c| {
        let a = c.line(v(0.0, 5.0), v(10.0, 5.0));
        let b = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.pair("EQUAL", &a, &b);
    });
    add("q6 equal far from the origin (20 long first)", &|c| {
        let a = c.line(v(100.0, 50.0), v(120.0, 50.0));
        let b = c.line(v(100.0, 55.0), v(110.0, 55.0));
        c.pair("EQUAL", &a, &b);
    });
    add("q7 parallel, the tilted line created first", &|c| {
        let a = c.line(v(0.0, 5.0), v(20.0, 7.0));
        let b = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.pair("PARALLEL", &a, &b);
    });
    add("q8 parallel, both tilted (5° first, 10° second)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 20.0 * 5f64.to_radians().tan()));
        let b = c.line(v(0.0, 10.0), v(20.0, 10.0 + 20.0 * 10f64.to_radians().tan()));
        c.pair("PARALLEL", &a, &b);
    });
    add("q9 concentric far from the origin, (101,51) r10 then (100,50) r4", &|c| {
        let a = c.circle(v(101.0, 51.0), 10.0);
        let b = c.circle(v(100.0, 50.0), 4.0);
        c.pair("CONCENTRIC", &a, &b);
    });
    add("q10 rectangle away from the origin (100,50) 20 x 10, width -> 25", &|c| {
        let p = [v(100.0, 50.0), v(120.0, 50.0), v(120.0, 60.0), v(100.0, 60.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        for (i, x) in l.iter().enumerate() {
            c.hv(i % 2 == 0, x);
        }
        c.length(&l[0], 25.0);
    });
    out
}

/// Third probes (fuzz s115: a rectangle with its bottom and right side
/// dimensioned kept its top-right corner, not the lower left): rectangles with
/// one or two sides changed, growing and shrinking, dimensioned on either
/// side, drawn from another corner.
fn probes3() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    // A rectangle drawn from `p0` counter-clockwise (or clockwise), H / V on
    // its sides, the given lengths on sides (index, mm).
    let rect = |c: &mut Case, corners: [DVec2; 4], dims: &[(usize, f64)]| {
        let l: Vec<String> = (0..4).map(|i| c.line(corners[i], corners[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        for (i, x) in l.iter().enumerate() {
            let d = corners[(i + 1) % 4] - corners[i];
            c.hv(d.y.abs() < 1e-9, x);
        }
        for (i, mm) in dims {
            c.length(&l[*i], *mm);
        }
    };
    let ccw = [v(0.0, 0.0), v(20.0, 0.0), v(20.0, 10.0), v(0.0, 10.0)];
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    add("r1 rectangle (0,0) 20 x 10, bottom 25 and right side 12", &|c| rect(c, ccw, &[(0, 25.0), (1, 12.0)]));
    add("r2 rectangle, right side 10 -> 12 only", &|c| rect(c, ccw, &[(1, 12.0)]));
    add("r3 rectangle, bottom 20 -> 15 (shrink)", &|c| rect(c, ccw, &[(0, 15.0)]));
    add("r4 rectangle, bottom 15 and right side 8 (both shrink)", &|c| rect(c, ccw, &[(0, 15.0), (1, 8.0)]));
    add("r5 rectangle, top 25 (the side drawn right to left)", &|c| rect(c, ccw, &[(2, 25.0)]));
    add("r6 rectangle, left side 12 (drawn top to bottom)", &|c| rect(c, ccw, &[(3, 12.0)]));
    add("r7 rectangle drawn from the top-left corner clockwise, bottom 25", &|c| rect(c, [v(0.0, 10.0), v(20.0, 10.0), v(20.0, 0.0), v(0.0, 0.0)], &[(2, 25.0)]));
    add("r8 rectangle at (100,50), bottom 25 and right side 12", &|c| rect(c, ccw.map(|p| p + v(100.0, 50.0)), &[(0, 25.0), (1, 12.0)]));
    add("r9 as fuzz s115: (64.3,2.3) 38.5 x 23.1, bottom 36.4 (shrink) and right side 23.5 (grow)", &|c| rect(c, [v(64.324, 2.308), v(102.868, 2.308), v(102.868, 25.372), v(64.324, 25.372)], &[(1, 23.517), (0, 36.392)]));
    add("r10 as r9, the dimensions added the other order", &|c| rect(c, [v(64.324, 2.308), v(102.868, 2.308), v(102.868, 25.372), v(64.324, 25.372)], &[(0, 36.392), (1, 23.517)]));
    out
}

/// Fourth probes (fuzz s115: a rectangle whose left side is Perpendicular
/// to a separate, dimensioned line kept its top-right corner where a lone
/// rectangle keeps its lower left): a rectangle 20 x 10 at (40, 0) and a line
/// (0, 0)–(20, 0), related or not, either one dimensioned.
fn probes4() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    // sides: 0 bottom, 1 right, 2 top, 3 left; `rel`: (relation, side);
    // `dims`: rectangle sides' lengths; `line`: the line's length.
    let build = |c: &mut Case, rel: Option<(&str, usize)>, dims: &[(usize, f64)], line: Option<f64>| {
        let corners = [v(40.0, 0.0), v(60.0, 0.0), v(60.0, 10.0), v(40.0, 10.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(corners[i], corners[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        for (i, x) in l.iter().enumerate() {
            c.hv(i % 2 == 0, x);
        }
        let s = c.line(v(0.0, 0.0), v(20.0, 0.0));
        if let Some((kind, side)) = rel {
            c.pair(kind, &s, &l[side]);
        }
        for (i, mm) in dims {
            c.length(&l[*i], *mm);
        }
        if let Some(mm) = line {
            c.length(&s, mm);
        }
    };
    let mut add = |name: &str, rel: Option<(&str, usize)>, dims: &[(usize, f64)], line: Option<f64>| {
        let mut c = Case::new();
        build(&mut c, rel, dims, line);
        out.push((name.to_string(), c));
    };
    add("t1 line Perpendicular to the rectangle's left side; rectangle bottom 25 and right 12", Some(("PERPENDICULAR", 3)), &[(0, 25.0), (1, 12.0)], None);
    add("t2 as t1, the line also dimensioned 25", Some(("PERPENDICULAR", 3)), &[(0, 25.0), (1, 12.0)], Some(25.0));
    add("t3 line Perpendicular to the left side, only the line dimensioned 25", Some(("PERPENDICULAR", 3)), &[], Some(25.0));
    add("t4 line Perpendicular to the right side; rectangle bottom 25 and right 12", Some(("PERPENDICULAR", 1)), &[(0, 25.0), (1, 12.0)], None);
    add("t5 line Parallel to the bottom; rectangle bottom 25 and right 12", Some(("PARALLEL", 0)), &[(0, 25.0), (1, 12.0)], None);
    add("t6 line Parallel to the top; rectangle bottom 25 and right 12", Some(("PARALLEL", 2)), &[(0, 25.0), (1, 12.0)], None);
    add("t7 no relation, both dimensioned (rectangle bottom 25 / right 12, line 25)", None, &[(0, 25.0), (1, 12.0)], Some(25.0));
    add("t8 line Perpendicular to the left side; rectangle bottom 15 (shrink) and right 12 (grow)", Some(("PERPENDICULAR", 3)), &[(0, 15.0), (1, 12.0)], None);
    out
}

/// Probes 5 (after batch 3): a slot's size change (does the whole slot
/// scale, fuzz s17), where a line turns onto a Perpendicular / Parallel to
/// a separate line (fuzz s104's triangle turned about the two lines'
/// intersection), and an Equal between two lines tied at both ends (fuzz
/// s11's quad kept the longer one).
fn probes5() -> Vec<(String, Case)> {
    use std::f64::consts::FRAC_PI_2;
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // A 20 mm slot of radius 5 from (0, 0): bottom, right arc, top, left arc.
    let slot = |c: &mut Case| -> [String; 4] {
        let l1 = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let a2 = c.arc(v(20.0, 5.0), 5.0, -FRAC_PI_2, FRAC_PI_2);
        let l3 = c.line(v(20.0, 10.0), v(0.0, 10.0));
        let a4 = c.arc(v(0.0, 5.0), 5.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
        c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
        c.coincident(&format!("{a2}.end"), &format!("{l3}.start"));
        c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
        c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
        for (a, b) in [(&l1, &a2), (&a2, &l3), (&l3, &a4), (&a4, &l1)] {
            c.pair("TANGENT", a, b);
        }
        c.pair("EQUAL", &a2, &a4);
        c.pair("PARALLEL", &l1, &l3);
        [l1, a2, l3, a4]
    };
    add("u1 slot, the right arc's radius 5 -> 4", &|c| {
        let [_, a2, _, _] = slot(c);
        c.radius(&a2, 4.0, false);
    });
    add("u2 slot, the right arc's chord (its start to the top line's start) 10 -> 8", &|c| {
        let [_, a2, l3, _] = slot(c);
        c.distance(&format!("{a2}.start"), &format!("{l3}.start"), 8.0);
    });
    add("u3 slot, the left arc's radius 5 -> 4", &|c| {
        let [_, _, _, a4] = slot(c);
        c.radius(&a4, 4.0, false);
    });
    add("u4 line B (30,10)-(31,30) Perpendicular to a Horizontal line A (0,0)-(20,0)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &a);
        let b = c.line(v(30.0, 10.0), v(31.0, 30.0));
        c.pair("PERPENDICULAR", &b, &a);
    });
    add("u5 as u4, B below A: (30,-30)-(31,-10)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &a);
        let b = c.line(v(30.0, -30.0), v(31.0, -10.0));
        c.pair("PERPENDICULAR", &b, &a);
    });
    add("u6 as u4, A not Horizontal", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(30.0, 10.0), v(31.0, 30.0));
        c.pair("PERPENDICULAR", &b, &a);
    });
    add("u7 line B (30,10)-(50,11) Parallel to a Horizontal line A (0,0)-(20,0)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &a);
        let b = c.line(v(30.0, 10.0), v(50.0, 11.0));
        c.pair("PARALLEL", &b, &a);
    });
    add("u8 triangle (40,0) (41,20) (60,10), its side (40,0)-(41,20) Perpendicular to a Horizontal line (0,0)-(20,0)", &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &a);
        let p = [v(40.0, 0.0), v(41.0, 20.0), v(60.0, 10.0)];
        let l: Vec<String> = (0..3).map(|i| c.line(p[i], p[(i + 1) % 3])).collect();
        for i in 0..3 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 3]));
        }
        c.pair("PERPENDICULAR", &l[0], &a);
    });
    // Fuzz s11's quad (l4..l7 there), Equal between its first two sides.
    let quad = |c: &mut Case| -> Vec<String> {
        let p = [v(78.25015, 5.446345), v(66.052417, 13.353519), v(52.339045, 3.523184), v(63.70269, -9.138436)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        l
    };
    add("u9 fuzz s11's quad alone, Equal (second side, first side): 16.87 vs 14.53 mm", &|c| {
        let l = quad(c);
        c.pair("EQUAL", &l[1], &l[0]);
    });
    add("u10 as u9, Equal (first side, second side)", &|c| {
        let l = quad(c);
        c.pair("EQUAL", &l[0], &l[1]);
    });
    out
}

/// Probes 6 (after batch 3, fuzz s226 / s215): a distance between points of
/// two separate loops that doesn't hold: which loop moves (by position,
/// creation order, how constrained each is, which one has its own change).
fn probes6() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // A closed quad from `p` (counter-clockwise); `hv` puts H / V on it.
    let quad = |c: &mut Case, p: [DVec2; 4], hv: bool| -> Vec<String> {
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        if hv {
            for (i, x) in l.iter().enumerate() {
                c.hv(i % 2 == 0, x);
            }
        }
        l
    };
    let sq = |x: f64| [v(x, 0.0), v(x + 10.0, 0.0), v(x + 10.0, 10.0), v(x, 10.0)];
    // Square L at x 0, square R at x 30; the distance from L's lower-right
    // corner to R's lower-left corner (20 now) set to 25.
    add("w1 two H/V squares, L created first; L's right corner to R's left corner 20 -> 25", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, sq(30.0), true);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w2 as w1, R created first", &|c| {
        let r = quad(c, sq(30.0), true);
        let l = quad(c, sq(0.0), true);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w3 as w1, the distance's points the other order (R's first)", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, sq(30.0), true);
        c.distance(&format!("{}.start", r[0]), &format!("{}.end", l[0]), 25.0);
    });
    add("w4 as w1, L has no H / V (a free quad of the same shape)", &|c| {
        let l = quad(c, sq(0.0), false);
        let r = quad(c, sq(30.0), true);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w5 as w1, R has no H / V", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, sq(30.0), false);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w6 as w1, R's bottom also dimensioned 12 (R changes too)", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, sq(30.0), true);
        c.length(&r[0], 12.0);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w7 as w1, L's bottom also dimensioned 12 (L changes too)", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, sq(30.0), true);
        c.length(&l[0], 12.0);
        c.distance(&format!("{}.end", l[0]), &format!("{}.start", r[0]), 25.0);
    });
    add("w8 as w1, R one above the other: R at (0, 30), L's top-left to R's bottom-left 20 -> 25", &|c| {
        let l = quad(c, sq(0.0), true);
        let r = quad(c, [v(0.0, 30.0), v(10.0, 30.0), v(10.0, 40.0), v(0.0, 40.0)], true);
        c.distance(&format!("{}.start", l[3]), &format!("{}.start", r[0]), 25.0);
    });
    add("w9 an H/V square at x 0 and a lone line (30,0)-(40,0); the square's lower-right corner to the line's start 20 -> 25", &|c| {
        let l = quad(c, sq(0.0), true);
        let s = c.line(v(30.0, 0.0), v(40.0, 0.0));
        c.distance(&format!("{}.end", l[0]), &format!("{s}.start"), 25.0);
    });
    add("w10 as w9, the line on the left at (-30,0)-(-20,0), the square at x 0", &|c| {
        let s = c.line(v(-30.0, 0.0), v(-20.0, 0.0));
        let l = quad(c, sq(0.0), true);
        c.distance(&format!("{s}.end"), &format!("{}.start", l[0]), 25.0);
    });
    out
}

/// Drag probes (probes 7, after batch 1's drags s1 / s3 / s5 / s12): minimal
/// sketches that already solve, one point dragged in the UI by (dx, dy) mm
/// in 25 steps: what moves, what keeps its size or direction.
fn drag_probes() -> Vec<(String, Case, String, DVec2)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, point: &str, by: DVec2, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c, point.to_string(), by));
    };
    // A closed quad from `p`; `hv` puts H / V on its sides.
    let quad = |c: &mut Case, p: [DVec2; 4], hv: [bool; 4]| -> Vec<String> {
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        for (i, x) in l.iter().enumerate() {
            if hv[i] {
                c.hv(i % 2 == 0, x);
            }
        }
        l
    };
    let rect = [v(0.0, 0.0), v(20.0, 0.0), v(20.0, 10.0), v(0.0, 10.0)];
    add("d1 rectangle with H / V on all four sides, its lower-left corner dragged by (3, 2)", "l1.start", v(3.0, 2.0), &|c| {
        quad(c, rect, [true; 4]);
    });
    add("d2 as d1, the left side without its Vertical", "l1.start", v(3.0, 2.0), &|c| {
        quad(c, rect, [true, true, true, false]);
    });
    add("d3 as d1, the bottom dimensioned 20", "l1.start", v(3.0, 2.0), &|c| {
        let l = quad(c, rect, [true; 4]);
        c.length(&l[0], 20.0);
    });
    add("d4 as d1, width 20 and height 10 dimensioned", "l1.start", v(3.0, 2.0), &|c| {
        let l = quad(c, rect, [true; 4]);
        c.length(&l[0], 20.0);
        c.length(&l[1], 10.0);
    });
    add("d5 a free quad (no H / V), its lower-left corner dragged by (3, 2)", "l1.start", v(3.0, 2.0), &|c| {
        quad(c, rect, [false; 4]);
    });
    add("d6 an L: horizontal (0,0)-(20,0) and vertical (20,0)-(20,10), the corner dragged by (3, 2)", "l1.end", v(3.0, 2.0), &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        let b = c.line(v(20.0, 0.0), v(20.0, 10.0));
        c.coincident(&format!("{a}.end"), &format!("{b}.start"));
        c.hv(true, &a);
        c.hv(false, &b);
    });
    add("d7 a line (0,0)-(20,0), Horizontal, length 20, its end dragged by (3, 2)", "l1.end", v(3.0, 2.0), &|c| {
        let a = c.line(v(0.0, 0.0), v(20.0, 0.0));
        c.hv(true, &a);
        c.length(&a, 20.0);
    });
    add("d8 fuzz s3's chain alone: line, tangent arc, perpendicular line with length 20; the first line's start dragged by (5, 3)", "l1.start", v(5.0, 3.0), &|c| {
        let l1 = c.line(v(-20.0, 0.0), v(0.0, 0.0));
        let a = c.arc(v(0.0, 6.0), 6.0, -std::f64::consts::FRAC_PI_2, 0.0);
        let l3 = c.line(v(6.0, 6.0), v(6.0, 26.0));
        c.coincident(&format!("{l1}.end"), &format!("{a}.start"));
        c.coincident(&format!("{a}.end"), &format!("{l3}.start"));
        c.pair("TANGENT", &l1, &a);
        c.pair("TANGENT", &a, &l3);
        c.pair("PERPENDICULAR", &l3, &l1);
        c.length(&l3, 20.0);
    });
    out
}

/// Probes 10 (batches 1-2's largest left, s6 and s102, both placed by a
/// least-change fallback in ours): each case again with one of its
/// relations left out, to see which relation moves what in live.
fn probes10() -> Vec<(String, Case)> {
    leave_one_out(&[6, 102])
}

/// Probes 11: the same for batch 3's largest left (s218, s236, s226).
fn probes11() -> Vec<(String, Case)> {
    leave_one_out(&[218, 236, 226])
}

/// Probes 13: the same for the rest of batches 1-3 left (s209, s11).
fn probes13() -> Vec<(String, Case)> {
    leave_one_out(&[209, 11])
}

/// Each case of `seeds` again with one of its relations left out.
fn leave_one_out(seeds: &[u64]) -> Vec<(String, Case)> {
    let mut out = Vec::new();
    for &seed in seeds {
        let c = generate(seed, seed > 100);
        let names: Vec<(String, String)> = c.spec.iter().filter(|k| k["type"] != "COINCIDENT" || !k["second"].as_str().unwrap_or(".").contains('.')).map(|k| (k["id"].as_str().unwrap().to_string(), k["type"].as_str().unwrap().to_string())).collect();
        for (k, kind) in names {
            let mut c = generate(seed, seed > 100);
            if let Some(i) = c.cons.iter().position(|(n, _)| *n == k)
                && let (_, Some(id)) = c.cons.remove(i)
            {
                c.sk.remove_constraint(id).unwrap();
            }
            c.spec.retain(|s| s["id"] != k.as_str());
            c.os_constraints.retain(|s| s["entityId"] != k.as_str());
            out.push((format!("r{seed}-{k} s{seed} without {k} ({kind})"), c));
        }
    }
    out
}

/// Writes the drag probes (LIVE_FUZZ_WRITE=probe-7 / probe-9) in the
/// batches' shape, each case's `drag` = the point, its target and ours
/// dragged there in 25 steps; compares with live's answers when there.
#[test]
#[ignore = "T2: live fuzz drag probes"]
fn drag_probe_matches() {
    drag_probe_batch(7, drag_probes());
    drag_probe_batch(9, drag_probes9());
}

fn drag_probe_batch(n: usize, list: Vec<(String, Case, String, DVec2)>) {
    let live: Option<Value> = std::fs::read_to_string(fixture(&format!("sketch-probe-{n}.live.json"))).ok().and_then(|t| serde_json::from_str(&t).ok());
    let cases: Vec<Value> = list.into_iter().map(|(name, mut c, point, by)| {
        let o = ours(&mut c);
        let from = c.pos(&point) / MM;
        let to = from + by;
        let id = name.split(' ').next().unwrap().to_string();
        // Ours dragged to where live's pointer landed (within a pixel of
        // `to`), when live answered.
        let end = live.as_ref().and_then(|l| l["cases"][&id]["drag"]["final"].as_array().map(|f| DVec2::new(f[0].as_f64().unwrap(), f[1].as_f64().unwrap()))).unwrap_or(to);
        let p = c.point(&point);
        // As the editor drags: each step from the drag's start (live probes
        // 12: the result depends only on where the drag ends).
        let origin = c.sk.clone();
        for k in 1..=25 {
            c.sk.restore_geometry(&origin);
            c.sk.drag(&[(DragHandle::Point(p), (from + (end - from) * (k as f64 / 25.0)) * MM)]);
        }
        json!({"case": id, "what": name, "constraints": c.spec, "onshape": {"entities": c.os_entities, "constraints": c.os_constraints}, "ours": o, "drag": {"point": point, "to": [to.x, to.y], "ours": ours_points(&c)}})
    }).collect();
    let b = json!({"units": "mm (Onshape JSON: metres, radians)", "plane": "Top", "cases": cases});
    let path = fixture(&format!("sketch-probe-{n}.json"));
    if std::env::var("LIVE_FUZZ_WRITE").is_ok_and(|v| v == format!("probe-{n}")) {
        std::fs::write(&path, serde_json::to_string_pretty(&b).unwrap()).unwrap();
    }
    let Some(live) = live else { return };
    let (mut total, mut ok) = (0, 0);
    for case in b["cases"].as_array().unwrap() {
        let Some(after) = live["cases"][case["case"].as_str().unwrap()]["drag"]["after"].as_object() else { continue };
        total += 1;
        let d: Vec<String> = after.iter().filter(|(n, p)| {
            let o = &case["drag"]["ours"][n.as_str()];
            (o[0].as_f64().unwrap_or(f64::NAN) - p[0].as_f64().unwrap_or(0.0)).hypot(o[1].as_f64().unwrap_or(f64::NAN) - p[1].as_f64().unwrap_or(0.0)) >= 1e-3
        }).map(|(n, p)| format!("{n}: ours {} live {p}", case["drag"]["ours"][n.as_str()])).collect();
        if d.is_empty() {
            ok += 1;
        } else {
            println!("  {} ({}): {}", case["case"], case["what"], d.join("; "));
        }
    }
    println!("live drag probes {n}: {total} answered, {ok} match");
}

/// UI edit probes (probes 8, after live 1775 / 1785): everyday profiles that
/// already solve, one dimension then typed anew in the editor: what moves
/// when the profile has other dimensions too (no uniform scaling then).
/// (name, case, the edited constraint's id in `spec`, the new value in mm).
fn edit_probes() -> Vec<(String, Case, String, f64)> {
    use std::f64::consts::FRAC_PI_2;
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case) -> String, value: f64| {
        let mut c = Case::new();
        let id = f(&mut c);
        out.push((name.to_string(), c, id, value));
    };
    let last = |c: &Case| c.spec.last().unwrap()["id"].as_str().unwrap().to_string();
    // An H / V rectangle 40 x 20 from (10, 10), width and height dimensioned.
    let rect = |c: &mut Case| -> Vec<String> {
        let p = [v(10.0, 10.0), v(50.0, 10.0), v(50.0, 30.0), v(10.0, 30.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
            c.hv(i % 2 == 0, &l[i]);
        }
        l
    };
    add("e1 rectangle 40 x 20 with both dimensioned: the width 40 -> 50 in the editor", &|c| {
        let l = rect(c);
        c.length(&l[1], 20.0);
        c.length(&l[0], 40.0);
        last(c)
    }, 50.0);
    add("e2 as e1, the height 20 -> 30", &|c| {
        let l = rect(c);
        c.length(&l[0], 40.0);
        c.length(&l[1], 20.0);
        last(c)
    }, 30.0);
    // L-bracket: 40 wide, 30 high, legs 8 thick, four lengths.
    add("e3 L-bracket, the bottom 40 -> 50 in the editor", &|c| {
        let p = [v(0.0, 0.0), v(40.0, 0.0), v(40.0, 8.0), v(8.0, 8.0), v(8.0, 30.0), v(0.0, 30.0)];
        let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
        for i in 0..6 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
            c.hv(i % 2 == 0, &l[i]);
        }
        c.length(&l[5], 30.0);
        c.length(&l[1], 8.0);
        c.length(&l[4], 22.0);
        c.length(&l[0], 40.0);
        last(c)
    }, 50.0);
    // Slot: centres 30 apart, radius 6.
    let slot = |c: &mut Case| -> [String; 4] {
        let l1 = c.line(v(0.0, -6.0), v(30.0, -6.0));
        let a2 = c.arc(v(30.0, 0.0), 6.0, -FRAC_PI_2, FRAC_PI_2);
        let l3 = c.line(v(30.0, 6.0), v(0.0, 6.0));
        let a4 = c.arc(v(0.0, 0.0), 6.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
        c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
        c.coincident(&format!("{a2}.end"), &format!("{l3}.start"));
        c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
        c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
        for (a, b) in [(&l1, &a2), (&a2, &l3), (&l3, &a4), (&a4, &l1)] {
            c.pair("TANGENT", a, b);
        }
        c.pair("EQUAL", &a2, &a4);
        c.hv(true, &l1);
        [l1, a2, l3, a4]
    };
    add("e4 slot (centres 30 apart, R6, both dimensioned): the centre distance 30 -> 40 in the editor", &|c| {
        let [_, a2, _, a4] = slot(c);
        c.radius(&a2, 6.0, false);
        c.distance(&format!("{a4}.center"), &format!("{a2}.center"), 30.0);
        last(c)
    }, 40.0);
    add("e5 as e4, the radius 6 -> 8", &|c| {
        let [_, a2, _, a4] = slot(c);
        c.distance(&format!("{a4}.center"), &format!("{a2}.center"), 30.0);
        c.radius(&a2, 6.0, false);
        last(c)
    }, 8.0);
    // Rectangle 40 x 20 from (10, 10) with its four corners filleted R4.
    add("e6 filleted rectangle (R4, the straight bottom 32 dimensioned): the radius 4 -> 6 in the editor", &|c| {
        let (o, w, h, r) = (v(10.0, 10.0), 40.0, 20.0, 4.0);
        let corners = [o + v(w, 0.0), o + v(w, h), o + v(0.0, h), o];
        let pts = [(o + v(r, 0.0), o + v(w - r, 0.0)), (o + v(w, r), o + v(w, h - r)), (o + v(w - r, h), o + v(r, h)), (o + v(0.0, h - r), o + v(0.0, r))];
        let mut lines = Vec::new();
        let mut arcs = Vec::new();
        for i in 0..4 {
            lines.push(c.line(pts[i].0, pts[i].1));
            let cc = corners[i] + match i { 0 => v(-r, r), 1 => v(-r, -r), 2 => v(r, -r), _ => v(r, r) };
            let a0 = -FRAC_PI_2 + i as f64 * FRAC_PI_2;
            arcs.push(c.arc(cc, r, a0, a0 + FRAC_PI_2));
        }
        for i in 0..4 {
            c.coincident(&format!("{}.end", lines[i]), &format!("{}.start", arcs[i]));
            c.coincident(&format!("{}.end", arcs[i]), &format!("{}.start", lines[(i + 1) % 4]));
            c.pair("TANGENT", &lines[i], &arcs[i]);
            c.pair("TANGENT", &arcs[i], &lines[(i + 1) % 4]);
            c.hv(i % 2 == 0, &lines[i]);
        }
        for i in 1..4 {
            c.pair("EQUAL", &arcs[0], &arcs[i]);
        }
        c.length(&lines[0], w - 2.0 * r);
        c.radius(&arcs[0], r, false);
        last(c)
    }, 6.0);
    out
}

/// Writes the edit probes (LIVE_FUZZ_WRITE=probe-8): each case's `edit` =
/// the constraint and its new value, with ours after the editor's edit
/// (`scale_for_edit`, then the dimension edit's solve).
#[test]
#[ignore = "T2: live fuzz editor edit probes"]
fn edit_probe_matches() {
    let live: Option<Value> = std::fs::read_to_string(fixture("sketch-probe-8.live.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
    let cases: Vec<Value> = edit_probes().into_iter().map(|(name, mut c, id, value)| {
        let o = ours(&mut c);
        let cid = c.cons.iter().find(|(n, _)| *n == id).and_then(|(_, x)| *x).unwrap();
        c.sk.set_dimension_value(cid, value * MM).unwrap();
        c.sk.scale_for_edit(cid);
        let opts = c.sk.dimension_edit_options(cid);
        let rep = c.sk.solve_with(&opts);
        let cname = name.split(' ').next().unwrap().to_string();
        json!({"case": cname, "what": name, "constraints": c.spec, "onshape": {"entities": c.os_entities, "constraints": c.os_constraints}, "ours": o, "edit": {"constraint": id, "value_mm": value, "ours_solved": rep.is_solved(), "ours": ours_points(&c)}})
    }).collect();
    let b = json!({"units": "mm (Onshape JSON: metres, radians)", "plane": "Top", "cases": cases});
    if std::env::var("LIVE_FUZZ_WRITE").is_ok_and(|v| v == "probe-8") {
        std::fs::write(fixture("sketch-probe-8.json"), serde_json::to_string_pretty(&b).unwrap()).unwrap();
    }
    let Some(live) = live else { return };
    let (mut total, mut ok) = (0, 0);
    for case in b["cases"].as_array().unwrap() {
        let Some(after) = live["cases"][case["case"].as_str().unwrap()]["edit"]["after"].as_object() else { continue };
        total += 1;
        let d: Vec<String> = after.iter().filter(|(n, p)| {
            let o = &case["edit"]["ours"][n.as_str()];
            (o[0].as_f64().unwrap_or(f64::NAN) - p[0].as_f64().unwrap_or(0.0)).hypot(o[1].as_f64().unwrap_or(f64::NAN) - p[1].as_f64().unwrap_or(0.0)) >= 1e-3
        }).map(|(n, p)| format!("{n}: ours {} live {p}", case["edit"]["ours"][n.as_str()])).collect();
        if d.is_empty() {
            ok += 1;
        } else {
            println!("  {} ({}): {}", case["case"], case["what"], d.join("; "));
        }
    }
    println!("live edit probes: {total} answered, {ok} match");
}

/// Drag probes 9: everyday profiles with their dimensions, one point dragged
/// in the UI by (dx, dy) mm (after probes 7 on minimal sketches).
fn drag_probes9() -> Vec<(String, Case, String, DVec2)> {
    use std::f64::consts::FRAC_PI_2;
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, point: &str, by: DVec2, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c, point.to_string(), by));
    };
    let lbracket = |c: &mut Case, dims: usize| {
        let p = [v(0.0, 0.0), v(40.0, 0.0), v(40.0, 8.0), v(8.0, 8.0), v(8.0, 30.0), v(0.0, 30.0)];
        let l: Vec<String> = (0..6).map(|i| c.line(p[i], p[(i + 1) % 6])).collect();
        for i in 0..6 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 6]));
            c.hv(i % 2 == 0, &l[i]);
        }
        let all = [(0, 40.0), (5, 30.0), (1, 8.0), (4, 22.0)];
        for (i, mm) in all.iter().take(dims) {
            c.length(&l[*i], *mm);
        }
    };
    add("g1 L-bracket, all four lengths: its top-right corner (8,30) dragged by (4, 3)", "l4.end", v(4.0, 3.0), &|c| lbracket(c, 4));
    add("g2 L-bracket, only the bottom and the left side dimensioned: the inner corner (8,8) dragged by (4, 3)", "l3.end", v(4.0, 3.0), &|c| lbracket(c, 2));
    let slot = |c: &mut Case, dims: bool| {
        let l1 = c.line(v(0.0, -6.0), v(30.0, -6.0));
        let a2 = c.arc(v(30.0, 0.0), 6.0, -FRAC_PI_2, FRAC_PI_2);
        let l3 = c.line(v(30.0, 6.0), v(0.0, 6.0));
        let a4 = c.arc(v(0.0, 0.0), 6.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
        c.coincident(&format!("{l1}.end"), &format!("{a2}.start"));
        c.coincident(&format!("{a2}.end"), &format!("{l3}.start"));
        c.coincident(&format!("{l3}.end"), &format!("{a4}.start"));
        c.coincident(&format!("{a4}.end"), &format!("{l1}.start"));
        for (a, b) in [(&l1, &a2), (&a2, &l3), (&l3, &a4), (&a4, &l1)] {
            c.pair("TANGENT", a, b);
        }
        c.pair("EQUAL", &a2, &a4);
        c.hv(true, &l1);
        if dims {
            c.radius(&a2, 6.0, false);
            c.distance(&format!("{a4}.center"), &format!("{a2}.center"), 30.0);
        }
    };
    add("g3 slot with its radius and centre distance: the right arc's centre (30,0) dragged by (4, 3)", "a2.center", v(4.0, 3.0), &|c| slot(c, true));
    add("g4 the slot without dimensions: the top line's start (30,6) dragged by (4, 3)", "l3.start", v(4.0, 3.0), &|c| slot(c, false));
    add("g5 filleted rectangle (R4, bottom 32 dimensioned): the top-right arc's centre dragged by (3, 2)", "a4.center", v(3.0, 2.0), &|c| {
        let (o, w, h, r) = (v(10.0, 10.0), 40.0, 20.0, 4.0);
        let corners = [o + v(w, 0.0), o + v(w, h), o + v(0.0, h), o];
        let pts = [(o + v(r, 0.0), o + v(w - r, 0.0)), (o + v(w, r), o + v(w, h - r)), (o + v(w - r, h), o + v(r, h)), (o + v(0.0, h - r), o + v(0.0, r))];
        let mut lines = Vec::new();
        let mut arcs = Vec::new();
        for i in 0..4 {
            lines.push(c.line(pts[i].0, pts[i].1));
            let cc = corners[i] + match i { 0 => v(-r, r), 1 => v(-r, -r), 2 => v(r, -r), _ => v(r, r) };
            let a0 = -FRAC_PI_2 + i as f64 * FRAC_PI_2;
            arcs.push(c.arc(cc, r, a0, a0 + FRAC_PI_2));
        }
        for i in 0..4 {
            c.coincident(&format!("{}.end", lines[i]), &format!("{}.start", arcs[i]));
            c.coincident(&format!("{}.end", arcs[i]), &format!("{}.start", lines[(i + 1) % 4]));
            c.pair("TANGENT", &lines[i], &arcs[i]);
            c.pair("TANGENT", &arcs[i], &lines[(i + 1) % 4]);
            c.hv(i % 2 == 0, &lines[i]);
        }
        for i in 1..4 {
            c.pair("EQUAL", &arcs[0], &arcs[i]);
        }
        c.length(&lines[0], w - 2.0 * r);
        c.radius(&arcs[0], r, false);
    });
    add("g6 bolt circle (big Ø40, three Ø6 holes on a 14 mm radius): a hole's centre dragged by (3, 2)", "c2.center", v(3.0, 2.0), &|c| {
        let cb = c.circle(v(0.0, 0.0), 20.0);
        let holes: Vec<String> = (0..3).map(|i| c.circle(DVec2::from_angle(FRAC_PI_2 + i as f64 * 4.0 * FRAC_PI_2 / 3.0) * 14.0, 3.0)).collect();
        for hh in &holes[1..] {
            c.pair("EQUAL", &holes[0], hh);
        }
        c.radius(&cb, 20.0, true);
        c.radius(&holes[0], 3.0, true);
        for hh in &holes {
            c.distance(&format!("{cb}.center"), &format!("{hh}.center"), 14.0);
        }
    });
    out
}

/// Probes 14 (batches 14 / 15: s711 / s753 keep a trapezoid's top, s747 a C
/// channel's outer side): which side a point-to-line Distance in one loop
/// keeps, one change at a time.
fn probes14() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // Isosceles trapezoid: base 40, top 20, height 20 (top's start to the base, or `reverse`: base's start to the top).
    let trapezoid = |c: &mut Case, base: f64, top: f64, height: f64, reverse: bool| {
        let (b, t, h) = (40.0, 20.0, 20.0);
        let p = [v(0.0, 0.0), v(b, 0.0), v((b + t) / 2.0, h), v((b - t) / 2.0, h)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        c.hv(true, &l[0]);
        c.hv(true, &l[2]);
        c.pair("EQUAL", &l[1], &l[3]);
        c.length(&l[0], base);
        c.length(&l[2], top);
        if reverse {
            c.distance(&format!("{}.start", l[0]), &l[2], height);
        } else {
            c.distance(&format!("{}.start", l[2]), &l[0], height);
        }
    };
    add("q1 trapezoid, height (top's corner to the base) 20 -> 25", &|c| trapezoid(c, 40.0, 20.0, 25.0, false));
    add("q2 trapezoid, base 40 -> 34", &|c| trapezoid(c, 34.0, 20.0, 20.0, false));
    add("q3 trapezoid, top 20 -> 26", &|c| trapezoid(c, 40.0, 26.0, 20.0, false));
    add("q4 trapezoid, height (base's corner to the top) 20 -> 25", &|c| trapezoid(c, 40.0, 20.0, 25.0, true));
    // C channel: width 25, height 40, flange 5, web 4 (inner web's start to the outer side, or `reverse`: the outer side's start to the inner web).
    let channel = |c: &mut Case, height: f64, web: f64, reverse: bool| {
        let (w, h, tw, tf) = (25.0, 40.0, 4.0, 5.0);
        let p = [v(0.0, 0.0), v(w, 0.0), v(w, tf), v(tw, tf), v(tw, h - tf), v(w, h - tf), v(w, h), v(0.0, h)];
        let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
        for i in 0..8 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
            c.hv(i % 2 == 0, &l[i]);
        }
        c.pair("EQUAL", &l[1], &l[5]);
        c.length(&l[0], w);
        c.length(&l[7], height);
        c.length(&l[1], tf);
        if reverse {
            c.distance(&format!("{}.start", l[7]), &l[3], web);
        } else {
            c.distance(&format!("{}.start", l[3]), &l[7], web);
        }
    };
    add("q5 C channel, web (inner web's corner to the outer side) 4 -> 6", &|c| channel(c, 40.0, 6.0, false));
    add("q6 C channel, web (outer side's corner to the inner web) 4 -> 6", &|c| channel(c, 40.0, 6.0, true));
    add("q7 C channel, height 40 -> 48", &|c| channel(c, 48.0, 4.0, false));
    add("q8 H / V rectangle 30 x 20, height (top-left corner to the bottom) 20 -> 25", &|c| {
        let p = [v(0.0, 0.0), v(30.0, 0.0), v(30.0, 20.0), v(0.0, 20.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
            c.hv(i % 2 == 0, &l[i]);
        }
        c.length(&l[0], 30.0);
        c.distance(&format!("{}.start", l[3]), &l[0], 25.0);
    });
    out
}

/// Probes 15 (probes 14 q2 / q4: a trapezoid keeps its top, whichever way the
/// height's Distance runs): the upper line, the one drawn later or the
/// shorter one? Inverted trapezoids (the longer line on top) and ones drawn
/// top first.
fn probes15() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // Lower line `low` long, upper `up` long, 20 high; the loop drawn from the
    // lower line (or from the upper one, `top_first`); the height a Distance
    // from the upper line's corner to the lower line (or `reverse`).
    let trapezoid = |c: &mut Case, low: f64, up: f64, top_first: bool, reverse: bool, new_low: f64, height: f64| {
        let w = low.max(up);
        let p = [v((w - low) / 2.0, 0.0), v((w + low) / 2.0, 0.0), v((w + up) / 2.0, 20.0), v((w - up) / 2.0, 20.0)];
        let order: [usize; 4] = if top_first { [2, 3, 0, 1] } else { [0, 1, 2, 3] };
        let l: Vec<String> = order.iter().map(|&i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        let (lower, right, upper, left) = if top_first { (&l[2], &l[3], &l[0], &l[1]) } else { (&l[0], &l[1], &l[2], &l[3]) };
        c.hv(true, lower);
        c.hv(true, upper);
        c.pair("EQUAL", right, left);
        c.length(lower, new_low);
        c.length(upper, up);
        if reverse {
            c.distance(&format!("{lower}.start"), upper, height);
        } else {
            c.distance(&format!("{upper}.start"), lower, height);
        }
    };
    add("r1 inverted trapezoid (bottom 20, top 40), height (top's corner to the bottom) 20 -> 25", &|c| trapezoid(c, 20.0, 40.0, false, false, 20.0, 25.0));
    add("r2 inverted trapezoid, height (bottom's corner to the top) 20 -> 25", &|c| trapezoid(c, 20.0, 40.0, false, true, 20.0, 25.0));
    add("r3 inverted trapezoid, bottom 20 -> 26", &|c| trapezoid(c, 20.0, 40.0, false, false, 26.0, 20.0));
    add("r4 trapezoid (bottom 40, top 20) drawn top first, height (top's corner to the bottom) 20 -> 25", &|c| trapezoid(c, 40.0, 20.0, true, false, 40.0, 25.0));
    add("r5 trapezoid drawn top first, height (bottom's corner to the top) 20 -> 25", &|c| trapezoid(c, 40.0, 20.0, true, true, 40.0, 25.0));
    add("r6 trapezoid drawn top first, bottom 40 -> 34", &|c| trapezoid(c, 40.0, 20.0, true, false, 34.0, 20.0));
    out
}

/// Probes 16 (probes 14 q3 kept a trapezoid's top-left end as its top grew,
/// fuzz s829 / s713 the top's dimensioned right corner): at the origin or
/// away from it, the top growing or shrinking.
fn probes16() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // Base 40, top 20, 20 high, drawn from the base's left end at `o`; the
    // height a Distance from the top's start (right corner) to the base.
    let trapezoid = |c: &mut Case, o: DVec2, top: f64| {
        let p = [o, o + v(40.0, 0.0), o + v(30.0, 20.0), o + v(10.0, 20.0)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        c.hv(true, &l[0]);
        c.hv(true, &l[2]);
        c.pair("EQUAL", &l[1], &l[3]);
        c.length(&l[0], 40.0);
        c.length(&l[2], top);
        c.distance(&format!("{}.start", l[2]), &l[0], 20.0);
    };
    add("t1 trapezoid at the origin, top 20 -> 26 (as probes 14 q3)", &|c| trapezoid(c, v(0.0, 0.0), 26.0));
    add("t2 trapezoid at (13.7, 6.2), top 20 -> 26", &|c| trapezoid(c, v(13.7, 6.2), 26.0));
    add("t3 trapezoid at the origin, top 20 -> 16", &|c| trapezoid(c, v(0.0, 0.0), 16.0));
    add("t4 trapezoid at (13.7, 6.2), top 20 -> 16", &|c| trapezoid(c, v(13.7, 6.2), 16.0));
    out
}

/// Probes 17 (batch 17's misses): a T's stem width (s838 / s841 / s857 keep
/// the stem's dimensioned side, s784 the other), an L-bracket's rounded inner
/// corner (s835), a V with a circle in it (s845), s829's own trapezoid.
fn probes17() -> Vec<(String, Case)> {
    use std::f64::consts::PI;
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // T: flange 40 x 6 on a stem 10 wide, 20 high (as the fuzz kind).
    let t_profile = |c: &mut Case, sw: f64, t: f64, sh: f64, left_height: bool| {
        let (w0, t0, sw0, sh0) = (40.0, 6.0, 10.0, 20.0);
        let x0 = (w0 - sw0) / 2.0;
        let p = [v(x0, 0.0), v(x0 + sw0, 0.0), v(x0 + sw0, sh0), v(w0, sh0), v(w0, sh0 + t0), v(0.0, sh0 + t0), v(0.0, sh0), v(x0, sh0)];
        let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
        for i in 0..8 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
            c.hv(i % 2 == 0, &l[i]);
        }
        c.pair("EQUAL", &l[2], &l[6]);
        c.length(&l[4], w0);
        c.length(&l[3], t);
        c.length(&l[0], sw);
        c.length(if left_height { &l[7] } else { &l[1] }, sh);
    };
    add("u1 T, stem 10 -> 12 wide, its height dimensioned on the right", &|c| t_profile(c, 12.0, 6.0, 20.0, false));
    add("u2 T, stem 10 -> 8 wide, height on the right", &|c| t_profile(c, 8.0, 6.0, 20.0, false));
    add("u3 T, stem 10 -> 12 wide, height on the left", &|c| t_profile(c, 12.0, 6.0, 20.0, true));
    add("u4 T, stem 10 -> 12 wide and flange 6 -> 7 thick, height on the right", &|c| t_profile(c, 12.0, 7.0, 20.0, false));
    add("u5 T, stem 10 -> 12 wide and 20 -> 24 high (on the right)", &|c| t_profile(c, 12.0, 6.0, 24.0, false));
    // L-bracket 40 x 34, foot 6.7 thick, upright 6.4 thick, its inner corner rounded R4.
    let rounded_l = |c: &mut Case, r_new: f64, t1_new: f64| {
        let (w, h, t1, t2, r) = (40.0, 34.0, 6.7, 6.4, 4.0);
        let l1 = c.line(v(0.0, 0.0), v(w, 0.0));
        let l2 = c.line(v(w, 0.0), v(w, t1));
        let l3 = c.line(v(w, t1), v(t2 + r, t1));
        let a4 = c.arc(v(t2 + r, t1 + r), r, PI, 1.5 * PI);
        let l5 = c.line(v(t2, t1 + r), v(t2, h));
        let l6 = c.line(v(t2, h), v(0.0, h));
        let l7 = c.line(v(0.0, h), v(0.0, 0.0));
        for (a, b) in [(&l1, &l2), (&l2, &l3), (&l5, &l6), (&l6, &l7), (&l7, &l1)] {
            c.coincident(&format!("{a}.end"), &format!("{b}.start"));
        }
        c.coincident(&format!("{l3}.end"), &format!("{a4}.end"));
        c.coincident(&format!("{a4}.start"), &format!("{l5}.start"));
        c.pair("TANGENT", &l3, &a4);
        c.pair("TANGENT", &a4, &l5);
        for (x, hz) in [(&l1, true), (&l2, false), (&l3, true), (&l5, false), (&l6, true), (&l7, false)] {
            c.hv(hz, x);
        }
        c.length(&l1, w);
        c.length(&l7, h);
        c.length(&l2, t1_new);
        c.length(&l6, t2);
        c.radius(&a4, r_new, false);
    };
    add("v1 L-bracket with a rounded inner corner, R4 -> R5", &|c| rounded_l(c, 5.0, 6.7));
    add("v2 L-bracket with a rounded inner corner, foot 6.7 -> 6.25 thick", &|c| rounded_l(c, 4.0, 6.25));
    add("v3 L-bracket with a rounded inner corner, R4 -> R4.2 and foot 6.7 -> 6.25", &|c| rounded_l(c, 4.2, 6.25));
    // V: a Horizontal leg 50 and one at 72° 42, a circle R5.4 Tangent to both.
    let v_circle = |c: &mut Case, deg: f64, rad: f64, l2: f64| {
        let (th, r) = (72.0f64, 5.4);
        let a = c.line(v(0.0, 0.0), v(50.0, 0.0));
        let b = c.line(v(0.0, 0.0), DVec2::from_angle(th.to_radians()) * 42.0);
        c.coincident(&format!("{a}.start"), &format!("{b}.start"));
        c.hv(true, &a);
        let half = (th / 2.0).to_radians();
        let circle = c.circle(DVec2::from_angle(half) * (r / half.sin()), r);
        c.pair("TANGENT", &a, &circle);
        c.pair("TANGENT", &b, &circle);
        c.angle(&a, &b, deg);
        c.length(&a, 50.0);
        c.length(&b, l2);
        c.radius(&circle, rad, false);
    };
    add("w1 V with a circle, angle 72 -> 89 deg", &|c| v_circle(c, 89.0, 5.4, 42.0));
    add("w2 V with a circle, R5.4 -> R7", &|c| v_circle(c, 72.0, 7.0, 42.0));
    add("w3 V with a circle, the slanted leg 42 -> 48", &|c| v_circle(c, 72.0, 5.4, 48.0));
    // Fuzz s829's trapezoid (drawn top 21.731, dimensioned 19.698), as drawn,
    // moved, halved, and with half the change.
    let s829 = |c: &mut Case, at: DVec2, k: f64, top: f64| {
        let p = [v(-0.6, -9.42), v(48.14, -9.42), v(34.63, 14.76), v(12.9, 14.76)].map(|q| at + q * k);
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        c.hv(true, &l[0]);
        c.hv(true, &l[2]);
        c.pair("EQUAL", &l[1], &l[3]);
        c.length(&l[0], 48.74 * k);
        c.length(&l[2], top * k);
        c.distance(&format!("{}.start", l[2]), &l[0], 24.18 * k);
    };
    add("x1 s829's trapezoid as drawn, top 21.73 -> 19.70", &|c| s829(c, v(0.0, 0.0), 1.0, 19.7));
    add("x2 the same moved by (20, 20)", &|c| s829(c, v(20.0, 20.0), 1.0, 19.7));
    add("x3 the same at half size", &|c| s829(c, v(0.0, 0.0), 0.5, 19.7));
    add("x4 s829's trapezoid, top 21.73 -> 20.71 (half the change)", &|c| s829(c, v(0.0, 0.0), 1.0, 20.715));
    out
}

/// Probes 18 (probes 17's open ones): a V with a circle (w1: what moves its
/// corner), trapezoids between probes 16's 40/20/20 and s829's proportions,
/// s784's T with and without its neighbouring rectangle.
fn probes18() -> Vec<(String, Case)> {
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // V: a Horizontal leg 50, one at 72° 42; `circle`: 0 none, 1 Tangent to
    // both, 2 Tangent to the Horizontal leg only (its centre on the bisector);
    // `reverse`: the angle dimensioned from the slanted leg.
    let v_shape = |c: &mut Case, deg: f64, circle: u8, reverse: bool| {
        let (th, r) = (72.0f64, 5.4);
        let a = c.line(v(0.0, 0.0), v(50.0, 0.0));
        let b = c.line(v(0.0, 0.0), DVec2::from_angle(th.to_radians()) * 42.0);
        c.coincident(&format!("{a}.start"), &format!("{b}.start"));
        c.hv(true, &a);
        if circle > 0 {
            let half = (th / 2.0).to_radians();
            let k = c.circle(DVec2::from_angle(half) * (r / half.sin()), r);
            c.pair("TANGENT", &a, &k);
            if circle == 1 {
                c.pair("TANGENT", &b, &k);
            }
            c.radius(&k, r, false);
        }
        if reverse {
            c.angle(&b, &a, deg);
        } else {
            c.angle(&a, &b, deg);
        }
        c.length(&a, 50.0);
        c.length(&b, 42.0);
    };
    add("w4 V without a circle, angle 72 -> 89 deg", &|c| v_shape(c, 89.0, 0, false));
    add("w5 V with a circle Tangent to the Horizontal leg only, angle 72 -> 89 deg", &|c| v_shape(c, 89.0, 2, false));
    add("w6 V with a circle, angle 72 -> 89 deg, dimensioned from the slanted leg", &|c| v_shape(c, 89.0, 1, true));
    // Trapezoid: base `b`, top `t`, height `h` (drawn from the base's left
    // end at the origin), the top resized to `t2`; Distance from the top's
    // right corner to the base.
    let trapezoid = |c: &mut Case, b: f64, t: f64, h: f64, t2: f64| {
        let p = [v(0.0, 0.0), v(b, 0.0), v((b + t) / 2.0, h), v((b - t) / 2.0, h)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        c.hv(true, &l[0]);
        c.hv(true, &l[2]);
        c.pair("EQUAL", &l[1], &l[3]);
        c.length(&l[0], b);
        c.length(&l[2], t2);
        c.distance(&format!("{}.start", l[2]), &l[0], h);
    };
    add("y1 trapezoid 40 / 20, 24 high, top 20 -> 18", &|c| trapezoid(c, 40.0, 20.0, 24.0, 18.0));
    add("y2 trapezoid 48 / 20, 20 high, top 20 -> 18", &|c| trapezoid(c, 48.0, 20.0, 20.0, 18.0));
    add("y3 trapezoid 40 / 22, 20 high, top 22 -> 20", &|c| trapezoid(c, 40.0, 22.0, 20.0, 20.0));
    add("y4 trapezoid 48 / 22, 24 high, top 22 -> 20 (about s829's)", &|c| trapezoid(c, 48.0, 22.0, 24.0, 20.0));
    // Fuzz s784's T (stem 10.173 -> 11.905 wide, flange 5.379 -> 5.694 thick,
    // the stem's height on its right side) and its rectangle (width 30.783 ->
    // 27.951, or unchanged).
    let t784 = |c: &mut Case| {
        let p = [v(16.78, -0.81), v(26.95, -0.81), v(26.95, 26.74), v(43.66, 26.74), v(43.66, 32.11), v(0.06, 32.11), v(0.06, 26.74), v(16.78, 26.74)];
        let l: Vec<String> = (0..8).map(|i| c.line(p[i], p[(i + 1) % 8])).collect();
        for i in 0..8 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 8]));
            c.hv(i % 2 == 0, &l[i]);
        }
        c.pair("EQUAL", &l[2], &l[6]);
        c.length(&l[4], 43.598);
        c.length(&l[3], 5.694);
        c.length(&l[0], 11.905);
        c.length(&l[1], 27.549);
    };
    let rect784 = |c: &mut Case, w: f64| {
        let p = [v(70.16, 5.18), v(100.94, 5.18), v(100.94, 29.06), v(70.16, 29.06)];
        let l: Vec<String> = (0..4).map(|i| c.line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            c.coincident(&format!("{}.end", l[i]), &format!("{}.start", l[(i + 1) % 4]));
        }
        c.pair("PERPENDICULAR", &l[2], &l[3]);
        c.pair("PARALLEL", &l[0], &l[2]);
        c.pair("PARALLEL", &l[3], &l[1]);
        c.hv(true, &l[2]);
        c.length(&l[0], w);
    };
    add("z1 s784's T and its rectangle (narrowed), as fuzz s784", &|c| {
        t784(c);
        rect784(c, 27.951);
    });
    add("z2 s784's T alone", &|c| t784(c));
    add("z3 s784's T and its rectangle unchanged", &|c| {
        t784(c);
        rect784(c, 30.78);
    });
    out
}

/// Probes 19 (fuzz s830 / s893: a rounded-corner rectangle, wider and taller,
/// keeps its lower-left corner in live; ours places the top before the right
/// side and falls back): width, height and both, with one rounded corner and
/// with both top corners rounded.
fn probes19() -> Vec<(String, Case)> {
    use std::f64::consts::FRAC_PI_2;
    let v = DVec2::new;
    let mut out = Vec::new();
    let mut add = |name: &str, f: &dyn Fn(&mut Case)| {
        let mut c = Case::new();
        f(&mut c);
        out.push((name.to_string(), c));
    };
    // 34 x 24, R3.5 at the top right (and top left with `both`), as the fuzz
    // kinds; the bottom's and the left side's lengths and the radius.
    let rounded = |c: &mut Case, w2: f64, h2: f64, both: bool| {
        let (w, h, r) = (34.0, 24.0, 3.5);
        let l1 = c.line(v(0.0, 0.0), v(w, 0.0));
        let l2 = c.line(v(w, 0.0), v(w, h - r));
        let a3 = c.arc(v(w - r, h - r), r, 0.0, FRAC_PI_2);
        let top_end = if both { v(r, h) } else { v(0.0, h) };
        let l4 = c.line(v(w - r, h), top_end);
        let a5 = both.then(|| c.arc(v(r, h - r), r, FRAC_PI_2, 2.0 * FRAC_PI_2));
        let l6 = c.line(if both { v(0.0, h - r) } else { v(0.0, h) }, v(0.0, 0.0));
        c.coincident(&format!("{l1}.end"), &format!("{l2}.start"));
        c.coincident(&format!("{l2}.end"), &format!("{a3}.start"));
        c.coincident(&format!("{a3}.end"), &format!("{l4}.start"));
        match &a5 {
            Some(a5) => {
                c.coincident(&format!("{l4}.end"), &format!("{a5}.start"));
                c.coincident(&format!("{a5}.end"), &format!("{l6}.start"));
                c.pair("TANGENT", &l4, a5);
                c.pair("TANGENT", a5, &l6);
                c.pair("EQUAL", &a3, a5);
            }
            None => c.coincident(&format!("{l4}.end"), &format!("{l6}.start")),
        }
        c.coincident(&format!("{l6}.end"), &format!("{l1}.start"));
        c.pair("TANGENT", &l2, &a3);
        c.pair("TANGENT", &a3, &l4);
        c.hv(true, &l1);
        c.hv(false, &l2);
        c.hv(true, &l4);
        c.hv(false, &l6);
        c.length(&l1, w2);
        c.length(&l6, if both { h2 - r } else { h2 });
        c.radius(&a3, r, false);
    };
    add("rr1 one rounded corner, 34 -> 40 wide", &|c| rounded(c, 40.0, 24.0, false));
    add("rr2 one rounded corner, 24 -> 30 high", &|c| rounded(c, 34.0, 30.0, false));
    add("rr3 one rounded corner, 34 -> 40 wide and 24 -> 30 high (as s830)", &|c| rounded(c, 40.0, 30.0, false));
    add("rr4 both top corners rounded, 34 -> 40 wide", &|c| rounded(c, 40.0, 24.0, true));
    add("rr5 both top corners rounded, 24 -> 30 high", &|c| rounded(c, 34.0, 30.0, true));
    add("rr6 both top corners rounded, 34 -> 40 wide and 24 -> 30 high (as s893)", &|c| rounded(c, 40.0, 30.0, true));
    out
}

/// s228 left one constraint out at a time: which of its ties keeps the slot's bottom line when its arcs grow (live
/// keeps l1; the dimensioned slots s320 / s422 keep the top).
fn probes20() -> Vec<(String, Case)> {
    leave_one_out(&[228])
}

fn probe_batch(list: Vec<(String, Case)>) -> Value {
    let cases: Vec<Value> = list.into_iter().map(|(name, mut c)| {
        let ours = ours(&mut c);
        let id = name.split(' ').next().unwrap().to_string();
        json!({"case": id, "what": name, "constraints": c.spec, "onshape": {"entities": c.os_entities, "constraints": c.os_constraints}, "ours": ours})
    }).collect();
    json!({"units": "mm (Onshape JSON: metres, radians)", "plane": "Top", "cases": cases})
}

/// The least-change probes (`sketch-probe-N.json`, live's answers in
/// `sketch-probe-N.live.json`); written with LIVE_FUZZ_WRITE=probe-N.
#[test]
#[ignore = "T2: live fuzz least-change probes"]
fn probe_matches() {
    for (n, list) in [(1, probes()), (2, probes2()), (3, probes3()), (4, probes4()), (5, probes5()), (6, probes6()), (10, probes10()), (11, probes11()), (13, probes13()), (14, probes14()), (15, probes15()), (16, probes16()), (17, probes17()), (18, probes18()), (19, probes19()), (20, probes20())] {
        let b = probe_batch(list);
        let path = fixture(&format!("sketch-probe-{n}.json"));
        if std::env::var("LIVE_FUZZ_WRITE").is_ok_and(|v| v == format!("probe-{n}")) {
            std::fs::write(&path, serde_json::to_string_pretty(&b).unwrap()).unwrap();
        }
        let Ok(live) = std::fs::read_to_string(fixture(&format!("sketch-probe-{n}.live.json"))) else { continue };
        let live: Value = serde_json::from_str(&live).unwrap();
        let (mut total, mut ok) = (0, 0);
        for case in b["cases"].as_array().unwrap() {
            let Some(l) = live["cases"].get(case["case"].as_str().unwrap()) else { continue };
            total += 1;
            let d = differences(case, l);
            if d.is_empty() {
                ok += 1;
            } else {
                println!("  {} ({}): {}", case["case"], case["what"], d.join("; "));
            }
        }
        println!("live probes {n}: {total} answered, {ok} match");
    }
}

/// One generated case (FUZZ_SEED=<seed>; 101 on are rich) or probe
/// (FUZZ_PROBE=t1, or 14:q2) solved as live_matches does, its points printed as JSON.
#[test]
#[ignore = "T2: one live fuzz case"]
fn one_case() {
    let probe = std::env::var("FUZZ_PROBE").ok();
    // (FUZZ_PROBE=<set>:<name> where names repeat across sets, e.g. 14:q2.)
    let sets = || [(1, probes()), (2, probes2()), (3, probes3()), (4, probes4()), (5, probes5()), (6, probes6()), (10, probes10()), (11, probes11()), (13, probes13()), (14, probes14()), (15, probes15()), (16, probes16()), (17, probes17()), (18, probes18()), (19, probes19()), (20, probes20())];
    let Some(mut c) = probe.as_ref().and_then(|p| {
        let (set, name) = p.split_once(':').map_or((None, p.as_str()), |(s, n)| (s.parse::<u32>().ok(), n));
        sets().into_iter().filter(|(k, _)| set.is_none_or(|s| s == *k)).flat_map(|(_, l)| l).find(|(n, _)| n.split(' ').next() == Some(name)).map(|(_, c)| c)
    }).or_else(|| {
        let seed: u64 = std::env::var("FUZZ_SEED").ok()?.parse().ok()?;
        Some(generate(seed, seed > 100))
    }) else {
        return;
    };
    if std::env::var("CTRACE").is_ok() {
        eprintln!("CT names {:?}", c.curves.iter().map(|(n, id, _)| format!("{n}={id:?}")).collect::<Vec<_>>());
    }
    let o = ours(&mut c);
    eprintln!("{}", o["points"]);
    eprintln!("status {} conflicting {} redundant {} dof {}", o["status"], o["conflicting"], o["redundant"], o["dof"]);
}

/// Live fuzz s222 / s1057: an outline tied to the resized one only by Parallel / Perpendicular (or otherwise still
/// holding where it was) stays exactly there; ours moved it by up to 25 µm. T1: the fixtures' answers, no live.
#[test]
fn a_neighbour_that_still_fits_stays_put() {
    for (fixture_name, seed) in [("sketch-3.live.json", 222), ("sketch-22.live.json", 1057)] {
        let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture(fixture_name)).unwrap()).unwrap();
        let ours = batch(1, seed, true);
        let d = differences(&ours["cases"][0], &live["cases"][format!("s{seed}")]);
        assert!(d.is_empty(), "s{seed}: {}", d.join("; "));
    }
}

/// Where the whole chain has to be solved at once its lines still keep the directions they were drawn in (live fuzz s201:
/// a slot's sides only parallel to each other). T1: the fixture's answer, no live.
#[test]
fn lines_nothing_turns_keep_their_slant() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-3.live.json")).unwrap()).unwrap();
    let ours = batch(1, 201, true);
    let slant = |points: &Value, l: &str| {
        let at = |end: &str, i: usize| points[format!("{l}.{end}")][i].as_f64().unwrap();
        (at("end", 1) - at("start", 1)).atan2(at("end", 0) - at("start", 0))
    };
    for l in ["l3", "l5", "l6", "l8"] {
        let (mine, lives) = (slant(&ours["cases"][0]["ours"]["points"], l), slant(&live["cases"]["s201"]["points"], l));
        assert!((mine - lives).sin().abs() < 1e-5, "s201 {l}: {mine} is not live's {lives}");
    }
}

/// A quad turned by an Angle to a horizontal line that stays is placed from its first side's start, Equal sides
/// taking the second's length; the line's loop, held by its own Horizontal, shifts for a Distance instead of turning
/// (live probes 11 r226-k12 / k14 / k15, fuzz s226; ours was over defined or 50-120 mm off). Live's anchor drifts
/// 2.6 um, so within 10 um a point. T1: the fixtures' answers, no live.
#[test]
fn a_quad_turned_by_an_angle_keeps_its_anchor() {
    // The largest distance of a point both name (the spline's own points aren't among ours).
    let worst = |case: &Value, l: &Value| -> f64 {
        let at = |v: &Value, i: usize| v[i].as_f64().unwrap_or(f64::NAN);
        l["points"].as_object().unwrap().iter().map(|(n, p)| (at(&case["ours"]["points"][n], 0) - at(p, 0)).hypot(at(&case["ours"]["points"][n], 1) - at(p, 1))).filter(|d| !d.is_nan()).fold(0.0, f64::max)
    };
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-11.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes11());
    let picked: Vec<&Value> = b["cases"].as_array().unwrap().iter().filter(|c| ["r226-k12", "r226-k14", "r226-k15"].contains(&c["case"].as_str().unwrap())).collect();
    assert_eq!(picked.len(), 3);
    for case in picked {
        let d = worst(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d < 0.01, "{}: {d:.4} mm", case["case"]);
    }
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-3.live.json")).unwrap()).unwrap();
    let ours = batch(1, 226, true);
    let d = worst(&ours["cases"][0], &live["cases"]["s226"]);
    assert!(d < 0.01, "s226: {d:.4} mm");
}

/// A free slot whose arcs grow keeps the side with fewer Tangents (the first drawn on a tie) and grows away from it
/// (live probes 20: without a top Tangent the top stays; without its Radius nothing moves; fuzz s228); a rectangle
/// that only has to turn turns whole about its first side's start (k21); one that turns and resizes is placed from
/// its anchor, its last two sides closing it (k13 / k14 / k17 / k19). T1: the fixtures' answers, no live.
#[test]
fn a_growing_slot_keeps_its_less_tied_side() {
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-probe-20.live.json")).unwrap()).unwrap();
    let b = probe_batch(probes20());
    assert_eq!(b["cases"].as_array().unwrap().len(), 11);
    for case in b["cases"].as_array().unwrap() {
        let d = differences(case, &live["cases"][case["case"].as_str().unwrap()]);
        assert!(d.is_empty(), "{}: {}", case["case"], d.join("; "));
    }
    let live: Value = serde_json::from_str(&std::fs::read_to_string(fixture("sketch-3.live.json")).unwrap()).unwrap();
    let ours = batch(1, 228, true);
    let d = differences(&ours["cases"][0], &live["cases"]["s228"]);
    assert!(d.is_empty(), "s228: {}", d.join("; "));
}
