//! Running a FeatureScript custom feature inside a Part Studio regeneration.
//!
//! The feature value (`defineFeature(...)`) is called with a `Context`
//! wrapping the regeneration context, the feature's id (`makeId("F1a2b")`)
//! and the definition built from the stored parameters. `defineFeature`'s
//! own machinery reports errors as the feature's status and rolls the
//! context back (`@abortFeature`); the status becomes the feature error.

use super::host::{self, FsContext, query::{query_of_picks, query_of_refs}};
use super::studio::{ParamDecl, ParamKindFs};
use crate::params::{NumKind, ParamValue, ParamValues, ReferenceKind, fill_defaults};
use crate::reference::{FeatureId, Inference, Reference};
use crate::regen::context::PointEntity;
use crate::regen::eval::{EvalCtx, FResult, FeatureError, err};
use noshape_featurescript::interp::{Interp, LineProfile, Notice, NoticeKind, TraceFrame};
use noshape_featurescript::lexer::Pos;
use noshape_featurescript::compile::{CompiledModule, Resolver, compile_module};
use noshape_featurescript::ir::GlobalCell;
use noshape_featurescript::value::{Map, Value, type_info};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

/// The most work one feature (or a table) may do, in the interpreter's steps: it stops a script that doesn't end, at the
/// same place on every machine. (By the clock, 60 s, a long feature failed on a busy machine and all after it with it.)
pub const WORK_LIMIT: u64 = 600_000_000;
/// Behind [`WORK_LIMIT`], for a script that calls the slowest kernel operations without end: far longer than any
/// feature that ends takes; the process's CPU time has to pass it too, so waiting on a busy machine doesn't count.
pub const TIME_LIMIT: Duration = Duration::from_secs(600);
/// The longest a dialog's FeatureScript function (editing logic, a
/// manipulator change function) may run: then the kernel work it is in is
/// cancelled and the function fails, the fields staying as they are
/// (RUST-EXTRUDE-SCOPE-SLOW: std's Extrude logic spent 7 minutes in one
/// collision check, the CLI's feature add blocked on it).
const DIALOG_LIMIT: Duration = Duration::from_secs(15);
/// Stack for the evaluator (deeply recursive FeatureScript).
const STACK_SIZE: usize = 256 << 20;

/// Output of the last evaluation of a custom feature (notices, `println`),
/// for the FeatureScript notices panel's Monitor.
#[derive(Clone, Debug, Default)]
pub struct FeatureOutput {
    /// Feature type id (`custom:<tab>:<name>`).
    pub type_id: String,
    /// The Part Studio feature's name ("FS probe 1"), the last stack line.
    pub feature_name: String,
    pub notices: Vec<Notice>,
    pub output: String,
    /// Time per (module, line) while profiling ([`set_profiling`]).
    pub line_times: Vec<(Arc<str>, u32, std::time::Duration)>,
}

