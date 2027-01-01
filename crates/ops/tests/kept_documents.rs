//! Kept results against fresh ones over whole documents: what a reopening reads from the results folder is what a
//! regeneration makes, field by field, after every feature.

use noshape_kernel::{Shape, ShapeCodec, ShapeType};
use noshape_model::document::TabContent;
use noshape_model::regen::context::Context;
use noshape_model::regen::{RegenOptions, RegenResult, Regenerator, ResultStore, persist};
use noshape_ops::doc::OpenDoc;
use noshape_ops::session::Session;
use serde_json::Value;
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
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find_map(|(i, (v, w))| differs(&format!("{at}[{i}]"), v, w)),
        _ if a == b => None,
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
    let boxes = |s: &Shape| s.bounding_box(false).map(|b| [b.min, b.max].map(|p| p.to_array()).concat()).unwrap_or_default();
    let measures = |s: &Shape| [vec![s.area().unwrap_or(-1.0), s.volume().unwrap_or(-1.0)], boxes(s)].concat();
    let (x, y) = (measures(a), measures(b));
    let same = x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| (p - q).abs() <= 1e-9 * p.abs().max(1e-3));
    (!same).then(|| format!("{x:?} became {y:?}"))
}

/// A document's comparison: the differences, and how much was compared.
#[derive(Default)]
struct Compared {
    studios: usize,
    not_kept: Vec<String>,
    contexts: usize,
    shapes: HashSet<(u64, u64)>,
    problems: Vec<String>,
}

impl Compared {
    fn contexts(&mut self, at: &str, fresh: &Context, kept: &Context) {
        self.contexts += 1;
        let ((a, x), (b, y)) = (written(fresh), written(kept));
        self.problems.extend(differs(&format!("{at}: context"), &a, &b));
        if x.len() != y.len() {
            self.problems.push(format!("{at}: {} shapes became {}", x.len(), y.len()));
        }
        for (i, (a, b)) in x.iter().zip(&y).enumerate() {
            if self.shapes.insert((a.partner_hash(), b.partner_hash()))
                && let Some(d) = shape_differs(a, b)
            {
                self.problems.push(format!("{at}: shape {i}: {d}"));
            }
        }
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

fn compare(path: &Path, scratch: &Path) -> Compared {
    let mut c = Compared::default();
    let copy = scratch.join("document.noshape");
    std::fs::copy(path, &copy).unwrap();
    let session = match Session::open(&copy) {
        Ok(s) => s,
        Err(e) => {
            c.not_kept.push(format!("doesn't open: {e:?}"));
            return c;
        }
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

        let kept = run(&all);
        match kept.from_store {
            true => c.results(&at, &fresh, &kept),
            false => c.not_kept.push(format!("{at}: {} of {} features kept", fresh.fresh.len(), fresh.keys.len())),
        }
        for (i, (key, ctx, state)) in fresh.fresh.iter().enumerate() {
            match all.get(persist::context_key(*key)).and_then(|b| persist::decode_context(all.clone(), &b)) {
                Some(kept) => c.contexts(&format!("{at}: after feature {} ({:?})", i + 1, state.id), ctx, &kept),
                None => c.not_kept.push(format!("{at}: feature {} of {}", i + 1, fresh.keys.len())),
            }
        }
        // Gone on from the stored first half.
        if fresh.fresh.len() > 1 {
            let half = store("half");
            let first = RegenResult { fresh: fresh.fresh[..fresh.fresh.len() / 2].to_vec(), result_key: None, ..fresh.clone() };
            persist::keep_now(half.clone(), &first);
            c.results(&format!("{at}: from the middle on"), &fresh, &run(&half));
        }
    }
    c
}

/// NOSHAPE_KEPT_DOCS: a folder of documents (or one); NOSHAPE_KEPT_PART=i/n: every n-th of them from the i-th on.
#[test]
#[ignore = "T2: saved documents from outside the repo (other people's work)"]
fn kept_results_are_what_a_regeneration_makes() {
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
    let scratch = std::env::temp_dir().join(format!("noshape-kept-documents-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let (mut documents, mut problems) = (0, Vec::new());
    for path in paths.iter().skip(i).step_by(n) {
        let t = std::time::Instant::now();
        let c = compare(path, &scratch);
        documents += 1;
        let name = path.file_stem().unwrap().to_string_lossy();
        eprintln!("{name}: {} studios, {} contexts, {} shapes, {} differences, {:.0} s{}", c.studios, c.contexts, c.shapes.len(), c.problems.len(), t.elapsed().as_secs_f64(), if c.not_kept.is_empty() { "" } else { ", not kept:" });
        c.not_kept.iter().take(5).for_each(|m| eprintln!("  {m}"));
        problems.extend(c.problems.iter().map(|p| format!("{name}: {p}")));
    }
    let _ = std::fs::remove_dir_all(&scratch);
    assert!(documents > 0, "no documents in {}", docs.display());
    assert!(problems.is_empty(), "{} differences:\n{}", problems.len(), problems.join("\n"));
}
