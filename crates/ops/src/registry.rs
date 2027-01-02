//! The operation registry: every operation the agent API offers, with its
//! JSON input schema and handler. The CLI's subcommands and the MCP server's
//! tools are generated from this one list, so they can't drift.

use crate::Ctx;
use crate::error::OpError;
use serde_json::{Value, json};
use noshape_model::reference::{BodyId, Reference};

/// One input field of an operation.
#[derive(Clone, Debug)]
pub struct Field {
    pub name: &'static str,
    /// JSON schema of the value.
    pub schema: Value,
    pub required: bool,
    pub description: &'static str,
}

/// A rendered image returned by an operation (MCP image content).
pub struct Image {
    pub png: Vec<u8>,
}

/// What an operation returns: a JSON value, plus images.
pub struct OpOutput {
    pub value: Value,
    pub images: Vec<Image>,
}

impl From<Value> for OpOutput {
    fn from(value: Value) -> Self {
        OpOutput { value, images: Vec::new() }
    }
}

pub type Handler = fn(&mut Ctx, &Args) -> Result<OpOutput, OpError>;

/// An operation. `group` + `verb` give the CLI command (`noshape-cli
/// feature add`) and the MCP tool name (`feature_add`).
pub struct Op {
    pub group: &'static str,
    pub verb: &'static str,
    /// One line, imperative ("Add a feature to a Part Studio").
    pub summary: &'static str,
    /// What it does, units, expression syntax, what ids it takes and returns.
    pub description: &'static str,
    pub fields: Vec<Field>,
    /// Changes the document (one microversion, undoable like the UI's edit).
    pub mutates: bool,
    /// Deletes or overwrites data.
    pub destructive: bool,
    pub run: Handler,
}

impl Op {
    pub fn tool_name(&self) -> String {
        format!("{}_{}", self.group, self.verb.replace('-', "_"))
    }

    pub fn full_description(&self) -> String {
        let mut s = if self.description.is_empty() { self.summary.to_string() } else { format!("{}\n\n{}", self.summary, self.description) };
        let examples = crate::examples::of(&self.tool_name());
        if !examples.is_empty() {
            s.push_str("\n\nExamples (arguments; ids like \"edge:…\" come from the query and sketch tools):");
            for e in examples {
                s.push_str(&format!("\n  {e}"));
            }
        }
        s
    }

    pub fn input_schema(&self) -> Value {
        let mut props = serde_json::Map::new();
        for f in &self.fields {
            let mut s = f.schema.clone();
            if !f.description.is_empty()
                && let Some(o) = s.as_object_mut()
            {
                o.insert("description".into(), Value::String(f.description.into()));
            }
            props.insert(f.name.into(), s);
        }
        let required: Vec<&str> = self.fields.iter().filter(|f| f.required).map(|f| f.name).collect();
        json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
    }
}

/// Builder helpers for fields.
pub fn req(name: &'static str, schema: Value, description: &'static str) -> Field {
    Field { name, schema, required: true, description }
}
pub fn opt(name: &'static str, schema: Value, description: &'static str) -> Field {
    Field { name, schema, required: false, description }
}

/// The arguments of one call, with typed accessors that report which field
/// is wrong.
pub struct Args<'a> {
    pub op: &'a Op,
    pub value: &'a Value,
}

