//! The measure matrix (docs/parity/interaction-feel.md "Measure"): live2's measure.json rows on live's own document
//! (Part 1 40 × 30 × 10 with an r4 hole at (20, 15), a 2 mm fillet on its x = 0 top edge and a 1 mm chamfer on its
//! x = 40 one; Part 2 x 60–80, y 0–20, z 0–15; Part 3 x 100–110, y 0–10, z 0–5): a selection, the summary bar's
//! readout (its names, values, units), at a device pixel ratio of 1 and 2. A row ours doesn't match yet is a gap; the
//! test fails when a row's status moves either way.

use super::*;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, point};

fn document() -> serde_json::Value {
    let rect = |n: u32, a: [f64; 2], b: [f64; 2]| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [a, b] }] });
    let extrude = |n: u32, depth: &str, op: &str| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": op } });
    serde_json::json!({ "units": "mm", "features": [
        rect(1, [0.0, 0.0], [40.0, 30.0]), extrude(1, "10 mm", "NEW"),
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 15], [24, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "40 mm", "symmetric": true, "operationType": "REMOVE" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [0, 25, 10]"], "radius": "2 mm" } },
        { "type": "chamfer", "name": "Chamfer 1", "params": { "entities": ["edge through [40, 25, 10]"], "width": "1 mm" } },
        rect(3, [60.0, 0.0], [80.0, 20.0]), extrude(3, "15 mm", "NEW"),
        rect(4, [100.0, 0.0], [110.0, 10.0]), extrude(4, "5 mm", "NEW")
    ] })
}

/// An entity of the document by kind ("faces", "edges", "vertices") and a point on it (mm), or "plane:top".
#[derive(Clone, Copy, Debug)]
enum E {
    At(&'static str, [f64; 3]),
    Id(&'static str),
    Part(&'static str),
    /// The midpoint of the edge through this point.
    Mid([f64; 3]),
}

const V40: E = E::At("vertices", [40., 0., 0.]);
const V60: E = E::At("vertices", [60., 0., 0.]);
const FRONT_EDGE: E = E::At("edges", [20., 0., 0.]);
const LEFT_EDGE: E = E::At("edges", [0., 15., 0.]);
const P2_FRONT_EDGE: E = E::At("edges", [70., 0., 0.]);
const HOLE_TOP: E = E::At("edges", [24., 15., 10.]);
const HOLE_BOTTOM: E = E::At("edges", [24., 15., 0.]);
const FRONT: E = E::At("faces", [20., 0., 5.]);
const TOP: E = E::At("faces", [30., 25., 10.]);
const BOTTOM: E = E::At("faces", [5., 5., 0.]);
const P2_TOP: E = E::At("faces", [70., 10., 15.]);
/// Part 2's top front left corner: from V40, live's 25 mm (X 20, Y 0, Z 15).
const V60_TOP: E = E::At("vertices", [60., 0., 15.]);

struct Bench {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
    path: std::path::PathBuf,
}

impl Bench {
    fn open(cx: &mut TestAppContext, name: &str, scale: f32) -> Self {
        Self::open_doc(cx, name, scale, document(), 3)
    }

    fn open_doc(cx: &mut TestAppContext, name: &str, scale: f32, doc: serde_json::Value, parts: usize) -> Self {
        let (window, view) = part_studio_from(cx, name, Some(doc));
        cx.update_window(window, |_, w, _| {
            w.set_scale_factor(scale);
            w.activate_window();
        })
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == parts);
        draw(cx, window);
        let failed = cx.update(|cx| {
            let v = view.read(cx);
            v.studio(cx).unwrap().features.iter().filter_map(|f| v.display.feature_state(f.id).filter(|s| s.status != noshape_model::display::FeatureStatus::Ok).map(|s| format!("{}: {:?}", f.name, s.message))).collect::<Vec<_>>()
        });
        assert!(failed.is_empty(), "live's measure document: {failed:?} didn't regenerate");
        let path = cx.update(|cx| view.read(cx).doc.read(cx).session.path.clone());
        Bench { window, view, path }
    }

    fn reference(&self, cx: &mut TestAppContext, e: E) -> Result<Reference, String> {
        let (kind, at) = match e {
            E::Id(id) => return noshape_ops::refs::parse_str(id).ok_or(format!("no reference {id}")),
            E::Part(name) => return cx.update(|cx| self.view.read(cx).display.bodies.iter().find(|b| b.name == name).map(|b| Reference::Body(b.id.clone()))).ok_or(format!("no part {name}")),
            E::At(kind, at) => (kind, at),
            E::Mid(at) => {
                let on = self.reference(cx, E::At("edges", at))?;
                return Ok(Reference::Implicit { on: Box::new(on), inference: noshape_model::reference::Inference::Midpoint });
            }
        };
        let mut ctx = noshape_ops::Ctx::new();
        let args = serde_json::json!({ "doc": self.path.to_str(), "kind": kind, "at": [at] });
        let op = noshape_ops::registry::by_tool_name("query_entities").ok_or("no query_entities")?;
        let got = noshape_ops::registry::run(&mut ctx, op, &args).map_err(|e| e.to_json().to_string())?.value;
        let id = got[kind].get(0).and_then(|v| v["id"].as_str()).ok_or(format!("nothing for {e:?}: {got}"))?;
        noshape_ops::refs::parse_str(id).ok_or(format!("no reference {id}"))
    }

    /// Selects `entities` (and `features` in the list), then the summary bar once its measurement is in.
    fn readout(&self, cx: &mut TestAppContext, entities: &[E], features: &[&str]) -> Result<Vec<String>, String> {
        let refs: Vec<Reference> = entities.iter().map(|e| self.reference(cx, *e)).collect::<Result<_, _>>()?;
        cx.update(|cx| {
            self.view.update(cx, |v, cx| {
                let ids: Vec<noshape_model::reference::FeatureId> = v.studio(cx).map(|s| s.features.iter().filter(|f| features.contains(&f.name.as_str())).map(|f| f.id).collect()).unwrap_or_default();
                v.selection = refs.clone();
                v.selected_features = ids;
                v.refresh_scene(false, cx);
                cx.notify();
            })
        });
        Ok(self.settled_readout(cx))
    }

    /// The quick readout's lines once the selection's measurement arrives.
    fn settled_readout(&self, cx: &mut TestAppContext) -> Vec<String> {
        // The measurement comes from a background task; nothing may be the answer (wait it out then).
        let t = std::time::Instant::now();
        loop {
            draw(cx, self.window);
            let pending = cx.update(|cx| self.view.read(cx).measure_cache.as_ref().is_some_and(|m| m.results.is_none()));
            if !pending || !waiting(t) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
        }
        draw(cx, self.window);
        cx.update(|cx| self.view.read(cx).ui.measure_readout.iter().map(|r| format!("{}: {} {}", r["name"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or(""), r["units"].as_str().unwrap_or("")).trim().to_string()).collect())
    }

/// The pointer onto element `sel` (`None`: off into empty graphics), then 500 ms of the clock.
    fn point_at(&self, cx: &mut TestAppContext, sel: Option<&str>) -> Result<(), String> {
        draw(cx, self.window);
        let at = match sel {
            Some(sel) => gpui_kit::VisualTestContext::from_window(self.window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str())).ok_or(format!("no {sel}"))?.center(),
            None => point(px(600.), px(300.)),
        };
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_event(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        for _ in 0..50 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, self.window);
        }
        Ok(())
    }

    /// The hovered measurement's lines, each named by its colour.
    fn lines(&self, cx: &mut TestAppContext) -> Vec<String> {
        cx.update(|cx| {
            let (view, mark) = (crate::theme::view(), noshape_scene::view_look::mark);
            let names = [
                (mark([20, 20, 20, 255], view.origin), "dashed black"),
                (mark([0xbd, 0x30, 0x39, 255], view.axis.x), "X red"),
                (mark([0x00, 0x94, 0x00, 255], view.axis.y), "Y green"),
                (mark([0x16, 0x51, 0xb0, 255], view.axis.z), "Z blue"),
            ];
            let name = |color: [u8; 4]| names.iter().find(|(c, _)| c[..3] == color[..3]).map_or("other", |(_, n)| n);
            self.view.read(cx).measure_hover_lines().segments.iter().map(|s| name(s.color).to_string()).collect()
        })
    }

    fn panel(&self, cx: &mut TestAppContext, open: bool) {
        if cx.update(|cx| self.view.read(cx).ui.measure_pinned) != open {
            let focus = cx.update(|cx| self.view.read(cx).focus.clone());
            cx.update_window(self.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
            gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_keystrokes("[");
            draw(cx, self.window);
        }
    }

    fn click_value(&self, cx: &mut TestAppContext, name: &str) -> Result<(), String> {
        self.click_on(cx, &format!("measure_value:{name}"))
    }

    fn click_on(&self, cx: &mut TestAppContext, sel: &str) -> Result<(), String> {
        let b = gpui_kit::VisualTestContext::from_window(self.window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str())).ok_or(format!("no {sel}"))?;
        let mut v = gpui_kit::VisualTestContext::from_window(self.window, cx);
        let at = point(b.center().x, b.center().y);
        v.simulate_event(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        v.simulate_event(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
        draw(cx, self.window);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_event(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
        draw(cx, self.window);
        Ok(())
    }
}

type Check = fn(&Bench, &mut TestAppContext) -> Result<Vec<String>, String>;

struct Row {
    id: &'static str,
    /// Live's summary bar (measure.json "summary_bar"), each measurement "<name>: <value> <unit>".
    live: &'static [&'static str],
    check: Check,
    gap: bool,
}

fn rows() -> Vec<Row> {
    vec![
        Row { id: "one vertex", live: &["Point:", "svg-icon-XYZ-Icons-AlongX: 40.000 mm", "svg-icon-XYZ-Icons-AlongY: 0.000 mm", "svg-icon-XYZ-Icons-AlongZ: 0.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[V40], &[]) },
        Row { id: "one straight edge", live: &["Length: 40.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[FRONT_EDGE], &[]) },
        Row { id: "one circular edge", live: &["Diameter: 8.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[HOLE_TOP], &[]) },
        // qa VER-COMPARE-READOUT (live ver-compare-hover-part 5, retake 24af0f0f2): Compare shows no readout.
        Row { id: "one circular edge in Versions and history › Compare", live: &[], gap: false, check: |b, cx| {
            crate::part_studio_hooks::TEST_COMPARE.with(|c| c.set(Some(0.5)));
            let got = b.readout(cx, &[HOLE_TOP], &[]);
            crate::part_studio_hooks::TEST_COMPARE.with(|c| c.set(None));
            got
        } },
        Row { id: "one face (the front: less the chamfer's and the fillet's corners)", live: &["Area: 398.642 mm2"], gap: false, check: |b, cx| b.readout(cx, &[FRONT], &[]) },
        Row { id: "two vertices", live: &["Min dist: 20.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[V40, V60], &[]) },
        Row { id: "a vertex and a circle", live: &["Min dist: 39.990 mm", "Max dist: 47.778 mm", "Center dist: 43.875 mm"], gap: false, check: |b, cx| b.readout(cx, &[V60, HOLE_TOP], &[]) },
        // (Center dist first since live's retake of 12-03, mrq-hole-circles / -bt; October's take read Min dist first.)
        Row { id: "two circles", live: &["Center dist: 10.000 mm", "Max dist: 12.806 mm", "Min dist: 10.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[HOLE_TOP, HOLE_BOTTOM], &[]) },
        Row { id: "two parallel faces", live: &["Parallel dist: 5.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[TOP, P2_TOP], &[]) },
        Row { id: "a face and a parallel line", live: &["Parallel dist: 10.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[TOP, FRONT_EDGE], &[]) },
        Row { id: "two collinear edges", live: &["Parallel dist: 0.000 mm"], gap: false, check: |b, cx| b.readout(cx, &[FRONT_EDGE, P2_FRONT_EDGE], &[]) },
        Row { id: "two perpendicular edges", live: &["Perp lines angle: 90.000 deg"], gap: false, check: |b, cx| b.readout(cx, &[FRONT_EDGE, LEFT_EDGE], &[]) },
        Row { id: "two perpendicular faces", live: &["Perp planes angle: 90.000 deg"], gap: false, check: |b, cx| b.readout(cx, &[FRONT, BOTTOM], &[]) },
        Row { id: "a face and a perpendicular plane", live: &["Perp planes angle: 90.000 deg"], gap: false, check: |b, cx| b.readout(cx, &[FRONT, E::Id("plane:top")], &[]) },
        Row { id: "three vertices", live: &[], gap: false, check: |b, cx| b.readout(cx, &[V40, V60, E::At("vertices", [100., 0., 0.])], &[]) },
        Row { id: "a part", live: &[], gap: false, check: |b, cx| b.readout(cx, &[E::Part("Part 2")], &[]) },
        Row { id: "a feature", live: &[], gap: false, check: |b, cx| b.readout(cx, &[], &["Extrude 1"]) },
        Row { id: "the details panel open ([): the summary bar empty", live: &[], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60], &[])?;
            let focus = cx.update(|cx| b.view.read(cx).focus.clone());
            cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
            gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
            let open = b.readout(cx, &[V40, V60], &[])?;
            gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
            draw(cx, b.window);
            let pinned = cx.update(|cx| b.view.read(cx).ui.measure_pinned);
            if pinned {
                return Err("[ again left the panel open".into());
            }
            Ok(open)
        } },
        Row { id: "a value clicked: 5 decimals, again: 3", live: &["Min dist: 20.00000 mm", "Min dist: 20.000 mm"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60], &[])?;
            b.click_value(cx, "Min dist")?;
            let five = b.readout(cx, &[V40, V60], &[])?;
            b.click_value(cx, "Min dist")?;
            Ok(five.into_iter().chain(b.readout(cx, &[V40, V60], &[])?).collect())
        } },
        Row { id: "a value clicked, the details panel opened and closed: 3 decimals again", live: &["Min dist: 20.00000 mm", "Min dist: 20.000 mm"], gap: false, check: |b, cx| {
            // Live workflow 20 steps 4-8 (qa MEASURE-VALUE-CLICK-PIN): "[" twice, the readout back at 10.000.
            b.readout(cx, &[V40, V60], &[])?;
            b.click_value(cx, "Min dist")?;
            let five = b.readout(cx, &[V40, V60], &[])?;
            b.panel(cx, true);
            b.panel(cx, false);
            Ok(five.into_iter().chain(b.readout(cx, &[V40, V60], &[])?).collect())
        } },
        Row { id: "a value clicked: its text selected, Ctrl+C copies it", live: &["20.00000"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60], &[])?;
            b.click_value(cx, "Min dist")?;
            let focus = cx.update(|cx| b.view.read(cx).focus.clone());
            cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
            gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("secondary-c");
            let copied = cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()));
            // Back to 3 decimals for the next rows.
            b.click_value(cx, "Min dist")?;
            Ok(copied.into_iter().collect())
        } },
        Row { id: "the readout's (x) after a distance's unit (workflow 36)", live: &["(x)"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60], &[])?;
            let shown = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("readout-var:Min dist").is_some();
            Ok(shown.then(|| "(x)".to_string()).into_iter().collect())
        } },
        Row { id: "a panel value clicked: its 5 decimals selected, Ctrl+C copies it (workflow 36)", live: &["20.00000"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60], &[])?;
            b.panel(cx, true);
            b.click_on(cx, "measure-panel-value-0")?;
            let focus = cx.update(|cx| b.view.read(cx).focus.clone());
            cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
            gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("secondary-c");
            let copied = cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()));
            b.click_on(cx, "measure-panel-value-0")?;
            b.panel(cx, false);
            Ok(copied.into_iter().collect())
        } },
        Row { id: "a value hovered: its 5 decimals' tooltip and its dashed line", live: &["Min dist: 20.000 mm", "20.00000", "dashed black", "left: no line"], gap: false, check: |b, cx| {
            b.panel(cx, false);
            let mut out = b.readout(cx, &[V40, V60], &[])?;
            // From empty space (an earlier row's click left the pointer on this value).
            b.point_at(cx, None)?;
            crate::ui_script::clear_tooltip();
            b.point_at(cx, Some("measure_value:Min dist"))?;
            out.push(crate::ui_script::shown_tooltip().unwrap_or_default());
            out.extend(b.lines(cx));
            b.point_at(cx, None)?;
            out.push(if b.lines(cx).is_empty() { "left: no line".into() } else { "left: a line".into() });
            Ok(out)
        } },
        Row { id: "the panel's rows hovered: the line, then the X / Y / Z legs", live: &["dashed black", "X red", "Z blue"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60_TOP], &[])?;
            b.panel(cx, true);
            b.point_at(cx, Some("measure-row-0"))?;
            let mut out = b.lines(cx);
            b.point_at(cx, Some("measure-row-1"))?;
            out.extend(b.lines(cx));
            b.point_at(cx, None)?;
            b.panel(cx, false);
            Ok(out)
        } },
        Row { id: "the details panel: 220 × 345 for a distance and its components", live: &["220 x 345"], gap: false, check: |b, cx| {
            b.readout(cx, &[V40, V60_TOP], &[])?;
            b.panel(cx, true);
            draw(cx, b.window);
            let size = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("measure-panel").map(|r| r.size);
            b.panel(cx, false);
            let size = size.ok_or("no panel")?;
            let size = (f32::from(size.width).round(), f32::from(size.height).round());
            if size == by_look((220., 345.), (252., 470.)) { Ok(vec!["220 x 345".into()]) } else { Ok(vec![format!("{} x {}", size.0, size.1)]) }
        } },
        Row { id: "a second entity hovered: no preview", live: &["Point:", "svg-icon-XYZ-Icons-AlongX: 40.000 mm", "svg-icon-XYZ-Icons-AlongY: 0.000 mm", "svg-icon-XYZ-Icons-AlongZ: 0.000 mm"], gap: false, check: |b, cx| {
            let other = b.reference(cx, V60)?;
            b.readout(cx, &[V40], &[])?;
            cx.update(|cx| b.view.update(cx, |v, cx| {
                v.hover = Some(other.clone());
                v.refresh_scene(false, cx);
            }));
            let out = b.readout(cx, &[V40], &[]);
            cx.update(|cx| b.view.update(cx, |v, _| v.hover = None));
            out
        } },
    ]
}

