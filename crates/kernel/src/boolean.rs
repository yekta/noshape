//! Booleans, split, imprint, unify, sections and curve projection.

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::construct::{edges_to_wires, make_plane_face, require_nonempty};
use crate::error::Result;
use crate::ffi::ffi;
use crate::geom::{Plane, p3};
use crate::history::OpResult;
use crate::shape::{Shape, ck, vec_to_list};

/// Boolean operation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BooleanOp {
    /// Union.
    Fuse,
    /// Subtract tools from objects.
    Cut,
    /// Intersection.
    Common,
}

/// Gluing option of the OCCT boolean engine (speeds up shapes that only touch
/// on coincident faces).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Glue {
    #[default]
    Off,
    Shift,
    Full,
    /// GlueShift where it is right: kept only when the fused volume is the
    /// sum of the inputs' (they merely touch), else the boolean runs again
    /// without glue. For patterns, whose instances usually stand on a face.
    ShiftChecked,
    /// For a cut by tools lying in the part, their faces on its faces (a face pattern's copies of a hole through a
    /// tube's wall): GlueShift, kept only when the part loses each tool's whole volume, else the cut runs again
    /// without glue.
    InsideChecked,
}

/// Options for [`boolean`] and [`split`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BooleanOptions {
    /// Fuzzy tolerance (0 = exact).
    pub fuzzy: f64,
    pub glue: Glue,
    /// Post-process with ShapeUpgrade_UnifySameDomain (merges coplanar /
    /// co-cylindrical faces and collinear edges). The history is composed
    /// through the unification, so merged faces show up as `Modified` from
    /// every contributing input face.
    pub unify: bool,
    /// Run the boolean in parallel.
    pub parallel: bool,
    /// Oriented bounding boxes for the interference pre-tests.
    #[serde(default)]
    pub obb: bool,
    /// At the working scale (`set_working_scale`): OCCT's Booleans of curved faces that coincide (a round's
    /// region on the faces it rounds) are several times faster there than in metres.
    #[serde(default)]
    pub scaled: bool,
    /// The tools touch one another on the target (a blend's pieces along a chain meet at its edges' vertices): never
    /// cut one tool at a time, where the second tool's cut always changes what the first left.
    #[serde(default)]
    pub tools_touch: bool,
    /// The caller looks for edges a cut left open and cuts again its own way (a blend, by its radius' tolerance): such a
    /// cut comes back as it is, neither tried again nor an error.
    #[serde(default)]
    pub takes_open: bool,
    /// The caller judges a cut itself ([`right_cut`]): it comes back as it is, neither tried again nor an error.
    #[serde(default)]
    pub unjudged: bool,
}

impl Default for BooleanOptions {
    fn default() -> Self {
        BooleanOptions { fuzzy: 0.0, glue: Glue::Off, unify: false, parallel: true, obb: false, scaled: false, tools_touch: false, takes_open: false, unjudged: false }
    }
}

impl BooleanOptions {
    fn ffi(&self) -> ffi::BoolOpts {
        ffi::BoolOpts {
            fuzzy: self.fuzzy,
            glue: match self.glue {
                Glue::Off => 0,
                Glue::Shift => 1,
                Glue::Full => 2,
                Glue::ShiftChecked => 3,
                Glue::InsideChecked => 4,
            },
            unify: self.unify,
            parallel: self.parallel,
            obb: self.obb,
            scaled: self.scaled,
            tools_touch: self.tools_touch,
        }
    }
}

/// One feature's late declines of noshape's Boolean, each with its op and number of objects: the feature's like cuts
/// (its pattern of tools the same or another size) go straight to OCCT's. Late: found only after OCCT's sections, which
/// OCCT then makes again (a spline shaft's 8 to 32 cutters, a cutter cone's seam end merged off its line: 0.3 s a cut).
/// Never kept past the feature: what an earlier one, even a deleted one, had declined would pick the kernel of the next,
/// and the same feature list gave another part than after reopening.
#[derive(Clone, Default)]
pub struct DeclineScope(std::sync::Arc<std::sync::Mutex<Vec<(BooleanOp, usize)>>>);

const LATE_DECLINES: [&str; 8] = ["a seam off a ruling", "two edges leave a vertex in one direction", "an arc across a cylinder's seam", "a piece across its surface's seam angle", "an invalid result", "a short section from a corner", "an exception inside it", "a degenerate edge off its face"];

std::thread_local! {
    static DECLINE_SCOPE: std::cell::RefCell<Option<DeclineScope>> = const { std::cell::RefCell::new(None) };
    static UNION_UNLIKE: std::cell::Cell<Option<UnionUnlike>> = const { std::cell::Cell::new(None) };
}

impl DeclineScope {
    /// This thread's, if any (to carry onto another thread: a custom feature's FeatureScript runs on its own).
    pub fn current() -> Option<DeclineScope> {
        DECLINE_SCOPE.with(|d| d.borrow().clone())
    }

    /// Runs `f` with this thread's Booleans kept in and read from this scope.
    pub fn run<R>(&self, f: impl FnOnce() -> R) -> R {
        struct Restore(Option<DeclineScope>);
        impl Drop for Restore {
            fn drop(&mut self) {
                DECLINE_SCOPE.with(|d| *d.borrow_mut() = self.0.take());
            }
        }
        let _restore = Restore(DECLINE_SCOPE.with(|d| d.borrow_mut().replace(self.clone())));
        f()
    }
}

/// Boolean of several objects with several tools
/// (BRepAlgoAPI_Fuse/Cut/Common with SetArguments/SetTools, non-destructive).
/// History args: objects in order, then tools.
pub fn boolean(op: BooleanOp, objects: &[Shape], tools: &[Shape], opts: &BooleanOptions) -> Result<OpResult> {
    let Some(DeclineScope(declined)) = DeclineScope::current() else { return boolean_once(op, objects, tools, opts) };
    let key = (op, objects.len());
    let skip = declined.lock().is_ok_and(|v| v.contains(&key));
    if !skip {
        let r = boolean_once(op, objects, tools, opts);
        if crate::last_boolean_path() != "rust" && LATE_DECLINES.contains(&crate::last_rust_decline().as_str())
            && let Ok(mut v) = declined.lock()
        {
            v.push(key);
        }
        return r;
    }
    let mode = crate::brep_bridge::rust_boolean_mode();
    crate::set_rust_boolean(Some(false));
    let r = boolean_once(op, objects, tools, opts);
    crate::set_rust_boolean(mode);
    r
}

/// OCCT's Boolean settings from the environment (read here, where the process environment is current on every
/// platform), set before each OCCT Boolean, split or up-to extrude: the first of a session may be any of them.
pub(crate) fn occt_bop_settings() {
    // The memory budget (NOSHAPE_BOOLEAN_MEMORY_MB, MB of growth; the kernel's
    // default otherwise: 8 GB on every machine).
    ffi::set_memory_budget_mb(std::env::var("NOSHAPE_BOOLEAN_MEMORY_MB").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    // OCCT's booleans in parallel (NOSHAPE_BOP_PARALLEL; serial by default):
    // likewise.
    // OCCT patch 0004's pair intersections on the thread pool (on;
    // NOSHAPE_BOP_PAIRS_PARALLEL=0: off; always serial inside a CPU budget).
    ffi::set_bop_pairs_parallel(std::env::var("NOSHAPE_BOP_PAIRS_PARALLEL").map_or(true, |v| v.trim() != "0"));
    ffi::set_bop_parallel(match PARALLEL_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => std::env::var_os("NOSHAPE_BOP_PARALLEL").is_some(),
    });
    // NOSHAPE_OCCT_THREADS=n: OCCT's thread pool size (scaling and
    // determinism runs, BOOLEAN-SPEEDUP phase 0).
    static THREADS: std::sync::Once = std::sync::Once::new();
    THREADS.call_once(|| {
        if let Some(n) = std::env::var("NOSHAPE_OCCT_THREADS").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
            ffi::set_occt_threads(n);
        }
    });
}