static PROFILING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Feature Studio "Profile <Part Studio>": time every FeatureScript line of
/// the custom features run from now on.
pub fn set_profiling(on: bool) {
    PROFILING.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn profiling() -> bool {
    PROFILING.load(std::sync::atomic::Ordering::Relaxed)
}

static OUTPUTS: LazyLock<Mutex<HashMap<FeatureId, FeatureOutput>>> = LazyLock::new(Default::default);

static OUTPUT_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Changes whenever a custom feature's output is recorded (views showing
/// [`monitor`] refresh on it).
pub fn output_generation() -> u64 {
    OUTPUT_GENERATION.load(std::sync::atomic::Ordering::Relaxed)
}

/// Notices and printed output of the last run of each custom feature.
pub fn outputs() -> HashMap<FeatureId, FeatureOutput> {
    OUTPUTS.lock().clone()
}

/// Whether the last run of an active custom feature in any Part Studio
/// raised an error (the navbar's red `{!}`).
pub fn has_errors(doc: &crate::document::Document) -> bool {
    use crate::document::TabContent;
    let outputs = OUTPUTS.lock();
    doc.ordered_tabs().iter().any(|t| match &t.content {
        TabContent::PartStudio(ps) => ps.features.iter().filter(|f| !f.suppressed && super::is_custom(&f.type_id)).any(|f| {
            outputs.get(&f.id).is_some_and(|o| o.notices.iter().any(|n| n.kind == noshape_featurescript::interp::NoticeKind::Error))
        }),
        _ => false,
    })
}

/// Notices and printed output of the last run of one Part Studio feature.
pub fn output_of(feature: FeatureId) -> Option<FeatureOutput> {
    OUTPUTS.lock().get(&feature).cloned()
}

/// A [`FeatureOutput`] as it is kept with the feature's result (without the profile's times).
type Said = (String, String, String, Vec<(u8, String, String, (u32, u32), Vec<(String, String, (u32, u32))>)>);

/// What the feature's last run said, as text ([`say_again`]).
pub(crate) fn said(feature: FeatureId) -> Option<String> {
    let o = output_of(feature)?;
    let notices = o.notices.iter().map(|n| {
        let kind = match n.kind {
            NoticeKind::Error => 0,
            NoticeKind::Warning => 1,
            NoticeKind::Info => 2,
        };
        let trace = n.trace.iter().map(|t| (t.function.to_string(), t.module.to_string(), (t.pos.line, t.pos.col))).collect();
        (kind, n.message.clone(), n.module.to_string(), (n.pos.line, n.pos.col), trace)
    });
    let said: Said = (o.type_id, o.feature_name, o.output, notices.collect());
    serde_json::to_string(&said).ok()
}

/// Records what [`said`] gave as the feature's last output: its result came from the kept ones.
pub(crate) fn say_again(feature: FeatureId, said: &str) {
    let Ok((type_id, feature_name, output, notices)) = serde_json::from_str::<Said>(said) else { return };
    let notices = notices.into_iter().map(|(kind, message, module, (line, col), trace)| Notice {
        kind: match kind {
            0 => NoticeKind::Error,
            1 => NoticeKind::Warning,
            _ => NoticeKind::Info,
        },
        message,
        module: module.into(),
        pos: Pos { line, col },
        trace: trace.into_iter().map(|(f, m, (line, col))| TraceFrame { function: f.into(), module: m.into(), pos: Pos { line, col } }).collect(),
    });
    let output = FeatureOutput { type_id, feature_name, notices: notices.collect(), output, line_times: Vec::new() };
    OUTPUT_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    OUTPUTS.lock().insert(feature, output);
}

/// `refs` with each whole sketch replaced by its curves (not its points).
fn sketch_curves(sketches: &[Arc<crate::regen::context::SketchResult>], refs: &[crate::reference::Reference]) -> Vec<crate::reference::Reference> {
    use crate::reference::Reference;
    refs.iter().flat_map(|r| match r {
        Reference::Sketch(f) => sketches.iter().filter(|s| s.feature == *f).flat_map(|s| {
            s.held().entities.into_iter().filter(|&e| !matches!(s.sketch.kind(noshape_sketch::EntityId(e)), Some(noshape_sketch::EntityKind::Point) | None))
                .map(|entity| Reference::SketchEntity { sketch: *f, entity }).collect::<Vec<_>>()
        }).collect(),
        _ => vec![r.clone()],
    }).collect()
}

/// A context with only `ctx`'s variables: what a definition's expressions read (#GuideLG) while the FeatureScript
/// context holds the rest.
fn variables_of(ctx: &crate::regen::context::Context) -> crate::regen::context::Context {
    crate::regen::context::Context { variables: ctx.variables.clone(), fs_variables: ctx.fs_variables.clone(), ..Default::default() }
}

/// Build the definition map for `params`.
/// `refused`: where the selections a parameter's Filter refuses go, left out (`None`: all kept, as editing logic sees
/// them).
fn definition(cx: &Arc<FsContext>, decls: &[ParamDecl], values: &ParamValues, ev: &EvalCtx, provider: Option<&dyn super::CustomFeatureProvider>, mut refused: Option<&mut Vec<crate::reference::Reference>>) -> FResult<Value> {
    let mut m = Map::new();
    for d in decls {
        let v = match &d.kind {
            ParamKindFs::Num { kind, .. } => {
                let x = ev.eval_num_in(values, &d.id, *kind)?;
                match kind {
                    NumKind::Length => host::length_value(x),
                    NumKind::Angle => host::angle_value(x),
                    NumKind::Integer => Value::num(x.round()),
                    NumKind::Real => Value::num(x),
                }
            }
            ParamKindFs::Bool { .. } => Value::bool(values.bool(&d.id)),
            ParamKindFs::Text { .. } => Value::str(values.text(&d.id)),
            ParamKindFs::Enum { tag, default, .. } => {
                let s = values.enum_(&d.id);
                let info = type_info(*tag);
                let o = info.ordinal(s).or_else(|| info.ordinal(default)).unwrap_or(0);
                Value::Enum(*tag, o)
            }
            ParamKindFs::Query { filter, accept, .. } => {
                let all = values.query(&d.id);
                let kept: Vec<crate::reference::Reference>;
                let refs = match (accept, refused.as_deref_mut()) {
                    (Some(a), Some(out)) => {
                        let st = cx.state.lock();
                        let (k, r): (Vec<_>, Vec<_>) = all.iter().cloned().partition(|r| host::accept::accepts(&st, a, r));
                        drop(st);
                        out.extend(r);
                        kept = k;
                        &kept[..]
                    }
                    _ => all,
                };
                // A whole sketch in a curve field ("Edges of Sketch 1"): its curves, as live's qCreatedBy(sketch, EDGE).
                use crate::params::QueryFilter as F;
                let bodies = if filter.intersects(F::NO_SKETCH_BODY) { 0 } else { F::BODY.0 | F::WIRE_BODY.0 };
                let curves_only = filter.intersects(F::SKETCH_EDGE) && !filter.intersects(F(F::SKETCH.0 | bodies));
                if !curves_only || !refs.iter().any(|r| matches!(r, crate::reference::Reference::Sketch(_))) {
                    query_of_picks(cx, refs)
                } else {
                    let curves = sketch_curves(&cx.state.lock().ctx.sketches, refs);
                    query_of_refs(cx, &curves)
                }
            }
            ParamKindFs::FeatureList { .. } => {
                let refs = values.query(&d.id);
                let picked: Vec<_> = refs.iter().filter_map(crate::reference::Reference::depends_on).collect();
                let mut st = cx.state.lock();
                for f in ev.features.iter().filter(|f| picked.contains(&f.id)) {
                    if !st.feature_defs.iter().any(|g| g.id == f.id) {
                        st.feature_defs.push(f.clone());
                    }
                }
                drop(st);
                host::feature_list_value(refs, Some(cx))
            }
            ParamKindFs::Array { items, .. } => {
                let mut arr = Vec::new();
                for it in values.array(&d.id) {
                    arr.push(definition(cx, items, it, ev, provider, refused.as_deref_mut())?);
                }
                Value::array(arr)
            }
            // A LookupTablePath: { level key : chosen option } along the path.
            ParamKindFs::Lookup { table } => {
                let path = crate::features::hole_tables::complete_path(table, values.lookup(&d.id));
                let mut m = Map::new();
                for k in 0..path.len() {
                    if let Some(level) = crate::features::hole_tables::dynamic_level(table, &path[..k]) {
                        m.insert(Value::str(level.key.as_str()), Value::str(path[k].as_str()));
                    }
                }
                Value::map(m).with_tag(host::std_tag("lookupTablePath.fs", "LookupTablePath"))
            }
            ParamKindFs::Reference { kind: ReferenceKind::PartStudio } => super::reference::part_studio_value(values.text(&d.id), ev.derived.as_deref()),
            ParamKindFs::Reference { kind } => {
                let tab = values.text(&d.id);
                // Other documents and versions: `ext:` keys, read through the Derived provider.
                let file = if tab.is_empty() {
                    None
                } else if tab.starts_with("ext:") || tab.contains('/') {
                    ev.derived.as_ref().and_then(|d| d.file(tab))
                } else {
                    provider.and_then(|p| p.file(tab))
                };
                super::reference::reference_value(*kind, file.as_ref())
            }
            // A group title is not a parameter; a button is undefined (std isButton).
            ParamKindFs::Group { .. } | ParamKindFs::Button => Value::Undefined,
            ParamKindFs::Anything => match values.get(&d.id) {
                Some(ParamValue::Text(s)) if !s.starts_with("fs:") => expression_value(ev, s).unwrap_or_else(|| anything_value(s)),
                Some(ParamValue::Text(s)) => anything_value(s),
                _ => Value::Undefined,
            },
        };
        if !v.is_undefined() {
            m.insert(Value::str(d.id.as_str()), v);
        }
    }
    Ok(Value::map(m))
}

/// The first visible top-level number parameter outside its bounds.
fn out_of_bounds(ev: &EvalCtx, specs: &[crate::params::ParamSpec], values: &ParamValues) -> Option<&'static str> {
    specs.iter().filter(|s| s.is_visible(values)).find_map(|s| match &s.kind {
        crate::params::ParamKind::Num(n) => {
            let v = ev.eval_num_in(values, s.id, n.kind).ok()?;
            crate::regen::eval::bounds_violation(v, n, ev.units).map(|_| s.id)
        }
        _ => None,
    })
}

/// Evaluator for every `custom:<tab>:<name>` feature type.
pub fn evaluate(ev: &mut EvalCtx) -> FResult<()> {
    let Some(type_id) = ev.custom_type.clone().or_else(|| ev.features.iter().find(|f| f.id == ev.feature).map(|f| f.type_id.clone())) else {
        return err("Custom feature type is unknown");
    };
    let Some((tab, name)) = super::parse_type_id(&type_id) else { return err("Invalid custom feature type") };
    let provider = ev.custom.clone().unwrap_or_else(super::fallback_provider);
    let Some(studio) = provider.studio(tab) else {
        return err(format!("The Feature Studio defining \"{name}\" no longer exists"));
    };
    if let Some(d) = studio.first_error() {
        return err(format!("Feature Studio has errors: {d}"));
    }
    let Some(def) = studio.feature(name).cloned() else {
        return err(format!("The Feature Studio no longer defines \"{name}\""));
    };

    run_feature(ev, &def.cell, &def.params, &def.feature_type.params, type_id, Some(&*provider), studio.module.clone())
}

