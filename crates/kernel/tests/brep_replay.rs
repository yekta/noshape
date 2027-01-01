//! noshape's own Boolean (crates/brep) against OCCT over the Boolean corpus: each case it accepts must give
//! OCCT's recorded result (validity, counts, volume to 1e-6, the history), and it is timed against OCCT run
//! here. Prints the cases it takes, why it declines the others, and the times by size.
//!
//! `NOSHAPE_BOOL_CORPUS=~/agents/bool-corpora/bool-corpus cargo test -p noshape-kernel --test all
//! brep_replay::brep_corpus_replay -- --ignored --nocapture` (a result that differs from OCCT's only by OCCT's
//! arbitrary choices is reported equivalent with its deltas (`equivalent`), one whose history differs only in shapes
//! the arguments share remade where OCCT keeps them, or kept where OCCT remakes them, as relabelled (`shared_relabelled`,
//! `kept_relabelled`), one whose unified result
//! differs only in a closed face's seam as seam placement only (`seam_placement_only`), a Shell's slab union (recorded path
//! `*_slab_union`) whose history differs only in vertex records Shell never reads as equivalent (`vertex_records_only`);
//! NOSHAPE_BREP_EXACT=1: as differing;
//! NOSHAPE_BREP_DIFF=1 prints each mismatch's history records that differ; NOSHAPE_BREP_ONLY=<name> runs one case; NOSHAPE_BREP_SHOW_OCCT=<name>,... prints
//! OCCT's result and history records for those cases, taken or not; NOSHAPE_BREP_VS_OCCT=1 compares with OCCT run
//! here instead of the recorded result: for a corpus recorded with this Boolean on; NOSHAPE_BREP_ALWAYS=<dir> writes
//! every taken case's two results there; NOSHAPE_BREP_OCCT_CACHE=<dir> keeps OCCT's results there by case
//! (`occt_result`); NOSHAPE_BREP_OURS_ONLY=1 times ours alone). tools/bool/gate.sh runs it over every corpus.

use noshape_kernel::bool_corpus::{cases, load, Case, Summary};
use noshape_kernel::*;
use std::collections::{BTreeMap, HashSet};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The point halfway along edge `x` by length (not its middle parameter: two kernels' section curves of one edge are
/// parametrised otherwise, their middle parameters' points apart by more than the records' 2 µm), on the edge (a chord's
/// point is off a knurl's helix by more than that).
fn halfway(x: &Shape) -> Option<DVec3> {
    let i = x.edge_info().ok()?;
    let n = 512;
    let t = |k: f64| i.first_param + (i.last_param - i.first_param) * k / n as f64;
    let ps: Vec<DVec3> = (0..=n).map(|k| x.point_at(t(k as f64)).ok()).collect::<Option<_>>()?;
    let total: f64 = ps.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut run = 0.0;
    for (k, w) in ps.windows(2).enumerate() {
        let l = w[0].distance(w[1]);
        if run + l >= 0.5 * total && l > 0.0 {
            return x.point_at(t(k as f64 + (0.5 * total - run) / l)).ok();
        }
        run += l;
    }
    ps.last().copied()
}

/// Each history record as text, with its output's place (micrometres; sorted).
pub(crate) fn records(r: &OpResult) -> Vec<(String, [i64; 3])> {
    let q = |x: f64| (x * 1e6).round() as i64;
    let mut v: Vec<(String, [i64; 3])> = r
        .history
        .records
        .iter()
        .map(|h| {
            let p = r
                .shape
                .sub_shape(h.output_kind, h.output_index as usize)
                .ok()
                .map(|x| match h.output_kind {
                    ShapeType::Face => x.centroid().unwrap_or_default(),
                    ShapeType::Edge => halfway(&x).unwrap_or_default(),
                    ShapeType::Vertex => x.vertex_point().unwrap_or_default(),
                    _ => DVec3::ZERO,
                })
                .unwrap_or_default();
            (format!("arg{} {:?}{} {:?} {:?}", h.arg, h.input_kind, h.input_index, h.relation, h.output_kind), [q(p.x), q(p.y), q(p.z)])
        })
        .collect();
    v.sort();
    v
}

/// A sheet result's top-level shells and faces: (faces, faces reversed) each, sorted.
fn shells(x: &Shape) -> Vec<(usize, usize)> {
    let mut v: Vec<(usize, usize)> = x
        .children()
        .iter()
        .filter(|c| matches!(c.shape_type(), ShapeType::Shell | ShapeType::Face))
        .map(|c| match c.shape_type() {
            ShapeType::Face => (1, (c.orientation() == Orientation::Reversed) as usize),
            _ => {
                let f = c.sub_shapes(ShapeType::Face);
                (f.len(), f.iter().filter(|f| f.orientation() == Orientation::Reversed).count())
            }
        })
        .collect();
    v.sort_unstable();
    v
}

/// The same records, places within 2 µm (a centroid rounded the other way).
pub(crate) fn same_records(a: &[(String, [i64; 3])], b: &[(String, [i64; 3])]) -> bool {
    let mut used = vec![false; b.len()];
    a.len() == b.len()
        && a.iter().all(|(k, p)| {
            let hit = b.iter().enumerate().position(|(j, (l, o))| !used[j] && k == l && (0..3).all(|i| (p[i] - o[i]).abs() <= 2));
            hit.map(|j| used[j] = true).is_some()
        })
}

/// A history record as text, with its output's place (`records`).
type Rec = (String, [i64; 3]);

/// The records of each not matched in the other (places within 2 µm).
fn apart<'a>(a: &'a [Rec], b: &'a [Rec]) -> (Vec<&'a Rec>, Vec<&'a Rec>) {
    let mut used = vec![false; b.len()];
    let mut only_a = Vec::new();
    for x in a {
        match b.iter().enumerate().position(|(j, y)| !used[j] && x.0 == y.0 && (0..3).all(|i| (x.1[i] - y.1[i]).abs() <= 2)) {
            Some(j) => used[j] = true,
            None => only_a.push(x),
        }
    }
    (only_a, b.iter().zip(used).filter(|(_, u)| !u).map(|(y, _)| y).collect())
}

/// Where the histories differ only in records of input vertices: how many (`apart`'s, both ways).
fn vertex_records_only(ours: &[Rec], occt: &[Rec]) -> Option<usize> {
    let (mine, theirs) = apart(ours, occt);
    let vertex = |r: &&Rec| r.0.split(' ').nth(1).is_some_and(|w| w.starts_with("Vertex"));
    (!(mine.is_empty() && theirs.is_empty()) && mine.iter().all(vertex) && theirs.iter().all(vertex)).then_some(mine.len() + theirs.len())
}

/// Where the histories differ only in input shapes two arguments share, or edges and faces on them, Modified (remade at
/// the same place) in ours and Kept in OCCT's: OCCT keeps or remakes those as its rounding falls, ours remakes them
/// (lead 11-17). How many.
fn shared_relabelled(c: &Case, ours: &[(String, [i64; 3])], occt: &[(String, [i64; 3])]) -> Option<usize> {
    let (mine, theirs) = apart(ours, occt);
    if mine.is_empty() || mine.len() != theirs.len() {
        return None;
    }
    let args: Vec<&Shape> = c.objects.iter().chain(&c.tools).collect();
    let shared = |arg: usize, input: &str| {
        let at = input.find(|ch: char| ch.is_ascii_digit())?;
        let kind = match &input[..at] {
            "Vertex" => ShapeType::Vertex,
            "Edge" => ShapeType::Edge,
            "Face" => ShapeType::Face,
            _ => return None,
        };
        let x = args.get(arg)?.sub_shape(kind, input[at..].parse().ok()?).ok()?;
        let others: Vec<Shape> = args.iter().enumerate().filter(|&(j, _)| j != arg).flat_map(|(_, s)| s.sub_shapes(ShapeType::Vertex)).collect();
        Some(args.iter().enumerate().any(|(j, s)| j != arg && s.sub_shapes(kind).contains(&x)) || x.sub_shapes(ShapeType::Vertex).iter().any(|v| others.contains(v)))
    };
    let mut used = vec![false; theirs.len()];
    for m in &mine {
        let w: Vec<&str> = m.0.split(' ').collect();
        let [arg, input, "Modified", out] = w[..] else { return None };
        let want = format!("{arg} {input} Kept {out}");
        let j = theirs.iter().enumerate().position(|(j, t)| !used[j] && t.0 == want && (0..3).all(|i| (m.1[i] - t.1[i]).abs() <= 2))?;
        used[j] = true;
        if shared(arg.strip_prefix("arg")?.parse().ok()?, input) != Some(true) {
            return None;
        }
    }
    Some(mine.len())
}

/// Where the histories differ only in shapes ours keeps (the input's own, Kept) and OCCT remakes at the same place
/// (Modified), and in our records of the arguments' solids Deleted: persistent naming reads Kept and Modified alike
/// (model-core's hist_records, naming's name_faces part only Generated) and no solid records, so every later
/// reference resolves the same (lead 12-12: parity56 6a55ae8fc0719d71, 740 records). How many.
fn kept_relabelled(ours: &[Rec], occt: &[Rec]) -> Option<usize> {
    let (mine, theirs) = apart(ours, occt);
    let solid = |r: &&Rec| r.0.split(' ').nth(1).is_some_and(|w| w.starts_with("Solid")) && r.0.ends_with(" Deleted Unknown");
    let (solids, mine): (Vec<&Rec>, Vec<&Rec>) = mine.into_iter().partition(solid);
    if mine.is_empty() || mine.len() != theirs.len() {
        return None;
    }
    let mut used = vec![false; theirs.len()];
    for m in &mine {
        let w: Vec<&str> = m.0.split(' ').collect();
        let [arg, input, "Kept", out] = w[..] else { return None };
        let want = format!("{arg} {input} Modified {out}");
        let j = theirs.iter().enumerate().position(|(j, t)| !used[j] && t.0 == want && (0..3).all(|i| (m.1[i] - t.1[i]).abs() <= 2))?;
        used[j] = true;
    }
    Some(mine.len() + solids.len())
}

/// Unified results apart only where the unify put a closed face's seam (it follows the faces' order): the same faces,
/// both valid, the volume and area within the model tolerance (as [`equivalent`]), and the same edges and vertices as
/// shown (Parasolid's: seams, and vertices only they end, aren't).
fn seam_placement_only(r: &Shape, o: &Shape) -> bool {
    const TOL: f64 = 1e-7;
    let (Ok(ur), Ok(uo)) = (unify_same_domain(r), unify_same_domain(o)) else { return false };
    let (ur, uo) = (ur.shape, uo.shape);
    if ur.count(ShapeType::Face) != uo.count(ShapeType::Face) || !ur.is_valid() || !uo.is_valid() {
        return false;
    }
    let shown = |s: &Shape| s.shown_topology().ok().map(|t| (t.face_count(), t.edge_count(), t.vertex_count()));
    let (Some(a), Some(b)) = (shown(&ur), shown(&uo)) else { return false };
    let (Ok(vr), Ok(vo), Ok(ar), Ok(ao)) = (ur.volume(), uo.volume(), ur.area(), uo.area()) else { return false };
    let len: f64 = uo.sub_shapes(ShapeType::Edge).iter().map(|e| e.length().unwrap_or(0.0)).sum();
    a == b && (vr - vo).abs() <= ao * TOL && (ar - ao).abs() <= len * TOL
}

type Unified = Option<(usize, usize, bool, f64)>;

