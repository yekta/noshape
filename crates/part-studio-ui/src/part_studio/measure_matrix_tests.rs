//! The measure matrix against live (P1 12-03): every selection of docs/parity/measure-matrix-live-<kind>.json on the
//! "measure-matrix" start, in the Part Studio or with its sketch open: the quick readout and the Measure panel's rows
//! (names, values, units, in order). `MEASURE_MATRIX_OUT=<dir>` writes ours in live's shape
//! (measure-matrix-ours-<kind>.json); `MEASURE_SEL=<part of an id>` runs only those selections ("<kind>#<index>").

use super::*;
use glam::DVec3;
use serde_json::{Value, json};
use crate::sketch_mode::PickList;

/// Files whose every selection must match live, but for [`GAPS`]; the others are only reported.
const CHECKED: &[&str] = &[];

/// Selections of [`CHECKED`] files ours doesn't match yet ("<kind>#<index>"); the test fails when one's status moves.
const GAPS: &[&str] = &[];

/// Panel lines a kernel ticket owes: ("<kind>#<index>", ours, live); ours stands in for live's only while it is exactly
/// the recorded value. Drop each when its ticket lands. EXTRUDED-CIRCLE-FRAME: our extruded circle edges start at the
/// cylinder's seam (-X), live's at the sketch circle's x (+X).
const KERNEL_TICKETS: &[(&str, &str, &str)] = &[
    ("circle#14", "svg-icon-XLinearLimitMin: -10.000 mm", "svg-icon-XLinearLimitMin: 10.000 mm"),
    ("circle#14", "svg-icon-XLinearLimitMax: -10.000 mm", "svg-icon-XLinearLimitMax: 10.000 mm"),
];

/// Selections whose Max dist is reached all round a circle about Z (coaxial circles and cylinders, a ring about a disc):
/// live's X and Y land wherever its search stopped (40°, -58.2°, 43.2°, 43.65°, 135°: no rule), so ours stand in for
/// them while their X-Y length is live's within display rounding (the distance and Z still match exactly).
const CONTINUOUS_TIE: &[&str] = &["circle#6", "cylinder#1", "cylinder#9", "s-circle#3", "s-circle#7", "s-region#1", "s-region#3"];

/// Selections whose Max dist is reached by mirrored pairs (two parallel splines' crossed ends, a line's two ends to a
/// face's corners, a cylinder's two rims): live's pair follows neither pick order nor coordinates (12 pairs, live's
/// measure-matrix-live-ties.json: least (dz, dy, dx) and "first pick at the larger x" each fit 10), so ours stand in
/// for its X, Y and Z while they are live's up to sign.
const DISCRETE_TIE: &[&str] = &["ellipse#3", "s-line#26", "spline#1", "spline#8"];

/// A Max dist row's X, Y and Z lines in `p` (their indexes and values, mm).
fn max_xyz(p: &[String]) -> Option<[(usize, f64); 3]> {
    let at = |axis: &str| {
        let key = format!("svg-icon-{axis}LinearLimitMax: ");
        p.iter().enumerate().find_map(|(i, l)| Some((i, l.strip_prefix(&key)?.strip_suffix(" mm")?.parse().ok()?)))
    };
    Some([at("X")?, at("Y")?, at("Z")?])
}

/// Picks live took other than the file says: ("<kind>#<index>", pick, kind, at mm, what live took).
const LIVE_PICKS: &[(&str, usize, &str, [f64; 3], &str)] = &[
    ("s-circle#1", 1, "sketch point", [90.0, -67.0, 0.0], "the circles' shared centre (Length is the r 6 circle's alone)"),
    ("s-circle#5", 1, "sketch point", [90.0, -67.0, 0.0], "the circles' shared centre (Length is the r 6 circle's alone)"),
];