/// `debug()` entities for the display: faces as meshes, else edges as
/// polylines, else vertices as points (live "fs (10-25 c)").
fn add_debug(out: &mut crate::display::DebugGeometry, entities: Vec<(noshape_kernel::Shape, [u8; 3])>) {
    use crate::display::ColoredDebug;
    for (shape, color) in entities {
        let Some(mesh) = crate::regen::tessellate_shape(&shape, 1.0) else { continue };
        if !mesh.face_ranges.is_empty() {
            out.colored.push(ColoredDebug::Faces(Arc::new(mesh), color));
        } else if !mesh.edges.is_empty() {
            out.colored.extend(mesh.edges.into_iter().map(|e| ColoredDebug::Line(e, color)));
        } else {
            out.colored.extend(mesh.vertices.into_iter().map(|p| ColoredDebug::Point(p, color)));
        }
    }
}

/// The edges' midpoints picked in `values`, vertices to FeatureScript: a point, not a mate connector with an axis (live
/// cv50-bridging-spline-to-corner s16: Match tangent to one is refused as a vertex's with no edge).
fn edge_points(ev: &EvalCtx, values: &ParamValues, out: &mut Vec<PointEntity>) {
    for v in values.0.values() {
        match v {
            ParamValue::Query(refs) => {
                for r in refs {
                    let Reference::Implicit { on, inference: Inference::Midpoint } = r else { continue };
                    if !matches!(**on, Reference::Edge(_) | Reference::SketchEntity { .. }) || out.iter().any(|p| &p.reference == r) {
                        continue;
                    }
                    out.extend(ev.raw_connector(r).map(|c| PointEntity { reference: r.clone(), position: c.origin }));
                }
            }
            ParamValue::Array(items) => items.iter().for_each(|i| edge_points(ev, i, out)),
            _ => {}
        }
    }
}

/// Run a feature lambda (`cell`: `(context, id, definition)`) on the Part
/// Studio context, its definition built from `params` (the precondition's
/// parameters) and the feature's values (`specs` fill the defaults); used for
/// custom features and for built-in features run by the standard library.
/// `module`: the Feature Studio's, for the isAnything parameters only FeatureScript evaluates in its scope.
pub(crate) fn run_feature(ev: &mut EvalCtx, cell: &Arc<GlobalCell>, params: &[ParamDecl], specs: &[crate::params::ParamSpec], type_id: String, provider: Option<&dyn super::CustomFeatureProvider>, module: Option<Arc<CompiledModule>>) -> FResult<()> {
    // A Hole's hidden V2 sizes are its V3 ones, as std's editing logic leaves them (std reads the V2 ones).
    let mut values: ParamValues = super::std_feature::hole_v2_synced(&type_id, ev.params);
    fill_defaults(specs, &mut values, ev.units);
    // Live (FS probe at Size 0.5 mm): "A parameter value is not valid.",
    // the field marked.
    // One a variable gives is out of range at regeneration (live2 11-17 range-error, PARAMETER_OUT_OF_RANGE).
    if let Some(id) = out_of_bounds(ev, specs, &values) {
        let variable = values.expr(id).is_some_and(|e| e.text.contains('#'));
        let words = if variable { "Error regenerating: a parameter is out of range." } else { "A parameter value is not valid." };
        return Err(FeatureError { faulty: vec![id], ..FeatureError::new(words) });
    }

    // Printed object numbers restart per feature run (the Context is "BuiltIn: 0").
    noshape_featurescript::value::reset_shown_numbers();
    let first_colour = ev.ctx.next_color;
    let mut points = Vec::new();
    edge_points(ev, &values, &mut points);
    let mut ctx = std::mem::take(&mut ev.ctx);
    ctx.points.extend(points);
    ev.ctx = variables_of(&ctx);
    let cx = FsContext::new(ctx, ev.feature, ev.name.to_string(), *ev.units, ev.outer_vars.clone(), ev.xform);
    cx.state.lock().feature_order = ev.features.order();
    let mut refused = Vec::new();
    let definition = definition(&cx, params, &values, ev, provider, Some(&mut refused));
    ev.refused.append(&mut refused);
    let definition = match definition {
        Ok(d) => d,
        Err(e) => {
            ev.ctx = cx.take_context();
            return Err(e);
        }
    };
    let fs_expressions = if module.is_some() { fs_expressions(ev, params, &values) } else { Vec::new() };
    let feature_id = vec![Arc::<str>::from(ev.feature.to_string())];
    let ctx_value = cx.value();
    let cell = cell.clone();
    let counters = noshape_featurescript::value::shown_counters();
    let derived = ev.derived.clone();
    let cancel = ev.cancel.clone();
    let declines = noshape_kernel::DeclineScope::current();
    // (The studio's kernel settings, per thread: its blends noshape's or OCCT's, finished as before rule 11 or not, its
    // topology clean-ups.)
    let legacy = noshape_kernel::kernel_legacy();

    // Run on a thread with a large stack (FeatureScript recursion), in the regeneration's cancel scope (the kernel's
    // cancel flag is per thread: without it a cancelled custom feature's Booleans ran to their end) and with the
    // interpreter stopping at it too; its Booleans in the feature's own declines.
    let run = std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn_scoped(s, || {
                noshape_kernel::set_kernel_legacy(legacy);
                let go = || {
                    noshape_featurescript::value::set_shown_counters(counters);
                    host::set_derived(derived);
                    let mut i = Interp::new();
                    i.set_work_limit(WORK_LIMIT);
                    i.set_time_limit(TIME_LIMIT);
                    i.set_cancel(cancel.clone().map(|c| Box::new(move || c.aborted()) as Box<dyn Fn() -> bool + Send>));
                    // NOSHAPE_FS_PROFILE=1: each custom feature's slowest lines on stderr, as the dialog's editing logic
                    // (=fn: its functions and natives, the closures running).
                    let print = std::env::var_os("NOSHAPE_FS_PROFILE");
                    if profiling() || print.is_some() {
                        i.profile = Some(if print.as_deref() == Some("fn".as_ref()) { LineProfile::functions() } else { Default::default() });
                    }
                    let print = print.is_some();
                    let t = Instant::now();
                    let f = i.global(&cell);
                    let definition = with_fs_expressions(&mut i, module.as_ref(), &fs_expressions, definition, &ctx_value);
                    let r = f.and_then(|f| i.call_value(&f, vec![ctx_value, host::id_value(&feature_id), definition]));
                    let dead = i.take_stopped_frames();
                    if !dead.is_empty() {
                        std::thread::spawn(move || drop(dead));
                    }
                    let mut lines: Vec<(Arc<str>, u32, std::time::Duration)> = i.profile.take().map(|p| p.times.into_iter().map(|((m, l), t)| (m, l, t)).collect()).unwrap_or_default();
                    if print {
                        lines.sort_by_key(|l| std::cmp::Reverse(l.2));
                        eprintln!("[fs profile] {feature_id:?}: {:?}, {} steps", t.elapsed(), i.steps());
                        for (m, l, d) in lines.iter().take(30) {
                            eprintln!("  {d:>10.2?} {m}:{l}");
                        }
                    }
                    (r.map(|_| ()).map_err(|e| e.message()), std::mem::take(&mut i.notices), std::mem::take(&mut i.output), lines)
                };
                let go = || match &declines {
                    Some(d) => d.run(go),
                    None => go(),
                };
                match &cancel {
                    Some(c) => c.scope(go),
                    None => go(),
                }
            })
            .map(|h| h.join())
    });
    let (result, notices, output, line_times) = match run {
        Ok(Ok(r)) => r,
        _ => (Err("Feature evaluation crashed".to_string()), Vec::new(), String::new(), Vec::new()),
    };
    // (NOSHAPE_FS_TRACE=1: why a custom feature failed, as its FeatureScript notices and console say.)
    let trace = host::trace_ops().then(|| format!("{result:?}; notices {notices:?}; output {}", output.chars().take(4000).collect::<String>()));
    OUTPUT_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    OUTPUTS.lock().insert(ev.feature, FeatureOutput { type_id: type_id.clone(), feature_name: ev.name.to_string(), notices, output, line_times });

    ev.ctx = cx.take_context();
    ev.ctx.reuse_colours_from(first_colour);
    let mut st = cx.state.lock();
    let top = vec![Arc::<str>::from(ev.feature.to_string())];
    let status = st.status.get(&top).cloned();
    if let Some(t) = &trace
        && (result.is_err() || status.as_ref().is_some_and(|s| s.get("statusType").as_str().is_some_and(|k| &*k == "ERROR")))
    {
        eprintln!("[fs] {} failed: {t}; status {status:?}", ev.name);
    }
    let debug = std::mem::take(&mut st.debug_entities);
    // Edges and points alone are the faulty parameters' own picks, reddened in place (live errors-1123 fl-joint2).
    let marked = st.error_entities.remove(&top).unwrap_or_default();
    let blames = status.as_ref().is_some_and(|s| matches!(s.get("faultyParameters"), Value::Array(a, _) if !a.is_empty()));
    if !blames || marked.iter().any(|s| s.count(noshape_kernel::ShapeType::Face) > 0) {
        ev.error_shapes.extend(marked);
    }
    // std's addManipulators (Flange's length, custom features' handles).
    ev.manipulators = std::mem::take(&mut st.manipulators);
    // std's setFeatureComputedParameter values (Jog's bend angle).
    for (k, v) in std::mem::take(&mut st.computed) {
        ev.computed.retain(|(c, _)| *c != k);
        ev.computed.push((k, v));
    }
    drop(st);
    // Shown while the feature is edited, also when it fails (live).
    add_debug(&mut ev.debug, debug);
    if let Err(m) = result {
        return err(m);
    }
    if let Some(s) = status {
        let kind = s.get("statusType").as_str().unwrap_or_default();
        let text = match (s.get("statusEnum").as_str(), s.get("statusMsg").as_str()) {
            (Some(e), Some(m)) if &*e == "CUSTOM_ERROR" => m.to_string(),
            (Some(e), _) => host::error_text(&e),
            (None, Some(m)) => m.to_string(),
            _ => host::error_text("REGEN_ERROR"),
        };
        // std's faulty parameters mark those fields red (regenError's array).
        let faulty: Vec<&'static str> = match s.get("faultyParameters") {
            Value::Array(a, _) => a.iter().filter_map(|v| v.as_str()).filter_map(|p| specs.iter().find(|x| *x.id == *p).map(|x| x.id)).collect(),
            _ => Vec::new(),
        };
        match &*kind {
            "ERROR" => return Err(FeatureError { faulty, ..FeatureError::new(text) }),
            "WARNING" => {
                ev.warnings.push(text);
                ev.warning_faulty.extend(faulty);
            }
            // reportFeatureInfo (std Finish sheet metal model): an Info status.
            "INFO" => ev.infos.push(text),
            _ => {}
        }
    }
    Ok(())
}