/// What the comparison reads of a result, each worked out once. OCCT's are kept beside its result
/// (NOSHAPE_BREP_OCCT_CACHE): its records' centroids, validity and unify were most of a knurl's replay once OCCT's
/// Boolean itself was kept.
struct Facts<'a> {
    r: &'a OpResult,
    summary: OnceCell<Summary>,
    records: OnceCell<Vec<(String, [i64; 3])>>,
    valid: OnceCell<bool>,
    volume: OnceCell<Option<f64>>,
    area: OnceCell<Option<f64>>,
    len: OnceCell<f64>,
    unified: OnceCell<Unified>,
}

impl<'a> Facts<'a> {
    fn new(r: &'a OpResult) -> Facts<'a> {
        Facts { r, summary: OnceCell::new(), records: OnceCell::new(), valid: OnceCell::new(), volume: OnceCell::new(), area: OnceCell::new(), len: OnceCell::new(), unified: OnceCell::new() }
    }
    fn summary(&self) -> &Summary {
        self.summary.get_or_init(|| Summary::of(self.r))
    }
    fn records(&self) -> &[(String, [i64; 3])] {
        self.records.get_or_init(|| records(self.r))
    }
    fn valid(&self) -> bool {
        *self.valid.get_or_init(|| self.r.shape.is_valid())
    }
    fn volume(&self) -> Option<f64> {
        *self.volume.get_or_init(|| self.r.shape.volume().ok())
    }
    fn area(&self) -> Option<f64> {
        *self.area.get_or_init(|| self.r.shape.area().ok())
    }
    fn len(&self) -> f64 {
        *self.len.get_or_init(|| self.r.shape.sub_shapes(ShapeType::Edge).iter().map(|e| e.length().unwrap_or(0.0)).sum())
    }
    /// After the model's next step, merging faces left on one surface: faces, edges, validity, volume.
    fn unified(&self) -> Unified {
        *self.unified.get_or_init(|| unify_same_domain(&self.r.shape).map(|u| (u.shape.count(ShapeType::Face), u.shape.count(ShapeType::Edge), u.shape.is_valid(), u.shape.volume().unwrap_or(0.0))).ok())
    }
    /// Those worked out, a line each (floats exactly).
    fn save(&self) -> String {
        let mut t = String::new();
        if let Some(s) = self.summary.get() {
            t += &format!("summary {} {:?} {} {} {} {}\n", s.valid as u8, s.volume, s.faces, s.edges, s.vertices, s.history);
        }
        if let Some(v) = self.valid.get() {
            t += &format!("valid {}\n", *v as u8);
        }
        for (k, x) in [("volume", self.volume.get()), ("area", self.area.get())] {
            if let Some(x) = x {
                t += &format!("{k} {}\n", x.map_or("none".into(), |x| format!("{x:?}")));
            }
        }
        if let Some(x) = self.len.get() {
            t += &format!("len {x:?}\n");
        }
        if let Some(u) = self.unified.get() {
            t += &format!("unify {}\n", u.map_or("none".into(), |u| format!("{} {} {} {:?}", u.0, u.1, u.2 as u8, u.3)));
        }
        if let Some(rs) = self.records.get() {
            for (k, p) in rs {
                t += &format!("rec {} {} {} {k}\n", p[0], p[1], p[2]);
            }
        }
        t
    }
    /// Reads back what [`Facts::save`] wrote.
    fn load(&self, text: &str) {
        let f = |x: &str| x.parse::<f64>().ok();
        let mut recs = Vec::new();
        for l in text.lines() {
            let (k, rest) = l.split_once(' ').unwrap_or((l, ""));
            let w: Vec<&str> = rest.split(' ').collect();
            match k {
                "summary" if w.len() == 6 => {
                    let n = |i: usize| w[i].parse::<usize>().unwrap_or(0);
                    let _ = self.summary.set(Summary { valid: w[0] == "1", volume: f(w[1]).unwrap_or(0.0), faces: n(2), edges: n(3), vertices: n(4), history: w[5].parse().unwrap_or(0) });
                }
                "valid" => drop(self.valid.set(rest == "1")),
                "volume" => drop(self.volume.set(f(rest))),
                "area" => drop(self.area.set(f(rest))),
                "len" => drop(self.len.set(f(rest).unwrap_or(0.0))),
                "unify" if rest == "none" => drop(self.unified.set(None)),
                "unify" if w.len() == 4 => drop(self.unified.set(Some((w[0].parse().unwrap_or(0), w[1].parse().unwrap_or(0), w[2] == "1", f(w[3]).unwrap_or(0.0))))),
                "rec" if w.len() > 3 => recs.push((w[3..].join(" "), [w[0].parse().unwrap_or(0), w[1].parse().unwrap_or(0), w[2].parse().unwrap_or(0)])),
                _ => {}
            }
        }
        if !recs.is_empty() {
            let _ = self.records.set(recs);
        }
    }
}

/// Where ours differs from OCCT's only by OCCT's arbitrary choices (rounding): the same solids, faces, edges and
/// vertices, both valid, the volume within the area times the model tolerance and the area within the edges'
/// length times it, every face record (an input face Kept, Modified or Deleted, to the same output faces within
/// 2 µm) the same, and the same after the unify. Then the deltas (volume, area, other records apart), else None.
fn equivalent(r: &Facts, o: &Facts) -> Option<String> {
    const TOL: f64 = 1e-7;
    for k in [ShapeType::Solid, ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
        if r.r.shape.count(k) != o.r.shape.count(k) {
            return None;
        }
    }
    if !r.valid() || !o.valid() {
        return None;
    }
    let (vr, vo) = (r.volume()?, o.volume()?);
    let (ar, ao) = (r.area()?, o.area()?);
    if (vr - vo).abs() > ao * TOL || (ar - ao).abs() > o.len() * TOL {
        return None;
    }
    let faces = |x: &[(String, [i64; 3])]| x.iter().filter(|r| r.0.split(' ').nth(1).is_some_and(|w| w.starts_with("Face")) && !r.0.ends_with(" Edge") && !r.0.ends_with(" Vertex")).cloned().collect::<Vec<_>>();
    let (mine, theirs) = (r.records(), o.records());
    if !same_records(&faces(mine), &faces(theirs)) {
        return None;
    }
    let (ur, uo) = (r.unified()?, o.unified()?);
    // (OCCT's unify making its result invalid, ours valid: ours is the reference's (a valid result).)
    let unify_note = if ur.2 && !uo.2 {
        format!(", OCCT's unified result invalid ({} faces against ours {})", uo.0, ur.0)
    } else if (ur.0, ur.1, ur.2) != (uo.0, uo.1, uo.2) || (ur.3 - uo.3).abs() > ao * TOL {
        return None;
    } else {
        String::new()
    };
    let apart = mine.iter().filter(|x| !theirs.contains(x)).count() + theirs.iter().filter(|x| !mine.contains(x)).count();
    Some(format!("volume {:+.2e} m³ ({:.1e} relative), area {:+.2e} m², {apart} records apart{unify_note}", vr - vo, (vr - vo).abs() / vo.abs().max(1e-30), ar - ao))
}

/// Where OCCT's result is invalid now but was valid when recorded: ours valid with the recorded counts and volume
/// (its history a hash: not compared) is the reference's (a valid result).
fn equivalent_to_recorded(r: &Facts, o: &Facts, want: &Summary) -> Option<String> {
    if o.valid() || !want.valid || !r.valid() {
        return None;
    }
    let got = r.summary();
    if (got.faces, got.edges, got.vertices) != (want.faces, want.edges, want.vertices) {
        return None;
    }
    let area = r.area()?;
    if (got.volume - want.volume).abs() > area * 1e-7 {
        return None;
    }
    Some(format!("OCCT's result invalid now, ours the recorded valid one's (volume {:+.2e} m³)", got.volume - want.volume))
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// OCCT's result for a case, the way the app ran it (op_boolean's, or OCCT's one Boolean of them all for a case the
/// app ran outside op_boolean: quick_boolean, Shell's slabs; without op_boolean's tree of fuses for many free-form
/// tools, whose history says other things), and its milliseconds. NOSHAPE_BREP_OCCT_CACHE=<dir>: kept there (the
/// shape exactly, its history; what the comparison reads of it beside, `.facts`) and read back on the next run; tools/bool/gate.sh names the directory by what
/// OCCT's path is built from, so a change to noshape's Boolean alone replays OCCT's side once.
fn occt_result(c: &Case) -> (Result<OpResult>, f64, Option<PathBuf>) {
    let direct = c.path.starts_with("direct");
    let cached = std::env::var_os("NOSHAPE_BREP_OCCT_CACHE").map(|d| Path::new(&d).join(format!("{}{}", c.name, if direct { "-direct" } else { "" })));
    // (Only with its unify kept beside, "unify" ("unified" was once worked out of a result read back): a result read
    // back has lost its inputs' vertices, which the unify keeps, so it unifies otherwise than OCCT's result as made
    // (1e482ce7: 57 edges, not 59).)
    if let Some(base) = &cached
        && let (Ok(bin), Ok(hist)) = (std::fs::read(base.with_extension("bin")), std::fs::read_to_string(base.with_extension("hist")))
        && std::fs::read_to_string(base.with_extension("facts")).is_ok_and(|f| f.lines().any(|l| l.starts_with("unify ")))
        && let Ok(shape) = Shape::from_bin_bytes(&bin)
    {
        let mut lines = hist.lines();
        let ms = lines.next().and_then(|l| l.parse().ok()).unwrap_or(0.0);
        let kind = |v: u8| [ShapeType::Compound, ShapeType::CompSolid, ShapeType::Solid, ShapeType::Shell, ShapeType::Face, ShapeType::Wire, ShapeType::Edge, ShapeType::Vertex].into_iter().find(|k| *k as u8 == v).unwrap_or(ShapeType::Unknown);
        let relation = |v: u8| [Relation::Modified, Relation::Generated, Relation::Deleted, Relation::Kept, Relation::First].into_iter().find(|r| *r as u8 == v).unwrap_or(Relation::Last);
        let records = lines
            .filter_map(|l| {
                let v: Vec<u32> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
                (v.len() == 6).then(|| HistoryRecord { arg: v[0], input_kind: kind(v[1] as u8), input_index: v[2], relation: relation(v[3] as u8), output_kind: kind(v[4] as u8), output_index: v[5] })
            })
            .collect();
        return (Ok(OpResult { shape, history: History { records } }), ms, cached);
    }
    if let Some(base) = &cached
        && let Ok(e) = std::fs::read_to_string(base.with_extension("err"))
    {
        return (Err(KernelError::OperationFailed(e)), 0.0, cached);
    }
    if direct {
        set_boolean_no_tree(true);
    }
    set_rust_boolean(Some(false));
    let t = Instant::now();
    let o = boolean(c.op, &c.objects, &c.tools, &c.opts);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    if direct {
        set_boolean_no_tree(false);
    }
    // (Written aside and renamed: shards running at once may keep the same case.)
    if let Some(base) = &cached {
        let put = |ext: &str, bytes: &[u8]| {
            let tmp = base.with_extension(format!("{ext}.{}", std::process::id()));
            let _ = std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, base.with_extension(ext)));
        };
        match &o {
            Ok(r) => {
                if let Ok(bin) = r.shape.to_bin_bytes(false) {
                    let hist: String = std::iter::once(format!("{ms}")).chain(r.history.records.iter().map(|h| format!("{} {} {} {} {} {}", h.arg, h.input_kind as u8, h.input_index, h.relation as u8, h.output_kind as u8, h.output_index))).collect::<Vec<_>>().join("\n");
                    put("bin", &bin);
                    put("hist", hist.as_bytes());
                }
            }
            Err(e) => put("err", e.to_string().as_bytes()),
        }
    }
    (o, ms, cached)
}