fn repo() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Live's files by kind.
fn live_files() -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = std::fs::read_dir(repo().join("docs/parity"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let kind = name.strip_prefix("measure-matrix-live-")?.strip_suffix(".json")?.to_string();
            let text = std::fs::read_to_string(e.path()).ok()?;
            Some((kind, serde_json::from_str(&text).unwrap_or_else(|err| panic!("{name}: {err}"))))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Rows as "<name>: <value> <units>".
fn lines(rows: &Value) -> Vec<String> {
    rows.as_array().into_iter().flatten().map(|r| format!("{}: {} {}", r["name"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or(""), r["units"].as_str().unwrap_or("")).trim().to_string()).collect()
}

/// The sketch a selection is measured in ("context": "sketch"), else none (the Part Studio).
fn open_sketch(sel: &Value) -> Option<String> {
    if !sel["context"].as_str().is_some_and(|c| c.contains("sketch")) {
        return None;
    }
    let named = sel["sketch"].as_str().or_else(|| sel["picks"].as_array()?.iter().find_map(|p| p["sketch"].as_str()));
    Some(named.unwrap_or("Sketch 10").to_string())
}

#[derive(Clone, Debug)]
enum Pick {
    Model(Reference),
    SketchEntity { sketch: noshape_model::reference::FeatureId, entity: u32 },
}

struct Matrix {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
    path: std::path::PathBuf,
}

impl Matrix {
    fn open(cx: &mut TestAppContext, start: Value) -> Self {
        let (window, view) = part_studio_from(cx, "measure-matrix", Some(start));
        cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        draw(cx, window);
        let failed = cx.update(|cx| {
            let v = view.read(cx);
            v.studio(cx).unwrap().features.iter().filter_map(|f| v.display.feature_state(f.id).filter(|s| s.status != noshape_model::display::FeatureStatus::Ok).map(|s| format!("{}: {:?}", f.name, s.message))).collect::<Vec<_>>()
        });
        if !failed.is_empty() {
            eprintln!("measure matrix: the start's {failed:?} didn't regenerate");
        }
        let path = cx.update(|cx| view.read(cx).doc.read(cx).session.path.clone());
        Matrix { window, view, path }
    }

    /// A pick of live's file: {"kind", "at" (mm), "sketch" / "plane" / "feature" / "part"}.
    fn pick(&self, cx: &mut TestAppContext, p: &Value) -> Result<Pick, String> {
        let kind = p["kind"].as_str().unwrap_or("").to_ascii_lowercase();
        let at = p["at"].as_array().and_then(|a| Some(DVec3::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?)));
        let name = |key: &str| p[key].as_str().map(str::to_string);
        if let Some(sketch) = name("sketch") {
            return self.sketch_pick(cx, &sketch, &kind, at.ok_or(format!("no \"at\": {p}"))?);
        }
        if kind == "origin" {
            return Ok(Pick::Model(Reference::Origin));
        }
        if kind.contains("part") {
            let part = name("part").ok_or(format!("no \"part\": {p}"))?;
            return cx.update(|cx| self.view.read(cx).display.bodies.iter().find(|b| b.name == part).map(|b| Pick::Model(Reference::Body(b.id.clone())))).ok_or(format!("no part {part}"));
        }
        if kind.contains("connector") {
            let feature = name("feature").or(name("connector"));
            return cx
                .update(|cx| {
                    let v = self.view.read(cx);
                    let by_name = v.display.connectors.iter().find(|c| feature.as_deref().is_some_and(|f| c.name == f));
                    by_name.or_else(|| at.and_then(|at| v.display.connectors.iter().min_by(|a, b| a.origin.distance(at * 1e-3).total_cmp(&b.origin.distance(at * 1e-3))))).map(|c| Pick::Model(c.reference.clone()))
                })
                .ok_or(format!("no mate connector for {p}"));
        }
        const FACES: [&str; 6] = ["face", "cylinder", "cone", "sphere", "torus", "surface"];
        const EDGES: [&str; 6] = ["edge", "line", "circle", "arc", "spline", "ellipse"];
        let kinds = if FACES.iter().any(|f| kind.contains(f)) {
            "faces"
        } else if kind.contains("vertex") || kind.contains("point") {
            "vertices"
        } else if EDGES.iter().any(|e| kind.contains(e)) {
            "edges"
        } else if kind.contains("plane") {
            let plane = name("plane").or(name("feature")).ok_or(format!("no \"plane\": {p}"))?;
            let shown = cx.update(|cx| self.view.read(cx).display.planes.iter().find(|d| d.name.eq_ignore_ascii_case(&plane)).map(|d| d.reference.clone()));
            return shown.or_else(|| noshape_ops::refs::parse_str(&format!("plane:{plane}"))).map(Pick::Model).ok_or(format!("no plane {plane}"));
        } else {
            return Err(format!("unknown pick kind {kind}: {p}"));
        };
        let at = at.ok_or(format!("no \"at\": {p}"))?;
        let mut ctx = noshape_ops::Ctx::new();
        let args = json!({ "doc": self.path.to_str(), "kind": kinds, "at": [[at.x, at.y, at.z]] });
        let op = noshape_ops::registry::by_tool_name("query_entities").ok_or("no query_entities")?;
        let got = noshape_ops::registry::run(&mut ctx, op, &args).map_err(|e| e.to_json().to_string())?.value;
        let id = got[kinds].get(0).and_then(|v| v["id"].as_str()).ok_or(format!("nothing for {p}: {got}"))?;
        noshape_ops::refs::parse_str(id).map(Pick::Model).ok_or(format!("no reference {id}"))
    }

    /// The entity of `sketch` nearest `at` (mm): a point for "point" / "vertex" kinds, a region for "region", else a
    /// curve; within 0.5 mm.
    fn sketch_pick(&self, cx: &mut TestAppContext, sketch: &str, kind: &str, at: DVec3) -> Result<Pick, String> {
        let at = at * 1e-3;
        cx.update(|cx| {
            let v = self.view.read(cx);
            let s = v.display.sketches.iter().find(|s| s.name == sketch).ok_or(format!("no sketch {sketch}"))?;
            let p3 = |q: [f32; 3]| DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
            if kind.contains("region") {
                let local = s.frame.to_local(at);
                let inside = |r: &noshape_model::display::SketchRegionDisplay| {
                    r.indices.chunks(3).any(|t| {
                        let [a, b, c] = [0, 1, 2].map(|i| s.frame.to_local(p3(r.positions[t[i] as usize])));
                        let side = |p: glam::DVec2, q: glam::DVec2| (q - p).perp_dot(local - p);
                        let (x, y, z) = (side(a, b), side(b, c), side(c, a));
                        (x >= 0.0 && y >= 0.0 && z >= 0.0) || (x <= 0.0 && y <= 0.0 && z <= 0.0)
                    })
                };
                return s.regions.iter().find(|r| inside(r)).map(|r| Pick::Model(Reference::SketchRegion { sketch: s.feature, key: r.key.clone() })).ok_or(format!("no region of {sketch} at {at}"));
            }
            let segment = |a: DVec3, b: DVec3| {
                let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-30)).clamp(0.0, 1.0);
                (a + (b - a) * t).distance(at)
            };
            let best = if kind.contains("point") || kind.contains("vertex") {
                s.points.iter().map(|q| (p3(q.position).distance(at), q.entity)).min_by(|a, b| a.0.total_cmp(&b.0))
            } else {
                s.curves.iter().map(|c| (c.points.windows(2).map(|w| segment(p3(w[0]), p3(w[1]))).fold(f64::INFINITY, f64::min), c.entity)).min_by(|a, b| a.0.total_cmp(&b.0))
            };
            match best {
                Some((d, entity)) if d < 0.5e-3 => Ok(Pick::SketchEntity { sketch: s.feature, entity }),
                _ => Err(format!("no {kind} of {sketch} within 0.5 mm of {at} m ({best:?})")),
            }
        })
    }

    /// Opens `sketch` for editing (none: closes the open one).
    fn enter(&self, cx: &mut TestAppContext, sketch: Option<&str>) {
        if cx.update(|cx| self.view.read(cx).sketch.is_some()) {
            cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| drop(v.finish_sketch(w, cx)))).unwrap();
            wait_until(cx, self.window, |cx| self.view.read(cx).sketch.is_none() && !self.view.read(cx).ui_busy());
        }
        let Some(name) = sketch else { return };
        let id = cx.update(|cx| self.view.read(cx).display.sketches.iter().find(|s| s.name == name).map(|s| s.feature)).unwrap_or_else(|| panic!("no {name}"));
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, self.window, |cx| self.view.read(cx).sketch.is_some() && !self.view.read(cx).ui_busy());
    }

    /// Selects `picks` (the open sketch's own entities in its editor, the rest as model picks).
    fn select(&self, cx: &mut TestAppContext, picks: &[Pick]) {
        cx.update(|cx| {
            self.view.update(cx, |v, cx| {
                let own = |s: &noshape_model::reference::FeatureId| v.sketch.as_ref().is_some_and(|ed| ed.feature == *s);
                let model: Vec<Reference> = picks
                    .iter()
                    .filter_map(|p| match p {
                        Pick::Model(Reference::SketchRegion { sketch, .. }) if own(sketch) => None,
                        Pick::Model(r) => Some(r.clone()),
                        Pick::SketchEntity { sketch, entity } if !own(sketch) => Some(Reference::SketchEntity { sketch: *sketch, entity: *entity }),
                        Pick::SketchEntity { .. } => None,
                    })
                    .collect();
                let mine: Vec<noshape_sketch::EntityId> = picks.iter().filter_map(|p| match p {
                    Pick::SketchEntity { sketch, entity } if own(sketch) => Some(noshape_sketch::EntityId(*entity)),
                    _ => None,
                }).collect();
                let regions: Vec<Vec<u32>> = picks.iter().filter_map(|p| match p {
                    Pick::Model(Reference::SketchRegion { sketch, key }) if own(sketch) => Some(key.clone()),
                    _ => None,
                }).collect();
                let feature = v.sketch.as_ref().map(|ed| ed.feature);
                let own_first = |s: &noshape_model::reference::FeatureId| feature == Some(*s);
                match v.sketch.as_mut() {
                    Some(ed) => {
                        ed.selection = mine;
                        ed.selected_regions = regions;
                        ed.selected_constraints.clear();
                        ed.model_selection = model;
                        ed.first_list = match picks.first() {
                            Some(Pick::SketchEntity { sketch, .. }) if own_first(sketch) => PickList::Entities,
                            Some(Pick::Model(Reference::SketchRegion { sketch, .. })) if own_first(sketch) => PickList::Regions,
                            _ => PickList::Model,
                        };
                        v.selection.clear();
                    }
                    None => {
                        v.selection = model;
                        v.selected_features.clear();
                    }
                }
                v.refresh_scene(false, cx);
                cx.notify();
            })
        });
    }

    /// Draws until the selection's measurement is in (a background task), at most 20 s.
    fn settle(&self, cx: &mut TestAppContext) {
        let t = std::time::Instant::now();
        loop {
            draw(cx, self.window);
            let pending = cx.update(|cx| self.view.read(cx).measure_cache.as_ref().is_some_and(|m| m.results.is_none()));
            if !pending || t.elapsed() > std::time::Duration::from_secs(20) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
        }
        draw(cx, self.window);
    }

    fn measure_state(&self, cx: &mut TestAppContext) -> Value {
        cx.update_window(self.window, |_, w, cx| self.view.read(cx).ui_state(w, cx)["measure"].clone()).unwrap()
    }

    /// The Measure panel opened or closed (its "[" shortcut).
    fn panel(&self, cx: &mut TestAppContext, open: bool) {
        if cx.update(|cx| self.view.read(cx).ui.measure_pinned) != open {
            let focus = cx.update(|cx| self.view.read(cx).focus.clone());
            cx.update_window(self.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
            gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_keystrokes("[");
            draw(cx, self.window);
        }
    }

    /// `sel`'s picks selected: our quick readout (panel closed), then the Measure panel's rows.
    fn measure(&self, cx: &mut TestAppContext, sel: &Value) -> Result<(Value, Value), String> {
        let picks: Vec<Pick> = sel["picks"].as_array().ok_or("no \"picks\"")?.iter().map(|p| self.pick(cx, p)).collect::<Result<_, _>>()?;
        self.panel(cx, false);
        // From nothing selected, as live's recorder starts each selection.
        self.select(cx, &[]);
        self.settle(cx);
        self.select(cx, &picks);
        self.settle(cx);
        let quick = self.measure_state(cx)["readout"].clone();
        self.panel(cx, true);
        self.settle(cx);
        // (With a sketch open the state's "measure" is the sketch's readout: the panel's rows are read directly.)
        let panel = cx.update(|cx| self.view.read(cx).ui.measure_panel_state.as_ref().map(|s| s.1["panel"]["items"].clone())).unwrap_or(Value::Null);
        self.panel(cx, false);
        Ok((if quick.is_null() { json!([]) } else { quick }, if panel.is_null() { json!([]) } else { panel }))
    }
}