/// Every row at a pixel ratio of 1 and 2 on one document each. Prints matched / total (`MEASURE_ROW=<part of an id>`
/// runs only those rows).
#[gpui::test]
fn the_measure_matrix_matches_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_measure_matrix_matches_live", crate::theme::set_dark) {
        return;
    }
    let rows = rows();
    let only = std::env::var("MEASURE_ROW").ok();
    let benches: Vec<Bench> = [1.0f32, 2.0].iter().map(|s| Bench::open(cx, &format!("measure-{s}"), *s)).collect();
    let mut report = Vec::new();
    let mut moved = Vec::new();
    for r in &rows {
        if only.as_deref().is_some_and(|o| !r.id.contains(o)) {
            continue;
        }
        let want: Vec<String> = r.live.iter().map(|s| s.to_string()).collect();
        let mut why = Vec::new();
        for (b, scale) in benches.iter().zip([1, 2]) {
            match (r.check)(b, cx) {
                Ok(got) if got == want => {}
                Ok(got) => why.push(format!("scale {scale}: ours {got:?}")),
                Err(e) => why.push(format!("scale {scale}: {e}")),
            }
        }
        let ok = why.is_empty();
        report.push(format!("{} {} (live: {:?}){}", if ok { "=" } else { "≠" }, r.id, r.live, if ok { String::new() } else { format!("\n    {}", why.join("\n    ")) }));
        if ok == r.gap {
            moved.push(r.id);
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("measure matrix: {matched} / {} rows match live\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "rows whose status moved (update interaction-feel.md and the row's gap): {moved:?}");
}

/// live2 measure-mass-1118 (the bottom-right summary on its "l2 measure feel" studio: a 40 × 30 × 10 block, a wedge
/// (60,0)(90,0)(60,20) × 10, a cylinder r8 at (120,15) × 15, a wedge (60,40)(60,60)(90,60) × 10): readouts the matrix
/// didn't have, among them live's angle between two faces or edges, taken toward each one's middle from where they meet.
#[gpui::test]
fn measure_pairs_on_lives_wedges_and_cylinder(cx: &mut TestAppContext) {
    let poly = |n: u32, pts: &[[f64; 2]]| {
        let mut p = pts.to_vec();
        p.push(pts[0]);
        serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "line": p }] })
    };
    let extrude = |n: u32, depth: &str| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": "NEW" } });
    let doc = serde_json::json!({ "units": "mm", "features": [
        poly(1, &[[0., 0.], [40., 0.], [40., 30.], [0., 30.]]), extrude(1, "10 mm"),
        poly(2, &[[60., 0.], [90., 0.], [60., 20.]]), extrude(2, "10 mm"),
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "circle": [[120, 15], [128, 15]] }] }, extrude(3, "15 mm"),
        poly(4, &[[60., 40.], [60., 60.], [90., 60.]]), extrude(4, "10 mm")
    ] });
    let b = Bench::open_doc(cx, "measure-pairs", 1.0, doc, 4);
    let hyp = E::At("edges", [75., 10., 10.]);
    let hyp4 = E::At("faces", [75., 50., 5.]);
    let cyl = E::At("faces", [128., 15., 7.]);
    let cases: [(&[E], &str); 22] = [
        (&[hyp], "Length:36.056mm"),
        (&[hyp, E::At("edges", [40., 15., 10.])], "Angle:56.310deg"),
        (&[hyp, E::At("edges", [60., 10., 10.])], "Angle:56.310deg"),
        (&[hyp, E::At("edges", [20., 30., 10.])], "Angle:146.310deg"),
        (&[hyp4], "Area:360.555mm2"),
        (&[hyp4, E::At("faces", [40., 15., 5.])], "Angle:123.690deg"),
        (&[E::At("faces", [40., 15., 5.]), hyp4], "Angle:123.690deg"),
        (&[hyp4, E::At("faces", [20., 0., 5.])], "Angle:33.690deg"),
        (&[E::At("faces", [20., 0., 5.]), hyp4], "Angle:33.690deg"),
        (&[hyp4, E::At("faces", [20., 15., 10.])], "Perp planes angle:90.000deg"),
        (&[cyl], "Diameter:16.000mm"),
        (&[cyl, E::At("faces", [20., 15., 10.])], "Perp axes angle:90.000deg"),
        (&[cyl, E::At("faces", [120., 15., 15.])], "Perp axes angle:90.000deg"),
        (&[cyl, E::Mid([20., 0., 0.])], "Min dist:93.119mm Center axes dist:101.119mm Max dist:110.145mm"),
        (&[E::At("vertices", [40., 0., 10.])], "Point: 40.000mm 0.000mm 10.000mm"),
        (&[E::At("vertices", [40., 0., 10.]), E::At("faces", [65., 5., 10.])], "Min dist:20.000mm"),
        (&[E::At("vertices", [40., 0., 10.]), E::At("faces", [75., 0., 5.])], "Min dist:20.000mm"),
        (&[E::At("faces", [20., 15., 10.]), E::At("faces", [65., 5., 10.])], "Parallel dist:0.000mm"),
        (&[E::At("faces", [20., 15., 10.]), hyp], "Parallel dist:0.000mm"),
        (&[E::At("faces", [120., 15., 15.]), E::At("edges", [40., 15., 10.])], "Parallel dist:5.000mm"),
        (&[E::At("edges", [128., 15., 15.]), hyp], "Min dist:26.026mm Max dist:68.391mm Center dist:29.548mm"),
        (&[E::At("edges", [128., 15., 15.]), E::At("faces", [120., 15., 15.])], "Face tangent angle:0.000deg Center dist:0.000mm Max dist:16.000mm Min dist:0.000mm"),
    ];
    let squash = |t: &str| t.split_whitespace().collect::<String>();
    let mut off = Vec::new();
    for (sel, live) in cases {
        let rows = b.readout(cx, sel, &[]).unwrap_or_else(|e| vec![e]);
        // ("svg-icon-XYZ-Icons-AlongX: 40.000 mm": the axis icon's name before the value.)
        let ours: String = rows.iter().map(|r| squash(r.rsplit_once("Icons-").map_or(r.as_str(), |(_, v)| v.split_once(':').map_or(v, |(_, x)| x)))).collect();
        if ours != squash(live) {
            off.push(format!("{sel:?}: ours {ours}, live {}", squash(live)));
        }
    }
    assert!(off.is_empty(), "measure pairs off live's:\n{}", off.join("\n"));
}

