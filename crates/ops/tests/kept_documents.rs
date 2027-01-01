//! Kept results against fresh ones over whole documents: what a reopening reads from the results folder is what a
//! regeneration makes, field by field, after every feature; and a result goes with what it was made from in other tabs.

use noshape_kernel::{Shape, ShapeCodec, ShapeType};
use noshape_model::document::TabContent;
use noshape_model::regen::context::Context;
use noshape_model::regen::{Fresh, RegenOptions, RegenResult, Regenerator, ResultStore, persist};
use noshape_ops::doc::OpenDoc;
use noshape_ops::session::Session;
use noshape_ops::{Ctx, registry};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A context's shapes, in the order it is written in.
#[derive(Default)]
struct Shapes(Vec<Shape>);

impl ShapeCodec for Shapes {
    fn put(&mut self, shape: &Shape) -> Result<u64, String> {
        self.0.push(shape.clone());
        Ok(0)
    }
    fn get(&mut self, _at: u64) -> Result<Shape, String> {
        Err("only written".into())
    }
}

fn written(ctx: &Context) -> (Value, Vec<Shape>) {
    let (json, codec) = noshape_kernel::with_shape_codec(Box::new(Shapes::default()), || serde_json::to_value(ctx));
    let any: Box<dyn std::any::Any> = codec;
    (json.unwrap(), any.downcast::<Shapes>().unwrap().0)
}

/// Where two values differ first.
fn differs(at: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().find_map(|(k, v)| y.get(k).map_or(Some(format!("{at}.{k} is missing")), |w| differs(&format!("{at}.{k}"), v, w)))
        }
        (Value::Array(x), Value::Array(y)) => {
            let first = x.iter().zip(y).enumerate().find_map(|(i, (v, w))| differs(&format!("{at}[{i}]"), v, w));
            match x.len() == y.len() {
                true => first,
                false => Some(format!("{at}: {} entries became {} ({})", x.len(), y.len(), first.unwrap_or_else(|| "the rest the same".into()))),
            }
        }
        _ if a == b => None,
        // (A moved sketch's place is read back as the same one, multiplied out in other steps.)
        (Value::Number(x), Value::Number(y)) if x.as_f64().zip(y.as_f64()).is_some_and(|(x, y)| (x - y).abs() <= 1e-12 * x.abs().max(1e-3)) => None,
        _ => {
            let short = |v: &Value| v.to_string().chars().take(160).collect::<String>();
            Some(format!("{at}: {} became {}", short(a), short(b)))
        }
    }
}

/// Counts, then measures to a billionth.
fn shape_differs(a: &Shape, b: &Shape) -> Option<String> {
    for kind in [ShapeType::Solid, ShapeType::Shell, ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
        if a.count(kind) != b.count(kind) {
            return Some(format!("{} of {kind:?} became {}", a.count(kind), b.count(kind)));
        }
    }
    // (A shape remembers its box from before a later feature loosened a face it shares: each is measured anew.)
    let boxes = |s: &Shape| Shape::compound(std::slice::from_ref(s)).bounding_box(false).map(|b| [b.min, b.max].map(|p| p.to_array()).concat()).unwrap_or_default();
    let measures = |s: &Shape| [vec![s.area().unwrap_or(-1.0), s.volume().unwrap_or(-1.0)], boxes(s)].concat();
    let (x, y) = (measures(a), measures(b));
    let same = x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| (p - q).abs() <= 1e-9 * p.abs().max(1e-3));
    (!same).then(|| format!("{x:?} became {y:?}; edge tolerance {:e} became {:e}; {}", a.max_edge_tolerance(), b.max_edge_tolerance(), text_differs(a, b)))
}

/// A shape's BREP text but for the first of the seven marks each of its parts carries, "free": whether something holds
/// the part already, which any later feature that shares it changes.
fn exact_text(s: &Shape) -> String {
    let text = String::from_utf8(s.to_brep_bytes().unwrap()).unwrap();
    let marks = |l: &str| l.len() == 7 && l.bytes().all(|c| matches!(c, b'0' | b'1'));
    text.lines().map(|l| if marks(l) { format!("-{}\n", &l[1..]) } else { format!("{l}\n") }).collect()
}