/// (cases, accepted, mismatches, report).
fn replay(dir: &Path) -> (usize, usize, Vec<String>, String) {
    let _ = set_working_scale(1000.0);
    let only = std::env::var("NOSHAPE_BREP_ONLY").ok();
    let diff = std::env::var_os("NOSHAPE_BREP_DIFF").is_some();
    let unstable: Vec<String> = std::fs::read_to_string(dir.join("unstable")).map(|t| t.lines().map(|l| l.trim().to_string()).collect()).unwrap_or_default();
    // (Cases where ours is live's and OCCT's differs, each with its capture: "<case> <why>" a line; docs/handoff/bool.md
    // "The gate and live".)
    let live: Vec<(String, String)> = std::fs::read_to_string(dir.join("live")).map(|t| t.lines().filter_map(|l| l.trim().split_once(' ').map(|(c, w)| (c.to_string(), w.trim().to_string()))).collect()).unwrap_or_default();
    let mut as_live: Vec<String> = Vec::new();
    let mut bad = Vec::new();
    let mut report = String::new();
    let mut declines: BTreeMap<String, usize> = BTreeMap::new();
    // By size bucket: (rust ms, occt ms) of each accepted case.
    let mut times: [Vec<(f64, f64)>; 3] = Default::default();
    let (mut n, mut accepted) = (0, 0);
    let mut equivalents: Vec<String> = Vec::new();
    let (mut relabelled, mut seams): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for name in cases(dir) {
        if only.as_ref().is_some_and(|o| *o != name) || unstable.contains(&name) {
            continue;
        }
        let Some(c) = load(dir, &name) else {
            bad.push(format!("{name}: failed: the case can't be loaded"));
            n += 1;
            continue;
        };
        if std::env::var("NOSHAPE_BREP_MIN_FACES").ok().and_then(|v| v.parse::<usize>().ok()).is_some_and(|m| c.target_faces < m) {
            continue;
        }
        n += 1;
        // Declines fail at once (no OCCT run). (A Shell's slab Boolean, as quick_boolean runs ours.)
        let slab = c.path.starts_with("direct");
        if slab {
            set_boolean_slab(true);
        }
        set_rust_boolean_only(true);
        let t = Instant::now();
        let r = boolean(c.op, &c.objects, &c.tools, &c.opts);
        let mut ms = t.elapsed().as_secs_f64() * 1e3;
        let path = last_boolean_path();
        let why = last_rust_decline();
        set_rust_boolean_only(false);
        if slab {
            set_boolean_slab(false);
        }
        if let Ok(names) = std::env::var("NOSHAPE_BREP_SHOW_OCCT")
            && names.split(',').any(|x| x == name)
        {
            set_rust_boolean(Some(false));
            if let Ok(o) = boolean(c.op, &c.objects, &c.tools, &c.opts) {
                eprintln!("OCCT {name}: {} solids {} faces {} edges {} vertices", o.shape.count(ShapeType::Solid), o.shape.count(ShapeType::Face), o.shape.count(ShapeType::Edge), o.shape.count(ShapeType::Vertex));
                for x in records(&o) {
                    eprintln!("  {} {:?}", x.0, x.1);
                }
            }
            set_rust_boolean(None);
        }
        // (Failed without a reason: an error inside it, which the app would show, not a decline.)
        if let (true, Err(e)) = (path != "rust" && why.is_empty(), &r) {
            bad.push(format!("{name}: failed: {e}"));
            continue;
        }
        if path != "rust" {
            if std::env::var("NOSHAPE_BREP_WHY").is_ok_and(|w| why.contains(&w)) {
                report += &format!("{name} declined: {why}\n");
            }
            *declines.entry(why).or_default() += 1;
            continue;
        }
        accepted += 1;
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                bad.push(format!("{name}: failed: {e}"));
                continue;
            }
        };
        // Again, warm (the first call loads the inputs' maps).
        set_rust_boolean(Some(true));
        kernel_profile_mark("before");
        let t = Instant::now();
        let _ = boolean(c.op, &c.objects, &c.tools, &c.opts);
        kernel_profile_mark(&name);
        ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
        // (NOSHAPE_BREP_OURS_ONLY: our time alone, nothing compared: tools/bool/gate.sh's timing rounds.)
        if std::env::var_os("NOSHAPE_BREP_OURS_ONLY").is_some() {
            set_rust_boolean(None);
            report += &format!("{name} {:?} tools {}: {ms:.2} ms, ours only\n", c.op, c.tools.len());
            continue;
        }
        let (o, occt_ms, kept) = occt_result(&c);
        set_rust_boolean(None);
        let ours = Facts::new(&r);
        let theirs = o.as_ref().ok().map(Facts::new);
        let known = kept.as_ref().and_then(|k| std::fs::read_to_string(k.with_extension("facts")).ok()).unwrap_or_default();
        if let Some(t) = &theirs {
            t.load(&known);
            // (Worked out of the result as made, before it is kept: see occt_result.)
            if kept.is_some() {
                // (Its summary and validity first: a unify that changed the shape it merges once left OCCT's result
                // invalid here, so a case passed as equivalent to the recorded one (parity56 6a55ae8fc0719d71, 12-12).)
                t.summary();
                t.valid();
                t.unified();
            }
        }
        // (A corpus recorded with this Boolean on: against OCCT run here.)
        let mut d = match (&theirs, std::env::var_os("NOSHAPE_BREP_VS_OCCT")) {
            (Some(t), Some(_)) => ours.summary().differences(t.summary()),
            _ => ours.summary().differences(&c.summary),
        };
        // The history's hash rounds centroids: compare with OCCT's records within 2 µm.
        if d == ["history differs"] && std::env::var_os("NOSHAPE_BREP_EXACT").is_none() && theirs.as_ref().is_some_and(|t| same_records(ours.records(), t.records())) {
            d.clear();
        } else if d == ["history differs"]
            && std::env::var_os("NOSHAPE_BREP_EXACT").is_none()
            && let Some(n) = theirs.as_ref().and_then(|t| shared_relabelled(&c, ours.records(), t.records()))
        {
            relabelled.push(format!("{name} ({:?}, {} tools): {n} shared shapes Modified where OCCT keeps them", c.op, c.tools.len()));
            d.clear();
        } else if d == ["history differs"]
            && std::env::var_os("NOSHAPE_BREP_EXACT").is_none()
            && let Some(n) = theirs.as_ref().and_then(|t| kept_relabelled(ours.records(), t.records()))
        {
            relabelled.push(format!("{name} ({:?}, {} tools): {n} shapes Kept where OCCT remakes them (or our solids' Deleted records)", c.op, c.tools.len()));
            d.clear();
        } else if d == ["history differs"]
            && std::env::var_os("NOSHAPE_BREP_EXACT").is_none()
            && c.path.ends_with("_slab_union")
            && let Some(n) = theirs.as_ref().and_then(|t| vertex_records_only(ours.records(), t.records()))
        {
            // A Shell's union of its slabs whose history differs only in its input vertices' records (OCCT's Deleted or
            // Modified for a vertex inside coincident edges of other slabs follows its rounding): Shell reads only its
            // faces' records (shell.cpp shell_history: the union is in the tool chain, read for the slab faces
            // standing in for the part's), so its result's history is the same; equivalent (lead 11-19). Anywhere
            // else a history difference counts.
            equivalents.push(format!("{name} ({:?}, {} tools): history differs in {n} vertex records only (a Shell's slab union, those unread)", c.op, c.tools.len()));
            d.clear();
        }
        // What the model does next with a result (merging faces left on one surface) must come out the same.
        if d.is_empty()
            && let (Ok(o), Some(t)) = (&o, &theirs)
        {
            // (Faces, edges, validity; its volume to 1e-6, live's band.)
            let alike = |a: &Unified, b: &Unified| match (a, b) {
                (Some(a), Some(b)) => (a.0, a.1, a.2) == (b.0, b.1, b.2) && (a.3 - b.3).abs() <= 1e-6 * a.3.abs().max(b.3.abs()),
                _ => a.is_none() && b.is_none(),
            };
            if let Some(dump) = std::env::var_os("NOSHAPE_BREP_ALWAYS") {
                let _ = std::fs::write(Path::new(&dump).join(format!("{name}-rust.brep")), r.shape.to_brep_bytes().unwrap_or_default());
                let _ = std::fs::write(Path::new(&dump).join(format!("{name}-occt.brep")), o.shape.to_brep_bytes().unwrap_or_default());
            }
            let (ur, uo) = (ours.unified(), t.unified());
            if alike(&ur, &uo) {
            } else if std::env::var_os("NOSHAPE_BREP_EXACT").is_none() && seam_placement_only(&r.shape, &o.shape) {
                seams.push(format!("{name} ({:?}, {} tools): unified {ur:?} vs OCCT {uo:?}", c.op, c.tools.len()));
            } else {
                d.push(format!("unified differently: {ur:?} vs OCCT {uo:?}"));
            }
        }
        // (OCCT's arbitrary choices only: equivalent, its deltas reported, unless NOSHAPE_BREP_EXACT.)
        if !d.is_empty()
            && std::env::var_os("NOSHAPE_BREP_EXACT").is_none()
            && let Some(t) = &theirs
            && let Some(deltas) = equivalent(&ours, t).or_else(|| equivalent_to_recorded(&ours, t, &c.summary))
        {
            equivalents.push(format!("{name} ({:?}, {} tools): {}; {deltas}", c.op, c.tools.len(), d.join(", ")));
            d.clear();
        }
        // A sheet's shells as OCCT's: each shell's faces and those of them reversed, and the bare faces.
        if let Ok(o) = &o
            && r.shape.count(ShapeType::Solid) == 0
            && r.shape.count(ShapeType::Face) > 0
            && shells(&r.shape) != shells(&o.shape)
        {
            d.push(format!("shells {:?} (OCCT {:?})", shells(&r.shape), shells(&o.shape)));
        }
        // (What was worked out of OCCT's result kept beside it, for the next run.)
        if let (Some(t), Some(k)) = (&theirs, &kept)
            && t.save() != known
        {
            let tmp = k.with_extension(format!("facts.{}", std::process::id()));
            let _ = std::fs::write(&tmp, t.save()).and_then(|_| std::fs::rename(&tmp, k.with_extension("facts")));
        }
        if !d.is_empty()
            && let Some((_, why)) = live.iter().find(|(c, _)| *c == name)
        {
            as_live.push(format!("{name}: {} (ours = live: {why})", d.join(", ")));
            d.clear();
        }
        if !d.is_empty() {
            let mut line = format!("{name} ({:?}, {} tools, recorded path {}): {}", c.op, c.tools.len(), c.path, d.join(", "));
            if let Some(dump) = std::env::var_os("NOSHAPE_BREP_DUMP") {
                let _ = std::fs::write(Path::new(&dump).join(format!("{name}-rust.brep")), r.shape.to_brep_bytes().unwrap_or_default());
                if let Ok(o) = &o {
                    let _ = std::fs::write(Path::new(&dump).join(format!("{name}-occt.brep")), o.shape.to_brep_bytes().unwrap_or_default());
                }
            }
            if std::env::var_os("NOSHAPE_BREP_FACES").is_some()
                && let Ok(o) = &o
            {
                for (who, x) in [("rust", &r), ("occt", o)] {
                    for f in x.shape.sub_shapes(ShapeType::Face) {
                        let c = f.centroid().unwrap_or_default();
                        line += &format!("\n    {who} face area {:.6e} at ({:.5} {:.5} {:.5}) valid {} {:?}", f.area().unwrap_or(0.0), c.x, c.y, c.z, f.is_valid(), f.orientation());
                        if !f.is_valid() || who == "occt" {
                            for w in f.children() {
                                for e in w.children() {
                                    let i = e.edge_info();
                                    line += &format!("\n        {:?} {:?}", e.orientation(), i.map(|i| (i.start, i.end, i.first_param, i.last_param)));
                                }
                            }
                        }
                    }
                }
            }
            if let (Ok(at), Ok(o)) = (std::env::var("NOSHAPE_BREP_AT"), &o) {
                for (who, x) in [("rust", records(&r)), ("occt", records(o))] {
                    for rec in x.iter().filter(|x| format!("{:?}", x.1) == at) {
                        line += &format!("\n    {who} at: {} {:?}", rec.0, rec.1);
                    }
                }
            }
            if diff && let Ok(o) = &o {
                let (mine, theirs) = (records(&r), records(o));
                for x in mine.iter().filter(|x| !theirs.contains(x)) {
                    line += &format!("\n    rust only: {} {:?}", x.0, x.1);
                }
                for x in theirs.iter().filter(|x| !mine.contains(x)) {
                    line += &format!("\n    occt only: {} {:?}", x.0, x.1);
                }
            }
            bad.push(line);
            continue;
        }
        let faces: usize = c.objects.iter().chain(&c.tools).map(|x| x.count(ShapeType::Face)).sum();
        let b = if faces < 50 { 0 } else if faces <= 1000 { 1 } else { 2 };
        times[b].push((ms, occt_ms));
        report += &format!("{name} {:?} faces {faces} tools {}: {ms:.2} ms, OCCT {occt_ms:.2} ms ({:.1}x)\n", c.op, c.tools.len(), occt_ms / ms.max(1e-6));
    }
    report += &format!("{accepted} of {n} cases taken, {} differ from OCCT, {} equivalent\n", bad.len(), equivalents.len());
    for x in &equivalents {
        report += &format!("  equivalent: {x}\n");
    }
    for x in &as_live {
        report += &format!("  as live, OCCT differs: {x}\n");
    }
    for x in &relabelled {
        report += &format!("  shared shapes relabelled: {x}\n");
    }
    for x in &seams {
        report += &format!("  seam placement only: {x}\n");
    }
    for (why, k) in &declines {
        report += &format!("  declined {k}: {why}\n");
    }
    for (what, t) in ["<50 input faces", "50-1000", ">1000"].iter().zip(&times) {
        let mut r: Vec<f64> = t.iter().map(|x| x.0).collect();
        let mut o: Vec<f64> = t.iter().map(|x| x.1).collect();
        let (sr, so): (f64, f64) = (r.iter().sum(), o.iter().sum());
        report += &format!(
            "{what}: {} cases, median {:.2} ms (OCCT {:.2} ms), total {sr:.0} ms (OCCT {so:.0} ms, {:.1}x)\n",
            t.len(),
            median(&mut r),
            median(&mut o),
            so / sr.max(1e-6)
        );
    }
    (n, accepted, bad, report)
}