impl Args<'_> {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.value.get(name).filter(|v| !v.is_null())
    }
    pub fn str(&self, name: &str) -> Result<&str, OpError> {
        self.get(name).and_then(Value::as_str).ok_or_else(|| OpError::param(name, "required string"))
    }
    pub fn opt_str(&self, name: &str) -> Result<Option<&str>, OpError> {
        match self.get(name) {
            None => Ok(None),
            Some(v) => v.as_str().map(Some).ok_or_else(|| OpError::param(name, "must be a string")),
        }
    }
    pub fn f64(&self, name: &str) -> Result<f64, OpError> {
        self.get(name).and_then(Value::as_f64).ok_or_else(|| OpError::param(name, "required number"))
    }
    pub fn opt_f64(&self, name: &str) -> Result<Option<f64>, OpError> {
        match self.get(name) {
            None => Ok(None),
            Some(v) => v.as_f64().map(Some).ok_or_else(|| OpError::param(name, "must be a number")),
        }
    }
    pub fn opt_u64(&self, name: &str) -> Result<Option<u64>, OpError> {
        match self.get(name) {
            None => Ok(None),
            Some(v) => v.as_u64().map(Some).ok_or_else(|| OpError::param(name, "must be a non-negative integer")),
        }
    }
    pub fn bool_or(&self, name: &str, default: bool) -> Result<bool, OpError> {
        match self.get(name) {
            None => Ok(default),
            Some(v) => v.as_bool().ok_or_else(|| OpError::param(name, "must be true or false")),
        }
    }
    pub fn array(&self, name: &str) -> Result<&Vec<Value>, OpError> {
        self.get(name).and_then(Value::as_array).ok_or_else(|| OpError::param(name, "required array"))
    }
    pub fn opt_array(&self, name: &str) -> Result<Option<&Vec<Value>>, OpError> {
        match self.get(name) {
            None => Ok(None),
            Some(v) => v.as_array().map(Some).ok_or_else(|| OpError::param(name, "must be an array")),
        }
    }
    pub fn object(&self, name: &str) -> Result<Option<&serde_json::Map<String, Value>>, OpError> {
        match self.get(name) {
            None => Ok(None),
            Some(v) => v.as_object().map(Some).ok_or_else(|| OpError::param(name, "must be an object")),
        }
    }
}

static REGISTRY: std::sync::OnceLock<Vec<Op>> = std::sync::OnceLock::new();

/// Every operation, in a stable order (grouped).
/// The groups, in order of their first operation, each once.
pub fn groups() -> Vec<&'static str> {
    let mut g: Vec<&'static str> = Vec::new();
    for op in all() {
        if !g.contains(&op.group) {
            g.push(op.group);
        }
    }
    g
}

pub fn all() -> &'static [Op] {
    REGISTRY.get_or_init(crate::ops::all)
}

/// Tools close to an unknown name: the same group's ("variable_edit" ->
/// variable_set, variable_create...), else those with the same verb or
/// containing a word of it.
pub fn suggest(name: &str) -> Vec<String> {
    let all = all();
    let (group, verb) = name.split_once('_').unwrap_or((name, ""));
    let same_group: Vec<String> = all.iter().filter(|o| o.group == group).map(|o| o.tool_name()).collect();
    if !same_group.is_empty() {
        return same_group;
    }
    // Ranked by the name's words among the tool's own words, a rare word
    // weighing more ("mate_add": assembly_mate before feature_add).
    let words: Vec<&str> = name.split('_').filter(|w| w.len() > 2).collect();
    let tokens = |o: &Op| o.tool_name().split('_').map(str::to_string).collect::<Vec<_>>();
    let has = |o: &Op, w: &str| tokens(o).iter().any(|t| t == w || t.strip_suffix('s') == Some(w) || w.strip_suffix('s') == Some(t.as_str()));
    let weight = |w: &str| 1.0 / all.iter().filter(|o| has(o, w)).count().max(1) as f64;
    let mut scored: Vec<(f64, String)> = all
        .iter()
        .map(|o| (words.iter().filter(|w| has(o, w)).map(|w| weight(w)).sum::<f64>() + if !verb.is_empty() && o.verb == verb { 0.01 } else { 0.0 }, o.tool_name()))
        .filter(|(s, _)| *s > 0.0)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, n)| n).take(8).collect()
}

/// "unknown tool `x`" with what is close to it.
pub fn unknown_tool_message(name: &str) -> String {
    let near = suggest(name);
    if near.is_empty() {
        format!("unknown tool `{name}`; ops_list lists every tool")
    } else {
        format!("unknown tool `{name}`; did you mean: {}? (ops_list lists every tool)", near.join(", "))
    }
}

pub fn by_tool_name(name: &str) -> Option<&'static Op> {
    all().iter().find(|o| o.tool_name() == name)
}

pub fn by_command(group: &str, verb: &str) -> Option<&'static Op> {
    all().iter().find(|o| o.group == group && o.verb == verb)
}

/// (tool, the name agents give, the field it is.)
const ALIASES: [(&str, &str, &str); 2] = [("query_entities", "feature", "created_by"), ("render_image", "output", "file")];

/// (field, other names agents give it): an unknown argument's error names the field the tool has.
const SYNONYMS: &[(&str, &[&str])] = &[
    ("points", &["clicks", "click", "pts", "coords", "coordinates"]),
    ("picks", &["clicks", "points"]),
    ("constraint", &["type", "kind"]),
    ("kind", &["type", "constraint"]),
    ("type", &["kind", "feature_type"]),
    ("file", &["path", "filename", "output", "out"]),
    ("path", &["file", "filename"]),
    ("files", &["paths", "file", "path"]),
    ("entities", &["ids", "entity_ids", "items", "selection"]),
    ("sketch", &["sketch_id", "feature"]),
    ("value", &["expression", "expr"]),
    ("dimensions", &["dims"]),
];