/// For each tool, the earlier tool it is a copy of in the same place, with its sub-shapes (vertices, edges, faces) as
/// that one's indices: matched by their boxes, each to one alone; else None.
fn copies_of_earlier(tools: &[Shape]) -> Vec<Option<(usize, [Vec<u32>; 3])>> {
    const KINDS: [crate::ShapeType; 3] = [crate::ShapeType::Vertex, crate::ShapeType::Edge, crate::ShapeType::Face];
    let near = |a: &crate::geom::BoundingBox, b: &crate::geom::BoundingBox| (a.min - b.min).abs().max_element() <= 1e-9 && (a.max - b.max).abs().max_element() <= 1e-9;
    let mut out = vec![None; tools.len()];
    if tools.len() < 2 {
        return out;
    }
    let boxes: Vec<Option<crate::geom::BoundingBox>> = tools.iter().map(|t| t.bounding_box(false).ok()).collect();
    // (Their sub-shapes' boxes, of those whose box another's matches.)
    let mut subs: Vec<Option<[Vec<crate::geom::BoundingBox>; 3]>> = vec![None; tools.len()];
    let sub_boxes = |i: usize, subs: &mut [Option<[Vec<crate::geom::BoundingBox>; 3]>]| {
        if subs[i].is_none() {
            subs[i] = Some(KINDS.map(|k| tools[i].sub_shapes(k).iter().filter_map(|x| x.bounding_box(false).ok()).collect()));
        }
    };
    for j in 1..tools.len() {
        let Some(bj) = &boxes[j] else { continue };
        for i in 0..j {
            if out[i].is_some() || !boxes[i].as_ref().is_some_and(|bi| near(bi, bj)) {
                continue;
            }
            sub_boxes(i, &mut subs);
            sub_boxes(j, &mut subs);
            let (Some(si), Some(sj)) = (&subs[i], &subs[j]) else { continue };
            // (Each of the earlier one's sub-shapes to the later one's at its place, that one alone there.)
            let matched: Option<Vec<Vec<u32>>> = (0..3)
                .map(|k| {
                    if si[k].len() != sj[k].len() || si[k].len() != tools[i].count(KINDS[k]) || sj[k].len() != tools[j].count(KINDS[k]) {
                        return None;
                    }
                    let mut used = vec![false; sj[k].len()];
                    si[k].iter()
                        .map(|b| {
                            let mut at = sj[k].iter().enumerate().filter(|(_, c)| near(b, c)).map(|(q, _)| q);
                            let q = at.next()?;
                            (at.next().is_none() && !std::mem::replace(&mut used[q], true)).then_some(q as u32)
                        })
                        .collect()
                })
                .collect();
            if let Some(m) = matched
                && let Ok([v, e, f]) = <[Vec<u32>; 3]>::try_from(m)
            {
                out[j] = Some((i, [v, e, f]));
                break;
            }
        }
    }
    out
}