/// qa MASS-NO-MATERIAL-NOTE-AGAIN (live2 hm1226-mfoff s84, s136, s185): the no-material note comes each time Mass
/// properties opens, on the same part too, and not again while it stays open.
#[gpui::test]
fn each_opening_of_mass_gives_the_no_material_note(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-note-again", 1.0);
    let part = b.reference(cx, E::Part("Part 2")).unwrap();
    let after = |cx: &mut TestAppContext, ms: u64| {
        draw(cx, b.window);
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        draw(cx, b.window);
        cx.update(|cx| b.view.read(cx).message.as_ref().map(|m| m.1.clone()))
    };
    let note = Some("One or more parts do not have a material defined.".to_string());
    for opening in 1..=2 {
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.selection = vec![part.clone()];
            v.open_mass(cx);
        }));
        assert_eq!(after(cx, 1100), note, "opening {opening}");
        assert_eq!(after(cx, 4500), None, "opening {opening}: gone by itself");
        cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
        assert_eq!(after(cx, 1100), None, "opening {opening}: the button again while it is open");
        cx.update(|cx| b.view.update(cx, |v, cx| v.set_show_mass(false, cx)));
        draw(cx, b.window);
    }
}

/// live2 measure-mass-1118: the Mass properties button again leaves the panel open; `[` over it closes it and opens
/// Measure empty, the measured parts deselected.
#[gpui::test]
fn mass_stays_open_and_bracket_opens_an_empty_measure(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-bracket", 1.0);
    let part = b.reference(cx, E::Part("Part 2")).unwrap();
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![part.clone()];
        v.open_mass(cx);
        v.open_mass(cx);
    }));
    draw(cx, b.window);
    assert!(cx.update(|cx| b.view.read(cx).show_mass), "the button again leaves it open");
    let focus = cx.update(|cx| b.view.read(cx).focus.clone());
    cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
    draw(cx, b.window);
    let state = cx.update(|cx| {
        let v = b.view.read(cx);
        (v.show_mass, v.ui.measure_pinned, v.selection.len())
    });
    assert_eq!(state, (false, true, 0), "(Mass open, Measure open, selected) after [");
}

/// Live2 measure-mass-1118 (qa FEEL-MASS-PANEL-PLACE): Mass properties opens over the list's right part, 32 px left of
/// the graphics area (x 214 against 246), 3 px under the toolbar; it was clipped to the graphics area, under the list.
#[gpui::test]
fn mass_opens_over_the_lists_right_part(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "mass_opens_over_the_lists_right_part", crate::theme::set_dark) {
        return;
    }
    let b = Bench::open(cx, "mass-place", 1.0);
    let part = b.reference(cx, E::Part("Part 2")).unwrap();
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![part.clone()];
        v.open_mass(cx);
    }));
    draw(cx, b.window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(b.window, cx);
    let (dialog, area) = (vcx.debug_bounds("mass-dialog").expect("the Mass dialog"), vcx.debug_bounds("viewport-area").expect("the graphics area"));
    assert_eq!((f32::from(area.left() - dialog.left()), f32::from(dialog.top() - area.top())), if noshape_ui::floating() { (-8.0, 0.0) } else { (32.0, 3.0) }, "(px over the list, px under the toolbar)");
}

/// Mass and section properties stands where a feature dialog does, beside the list, also a widened one, and ends above the
/// tabs in a low window.
#[gpui::test]
fn mass_properties_stand_beside_the_list(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "mass_properties_stand_beside_the_list", crate::theme::set_dark).is_some() {
        return;
    }
    let b = Bench::open(cx, "new-look-mass-place", 1.0);
    cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    draw(cx, b.window);
    let mut cx = gpui_kit::VisualTestContext::from_window(b.window, cx);
    let whole = cx.debug_bounds("mass-dialog").expect("the Mass dialog");
    let tab = cx.update(|_, cx| b.view.read(cx).tab);
    for (wider, height) in [(0., 1000.), (80., 1000.), (0., f32::from(noshape_ui::length::least_window().height))] {
        crate::ui::remember_left_panel_w(tab, crate::ui::left_panel_min_w() + wider);
        cx.simulate_resize(gpui_kit::size(px(1400.), px(height)));
        cx.update(|_, cx| b.view.update(cx, |_, cx| cx.notify()));
        draw(&mut cx, b.window);
        let (dialog, area) = (cx.debug_bounds("mass-dialog").unwrap(), cx.debug_bounds("viewport-area").expect("the graphics area"));
        assert_eq!(dialog.origin, area.origin + noshape_ui::form_place(), "beside a list {wider} wider");
        assert_eq!(dialog.size.width, whole.size.width);
        assert!(dialog.bottom() <= area.bottom(), "{dialog:?} in {area:?}");
    }
}

/// A part's configured Material (Configure part properties) is what Mass properties and its Properties… show in each
/// configuration, a configured Mass over it.
#[gpui::test]
fn mass_properties_follow_the_configured_material_and_mass(cx: &mut TestAppContext) {
    use noshape_model::configured_properties as props;
    let b = Bench::open(cx, "mass-configured", 1.0);
    let Ok(Reference::Body(part)) = b.reference(cx, E::Part("Part 2")) else { panic!("Part 2") };
    let input = cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
        let mut input = String::new();
        v.edit_config("Configure", cx, |ps| {
            input = noshape_ops::config::add_input(ps, "List");
            noshape_ops::config::add_option(ps, &input, "Large".into());
            let p = ps.part_properties.entry(part.clone()).or_default();
            (p.material, p.density) = (Some("Aluminum - 6061".into()), Some(2720.0));
            for prop in ["Material", "Mass"] {
                props::configure_property(ps, &part, prop, &Default::default(), "Part 2");
            }
            props::set_cell(ps, &part, 1, "Material", "Steel");
            props::set_material_density(ps, &part, "Steel", 7850.0);
        });
        v.selection = vec![Reference::Body(part.clone())];
        v.open_mass(cx);
        v.schedule_regen(w, cx);
        input
    }))
    .unwrap();
    let per_kg = cx.update(|cx| b.view.read(cx).doc.read(cx).session.doc.settings.units.mass().1);
    // (6000 mm³ in the mass shown, to its three decimals.)
    let shows = |cx: &mut TestAppContext, kg: f64| {
        let mass = |cx: &gpui_kit::App| {
            let state = b.view.read(cx).ui.mass_state.clone().unwrap_or_default();
            let fields = state["fields"].as_array().cloned().unwrap_or_default();
            let at = fields.iter().position(|f| f["label"] == "Volume").unwrap_or(1) - 1;
            fields.get(at).and_then(|f| f["text"].as_str()?.split_whitespace().next()?.parse::<f64>().ok())
        };
        let near = |m: Option<f64>| m.is_some_and(|m| (m - kg * per_kg).abs() < 6e-4);
        wait_until(cx, b.window, |cx| near(mass(cx)));
        let m = cx.update(|cx| mass(cx));
        assert!(near(m), "{m:?} shown, wanted {}", kg * per_kg);
    };
    let switch = |cx: &mut TestAppContext, to: &str| {
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.set_config_value(&input, to.into(), w, cx))).unwrap();
        wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
    };
    // Properties…' Material, whether it has an Override, and its Mass.
    let material = |cx: &mut TestAppContext| {
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.open_part_meta(part.clone(), w, cx))).unwrap();
        draw(cx, b.window);
        let form = crate::properties_dialog::open_form().expect("Properties…");
        let fields = cx.update(|cx| form.read(cx).embedded_fields(cx));
        cx.update_window(b.window, |_, w, cx| w.close_dialog(cx)).unwrap();
        let read = |label: &str| fields.iter().find(|f| f["label"] == label).map(|f| f["value"].clone());
        (read("Material").unwrap_or_default(), read("Override").is_some(), read("Mass").unwrap_or_default())
    };
    let cell = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).studio(cx).and_then(|ps| props::table(ps, &part)?.rows[1].values.get("Mass").cloned())).unwrap_or_default();
    let own = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).studio(cx).and_then(|ps| ps.part_properties.get(&part)?.mass_override));
    // Mass properties' Override clicked, then its ✓.
    let toggled = |cx: &mut TestAppContext| {
        cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
        wait_until(cx, b.window, |cx| b.view.read(cx).ui.mass_state.is_some() && !b.view.read(cx).ui_busy());
        draw(cx, b.window);
        let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("mass-override").expect("Override").center();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
        draw(cx, b.window);
        cx.update(|cx| b.view.update(cx, |v, cx| v.accept_mass_dialog(cx)));
    };
    shows(cx, 6e-6 * 2720.0);
    assert_eq!(material(cx), ("Aluminum - 6061".into(), false, "".into()), "a computed cell");
    switch(cx, "Large");
    shows(cx, 6e-6 * 7850.0);
    assert_eq!(material(cx).0, "Steel");
    cx.update(|cx| b.view.update(cx, |v, cx| v.edit_config("Configure", cx, |ps| props::set_cell(ps, &part, 1, "Mass", "0.5 kg"))));
    shows(cx, 0.5);
    // Live (configured Material and Mass, 12-27): the cell's mass in the user's unit and no Override in Properties…;
    // Mass properties' ✓ writes the cell: Override unticked, it's computed again; ticked, the mass shown.
    let (sym, per) = cx.update(|cx| b.view.read(cx).doc.read(cx).session.doc.settings.units.mass());
    assert_eq!(material(cx), ("Steel".into(), false, format!("{} {sym}", crate::properties_dialog::mass_number(0.5 * per)).into()));
    toggled(cx);
    assert_eq!((cell(cx), own(cx)), (String::new(), None), "Override unticked");
    toggled(cx);
    let kg = noshape_units::parse_mass(&cell(cx)).unwrap_or_default();
    assert!((kg - 6e-6 * 7850.0).abs() < 1e-8 && own(cx).is_none(), "Override ticked: {:?}", cell(cx));
    cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    switch(cx, "Default");
    shows(cx, 6e-6 * 2720.0);
}