impl Matrix {
    /// The default view (live's: Trimetric) at `wpp` m/px about `target` (mm).
    fn view_default(&self, cx: &mut TestAppContext, target: DVec3, wpp: f64) {
        let vp = cx.update(|cx| self.view.read(cx).viewport.clone());
        cx.update(|cx| {
            vp.update(cx, |vp, cx| {
                let h = vp.size().y.max(1.0);
                vp.camera.rotation = noshape_render::Camera::rotation_for(noshape_render::StandardView::Trimetric);
                vp.camera.target = target * 1e-3;
                vp.camera.distance = wpp * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
                cx.notify();
            })
        });
        draw(cx, self.window);
    }

    /// The open sketch's entity under the sketch pick at `at` (mm).
    fn sketch_entity(&self, cx: &mut TestAppContext, sketch: &str, at: DVec3) -> noshape_sketch::EntityId {
        let Ok(Pick::SketchEntity { entity, .. }) = self.sketch_pick(cx, sketch, "edge", at) else { panic!("no curve at {at}") };
        noshape_sketch::EntityId(entity)
    }

    /// A Select click at the pixel of `at` (mm) in the open sketch, from an empty selection; what it selects.
    fn sketch_click(&self, cx: &mut TestAppContext, at: DVec3) -> Vec<noshape_sketch::EntityId> {
        self.sketch_click_lit(cx, at, None)
    }