/// The first lines two shapes' BREP texts differ in.
fn text_differs(a: &Shape, b: &Shape) -> String {
    let text = |s: &Shape| exact_text(s).replace("-0 ", "0 ");
    let (x, y) = (text(a), text(b));
    let lines: Vec<_> = x.lines().zip(y.lines()).enumerate().filter(|(_, (v, w))| v != w).map(|(i, (v, w))| format!("line {i}: {v} became {w}")).collect();
    format!("{} lines of {} differ: {}", lines.len(), x.lines().count(), lines.iter().take(3).cloned().collect::<Vec<_>>().join("; "))
}

/// A document's comparison: the differences, and how much was compared.
#[derive(Default)]
struct Compared {
    /// Why the document doesn't open.
    unreadable: Option<String>,
    studios: usize,
    not_kept: Vec<String>,
    contexts: usize,
    shapes: HashSet<(u64, u64)>,
    problems: Vec<String>,
    /// What an edit there and back in one session changes just so.
    as_an_edit: Vec<String>,
    /// Compares to the last digit: what was only kept and read.
    exactly: bool,
}

impl Compared {
    fn contexts(&mut self, at: &str, fresh: &Context, kept: &Context) {
        self.contexts += 1;
        let ((a, x), (b, y)) = (written(fresh), written(kept));
        self.problems.extend(differs(&format!("{at}: context"), &a, &b));
        if self.exactly && a != b {
            self.problems.push(format!("{at}: context: last digits"));
        }
        if x.len() != y.len() {
            self.problems.push(format!("{at}: {} shapes became {}", x.len(), y.len()));
        }
        for (i, (a, b)) in x.iter().zip(&y).enumerate() {
            self.shapes(&format!("{at}: shape {i}"), a, b);
        }
    }

    /// (A compound is made anew in every context, of members that stay: each member is measured once.)
    fn shapes(&mut self, at: &str, fresh: &Shape, kept: &Shape) {
        // (Copies share what is measured, not where they stand.)
        let apart = fresh.location().iter().zip(kept.location()).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        let near = if self.exactly { 0.0 } else { 1e-12 };
        if apart > near || fresh.orientation() != kept.orientation() {
            self.problems.push(format!("{at}: stands {apart:e} away, {:?} became {:?}", fresh.orientation(), kept.orientation()));
        }
        if !self.shapes.insert((fresh.partner_hash(), kept.partner_hash())) {
            return;
        }
        let (x, y) = match [fresh, kept].map(Shape::shape_type) {
            [ShapeType::Compound, ShapeType::Compound] => (fresh.children(), kept.children()),
            _ => {
                let text = |s: &Shape| exact_text(&s.unlocated().unwrap());
                let digits = (self.exactly && text(fresh) != text(kept)).then(|| format!("digits: {}", text_differs(fresh, kept)));
                return self.problems.extend(shape_differs(fresh, kept).or(digits).map(|d| format!("{at}: {d}")));
            }
        };
        if x.len() != y.len() {
            self.problems.push(format!("{at}: {} members became {}", x.len(), y.len()));
        }
        x.iter().zip(&y).for_each(|(a, b)| self.shapes(at, a, b));
    }

    fn results(&mut self, at: &str, fresh: &RegenResult, kept: &RegenResult) {
        self.contexts(at, &fresh.context, &kept.context);
        let states = |r: &RegenResult| {
            let mut states = r.display.features.clone();
            states.iter_mut().for_each(|s| s.time_ms = 0.0);
            serde_json::to_value(states).unwrap()
        };
        self.problems.extend(differs(&format!("{at}: states"), &states(fresh), &states(kept)));
        let shown = |r: &RegenResult| r.display.bodies.iter().map(|b| format!("{:?} {}", b.id, b.name)).collect::<Vec<_>>();
        if shown(fresh) != shown(kept) {
            self.problems.push(format!("{at}: shown bodies {:?} became {:?}", shown(fresh), shown(kept)));
        }
        if fresh.said != kept.said {
            self.problems.push(format!("{at}: said {:?} became {:?}", fresh.said, kept.said));
        }
    }
}

