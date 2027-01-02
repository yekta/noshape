//! Stable string ids for [`Reference`]s, so agents can select geometry by id.
//!
//! Simple references read naturally (`plane:top`, `origin`, `sketch:F1a2b`,
//! `entity:F1a2b:7`, `region:F1a2b:0,15`, `body:F1a2b.0`, `feature:F1a2b`,
//! `mc:F1a2b.0`, `fplane:F1a2b`, `qvar:name`). Faces, edges and vertices are
//! named by their persistent topological name (see `noshape_model::reference`),
//! which is a tree; their ids are `face:`, `edge:` or `vertex:` followed by 12
//! hex digits of a stable hash of the name, which the ops resolve against the
//! names they have handed out or, in a fresh process, the document's Part
//! Studios (`learn_ids`). They stay valid across processes and regenerations
//! exactly as long as the UI's own selections do. The long form (the name's
//! JSON, deflated and base64url-encoded) is still accepted, and a reference may
//! also be given as its JSON form.

use crate::error::OpError;
use noshape_model::reference::{BodyId, DatumPlane, FeatureId, Inference, Reference, TopoName};
use serde_json::Value;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..=c.len() {
            out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for ch in s.bytes() {
        let v = B64.iter().position(|b| *b == ch)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits & 0xFF) as u8);
        }
    }
    Some(out)
}

/// The short ids handed out in this process, by id: the name, or None when two names share the id.
static SHORT_IDS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, Option<TopoName>>>> = std::sync::LazyLock::new(Default::default);

fn topo_id(prefix: &str, n: &TopoName) -> String {
    let json = serde_json::to_vec(n).expect("serialize name");
    // FNV-1a: the same in every process and build.
    let hash = json.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    let id = format!("{prefix}:{:012x}", hash >> 16);
    let mut ids = SHORT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    match ids.get_mut(&id) {
        None => {
            ids.insert(id.clone(), Some(n.clone()));
        }
        Some(known) => {
            if known.as_ref().is_some_and(|k| k != n) {
                *known = None;
            }
        }
    }
    id
}

/// Drops `ids` from this process's short ids, as a fresh process would start (tests).
pub fn forget_short_ids(ids: &[&str]) {
    let mut known = SHORT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    for id in ids {
        known.remove(*id);
    }
}

/// The long form of a face, edge or vertex id: self-contained, never shortened.
pub fn long_id(r: &Reference) -> Option<String> {
    let (prefix, n) = match r {
        Reference::Face(n) => ("face", n),
        Reference::Edge(n) => ("edge", n),
        Reference::Vertex(n) => ("vertex", n),
        _ => return None,
    };
    let json = serde_json::to_vec(n).expect("serialize name");
    Some(format!("{prefix}:{}", b64_encode(&miniz_oxide::deflate::compress_to_vec(&json, 9))))
}

fn is_short(rest: &str) -> bool {
    rest.len() == 12 && rest.bytes().all(|b| b.is_ascii_hexdigit())
}

fn topo_parse(kind: &str, s: &str) -> Option<TopoName> {
    if is_short(s) {
        return SHORT_IDS.lock().unwrap_or_else(|e| e.into_inner()).get(&format!("{kind}:{}", s.to_ascii_lowercase())).cloned().flatten();
    }
    let raw = miniz_oxide::inflate::decompress_to_vec(&b64_decode(s)?).ok()?;
    noshape_model::deep_names::read_json(&raw).ok()
}

/// The short face, edge and vertex ids in `v` (nested anywhere) this process doesn't know yet.
pub fn unknown_short_ids(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut walk = vec![v];
    while let Some(v) = walk.pop() {
        match v {
            Value::String(s) => {
                // `implicit:vertex:edge:…` holds one too.
                let tail = s.trim().rsplit(':').next().unwrap_or("");
                let Some(kind) = s.trim().strip_suffix(tail).and_then(|h| h.strip_suffix(':')).and_then(|h| h.rsplit(':').next()) else { continue };
                if matches!(kind, "face" | "edge" | "vertex") && is_short(tail) && !SHORT_IDS.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&format!("{kind}:{}", tail.to_ascii_lowercase())) {
                    out.push(format!("{kind}:{tail}"));
                }
            }
            Value::Array(a) => walk.extend(a),
            Value::Object(o) => walk.extend(o.values()),
            _ => {}
        }
    }
    out
}

