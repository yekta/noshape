//! T2: a seeded sweep of everyday Part Studio models shaped like a user's (or an agent's) work: sketches on part
//! faces and offset planes, extrudes that add, remove, intersect or make new parts (with a merge scope or without,
//! blind, up to next, up to a face, through all), part patterns, mirrors and moves with Booleans between them,
//! fillets and chamfers after (on a cut's edges too), shells, patterns of a cut and splits by a sketch's face, in
//! millimetres, inches and odd arithmetic. Faces, edges and parts are picked as a user
//! clicks them (the one nearest a random point), never by a list's order. Each seed's model is the same on every run;
//! one JSON line per seed (each step's status, part count and volumes, the parts' validity at the end) goes to
//! NOSHAPE_SWEEP_OUT, so a run with noshape's own Boolean and one with OCCT's (NOSHAPE_BOOL_RUST=0) compare
//! (tools/bool/sweep-compare.py).
//!
//! NOSHAPE_SWEEP_SEEDS=0..500 NOSHAPE_SWEEP_OUT=ours.jsonl cargo test -p noshape-ops --test all bool_sweep:: -- --ignored

use noshape_ops::registry;
use noshape_ops::{Ctx, OpError};
use serde_json::{Value, json};
use std::io::Write;

fn try_call(ctx: &mut Ctx, tool: &str, args: Value) -> Result<Value, OpError> {
    let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
    // (NOSHAPE_SWEEP_TRACE=1: every call, to rebuild a seed's model as a test.)
    if std::env::var_os("NOSHAPE_SWEEP_TRACE").is_some() {
        eprintln!("call {tool} {args}");
    }
    registry::run(ctx, op, &args).map(|o| o.value)
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// splitmix64: the same numbers for a seed on every platform.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

/// A length of about `mm` millimetres written as a user would: millimetres, inches, or a sum or fraction.
fn length(rng: &mut Rng, mm: f64) -> String {
    let mm = mm.max(0.3);
    let inch = mm / 25.4;
    match rng.below(6) {
        0 => format!("{} mm", (mm * 10.0).round() / 10.0),
        1 => format!("{} in", (inch * 1000.0).round() / 1000.0),
        2 => format!("{}/8 in", (inch * 8.0).round().max(1.0)),
        3 => format!("(0.1 + 0.2) * {} in", ((inch / 0.3 * 100.0).round() / 100.0).max(0.01)),
        4 => format!("25.4 / 3 * {} mm", ((mm * 3.0 / 25.4 * 10.0).round() / 10.0).max(0.1)),
        _ => format!("{} mm", (mm * 2.0).round() / 2.0),
    }
}

/// The solid parts, by volume and centroid (ids as the studio has them).
fn parts(ctx: &mut Ctx, check: bool) -> Vec<Value> {
    let mut ps: Vec<Value> = try_call(ctx, "query_parts", json!({ "check": check })).ok().and_then(|v| v["parts"].as_array().cloned()).unwrap_or_default();
    ps.retain(|p| p["volume"].is_number());
    let r = |x: &Value| (num(x) * 1000.0).round() as i64;
    ps.sort_by_key(|p| (r(&p["volume"]), r(&p["centroid"][0]), r(&p["centroid"][1]), r(&p["centroid"][2])));
    ps
}

struct Model<'a> {
    ctx: &'a mut Ctx,
    rng: Rng,
    steps: Vec<Value>,
    /// Where the entities picked for the next step are (their ids differ between the runs, their geometry must not).
    picks: Vec<String>,
    /// The last Remove that cut: what users fillet, shell, pattern and split next.
    last_cut: Option<String>,
}

