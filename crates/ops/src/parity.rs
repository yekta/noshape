//! The model parity suite's translator (docs/PARITY-SUITES.md §1): an
//! Onshape Part Studio's feature list (`GET …/features` JSON) rebuilt in a
//! noshape document through the ops registry, the CLI's path, one feature at
//! a time. A test tool, not a user feature. What it can't translate it
//! reports per feature with the reason.
//!
//! Queries name Onshape's own entities (`deterministicIds`), which mean
//! nothing here: each is matched by geometry, from the bodydetails live.jsonl
//! carries or `refs.jsonl`, else read from the query itself: default planes
//! and the Origin, a sketch's regions and entities, and Onshape's names for
//! what an Extrude or Revolve made (packed `qCompressed` queries decoded with
//! the FeatureScript host's unpacker). Units follow the document's.

use crate::{Ctx, registry};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::path::Path;

/// How a translated selection names an in-feature mate connector until its feature is added.
const SUB_FEATURE: &str = "subfeature:";
/// An in-feature construction point (cPoint sub-feature) in a translated selection, replaced by `{"point": …}`.
const SUB_POINT: &str = "subpoint:";

/// A sketch entity live made with Use (PROJECTED): our model reference for it, the shape to draw instead, live's
/// ends (a curve) or place (a point).
struct Use {
    eid: String,
    reference: String,
    /// Live's Intersection (INTERSECTED): the curve where `reference`, a face, crosses the sketch plane.
    intersect: bool,
    shape: Value,
    ends: Option<[[f64; 2]; 2]>,
    point: Option<[f64; 2]>,
    /// Live's used edge's ends or vertex as it evaluated them before the sketch (refs.jsonl, world metres): the stored
    /// entity can be stale (c2-sm-rocker-enclosure-sm's Sketch 2: stored 0.725 mm off its face's edges).
    live: Option<LiveUse>,
}

#[derive(Clone, Copy)]
enum LiveUse {
    /// An edge's ends and its box.
    Ends([[f64; 3]; 2], Option<[[f64; 3]; 2]>),
    Point([f64; 3]),
}

/// One referenced entity as live evaluated it (`refs.jsonl`), SI units.
#[derive(Clone, Debug, Default)]
pub struct LiveRef {
    pub kind: String,
    pub point: Option<[f64; 3]>,
    pub normal: Option<[f64; 3]>,
    pub direction: Option<[f64; 3]>,
    pub measure: Option<f64>,
    /// Surface or curve type in our query_entities words ("plane", "line"…).
    pub geometry: Option<String>,
    /// A body's box (min, max).
    pub bbox: Option<[[f64; 3]; 2]>,
    /// Of a sketch's wire body or regions (live's `"type": "SKETCH"` bodies): a query's text, when there, places it
    /// better (the sketch entity it names), so it goes first.
    pub sketch: bool,
    /// The live part a face, edge or vertex is on (two parts can have one there: cf-fill-pattern's sheet metal
    /// part and the solid both have the hole its Fill pattern patterns).
    pub body: Option<String>,
    /// The feature parameters live evaluated it for (refs.jsonl `parameter`, or `parameters` when two of the feature's
    /// queries name it: Delete part's entities and nonCompositeEntities): a query live's fetch gave no ids for (Flange
    /// 6's edges in c2-sm-louver) is these.
    pub parameters: Vec<String>,
    /// Its point is its plane's origin (live's evPlane, refs.jsonl `origin`), not a point on the face.
    pub plane_origin: bool,
    /// Of live's sketch bodies file (`sketches.json`, live 2267): a sketch region as its sketch made it (a per-feature
    /// line's may be a piece a later feature imprinted).
    pub sketch_file: bool,
    /// Live's sketch feature whose region it is (the sketch bodies file).
    pub sketch_of: Option<String>,
    /// Which of its parameter's queries live evaluated to it (refs.jsonl `query`).
    pub query: Option<usize>,
    /// The sketch constraints and their parameters live evaluated it for (refs.jsonl `constraintId`, `parameter`): a
    /// constraint's model query live's fetch gave no ids for (c2-hunting-knife's co-edge queries) is these.
    pub constraints: Vec<(String, String)>,
    /// Live's sketch makes it itself (refs.jsonl `method`: "the sketch creates it itself"): what an orphaned Use's ids
    /// name once its model geometry is gone, the Use's own point (bracket03-mattie's Sketch 2).
    pub self_made: bool,
    /// An edge's ends (refs.jsonl `start`, `end`).
    pub ends: Option<[[f64; 3]; 2]>,
    /// A circular edge's centre (refs.jsonl `center`).
    pub center: Option<[f64; 3]>,
    /// A body live's per-feature line calls a sheet ("Surface") where refs.jsonl doesn't say (asm-robot-relations
    /// 0c3466's six imported sheets): only [`Translator::sheet_as_faces`] reads it, not the body's own resolution.
    pub sheet: bool,
    /// A body's name in live's line at that index (its `parts`), to tell bodies in one box apart.
    pub name: Option<String>,
    /// The feature live's query for it was `qCreatedBy(makeId("F…"))` of (refs.jsonl `method`): a Plane feature's
    /// plane, which has no part face there (asm-scissor-lift 264eb3's Extrude 2 up to Plane 1, its mid-plane).
    pub created_by: Option<String>,
}

/// What became of one Onshape feature.
#[derive(Clone, Debug, Default)]
pub struct Step {
    pub index: usize,
    pub name: String,
    pub feature_type: String,
    /// Our feature id, when one was made.
    pub ours: Option<String>,
    /// Our regeneration status of it ("Ok", "Error", …) and its message.
    pub status: Option<String>,
    pub message: Option<String>,
    /// Things not translated, each with its reason.
    pub problems: Vec<String>,
    /// A custom feature (Onshape's `namespace` names its Feature Studio).
    pub custom: bool,
    /// A sketch whose frame (origin, x, normal) isn't live's.
    pub frame: Option<String>,
    /// Suppressed in the default configuration (after it was added: `status` is the add's).
    pub suppressed: bool,
}

/// Whether a feature's parameter is shown under its translated choices (an Extrude's up-to face isn't under Through
/// all: one live can't resolve there either names nothing, c2-config-parts-pulleys' Extrude 2).
fn shown(ty: &str, params: &Map<String, Value>, id: &str) -> bool {
    use noshape_model::params::{ParamKind, ParamValue};
    let Some(ft) = noshape_model::features::get(ty) else { return true };
    let Some(spec) = ft.params.iter().find(|s| s.id == id) else { return true };
    let mut values = noshape_model::partstudio::PartStudio::new().new_feature(ty, &Default::default()).map(|f| f.params).unwrap_or_default();
    for s in &ft.params {
        match (&s.kind, params.get(s.id)) {
            (ParamKind::Enum { .. }, Some(Value::String(v))) => values.set(s.id, ParamValue::Enum(v.clone())),
            (ParamKind::Bool { .. }, Some(Value::Bool(b))) => values.set(s.id, ParamValue::Bool(*b)),
            _ => {}
        }
    }
    spec.is_visible(&values)
}

/// How far a sketch_get point, circle, arc or ellipse (`e`) is from `at` (its units), None for other kinds.
fn off_curve(e: &Value, at: [f64; 2]) -> Option<f64> {
    let pt = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
    let dist = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    match e["type"].as_str()? {
        "point" => Some(dist(pt(&e["at"])?, at)),
        "circle" => Some((dist(pt(&e["center"])?, at) - e["radius"].as_f64()?).abs()),
        "arc" => Some((dist(pt(&e["center"])?, at) - dist(pt(&e["center"])?, pt(&e["start"])?)).abs()),
        "ellipse" | "elliptical_arc" => {
            let (c, m, b) = (pt(&e["center"])?, pt(&e["major"])?, e["minor_radius"].as_f64()?);
            let a = m[0].hypot(m[1]);
            let (dx, dy) = (at[0] - c[0], at[1] - c[1]);
            let (s, t) = ((dx * m[0] + dy * m[1]) / a, (dy * m[0] - dx * m[1]) / a);
            Some(((s / a).hypot(t / b) - 1.0).abs() * a.min(b))
        }
        _ => None,
    }
}

/// The default planes' and the Origin's deterministic ids in every Part Studio, and ours.
const DEFAULT_IDS: [(&str, &str); 4] = [("JDC", "plane:top"), ("JCC", "plane:front"), ("JEC", "plane:right"), ("IB", "origin")];

pub struct Translator<'a> {
    ctx: &'a mut Ctx,
    features: Vec<Value>,
    refs: HashMap<(usize, String), LiveRef>,
    /// Onshape feature id → ours.
    feature_ids: HashMap<String, String>,
    /// In-feature mate connectors translated (live's sub-feature id → our parameters), placed in their feature.
    sub_params: HashMap<String, Map<String, Value>>,
    /// The feature's in-feature construction points (cPoint sub-features, live 2422) by their live ids.
    sub_points: HashMap<String, Map<String, Value>>,
    /// Our stand-ins for in-context entities (their faces' Import features), deleted after the last feature.
    context_helpers: Vec<String>,
    /// (Onshape sketch feature id, sketch entity id) → our entity id
    /// (points as "<id>.start" / ".end" / ".center").
    sketch_entities: HashMap<(String, String), String>,
    /// Onshape sketch frames by feature id (`sketches` from `GET …/sketches`):
    /// origin, x, y in metres.
    frames: HashMap<String, [[f64; 3]; 3]>,
    /// Our sketch frames (m) by live's feature id, for a sketch whose live frame wasn't fetched.
    our_frames: HashMap<String, [[f64; 3]; 3]>,
    /// The sketch being translated has a Use that landed where live's model had it, off its stale stored entity: its
    /// constraints' moves follow live's solve.
    stale_uses: bool,
    /// Live's sketch bodies (`sketchBodies`' sketches), for an in-context sketch's frame.
    sketch_bodies: Vec<Value>,
    /// Live's in-context entities (`contextEntities`, `<element>.context.jsonl` lines).
    context_entities: Vec<Value>,
    /// Free sketch points (Onshape sketch id, ours), in drawing order.
    sketch_points: Vec<(String, String)>,
    /// Onshape sketch curves by (sketch feature id, entity id), sampled as
    /// sketch-plane segments (metres), for picking regions.
    curves: HashMap<(String, String), Vec<[f64; 2]>>,
    /// Construction curves among them.
    construction: std::collections::HashSet<(String, String)>,
    /// Configuration inputs' default options (`configuration` of features.json).
    config_defaults: HashMap<String, String>,
    /// Live's List and Checkbox inputs built in ours (under live's ids): their configured values are configured too.
    config_inputs: HashSet<String>,
    /// Edits the current sketch's constraints and dimensions made (to undo).
    sketch_edits: usize,
    /// A spline's end handle (Onshape's `<spline>.startHandle` / `.endHandle` construction lines): our spline's end point
    /// and handle tip.
    handle_lines: HashMap<(String, String), [String; 2]>,
    /// The sketch before its constraints, and the first that moved it.
    sketch_before: Value,
    /// The open sketch's Onshape (x, y) → ours.
    sketch_map: SketchMap,
    /// Onshape's circles and arcs per (sketch, entity): centre and radius (m).
    circles: HashMap<(String, String), ([f64; 2], f64)>,
    /// Onshape's ellipses: centre, major direction, radii (m).
    ellipses: HashMap<(String, String), [f64; 6]>,
    /// Face pieces one selection list already took (each is picked once).
    picked: std::collections::HashSet<String>,
    /// The Part Studio tab translated into (`open_in`); calls that take a
    /// `tab` get it.
    tab: Option<String>,
    /// Part Studios Derived features take parts from (features.json `derivedSources`: element id → `{ doc, live }`),
    /// and those built: element id → (our tab id, live's part id → ours).
    derived_sources: HashMap<String, Arc<Value>>,
    /// Onshape's standard frame profile studios' sizes (features.json `profileOptions`: element → option id → display
    /// name): the option ids don't tell the size (live: `L8x4x0_75` is L3x2x0.1875).
    profile_options: Map<String, Value>,
    /// Live's frames of in-feature mate connectors (`connectorFrames`, an assembly studio's `<element>.connectors.json`,
    /// read with evMateConnector: live 2632): sub-feature id → `{ origin_mm, x, z }`.
    connector_frames: Map<String, Value>,
    derived_built: HashMap<String, (String, HashMap<String, String>)>,
    /// A Derived's sketches (live's feature id → our source sketches): live names their regions as the Derived's.
    derived_sketches: HashMap<String, Vec<String>>,
    /// Those sketches' source tabs, where ours reads their geometry.
    sketch_tabs: HashMap<String, String>,
    first_move: Option<String>,
    /// Live's feature states (features.json `featureStates`): the sketches live warns about.
    live_states: Value,
    /// The sub-feature whose parameters are being translated: live's refs name them `subFeature:<id>.<parameter>`.
    sub_feature: Option<String>,
    /// The array item whose parameters are being translated: live's refs name them `<array>[<i>].<parameter>`.
    array_item: Option<String>,
    /// Onshape Feature Studio element id → our Feature Studio tab id.
    studios: HashMap<String, String>,
    /// What isn't translated of the document itself (configuration inputs…).
    pub notes: Vec<String>,
    /// Custom features' failures, apart from geometry: a Feature Studio
    /// that doesn't compile ("<studio>: failed to compile: …").
    pub custom_failures: Vec<String>,
    /// Queries of a parameter left out while its others translated (the
    /// feature's problems).
    partial: Vec<String>,
    /// Live's solved sketch geometry (`sketches` geomEntities) by (sketch
    /// feature id, entity id).
    solved: HashMap<(String, String), Value>,
    /// Import queries (bodies by import tag) as ours resolved them where live's geometry placed them: the same query
    /// later, without geometry, is those bodies (c2-gamma-imported's Boolean 2, its tags placed by Transform 1).
    import_bodies: HashMap<String, Vec<String>>,
    /// Live's body ids as ours resolved them by geometry: a later reference to the same body keeps ours while its box is
    /// about as near (c2-surf-workshop-singularities' Thicken - Successful: the boundary-fixed sheet, not the problem
    /// loft whose box is as near).
    live_bodies: HashMap<String, String>,
    /// Sketch entities (sketch, live id) ours made with Use: their PROJECTED constraint is that.
    used: std::collections::HashSet<(String, String)>,
    /// Sketch curves live made as a curved face's silhouette (SILHOUETTED): their Use keeps that one silhouette.
    silhouettes: std::collections::HashSet<(String, String)>,
    /// The image tab standing in for icons live hasn't fetched.
    placeholder: Option<String>,
    /// Each Feature Studio's pinned std and the one our host serves for it.
    pub std_pins: Vec<(String, u32, u32)>,
    /// The Part Studio's final part ids (`partOrder`, an assembly corpus' studio without live's geometry): an id-only
    /// query of those is a part query.
    part_order: Vec<String>,
    /// Live's final parts' volume bands (`partVolumes`, m³; an assembly corpus' studio): an id-only region query is
    /// the regions whose extrude makes one of them.
    part_volumes: Vec<[f64; 2]>,
    /// The document's other Part Studios built before this one (an assembly corpus): element id → our tab id and
    /// their features' ids (live's → ours), for a Frame's profile sketch in another studio.
    pub other_studios: HashMap<String, (String, HashMap<String, String>)>,
    /// Their configurations' defaults (element → input id → value).
    pub other_defaults: HashMap<String, HashMap<String, Value>>,
    /// Our sketches' sketch_get within the current step (a studio's every region query read every sketch).
    sketch_cache: HashMap<String, Value>,
    /// Query results (`query_*`, by tool and arguments) until a call that can change the document: each regenerates and
    /// keeps the result, a whole save of a big imported studio (c2-wire-clip-imported's Boolean 2, a query_parts per
    /// body id: 650 s).
    query_cache: HashMap<String, Value>,
    /// Import features' files (features.json `foreignFiles`: foreign id →
    /// `{ "path", "placed" }`, placed: live's export of the Part Studio).
    foreign: HashMap<String, Value>,
}

fn f3(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

/// A point (m) as ops take it, with its unit: right in any workspace units.
fn mm(p: [f64; 3]) -> Value {
    json!(p.map(|c| format!("{} mm", c * 1000.0)))
}

/// Metres per unit of an ops reply's `units.length` ("mm", "in", …).
fn per_unit(units: &Value) -> f64 {
    match units["length"].as_str().unwrap_or("mm") {
        "m" => 1.0,
        "cm" => 1e-2,
        "in" => 0.0254,
        "ft" => 0.3048,
        "yd" => 0.9144,
        "um" => 1e-6,
        _ => 1e-3,
    }
}

/// The document's units from features.json's `units` (unit info, either
/// `{"length": "millimeter"}` or REST's `defaultUnits` list), in set_units' words.
fn doc_units(u: &Value) -> (Option<&'static str>, Option<&'static str>) {
    let mut length = u["length"].as_str();
    let mut angle = u["angle"].as_str();
    for d in u["defaultUnits"].as_array().into_iter().flatten() {
        match d["key"].as_str().map(str::to_uppercase).as_deref() {
            Some("LENGTH") => length = d["value"].as_str(),
            Some("ANGLE") => angle = d["value"].as_str(),
            _ => {}
        }
    }
    let l = length.and_then(|l| match l.to_lowercase().as_str() {
        "millimeter" | "mm" => Some("mm"),
        "centimeter" | "cm" => Some("cm"),
        "meter" | "m" => Some("m"),
        "inch" | "in" => Some("in"),
        "foot" | "ft" => Some("ft"),
        "yard" | "yd" => Some("yd"),
        "micrometer" | "um" => Some("um"),
        _ => None,
    });
    let a = angle.and_then(|a| match a.to_lowercase().as_str() {
        "degree" | "deg" => Some("deg"),
        "radian" | "rad" => Some("rad"),
        _ => None,
    });
    (l, a)
}

/// The lines of `refs.jsonl` for the configuration a studio is built in (`configuration`: an instance's encoded
/// configuration, as live evaluated each one: asm-config-assembly's nut at #12-24 and #10-32), and those for any.
pub fn refs_in_configuration(text: &str, configuration: Option<&str>) -> String {
    text.lines()
        .filter(|l| serde_json::from_str::<Value>(l).ok().is_none_or(|v| v["configuration"].as_str().is_none_or(|c| Some(c) == configuration)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A mate connector's query (`…mateConnectorOp`) whose refs live gave only as bodies: a body says nothing of its frame.
fn connector_known_only_as_a_body(text: &str, refs: &[&LiveRef]) -> bool {
    text.contains("mateConnectorOp") && !refs.is_empty() && refs.iter().all(|r| r.kind == "BODY")
}

/// Parses `refs.jsonl` (one referenced id per line, see the module docs).
pub fn parse_refs(text: &str) -> HashMap<(usize, String), LiveRef> {
    let mut out: HashMap<(usize, String), LiveRef> = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        // (A query live didn't resolve at that index, `found: false`, says nothing of its entity.)
        if v["found"] == false {
            continue;
        }
        let (Some(k), Some(id)) = (v["index"].as_u64(), v["id"].as_str()) else { continue };
        // A face may come as its plane's `origin` and its `area` (live 2290); a sketch's region as its `centroid`
        // and area, a sketch's line as its `mid` and `length` (live 2313, `bodyType` SKETCH).
        let point = f3(&v["point"]).or_else(|| f3(&v["origin"])).or_else(|| f3(&v["centroid"])).or_else(|| f3(&v["mid"]));
        let bbox = v["box"].as_array().and_then(|b| Some([f3(b.first()?)?, f3(b.get(1)?)?]));
        // `body`: the part live names the entity's owner (cf-surface-pattern's Split 1: the Thicken's cap on Part 1, not
        // the surface it kept under it); a sketch's is no part.
        // A curved face's normal is its tangent plane's at a point: no filter for planar faces of ours (c2-hunting-knife's
        // Extrude 10 took the blade's flat spine for the handle's B-spline side through the same point).
        let normal = f3(&v["normal"]).filter(|_| v["surfaceType"].as_str().is_none_or(|t| t.eq_ignore_ascii_case("plane")));
        let mut r = LiveRef { kind: v["kind"].as_str().unwrap_or("").to_string(), point, normal, direction: f3(&v["direction"]), measure: v["measure"].as_f64().or(v["area"].as_f64()).or(v["length"].as_f64()), geometry: our_type(v["surfaceType"].as_str().or(v["curveType"].as_str())), bbox, sketch: v["bodyType"] == "SKETCH", body: v["body"].as_str().filter(|_| v["bodyType"] != "SKETCH" && v["kind"] != "BODY").map(str::to_string), parameters: v["parameters"].as_array().map_or_else(|| v["parameter"].as_str().map(str::to_string).into_iter().collect(), |a| a.iter().filter_map(|p| p.as_str().map(str::to_string)).collect()), plane_origin: v["point"].is_null() && !v["origin"].is_null(), sketch_file: false, sketch_of: v["sketchFeatureId"].as_str().map(str::to_string), query: v["query"].as_u64().map(|n| n as usize), constraints: Vec::new(), self_made: v["method"].as_str().is_some_and(|m| m.contains("the sketch creates it itself")), ends: f3(&v["start"]).zip(f3(&v["end"])).map(|(a, b)| [a, b]), center: f3(&v["center"]), sheet: false, name: None, created_by: v["method"].as_str().and_then(|m| m.split("qCreatedBy(makeId(\"").nth(1)?.split('"').next()).map(str::to_string) };
        let key = (k as usize, id.to_string());
        // (One entity for several parameters: each of them, asm-scissor-lift 264eb3's 24 Mesh points on one mesh face.)
        if let Some(old) = out.remove(&key) {
            r.constraints = old.constraints;
            for p in old.parameters.into_iter().rev() {
                if !r.parameters.contains(&p) {
                    r.parameters.insert(0, p);
                }
            }
        }
        if let (Some(c), Some(p)) = (v["constraintId"].as_str(), v["parameter"].as_str()) {
            r.constraints.push((c.to_string(), p.to_string()));
        }
        out.insert(key, r);
    }
    out
}

impl<'a> Translator<'a> {
    /// A new document at `path` for the Part Studio `doc` (features.json),
    /// with live's reference geometry `refs`.
    pub fn open(ctx: &'a mut Ctx, path: &Path, doc: &Value, refs: HashMap<(usize, String), LiveRef>) -> Result<Self, String> {
        let _ = std::fs::remove_file(path);
        let mut t = Self::new(ctx, doc, refs)?;
        t.call("document_create", json!({ "path": path.to_str().ok_or("path")? }))?;
        // Bare numbers in Onshape's expressions are in the document's units.
        let (length, angle) = doc_units(&doc["units"]);
        if length.is_some() || angle.is_some() {
            let mut a = json!({});
            if let Some(l) = length {
                a["length_unit"] = json!(l);
            }
            if let Some(g) = angle {
                a["angle_unit"] = json!(g);
            }
            t.call("document_set_units", a)?;
        }
        t.studio_setup(doc);
        Ok(t)
    }

    /// The Part Studio tab the features went into (an Import's own, or `open_in`'s); `None`: the document's first.
    pub fn tab(&self) -> Option<&str> {
        self.tab.as_deref()
    }

    /// Another Part Studio of the document open in `ctx` (an assembly's
    /// sources): a new tab `name` the features go into (the document's units
    /// are the first studio's).
    pub fn open_in(ctx: &'a mut Ctx, name: &str, doc: &Value, refs: HashMap<(usize, String), LiveRef>) -> Result<Self, String> {
        let mut t = Self::new(ctx, doc, refs)?;
        let made = t.call("tab_create", json!({ "kind": "Part Studio", "name": name }))?;
        t.tab = Some(made["tab"]["id"].as_str().ok_or("tab_create gave no tab id")?.to_string());
        t.studio_setup(doc);
        Ok(t)
    }

    /// Configuration inputs, Variable Studios and Feature Studios of `doc`.
    fn studio_setup(&mut self, doc: &Value) {
        for c in doc["configuration"]["configurationParameters"].as_array().into_iter().flatten() {
            self.config_input(c);
        }
        // Live's lines are at the configuration its sketches were fetched at, when that is recorded (sketches.json's
        // capturedConfiguration, every input at its default: c2-config-parts-pulleys at 24 teeth, its workspace at
        // 26); else at the current one: its configuration variables' values there (cf-sheet-metal-model-plus's #asdf,
        // 5 mm where its default is 15: Sketch 3's distance to it).
        let variables: Vec<&str> = doc["configuration"]["configurationParameters"].as_array().into_iter().flatten().filter(|c| c["btType"].as_str().is_some_and(|t| t.starts_with("BTMConfigurationParameterQuantity"))).filter_map(|c| c["parameterId"].as_str()).collect();
        let current: serde_json::Map<String, Value> = match doc["sketchBodies"]["capturedConfiguration"].as_str() {
            Some(captured) => captured.split(';').filter_map(|kv| kv.split_once('=')).filter(|(k, _)| variables.contains(k)).map(|(k, v)| (k.to_string(), json!(v))).collect(),
            None => doc["configuration"]["currentConfiguration"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|v| v["btType"].as_str().is_some_and(|t| t.starts_with("BTMParameterQuantity")))
                .filter_map(|v| Some((v["parameterId"].as_str().filter(|id| variables.contains(id))?.to_string(), json!(v["expression"].as_str()?))))
                .collect(),
        };
        if !current.is_empty()
            && let Err(e) = self.call("config_activate", json!({ "tab": self.tab, "values": current }))
        {
            self.notes.push(format!("current configuration: {e}"));
        }
        match doc["variableStudios"].as_object() {
            Some(studios) => self.variable_studios(studios, &doc["variableStudioReferences"]),
            None => {
                for table in doc["variables"].as_array().into_iter().flatten().filter(|v| v["variableStudioReference"].is_object()) {
                    self.variable_studio(table);
                }
            }
        }
        // Files the studios import (icons, CSVs), as file tabs under their names.
        for (element, file) in doc["fileElements"].as_object().into_iter().flatten() {
            if let Err(e) = self.file_element(element, file) {
                self.notes.push(format!("file {}: {e}", file["name"].as_str().unwrap_or(element)));
            }
        }
        // Every tab first: a studio imports another by its element id
        // ("<eid>", or "<did>/<vid>/<eid>" in another document), ours by tab id.
        let studios: Vec<(String, Value)> = doc["featureStudios"].as_object().into_iter().flatten().map(|(e, s)| (e.clone(), s.clone())).collect();
        for (element, studio) in &studios {
            self.feature_studio_tab(element, studio);
        }
        for (element, studio) in &studios {
            self.feature_studio(element, studio);
        }
        for (element, studio) in &studios {
            self.feature_studio_check(element, studio);
        }
    }

    fn new(ctx: &'a mut Ctx, doc: &Value, mut refs: HashMap<(usize, String), LiveRef>) -> Result<Self, String> {
        // An id of a sketch's body (live's bodies lines) is a sketch's later too, where a refs line doesn't say so
        // (exercise-chino's Sketch 3 ends its slot on Side sketch's line JFV, not the part's edge beside it).
        let sketch_ids: HashSet<String> = refs.iter().filter(|(_, r)| r.sketch).map(|((_, id), _)| id.clone()).collect();
        for ((_, id), r) in refs.iter_mut() {
            r.sketch |= sketch_ids.contains(id);
        }
        let features = doc["features"].as_array().ok_or("features.json has no `features`")?.clone();
        let mut frames = HashMap::new();
        let mut solved = HashMap::new();
        for s in doc["sketches"]["sketches"].as_array().into_iter().flatten() {
            if let Some(id) = s["featureId"].as_str() {
                for g in s["geomEntities"].as_array().into_iter().flatten() {
                    if let Some(e) = g["id"].as_str() {
                        solved.insert((id.to_string(), e.to_string()), g.clone());
                    }
                }
            }
            // `sketchMatrix` (older API versions) or `transformMatrix` (live's fetch).
            let (Some(id), Some(m)) = (s["featureId"].as_str(), s["sketchMatrix"].as_array().or(s["transformMatrix"].as_array())) else { continue };
            let m: Vec<f64> = m.iter().filter_map(Value::as_f64).collect();
            if m.len() == 16 {
                // Row-major 4×4: columns x, y, normal, origin.
                frames.insert(id.to_string(), [[m[3], m[7], m[11]], [m[0], m[4], m[8]], [m[1], m[5], m[9]]]);
            }
        }
        // A configured document: its sketches where live solved them at the captured configuration (sketches.json),
        // which is the one built; features.json's are the workspace's (c2-config-parts-links' Sketch 1 at pitch 05B,
        // stored at 03B: our solve of the 3 mm change took the waist arcs' other branch).
        if doc["sketchBodies"]["capturedConfiguration"].as_str().is_some_and(|c| !c.is_empty()) {
            for s in doc["sketchBodies"]["sketches"].as_array().into_iter().flatten() {
                let Some(id) = s["featureId"].as_str() else { continue };
                for g in s["geomEntities"].as_array().into_iter().flatten() {
                    if let Some(e) = g["id"].as_str() {
                        solved.insert((id.to_string(), e.to_string()), g.clone());
                    }
                }
            }
        }
        let foreign = doc["foreignFiles"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
        let mut config_defaults: HashMap<String, String> = doc["configuration"]["configurationParameters"]
            .as_array()
            .into_iter()
            .flatten()
            // (A boolean configuration's default is a JSON boolean.)
            .filter_map(|c| Some((c["parameterId"].as_str()?.to_string(), c["defaultValue"].as_str().map(str::to_string).or_else(|| c["defaultValue"].as_bool().map(|b| b.to_string()))?)))
            .collect();
        // The configuration live's lines were taken at, for inputs the document doesn't define (a corpus studio without
        // its configuration: asm-bjr-config 5d8bc1's "Manufacture=false").
        for kv in doc["__liveConfiguration"]["configuration"].as_str().unwrap_or_default().split(';') {
            if let Some((k, v)) = kv.split_once('=') {
                config_defaults.entry(k.to_string()).or_insert_with(|| v.to_string());
            }
        }
        Ok(Self { ctx, features, refs, feature_ids: HashMap::new(), sub_params: HashMap::new(), sub_points: HashMap::new(), context_helpers: Vec::new(), sketch_entities: HashMap::new(), sketch_points: Vec::new(), frames, our_frames: HashMap::new(), stale_uses: false, curves: HashMap::new(), construction: Default::default(), config_defaults, config_inputs: HashSet::new(), sketch_edits: 0, handle_lines: HashMap::new(), sketch_before: Value::Null, sketch_map: SketchMap::default(), circles: HashMap::new(), ellipses: HashMap::new(), picked: Default::default(), tab: None, first_move: None, live_states: doc["featureStates"].clone(), sub_feature: None, array_item: None, studios: HashMap::new(), sketch_bodies: doc["sketchBodies"]["sketches"].as_array().cloned().unwrap_or_default(), context_entities: doc["contextEntities"].as_array().cloned().unwrap_or_default(), notes: Vec::new(), custom_failures: Vec::new(), partial: Vec::new(), solved, import_bodies: HashMap::new(), live_bodies: HashMap::new(), used: Default::default(), silhouettes: Default::default(), placeholder: None, std_pins: Vec::new(), foreign, derived_sources: doc["derivedSources"].as_object().into_iter().flatten().map(|(e, v)| (e.clone(), Arc::new(v.clone()))).collect(), profile_options: doc["profileOptions"].as_object().cloned().unwrap_or_default(), connector_frames: doc["connectorFrames"].as_object().cloned().unwrap_or_default(), derived_built: HashMap::new(), derived_sketches: HashMap::new(), sketch_tabs: HashMap::new(), part_order: doc["partOrder"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect(), part_volumes: doc["partVolumes"].as_array().into_iter().flatten().filter_map(|v| Some([v[0].as_f64()?, v[1].as_f64()?])).collect(), other_studios: HashMap::new(), other_defaults: HashMap::new(), sketch_cache: HashMap::new(), query_cache: HashMap::new() })
    }

    /// A Feature Studio custom features come from (features.json
    /// `featureStudios`: element id → `{ "name", "source" }`): its tab.
    fn feature_studio_tab(&mut self, element: &str, studio: &Value) {
        let name = studio["name"].as_str().unwrap_or("Feature Studio 1");
        match self.call("tab_create", json!({ "kind": "featurestudio", "name": name })).and_then(|r| r["tab"]["id"].as_str().map(str::to_string).ok_or_else(|| "no tab id".to_string())) {
            Ok(tab) => {
                self.studios.insert(element.to_string(), tab);
            }
            Err(e) => self.notes.push(format!("Feature Studio {name}: {e}")),
        }
    }

    /// Its FeatureScript, imports of the document's other studios pointed
    /// at their tabs, committed.
    fn feature_studio(&mut self, element: &str, studio: &Value) {
        let (Some(source), Some(tab)) = (studio["source"].as_str().or(studio.as_str()), self.studios.get(element).cloned()) else { return };
        let name = studio["name"].as_str().unwrap_or("Feature Studio 1");
        let mut source = source.to_string();
        // A studio fetched at a version (`<eid>@<version>`, live's file name)
        // first: the imports of that element at that version.
        let mut others: Vec<(&String, &String)> = self.studios.iter().collect();
        others.sort_by_key(|(e, _)| (!e.contains('@'), e.to_string()));
        for (other, ours) in others {
            if let Some((e, v)) = other.split_once('@') {
                for path in [format!("\"{e}\""), format!("/{e}\"")] {
                    let mut from = 0;
                    while let Some(at) = source[from..].find(&path).map(|i| i + from) {
                        let close = at + path.len();
                        let statement = &source[close..source[close..].find(')').map_or(source.len(), |i| i + close)];
                        if !statement.contains(&format!("\"{v}\"")) {
                            from = close;
                            continue;
                        }
                        let open = source[..at + 1].rfind('"').unwrap_or(at);
                        source.replace_range(open..close, &format!("\"{ours}\""));
                        from = open + ours.len() + 2;
                    }
                }
                continue;
            }
            for path in [format!("\"{other}\""), format!("/{other}\"")] {
                if let Some(at) = source.find(&path) {
                    // The whole path string: from its opening quote.
                    let open = source[..at + 1].rfind('"').unwrap_or(at);
                    let close = at + path.len();
                    source.replace_range(open..close, &format!("\"{ours}\""));
                }
            }
        }
        // An icon or image the studio imports (used only as `ns::BLOB_DATA`
        // in its annotations, no effect on geometry) that live hasn't
        // fetched: a placeholder image tab.
        for (ns, path) in blob_imports(&source) {
            let element = path.rsplit('/').next().unwrap_or(&path).to_string();
            // Fetched (its path already ours) or a studio of the document.
            if self.studios.contains_key(&element) || self.studios.values().any(|t| *t == element) {
                continue;
            }
            let Some(image) = self.placeholder_image() else { break };
            source = source.replacen(&format!("{ns}::import(path : \"{path}\""), &format!("{ns}::import(path : \"{image}\""), 1);
            self.notes.push(format!("Feature Studio {name}: its image {element} (`{ns}::BLOB_DATA`) not fetched: a placeholder"));
        }
        if let Err(e) = self.call("featurestudio_edit", json!({ "tab": tab, "source": source })).and_then(|_| self.call("featurestudio_commit", json!({ "tab": tab }))) {
            self.notes.push(format!("Feature Studio {name}: {e}"));
        }
        // Its pinned std (`FeatureScript N;`), loaded as our host serves it.
        if let Some(pin) = source.split("FeatureScript").nth(1).and_then(|r| r.trim_start().split(';').next()).and_then(|v| v.trim().parse::<u32>().ok()) {
            self.std_pins.push((name.to_string(), pin, noshape_featurescript::std_version_for(pin)));
        }
    }

    /// A 1 × 1 image tab for icons and images live hasn't fetched (made once).
    /// A file element (live's `<eid>.blob`) imported as a file tab under its
    /// name; studios' imports of the element then point at it.
    fn file_element(&mut self, element: &str, file: &Value) -> Result<(), String> {
        let (Some(path), Some(name)) = (file["path"].as_str(), file["name"].as_str()) else { return Err("no path or name".into()) };
        let dir = std::env::temp_dir().join(format!("noshape-parity-files-{}-{element}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let named = dir.join(name);
        std::fs::copy(path, &named).map_err(|e| e.to_string())?;
        let r = self.call("import_files", json!({ "files": [named.to_string_lossy()] }))?;
        let tab = r["first"].as_str().ok_or("the import made no tab")?.to_string();
        self.studios.insert(element.to_string(), tab);
        Ok(())
    }

    fn placeholder_image(&mut self) -> Option<String> {
        if let Some(t) = &self.placeholder {
            return Some(t.clone());
        }
        const PNG: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00,
            0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        let path = std::env::temp_dir().join(format!("noshape-parity-icon-{}.png", std::process::id()));
        std::fs::write(&path, PNG).ok()?;
        let r = self.call("import_files", json!({ "files": [path.to_str()?] })).ok()?;
        let tab = r["first"].as_str()?.to_string();
        self.placeholder = Some(tab.clone());
        Some(tab)
    }

    /// What the editor's notices call errors, once every studio is in: it
    /// doesn't compile.
    fn feature_studio_check(&mut self, element: &str, studio: &Value) {
        let Some(tab) = self.studios.get(element).cloned() else { return };
        let name = studio["name"].as_str().unwrap_or("Feature Studio 1");
        if let Ok(g) = self.call("featurestudio_get", json!({ "tab": tab })) {
            let errors: Vec<String> = g["notices"].as_array().into_iter().flatten().filter(|n| n["severity"] == "error").map(|n| format!("{} (line {})", n["message"].as_str().unwrap_or("?"), n["line"])).collect();
            if !errors.is_empty() {
                self.custom_failures.push(format!("{name}: failed to compile: {}", errors.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
            }
        }
    }

    /// A Variable Studio the Part Studio's variables come from (live's
    /// `variables`, a table with a `variableStudioReference`): ours with the
    /// same variables, inserted into the Part Studio.
    fn variable_studio(&mut self, table: &Value) {
        let made = match self.call("variable_create_studio", json!({})) {
            Ok(r) => r,
            Err(e) => {
                self.notes.push(format!("Variable Studio: {e}"));
                return;
            }
        };
        let Some(studio) = made["created"]["id"].as_str().map(str::to_string) else { return };
        for v in table["variables"].as_array().into_iter().flatten() {
            let (Some(name), Some(value)) = (v["name"].as_str(), v["expression"].as_str().or(v["value"].as_str())) else { continue };
            let mut args = json!({ "tab": studio, "name": name.trim_start_matches('#'), "value": value });
            if let Some(kind) = v["type"].as_str() {
                args["kind"] = json!(kind);
            }
            if let Err(e) = self.call("variable_create", args) {
                self.notes.push(format!("Variable Studio variable {name}: {e}"));
            }
        }
    }

    /// Live's Variable Studios by element id (`variableStudios`: name, table, configuration and the studios each
    /// references) and the Part Studio's own references (`variableStudioReferences`): ours referencing as live's do,
    /// none inserted into all (c2-dm-vs: Derived's #h = #w * 2 from Dims, Cfg's #th from its input t at 7 mm).
    fn variable_studios(&mut self, studios: &serde_json::Map<String, Value>, own: &Value) {
        let mut ours: HashMap<String, String> = HashMap::new();
        for (eid, s) in studios {
            let Some(id) = self.call("variable_create_studio", json!({})).ok().and_then(|r| r["created"]["id"].as_str().map(str::to_string)) else {
                self.notes.push(format!("Variable Studio {eid}: not created"));
                continue;
            };
            for (tool, args) in [("variable_studio_settings", json!({ "tab": id, "insert_into_all": false })), ("variable_remove_studio", json!({ "studio": id }))] {
                let _ = self.call(tool, args);
            }
            if let Some(name) = s["name"].as_str()
                && let Err(e) = self.call("tab_rename", json!({ "tab": id, "name": name }))
            {
                self.notes.push(format!("Variable Studio {name}: {e}"));
            }
            for c in s["configuration"]["configurationParameters"].as_array().into_iter().flatten() {
                let tab = self.tab.replace(id.clone());
                self.config_input(c);
                self.tab = tab;
            }
            ours.insert(eid.clone(), id);
        }
        let mut refs: Vec<(Option<String>, &Value)> = studios.iter().flat_map(|(eid, s)| s["references"]["references"].as_array().into_iter().flatten().map(|r| (ours.get(eid).cloned(), r))).collect();
        refs.extend(own["references"].as_array().into_iter().flatten().map(|r| (self.tab.clone(), r)));
        for (tab, r) in refs {
            let Some(studio) = r["referenceElementId"].as_str().and_then(|e| ours.get(e)) else {
                self.notes.push(format!("Variable Studio reference {}: not in this document", r["referenceElementId"]));
                continue;
            };
            let mut args = json!({ "tab": tab, "studio": studio });
            if r["entireVariableStudio"] == false {
                args["variables"] = r["variableNames"].clone();
            }
            let config: serde_json::Map<String, Value> =
                r["configurationIdToValue"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), json!(v["configuredValue"].as_str().or(v["value"].as_str())?)))).collect();
            if !config.is_empty() {
                args["configuration"] = Value::Object(config);
            }
            if let Err(e) = self.call("variable_insert_studio", args) {
                self.notes.push(format!("Variable Studio reference: {e}"));
            }
        }
        // The variables once every reference is in, those using another studio's variables after it.
        let mut rows: Vec<(String, Value)> = Vec::new();
        for (eid, s) in studios {
            let Some(id) = ours.get(eid) else { continue };
            for v in s["variables"].as_array().into_iter().flatten().flat_map(|t| t["variables"].as_array().into_iter().flatten()) {
                let (Some(name), Some(value)) = (v["name"].as_str(), v["expression"].as_str().or(v["value"].as_str())) else { continue };
                let mut args = json!({ "tab": id, "name": name.trim_start_matches('#'), "value": value });
                if let Some(kind) = v["type"].as_str() {
                    args["kind"] = json!(kind);
                }
                rows.push((name.to_string(), args));
            }
        }
        loop {
            let before = rows.len();
            let mut failed = Vec::new();
            for (name, args) in std::mem::take(&mut rows) {
                if let Err(e) = self.call("variable_create", args.clone()) {
                    failed.push((name, args, e));
                }
            }
            if failed.is_empty() || failed.len() == before {
                for (name, _, e) in failed {
                    self.notes.push(format!("Variable Studio variable {name}: {e}"));
                }
                break;
            }
            rows = failed.into_iter().map(|(n, a, _)| (n, a)).collect();
        }
    }

    /// A configuration input. Variables (#parameterId) as Variable inputs
    /// with their default and range; Lists and Checkboxes only through the
    /// default option their configured parameters take.
    fn config_input(&mut self, c: &Value) {
        let id = c["parameterId"].as_str().unwrap_or("");
        let ty = c["btType"].as_str().unwrap_or("");
        if ty.starts_with("BTMConfigurationParameterEnum") || ty.starts_with("BTMConfigurationParameterBoolean") {
            match self.config_choice_input(c) {
                Ok(()) => {
                    self.config_inputs.insert(id.to_string());
                }
                Err(e) => self.notes.push(format!("configuration input {id}: only its default is built ({e})")),
            }
            return;
        }
        if !ty.starts_with("BTMConfigurationParameterQuantity") {
            let kind = ty.trim_start_matches("BTMConfigurationParameter").split('-').next().unwrap_or(ty);
            self.notes.push(format!("configuration input {id} ({kind}): only its default is built"));
            return;
        }
        let r = &c["rangeAndDefault"];
        let unit = match r["units"].as_str().unwrap_or("") {
            "millimeter" => "mm",
            "centimeter" => "cm",
            "meter" => "m",
            "inch" => "in",
            "foot" => "ft",
            "yard" => "yd",
            "degree" => "deg",
            "radian" => "rad",
            _ => "",
        };
        let q = |v: &Value| v.as_f64().map(|x| format!("{x} {unit}").trim().to_string());
        let mut args = json!({ "kind": "variable", "name": id, "variable_kind": c["quantityType"].as_str().unwrap_or("LENGTH") });
        if let Some(v) = q(&r["defaultValue"]) {
            args["value"] = json!(v);
        }
        if let (Some(lo), Some(hi)) = (q(&r["minValue"]), q(&r["maxValue"])) {
            args["range"] = json!([lo, hi]);
        }
        if let Err(e) = self.call("config_add_input", args) {
            self.notes.push(format!("configuration variable {id}: {e}"));
        }
    }

    /// A List (its configurations in live's order, live's default) or a Checkbox, under live's ids.
    fn config_choice_input(&mut self, c: &Value) -> Result<(), String> {
        let id = c["parameterId"].as_str().ok_or("no id")?;
        let name = c["parameterName"].as_str().filter(|n| !n.is_empty()).unwrap_or(id);
        if c["btType"].as_str().is_some_and(|t| t.starts_with("BTMConfigurationParameterBoolean")) {
            let r = self.call("config_add_input", json!({ "kind": "checkbox", "name": name, "default": c["defaultValue"] == true }))?;
            let ours = r["input"].as_str().ok_or("no input id")?.to_string();
            if ours != id {
                self.call("config_edit_ids", json!({ "input": ours, "id": id }))?;
            }
            return Ok(());
        }
        let options: Vec<(String, String)> = c["options"].as_array().into_iter().flatten().filter_map(|o| Some((o["option"].as_str()?.to_string(), o["optionName"].as_str().or(o["option"].as_str())?.to_string()))).collect();
        let Some((_, first)) = options.first() else { return Err("a List without configurations".into()) };
        let r = self.call("config_add_input", json!({ "kind": "list", "name": name }))?;
        let ours = r["input"].as_str().ok_or("no input id")?.to_string();
        if first != "Default" {
            self.call("config_edit_option", json!({ "input": ours, "option": "Default", "name": first }))?;
        }
        let mut ids = serde_json::Map::new();
        for (k, (option, label)) in options.iter().enumerate() {
            if k > 0 {
                self.call("config_add_option", json!({ "input": ours, "name": label }))?;
            }
            ids.insert(label.clone(), json!(option));
        }
        self.call("config_edit_ids", json!({ "input": ours, "id": id, "options": ids }))?;
        if let Some(d) = c["defaultValue"].as_str().filter(|d| *d != options[0].0) {
            self.call("config_edit_option", json!({ "input": id, "option": d, "set_default": true }))?;
        }
        Ok(())
    }

    /// Whether a feature is suppressed in the default configuration: its configured suppression's value there (live's
    /// `suppressed` is the feature's own flag, whatever the configuration: asm-bjr-config 5d8bc1's Kerf Compensation 1
    /// is suppressed at Manufacture=false, its default, its flag false), else its flag.
    fn suppressed_by_default(&self, f: &Value) -> bool {
        let state = &f["suppressionState"];
        let default = state["configurationParameterId"].as_str().and_then(|i| self.config_defaults.get(i));
        let at_default = state["values"].as_array().into_iter().flatten().find(|v| match (&v["enumValue"], &v["booleanValue"], default) {
            (Value::String(o), _, Some(d)) => o == d,
            (_, Value::Bool(b), Some(d)) => b.to_string() == *d,
            _ => false,
        });
        at_default.and_then(|v| v["value"]["value"].as_bool()).unwrap_or(f["suppressed"].as_bool() == Some(true))
    }

    /// Feature `id`'s configured parameters (live's `BTMParameterConfigured` at its top level) configured by their
    /// input, each configuration's value set.
    fn configure_params(&mut self, k: usize, f: &Value, id: &str, problems: &mut Vec<String>) {
        for p in f["parameters"].as_array().into_iter().flatten().filter(|p| p["btType"].as_str().is_some_and(|t| t.starts_with("BTMParameterConfigured"))) {
            let (Some(param), Some(input)) = (p["parameterId"].as_str(), p["configurationParameterId"].as_str()) else { continue };
            if !self.config_inputs.contains(input) {
                continue;
            }
            // A Variable's configured value: ours by its type (c2-config-parts-sprockets' #Teeth, a number).
            let param = match (f["featureType"].as_str(), param) {
                (Some("assignVariable"), "value") => variable_value_key(f),
                _ => param,
            };
            if let Err(e) = self.configure_values(k, json!({ "feature": id, "param": param }), input, p) {
                problems.push(format!("{param}: not configured ({e})"));
            }
        }
    }

    /// `target` (config_configure's feature and param) configured by `input` with live's values (`p["values"]`).
    fn configure_values(&mut self, k: usize, target: Value, input: &str, p: &Value) -> Result<(), String> {
        let mut args = target.clone();
        args["input"] = json!(input);
        if target["param"].as_str().is_some_and(|t| !t.starts_with(noshape_model::regen::features::sketch::CONFIGURED_DIMENSION_PREFIX)) {
            self.call("config_configure", args)?;
        }
        // The default configuration keeps the feature's own value (config_configure copied it); the others' queries
        // are read without leaving a trace on the features after (which entities were taken).
        let default = self.config_defaults.get(input).cloned().unwrap_or_else(|| "Default".into());
        let (picked, used) = (self.picked.clone(), self.used.clone());
        let mut result = Ok(());
        for v in p["values"].as_array().into_iter().flatten() {
            let configuration = match (&v["enumValue"], &v["booleanValue"]) {
                (Value::String(o), _) if *o != default => json!(o),
                (_, Value::Bool(b)) if b.to_string() != default => json!(b),
                _ => continue,
            };
            let value = match v["value"]["expression"].as_str() {
                Some(e) if target["param"].as_str().is_some_and(|t| t.starts_with(noshape_model::regen::features::sketch::CONFIGURED_DIMENSION_PREFIX)) => json!(e),
                _ => match self.param(k, &v["value"]) {
                    Ok(Some(x)) => x,
                    Ok(None) => continue,
                    Err(e) => {
                        result = Err(format!("{configuration}: {e}"));
                        continue;
                    }
                },
            };
            let mut set = target.clone();
            set["configuration"] = configuration.clone();
            set["value"] = value;
            if let Err(e) = self.call("config_set_value", set) {
                result = Err(format!("{configuration}: {e}"));
            }
        }
        (self.picked, self.used) = (picked, used);
        result
    }

    pub fn len(&self) -> usize {
        self.features.len()
    }

    pub fn is_empty(&self) -> bool {
        self.features.is_empty()
    }

    /// Marks this studio a copy of standard content (`PartStudio::standard_content`): live's standard content rows
    /// take no part property its features set (asm-config-assembly's hex nuts' Description).
    pub fn mark_standard_content(&mut self) -> Result<(), String> {
        let tab = self.tab.clone().ok_or("no Part Studio")?;
        let od = self.ctx.doc(None).map_err(|e| e.to_json().to_string())?;
        let id = crate::doc::find_tab(od.doc(), &tab).map_err(|e| e.to_json().to_string())?;
        od.session
            .edit_tab_not_undoable(id, "Standard content", |c| {
                if let noshape_model::document::TabContent::PartStudio(ps) = c {
                    ps.standard_content = true;
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// [`Self::call`] making Onshape's feature `oid`: ours gets an id that sorts as `oid` does (a FeatureList
    /// iterates by id: live c2-curve-pattern-composite's Auto Boolean keeps Extrude 1's part, first by id, in front).
    fn call_as(&mut self, oid: Option<&str>, tool: &str, args: Value) -> Result<Value, String> {
        noshape_model::partstudio::set_next_feature_id(oid.map(noshape_model::reference::FeatureId::from_onshape));
        let r = self.call(tool, args);
        noshape_model::partstudio::set_next_feature_id(None);
        r
    }

    pub fn call(&mut self, tool: &str, mut args: Value) -> Result<Value, String> {
        let op = registry::by_tool_name(tool).ok_or_else(|| format!("no tool {tool}"))?;
        if let (Some(tab), Some(a)) = (&self.tab, args.as_object_mut())
            && op.fields.iter().any(|f| f.name == "tab")
            && !a.contains_key("tab")
        {
            a.insert("tab".into(), json!(tab));
        }
        // Our sketches as read stay until something can change one: reads and new features keep them, a sketch's own
        // edits drop that one, anything else all.
        let reads = tool.starts_with("query_") || matches!(tool, "sketch_get" | "sketch_dimension_options" | "feature_list" | "feature_schema" | "featurestudio_get" | "document_info" | "assembly_list" | "assembly_connectors" | "feature_add" | "sketch_create");
        if !reads {
            match args["sketch"].as_str().filter(|_| tool.starts_with("sketch_")) {
                Some(sk) => {
                    self.sketch_cache.remove(sk);
                }
                None => self.sketch_cache.clear(),
            }
        }
        let query = tool.starts_with("query_");
        if !query {
            self.query_cache.clear();
        }
        let key = format!("{tool} {args}");
        if query && let Some(v) = self.query_cache.get(&key) {
            return Ok(v.clone());
        }
        // (A sketch read whole: from there.)
        let whole = tool == "sketch_get" && args.as_object().is_some_and(|a| a.keys().all(|k| k == "sketch" || k == "tab"));
        if whole && let Some(g) = args["sketch"].as_str().and_then(|sk| self.sketch_cache.get(sk)) {
            return if g.is_null() { Err("not a sketch".into()) } else { Ok(g.clone()) };
        }
        let out = registry::run(self.ctx, op, &args).map(|o| o.value).map_err(|e| e.to_json().to_string());
        if whole && let (Ok(g), Some(sk)) = (&out, args["sketch"].as_str()) {
            self.sketch_cache.insert(sk.to_string(), g.clone());
        }
        if query && let Ok(v) = &out {
            self.query_cache.insert(key, v.clone());
        }
        out
    }

    /// Our feature for live's feature id.
    pub fn ours(&self, live: &str) -> Option<&str> {
        self.feature_ids.get(live).map(String::as_str)
    }

    /// Our entities for an Onshape query on the finished Part Studio (an
    /// assembly's mate connector names a part's edge or face this way).
    pub fn resolve(&mut self, q: &Value) -> Result<Vec<String>, String> {
        let k = self.features.len();
        self.query(k, q)
    }

    /// The entity whose implicit connector of `inference` (Onshape's
    /// EntityInferenceType) lies at `origin` (part coordinates, metres): an
    /// assembly's connector found from live's frame when its query isn't read.
    pub fn connector_entity(&mut self, inference: &str, origin: [f64; 3]) -> Result<String, String> {
        let (kind, key) = connector_kind(inference);
        self.connector_entities(inference, origin)?.into_iter().next().ok_or_else(|| format!("no {} of ours with its {key} at {:?} mm", &kind[..kind.len() - 1], origin.map(|c| c * 1e3)))
    }

    /// Every entity whose implicit connector of `inference` lies at `origin` (see [`Self::connector_entity`]).
    pub fn connector_entities(&mut self, inference: &str, origin: [f64; 3]) -> Result<Vec<String>, String> {
        Ok(self.connector_candidates(inference, origin)?.into_iter().map(|(id, _)| id).collect())
    }

    /// [`Self::connector_entities`] on the part of entity `of` (a studio's other parts may have a circle there too:
    /// asm-scissor-lift's pins in their holes).
    pub fn connector_entities_on_part_of(&mut self, of: &str, inference: &str, origin: [f64; 3]) -> Result<Vec<String>, String> {
        let Some(part) = self.part_of_entity(of) else { return Ok(Vec::new()) };
        Ok(self.connector_candidates(inference, origin)?.into_iter().filter(|(_, p)| *p == part).map(|(id, _)| id).collect())
    }

    /// Of `edges` (near `origin`, m), the one whose line or circle axis runs along `z`, when only one does.
    fn edge_along(&mut self, edges: &[String], origin: [f64; 3], z: [f64; 3]) -> Option<String> {
        if edges.len() < 2 {
            return None;
        }
        let r = self.call("query_entities", json!({ "kind": "edges", "near": mm(origin), "limit": 50 })).ok()?;
        let z = glam::DVec3::from(z).normalize();
        let along: Vec<String> = r["edges"].as_array()?.iter().filter(|e| e["id"].as_str().is_some_and(|id| edges.iter().any(|x| x == id))).filter(|e| f3(&e["direction"]).or_else(|| f3(&e["axis"])).or_else(|| f3(&e["axis"]["direction"])).is_some_and(|d| glam::DVec3::from(d).normalize().dot(z).abs() > 0.999)).filter_map(|e| e["id"].as_str().map(str::to_string)).collect();
        match along.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    /// The part (body id) entity `of` is on.
    fn part_of_entity(&mut self, of: &str) -> Option<String> {
        let r = self.call("query_entities", json!({ "kind": "faces", "of": [of], "limit": 1 })).ok()?;
        r["faces"][0]["part"].as_str().map(str::to_string)
    }

    /// The edge of `face` centred at `origin` (part coordinates, m): a round hole's circle (or one of its arcs).
    fn loop_edge_at(&mut self, face: &str, origin: [f64; 3]) -> Option<String> {
        let r = self.call("query_entities", json!({ "kind": "edges", "of": [face], "limit": 1000 })).ok()?;
        let k = per_unit(&r["units"]);
        let near = |p: &Value| (0..3).all(|i| p[i].as_f64().is_some_and(|c| (c * k - origin[i]).abs() <= 1e-6));
        r["edges"].as_array()?.iter().find(|e| near(&e["center"])).and_then(|e| e["id"].as_str()).map(str::to_string)
    }

    /// (id, part) of each entity whose implicit connector of `inference` lies at `origin`.
    fn connector_candidates(&mut self, inference: &str, origin: [f64; 3]) -> Result<Vec<(String, String)>, String> {
        let (kind, key) = connector_kind(inference);
        let r = self.call("query_entities", json!({ "kind": kind, "near": mm(origin), "limit": 50 }))?;
        let k = per_unit(&r["units"]);
        let at = |e: &Value| (0..3).map(|i| e[key][i].as_f64().map_or(f64::INFINITY, |c| (c * k - origin[i]).abs())).fold(0.0, f64::max);
        Ok(r[kind].as_array().into_iter().flatten().filter(|e| at(e) <= 1e-6).filter_map(|e| Some((e["id"].as_str()?.to_string(), e["part"].as_str().unwrap_or_default().to_string()))).collect())
    }

    /// Places an instance of the assembly tab `assembly` where live has its occurrence:
    /// `transform` row-major 4×4, metres (the assembly definition's
    /// `occurrences[].transform`).
    pub fn place(&mut self, assembly: &str, instance: &str, transform: &[f64]) -> Result<(), String> {
        self.place_all(assembly, &[(instance.to_string(), transform.to_vec())])
    }

    /// Places several instances of `assembly` in one edit, solved once (a flexible subassembly's instances together:
    /// one at a time, its mates pulled each back toward the others' old places, asm-welding-config's Sub 0eadef <4>
    /// turned 12° off live).
    pub fn place_all(&mut self, assembly: &str, places: &[(String, Vec<f64>)]) -> Result<(), String> {
        let mut moves = Vec::new();
        for (instance, transform) in places {
            let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, ..] = transform.as_slice() else { return Err(format!("transform of {instance}: 16 numbers")) };
            let rot = glam::DMat3::from_cols(glam::DVec3::new(*m0, *m4, *m8), glam::DVec3::new(*m1, *m5, *m9), glam::DVec3::new(*m2, *m6, *m10));
            let (axis, angle) = glam::DQuat::from_mat3(&rot).to_axis_angle();
            // (The rotation always: without it the instance keeps its own, a mate's snap included.)
            let (axis, angle) = if angle.abs() > 1e-12 { (axis, angle) } else { (glam::DVec3::Z, 0.0) };
            moves.push(json!({ "instance": instance, "translation": mm([*m3, *m7, *m11]), "axis": [axis.x, axis.y, axis.z], "angle": format!("{angle} rad") }));
        }
        let Some(Value::Object(mut args)) = moves.first().cloned() else { return Ok(()) };
        args.insert("tab".into(), json!(assembly));
        if moves.len() > 1 {
            args.insert("also".into(), Value::Array(moves[1..].to_vec()));
        }
        self.call("assembly_transform", Value::Object(args)).map(|_| ())
    }

    /// Rebuilds feature `k` (after features 0 … k−1).
    pub fn step(&mut self, k: usize) -> Step {
        let f = self.features[k].clone();
        let mut step = Step { index: k, name: f["name"].as_str().unwrap_or("").to_string(), feature_type: f["featureType"].as_str().unwrap_or("").to_string(), ..Default::default() };
        step.custom = f["namespace"].as_str().is_some_and(|n| !n.is_empty());
        // Mate connectors made inside the feature's dialog (its sub-features): translated here, they go into the
        // feature's selections that name them (`{"mate_connector": …}`, ours in-feature too).
        // Construction points too (a Plane's "Edge point" on an edge at a parameter, live 2422): `{"point": …}`.
        for sub in f["subFeatures"].as_array().into_iter().flatten().filter(|s| s["featureType"] == "mateConnector" || s["featureType"] == "cPoint") {
            let mut problems = Vec::new();
            self.sub_feature = sub["featureId"].as_str().map(str::to_string);
            let translated = self.feature_params(k, sub, &mut problems);
            self.sub_feature = None;
            match translated {
                Ok((_, mut params)) => {
                    // An origin on a sketch's circle reached through what later features made of it (asm-config-assembly's
                    // Hole 1: the sheet metal model's edges derived from Sketch 1's circle, no ids to match): ours of
                    // that sketch entity, whose centre is the same.
                    if sub["featureType"] == "mateConnector"
                        && params.get("originQuery").is_none_or(|v| v.as_array().is_none_or(Vec::is_empty))
                        && let Some(e) = sub["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "originQuery").and_then(|p| p["queries"].as_array()?.first()?["queryString"].as_str().map(str::to_string)).and_then(|t| self.sketch_entity_named(&t))
                    {
                        params.insert("originQuery".into(), json!([e]));
                        problems.retain(|p| !p.starts_with("originQuery"));
                    }
                    if sub["featureType"] == "mateConnector"
                        && params.get("originQuery").is_none_or(|v| v.as_array().is_none_or(Vec::is_empty))
                        && let Some(at) = sub["featureId"].as_str().and_then(|id| self.connector_frames.get(id)).and_then(connector_at_frame)
                    {
                        params = at;
                        problems.retain(|p| !p.starts_with("originQuery"));
                    }
                    if let Some(oid) = sub["featureId"].as_str() {
                        if sub["featureType"] == "cPoint" {
                            self.sub_points.insert(oid.to_string(), params);
                        } else {
                            self.sub_params.insert(oid.to_string(), params);
                        }
                    }
                }
                Err(e) => {
                    // (Its origin not translated: on live's frame when fetched, asm-corexy's Transforms.)
                    let id = sub["featureId"].as_str().filter(|_| sub["featureType"] == "mateConnector");
                    match id.and_then(|id| Some((id, connector_at_frame(self.connector_frames.get(id)?)?))) {
                        Some((id, at)) => {
                            self.sub_params.insert(id.to_string(), at);
                        }
                        None => step.problems.push(format!("its in-feature {}: not translated: {e}", sub["featureType"].as_str().unwrap_or("?"))),
                    }
                }
            }
            step.problems.extend(problems.into_iter().map(|p| format!("its in-feature {}: {p}", sub["featureType"].as_str().unwrap_or("?"))));
        }
        // An in-context entity (Onshape's frozen copy of the assembly's geometry; its blob isn't fetched): live's bodies
        // rebuilt from their faces and edges (`context.jsonl`: an Extrude of one extrudes it, asm-isaac-ball 1b88ff's
        // Extrude 3; a sketch's constraints to them find them).
        let sketch = f["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketch"));
        let in_context = |s: &&Value| s["featureType"] == "importForeign" && s["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "isInContext" && p["value"] == true);
        let mut from_refs: Option<Vec<String>> = None;
        for oid in f["subFeatures"].as_array().into_iter().flatten().filter(in_context).filter_map(|s| s["featureId"].as_str()) {
            // No context.jsonl for it, but its edges in refs.jsonl (the sketch's Uses of them: c2-sm-rocker-enclosure-sm's
            // Sketch 4 projects four in-context holes onto a face of the part): those, once for the sketch.
            if sketch && !self.context_entities.iter().any(|l| l["subFeature"] == oid) {
                if from_refs.is_none() {
                    from_refs = Some(self.context_from_refs(k).unwrap_or_default());
                }
                if let Some(first) = from_refs.as_ref().and_then(|ids| ids.first()) {
                    self.feature_ids.insert(oid.to_string(), first.clone());
                    continue;
                }
            }
            // A sketch's plane: live's planar face (its edges split the sketch's regions, as live's), else a face on
            // live's sketch frame, live's other bodies besides it.
            let made = match self.context_bodies(oid) {
                // (Points only: the sketch's plane is none of them, its own.)
                Ok((ids, false)) if sketch && !self.context_points_only(oid) => self.in_context_face(f["featureId"].as_str().unwrap_or("")).map(|plane| [vec![plane], ids].concat()),
                Err(e) if sketch => {
                    if self.context_entities.iter().any(|l| l["subFeature"] == oid) {
                        step.problems.push(format!("its in-context entity: {e}"));
                    }
                    self.in_context_face(f["featureId"].as_str().unwrap_or("")).map(|plane| vec![plane])
                }
                other => other.map(|(ids, _)| ids),
            };
            match made {
                Ok(ids) => {
                    if let Some(first) = ids.first() {
                        self.feature_ids.insert(oid.to_string(), first.clone());
                    }
                    self.context_helpers.extend(ids);
                }
                Err(e) => step.problems.push(format!("its in-context entity: {e}")),
            }
        }
        let made = if f["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketch")) {
            self.sketch(k, &f, &mut step.problems)
        } else if f["featureType"] == "importForeign" {
            self.import_foreign(&f)
        } else {
            self.feature(k, &f, &mut step.problems)
        };
        match made {
            Ok((id, status, message)) => {
                if let Some(oid) = f["featureId"].as_str() {
                    self.feature_ids.insert(oid.to_string(), id.clone());
                }
                if !self.config_inputs.is_empty() {
                    self.configure_params(k, &f, &id, &mut step.problems);
                }
                if self.suppressed_by_default(&f) {
                    match self.call("feature_suppress", json!({ "features": [id.clone()], "suppressed": true })) {
                        Ok(_) => step.suppressed = true,
                        Err(e) => step.problems.push(format!("suppressed: {e}")),
                    }
                }
                // Its suppression configured (live's `BTMSuppressionStateConfigured`): each configuration's.
                let state = &f["suppressionState"];
                if let Some(input) = state["configurationParameterId"].as_str().filter(|i| self.config_inputs.contains(*i))
                    && let Err(e) = self.configure_values(k, json!({ "feature": id, "param": "suppressed" }), input, state)
                {
                    step.problems.push(format!("suppression: not configured ({e})"));
                }
                if f["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketch")) {
                    step.frame = self.frame_difference(&f, &id);
                }
                step.ours = Some(id);
                step.status = Some(status);
                step.message = message;
            }
            Err(e) => step.problems.insert(0, format!("not built: {e}")),
        }
        step
    }

    /// An in-context entity under sketch `sketch`: a face on live's sketch frame (its normal the sketch's), imported
    /// as an Import feature.
    fn in_context_face(&mut self, sketch: &str) -> Result<String, String> {
        use glam::{DVec2, DVec3};
        use noshape_kernel as k;
        // (Live's fetch leaves an in-context sketch's frame out: fitted from where its curves lie in live's sketch bodies,
        // asm-scissor-lift's and asm-suspension's brackets. Only here: elsewhere a sketch without a fetched frame is drawn
        // in its own coordinates, which a fitted frame would move.)
        let fitted = || {
            let bodies = self.sketch_bodies.iter().find(|s| s["featureId"] == sketch)?;
            frame_from_bodies(self.features.iter().find(|f| f["featureId"] == sketch)?, bodies)
        };
        let [o, x, y] = self.frames.get(sketch).copied().or_else(fitted).ok_or("live's sketch frame wasn't fetched")?;
        let (o, x, y) = (DVec3::from(o), DVec3::from(x), DVec3::from(y));
        let corners = [DVec2::new(-0.5, -0.5), DVec2::new(0.5, -0.5), DVec2::new(0.5, 0.5), DVec2::new(-0.5, 0.5)];
        let square: Vec<k::Segment2d> = (0..4).map(|i| k::Segment2d::Line { a: corners[i], b: corners[(i + 1) % 4] }).collect();
        let face = k::make_face_2d(&k::Plane::new(o, x.cross(y), x), &square, &[]).map_err(|e| e.to_string())?;
        let brep = String::from_utf8(face.to_brep_bytes().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let r = self.call("feature_add", json!({ "type": "importForeign", "name": "In context entity", "params": { "blobData": brep, "isInContext": true } }))?;
        r["feature"].as_str().map(str::to_string).ok_or_else(|| "feature_add gave no id".into())
    }

    /// The in-context edges sketch `k` uses as refs.jsonl gives them (the lines live's sketch made itself: lines and full
    /// circles), imported as one in-context entity; none: an error.
    fn context_from_refs(&mut self, k: usize) -> Result<Vec<String>, String> {
        use noshape_kernel as kn;
        let mut keys: Vec<&(usize, String)> = self.refs.keys().filter(|key| key.0 == k).collect();
        keys.sort();
        let edges = self_made_edges(keys.into_iter().map(|key| &self.refs[key]))?;
        if edges.is_empty() {
            return Err("no edges of it in refs.jsonl".into());
        }
        let brep = String::from_utf8(kn::Shape::compound(&edges).to_brep_bytes().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let r = self.call("feature_add", json!({ "type": "importForeign", "name": "In context entity", "params": { "blobData": brep, "isInContext": true } }))?;
        let id = r["feature"].as_str().map(str::to_string).ok_or("feature_add gave no id")?;
        self.context_helpers.push(id.clone());
        Ok(vec![id])
    }

    /// In-context sub-feature `sub`'s bodies as live evaluated them (`context_entities`), each imported: a planar sheet
    /// of one face as that face (its edges chained into loops in its plane, the largest its outer one), a point body
    /// as its vertex, any other body as its edges. The Import with a face first (the one its "created by" queries take; with whether there is
    /// one), then the others.
    fn context_bodies(&mut self, sub: &str) -> Result<(Vec<String>, bool), String> {
        let lines: Vec<Value> = self.context_entities.iter().filter(|l| l["subFeature"] == sub).cloned().collect();
        if lines.is_empty() {
            return Err("live's geometry of it wasn't fetched (<element>.context.jsonl)".into());
        }
        let mut bodies: Vec<&str> = Vec::new();
        for b in lines.iter().filter_map(|l| l["body"].as_str()) {
            if !bodies.contains(&b) {
                bodies.push(b);
            }
        }
        let mut shapes: Vec<(bool, noshape_kernel::Shape)> = Vec::new();
        let mut problems: Vec<String> = Vec::new();
        for body in bodies {
            let of: Vec<&Value> = lines.iter().filter(|l| l["body"] == body).collect();
            let edges: Vec<&Value> = of.iter().copied().filter(|l| l["kind"] == "EDGE").collect();
            let faces: Vec<&Value> = of.iter().copied().filter(|l| l["kind"] == "FACE").collect();
            let planar = matches!(faces.as_slice(), [f] if f["surfaceType"] == "PLANE");
            // A point body: its vertex (asm-keyboard-pattern 2bb133's Plane 1 goes through one); a body of vertices only
            // whatever live's bodyType says (a66ca5's Sketch 3: "?").
            let vertices_only = of.iter().any(|l| l["kind"] == "VERTEX") && !of.iter().any(|l| l["kind"] == "EDGE" || l["kind"] == "FACE");
            if vertices_only || of.iter().any(|l| l["kind"] == "BODY" && l["bodyType"] == "POINT") {
                let mut vertices: Vec<noshape_kernel::Shape> = of.iter().filter(|l| l["kind"] == "VERTEX").filter_map(|l| noshape_kernel::make_vertex(glam::DVec3::from(f3(&l["point"])?)).ok()).collect();
                match vertices.len() {
                    0 => problems.push(format!("body {body}: no vertex")),
                    1 => shapes.push((false, vertices.remove(0))),
                    _ => shapes.push((false, noshape_kernel::Shape::compound(&vertices))),
                }
                continue;
            }
            let made = match faces.as_slice() {
                _ if planar => context_face(faces[0], &edges).map(|f| (true, f)),
                [f] if f["surfaceType"] == "CYLINDER" => context_cylinder(&edges).map(|f| (true, f)),
                _ => Err(String::new()),
            };
            match made.or_else(|_| context_wire(&edges).map(|w| (false, w))) {
                Ok(shape) => shapes.push(shape),
                Err(e) => problems.push(format!("body {body}: {e}")),
            }
        }
        if shapes.is_empty() {
            return Err(problems.join("; "));
        }
        shapes.sort_by_key(|(face, _)| !face);
        let has_face = shapes[0].0;
        let mut ids = Vec::new();
        for (_, shape) in shapes {
            let brep = String::from_utf8(shape.to_brep_bytes().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            let r = self.call("feature_add", json!({ "type": "importForeign", "name": "In context entity", "params": { "blobData": brep, "isInContext": true } }))?;
            ids.push(r["feature"].as_str().map(str::to_string).ok_or("feature_add gave no id")?);
        }
        Ok((ids, has_face))
    }

    /// After the last feature: the in-context entities' stand-ins deleted (Onshape's are no parts).
    pub fn finish(&mut self) -> Vec<String> {
        if self.context_helpers.is_empty() {
            return Vec::new();
        }
        let mut bodies: Vec<String> = Vec::new();
        for f in self.context_helpers.clone() {
            let r = match self.call("query_entities", json!({ "kind": "faces", "created_by": f, "limit": 100 })) {
                Ok(r) => r,
                Err(e) => return vec![format!("in-context entities: {e}")],
            };
            for b in r["faces"].as_array().into_iter().flatten().filter_map(|e| e["part"].as_str()) {
                if !bodies.iter().any(|x| x == b) {
                    bodies.push(b.to_string());
                }
            }
        }
        match self.call("feature_add", json!({ "type": "deleteBodies", "name": "In context entities", "params": { "entities": bodies } })) {
            Ok(_) => Vec::new(),
            Err(e) => vec![format!("in-context entities not deleted: {e}")],
        }
    }

    /// Whether in-context sub-feature `sub`'s bodies (live's context.jsonl) are all points.
    fn context_points_only(&self, sub: &str) -> bool {
        let lines: Vec<&Value> = self.context_entities.iter().filter(|l| l["subFeature"] == sub).collect();
        !lines.is_empty() && lines.iter().all(|l| l["kind"] == "VERTEX" || (l["kind"] == "BODY" && l["bodyType"] != "WIRE" && l["bodyType"] != "SHEET" && l["bodyType"] != "SOLID"))
    }

    /// An Import feature: live's file imported as the Import dialog does (a
    /// Part Studio of its own, its Import feature first), the features
    /// after it then built in that Part Studio.
    fn import_foreign(&mut self, f: &Value) -> Result<(String, String, Option<String>), String> {
        let param = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id).cloned().unwrap_or(Value::Null);
        // The file: `foreignId`, else (an assembly corpus' studio) the blob element of `blobData`'s namespace
        // ("e<element>::m<microversion>").
        let blob = param("blobData")["namespace"].as_str().and_then(|n| n.strip_prefix('e')).and_then(|n| n.split("::").next()).map(str::to_string);
        // (An empty `foreignId` is none: asm-keyboard-pattern studio 46fe1d's Import 1.)
        let id = param("foreignId")["foreignId"].as_str().filter(|i| !i.is_empty()).map(str::to_string).or(blob).ok_or("no foreignId")?;
        let file = self.foreign.get(&id).cloned().ok_or_else(|| format!("its file {id} not fetched"))?;
        let path = file["path"].as_str().ok_or_else(|| format!("its file {id}: no path"))?;
        if !self.feature_ids.is_empty() {
            return Err("an Import after other features (ours imports into a Part Studio of its own)".into());
        }
        let y_up = file["placed"] != true && param("yAxisIsUp")["value"].as_bool() == Some(true);
        // `flatten` (an assembly's instances as placed parts of one Part Studio, live c2-gamma-imported): ours is
        // the dialog's single Part Studio.
        let flatten = param("flatten")["value"].as_bool() == Some(true);
        let r = self.call("import_files", json!({ "files": [path], "y_up": y_up, "keep_files": false, "combine": flatten }))?;
        // (A native assembly zip also makes an Assembly: the Import feature is its Part Studio's.)
        let studio = r["tabs"].as_array().into_iter().flatten().find(|t| t["kind"] == "Part Studio").and_then(|t| t["id"].as_str());
        self.tab = Some(studio.or(r["first"].as_str()).ok_or("the import made no Part Studio")?.to_string());
        let list = self.call("feature_list", json!({}))?;
        let first = &list["features"][0];
        let ours = first["id"].as_str().ok_or("the import's Part Studio has no feature")?.to_string();
        Ok((ours, first["status"].as_str().unwrap_or("Ok").to_string(), first["message"].as_str().map(str::to_string)))
    }

    /// Our sketch's frame against live's (`sketches`): origin within 1e-9 m,
    /// x and normal within 1e-9.
    fn frame_difference(&mut self, f: &Value, ours: &str) -> Option<String> {
        let [lo, lx, ly] = *self.frames.get(f["featureId"].as_str()?)?;
        let g = self.call("sketch_get", json!({ "sketch": ours })).ok()?;
        let k = per_unit(&g["units"]);
        let (o, x, n) = (f3(&g["frame"]["origin"])?.map(|c| c * k), f3(&g["frame"]["x"])?, f3(&g["frame"]["normal"])?);
        let ln = [lx[1] * ly[2] - lx[2] * ly[1], lx[2] * ly[0] - lx[0] * ly[2], lx[0] * ly[1] - lx[1] * ly[0]];
        let off = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max);
        let r = |v: [f64; 3]| v.map(|c| (c * 1e6).round() / 1e6 + 0.0);
        (off(o, lo) > 1e-9 || off(x, lx) > 1e-9 || off(n, ln) > 1e-9).then(|| {
            format!("sketch frame origin {:?} mm, x {:?}, normal {:?}; live {:?} mm, {:?}, {:?}", r(o.map(|c| c * 1e3)), r(x), r(n), r(lo.map(|c| c * 1e3)), r(lx), r(ln))
        })
    }

    /// A non-sketch feature through feature_add, its parameters by name.
    /// Feature `f` (live's JSON) translated: our type and parameters.
    fn feature_params(&mut self, k: usize, f: &Value, problems: &mut Vec<String>) -> Result<(String, Map<String, Value>), String> {
        let ty = f["featureType"].as_str().ok_or("no featureType")?;
        // A custom feature: its namespace names the Feature Studio ("e<element id>::m<microversion>").
        // "e<element>::m<microversion>", or another document's version
        // "d<document>::v<version>::e<element>::m<microversion>".
        // The studio at the microversion the feature was made with
        // (studios/<eid>@<microversion>.fs) when live fetched it, else its head.
        let element = |n: &str| n.split("::").find_map(|p| p.strip_prefix('e')).map(str::to_string);
        let version = |n: &str| n.split("::").find_map(|p| p.strip_prefix('m')).map(str::to_string);
        let studio = |n: &str| element(n).and_then(|e| version(n).and_then(|m| self.studios.get(&format!("{e}@{m}"))).or_else(|| self.studios.get(&e)));
        let custom = f["namespace"].as_str().filter(|n| !n.is_empty()).map(|n| match studio(n) {
            // Ours: `custom:<tab id>:<feature name>` (model-data custom::type_id).
            Some(tab) => Ok(format!("custom:{tab}:{ty}")),
            None => Err(format!("custom feature `{ty}` from a Feature Studio not in features.json ({n})")),
        });
        let owned;
        let ty = match custom {
            Some(Ok(t)) => {
                owned = t;
                owned.as_str()
            }
            Some(Err(e)) => return Err(e),
            None => ty,
        };
        let schema = self.call("feature_schema", json!({ "type": ty, "all": true })).map_err(|e| format!("feature type `{ty}` is not in noshape ({e})"))?;
        let known: Vec<String> = schema["params"]["properties"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        let mut params = Map::new();
        let mut unknown = Vec::new();
        let mut failed: Vec<(String, String)> = Vec::new();
        let given: Vec<&str> = f["parameters"].as_array().into_iter().flatten().filter_map(|p| p["parameterId"].as_str()).collect();
        let mut tolerances = 0;
        // A Hole before V2: its standard is today's table for its units and
        // style (std hole.fs picks it so).
        // (A V2 Hole by its `isV2`'s value: a pre-V2 one may carry it false, asm-config-assembly studio 08590a's Hole 3,
        // ISO 5 Drilled.)
        let is_v2 = f["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "isV2" && p["value"] == json!(true));
        // Its units: given, else its standard's (ANSI inch, ISO metric).
        let legacy_inch = {
            let param = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id);
            match param("unitsSystem").and_then(|p| p["value"].as_str()) {
                Some(u) => u == "INCH",
                None => param("standardTappedOrClearance").is_some_and(|p| p["value"]["standard"] == "ANSI"),
            }
        };
        let legacy_version = ty == "hole" && f["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "holeVersion" && p["value"] == "LEGACY");
        let legacy_table = (ty == "hole" && !is_v2).then(|| {
            let value = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id).and_then(|p| p["value"].as_str());
            match (legacy_inch, value("style").is_none_or(|s| s == "SIMPLE")) {
                (true, true) => "ansiHoleTableEx",
                (true, false) => "ansiHoleTable",
                (false, true) => "isoHoleTableEx",
                (false, false) => "isoHoleTable",
            }
        });
        for p in f["parameters"].as_array().into_iter().flatten() {
            let Some(id) = p["parameterId"].as_str() else { continue };
            // (asVersion where noshape keeps it: the Loft, whose start rule changed between versions.)
            if INTERNAL.contains(&id) && !(id == "asVersion" && known.iter().any(|n| n == id)) {
                continue;
            }
            // Its "Custom" standard (std's tappedOrClearanceHoleTable): no
            // table, whatever its units.
            if legacy_table.is_some() && id == "standardTappedOrClearance" && p["value"]["standard"] == "Custom" {
                for table in ["ansiHoleTableEx", "ansiHoleTable", "isoHoleTableEx", "isoHoleTable"] {
                    params.insert(table.into(), json!([]));
                }
                continue;
            }
            let renamed;
            let (p, id) = match legacy_table {
                Some(table) if id == "standardTappedOrClearance" && !given.contains(&table) => {
                    let mut q = p.clone();
                    q["parameterId"] = json!(table);
                    renamed = q;
                    (&renamed, table)
                }
                _ => (p, id),
            };
            // A legacy parameter beside its newer version (Hole `style` /
            // `styleV2`): the newer one counts.
            // (A LEGACY hole runs on the unsuffixed ones: `upgrade` maps them.)
            let legacy_value = legacy_version && LEGACY_HOLE_VALUES.contains(&id);
            if ty == "hole" && !legacy_value && (given.contains(&format!("{id}V2").as_str()) || given.contains(&format!("{id}V3").as_str())) {
                continue;
            }
            if !known.iter().any(|n| n == id) && ty == "hole" {
                // A Hole saved by an older std keeps its earlier parameters
                // beside the V3 ones; tolerances don't change the geometry.
                // (`locationSignatures`: the dialog's editing logic; `holeDepthMultiple`: a tolerance's label.)
                if ["Tolerance", "Precision", "holeClass", "toleranceMatching", "locationSignatures", "holeDepthMultiple"].iter().any(|w| id.contains(w)) {
                    tolerances += 1;
                    continue;
                }
                // The pre-V2 Hole's standards (std hole.fs: `!isV2` branch).
                if ["standardTappedOrClearance", "standardBlindInLast"].contains(&id) && is_v2 {
                    continue;
                }
                let stem = id.trim_end_matches("V2");
                if !legacy_value && (given.contains(&format!("{stem}V3").as_str()) || given.contains(&format!("{stem}V2").as_str()) && known.iter().any(|n| *n == format!("{stem}V2"))) {
                    continue;
                }
            }
            match self.param(k, p) {
                Ok(None) => {}
                Ok(Some(v)) if !known.iter().any(|n| n == id) => {
                    // Kept for `upgrade`, which maps older ids onto ours.
                    params.insert(id.to_string(), v);
                    unknown.push(id.to_string());
                }
                Ok(Some(v)) => match lookup_path_in_level_order(ty, id, v) {
                    Ok(v) => {
                        params.insert(id.to_string(), v);
                    }
                    Err(e) => problems.push(format!("{id}: {e}")),
                },
                Err(e) => failed.push((id.to_string(), e)),
            }
        }
        problems.extend(failed.into_iter().filter(|(id, _)| shown(ty, &params, id)).map(|(id, e)| format!("{id}: {e}")));
        problems.append(&mut self.partial);
        // A pre-V2 Hole without units: its standard's, for its table to count.
        if legacy_table.is_some() && !given.contains(&"unitsSystem") && known.iter().any(|n| n == "unitsSystem") {
            params.insert("unitsSystem".into(), json!(if legacy_inch { "INCH" } else { "METRIC" }));
        }
        if tolerances > 0 {
            problems.push(format!("{tolerances} tolerance / precision fields not translated (no effect on the geometry)"));
        }
        // A connector on the face a sketch's circle imprints (ours: the
        // sketch region): on the circle itself, the same centre and normal.
        if ty == "mateConnector"
            && let Some(Value::Array(ids)) = params.get("originQuery").cloned()
        {
            let on: Vec<Value> = ids.iter().map(|id| id.as_str().filter(|i| i.starts_with("region:")).and_then(|r| self.region_curve(r)).map(Value::from).unwrap_or_else(|| id.clone())).collect();
            params.insert("originQuery".into(), Value::Array(on));
        }
        upgrade(ty, &mut params, &mut unknown);
        if !unknown.is_empty() {
            problems.push(format!("parameters not in noshape's {ty}: {}", unknown.join(", ")));
        }
        // Parameters Onshape didn't store take the feature's defaults, as
        // Onshape regenerates them (not our dialog's choices: a Remove
        // extrude's side, a merge scope).
        // Except where std treats a missing one otherwise: no `defaultScope`
        // is "Merge with all" (boolean.fs fills it true).
        for (id, prop) in schema["params"]["properties"].as_object().into_iter().flatten() {
            if params.contains_key(id) || given.contains(&id.as_str()) {
                continue;
            }
            let missing = if id == "defaultScope" { Some(json!(true)) } else { prop.get("default").filter(|d| !d.is_null()).cloned() };
            if let Some(d) = missing {
                params.insert(id.clone(), d);
            }
        }
        Ok((ty.to_string(), params))
    }

    /// Placeholders of in-feature mate connectors in a translated selection, replaced by the connector's parameters.
    fn place_sub_features(&self, v: &mut Value) {
        match v {
            Value::String(id) => {
                if let Some(params) = id.strip_prefix(SUB_FEATURE).and_then(|oid| self.sub_params.get(oid)) {
                    *v = json!({ "mate_connector": params });
                } else if let Some(params) = id.strip_prefix(SUB_POINT).and_then(|oid| self.sub_points.get(oid)) {
                    *v = json!({ "point": params });
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|x| self.place_sub_features(x)),
            Value::Object(o) => o.values_mut().for_each(|x| self.place_sub_features(x)),
            _ => {}
        }
    }

    /// Profiles live stores as a sketch's region query are the sketch, whichever regions a changed size gives it
    /// (bearing-block-takumi's Extrude 1), when ours are all of its regions now.
    fn keep_whole_sketches(&mut self, ty: &str, f: &Value, params: &mut Map<String, Value>) {
        let id = match ty {
            "extrude" | "revolve" => "entities",
            "sweep" => "profiles",
            _ => return,
        };
        let queries: Vec<&Value> = f["parameters"].as_array().into_iter().flatten().filter(|p| p["parameterId"] == id).flat_map(|p| p["queries"].as_array().into_iter().flatten()).collect();
        for q in queries {
            let asked = match q["queryString"].as_str().filter(|t| !t.is_empty()) {
                Some(text) => sketch_region_query(text).map(|(sketch, _)| sketch),
                None if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualSketchRegionQuery")) => q["featureId"].as_str(),
                None => None,
            };
            let Some(ours) = asked.and_then(|sketch| self.feature_ids.get(sketch)).cloned() else { continue };
            let Some(g) = self.sketch_geometry(&ours) else { continue };
            let Some(Value::Array(picked)) = params.get_mut(id) else { return };
            let all: Vec<&Value> = g["regions"].as_array().into_iter().flatten().filter(|r| r["imprinted"] != true && r["inner"] != true).map(|r| &r["id"]).collect();
            let prefix = format!("region:{ours}:");
            let of_sketch = |v: &Value| v.as_str().is_some_and(|v| v.starts_with(&prefix));
            if all.is_empty() || !all.iter().all(|r| picked.contains(r)) || !picked.iter().filter(|v| of_sketch(v)).all(|v| all.contains(&v)) {
                continue;
            }
            let at = picked.iter().position(of_sketch).unwrap_or(0);
            picked.retain(|v| !of_sketch(v));
            picked.insert(at, json!(format!("sketch:{ours}")));
        }
    }

    /// Feature `f` added after features 0 … k−1: its id, status and message.
    fn feature(&mut self, k: usize, f: &Value, problems: &mut Vec<String>) -> Result<(String, String, Option<String>), String> {
        let (ty, mut params) = match f["featureType"].as_str() {
            Some("importDerived") => self.derived_params(k, f, problems)?,
            Some("derivedMirror") => self.derived_mirror_params(f, problems)?,
            _ => self.feature_params(k, f, problems)?,
        };
        // Its in-feature mate connectors, by their placeholders in its selections.
        for v in params.values_mut() {
            self.place_sub_features(v);
        }
        let ty = ty.as_str();
        self.keep_whole_sketches(ty, f, &mut params);
        let mut args = json!({ "type": ty, "params": params });
        // "#featureName": Onshape's placeholder for the default name.
        if let Some(n) = f["name"].as_str().filter(|n| !n.starts_with('#')) {
            args["name"] = json!(n);
        }
        // A parameter we reject: reported, and the feature added without it.
        let r = loop {
            // NOSHAPE_PARITY_TRACE=1: each feature as sent (to tell our
            // translation's changes from the evaluation's).
            if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                eprintln!("TRACE feature_add {args}");
            }
            self.ctx.saved_features = true;
            let r = self.call_as(f["featureId"].as_str(), "feature_add", args.clone());
            self.ctx.saved_features = false;
            match r {
                Ok(r) => break r,
                Err(e) => {
                    let v: Value = serde_json::from_str(&e).unwrap_or(Value::Null);
                    let Some(param) = v["param"].as_str().and_then(|p| p.strip_prefix("params.")).map(|p| p.split(['.', '[']).next().unwrap_or(p).to_string()) else { return Err(e) };
                    // More than the dialog picks: live's one query names them all (c2-cov2-sm-corner-break-relief-joint's
                    // Joint rip edge: qClosestTo gives the rip's two sides, one joint); the first ones, as a pick.
                    let most = v["message"].as_str().and_then(|m| m.split("takes at most ").nth(1)).and_then(|m| m.split(' ').next()).and_then(|n| n.parse::<usize>().ok());
                    if let (Some(n), Some(items)) = (most, args["params"][param.as_str()].as_array_mut())
                        && items.len() > n
                    {
                        items.truncate(n);
                        continue;
                    }
                    if args["params"].as_object_mut().and_then(|m| m.remove(&param)).is_none() {
                        return Err(e);
                    }
                    problems.push(format!("{param}: rejected ({})", v["message"].as_str().unwrap_or(&e)));
                }
            }
        };
        let st = &r["feature_status"];
        Ok((r["feature"].as_str().unwrap_or("").to_string(), st["status"].as_str().unwrap_or("").to_string(), st["message"].as_str().map(str::to_string)))
    }

    /// A Derived mirror's (the one feature of an assembly Mirror's "<Part Studio>-Mirrored" studio): its source Part
    /// Studio, built in a tab of ours as a Derived's (asm-corexy's fc2fa8 / 9e085d, "Part 1-Mirrored").
    fn derived_mirror_params(&mut self, f: &Value, problems: &mut Vec<String>) -> Result<(String, Map<String, Value>), String> {
        let studio = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "partStudio").cloned().unwrap_or(Value::Null);
        let namespace = studio["namespace"].as_str().unwrap_or("");
        let element = namespace.split("::").find_map(|s| s.strip_prefix('e')).ok_or_else(|| format!("Derived mirror: no source element in {namespace:?}"))?.to_string();
        let key = derived_key(namespace, &element);
        if !self.derived_built.contains_key(&key) {
            let built = self.derived_source(&element, problems)?;
            self.derived_built.insert(key.clone(), built);
        }
        let mut params = Map::new();
        params.insert("partStudio".into(), json!(self.derived_built[&key].0));
        Ok(("derivedMirror".into(), params))
    }

    /// A Derived feature's parameters: its source Part Studio (`buildFunction`'s element, fetched beside the
    /// document) built in a tab of ours on first use, its parts ours of that tab's (live's part ids at the source's
    /// end state).
    fn derived_params(&mut self, k: usize, f: &Value, problems: &mut Vec<String>) -> Result<(String, Map<String, Value>), String> {
        let param = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id).cloned().unwrap_or(Value::Null);
        // (The new Derived, `newUI`: a `partStudio` reference with its own `partQuery`; the old one: `buildFunction` and
        // `parts`.)
        let studio = param("partStudio");
        let build = if studio.is_null() { param("buildFunction") } else { studio.clone() };
        let namespace = build["namespace"].as_str().unwrap_or("");
        // No source at all: live's ERROR "Select entities from another Part Studio." (c2-fan-blade-sweep's source's
        // Derived 1), ours the same.
        if namespace.is_empty() {
            return Ok(("importDerived".into(), Map::new()));
        }
        let element = namespace.split("::").find_map(|s| s.strip_prefix('e')).ok_or_else(|| format!("Derived: no source element in {namespace:?}"))?.to_string();
        let key = derived_key(namespace, &element);
        if !self.derived_built.contains_key(&key) {
            let built = self.derived_source(&element, problems)?;
            self.derived_built.insert(key.clone(), built);
        }
        let (tab, parts) = self.derived_built[&key].clone();
        let mut ours = Vec::new();
        let part_query = if studio.is_null() { param("parts") } else { studio["partQuery"].clone() };
        for q in part_query["queries"].as_array().into_iter().flatten() {
            // (qEverything(EntityType.BODY)'s ids start with the source's default bodies, its origin and planes, which
            // aren't parts: live 2340, c2-fan-blade-sweep's Derived 2.)
            let everything = q["queryString"].as_str().is_some_and(|s| s.contains("qEverything(EntityType.BODY)"));
            // A sketch's bodies (`qCreatedBy(<sketch>, BODY)`): ours its sketch (asm-keyboard-pattern's Derived 1 brings
            // in the source's Sketch 1, whose region Plane 2 offsets from).
            if let Some(sketch) = q["featureId"].as_str().and_then(|s| parts.get(&format!("sketch:{s}"))) {
                if !ours.contains(sketch) {
                    ours.push(sketch.clone());
                }
                continue;
            }
            for id in q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                match parts.get(id) {
                    Some(p) => ours.push(p.clone()),
                    None if everything => {}
                    // A source of one part, fetched at another state than the Derived's pin (its part ids others):
                    // that part, once (asm-keyboard-pattern's Derived 1 names 8 ids, live brings in the one part).
                    None if parts.keys().filter(|k| !k.starts_with("sketch:")).count() == 1 => {
                        let only = parts.iter().find(|(k, _)| !k.starts_with("sketch:")).map(|(_, p)| p.clone()).unwrap_or_default();
                        if !ours.contains(&only) {
                            self.notes.push(format!("Derived: the source's part {id} taken as its only part"));
                            ours.push(only);
                        }
                    }
                    None => return Err(format!("Derived: the source's part {id} not built")),
                }
            }
        }
        // Its sketches (ours keeps their ids), their geometry read in the source's tab.
        let sketches: Vec<String> = ours.iter().filter_map(|b| b.strip_prefix("body:")?.strip_suffix(&format!(".{}", u32::MAX)).map(str::to_string)).collect();
        self.sketch_tabs.extend(sketches.iter().map(|s| (s.clone(), tab.clone())));
        if let Some(oid) = f["featureId"].as_str().filter(|_| !sketches.is_empty()) {
            self.derived_sketches.insert(oid.to_string(), sketches);
        }
        let mut params = Map::new();
        params.insert("partStudio".into(), json!(tab));
        params.insert("parts".into(), json!(ours));
        // Placed at its locations (mate connectors, often its own in-feature one), the source's origin or its mate
        // connector by index on each (asm-keyboard-pattern's Derived 1 turns the source's sketch onto 2bb133's face).
        let location = param("location");
        if location["queries"].as_array().is_some_and(|q| !q.is_empty()) {
            match self.param(k, &location) {
                Ok(Some(v)) => {
                    params.insert("location".into(), v);
                }
                Ok(None) => {}
                Err(e) => problems.push(format!("location: {e}")),
            }
            // (Index −1: no base mate connector picked, the source's origin: asm-robotic-arm studio 07d06e.)
            let index = param("mateConnectorIndex")["expression"].as_str().map(str::to_string);
            let none = index.as_deref().is_some_and(|i| i.trim().starts_with('-'));
            if let Some(placement) = param("placement")["value"].as_str() {
                params.insert("placement".into(), json!(if none { "AT_ORIGIN" } else { placement }));
            }
            if let Some(i) = index.filter(|_| !none) {
                params.insert("mateConnectorIndex".into(), json!(i));
            }
        }
        Ok(("importDerived".into(), params))
    }

    /// The Derived source `element` translated into a new Part Studio tab of ours: its tab and live's part ids
    /// (at its end) → ours.
    fn derived_source(&mut self, element: &str, problems: &mut Vec<String>) -> Result<(String, HashMap<String, String>), String> {
        let src = self.derived_sources.get(element).cloned().ok_or_else(|| format!("Derived: Part Studio {element} of another document not fetched"))?;
        let lines: Vec<Value> = src["live"].as_array().cloned().unwrap_or_default();
        // Ours stays in its own tab whatever tab the new one becomes.
        if self.tab.is_none() {
            let info = self.call("document_info", json!({}))?;
            self.tab = info["tabs"].as_array().into_iter().flatten().find(|t| t["kind"] == "Part Studio").and_then(|t| t["id"].as_str()).map(str::to_string);
        }
        let name = src["doc"]["name"].as_str().map(str::to_string).unwrap_or_else(|| format!("Derived source {element}"));
        // Its Feature Studios ours already has (the same element of the same document, e.g. at the version both use)
        // are those tabs: a studio fetched alone may import others only the document has.
        let mut doc = src["doc"].clone();
        if let Some(studios) = doc["featureStudios"].as_object_mut() {
            studios.retain(|e, _| !self.studios.keys().any(|k| k == e || k.starts_with(&format!("{e}@"))));
        }
        let parent_studios = self.studios.clone();
        let mut refs = live_refs(&lines, src["refs"].as_str().unwrap_or(""));
        // (Another studio built in the same session: our queries read go.)
        self.query_cache.clear();
        // (Its sketches' bodies, when fetched with it: an assembly's studio.)
        add_sketch_refs(&mut refs, &doc["sketchBodies"], doc["features"].as_array().map(Vec::as_slice).unwrap_or_default());
        let mut t = Translator::open_in(&mut *self.ctx, &name, &doc, refs)?;
        for (e, tab) in parent_studios {
            t.studios.entry(e).or_insert(tab);
        }
        // (Its own Derived's sources, fetched with ours: 4ce5c7's fed22d's b7e381.)
        for (e, src) in &self.derived_sources {
            t.derived_sources.entry(e.clone()).or_insert_with(|| src.clone());
        }
        // (Sources already built, once each down the chains.)
        t.derived_built = self.derived_built.clone();
        for k in 0..t.len() {
            let step = t.step(k);
            if step.ours.is_none() {
                problems.push(format!("its source's {} not built: {}", step.name, step.problems.join("; ")));
            } else {
                problems.extend(step.problems.iter().map(|p| format!("its source's {}: {p}", step.name)));
            }
        }
        problems.extend(t.finish().into_iter().map(|p| format!("its source: {p}")));
        for (e, b) in std::mem::take(&mut t.derived_built) {
            self.derived_built.entry(e).or_insert(b);
        }
        let tab = t.tab.clone().ok_or("Derived: the source's tab")?;
        let parts = t.source_parts(&lines, &doc)?;
        problems.extend(t.notes.iter().map(|n| format!("its source: {n}")));
        self.custom_failures.extend(t.custom_failures.iter().cloned());
        Ok((tab, parts))
    }

    /// This studio as a Derived's source: live's part ids at its end (`lines`, live's per-feature lines) → ours, and
    /// its sketches' (`sketch:<live feature id>`) → their sketch bodies.
    fn source_parts(&mut self, lines: &[Value], doc: &Value) -> Result<HashMap<String, String>, String> {
        let last = lines.iter().rfind(|l| l.get("index").is_some()).cloned().unwrap_or(Value::Null);
        let mut parts = HashMap::new();
        // By live's geometry for the part, else by its name (ours are named as Onshape's).
        let named = self.call("query_parts", json!({}))?;
        for p in last["parts"].as_array().into_iter().flatten() {
            let Some(id) = p["partId"].as_str() else { continue };
            let by_name = || named["parts"].as_array().into_iter().flatten().find(|o| o["name"] == p["name"]).and_then(|o| o["id"].as_str()).map(str::to_string);
            match self.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": [id] })).ok().as_deref() {
                Some([one]) => {
                    parts.insert(id.to_string(), one.clone());
                }
                _ => {
                    if let Some(one) = by_name() {
                        parts.insert(id.to_string(), one);
                    }
                }
            }
        }
        // Its sketches, by live's feature id (`sketch:<id>`): ours as a Derived picks one, its sketch body.
        for f in doc["features"].as_array().into_iter().flatten().filter(|f| f["featureType"] == "newSketch") {
            if let Some(ours) = f["featureId"].as_str().and_then(|o| self.feature_ids.get(o)) {
                parts.insert(format!("sketch:{}", f["featureId"].as_str().unwrap_or("")), format!("body:{ours}.{}", u32::MAX));
            }
        }
        Ok(parts)
    }

    /// Sketch entity `e` of sketch `oid` moved to live's solved geometry
    /// (lines, circles, arcs, fit splines, points and texts; `None`: no solve given or no change).
    fn solved_entity(&self, oid: &str, e: &Value) -> Option<Value> {
        let id = e["entityId"].as_str()?;
        let g = self.solved.get(&(oid.to_string(), id.to_string()))?;
        let p2 = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
        let mut out = e.clone();
        let gt = e["geometry"]["btType"].as_str().unwrap_or("");
        match g["entityType"].as_str()? {
            "lineSegment" if gt.starts_with("BTCurveGeometryLine") => {
                // Its ends by their point records: the segment's own may run the other way (c2-sm-louver's 0.9 µm
                // line, stored with its end parameter below its start).
                let end = |which: &str| self.solved.get(&(oid.to_string(), format!("{id}.{which}"))).and_then(|p| p2(&p["point"]));
                let (a, b) = match (end("start"), end("end")) {
                    (Some(a), Some(b)) => (a, b),
                    _ => (p2(&g["startPoint"])?, p2(&g["endPoint"])?),
                };
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                if l < 1e-12 {
                    return None;
                }
                out["geometry"]["pntX"] = json!(a[0]);
                out["geometry"]["pntY"] = json!(a[1]);
                out["geometry"]["dirX"] = json!((b[0] - a[0]) / l);
                out["geometry"]["dirY"] = json!((b[1] - a[1]) / l);
                out["startParam"] = json!(0.0);
                out["endParam"] = json!(l);
            }
            "circle" | "arc" if gt.starts_with("BTCurveGeometryCircle") => {
                let c = p2(&g["center"])?;
                out["geometry"]["xCenter"] = json!(c[0]);
                out["geometry"]["yCenter"] = json!(c[1]);
                out["geometry"]["radius"] = g["radius"].clone();
                // An arc's ends as angles from its xDir, in its sense.
                if g["entityType"] == "arc" {
                    let (xd, yd) = (e["geometry"]["xDir"].as_f64().unwrap_or(1.0), e["geometry"]["yDir"].as_f64().unwrap_or(0.0));
                    let sense = if e["geometry"]["clockwise"].as_bool() == Some(true) { -1.0 } else { 1.0 };
                    let angle = |p: [f64; 2]| {
                        let (u, v) = (p[0] - c[0], p[1] - c[1]);
                        sense * (u * -yd + v * xd).atan2(u * xd + v * yd)
                    };
                    let (t0, mut t1) = (angle(p2(&g["startPoint"])?), angle(p2(&g["endPoint"])?));
                    while t1 <= t0 + 1e-12 {
                        t1 += std::f64::consts::TAU;
                    }
                    out["startParam"] = json!(t0);
                    out["endParam"] = json!(t1);
                }
            }
            // A fit spline's through points and end derivatives (c2-impeller-loft's Stefevenrohr Führung: its stored
            // points 0.5 mm from the arcs its ends are coincident with).
            "interpolatedSplineSegment" if gt.starts_with("BTCurveGeometryInterpolatedSpline") => {
                let pts: Vec<f64> = g["interpolationPoints"].as_array()?.iter().map(p2).collect::<Option<Vec<_>>>()?.concat();
                out["geometry"]["interpolationPoints"] = json!(pts);
                for (key, x, y) in [("startDerivative", "startDerivativeX", "startDerivativeY"), ("endDerivative", "endDerivativeX", "endDerivativeY")] {
                    if let Some(d) = p2(&g[key]) {
                        out["geometry"][x] = json!(d[0]);
                        out["geometry"][y] = json!(d[1]);
                    }
                }
            }
            // A stored B-spline (a Use's) as live re-projected it: its poles (c2-hunting-knife's Sketch 12: the blade's
            // spline edges moved with the arcs beside them). Live's knot list comes cut to the pole count: the stored
            // knots kept when they begin the same.
            "splineSegment" if gt.starts_with("BTCurveGeometrySpline") || gt.starts_with("BTCurveGeometryControlPointSpline") => {
                let pts: Vec<f64> = g["controlPoints"].as_array()?.iter().map(p2).collect::<Option<Vec<_>>>()?.concat();
                let stored = e["geometry"]["controlPoints"].as_array()?.len();
                let knots = |v: &Value| v.as_array().map(|l| l.iter().filter_map(Value::as_f64).collect::<Vec<f64>>()).unwrap_or_default();
                let (ours, live) = (knots(&e["geometry"]["knots"]), knots(&g["knots"]));
                let same = live.len() <= ours.len() && live.iter().zip(&ours).all(|(a, b)| (a - b).abs() < 1e-12);
                if pts.len() != stored || g["degree"] != e["geometry"]["degree"] || !same {
                    return None;
                }
                out["geometry"]["controlPoints"] = json!(pts);
            }
            "point" if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchPoint")) => {
                let p = p2(&g["point"])?;
                out["x"] = json!(p[0]);
                out["y"] = json!(p[1]);
            }
            // A text's box where its constraints put it (c2-valve-config's "6" centred by a MIDPOINT; the stored
            // baseline is where it was typed).
            "sketchText" if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchTextEntity")) => {
                let (start, dir) = (p2(&g["startPoint"])?, p2(&g["direction"])?);
                out["baselineStartX"] = json!(start[0]);
                out["baselineStartY"] = json!(start[1]);
                out["baselineDirectionX"] = json!(dir[0]);
                out["baselineDirectionY"] = json!(dir[1]);
                if let Some(ascent) = g["textAscent"].as_f64() {
                    out["ascent"] = json!(ascent);
                }
            }
            _ => return None,
        }
        Some(out)
    }

    /// Live's Use of model geometry (a PROJECTED entity) as Use makes it, when ours lands where live's is; else
    /// drawn as the other entities.
    /// Returns how far ours lies from live's stored entity (our sketch's metres), for a circle or point; a Use that
    /// doesn't land where live's is stored comes back to be drawn (`moved_uses`).
    fn use_projected(&mut self, oid: &str, id: &str, u: Use, problems: &mut Vec<String>) -> Result<Option<[f64; 2]>, Box<Use>> {
        let map = self.sketch_map;
        let top = |t: &mut Self| t.ctx.doc(None).ok().and_then(|od| od.session.undo_tops().0);
        let mark = top(self);
        let point = u.shape["tool"] == "point";
        let made = if u.intersect { self.call("sketch_intersection", json!({ "sketch": id, "face": u.reference })) } else { self.call("sketch_use", json!({ "sketch": id, "references": [u.reference] })) }.inspect_err(|e| if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() { eprintln!("TRACE use {} {}: {e}", u.eid, u.reference) }).ok();
        // An Intersection's ends are where a face's edges cross the plane: live's and ours part by up to 0.2 µm there
        // (c2-surf-intro-boundary's tail fin profile).
        let tol = if u.intersect { 1e-6 } else { 1e-7 };
        let near = |c: &Value, key: &str, q: [f64; 2], tol: f64| {
            let q = map.local(q);
            // A spline's ends are its first and last points (control points of a B-spline).
            let poles = c["points"].as_array().or(c["control_points"].as_array());
            let p = match (key, poles) {
                ("start", Some(l)) if c[key].is_null() => l.first(),
                ("end", Some(l)) if c[key].is_null() => l.last(),
                _ => Some(&c[key]),
            };
            p.and_then(|p| p[0].as_f64().zip(p[1].as_f64())).is_some_and(|(x, y)| (x * map.k - q[0]).hypot(y * map.k - q[1]) < tol)
        };
        // Live's used geometry in live's sketch coordinates (its frame; ours where live's wasn't fetched), for `near`.
        let frame = Some(map.onshape.unwrap_or(map.ours));
        let local = |w: [f64; 3]| frame.map(|[o, x, y]| {
            let d = [w[0] - o[0], w[1] - o[1], w[2] - o[2]];
            let dot = |v: [f64; 3]| d[0] * v[0] + d[1] * v[1] + d[2] * v[2];
            [dot(x), dot(y)]
        });
        let chord = |[a, b]: [[f64; 2]; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let live = match u.live {
            // Only a stored curve as long as live's edge moved off it; a shorter one is a piece live split or trimmed
            // (asm-welding-config 9c7704's Sketch 12).
            Some(LiveUse::Ends([a, b], bbox)) => {
                // A curve in a plane square to the sketch's (seen edge-on) is used as the line across its box:
                // c2-loft-paths-guides' Sketch 4 uses Extrude 1's end circle on the Right plane (stored 254 mm off).
                let edge_on = || {
                    let [lo, hi] = bbox?;
                    let corners: Vec<[f64; 2]> = (0..8).filter_map(|i| local([if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }])).collect();
                    let span = |j: usize| corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), c| (a.min(c[j]), b.max(c[j])));
                    let (x, y) = (span(0), span(1));
                    match (x.1 - x.0 <= 1e-7, y.1 - y.0 <= 1e-7) {
                        (true, false) => Some([[x.0, y.0], [x.0, y.1]]),
                        (false, true) => Some([[x.0, y.0], [x.1, y.0]]),
                        _ => None,
                    }
                };
                let same = |e: &[[f64; 2]; 2]| u.ends.is_some_and(|s| (chord(s) - chord(*e)).abs() <= 1e-7);
                local(a).zip(local(b)).map(|(a, b)| [a, b]).filter(same).or_else(|| edge_on().filter(same)).map(|e| (None, Some(e)))
            }
            Some(LiveUse::Point(p)) => local(p).map(|p| (Some(p), None)),
            None => None,
        };
        let at = |c: &Value, point: Option<[f64; 2]>, ends: Option<[[f64; 2]; 2]>, tol: f64| match (point, ends) {
            (Some(p), _) => near(c, "at", p, tol),
            (None, Some([a, b])) => (near(c, "start", a, tol) && near(c, "end", b, tol)) || (near(c, "start", b, tol) && near(c, "end", a, tol)),
            (None, None) => true,
        };
        // Where live's sketch stored it, or where live's model had it before the sketch (the stored entity stale).
        let landed = |c: &Value, tol: f64| at(c, u.point, u.ends, tol) || live.is_some_and(|(p, e)| at(c, p, e, tol));
        let created: Vec<Value> = made.as_ref().and_then(|r| r["created"].as_array().cloned()).unwrap_or_default();
        let kind: Vec<&Value> = created.iter().filter(|c| (c["type"] == "point") == point).collect();
        // A curved face's Use makes each of its silhouettes: the one live's curve is (live keeps only that one,
        // c2-fan-blade-sweep's Sketch 4).
        let exact = kind.iter().find(|c| landed(c, tol));
        // An Intersection our model's drift moved off live's (manualblend's Sketch 6: 0.054 mm, Loft 1's interior
        // OCCT's): the one within 0.1 mm; the sketch's solve is taken back as without the link.
        let near_one = || {
            let close: Vec<&&Value> = kind.iter().filter(|c| landed(c, 1e-4)).collect();
            (u.intersect && close.len() == 1).then(|| close[0])
        };
        let found = exact.or_else(near_one);
        let ours = found.or(kind.first()).map(|c| (*c).clone());
        let lands = found.is_some();
        // An Intersection our model's drift moved off live's counts as a stale entity too: the sketch solves onto ours.
        let stale = (exact.is_some() && ours.as_ref().is_some_and(|c| !at(c, u.point, u.ends, tol))) || (lands && exact.is_none());
        if lands
            && kind.len() > 1
            && self.silhouettes.contains(&(oid.to_string(), u.eid.clone()))
            && let Some(keep) = ours.as_ref().and_then(|c| c["id"].as_str())
        {
            let others: Vec<&str> = kind.iter().filter_map(|c| c["id"].as_str()).filter(|x| *x != keep).collect();
            let _ = self.call("sketch_delete", json!({ "sketch": id, "entities": others }));
        }
        self.stale_uses |= stale;
        if let (true, Some(c)) = (lands, ours) {
            // A construction Use stays construction (c2-fan-blade-sweep's Sketch 9: its Ø6.8 boss circle bounds no
            // region, the Ø7.5 circle's whole disc is cut).
            if u.shape["construction"] == true
                && let Some(cid) = c["id"].as_str()
                && let Err(e) = self.call("sketch_set_construction", json!({ "sketch": id, "entities": [cid], "construction": true }))
            {
                problems.push(format!("sketch entity {}: its Use not made construction ({e})", u.eid));
            }
            self.map_drawn(oid, &u.eid, &c, point, u.ends);
            let stored = match u.point {
                Some(p) => Some((p, "at")),
                None => self.circles.get(&(oid.to_string(), u.eid.clone())).map(|(c, _)| (*c, "center")),
            };
            self.used.insert((oid.to_string(), u.eid));
            let at = |key: &str| Some([c[key][0].as_f64()? * map.k, c[key][1].as_f64()? * map.k]);
            let step = stored.and_then(|(q, key)| {
                let (p, q) = (at(key)?, map.local(q));
                Some([p[0] - q[0], p[1] - q[1]])
            });
            return Ok(step);
        }
        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
            eprintln!("TRACE use {} {} not landed: live {:?} / {:?} (ours local), ours {:?}", u.eid, u.reference, u.point.map(|q| map.local(q)), u.ends.map(|e| e.map(|q| map.local(q))), kind.iter().map(|c| (c["type"].clone(), c["start"].clone(), c["end"].clone(), c["at"].clone(), c["points"].as_array().map(|l| (l.first().cloned(), l.last().cloned())))).collect::<Vec<_>>());
        }
        if made.is_some() && top(self) != mark {
            let _ = self.call("history_undo", json!({}));
        }
        Err(Box::new(u))
    }

    /// A Use live names no model geometry for (deterministic ids without a query or a capture: c2-hex-bookcase-derived,
    /// bracket03-mattie), or whose named geometry lands elsewhere: our model edge (vertex) nearest where it's stored
    /// whose Use lands exactly there; else the Use back, drawn where it's stored.
    fn use_nearest(&mut self, oid: &str, id: &str, mut u: Use, problems: &mut Vec<String>, moved: &mut Vec<[f64; 2]>) -> Option<Use> {
        let Some(&[o, x, y]) = self.frames.get(oid) else { return Some(u) };
        let at = |p: [f64; 2]| -> [f64; 3] { std::array::from_fn(|i| o[i] + p[0] * x[i] + p[1] * y[i]) };
        let (near, kind) = match (u.point, u.ends) {
            (Some(p), _) => (at(p), "vertices"),
            (None, Some([a, b])) if u.shape["tool"] != "point" => (at([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]), "edges"),
            _ => return Some(u),
        };
        let Ok(reply) = self.call("query_entities", json!({ "kind": kind, "near": mm(near), "limit": 6 })) else { return Some(u) };
        let tried = u.reference.clone();
        let mut ids: Vec<String> = reply[kind].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str().map(str::to_string)).filter(|r| *r != tried).collect();
        // A point: also the centres of the circular edges nearby (bracket03-mattie's Sketch 2 uses holes' centres).
        if kind == "vertices"
            && let Ok(circles) = self.call("query_entities", json!({ "kind": "edges", "curve": "circle", "near": mm(near), "limit": 4 }))
        {
            ids.extend(circles["edges"].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str().map(|id| format!("implicit:center:{id}"))));
        }
        for r in ids {
            u.reference = r;
            match self.use_projected(oid, id, u, problems) {
                Ok(step) => {
                    moved.extend(step);
                    return None;
                }
                Err(back) => u = *back,
            }
        }
        u.reference = String::new();
        Some(u)
    }

    /// Live's Uses that ours can't make where they're stored (no model geometry named, or ours lands elsewhere),
    /// drawn where they're stored: where they were when drawn, before the model moved. When every Use of the sketch
    /// that ours made moved by the same step (infento-subs' Multi angle joint, Sketch 4: its hole circle 0.5 mm from
    /// where it's stored, the pocket's two arcs with it), they're drawn moved by it too.
    fn moved_uses(&mut self, oid: &str, id: &str, model_frame: bool, unnamed: Vec<Use>, moved: &[[f64; 2]], problems: &mut Vec<String>) -> Vec<(String, [[f64; 2]; 2])> {
        let mut drawn = Vec::new();
        if unnamed.is_empty() {
            return drawn;
        }
        let map = self.sketch_map;
        let step = moved.first().copied().filter(|d| d[0].hypot(d[1]) > 1e-9 && moved.iter().all(|m| (m[0] - d[0]).hypot(m[1] - d[1]) < 1e-7)).unwrap_or([0.0, 0.0]);
        // The step in the model (shapes' points are model mm with live's frame, else our sketch's mm) and in live's
        // sketch (the stored ends).
        let [_, ox, oy] = map.ours;
        let model: [f64; 3] = std::array::from_fn(|i| step[0] * ox[i] + step[1] * oy[i]);
        let live = match map.onshape {
            Some([_, fx, fy]) => [(0..3).map(|i| model[i] * fx[i]).sum::<f64>(), (0..3).map(|i| model[i] * fy[i]).sum::<f64>()],
            None => step,
        };
        let shift = |p: &Value| -> Value {
            let Some(a) = p.as_array() else { return p.clone() };
            let d: &[f64] = if model_frame { &model } else { &step };
            json!(a.iter().enumerate().map(|(i, c)| {
                let v = c.as_str().and_then(|t| t.trim_end_matches(" mm").parse::<f64>().ok());
                match (v, d.get(i)) {
                    (Some(v), Some(d)) => json!(format!("{} mm", v + d * 1000.0)),
                    _ => c.clone(),
                }
            }).collect::<Vec<_>>())
        };
        let key = |eid: &str| (oid.to_string(), eid.to_string());
        for Use { eid, mut shape, ends, .. } in unnamed {
            if let Some(pts) = shape["points"].as_array().map(|a| a.iter().map(shift).collect::<Vec<_>>()) {
                shape["points"] = json!(pts);
            }
            let ends = ends.map(|e| e.map(|p| [p[0] + live[0], p[1] + live[1]]));
            if let Some((c, _)) = self.circles.get_mut(&key(&eid)) {
                *c = [c[0] + live[0], c[1] + live[1]];
            }
            if let Some(poly) = self.curves.get_mut(&key(&eid)) {
                poly.iter_mut().for_each(|p| *p = [p[0] + live[0], p[1] + live[1]]);
            }
            let point = shape["tool"] == "point";
            match self.call("sketch_draw", json!({ "sketch": id, "shapes": [shape] })) {
                Ok(r) => {
                    if let Some(c) = r["created"].as_array().and_then(|l| l.iter().find(|c| (c["type"] == "point") == point && c.get("handle_of").is_none())) {
                        self.map_drawn(oid, &eid, c, point, ends);
                        drawn.extend(ends.map(|e| (eid.clone(), e)));
                    }
                }
                Err(e) => problems.push(format!("sketch entity {eid}: not drawn ({e})")),
            }
        }
        drawn
    }

    /// Uses whose model geometry isn't named, drawn from live's stored curves: live projected their ends onto the
    /// same model vertices, stored up to 0.15 µm apart (c2-hunting-knife's Sketch 12: a spline and a line), so ends
    /// within 1 µm are made one (else ours has no closed loop there: Loft 1's profile).
    fn join_use_ends(&mut self, oid: &str, id: &str, ends: &[(String, [[f64; 2]; 2])], f: &Value) {
        let name = |eid: &str, k: usize| format!("{eid}.{}", ["start", "end"][k]);
        let point = |eid: &str, k: usize| self.sketch_entities.get(&(oid.to_string(), name(eid, k))).cloned();
        // (Not those live's own Coincidents join: added with the other constraints.)
        let live: Vec<[&str; 2]> = f["constraints"].as_array().into_iter().flatten().filter(|c| c["constraintType"] == "COINCIDENT").filter_map(|c| {
            let par = |n: &str| c["parameters"].as_array()?.iter().find(|p| p["parameterId"] == n)?["value"].as_str();
            Some([par("localFirst")?, par("localSecond")?])
        }).collect();
        let joined = |a: &str, b: &str| live.iter().any(|l| (l[0] == a && l[1] == b) || (l[0] == b && l[1] == a));
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (i, (ea, a)) in ends.iter().enumerate() {
            for (eb, b) in &ends[i + 1..] {
                for (ka, pa) in a.iter().enumerate() {
                    for (kb, pb) in b.iter().enumerate() {
                        if (pa[0] - pb[0]).hypot(pa[1] - pb[1]) > 1e-6 || joined(&name(ea, ka), &name(eb, kb)) {
                            continue;
                        }
                        if let (Some(p), Some(q)) = (point(ea, ka), point(eb, kb))
                            && p != q
                            && !pairs.iter().any(|(x, y)| (*x == p && *y == q) || (*x == q && *y == p))
                        {
                            pairs.push((p, q));
                        }
                    }
                }
            }
        }
        for (p, q) in pairs {
            let _ = self.call("sketch_constrain", json!({ "sketch": id, "constraint": "coincident", "entities": [p, q] }));
        }
    }

    /// Sketch `oid`'s entity `eid` is our `c` (a sketch_draw or sketch_use reply's entity): its id, its ends (ours
    /// may run the other way: its start nearer Onshape's `ends` end), centre and a spline's handles.
    fn map_drawn(&mut self, oid: &str, eid: &str, c: &Value, point: bool, ends: Option<[[f64; 2]; 2]>) {
        let map = self.sketch_map;
        let oid = oid.to_string();
        if let Some(cid) = c["id"].as_str() {
            self.sketch_entities.insert((oid.clone(), eid.to_string()), cid.to_string());
            if point {
                self.sketch_points.push((oid.clone(), cid.to_string()));
            }
        }
        let at = |key: &str| Some([c[key][0].as_f64()? * map.k, c[key][1].as_f64()? * map.k]);
        // A B-spline's start is its first pole (asm-suspension's Sketch 2: a Use of an edge ours makes a B-spline,
        // live's arc running the other way, its `.end` taken for ours).
        let first = || {
            let p = c["points"].as_array().or(c["control_points"].as_array())?.first()?;
            Some([p[0].as_f64()? * map.k, p[1].as_f64()? * map.k])
        };
        let reversed = match (ends, at("start").or_else(first)) {
            (Some([s, e]), Some(p)) => {
                let d = |q: [f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]);
                d(map.local(e)) < d(map.local(s)) - 1e-9
            }
            _ => false,
        };
        // A spline's handles: their tips, and the lines from its ends.
        if let (Some([h0, h1]), Some(pts)) = (c["handles"].as_array().and_then(|h| Some([h.first()?.as_str()?.to_string(), h.get(1)?.as_str()?.to_string()])), c["point_ids"].as_array()) {
            let (first, last) = (pts.first().and_then(Value::as_str).unwrap_or_default().to_string(), pts.last().and_then(Value::as_str).unwrap_or_default().to_string());
            let arms: Vec<Option<String>> = c["handle_arms"].as_array().map(|a| a.iter().map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            for (k, (end, tip, at)) in [("startHandle", h0, first), ("endHandle", h1, last)].into_iter().enumerate() {
                self.sketch_entities.insert((oid.clone(), format!("{eid}.{end}.start")), at.clone());
                self.sketch_entities.insert((oid.clone(), format!("{eid}.{end}.end")), tip.clone());
                // Live's handle line itself: our arm (a line taking its constraints and dimensions).
                if let Some(Some(arm)) = arms.get(k) {
                    self.sketch_entities.insert((oid.clone(), format!("{eid}.{end}")), arm.clone());
                }
                self.handle_lines.insert((oid.clone(), format!("{eid}.{end}")), [at, tip]);
            }
        }
        // A fit spline's points: live's ends and `<id>.<n>.internal` through points; its `startDerivative` /
        // `endDerivative` our handles' tips (c2-impeller-loft's Stefevenrohr Führung: its ends coincident with arcs).
        if let (true, Some(pts)) = (c["type"] == "spline", c["point_ids"].as_array()) {
            // Ours running the other way (an Intersection of manualblend's Sketch 6: its `.end` 48 mm from ours): live's
            // points counted from our last.
            let mut pts: Vec<&str> = pts.iter().filter_map(Value::as_str).collect();
            if reversed {
                pts.reverse();
            }
            for (n, pid) in pts.iter().enumerate() {
                self.sketch_entities.insert((oid.clone(), format!("{eid}.{n}.internal")), pid.to_string());
            }
            for (end, pid) in [("start", pts.first()), ("end", pts.last())] {
                if let Some(pid) = pid {
                    self.sketch_entities.insert((oid.clone(), format!("{eid}.{end}")), pid.to_string());
                }
            }
            for (k, end) in ["startDerivative", "endDerivative"].into_iter().enumerate() {
                if let Some(tip) = c["handles"].get(if reversed { 1 - k } else { k }).and_then(Value::as_str) {
                    self.sketch_entities.entry((oid.clone(), format!("{eid}.{end}"))).or_insert_with(|| tip.to_string());
                }
            }
        }
        // A conic's start, control and end: live's `<id>.0.internal` … `<id>.2.internal`.
        if c["type"] == "conic" {
            for (n, key) in ["start_point", "control_point", "end_point"].into_iter().enumerate() {
                if let Some(pid) = c[key].as_str() {
                    self.sketch_entities.insert((oid.clone(), format!("{eid}.{n}.internal")), pid.to_string());
                }
            }
        }
        // A Bezier's control points: live's `<id>.<n>.internal`, pole by pole.
        if let (true, Some(pts)) = (c["type"] == "bspline", c["point_ids"].as_array()) {
            for (n, pid) in pts.iter().enumerate().filter_map(|(n, p)| Some((n, p.as_str()?))) {
                self.sketch_entities.insert((oid.clone(), format!("{eid}.{n}.internal")), pid.to_string());
            }
        }
        // A Bezier's control polygon: live's `<id>.cppolygon.<n>` lines, pole to pole.
        if let (Some(arms), Some(pts)) = (c["handle_arms"].as_array().filter(|_| c["type"] == "bspline"), c["point_ids"].as_array()) {
            for (n, arm) in arms.iter().enumerate() {
                let name = format!("{eid}.cppolygon.{n}");
                for (end, pole) in [("start", pts.get(n)), ("end", pts.get(n + 1))] {
                    if let Some(pole) = pole.and_then(Value::as_str) {
                        self.sketch_entities.insert((oid.clone(), format!("{name}.{end}")), pole.to_string());
                    }
                }
                if let Some(arm) = arm.as_str() {
                    self.sketch_entities.insert((oid.clone(), name), arm.to_string());
                }
            }
        }
        let keys = if reversed { [("start", "end_point"), ("end", "start_point"), ("center", "center_point")] } else { [("start", "start_point"), ("end", "end_point"), ("center", "center_point")] };
        for (end, key) in keys {
            if let Some(pid) = c[key].as_str() {
                self.sketch_entities.insert((oid.clone(), format!("{eid}.{end}")), pid.to_string());
            }
        }
    }

    /// Our plane (a default plane, a Plane feature's or a planar face) where
    /// live's frame of sketch `oid` lies: its origin on it, normals parallel.
    fn plane_at_frame(&mut self, oid: &str) -> Option<String> {
        let [o, x, y] = *self.frames.get(oid)?;
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let on = |po: [f64; 3], pn: [f64; 3]| {
            let parallel = (pn[0] * n[0] + pn[1] * n[1] + pn[2] * n[2]).abs() > 1.0 - 1e-9;
            parallel && ((o[0] - po[0]) * pn[0] + (o[1] - po[1]) * pn[1] + (o[2] - po[2]) * pn[2]).abs() < 1e-9
        };
        // The default planes and Plane features.
        if let Ok(d) = self.call("query_datums", json!({})) {
            let k = per_unit(&d["units"]);
            let found = d["planes"].as_array().into_iter().flatten().find(|p| f3(&p["frame"]["origin"]).zip(f3(&p["frame"]["normal"])).is_some_and(|(po, pn)| on(po.map(|c| c * k), pn)));
            if let Some(id) = found.and_then(|p| p["id"].as_str()) {
                return Some(id.to_string());
            }
        }
        self.faces_on_frame(oid, 20)?.into_iter().next()
    }

    /// Our planar faces on live's frame of sketch `oid`, nearest its origin first (at most `limit` looked at).
    fn faces_on_frame(&mut self, oid: &str, limit: usize) -> Option<Vec<String>> {
        let [o, x, y] = *self.frames.get(oid)?;
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let faces = self.call("query_entities", json!({ "kind": "faces", "surface": "plane", "normal": n, "near": mm(o), "limit": limit })).ok()?;
        let k = per_unit(&faces["units"]);
        let on = |c: [f64; 3]| ((o[0] - c[0]) * n[0] + (o[1] - c[1]) * n[1] + (o[2] - c[2]) * n[2]).abs() < 1e-9;
        Some(faces["faces"].as_array()?.iter().filter(|f| f3(&f["centroid"]).is_some_and(|c| on(c.map(|v| v * k)))).filter_map(|f| f["id"].as_str().map(str::to_string)).collect())
    }

    /// The regions of the last sketch before feature `k` when `queries` are
    /// as many id-only queries as it has regions.
    fn last_sketch_regions(&mut self, k: usize, queries: &[Value]) -> Option<Vec<String>> {
        if queries.is_empty() || queries.iter().any(|q| q["queryString"].as_str().is_some_and(|t| !t.trim().is_empty()) || q["deterministicIds"].as_array().is_none_or(|a| a.is_empty())) {
            return None;
        }
        let ids: usize = queries.iter().map(|q| q["deterministicIds"].as_array().map_or(0, Vec::len)).sum();
        let sketch = self.features[..k].iter().rev().find(|f| f["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketch")))?;
        let ours = self.feature_ids.get(sketch["featureId"].as_str()?)?.clone();
        let g = self.call("sketch_get", json!({ "sketch": ours })).ok()?;
        let regions: Vec<String> = g["regions"].as_array()?.iter().filter(|r| r["imprinted"] != true).filter_map(|r| r["id"].as_str().map(str::to_string)).collect();
        if regions.len() == ids {
            return Some(regions);
        }
        if let Some(r) = self.regions_of_new_bodies(k, &ours, &g, ids, true) {
            return Some(r);
        }
        // Guessed only without live's geometry (an assembly corpus' studio), for a feature that takes regions.
        let kind = self.features.get(k).and_then(|f| f["featureType"].as_str()).unwrap_or("");
        if self.part_order.is_empty() || !["extrude", "revolve"].contains(&kind) {
            return None;
        }
        self.regions_by_volume(k, &g, ids).or_else(|| outer_region(&g, ids))
    }

    /// Without live's geometry: the `ids` regions of sketch `g` whose blind extrude (feature `k`, a new solid) has the
    /// volume of one of live's final parts, when only one choice does.
    fn regions_by_volume(&self, k: usize, g: &Value, ids: usize) -> Option<Vec<String>> {
        let params = self.features.get(k)?["parameters"].as_array()?;
        let get = |id: &str| params.iter().find(|p| p["parameterId"] == id);
        let value = |id: &str| get(id).and_then(|p| p["value"].as_str());
        if self.part_volumes.is_empty() || value("operationType") != Some("NEW") || value("bodyType").is_some_and(|b| b != "SOLID") || get("hasSecondDirection").is_some_and(|p| p["value"] == true) {
            return None;
        }
        if !matches!(value("endBound"), Some("BLIND" | "SYMMETRIC")) {
            return None;
        }
        let depth = noshape_units::evaluate_as(get("depth")?["expression"].as_str()?, noshape_units::Dim::LENGTH, &noshape_units::UnitPrefs::default(), &noshape_units::EmptyScope).ok()?.value;
        let unit = per_unit(&g["units"]);
        let regions: Vec<(&str, f64)> = g["regions"].as_array()?.iter().filter(|r| r["imprinted"] != true).filter_map(|r| Some((r["id"].as_str()?, r["area"].as_f64()? * unit * unit))).collect();
        if ids == 0 || ids > regions.len() || regions.len() > 16 {
            return None;
        }
        let fits = |v: f64| self.part_volumes.iter().any(|&[lo, hi]| v >= lo - 1e-6 * hi.abs() && v <= hi + 1e-6 * hi.abs());
        let mut found: Vec<Vec<String>> = Vec::new();
        for mask in 0u32..1 << regions.len() {
            if mask.count_ones() as usize != ids {
                continue;
            }
            let picked: Vec<&(&str, f64)> = regions.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, r)| r).collect();
            if fits(picked.iter().map(|r| r.1).sum::<f64>() * depth) {
                found.push(picked.iter().map(|r| r.0.to_string()).collect());
            }
        }
        (found.len() == 1).then(|| found.remove(0))
    }

    /// Fewer regions named than the sketch has: the ones a part feature `k`
    /// made (live's line after it; or the faces it added to a part) covers, seen along the sketch's normal (an
    /// extruded part's footprint): the region with the part's box, else the
    /// regions inside that box which together fill it (a board split by a
    /// line).
    /// (`caps`: also by the cap a region added to a part made.)
    fn regions_of_new_bodies(&mut self, k: usize, _sketch: &str, g: &Value, ids: usize, caps: bool) -> Option<Vec<String>> {
        let before: std::collections::HashSet<&String> = self.refs.keys().filter(|(j, _)| *j == k).map(|(_, id)| id).collect();
        // (By id: the same order every run.)
        let made = |kind: &str| -> Vec<[[f64; 3]; 2]> {
            let mut m: Vec<(&String, [[f64; 3]; 2])> = self.refs.iter().filter(|((j, id), r)| *j == k + 1 && r.kind == kind && !before.contains(id)).filter_map(|((_, id), r)| Some((id, r.bbox?))).collect();
            m.sort_by(|a, b| a.0.cmp(b.0));
            m.into_iter().map(|(_, b)| b).collect()
        };
        let (new, faces) = (made("BODY"), made("FACE"));
        let unit = per_unit(&g["units"]);
        let (o, x, y) = (f3(&g["frame"]["origin"])?.map(|c| c * unit), f3(&g["frame"]["x"])?, f3(&g["frame"]["y"])?);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let corners = |[lo, hi]: [[f64; 3]; 2]| (0..8).map(move |i| [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }]);
        // A box seen along the sketch's normal, in the sketch plane.
        let footprint = |b: [[f64; 3]; 2]| -> Box2 {
            corners(b).map(|p| [dot([p[0] - o[0], p[1] - o[1], p[2] - o[2]], x), dot([p[0] - o[0], p[1] - o[1], p[2] - o[2]], y)]).fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(a, b), p| ([a[0].min(p[0]), a[1].min(p[1])], [b[0].max(p[0]), b[1].max(p[1])]))
        };
        let bounds = |r: &Value| -> Option<Box2> {
            let v = |a: &Value, i: usize| a[i].as_f64().map(|c| c * unit);
            let (lo, hi) = (&r["bounds"]["min"], &r["bounds"]["max"]);
            Some(([v(lo, 0)?, v(lo, 1)?], [v(hi, 0)?, v(hi, 1)?]))
        };
        let regions: Vec<(&str, Box2)> = g["regions"].as_array()?.iter().filter(|r| r["imprinted"] != true).filter_map(|r| Some((r["id"].as_str()?, bounds(r)?))).collect();
        // Live's box may come from the tessellation (the UI fetch): a gear's
        // is short of its tips.
        let tol = |(min, max): Box2| 1e-6_f64.max(1e-3 * (max[0] - min[0]).hypot(max[1] - min[1]));
        let off = |(min, max): Box2, (rl, rh): &Box2| (0..2).map(|i| (rl[i] - min[i]).abs().max((rh[i] - max[i]).abs())).fold(0.0, f64::max);
        // The region with that box (a hole's disc inside the same circle has a smaller one).
        let closest = |f: Box2| regions.iter().filter(|(_, b)| off(f, b) < tol(f)).min_by(|a, b| off(f, &a.1).total_cmp(&off(f, &b.1))).map(|(id, _)| id.to_string());
        // One region added to a part (no new body): the cap it made, a new
        // face flat along the sketch's normal.
        if new.is_empty() && ids == 1 && caps {
            let flat = |b: &[[f64; 3]; 2]| {
                let along: Vec<f64> = corners(*b).map(|p| dot(p, n)).collect();
                along.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - along.iter().cloned().fold(f64::INFINITY, f64::min) < 1e-7
            };
            let caps: Vec<Box2> = faces.iter().filter(|b| flat(b)).map(|b| footprint(*b)).collect();
            // Else the one region holding the cap (clipped where it merged
            // into the part).
            let holding = |f: &Box2| -> Option<String> {
                let t = tol(*f);
                match regions.iter().filter(|(_, (rl, rh))| (0..2).all(|i| rl[i] < f.0[i] + t && rh[i] > f.1[i] - t)).collect::<Vec<_>>().as_slice() {
                    [(id, _)] => Some(id.to_string()),
                    _ => None,
                }
            };
            return caps.iter().find_map(|f| closest(*f)).or_else(|| caps.iter().find_map(holding)).map(|id| vec![id]);
        }
        if new.is_empty() || new.len() > ids {
            return None;
        }
        let mut out = Vec::new();
        for b in new {
            let f = footprint(b);
            if let Some(id) = closest(f) {
                out.push(id);
                continue;
            }
            // Regions inside the box that together fill it (a board a line splits).
            let t = tol(f);
            let inside: Vec<&(&str, Box2)> = regions.iter().filter(|(_, (rl, rh))| (0..2).all(|i| rl[i] > f.0[i] - t && rh[i] < f.1[i] + t)).collect();
            let union = inside.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(a, b), (_, (rl, rh))| ([a[0].min(rl[0]), a[1].min(rl[1])], [b[0].max(rh[0]), b[1].max(rh[1])]));
            if inside.len() < 2 || off(f, &union) >= t {
                return None;
            }
            out.extend(inside.iter().map(|(id, _)| id.to_string()));
        }
        (out.len() == ids).then_some(out)
    }

    /// The regions of one sketch that the parts feature `k` made cover (by
    /// their boxes), when they are other regions than `ids`.
    fn regions_by_bodies(&mut self, k: usize, ids: &[String]) -> Option<Vec<String>> {
        let sketch = ids.first()?.strip_prefix("region:")?.split(':').next()?.to_string();
        if ids.iter().any(|i| i.strip_prefix("region:").and_then(|r| r.split(':').next()) != Some(sketch.as_str())) {
            return None;
        }
        let g = self.call("sketch_get", json!({ "sketch": sketch })).ok()?;
        let found = self.regions_of_new_bodies(k, &sketch, &g, ids.len(), false)?;
        // The same regions, though the face's edges split them (keys from 2^30).
        let own = |id: &String| -> String {
            let Some((head, keys)) = id.rsplit_once(':') else { return id.clone() };
            format!("{head}:{}", keys.split(',').filter(|k| k.parse::<u64>().is_ok_and(|v| v < 1 << 30)).collect::<Vec<_>>().join(","))
        };
        let set = |v: &[String]| v.iter().map(own).collect::<std::collections::BTreeSet<_>>();
        (set(&found) != set(ids)).then_some(found)
    }

    /// The part of ours (among `ours`) that our copy of the feature which made live's part `id` made, when that
    /// feature made one. Onshape gives out ids in creation order ([`onshape_counter`]): the maker is the feature that
    /// made one of our parts before the first feature naming a later id, with the latest references below it.
    fn part_by_creator(&self, k: usize, id: &str, ours: &[String]) -> Option<String> {
        let value = onshape_counter(id)?;
        let refs = |f: &Value| -> Vec<u32> {
            let mut out = Vec::new();
            let mut stack = vec![f];
            while let Some(v) = stack.pop() {
                match v {
                    Value::Object(m) => {
                        if let Some(a) = m.get("deterministicIds").and_then(Value::as_array) {
                            out.extend(a.iter().filter_map(Value::as_str).filter_map(onshape_counter));
                        }
                        stack.extend(m.values());
                    }
                    Value::Array(a) => stack.extend(a),
                    _ => {}
                }
            }
            out
        };
        let made = |f: &Value| -> Vec<&String> {
            let Some(theirs) = f["featureId"].as_str().and_then(|o| self.feature_ids.get(o)) else { return Vec::new() };
            let head = format!("body:{theirs}.");
            ours.iter().filter(|p| p.starts_with(&head)).collect()
        };
        // Made before the first feature that names a later id, by the feature whose own references come last below it.
        let upto = k.min(self.features.len());
        let before = self.features[..upto].iter().position(|f| refs(f).iter().any(|r| *r > value)).unwrap_or(upto);
        let mut candidates: Vec<(u32, &Value)> = self.features[..before].iter().filter(|f| !made(f).is_empty()).filter_map(|f| refs(f).into_iter().max().map(|m| (m, f))).filter(|(m, _)| *m < value).collect();
        candidates.sort_by_key(|(m, _)| std::cmp::Reverse(*m));
        match candidates.as_slice() {
            [(m, maker), rest @ ..] if rest.first().is_none_or(|(n, _)| n < m) => match made(maker).as_slice() {
                [one] => Some(one.to_string()),
                _ => None,
            },
            _ => None,
        }
    }

    /// Our solid parts, when `queries` are id-only and name as many (no live geometry to tell them apart); else each
    /// by the feature that made it.
    fn parts_by_count(&mut self, k: usize, queries: &[Value]) -> Option<Vec<String>> {
        if self.part_order.is_empty() || queries.iter().any(|q| q["queryString"].as_str().is_some_and(|t| !t.trim().is_empty())) {
            return None;
        }
        let ids: Vec<String> = queries.iter().flat_map(|q| q["deterministicIds"].as_array().into_iter().flatten().filter_map(|i| i.as_str().map(str::to_string))).collect();
        let ours = self.call("query_parts", json!({})).ok()?;
        let all: Vec<String> = ours["parts"].as_array()?.iter().filter(|p| p["kind"] == "Solid").filter_map(|p| p["id"].as_str().map(str::to_string)).collect();
        if ids.is_empty() || all.len() == ids.len() {
            return (!ids.is_empty()).then_some(all);
        }
        let by_creator: Vec<String> = ids.iter().filter_map(|id| self.part_by_creator(k, id, &all)).collect();
        (by_creator.len() == ids.len() && by_creator.iter().collect::<std::collections::HashSet<_>>().len() == ids.len()).then_some(by_creator)
    }

    /// A plane named by one id alone, without live's geometry (an assembly corpus' studio): the studio's one Plane
    /// feature before the id's first use (asm-hand-drill-pinslot's Bearing: Mirror 1 across Plane 1, its mid-plane;
    /// asm-scissor-lift's Mirror 1).
    fn one_plane_before(&self, k: usize, queries: &[Value]) -> Option<String> {
        let [q] = queries else { return None };
        // (Onshape's plane ids end in C, as the default planes' JCC / JDC / JEC.)
        let plane_id = q["deterministicIds"].as_array().is_some_and(|a| a.len() == 1 && a[0].as_str().is_some_and(|i| i.ends_with('C')));
        if !plane_id || q["queryString"].as_str().is_some_and(|t| !t.trim().is_empty()) {
            return None;
        }
        // (Made before the first feature naming it: asm-scissor-lift's Extrude 2 up to Plane 1, before Plane 2.)
        let id = format!("\"{}\"", q["deterministicIds"][0].as_str()?);
        let first = self.features[..k].iter().position(|f| f.to_string().contains(&id)).unwrap_or(k);
        let mut planes = self.features[..first].iter().filter(|f| f["featureType"] == "cPlane" && f["suppressed"] != true);
        let (Some(plane), None) = (planes.next(), planes.next()) else { return None };
        Some(format!("fplane:{}", self.feature_ids.get(plane["featureId"].as_str()?)?))
    }

    /// A revolve's axis named by id alone: the last sketch's one
    /// construction line (the usual centreline), if it has exactly one.
    fn last_sketch_axis(&mut self, k: usize, queries: &[Value]) -> Option<Vec<String>> {
        if queries.len() != 1 || queries[0]["queryString"].as_str().is_some_and(|t| !t.trim().is_empty()) {
            return None;
        }
        let sketch = self.features[..k].iter().rev().find(|f| f["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketch")))?;
        let ours = self.feature_ids.get(sketch["featureId"].as_str()?)?.clone();
        let g = self.call("sketch_get", json!({ "sketch": ours })).ok()?;
        let entities = g["entities"].as_array()?;
        let lines: Vec<String> = entities.iter().filter(|e| e["type"] == "line" && e["construction"] == true && e.get("handle_of").is_none()).filter_map(|e| e["id"].as_str().map(str::to_string)).collect();
        if lines.len() == 1 {
            return Some(lines);
        }
        if !lines.is_empty() || self.part_order.is_empty() {
            return None;
        }
        // No centreline (an assembly corpus' studio, no live geometry): the profile's longest side with all of the
        // profile on one side of it (a screw's flat along its axis).
        let pt = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
        let mut points: Vec<[f64; 2]> = Vec::new();
        for e in entities.iter().filter(|e| e["construction"] != true) {
            match e["type"].as_str() {
                Some("line") => points.extend([pt(&e["start"])?, pt(&e["end"])?]),
                Some("arc") => {
                    let (c, a, b) = (pt(&e["center"])?, pt(&e["start"])?, pt(&e["end"])?);
                    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                    let (t0, mut t1) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
                    if t1 <= t0 {
                        t1 += std::f64::consts::TAU;
                    }
                    points.extend((0..=16).map(|i| t0 + (t1 - t0) * i as f64 / 16.0).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]));
                }
                Some("point") => {}
                _ => return None,
            }
        }
        let tol = 1e-9 * points.iter().map(|p| p[0].abs().max(p[1].abs())).fold(1.0, f64::max);
        let mut sides: Vec<(f64, String)> = entities
            .iter()
            .filter(|e| e["type"] == "line" && e["construction"] != true)
            .filter_map(|e| {
                let (a, b) = (pt(&e["start"])?, pt(&e["end"])?);
                let len = (b[0] - a[0]).hypot(b[1] - a[1]);
                let side = |p: &[f64; 2]| ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / len;
                let one_side = points.iter().all(|p| side(p) > -tol) || points.iter().all(|p| side(p) < tol);
                (len > 0.0 && one_side).then(|| (len, e["id"].as_str().unwrap_or("").to_string()))
            })
            .collect();
        sides.sort_by(|a, b| b.0.total_cmp(&a.0));
        match sides.as_slice() {
            [(l, id), rest @ ..] if rest.first().is_none_or(|(m, _)| *m < 0.99 * l) => Some(vec![id.clone()]),
            _ => None,
        }
    }

    /// The one curve bounding a sketch region, if one does.
    fn region_curve(&mut self, region: &str) -> Option<String> {
        let sketch = region.strip_prefix("region:")?.split(':').next()?;
        let g = self.call("sketch_get", json!({ "sketch": sketch })).ok()?;
        let r = g["regions"].as_array()?.iter().find(|r| r["id"] == region)?;
        match r["boundary"].as_array()?.as_slice() {
            [one] => one.as_str().map(str::to_string),
            _ => None,
        }
    }

    /// One Onshape parameter as feature_add takes it (`None`: nothing to set).
    fn param(&mut self, k: usize, p: &Value) -> Result<Option<Value>, String> {
        let ty = p["btType"].as_str().unwrap_or("");
        let kind = ty.split('-').next().unwrap_or(ty);
        Ok(match kind {
            "BTMParameterQuantity" => Some(json!(p["expression"].as_str().ok_or("no expression")?)),
            // With MBD tolerance fields (no effect on the geometry).
            "BTMParameterTolerantQuantity" => {
                let toleranced = p["toleranceParameters"].as_array().into_iter().flatten().any(|t| t["parameterId"] == "toleranceType" && t["value"] != "DEFAULT" && t["value"] != "NONE");
                if toleranced {
                    self.notes.push(format!("{}: its tolerance not translated (no effect on the geometry)", p["parameterId"].as_str().unwrap_or("")));
                }
                Some(json!(p["expression"].as_str().ok_or("no expression")?))
            }
            "BTMParameterNullableQuantity" if p["isNull"].as_bool() == Some(true) => None,
            "BTMParameterNullableQuantity" => Some(json!(p["expression"].as_str().ok_or("no expression")?)),
            "BTMParameterEnum" | "BTMParameterBoolean" | "BTMParameterString" => Some(p["value"].clone()),
            "BTMParameterQueryList" => {
                self.picked.clear();
                let mut queries: Vec<Value> = p["queries"].as_array().cloned().unwrap_or_default();
                // A query live's fetch names no ids for, evaluated by live for this parameter (refs.jsonl): its ids.
                let mut pid = p["parameterId"].as_str().unwrap_or("").to_string();
                if let Some(item) = &self.array_item {
                    pid = format!("{item}.{pid}");
                }
                if let Some(sub) = &self.sub_feature {
                    pid = format!("subFeature:{sub}.{pid}");
                }
                let mine: Vec<(String, Option<usize>)> = self.refs.iter().filter(|((i, _), r)| *i == k && r.parameters.contains(&pid)).map(|((_, id), r)| (id.clone(), r.query)).collect();
                let mut evaluated: Vec<String> = mine.iter().map(|(id, _)| id.clone()).collect();
                evaluated.sort();
                // Each query's own ids when live's refs say which query gave them (an import query's bodies by tag:
                // remembered for later features naming the same tag, `import_bodies`).
                let per_query = mine.iter().all(|(_, n)| n.is_some());
                let texts: Vec<String> = queries.iter().map(|q| q["queryString"].as_str().unwrap_or("").to_string()).collect();
                if !evaluated.is_empty() {
                    // (Not a query naming one of its in-feature construction points or mate connectors: those are ours
                    // as translated, asm-corexy studio 4a6a96's Plane 1 through three Mesh points.)
                    let own_sub = |q: &Value| q["featureId"].as_str().is_some_and(|f| self.sub_points.contains_key(f) || self.sub_params.contains_key(f));
                    // (Nor one whose text names a sketch entity of ours: that entity (c2-surf-intro-simple's Revolve 1, Sketch 1's
                    // ellipse; by live's id it went to a region).)
                    let named = |q: &Value| q["queryString"].as_str().is_some_and(|t| self.sketch_entities_from_query(t).is_some());
                    // (Nor a mate connector's query live's refs give only as a body, a point with no plane: by its text, else
                    // on live's frame (prize-wheel-tim's Sketch 3 on a connector at Hole 1's tip went to Part 1).)
                    let bodies: Vec<&LiveRef> = mine.iter().filter_map(|(id, _)| self.refs.get(&(k, id.clone()))).collect();
                    let connector = |q: &Value| connector_known_only_as_a_body(q["queryString"].as_str().unwrap_or(""), &bodies);
                    let keep: Vec<bool> = queries.iter().map(|q| own_sub(q) || named(q) || connector(q)).collect();
                    for (n, q) in queries.iter_mut().enumerate().filter(|(n, q)| q["deterministicIds"].as_array().is_none_or(|a| a.is_empty()) && !keep[*n]) {
                        let mut own: Vec<String> = mine.iter().filter(|(_, m)| *m == Some(n)).map(|(id, _)| id.clone()).collect();
                        own.sort();
                        let ids = if per_query && !own.is_empty() { own } else { evaluated.clone() };
                        *q = json!({ "btType": q["btType"], "deterministicIds": ids, "queryString": "" });
                    }
                }
                let mut ids = Vec::new();
                let mut missed = Vec::new();
                // Live's pieces of one face of ours, a query each: that face.
                let all: Vec<String> = queries.iter().flat_map(|q| q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string)).collect();
                let whole = queries.iter().all(|q| q["deterministicIds"].as_array().is_some_and(|a| !a.is_empty()))
                    .then(|| self.faces_by_sum(self.line_with(k, &all), &all))
                    .flatten();
                if let Some(face) = &whole {
                    ids.push(face.clone());
                }
                for (n, q) in queries.iter().enumerate().filter(|_| whole.is_none()) {
                    // (A sub-feature's query by its text first, live's ids where that finds nothing: asm-hand-drill-pinslot
                    // 9fbc05's second Spur gear centred on Extrude 1's cap edge, not a circle of its length elsewhere.)
                    let by_text = (self.sub_feature.is_some() && !texts[n].is_empty() && q["queryString"] == "")
                        .then(|| p["queries"][n].clone())
                        .and_then(|original| self.query(k, &original).ok())
                        .filter(|found| !found.is_empty());
                    match by_text.map(Ok).unwrap_or_else(|| self.query(k, q)) {
                        Ok(found) => {
                            if per_query && texts[n].contains("importOp") && texts[n].contains("IMPORT") && !found.is_empty() {
                                self.import_bodies.insert(texts[n].clone(), found.clone());
                            }
                            // (Once each, as live's union: asm-infento-subs 1dc32b's Extrude 42 named the five pieces of a
                            // split cap that read as one face of ours, five identical prisms fused, 20 s. Not a sketch
                            // region: each query is one region of live's, and the regions found by the bodies count
                            // them (c2-fan-blade-sweep's Extrude 1: J7O and J7K both read as our stale region 0,4,13).)
                            for e in found {
                                if !ids.contains(&e) || e.starts_with("region:") {
                                    ids.push(e);
                                }
                            }
                        }
                        Err(e) => missed.push(match q["deterministicIds"].as_array().filter(|a| !a.is_empty()) {
                            Some(d) => format!("{} ({})", e, d.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")),
                            None => e,
                        }),
                    }
                }
                let regions_param = ["entities", "surfaceEntities", "regions", "faceToAdd"].contains(&p["parameterId"].as_str().unwrap_or(""));
                let Some(first) = missed.first().cloned() else {
                    // Regions by their curves, checked against the parts the
                    // feature made (live's line after it): its boxes win when
                    // they tell other regions (clamp-guillem's band around a
                    // rectangle names the rectangle's sides too).
                    // (Not when live's own regions placed every id: its sketch bodies, live 2267. A body's box covers
                    // regions it doesn't use: asm-suspension's Knuckle around its centre disc.)
                    let exact = queries.iter().all(|q| {
                        let qids: Vec<&str> = q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                        !qids.is_empty() && qids.iter().all(|id| (0..=k).any(|j| self.refs.get(&(j, id.to_string())).is_some_and(|r| r.sketch_file && r.kind == "SKETCH_REGION")))
                    });
                    if regions_param
                        && !exact
                        && let Some(better) = self.regions_by_bodies(k, &ids)
                    {
                        return Ok(Some(json!(better)));
                    }
                    return Ok((!ids.is_empty()).then(|| json!(ids)));
                };
                // Regions named by id alone (older documents' queries carry no
                // text, and live's bodies have no sketch regions): as many as
                // the last sketch has, they are its regions.
                if ["entities", "surfaceEntities", "regions", "faceToAdd"].contains(&p["parameterId"].as_str().unwrap_or(""))
                    && let Some(r) = self.last_sketch_regions(k, &queries)
                {
                    return Ok(Some(json!(r)));
                }
                if p["parameterId"] == "axis"
                    && ids.is_empty()
                    && let Some(a) = self.last_sketch_axis(k, &queries)
                {
                    return Ok(Some(json!(a)));
                }
                // A merge scope of part ids alone, without live's geometry (an assembly corpus' studio): as many parts as
                // we have then are ours.
                if p["parameterId"] == "booleanScope"
                    && ids.is_empty()
                    && let Some(all) = self.parts_by_count(k, &queries)
                {
                    return Ok(Some(json!(all)));
                }
                if ids.is_empty()
                    && only_planes(&p["filter"])
                    && let Some(plane) = self.one_plane_before(k, &queries)
                {
                    return Ok(Some(json!([plane])));
                }
                if ids.is_empty() {
                    return Err(first);
                }
                // The others as found: a query that finds nothing adds nothing
                // (in Onshape too), said per query.
                let param = p["parameterId"].as_str().unwrap_or("").to_string();
                self.partial.extend(missed.into_iter().map(|e| format!("{param}: one of its queries: {e}")));
                Some(json!(ids))
            }
            "BTMParameterArray" => {
                let mut items = Vec::new();
                let outer = self.array_item.clone();
                let array = p["parameterId"].as_str().unwrap_or("");
                for (i, it) in p["items"].as_array().into_iter().flatten().enumerate() {
                    let mut m = Map::new();
                    // (Live's refs name an item's queries by its place: c2-surf-intro-boundary's source's Loft 3 lofts
                    // between `wireProfilesArray[0]` and `[1]`'s rear edges; by its text the second was another edge.)
                    self.array_item = Some(match &outer {
                        Some(o) => format!("{o}.{array}[{i}]"),
                        None => format!("{array}[{i}]"),
                    });
                    for ip in it["parameters"].as_array().into_iter().flatten() {
                        let Some(id) = ip["parameterId"].as_str() else { continue };
                        let v = self.param(k, ip);
                        let Ok(v) = v else {
                            self.array_item = outer;
                            return v;
                        };
                        if let Some(v) = v {
                            m.insert(id.to_string(), v);
                        }
                    }
                    items.push(Value::Object(m));
                }
                self.array_item = outer;
                Some(json!(items))
            }
            // A configured parameter: the default configuration's value
            // (configurations themselves aren't translated yet).
            "BTMParameterConfigured" => {
                let values = p["values"].as_array().ok_or("configured parameter without values")?;
                let want = p["configurationParameterId"].as_str().and_then(|c| self.config_defaults.get(c)).map(String::as_str).unwrap_or("Default");
                let default = values
                    .iter()
                    .find(|v| v["enumValue"] == want || v["booleanValue"].as_bool().is_some_and(|b| b.to_string() == want))
                    .or_else(|| values.first())
                    .ok_or("configured parameter without values")?;
                return self.param(k, &default["value"]);
            }
            // A standard's lookup path, by level name: ours in level order.
            "BTMParameterLookupTablePath" => {
                let table = match p["parameterId"].as_str().unwrap_or("") {
                    "isoHoleTableEx" => "hole.isoEx",
                    "isoHoleTable" => "hole.iso",
                    "ansiHoleTableEx" => "hole.ansiEx",
                    "ansiHoleTable" => "hole.ansi",
                    "ansiThreadClass" | "ansiThreadClassV2" => "thread.ansiClass",
                    "isoThreadClass" | "isoThreadClassV2" => "thread.isoClass",
                    // A table we don't have: reported with the feature's unknown parameters.
                    _ => return Ok(Some(p["value"].clone())),
                };
                let by_level = p["value"].as_object().ok_or("lookup path without a value")?;
                // Live's paths name the standard (ours: one table each, so "ISO" in an ISO table is no level) and
                // call the hole type "type" (ours `holeType`; asm-xdev-subs' M3 tapped holes).
                let own = if table.contains("iso") { "ISO" } else { "ANSI" };
                if by_level.get("standard").and_then(Value::as_str).is_some_and(|st| st != own) {
                    return Err(format!("lookup path {}: standard not in noshape's {table}", Value::Object(by_level.clone())));
                }
                // Older documents' paths come from an older table: a level they don't name takes our default (ISO
                // tapped's "Straight tap"), a value ours spells longer is its option ("0.50 mm" → "0.50 mm
                // (Coarse)"), a level ours lacks (their thread "engagement") is noted.
                use noshape_model::features::hole_tables as ht;
                let mut path: Vec<String> = Vec::new();
                let mut used: Vec<String> = vec!["standard".into()];
                while let Some(level) = ht::table_level_key(table, &path) {
                    let key = if level == "holeType" && !by_level.contains_key("holeType") { "type" } else { level.as_str() };
                    // (A key taken already, ISO tapped's "type" for the hole type: not this level's.)
                    let pick = match by_level.get(key).and_then(Value::as_str).filter(|_| !used.iter().any(|u| u == key)) {
                        Some(v) => {
                            used.push(key.to_string());
                            let options = ht::table_levels(table, &path);
                            options.iter().find(|o| o.0 == v || o.1 == v).or_else(|| options.iter().find(|o| o.0.starts_with(&format!("{v} ")))).map(|o| o.0.clone())
                        }
                        None => ht::table_level_default(table, &path),
                    };
                    let Some(pick) = pick else { break };
                    path.push(pick);
                }
                let unused: Vec<&str> = by_level.keys().filter(|k| !used.contains(k)).map(String::as_str).collect();
                if ht::table_level_key(table, &path).is_none() && !unused.is_empty() {
                    self.notes.push(format!("lookup path {}: {} not in noshape's {table}, taken as {}", Value::Object(by_level.clone()), unused.join(", "), path.join(" › ")));
                }
                if ht::table_level_key(table, &path).is_some() {
                    return Err(format!("lookup path {} only partly in noshape's {table} ({})", Value::Object(by_level.clone()), path.join(" › ")));
                }
                Some(json!(path))
            }
            // A decal's image: its element's file tab when fetched, else a placeholder (a decal colours a face, it makes no
            // geometry: the surf-intro documents' "Instructions" decals, their image elements not fetched).
            "BTMParameterReferenceImage" => {
                let element = p["namespace"].as_str().unwrap_or("").split("::").find_map(|x| x.strip_prefix('e')).unwrap_or("").to_string();
                match self.studios.get(&element).cloned() {
                    Some(tab) => Some(json!(tab)),
                    None => {
                        let tab = self.placeholder_image().ok_or("no placeholder image")?;
                        self.notes.push(format!("image {element} not fetched: a placeholder"));
                        Some(json!(tab))
                    }
                }
            }
            // A table from another element (Variable's lookup mode): none chosen is nothing to set.
            "BTMParameterReferenceTable" if p["elementLibraryData"]["elementLibraryId"].as_str().is_none_or(str::is_empty) => None,
            "BTMParameterFeatureList" => {
                // An id no feature of the document has (deleted in live) names nothing, as in live.
                let ids: Vec<String> = p["featureIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id| self.feature_ids.contains_key(*id) || self.features.iter().any(|f| f["featureId"] == *id)).map(|id| self.feature_ids.get(id).map(|o| format!("feature:{o}")).ok_or_else(|| format!("feature {id} was not built"))).collect::<Result<_, _>>()?;
                Some(json!(ids))
            }
            // A Frame's profile sketch in another Part Studio of the document: ours `<tab id>#<sketch>.4294967295`
            // (psui's Select sketch › Current document), that studio built first.
            "BTMParameterReferencePartStudio" if p["parameterId"] == "profileSketch" => Some(json!(self.studio_sketch(p)?)),
            // A Form's tool from Onshape's form library: ours the built-in form of that Part Studio, in its configuration.
            "BTMParameterReferencePartStudio" if p["parameterId"] == "formPartStudio" => Some(json!(library_form(p)?)),
            _ => return Err(format!("parameter type {ty} not translated")),
        })
    }

    /// [`Self::param`]'s `profileSketch` of another Part Studio: its element from the namespace ("e<element>::m…"),
    /// its sketch from the query's feature; one of Onshape's standard profiles is ours of the built-in library. That studio
    /// is built at its default configuration: another one is reported.
    fn studio_sketch(&mut self, p: &Value) -> Result<String, String> {
        let ns = p["namespace"].as_str().unwrap_or("");
        let element = ns.split("::").find_map(|x| x.strip_prefix('e')).ok_or_else(|| format!("profile studio `{ns}`: no element"))?;
        if let Some(v) = library_profile(p, self.profile_options.get(element).and_then(Value::as_object)) {
            return v;
        }
        // A Part Studio fetched beside the document as a Derived's source (derived/<element>/): built on first use.
        if !self.other_studios.contains_key(element) && self.derived_sources.contains_key(element) {
            let mut problems = Vec::new();
            let (tab, made) = self.derived_source(element, &mut problems)?;
            self.notes.extend(problems.into_iter().map(|p| format!("profile studio {element}: {p}")));
            // Its sketches by live's feature id (`sketch:<id>` ↦ `body:<ours>.…`).
            let sketches = made.iter().filter_map(|(k, v)| Some((k.strip_prefix("sketch:")?.to_string(), v.strip_prefix("body:")?.split('.').next()?.to_string()))).collect();
            self.other_studios.insert(element.to_string(), (tab, sketches));
        }
        let (tab, ids) = self.other_studios.get(element).ok_or_else(|| format!("profile studio {element} not built"))?;
        let q = &p["partQuery"]["queries"][0];
        let fid = q["featureId"].as_str().ok_or("profile sketch: no feature in its query")?;
        let sketch = ids.get(fid).ok_or_else(|| format!("profile sketch {fid} was not built"))?;
        if p["configuration"].as_array().is_some_and(|c| !c.is_empty()) && !self.other_studio_default(element, &p["configuration"]) {
            return Err("profile studio: a configuration other than its default".into());
        }
        Ok(format!("{tab}#{sketch}.{}", u32::MAX))
    }

    /// Whether `config` (live's parameter list) is the source studio's default (its studio JSON in `other_defaults`).
    fn other_studio_default(&self, element: &str, config: &Value) -> bool {
        let Some(defaults) = self.other_defaults.get(element) else { return false };
        config.as_array().into_iter().flatten().all(|c| c["parameterId"].as_str().is_some_and(|id| defaults.get(id) == Some(&c["value"])))
    }

    /// Our reference ids for one Onshape query.
    /// A query's entities of ours. Ids that only a sketch body places (live's sketch wire bodies and regions) go
    /// after the query's text: the sketch entity it names places them better than the geometry (a revolve's axis
    /// line, a region among its neighbours).
    fn query(&mut self, k: usize, q: &Value) -> Result<Vec<String>, String> {
        let ids: Vec<&str> = q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let sketch_only = !ids.is_empty() && ids.iter().all(|id| (0..=k).any(|j| self.refs.get(&(j, id.to_string())).is_some_and(|r| r.sketch)));
        // Sketch regions with live's own geometry (its sketch bodies file: area and box, live 2267; refs.js's region
        // lines: their area): the text's regions while their area is live's for these ids, else the ids' (a region
        // query's text names all of its sketch's regions, qSketchRegion(…, true); asm-suspension's Extrude 1 ring, whose
        // text names the disc inside it).
        let live_area: Option<f64> = ids
            .iter()
            .map(|id| (0..=k).rev().find_map(|j| self.refs.get(&(j, id.to_string())).filter(|r| r.kind == "SKETCH_REGION" && (r.sketch_file || r.sketch)).and_then(|r| r.measure)))
            .sum();
        if sketch_only && let Some(want) = live_area {
            let text = self.query_text_first(k, q);
            if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                let got = text.as_ref().ok().and_then(|f| self.regions_area(f));
                eprintln!("TRACE regions {:?}: live {:.6} mm², the text's {:?} mm² ({:?})", ids, want * 1e6, got.map(|a| a * 1e6), text);
            }
            if let Ok(found) = &text
                && self.regions_area(found).is_some_and(|a| (a - want).abs() <= 1e-3 * want)
                && !self.regions_elsewhere(k, &ids, found)
            {
                return text;
            }
            // Not the ids' regions where the face the sketch is on splits them (their keys hold imprinted segments,
            // from 2^31) when another of the feature's queries names the same whole region: live picked the pieces of
            // that region, the text's whole one (c2-impeller-loft's Extrude 4: two pieces split by the target's own
            // imprint, extruded apart, fail up to it; the whole matches live). One query alone takes its piece
            // (c2-sm-rocker-enclosure-body's Extrude 3).
            let imprinted = |ids: &[String]| ids.iter().any(|id| id.rsplit_once(':').is_some_and(|(_, keys)| keys.split(',').skip(1).any(|k| k.parse::<u64>().is_ok_and(|v| v >= 1 << 31))));
            if let Ok(found) = self.query_with(k, q, true)
                && !found.is_empty()
                && !(imprinted(&found) && text.as_ref().is_ok_and(|t| !t.is_empty() && !imprinted(t) && self.shares_whole_region(k, q, t)))
            {
                return Ok(found);
            }
            return text;
        }
        let text = q["queryString"].as_str().unwrap_or("").to_string();
        let import = text.contains("importOp") && text.contains("IMPORT");
        let found = self.query_text_first(k, q);
        if !import {
            return found;
        }
        match found {
            Ok(ids) if !ids.is_empty() => {
                self.import_bodies.insert(text, ids.clone());
                Ok(ids)
            }
            other => self.import_bodies.get(&text).cloned().map(Ok).unwrap_or(other),
        }
    }

    /// Whether another query of feature `k` (other ids) names the same region `text` by its text.
    fn shares_whole_region(&mut self, k: usize, q: &Value, text: &[String]) -> bool {
        let others: Vec<Value> = self.features.get(k).and_then(|f| f["parameters"].as_array()).into_iter().flatten().flat_map(|p| p["queries"].as_array().cloned().unwrap_or_default()).filter(|o| o["deterministicIds"] != q["deterministicIds"] && o["queryString"].as_str().is_some_and(|t| !t.is_empty())).collect();
        others.iter().any(|o| self.query_text_first(k, o).is_ok_and(|t| t == text))
    }

    /// [`Self::query`] for ids only a sketch body places: the query's text first, then its ids.
    fn query_text_first(&mut self, k: usize, q: &Value) -> Result<Vec<String>, String> {
        let ids: Vec<&str> = q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let sketch_only = !ids.is_empty() && ids.iter().all(|id| (0..=k).any(|j| self.refs.get(&(j, id.to_string())).is_some_and(|r| r.sketch)));
        if sketch_only && !q["queryString"].as_str().unwrap_or("").is_empty()
            && let Ok(found) = self.query_with(k, q, false)
            && !found.is_empty()
            && !self.names_stale_curves(q["queryString"].as_str().unwrap_or(""))
        {
            return Ok(found);
        }
        // A sketch entity named in the text is that entity, before anything lying where live's id is (c2-rings-loft's
        // Revolve 1 axis: the Axis sketch's line, not a construction point of the profile's sketch on it); a Mate
        // connector feature's connector too, not the vertex at its origin (c2-config-parts-linear-rail's Linear pattern
        // 1 along Mate connector 1).
        if let Some(es) = q["queryString"].as_str().and_then(|t| self.sketch_entities_from_query(t).or_else(|| self.mate_connector_from_query(t).map(|e| vec![e]))) {
            return Ok(es);
        }
        self.query_with(k, q, true)
    }

    /// A Mate connector feature's connector (`dummyQuery(id+"F….mateConnectorOp", …)`, written or packed): ours.
    fn mate_connector_from_query(&self, text: &str) -> Option<String> {
        // (Or the bodies a Mate connector feature made, `qCreatedBy(makeId("F…"), EntityType.BODY)`: its connector, as
        // c2-cov2-transform-curvepattern-split-moveface-draft-loft's Transform by mate connectors picks them.)
        let made_by_connector = || {
            let fid = text.split("qCreatedBy(makeId(\"").nth(1)?.split('"').next()?;
            (text.contains("EntityType.BODY") && self.features.iter().any(|f| f["featureId"] == fid && f["featureType"] == "mateConnector")).then(|| fid.to_string())
        };
        let fid = text.split("id+\"").nth(1).and_then(|r| r.split(".mateConnectorOp\"").next()).filter(|f| !f.contains('"')).map(str::to_string).or_else(|| packed_strings_of(text).iter().find_map(|s| s.strip_suffix(".mateConnectorOp").map(str::to_string))).or_else(made_by_connector)?;
        self.feature_ids.get(&fid).map(|ours| format!("mc:{ours}.0"))
    }

    /// Our sketch `id`'s sketch_get (cached until an edit can change it, [`Self::call`]: asm-infento-subs' studio
    /// 1dc32b read every earlier sketch again each step, 0.3–2.3 s each); None for a feature that isn't a sketch.
    fn sketch_geometry(&mut self, id: &str) -> Option<Value> {
        if let Some(g) = self.sketch_cache.get(id) {
            return (!g.is_null()).then(|| g.clone());
        }
        let args = match self.sketch_tabs.get(id) {
            Some(tab) => json!({ "tab": tab, "sketch": id }),
            None => json!({ "sketch": id }),
        };
        let g = self.call("sketch_get", args).unwrap_or(Value::Null);
        self.sketch_cache.insert(id.to_string(), g.clone());
        (!g.is_null()).then_some(g)
    }

    /// The total area (m²) of our sketch regions `ids` ("region:<sketch>:<keys>"), when all are regions.
    fn regions_area(&mut self, ids: &[String]) -> Option<f64> {
        let mut total = 0.0;
        for id in ids {
            let sketch = id.strip_prefix("region:")?.split(':').next()?.to_string();
            let g = self.sketch_geometry(&sketch)?;
            let k = per_unit(&g["units"]);
            let r = g["regions"].as_array()?.iter().find(|r| r["id"] == id.as_str())?;
            total += r["area"].as_f64()? * k * k;
        }
        (!ids.is_empty()).then_some(total)
    }

    /// Whether our regions `found` have another box than live's for its `ids`: a circle's other half has the same area
    /// (asm-infento-subs' Extrude 9 took the half ring inside the block). Only a sketch along the axes has a box to
    /// compare.
    fn regions_elsewhere(&mut self, k: usize, ids: &[&str], found: &[String]) -> bool {
        let grow = |b: Option<[[f64; 3]; 2]>, p: [f64; 3]| {
            let [lo, hi] = b.unwrap_or([p, p]);
            Some([std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i]))])
        };
        let mut live = None;
        for id in ids {
            let Some([lo, hi]) = (0..=k).rev().find_map(|j| self.refs.get(&(j, id.to_string()))).and_then(|r| r.bbox) else { return false };
            live = grow(grow(live, lo), hi);
        }
        let mut ours = None;
        for id in found {
            let Some(sketch) = id.strip_prefix("region:").and_then(|r| r.split(':').next()).map(str::to_string) else { return false };
            let Some(g) = self.sketch_geometry(&sketch) else { return false };
            let u = per_unit(&g["units"]);
            let (Some(o), Some(x), Some(y)) = (f3(&g["frame"]["origin"]), f3(&g["frame"]["x"]), f3(&g["frame"]["y"])) else { return false };
            if [x, y].iter().any(|d| d.iter().all(|c| c.abs() < 1.0 - 1e-9)) {
                return false;
            }
            let Some(r) = g["regions"].as_array().and_then(|r| r.iter().find(|r| r["id"] == id.as_str())) else { return false };
            for corner in ["min", "max"] {
                let c = &r["bounds"][corner];
                let (Some(cx), Some(cy)) = (c[0].as_f64(), c[1].as_f64()) else { return false };
                ours = grow(ours, std::array::from_fn(|i| (o[i] + x[i] * cx + y[i] * cy) * u));
            }
        }
        let (Some(live), Some(ours)) = (live, ours) else { return false };
        let size = (0..3).map(|i| live[1][i] - live[0][i]).fold(0.0, f64::max);
        (0..2).any(|e| (0..3).any(|i| (live[e][i] - ours[e][i]).abs() > 0.1 * size))
    }

    /// Whether a query's text names sketch curves its sketch doesn't have (written when the sketch held others: c2-duct-
    /// multipart's Extrude 3 names Sketch 5's side triangles by curves since redrawn), so its ids place it better.
    fn names_stale_curves(&self, text: &str) -> bool {
        let Some(packed) = text.split("qCompressed(1.0,\"").nth(1).and_then(|t| t.split('"').next()) else { return false };
        let Ok(tree) = noshape_model::custom::host::packed::unpack(packed) else { return false };
        let mut strings = Vec::new();
        packed_strings(&tree, &mut strings);
        let mut sketch: Option<String> = None;
        let mut stale = false;
        for w in strings.windows(2) {
            if let Some(sk) = w[0].strip_suffix(".wireOp") {
                sketch = Some(sk.to_string());
            }
            if w[0] == "sketchEntityId"
                && let Some(sk) = sketch.as_ref().filter(|sk| self.feature_ids.contains_key(*sk))
                && self.curve_of(sk, &w[1]).is_none()
                && !self.sketch_entities.contains_key(&(sk.clone(), w[1].clone()))
            {
                stale = true;
            }
        }
        stale
    }

    fn query_with(&mut self, k: usize, q: &Value, use_ids: bool) -> Result<Vec<String>, String> {
        // A mate connector by the feature that made it (a Hole's in-feature
        // one): its id may name a face too (prize-wheel-tim).
        // A cPoint sub-feature's vertex (a Bridging curve's Edge point): ours, before live's id for it, whose point no vertex
        // of ours holds (c2-surf-workshop-britatap's Side blend curve took the nearest vertex).
        if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualCreatedByQuery"))
            && let Some(f) = q["featureId"].as_str()
            && self.sub_points.contains_key(f)
        {
            return Ok(vec![format!("{SUB_POINT}{f}")]);
        }
        if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualCreatedByQuery"))
            && q["bodyType"] == "MATE_CONNECTOR"
            && let Some(f) = q["featureId"].as_str()
        {
            if self.sub_params.contains_key(f) {
                return Ok(vec![format!("{SUB_FEATURE}{f}")]);
            }
            if let Some(ours) = self.feature_ids.get(f) {
                return Ok(vec![format!("mc:{ours}.0")]);
            }
        }
        // A sketch's vertices (Point pattern's locations): its curves' ends
        // (construction ones too) and its points, one per position.
        if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualSketchUniqueVerticesQuery"))
            && let Some(ours) = q["featureId"].as_str().and_then(|f| self.feature_ids.get(f)).cloned()
        {
            let g = self.call("sketch_get", json!({ "sketch": ours }))?;
            let entities: Vec<&Value> = g["entities"].as_array().into_iter().flatten().collect();
            let ends: Vec<&str> = entities.iter().flat_map(|e| [&e["start_point"], &e["end_point"]]).filter_map(Value::as_str).collect();
            let centres: Vec<&str> = entities.iter().filter_map(|e| e["center_point"].as_str()).collect();
            let mut seen: Vec<[f64; 2]> = Vec::new();
            let mut out = Vec::new();
            for e in entities.iter().filter(|e| e["type"] == "point") {
                let Some(id) = e["id"].as_str() else { continue };
                let end = ends.contains(&id);
                if !end && (centres.contains(&id) || e["construction"] == true) {
                    continue;
                }
                let Some(at) = e["at"][0].as_f64().zip(e["at"][1].as_f64()).map(|(u, v)| [u, v]) else { continue };
                if !seen.iter().any(|p| (p[0] - at[0]).hypot(p[1] - at[1]) < 1e-9) {
                    seen.push(at);
                    out.push(id.to_string());
                }
            }
            return Ok(out);
        }
        let ids: Vec<String> = q["deterministicIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let text = q["queryString"].as_str().unwrap_or("");
        if ids.is_empty() && text.is_empty() && q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualQuery-")) {
            return Err("an empty query in live's fetch (no ids, no query)".into());
        }
        // A sketch region query without its text (live's UI fetch): the
        // regions of its sketch, as Onshape writes it.
        let written;
        let mut named = None;
        let text = match (text.is_empty(), q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualSketchRegionQuery")), q["featureId"].as_str()) {
            (true, true, Some(sk)) => {
                written = format!("query = qSketchRegion(id + \"{sk}\", {});", q["filterInnerLoops"] == true);
                named = (!ids.is_empty()).then_some(ids.len());
                written.as_str()
            }
            _ => text,
        };
        // The default planes' and the Origin's deterministic ids (fixed in every Part Studio): ours, before any line's
        // geometry (c2-hunting-knife's Sketch 6 mirrors about JCC, the Front plane; by its box another face).
        if let [id] = ids.as_slice()
            && let Some(p) = DEFAULT_IDS.iter().find(|(i, _)| i == id).map(|(_, p)| p)
        {
            return Ok(vec![p.to_string()]);
        }
        // A Plane feature's plane (`dummyQuery(id+"F….planeOp", …)`, or packed: `DUMMY` of "F….planeOp"): ours, before any
        // line's geometry (live's refs read it as the plane body's face: c2-loft-guide-curves-wave-washer's Sketch 2 on
        // Plane 1); not an edge or vertex a Split's plane imprinted (c2-opt-draft-pull-refillet's Draft 3 parting edges).
        let plane_op = text.split("id+\"").nth(1).and_then(|r| r.split(".planeOp\"").next()).filter(|f| !f.contains('"')).map(str::to_string);
        let packed_plane = || {
            let strings = packed_strings_of(text);
            if strings.iter().any(|s| s == "EDGE" || s == "VERTEX") {
                return None;
            }
            strings.iter().find_map(|s| s.strip_suffix(".planeOp").map(str::to_string))
        };
        if let Some(fid) = plane_op.or_else(packed_plane)
            && let Some(ours) = self.feature_ids.get(&fid)
        {
            return Ok(vec![format!("fplane:{ours}")]);
        }
        // A Helix's or fit spline's curve (packed `DUMMY` BODY of "F….opHelix" / "….opFitSpline"): ours of that feature, before
        // any line's geometry (by_geometry finds no wire body: c2-config-parts-screws' Sweep 1 path took a part); its ends are
        // fit_spline_vertex_from_query's.
        let strings = packed_strings_of(text);
        if strings.iter().any(|s| s == "DUMMY")
            && strings.iter().any(|s| s == "BODY")
            && !strings.iter().any(|s| s == "VERTEX" || s == "EDGE")
            && let Some(fid) = strings.iter().find_map(|s| s.strip_suffix(".opHelix").or_else(|| s.strip_suffix(".opFitSpline")))
            && let Some(ours) = self.feature_ids.get(fid)
        {
            return Ok(vec![format!("body:{ours}.0")]);
        }
        // Not placed just before feature k (live's line after a sketch has no
        // bodies): where an earlier line has them all (an id names one entity).
        let k = self.line_with(k, &ids);
        if use_ids && !ids.is_empty() && ids.iter().all(|id| self.refs.contains_key(&(k, id.clone()))) {
            let found: Vec<String> = match ids.iter().map(|id| self.by_geometry(k, id)).collect::<Result<Vec<_>, _>>() {
                Ok(found) => {
                    let mut out = Vec::new();
                    for (id, e) in ids.iter().zip(found) {
                        match self.sheet_as_faces(k, id, &e) {
                            Some(faces) => out.extend(faces),
                            None => out.push(e),
                        }
                    }
                    out
                }
                Err(e) => self.regions_by_sum(k, &ids).ok_or(e)?,
            };
            // A swept edge a Boolean split: Onshape's query keeps every piece.
            let strings = packed_strings_of(text);
            if strings.iter().any(|s| s == "SPLIT") && strings.iter().any(|s| s == "SWEPT_EDGE") {
                return Ok(self.with_collinear_pieces(found));
            }
            return Ok(found);
        }
        if let Some(p) = default_plane(text) {
            return Ok(vec![p.to_string()]);
        }
        // "Created by" selections: a sketch's faces are its regions, a
        // feature's bodies its parts, else every face / edge it made.
        if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualCreatedByQuery"))
            && let Some(fid) = q["featureId"].as_str()
        {
            let ours = self.feature_ids.get(fid).cloned().ok_or_else(|| format!("feature {fid} was not built"))?;
            let kind = q["entityType"].as_str().unwrap_or("BODY");
            if q["bodyType"] == "MATE_CONNECTOR" {
                return Ok(vec![format!("mc:{ours}.0")]);
            }
            if kind == "FACE" && let Ok(g) = self.call("sketch_get", json!({ "sketch": ours })) {
                return Ok(g["regions"].as_array().into_iter().flatten().filter_map(|r| r["id"].as_str().map(str::to_string)).collect());
            }
            // A sketch's wire edges: its curves (without construction ones
            // when filtered).
            if kind == "EDGE"
                && let Ok(g) = self.call("sketch_get", json!({ "sketch": ours }))
            {
                let no_construction = q["filterConstruction"] == true;
                return Ok(g["entities"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|e| e["type"] != "point" && !(no_construction && e["construction"] == true))
                    .filter_map(|e| e["id"].as_str().map(str::to_string))
                    .collect());
            }
            let (list, field) = match kind {
                "EDGE" => ("edges", "id"),
                "VERTEX" => ("vertices", "id"),
                "FACE" => ("faces", "id"),
                _ => ("faces", "part"),
            };
            let r = self.call("query_entities", json!({ "kind": list, "created_by": ours, "limit": 10000 }))?;
            let mut ids: Vec<String> = Vec::new();
            for id in r[list].as_array().into_iter().flatten().filter_map(|e| e[field].as_str()) {
                if !ids.iter().any(|x| x == id) {
                    ids.push(id.to_string());
                }
            }
            if !ids.is_empty() {
                return Ok(ids);
            }
        }
        // The default planes' and the Origin's deterministic ids (fixed in
        // every Part Studio), also when the query text is empty.
        if let [id] = ids.as_slice()
            && let Some(p) = DEFAULT_IDS.iter().find(|(i, _)| i == id).map(|(_, p)| p)
        {
            return Ok(vec![p.to_string()]);
        }
        // Part ids alone, without live's geometry (an assembly corpus' studio): when they can only be ours: our one
        // part, or as many ids as we have parts (ranks among the final parts shift once a part merges away).
        if !ids.is_empty() && ids.iter().all(|id| self.part_order.contains(id)) {
            let ours = self.call("query_parts", json!({}))?;
            let all: Vec<String> = ours["parts"].as_array().into_iter().flatten().filter(|p| p["kind"] == "Solid").filter_map(|p| p["id"].as_str().map(str::to_string)).collect();
            if all.len() == ids.len() {
                return Ok(all);
            }
            // Else each by the feature that made it (`part_by_creator`).
            let by_creator: Vec<String> = ids.iter().filter_map(|id| self.part_by_creator(k, id, &all)).collect();
            if by_creator.len() == ids.len() && by_creator.iter().collect::<std::collections::HashSet<_>>().len() == ids.len() {
                return Ok(by_creator);
            }
        }
        // The Origin, packed (`DUMMY` of "Origin.pointOp": c2-housing-draft's Bohrung 1, its in-feature mate connector).
        if ids.is_empty() && names_the_origin(text) {
            return Ok(vec!["origin".into()]);
        }
        // A Composite part feature's part (`DUMMY` BODY created by "F….opCreateCompositePart": asm-infento-subs' studio
        // 1dc32b, Transform 16 / 17 / 23 / 24 / 46 and Mirror 4 move composite parts): ours of that feature.
        if let Some(fid) = packed_strings_of(text).iter().find_map(|s| s.strip_suffix(".opCreateCompositePart").map(str::to_string))
            && let Some(ours) = self.feature_ids.get(&fid)
        {
            return Ok(vec![format!("body:{ours}.0")]);
        }
        if let Some(mc) = self.mate_connector_from_query(text) {
            return Ok(vec![mc]);
        }
        if let Some(r) = self.blended_face_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.blend_vertex_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.blend_edge_from_query(text) {
            return r;
        }
        if let Some(r) = self.imprinted_vertex_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.ruled_piece_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.region_from_query(text)? {
            return Ok(vec![r]);
        }
        if let Some(es) = self.sketch_entities_from_query(text) {
            return Ok(es);
        }
        if let Some(r) = self.extrude_name_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.hole_face_from_query(text) {
            return r.map(|e| vec![e]);
        }
        if let Some(r) = self.fit_spline_vertex_from_query(text) {
            return r.map(|e| vec![e]);
        }
        // sketchEntityQuery(id+"F….wireOp", EntityType.EDGE, "<entity>").
        if let Some(rest) = text.split("sketchEntityQuery(id+\"").nth(1)
            && let Some((sk, after)) = rest.split_once(".wireOp\"")
            && let Some(e) = after.split('"').nth(1)
            && let Some(ours) = self.sketch_entities.get(&(sk.to_string(), e.to_string()))
        {
            return Ok(vec![ours.clone()]);
        }
        // qCreatedBy(id + "F…", EntityType.BODY): the parts a feature made.
        if let Some(fid) = text.split("qCreatedBy(id + \"").nth(1).and_then(|r| r.split('"').next())
            && text.contains("EntityType.BODY")
        {
            let ours = self.feature_ids.get(fid).cloned().ok_or_else(|| format!("feature {fid} was not built"))?;
            let f = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 200 }))?;
            let mut parts: Vec<String> = f["faces"].as_array().into_iter().flatten().filter_map(|x| x["part"].as_str().map(str::to_string)).collect();
            parts.dedup();
            if !parts.is_empty() {
                return Ok(parts);
            }
        }
        // qCreatedBy(makeId("Top"), EntityType.FACE): a default plane; of a
        // Plane feature: its plane.
        if let Some(fid) = text.split("qCreatedBy(makeId(\"").nth(1).and_then(|r| r.split('"').next())
            && text.contains("EntityType.FACE")
        {
            if let Some(p) = default_plane(&format!("{fid}.planeOp")) {
                return Ok(vec![p.to_string()]);
            }
            if let Some(ours) = self.feature_ids.get(fid) {
                return Ok(vec![format!("fplane:{ours}")]);
            }
        }
        // qUnion([qContainsPoint(…), …]): each (c2-opt-sweep-lock-direction's Sweep 2 path, two sketch lines).
        if let Some(items) = text.split_once("qUnion([").and_then(|(_, r)| top_level_items(r))
            && items.len() > 1
            && items.iter().all(|i| i.starts_with("qContainsPoint("))
        {
            let mut out: Vec<String> = Vec::new();
            for i in items {
                for e in self.query_with(k, &json!({ "queryString": format!("query={i};") }), use_ids)? {
                    if !out.contains(&e) {
                        out.push(e);
                    }
                }
            }
            return Ok(out);
        }
        // qContainsPoint(…EntityType.EDGE / FACE / VERTEX…, vector(x, y, z) * unit),
        // or of qSketchRegion(makeId("F…")): the sketch's region holding the point.
        if let Some(rest) = text.split("qContainsPoint(").nth(1)
            && let Some(v) = rest.split("vector(").nth(1)
        {
            let (nums, unit) = v.split_once(')').unwrap_or((v, ""));
            let c: Vec<f64> = nums.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            let scale = if unit.contains("millimeter") { 1e-3 } else if unit.contains("inch") { 0.0254 } else if unit.contains("centimeter") { 1e-2 } else { 1.0 };
            if let Some(sk) = rest.strip_prefix("qSketchRegion(makeId(\"").and_then(|r| r.split('"').next())
                && c.len() == 3
            {
                let ours = self.feature_ids.get(sk).cloned().ok_or_else(|| format!("sketch {sk} was not built"))?;
                let g = self.call("sketch_get", json!({ "sketch": ours, "at": mm([c[0] * scale, c[1] * scale, c[2] * scale]) }))?;
                let found: Vec<String> = g["regions"].as_array().into_iter().flatten().filter(|r| r["imprinted"] != true).filter_map(|r| r["id"].as_str().map(str::to_string)).collect();
                return if found.is_empty() { Err(format!("no region of sketch {sk} holds live's point")) } else { Ok(found) };
            }
            // Of qAllModifiableSolidBodies(): the part holding the point (c2-cov2-isocline-query-tag's Composite part 1: its
            // two solids, not the isocline curves beside them).
            if rest.starts_with("qAllModifiableSolidBodies()") && c.len() == 3 {
                let r = LiveRef { kind: "BODY".into(), point: Some([c[0] * scale, c[1] * scale, c[2] * scale]), geometry: Some("Solid".into()), ..Default::default() };
                let key = (k, format!("point:{text}"));
                self.refs.insert(key.clone(), r);
                return self.by_geometry(k, &key.1).map(|e| vec![e]);
            }
            let kind = ["EDGE", "FACE", "VERTEX"].into_iter().find(|k| rest.contains(&format!("EntityType.{k}"))).unwrap_or("EDGE");
            // A vertex holds the point only where it lies: none of ours there is none, as live's query finds none
            // (c2-cov2-isocline-query-tag's Tag 1: its alignment point at the profile's middle, not the nearest corner).
            if kind == "VERTEX" && c.len() == 3 {
                let p = [c[0] * scale, c[1] * scale, c[2] * scale];
                let r = self.call("query_entities", json!({ "kind": "vertices", "at": [mm(p)] }))?;
                let u = per_unit(&r["units"]);
                let at_p = |v: &&Value| v["position"].as_array().is_some_and(|q| (0..3).all(|i| (q[i].as_f64().unwrap_or(f64::NAN) * u - p[i]).abs() < 1e-6));
                let ours = r["vertices"].as_array().and_then(|a| a.first()).filter(at_p).and_then(|v| v["id"].as_str()).map(str::to_string);
                return Ok(ours.or_else(|| self.sketch_point_at(p)).or_else(|| self.sketch_copy_point_at(p)).into_iter().collect());
            }
            if c.len() == 3 {
                // Of a sketch's edges (qCreatedBy(makeId("F…"), EntityType.EDGE)): that sketch's curve there (c2-opt-sweep-twist-scale's
                // paths, sketch lines on no part).
                let sketch = rest.split("qCreatedBy(makeId(\"").nth(1).and_then(|r| r.split('"').next()).is_some_and(|f| self.sketch_entities.keys().any(|(s, _)| s == f));
                let r = LiveRef { kind: kind.into(), point: Some([c[0] * scale, c[1] * scale, c[2] * scale]), sketch, ..Default::default() };
                let key = (k, format!("point:{text}"));
                self.refs.insert(key.clone(), r);
                return self.by_geometry(k, &key.1).map(|e| vec![e]);
            }
        }
        // qAllModifiableSolidBodies(): every part.
        if text.contains("qAllModifiableSolidBodies()") && !text.contains("qOwnedByBody") {
            let parts = self.call("query_parts", json!({}))?;
            return Ok(parts["parts"].as_array().into_iter().flatten().filter_map(|p| p["id"].as_str().map(str::to_string)).collect());
        }
        // qCreatedBy(makeId("F…"), EntityType.EDGE): a sketch's curves, not its construction (c2-cov-frame-endcap's
        // Frame 1 paths).
        if let Some(sk) = text.split("qCreatedBy(makeId(\"").nth(1).and_then(|r| r.split('"').next())
            && text.contains("EntityType.EDGE")
        {
            let mut curves: Vec<(&String, &String)> = self
                .sketch_entities
                .iter()
                .filter(|((s, e), c)| s == sk && !e.contains('.') && !self.construction.contains(&(s.clone(), e.clone())) && !self.sketch_points.iter().any(|(ps, pc)| ps == sk && pc == *c))
                .map(|((_, e), c)| (e, c))
                .collect();
            curves.sort();
            if !curves.is_empty() {
                return Ok(curves.into_iter().map(|(_, c)| c.clone()).collect());
            }
        }
        // qCreatedBy(makeId("F…"), EntityType.VERTEX): a sketch's points.
        if let Some(sk) = text.split("qCreatedBy(makeId(\"").nth(1).and_then(|r| r.split('"').next())
            && text.contains("EntityType.VERTEX")
        {
            let points: Vec<String> = self.sketch_points.iter().filter(|(s, _)| s == sk).map(|(_, e)| e.clone()).collect();
            if !points.is_empty() {
                return Ok(points);
            }
        }
        // qSketchRegion(id + "F…", filterInnerLoops): the sketch's regions;
        // with `true` none inside another's hole (its outer loop is a hole of
        // another region; live: bearing-block-takumi's rings in the bore). The
        // sketch's own curves decide: a piece of a ring that the face's edge
        // split off is no inner loop (live motor-mount-jack's Extrude 3), a
        // piece of an inner region is.
        if let Some((sk, rest)) = sketch_region_query(text) {
            let ours = self.feature_ids.get(sk).cloned().ok_or_else(|| format!("sketch {sk} was not built"))?;
            let g = self.call("sketch_get", json!({ "sketch": ours }))?;
            // (Not the face's imprinted pieces: sketch faces, not regions.)
            let regions: Vec<&Value> = g["regions"].as_array().into_iter().flatten().filter(|r| r["imprinted"] != true).collect();
            let curves = |r: &Value| -> Vec<String> { r["boundary"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect() };
            let outer_only = rest.trim_start_matches([')', ',', ' ']).starts_with("true");
            let outer = |r: &Value| -> Vec<String> { r["outer"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect() };
            let own = |c: &String| c.rsplit(':').next().and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| !noshape_model::regen::features::sketch::is_imprint_entity(n));
            let in_hole_of = |r: &Value, o: &Value, mine: &[String]| {
                let theirs = outer(o);
                let holes: Vec<String> = curves(o).into_iter().filter(|c| !theirs.contains(c)).collect();
                o["id"] != r["id"] && !mine.is_empty() && mine.iter().all(|c| holes.contains(c))
            };
            let inner_by_own = |r: &Value| {
                let mine: Vec<String> = outer(r).into_iter().filter(own).collect();
                regions.iter().any(|o| in_hole_of(r, o, &mine))
            };
            // (A disc a line joins to another region's outline is no hole of it, yet inside it: asm-isaac-ball a04711's
            // Extrude 1, a slot's hole with a line from its centre to the slot's end. Not one the outline runs along
            // and out of, its box past the other's: a04711's Extrude 4, a circle at the outline's corner.)
            let within = |r: &Value, o: &Value| (0..2).all(|i| {
                let (rb, ob) = (&r["bounds"], &o["bounds"]);
                rb["min"][i].as_f64().zip(ob["min"][i].as_f64()).is_some_and(|(a, b)| a > b + 1e-9) && rb["max"][i].as_f64().zip(ob["max"][i].as_f64()).is_some_and(|(a, b)| a < b - 1e-9)
            });
            let enclosed = |r: &Value| match curves(r).as_slice() {
                [c] if own(c) => regions.iter().any(|o| o["id"] != r["id"] && curves(o).contains(c) && within(r, o)),
                _ => false,
            };
            // (Such a disc a line cuts in two: both halves. Infento 1dc32b's Extrude 12, a wheel's 8 mm bore with the
            // line to its centre drawn on through it.)
            let half_of_enclosed = |r: &Value| {
                // (The half round the circle's start names it twice.)
                let set = |r: &Value| curves(r).into_iter().collect::<HashSet<String>>();
                let mine = set(r);
                let (Some(area), true) = (r["area"].as_f64(), mine.len() == 2 && mine.iter().all(own)) else { return false };
                regions.iter().filter(|h| h["id"] != r["id"] && set(h) == mine).any(|h| {
                    let side = |i: usize| {
                        let of = |end: &str, pick: fn(f64, f64) -> f64| Some(pick(r["bounds"][end][i].as_f64()?, h["bounds"][end][i].as_f64()?));
                        Some(of("max", f64::max)? - of("min", f64::min)?)
                    };
                    let disc = side(0).zip(side(1)).zip(h["area"].as_f64()).is_some_and(|((w, d), other)| {
                        let full = std::f64::consts::FRAC_PI_4 * w * w;
                        (w - d).abs() < 1e-4 * w && (area + other - full).abs() < 1e-3 * full
                    });
                    disc && regions.iter().any(|o| o["id"] != r["id"] && o["id"] != h["id"] && curves(o).iter().any(|c| mine.contains(c)) && within(r, o) && within(h, o))
                })
            };
            let inner = |r: &Value| {
                let mine = outer(r);
                if r["inner"] == true || enclosed(r) || half_of_enclosed(r) {
                    return true;
                }
                if mine.iter().any(own) {
                    return inner_by_own(r);
                }
                regions.iter().any(|o| inner_by_own(o) && in_hole_of(r, o, &mine))
            };
            let found: Vec<String> = regions.iter().filter(|r| !outer_only || !inner(r)).filter_map(|r| r["id"].as_str().map(str::to_string)).collect();
            // Some of the sketch's regions named by id (one id each): which
            // is left to the bodies they made.
            // (Live naming more regions than ours has, without live's geometry: all of ours, which cover live's when
            // its sketch splits them finer. asm 11-07, assembly corpus studios.)
            if let Some(n) = named.filter(|n| *n < found.len()) {
                return Err(format!("query not mapped (no live geometry for {n} of the sketch's {} regions)", found.len()));
            }
            return Ok(found);
        }
        // qClosestTo(qCreatedBy(makeId("F…"), EntityType.VERTEX), vector(x, y, z) * unit) without live's geometry: ours at
        // that point (c2-cov2-curves' Fit spline start / end curvature, the ends of a sketch's line chain).
        if let Some(rest) = text.split("qClosestTo(").nth(1)
            && rest.contains("EntityType.VERTEX")
            && let Some((nums, unit)) = rest.split("vector(").nth(1).and_then(|v| v.split_once(')'))
            && let [x, y, z] = nums.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).collect::<Vec<_>>()[..]
        {
            let scale = if unit.contains("millimeter") { 1e-3 } else if unit.contains("inch") { 0.0254 } else if unit.contains("centimeter") { 1e-2 } else { 1.0 };
            let sketch = rest.split("qCreatedBy(makeId(\"").nth(1).and_then(|r| r.split('"').next()).is_some_and(|f| self.sketch_entities.keys().any(|(s, _)| s == f));
            let key = (k, format!("point:{text}"));
            self.refs.insert(key.clone(), LiveRef { kind: "VERTEX".into(), point: Some([x * scale, y * scale, z * scale]), sketch, ..Default::default() });
            return self.by_geometry(k, &key.1).map(|e| vec![e]);
        }
        Err(format!("query not mapped (no live geometry for {}): {}", if ids.is_empty() { "it".to_string() } else { ids.join(", ") }, text.chars().take(80).collect::<String>()))
    }

    /// Where an [`EdgeSide`] points in our sketch (its coordinates): None where its curves aren't ours, aren't lines,
    /// circles or arcs, or don't meet at one point.
    fn edge_side_probe(&self, sk: &str, g: &Value, q: &EdgeSide) -> Option<glam::DVec2> {
        use glam::DVec2;
        #[derive(Clone, Copy)]
        enum C<'a> {
            Line(DVec2, DVec2),
            /// Centre, radius and an arc's start angle and sweep (anticlockwise).
            Circle(DVec2, f64, Option<(f64, f64)>),
            /// A spline, finely sampled.
            Poly(&'a [DVec2]),
        }
        let pt = |v: &Value| Some(DVec2::new(v[0].as_f64()?, v[1].as_f64()?));
        let pt3 = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]);
        // Live's samples of each spline of the sketch, in our sketch's plane and units.
        let k = per_unit(&g["units"]);
        let ours_frame = (pt3(&g["frame"]["origin"]), pt3(&g["frame"]["x"]), pt3(&g["frame"]["y"]));
        let polys: HashMap<String, Vec<DVec2>> = match (self.frames.get(sk), ours_frame) {
            (Some([lo, lx, ly]), (Some(o), Some(x), Some(y))) => self
                .curves
                .iter()
                .filter(|((s, _), poly)| s == sk && poly.len() > 2)
                .map(|((_, id), poly)| {
                    let to_ours = |p: &[f64; 2]| {
                        let w: [f64; 3] = std::array::from_fn(|i| (lo[i] + p[0] * lx[i] + p[1] * ly[i]) / k - o[i]);
                        DVec2::new((0..3).map(|i| w[i] * x[i]).sum(), (0..3).map(|i| w[i] * y[i]).sum())
                    };
                    (id.clone(), poly.iter().map(to_ours).collect())
                })
                .collect(),
            _ => HashMap::new(),
        };
        let curve = |live: &str| -> Option<C> {
            let ours = self.sketch_entities.get(&(sk.to_string(), live.to_string()))?;
            let e = g["entities"].as_array()?.iter().find(|e| e["id"] == ours.as_str())?;
            match e["type"].as_str()? {
                "line" => Some(C::Line(pt(&e["start"])?, pt(&e["end"])?)),
                "circle" => Some(C::Circle(pt(&e["center"])?, e["radius"].as_f64()?, None)),
                "arc" => {
                    let c = pt(&e["center"])?;
                    let (a, b) = (pt(&e["start"])? - c, pt(&e["end"])? - c);
                    let a0 = a.y.atan2(a.x);
                    let sweep = (b.y.atan2(b.x) - a0).rem_euclid(std::f64::consts::TAU);
                    Some(C::Circle(c, a.length(), Some((a0, if sweep == 0.0 { std::f64::consts::TAU } else { sweep }))))
                }
                "spline" => polys.get(live).map(|p| C::Poly(p.as_slice())),
                _ => None,
            }
        };
        // The nearest point of a polyline to `p`, the segment it is on and how far.
        let nearest = |pts: &[DVec2], p: DVec2| -> (DVec2, usize, f64) {
            let mut best = (pts[0], 0, f64::INFINITY);
            for (i, w) in pts.windows(2).enumerate() {
                let d = w[1] - w[0];
                let q = w[0] + d * ((p - w[0]).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0);
                if q.distance(p) < best.2 {
                    best = (q, i, q.distance(p));
                }
            }
            best
        };
        let size = |c: C| match c {
            C::Line(a, b) => a.distance(b),
            C::Circle(_, r, _) => r,
            C::Poly(p) => p.windows(2).map(|w| w[0].distance(w[1])).sum(),
        };
        let tangent = |c: C, p: DVec2| match c {
            C::Line(a, b) => (b - a).normalize_or_zero(),
            C::Circle(o, _, _) => (p - o).perp().normalize_or_zero(),
            C::Poly(pts) => {
                let i = nearest(pts, p).1;
                (pts[i + 1] - pts[i]).normalize_or_zero()
            }
        };
        let edge = curve(&q.edge)?;
        let tol = 1e-6 * size(edge).max(1.0);
        let on = |c: C, p: DVec2| match c {
            C::Line(a, b) => {
                let d = b - a;
                (p - (a + d * ((p - a).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0))).length() <= tol
            }
            C::Circle(o, r, arc) => (p.distance(o) - r).abs() <= tol && arc.is_none_or(|(a0, sweep)| ((p - o).to_angle() - a0).rem_euclid(std::f64::consts::TAU) <= sweep + tol / r || ((p - o).to_angle() - a0).rem_euclid(std::f64::consts::TAU) >= std::f64::consts::TAU - tol / r),
            // (Its samples' chords: a thousandth of it.)
            C::Poly(pts) => nearest(pts, p).2 <= 1e3 * tol,
        };
        // Where two curves meet (a tangent touch once).
        let meet = |a: C, b: C| -> Vec<DVec2> {
            let mut pts = match (a, b) {
                // (A spline meets another curve at its ends here: where the sketch's curves join.)
                (C::Poly(p), o) | (o, C::Poly(p)) => [p[0], p[p.len() - 1]].into_iter().filter(|e| on(o, *e)).collect(),
                (C::Line(p, q), C::Line(u, v)) => {
                    let (d, e) = (q - p, v - u);
                    let den = d.perp_dot(e);
                    if den.abs() < 1e-300 { Vec::new() } else { vec![p + d * ((u - p).perp_dot(e) / den)] }
                }
                (C::Line(p, q), C::Circle(o, r, _)) | (C::Circle(o, r, _), C::Line(p, q)) => {
                    let d = (q - p).normalize_or_zero();
                    let t0 = (o - p).dot(d);
                    let h2 = r * r - (p + d * t0 - o).length_squared();
                    if h2 < -tol * r { Vec::new() } else { let h = h2.max(0.0).sqrt(); vec![p + d * (t0 - h), p + d * (t0 + h)] }
                }
                (C::Circle(o1, r1, _), C::Circle(o2, r2, _)) => {
                    let dist = o1.distance(o2);
                    if dist < 1e-300 { Vec::new() } else {
                        let a = (dist * dist + r1 * r1 - r2 * r2) / (2.0 * dist);
                        let h2 = r1 * r1 - a * a;
                        let (m, n) = (o1 + (o2 - o1) * (a / dist), (o2 - o1).perp() / dist);
                        if h2 < -tol * r1 { Vec::new() } else { let h = h2.max(0.0).sqrt(); vec![m - n * h, m + n * h] }
                    }
                }
            };
            pts.retain(|p| on(a, *p) && on(b, *p));
            pts.dedup_by(|x, y| x.distance(*y) <= tol);
            pts
        };
        // (A twentieth of the edge along it, on it; to the side by half the other curve's distance there, at most a
        // twentieth of that: between the two where they touch (a tangent line's cusp beside a circle), and clear of
        // the regions' tessellation, 1e-5 of their size.)
        let step = 0.05 * size(edge);
        let along = |p: DVec2, by: f64| match edge {
            C::Line(a, b) => p + (b - a).normalize_or_zero() * by,
            C::Circle(o, r, _) => o + DVec2::from_angle(by / r).rotate(p - o),
            C::Poly(pts) => {
                // Walked along the samples from the nearest point, forward (by > 0) or back.
                let (mut at, i, _) = nearest(pts, p);
                let mut left = by.abs();
                let mut j = if by > 0.0 { i + 1 } else { i };
                loop {
                    let next = pts[j];
                    let d = at.distance(next);
                    if d >= left || (by > 0.0 && j + 1 == pts.len()) || (by <= 0.0 && j == 0) {
                        break if d > 0.0 { at + (next - at) * (left.min(d) / d) } else { at };
                    }
                    left -= d;
                    at = next;
                    j = if by > 0.0 { j + 1 } else { j - 1 };
                }
            }
        };
        let distance = |c: C, p: DVec2| match c {
            C::Line(a, b) => {
                let d = b - a;
                (p - (a + d * ((p - a).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0))).length()
            }
            C::Circle(o, r, _) => (p.distance(o) - r).abs(),
            C::Poly(pts) => nearest(pts, p).2,
        };
        let (at, other) = match &q.vertex {
            Some(([a, b], flag)) => {
                let (ca, cb) = (curve(a)?, curve(b)?);
                let [v] = meet(ca, cb)[..] else { return None };
                if !on(edge, v) {
                    return None;
                }
                let other = if *a == q.edge { cb } else { ca };
                (along(v, if *flag < 0.0 { step } else { -step }), Some(other))
            }
            None => (
                match edge {
                    C::Line(a, b) => (a + b) * 0.5,
                    C::Circle(o, r, arc) => o + DVec2::from_angle(arc.map_or(0.0, |(a0, sweep)| a0 + 0.5 * sweep)) * r,
                    C::Poly(pts) => pts[pts.len() / 2],
                },
                None,
            ),
        };
        // A whole line's side is to the left as live's runs (+1), and ours may run the other way.
        let live_dir = || -> Option<DVec2> {
            let (Some([lo, lx, ly]), (Some(o), Some(x), Some(y))) = (self.frames.get(sk), ours_frame) else { return None };
            let poly = self.curves.get(&(sk.to_string(), q.edge.clone()))?;
            let to_ours = |p: &[f64; 2]| {
                let w: [f64; 3] = std::array::from_fn(|i| (lo[i] + p[0] * lx[i] + p[1] * ly[i]) / k - o[i]);
                DVec2::new((0..3).map(|i| w[i] * x[i]).sum(), (0..3).map(|i| w[i] * y[i]).sum())
            };
            Some(to_ours(poly.last()?) - to_ours(poly.first()?))
        };
        // +1 where live's arc runs counterclockwise.
        let live_turn = match (edge, self.curves.get(&(sk.to_string(), q.edge.clone())).map(Vec::as_slice)) {
            (C::Circle(_, _, Some(_)), Some([a, b, c, ..])) => (DVec2::from(*b) - DVec2::from(*a)).perp_dot(DVec2::from(*c) - DVec2::from(*b)).signum(),
            _ => 0.0,
        };
        let side = match (edge, &q.vertex) {
            (C::Line(a, b), None) if live_dir().is_some_and(|d| d.dot(b - a) < 0.0) => -q.side,
            (C::Line(..), _) | (_, Some(_)) => q.side,
            // (A whole spline's samples run as live's curve does.)
            (C::Poly(p), None) if p.first() != p.last() => q.side,
            // (An arc's too, live's may run clockwise: Infento 1dc32b's Extrude 14, a slot wider than its arcs' circles.)
            (C::Circle(..), None) if live_turn != 0.0 => live_turn * q.side,
            _ if q.whole_line_only => return None,
            _ => q.side,
        };
        let off = other.map_or(0.05 * step, |c| (0.5 * distance(c, at)).min(0.05 * step));
        Some(at + tangent(edge, at).perp() * (off * side.signum()))
    }

    /// A sketch region query (Onshape's packed form: a FACE whose
    /// TOPOLOGY is the sketch entities bounding it): our region whose
    /// interior point lies inside those curves. `None`: not a region query.
    fn region_from_query(&mut self, text: &str) -> Result<Option<String>, String> {
        let mut own_edges: Vec<String> = Vec::new();
        let mut packed_side = None;
        let (sk, strings) = match text.split("qCompressed(1.0,\"").nth(1).and_then(|r| r.split('"').next()) {
            Some(packed) => {
                let Ok(tree) = noshape_model::custom::host::packed::unpack(packed) else { return Ok(None) };
                packed_side = packed_edge_side(&tree);
                // A body told apart by region faces is the body's (c2-hunting-knife's Extrude 8 booleanScope: Loft 1's
                // SWEPT_BODY).
                // An edge or vertex is never a region, though the faces it is derived from name a sketch's imprint
                // (asm-infento-subs 74d3d6's Plane 1: three imprint INTERSECT vertices).
                if matches!(packed_entity_type(&tree).as_deref(), Some("BODY" | "EDGE" | "VERTEX")) {
                    return Ok(None);
                }
                // A thickened or extruded face named by its cap or side (a sheet metal wall's `CAP_FACE` of
                // `….wallThicken.*.3D`, through a flange's or fillet's `….copyWalls` SUBSTITUTION: asm-config-assembly
                // studio 08590a's Hole 2 on the arm's outer face) is the solid's, not the region it came from.
                if matches!(packed_query_type(&tree).as_deref(), Some("CAP_FACE" | "SWEPT_FACE" | "SUBSTITUTION")) {
                    return Ok(None);
                }
                let mut strings = Vec::new();
                packed_strings(&tree, &mut strings);
                own_edges = packed_face_edges(&tree);
                let sk = imprint_sketch(&tree, &strings);
                (sk, strings)
            }
            None => imprint_query_words(text),
        };
        // A face the sketch imprints, told by the curves around it (a face
        // swept from sketch curves names them too, without the imprint).
        if !["SKETCH_ENTITY", "FACE", "TOPOLOGY", "IMPRINT"].iter().all(|w| strings.iter().any(|s| s == w)) {
            return Ok(None);
        }
        let Some(sk) = sk else { return Ok(None) };
        let mut segments: Vec<[f64; 2]> = strings.iter().filter_map(|e| self.curve_of(&sk, e)).flat_map(|poly| poly.windows(2).flat_map(|w| [w[0], w[1]]).collect::<Vec<_>>()).collect();
        let ours = self.feature_ids.get(&sk).cloned().ok_or_else(|| format!("sketch {sk} was not built"))?;
        let g = self.call("sketch_get", json!({ "sketch": ours }))?;
        let (o, x, y) = (f3(&g["frame"]["origin"]), f3(&g["frame"]["x"]), f3(&g["frame"]["y"]));
        let (Some(o), Some(x), Some(y)) = (o, x, y) else { return Err("sketch frame".into()) };
        let frame = self.frames.get(&sk).copied();
        // A piece of the face the sketch is on is named by the face's edges too: other sketches' curves they came from
        // ("<sketch>.wireOp" … sketchEntityId), into this sketch's plane.
        let mut derived = false;
        let mut face_edges: Vec<[f64; 2]> = Vec::new();
        if let Some([fo, fx, fy]) = frame {
            let mut of: Option<&str> = None;
            for w in strings.windows(2) {
                if let Some(other) = w[1].strip_suffix(".wireOp").filter(|_| w[0] == "operationId") {
                    of = Some(other);
                }
                let (Some(other), true) = (of.filter(|o| *o != sk), w[0] == "sketchEntityId") else { continue };
                let (Some(poly), Some([go, gx, gy])) = (self.curves.get(&(other.to_string(), w[1].clone())), self.frames.get(other)) else { continue };
                let to_here = |p: &[f64; 2]| {
                    let world: Vec<f64> = (0..3).map(|i| go[i] + p[0] * gx[i] + p[1] * gy[i] - fo[i]).collect();
                    [(0..3).map(|i| world[i] * fx[i]).sum::<f64>(), (0..3).map(|i| world[i] * fy[i]).sum::<f64>()]
                };
                let pieces: Vec<[f64; 2]> = poly.windows(2).flat_map(|p| [to_here(&p[0]), to_here(&p[1])]).collect();
                segments.extend(&pieces);
                face_edges.extend(pieces);
                derived = true;
            }
        }
        if segments.is_empty() {
            return Err(format!("region of sketch {sk}: its curves were not translated"));
        }
        // Named by the sketch's own curves alone: the region its loops make,
        // whole, though the face's edges split it now (live: knob-tim's
        // Extrude 2 adds the whole circle over a hexagonal hole). Ours: its
        // key without the imprinted edges' segments (entity ids from 2^30).
        let whole = |id: &str| -> String {
            if derived {
                return id.to_string();
            }
            let Some((head, keys)) = id.rsplit_once(':') else { return id.to_string() };
            let kept: Vec<&str> = keys.split(',').enumerate().filter(|(i, k)| *i == 0 || k.parse::<u64>().is_ok_and(|v| v < 1 << 31)).map(|(_, k)| k).collect();
            // (Bounded by imprinted curves alone, it keeps them: no key is left otherwise, asm-infento-subs' 1dc32b
            // Extrude 48.)
            if kept.len() < 2 {
                return id.to_string();
            }
            format!("{head}:{}", kept.join(","))
        };
        // Onshape names the region by enough of its boundary curves to tell
        // it apart (TOPOLOGY): ours whose boundary has them all.
        let named: Vec<String> = strings.iter().filter_map(|e| self.sketch_entities.get(&(sk.clone(), e.clone())).cloned()).collect();
        let all: Vec<Value> = g["regions"].as_array().cloned().unwrap_or_default();
        // The region bounded by exactly the face's own edges (the curves its vertices meet are named too, one level
        // down: c2-sm-exhaust-clamp's small circles touching a line and a ring, their disks, not the slivers beside).
        let own: std::collections::BTreeSet<String> = own_edges.iter().filter_map(|e| self.sketch_entities.get(&(sk.clone(), e.clone())).cloned()).collect();
        // (A curve named for several of the face's edges, told apart by their TOPOLOGY, bounds it in as many pieces:
        // asm-scissor-lift b582441a's KICB names three pieces of Plate 1's slot line, the plate's large region, not
        // the sliver beside one piece.)
        let pieces = |r: &Value, e: &str| r["boundary"].as_array().into_iter().flatten().filter(|b| b.as_str() == Some(e)).count();
        let named_pieces = |e: &str| own_edges.iter().filter(|o| self.sketch_entities.get(&(sk.clone(), (*o).clone())).is_some_and(|x| x == e)).count();
        // (Outside the one circle it names, never the circle's own disc: asm-infento-subs 1dc32b's Extrude 28.)
        let is_circle = |id: &String| g["entities"].as_array().into_iter().flatten().any(|e| e["id"] == id.as_str() && e["type"] == "circle");
        let round_circle = own.len() == 1 && own.iter().all(is_circle) && packed_side.as_ref().is_some_and(|q| q.vertex.is_none() && q.side < 0.0);
        if !own.is_empty() && !round_circle && own.len() == own_edges.iter().collect::<std::collections::BTreeSet<_>>().len() && !derived {
            let exact: Vec<&Value> = all.iter().filter(|r| r["boundary"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect::<std::collections::BTreeSet<_>>() == own && own.iter().all(|e| pieces(r, e) >= named_pieces(e))).collect();
            if let [only] = exact.as_slice() {
                return Ok(only["id"].as_str().map(whole));
            }
        }
        let mut bounded: Vec<Value> = all.iter().filter(|r| !named.is_empty() && named.iter().all(|e| r["boundary"].as_array().is_some_and(|b| b.iter().any(|x| x == e)))).cloned().collect();
        if bounded.len() > 1 && bounded.iter().any(|r| own.iter().all(|e| pieces(r, e) >= named_pieces(e))) {
            bounded.retain(|r| own.iter().all(|e| pieces(r, e) >= named_pieces(e)));
        }
        if let [only] = bounded.as_slice() {
            return Ok(only["id"].as_str().map(whole));
        }
        // None has them all: Onshape names a curve that only meets the
        // region's edge too (a tangent line's vertex on it; learning-center-ivan's
        // lobes). The region whose own curves are all named and meet every
        // other named one, the most of them.
        if bounded.is_empty() && !derived && !named.is_empty() {
            let own = |r: &Value| -> Vec<String> { r["boundary"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect() };
            let entity = |id: &str| g["entities"].as_array().into_iter().flatten().find(|e| e["id"] == id).cloned().unwrap_or(Value::Null);
            let tol = 1e-6 / per_unit(&g["units"]);
            let meets_all = |b: &[String]| named.iter().filter(|n| !b.contains(n)).all(|n| b.iter().any(|e| curves_meet(&entity(n), &entity(e), tol)));
            let within: Vec<(usize, &Value)> = all.iter().map(|r| (own(r), r)).filter(|(b, _)| !b.is_empty() && b.iter().all(|e| named.contains(e)) && meets_all(b)).map(|(b, r)| (b.iter().collect::<std::collections::BTreeSet<_>>().len(), r)).collect();
            let most = within.iter().map(|(n, _)| *n).max().unwrap_or(0);
            if let [(_, only)] = within.iter().filter(|(n, _)| *n == most).collect::<Vec<_>>().as_slice() {
                return Ok(only["id"].as_str().map(whole));
            }
        }
        // None has them all, and they don't close round one (a face's region named by curves of which ours bound it
        // with only some, others lying along its neighbours' edges: c2-sm-louver's R8BC): the one region bounded by
        // the most of them.
        if bounded.is_empty() && !named.is_empty() {
            let count = |r: &Value| named.iter().filter(|e| r["boundary"].as_array().is_some_and(|b| b.iter().any(|x| x == e.as_str()))).count();
            let most = all.iter().map(count).max().unwrap_or(0);
            if let [only] = all.iter().filter(|r| most > 0 && count(r) == most).collect::<Vec<_>>().as_slice() {
                return Ok(only["id"].as_str().map(whole));
            }
        }
        let packed_circle = packed_side.as_ref().filter(|q| q.vertex.is_none()).map(|q| (q.edge.clone(), q.side));
        // A text query's face by its edge and side (a piece of a curve from where two curves meet, `INTERSECT`; or the
        // whole curve): the region at a point a hair along that piece from the vertex (-1: the piece starting there, +1:
        // ending there) and a hair to the face's side (+1 its left, as a loop runs; a circle's inside).
        if bounded.len() != 1 && !derived
            && let Some(q) = edge_side_query(text).or(packed_side)
            && let Some(probe) = self.edge_side_probe(&sk, &g, &q)
        {
            let k = per_unit(&g["units"]);
            let at: [f64; 3] = std::array::from_fn(|i| (o[i] + probe.x * x[i] + probe.y * y[i]) * k);
            let found = self.call("sketch_get", json!({ "sketch": ours, "at": mm(at) }))?;
            // (A sketch on a face: its pieces of the face where no region of its own curves holds the point, cf-lighten's
            // pockets.)
            let at_point: Vec<&Value> = found["regions"].as_array().into_iter().flatten().collect();
            let own: Vec<&str> = at_point.iter().filter(|r| r["imprinted"] != true).filter_map(|r| r["id"].as_str()).collect();
            if let [only] = own.as_slice() {
                return Ok(Some(whole(only)));
            }
            if let ([], [piece]) = (own.as_slice(), at_point.as_slice())
                && let Some(id) = piece["id"].as_str()
            {
                return Ok(Some(id.to_string()));
            }
        }
        // The face's edge on a circle or arc and the face's side of it (`…}),-1.0]])]`, the query's last orientation; a
        // packed query's own number: asm-infento-subs 1dc32b's Extrude 3, a hub's disc and the ring round it):
        // -1 the regions outside that circle, +1 those inside (cf-lighten's rings around its holes, the link beside them).
        if bounded.len() > 1 && !derived
            && let Some((edge, side)) = packed_circle.or_else(|| Some((face_edge_entity(text)?, text.rfind("]])]").and_then(|end| text[..end].rsplit_once(',')).and_then(|(_, n)| n.trim().parse::<f64>().ok())?)))
            && let Some(curve) = self.sketch_entities.get(&(sk.clone(), edge)).cloned()
            && let Some(e) = g["entities"].as_array().into_iter().flatten().find(|e| e["id"] == curve.as_str() && (e["type"] == "circle" || e["type"] == "arc"))
        {
            let p = |v: &Value| Some(glam::DVec2::new(v[0].as_f64()?, v[1].as_f64()?));
            let center = p(&e["center"]);
            let radius = e["radius"].as_f64().or_else(|| Some(p(&e["start"])?.distance(center?)));
            if let (Some(c), Some(r)) = (center, radius) {
                let kept: Vec<&Value> = bounded.iter().filter(|g| p(&g["inside"]).is_some_and(|q| (q.distance(c) < r) == (side > 0.0))).collect();
                if let [only] = kept.as_slice() {
                    return Ok(only["id"].as_str().map(whole));
                }
                if !kept.is_empty() && kept.len() < bounded.len() {
                    bounded = kept.into_iter().cloned().collect();
                }
            }
        }
        // One line named and no region bounded by it: it lies along another curve that bounds the region instead
        // (two rectangles' sides on one line, cf-box-dovetail-joint's corners). The region beside it, where only one
        // side has one.
        if bounded.is_empty() && !derived && let [line] = named.as_slice() {
            let entity = g["entities"].as_array().into_iter().flatten().find(|e| e["id"] == line.as_str() && e["type"] == "line");
            let end = |e: &Value, k: &str| Some(glam::DVec2::new(e[k][0].as_f64()?, e[k][1].as_f64()?));
            if let Some((a, b)) = entity.and_then(|e| Some((end(e, "start")?, end(e, "end")?))) {
                let (mid, side) = ((a + b) * 0.5, (b - a).perp().normalize_or_zero() * (1e-3 * a.distance(b)).min(0.01));
                let k = per_unit(&g["units"]);
                let mut beside: Vec<String> = Vec::new();
                for q in [mid + side, mid - side] {
                    let at: [f64; 3] = std::array::from_fn(|i| (o[i] + q.x * x[i] + q.y * y[i]) * k);
                    let found = self.call("sketch_get", json!({ "sketch": ours, "at": mm(at) }))?;
                    beside.extend(found["regions"].as_array().into_iter().flatten().filter(|r| r["imprinted"] != true).filter_map(|r| r["id"].as_str().map(str::to_string)));
                }
                beside.dedup();
                if let [only] = beside.as_slice() {
                    return Ok(Some(whole(only)));
                }
            }
        }
        // A piece of the face (named by face edges too): the pieces whose own
        // curves are exactly the named ones, the one nearest those face edges
        // (each side of a symmetric part names its own edges).
        if derived && !named.is_empty() {
            let own = |r: &Value| -> std::collections::BTreeSet<String> {
                r["boundary"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|e| e.rsplit(':').next().and_then(|n| n.parse::<u64>().ok()).is_some_and(|n| n < 1 << 30)).map(str::to_string).collect()
            };
            let want: std::collections::BTreeSet<String> = named.iter().cloned().collect();
            let exact: Vec<&Value> = bounded.iter().filter(|r| own(r) == want).collect();
            // Named by the face's edges, it reaches them: the region round the named curves out to the face's edges
            // before one inside them that doesn't (c2-sheet-metal-forms' Form 5 on the wall's face around a
            // rectangle, not the rectangle).
            let reaches = |r: &&Value| r["boundary"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|e| e.rsplit(':').next().and_then(|n| n.parse::<u64>().ok()).is_some_and(|n| n >= 1 << 30));
            let exact: Vec<&Value> = if exact.iter().any(reaches) || !bounded.iter().any(|r| reaches(&r)) { exact } else { bounded.iter().filter(|r| reaches(r)).collect() };
            let k = per_unit(&g["units"]);
            let near = |r: &Value| -> f64 {
                let (u, v) = (r["inside"][0].as_f64().unwrap_or(0.0), r["inside"][1].as_f64().unwrap_or(0.0));
                let w: Vec<f64> = (0..3).map(|i| (o[i] + u * x[i] + v * y[i]) * k).collect();
                let p = match frame {
                    Some([fo, fx, fy]) => [(0..3).map(|i| (w[i] - fo[i]) * fx[i]).sum::<f64>(), (0..3).map(|i| (w[i] - fo[i]) * fy[i]).sum::<f64>()],
                    None => [u * k, v * k],
                };
                face_edges.chunks(2).map(|s| {
                    let (d, e) = ([s[1][0] - s[0][0], s[1][1] - s[0][1]], [p[0] - s[0][0], p[1] - s[0][1]]);
                    let t = ((e[0] * d[0] + e[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-30)).clamp(0.0, 1.0);
                    (e[0] - t * d[0]).hypot(e[1] - t * d[1])
                }).fold(f64::INFINITY, f64::min)
            };
            // A mirrored pair names the same edges: each takes one.
            let fresh: Vec<&&Value> = exact.iter().filter(|r| r["id"].as_str().is_some_and(|id| !self.picked.contains(id))).collect();
            let pool = if fresh.is_empty() { exact.iter().collect() } else { fresh };
            if let Some(id) = pool.iter().min_by(|a, b| near(a).total_cmp(&near(b))).and_then(|r| r["id"].as_str()).map(str::to_string) {
                self.picked.insert(id.clone());
                return Ok(Some(id));
            }
        }
        // Several share them: the one bounded by exactly those (a circle cut
        // by two chords: its side piece, not the middle; stef-radijator).
        if bounded.len() > 1 && !derived {
            let want: std::collections::BTreeSet<&str> = named.iter().map(String::as_str).collect();
            let exact: Vec<&Value> = bounded.iter().filter(|r| r["boundary"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<std::collections::BTreeSet<_>>() == want).collect();
            if let [only] = exact.as_slice() {
                return Ok(only["id"].as_str().map(whole));
            }
        }
        // Several share them: the named curve's whole shape decides (a
        // rectangle's `.left` side alone is on both its inside and the region
        // beside it; live: bracket120's Extrude 2 takes the rectangle).
        if bounded.len() > 1 {
            // (A shape's curves share the id before the first dot: a
            // rectangle's `.left`, a polygon's `.seed` and `.pattern.0.1.0`
            // sides; clamp-guillem's hexagons.)
            let shape = |e: &str| e.split_once('.').map(|(p, _)| p.to_string());
            let shapes: std::collections::BTreeSet<String> = strings.iter().filter(|e| self.curves.contains_key(&(sk.clone(), (*e).clone()))).filter_map(|e| shape(e)).collect();
            // Each side not named yet, once; not its construction curves (a
            // polygon's circle).
            let construction = |id: &String| self.construction.contains(&(sk.clone(), id.clone()));
            let siblings = self.curves.iter().filter(|((s, id), _)| *s == sk && !strings.contains(id) && !construction(id) && shape(id).is_some_and(|p| shapes.contains(&p)));
            segments.extend(siblings.flat_map(|(_, poly)| poly.windows(2).flat_map(|w| [w[0], w[1]])));
        }
        // Else (several share them, or none known): the one inside those curves.
        let several = bounded.len() > 1;
        let regions = if bounded.is_empty() { all } else { bounded };
        let mut best: Option<(f64, String)> = None;
        for r in &regions {
            let (u, v) = (r["inside"][0].as_f64().unwrap_or(0.0), r["inside"][1].as_f64().unwrap_or(0.0));
            // Ours (mm, our frame) → Onshape's sketch plane (m).
            let k = per_unit(&g["units"]);
            let w: Vec<f64> = (0..3).map(|i| (o[i] + u * x[i] + v * y[i]) * k).collect();
            let p = match frame {
                Some([fo, fx, fy]) => [(0..3).map(|i| (w[i] - fo[i]) * fx[i]).sum::<f64>(), (0..3).map(|i| (w[i] - fo[i]) * fy[i]).sum::<f64>()],
                None => [u * k, v * k],
            };
            let crossings = segments.chunks(2).filter(|s| (s[0][1] > p[1]) != (s[1][1] > p[1]) && p[0] < s[0][0] + (p[1] - s[0][1]) * (s[1][0] - s[0][0]) / (s[1][1] - s[0][1])).count();
            let area = r["area"].as_f64().unwrap_or(0.0);
            if crossings % 2 == 1
                && best.as_ref().is_none_or(|b| area > b.0)
                && let Some(id) = r["id"].as_str()
            {
                best = Some((area, id.to_string()));
            }
        }
        // (None inside them, several bounded by them: queries naming the same curves from either side of their
        // meeting take one each (cf-lighten's ring, split in two by a tangent line and an arc).)
        if best.is_none() && several && !derived
            && let Some(id) = regions.iter().filter_map(|r| r["id"].as_str()).find(|id| !self.picked.contains(*id)).map(str::to_string)
        {
            self.picked.insert(id.clone());
            return Ok(Some(whole(&id)));
        }
        best.map(|b| Some(whole(&b.1))).ok_or_else(|| format!("no region of ours inside sketch {sk}'s curves {:?}", strings.iter().filter(|e| self.curves.contains_key(&(sk.clone(), (*e).clone()))).collect::<Vec<_>>()))
    }

    /// A vertex a Split imprinted onto a face where two curves of a sketch meet (packed `opSplitFace` `IMPRINT_ON_FACE`,
    /// EntityType.VERTEX, derived from the sketch's curves; c2-hunting-knife's Bridging curve sides): ours nearest the
    /// line through that meeting point along the sketch's normal. `None`: not such a query.
    fn imprinted_vertex_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        if !text.contains("qCompressed(") {
            return None;
        }
        let strings = packed_strings_of(text);
        if !strings.iter().any(|s| s == "IMPRINT_ON_FACE") || strings.last().map(String::as_str) != Some("IMPRINT_ON_FACE") || !strings.iter().any(|s| s == "VERTEX") {
            return None;
        }
        // Each sketch's curves the query names (each named with its sketch), the sketch named last first: the vertex's
        // own come after the face's.
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        let mut current: Option<String> = None;
        for w in strings.windows(2) {
            if let Some(sk) = w[1].strip_suffix(".wireOp").filter(|_| w[0] == "operationId") {
                current = Some(sk.to_string());
            } else if w[0] == "sketchEntityId"
                && let Some(sk) = &current
            {
                let ids = match groups.iter().position(|(g, _)| g == sk) {
                    Some(i) => {
                        let g = groups.remove(i);
                        groups.push(g);
                        &mut groups.last_mut().expect("just pushed").1
                    }
                    None => {
                        groups.push((sk.clone(), Vec::new()));
                        &mut groups.last_mut().expect("just pushed").1
                    }
                };
                ids.push(w[1].clone());
            }
        }
        let ends = |c: &Vec<[f64; 2]>| [c[0], c[c.len() - 1]];
        let meeting = groups.iter().rev().find_map(|(sk, ids)| {
            let curves: Vec<Vec<[f64; 2]>> = ids.iter().filter_map(|e| self.curve_of(sk, e)).filter(|c| c.len() >= 2).collect();
            curves.iter().enumerate().find_map(|(i, a)| {
                curves[i + 1..].iter().find_map(|b| ends(a).into_iter().find(|p| ends(b).iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7)))
            }).map(|p| (sk.clone(), p))
        });
        let Some((sk, corner)) = meeting else { return Some(Err("IMPRINT_ON_FACE vertex: no two of its sketch curves meet".into())) };
        let Some([o, x, y]) = self.frames.get(&sk).copied() else { return Some(Err(format!("IMPRINT_ON_FACE vertex: sketch {sk}'s frame"))) };
        let at: [f64; 3] = std::array::from_fn(|i| o[i] + x[i] * corner[0] + y[i] * corner[1]);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let found = match self.call("query_entities", json!({ "kind": "vertices" })) {
            Ok(f) => f,
            Err(e) => return Some(Err(e)),
        };
        let unit = per_unit(&found["units"]);
        let best = found["vertices"].as_array().into_iter().flatten().filter_map(|v| {
            let p = f3(&v["position"])?;
            let w: [f64; 3] = std::array::from_fn(|i| p[i] * unit - at[i]);
            let t = w[0] * n[0] + w[1] * n[1] + w[2] * n[2];
            let off: f64 = (0..3).map(|i| (w[i] - t * n[i]).powi(2)).sum::<f64>().sqrt();
            Some((off, t.abs(), v["id"].as_str()?.to_string()))
        }).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        Some(match best {
            Some((off, _, id)) if off < 1e-6 => Ok(id),
            Some((off, _, _)) => Err(format!("IMPRINT_ON_FACE vertex: none of ours on sketch {sk}'s point {:?} mm along its normal (nearest {:.4} mm off)", mm(at), off * 1e3)),
            None => Err("IMPRINT_ON_FACE vertex: no vertices of ours".into()),
        })
    }

    /// A fillet's vertex by Onshape's written name (`makeQuery(id+"F….opFillet","BLEND_VERTEX",EntityType.VERTEX,
    /// {"blendedFrom":[an Extrude's swept edge, …],"blendedInto":[two of its faces]})`, cf-snap-hook's Plane 1): ours
    /// where those two faces meet, nearest the line the swept edge ran along. `None`: not such a query.
    fn blend_vertex_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        if !text.contains("\"BLEND_VERTEX\",EntityType.VERTEX") {
            return None;
        }
        let query = inline_query_vars(text)?;
        let list = |key: &str| top_level_items(query.split(&format!("\"{key}\":[")).nth(1)?);
        let (Some(into), Some(from)) = (list("blendedInto"), list("blendedFrom")) else { return Some(Err("BLEND_VERTEX: no blendedFrom / blendedInto".into())) };
        let mut faces = Vec::new();
        for f in &into {
            match self.written_extrude_name(f) {
                Some(Ok(id)) => faces.push(id),
                Some(Err(e)) => return Some(Err(format!("BLEND_VERTEX: {e}"))),
                None => return Some(Err("BLEND_VERTEX: a face it lies on is not an Extrude's".into())),
            }
        }
        let Some(edge) = from.iter().find(|e| e.contains("\"SWEPT_EDGE\"")) else { return Some(Err("BLEND_VERTEX: not blended from a swept edge".into())) };
        let mut sk = None;
        let mut curves = Vec::new();
        for q in edge.split("sketchEntityQuery(id+\"").skip(1) {
            let Some((s, after)) = q.split_once(".wireOp\"") else { continue };
            curves.extend(after.split('"').nth(1).and_then(|e| self.curve_of(s, e)));
            sk = Some(s.to_string());
        }
        let (Some(sk), [a, b]) = (sk, curves.as_slice()) else { return Some(Err(format!("BLEND_VERTEX: {} of its swept edge's 2 curves translated", curves.len()))) };
        let ends = |c: &Vec<[f64; 2]>| [c[0], c[c.len() - 1]];
        let Some(corner) = ends(a).into_iter().find(|p| ends(b).iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7)) else { return Some(Err("BLEND_VERTEX: its swept edge's curves don't meet".into())) };
        let Some([o, x, y]) = self.frames.get(&sk).copied() else { return Some(Err(format!("BLEND_VERTEX: sketch {sk}'s frame"))) };
        let at: [f64; 3] = std::array::from_fn(|i| o[i] + x[i] * corner[0] + y[i] * corner[1]);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let found = match self.call("query_entities", json!({ "kind": "vertices", "of": faces })) {
            Ok(f) => f,
            Err(e) => return Some(Err(e)),
        };
        let unit = per_unit(&found["units"]);
        let best = found["vertices"].as_array().into_iter().flatten().filter_map(|v| {
            let p = f3(&v["position"])?;
            let w: [f64; 3] = std::array::from_fn(|i| p[i] * unit - at[i]);
            let t = w[0] * n[0] + w[1] * n[1] + w[2] * n[2];
            let off: f64 = (0..3).map(|i| (w[i] - t * n[i]).powi(2)).sum::<f64>().sqrt();
            Some((off, v["id"].as_str()?.to_string()))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        Some(best.map(|(_, id)| id).ok_or_else(|| "BLEND_VERTEX: its two faces share no vertex of ours".to_string()))
    }

    /// A chamfer's or fillet's edge by Onshape's written name (`makeQuery(id+"F….opChamfer","BLEND_EDGE",EntityType.EDGE,
    /// {"blendedFrom":[…],"blendedInto":[an Extrude's or Revolve's face]})`, asm-bjr-config 5b44a0's Fillet 1 on Chamfer
    /// 1's edges): ours of that feature lying on that face. `None`: not such a query.
    fn blend_edge_from_query(&mut self, text: &str) -> Option<Result<Vec<String>, String>> {
        if !text.contains("\"BLEND_EDGE\",EntityType.EDGE") {
            return None;
        }
        let query = inline_query_vars(text)?;
        let feature = query.trim_start_matches("query=").trim_start().strip_prefix("makeQuery(id+\"")?.split('"').next()?.rsplit_once(".op")?.0.to_string();
        let Some(ours) = self.feature_ids.get(&feature).cloned() else { return Some(Err(format!("BLEND_EDGE: feature {feature} was not built"))) };
        let Some(into) = top_level_items(query.split("\"blendedInto\":[").nth(1)?) else { return Some(Err("BLEND_EDGE: no blendedInto".into())) };
        let mut faces = Vec::new();
        for f in &into {
            match self.written_extrude_name(f) {
                Some(Ok(id)) => faces.push(id),
                Some(Err(e)) => return Some(Err(format!("BLEND_EDGE: {e}"))),
                None => return Some(Err("BLEND_EDGE: the face it blends into is not an Extrude's or a Revolve's".into())),
            }
        }
        let ids = |r: Result<Value, String>, key: &str| -> Result<Vec<String>, String> { Ok(r?[key].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str().map(str::to_string)).collect()) };
        let made = match ids(self.call("query_entities", json!({ "kind": "edges", "created_by": ours, "limit": 1000 })), "edges") {
            Ok(m) => m,
            Err(e) => return Some(Err(e)),
        };
        let on = match ids(self.call("query_entities", json!({ "kind": "edges", "of": faces, "limit": 1000 })), "edges") {
            Ok(m) => m,
            Err(e) => return Some(Err(e)),
        };
        let both: Vec<String> = made.into_iter().filter(|e| on.contains(e)).collect();
        Some(if both.is_empty() { Err(format!("BLEND_EDGE: no edge of our {feature} on the face it blends into")) } else { Ok(both) })
    }

    /// The fillet face a packed query names `blendedFrom` an Extrude's swept edge at the corner of two sketch curves
    /// (a Hole's in-feature mate connector placed at the CENTER of a rounded corner, clamp-hms): ours, the cylinder
    /// whose axis runs along the extrude next to that corner. `None`: not such a query.
    fn blended_face_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        use noshape_model::custom::host::packed::Packed;
        let packed = text.split("qCompressed(1.0,\"").nth(1)?.split('"').next()?;
        let tree = noshape_model::custom::host::packed::unpack(packed).ok()?;
        let Packed::Tagged(_, top) = &tree else { return None };
        let Packed::Map(tm) = top.as_ref() else { return None };
        let (_, from) = tm.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == "blendedFrom"))?;
        let mut strings = Vec::new();
        packed_strings(from, &mut strings);
        if !strings.iter().any(|s| s == "SWEPT_EDGE") || !strings.iter().any(|s| s.ends_with(".opExtrude")) {
            return None;
        }
        let sk = strings.iter().find_map(|s| s.strip_suffix(".wireOp"))?.to_string();
        let ids: Vec<String> = strings.windows(2).filter(|w| w[0] == "sketchEntityId").map(|w| w[1].clone()).collect();
        let curves: Vec<Vec<[f64; 2]>> = ids.iter().filter_map(|e| self.curve_of(&sk, e)).collect();
        let [a, b] = curves.as_slice() else { return Some(Err(format!("blended edge of sketch {sk}: {} of its 2 curves translated", curves.len()))) };
        let ends = |c: &Vec<[f64; 2]>| [c[0], c[c.len() - 1]];
        let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7;
        let Some(corner) = ends(a).into_iter().find(|p| ends(b).into_iter().any(|q| near(*p, q))) else { return Some(Err(format!("blended edge of sketch {sk}: its curves don't meet"))) };
        let Some([o, x, y]) = self.frames.get(&sk).copied() else { return Some(Err(format!("blended edge: sketch {sk}'s frame"))) };
        let at: [f64; 3] = std::array::from_fn(|i| o[i] + x[i] * corner[0] + y[i] * corner[1]);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let found = match self.call("query_entities", json!({ "kind": "faces", "surface": "cylinder", "near": mm(at), "limit": 12 })) {
            Ok(f) => f,
            Err(e) => return Some(Err(e)),
        };
        // The cylinder along the extrude whose axis is nearest the corner line (a fillet's: r√2 from a right corner).
        let unit = per_unit(&found["units"]);
        let best = found["faces"].as_array().into_iter().flatten().filter_map(|f| {
            let (Some(p), Some(d)) = (f3(&f["axis"]["origin"]), f3(&f["axis"]["direction"])) else { return None };
            let along = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
            if along.abs() < 1.0 - 1e-6 {
                return None;
            }
            // Distance between the two parallel lines (the axis, in the document's units, and the corner line, in m).
            let w: [f64; 3] = std::array::from_fn(|i| p[i] * unit - at[i]);
            let t = w[0] * n[0] + w[1] * n[1] + w[2] * n[2];
            let off: f64 = (0..3).map(|i| (w[i] - t * n[i]).powi(2)).sum::<f64>().sqrt();
            Some((off, f["id"].as_str()?.to_string()))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        Some(best.map(|(_, id)| id).ok_or_else(|| format!("blended edge of sketch {sk}: no rounded corner of ours there")))
    }

    /// The first sketch entity of ours a packed query names anywhere in it (`<sketch>.wireOp` … `sketchEntityId`),
    /// whatever was made of it after.
    fn sketch_entity_named(&self, text: &str) -> Option<String> {
        let packed = text.split("qCompressed(1.0,\"").nth(1)?.split('"').next()?;
        let tree = noshape_model::custom::host::packed::unpack(packed).ok()?;
        let mut strings = Vec::new();
        packed_strings(&tree, &mut strings);
        let sketches: Vec<&str> = strings.iter().filter_map(|s| s.strip_suffix(".wireOp")).collect();
        strings.windows(2).filter(|w| w[0] == "sketchEntityId").find_map(|w| sketches.iter().find_map(|sk| self.sketch_entities.get(&(sk.to_string(), w[1].clone())).cloned()))
    }

    /// A Ruled surface's piece (`SWEPT_BODY` / `SWEPT_FACE` / `SWEPT_EDGE` of `<feature>.….patch`), not what it was ruled
    /// from: its part; the face ruled from a sketch edge; the edge ruled from the edge's start or end (c2-surf-intro-mutualtrim's
    /// Ruled surface 3 and Mutual trim 1 on Ruled surface 1's, from Profile for Tail Fin's line).
    fn ruled_piece_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        let strings = packed_strings_of(text);
        let name = ["SWEPT_BODY", "SWEPT_FACE", "SWEPT_EDGE"].into_iter().find(|n| strings.iter().any(|s| s == n))?;
        let feature = strings.iter().find_map(|s| s.strip_suffix(".patch"))?.split('.').next()?.to_string();
        let ours = self.feature_ids.get(&feature).cloned()?;
        if name == "SWEPT_BODY" {
            return Some(self.swept_body(&feature, None, &[], false));
        }
        let sk = strings.iter().find_map(|s| s.strip_suffix(".wireOp"))?.to_string();
        let entity = strings.windows(2).find(|w| w[0] == "sketchEntityId").map(|w| w[1].clone())?;
        let (curve, end) = match entity.rsplit_once('.') {
            Some((c, "start")) => (c.to_string(), Some(false)),
            Some((c, "end")) => (c.to_string(), Some(true)),
            _ => (entity.clone(), None),
        };
        let poly = self.curve_of(&sk, &curve)?;
        let [o, x, y] = *self.frames.get(&sk)?;
        let world = |p: &[f64; 2]| -> [f64; 3] { [o[0] + p[0] * x[0] + p[1] * y[0], o[1] + p[0] * x[1] + p[1] * y[1], o[2] + p[0] * x[2] + p[1] * y[2]] };
        let line: Vec<[f64; 3]> = poly.iter().map(world).collect();
        let dist = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
        // Off the sampled curve (m).
        let off = |p: [f64; 3]| {
            line.windows(2)
                .map(|w| {
                    let d: Vec<f64> = (0..3).map(|i| w[1][i] - w[0][i]).collect();
                    let len2: f64 = d.iter().map(|v| v * v).sum();
                    let t = if len2 > 0.0 { ((0..3).map(|i| (p[i] - w[0][i]) * d[i]).sum::<f64>() / len2).clamp(0.0, 1.0) } else { 0.0 };
                    dist(p, [w[0][0] + t * d[0], w[0][1] + t * d[1], w[0][2] + t * d[2]])
                })
                .fold(f64::MAX, f64::min)
        };
        let found = match self.call("query_entities", json!({ "kind": "edges", "created_by": ours, "limit": 10000 })) {
            Ok(f) => f,
            Err(e) => return Some(Err(e)),
        };
        let k = per_unit(&found["units"]);
        let at = |e: &Value, key: &str| f3(&e[key]).map(|p| p.map(|c| c * k));
        let edges: Vec<Value> = found["edges"].as_array().cloned().unwrap_or_default();
        // The surface's edge along the curve (sampled arcs: within 0.01 mm).
        let along: Vec<&Value> = edges.iter().filter(|e| at(e, "midpoint").is_some_and(|m| off(m) < 1e-5)).collect();
        let id = |e: &Value| e["id"].as_str().map(str::to_string);
        Some(match (name, end) {
            ("SWEPT_EDGE", Some(end)) => {
                let corner = if end { line[line.len() - 1] } else { line[0] };
                edges
                    .iter()
                    .filter(|e| !along.iter().any(|a| a["id"] == e["id"]))
                    .find(|e| ["start", "end"].iter().any(|key| at(e, key).is_some_and(|p| dist(p, corner) < 1e-7)))
                    .and_then(id)
                    .ok_or_else(|| format!("SWEPT_EDGE of {feature}: no edge of ours from {:?} mm", mm(corner)))
            }
            ("SWEPT_FACE", _) => {
                let Some(edge) = along.first().and_then(|e| id(e)) else { return Some(Err(format!("SWEPT_FACE of {feature}: no edge of ours along {sk}'s {curve}"))) };
                let faces = self.call("query_entities", json!({ "kind": "faces", "of": [edge], "limit": 10 }));
                let made = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 10000 }));
                match (faces, made) {
                    (Ok(f), Ok(m)) => {
                        let made: Vec<&Value> = m["faces"].as_array().into_iter().flatten().map(|f| &f["id"]).collect();
                        f["faces"].as_array().into_iter().flatten().find(|f| made.contains(&&f["id"])).and_then(id).ok_or_else(|| format!("SWEPT_FACE of {feature}: no face of ours on {edge}"))
                    }
                    (Err(e), _) | (_, Err(e)) => Err(e),
                }
            }
            _ => return None,
        })
    }

    /// A sketch curve or point named by its Onshape id (packed
    /// `SKETCH_ENTITY` query of a sketch's own wire, not of a feature made
    /// from it); each of a `UNION` of one sketch's entities (c2-opt-sweep-lock-direction's Sweep 1 path, two lines).
    fn sketch_entities_from_query(&self, text: &str) -> Option<Vec<String>> {
        let packed = text.split("qCompressed(1.0,\"").nth(1)?.split('"').next()?;
        let tree = noshape_model::custom::host::packed::unpack(packed).ok()?;
        let mut strings = Vec::new();
        packed_strings(&tree, &mut strings);
        // An imprint edge derived from the sketch's own entity is that entity
        // here (not an imprinted face: a region).
        let imprint = strings.iter().any(|s| s == "IMPRINT");
        if !strings.iter().any(|s| s == "SKETCH_ENTITY") || (imprint && strings.iter().any(|s| s == "FACE" || s == "TOPOLOGY")) {
            return None;
        }
        // Nor what a feature made from the entity (a Ruled surface's `SWEPT_EDGE` of `<feature>.….patch`, no `op` in its
        // name: c2-surf-intro-mutualtrim's Ruled surface 3 went to the profile's point and line).
        if strings.iter().any(|s| matches!(s.as_str(), "SWEPT_EDGE" | "SWEPT_FACE" | "SWEPT_BODY" | "CAP_FACE" | "CAP_EDGE" | "CAP_VERTEX")) {
            return None;
        }
        let mut ops = strings.iter().filter(|s| s.contains(".op") || s.ends_with("Op"));
        let first = ops.next()?;
        let sk = first.strip_suffix(".wireOp")?.to_string();
        if ops.any(|o| o != first) || (imprint && strings.iter().any(|s| s.ends_with(".imprint") && *s != format!("{sk}.imprint"))) {
            return None;
        }
        let of = |e: &String| self.sketch_entities.get(&(sk.clone(), e.clone())).cloned();
        let mut named: Vec<String> = strings.windows(2).filter(|w| w[0] == "sketchEntityId").filter_map(|w| of(&w[1])).collect();
        named.dedup();
        if named.is_empty() {
            named.extend(strings.iter().find_map(of));
        }
        (!named.is_empty()).then_some(named)
    }

    /// A face, edge or part an Extrude made, by Onshape's name for it
    /// (packed `CAP_FACE` / `SWEPT_FACE` / `CAP_EDGE` / `SWEPT_EDGE` /
    /// `CAP_VERTEX` of `….opExtrude` from sketch curves, `SWEPT_BODY`): ours of the same
    /// Extrude through the same sketch geometry. Used when live's geometry
    /// for the id is missing.
    fn extrude_name_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        if let Some(r) = self.written_extrude_name(text) {
            return Some(r);
        }
        let packed = text.split("qCompressed(1.0,\"").nth(1)?.split('"').next()?;
        let tree = noshape_model::custom::host::packed::unpack(packed).ok()?;
        self.extrude_name_from_tree(&tree)
    }

    fn extrude_name_from_tree(&mut self, tree: &noshape_model::custom::host::packed::Packed) -> Option<Result<String, String>> {
        use noshape_model::custom::host::packed::Packed;
        // An edge a Boolean made where two named faces meet (`INTERSECT`
        // of their names, exercise-evana's Fillet 1): their common edge.
        let top = match tree {
            Packed::Tagged(_, t) => t.as_ref(),
            t => t,
        };
        if let Packed::Map(tm) = top {
            let get = |key: &str| tm.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == key)).map(|(_, v)| v);
            if matches!(get("queryType"), Some(Packed::Str(t)) if t == "INTERSECT")
                && let Some(Packed::Array(sides)) = get("derivedFrom")
                && sides.len() == 2
            {
                // The bodies two of one feature's own extrudes swept (a Projected curve's two sketches' extrusions,
                // `<feature>.extrude1` / `.extrude2`): that feature's curve (c2-surf-intro-offset's source's Loft 1).
                let swept: Vec<String> = sides
                    .iter()
                    .filter_map(|side| {
                        let mut st = Vec::new();
                        packed_strings(side, &mut st);
                        st.iter().any(|s| s == "SWEPT_BODY").then(|| st.iter().find_map(|s| s.strip_suffix(".opExtrude")?.split_once('.').map(|(f, _)| f.to_string())))?
                    })
                    .collect();
                if let [a, b] = swept.as_slice()
                    && a == b
                {
                    return Some(self.swept_body(a, None, &[], false));
                }
                let mut faces = Vec::new();
                for side in sides {
                    match self.named_faces(side)? {
                        Ok(f) => faces.push(f),
                        Err(e) => return Some(Err(format!("INTERSECT: {e}"))),
                    }
                }
                // (A loft's side may be several pieces: the one meeting the other face, c2-hunting-knife's Fillet 8.)
                for a in &faces[0] {
                    for b in &faces[1] {
                        if let Ok(r) = self.call("query_entities", json!({ "kind": "edges", "of": [a, b], "limit": 1 }))
                            && let Some(e) = r["edges"][0]["id"].as_str()
                        {
                            return Some(Ok(e.to_string()));
                        }
                    }
                }
                return Some(self.common_edge(&faces[0][0], &faces[1][0]));
            }
            // More than two faces named for an edge: some name one face again, merged from several (asm-infento-subs 1dc32b's
            // Fillet 2: a plate's cap and the two pads merged into it, then the boss's side; its foot arc). The one edge two of them share.
            if matches!(get("queryType"), Some(Packed::Str(t)) if t == "INTERSECT")
                && let Some(Packed::Array(sides)) = get("derivedFrom")
                && sides.len() > 2
                && get("entityType").is_some_and(|t| {
                    let mut names = Vec::new();
                    packed_strings(t, &mut names);
                    names.iter().any(|n| n == "EDGE")
                })
            {
                let named: Vec<Vec<String>> = sides.iter().filter_map(|side| self.named_faces(side)?.ok()).collect();
                let mut edges = std::collections::BTreeSet::new();
                for (i, one) in named.iter().enumerate() {
                    for (a, b) in one.iter().flat_map(|a| named[i + 1..].iter().flatten().map(move |b| (a, b))).filter(|(a, b)| a != b) {
                        let r = self.call("query_entities", json!({ "kind": "edges", "of": [a, b], "limit": 100 }));
                        edges.extend(r.iter().flat_map(|r| r["edges"].as_array()).flatten().filter_map(|e| e["id"].as_str().map(str::to_string)));
                    }
                }
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                    eprintln!("TRACE INTERSECT edge of {} sides: faces {named:?}, edges {edges:?}", sides.len());
                }
                if edges.len() == 1 {
                    return edges.pop_first().map(Ok);
                }
            }
            // A vertex where three named faces meet (c2-hunting-knife's Fillet 7: a variable fillet's vertex, Extrude
            // 5's end cap, its swept face off an arc and Extrude 7's side).
            if matches!(get("queryType"), Some(Packed::Str(t)) if t == "INTERSECT")
                && let Some(Packed::Array(sides)) = get("derivedFrom")
                && sides.len() == 3
            {
                let mut faces = Vec::new();
                for side in sides {
                    if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                        let mut s = Vec::new();
                        packed_strings(side, &mut s);
                        eprintln!("TRACE INTERSECT side {s:?}");
                    }
                    match self.named_faces(side)? {
                        Ok(f) => faces.push(f),
                        Err(e) => return Some(Err(format!("INTERSECT: {e}"))),
                    }
                }
                return Some(self.common_vertex(&faces));
            }
            // A pattern instance's copy of a named entity (`COPY` of `….opPattern`, `instanceName` "k":
            // asm-infento-subs' Fillet 2 on Circular pattern 2's copy of a cap edge): ours of the same pattern.
            if matches!(get("queryType"), Some(Packed::Str(t)) if t == "COPY")
                && let Some(Packed::Str(instance)) = get("instanceName")
                && let Some(seed) = get("derivedFrom")
            {
                let mut op = Vec::new();
                if let Some(v) = get("operationId") {
                    packed_strings(v, &mut op);
                }
                let pattern = op.iter().find_map(|o| o.strip_suffix(".opPattern"))?.to_string();
                let index: i64 = instance.parse().ok()?;
                // A copy of an extrude's cap, by its name: the cap itself may be gone by now (asm-infento-subs' studio
                // 1dc32b: Extrude 39 grows over Extrude 38's end cap, Extrude 40 names Transform 12's copy of it).
                if let Some(m) = find(seed, &["CAP_FACE"]) {
                    let get = |key: &str| m.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == key)).map(|(_, v)| v);
                    let is_start = matches!(get("isStart"), Some(Packed::Bool(true)));
                    let mut strings = Vec::new();
                    packed_strings(&Packed::Map(m.clone()), &mut strings);
                    if let Some(ours) = strings.iter().find_map(|s| s.strip_suffix(".opExtrude")).and_then(|o| self.feature_ids.get(o)).cloned()
                        && let Some(face) = self.cap_copy(&pattern, index, &ours, is_start)
                    {
                        return Some(Ok(face));
                    }
                }
                let seed = match self.extrude_name_from_tree(seed) {
                    Some(Ok(s)) => s,
                    Some(Err(e)) => return Some(Err(format!("COPY: {e}"))),
                    None => {
                        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                            eprintln!("TRACE COPY {pattern} instance {index}: its seed not named");
                        }
                        return None;
                    }
                };
                let copy = self.pattern_copy(&pattern, index, &seed).or_else(|e| self.mirror_copy(&pattern, &seed).map_err(|_| e));
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() && copy.is_err() {
                    eprintln!("TRACE COPY {pattern} instance {index} of {seed}: {copy:?}");
                }
                return Some(copy);
            }
        }
        fn find<'p>(p: &'p Packed, names: &[&str]) -> Option<&'p Vec<(Packed, Packed)>> {
            match p {
                Packed::Map(m) if m.iter().any(|(k, v)| matches!(k, Packed::Str(k) if k == "queryType") && matches!(v, Packed::Str(v) if names.contains(&v.as_str()))) => Some(m),
                Packed::Map(m) => m.iter().find_map(|(_, v)| find(v, names)),
                Packed::Array(a) => a.iter().find_map(|v| find(v, names)),
                Packed::Tagged(_, v) => find(v, names),
                _ => None,
            }
        }
        let names = ["CAP_FACE", "SWEPT_FACE", "CAP_EDGE", "SWEPT_EDGE", "CAP_VERTEX", "SWEPT_BODY"];
        // Nested in another operation's name: only a Boolean keeps the entity
        // itself (a pattern's or mirror's COPY is another entity).
        if let Packed::Tagged(_, top) = tree
            && let Packed::Map(tm) = top.as_ref()
            && !tm.iter().any(|(k, v)| matches!(k, Packed::Str(k) if k == "queryType") && matches!(v, Packed::Str(v) if names.contains(&v.as_str())))
        {
            let mut op = Vec::new();
            if let Some((_, v)) = tm.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == "operationId")) {
                packed_strings(v, &mut op);
            }
            // (A sketch's imprint keeps it too, split: cf-transform-pattern's connector on a cap edge a sketch imprints.)
            // (So do sheet metal's copies of its walls' edges: a model's `….extract.opExtractSurface`, a flange's
            // `….copyWalls` SUBSTITUTION; asm-config-assembly studio 08590a's Hole 1 centred on the plate's edge over
            // Sketch 1's arc.)
            if !op.iter().any(|o| o.ends_with(".opBoolean") || o.ends_with(".imprint") || o.ends_with(".extract.opExtractSurface") || o.ends_with(".copyWalls")) {
                return None;
            }
        }
        let m = find(tree, &names)?;
        let get = |key: &str| m.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == key)).map(|(_, v)| v);
        let Some(Packed::Str(name)) = get("queryType") else { return None };
        let is_start = matches!(get("isStart"), Some(Packed::Bool(true)));
        let mut strings = Vec::new();
        packed_strings(&Packed::Map(m.clone()), &mut strings);
        if name == "SWEPT_BODY" {
            // Whatever made it (opExtrude, opRevolve, opThicken…): the feature's part.
            let op = strings.iter().find_map(|s| s.rsplit_once(".op").map(|(f, _)| f.to_string()))?;
            let sk = strings.iter().find_map(|s| s.strip_suffix(".wireOp")).map(str::to_string);
            let ids: Vec<String> = strings.windows(2).filter(|w| w[0] == "sketchEntityId").map(|w| w[1].clone()).collect();
            let extrude = strings.iter().any(|s| s.ends_with(".opExtrude"));
            return Some(self.swept_body(&op, sk.as_deref(), &ids, extrude));
        }
        // A loft's end edge (`CAP_EDGE` of `….opLoft`): ours on its first or last profile (c2-surf-intro-offset's
        // source's Loft 2 starts on Mirror 1's copy of Loft 1's end edge).
        if name == "CAP_EDGE"
            && let Some(loft) = strings.iter().find_map(|s| s.strip_suffix(".opLoft"))
        {
            let loft = loft.to_string();
            return Some(self.loft_cap_edge(&loft, is_start));
        }
        // A loft's side edge (`SWEPT_EDGE` of `….opLoft`) through its profiles' vertices of an `ORDER` (0 their start,
        // 1 their end: c2-surf-intro-offset's source's Loft 3 between Loft 1's side edge and Mirror 1's copy of it).
        if name == "SWEPT_EDGE"
            && let Some(loft) = strings.iter().find_map(|s| s.strip_suffix(".opLoft"))
        {
            let loft = loft.to_string();
            let order = find(&Packed::Map(m.clone()), &["ORDER"]).and_then(|o| o.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == "order")).map(|(_, v)| v.clone()));
            let end = matches!(order, Some(Packed::Num(n)) if n >= 0.5);
            return Some(self.loft_side_edge(&loft, end));
        }
        // The cap's own feature's (a disambiguation names other features' extrudes first: asm-config-assembly studio
        // 08590a's Hole 2 on Sheet metal model 2's wall, told apart by Sheet metal model 1's edges).
        let mut own = Vec::new();
        if let Some(v) = get("operationId") {
            packed_strings(v, &mut own);
        }
        // A sheet metal wall's face (`CAP_FACE` of `….wallThicken`, of the sheet a model's extrude swept from a sketch
        // line): c2-sheet-metal-forms' Forms placed on a wall's face by a mate connector.
        if name == "CAP_FACE"
            && own.iter().any(|o| o.contains("wallThicken"))
            && let Some(model) = strings.iter().find_map(|s| s.strip_suffix(".opExtrude")).and_then(|o| o.split('.').next()).map(str::to_string)
            && let Some(sk) = strings.iter().find_map(|s| s.strip_suffix(".wireOp")).map(str::to_string)
        {
            let line = strings.windows(2).filter(|w| w[0] == "sketchEntityId").find_map(|w| self.curve_of(&sk, &w[1]));
            return Some(match line {
                Some(line) => self.wall_face(&model, &sk, &line, is_start),
                None => Err(format!("CAP_FACE of {model}'s wall: its sketch {sk}'s curve was not translated")),
            });
        }
        let own = own.first().and_then(|o| o.split('.').next()).map(|f| format!("{f}."));
        let swept = |s: &String| s.strip_suffix(".opExtrude").map(|o| (o.to_string(), false)).or_else(|| s.strip_suffix(".opRevolve").map(|o| (o.to_string(), true)));
        let (op, revolve) = own.as_ref().and_then(|f| strings.iter().filter(|s| s.starts_with(f.as_str())).find_map(swept)).or_else(|| strings.iter().find_map(swept))?;
        let sk = strings.iter().find_map(|s| s.strip_suffix(".wireOp"))?.to_string();
        let mut curves: Vec<Vec<[f64; 2]>> = Vec::new();
        for c in strings.iter().filter_map(|e| self.curve_of(&sk, e)) {
            // (A query names a curve again in its derivedFrom.)
            if !curves.contains(&c) {
                curves.push(c);
            }
        }
        // Which of the curves' crossings an edge swept from one is (ORDER).
        let crossing = packed_order(&Packed::Map(m.clone()));
        Some(if revolve { self.revolve_entity(name, &op, &sk, &curves) } else { self.extrude_entity(name, is_start, crossing, &op, &sk, &curves) })
    }

    /// The faces a packed name gives: a Loft's side face (`SWEPT_FACE` of `….opLoft`) every piece of it a later split
    /// left, else [`Self::extrude_name_from_tree`]'s one.
    fn named_faces(&mut self, tree: &noshape_model::custom::host::packed::Packed) -> Option<Result<Vec<String>, String>> {
        let mut strings = Vec::new();
        packed_strings(tree, &mut strings);
        if strings.iter().any(|s| s == "SWEPT_FACE")
            && let Some(loft) = strings.iter().find_map(|s| s.strip_suffix(".opLoft"))
            && !strings.iter().any(|s| s.ends_with(".opExtrude") || s.ends_with(".opRevolve"))
        {
            let Some(ours) = self.feature_ids.get(loft).cloned() else { return Some(Err(format!("SWEPT_FACE: loft {loft} was not built"))) };
            let r = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 100000 }));
            return Some(r.map(|f| f["faces"].as_array().into_iter().flatten().filter(|f| f["surface"] != "plane").filter_map(|f| f["id"].as_str().map(str::to_string)).collect::<Vec<_>>()).and_then(|f| if f.is_empty() { Err(format!("SWEPT_FACE: loft {loft} has no side face of ours")) } else { Ok(f) }));
        }
        if let Some(r) = self.hole_body_faces(&strings) {
            return Some(r);
        }
        if let Some(r) = self.frame_side_faces(&strings) {
            return Some(r);
        }
        if let Some(r) = self.hole_shaft_faces(&strings) {
            return Some(r);
        }
        self.extrude_name_from_tree(tree).map(|r| r.map(|f| vec![f]))
    }

    /// A Frame's side face (`SWEPT_FACE` of `<frame>.….sweep.opSweep`) from a line of its profile: ours of that Frame as
    /// far from the middle of its part as the line is from its profile's (c2-hgr-riser-weldment's Hole 3: a tube's
    /// outer wall, not its inner one). Opposite walls both answer; the query's other side picks one.
    fn frame_side_faces(&mut self, strings: &[String]) -> Option<Result<Vec<String>, String>> {
        if !strings.iter().any(|s| s == "SWEPT_FACE") {
            return None;
        }
        let frame = strings.iter().find_map(|s| s.strip_suffix(".sweep.opSweep"))?.split('.').next()?.to_string();
        let ours = self.feature_ids.get(&frame).cloned()?;
        // The profile's line: an entity of the Frame's own copy of its profile sketch (`<frame>.sketch.….<sketch>.wireOp`).
        let mut op: Option<&str> = None;
        let mut named = None;
        for w in strings.windows(2) {
            if let Some(o) = w[0].strip_suffix(".wireOp") {
                op = Some(o);
            }
            if w[0] == "sketchEntityId"
                && let Some(o) = op.filter(|o| o.starts_with(&format!("{frame}.sketch.")))
            {
                named = o.rsplit('.').next().map(|sk| (sk.to_string(), w[1].clone()));
                break;
            }
        }
        let (sketch, line) = named?;
        let entities_of = |features: &[Value]| features.iter().find(|f| f["featureId"] == sketch.as_str()).and_then(|f| f["entities"].as_array().cloned());
        let Some(entities) = entities_of(&self.features).or_else(|| self.derived_sources.values().find_map(|s| entities_of(s["doc"]["features"].as_array()?))) else {
            return Some(Err(format!("SWEPT_FACE: frame {frame}'s profile sketch {sketch} not fetched")));
        };
        // The profile's box (lines' ends, arcs' whole circles) and the line.
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let mut grow = |p: [f64; 2]| (0..2).for_each(|i| (lo[i], hi[i]) = (lo[i].min(p[i]), hi[i].max(p[i])));
        let mut target = None;
        for e in entities.iter().filter(|e| e["isConstruction"] != true) {
            let g = |k: &str| e["geometry"][k].as_f64();
            if let (Some(px), Some(py), Some(dx), Some(dy)) = (g("pntX"), g("pntY"), g("dirX"), g("dirY")) {
                let (a, b) = (e["startParam"].as_f64().unwrap_or(0.0), e["endParam"].as_f64().unwrap_or(0.0));
                grow([px + dx * a, py + dy * a]);
                grow([px + dx * b, py + dy * b]);
                if e["entityId"] == line.as_str() {
                    target = Some(([px, py], [dx, dy]));
                }
            } else if let (Some(cx), Some(cy), Some(r)) = (g("xCenter"), g("yCenter"), g("radius")) {
                grow([cx - r, cy - r]);
                grow([cx + r, cy + r]);
            }
        }
        let Some((p, d)) = target else { return Some(Err(format!("SWEPT_FACE: {line} is no line of frame {frame}'s profile"))) };
        let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let off = ((c[0] - p[0]) * d[1] - (c[1] - p[1]) * d[0]).abs() / d[0].hypot(d[1]);
        let faces = match self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "surface": "plane", "limit": 100000 })) {
            Ok(f) => f,
            Err(e) => return Some(Err(e)),
        };
        let k = per_unit(&faces["units"]);
        let parts = match self.call("query_parts", json!({})) {
            Ok(p) => p,
            Err(e) => return Some(Err(e)),
        };
        let middle = |part: &str| {
            let b = &parts["parts"].as_array()?.iter().find(|p| p["id"] == part)?["bounding_box"];
            let (lo, hi) = (f3(&b["min"])?, f3(&b["max"])?);
            Some([0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0))
        };
        let ids: Vec<String> = faces["faces"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| {
                let (Some(at), Some(n), Some(m)) = (f3(&f["centroid"]), f3(&f["normal"]), f["part"].as_str().and_then(middle)) else { return false };
                let dist = (0..3).map(|i| (at[i] - m[i]) * n[i]).sum::<f64>().abs() * k;
                (dist - off).abs() <= 1e-6
            })
            .filter_map(|f| f["id"].as_str().map(str::to_string))
            .collect();
        Some(if ids.is_empty() { Err(format!("SWEPT_FACE: frame {frame} has no side {:.6} mm from its middle", off * 1e3)) } else { Ok(ids) })
    }

    /// A Hole's bore (`HOLE_FACE` "shaft" of `….opHole`): ours of that Hole, its narrowest cylinders (one through each
    /// wall it crosses).
    fn hole_shaft_faces(&mut self, strings: &[String]) -> Option<Result<Vec<String>, String>> {
        if !strings.iter().any(|s| s == "HOLE_FACE") || strings.iter().position(|s| s == "faceName").and_then(|i| strings.get(i + 1)).is_none_or(|n| n != "shaft") {
            return None;
        }
        let op = strings.iter().find(|s| s.ends_with(".opHole")).and_then(|s| s.split(".op").next())?;
        let Some(ours) = self.feature_ids.get(op).cloned() else { return Some(Err(format!("HOLE_FACE: hole {op} was not built"))) };
        let faces = match self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "surface": "cylinder", "limit": 100000 })) {
            Ok(f) => f["faces"].as_array().cloned().unwrap_or_default(),
            Err(e) => return Some(Err(e)),
        };
        let radius = |f: &Value| f["radius"].as_f64().unwrap_or(f64::INFINITY);
        let r = faces.iter().map(radius).fold(f64::INFINITY, f64::min);
        let ids: Vec<String> = faces.iter().filter(|f| radius(f) <= r * (1.0 + 1e-9)).filter_map(|f| f["id"].as_str().map(str::to_string)).collect();
        Some(if ids.is_empty() { Err(format!("HOLE_FACE: hole {op} has no bore of ours")) } else { Ok(ids) })
    }

    /// The faces a line of a Hole's profile sketch swept (`SWEPT_FACE` of `<hole>.holeBodies.*.opRevolve`, std hole.fs'
    /// `core_line_2` the bore, `start_line_2` a counterbore's wall):
    /// ours of the Hole at every location (asm-infento-subs 74d3d6's Plane 1 on three vertices of a bore's wall).
    fn hole_body_faces(&mut self, strings: &[String]) -> Option<Result<Vec<String>, String>> {
        if !strings.iter().any(|s| s == "SWEPT_FACE") {
            return None;
        }
        let hole = strings.iter().find_map(|s| s.strip_suffix(".opRevolve")?.split_once(".holeBodies").map(|(h, _)| h.to_string()))?;
        let line = strings.iter().find(|s| s.contains("_line_") && !s.contains('.'))?.clone();
        let Some(ours) = self.feature_ids.get(&hole).cloned() else { return Some(Err(format!("SWEPT_FACE: hole {hole} was not built"))) };
        let faces = match self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 100000 })) {
            Ok(f) => f["faces"].as_array().cloned().unwrap_or_default(),
            Err(e) => return Some(Err(e)),
        };
        let radius = |f: &Value| f["radius"].as_f64().unwrap_or(f64::NAN);
        let cylinders: Vec<&Value> = faces.iter().filter(|f| f["surface"] == "cylinder").collect();
        let (lo, hi) = cylinders.iter().map(|f| radius(f)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), r| (a.min(r), b.max(r)));
        let of_radius = |r: f64| cylinders.iter().filter(|f| (radius(f) - r).abs() <= 1e-9 * r.abs().max(1.0)).copied().collect::<Vec<_>>();
        let picked: Vec<&Value> = match line.as_str() {
            "core_line_2" => of_radius(lo),
            "start_line_2" | "cbore_start_line_2" | "csink_start_line_2" if hi > lo => of_radius(hi),
            _ => return Some(Err(format!("SWEPT_FACE: hole {hole}'s {line} not translated"))),
        };
        let ids: Vec<String> = picked.iter().filter_map(|f| f["id"].as_str().map(str::to_string)).collect();
        Some(if ids.is_empty() { Err(format!("SWEPT_FACE: hole {hole} has no face of ours for its {line}")) } else { Ok(ids) })
    }

    /// An end of a curve a custom feature fit or a Helix made (`VERTEX` created by `<feature>.….opFitSpline` or
    /// `.opHelix`, ORDER 0 its start, 1 its end: cf-extrude-vertex's Symmetric on the end of Extruded vertex along line,
    /// c2-fan-blade-sweep's Plane 4 at its helix's start): our vertex there.
    fn fit_spline_vertex_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        let curve_op = |s: &str| s.strip_suffix(".opFitSpline").or_else(|| s.strip_suffix(".opHelix")).map(str::to_string);
        // Written (`dummyQuery(id+"F….opFitSpline",EntityType.VERTEX,0.0)`: cf-3d-spline's Plane 1) or packed.
        let written = text.split("dummyQuery(id+\"").nth(1).and_then(|r| {
            let (op, rest) = r.split_once("\",EntityType.VERTEX,")?;
            let n: f64 = rest.split(')').next()?.trim().parse().ok()?;
            Some((curve_op(op)?.split('.').next()?.to_string(), n as usize))
        });
        let (feature, order) = match written {
            Some(w) => w,
            None => {
                let strings = packed_strings_of(text);
                if !strings.iter().any(|s| s == "VERTEX") {
                    return None;
                }
                let feature = strings.iter().find_map(|s| curve_op(s))?.split('.').next()?.to_string();
                let packed = text.split("qCompressed(1.0,\"").nth(1).and_then(|t| t.split('"').next())?;
                (feature, packed_order(&noshape_model::custom::host::packed::unpack(packed).ok()?)?)
            }
        };
        let Some(ours) = self.feature_ids.get(&feature).cloned() else { return Some(Err(format!("curve vertex: feature {feature} was not built"))) };
        let found = (|| -> Result<String, String> {
            let edges = self.call("query_entities", json!({ "kind": "edges", "created_by": ours, "limit": 2 }))?;
            let [edge] = edges["edges"].as_array().map(Vec::as_slice).unwrap_or_default() else { return Err(format!("curve vertex: {feature} made no single curve of ours")) };
            let at = f3(&edge[if order == 0 { "start" } else { "end" }]).ok_or("curve vertex: the curve has no ends")?;
            let vertices = self.call("query_entities", json!({ "kind": "vertices", "limit": 5000 }))?;
            vertices["vertices"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| Some((v["id"].as_str()?, f3(&v["position"])?)))
                .find(|(_, p)| (0..3).all(|i| (p[i] - at[i]).abs() < 1e-6))
                .map(|(id, _)| id.to_string())
                .ok_or_else(|| format!("curve vertex: no vertex of ours at the end {order} of {feature}'s curve"))
        })();
        Some(found)
    }

    /// A Hole's face by Onshape's name (`HOLE_FACE` of `….opHole`): its
    /// `tip`, the face of ours the Hole made farthest down its bore.
    fn hole_face_from_query(&mut self, text: &str) -> Option<Result<String, String>> {
        let strings = packed_strings_of(text);
        if !strings.iter().any(|s| s == "HOLE_FACE") {
            return None;
        }
        let op = strings.iter().find(|s| s.ends_with(".opHole")).and_then(|s| s.split(".op").next())?;
        let name = strings.iter().position(|s| s == "faceName").and_then(|i| strings.get(i + 1))?.clone();
        let Some(ours) = self.feature_ids.get(op).cloned() else { return Some(Err(format!("HOLE_FACE: hole {op} was not built"))) };
        if name != "tip" {
            return Some(Err(format!("HOLE_FACE {name} not translated")));
        }
        let faces = match self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 200 })) {
            Ok(f) => f["faces"].as_array().cloned().unwrap_or_default(),
            Err(e) => return Some(Err(e)),
        };
        // The bore: the narrowest cylinder; the tip: the other face farthest along its axis.
        let bore = faces.iter().filter(|f| f["surface"] == "cylinder").min_by(|a, b| a["radius"].as_f64().unwrap_or(f64::MAX).total_cmp(&b["radius"].as_f64().unwrap_or(f64::MAX)))?;
        let (c, d) = (f3(&bore["centroid"])?, f3(&bore["axis"]["direction"])?);
        let along = |f: &Value| f3(&f["centroid"]).map_or(0.0, |p| (0..3).map(|i| (p[i] - c[i]) * d[i]).sum::<f64>().abs());
        let tip = faces.iter().filter(|f| f["surface"] != "cylinder").max_by(|a, b| along(a).total_cmp(&along(b)))?;
        tip["id"].as_str().map(|id| Ok(id.to_string()))
    }

    /// A Mirror feature's copy of edge `seed` where no name says so (a sheet's edge, named for its loft's profile:
    /// c2-surf-intro-offset's source's Mirror 1 of Loft 1's end edge): ours at the seed's midpoint mirrored in the plane.
    fn mirror_copy(&mut self, mirror: &str, seed: &str) -> Result<String, String> {
        let f = self.features.iter().find(|f| f["featureId"] == mirror && f["featureType"] == "mirror").cloned().ok_or("COPY: not a Mirror")?;
        let plane = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "mirrorPlane").and_then(|p| p["queries"].as_array()?.first().cloned()).ok_or("COPY: the Mirror has no plane")?;
        let (origin, normal) = match self.resolve(&plane)?.first().map(String::as_str) {
            Some("plane:top") => ([0.0; 3], [0.0, 0.0, 1.0]),
            Some("plane:front") => ([0.0; 3], [0.0, 1.0, 0.0]),
            Some("plane:right") => ([0.0; 3], [1.0, 0.0, 0.0]),
            Some(face) => {
                let r = self.call("query_entities", json!({ "kind": "faces", "limit": 100000 }))?;
                let f = r["faces"].as_array().into_iter().flatten().find(|x| x["id"] == face).cloned().ok_or("COPY: the Mirror's plane is no face of ours")?;
                let k = per_unit(&r["units"]);
                let (Some(c), Some(n)) = (f3(&f["centroid"]), f3(&f["normal"])) else { return Err("COPY: the Mirror's plane isn't planar".into()) };
                ([c[0] * k, c[1] * k, c[2] * k], n)
            }
            None => return Err("COPY: the Mirror's plane".into()),
        };
        // The seed's midpoint (m): listed with its faces' edges.
        let faces = self.call("query_entities", json!({ "kind": "faces", "of": [seed], "limit": 10 }))?;
        let ids: Vec<String> = faces["faces"].as_array().into_iter().flatten().filter_map(|f| f["id"].as_str().map(str::to_string)).collect();
        let edges = self.call("query_entities", json!({ "kind": "edges", "of": ids, "limit": 100000 }))?;
        let k = per_unit(&edges["units"]);
        let at = |e: &Value| f3(&e["midpoint"]).map(|m| [m[0] * k, m[1] * k, m[2] * k]);
        let m = edges["edges"].as_array().into_iter().flatten().find(|e| e["id"] == seed).and_then(at).ok_or("COPY: the seed edge's midpoint")?;
        let d: f64 = (0..3).map(|i| (m[i] - origin[i]) * normal[i]).sum();
        let want = [m[0] - 2.0 * d * normal[0], m[1] - 2.0 * d * normal[1], m[2] - 2.0 * d * normal[2]];
        let all = self.call("query_entities", json!({ "kind": "edges", "limit": 100000 }))?;
        all["edges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["id"] != seed)
            .find(|e| at(e).is_some_and(|p| (0..3).all(|i| (p[i] - want[i]).abs() < 1e-8)))
            .and_then(|e| e["id"].as_str().map(str::to_string))
            .ok_or_else(|| format!("COPY: no edge of ours at the mirror image of {seed}"))
    }

    /// A loft's first or last profile's edges (query_entities edges) and the loft's own (its faces' edges: its boundary
    /// edges are named for the profiles they run along).
    fn loft_edges(&mut self, loft: &str, first: bool) -> Result<(Vec<Value>, Vec<Value>, f64), String> {
        let ours = self.feature_ids.get(loft).cloned().ok_or_else(|| format!("loft {loft} was not built"))?;
        let f = self.features.iter().find(|f| f["featureId"] == loft).cloned().ok_or("no such loft")?;
        let param = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id).cloned().unwrap_or(Value::Null);
        let items: Vec<Value> = ["sheetProfilesArray", "wireProfilesArray"].iter().flat_map(|k| param(k)["items"].as_array().cloned().unwrap_or_default()).collect();
        let item = if first { items.first() } else { items.last() }.ok_or("the loft has no profiles")?;
        let mut profile = Vec::new();
        for p in item["parameters"].as_array().into_iter().flatten() {
            for q in p["queries"].as_array().into_iter().flatten() {
                profile.extend(self.resolve(q)?);
            }
        }
        let mut targets = Vec::new();
        for id in &profile {
            let r = if id.starts_with("body:") { self.call("query_entities", json!({ "kind": "edges", "part": id, "limit": 1000 }))? } else { self.call("query_entities", json!({ "kind": "edges", "of": [id], "limit": 1000 })).unwrap_or(Value::Null) };
            targets.extend(r["edges"].as_array().cloned().unwrap_or_default());
        }
        let faces = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 1000 }))?;
        let ids: Vec<String> = faces["faces"].as_array().into_iter().flatten().filter_map(|f| f["id"].as_str().map(str::to_string)).collect();
        if ids.is_empty() {
            return Err(format!("loft {loft} has no face of ours"));
        }
        let edges = self.call("query_entities", json!({ "kind": "edges", "of": ids, "limit": 100000 }))?;
        let unit = per_unit(&edges["units"]);
        Ok((targets, edges["edges"].as_array().cloned().unwrap_or_default(), unit))
    }

    /// A loft's `CAP_EDGE`: our loft's edge whose midpoint lies on its first (`is_start`) or last profile's.
    fn loft_cap_edge(&mut self, loft: &str, is_start: bool) -> Result<String, String> {
        let (profile, edges, unit) = self.loft_edges(loft, is_start).map_err(|e| format!("CAP_EDGE: {e}"))?;
        let targets: Vec<[f64; 3]> = profile.iter().filter_map(|e| f3(&e["midpoint"])).collect();
        let off = |e: &Value| f3(&e["midpoint"]).map_or(f64::MAX, |m| targets.iter().map(|t| (0..3).map(|i| (t[i] - m[i]).powi(2)).sum::<f64>().sqrt()).fold(f64::MAX, f64::min));
        match edges.iter().min_by(|a, b| off(a).total_cmp(&off(b))) {
            // (The loft's edge approximates the profile's: within 0.01 mm.)
            Some(e) if off(e) * unit < 1e-5 => e["id"].as_str().map(str::to_string).ok_or_else(|| "CAP_EDGE: an edge without id".into()),
            other => Err(format!("CAP_EDGE: no edge of ours on loft {loft}'s {} profile (nearest {:.4} mm off)", if is_start { "first" } else { "last" }, other.map_or(f64::NAN, |e| off(e) * unit * 1e3))),
        }
    }

    /// A loft's side edge (`SWEPT_EDGE`): ours from its first profile's start (`end`: end) to its last profile's.
    fn loft_side_edge(&mut self, loft: &str, end: bool) -> Result<String, String> {
        let (first, edges, unit) = self.loft_edges(loft, true).map_err(|e| format!("SWEPT_EDGE: {e}"))?;
        let (last, _, _) = self.loft_edges(loft, false).map_err(|e| format!("SWEPT_EDGE: {e}"))?;
        let point = |p: &[Value]| if end { p.last().and_then(|e| f3(&e["end"])) } else { p.first().and_then(|e| f3(&e["start"])) };
        let (Some(a), Some(b)) = (point(&first), point(&last)) else { return Err("SWEPT_EDGE: the profiles' ends".into()) };
        let same = |p: [f64; 3], q: [f64; 3]| (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt() * unit < 1e-5;
        edges
            .iter()
            .find(|e| {
                let (Some(s), Some(t)) = (f3(&e["start"]), f3(&e["end"])) else { return false };
                (same(s, a) && same(t, b)) || (same(s, b) && same(t, a))
            })
            .and_then(|e| e["id"].as_str().map(str::to_string))
            .ok_or_else(|| format!("SWEPT_EDGE: no edge of ours along loft {loft} from its profiles' {}", if end { "ends" } else { "starts" }))
    }

    /// The part a feature's operation `op` swept (live's `SWEPT_BODY`): the feature's part; of an Extrude's several, the
    /// one swept from the sketch curves `ids` of `sk` (its ORIGINAL_DEPENDENCY: asm-infento-subs' Boolean 6 unites two
    /// parts of one Extrude, both "its part" before).
    fn swept_body(&mut self, op: &str, sk: Option<&str>, ids: &[String], extrude: bool) -> Result<String, String> {
        // (A custom feature's own operation, Spur gear's `blank`: the feature's part.)
        let built = self.feature_ids.get(op).or_else(|| op.split_once('.').and_then(|(f, _)| self.feature_ids.get(f)));
        let Some(ours) = built.cloned() else { return Err(format!("SWEPT_BODY: feature {op} was not built")) };
        if let Some(sk) = sk.filter(|_| extrude) {
            for id in ids {
                let Some(c) = self.curve_of(sk, id) else { continue };
                if let Ok(face) = self.extrude_entity("SWEPT_FACE", false, None, op, sk, &[c])
                    && let Some(part) = self.part_of_entity(&face)
                {
                    return Ok(part);
                }
            }
        }
        // (A wire body, a Projected curve's, has edges only: c2-surf-intro-offset's source's Loft 1 profiles.)
        for kind in ["faces", "edges"] {
            let r = self.call("query_entities", json!({ "kind": kind, "created_by": ours, "limit": 1 }))?;
            if let Some(part) = r[kind][0]["part"].as_str() {
                return Ok(part.to_string());
            }
        }
        Err(format!("SWEPT_BODY of {op}: no part of ours"))
    }

    /// The written-out form (`makeQuery(id + "F….opExtrude", "CAP_FACE",
    /// EntityType.FACE, {… sketchEntityQuery(id + "<sketch>.wireOp", …,
    /// "<entity>") …, "isStart" : false})`; learning-center-devon).
    fn written_extrude_name(&mut self, text: &str) -> Option<Result<String, String>> {
        let rest = text.trim_start_matches("query=").trim_start().strip_prefix("makeQuery(id+\"")?;
        let (op, rest) = rest.split_once('"')?;
        let name = rest.split('"').nth(1)?;
        // (A swept body by its sketch's curves: asm-config-assembly studio 20e932's Revolve 1 cuts Extrude 1's hex nut,
        // not one of Sketch 1's edges.)
        if name == "SWEPT_BODY" {
            let feature = op.rsplit_once(".op").map(|(f, _)| f.to_string())?;
            let mut sk = None;
            let mut ids = Vec::new();
            for q in text.split("sketchEntityQuery(id+\"").skip(1) {
                let (s, after) = q.split_once(".wireOp\"")?;
                sk = Some(s.to_string());
                ids.push(after.split('"').nth(1)?.to_string());
            }
            return Some(self.swept_body(&feature, sk.as_deref(), &ids, op.ends_with(".opExtrude")));
        }
        if !["CAP_FACE", "SWEPT_FACE", "CAP_EDGE", "SWEPT_EDGE", "CAP_VERTEX"].contains(&name) {
            return None;
        }
        let (op, revolve) = match (op.strip_suffix(".opExtrude"), op.strip_suffix(".opRevolve")) {
            (Some(o), _) => (o, false),
            (_, Some(o)) => (o, true),
            _ => return None,
        };
        let mut sk = None;
        let mut curves = Vec::new();
        for q in text.split("sketchEntityQuery(id+\"").skip(1) {
            let (s, after) = q.split_once(".wireOp\"")?;
            let e = after.split('"').nth(1)?;
            sk = Some(s.to_string());
            curves.extend(self.curve_of(s, e));
        }
        let sk = sk?;
        let is_start = text.contains("\"isStart\":true");
        Some(if revolve { self.revolve_entity(name, op, &sk, &curves) } else { self.extrude_entity(name, is_start, None, op, &sk, &curves) })
    }

    /// The edge between faces `a` and `b`; else (a cut split one of them,
    /// the name picked the other piece) an edge of one whose other face lies
    /// in the other's plane.
    /// Ours of a pattern's instance `index` (live's `instanceName`) of our entity `seed`: of what the pattern made, the
    /// entity whose name, with that instance's copies taken back to what they copy, is the seed's (else shares the
    /// most faces with it).
    /// Our instance code of a pattern's instance `index` (live's `instanceName`).
    fn copy_code(&self, pattern: &str, index: i64) -> u32 {
        // (A Transform's or a Mirror's one copy is our instance 1, whatever live calls it: asm-infento-subs' studio
        // 1dc32b, Transform 12's copy under Boolean 7 / Extrude 39 / 40, Mirror 4's parts.)
        let single = self.features.iter().any(|f| f["featureId"] == pattern && (f["featureType"] == "transform" || f["featureType"] == "mirror"));
        if single && index == 1 {
            1
        } else if index >= 0 {
            (2 * index) as u32
        } else {
            (-2 * index - 1) as u32
        }
    }

    /// Ours of a pattern's instance `index` copy of extrude `extrude`'s (ours) start or end cap, by name.
    fn cap_copy(&mut self, pattern: &str, index: i64, extrude: &str, is_start: bool) -> Option<String> {
        use noshape_model::reference::{Reference, Role, TopoName};
        let ours = self.feature_ids.get(pattern).cloned()?;
        let code = self.copy_code(pattern, index);
        let found = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 100000 })).ok()?;
        let unsplit = |mut n: &TopoName| {
            while let TopoName::Split { parent, .. } = n {
                n = parent.as_ref();
            }
            n.clone()
        };
        let hits: Vec<String> = found["faces"]
            .as_array()?
            .iter()
            .filter_map(|f| f["id"].as_str())
            .filter(|id| {
                let Some(Reference::Face(n)) = crate::refs::parse_str(id) else { return false };
                let copy = unsplit(&n);
                let TopoName::Face { role: Role::Copy { instance, of }, .. } = &copy else { return false };
                *instance == code
                    && matches!(&unsplit(of), TopoName::Face { feature, role } if feature.to_string() == extrude && matches!((role, is_start), (Role::CapStart(_), true) | (Role::CapEnd(_), false)))
            })
            .map(str::to_string)
            .collect();
        match hits.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    fn pattern_copy(&mut self, pattern: &str, index: i64, seed: &str) -> Result<String, String> {
        use noshape_model::reference::{Reference, Role, TopoName};
        let ours = self.feature_ids.get(pattern).cloned().ok_or_else(|| format!("COPY: pattern {pattern} was not built"))?;
        // A part's copy: the part holding the copy of one of its faces (cf-fix-pcb's components).
        if seed.starts_with("body:") {
            let faces = self.call("query_entities", json!({ "kind": "faces", "part": seed, "limit": 100000 }))?;
            let ids: Vec<String> = faces["faces"].as_array().into_iter().flatten().filter_map(|f| f["id"].as_str().map(str::to_string)).collect();
            for f in ids {
                if let Ok(copy) = self.pattern_copy(pattern, index, &f)
                    && let Some(part) = self.part_of_entity(&copy)
                {
                    return Ok(part);
                }
            }
            return Err(format!("COPY: no part of pattern {pattern}'s instance {index} copies {seed}"));
        }
        let code = self.copy_code(pattern, index);
        fn back(n: &TopoName, code: u32) -> TopoName {
            let is = |n: &Arc<TopoName>| match &**n {
                TopoName::Face { role: Role::Copy { instance, of }, .. } if *instance == code => Some(of.clone()),
                TopoName::Split { .. } | TopoName::Edge { .. } | TopoName::Vertex { .. } => None,
                _ => Some(n.clone()),
            };
            (*Arc::new(n.clone()).remade(is, |f| f)).clone()
        }
        let name = |r: Reference| match r {
            Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => Some(n),
            _ => None,
        };
        let seed_name = crate::refs::parse_str(seed).and_then(name).ok_or_else(|| format!("COPY: {seed} is not a face, edge or vertex"))?;
        let faces = |n: &TopoName| -> Vec<TopoName> {
            match n {
                TopoName::Edge { faces, .. } => faces.iter().map(|f| (**f).clone()).collect(),
                TopoName::Vertex { faces, .. } => faces.iter().map(|f| (**f).clone()).collect(),
                other => vec![other.clone()],
            }
        };
        let kind = seed.split_once(':').map(|(k, _)| k).unwrap_or("");
        let plural = match kind {
            "face" => "faces",
            "edge" => "edges",
            "vertex" => "vertices",
            _ => return Err(format!("COPY: {seed} is not a face, edge or vertex")),
        };
        let found = self.call("query_entities", json!({ "kind": plural, "created_by": ours, "limit": 100000 }))?;
        let wanted = faces(&seed_name);
        let mut best: Vec<(usize, String)> = Vec::new();
        for id in found[plural].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str()) {
            let Some(n) = crate::refs::parse_str(id).and_then(name) else { continue };
            let n = back(&n, code);
            if n == seed_name {
                return Ok(id.to_string());
            }
            let shared = faces(&n).iter().filter(|f| wanted.contains(f)).count();
            if shared > 0 && best.first().is_none_or(|(b, _)| shared >= *b) {
                best.retain(|(b, _)| *b == shared);
                best.push((shared, id.to_string()));
            }
        }
        match best.as_slice() {
            [(_, id)] => Ok(id.clone()),
            [] => Err(format!("COPY: no {kind} of pattern {pattern}'s instance {index} copies {seed}")),
            more => Err(format!("COPY: {} {plural} of pattern {pattern}'s instance {index} could copy {seed}", more.len())),
        }
    }

    /// The vertex where three faces meet, each one of a set of candidates (a Hole's wall at any of its locations).
    fn common_vertex(&mut self, faces: &[Vec<String>]) -> Result<String, String> {
        let mut common: Option<Vec<String>> = None;
        for set in faces {
            let mut ids: Vec<String> = Vec::new();
            for f in set {
                let r = self.call("query_entities", json!({ "kind": "vertices", "of": [f], "limit": 10000 }))?;
                ids.extend(r["vertices"].as_array().into_iter().flatten().filter_map(|v| v["id"].as_str().map(str::to_string)));
            }
            ids.sort();
            ids.dedup();
            if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                eprintln!("TRACE INTERSECT faces {set:?}: {} vertices", ids.len());
            }
            common = Some(match common {
                None => ids,
                Some(c) => c.into_iter().filter(|v| ids.contains(v)).collect(),
            });
        }
        match common.unwrap_or_default().as_slice() {
            [one] => Ok(one.clone()),
            [] => Err("INTERSECT: its three faces have no common vertex of ours".into()),
            more => Err(format!("INTERSECT: its three faces share {} vertices of ours", more.len())),
        }
    }

    fn common_edge(&mut self, a: &str, b: &str) -> Result<String, String> {
        let r = self.call("query_entities", json!({ "kind": "edges", "of": [a, b], "limit": 1 }))?;
        if let Some(e) = r["edges"][0]["id"].as_str() {
            return Ok(e.to_string());
        }
        let all = self.call("query_entities", json!({ "kind": "faces", "limit": 100000 }))?;
        let face = |id: &str| all["faces"].as_array().into_iter().flatten().find(|f| f["id"] == id).cloned().unwrap_or(Value::Null);
        let tol = 1e-6 / per_unit(&all["units"]);
        let on = |f: &Value, g: &Value| -> bool {
            let (Some(n), Some(m), Some(p), Some(q)) = (f3(&f["normal"]), f3(&g["normal"]), f3(&f["centroid"]), f3(&g["centroid"])) else { return false };
            let along: f64 = (0..3).map(|i| (p[i] - q[i]) * m[i]).sum();
            (0..3).all(|i| (n[i] - m[i]).abs() < 1e-9) && along.abs() < tol
        };
        for (x, y) in [(a, b), (b, a)] {
            let target = face(x);
            let edges = self.call("query_entities", json!({ "kind": "edges", "of": [y] }))?;
            for e in edges["edges"].as_array().into_iter().flatten() {
                let Some(id) = e["id"].as_str() else { continue };
                let sides = self.call("query_entities", json!({ "kind": "faces", "of": [id] }))?;
                if sides["faces"].as_array().into_iter().flatten().any(|f| f["id"] != y && on(f, &target)) {
                    return Ok(id.to_string());
                }
            }
        }
        Err("INTERSECT: its two faces have no common edge of ours".into())
    }

    /// A Revolve's face or edge by Onshape's name: the face swept by a
    /// profile curve contains it, the edge swept by a profile vertex is the
    /// circle through it (ours of the same Revolve nearest that point).
    fn revolve_entity(&mut self, name: &str, op: &str, sk: &str, curves: &[Vec<[f64; 2]>]) -> Result<String, String> {
        let ours = self.feature_ids.get(op).cloned().ok_or_else(|| format!("{name}: revolve {op} was not built"))?;
        let our_sketch = self.feature_ids.get(sk).cloned().ok_or_else(|| format!("{name}: sketch {sk} was not built"))?;
        let first = curves.first().ok_or_else(|| format!("{name} of {op}: its sketch curves were not translated"))?;
        let [o, x, y] = match self.frames.get(sk) {
            Some(f) => *f,
            None => {
                let g = self.call("sketch_get", json!({ "sketch": our_sketch }))?;
                let f = |k: &str| f3(&g["frame"][k]).ok_or("sketch frame");
                let o = f("origin")?;
                [o.map(|c| c * per_unit(&g["units"])), f("x")?, f("y")?]
            }
        };
        let world = |p: [f64; 2]| [o[0] + p[0] * x[0] + p[1] * y[0], o[1] + p[0] * x[1] + p[1] * y[1], o[2] + p[0] * x[2] + p[1] * y[2]];
        let (kind, at, curve) = match name {
            "SWEPT_EDGE" => {
                let shared = curves.get(1).and_then(|b| [first[0], first[first.len() - 1]].into_iter().find(|p| [b[0], b[b.len() - 1]].iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7)));
                ("edges", world(shared.unwrap_or(first[0])), Some("circle"))
            }
            "SWEPT_FACE" => ("faces", world(if first.len() == 2 { [(first[0][0] + first[1][0]) / 2.0, (first[0][1] + first[1][1]) / 2.0] } else { first[first.len() / 2] }), None),
            _ => return Err(format!("{name} of a revolve not translated")),
        };
        let mut a = json!({ "kind": kind, "created_by": ours, "near": mm(at), "limit": 1 });
        if let Some(c) = curve {
            a["curve"] = json!(c);
        }
        let r = self.call("query_entities", a)?;
        r[kind][0]["id"].as_str().map(str::to_string).ok_or_else(|| format!("{name} of {op}: no entity of ours near {:?} mm", mm(at)))
    }

    /// Sketch `sk`'s curve `id` as drawn; a pattern instance id the sketch doesn't have
    /// (`<seed>.<group>.<i>.<k>`, stef-radijator's `TNHaprdwY81W.1.18.0` of an 18-instance circular pattern, named
    /// by Fillet 1 though the pattern lists instances 0-17) is instance i mod n of the pattern listing its siblings
    /// (the seed for i = n), as live resolves it (its Fillet rounds the edge at the seed's crossing).
    fn curve_of(&self, sk: &str, id: &str) -> Option<Vec<[f64; 2]>> {
        if let Some(c) = self.curves.get(&(sk.to_string(), id.to_string())) {
            return Some(c.clone());
        }
        let sketch = self.features.iter().find(|f| f["featureId"] == sk)?;
        self.curves.get(&(sk.to_string(), pattern_alias(sketch, id)?)).cloned()
    }

    /// An end cap's circle of extrude `op` (ours `ours`): of its planar faces, those farthest from the sketch live's
    /// extrude took its profile from, nearest when `start`; a circle of them, when all their circles share a centre.
    fn end_cap_circle(&mut self, op: &str, ours: &str, start: bool) -> Option<String> {
        let f = self.features.iter().find(|f| f["featureId"] == op)?;
        let texts: Vec<String> = f["parameters"].as_array()?.iter().flat_map(|p| p["queries"].as_array().into_iter().flatten()).filter_map(|q| q["queryString"].as_str().map(str::to_string)).collect();
        let sk = texts.iter().flat_map(|t| packed_strings_of(t)).find_map(|s| s.strip_suffix(".wireOp").or_else(|| s.strip_suffix(".imprint")).map(str::to_string).filter(|s| self.frames.contains_key(s)))?;
        let [o, x, y] = self.frames.get(&sk).copied()?;
        let n = glam::DVec3::from(x).cross(glam::DVec3::from(y));
        let faces = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 1000 })).ok()?;
        let k = per_unit(&faces["units"]);
        let level = |c: [f64; 3]| (glam::DVec3::from(c) * k - glam::DVec3::from(o)).dot(n).abs();
        let planes: Vec<(String, f64)> = faces["faces"].as_array()?.iter().filter(|f| f["surface"] == "plane").filter_map(|f| Some((f["id"].as_str()?.to_string(), level(f3(&f["centroid"])?)))).collect();
        let far = if start { planes.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) } else { planes.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max) };
        let mut circles: Vec<(String, [f64; 3])> = Vec::new();
        for (cap, _) in planes.iter().filter(|p| (p.1 - far).abs() < 1e-7) {
            let edges = self.call("query_entities", json!({ "kind": "edges", "of": [cap], "limit": 1000 })).ok()?;
            circles.extend(edges["edges"].as_array()?.iter().filter(|e| e["curve"] == "circle" && e["closed"] == true).filter_map(|e| Some((e["id"].as_str()?.to_string(), f3(&e["center"])?.map(|c| c * k)))));
        }
        let (first, c) = circles.first()?;
        circles.iter().all(|(_, d)| (0..3).all(|i| (d[i] - c[i]).abs() < 1e-9)).then(|| first.clone())
    }

    /// A face of sheet metal model `model`'s wall swept from sketch `sk`'s line `line`: its start cap the face the
    /// thickness put off the line's sheet, its end cap the one on it (live c2-sheet-metal-forms: Form 1's targets
    /// JIi (start) at x = 3 and JIm at x = 0 of the wall on x = 0; Form 3's location on the floor's z = 3 face, its
    /// target there).
    fn wall_face(&mut self, model: &str, sk: &str, line: &[[f64; 2]], is_start: bool) -> Result<String, String> {
        let ours = self.feature_ids.get(model).cloned().ok_or_else(|| format!("CAP_FACE: sheet metal model {model} was not built"))?;
        let [o, x, y] = match self.frames.get(sk) {
            Some(f) => *f,
            None => {
                let our_sketch = self.feature_ids.get(sk).cloned().ok_or_else(|| format!("CAP_FACE: sketch {sk} was not built"))?;
                let g = self.call("sketch_get", json!({ "sketch": our_sketch }))?;
                let f = |k: &str| f3(&g["frame"][k]).ok_or("sketch frame");
                [f("origin")?.map(|c| c * per_unit(&g["units"])), f("x")?, f("y")?]
            }
        };
        let (Some(a), Some(b)) = (line.first(), line.last()) else { return Err("CAP_FACE: no line".into()) };
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let world = |p: [f64; 2]| [o[0] + p[0] * x[0] + p[1] * y[0], o[1] + p[0] * x[1] + p[1] * y[1], o[2] + p[0] * x[2] + p[1] * y[2]];
        let (wa, wb) = (world(*a), world(*b));
        let len = ((wb[0] - wa[0]).powi(2) + (wb[1] - wa[1]).powi(2) + (wb[2] - wa[2]).powi(2)).sqrt();
        if len < 1e-12 {
            return Err("CAP_FACE: a zero length line".into());
        }
        let t = [(wb[0] - wa[0]) / len, (wb[1] - wa[1]) / len, (wb[2] - wa[2]) / len];
        let n = cross(x, y);
        let made = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 1000 }))?;
        let parts: HashSet<String> = made["faces"].as_array().into_iter().flatten().filter_map(|f| f["part"].as_str().map(str::to_string)).collect();
        let s = cross(t, n);
        let all = self.call("query_entities", json!({ "kind": "faces", "surface": "plane", "limit": 100000 }))?;
        let k = per_unit(&all["units"]);
        let mut best: Option<(f64, String)> = None;
        for f in all["faces"].as_array().into_iter().flatten().filter(|f| f["part"].as_str().is_some_and(|p| parts.contains(p))) {
            let (Some(m), Some(c), Some(id)) = (f3(&f["normal"]), f3(&f["centroid"]), f["id"].as_str()) else { continue };
            if dot(m, s).abs() < 1.0 - 1e-6 {
                continue;
            }
            let w = [c[0] * k - wa[0], c[1] * k - wa[1], c[2] * k - wa[2]];
            // Beside the line (along it within its ends); the end cap on its sheet, the start cap the nearest off it
            // facing away.
            let along = dot(w, t);
            if along < -1e-6 || along > len + 1e-6 {
                continue;
            }
            let off = dot(w, m);
            let fits = if is_start { off > 1e-7 } else { off.abs() <= 1e-7 };
            if fits && best.as_ref().is_none_or(|b| off < b.0) {
                best = Some((off, id.to_string()));
            }
        }
        best.map(|b| b.1).ok_or_else(|| format!("CAP_FACE: no face of {model}'s wall along its line"))
    }

    fn extrude_entity(&mut self, name: &str, is_start: bool, crossing: Option<usize>, op: &str, sk: &str, curves: &[Vec<[f64; 2]>]) -> Result<String, String> {
        // A feature's own operation inside it (`F….*.extrude`, a sheet metal model's sheet): that feature's.
        let ours = self.feature_ids.get(op).or_else(|| op.split_once(".*.").and_then(|(f, _)| self.feature_ids.get(f))).cloned().ok_or_else(|| format!("{name}: extrude {op} was not built"))?;
        // A curve of a custom feature's own sketch (Spur gear's `blankSketch`), whose curves we can't name: a cap's
        // edge by its centre, when the cap's circles share one (asm-hand-drill-pinslot's second Spur gear centred on
        // Extrude 1's hub over the first one's hole).
        if name == "CAP_EDGE" && !self.feature_ids.contains_key(sk) && sk.split_once('.').is_some_and(|(f, _)| self.feature_ids.contains_key(f)) {
            return self.end_cap_circle(op, &ours, is_start).ok_or_else(|| format!("{name}: {sk} is a custom feature's own sketch, and {op}'s end cap has no one centre"));
        }
        let our_sketch = self.feature_ids.get(sk).cloned().ok_or_else(|| format!("{name}: sketch {sk} was not built"))?;
        if curves.is_empty() {
            return Err(format!("{name} of {op}: its sketch curves were not translated"));
        }
        // Onshape's sketch frame (else ours, the same for default planes).
        let [o, x, y] = match self.frames.get(sk) {
            Some(f) => *f,
            None => {
                let g = self.call("sketch_get", json!({ "sketch": our_sketch }))?;
                let f = |k: &str| f3(&g["frame"][k]).ok_or("sketch frame");
                let o = f("origin")?;
                [o.map(|c| c * per_unit(&g["units"])), f("x")?, f("y")?]
            }
        };
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let world = |p: [f64; 2]| [o[0] + p[0] * x[0] + p[1] * y[0], o[1] + p[0] * x[1] + p[1] * y[1], o[2] + p[0] * x[2] + p[1] * y[2]];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        // Off the line through `p` along the normal (m), and along it.
        let lateral = |q: [f64; 3], p: [f64; 3]| {
            let d = sub(q, p);
            let a = dot(d, n);
            ((d[0] - a * n[0]).powi(2) + (d[1] - a * n[1]).powi(2) + (d[2] - a * n[2]).powi(2)).sqrt()
        };
        // A line is its two ends; arcs and splines are finely sampled.
        let mid = |c: &Vec<[f64; 2]>| if c.len() == 2 { [(c[0][0] + c[1][0]) / 2.0, (c[0][1] + c[1][1]) / 2.0] } else { c[c.len() / 2] };
        // A cap's vertex: over the corner the two curves share, on the part the extrude made, the nearest
        // (start) or farthest (end) along the extrude (cf-transform-pattern's Transform pattern 2).
        if name == "CAP_VERTEX" {
            let (a, b) = (curves.first().ok_or("CAP_VERTEX: no curves")?, curves.get(1).ok_or("CAP_VERTEX: one curve")?);
            // The end they share, else one's end on the other (c2-duct-multipart's Plane 4: a diagonal ending on a
            // line's middle), else where they cross.
            let on = |p: [f64; 2], c: &[[f64; 2]]| {
                c.windows(2).any(|w| {
                    let (d, e) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], [p[0] - w[0][0], p[1] - w[0][1]]);
                    let t = ((e[0] * d[0] + e[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-30)).clamp(0.0, 1.0);
                    (e[0] - t * d[0]).hypot(e[1] - t * d[1]) < 1e-7
                })
            };
            let ends = |c: &Vec<[f64; 2]>| [c[0], c[c.len() - 1]];
            let corner = ends(a)
                .into_iter()
                .find(|p| ends(b).iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7))
                .or_else(|| ends(a).into_iter().find(|p| on(*p, b)))
                .or_else(|| ends(b).into_iter().find(|p| on(*p, a)))
                .or_else(|| crossings(a, b).first().copied())
                .ok_or("CAP_VERTEX: its curves share no vertex")?;
            let at = world(corner);
            let made = self.call("query_entities", json!({ "kind": "faces", "created_by": ours, "limit": 200 }))?;
            let parts: Vec<String> = made["faces"].as_array().into_iter().flatten().filter_map(|f| f["part"].as_str().map(str::to_string)).collect();
            // A cap's vertex is on a face the extrude made (another vertex of the part over the same corner isn't:
            // c2-hex-bookcase-derived's mirror plane on "cut in half"'s cap at y 90, not the cross-section's at 175).
            let mut capped: std::collections::HashSet<String> = std::collections::HashSet::new();
            for f in made["faces"].as_array().into_iter().flatten().filter_map(|f| f["id"].as_str()) {
                if let Ok(v) = self.call("query_entities", json!({ "kind": "vertices", "of": [f], "limit": 1000 })) {
                    capped.extend(v["vertices"].as_array().into_iter().flatten().filter_map(|v| v["id"].as_str().map(str::to_string)));
                }
            }
            let found = self.call("query_entities", json!({ "kind": "vertices", "limit": 100000 }))?;
            let k = per_unit(&found["units"]);
            let on: Vec<(String, f64)> = found["vertices"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|v| v["part"].as_str().is_some_and(|p| parts.iter().any(|x| x == p)))
                .filter_map(|v| Some((v["id"].as_str()?.to_string(), f3(&v["position"])?.map(|c| c * k))))
                .filter(|(_, q)| lateral(*q, at) < 1e-6)
                .map(|(id, q)| (id, dot(sub(q, o), n).abs()))
                .collect();
            let on_caps: Vec<(String, f64)> = on.iter().filter(|(id, _)| capped.contains(id)).cloned().collect();
            let on = if on_caps.is_empty() { on } else { on_caps };
                let pick = if is_start { on.iter().min_by(|x, y| x.1.total_cmp(&y.1)) } else { on.iter().max_by(|x, y| x.1.total_cmp(&y.1)) };
            return pick.map(|x| x.0.clone()).ok_or_else(|| format!("{name} of {op}: no vertex of ours over {:?} mm", mm(at)));
        }
        let (kind, key, at) = match name {
            // The edge swept from the vertex the two curves share, else from
            // the `crossing`th point where they cross (an imprinted vertex).
            "SWEPT_EDGE" => {
                let shared = curves.first().and_then(|a| curves.get(1).and_then(|b| [a[0], a[a.len() - 1]].into_iter().find(|p| [b[0], b[b.len() - 1]].iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-7))));
                let crossed = || curves.first().zip(curves.get(1)).and_then(|(a, b)| crossings(a, b).get(crossing.unwrap_or(0)).copied());
                ("edges", "midpoint", world(shared.or_else(crossed).ok_or("SWEPT_EDGE: its curves share no vertex")?))
            }
            "SWEPT_FACE" => ("faces", "centroid", world(mid(&curves[0]))),
            "CAP_EDGE" => ("edges", "midpoint", world(mid(&curves[0]))),
            _ => ("faces", "centroid", world(mid(&curves[0]))),
        };
        let found = self.call("query_entities", json!({ "kind": kind, "created_by": ours, "limit": 200 }))?;
        let k = per_unit(&found["units"]);
        // A cap of a planar profile faces along the extrude (a side face a later feature grew up past the cap is not
        // one: clamp-hms's y = 33 side under its hump).
        let capped = |e: &Value| name != "CAP_FACE" || f3(&e["normal"]).is_some_and(|m| dot(m, n).abs() > 1.0 - 1e-6);
        let cands: Vec<(String, [f64; 3])> = found[kind].as_array().into_iter().flatten().filter(|e| capped(e)).filter_map(|e| Some((e["id"].as_str()?.to_string(), f3(&e[key])?.map(|c| c * k)))).collect();
        // A whole circle's midpoint is its centre: it is over the sketch
        // curve when the curve's point is a radius from it.
        let rings: HashMap<String, f64> = found[kind].as_array().into_iter().flatten().filter(|e| e["closed"] == true).filter_map(|e| Some((e["id"].as_str()?.to_string(), e["radius"].as_f64()? * k))).collect();
        let lateral = |c: &(String, [f64; 3]), p: [f64; 3]| match rings.get(&c.0) {
            Some(r) => (lateral(c.1, p) - r).abs(),
            None => lateral(c.1, p),
        };
        let pick = match name {
            // On the line through the sketch point along the normal; swept
            // faces: the one whose centroid is nearest that line.
            "SWEPT_EDGE" | "SWEPT_FACE" => cands.iter().min_by(|a, b| lateral(a, at).total_cmp(&lateral(b, at))),
            // Caps: over the sketch curve, nearest (start) or farthest (end) along the extrude.
            _ => {
                let over: Vec<&(String, [f64; 3])> = cands.iter().filter(|c| lateral(c, at) < 1e-6 || name == "CAP_FACE").collect();
                // By our own name where it tells (a part moved since its extrude: asm-infento-subs' studio 1dc32b,
                // Transform 11 puts Extrude 38's end cap where its sketch plane was, and the nearest was taken for
                // the start).
                let by_name: Vec<&(String, [f64; 3])> = if name == "CAP_FACE" { over.iter().copied().filter(|c| cap_role(&c.0) == Some(is_start)).collect() } else { Vec::new() };
                let over = if by_name.is_empty() { over } else { by_name };
                let along = |c: &&(String, [f64; 3])| dot(sub(c.1, o), n).abs();
                let extreme = if is_start { over.iter().map(along).fold(f64::INFINITY, f64::min) } else { over.iter().map(along).fold(f64::NEG_INFINITY, f64::max) };
                let level: Vec<&(String, [f64; 3])> = over.into_iter().filter(|c| (along(c) - extreme).abs() < 1e-6).collect();
                // Several caps at that level (separate profiles): the one
                // over the named curves (its centroid inside them).
                let segments: Vec<[f64; 2]> = curves.iter().flat_map(|c| c.windows(2).flat_map(|w| [w[0], w[1]])).collect();
                let inside = |c: &&(String, [f64; 3])| {
                    let d = sub(c.1, o);
                    let p = [dot(d, x), dot(d, y)];
                    segments.chunks(2).filter(|s| (s[0][1] > p[1]) != (s[1][1] > p[1]) && p[0] < s[0][0] + (p[1] - s[0][1]) * (s[1][0] - s[0][0]) / (s[1][1] - s[0][1])).count() % 2 == 1
                };
                if name == "CAP_FACE" && level.len() > 1 { level.iter().copied().find(inside).or(level.first().copied()) } else { level.first().copied() }
            }
        };
        // A cap edge of overlapping curves (asm-infento-subs' Fillet 2: a short arc on a half circle's circle, one
        // edge) is over the one it came out as.
        // A cap edge on an arc: by its circle (an edge's midpoint is its centre of mass, off the arc; and a later
        // fillet may have trimmed it: c2-hunting-knife's Fillet 5 on Extrude 5's guard edge, its top corner rounded
        // by Fillet 4). The edge's ends within the sketch arc.
        if pick.is_none()
            && name == "CAP_EDGE"
            && let Some((c, r)) = curves.first().and_then(|a| circle_through(a))
        {
            let cw = world(c);
            let off_axis = |q: [f64; 3], p: [f64; 3]| {
                let d = sub(q, p);
                let along = dot(d, n);
                (0..3).map(|i| (d[i] - along * n[i]).powi(2)).sum::<f64>().sqrt()
            };
            let (a, m, b) = (curves[0][0], curves[0][curves[0].len() / 2], curves[0][curves[0].len() - 1]);
            let ang = |q: [f64; 2]| (q[1] - c[1]).atan2(q[0] - c[0]);
            let tau = std::f64::consts::TAU;
            let from_a = |q: f64, dir: f64| (dir * (q - ang(a))).rem_euclid(tau);
            // The arc's direction: the one that passes its middle before its end.
            let dir = if from_a(ang(m), 1.0) < from_a(ang(b), 1.0) { 1.0 } else { -1.0 };
            let sweep = from_a(ang(b), dir);
            let within = |q: [f64; 3]| {
                let d = sub(q, o);
                let t = from_a(ang([dot(d, x), dot(d, y)]), dir);
                t <= sweep + 1e-7 || t >= tau - 1e-7
            };
            let on: Vec<(String, f64)> = found[kind]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|e| e["curve"] == "circle" && e["closed"] != true)
                .filter_map(|e| {
                    let (center, radius) = (f3(&e["center"])?.map(|v| v * k), e["radius"].as_f64()? * k);
                    let (s, t) = (f3(&e["start"])?.map(|v| v * k), f3(&e["end"])?.map(|v| v * k));
                    ((radius - r).abs() < 1e-6 && off_axis(center, cw) < 1e-6 && within(s) && within(t)).then(|| (e["id"].as_str().map(str::to_string), dot(sub(center, o), n).abs())).and_then(|(id, l)| Some((id?, l)))
                })
                .collect();
            let extreme = if is_start { on.iter().map(|c| c.1).fold(f64::INFINITY, f64::min) } else { on.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max) };
            if let Some((id, _)) = on.iter().find(|c| (c.1 - extreme).abs() < 1e-6) {
                return Ok(id.clone());
            }
        }
        if pick.is_none() && name == "CAP_EDGE" && curves.len() > 1 {
            return self.extrude_entity(name, is_start, crossing, op, sk, &curves[1..]);
        }
        pick.map(|c| c.0.clone()).ok_or_else(|| format!("{name} of {op}: no entity of ours matches"))
    }

    /// Live's sheet body `id` where `ours` is a solid of the same faces (asm-robot-relations 0c3466's Import 1: live's
    /// import of a good STEP falls apart into six sheets, ours is one valid solid, lead 11-17): our faces at live's faces
    /// of that sheet (its Thicken 1 thickens one sheet).
    fn sheet_as_faces(&mut self, k: usize, id: &str, ours: &str) -> Option<Vec<String>> {
        let r = self.refs.get(&(k, id.to_string()))?;
        if r.kind != "BODY" || !(r.sheet || r.geometry.as_deref() == Some("Surface")) {
            return None;
        }
        let parts = self.call("query_parts", json!({})).ok()?;
        if parts["parts"].as_array()?.iter().any(|p| p["id"] == ours && p["kind"] == "Surface") {
            return None;
        }
        // Only an Import's solid (live's import made sheets where ours heals a solid, DECISIONS 11-17): a solid of ours
        // that live builds as a sheet otherwise is ours to fix, not to read as faces (c2-surf-workshop-manualblend's
        // Split 1 then ran on a wrong tool, Ok).
        let maker = self.call("query_entities", json!({ "kind": "faces", "part": ours, "limit": 1 })).ok()?["faces"][0]["created_by"].as_str()?.to_string();
        if !self.features.iter().any(|f| f["name"] == maker.as_str() && f["featureType"] == "importForeign") {
            return None;
        }
        let mut faces: Vec<String> = self.refs.iter().filter(|((j, _), f)| *j == k && f.kind == "FACE" && f.body.as_deref() == Some(id)).map(|((_, f), _)| f.clone()).collect();
        faces.sort();
        let mut found: Vec<String> = Vec::new();
        for f in &faces {
            if let Ok(e) = self.by_geometry(k, f)
                && !found.contains(&e)
            {
                found.push(e);
            }
        }
        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
            eprintln!("TRACE sheet {id}: {} of its {} faces found on our solid {ours}", found.len(), faces.len());
        }
        (!found.is_empty()).then_some(found)
    }

    /// The sketch whose regions feature `k`'s region query with live's id `id` names (its `featureId`).
    fn region_query_sketch(&self, k: usize, id: &str) -> Option<String> {
        let f = self.features.get(k)?;
        let queries = f["parameters"].as_array()?.iter().flat_map(|p| p["queries"].as_array().into_iter().flatten());
        queries
            .filter(|q| q["btType"].as_str().is_some_and(|t| t.starts_with("BTMIndividualSketchRegionQuery")))
            .find(|q| q["deterministicIds"].as_array().is_some_and(|ids| ids.iter().any(|i| i == id)))
            .and_then(|q| q["featureId"].as_str().map(str::to_string))
            .or_else(|| self.region_text_sketch(k, id))
    }

    /// The sketch the packed text of feature `k`'s query with live's id `id` names (asm-welding-config 9c7704's
    /// Extrude 8: Sketch 10's disc, not the equal one Sketch 11's outline holds at the same place).
    fn region_text_sketch(&self, k: usize, id: &str) -> Option<String> {
        let queries = self.features.get(k)?["parameters"].as_array()?.iter().flat_map(|p| p["queries"].as_array().into_iter().flatten());
        let mut named = queries.filter(|q| q["deterministicIds"].as_array().is_some_and(|ids| ids.iter().any(|i| i == id)));
        let packed = named.find_map(|q| q["queryString"].as_str()?.split("qCompressed(1.0,\"").nth(1)?.split('"').next())?;
        let tree = noshape_model::custom::host::packed::unpack(packed).ok()?;
        let mut strings = Vec::new();
        packed_strings(&tree, &mut strings);
        imprint_sketch(&tree, &strings)
    }

    /// Our plane of live's Plane feature `feature`.
    fn plane_feature(&self, feature: &str) -> Option<String> {
        let f = self.features.iter().find(|f| f["featureId"] == feature && f["featureType"] == "cPlane")?;
        Some(format!("fplane:{}", self.feature_ids.get(f["featureId"].as_str()?)?))
    }

    /// The entity of ours at live's geometry of `id`.
    fn by_geometry(&mut self, k: usize, id: &str) -> Result<String, String> {
        let mut r = self.refs[&(k, id.to_string())].clone();
        let p = r.point.ok_or_else(|| format!("{id}: no point"))?;
        // A region of the sketch the feature's region query names, when live's line doesn't say (asm-scissor-lift studio
        // 0139f2's Extrude 8: Sketch 6's regions of the circles it projects, not Sketch 1's under them on the same plane).
        if r.sketch_of.is_none() && (r.kind == "SKETCH_REGION" || r.sketch) {
            r.sketch_of = self.region_query_sketch(k, id);
        }
        let pick = |v: &Value, key: &str| v[key].as_array().and_then(|a| a.first()).and_then(|e| e["id"].as_str()).map(str::to_string);
        match r.kind.as_str() {
            "PLANE" if p.iter().all(|c| c.abs() < 1e-9) => {
                let n = r.normal.ok_or_else(|| format!("{id}: plane without a normal"))?;
                let axis = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(2);
                Ok(["plane:right", "plane:front", "plane:top"][axis].to_string())
            }
            // A face given as its plane (live's evPlane): ours on that plane, the nearest in area.
            "FACE" if r.plane_origin && let Some(f) = self.face_on_plane(&r) => Ok(f),
            // A sketch's region (refs.jsonl `bodyType` SKETCH): ours there, of its area.
            "FACE" if r.sketch => self.region_at(p, r.measure, r.sketch_of.as_deref()).or_else(|e| if r.sketch_of.is_some() { self.region_at(p, r.measure, None) } else { Err(e) }),
            "FACE" if let Some(plane) = r.created_by.as_deref().and_then(|f| self.plane_feature(f)) => Ok(plane),
            "FACE" | "PLANE" => {
                let part = self.part_of(k, &r);
                if part.is_none()
                    && let Some(plane) = self.datum_plane_of(&r)
                {
                    return Ok(plane);
                }
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                    eprintln!("TRACE face {id} at {k}: live body {:?}, ours {part:?}", r.body);
                }
                self.nearest("faces", &r, part.as_deref()).ok_or_else(|| format!("{id}: no face of ours at {:?} mm", mm(p)))
            }
            // A sketch's line or arc: that one of ours (a part's edge of its length may lie beside it).
            "EDGE" if r.sketch && let Some(curve) = self.sketch_curve_at(p, r.measure, r.ends) => Ok(curve),
            // A spline on no part of live's whose ends a sketch's spline has (c2-surf-workshop-pipe's Loft profiles
            // pierce Side profile's Beziers, JHt / JHV): ours has no body for it, so no edge of ours lies there.
            // (Only live's sketch-body edges: a part's spline a split left ends where its sketch curve does too,
            // c2-parting-line-draft-parting-line's Draft 1 parting edge JKB.)
            "EDGE" if r.sketch && r.geometry.is_none() && r.ends.is_some() && self.part_of(k, &r).is_none() && let Some(curve) = self.sketch_curve_at(p, None, r.ends) => Ok(curve),
            "EDGE" => {
                let part = self.part_of(k, &r);
                // A sketch constraint's edge on a body that is no part (c2-loft-paths-guides' Sketch 3 PIERCE on arc JOB,
                // Sketch 6's DISTANCE to Sketch 5's line JUV): a sketch's curve with live's midpoint and length, before
                // the nearest part edge. Only a sketch constraint's: a Draft's parting edges took a sketch line
                // (c2-parting-line-draft-parting-line's Draft 1).
                if part.is_none()
                    && r.measure.is_some()
                    && !r.constraints.is_empty()
                    && let Some(curve) = self.sketch_curve_at(p, r.measure, r.ends)
                {
                    return Ok(curve);
                }
                self.nearest("edges", &r, part.as_deref()).ok_or_else(|| format!("{id}: no edge of ours at {:?} mm", mm(p)))
            }
            "VERTEX" => {
                // A part's vertex there, else a sketch's point (a sketch's
                // wire body in live's line).
                let r = self.call("query_entities", json!({ "kind": "vertices", "at": [mm(p)] }))?;
                let k = per_unit(&r["units"]);
                let near = r["vertices"][0]["position"].as_array().is_some_and(|c| (0..3).all(|i| (c[i].as_f64().unwrap_or(f64::NAN) * k - p[i]).abs() < 1e-6));
                match pick(&r, "vertices").filter(|_| near) {
                    Some(v) => Ok(v),
                    None => self.sketch_point_at(p).or_else(|| self.sketch_copy_point_at(p)).or_else(|| pick(&r, "vertices")).ok_or_else(|| format!("{id}: no vertex of ours at {:?} mm", mm(p))),
                }
            }
            "BODY" => {
                let parts = self.call("query_parts", json!({}))?;
                let k = per_unit(&parts["units"]);
                let at = |v: &Value, i: usize| v.as_array().and_then(|a| a.get(i)).and_then(Value::as_f64).map_or(f64::NAN, |c| c * k);
                // The part whose box holds live's point, else the nearest box
                // (an earlier difference changed the part; that shows already).
                // With live's box known: the part whose box is nearest it (a
                // pattern's copies lie inside the box of the part they ring).
                let off = |b: &Value| match r.bbox {
                    Some([lo, hi]) => (0..3).map(|i| (at(&b["bounding_box"]["min"], i) - lo[i]).powi(2) + (at(&b["bounding_box"]["max"], i) - hi[i]).powi(2)).sum::<f64>().sqrt(),
                    None => (0..3).map(|i| (at(&b["bounding_box"]["min"], i) - p[i]).max(p[i] - at(&b["bounding_box"]["max"], i)).max(0.0).powi(2)).sum::<f64>().sqrt(),
                };
                let all: Vec<&Value> = parts["parts"].as_array().into_iter().flatten().filter(|b| !off(b).is_nan()).collect();
                let same_kind: Vec<&Value> = all.iter().copied().filter(|b| r.geometry.as_deref().is_some_and(|g| b["kind"] == g)).collect();
                let pool = if same_kind.is_empty() { all } else { same_kind };
                // Bodies in one box (a part and the helix it was swept along): live's name for the body tells them apart.
                let nearest = pool.iter().map(|b| off(b)).fold(f64::INFINITY, f64::min);
                let tied: Vec<&Value> = pool.iter().copied().filter(|b| off(b) <= nearest + 1e-9).collect();
                // (Within 1 % of live's box diagonal of the nearest.)
                let near = r.bbox.map_or(0.0, |[lo, hi]| 0.01 * (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt());
                let before = self.live_bodies.get(id).and_then(|ours| pool.iter().find(|b| b["id"] == ours.as_str() && off(b) <= nearest + near));
                let found = before
                    .or_else(|| tied.iter().find(|b| r.name.as_deref().is_some_and(|n| b["name"] == n)))
                    .or(tied.first())
                    .and_then(|b| b["id"].as_str().map(str::to_string))
                    .ok_or_else(|| format!("{id}: no part of ours"))?;
                self.live_bodies.insert(id.to_string(), found.clone());
                Ok(found)
            }
            "SKETCH_REGION" => self.region_at(p, r.measure, r.sketch_of.as_deref()).or_else(|e| if r.sketch_of.is_some() { self.region_at(p, r.measure, None) } else { Err(e) }),
            other => Err(format!("{id}: reference kind {other} not mapped")),
        }
    }

    /// A point of one of our sketches at `p` (model, m), within 1e-6 m.
    fn sketch_point_at(&mut self, p: [f64; 3]) -> Option<String> {
        let sketches: Vec<String> = self.feature_ids.values().cloned().collect();
        for s in sketches {
            let Some(g) = self.sketch_geometry(&s) else { continue };
            let k = per_unit(&g["units"]);
            let (Some(o), Some(x), Some(y)) = (f3(&g["frame"]["origin"]), f3(&g["frame"]["x"]), f3(&g["frame"]["y"])) else { continue };
            for e in g["entities"].as_array().into_iter().flatten().filter(|e| e["type"] == "point") {
                let (Some(u), Some(v)) = (e["at"][0].as_f64(), e["at"][1].as_f64()) else { continue };
                let w: Vec<f64> = (0..3).map(|i| (o[i] + u * x[i] + v * y[i]) * k).collect();
                if (0..3).all(|i| (w[i] - p[i]).abs() < 1e-6) {
                    return e["id"].as_str().map(str::to_string);
                }
            }
        }
        None
    }

    /// A point of a sketch a feature pattern copied at `p` (model, m), within 1e-6 m (c2-constrained-surface: Linear
    /// pattern 1's 960 vertices).
    fn sketch_copy_point_at(&mut self, p: [f64; 3]) -> Option<String> {
        let r = self.call("query_entities", json!({ "kind": "vertices", "sketches": true, "at": [mm(p)] })).ok()?;
        let k = per_unit(&r["units"]);
        let v = &r["vertices"][0];
        let on = v["position"].as_array().is_some_and(|c| (0..3).all(|i| (c[i].as_f64().unwrap_or(f64::NAN) * k - p[i]).abs() < 1e-6));
        v["id"].as_str().filter(|id| on && id.starts_with("entity:")).map(str::to_string)
    }

    /// A line or arc of one of our sketches with its (arc length) midpoint at `mid` (model, m) and live's length,
    /// within 1e-6 m (asm-hand-drill-pinslot's Gear Selector Pin: its sweep path's sketch fillet arcs).
    fn sketch_curve_at(&mut self, mid: [f64; 3], length: Option<f64>, ends: Option<[[f64; 3]; 2]>) -> Option<String> {
        let sketches: Vec<String> = self.feature_ids.values().cloned().collect();
        for s in sketches {
            let Some(g) = self.sketch_geometry(&s) else { continue };
            let k = per_unit(&g["units"]);
            let (Some(o), Some(x), Some(y)) = (f3(&g["frame"]["origin"]), f3(&g["frame"]["x"]), f3(&g["frame"]["y"])) else { continue };
            let entities = g["entities"].as_array().cloned().unwrap_or_default();
            let at = |id: &Value| -> Option<[f64; 3]> {
                let e = entities.iter().find(|e| e["id"] == *id)?;
                let (u, v) = (e["at"][0].as_f64()?, e["at"][1].as_f64()?);
                Some([0, 1, 2].map(|i| (o[i] + u * x[i] + v * y[i]) * k))
            };
            for e in entities.iter().filter(|e| e["type"] == "line") {
                let (Some(a), Some(b)) = (at(&e["start_point"]), at(&e["end_point"])) else { continue };
                let on = (0..3).all(|i| ((a[i] + b[i]) / 2.0 - mid[i]).abs() < 1e-6);
                let long = length.is_none_or(|l| ((0..3).map(|i| (b[i] - a[i]).powi(2)).sum::<f64>().sqrt() - l).abs() < 1e-6);
                if on && long {
                    return e["id"].as_str().map(str::to_string);
                }
            }
            // A spline or Bezier: live's ends its first and last points (either way round).
            let world = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]).map(|[u, w]| [0, 1, 2].map(|i| (o[i] + u * x[i] + w * y[i]) * k));
            let close = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-6);
            for e in entities.iter().filter(|e| e["type"] == "bspline" || e["type"] == "spline") {
                let Some([s, f]) = ends else { break };
                let Some(pts) = e["control_points"].as_array().or(e["points"].as_array()) else { continue };
                let (Some(a), Some(b)) = (pts.first().and_then(world), pts.last().and_then(world)) else { continue };
                if (close(a, s) && close(b, f)) || (close(a, f) && close(b, s)) {
                    return e["id"].as_str().map(str::to_string);
                }
            }
            // An arc runs counterclockwise from its start to its end.
            let uv = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
            for e in entities.iter().filter(|e| e["type"] == "arc") {
                let (Some(c), Some(a), Some(b)) = (uv(&e["center"]), uv(&e["start"]), uv(&e["end"])) else { continue };
                let r = (a[0] - c[0]).hypot(a[1] - c[1]);
                let t0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                let mut t1 = (b[1] - c[1]).atan2(b[0] - c[0]);
                while t1 <= t0 {
                    t1 += std::f64::consts::TAU;
                }
                let t = (t0 + t1) / 2.0;
                let (u, v) = (c[0] + r * t.cos(), c[1] + r * t.sin());
                let on = (0..3).all(|i| ((o[i] + u * x[i] + v * y[i]) * k - mid[i]).abs() < 1e-6);
                let long = length.is_none_or(|l| (r * (t1 - t0) * k - l).abs() < 1e-6);
                if on && long {
                    return e["id"].as_str().map(str::to_string);
                }
            }
            // A circle: live's midpoint on it, its length live's (asm-hand-drill-pinslot f79298's Sketch 6 ends a line on
            // Sketch 3's R12.62 circle, JiB).
            let n = [0, 1, 2].map(|i| x[(i + 1) % 3] * y[(i + 2) % 3] - x[(i + 2) % 3] * y[(i + 1) % 3]);
            for e in entities.iter().filter(|e| e["type"] == "circle") {
                let (Some(c), Some(r)) = (uv(&e["center"]), e["radius"].as_f64()) else { continue };
                let w = [0, 1, 2].map(|i| (o[i] + c[0] * x[i] + c[1] * y[i]) * k);
                let d = [0, 1, 2].map(|i| mid[i] - w[i]);
                let on = ((0..3).map(|i| d[i] * d[i]).sum::<f64>().sqrt() - r * k).abs() < 1e-6 && (0..3).map(|i| d[i] * n[i]).sum::<f64>().abs() < 1e-6;
                if on && length.is_none_or(|l| (std::f64::consts::TAU * r * k - l).abs() < 1e-6) {
                    return e["id"].as_str().map(str::to_string);
                }
            }
        }
        None
    }

    /// Our face or edge for live's: of its type, nearest live's point, the
    /// first whose area / length is live's (a face's point is its box
    /// centre, which may lie in a hole or on an axis), then the first within
    /// 0.2 % of it (live's compact fetch sums tessellation facets: a cylinder's
    /// area 0.04 % low), else the nearest.
    /// Our part for the live part `r` is on, when live's line says (by its box, as a BODY reference).
    fn part_of(&mut self, k: usize, r: &LiveRef) -> Option<String> {
        let body = r.body.clone()?;
        if !self.refs.contains_key(&(k, body.clone())) {
            return None;
        }
        self.by_geometry(k, &body).ok()
    }

    /// A construction plane's face (live's `qCreatedBy(<Plane feature>, FACE)`, its body no part): our default plane or
    /// Plane feature through live's point and parallel to it, when no planar face of ours there has live's area
    /// (c2-opt-loft-continuity's Sketch 2 on Plane 1 at z 30, not the block's cap at z 10 the nearest face).
    fn datum_plane_of(&mut self, r: &LiveRef) -> Option<String> {
        let (o, n) = (r.point?, r.normal?);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let on = |c: [f64; 3], m: [f64; 3]| dot(m, n).abs() > 1.0 - 1e-6 && dot([c[0] - o[0], c[1] - o[1], c[2] - o[2]], n).abs() < 1e-7;
        let d = self.call("query_datums", json!({})).ok()?;
        let k = per_unit(&d["units"]);
        let plane = d["planes"].as_array()?.iter().find(|p| f3(&p["frame"]["origin"]).zip(f3(&p["frame"]["normal"])).is_some_and(|(c, m)| on(c.map(|v| v * k), m)))?["id"].as_str()?.to_string();
        let faces = self.call("query_entities", json!({ "kind": "faces", "surface": "plane", "normal": n, "near": mm(o), "limit": 200 })).ok()?;
        let k = per_unit(&faces["units"]);
        let live_area = r.measure.unwrap_or(0.0);
        let a_face_of_lives_area = faces["faces"].as_array()?.iter().any(|f| {
            f3(&f["centroid"]).zip(f3(&f["normal"])).is_some_and(|(c, m)| on(c.map(|v| v * k), m)) && f["area"].as_f64().is_some_and(|a| (a * k * k - live_area).abs() <= 1e-3 * live_area)
        });
        (!a_face_of_lives_area).then_some(plane)
    }

    /// `part`: the part of ours live's is on, which decides between equally good ones (two parts with a hole in
    /// one place: cf-fill-pattern's sheet metal part and its solid).
    /// The planar face of ours on live's plane (`r.point` its origin, `r.normal`), the nearest to live's area: a plane's
    /// origin can lie anywhere on it, far from the face (c2-sm-louver's Sketch 9 plane S2E6G, live 2290).
    fn face_on_plane(&mut self, r: &LiveRef) -> Option<String> {
        let (o, n) = (r.point?, r.normal?);
        let reply = self.call("query_entities", json!({ "kind": "faces", "surface": "plane", "limit": 100000 })).ok()?;
        let k = per_unit(&reply["units"]);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let on = |e: &&Value| {
            let (Some(c), Some(fn_)) = (f3(&e["centroid"]), f3(&e["normal"])) else { return false };
            let c = c.map(|x| x * k);
            dot(fn_, n).abs() > 1.0 - 1e-6 && dot([c[0] - o[0], c[1] - o[1], c[2] - o[2]], n).abs() < 1e-7
        };
        let area = |e: &&Value| e["area"].as_f64().map_or(f64::INFINITY, |a| r.measure.map_or(0.0, |m| (a * k * k - m).abs()));
        // Of faces as near live's area, the nearest live's origin (two parts' coplanar faces of one size: c2-wire-clip-
        // imported's two Micro Columns' tops, live's origin on each).
        let from_origin = |e: &&Value| f3(&e["centroid"]).map_or(f64::INFINITY, |c| (0..3).map(|i| (c[i] * k - o[i]).powi(2)).sum::<f64>());
        let on_plane: Vec<&Value> = reply["faces"].as_array()?.iter().filter(on).collect();
        let nearest_area = on_plane.iter().map(area).fold(f64::INFINITY, f64::min);
        let tie = 1e-3 * r.measure.unwrap_or(0.0) + 1e-12;
        let part = on_plane.into_iter().filter(|e| area(e) <= nearest_area + tie).min_by(|a, b| from_origin(a).total_cmp(&from_origin(b))).cloned();
        // None of the right size there: a face of a sheet metal flat (live 2468: c2-sm-louver's Sketch 9 on Sheet metal
        // model 2's flat).
        let fits = |e: &Value| r.measure.zip(e["area"].as_f64()).is_none_or(|(m, a)| (a * k * k - m).abs() <= 1e-3 * m);
        if let Some(e) = part.as_ref().filter(|e| fits(e)) {
            return e["id"].as_str().map(str::to_string);
        }
        self.flat_face_on_plane(r).or_else(|| part.and_then(|e| e["id"].as_str().map(str::to_string)))
    }

    /// The face of a sheet metal flat (sheetmetal_table's `flat_faces`) on live's plane, the nearest to live's area.
    fn flat_face_on_plane(&mut self, r: &LiveRef) -> Option<String> {
        self.flat_face_on_plane_of(r, &[])
    }

    /// [`Self::flat_face_on_plane`] of these sheet metal models of ours only (none: any).
    fn flat_face_on_plane_of(&mut self, r: &LiveRef, only: &[String]) -> Option<String> {
        let (o, n) = (r.point?, r.normal?);
        let models = self.call("sheetmetal_table", json!({})).ok()?;
        let mut best: Option<(f64, String)> = None;
        for m in models["models"].as_array().cloned().unwrap_or_default().into_iter().filter(|m| only.is_empty() || m["model"].as_str().is_some_and(|id| only.iter().any(|o| o == id))) {
            let Ok(t) = self.call("sheetmetal_table", json!({ "model": m["model"] })) else { continue };
            let k = per_unit(&t["units"]);
            let num = |v: &Value| v.as_str().and_then(|x| x.parse::<f64>().ok()).or_else(|| v.as_f64());
            for f in t["flat_faces"].as_array().cloned().unwrap_or_default() {
                let (Some(fnx), Some(fny), Some(fnz), Some(off), Some(area)) = (num(&f["normal"][0]), num(&f["normal"][1]), num(&f["normal"][2]), num(&f["offset"]), num(&f["area"])) else { continue };
                let dot = fnx * n[0] + fny * n[1] + fnz * n[2];
                let at = o[0] * fnx + o[1] * fny + o[2] * fnz;
                if dot < 1.0 - 1e-6 || (off * k - at).abs() > 1e-7 {
                    continue;
                }
                // Live's area, else live's sketch origin: the middle of its face (c2-sm-modify-joint's Sketch 1 on the
                // chamfer's flat face, not the top wall's beside it).
                let off = match r.measure {
                    Some(m) => (area * k * k - m).abs(),
                    None => (0..3).filter_map(|i| Some((num(&f["centre"][i])? * k - o[i]).powi(2))).sum::<f64>().sqrt(),
                };
                if best.as_ref().is_none_or(|b| off < b.0) {
                    best = f["id"].as_str().map(|id| (off, id.to_string()));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Ours that live's edge is an end piece of: it runs from one of its ends, nearest to live's middle and to its other end,
    /// longer (c2-impeller-loft's Fillet Flansch zum Stroemungskanal: live splits two 12.7 mm scallops into 10.1 + 2.6 mm,
    /// as long as the rim's arcs beside them). `None` when one of `found` has both ends.
    fn edge_live_splits(&mut self, r: &LiveRef, part: Option<&str>, found: &[Value], k: f64) -> Option<Value> {
        let (mid, ends, m) = (r.point?, r.ends?, r.measure?);
        let at = |e: &Value, p: [f64; 3]| ["start", "end"].iter().any(|s| f3(&e[*s]).is_some_and(|c| (0..3).all(|i| (c[i] * k - p[i]).abs() <= 5e-6)));
        if r.sketch || ends[0] == ends[1] || found.iter().any(|e| at(e, ends[0]) && at(e, ends[1])) {
            return None;
        }
        let whole = |e: &Value| e["length"].as_f64().is_some_and(|l| l * k > m * 1.01) && part.is_none_or(|p| e["part"] == p) && at(e, ends[0]) != at(e, ends[1]);
        let mut closest = |p: [f64; 3]| self.call("query_entities", json!({ "kind": "edges", "near": mm(p), "limit": 1 })).ok()?["edges"].get(0).cloned();
        let ours = closest(mid).filter(whole)?;
        let other = if at(&ours, ends[0]) { ends[1] } else { ends[0] };
        closest(other).filter(|e| e["id"] == ours["id"])
    }

    fn nearest(&mut self, kind: &str, r: &LiveRef, part: Option<&str>) -> Option<String> {
        let p = r.point?;
        let mut a = json!({ "kind": kind, "near": mm(p), "limit": 8 });
        if let Some(t) = &r.geometry {
            a[if kind == "faces" { "surface" } else { "curve" }] = json!(t);
        }
        if let Some(n) = r.normal {
            a["normal"] = json!(n);
        }
        let mut reply = self.call("query_entities", a.clone()).ok()?;
        if reply[kind].as_array().is_none_or(Vec::is_empty) && r.normal.is_some() {
            // The normal's sense isn't always certain.
            a.as_object_mut().map(|m| m.remove("normal"));
            reply = self.call("query_entities", a.clone()).ok()?;
        }
        let found = reply[kind].as_array().cloned().unwrap_or_default();
        let k = per_unit(&reply["units"]);
        let (key, scale) = if kind == "faces" { ("area", k * k) } else { ("length", k) };
        let within = |tol: f64| move |e: &&Value| r.measure.zip(e[key].as_f64()).is_some_and(|(m, ours)| (ours * scale - m).abs() <= tol * m.abs() + 1e-12);
        let id = |e: &Value| e["id"].as_str().map(str::to_string);
        if kind == "edges"
            && let Some(whole) = self.edge_live_splits(r, part, &found, k)
        {
            return id(&whole);
        }
        let exact: Vec<&Value> = found.iter().filter(within(1e-5)).collect();
        // Another part's exact face loses to one of live's part within the tolerance below (cf-surface-pattern's Split 1:
        // live's refs give the Thicken's cap the area of the surface it kept, exact for the surface only).
        let on_lives_part_near = found.iter().filter(within(2e-3)).any(|e| part.is_some_and(|p| e["part"] == p));
        if let Some(e) = exact.iter().find(|e| part.is_some_and(|p| e["part"] == p)).or(exact.first().filter(|_| !on_lives_part_near)) {
            return id(e);
        }
        // Within the tolerance, the one whose centroid is nearest live's point
        // (a disc and a cylinder can have one area); none of the nearest (a
        // point on an axis is nearer the end faces than a wide cylinder): more
        // of them.
        // (On live's part first: a Thicken's cap and the surface it kept are one face apart, one centroid, and
        // live's display-mesh area, 1.6e-4 off, is exact for neither: cf-surface-pattern's Split 1.)
        let off = |e: &&Value| f3(&e["centroid"]).map_or(f64::INFINITY, |c| (0..3).map(|i| (c[i] * k - p[i]).powi(2)).sum::<f64>());
        let on_part = |e: &&Value| part.is_some_and(|q| e["part"] == q);
        let best = |list: &[Value]| -> Option<String> {
            let near: Vec<&Value> = list.iter().filter(within(2e-3)).collect();
            let theirs: Vec<&Value> = near.iter().copied().filter(on_part).collect();
            if theirs.is_empty() { near } else { theirs }.into_iter().min_by(|x, y| off(x).total_cmp(&off(y))).and_then(id)
        };
        if let Some(e) = best(&found) {
            return Some(e);
        }
        if r.measure.is_some() && found.len() >= 8 {
            a["limit"] = json!(64);
            let more = self.call("query_entities", a.clone()).ok()?;
            if let Some(e) = best(more[kind].as_array().map(Vec::as_slice).unwrap_or(&[])) {
                return Some(e);
            }
        }
        // None of live's curve type there: of any type (live's bodydetails gives a gear tip's 0.34 mm arc of its
        // addendum as a LINE, the chord's length: asm-hand-drill-pinslot f79298's Chamfer 1 on the 15 tips, not the
        // axial lines beside them).
        if kind == "edges" && r.geometry.is_some() && r.measure.is_some() {
            let mut any = a.clone();
            any.as_object_mut().map(|m| m.remove("curve"));
            if let Some(e) = self.call("query_entities", any).ok().and_then(|v| best(v[kind].as_array().map(Vec::as_slice).unwrap_or(&[]))) {
                return Some(e);
            }
        }
        // Live's areas are its display mesh's: a sliver's 3 % off (c2-hunting-knife's spine wedge, exactly 31.892 mm²
        // here and by integration, live 32.868): within 5 %, the nearest in measure (live's part first), before the
        // nearest in space (that wedge's point lies on the curve between it and its 197 mm² neighbour).
        if let Some(m) = r.measure.filter(|m| *m > 0.0) {
            let rel = |e: &&Value| e[key].as_f64().map_or(f64::INFINITY, |ours| (ours * scale - m).abs() / m);
            // None of live's curve type: of any type, the nearest in space (its mirror image is as long), before the nearest
            // of its type. Live's 20.04 mm LINE on Surface 1 is a bspline of ours, 0.5 % longer: c2-surf-intro-boundary's
            // Boundary surface 1 profile, not 3D fit spline 2's line beside it.
            if kind == "edges" && r.geometry.is_some() && !found.iter().any(|e| rel(&e) <= 5e-2) {
                let mut any = a.clone();
                any.as_object_mut().map(|o| o.remove("curve"));
                let pool = self.call("query_entities", any).ok().and_then(|v| v[kind].as_array().cloned()).unwrap_or_default();
                let dist = |e: &&Value| f3(&e["midpoint"]).map_or(f64::INFINITY, |c| (0..3).map(|i| (c[i] * k - p[i]).powi(2)).sum::<f64>());
                let close: Vec<&Value> = pool.iter().filter(|e| rel(e) <= 5e-2).collect();
                let theirs: Vec<&Value> = close.iter().copied().filter(on_part).collect();
                if let Some(e) = if theirs.is_empty() { close } else { theirs }.into_iter().min_by(|x, y| dist(x).total_cmp(&dist(y))) {
                    return id(e);
                }
            }
            let close: Vec<&Value> = found.iter().filter(|e| rel(e) <= 5e-2).collect();
            let theirs: Vec<&Value> = close.iter().copied().filter(on_part).collect();
            if let Some(e) = if theirs.is_empty() { close } else { theirs }.into_iter().min_by(|x, y| rel(x).total_cmp(&rel(y))) {
                return id(e);
            }
            // None near its point: a whole cylinder's point is its box's centre, on its axis, nearer the faces inside it
            // (asm-hand-drill-pinslot studio e53bba's groove wall, Extrude 11's end): ours with its centroid in live's box.
            if kind == "faces"
                && let Some(b) = r.bbox
            {
                let pad = 1e-6 + 1e-3 * (0..3).map(|i| b[1][i] - b[0][i]).fold(0.0, f64::max);
                let inside = |e: &&Value| f3(&e["centroid"]).is_some_and(|c| (0..3).all(|i| c[i] * k >= b[0][i] - pad && c[i] * k <= b[1][i] + pad));
                let mut every = a.clone();
                every.as_object_mut().map(|o| o.remove("near"));
                every["limit"] = json!(100000);
                let all = self.call("query_entities", every).ok()?;
                if let Some(e) = all[kind].as_array().into_iter().flatten().filter(|e| rel(e) <= 5e-2).filter(inside).min_by(|x, y| rel(x).total_cmp(&rel(y))) {
                    return id(e);
                }
            }
        }
        // A planar face none of ours matches in area: ours on its plane before the nearest (an Extrude up to it takes
        // the plane: asm-bjr-config's Extrude 12, live's 585 mm² face at z −1.85 our pieces there split otherwise,
        // the nearest of ours on the faces it starts from).
        if kind == "faces"
            && r.geometry.as_deref() == Some("plane")
            && let Some(n) = r.normal
        {
            let on_plane = |e: &&Value| f3(&e["centroid"]).is_some_and(|c| (0..3).map(|i| (c[i] * k - p[i]) * n[i]).sum::<f64>().abs() <= 1e-7);
            a["limit"] = json!(64);
            let more = self.call("query_entities", a).ok()?;
            if let Some(e) = more[kind].as_array().into_iter().flatten().filter(on_plane).min_by(|x, y| off(x).total_cmp(&off(y))) {
                return id(e);
            }
        }
        found.first().and_then(id)
    }

    /// Live's line placing all of `ids`: `k`, else the last before it that has them all.
    fn line_with(&self, k: usize, ids: &[String]) -> usize {
        if ids.is_empty() || ids.iter().all(|id| self.refs.contains_key(&(k, id.clone()))) {
            return k;
        }
        (0..k).rev().find(|j| ids.iter().all(|id| self.refs.contains_key(&(*j, id.clone())))).unwrap_or(k)
    }

    /// Live's selected faces as one of ours when they are its pieces: some of them have no face of ours of their area,
    /// one of ours has their summed area, its centroid in their box (c2-impeller-loft's Move face 1: live splits
    /// Extrude 6's outer wall at the sketch's imprint vertices into four, ours is one cylinder).
    fn faces_by_sum(&mut self, k: usize, ids: &[String]) -> Option<String> {
        if ids.len() < 2 {
            return None;
        }
        let refs: Vec<LiveRef> = ids.iter().map(|id| self.refs.get(&(k, id.clone())).cloned()).collect::<Option<_>>()?;
        if refs.iter().any(|r| r.kind != "FACE" || r.sketch || r.measure.is_none() || r.bbox.is_none() || r.body.is_none() || r.body != refs[0].body) {
            return None;
        }
        let part = self.part_of(k, &refs[0])?;
        let found = self.call("query_entities", json!({ "kind": "faces", "part": part, "limit": 100000 })).ok()?;
        let unit = per_unit(&found["units"]);
        let faces: Vec<(String, f64, [f64; 3])> = found["faces"]
            .as_array()?
            .iter()
            .filter_map(|f| Some((f["id"].as_str()?.to_string(), f["area"].as_f64()? * unit * unit, f3(&f["centroid"])?.map(|c| c * unit))))
            .collect();
        // (Live's areas are its display mesh's.)
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-3 * a.max(b);
        let areas: Vec<f64> = refs.iter().filter_map(|r| r.measure).collect();
        if areas.iter().all(|a| faces.iter().any(|f| near(f.1, *a))) {
            return None;
        }
        let boxes: Vec<[[f64; 3]; 2]> = refs.iter().filter_map(|r| r.bbox).collect();
        let lo: [f64; 3] = std::array::from_fn(|i| boxes.iter().map(|b| b[0][i]).fold(f64::INFINITY, f64::min));
        let hi: [f64; 3] = std::array::from_fn(|i| boxes.iter().map(|b| b[1][i]).fold(f64::NEG_INFINITY, f64::max));
        let pad = 1e-6 + 1e-3 * (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
        let sum: f64 = areas.iter().sum();
        let mut whole = faces.iter().filter(|f| near(f.1, sum) && (0..3).all(|i| f.2[i] >= lo[i] - pad && f.2[i] <= hi[i] + pad));
        let face = whole.next()?;
        whole.next().is_none().then(|| face.0.clone())
    }

    /// Live's selected sketch regions as ours when some are pieces of one of ours: a sketch on a face is split by
    /// the face's edges, and an in-context face's we can't have (asm-isaac-ball: live's 497.181 + 11.1 mm² are our
    /// 508.281). Each of ours taken whole, for live's regions whose areas it holds (or for one of the same area).
    fn regions_by_sum(&mut self, k: usize, ids: &[String]) -> Option<Vec<String>> {
        let refs: Vec<LiveRef> = ids.iter().map(|id| self.refs.get(&(k, id.clone())).cloned()).collect::<Option<_>>()?;
        if refs.iter().any(|r| r.kind != "SKETCH_REGION" || r.measure.is_none()) {
            return None;
        }
        let sketch = refs.iter().find_map(|r| r.sketch_of.clone())?;
        let ours = self.feature_ids.get(&sketch)?.clone();
        let g = self.sketch_geometry(&ours)?;
        let unit = per_unit(&g["units"]);
        let regions: Vec<(String, f64)> = g["regions"].as_array()?.iter().filter_map(|r| Some((r["id"].as_str()?.to_string(), r["area"].as_f64()? * unit * unit))).collect();
        // (A sliver live lists, 0.000474 mm², within 0.001 mm²: asm-isaac-ball c3fdd4's Extrude 7.)
        let near = |a: f64, b: f64| (a - b).abs() <= (1e-3 * a.max(b)).max(1e-9);
        let mut left: Vec<f64> = refs.iter().filter_map(|r| r.measure).collect();
        let mut out = Vec::new();
        for (id, area) in regions {
            if left.is_empty() {
                break;
            }
            // The smallest group of live's regions left that makes up this one of ours.
            let n = left.len().min(12);
            let group = (1u32..1 << n).filter(|m| near((0..n).filter(|i| m & (1 << i) != 0).map(|i| left[i]).sum(), area)).min_by_key(|m| m.count_ones());
            if let Some(m) = group {
                left = (0..left.len()).filter(|i| *i >= n || m & (1 << i) == 0).map(|i| left[i]).collect();
                out.push(id);
            }
        }
        // (A sliver of live's left over is no region of ours: nothing to extrude.)
        left.iter().all(|a| *a <= 1e-9).then_some(out)
    }

    /// The sketch region of ours with live's area (when given) nearest
    /// live's point, over every sketch built so far. (Our region `center`
    /// is a label point, not the centroid live gives: area decides.)
    fn region_at(&mut self, p: [f64; 3], area: Option<f64>, sketch_of: Option<&str>) -> Result<String, String> {
        // Its own sketch when live's file names it, else every one of ours.
        // (A Derived's: its source's sketches it brings in.)
        let sketches: Vec<String> = match (sketch_of.and_then(|f| self.derived_sketches.get(f)), sketch_of.and_then(|f| self.feature_ids.get(f))) {
            (Some(derived), _) => derived.clone(),
            (None, Some(ours)) => vec![ours.clone()],
            // (In the features' order: equal regions at one point are the first's, on every run.)
            (None, None) => {
                let built = self.features.iter().filter_map(|f| f["featureId"].as_str());
                built.flat_map(|f| self.feature_ids.get(f).into_iter().chain(self.derived_sketches.get(f).into_iter().flatten())).cloned().collect()
            }
        };
        let mut best: Option<(f64, String)> = None;
        // (Ours, for the message: each region's area, mm².)
        let mut seen: Vec<f64> = Vec::new();
        for s in sketches {
            let Some(g) = self.sketch_geometry(&s) else { continue };
            let (o, x, y) = (f3(&g["frame"]["origin"]), f3(&g["frame"]["x"]), f3(&g["frame"]["y"]));
            let (Some(o), Some(x), Some(y)) = (o, x, y) else { continue };
            for r in g["regions"].as_array().into_iter().flatten() {
                let c = &r["center"];
                let (u, v) = (c[0].as_f64().unwrap_or(0.0), c[1].as_f64().unwrap_or(0.0));
                let k = per_unit(&g["units"]);
                let w: Vec<f64> = (0..3).map(|i| (o[i] + u * x[i] + v * y[i]) * k).collect();
                let d = (0..3).map(|i| (w[i] - p[i]).powi(2)).sum::<f64>().sqrt();
                if let Some(a) = r["area"].as_f64() {
                    seen.push(a * k * k * 1e6);
                }
                // (1e-3: live's area may come from the region's tessellation.)
                if let Some(a) = area
                    && r["area"].as_f64().is_none_or(|ours| (ours * k * k - a).abs() > 1e-3 * a.max(1e-12))
                {
                    continue;
                }
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                    eprintln!("TRACE region_at {p:?} area {area:?}: {} at {w:?} d {d}", r["id"]);
                }
                if best.as_ref().is_none_or(|b| d < b.0)
                    && let Some(id) = r["id"].as_str()
                {
                    best = Some((d, id.to_string()));
                }
            }
        }
        match best {
            Some((d, id)) if area.is_some() || d < 1e-3 => Ok(id),
            _ => {
                let areas = |v: &[f64]| v.iter().map(|a| format!("{a:.3}")).collect::<Vec<_>>().join(", ");
                Err(match area {
                    Some(a) => format!("no sketch region of ours with live's area {:.3} mm² (ours: {})", a * 1e6, areas(&seen)),
                    None => format!("no sketch region of ours at {:?} mm", mm(p)),
                })
            }
        }
    }

    /// A sketch: its plane, its curves at Onshape's solved positions (our
    /// inference adds the coincidences), then its dimensions.
    fn sketch(&mut self, k: usize, f: &Value, problems: &mut Vec<String>) -> Result<(String, String, Option<String>), String> {
        let oid = f["featureId"].as_str().unwrap_or("").to_string();
        let plane_q = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "sketchPlane").ok_or("no sketchPlane")?;
        // A plane named by id alone (a Plane feature's, older documents):
        // ours that lies where live's sketch frame does.
        // A face of a sheet metal flat (`CORRESPONDING_IN_FLAT`; live's fetch has no geometry for its id): ours on live's
        // frame, of the model the query names (c2-sm-modify-joint's Sketch 1 on Sheet metal model 2's flat).
        let texts: Vec<&str> = plane_q["queries"].as_array().into_iter().flatten().filter_map(|q| q["queryString"].as_str()).collect();
        let in_flat = texts.iter().any(|t| packed_strings_of(t).iter().any(|s| s == "CORRESPONDING_IN_FLAT"));
        let flat = match self.frames.get(&oid).copied().filter(|_| in_flat) {
            Some([o, x, y]) => {
                let models: Vec<String> = texts.iter().flat_map(|t| packed_strings_of(t)).filter_map(|s| s.split('.').next().and_then(|f| self.feature_ids.get(f)).cloned()).collect();
                let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
                let at = LiveRef { point: Some(o), normal: Some(n), ..Default::default() };
                let face = self.flat_face_on_plane_of(&at, &models).or_else(|| self.flat_face_on_plane(&at));
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                    eprintln!("TRACE in-flat plane of {oid}: models {models:?}, face {face:?}");
                }
                face
            }
            None => None,
        };
        let from_flat = flat.is_some();
        let plane = match (flat, self.param(k, plane_q)) {
            (Some(face), _) => Value::from(face),
            (None, Ok(v)) => v.and_then(|v| v.as_array().and_then(|a| a.first()).cloned()).ok_or("no sketch plane")?,
            (None, Err(e)) => self.plane_at_frame(&oid).map(Value::from).ok_or(e)?,
        };
        // Its own in-feature mate connector (made in the plane field, placed below): on live's frame (c2-hgr-riser-weldment's
        // Front: a face's centroid packed as a vertex derived from the frame's edges, moved by -#AngleThick;
        // c2-sheet-metal-forms' Sketch 3, whose origin and normal no plane through it has); else as translated;
        // untranslated, a plane on live's frame.
        let plane = match plane.as_str().filter(|p| p.starts_with(SUB_FEATURE)).map(|p| p[SUB_FEATURE.len()..].to_string()) {
            Some(sub) if self.sub_params.contains_key(&sub) => {
                let at = self.frames.get(&oid).and_then(|[o, x, y]| {
                    let z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
                    connector_at_frame(&json!({ "origin_mm": o.map(|c| c * 1000.0), "x": x, "z": z }))
                });
                if let Some(at) = at {
                    problems.push("its plane, an in-feature mate connector, taken at live's frame".into());
                    self.sub_params.insert(sub, at);
                }
                plane
            }
            Some(_) => match self.plane_at_frame(&oid) {
                Some(p) => {
                    problems.push("its plane, an in-feature mate connector, taken as a plane on live's frame".into());
                    Value::from(p)
                }
                None => return Err("its plane: an in-feature mate connector, and no plane of ours on live's frame".into()),
            },
            None => plane,
        };
        // A face off live's sketch frame (an id whose newest earlier line named another entity: asm-bjr-config 5d8bc1's
        // Sketch 40 on RfCS, Hole 2's bore at live's line 95 and Extrude 16's end cap at the sketch): ours on the frame.
        let plane = match plane.as_str().filter(|p| p.starts_with("face:") && !from_flat).map(str::to_string) {
            Some(face) => match self.faces_on_frame(&oid, 200) {
                Some(on) if !on.is_empty() && !on.contains(&face) => Value::from(on[0].clone()),
                _ => plane,
            },
            None => plane,
        };
        // A mate connector made in the Sketch plane field (c2-hgr-riser-weldment's Bottom).
        let mut plane = plane;
        self.place_sub_features(&mut plane);
        let mut args = json!({ "plane": plane });
        if let Some(n) = f["name"].as_str().filter(|n| !n.starts_with('#')) {
            args["name"] = json!(n);
        }
        let made = self.call_as(f["featureId"].as_str(), "sketch_create", args)?;
        let id = made["sketch"].as_str().ok_or("sketch_create gave no id")?.to_string();
        let frame = self.frames.get(&oid).copied();
        if let (Some(o), Some(x), Some(y)) = (f3(&made["frame"]["origin"]), f3(&made["frame"]["x"]), f3(&made["frame"]["y"])) {
            self.our_frames.insert(oid.clone(), [o.map(|c| c * 1e-3), x, y]);
        }
        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
            eprintln!("TRACE sketch {:?} plane {plane} ours {} live {frame:?}", f["name"], made["frame"]);
        }
        // A direction in Onshape's sketch (x, y) → ours ([x, y] mm): through
        // the model, onto our sketch's axes.
        let our_axes = (f3(&made["frame"]["x"]), f3(&made["frame"]["y"]));
        let along = |u: f64, v: f64| -> Value {
            let (a, b) = match (frame, our_axes) {
                (Some([_, x, y]), (Some(ox), Some(oy))) => {
                    let w: [f64; 3] = std::array::from_fn(|i| u * x[i] + v * y[i]);
                    ((0..3).map(|i| w[i] * ox[i]).sum::<f64>(), (0..3).map(|i| w[i] * oy[i]).sum::<f64>())
                }
                _ => (u, v),
            };
            json!([format!("{} mm", a * 1000.0), format!("{} mm", b * 1000.0)])
        };
        // Sketch (x, y) in metres → a sketch_draw point: model mm through
        // Onshape's frame when known, else our frame's mm.
        let at = |u: f64, v: f64| match frame {
            Some([o, x, y]) => mm([o[0] + u * x[0] + v * y[0], o[1] + u * x[1] + v * y[1], o[2] + u * x[2] + v * y[2]]),
            None => json!([format!("{} mm", u * 1000.0), format!("{} mm", v * 1000.0)]),
        };
        let mut shapes = Vec::new();
        let mut local = Vec::new();
        // Onshape's start and end of each curve (sketch metres): ours may
        // run the other way (an arc is counter-clockwise).
        let mut ends: Vec<Option<[[f64; 2]; 2]>> = Vec::new();
        let mut texts: Vec<Value> = Vec::new();
        // Live's Use (PROJECTED): the entity's model geometry, used after the drawing as live's sketch uses it.
        for c in f["constraints"].as_array().into_iter().flatten().filter(|c| c["constraintType"] == "SILHOUETTED") {
            if let Some(l) = c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "localCurve").and_then(|p| p["value"].as_str()) {
                self.silhouettes.insert((oid.clone(), l.to_string()));
            }
        }
        let live_warns = self.live_states[oid.as_str()]["featureStatus"] == "WARNING";
        let projected: HashMap<String, (String, Value)> = f["constraints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| matches!(c["constraintType"].as_str(), Some("PROJECTED" | "SILHOUETTED" | "INTERSECTED")))
            // Not a Use whose model geometry live's sketch no longer finds (its query empty, the sketch WARNING): drawn
            // where it is stored and pinned to nothing (`constraints`), as live's (asm-welding-config 9c7704's Sketch 8).
            .filter(|c| !(live_warns && c["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "externalSecond" && p["queries"].as_array().is_some_and(|qs| !qs.is_empty() && qs.iter().all(empty_live_query)))))
            .filter_map(|c| {
                // (A silhouette: its curve and the curved face it outlines.)
                let params = c["parameters"].as_array()?;
                let local = params.iter().find(|p| p["parameterId"] == "localFirst" || p["parameterId"] == "localCurve")?["value"].as_str()?.to_string();
                let external = params.iter().find(|p| p["parameterId"] == "externalSecond" || p["parameterId"] == "externalFace")?.clone();
                Some((local, (c["entityId"].as_str().unwrap_or("").to_string(), external)))
            })
            .collect();
        // Live's Intersections (a face's crossing with the sketch plane, made by our Intersection tool).
        let intersected: std::collections::HashSet<String> = f["constraints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["constraintType"] == "INTERSECTED")
            .filter_map(|c| c["parameters"].as_array()?.iter().find(|p| p["parameterId"] == "localCurve")?["value"].as_str().map(str::to_string))
            .collect();
        let mut uses: Vec<Use> = Vec::new();
        let mut unnamed_uses: Vec<Use> = Vec::new();
        // Where live's solve put them (`sketches` geomEntities): stored geometry can lag its variables
        // (cf-parameter-pattern).
        let mut entities: Vec<Value> = f["entities"].as_array().into_iter().flatten().map(|e| self.solved_entity(&oid, e).unwrap_or_else(|| e.clone())).collect();
        // Line ends live ties to curves only, never to another point: drawn apart from a point they lie on (ours
        // shared it: asm-suspension 995636's Sketch 13, a rectangle's corner on another's side at its end, its 65 mm
        // then over-defined).
        let loose = loose_ends(f);
        smooth_use_splines(&mut entities, &projected);
        for e in &entities {
            let eid = e["entityId"].as_str().unwrap_or("").to_string();
            let g = &e["geometry"];
            let construction = e["isConstruction"].as_bool() == Some(true);
            if construction {
                self.construction.insert((oid.clone(), eid.clone()));
            }
            let gt = g["btType"].as_str().unwrap_or("");
            let num = |k: &str| g[k].as_f64().unwrap_or(0.0);
            // Text: placed after the curves (sketch_text).
            if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchTextEntity")) {
                texts.push(e.clone());
                continue;
            }
            // A line of zero length (a sketch fillet consumed it): there, keeping its direction (Onshape's, turned into
            // our frame before drawing); its ends one point (asm-infento-subs' wheel sketches, c2-fan-blade-sweep's
            // Sketch 2 and 5: their Parallel, Tangent and point-on-line hold on its direction).
            if gt.starts_with("BTCurveGeometryLine") && (e["endParam"].as_f64().unwrap_or(0.0) - e["startParam"].as_f64().unwrap_or(0.0)).abs() < 1e-9 {
                let t = e["startParam"].as_f64().unwrap_or(0.0);
                let q = at(num("pntX") + t * num("dirX"), num("pntY") + t * num("dirY"));
                shapes.push(json!({ "tool": "line", "points": [q, q], "direction": [num("dirX"), num("dirY")], "construction": construction }));
                local.push(eid);
                ends.push(None);
                continue;
            }
            let shape = match gt.split('-').next().unwrap_or("") {
                "BTCurveGeometryLine" => {
                    let (t0, t1) = (e["startParam"].as_f64().unwrap_or(0.0), e["endParam"].as_f64().unwrap_or(0.0));
                    let (px, py, dx, dy) = (num("pntX"), num("pntY"), num("dirX"), num("dirY"));
                    let apart: Vec<usize> = ["start", "end"].iter().enumerate().filter(|(_, k)| loose.contains(&format!("{eid}.{k}"))).map(|(i, _)| i).collect();
                    let mut shape = json!({ "tool": "line", "points": [at(px + t0 * dx, py + t0 * dy), at(px + t1 * dx, py + t1 * dy)], "construction": construction });
                    if !apart.is_empty() {
                        shape["apart"] = json!(apart);
                    }
                    Some(shape)
                }
                "BTCurveGeometryCircle" => {
                    let (cx, cy, r, xd, yd) = (num("xCenter"), num("yCenter"), num("radius"), num("xDir"), num("yDir"));
                    self.circles.insert((oid.clone(), eid.clone()), ([cx, cy], r));
                    let full = e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchCurve-")) || e["startParam"].is_null();
                    let mut shape = if full {
                        json!({ "tool": "circle", "points": [at(cx, cy), at(cx + r * xd, cy + r * yd)], "construction": construction })
                    } else {
                        // Arc parameters are angles from xDir, clockwise when flagged.
                        let sense = if g["clockwise"].as_bool() == Some(true) { -1.0 } else { 1.0 };
                        let pt = |t: f64| {
                            let a = sense * t;
                            let (c, s) = (a.cos(), a.sin());
                            at(cx + r * (c * xd - s * yd), cy + r * (c * yd + s * xd))
                        };
                        let (t0, t1) = arc_span(e).unwrap_or((0.0, 0.0));
                        json!({ "tool": "three_point_arc", "points": [pt(t0), pt(t1), pt((t0 + t1) / 2.0)], "construction": construction })
                    };
                    // Stored clockwise (a mirror copy, a centre-point arc swept clockwise): its edges run so.
                    if g["clockwise"].as_bool() == Some(true) {
                        shape["clockwise"] = json!(true);
                    }
                    Some(shape)
                }
                "BTCurveGeometryEllipse" => {
                    let (cx, cy, a, b, xd, yd) = (num("xCenter"), num("yCenter"), g["majorRadius"].as_f64().or(g["radius"].as_f64()).unwrap_or(0.0), num("minorRadius"), num("xDir"), num("yDir"));
                    self.ellipses.insert((oid.clone(), eid.clone()), [cx, cy, xd, yd, a, b]);
                    let sense = if g["clockwise"].as_bool() == Some(true) { -1.0 } else { 1.0 };
                    let pt = |t: f64| {
                        let (c, s) = (t.cos(), sense * t.sin());
                        at(cx + a * c * xd - b * s * yd, cy + a * c * yd + b * s * xd)
                    };
                    match (e["startParam"].as_f64(), e["endParam"].as_f64()) {
                        (Some(t0), Some(t1)) if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchCurveSegment")) => {
                            let (t0, t1) = if sense < 0.0 { (t1, t0) } else { (t0, t1) };
                            // The start's click at b across the major axis, on the ray of its angle on the ellipse; the minor
                            // radius given beside it (a start near the axis' end would set it too roughly).
                            // (A start on the major axis can't be clicked so, its minor radius 0 there: a start 1e-7 rad
                            // along the arc, which its constraints then close up; c2-surf-intro-examples' half ellipse
                            // w1thr3UhX11c from 0 to π.)
                            let t0 = if t0.sin().abs() < 1e-6 { t0 + 1e-7 * if t1 > t0 { 1.0 } else { -1.0 } } else { t0 };
                            let (c0, s0) = (t0.cos(), sense * t0.sin());
                            let (k, m) = (a * c0 / s0.abs(), b * s0.signum());
                            let third = json!(at(cx + k * xd - m * yd, cy + k * yd + m * xd));
                            Some(json!({ "tool": "elliptical_arc", "points": [at(cx, cy), pt(0.0), third, pt(t1)], "minor_radius": format!("{} mm", b * 1000.0), "construction": construction }))
                        }
                        _ => Some(json!({ "tool": "ellipse", "points": [at(cx, cy), pt(0.0), pt(std::f64::consts::FRAC_PI_2)], "construction": construction })),
                    }
                }
                // Onshape's points are start, control, end; ours are clicked start, end, control. Its rho: the RHO
                // constraint (`constraints`) sets the Rho dimension our conic gets.
                "BTCurveGeometryConic" => {
                    let p: Vec<f64> = g["points"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
                    (p.len() == 6).then(|| json!({ "tool": "conic", "points": [at(p[0], p[1]), at(p[4], p[5]), at(p[2], p[3])], "construction": construction }))
                }
                "BTCurveGeometryInterpolatedSpline" => {
                    let flat: Vec<f64> = g["interpolationPoints"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
                    let derivs = ["startDerivativeX", "startDerivativeY", "endDerivativeX", "endDerivativeY"].iter().any(|k| num(k).abs() > 1e-12);
                    // Periodic (closed): drawn as the Spline tool closes one, its first point clicked again.
                    let periodic = g["isPeriodic"].as_bool() == Some(true);
                    let closing = if periodic { flat.get(..2).unwrap_or_default().to_vec() } else { Vec::new() };
                    (flat.len() >= 4).then(|| {
                        let mut s = json!({ "tool": "spline", "points": flat.chunks(2).chain(closing.chunks(2)).map(|c| at(c[0], c[1])).collect::<Vec<_>>(), "construction": construction });
                        // Onshape's end derivatives (its handles).
                        if derivs && !periodic {
                            s["start_derivative"] = along(num("startDerivativeX"), num("startDerivativeY"));
                            s["end_derivative"] = along(num("endDerivativeX"), num("endDerivativeY"));
                        }
                        s
                    })
                }
                // A stored B-spline (a Use's, an offset's: BTCurveGeometrySpline; a control-point spline): its poles,
                // degree, knots and weights.
                "BTCurveGeometryControlPointSpline" | "BTCurveGeometrySpline" => {
                    let flat: Vec<f64> = g["controlPoints"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
                    let n = flat.len() / 2;
                    let nums = |k: &str| g[k].as_array().map(|l| l.iter().filter_map(Value::as_f64).collect::<Vec<f64>>());
                    let mut shape = json!({ "tool": "bezier", "points": flat.chunks(2).map(|c| at(c[0], c[1])).collect::<Vec<_>>(), "construction": construction });
                    let degree = g["degree"].as_u64().unwrap_or(0) as usize;
                    let knots = nums("knots").filter(|k| k.len() == n + degree + 1);
                    if g["isPeriodic"].as_bool() == Some(true) || n < 2 || degree == 0 {
                        None
                    } else if let Some(knots) = knots {
                        shape["degree"] = json!(degree);
                        shape["knots"] = json!(knots);
                        if g["isRational"].as_bool() == Some(true) {
                            shape["weights"] = json!(nums("weights").unwrap_or_default());
                        }
                        Some(shape)
                    } else {
                        (degree == n - 1 && g["isRational"].as_bool() != Some(true)).then_some(shape)
                    }
                }
                _ if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchPoint")) => Some(json!({ "tool": "point", "points": [at(e["x"].as_f64().unwrap_or(0.0), e["y"].as_f64().unwrap_or(0.0))], "construction": construction })),
                _ => None,
            };
            let poly = sampled(e);
            let end_points = poly.as_ref().filter(|p| p.len() >= 2 && !e["startParam"].is_null()).map(|p| [p[0], p[p.len() - 1]]);
            if let Some(poly) = poly {
                self.curves.insert((oid.clone(), eid.clone()), poly);
            }
            let used = shape.as_ref().and_then(|_| projected.get(&eid)).and_then(|(cid, p)| self.external_ref(k, cid, p));
            let live = projected.get(&eid).and_then(|(_, p)| p["queries"].as_array()?.first()?["deterministicIds"].as_array()?.first()?.as_str()).and_then(|id| self.refs.get(&(k, id.to_string()))).filter(|r| !r.self_made).and_then(|r| match r.kind.as_str() {
                "EDGE" => r.ends.map(|e| LiveUse::Ends(e, r.bbox)),
                "VERTEX" => r.point.map(LiveUse::Point),
                _ => None,
            });
            match shape {
                Some(s) if used.is_some() => {
                    let point = (s["tool"] == "point").then(|| [e["x"].as_f64().unwrap_or(0.0), e["y"].as_f64().unwrap_or(0.0)]);
                    uses.push(Use { intersect: intersected.contains(&eid), eid, reference: used.unwrap_or_default(), shape: s, ends: end_points, point, live });
                }
                // A Use whose model geometry isn't named: drawn after the Uses ours makes (`moved_uses`).
                Some(s) if projected.contains_key(&eid) => {
                    if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                        eprintln!("TRACE use {oid} {eid}: its model geometry not found: {}", projected.get(&eid).map(|(c, p)| format!("{c} {p}")).unwrap_or_default().chars().take(400).collect::<String>());
                    }
                    let point = (s["tool"] == "point").then(|| [e["x"].as_f64().unwrap_or(0.0), e["y"].as_f64().unwrap_or(0.0)]);
                    unnamed_uses.push(Use { intersect: intersected.contains(&eid), eid, reference: String::new(), shape: s, ends: end_points, point, live: None });
                }
                Some(s) => {
                    shapes.push(s);
                    local.push(eid);
                    ends.push(end_points);
                }
                None => problems.push(format!("sketch entity {eid}: {} not translated", if gt.is_empty() { e["btType"].as_str().unwrap_or("?") } else { gt })),
            }
        }
        // The ends of Uses whose model geometry isn't named, drawn where live's solve put them (`join_use_ends`).
        let mut use_ends: Vec<(String, [[f64; 2]; 2])> = Vec::new();
        let ours = self.call("sketch_get", json!({ "sketch": id }))?;
        let unit = per_unit(&ours["units"]);
        let v = |key: &str| -> [f64; 3] { std::array::from_fn(|i| ours["frame"][key][i].as_f64().unwrap_or(0.0)) };
        self.sketch_map = SketchMap { onshape: frame, ours: [v("origin").map(|c| c * unit), v("x"), v("y")], k: unit };
        self.stale_uses = false;
        if uses.is_empty() {
            let mut moved = Vec::new();
            let left: Vec<Use> = std::mem::take(&mut unnamed_uses).into_iter().filter_map(|u| self.use_nearest(&oid, &id, u, problems, &mut moved)).collect();
            for u in left {
                use_ends.extend(u.ends.map(|e| (u.eid.clone(), e)));
                shapes.push(u.shape);
                local.push(u.eid);
                ends.push(u.ends);
            }
        }
        // Curves first, then the free points, so each reply lists ours in
        // Onshape's order.
        let map = self.sketch_map;
        for s in shapes.iter_mut().filter(|s| s["direction"].is_array()) {
            let d = [s["direction"][0].as_f64().unwrap_or(0.0), s["direction"][1].as_f64().unwrap_or(0.0)];
            let (o, t) = (map.local([0.0, 0.0]), map.local(d));
            s["direction"] = json!([t[0] - o[0], t[1] - o[1]]);
        }
        // (Zero-length lines after the curves: an arc ending there snaps to neither of their two points, which live's
        // Coincidents name apart: c2-fan-blade-sweep's fillet arcs.)
        let pass = |s: &Value| if s["tool"] == "point" { 2 } else if s["direction"].is_array() { 1 } else { 0 };
        for k in 0..3 {
            let points = k == 2;
            let (batch, ids): (Vec<Value>, Vec<String>) = shapes.iter().zip(&local).filter(|(s, _)| pass(s) == k).map(|(s, e)| (s.clone(), e.clone())).unzip();
            let ends_of: HashMap<&String, [[f64; 2]; 2]> = local.iter().zip(&ends).filter_map(|(e, x)| Some((e, (*x)?))).collect();
            if batch.is_empty() {
                continue;
            }
            // One call for them all; if one shape fails, each on its own
            // (the others still drawn, the failing ones reported).
            let replies: Vec<(Vec<String>, Value)> = match self.call("sketch_draw", json!({ "sketch": id, "shapes": batch.clone() })) {
                Ok(r) => vec![(ids, r)],
                Err(_) => {
                    let mut out = Vec::new();
                    for (shape, eid) in batch.iter().zip(&ids) {
                        match self.call("sketch_draw", json!({ "sketch": id, "shapes": [shape] })) {
                            Ok(r) => out.push((vec![eid.clone()], r)),
                            Err(e) => problems.push(format!("sketch entity {eid}: not drawn ({e})")),
                        }
                    }
                    out
                }
            };
            for (ids, r) in &replies {
                // (Not a spline's handle arms: they come with it, not drawn for live's entities.)
                let made: Vec<&Value> = r["created"].as_array().into_iter().flatten().filter(|c| (c["type"] == "point") == points && c.get("handle_of").is_none()).collect();
                for (eid, c) in ids.iter().zip(made) {
                    self.map_drawn(&oid, eid, c, points, ends_of.get(eid).copied());
                }
            }
        }
        let mut moved: Vec<[f64; 2]> = Vec::new();
        for u in uses {
            match self.use_projected(&oid, &id, u, problems) {
                Ok(step) => moved.extend(step),
                Err(u) => unnamed_uses.push(*u),
            }
        }
        let unnamed_uses: Vec<Use> = unnamed_uses.into_iter().filter_map(|u| self.use_nearest(&oid, &id, u, problems, &mut moved)).collect();
        use_ends.extend(self.moved_uses(&oid, &id, frame.is_some(), unnamed_uses, &moved, problems));
        self.join_use_ends(&oid, &id, &use_ends, f);
        for t in &texts {
            if let Err(e) = self.sketch_text(&oid, &id, t, map) {
                problems.push(format!("sketch text {}: {e}", t["entityId"].as_str().unwrap_or("?")));
            }
        }
        self.unsnap(&oid, &id, map);
        // Constraints and dimensions keep the geometry where Onshape solved
        // it; any that move it (a solve that differs) are taken back.
        let before = self.call("sketch_get", json!({ "sketch": id }))?;
        let top = |t: &mut Self| t.ctx.doc(None).ok().and_then(|od| od.session.undo_tops().0);
        let mark = top(self);
        self.sketch_edits = 0;
        self.sketch_before = before.clone();
        self.first_move = None;
        // The sketch's own constraints and dimensions first, its Coincidents to model geometry last: live solves them
        // all at once from the stored geometry, so a shape its own constraints hold slides onto its anchor whole
        // (c2-loft-guide-curves-wave-washer's Sketch 4: each rectangle's far corner 63.5 mm off JHk; alone, the
        // corner crossed its rectangle and the dimensions rebuilt it on the anchor's other side).
        let mut missed = Default::default();
        self.constraints(k, &oid, &id, f, false, &mut missed);
        self.dimensions(k, &oid, &id, f, problems);
        self.constraints(k, &oid, &id, f, true, &mut missed);
        if !missed.is_empty() {
            problems.push(format!("constraints left to the solved geometry: {}", missed.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")));
        }
        let after = self.call("sketch_get", json!({ "sketch": id }))?;
        let moved = sketch_moved(&before, &after);
        // Kept when it gives more of live's regions (its sketch bodies file) than the stored geometry did: that was
        // stale (rack-pinion's Sketch 6: a 0 cm distance to the rack's end, stored 1 mm short of it).
        let live_regions = self.live_region_areas(&oid);
        let regions_as_live = |g: &Value| {
            let k = per_unit(&g["units"]);
            let ours: Vec<f64> = g["regions"].as_array().into_iter().flatten().filter_map(|r| r["area"].as_f64()).map(|a| a * k * k).collect();
            live_regions.iter().filter(|l| ours.iter().any(|a| (a - **l).abs() <= 1e-4 * l.max(1e-9))).count()
        };
        // Or when it brings the points to live's solved ones (sketches.json at the lines' configuration; the stored
        // geometry is the author's last solve, in a configured document another configuration's: c2-config-parts-nuts'
        // hexagon at M2, its lines at M4).
        let off = (self.off_live_points(&oid, &before), self.off_live_points(&oid, &after));
        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
            eprintln!("TRACE sketch {} off live's solved points: stored {:?}, translated {:?}", f["name"], off.0, off.1);
        }
        let closer = matches!(off, (Some(b), Some(a)) if a < b && a <= 1e-6);
        // Or when it puts every point live makes coincident with a model vertex on that vertex where live's refs have
        // it, and the stored geometry wasn't (c2-surf-workshop-cpcurves' Sketch 4: its circle stored 18.8 mm off JPg).
        // Within 10 µm when it was 0.1 mm or more off: our vertex can be a hair off live's (manualblend's JNE, 1.2 µm).
        let anchored = matches!((self.anchors_off(k, &oid, f, &before), self.anchors_off(k, &oid, f, &after)), (Some(b), Some(a)) if (b > 1e-6 && a <= 1e-6) || (b > 1e-4 && a <= 1e-5));
        // Or when a Use landed where live's model had its edge, off the stale stored entity: live's solve moves the
        // rest onto it too (c2-sm-rocker-enclosure-sm's Sketch 2: its lines 0.725 mm onto the face's edges).
        let keep = (!live_regions.is_empty() && regions_as_live(&after) > regions_as_live(&before)) || closer || anchored || self.stale_uses;
        if moved > 1e-7 && !keep {
            // Undone back to the edit before them (deleting them would leave
            // the points moved; some calls make no edit, so not by count).
            let mut undone = 0;
            while top(self) != mark && undone <= self.sketch_edits && self.call("history_undo", json!({})).is_ok_and(|u| u["undone"] == true) {
                undone += 1;
            }
            let back = self.call("sketch_get", json!({ "sketch": id })).map(|g| sketch_moved(&before, &g)).unwrap_or(f64::NAN);
            let first = self.first_move.take().unwrap_or_default();
            problems.push(format!("its constraints and dimensions moved the geometry by up to {:.6} mm (first {first}): taken back ({undone} edits undone; {:.6} mm left)", moved * 1e3, back * 1e3));
        }
        self.solved_circles(&oid, &id);
        let st = self.call("feature_list", json!({}))?;
        let row = st["features"].as_array().into_iter().flatten().find(|x| x["id"] == id).cloned().unwrap_or_default();
        Ok((id, row["status"].as_str().unwrap_or("Ok").to_string(), row["message"].as_str().map(str::to_string)))
    }

    /// The entity of `instance` (in assembly `tab`) whose implicit connector of `inference` lies at `origin` (its
    /// source's coordinates, metres), as ours places the instance now: a sketch instance's wire edge or vertex.
    fn instance_entity_at(&mut self, tab: &str, instance: &str, inference: &str, origin: [f64; 3]) -> Option<String> {
        let list = self.call("assembly_list", json!({ "tab": tab })).ok()?;
        let k = per_unit(&list["units"]);
        let occ = list["occurrences"].as_array()?.iter().find(|o| o["path"] == instance).or_else(|| list["instances"].as_array()?.iter().find(|i| i["name"] == instance))?;
        let r = occ["rotation"].as_array()?;
        let q = glam::DQuat::from_xyzw(r[0].as_f64()?, r[1].as_f64()?, r[2].as_f64()?, r[3].as_f64()?);
        let t = glam::DVec3::new(occ["translation"][0].as_f64()? * k, occ["translation"][1].as_f64()? * k, occ["translation"][2].as_f64()? * k);
        let world = q * glam::DVec3::from(origin) + t;
        let (kind, key) = connector_kind(inference);
        let found = self.call("assembly_entities", json!({ "tab": tab, "instance": instance, "kind": kind, "near": mm(world.to_array()), "limit": 20 })).ok()?;
        let ku = per_unit(&found["units"]);
        let at = |e: &Value| (0..3).map(|i| e[key][i].as_f64().map_or(f64::INFINITY, |c| (c * ku - world[i]).abs())).fold(0.0, f64::max);
        let hit = found[kind].as_array()?.iter().filter(|e| at(e) <= 1e-6).find_map(|e| e["id"].as_str().map(str::to_string));
        if hit.is_none() && std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
            let nearest = found[kind].as_array().into_iter().flatten().map(at).fold(f64::INFINITY, f64::min);
            eprintln!("TRACE sketch-at {instance} {inference}: no {kind} at {:?} mm (nearest {:.6} mm of {})", world * 1e3, nearest * 1e3, found[kind].as_array().map_or(0, Vec::len));
        }
        hit
    }

    /// An assembly mate connector argument's Z and origin in its part's coordinates (metres), as ours places it now.
    fn connector_frame_local(&mut self, tab: &str, c: &Value) -> Option<(glam::DVec3, glam::DVec3)> {
        self.connector_frame_of(tab, c, false)
    }

    /// [`Self::connector_frame_local`]; `exact`: only the entity's own implicit connector, not one of its edges' (a
    /// face's "center" offers its circles' centres, asm-infento-subs' profile ends their corner arcs').
    fn connector_frame_of(&mut self, tab: &str, c: &Value, exact: bool) -> Option<(glam::DVec3, glam::DVec3)> {
        let instance = c["instance"].as_str()?;
        let list = self.call("assembly_list", json!({ "tab": tab })).ok()?;
        let k = per_unit(&list["units"]);
        let occ = list["occurrences"].as_array()?.iter().find(|o| o["path"] == instance).or_else(|| list["instances"].as_array()?.iter().find(|i| i["name"] == instance))?;
        let r = occ["rotation"].as_array()?;
        let q = glam::DQuat::from_xyzw(r[0].as_f64()?, r[1].as_f64()?, r[2].as_f64()?, r[3].as_f64()?);
        let v3 = |v: &Value, s: f64| Some(glam::DVec3::new(v[0].as_f64()? * s, v[1].as_f64()? * s, v[2].as_f64()? * s));
        let t = v3(&occ["translation"], k)?;
        let cands = self.call("assembly_connectors", json!({ "tab": tab, "instance": instance, "entity": c["entity"] })).ok()?;
        let kc = per_unit(&cands["units"]);
        let want = format!("implicit:{}:", c["inference"].as_str()?);
        let own = format!("{want}{}", c["entity"].as_str().unwrap_or_default());
        let x = cands["connectors"].as_array()?.iter().find(|x| x["reference"].as_str().is_some_and(|r| if exact { r == own } else { r.starts_with(&want) }))?;
        Some((q.inverse() * v3(&x["z"], 1.0)?, q.inverse() * (v3(&x["position"], kc)? - t)))
    }

    /// Sketch `oid`'s circles as ours solved them (`curves`, for later queries naming them), where a dimension made one
    /// another size about its centre: its stored geometry stale (knob-kraut's Sketch 2, stored Ø8.8, solved Ø9.1; Extrude
    /// 2's end cap edge named by it).
    fn solved_circles(&mut self, oid: &str, id: &str) {
        let Ok(g) = self.call("sketch_get", json!({ "sketch": id })) else { return };
        let map = self.sketch_map;
        let uv = |v: &Value| Some([v[0].as_f64()? * map.k, v[1].as_f64()? * map.k]);
        let ours: HashMap<&str, ([f64; 2], f64)> = g["entities"].as_array().into_iter().flatten().filter(|e| e["type"] == "circle").filter_map(|e| Some((e["id"].as_str()?, (uv(&e["center"])?, e["radius"].as_f64()? * map.k)))).collect();
        for ((o, eid), our) in &self.sketch_entities {
            let (Some(&(c, r)), Some(poly)) = (ours.get(our.as_str()).filter(|_| o == oid), self.curves.get_mut(&(o.clone(), eid.clone()))) else { continue };
            // (Through three points a third apart: a whole circle's first and last are one.)
            let Some((at, was)) = circle_through(&[poly[0], poly[poly.len() / 3], poly[2 * poly.len() / 3]]) else { continue };
            let here = map.local(at);
            if (r - was).abs() < 1e-9 || (here[0] - c[0]).hypot(here[1] - c[1]) > 1e-9 || was < 1e-12 {
                continue;
            }
            for p in poly.iter_mut() {
                *p = [at[0] + (p[0] - at[0]) * r / was, at[1] + (p[1] - at[1]) * r / was];
            }
        }
    }

    /// The areas of live's regions of sketch `oid` (its sketch bodies file), m².
    /// How far our sketch's points (`sketch_get` reply `g`) lie from live's solved ones of the same entities (its
    /// sketches.json geomEntities), the largest, in metres; None when live gives none of them.
    fn off_live_points(&self, oid: &str, g: &Value) -> Option<f64> {
        let live = self.sketch_bodies.iter().find(|s| s["featureId"] == oid)?["geomEntities"].as_array()?;
        let k = per_unit(&g["units"]);
        let ours: HashMap<&str, [f64; 2]> = g["entities"].as_array()?.iter().filter(|e| e["type"] == "point").filter_map(|e| Some((e["id"].as_str()?, [e["at"][0].as_f64()? * k, e["at"][1].as_f64()? * k]))).collect();
        let mut worst: Option<f64> = None;
        // A text by its baseline's start (c2-surf-intro-mutualtrim's Title, coincident with a model edge).
        let solved = |e: &Value| -> Option<(String, [f64; 2])> {
            let xy = |p: &Value| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?]);
            match e["entityType"].as_str()? {
                "point" => Some((e["id"].as_str()?.to_string(), xy(&e["point"])?)),
                "sketchText" => Some((format!("{}.sketch_text.baseline.start", e["id"].as_str()?), xy(&e["startPoint"])?)),
                _ => None,
            }
        };
        for (eid, p) in live.iter().filter_map(solved) {
            let Some(q) = self.sketch_entities.get(&(oid.to_string(), eid)).and_then(|o| ours.get(o.as_str())) else { continue };
            let l = self.sketch_map.local(p);
            let d = (l[0] - q[0]).hypot(l[1] - q[1]);
            worst = Some(worst.map_or(d, |w| w.max(d)));
        }
        worst
    }

    /// How far the points of sketch `oid` (`sketch_get` reply `g`) that live's COINCIDENTs put on a model vertex lie from
    /// that vertex as live's refs give it, the largest, in metres; None when there are none.
    fn anchors_off(&self, k: usize, oid: &str, f: &Value, g: &Value) -> Option<f64> {
        let u = per_unit(&g["units"]);
        let (o, x, y) = (f3(&g["frame"]["origin"])?, f3(&g["frame"]["x"])?, f3(&g["frame"]["y"])?);
        let ours: HashMap<&str, [f64; 2]> = g["entities"].as_array()?.iter().filter(|e| e["type"] == "point").filter_map(|e| Some((e["id"].as_str()?, [e["at"][0].as_f64()?, e["at"][1].as_f64()?]))).collect();
        let mut worst: Option<f64> = None;
        // (A CONCENTRIC of a circle's centre and a model vertex too: c2-surf-workshop-manualblend's Sketch 5, its profile
        // circle stored 129 mm off the path's end JNE.)
        for c in f["constraints"].as_array()?.iter().filter(|c| matches!(c["constraintType"].as_str(), Some("COINCIDENT" | "CONCENTRIC"))) {
            let params = c["parameters"].as_array().map(Vec::as_slice).unwrap_or_default();
            let local = params.iter().find(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("local"))).and_then(|p| p["value"].as_str());
            let ids = params.iter().find(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external"))).and_then(|p| p["queries"].as_array()).map(Vec::as_slice);
            let (Some(local), Some([q])) = (local, ids) else { continue };
            let Some([id]) = q["deterministicIds"].as_array().map(Vec::as_slice) else { continue };
            let Some(live) = id.as_str().and_then(|id| self.refs.get(&(k, id.to_string()))).filter(|r| r.kind == "VERTEX").and_then(|r| r.point) else { continue };
            let Some(at) = self.sketch_entities.get(&(oid.to_string(), local.to_string())).and_then(|e| ours.get(e.as_str())) else { continue };
            let p = [0, 1, 2].map(|i| (o[i] + at[0] * x[i] + at[1] * y[i]) * u);
            // (A CONCENTRIC holds the centre where the vertex projects onto the plane.)
            let d = if c["constraintType"] == "CONCENTRIC" {
                let rel = [0, 1, 2].map(|i| live[i] - p[i]);
                let along = |v: [f64; 3]| (0..3).map(|i| rel[i] * v[i]).sum::<f64>();
                (along(x).powi(2) + along(y).powi(2)).sqrt()
            } else {
                (0..3).map(|i| (p[i] - live[i]).powi(2)).sum::<f64>().sqrt()
            };
            worst = Some(worst.map_or(d, |w| w.max(d)));
        }
        // A point coincident with the centre of a circle the sketch uses from the model: live's refs have that centre
        // (c2-sm-rocker-enclosure-body's Sketch 6: a hexagon's pattern centre on its Use of JRR, stored 2.8 mm off it).
        let used_centres: HashMap<String, [f64; 3]> = f["constraints"]
            .as_array()?
            .iter()
            .filter(|c| c["constraintType"] == "PROJECTED")
            .filter_map(|c| {
                let params = c["parameters"].as_array()?;
                let local = params.iter().find(|p| p["parameterId"] == "localFirst")?["value"].as_str()?;
                let q = params.iter().find(|p| p["parameterId"] == "externalSecond")?["queries"].as_array()?.first()?;
                let [id] = q["deterministicIds"].as_array()?.as_slice() else { return None };
                let centre = self.refs.get(&(k, id.as_str()?.to_string())).filter(|r| r.kind == "EDGE")?.center?;
                Some((format!("{local}.center"), centre))
            })
            .collect();
        for c in f["constraints"].as_array()?.iter().filter(|c| c["constraintType"] == "COINCIDENT") {
            let params = c["parameters"].as_array().map(Vec::as_slice).unwrap_or_default();
            let locals: Vec<&str> = params.iter().filter(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("local"))).filter_map(|p| p["value"].as_str()).collect();
            let [a, b] = locals.as_slice() else { continue };
            let Some((point, live)) = used_centres.get(*b).map(|l| (*a, l)).or_else(|| used_centres.get(*a).map(|l| (*b, l))) else { continue };
            let Some(at) = self.sketch_entities.get(&(oid.to_string(), point.to_string())).and_then(|e| ours.get(e.as_str())) else { continue };
            let rel = [0, 1, 2].map(|i| live[i] - (o[i] + at[0] * x[i] + at[1] * y[i]) * u);
            let along = |v: [f64; 3]| (0..3).map(|i| rel[i] * v[i]).sum::<f64>();
            let d = (along(x).powi(2) + along(y).powi(2)).sqrt();
            worst = Some(worst.map_or(d, |w| w.max(d)));
        }
        // A PIERCE whose external edge (live's) ends on the sketch plane: that end is where it pierces, so how far our
        // local point or curve is from it (c2-surf-workshop-pipe's Loft profile 3: stored 2.69 mm off its guides, which
        // are live's; live re-solves it onto them).
        let normal = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        let entities = g["entities"].as_array()?;
        for c in f["constraints"].as_array()?.iter().filter(|c| c["constraintType"] == "PIERCE") {
            let params = c["parameters"].as_array().map(Vec::as_slice).unwrap_or_default();
            let local = params.iter().find(|p| p["parameterId"] == "localEntity").and_then(|p| p["value"].as_str());
            let query = params.iter().find(|p| p["parameterId"] == "externalEdge").and_then(|p| p["queries"].as_array()).map(Vec::as_slice);
            let (Some(local), Some([q])) = (local, query) else { continue };
            let Some([id]) = q["deterministicIds"].as_array().map(Vec::as_slice) else { continue };
            let Some(r) = id.as_str().and_then(|id| self.refs.get(&(k, id.to_string()))).filter(|r| r.kind == "EDGE") else { continue };
            // (Its ends, or its middle where it crosses the plane there: c2-loft-paths-guides' Sketch 3 arc JOB.)
            let crossings: Vec<[f64; 3]> = r.ends.into_iter().flatten().chain(r.point).collect();
            let Some(e) = self.sketch_entities.get(&(oid.to_string(), local.to_string())).and_then(|e| entities.iter().find(|x| x["id"] == e.as_str())) else { continue };
            for end in crossings {
                let rel = [0, 1, 2].map(|i| end[i] / u - o[i]);
                if (0..3).map(|i| rel[i] * normal[i]).sum::<f64>().abs() * u > 1e-6 {
                    continue;
                }
                let at = [(0..3).map(|i| rel[i] * x[i]).sum::<f64>(), (0..3).map(|i| rel[i] * y[i]).sum::<f64>()];
                let Some(d) = off_curve(e, at) else { continue };
                worst = Some(worst.map_or(d * u, |w| w.max(d * u)));
            }
        }
        worst
    }

    fn live_region_areas(&self, oid: &str) -> Vec<f64> {
        let mut out: Vec<f64> = self.refs.values().filter(|r| r.sketch_file && r.kind == "SKETCH_REGION" && r.sketch_of.as_deref() == Some(oid)).filter_map(|r| r.measure).collect();
        out.sort_by(f64::total_cmp);
        out.dedup();
        out
    }

    /// A text entity as the Text tool makes it: its first baseline's start,
    /// the ascent as height, the font file's family and style, mirrored as
    /// live's; turned when its baseline isn't along our x.
    fn sketch_text(&mut self, oid: &str, id: &str, t: &Value, map: SketchMap) -> Result<(), String> {
        let param = |name: &str| t["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).map(|p| p["value"].clone()).unwrap_or(Value::Null);
        let num = |k: &str| t[k].as_f64().ok_or_else(|| format!("no {k}"));
        let (x, y, dx, dy, ascent) = (num("baselineStartX")?, num("baselineStartY")?, num("baselineDirectionX")?, num("baselineDirectionY")?, num("ascent")?);
        let (start, ahead) = (map.local([x, y]), map.local([x + dx, y + dy]));
        let mm = |v: f64| format!("{} mm", v * 1e3);
        // "OpenSans-BoldItalic.ttf": family "Open Sans", bold, italic.
        let file = param("fontName").as_str().unwrap_or("").trim_end_matches(".ttf").to_string();
        let (family, style) = file.split_once('-').unwrap_or((file.as_str(), "Regular"));
        let mut name = String::new();
        for (i, c) in family.chars().enumerate() {
            if i > 0 && c.is_uppercase() && family.chars().nth(i - 1).is_some_and(char::is_lowercase) {
                name.push(' ');
            }
            name.push(c);
        }
        // The box's height is Onshape's `ascent` (0.72 of the font size);
        // without one, the height that lays the text out as wide as live's.
        // A text converted to an expression is a quantity parameter with its expression (c2-valve-config's
        // `toString(roundToPrecision(#espesor_material/mm, 0))`).
        let expression = t["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "text").and_then(|p| p["expression"].as_str()).filter(|x| !x.trim().is_empty()).map(str::to_string);
        let text = param("text").as_str().unwrap_or("").to_string();
        let font = if name.is_empty() { noshape_sketch::text::SKETCH_DEFAULT_FONT.to_string() } else { name.clone() };
        let (bold, italic) = (style.contains("Bold"), style.contains("Italic"));
        let advance = noshape_sketch::text::layout_sketch_text(&text, &font, bold, italic).width;
        let live_width = dx.hypot(dy);
        let height = if ascent > 1e-12 {
            ascent
        } else if advance > 1e-9 && live_width > 1e-9 {
            live_width / advance
        } else {
            0.0
        };
        let mut args = json!({ "sketch": id, "text": text, "corner": [mm(start[0]), mm(start[1])], "height": mm(height),
            "bold": style.contains("Bold"), "italic": style.contains("Italic"), "flip_horizontal": param("mirrorHorizontal") == true, "flip_vertical": param("mirrorVertical") == true });
        if !name.is_empty() {
            args["font"] = json!(name);
        }
        if let Some(expression) = expression {
            args["text"] = json!(expression);
            args["expression"] = json!(true);
        }
        let made = self.call("sketch_text", args)?;
        // Its box's baseline and left side by live's names (ours: bottom, right, top, left, middle; the bottom on the
        // baseline), for the constraints and dimensions on them (c2-valve-config's height of 4.5 mm, its left side's
        // midpoint). Not the right and top: their place is the text's width, which our font's advances give a hair
        // off live's (c2-hex-bookcase-derived's MIDPOINT on a right side moved it 0.0125 mm).
        // Their ends too, the start at the text's corner (c2-surf-intro-mutualtrim's Title: its baseline's start
        // coincident with edge JHV, which live solves the text onto).
        let lines: Vec<&Value> = made["created"].as_array().into_iter().flatten().filter(|c| c["type"] == "line").collect();
        if let (Some(tid), [bottom, _, _, left, ..]) = (t["entityId"].as_str(), lines.as_slice()) {
            for (side, line) in [("baseline", bottom), ("left", left)] {
                let name = format!("{tid}.sketch_text.{side}");
                if let Some(cid) = line["id"].as_str() {
                    self.sketch_entities.insert((oid.to_string(), name.clone()), cid.to_string());
                }
                let off = |key: &str| Some((line[key][0].as_f64()? * map.k - start[0]).hypot(line[key][1].as_f64()? * map.k - start[1]));
                let reversed = off("end").zip(off("start")).is_some_and(|(e, s)| e < s);
                let ends = if reversed { [("start", "end_point"), ("end", "start_point")] } else { [("start", "start_point"), ("end", "end_point")] };
                for (end, key) in ends {
                    if let Some(pid) = line[key].as_str() {
                        self.sketch_entities.insert((oid.to_string(), format!("{name}.{end}")), pid.to_string());
                    }
                }
            }
        }
        // Its middle line is live's `sketch_text.center` (c2-valve-config's Sketch 3 puts the Origin on it, the text's
        // height already held by its left side's midpoint).
        if let (Some(tid), Some(cid)) = (t["entityId"].as_str(), lines.get(4).and_then(|l| l["id"].as_str())) {
            self.sketch_entities.insert((oid.to_string(), format!("{tid}.sketch_text.center")), cid.to_string());
        }
        let angle = (ahead[1] - start[1]).atan2(ahead[0] - start[0]);
        if angle.abs() > 1e-9 {
            let created: Vec<String> = made["created"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(str::to_string)).collect();
            self.call("sketch_transform", json!({ "sketch": id, "entities": created, "rotate": format!("{angle} rad"), "center": [mm(start[0]), mm(start[1])] }))?;
        }
        Ok(())
    }

    /// Our line tool's Horizontal / Vertical inference snaps a line live
    /// solved a hair off the axis (exercise-anthony's patterned hexagon,
    /// 0.03°): those constraints go and the line's ends back to live's solve.
    fn unsnap(&mut self, oid: &str, id: &str, map: SketchMap) {
        let Ok(g) = self.call("sketch_get", json!({ "sketch": id })) else { return };
        let k = per_unit(&g["units"]);
        let live_of: HashMap<&str, &str> = self.sketch_entities.iter().filter(|((o, _), _)| o == oid).map(|((_, e), c)| (c.as_str(), e.as_str())).collect();
        let p2 = |v: &Value| Some([v[0].as_f64()?, v[1].as_f64()?]);
        let mut snapped = Vec::new();
        let mut moves = Vec::new();
        for c in g["constraints"].as_array().into_iter().flatten() {
            let axis = match c["type"].as_str() {
                Some("Horizontal") => 1,
                Some("Vertical") => 0,
                _ => continue,
            };
            let Some([line]) = c["entities"].as_array().map(Vec::as_slice) else { continue };
            let Some(eid) = line.as_str().and_then(|l| live_of.get(l)) else { continue };
            let Some(solve) = self.solved.get(&(oid.to_string(), eid.to_string())).filter(|s| s["entityType"] == "lineSegment") else { continue };
            let (Some(a), Some(b)) = (p2(&solve["startPoint"]), p2(&solve["endPoint"])) else { continue };
            let (a, b) = (map.local(a), map.local(b));
            if (b[axis] - a[axis]).abs() <= 1e-9 {
                continue;
            }
            snapped.push(c["id"].clone());
            for (end, at) in [("start", a), ("end", b)] {
                if let Some(pid) = self.sketch_entities.get(&(oid.to_string(), format!("{eid}.{end}"))) {
                    moves.push((pid.clone(), at));
                }
            }
        }
        if snapped.is_empty() || self.call("sketch_delete", json!({ "sketch": id, "constraints": snapped })).is_err() {
            return;
        }
        let Ok(g) = self.call("sketch_get", json!({ "sketch": id })) else { return };
        for (pid, at) in moves {
            let Some(now) = g["entities"].as_array().into_iter().flatten().find(|e| e["id"] == pid.as_str()).and_then(|e| p2(&e["at"])) else { continue };
            let d = [at[0] / k - now[0], at[1] / k - now[1]];
            if d[0].hypot(d[1]) * k > 1e-12 {
                let _ = self.call("sketch_transform", json!({ "sketch": id, "entities": [pid], "translate": d }));
            }
        }
    }

    /// Live's OFFSET (`localSecondOffset` the copy of `localSecond`, tied to the first pair `localMaster` /
    /// `localOffset`): the pair already drawn linked as our Offset tool links its copies.
    fn sketch_offset(&mut self, k: usize, oid: &str, id: &str, c: &Value) -> Result<(), String> {
        let param = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).cloned();
        let ours = |t: &Self, name: &str| -> Result<String, String> {
            let v = param(name).and_then(|p| p["value"].as_str().map(str::to_string)).ok_or_else(|| format!("no {name}"))?;
            t.sketch_entities.get(&(oid.to_string(), v.clone())).cloned().ok_or_else(|| format!("{v} not translated"))
        };
        // A source of live's: this sketch's curve (localMaster / localSecond), or a model edge (externalMaster /
        // externalSecond: an Offset of model edges).
        let cid = c["entityId"].as_str().unwrap_or("").to_string();
        let source_of = |t: &mut Self, local: &str, external: &str| -> Result<String, String> {
            match param(external) {
                Some(p) => t.external_ref(k, &cid, &p).ok_or_else(|| "to external geometry".to_string()),
                None => ours(t, local),
            }
        };
        let (ms, mc) = (source_of(self, "localMaster", "externalMaster")?, ours(self, "localOffset")?);
        // (A lone pair: its own master.)
        let has = |name: &str| c["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == name);
        let (source, copy) = if has("localSecond") || has("externalSecond") { (source_of(self, "localSecond", "externalSecond")?, ours(self, "localSecondOffset")?) } else { (ms.clone(), mc.clone()) };
        let mut args = json!({ "sketch": id, "source": source, "copy": copy, "master_source": ms, "master_copy": mc });
        if let Some(tab) = &self.tab {
            args["tab"] = json!(tab);
        }
        // (Past `call`: the sketches and queries read go.)
        self.sketch_cache.clear();
        self.query_cache.clear();
        crate::ops::link_sketch_offset(self.ctx, &args).map_err(|e| e.message)?;
        self.sketch_edits += 1;
        Ok(())
    }

    /// A sketch pattern (live's CIRCULAR_PATTERN: `localInstance<j>,<k>` the instance k's entity j, the seeds k = 0,
    /// about `localPivot`; LINEAR_PATTERN: `localInstance<j>,<a>,<b>` on a grid): the instances already drawn linked as
    /// our pattern tool links its copies.
    fn sketch_pattern(&mut self, oid: &str, id: &str, c: &Value) -> Result<(), String> {
        let params = c["parameters"].as_array().ok_or("no parameters")?;
        let mut cells: Vec<(Vec<usize>, String)> = Vec::new();
        for p in params {
            let Some(at) = p["parameterId"].as_str().and_then(|n| n.strip_prefix("localInstance")) else { continue };
            let idx: Vec<usize> = at.split(',').map(|x| x.parse::<usize>()).collect::<Result<_, _>>().map_err(|_| "an instance index")?;
            let v = p["value"].as_str().ok_or("an instance entity")?;
            // (An instance deleted in live: its entities' ids empty, the instance left out.)
            if v.is_empty() {
                continue;
            }
            let ours = self.sketch_entities.get(&(oid.to_string(), v.to_string())).ok_or_else(|| format!("{v} not translated"))?;
            cells.push((idx, ours.clone()));
        }
        let size = |d: usize| cells.iter().map(|(i, _)| i.get(d).copied().unwrap_or(0) + 1).max().unwrap_or(0);
        let (nj, linear) = (size(0), c["constraintType"] == "LINEAR_PATTERN");
        let entity = |i: &[usize]| cells.iter().find(|(x, _)| x == i).map(|(_, e)| json!(e));
        let mut args = json!({ "sketch": id });
        if let Some(tab) = &self.tab {
            args["tab"] = json!(tab);
        }
        if linear {
            let grid: Vec<Vec<Vec<Value>>> = (0..size(1)).map(|a| (0..size(2)).map(|b| (0..nj).filter_map(|j| entity(&[j, a, b])).collect()).collect()).collect();
            args["grid"] = json!(grid);
        } else {
            let instances: Vec<Vec<Value>> = (0..size(1)).map(|k| (0..nj).filter_map(|j| entity(&[j, k])).collect::<Vec<_>>()).filter(|g| g.len() == nj).collect();
            let pivot = params.iter().find(|p| p["parameterId"] == "localPivot").and_then(|p| p["value"].as_str()).ok_or("its pivot is model geometry")?;
            // (A circle as the pivot: its centre.)
            let center = self.sketch_entities.get(&(oid.to_string(), format!("{pivot}.center"))).or_else(|| self.sketch_entities.get(&(oid.to_string(), pivot.to_string()))).ok_or("its pivot not translated")?;
            args["circular"] = json!(instances);
            args["center"] = json!(center);
            args["full"] = json!(!params.iter().any(|p| p["parameterId"] == "openPattern" && p["value"] == true));
        }
        // (Past `call`: the sketches and queries read go.)
        self.sketch_cache.clear();
        self.query_cache.clear();
        crate::ops::link_sketch_pattern(self.ctx, &args).map_err(|e| e.message)?;
        self.sketch_edits += 1;
        // An instance is a copy of its seed in live, with no constraints of its own: the horizontal / vertical ours
        // inferred drawing it would over-define the sketch with the pattern's links (infento's Part grid: its seed's
        // 80 mm and the spacings, driving in live, came out driven).
        let instances: HashSet<&str> = cells.iter().filter(|(i, _)| i.iter().skip(1).any(|x| *x > 0)).map(|(_, e)| e.as_str()).collect();
        let g = self.call("sketch_get", json!({ "sketch": id }))?;
        let inferred: Vec<Value> = g["constraints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| matches!(c["type"].as_str(), Some("Horizontal" | "Vertical")))
            .filter(|c| c["entities"].as_array().is_some_and(|e| e.len() == 1 && e[0].as_str().is_some_and(|x| instances.contains(x))))
            .map(|c| c["id"].clone())
            .collect();
        if !inferred.is_empty() && self.call("sketch_delete", json!({ "sketch": id, "constraints": inferred })).is_ok() {
            self.sketch_edits += 1;
        }
        Ok(())
    }

    /// A BEZIER_DEGREE: our curve of that degree (a stored Bezier keeps its poles, so its degree is live's).
    fn bezier_degree(&mut self, oid: &str, id: &str, c: &Value) -> Result<(), String> {
        let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).cloned().unwrap_or(Value::Null);
        let curve = par("localFirst")["value"].as_str().and_then(|v| self.sketch_entities.get(&(oid.to_string(), v.to_string()))).cloned().ok_or("its curve not translated")?;
        let degree = par("bezierDegree");
        let want = degree["expression"].as_str().and_then(|e| e.trim().parse::<f64>().ok()).or_else(|| degree["value"].as_f64()).ok_or("no degree")?;
        let ours = self.call("sketch_get", json!({ "sketch": id }))?;
        let have = ours["entities"].as_array().into_iter().flatten().find(|e| e["id"] == curve.as_str()).and_then(|e| e["degree"].as_f64()).ok_or("its curve isn't a Bezier")?;
        if have != want {
            return Err(format!("ours is of degree {have}, live's {want}"));
        }
        Ok(())
    }

    /// A conic's RHO: our conic's Rho dimension (made with it) set to live's value.
    fn conic_rho(&mut self, oid: &str, id: &str, c: &Value) -> Result<(), String> {
        let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).cloned().unwrap_or(Value::Null);
        let conic = par("localFirst")["value"].as_str().and_then(|v| self.sketch_entities.get(&(oid.to_string(), v.to_string()))).cloned().ok_or("its conic not translated")?;
        let rho = par("rho");
        let value = rho["expression"].as_str().map(str::to_string).or_else(|| rho["value"].as_f64().map(|v| v.to_string())).ok_or("no rho")?;
        let ours = self.call("sketch_get", json!({ "sketch": id }))?;
        let dim = ours["constraints"].as_array().into_iter().flatten().find(|d| d["type"] == "Rho" && d["entities"].as_array().is_some_and(|e| e.iter().any(|x| x == conic.as_str()))).and_then(|d| d["id"].as_str().map(str::to_string)).ok_or("our conic has no Rho dimension")?;
        self.call("sketch_set_dimension", json!({ "sketch": id, "dimension": dim, "value": value }))?;
        self.sketch_edits += 1;
        Ok(())
    }

    /// The sketch's geometric constraints as ours (the geometry already
    /// satisfies them: they keep it so when variables or configurations
    /// change a dimension). Coincidences our inference merged into one point
    /// are skipped; the rest that fail or have no counterpart are counted.
    /// The sketch's constraints but its Coincidents to model geometry (`anchors` false), or only those (true).
    fn constraints(&mut self, k: usize, oid: &str, id: &str, f: &Value, anchors: bool, missed: &mut std::collections::BTreeMap<String, usize>) {
        // The curves live's Intersection made that ours made too (by Use with `intersect`).
        let sections: Vec<&str> = f["constraints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["constraintType"] == "INTERSECTED")
            .filter_map(|c| c["parameters"].as_array()?.iter().find(|p| p["parameterId"] == "localCurve")?["value"].as_str())
            .filter(|l| self.used.contains(&(oid.to_string(), l.to_string())))
            .collect();
        // Patterns first, linked while the stored geometry is still live's (copies of the seeds): a constraint before
        // them that moves the pivot leaves the instances behind (c2-sm-rocker-enclosure-body's Sketch 6 hexagon).
        let mut ordered: Vec<&Value> = f["constraints"].as_array().into_iter().flatten().collect();
        ordered.sort_by_key(|c| !matches!(c["constraintType"].as_str(), Some("CIRCULAR_PATTERN" | "LINEAR_PATTERN")));
        for c in ordered {
            let ty = c["constraintType"].as_str().unwrap_or("");
            // (One to geometry live's sketch no longer finds pins its point where it is: in order, clamp-guillem's Boceto 6.)
            let anchor = ty == "COINCIDENT"
                && c["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external")) && p["queries"].as_array().is_some_and(|q| !q.is_empty() && !q.iter().all(empty_live_query)));
            if anchor != anchors {
                continue;
            }
            // A PIERCE on an end of such a curve is the Intersection's own: the end is where the face's boundary edge
            // crosses the plane, ours there already (c2-loft-paths-guides' Sketch 5: refused on our fixed section).
            let local = c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "localEntity").and_then(|p| p["value"].as_str());
            if ty == "PIERCE" && local.and_then(|l| l.strip_suffix(".start").or_else(|| l.strip_suffix(".end"))).is_some_and(|l| sections.contains(&l)) {
                continue;
            }
            let ours = match ty {
                "COINCIDENT" => "coincident",
                "CONCENTRIC" => "concentric",
                "PARALLEL" => "parallel",
                "TANGENT" => "tangent",
                "HORIZONTAL" => "horizontal",
                "VERTICAL" => "vertical",
                "MIDPOINT" => "midpoint",
                "PERPENDICULAR" => "perpendicular",
                "EQUAL" => "equal",
                "SYMMETRIC" => "symmetric",
                "MIRROR" => "mirror",
                "FIX" => "fix",
                "NORMAL" => "normal",
                // Live's Bezier joints: equal curvature (G2) and its G3 (our Flow).
                "CURVATURE" | "EQUAL_CURVATURE" => "curvature",
                "EQUAL_CURVATURE_G3" => "flow",
                // A point at an ellipse's axis end: inferred when ours was drawn there (kept), else on the ellipse.
                "QUADRANT" => "quadrant",
                // A point where model geometry or another sketch's curve crosses the sketch plane.
                "PIERCE" => "pierce",
                // Dimensions: `dimensions`.
                "DISTANCE" | "LENGTH" | "DIAMETER" | "RADIUS" | "ANGLE" | "CENTERLINE_DIMENSION" | "MAJOR_DIAMETER" | "MINOR_DIAMETER" => continue,
                "OFFSET" => {
                    if let Err(e) = self.sketch_offset(k, oid, id, c) {
                        *missed.entry(format!("{ty} ({e})")).or_default() += 1;
                    }
                    continue;
                }
                "CIRCULAR_PATTERN" | "LINEAR_PATTERN" => {
                    if let Err(e) = self.sketch_pattern(oid, id, c) {
                        *missed.entry(format!("{ty} ({e})")).or_default() += 1;
                    }
                    continue;
                }
                // Ours made with Use (`use_projected`), else drawn where live's solve put it.
                // A used curve's ends are projected with it; an orphaned Use (no model reference in live either) is
                // drawn where it is stored, as live keeps it.
                "PROJECTED" | "SILHOUETTED" | "INTERSECTED" => {
                    let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name);
                    let local = par("localFirst").or(par("localCurve")).and_then(|p| p["value"].as_str());
                    // An orphan: no model reference in live either, or only ids naming what the sketch made itself.
                    let orphan = par("externalSecond").or(par("externalFace")).is_none_or(|p| p["queries"].as_array().is_none_or(|q| q.iter().all(|q| self.self_made(k, q))));
                    let used = |l: &str| self.used.contains(&(oid.to_string(), l.to_string()));
                    let made = local.is_some_and(|l| used(l) || l.strip_suffix(".start").or_else(|| l.strip_suffix(".end")).is_some_and(used));
                    // A Use whose model geometry live's sketch no longer finds (its query empty): one of its points to a
                    // reference that resolves to nothing, so the sketch warns as live's (asm-welding-config 9c7704's
                    // Sketch 8: "Some external references are missing.").
                    let gone = par("externalSecond").or(par("externalFace")).is_some_and(|p| p["queries"].as_array().is_some_and(|qs| !qs.is_empty() && qs.iter().all(empty_live_query)));
                    let point = local.and_then(|l| ["start", "center", "end"].iter().find_map(|e| self.sketch_entities.get(&(oid.to_string(), format!("{l}.{e}")))).or_else(|| self.sketch_entities.get(&(oid.to_string(), l.to_string())))).cloned();
                    let pinned = gone && !made && point.is_some_and(|point| {
                        let mut args = json!({ "sketch": id, "entity": point });
                        if let Some(tab) = &self.tab {
                            args["tab"] = json!(tab);
                        }
                        self.sketch_cache.clear();
                        self.query_cache.clear();
                        crate::ops::pin_to_missing_reference(self.ctx, &args).is_ok()
                    });
                    if !made && !orphan && !pinned {
                        *missed.entry(format!("{ty} (not used: its model geometry not found)")).or_default() += 1;
                    }
                    continue;
                }
                // A Bezier's degree: ours has its poles' count less one, as live's.
                "BEZIER_DEGREE" => {
                    if let Err(e) = self.bezier_degree(oid, id, c) {
                        *missed.entry(format!("{ty} ({e})")).or_default() += 1;
                    }
                    continue;
                }
                "RHO" => {
                    if let Err(e) = self.conic_rho(oid, id, c) {
                        *missed.entry(format!("{ty} ({e})")).or_default() += 1;
                    }
                    continue;
                }
                _ => {
                    *missed.entry(format!("{ty} (no counterpart)")).or_default() += 1;
                    continue;
                }
            };
            let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).and_then(|p| p["value"].as_str().map(str::to_string)).filter(|v| !v.is_empty());
            // Ours takes the mirror line last, a midpoint's point last (between
            // two points: Onshape's centre-point rectangle).
            let order: &[&str] = match ours {
                "symmetric" | "mirror" => &["localFirst", "localSecond", "localMirror"],
                "midpoint" => &["localFirst", "localEntity1", "localSecond", "localEntity2", "localMidpoint"],
                "pierce" => &["localEntity"],
                _ => &["localFirst", "localSecond"],
            };
            if self.names_only_own(k, c) {
                continue;
            }
            let mut entities: Vec<String> = Vec::new();
            let mut external = false;
            let mut unmapped = false;
            let mut linked = false;
            // Each slot local or model geometry (`externalEntity1` where `localEntity1` would be: a midpoint between
            // two model vertices, cf-sheet-metal-hem's derived Sketch 3 centring its circle), in the slots' order.
            let param = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).cloned();
            let mut placed: Vec<String> = Vec::new();
            // Model references given as co-edge queries (an edge as a face's boundary): where they are in `entities`.
            let mut co_edges: Vec<(usize, Value)> = Vec::new();
            // A Concentric between two points (an arc's centre and a line's end, learning-center-frank's Skizze 1; a
            // circle's centre and a model vertex, c2-surf-workshop-manualblend's Sketch 5): live names a circle by its
            // centre; ours takes the circle, whose centre then lies on the point.
            let points_only = ty == "CONCENTRIC" && c["parameters"].as_array().into_iter().flatten().filter(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("local"))).all(|p| p["value"].as_str().is_some_and(|v| v.contains('.')));
            for n in order {
                if let Some(v) = par(n) {
                    let v = match v.strip_suffix(".center") {
                        Some(curve) if points_only && self.sketch_entities.contains_key(&(oid.to_string(), curve.to_string())) => curve.to_string(),
                        _ => v,
                    };
                    match self.sketch_entities.get(&(oid.to_string(), v.clone())) {
                        Some(e) => entities.push(e.clone()),
                        None => {
                            if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                                eprintln!("TRACE {ty} {}: {v} not translated", c["entityId"].as_str().unwrap_or(""));
                            }
                            unmapped = true;
                        }
                    }
                    continue;
                }
                let ext = n.replacen("local", "external", 1);
                if let Some(p) = param(&ext).filter(|p| p["queries"].as_array().is_some_and(|q| !q.is_empty())) {
                    placed.push(ext);
                    match self.use_entity(oid, f, &p).or_else(|| self.external_ref(k, c["entityId"].as_str().unwrap_or(""), &p)) {
                        Some(e) => {
                            if p["queries"][0]["faceQuery"].is_object() {
                                co_edges.push((entities.len(), p.clone()));
                            }
                            entities.push(e)
                        }
                        None => external = true,
                    }
                }
            }
            for p in c["parameters"].as_array().into_iter().flatten().filter(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external") && !placed.iter().any(|x| x == n))) {
                match self.use_entity(oid, f, p).or_else(|| self.external_ref(k, c["entityId"].as_str().unwrap_or(""), p)) {
                    Some(e) => {
                        if p["queries"][0]["faceQuery"].is_object() {
                            co_edges.push((entities.len(), p.clone()));
                        }
                        entities.push(e)
                    }
                    None => external = true,
                }
            }
            // A Coincident to model geometry live names by an id alone (no query, no capture): the model vertex
            // where live solved the sketch's point, else an edge through it (c2-fan-blade-sweep's Sketch 12).
            if unmapped {
                if ty == "COINCIDENT" {
                    self.pin_external_vertex(k, oid, c);
                }
                *missed.entry(format!("{ty} (its sketch entity not translated)")).or_default() += 1;
                continue;
            }
            if external && ty == "COINCIDENT" && entities.len() == 1 {
                let local = c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("local")) && p["value"].is_string()).and_then(|p| p["value"].as_str());
                if let Some(e) = local.and_then(|l| self.model_at(oid, l)) {
                    entities.push(e);
                    external = false;
                    linked = true;
                }
            }
            if external {
                if ty == "COINCIDENT" {
                    self.pin_external_vertex(k, oid, c);
                }
                // An external reference live's sketch no longer finds (its query empty): ours to nothing too, at
                // the local point, so the sketch warns as live's. (Not a query whose parts are nested, an edge's and a
                // face's: c2-hunting-knife's Sketch 9 / 11 / 17, OK in live.)
                let gone = c["parameters"].as_array().into_iter().flatten().filter(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external"))).any(|p| {
                    p["queries"].as_array().is_some_and(|qs| !qs.is_empty() && qs.iter().all(empty_live_query))
                });
                // (A Concentric between points took the circle for its centre: the centre is the point pinned,
                // hand-drill 7ed710's Sketch 7.)
                let centre = par("localFirst").filter(|v| points_only && v.ends_with(".center")).and_then(|v| self.sketch_entities.get(&(oid.to_string(), v)).cloned());
                let mut pinned = false;
                for point in centre.iter().chain(entities.first()).filter(|_| gone) {
                    let mut args = json!({ "sketch": id, "entity": point });
                    if let Some(tab) = &self.tab {
                        args["tab"] = json!(tab);
                    }
                    self.sketch_cache.clear();
                    self.query_cache.clear();
                    if crate::ops::pin_to_missing_reference(self.ctx, &args).is_ok() {
                        pinned = true;
                        break;
                    }
                }
                if pinned {
                    continue;
                }
                *missed.entry(format!("{ty} to external geometry")).or_default() += 1;
                continue;
            }
            if matches!(ours, "coincident" | "concentric") && entities.len() == 2 && entities[0] == entities[1] {
                continue;
            }
            if ours == "quadrant" {
                let have = entities.len() == 2
                    && self.call("sketch_get", json!({ "sketch": id })).is_ok_and(|g| {
                        g["constraints"].as_array().into_iter().flatten().any(|q| q["type"] == "Quadrant" && entities.iter().all(|e| q["entities"].as_array().is_some_and(|l| l.iter().any(|x| x == e.as_str()))))
                    });
                if have {
                    continue;
                }
            }
            let ours = if ours == "quadrant" { "coincident" } else { ours };
            // A point mirrored onto itself (ours merged the pair: a point on the mirror line) lies on the line.
            let (ours, entities) = if matches!(ours, "symmetric" | "mirror") && entities.len() == 3 && entities[0] == entities[1] { ("coincident", vec![entities[0].clone(), entities[2].clone()]) } else { (ours, entities) };
            let reply = if entities.is_empty() {
                None
            } else {
                let r = self.call("sketch_constrain", json!({ "sketch": id, "constraint": ours, "entities": entities }));
                // A Concentric to a co-edge whose edge isn't round (c2-hunting-knife's Sketch 17: a near-circle
                // spline on a cylinder about the sketch's normal): with the face, whose outline is the circle.
                let r = match r {
                    Err(_) if ty == "CONCENTRIC" && !co_edges.is_empty() => {
                        let mut with_faces = entities.clone();
                        for (i, p) in &co_edges {
                            if let Some(f) = self.external_face_ref(k, c["entityId"].as_str().unwrap_or(""), p) {
                                with_faces[*i] = f;
                            }
                        }
                        self.call("sketch_constrain", json!({ "sketch": id, "constraint": ours, "entities": with_faces }))
                    }
                    // Two points and no circle (asm-infento-subs 1dc32b's Sketch 4, two lines' ends; its Part grid, the origin
                    // and one): they lie on each other.
                    Err(_) if points_only && (param("externalFirst").or(param("externalSecond")).is_none() || entities.iter().any(|e| e == "origin")) => self.call("sketch_constrain", json!({ "sketch": id, "constraint": "coincident", "entities": entities })),
                    r => r,
                };
                if let Err(e) = &r
                    && std::env::var_os("NOSHAPE_PARITY_TRACE").is_some()
                {
                    eprintln!("TRACE {ty} {} rejected: {entities:?}: {e}", c["entityId"].as_str().unwrap_or(""));
                }
                r.ok()
            };
            // One on model geometry that over-defines the sketch: taken back (c2-hex-bookcase-derived's clip, linked
            // by where live solved it: a polygon's corners on a mesh's nodes, a hair off live's; exercise-chino's
            // Sketch 3: a slot's line with both ends on a model line, which live keeps without a conflict).
            let to_model = c["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external")));
            if (linked || to_model) && reply.as_ref().is_some_and(|r| r["status"].as_str().is_some_and(|t| t.starts_with("over defined"))) {
                if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                    let g = self.call("sketch_get", json!({ "sketch": id })).unwrap_or_default();
                    let kinds: Vec<String> = g["constraints"].as_array().into_iter().flatten().map(|c| format!("{} {}", c["type"].as_str().unwrap_or("?"), c["entities"])).collect();
                    eprintln!("TRACE {ty} {} taken back (over defined): ours now {kinds:?}", c["entityId"].as_str().unwrap_or(""));
                }
                let _ = self.call("history_undo", json!({}));
                *missed.entry(format!("{ty} to external geometry")).or_default() += 1;
                continue;
            }
            let made = reply.is_some();
            self.sketch_edits += usize::from(made);
            if made {
                self.check_moved(id, || format!("{ty} on {}", c["parameters"].as_array().into_iter().flatten().filter_map(|p| p["value"].as_str()).collect::<Vec<_>>().join(", ")));
            }
            if !made {
                *missed.entry(format!("{ty} rejected")).or_default() += 1;
            }
        }
    }

    /// A constraint's or dimension's model geometry (`external…`): the
    /// Origin, or the one entity of ours its query maps to (the sketch takes
    /// it in as Use would).
    fn external_ref(&mut self, k: usize, cid: &str, p: &Value) -> Option<String> {
        let queries: Vec<Value> = p["queries"].as_array().cloned().unwrap_or_default();
        let text: String = queries.iter().filter_map(|q| q["queryString"].as_str()).collect();
        // The Origin: its deterministic id is "IB".
        let origin = queries.iter().any(|q| q["deterministicIds"].as_array().is_some_and(|ids| ids.len() == 1 && ids[0] == "IB"));
        if origin || text.contains("Origin") || text.contains("originOp") {
            return Some("origin".into());
        }
        let [q] = queries.as_slice() else { return None };
        // A co-edge query (an edge as one face's boundary): the edge.
        let co_edge = q["edgeQuery"].is_object();
        let q = if co_edge { &q["edgeQuery"] } else { q };
        let mut r = self.query(k, q);
        // No ids in live's fetch and none of ours by its text: the ids live's refs lines give the constraint's parameter.
        let name = p["parameterId"].as_str().unwrap_or("");
        let key = if co_edge { format!("{name}.edgeQuery") } else { name.to_string() };
        if !matches!(&r, Ok(ids) if ids.len() == 1)
            && q["deterministicIds"].as_array().is_none_or(Vec::is_empty)
            && let [id] = self.refs.iter().filter(|((j, _), l)| *j == k && l.constraints.iter().any(|(c, n)| c == cid && *n == key)).map(|((_, id), _)| id.clone()).collect::<Vec<_>>().as_slice()
        {
            r = self.query(k, &json!({ "btType": q["btType"], "deterministicIds": [id] }));
        }
        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() && !matches!(&r, Ok(ids) if ids.len() == 1) {
            eprintln!("TRACE external {}: {:?}", p["parameterId"].as_str().unwrap_or(""), r.as_ref().map(|ids| ids.len()));
        }
        match r {
            Ok(ids) if ids.len() == 1 => ids.into_iter().next(),
            _ => None,
        }
    }

    /// Our entity for a Use of sketch `f` naming the same model entity as external parameter `p` (live's ids alone): a
    /// Coincident to a vertex the sketch also Uses (c2-hex-bookcase-derived's clip, its imported part's corners).
    fn use_entity(&self, oid: &str, f: &Value, p: &Value) -> Option<String> {
        let ids = |p: &Value| match p["queries"].as_array().map(Vec::as_slice) {
            Some([q]) if q["queryString"].as_str().is_none_or(str::is_empty) => q["deterministicIds"].as_array().filter(|a| a.len() == 1).cloned(),
            _ => None,
        };
        let want = ids(p)?;
        let param = |c: &Value, n: &str| c["parameters"].as_array().into_iter().flatten().find(|q| q["parameterId"] == n).cloned();
        let used = f["constraints"].as_array()?.iter().find(|c| c["constraintType"] == "PROJECTED" && param(c, "externalSecond").and_then(|q| ids(&q)).is_some_and(|i| i == want))?;
        let eid = param(used, "localFirst")?["value"].as_str()?.to_string();
        self.sketch_entities.get(&(oid.to_string(), eid)).cloned()
    }

    /// Constraint or dimension `c`'s model references name only what its sketch made itself (exercise-chino's Sketch 3
    /// MIDPOINT, c2-extension-spring's Spring 2 DISTANCE to IH): live's reference is gone, the geometry stays where it
    /// was solved, as ours.
    fn names_only_own(&self, k: usize, c: &Value) -> bool {
        let models: Vec<&Value> = c["parameters"].as_array().into_iter().flatten().filter(|p| p["parameterId"].as_str().is_some_and(|n| n.starts_with("external"))).collect();
        !models.is_empty() && models.iter().all(|p| p["queries"].as_array().is_some_and(|qs| !qs.is_empty() && qs.iter().all(|q| self.self_made(k, q) || self.names_gone(q))))
    }

    /// A query that names only what a feature no longer in the document made (live's `DUMMY` query of its operation:
    /// c2-hunting-knife's Sketch 10 dimension to FTYadrak9FEMPiG's point, a feature since deleted): live's reference is
    /// gone. (Not the default planes' and the Origin's dummy queries.)
    fn names_gone(&self, q: &Value) -> bool {
        if q["deterministicIds"].as_array().is_some_and(|ids| !ids.is_empty()) {
            return false;
        }
        let strings = packed_strings_of(q["queryString"].as_str().unwrap_or(""));
        let ops: Vec<&str> = strings.iter().filter_map(|s| s.split_once('.').filter(|(_, op)| op.ends_with("Op")).map(|(f, _)| f)).collect();
        strings.iter().any(|s| s == "DUMMY")
            && !ops.is_empty()
            && ops.iter().all(|f| !["Origin", "Top", "Front", "Right"].contains(f) && !self.features.iter().any(|x| x["featureId"].as_str().is_some_and(|id| id == *f || id.split('_').next() == Some(*f))))
    }

    /// Live's query names only what sketch feature `k` made itself: its deterministic ids, by live's refs.
    fn self_made(&self, k: usize, q: &Value) -> bool {
        q["deterministicIds"].as_array().is_some_and(|ids| !ids.is_empty() && ids.iter().all(|id| id.as_str().is_some_and(|id| self.refs.get(&(k, id.to_string())).is_some_and(|r| r.self_made))))
    }

    /// A co-edge model reference's face (`faceQuery`), as [`Self::external_ref`] takes its edge.
    fn external_face_ref(&mut self, k: usize, cid: &str, p: &Value) -> Option<String> {
        let q = p["queries"].as_array().and_then(|q| q.first())?["faceQuery"].clone();
        let name = p["parameterId"].as_str().unwrap_or("");
        let mut r = self.query(k, &q);
        if !matches!(&r, Ok(ids) if ids.len() == 1)
            && let [id] = self.refs.iter().filter(|((j, _), l)| *j == k && l.constraints.iter().any(|(c, n)| c == cid && *n == format!("{name}.faceQuery"))).map(|((_, id), _)| id.clone()).collect::<Vec<_>>().as_slice()
        {
            r = self.query(k, &json!({ "btType": q["btType"], "deterministicIds": [id] }));
        }
        match r {
            Ok(ids) if ids.len() == 1 => ids.into_iter().next(),
            _ => None,
        }
    }

    /// Our model vertex where live solved sketch `oid`'s point `local`, else a line or circle edge through it (to
    /// 1e-4 mm).
    fn model_at(&mut self, oid: &str, local: &str) -> Option<String> {
        let &[o, x, y] = self.frames.get(oid)?;
        let g = self.solved.get(&(oid.to_string(), local.to_string()))?;
        let (u, v) = (g["point"][0].as_f64()?, g["point"][1].as_f64()?);
        let p: [f64; 3] = std::array::from_fn(|i| (o[i] + u * x[i] + v * y[i]) * 1000.0);
        let near = |q: &Value| f3(q).is_some_and(|q| (0..3).map(|i| (q[i] - p[i]).powi(2)).sum::<f64>().sqrt() < 1e-4);
        let reply = self.call("query_entities", json!({ "kind": "vertices", "near": mm(p.map(|c| c / 1000.0)), "limit": 1 })).ok()?;
        if let Some(id) = reply["vertices"].as_array().into_iter().flatten().find(|e| near(&e["position"])).and_then(|e| e["id"].as_str()) {
            return Some(id.to_string());
        }
        let reply = self.call("query_entities", json!({ "kind": "edges", "near": mm(p.map(|c| c / 1000.0)), "limit": 4 })).ok()?;
        let sub = |a: [f64; 3], b: [f64; 3]| -> [f64; 3] { std::array::from_fn(|i| a[i] - b[i]) };
        let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
        let through = |e: &Value| -> bool {
            let (Some(a), Some(b)) = (f3(&e["start"]), f3(&e["end"])) else { return false };
            match (e["curve"].as_str(), f3(&e["center"])) {
                (Some("line"), _) => {
                    let (d, w) = (sub(b, a), sub(p, a));
                    let t = dot(w, d) / dot(d, d).max(1e-30);
                    (-1e-9..=1.0 + 1e-9).contains(&t) && dot(sub(w, d.map(|c| c * t)), sub(w, d.map(|c| c * t))).sqrt() < 1e-4
                }
                (Some("circle"), Some(c)) => {
                    let r = dot(sub(a, c), sub(a, c)).sqrt();
                    let m = f3(&e["midpoint"]).unwrap_or(a);
                    // In the circle's plane: the normal from two radii.
                    let (r1, r2) = (sub(a, c), sub(m, c));
                    let n = [r1[1] * r2[2] - r1[2] * r2[1], r1[2] * r2[0] - r1[0] * r2[2], r1[0] * r2[1] - r1[1] * r2[0]];
                    let nl = dot(n, n).sqrt();
                    let off = if nl > 1e-12 { dot(sub(p, c), n) / nl } else { 0.0 };
                    (dot(sub(p, c), sub(p, c)).sqrt() - r).abs() < 1e-4 && off.abs() < 1e-4
                }
                _ => false,
            }
        };
        let found: Vec<&Value> = reply["edges"].as_array().into_iter().flatten().filter(|e| through(e)).collect();
        // One edge only: at a corner two run through the point, and which live meant isn't known.
        match found.as_slice() {
            [e] => e["id"].as_str().map(str::to_string),
            _ => None,
        }
    }

    /// A vertex live gives no geometry for (a sketch's point in ids-only
    /// lines), placed where sketch `oid` makes one of its points coincident
    /// with it (live's solve), for later queries naming it.
    fn pin_external_vertex(&mut self, k: usize, oid: &str, c: &Value) {
        let params = c["parameters"].as_array().into_iter().flatten();
        let mut local = None;
        let mut id = None;
        for p in params {
            let n = p["parameterId"].as_str().unwrap_or("");
            if n.starts_with("local") {
                local = p["value"].as_str().filter(|v| !v.is_empty());
            } else if n.starts_with("external")
                && let [q] = p["queries"].as_array().map(Vec::as_slice).unwrap_or_default()
                && let Some([one]) = q["deterministicIds"].as_array().map(Vec::as_slice)
            {
                id = one.as_str();
            }
        }
        let (Some(local), Some(id)) = (local, id) else { return };
        if self.refs.keys().any(|(_, i)| i == id) {
            return;
        }
        let Some(&[o, x, y]) = self.frames.get(oid) else { return };
        let Some([u, v]) = self.solved.get(&(oid.to_string(), local.to_string())).and_then(|g| Some([g["point"][0].as_f64()?, g["point"][1].as_f64()?])) else { return };
        let at = [0, 1, 2].map(|i| o[i] + u * x[i] + v * y[i]);
        self.refs.insert((k, id.to_string()), LiveRef { kind: "VERTEX".into(), point: Some(at), ..Default::default() });
    }

    /// Where an angle dimension's label goes (ours, metres) so it measures
    /// the quadrant Onshape's does: the one whose angle is the value, or
    /// else the one Onshape's label is in (`labelAngle` from the vertex,
    /// behind it when `labelDistance` is negative).
    fn angle_label(&self, k: usize, oid: &str, c: &Value, value: Option<&str>) -> Option<[f64; 2]> {
        let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name);
        let line = |name: &str| -> Option<([f64; 2], [f64; 2])> {
            if par(name).is_none() {
                return self.live_line(k, oid, c["entityId"].as_str()?, &name.replace("local", "external"));
            }
            let p = self.curves.get(&(oid.to_string(), par(name)?["value"].as_str()?.to_string()))?;
            let (a, b) = (p.first()?, p.last()?);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            (l > 1e-12).then(|| ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [(b[0] - a[0]) / l, (b[1] - a[1]) / l]))
        };
        let ((pa, da), (pb, db)) = (line("localFirst")?, line("localSecond")?);
        let den = da[0] * db[1] - da[1] * db[0];
        if den.abs() < 1e-9 {
            return None;
        }
        let t = ((pb[0] - pa[0]) * db[1] - (pb[1] - pa[1]) * db[0]) / den;
        let x = [pa[0] + t * da[0], pa[1] + t * da[1]];
        let between = (da[0] * db[0] + da[1] * db[1]).clamp(-1.0, 1.0).acos();
        let prefs = noshape_units::UnitPrefs::default();
        let want = value.and_then(|v| noshape_units::evaluate_as(v, noshape_units::Dim::ANGLE, &prefs, &noshape_units::EmptyScope).ok()).map(|q| q.value.abs());
        let num = |name: &str| par(name).and_then(|p| p["expression"].as_str()).and_then(|e| e.split('*').next()?.trim().parse::<f64>().ok());
        // The sector between da and `end`, or the one across from it when both lines are there: behind both, ours measures
        // the reflex.
        let sector = |end: [f64; 2]| {
            let behind = |p: [f64; 2], d: [f64; 2]| (p[0] - x[0]) * d[0] + (p[1] - x[1]) * d[1] < 0.0;
            let side = if behind(pa, da) && behind(pb, end) { -1.0 } else { 1.0 };
            [side * (da[0] + end[0]), side * (da[1] + end[1])]
        };
        let dir = match want {
            // Between da and db the angle is `between`; between da and −db its supplement.
            Some(w) if (w - between).abs() < 1e-6 => sector(db),
            Some(w) if (w - (std::f64::consts::PI - between)).abs() < 1e-6 => sector([-db[0], -db[1]]),
            _ => {
                let (a, d) = (num("labelAngle")?, num("labelDistance")?);
                [d * a.cos(), d * a.sin()]
            }
        };
        let n = dir[0].hypot(dir[1]);
        if n < 1e-12 {
            return None;
        }
        Some(self.sketch_map.local([x[0] + 0.01 * dir[0] / n, x[1] + 0.01 * dir[1] / n]))
    }

    /// The straight model edge live evaluated constraint `cid`'s parameter to, in sketch `oid`'s plane: a point on it
    /// and its direction.
    fn live_line(&self, k: usize, oid: &str, cid: &str, name: &str) -> Option<([f64; 2], [f64; 2])> {
        let [o, x, y] = *self.frames.get(oid).or_else(|| self.our_frames.get(oid))?;
        let r = self.refs.iter().find(|((j, _), l)| *j == k && l.constraints.iter().any(|(c, n)| c == cid && n == name))?.1;
        let (p, d) = (r.point?, r.direction?);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let q = [0, 1, 2].map(|i| p[i] - o[i]);
        let flat = [dot(d, x), dot(d, y)];
        ((flat[0].hypot(flat[1]) - 1.0).abs() < 1e-9).then(|| ([dot(q, x), dot(q, y)], flat))
    }

    /// A distance to a circle or arc measures to its centre, its near side
    /// or its far side: the one whose length is the value Onshape solved
    /// (its `halfSpace` sides aren't read).
    fn circle_mode(&self, oid: &str, c: &Value, value: Option<&str>, external: Option<([f64; 2], f64)>) -> Option<&'static str> {
        let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).and_then(|p| p["value"].as_str()).map(str::to_string);
        let want = noshape_units::evaluate_as(value?, noshape_units::Dim::LENGTH, &noshape_units::UnitPrefs::default(), &noshape_units::EmptyScope).ok()?.value;
        enum G {
            Point([f64; 2], f64),
            Line([f64; 2], [f64; 2]),
        }
        let geom = |e: String| -> Option<G> {
            if let Some((c, r)) = self.circles.get(&(oid.to_string(), e.clone())) {
                return Some(G::Point(*c, *r));
            }
            if let Some(p) = self.curves.get(&(oid.to_string(), e.clone())) {
                return Some(G::Line(*p.first()?, *p.last()?));
            }
            let (base, end) = e.rsplit_once('.')?;
            let key = (oid.to_string(), base.to_string());
            match end {
                "center" => self.circles.get(&key).map(|(c, _)| G::Point(*c, 0.0)),
                "start" => self.curves.get(&key).and_then(|p| p.first()).map(|p| G::Point(*p, 0.0)),
                "end" => self.curves.get(&key).and_then(|p| p.last()).map(|p| G::Point(*p, 0.0)),
                _ => None,
            }
        };
        // (An external circle or arc in place of a local entity: its centre and radius in the sketch's plane.)
        let side = |name: &str| match par(name) {
            Some(e) => geom(e),
            None => external.map(|(c, r)| G::Point(c, r)),
        };
        let (a, b) = (side("localFirst")?, side("localSecond")?);
        let to_line = |p: [f64; 2], s: [f64; 2], e: [f64; 2]| {
            let (dx, dy) = (e[0] - s[0], e[1] - s[1]);
            ((p[0] - s[0]) * dy - (p[1] - s[1]) * dx).abs() / dx.hypot(dy).max(1e-12)
        };
        let (d, r, t) = match (a, b) {
            (G::Point(p, r), G::Point(q, t)) => ((p[0] - q[0]).hypot(p[1] - q[1]), r, t),
            (G::Point(p, r), G::Line(s, e)) | (G::Line(s, e), G::Point(p, r)) => (to_line(p, s, e), r, 0.0),
            (G::Line(..), G::Line(..)) => return None,
        };
        if r + t < 1e-12 {
            return None;
        }
        circle_distance_mode(d, r, t, want)
    }

    /// A circular model edge's centre (in sketch `oid`'s plane, m) and radius (m), when its axis is along the
    /// sketch's normal.
    fn circle_in_sketch(&mut self, oid: &str, edge: &str) -> Option<([f64; 2], f64)> {
        let [o, x, y] = *self.frames.get(oid).or_else(|| self.our_frames.get(oid))?;
        let edges = self.call("query_entities", json!({ "kind": "edges", "curve": "circle", "limit": 100000 })).ok()?;
        let e = edges["edges"].as_array()?.iter().find(|e| e["id"] == edge)?.clone();
        let (c, r, a) = (f3(&e["center"])?, e["radius"].as_f64()? * 1e-3, f3(&e["axis"])?);
        let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]).abs() < 1.0 - 1e-9 {
            return None;
        }
        let d: Vec<f64> = (0..3).map(|i| c[i] * 1e-3 - o[i]).collect();
        Some(([(0..3).map(|i| d[i] * x[i]).sum(), (0..3).map(|i| d[i] * y[i]).sum()], r))
    }

    /// `edges` and the line edges on the same lines (the pieces a cut
    /// split them into).
    fn with_collinear_pieces(&mut self, edges: Vec<String>) -> Vec<String> {
        let Ok(all) = self.call("query_entities", json!({ "kind": "edges", "curve": "line", "limit": 100000 })) else { return edges };
        let all: Vec<&Value> = all["edges"].as_array().into_iter().flatten().collect();
        let v = |e: &Value, k: &str| -> Option<[f64; 3]> { Some([e[k][0].as_f64()?, e[k][1].as_f64()?, e[k][2].as_f64()?]) };
        let mut out = edges.clone();
        for id in &edges {
            let Some(line) = all.iter().find(|e| e["id"] == id.as_str()) else { continue };
            let (Some(p), Some(d)) = (v(line, "start"), v(line, "direction")) else { continue };
            for e in &all {
                let (Some(q), Some(f), Some(eid)) = (v(e, "start"), v(e, "direction"), e["id"].as_str()) else { continue };
                let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let norm = |a: [f64; 3]| a.iter().map(|c| c * c).sum::<f64>().sqrt();
                let off = cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], d);
                if norm(cross(d, f)) < 1e-9 && norm(off) < 1e-6 && !out.iter().any(|o| o == eid) {
                    out.push(eid.to_string());
                }
            }
        }
        out
    }

    /// The circle side (centre, near, far) of a distance dimension that
    /// leaves the sketch where it is; each tried one is undone.
    fn resting_mode(&mut self, id: &str, args: &Value) -> &'static str {
        let top = |t: &mut Self| t.ctx.doc(None).ok().and_then(|od| od.session.undo_tops().0);
        let Ok(before) = self.call("sketch_get", json!({ "sketch": id })) else { return "center" };
        for mode in ["center", "minimum", "maximum"] {
            let mark = top(self);
            let mut a = args.clone();
            a["mode"] = json!(mode);
            if self.call("sketch_dimension", a).is_err() {
                continue;
            }
            let moved = self.call("sketch_get", json!({ "sketch": id })).map(|g| sketch_moved(&before, &g)).unwrap_or(f64::INFINITY);
            for _ in 0..4 {
                if top(self) == mark || self.call("history_undo", json!({})).is_err() {
                    break;
                }
            }
            if moved <= 1e-7 {
                return mode;
            }
        }
        "center"
    }

    /// Notes the first constraint or dimension that moved the sketch.
    fn check_moved(&mut self, id: &str, what: impl FnOnce() -> String) {
        if self.first_move.is_some() {
            return;
        }
        let Ok(now) = self.call("sketch_get", json!({ "sketch": id })) else { return };
        let d = sketch_moved(&self.sketch_before, &now);
        if d > 1e-7 {
            self.first_move = Some(format!("{} by {:.6} mm", what(), d * 1e3));
        }
    }

    /// The sketch's dimensions with Onshape's expressions (so variables and
    /// configurations drive them).
    fn dimensions(&mut self, k: usize, oid: &str, id: &str, f: &Value, problems: &mut Vec<String>) {
        let mut external: std::collections::BTreeMap<String, usize> = Default::default();
        for c in f["constraints"].as_array().into_iter().flatten() {
            let ty = c["constraintType"].as_str().unwrap_or("");
            let par0 = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).and_then(|p| p["value"].as_str().map(str::to_string));
            let kind = match ty {
                "DISTANCE" => match par0("direction").as_deref() {
                    Some("HORIZONTAL") => "horizontal_distance",
                    Some("VERTICAL") => "vertical_distance",
                    _ => "distance",
                },
                "CENTERLINE_DIMENSION" => "centerline",
                "LENGTH" => "length",
                "DIAMETER" => "diameter",
                "RADIUS" => "radius",
                // An ellipse's axis: ours by where the label is.
                "MAJOR_DIAMETER" | "MINOR_DIAMETER" => "diameter",
                "ANGLE" => "angle",
                _ => continue,
            };
            if self.names_only_own(k, c) {
                continue;
            }
            let par = |name: &str| c["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == name).cloned();
            let measure = ["length", "angle"].iter().find_map(|n| par(n));
            // A configured dimension: the default configuration's value, configured once made.
            let configured = measure.as_ref().filter(|p| p["btType"].as_str().is_some_and(|t| t.starts_with("BTMParameterConfigured"))).cloned();
            let value = match &configured {
                Some(p) => {
                    let want = p["configurationParameterId"].as_str().and_then(|c| self.config_defaults.get(c)).map(String::as_str).unwrap_or("Default");
                    let values = p["values"].as_array().map(Vec::as_slice).unwrap_or_default();
                    values.iter().find(|v| v["enumValue"] == want || v["booleanValue"].as_bool().is_some_and(|b| b.to_string() == want)).or(values.first()).and_then(|v| v["value"]["expression"].as_str().map(str::to_string))
                }
                None => measure.and_then(|p| p["expression"].as_str().map(str::to_string)),
            };
            let mut entities = Vec::new();
            let mut missing = false;
            let mut handle: Option<[String; 2]> = None;
            let mut external_circle = None;
            for n in ["localFirst", "externalFirst", "localSecond", "externalSecond", "localEntity1", "localEntity2"] {
                if n.starts_with("external") {
                    let Some(ext) = par(n) else { continue };
                    match self.external_ref(k, c["entityId"].as_str().unwrap_or(""), &ext) {
                        Some(e) => {
                            if kind == "distance" {
                                external_circle = self.circle_in_sketch(oid, &e);
                            }
                            entities.push(e)
                        }
                        None => missing = true,
                    }
                    continue;
                }
                if let Some(v) = par(n).and_then(|p| p["value"].as_str().map(str::to_string)).filter(|v| !v.is_empty()) {
                    // (A line of zero length, a point here: a distance to it is the distance to that point.)
                    let zero_line = || if kind == "distance" { self.sketch_entities.get(&(oid.to_string(), format!("{v}.start"))) } else { None };
                    match self.sketch_entities.get(&(oid.to_string(), v.clone())).or_else(zero_line) {
                        Some(e) => entities.push(e.clone()),
                        None => match self.handle_lines.get(&(oid.to_string(), v.clone())) {
                            Some(line) => handle = Some(line.clone()),
                            None => problems.push(format!("{ty} dimension: sketch entity {v} not translated")),
                        },
                    }
                }
            }
            // On a spline's handle line: its length the distance from the spline's end to the tip; an angle to it
            // has no counterpart (ours has no handle line).
            let mut kind = kind;
            if let Some([at, tip]) = handle {
                if kind != "length" || !entities.is_empty() {
                    *external.entry(format!("{ty} on a spline handle (no counterpart)")).or_default() += 1;
                    continue;
                }
                entities = vec![at, tip];
                kind = "distance";
            }
            // To model geometry: left to the solved geometry, as constraints are.
            if missing {
                *external.entry(format!("{ty} to external geometry")).or_default() += 1;
                continue;
            }
            if entities.is_empty() {
                continue;
            }
            let mut args = json!({ "sketch": id, "entities": entities, "kind": kind });
            if kind == "distance"
                && let Some(mode) = self.circle_mode(oid, c, value.as_deref(), external_circle)
            {
                if mode == "far_near"
                    && let Some(e) = args["entities"].as_array_mut()
                {
                    e.reverse();
                }
                args["mode"] = json!(if mode == "far_near" { "near_far" } else { mode });
            }
            if matches!(ty, "MAJOR_DIAMETER" | "MINOR_DIAMETER")
                && let Some([cx, cy, xd, yd, a, b]) = par0("localFirst").and_then(|e| self.ellipses.get(&(oid.to_string(), e)).copied())
            {
                // Off across the measured axis, as live's Dimension tool reads it (a horizontal ellipse's major from a
                // label above it, its minor from one at the side).
                let (d, r) = if ty == "MAJOR_DIAMETER" { ([-yd, xd], b) } else { ([xd, yd], a) };
                let l = self.sketch_map.local([cx + d[0] * (r + 0.005), cy + d[1] * (r + 0.005)]);
                args["label"] = json!(l.map(|x| format!("{} mm", x * 1e3)));
            }
            if kind == "angle"
                && let Some(l) = self.angle_label(k, oid, c, value.as_deref())
            {
                args["label"] = json!(l.map(|x| format!("{} mm", x * 1e3)));
            }
            if let Some(v) = value {
                // A negative distance is live's flip, done: its geometry is already on that side, as ours keeps it with
                // the size alone (typed, ours flips and keeps the size: c2-impeller-loft's Sketch Ansaugflansch, -10 mm).
                // A negative angle the same, its label in the sector solved (infento's Sketch 7, -13 deg to a model edge).
                let v = match v.trim().strip_prefix('-') {
                    Some(size) if (kind.ends_with("distance") || (kind == "angle" && args.get("label").is_some_and(Value::is_array))) && !size.trim().is_empty() => size.trim().to_string(),
                    _ => v,
                };
                args["value"] = json!(v);
            }
            let driven = c["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "driven" && p["value"] == true);
            // A distance to a circle whose side isn't known from Onshape's
            // geometry (the other end is model geometry): the side that
            // keeps the sketch where it is.
            let circle = ["localFirst", "localSecond"].iter().filter_map(|n| par0(n)).any(|e| self.circles.contains_key(&(oid.to_string(), e)));
            if kind == "distance" && circle && args.get("mode").is_none() {
                args["mode"] = json!(self.resting_mode(id, &args));
            }
            if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                eprintln!("TRACE dimension {ty} {args} (external circle {external_circle:?})");
            }
            match self.call("sketch_dimension", args) {
                Ok(r) => {
                    self.sketch_edits += 1;
                    // Onshape's driven (reference) dimension; and a driving one
                    // that over-defines the sketch stays driving, as stored
                    // (ours added it driven, as the Dimension tool does).
                    if let (Some(p), Some(d)) = (&configured, r["dimension"].as_str())
                        && let Some(input) = p["configurationParameterId"].as_str().filter(|i| self.config_inputs.contains(*i))
                    {
                        let made = self.call("sketch_dimension_options", json!({ "sketch": id, "dimension": d, "configure": input }));
                        match made.as_ref().map(|m| m["configured_param"].clone()) {
                            Ok(Value::String(key)) => {
                                if let Err(e) = self.configure_values(k, json!({ "feature": id, "param": key }), input, p) {
                                    problems.push(format!("{ty} dimension: not configured ({e})"));
                                }
                            }
                            Ok(_) => problems.push(format!("{ty} dimension: configured without a key")),
                            Err(e) => problems.push(format!("{ty} dimension: not configured ({e})")),
                        }
                    }
                    // Added driven (no value: it over-defines the sketch), or driving (a value is taken, as typed).
                    let mut added_driven = r["warning"].as_str().is_some_and(|w| w.contains("driven (reference)"));
                    // A value the sketch can't take as live solved it (ours over-defines it: infento's Part grid, its
                    // linear pattern's spacings): driven, as the Dimension tool adds it, so the sketch stays solved.
                    if r["warning"] == "Sketch could not be solved."
                        && let Some(d) = r["dimension"].as_str()
                        && self.call("sketch_dimension_options", json!({ "sketch": id, "dimension": d, "driving": false })).is_ok()
                    {
                        if std::env::var_os("NOSHAPE_PARITY_TRACE").is_some() {
                            eprintln!("TRACE {ty} {} set driven: the sketch can't take it ({kind})", c["entityId"].as_str().unwrap_or(""));
                        }
                        self.sketch_edits += 1;
                        added_driven = true;
                    }
                    if driven != added_driven
                        && let Some(d) = r["dimension"].as_str()
                        && self.call("sketch_dimension_options", json!({ "sketch": id, "dimension": d, "driving": !driven })).is_ok()
                    {
                        self.sketch_edits += 1;
                    }
                    self.check_moved(id, || format!("{ty} {kind} {} on {}", c["parameters"].as_array().into_iter().flatten().find_map(|p| p["expression"].as_str()).unwrap_or(""), ["localFirst", "localSecond", "localEntity1", "localEntity2"].iter().filter_map(|n| par0(n)).filter(|v| !v.is_empty()).collect::<Vec<_>>().join(", ")));
                }
                Err(e) => problems.push(format!("{ty} dimension on {}: {e}", ["localFirst", "localSecond", "localEntity1", "localEntity2"].iter().filter_map(|n| par0(n)).filter(|v| !v.is_empty()).collect::<Vec<_>>().join(", "))),
            }
        }
        if !external.is_empty() {
            problems.push(format!("dimensions left to the solved geometry: {}", external.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")));
        }
    }
}

/// An Onshape sketch's frame and ours: Onshape's sketch (x, y) in metres
/// to ours in metres (the same when Onshape's frame isn't known).
#[derive(Clone, Copy, Default)]
struct SketchMap {
    onshape: Option<[[f64; 3]; 3]>,
    ours: [[f64; 3]; 3],
    /// Metres per unit of the sketch ops' replies.
    k: f64,
}

impl SketchMap {
    fn local(&self, [u, w]: [f64; 2]) -> [f64; 2] {
        let Some([fo, fx, fy]) = self.onshape else { return [u, w] };
        let [o, x, y] = self.ours;
        let p: [f64; 3] = std::array::from_fn(|i| fo[i] + u * fx[i] + w * fy[i] - o[i]);
        [(0..3).map(|i| p[i] * x[i]).sum(), (0..3).map(|i| p[i] * y[i]).sum()]
    }
}

/// The written-out form of a sketch region query (`makeQuery(id +
/// "<sketch>.imprint", "IMPRINT", EntityType.FACE, { "disambiguationData" :
/// [topologyDisambiguation([[makeQuery(… "derivedFrom" :
/// sketchEntityQuery(id + "<sketch>.wireOp", EntityType.EDGE, "<entity>")
/// …`; learning-center-devon) as the words its packed form gives: its sketch
/// and the curves it names.
fn imprint_query_words(text: &str) -> (Option<String>, Vec<String>) {
    let Some(sk) = text.split("makeQuery(id+\"").nth(1).and_then(|r| r.split('"').next()).and_then(|o| o.strip_suffix(".imprint")) else { return (None, Vec::new()) };
    if !text.contains("\"IMPRINT\",EntityType.FACE") || !text.contains("topologyDisambiguation") {
        return (None, Vec::new());
    }
    let mut words: Vec<String> = ["SKETCH_ENTITY", "FACE", "TOPOLOGY", "IMPRINT"].map(String::from).to_vec();
    for entity in text.split("sketchEntityQuery(").skip(1) {
        let mut quoted = entity.split('"').skip(1).step_by(2);
        let (Some(op), Some(e)) = (quoted.next(), quoted.next()) else { continue };
        words.extend(["operationId".to_string(), op.to_string(), "sketchEntityId".to_string(), e.to_string()]);
    }
    (Some(sk.to_string()), words)
}

/// Where polylines `a` and `b` cross, in order along `a`.
/// Sketch `f`'s line ends (`<id>.start` / `<id>.end`) that its COINCIDENTs tie to curves only, never to another point.
fn loose_ends(f: &Value) -> std::collections::HashSet<String> {
    let curves: std::collections::HashSet<&str> = f["entities"].as_array().into_iter().flatten().filter(|e| e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchCurve"))).filter_map(|e| e["entityId"].as_str()).collect();
    let pairs: Vec<[&str; 2]> = f["constraints"].as_array().into_iter().flatten().filter(|c| c["constraintType"] == "COINCIDENT").filter_map(|c| {
        let par = |n: &str| c["parameters"].as_array()?.iter().find(|p| p["parameterId"] == n)?["value"].as_str();
        Some([par("localFirst")?, par("localSecond")?])
    }).collect();
    let end = |s: &str| s.strip_suffix(".start").or_else(|| s.strip_suffix(".end")).is_some_and(|l| curves.contains(l));
    let on_curve: std::collections::HashSet<&str> = pairs.iter().flat_map(|[a, b]| [(*a, *b), (*b, *a)]).filter(|(p, o)| end(p) && curves.contains(o)).map(|(p, _)| p).collect();
    let to_point: std::collections::HashSet<&str> = pairs.iter().flat_map(|[a, b]| [(*a, *b), (*b, *a)]).filter(|(p, o)| end(p) && !curves.contains(o)).map(|(p, _)| p).collect();
    on_curve.difference(&to_point).map(|s| s.to_string()).collect()
}

fn crossings(a: &[[f64; 2]], b: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out: Vec<(f64, [f64; 2])> = Vec::new();
    for (i, p) in a.windows(2).enumerate() {
        for q in b.windows(2) {
            let (d, e) = ([p[1][0] - p[0][0], p[1][1] - p[0][1]], [q[1][0] - q[0][0], q[1][1] - q[0][1]]);
            let den = d[0] * e[1] - d[1] * e[0];
            if den.abs() < 1e-30 {
                continue;
            }
            let w = [q[0][0] - p[0][0], q[0][1] - p[0][1]];
            let (t, u) = ((w[0] * e[1] - w[1] * e[0]) / den, (w[0] * d[1] - w[1] * d[0]) / den);
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                let at = [p[0][0] + t * d[0], p[0][1] + t * d[1]];
                if out.iter().all(|(_, o)| (o[0] - at[0]).hypot(o[1] - at[1]) > 1e-9) {
                    out.push((i as f64 + t, at));
                }
            }
        }
    }
    out.sort_by(|x, y| x.0.total_cmp(&y.0));
    out.into_iter().map(|(_, p)| p).collect()
}

/// How far (m) any sketch point moved between two `sketch_get` replies.
fn sketch_moved(before: &Value, after: &Value) -> f64 {
    let points = |g: &Value| -> HashMap<String, Vec<f64>> {
        let k = per_unit(&g["units"]);
        g["entities"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let coords: Vec<f64> = ["at", "start", "end", "center"].iter().filter_map(|key| e[*key].as_array()).flatten().filter_map(Value::as_f64).map(|c| c * k).collect();
                Some((e["id"].as_str()?.to_string(), coords))
            })
            .collect()
    };
    let (b, a) = (points(before), points(after));
    b.iter().filter_map(|(id, p)| a.get(id).map(|q| p.iter().zip(q).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max))).fold(0.0, f64::max)
}

/// The strings of a query's packed form (`qCompressed(1.0, "…", id)`), if any.
/// A custom feature's lookup path as live gives it (level key → option: `{"standard": "ANSI", "fit": "Free", …}`), as
/// ours takes it: the options in the order of its table's levels (the table its Feature Studio defines), a level live
/// leaves out at its default. Other values as they are.
fn lookup_path_in_level_order(ty: &str, id: &str, v: Value) -> Result<Value, String> {
    let Value::Object(by_level) = &v else { return Ok(v) };
    let table = noshape_model::features::get(ty).and_then(|t| t.params.iter().find(|s| s.id == id)).and_then(|s| match s.kind {
        noshape_model::params::ParamKind::Lookup { table } => Some(table),
        _ => None,
    });
    let Some(table) = table else { return Ok(v) };
    // (A level live leaves out is at its default: T-Slot Joint's nut shape and type.)
    use noshape_model::features::hole_tables::{table_level_default, table_level_key};
    let mut path: Vec<String> = Vec::new();
    let mut used = 0;
    while let Some(level) = table_level_key(table, &path) {
        let option = match by_level.get(&level).and_then(Value::as_str) {
            Some(o) => {
                used += 1;
                o.to_string()
            }
            None => match table_level_default(table, &path) {
                Some(d) => d,
                None => break,
            },
        };
        path.push(option);
    }
    if used < by_level.len() {
        return Err(format!("lookup path {v} only partly in its table ({})", path.join(" › ")));
    }
    Ok(json!(path))
}

/// A packed query's ORDER disambiguation (`{ "disambiguationType" : "ORDER", "order" : n }`, anywhere in it).
fn packed_order(p: &noshape_model::custom::host::packed::Packed) -> Option<usize> {
    use noshape_model::custom::host::packed::Packed;
    match p {
        Packed::Map(m) if m.iter().any(|(k, v)| matches!((k, v), (Packed::Str(k), Packed::Str(v)) if k == "disambiguationType" && v == "ORDER")) => m.iter().find_map(|(k, v)| match (k, v) {
            (Packed::Str(k), Packed::Num(n)) if k == "order" => Some(*n as usize),
            _ => None,
        }),
        Packed::Map(m) => m.iter().find_map(|(_, v)| packed_order(v)),
        Packed::Array(a) => a.iter().find_map(packed_order),
        Packed::Tagged(_, v) => packed_order(v),
        _ => None,
    }
}

/// A written query with its `var subQk=…;` definitions put in where they are used: `{var subQ0=A;query=f(subQ0);}`
/// → `f(A)`.
fn inline_query_vars(text: &str) -> Option<String> {
    let body = text.trim().trim_start_matches('{').trim_end_matches('}');
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut query = None;
    for part in body.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if let Some((name, value)) = part.strip_prefix("var ").and_then(|v| v.split_once('=')) {
            vars.push((name.trim().to_string(), value.to_string()));
        } else if let Some(q) = part.strip_prefix("query=") {
            query = Some(q.to_string());
        }
    }
    let mut query = query?;
    // (subQ10 before subQ1.)
    vars.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    for (name, value) in &vars {
        query = query.replace(name.as_str(), value);
    }
    Some(query)
}

/// The items of a written list up to its closing `]`, split at its own commas: `a(1,2),b]…` → [`a(1,2)`, `b`].
fn top_level_items(rest: &str) -> Option<Vec<String>> {
    let (mut depth, mut start, mut quoted) = (0i32, 0, false);
    let mut items = Vec::new();
    for (i, c) in rest.char_indices() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | '}' => depth -= 1,
            ']' if depth == 0 => {
                items.push(rest[start..i].trim().to_string());
                return Some(items.into_iter().filter(|s| !s.is_empty()).collect());
            }
            ']' => depth -= 1,
            ',' if depth == 0 => {
                items.push(rest[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    None
}

/// A distance's lengths to circles of radii `r` and `t` (0 for a point or a line) whose centres are `d` apart: to the
/// centres, the near sides and the far sides, as our solver measures them (the near sides of a circle inside another
/// are the gap between them: asm-infento-subs' wheel, 75 mm between its R25 and R100 rings).
fn circle_distances(d: f64, r: f64, t: f64) -> [(&'static str, f64); 3] {
    let near = if d < (r - t).abs() { (r - t).abs() - d } else { (d - r - t).abs() };
    [("center", d), ("minimum", near), ("maximum", d + r + t)]
}

/// How live measured a distance of `want` (negative when flipped) to circles as in [`circle_distances`]; two circles also
/// from the first's near side to the second's far one, or the other way round ("far_near"), where that alone fits.
fn circle_distance_mode(d: f64, r: f64, t: f64, want: f64) -> Option<&'static str> {
    let off = |x: f64| (x - want.abs()).abs();
    let near = circle_distances(d, r, t).into_iter().min_by(|x, y| off(x.1).total_cmp(&off(y.1)))?;
    let across = [("near_far", d - r + t), ("far_near", d + r - t)].into_iter().min_by(|x, y| off(x.1).total_cmp(&off(y.1)))?;
    Some(if r > 0.0 && t > 0.0 && off(near.1) > 1e-6 && off(across.1) <= 1e-7 { across.0 } else { near.0 })
}

/// Whether our face `id` is an extrude's start cap (`Some(true)`) or end cap (`Some(false)`), through any split of it;
/// None for other faces.
fn cap_role(id: &str) -> Option<bool> {
    use noshape_model::reference::{Reference, Role, TopoName};
    let Some(Reference::Face(n)) = crate::refs::parse_str(id) else { return None };
    let mut cur: &TopoName = &n;
    loop {
        match cur {
            TopoName::Split { parent, .. } => cur = parent.as_ref(),
            TopoName::Face { role: Role::CapStart(_), .. } => return Some(true),
            TopoName::Face { role: Role::CapEnd(_), .. } => return Some(false),
            _ => return None,
        }
    }
}

/// A query filter that takes planes and nothing else (a mirror plane: planar faces or mate connectors).
fn only_planes(filter: &Value) -> bool {
    fn walk<'a>(v: &'a Value, geometry: &mut Vec<&'a str>, entities: &mut usize) {
        match v {
            Value::Object(m) => {
                if let Some(g) = m.get("geometryType").and_then(Value::as_str) {
                    geometry.push(g);
                }
                *entities += m.contains_key("entityType") as usize;
                m.values().for_each(|x| walk(x, geometry, entities));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, geometry, entities)),
            _ => {}
        }
    }
    let (mut geometry, mut entities) = (Vec::new(), 0);
    walk(filter, &mut geometry, &mut entities);
    entities == 0 && !geometry.is_empty() && geometry.iter().all(|g| *g == "PLANE")
}

/// Whether a packed query is the Origin itself: its own operation "Origin.pointOp" (not a face whose history names
/// the Origin deep inside: asm-scissor-lift's studio 0da59a's Sketch 1 on a derived Extrude's cap).
fn names_the_origin(text: &str) -> bool {
    use noshape_model::custom::host::packed::Packed;
    let Some(packed) = text.split("qCompressed(1.0,\"").nth(1).and_then(|r| r.split('"').next()) else { return false };
    let Ok(Packed::Tagged(_, top)) = noshape_model::custom::host::packed::unpack(packed) else { return false };
    let Packed::Map(tm) = top.as_ref() else { return false };
    let Some((_, op)) = tm.iter().find(|(k, _)| matches!(k, Packed::Str(k) if k == "operationId")) else { return false };
    let mut strings = Vec::new();
    packed_strings(op, &mut strings);
    strings == ["Origin.pointOp"]
}

/// The sketch of a `qSketchRegion(id + "F…", …)` (or `id+"F…"`, `makeId("F…")`) and the text after its name.
fn sketch_region_query(text: &str) -> Option<(&str, &str)> {
    text.split("qSketchRegion(").skip(1).find_map(|r| {
        let r = r.trim_start();
        r.strip_prefix("makeId(\"").or_else(|| r.strip_prefix("id")?.trim_start().strip_prefix('+')?.trim_start().strip_prefix('"'))?.split_once('"')
    })
}

fn packed_strings_of(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(packed) = text.split("qCompressed(1.0,\"").nth(1).and_then(|r| r.split('"').next())
        && let Ok(tree) = noshape_model::custom::host::packed::unpack(packed)
    {
        packed_strings(&tree, &mut out);
    }
    out
}

/// The namespaced imports (`ns::import(path : "…", …)`) a FeatureScript
/// source uses only as `ns::BLOB_DATA` (icons, description images).
fn blob_imports(source: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (at, _) in source.match_indices("::import(path : \"") {
        let ns: String = source[..at].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<Vec<_>>().into_iter().rev().collect();
        let rest = &source[at + "::import(path : \"".len()..];
        let Some(path) = rest.split('"').next() else { continue };
        let uses = source.matches(&format!("{ns}::")).count();
        let blobs = source.matches(&format!("{ns}::BLOB_DATA")).count();
        if !ns.is_empty() && uses == blobs + 1 && blobs > 0 {
            out.push((ns, path.to_string()));
        }
    }
    out
}

/// The sketch whose imprint a packed face is (its own operation, or that of an edge it is told apart by:
/// c2-fan-blade-sweep's RoBG), else the first sketch named (an imprint deeper in an edge's history is another face's:
/// asm-hand-drill-pinslot's spur gear Extrude 6, by Sketch 1's).
fn imprint_sketch(tree: &noshape_model::custom::host::packed::Packed, strings: &[String]) -> Option<String> {
    root_operation(tree)
        .and_then(|o| o.strip_suffix(".imprint").map(str::to_string))
        .or_else(|| packed_face_imprint(tree))
        .or_else(|| strings.iter().find_map(|s| s.strip_suffix(".wireOp")).map(str::to_string))
}

/// A packed query's own operation id (`operationId` of its top map).
fn root_operation(p: &noshape_model::custom::host::packed::Packed) -> Option<String> {
    use noshape_model::custom::host::packed::Packed;
    let Packed::Tagged(_, inner) = p else { return None };
    let Packed::Map(m) = inner.as_ref() else { return None };
    let (_, id) = m.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == "operationId"))?;
    let Packed::Tagged(_, ids) = id else { return None };
    let Packed::Array(a) = ids.as_ref() else { return None };
    match a.first()? {
        Packed::Str(s) => Some(s.clone()),
        _ => None,
    }
}

/// Every string in a packed query.
/// A packed face query's own edges (its TOPOLOGY's entities, not the curves those are told apart by in turn): their
/// sketch entity ids.
fn packed_face_edges(p: &noshape_model::custom::host::packed::Packed) -> Vec<String> {
    use noshape_model::custom::host::packed::Packed;
    fn field<'a>(p: &'a Packed, key: &str) -> Option<&'a Packed> {
        let Packed::Map(kv) = (match p {
            Packed::Tagged(_, inner) => inner.as_ref(),
            other => other,
        }) else {
            return None;
        };
        kv.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == key)).map(|(_, v)| v)
    }
    fn entity_id(q: &Packed) -> Option<String> {
        match field(q, "sketchEntityId") {
            Some(Packed::Str(s)) => Some(s.clone()),
            _ => field(q, "derivedFrom").and_then(entity_id),
        }
    }
    let mut out = Vec::new();
    let Some(Packed::Array(data)) = field(p, "disambiguationData") else { return out };
    for d in data {
        if !matches!(field(d, "disambiguationType"), Some(Packed::Str(t)) if t == "TOPOLOGY") {
            continue;
        }
        let Some(Packed::Array(groups)) = field(d, "entities") else { continue };
        for g in groups {
            let items: Vec<&Packed> = match g {
                Packed::Array(a) => a.iter().collect(),
                other => vec![other],
            };
            out.extend(items.into_iter().filter_map(entity_id));
        }
    }
    out
}

/// A packed query's own entity type (`EDGE`, `FACE`, `BODY`…).
fn packed_entity_type(p: &noshape_model::custom::host::packed::Packed) -> Option<String> {
    use noshape_model::custom::host::packed::Packed;
    let Packed::Tagged(_, inner) = p else { return None };
    let Packed::Map(m) = inner.as_ref() else { return None };
    let (_, t) = m.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == "entityType"))?;
    match t {
        Packed::Tagged(_, v) => match v.as_ref() {
            Packed::Str(s) => Some(s.clone()),
            _ => None,
        },
        Packed::Str(s) => Some(s.clone()),
        _ => None,
    }
}

/// A packed query's own `queryType` (its top level's).
fn packed_query_type(p: &noshape_model::custom::host::packed::Packed) -> Option<String> {
    use noshape_model::custom::host::packed::Packed;
    let Packed::Tagged(_, inner) = p else { return None };
    let Packed::Map(m) = inner.as_ref() else { return None };
    match &m.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == "queryType"))?.1 {
        Packed::Str(s) => Some(s.clone()),
        _ => None,
    }
}

/// The sketch that imprinted one of a packed face query's TOPOLOGY entities (that entity's own operation, not one deeper
/// in its history).
fn packed_face_imprint(p: &noshape_model::custom::host::packed::Packed) -> Option<String> {
    use noshape_model::custom::host::packed::Packed;
    fn field<'a>(p: &'a Packed, key: &str) -> Option<&'a Packed> {
        let Packed::Map(kv) = (match p {
            Packed::Tagged(_, inner) => inner.as_ref(),
            other => other,
        }) else {
            return None;
        };
        kv.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == key)).map(|(_, v)| v)
    }
    fn text(p: &Packed) -> Option<&str> {
        match p {
            Packed::Str(s) => Some(s),
            Packed::Tagged(_, inner) => text(inner),
            Packed::Array(a) => a.first().and_then(text),
            _ => None,
        }
    }
    let Some(Packed::Array(data)) = field(p, "disambiguationData") else { return None };
    let items = data
        .iter()
        .filter(|d| field(d, "disambiguationType").and_then(text) == Some("TOPOLOGY"))
        .filter_map(|d| match field(d, "entities") {
            Some(Packed::Array(groups)) => Some(groups),
            _ => None,
        })
        .flatten()
        .flat_map(|g| match g {
            Packed::Array(a) => a.iter().collect::<Vec<_>>(),
            other => vec![other],
        });
    items.filter_map(|q| field(q, "operationId").and_then(text)).find_map(|o| o.strip_suffix(".imprint").map(str::to_string))
}

fn packed_strings(p: &noshape_model::custom::host::packed::Packed, out: &mut Vec<String>) {
    use noshape_model::custom::host::packed::Packed;
    match p {
        Packed::Str(s) => out.push(s.clone()),
        Packed::Map(m) => m.iter().for_each(|(k, v)| {
            packed_strings(k, out);
            packed_strings(v, out);
        }),
        Packed::Array(a) => a.iter().for_each(|v| packed_strings(v, out)),
        Packed::Tagged(_, v) => packed_strings(v, out),
        Packed::Num(_) | Packed::Bool(_) => {}
    }
}

/// An arc's parameters, the end past the start: Onshape's may wrap (an arc
/// from π to 0 runs through 3π/2).
/// The circle through a sampled arc's first, middle and last points (sketch metres): centre and radius.
fn circle_through(poly: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    if poly.len() < 3 {
        return None;
    }
    let (a, b, c) = (glam::DVec2::from(poly[0]), glam::DVec2::from(poly[poly.len() / 2]), glam::DVec2::from(poly[poly.len() - 1]));
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-18 {
        return None;
    }
    let (sa, sb, sc) = (a.length_squared(), b.length_squared(), c.length_squared());
    let center = glam::DVec2::new((sa * (b.y - c.y) + sb * (c.y - a.y) + sc * (a.y - b.y)) / d, (sa * (c.x - b.x) + sb * (a.x - c.x) + sc * (b.x - a.x)) / d);
    Some((center.into(), center.distance(a)))
}

/// Uses' B-splines whose ends meet a Used line or arc within 2e-3 rad of tangent made tangent to it: the end on the
/// neighbour's end, the pole next to it along the neighbour's direction. Live's model edges are tangent there (a fillet's edge
/// beside the faces it rounds), its stored curves 1e-5 to 4e-4 rad off, and a loft through them reads corners
/// (c2-hunting-knife's Loft 1: 5 side faces for live's 1).
fn smooth_use_splines(entities: &mut [Value], projected: &HashMap<String, (String, Value)>) {
    let used = |e: &Value| e["entityId"].as_str().is_some_and(|id| projected.contains_key(id));
    // Each Used line's and arc's ends with their directions there.
    let mut tangents: Vec<(glam::DVec2, glam::DVec2)> = Vec::new();
    for e in entities.iter().filter(|e| used(e)) {
        let g = &e["geometry"];
        let Some(poly) = sampled(e).filter(|p| p.len() >= 2) else { continue };
        let ends = [glam::DVec2::from(poly[0]), glam::DVec2::from(poly[poly.len() - 1])];
        match g["btType"].as_str().and_then(|t| t.split('-').next()) {
            Some("BTCurveGeometryLine") => tangents.extend(ends.map(|p| (p, ends[1] - ends[0]))),
            Some("BTCurveGeometryCircle") if !e["startParam"].is_null() => {
                let c = glam::DVec2::new(g["xCenter"].as_f64().unwrap_or(0.0), g["yCenter"].as_f64().unwrap_or(0.0));
                tangents.extend(ends.map(|p| (p, (p - c).perp())));
            }
            _ => {}
        }
    }
    for e in entities.iter_mut().filter(|e| used(e)) {
        if !e["geometry"]["btType"].as_str().is_some_and(|t| t.starts_with("BTCurveGeometrySpline")) {
            continue;
        }
        let Some(mut cp) = e["geometry"]["controlPoints"].as_array().map(|l| l.iter().filter_map(Value::as_f64).collect::<Vec<f64>>()) else { continue };
        let n = cp.len() / 2;
        if n < 3 {
            continue;
        }
        let pole = |cp: &[f64], i: usize| glam::DVec2::new(cp[2 * i], cp[2 * i + 1]);
        for (end, next) in [(0, 1), (n - 1, n - 2)] {
            let (p, q) = (pole(&cp, end), pole(&cp, next));
            let Some(&(at, t)) = tangents.iter().find(|(at, _)| at.distance(p) <= 1e-6) else { continue };
            let (d, t) = (q - at, t.normalize_or_zero());
            if d.normalize_or_zero().perp_dot(t).abs().asin() >= 2e-3 {
                continue;
            }
            // The end on the neighbour's end (a join after would move it, turning the end ~4e-4 rad over a short
            // first span), the next pole along the neighbour.
            let moved = at + t * d.dot(t).signum() * d.length();
            cp[2 * end] = at.x;
            cp[2 * end + 1] = at.y;
            cp[2 * next] = moved.x;
            cp[2 * next + 1] = moved.y;
        }
        e["geometry"]["controlPoints"] = json!(cp);
    }
}

fn arc_span(e: &Value) -> Option<(f64, f64)> {
    let (a, b) = (e["startParam"].as_f64()?, e["endParam"].as_f64()?);
    let tau = std::f64::consts::TAU;
    Some((a, if b < a { b + tau * ((a - b) / tau).ceil() } else { b }))
}

/// Live's planar in-context face (a context.jsonl FACE line) from its `edges`' lines: chained into loops in its plane,
/// the largest the outer one.
fn context_face(face: &Value, edges: &[&Value]) -> Result<noshape_kernel::Shape, String> {
    use glam::{DVec2, DVec3};
    use noshape_kernel as k;
    let v3 = |v: &Value| f3(v).map(DVec3::from);
    let (Some(o), Some(n), Some(x)) = (v3(&face["origin"]), v3(&face["normal"]), v3(&face["xAxis"])) else { return Err(format!("face {}: no plane", face["id"])) };
    let y = n.cross(x);
    let local = |p: DVec3| DVec2::new((p - o).dot(x), (p - o).dot(y));
    let mut loops: Vec<Vec<k::Segment2d>> = Vec::new();
    // Open edges as (start, end, the segment from start to end).
    let mut open: Vec<(DVec2, DVec2, k::Segment2d)> = Vec::new();
    for e in edges {
        let (Some(a), Some(b)) = (v3(&e["start"]).map(local), v3(&e["end"]).map(local)) else { return Err(format!("edge {}: no ends", e["id"])) };
        let closed = (a - b).length() < 1e-9;
        let seg = match e["curveType"].as_str() {
            Some("LINE") => k::Segment2d::Line { a, b },
            Some("CIRCLE") if closed => {
                let (Some(c), Some(r)) = (v3(&e["center"]), e["radius"].as_f64()) else { return Err(format!("edge {}: no center", e["id"])) };
                k::Segment2d::Circle { center: local(c), radius: r }
            }
            Some("CIRCLE") => k::Segment2d::Arc3 { a, mid: v3(&e["mid"]).map(local).ok_or_else(|| format!("edge {}: an arc without its midpoint", e["id"]))?, b },
            // A spline's or ellipse's points along it (live's 10), through which ours is interpolated.
            Some("SPLINE") => k::Segment2d::Interpolated { points: context_points(e, closed)?.into_iter().map(local).collect(), periodic: closed },
            Some("ELLIPSE") => k::Segment2d::Interpolated { points: on_fitted_ellipse(context_points(e, closed)?.into_iter().map(local).collect(), closed), periodic: closed },
            other => return Err(format!("edge {}: a {} edge isn't rebuilt", e["id"], other.unwrap_or("?"))),
        };
        if closed { loops.push(vec![seg]) } else { open.push((a, b, seg)) }
    }
    let reversed = |s: k::Segment2d| match s {
        k::Segment2d::Line { a, b } => k::Segment2d::Line { a: b, b: a },
        k::Segment2d::Arc3 { a, mid, b } => k::Segment2d::Arc3 { a: b, mid, b: a },
        k::Segment2d::Interpolated { mut points, periodic } => {
            points.reverse();
            k::Segment2d::Interpolated { points, periodic }
        }
        s => s,
    };
    while let Some((a, mut end, first)) = open.pop() {
        let mut chain = vec![first];
        while (end - a).length() > 1e-7 {
            let i = open.iter().position(|(p, q, _)| (*p - end).length() < 1e-7 || (*q - end).length() < 1e-7).ok_or_else(|| format!("face {}: its edges don't close", face["id"]))?;
            let (p, q, seg) = open.swap_remove(i);
            let forward = (p - end).length() < 1e-7;
            chain.push(if forward { seg } else { reversed(seg) });
            end = if forward { q } else { p };
        }
        loops.push(chain);
    }
    // Twice the area each loop encloses (its curves by their chords).
    let area = |l: &Vec<k::Segment2d>| {
        let chord = |p: &[DVec2]| p.windows(2).map(|w| w[0].perp_dot(w[1])).sum::<f64>();
        l.iter()
            .map(|s| match s {
                k::Segment2d::Line { a, b } | k::Segment2d::Arc3 { a, b, .. } => a.perp_dot(*b),
                k::Segment2d::Circle { radius, .. } => 2.0 * std::f64::consts::PI * radius * radius,
                k::Segment2d::Interpolated { points, periodic } => chord(points) + if *periodic { points.last().zip(points.first()).map_or(0.0, |(z, a)| z.perp_dot(*a)) } else { 0.0 },
                _ => 0.0,
            })
            .sum::<f64>()
            .abs()
    };
    loops.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let Some((outer, holes)) = loops.split_first() else { return Err(format!("face {}: no edges", face["id"])) };
    k::make_face_2d(&k::Plane::new(o, n, x), outer, holes).map_err(|e| e.to_string())
}

/// Live's in-context edges (context.jsonl EDGE lines) as one compound of 3D edges.
/// A context.jsonl cylindrical face from its two edges, coaxial full circles of one radius (corexy 771e5f's pulleys
/// a Belt goes round).
fn context_cylinder(edges: &[&Value]) -> Result<noshape_kernel::Shape, String> {
    use glam::DVec3;
    use noshape_kernel as k;
    let v3 = |v: &Value| f3(v).map(DVec3::from);
    let circle = |e: &&Value| {
        let full = e["curveType"] == "CIRCLE" && v3(&e["start"])?.distance(v3(&e["end"])?) < 1e-9;
        full.then_some((v3(&e["center"])?, e["radius"].as_f64()?))
    };
    let [Some((a, r)), Some((b, r2))] = [edges.first().and_then(circle), edges.get(1).and_then(circle)] else { return Err("a cylinder not bounded by two full circles".into()) };
    let (axis, h) = ((b - a).normalize_or_zero(), a.distance(b));
    if edges.len() != 2 || (r - r2).abs() > 1e-9 || h < 1e-9 {
        return Err("a cylinder not bounded by two coaxial circles".into());
    }
    let solid = k::make_cylinder(&k::Plane::from_normal(a, axis), r, h, std::f64::consts::TAU).map_err(|e| e.to_string())?;
    solid.sub_shapes(k::ShapeType::Face).into_iter().find(|f| !f.is_planar()).ok_or_else(|| "no cylindrical face".into())
}

fn context_wire(edges: &[&Value]) -> Result<noshape_kernel::Shape, String> {
    use glam::DVec3;
    use noshape_kernel as k;
    let v3 = |v: &Value| f3(v).map(DVec3::from);
    let mut made = Vec::new();
    for e in edges {
        let (Some(a), Some(b)) = (v3(&e["start"]), v3(&e["end"])) else { return Err(format!("edge {}: no ends", e["id"])) };
        let closed = (a - b).length() < 1e-9;
        let edge = match e["curveType"].as_str() {
            Some("LINE") => k::make_line(a, b),
            Some("CIRCLE") if closed => {
                let (Some(c), Some(axis), Some(r)) = (v3(&e["center"]), v3(&e["axis"]), e["radius"].as_f64()) else { return Err(format!("edge {}: no center", e["id"])) };
                k::make_circle(c, axis, r)
            }
            Some("CIRCLE") => k::make_arc_3pts(a, v3(&e["mid"]).ok_or_else(|| format!("edge {}: an arc without its midpoint", e["id"]))?, b),
            Some("SPLINE") => k::make_interpolated_spline(&context_points(e, closed)?, &[], closed),
            Some("ELLIPSE") => k::make_interpolated_spline(&on_fitted_ellipse_3d(context_points(e, closed)?, closed), &[], closed),
            other => return Err(format!("edge {}: a {} edge isn't rebuilt", e["id"], other.unwrap_or("?"))),
        };
        made.push(edge.map_err(|err| format!("edge {}: {err}", e["id"]))?);
    }
    if made.is_empty() {
        return Err("no edges".into());
    }
    Ok(k::Shape::compound(&made))
}

/// The edges a sketch made itself (refs.jsonl, `self_made`): lines, and full circles from their centre, a point, the
/// tangent there and their length.
fn self_made_edges<'a>(refs: impl Iterator<Item = &'a LiveRef>) -> Result<Vec<noshape_kernel::Shape>, String> {
    use glam::DVec3;
    use noshape_kernel as k;
    let mut edges = Vec::new();
    for r in refs.filter(|r| r.self_made && r.kind == "EDGE") {
        let made = match (r.geometry.as_deref(), r.ends, r.center, r.point, r.direction, r.measure) {
            (Some("line"), Some([a, b]), ..) => k::make_line(DVec3::from(a), DVec3::from(b)),
            (Some("circle"), Some([a, b]), Some(c), Some(p), Some(d), Some(len)) if DVec3::from(a).distance(DVec3::from(b)) < 1e-9 => {
                let (c, p, d) = (DVec3::from(c), DVec3::from(p), DVec3::from(d));
                k::make_circle(c, (p - c).cross(d).normalize(), len / std::f64::consts::TAU)
            }
            _ => continue,
        };
        edges.push(made.map_err(|e| e.to_string())?);
    }
    Ok(edges)
}

/// Points along the ellipse through live's few points of an ELLIPSE edge (in order, in its plane), many of them: an
/// interpolation through live's 10 strays some µm off the ellipse, which put a04711's imprinted edge on the wrong side
/// of the near-tangent slot arc there (live's Extrude 1 has a face along it). As they were if they fit no ellipse.
fn on_fitted_ellipse(points: Vec<glam::DVec2>, closed: bool) -> Vec<glam::DVec2> {
    use glam::DVec2;
    let n = points.len();
    if n < 5 {
        return points;
    }
    let mean = points.iter().copied().sum::<DVec2>() / n as f64;
    let scale = points.iter().map(|p| (*p - mean).length()).fold(0.0, f64::max);
    if scale <= 0.0 {
        return points;
    }
    let q: Vec<DVec2> = points.iter().map(|p| (*p - mean) / scale).collect();
    // a x² + b xy + c y² + d x + e y + f = 0 with a + c = 1, least squares: [xy, y²−x², x, y, 1]·[b, c, d, e, f] = −x².
    let mut m = [[0.0f64; 6]; 5];
    for p in &q {
        let row = [p.x * p.y, p.y * p.y - p.x * p.x, p.x, p.y, 1.0, -p.x * p.x];
        for (mi, ri) in m.iter_mut().zip(row) {
            for (x, rj) in mi.iter_mut().zip(row) {
                *x += ri * rj;
            }
        }
    }
    for c in 0..5 {
        let Some(piv) = (c..5).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs())) else { return points };
        if m[piv][c].abs() < 1e-14 {
            return points;
        }
        m.swap(c, piv);
        let pivot = m[c];
        for (r, row) in m.iter_mut().enumerate() {
            if r != c {
                let k = row[c] / pivot[c];
                for (x, pv) in row.iter_mut().zip(pivot) {
                    *x -= k * pv;
                }
            }
        }
    }
    let [b, c, d, e, f] = std::array::from_fn(|i| m[i][5] / m[i][i]);
    let a = 1.0 - c;
    let det = 4.0 * a * c - b * b;
    if det <= 0.0 {
        return points;
    }
    let center = DVec2::new((b * e - 2.0 * c * d) / det, (b * d - 2.0 * a * e) / det);
    let f0 = f + (d * center.x + e * center.y) / 2.0;
    let rot = 0.5 * b.atan2(a - c);
    let (sn, cs) = rot.sin_cos();
    let (aa, cc) = (a * cs * cs + b * cs * sn + c * sn * sn, a * sn * sn - b * cs * sn + c * cs * cs);
    if -f0 / aa <= 0.0 || -f0 / cc <= 0.0 {
        return points;
    }
    let (ru, rv) = ((-f0 / aa).sqrt(), (-f0 / cc).sqrt());
    let (u, v) = (DVec2::new(cs, sn), DVec2::new(-sn, cs));
    let at = |t: f64| center + u * (ru * t.cos()) + v * (rv * t.sin());
    let param = |p: DVec2| ((p - center).dot(v) / rv).atan2((p - center).dot(u) / ru);
    if q.iter().any(|p| (at(param(*p)) - *p).length() > 1e-6) {
        return points;
    }
    // The parameters along the points, unwrapped, give the sweep and its direction.
    let mut t = vec![param(q[0])];
    for p in &q[1..] {
        let last = t[t.len() - 1];
        t.push(last + (param(*p) - last + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI);
    }
    let (t0, t1) = if closed { (t[0], t[0] + std::f64::consts::TAU * (t[n - 1] - t[0]).signum()) } else { (t[0], t[n - 1]) };
    const N: usize = 160;
    let count = if closed { N } else { N + 1 };
    let mut out: Vec<DVec2> = (0..count).map(|i| mean + at(t0 + (t1 - t0) * i as f64 / N as f64) * scale).collect();
    if !closed {
        out[0] = points[0];
        out[N] = points[n - 1];
    }
    out
}

/// [`on_fitted_ellipse`] for an edge in space: in the points' plane. As they were if they aren't planar.
fn on_fitted_ellipse_3d(points: Vec<glam::DVec3>, closed: bool) -> Vec<glam::DVec3> {
    use glam::{DVec2, DVec3};
    let c = points.iter().sum::<DVec3>() / points.len().max(1) as f64;
    let n = points.iter().zip(points.iter().cycle().skip(1)).map(|(p, q)| (*p - c).cross(*q - c)).sum::<DVec3>().normalize_or_zero();
    let size = points.iter().map(|p| p.distance(c)).fold(0.0, f64::max);
    let u = (points[0] - c).reject_from_normalized(n).normalize_or_zero();
    if n == DVec3::ZERO || u == DVec3::ZERO || points.iter().any(|p| (*p - c).dot(n).abs() > size * 1e-7) {
        return points;
    }
    let v = n.cross(u);
    let flat = points.iter().map(|p| DVec2::new((*p - c).dot(u), (*p - c).dot(v))).collect();
    on_fitted_ellipse(flat, closed).into_iter().map(|q| c + u * q.x + v * q.y).collect()
}

/// A context.jsonl spline's `points` (a closed one's repeated end dropped).
fn context_points(e: &Value, closed: bool) -> Result<Vec<glam::DVec3>, String> {
    let mut points: Vec<glam::DVec3> = e["points"].as_array().into_iter().flatten().filter_map(|q| f3(q).map(glam::DVec3::from)).collect();
    points.dedup_by(|q, p| (*q - *p).length() < 1e-9);
    if closed && points.len() > 1 && (points[points.len() - 1] - points[0]).length() < 1e-9 {
        points.pop();
    }
    if points.len() < 3 {
        return Err(format!("edge {}: a spline without its points", e["id"]));
    }
    Ok(points)
}

/// A mate connector on live's frame (`{ origin_mm, x, z }`, world): on the Origin, moved there, its axes turned to the
/// frame's by a flip, a secondary axis and a rotation. `None` for a frame not on the world's axes.
fn connector_at_frame(frame: &Value) -> Option<Map<String, Value>> {
    use glam::{DMat3, DVec3};
    let v = |k: &str| -> Option<DVec3> { Some(DVec3::new(frame[k][0].as_f64()?, frame[k][1].as_f64()?, frame[k][2].as_f64()?)) };
    let (o, x, z) = (v("origin_mm")?, v("x")?, v("z")?);
    // Ours builds the frame as live's (refgeom): flip about X, the secondary axis's quarter turn about Z, the move in
    // that frame, then the rotation. The simplest choice giving live's axes, a flip or secondary axis before a
    // rotation (a flip rather than ABOUT_X 180: asm-corexy d0d597's Transform 1 moved in the flipped frame, Y and Z
    // the other way).
    let turn = |axis: DVec3, a: f64, v: DVec3| DMat3::from_axis_angle(axis, a) * v;
    let quarters = [("", 0.0), ("PLUS_Y", -1.0), ("MINUS_Y", 1.0), ("MINUS_X", 2.0)];
    let rotations = [("", 0.0), ("ABOUT_X", 1.0), ("ABOUT_X", -1.0), ("ABOUT_Y", 1.0), ("ABOUT_Y", -1.0), ("ABOUT_Z", 1.0), ("ABOUT_Z", -1.0), ("ABOUT_X", 2.0), ("ABOUT_Y", 2.0)];
    let mut best: Option<(usize, bool, usize, usize)> = None;
    for flip in [true, false] {
        for (qi, q) in quarters.iter().enumerate() {
            for (ri, r) in rotations.iter().enumerate() {
                let (mut cx, mut cz) = (DVec3::X, DVec3::Z);
                if flip {
                    cz = turn(cx, std::f64::consts::PI, cz);
                }
                cx = turn(cz, q.1 * std::f64::consts::FRAC_PI_2, cx);
                let axis = match r.0 {
                    "ABOUT_X" => cx,
                    "ABOUT_Y" => cz.cross(cx),
                    _ => cz,
                };
                let a = r.1 * std::f64::consts::FRAC_PI_2;
                let (rx, rz) = (turn(axis, a, cx), turn(axis, a, cz));
                let cost = usize::from(flip) + usize::from(q.1 != 0.0) + 2 * usize::from(r.1 != 0.0);
                if rx.distance(x) < 1e-9 && rz.distance(z) < 1e-9 && best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, flip, qi, ri));
                }
            }
        }
    }
    let (_, flip, qi, ri) = best?;
    let (q, r) = (quarters[qi], rotations[ri]);
    let mut cz = DVec3::Z;
    if flip {
        cz = -cz;
    }
    let cx = turn(cz, q.1 * std::f64::consts::FRAC_PI_2, DVec3::X);
    let mut p = Map::new();
    p.insert("originQuery".into(), json!(["origin"]));
    p.insert("transform".into(), json!(true));
    for (k, c) in ["translationX", "translationY", "translationZ"].iter().zip([o.dot(cx), o.dot(cz.cross(cx)), o.dot(cz)]) {
        p.insert((*k).into(), json!(format!("{} mm", (c * 1e9).round() / 1e9 + 0.0)));
    }
    if flip {
        p.insert("flipPrimary".into(), json!(true));
    }
    if q.1 != 0.0 {
        p.insert("secondaryAxisType".into(), json!(q.0));
    }
    if r.1 != 0.0 {
        p.insert("rotationType".into(), json!(r.0));
        p.insert("rotation".into(), json!(format!("{} deg", r.1 * 90.0)));
    }
    Some(p)
}

/// A sketch's frame ([origin, x, y]) from where its curves' ends and points (`sketch`'s entities, in its own coordinates)
/// lie in live's sketch bodies (`bodies`: `{ "bodies": [{ "vertices": [{ "point" }] }] }`): the plane through those points,
/// turned and moved in it (or mirrored) so every one of the sketch's points lands on one of live's. `None` when they
/// don't all land, or are too few to tell.
fn frame_from_bodies(sketch: &Value, bodies: &Value) -> Option<[[f64; 3]; 3]> {
    use glam::{DVec2, DVec3};
    const TOL: f64 = 1e-6;
    let mut local: Vec<DVec2> = Vec::new();
    let add = |p: DVec2, to: &mut Vec<DVec2>| {
        if !to.iter().any(|q| q.distance(p) < TOL) {
            to.push(p);
        }
    };
    // (Construction geometry isn't in live's sketch bodies.)
    for e in sketch["entities"].as_array()?.iter().filter(|e| e["isConstruction"] != true) {
        if e["btType"].as_str().is_some_and(|t| t.starts_with("BTMSketchPoint")) {
            if let (Some(x), Some(y)) = (e["x"].as_f64(), e["y"].as_f64()) {
                add(DVec2::new(x, y), &mut local);
            }
            continue;
        }
        let Some(poly) = sampled(e) else { continue };
        let (a, b) = (DVec2::from(poly[0]), DVec2::from(poly[poly.len() - 1]));
        if a.distance(b) > TOL {
            add(a, &mut local);
            add(b, &mut local);
        }
    }
    let mut world: Vec<DVec3> = Vec::new();
    for v in bodies["bodies"].as_array()?.iter().flat_map(|b| b["vertices"].as_array().into_iter().flatten()) {
        let p = DVec3::from(f3(&v["point"])?);
        if !world.iter().any(|q| q.distance(p) < TOL) {
            world.push(p);
        }
    }
    if local.len() < 3 || world.len() < local.len() {
        return None;
    }
    // Live's plane: its farthest two points and the one farthest off their line.
    let (i, j) = (0..world.len()).flat_map(|i| (i + 1..world.len()).map(move |j| (i, j))).max_by(|a, b| world[a.0].distance(world[a.1]).total_cmp(&world[b.0].distance(world[b.1])))?;
    let u = (world[j] - world[i]).normalize();
    let off = |p: DVec3| (p - world[i]).reject_from_normalized(u).length();
    let k = (0..world.len()).max_by(|a, b| off(world[*a]).total_cmp(&off(world[*b])))?;
    if off(world[k]) < 1e-5 {
        return None;
    }
    // The sketch's normal: its region faces' (live's sketch faces face along it), else either way.
    let given = bodies["bodies"].as_array()?.iter().flat_map(|b| b["faces"].as_array().into_iter().flatten()).find_map(|f| f3(&f["surface"]["normal"])).map(|m| DVec3::from(m).normalize());
    let n = given.unwrap_or_else(|| u.cross(world[k] - world[i]).normalize());
    let v = n.cross(u);
    if world.iter().any(|p| (*p - world[i]).dot(n).abs() > TOL) {
        return None;
    }
    let flat: Vec<DVec2> = world.iter().map(|p| DVec2::new((*p - world[i]).dot(u), (*p - world[i]).dot(v))).collect();
    // The sketch's farthest pair, onto each pair of live's as far apart.
    let (a, b) = (0..local.len()).flat_map(|i| (i + 1..local.len()).map(move |j| (i, j))).max_by(|x, y| local[x.0].distance(local[x.1]).total_cmp(&local[y.0].distance(local[y.1])))?;
    let span = local[a].distance(local[b]);
    // Every frame that fits; a symmetric sketch fits turned (or mirrored) too, and then which is live's can't be told
    // (one curve's middle would land on another's), so none.
    let mut fits: Vec<[[f64; 3]; 3]> = Vec::new();
    for (p, q) in (0..flat.len()).flat_map(|p| (0..flat.len()).map(move |q| (p, q))).filter(|(p, q)| p != q && (flat[*p].distance(flat[*q]) - span).abs() < TOL) {
        for mirror in [false, true].into_iter().filter(|m| !*m || given.is_none()) {
            let m = |w: DVec2| if mirror { DVec2::new(w.x, -w.y) } else { w };
            let turn = (flat[q] - flat[p]).to_angle() - (m(local[b]) - m(local[a])).to_angle();
            let rot = DVec2::from_angle(turn);
            let place = |w: DVec2| flat[p] + rot.rotate(m(w) - m(local[a]));
            if !local.iter().all(|w| flat.iter().any(|f| f.distance(place(*w)) < TOL)) {
                continue;
            }
            let (o, x, y) = (place(DVec2::ZERO), place(DVec2::X) - place(DVec2::ZERO), place(DVec2::Y) - place(DVec2::ZERO));
            let to3 = |c: DVec2| c.x * u + c.y * v;
            let frame: [[f64; 3]; 3] = [(world[i] + to3(o)).into(), to3(x).into(), to3(y).into()];
            let same = |f: &[[f64; 3]; 3]| f.iter().zip(&frame).all(|(a, b)| DVec3::from(*a).distance(DVec3::from(*b)) < TOL);
            if !fits.iter().any(same) {
                fits.push(frame);
            }
        }
    }
    match fits.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// An Onshape sketch curve as a polyline in its sketch plane (metres).
fn sampled(e: &Value) -> Option<Vec<[f64; 2]>> {
    let g = &e["geometry"];
    let num = |k: &str| g[k].as_f64().unwrap_or(0.0);
    match g["btType"].as_str()?.split('-').next()? {
        "BTCurveGeometryLine" => {
            let (t0, t1) = (e["startParam"].as_f64()?, e["endParam"].as_f64()?);
            let (px, py, dx, dy) = (num("pntX"), num("pntY"), num("dirX"), num("dirY"));
            Some(vec![[px + t0 * dx, py + t0 * dy], [px + t1 * dx, py + t1 * dy]])
        }
        "BTCurveGeometryCircle" => {
            let (cx, cy, r, xd, yd) = (num("xCenter"), num("yCenter"), num("radius"), num("xDir"), num("yDir"));
            let sense = if g["clockwise"].as_bool() == Some(true) { -1.0 } else { 1.0 };
            let (t0, t1) = arc_span(e).unwrap_or((0.0, std::f64::consts::TAU));
            Some(
                (0..=64)
                    .map(|i| {
                        let a = sense * (t0 + (t1 - t0) * i as f64 / 64.0);
                        let (c, s) = (a.cos(), a.sin());
                        [cx + r * (c * xd - s * yd), cy + r * (c * yd + s * xd)]
                    })
                    .collect(),
            )
        }
        "BTCurveGeometryEllipse" => {
            let (cx, cy, a, b, xd, yd) = (num("xCenter"), num("yCenter"), g["majorRadius"].as_f64().or(g["radius"].as_f64()).unwrap_or(0.0), num("minorRadius"), num("xDir"), num("yDir"));
            let sense = if g["clockwise"].as_bool() == Some(true) { -1.0 } else { 1.0 };
            let (t0, t1) = arc_span(e).unwrap_or((0.0, std::f64::consts::TAU));
            Some(
                (0..=64)
                    .map(|i| {
                        let t = t0 + (t1 - t0) * i as f64 / 64.0;
                        let (c, s) = (t.cos(), sense * t.sin());
                        [cx + a * c * xd - b * s * yd, cy + a * c * yd + b * s * xd]
                    })
                    .collect(),
            )
        }
        // A conic: the rational quadratic Bézier of its start, control and end, the control's weight rho / (1 - rho).
        "BTCurveGeometryConic" => {
            let p: Vec<f64> = g["points"].as_array()?.iter().filter_map(Value::as_f64).collect();
            let rho = g["rho"].as_f64()?;
            if p.len() != 6 || !(0.0..1.0).contains(&rho) {
                return None;
            }
            let w = rho / (1.0 - rho);
            Some(
                (0..=16)
                    .map(|i| {
                        let t = i as f64 / 16.0;
                        let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t) * w, t * t);
                        let d = a + b + c;
                        [(a * p[0] + b * p[2] + c * p[4]) / d, (a * p[1] + b * p[3] + c * p[5]) / d]
                    })
                    .collect(),
            )
        }
        // Splines through their fit or control points: enough to tell which
        // side of them a region lies.
        "BTCurveGeometryInterpolatedSpline" | "BTCurveGeometryControlPointSpline" | "BTCurveGeometrySpline" => {
            let key = if g["interpolationPoints"].is_array() { "interpolationPoints" } else { "controlPoints" };
            let flat: Vec<f64> = g[key].as_array()?.iter().filter_map(Value::as_f64).collect();
            let mut poly: Vec<[f64; 2]> = flat.chunks(2).map(|c| [c[0], c[1]]).collect();
            // A fit spline with its end derivatives: the curve itself, finely (a region probe steps along it).
            let (d0, d1) = (glam::DVec2::new(num("startDerivativeX"), num("startDerivativeY")), glam::DVec2::new(num("endDerivativeX"), num("endDerivativeY")));
            if key == "interpolationPoints" && g["isPeriodic"].as_bool() != Some(true) && d0.length() > 0.0 && d1.length() > 0.0 && poly.len() >= 2
                && let Some(n) = noshape_sketch::nurbs::Nurbs::interpolate_with_ends(&poly.iter().map(|p| glam::DVec2::new(p[0], p[1])).collect::<Vec<_>>(), d0, d1)
            {
                let (a, b) = n.domain();
                return Some((0..=128).map(|i| n.point(a + (b - a) * i as f64 / 128.0)).map(|p| [p.x, p.y]).collect());
            }
            // A periodic one closes.
            if g["isPeriodic"].as_bool() == Some(true)
                && let Some(&first) = poly.first()
            {
                poly.push(first);
            }
            (flat.len() >= 4).then_some(poly)
        }
        _ => None,
    }
}

/// Onshape's surface / curve type names in query_entities' words.
fn our_type(t: Option<&str>) -> Option<String> {
    let t = t?.to_lowercase();
    ["plane", "cylinder", "cone", "sphere", "torus", "line", "circle", "ellipse"].contains(&t.as_str()).then_some(t)
}

/// Live's referenced geometry from the raw `bodydetails` bodies a
/// live.jsonl line carries (`bodies`): line k describes the state feature
/// k + 1 references. Faces get a point on their surface near their box
/// centre (planes: the projection; others: the box centre), edges their
/// midpoint, vertices their point.
/// Live's references: refs.jsonl over its bodies lines (its geometry wins), keeping what the bodies lines say of a
/// sketch's entity (`sketch`: c2-extension-spring's Spring 2 EQUAL to the Spring sketch's line JFN, its refs line
/// without `bodyType`).
pub fn live_refs(lines: &[Value], refs: &str) -> HashMap<(usize, String), LiveRef> {
    let mut all = refs_from_bodies(lines);
    for (key, mut r) in parse_refs(refs) {
        r.sketch |= all.get(&key).is_some_and(|b| b.sketch);
        // (A body keeps the line's word that it is a sheet: asm-robot-relations 0c3466's six imported sheets.)
        r.sheet = r.geometry.is_none() && all.get(&key).is_some_and(|b| b.kind == r.kind && b.geometry.as_deref() == Some("Surface"));
        // A body refs.jsonl gives without its type keeps the line's kind and name (c2-config-parts-screws: Extrude 1's
        // merge scope "Part 1", not the helix wire in the same box).
        if let Some(b) = all.get(&key).filter(|b| r.kind == "BODY" && b.kind == "BODY") {
            r.geometry = r.geometry.clone().or_else(|| b.geometry.clone());
            r.name = r.name.clone().or_else(|| b.name.clone());
        }
        all.insert(key, r);
    }
    all
}

pub fn refs_from_bodies(lines: &[Value]) -> HashMap<(usize, String), LiveRef> {
    // bodydetails' `{x, y, z}`, or `[x, y, z]` (live's compact fetch).
    let xyz = |v: &Value| Some([v["x"].as_f64()?, v["y"].as_f64()?, v["z"].as_f64()?]);
    let v3 = |v: &Value| xyz(v).or_else(|| f3(v));
    // A type as `{ "type": … }` or the string alone.
    let kind = |v: &Value| v["type"].as_str().or(v.as_str()).map(str::to_string);
    let mut out = HashMap::new();
    let body_ids = |l: &Value| -> Vec<String> { l["bodies"].as_array().into_iter().flatten().filter_map(|b| b["id"].as_str().map(str::to_string)).collect() };
    let held: HashMap<u64, Vec<String>> = lines.iter().filter_map(|l| Some((l["index"].as_u64()?, body_ids(l)))).collect();
    for line in lines {
        let (Some(k), Some(bodies)) = (line["index"].as_u64(), line["bodies"].as_array()) else { continue };
        let at = k as usize + 1;
        let before = k.checked_sub(1).and_then(|j| held.get(&j));
        for b in bodies {
            let part_id = b["id"].as_str().filter(|_| b["type"] != "SKETCH").map(str::to_string);
            // A sketch's line: the bodies it made are its own (not the parts
            // before it), their faces its regions.
            let sketch_body = line["type"] == "newSketch" && b["type"] != "SOLID" && b["id"].as_str().is_none_or(|id| before.is_none_or(|ids| !ids.iter().any(|x| x == id)));
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for f in b["faces"].as_array().into_iter().flatten() {
                let (Some(mn), Some(mx)) = (v3(&f["box"]["minCorner"]).or_else(|| v3(&f["box"]["min"])), v3(&f["box"]["maxCorner"]).or_else(|| v3(&f["box"]["max"]))) else { continue };
                for i in 0..3 {
                    lo[i] = lo[i].min(mn[i]);
                    hi[i] = hi[i].max(mx[i]);
                }
                let c = [(mn[0] + mx[0]) / 2.0, (mn[1] + mx[1]) / 2.0, (mn[2] + mx[2]) / 2.0];
                let s = &f["surface"];
                let surface = kind(s);
                let kind = if sketch_body { "SKETCH_REGION" } else { "FACE" };
                let mut r = LiveRef { kind: kind.into(), point: Some(c), measure: f["area"].as_f64(), geometry: our_type(surface.as_deref()), bbox: Some([mn, mx]), body: part_id.clone().filter(|_| !sketch_body), ..Default::default() };
                // The compact fetch: origin and the outward normal beside the type.
                if surface.as_deref() == Some("PLANE")
                    && s.is_string()
                    && let (Some(o), Some(n)) = (v3(&f["origin"]), v3(&f["normal"]))
                {
                    let d: f64 = (0..3).map(|i| (c[i] - o[i]) * n[i]).sum();
                    r.point = Some([c[0] - d * n[0], c[1] - d * n[1], c[2] - d * n[2]]);
                    r.normal = Some(n);
                } else if surface.as_deref() == Some("PLANE")
                    && let (Some(o), Some(n)) = (v3(&s["origin"]), v3(&s["normal"]))
                {
                    let d: f64 = (0..3).map(|i| (c[i] - o[i]) * n[i]).sum();
                    r.point = Some([c[0] - d * n[0], c[1] - d * n[1], c[2] - d * n[2]]);
                    let flip = if f["orientation"].as_bool() == Some(true) { 1.0 } else { -1.0 } * if s["isOrientedWithFace"].as_bool() == Some(false) { -1.0 } else { 1.0 };
                    r.normal = Some(n.map(|x| x * flip));
                }
                if let Some(id) = f["id"].as_str() {
                    out.insert((at, id.to_string()), r);
                }
            }
            for e in b["edges"].as_array().into_iter().flatten() {
                if let (Some(id), Some(p)) = (e["id"].as_str(), v3(&e["geometry"]["midPoint"]).or_else(|| v3(&e["midPoint"]))) {
                    let length = e["geometry"]["length"].as_f64().or(e["length"].as_f64());
                    out.insert((at, id.to_string()), LiveRef { kind: "EDGE".into(), point: Some(p), measure: length, geometry: our_type(kind(&e["curve"]).as_deref()), body: part_id.clone().filter(|_| !sketch_body), ..Default::default() });
                }
            }
            for v in b["vertices"].as_array().into_iter().flatten() {
                if let (Some(id), Some(p)) = (v["id"].as_str(), v3(&v["point"])) {
                    out.insert((at, id.to_string()), LiveRef { kind: "VERTEX".into(), point: Some(p), body: part_id.clone().filter(|_| !sketch_body), ..Default::default() });
                }
            }
            // Its box from its faces', else (bodies listed by id alone) the
            // line's part of that id.
            let part = line["parts"].as_array().into_iter().flatten().find(|p| p["partId"] == b["id"]);
            let part_box = part.and_then(|p| f3(&p["bbox"]["min"]).zip(f3(&p["bbox"]["max"])));
            let (lo, hi) = if lo[0].is_finite() { (lo, hi) } else { part_box.unwrap_or((lo, hi)) };
            if let Some(id) = b["id"].as_str()
                && lo[0].is_finite()
            {
                // Its kind in query_parts' words (c2-helical-sweep's helix: a wire in the box of the part it winds round).
                let kind = match b["type"].as_str() {
                    Some("SOLID") => Some("Solid"),
                    Some("WIRE") => Some("Wire"),
                    Some("SHEET") => Some("Surface"),
                    _ => None,
                };
                out.insert((at, id.to_string()), LiveRef { kind: "BODY".into(), point: Some([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0]), bbox: Some([lo, hi]), geometry: kind.map(str::to_string), name: part.and_then(|p| p["name"].as_str()).map(str::to_string), ..Default::default() });
            }
            // A sketch's wire body and regions (live's FeatureScript fetch).
            if b["type"] == "SKETCH" {
                for key in ["faces", "edges", "vertices"] {
                    for e in b[key].as_array().into_iter().flatten() {
                        if let Some(r) = e["id"].as_str().and_then(|id| out.get_mut(&(at, id.to_string()))) {
                            r.sketch = true;
                        }
                    }
                }
            }
        }
    }
    out
}

/// Live's sketch bodies at a studio's final state (`<element>.sketches.json`: `sketches`, each a sketch feature's
/// `featureId` and its SKETCH `bodies`, faces / edges / vertices as bodydetails') as references from each sketch's
/// feature on: its faces the sketch's regions.
/// Live's sketch bodies at the final state (`sketches.json`, live 2267: regions, edges, points) under live's own refs
/// lines. A sketch region a refs line names (refs.js's SKETCH_REGION since 11-16 01:1x, refsx.js's FACE before:
/// asm-tvc-mount studio 41b795's Extrude 1) is the sketches file's region, its area and sketch with it, with the
/// parameters live evaluated it for (asm-suspension 805e29's Extrude 1 ring).
pub fn add_sketch_refs(refs: &mut HashMap<(usize, String), LiveRef>, sketch_bodies: &Value, features: &[Value]) {
    let sketch_refs = refs_from_sketches(sketch_bodies, features);
    let regions: HashMap<&str, &LiveRef> = sketch_refs.iter().filter(|(_, r)| r.kind == "SKETCH_REGION").map(|((_, id), r)| (id.as_str(), r)).collect();
    for ((_, id), r) in refs.iter_mut().filter(|(_, r)| r.kind == "FACE" || r.kind == "SKETCH_REGION") {
        if let Some(region) = regions.get(id.as_str()) {
            let (parameters, query) = (std::mem::take(&mut r.parameters), r.query);
            *r = (*region).clone();
            r.parameters = parameters;
            r.query = query;
        }
    }
    for (key, r) in sketch_refs {
        refs.entry(key).or_insert(r);
    }
}

pub fn refs_from_sketches(file: &Value, features: &[Value]) -> HashMap<(usize, String), LiveRef> {
    let mut out = HashMap::new();
    for s in file["sketches"].as_array().into_iter().flatten() {
        let Some(k) = features.iter().position(|f| f["featureId"] == s["featureId"]) else { continue };
        // (Its plane normals are evPlane's, the faces' own: as bodydetails' with `orientation`.)
        let mut bodies = s["bodies"].clone();
        for f in bodies.as_array_mut().into_iter().flatten().flat_map(|b| b["faces"].as_array_mut().into_iter().flatten()) {
            f["orientation"] = json!(true);
        }
        let line = json!({ "index": k, "type": "newSketch", "bodies": bodies });
        let of = s["featureId"].as_str().map(str::to_string);
        out.extend(refs_from_bodies(std::slice::from_ref(&line)).into_iter().map(|(key, mut r)| {
            r.sketch_file = true;
            r.sketch_of = of.clone();
            (key, r)
        }));
    }
    out
}

/// A box in a sketch plane: (min, max).
type Box2 = ([f64; 2], [f64; 2]);

/// Onshape's own bookkeeping, not dialog parameters: the FeatureScript
/// version a feature was made with, the Fillet dialog's "defaults changed"
/// flag, a pattern's internal switch.
const INTERNAL: [&str; 3] = ["asVersion", "defaultsChanged", "computeTransformsWithoutBuiltin"];

/// Older features' parameters as today's std (and ours) has them, as
/// Onshape upgrades them: Revolve's `revolveType`, Extrude's `SYMMETRIC`
/// end, a pre-V2 Hole's, a Variable's `value`.
/// A LEGACY Hole's values that `upgrade` maps onto the V3 ones.
const LEGACY_HOLE_VALUES: [&str; 10] = ["endStyle", "holeDiameter", "cBoreDiameter", "cBoreDepth", "cSinkDiameter", "cSinkAngle", "tapDrillDiameter", "holeDepth", "tappedDepth", "style"];

fn upgrade(ty: &str, params: &mut Map<String, Value>, unknown: &mut Vec<String>) {
    let mut done = |id: &str, params: &mut Map<String, Value>| {
        unknown.retain(|u| u != id);
        params.remove(id)
    };
    match ty {
        "revolve" => {
            if let Some(t) = done("revolveType", params) {
                let t = t.as_str().unwrap_or("FULL");
                params.insert("fullRevolve".into(), json!(t == "FULL"));
                params.insert("symmetric".into(), json!(t == "SYMMETRIC"));
                if t == "TWO_DIRECTIONS" {
                    params.insert("hasStartBound".into(), json!(true));
                }
            }
        }
        // Older Extrudes: Symmetric was an end type.
        "extrude" => {
            if params.get("endBound").is_some_and(|b| b == "SYMMETRIC") {
                params.insert("endBound".into(), json!("BLIND"));
                params.insert("symmetric".into(), json!(true));
            }
        }
        // Holes before V2 (2019): unsuffixed names, the start as a flag.
        "hole" => {
            // A legacy hole (holeVersion LEGACY) runs on its unsuffixed values; the V3 ones are defaults.
            let legacy = params.get("holeVersion").is_some_and(|v| v == "LEGACY");
            if legacy && params.get("endStyle").is_some_and(|v| v == "BLIND_IN_LAST") {
                done("endStyle", params);
                params.insert("endStyleV2".into(), json!("BLIND"));
                params.insert("blindInLast".into(), json!(true));
            }
            for (old, new) in [("endStyle", "endStyleV2"), ("holeDiameter", "holeDiameterV3"), ("cBoreDiameter", "cBoreDiameterV3"), ("cBoreDepth", "cBoreDepthV3"), ("cSinkDiameter", "cSinkDiameterV3"), ("cSinkAngle", "cSinkAngleV3"), ("tapDrillDiameter", "tapDrillDiameterV3"), ("holeDepth", "holeDepthV3"), ("tappedDepth", "tappedDepthV3")] {
                if (legacy || !params.contains_key(new))
                    && let Some(v) = done(old, params)
                {
                    params.insert(new.into(), v);
                }
            }
            // (The legacy `style` goes either way: our dialog has only styleV2.)
            if let Some(v) = done("style", params)
                && (legacy || !params.contains_key("styleV2"))
            {
                params.insert("styleV2".into(), v);
            }
            done("standardBlindInLast", params);
            if !params.contains_key("isV2") {
                params.insert("isV2".into(), json!(false));
            }
            if let Some(v) = done("startFromSketch", params) {
                params.insert("startStyle".into(), json!(if v == true { "SKETCH" } else { "PART" }));
            }
        }
        // Sweeps before Profile control: a flag (std sweep.fs derives it from profileControl today).
        "sweep" => {
            if let Some(v) = done("keepProfileOrientation", params) {
                params.entry("profileControl").or_insert(json!(if v == true { "KEEP_ORIENTATION" } else { "NONE" }));
            }
        }
        // Helices before the axis type: one helixType for both (std helix.fs getHelixType, inverted).
        "helix" => {
            if let Some(t) = done("helixType", params) {
                let (axis, path) = match t.as_str().unwrap_or("TURNS") {
                    "PITCH" => ("SURFACE", "PITCH"),
                    "HEIGHT_TURNS" => ("CIRCLE", "TURNS"),
                    "HEIGHT_PITCH" => ("CIRCLE", "PITCH"),
                    "TURNS_PITCH" => ("CIRCLE", "TURNS_PITCH"),
                    _ => ("SURFACE", "TURNS"),
                };
                params.entry("axisType").or_insert(json!(axis));
                params.entry("pathType").or_insert(json!(path));
            }
        }
        // Fillets before nonCircularRadius: a conic or curvature section's radius was `radius` (c2-genesis-trunk-hanger's
        // conic "3.7", 3.5 mm).
        "fillet" => {
            if !params.contains_key("nonCircularRadius")
                && let Some(r) = params.get("radius").cloned()
            {
                params.insert("nonCircularRadius".into(), r);
            }
        }
        "assignVariable" => {
            if let Some(v) = done("value", params) {
                params.entry(variable_value_key_of(params.get("variableType").and_then(Value::as_str))).or_insert(v);
            }
        }
        _ => {}
    }
    for u in unknown.iter() {
        params.remove(u);
    }
}

/// Our Variable feature's value parameter for live's `variableType`.
fn variable_value_key_of(variable_type: Option<&str>) -> &'static str {
    match variable_type {
        Some("ANGLE") => "angleValue",
        Some("NUMBER") => "numberValue",
        Some("ANY") => "anyValue",
        _ => "lengthValue",
    }
}

/// [`variable_value_key_of`] for a live Variable feature `f`.
fn variable_value_key(f: &Value) -> &'static str {
    let ty = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "variableType").and_then(|p| p["value"].as_str());
    variable_value_key_of(ty)
}

/// Onshape's default planes in a query string (`dummyQuery(id + "Top.planeOp"…)`,
/// the compressed form's `TopplaneOp`).
fn default_plane(q: &str) -> Option<&'static str> {
    [("Top", "plane:top"), ("Front", "plane:front"), ("Right", "plane:right")].into_iter().find(|(n, _)| q.contains(&format!("{n}.planeOp")) || q.contains(&format!("{n}planeOp"))).map(|(_, p)| p)
}

/// One part's measures, SI (m, m², m³), from live.jsonl or ours.
#[derive(Clone, Debug, Default)]
pub struct PartState {
    pub name: String,
    pub body_type: String,
    pub faces: u64,
    pub edges: u64,
    pub vertices: u64,
    pub volume: Option<f64>,
    pub area: Option<f64>,
    pub volume_band: Option<[f64; 2]>,
    /// Live's exact volume (evVolume at HIGH accuracy) where massproperties' band misses it (live 2058: the drive
    /// train's 62- and 50-tooth gears).
    pub volume_high: Option<f64>,
    pub area_band: Option<[f64; 2]>,
    pub bbox: Option<[[f64; 3]; 2]>,
    /// Live's box is the web client's body bounds (its UI fetch), loose
    /// around fillets' surfaces: ours only has to lie inside it.
    pub bbox_outer: bool,
    pub centroid: Option<[f64; 3]>,
    /// Live's centroid band ([min, max] per axis), when given.
    pub centroid_band: Option<[[f64; 3]; 2]>,
    /// Faces and edges by geometry (plane, cylinder…; line, circle…; the
    /// rest "other"), when known (live: its bodydetails).
    pub face_types: Option<std::collections::BTreeMap<String, usize>>,
    pub edge_types: Option<std::collections::BTreeMap<String, usize>>,
    /// Live's lines and others counted as one where its fetch read straight edges as OTHER (docs/PARITY-SUITES.md,
    /// "Straight edges of offset faces").
    pub line_or_other: bool,
    /// Ours: whether the solid passes OCCT's shape check (`query_parts` with `check`); live's are valid.
    pub valid: Option<bool>,
    /// Ours: the area of the part's faces on other surfaces (blends' procedural surfaces, B-splines), m², whose area
    /// live measures up to 0.22 % low (docs/PARITY-SUITES.md, "Area of procedural blend faces").
    pub freeform_area: Option<f64>,
    /// Ours: the area of the part's faces a Fill made (m²), each held to [`LIVE_FILL_AREA_BAND`] of live's.
    pub fill_area: Option<f64>,
    /// Ours: the largest edge tolerance (m) and the edges' total length (m) (`query_parts`).
    pub edge_tolerance: Option<f64>,
    pub edge_length: Option<f64>,
    /// Ours under NOSHAPE_PARITY_VALIDITY: BRepCheck validity and raw face / edge / vertex counts.
    pub check: Option<String>,
}

/// Our parts as an exchange round trip may give them back (docs/PARITY-SUITES.md §3, "Reading our own files back"):
/// a volume within the largest edge tolerance `tol` times the area, an area within it times the edges' length.
/// Edges as far off their faces as that are written tolerant and refitted on reading (OCCT's approximated
/// intersections, up to 3e-5 m: 1-2e-6 of the volume), which no user sees.
pub fn within_edge_tolerance(parts: &[PartState], tol: f64) -> Vec<PartState> {
    parts
        .iter()
        .map(|p| {
            let mut p = p.clone();
            if let (Some(v), Some(a)) = (p.volume, p.area) {
                let e = tol * a;
                p.volume_band = Some(p.volume_band.map_or([v - e, v + e], |[lo, hi]| [lo.min(v - e), hi.max(v + e)]));
            }
            if let (Some(a), Some(l)) = (p.area, p.edge_length) {
                let e = tol * l;
                p.area_band = Some(p.area_band.map_or([a - e, a + e], |[lo, hi]| [lo.min(a - e), hi.max(a + e)]));
            }
            p
        })
        .collect()
}

/// How low live measures the area of procedural (OTHER) blend faces: c2-extension-spring's Curvature rounds read
/// 0.8113 / 2.4341 mm² in live where the exact arc length of live's own section (its G11 poles) gives 0.8131 / 2.4393.
pub const LIVE_FREEFORM_AREA_SHORT: f64 = 0.0022;

/// How far either way (relative) a Fill's plate face may be from live's in area, whatever its continuity: live fits
/// a 3x3-degree plate refined adaptively, not invariant under scale (onshape-research live/core/fill-plate-scale-1210:
/// the same boundary at twice the size bulges 1.987 times as far mid-plate), which no other fit reproduces (DECISIONS
/// 917fe68915, c8ff6fa401). Its status, edge kinds and face counts stay exact.
pub const LIVE_FILL_AREA_BAND: f64 = 1e-3;

/// How far either way live's evArea of a sheet may be from its exact area (relative): see [`live_parts`].
pub const LIVE_EVAREA_SHEET_BAND: f64 = 3e-4;

/// A face's or edge's geometry as the parity suite counts it (Onshape's
/// type names or ours): plane, cylinder, cone, sphere, torus; line, circle,
/// ellipse; else other.
fn geometry_kind(t: &str) -> String {
    let t = t.to_lowercase();
    if ["plane", "cylinder", "cone", "sphere", "torus", "line", "circle", "ellipse"].contains(&t.as_str()) { t } else { "other".into() }
}

/// Whether two sketch curves (sketch_get entities) cross or touch, within
/// `tol`: lines, circles and arcs (an arc as its circle); others may.
/// A text region query's face, by its IMPRINT edge: the live sketch entity the edge is derived from, the vertex that
/// bounds its piece (the two live entities meeting there and its orientation), and the face's side of the edge.
struct EdgeSide {
    edge: String,
    vertex: Option<([String; 2], f64)>,
    side: f64,
    /// Without a vertex: only a line's side is told (by live's direction).
    whole_line_only: bool,
}

fn edge_side_query(text: &str) -> Option<EdgeSide> {
    let edge = face_edge_entity(text)?;
    let side = text.rfind("]])]").and_then(|end| text[..end].rsplit_once(',')).and_then(|(_, n)| n.trim().parse::<f64>().ok())?;
    let entity_of = |name: &str| -> Option<String> {
        let def = text.split(&format!("var {name}=sketchEntityQuery(")).nth(1)?;
        def.split(')').next().and_then(|args| args.rsplit('"').nth(1)).map(str::to_string)
    };
    let after = &text[text.find("\"IMPRINT\",EntityType.EDGE,{")?..];
    let vertex = after.split_once("topologyDisambiguation([[").filter(|(before, _)| !before.contains("derivedFrom")).and_then(|(_, rest)| {
        let (name, rest) = rest.split_once(',')?;
        let flag: f64 = rest.split(']').next()?.trim().parse().ok()?;
        let def = text.split(&format!("var {}=makeQuery(", name.trim())).nth(1)?;
        let pair = def.split("\"INTERSECT\",EntityType.VERTEX,{\"derivedFrom\":[").nth(1)?.split(']').next()?;
        let (a, b) = pair.split_once(',')?;
        Some(([entity_of(a.trim())?, entity_of(b.trim())?], flag))
    });
    Some(EdgeSide { edge, vertex, side, whole_line_only: false })
}

/// [`edge_side_query`] of a packed region query: its first TOPOLOGY edge that names a vertex of its own (the piece of a
/// curve between two others' crossings: asm-hand-drill-pinslot's Triple Connector, a circle halved by two lines, each
/// half extruded); each as `[edge, side]`, its vertices `[vertex, flag]`.
fn packed_edge_side(p: &noshape_model::custom::host::packed::Packed) -> Option<EdgeSide> {
    use noshape_model::custom::host::packed::Packed;
    fn field<'a>(p: &'a Packed, key: &str) -> Option<&'a Packed> {
        let Packed::Map(kv) = (match p {
            Packed::Tagged(_, inner) => inner.as_ref(),
            other => other,
        }) else {
            return None;
        };
        kv.iter().find(|(k, _)| matches!(k, Packed::Str(s) if s == key)).map(|(_, v)| v)
    }
    fn text<'a>(p: &'a Packed, key: &str) -> Option<&'a str> {
        match field(p, key)? {
            Packed::Str(s) => Some(s),
            Packed::Tagged(_, v) => match v.as_ref() {
                Packed::Str(s) => Some(s),
                _ => None,
            },
            _ => None,
        }
    }
    // [entity, number] pairs of a query's TOPOLOGY disambiguation.
    fn pairs(p: &Packed) -> Vec<(&Packed, f64)> {
        let Some(Packed::Array(data)) = field(p, "disambiguationData") else { return Vec::new() };
        data.iter()
            .filter(|d| text(d, "disambiguationType") == Some("TOPOLOGY"))
            .filter_map(|d| match field(d, "entities") {
                Some(Packed::Array(groups)) => Some(groups),
                _ => None,
            })
            .flatten()
            .filter_map(|g| match g {
                Packed::Array(a) => match a.as_slice() {
                    [q, Packed::Num(n)] => Some((q, *n)),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }
    let entity = |q: &Packed| field(q, "derivedFrom").and_then(|d| text(d, "sketchEntityId")).map(str::to_string);
    let vertex = |q: &Packed| -> Option<([String; 2], f64)> {
        let (v, flag) = pairs(q).into_iter().find(|(v, _)| text(v, "queryType") == Some("INTERSECT"))?;
        let Some(Packed::Array(from)) = field(v, "derivedFrom") else { return None };
        let [a, b] = from.as_slice() else { return None };
        Some(([text(a, "sketchEntityId")?.to_string(), text(b, "sketchEntityId")?.to_string()], flag))
    };
    let edges: Vec<(&Packed, f64)> = pairs(p).into_iter().filter(|(q, _)| text(q, "queryType") == Some("IMPRINT") && text(q, "entityType") == Some("EDGE")).collect();
    // Else a whole line (asm-clamp-pattern's Trunnion: the lower half of a profile mirrored about one): its side goes by
    // which way live's line runs. (Not a whole curve of another kind: c2-fan-blade-sweep's Extrude 1 took the region
    // beside its own.)
    if let Some((q, side)) = edges.iter().find(|(q, _)| vertex(q).is_some()) {
        return Some(EdgeSide { edge: entity(q)?, vertex: vertex(q), side: *side, whole_line_only: false });
    }
    let [(q, side)] = edges.as_slice() else { return None };
    Some(EdgeSide { edge: entity(q)?, vertex: None, side: *side, whole_line_only: true })
}

/// The live sketch entity an IMPRINT edge of a text query is derived from (`"derivedFrom":subQk`, its
/// `var subQk=sketchEntityQuery(…,"<id>")`, or `"derivedFrom":sketchEntityQuery(…,"<id>")`).
fn face_edge_entity(text: &str) -> Option<String> {
    let at = text.find("\"IMPRINT\",EntityType.EDGE")?;
    let from = &text[at..][text[at..].find("\"derivedFrom\":")? + 14..];
    let last_quoted = |q: &str| q.split(')').next().and_then(|args| args.rsplit('"').nth(1)).map(str::to_string);
    if let Some(rest) = from.strip_prefix("sketchEntityQuery(") {
        return last_quoted(rest);
    }
    let name: String = from.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    let def = text.split(&format!("var {name}=sketchEntityQuery(")).nth(1)?;
    last_quoted(def)
}

fn curves_meet(a: &Value, b: &Value, tol: f64) -> bool {
    let p = |v: &Value| Some(glam::DVec2::new(v[0].as_f64()?, v[1].as_f64()?));
    let circle = |e: &Value| -> Option<(glam::DVec2, f64)> {
        let c = p(&e["center"])?;
        Some((c, e["radius"].as_f64().or_else(|| Some(p(&e["start"])?.distance(c)))?))
    };
    let segment = |e: &Value| Some((p(&e["start"])?, p(&e["end"])?));
    let to_segment = |q: glam::DVec2, (s, t): (glam::DVec2, glam::DVec2)| {
        let d = t - s;
        let u = ((q - s).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0);
        q.distance(s + d * u)
    };
    match (a["type"].as_str(), b["type"].as_str()) {
        (Some("line"), Some("line")) => {
            let (Some(x), Some(y)) = (segment(a), segment(b)) else { return true };
            let cross = |o: glam::DVec2, p: glam::DVec2, q: glam::DVec2| (p - o).perp_dot(q - o);
            let proper = cross(x.0, x.1, y.0) * cross(x.0, x.1, y.1) < 0.0 && cross(y.0, y.1, x.0) * cross(y.0, y.1, x.1) < 0.0;
            proper || [to_segment(y.0, x), to_segment(y.1, x), to_segment(x.0, y), to_segment(x.1, y)].iter().any(|d| *d <= tol)
        }
        (Some("line"), Some("circle" | "arc")) | (Some("circle" | "arc"), Some("line")) => {
            let (l, c) = if a["type"] == "line" { (a, b) } else { (b, a) };
            let (Some(seg), Some((c, r))) = (segment(l), circle(c)) else { return true };
            to_segment(c, seg) <= r + tol && seg.0.distance(c).max(seg.1.distance(c)) >= r - tol
        }
        (Some("circle" | "arc"), Some("circle" | "arc")) => {
            let (Some((c1, r1)), Some((c2, r2))) = (circle(a), circle(b)) else { return true };
            let d = c1.distance(c2);
            d <= r1 + r2 + tol && d >= (r1 - r2).abs() - tol
        }
        _ => true,
    }
}

/// Live's parts of one live.jsonl line.
pub fn live_parts(line: &Value) -> Vec<PartState> {
    let band = |v: &Value| v.as_array().and_then(|a| Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?]));
    // Its bodydetails body (by part id): faces and edges by geometry. Not from the UI-method fetch (its lines carry
    // `settle_ms`): it calls a face PLANE when its display triangles all face one way (c2-sm-louver's bends, skasm
    // 11-08: cylinders R 1.628 in live's exact read): not known there, not compared.
    let ui_fetch = line.get("settle_ms").is_some();
    let types = |p: &Value, list: &str, field: &str| {
        if ui_fetch {
            return None;
        }
        let body = line["bodies"].as_array()?.iter().find(|b| b["id"] == p["partId"])?;
        let mut m = std::collections::BTreeMap::new();
        for x in body[list].as_array()? {
            // `{"type": "PLANE", …}`, or the type alone in later fetches
            // ("undefined" there: not known, not compared).
            let t = x[field]["type"].as_str().or(x[field].as_str()).filter(|t| *t != "undefined")?;
            *m.entry(geometry_kind(t)).or_default() += 1;
        }
        Some(m)
    };
    // Live's two measures of a part's area (evArea or massproperties, and the sum of its faces' own areas) can disagree
    // (c2-surf-intro-offset Surface 2: 21432.05 against 21417.71 mm²): the band spans both, each with the same
    // tolerance (ruling 500011330e; the UI fetch's face areas are its display mesh's). Only when live lists every face
    // of the part with its area.
    let faces_area = |p: &Value| {
        let body = line["bodies"].as_array()?.iter().find(|b| b["id"] == p["partId"])?;
        let faces = body["faces"].as_array()?;
        if faces.is_empty() || faces.len() as u64 != p["faces"].as_u64()? {
            return None;
        }
        faces.iter().map(|f| f["area"].as_f64()).sum::<Option<f64>>()
    };
    line["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| PartState {
            name: p["name"].as_str().unwrap_or("").to_string(),
            body_type: p["bodyType"].as_str().unwrap_or("").to_lowercase(),
            faces: p["faces"].as_u64().unwrap_or(0),
            edges: p["edges"].as_u64().unwrap_or(0),
            vertices: p["vertices"].as_u64().unwrap_or(0),
            // A sheet's, wire's or point's volume (live's 0) isn't one: ours has none (c2-sm-hem-plus' derived Offset
            // surface 1, c2-config-parts-pulleys' points).
            volume: p["volume"].as_f64().filter(|_| !matches!(p["bodyType"].as_str(), Some("sheet" | "wire" | "point"))),
            area: p["area"].as_f64(),
            volume_band: band(&p["volume_band"]),
            volume_high: p["volume_high"].as_f64(),
            // A sheet's area from FeatureScript's evArea is approximate, either way of the exact one (c2-surf-workshop-knifehandle:
            // Surface 2 reads 0.074 mm² above its exact 3648.374 mm² in Sweep 1 and 0.34 mm² above its exact trimmed 1485.338 in
            // Mutual trim 1, the Handle 27 mm² (1.2e-3) below ours there): a band of 3e-4 each way (lead's ruling).
            area_band: {
                let base = band(&p["area_band"]).or_else(|| {
                    let a = p["area"].as_f64().filter(|_| p["bodyType"].as_str() == Some("sheet") && p["areaFrom"].as_str() == Some("FS evArea"))?;
                    Some([a * (1.0 - LIVE_EVAREA_SHEET_BAND), a * (1.0 + LIVE_EVAREA_SHEET_BAND)])
                });
                match (p["area"].as_f64(), faces_area(p)) {
                    (Some(a), Some(s)) if (s - a).abs() > 1e-6 * a.abs() => {
                        let [lo, hi] = base.unwrap_or([a, a]);
                        let t = ((hi - lo) / (2.0 * a.abs().max(1e-30))).max(1e-6);
                        Some([lo.min(s * (1.0 - t)), hi.max(s * (1.0 + t))])
                    }
                    _ => base,
                }
            },
            bbox: f3(&p["bbox"]["min"]).zip(f3(&p["bbox"]["max"])).map(|(a, b)| [a, b]),
            // The UI fetch: its parts' centroids are massproperties' exact
            // [0, 0, 0] (no material), a sheet's none (its box the control
            // points' bounds: cf-curve-pattern-normal's B-spline surface).
            bbox_outer: line["looseBoxes"].as_bool() == Some(true) || f3(&p["centroid"]).is_none_or(|c| c == [0.0; 3]),
            // massproperties gives exactly [0, 0, 0] for a part without a
            // material (live README; every part of the UI fetch): not known.
            centroid: f3(&p["centroid"]).filter(|c| *c != [0.0; 3]),
            centroid_band: p["centroid_band"].as_array().and_then(|b| Some([f3(b.first()?)?, f3(b.get(1)?)?])),
            face_types: types(p, "faces", "surface"),
            edge_types: types(p, "edges", "curve"),
            freeform_area: None,
            fill_area: None,
            edge_tolerance: None,
            edge_length: None,
            check: None,
            line_or_other: false,
            valid: None,
        })
        .collect()
}

/// Our parts now, SI.
/// Our parts as live's Part Studio row lists them: composite parts only where `composites` (live's row has one); else a
/// closed composite as the parts it consumed and an open one not at all (its parts are listed already).
pub fn our_parts(t: &mut Translator, composites: bool) -> Result<Vec<PartState>, String> {
    let r = t.call("query_parts", json!({ "check": true }))?;
    // Faces and edges by geometry, per part.
    let mut types = |list: &str, field: &str| -> HashMap<String, std::collections::BTreeMap<String, usize>> {
        let mut out: HashMap<String, std::collections::BTreeMap<String, usize>> = HashMap::new();
        if let Ok(e) = t.call("query_entities", json!({ "kind": list, "limit": 100000 })) {
            for x in e[list].as_array().into_iter().flatten() {
                *out.entry(x["part"].as_str().unwrap_or("").to_string()).or_default().entry(geometry_kind(x[field].as_str().unwrap_or(""))).or_default() += 1;
            }
        }
        out
    };
    let (faces, edges) = (types("faces", "surface"), types("edges", "curve"));
    // The Fills, by name.
    let fills: Vec<String> = t
        .call("feature_list", json!({}))
        .ok()
        .and_then(|l| l["features"].as_array().cloned())
        .into_iter()
        .flatten()
        .filter(|f| f["type"] == "fill")
        .filter_map(|f| f["name"].as_str().map(str::to_string))
        .collect();
    // The area of each part's faces on other surfaces, and of those a Fill made.
    let (mut freeform, mut filled): (HashMap<String, f64>, HashMap<String, f64>) = Default::default();
    if let Ok(e) = t.call("query_entities", json!({ "kind": "faces", "limit": 100000 })) {
        let k = per_unit(&e["units"]);
        for x in e["faces"].as_array().into_iter().flatten() {
            let (part, area) = (x["part"].as_str().unwrap_or("").to_string(), x["area"].as_f64().unwrap_or(0.0) * k * k);
            if x["created_by"].as_str().is_some_and(|c| fills.iter().any(|f| f == c)) {
                *filled.entry(part.clone()).or_default() += area;
            }
            if geometry_kind(x["surface"].as_str().unwrap_or("")) == "other" {
                *freeform.entry(part).or_default() += area;
            }
        }
    }
    // (Not the in-context entities' stand-ins: no parts in live, deleted after the last feature.)
    let helpers: Vec<String> = t.context_helpers.iter().map(|h| format!("body:{}.", h.trim_start_matches("feature:"))).collect();
    Ok(parts_from_query(&r)
        .into_iter()
        .zip(r["parts"].as_array().into_iter().flatten())
        .filter(|(_, p)| !p["id"].as_str().is_some_and(|id| helpers.iter().any(|h| id.starts_with(h.as_str()))))
        .flat_map(|(mut s, p)| {
            if p["kind"] == "Composite" && !composites {
                return parts_from_query(&json!({ "units": r["units"], "parts": p["members"] }));
            }
            s.face_types = p["id"].as_str().map(|id| faces.get(id).cloned().unwrap_or_default());
            s.edge_types = p["id"].as_str().map(|id| edges.get(id).cloned().unwrap_or_default());
            s.freeform_area = p["id"].as_str().map(|id| freeform.get(id).copied().unwrap_or(0.0));
            s.fill_area = p["id"].as_str().and_then(|id| filled.get(id).copied());
            vec![s]
        })
        .collect())
}

/// The parts of a `query_parts` answer, SI (faces and edges by geometry not known).
pub fn parts_from_query(r: &Value) -> Vec<PartState> {
    let k = per_unit(&r["units"]);
    let at = |v: &Value| f3(v).map(|p| p.map(|c| c * k));
    r["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| PartState {
            name: p["name"].as_str().unwrap_or("").to_string(),
            body_type: match p["kind"].as_str().unwrap_or("") {
                "Solid" => "solid",
                "Surface" => "sheet",
                "Curve" | "Wire" => "wire",
                "Composite" => "composite",
                o => o,
            }
            .to_string(),
            // Live's fetch reads no topology of a composite part (its members have it: asm-infento-subs 1dc32b's Large
            // wheel asm, 0/0/0).
            faces: p["faces"].as_u64().filter(|_| p["kind"] != "Composite").unwrap_or(0),
            edges: p["edges"].as_u64().filter(|_| p["kind"] != "Composite").unwrap_or(0),
            vertices: p["vertices"].as_u64().filter(|_| p["kind"] != "Composite").unwrap_or(0),
            volume: p["volume"].as_f64().map(|v| v * k * k * k),
            area: p["surface_area"].as_f64().map(|a| a * k * k),
            volume_band: None,
            volume_high: None,
            area_band: None,
            bbox: at(&p["bounding_box"]["min"]).zip(at(&p["bounding_box"]["max"])).map(|(a, b)| [a, b]),
            bbox_outer: false,
            centroid: at(&p["centroid"]),
            centroid_band: None,
            face_types: None,
            edge_types: None,
            freeform_area: None,
            fill_area: None,
            edge_tolerance: p["edge_tolerance"].as_f64().map(|t| t * k),
            edge_length: p["edge_length"].as_f64().map(|l| l * k),
            check: p["check"].as_str().map(str::to_string),
            line_or_other: false,
            valid: p["valid"].as_bool(),
        })
        .collect()
}

/// Parts as live reports an import (the exchange suite's live-self.json / live-ours.json, docs/PARITY-SUITES.md
/// §3): `{"parts": [{"name", "bodyType", "faces", "edges", "vertices", "volume" mm³, "volume_band" [lo, hi] mm³,
/// "area" mm², "area_band"}]}`, SI. `mesh`: a mesh body's counts aren't compared (zero).
pub fn parts_from_live_import(v: &Value, mesh: bool) -> Vec<PartState> {
    let n = |x: &Value| if mesh { 0 } else { x.as_u64().unwrap_or(0) };
    let band = |x: &Value, k: f64| x.as_array().and_then(|a| Some([a.first()?.as_f64()? * k, a.get(1)?.as_f64()? * k]));
    v["parts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| PartState {
            name: p["name"].as_str().unwrap_or("").to_string(),
            body_type: if mesh { String::new() } else { p["bodyType"].as_str().unwrap_or("").to_lowercase() },
            faces: n(&p["faces"]),
            edges: n(&p["edges"]),
            vertices: n(&p["vertices"]),
            volume: p["volume"].as_f64().map(|x| x * 1e-9),
            area: p["area"].as_f64().map(|x| x * 1e-6),
            volume_band: band(&p["volume_band"], 1e-9),
            volume_high: None,
            area_band: band(&p["area_band"], 1e-6),
            bbox: None,
            bbox_outer: false,
            centroid: None,
            centroid_band: None,
            face_types: None,
            edge_types: None,
            freeform_area: None,
            fill_area: None,
            edge_tolerance: None,
            edge_length: None,
            check: None,
            line_or_other: false,
            valid: None,
        })
        .collect()
}

/// How ours differs from live after a feature (empty: it matches). Parts
/// are paired by volume and box; counts exact, volume and area within live's
/// band or 1e-6 relative, centroids and boxes within 1e-6 m.
/// Live's import of its own export (`own`) where it loses detail against its model (`model`, its Parasolid import):
/// part for part (by volume, within 1 %: a STEP's approximated sweep) as many faces, edges and vertices or more, some
/// more (live's STEP of cf-hose-routing splits its tubes' ring edges: 12/16/8 for the model's 12/12/0). Then what ours
/// is held to: the model's counts, the import's volume and area. Not a target to split them as live does.
pub fn model_topology(own: &[PartState], model: &[PartState]) -> Option<Vec<PartState>> {
    if own.len() != model.len() || own.is_empty() {
        return None;
    }
    let by_volume = |v: &[PartState]| {
        let mut v: Vec<PartState> = v.to_vec();
        v.sort_by(|a, b| a.volume.unwrap_or(0.0).total_cmp(&b.volume.unwrap_or(0.0)));
        v
    };
    let (mut a, b) = (by_volume(own), by_volume(model));
    let close = |x: &PartState, y: &PartState| {
        let (u, v) = (x.volume.unwrap_or(0.0), y.volume.unwrap_or(0.0));
        (u - v).abs() <= 1e-2 * v.abs()
    };
    if !a.iter().zip(&b).all(|(o, m)| close(o, m) && o.faces >= m.faces && o.edges >= m.edges && o.vertices >= m.vertices) {
        return None;
    }
    if a.iter().zip(&b).all(|(o, m)| (o.faces, o.edges, o.vertices) == (m.faces, m.edges, m.vertices)) {
        return None;
    }
    for (o, m) in a.iter_mut().zip(&b) {
        (o.faces, o.edges, o.vertices) = (m.faces, m.edges, m.vertices);
        o.face_types = m.face_types.clone();
        o.edge_types = m.edge_types.clone();
    }
    Some(a)
}

pub fn differences(live: &[PartState], ours: &[PartState]) -> Vec<String> {
    let mut out = Vec::new();
    if live.len() != ours.len() {
        out.push(format!("{} parts, live {}", ours.len(), live.len()));
    }
    let mut free: Vec<&PartState> = ours.iter().collect();
    for l in live {
        // Ours for live's: a body of its kind (a sweep's sheet lies along its path's wire, both of no volume:
        // c2-surf-workshop-manualblend's Sweep 2), the same volume (within 1e-6: a pattern's instances tie), then the
        // nearest box. Sheets (no volume) by the nearest area before the box: live's boxes aren't tight
        // (c2-surf-workshop-bezier's two boundary surfaces, their boxes within 4 mm).
        let d = |p: &PartState| {
            let (a, b) = (p.volume.unwrap_or(0.0), l.volume.unwrap_or(0.0));
            let volume = (a - b).abs() / b.abs().max(1e-12);
            let area = match (p.area, l.area) {
                (Some(x), Some(y)) if b.abs() < 1e-15 => (x - y).abs() / y.abs().max(1e-12),
                _ => 0.0,
            };
            let apart = p.bbox.zip(l.bbox).map_or(0.0, |(x, y)| (0..2).flat_map(|c| (0..3).map(move |i| (x[c][i] - y[c][i]).powi(2))).sum::<f64>().sqrt());
            let tie = |r: f64| if r < 1e-6 { 0.0 } else { r };
            // (Within live's volume band a tie too: c2-sm-louver's louvers in a mesh, 398754 and 398729 mm³ for 398783.)
            let banded = p.bbox.is_some() && l.bbox.is_some() && l.volume_band.is_some_and(|[lo, hi]| (lo..=hi).contains(&a));
            (if p.body_type == l.body_type { 0.0 } else { 1.0 }, if banded { 0.0 } else { tie(volume) }, tie(area), apart)
        };
        let Some(i) = (0..free.len()).min_by(|a, b| d(free[*a]).partial_cmp(&d(free[*b])).unwrap_or(std::cmp::Ordering::Equal)) else {
            continue;
        };
        let o = free.remove(i);
        let who = if l.name.is_empty() { "a part".to_string() } else { format!("\"{}\"", l.name) };
        if !l.body_type.is_empty() && o.body_type != l.body_type {
            out.push(format!("{who}: a {} body, live {}", o.body_type, l.body_type));
        }
        // (Live's solids are valid: an invalid one of ours is a difference even where its counts are live's.)
        if o.valid == Some(false) {
            out.push(format!("{who}: not a valid solid (OCCT's shape check)"));
        }
        if (o.faces, o.edges, o.vertices) != (l.faces, l.edges, l.vertices) {
            out.push(format!("{who}: {}/{}/{} faces/edges/vertices, live {}/{}/{}", o.faces, o.edges, o.vertices, l.faces, l.edges, l.vertices));
        } else {
            // The same counts: the same kinds of faces and edges.
            let show = |m: &std::collections::BTreeMap<String, usize>| m.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ");
            if let (Some(a), Some(b)) = (&o.face_types, &l.face_types)
                && a != b
            {
                out.push(format!("{who}: faces {}, live {}", show(a), show(b)));
            }
            let merged = |m: &std::collections::BTreeMap<String, usize>| {
                let mut m = m.clone();
                if l.line_or_other && let Some(n) = m.remove("line") {
                    *m.entry("other".into()).or_default() += n;
                }
                m
            };
            if let (Some(a), Some(b)) = (&o.edge_types, &l.edge_types)
                && merged(a) != merged(b)
            {
                out.push(format!("{who}: edges {}, live {}", show(a), show(b)));
            }
        }
        // Only what live gives is compared.
        let within = |ours: Option<f64>, live: f64, band: Option<[f64; 2]>| {
            let Some(ours) = ours else { return false };
            let tol = 1e-6 * live.abs().max(1e-12);
            band.is_some_and(|[lo, hi]| ours >= lo - tol && ours <= hi + tol) || (ours - live).abs() <= tol
        };
        if let Some(v) = l.volume
            && !within(o.volume, v, l.volume_band)
            && !l.volume_high.is_some_and(|h| within(o.volume, h, None))
        {
            out.push(format!("{who}: volume {:.6} mm³, live {:.6}", o.volume.unwrap_or(f64::NAN) * 1e9, v * 1e9));
        }
        // (Widened above by how low live measures our faces on other surfaces: PARITY-SUITES.md.)
        // (And either way by live's plate fit of Fill faces: [`LIVE_FILL_AREA_BAND`].)
        let short = o.freeform_area.unwrap_or(0.0) * LIVE_FREEFORM_AREA_SHORT;
        let plate = o.fill_area.unwrap_or(0.0) * LIVE_FILL_AREA_BAND;
        if let Some(a) = l.area
            && !within(o.area, a, Some(l.area_band.unwrap_or([a, a])).map(|[lo, hi]| [lo - plate, hi + short + plate]))
        {
            out.push(format!("{who}: area {:.6} mm², live {:.6}", o.area.unwrap_or(f64::NAN) * 1e6, a * 1e6));
        }
        // Where live's mass properties are approximate (it gives a volume band), its centroid is as uncertain: the
        // band's relative half-width times the part's extent each way (c2-rings-loft's ring: our area is the exact
        // 136.82166 mm² of its profile, live's volume 7e-5 short, its centroid 2 µm off; band ±0.16 %). A composite
        // has no box of live's: ours (asm-infento-subs 1dc32b's Large wheel asm: live's -4.1 µm against the -9.07 µm
        // its own tyre and hub give, ours -9.03 µm).
        let centroid_tol = |j: usize| {
            let rel = l.volume_band.zip(l.volume).map_or(0.0, |([lo, hi], v)| (hi - lo) / 2.0 / v.abs().max(1e-30));
            l.bbox.or(o.bbox).map_or(1e-6, |b| (rel * (b[1][j] - b[0][j])).max(1e-6))
        };
        if let (Some(a), Some(b)) = (o.centroid, l.centroid)
            && (0..3).any(|j| (a[j] - b[j]).abs() > centroid_tol(j) && !l.centroid_band.is_some_and(|[lo, hi]| a[j] >= lo[j] - 1e-9 && a[j] <= hi[j] + 1e-9))
        {
            out.push(format!("{who}: centroid {:?} mm, live {:?}", a.map(|c| c * 1e3), b.map(|c| c * 1e3)));
        }
        // A free-form part (B-spline faces, ours or live's): live's box is its poles' and display mesh's bounds
        // (cf-surface-pattern's Thicken 1: its surface's poles 3.3 mm past its edge, the offset side 0.013-0.018 mm
        // inside ours; volume and area within 0.02 %): ours inside it, within 2e-4 of its diagonal.
        let freeform = [&o.face_types, &l.face_types].iter().any(|t| t.as_ref().is_some_and(|m| m.get("other").is_some_and(|&n| n > 0)));
        let outer = l.bbox_outer || freeform;
        let off = |a: [[f64; 3]; 2], b: [[f64; 3]; 2], j: usize| if outer { (b[0][j] - a[0][j]).max(a[1][j] - b[1][j]) } else { (a[0][j] - b[0][j]).abs().max((a[1][j] - b[1][j]).abs()) };
        let slack = |b: [[f64; 3]; 2]| if freeform { (2e-4 * (0..3).map(|j| (b[1][j] - b[0][j]).powi(2)).sum::<f64>().sqrt()).max(1e-6) } else { 1e-6 };
        if let (Some(a), Some(b)) = (o.bbox, l.bbox)
            && (0..3).any(|j| off(a, b, j) > slack(b))
            && !loose_box(o, l, a, b)
        {
            out.push(format!("{who}: box {:?} mm, live {:?}", a.map(|p| p.map(|c| c * 1e3)), b.map(|p| p.map(|c| c * 1e3))));
        }
    }
    // Ours that live doesn't have: which they are.
    for o in free {
        let name = if o.name.is_empty() { "a part" } else { &o.name };
        out.push(format!("not in live: \"{name}\" ({} body, {}/{}/{} faces/edges/vertices, volume {:.6} mm³)", o.body_type, o.faces, o.edges, o.vertices, o.volume.unwrap_or(f64::NAN) * 1e9));
    }
    out
}

/// Live's box reaching past ours by more than the part's material can: the same faces, edges and vertices, and a volume
/// and area too near ours for anything to stand out that far (asm-infento-subs 1dc32b's Large wheel tyre: live's box is
/// ±169 mm until Boolean 2 cuts its treads, ±171.77 after it).
fn loose_box(ours: &PartState, live: &PartState, a: [[f64; 3]; 2], b: [[f64; 3]; 2]) -> bool {
    let past: Vec<f64> = (0..3).flat_map(|j| [a[0][j] - b[0][j], b[1][j] - a[1][j]]).collect();
    if past.iter().any(|&h| h < -1e-6) || (ours.faces, ours.edges, ours.vertices) != (live.faces, live.edges, live.vertices) {
        return false;
    }
    let reach = past.into_iter().filter(|&h| h > 1e-6).fold(f64::INFINITY, f64::min);
    let near = |x: Option<f64>, y: Option<f64>, most: f64| x.zip(y).is_some_and(|(x, y)| (x - y).abs() <= most);
    near(ours.volume, live.volume, reach.powi(3)) && near(ours.area, live.area, reach.powi(2) / 10.0)
}

/// One assembly rebuilt from live's files (docs/PARITY-SUITES.md §1,
/// assembly phase; layout of REQUESTS 1842): its Part Studios translated into
/// tabs, the instances inserted, fixed and placed where live has them, the
/// mates added between the same connectors; then each occurrence and mate
/// compared with live.
#[derive(Debug, Default)]
pub struct AssemblyResult {
    pub occurrences: usize,
    pub occurrences_matching: usize,
    pub mates: usize,
    pub mates_matching: usize,
    /// Live's BOM rows (its multi-level BOM, `bom.json`) and those ours has as live (in order: indent, name,
    /// quantity, part number, description, material).
    pub bom_rows: usize,
    pub bom_matching: usize,
    /// Live's own failures ours doesn't copy (docs/DECISIONS.md 11-15), counted as live: a mate whose connectors live
    /// leaves unresolved (`mate-messages.json` `redFields`) that ours solves; an instance of a part live can't
    /// resolve (not counted).
    pub live_defects: Vec<String>,
    /// Differences, first one first.
    pub differences: Vec<String>,
    /// What wasn't translated, with the reason.
    pub untranslated: Vec<String>,
}

/// A mate end live can't resolve, as ours: a Part Studio mate connector no feature makes, so the mate reads "Mate cannot
/// resolve mate connectors." as live's.
const UNRESOLVED_CONNECTOR: &str = "mc:F0.0";

/// A live mate's connector picks as assembly_mate's a, b (c, d): a Width's first tab connector, its two width
/// connectors, its second tab connector; a Tangent's two entities (found as connectors under "<its id>/first" and
/// "/second").
fn mate_picks(f: &Value, ty: &str) -> Vec<Value> {
    let queries = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id).and_then(|p| p["queries"].as_array()).cloned().unwrap_or_default();
    match ty {
        "width" => {
            let (tabs, widths) = (queries("tabMateConnectorsQuery"), queries("widthMateConnectorsQuery"));
            [tabs.first(), widths.first(), widths.get(1), tabs.get(1)].into_iter().flatten().cloned().collect()
        }
        "tangent" => ["first", "second"].map(|end| json!({ "featureId": format!("{}/{end}", f["featureId"].as_str().unwrap_or_default()) })).to_vec(),
        _ => queries("mateConnectorsQuery"),
    }
}

/// Onshape's mate types in assembly_mate's words.
fn mate_type(t: &str) -> Option<&'static str> {
    Some(match t {
        "FASTENED" => "fastened",
        "REVOLUTE" => "revolute",
        "SLIDER" => "slider",
        "CYLINDRICAL" => "cylindrical",
        "PIN_SLOT" => "pinslot",
        "PLANAR" => "planar",
        "BALL" => "ball",
        "PARALLEL" => "parallel",
        "TANGENT" => "tangent",
        "WIDTH" => "width",
        _ => return None,
    })
}

/// Onshape's EntityInferenceType in our words.
fn inference(t: &str) -> Option<&'static str> {
    Some(match t {
        "CENTROID" => "centroid",
        "CENTER" => "center",
        "MID_POINT" => "midpoint",
        "POINT" => "vertex",
        "TOP_AXIS_POINT" => "top_axis",
        "MID_AXIS_POINT" => "mid_axis",
        "BOTTOM_AXIS_POINT" => "bottom_axis",
        "PART_ORIGIN" => "origin",
        _ => return None,
    })
}

/// A row-major 4×4 transform (metres) as translation (m) and unit quaternion [x, y, z, w].
fn transform_parts(m: &[f64]) -> Option<([f64; 3], [f64; 4])> {
    if m.len() < 12 {
        return None;
    }
    let rot = glam::DMat3::from_cols(glam::DVec3::new(m[0], m[4], m[8]), glam::DVec3::new(m[1], m[5], m[9]), glam::DVec3::new(m[2], m[6], m[10]));
    let q = glam::DQuat::from_mat3(&rot);
    Some(([m[3], m[7], m[11]], [q.x, q.y, q.z, q.w]))
}

/// One assembly level of live's definition: the root ("") or a subassembly (its element id).
struct Level<'a> {
    element: String,
    instances: Vec<&'a Value>,
    /// Live's /features body of this level (its mates with their connectors).
    features: Vec<&'a Value>,
    /// The definition's features of this level (each mate's `featureData`).
    defs: Vec<&'a Value>,
    /// Our tab for it.
    tab: String,
}

/// A mate connector's own Flip primary axis, Reorient secondary axis and Move (live's `flipPrimary`, `secondaryAxisType`,
/// `transform`) as a mate end's `flip`, `reorient` and `move`, with the move's translation (m); `None` when it has none.
fn connector_params(mc: &Value) -> Option<(Value, glam::DVec3)> {
    let par = |id: &str| mc["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id);
    let value = |id: &str, dim: noshape_units::Dim| -> f64 {
        let e = par(id).and_then(|p| p["expression"].as_str());
        e.and_then(|e| noshape_units::evaluate_as(e, dim, &noshape_units::UnitPrefs::default(), &noshape_units::EmptyScope).ok()).map_or(0.0, |q| q.value)
    };
    // (Realigned to other entities: not a mate end's; its flip is about that axis, asm-xdev-subs' Mate connector 1.)
    let picked = |id: &str| par(id).and_then(|p| p["queries"].as_array()).is_some_and(|q| !q.is_empty());
    if par("realign").is_some_and(|p| p["value"] == true) && (picked("primaryAxisQuery") || picked("secondaryAxisQuery")) {
        return None;
    }
    let mut own = Map::new();
    if par("flipPrimary").is_some_and(|p| p["value"] == true) {
        own.insert("flip".into(), json!(true));
    }
    let quarters = match par("secondaryAxisType").and_then(|p| p["value"].as_str()) {
        Some("PLUS_Y") => 1,
        Some("MINUS_X") => 2,
        Some("MINUS_Y") => 3,
        _ => 0,
    };
    if quarters > 0 {
        own.insert("reorient".into(), json!(quarters));
    }
    let mut t = glam::DVec3::ZERO;
    if par("transform").is_some_and(|p| p["value"] == true) {
        use noshape_units::Dim;
        t = glam::DVec3::new(value("translationX", Dim::LENGTH), value("translationY", Dim::LENGTH), value("translationZ", Dim::LENGTH));
        let rotation = value("rotation", Dim::ANGLE);
        let mut m = Map::new();
        for (k, v) in ["x", "y", "z"].iter().zip(t.to_array()) {
            if v != 0.0 {
                m.insert((*k).into(), json!(format!("{} mm", (v * 1e12).round() / 1e9)));
            }
        }
        if rotation != 0.0 {
            let axis = match par("rotationType").and_then(|p| p["value"].as_str()) {
                Some("ABOUT_X") => "x",
                Some("ABOUT_Y") => "y",
                _ => "z",
            };
            m.insert("rotation_axis".into(), json!(axis));
            m.insert("rotation".into(), json!(format!("{} deg", (rotation.to_degrees() * 1e9).round() / 1e9)));
        }
        if !m.is_empty() {
            own.insert("move".into(), Value::Object(m));
        }
    }
    (!own.is_empty()).then(|| (Value::Object(own), t))
}

/// The entities an implicit connector of `inference` sits on, and the point of theirs it is at (query_entities' kind
/// and key).
fn connector_kind(inference: &str) -> (&'static str, &'static str) {
    match inference {
        "CENTER" | "TOP_AXIS_POINT" | "MID_AXIS_POINT" | "BOTTOM_AXIS_POINT" => ("edges", "center"),
        "MID_POINT" => ("edges", "midpoint"),
        "POINT" => ("vertices", "position"),
        _ => ("faces", "centroid"),
    }
}

/// A row-major 4×4 transform (metres) as a matrix.
fn mat(m: &[f64]) -> Option<glam::DMat4> {
    (m.len() >= 16).then(|| glam::DMat4::from_cols_array(&[m[0], m[4], m[8], m[12], m[1], m[5], m[9], m[13], m[2], m[6], m[10], m[14], m[3], m[7], m[11], m[15]]))
}

fn row_major(m: glam::DMat4) -> Vec<f64> {
    let c = m.to_cols_array();
    vec![c[0], c[4], c[8], c[12], c[1], c[5], c[9], c[13], c[2], c[6], c[10], c[14], c[3], c[7], c[11], c[15]]
}

/// A root mate whose status isn't live's: how far each of our two connectors lies from live's `mateConnectorCS` (its
/// `matedCS` carries the mate's offset and flip, live 2423), in its part's own coordinates and live's order, and the
/// two as ours solved them. `solved`: the assembly's solve, made on the first call and kept for the next (each mate's
/// own took 7-35 s on asm-infento-subs).
fn mate_ends_off(ctx: &mut Ctx, solved: &mut Option<noshape_model::assembly::eval::AssemblyResult>, live_root: &Value, name: &str) -> Option<String> {
    use glam::DVec3;
    use noshape_model::assembly::MateConnectorRef;
    use noshape_model::assembly::eval::matrix_frame;
    let live = values(&live_root["features"]).into_iter().find(|f| f["featureData"]["name"] == name)?;
    let v3 = |v: &Value| f3(v).map(DVec3::from);
    let ends: Vec<(DVec3, DVec3, DVec3)> = live["featureData"]["matedEntities"].as_array()?.iter().filter_map(|e| Some((v3(&e["mateConnectorCS"]["origin"])?, v3(&e["mateConnectorCS"]["zAxis"])?, v3(&e["mateConnectorCS"]["xAxis"])?))).collect();
    let od = ctx.doc(None).ok()?;
    let tab = od.doc().tabs.iter().find(|t| t.name == "Assembly 1")?.id;
    let asm = match &od.doc().tab(tab)?.content {
        noshape_model::document::TabContent::Assembly(a) => (**a).clone(),
        _ => return None,
    };
    let m = asm.mates.iter().find(|m| m.name == name)?.clone();
    let units = od.doc().settings.units;
    let r = &*solved.get_or_insert_with(|| od.evaluate_assembly(&asm, &Default::default()));
    let local = |c: &MateConnectorRef| -> Option<(DVec3, DVec3, DVec3)> {
        let path: Vec<_> = std::iter::once(c.instance).chain(c.path.iter().copied()).collect();
        let o = r.occurrences.iter().find(|o| o.path == path)?;
        let f = matrix_frame(&o.transform).inverse().mul(&r.connector_world(c, &units)?);
        Some((f.origin, f.z(), f.x()))
    };
    // (Off along live's Z, then within its plane.)
    // (Then the Z axes' angle, and the X axes' after a slash: a Pin slot's runs along its slot.)
    let off = |o: Option<(DVec3, DVec3, DVec3)>, l: Option<&(DVec3, DVec3, DVec3)>| match (o, l) {
        (Some(o), Some(l)) => {
            let d = o.0 - l.0;
            let along = d.dot(l.1.normalize_or_zero());
            format!("{:.3} / {:.3} mm {:.0}° / {:.0}°", along * 1e3, (d - l.1.normalize_or_zero() * along).length() * 1e3, o.1.angle_between(l.1).to_degrees(), o.2.angle_between(l.2).to_degrees())
        }
        _ => "-".to_string(),
    };
    // Ours as solved: the angle between the two ends' Z axes, the mate's Z alignment (live's primaryAxisAlignment
    // false: aligned) and its state.
    let world = |c: &MateConnectorRef| r.connector_world(c, &units);
    let angle = world(&m.a).zip(world(&m.b)).map_or("-".to_string(), |(a, b)| format!("{:.1}°, b {:.3} mm along a's Z", a.z().angle_between(b.z()).to_degrees(), (b.origin - a.origin).dot(a.z()) * 1e3));
    let state = r.mates.iter().find(|s| s.id == m.id).and_then(|s| s.message.clone()).unwrap_or_else(|| "ok".into());
    Some(format!("ends from live's (along Z / in plane): a {}, b {}; ours solved: Z axes {angle} apart, {}, {state}", off(local(&m.a), ends.first()), off(local(&m.b), ends.get(1)), if m.flip_primary { "aligned" } else { "flipped" }) + &m.offset_z.as_ref().map(|z| format!(", offset z {}", z.text)).unwrap_or_default())
}

fn values(v: &Value) -> Vec<&Value> {
    v.as_array().into_iter().flatten().collect()
}

fn ids(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect()
}

/// `asm`: live's assembly.json (the assembly definition with "features", and "subAssemblyFeatures": element id →
/// that subassembly's features body); `studios`: element id → (features.json of that Part Studio, its parts list).
/// An instance's configuration, input id → value: plain ("List_x=Circle1in;…") or as Onshape encodes a
/// standard-content-like one (base-64 of "%40scp=…;Pitch=7.9248E-4+meter;…"), in order; `@` entries left out.
fn instance_config_entries(i: &Value) -> Vec<(String, String)> {
    let Some(enc) = i["configuration"].as_str().filter(|c| *c != "default") else { return Vec::new() };
    let plain = enc.trim_end_matches('=').contains('=');
    let text = if plain { enc.to_string() } else { decode_config(enc).unwrap_or_default() };
    text.split(';').filter_map(|kv| kv.split_once('=')).filter(|(k, _)| !k.starts_with('@') && !k.is_empty()).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn decode_config(enc: &str) -> Option<String> {
    const B: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for c in enc.chars().map(|c| match c { '-' => '+', '_' => '/', c => c }) {
        let Some(v) = B.find(c) else { break };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    let text = String::from_utf8(bytes).ok()?;
    let mut decoded = Vec::new();
    let b = text.as_bytes();
    let mut k = 0;
    while k < b.len() {
        if b[k] == b'%' && k + 2 < b.len() && let Ok(v) = u8::from_str_radix(&text[k + 1..k + 3], 16) {
            decoded.push(v);
            k += 3;
        } else {
            decoded.push(b[k]);
            k += 1;
        }
    }
    Some(String::from_utf8_lossy(&decoded).to_string())
}

/// A Part Studio's List and Checkbox inputs as live's `configurationParameters`, read from its configured values
/// (`BTMParameterConfigured` and configured suppressions anywhere in `features`) and the configurations its `instances`
/// use.
fn choice_inputs<'v>(features: &Value, instances: impl Iterator<Item = &'v Value>) -> Vec<Value> {
    fn walk(v: &Value, out: &mut Vec<(String, bool, Vec<String>)>) {
        match v {
            Value::Object(m) => {
                if m.get("btType").and_then(Value::as_str).is_some_and(|t| t.starts_with("BTMParameterConfigured") || t.starts_with("BTMSuppressionStateConfigured"))
                    && let Some(id) = m.get("configurationParameterId").and_then(Value::as_str)
                {
                    let values = m.get("values").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
                    let checkbox = values.iter().any(|x| x["booleanValue"].is_boolean());
                    let k = match out.iter().position(|(i, ..)| i == id) {
                        Some(k) => k,
                        None => {
                            out.push((id.to_string(), checkbox, Vec::new()));
                            out.len() - 1
                        }
                    };
                    for o in values.iter().filter_map(|x| x["enumValue"].as_str()) {
                        if !out[k].2.iter().any(|x| x == o) {
                            out[k].2.push(o.to_string());
                        }
                    }
                }
                m.values().for_each(|x| walk(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    walk(features, &mut found);
    for i in instances {
        for (id, v) in instance_config_entries(i) {
            if let Some((_, false, options)) = found.iter_mut().find(|(x, ..)| *x == id)
                && !options.contains(&v)
            {
                options.push(v);
            }
        }
    }
    found
        .into_iter()
        .map(|(id, checkbox, mut options)| {
            if checkbox {
                return json!({ "btType": "BTMConfigurationParameterBoolean-2550", "parameterId": id, "parameterName": id, "defaultValue": false });
            }
            if let Some(k) = options.iter().position(|o| o == "Default") {
                let d = options.remove(k);
                options.insert(0, d);
            }
            let default = options.first().cloned().unwrap_or_else(|| "Default".into());
            json!({ "btType": "BTMConfigurationParameterEnum-105", "parameterId": id, "parameterName": id, "defaultValue": default, "options": options.iter().map(|o| json!({ "option": o, "optionName": o })).collect::<Vec<_>>() })
        })
        .collect()
}

/// Configuration variables as an insert's `configuration` ({"Length": "0.014 m"}).
fn config_var_args(vars: &[(String, f64, String)]) -> Value {
    let unit = |u: &str| match u {
        "meter" => " m",
        "radian" => " rad",
        _ => "",
    };
    Value::Object(vars.iter().map(|(n, v, u)| (n.clone(), json!(format!("{v}{}", unit(u))))).collect())
}

/// Standard content one fetched studio holds at several sizes (its instances' configuration variables): each size's
/// name and material as the part's configured properties, as live names each size's part (asm-bjr-config's cap screws
/// M2.5 x 8, M2 x 5 and M3 x 12 of one studio). The material is the insert dialog's choice, hidden in live's @scp: live's
/// BOM row of that size, else the catalogue's (asm-pinslot's M3 x 14 cap screws: Steel Class 8.8).
fn configure_standard_sizes<'a>(t: &mut Translator, asm: &Value, element: &str, pid: &str, part: &str, instances: impl Iterator<Item = &'a Value>) -> Vec<String> {
    let mut sizes: Vec<(String, &Value)> = Vec::new();
    for i in instances.filter(|i| i["elementId"] == element && i["partId"] == pid && i["isStandardContent"] == true) {
        let Some(name) = i["name"].as_str().map(|n| n.rsplit_once(" <").map_or(n, |(base, _)| base)) else { continue };
        if !sizes.iter().any(|(n, _)| n == name) {
            sizes.push((name.to_string(), i));
        }
    }
    let bom = asm["liveBom"]["root"]["bom"]["bomTable"]["items"].as_array();
    let live_material = |i: &Value| -> Option<String> {
        let row = bom.into_iter().flatten().find(|r| {
            let s = &r["itemSource"];
            s["elementId"] == element && s["partId"] == pid && s["fullConfiguration"] == i["fullConfiguration"]
        });
        row.and_then(|r| r["material"]["displayName"].as_str()).map(|m| m.trim().to_string()).filter(|m| !m.is_empty())
    };
    let material = |i: &Value, name: &str| live_material(i).or_else(|| standard_spec_by_part_name(name).map(|s| s.material().to_string()));
    // One size: the part's own material.
    if let [(_, i)] = sizes.as_slice() {
        return match live_material(i) {
            Some(m) => t.call("part_set_material", json!({ "tab": t.tab, "parts": [part], "material": m })).err().map(|e| format!("part {pid}'s material {m}: {e}")).into_iter().collect(),
            None => Vec::new(),
        };
    }
    if sizes.is_empty() {
        return Vec::new();
    }
    for prop in ["Name", "Material"] {
        if let Err(e) = t.call("part_configured_properties", json!({ "tab": t.tab, "part": part, "action": "add_property", "property": prop })) {
            return vec![format!("part {pid}'s configured {prop}: {e}")];
        }
    }
    let mut errors = Vec::new();
    for (name, i) in &sizes {
        let configuration = config_var_args(&instance_config_values(i));
        for (prop, value) in [("Name", Some(name.clone())), ("Material", material(i, name))] {
            let Some(value) = value else { continue };
            if let Err(e) = t.call("part_configured_properties", json!({ "tab": t.tab, "part": part, "action": "set", "property": prop, "value": value, "configuration": configuration })) {
                errors.push(format!("part {pid}'s configured {prop} \"{value}\": {e}"));
            }
        }
    }
    errors
}

/// An instance's configuration variables (name, value, unit): its entries with a number.
fn instance_config_values(i: &Value) -> Vec<(String, f64, String)> {
    instance_config_entries(i)
        .into_iter()
        .filter_map(|(k, v)| {
            let (num, unit) = v.split_once('+').unwrap_or((&v, ""));
            Some((k, num.parse().ok()?, unit.to_string()))
        })
        .collect()
}

/// The standard content item live names `name` ("Hex socket head cap screw M3x0.50 x 8", without " <n>"): the first
/// catalogue component, size and length whose part name it is (for an instance whose Part Studio live didn't fetch).
pub fn standard_spec_by_part_name(name: &str) -> Option<noshape_model::assembly::standard::StandardSpec> {
    use noshape_model::assembly::standard::{CATALOGUE, StandardSpec, THREAD_LENGTH};
    for c in CATALOGUE.iter() {
        for size in c.size_names() {
            let Some(row) = c.size(size) else { continue };
            // The size's label up to its length ("… M3x0.50", "… {l} x M5x0.8") starts the name.
            let head = row.label.split(" x {l}").next().unwrap_or_default().split("{l}").next().unwrap_or_default();
            if !name.starts_with(head.split('{').next().unwrap_or_default()) {
                continue;
            }
            let mut spec = StandardSpec::new(c);
            spec.set_size(size);
            if spec.part_name() == name {
                return Some(spec);
            }
            let lengths = spec.size_row().map(|s| c.lengths(s)).unwrap_or_default();
            for l in lengths {
                spec.length = Some(l.clone());
                spec.params.remove(THREAD_LENGTH);
                if spec.part_name() == name {
                    return Some(spec);
                }
                // Another Thread length ("… M12x1.75 x 60" fully threaded where the default is 36).
                for t in spec.size_row().map(|s| c.thread_lengths(s, &l)).unwrap_or_default() {
                    spec.params.insert(THREAD_LENGTH.into(), t);
                    if spec.part_name() == name {
                        return Some(spec);
                    }
                }
            }
        }
    }
    // Live names a screw threaded only partly with its thread length after its length ("… M12x1.75 x 60 x 36").
    let (head, thread) = name.rsplit_once(" x ")?;
    thread.parse::<f64>().ok()?;
    let mut spec = standard_spec_by_part_name(head).filter(|s| s.length.is_some())?;
    spec.params.insert(THREAD_LENGTH.into(), thread.to_string());
    Some(spec)
}

/// NOSHAPE_PATTERN_TRACE: for a pattern or mirror feature `k`, live's change of each part's volume from line `k - 1` to
/// line `k` (`PATTERN <feature>: live …` on stderr), beside the regeneration's own `PATTERN` lines (model-core's pattern
/// tracing: each instance's tool and what it alone adds).
pub fn trace_live_pattern(feature: &str, feature_type: &str, live: &[Value], k: usize) {
    if std::env::var_os("NOSHAPE_PATTERN_TRACE").is_none() || !["linearPattern", "circularPattern", "curvePattern", "mirror"].contains(&feature_type) {
        return;
    }
    let line = |i: usize| live.iter().find(|l| l["index"].as_u64() == Some(i as u64));
    let volumes = |l: Option<&Value>| -> Vec<(String, f64)> { l.and_then(|l| l["parts"].as_array()).into_iter().flatten().filter_map(|p| Some((p["name"].as_str()?.to_string(), p["volume"].as_f64()?))).collect() };
    let (before, after) = (volumes(k.checked_sub(1).and_then(line)), volumes(line(k)));
    if after.is_empty() {
        eprintln!("PATTERN {feature}: live has no line {k}");
    }
    for (name, v) in &after {
        match before.iter().find(|(n, _)| n == name) {
            Some((_, b)) => eprintln!("PATTERN {feature}: live part {name:?}: {:.6} -> {:.6} mm³ ({:+.6})", b * 1e9, v * 1e9, (v - b) * 1e9),
            None => eprintln!("PATTERN {feature}: live part {name:?}: new, {:.6} mm³", v * 1e9),
        }
    }
}

/// A Derived from another studio the assembly fetched (asm-tvc-mount's Derived 2 takes 41b795's parts, fetched as an
/// instance's studio, not as the Derived's source): that one as its source, and so for its sources' own Derived
/// (asm-scissor-lift's 4ce5c7 derives fed22d, which derives b7e381 and 37a1a7, which derives 8f7baa). Each is made once
/// (`shared`) for every studio's translator to share: they are tens of MB of live's lines.
fn fetched_derived_sources(studio: &Value, element: &str, studios: &[(String, Value, Value)], shared: &mut HashMap<String, Arc<Value>>) -> Vec<(String, Arc<Value>)> {
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::from([element.to_string()]);
    let mut pending = derived_elements(studio);
    while let Some(source) = pending.pop() {
        if !seen.insert(source.clone()) {
            continue;
        }
        if let Some(fetched) = studio["derivedSources"].get(&source) {
            pending.extend(derived_elements(&fetched["doc"]));
            continue;
        }
        let Some((_, other, _)) = studios.iter().find(|(e, ..)| *e == source) else { continue };
        pending.extend(derived_elements(other));
        // (With its refs: asm-scissor-lift 97ad5f's Derived 1 of 264eb3 at a version lost its Mesh points and faces without.)
        let src = shared.entry(source.clone()).or_insert_with(|| Arc::new(json!({ "doc": other, "live": other["live"], "refs": refs_in_configuration(other["refs"].as_str().unwrap_or_default(), None) }))).clone();
        out.push((source, src));
    }
    out
}

/// A Derived source's key among those built: its element, or `<element>@version` when taken at a version
/// (`d…::v…::e…`), never the assembly's own tab of it.
fn derived_key(namespace: &str, element: &str) -> String {
    if namespace.starts_with('e') { element.to_string() } else { format!("{element}@version") }
}

/// The Part Studios a studio's Derived and Derived mirror features take as they are now (`e…::m…`, not at a version).
fn current_derived_elements(studio: &Value) -> Vec<String> {
    studio["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["featureType"] == "importDerived" || f["featureType"] == "derivedMirror")
        .flat_map(|f| f["parameters"].as_array().into_iter().flatten())
        .filter(|p| p["parameterId"] == "buildFunction" || p["parameterId"] == "partStudio")
        .filter_map(|p| p["namespace"].as_str()?.strip_prefix('e')?.split("::").next().map(str::to_string))
        .collect()
}

/// The Part Studios a studio's Derived and Derived mirror features take (their elements).
fn derived_elements(studio: &Value) -> Vec<String> {
    studio["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["featureType"] == "importDerived" || f["featureType"] == "derivedMirror")
        .flat_map(|f| f["parameters"].as_array().into_iter().flatten())
        .filter(|p| p["parameterId"] == "buildFunction" || p["parameterId"] == "partStudio")
        .filter_map(|p| p["namespace"].as_str()?.split("::").find_map(|x| x.strip_prefix('e')).map(str::to_string))
        .collect()
}

/// A part's volume band (m³, lo and hi) in an assembly corpus' parts list: `volume` [lo, hi] from `.mass.json`, else
/// `volume_band` of live's per-feature lines (where `volume` is the number).
fn volume_band(p: &Value) -> Option<(f64, f64)> {
    let b = p["volume"].as_array().filter(|v| v.len() == 2).or_else(|| p["volume_band"].as_array())?;
    Some((b.first()?.as_f64()?, b.get(1)?.as_f64()?))
}

/// An Onshape deterministic id as the number its base-64 characters write (ids made later are larger).
/// One region named by id alone, without live's geometry: the sketch's only region inside no other's hole (a plate
/// around its holes, a ring around its bore).
fn outer_region(g: &Value, ids: usize) -> Option<Vec<String>> {
    let regions: Vec<&Value> = g["regions"].as_array()?.iter().filter(|r| r["imprinted"] != true).collect();
    if ids != 1 || regions.len() < 2 {
        return None;
    }
    let list = |r: &Value, k: &str| -> Vec<String> { r[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect() };
    let inner = |r: &Value| {
        let mine = list(r, "outer");
        regions.iter().any(|o| {
            let theirs = list(o, "outer");
            let holes: Vec<String> = list(o, "boundary").into_iter().filter(|c| !theirs.contains(c)).collect();
            o["id"] != r["id"] && !mine.is_empty() && mine.iter().all(|c| holes.contains(c))
        })
    };
    match regions.iter().filter(|r| !inner(r)).collect::<Vec<_>>().as_slice() {
        [only] => Some(vec![only["id"].as_str()?.to_string()]),
        _ => None,
    }
}

/// The creation counter in an Onshape deterministic id of the forms that count up as a Part Studio is built:
/// `J` + counter + type (JGC, JHD … J/D), then `R` + counter + `B` + type (RBBC, RjBD). Other forms (`K…`, an
/// entity's sub-ids) don't follow it: None.
fn onshape_counter(id: &str) -> Option<u32> {
    const B64: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let c: Vec<char> = id.chars().collect();
    let index = |ch: char| B64.find(ch).map(|i| i as u32);
    match c.as_slice() {
        ['J', n, _] => index(*n),
        ['R', n, 'B', _] => index(*n).map(|i| 64 + i),
        _ => None,
    }
}

fn onshape_id_value(id: &str) -> u128 {
    const B: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    id.chars().fold(0u128, |n, c| n.saturating_mul(64).saturating_add(B.find(c).unwrap_or(0) as u128))
}

/// Live's metadata of part `pid` (a studio's `partMetadata`) in `configuration` (an instance's fullConfiguration), else
/// at the default; whether it is that configuration's.
fn metadata_item<'v>(metadata: &'v Value, configuration: Option<&str>, pid: &str) -> Option<(&'v Value, bool)> {
    let configs = &metadata["configurations"];
    let own = configuration.and_then(|c| configs.get(c));
    let at = own.or_else(|| configs.get("default")).or_else(|| metadata.get("defaultConfiguration"));
    at?["items"].as_array()?.iter().find(|i| i["partId"] == pid).map(|i| (i, own.is_some() || configuration.is_none_or(|c| c == "default")))
}

/// The properties of live's metadata `item` the user set (`propertySource` 3; a feature's, as custDesc's, come from
/// the feature) on our part `id`: name, part number, description, revision, vendor, project, product line, titles,
/// Exclude from all BOMs and the material (a library's by name, else a custom one with live's density); the name only
/// when `own_configuration`. The errors.
fn set_metadata(t: &mut Translator, id: &str, item: &Value, own_configuration: bool) -> Vec<String> {
    let mut errors = Vec::new();
    let user: Vec<&Value> = item["properties"].as_array().into_iter().flatten().filter(|p| p["propertySource"] == 3 && !p["value"].is_null()).collect();
    let mut args = json!({ "tab": t.tab, "part": id });
    for p in &user {
        let field = match p["name"].as_str().unwrap_or("") {
            // (A name a feature gives, as the nut's custDesc, isn't the user's: kept as ours builds it; another
            // configuration's name isn't this one's.)
            "Name" if own_configuration => "name",
            "Description" => "description",
            "Part number" => "part_number",
            "Revision" => "revision",
            "Vendor" => "vendor",
            "Project" => "project",
            "Product line" => "product_line",
            "Title 1" => "title1",
            "Title 2" => "title2",
            "Title 3" => "title3",
            "Exclude from all BOMs" => "exclude_from_bom",
            _ => continue,
        };
        args[field] = p["value"].clone();
    }
    if args.as_object().is_some_and(|a| a.len() > 2)
        && let Err(e) = t.call("part_set_properties", args)
    {
        errors.push(format!("properties: {e}"));
    }
    if let Some(m) = user.iter().find(|p| p["name"] == "Material").map(|p| &p["value"])
        && let Some(name) = m["displayName"].as_str()
    {
        let library = json!({ "tab": t.tab, "parts": [id], "material": name });
        if t.call("part_set_material", library).is_err() {
            // (Live's density property, kg/m³ or lb/in³.)
            let dens = m["properties"].as_array().into_iter().flatten().find(|q| q["name"] == "DENS" || q["name"] == "DENSITY");
            let value = dens.and_then(|q| q["value"].as_str()?.parse::<f64>().ok()).map(|v| if dens.is_some_and(|q| q["units"] == "lb/in^3") { v * 27_679.904_7 } else { v });
            match value {
                Some(density) => {
                    if let Err(e) = t.call("part_set_material", json!({ "tab": t.tab, "parts": [id], "material": name, "density": density })) {
                        errors.push(format!("material {name}: {e}"));
                    }
                }
                None => errors.push(format!("material {name}: not in our library and no density")),
            }
        }
    }
    errors
}

pub fn rebuild_assembly(ctx: &mut Ctx, path: &Path, asm: &Value, studios: &[(String, Value, Value)]) -> AssemblyResult {
    // NOSHAPE_PARITY_TRACE: each step on stderr with the seconds since the start (to find a hang).
    let started = std::time::Instant::now();
    let tracing = std::env::var_os("NOSHAPE_PARITY_TRACE").is_some();
    let trace = |what: &str| {
        if tracing {
            eprintln!("[{:8.2}s] {what}", started.elapsed().as_secs_f64());
        }
    };
    let mut res = AssemblyResult::default();
    // Live's assembly patterns: a connector on a patterned instance has the pattern's id first in its path, its
    // occurrence doesn't (asm-keyboard-pattern's Slider 1 / Planar 1 on "Omron D2FC-F-7N v2 <3>").
    let patterns: HashSet<&str> = std::iter::once(&asm["rootAssembly"])
        .chain(asm["rootAssembly"]["subAssemblies"].as_array().into_iter().flatten())
        .flat_map(|a| a["patterns"].as_array().into_iter().flatten().chain(a["parametricInstances"].as_array().into_iter().flatten()))
        .filter_map(|p| p["id"].as_str())
        .collect();
    let path_of = |v: &Value| -> Vec<String> { ids(v).into_iter().skip_while(|id| patterns.contains(id.as_str())).collect() };
    let call = |ctx: &mut Ctx, tool: &str, args: Value| -> Result<Value, String> {
        let op = registry::by_tool_name(tool).ok_or_else(|| format!("no tool {tool}"))?;
        registry::run(ctx, op, &args).map(|o| o.value).map_err(|e| e.to_json().to_string())
    };
    let _ = std::fs::remove_file(path);
    if let Err(e) = call(ctx, "document_create", json!({ "path": path.to_str().unwrap_or("") })) {
        res.untranslated.push(format!("document: {e}"));
        return res;
    }
    // Bare numbers are in the document's units: the first Part Studio's.
    let (length, angle) = studios.first().map(|(_, s, _)| doc_units(&s["units"])).unwrap_or_default();
    if length.is_some() || angle.is_some() {
        let mut a = json!({});
        if let Some(l) = length {
            a["length_unit"] = json!(l);
        }
        if let Some(g) = angle {
            a["angle_unit"] = json!(g);
        }
        if let Err(e) = call(ctx, "document_set_units", a) {
            res.untranslated.push(format!("units: {e}"));
        }
    }
    let root = &asm["rootAssembly"];
    // The levels: the root, then each subassembly once (by element id).
    let mut levels: Vec<Level> = vec![Level { element: String::new(), instances: values(&root["instances"]), features: values(&asm["features"]["features"]), defs: values(&root["features"]), tab: "Assembly 1".into() }];
    for sub in values(&asm["subAssemblies"]) {
        let Some(e) = sub["elementId"].as_str() else { continue };
        if levels.iter().any(|l| l.element == e) {
            continue;
        }
        let features = values(&asm["subAssemblyFeatures"][e]["features"]);
        levels.push(Level { element: e.to_string(), instances: values(&sub["instances"]), features, defs: values(&sub["features"]), tab: format!("Sub {}", &e[..e.len().min(6)]) });
    }
    // Each level's instances and their elements (its Part Studio, or its subassembly), by (level, instance id): an id is
    // only its assembly's (asm-suspension's Upper and Lower Control Arm share six, from two Part Studios).
    let instance_of: HashMap<(String, String), &Value> = levels.iter().flat_map(|l| l.instances.iter().filter_map(|i| Some(((l.element.clone(), i["id"].as_str()?.to_string()), *i)))).collect();
    let element_of: HashMap<(String, String), String> = instance_of.iter().filter_map(|(k, i)| Some((k.clone(), i["elementId"].as_str()?.to_string()))).collect();
    // The element at the end of an occurrence path of `level`, and that path's last instance.
    let element_at = |level: &str, path: &[String]| -> Option<String> { path.iter().try_fold(level.to_string(), |l, id| element_of.get(&(l, id.clone())).cloned()) };
    let instance_at = |level: &str, path: &[String]| -> Option<&Value> {
        let (last, outer) = path.split_last()?;
        instance_of.get(&(element_at(level, outer)?, last.clone())).copied()
    };
    // Mate connectors (implicit ones live in their mate's `mateConnectors`): (level, feature id) → (occurrence path in
    // that level, inference, the entity query).
    type Key = (String, String);
    type Connector = (Vec<String>, String, Value);
    // A connector to find: its key, live's query, its instance's configuration choices.
    type ToFind<'k> = (&'k Key, &'k Connector, Vec<(String, String)>);
    let mut connectors: HashMap<Key, Connector> = HashMap::new();
    let mut connector_origins: HashMap<Key, [f64; 3]> = HashMap::new();
    let mut connector_z: HashMap<Key, [f64; 3]> = HashMap::new();
    // A connector's own Flip primary axis, secondary axis and Move (live's mateConnector parameters; asm-infento-subs'
    // Fastened 18, 20 mm along X): its mate end's flip, reorient and move, and the move's translation (m).
    let mut connector_own: HashMap<Key, (Value, glam::DVec3)> = HashMap::new();
    // Live's Between entities connectors (ours: an assembly mate connector, see below).
    let mut betweens: HashSet<Key> = HashSet::new();
    for l in &levels {
        for f in &l.features {
            let all = std::iter::once(*f).chain(f["mateConnectors"].as_array().into_iter().flatten());
            for mc in all.filter(|m| m["btType"].as_str().is_some_and(|t| t.starts_with("BTMMateConnector"))) {
                let origin = mc["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "originQuery");
                let Some(q) = origin.and_then(|p| p["queries"].as_array()).and_then(|q| q.first()) else { continue };
                let query = json!({ "queryString": q["entityQuery"], "deterministicIds": q["deterministicIds"], "second": q["secondDeterministicId"] });
                if let Some(id) = mc["featureId"].as_str() {
                    connectors.insert((l.element.clone(), id.to_string()), (path_of(&q["path"]), q["inferenceType"].as_str().unwrap_or("").to_string(), query));
                    if let Some(own) = connector_params(mc) {
                        connector_own.insert((l.element.clone(), id.to_string()), own);
                    }
                    // Between entities: halfway to the second query's point (asm-suspension's Lower Control Arm
                    // Mate connector 1, between its bore's two rims), found as "<id>/between".
                    let between = mc["parameters"].as_array().into_iter().flatten().any(|p| p["parameterId"] == "originType" && p["value"] == "BETWEEN_ENTITIES");
                    let second = mc["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "originAdditionalQuery").and_then(|p| p["queries"].as_array()).and_then(|q| q.first());
                    if let Some(q) = second.filter(|_| between) {
                        let query = json!({ "queryString": q["entityQuery"], "deterministicIds": q["deterministicIds"], "second": q["secondDeterministicId"] });
                        connectors.insert((l.element.clone(), format!("{id}/between")), (path_of(&q["path"]), q["inferenceType"].as_str().unwrap_or("").to_string(), query));
                        betweens.insert((l.element.clone(), id.to_string()));
                    }
                }
            }
            // A Tangent mate's two picked entities (live's geometryMate has no connectors): found as a connector's entity,
            // under "<its feature id>/first" and "/second".
            if let Some(id) = f["featureId"].as_str().filter(|_| f["featureType"] == "geometryMate") {
                for (end, param) in [("first", "firstEntityQuery"), ("second", "secondEntityQuery")] {
                    let pick = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == param);
                    let Some(q) = pick.and_then(|p| p["queries"].as_array()).and_then(|q| q.first()) else { continue };
                    let query = json!({ "queryString": q["entityQuery"], "deterministicIds": q["deterministicIds"], "second": q["secondDeterministicId"] });
                    connectors.insert((l.element.clone(), format!("{id}/{end}")), (path_of(&q["path"]), String::new(), query));
                }
            }
        }
        // Live's frame of each mate's connectors (part coordinates), in the mate's pick order: where a connector is
        // when its query isn't read.
        for m in &l.defs {
            let Some(f) = l.features.iter().find(|f| f["featureId"] == m["id"]) else { continue };
            let picks = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "mateConnectorsQuery").and_then(|p| p["queries"].as_array());
            // (Each pick's own occurrence's: live leaves out the assembly origin's and one it can't resolve, asm-infento-
            // subs' Planar 23, so the order alone pairs the other pick with it.)
            let mated: Vec<&Value> = m["featureData"]["matedEntities"].as_array().into_iter().flatten().collect();
            let picks: Vec<&Value> = picks.into_iter().flatten().collect();
            let path_of = |q: &Value| q["featureId"].as_str().and_then(|id| connectors.get(&(l.element.clone(), id.to_string()))).map(|c| c.0.clone());
            let paired = picks.iter().enumerate().filter_map(|(i, q)| {
                let path = path_of(q);
                let by_path = path.as_ref().and_then(|p| mated.iter().find(|e| ids(&e["matedOccurrence"]) == *p));
                let e = if picks.len() == mated.len() && by_path.is_none() { mated.get(i) } else { by_path };
                Some((*q, *e?))
            });
            for (q, e) in paired.collect::<Vec<_>>() {
                if let (Some(id), Some(o)) = (q["featureId"].as_str(), f3(&e["mateConnectorCS"]["origin"])) {
                    // (Live's point before the connector's own move, where its entity's point lies: its translation runs
                    // along the frame's axes, unturned when it has no rotation.)
                    let key = (l.element.clone(), id.to_string());
                    let cs = &e["mateConnectorCS"];
                    let base = match (connector_own.get(&key), f3(&cs["xAxis"]), f3(&cs["yAxis"]), f3(&cs["zAxis"])) {
                        (Some((own, t)), Some(x), Some(y), Some(z)) if own["move"]["rotation"].is_null() => {
                            let at = glam::DVec3::from(o) - glam::DVec3::from(x) * t.x - glam::DVec3::from(y) * t.y - glam::DVec3::from(z) * t.z;
                            at.to_array()
                        }
                        _ => o,
                    };
                    // (Not a Between entities one's: live's point is the midpoint, on neither entity.)
                    if !betweens.contains(&key) {
                        connector_origins.insert(key, base);
                    }
                }
                if let (Some(id), Some(z)) = (q["featureId"].as_str(), f3(&e["mateConnectorCS"]["zAxis"])) {
                    connector_z.insert((l.element.clone(), id.to_string()), z);
                }
            }
        }
    }
    // Each Part Studio into its own tab; the connectors' entities resolved on the part at their path's end.
    let mut tabs: HashMap<String, String> = HashMap::new();
    // Each studio's List and Checkbox inputs built in ours (live's ids), which its instances' configurations choose.
    let mut choice_ids: HashMap<String, HashSet<String>> = HashMap::new();
    // Each studio's features, live's id → ours (its Mate connector features, which an assembly's mates use).
    let mut studio_features: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut part_names: HashMap<(String, String), String> = HashMap::new();
    // Our body id of each (element, live part id): an instance inserts it by id, since a configured part's name may
    // change with its configuration (asm-config-assembly's nut, named per size by its custDesc feature).
    let mut part_bodies: HashMap<(String, String), String> = HashMap::new();
    let mut entities: HashMap<Key, String> = HashMap::new();
    // A LOOP_CENTER connector's loop: an edge of it (the connector's entity is its face).
    let mut loops: HashMap<Key, String> = HashMap::new();
    // An edge's midpoint picked through a face (live's second id): Z along that face's normal (asm-infento-subs'
    // Planar 10: across the edge, not along it).
    let mut aligns: HashMap<Key, String> = HashMap::new();
    // A studio whose sketch another's Frame takes as its profile first.
    let sources: HashSet<String> = studios
        .iter()
        .flat_map(|(_, s, _)| s["features"].as_array().into_iter().flatten())
        .flat_map(|f| f["parameters"].as_array().into_iter().flatten())
        .filter(|p| p["parameterId"] == "profileSketch")
        .filter_map(|p| p["namespace"].as_str()?.split("::").find_map(|x| x.strip_prefix('e')).map(str::to_string))
        .collect();
    let mut ordered: Vec<&(String, Value, Value)> = studios.iter().collect();
    ordered.sort_by_key(|(e, _, _)| !sources.contains(e));
    // A studio another's Derived takes as it is now (not at a version) before that one, its tab then that Derived's
    // source (asm-scissor-lift's 0da59a: Plate derives 2d82a0, 150 s, HC05 0c2c42).
    let derives: HashMap<&str, Vec<String>> = studios.iter().map(|(e, s, _)| (e.as_str(), current_derived_elements(s))).collect();
    let derived_from: HashSet<String> = derives.values().flatten().cloned().collect();
    fn sources_first<'a>(s: &'a (String, Value, Value), all: &[&'a (String, Value, Value)], derives: &HashMap<&str, Vec<String>>, seen: &mut HashSet<String>, out: &mut Vec<&'a (String, Value, Value)>) {
        if !seen.insert(s.0.clone()) {
            return;
        }
        for d in derives.get(s.0.as_str()).into_iter().flatten() {
            if let Some(src) = all.iter().find(|o| o.0 == *d) {
                sources_first(src, all, derives, seen, out);
            }
        }
        out.push(s);
    }
    let mut topo = Vec::new();
    let mut seen = HashSet::new();
    for s in &ordered {
        sources_first(s, &ordered, &derives, &mut seen, &mut topo);
    }
    let ordered = topo;
    let mut built: HashMap<String, (String, HashMap<String, String>)> = HashMap::new();
    let defaults: HashMap<String, HashMap<String, Value>> = studios
        .iter()
        .filter(|(e, _, _)| sources.contains(e))
        .map(|(e, s, _)| (e.clone(), s["configuration"]["configurationParameters"].as_array().into_iter().flatten().filter_map(|c| Some((c["parameterId"].as_str()?.to_string(), c["defaultValue"].clone()))).collect()))
        .collect();
    let mut shared_sources: HashMap<String, Arc<Value>> = HashMap::new();
    // Derived sources built once for the whole assembly (asm-scissor-lift: six studios derive 9cbb0e, 100 s each;
    // 0da59a's HC05 derives 0c2c42, whose Derived 1 derives 665cf3, built again down each chain: 0da59a 10 -> 349 s).
    // One at a version is a tab of its own, not the assembly's (97ad5f's Derived 1 of 264eb3: other bodies).
    let mut derived_built: HashMap<String, (String, HashMap<String, String>)> = HashMap::new();
    for (element, studio, parts) in ordered {
        let name = format!("Studio {}", &element[..element.len().min(6)]);
        // The studio's part ids in creation order (see Translator::part_order).
        let mut studio = studio.clone();
        // A studio fetched without its configuration whose instances carry variables (standard content's #Pitch…):
        // its configuration variables from the first instance's values (asm 11-07).
        let first = levels.iter().flat_map(|l| l.instances.iter()).filter(|i| i["elementId"] == element.as_str()).find(|i| !instance_config_values(i).is_empty());
        let first_config = first.map(|i| instance_config_values(i));
        let first_encoded = first.and_then(|i| i["configuration"].as_str()).map(str::to_string);
        if studio["configuration"].is_null()
            && let Some(vars) = first_config
        {
            let params: Vec<Value> = vars
                .iter()
                .map(|(name, v, unit)| {
                    let (kind, units) = match unit.as_str() {
                        "meter" => ("LENGTH", "meter"),
                        "radian" => ("ANGLE", "radian"),
                        _ => ("REAL", ""),
                    };
                    json!({ "btType": "BTMConfigurationParameterQuantity-1826", "parameterId": name, "quantityType": kind, "rangeAndDefault": { "units": units, "defaultValue": v } })
                })
                .collect();
            studio["configuration"] = json!({ "configurationParameters": params });
        }
        // Without its configuration, its List and Checkbox inputs from the configured values (their configurations
        // in the order the values list them, then those only instances name; "Default" the default).
        if studio["configuration"]["configurationParameters"].as_array().is_none_or(|p| p.is_empty()) {
            let inputs = choice_inputs(&studio["features"], levels.iter().flat_map(|l| l.instances.iter().copied()).filter(|i| i["elementId"] == element.as_str()));
            if !inputs.is_empty() {
                studio["configuration"] = json!({ "configurationParameters": inputs });
            }
        }
        if studio["partOrder"].is_null() {
            let mut order: Vec<String> = parts.as_array().into_iter().flatten().filter_map(|p| p["partId"].as_str().map(str::to_string)).collect();
            order.sort_by_key(|id| onshape_id_value(id));
            order.dedup();
            studio["partOrder"] = json!(order);
        }
        if studio["partVolumes"].is_null() {
            let bands: Vec<Value> = parts.as_array().into_iter().flatten().filter_map(|p| volume_band(p).map(|(lo, hi)| json!([lo, hi]))).collect();
            studio["partVolumes"] = json!(bands);
        }
        let studio = &studio;
        // Live's per-feature geometry (the studio's `live` lines, `<element>.live.jsonl`) for its id-only queries.
        // Live's evaluated references (`<element>.refs.jsonl`, as a model's refs.jsonl) win over its bodies lines.
        let mut refs = live_refs(studio["live"].as_array().map(Vec::as_slice).unwrap_or_default(), &refs_in_configuration(studio["refs"].as_str().unwrap_or_default(), first_encoded.as_deref()));
        let features = studio["features"].as_array().map(Vec::as_slice).unwrap_or_default();
        // Its sketches' bodies at the final state (live 2267, `<element>.sketches.json`).
        add_sketch_refs(&mut refs, &studio["sketchBodies"], features);
        let mut t = match Translator::open_in(ctx, &name, studio, refs) {
            Ok(t) => t,
            Err(e) => {
                res.untranslated.push(format!("Part Studio {element}: {e}"));
                continue;
            }
        };
        t.other_studios = built.clone();
        t.other_defaults = defaults.clone();
        t.derived_built = std::mem::take(&mut derived_built);
        for (e, src) in fetched_derived_sources(studio, element, studios, &mut shared_sources) {
            t.derived_sources.entry(e).or_insert(src);
        }
        for k in 0..t.len() {
            trace(&format!("{name}: feature {k}"));
            let step = t.step(k);
            trace_live_pattern(&step.name, &step.feature_type, studio["live"].as_array().map(Vec::as_slice).unwrap_or_default(), k);
            res.untranslated.extend(step.problems.iter().map(|p| format!("{name} › {} ({}): {p}", step.name, step.feature_type)));
            // (One live has suppressed is added, then suppressed: its status is the add's.)
            // (Not where live's own line has that status: asm-config-assembly's Fillet 2 / 3 "For active sheet metal parts
            // use Corner break." are live's INFO too, skasm 12:40.)
            let live_status = studio["live"].as_array().into_iter().flatten().find(|l| l["index"].as_u64() == Some(k as u64)).and_then(|l| l["status"].as_str());
            let lost_only = step.status.as_deref() == Some("Warning") && step.message.as_deref().is_some_and(|m| m.ends_with(" missing selection") || m.ends_with(" missing selections"));
            let as_live = step.status.as_deref().zip(live_status).is_some_and(|(o, l)| o.eq_ignore_ascii_case(l)) || lost_only;
            if step.status.as_deref().is_some_and(|s| s != "Ok") && !step.suppressed && studio["features"][k]["suppressed"] != true && !as_live {
                res.differences.push(format!("{name} › {}: {} ({})", step.name, step.status.as_deref().unwrap_or(""), step.message.as_deref().unwrap_or("")));
            }
        }
        res.untranslated.extend(t.finish().into_iter().map(|p| format!("{name}: {p}")));
        res.untranslated.extend(t.notes.iter().map(|n| format!("{name}: {n}")));
        derived_built = std::mem::take(&mut t.derived_built);
        // (Not one built in a configuration of an instance's.)
        if derived_from.contains(element) && !derived_built.contains_key(element) && studio["configuration"]["configurationParameters"].as_array().is_none_or(|p| p.is_empty()) {
            match (t.tab.clone(), t.source_parts(studio["live"].as_array().map(Vec::as_slice).unwrap_or_default(), studio)) {
                (Some(tab), Ok(parts)) => {
                    derived_built.insert(element.clone(), (tab, parts));
                }
                (_, Err(e)) => res.untranslated.push(format!("{name} as a Derived's source: {e}")),
                (None, _) => {}
            }
        }
        // (An Import's Part Studio is a tab of its own.)
        if sources.contains(element)
            && let Some(tab) = &t.tab
        {
            built.insert(element.clone(), (tab.clone(), t.feature_ids.clone()));
        }
        choice_ids.insert(element.clone(), t.config_inputs.clone());
        studio_features.insert(element.clone(), t.feature_ids.clone());
        tabs.insert(element.clone(), t.tab.clone().unwrap_or(name.clone()));
        // Our parts (name, volume m³): live's part names come from its Part Studio's properties, which translation
        // doesn't carry ("Housing" here is our "Part 1"); such a part is ours by its only part or its volume band.
        let queried = t.call("query_parts", json!({})).ok();
        let k = queried.as_ref().map_or(1.0, |q| per_unit(&q["units"]));
        // (A composite part is placed as one too: asm-infento-subs' 7" Wheel asm on Composite part 4.)
        let queried: Vec<&Value> = queried.iter().flat_map(|q| q["parts"].as_array().into_iter().flatten().filter(|p| p["kind"] == "Solid" || p["kind"] == "Composite")).collect();
        let solids: Vec<(String, f64, String)> = queried.iter().filter_map(|p| Some((p["name"].as_str()?.to_string(), p["volume"].as_f64().unwrap_or(0.0) * k * k * k, p["id"].as_str()?.to_string()))).collect();
        trace(&format!("{element}: our parts {:?}", solids.iter().map(|(n, v, id)| format!("{id} \"{n}\" {:.6} mm³", v * 1e9)).collect::<Vec<_>>()));
        // Their centroids (m), by body id.
        let centroids: HashMap<String, glam::DVec3> = queried.iter().filter_map(|p| Some((p["id"].as_str()?.to_string(), glam::DVec3::from(f3(&p["centroid"])?) * k))).collect();
        let our_ids: Vec<String> = solids.iter().map(|(_, _, id)| id.clone()).collect();
        // Parts of the same volume are taken one each (alike parts place alike), then shared. Those whose volume
        // fits one of ours first; the others then by the feature that made them (ids in creation order), not taking
        // a part another fits (asm-clamp-pattern's Pin, ours off in volume, took the Spacer's part by its creator).
        // Ours by body id: several of ours may share a name (asm-robotic-arm 07d06e's Derived copies, four "Part 1").
        let name_of = |id: &str| solids.iter().find(|s| s.2 == id).map_or("", |s| s.0.as_str());
        let fits_of = |p: &Value| -> Vec<String> {
            volume_band(p).map(|(lo, hi)| solids.iter().filter(|(_, v, _)| *v >= lo * (1.0 - 1e-6) && *v <= hi * (1.0 + 1e-6)).map(|s| s.2.clone()).collect()).unwrap_or_default()
        };
        // (Not live's wire parts, a Helix's "Curve 1": none of ours is a solid of them, and no BOM row.)
        let listed: Vec<&Value> = parts.as_array().into_iter().flatten().filter(|p| p["partId"].is_string() && p["name"].is_string() && p["bodyType"] != "wire").collect();
        let fitting: Vec<String> = listed.iter().flat_map(|p| fits_of(p)).collect();
        // Off in volume, ours at live's centroid (within 1 mm, its volume within 5 %): asm-infento-subs' "7\" Wheel asm",
        // our Composite part 4, 0.3 % off.
        let by_centroid = |p: &Value, taken: &[String]| -> Option<String> {
            let c = glam::DVec3::from(f3(&p["centroid"])?);
            let (lo, hi) = volume_band(p)?;
            solids
                .iter()
                .filter(|(_, v, n)| !taken.contains(n) && !fitting.contains(n) && *v >= lo * 0.95 && *v <= hi * 1.05)
                .filter_map(|(.., n)| Some((n, centroids.get(n)?.distance(c))))
                .filter(|(_, d)| *d < 1e-3)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(n, _)| n.clone())
        };
        let mut taken: Vec<String> = Vec::new();
        // By the list's entries (a configured studio lists a part id once per configuration), a later one winning.
        let mut chosen: Vec<Option<String>> = vec![None; listed.len()];
        for pass in [true, false] {
            for (ix, p) in listed.iter().enumerate() {
                let (pid, pname) = (p["partId"].as_str().unwrap_or_default(), p["name"].as_str().unwrap_or_default());
                if chosen[ix].is_some() {
                    continue;
                }
                let fits = fits_of(p);
                // By its name unless its volume fits other parts of ours and not that one (default names shift when
                // ours has a part fewer: asm-welding-config's "Part 7" is our Part 6). (Not one another live part of that
                // name took: asm-robotic-arm 07d06e's three "Part 1". Nor by the fit of a part another took: asm-isaac-ball
                // c3fdd4's "Part 2" fits only our "Part 1", which live's "Part 1" took.)
                let named: Vec<&(String, f64, String)> = solids.iter().filter(|(n, ..)| n == pname).collect();
                let free_fits = fits.iter().any(|n| !taken.contains(n));
                let by_name = !named.is_empty() && named.iter().any(|s| !taken.contains(&s.2)) && (!free_fits || fits.iter().any(|n| name_of(n) == pname));
                // Several of ours by that name (asm-rack-pinion's two "Spur gear (8 teeth)"): one each, in order, by id;
                // the first whose volume fits live's (asm-tvc-mount's SG90 import: 13 parts "….1_Peça", 2 to 2821 mm³).
                let same = named;
                let band = volume_band(p);
                let fits_volume = |v: f64| band.is_some_and(|(lo, hi)| v >= lo * (1.0 - 1e-6) && v <= hi * (1.0 + 1e-6));
                let ours = if by_name && same.len() > 1 {
                    let free = |s: &&&(String, f64, String)| !taken.contains(&s.2);
                    same.iter().filter(free).find(|s| fits_volume(s.1)).or_else(|| same.iter().find(free)).unwrap_or(&same[0]).2.clone()
                } else if by_name {
                    same[0].2.clone()
                } else if solids.is_empty() {
                    pname.to_string()
                } else if let [(.., only)] = solids.as_slice() {
                    only.clone()
                } else if let Some(n) = fits.iter().find(|n| !taken.contains(n)) {
                    n.clone()
                } else if !fits.is_empty() {
                    if pass {
                        continue;
                    }
                    // Its fits all taken by live parts alike in volume: a free part of ours its feature made, near its
                    // volume, before sharing one (asm-welding-config 9c7704: JTD "Part 2" 31,472 mm³ and JqH "Part 6"
                    // 31,465 mm³ both fit our Part 2; ours for JqH, 0.4 % short after its fillets, is Extrude 8's other).
                    let maker = studio["live"].as_array().into_iter().flatten().find(|l| l["parts"].as_array().is_some_and(|ps| ps.iter().any(|p| p["partId"] == pid))).and_then(|l| l["featureId"].as_str());
                    let head = maker.and_then(|f| t.feature_ids.get(f)).map(|ours| format!("body:{ours}."));
                    let mid = volume_band(p).map(|(lo, hi)| (lo + hi) * 0.5);
                    let made = head.zip(mid).and_then(|(head, mid)| solids.iter().filter(|s| s.2.starts_with(&head) && !taken.contains(&s.2) && (s.1 - mid).abs() < mid * 0.1).min_by(|a, b| (a.1 - mid).abs().total_cmp(&(b.1 - mid).abs())));
                    made.map_or_else(|| fits[0].clone(), |s| s.2.clone())
                } else if pass {
                    continue;
                } else {
                    // The feature that first made it, by live's lines or live's bisection (a composite part, renamed and
                    // off in volume: asm-infento-subs' "Toothed belt pulley 46T", live 3043): the one part of ours that
                    // our copy made.
                    let first_line = studio["live"].as_array().into_iter().flatten().find(|l| l["parts"].as_array().is_some_and(|ps| ps.iter().any(|p| p["partId"] == pid)));
                    let maker = first_line.and_then(|l| l["featureId"].as_str()).or_else(|| studio["firstMakers"][pid]["featureId"].as_str());
                    let by_creator_any = || t.part_by_creator(t.len(), pid, &our_ids).filter(|id| solids.iter().any(|s| &s.2 == id));
                    // (Several made by it: the one its part id's order names, else the one not taken nearest live's
                    // volume: asm-suspension's Body from an Extrude of two regions; asm-pattern-std's AR-S1 / AR-S2 of
                    // one Extrude, alike in volume, by their ids.)
                    // (Never a sliver of ours for a part of live's volume: asm-tvc-mount's Inner Ring, 11789 mm³, went to a
                    // 0.014 mm³ "Part 3" its first feature left in ours while our ring came from a later one.)
                    let floor = volume_band(p).map_or(0.0, |(lo, _)| lo * 0.01);
                    let by_creator = || by_creator_any().filter(|id| solids.iter().any(|s| &s.2 == id && s.1 >= floor));
                    let by_maker = maker.and_then(|f| t.feature_ids.get(f)).and_then(|ours| {
                        let head = format!("body:{ours}.");
                        let made: Vec<_> = solids.iter().filter(|s| s.2.starts_with(&head) && s.1 >= floor).collect();
                        if let [one] = made.as_slice() {
                            return Some(one.2.clone());
                        }
                        if let Some(n) = by_creator().filter(|n| made.iter().any(|s| &s.2 == n)) {
                            return Some(n);
                        }
                        // (Live's band, else the volume of its per-feature lines: asm-pattern-std 36b90f's live.jsonl.)
                        let mid = volume_band(p).map(|(lo, hi)| (lo + hi) * 0.5).or_else(|| p["volume"].as_f64())?;
                        made.into_iter().filter(|s| !taken.contains(&s.2)).min_by(|a, b| (a.1 - mid).abs().total_cmp(&(b.1 - mid).abs())).map(|s| s.2.clone())
                    });
                    // (Then the nearest in volume within 10 %, not taken, not another's fit: the Inner Ring, ours 4 % short.)
                    let by_volume = || {
                        let mid = volume_band(p).map(|(lo, hi)| (lo + hi) * 0.5)?;
                        solids.iter().filter(|s| !taken.contains(&s.2) && !fitting.contains(&s.2) && (s.1 - mid).abs() < mid * 0.1).min_by(|a, b| (a.1 - mid).abs().total_cmp(&(b.1 - mid).abs())).map(|s| s.2.clone())
                    };
                    match by_maker.or_else(|| by_centroid(p, &taken)).or_else(by_volume) {
                        Some(n) => n,
                        None => match by_creator() {
                            Some(n) if fitting.contains(&n) => solids.iter().map(|s| &s.2).find(|n| !taken.contains(n) && !fitting.contains(n)).cloned().unwrap_or(n),
                            Some(n) => n,
                            // Nothing else: what its feature made, a sliver too, rather than no part (asm-suspension's
                            // Knuckle: our 805e29 leaves it a sliver where live's fillets succeed; inserted, it is placed).
                            None => by_creator_any()
                                .or_else(|| {
                                    let head = format!("body:{}.", maker.and_then(|f| t.feature_ids.get(f))?);
                                    solids.iter().find(|s| s.2.starts_with(&head) && !taken.contains(&s.2)).map(|s| s.2.clone())
                                })
                                .unwrap_or_else(|| pname.to_string()),
                        },
                    }
                };
                taken.push(ours.clone());
                trace(&format!("{element}: live part {pid} \"{pname}\" -> ours {ours} \"{}\" (volume fits {fits:?})", name_of(&ours)));
                chosen[ix] = Some(ours);
            }
        }
        // Live parts alike in volume (no centroid to tell them apart) took ours in order; a mate connector on one's
        // instance, found on another of that group, settles which is which (asm-tvc-mount's SG90 import: JF/ and KFDB,
        // 22.1 mm³ each, Parallel 1's face on our .384, not the .448 KFDB took).
        for (ix, p) in listed.iter().enumerate() {
            let group = fits_of(p);
            let (Some(pid), Some(mine)) = (p["partId"].as_str(), chosen[ix].clone()) else { continue };
            if group.len() < 2 {
                continue;
            }
            let on_it = connectors.iter().filter(|(key, (path, ..))| element_at(&key.0, path).as_ref() == Some(element) && instance_at(&key.0, path).is_some_and(|i| i["partId"] == pid));
            // (Its query, else live's point: an import's queries aren't read, asm-tvc-mount.)
            let on_it: Vec<(&Key, &Connector)> = on_it.collect();
            let ends: Vec<String> = on_it.iter().filter_map(|(_, (_, _, q))| t.resolve(q).ok()?.into_iter().next()).collect();
            let found = ends.iter().find_map(|e| t.part_of_entity(e).filter(|b| group.contains(b))).or_else(|| {
                on_it.iter().find_map(|(key, (_, inference, _))| {
                    let at: Vec<String> = t.connector_candidates(inference, *connector_origins.get(*key)?).ok()?.into_iter().map(|(_, b)| b).filter(|b| group.contains(b)).collect();
                    at.first().filter(|b| at.iter().all(|x| x == *b)).cloned()
                })
            });
            let Some(body) = found.filter(|b| *b != mine) else { continue };
            let Some(jx) = chosen.iter().position(|c| c.as_deref() == Some(body.as_str())).filter(|jx| fits_of(listed[*jx]) == group) else { continue };
            trace(&format!("{element}: live part {pid} -> ours {body} by its mate connector (was {mine})"));
            chosen.swap(ix, jx);
        }
        // (Our part named as live's where ours still has its default name: a name is the part's, not a feature's; a
        // part a feature names, as the nut's custDesc per size, keeps it.)
        let default_name = |n: &str| n.strip_prefix("Part ").is_some_and(|k| k.parse::<u32>().is_ok());
        // (Its metadata at the configuration its first instance has.)
        let configuration = levels.iter().flat_map(|l| l.instances.iter()).find(|i| i["elementId"] == element.as_str()).and_then(|i| i["fullConfiguration"].as_str()).map(str::to_string);
        for (p, ours) in listed.iter().zip(chosen) {
            if let (Some(pid), Some(ours)) = (p["partId"].as_str(), ours) {
                if let Some((our_name, _, id)) = solids.iter().find(|s| s.2 == ours).or_else(|| solids.iter().find(|s| s.0 == ours)) {
                    part_bodies.insert((element.clone(), pid.to_string()), id.clone());
                    if let Some(live) = p["name"].as_str().filter(|l| default_name(our_name) && l != our_name && !l.is_empty())
                        && let Err(e) = t.call("part_rename", json!({ "tab": t.tab, "part": id, "name": live }))
                    {
                        res.untranslated.push(format!("{element}: part {pid} not renamed \"{live}\": {e}"));
                    }
                    let standard = levels.iter().flat_map(|l| l.instances.iter()).any(|i| i["elementId"] == element.as_str() && i["partId"] == pid && i["isStandardContent"] == true);
                    // The properties the user set on it (live's metadata), as the Properties dialog and the Material
                    // panel set them: its BOM's part number, description, material. (Not standard content's: its content
                    // feature names it per size, asm-pattern-std's screws.)
                    if let Some((item, own)) = metadata_item(&studio["partMetadata"], configuration.as_deref(), pid).filter(|_| !standard) {
                        for e in set_metadata(&mut t, id, item, own) {
                            res.untranslated.push(format!("{element}: part {pid}'s {e}"));
                        }
                    }
                    // A standard content part has its component's material (our catalogue's default, as live's BOM).
                    if let Some(spec) = p["name"].as_str().filter(|_| standard).and_then(standard_spec_by_part_name)
                        && let Err(e) = t.call("part_set_material", json!({ "tab": t.tab, "parts": [id], "material": spec.material() }))
                    {
                        res.untranslated.push(format!("{element}: part {pid}'s material {}: {e}", spec.material()));
                    }
                    if standard && let Err(e) = t.mark_standard_content() {
                        res.untranslated.push(format!("{element}: not marked standard content: {e}"));
                    }
                    if standard {
                        let errors = configure_standard_sizes(&mut t, asm, element, pid, id, levels.iter().flat_map(|l| l.instances.iter().copied()));
                        res.untranslated.extend(errors.into_iter().map(|e| format!("{element}: {e}")));
                    }
                }
                part_names.insert((element.clone(), pid.to_string()), ours);
            }
        }
        // A part only another configuration makes (asm-xdev-subs' "Bearings mount", JlD at v1_1_3_3 of a studio whose
        // default makes two): ours there of the feature that made it, with its properties at that configuration.
        for i in levels.iter().flat_map(|l| l.instances.iter()).filter(|i| i["elementId"] == element.as_str() && i["type"] == "Part") {
            let Some(pid) = i["partId"].as_str() else { continue };
            if part_bodies.contains_key(&(element.clone(), pid.to_string())) {
                continue;
            }
            let choices: serde_json::Map<String, Value> = instance_config_entries(i).into_iter().filter(|(n, _)| t.config_inputs.contains(n)).map(|(n, v)| (n, json!(v))).collect();
            if choices.is_empty() {
                continue;
            }
            let Ok(q) = t.call("query_parts", json!({ "tab": t.tab, "configuration": choices })) else { continue };
            let there: Vec<String> = q["parts"].as_array().into_iter().flatten().filter(|p| p["kind"] == "Solid" || p["kind"] == "Composite").filter_map(|p| p["id"].as_str().map(str::to_string)).collect();
            // The body of ours a default part of that name has (asm-xdev-subs' "Hinge Plate", JaD at v1_1_3, is JcD's
            // body there; its creator's gave Mount's), else the one its creator made.
            let base = i["name"].as_str().map(|n| n.rsplit_once(" <").map_or(n, |(b, _)| b)).unwrap_or_default();
            let named = listed.iter().filter(|p| p["name"] == base).filter_map(|p| part_bodies.get(&(element.clone(), p["partId"].as_str()?.to_string()))).find(|b| there.contains(b)).cloned();
            let Some(id) = named.or_else(|| t.part_by_creator(t.len(), pid, &there)) else { continue };
            trace(&format!("{element}: live part {pid} (configuration {choices:?}) -> ours {id}"));
            if let Some((item, _)) = metadata_item(&studio["partMetadata"], i["fullConfiguration"].as_str(), pid) {
                for e in set_metadata(&mut t, &id, item, true) {
                    res.untranslated.push(format!("{element}: part {pid}'s {e}"));
                }
            }
            part_bodies.insert((element.clone(), pid.to_string()), id);
        }
        // Each connector found with the studio in its instance's configuration (an entity's id may differ between
        // configurations: asm-welding-config's Part 8 at Circle1in has its cap edge meet another face), grouped by
        // configuration; then back to the default.
        let mut here: Vec<ToFind> = connectors
            .iter()
            .filter(|(key, (path, ..))| element_at(&key.0, path).as_ref() == Some(element))
            .map(|(key, c)| {
                let choices = instance_at(&key.0, &c.0).map(|i| instance_config_entries(i).into_iter().filter(|(n, _)| t.config_inputs.contains(n)).collect()).unwrap_or_default();
                (key, c, choices)
            })
            .collect();
        here.sort_by(|a, b| a.2.cmp(&b.2));
        let mut active: Vec<(String, String)> = Vec::new();
        // Our part of an instance (its body id), for a connector found by live's point alone.
        let own_part = |instance: Option<&Value>| -> Option<String> {
            let pid = instance?["partId"].as_str()?;
            let ours = part_names.get(&(element.clone(), pid.to_string()))?;
            solids.iter().find(|(n, _, id)| n == ours || id == ours).map(|(.., id)| id.clone())
        };
        for (key, (path, inference, q), choices) in here {
            let path_end = instance_at(&key.0, path);
            // On a sketch the assembly inserts (live's type "Feature"): found on our instance's wire body once it is
            // inserted and placed, at live's point (asm-keyboard-pattern's Fastened 2 / 3, Slider 4).
            if path_end.is_some_and(|i| i["type"] == "Feature") {
                match connector_origins.get(key) {
                    Some(o) => {
                        entities.insert(key.clone(), format!("sketch-at:{},{},{}", o[0], o[1], o[2]));
                    }
                    None => res.untranslated.push(format!("mate connector {}: on a sketch instance, live's point unknown", key.1)),
                }
                continue;
            }
            if choices != active {
                let values: serde_json::Map<String, Value> = choices.iter().map(|(n, v)| (n.clone(), json!(v))).collect();
                if let Err(e) = t.call("config_activate", json!({ "tab": t.tab, "reset": true, "values": values })) {
                    res.untranslated.push(format!("mate connector {}: its configuration not shown ({e})", key.1));
                }
                active = choices;
            }
            // On the part's own origin (live's PART_ORIGIN: no entity; asm-corexy's 11 Fastened on its imported parts).
            if inference == "PART_ORIGIN" {
                entities.insert(key.clone(), "origin".into());
                continue;
            }
            let found = match t.resolve(q) {
                Ok(ids) if !ids.is_empty() => Ok(ids[0].clone()),
                Ok(_) => Err("its entity resolved to nothing".to_string()),
                Err(e) => Err(e),
            };
            // Live's frame, when known, settles an edge's centre or midpoint: the query's edge if its point is there,
            // else the one whose point is (asm-hand-drill-pinslot's Gear Triple Connector: its query read as another
            // hole of the pattern, 4.2 mm off the pin's axis, so every mate of the drill failed with it). Not an axis
            // point or a face's centre: the face's end circles have the same point, not the same frame.
            // On another part of the studio than the instance's (asm-tvc-mount's rings and Revolute 2's two parts read as
            // one edge): the instance's own entity at live's point.
            let own = own_part(path_end);
            let found = match found {
                Ok(e) if own.as_ref().is_some_and(|part| t.part_of_entity(&e).is_some_and(|p| p != *part)) && connector_origins.contains_key(key) => {
                    let (part, o) = (own.clone().unwrap_or_default(), connector_origins[key]);
                    Ok(t.connector_candidates(inference, o).ok().and_then(|c| c.into_iter().find(|(_, p)| *p == part).map(|(id, _)| id)).unwrap_or(e))
                }
                found => found,
            };
            let found = match (found, connector_origins.get(key)) {
                // (By live's point alone: the instance's own entity there first, as parts touching share a circle:
                // asm-tvc-mount's SG90 pin through three of its parts, Cylindrical 1.)
                (Err(_), Some(o)) => match own.as_ref().and_then(|part| t.connector_candidates(inference, *o).ok()?.into_iter().find(|(_, p)| p == part)) {
                    Some((id, _)) => Ok(id),
                    None => t.connector_entity(inference, *o),
                },
                // Nothing on its part there: the query read as another part's edge (asm-welding-config's Part 8 cap
                // edge read as a hole of another part): the one at live's point.
                (Ok(e), Some(o)) if matches!(inference.as_str(), "CENTER" | "MID_POINT") && e.starts_with("edge:") => match t.connector_entities_on_part_of(&e, inference, *o) {
                    Ok(at) if !at.is_empty() && !at.contains(&e) => Ok(at[0].clone()),
                    Ok(at) if at.is_empty() => Ok(own_part(path_end).and_then(|part| t.connector_candidates(inference, *o).ok()?.into_iter().find(|(_, p)| *p == part).map(|(id, _)| id)).unwrap_or(e)),
                    _ => Ok(e),
                },
                (found, _) => found,
            };
            trace(&format!("{name}: mate connector {} -> {found:?}", key.1));
            // A loop's centre on a face (live's LOOP_CENTER: the face, its loop by `secondDeterministicId`, asm-config-
            // assembly's washers on the brackets' holes): the loop's edge too, else the face's edge centred at live's point.
            if inference == "LOOP_CENTER"
                && let Ok(face) = &found
            {
                // (Only an edge bounding the face: another can't give the face's loop, asm-infento-subs' Revolute 10.)
                let bounding: Vec<String> = t.call("query_entities", json!({ "kind": "edges", "of": [face], "limit": 1000 })).ok().map(|r| r["edges"].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str().map(str::to_string)).collect()).unwrap_or_default();
                let by_id = q["second"].as_str().filter(|s| !s.is_empty()).and_then(|s| t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": [s] })).ok()).and_then(|ids| ids.into_iter().find(|i| bounding.contains(i)));
                match by_id.or_else(|| connector_origins.get(key).and_then(|o| t.loop_edge_at(face, *o))) {
                    Some(edge) => {
                        loops.insert(key.clone(), edge);
                    }
                    None => res.untranslated.push(format!("mate connector {}: LOOP_CENTER: its loop on {face} not found (the face's centroid taken)", key.1)),
                }
            }
            // An edge's midpoint or centre, or a vertex, picked on a face (live's query: the face, its second id the edge
            // or vertex; asm-infento-subs' Planar 10, SQCyD / SQC1J; Revolute 15-17's U-block and Multi angle joint holes,
            // not the faces' centroids): the edge's or vertex's point, Z along the face's normal.
            let found = match (inference.as_str(), q["second"].as_str().filter(|s| !s.is_empty())) {
                (point @ ("MID_POINT" | "CENTER" | "POINT"), Some(second)) => {
                    let face = t.resolve(q).ok().and_then(|ids| ids.into_iter().find(|i| i.starts_with("face:")));
                    // The edge of the face's part whose midpoint is at live's point; else the second id's (named at
                    // the feature live read it after, not always ours at the end: Fastened 18's read another edge).
                    let part = face.as_deref().and_then(|f| t.part_of_entity(f));
                    // (Of two there, the one along live's Z: asm-tvc-mount's Parallel 1 on the Rough PCB.)
                    let at_live = connector_origins.get(key).zip(part.clone()).and_then(|(o, part)| {
                        let here: Vec<String> = t.connector_candidates(point, *o).ok()?.into_iter().filter(|(_, p)| *p == part).map(|(id, _)| id).collect();
                        let along = connector_z.get(key).and_then(|z| t.edge_along(&here, *o, *z));
                        along.or_else(|| here.into_iter().next())
                    });
                    // (A centre only at live's point when it is known: a face's centre may be its centroid.)
                    let by_second = !(point == "CENTER" && connector_origins.contains_key(key));
                    // (A point's is a vertex: asm-infento-subs' Planar 15, the crank's corner, not the face's centroid.)
                    let kind = if point == "POINT" { "vertex:" } else { "edge:" };
                    let edge = at_live.or_else(|| by_second.then(|| t.resolve(&json!({ "btType": "BTMIndividualQuery-138", "deterministicIds": [second] })).ok().and_then(|ids| ids.into_iter().find(|i| i.starts_with(kind)))).flatten());
                    trace(&format!("{name}: mate connector {}: {point} on face {face:?}, its second {second} edge {edge:?}", key.1));
                    // (A centre takes the face's normal only on a plane across its circle; else the circle's own axis, as
                    // live: a countersink's cone, or a face of ours not the hole's, asm-infento-subs' Fastened 4 74° off.)
                    let mut across = |face: &str, edge: &str| {
                        let mut of = |kind: &str| t.call("query_entities", json!({ "kind": kind, "part": part.clone().unwrap_or_default(), "limit": 1000 })).ok();
                        let normal = of("faces").and_then(|r| r["faces"].as_array()?.iter().find(|f| f["id"] == face && f["surface"] == "plane").and_then(|f| f3(&f["normal"])));
                        let axis = of("edges").and_then(|r| r["edges"].as_array()?.iter().find(|e| e["id"] == edge).and_then(|e| f3(&e["axis"])));
                        match (normal, axis) {
                            (Some(n), Some(a)) => glam::DVec3::from(n).normalize().dot(glam::DVec3::from(a).normalize()).abs() > 1.0 - 1e-6,
                            (Some(_), None) => true,
                            _ => false,
                        }
                    };
                    match (edge, face) {
                        (Some(edge), Some(face)) => {
                            if point != "CENTER" || across(&face, &edge) {
                                aligns.insert(key.clone(), face);
                            }
                            Ok(edge)
                        }
                        _ => found,
                    }
                }
                _ => found,
            };
            match found {
                Ok(e) => {
                    entities.insert(key.clone(), e);
                }
                Err(e) => res.untranslated.push(format!("mate connector {}: {e}", key.1)),
            }
        }
        if !active.is_empty() {
            let _ = t.call("config_activate", json!({ "tab": t.tab, "reset": true }));
        }
    }
    let occurrences: Vec<&Value> = values(&root["occurrences"]);
    let transform_of = |path: &[String]| occurrences.iter().find(|o| ids(&o["path"]) == path).and_then(|o| o["transform"].as_array()).map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>());
    trace("placing");
    let mut placer = match Translator::new(ctx, &json!({ "features": [] }), HashMap::new()) {
        Ok(t) => t,
        Err(e) => {
            res.untranslated.push(format!("placement: {e}"));
            return res;
        }
    };
    // Subassemblies before the levels that insert them: each an Assembly tab, its instances placed where live has
    // them inside it, its mates added.
    let mut ours: HashMap<Key, String> = HashMap::new();
    let mut made: HashSet<String> = HashSet::new();
    let mut order: Vec<usize> = Vec::new();
    while order.len() + 1 < levels.len() {
        // (A subassembly live didn't send waits for nothing: its instances are reported as not translated.)
        let sent = |e: &str| levels.iter().skip(1).any(|l| l.element == e);
        let next = (1..levels.len()).find(|k| !order.contains(k) && levels[*k].instances.iter().all(|i| i["type"] != "Assembly" || i["elementId"].as_str().is_some_and(|e| made.contains(e) || !sent(e))));
        let Some(k) = next else {
            res.untranslated.push("subassemblies: a cycle, or one not in subAssemblies".into());
            break;
        };
        made.insert(levels[k].element.clone());
        order.push(k);
    }
    order.push(0);
    let mut mate_names: Vec<(String, String)> = Vec::new();
    let mut sub_mates: Vec<(usize, String, String)> = Vec::new();
    let mut suppressed: Vec<(String, Vec<String>)> = Vec::new();
    let mut relations: Vec<(usize, &Value)> = Vec::new();
    for &k in &order {
        let l = &levels[k];
        relations.extend(l.features.iter().filter(|f| f["featureType"] == "mateRelation").map(|f| (k, *f)));
        if k != 0
            && let Err(e) = placer.call("tab_create", json!({ "kind": "assembly", "name": l.tab }))
        {
            res.untranslated.push(format!("subassembly {}: {e}", l.element));
            continue;
        }
        // Its own properties: live's metadata of it (`subAssemblyMetadata`, at its instances' configuration), else as
        // live's BOM row of it shows them: part number, description, vendor, BOM behavior, excluded from all BOMs
        // (asm-xdev-subs' FXAA3-10-F43-SET, "Show Assembly only": its parts no rows; DC12_X430_DUMMY_ASSY_ASM excluded).
        if k != 0 {
            let configuration = levels.iter().flat_map(|l| l.instances.iter()).find(|i| i["elementId"] == l.element.as_str()).and_then(|i| i["fullConfiguration"].as_str()).unwrap_or("default");
            let metadata = &asm["subAssemblyMetadata"][l.element.as_str()];
            let picked = metadata.get(configuration).or_else(|| metadata.get("default")).map(|m| &m["picked"]);
            let row = asm["liveBom"]["root"]["bom"]["bomTable"]["items"].as_array().into_iter().flatten().find(|r| r["itemSource"]["elementId"] == l.element.as_str() && r["itemSource"]["partId"] == "");
            let text = |v: &Value| v.as_str().or(v["label"].as_str()).filter(|v| !v.is_empty() && *v != "N/A").map(str::to_string);
            let mut args = json!({ "tab": l.tab });
            for (ours, meta, theirs) in [("part_number", "Part number", "partNumber"), ("description", "Description", "description"), ("vendor", "Vendor", "vendor"), ("bom_behavior", "Subassembly BOM behavior", "bomBehavior")] {
                if let Some(v) = picked.and_then(|p| text(&p[meta])).or_else(|| row.and_then(|r| text(&r[theirs]))) {
                    args[ours] = json!(v);
                }
            }
            if picked.is_some_and(|p| p["Exclude from all BOMs"] == true) {
                args["exclude_from_bom"] = json!(true);
            }
            if args.as_object().is_some_and(|o| o.len() > 1)
                && let Err(e) = placer.call("assembly_properties", args)
            {
                res.untranslated.push(format!("subassembly {}: its properties: {e}", l.element));
            }
        }
        // The instances, in live's order; ours named as inserted.
        for i in &l.instances {
            let (Some(id), Some(element)) = (i["id"].as_str(), i["elementId"].as_str()) else { continue };
            let source = if i["type"] == "Assembly" { levels.iter().find(|x| x.element == element).map(|x| x.tab.clone()) } else { tabs.get(element).cloned() };
            let Some(source) = source else {
                // Standard content live didn't fetch: ours from the catalogue by its part name.
                let part = i["name"].as_str().and_then(|n| n.rsplit_once(" <")).map(|(n, _)| n);
                if i["isStandardContent"] == true
                    && let Some(spec) = part.and_then(standard_spec_by_part_name)
                {
                    trace(&format!("insert standard {}", i["name"]));
                    let mut args = json!({ "tab": l.tab, "standard": spec.standard, "category": spec.category, "class": spec.class, "component": spec.component, "size": spec.size });
                    if let Some(len) = &spec.length {
                        args["length"] = json!(len);
                    }
                    match placer.call("assembly_insert_standard", args) {
                        Ok(r) => {
                            let inserted = r["inserted"][0].as_str().unwrap_or_default();
                            if let Some(n) = r["instances"].as_array().into_iter().flatten().find(|x| x["id"] == inserted).and_then(|x| x["name"].as_str()) {
                                ours.insert((l.element.clone(), id.to_string()), n.to_string());
                            }
                        }
                        Err(e) => res.untranslated.push(format!("instance {}: {e}", i["name"])),
                    }
                    continue;
                }
                res.untranslated.push(format!("instance {}: its {} {element} wasn't translated", i["name"], if i["type"] == "Assembly" { "subassembly" } else { "Part Studio" }));
                continue;
            };
            let mut args = json!({ "tab": l.tab, "source": source });
            // Its configuration variables (see the studio's synthesized configuration).
            let vars = instance_config_values(i);
            if i["type"] == "Part" && !vars.is_empty() {
                args["configuration"] = config_var_args(&vars);
            }
            // Its List and Checkbox choices, for the inputs its Part Studio has in ours.
            let choices: Vec<(String, Value)> = instance_config_entries(i)
                .into_iter()
                .filter(|(n, _)| !vars.iter().any(|(x, ..)| x == n))
                .filter(|(n, _)| choice_ids.get(element).is_some_and(|ids| ids.contains(n)))
                .map(|(n, v)| {
                    let v = match v.as_str() {
                        "true" => json!(true),
                        "false" => json!(false),
                        _ => json!(v),
                    };
                    (n, v)
                })
                .collect();
            if i["type"] == "Part" && !choices.is_empty() {
                if !args["configuration"].is_object() {
                    args["configuration"] = json!({});
                }
                for (n, v) in choices {
                    args["configuration"][n] = v;
                }
            }
            trace(&format!("insert {}: {args}", i["name"]));
            // A sketch inserted (live's type "Feature"): ours of its feature.
            if i["type"] == "Feature" {
                match i["featureId"].as_str().and_then(|f| studio_features.get(element)?.get(f)) {
                    Some(sketch) => args["sketch"] = json!(sketch),
                    None => {
                        res.untranslated.push(format!("instance {}: sketch {} not in its Part Studio", i["name"], i["featureId"]));
                        continue;
                    }
                }
            }
            if i["type"] == "Part" {
                let key = i["partId"].as_str().map(|p| (element.to_string(), p.to_string()));
                match key.and_then(|k| part_bodies.get(&k).or_else(|| part_names.get(&k))) {
                    Some(n) => args["part"] = json!(n),
                    None => {
                        res.untranslated.push(format!("instance {}: part {} not in its Part Studio's parts list", i["name"], i["partId"]));
                        continue;
                    }
                }
            }
            match placer.call("assembly_insert", args) {
                Ok(r) => {
                    if let Some(n) = r["name"].as_str() {
                        ours.insert((l.element.clone(), id.to_string()), n.to_string());
                    }
                }
                Err(e) => res.untranslated.push(format!("instance {}: {e}", i["name"])),
            }
        }
        // Fixed as live's, placed where live has them: at the root as its occurrences say; inside a subassembly
        // relative to the first occurrence of an instance of it.
        for i in &l.instances {
            let Some(id) = i["id"].as_str() else { continue };
            let Some(name) = ours.get(&(l.element.clone(), id.to_string())).cloned() else { continue };
            let found = occurrences.iter().map(|o| ids(&o["path"])).find(|p| p.last().map(String::as_str) == Some(id) && (k == 0) == (p.len() == 1) && (k == 0 || p.len() >= 2 && element_at("", &p[..p.len() - 1]).as_ref() == Some(&l.element)));
            let Some(p) = found else { continue };
            let o = occurrences.iter().find(|o| ids(&o["path"]) == p).copied();
            let fixed = o.is_some_and(|o| o["fixed"] == true);
            if let Err(e) = placer.call("assembly_set_state", json!({ "tab": l.tab, "instances": [name], "fixed": fixed })) {
                res.untranslated.push(format!("{name}: fixed: {e}"));
            }
            let m = match (transform_of(&p).and_then(|m| mat(&m)), (p.len() > 1).then(|| transform_of(&p[..p.len() - 1]).and_then(|m| mat(&m)))) {
                (Some(m), None) => Some(m),
                (Some(m), Some(Some(parent))) => Some(parent.inverse() * m),
                _ => None,
            };
            if let Some(m) = m
                && let Err(e) = placer.place(&l.tab, &name, &row_major(m))
            {
                res.untranslated.push(format!("{name}: placed: {e}"));
            }
        }
        // Suppressed as live's, once its mates are in (below).
        let names: Vec<String> = l.instances.iter().filter(|i| i["suppressed"] == true).filter_map(|i| ours.get(&(l.element.clone(), i["id"].as_str()?.to_string())).cloned()).collect();
        if !names.is_empty() {
            suppressed.push((l.tab.clone(), names));
        }
        // An occurrence path of this level as our instance names ("Sub <1> > Part 1 <1>").
        let path_names = |path: &[String]| -> Option<String> {
            let mut level = l.element.clone();
            let mut names = Vec::new();
            for id in path {
                names.push(ours.get(&(level.clone(), id.clone()))?.clone());
                level = element_of.get(&(level, id.clone()))?.clone();
            }
            Some(names.join(" > "))
        };
        // Its own mate connectors on the assembly origin ("Assembly XZ plane": Origin's ORIGIN_X / Y / Z, Z along that
        // axis; their X left ours, the Planar mates using them don't turn about it).
        let mut level_connectors: HashMap<String, String> = HashMap::new();
        // (Also one a mate holds, its own "Origin" pick: asm-keyboard-pattern's Fastened 1.)
        let held = l.features.iter().flat_map(|f| f["mateConnectors"].as_array().into_iter().flatten().map(move |m| (m, *f)));
        for (f, owner) in l.features.iter().filter(|f| f["featureType"] == "mateConnector").map(|f| (*f, *f)).chain(held) {
            let origin = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "originQuery").and_then(|p| p["queries"].as_array()).and_then(|q| q.first());
            let Some(axis) = origin.filter(|q| q["featureId"] == "Origin").and_then(|q| q["queryData"].as_str()) else { continue };
            let Some(id) = f["featureId"].as_str() else { continue };
            let held_name = format!("Mate connector of {}", owner["name"].as_str().unwrap_or(id));
            let name = f["name"].as_str().unwrap_or(&held_name);
            let mut args = json!({ "tab": l.tab, "on": { "origin": true }, "name": name });
            match axis {
                "ORIGIN_X" => args["offset"] = json!({ "rotation": "90 deg", "rotation_axis": "y" }),
                "ORIGIN_Y" => args["offset"] = json!({ "rotation": "-90 deg", "rotation_axis": "x" }),
                _ => {}
            }
            match placer.call("assembly_mate_connector", args) {
                Ok(_) => {
                    level_connectors.insert(id.to_string(), name.to_string());
                }
                Err(e) => res.untranslated.push(format!("{name}: {e}")),
            }
        }
        // Live's Between entities connectors: assembly mate connectors of ours (a mate end holds one entity), its own
        // flip and move kept; the mates then name them.
        let held = l.features.iter().flat_map(|f| f["mateConnectors"].as_array().into_iter().flatten().map(move |m| (m, *f)));
        for (f, owner) in l.features.iter().filter(|f| f["featureType"] == "mateConnector").map(|f| (*f, *f)).chain(held) {
            let Some(id) = f["featureId"].as_str() else { continue };
            let key = (l.element.clone(), id.to_string());
            if !betweens.contains(&key) {
                continue;
            }
            let end = |k: &Key| -> Option<Value> {
                let (path, inf, _) = connectors.get(k)?;
                let mut c = json!({ "instance": path_names(path)?, "entity": entities.get(k)? });
                if let Some(i) = inference(inf) {
                    c["inference"] = json!(i);
                }
                Some(c)
            };
            let held_name = format!("Mate connector of {}", owner["name"].as_str().unwrap_or(id));
            let name = f["name"].as_str().filter(|_| f["featureType"] == "mateConnector").unwrap_or(&held_name);
            let (Some(on), Some(between)) = (end(&key), end(&(l.element.clone(), format!("{id}/between")))) else {
                res.untranslated.push(format!("{name}: Between entities: its entities not translated"));
                continue;
            };
            let mut args = json!({ "tab": l.tab, "on": on, "between": between, "name": name });
            if let Some((own, _)) = connector_own.get(&key) {
                for (k, v) in own.as_object().into_iter().flatten() {
                    let k = match k.as_str() {
                        "flip" => "flip_primary",
                        "move" => "offset",
                        k => k,
                    };
                    args[k] = v.clone();
                }
            }
            // (Its Z in the kernel's sense of the circle: turned to live's, as a mate end's below.)
            if args.get("flip_primary").is_none()
                && let Some(z) = connector_z.get(&key).map(|z| glam::DVec3::from(*z))
                && let Some((ours, _)) = placer.connector_frame_local(&l.tab, &args["on"])
                && ours.dot(z) < -0.999
            {
                args["flip_primary"] = json!(true);
            }
            match placer.call("assembly_mate_connector", args) {
                Ok(_) => {
                    level_connectors.insert(id.to_string(), name.to_string());
                }
                Err(e) => res.untranslated.push(format!("{name}: {e}")),
            }
        }
        // Its groups before the mates, the parts held as inserted (asm-suspension's Sub a57340: the Pin, bushings and
        // mounts one rigid group the Lower Control Arm turns about).
        for f in l.features.iter().filter(|f| f["featureType"] == "mateGroup") {
            let name = f["name"].as_str().unwrap_or("").to_string();
            let queries = f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == "occurrencesQuery").and_then(|p| p["queries"].as_array());
            let Some(instances) = queries.into_iter().flatten().map(|q| path_names(&path_of(&q["path"]))).collect::<Option<Vec<String>>>() else {
                res.untranslated.push(format!("{name}: an instance not translated"));
                continue;
            };
            trace(&format!("group {name:?} in {}: {instances:?}", l.tab));
            let tab = l.tab.clone();
            match placer.call("assembly_group", json!({ "tab": tab, "instances": instances })) {
                Ok(v) if f["suppressed"] == true => {
                    if let Err(e) = placer.call("assembly_set_feature_state", json!({ "tab": tab, "features": [v["name"]], "suppressed": true })) {
                        res.untranslated.push(format!("{name}: suppressed: {e}"));
                    }
                }
                Ok(_) => {}
                Err(e) => res.untranslated.push(format!("{name}: {e}")),
            }
        }
        // The mates, between the same connectors.
        // (Width and Tangent are features of their own in live: widthMate, geometryMate.)
        let mate_like = |t: &str| ["BTMMate-", "BTMWidthMate-", "BTMGeometryMate-"].iter().any(|p| t.starts_with(p));
        for f in l.features.iter().filter(|f| f["btType"].as_str().is_some_and(mate_like)) {
            let name = f["name"].as_str().unwrap_or("").to_string();
            let par = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id);
            let ty = match f["featureType"].as_str() {
                Some("widthMate") => Some("width"),
                Some("geometryMate") => Some("tangent"),
                _ => par("mateType").and_then(|p| p["value"].as_str()).and_then(mate_type),
            };
            let Some(ty) = ty else {
                res.untranslated.push(format!("{name}: mate type {:?} not mapped", par("mateType").map(|p| &p["value"])));
                continue;
            };
            let picks = mate_picks(f, ty);
            let mut ends: Vec<Option<Value>> = Vec::new();
            // The ends live can't resolve (its dialog's red "Mate connector of <instance>"): unresolved in ours too, the
            // part left where live leaves it, not found again by live's last point (lead 11-18: asm-pattern-std's
            // Fastened 10 / 11 on AR-S2-108.2's lost hole edge pulled it 10.4 mm).
            let live_msg = f["featureId"].as_str().map_or(&Value::Null, |id| if l.element.is_empty() { &asm["liveMateMessages"][id] } else { &asm["liveMateMessages"][l.element.as_str()][id] });
            let red: Vec<&str> = live_msg["redFields"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            // (Its tooltip's message alone, no end named: both.)
            let all_red = red.is_empty() && live_msg["message"].as_str().is_some_and(|m| m.contains("Mate cannot resolve mate connectors."));
            for q in &picks {
                let end = (|| {
                    let id = q["featureId"].as_str()?;
                    if let Some(name) = level_connectors.get(id) {
                        return Some((json!({ "connector": name }), String::new(), None, None));
                    }
                    let path = connectors.get(&(l.element.clone(), id.to_string())).map_or_else(|| path_of(&q["path"]), |c| c.0.clone());
                    if let Some(live_name) = instance_at(&l.element, &path).and_then(|i| i["name"].as_str())
                        && (all_red || red.contains(&format!("Mate connector of {live_name}").as_str()))
                    {
                        trace(&format!("{name}: its end on {live_name} unresolved, as live's"));
                        return Some((json!({ "instance": path_names(&path)?, "reference": UNRESOLVED_CONNECTOR }), String::new(), None, None));
                    }
                    // A Part Studio's Mate connector on an instance: ours there.
                    if q["btType"].as_str().is_some_and(|t| t.starts_with("BTMPartStudioMateConnectorQuery")) {
                        let path = path_of(&q["path"]);
                        let ours = element_at(&l.element, &path).and_then(|e| studio_features.get(&e)).and_then(|f| f.get(id))?;
                        return Some((json!({ "instance": path_names(&path)?, "reference": format!("mc:{}.0", ours.trim_start_matches("mc:")) }), String::new(), None, None));
                    }
                    let key = (l.element.clone(), id.to_string());
                    let (path, inf, _) = connectors.get(&key)?;
                    if let Some(edge) = loops.get(&key) {
                        return Some((json!({ "instance": path_names(path)?, "reference": format!("implicit:centroid:{edge}"), "align": entities.get(&key)? }), inf.clone(), None, None));
                    }
                    let mut c = json!({ "instance": path_names(path)?, "entity": entities.get(&key)? });
                    if let Some(at) = c["entity"].as_str().and_then(|e| e.strip_prefix("sketch-at:")) {
                        let o: Vec<f64> = at.split(',').filter_map(|x| x.parse().ok()).collect();
                        let instance = c["instance"].as_str()?.to_string();
                        c["entity"] = json!(placer.instance_entity_at(&l.tab, &instance, inf, [*o.first()?, *o.get(1)?, *o.get(2)?])?);
                    }
                    if let Some(i) = inference(inf) {
                        c["inference"] = json!(i);
                    }
                    if let Some(face) = aligns.get(&key) {
                        c["align"] = json!(face);
                    }
                    // (Its own flip and move: live's frame is past them, no correction toward it.)
                    if let Some((own, _)) = connector_own.get(&key) {
                        for (k, v) in own.as_object().into_iter().flatten() {
                            c[k] = v.clone();
                        }
                        return Some((c, inf.clone(), None, None));
                    }
                    Some((c, inf.clone(), connector_z.get(&key).copied(), connector_origins.get(&key).copied()))
                })();
                // An axis point's Z runs along its cylinder's axis, an edge point's along its curve or circle axis, in
                // the kernel's own sense (Parasolid's and OCCT's differ: rack-pinion's full round fillet, robotic-arm's
                // base edge midpoint): flipped where live's frame has it the other way. A circle's centre often sits
                // on the hole's other rim: moved along its axis to live's. (A face's point has its outward normal: no
                // such choice; a part inside a subassembly not yet.)
                ends.push(end.map(|(mut c, inf, live_z, live_o)| {
                    let on_edge = matches!(inf.as_str(), "MID_POINT" | "CENTER") && c["entity"].as_str().is_some_and(|e| e.starts_with("edge:")) && c["instance"].as_str().is_some_and(|i| !i.contains(" > "));
                    // Every end off live's frame (its point or its Z), to tell which connectors read another entity.
                    if let (Some(z), Some(o)) = (live_z.map(glam::DVec3::from), live_o.map(glam::DVec3::from))
                        && let Some((ours_z, ours_o)) = placer.connector_frame_of(&l.tab, &c, true)
                        && (ours_o.distance(o) > 1e-6 || ours_z.dot(z).abs() < 0.999)
                    {
                        let kind = c["entity"].as_str().or(c["reference"].as_str()).and_then(|e| e.split(':').next()).unwrap_or("?");
                        trace(&format!("{name}: OFF {inf} on {} {kind}: live Z {z:?} at {:?} mm, ours Z {ours_z:?} at {:?} mm", c["instance"], o * 1e3, ours_o * 1e3));
                    }
                    if (inf.ends_with("AXIS_POINT") || on_edge)
                        && let Some(z) = live_z.map(glam::DVec3::from)
                        && let Some((ours_z, ours_o)) = placer.connector_frame_local(&l.tab, &c)
                        && ours_z.dot(z).abs() > 0.999
                    {
                        let flip = ours_z.dot(z) < 0.0;
                        if flip {
                            c["flip"] = json!(true);
                        }
                        // Only along the axis off live's point (the hole's other rim: scissor-lift's Revolute 13, 6 mm,
                        // flipped; isaac-ball's Revolute 18, 18 mm, not): moved there.
                        if let Some(o) = live_o.map(glam::DVec3::from) {
                            let d = o - ours_o;
                            let along = d.dot(z);
                            if along.abs() > 1e-7 && (d - z * along).length() < 1e-6 {
                                c["move"] = json!({ "z": format!("{} mm", along * 1e3) });
                            }
                        }
                        if flip || c.get("move").is_some() {
                            trace(&format!("{name}: {inf} on {}{}{}", c["instance"], if flip { " flipped to live's Z" } else { "" }, c.get("move").map(|m| format!(", moved {m}")).unwrap_or_default()));
                        }
                    }
                    c
                }));
            }
            let ends: Option<Vec<Value>> = ends.into_iter().collect();
            let Some(ends) = ends.filter(|e| if ty == "width" { (3..=4).contains(&e.len()) } else { e.len() == 2 }) else {
                for q in &picks {
                    let key = (l.element.clone(), q["featureId"].as_str().unwrap_or_default().to_string());
                    trace(&format!("{name}: end {} {}: path {:?}, entity {:?}", key.1, q["btType"], connectors.get(&key).map(|c| path_names(&c.0)), entities.get(&key)));
                }
                res.untranslated.push(format!("{name}: its connectors not translated"));
                continue;
            };
            let mut args = json!({ "tab": l.tab, "type": ty, "a": ends[0], "b": ends[1], "name": name });
            for (key, end) in ["c", "d"].into_iter().zip(&ends[2..]) {
                args[key] = end.clone();
            }
            // As stored: the flip, the secondary axis's quarter turns, the offset; a parameter left out (live's UI
            // fetch) has its default, false and PLUS_X, not the dialog's choice.
            let flip = par(if ty == "tangent" { "flipAlignment" } else { "primaryAxisAlignment" }).and_then(|p| p["value"].as_bool()).unwrap_or(false);
            args["flip_primary"] = json!(flip);
            let turns = par("secondaryAxisAlignment").and_then(|p| p["value"].as_str()).map_or(Some(0), |v| ["PLUS_X", "PLUS_Y", "MINUS_X", "MINUS_Y"].iter().position(|x| *x == v));
            if let Some(turns) = turns {
                args["reorient_secondary"] = json!(turns);
            }
            if par("mateOffsetEnabled").is_some_and(|p| p["value"] == true) {
                let expr = |id: &str, unit: &str| par(id).map(|p| p["expression"].as_str().map(str::to_string).unwrap_or_else(|| format!("{} {unit}", p["value"].as_f64().unwrap_or(0.0))));
                let mut offset = json!({});
                for (axis, id) in [("x", "mateOffsetDistanceX"), ("y", "mateOffsetDistanceY"), ("z", "mateOffsetDistanceZ")] {
                    if let Some(e) = expr(id, "m") {
                        offset[axis] = json!(e);
                    }
                }
                if let Some(e) = expr("rotation", "rad") {
                    offset["rotation"] = json!(e);
                }
                args["offset"] = offset;
                if let Some(axis) = par("rotationType").and_then(|p| p["value"].as_str()).and_then(|v| v.strip_prefix("ABOUT_")) {
                    args["rotation_axis"] = json!(axis.to_lowercase());
                }
            }
            trace(&format!("mate {} {args}", args["name"]));
            let tab = args["tab"].clone();
            match placer.call("assembly_mate", args) {
                Ok(_) => {
                    // Suppressed in live (asm-hand-drill-pinslot's Cylindrical 29 and Planar 3, live 3004): suppressed.
                    if f["suppressed"] == true
                        && let Err(e) = placer.call("assembly_set_feature_state", json!({ "tab": tab, "features": [name], "suppressed": true }))
                    {
                        res.untranslated.push(format!("{name}: suppressed: {e}"));
                    }
                    if k == 0 {
                        mate_names.push((f["featureId"].as_str().unwrap_or("").to_string(), name));
                    } else {
                        sub_mates.push((k, f["featureId"].as_str().unwrap_or("").to_string(), name));
                    }
                }
                Err(e) => res.untranslated.push(format!("{name}: {e}")),
            }
        }
    }
    let top: Vec<&Value> = occurrences.iter().copied().filter(|o| ids(&o["path"]).len() == 1).collect();
    let top_name = |o: &Value| ids(&o["path"]).first().and_then(|id| ours.get(&(String::new(), id.clone()))).cloned();
    // Adding a mate snaps its connectors into line as the dialog does; live's places are after any drag since: moved
    // there again, the mates solving. All held fixed while placed (a free one dragged pulls its mated neighbours and
    // stops short), compared there, then freed as live has them.
    let held: Vec<String> = top.iter().filter(|o| o["fixed"] != true).filter_map(|o| top_name(o)).collect();
    if !held.is_empty()
        && let Err(e) = placer.call("assembly_set_state", json!({ "tab": "Assembly 1", "instances": held, "fixed": true }))
    {
        res.differences.push(format!("holding the instances: {e}"));
    }
    // (Fixed ones too: a mate's snap may have turned one: asm-isaac-ball's Part 1 <15>.)
    for o in &top {
        let Some(name) = top_name(o) else { continue };
        if let Some(m) = o["transform"].as_array().map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
            && let Err(e) = placer.place("Assembly 1", &name, &m)
        {
            res.differences.push(format!("{name}: not moved to live's place after the mates: {e}"));
        }
    }
    // Inside each subassembly instance its instances where live has that one's (a flexible subassembly's instances
    // differ): set in the tab holding the subassembly instance, relative to that tab's occurrence; a subassembly
    // used more than once there takes its first occurrence's.
    // Deepest first: a level's own nested places are in before the level above reads where its parts land.
    let mut placed_inside: HashSet<(String, String)> = HashSet::new();
    let mut tab_lists: HashMap<String, Value> = HashMap::new();
    let mut deepest_first = occurrences.clone();
    deepest_first.sort_by_key(|o| std::cmp::Reverse(ids(&o["path"]).len()));
    // A level's places in each tab go in together (`place_all`), before the level above reads them.
    let mut pending: Vec<(String, String, Vec<f64>)> = Vec::new();
    let flush = |placer: &mut Translator<'_>, pending: &mut Vec<(String, String, Vec<f64>)>, tab_lists: &mut HashMap<String, Value>, res: &mut AssemblyResult| {
        let mut tabs: Vec<String> = pending.iter().map(|(t, ..)| t.clone()).collect();
        tabs.dedup();
        for tab in tabs {
            let places: Vec<(String, Vec<f64>)> = pending.iter().filter(|(t, ..)| *t == tab).map(|(_, n, m)| (n.clone(), m.clone())).collect();
            tab_lists.remove(&tab);
            if let Err(e) = placer.place_all(&tab, &places) {
                res.differences.push(format!("{tab} › {}: not moved to live's place: {e}", places.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ")));
            }
        }
        pending.clear();
    };
    let mut depth = 0;
    for o in deepest_first {
        let p = ids(&o["path"]);
        if p.len() < 2 {
            continue;
        }
        if p.len() != depth {
            flush(&mut placer, &mut pending, &mut tab_lists, &mut res);
            depth = p.len();
        }
        let (outer, inner) = p.split_at(p.len() - 2);
        let level = element_at("", outer);
        let Some(level) = level else { continue };
        let Some(tab) = levels.iter().find(|l| l.element == level).map(|l| l.tab.clone()) else { continue };
        let Some(sub) = ours.get(&(level.clone(), inner[0].clone())) else { continue };
        let Some(child) = element_at(&level, &inner[..1]).and_then(|e| ours.get(&(e, inner[1].clone()))) else { continue };
        let name = format!("{sub} > {child}");
        if !placed_inside.insert((tab.clone(), name.clone())) {
            continue;
        }
        // A subassembly whose own parts don't follow its occurrence but move together (a flexible one turned inside:
        // asm-xdev-subs' SFRRGA3-29-P25 in Latch pusher linkage <1>, its parts turned over against <2>'s): where its parts
        // land with their places in our tab of it, when they all agree on it.
        // (Its parts as the tab of `sub` has them inside it, that tab's own nested places included: three levels deep,
        // asm-xdev-subs' FXAA3-7-F5-SET <2> in linkage in Latch pusher linkage; else as its own tab has them.)
        let mut frames: Vec<glam::DMat4> = Vec::new();
        let mut list_of = |tab: &str| -> Option<Value> {
            if !tab_lists.contains_key(tab)
                && let Ok(list) = placer.call("assembly_list", json!({ "tab": tab }))
            {
                tab_lists.insert(tab.to_string(), list);
            }
            tab_lists.get(tab).cloned()
        };
        let pose = |i: &Value, k: f64| -> Option<glam::DMat4> {
            let r: Vec<f64> = i["rotation"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
            let (&[x, y, z, w], Some(t)) = (r.as_slice(), f3(&i["translation"])) else { return None };
            Some(glam::DMat4::from_rotation_translation(glam::DQuat::from_xyzw(x, y, z, w), glam::DVec3::from(t) * k))
        };
        let holder = element_at("", &p[..p.len() - 1]).and_then(|e| levels.iter().find(|l| l.element == e).map(|l| l.tab.clone())).and_then(|t| list_of(&t));
        let child_in_holder = holder.as_ref().and_then(|l| l["instances"].as_array()?.iter().find(|i| i["name"] == child.as_str()).and_then(|i| pose(i, per_unit(&l["units"]))));
        if let Some((sub_element, sub_tab)) = element_at("", &p).and_then(|e| levels.iter().find(|l| l.element == e).map(|l| (e, l.tab.clone()))) {
            let list = list_of(&sub_tab);
            for q in occurrences.iter().map(|o| ids(&o["path"])).filter(|q| q.len() == p.len() + 1 && q[..p.len()] == p[..]) {
                let Some(leaf) = q.last().and_then(|id| ours.get(&(sub_element.clone(), id.clone()))) else { continue };
                let in_holder = holder.as_ref().zip(child_in_holder).and_then(|(l, c)| {
                    let path = format!("{child} > {leaf}");
                    let o = l["occurrences"].as_array()?.iter().find(|o| o["path"] == path.as_str())?;
                    Some(c.inverse() * pose(o, per_unit(&l["units"]))?)
                });
                let own = || list.as_ref().and_then(|l| l["instances"].as_array()?.iter().find(|i| i["name"] == leaf.as_str()).and_then(|i| pose(i, per_unit(&l["units"]))));
                let Some(local) = in_holder.or_else(own) else { continue };
                if let Some(c) = transform_of(&q).and_then(|m| mat(&m)) {
                    frames.push(c * local.inverse());
                }
            }
        }
        let agree = |a: &glam::DMat4, b: &glam::DMat4| a.to_cols_array().iter().zip(b.to_cols_array()).all(|(x, y)| (x - y).abs() < 1e-6);
        let by_part = frames.first().filter(|f| frames.iter().all(|g| agree(f, g))).copied();
        if !frames.is_empty() {
            trace(&format!("{tab} › {name}: {} parts' frames, {}", frames.len(), by_part.map_or("they differ".to_string(), |f| format!("at {:?} mm, its occurrence {:?} mm", (f.w_axis.truncate() * 1e3).to_array(), transform_of(&p).and_then(|m| mat(&m)).map(|m| (m.w_axis.truncate() * 1e3).to_array())))));
        }
        let m = match (by_part.or_else(|| transform_of(&p).and_then(|m| mat(&m))), outer.is_empty()) {
            (Some(m), true) => m,
            (Some(m), false) => match transform_of(outer).and_then(|m| mat(&m)) {
                Some(frame) => frame.inverse() * m,
                None => continue,
            },
            _ => continue,
        };
        pending.push((tab, name, row_major(m)));
    }
    flush(&mut placer, &mut pending, &mut tab_lists, &mut res);
    // Deeper ones (a flexible subassembly inside a flexible subassembly instance) in this assembly too, one place per
    // occurrence as live keeps them (asm-bjr-config: Sub 8c440a's grub screws differ in Sub c1e15f <2> and <3>; the
    // tab of Sub c1e15f holds one for all), shallowest first so their holders are in place.
    let mut deep: Vec<Vec<String>> = occurrences.iter().map(|o| ids(&o["path"])).filter(|p| p.len() > 2).collect();
    deep.sort_by_key(Vec::len);
    for p in deep {
        let mut level = String::new();
        let mut names = Vec::new();
        for id in &p {
            let Some(n) = ours.get(&(level.clone(), id.clone())) else { break };
            names.push(n.clone());
            let Some(e) = element_at(&level, std::slice::from_ref(id)) else { break };
            level = e;
        }
        let (true, Some(m)) = (names.len() == p.len(), transform_of(&p).and_then(|m| mat(&m))) else { continue };
        let name = names.join(" > ");
        if let Err(e) = placer.place("Assembly 1", &name, &row_major(m)) {
            trace(&format!("{name}: not placed per occurrence: {e}"));
        }
    }
    // The relations between the mates (live's mateRelation), once every part is at live's place: a relation holds its
    // mates' values as they are when it is made.
    let mut relation_names: Vec<(String, String)> = Vec::new();
    for (k, f) in relations {
        let live_name = f["name"].as_str().unwrap_or("");
        let par = |id: &str| f["parameters"].as_array().into_iter().flatten().find(|p| p["parameterId"] == id);
        let Some(ty) = par("relationType").and_then(|p| p["value"].as_str()).map(str::to_lowercase) else {
            res.untranslated.push(format!("{live_name}: no relation type"));
            continue;
        };
        // (Its mates by live's names, as ours are named; a flexible subassembly's through its instances, live infento
        // Gear 2: "Sub <1> > Revolute 2".)
        let mate_name = |q: &Value| -> Option<String> {
            let path = ids(&q["path"]);
            let (mut level, mut names) = (levels[k].element.clone(), Vec::new());
            for id in &path {
                names.push(ours.get(&(level.clone(), id.clone()))?.clone());
                level = element_of.get(&(level, id.clone()))?.clone();
            }
            // (By the level's /features, else its definition's: infento's export has no subAssemblyFeatures.)
            let at = levels.iter().find(|l| l.element == level)?;
            let name = at.features.iter().find(|m| m["featureId"] == q["featureId"]).map(|m| &m["name"]);
            let name = name.or_else(|| at.defs.iter().find(|m| m["id"] == q["featureId"]).map(|m| &m["featureData"]["name"]))?;
            names.push(name.as_str()?.to_string());
            Some(names.join(" > "))
        };
        let mates: Vec<String> = par("matesQuery").and_then(|p| p["queries"].as_array()).into_iter().flatten().filter_map(mate_name).collect();
        // Screw and Rack and pinion: a length per revolution; Gear and Linear: a ratio.
        let length = matches!(ty.as_str(), "screw" | "rack_and_pinion");
        let ratio = par(if length { "relationLength" } else { "relationRatio" }).and_then(|p| p["expression"].as_str().map(str::to_string).or_else(|| p["value"].as_f64().map(|v| if length { format!("{v} m") } else { v.to_string() })));
        let reverse = par("reverseDirection").is_some_and(|p| p["value"] == true);
        let mut args = json!({ "tab": levels[k].tab, "type": ty, "mates": mates, "reverse": reverse });
        if let Some(r) = ratio {
            args["ratio"] = json!(r);
        }
        trace(&format!("relation {live_name} {args}"));
        match placer.call("assembly_relation", args) {
            Ok(r) => {
                let ours = r["name"].as_str().unwrap_or("").to_string();
                if f["suppressed"] == true
                    && let Err(e) = placer.call("assembly_set_feature_state", json!({ "tab": levels[k].tab, "features": [ours], "suppressed": true }))
                {
                    res.untranslated.push(format!("{live_name}: suppressed: {e}"));
                }
                if k == 0 {
                    relation_names.push((f["featureId"].as_str().unwrap_or("").to_string(), ours));
                }
            }
            Err(e) => res.untranslated.push(format!("{live_name}: {e}")),
        }
    }
    trace("comparing");
    // Compared with live: each occurrence's place (a top-level instance by its placement, a part inside a
    // subassembly by assembly_list's occurrences; a subassembly inside another is placed by its parts), each mate's
    // status.
    let ours_list = match placer.call("assembly_list", json!({ "tab": "Assembly 1" })) {
        Ok(l) => l,
        Err(e) => {
            res.differences.push(format!("assembly_list: {e}"));
            return res;
        }
    };
    let k = per_unit(&ours_list["units"]);
    let names_of = |path: &[String]| -> Option<String> {
        let mut level = String::new();
        let mut names = Vec::new();
        for id in path {
            names.push(ours.get(&(level.clone(), id.clone()))?.clone());
            level = element_of.get(&(level, id.clone()))?.clone();
        }
        Some(names.join(" > "))
    };
    for o in &occurrences {
        let p = ids(&o["path"]);
        if p.len() > 1 && element_at("", &p).is_some_and(|e| levels.iter().any(|l| l.element == e)) {
            continue;
        }
        // (An instance of a part live can't resolve, its partId empty, is red in live and nothing in ours: a live defect,
        // not counted. asm-hand-drill-pinslot's "Gearbox Spring <3>".)
        if let Some(i) = p.last().and_then(|id| levels.iter().flat_map(|l| l.instances.iter()).find(|i| i["id"] == id.as_str() && i["type"] == "Part" && i["partId"] == ""))
        {
            res.live_defects.push(format!("{}: live's instance names no part (partId \"\")", i["name"].as_str().unwrap_or("")));
            continue;
        }
        res.occurrences += 1;
        let Some(name) = names_of(&p) else {
            res.differences.push(format!("occurrence {}: not inserted", o["path"]));
            continue;
        };
        let found = if p.len() == 1 { ours_list["instances"].as_array().into_iter().flatten().find(|i| i["name"] == name.as_str()) } else { ours_list["occurrences"].as_array().into_iter().flatten().find(|i| i["path"] == name.as_str()) };
        let Some(i) = found else {
            res.differences.push(format!("{name}: not in ours"));
            continue;
        };
        let Some((t, q)) = o["transform"].as_array().map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).and_then(|m| transform_parts(&m)) else { continue };
        let ot: Vec<f64> = (0..3).map(|j| i["translation"][j].as_f64().unwrap_or(f64::NAN) * k).collect();
        let oq: Vec<f64> = (0..4).map(|j| i["rotation"][j].as_f64().unwrap_or(f64::NAN)).collect();
        let dt = (0..3).map(|j| (ot[j] - t[j]).abs()).fold(0.0, f64::max);
        // q and −q are one rotation.
        let dq = (0..4).map(|j| (oq[j] - q[j]).abs()).fold(0.0, f64::max).min((0..4).map(|j| (oq[j] + q[j]).abs()).fold(0.0, f64::max));
        if dt <= 1e-6 && dq <= 1e-6 {
            res.occurrences_matching += 1;
        } else {
            res.differences.push(format!("{name}{}: at {:?} mm, rotation {oq:?}; live {:?} mm, {q:?} (off {:.6} mm / {:.2e})", if i["fixed"] == true { " (fixed)" } else { "" }, ot.iter().map(|c| c * 1e3).collect::<Vec<_>>(), t.map(|c| c * 1e3), dt * 1e3, dq));
        }
    }
    // Freed: live's places satisfy its mates, so ours shouldn't move them.
    // Instances suppressed in the configuration live fetched (asm-config-assembly's washers, retaining rings and screws
    // in its default), after their places are compared (live lists their occurrences): their mates are inactive, which
    // live's capture reports as ERROR.
    for (tab, names) in &suppressed {
        if let Err(e) = placer.call("assembly_set_state", json!({ "tab": tab, "instances": names, "suppressed": true })) {
            res.untranslated.push(format!("{tab}: suppressed instances: {e}"));
        }
    }
    let after = if held.is_empty() && suppressed.is_empty() {
        Ok(ours_list.clone())
    } else {
        let freed = if held.is_empty() { Ok(Value::Null) } else { placer.call("assembly_set_state", json!({ "tab": "Assembly 1", "instances": held, "fixed": false })) };
        freed.and_then(|_| placer.call("assembly_list", json!({ "tab": "Assembly 1" })))
    };
    let Ok(after) = after else {
        res.differences.push("freeing the placed instances failed".into());
        return res;
    };
    let states = &asm["features"]["featureStates"];
    let mut solved = None;
    for (id, name) in &mate_names {
        res.mates += 1;
        // Live's status: its latest reading (mate-messages.json, live 11-15: infento's Fastened 8 is OK there, ERROR in
        // the older fetch), else the fetch's featureStates.
        let latest = &asm["liveMateMessages"][id.as_str()];
        let live_status = latest["liveStatusNow"].as_str().or(latest["status"].as_str()).or(states[id.as_str()]["featureStatus"].as_str()).unwrap_or("OK");
        let live_ok = live_status == "OK";
        let Some(m) = after["mates"].as_array().into_iter().flatten().find(|m| m["name"] == name.as_str()) else { continue };
        // A suppressed one: as live if ours is suppressed too.
        if root["features"].as_array().into_iter().flatten().any(|f| f["id"] == id.as_str() && f["suppressed"] == true) {
            if m["suppressed"] == true {
                res.mates_matching += 1;
            } else {
                res.differences.push(format!("{name}: active, live suppressed"));
            }
            continue;
        }
        // (An inactive mate, an instance of it suppressed, is ERROR in live's capture: asm-config-assembly, live 2580.)
        let inactive = m["message"].as_str().is_some_and(|t| t.contains("instances is suppressed"));
        let ok = m["ok"] == true && !inactive;
        // Live can't resolve its connectors or instances (its tooltip's message, or the dialog's red entries).
        let live_msg = &asm["liveMateMessages"][id.as_str()];
        let red: Vec<&str> = live_msg["redFields"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let unresolved = live_msg["message"].as_str().filter(|t| ["Mate cannot resolve mate connectors.", "Failed to resolve the instance for mate."].contains(t)).map(str::to_string).or_else(|| (!red.is_empty()).then(|| format!("{} unresolved", red.join(", "))));
        if ok == live_ok {
            res.mates_matching += 1;
            // (Traced: each end's offset from live's frame, Z and X angles: a mate OK on both sides whose X turns its
            // part, asm-scissor-lift's Fastened 35.)
            if ok && tracing
                && let Some(e) = mate_ends_off(&mut *placer.ctx, &mut solved, root, name)
            {
                trace(&format!("{name}: {e}"));
            }
        } else if let Some(why) = unresolved.filter(|_| ok) {
            res.mates_matching += 1;
            res.live_defects.push(format!("{name}: live ERROR ({why}), ours solves it"));
        } else {
            let ends = mate_ends_off(&mut *placer.ctx, &mut solved, root, name).map(|e| format!("; {e}")).unwrap_or_default();
            res.differences.push(format!("{name}: {}, live {}{ends}", if ok { "OK".to_string() } else { format!("error ({})", m["message"].as_str().unwrap_or("")) }, live_status));
        }
    }
    // The relations, counted with the mates (live's mate features too): their status against live's.
    for (id, name) in &relation_names {
        res.mates += 1;
        let live_status = states[id.as_str()]["featureStatus"].as_str().unwrap_or("OK");
        let Some(r) = after["relations"].as_array().into_iter().flatten().find(|r| r["name"] == name.as_str()) else { continue };
        let ok = r["ok"] == true && r["inactive"] != true;
        if ok == (live_status == "OK") {
            res.mates_matching += 1;
        } else {
            res.differences.push(format!("{name}: {}, live {live_status}", if ok { "OK".to_string() } else { format!("error ({})", r["message"].as_str().unwrap_or("")) }));
        }
    }
    // Inside the subassemblies (not scored, their mates' placements are the occurrences'): ours that fail where
    // live's are OK, to tell why a subassembly's parts are off (asm-xdev-subs' nested ones).
    let mut lists: HashMap<usize, Value> = HashMap::new();
    for (lk, id, name) in &sub_mates {
        let l = &levels[*lk];
        if !lists.contains_key(lk) {
            let Ok(list) = placer.call("assembly_list", json!({ "tab": l.tab })) else { continue };
            lists.insert(*lk, list);
        }
        let list = &lists[lk];
        let live = asm["subAssemblyFeatures"][l.element.as_str()]["featureStates"][id.as_str()]["featureStatus"].as_str().unwrap_or("OK");
        if let Some(m) = list["mates"].as_array().into_iter().flatten().find(|m| m["name"] == name.as_str())
            && m["ok"] != true
            && live == "OK"
        {
            res.untranslated.push(format!("{} › {name}: error ({}), live OK", l.tab, m["message"].as_str().unwrap_or("")));
        }
    }
    let at = |l: &Value, name: &str| l["instances"].as_array().into_iter().flatten().find(|i| i["name"] == name).map(|i| (0..3).map(|j| i["translation"][j].as_f64().unwrap_or(f64::NAN) * k).collect::<Vec<_>>());
    for name in &held {
        if let (Some(a), Some(b)) = (at(&ours_list, name), at(&after, name)) {
            let moved = (0..3).map(|j| (a[j] - b[j]).abs()).fold(0.0, f64::max);
            if moved > 1e-6 {
                res.differences.push(format!("{name}: freed at live's place, our mates move it {:.6} mm", moved * 1e3));
            }
        }
    }
    // Our subassembly tabs by live's assembly names (its instances' name without " <n>": the BOM's row).
    let sub_names: HashMap<String, String> = levels
        .iter()
        .skip(1)
        .filter_map(|l| {
            let i = levels.iter().flat_map(|x| x.instances.iter()).find(|i| i["type"] == "Assembly" && i["elementId"] == l.element.as_str())?;
            let n = i["name"].as_str()?;
            Some((l.tab.clone(), n.rsplit_once(" <").map_or(n, |(base, _)| base).to_string()))
        })
        .collect();
    compare_bom(&mut placer, asm, &sub_names, &mut res);
    res
}

/// Our structured BOM of the top-level assembly against live's multi-level one (`liveBom`, the corpus' bom.json),
/// row by row in order (a row of one of our subassembly tabs under live's assembly name, `sub_names`).
fn compare_bom(placer: &mut Translator, asm: &Value, sub_names: &HashMap<String, String>, res: &mut AssemblyResult) {
    let Some(live) = asm["liveBom"]["root"]["bom"]["bomTable"]["items"].as_array() else { return };
    res.bom_rows = live.len();
    let columns = ["Item", "Quantity", "Name", "Part number", "Description", "Material"];
    let ours = match placer.call("assembly_bom", json!({ "tab": "Assembly 1", "type": "structured", "columns": columns, "show_excluded": false, "show_top_level": false })) {
        Ok(r) => r["rows"].as_array().cloned().unwrap_or_default(),
        Err(e) => {
            res.untranslated.push(format!("BOM: {e}"));
            return;
        }
    };
    // (Trimmed: live keeps a library name's trailing space, "Nylon ", its panel doesn't show it.)
    let text = |v: &Value| v.as_str().map(|s| s.trim().to_string()).unwrap_or_else(|| if v.is_null() { String::new() } else { v.to_string() });
    // (No material: live's API gives "", its BOM panel "- None -", as ours.)
    let material = |v: &Value| Some(text(v)).filter(|t| !t.is_empty()).unwrap_or_else(|| "- None -".into());
    // (A subassembly's row: no material in either; ours leaves the cell empty.)
    let name = |o: &Value| sub_names.get(&text(&o["name"])).cloned().unwrap_or_else(|| text(&o["name"]));
    type Row = (u64, String, f64, String, String, String);
    let live_rows: Vec<Row> = live.iter().map(|l| (l["itemSource"]["indentLevel"].as_u64().unwrap_or(0), text(&l["name"]), l["quantity"].as_f64().unwrap_or(0.0), text(&l["partNumber"]), text(&l["description"]), material(&l["material"]["displayName"]))).collect();
    let our_rows: Vec<Row> = ours.iter().map(|o| (o["depth"].as_u64().unwrap_or(0), name(o), o["quantity"].as_f64().unwrap_or(0.0), text(&o["cells"]["Part number"]), text(&o["cells"]["Description"]), material(&o["cells"]["Material"]))).collect();
    // Each row with the name of the row it sits under (the nearest one above it with a smaller indent).
    let keyed = |rows: &[Row]| -> Vec<(String, Row)> {
        let mut stack: Vec<(u64, String)> = Vec::new();
        rows.iter()
            .map(|r| {
                while stack.last().is_some_and(|(d, _)| *d >= r.0) {
                    stack.pop();
                }
                let parent = stack.last().map(|(_, n)| n.clone()).unwrap_or_default();
                stack.push((r.0, r.1.clone()));
                (parent, r.clone())
            })
            .collect()
    };
    // A live row is as live when ours has a row with the same fields under the same parent (each of ours used once);
    // the order is reported apart.
    let mut left = keyed(&our_rows);
    let mut order = Vec::new();
    let mut shown = 0;
    let failed = failed_pattern_instances(asm);
    for (i, row) in keyed(&live_rows).into_iter().enumerate() {
        if let Some(j) = left.iter().position(|r| *r == row) {
            res.bom_matching += 1;
            order.push(our_rows.iter().position(|r| *r == row.1).unwrap_or(j));
            left.remove(j);
            continue;
        }
        // Live leaves the instances of a pattern it can't compute out of its BOM; ours places them (lead 11-18:
        // asm-pattern-std's Linear pattern 5, its direction lost, AR-HR-482-D600 ×2 in live, ×3 in ours).
        let extra = failed.get(&row.1.1).copied().unwrap_or(0.0);
        let short = |(parent, r): &(String, Row)| *parent == row.0 && r.2 == row.1.2 + extra && (&r.0, &r.1, &r.3, &r.4, &r.5) == (&row.1.0, &row.1.1, &row.1.3, &row.1.4, &row.1.5);
        if let Some(j) = left.iter().position(short).filter(|_| extra > 0.0) {
            res.bom_matching += 1;
            res.live_defects.push(format!("BOM {:?}: ×{}, live ×{} without the instances of its failed pattern", row.1.1, left[j].1.2, row.1.2));
            order.push(our_rows.iter().position(|r| *r == left[j].1).unwrap_or(j));
            left.remove(j);
        } else if shown < 3 {
            shown += 1;
            res.differences.push(format!("BOM row {} (under {:?}): live {:?}, not in ours", i + 1, row.0, row.1));
        }
    }
    for (parent, r) in left.iter().take(3) {
        res.differences.push(format!("BOM: ours has {r:?} under {parent:?}, live doesn't"));
    }
    if ours.len() != live.len() {
        res.differences.push(format!("BOM: {} rows, live {}", ours.len(), live.len()));
    }
    if order.windows(2).any(|w| w[0] > w[1]) {
        res.differences.push("BOM: the matching rows in another order than live's".into());
    }
}

/// How many instances of each part (its BOM name, the instance name without " <n>") the patterns live has in ERROR
/// made, at the top level and in the subassemblies (`mate-messages.json`'s latest status, else the fetch's).
fn failed_pattern_instances(asm: &Value) -> HashMap<String, f64> {
    let mut counts = HashMap::new();
    let levels = std::iter::once((&asm["rootAssembly"], None)).chain(asm["subAssemblies"].as_array().into_iter().flatten().map(|s| (s, s["elementId"].as_str())));
    for (level, element) in levels {
        let names: HashMap<&str, &str> = level["instances"].as_array().into_iter().flatten().filter_map(|i| Some((i["id"].as_str()?, i["name"].as_str()?))).collect();
        for p in level["patterns"].as_array().into_iter().flatten() {
            let features = match element {
                Some(e) => &asm["subAssemblyFeatures"][e],
                None => &asm["features"],
            };
            // (The pattern's own id isn't its feature's: asm-pattern-std's Linear pattern 5 is Man5… in the
            // instance tree, M26C… in the feature list, whose state is ERROR.)
            let by_name = features["features"].as_array().into_iter().flatten().find(|f| f["name"] == p["name"] && p["name"].is_string()).and_then(|f| f["featureId"].as_str());
            let status = |id: &str| {
                let msg = match element {
                    Some(e) => &asm["liveMateMessages"][e][id],
                    None => &asm["liveMateMessages"][id],
                };
                msg["liveStatusNow"].as_str().or(msg["status"].as_str()).or(features["featureStates"][id]["featureStatus"].as_str()).map(str::to_string)
            };
            if !p["id"].as_str().into_iter().chain(by_name).any(|id| status(id).as_deref() == Some("ERROR")) {
                continue;
            }
            for i in p["seedToPatternInstances"].as_object().into_iter().flat_map(|m| m.values()).filter_map(Value::as_array).flatten() {
                let Some(n) = i.as_str().and_then(|i| names.get(i)) else { continue };
                *counts.entry(n.rsplit_once(" <").map_or(*n, |(base, _)| base).to_string()).or_insert(0.0) += 1.0;
            }
        }
    }
    counts
}

/// A sketch pattern instance id the sketch doesn't list (`<seed>.<group>.<i>.<k>`, `.center` for its centre): the
/// id of instance i mod n of the pattern constraint whose instances share its seed (`sketch`: the sketch feature).
fn pattern_alias(sketch: &Value, id: &str) -> Option<String> {
    let (id, center) = match id.strip_suffix(".center") {
        Some(i) => (i, true),
        None => (id, false),
    };
    let parts: Vec<&str> = id.split('.').collect();
    let [base @ .., _, i, _] = parts.as_slice() else { return None };
    let (prefix, i) = (format!("{}.", base.join(".")), i.parse::<usize>().ok()?);
    for c in sketch["constraints"].as_array().into_iter().flatten() {
        // Its instances (the curves, not their centres) by index.
        let mut instances: Vec<(usize, String)> = c["parameters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| Some((p["parameterId"].as_str()?.strip_prefix("localInstance1,")?.parse().ok()?, p["value"].as_str()?.to_string())))
            .collect();
        if !instances.iter().any(|(_, v)| v.starts_with(&prefix)) {
            continue;
        }
        instances.sort();
        let (_, alias) = instances.get(i % instances.len())?;
        return Some(if center { format!("{alias}.center") } else { alias.clone() });
    }
    None
}

/// A live sketch query that names nothing: no query string, no ids, and no nested query (an edge's and a face's) with
/// a string either.
fn empty_live_query(q: &Value) -> bool {
    q["queryString"].as_str().unwrap_or("").is_empty()
        && q["deterministicIds"].as_array().is_none_or(|ids| ids.iter().all(|i| i.as_str().is_none_or(str::is_empty)))
        && q.as_object().is_none_or(|o| o.values().all(|v| v.get("queryString").and_then(Value::as_str).is_none_or(str::is_empty)))
}

/// Onshape's form library (a43c5db8…, V4) Part Studios by element id: our built-in forms (`sheetmetal::forms`).
const LIBRARY_FORMS: [(&str, &str); 9] = [
    ("41e13d2a99122294d2417048", "circle-knockout"),
    ("431e8a75d66b1b17edcf7666", "louver"),
    ("00925aea75b1496ed7a3d6b7", "circle-extrusion"),
    ("ea1d9c0a43f388e3e6e01371", "slot-extrusion"),
    ("7a308096d2a1b95ec14962e8", "countersink"),
    ("abe424640db861f548110425", "circle-emboss"),
    ("4ab7c4e8b67cc5660738f66b", "slot-emboss"),
    ("0b93a6689c5c22c2c828d8c1", "bridge-lance"),
    ("4f9c5f6132a87e55eb8c29bb", "lance"),
];

/// A Form's `formPartStudio` of the form library as ours: `library:<form>`, a tab, then its configuration
/// (`input=value;…`, live's list inputs by our names; std's Form sets the thickness from the sheet).
fn library_form(p: &Value) -> Result<String, String> {
    let ns = p["namespace"].as_str().unwrap_or("");
    let element = ns.split("::").find_map(|x| x.strip_prefix('e')).ok_or_else(|| format!("form Part Studio `{ns}`: no element"))?;
    let form = LIBRARY_FORMS.iter().find(|(e, _)| *e == element).map(|(_, f)| *f).ok_or_else(|| format!("form Part Studio {element} is not one of Onshape's form library"))?;
    let mut cfg = Vec::new();
    for c in p["configuration"].as_array().into_iter().flatten() {
        let Some(id) = c["parameterId"].as_str() else { continue };
        let input = match id {
            "List_WrgkY2rdTeUGo2" => "Radius control",
            "List_rZVuoqSoy79i0I" | "List_OrKvSo3y1S6Ua4" => "Length to",
            "List_g6XZAvs1qlzUG1" => "Profile",
            other => other,
        };
        let value = c["expression"].as_str().or(c["value"].as_str()).map(str::to_string).or_else(|| c["value"].as_bool().map(|b| b.to_string())).ok_or_else(|| format!("form configuration {id}: no value"))?;
        cfg.push(format!("{input}={value}"));
    }
    Ok(format!("{}{form}\t{}", noshape_model::sheetmetal::forms::PREFIX, cfg.join(";")))
}

/// Onshape's frame profile library documents (its help, "Onshape Frame Profiles Library"): the standard of our
/// built-in library each is and its one profile (AISC's document has a Part Studio per shape).
const FRAME_LIBRARY_DOCS: [(&str, &str, &str); 9] = [
    ("fb43e175708c35044f398086", "ISO", "Rectangular bar"),
    ("314151a71d716828eb4c8fee", "ISO", "Rectangular tube"),
    ("9c903644ea11db6adcea465a", "ISO", "Round bar"),
    ("2b0ae53bcb8f9f64dbe0b46b", "ISO", "Round tube"),
    ("aa06d5468b3bc366947ba7f0", "ANSI", "Rectangular bar"),
    ("afd89bc349544bd249b47b01", "ANSI", "Rectangular tube"),
    ("c78d9408bd2a4f9a4d96ee47", "ANSI", "Round bar"),
    ("960efb7145a7c51864404e8c", "ANSI", "Round tube"),
    ("222d833563d2b359395e721d", "AISC", ""),
];

/// AISC's shapes by their sizes' prefix ("L8x4x0_75"); HSS names don't tell a round from a square one.
const AISC_PREFIXES: [(&str, &str); 12] = [("HP", "HP-shape"), ("MC", "MC-shape"), ("MT", "MT-shape"), ("ST", "ST-shape"), ("WT", "WT-shape"), ("Pipe", "Pipe"), ("C", "C-shape"), ("L", "L-angle"), ("M", "M-shape"), ("S", "S-shape"), ("W", "W-shape"), ("HSS", "")];

/// AISC's shapes by their Part Studio, for a size named "Default".
const AISC_ELEMENTS: [(&str, &str); 1] = [("71bc1272ef1cf54ba5407618", "L-angle")];

/// A Frame's `profileSketch` from Onshape's standard frame profiles (another document, configured): ours of the
/// built-in library at the same size (`frame-library:<standard>/<profile>`), the size its option's display name in
/// `names` when fetched. None for any other profile.
fn library_profile(p: &Value, names: Option<&Map<String, Value>>) -> Option<Result<String, String>> {
    use noshape_model::regen::features::frame_library as fl;
    let ns = p["namespace"].as_str().unwrap_or("");
    let doc = ns.split("::").find_map(|x| x.strip_prefix('d'))?;
    let element = ns.split("::").find_map(|x| x.strip_prefix('e')).unwrap_or("");
    let &(_, standard, profile) = FRAME_LIBRARY_DOCS.iter().find(|(d, ..)| *d == doc)?;
    let config = p["configuration"].as_array().map(Vec::as_slice).unwrap_or_default();
    let value = config.iter().find(|c| c["btType"].as_str().is_some_and(|t| t.starts_with("BTMParameterEnum"))).and_then(|c| c["value"].as_str()).unwrap_or("Default");
    let value = names.and_then(|n| n.get(value)).and_then(Value::as_str).unwrap_or(value);
    let rounded = config.iter().any(|c| c["parameterId"] == "Rounded" && c["value"] == true);
    let profile = match profile {
        "" => AISC_ELEMENTS.iter().find(|(e, _)| *e == element).map(|(_, p)| *p).or_else(|| AISC_PREFIXES.iter().find(|(x, _)| value.strip_prefix(x).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))).map(|(_, p)| *p)).filter(|p| !p.is_empty()),
        p => Some(p),
    };
    let Some(profile) = profile else { return Some(Err(format!("{standard} frame profile {element}: not one of ours"))) };
    Some(library_size(standard, profile, value).map(|size| fl::value(standard, profile, size, rounded)).ok_or_else(|| format!("{standard} {profile}: no size of ours for `{value}`")))
}

/// Our library size for an Onshape configuration value: its encoded name (non-alphanumerics `_`, a leading digit
/// behind one: `_2__x_0_1875_` for `2" x 0.1875"`), else the same numbers ("L8x4x0_75" for L8x4x0.75).
fn library_size(standard: &str, profile: &str, value: &str) -> Option<&'static str> {
    use noshape_model::regen::features::frame_library as fl;
    let (sizes, default) = fl::sizes(standard, profile);
    if let Some(s) = sizes.iter().find(|s| **s == value) {
        return Some(s);
    }
    if value == "Default" {
        return Some(default);
    }
    let encoded = |s: &str| {
        let e: String = s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        if e.starts_with(|c: char| c.is_ascii_digit()) { format!("_{e}") } else { e }
    };
    if let Some(s) = sizes.iter().find(|s| encoded(s) == value) {
        return Some(s);
    }
    let want = size_numbers(value);
    sizes.into_iter().find(|s| {
        let n = size_numbers(s);
        !want.is_empty() && n.len() == want.len() && n.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-9)
    })
}

/// The numbers of a size name or its configuration value: `3/4` a fraction, `0.75` or `0_75` a decimal.
fn size_numbers(s: &str) -> Vec<f64> {
    let b = s.as_bytes();
    let digits = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !digits(i) {
            i += 1;
            continue;
        }
        let start = i;
        while digits(i) {
            i += 1;
        }
        let mut text = s[start..i].to_string();
        if matches!(b.get(i), Some(b'.' | b'_')) && digits(i + 1) {
            let f = i + 1;
            i = f;
            while digits(i) {
                i += 1;
            }
            text = format!("{text}.{}", &s[f..i]);
        }
        let mut v: f64 = text.parse().unwrap_or(0.0);
        if b.get(i) == Some(&b'/') && digits(i + 1) {
            let f = i + 1;
            i = f;
            while digits(i) {
                i += 1;
            }
            v /= s[f..i].parse::<f64>().unwrap_or(1.0);
        }
        out.push(v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live's Width mate (asm-cov-width's Width 1) gives assembly_mate a tab, the two width connectors, the other tab;
    /// its Tangent (asm-cov-tangent's geometryMate) the two picked entities under the mate's id.
    #[test]
    fn width_and_tangent_mates_pick_as_assembly_mate() {
        let picks = |ids: &[&str]| serde_json::json!({ "queries": ids.iter().map(|id| serde_json::json!({ "featureId": id })).collect::<Vec<_>>() });
        let mut tab = picks(&["T1", "T2"]);
        tab["parameterId"] = json!("tabMateConnectorsQuery");
        let mut width = picks(&["W1", "W2"]);
        width["parameterId"] = json!("widthMateConnectorsQuery");
        let f = json!({ "featureType": "widthMate", "featureId": "Fw", "parameters": [tab, width] });
        let ids = |v: Vec<Value>| v.iter().map(|q| q["featureId"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>();
        assert_eq!(ids(mate_picks(&f, "width")), ["T1", "W1", "W2", "T2"]);
        let f = json!({ "featureType": "geometryMate", "featureId": "Fg", "parameters": [] });
        assert_eq!(ids(mate_picks(&f, "tangent")), ["Fg/first", "Fg/second"]);
    }

    /// A fillet saved before nonCircularRadius (c2-genesis-trunk-hanger's conic "3.7") takes its radius for the conic;
    /// one that has it keeps its own.
    #[test]
    fn an_older_fillets_conic_radius_is_its_radius() {
        let mut old = Map::new();
        old.insert("crossSection".into(), json!("CONIC"));
        old.insert("radius".into(), json!("3.5 mm"));
        upgrade("fillet", &mut old, &mut Vec::new());
        assert_eq!(old.get("nonCircularRadius"), Some(&json!("3.5 mm")));
        let mut new = old.clone();
        new.insert("nonCircularRadius".into(), json!("2 mm"));
        upgrade("fillet", &mut new, &mut Vec::new());
        assert_eq!(new.get("nonCircularRadius"), Some(&json!("2 mm")));
    }

    /// A Form's tool from Onshape's form library (c2-sheet-metal-forms' Form 1: the Louver at V4) is our built-in form,
    /// its configuration by our input ids; another document's Part Studio isn't one.
    #[test]
    fn a_form_library_part_studio_is_our_built_in_form() {
        let p = serde_json::json!({ "parameterId": "formPartStudio", "namespace": "da43c5db857134eb8f4474bd7::vfb920c2aa30f9e85a9bb8de5::e431e8a75d66b1b17edcf7666::mdb29c4586fd049dca95be4f6",
            "configuration": [{ "parameterId": "height", "expression": "8 mm" }, { "parameterId": "List_WrgkY2rdTeUGo2", "value": "Thickness" }] });
        assert_eq!(super::library_form(&p).unwrap(), "library:louver\theight=8 mm;Radius control=Thickness");
        let other = serde_json::json!({ "parameterId": "formPartStudio", "namespace": "d0::v0::e0123456789abcdef01234567::m0" });
        assert!(super::library_form(&other).is_err());
    }

    /// A studio configured only by suppressions (asm-bjr-config 5d8bc1: holes and Kerf Compensation by Manufacture) gets
    /// its checkbox from them.
    #[test]
    fn a_configured_suppression_makes_its_input() {
        let state = |on_false: bool| json!({ "btType": "BTMSuppressionStateConfigured-2598", "configurationParameterId": "Manufacture", "values": [
            { "btType": "BTMConfiguredValueByBoolean-1501", "booleanValue": false, "value": { "btType": "BTMParameterBoolean-144", "value": on_false } },
            { "btType": "BTMConfiguredValueByBoolean-1501", "booleanValue": true, "value": { "btType": "BTMParameterBoolean-144", "value": !on_false } } ] });
        let features = json!({ "features": [{ "name": "Kerf Compensation 1", "suppressed": false, "suppressionState": state(true) }] });
        let instances = [json!({ "elementId": "e", "configuration": "Manufacture=false" })];
        let inputs = choice_inputs(&features, instances.iter());
        assert_eq!(inputs.len(), 1);
        assert_eq!((&inputs[0]["parameterId"], &inputs[0]["defaultValue"]), (&json!("Manufacture"), &json!(false)));
    }

    /// A Derived's source fetched as another instance's studio is its source, and so are that source's own Derived
    /// sources the assembly fetched (asm-scissor-lift 4ce5c7 → fed22d → b7e381, 37a1a7 → 8f7baa); one not fetched stays
    /// missing.
    #[test]
    fn a_derived_sources_own_sources_come_from_the_fetched_studios() {
        let derives = |sources: &[&str]| json!({ "features": sources.iter().map(|s| json!({ "featureType": "importDerived", "parameters": [
            { "parameterId": "partStudio", "namespace": format!("d1::v2::e{s}::m3") }] })).collect::<Vec<_>>() });
        let studio = |e: &str, sources: &[&str]| (e.to_string(), derives(sources), json!([]));
        let studios = [studio("fed22d", &["b7e381", "37a1a7"]), studio("37a1a7", &["8f7baa", "b7e381"]), studio("b7e381", &[]), studio("8f7baa", &["0da59a"])];
        let top = derives(&["fed22d"]);
        let mut shared = HashMap::new();
        let mut got: Vec<String> = fetched_derived_sources(&top, "4ce5c7", &studios, &mut shared).into_iter().map(|(e, _)| e).collect();
        got.sort();
        assert_eq!(got, ["37a1a7", "8f7baa", "b7e381", "fed22d"]);
    }

    /// Prize-wheel-tim's Sketch 3 (refs 11-26 16:01): its plane, a mate connector at Hole 1's tip, comes in live's refs as
    /// a BODY with a point only; that query stays by its text (a face's ref, or another query, still goes by id).
    #[test]
    fn a_connector_query_live_gives_as_a_body_stays_by_its_text() {
        let refs = parse_refs(concat!(
            r#"{"index":6,"feature":"Sketch 3","parameter":"sketchPlane","id":"JND","body":"JND","box":[[0,0,0],[0,0,0]],"kind":"BODY","point":[0,0,0],"query":0}"#, "\n",
            r#"{"index":3,"feature":"Sketch 2","parameter":"sketchPlane","id":"JIC","kind":"FACE","normal":[0,0,1],"point":[0,0,0.0245],"surfaceType":"PLANE","query":0}"#
        ));
        let (body, face) = (&refs[&(6, "JND".to_string())], &refs[&(3, "JIC".to_string())]);
        let text = r#"query=qCompressed(1.0,"%B5$QueryM5Sb$derivedFromC0…Sf.f$F8zwFjBSnNKkwOImateConnectorOpS9$queryTypeS5$DUMMY",id);"#;
        assert!(super::connector_known_only_as_a_body(text, &[body]));
        assert!(!super::connector_known_only_as_a_body(text, &[face]), "a face's ref still wins");
        assert!(!super::connector_known_only_as_a_body(text, &[]));
        assert!(!super::connector_known_only_as_a_body("query=qCreatedBy(makeId(\"Fx\"), EntityType.BODY);", &[body]));
    }

    /// A composite part is live's "composite" with no topology of its own (asm-infento-subs 1dc32b's Large wheel asm:
    /// live 0/0/0), its volume kept.
    #[test]
    fn a_composite_part_reads_as_lives() {
        let r = json!({ "units": { "length": "m" }, "parts": [
            { "name": "Large wheel asm", "kind": "Composite", "faces": 436, "edges": 1264, "vertices": 820, "volume": 0.0034 },
            { "name": "Tyre", "kind": "Solid", "faces": 6, "edges": 12, "vertices": 8, "volume": 0.001 } ] });
        let parts = parts_from_query(&r);
        assert_eq!((parts[0].body_type.as_str(), parts[0].faces, parts[0].edges, parts[0].vertices), ("composite", 0, 0, 0));
        assert_eq!(parts[0].volume, Some(0.0034));
        assert_eq!((parts[1].body_type.as_str(), parts[1].faces), ("solid", 6));
    }

    /// A curved face's normal in live's refs (its tangent plane's) is no filter for planar faces of ours; a plane's is.
    #[test]
    fn only_a_planar_faces_live_normal_is_kept() {
        let refs = parse_refs(concat!(
            r#"{"index": 3, "id": "A", "kind": "FACE", "surfaceType": "SPLINE", "point": [0, 0, 0], "normal": [0, 0, 1], "area": 1}"#,
            "\n",
            r#"{"index": 3, "id": "B", "kind": "FACE", "surfaceType": "PLANE", "point": [0, 0, 0], "normal": [0, 0, 1], "area": 1}"#,
        ));
        assert_eq!((refs[&(3, "A".to_string())].normal, refs[&(3, "B".to_string())].normal), (None, Some([0.0, 0.0, 1.0])));
    }

    /// An in-feature mate connector on live's frame (live 2632, asm-corexy's Transforms): on the Origin, moved to the
    /// frame's origin, turned to its axes (a flip for −Z, a quarter turn about X for −Y, the secondary axis for an X
    /// turned about Z: c2-hgr-riser-weldment's Side, X +Y and Z −X). A flip comes before the move, so a flipped frame's
    /// move runs along −Y and −Z; a secondary axis's too (its X and Y).
    #[test]
    fn an_in_feature_connector_takes_lives_frame() {
        let at = |o: [f64; 3], x: [f64; 3], z: [f64; 3]| connector_at_frame(&json!({ "origin_mm": o, "x": x, "z": z }));
        let down = at([1.0, 2.0, 4.6], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]).unwrap();
        assert_eq!((&down["originQuery"], &down["translationX"], &down["translationY"], &down["translationZ"], &down["flipPrimary"]), (&json!(["origin"]), &json!("1 mm"), &json!("-2 mm"), &json!("-4.6 mm"), &json!(true)));
        let side = at([0.0, -4.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]).unwrap();
        assert_eq!((&side["translationY"], &side["rotationType"], &side["rotation"]), (&json!("-4 mm"), &json!("ABOUT_X"), &json!("90 deg")));
        assert!(at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]).unwrap().get("flipPrimary").is_none());
        let turned = at([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        assert_eq!((&turned["secondaryAxisType"], &turned["translationX"], &turned["translationY"]), (&json!("MINUS_Y"), &json!("2 mm"), &json!("-1 mm")));
        assert!(turned.get("rotationType").is_none() && turned.get("flipPrimary").is_none());
        let hgr_side = at([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]).unwrap();
        assert_eq!(
            (&hgr_side["secondaryAxisType"], &hgr_side["rotationType"], &hgr_side["rotation"], &hgr_side["translationX"], &hgr_side["translationY"], &hgr_side["translationZ"]),
            (&json!("MINUS_Y"), &json!("ABOUT_X"), &json!("-90 deg"), &json!("2 mm"), &json!("-1 mm"), &json!("3 mm"))
        );
        assert!(at([0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]).is_none(), "not a frame");
    }

    /// A mate connector's own flip, secondary axis and Move go on its mate end (asm-infento-subs' Fastened 18: Mate
    /// connector 1, 20 mm along X); one with none has nothing to add.
    #[test]
    fn a_connectors_own_flip_and_move_go_on_its_mate_end() {
        let mc = |params: Value| json!({ "btType": "BTMMateConnector-66", "parameters": params });
        let p = |id: &str, v: Value| json!({ "parameterId": id, "value": v });
        let e = |id: &str, x: &str| json!({ "parameterId": id, "value": 0, "expression": x });
        let (own, t) = connector_params(&mc(json!([p("transform", json!(true)), e("translationX", "20 mm"), e("translationY", "0.0*mm"), e("translationZ", "0 mm"), p("rotationType", json!("ABOUT_Z")), e("rotation", "0 deg"), p("flipPrimary", json!(true)), p("secondaryAxisType", json!("MINUS_Y"))]))).unwrap();
        assert_eq!(own, json!({ "flip": true, "reorient": 3, "move": { "x": "20 mm" } }));
        assert!((t - glam::DVec3::new(0.02, 0.0, 0.0)).length() < 1e-12);
        let (turned, _) = connector_params(&mc(json!([p("transform", json!(true)), p("rotationType", json!("ABOUT_X")), e("rotation", "90 deg")]))).unwrap();
        assert_eq!(turned, json!({ "move": { "rotation_axis": "x", "rotation": "90 deg" } }));
        assert!(connector_params(&mc(json!([p("transform", json!(false)), e("translationX", "20 mm"), p("flipPrimary", json!(false)), p("secondaryAxisType", json!("PLUS_X"))]))).is_none());
        let axis = json!({ "parameterId": "primaryAxisQuery", "queries": [{ "deterministicIds": ["LFRfa"] }] });
        assert!(connector_params(&mc(json!([p("realign", json!(true)), axis, p("flipPrimary", json!(true))]))).is_none(), "realigned");
    }

    /// A configured studio's refs lines (live evaluated each id once per configuration its instances use): those of the
    /// configuration it is built in, and those for any.
    #[test]
    fn a_studios_refs_are_those_of_its_configuration() {
        let text = [json!({ "index": 2, "id": "JHs", "point": [0.0, 0.0, 0.002], "configuration": "A" }), json!({ "index": 2, "id": "JHs", "point": [0.0, 0.0, 0.0024], "configuration": "B" }), json!({ "index": 0, "id": "IB", "point": [0.0, 0.0, 0.0] })]
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let refs = parse_refs(&refs_in_configuration(&text, Some("B")));
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[&(2, "JHs".to_string())].point, Some([0.0, 0.0, 0.0024]));
        assert_eq!(parse_refs(&refs_in_configuration(&text, None)).len(), 1, "no configuration: only the lines for any");
    }

    /// An ELLIPSE edge's 10 points (an arc of a tilted 3 × 1.2 mm ellipse, run clockwise; a whole one): many points
    /// on that ellipse, the arc from the first point to the last the same way round.
    #[test]
    fn a_live_ellipse_edge_is_rebuilt_on_its_ellipse() {
        use glam::DVec2;
        let (c, r, (ra, rb)) = (DVec2::new(0.41, -0.05), 0.7f64, (0.003, 0.0012));
        let (u, v) = (DVec2::new(r.cos(), r.sin()), DVec2::new(-r.sin(), r.cos()));
        let at = |t: f64| c + u * (ra * t.cos()) + v * (rb * t.sin());
        let on = |p: DVec2| {
            let q = p - c;
            ((q.dot(u) / ra).powi(2) + (q.dot(v) / rb).powi(2) - 1.0).abs() < 1e-9
        };
        let arc: Vec<DVec2> = (0..10).map(|i| at(2.0 - 0.3 * i as f64)).collect();
        let got = super::on_fitted_ellipse(arc.clone(), false);
        assert!(got.len() > 100 && got.iter().all(|p| on(*p)));
        assert_eq!((got[0], got[got.len() - 1]), (arc[0], arc[9]));
        assert!((got[1] - at(2.0 - 2.7 / 160.0)).length() < 1e-12, "clockwise, as the points run");
        let whole: Vec<DVec2> = (0..10).map(|i| at(0.628 * i as f64)).collect();
        let got = super::on_fitted_ellipse(whole, true);
        assert!(got.len() > 100 && got.iter().all(|p| on(*p)));
        // The same arc on a tilted plane in space (a sketch wire body's edge).
        let (o, x, y) = (glam::DVec3::new(-0.42, 0.01, -0.06), glam::DVec3::new(0.6, 0.8, 0.0), glam::DVec3::new(0.0, 0.0, 1.0));
        let lift = |p: DVec2| o + x * p.x + y * p.y;
        let got = super::on_fitted_ellipse_3d(arc.iter().map(|p| lift(*p)).collect(), false);
        assert!(got.len() > 100 && got.iter().all(|p| (*p - o).dot(x.cross(y)).abs() < 1e-12 && on(DVec2::new((*p - o).dot(x), (*p - o).dot(y)))));
        assert!((got[0] - lift(arc[0])).length() < 1e-12 && (got[got.len() - 1] - lift(arc[9])).length() < 1e-12);
    }

    /// Live's in-context face from its context.jsonl lines, its edges in any order and sense: a line, a half circle by
    /// its midpoint, a spline by its points, and a circle inside: the hole. Its edges alone are five 3D edges.
    #[test]
    fn an_in_context_face_is_rebuilt_from_lives_edges() {
        let edge = |kind: &str, a: [f64; 2], b: [f64; 2], more: Value| {
            let mut e = json!({ "kind": "EDGE", "curveType": kind, "start": [a[0], a[1], 0.01], "end": [b[0], b[1], 0.01] });
            e.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
            e
        };
        let spline: Vec<[f64; 3]> = (0..=4).map(|i| [0.0, 0.005 * i as f64, 0.01]).collect();
        let edges = [
            edge("LINE", [0.02, 0.02], [0.0, 0.02], json!({})),
            edge("LINE", [0.0, 0.0], [0.02, 0.0], json!({})),
            edge("SPLINE", [0.0, 0.0], [0.0, 0.02], json!({ "points": spline })),
            edge("CIRCLE", [0.014, 0.01], [0.014, 0.01], json!({ "center": [0.01, 0.01, 0.01], "axis": [0.0, 0.0, 1.0], "radius": 0.004 })),
            edge("CIRCLE", [0.02, 0.0], [0.02, 0.02], json!({ "mid": [0.03, 0.01, 0.01] })),
        ];
        let face = json!({ "kind": "FACE", "surfaceType": "PLANE", "origin": [0.0, 0.0, 0.01], "normal": [0.0, 0.0, 1.0], "xAxis": [1.0, 0.0, 0.0] });
        let refs: Vec<&Value> = edges.iter().collect();
        let pi = std::f64::consts::PI;
        let area = context_face(&face, &refs).unwrap().area().unwrap();
        assert!((area - (0.02 * 0.02 + pi * 0.01 * 0.01 / 2.0 - pi * 0.004 * 0.004)).abs() < 1e-9, "{area}");
        assert_eq!(context_wire(&refs).unwrap().count(noshape_kernel::ShapeType::Edge), 5);
    }

    /// c2-sm-rocker-enclosure-sm's Sketch 4: an in-context hole live's refs.jsonl gives as an edge the sketch made itself
    /// (r 2.35 mm, axis along the slanted face's normal) is rebuilt as that circle, in place; a line too; a model edge
    /// isn't.
    #[test]
    fn a_sketchs_own_in_context_edges_come_from_refs() {
        let text = [
            r#"{"index":7,"id":"RXBB","kind":"EDGE","curveType":"CIRCLE","center":[0.04577,0.07868,-0.09076],"point":[0.04577,0.07633,-0.09076],"direction":[-0.17365,0.0,-0.98481],"start":[0.04577,0.08103,-0.09076],"end":[0.04577,0.08103,-0.09076],"length":0.014765485471872059,"method":"POST /featurescript?rollbackBarIndex=8 (not present at 7: the sketch creates it itself)"}"#,
            r#"{"index":7,"id":"RXBC","kind":"EDGE","curveType":"LINE","start":[0.0,0.0,0.0],"end":[0.01,0.0,0.0],"method":"(not present at 7: the sketch creates it itself)"}"#,
            r#"{"index":7,"id":"JHB","kind":"EDGE","curveType":"LINE","start":[0.0,0.0,0.0],"end":[0.02,0.0,0.0],"method":"POST /featurescript?rollbackBarIndex=7"}"#,
        ]
        .join("\n");
        let refs = parse_refs(&text);
        let mut ids: Vec<&(usize, String)> = refs.keys().collect();
        ids.sort();
        let edges = self_made_edges(ids.into_iter().map(|k| &refs[k])).unwrap();
        assert_eq!(edges.len(), 2, "the circle and the sketch's own line, not the model edge");
        let circle = edges.iter().find(|e| (e.length().unwrap() - 0.014765485471872059).abs() < 1e-12).expect("the circle");
        let b = circle.bounding_box(false).unwrap();
        assert!((b.center() - glam::DVec3::new(0.04577, 0.07868, -0.09076)).length() < 1e-6, "{:?}", b.center());
    }

    /// An in-context sketch's frame (live's fetch has none) from its curves' ends in live's sketch bodies: an L-shaped
    /// profile and a construction line (not in the bodies) on a plane through (100, -50, 200) mm whose x is world z and
    /// y world x, its region face's normal +y: the frame comes back exactly.
    #[test]
    fn an_in_context_sketchs_frame_is_fitted_from_live_sketch_bodies() {
        use glam::{DVec2, DVec3};
        use serde_json::json;
        let corners = [[0.0, 0.0], [0.04, 0.0], [0.04, 0.01], [0.01, 0.01], [0.01, 0.03], [0.0, 0.03]];
        let line = |a: [f64; 2], b: [f64; 2], construction: bool| {
            let d = DVec2::from(b) - DVec2::from(a);
            json!({ "btType": "BTMSketchCurveSegment-155", "isConstruction": construction, "startParam": 0.0, "endParam": d.length(), "geometry": { "btType": "BTCurveGeometryLine-117", "pntX": a[0], "pntY": a[1], "dirX": d.x / d.length(), "dirY": d.y / d.length() } })
        };
        let mut entities: Vec<serde_json::Value> = (0..6).map(|i| line(corners[i], corners[(i + 1) % 6], false)).collect();
        entities.push(line([0.0, 0.0], [0.1, 0.1], true));
        let (o, x, y) = (DVec3::new(0.1, -0.05, 0.2), DVec3::Z, DVec3::X);
        let world: Vec<serde_json::Value> = corners.iter().map(|c| json!({ "point": (o + c[0] * x + c[1] * y).to_array() })).collect();
        let bodies = json!({ "bodies": [{ "vertices": world }, { "vertices": [], "faces": [{ "surface": { "type": "PLANE", "normal": [0.0, 1.0, 0.0] } }] }] });
        let frame = super::frame_from_bodies(&json!({ "entities": entities }), &bodies).expect("a frame");
        for (got, want) in frame.iter().zip([o, x, y]) {
            assert!(DVec3::from(*got).distance(want) < 1e-9, "{frame:?}");
        }
        // With the region's normal the other way nothing fits: an L has no mirror symmetry.
        let flipped = json!({ "bodies": [bodies["bodies"][0].clone(), { "vertices": [], "faces": [{ "surface": { "normal": [0.0, -1.0, 0.0] } }] }] });
        assert_eq!(super::frame_from_bodies(&json!({ "entities": entities }), &flipped), None);
        // A rectangle fits turned half a turn too: which frame is live's can't be told, so none.
        let rect = [[0.0, 0.0], [0.04, 0.0], [0.04, 0.02], [0.0, 0.02]];
        let sides: Vec<serde_json::Value> = (0..4).map(|i| line(rect[i], rect[(i + 1) % 4], false)).collect();
        let at: Vec<serde_json::Value> = rect.iter().map(|c| json!({ "point": (o + c[0] * x + c[1] * y).to_array() })).collect();
        let square = json!({ "bodies": [{ "vertices": at }, { "vertices": [], "faces": [{ "surface": { "normal": [0.0, 1.0, 0.0] } }] }] });
        assert_eq!(super::frame_from_bodies(&json!({ "entities": sides }), &square), None);
    }

    /// Near sides of concentric rings are their gap; of circles apart, the gap between them; of a point inside a
    /// circle, its distance to the rim.
    #[test]
    fn a_distance_to_circles_near_sides_is_the_gap_between_them() {
        let near = |d: f64, r: f64, t: f64| super::circle_distances(d, r, t)[1].1;
        assert!((near(0.0, 0.025, 0.1) - 0.075).abs() < 1e-12);
        assert!((near(0.05, 0.01, 0.02) - 0.02).abs() < 1e-12);
        assert!((near(0.003, 0.0, 0.01) - 0.007).abs() < 1e-12);
        assert!((super::circle_distances(0.0, 0.025, 0.1)[2].1 - 0.125).abs() < 1e-12);
    }

    /// A flipped distance's minus sign is its side, not its size (asm-infento-subs 1dc32b's Sketch 4: -5 mm between two
    /// arcs round one centre is their gap), and arcs one inside the other, not quite round one centre, are measured
    /// across their centres (its Pin bearing: 0.5 mm between R22.746 and R23.2246, 0.02138 mm apart).
    #[test]
    fn a_distance_between_nested_arcs_is_measured_as_live_solved_it() {
        let mode = |d: f64, r: f64, t: f64, want: f64| super::circle_distance_mode(d * 1e-3, r * 1e-3, t * 1e-3, want * 1e-3);
        assert_eq!(mode(0.0, 85.8766, 80.8766, -5.0), Some("minimum"));
        assert_eq!(mode(0.0, 80.8766, 85.8766, 5.0), Some("minimum"));
        assert_eq!(mode(0.02138, 22.746, 23.2246, 0.49998), Some("near_far"));
        assert_eq!(mode(0.02138, 23.2246, 22.746, 0.49998), Some("far_near"));
        assert_eq!(mode(50.0, 10.0, 20.0, 50.0), Some("center"));
        assert_eq!(mode(50.0, 10.0, 0.0, -40.0), Some("minimum"));
        assert_eq!(mode(50.0, 10.0, 20.0, 80.0), Some("maximum"));
    }

    /// A mirror's plane filter (live's: a plane or a mate connector) takes planes only; a Plane feature's entities
    /// (planes, points, lines…) and a face filter don't.
    #[test]
    fn a_mirror_planes_filter_takes_only_planes() {
        let mirror = json!({ "btType": "BTOrFilter-167", "operand1": { "btType": "BTGeometryFilter-130", "geometryType": "PLANE" }, "operand2": { "btType": "BTMateConnectorFilter-163", "requiresOccurrence": false } });
        assert!(super::only_planes(&mirror));
        let cplane = json!({ "btType": "BTOrFilter-167", "operand1": { "btType": "BTGeometryFilter-130", "geometryType": "PLANE" }, "operand2": { "btType": "BTOrFilter-167", "operand1": { "btType": "BTEntityTypeFilter-124", "entityType": "VERTEX" }, "operand2": { "btType": "BTGeometryFilter-130", "geometryType": "LINE" } } });
        assert!(!super::only_planes(&cplane));
        let faces = json!({ "btType": "BTAndFilter-110", "operand1": { "btType": "BTEntityTypeFilter-124", "entityType": "FACE" }, "operand2": { "btType": "BTGeometryFilter-130", "geometryType": "PLANE" } });
        assert!(!super::only_planes(&faces));
        assert!(!super::only_planes(&Value::Null));
    }

    /// A written query's `var subQk=…;` definitions put in where they're used (subQ10 not read as subQ1 + "0"), and
    /// a written list split at its own commas only.
    #[test]
    fn a_written_querys_vars_are_inlined_and_its_lists_split_at_their_own_commas() {
        let q = super::inline_query_vars("{var subQ1=a(\"x\",1);var subQ10=b(2,3);query=f(subQ10,subQ1);}").unwrap();
        assert_eq!(q, "f(b(2,3),a(\"x\",1))");
        let items = super::top_level_items("g(1,[2,3]),\"p,q\", h({\"k\":4}) ],rest").unwrap();
        assert_eq!(items, ["g(1,[2,3])", "\"p,q\"", "h({\"k\":4})"]);
    }

    /// A packed face query's own edges, not the curves its vertices meet (named one level down): live's query for one
    /// of c2-sm-exhaust-clamp's small disks, a circle touching a line and a ring, names all three, its own edges only
    /// the circle (split in two at the tangent points).
    #[test]
    fn a_packed_faces_own_edges_are_its_topology_not_its_neighbours() {
        let tree = noshape_model::custom::host::packed::unpack("&242$eJyNUUtTwjAQ/jPxCNOUPuBY2hQy2hY3EemJCU2EKM8+dPDXmxbGUbx42s3u99hvcjd20WOjynPiMmwjqSuxW+l1I2p92EeiFgFO7L8bfj4qNkQ8m2UP2SQ3rdrXutaqCuzADq3EYyskVanflYzLw85MXCYuoHNLHgtEvh/MQSSaEEPZ6Ko+lOerfAgk4DRLzeJwVGXnTOXYRlQGmGHc91DMnreT02JgEyqnllhaH7pU2ZGN0KlN1QlJxO4JD6dLknLKc6ZQ9abqYnM5gEpWoLzxYjpP4sWiLsBqMwMGGwbXNC441+qCBz4MYQQrKECCMmTSnIo0dNV+LQRgC9zQZx6aE+BkcQGHhbm3J/s+0rtjqfc1FOZCmnICjIQ8wv9weeWZ0p9P2zyLqs4FsHMFYc+gsB/18A9mO2Q+oskMjBHg0eVfwGnJNxEBDwG/tFUZ4I0I2E43NKkcFAch+b37AjUdsPk=").unwrap();
        let own = super::packed_face_edges(&tree);
        assert_eq!(own, vec!["Yu6FIVMFXXtc".to_string(); 2]);
        let mut all = Vec::new();
        super::packed_strings(&tree, &mut all);
        for neighbour in ["EuqcNC5engaa", "jTOeizUlYODs"] {
            assert!(all.iter().any(|s| s == neighbour), "{all:?}");
        }
    }

    /// A region told apart by an edge another sketch imprints is that sketch's (c2-fan-blade-sweep's RoBG: Sketch 11's,
    /// though Sketch 10's curve is named first); an imprint deeper in an edge's history is not (asm-hand-drill-pinslot's
    /// spur gear Extrude 6: its Sketch 6 regions, Sketch 6's own imprint, not Sketch 1's beneath the gear blank's edges).
    #[test]
    fn a_regions_sketch_is_the_one_imprinting_an_edge_it_names() {
        let fan = noshape_model::custom::host::packed::unpack("%B5$QueryM5S12$disambiguationDataA1M2S12$disambiguationTypeS8$TOPOLOGYS8$entitiesA1A2C0M5Sb$derivedFromC0M6R0A1M2R1S13$ORIGINAL_DEPENDENCYS9$originalsA1C0M5Sa$entityTypeBa$EntityTypeS4$EDGESb$historyTypeS8$CREATIONSb$operationIdB2$IdA1S12.6$FBxLq6GKEAbr8qK_11wireOpS9$queryTypeSd$SKETCH_ENTITYSe$sketchEntityIdSc$vYQOYSg3tFhAR7R8R9RaS7$isStartFRbCeA1S12.9$FvlyBHEacHA2SWO_11opExtrudeReS8$CAP_EDGER7R8R9RaRbCeA1S12.7$F2lNAqUxFyXDiED_12imprintReS7$IMPRINTD1R7C9S4$FACER9RaRbR1cReR1d").unwrap();
        assert_eq!(super::packed_face_imprint(&fan).as_deref(), Some("F2lNAqUxFyXDiED_12"));
        let gear = noshape_model::custom::host::packed::unpack("&639$eJytVF1zojAU/TPZRx0SvvQRMbSsFmjA3bovTiCxplWggNv67zcBa7G6ndmZnXE03pt77j3nHvg2McH9nleHOzOGCDBR010qHve0EUU+pQ114B26zCSHkscjkIRROA9vlvLI80Y0gteO4SBXu7PiFDBeid+ceVWxkxEzpt2lgyqeUIBPf2ID4OkNliUbUTdFdTjCuwQ7iR8GMlGUvGo7+2yCgM8cGEM4tIA3/xUVYfi0DV6X491hhV5FxcMyHoMXxaoFYiCe4cS9XeEg8ZNlzEH9zJts0w3gszgDKJuni+z5+8OL+UY0xZlAgojuoJaNSY6sZA6pXAx1EBL/xg+c+WqKIxxMceAuZduiEo8ip9v6WGgSi9hkRMZu1s2cDgccePfLTMvziT56mNzOnJWWbmn+HLdjkYwwouhTxnjO9rsrOANodUBNUTSbszob1OVW5FxxMBzYTf+JQ8cPyg9y5JdFTNeWS/AcF6smEkPUcUOrxuv1M4dj0I5ZlPitqfaMk0wtyYlWqrCF7hpdNKByfKR9mt8cDpDWEZBAFMQ/cZS0UKfbcjMirxuaZzygOx5DgHoAthyopE3Dq7woo+4gkQzghtHyimCWvL8p0pSzopwUxZZTdX0M/CDBJMZucrksG3jrbL1Y4OzNeVoGVraCYldWIm9kpQ38u4jIaumHNUjIAvescMJCMPnAU4y9YLZGgbO3Zy+llqYreJJRPQQEau02LPADkwQ/9Dmw4UCHQO5Zt6YDeN2ZR9HlyTr3DYGjTw5B1xxCkPnFJo2st0mCqERE6UcIMYK4TOiaGhL2mutmO3Y/MlYRKsF1di4WMaQkxECtFMQwjwWG3THvw3YxaS/2rsYVLXTlcEj/JsdIvqi6B+1f9UDK2ZZ5zdzWcATWYrvlTVF67W/r8clc2uPc4/9btEtxjPG7OMTQvxSPmPRqfX/px+gfFB/Prg==").unwrap();
        // (Its face is Sketch 6's own imprint, Extrude 6's region: read so once a boolean took no value slot.)
        assert_eq!(super::packed_face_imprint(&gear).as_deref(), Some("FLZPoOOjlNwY9my_2"));
        // c2-hunting-knife's Extrude 8 booleanScope: Loft 1's body, told apart by Sketch 12's regions.
        let body = noshape_model::custom::host::packed::unpack("&56c$eJylVNuSojAQ/ZnsoxThpj5iiBovwCSsii8WStAoigLe5usHtGZG3anaXX2hQp8+p0/Snfxq6OBtz9NzX2dQAaHIgvVUzPdBLpKNFeSBCfvKn4h33nIGVeBQ0iK22ZtY2MW2hW3kszpIUjEXmyDOTA3JfZ3KpQiFrAY8x3V6TssvlnyTi1zwzDRMpcxiUxDyVBx42EyT9SUSXJPOZbVGAPDXD9MAtlq4oCxElifpNVgDiGLTI45dAMmWpxerJGwogIQmZBBKBmiudn2X5yv5tDz77+8T5ShS7mwL17vyGC5CIWBd7KH2BNse8XzGQbbi+WxxNUBCNpOgVIEG0Jaj36PTQTM80pNpldZonQZ0inhRrRJJVSDW21RscspZFZC+S4ntWfC6X2pcvl8kGlJOIwplVoF6qS5BAG9gqBU41Cms/jtfeZGvv8g3XuRXf+TTKqoXE9A0Eb7H7gUvXYBlo2TQHJNohdBgnuq78NyZKJ+1ZmBw9LtuO4qtAUYPjlT1Oy22o85+z8j6Dau3Q001qn+O8OOW7hzEqNaeoaFcPyanbH7roBXLMlfYqtlcth6HSAkKdg385ejU+rea5gk3X+ITG2Xz25TwPzQOo90xMczTkBbgcxqF7alUB+PETbYL0pGnXRSJOOa5mc6elzSkigrBiL6Nxj3bdTZr/JxWRVUvBku1HxWKoCo/RK9j13As/769xaNybBkrnunRQPi5kCdKsu0lUXntA8CG2PUmJesD5FWYjw==").unwrap();
        assert_eq!(super::packed_entity_type(&body).as_deref(), Some("BODY"));
        assert_eq!(super::packed_entity_type(&fan).as_deref(), Some("FACE"));
    }

    /// A vertex where two imprinted curves meet names the faces it is derived from, a sketch's imprint among them; it is
    /// a vertex, never a region (asm-infento-subs 74d3d6's Plane 1: its three points became one region, Sketch 15 on it
    /// had no plane).
    #[test]
    fn an_imprint_vertex_is_not_a_region() {
        let q = r#"query=qCompressed(1.0,"&424$eJxlU113ojAQ/TPZlz1HDuFTHvkIll0RG9JW94UDJGtjFWxErf++I/TDtg/hhGTm3pk7N78CG90ehDqnTl4hLpQ8Ch6rduuboZ7aVL98c2wgLvfltpKrQ9nJtonKrvRxavy8YeedyLGJMppMkpk/LSIyJ7OIzMJl7qFWyZVsys3exz1wiUTTye58yQpKRD5+cguRaEKgpke571o1HI5RSInPkmwGF+1OqJ4y4YGBEu7jHGPNQfHskFrcHzMzt9ZTq3BPUolsB+zPl0Z7II7yv4SFNwWZsYQtc4H2T6KrH4cCEp5zbYzW9d39Ur/h/olXeiqValWYUzt0objYDwl16Zh6YT0QeyhuTsHxdKRmuWKxGRduuyMvnTpwQWvoNH8gc1b0iTbF1lX2CLuaCwBV225E2bS7YNhAmoXCbL78HAXFvpEa1KAmtQYNAcwZsGhFa8qpyGuktqpaeX/s26fGg3C9D3WoTrEABHxBADFZNs+m2WQJ234MUsBcfGNg840+WO8bdtA9oYwsrovmmovkdqdk00GhHkpmjNCchCwa4auiDAduXZSkcwoRwPsfMXpHrnxxJQfFEE2x++WovBxVgxH1a48SvhJvTurVcd560z+UMayvQxoJFG82genFD+fFWj5580J/F00rNRula9ZMpjU7/IsfOPimvhgM77tSdVA6+JosoMuvvv5s9p2m1MCIPVn2supUGj039YKseeE+wmCDloPSvwfHvbFXqG6VKDayEYXxDXBk6trIhOJNA5apjQwTQZohfvjoKhDe2o6KY7s5ikHR97Hb8DQjGJQNjxG0jPB3mXoUXMGqexr3FWBYQac=",id);"#;
        let tree = noshape_model::custom::host::packed::unpack(q.split('"').nth(1).unwrap()).unwrap();
        assert_eq!(super::packed_entity_type(&tree).as_deref(), Some("VERTEX"));
        let mut ctx = Ctx::new();
        let mut t = Translator::new(&mut ctx, &json!({ "features": [] }), HashMap::new()).unwrap();
        assert_eq!(t.region_from_query(q), Ok(None));
    }

    /// A packed region query's piece of a curve: asm-hand-drill-pinslot's Triple Connector halves a circle by two lines
    /// and extrudes both halves; live names each half by the circle's piece from one crossing to the other (JcO starts
    /// where the circle meets Bk5r…, JcS ends there), so they are two regions, not one.
    #[test]
    fn a_packed_regions_piece_of_a_curve_tells_its_halves_apart() {
        let side = |q: &str| super::packed_edge_side(&noshape_model::custom::host::packed::unpack(q).unwrap()).unwrap();
        let (o, s) = (side("&244$eJyNj0tTwjAUhf9MXMqQPmHZR4oF2+JNBmXFlCZIhinFtKD115sWdERduLu55zs599z4Nno4CtUmNsUG4rLOy7V8PuaNrPZh3uQeTozfCmsPgo4Qy+bZfTZZ6lHsG9lIUXumZwTDxKFrxIWSJ8EjVZV6Y9P8DLWd2c8R+XpQC5FwQrRlK+umUu3l+wCIx+Is1UJ1EKpPjrlvoJh7mGI8cFBUv/uWDI8jqZJAnFb4VSqRHegYvXSt+o84ojPCgrsVSVnMllSgeieaYns+IOa0QNMFr0JpNilrTRh2nQGDAbpL38YGy9ObYT/a4IALIxjDGgrgILTf39lq/rhLZ/lUA4FLHbQgwMjTmQwKfe8tH7hIlgcl9w0U+sI4ZQQoCVh4i/8Xk9ROZOLyLTpuQg1g60JgRyPYDfE3V7ejLoqTOeggwJvPCMDGDwwM60ov/tLHfS8LRV5ArrUPCACx3A=="), side("&244$eJyNT8tSwjAU/Zm4lCF9wrKPFAu2xZsMyoopTZAMU4ppQevXmxZ8u3B373ncc8+Vb6O7o1BtYlNsIC7rvFzLx2PeyGof5k3u4cT4zbD2IOgIsWye3WaTpR7FvpGNFLVnekYwTBy6RlwoeRI8UlWpEZvmZ1Hbmf0ckY+FWoiEE6ItW1k3lWov5wMgHouzVBPVQag+Oea+gWLuYYrxwEFR/epbMjyOpEoCcVrhZ6lEdqBj9NS16g9xRGeEBTcrkrKYLalA9U40xfb8QMxpgaYLXoXSbFLWmjDsOgMGA3SXvo0NlqeRYT/a4IALIxjDGgrgILTf39lqfr9LZ/lUCwKXOmhBgJGHszIo9L/XfOAiWR6U3DdQ6A/jlBGgJGAh/l9KUjuRicuX6LgJtQBbFwV2tAS74TX+YutA6qI4mYMOAjx+zwBs/JCBocHNJ1/8xY/7XhaKvIB8594A/22xrw=="));
        assert_eq!(o.edge, "JVdoDi3tNTy3");
        assert_eq!(o.vertex, Some((["JVdoDi3tNTy3".to_string(), "Bk5rPWkNKaJ5".to_string()], -1.0)));
        assert_eq!(s.vertex, Some((["JVdoDi3tNTy3".to_string(), "Bk5rPWkNKaJ5".to_string()], 1.0)));
        assert_eq!((o.side, s.side), (1.0, 1.0));
    }

    /// stef-radijator's Fillet 1 names `TNHaprdwY81W.1.18.0` of an 18-instance circular pattern listing the seed
    /// `aszIiqlQyJeU` at 0 and `TNHaprdwY81W.0.1.0` … `.1.17.0`: the seed (live rounds the edge at its crossing).
    #[test]
    fn a_pattern_instance_past_the_last_is_the_seed() {
        let mut params = vec![serde_json::json!({ "parameterId": "localInstance1,0", "value": "aszIiqlQyJeU" }), serde_json::json!({ "parameterId": "localInstance0,0", "value": "aszIiqlQyJeU.center" })];
        for i in 1..18 {
            let g = if i < 10 { 0 } else { 1 };
            params.push(serde_json::json!({ "parameterId": format!("localInstance1,{i}"), "value": format!("TNHaprdwY81W.{g}.{i}.0") }));
        }
        let sketch = serde_json::json!({ "featureId": "FS", "constraints": [{ "constraintType": "CIRCULAR_PATTERN", "parameters": params }] });
        assert_eq!(super::pattern_alias(&sketch, "TNHaprdwY81W.1.18.0").as_deref(), Some("aszIiqlQyJeU"));
        assert_eq!(super::pattern_alias(&sketch, "TNHaprdwY81W.1.18.0.center").as_deref(), Some("aszIiqlQyJeU.center"));
        assert_eq!(super::pattern_alias(&sketch, "TNHaprdwY81W.1.20.0").as_deref(), Some("TNHaprdwY81W.0.2.0"));
        assert_eq!(super::pattern_alias(&sketch, "QFFmUTV2brKS"), None);
    }

    /// Two circles cross twice; the crossings come in order along the
    /// first (stef-radijator's SWEPT_EDGE ORDER 0 / 1 of a ring and a
    /// patterned hole on it).
    #[test]
    fn crossings_in_order_along_the_first_curve() {
        let circle = |c: [f64; 2], r: f64| (0..=64).map(|i| {
            let a = i as f64 / 64.0 * std::f64::consts::TAU;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        }).collect::<Vec<_>>();
        let ring = circle([0.0, 0.0], 0.0225);
        let hole = circle([0.0, -0.0225], 0.0025);
        let x = super::crossings(&ring, &hole);
        assert_eq!(x.len(), 2, "{x:?}");
        // Counter-clockwise from +X: the crossing at x < 0 comes first.
        assert!(x[0][0] < 0.0 && x[1][0] > 0.0 && x.iter().all(|p| (p[0].hypot(p[1]) - 0.0225).abs() < 1e-4), "{x:?}");
    }

    /// c2-hunting-knife's Sketch 9 (OK in live): an external point given by an edge's and a face's queries, its own
    /// query string empty, isn't a reference live lost.
    #[test]
    fn a_nested_edge_and_face_query_is_not_empty() {
        let lost = serde_json::json!({ "queryString": "", "deterministicIds": [] });
        let nested = serde_json::json!({ "queryString": "", "deterministicIds": [], "edgeQuery": { "queryString": "query=qCompressed(1.0,\"&23a$x\",id);" }, "faceQuery": { "queryString": "query=qCompressed(1.0,\"&23a$y\",id);" } });
        assert!(super::empty_live_query(&lost));
        assert!(!super::empty_live_query(&nested));
    }

    /// Onshape's standard frame profiles map to the built-in library at their option's display name (live's profile
    /// studios: c2-hgr-riser-weldment's ANSI Rectangular bar 2" x 0.1875" and AISC `L8x4x0_75` = L3x2x0.1875;
    /// c2-cov-frame-endcap's ANSI tube `_2__x_6__x_0_1875_` = 2" x 2" x 0.083"), else at the option id's numbers.
    #[test]
    fn standard_frame_profiles_are_the_built_in_library() {
        let pick = |doc: &str, element: &str, config: Value, names: Value| library_profile(&json!({ "namespace": format!("d{doc}::v0::e{element}::m0"), "configuration": config }), names.as_object());
        let size = |v: &str| json!([{ "btType": "BTMParameterEnum-145", "parameterId": "List_x", "value": v }]);
        let angles = json!({ "Default": "L2x2x0.125", "L8x4x0_75": "L3x2x0.1875" });
        assert_eq!(pick("aa06d5468b3bc366947ba7f0", "6b92c44fcf228039bd90042b", size("_2__x_0_1875_"), Value::Null), Some(Ok("frame-library:ANSI/Rectangular bar\tSize=2in x 0.1875in".into())));
        assert_eq!(pick("222d833563d2b359395e721d", "71bc1272ef1cf54ba5407618", size("L8x4x0_75"), angles.clone()), Some(Ok("frame-library:AISC/L-angle\tSize=L3x2x0.1875".into())));
        assert_eq!(pick("222d833563d2b359395e721d", "71bc1272ef1cf54ba5407618", size("Default"), angles), Some(Ok("frame-library:AISC/L-angle\tSize=L2x2x0.125".into())));
        let mut tube = size("_2__x_6__x_0_1875_");
        tube.as_array_mut().unwrap().push(json!({ "btType": "BTMParameterBoolean-144", "parameterId": "Rounded", "value": true }));
        let names = json!({ "_2__x_6__x_0_1875_": "2\" x 2\" x 0.083\"" });
        assert_eq!(pick("afd89bc349544bd249b47b01", "94de058aece357024ba47a5a", tube, names), Some(Ok("frame-library:ANSI/Rectangular tube\tSize=2\" x 2\" x 0.083\";Rounded=true".into())));
        assert!(pick("aa06d5468b3bc366947ba7f0", "e", size("_9__x_9_"), Value::Null).is_some_and(|v| v.is_err()));
        assert_eq!(pick("0123456789abcdef01234567", "e", size("_2__x_0_1875_"), Value::Null), None);
        assert_eq!(size_numbers("1/32in (0.03125)"), vec![0.03125, 0.03125]);
    }
}