/// Learns the ids of every face, edge and vertex name in `v` (a serialized Part Studio or feature: its references are
/// `{"Face": name}` objects).
pub fn learn_names_in(v: &Value) {
    let mut walk = vec![v];
    while let Some(v) = walk.pop() {
        match v {
            Value::Object(o) => {
                if o.len() == 1
                    && o.keys().all(|k| matches!(k.as_str(), "Face" | "Edge" | "Vertex"))
                    && let Ok(r) = serde_json::from_value::<Reference>(v.clone())
                {
                    to_id(&r);
                    continue;
                }
                walk.extend(o.values());
            }
            Value::Array(a) => walk.extend(a),
            _ => {}
        }
    }
}

/// Why a short id doesn't resolve: unknown (with the near ids of its kind) or shared by two names.
fn short_id_problem(s: &str) -> Option<String> {
    let (head, tail) = s.trim().rsplit_once(':')?;
    let kind = head.rsplit(':').next()?;
    if !matches!(kind, "face" | "edge" | "vertex") || !is_short(tail) {
        return None;
    }
    let id = format!("{kind}:{}", tail.to_ascii_lowercase());
    let kinds = if kind == "vertex" { "vertices".to_string() } else { format!("{kind}s") };
    let ids = SHORT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    if ids.get(&id).is_some_and(Option::is_none) {
        return Some(format!("`{id}` names two {kinds}; select it by a point on it instead: {{\"query\": {{\"kind\": \"{kinds}\", \"at\": [[x, y, z]]}}}}"));
    }
    let hint = crate::error::did_you_mean(&id, ids.keys().filter(|k| k.strip_prefix(kind).is_some_and(|r| r.starts_with(':'))).map(String::as_str));
    Some(format!(
        "no {kind} has the id `{id}` in this document now{hint} (ids come from query_entities; or select by a point on it: {{\"query\": {{\"kind\": \"{kinds}\", \"at\": [[x, y, z]]}}}})"
    ))
}

pub fn feature_id(f: FeatureId) -> String {
    f.to_string()
}

pub fn parse_feature_id(s: &str) -> Option<FeatureId> {
    let h = s.strip_prefix('F').or_else(|| s.strip_prefix("feature:F"))?;
    u64::from_str_radix(h, 16).ok().map(FeatureId)
}

pub fn body_id(b: &BodyId) -> String {
    format!("body:{}.{}", b.feature, b.index)
}

fn parse_dotted(s: &str) -> Option<(FeatureId, u32)> {
    let (f, i) = s.split_once('.')?;
    Some((parse_feature_id(f)?, i.parse().ok()?))
}

fn inference_name(i: Inference) -> &'static str {
    match i {
        Inference::Centroid => "centroid",
        Inference::Center => "center_axis",
        Inference::CenterOutward => "center_cone",
        Inference::CenterRim => "center",
        Inference::Midpoint => "midpoint",
        Inference::Vertex => "vertex",
        Inference::TopAxis => "top_axis",
        Inference::MidAxis => "mid_axis",
        Inference::BottomAxis => "bottom_axis",
        Inference::Origin => "origin",
        Inference::VertexEnd => "vertex_end",
    }
}

pub const INFERENCES: [Inference; 11] = [Inference::Centroid, Inference::CenterRim, Inference::CenterOutward, Inference::Center, Inference::Midpoint, Inference::Vertex, Inference::TopAxis, Inference::MidAxis, Inference::BottomAxis, Inference::Origin, Inference::VertexEnd];