fn open_copy(path: &Path, scratch: &Path) -> Result<Session, String> {
    let copy = scratch.join("document.noshape");
    for end in ["", "-wal", "-shm"] {
        let with = |p: &Path| PathBuf::from(format!("{}{end}", p.display()));
        let _ = std::fs::remove_file(with(&copy));
        if end != "-shm" && with(path).exists() {
            std::fs::write(with(&copy), std::fs::read(with(path)).unwrap()).unwrap();
        }
    }
    Session::open(&copy).map_err(|e| format!("{e:?}"))
}

fn compare(path: &Path, scratch: &Path) -> Compared {
    let mut c = Compared::default();
    let session = match open_copy(path, scratch) {
        Ok(s) => s,
        Err(e) => return Compared { unreadable: Some(e), ..c },
    };
    let open = OpenDoc::new(session);
    let units = open.doc().settings.units;
    for tab in open.doc().ordered_tabs() {
        let TabContent::PartStudio(ps) = &tab.content else { continue };
        c.studios += 1;
        let (at, dir) = (tab.name.clone(), scratch.join("results"));
        let config = open.current_config(tab.id).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let store = |name: &str| Arc::new(persist::DirStore::new(dir.join(name), "a", 8 << 30)) as Arc<dyn ResultStore>;
        let run = |store: &Arc<dyn ResultStore>| {
            let opts = RegenOptions { store: Some(store.clone()), ..open.regen_options(tab.id) };
            Regenerator::new().regenerate(ps, &config, &units, &opts)
        };
        let all = store("all");
        let fresh = run(&all);
        persist::keep_now(all.clone(), &fresh);

        c.exactly = true;
        let kept = run(&all);
        match kept.from_store {
            true => c.results(&at, &fresh, &kept),
            false => {
                if fresh.result_key.is_some_and(|k| all.get(k).is_some()) {
                    c.problems.push(format!("{at}: the whole result was kept and not used"));
                }
                let why = if !ps.contexts.is_empty() { "edited in an assembly's context" } else if fresh.result_key.is_none() { "a feature ran out of time" } else { "NOT FOUND" };
                c.not_kept.push(format!("{at}: {} of {} features kept, not the whole: {why}", fresh.fresh.len(), fresh.keys.len()));
            }
        }
        for (i, Fresh { key, ctx, state, .. }) in fresh.fresh.iter().enumerate() {
            let kept = all.get(persist::feature_key(*key)).map(|b| persist::decode_feature_state(&b).map(|l| format!("{:?}", l.state)));
            if kept.is_some_and(|k| k != Some(format!("{state:?}"))) {
                c.problems.push(format!("{at}: feature {}'s state ({:?}) doesn't read back as it was", i + 1, state.id));
            }
            match all.get(persist::context_key(*key)).and_then(|b| persist::decode_context(all.clone(), &b)) {
                Some(kept) => c.contexts(&format!("{at}: after feature {} ({:?})", i + 1, state.id), ctx, &kept),
                None => c.not_kept.push(format!("{at}: feature {} of {}", i + 1, fresh.keys.len())),
            }
        }
        c.exactly = false;
        // Gone on from the stored first half, its last context and every second one before it missing.
        if fresh.fresh.len() > 1 {
            let half = store("half");
            let first = RegenResult { fresh: fresh.fresh[..fresh.fresh.len() / 2].to_vec(), result_key: None, ..fresh.clone() };
            persist::keep_now(half.clone(), &first);
            for f in first.fresh.iter().rev().step_by(2) {
                let _ = std::fs::remove_file(dir.join("half").join(format!("{:032x}-a.result", persist::context_key(f.key))));
            }
            let (before, going) = (c.problems.len(), run(&half));
            c.results(&format!("{at}: from the middle on"), &fresh, &going);
            // (A later feature loosens the shapes it shares with those before it: what goes on from them again, as after
            // an edit in one session, may come out some digits apart.)
            if c.problems.len() > before {
                let opts = RegenOptions { store: None, ..open.regen_options(tab.id) };
                let mut session = Regenerator::new();
                let mut edited = ps.clone();
                edited.features.iter_mut().filter(|f| f.id == going.evaluated[0]).for_each(|f| f.suppressed = true);
                let [_, _, back] = [ps, &edited, ps].map(|ps| session.regenerate(ps, &config, &units, &opts));
                let mut edit = Compared::default();
                edit.results(&format!("{at}: from the middle on, against an edit there and back"), &back, &going);
                if edit.problems.is_empty() {
                    c.as_an_edit.extend(c.problems.drain(before..));
                }
                c.problems.extend(edit.problems);
            }
            if c.problems.len() > before {
                let mut each = Compared::default();
                for f in &going.fresh {
                    let Some(i) = fresh.fresh.iter().position(|g| g.key == f.key) else { continue };
                    each.contexts(&format!("{at}: from the middle on, first after feature {} ({})", i + 1, ps.features[i].type_id), &fresh.fresh[i].ctx, &f.ctx);
                    if !each.problems.is_empty() {
                        break;
                    }
                }
                c.problems.splice(before..before, each.problems.into_iter().take(2));
            }
        }
    }
    c
}