fn boolean_once(op: BooleanOp, objects: &[Shape], tools: &[Shape], opts: &BooleanOptions) -> Result<OpResult> {
    require_nonempty(objects, "boolean objects")?;
    require_nonempty(tools, "boolean tools")?;
    // Tools that are copies of an earlier one in the same place (an extrude of five overlaid copies of one region: the
    // infento assembly's Extrude 42, OCCT 5.5 s on its five sprockets on the Mac, 0.75 on one): left out, each given
    // the earlier one's history.
    let copies = copies_of_earlier(tools);
    if copies.iter().any(Option::is_some) {
        let kept: Vec<usize> = (0..tools.len()).filter(|&i| copies[i].is_none()).collect();
        let fewer: Vec<Shape> = kept.iter().map(|&i| tools[i].clone()).collect();
        let mut r = boolean_once(op, objects, &fewer, opts)?;
        let n = objects.len() as u32;
        for h in &mut r.history.records {
            if h.arg >= n {
                h.arg = n + kept[(h.arg - n) as usize] as u32;
            }
        }
        let mut more = Vec::new();
        for (j, c) in copies.iter().enumerate() {
            let Some((i, map)) = c else { continue };
            for h in r.history.records.iter().filter(|h| h.arg == n + *i as u32) {
                // (A solid, shell or wire: the copy's own where each has one alone.)
                let q = match h.input_kind {
                    crate::ShapeType::Vertex => map[0].get(h.input_index as usize).copied(),
                    crate::ShapeType::Edge => map[1].get(h.input_index as usize).copied(),
                    crate::ShapeType::Face => map[2].get(h.input_index as usize).copied(),
                    k => (tools[*i].count(k) == 1 && tools[j].count(k) == 1).then_some(h.input_index),
                };
                if let Some(q) = q {
                    more.push(crate::history::HistoryRecord { arg: n + j as u32, input_index: q, ..*h });
                }
            }
        }
        r.history.records.extend(more);
        let own = |i: usize| i.checked_sub(objects.len()).map_or(i, |i| objects.len() + kept[i]);
        UNION_UNLIKE.set(UNION_UNLIKE.get().map(|w| UnionUnlike { face: own(w.face), other: own(w.other), ..w }));
        return Ok(r);
    }
    UNION_UNLIKE.set(None);
    let code = match op {
        BooleanOp::Fuse => 0,
        BooleanOp::Cut => 1,
        BooleanOp::Common => 2,
    };
    let a = vec_to_list(objects);
    let t = vec_to_list(tools);
    occt_bop_settings();
    let run = || Ok(OpResult::from_ffi(ck(ffi::op_boolean(code, &a, &t, &opts.ffi()))?));
    let mut res = match crate::bool_corpus::recording() {
        Some(dir) => crate::bool_corpus::record(&dir, op, objects, tools, opts, run),
        None => run(),
    }?;
    if let [face, other, at @ ..] = &ffi::last_union_unlike()[..]
        && let Ok(at) = <[f64; 3]>::try_from(at)
    {
        log::warn!("a union isn't its {} inputs together where {face} and {other} meet, at {at:?} m", objects.len() + tools.len());
        UNION_UNLIKE.set(Some(UnionUnlike { face: *face as usize, other: *other as usize, at }));
    }
    if op == BooleanOp::Cut && !opts.unjudged {
        // A cut that can't be right (core's fillet setbacks of user flow 3: OCCT's results took nothing, or 53 mm³ where
        // the tool met 9.5, all valid to its checker): ours again by OCCT's, then either again with a fuzzy tolerance,
        // else an error. OCCT's also along sampled lines.
        let mut ours = crate::last_boolean_path() == "rust";
        let wrong = |r: &OpResult, lines: usize| impossible_cut(objects, tools, r).or_else(|| (lines > 0 && cut_differs(objects, tools, &r.shape, lines)).then_some("the cut isn't its object less its tools"));
        let judged = |r: &OpResult, lines: usize| wrong(r, lines).filter(|why| !(opts.takes_open && *why == LEFT_OPEN));
        let mut bad = judged(&res, if ours { 0 } else { 16 });
        if bad.is_some() && ours {
            let mode = crate::brep_bridge::rust_boolean_mode();
            crate::set_rust_boolean(Some(false));
            let again = run();
            crate::set_rust_boolean(mode);
            res = again?;
            ours = false;
            bad = judged(&res, 16);
        }
        // A cut OCCT got wrong, leaving a solid of no volume or a copy of a tool (c2-impeller-loft's Fillet 47: its
        // cutters' torus grazing the floor of a 2 mm wide boss, the part left with tool-shaped voids and the tools
        // beside it), or the above: again with a fuzzy tolerance, up to 50 um and only here, the first right result kept.
        // (Not where a tool folds through itself, a chamfer wider than its face: no tolerance unfolds it, and the three
        // tries took 0.7 s of cli-suppress-stall's Chamfer 6 to the same error.)
        let folded = || bad.is_some() && tools.iter().any(|t| t.self_intersects());
        if opts.fuzzy == 0.0 && (bad.is_some() || (!ours && wrong_cut(objects, tools, &res.shape))) && !folded() {
            for fuzzy in [1e-6, 1e-5, 5e-5] {
                if let Ok(r) = ck(ffi::op_boolean(code, &a, &t, &BooleanOptions { fuzzy, ..*opts }.ffi())).map(OpResult::from_ffi)
                    && !wrong_cut(objects, tools, &r.shape)
                    && (bad.is_none() || r.shape.is_valid())
                    && wrong(&r, 96).is_none()
                {
                    return Ok(r);
                }
            }
        }
        if let Some(why) = bad {
            return Err(crate::KernelError::OperationFailed(why.into()));
        }
    }
    // A fuse of solids that comes back without a solid (OCCT on a tool that
    // only touches the part: a face blend's curvature filler on the elliptic
    // boss, live 11850.416 mm³): again with OCCT's glue, kept only when the
    // inputs merely touched, i.e. the volumes add up.
    let solids = |l: &[Shape]| l.iter().all(|x| x.count(crate::ShapeType::Solid) > 0);
    if op == BooleanOp::Fuse && opts.glue == Glue::Off && res.shape.count(crate::ShapeType::Solid) == 0 && solids(objects) && solids(tools) {
        let glued = BooleanOptions { glue: Glue::Shift, ..*opts };
        // The volumes only for a glued solid, the plain estimates first to rule out a clear miss (two exact ones of a
        // 59-face part took 1 s of c2-impeller-loft's Move face 1, whose glued fuse had no solid either).
        if let Ok(g) = ck(ffi::op_boolean(code, &a, &t, &glued.ffi())).map(OpResult::from_ffi)
            && g.shape.count(crate::ShapeType::Solid) > 0
        {
            let adds_up = |vol: &dyn Fn(&Shape) -> Result<f64>, tol: f64| {
                let sum: f64 = objects.iter().chain(tools).filter_map(|x| vol(x).ok()).sum();
                vol(&g.shape).is_ok_and(|v| (v - sum).abs() <= tol * sum.abs())
            };
            if adds_up(&crate::props::volume_estimate, 1e-2) && adds_up(&|x: &Shape| x.volume(), 1e-6) {
                return Ok(g);
            }
        }
    }
    Ok(res)
}

/// A split without a fuzzy tolerance whose result grew a vertex's tolerance past 100x its own in the inputs: once more
/// at a fuzzy 0.5 um, kept when valid and grown no more. (c2-impeller-loft's split-54 on the Mac: a sheet grazing an
/// edge, 1.93e-7 off it for 0.21 mm against 2e-7 of tolerance; the crossing at the far end merged into the vertex at the
/// near one, 1e-7 to 2.1e-4, where Linux's order of the same input kept it apart.) Not Booleans: the gate's corpora kept
/// none of their ~58 retries, and each cost a fuzzy Boolean (qa's cli-fillet-segv Fillet 4: 2.3 s more to fail). Each
/// retry is a line on stderr with NOSHAPE_TOLERANCE_RETRY_LOG set (the gate counts them).
fn keep_tolerances(res: OpResult, objects: &[Shape], tools: &[Shape], opts: &BooleanOptions, again: impl FnOnce(&BooleanOptions) -> Result<OpResult>) -> OpResult {
    if opts.fuzzy != 0.0 {
        return res;
    }
    let inputs = vec_to_list(&[objects, tools].concat());
    let growth = |r: &OpResult| ffi::vertex_tolerance_growth(r.shape.raw(), &inputs).unwrap_or(1.0);
    let grew = growth(&res);
    if grew <= 100.0 {
        return res;
    }
    let retry = again(&BooleanOptions { fuzzy: 5e-7, ..*opts }).ok().filter(|r| r.shape.is_valid() && growth(r) <= 100.0);
    if std::env::var_os("NOSHAPE_TOLERANCE_RETRY_LOG").is_some() {
        eprintln!("tolerance retry: a vertex grown {grew:.0}x, {}", if retry.is_some() { "kept" } else { "dropped" });
    }
    retry.unwrap_or(res)
}