    /// [`Self::sketch_click`] with `lit` the hover (the GPU's pick) at the press.
    fn sketch_click_lit(&self, cx: &mut TestAppContext, at: DVec3, lit: Option<Reference>) -> Vec<noshape_sketch::EntityId> {
        cx.update_window(self.window, |_, w, cx| {
            self.view.update(cx, |v, cx| {
                v.sketch.as_mut().unwrap().selection.clear();
                v.sketch.as_mut().unwrap().model_selection.clear();
                let vp = v.viewport.clone();
                let position = vp.read(cx).project(at * 1e-3).expect("on screen");
                vp.update(cx, |vp, _| vp.place_pointer(position));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position, modifiers: Modifiers::default() }, w, cx);
                if lit.is_some() {
                    v.hover = lit.clone();
                }
                for ev in [
                    ViewportEvent::ToolDown { position, modifiers: Modifiers::default(), click_count: 1 },
                    ViewportEvent::ToolUp { position, modifiers: Modifiers::default() },
                ] {
                    v.on_viewport_event(&vp, &ev, w, cx);
                }
            })
        })
        .unwrap();
        draw(cx, self.window);
        cx.update(|cx| self.view.read(cx).sketch.as_ref().unwrap().selection.clone())
    }
}

fn measure_matrix(cx: &mut TestAppContext) -> Matrix {
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    Matrix::open(cx, starts["measure-matrix"].clone())
}

/// A click 5.6 px off a sketch spline selects it with its sketch open, as in the Part Studio (live
/// measure-matrix-live-s-line.json#18, take mmf3-s-line-sk1; qa mmq-14): the start's view, 0.063 mm/px about
/// (116, -60.13, 0) (30 notches in there), Sketch 10's spline 0.377 mm away at (115.777, -60.434).
#[gpui::test]
fn a_click_just_off_a_sketch_spline_selects_it_in_its_sketch(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    m.view_default(cx, DVec3::new(116.0, -60.13, 0.0), 0.063e-3);
    m.enter(cx, Some("Sketch 10"));
    let spline = m.sketch_entity(cx, "Sketch 10", DVec3::new(115.777, -60.434, 0.0));
    assert_eq!(m.sketch_click(cx, DVec3::new(116.0, -60.13, 0.0)), vec![spline]);
}

/// Mate connector 1's row, then Part 1 (live mmq-07, qa MEASURE-MC-PLUS-PART): the selection keeps the pick order and
/// the readout and panel read the connector's origin, "Point" (80, -15, 20) mm.
#[gpui::test]
fn a_mate_connectors_row_and_a_part_read_the_connectors_point(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    cx.update(|cx| m.view.update(cx, |v, cx| {
        let mc = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Mate connector 1").unwrap().id;
        v.click_feature(mc, false, cx);
        let part = v.display.bodies.iter().find(|b| b.name == "Part 1").unwrap().id.clone();
        v.selection.push(Reference::Body(part));
    }));
    m.settle(cx);
    let kinds = cx.update_window(m.window, |_, w, cx| m.view.read(cx).ui_state(w, cx)["selection"]["items"].clone()).unwrap();
    let kinds: Vec<&str> = kinds.as_array().unwrap().iter().filter_map(|i| i["kind"].as_str()).collect();
    assert_eq!(kinds, ["FEATURE", "BODY"], "in pick order");
    let point = |v: &Value| ["80.000", "-15.000", "20.000"].iter().all(|n| v.to_string().contains(n)) && v.to_string().contains("Point");
    let quick = m.measure_state(cx)["readout"].clone();
    assert!(point(&quick), "quick readout: {quick}");
    m.panel(cx, true);
    m.settle(cx);
    let panel = cx.update(|cx| m.view.read(cx).ui.measure_panel_state.as_ref().map(|s| s.1["panel"]["items"].clone())).unwrap_or(Value::Null);
    assert!(point(&panel), "panel: {panel}");
}