/// Live (10-27, section-1118): the Section view dialog opens at (396, 179): 150 px right of and 100 px below the feature
/// dialogs' spot (246, 79), 3 px under the toolbar; not docked there.
#[gpui::test]
fn the_section_dialog_opens_right_of_and_below_the_feature_dialogs_spot(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_section_dialog_opens_right_of_and_below_the_feature_dialogs_spot", crate::theme::set_dark) {
        return;
    }
    let b = Bench::open(cx, "section-place", 1.0);
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
        v.selection.clear();
        v.toggle_section(w, cx);
    }))
    .unwrap();
    draw(cx, b.window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(b.window, cx);
    let (dialog, area) = (vcx.debug_bounds("section-dialog-place").expect("the Section view dialog"), vcx.debug_bounds("viewport-area").expect("the graphics area"));
    assert_eq!((f32::from(dialog.left() - area.left()), f32::from(dialog.top() - area.top())), if noshape_ui::floating() { (158.0, 100.0) } else { (150.0, 103.0) }, "(px right of, px under the graphics' corner)");
}

/// Where the feature dialogs stand low, all of the Section view dialog is still over the tabs, from its first frame on.
#[gpui::test]
fn the_section_dialog_opens_whole_in_the_window(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_section_dialog_opens_whole_in_the_window", crate::theme::set_dark).is_some() {
        return;
    }
    let b = Bench::open(cx, "section-low", 1.0);
    let area = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("viewport-area").expect("the graphics area");
    crate::part_studio::behaviors::set_feature_dialog_pos(point(px(8.), area.size.height - px(160.)));
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
        v.selection.clear();
        v.toggle_section(w, cx);
    }))
    .unwrap();
    draw(cx, b.window);
    let dialog = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("section-dialog-place").expect("the Section view dialog");
    crate::part_studio::behaviors::reset_feature_dialog_pos();
    assert!(dialog.size.height > px(200.) && dialog.top() > area.top() && dialog.bottom() <= area.bottom(), "{dialog:?} in {area:?}");
}

/// Live (behaviours "number and unit display rules", 11-18): a click on a Mass properties value shows it at the unit's
/// highest precision (mm 5, mm³ 8), a second click as before (3).
#[gpui::test]
fn a_clicked_mass_value_toggles_the_highest_precision(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-precise", 1.0);
    // Part 1 (its hole, fillet and chamfer): a volume with decimals (Part 2's 6000 mm³ has none to add).
    let part = b.reference(cx, E::Part("Part 1")).unwrap();
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![part.clone()];
        v.open_mass(cx);
    }));
    let texts = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        let state = cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default();
        let fields = state["fields"].as_array().cloned().unwrap_or_default();
        let text = fields.iter().find(|f| f["label"] == "Volume").and_then(|f| f["text"].as_str().map(str::to_string)).unwrap_or_default();
        let decimals = text.split_whitespace().next().and_then(|n| n.split_once('.')).map_or(0, |(_, d)| d.len());
        (decimals, text)
    };
    // The values are worked out off the UI thread: the panel blank until then.
    let volume = |cx: &gpui_kit::App| {
        let state = b.view.read(cx).ui.mass_state.clone().unwrap_or_default();
        state["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["label"] == "Volume" && f["text"].as_str().is_some_and(|t| !t.is_empty())))
    };
    wait_until(cx, b.window, volume);
    let before = texts(cx);
    let click = |cx: &mut TestAppContext, key: &str| {
        let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds(Box::leak(format!("mass-value-{key}").into_boxed_str())).expect("the value").center();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
    };
    click(cx, "volume");
    let precise = texts(cx);
    click(cx, "volume");
    let back = texts(cx);
    let state = cx.update(|cx| b.view.read(cx).ui.mass_state.clone());
    assert!(precise.0 > before.0 && precise.0 <= 8 && back == before, "the volume: {before:?}, clicked {precise:?}, again {back:?} (state {state:?})");
}

/// Live cf137-cell-text s27: a click on Mass properties takes the keyboard from a field.
#[gpui::test]
fn a_mass_properties_click_takes_the_keyboard(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-focus", 1.0);
    draw(cx, b.window);
    let other = cx.update(|cx| cx.focus_handle());
    cx.update_window(b.window, |_, w, cx| w.focus(&other, cx)).unwrap();
    let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("ps-mass-button").expect("the Mass properties button").center();
    gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
    draw(cx, b.window);
    let (shown, own) = cx.update_window(b.window, |_, w, cx| (b.view.read(cx).show_mass, b.view.read(cx).focus.is_focused(w))).unwrap();
    assert_eq!((shown, own), (true, true), "(the panel, the studio's keyboard)");
}

/// live2 measure-mass-1118: while Mass properties is open the bottom-right summary is gone, a click on empty graphics
/// keeps the measured parts, and Esc closes the panel keeping the selection.
#[gpui::test]
fn mass_hides_the_summary_keeps_its_parts_on_an_empty_click_and_esc_keeps_the_selection(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-open", 1.0);
    // A vertex's summary ("Point: …") with the panel closed, none with it open.
    let before = b.readout(cx, &[V40], &[]).unwrap();
    cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    let open_rows = b.readout(cx, &[V40], &[]).unwrap();
    assert!(!before.is_empty() && open_rows.is_empty(), "a vertex's summary, the panel closed: {before:?}; open: {open_rows:?}");
    let parts = vec![b.reference(cx, E::Part("Part 1")).unwrap(), b.reference(cx, E::Part("Part 2")).unwrap()];
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = parts.clone();
        v.refresh_scene(false, cx);
    }));
    draw(cx, b.window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = b.view.read(cx);
        (v.show_mass, v.selection.len(), v.ui.measure_readout.len())
    });
    let open = state(cx);
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: glam::DVec2::new(40., 40.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    draw(cx, b.window);
    let clicked = state(cx);
    let focus = cx.update(|cx| b.view.read(cx).focus.clone());
    cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("escape");
    draw(cx, b.window);
    let closed = state(cx);
    assert_eq!((open, clicked, (closed.0, closed.1)), ((true, 2, 0), (true, 2, 0), (false, 2)), "(Mass open, selected, summary rows) when opened, after an empty click; (open, selected) after Esc");
}

/// live2 probe-escape-viewport-face-edge (DECISIONS 275c218e16): with no tool or dialog open, Esc once or twice keeps
/// the selection (a face, an edge, both); Esc on an Extrude opened with a face selected cancels it and drops that face.
#[gpui::test]
fn esc_keeps_the_selection_but_a_cancelled_extrude_drops_the_one_it_opened_with(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "esc-selection", 1.0);
    let top = b.reference(cx, TOP).unwrap();
    let edge = b.reference(cx, FRONT_EDGE).unwrap();
    let esc = |cx: &mut TestAppContext| {
        let focus = cx.update(|cx| b.view.read(cx).focus.clone());
        cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("escape");
        draw(cx, b.window);
    };
    let mut kept = Vec::new();
    for sel in [vec![top.clone()], vec![edge.clone()], vec![top.clone(), edge.clone()]] {
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.selection = sel.clone();
            v.refresh_scene(false, cx);
        }));
        draw(cx, b.window);
        esc(cx);
        let once = cx.update(|cx| b.view.read(cx).selection.len());
        esc(cx);
        kept.push((once, cx.update(|cx| b.view.read(cx).selection.len())));
    }
    assert_eq!(kept, vec![(1, 1), (1, 1), (2, 2)], "(selected after one Esc, after two) for a face, an edge, both");
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![top.clone()];
        v.refresh_scene(false, cx);
    }));
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, b.window);
    let opened = cx.update(|cx| b.view.read(cx).edit.is_some());
    esc(cx);
    let after = cx.update(|cx| {
        let v = b.view.read(cx);
        (v.edit.is_some(), v.selection.len(), v.selected_features.len())
    });
    assert_eq!((opened, after), (true, (false, 0, 0)), "Extrude opened; after Esc (open, selected, selected features)");
}

/// Live2 mass-appear-1118: a part added to Mass properties keeps the old totals shown until the new ones come (no
/// blank, no spinner), then the sum.
#[gpui::test]
fn mass_keeps_the_old_totals_until_an_added_parts_come(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-add", 1.0);
    let (p1, p2) = (b.reference(cx, E::Part("Part 1")).unwrap(), b.reference(cx, E::Part("Part 2")).unwrap());
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![p1.clone()];
        v.open_mass(cx);
    }));
    let volume = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        let state = cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default();
        state["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Volume").and_then(|f| f["text"].as_str().map(str::to_string))).unwrap_or_default()
    };
    wait_until(cx, b.window, |cx| {
        let state = b.view.read(cx).ui.mass_state.clone().unwrap_or_default();
        state["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["label"] == "Volume" && f["text"].as_str().is_some_and(|t| !t.is_empty())))
    });
    let one = volume(cx);
    // Part 2 added: drawn before its measurement can have come back (the clock held, no task run in between).
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![p1.clone(), p2.clone()];
        v.refresh_scene(false, cx);
        cx.notify();
    }));
    // (One frame, no task run after it: the measurement is still out.)
    cx.update_window(b.window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    let pending = cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default()["fields"]
        .as_array()
        .and_then(|f| f.iter().find(|f| f["label"] == "Volume").and_then(|f| f["text"].as_str().map(str::to_string)))
        .unwrap_or_default();
    let still_out = cx.update(|cx| b.view.read(cx).ui.mass_job.as_ref().is_some_and(|j| j.value.is_none()));
    wait_until(cx, b.window, |cx| b.view.read(cx).ui.mass_job.as_ref().is_some_and(|j| j.value.is_some()));
    let both = volume(cx);
    assert!(still_out && !one.is_empty() && pending == one && both != one && !both.is_empty(), "Volume: Part 1 {one:?}, as Part 2 is added {pending:?} (measuring: {still_out}), then {both:?}");
}