/// The whole corpus (outside the repo).
#[test]
#[ignore = "T2: the Boolean corpus (~/agents/bool-corpora/bool-corpus on the vibe hosts, NOSHAPE_BOOL_CORPUS)"]
fn brep_corpus_replay() {
    let given = std::env::var("NOSHAPE_BOOL_CORPUS").ok();
    let dir = given.clone().unwrap_or_else(|| format!("{}/agents/bool-corpora/bool-corpus", std::env::var("HOME").unwrap_or_default()));
    let (n, _, mut bad, report) = replay(Path::new(&dir));
    eprintln!("{report}");
    assert!(n > 0, "no cases in {dir}");
    // (The gate names its corpus and judges these itself: tools/bool/gate-host.py.)
    if given.is_none() {
        const KNOWN: [&str; 4] = ["2a5740b0d124e53d", "4a71ecd0ff04906b", "58c61d5ddca8047a", "62565707d99fed2e"];
        bad.retain(|b| !KNOWN.iter().any(|r| b.starts_with(r) && !b.contains(": failed")));
    }
    assert!(bad.is_empty(), "{} of {n} cases differ:\n{}", bad.len(), bad.join("\n"));
}

/// How far noshape's own Boolean goes, over the corpora in NOSHAPE_BOOL_CORPORA (directories, `:`-separated; a case
/// in several counted once, in the first): the share of cases it takes, and the share of OCCT's time (run here, each
/// case once) those cases are. A case OCCT fails isn't counted. One row per corpus (and its five decline reasons that
/// leave the most of OCCT's time), then all of them.
/// `tools/bool-share.sh` runs it over the recorded corpora.
#[test]
#[ignore = "T2: the Boolean corpora (outside the repo, NOSHAPE_BOOL_CORPORA)"]
fn brep_corpus_share() {
    let _ = set_working_scale(1000.0);
    let dirs = std::env::var("NOSHAPE_BOOL_CORPORA").unwrap_or_default();
    let mut seen: HashSet<String> = HashSet::new();
    // (cases, taken, OCCT ms of all, OCCT ms of those taken)
    let mut all = (0usize, 0usize, 0.0f64, 0.0f64);
    let mut unmeasured: Vec<String> = Vec::new();
    for dir in dirs.split(':').filter(|d| !d.is_empty()).map(Path::new) {
        if cases(dir).is_empty() {
            unmeasured.push(format!("{}: no cases", dir.display()));
        }
        let mut row = (0usize, 0usize, 0.0f64, 0.0f64);
        let mut occt_failed = 0usize;
        // (Its declines by reason: how many, OCCT's time.)
        let mut declines: BTreeMap<String, (usize, f64)> = BTreeMap::new();
        for name in cases(dir) {
            if !seen.insert(name.clone()) {
                continue;
            }
            let Some(c) = load(dir, &name) else {
                unmeasured.push(format!("{}/{name}: can't be loaded", dir.display()));
                continue;
            };
            // (Recorded failing: not a Boolean the model got.)
            if c.path == "failed" {
                continue;
            }
            let slab = c.path.starts_with("direct");
            if slab {
                set_boolean_slab(true);
            }
            set_rust_boolean_only(true);
            let ours = boolean(c.op, &c.objects, &c.tools, &c.opts);
            let taken = ours.is_ok() && last_boolean_path() == "rust";
            let why = last_rust_decline();
            set_rust_boolean_only(false);
            if slab {
                set_boolean_slab(false);
            }
            // (OCCT the way the app ran it: op_boolean's, or OCCT's one Boolean of them all.)
            let direct = c.path.starts_with("direct");
            if direct {
                set_boolean_no_tree(true);
            }
            set_rust_boolean(Some(false));
            let t = Instant::now();
            let occt = boolean(c.op, &c.objects, &c.tools, &c.opts);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            set_rust_boolean(None);
            if direct {
                set_boolean_no_tree(false);
            }
            if occt.is_err() {
                occt_failed += 1;
                continue;
            }
            row.0 += 1;
            row.2 += ms;
            if taken {
                row.1 += 1;
                row.3 += ms;
            } else {
                let x = declines.entry(if why.is_empty() { "(no reason)".into() } else { why }).or_insert((0, 0.0));
                x.0 += 1;
                x.1 += ms;
            }
        }
        if row.0 > 0 {
            eprint!("{}", share_row(&dir.file_name().unwrap_or_default().to_string_lossy(), row));
        }
        if occt_failed > 0 {
            eprintln!("share   not counted, OCCT fails: {occt_failed}");
        }
        // (The five reasons that leave the most of OCCT's time.)
        let mut by_time: Vec<(String, (usize, f64))> = declines.into_iter().collect();
        by_time.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
        for (why, (k, ms)) in by_time.iter().take(5) {
            eprintln!("share   declined {k}, {ms:.0} ms of OCCT's: {why}");
        }
        all = (all.0 + row.0, all.1 + row.1, all.2 + row.2, all.3 + row.3);
    }
    eprint!("{}", share_row("all", all));
    assert!(unmeasured.is_empty(), "not measured:\n{}", unmeasured.join("\n"));
    assert!(all.0 > 0, "no Boolean measured (NOSHAPE_BOOL_CORPORA)");
}

fn share_row(what: &str, (n, taken, occt, occt_taken): (usize, usize, f64, f64)) -> String {
    let pc = |a: f64, b: f64| if b > 0.0 { 100.0 * a / b } else { 0.0 };
    format!("share {what}: {taken} of {n} Booleans taken ({:.1} %); {:.0} of {:.0} ms of OCCT's time ({:.1} %)\n", pc(taken as f64, n as f64), occt_taken, occt, pc(occt_taken, occt))
}

/// Small planar cases from the corpus (tests/data/brep): noshape's own Boolean takes every one, as OCCT.
#[test]
fn brep_small_cases_match_occt() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let (n, accepted, bad, report) = replay(&dir);
    eprintln!("{report}");
    assert!(n >= 20, "{n} cases in {}", dir.display());
    assert!(bad.is_empty(), "{} of {n} cases differ:\n{}", bad.len(), bad.join("\n"));
    assert_eq!(accepted, n, "cases declined:\n{report}");
}

/// The same result, faces in the same order with the same history, run alone and on 8 and 16 threads at once
/// on the very same input shapes (their OcShapes and kept bodies shared): every small case. The switches it
/// sets (`set_rust_boolean_only`) are each thread's own. (10-28: input edges the Boolean gave curves on new
/// faces' surfaces were changed under other threads' reads; it no longer changes any input.)
#[test]
fn brep_results_are_the_same_on_any_thread() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    for name in cases(&dir) {
        let c = load(&dir, &name).expect("a case");
        let run = || {
            set_rust_boolean_only(true);
            let r = boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap_or_else(|e| panic!("{name}: noshape's Boolean declined: {} ({e})", last_rust_decline()));
            set_rust_boolean_only(false);
            let faces: Vec<DVec3> = r.shape.sub_shapes(ShapeType::Face).iter().map(|f| f.centroid().unwrap_or_default()).collect();
            (faces, r.history.records)
        };
        let alone = run();
        for n in [8, 16] {
            let all: Vec<_> = std::thread::scope(|s| {
                let hs: Vec<_> = (0..n).map(|_| s.spawn(run)).collect();
                hs.into_iter().map(|h| h.join().expect("a thread")).collect()
            });
            for r in all {
                assert_eq!(r, alone, "{name} on {n} threads");
            }
        }
    }
}