/// Each studio opened ten times in a row, a feature further down renamed in each (it and all after it are made again, from
/// what the opening before kept), against a regeneration of where that ends.
fn ten_openings(path: &Path, scratch: &Path) -> Compared {
    let mut c = Compared::default();
    let session = match open_copy(path, scratch) {
        Ok(s) => s,
        Err(e) => return Compared { unreadable: Some(e), ..c },
    };
    let open = OpenDoc::new(session);
    let units = open.doc().settings.units;
    for tab in open.doc().ordered_tabs() {
        let TabContent::PartStudio(ps) = &tab.content else { continue };
        if ps.features.is_empty() {
            continue;
        }
        c.studios += 1;
        let config = open.current_config(tab.id).unwrap();
        let dir = scratch.join("results");
        let _ = std::fs::remove_dir_all(&dir);
        let store = Arc::new(persist::DirStore::new(dir, "a", 8 << 30)) as Arc<dyn ResultStore>;
        let run = |session: &mut Regenerator, ps: &_, store: Option<&Arc<dyn ResultStore>>| {
            let opts = RegenOptions { store: store.cloned(), ..open.regen_options(tab.id) };
            let r = session.regenerate(ps, &config, &units, &opts);
            if let Some(store) = store {
                persist::keep_now(store.clone(), &r);
            }
            r
        };
        let mut edited = vec![ps.clone()];
        for i in 0..10 {
            let mut next = edited[i].clone();
            let at = i * next.features.len() / 10;
            next.features[at].name += " again";
            edited.push(next);
        }
        run(&mut Regenerator::new(), ps, Some(&store));
        for two in edited.windows(2) {
            let mut session = Regenerator::new();
            two.iter().for_each(|ps| drop(run(&mut session, ps, Some(&store))));
        }
        let kept = run(&mut Regenerator::new(), &edited[10], Some(&store));
        if !kept.from_store {
            c.not_kept.push(tab.name.clone());
        }
        c.results(&format!("{}: after ten openings", tab.name), &run(&mut Regenerator::new(), &edited[10], None), &kept);
        if !c.problems.is_empty() {
            let (mut session, mut edit) = (Regenerator::new(), Compared::default());
            let last = edited.iter().map(|ps| run(&mut session, ps, None)).last().unwrap();
            edit.results(&format!("{}: after ten openings, against ten edits in one session", tab.name), &last, &kept);
            if edit.problems.is_empty() {
                c.as_an_edit.append(&mut c.problems);
            }
            c.problems.extend(edit.problems);
        }
    }
    c
}

#[test]
#[ignore = "T2: saved documents from outside the repo (other people's work)"]
fn kept_results_are_what_a_regeneration_makes() {
    over_the_documents("one", compare);
}

#[test]
#[ignore = "T2: saved documents from outside the repo (other people's work)"]
fn ten_openings_in_a_row_end_where_a_regeneration_does() {
    over_the_documents("ten", ten_openings);
}