/// Live measure-mass-1118: the bottom-right summary keeps its old text until the new selection's answer arrives, then
/// refills (no blank between).
#[gpui::test]
fn the_summary_keeps_its_old_text_until_the_answer(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "summary-keeps", 1.0);
    let point = b.readout(cx, &[V40], &[]).unwrap();
    let edge = b.reference(cx, FRONT_EDGE).unwrap();
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![edge.clone()];
        v.refresh_scene(false, cx);
        cx.notify();
    }));
    // (One frame, no task run after it: the measurement is still out.)
    cx.update_window(b.window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    let rows = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).ui.measure_readout.iter().map(|r| format!("{}: {} {}", r["name"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or(""), r["units"].as_str().unwrap_or("")).trim().to_string()).collect::<Vec<_>>());
    let pending = rows(cx);
    let measuring = cx.update(|cx| b.view.read(cx).measure_cache.as_ref().is_some_and(|m| m.results.is_none()));
    let after = b.readout(cx, &[FRONT_EDGE], &[]).unwrap();
    assert!(measuring && pending == point && after != point && !after.is_empty(), "the summary: a vertex {point:?}; an edge clicked, measuring ({measuring}) {pending:?}; answered {after:?}");
}

/// Live measure-mass-1118: with Mass properties open a face click adds its part, a face of a measured part clicked
/// again takes the part out; the volume is the parts' sum.
/// Live mrq-origin: the Origin clicked in the graphics is a point (with a line edge the quick readout reads Min dist; the
/// panel adds Max dist and Length); picked from the feature list it adds nothing (measure-matrix origin#0-12).
#[gpui::test]
fn the_origin_measures_as_a_point_only_when_clicked_in_the_graphics(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "origin-click", 1.0);
    let edge = b.reference(cx, E::At("edges", [20., 30., 0.])).unwrap();
    let click = |cx: &mut TestAppContext, r: Option<&Reference>| {
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
            let pick = r.map(|r| v.built.as_ref().and_then(|bt| bt.picks.ids_for(r).first().copied()).unwrap_or_else(|| panic!("{r:?} is pickable")));
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, b.window);
    };
    click(cx, Some(&Reference::Origin));
    click(cx, Some(&edge));
    assert_eq!(cx.update(|cx| b.view.read(cx).selection.clone()), vec![Reference::Origin, edge.clone()]);
    assert_eq!(b.settled_readout(cx), ["Min dist: 30.000 mm"]);
    // The same two from the list's Origin row.
    click(cx, None);
    cx.update(|cx| b.view.update(cx, |v, cx| v.pick(v.list_target(&Reference::Origin), cx)));
    draw(cx, b.window);
    click(cx, Some(&edge));
    assert_eq!(cx.update(|cx| b.view.read(cx).selection.clone()), vec![Reference::Origin, edge]);
    assert_eq!(b.settled_readout(cx), ["Length: 40.000 mm"]);
}

#[gpui::test]
fn mass_adds_a_clicked_faces_part_and_a_second_click_takes_it_out(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-click", 1.0);
    let (p1, p2) = (b.reference(cx, E::Part("Part 1")).unwrap(), b.reference(cx, E::Part("Part 2")).unwrap());
    cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    draw(cx, b.window);
    let volume = |cx: &mut TestAppContext| {
        wait_until(cx, b.window, |cx| b.view.read(cx).ui.mass_job.as_ref().is_none_or(|j| j.value.is_some()));
        draw(cx, b.window);
        let state = cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default();
        state["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Volume").and_then(|f| f["text"].as_str().map(str::to_string))).unwrap_or_default()
    };
    let mut got = Vec::new();
    let mut volumes = Vec::new();
    for face in [TOP, P2_TOP, BOTTOM] {
        let r = b.reference(cx, face).unwrap();
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
            let pick = v.built.as_ref().and_then(|bt| bt.picks.ids_for(&r).first().copied());
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, b.window);
        got.push(cx.update(|cx| {
            let s = &b.view.read(cx).selection;
            (s.contains(&p1), s.contains(&p2), s.len())
        }));
        volumes.push(volume(cx));
    }
    assert_eq!(got, vec![(true, false, 1), (true, true, 2), (false, true, 1)], "(Part 1, Part 2 measured, selected) after Part 1's top, Part 2's top, Part 1's bottom");
    let mm3 = |t: &str| t.split_whitespace().next().and_then(|n| n.replace(',', "").parse::<f64>().ok());
    let v: Vec<Option<f64>> = volumes.iter().map(|t| mm3(t)).collect();
    let summed = matches!(v.as_slice(), [Some(a), Some(ab), Some(b)] if ((a + b) - ab).abs() <= 1e-3 * ab.abs());
    assert!(summed, "Volume: Part 1 {:?}, both {:?}, Part 2 {:?}: the two parts' sum", volumes[0], volumes[1], volumes[2]);
}

/// Live chk21-measure-inch s2-s5: `[` gives Measure's field the keyboard; a face clicked in the graphics leaves nothing
/// focused; `[` twice gives it back.
#[gpui::test]
fn a_graphics_click_takes_the_keyboard_off_measures_field(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "measure-focus", 1.0);
    let focus_kind = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        cx.update_window(b.window, |_, w, cx| b.view.read(cx).ui_state(w, cx)).unwrap()["focus"]["kind"].clone()
    };
    let bracket = |cx: &mut TestAppContext| {
        cx.update_window(b.window, |_, w, cx| {
            let focus = b.view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(Box::new(crate::actions::MeasureTool), cx);
        })
        .unwrap();
    };
    bracket(cx);
    let mut got = vec![focus_kind(cx)];
    let r = b.reference(cx, TOP).unwrap();
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
        let pick = v.built.as_ref().and_then(|bt| bt.picks.ids_for(&r).first().copied());
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    got.push(focus_kind(cx));
    bracket(cx);
    bracket(cx);
    got.push(focus_kind(cx));
    assert_eq!(got, ["field", "none", "field"], "focus: after [, a face click, [ [");
}

/// Live mp410-face-tab s5-s9, mp410-pick-graphics s7, mp410-two-parts s7: Mass properties' Face tab gives its field the
/// keyboard and a face clicked in the graphics takes it off; on the Part tab a part picked in the graphics leaves none
/// focused, one clicked in the list gives "Parts to measure" the keyboard.
#[gpui::test]
fn a_graphics_click_takes_the_keyboard_off_mass_properties(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-focus", 1.0);
    let p1 = b.reference(cx, E::Part("Part 1")).unwrap();
    let top = b.reference(cx, TOP).unwrap();
    let focus = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        let s = cx.update_window(b.window, |_, w, cx| b.view.read(cx).ui_state(w, cx)).unwrap();
        format!("{} {}", s["focus"]["kind"].as_str().unwrap_or(""), s["focus"]["label"].as_str().unwrap_or("")).trim().to_string()
    };
    let click_top = |cx: &mut TestAppContext| {
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| {
            let pick = v.built.as_ref().and_then(|bt| bt.picks.ids_for(&top).first().copied());
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
    };
    let mut got = Vec::new();
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![p1.clone()];
        v.open_mass(cx);
    }));
    got.push(focus(cx));
    // The Face tab's click.
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection.clear();
        v.ui.mass_faces = true;
        v.ui.mass_keyboard_left = false;
        cx.notify();
    }));
    got.push(focus(cx));
    click_top(cx);
    got.push(focus(cx));
    // The Part tab's click, then the top face in the graphics (its part).
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection.clear();
        v.ui.mass_faces = false;
        v.ui.mass_keyboard_left = false;
        cx.notify();
    }));
    click_top(cx);
    got.push(focus(cx));
    // Part 1 clicked in the parts list.
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = if v.selection.is_empty() { vec![p1.clone()] } else { Vec::new() };
        cx.notify();
    }));
    got.push(focus(cx));
    assert_eq!(got, ["none", "field Faces to measure", "none", "none", "field Parts to measure"], "focus: opened, Face tab, a face clicked, Part tab + a part in the graphics, a part in the list");
}

/// Live chk21-mass-face: Mass properties opened with nothing selected keeps ✓ disabled on the Face tab; opened with a
/// part (mass-properties-two-faces), the Face tab clears it, an edit: ✓ enabled.
#[gpui::test]
fn mass_face_tab_accepts_only_after_clearing_the_opening_parts(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-face-ok", 1.0);
    let p1 = b.reference(cx, E::Part("Part 1")).unwrap();
    let mut got = Vec::new();
    for opened_with in [vec![], vec![p1]] {
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.set_show_mass(false, cx);
            v.ui.mass_faces = false;
            v.selection = opened_with;
            v.open_mass(cx);
        }));
        draw(cx, b.window);
        // The Face tab's click.
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.selection.clear();
            v.ui.mass_faces = true;
            cx.notify();
        }));
        draw(cx, b.window);
        got.push(cx.update(|cx| b.view.read(cx).ui.mass_state.as_ref().map(|s| s["ok"].clone())));
    }
    assert_eq!(got, [Some("disabled".into()), Some("enabled".into())], "Face tab's ✓: opened with nothing, with Part 1");
}

/// Live mp412-two-faces-coplanar s10: a second face off the first's plane flashes "Face selections are not coplanar"
/// (gone by 6.5 s), once per pick.
#[gpui::test]
fn mass_face_tab_flashes_faces_that_are_not_coplanar(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-not-coplanar", 1.0);
    let (front, top) = (b.reference(cx, FRONT).unwrap(), b.reference(cx, TOP).unwrap());
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.ui.mass_faces = true;
        v.selection = vec![front.clone()];
        v.open_mass(cx);
    }));
    let message = |cx: &mut TestAppContext| {
        let t = std::time::Instant::now();
        draw(cx, b.window);
        while !cx.update(|cx| b.view.read(cx).ui.face_mass_job.as_ref().is_some_and(|j| j.value.is_some())) {
            assert!(t.elapsed() < std::time::Duration::from_secs(10), "the faces' mass never arrived");
            std::thread::sleep(std::time::Duration::from_millis(10));
            draw(cx, b.window);
        }
        draw(cx, b.window);
        cx.update(|cx| b.view.read(cx).message.as_ref().map(|(_, m)| m.clone()))
    };
    let mut got = vec![message(cx)];
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection.push(top.clone());
        cx.notify();
    }));
    got.push(message(cx));
    cx.executor().advance_clock(std::time::Duration::from_millis(5100));
    got.push(message(cx));
    assert_eq!(got, [None, Some("Face selections are not coplanar".to_string()), None], "one face, a second off its plane, 5.1 s later");
}

/// qa analysis-interference (live): a face's summary goes when Interference detection opens (it takes the face's
/// part); the other analysis tools keep it (qa ANALYSIS-READOUT-HIDDEN, live analysis-connection, -zebra,
/// -reflection, -deviation: Area 1120 mm² under their dialogs).
#[gpui::test]
fn only_interference_detection_hides_the_summary(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let b = Bench::open(cx, "summary-analysis", 1.0);
    let toggle = |cx: &mut TestAppContext, kind: ToolKind| {
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.toggle_analysis_tool(kind, w, cx))).unwrap();
        wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
        draw(cx, b.window);
        cx.update(|cx| (b.view.read(cx).ui.analysis_tool.is_some(), b.view.read(cx).ui.measure_readout.clone()))
    };
    for kind in [ToolKind::Interference, ToolKind::Connection, ToolKind::Zebra, ToolKind::Reflection, ToolKind::Deviation] {
        let face = b.readout(cx, &[TOP], &[]).unwrap();
        let open = toggle(cx, kind);
        let hides = matches!(kind, ToolKind::Interference);
        assert!(!face.is_empty() && open.0 && open.1.is_empty() == hides, "{kind:?}: the top face's summary {face:?}; with its dialog open: {:?}", open.1);
        toggle(cx, kind);
    }
}