/// A result's body kept for the next Boolean (no conversion) gives what converting it again gives: each
/// small case's result cut and fused with its tools moved aside, from the kept body and from the same shape
/// wrapped anew (nothing kept).
#[test]
fn brep_kept_bodies_give_the_same_result() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let mut n = 0;
    for name in cases(&dir) {
        let Some(c) = load(&dir, &name) else { continue };
        set_rust_boolean_only(true);
        let Ok(r) = boolean(c.op, &c.objects, &c.tools, &c.opts) else {
            set_rust_boolean_only(false);
            continue;
        };
        let fresh_shape = r.shape.oriented(r.shape.orientation()).expect("a new wrapper");
        // Tools apart from the ones the result shares vertices with.
        let tools: Vec<Shape> = c.tools.iter().map(|t| t.transformed(&Transform::Translate(DVec3::new(3e-4, 2e-4, 0.0))).expect("moved")).collect();
        for op in [BooleanOp::Cut, BooleanOp::Fuse] {
            let kept = boolean(op, std::slice::from_ref(&r.shape), &tools, &c.opts).map(|x| Summary::of(&x));
            let fresh = boolean(op, std::slice::from_ref(&fresh_shape), &tools, &c.opts).map(|x| Summary::of(&x));
            assert_eq!(kept.is_ok(), fresh.is_ok(), "{name} {op:?}");
            if let (Ok(a), Ok(b)) = (kept, fresh) {
                assert!(a.differences(&b).is_empty(), "{name} {op:?}: {:?}", a.differences(&b));
                n += 1;
            }
        }
        set_rust_boolean_only(false);
    }
    assert!(n >= 20, "{n} second Booleans");
}

/// A cylinder through a box at an angle to its faces (sections on planes at an angle to its axis: ellipses, their
/// curves on the cylinder OCCT's own), through the middle, near a side and short of the faces: noshape's own
/// Boolean takes each, as OCCT (a plane nearly along the axis declines).
#[test]
fn brep_tilted_holes_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    for deg in [10.0f64, 30.0, 60.0] {
        for (dx, dy, len) in [(0.0, 0.0, 40.0), (3.0, 2.0, 40.0), (0.0, 7.0, 40.0), (0.0, 0.0, 12.0)] {
            for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
                let b = make_box_corners(DVec3::ZERO, DVec3::new(40.0, 20.0, 10.0) * mm).unwrap();
                let a = deg.to_radians();
                let d = DVec3::new(0.0, -a.sin(), a.cos());
                let base = DVec3::new(20.0 + dx, 10.0 + dy, 5.0) * mm - d * (len / 2.0) * mm;
                let c = make_cylinder(&Plane::from_normal(base, d), 5.0 * mm, len * mm, std::f64::consts::TAU).unwrap();
                let name = format!("{deg}° ({dx}, {dy}) length {len} {op:?}");
                set_rust_boolean_only(true);
                let r = boolean(op, std::slice::from_ref(&b), std::slice::from_ref(&c), &BooleanOptions::default());
                let (path, why) = (last_boolean_path(), last_rust_decline());
                set_rust_boolean_only(false);
                set_rust_boolean(Some(false));
                let o = boolean(op, &[b], &[c], &BooleanOptions::default()).unwrap();
                set_rust_boolean(None);
                if path != "rust" {
                    // (Only the plane nearly along the axis: 10° with the cylinder near a side.)
                    assert_eq!(why, "a plane nearly along a cylinder", "{name}");
                    continue;
                }
                taken += 1;
                let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o));
                assert!(d.is_empty(), "{name}: {d:?}");
            }
        }
    }
    assert!(taken >= 30, "{taken} taken");
}

/// A 0.2 mm rod cut 6.3e-4 rad off square (c2-genesis-trunk-hanger's snap-holes): its cut end an ellipse, as live's
/// (OCCT's section there is a circle: its tilt's sine under the tolerance over the radius). noshape's own Boolean
/// takes it, with a valid result of the rod's volume to that end.
#[test]
fn brep_a_thin_rod_cut_nearly_square_ends_in_an_ellipse() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let (r, a) = (0.2 * mm, 6.3e-4f64);
    for op in [BooleanOp::Cut, BooleanOp::Common] {
        let rod = make_cylinder(&Plane::from_normal(DVec3::ZERO, DVec3::X), r, 10.0 * mm, std::f64::consts::TAU).unwrap();
        let (n, x) = (DVec3::new(a.cos(), a.sin(), 0.0), DVec3::new(-a.sin(), a.cos(), 0.0));
        let tool = make_box(&Plane::new(DVec3::new(5.0 * mm, 0.0, 0.0) - (x + DVec3::Z) * mm, n, x), 2.0 * mm, 2.0 * mm, 10.0 * mm).unwrap();
        set_rust_boolean_only(true);
        let res = boolean(op, &[rod], &[tool], &BooleanOptions::default());
        let (path, why) = (last_boolean_path(), last_rust_decline());
        set_rust_boolean_only(false);
        assert_eq!(path, "rust", "{op:?}: {why}");
        let s = res.unwrap().shape;
        assert!(s.is_valid(), "{op:?}");
        let curves: Vec<Curve> = s.edges().iter().filter_map(|e| e.edge_curve().ok()).collect();
        let ellipses: Vec<(f64, f64)> = curves.iter().filter_map(|c| match *c {
            Curve::Ellipse { major_radius, minor_radius, .. } => Some((major_radius, minor_radius)),
            _ => None,
        }).collect();
        let circles = curves.iter().filter(|c| matches!(c, Curve::Circle { .. })).count();
        assert_eq!((ellipses.len(), circles), (1, 1), "{op:?}: {curves:?}");
        assert!((ellipses[0].0 - r / a.cos()).abs() < 1e-12 && (ellipses[0].1 - r).abs() < 1e-12, "{op:?}: {ellipses:?}");
        assert!((s.volume().unwrap() / (std::f64::consts::PI * r * r * 5.0 * mm) - 1.0).abs() < 1e-6, "{op:?}");
    }
}

/// Cylinders of one radius whose axes meet (cross-drilled holes, a boss across a bar): OCCT's two ellipses, its
/// curves on both cylinders; noshape's own Boolean takes them as OCCT, at right angles and slanted.
#[test]
fn brep_cross_drilled_holes_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    let mut why_not = Vec::new();
    for deg in [90.0f64, 60.0] {
        for (len, r2) in [(40.0, 4.0), (14.0, 4.0), (40.0, 3.0)] {
            for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
                let b = make_box_corners(DVec3::ZERO, DVec3::new(40.0, 20.0, 10.0) * mm).unwrap();
                let down = make_cylinder(&Plane::from_normal(DVec3::new(20.0, 10.0, -5.0) * mm, DVec3::Z), 4.0 * mm, 20.0 * mm, std::f64::consts::TAU).unwrap();
                let a = deg.to_radians();
                let d = DVec3::new(a.sin(), 0.0, a.cos());
                let base = DVec3::new(20.0, 10.0, 5.0) * mm - d * (len / 2.0) * mm;
                let across = make_cylinder(&Plane::from_normal(base, d), r2 * mm, len * mm, std::f64::consts::TAU).unwrap();
                let name = format!("{deg}° length {len} r {r2} {op:?}");
                let tools = [down, across];
                set_rust_boolean_only(true);
                let r = boolean(op, std::slice::from_ref(&b), &tools, &BooleanOptions::default());
                let (path, why) = (last_boolean_path(), last_rust_decline());
                set_rust_boolean_only(false);
                set_rust_boolean(Some(false));
                let o = boolean(op, &[b], &tools, &BooleanOptions::default());
                set_rust_boolean(None);
                if path != "rust" {
                    why_not.push(format!("{name}: {why}"));
                    continue;
                }
                taken += 1;
                let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o.unwrap()));
                assert!(d.is_empty(), "{name}: {d:?}");
            }
        }
    }
    // (Of other radii a curve of the fourth order, a common with several tools, the slanted long one's ends
    // inside a face: declined.)
    assert!(taken >= 6, "{taken} taken; declined: {why_not:#?}");
}

/// A plane along a cone's axis, off it (a slab's wall by a chamfer's cone, a pocket's side by a countersink):
/// OCCT's hyperbola, its curves on the plane and the cone; noshape's own Boolean takes them as OCCT.
#[test]
fn brep_hyperbolas_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    let mut why_not = Vec::new();
    for (y1, r1, r2) in [(9.0, 6.0, 2.0), (11.5, 6.0, 2.0), (13.0, 6.0, 2.0), (6.0, 2.0, 6.0), (14.0, 2.0, 6.0)] {
        for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
            let b = make_box_corners(DVec3::new(5.0, 0.0, 0.0) * mm, DVec3::new(35.0, y1, 10.0) * mm).unwrap();
            let cone = make_cone(&Plane::from_normal(DVec3::new(20.0, 10.0, 2.0) * mm, DVec3::Z), r1 * mm, r2 * mm, 6.0 * mm, std::f64::consts::TAU).unwrap();
            let name = format!("y {y1} r {r1}..{r2} {op:?}");
            set_rust_boolean_only(true);
            let r = boolean(op, std::slice::from_ref(&b), std::slice::from_ref(&cone), &BooleanOptions::default());
            let (path, why) = (last_boolean_path(), last_rust_decline());
            set_rust_boolean_only(false);
            set_rust_boolean(Some(false));
            let o = boolean(op, &[b], &[cone], &BooleanOptions::default());
            set_rust_boolean(None);
            if path != "rust" {
                why_not.push(format!("{name}: {why}"));
                continue;
            }
            taken += 1;
            let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o.unwrap()));
            assert!(d.is_empty(), "{name}: {d:?}");
        }
    }
    // (The common of the narrow box and the widening cone: two solids with a void, declined.)
    assert!(taken >= 14, "{taken} taken; declined: {why_not:#?}");
}

/// qa's RUST-MIRROR-NOTCH (P0): a notched cylinder, its notch (r2, 5 deep up from its bottom) cut by noshape's own
/// Boolean (the app's, recorded), fused with its mirror across x = 0, which fills the notch, then unified: the full
/// cylinder in 3 faces. (ShapeUpgrade_UnifySameDomain's result depended on where the cut's seamed wire starts, OCCT's
/// own order there only by luck, and it changed its input in place; the unify now checks the volume it keeps.)
#[test]
fn a_notched_cylinder_fused_with_its_mirror_unifies_whole() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let c = load(&dir, "ad14557ce79005e1").unwrap();
    set_rust_boolean_only(true);
    let r = boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    let path = last_boolean_path();
    set_rust_boolean_only(false);
    assert_eq!(path, "rust");
    let m = r.shape.transformed(&Transform::Mirror(Plane::from_normal(DVec3::ZERO, DVec3::X))).unwrap();
    let f = boolean(BooleanOp::Fuse, std::slice::from_ref(&r.shape), std::slice::from_ref(&m), &BooleanOptions::default()).unwrap();
    let u = unify_same_domain(&f.shape).unwrap();
    set_rust_boolean(None);
    let full = std::f64::consts::PI * 25.0 * 10.0 * 1e-9;
    for (what, s) in [("unified", &u.shape), ("fused, after the unify", &f.shape)] {
        let v = volume_properties(s).unwrap().mass;
        assert!((v - full).abs() < 1e-9 * full, "{what}: {v}");
    }
    assert_eq!(u.shape.count(ShapeType::Face), 3);
}