impl Model<'_> {
    /// Adds a feature and records its status with the parts after it.
    fn feature(&mut self, what: &str, ty: &str, params: Value) -> Option<String> {
        let r = try_call(self.ctx, "feature_add", json!({ "type": ty, "params": params }));
        let made = r.as_ref().ok().filter(|v| v["feature_status"]["status"] == "Ok").and_then(|v| v["feature"].as_str()).map(str::to_string);
        let status = match &r {
            Ok(v) => {
                let s = &v["feature_status"];
                let st = s["status"].as_str().unwrap_or("?").to_string();
                if st == "Ok" { st } else { format!("{st}: {}", s["message"].as_str().unwrap_or("")) }
            }
            Err(e) => format!("refused: {}", e.message),
        };
        // (Why noshape's own Boolean declined this step's last Boolean, if it did: how much of the sweep it took.)
        let decline = noshape_kernel::last_rust_decline();
        let ps = parts(self.ctx, false);
        let vols: Vec<f64> = ps.iter().map(|p| (num(&p["volume"]) * 1000.0).round() / 1000.0).collect();
        // Each part's id and name (which piece of a split kept the part), and its faces / edges / vertices as shown.
        let names: Vec<String> = ps.iter().map(|p| format!("{} {}", p["id"].as_str().unwrap_or(""), p["name"].as_str().unwrap_or(""))).collect();
        let topology: Vec<String> = ps.iter().map(|p| format!("{}/{}/{}", p["faces"], p["edges"], p["vertices"])).collect();
        let centroids: Vec<Vec<f64>> = ps.iter().map(|p| (0..3).map(|i| (num(&p["centroid"][i]) * 100.0).round() / 100.0).collect()).collect();
        self.steps.push(json!({ "step": what, "type": ty, "params": params, "status": status, "parts": ps.len(), "volumes": vols, "centroids": centroids, "picks": std::mem::take(&mut self.picks), "names": names, "topology": topology, "decline": decline }));
        made
    }

    fn part_ids(&mut self) -> Vec<Value> {
        parts(self.ctx, false)
    }

    /// A point a user might click near: anywhere in the box about the parts (by their centroids and sizes).
    fn click(&mut self) -> [f64; 3] {
        let ps = parts(self.ctx, false);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &ps {
            let s = num(&p["volume"]).cbrt();
            for i in 0..3 {
                lo[i] = lo[i].min(num(&p["centroid"][i]) - s);
                hi[i] = hi[i].max(num(&p["centroid"][i]) + s);
            }
        }
        let mut at = [0.0; 3];
        for i in 0..3 {
            at[i] = if lo[i].is_finite() { lo[i] + (hi[i] - lo[i]) * self.rng.unit() } else { 0.0 };
        }
        at
    }

    /// The entity of query_entities `args` (its `key` list) nearest a clicked point, as a user picks: by where it is,
    /// never by a list's order, so the two Booleans' runs pick alike while their shapes agree.
    fn nearest(&mut self, args: Value, key: &str) -> Option<Value> {
        let at = self.click();
        let mut args = args;
        args["near"] = json!(at);
        args["limit"] = json!(1);
        let v = try_call(self.ctx, "query_entities", args).ok()?[key].as_array()?.first()?.clone();
        self.noted(&v);
        Some(v)
    }

    /// The part nearest a clicked point (the part of the face nearest it).
    fn nearest_part(&mut self) -> Option<Value> {
        let f = self.nearest(json!({ "kind": "faces" }), "faces")?;
        Some(f["part"].clone())
    }

    /// An entity's (or part's) id, its place noted among the next step's picks.
    fn noted(&mut self, v: &Value) -> Value {
        let c = if v["centroid"].is_array() { &v["centroid"] } else { &v["midpoint"] };
        let r = |x: &Value| format!("{:.2}", (num(x) * 100.0).round() / 100.0 + 0.0);
        let size = ["volume", "area", "length"].iter().map(|k| &v[*k]).find(|x| x.is_number()).map(r).unwrap_or_default();
        self.picks.push(format!("{} {} {} {}", r(&c[0]), r(&c[1]), r(&c[2]), size));
        v["id"].clone()
    }

    /// A sketch on `plane` with a rectangle or circle about sketch point `at`, `size` across; its first region.
    fn profile(&mut self, plane: Value, at: [f64; 2], size: f64) -> Option<String> {
        let sk = try_call(self.ctx, "sketch_create", json!({ "plane": plane })).ok()?["sketch"].as_str()?.to_string();
        self.profile_in(sk, at, size)
    }

    fn profile_in(&mut self, sk: String, at: [f64; 2], size: f64) -> Option<String> {
        let (w, h) = (size * (0.4 + 0.6 * self.rng.unit()), size * (0.4 + 0.6 * self.rng.unit()));
        let r = |x: f64| (x * 100.0).round() / 100.0;
        let draw = if self.rng.chance(0.6) {
            json!({ "sketch": sk, "tool": "corner_rectangle", "points": [[r(at[0] - w / 2.0), r(at[1] - h / 2.0)], [r(at[0] + w / 2.0), r(at[1] + h / 2.0)]] })
        } else {
            json!({ "sketch": sk, "tool": "circle", "points": [[r(at[0]), r(at[1])], [r(at[0] + w / 2.0), r(at[1])]] })
        };
        try_call(self.ctx, "sketch_draw", draw).ok()?;
        let regions = try_call(self.ctx, "sketch_get", json!({ "sketch": sk })).ok()?["regions"].as_array()?.clone();
        // (The region a click at the drawn shape's centre picks: the smallest about that point.)
        let holds = |g: &&Value| (0..2).all(|i| num(&g["bounds"]["min"][i]) <= at[i] && at[i] <= num(&g["bounds"]["max"][i]));
        let region = regions.iter().filter(holds).min_by(|a, b| num(&a["area"]).total_cmp(&num(&b["area"])))?;
        self.picks.push(format!("region of {} area {:.2}", regions.len(), num(&region["area"])));
        region["id"].as_str().map(str::to_string)
    }

    /// An extrude of `region` with a random operation, end and merge scope.
    fn extrude(&mut self, what: &str, region: String, size: f64) {
        let op = *self.rng.pick(&["ADD", "ADD", "REMOVE", "REMOVE", "INTERSECT", "NEW"]);
        let mut p = json!({ "entities": [region], "operationType": op });
        match self.rng.below(5) {
            0 | 1 => {
                let d = size * (0.2 + self.rng.unit());
                p["depth"] = json!(length(&mut self.rng, d));
            }
            2 => p["endBound"] = json!("UP_TO_NEXT"),
            3 => {
                p["endBound"] = json!("THROUGH_ALL");
                if self.rng.chance(0.3) {
                    p["symmetric"] = json!(true);
                }
            }
            _ => {
                match self.nearest(json!({ "kind": "faces", "surface": "plane" }), "faces") {
                    None => p["depth"] = json!(length(&mut self.rng, size)),
                    Some(f) => {
                        p["endBound"] = json!("UP_TO_SURFACE");
                        p["endBoundEntityFace"] = json!([f["id"]]);
                    }
                }
            }
        }
        if self.rng.chance(0.15) {
            p["oppositeDirection"] = json!(true);
        }
        // A merge scope of one or two parts, else Merge with all (the scope is required otherwise, as in Onshape).
        if op != "NEW" {
            let n = self.part_ids().len();
            if n > 0 && self.rng.chance(0.4) {
                let k = 1 + self.rng.below(n.min(2));
                let mut scope: Vec<Value> = Vec::new();
                for _ in 0..k {
                    if let Some(part) = self.nearest_part()
                        && !scope.contains(&part)
                    {
                        scope.push(part);
                    }
                }
                p["booleanScope"] = json!(scope);
            } else {
                p["defaultScope"] = json!(true);
            }
        }
        let cut = op == "REMOVE";
        if let Some(f) = self.feature(what, "extrude", p)
            && cut
        {
            self.last_cut = Some(f);
        }
    }

    /// A sketch on one of the parts' planar faces, a shape about its centroid (off it sometimes), extruded.
    fn on_face(&mut self) {
        let Some(f) = self.nearest(json!({ "kind": "faces", "surface": "plane" }), "faces") else { return };
        let Ok(sk) = try_call(self.ctx, "sketch_create", json!({ "plane": f["id"] })) else { return };
        let fr = &sk["frame"];
        // (The frame a face gives its sketch: the drawn shape turns with its x direction.)
        let r = |x: &Value| format!("{:.3}", (num(x) * 1000.0).round() / 1000.0 + 0.0);
        self.picks.push(format!("frame {} {} {} x {} {} {}", r(&fr["origin"][0]), r(&fr["origin"][1]), r(&fr["origin"][2]), r(&fr["x"][0]), r(&fr["x"][1]), r(&fr["x"][2])));
        let c = [num(&f["centroid"][0]), num(&f["centroid"][1]), num(&f["centroid"][2])];
        let o = [num(&fr["origin"][0]), num(&fr["origin"][1]), num(&fr["origin"][2])];
        let d = [c[0] - o[0], c[1] - o[1], c[2] - o[2]];
        let dot = |a: &Value| d[0] * num(&a[0]) + d[1] * num(&a[1]) + d[2] * num(&a[2]);
        let size = num(&f["area"]).sqrt().max(2.0);
        let off = if self.rng.chance(0.3) { size * (self.rng.unit() - 0.5) } else { 0.0 };
        let at = [dot(&fr["x"]) + off, dot(&fr["y"]) + off * 0.5];
        let Some(sk) = sk["sketch"].as_str().map(str::to_string) else { return };
        let across = size * (0.3 + 0.6 * self.rng.unit());
        let Some(region) = self.profile_in(sk, at, across) else { return };
        self.extrude("on face", region, size);
    }

    /// A plane offset from a default plane (or a part's face) by a written length, a shape on it, extruded.
    fn on_offset_plane(&mut self) {
        let base = self.rng.pick(&["plane:top", "plane:front", "plane:right"]).to_string();
        let ps = parts(self.ctx, false);
        let span = ps.iter().map(|p| num(&p["volume"]).cbrt()).fold(20.0, f64::max);
        let dist = span * (self.rng.unit() - 0.2);
        let mut p = json!({ "entities": [base], "cplaneType": "OFFSET", "offset": length(&mut self.rng, dist.abs().max(0.5)) });
        if dist < 0.0 {
            p["oppositeDirection"] = json!(true);
        }
        let Ok(r) = try_call(self.ctx, "feature_add", json!({ "type": "cPlane", "params": p })) else { return };
        let plane = r["name"].clone();
        let at = [span * (self.rng.unit() - 0.5), span * (self.rng.unit() - 0.5)];
        let across = span * (0.3 + 0.5 * self.rng.unit());
        let Some(region) = self.profile(plane, at, across) else { return };
        self.extrude("on offset plane", region, span);
    }

    fn pattern_mirror_move(&mut self) {
        let Some(part) = self.nearest_part() else { return };
        let span = parts(self.ctx, false).iter().map(|p| num(&p["volume"]).cbrt()).fold(10.0, f64::max);
        let dir = self.rng.pick(&["plane:right", "plane:front", "plane:top"]).to_string();
        match self.rng.below(3) {
            0 => {
                let d = span * (0.3 + 0.9 * self.rng.unit());
                let p = json!({ "patternType": "PART", "entities": [part], "directionOne": [dir], "distance": length(&mut self.rng, d), "instanceCount": 2 + self.rng.below(3) });
                self.feature("pattern", "linearPattern", p);
            }
            1 => {
                let face = if self.rng.chance(0.5) { None } else { self.nearest(json!({ "kind": "faces", "surface": "plane" }), "faces") };
                let plane = face.map_or(json!(dir), |f| f["id"].clone());
                self.feature("mirror", "mirror", json!({ "patternType": "PART", "entities": [part], "mirrorPlane": [plane] }));
            }
            _ => {
                let mut l = |s: f64| length(&mut self.rng, s);
                let (dx, dy, dz) = (l(span * 0.5), l(span * 0.3), l(span * 0.2));
                let copy = self.rng.chance(0.6);
                self.feature("move", "transform", json!({ "entities": [part], "transformType": "TRANSLATION_3D", "dx": dx, "dy": dy, "dz": dz, "makeCopy": copy }));
            }
        }
    }

    fn boolean(&mut self) {
        if self.part_ids().len() < 2 {
            return;
        }
        let Some(a) = self.nearest_part() else { return };
        let Some(b) = (0..4).filter_map(|_| self.nearest_part()).find(|b| *b != a) else { return };
        let op = *self.rng.pick(&["UNION", "UNION", "SUBTRACTION", "INTERSECTION"]);
        let mut p = json!({ "operationType": op, "tools": [a] });
        if op == "SUBTRACTION" {
            p["targets"] = json!([b]);
            p["keepTools"] = json!(self.rng.chance(0.3));
        } else {
            p["tools"] = json!([a, b]);
        }
        self.feature("boolean", "booleanBodies", p);
    }

    /// Shell: one or two clicked faces of a part removed (sometimes a face of the last cut), or the part hollowed.
    fn shell(&mut self) {
        let Some(part) = self.nearest_part() else { return };
        let span = parts(self.ctx, false).iter().find(|p| p["id"] == part).map_or(10.0, |p| num(&p["volume"]).cbrt());
        let k = 0.02 + 0.1 * self.rng.unit();
        let t = length(&mut self.rng, (span * k).max(0.3));
        let mut p = json!({ "thickness": t });
        if self.rng.chance(0.2) {
            p["isHollow"] = json!(true);
            p["parts"] = json!([part]);
        } else {
            let mut q = json!({ "kind": "faces", "part": part });
            if let Some(c) = self.last_cut.clone().filter(|_| self.rng.chance(0.5)) {
                q["created_by"] = json!(c);
            }
            let mut faces: Vec<Value> = Vec::new();
            for _ in 0..1 + self.rng.below(2) {
                if let Some(f) = self.nearest(q.clone(), "faces")
                    && !faces.contains(&f["id"])
                {
                    faces.push(f["id"].clone());
                }
            }
            if faces.is_empty() {
                return;
            }
            p["entities"] = json!(faces);
        }
        if self.rng.chance(0.3) {
            p["oppositeDirection"] = json!(true);
        }
        self.feature("shell", "shell", p);
    }

    /// A feature pattern (linear, or a mirror across a default plane or a clicked face) of the last cut.
    fn pattern_cut(&mut self) {
        let Some(cut) = self.last_cut.clone() else { return };
        let span = parts(self.ctx, false).iter().map(|p| num(&p["volume"]).cbrt()).fold(10.0, f64::max);
        let dir = self.rng.pick(&["plane:right", "plane:front", "plane:top"]).to_string();
        if self.rng.chance(0.7) {
            // (Spaced within the part, as users pattern holes along it: wider, 3 of 4 instances fell off it.)
            let d = span * (0.05 + 0.25 * self.rng.unit());
            let p = json!({ "patternType": "FEATURE", "instanceFunction": [format!("feature:{cut}")], "directionOne": [dir], "distance": length(&mut self.rng, d), "instanceCount": 2 + self.rng.below(2) });
            self.feature("pattern cut", "linearPattern", p);
        } else {
            let face = if self.rng.chance(0.5) { None } else { self.nearest(json!({ "kind": "faces", "surface": "plane" }), "faces") };
            let plane = face.map_or(json!(dir), |f| f["id"].clone());
            self.feature("mirror cut", "mirror", json!({ "patternType": "FEATURE", "instanceFunction": [format!("feature:{cut}")], "mirrorPlane": [plane] }));
        }
    }

    /// Split a clicked part by a sketch's face drawn on an offset plane through the parts.
    fn split(&mut self) {
        let Some(part) = self.nearest_part() else { return };
        let base = self.rng.pick(&["plane:top", "plane:front", "plane:right"]).to_string();
        let c = self.click();
        // (The plane's offset and the shape's centre in its sketch: the click's, as Front looks along +y.)
        let (at, on) = match base.as_str() { "plane:top" => (c[2], [c[0], c[1]]), "plane:front" => (-c[1], [c[0], c[2]]), _ => (c[0], [c[1], c[2]]) };
        let span = parts(self.ctx, false).iter().map(|p| num(&p["volume"]).cbrt()).fold(20.0, f64::max);
        let mut p = json!({ "entities": [base], "cplaneType": "OFFSET", "offset": length(&mut self.rng, at.abs().max(0.5)) });
        if at < 0.0 {
            p["oppositeDirection"] = json!(true);
        }
        let Ok(r) = try_call(self.ctx, "feature_add", json!({ "type": "cPlane", "params": p })) else { return };
        let plane = r["name"].clone();
        let across = span * (0.5 + 1.5 * self.rng.unit());
        let Some(region) = self.profile(plane, on, across) else { return };
        let mut p = json!({ "splitType": "PART", "targets": [part], "tool": [region] });
        if self.rng.chance(0.3) {
            p["useTrimmed"] = json!(true);
        }
        if self.rng.chance(0.2) {
            p["keepBothSides"] = json!(false);
        }
        self.feature("split", "splitPart", p);
    }

    fn fillet_chamfer(&mut self) {
        let Some(part) = self.nearest_part() else { return };
        // (Up to four clicks near edges of the part; the size from the shortest picked, as a user sizes to the edges.)
        let n = 1 + self.rng.below(4);
        let mut picked: Vec<Value> = Vec::new();
        let mut shortest = f64::INFINITY;
        let mut q = json!({ "kind": "edges", "part": part });
        if let Some(c) = self.last_cut.clone().filter(|_| self.rng.chance(0.6)) {
            q["created_by"] = json!(c);
        }
        for _ in 0..n {
            let Some(e) = self.nearest(q.clone(), "edges") else { continue };
            if !picked.contains(&e["id"]) {
                picked.push(e["id"].clone());
                shortest = shortest.min(num(&e["length"]));
            }
        }
        if picked.is_empty() || !shortest.is_finite() {
            return;
        }
        let s = (shortest.min(20.0) * (0.05 + 0.3 * self.rng.unit())).max(0.2);
        if self.rng.chance(0.6) {
            let r = length(&mut self.rng, s);
            self.feature("fillet", "fillet", json!({ "entities": picked, "radius": r }));
        } else {
            let w = length(&mut self.rng, s);
            self.feature("chamfer", "chamfer", json!({ "entities": picked, "width": w }));
        }
    }
}