/// Interference detection names a pair it couldn't compute and doesn't read "No interferences" then
/// (INTERFERENCE-ERROR-SAYS-NONE).
#[gpui::test]
fn interference_detection_names_a_pair_it_cant_compute(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let b = Bench::open(cx, "interference-failed", 1.0);
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.toggle_analysis_tool(ToolKind::Interference, w, cx))).unwrap();
    wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
    let found = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        cx.update(|cx| b.view.read(cx).analysis_panel_state(cx).expect("the dialog")["fields"][1]["items"].clone())
    };
    assert_eq!(found(cx), serde_json::json!(["No interferences"]));
    b.view.update(cx, |v, cx| {
        let mut result = v.ui.analysis_tool.as_ref().unwrap().result.clone().unwrap_or_default();
        let failed = noshape_model::interference::NotComputed { a: 0, b: 1, reason: "no common".into() };
        result.not_computed = vec![(failed, "Part 1".into(), "Part 2".into())];
        result.interference_message = noshape_ops::assembly::interference_message(3, 1);
        v.ui.analysis_tool.as_mut().unwrap().result = Some(result);
        cx.notify();
    });
    assert_eq!(found(cx), serde_json::json!(["Part 1 and Part 2: couldn't be computed"]));
    let bubble = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        let shown = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("toast-prompt").is_some();
        (shown, cx.update_window(b.window, |_, w, cx| b.view.read(cx).ui_state(w, cx)["message"].clone()).unwrap())
    };
    assert_eq!(bubble(cx), (true, serde_json::json!("Some interferences may be missing. Try again with a subset of instances.")));
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.toggle_analysis_tool(ToolKind::Interference, w, cx))).unwrap();
    assert_eq!(bubble(cx), (false, serde_json::Value::Null), "the bubble goes with its dialog");
}

/// qa ANALYSIS-READOUT-HIDDEN, live edge-menu-curve-analysis step 2: an edge's Curve/surface analysis from its context
/// menu keeps the edge selected and its "Length" readout under the panel.
#[gpui::test]
fn an_edges_curve_analysis_from_its_menu_keeps_its_length(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let b = Bench::open(cx, "summary-curve-menu", 1.0);
    let edge = b.readout(cx, &[FRONT_EDGE], &[]).unwrap();
    cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| { v.ui.analysis_menu_target = true; v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx) })).unwrap();
    wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
    draw(cx, b.window);
    let open = cx.update(|cx| { let v = b.view.read(cx); (v.ui.analysis_tool.is_some(), v.selection.len(), v.ui.measure_readout.len()) });
    assert!(edge.first().is_some_and(|l| l.starts_with("Length")) && open == (true, 1, edge.len()), "the edge's readout {edge:?}; with Curve/surface open (open, selected, readout rows): {open:?}");
}

/// Live mp413-override-mass s23-s24: "1 lb" typed in Mass' Override box lists the unit lb, Enter applies the mass and
/// the list goes. A half-typed unit is completed by Enter; Esc closes the list alone.
#[gpui::test]
fn the_mass_override_box_lists_its_units(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-units", 1.0);
    let part = b.reference(cx, E::Part("Part 1")).unwrap();
    let Reference::Body(body) = part.clone() else { panic!("Part 1") };
    cx.update(|cx| b.view.update(cx, |v, cx| {
        let tab = v.tab;
        v.doc.update(cx, |doc, cx| doc.edit_studio(tab, "Material", cx, |ps| ps.part_properties.entry(body).or_default().density = Some(8000.0)));
    }));
    wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![part];
        v.open_mass(cx);
    }));
    let bounds = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds(sel);
    let click = |cx: &mut TestAppContext, sel: &'static str| {
        let t = std::time::Instant::now();
        while bounds(cx, sel).is_none() && waiting(t) {
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            draw(cx, b.window);
        }
        let at = bounds(cx, sel).unwrap().center();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
        draw(cx, b.window);
    };
    let list = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).ui.cell_completion.as_ref().map(|c| c.ui_state(None)["rows"].clone()));
    let press = |cx: &mut TestAppContext, key: &str| {
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes(key);
        draw(cx, b.window);
    };
    let typed = |cx: &mut TestAppContext, text: &str| {
        press(cx, "secondary-a");
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_input(text);
        draw(cx, b.window);
    };
    let kg = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).ui.mass_override_edit.clone().and_then(|(_, kg)| kg)).unwrap_or_default();
    click(cx, "mass-override");
    if cx.update(|cx| b.view.read(cx).ui.mass_override_input.is_none()) {
        click(cx, "mass-override-value");
    }
    typed(cx, "1 lb");
    assert_eq!(list(cx), Some(serde_json::json!(["lb"])));
    press(cx, "enter");
    assert_eq!(list(cx), None);
    assert!((kg(cx) - 0.453_592_37).abs() < 1e-9, "{}", kg(cx));
    typed(cx, "2 k");
    assert_eq!(list(cx), Some(serde_json::json!(["kg"])));
    press(cx, "escape");
    assert!(list(cx).is_none() && cx.update(|cx| b.view.read(cx).ui.mass_override_input.is_some()), "Esc closes the list alone");
    typed(cx, "2 k");
    press(cx, "enter");
    assert!((kg(cx) - 0.453_592_37).abs() < 1e-9, "the unit completed, not applied yet: {}", kg(cx));
    press(cx, "enter");
    assert!((kg(cx) - 2.0).abs() < 1e-9, "{}", kg(cx));
    // Live hm1227-cfg-mass4: the box then reads all seven decimals ("4.4092453 lb"); unticked, the computed mass again.
    let (sym, per_kg) = cx.update(|cx| b.view.read(cx).doc.read(cx).session.doc.settings.units.mass());
    let shown = |cx: &mut TestAppContext| cx.update(|cx| b.view.read(cx).ui.mass_override_input.as_ref().map(|(i, _)| i.read(cx).value().to_string())).unwrap_or_default();
    assert_eq!(shown(cx), format!("{} {sym}", noshape_units::format_value(2.0 * per_kg, 7)));
    click(cx, "mass-override");
    let unticked = cx.update(|cx| { let ui = &b.view.read(cx).ui; (ui.mass_override_input.is_none(), ui.mass_override_edit.as_ref().map(|(_, kg)| *kg)) });
    assert_eq!(unticked, (true, Some(None)));
}

/// live2 mass-override-1119: on one part with a material the Center of mass and inertia Override boxes enable (a part
/// without one keeps them greyed); ticked, the values they had become editable. A centre's X typed moves the inertia
/// to the new centre (parallel axis); Lxy typed leaves Lyx as it was; ✓ stores both on the part, no feature added.
#[gpui::test]
fn mass_centre_and_inertia_overrides_on_a_part_with_a_material(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-com-override", 1.0);
    let state = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default()
    };
    let field = |s: &serde_json::Value, label: &str| s["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"].as_str().is_some_and(|l| l.starts_with(label))).cloned()).unwrap_or_default();
    let cell = |s: &serde_json::Value, label: &str| field(s, label)["text"].as_str().and_then(|t| t.split_whitespace().next()?.parse::<f64>().ok());
    let measured = |s: &serde_json::Value| cell(s, "Lyy").is_some();
    let open = |cx: &mut TestAppContext, part: &'static str| {
        let r = b.reference(cx, E::Part(part)).unwrap();
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.set_show_mass(false, cx);
            v.selection = vec![r.clone()];
            v.open_mass(cx);
        }));
        let window = b.window;
        wait_until(cx, window, |cx| b.view.read(cx).ui.mass_state.as_ref().is_some_and(|s| s["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["label"] == "Volume" && f["text"].as_str().is_some_and(|t| !t.is_empty())))));
        state(cx)
    };
    let Reference::Body(p2) = b.reference(cx, E::Part("Part 2")).unwrap() else { panic!("Part 2") };
    // Part 1 has no material: greyed.
    let s = open(cx, "Part 1");
    assert_eq!(field(&s, "Center of mass")["state"], "disabled", "{s}");
    cx.update(|cx| b.view.update(cx, |v, cx| {
        let tab = v.tab;
        let body = p2.clone();
        v.doc.update(cx, |doc, cx| doc.edit_studio(tab, "Material", cx, |ps| ps.part_properties.entry(body).or_default().density = Some(8000.0)));
    }));
    let window = b.window;
    wait_until(cx, window, |cx| !b.view.read(cx).ui_busy());
    open(cx, "Part 2");
    let window = b.window;
    wait_until(cx, window, |cx| b.view.read(cx).ui.mass_state.as_ref().is_some_and(measured));
    let s = state(cx);
    assert_eq!(field(&s, "Center of mass")["state"], "ok", "{s}");
    assert_eq!(field(&s, "Mass moments of inertia")["state"], "ok", "{s}");
    let (lyy, lxy_before, lyx_before) = (cell(&s, "Lyy").unwrap(), cell(&s, "Lxy").unwrap(), cell(&s, "Lyx").unwrap());
    let click = |cx: &mut TestAppContext, sel: &str| {
        let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str())).unwrap_or_else(|| panic!("no {sel}")).center();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
        draw(cx, b.window);
    };
    let type_enter = |cx: &mut TestAppContext, text: &str| {
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_input(text);
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("enter");
        draw(cx, b.window);
    };
    // Ticked, the centre (70, 10, 7.5) is kept; X typed 10 mm moves the inertia 60 mm: Lyy and Lzz grow by m·0.06².
    assert_eq!(field(&s, "Center of mass")["checked"], false, "{s}");
    click(cx, "com-override");
    let s = state(cx);
    assert_eq!(field(&s, "Center of mass")["checked"], true, "{s}");
    assert_eq!(cell(&s, "Lyy"), Some(lyy), "ticking keeps the values: {s}");
    click(cx, "mass-override-cx");
    type_enter(cx, "10");
    let s = state(cx);
    let (m_kg, unit_per_kg) = cx.update(|cx| {
        let units = b.view.read(cx).doc.read(cx).session.doc.settings.units;
        (0.02 * 0.02 * 0.015 * 8000.0, crate::properties_dialog::mass_unit(&units).1)
    });
    let grow = m_kg * 0.06 * 0.06 * unit_per_kg * 1e6;
    assert!((cell(&s, "Lyy").unwrap() - (lyy + grow)).abs() < 1e-3 * grow, "Lyy {lyy} + {grow}: {s}");
    // Inertia ticked, Lxy typed 50: Lyx stays.
    click(cx, "moi-override");
    click(cx, "mass-override-Lxy");
    type_enter(cx, "50");
    let s = state(cx);
    assert_eq!(cell(&s, "Lxy"), Some(50.0), "{s}");
    assert_eq!(cell(&s, "Lyx"), Some(lyx_before), "Lxy was {lxy_before}: {s}");
    let features = cx.update(|cx| b.view.read(cx).studio(cx).unwrap().features.len());
    cx.update(|cx| b.view.update(cx, |v, cx| v.accept_mass_dialog(cx)));
    draw(cx, b.window);
    let (stored, after) = cx.update(|cx| {
        let v = b.view.read(cx);
        let ps = v.studio(cx).unwrap();
        (ps.part_properties.get(&p2).cloned().unwrap_or_default(), ps.features.len())
    });
    let com = stored.com_override.expect("the centre stored");
    assert!((com[0] - 0.01).abs() < 1e-9 && (com[1] - 0.01).abs() < 1e-9 && (com[2] - 0.0075).abs() < 1e-9, "{com:?}");
    let i = stored.inertia_override.expect("the inertia stored");
    assert!((i[3] * unit_per_kg * 1e6 - 50.0).abs() < 1e-6, "Lxy at index 3: {i:?}");
    assert_eq!(after, features, "no feature added");
}

