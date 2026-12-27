//! Boolean corpus replay (docs/BOOLEAN-SPEEDUP.md phase 0): every recorded
//! case (`noshape_kernel::bool_corpus`) run again through the current code and
//! compared with what was recorded: validity, counts, volume (1e-9 relative)
//! and the history. Prints each case's time against the recorded one and the
//! totals by size (faces of the objects).
//!
//! Record: `NOSHAPE_RECORD_BOOLEANS=/root/core-scratch/bool-corpus <any regeneration>`.
//! Replay: `NOSHAPE_BOOL_CORPUS=<dir> cargo test --release -p noshape-kernel --test all bool_replay::bool_corpus_replay -- --ignored --nocapture`
//! (NOSHAPE_BOOL_<NAME>=0 switches a fast path off; NOSHAPE_BOOL_REBASE=1 takes
//! this run's results as the expected ones, before a change is measured).

use noshape_kernel::bool_corpus::{cases, load, Summary};
use noshape_kernel::*;
use std::path::Path;

/// (cases, mismatches, report).
fn replay(dir: &Path, only_faces_below: Option<usize>) -> (usize, Vec<String>, String) {
    let _ = set_working_scale(1000.0);
    let names = cases(dir);
    // Cases OCCT itself doesn't reproduce from run to run (`<dir>/unstable`,
    // one name a line): reported, not failed.
    let unstable: Vec<String> = std::fs::read_to_string(dir.join("unstable")).map(|t| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default();
    // Results looked into and found right where OCCT's recorded one isn't, or is as right (one a line as `line` below,
    // then why); "<name> refused": OCCT's is wrong and ours declines.
    let judged = include_str!("data/bool-corpus-judged.txt");
    let is_judged = |line: &str| judged.lines().any(|l| l.strip_prefix(line).is_some_and(|r| r.is_empty() || r.starts_with(' ')));
    let mut bad = Vec::new();
    let mut report = String::new();
    // (bucket, recorded ms, now ms, cases)
    let mut buckets = [("<50 input faces", 0.0, 0.0, 0usize), ("50-1000", 0.0, 0.0, 0), (">1000", 0.0, 0.0, 0)];
    let mut n = 0;
    for name in &names {
        let Some(c) = load(dir, name) else {
            bad.push(format!("{name}: can't be loaded"));
            continue;
        };
        // Size: the faces of every input (a pattern's 1000 tools are a big case).
        let faces: usize = c.objects.iter().chain(&c.tools).map(|x| x.count(ShapeType::Face)).sum();
        if only_faces_below.is_some_and(|m| faces >= m) {
            continue;
        }
        n += 1;
        let t = std::time::Instant::now();
        // (A Shell's own Boolean of its slabs, one of them all: not op_boolean's tree of fuses.)
        set_boolean_no_tree(c.path.starts_with("direct"));
        let r = boolean(c.op, &c.objects, &c.tools, &c.opts);
        set_boolean_no_tree(false);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let path = last_boolean_path();
        // (Where OCCT built it: why noshape's Boolean declined.)
        let path = if path.contains("rust") { path } else { format!("{path} ({})", noshape_kernel::last_rust_decline()) };
        match r {
            Ok(r) if std::env::var_os("NOSHAPE_BOOL_REBASE").is_some() => {
                let _ = noshape_kernel::bool_corpus::rebase(dir, name, &Summary::of(&r));
            }
            Ok(r) => {
                let s = Summary::of(&r);
                let line = format!("{name} {} {} {} {:.6e} {:016x} {}", s.faces, s.edges, s.vertices, s.volume, s.history, s.valid);
                let d = s.differences(&c.summary);
                if !d.is_empty() && is_judged(&line) {
                    report += &format!("{name}: differs (judged right): {}\n", d.join(", "));
                } else if !d.is_empty() && unstable.contains(name) {
                    report += &format!("{name}: differs (listed unstable): {}\n", d.join(", "));
                } else if d == ["valid false (was true)"] && !c.objects.iter().chain(&c.tools).all(|x| x.is_valid()) {
                    // (BREP text's 15 digits: a vertex 1e-17 m past its tolerance.)
                    report += &format!("{name}: invalid as its inputs are when read back\n");
                } else if !d.is_empty() {
                    bad.push(format!("{name} ({:?}, {} tools, path {path}, was {}): {}; now {line}", c.op, c.tools.len(), c.path, d.join(", ")));
                }
            }
            Err(e) if is_judged(&format!("{name} refused")) => report += &format!("{name}: refused, rightly: {e}\n"),
            Err(e) => bad.push(format!("{name}: failed: {e}")),
        }
        let b = if faces < 50 { 0 } else if faces <= 1000 { 1 } else { 2 };
        buckets[b].1 += c.ms;
        buckets[b].2 += ms;
        buckets[b].3 += 1;
        report += &format!("{name} {:?} faces {faces} tools {}: {:.1} ms (recorded {:.1}, {:.2}x) {path}\n", c.op, c.tools.len(), ms, c.ms, c.ms / ms.max(1e-6));
    }
    for (what, was, now, k) in buckets {
        report += &format!("{what}: {k} cases, {now:.0} ms (recorded {was:.0} ms, {:.2}x)\n", was / now.max(1e-6));
    }
    (n, bad, report)
}

/// The whole corpus (outside the repo).
#[test]
#[ignore = "T2: the Boolean corpus (~/agents/bool-corpora/bool-corpus on the vibe hosts, NOSHAPE_BOOL_CORPUS)"]
fn bool_corpus_replay() {
    let dir = std::env::var("NOSHAPE_BOOL_CORPUS").unwrap_or_else(|_| format!("{}/agents/bool-corpora/bool-corpus", std::env::var("HOME").unwrap_or_default()));
    // NOSHAPE_BOOL_MAX_FACES=n: only the cases with fewer input faces.
    let max = std::env::var("NOSHAPE_BOOL_MAX_FACES").ok().and_then(|v| v.parse().ok());
    let (n, bad, report) = replay(Path::new(&dir), max);
    eprintln!("{report}");
    assert!(n > 0, "no cases in {dir}");
    assert!(bad.is_empty(), "{} of {n} cases differ:\n{}", bad.len(), bad.join("\n"));
}

/// The small cases kept in the repo (tests/data/bool): every path, ~30 cases.
#[test]
fn bool_corpus_small_cases() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/bool");
    let (n, bad, report) = replay(&dir, None);
    eprintln!("{report}");
    assert!(n >= 20, "{n} cases in {}", dir.display());
    assert!(bad.is_empty(), "{} of {n} cases differ:\n{}", bad.len(), bad.join("\n"));
}