/// Why a cut of solids by solids can't be right, whichever kernel made it (None: nothing against it): an edge left open
/// where the inputs have none; more volume than its object; more taken than the tools' volume; or a face of a tool in
/// it, and not of the object too, though less went than 0.1 um off such faces.
pub fn impossible_cut(objects: &[Shape], tools: &[Shape], res: &OpResult) -> Option<&'static str> {
    let solids = |l: &[Shape]| !l.is_empty() && l.iter().all(|x| x.count(crate::ShapeType::Solid) > 0);
    if !solids(objects) || !solids(tools) {
        return None;
    }
    let open = |s: &Shape| ffi::solid_has_open_edge(s.raw()).unwrap_or(false);
    if open(&res.shape) && !objects.iter().chain(tools).any(open) {
        return Some(LEFT_OPEN);
    }
    let object = if objects.len() == 1 { objects[0].clone() } else { Shape::compound(objects) };
    // (Of several objects each can lose the tools: they may overlap. A tool's volume by its box where that settles it.)
    let each = objects.iter().map(|o| o.count(crate::ShapeType::Solid)).sum::<usize>() as f64;
    let sizes: Vec<DVec3> = tools.iter().map(|t| t.bounding_box(false).map(|b| b.size())).collect::<Result<_>>().ok()?;
    // What the tools' faces moved by a micrometre hold, at most: solids alike but for a tolerance cut to nothing, rightly.
    let slack = sizes.iter().map(|d| 2e-6 * (d.x * d.y + d.y * d.z + d.z * d.x)).sum::<f64>();
    if tools.iter().map(|t| t.count(crate::ShapeType::Face)).sum::<usize>() > MOST_CHANGED_FACES {
        return None;
    }
    let within = |eps: f64| crate::props::volume_change_within(&object, &res.shape, eps, MOST_CHANGED_FACES).ok()?;
    let tools_volume = |vol: &dyn Fn(&Shape) -> Result<f64>| tools.iter().map(|t| vol(t).ok().filter(|v| *v > 0.0)).sum::<Option<f64>>();
    let of_tool = |t: &Shape, eps: f64| crate::props::volume_change_within(&Shape::compound(&[]), t, eps, MOST_CHANGED_FACES);
    let of_tools = std::cell::LazyCell::new(|| tool_faces(objects.len() as u32, res));
    // (By quick integrals first, a tenth of the exact ones' time: nearly every cut is far from each of the three.)
    let (change, error) = within(0.0)?;
    let took = -change / each;
    let quick = |t: &Shape| Ok(of_tool(t, 0.0)?.map_or(0.0, |v| v.0));
    // (The tools' by a few points a face where it took clearly less than that: a quarter of the time.)
    let least = || tools.iter().map(|t| of_tool(t, -1.0).ok()?.map(|v| v.0 - v.1)).sum::<Option<f64>>();
    let too_much = || took > slack && least().is_none_or(|m| took > m) && tools_volume(&quick).is_none_or(|m| took > m * (1.0 + 1e-3) + slack);
    let area = std::cell::LazyCell::new(|| if of_tools.is_empty() { Some(0.0) } else { crate::props::area_estimate(&Shape::compound(&of_tools)).ok() });
    let nothing = || change.abs() - error <= slack && area.is_some_and(|area| change.abs() - error < 1e-7 * area);
    if change <= slack && !too_much() && !nothing() {
        return None;
    }
    let (change, error) = within(1e-3)?;
    // (By the whole volumes before a cut is called wrong: a free-form face's quick integral can be off by more than it says.)
    let gone = || Some(object.volume().ok()? - res.shape.volume().ok()?);
    if change - error > slack
        && crate::props::volume_estimate(&object).is_ok_and(|v| v > 0.0 && change - error > 1e-6 * v)
        && gone().is_some_and(|g| -g > slack)
    {
        return Some("the cut added volume");
    }
    let taken = (-change - error) / each;
    if taken > slack
        && tools_volume(&crate::props::volume_estimate).is_none_or(|m| taken > 0.9 * m)
        && tools_volume(&|t: &Shape| t.volume()).is_some_and(|m| gone().is_some_and(|g| taken.min(g / each) > m * (1.0 + 1e-3) + slack))
    {
        return Some("the cut took away more than its tools' volume");
    }
    if change.abs() + error > slack {
        return None;
    }
    area.is_some_and(|area| change.abs() + error < 1e-7 * area).then_some("the cut has a tool's face but took nothing away")
}

/// Whether nothing speaks against a cut of `objects` by `tools`, as [`boolean`] judges one by OCCT.
pub fn right_cut(objects: &[Shape], tools: &[Shape], res: &OpResult) -> bool {
    impossible_cut(objects, tools, res).is_none() && !cut_differs(objects, tools, &res.shape, 16) && !wrong_cut(objects, tools, &res.shape)
}

const LEFT_OPEN: &str = "the cut left an open edge";

/// Past this many changed faces, or tools' faces, a cut's volume isn't judged (10000 of a knurl took seconds, a gear's 264 of
/// B-splines as long as their cut).
const MOST_CHANGED_FACES: usize = 120;

/// The faces of a Boolean's result that come from its tools and from no object (a tool only touching one shares its face).
fn tool_faces(objects: u32, res: &OpResult) -> Vec<Shape> {
    let of = |tool: bool| {
        let faces = res.history.records.iter().filter(move |h| h.output_kind == crate::ShapeType::Face && h.input_kind == crate::ShapeType::Face && (h.arg >= objects) == tool);
        faces.map(|h| h.output_index).collect::<std::collections::BTreeSet<u32>>()
    };
    let only: Vec<u32> = of(true).difference(&of(false)).copied().collect();
    if only.is_empty() {
        return Vec::new();
    }
    let faces = res.shape.faces();
    only.iter().filter_map(|&i| faces.get(i as usize).cloned()).collect()
}

/// Whether a cut's result isn't its objects less its tools along lines through where they meet: `lines` of them (one a
/// tool up to 48), 96 where an edge of it bounds one face only or once one goes into the result and never out (a gap between its faces OCCT's checker lets by; two
/// such are none by chance). A stretch over 0.1 mm that differs, its middle over 0.05 mm from every face, counts alone.
pub fn cut_differs(objects: &[Shape], tools: &[Shape], res: &Shape, lines: usize) -> bool {
    let solids = |l: &[Shape]| !l.is_empty() && l.iter().all(|x| x.count(crate::ShapeType::Solid) > 0);
    if !solids(objects) || !solids(tools) {
        return false;
    }
    let boxes = |l: &[Shape]| l.iter().map(|x| x.bounding_box(false)).collect::<Result<Vec<_>>>();
    let (Ok(of_objects), Ok(of_tools)) = (boxes(objects), boxes(tools)) else { return false };
    let meets: Vec<(DVec3, DVec3)> = of_tools
        .iter()
        .flat_map(|t| of_objects.iter().map(|o| (t.min.max(o.min), t.max.min(o.max))))
        .filter(|(lo, hi)| (hi - lo).min_element() > 0.0)
        .collect();
    let Some(whole) = of_objects.iter().chain(&of_tools).copied().reduce(|a, b| crate::BoundingBox { min: a.min.min(b.min), max: a.max.max(b.max) }) else { return false };
    if meets.is_empty() {
        return false;
    }
    let reach = 1.01 * whole.diagonal();
    let results = res.solids();
    let lines = if res.open_edges().is_ok_and(|n| n > 0) { lines.max(96) } else { lines };
    let (mut most, mut leaks) = (meets.len().clamp(lines, lines.max(48)), 0);
    let mut i = 0;
    while i < most {
        let (lo, hi) = meets[if meets.len() <= most { i % meets.len() } else { i * meets.len() / most }];
        i += 1;
        let at = |base: usize| radical_inverse(i, base);
        let through = lo + (hi - lo) * DVec3::new(at(2), at(3), at(5));
        let (z, turn) = (2.0 * at(7) - 1.0, std::f64::consts::TAU * at(11));
        let round = (1.0 - z * z).sqrt();
        let dir = DVec3::new(round * turn.cos(), round * turn.sin(), z);
        match line_through(BooleanOp::Cut, objects, tools, &results, through - dir * reach, dir, 2.0 * reach) {
            LineThrough::Differs => return true,
            LineThrough::Leaks if leaks > 0 => return true,
            LineThrough::Leaks => (leaks, most) = (1, most.max(96)),
            LineThrough::Agrees => {}
        }
    }
    false
}