fn one(seed: u64, dir: &std::path::Path) -> Value {
    let mut ctx = Ctx::new();
    let path = dir.join(format!("sweep-{seed}"));
    let _ = std::fs::remove_file(format!("{}.noshape", path.display()));
    if let Err(e) = try_call(&mut ctx, "document_create", json!({ "path": path.to_str().unwrap() })) {
        return json!({ "seed": seed, "error": e.message });
    }
    let mut m = Model { ctx: &mut ctx, rng: Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ 0x5eed), steps: Vec::new(), picks: Vec::new(), last_cut: None };
    // The base block (or disc) on a default plane.
    let base = m.rng.pick(&["plane:top", "plane:front", "plane:right"]).to_string();
    let size = 20.0 + 60.0 * m.rng.unit();
    if let Some(region) = m.profile(json!(base), [0.0, 0.0], size) {
        let d = size * (0.2 + 0.6 * m.rng.unit());
        let d = length(&mut m.rng, d);
        m.feature("base", "extrude", json!({ "entities": [region], "depth": d }));
    }
    let steps = 3 + m.rng.below(6);
    for _ in 0..steps {
        match m.rng.below(14) {
            0..=3 => m.on_face(),
            4 | 5 => m.on_offset_plane(),
            6 => m.pattern_mirror_move(),
            7 => m.boolean(),
            8..=10 => m.fillet_chamfer(),
            11 => m.shell(),
            12 => m.pattern_cut(),
            _ => m.split(),
        }
    }
    let end: Vec<Value> = parts(m.ctx, true).iter().map(|p| json!({ "volume": (num(&p["volume"]) * 1000.0).round() / 1000.0, "valid": p["valid"] })).collect();
    let steps = std::mem::take(&mut m.steps);
    let _ = std::fs::remove_file(format!("{}.noshape", path.display()));
    json!({ "seed": seed, "steps": steps, "end": end })
}