/// Live fc-1120 (10), ver-compare-hover-part 4-5: in Versions and history › Compare a face under the pointer lights
/// nothing; a click selects it and its feature's row in the panel (Extrude 2, its parameters beside "Feature does not
/// exist in target."), and a second click deselects both.
#[gpui::test]
fn compare_lights_nothing_hovered_and_a_click_selects_the_face_and_its_feature_row(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 15], [25, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "depth": "20 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "compare-click-row", Some(start));
    // (Extrude 2 adds to Extrude 1's part: one body.)
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let (face, id, extrude2) = cx.update(|cx| {
        let v = view.read(cx);
        let extrude2 = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id;
        let face = v.display.bodies.iter().flat_map(|b| b.face_refs.iter()).find(|r| v.creating_feature(r, cx) == Some(extrude2)).cloned().expect("a face of Extrude 2");
        let id = *v.built.as_ref().unwrap().picks.ids_for(&face).first().expect("its pick");
        (face, id, extrude2)
    });
    let at = glam::DVec2::new(500., 300.);
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    let click = ViewportEvent::Click { pick: Some(id), position: at, modifiers: Modifiers::default() };
    event(cx, ViewportEvent::Hover(Some(id)));
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(face.clone()), "outside Compare the face lights");
    event(cx, ViewportEvent::Hover(None));
    crate::part_studio_hooks::TEST_COMPARE.with(|c| c.set(Some(0.0)));
    crate::part_studio_hooks::TEST_COMPARE_SELECTED.with(|c| c.borrow_mut().clear());
    event(cx, ViewportEvent::Hover(Some(id)));
    let hovered = cx.update(|cx| view.read(cx).hover.clone());
    event(cx, click.clone());
    let (selected, rows) = (cx.update(|cx| view.read(cx).selection.clone()), crate::part_studio_hooks::TEST_COMPARE_SELECTED.with(|c| c.borrow().clone()));
    event(cx, click);
    let (after, rows_after) = (cx.update(|cx| view.read(cx).selection.clone()), crate::part_studio_hooks::TEST_COMPARE_SELECTED.with(|c| c.borrow().clone()));
    crate::part_studio_hooks::TEST_COMPARE.with(|c| c.set(None));
    assert_eq!(hovered, None, "in Compare nothing lights under the pointer");
    assert_eq!((selected, rows), (vec![face], vec![Some(extrude2)]), "a click selects the face and Extrude 2's row");
    assert_eq!((after, rows_after.last().copied().flatten()), (Vec::new(), None), "a second click deselects both");
}

/// Live mp410-two-parts-material: with one of two parts in a material, the other is left out of the mass (the mass is
/// the first's alone) while the volumes still add up.
#[gpui::test]
fn mass_leaves_out_a_part_without_a_material(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "mass-one-material", 1.0);
    let Reference::Body(p2) = b.reference(cx, E::Part("Part 2")).unwrap() else { panic!("Part 2") };
    cx.update(|cx| b.view.update(cx, |v, cx| {
        let tab = v.tab;
        v.doc.update(cx, |doc, cx| doc.edit_studio(tab, "Material", cx, |ps| ps.part_properties.entry(p2.clone()).or_default().density = Some(8000.0)));
    }));
    let window = b.window;
    wait_until(cx, window, |cx| !b.view.read(cx).ui_busy());
    // (Mass, Volume) of the parts measured: the number after "Mass" and Volume's.
    let read = |cx: &mut TestAppContext, parts: &[&'static str]| {
        let refs: Vec<Reference> = parts.iter().map(|p| b.reference(cx, E::Part(p)).unwrap()).collect();
        cx.update(|cx| b.view.update(cx, |v, cx| {
            v.set_show_mass(false, cx);
            v.selection = refs.clone();
            v.open_mass(cx);
        }));
        let text = |s: &serde_json::Value, k: usize| s["fields"][k]["text"].as_str().unwrap_or_default().to_string();
        let volume = |s: &serde_json::Value| s["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Volume")).and_then(|f| f["text"].as_str()).unwrap_or_default().to_string();
        wait_until(cx, window, |cx| b.view.read(cx).ui.mass_state.as_ref().is_some_and(|s| !volume(s).is_empty()));
        draw(cx, window);
        let s = cx.update(|cx| b.view.read(cx).ui.mass_state.clone()).unwrap_or_default();
        let mass = s["fields"].as_array().and_then(|f| f.iter().position(|f| f["label"] == "Mass")).map(|k| text(&s, k + 1)).unwrap_or_default();
        (mass, volume(&s))
    };
    let (alone, one) = read(cx, &["Part 2"]);
    let (both, two) = read(cx, &["Part 1", "Part 2"]);
    assert!(!alone.is_empty() && both == alone && two != one, "Part 2: {alone} / {one}; with Part 1 (no material): {both} / {two}");
}

/// Live msp372-close-x: the Measure panel's × hides it and keeps the selection ([ reopens it with the same chips).
#[gpui::test]
fn measures_close_keeps_the_selection(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "measure-close", 1.0);
    let edge = b.reference(cx, E::At("edges", [20., 30., 0.])).unwrap();
    cx.update(|cx| b.view.update(cx, |v, _| v.selection = vec![edge.clone()]));
    let focus = cx.update(|cx| b.view.read(cx).focus.clone());
    cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
    draw(cx, b.window);
    assert!(cx.update(|cx| b.view.read(cx).ui.measure_pinned), "[ opens Measure");
    let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds("measure-close").expect("Measure's ×").center();
    gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
    draw(cx, b.window);
    let state = cx.update(|cx| (b.view.read(cx).ui.measure_pinned, b.view.read(cx).selection.clone()));
    assert_eq!(state, (false, vec![edge]), "(Measure open, selected) after its ×");
}

/// Live msp372-pick-then-open s13 (live2 12-23, two takes more): three faces read nothing till Measure showed their sum,
/// which then stays after Measure closes; another selection has none.
#[gpui::test]
fn three_faces_keep_their_sum_once_measure_showed_it(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "measure-three-kept", 1.0);
    let faces = [[20., 15., 10.], [40., 15., 5.], [20., 0., 5.]].map(|p| b.reference(cx, E::At("faces", p)).unwrap());
    let edges = [[20., 30., 0.], [0., 15., 0.], [20., 0., 0.]].map(|p| b.reference(cx, E::At("edges", p)).unwrap());
    let select = |cx: &mut TestAppContext, sel: &[Reference]| cx.update(|cx| b.view.update(cx, |v, cx| { v.selection = sel.to_vec(); cx.notify(); }));
    let pin = |cx: &mut TestAppContext, on: bool| { cx.update(|cx| b.view.update(cx, |v, cx| { v.ui.measure_pinned = on; cx.notify(); })); draw(cx, b.window); };
    let area = |line: &str| line.strip_prefix("Area: ").and_then(|r| r.strip_suffix(" mm2")).and_then(|n| n.parse::<f64>().ok()).unwrap_or_else(|| panic!("no area: {line}"));
    let mut sum = 0.0;
    for f in &faces {
        select(cx, std::slice::from_ref(f));
        sum += area(&b.settled_readout(cx).concat());
    }
    select(cx, &faces);
    assert_eq!(b.settled_readout(cx), Vec::<String>::new(), "Measure never opened");
    pin(cx, true);
    pin(cx, false);
    let kept = b.settled_readout(cx);
    assert!(kept.len() == 1 && (area(&kept[0]) - sum).abs() < 0.002, "Measure closed: {kept:?}, the faces' sum {sum:.3}");
    select(cx, &edges);
    assert_eq!(b.settled_readout(cx), Vec::<String>::new(), "three other picks");
    select(cx, &faces);
    assert_eq!(b.settled_readout(cx), Vec::<String>::new(), "the faces picked anew");
}