/// NOSHAPE_KEPT_DOCS: a folder of documents (or one); NOSHAPE_KEPT_PART=i/n: every n-th of them from the i-th on.
fn over_the_documents(name: &str, compare: fn(&Path, &Path) -> Compared) {
    let Some(docs) = std::env::var_os("NOSHAPE_KEPT_DOCS").map(PathBuf::from) else {
        eprintln!("skipped: no NOSHAPE_KEPT_DOCS");
        return;
    };
    let mut paths: Vec<_> = match docs.is_dir() {
        true => std::fs::read_dir(&docs).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "noshape")).collect(),
        false => vec![docs.clone()],
    };
    paths.sort();
    let part = std::env::var("NOSHAPE_KEPT_PART").unwrap_or_else(|_| "0/1".into());
    let (i, n) = part.split_once('/').map(|(i, n)| (i.parse().unwrap(), n.parse().unwrap())).unwrap();
    let scratch = std::env::temp_dir().join(format!("noshape-kept-documents-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let (mut documents, mut problems, mut unreadable) = (0, Vec::new(), Vec::new());
    for path in paths.iter().skip(i).step_by(n) {
        let t = std::time::Instant::now();
        let c = compare(path, &scratch);
        documents += 1;
        let name = path.file_stem().unwrap().to_string_lossy();
        eprintln!("{name}: {} studios, {} contexts, {} shapes, {} differences, {:.0} s{}", c.studios, c.contexts, c.shapes.len(), c.problems.len(), t.elapsed().as_secs_f64(), if c.not_kept.is_empty() { "" } else { ", not kept:" });
        c.not_kept.iter().take(5).for_each(|m| eprintln!("  {m}"));
        c.as_an_edit.iter().take(2).for_each(|p| eprintln!("  as after an edit: {}", p.chars().take(300).collect::<String>()));
        unreadable.extend(c.unreadable.iter().map(|e| format!("{name}: {e}")));
        c.problems.iter().take(5).for_each(|p| eprintln!("  DIFFERS {}", p.chars().take(600).collect::<String>()));
        problems.extend(c.problems.iter().map(|p| format!("{name}: {p}")));
    }
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(documents > 0, "no documents in {}", docs.display());
    assert!(unreadable.is_empty(), "{} documents don't open:\n{}", unreadable.len(), unreadable.join("\n"));
    assert!(problems.is_empty(), "{} differences:\n{}", problems.len(), problems.join("\n"));
}

fn call(ctx: &mut Ctx, tool: &str, args: Value) -> Value {
    registry::run(ctx, registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool} failed: {}", e.to_json())).value
}

/// A document whose "Part Studio 1" holds a 10 x 10 mm block as thick as its input "thickness" (3 mm), a form by its
/// Form tag, and an empty Part Studio "Made from it". The source's tab id, and the id of its sketch's 10 mm width.
fn source_studio(ctx: &mut Ctx, name: &str) -> (String, Value) {
    let path = std::env::temp_dir().join(format!("noshape-kept-{name}-{}.noshape", std::process::id()));
    let _ = std::fs::remove_file(&path);
    call(ctx, "document_create", json!({ "path": path }));
    call(ctx, "config_add_input", json!({ "kind": "variable", "name": "thickness", "value": "3 mm" }));
    call(ctx, "sketch_create", json!({ "plane": "plane:top" }));
    let drawn = call(ctx, "sketch_draw", json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [10, 10]] }));
    let bottom = drawn["created"].as_array().unwrap().iter().find(|e| e["type"] == "line" && e["start"][1] == e["end"][1]).unwrap()["id"].clone();
    let width = call(ctx, "sketch_dimension", json!({ "sketch": "Sketch 1", "entities": [bottom], "value": "10 mm" }))["dimension"].clone();
    let region = call(ctx, "sketch_get", json!({ "sketch": "Sketch 1" }))["regions"][0]["id"].clone();
    call(ctx, "feature_add", json!({ "type": "extrude", "params": { "entities": [region], "depth": "#thickness" } }));
    let part = call(ctx, "query_parts", json!({}))["parts"][0]["id"].clone();
    call(ctx, "feature_add", json!({ "type": "tag", "params": { "tagPurpose": "FORM", "positivePart": [part] } }));
    let info = call(ctx, "document_info", json!({}));
    let source = info["tabs"].as_array().unwrap().iter().find(|t| t["name"] == "Part Studio 1").unwrap()["id"].as_str().unwrap().to_string();
    call(ctx, "tab_create", json!({ "kind": "Part Studio", "name": MADE }));
    (source, width)
}

const MADE: &str = "Made from it";

