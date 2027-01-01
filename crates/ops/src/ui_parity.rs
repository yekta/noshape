//! The interaction parity suite's start documents (tests/ui-parity/README.md):
//! a `starts.json` entry (a feature list in FeatureScript terms) built into a
//! new document through the ops registry, as live builds it over REST. A test
//! tool, not a user feature.

use crate::{Ctx, registry};
use serde_json::{Value, json};
use std::path::Path;

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Result<Value, String> {
    let op = registry::by_tool_name(tool).ok_or_else(|| format!("no tool {tool}"))?;
    registry::run(ctx, op, &args).map(|o| o.value).map_err(|e| e.to_json().to_string())
}

/// A selection as the start names it: "Sketch 1 region 0" (the sketch's
/// region by index), "edge through [20, 0, 10]" (also face / vertex; mm; "Sketch 5 edge through [150, 0, 10]": a line of that sketch),
/// "Sketch 1 edges" (all its curves: a Frame's path), "Sketch 2 circle centre at [20, 10]" (a circle's centre point,
/// sketch mm: a Hole's location), "part 0" (the studio's first part: a Convert's part).
fn entity(ctx: &mut Ctx, name: &str) -> Result<Value, String> {
    if let Some(i) = name.strip_prefix("part ").and_then(|n| n.parse::<usize>().ok()) {
        let got = call(ctx, "query_parts", json!({}))?;
        return got["parts"].get(i).and_then(|p| p["id"].as_str()).map(|id| json!(id)).ok_or_else(|| format!("`{name}`: no part {i}"));
    }
    if let Some((sketch, at)) = name.split_once(" circle centre at ") {
        let at: [f64; 2] = serde_json::from_str(at).map_err(|e| format!("`{name}`: {e}"))?;
        let got = call(ctx, "sketch_get", json!({ "sketch": sketch }))?;
        let near = |e: &Value| e["center"].as_array().is_some_and(|c| c.len() == 2 && (c[0].as_f64().unwrap_or(f64::NAN) - at[0]).hypot(c[1].as_f64().unwrap_or(f64::NAN) - at[1]) < 1e-6);
        return got["entities"].as_array().into_iter().flatten().find(|e| e["type"] == "circle" && near(e)).and_then(|e| e["center_point"].as_str()).map(|id| json!(id)).ok_or_else(|| format!("`{name}`: no circle there in {sketch}"));
    }
    if let Some(sketch) = name.strip_suffix(" edges") {
        let got = call(ctx, "sketch_get", json!({ "sketch": sketch }))?;
        let ids: Vec<Value> = got["entities"].as_array().into_iter().flatten().filter(|e| !matches!(e["type"].as_str(), Some("point")) && e["construction"] != true).filter_map(|e| e["id"].as_str().map(|id| json!(id))).collect();
        if ids.is_empty() {
            return Err(format!("`{name}`: {sketch} has no curves"));
        }
        return Ok(Value::Array(ids));
    }
    if let Some((kind, at)) = name.split_once(" through ") {
        let at: Value = serde_json::from_str(at).map_err(|e| format!("`{name}`: {e}"))?;
        if let Some(sketch) = kind.strip_suffix(" edge") {
            return sketch_line_through(ctx, name, sketch, &at);
        }
        let kind = match kind {
            "edge" => "edges",
            "face" => "faces",
            "vertex" => "vertices",
            _ => return Err(format!("`{name}`: not an edge, face or vertex")),
        };
        return Ok(json!({ "query": { "kind": kind, "at": [at] } }));
    }
    let (sketch, index) = name.rsplit_once(" region ").ok_or_else(|| format!("`{name}`: not \"<sketch> region <n>\" or \"<kind> through [x, y, z]\""))?;
    let index: usize = index.parse().map_err(|_| format!("`{name}`: the region index"))?;
    let got = call(ctx, "sketch_get", json!({ "sketch": sketch }))?;
    got["regions"].get(index).and_then(|r| r["id"].as_str()).map(|id| json!(id)).ok_or_else(|| format!("`{name}`: {sketch} has {} regions", got["regions"].as_array().map_or(0, Vec::len)))
}

/// "Sketch 5 edge through [150, 0, 10]": the line of that sketch through the point (mm; a Revolve's axis).
fn sketch_line_through(ctx: &mut Ctx, name: &str, sketch: &str, at: &Value) -> Result<Value, String> {
    let v3 = |v: &Value| -> Option<[f64; 3]> { Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?]) };
    let v2 = |v: &Value| -> Option<[f64; 2]> { Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?]) };
    let at = v3(at).ok_or_else(|| format!("`{name}`: not [x, y, z]"))?;
    let got = call(ctx, "sketch_get", json!({ "sketch": sketch }))?;
    let fr = &got["frame"];
    let (o, x, y) = v3(&fr["origin"]).zip(v3(&fr["x"])).zip(v3(&fr["y"])).map(|((o, x), y)| (o, x, y)).ok_or_else(|| format!("`{name}`: {sketch} has no frame"))?;
    let d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (u, w, off) = (dot(d, x), dot(d, y), (dot(d, d) - dot(d, x).powi(2) - dot(d, y).powi(2)).max(0.0).sqrt());
    let on = |e: &Value| {
        let Some((a, b)) = v2(&e["start"]).zip(v2(&e["end"])) else { return false };
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((u - a[0]) * dx + (w - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        off < 1e-6 && (a[0] + t * dx - u).hypot(a[1] + t * dy - w) < 1e-6
    };
    got["entities"].as_array().into_iter().flatten().find(|e| e["type"] == "line" && on(e)).and_then(|e| e["id"].as_str()).map(|id| json!(id)).ok_or_else(|| format!("`{name}`: no line of {sketch} through it"))
}

/// Selections named in a feature's params, resolved to ours.
fn resolve(ctx: &mut Ctx, v: &Value) -> Result<Value, String> {
    match v {
        Value::Array(items) if items.iter().all(Value::is_string) && items.iter().any(|s| s.as_str().is_some_and(|s| s.contains(" region ") || s.contains(" through ") || s.ends_with(" edges") || s.contains(" circle centre at ") || s.starts_with("part "))) => {
            // ("Sketch 1 edges" stands for several.)
            let mut out = Vec::new();
            for s in items {
                match entity(ctx, s.as_str().unwrap_or_default())? {
                    Value::Array(many) => out.extend(many),
                    one => out.push(one),
                }
            }
            Ok(Value::Array(out))
        }
        // An array parameter's items (a Loft's "sheetProfilesArray": [{ "sheetProfileEntities": ["Sketch 1 region 0"] }]).
        Value::Array(items) if !items.is_empty() && items.iter().all(Value::is_object) => items.iter().map(|x| resolve(ctx, x)).collect::<Result<_, _>>().map(Value::Array),
        Value::Object(m) => m.iter().map(|(k, x)| Ok((k.clone(), resolve(ctx, x)?))).collect::<Result<_, String>>().map(Value::Object),
        _ => Ok(v.clone()),
    }
}

fn feature_index(ctx: &mut Ctx, name: &str) -> Result<usize, String> {
    let list = call(ctx, "feature_list", json!({}))?;
    list["features"].as_array().and_then(|fs| fs.iter().position(|f| f["name"] == name)).ok_or_else(|| format!("no feature {name}"))
}

fn feature_id(ctx: &mut Ctx, name: &str) -> Result<String, String> {
    let list = call(ctx, "feature_list", json!({}))?;
    list["features"].as_array().and_then(|fs| fs.iter().find(|f| f["name"] == name)).and_then(|f| f["id"].as_str()).map(str::to_string).ok_or_else(|| format!("no feature {name}"))
}

/// A start shape as live's runner draws it (live-pw uip/starts.js `rect`): a rectangle is four lines from its first
/// corner along x, then y, back to it ((0, 0) → (40, 0) → (40, 30) → (0, 30)), so a start sketch lists its lines in
/// live's order and direction (TICKETS VARS-START-LINE-ORDER).
fn as_live_draws(shape: &Value) -> Value {
    let c = |i: usize| -> Option<[f64; 2]> { Some([shape["points"][i].get(0)?.as_f64()?, shape["points"][i].get(1)?.as_f64()?]) };
    if shape["tool"] == "spline" {
        return with_runner_derivatives(shape);
    }
    let (Some(a), Some(b)) = (c(0), c(1)) else { return shape.clone() };
    if shape["tool"] != "corner_rectangle" {
        return shape.clone();
    }
    json!({ "tool": "line", "points": [a, [b[0], a[1]], b, [a[0], b[1]], a] })
}

/// An open start spline with the end derivatives live's runner posts (live-pw startbody50.js `nat`): a natural cubic's
/// end slopes over chord-length parameters on [0, 1], per unit parameter. Live keeps them and builds its centripetal
/// spline to them (live/core/curves-fillet-sketch3-spline-1201: Sketch 3 71.7513 mm, not natural ends' 71.8076).
fn with_runner_derivatives(shape: &Value) -> Value {
    let pts: Vec<[f64; 2]> = shape["points"].as_array().into_iter().flatten().filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?])).collect();
    let n = pts.len();
    if n < 2 || pts[0] == pts[n - 1] {
        return shape.clone();
    }
    let mut t = vec![0.0];
    for i in 1..n {
        t.push(t[i - 1] + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]));
    }
    let total = t[n - 1];
    if total <= 0.0 {
        return shape.clone();
    }
    t.iter_mut().for_each(|x| *x /= total);
    let h: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let slopes = |k: usize| -> [f64; 2] {
        let y: Vec<f64> = pts.iter().map(|p| p[k]).collect();
        // Second derivatives at the inner points (natural ends: 0), by the tridiagonal sweep.
        let mut m = vec![0.0; n];
        let (mut b, mut c, mut r): (Vec<f64>, Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new(), Vec::new());
        for i in 1..n - 1 {
            b.push(2.0 * (h[i - 1] + h[i]));
            c.push(h[i]);
            r.push(6.0 * ((y[i + 1] - y[i]) / h[i] - (y[i] - y[i - 1]) / h[i - 1]));
        }
        for i in 1..b.len() {
            let w = h[i] / b[i - 1];
            b[i] -= w * c[i - 1];
            r[i] -= w * r[i - 1];
        }
        for i in (0..b.len()).rev() {
            let next = if i + 1 < b.len() { m[i + 2] } else { 0.0 };
            m[i + 1] = (r[i] - c[i] * next) / b[i];
        }
        let s0 = (y[1] - y[0]) / h[0] - h[0] * (2.0 * m[0] + m[1]) / 6.0;
        let s1 = (y[n - 1] - y[n - 2]) / h[n - 2] + h[n - 2] * (m[n - 2] + 2.0 * m[n - 1]) / 6.0;
        [s0, s1]
    };
    let (x, y) = (slopes(0), slopes(1));
    let mut out = shape.clone();
    out["start_derivative"] = json!([x[0], y[0]]);
    out["end_derivative"] = json!([x[1], y[1]]);
    out
}