/// Sketch 10 open in the default view, clicks 3, 5 and 7 px out from the top of its circle (90, -67) r 6 take the circle at fit
/// (0.357 mm/px) and 20 notches in (0.112), and from its arc (65, -70) r 12 at 25 deg 20 notches in, 3 and 5 px but
/// not 7 (live/qa/pick-matrix-1203 pk-sk-circle-z0, -z20, pk-sk-arc-z20; qa FEEL-SKETCH-CIRCLE-REACH-7PX).
#[gpui::test]
fn clicks_off_a_sketch_circle_and_arc_reach_as_live(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    m.view_default(cx, DVec3::new(90.0, -61.0, 0.0), 0.357e-3);
    m.enter(cx, Some("Sketch 10"));
    let circle = m.sketch_entity(cx, "Sketch 10", DVec3::new(90.0, -61.0, 0.0));
    let arc = m.sketch_entity(cx, "Sketch 10", DVec3::new(75.876, -64.929, 0.0));
    let mut wrong = Vec::new();
    for (wpp, y) in [(0.357e-3, [-59.381, -58.301, -57.221]), (0.112e-3, [-60.49, -60.15, -59.81])] {
        m.view_default(cx, DVec3::new(90.0, -61.0, 0.0), wpp);
        for (px, y) in [3, 5, 7].into_iter().zip(y) {
            let got = m.sketch_click(cx, DVec3::new(90.0, y, 0.0));
            if got != vec![circle] {
                wrong.push(format!("circle {px} px at {wpp}: {got:?}"));
            }
        }
    }
    m.view_default(cx, DVec3::new(75.876, -64.929, 0.0), 0.112e-3);
    for (px, at, takes) in [(3, (76.182, -64.786), true), (5, (76.387, -64.69), true), (7, (76.591, -64.595), false)] {
        let got = m.sketch_click(cx, DVec3::new(at.0, at.1, 0.0));
        if got.contains(&arc) != takes {
            wrong.push(format!("arc {px} px: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Clicks 3, 5 and 7 px off Sketch 10's line at (25, -60) and Sketch 9's ellipse at (336, -4.804), each with its sketch
/// open in the default view, take the curve at fit (0.357 mm/px) and 20 notches in (0.112), as live
/// (live/qa/pick-matrix-1203 pk-sk-line-z0, -z20, pk-sk-ellipse-z0, -z20; qa FEEL-SKETCH-CIRCLE-REACH-7PX).
#[gpui::test]
fn clicks_7_px_off_a_sketch_line_and_ellipse_take_them_as_live(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    let mut wrong = Vec::new();
    let cases = [
        ("Sketch 10", DVec3::new(25.0, -60.0, 0.0), [[(25.0, -58.381), (25.0, -57.301), (25.0, -56.221)], [(25.0, -59.49), (25.0, -59.15), (25.0, -58.81)]]),
        ("Sketch 9", DVec3::new(336.0, -4.804, 0.0), [[(336.372, -3.517), (336.619, -2.659), (336.867, -1.801)], [(336.117, -4.398), (336.195, -4.128), (336.273, -3.858)]]),
    ];
    for (sketch, on, zooms) in cases {
        m.view_default(cx, on, 0.357e-3);
        m.enter(cx, Some(sketch));
        let curve = m.sketch_entity(cx, sketch, on);
        for (wpp, at) in [0.357e-3, 0.112e-3].into_iter().zip(zooms) {
            m.view_default(cx, on, wpp);
            for (px, at) in [3, 5, 7].into_iter().zip(at) {
                let got = m.sketch_click(cx, DVec3::new(at.0, at.1, 0.0));
                if got != vec![curve] {
                    wrong.push(format!("{sketch} {px} px at {wpp}: {got:?}"));
                }
            }
        }
        m.enter(cx, None);
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// With Sketch 10 open, a click on Part 1's left bottom edge's lit midpoint (the edge behind the part's front) selects
/// the midpoint, as in the Part Studio (live/qa/pick-matrix-1203 pk-occ-sk-hidden-left-edge: POINT Part 1; qa
/// FEEL-SKETCH-OPEN-PART-POINT-PICK).
#[gpui::test]
fn a_click_on_a_part_edges_lit_midpoint_selects_it_in_a_sketch(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    m.view_default(cx, DVec3::new(10.0, -15.0, 0.0), 0.357e-3);
    m.enter(cx, Some("Sketch 10"));
    let Ok(Pick::Model(edge)) = m.pick(cx, &json!({ "kind": "edge", "at": [10.0, -15.0, 0.0] })) else { panic!("no edge") };
    let mid = Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint };
    assert_eq!(m.sketch_click_lit(cx, DVec3::new(10.0, -15.0, 0.0), Some(mid.clone())), vec![]);
    assert_eq!(cx.update(|cx| m.view.read(cx).sketch.as_ref().unwrap().model_selection.clone()), vec![mid]);
}

/// Every recorded selection against live's rows. Prints each one (= / ≠ with ours); fails when a [`CHECKED`] file's
/// selection differs and isn't a gap, or a gap matches.
#[gpui::test]
fn the_measure_matrix_matches_lives_files(cx: &mut TestAppContext) {
    let files = live_files();
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let Some(start) = starts.get("measure-matrix").cloned().filter(|_| !files.is_empty()) else {
        eprintln!("measure matrix: no start or no live files yet");
        return;
    };
    let m = Matrix::open(cx, start);
    let only = std::env::var("MEASURE_SEL").ok();
    // The Part Studio's selections first, then each sketch's with it open.
    let mut jobs: Vec<(usize, usize, Option<String>)> = files.iter().enumerate().flat_map(|(fi, (_, f))| f["selections"].as_array().into_iter().flatten().enumerate().map(move |(si, s)| (fi, si, open_sketch(s)))).collect();
    jobs.sort_by(|a, b| a.2.cmp(&b.2));
    let mut ours: Vec<Value> = files.iter().map(|f| f.1.clone()).collect();
    let (mut report, mut moved, mut allowed) = (Vec::new(), Vec::new(), 0);
    let mut open: Option<String> = None;
    for (fi, si, sketch) in jobs {
        let id = format!("{}#{si}", files[fi].0);
        if only.as_deref().is_some_and(|o| !id.contains(o)) {
            continue;
        }
        if open != sketch {
            m.enter(cx, sketch.as_deref());
            open = sketch;
        }
        let mut sel = files[fi].1["selections"][si].clone();
        if let Some((_, i, kind, at, _)) = LIVE_PICKS.iter().find(|l| l.0 == id) {
            sel["picks"][*i] = json!({ "kind": kind, "at": at, "sketch": sel["picks"][*i]["sketch"] });
        }
        let sel = &sel;
        let picks: Vec<String> = sel["picks"].as_array().into_iter().flatten().map(|p| p["kind"].as_str().unwrap_or("?").to_string()).collect();
        let (want_quick, want_panel) = (lines(&sel["quick"]), lines(&sel["panel"]));
        let (ok, why) = match m.measure(cx, sel) {
            Ok((quick, panel)) => {
                let (q, mut p) = (lines(&quick), lines(&panel));
                for (_, ours, live) in KERNEL_TICKETS.iter().filter(|t| t.0 == id) {
                    if let Some(line) = p.iter_mut().find(|l| l == ours) {
                        *line = live.to_string();
                        allowed += 1;
                    }
                }
                if let (Some(o), Some(l)) = (max_xyz(&p), max_xyz(&want_panel)) {
                    let continuous = CONTINUOUS_TIE.contains(&id.as_str()) && o[2].1 == l[2].1 && (o[0].1.hypot(o[1].1) - l[0].1.hypot(l[1].1)).abs() <= 0.002;
                    let discrete = DISCRETE_TIE.contains(&id.as_str()) && o.iter().zip(&l).all(|(o, l)| o.1.abs() == l.1.abs());
                    if continuous || discrete {
                        for (oi, li) in o.iter().zip(&l) {
                            if p[oi.0] != want_panel[li.0] {
                                p[oi.0] = want_panel[li.0].clone();
                                allowed += 1;
                            }
                        }
                    }
                }
                ours[fi]["selections"][si]["quick"] = quick;
                ours[fi]["selections"][si]["panel"] = panel;
                let panel_ok = sel["panel"].is_null() || p == want_panel;
                (q == want_quick && panel_ok, format!("ours quick {q:?}{}", if panel_ok { String::new() } else { format!(", panel {p:?}") }))
            }
            Err(e) => (false, e),
        };
        let ctx = open.as_deref().unwrap_or("part studio");
        report.push(format!("{} {id} {picks:?} in {ctx}: live quick {want_quick:?}{}", if ok { "=" } else { "≠" }, if ok { String::new() } else { format!("\n    {why}\n    live panel {want_panel:?}") }));
        if CHECKED.contains(&files[fi].0.as_str()) && ok == GAPS.contains(&id.as_str()) {
            moved.push(id);
        }
    }
    m.enter(cx, None);
    if let Ok(dir) = std::env::var("MEASURE_MATRIX_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        for ((kind, _), v) in files.iter().zip(&ours) {
            std::fs::write(std::path::Path::new(&dir).join(format!("measure-matrix-ours-{kind}.json")), serde_json::to_string_pretty(v).unwrap()).unwrap();
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("measure matrix: {matched} / {} selections match live ({allowed} lines allowed for kernel tickets and ties)\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "selections whose status moved (update GAPS): {moved:?}");
}

/// qa FEEL-SKETCH-HIDDEN-OTHER-SKETCH-OVER-EDGE (take mmq-17; live measure-matrix s-circle#9): with Sketch 10 open, in
/// the fit view a click on Part 1's front top edge takes the edge, not Sketch 1's line behind the part on the same pixel.
#[gpui::test]
fn a_sketchs_pick_takes_the_edge_in_front(cx: &mut TestAppContext) {
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let m = Matrix::open(cx, starts["measure-matrix"].clone());
    m.enter(cx, Some("Sketch 10"));
    let (window, view) = (m.window, m.view.clone());
    keys(cx, window, &["f"]);
    draw(cx, window);
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(DVec3::new(28., -30., 20.) * 1e-3)).unwrap();
    click(cx, window, &view, (at.x, at.y));
    draw(cx, window);
    let picked = cx.update(|cx| {
        let ed = view.read(cx).sketch.as_ref().unwrap();
        (ed.selection.len(), ed.model_selection.iter().map(|r| format!("{r:?}").chars().take(12).collect::<String>()).collect::<Vec<_>>())
    });
    assert!(picked.0 == 0 && picked.1.len() == 1 && picked.1[0].starts_with("Edge"), "the edge in front: {picked:?}");
}

/// qa FRAME-CHIP-EDGE-POINT (live fr121-block-l s10: "Edge of Extrude 1" twice): Frame's Selections take no edge
/// midpoints (std's `AllowEdgePoint.NO`): the pointer at an edge's middle targets the edge there, its midpoint without
/// a dialog.
#[gpui::test]
fn frames_selections_take_the_edge_at_its_midpoint(cx: &mut TestAppContext) {
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let m = Matrix::open(cx, starts["measure-matrix"].clone());
    let (window, view) = (m.window, m.view.clone());
    keys(cx, window, &["f"]);
    draw(cx, window);
    let mid = DVec3::new(50., -15., 20.) * 1e-3;
    let (edge, at) = cx.update(|cx| {
        let v = view.read(cx);
        let e = v.display.bodies.iter().flat_map(|b| &b.edge_refs).find(|e| v.edge_midpoint(e).is_some_and(|p| p.distance(mid) < 1e-6)).expect("the edge").clone();
        let picks = &v.built.as_ref().expect("built").picks;
        let t = picks.ids_for(&e).first().and_then(|id| picks.get(*id).cloned()).expect("its pick");
        (t, v.viewport.read(cx).project(mid).unwrap())
    });
    let hover_at_mid = |cx: &mut TestAppContext| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(gpui_kit::px(at.x as f32), gpui_kit::px(at.y as f32)), None, Modifiers::default());
        view.update(cx, |v, cx| {
            v.ui.hover_pick = Some(edge.clone());
            v.ui.pointer = Some(at);
            v.ui.midpoint_armed = None;
            v.update_hover(cx);
            format!("{:?}", v.hover).chars().take(14).collect::<String>()
        })
    };
    let bare = hover_at_mid(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("frame", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let in_frame = hover_at_mid(cx);
    assert_eq!((bare.as_str(), in_frame.as_str()), ("Some(Implicit ", "Some(Edge(Edge"), "(no dialog, Frame's Selections): the target at the edge's midpoint");
}

/// qa FEEL-PS-SKETCH-MIDPOINT-REACH (live pk-ps-line-z0, pk-ps-arc-z0, pk-ps-spline-z0): in the Part Studio, with Sketch 10
/// shown, the pointer on its line, arc or spline that far from the curve's midpoint (px, as live's clicks) targets the
/// curve, not the midpoint; on a line's or arc's midpoint it is the midpoint, a spline has none.
#[gpui::test]
fn a_shown_sketch_curves_midpoint_takes_a_smaller_square_than_an_edges(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_shown_sketch_curves_midpoint_takes_a_smaller_square_than_an_edges") {
        return;
    }
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let m = Matrix::open(cx, starts["measure-matrix"].clone());
    let (window, view) = (m.window, m.view.clone());
    keys(cx, window, &["f"]);
    draw(cx, window);
    let curve_at = |cx: &mut TestAppContext, mid: DVec3| {
        cx.update(|cx| {
            let v = view.read(cx);
            let picks = &v.built.as_ref().expect("built").picks;
            let t = picks.ids_where(|t| t.kind == crate::scene_builder::PickKind::SketchCurve).filter_map(|id| picks.get(id)).find(|t| v.edge_midpoint(&t.reference).is_some_and(|p| p.distance(mid * 1e-3) < 1e-4)).expect("the curve").clone();
            (t, v.viewport.read(cx).project(mid * 1e-3).unwrap())
        })
    };
    let target = |cx: &mut TestAppContext, t: &crate::scene_builder::PickTarget, at: glam::DVec2| {
        let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
        // Moved there twice, as a pointer that settles.
        for _ in 0..2 {
            cx.executor().advance_clock(std::time::Duration::from_millis(300));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(origin.x + gpui_kit::px(at.x as f32), origin.y + gpui_kit::px(at.y as f32)), None, Modifiers::default());
        }
        view.update(cx, |v, cx| {
            v.ui.hover_pick = Some(t.clone());
            v.ui.pointer = Some(at);
            v.ui.midpoint_armed = None;
            v.update_hover(cx);
            format!("{:?}", v.hover).chars().take(14).collect::<String>()
        })
    };
    let arc_mid = DVec3::new(65. + 12. * 45f64.to_radians().cos(), -70. + 12. * 45f64.to_radians().sin(), 0.);
    let mut got = vec![];
    // The spline's middle (119.78, -65.64): live's 3 px click on it (pk-ps-spline-z0) is (3.19, 2.46) px off.
    let cases = [(DVec3::new(30., -60., 0.), true, vec![(-8.4, 6.8), (-6.8, 8.1)]), (arc_mid, true, vec![(4.0, -6.0), (8.0, -6.1)]), (DVec3::new(119.78, -65.64, 0.), false, vec![(3.19, 2.46)])];
    for (mid, has_midpoint, offsets) in cases {
        let (t, at) = curve_at(cx, mid);
        got.push((target(cx, &t, at), if has_midpoint { "Some(Implicit " } else { "Some(SketchEnt" }));
        for (dx, dy) in offsets {
            got.push((target(cx, &t, at + glam::DVec2::new(dx, dy)), "Some(SketchEnt"));
        }
    }
    assert!(got.iter().all(|(g, want)| g == want), "(target, live's): {got:?}");
}

/// Live sketch-measure-chips-1203 (mch-*): with Sketch 10 open, the Measure panel's field lists its picks' chips in pick
/// order, "Edge / Vertex / Face of Sketch 10", a model edge "Edge of Extrude 1".
#[gpui::test]
fn a_sketchs_measure_chips_name_the_sketch_as_live(cx: &mut TestAppContext) {
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let m = Matrix::open(cx, starts["measure-matrix"].clone());
    m.enter(cx, Some("Sketch 10"));
    let line = json!({ "kind": "line", "sketch": "Sketch 10", "at": [25, -60, 0] });
    let takes = [
        (json!([line]), vec!["Edge of Sketch 10"]),
        (json!([{ "kind": "point", "sketch": "Sketch 10", "at": [10, -60, 0] }]), vec!["Vertex of Sketch 10"]),
        (json!([{ "kind": "region", "sketch": "Sketch 10", "at": [94.5, -67, 0] }]), vec!["Face of Sketch 10"]),
        (json!([line, { "kind": "circle", "sketch": "Sketch 10", "at": [96, -67, 0] }]), vec!["Edge of Sketch 10", "Edge of Sketch 10"]),
        (json!([line, { "kind": "edge", "at": [28, -30, 20] }]), vec!["Edge of Sketch 10", "Edge of Extrude 1"]),
    ];
    let mut wrong = vec![];
    for (picks, want) in takes {
        let sel = json!({ "picks": picks });
        if let Err(e) = m.measure(cx, &sel) {
            wrong.push(format!("{picks}: {e}"));
            continue;
        }
        m.panel(cx, true);
        m.settle(cx);
        let text = cx.update(|cx| m.view.read(cx).ui.measure_panel_state.as_ref().map(|s| s.0["text"].clone())).unwrap_or(Value::Null);
        let words: Vec<&str> = text.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let chips: Vec<&str> = words.iter().skip(1).take_while(|w| **w != "Measure type:").filter(|w| **w != "×").copied().collect();
        m.panel(cx, false);
        if chips != want {
            wrong.push(format!("{picks}: chips {chips:?}, live {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa COMPOSITE-PART-ROW-AND-EDGE-OWNER (live rc56-cp-then-fillet s17): a closed composite part's edge reads as its
/// member's, "Part 1" or "Part 2", not "Composite part 1".
#[gpui::test]
fn a_closed_composites_edge_names_its_member(cx: &mut TestAppContext) {
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(repo().join("tests/ui-parity/starts.json")).unwrap()).unwrap();
    let (window, view) = part_studio_from(cx, "composite-owner", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).context.as_ref().is_some_and(|c| c.bodies.len() == 2));
    let bodies = cx.update(|cx| view.read(cx).context.as_ref().unwrap().bodies.iter().map(|b| b.id.clone()).collect::<Vec<_>>());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("compositePart", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    d.update(cx, |d, cx| {
        for b in &bodies {
            d.add_pick(Reference::Body(b.clone()), cx);
        }
        d.set_value("closed", noshape_model::params::ParamValue::Bool(true), cx);
    });
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && view.read(cx).display.bodies.iter().any(|b| b.composite.as_ref().is_some_and(|c| c.closed) && !b.edge_refs.is_empty()));
    let edge = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.composite.is_some()).unwrap().edge_refs[0].clone());
    view.update(cx, |v, _| v.selection = vec![edge]);
    draw(cx, window);
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let item = st["selection"]["items"][0].clone();
    assert!(item["kind"] == "EDGE" && item["owner"].as_str().is_some_and(|o| o == "Part 1" || o == "Part 2"), "{item}");
}

/// Live ev1212-fl-rename-sketch-then-delete-it s11-12: a renamed sketch's row and its regions are owned by the name it
/// had ("Profile" by "Sketch 1"); renamed back to nothing it has its default name again.
#[gpui::test]
fn a_renamed_features_row_names_it_as_made(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "renamed-feature-owner", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (doc, tab) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    let sketch = cx.update(|cx| view.read(cx).studio(cx).unwrap().features[0].id);
    let owner = |cx: &mut TestAppContext| {
        draw(cx, window);
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        st["selection"]["items"][0]["owner"].as_str().unwrap_or_default().to_string()
    };
    for (name, want) in [("Profile", "Sketch 1"), ("Outline", "Sketch 1"), ("", "Sketch 1")] {
        doc.update(cx, |d, cx| d.edit_studio(tab, &noshape_ops::studio::rename_description(name), cx, |ps| noshape_ops::studio::rename_feature(ps, sketch, name)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        view.update(cx, |v, _| {
            v.selection.clear();
            v.selected_features = vec![sketch];
        });
        assert_eq!(owner(cx), want, "{name}: its row");
        let region = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.feature == sketch).and_then(|s| s.regions.first()).map(|r| Reference::SketchRegion { sketch, key: r.key.clone() }));
        if let Some(region) = region {
            view.update(cx, |v, _| {
                v.selected_features.clear();
                v.selection = vec![region];
            });
            assert_eq!(owner(cx), want, "{name}: its region");
        }
    }
}

/// Live ev1212-part-rename-then-delete s14, pp467-where-shows: a renamed part's pick is owned by the name it was made
/// with ("Boss" by "Part 2", "Bracket" by "Part 1"), its faces too, also while its Delete part dialog previews it gone.
#[gpui::test]
fn a_renamed_parts_picks_name_it_as_made(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "renamed-owner", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let body = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());
    let (doc, tab) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    doc.update(cx, |d, cx| d.edit_studio(tab, &noshape_ops::studio::rename_part_description("Bracket"), cx, |ps| noshape_ops::studio::rename_part(ps, &body, "Bracket", &[])));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies[0].name == "Bracket");
    let face = cx.update(|cx| view.read(cx).display.bodies[0].face_refs[0].clone());
    for pick in [Reference::Body(body.clone()), face] {
        view.update(cx, |v, _| v.selection = vec![pick]);
        draw(cx, window);
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        assert_eq!(st["selection"]["items"][0]["owner"], "Part 1", "{}", st["selection"]);
    }
    // Its Delete part dialog open, the preview without it (live ev1212-part-rename-then-delete s15: still "Part 2").
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![Reference::Body(body.clone())];
            v.start_feature("deleteBodies", w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().all(|b| b.id != body));
    view.update(cx, |v, _| v.selection = vec![Reference::Body(body.clone())]);
    draw(cx, window);
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(st["selection"]["items"][0]["owner"], "Part 1", "{}", st["selection"]);
}

/// Live ec116-reedit-swap s13-s21: Edit curve reopened on Sketch 10's line, the line taken out of Curves, then a click on
/// its circle: the circle is the curve and the feature regenerates.
#[gpui::test]
fn a_reopened_edit_curve_takes_another_sketch_curve(cx: &mut TestAppContext) {
    use noshape_scene::builder::PickTarget;
    let m = measure_matrix(cx);
    let (window, view) = (m.window, m.view.clone());
    let settle = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let curve = |cx: &mut TestAppContext, at: DVec3| {
        let Ok(Pick::SketchEntity { sketch, entity }) = m.sketch_pick(cx, "Sketch 10", "edge", at) else { panic!("no curve at {at}") };
        cx.update(|cx| {
            let v = view.read(cx);
            let picks = &v.built.as_ref().expect("built").picks;
            let r = Reference::SketchEntity { sketch, entity };
            picks.ids_for(&r).first().and_then(|id| picks.get(*id).cloned()).unwrap_or_else(|| panic!("the scene draws {r:?}"))
        })
    };
    let pick = |cx: &mut TestAppContext, t: PickTarget| {
        cx.update(|cx| view.update(cx, |v, cx| v.pick(t, cx)));
        settle(cx);
    };
    let curves = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
        let st = view.read(cx).ui_state(w, cx);
        (st["dialog"]["fields"][0]["items"].clone(), st["dialog"]["titleState"].clone())
    }).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("editCurve", w, cx))).unwrap();
    settle(cx);
    let line = curve(cx, DVec3::new(25., -60., 0.));
    pick(cx, line);
    assert_eq!(curves(cx), (json!(["Edge of Sketch 10"]), json!("ok")));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    settle(cx);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.last().unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let x = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("chipx-wire-0").expect("the chip's x");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x.center(), Modifiers::default());
    settle(cx);
    assert_eq!(curves(cx), (json!([]), json!("error")), "active {:?}", cx.update(|cx| dialog.read(cx).active_query.clone()));
    let circle = curve(cx, DVec3::new(96., -67., 0.));
    pick(cx, circle);
    assert_eq!(curves(cx), (json!(["Edge of Sketch 10"]), json!("ok")));
}

/// Live dp120-reedit-add s17: Delete part reopened on Part 5 names a part picked after it as it was before the feature
/// ("Part 9", Part 8 in the list below).
#[gpui::test]
fn a_reopened_delete_part_names_parts_as_before_it(cx: &mut TestAppContext) {
    let m = measure_matrix(cx);
    let (window, view) = (m.window, m.view.clone());
    let settle = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let body = |cx: &mut TestAppContext, part: &str| cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.name == part).map(|b| Reference::Body(b.id.clone())).expect("the part"));
    let (five, nine) = (body(cx, "Part 5"), body(cx, "Part 9"));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![five.clone()];
            v.start_feature("deleteBodies", w, cx);
        })
    })
    .unwrap();
    settle(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    settle(cx);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.last().unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("entities", noshape_model::params::ParamValue::Query(vec![five, nine]), cx)));
    settle(cx);
    let (names, left) = cx.update(|cx| {
        let v = view.read(cx);
        (dialog.read(cx).chip_labels("entities"), v.display.bodies.iter().any(|b| b.name == "Part 9"))
    });
    assert_eq!((names, left), (vec!["Part 5".to_string(), "Part 9".to_string()], false));
}