/// Whether a Boolean's result isn't what its operation makes of its objects and tools, along lines through the middles of up to `most` of the inputs'
/// faces where they meet: a skin lost behind one (GOGGLES-BOOLEANS), or an input laid into the other uncut (such a line
/// goes into the result twice).
pub fn result_differs(op: BooleanOp, objects: &[Shape], tools: &[Shape], res: &Shape, most: usize) -> bool {
    let solids = |l: &[Shape]| !l.is_empty() && l.iter().all(|x| x.count(crate::ShapeType::Solid) > 0);
    if !solids(objects) || !solids(tools) {
        return false;
    }
    let boxes = |l: &[Shape]| l.iter().map(|x| x.bounding_box(false)).collect::<Result<Vec<_>>>();
    let (Ok(of_objects), Ok(of_tools)) = (boxes(objects), boxes(tools)) else { return false };
    let Some(whole) = of_objects.iter().chain(&of_tools).copied().reduce(|a, b| crate::BoundingBox { min: a.min.min(b.min), max: a.max.max(b.max) }) else { return false };
    let reach = 1.01 * whole.diagonal();
    let results = res.solids();
    let near = |s: &Shape, others: &[crate::BoundingBox]| -> Vec<Shape> {
        let meets = |f: &Shape| f.bounding_box(false).is_ok_and(|b| others.iter().any(|o| (b.max.min(o.max) - b.min.max(o.min)).min_element() >= 0.0));
        s.faces().into_iter().filter(meets).collect()
    };
    let mut faces: Vec<Shape> = tools.iter().flat_map(|t| near(t, &of_objects)).collect();
    faces.extend(objects.iter().flat_map(|o| near(o, &of_tools)));
    let n = faces.len().min(most);
    (0..n).any(|i| {
        let Some((middle, normal)) = middle_of(&faces[i * faces.len() / n]) else { return false };
        // (Off the normal: along it a line may lie in the walls beside the face.)
        let dir = (normal + 0.21 * normal.any_orthonormal_vector() + 0.13 * normal.cross(normal.any_orthonormal_vector())).normalize();
        !matches!(line_through(op, objects, tools, &results, middle - dir * reach, dir, 2.0 * reach), LineThrough::Agrees)
    })
}

/// A point inside a face, the nearest of a few to the middle of its parameters, and its normal there.
fn middle_of(face: &Shape) -> Option<(DVec3, DVec3)> {
    let [u0, u1, v0, v1] = face.uv_bounds().ok()?;
    (1..=12).find_map(|i| {
        let at = |base: usize| if i == 1 { 0.5 } else { radical_inverse(i, base) };
        let (u, v) = (u0 + (u1 - u0) * at(2), v0 + (v1 - v0) * at(3));
        face.contains_uv(u, v, 1e-7).unwrap_or(false).then(|| Some((face.point_at_uv(u, v).ok()?, face.normal_at_uv(u, v).ok()?)))?
    })
}

enum LineThrough {
    /// (Or it can't tell.)
    Agrees,
    /// In and out of the objects and the tools, but not of the result.
    Leaks,
    Differs,
}

fn line_through(op: BooleanOp, objects: &[Shape], tools: &[Shape], results: &[Shape], from: DVec3, dir: DVec3, len: f64) -> LineThrough {
    let within = |l: &[Shape]| {
        let each: Vec<Stretches> = l.iter().map(|x| stretches_inside(x, from, dir, len)).collect();
        if each.iter().any(|s| matches!(s, Stretches::Unknown)) {
            return Stretches::Unknown;
        }
        let mut all = Vec::new();
        for s in each {
            match s {
                Stretches::In(v) => all.extend(v),
                s => return s,
            }
        }
        Stretches::In(all)
    };
    let (Stretches::In(o), Stretches::In(t)) = (within(objects), within(tools)) else { return LineThrough::Agrees };
    let r = match within(results) {
        Stretches::In(r) => r,
        Stretches::Unknown => return LineThrough::Agrees,
        Stretches::Unclosed => return LineThrough::Leaks,
    };
    let wanted = |o: bool, t: bool| match op {
        BooleanOp::Fuse => o || t,
        BooleanOp::Cut => o && !t,
        BooleanOp::Common => o && t,
    };
    // A union in which a stretch lies in two of its solids, or twice in one.
    let twice = || {
        let mut by_start = r.clone();
        by_start.sort_by(|a, b| a.0.total_cmp(&b.0));
        by_start.windows(2).any(|w| w[0].1.min(w[1].1) - w[1].0 > 1e-4)
    };
    if op == BooleanOp::Fuse && twice() {
        return LineThrough::Leaks;
    }
    let mut ends: Vec<f64> = o.iter().chain(&t).chain(&r).flat_map(|s| [s.0, s.1]).collect();
    ends.sort_by(f64::total_cmp);
    let differs = ends.windows(2).filter(|w| w[1] - w[0] > 1e-4).any(|w| {
        let mid = 0.5 * (w[0] + w[1]);
        let on = |l: &[(f64, f64)]| l.iter().any(|s| s.0 < mid && mid < s.1);
        let (in_o, in_t, in_r) = (on(&o), on(&t), on(&r));
        let sure = |l: &[Shape], inside: bool| {
            let class: Vec<_> = l.iter().map(|x| x.classify_point(from + dir * mid, 5e-5).unwrap_or(crate::PointClass::Unknown)).collect();
            let known = class.iter().all(|c| matches!(c, crate::PointClass::Inside | crate::PointClass::Outside));
            known && class.contains(&crate::PointClass::Inside) == inside
        };
        in_r != wanted(in_o, in_t) && sure(objects, in_o) && sure(tools, in_t) && sure(results, in_r)
    });
    if differs { LineThrough::Differs } else { LineThrough::Agrees }
}

enum Stretches {
    In(Vec<(f64, f64)>),
    /// It grazes a face or runs through an edge.
    Unknown,
    /// It goes in and not out, or out and not in.
    Unclosed,
}

/// The stretches of a line inside a solid (one within another where the solid lies over itself).
fn stretches_inside(s: &Shape, from: DVec3, dir: DVec3, len: f64) -> Stretches {
    let Ok(hits) = s.line_crossings(from, dir, len) else { return Stretches::Unknown };
    if hits.iter().any(|&(_, way, on_edge)| way == 0 || on_edge) {
        return Stretches::Unknown;
    }
    let mut out = Vec::new();
    let mut starts = Vec::new();
    for (t, way, _) in hits {
        if way > 0 {
            starts.push(t);
        } else {
            let Some(start) = starts.pop() else { return Stretches::Unclosed };
            out.push((start, t));
        }
    }
    if starts.is_empty() { Stretches::In(out) } else { Stretches::Unclosed }
}

/// `i`'s digits in `base` mirrored about the point: evenly spread in 0..1.
fn radical_inverse(mut i: usize, base: usize) -> f64 {
    let (mut at, mut place) = (0.0, 1.0);
    while i > 0 {
        place /= base as f64;
        at += place * (i % base) as f64;
        i /= base;
    }
    at
}

/// Whether a cut's result has more solids than its objects and one of them is nothing (a sliver of no volume) or a
/// copy of a tool (its volume and centre).
fn wrong_cut(objects: &[Shape], tools: &[Shape], res: &Shape) -> bool {
    let solids = res.solids();
    if solids.len() <= objects.iter().map(|o| o.count(crate::ShapeType::Solid)).sum() {
        return false;
    }
    let props = |s: &Shape| Some((crate::props::volume_estimate(s).ok()?, crate::props::volume_centre_estimate(s).ok()?));
    let got: Vec<(f64, DVec3)> = solids.iter().filter_map(props).collect();
    let largest = got.iter().map(|p| p.0.abs()).fold(0.0, f64::max);
    let size = largest.cbrt();
    let tools: Vec<(f64, DVec3)> = tools.iter().filter(|t| t.count(crate::ShapeType::Solid) == 1).filter_map(props).collect();
    got.iter().any(|&(v, c)| v.abs() < 1e-9 * largest || tools.iter().any(|&(tv, tc)| (v - tv).abs() <= 1e-4 * tv.abs() && c.distance(tc) <= 1e-4 * size))
}