/// Build start `start` (a `starts.json` value) into a new document at `path`.
/// A start sketch's constraints as live's runner posts them over REST (live-pw uip/starts.js): a rectangle's corners
/// coincident (ours: shared points) and its sides horizontal / vertical, a line or circle with none, nothing tied to
/// the Origin. The drawing tools' own (perpendicular, parallel, a corner or centre at (0, 0) on the Origin) go.
fn live_start_constraints(ctx: &mut Ctx, sketch: &Value, shapes: &[Value]) -> Result<(), String> {
    let got = call(ctx, "sketch_get", json!({ "sketch": sketch }))?;
    let all: Vec<Value> = got["constraints"].as_array().into_iter().flatten().filter(|c| !c["id"].as_str().unwrap_or_default().starts_with("dim:")).map(|c| c["id"].clone()).collect();
    if !all.is_empty() {
        call(ctx, "sketch_delete", json!({ "sketch": sketch, "constraints": all }))?;
    }
    let lines: Vec<(&Value, [f64; 2], [f64; 2])> = got["entities"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["type"] == "line")
        .filter_map(|e| {
            let p = |k: &str| Some([e[k].get(0)?.as_f64()?, e[k].get(1)?.as_f64()?]);
            Some((&e["id"], p("start")?, p("end")?))
        })
        .collect();
    for shape in shapes.iter().filter(|s| s["tool"] == "corner_rectangle") {
        let c = |i: usize| -> Option<[f64; 2]> { Some([shape["points"][i].get(0)?.as_f64()?, shape["points"][i].get(1)?.as_f64()?]) };
        let (Some(a), Some(b)) = (c(0), c(1)) else { continue };
        let corners = [[a[0], a[1]], [b[0], a[1]], [b[0], b[1]], [a[0], b[1]]];
        let same = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
        for i in 0..4 {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            let Some((id, _, _)) = lines.iter().find(|(_, s, e)| (same(*s, p) && same(*e, q)) || (same(*s, q) && same(*e, p))) else { continue };
            let kind = if i % 2 == 0 { "horizontal" } else { "vertical" };
            call(ctx, "sketch_constrain", json!({ "sketch": sketch, "constraint": kind, "entities": [id] }))?;
        }
    }
    Ok(())
}