/// Sweep seed 30's Chamfer, 0.5 mm of the 190° arc of a D-shaped end (R 0.53, its chord 0.05 mm from the axis): live's cone
/// runs on round the axis and leaves the end a disc of R 0.03, 5 faces, 0.263121 mm³ (live/bool/seed30-chamfer-1209).
/// OCCT's chamfer stopped at the arc's ends: 7 faces, two of them end faces, or a B-spline patch in the other face order.
#[test]
fn sweep_seed_30_chamfer_runs_its_cone_round() {
    let dir = std::env::temp_dir().join(format!("noshape-sweep-30-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = one(30, &dir);
    let _ = std::fs::remove_dir(&dir);
    let chamfer = out["steps"].as_array().unwrap().iter().find(|s| s["type"] == "chamfer").expect("a Chamfer step");
    assert_eq!(chamfer["status"], "Ok", "{chamfer}");
    let faces: usize = chamfer["topology"][0].as_str().unwrap().split('/').next().unwrap().parse().unwrap();
    assert_eq!(faces, 5, "{chamfer}");
    assert!((chamfer["volumes"][0].as_f64().unwrap() - 0.263121).abs() < 0.001, "{chamfer}");
}

#[test]
#[ignore = "T2: thousands of generated models; run with NOSHAPE_SWEEP_SEEDS and NOSHAPE_SWEEP_OUT"]
fn sweep() {
    let seeds = std::env::var("NOSHAPE_SWEEP_SEEDS").unwrap_or_else(|_| "0..20".into());
    let (a, b) = seeds.split_once("..").expect("NOSHAPE_SWEEP_SEEDS=a..b");
    let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
    let out = std::env::var("NOSHAPE_SWEEP_OUT").unwrap_or_else(|_| "bool-sweep.jsonl".into());
    let dir = std::env::temp_dir().join(format!("noshape-bool-sweep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&out).unwrap();
    for seed in a..b {
        let t = std::time::Instant::now();
        let mut line = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(seed, &dir))).unwrap_or_else(|_| json!({ "seed": seed, "error": "panicked" }));
        line["ms"] = json!(t.elapsed().as_millis() as u64);
        writeln!(f, "{line}").unwrap();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Sweep seed 2732's Shell (1.3 mm from one flat face of a disc with a slot cut through it): its outer wall one face,
/// as live has it. Our Boolean's union of the slabs left the wall's pieces on three frames of its cylinder, which unify
/// kept apart (27 faces). Live has 13 (live/bool/shell-2732-1209), its inner wall one face up to the slot: the filler
/// along the slot's edge ran on along the cylinder's tangent and left a flat strip there (14 faces, 0.008 mm3 short).
#[test]
fn sweep_seed_2732_shell_keeps_its_outer_wall_whole() {
    let dir = std::env::temp_dir().join(format!("noshape-sweep-2732-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = one(2732, &dir);
    let _ = std::fs::remove_dir(&dir);
    let shell = out["steps"].as_array().unwrap().iter().find(|s| s["type"] == "shell").expect("a Shell step");
    assert_eq!(shell["status"], "Ok", "{shell}");
    let faces: usize = shell["topology"][0].as_str().unwrap().split('/').next().unwrap().parse().unwrap();
    assert_eq!(faces, 13, "{shell}");
    let v = shell["volumes"][0].as_f64().unwrap();
    assert!((v - 3757.4686).abs() < 0.004, "{shell}");
}

/// Sweep seed 1223's second Shell (0.85 mm from a side and the boss's whole wall of the first Shell's result): live
/// keeps the wall whole. The first Shell's 0.38 mm merged vertex once made this one's slab fuse fail.
#[test]
fn sweep_seed_1223_second_shell_hollows_the_part() {
    let dir = std::env::temp_dir().join(format!("noshape-sweep-1223-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = one(1223, &dir);
    let _ = std::fs::remove_dir(&dir);
    let shell = out["steps"].as_array().unwrap().iter().filter(|s| s["type"] == "shell").last().expect("a Shell step");
    assert_eq!(shell["status"], "Ok", "{shell}");
    // Live 1814.3143 mm³, 23 faces (live/bool/shell-1223-1209 (c)).
    let v = shell["volumes"][0].as_f64().unwrap();
    assert!((v - 1814.3143).abs() < 0.05, "{shell}");
    assert!(shell["topology"][0].as_str().unwrap().starts_with("23/"), "{shell}");
}