/// Runs `f` with this thread's [`section`]s limited to `steps` of work each (OCCT's checks of its break hook and
/// progress indicator, run serially: the same count on every machine and load); past it they fail with "section took
/// too much work". For checks that must give up the same way everywhere (std's collision detection).
pub fn with_section_work<T>(steps: u64, f: impl FnOnce() -> T) -> T {
    struct Restore(u64);
    impl Drop for Restore {
        fn drop(&mut self) {
            ffi::set_section_work(self.0);
        }
    }
    let _restore = Restore(ffi::set_section_work(steps));
    f()
}

/// Runs `f` with this thread's kernel work bounded by `steps` (OCCT's break-hook and progress checks, its pairs serial):
/// past it the kernel's steps stop as if cancelled. Also whether it was spent: the same answer on a fast or a busy
/// machine, unlike a deadline (docs/TESTS.md "Budgets"). NOSHAPE_WORK_TRACE=1 prints the steps under `what`.
pub fn with_work<T>(what: &str, steps: u64, f: impl FnOnce() -> T) -> (T, bool) {
    let (r, used) = with_work_counted(what, steps, f);
    (r, used > steps)
}

/// [`with_work`], returning the steps taken.
pub fn with_work_counted<T>(what: &str, steps: u64, f: impl FnOnce() -> T) -> (T, u64) {
    struct End<'a>(&'a std::cell::Cell<u64>);
    impl Drop for End<'_> {
        fn drop(&mut self) {
            self.0.set(ffi::work_end());
        }
    }
    let used = std::cell::Cell::new(0);
    ffi::work_begin(steps);
    let r = {
        let _end = End(&used);
        f()
    };
    let used = used.get();
    if std::env::var_os("NOSHAPE_WORK_TRACE").is_some() {
        eprintln!("work: {what} {used} steps{}", if used > steps { " (spent)" } else { "" });
    }
    (r, used)
}

/// The steps of work the last [`section`] under [`with_section_work`] took on this thread.
pub fn last_section_work() -> u64 {
    ffi::last_section_work()
}

/// Runs `f` with this thread's [`section`]s limited to `seconds` of CPU
/// each (they fail with "section took too long" past it): for checks that
/// may give up (std's collision detection in editing logic).
pub fn with_call_budget<T>(seconds: f64, f: impl FnOnce() -> T) -> T {
    struct Restore(f64);
    impl Drop for Restore {
        fn drop(&mut self) {
            ffi::set_call_budget(self.0);
        }
    }
    let _restore = Restore(ffi::set_call_budget(seconds));
    f()
}

/// Runs `f` with this thread's blends, drafts, shells and face deletions
/// limited to `seconds` (they fail with "... took too long" past it): tests
/// of the budgets on every platform.
pub fn with_blend_budget<T>(seconds: f64, f: impl FnOnce() -> T) -> T {
    struct Restore(f64);
    impl Drop for Restore {
        fn drop(&mut self) {
            ffi::set_blend_budget(self.0);
        }
    }
    let _restore = Restore(ffi::set_blend_budget(seconds));
    f()
}

/// 0: NOSHAPE_BOP_PARALLEL decides; 1: serial; 2: parallel.
static PARALLEL_OVERRIDE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// OCCT's Booleans in parallel (`Some(true)`), serial (`Some(false)`) or as
/// NOSHAPE_BOP_PARALLEL says (`None`), for the whole process (tests comparing
/// both).
pub fn set_parallel_booleans(on: Option<bool>) {
    PARALLEL_OVERRIDE.store(on.map_or(0, |v| if v { 2 } else { 1 }), std::sync::atomic::Ordering::Relaxed);
}

/// The way this thread's last [`boolean`] went: "occt", or the fast path that
/// built it ("on_face", "through_holes", "fuse_slabs", "cut_slabs",
/// "trimmed", "by_faces").
pub fn last_boolean_path() -> String {
    ffi::last_boolean_path()
}

/// Two inputs of a union (counted through its objects, then its tools) that didn't come out joined at `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnionUnlike {
    pub face: usize,
    pub other: usize,
    pub at: [f64; 3],
}

/// Where this thread's last Boolean, a union, still isn't its inputs together after every try; its body is kept.
pub fn last_union_unlike() -> Option<UnionUnlike> {
    UNION_UNLIKE.get()
}

/// With NOSHAPE_KERNEL_PROFILE set: prints the kernel calls made since the
/// last mark under `label` (one feature's) and starts counting again; an empty `label` only starts again.
pub fn kernel_profile_mark(label: &str) {
    ffi::kernel_profile_mark(label)
}

/// The kernel profile on or off from now on, as NOSHAPE_KERNEL_PROFILE=1 sets it (a bench profiling only its
/// timed part).
pub fn set_kernel_profile(on: bool) {
    ffi::set_kernel_profile(on)
}

/// Ends the process with `code` at once, without the exit handlers and static destructors: threads still in the
/// kernel (a tab's or an assembly's regeneration, a mesh) would run on its state torn down under them, a heap
/// corruption (qa's QUIT-ABORT-DOCK). Stdout and the kernel profile are flushed first.
pub fn exit_now(code: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    ffi::exit_now(code);
    unreachable!("exit_now returned")
}

/// Run `f` with `flag` as this thread's boolean cancel flag: once it is set,
/// a running [`boolean`] stops inside OCCT or noshape's Boolean and fails
/// with "cancelled", as do the budgeted ops (blends, shells) and OCCT's math
/// through the break hook (a stale regeneration releases its thread within
/// ~100 ms).
pub fn with_cancel<R>(flag: &std::sync::atomic::AtomicBool, f: impl FnOnce() -> R) -> R {
    thread_local!(static CURRENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
    // Restores the previous flag, also when `f` panics.
    struct Restore(usize);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.with(|c| c.set(self.0));
            ffi::set_thread_cancel(self.0);
            noshape_brep::set_thread_cancel(self.0);
        }
    }
    let addr = flag.as_ptr() as usize;
    let _restore = Restore(CURRENT.with(|c| c.replace(addr)));
    ffi::set_thread_cancel(addr);
    noshape_brep::set_thread_cancel(addr);
    f()
}