fn synonym<'a>(given: &str, known: &[&'a str]) -> Option<&'a str> {
    known.iter().copied().find(|f| SYNONYMS.iter().any(|(to, from)| to == f && from.contains(&given)))
}

/// Validate the arguments against the schema's field list and run.
pub fn run(ctx: &mut Ctx, op: &'static Op, args: &Value) -> Result<OpOutput, OpError> {
    let empty = json!({});
    let args = if args.is_null() { &empty } else { args };
    let Some(obj) = args.as_object() else { return Err(OpError::invalid("arguments must be a JSON object")) };
    // One item for a list field under its singular name (`instance` for
    // `instances`, `part` for `parts`): what agents try first.
    let plural = |k: &str| -> Option<&'static str> {
        let f = op.fields.iter().find(|f| f.name.strip_suffix('s') == Some(k) && f.schema.get("type").and_then(Value::as_str) == Some("array"))?;
        (!op.fields.iter().any(|g| g.name == k)).then_some(f.name)
    };
    // Another name agents give a field (`feature` for query_entities' `created_by`), when the field itself isn't given.
    let alias = |k: &str| -> Option<&'static str> {
        let tool = op.tool_name();
        let &(_, _, to) = ALIASES.iter().find(|(t, from, _)| *t == tool && *from == k)?;
        (!obj.contains_key(to)).then_some(to)
    };
    let widened;
    let (args, obj) = if obj.keys().any(|k| alias(k).is_some() || plural(k).is_some_and(|p| !obj.contains_key(p))) {
        let mut o = obj.clone();
        for k in obj.keys() {
            if let Some(to) = alias(k)
                && let Some(v) = o.remove(k)
            {
                o.insert(to.to_string(), v);
            } else if let Some(p) = plural(k).filter(|p| !obj.contains_key(*p))
                && let Some(v) = o.remove(k)
            {
                o.insert(p.to_string(), Value::Array(vec![v]));
            }
        }
        widened = Value::Object(o);
        (&widened, widened.as_object().expect("object"))
    } else {
        (args, obj)
    };
    for k in obj.keys() {
        if !op.fields.iter().any(|f| f.name == k) {
            let known: Vec<&str> = op.fields.iter().map(|f| f.name).collect();
            let hint = Some(crate::error::did_you_mean(k, known.iter().copied())).filter(|h| !h.is_empty()).or_else(|| synonym(k, &known).map(|f| format!(" (did you mean `{f}`?)"))).unwrap_or_default();
            return Err(OpError::param(k, &format!("unknown argument{hint}; `{}` takes: {}", op.tool_name(), known.join(", "))));
        }
    }
    // A string field outside its listed values, when the op fails: the
    // options and the nearest (ops take some other spellings, e.g. a tab
    // kind's display name or a format's file extension).
    let off_list = || {
        op.fields.iter().find_map(|f| {
            let (options, given) = (f.schema.get("enum")?.as_array()?, obj.get(f.name)?.as_str()?);
            let names: Vec<&str> = options.iter().filter_map(Value::as_str).collect();
            let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
            (!names.is_empty() && !names.iter().any(|o| norm(o) == norm(given))).then(|| {
                let hint = crate::error::did_you_mean(given, names.iter().copied());
                OpError::param(f.name, &format!("`{given}` is not one of: {}{hint}", names.join(", ")))
            })
        })
    };
    for f in op.fields.iter().filter(|f| f.required) {
        if obj.get(f.name).is_none_or(Value::is_null) {
            return Err(OpError::param(f.name, &format!("required: {}", f.description)));
        }
    }
    // A list of the wrong length ([x, y] for [x, y, z]).
    for f in &op.fields {
        let Some(n) = obj.get(f.name).and_then(Value::as_array).map(Vec::len) else { continue };
        let bound = |k: &str| f.schema.get(k).and_then(Value::as_u64).map(|v| v as usize);
        let (lo, hi) = (bound("minItems"), bound("maxItems"));
        if lo.is_some_and(|lo| n < lo) || hi.is_some_and(|hi| n > hi) {
            let want = match (lo, hi) {
                (Some(lo), Some(hi)) if lo == hi => format!("{lo}"),
                (Some(lo), Some(hi)) => format!("{lo} to {hi}"),
                (Some(lo), None) => format!("at least {lo}"),
                (None, Some(hi)) => format!("at most {hi}"),
                (None, None) => unreachable!(),
            };
            return Err(OpError::param(f.name, &format!("{want} items, got {n} ({})", f.description)));
        }
    }
    // A path written from the home folder ("~/Documents/x.noshape") is the home folder's, in every op.
    let homed;
    let args = if has_home_path(args, false) {
        homed = with_home_paths(args.clone(), false);
        &homed
    } else {
        args
    };
    // Live mode: the document is open in the app; the call runs there.
    if let Some(r) = crate::live::forward(ctx, op, args) {
        return r;
    }
    ctx.sync_external()?;
    learn_ids(ctx, args);
    let edit = |ctx: &mut Ctx| {
        let (parts, others) = part_names(ctx, op, args).unwrap_or_default();
        // Window actions are the last call's (the app takes them after it).
        ctx.ui_requests.clear();
        crate::refs::with_part_names(parts, others, || (op.run)(ctx, &Args { op, value: args }))
    };
    crate::session::made_again_when_met(ctx, edit, |ctx| ctx.sync_external().map_err(Err))
        .map(|mut out| {
            tidy_numbers(&mut out.value);
            out
        })
        .map_err(|e| off_list().unwrap_or(e))
}