/// Free-form faces reach noshape's own Boolean as NURBS: the thread case's B-spline faces (degree 1 × 10, 290
/// poles), their edges' B-spline curves and curves on the faces, decoded as OCCT has them (points on the
/// surfaces at their (u, v), edge curves through their vertices, curves on faces onto the edges).
#[test]
fn brep_free_form_faces_arrive_as_occt_has_them() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep-freeform");
    let c = load(&dir, "8dc3e8d4da1ab5af").unwrap();
    let tool = &c.tools[0];
    let body = brep_body(tool).unwrap();
    assert!(!body.nurbs_surfaces.is_empty() && !body.pcurves.is_empty());
    let faces = tool.sub_shapes(ShapeType::Face);
    for (f, face) in body.faces.iter().enumerate() {
        let noshape_brep::Surface::Nurbs { index } = face.surface else { continue };
        let s = &body.nurbs_surfaces[index as usize];
        let [u0, u1, v0, v1] = faces[f].uv_bounds().unwrap();
        for k in 0..=8 {
            let (u, v) = (u0 + (u1 - u0) * k as f64 / 8.0, v0 + (v1 - v0) * (8 - k) as f64 / 8.0);
            let want = faces[f].point_at_uv(u, v).unwrap();
            assert!((s.at(u, v) - want).length() < 1e-12, "face {f} at ({u}, {v}): {} vs {want}", s.at(u, v));
        }
    }
    for e in &body.edges {
        if let noshape_brep::Curve::Nurbs { index, t0, t1 } = e.curve {
            let c = &body.nurbs_curves[index as usize];
            assert!((c.at(t0) - body.vertices[e.v[0] as usize]).length() < 1e-7 && (c.at(t1) - body.vertices[e.v[1] as usize]).length() < 1e-7);
        }
    }
    for p in &body.pcurves {
        let noshape_brep::Surface::Nurbs { index } = body.faces[p.face as usize].surface else { panic!("a curve on a face not NURBS") };
        let (s, c) = (&body.nurbs_surfaces[index as usize], &body.nurbs_curves[p.curve as usize]);
        let e = body.edges[p.edge as usize];
        for (t, v) in [(p.t0, e.v[0]), (p.t1, e.v[1])] {
            let uv = c.at(t);
            assert!((s.at(uv.x, uv.y) - body.vertices[v as usize]).length() < 1e-6, "edge {} on face {}", p.edge, p.face);
        }
    }
}

/// Free-form cases (tests/data/brep-freeform: a helical thread's B-spline faces against a cylinder): noshape's own
/// Boolean takes them with OCCT's own sections of the free-form faces and everything else its own, as OCCT. (Not
/// yet: the thread fused with a rod its helical edges lie on, a common it finds non-manifold.)
#[test]
fn brep_free_form_cases_match_occt() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep-freeform");
    let (n, accepted, bad, report) = replay(&dir);
    eprintln!("{report}");
    assert!(bad.is_empty(), "{} of {n} cases differ:\n{}", bad.len(), bad.join("\n"));
    assert!(accepted >= 1, "{accepted} of {n} taken:\n{report}");
}

/// A vase turned from a spline (a surface of revolution) cut by a prism with a spline side (a surface of extrusion):
/// noshape's own Boolean takes the two spline faces' sections from its own marcher (`march::own`), and its result is
/// the one with OCCT's sections, and OCCT's own Boolean's (volume within 1e-6 of it, the same faces).
#[test]
fn brep_own_sections_give_occts_result() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let cubic = |poles: Vec<DVec2>| Segment2d::BSpline { poles, weights: None, knots: vec![0.0, 1.0], mults: vec![4, 4], degree: 3, periodic: false };
    let side = cubic(vec![mm(20.0, 0.0), mm(28.0, 10.0), mm(14.0, 22.0), mm(20.0, 30.0)]);
    let profile = [Segment2d::Line { a: mm(0.0, 0.0), b: mm(20.0, 0.0) }, side, Segment2d::Line { a: mm(20.0, 30.0), b: mm(0.0, 30.0) }, Segment2d::Line { a: mm(0.0, 30.0), b: mm(0.0, 0.0) }];
    let vase = revolve(&make_face_2d(&Plane::xz(), &profile, &[]).unwrap(), DVec3::ZERO, DVec3::Z, std::f64::consts::TAU).unwrap().shape;
    let wavy = cubic(vec![mm(12.0, -30.0), mm(4.0, -10.0), mm(22.0, 10.0), mm(12.0, 30.0)]);
    let base = Plane::new(DVec3::new(0.0, 0.0, 0.005), DVec3::Z, DVec3::X);
    let outline = [wavy, Segment2d::Line { a: mm(12.0, 30.0), b: mm(40.0, 30.0) }, Segment2d::Line { a: mm(40.0, 30.0), b: mm(40.0, -30.0) }, Segment2d::Line { a: mm(40.0, -30.0), b: mm(12.0, -30.0) }];
    let prism = extrude(&make_face_2d(&base, &outline, &[]).unwrap(), DVec3::new(0.0, 0.0, 0.040)).unwrap().shape;
    let cut = |rust: Option<bool>, march: Option<bool>| {
        set_rust_boolean_only(rust == Some(true));
        set_rust_boolean(rust);
        set_boolean_march(march);
        let r = boolean(BooleanOp::Cut, std::slice::from_ref(&vase), std::slice::from_ref(&prism), &BooleanOptions::default());
        let marched = last_marched();
        set_rust_boolean_only(false);
        set_rust_boolean(None);
        set_boolean_march(None);
        let r = r.unwrap_or_else(|e| panic!("rust {rust:?} march {march:?}: {e} ({})", last_rust_decline())).shape;
        assert!(r.is_valid(), "rust {rust:?} march {march:?}: invalid");
        (r.volume().unwrap(), r.count(ShapeType::Face), marched)
    };
    let (ours, theirs, occt) = (cut(Some(true), Some(true)), cut(Some(true), Some(false)), cut(Some(false), None));
    assert!(ours.2 >= 1, "no pair marched");
    assert_eq!(theirs.2, 0);
    for (what, x) in [("with OCCT's sections", theirs), ("OCCT's Boolean", occt)] {
        assert!((ours.0 - x.0).abs() <= 1e-6 * x.0.abs(), "volume {} vs {} {what}", ours.0, x.0);
        assert_eq!(ours.1, x.1, "faces vs {what}");
    }
}

/// A thread waiting for its Boolean's workers takes another task of the pool's meanwhile, a Boolean too (two ribs of one
/// feature): the first has its sections still after it. It had lost them and was declined, OCCT building it instead, as
/// the scheduler picked (c2-parting-line-draft's Rib 2, built otherwise in a third of the regenerations).
#[test]
fn a_boolean_keeps_its_sections_while_its_thread_takes_another() {
    use rayon::prelude::*;
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let cubic = |poles: Vec<DVec2>| Segment2d::BSpline { poles, weights: None, knots: vec![0.0, 1.0], mults: vec![4, 4], degree: 3, periodic: false };
    let line = |a: DVec2, b: DVec2| Segment2d::Line { a, b };
    let side = cubic(vec![mm(20.0, 0.0), mm(28.0, 10.0), mm(14.0, 22.0), mm(20.0, 30.0)]);
    let profile = [line(mm(0.0, 0.0), mm(20.0, 0.0)), side, line(mm(20.0, 30.0), mm(0.0, 30.0)), line(mm(0.0, 30.0), mm(0.0, 0.0))];
    let vase = revolve(&make_face_2d(&Plane::xz(), &profile, &[]).unwrap(), DVec3::ZERO, DVec3::Z, std::f64::consts::TAU).unwrap().shape;
    let prism = |way: f64| {
        let base = Plane::new(DVec3::new(0.0, 0.0, 0.005), DVec3::Z, DVec3::X * way);
        let wavy = cubic(vec![mm(12.0, -30.0), mm(4.0, -10.0), mm(22.0, 10.0), mm(12.0, 30.0)]);
        let outline = [wavy, line(mm(12.0, 30.0), mm(40.0, 30.0)), line(mm(40.0, 30.0), mm(40.0, -30.0)), line(mm(40.0, -30.0), mm(12.0, -30.0))];
        extrude(&make_face_2d(&base, &outline, &[]).unwrap(), DVec3::new(0.0, 0.0, 0.040)).unwrap().shape
    };
    let tools = [prism(1.0), prism(-1.0)];
    let cut = || {
        set_rust_boolean_only(true);
        let r = boolean(BooleanOp::Cut, std::slice::from_ref(&vase), &tools, &BooleanOptions::default());
        let (why, marched) = (last_rust_decline(), last_marched());
        set_rust_boolean_only(false);
        let r = r.unwrap_or_else(|e| panic!("declined: {why} ({e})"));
        assert!(marched >= 2, "{marched} pairs marched: no workers to wait for");
        r.shape.to_bin_bytes(false).unwrap()
    };
    let alone = cut();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(8).build().unwrap();
    let many: Vec<bool> = pool.install(|| (0..64).into_par_iter().with_max_len(1).map(|_| cut() == alone).collect());
    assert!(many.iter().all(|&same| same), "{} of {} differ", many.iter().filter(|&&same| !same).count(), many.len());
}

/// A cone (a countersink's frustum) cut by a plane at an angle to its axis, through it off the axis: an ellipse
/// whose centre is off the axis; noshape's own Boolean takes them as OCCT.
#[test]
fn brep_cones_cut_at_an_angle_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    let mut why_not = Vec::new();
    for (deg, off) in [(20.0f64, 0.0), (20.0, 1.0), (40.0, 0.5)] {
        let cone = make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 5.0 * mm, 2.0 * mm, 10.0 * mm, std::f64::consts::TAU).unwrap();
        let a = deg.to_radians();
        let d = DVec3::new(a.sin(), 0.0, a.cos());
        // A big box whose top, tilted, crosses the cone at 5 mm.
        let top = DVec3::new(off, 0.0, 5.0) * mm;
        let block = make_box_corners(DVec3::new(-20.0, -20.0, -40.0) * mm, DVec3::ZERO).unwrap();
        let tool = block.transformed(&Transform::frame_to_frame(&Plane::from_normal(DVec3::ZERO, DVec3::Z), &Plane::from_normal(top, d))).unwrap();
        for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
            let name = format!("{deg}° {off} mm {op:?}");
            set_rust_boolean_only(true);
            let r = boolean(op, std::slice::from_ref(&cone), std::slice::from_ref(&tool), &BooleanOptions::default());
            let (path, why) = (last_boolean_path(), last_rust_decline());
            set_rust_boolean_only(false);
            set_rust_boolean(Some(false));
            let o = boolean(op, std::slice::from_ref(&cone), std::slice::from_ref(&tool), &BooleanOptions::default());
            set_rust_boolean(None);
            if path != "rust" {
                why_not.push(format!("{name}: {why}"));
                continue;
            }
            taken += 1;
            let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o.unwrap()));
            assert!(d.is_empty(), "{name}: {d:?}");
        }
    }
    eprintln!("{taken} taken; declined: {why_not:#?}");
    assert!(taken >= 9, "{taken} taken; declined: {why_not:#?}");
}