/// Run an "Editing Logic Function" (std's `sheetMetalTabEditingLogic`, a
/// custom feature's) as Onshape does while a dialog is edited:
/// `f(context, id, oldDefinition, definition, specifiedParameters,
/// hiddenBodies)` in `ctx`, the Part Studio just before the feature.
/// `specified`: the parameters the user has set; `creating`: the feature is
/// new (`isCreating` of seven-parameter functions). Returns the parameters the
/// function changed (queries as references, numbers as literals in
/// `units`); `None` if it failed or is not called (an edit, no `isCreating`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_editing_logic(
    ctx: crate::regen::context::Context,
    feature: FeatureId,
    name: &str,
    units: &noshape_units::UnitPrefs,
    f: &Arc<noshape_featurescript::ir::OverloadSet>,
    decls: &[ParamDecl],
    specs: &[crate::params::ParamSpec],
    old: &ParamValues,
    new: &ParamValues,
    specified: &[String],
    creating: bool,
    clicked: &str,
) -> Option<ParamValues> {
    let decl = f.fns.iter().max_by_key(|d| d.arity())?;
    // Onshape calls a function without `isCreating` only while the feature is created: an edited Extrude keeps New
    // (live hist25-branch-undo-per-workspace s6).
    let boolean = |t: &Option<noshape_featurescript::ir::TypeRef>| matches!(t, Some(noshape_featurescript::ir::TypeRef::Std(noshape_featurescript::value::StdType::Boolean)));
    if !creating && !decl.param_types.iter().skip(4).any(boolean) {
        return None;
    }
    host::register();
    let (mut olds, mut news) = (old.clone(), new.clone());
    fill_defaults(specs, &mut olds, units);
    fill_defaults(specs, &mut news, units);
    let hidden: Vec<crate::reference::Reference> = ctx.fs_hidden_bodies.iter().map(|b| crate::reference::Reference::Body(b.id.clone())).collect();
    let outer = std::collections::BTreeMap::new();
    let ev = EvalCtx::new(feature, name, &news, units, variables_of(&ctx), &outer);
    let cx = FsContext::new(ctx, feature, name.to_string(), *units, outer.clone(), None);
    // No previous values: Onshape's first call on a new feature passes {}
    // (std cPlaneLogic and holeEditLogic act on preselection only then).
    // Reference parameters read the document's tabs (Routing curve's CSV).
    let provider = super::fallback_provider();
    let old_def = if old.0.is_empty() { Value::map(Map::new()) } else { definition(&cx, decls, &olds, &ev, Some(&*provider), None).ok()? };
    let new_def = definition(&cx, decls, &news, &ev, Some(&*provider), None).ok()?;
    let mut flags = Map::new();
    for d in decls {
        flags.insert(Value::str(d.id.as_str()), Value::bool(specified.contains(&d.id)));
    }
    // After (context, id, oldDefinition, definition) each function takes what
    // its parameters' types ask for: `isCreating` (boolean),
    // `specifiedParameters` (map), `hiddenBodies` (Query), `clickedButton`
    // (string); std's cPlaneLogic takes none of them, filletEditLogic three.
    let mut args = vec![cx.value(), host::id_value(&[Arc::<str>::from(feature.to_string())]), old_def, new_def.clone()];
    for t in decl.param_types.iter().skip(4) {
        args.push(match t {
            Some(noshape_featurescript::ir::TypeRef::Std(noshape_featurescript::value::StdType::Boolean)) => Value::bool(creating),
            Some(noshape_featurescript::ir::TypeRef::Std(noshape_featurescript::value::StdType::Map)) => Value::map(flags.clone()),
            // `clickedButton` (std Routing curve): the button clicked, or "".
            Some(noshape_featurescript::ir::TypeRef::Std(noshape_featurescript::value::StdType::String)) => Value::str(clicked),
            _ => query_of_refs(&cx, &hidden),
        });
    }
    call_and_diff(f, args, name, units, decls, &new_def, &news, &cx)
}