/// Runs `f` stopping this thread's kernel operations after `seconds` (they fail as cancelled) or when the
/// [`with_cancel`] flag it runs under is set; also whether the deadline passed. For work that can hang (an operation on
/// a dense surface: AGENTS.md "background work that can hang has a timeout"). Only where running out fails the feature:
/// a bound that picks another route is [`with_work`]'s, the same on every machine.
pub fn with_deadline<R>(seconds: f64, f: impl FnOnce() -> R) -> (R, bool) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    // (No time at all: stopped from the start, at the work's first check.)
    let stop = Arc::new(AtomicBool::new(seconds <= 0.0));
    let timed_out = Arc::new(AtomicBool::new(seconds <= 0.0));
    // SAFETY (below): the outer flag outlives the `with_cancel` call around this one, so it outlives the watcher,
    // which ends before this returns.
    let outer = noshape_brep::thread_cancel();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let watcher = {
        let (stop, timed_out) = (stop.clone(), timed_out.clone());
        std::thread::spawn(move || {
            let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds);
            loop {
                match wait.recv_timeout(std::time::Duration::from_millis(50)) {
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    _ => return,
                }
                let cancelled = outer != 0 && unsafe { &*(outer as *const AtomicBool) }.load(Ordering::Relaxed);
                let late = std::time::Instant::now() >= until;
                if cancelled || late {
                    timed_out.store(late && !cancelled, Ordering::Relaxed);
                    stop.store(true, Ordering::Relaxed);
                    return;
                }
            }
        })
    };
    let r = with_cancel(&stop, f);
    drop(done);
    let _ = watcher.join();
    (r, timed_out.load(Ordering::Relaxed))
}

/// Whether this thread runs under a [`with_cancel`] flag that is set (a cancelled regeneration: what's left of an
/// operation that came back just before is skipped).
pub fn thread_cancelled() -> bool {
    let f = noshape_brep::thread_cancel();
    // SAFETY: the flag outlives the `with_cancel` call that set it on this thread.
    f != 0 && unsafe { &*(f as *const std::sync::atomic::AtomicBool) }.load(std::sync::atomic::Ordering::Relaxed)
}

/// `a ∪ b`.
pub fn fuse(a: &Shape, b: &Shape) -> Result<OpResult> {
    boolean(BooleanOp::Fuse, std::slice::from_ref(a), std::slice::from_ref(b), &BooleanOptions::default())
}

/// `a − b`.
pub fn cut(a: &Shape, b: &Shape) -> Result<OpResult> {
    boolean(BooleanOp::Cut, std::slice::from_ref(a), std::slice::from_ref(b), &BooleanOptions::default())
}

/// `a ∩ b`.
pub fn common(a: &Shape, b: &Shape) -> Result<OpResult> {
    boolean(BooleanOp::Common, std::slice::from_ref(a), std::slice::from_ref(b), &BooleanOptions::default())
}

/// `a ∩ b`, an error instead of an empty result the kernel isn't sure of (a tolerance of one of them wide enough to
/// hide an overlap).
pub fn common_sure(a: &Shape, b: &Shape) -> Result<OpResult> {
    let r = common(a, b)?;
    if last_boolean_path() == "occt_doubtful" {
        return Err(crate::KernelError::OperationFailed("the parts' edges or corners are too inexact to tell whether they overlap".into()));
    }
    Ok(r)
}

/// Fuse all shapes together (first is the object, the rest are tools).
pub fn fuse_all(shapes: &[Shape], opts: &BooleanOptions) -> Result<OpResult> {
    require_nonempty(shapes, "shapes")?;
    if shapes.len() == 1 {
        return Ok(OpResult { shape: shapes[0].clone(), history: Default::default() });
    }
    boolean(BooleanOp::Fuse, &shapes[..1], &shapes[1..], opts)
}

/// Split `objects` by `tools` (faces, shells, solids, planes as faces, and
/// edges/wires to imprint curves on faces) with BRepAlgoAPI_Splitter. The
/// result is a compound of all pieces. History args: objects, then tools.
pub fn split(objects: &[Shape], tools: &[Shape], opts: &BooleanOptions) -> Result<OpResult> {
    require_nonempty(objects, "split objects")?;
    require_nonempty(tools, "split tools")?;
    let a = vec_to_list(objects);
    let t = vec_to_list(tools);
    occt_bop_settings();
    let res = OpResult::from_ffi(ck(ffi::op_split(&a, &t, &opts.ffi()))?);
    Ok(keep_tolerances(res, objects, tools, opts, |o| ck(ffi::op_split(&a, &t, &o.ffi())).map(OpResult::from_ffi)))
}

/// Split a shape by an (unbounded) plane. History args: 0 = shape, 1 = the
/// internal plane face.
pub fn split_by_plane(shape: &Shape, plane: &Plane) -> Result<OpResult> {
    let bb = shape.bounding_box(false)?;
    let d = bb.diagonal() + 1.0;
    let c = plane.to_local(bb.center());
    let face = make_plane_face(plane, c.x - d, c.x + d, c.y - d, c.y + d)?;
    split(std::slice::from_ref(shape), &[face], &BooleanOptions::default())
}

/// Imprint (split faces by) edges or wires lying on the shape's faces.
pub fn imprint(shape: &Shape, curves: &[Shape]) -> Result<OpResult> {
    split(std::slice::from_ref(shape), curves, &BooleanOptions::default())
}

/// `shape`'s faces split along `edges`, each lying on its faces within `tol` (across several: cut at their edges, parts
/// over none dropped) and ending on their boundaries: in 2D, [`imprint`] without checking every curve against every face.
pub fn split_on(shape: &Shape, edges: &[Shape], tol: f64) -> Result<OpResult> {
    let l = vec_to_list(edges);
    Ok(OpResult::from_ffi(ck(ffi::op_split_on(shape.raw(), &l, tol))?))
}

/// [`imprint`] of a split a feature makes on purpose (a thread's Split face, the Split feature, opSplitFace, Wrap,
/// Offset curve, Isocline): the edges along `curves` are marked kept, so later unifies leave their faces apart, as
/// Parasolid does (c2-fan-blade-sweep's thread band).
pub fn imprint_kept(shape: &Shape, curves: &[Shape]) -> Result<OpResult> {
    let res = imprint(shape, curves)?;
    mark_kept_edges(&res.shape, curves, false)?;
    Ok(res)
}

/// Marks the edges of `shape` lying along `along` (their midpoints within 1e-7 of them) as kept by every later unify,
/// with `ends` their ends too (no loop join takes them); the count marked.
pub fn mark_kept_edges(shape: &Shape, along: &[Shape], ends: bool) -> Result<usize> {
    let l = vec_to_list(along);
    Ok(ck(ffi::mark_kept_edges(shape.raw(), &l, 1e-7, true, ends))? as usize)
}

/// Marks only the ends of the edges of `shape` lying along `along`: no later unify joins two such edges where they
/// meet, the edges themselves free to go where faces merge; the count marked.
pub fn mark_kept_ends(shape: &Shape, along: &[Shape]) -> Result<usize> {
    let l = vec_to_list(along);
    Ok(ck(ffi::mark_kept_edges(shape.raw(), &l, 1e-7, false, true))? as usize)
}

/// Merge same-domain faces/edges (ShapeUpgrade_UnifySameDomain) with history.
pub fn unify_same_domain(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_unify(shape.raw()))?))
}

/// Only the pieces of loops joined into whole edges (a vertex a seam or a blend left between two pieces of one curve,
/// nothing else there), no faces merged; the shape as it is in a studio saved before (legacy topology).
pub fn join_edges(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_join_edges(shape.raw()))?))
}

/// Edges between the same faces that meet alone at a vertex on one curve (a line's pieces too) joined into one, no
/// faces merged (ShapeUpgrade_UnifySameDomain on edges only).
pub fn unify_edges(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_unify_edges(shape.raw()))?))
}