/// The id of a reference.
pub fn to_id(r: &Reference) -> String {
    match r {
        Reference::Origin => "origin".into(),
        Reference::Plane(DatumPlane::Top) => "plane:top".into(),
        Reference::Plane(DatumPlane::Front) => "plane:front".into(),
        Reference::Plane(DatumPlane::Right) => "plane:right".into(),
        Reference::Face(n) => topo_id("face", n),
        Reference::Edge(n) => topo_id("edge", n),
        Reference::Vertex(n) => topo_id("vertex", n),
        Reference::Body(b) => body_id(b),
        Reference::SketchEntity { sketch, entity } => format!("entity:{sketch}:{entity}"),
        Reference::SketchRegion { sketch, key } => format!("region:{sketch}:{}", key.iter().map(u32::to_string).collect::<Vec<_>>().join(",")),
        Reference::SketchRegionEdge { sketch, region, edge, end } => {
            let key = region.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
            match end {
                Some(e) => format!("regionedge:{sketch}:{key}:{edge}:{e}"),
                None => format!("regionedge:{sketch}:{key}:{edge}"),
            }
        }
        Reference::SketchCurveEnd { sketch, entity, end } => format!("curveend:{sketch}:{entity}:{end}"),
        Reference::SketchBody { sketch, entity: Some(e) } => format!("sketchbody:{sketch}:{e}"),
        Reference::SketchBody { sketch, entity: None } => format!("sketchbody:{sketch}:sheet"),
        Reference::Sketch(f) => format!("sketch:{f}"),
        Reference::FeaturePlane(f) => format!("fplane:{f}"),
        Reference::MateConnector { feature, index } => format!("mc:{feature}.{index}"),
        Reference::ConstructionPlane { feature, index } => format!("cplane:{feature}.{index}"),
        Reference::Feature(f) => format!("feature:{f}"),
        Reference::Implicit { on, inference } => format!("implicit:{}:{}", inference_name(*inference), to_id(on)),
        Reference::QueryVariable(n) => format!("qvar:{n}"),
        Reference::MeshPoint { body, at } => format!("meshpoint:{}.{}:{},{},{}", body.feature, body.index, at[0], at[1], at[2]),
    }
}