/// Run a "Manipulator Change Function" (std's `flangeManipulatorChange`, a
/// custom feature's) as Onshape does when a manipulator is dragged or
/// clicked: `f(context, definition, newManipulators)` in `ctx`, the Part
/// Studio just before the feature, `newManipulators` holding the moved
/// manipulator under its key. Returns the parameters it changed; `None` if
/// it failed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_manipulator_change(
    ctx: crate::regen::context::Context,
    feature: FeatureId,
    name: &str,
    units: &noshape_units::UnitPrefs,
    f: &Arc<noshape_featurescript::ir::OverloadSet>,
    decls: &[ParamDecl],
    specs: &[crate::params::ParamSpec],
    values: &ParamValues,
    key: &str,
    manipulator: &crate::display::FeatureManipulator,
) -> Option<ParamValues> {
    host::register();
    let mut news = values.clone();
    fill_defaults(specs, &mut news, units);
    let outer = std::collections::BTreeMap::new();
    let ev = EvalCtx::new(feature, name, &news, units, variables_of(&ctx), &outer);
    let cx = FsContext::new(ctx, feature, name.to_string(), *units, outer.clone(), None);
    let provider = super::fallback_provider();
    let new_def = definition(&cx, decls, &news, &ev, Some(&*provider), None).ok()?;
    let mut moved = Map::new();
    moved.insert(Value::str(key), host::manipulator_value(manipulator)?);
    let args = vec![cx.value(), new_def.clone(), Value::map(moved)];
    call_and_diff(f, args, name, units, decls, &new_def, &news, &cx)
}

thread_local! {
    /// The flag that drops a dialog function run on this thread ([`with_dialog_cancel`]).
    static DIALOG_CANCEL: std::cell::RefCell<Option<Arc<std::sync::atomic::AtomicBool>>> = const { std::cell::RefCell::new(None) };
}

/// Run `f`, whose dialog functions (editing logic, manipulator changes) stop once `cancel` is raised: the dialog's
/// values changed again and a newer run replaces this one (a depth edit's editing logic on the impeller kept a core
/// busy 10 s after the next edit).
pub fn with_dialog_cancel<T>(cancel: Arc<std::sync::atomic::AtomicBool>, f: impl FnOnce() -> T) -> T {
    let outer = DIALOG_CANCEL.replace(Some(cancel));
    let out = f();
    DIALOG_CANCEL.set(outer);
    out
}