/// Faces narrower than `width` (two edges between the same vertices at most `width` apart) removed and their edges
/// merged; the shape unchanged where the result isn't valid.
pub fn remove_strip_faces(shape: &Shape, width: f64) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_remove_strip_faces(shape.raw(), width))?))
}

/// Edges between two faces shorter than `len` with their middle within `len` of one of `points` collapsed into one
/// vertex at their middle (its tolerance reaching both old ends), as Parasolid leaves a blend's sliver end; the shape
/// unchanged where the result isn't valid.
pub fn collapse_short_edges(shape: &Shape, points: &[DVec3], len: f64) -> Result<OpResult> {
    let flat: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    Ok(OpResult::from_ffi(ck(ffi::op_collapse_short_edges(shape.raw(), &flat, len))?))
}

/// The free-form faces lying within `tol` on one of `ons`' surfaces put on it and merged where they meet, nothing else
/// merged (a blend's pieces of a face it extended, left on copies of its surface, whose merge the unify's volume check
/// refuses: their integrals 1e-7 apart); the shape as it was where the result isn't valid.
/// The pieces of `face` (split off it, on its surface) that meet where its B-spline surface closes on itself without being
/// periodic (a closed loft's first and last sections) joined into one face on a periodic copy of the surface; `shape` as
/// it was where there are none or the result isn't valid.
pub fn join_across_closure(shape: &Shape, face: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_join_across_closure(shape.raw(), face.raw()))?))
}

pub fn merge_on_surfaces(shape: &Shape, ons: &[Shape], tol: f64) -> Result<OpResult> {
    let l = vec_to_list(ons);
    Ok(OpResult::from_ffi(ck(ffi::op_merge_on_surfaces(shape.raw(), &l, tol))?))
}

/// Neighbouring faces on one cylinder, torus or surface of revolution held by copies of it, mirrored ones too, put on one
/// and merged (Mirror's half of a pipe joined to the other: OCCT's unify merges tori and revolved faces only on one
/// surface); the shape as it was where there are none or the result isn't valid.
pub fn merge_coincident_revolutions(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_merge_coincident_revolutions(shape.raw()))?))
}

/// A conic: an ellipse (a circle where its radii are equal) in the plane through `centre` across `normal`, its major
/// axis along `major_dir`.
#[derive(Debug, Clone, Copy)]
pub struct Conic {
    pub centre: DVec3,
    pub normal: DVec3,
    pub major_dir: DVec3,
    pub major: f64,
    pub minor: f64,
}

/// The edges with their middle within `tol` of one of `points` lying within `tol` of one of `conics` rebuilt on it, on
/// the same vertices (a blend's contact curves built as B-splines where they are conics); the shape unchanged where
/// the result isn't valid.
pub fn canonical_edges(shape: &Shape, points: &[DVec3], conics: &[Conic], tol: f64) -> Result<OpResult> {
    let flat: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    let cs: Vec<f64> = conics.iter().flat_map(|c| [c.centre.x, c.centre.y, c.centre.z, c.normal.x, c.normal.y, c.normal.z, c.major_dir.x, c.major_dir.y, c.major_dir.z, c.major, c.minor]).collect();
    Ok(OpResult::from_ffi(ck(ffi::op_canonical_edges(shape.raw(), &flat, &cs, tol))?))
}

/// Edges between the same two faces joined where they meet tangentially at a vertex within `tol` of one of `points`
/// (their curves concatenated: a line and the B-spline section running on from it), every other vertex kept. A straight
/// section turned from the line by more than 1e-4 rad, up to `max_turn`, is put on the line's extension, its far
/// vertex's tolerance reaching where it was.
pub fn join_edges_at(shape: &Shape, points: &[DVec3], tol: f64, max_turn: f64) -> Result<OpResult> {
    let flat: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    Ok(OpResult::from_ffi(ck(ffi::op_join_edges_at(shape.raw(), &flat, tol, max_turn))?))
}

/// A sheet's free edges split where an up-to `target`'s seam crossed them joined into one edge again, through a
/// straight piece too where the pieces meet tangentially (Parasolid's intersection with a periodic face is one curve).
pub fn join_target_seam_splits(sheet: &Shape, target: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_join_target_seam_splits(sheet.raw(), target.raw()))?))
}

/// [`unify_same_domain`] over the whole shape, whatever is known of it (a
/// shape an earlier unify found nothing in, a local Boolean's result:
/// boolean.cpp `UnifyScope`): the reference the fast ways are checked
/// against.
pub fn unify_same_domain_whole(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_unify_whole(shape.raw()))?))
}

/// [`unify_same_domain`] whose merges of faces on one cylinder bounded by B-spline curves are checked by the precise
/// face integrals where OCCT's disagree (a cut's pieces of a cylinder, c2-impeller-loft's chamfer 26: OCCT's were
/// 2.9 mm³ off); elsewhere OCCT's verdict stands (knurl grooves' pieces).
pub fn unify_same_domain_precise(shape: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_unify_precise(shape.raw()))?))
}

/// Which way this thread's last [`unify_same_domain`] went: "known" (an
/// earlier unify found nothing to merge in the shape), "scoped" (a local
/// Boolean's result: only where it changed the part), "whole".
pub fn last_unify_path() -> String {
    ffi::last_unify_path()
}

/// Intersection curves of two shapes (BRepAlgoAPI_Section). History args:
/// 0 = a, 1 = b; faces `Generate` the section edges lying on them.
pub fn section(a: &Shape, b: &Shape) -> Result<OpResult> {
    Ok(OpResult::from_ffi(ck(ffi::op_section(a.raw(), b.raw()))?))
}

/// The sections of faces `a` and `b` the Boolean gets from OCCT for that pair (as it makes them ahead), as a
/// compound of edges (tests: the marcher's reference).
pub fn face_pair_sections(a: &Shape, b: &Shape) -> Result<Shape> {
    Shape::from_res(ffi::face_pair_sections(a.raw(), b.raw()))
}

/// Planar cross-section: a compound of section edges.
pub fn section_plane(shape: &Shape, plane: &Plane) -> Result<Shape> {
    Shape::from_res(ffi::section_plane(shape.raw(), &plane.ffi()))
}

/// Planar cross-section connected into wires.
pub fn section_wires(shape: &Shape, plane: &Plane) -> Result<Vec<Shape>> {
    let edges = section_plane(shape, plane)?;
    edges_to_wires(&edges, 1e-6)
}

/// Cap faces of a planar cut through a solid (the solid ∩ plane region, with
/// holes), for section views.
pub fn section_caps(shape: &Shape, plane: &Plane) -> Result<Shape> {
    Shape::from_res(ffi::section_caps(shape.raw(), &plane.ffi()))
}

/// Project curves (edges/wires) onto a shape: along `direction` if given
/// (BRepProj_Projection), else along the target surface normals
/// (BRepOffsetAPI_NormalProjection). Returns a compound of projected edges.
pub fn project_curves(curves: &Shape, target: &Shape, direction: Option<DVec3>) -> Result<Shape> {
    match direction {
        Some(d) => Shape::from_res(ffi::project_along(curves.raw(), target.raw(), p3(d))),
        None => Shape::from_res(ffi::project_normal(curves.raw(), target.raw())),
    }
}