/// Live2 hover-dialog-1209: a feature's dialog (Fillet, Extrude) closes the Measure panel, and `[` inside it doesn't
/// open it again; nor is it back once the dialog closes.
#[gpui::test]
fn a_feature_dialog_closes_measure(cx: &mut TestAppContext) {
    let b = Bench::open(cx, "measure-dialog", 1.0);
    let focus = cx.update(|cx| b.view.read(cx).focus.clone());
    let mut wrong = Vec::new();
    for tool in ["fillet", "extrude"] {
        cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
        draw(cx, b.window);
        if !cx.update(|cx| b.view.read(cx).ui.measure_pinned) {
            wrong.push(format!("{tool}: [ didn't open Measure"));
        }
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.start_feature(tool, w, cx))).unwrap();
        draw(cx, b.window);
        let open = |cx: &mut TestAppContext| cx.update(|cx| (b.view.read(cx).edit.is_some(), b.view.read(cx).ui.measure_pinned));
        if open(cx) != (true, false) {
            wrong.push(format!("{tool} opened: (dialog, Measure) {:?}", open(cx)));
        }
        cx.update_window(b.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_keystrokes("[");
        draw(cx, b.window);
        if open(cx) != (true, false) {
            wrong.push(format!("{tool}, [ inside: (dialog, Measure) {:?}", open(cx)));
        }
        cx.update_window(b.window, |_, w, cx| b.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        draw(cx, b.window);
        if open(cx) != (false, false) {
            wrong.push(format!("{tool} closed: (dialog, Measure) {:?}", open(cx)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 ev1214-session-mass-properties-tool s22-37: each tab click leaves Mass properties' ✓ enabled, the next pick
/// disabled again (Face tab, a face picked, back on Part with Part 1 again).
#[gpui::test]
fn a_mass_tab_click_enables_ok_till_the_next_pick(cx: &mut TestAppContext) {
    noshape_ui_test_support::run_in_each_theme(module_path!(), "a_mass_tab_click_enables_ok_till_the_next_pick", crate::theme::set_dark);
    // Live ev1214-session-mass-properties-tool: opened with nothing selected.
    let b = Bench::open(cx, "mass-tab-ok", 1.0);
    cx.update(|cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    draw(cx, b.window);
    let ok = |cx: &mut TestAppContext| {
        draw(cx, b.window);
        cx.update_window(b.window, |_, w, cx| b.view.read(cx).ui_state(w, cx)).unwrap()["dialog"]["ok"].as_str().unwrap_or_default().to_string()
    };
    let tab = |cx: &mut TestAppContext, label: &str| {
        let at = gpui_kit::VisualTestContext::from_window(b.window, cx).debug_bounds(Box::leak(format!("tab:{label}").into_boxed_str())).expect("the tab").center();
        gpui_kit::VisualTestContext::from_window(b.window, cx).simulate_click(at, Modifiers::default());
    };
    let mut got = vec![ok(cx)];
    // Nothing picked on either tab (live mp410-face-tab s5).
    tab(cx, "Face");
    got.push(ok(cx));
    tab(cx, "Part");
    let (part, face) = cx.update(|cx| {
        let body = &b.view.read(cx).display.bodies[0];
        (Reference::Body(body.id.clone()), body.face_refs[0].clone())
    });
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![part];
        cx.notify();
    }));
    tab(cx, "Face");
    got.push(ok(cx));
    cx.update(|cx| b.view.update(cx, |v, cx| {
        v.selection = vec![face.clone()];
        cx.notify();
    }));
    got.push(ok(cx));
    tab(cx, "Part");
    got.push(ok(cx));
    assert_eq!(got, ["disabled", "disabled", "enabled", "disabled", "enabled"].map(String::from).to_vec(), "✓ (opened, Face tab, Face tab after Part 1, a face picked, Part tab)");
}

/// The new look's Measure panel: text as far from its box as in the lists below it, room between an axis and its arrow,
/// the buttons at the right under each other, and no strip of the bar under it.
#[gpui::test]
fn the_measure_panel_keeps_its_room_and_covers_the_bar(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_measure_panel_keeps_its_room_and_covers_the_bar", crate::theme::set_dark).is_some() {
        return;
    }
    let b = Bench::open(cx, "measure-room", 1.0);
    b.panel(cx, true);
    let mut empty = gpui_kit::VisualTestContext::from_window(b.window, cx);
    let starts = |cx: &mut gpui_kit::VisualTestContext, name: &'static str| (cx.debug_bounds(name).expect(name).left() - cx.debug_bounds("measure-picks").expect("the field").left()).round();
    assert_eq!(starts(&mut empty, "measure-picks-name"), px(12.), "the empty field's name");
    b.readout(cx, &[V40, V60_TOP], &[]).expect("a distance");
    wait_until(cx, b.window, |cx| !b.view.read(cx).ui_busy());
    draw(cx, b.window);
    let mut cx = gpui_kit::VisualTestContext::from_window(b.window, cx);
    assert_eq!(starts(&mut cx, "measure-picks-name"), px(12.), "the field's name");
    assert_eq!(starts(&mut cx, "measure-pick-name"), px(12.), "a pick's name");
    let mut at = |name: &'static str| cx.debug_bounds(name).expect(name);
    for (letter, arrow) in [("measure-letter-1", "measure-arrow-1"), ("measure-letter-2", "measure-arrow-2"), ("measure-letter-3", "measure-arrow-3")] {
        // The arrow stands 2 px inside its own box.
        assert!(at(arrow).left() + px(noshape_ui::t().tool.icon_room) - at(letter).right() >= px(5.99), "{letter} touches its arrow");
    }
    let line = at("measure-close").center().x;
    for button in ["measure-var-0", "measure-var-1", "measure-help"] {
        assert!((at(button).center().x - line).abs() < px(0.51), "{button} at {:?}, the header's cross at {line:?}", at(button).center().x);
    }
    let (panel, bar) = (at("measure-panel"), at("eval-tools"));
    assert!(panel.contains(&bar.origin) && panel.right() == bar.right() && panel.bottom() == bar.bottom(), "{bar:?} shows beside {panel:?}");
    // Without the panel the bar is wider: the measured value leads it.
    let drawn = |cx: &mut gpui_kit::VisualTestContext| {
        let bar = cx.debug_bounds("eval-tools").expect("the bar");
        cx.update(|window, _| window.painted_quads().iter().any(|q| q.bounds == bar.scale(window.scale_factor())))
    };
    assert!(!drawn(&mut cx), "the bar shows around the panel's rounder corner");
    b.panel(&mut cx, false);
    assert!(drawn(&mut cx), "the bar is back once the panel closes");
    b.panel(&mut cx, true);
    assert!(!drawn(&mut cx), "the bar shows around the panel's rounder corner");
    cx.update(|_, cx| b.view.update(cx, |v, cx| v.open_mass(cx)));
    draw(&mut cx, b.window);
    assert!(cx.debug_bounds("measure-panel").is_none() && drawn(&mut cx), "the bar is back once Mass properties takes the panel's place");
    b.click_on(&mut cx, "eval-measure-button").unwrap();
    assert!(cx.debug_bounds("measure-panel").is_some(), "the bar's Measure opens it");
}

/// Live hm1230-measps (1919 px wide, the splitter at x 1201): opened for the first time beside Configurations, Measure
/// stands at the splitter, x 981 to 1201, and never moves after that: with the splitter dragged to 1000, where it lies
/// over the panel, then to 1299, without the panel, and opened again after each of them.
#[gpui::test]
fn measure_first_opened_beside_configurations_keeps_its_place(cx: &mut TestAppContext) {
    use crate::part_studio::config_panel::RightPanel;
    const TEST: &str = "measure_first_opened_beside_configurations_keeps_its_place";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let b = Bench::open(cx, "measure-beside-config", 1.0);
    let window = b.window;
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cx = &mut cx;
    let configurations = |cx: &mut gpui_kit::VisualTestContext, open: bool| {
        cx.update(|_, cx| {
            b.view.update(cx, |v, cx| {
                v.right_panel = open.then_some(RightPanel::Configurations);
                cx.notify();
            })
        });
        draw(cx, window);
    };
    let at = |cx: &mut gpui_kit::VisualTestContext, name: &'static str| cx.debug_bounds(name).expect(name);
    let drag = |cx: &mut gpui_kit::VisualTestContext, from: gpui_kit::Point<Pixels>, by: Pixels, each: &dyn Fn(&mut gpui_kit::VisualTestContext)| {
        cx.simulate_mouse_move(from, None, gpui_kit::Modifiers::default());
        cx.simulate_mouse_down(from, MouseButton::Left, gpui_kit::Modifiers::default());
        for step in 1..=4 {
            cx.simulate_mouse_move(from + point(by * (step as f32 / 4.), px(0.)), Some(MouseButton::Left), gpui_kit::Modifiers::default());
            draw(cx, window);
            each(cx);
        }
        cx.simulate_mouse_up(from + point(by, px(0.)), MouseButton::Left, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let splitter = |cx: &mut gpui_kit::VisualTestContext| at(cx, "viewport-area").right();
    cx.simulate_resize(gpui_kit::size(px(1919.), px(1000.)));
    configurations(cx, true);
    b.panel(cx, true);
    let first = at(cx, "measure-panel");
    let margin = noshape_ui::measure_taken() - noshape_ui::measure_width();
    assert!((first.right() + margin - splitter(cx)).abs() < px(0.51), "{first:?} beside the splitter at {:?}", splitter(cx));
    if !noshape_ui::floating() {
        assert_eq!((first.left(), first.right()), (px(981.), px(1201.)));
    }
    let same = |cx: &mut gpui_kit::VisualTestContext, when: &str| {
        let panel = at(cx, "measure-panel");
        let off = panel.origin - first.origin;
        assert!(off.x.abs() < px(0.51) && off.y.abs() < px(0.51) && panel.size == first.size, "{when}: {panel:?}, not {first:?}");
    };
    let again = |cx: &mut gpui_kit::VisualTestContext, when: &str| {
        same(cx, when);
        let close = at(cx, "measure-close").center();
        cx.simulate_mouse_move(close, None, gpui_kit::Modifiers::default());
        cx.simulate_click(close, gpui_kit::Modifiers::default());
        draw(cx, window);
        assert!(cx.debug_bounds("measure-panel").is_none(), "{when}: its cross closes it");
        b.panel(cx, true);
        same(cx, &format!("{when}, opened again"));
    };
    draw(cx, window);
    same(cx, "drawn again");
    for to in [1000., 1299.] {
        let (from, y) = (splitter(cx), at(cx, "right-panel").center().y);
        drag(cx, point(from + px(2.), y), px(to) - from, &|cx| same(cx, "while the splitter moves"));
        assert!((splitter(cx) - px(to)).abs() < px(3.), "the splitter at {:?}, not {to}", splitter(cx));
        again(cx, &format!("the splitter at {to}"));
    }
    configurations(cx, false);
    again(cx, "without Configurations");
    configurations(cx, true);
    drag(cx, first.origin + point(px(30.), px(12.)), px(1919.) - first.right(), &|_| {});
    let corner = at(cx, "measure-panel");
    assert!(corner.right() <= px(1919.) && px(1919.) - corner.right() <= margin, "dragged over the panel into the corner: {corner:?}");
}

/// In the new look the panel lies over all of the panel strip or stands clear of it, whatever the window's height, and
/// never leaves the graphics area.
#[gpui::test]
fn the_measure_panel_never_ends_over_the_strip(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_measure_panel_never_ends_over_the_strip", crate::theme::set_dark).is_some() {
        return;
    }
    let b = Bench::open(cx, "measure-strip", 1.0);
    b.panel(cx, true);
    draw(cx, b.window);
    assert!(crate::ui::PanelOffsets.is_placed("asm-measure"), "an assembly's opens there too, over an open panel");
    let mut cx = gpui_kit::VisualTestContext::from_window(b.window, cx);
    let resize = |cx: &mut gpui_kit::VisualTestContext, height: Pixels| {
        cx.simulate_resize(gpui_kit::size(px(1200.), height));
        draw(cx, b.window);
        ["measure-panel", "panel-strip", "eval-tools", "measure-help"].map(|name| cx.debug_bounds(name).expect(name))
    };
    let shown = |cx: &mut gpui_kit::VisualTestContext| {
        let strip = cx.debug_bounds("panel-strip").expect("the strip");
        cx.update(|window, _| window.painted_quads().iter().any(|q| q.bounds == strip.scale(window.scale_factor())))
    };
    let high = px(1400.);
    let [whole, strip, ..] = resize(&mut cx, high);
    let gap = px(noshape_ui::t().shell.side);
    assert!(whole.top() >= strip.bottom() + gap && shown(&mut cx), "{whole:?} stands under {strip:?} in a high window");
    let tall = strip.size.height;
    // How far under the strip's upper end the panel would begin: the strip, in the area's middle, moves half as much as the window.
    for (under, clear) in [(tall + gap + px(1.), true), (tall + gap - px(1.), false), (tall, false), (tall * 0.5, false), (px(1.), false), (px(-1.), false)] {
        let height = high + (under - (whole.top() - strip.top())) * 2.;
        let [panel, strip, bar, _] = resize(&mut cx, height);
        assert_eq!(shown(&mut cx), clear, "{strip:?} under {panel:?} in a window {height:?} high");
        assert_eq!(panel.bottom_right(), bar.bottom_right(), "over the bar in a window {height:?} high");
        if clear || under < px(0.) {
            assert_eq!(panel.size, whole.size, "as high as its rows in a window {height:?} high");
        } else {
            assert_eq!(panel.top(), strip.top(), "up to the strip's upper end in a window {height:?} high");
        }
    }
    b.readout(&mut cx, &[V40, V60_TOP], &[]).expect("a distance");
    wait_until(&mut cx, b.window, |cx| !b.view.read(cx).ui_busy());
    let low = noshape_ui::length::least_window().height;
    let [panel, _, bar, help] = resize(&mut cx, low);
    assert!(panel.size.height > whole.size.height && panel.top() >= px(crate::ui::toolbar_h()), "{panel:?} in the lowest window");
    assert!(panel.bottom_right() == bar.bottom_right() && help.bottom() <= panel.bottom(), "{help:?} in {panel:?} over {bar:?}");
    b.panel(&mut cx, false);
    assert!(shown(&mut cx), "the strip is back once the panel closes");
}