/// Call `f` with `args` (a dialog's FeatureScript function: editing logic, a
/// manipulator change function) on its own thread under the time limit, and
/// return the parameters whose values differ from `new_def` in what it
/// returns.
#[allow(clippy::too_many_arguments)]
fn call_and_diff(f: &Arc<noshape_featurescript::ir::OverloadSet>, args: Vec<Value>, name: &str, units: &noshape_units::UnitPrefs, decls: &[ParamDecl], new_def: &Value, news: &ParamValues, cx: &Arc<FsContext>) -> Option<ParamValues> {
    let func = Value::Function(noshape_featurescript::value::Shared::new(noshape_featurescript::value::Func::Overloads(f.clone())), noshape_featurescript::value::Tag::NONE);
    let units = *units;
    let legacy = noshape_kernel::kernel_legacy();
    let dropped = DIALOG_CANCEL.with_borrow(|c| c.clone());
    // The kernel's cancel flag for the call, raised at the limit or when the run is dropped (a timer woken when the
    // call ends, looking at the drop flag every 20 ms).
    let stop = std::sync::atomic::AtomicBool::new(false);
    let (done, timer) = std::sync::mpsc::channel::<()>();
    std::thread::scope(|s| {
        let stop_at_limit = &stop;
        let watched = dropped.clone();
        s.spawn(move || {
            let end = Instant::now() + DIALOG_LIMIT;
            let tick = if watched.is_some() { Duration::from_millis(20) } else { DIALOG_LIMIT };
            loop {
                let left = end.saturating_duration_since(Instant::now());
                if !matches!(timer.recv_timeout(left.min(tick)), Err(std::sync::mpsc::RecvTimeoutError::Timeout)) {
                    return;
                }
                if left <= tick || watched.as_ref().is_some_and(|w| w.load(std::sync::atomic::Ordering::Relaxed)) {
                    stop_at_limit.store(true, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
            }
        });
        let stop = &stop;
        std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn_scoped(s, move || {
                noshape_kernel::set_kernel_legacy(legacy);
                let _done = done;
                let mut i = Interp::new();
                i.set_deadline(Some(Instant::now() + DIALOG_LIMIT));
                i.set_cancel(dropped.map(|c| Box::new(move || c.load(std::sync::atomic::Ordering::Relaxed)) as Box<dyn Fn() -> bool + Send>));
                // NOSHAPE_FS_PROFILE=1: the call's time and its slowest std lines.
                let profile = std::env::var_os("NOSHAPE_FS_PROFILE").is_some();
                if profile {
                    i.profile = Some(Default::default());
                }
                let t = Instant::now();
                let out = noshape_kernel::with_cancel(stop, || i.call_value(&func, args));
                if profile {
                    let mut lines: Vec<_> = i.profile.take().map(|p| p.times.into_iter().collect()).unwrap_or_default();
                    lines.sort_by_key(|l| std::cmp::Reverse(l.1));
                    eprintln!("[fs edit profile] {name}: {:?}", t.elapsed());
                    for ((m, l), d) in lines.iter().take(25) {
                        eprintln!("  {d:>10.2?} {m}:{l}");
                    }
                }
                if host::trace_ops() {
                    eprintln!("[fs edit] {:?}", out.as_ref().map(noshape_featurescript::value::to_display).map_err(|e| e.message()));
                }
                let out = out.ok()?;
                let mut changed = ParamValues::default();
                for d in decls {
                    let (v, was) = (out.get(d.id.as_str()), new_def.get(d.id.as_str()));
                    if v.is_undefined() || v == was {
                        continue;
                    }
                    if let Some(pv) = editing_value(&mut i, cx, d, v, &units, news) {
                        changed.set(&d.id, pv);
                    }
                }
                Some(changed)
            })
            .ok()?
            .join()
            .ok()?
    })
}

/// A definition value an editing logic function returned, as the
/// parameter value of `d` (arrays item by item); `None`: not representable.
/// `copyParameter("points[0].dx")` copies that value of `src` (the
/// dialog's values), expression and all (std Routing curve, Variable).
fn editing_value(i: &mut Interp, cx: &Arc<FsContext>, d: &ParamDecl, v: &Value, units: &noshape_units::UnitPrefs, src: &ParamValues) -> Option<ParamValue> {
    if let Value::Str(path, t) = v
        && noshape_featurescript::value::tag_name(*t).as_ref() == "CopyParameter"
    {
        return match path.split_once('[') {
            Some((arr, rest)) => {
                let (k, field) = rest.split_once("].")?;
                src.array(arr).get(k.parse::<usize>().ok()?)?.get(field).cloned()
            }
            None => src.get(path).cloned(),
        };
    }
    Some(match &d.kind {
        ParamKindFs::Query { .. } => ParamValue::Query(host::query::evaluate_refs(i, cx, v).ok()?),
        ParamKindFs::FeatureList { .. } => ParamValue::Query(host::feature_list_refs(v)),
        ParamKindFs::Bool { .. } => ParamValue::Bool(v.as_bool()?),
        // A count or real reads as Java writes it, every digit and a whole real with ".0" (live hole-tapped-blind-ok
        // s11: Tap clearance "1.8897637795275588"; rc138-magnitude-0: a point's Magnitude "1.0").
        ParamKindFs::Num { kind: kind @ (NumKind::Integer | NumKind::Real), .. } => {
            let n = v.as_number()? + 0.0;
            let whole_real = matches!(kind, NumKind::Real) && n.fract() == 0.0 && n.abs() < 1e7;
            let text = if whole_real { format!("{n}.0") } else { format!("{n}") };
            ParamValue::Expr(noshape_units::ExprValue { text, cached: Some(noshape_units::Quantity::new(n, noshape_units::Dim::UNITLESS)) })
        }
        // A length or angle in the document's units, even in its box (live fv51-variable-too-big s17: the vertex Radius
        // filletEditLogic fills reads "3 mm" focused). A length to 5 decimals (rc138-target-abc: "91.69259 mm" focused).
        ParamKindFs::Num { kind: NumKind::Angle, .. } => {
            ParamValue::Expr(noshape_units::ExprValue::from_quantity(noshape_units::Quantity::new(host::angle_of(v)?, noshape_units::Dim::ANGLE), units))
        }
        ParamKindFs::Num { .. } => {
            let q = noshape_units::Quantity::new(host::length_of(v)?, noshape_units::Dim::LENGTH);
            ParamValue::Expr(noshape_units::ExprValue { text: noshape_units::delocalize(&noshape_units::format_quantity_with(q, units, 5)), cached: Some(q) })
        }
        ParamKindFs::Enum { tag, .. } => match v {
            Value::Enum(t, o) if t == tag => ParamValue::Enum(type_info(*tag).members.get(*o as usize)?.to_string()),
            _ => return None,
        },
        // std filletEditLogic fills a variable fillet's first vertex.
        ParamKindFs::Array { items, .. } => {
            let mut out = Vec::new();
            for it in v.as_array()?.iter() {
                let mut p = ParamValues::default();
                for d in items {
                    let x = it.get(d.id.as_str());
                    if !x.is_undefined()
                        && let Some(pv) = editing_value(i, cx, d, x, units, src)
                    {
                        p.set(&d.id, pv);
                    }
                }
                out.push(p);
            }
            ParamValue::Array(out)
        }
        // std Loft's connectionEdgeParameters (an array of numbers its editing logic and manipulators keep).
        ParamKindFs::Anything => ParamValue::Text(anything_text(v)?),
        // A LookupTablePath back to the options along the path (std
        // External thread's size from the picked cylinder).
        ParamKindFs::Lookup { table } => {
            let mut path: Vec<String> = Vec::new();
            while let Some(level) = crate::features::hole_tables::dynamic_level(table, &path) {
                let Some(o) = v.get(level.key.as_str()).as_str() else { break };
                path.push(o.to_string());
            }
            ParamValue::Lookup(path)
        }
        _ => return None,
    })
}

/// isAnything parameters whose expression the units can't evaluate but FeatureScript can (a studio's own operators
/// and functions on a variable it set: cf-parametric-curve's `100*#t*cos(#t*200*180*degree)*inch`, `#t` a function):
/// (parameter, the expression as FeatureScript).
fn fs_expressions(ev: &EvalCtx, params: &[ParamDecl], values: &ParamValues) -> Vec<(String, String)> {
    params
        .iter()
        .filter(|d| matches!(d.kind, ParamKindFs::Anything))
        .filter_map(|d| match values.get(&d.id) {
            Some(ParamValue::Text(s)) if !s.starts_with("fs:") && expression_value(ev, s).is_none() => noshape_units::parse(s).ok().and_then(|e| fs_source(&e)).map(|src| (d.id.clone(), src)),
            _ => None,
        })
        .collect()
}

/// An Onshape expression as FeatureScript (`#t` its variable, `300 in` a product with std's unit).
fn fs_source(e: &noshape_units::Expr) -> Option<String> {
    use noshape_units::{AngleUnit, BinaryOp, Constant, Expr, LengthUnit, Unit, UnaryOp};
    let unit = |u: &Unit| -> &'static str {
        match u {
            Unit::Length(LengthUnit::Micrometer) => "(0.001 * millimeter)",
            Unit::Length(LengthUnit::Millimeter) => "millimeter",
            Unit::Length(LengthUnit::Centimeter) => "centimeter",
            Unit::Length(LengthUnit::Meter) => "meter",
            Unit::Length(LengthUnit::Inch) => "inch",
            Unit::Length(LengthUnit::Foot) => "foot",
            Unit::Length(LengthUnit::Yard) => "yard",
            Unit::Angle(AngleUnit::Degree) => "degree",
            Unit::Angle(AngleUnit::Radian) => "radian",
        }
    };
    Some(match e {
        Expr::Number(n) => format!("{n:?}"),
        Expr::WithUnit { expr, unit: u, power } => format!("({} * {}^{power})", fs_source(expr)?, unit(u)),
        Expr::Unit(u) => unit(u).to_string(),
        Expr::Constant(Constant::Pi) => "PI".into(),
        Expr::Constant(Constant::True) => "true".into(),
        Expr::Constant(Constant::False) => "false".into(),
        Expr::Var(name) => format!("getVariable(context, \"{name}\")"),
        Expr::Str(t) => format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")),
        Expr::Unary(UnaryOp::Neg, x) => format!("(-{})", fs_source(x)?),
        Expr::Unary(UnaryOp::Not, x) => format!("(!{})", fs_source(x)?),
        Expr::Binary(op, a, b) => {
            let o = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Rem => "%",
                BinaryOp::Pow => "^",
                BinaryOp::Lt => "<",
                BinaryOp::Le => "<=",
                BinaryOp::Gt => ">",
                BinaryOp::Ge => ">=",
                BinaryOp::Eq => "==",
                BinaryOp::Ne => "!=",
                BinaryOp::And => "&&",
                BinaryOp::Or => "||",
            };
            format!("({} {o} {})", fs_source(a)?, fs_source(b)?)
        }
        Expr::Ternary(c, a, b) => format!("({} ? {} : {})", fs_source(c)?, fs_source(a)?, fs_source(b)?),
        Expr::Call(f, args) => {
            let name = match f.name() {
                "ln" => "log",
                n => n,
            };
            format!("{name}({})", args.iter().map(fs_source).collect::<Option<Vec<_>>>()?.join(", "))
        }
    })
}