/// The same result serial and in parallel (docs/BOOLEAN-SPEEDUP.md rule 2):
/// a fuse of 8 tools (OCCT intersects their pairs in parallel), its faces in
/// the same order with the same history.
#[test]
fn parallel_booleans_give_the_same_result() {
    let _ = set_working_scale(1000.0);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/bool-determinism");
    let c = load(&dir, "a7a3cae1df220044").expect("the case");
    let run = |parallel: bool| {
        set_parallel_booleans(Some(parallel));
        let r = boolean(c.op, &c.objects, &c.tools, &c.opts);
        set_parallel_booleans(None);
        let r = r.unwrap();
        let order: Vec<(i64, i64, i64, i64)> = r
            .shape
            .faces()
            .iter()
            .map(|f| {
                let p = f.centroid().unwrap() * 1e9;
                (p.x.round() as i64, p.y.round() as i64, p.z.round() as i64, (f.area().unwrap() * 1e15).round() as i64)
            })
            .collect();
        (order, Summary::of(&r))
    };
    let serial = run(false);
    for _ in 0..3 {
        assert_eq!(run(true), serial, "parallel differs from serial");
    }
}

/// A cut dumped by a regeneration: `NOSHAPE_CUT_CASE=<dir>/<n>` reads `<n>-target.brep` and `<n>-tools.brep` (a
/// compound of the tools), cuts with the many-tools options from 8 tools, and prints the path taken and every edge of
/// the result bounding more than two faces.
#[test]
#[ignore = "T2: a probe of a dumped cut (NOSHAPE_CUT_CASE)"]
fn dumped_cut_probe() {
    let Ok(case) = std::env::var("NOSHAPE_CUT_CASE") else { return };
    let target = read_brep(Path::new(&format!("{case}-target.brep"))).unwrap();
    let tools = read_brep(Path::new(&format!("{case}-tools.brep"))).unwrap().solids();
    let opts = if tools.len() >= 8 && std::env::var_os("NOSHAPE_CUT_PLAIN").is_none() { BooleanOptions { glue: Glue::ShiftChecked, obb: true, parallel: true, ..Default::default() } } else { BooleanOptions::default() };
    let mut opts = opts;
    if let Some(f) = std::env::var("NOSHAPE_CUT_FUZZY").ok().and_then(|v| v.parse().ok()) {
        opts.fuzzy = f;
    }
    let t = std::time::Instant::now();
    let r = match std::env::var("NOSHAPE_CUT_STEPS").ok().as_deref() {
        // Fused tools first, then one cut.
        Some("fuse") => {
            let u = boolean(BooleanOp::Fuse, &tools[..1], &tools[1..], &BooleanOptions::default()).unwrap();
            println!("fused tools: {} faces", u.shape.faces().len());
            boolean(BooleanOp::Cut, &[target], &[u.shape], &opts).unwrap()
        }
        // One cut per tool.
        Some("each") => {
            let mut s = target;
            for x in &tools {
                s = boolean(BooleanOp::Cut, &[s], std::slice::from_ref(x), &BooleanOptions::default()).unwrap().shape;
            }
            OpResult { shape: s, history: Default::default() }
        }
        _ => boolean(BooleanOp::Cut, &[target], &tools, &opts).unwrap(),
    };
    println!("{} tools, {:.1} ms, path {:?}, {}/{}/{} faces/edges/vertices", tools.len(), t.elapsed().as_secs_f64() * 1e3, last_boolean_path(), r.shape.faces().len(), r.shape.edges().len(), r.shape.vertices().len());
    let faces = r.shape.faces();
    for (i, f) in r.shape.edge_faces().unwrap().iter().enumerate() {
        let mut f = f.clone();
        f.sort_unstable();
        f.dedup();
        if f.len() <= 2 {
            continue;
        }
        let e = &r.shape.edges()[i];
        let x = e.edge_info().unwrap();
        println!("edge {i} {} {:.4?} -> {:.4?}", format!("{:?}", x.curve).chars().take(10).collect::<String>(), x.start * 1e3, x.end * 1e3);
        for &j in &f {
            let j = j as usize;
            let c = faces[j].centroid().unwrap() * 1e3;
            println!("  face {j} {} area {:.4} at {:.4?}", format!("{:?}", faces[j].face_surface().ok()).chars().take(12).collect::<String>(), faces[j].area().unwrap() * 1e6, c);
        }
    }
}