/// A 45° cone (a countersink's) cut by a plane at 45° to its axis, along one of its rulings: a parabola; noshape's
/// own Boolean takes them as OCCT.
#[test]
fn brep_cones_cut_along_a_ruling_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    let mut why_not = Vec::new();
    // (The last through the cone's apex, which the frustum doesn't reach: touching it along the ruling; its fuse
    // declines.)
    for (off, up) in [(0.0f64, 2.0f64), (0.5, 1.5), (0.0, 5.0)] {
        let cone = make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 5.0 * mm, 1.0 * mm, 4.0 * mm, std::f64::consts::TAU).unwrap();
        let a = 45f64.to_radians();
        let d = DVec3::new(a.sin(), 0.0, a.cos());
        let top = DVec3::new(off, 0.0, up) * mm;
        let block = make_box_corners(DVec3::new(-20.0, -20.0, -40.0) * mm, DVec3::new(20.0, 20.0, 0.0) * mm).unwrap();
        let tool = block.transformed(&Transform::frame_to_frame(&Plane::from_normal(DVec3::ZERO, DVec3::Z), &Plane::from_normal(top, d))).unwrap();
        for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
            let name = format!("{off} mm, {up} mm {op:?}");
            set_rust_boolean_only(true);
            let r = boolean(op, std::slice::from_ref(&cone), std::slice::from_ref(&tool), &BooleanOptions::default());
            let (path, why) = (last_boolean_path(), last_rust_decline());
            set_rust_boolean_only(false);
            set_rust_boolean(Some(false));
            let o = boolean(op, std::slice::from_ref(&cone), std::slice::from_ref(&tool), &BooleanOptions::default());
            set_rust_boolean(None);
            if path != "rust" {
                why_not.push(format!("{name}: {why}"));
                continue;
            }
            taken += 1;
            let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o.unwrap()));
            assert!(d.is_empty(), "{name}: {d:?}");
        }
    }
    eprintln!("{taken} taken; declined: {why_not:#?}");
    assert!(taken >= 8, "{taken} taken; declined: {why_not:#?}");
}

/// Booleans on a part that already has a tilted hole (its rims ellipses, the argument's own): a pocket next to
/// it, a slot across it, a second tilted hole; noshape's own Boolean takes them as OCCT.
#[test]
fn brep_parts_with_tilted_holes_match_occt() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut taken = 0;
    let mut why_not = Vec::new();
    for deg in [20.0f64, 45.0] {
        let plate = make_box_corners(DVec3::ZERO, DVec3::new(40.0, 20.0, 10.0) * mm).unwrap();
        let a = deg.to_radians();
        let d = DVec3::new(0.0, -a.sin(), a.cos());
        let hole = make_cylinder(&Plane::from_normal(DVec3::new(15.0, 10.0, 5.0) * mm - d * 20.0 * mm, d), 4.0 * mm, 40.0 * mm, std::f64::consts::TAU).unwrap();
        set_rust_boolean(Some(false));
        let part = boolean(BooleanOp::Cut, &[plate], &[hole], &BooleanOptions::default()).unwrap().shape;
        set_rust_boolean(None);
        let tools = [
            ("pocket", make_box_corners(DVec3::new(25.0, 5.0, 6.0) * mm, DVec3::new(35.0, 15.0, 11.0) * mm).unwrap()),
            ("slot", make_box_corners(DVec3::new(5.0, 8.0, 7.0) * mm, DVec3::new(30.0, 12.0, 11.0) * mm).unwrap()),
            ("boss", make_box_corners(DVec3::new(5.0, 2.0, 10.0) * mm, DVec3::new(12.0, 18.0, 14.0) * mm).unwrap()),
            ("hole", make_cylinder(&Plane::from_normal(DVec3::new(30.0, 10.0, 5.0) * mm - d * 20.0 * mm, d), 3.0 * mm, 40.0 * mm, std::f64::consts::TAU).unwrap()),
        ];
        for (what, tool) in tools {
            for op in [BooleanOp::Fuse, BooleanOp::Cut, BooleanOp::Common] {
                let name = format!("{deg}° {what} {op:?}");
                set_rust_boolean_only(true);
                let r = boolean(op, std::slice::from_ref(&part), std::slice::from_ref(&tool), &BooleanOptions::default());
                let (path, why) = (last_boolean_path(), last_rust_decline());
                set_rust_boolean_only(false);
                set_rust_boolean(Some(false));
                let o = boolean(op, std::slice::from_ref(&part), std::slice::from_ref(&tool), &BooleanOptions::default());
                set_rust_boolean(None);
                if path != "rust" {
                    why_not.push(format!("{name}: {why}"));
                    continue;
                }
                taken += 1;
                let d = Summary::of(&r.unwrap()).differences(&Summary::of(&o.unwrap()));
                assert!(d.is_empty(), "{name}: {d:?}");
            }
        }
    }
    // (All of them.)
    assert!(taken >= 24, "{taken} taken; declined: {why_not:#?}");
}

/// asm-isaac-ball e54410's Extrude 22 (recorded): two blocks fused onto a part from a sketch about 2 um off, leaving
/// steps 1.2 and 2 um high between the faces either side. Live (Parasolid, 1e-5 m) drops them: 14 faces, no edge
/// under 1e-5 m; so does ours, its volume as it was.
#[test]
fn steps_of_a_few_microns_from_a_sketch_off_by_two_are_dropped() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let c = load(&dir, "6dc4464f40a8b0b2").unwrap();
    let r = boolean(c.op, &c.objects, &c.tools, &c.opts).unwrap();
    let u = unify_same_domain(&r.shape).unwrap().shape;
    assert_eq!(u.count(ShapeType::Face), 14);
    let short: Vec<f64> = u.edges().iter().filter_map(|e| e.edge_info().ok()).map(|i| i.length).filter(|&l| l <= 1e-5).collect();
    assert!(short.is_empty(), "{short:?}");
    let v = volume_properties(&u).unwrap().mass;
    assert!(u.is_valid() && (v - 950.513e-9).abs() < 0.02e-9, "{v}");
}