/// `definition` with each of `exprs` evaluated as FeatureScript in the studio's scope (its exported operators and
/// functions), the context as `context`; one that fails stays out, as before.
fn with_fs_expressions(i: &mut Interp, module: Option<&Arc<CompiledModule>>, exprs: &[(String, String)], definition: Value, ctx: &Value) -> Value {
    let Some(m) = module.filter(|_| !exprs.is_empty()) else { return definition };
    struct Studio<'a>(&'a Arc<CompiledModule>);
    impl Resolver for Studio<'_> {
        fn resolve(&self, path: &str) -> Option<(Arc<str>, Arc<str>)> {
            (path == &*self.0.path).then(|| (self.0.path.clone(), Arc::from("")))
        }
        fn cached(&self, path: &str) -> Option<Arc<CompiledModule>> {
            (path == &*self.0.path).then(|| self.0.clone())
        }
    }
    let v = m.version.unwrap_or(noshape_featurescript::STD_VERSION);
    let mut src = format!("FeatureScript {v};\nimport(path : \"onshape/std/geometry.fs\", version : \"{v}.0\");\nimport(path : \"{}\", version : \"\");\n", m.path);
    for (k, (_, e)) in exprs.iter().enumerate() {
        src += &format!("export function anything{k}(context) {{ return {e}; }}\n");
    }
    let Ok(compiled) = compile_module(&format!("{}#parameters", m.path), &src, &Studio(m)) else { return definition };
    let Value::Map(map, tag) = definition else { return definition };
    let mut map = Arc::unwrap_or_clone(map);
    for (k, (id, _)) in exprs.iter().enumerate() {
        if let Some(f) = compiled.functions(&format!("anything{k}"))
            && let Ok(v) = i.call_set(&f, vec![ctx.clone()])
        {
            map.insert(Value::str(id.as_str()), v);
        }
    }
    Value::Map(Arc::new(map), tag)
}

/// An `isAnything` parameter's value as stored (numbers, booleans, strings and arrays of them, as "fs:" and JSON);
/// `None` for anything else.
pub(crate) fn anything_text(v: &Value) -> Option<String> {
    fn json(v: &Value) -> Option<serde_json::Value> {
        Some(match v {
            Value::Number(n, _) => serde_json::Value::from(*n),
            Value::Bool(b, _) => serde_json::Value::Bool(*b),
            Value::Str(s, _) => serde_json::Value::String(s.to_string()),
            Value::Array(a, _) => serde_json::Value::Array(a.iter().map(json).collect::<Option<Vec<_>>>()?),
            _ => return None,
        })
    }
    Some(format!("fs:{}", json(v)?))
}

/// An `isAnything` parameter written as an expression (live keeps it as a quantity's, Parameter pattern's
/// "[15,20,25]"): its value, arrays element by element; `None` when it doesn't evaluate.
fn expression_value(ev: &EvalCtx, text: &str) -> Option<Value> {
    let t = text.trim();
    let Some(inner) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) else {
        let q = ev.eval_any(t).ok()?;
        return Some(if q.dim == noshape_units::Dim::LENGTH {
            host::length_value(q.value)
        } else if q.dim == noshape_units::Dim::ANGLE {
            host::angle_value(q.value)
        } else {
            Value::num(q.value)
        });
    };
    // The elements at the top level (commas outside brackets and parentheses).
    let (mut items, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (k, c) in inner.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                items.push(&inner[start..k]);
                start = k + 1;
            }
            _ => {}
        }
    }
    if !inner.trim().is_empty() {
        items.push(&inner[start..]);
    }
    Some(Value::array(items.iter().map(|x| expression_value(ev, x)).collect::<Option<Vec<_>>>()?))
}

/// [`anything_text`] back to its value (other text is a string).
pub(crate) fn anything_value(t: &str) -> Value {
    fn value(j: &serde_json::Value) -> Value {
        match j {
            serde_json::Value::Number(n) => Value::num(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::Bool(b) => Value::bool(*b),
            serde_json::Value::String(s) => Value::str(s.as_str()),
            serde_json::Value::Array(a) => Value::array(a.iter().map(value).collect()),
            _ => Value::Undefined,
        }
    }
    match t.strip_prefix("fs:").and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()) {
        Some(j) => value(&j),
        None => Value::str(t),
    }
}

/// One entry of the FeatureScript notices panel's Monitor (live
/// dom/fs-probe-output.txt): the message, then stack rows of
/// (`line:col`, `module (function)`), the last row being the Part Studio
/// and feature (`fs probe test (FS probe 1)`, no position).
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorEntry {
    pub message: String,
    pub severity: super::Severity,
    /// (tab, line, column) of the first row, to jump to.
    pub at: Option<(crate::document::TabId, usize, usize)>,
    pub rows: Vec<(String, String)>,
    /// Where each of `rows` leads (live 2467: the stack rows are the links, the notice itself only folds them).
    pub links: Vec<StackLink>,
}

/// A notice's stack row's link (live 2467).
#[derive(Clone, Debug, PartialEq)]
pub enum StackLink {
    None,
    /// A line (1-based, as shown) of a Feature Studio of the document.
    Studio(crate::document::TabId, usize, usize),
    /// A line of a std module ("onshape/std/feature.fs"): its source, read-only.
    Std(String, usize, usize),
    /// A tab (the Part Studio whose feature ran).
    Tab(crate::document::TabId),
}