/// The recorded Booleans OCCT makes (NOSHAPE_BOOL_CORPUS; NOSHAPE_BOOL_ONLY names a file with some of them, one a line), each
/// looked over by `result_differs`: what 16, 32 and 96 lines cost beside the Boolean itself, and which results they tell from
/// what their inputs make.
#[test]
#[ignore = "T2: a probe of the recorded Booleans (NOSHAPE_BOOL_CORPUS)"]
fn recorded_results_looked_over() {
    let _ = set_working_scale(1000.0);
    let dir = std::env::var("NOSHAPE_BOOL_CORPUS").expect("NOSHAPE_BOOL_CORPUS");
    let only = std::env::var("NOSHAPE_BOOL_ONLY").ok().map(|f| std::fs::read_to_string(f).unwrap());
    let (mut n, mut told, mut made, mut looked) = (0, 0, 0.0, [0.0; 3]);
    for name in cases(Path::new(&dir)) {
        if only.as_ref().is_some_and(|o| !o.lines().any(|l| l.trim() == name)) {
            continue;
        }
        let Some(c) = load(Path::new(&dir), &name) else { continue };
        let t = std::time::Instant::now();
        let r = match boolean(c.op, &c.objects, &c.tools, &c.opts) {
            Ok(r) => r.shape,
            Err(e) => {
                println!("RESULT {name} {:?} error: {e}", c.op);
                continue;
            }
        };
        let ms = t.elapsed().as_secs_f64() * 1e3;
        if last_boolean_path().contains("rust") && only.is_none() {
            continue;
        }
        let looks = [16, 32, 96].map(|lines| {
            let t = std::time::Instant::now();
            let differs = boolean::result_differs(c.op, &c.objects, &c.tools, &r, lines);
            (differs, t.elapsed().as_secs_f64() * 1e3)
        });
        (n, made) = (n + 1, made + ms);
        told += usize::from(looks[2].0);
        (0..3).for_each(|i| looked[i] += looks[i].1);
        let faces: usize = c.objects.iter().chain(&c.tools).map(|x| x.count(ShapeType::Face)).sum();
        let said = looks.map(|(differs, ms)| format!("{ms:.1} ms{}", if differs { " DIFFERS" } else { "" })).join(", ");
        println!("RESULT {name} {:?} {faces} faces {ms:.1} ms, volume {:.6e}, valid {}: {said}", c.op, r.volume().unwrap_or(f64::NAN), r.is_valid());
    }
    println!("END {n} results {made:.0} ms, 16 lines {:.0} ms, 32 lines {:.0} ms, 96 lines {:.0} ms, {told} differ", looked[0], looked[1], looked[2]);
}