thread_local! {
    /// The parts of the Part Studio the running op works in, by name (`registry::run` sets them).
    static PART_NAMES: std::cell::RefCell<Vec<(String, BodyId)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Its planes, sketches and mate connectors, by name.
    static OTHER_NAMES: std::cell::RefCell<Vec<(String, Reference)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Runs `f` with `parts` as the names [`parse`] takes for a part's `body:` id, and `others` for planes, sketches and
/// mate connectors.
pub fn with_part_names<R>(parts: Vec<(String, BodyId)>, others: Vec<(String, Reference)>, f: impl FnOnce() -> R) -> R {
    let outer = PART_NAMES.with(|p| p.replace(parts));
    let outer_others = OTHER_NAMES.with(|p| p.replace(others));
    let r = f();
    PART_NAMES.with(|p| *p.borrow_mut() = outer);
    OTHER_NAMES.with(|p| *p.borrow_mut() = outer_others);
    r
}

/// The reference ids and names a reference parameter takes, for its errors.
pub const REFERENCE_FORMS: &str = "an id from the query tools (`plane:top`, `face:…`, `sketch:…`, `region:…`), or a part, plane, sketch or mate connector by its name (`Part 1`, `Top`, `Plane 1`, `Sketch 1`)";

/// A plane, sketch or mate connector by its name, when one has it (exactly, else ignoring case; "Top plane" for Top).
fn by_other_name(s: &str) -> Option<Result<Reference, OpError>> {
    let key = s.trim();
    let key = key.strip_suffix(" plane").or_else(|| key.strip_suffix(" Plane")).filter(|k| ["top", "front", "right"].contains(&k.to_ascii_lowercase().as_str())).unwrap_or(key);
    OTHER_NAMES.with(|o| {
        let o = o.borrow();
        let mut found: Vec<&(String, Reference)> = o.iter().filter(|(n, _)| n == key).collect();
        if found.is_empty() {
            found = o.iter().filter(|(n, _)| n.eq_ignore_ascii_case(key)).collect();
        }
        match found[..] {
            [] => None,
            [(_, r)] => Some(Ok(r.clone())),
            _ => Some(Err(OpError::invalid(format!("{} are named `{key}`: {}; give its id", found.len(), found.iter().map(|(_, r)| to_id(r)).collect::<Vec<_>>().join(", "))))),
        }
    })
}

/// A part by its name, when one part has it (exactly, else ignoring case); two with it are refused, listing their ids.
fn by_part_name(s: &str) -> Option<Result<Reference, OpError>> {
    PART_NAMES.with(|p| part_named(&p.borrow(), s)).map(|r| r.map(Reference::Body))
}

fn part_named(parts: &[(String, BodyId)], key: &str) -> Option<Result<BodyId, OpError>> {
    let key = key.trim();
    let mut found: Vec<&BodyId> = parts.iter().filter(|(n, _)| n == key).map(|(_, b)| b).collect();
    if found.is_empty() {
        found = parts.iter().filter(|(n, _)| n.eq_ignore_ascii_case(key)).map(|(_, b)| b).collect();
    }
    match found[..] {
        [] => None,
        [b] => Some(Ok(b.clone())),
        _ => Some(Err(OpError::invalid(format!("{} parts are named `{key}`: {}; give its id", found.len(), found.iter().map(|b| body_id(b)).collect::<Vec<_>>().join(", "))))),
    }
}

/// A part among `parts` (name, id) by its `body:` id or its name, as [`parse`] takes one.
pub fn pick_part(parts: &[(String, BodyId)], key: &str) -> Result<BodyId, OpError> {
    if let Some(Reference::Body(id)) = parse_str(key)
        && parts.iter().any(|(_, b)| *b == id)
    {
        return Ok(id);
    }
    part_named(parts, key).unwrap_or_else(|| Err(OpError::not_found(format!("no part `{key}`; parts: {}", parts.iter().map(|(n, b)| format!("{n} ({})", body_id(b))).collect::<Vec<_>>().join(", ")))))
}

/// Parse a reference id (or its JSON form).
pub fn parse(v: &Value) -> Result<Reference, OpError> {
    match v {
        Value::String(s) if parse_str(s).is_none() && let Some(problem) = short_id_problem(s) => Err(OpError::invalid(problem)),
        Value::String(s) if parse_str(s).is_none() && let Some(part) = by_part_name(s) => part,
        Value::String(s) if parse_str(s).is_none() && let Some(other) = by_other_name(s) => other,
        Value::String(s) => parse_str(s).or_else(|| serde_json::from_value(v.clone()).ok()).ok_or_else(|| OpError::invalid(format!("not a valid reference: `{s}`; give {REFERENCE_FORMS}; in a feature's selections also a query variable (`qvar:<name>`)"))),
        Value::Object(_) => serde_json::from_value(v.clone()).map_err(|e| OpError::invalid(format!("not a valid reference object: {e}"))),
        _ => Err(OpError::invalid("a reference is an id string")),
    }
}

pub fn parse_str(s: &str) -> Option<Reference> {
    let s = s.trim();
    let (kind, rest) = s.split_once(':').unwrap_or((s, ""));
    Some(match kind {
        "origin" => Reference::Origin,
        "plane" => Reference::Plane(match rest.to_ascii_lowercase().as_str() {
            "top" => DatumPlane::Top,
            "front" => DatumPlane::Front,
            "right" => DatumPlane::Right,
            _ => return None,
        }),
        "face" => Reference::Face(topo_parse(kind, rest)?),
        "edge" => Reference::Edge(topo_parse(kind, rest)?),
        "vertex" => Reference::Vertex(topo_parse(kind, rest)?),
        "body" => {
            let (feature, index) = parse_dotted(rest)?;
            Reference::Body(BodyId { feature, index })
        }
        "meshpoint" => {
            let (b, at) = rest.split_once(':')?;
            let (feature, index) = parse_dotted(b)?;
            let at: Vec<i64> = at.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
            Reference::MeshPoint { body: BodyId { feature, index }, at: at.try_into().ok()? }
        }
        "entity" => {
            let (f, e) = rest.split_once(':')?;
            Reference::SketchEntity { sketch: parse_feature_id(f)?, entity: e.parse().ok()? }
        }
        "region" => {
            let (f, k) = rest.split_once(':')?;
            let key = k.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<u32>>>()?;
            Reference::SketchRegion { sketch: parse_feature_id(f)?, key }
        }
        "regionedge" => {
            let mut parts = rest.split(':');
            let sketch = parse_feature_id(parts.next()?)?;
            let region = parts.next()?.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<u32>>>()?;
            let edge = parts.next()?.parse().ok()?;
            let end = match parts.next() {
                Some(e) => Some(e.parse().ok()?),
                None => None,
            };
            Reference::SketchRegionEdge { sketch, region, edge, end }
        }
        "curveend" => {
            let mut parts = rest.split(':');
            let sketch = parse_feature_id(parts.next()?)?;
            Reference::SketchCurveEnd { sketch, entity: parts.next()?.parse().ok()?, end: parts.next()?.parse().ok()? }
        }
        "sketchbody" => {
            let (sketch, entity) = rest.split_once(':')?;
            let entity = if entity == "sheet" { None } else { Some(entity.parse().ok()?) };
            Reference::SketchBody { sketch: parse_feature_id(sketch)?, entity }
        }
        "sketch" => Reference::Sketch(parse_feature_id(rest)?),
        "fplane" => Reference::FeaturePlane(parse_feature_id(rest)?),
        "mc" => {
            let (feature, index) = parse_dotted(rest)?;
            Reference::MateConnector { feature, index }
        }
        "cplane" => {
            let (feature, index) = parse_dotted(rest)?;
            Reference::ConstructionPlane { feature, index }
        }
        "feature" => Reference::Feature(parse_feature_id(rest)?),
        "implicit" => {
            let (inf, on) = rest.split_once(':')?;
            let inference = *INFERENCES.iter().find(|i| inference_name(**i) == inf)?;
            Reference::Implicit { on: Box::new(parse_str(on)?), inference }
        }
        "qvar" => Reference::QueryVariable(rest.to_string()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::reference::{Role, Source};
    use serde_json::json;
    use std::sync::Arc;

    #[test]
    fn ids_round_trip() {
        let f = FeatureId(0x1a2b);
        let face = Arc::new(TopoName::face(f, Role::Side(Source::Sketch { sketch: FeatureId(3), entity: 4, segment: 0 })));
        let cap = Arc::new(TopoName::face(f, Role::CapEnd(None)));
        let refs = [
            Reference::Origin,
            Reference::Plane(DatumPlane::Front),
            Reference::Face((*face).clone()),
            Reference::Edge(TopoName::edge(face.clone(), cap.clone(), 1)),
            Reference::Vertex(TopoName::vertex(vec![face, cap], 0)),
            Reference::Body(BodyId { feature: f, index: 2 }),
            Reference::SketchEntity { sketch: f, entity: 9 },
            Reference::SketchRegion { sketch: f, key: vec![0, 15, 22] },
            Reference::Sketch(f),
            Reference::FeaturePlane(f),
            Reference::MateConnector { feature: f, index: 1 },
            Reference::Feature(f),
            Reference::Implicit { on: Box::new(Reference::SketchEntity { sketch: f, entity: 3 }), inference: Inference::Center },
            Reference::QueryVariable("holes".into()),
        ];
        for r in refs {
            let id = to_id(&r);
            assert_eq!(parse_str(&id).as_ref(), Some(&r), "{id}");
            // JSON form is accepted too.
            assert_eq!(parse(&serde_json::to_value(&r).unwrap()).unwrap(), r);
        }
        assert_eq!(to_id(&Reference::Sketch(f)), "sketch:F1a2b");
        // Faces, edges and vertices: 12 hex digits; the long, self-contained form still parses.
        let edge = Reference::Edge(TopoName::edge(Arc::new(TopoName::face(f, Role::CapStart(None))), Arc::new(TopoName::face(f, Role::CapEnd(None))), 0));
        let id = to_id(&edge);
        assert!(id.len() == "edge:".len() + 12 && is_short(&id[5..]), "{id}");
        assert_eq!(parse_str(&long_id(&edge).unwrap()), Some(edge));
        assert!(parse_str("edge:0123456789ab").is_none());
        assert!(parse(&json!("edge:0123456789ab")).unwrap_err().message.contains("no edge has the id `edge:0123456789ab`"));
        assert!(parse_str("face:!!").is_none());
    }
}