/// The marcher (`noshape_brep::march`, not used by the Boolean yet) against OCCT on every pair of free-form faces, an
/// object's and a tool's, whose boxes meet, over the corpora in NOSHAPE_BOOL_CORPORA (`:`-separated; or
/// NOSHAPE_BOOL_CORPUS; NOSHAPE_BREP_ONLY=<name> one case): OCCT's sections of the two faces
/// (`face_pair_sections`: what the Boolean gets) against ours. A pair matches where each of 65 points along each of
/// OCCT's curves and of ours that is on both faces (the stretches the Boolean keeps) is within 1 µm of the other's
/// curves; none where neither has such a point. Points within 10 µm of an edge of each face count apart: OCCT keeps or
/// drops a section along both faces' edges by whether its marching finds it (same faces kept in one case, dropped in
/// another), so a pair whose sections differ only there, or that ours declines as `OnEdges`, is its own family. Prints
/// the pairs that differ (and why), then the counts and both times.
#[test]
#[ignore = "T2: the Boolean corpora (outside the repo, NOSHAPE_BOOL_CORPORA)"]
fn free_sections_vs_occt() {
    use noshape_brep::freeform::FreeSurface;
    use noshape_brep::march;
    const NEAR: f64 = 1e-6;
    let dirs = std::env::var("NOSHAPE_BOOL_CORPORA").or_else(|_| std::env::var("NOSHAPE_BOOL_CORPUS")).unwrap_or_default();
    let only = std::env::var("NOSHAPE_BREP_ONLY").ok();
    let mut seen: HashSet<String> = HashSet::new();
    const ALONG: f64 = 1e-5;
    let (mut pairs, mut empty, mut matched, mut differ, mut occt_failed) = (0usize, 0usize, 0usize, 0usize, 0usize);
    // (Pairs whose sections, ours or OCCT's, all run along an edge of each face: OCCT keeps or drops those by whether
    // its marching finds them.)
    let mut on_edges = 0usize;
    // (Edges as polylines of 1024 pieces, and a point's distance to the nearest piece: OCCT's edge distance gave false
    // gaps.)
    let polylines = |edges: &[Shape]| -> Vec<Vec<DVec3>> {
        edges
            .iter()
            .filter_map(|e| {
                let info = e.edge_info().ok()?;
                (0..=1024).map(|k| e.point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 1024.0).ok()).collect()
            })
            .collect()
    };
    let near = |lines: &[Vec<DVec3>], p: DVec3| {
        lines.iter().flat_map(|l| l.windows(2)).fold(f64::INFINITY, |m, w| {
            let ab = w[1] - w[0];
            let t = if ab.length_squared() > 0.0 { ((p - w[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            m.min((w[0] + ab * t - p).length())
        })
    };
    let mut fails: BTreeMap<String, usize> = BTreeMap::new();
    // (Per family, the two surfaces' kinds: pairs, both none, along both faces' edges, matched, differ, declined, and
    // ours / OCCT's ms over the matched, then over all compared.)
    let mut family: BTreeMap<String, ([usize; 6], f64, f64, f64, f64)> = BTreeMap::new();
    // (Each compared pair: OCCT's ms, ours, the pair, its family and how it came out; the slowest for OCCT printed.)
    let mut slow: Vec<(f64, f64, String, String, &str)> = Vec::new();
    // (Ours and OCCT's ms: over the pairs matched with curves, and over all compared.)
    let (mut ms_matched, mut ms_all) = ((0.0f64, 0.0f64), (0.0f64, 0.0f64));
    let (mut worst, mut worst_at) = (0.0f64, String::new());
    type Side = Vec<(usize, Shape, march::Face, BoundingBox)>;
    let side = |args: &[Shape]| -> Side {
        let mut out = Vec::new();
        for a in args {
            let Ok(body) = brep_body(a) else { continue };
            for (i, f) in a.faces().into_iter().enumerate() {
                let Some(d) = march::face_domain(&body, i) else { continue };
                let Ok(bb) = f.bounding_box(false) else { continue };
                out.push((i, f, d, bb));
            }
        }
        out
    };
    for dir in dirs.split(':').filter(|d| !d.is_empty()).map(Path::new) {
        for name in cases(dir) {
            if only.as_ref().is_some_and(|o| *o != name) || !seen.insert(name.clone()) {
                continue;
            }
            let Some(c) = load(dir, &name) else { continue };
            let (objs, tools) = (side(&c.objects), side(&c.tools));
            for (ia, fa, da, ba) in &objs {
                for (ib, fb, db, bb) in &tools {
                    if (ba.min - DVec3::splat(NEAR)).cmpgt(bb.max).any() || (bb.min - DVec3::splat(NEAR)).cmpgt(ba.max).any() {
                        continue;
                    }
                    pairs += 1;
                    let fam = family.entry(march::family(&da.s, &db.s)).or_default();
                    fam.0[0] += 1;
                    let t = Instant::now();
                    let occt = face_pair_sections(fa, fb);
                    let t_occt = t.elapsed().as_secs_f64() * 1e3;
                    let t = Instant::now();
                    let ours = march::sections(da.domain(), db.domain());
                    let t_ours = t.elapsed().as_secs_f64() * 1e3;
                    let Ok(occt) = occt else {
                        occt_failed += 1;
                        continue;
                    };
                    fam.3 += t_ours;
                    fam.4 += t_occt;
                    let at = format!("{name} a{ia} b{ib}");
                    let fam_name = march::family(&da.s, &db.s);
                    let edges = occt.edges();
                    let ours = match ours {
                        Ok(o) => o,
                        Err(march::Fail::OnEdges) => {
                            on_edges += 1;
                            fam.0[2] += 1;
                            slow.push((t_occt, t_ours, at, fam_name, "along edges"));
                            continue;
                        }
                        Err(e) => {
                            slow.push((t_occt, t_ours, at, fam_name, if matches!(e, march::Fail::Tangent) { "ours tangent" } else if matches!(e, march::Fail::Coincident) { "ours coincident" } else { "ours failed" }));
                            *fails.entry(format!("{e:?}")).or_default() += 1;
                            fam.0[5] += 1;
                            eprintln!("  {name} a{ia} b{ib}: ours {e:?} ({t_ours:.1} ms), OCCT {} curves ({t_occt:.1} ms)", edges.len());
                            continue;
                        }
                    };
                    // (Each side's points on both faces (the stretches the Boolean keeps; either side's sections run on
                    // past the faces) against the other's.)
                    let on_both = |p: DVec3| fa.contains_point(p, 1e-7).unwrap_or(false) && fb.contains_point(p, 1e-7).unwrap_or(false);
                    let (rims_a, rims_b) = (polylines(&fa.edges()), polylines(&fb.edges()));
                    let along = |p: DVec3| near(&rims_a, p) <= ALONG && near(&rims_b, p) <= ALONG;
                    // (d: over all points on both faces; d1, d2: those off the faces' edges.)
                    let (mut d1, mut n1, mut n_along, mut d) = (0.0f64, 0, 0, 0.0f64);
                    for e in &edges {
                        let Ok(info) = e.edge_info() else { continue };
                        for k in 0..=64 {
                            let Ok(p) = e.point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 64.0) else { continue };
                            if !on_both(p) {
                                continue;
                            }
                            let off = ours.iter().map(|s| s.curve.param_of(p).1).fold(f64::INFINITY, f64::min);
                            d = d.max(off);
                            if along(p) {
                                n_along += 1;
                                continue;
                            }
                            n1 += 1;
                            d1 = d1.max(off);
                        }
                    }
                    // (Where ours are off OCCT's polylines: against their curves, nearest found from the polylines' points
                    // by a golden-section search between their neighbours (a polyline's chords sag up to 6e-4 off a long
                    // loop's curve, 9b7f4446 a0 b0), moved onto the section (OCCT's curves are its approximations, off it
                    // by up to a millimetre there; 68 um off the sphere, 990256f0 a0 b0): each point projected onto either
                    // surface in turn, from the nearest of ours' parameters.)
                    let lines = polylines(&edges);
                    let ours_pts: Vec<(DVec3, bool)> = ours
                        .iter()
                        .flat_map(|s| (0..=64).map(move |k| s.curve.at(s.t0 + (s.t1 - s.t0) * k as f64 / 64.0)))
                        .filter(|&p| on_both(p))
                        .map(|p| (p, along(p)))
                        .collect();
                    let seeds: Vec<(DVec3, DVec2, DVec2)> = ours.iter().flat_map(|s| (0..=64).map(move |k| s.t0 + (s.t1 - s.t0) * k as f64 / 64.0).map(move |t| (s.curve.at(t), s.on[0].at(t).truncate(), s.on[1].at(t).truncate()))).collect();
                    let onto_section = |p: DVec3| {
                        let Some(&(_, mut sa, mut sb)) = seeds.iter().min_by(|x, y| (x.0 - p).length().total_cmp(&(y.0 - p).length())) else { return p };
                        let mut q = p;
                        for _ in 0..64 {
                            sa = da.s.param_of(q, sa, da.uv).0;
                            sb = db.s.param_of(da.s.at(sa.x, sa.y), sb, db.uv).0;
                            q = db.s.at(sb.x, sb.y);
                        }
                        q
                    };
                    let spans: Vec<(&Shape, f64, f64)> = edges.iter().filter_map(|e| e.edge_info().ok().map(|i| (e, i.first_param, i.last_param))).collect();
                    let off_curves = |p: DVec3| {
                        let mut best = (f64::INFINITY, 0, 0);
                        for (i, l) in lines.iter().enumerate() {
                            for (j, q) in l.iter().enumerate() {
                                let d = (*q - p).length();
                                if d < best.0 {
                                    best = (d, i, j);
                                }
                            }
                        }
                        let Some(&(e, f, l)) = spans.get(best.1) else { return best.0 };
                        let at = |t: f64| e.point_at(t).map(|q| (onto_section(q) - p).length()).unwrap_or(f64::INFINITY);
                        let t_of = |j: usize| f + (l - f) * j as f64 / 1024.0;
                        let (mut lo, mut hi) = (t_of(best.2.saturating_sub(1)), t_of((best.2 + 1).min(1024)));
                        let g = 0.5 * (5f64.sqrt() - 1.0);
                        for _ in 0..48 {
                            let (x, y) = (hi - g * (hi - lo), lo + g * (hi - lo));
                            if at(x) < at(y) {
                                hi = y;
                            } else {
                                lo = x;
                            }
                        }
                        at(0.5 * (lo + hi))
                    };
                    let (mut d2, mut n2) = (0.0f64, 0);
                    for &(p, on_edges) in &ours_pts {
                        let mut off = near(&lines, p);
                        if off > NEAR {
                            off = off.min(off_curves(p));
                        }
                        d = d.max(off);
                        if on_edges {
                            n_along += 1;
                            continue;
                        }
                        n2 += 1;
                        d2 = d2.max(off);
                    }
                    ms_all.0 += t_ours;
                    ms_all.1 += t_occt;
                    let how = if n1 == 0 && n2 == 0 && n_along == 0 { "none" } else if d > NEAR && d1 <= NEAR && d2 <= NEAR { "along edges" } else if d <= NEAR { "matched" } else { "DIFFER" };
                    slow.push((t_occt, t_ours, at, fam_name, how));
                    if n1 == 0 && n2 == 0 && n_along == 0 {
                        empty += 1;
                        fam.0[1] += 1;
                    } else if d > NEAR && d1 <= NEAR && d2 <= NEAR {
                        on_edges += 1;
                        fam.0[2] += 1;
                    } else if d <= NEAR {
                        matched += 1;
                        fam.0[3] += 1;
                        fam.1 += t_ours;
                        fam.2 += t_occt;
                        if d > worst {
                            (worst, worst_at) = (d, format!("{name} a{ia} b{ib}"));
                        }
                        ms_matched.0 += t_ours;
                        ms_matched.1 += t_occt;
                    } else {
                        differ += 1;
                        fam.0[4] += 1;
                        eprintln!("  {name} a{ia} b{ib} ({}): ours {} curves ({t_ours:.1} ms), OCCT {} ({t_occt:.1} ms): OCCT's off ours {d1:.1e}, ours off OCCT's {d2:.1e}", march::family(&da.s, &db.s), ours.len(), edges.len());
                        // (NOSHAPE_BREP_DIFF=1: where ours end, on both faces' boxes, and where OCCT's do.)
                        if std::env::var_os("NOSHAPE_BREP_DIFF").is_some() {
                            let kind = |f: &FreeSurface| match f {
                                FreeSurface::Nurbs(n) => format!("nurbs {}x{} deg {}x{}", n.nu, n.nv, n.udegree, n.vdegree),
                                FreeSurface::Torus { .. } => "torus".into(),
                                FreeSurface::Sphere { .. } => "sphere".into(),
                                FreeSurface::Extrusion { .. } => "extrusion".into(),
                                FreeSurface::Revolution { .. } => "revolution".into(),
                            };
                            eprintln!("    a {} {:?}, b {} {:?}", kind(&da.s), da.uv, kind(&db.s), db.uv);
                            for s in &ours {
                                let (qa, qb) = (|t: f64| s.on[0].at(t).truncate(), |t: f64| s.on[1].at(t).truncate());
                                // (The least sine between the two normals along it: how near touching.)
                                let sine = (0..=32)
                                    .map(|k| {
                                        let t = s.t0 + (s.t1 - s.t0) * k as f64 / 32.0;
                                        let (a, b) = (qa(t), qb(t));
                                        let (ea, eb) = (da.s.derivs(a.x, a.y), db.s.derivs(b.x, b.y));
                                        ea[1].cross(ea[2]).normalize().cross(eb[1].cross(eb[2]).normalize()).length()
                                    })
                                    .fold(f64::INFINITY, f64::min);
                                let (mut in_a, mut in_b, mut in_both) = (0, 0, 0);
                                for k in 0..=64 {
                                    let p = s.curve.at(s.t0 + (s.t1 - s.t0) * k as f64 / 64.0);
                                    let (x, y) = (fa.contains_point(p, 1e-7).unwrap_or(false), fb.contains_point(p, 1e-7).unwrap_or(false));
                                    in_a += x as usize;
                                    in_b += y as usize;
                                    in_both += (x && y) as usize;
                                }
                                eprintln!("    ours{} sine {sine:.1e} {:?} a {:?} b {:?} -> {:?} a {:?} b {:?}; of 65 points in a {in_a}, in b {in_b}, in both {in_both}", if s.closed { " closed" } else { "" }, s.curve.at(s.t0), qa(s.t0), qb(s.t0), s.curve.at(s.t1), qa(s.t1), qb(s.t1));
                            }
                            for e in &edges {
                                if let Ok((p, q)) = e.endpoints() {
                                    eprintln!("    OCCT {p:?} -> {q:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "free x free pairs {pairs}: both none {empty}, differ only along both faces' edges {on_edges}, matched {matched} (worst {worst:.1e}, {worst_at}), differ {differ}, ours failed {fails:?}, OCCT failed {occt_failed}\n\
         times: matched with curves ours {:.0} ms vs OCCT {:.0} ms; all compared ours {:.0} ms vs OCCT {:.0} ms (OCCT: the Boolean's own per-pair sections, as made ahead)",
        ms_matched.0, ms_matched.1, ms_all.0, ms_all.1
    );
    for (f, (n, ours, occt, ours_all, occt_all)) in &family {
        eprintln!("family {f}: pairs {}, both none {}, along edges {}, matched {} (ours {ours:.0} ms, OCCT {occt:.0} ms), differ {}, declined {}; all ours {ours_all:.0} ms, OCCT {occt_all:.0} ms", n[0], n[1], n[2], n[3], n[4], n[5]);
    }
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (t_occt, t_ours, at, fam, how) in slow.iter().take(25) {
        eprintln!("slowest for OCCT: {at} ({fam}): OCCT {t_occt:.1} ms, ours {t_ours:.1} ms, {how}");
    }
    assert!(pairs > 0, "no pair measured (NOSHAPE_BOOL_CORPORA)");
}

#[test]
fn brep_kept_where_occt_remakes_is_relabelled() {
    let r = |k: &str, p: [i64; 3]| (k.to_string(), p);
    let same = r("arg1 Face3 Generated Face", [5, 5, 5]);
    let ours = vec![r("arg0 Edge1 Kept Edge", [0, 0, -4500]), r("arg0 Face2 Kept Face", [10, 20, 30]), same.clone(), r("arg1 Solid0 Deleted Unknown", [0, 0, 0])];
    let occt = vec![r("arg0 Edge1 Modified Edge", [1, 0, -4500]), r("arg0 Face2 Modified Face", [10, 21, 30]), same.clone()];
    assert_eq!(kept_relabelled(&ours, &occt), Some(3));
    // Elsewhere (3 µm off), the other way round (shared_relabelled's), or another record: differing.
    let far = vec![r("arg0 Edge1 Modified Edge", [3, 0, -4500]), r("arg0 Face2 Modified Face", [10, 20, 30]), same.clone()];
    assert_eq!(kept_relabelled(&ours, &far), None);
    assert_eq!(kept_relabelled(&occt, &ours), None);
    let other = vec![r("arg0 Edge1 Generated Edge", [0, 0, -4500]), r("arg0 Face2 Modified Face", [10, 20, 30]), same];
    assert_eq!(kept_relabelled(&ours, &other), None);
    // The same records: nothing to relabel.
    assert_eq!(kept_relabelled(&occt, &occt), None);
}