pub fn build_start(ctx: &mut Ctx, path: &Path, start: &Value) -> Result<(), String> {
    let _ = std::fs::remove_file(path);
    call(ctx, "document_create", json!({ "path": path.to_str().ok_or("path")?, "length_unit": start["units"].as_str().unwrap_or("mm") }))?;
    // Live's start documents showed stresses in Pascal (every Material panel take up to 12-11; live2 pp467 probes 12-16).
    call(ctx, "document_set_units", json!({ "other_units": { "Pressure": start["pressure"].as_str().unwrap_or("Pascal") } }))?;
    add_features(ctx, &start["features"])?;
    // The Part Studio's configuration inputs (README "### start"): a List's rows, the first its default.
    for (k, input) in start["configuration"].as_array().into_iter().flatten().enumerate() {
        let what = |e: String| format!("configuration input {k}: {e}");
        if input["type"] != "list" {
            return Err(what("only List inputs".into()));
        }
        let name = input["name"].as_str().ok_or_else(|| what("no name".into()))?;
        call(ctx, "config_add_input", json!({ "tab": "Part Studio 1", "kind": "list", "name": name })).map_err(what)?;
        for (r, row) in input["rows"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate() {
            if r == 0 {
                call(ctx, "config_edit_option", json!({ "tab": "Part Studio 1", "input": name, "option": "Default", "name": row })).map_err(what)?;
            } else {
                call(ctx, "config_add_option", json!({ "tab": "Part Studio 1", "input": name, "name": row })).map_err(what)?;
            }
        }
    }
    // Live's runner names an assembly after the start ("start pin-block asm").
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("start");
    let asm_tab = format!("start {stem} asm");
    if let Some(asm) = start.get("assembly") {
        build_assembly(ctx, asm)?;
        call(ctx, "tab_rename", json!({ "tab": "Assembly 1", "name": asm_tab }))?;
    }
    // A Feature Studio (README "### start": a custom table's defineTable, a custom feature), committed.
    if let Some(fs) = start.get("feature_studio") {
        let name = fs["name"].as_str().unwrap_or("Feature Studio 1");
        let source = fs["source"].as_str().ok_or("feature_studio: its source")?;
        call(ctx, "tab_create", json!({ "kind": "featurestudio", "name": name }))?;
        call(ctx, "featurestudio_edit", json!({ "tab": name, "source": source }))?;
        call(ctx, "featurestudio_commit", json!({ "tab": name }))?;
    }
    // A whole document's tabs after Part Studio 1 and Assembly 1 (README "Documents, tabs and preferences"): tabs by
    // kind and name, a folder with the tabs in it.
    for t in start["tabs"].as_array().into_iter().flatten() {
        build_tab(ctx, t, None)?;
    }
    // Files (README "### start" `files`): each imported as a file tab named after it, in order; a relative name is in
    // `files_dir` (the runner's tests/ui-parity/files).
    let files_dir = start["files_dir"].as_str().map(std::path::PathBuf::from);
    for f in start["files"].as_array().into_iter().flatten() {
        let name = f.as_str().ok_or_else(|| format!("a start file that isn't a name: {f}"))?;
        let path = files_dir.as_ref().map_or_else(|| std::path::PathBuf::from(name), |d| d.join(name));
        // A CAD file stays a file tab as uploaded (README `files`: no translation; its own Import… translates it).
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if crate::import::IMPORT_EXTS.contains(&ext.as_str()) {
            let bytes = std::fs::read(&path).map_err(|e| format!("start file {name}: {e}"))?;
            let od = ctx.doc(None).map_err(|e| format!("start file {name}: {e}"))?;
            od.session.edit_document(&format!("Import {name}"), |d| crate::import::add_file_tab(d, noshape_model::file_tab::FileTab::new(name, &bytes, noshape_model::file_tab::now()), None, None)).map_err(|e| format!("start file {name}: {e}"))?;
            continue;
        }
        call(ctx, "import_files", json!({ "files": [path] })).map_err(|e| format!("start file {name}: {e}"))?;
    }
    // A linked document (README "Variable Studio and Versions" `linked`): built from its own start beside this one, its
    // tab inserted into this document's assembly at one of its versions (a reference to another document's version).
    let mut linked_view = None;
    if let Some(l) = start.get("linked") {
        let name = l["name"].as_str().ok_or("linked: its name")?;
        let source = path.with_file_name(format!("{name}.noshape"));
        build_start(&mut Ctx::new(), &source, &l["start"]).map_err(|e| format!("linked {name}: {e}"))?;
        let ins = &l["insert"];
        // Into the start's drawing (made below): a view of it at that version (Insert view › Other documents).
        if ins.get("view").is_some() {
            linked_view = Some((name.to_string(), source.clone(), ins.clone()));
        }
    }
    if let Some(l) = start.get("linked").filter(|_| linked_view.is_none()) {
        let name = l["name"].as_str().ok_or("linked: its name")?;
        let source = path.with_file_name(format!("{name}.noshape"));
        let ins = &l["insert"];
        let mut args = json!({ "tab": ins["assembly"].as_str().unwrap_or("Assembly 1"), "source": ins["source"].as_str().unwrap_or("Part Studio 1"), "document": source.to_str().ok_or("path")?, "version": ins["version"].as_str().ok_or("linked: insert's version")? });
        // One part of it (live2's start: "Part 1 <1>"), else the whole Part Studio.
        if let Some(part) = ins["part"].as_str() {
            args["part"] = json!(part);
        }
        call(ctx, "assembly_insert", args).map_err(|e| format!("linked {name}: {e}"))?;
    }
    // What no other key describes (README `ops`), as ops of this API.
    for (k, o) in start["ops"].as_array().into_iter().flatten().enumerate() {
        let op = o["op"].as_str().ok_or_else(|| format!("start op {k}: no op"))?;
        call(ctx, op, o["args"].clone()).map_err(|e| format!("start op {k} ({op}): {e}"))?;
    }
    // (The run opens on the first Part Studio, where the versions' features go too.)
    let has = |key: &str| start[key].as_array().is_some_and(|t| !t.is_empty());
    if has("tabs") || has("files") || has("ops") || start.get("feature_studio").is_some() || start.get("linked").is_some() {
        let doc = ctx.doc(None).map_err(|e| e.message)?.doc();
        let first = doc.ordered_tabs().into_iter().find(|t| crate::doc::is_part_studio(&t.content)).map(|t| t.name.clone());
        call(ctx, "tab_activate", json!({ "tab": first.ok_or("the start has no Part Studio")? }))?;
    }
    // `"drawing": {"first": true}`: the drawing before the versions and workspaces, each of which may note it.
    if start["drawing"]["first"].as_bool().unwrap_or(false) {
        build_drawing(ctx, start, &asm_tab)?;
    }
    // Versions (README "Versions and history"): each made after what comes before it, then its own `features` in Main.
    for v in start["versions"].as_array().into_iter().flatten() {
        let name = v["name"].as_str().ok_or_else(|| format!("a start version without a name: {v}"))?;
        call(ctx, "history_create_version", json!({ "name": name })).map_err(|e| format!("start version {name}: {e}"))?;
        add_features(ctx, &v["features"])?;
    }
    // Workspaces (README "Variable Studio and Versions"): each branched from Main's head with its own `features`, the
    // run back on Main.
    let branches = start["branches"].as_array().cloned().unwrap_or_default();
    for b in &branches {
        let name = b["name"].as_str().ok_or_else(|| format!("a start workspace without a name: {b}"))?;
        call(ctx, "history_switch_branch", json!({ "branch": "Main" })).map_err(|e| format!("start workspace {name}: {e}"))?;
        call(ctx, "history_create_branch", json!({ "name": name })).map_err(|e| format!("start workspace {name}: {e}"))?;
        add_features(ctx, &b["features"])?;
        add_drawing_notes(ctx, start, &asm_tab, &b["drawing_notes"])?;
    }
    if !branches.is_empty() {
        call(ctx, "history_switch_branch", json!({ "branch": "Main" }))?;
    }
    // Releases from inside a version (`releases`: {version, name, notes, part_numbers}; live2's ver-vrow-releases).
    for r in start["releases"].as_array().into_iter().flatten() {
        let mut args = json!({ "tab": r["tab"].as_str().unwrap_or("Part Studio 1"), "version": r["version"], "name": r["name"], "notes": r["notes"].as_str().unwrap_or("release"), "part_numbers": r["part_numbers"] });
        if r["parts"].is_array() {
            args["parts"] = r["parts"].clone();
        }
        call(ctx, "release_create", args).map_err(|e| format!("start release {}: {e}", r["name"]))?;
    }
    add_drawing_notes(ctx, start, &asm_tab, &start["drawing_notes"])?;
    // A drawing made first: the run opens on the Part Studio, as live's runner opens a whole document.
    if start["drawing"]["first"].as_bool().unwrap_or(false) {
        call(ctx, "tab_activate", json!({ "tab": "Part Studio 1" }))?;
    }
    if !start["drawing"]["first"].as_bool().unwrap_or(false) {
        build_drawing(ctx, start, &asm_tab)?;
    }
    if let Some((name, source, ins)) = linked_view {
        let v = &ins["view"];
        let args = json!({
            "drawing": drawing_name(start, &asm_tab),
            "source": ins["source"].as_str().unwrap_or("Part Studio 1"),
            "document": source.to_str().ok_or("path")?,
            "version": ins["version"].as_str().ok_or("linked: insert's version")?,
            "part": ins["part"].as_str().unwrap_or("Part 1"),
            "orientation": v["orientation"].as_str().unwrap_or("front"),
            "position": v["position"].clone(),
        });
        call(ctx, "drawing_insert_view", args).map_err(|e| format!("linked {name}: {e}"))?;
    }
    Ok(())
}

/// The start's drawing (README "### Drawings"): Create Drawing of a part, the run opening on its tab ("Part 1 Drawing 1").
fn build_drawing(ctx: &mut Ctx, start: &Value, asm_tab: &str) -> Result<(), String> {
    let Some(d) = start.get("drawing") else { return Ok(()) };
    let template = d["template"].as_str().unwrap_or("ANSI_A_INCH.dwt");
    let suggested = d["views"].as_str() == Some("suggested");
    // A part's drawing, or (`"assembly": true`, or its tab's name) an assembly's.
    // `"part": null`: Create Drawing of Part Studio 1 (all its parts).
    let made = if d["assembly"] == true || d["assembly"].is_string() {
        call(ctx, "drawing_create", json!({ "source": d["assembly"].as_str().unwrap_or(asm_tab), "template": template, "suggested_views": suggested }))
    } else if d.get("part").is_some_and(Value::is_null) {
        call(ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": template, "suggested_views": suggested }))
    } else {
        call(ctx, "drawing_create", json!({ "source": "Part Studio 1", "part": d["part"].as_str().unwrap_or("Part 1"), "template": template, "suggested_views": suggested }))
    };
    made.map_err(|e| format!("start drawing: {e}"))?;
    Ok(())
}

/// The start drawing's tab, as `build_drawing` names it: after its part, its Part Studio or its assembly's tab.
pub fn drawing_name(start: &Value, asm_tab: &str) -> String {
    let d = &start["drawing"];
    let of = if d["assembly"] == true || d["assembly"].is_string() {
        d["assembly"].as_str().unwrap_or(asm_tab)
    } else if d.get("part").is_some_and(Value::is_null) {
        "Part Studio 1"
    } else {
        d["part"].as_str().unwrap_or("Part 1")
    };
    format!("{of} Drawing 1")
}

/// `"drawing_notes": [{"text", "position": [x, y]}]` (sheet mm) on the start's drawing, in the workspace the run is in.
fn add_drawing_notes(ctx: &mut Ctx, start: &Value, asm_tab: &str, notes: &Value) -> Result<(), String> {
    for n in notes.as_array().into_iter().flatten() {
        call(ctx, "drawing_note", json!({ "drawing": drawing_name(start, asm_tab), "text": n["text"], "position": n["position"] })).map_err(|e| format!("start drawing note: {e}"))?;
    }
    Ok(())
}

/// A start's tab (`{"kind": "partstudio" | "assembly" | "variablestudio" | "featurestudio" | "folder", "name"}`, a
/// folder's own `tabs` inside it), at the end of the tab bar or of `folder`.
fn build_tab(ctx: &mut Ctx, t: &Value, folder: Option<&str>) -> Result<(), String> {
    let name = t["name"].as_str().ok_or_else(|| format!("a start tab without a name: {t}"))?;
    let what = |e: String| format!("start tab {name}: {e}");
    match t["kind"].as_str().unwrap_or("partstudio") {
        "folder" => {
            let mut args = json!({ "name": name });
            if let Some(f) = folder {
                args["folder"] = json!(f);
            }
            call(ctx, "tab_folder_create", args).map_err(what)?;
            for inner in t["tabs"].as_array().into_iter().flatten() {
                build_tab(ctx, inner, Some(name))?;
            }
        }
        kind => {
            call(ctx, "tab_create", json!({ "kind": kind, "name": name })).map_err(what)?;
            // A Variable Studio's variables: `{"name", "value", "kind"?, "description"?}`.
            for v in t["variables"].as_array().into_iter().flatten() {
                let mut args = v.clone();
                args["tab"] = json!(name);
                call(ctx, "variable_create", args).map_err(what)?;
            }
            // A Part Studio's own features.
            if t["features"].is_array() {
                call(ctx, "tab_activate", json!({ "tab": name })).map_err(what)?;
                add_features(ctx, &t["features"]).map_err(what)?;
            }
            if let Some(f) = folder {
                call(ctx, "tab_move", json!({ "tab": name, "folder": f })).map_err(what)?;
            }
        }
    }
    Ok(())
}

/// A start's features (README "### start"), in the active Part Studio (Part Studio 1) at the end of its list.
fn add_features(ctx: &mut Ctx, features: &Value) -> Result<(), String> {
    for (k, f) in features.as_array().into_iter().flatten().enumerate() {
        let what = |e: String| format!("feature {k}: {e}");
        if f["op"] == "reorder" {
            let to = feature_index(ctx, f["before"].as_str().unwrap_or_default()).map_err(what)?;
            call(ctx, "feature_reorder", json!({ "features": [f["feature"]], "to": to })).map_err(what)?;
            continue;
        }
        if f["op"] == "suppress" {
            call(ctx, "feature_suppress", json!({ "features": [f["feature"]], "suppressed": true })).map_err(what)?;
            continue;
        }
        let ty = f["type"].as_str().ok_or_else(|| what("no type".into()))?;
        // Named as it is made: a default name stays a default one, as in live's start documents (a paste's next name).
        if ty == "newSketch" {
            // A default plane by name, a part's face ("face through [20, 15, 10]"), else a Plane feature's ("Plane 1").
            let plane = match f["plane"].as_str().unwrap_or("Top") {
                p @ ("Top" | "Front" | "Right") => format!("plane:{}", p.to_lowercase()),
                p if p.starts_with("face through ") => {
                    let query = entity(ctx, p).map_err(what)?;
                    let got = call(ctx, "query_entities", query["query"].clone()).map_err(what)?;
                    got["faces"][0]["id"].as_str().map(str::to_string).ok_or_else(|| what(format!("no face at `{p}`")))?
                }
                p => format!("fplane:{}", feature_id(ctx, p).map_err(what)?),
            };
            let mut args = json!({ "plane": plane });
            if let Some(n) = f["name"].as_str() {
                args["name"] = json!(n);
            }
            // One history entry for the sketch and its geometry, as live's start documents have.
            ctx.doc(None).map_err(|e| what(e.message))?.session.hold_commits();
            let made = call(ctx, "sketch_create", args).map_err(what)?;
            let id = made["sketch"].clone();
            let shapes: Vec<Value> = f["shapes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_object)
                .flat_map(|m| m.iter().map(|(tool, points)| json!({ "tool": tool, "points": points })))
                .collect();
            if !shapes.is_empty() {
                call(ctx, "sketch_draw", json!({ "sketch": id, "shapes": shapes.iter().map(as_live_draws).collect::<Vec<_>>() })).map_err(what)?;
                live_start_constraints(ctx, &id, &shapes).map_err(what)?;
            }
            ctx.doc(None).map_err(|e| what(e.message))?.session.release_commits().map_err(|e| what(format!("{e:#}")))?;
        } else {
            let mut params = serde_json::Map::new();
            for (p, v) in f["params"].as_object().into_iter().flatten() {
                // A Hole's parameters as live's starts name them (FeatureScript's older names; ours are std's newer ones).
                let p = match (ty, p.as_str()) {
                    ("hole", "holeDiameter") => "holeDiameterV3",
                    ("hole", "endStyle") => "endStyleV2",
                    ("hole", "holeDepth") => "holeDepthV3",
                    (_, p) => p,
                };
                params.insert(p.to_string(), resolve(ctx, v).map_err(what)?);
            }
            let mut args = json!({ "type": ty, "params": params });
            if let Some(n) = f["name"].as_str() {
                args["name"] = json!(n);
            }
            call(ctx, "feature_add", args).map_err(what)?;
        }
    }
    Ok(())
}

/// A start's `assembly` (after the Part Studio's features): its instances
/// (`part`, optional `fixed`, `at` [x, y, z] in the document's unit and `angle` about Z) and
/// its mates (`type`, `name`, sides `a` / `b` as an instance, a point on a
/// `face` or an `edge`, and an inference).
fn build_assembly(ctx: &mut Ctx, asm: &Value) -> Result<(), String> {
    for (k, i) in asm["instances"].as_array().into_iter().flatten().enumerate() {
        let what = |e: String| format!("assembly instance {k}: {e}");
        let part = i["part"].as_str().ok_or_else(|| what("no part".into()))?;
        let made = call(ctx, "assembly_insert", json!({ "source": i["studio"].as_str().unwrap_or("Part Studio 1"), "part": part })).map_err(what)?;
        // The one just inserted (`instances` lists the whole assembly's).
        let name = made["instance"].as_str().or_else(|| made["name"].as_str()).map(str::to_string).ok_or_else(|| what(format!("no instance in {made}")))?;
        if i.get("at").is_some() || i.get("angle").is_some() {
            let at = i.get("at").cloned().unwrap_or(json!([0, 0, 0]));
            let mut args = json!({ "instance": name, "translation": at });
            if let Some(angle) = i.get("angle") {
                args["axis"] = json!([0, 0, 1]);
                args["angle"] = angle.clone();
            }
            call(ctx, "assembly_transform", args).map_err(what)?;
        }
        if i["fixed"].as_bool() == Some(true) {
            call(ctx, "assembly_set_state", json!({ "instances": [name], "fixed": true })).map_err(what)?;
        }
    }
    for (k, m) in asm["mates"].as_array().into_iter().flatten().enumerate() {
        let what = |e: String| format!("assembly mate {k}: {e}");
        let side = |ctx: &mut Ctx, s: &Value| -> Result<Value, String> {
            let instance = s["instance"].as_str().ok_or("a side without an instance")?;
            let (kind, at) = if s["edge"].is_array() { ("edges", &s["edge"]) } else { ("faces", &s["face"]) };
            let found = call(ctx, "assembly_entities", json!({ "instance": instance, "kind": kind, "at": [at.clone()] }))?;
            let id = found[kind].get(0).and_then(|f| f["id"].as_str()).ok_or_else(|| format!("none of {instance}'s {kind} at {at}"))?;
            Ok(json!({ "instance": instance, "entity": id, "inference": s["inference"].as_str().unwrap_or("center") }))
        };
        // As live's REST builder makes it: no primaryAxisAlignment (spec default true: flipped, plain flip icon, live
        // 2423) unless `flip` (false), and a REST connector whose Z points the other way (live 2412: pin-block's pin
        // stays upright, the second connector's matedCS Z (0, 0, -1) with the mate flipped).
        let mut b = side(ctx, &m["b"]).map_err(what)?;
        b["flip"] = json!(true);
        let mut args = json!({ "type": m["type"].as_str().unwrap_or("fastened").to_lowercase(), "a": side(ctx, &m["a"]).map_err(what)?, "b": b, "flip_primary": m["flip"].as_bool() != Some(true) });
        if let Some(n) = m["name"].as_str() {
            args["name"] = json!(n);
        }
        call(ctx, "assembly_mate", args).map_err(what)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// live th122-cyl-cone: in Thicken, a second picked face's part joins the merge scope the first face filled.
    #[test]
    fn a_thickens_merge_scope_takes_each_picked_faces_part() {
        use noshape_model::params::ParamValue;
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[80, -15], [90, -15]] }, { "circle": [[150, 0], [160, 0]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0", "Sketch 1 region 1"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
        ] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-thicken-scope-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("scope.noshape"), &start).unwrap();
        for at in ["face through [90, -15, 10]", "face through [160, 0, 10]"] {
            let query = entity(&mut ctx, at).unwrap();
            let face = call(&mut ctx, "query_entities", query["query"].clone()).unwrap()["faces"][0]["id"].clone();
            call(&mut ctx, "feature_add", json!({ "type": "thicken", "params": { "entities": [face] } })).unwrap();
        }
        let od = ctx.doc(None).unwrap();
        let tab = od.tab_of_kind(None, "Part Studio", crate::doc::is_part_studio).unwrap();
        let ps = crate::doc::studio(od.doc(), tab).unwrap().clone();
        let [a, b] = ["Thicken 1", "Thicken 2"].map(|n| ps.features.iter().find(|f| f.name == n).expect(n).clone());
        assert_eq!(a.params.query("booleanScope").len(), 1, "one face, one part");
        call(&mut ctx, "feature_delete", json!({ "features": ["Thicken 1", "Thicken 2"] })).unwrap();
        let od = ctx.doc(None).unwrap();
        let before = od.regenerate(tab, None).unwrap();
        let ps = crate::doc::studio(od.doc(), tab).unwrap().clone();
        let mut f = a.clone();
        f.params.set("entities", ParamValue::Query([a.params.query("entities"), b.params.query("entities")].concat()));
        let changes = crate::studio::auto_operation(&ps, &before.display, &f, &|_| false);
        let scope = changes.iter().find(|(k, _)| *k == "booleanScope").map(|(_, v)| v.clone());
        assert!(matches!(&scope, Some(ParamValue::Query(q)) if q.len() == 2), "{scope:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// live th122-sphere: a sphere thickened 5 mm out merges into its part (9 parts, no info), an r 15 sphere; th122-cone-mid
    /// the same for a cone.
    #[test]
    fn a_thickened_sphere_and_cone_merge_into_their_parts() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-thicken-sphere-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("sphere.noshape"), &starts["measure-matrix"]).unwrap();
        let parts = |ctx: &mut Ctx| call(ctx, "query_parts", json!({})).unwrap()["parts"].as_array().map_or(0, Vec::len);
        let before = parts(&mut ctx);
        let query = entity(&mut ctx, "face through [194.33, -7.5, 15]").unwrap();
        let face = call(&mut ctx, "query_entities", query["query"].clone()).unwrap()["faces"][0]["id"].clone();
        let r = call(&mut ctx, "feature_add", json!({ "type": "thicken", "params": { "entities": [face] } })).unwrap();
        assert_eq!(parts(&mut ctx), before, "{r}");
        assert_eq!(r["feature_status"]["status"], "Ok", "{r}");
        let v = call(&mut ctx, "query_mass_properties", json!({ "parts": ["Part 6"] })).unwrap()["volume"].as_f64().unwrap();
        let live = 14137.1669;
        assert!((v - live).abs() < 1e-3, "{v} mm³, live {live}");
        // Live th122-cone-mid: Part 5's cone 4 mm about its face (Mid plane) is one part of 4 faces and 3 edges, each
        // offset cone run to its own apex.
        let query = entity(&mut ctx, "face through [152.5, -4.33, 10]").unwrap();
        let face = call(&mut ctx, "query_entities", query["query"].clone()).unwrap()["faces"][0]["id"].clone();
        let r = call(&mut ctx, "feature_add", json!({ "type": "thicken", "params": { "entities": [face], "midplane": true, "thickness": "4 mm" } })).unwrap();
        assert_eq!((parts(&mut ctx), &r["feature_status"]["status"]), (before, &json!("Ok")), "{r}");
        let all = call(&mut ctx, "query_parts", json!({})).unwrap();
        let p5 = all["parts"].as_array().unwrap().iter().find(|p| p["name"] == "Part 5").expect("Part 5").clone();
        let live = 3820.0738;
        let v = p5["volume"].as_f64().unwrap();
        assert!((v - live).abs() < 1e-3 && p5["faces"] == 4 && p5["edges"] == 3, "{v} mm³, live {live}: {p5}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Live2's starts that need `ops` or an instance's `angle`: the chain stands as live built it, the subassembly has its
    /// input, the assemblies their parts and materials.
    #[test]
    fn the_starts_made_by_ops_have_lives_shape() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-ops-{}", std::process::id()));
        let built = |name: &str| {
            let mut ctx = Ctx::new();
            build_start(&mut ctx, &dir.join(format!("{name}.noshape")), &starts[name]).unwrap_or_else(|e| panic!("{name}: {e}"));
            // Its drawing has the name the app looks for when it opens on it.
            if starts[name].get("drawing").is_some() {
                let tab = drawing_name(&starts[name], &format!("start {name} asm"));
                assert!(call(&mut ctx, "drawing_get", json!({ "drawing": tab, "edges": false })).is_ok(), "{name}: no {tab}");
            }
            ctx
        };
        let instances = |ctx: &mut Ctx, tab: &str| call(ctx, "assembly_list", json!({ "tab": tab })).unwrap()["instances"].as_array().unwrap().clone();

        let mut ctx = built("chain24");
        let all = instances(&mut ctx, "start chain24 asm");
        assert_eq!(all.len(), 26);
        let list = call(&mut ctx, "assembly_list", json!({ "tab": "start chain24 asm" })).unwrap();
        assert_eq!(list["mates"].as_array().unwrap().len(), 25, "{list}");
        // The last bar's far hole is on the second anchor's (live: 24 bars of 20 mm at 30 degrees).
        let end = 480.0 * 30f64.to_radians().cos();
        for (instance, hole) in [("Part 2 <2>", [end, 1.5, 1.5]), ("Part 1 <24>", [end, 1.5, 1.5]), ("Part 1 <12>", [end / 2.0, 1.5, 1.5])] {
            let f = call(&mut ctx, "assembly_entities", json!({ "instance": instance, "kind": "faces", "surface": "cylinder", "at": [hole] })).unwrap();
            let c = &f["faces"][0]["centroid"];
            assert!((c[0].as_f64().unwrap() - hole[0]).abs() < 1e-3 && c[1].as_f64().unwrap().abs() < 1e-3, "{instance}: {f}");
        }

        let mut ctx = built("rigid-sub");
        assert_eq!(instances(&mut ctx, "start rigid-sub asm").len(), 1);
        let held = instances(&mut ctx, "start rigid-sub cfg");
        assert_eq!(held.len(), 1);
        assert!(held[0].to_string().contains("Part 2 <1>"), "live holds the round peg: {}", held[0]);
        let inputs = call(&mut ctx, "config_list", json!({ "tab": "start rigid-sub cfg" })).unwrap();
        assert!(inputs.to_string().contains("Flag"), "{inputs}");

        for (name, parts) in [("mass-none-drawing", 2), ("mass-sub-drawing", 2)] {
            let mut ctx = built(name);
            let asm = format!("start {name} asm");
            assert_eq!(instances(&mut ctx, &asm).len(), parts, "{name}");
            let mass = call(&mut ctx, "query_mass_properties", json!({ "tab": "Part Studio 1", "parts": ["Part 1"] })).unwrap();
            // Steel: 24000 mm³ at 7850 kg/m³.
            assert!(mass["mass_kg"].as_f64().is_some_and(|m| (m - 0.1884).abs() < 1e-6), "{name}: {mass}");
        }
        for name in ["two-blocks-drawing", "chain92", "variant-asm", "variant-drawing", "variant-src", "variant-views", "held-ell", "held-sub",
            "cfgasm-drawing", "config-blocks-drawing", "pins-drawn", "two-studios-drawing", "mass-blocks", "upd-nest9", "upd-nest10",
            "pins-walls", "pins-ends", "pins-ends2"] {
            built(name);
        }
        let hole = std::f64::consts::PI * 25.0;
        for (name, z, block) in [("repl-axis", -5.0, 116000.0 - 120.0 * hole), ("repl-edge", -10.0, 116000.0 - 120.0 * hole), ("repl-axis-flat", -5.0, 96000.0 - 100.0 * hole)] {
            let mut ctx = built(name);
            let list = instances(&mut ctx, &format!("start {name} asm"));
            let pin = list.iter().find(|i| i["name"] == "Part 2 <1>").unwrap();
            let at: Vec<f64> = pin["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            assert!([-60.0, 0.0, z].iter().zip(&at).all(|(a, b)| (a - b).abs() < 1e-6), "{name}: {pin}");
            let mass = call(&mut ctx, "query_mass_properties", json!({ "tab": "Part Studio 1", "parts": ["Part 1"] })).unwrap();
            assert!(mass["volume"].as_f64().is_some_and(|v| (v - block).abs() < 1.0), "{name}: {mass}");
        }
        let mut ctx = built("ood-drawing");
        for (tab, part, size) in [("Part Studio 1", "Block A", [20.0, 10.0, 11.0]), ("Part Studio 2", "Block B", [30.0, 10.0, 10.0])] {
            let parts = call(&mut ctx, "query_parts", json!({ "tab": tab })).unwrap();
            let parts = parts["parts"].as_array().unwrap();
            assert!(parts.len() == 1 && parts[0]["name"] == part, "{tab}: {parts:?}");
            let v = parts[0]["volume"].as_f64().unwrap();
            assert!((v - size.iter().product::<f64>()).abs() < 1e-6, "{tab}: {v} mm³");
        }
        let mut ctx = built("cfg6-drawing");
        let inputs = call(&mut ctx, "config_list", json!({ "tab": "start three cfg" })).unwrap().to_string();
        assert!(["Kind", "One", "Two", "Three"].iter().all(|n| inputs.contains(&format!("\"{n}\""))) && !inputs.contains("Default\""), "{inputs}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start's `releases`: released from inside V1 (live2's ver-vrow-releases), recorded at V1, no new version.
    #[test]
    fn a_start_release_is_recorded_at_its_version() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
        ], "versions": [{ "name": "V1", "features": [] }], "releases": [{ "version": "V1", "name": "V1 release", "part_numbers": { "Part 1": "PRT-001" } }] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-rel-{}", std::process::id()));
        let path = dir.join("released.noshape");
        let mut ctx = Ctx::new();
        // (Put back after: the run's other test binaries read the company's settings.)
        let before = crate::release_settings::release_settings();
        call(&mut ctx, "company_release_settings", json!({ "set": { "managed_workflows": true } })).unwrap();
        let built = build_start(&mut ctx, &path, &start);
        crate::release_settings::set_release_settings(&before);
        built.unwrap();
        let h = call(&mut ctx, "history_list", json!({})).unwrap();
        let names: Vec<&str> = h["versions"].as_array().unwrap().iter().filter_map(|v| v["name"].as_str()).collect();
        assert_eq!(names, ["V1"], "no version of its own: {h}");
        let rh = call(&mut ctx, "release_revision_history", json!({ "part_number": "PRT-001" })).unwrap();
        assert_eq!(rh["revisions"][0]["version"], "V1", "{rh}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// curves-fillet's Sketch 3 (live/core/curves-fillet-sketch3-spline-1201): its spline drawn with the end derivatives
    /// live's runner posted, (64.4721, 54.5968) mm per unit parameter at both ends, has live's handles (its edge live's
    /// 71.7513 mm; natural ends: 71.8076).
    #[test]
    fn a_starts_spline_takes_the_runners_end_derivatives() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "spline": [[-10, -45], [10, -35], [30, -50], [50, -40]] }] }
        ] });
        let drawn = as_live_draws(&json!({ "tool": "spline", "points": start["features"][0]["shapes"][0]["spline"] }));
        for key in ["start_derivative", "end_derivative"] {
            let d = &drawn[key];
            assert!((d[0].as_f64().unwrap() - 64.4721359549996).abs() < 1e-9 && (d[1].as_f64().unwrap() - 54.5967477524977).abs() < 1e-9, "{key}: {drawn}");
        }
        let dir = std::env::temp_dir().join(format!("noshape-uip-spline-{}", std::process::id()));
        let path = dir.join("spline.noshape");
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &path, &start).unwrap();
        // Its handle tips: live's 2nd and 5th control points (/sketches sp0.startDerivative / endDerivative).
        let got = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 3" })).unwrap();
        let ents = got["entities"].as_array().unwrap();
        let spline = ents.iter().find(|e| e["type"] == "spline").unwrap_or_else(|| panic!("{got}"));
        let at = |id: &Value| ents.iter().find(|e| &e["id"] == id).map(|e| [e["at"][0].as_f64().unwrap_or(f64::NAN), e["at"][1].as_f64().unwrap_or(f64::NAN)]);
        let tips: Vec<[f64; 2]> = spline["handles"].as_array().into_iter().flatten().filter_map(at).collect();
        let live = [[-2.9708530193956144, -39.047528301479694], [42.97085301939561, -45.952471698520306]];
        assert!(tips.len() == 2 && tips.iter().zip(live).all(|(t, l)| (t[0] - l[0]).hypot(t[1] - l[1]) < 1e-6), "{tips:?}: {spline}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// live2's holes-plate-drawing start: Hole features at a sketch's circle centres, with live's parameter names.
    #[test]
    fn a_starts_holes_sit_at_its_circle_centres() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[10, 10], [12.5, 10]] }, { "circle": [[50, 30], [52.5, 30]] }] },
            { "type": "hole", "name": "Hole 1", "params": { "locations": ["Sketch 2 circle centre at [10, 10]", "Sketch 2 circle centre at [50, 30]"], "holeDiameter": "5 mm", "endStyle": "BLIND", "holeDepth": "12 mm" } }
        ] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-holes-{}", std::process::id()));
        let path = dir.join("holes.noshape");
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &path, &start).unwrap();
        let list = call(&mut ctx, "feature_list", json!({})).unwrap();
        let hole = list["features"].as_array().unwrap().iter().find(|f| f["name"] == "Hole 1").cloned();
        assert!(hole.is_some(), "{list}");
        // Its 5 mm (the schema's default) kept, not the ANSI table's 1/4 (live reads Ø.197): feature_add keeps a
        // given size.
        let d = call(&mut ctx, "drawing_create", json!({ "source": "Part Studio 1", "template": "ANSI A", "suggested_views": true })).unwrap();
        let g = call(&mut ctx, "drawing_get", json!({ "drawing": d["drawing"] })).unwrap();
        let view = g["views"].as_array().unwrap().iter().find(|v| v["edges"].as_array().is_some_and(|es| es.iter().filter(|e| e["type"] == "circle").count() >= 2)).cloned().expect("the view showing the holes");
        let corner = view["edges"].as_array().unwrap().iter().find(|e| e["type"] == "line").map(|e| [e["a"][0].clone(), e["a"][1].clone()]).unwrap();
        let ht = call(&mut ctx, "drawing_view_table", json!({ "drawing": d["drawing"], "kind": "hole", "view": view["id"], "origin": corner, "position": [20, 120] })).unwrap();
        let t = call(&mut ctx, "drawing_get", json!({ "drawing": d["drawing"], "edges": false })).unwrap()["tables"].as_array().unwrap().iter().find(|t| t["id"] == ht["table"]).cloned().unwrap();
        assert!(t["rows"][0].as_array().unwrap().iter().any(|c| c.as_str().is_some_and(|s| s.contains(".197"))), "Ø.197: {t}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// live's measure-matrix sphere: a Revolve about its own sketch's line, named "Sketch 1 edge through [x, y, z]".
    #[test]
    fn a_starts_revolve_axis_is_its_sketchs_line_through_a_point() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Front", "shapes": [{ "circle": [[190, 10], [200, 10]] }, { "line": [[190, -2], [190, 22]] }] },
            { "type": "revolve", "name": "Revolve 1", "params": { "entities": ["Sketch 1 region 0"], "axis": ["Sketch 1 edge through [190, 0, 21]"], "operationType": "NEW" } }
        ] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-axis-{}", std::process::id()));
        let path = dir.join("axis.noshape");
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &path, &start).unwrap();
        let spheres = call(&mut ctx, "query_entities", json!({ "kind": "faces", "surface": "sphere" })).unwrap();
        assert_eq!(spheres["faces"].as_array().map(Vec::len), Some(1), "{spheres}");
        let err = build_start(&mut Ctx::new(), &dir.join("miss.noshape"), &json!({ "units": "mm", "features": [
            start["features"][0].clone(),
            { "type": "revolve", "name": "Revolve 1", "params": { "entities": ["Sketch 1 region 0"], "axis": ["Sketch 1 edge through [195, 0, 21]"], "operationType": "NEW" } }
        ] }));
        assert!(err.as_ref().is_err_and(|e| e.contains("no line of Sketch 1 through it")), "{err:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// qa's "vars" start: two variables and a 40 × 30 × 10 box, every feature regenerated.
    #[test]
    fn the_vars_start_builds() {
        let start = json!({ "units": "mm", "features": [
            { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "wall_thickness", "lengthValue": "2 mm" } },
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
            { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } },
            { "op": "reorder", "feature": "Fillet 1", "before": "Extrude 1" }
        ] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-{}", std::process::id()));
        let path = dir.join("vars.noshape");
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &path, &start).unwrap();
        let list = call(&mut ctx, "feature_list", json!({})).unwrap();
        let rows: Vec<(String, String)> = list["features"].as_array().unwrap().iter().map(|f| (f["name"].as_str().unwrap_or("").to_string(), f["status"].as_str().unwrap_or("").to_string())).collect();
        let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(names, ["Variable 1", "Sketch 1", "Fillet 1", "Extrude 1"], "{rows:?}");
        assert!(rows.iter().filter(|r| r.0 != "Fillet 1").all(|r| r.1 == "Ok"), "{rows:?}");
        // Live's start documents: one history entry per sketch (its geometry and constraints with it).
        let h = call(&mut ctx, "history_list", json!({ "limit": 50 })).unwrap();
        let sketch: Vec<&str> = h["history"].as_array().into_iter().flatten().filter_map(|c| c["description"].as_str()).filter(|d| d.contains("Sketch 1")).collect();
        assert_eq!(sketch.len(), 1, "{h}");
        // Its lines in live's order and direction (live-pw uip/starts.js), corners joined, sides horizontal / vertical.
        let got = call(&mut ctx, "sketch_get", json!({ "sketch": "Sketch 1" })).unwrap();
        let ents = got["entities"].as_array().unwrap();
        let lines: Vec<&Value> = ents.iter().filter(|e| e["type"] == "line").collect();
        let ends: Vec<[f64; 4]> = lines.iter().map(|e| {
            let p = |k: &str| [0, 1].map(|i| (e[k][i].as_f64().unwrap_or(f64::NAN) * 1e3).round() / 1e3);
            let (a, b) = (p("start"), p("end"));
            [a[0], a[1], b[0], b[1]]
        }).collect();
        assert_eq!(ends, [[0., 0., 40., 0.], [40., 0., 40., 30.], [40., 30., 0., 30.], [0., 30., 0., 0.]], "{got}");
        assert!((0..4).all(|i| lines[i]["end_point"] == lines[(i + 1) % 4]["start_point"]), "corners shared: {got}");
        let kinds: Vec<&str> = got["constraints"].as_array().unwrap().iter().filter_map(|c| c["type"].as_str()).collect();
        assert_eq!(kinds.iter().filter(|k| ["Horizontal", "Vertical"].contains(k)).count(), 4, "{kinds:?}");
        assert_eq!(got["regions"].as_array().map_or(0, Vec::len), 1, "{got}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start with an assembly (live 1907's pin in a block): the block fixed,
    /// the pin Revolute'd into its hole on mid-axis connectors.
    #[test]
    fn an_assembly_start_builds() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, -20], [20, 20]] }, { "circle": [[0, 0], [5, 0]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[60, 0], [65, 0]] }] },
            { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } }
        ], "assembly": {
            "instances": [{ "part": "Part 1", "fixed": true }, { "part": "Part 2" }],
            "mates": [{ "type": "Revolute", "name": "Revolute 1", "a": { "instance": "Part 2 <1>", "face": [65, 0, 15], "inference": "mid_axis" }, "b": { "instance": "Part 1 <1>", "face": [5, 0, 10], "inference": "mid_axis" } }]
        } });
        let dir = std::env::temp_dir().join(format!("noshape-uip-asm-{}", std::process::id()));
        let path = dir.join("pin.noshape");
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &path, &start).unwrap();
        let list = call(&mut ctx, "assembly_list", json!({})).unwrap();
        let pin = list["instances"].as_array().unwrap().iter().find(|i| i["name"] == "Part 2 <1>").unwrap().clone();
        let t: Vec<f64> = pin["translation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert!((t[0] + 60.0).abs() < 1e-6 && t[1].abs() < 1e-6 && (t[2] + 5.0).abs() < 1e-6, "{pin}");
        assert_eq!(list["mates"][0]["name"], "Revolute 1", "{list}");
        // Live's REST-made Revolute 1: Flip primary axis on (its plain icon), the pin upright.
        assert_eq!(list["mates"][0]["flip_primary"], true, "{list}");
        let r: Vec<f64> = pin["rotation"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        assert!(r[3].abs() > 1.0 - 1e-9, "{pin}");
        // "Sketch 1 region 0" is the square with the hole (live's block; our first region), not the hole's disc.
        let mp = call(&mut ctx, "query_mass_properties", json!({ "tab": "Part Studio 1", "parts": ["Part 1"] })).unwrap();
        let v = 40.0 * 40.0 * 20.0 - std::f64::consts::PI * 25.0 * 20.0;
        assert!((mp["volume"].as_f64().unwrap() - v).abs() < 1.0, "{mp}");
        call(&mut ctx, "tab_activate", json!({ "tab": "start pin asm" })).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A whole document's start (README "Documents, tabs and preferences"): Part Studio 1 and Assembly 1, then the
    /// start's tabs in order, a folder holding its own.
    #[test]
    fn a_whole_document_start_builds() {
        let start = json!({ "units": "mm", "features": [], "tabs": [
            { "kind": "partstudio", "name": "Part Studio 2" },
            { "kind": "variablestudio", "name": "Variable Studio 1" },
            { "kind": "featurestudio", "name": "Feature Studio 1" },
            { "kind": "folder", "name": "Folder 1", "tabs": [{ "kind": "partstudio", "name": "Part Studio 3" }] }
        ] });
        let dir = std::env::temp_dir().join(format!("noshape-uip-tabs-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("tabs.noshape"), &start).unwrap();
        let info = call(&mut ctx, "document_info", json!({})).unwrap();
        let tab = |name: &str| info["tabs"].as_array().unwrap().iter().find(|t| t["name"] == name).cloned().unwrap_or_else(|| panic!("no {name} in {info}"));
        let names: Vec<&str> = info["tabs"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        let at = |n: &str| names.iter().position(|x| *x == n).unwrap_or_else(|| panic!("no {n} in {names:?}"));
        assert!(at("Part Studio 1") < at("Assembly 1") && at("Assembly 1") < at("Part Studio 2") && at("Part Studio 2") < at("Variable Studio 1") && at("Variable Studio 1") < at("Feature Studio 1"), "{names:?}");
        assert_eq!(tab("Variable Studio 1")["kind"], "Variable Studio", "{info}");
        assert_eq!(tab("Part Studio 3")["folder"], "Folder 1", "{info}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start's workspaces (`branches`): doc-branches' B1 is Main's head and its own hole, the run on Main.
    #[test]
    fn a_start_with_a_workspace_builds() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-branches-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("branches.noshape"), &starts["doc-branches"]).unwrap();
        let names = |ctx: &mut Ctx| -> Vec<String> { call(ctx, "feature_list", json!({})).unwrap()["features"].as_array().unwrap().iter().filter_map(|f| f["name"].as_str().map(str::to_string)).collect() };
        let main = names(&mut ctx);
        assert!(main.iter().any(|n| n == "Extrude 2") && !main.iter().any(|n| n == "Extrude 3"), "Main: {main:?}");
        call(&mut ctx, "history_switch_branch", json!({ "branch": "B1" })).unwrap();
        let b1 = names(&mut ctx);
        assert_eq!(b1.last().map(String::as_str), Some("Extrude 3"), "B1: {b1:?}");
        assert_eq!(b1[..b1.len() - 2], main[..], "B1 from Main's head: {b1:?}");
        // Its hole goes through Part 1, as live's builder makes it (the direction given: std's edit logic flips a Remove on
        // a plane away from the part behind it, ver-switch-workspace-edit's Extrude 3 then cut nothing and had no
        // appearance item).
        let volume = call(&mut ctx, "query_mass_properties", json!({ "parts": ["Part 1"] })).unwrap()["volume"].as_f64().unwrap();
        assert!((volume - (12000.0 - std::f64::consts::PI * 9.0 * 10.0)).abs() < 1.0, "B1's Part 1 with its Ø6 hole: {volume} mm³");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start's assembly places and fixes each instance it inserts, not the first one (qa UIS-ASM-START-FIRST-INSTANCE).
    #[test]
    fn a_starts_instances_each_take_their_own_place() {
        let start = json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
        ], "assembly": { "instances": [{ "part": "Part 1" }, { "part": "Part 1", "at": [0, 0, 10] }, { "part": "Part 1", "fixed": true }] } });
        let dir = std::env::temp_dir().join(format!("noshape-uip-asm-place-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("instances.noshape"), &start).unwrap();
        let l = call(&mut ctx, "assembly_list", json!({})).unwrap();
        let row = |n: &str| l["instances"].as_array().unwrap().iter().find(|i| i["name"] == n).cloned().unwrap_or_else(|| panic!("no {n}: {l}"));
        let z = |n: &str| row(n)["translation"][2].as_f64().unwrap();
        assert_eq!(z("Part 1 <1>"), 0.0, "{l}");
        assert!((z("Part 1 <2>") - 10.0).abs() < 1e-9 && row("Part 1 <2>")["fixed"] == false, "{l}");
        assert_eq!(row("Part 1 <3>")["fixed"].as_bool(), Some(true), "{l}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start's Feature Studio (README "### start"): block-drawing-table's custom table goes on its drawing.
    #[test]
    fn a_feature_studio_start_builds() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-fs-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("table.noshape"), &starts["block-drawing-table"]).unwrap();
        let r = call(&mut ctx, "drawing_custom_table", json!({ "drawing": "Part 1 Drawing 1", "table": "Part faces", "position": [150, 150] }));
        assert!(r.is_ok(), "{r:?}");
        // As the app opens it: from the saved file.
        let mut again = Ctx::new();
        call(&mut again, "document_open", json!({ "path": dir.join("table.noshape").to_str().unwrap() })).unwrap();
        let r = call(&mut again, "drawing_custom_table", json!({ "drawing": "Part 1 Drawing 1", "table": "Part faces", "position": [150, 150] }));
        assert!(r.is_ok(), "reopened: {r:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A frame start: Frame 1 along Sketch 1's two lines, a cut list, and a drawing of the whole Part Studio whose
    /// Cut list table lists both segments.
    #[test]
    fn a_frame_start_builds() {
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-frame-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("frame.noshape"), &starts["frame-drawing"]).unwrap();
        let fs = call(&mut ctx, "feature_list", json!({ "tab": "Part Studio 1" })).unwrap();
        let bad: Vec<&Value> = fs["features"].as_array().unwrap().iter().filter(|f| f["status"].as_str().is_some_and(|s| s != "Ok")).collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(fs["features"].as_array().unwrap().iter().filter(|f| f["status"] == "Ok").count(), 3, "{fs}");
        let d = call(&mut ctx, "drawing_get", json!({ "drawing": "Part Studio 1 Drawing 1", "edges": false })).unwrap();
        let view = d["views"][0]["id"].clone();
        let r = call(&mut ctx, "drawing_view_table", json!({ "drawing": "Part Studio 1 Drawing 1", "kind": "cut_list", "view": view, "position": [150, 150] }));
        assert!(r.is_ok(), "{r:?}");
        // Insert › Select a composite part (live2 2278): the Cut list feature's open composite, "Composite part 1" (2299).
        let r = call(&mut ctx, "drawing_view_table", json!({ "drawing": "Part Studio 1 Drawing 1", "kind": "cut_list", "composite": { "studio": "Part Studio 1", "part": "Composite part 1" }, "position": [150, 250] }));
        assert!(r.is_ok(), "{r:?}");
        let d = call(&mut ctx, "drawing_get", json!({ "drawing": "Part Studio 1 Drawing 1", "edges": false })).unwrap();
        let t = d["tables"].as_array().unwrap().iter().find(|t| t["composite"] == "Composite part 1").unwrap_or_else(|| panic!("{}", d["tables"]));
        assert_eq!(t["rows"].as_array().map(|r| r.len()), d["tables"][0]["rows"].as_array().map(|r| r.len()), "the same frames as the view's: {t}");
        let e = call(&mut ctx, "drawing_view_table", json!({ "drawing": "Part Studio 1 Drawing 1", "kind": "cut_list", "composite": { "studio": "Part Studio 1", "part": "Part 1" }, "position": [150, 250] })).unwrap_err();
        assert!(e.contains("is not a composite part"), "{e}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A start's files (README "### start"): block-drawing-files' image and DXF are file tabs its drawing inserts.
    #[test]
    fn a_files_start_builds() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity");
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/starts.json")).unwrap()).unwrap();
        let mut start = starts["block-drawing-files"].clone();
        start["files_dir"] = json!(format!("{root}/files"));
        let dir = std::env::temp_dir().join(format!("noshape-uip-files-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("files.noshape"), &start).unwrap();
        let r = call(&mut ctx, "drawing_insert_image", json!({ "drawing": "Part 1 Drawing 1", "file": "dx-image.png", "position": [40, 40], "to": [88, 64] }));
        assert!(r.is_ok(), "{r:?}");
        let r = call(&mut ctx, "drawing_insert_cad", json!({ "drawing": "Part 1 Drawing 1", "file": "dx-plate.dxf" })).unwrap();
        assert_eq!(r["entities"], 5, "{r}");
        let _ = std::fs::remove_dir_all(&dir);
        // doc-files: its five file tabs (CSV, JSON, TXT, PDF and a PNG), the run on Part Studio 1.
        let mut start = starts["doc-files"].clone();
        start["files_dir"] = json!(format!("{root}/files"));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("doc-files.noshape"), &start).unwrap();
        let info = call(&mut ctx, "document_info", json!({})).unwrap();
        let tabs: Vec<&str> = info["tabs"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        for f in ["dx-image.png", "uip-table.csv", "uip-data.json", "uip-notes.txt", "uip-page.pdf"] {
            assert!(tabs.contains(&f), "{f} in {tabs:?}");
        }
        let ui = call(&mut ctx, "ui_state", json!({})).unwrap();
        assert_eq!(ui["active_tab"]["name"], "Part Studio 1", "{}", ui["active_tab"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A linked start (doc-linked): "uip Source" built beside it, its Part 1 in Assembly 1 at V1 (live2's "Part 1 <1>").
    #[test]
    fn a_linked_start_builds() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity");
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-linked-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("linked.noshape"), &starts["doc-linked"]).unwrap();
        assert!(dir.join("uip Source.noshape").exists());
        let list = call(&mut ctx, "assembly_list", json!({ "tab": "Assembly 1" })).unwrap();
        assert_eq!(list["instances"].as_array().map(Vec::len), Some(1), "{list}");
        assert_eq!(list["instances"][0]["name"], "Part 1 <1>", "{list}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Start drawing-linked: the drawing's only view is uip Source's Part 1 at V1 (another document's version); start
    /// block-drawing-v1: the drawing, then V1.
    #[test]
    fn the_linked_drawing_starts_build() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/ui-parity");
        let starts: Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/starts.json")).unwrap()).unwrap();
        let dir = std::env::temp_dir().join(format!("noshape-uip-linked-drawing-{}", std::process::id()));
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("drawing-linked.noshape"), &starts["drawing-linked"]).unwrap();
        let g = call(&mut ctx, "drawing_get", json!({ "drawing": "Part 1 Drawing 1" })).unwrap();
        let views = g["views"].as_array().cloned().unwrap_or_default();
        assert_eq!(views.len(), 1, "{g}");
        assert!(views[0].to_string().contains("V1"), "uip Source at V1: {}", views[0]);
        let mut ctx = Ctx::new();
        build_start(&mut ctx, &dir.join("block-drawing-v1.noshape"), &starts["block-drawing-v1"]).unwrap();
        let h = call(&mut ctx, "history_list", json!({})).unwrap();
        assert!(h.to_string().contains("\"V1\""), "{h}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