/// The groups whose ops take a Part Studio's parts.
const PART_GROUPS: &[&str] = &["feature", "part", "query", "analysis", "sheetmetal", "material", "render", "view"];

/// The parts of the Part Studio `args` work in, by name, when a string in them could be one (it is no reference id):
/// those of the result and, editing a feature, those before it (a Boolean's tools are gone after it).
/// Its planes, sketches and mate connectors by name too.
/// Parts by name, and planes, sketches and mate connectors by name.
type Names = (Vec<(String, BodyId)>, Vec<(String, Reference)>);

fn part_names(ctx: &mut Ctx, op: &Op, args: &Value) -> Option<Names> {
    const NOT_PARTS: &[&str] = &["doc", "tab", "feature", "features", "sketch", "sketches", "after", "name", "type", "folder", "description"];
    fn candidate(v: &Value) -> bool {
        match v {
            Value::String(s) => !s.trim().is_empty() && crate::refs::parse_str(s).is_none(),
            Value::Array(a) => a.iter().any(candidate),
            Value::Object(o) => o.iter().any(|(k, v)| !NOT_PARTS.contains(&k.as_str()) && !PATH_ARGS.contains(&k.as_str()) && candidate(v)),
            _ => false,
        }
    }
    if !PART_GROUPS.contains(&op.group) || !candidate(args) {
        return None;
    }
    let od = ctx.doc(args.get("doc").and_then(Value::as_str)).ok()?;
    let tab = od.tab_of_kind(args.get("tab").and_then(Value::as_str), "Part Studio", crate::doc::is_part_studio).ok()?;
    let regen = od.regenerate(tab, None).ok()?;
    let display = &regen.display;
    let mut parts: Vec<(String, BodyId)> = display.bodies.iter().map(|b| (b.name.clone(), b.id.clone())).collect();
    let mut others: Vec<(String, Reference)> = display.planes.iter().map(|p| (p.name.clone(), p.reference.clone())).collect();
    others.extend(display.sketches.iter().map(|s| (s.name.clone(), Reference::Sketch(s.feature))));
    others.extend(display.connectors.iter().map(|c| (c.name.clone(), c.reference.clone())));
    let ps = crate::doc::studio(od.doc(), tab).ok()?;
    let before = args.get("feature").and_then(Value::as_str).and_then(|f| crate::doc::find_feature(ps, f).ok()).and_then(|id| ps.features.iter().position(|f| f.id == id));
    if let Some(i) = before
        && let Ok(r) = od.regenerate_with(tab, None, |o| o.upto = Some(i))
    {
        for b in &r.display.bodies {
            if !parts.iter().any(|(_, id)| *id == b.id) {
                parts.push((b.name.clone(), b.id.clone()));
            }
        }
    }
    Some((parts, others))
}