/// The volume of `MADE`'s parts (mm³), regenerated by `session` with what `store` holds; they are kept there.
fn volume(ctx: &mut Ctx, session: &mut Regenerator, store: Option<&Arc<dyn ResultStore>>) -> f64 {
    let open = ctx.doc(None).unwrap();
    let tab = open.doc().ordered_tabs().into_iter().find(|t| t.name == MADE).unwrap();
    let TabContent::PartStudio(ps) = &tab.content else { unreachable!() };
    let opts = RegenOptions { store: store.cloned(), ..open.regen_options(tab.id) };
    let r = session.regenerate(ps, &open.current_config(tab.id).unwrap(), &open.doc().settings.units, &opts);
    let failed: Vec<_> = r.display.features.iter().filter(|f| f.message.is_some()).map(|f| (&f.status, &f.message)).collect();
    assert!(failed.is_empty(), "{failed:?}");
    if let Some(store) = store {
        persist::keep_now(store.clone(), &r);
    }
    r.context.bodies.iter().map(|b| b.shape.volume().unwrap() * 1e9).sum()
}

/// `MADE` follows `edit` of its source from `before` to `after` (mm³): in the session that showed it before, and in one
/// that finds its results kept before the edit.
fn follows(ctx: &mut Ctx, before: f64, after: f64, edit: impl FnOnce(&mut Ctx)) {
    let dir = std::env::temp_dir().join(format!("noshape-kept-{}-{}", std::thread::current().name().unwrap().replace("::", "-"), std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store: Arc<dyn ResultStore> = Arc::new(persist::DirStore::new(&dir, "a", 1 << 30));
    let close = |v: f64, to: f64, when: &str| assert!((v - to).abs() < 1e-3, "{when}: {v}, not {to}");
    let mut session = Regenerator::new();
    close(volume(ctx, &mut session, None), before, "before the edit");
    close(volume(ctx, &mut Regenerator::new(), Some(&store)), before, "kept");
    edit(ctx);
    close(volume(ctx, &mut session, None), after, "after the edit, in the same session");
    close(volume(ctx, &mut Regenerator::new(), Some(&store)), after, "after the edit, from the kept results");
    let _ = std::fs::remove_dir_all(&dir);
}

fn twice_as_thick(ctx: &mut Ctx) {
    call(ctx, "feature_edit", json!({ "tab": "Part Studio 1", "feature": "Extrude 1", "params": { "depth": "#thickness * 2" } }));
}

/// The type of the one feature of a new Feature Studio.
fn custom_feature(ctx: &mut Ctx, imports: &str, precondition: &str, body: &str) -> Value {
    call(ctx, "tab_create", json!({ "kind": "featurestudio" }));
    let source = format!(
        r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");
{imports}
annotation {{ "Feature Type Name" : "From a studio" }}
export const fromAStudio = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {{
        {precondition}
    }}
    {{
        {body}
    }});
"#
    );
    call(ctx, "featurestudio_edit", json!({ "source": source }));
    call(ctx, "featurestudio_commit", json!({}))["feature_types"][0]["type"].clone()
}

#[test]
fn a_custom_feature_follows_the_part_studio_it_is_given() {
    let mut ctx = Ctx::new();
    let (source, _) = source_studio(&mut ctx, "custom-parameter");
    let ty = custom_feature(
        &mut ctx,
        "import(path : \"onshape/std/instantiator.fs\", version : \"3095.0\");",
        "annotation { \"Name\" : \"Studio\" }\n        definition.studio is PartStudioData;",
        "const instantiator = newInstantiator(id + \"parts\");\n        addInstance(instantiator, definition.studio, {});\n        instantiate(context, instantiator);",
    );
    call(&mut ctx, "feature_add", json!({ "tab": MADE, "type": ty, "params": { "studio": source } }));
    follows(&mut ctx, 300.0, 600.0, twice_as_thick);
}

/// The Part Studio is named in the Feature Studio only, so neither the feature nor its studio's source changes.
#[test]
fn a_custom_feature_follows_the_part_studio_its_feature_studio_imports() {
    let mut ctx = Ctx::new();
    let (source, _) = source_studio(&mut ctx, "custom-import");
    let ty = custom_feature(
        &mut ctx,
        &format!("Block::import(path : \"{source}\", version : \"0\");"),
        "",
        "const parts = qBodyType(qEverything(EntityType.BODY), BodyType.SOLID);
        const height = evVolume(Block::build({}), { \"entities\" : parts }) / (10 * millimeter) ^ 2;
        fCuboid(context, id + \"box\", { \"corner1\" : vector(0, 0, 0) * millimeter, \"corner2\" : vector(1 * millimeter, 1 * millimeter, height) });",
    );
    call(&mut ctx, "feature_add", json!({ "tab": MADE, "type": ty, "params": {} }));
    follows(&mut ctx, 3.0, 6.0, twice_as_thick);
}

/// (A sketch's only dimension scales all of it: 10 x 10 mm becomes 20 x 20.)
#[test]
fn a_frame_follows_its_profiles_part_studio() {
    let mut ctx = Ctx::new();
    let (source, width) = source_studio(&mut ctx, "frame");
    let profile = call(&mut ctx, "sketch_get", json!({ "tab": "Part Studio 1", "sketch": "Sketch 1" }))["sketch"].as_str().unwrap().to_string();
    call(&mut ctx, "sketch_create", json!({ "tab": MADE, "plane": "plane:top" }));
    let drawn = call(&mut ctx, "sketch_draw", json!({ "tab": MADE, "sketch": "Sketch 1", "tool": "line", "points": [[0, 0], [200, 0]] }));
    let line = drawn["created"].as_array().unwrap().iter().find(|e| e["type"] == "line").unwrap()["id"].clone();
    let params = json!({ "profileSketch": format!("{source}#{profile}.{}", u32::MAX), "selections": [line] });
    call(&mut ctx, "feature_add", json!({ "tab": MADE, "type": "frame", "params": params }));
    follows(&mut ctx, 100.0 * 200.0, 400.0 * 200.0, |ctx| {
        call(ctx, "sketch_set_dimension", json!({ "tab": "Part Studio 1", "sketch": "Sketch 1", "dimension": width, "value": "20 mm" }));
    });
}

/// A 60 x 40 mm sheet, 1 mm thick, with the source's block formed on it (as thick as the sheet: a form's
/// `thickness` is its sheet's).
#[test]
fn a_form_follows_its_part_studio() {
    let mut ctx = Ctx::new();
    let (source, _) = source_studio(&mut ctx, "form");
    call(&mut ctx, "sketch_create", json!({ "tab": MADE, "plane": "plane:top" }));
    let drawn = call(&mut ctx, "sketch_draw", json!({ "tab": MADE, "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [60, 40]] }));
    let sheet = json!({ "process": "THICKEN", "regions": [drawn["regions"][0]["id"]], "thickness": "1 mm", "radius": "1 mm" });
    call(&mut ctx, "feature_add", json!({ "tab": MADE, "type": "sheetMetalStart", "params": sheet }));
    let top = call(&mut ctx, "query_entities", json!({ "tab": MADE, "kind": "faces", "normal": [0, 0, 1], "limit": 1 }))["faces"][0]["id"].clone();
    call(&mut ctx, "sketch_create", json!({ "tab": MADE, "plane": top }));
    let drawn = call(&mut ctx, "sketch_draw", json!({ "tab": MADE, "sketch": "Sketch 2", "tool": "point", "points": [[30, 20, 1]] }));
    let at: Vec<_> = drawn["created"].as_array().unwrap().iter().filter(|e| e["type"] == "point").map(|e| e["id"].clone()).collect();
    call(&mut ctx, "feature_add", json!({ "tab": MADE, "type": "sheetMetalFormed", "params": { "formPartStudio": source, "locations": at, "targetFaces": [top] } }));
    follows(&mut ctx, 2400.0 + 100.0, 2400.0 + 200.0, twice_as_thick);

    // (In an assembly, whose Part Studios are regenerated by it.)
    let part = call(&mut ctx, "query_parts", json!({ "tab": MADE }))["parts"][0]["id"].clone();
    let i = call(&mut ctx, "assembly_insert", json!({ "source": MADE, "part": part }))["instance"].clone();
    let in_assembly = |ctx: &mut Ctx, v: f64| {
        let m = call(ctx, "assembly_mass_properties", json!({ "instances": [i] }));
        assert!((m["volume"].as_f64().unwrap() - v).abs() < 1e-3, "{v}: {m}");
    };
    in_assembly(&mut ctx, 2600.0);
    call(&mut ctx, "feature_edit", json!({ "tab": "Part Studio 1", "feature": "Extrude 1", "params": { "depth": "#thickness * 3" } }));
    in_assembly(&mut ctx, 2700.0);
}