/// A runtime notice as a Monitor entry: the message, its stack rows
/// (`line:col`, `module (function)`), innermost first, then `last` (the
/// Part Studio and feature, no position).
fn notice_entry(doc: &crate::document::Document, n: &noshape_featurescript::interp::Notice, last: String, last_tab: Option<crate::document::TabId>) -> MonitorEntry {
    use crate::document::TabId;
    let module_tab = |m: &str| m.strip_prefix("tab:").and_then(|t| u64::from_str_radix(t, 16).ok()).map(TabId);
    let module_name = |m: &str| match module_tab(m) {
        Some(t) => doc.tab(t).map(|t| t.name.clone()).unwrap_or_else(|| m.to_string()),
        None => m.to_string(),
    };
    let place = |module: &str, function: &str| if function.is_empty() { module_name(module) } else { format!("{} ({function})", module_name(module)) };
    let link = |module: &str, line: u32, col: u32| match module_tab(module) {
        Some(t) => StackLink::Studio(t, line as usize, col as usize),
        None if module.starts_with("onshape/std/") => StackLink::Std(module.to_string(), line as usize, col as usize),
        None => StackLink::None,
    };
    let mut rows = Vec::new();
    let mut links = Vec::new();
    let innermost = n.trace.last().map(|f| f.function.to_string()).unwrap_or_default();
    rows.push((format!("{}:{}", n.pos.line, n.pos.col), place(&n.module, &innermost)));
    links.push(link(&n.module, n.pos.line, n.pos.col));
    // Call sites, innermost first; the host's call (no module) ends the stack.
    for k in (0..n.trace.len()).rev() {
        let fr = &n.trace[k];
        if fr.module.is_empty() {
            break;
        }
        let caller = if k > 0 { n.trace[k - 1].function.to_string() } else { String::new() };
        rows.push((format!("{}:{}", fr.pos.line, fr.pos.col), place(&fr.module, &caller)));
        links.push(link(&fr.module, fr.pos.line, fr.pos.col));
    }
    rows.push((String::new(), last));
    links.push(last_tab.map_or(StackLink::None, StackLink::Tab));
    let at = module_tab(&n.module).map(|t| (t, n.pos.line as usize, n.pos.col as usize));
    let severity = match n.kind {
        noshape_featurescript::NoticeKind::Error => super::Severity::Error,
        noshape_featurescript::NoticeKind::Warning => super::Severity::Warning,
        noshape_featurescript::NoticeKind::Info => super::Severity::Info,
    };
    MonitorEntry { message: n.message.clone(), severity, at, rows, links }
}

/// Profile of a Part Studio's last regeneration: time per Feature Studio
/// line, summed over its custom features (live "Profile": bars beside the
/// lines that ran).
pub fn profile(doc: &crate::document::Document, part_studio: crate::document::TabId) -> HashMap<crate::document::TabId, std::collections::BTreeMap<u32, std::time::Duration>> {
    use crate::document::{TabContent, TabId};
    let mut out: HashMap<TabId, std::collections::BTreeMap<u32, std::time::Duration>> = HashMap::new();
    let Some(TabContent::PartStudio(ps)) = doc.tab(part_studio).map(|t| &t.content) else { return out };
    for f in ps.features.iter().filter(|f| !f.suppressed && super::is_custom(&f.type_id)) {
        let Some(o) = output_of(f.id) else { continue };
        for (module, line, t) in &o.line_times {
            let Some(tab) = module.strip_prefix("tab:").and_then(|t| u64::from_str_radix(t, 16).ok()).map(TabId) else { continue };
            *out.entry(tab).or_default().entry(*line).or_default() += *t;
        }
    }
    out
}

/// The notices of a custom table run as Monitor entries, ending with
/// `last` ("pvz 2parts (main)", live 652).
pub fn notice_entries(doc: &crate::document::Document, notices: &[noshape_featurescript::interp::Notice], last: &str) -> Vec<MonitorEntry> {
    notices.iter().map(|n| notice_entry(doc, n, last.to_string(), None)).collect()
}

/// Monitor contents of a Part Studio: the compile warnings / infos of the
/// Feature Studios its custom features come from (not parse warnings) and the
/// features' runtime notices, ordered like Onshape's (live fs-errors3.txt):
/// notices in Feature Studios first, then those in the standard library, each
/// by line, a compile notice before runtime ones on its line; then the
/// printed text.
/// The feature an open dialog is creating or editing, by Part Studio: it runs (its notices are in [`outputs`]) before
/// the document has it, and the notices panel lists it too (live: a new custom feature's errors show while its
/// dialog is open).
static DRAFTS: LazyLock<Mutex<HashMap<crate::document::TabId, crate::partstudio::Feature>>> = LazyLock::new(Default::default);

/// The Part Studio's open dialog's feature (`None`: no dialog).
pub fn set_draft(part_studio: crate::document::TabId, feature: Option<crate::partstudio::Feature>) {
    let mut d = DRAFTS.lock();
    match feature {
        Some(f) => {
            d.insert(part_studio, f);
        }
        None => {
            d.remove(&part_studio);
        }
    }
}

pub fn monitor(doc: &crate::document::Document, part_studio: crate::document::TabId) -> (Vec<MonitorEntry>, String) {
    use crate::document::{TabContent, TabId};
    let Some(tab) = doc.tab(part_studio) else { return (Vec::new(), String::new()) };
    let TabContent::PartStudio(ps) = &tab.content else { return (Vec::new(), String::new()) };
    let module_tab = |m: &str| m.strip_prefix("tab:").and_then(|t| u64::from_str_radix(t, 16).ok()).map(TabId);
    let module_name = |m: &str| match module_tab(m) {
        Some(t) => doc.tab(t).map(|t| t.name.clone()).unwrap_or_else(|| m.to_string()),
        None => m.to_string(),
    };
    // (in the standard library, line, runtime) for the ordering.
    let mut entries: Vec<((bool, u32, bool), MonitorEntry)> = Vec::new();
    let mut text = String::new();
    let mut studios_done = Vec::new();
    let scripts = super::DocumentScripts::from_document(doc);
    // The open dialog's feature in place of the stored one, or after the others when it's new.
    let draft = DRAFTS.lock().get(&part_studio).cloned();
    let mut features: Vec<&crate::partstudio::Feature> = ps.features.iter().map(|f| draft.as_ref().filter(|d| d.id == f.id).unwrap_or(f)).collect();
    if let Some(d) = draft.as_ref().filter(|d| ps.features.iter().all(|f| f.id != d.id)) {
        features.push(d);
    }
    for f in features.into_iter().filter(|f| !f.suppressed && super::is_custom(&f.type_id)) {
        let Some((studio_tab, _)) = super::parse_type_id(&f.type_id) else { continue };
        if !studios_done.contains(&studio_tab)
            && let Some(studio) = super::CustomFeatureProvider::studio(&*scripts, studio_tab)
        {
            studios_done.push(studio_tab);
            for d in studio.diagnostics.iter().filter(|d| d.severity != super::Severity::Error && !d.parse) {
                let pos = if d.line > 0 { format!("{}:{}", d.line, d.column) } else { String::new() };
                entries.push(((false, d.line as u32, false), MonitorEntry { message: d.message.clone(), severity: d.severity, at: (d.line > 0).then_some((studio.tab, d.line, d.column)), rows: vec![(pos, module_name(&format!("tab:{studio_tab}")))], links: vec![if d.line > 0 { StackLink::Studio(studio.tab, d.line, d.column) } else { StackLink::None }] }));
            }
        }
        let Some(out) = output_of(f.id) else { continue };
        for n in out.notices.iter() {
            entries.push(((n.module.starts_with("onshape/std/"), n.pos.line, true), notice_entry(doc, n, format!("{} ({})", tab.name, out.feature_name), Some(tab.id))));
        }
        text.push_str(&out.output);
    }
    entries.sort_by_key(|(k, _)| *k);
    (entries.into_iter().map(|(_, e)| e).collect(), text)
}