/// Short face, edge and vertex ids another process handed out: learned from the document's stored references, its
/// Part Studios (the given tab first) and the instances named in `args`, until all are known. Ids still unknown fail
/// where they are parsed, naming the parameter.
fn learn_ids(ctx: &mut Ctx, args: &Value) {
    if crate::refs::unknown_short_ids(args).is_empty() {
        return;
    }
    let doc = args.get("doc").and_then(Value::as_str);
    let Ok(od) = ctx.doc(doc) else { return };
    if let Ok(v) = serde_json::to_value(od.doc()) {
        crate::refs::learn_names_in(&v);
    }
    let first = args.get("tab").and_then(Value::as_str).and_then(|t| od.tab_of_kind(Some(t), "Part Studio", crate::doc::is_part_studio).ok());
    let studios: Vec<_> = first.into_iter().chain(od.doc().tabs.iter().filter(|t| crate::doc::is_part_studio(&t.content)).map(|t| t.id).filter(|t| Some(*t) != first)).collect();
    for tab in studios {
        if crate::refs::unknown_short_ids(args).is_empty() {
            return;
        }
        let Ok(r) = od.regenerate(tab, None) else { continue };
        for b in &r.context.bodies {
            for n in &b.faces {
                crate::refs::to_id(&Reference::Face((**n).clone()));
            }
            for n in &b.edges {
                crate::refs::to_id(&Reference::Edge((**n).clone()));
            }
            for n in &b.vertices {
                crate::refs::to_id(&Reference::Vertex((**n).clone()));
            }
        }
    }
    // An assembly's instances (their own configurations): through assembly_entities.
    let mut instances = Vec::new();
    let mut walk = vec![args];
    while let Some(v) = walk.pop() {
        match v {
            Value::Object(o) => {
                if let Some(i) = o.get("instance").and_then(Value::as_str) {
                    instances.push(i.to_string());
                }
                walk.extend(o.values());
            }
            Value::Array(a) => walk.extend(a),
            _ => {}
        }
    }
    instances.dedup();
    let Some(op) = by_tool_name("assembly_entities") else { return };
    for instance in instances {
        for kind in ["faces", "edges", "vertices"] {
            if crate::refs::unknown_short_ids(args).is_empty() {
                return;
            }
            let mut a = json!({ "instance": instance, "kind": kind, "limit": 1_000_000 });
            for k in ["doc", "tab"] {
                if let Some(v) = args.get(k) {
                    a[k] = v.clone();
                }
            }
            let _ = (op.run)(ctx, &Args { op, value: &a });
        }
    }
}

/// The arguments that are file or folder paths, at any depth (`doc`, an export's `file`…).
const PATH_ARGS: &[&str] = &["doc", "document", "path", "paths", "file", "files", "folder", "dir", "csv", "template", "out", "output", "dest"];

/// `v` holds a path argument starting with `~` (`under`: `v` is a path argument's value).
fn has_home_path(v: &Value, under: bool) -> bool {
    match v {
        Value::String(s) => under && s.starts_with('~'),
        Value::Array(items) => items.iter().any(|i| has_home_path(i, under)),
        Value::Object(m) => m.iter().any(|(k, v)| has_home_path(v, PATH_ARGS.contains(&k.as_str()))),
        _ => false,
    }
}

/// `v` with its path arguments' leading `~` as the home folder (`noshape_scene::expand_home`).
fn with_home_paths(v: Value, under: bool) -> Value {
    match v {
        Value::String(s) if under => Value::String(noshape_scene::expand_home(&s).into_owned()),
        Value::Array(items) => Value::Array(items.into_iter().map(|i| with_home_paths(i, under)).collect()),
        Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| {
            let path = PATH_ARGS.contains(&k.as_str());
            (k, with_home_paths(v, path))
        }).collect()),
        v => v,
    }
}

/// Reply numbers without floating-point noise: 12 significant digits,
/// magnitudes below 1e-12 as 0, no -0 (3.3000000000000007 -> 3.3,
/// 1.4e-14 -> 0). No value an operation reports is that small.
pub fn tidy_numbers(v: &mut Value) {
    match v {
        Value::Number(n) if n.is_f64() => {
            let x = n.as_f64().unwrap_or(0.0);
            let y = if x.abs() < 1e-12 { 0.0 } else { format!("{x:.11e}").parse::<f64>().unwrap_or(x) + 0.0 };
            if let Some(m) = serde_json::Number::from_f64(y) {
                *n = m;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(tidy_numbers),
        Value::Object(m) => m.values_mut().for_each(tidy_numbers),
        _ => {}
    }
}
