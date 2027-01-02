//! The dialogs matrix (docs/parity/interaction-feel.md "Dialogs"): live2's feel/dialogs.json rows (which features have
//! a manipulator, an arrow's grab reach, the drag steps, the Properties modal's keyboard) on the block start. A row ours
//! doesn't match yet is a gap; the test fails when a row's status moves either way.

use super::*;
use super::feel::{Pointer, gpu_pointer};
use crate::part_studio::PartStudioEvent;
use crate::part_studio::manipulators::{linear_step, snap_degrees};
use gpui_kit::component::WindowExt as _;

fn block(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, name, Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    (window, view)
}

/// The block's top face picked and `feature` opened on it; whether a manipulator shows.
fn manipulator_for(cx: &mut TestAppContext, feature: &str) -> bool {
    let (window, view) = block(cx, &format!("dlg-{feature}"));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let b = v.display.bodies.first().cloned();
            v.selection = b.map(|b| b.face_refs.into_iter().take(1).collect()).unwrap_or_default();
            v.start_feature(feature, w, cx);
        })
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    cx.update(|cx| view.read(cx).current_manip(cx).is_some())
}

/// Extrude 1 of the block opened for editing; its dialog.
fn edit_extrude(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>) {
    let (window, view) = block(cx, name);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    (window, view, dialog)
}

/// Fillet opened on the block with one edge picked into its field; the edge's pick id.
fn fillet_on_an_edge(cx: &mut TestAppContext, name: &str) -> Result<(AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>, u32), String> {
    let (window, view) = block(cx, name);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    let (edge, pick) = cx.update(|cx| {
        let v = view.read(cx);
        let e = v.display.bodies.first().and_then(|b| b.edge_refs.first().cloned());
        let p = e.as_ref().and_then(|e| v.built.as_ref().and_then(|b| b.picks.ids_for(e).first().copied()));
        (e, p)
    });
    let (edge, pick) = (edge.ok_or("no edge")?, pick.ok_or("no pick")?);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    if !cx.update(|cx| dialog.read(cx).feature.params.query("entities").contains(&edge)) {
        return Err("the edge didn't go into the field".into());
    }
    Ok((window, view, dialog, pick))
}

fn expect<T: PartialEq + std::fmt::Debug>(got: T, want: T, what: &str) -> Result<(), String> {
    if got == want { Ok(()) } else { Err(format!("{what}: ours {got:?}, live {want:?}")) }
}

type Check = fn(&mut TestAppContext) -> Result<(), String>;

struct Row {
    id: &'static str,
    live: &'static str,
    check: Check,
    gap: bool,
}

fn rows() -> Vec<Row> {
    vec![
        Row { id: "manipulators / which features", live: "Extrude: one arrow; Chamfer, Shell: none", gap: false, check: |cx| {
            expect((manipulator_for(cx, "extrude"), manipulator_for(cx, "chamfer"), manipulator_for(cx, "shell")), (true, false, false), "extrude, chamfer, shell")
        } },
        Row { id: "manipulators / patterns: none", live: "live2 pattern-hole-1118: Linear and Circular pattern draw no manipulator (no distance, count or angle arrow) with a part picked", gap: false, check: |cx| {
            expect((manipulator_for(cx, "linearPattern"), manipulator_for(cx, "circularPattern")), (false, false), "linear, circular")
        } },
        Row { id: "fields / Circular pattern's fields and defaults", live: "live2 pattern-hole-1118: Entities to pattern, Axis of pattern, Angle 360 deg, Instance count 4, Equal spacing on, Centered off, Skip instances off", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-circular-fields");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
            draw(cx, window);
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
            let want = ["Entities to pattern", "Axis of pattern", "Angle", "Instance count", "Equal spacing", "Centered", "Skip instances"];
            let (labels, values) = cx.update(|cx| {
                let d = dialog.read(cx);
                let p = &d.feature.params;
                let labels: Vec<&str> = d.ty.params.iter().filter(|s| s.is_visible(p) && want.contains(&s.label)).map(|s| s.label).collect();
                let text = |id: &str| d.input_text(id, cx).map(|(t, _)| t).unwrap_or_default();
                (labels, (text("angle"), text("instanceCount"), p.bool("equalSpace"), p.bool("isCentered"), p.bool("skipInstances")))
            });
            expect((labels, values), (want.to_vec(), ("360 deg".to_string(), "4".to_string(), true, false, false)), "(the fields in order, (Angle, Instance count, Equal spacing, Centered, Skip instances))")
        } },
        Row { id: "Hole / only sketch points light and take; a second click removes it", live: "live2 pattern-hole-1118: a part vertex or a face never lights and adds nothing; a sketch point lights, its click adds \"Vertex of …\" and fills Merge scope with Part 1; a click on it again removes it", gap: false, check: |cx| {
            let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
            let (window, view) = part_studio_from(cx, "dlg-hole-picks", Some(starts["hole-sketch"].clone()));
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
            let pick_of = |cx: &mut TestAppContext, kind: noshape_scene::builder::PickKind| cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_where(|t| t.kind == kind).next()));
            let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ev, w, cx);
                }))
                .unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                draw(cx, window);
            };
            let mut lit = Vec::new();
            for kind in [noshape_scene::builder::PickKind::Face, noshape_scene::builder::PickKind::Vertex, noshape_scene::builder::PickKind::SketchPoint] {
                let id = pick_of(cx, kind).ok_or(format!("no {kind:?} pick"))?;
                event(cx, ViewportEvent::Hover(Some(id)));
                lit.push(cx.update(|cx| !view.read(cx).highlighted_hover(cx).is_empty()));
            }
            let mut picked = Vec::new();
            for kind in [noshape_scene::builder::PickKind::Face, noshape_scene::builder::PickKind::Vertex, noshape_scene::builder::PickKind::SketchPoint, noshape_scene::builder::PickKind::SketchPoint] {
                let id = pick_of(cx, kind).ok_or(format!("no {kind:?} pick"))?;
                event(cx, ViewportEvent::Click { pick: Some(id), position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() });
                picked.push(cx.update(|cx| {
                    let p = &dialog.read(cx).feature.params;
                    (p.query("locations").len(), p.query("scope").len())
                }));
            }
            if let Some(last) = picked.last_mut() {
                last.1 = 0;
            }
            expect((lit, picked), (vec![false, false, true], vec![(0, 0), (0, 0), (1, 1), (0, 0)]), "(lit: a face, a part vertex, a sketch point), (locations, merge scope) after clicking a face, a vertex, the point; locations after the point again")
        } },
        Row { id: "manipulators / an arrow's grab reach", live: "within 14 px across (16 no), from 4 px behind the base to the tip; nothing past the tip", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-reach");
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let b = v.display.bodies.first().cloned();
                    v.selection = b.map(|b| b.face_refs.into_iter().take(1).collect()).unwrap_or_default();
                    v.start_feature("extrude", w, cx);
                })
            })
            .unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (a, b) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, glyph) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    Some((a, if glyph > 0.0 { a + (b - a).normalize_or_zero() * glyph } else { b }))
                })
                .ok_or("no arrow")?;
            let (dir, len) = ((b - a).normalize(), (b - a).length());
            let n = dir.perp();
            let hit = |cx: &mut TestAppContext, p: glam::DVec2| cx.update(|cx| vp.read(cx).manipulator_index_at(p).is_some());
            let got = [
                hit(cx, a + dir * (len * 0.5) + n * 13.5),
                hit(cx, a + dir * (len * 0.5) + n * 16.0),
                hit(cx, a - dir * 3.5),
                hit(cx, a - dir * 6.0),
                hit(cx, b + dir * 3.0),
            ];
            expect(got, [true, false, true, false, false], "13.5 across, 16 across, 3.5 behind, 6 behind, 3 past the tip")
        } },
        Row { id: "manipulators / a click on Extrude's arrow flips it", live: "a plain click flips the direction (offset 27 -> -27, the field still 27 mm) and regenerates", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-click");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let at = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let mid = (vp.project(a)? + vp.project(b)?) * 0.5;
                    let o = vp.origin();
                    Some(gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)))
                })
                .ok_or("no arrow")?;
            let state = |cx: &mut TestAppContext| cx.update(|cx| {
                let f = &dialog.read(cx).feature;
                (f.params.bool("oppositeDirection"), f.params.expr("depth").map(|e| e.text.clone()))
            });
            let before = state(cx);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let after = state(cx);
            expect((after.0 != before.0, after.1 == before.1, cx.update(|cx| view.read(cx).edit.is_some())), (true, true, true), "flipped, depth kept, dialog open")
        } },
        Row { id: "manipulators / typing during the arrow's drag wins over later moves", live: "live2 feature-dialogs-1119 m1: \"40\" typed with the button held replaces Depth; further moves leave it; the release keeps 40", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-type");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    let mid = (a + b) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (b - a).normalize_or_zero()))
                })
                .ok_or("no arrow")?;
            let to = |k: f64| gpui_kit::point(at.x + px((along.x * 8.0 * k) as f32), at.y + px((along.y * 8.0 * k) as f32));
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            for k in 1..=3 {
                vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(k as f64), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
            }
            draw(cx, window);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("4 0");
            draw(cx, window);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            for k in 4..=6 {
                vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(k as f64), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
            }
            vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(6.0), modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            expect(cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|(t, _)| t), Some("40".to_string()), "Depth after typing 40 mid-drag, moving on and releasing")
        } },
        Row { id: "manipulators / Esc with the button held cancels the dialog", live: "live manip-feel-1118 (5): Escape while dragging the depth arrow closes the whole dialog, the feature as it was", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-esc");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    let mid = (a + b) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (b - a).normalize_or_zero()))
                })
                .ok_or("no arrow")?;
            let depth = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").and_then(|f| f.params.expr("depth").map(|e| e.text.clone()))));
            let before = depth(cx);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            for k in 1..=6 {
                let p = gpui_kit::point(at.x + px((along.x * 8.0 * k as f64) as f32), at.y + px((along.y * 8.0 * k as f64) as f32));
                vcx.simulate_event(gpui_kit::MouseMoveEvent { position: p, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
            }
            draw(cx, window);
            let dragged = cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone())) != before;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let open = cx.update(|cx| view.read(cx).edit.is_some());
            expect((dragged, open, depth(cx) == before), (true, false, true), "(the drag changed Depth, the dialog open after Esc, Extrude 1 as before)")
        } },
        Row { id: "manipulators / Fillet's handle steps its bisector offset, not the radius", live: "live manip-drag-1124: the radius is (√2 + 1) × the pointer's offset along the inward bisector, the offset stepped to the length step (0.1 mm in iso): 28.97056 = 2.41421 × 12.0, 52.38843 = × 21.7; toward the edge no less than 0.02414 mm (manip-1118b)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-fillet-drag")?;
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(a.x as f32), o.y + px(a.y as f32)), (b - a).normalize_or_zero()))
                })
                .ok_or("no fillet handle")?;
            let radius = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("radius", cx)).map(|(t, _)| t).unwrap_or_default();
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            // The first move 2.5 px out only arms the drag (live ad401-3px-one).
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: gpui_kit::point(at.x + px((along.x * 3.0) as f32), at.y + px((along.y * 3.0) as f32)), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
            let mut seen = Vec::new();
            for k in 1..=4 {
                let p = gpui_kit::point(at.x + px((along.x * 7.0 * k as f64) as f32), at.y + px((along.y * 7.0 * k as f64) as f32));
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: p, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
                draw(cx, window);
                seen.push(radius(cx));
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            let mm = |t: &String| t.trim_end_matches(" mm").parse::<f64>().ok();
            let radii: Vec<f64> = seen.iter().filter_map(mm).collect();
            let off_grid = radii.iter().filter(|v| ((*v * 10.0) - (*v * 10.0).round()).abs() > 1e-6).count();
            // The offsets r / (√2 + 1) on one decimal grid (the 5-decimal radius rounds the offset by < 1e-5).
            let offset_grid = (0..=3).any(|k| radii.iter().all(|r| {
                let o = r / (1.0 + std::f64::consts::SQRT_2) * 10f64.powi(k);
                (o - o.round()).abs() < 1e-5 * 10f64.powi(k)
            }));
            expect((radii.len(), off_grid > 0, offset_grid), (4, true, true), &format!("radii while dragging {seen:?}: off the 0.1 mm grid, their bisector offsets on one"))
        } },
        Row { id: "manipulators / a plain click on Fillet's arrow changes nothing and focuses no field", live: "live walk6-4c fillet-arrow-click (qa FEEL-FILLET-ARROW-CLICK): blue on hover; a click (no drag) neither flips nor changes the radius, no field is focused, the focus leaves the dialog", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-fillet-arrow-click")?;
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let at = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let mid = (vp.project(a)? + vp.project(b)?) * 0.5;
                    let o = vp.origin();
                    Some(gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)))
                })
                .ok_or("no fillet handle")?;
            let state = |cx: &mut TestAppContext| {
                let radius = cx.update(|cx| dialog.read(cx).input_text("radius", cx)).map(|(t, _)| t).unwrap_or_default();
                let focused = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
                (radius, focused.filter(|f| !f.starts_with("q:")))
            };
            let before = state(cx).0;
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            expect(state(cx), (before, None), "Radius and the focused number field after the click")
        } },
        Row { id: "manipulators / Fillet's handle dragged toward the edge shrinks the radius", live: "live manip-1118b, walk6-m: toward the edge the radius falls to no less than 0.02414 mm (ours grew it either way), written to 5 decimals; manip-feel-1122 F1: the Radius field focused, its text selected, during the drag and after (qa FEEL-MANIP-DRAG-DECIMALS)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-fillet-drag-in")?;
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(a.x as f32), o.y + px(a.y as f32)), (b - a).normalize_or_zero()))
                })
                .ok_or("no fillet handle")?;
            let mm = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("radius", cx)).and_then(|(t, _)| t.trim_end_matches(" mm").parse::<f64>().ok());
            let before = mm(cx).ok_or("no radius")?;
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            let mut seen = Vec::new();
            for k in 1..=6 {
                let p = gpui_kit::point(at.x - px((along.x * 6.0 * k as f64) as f32), at.y - px((along.y * 6.0 * k as f64) as f32));
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: p, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
                draw(cx, window);
                seen.push(mm(cx).unwrap_or(f64::NAN));
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            let focused = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            let five = cx.update(|cx| dialog.read(cx).input_text("radius", cx)).is_some_and(|(t, _)| t.trim_end_matches(" mm").split('.').nth(1).is_some_and(|d| (4..=5).contains(&d.len())));
            expect((seen.iter().all(|v| *v <= before && *v >= 0.0241), five, focused.as_deref().is_some_and(|f| f.ends_with("radius"))), (true, true, true), &format!("radii from {before} mm toward the edge: {seen:?}, 5 decimals, Radius focused after"))
        } },
        Row { id: "manipulators / an arrow drag lights nothing; Depth has the keyboard, its text selected", live: "live manip-feel-1118 (1, 2): nothing lights under the pointer while the arrow is dragged; Depth focused with its whole text selected, rewritten each update, and so after the release; released on the arrow it is drawn hovered (manip-feel-1122 ex-released)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-keys");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (a, b) = (vp.project(a)?, vp.project(b)?);
                    let mid = (a + b) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (b - a).normalize_or_zero()))
                })
                .ok_or("no arrow")?;
            let state = |cx: &mut TestAppContext| {
                let focused = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
                let (text, selected) = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).unwrap_or_default();
                (focused, !text.is_empty() && selected == text, cx.update(|cx| view.read(cx).hover.clone()))
            };
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            // The first move 2.5 px out only arms the drag (live ad401-3px-one).
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: gpui_kit::point(at.x + px((along.x * 3.0) as f32), at.y + px((along.y * 3.0) as f32)), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
            let mut during = Vec::new();
            let mut last = at;
            for k in 1..=6 {
                last = gpui_kit::point(at.x + px((along.x * 10.0 * k as f64) as f32), at.y + px((along.y * 10.0 * k as f64) as f32));
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: last, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
                draw(cx, window);
                during.push(state(cx));
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: last, modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            let after = state(cx);
            // Released on the arrow: drawn hovered at once, not dragged (live manip-feel-1122 ex-released, qa FEEL-MANIP-RELEASED-LOOK).
            let look = cx.update(|cx| (view.read(cx).ui.manip_hover, view.read(cx).manip_drag.is_some()));
            let want = (Some("in:depth".to_string()), true, None);
            expect((during, after, look), (vec![want.clone(); 6], want, (Some(0), false)), "(focused, Depth's whole text selected, lit) at each drag move, after the release; (the arrow hovered, dragged) after it")
        } },
        Row { id: "manipulators / an arrow drag is the pointer projected on its line; Ctrl / Alt change nothing", live: "live manip-feel-1118: Depth is the pointer projected on the arrow's line (a sideways move changes nothing), Ctrl or Alt held change nothing (Shift drags unstepped), the arrow drawn dragged (one solid blue stroke)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-projection");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along, mm_per_px) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (pa, pb) = (vp.project(a)?, vp.project(b)?);
                    let mid = (pa + pb) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero(), (b - a).length() * 1000. / (pb - pa).length()))
                })
                .ok_or("no arrow")?;
            let to = |d: f64, side: f64| gpui_kit::point(at.x + px((along.x * d - along.y * side) as f32), at.y + px((along.y * d + along.x * side) as f32));
            let depth = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx)).and_then(|(t, _)| t.split_whitespace().next()?.parse::<f64>().ok());
            let move_to = |cx: &mut TestAppContext, p, modifiers| {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: p, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers });
                draw(cx, window);
            };
            let start = depth(cx).ok_or("no Depth")?;
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            move_to(cx, to(20., 0.), Modifiers::default());
            move_to(cx, to(40., 0.), Modifiers::default());
            let plain = depth(cx).ok_or("no Depth")?;
            let dragged_look = cx.update(|cx| view.read(cx).manip_drag.is_some());
            move_to(cx, to(40., 25.), Modifiers::default());
            let sideways = depth(cx).ok_or("no Depth")?;
            move_to(cx, to(30., 0.), Modifiers::default());
            move_to(cx, to(40., 0.), Modifiers { control: true, ..Default::default() });
            let ctrl = depth(cx).ok_or("no Depth")?;
            move_to(cx, to(30., 0.), Modifiers::default());
            move_to(cx, to(40., 0.), Modifiers { alt: true, ..Default::default() });
            let alt = depth(cx).ok_or("no Depth")?;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(40., 0.), modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            let step = linear_step(mm_per_px * 0.001, 0.001) * 1000.;
            let projected = ((plain - start) - 40. * mm_per_px).abs() <= step * 0.5 + 1e-9;
            if !projected {
                return Err(format!("Depth {plain} mm after 40 px along the arrow from {start} mm: not {start} + 40 px × {mm_per_px:.4} mm/px on the {step} mm step"));
            }
            expect((dragged_look, sideways, ctrl, alt), (true, plain, plain, plain), "(the arrow drawn dragged, Depth after a 25 px sideways move, with Ctrl, with Alt; each against the plain drag's)")
        } },
        Row { id: "manipulators / a new Extrude's preview follows its dragged arrow", live: "live feel/dialogs.json (11-13): a request every 0.35-0.55 s while dragging, the last <= 0.25 s after the pointer stops; the preview is the dragged depth (qa FEEL-EXTRUDE-DRAG-PREVIEW: ours kept the 25 mm box under a 44 mm end cap)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-arrow-drag-preview");
            let top_z = cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let top = v.display.bodies.first().and_then(|b| b.face_refs.iter().filter_map(|f| v.frame_of_ref(f).filter(|fr| fr.normal.z > 0.99).map(|fr| (f.clone(), fr.origin.z))).max_by(|a, b| a.1.total_cmp(&b.1)));
                let (face, z) = top?;
                v.selection = vec![face];
                v.start_feature("extrude", w, cx);
                Some(z)
            }))
            .unwrap()
            .ok_or("no top face")?;
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (pa, pb) = (vp.project(a)?, vp.project(b)?);
                    let mid = (pa + pb) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero()))
                })
                .ok_or("no arrow")?;
            let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            for k in 1..=33 {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: to(2. * k as f64), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
                draw(cx, window);
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(66.), modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let depth = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).and_then(|(t, _)| t.split_whitespace().next()?.parse::<f64>().ok()).ok_or("no Depth")?;
            let top = cx.update(|cx| view.read(cx).display.bodies.iter().filter_map(|b| b.bounds.map(|(_, hi)| hi.z)).fold(f64::MIN, f64::max)) * 1000.;
            if depth <= 25.5 {
                return Err(format!("Depth {depth} mm after a 66 px drag up"));
            }
            let want = top_z * 1000. + depth;
            if (top - want).abs() > 0.05 {
                return Err(format!("the preview's top at {top:.2} mm, not the face's {:.2} mm + Depth {depth} mm", top_z * 1000.));
            }
            Ok(())
        } },
        Row { id: "manipulators / an arrow drag does nothing through 4 px, then takes the full distance", live: "live manip-drag-1125: the Depth unchanged through 4 px; at 5 px it jumps to the full 5 px from the press (10 -> 11.5 mm) (qa FEEL-MANIP-DEAD-ZONE: ours 25 -> 25.6 mm on 2 px)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-dead-zone");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let vp = cx.update(|cx| view.read(cx).viewport.clone());
            let (at, along, mm_per_px) = cx
                .update(|cx| {
                    let vp = vp.read(cx);
                    let &(a, b, _) = vp.manipulators.first()?;
                    let (pa, pb) = (vp.project(a)?, vp.project(b)?);
                    let mid = (pa + pb) * 0.5;
                    let o = vp.origin();
                    Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero(), (b - a).length() * 1000. / (pb - pa).length()))
                })
                .ok_or("no arrow")?;
            let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
            let depth = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx)).and_then(|(t, _)| t.split_whitespace().next()?.parse::<f64>().ok());
            let move_to = |cx: &mut TestAppContext, p| {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: p, pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
                draw(cx, window);
            };
            let start = depth(cx).ok_or("no Depth")?;
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
            move_to(cx, to(1.));
            move_to(cx, to(2.));
            let at_2 = depth(cx).ok_or("no Depth")?;
            move_to(cx, to(4.));
            let at_4 = depth(cx).ok_or("no Depth")?;
            move_to(cx, to(5.));
            let at_5 = depth(cx).ok_or("no Depth")?;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(5.), modifiers: Modifiers::default(), click_count: 1 });
            draw(cx, window);
            let step = linear_step(mm_per_px * 0.001, 0.001) * 1000.;
            let full = ((at_5 - start) - 5. * mm_per_px).abs() <= step * 0.5 + 1e-9;
            expect((at_2, at_4, full), (start, start, true), &format!("(Depth after 2 px from {start} mm, after 4 px, after 5 px {at_5} mm = the full 5 px × {mm_per_px:.4} mm/px)"))
        } },
        Row { id: "drag / the length step follows the zoom", live: "10^(round(log10(100 px in the unit)) − 2): 0.1 mm at 0.25 mm/px, 1 mm at 0.414", gap: false, check: |_| {
            let mm = 0.001;
            expect(((linear_step(0.25 * mm, mm) / mm * 1e6).round() / 1e6, (linear_step(0.414 * mm, mm) / mm * 1e6).round() / 1e6), (0.1, 1.0), "steps (mm)")
        } },
        Row { id: "drag / the angle step", live: "5° within 2° (radius ≤ 573 px), free in between: 42.4154 stays, 43.5 → 45", gap: false, check: |_| {
            expect((snap_degrees(42.4154, 300.), snap_degrees(43.5, 300.)), (42.4154, 45.0), "angles")
        } },
        Row { id: "fields / a selected entity clicked again leaves the field", live: "[Face of Extrude 2] -> [] -> [Face of Extrude 2]", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-toggle");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let edge = cx.update(|cx| view.read(cx).display.bodies.first().and_then(|b| b.edge_refs.first().cloned())).ok_or("no edge")?;
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
            let mut counts = Vec::new();
            for _ in 0..3 {
                // Each click on the edge's pick as the scene has it once the last click's preview is built (its picks
                // are rebuilt with it).
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                    let pick = v.built.as_ref().and_then(|b| b.picks.ids_for(&edge).first().copied());
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
                }))
                .unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                draw(cx, window);
                counts.push(cx.update(|cx| dialog.read(cx).feature.params.query("entities").iter().filter(|r| **r == edge).count()));
            }
            expect(counts, vec![1, 0, 1], "the edge in the field after each click")
        } },
        Row { id: "fields / a row hovered lights its entity", live: "its tooltip names the entity (\"Edge of Extrude 1\") to the chip's right; the selected orange outline turns light yellow-green (#f2ff80) while the row is hovered (live 121–181 ms after the move; ours in the next frame, no time passing); clears when the pointer leaves", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-row-hover")?;
            let edge = cx.update(|cx| dialog.read(cx).feature.params.query("entities").first().cloned()).ok_or("no edge")?;
            // The preview consumes the edge: it is drawn by the overlay of consumed picks, else by its pick's flag.
            let lit = |cx: &mut TestAppContext| cx.update(|cx| {
                let v = view.read(cx);
                let flagged = v.built.as_ref().is_some_and(|b| b.picks.ids_for(&edge).iter().any(|&id| v.viewport.read(cx).scene().states.get(id as usize).is_some_and(|s| s & noshape_render::scene::state::QUERY != 0)));
                flagged || v.ui.consumed_lines.as_ref().is_some_and(|c| c.2.contains(&edge))
            });
            let path = cx.update(|cx| dialog.read(cx).active_query.clone()).ok_or("no active field")?;
            let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("chip-{path}-0").into_boxed_str())).ok_or("no row")?;
            let before = lit(cx);
            crate::ui_script::clear_tooltip();
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: row.center(), pressed_button: None, modifiers: Modifiers::default() });
            draw(cx, window);
            let on = lit(cx);
            for _ in 0..50 {
                cx.executor().advance_clock(std::time::Duration::from_millis(10));
                draw(cx, window);
            }
            let tip = crate::ui_script::shown_tooltip().unwrap_or_default();
            if !tip.starts_with("Edge of Extrude 1") {
                return Err(format!("the row's tooltip {tip:?}"));
            }
            // To the chip's right (live2 ours-1118; FEEL-CHIP-TOOLTIP-PLACE), level with it, not under the pointer.
            let shown = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("placed-tooltip").ok_or("no tooltip drawn")?;
            if shown.left() < row.right() || shown.top() > row.bottom() || shown.bottom() < row.top() {
                return Err(format!("the tooltip at {shown:?}, the chip at {row:?}: not to its right"));
            }
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: row.center() + gpui_kit::point(px(0.), px(200.)), pressed_button: None, modifiers: Modifiers::default() });
            draw(cx, window);
            expect((before, on, lit(cx)), (false, true, false), "lit before, on the row, after leaving")
        } },
        Row { id: "fields / a row click leaves the selection as is", live: "clicking a row (not its x) keeps the field's entities; Delete and Backspace then do nothing (live2 ours-1118)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-row-click")?;
            let path = cx.update(|cx| dialog.read(cx).active_query.clone()).ok_or("no active field")?;
            let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("chip-{path}-0").into_boxed_str())).ok_or("no row")?;
            let at = row.origin + gpui_kit::point(px(20.), row.size.height / 2.);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_click(at, Modifiers::default());
            draw(cx, window);
            let clicked = cx.update(|cx| dialog.read(cx).feature.params.query("entities").len());
            keys(cx, window, &["delete", "backspace"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let keyed = cx.update(|cx| (dialog.read(cx).feature.params.query("entities").len(), view.read(cx).edit.is_some()));
            expect((clicked, keyed), (1, (1, true)), "(entities after the click, (entities, dialog open) after Delete and Backspace)")
        } },
        Row { id: "fields / a chip's x: its tooltip, a click removes the chip", live: "the x hovered: tooltip \"Delete Edge of Extrude 1\"; a click removes that chip (live2 ours-1118, qa CHIP-X-TOOLTIP)", gap: false, check: |cx| {
            let (window, _view, dialog, _) = fillet_on_an_edge(cx, "dlg-chip-x")?;
            let path = cx.update(|cx| dialog.read(cx).active_query.clone()).ok_or("no active field")?;
            let x = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("chipx-{path}-0").into_boxed_str())).ok_or("no x")?;
            crate::ui_script::clear_tooltip();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(x.center(), None, Modifiers::default());
            for _ in 0..50 {
                cx.executor().advance_clock(std::time::Duration::from_millis(10));
                draw(cx, window);
            }
            let tip = crate::ui_script::shown_tooltip().unwrap_or_default();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x.center(), Modifiers::default());
            draw(cx, window);
            let left = cx.update(|cx| dialog.read(cx).feature.params.query("entities").len());
            expect((tip.starts_with("Delete Edge of "), left), (true, 0), &format!("the x's tooltip {tip:?}, entities after its click"))
        } },
        Row { id: "fields / a click on the toolbar's Undo takes the keyboard from the field", live: "live hist25-dlg-undo-button-state: Fillet 1 reopened, its field focused; a click on the (disabled) toolbar Undo leaves no field focused, the dialog open", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-undo-blur");
            let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| dialog.read(cx).ui_focus(w, cx).is_some()).unwrap();
            let before = focused(cx);
            let bar = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("tb-undo-redo").ok_or("no toolbar Undo")?;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(bar.origin + gpui_kit::point(px(10.), px(10.)), Modifiers::default());
            draw(cx, window);
            let open = cx.update(|cx| view.read(cx).edit.is_some());
            expect((before, focused(cx), open), (true, false, true), "(field focused before, after the click, dialog open)")
        } },
        Row { id: "fields / a focused length field's step keys", live: "live2 field-keys-1118 (Extrude Depth 10): Up 11, Down 10, Ctrl+Up 10.1, Shift+Up 20.1, Alt+Up 21.1 (as plain), PageUp nothing; the text selected throughout", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "dlg-step-keys");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            let value = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx)).and_then(|(t, sel)| Some((t.split_whitespace().next()?.parse::<f64>().ok()?, sel == t)));
            let (start, _) = value(cx).ok_or("no Depth")?;
            let mut got = Vec::new();
            for k in ["up", "down", "ctrl-up", "shift-up", "alt-up", "pageup"] {
                keys(cx, window, &[k]);
                let (v, selected) = value(cx).ok_or("no Depth")?;
                got.push(((v - start) * 10.0).round() / 10.0);
                if !selected {
                    return Err(format!("after {k} the text isn't selected"));
                }
            }
            expect(got, vec![1.0, 0.0, 0.1, 10.1, 11.1, 11.1], "Depth's steps from the start (Up, Down, Ctrl+Up, Shift+Up, Alt+Up, PageUp)")
        } },
        Row { id: "fields / the wheel over a value field", live: "live2 field-keys-1118: unfocused, two notches over Depth change nothing; focused, a notch steps it 1 mm, the next the other way back", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "dlg-wheel");
            let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-depth").ok_or("no Depth field")?;
            let depth = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone()));
            let notch = |cx: &mut TestAppContext, dy: f32| {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::ScrollWheelEvent { position: field.center(), delta: gpui_kit::ScrollDelta::Lines(gpui_kit::point(0., dy)), modifiers: Modifiers::default(), ..Default::default() });
                draw(cx, window);
            };
            let before = depth(cx);
            notch(cx, 1.);
            notch(cx, 1.);
            let unfocused = depth(cx);
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            let shown = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx)).and_then(|(t, _)| t.split_whitespace().next()?.parse::<f64>().ok());
            let start = shown(cx).ok_or("no Depth text")?;
            notch(cx, 1.);
            let one = shown(cx).ok_or("no Depth text")?;
            notch(cx, -1.);
            let back = shown(cx).ok_or("no Depth text")?;
            expect((unfocused == before, ((one - start).abs() * 10.).round() / 10., back == start), (true, 1.0, true), "(unfocused unchanged, a focused notch's step, the next notch back)")
        } },
        Row { id: "fields / Tab from Radius", live: "Radius's ± button, then the checkboxes in order; Tab skips the selection fields and the dropdowns", gap: false, check: |cx| {
            let (window, _view, dialog, _) = fillet_on_an_edge(cx, "dlg-tab")?;
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
            draw(cx, window);
            let mut order = Vec::new();
            for _ in 0..6 {
                keys(cx, window, &["tab"]);
                order.push(cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap().unwrap_or_default());
            }
            let want = ["tol:radius", "cb:isAsymmetric", "cb:isPartial", "cb:isVariable", "cb:allowEdgeOverflow", "cb:smoothCorners"];
            expect(order, want.map(String::from).to_vec(), "focus after each Tab")
        } },
        Row { id: "fields / Tab with the unit list open, then ✓", live: "typing '5 mm' opens the list (mm / max / min); Tab applies the field and moves on (cs62-tolerance: '1 mm' + Tab focuses the next control); ✓ then commits (behaviours: 'Tab, then ✓ commits')", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-tab-list")?;
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["6", "space", "m", "m"]);
            let listed = cx.update(|cx| dialog.read(cx).ui_list().is_some());
            keys(cx, window, &["tab"]);
            draw(cx, window);
            let after = cx.update_window(window, |_, w, cx| (dialog.read(cx).ui_list().is_some(), dialog.read(cx).focused_control(w, cx))).unwrap();
            let ok = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-ok").ok_or("no ✓")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(ok, Modifiers::default());
            draw(cx, window);
            wait_until(cx, window, |cx| view.read(cx).edit.is_none());
            let closed = cx.update(|cx| view.read(cx).edit.is_none());
            expect((listed, after, closed), (true, (false, Some("tol:radius".to_string())), true), "the list while typing; (the list, the keyboard) after Tab; the dialog closed by one ✓")
        } },
        Row { id: "preview / not while typing; Tab sends it", live: "no preview request while typing (none for 3 s a key); Enter, Tab or leaving the field sends it", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-typing");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let height = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bounds().map(|(lo, hi)| ((hi.z - lo.z) * 1000.).round()));
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["4", "0"]);
            for _ in 0..150 {
                cx.executor().advance_clock(std::time::Duration::from_millis(20));
                draw(cx, window);
            }
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let typed = height(cx);
            keys(cx, window, &["tab"]);
            for _ in 0..25 {
                cx.executor().advance_clock(std::time::Duration::from_millis(20));
                draw(cx, window);
            }
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            expect((typed, height(cx)), (Some(10.), Some(40.)), "the body's height (mm) 3 s after typing 40, after Tab")
        } },
        Row { id: "preview / asked at the pick", live: "live 11-17 feature-dialogs: the preview is asked 113–330 ms after the pick (its round trip); ours in the frame of the pick", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-preview-asked");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let faces = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.first().map(|b| b.face_refs.len()));
            let (before_faces, before_seq) = (faces(cx), cx.update(|cx| view.read(cx).regen_seq));
            let pick = cx
                .update(|cx| {
                    let v = view.read(cx);
                    let e = v.display.bodies.first().and_then(|b| b.edge_refs.first().cloned())?;
                    v.built.as_ref().and_then(|b| b.picks.ids_for(&e).first().copied())
                })
                .ok_or("no edge pick")?;
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            let asked = cx.update(|cx| view.read(cx).regen_seq > before_seq && view.read(cx).pending.is_some());
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            expect((asked, before_faces, faces(cx)), (true, Some(6), Some(7)), "(a regeneration asked before any time passed, the block's faces before, the preview's)")
        } },
        Row { id: "preview / Linear pattern: a typed count waits for Enter", live: "live2 pattern-hole-1118: \"3\" typed into Instance count changes nothing for 3–4 s; Enter shows the preview (0.8–1.5 s on live's lane), the dialog stays open", gap: false, check: |cx| {
            use noshape_model::params::ParamValue;
            let (window, view) = block(cx, "dlg-pattern-count");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let (part, edge) = cx
                .update(|cx| {
                    let b = view.read(cx).display.bodies.first()?.clone();
                    let along_x = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| matches!((pl.first(), pl.last()), (Some(a), Some(z)) if (a[0] - z[0]).abs() > 1e-3 && (a[1] - z[1]).abs() < 1e-6 && (a[2] - z[2]).abs() < 1e-6))?.0.clone();
                    Some((Reference::Body(b.id.clone()), along_x))
                })
                .ok_or("no part or x edge")?;
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
            dialog.update(cx, |d, cx| d.set_value("entities", ParamValue::Query(vec![part]), cx));
            dialog.update(cx, |d, cx| d.set_value("directionOne", ParamValue::Query(vec![edge]), cx));
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let span = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bounds().map(|(lo, hi)| ((hi - lo).max_element() * 1000.).round()));
            let two = span(cx);
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("instanceCount", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["3"]);
            for _ in 0..150 {
                cx.executor().advance_clock(std::time::Duration::from_millis(20));
                draw(cx, window);
            }
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let typed = span(cx);
            keys(cx, window, &["enter"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let open = cx.update(|cx| view.read(cx).edit.is_some());
            expect((two, typed, span(cx), open), (Some(65.), Some(65.), Some(90.), true), "the parts' span (mm): 2 instances, 3 s after typing 3, after Enter; the dialog open")
        } },
        Row { id: "fields / after a field's menu item, one Esc cancels", live: "qa dialog-query-rclick-clear-all, fillet-chip-clear-missing: Entities to fillet › Clear all (or Clear missing references) leaves the keyboard on the page; one Esc closes the dialog (only Tab past its end leaves Esc dead)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-menu-esc")?;
            // What a field's menu item does after its action (FeatureDialog::leave_keyboard_after_menu).
            dialog.update(cx, |d, cx| {
                d.keyboard_left = true;
                cx.emit(crate::feature_dialog::DialogEvent::LeaveFocus { forward: false });
            });
            draw(cx, window);
            keys(cx, window, &["escape"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            expect(cx.update(|cx| view.read(cx).edit.is_some()), false, "the dialog open after one Esc")
        } },
        Row { id: "fields / Esc in a value field", live: "the first Esc discards the typed value and leaves the field, the dialog stays; a second Esc cancels", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-esc");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["3", "escape"]);
            let after_one = (cx.update(|cx| view.read(cx).edit.is_some()), cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone())));
            keys(cx, window, &["escape"]);
            let after_two = cx.update(|cx| view.read(cx).edit.is_some());
            expect((after_one, after_two), ((true, Some("10 mm".to_string())), false), "(open, depth) after one Esc, open after two")
        } },
        Row { id: "fields / Enter with the keyboard outside a field commits", live: "Enter with the focus outside a field commits the dialog", gap: false, check: |cx| {
            let (window, view, _dialog) = edit_extrude(cx, "dlg-enter");
            cx.update_window(window, |_, w, cx| {
                let focus = view.read(cx).focus.clone();
                w.focus(&focus, cx);
            })
            .unwrap();
            keys(cx, window, &["enter"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            expect(cx.update(|cx| view.read(cx).edit.is_some()), false, "dialog open")
        } },
        Row { id: "Derived / Select Part Studio panel: Esc and Enter", live: "with the panel open, the first Esc closes only the panel, the second cancels; the first Enter closes only the panel (live docs-import-feel-1118)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-derived-keys");
            let panel_open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).ref_picker.is_some()));
            let open_panel = |cx: &mut TestAppContext| -> Result<(), String> {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("importDerived", w, cx))).unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                draw(cx, window);
                let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
                let field = vcx.debug_bounds("ref-partStudio").ok_or("no Part Studio field")?;
                vcx.simulate_click(field.center(), Modifiers::default());
                draw(cx, window);
                Ok(())
            };
            open_panel(cx)?;
            let opened = panel_open(cx);
            keys(cx, window, &["escape"]);
            let after_one = panel_open(cx);
            keys(cx, window, &["escape"]);
            let after_two = panel_open(cx);
            open_panel(cx)?;
            keys(cx, window, &["enter"]);
            let after_enter = panel_open(cx);
            expect((opened, after_one, after_two, after_enter), (Some(true), Some(false), None, Some(false)), "panel open, after Esc, after a second Esc (None: no dialog), after Enter")
        } },
        Row { id: "Properties / Enter and Esc do nothing", live: "Enter in a text field neither applies nor closes; Esc doesn't close (clean or changed)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-props-keys");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_part_meta(b, w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let form = crate::properties_dialog::open_form().ok_or("no modal")?;
            cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.focus_field("Vendor", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["v", "enter"]);
            let open_after_enter = crate::properties_dialog::open_form().is_some() && cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap();
            keys(cx, window, &["escape"]);
            let open_after_esc = cx.update_window(window, |_, w, cx| w.has_active_dialog(cx)).unwrap();
            // Esc keeps the typed text and the keyboard (live pp467-escape-unsaved s9: Name "Lid", focused).
            let (focused, vendor) = cx.update_window(window, |_, w, cx| (form.read(cx).focused_field(w, cx), form.read(cx).values(cx).meta.vendor)).unwrap();
            expect((open_after_enter, open_after_esc, focused, vendor.as_deref()), (true, true, Some("Vendor"), Some("v")), "open after Enter, after Esc; the focused field and its text after Esc")
        } },
        Row { id: "Properties / Tab order", live: "Name, Description, Part number, Revision, Vendor, Project, Product line, Title 1-3, Not revision managed, Exclude from all BOMs (selects and read-only fields skipped)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-props-tab");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_part_meta(b, w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let form = crate::properties_dialog::open_form().ok_or("no modal")?;
            cx.update_window(window, |_, w, cx| form.update(cx, |f, cx| f.focus_field("Name", w, cx))).unwrap();
            draw(cx, window);
            let mut order = Vec::new();
            for _ in 0..11 {
                keys(cx, window, &["tab"]);
                order.push(cx.update_window(window, |_, w, cx| form.read(cx).focused_field(w, cx)).unwrap().unwrap_or("?"));
            }
            cx.update_window(window, |_, w, cx| w.close_dialog(cx)).unwrap();
            expect(order, vec!["Description", "Part number", "Revision", "Vendor", "Project", "Product line", "Title 1", "Title 2", "Title 3", "Not revision managed", "Exclude from all BOMs"], "the field after each Tab from Name")
        } },
        Row { id: "Appearance / its panel on opening", live: "220 × 400 at the graphics area's bottom left, 5 px over the list's edge, 2 px up (appearance-1123 q1: (241, 560)); the hex field focused, its text selected, uppercase without '#'; A with two decimals (1.00)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-appearance");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.edit_appearance(crate::part_studio::appearance::EditTarget::Parts(vec![b]), w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            let panel = vcx.debug_bounds("appearance-editor").ok_or("no panel")?;
            let area = cx.update(|cx| { let vp = view.read(cx).viewport.read(cx); (vp.origin(), vp.size()) });
            let (hex, alpha, focused, selected) = cx.update_window(window, |_, w, cx| {
                let e = view.read(cx).ui.appearance_edit.as_ref().unwrap();
                let h = e.hex.read(cx);
                (h.value().to_string(), e.alpha.read(cx).value().to_string(), h.focus_handle(cx).is_focused(w), h.selected_range().len() == h.value().len())
            })
            .unwrap();
            let left = (f32::from(panel.origin.x) - f32::from(area.0.x)).round();
            let bottom = (f32::from(area.0.y) + area.1.y as f32 - f32::from(panel.bottom())).round();
            let size = (f32::from(panel.size.width).round(), f32::from(panel.size.height).round());
            expect(
                (size, (left, bottom), hex.len() == 6 && hex == hex.to_uppercase() && !hex.starts_with('#'), alpha.as_str(), focused, selected),
                (by_look((220., 400.), (248., 501.)), by_look((-5., 2.), (8., 0.)), true, "1.00", true, true),
                "size, (left, bottom) in the graphics, hex uppercase without #, A, hex focused, its text selected",
            )
        } },
        Row { id: "Appearance / the part outlined while open, its new colour at once", live: "Part 1 row › Edit appearance…: the part's orange silhouette band, its faces untinted; a swatch: the part red on the next frame (38 ms), still outlined (live tools-1119 a1-appearance, a2-red; ours tinted it orange at 260 ms)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-appearance-outline");
            let looks = |cx: &mut TestAppContext| cx.update(|cx| {
                let v = view.read(cx);
                let body = v.display.bodies.first().unwrap();
                let states = &v.viewport.read(cx).scene().states;
                let faces: Vec<u32> = body.face_refs.iter().flat_map(|f| v.built.as_ref().unwrap().picks.ids_for(f).to_vec()).collect();
                let all = |flag: u32| !faces.is_empty() && faces.iter().all(|&id| states.get(id as usize).is_some_and(|s| s & flag != 0));
                let any = |flag: u32| faces.iter().any(|&id| states.get(id as usize).is_some_and(|s| s & flag != 0));
                (all(noshape_render::scene::state::BAND), any(noshape_render::scene::state::SELECTED), body.color.map(|c| (c * 100.).round() / 100.))
            });
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.selection = vec![Reference::Body(b.clone())];
                v.edit_appearance(crate::part_studio::appearance::EditTarget::Parts(vec![b]), w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let (open_band, open_tint, _) = looks(cx);
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_edit_color([255, 0, 0], w, cx))).unwrap();
            draw(cx, window);
            let red = looks(cx);
            expect((open_band, open_tint, red), (true, false, (true, false, [1., 0., 0., 1.])), "(opened: the band, a tint), (a red swatch, before the regeneration: the band, a tint, the part's colour)")
        } },
        Row { id: "Material / its panel on opening", live: "280 × 368 at the graphics area's bottom; 'Material' with ✓ / ✗, tabs Library | Custom, 'Onshape Material Library', '- None -', 'No material assigned'", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material-panel");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("material-panel").ok_or("no panel")?;
            let area = cx.update(|cx| { let vp = view.read(cx).viewport.read(cx); (vp.origin(), vp.size()) });
            let bottom = (f32::from(area.0.y) + area.1.y as f32 - f32::from(panel.bottom())).round();
            let picked = cx.update(|cx| view.read(cx).ui.material_panel.as_ref().and_then(|m| m.picked_name()));
            expect(((f32::from(panel.size.width).round(), f32::from(panel.size.height).round()), bottom, picked), (by_look((280., 368.), (294., 387.)), 0., None), "size, bottom in the graphics, the material picked")
        } },
        Row { id: "Material / the Variable tab", live: "live2 ev1213-material-variable-tab-no-variables: tabs Library | Custom | Variable, 93 px each; Variable shows one empty field 'Variable' ('#myMaterial'), no selects; ✓ disabled while it is empty: a click leaves the panel open on Variable; Esc closes it, nothing assigned", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material-variable");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let tab = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-tab-var").ok_or("no Variable tab")?;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(tab.center(), Modifiers::default());
            draw(cx, window);
            let state = cx.update(|cx| view.read(cx).material_ui_state(cx)).ok_or("no panel")?;
            let ok = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-ok").ok_or("no ✓")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(ok, Modifiers::default());
            draw(cx, window);
            let after_ok = cx.update(|cx| view.read(cx).material_ui_state(cx)).map(|s| s["tabs"][2]["selected"].clone());
            keys(cx, window, &["escape"]);
            let (open, material) = cx.update(|cx| {
                let v = view.read(cx);
                let assigned = v.studio(cx).is_some_and(|s| s.part_properties.values().any(|p| p.material.is_some()));
                (v.ui.material_panel.is_some(), assigned)
            });
            let tabs = state["tabs"].as_array().into_iter().flatten().map(|t| (t["label"].as_str().unwrap_or("").to_string(), t["selected"].as_bool() == Some(true))).collect::<Vec<_>>();
            expect(
                ((f32::from(tab.size.width) - by_look(280. / 3., 99.)).abs() < 1., tabs, state["fields"].clone(), after_ok, open, material),
                (true, vec![("Library".into(), false), ("Custom".into(), false), ("Variable".into(), true)], serde_json::json!([{ "label": "Variable", "kind": "input", "value": "", "readonly": false }]), Some(serde_json::json!(true)), false, false),
                "the tab a third of the panel (live's 93 px of 280), the tabs, the fields on Variable, still on Variable after ✓, the panel after Esc, a material assigned",
            )
        } },
        Row { id: "Material / the search and Esc", live: "the list filters as you type ('steel' left 38 rows: live's read counted the highlighted first row twice), the first highlighted; Esc closes the list only, a second Esc the dialog", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-picker").ok_or("no picker")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            keys(cx, window, &["s", "t", "e", "e", "l"]);
            let (names, active) = cx.update(|cx| (view.read(cx).material_row_names(cx), view.read(cx).ui.material_panel.as_ref().map(|m| m.active)));
            let rows = names.len();
            keys(cx, window, &["escape"]);
            let after_one = cx.update(|cx| view.read(cx).ui.material_panel.as_ref().map(|m| m.is_list_open()));
            keys(cx, window, &["escape"]);
            let after_two = cx.update(|cx| view.read(cx).ui.material_panel.is_some());
            expect((rows, active, after_one, after_two), (38, Some(0), Some(false), false), "rows for 'steel', the active row, the list after one Esc (panel open), the panel after two")
        } },
        Row { id: "Material / Esc on a search that lists nothing", live: "ma127-nomatch, -density-text: 'zzz' lists nothing; Esc, and a second Esc, change nothing: the text, the keyboard and the dialog stay", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material-nomatch");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-picker").ok_or("no picker")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            keys(cx, window, &["z", "z", "z"]);
            let text = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.material_panel.as_ref().map(|m| m.search.read(cx).value().to_string()));
            keys(cx, window, &["escape"]);
            let one = text(cx);
            keys(cx, window, &["escape"]);
            expect((one, text(cx)), (Some("zzz".into()), Some("zzz".into())), "the search after one Esc, after two (the dialog open)")
        } },
        Row { id: "Material / a pick keeps the keyboard in the search", live: "material-search-acetal-ok, material-library-pick-abs-cancel: after Enter (or a click) on a row the list closes, the search input keeps the keyboard, its text empty; typing opens the list again", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material-pick");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-picker").ok_or("no picker")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            keys(cx, window, &["a", "c", "e", "t", "a", "l", "enter"]);
            draw(cx, window);
            let state = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| {
                let m = view.read(cx).ui.material_panel.as_ref().unwrap();
                let s = m.search.read(cx);
                (m.picked_name(), m.is_list_open(), s.focus_handle(cx).is_focused(w), s.value().to_string())
            })
            .unwrap();
            let picked = state(cx);
            keys(cx, window, &["s"]);
            draw(cx, window);
            let typed = state(cx).1;
            expect((picked, typed), ((Some("Acetal (Delrin)".to_string()), false, true, String::new()), true), "(the material, the list open, the search focused, its text) after Enter; the list after typing")
        } },
        Row { id: "Material / Down and Enter pick the next match, no preview, Esc discards", live: "'alum': Down moves from Alumina Oxide to Aluminum, Enter picks it; the part's look stays; Esc closes the dialog unapplied (live2 parts-list-1118 f2-f4)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-material-down");
            let color = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.first().map(|b| b.color));
            let before = color(cx);
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                v.open_material_panel(vec![b], w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-picker").ok_or("no picker")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            keys(cx, window, &["a", "l", "u", "m"]);
            let first = cx.update(|cx| view.read(cx).material_row_names(cx).first().cloned());
            keys(cx, window, &["down", "enter"]);
            draw(cx, window);
            let picked = cx.update(|cx| view.read(cx).ui.material_panel.as_ref().and_then(|m| m.picked_name()));
            let look = color(cx) == before;
            keys(cx, window, &["escape"]);
            let after = cx.update(|cx| {
                let v = view.read(cx);
                let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                (v.ui.material_panel.is_some(), v.studio(cx).and_then(|s| s.part_properties.get(&b)).and_then(|p| p.material.clone()))
            });
            expect((first, picked, look, after), (Some("Alumina Oxide".to_string()), Some("Aluminum".to_string()), true, (false, None)), "(first match, picked, the part's look kept, (panel open, material) after Esc)")
        } },
        Row { id: "Appearance / a face's: a feature-style dialog that recolours the face at once, no feature row", live: "Add appearance to face… opens 'Face appearance 1', 220 x 401 in the feature dialogs' place, chip 'Face of Extrude 1'; a swatch recolours only that face at once; ✓ keeps it; the feature list stays as it was (live2 parts-list-1118 e1-e4)", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-face-appearance");
            let features = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.features.len()));
            let before = features(cx);
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let face = v.display.bodies[0].face_refs[0].clone();
                v.selection = vec![face.clone()];
                v.edit_appearance(crate::part_studio::appearance::EditTarget::Faces(vec![face], None), w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("appearance-editor").ok_or("no dialog")?;
            let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
            let place = (panel.origin - origin) == crate::part_studio::behaviors::feature_dialog_pos();
            let size = (f32::from(panel.size.width).round(), f32::from(panel.size.height).round());
            let state = cx.update(|cx| view.read(cx).appearance_dialog_state(cx)).ok_or("no state")?;
            let feature = &state["feature"];
            let (title, chips) = (feature["title"].as_str().map(str::to_string), feature["fields"][0]["items"].clone());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_edit_color([255, 0, 0], w, cx))).unwrap();
            draw(cx, window);
            // The first face's vertices red, another face's left to the part colour (alpha 0).
            let colors = cx.update(|cx| view.update(cx, |v, cx| {
                let b = &v.display.bodies[0];
                let (first, other) = (b.mesh.face_ranges[0].0 as usize, b.mesh.face_ranges[1].0 as usize);
                let (i0, i1) = (b.mesh.indices[first] as usize, b.mesh.indices[other] as usize);
                let id = b.id.clone();
                v.vertex_colors(cx).and_then(|m| m.get(&id).map(|c| (c[i0], c[i1][3])))
            }));
            cx.update(|cx| view.update(cx, |v, cx| v.accept_appearance(cx)));
            draw(cx, window);
            let after = (features(cx), cx.update(|cx| view.read(cx).studio(cx).map(|s| s.appearances.len())), cx.update(|cx| view.read(cx).ui.appearance_edit.is_some()));
            expect(
                (place, size, title, chips, colors, after),
                (true, by_look((220., 401.), (248., 508.)), Some("Face appearance 1".to_string()), serde_json::json!(["Face of Extrude 1"]), Some(([255, 0, 0, 255], 0)), (before, Some(1), false)),
                "(in the feature dialogs' place, size, title, chips, (the face's colour, another face's alpha) after a red swatch, (features, appearances, open) after ✓)",
            )
        } },
        Row { id: "keys / on opening the first selection field has the keyboard", live: "a new Extrude, a new Fillet and Extrude 1 opened for edit: 'Faces and sketch regions to extrude' / 'Entities to fillet' focused, no number field (live2 dialog-keys-1118)", gap: false, check: |cx| {
            let mut got = Vec::new();
            for feature in ["extrude", "fillet"] {
                let (window, view) = block(cx, &format!("dlg-open-focus-{feature}"));
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
                draw(cx, window);
                let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
                got.push(cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap());
            }
            let (window, _view, dialog) = edit_extrude(cx, "dlg-open-focus-edit");
            got.push(cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap());
            expect(got, vec![Some("q:entities".to_string()); 3], "the focused control: new Extrude, new Fillet, Extrude 1 edited")
        } },
        Row { id: "look / the first box active: blue frame on pale blue; empty and required, the title red", live: "live feature-dialogs-1117: a new Fillet opens with Entities to fillet active (border rgb(22,81,176), fill rgb(222,241,251)); with nothing picked the title is red", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-open-look");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
            let active = cx.update(|cx| dialog.read(cx).active_query.clone());
            let red = cx.update(|cx| dialog.read(cx).status.as_ref().is_some_and(crate::feature_dialog::status_reads_red));
            let (frame, fill) = by_look((gpui_kit::rgb(0x1651b0), gpui_kit::rgb(0xdef1fb)), (noshape_ui::role::accent_fill(), noshape_ui::role::surface_query()));
            expect((active.as_deref(), noshape_ui::role::accent_fill(), noshape_ui::role::surface_query(), red), (Some("entities"), frame, fill, true), "(the active box, its frame, its fill, the title red)")
        } },
        Row { id: "keys / Tab from Depth, then out of the dialog; Shift+Tab back", live: "Depth -> its ± -> Direction, Starting offset, Symmetric, Draft, Second end position -> the help link -> out of the dialog; End type, the selection field, the tabs and ✓ / ✗ skipped; Shift+Tab walks it back (live2 dialog-keys-1118 b1)", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "dlg-tab-depth");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            let mut forward = Vec::new();
            for _ in 0..8 {
                keys(cx, window, &["tab"]);
                forward.push(focused(cx));
            }
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            for _ in 0..7 {
                keys(cx, window, &["tab"]);
            }
            let mut back = Vec::new();
            for _ in 0..7 {
                keys(cx, window, &["shift-tab"]);
                back.push(focused(cx));
            }
            let stops = ["tol:depth", "cb:hasExtrudeDirection", "cb:startOffset", "cb:symmetric", "cb:hasDraft", "cb:hasSecondDirection", "help"];
            let want_forward: Vec<Option<String>> = stops.iter().map(|s| Some(s.to_string())).chain([None]).collect();
            let want_back: Vec<Option<String>> = stops.iter().rev().skip(1).map(|s| Some(s.to_string())).chain([Some("in:depth".to_string())]).collect();
            expect((forward, back), (want_forward, want_back), "(the focus after each Tab from Depth, after each Shift+Tab from the help link)")
        } },
        Row { id: "keys / Tab orders of Chamfer, Shell, Hole, Revolve, Linear and Circular pattern", live: "from the first number field, to out of the dialog: Chamfer Distance -> ± -> Tangent propagation -> help; Shell thickness -> its flip arrow -> help; Hole's size -> ± -> Start plane -> Termination (its dropdowns are stops) -> flip -> depth -> ± -> tip angle -> help; Revolve (Full revolve off) angle -> ± -> Symmetric -> Second end position -> help; Linear Distance -> Instance count -> flip -> Centered -> Second direction -> Skip instances -> help; Circular Angle -> Instance count -> flip -> Equal spacing -> Centered -> Skip instances -> help (live dialogs-1118 batches 1-3)", gap: false, check: |cx| {
            // (Feature, checkboxes set first, the field Tab starts from, the stops after it.)
            type Case = (&'static str, &'static [(&'static str, bool)], &'static str, &'static [&'static str]);
            let cases: [Case; 6] = [
                ("chamfer", &[], "width", &["tol:width", "cb:tangentPropagation"]),
                ("shell", &[], "thickness", &["flip:oppositeDirection"]),
                ("hole", &[], "holeDiameterV3", &["tol:holeDiameterV3", "sel:startStyle", "sel:endStyleV2", "flip:oppositeDirection", "in:holeDepthV3", "tol:holeDepthV3", "sel:tipAngleStyle"]),
                ("revolve", &[("fullRevolve", false)], "angle", &["tol:angle", "cb:symmetric", "cb:hasStartBound"]),
                ("linearPattern", &[], "distance", &["in:instanceCount", "flip:oppositeDirection", "cb:isCentered", "cb:hasSecondDir", "cb:skipInstances"]),
                ("circularPattern", &[], "angle", &["in:instanceCount", "flip:oppositeDirection", "cb:equalSpace", "cb:isCentered", "cb:skipInstances"]),
            ];
            let (mut got, mut want) = (Vec::new(), Vec::new());
            for (feature, bools, field, stops) in cases {
                let (window, view) = block(cx, &format!("dlg-tab-{feature}"));
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
                draw(cx, window);
                let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).ok_or("no dialog")?;
                cx.update(|cx| dialog.update(cx, |d, cx| bools.iter().for_each(|(p, b)| d.set_value(p, noshape_model::params::ParamValue::Bool(*b), cx))));
                draw(cx, window);
                cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected(field, w, cx))).unwrap();
                draw(cx, window);
                let mut walk = Vec::new();
                for _ in 0..stops.len() + 2 {
                    keys(cx, window, &["tab"]);
                    walk.push(cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap().unwrap_or_else(|| "out".into()));
                }
                got.push((feature, walk));
                want.push((feature, stops.iter().map(|s| s.to_string()).chain(["help".into(), "out".into()]).collect::<Vec<String>>()));
            }
            expect(got, want, "(feature, the focus after each Tab from its first number field)")
        } },
        Row { id: "keys / Tab after a press in the graphics walks the page, not the dialog", live: "a face picked with Extrude open: the first Tab focuses a bottom-right button, the next nothing, a later one the dialog's first field (live ev1213-extrude-face-picked-tab-twice s9-14, ev1214-hole-tab-walk-after-point-pick s29-50; the browser's own controls between them left out)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-tab-after-pick");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: glam::DVec2::new(40., 40.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            draw(cx, window);
            let kind = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"]["kind"].as_str().unwrap_or_default().to_string();
            let mut walk = vec![kind(cx)];
            for _ in 0..3 {
                keys(cx, window, &["tab"]);
                walk.push(kind(cx));
            }
            walk.push(cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap().unwrap_or_default());
            expect(walk, ["none", "other", "none", "field", "q:entities"].map(String::from).to_vec(), "focus kind: picked, then after each Tab; the control")
        } },
        Row { id: "keys / Esc after Tab has left the dialog does nothing", live: "Tab past the help link takes the keyboard out of the dialog (the page, then its header): Esc twice leaves the dialog open; a click on empty graphics, then Esc, cancels it (live dialogs-1118 batch 3)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-esc-tab-out");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            for _ in 0..8 {
                keys(cx, window, &["tab"]);
            }
            let out = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            // The state reads nothing focused, not the active selection field (live2 ev1214-session-dialog-field-feel s92).
            let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
            let out = out.or_else(|| state["focus"]["label"].as_str().map(|l| format!("state: {l}")));
            keys(cx, window, &["escape"]);
            keys(cx, window, &["escape"]);
            let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.is_some());
            let after_tab = open(cx);
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: glam::DVec2::new(40., 40.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            draw(cx, window);
            keys(cx, window, &["escape"]);
            expect((out, after_tab, open(cx)), (None, true, false), "(the focus after Tab past the help link, open after Esc ×2, open after a graphics click and Esc)")
        } },
        Row { id: "keys / Space toggles a focused checkbox", live: "Symmetric focused by Tab: Space on, Space off, the preview following (live2 dialog-keys-1118 c1)", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "dlg-space");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            for _ in 0..8 {
                if cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap().as_deref() == Some("cb:symmetric") {
                    break;
                }
                keys(cx, window, &["tab"]);
            }
            let symmetric = |cx: &mut TestAppContext| cx.update(|cx| matches!(dialog.read(cx).feature.params.get("symmetric"), Some(noshape_model::params::ParamValue::Bool(true))));
            // GPUI clicks a focused element on Space's release.
            let space = |cx: &mut TestAppContext| {
                keys(cx, window, &["space"]);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::KeyUpEvent { keystroke: gpui_kit::Keystroke::parse("space").unwrap() });
                draw(cx, window);
            };
            space(cx);
            let on = symmetric(cx);
            space(cx);
            expect((on, symmetric(cx)), (true, false), "(Symmetric after one Space, after two)")
        } },
        Row { id: "keys / a dropdown: its search box focused, Down moves, Esc changes nothing", live: "End type clicked: the list with a focused search box; Down, Down: Blind -> Up to next -> Up to face highlighted; Esc closes it, Blind kept (live2 dialog-keys-1118 c2-c3)", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "dlg-dropdown");
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-endBound").ok_or("no End type")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            let select = cx.update(|cx| dialog.read(cx).select("endBound")).ok_or("no select")?;
            let state = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| select.read(cx).open_state(w, cx).map(|(l, f)| (l.to_string(), f))).unwrap();
            let opened = state(cx);
            keys(cx, window, &["down", "down"]);
            let moved = state(cx);
            keys(cx, window, &["escape"]);
            let after = (state(cx), cx.update(|cx| dialog.read(cx).feature.params.enum_("endBound").to_string()));
            expect((opened, moved, after), (Some(("Blind".to_string(), true)), Some(("Up to face".to_string(), true)), (None, "BLIND".to_string())), "(highlighted, search focused) opened, after Down Down; (open, End type) after Esc")
        } },
        Row { id: "keys / a dropdown's text matching nothing, then Tab", live: "the text stays in its search box, no list; Tab closes it and gives the next field the keyboard, its text selected (live ap467-feature-then-fillet s26-s27)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-dropdown-nomatch")?;
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-crossSection").ok_or("no Control")?.center();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            let select = cx.update(|cx| dialog.read(cx).select("crossSection")).ok_or("no select")?;
            keys(cx, window, &["3"]);
            let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
            let f = focus(cx);
            let typed = (f["text"].as_str().map(str::to_string), f["selection"].clone(), cx.update(|cx| select.read(cx).is_open()));
            keys(cx, window, &["tab"]);
            draw(cx, window);
            let f = focus(cx);
            let after = (cx.update(|cx| select.read(cx).is_open()), cx.update(|cx| dialog.read(cx).feature.params.enum_("crossSection").to_string()), f["label"].as_str().map(str::to_string), f["all"].as_bool());
            expect((typed, after), ((Some("3".to_string()), serde_json::json!([1, 1]), true), (false, "CIRCULAR".to_string(), Some("Radius".to_string()), Some(true))), "(focus text, selection, open) after 3; (open, Control, focus label, all selected) after Tab")
        } },
        Row { id: "keys / Ctrl+Enter in a value field is Enter", live: "the dialog stays open with the value applied, as plain Enter (live2 dialog-keys-1118)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "dlg-ctrl-enter");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["1", "2", "ctrl-enter"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let depth = cx.update(|cx| dialog.read(cx).feature.params.expr("depth").map(|e| e.text.clone()));
            expect((cx.update(|cx| view.read(cx).edit.is_some()), depth), (true, Some("12 mm".to_string())), "(dialog open, Depth)")
        } },
        Row { id: "fields / an empty click changes nothing", live: "a click on empty background leaves the box's entries and the dialog as they are (live feature-dialogs-1117)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-empty-click")?;
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: glam::DVec2::new(40., 40.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let entries = cx.update(|cx| dialog.read(cx).feature.params.query("entities").len());
            expect((entries, cx.update(|cx| view.read(cx).edit.is_some())), (1, true), "entries, dialog open")
        } },
        Row { id: "fields / Radius focused, an edge click goes into the box", live: "with Radius's text focused the Entities box stays active: an edge click adds to it and takes the keyboard out of Radius (live feature-dialogs-1117)", gap: false, check: |cx| {
            let (window, view, dialog, _) = fillet_on_an_edge(cx, "dlg-radius-click")?;
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
            draw(cx, window);
            let in_radius = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let other = v.display.bodies.first().and_then(|b| b.edge_refs.get(3).cloned());
                let pick = other.and_then(|e| v.built.as_ref().and_then(|b| b.picks.ids_for(&e).first().copied()));
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let entries = cx.update(|cx| dialog.read(cx).feature.params.query("entities").len());
            let after = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            expect((entries, after == in_radius), (2, false), "entries, still in Radius")
        } },
        Row { id: "Boolean / Subtract: picks stay in Tools", live: "after switching to Subtract, Tools stays active: Part 2, then Part 1 both land in Tools; no auto-advance to Targets (live feature-dialogs-1117)", gap: false, check: |cx| {
            let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
            let (window, view) = part_studio_from(cx, "dlg-boolean-subtract", Some(starts["two-blocks"].clone()));
            wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2 && !view.read(cx).ui_busy());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("booleanBodies", w, cx))).unwrap();
            wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
            dialog.update(cx, |d, cx| d.set_value("operationType", noshape_model::ParamValue::Enum("SUBTRACTION".into()), cx));
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            for i in [1, 0] {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                    let face = v.display.bodies.get(i).and_then(|b| b.face_refs.first().cloned());
                    let pick = face.and_then(|f| v.built.as_ref().and_then(|b| b.picks.ids_for(&f).first().copied()));
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
                }))
                .unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                draw(cx, window);
            }
            let (tools, targets) = cx.update(|cx| {
                let d = dialog.read(cx);
                (d.feature.params.query("tools").len(), d.feature.params.query("targets").len())
            });
            expect((tools, targets), (2, 0), "Tools, Targets")
        } },
        Row { id: "Properties / no field has the keyboard on opening", live: "no field focused; typing does nothing until a field is clicked", gap: false, check: |cx| {
            let (window, view) = block(cx, "dlg-props");
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
                    v.open_part_meta(b, w, cx);
                })
            })
            .unwrap();
            draw(cx, window);
            let form = crate::properties_dialog::open_form().ok_or("no modal")?;
            let (field, own) = cx.update_window(window, |_, w, cx| (form.read(cx).a_field_has_focus(w, cx), form.read(cx).has_focus(w))).unwrap();
            expect((field, own), (false, true), "a field focused, the modal focused")
        } },
    ]
}

#[gpui::test]
fn the_dialogs_matrix_matches_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_dialogs_matrix_matches_live", crate::theme::set_dark) {
        return;
    }
    let rows = rows();
    let only = std::env::var("DIALOG_ROW").ok();
    let mut report = Vec::new();
    let mut moved = Vec::new();
    for r in rows.iter().filter(|r| only.as_ref().is_none_or(|o| r.id.contains(o.as_str()))) {
        let res = (r.check)(cx);
        close_windows(cx);
        let ok = res.is_ok();
        report.push(format!("{} {} (live: {}){}", if ok { "=" } else { "≠" }, r.id, r.live, res.err().map(|e| format!("\n    {e}")).unwrap_or_default()));
        if ok == r.gap {
            moved.push(r.id);
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("dialogs matrix: {matched} / {} rows match live\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "rows whose status moved (update interaction-feel.md and the row's gap): {moved:?}");
}

/// Live2 manip-feel-1118 m6: Transform › Translate by XYZ's triad sits at the centre of the parts' bounding box (std's
/// transformCopy.fs findCenter, box3dCenter), not on the top face (ours was ~24 px too high on the block).
#[gpui::test]
fn the_translate_triad_sits_at_the_parts_box_centre(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-triad");
    let (part, lo, hi) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.first().cloned().expect("the block");
        let lo = b.mesh.positions.iter().fold(glam::DVec3::splat(f64::MAX), |m, p| m.min(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)));
        let hi = b.mesh.positions.iter().fold(glam::DVec3::splat(f64::MIN), |m, p| m.max(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)));
        (Reference::Body(b.id.clone()), lo, hi)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    draw(cx, window);
    cx.update(|cx| view.update(cx, |v, cx| {
        if let Some(e) = &v.edit {
            e.dialog.update(cx, |d, _| {
                d.feature.params.set("transformType", noshape_model::params::ParamValue::Enum("TRANSLATION_3D".into()));
                d.feature.params.set("entities", noshape_model::params::ParamValue::Query(vec![part.clone()]));
            });
        }
    }));
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).current_triad(cx).map(|t| t.origin)).expect("the triad");
    let centre = (lo + hi) * 0.5;
    assert!(origin.distance(centre) < 1e-6, "triad at {origin:?}, the part's box centre {centre:?}");
}

/// Live manip-feel-1122 F2 (qa FEEL-TRANSFORM-PLANE-HANDLE, FEEL-TRIAD-RELEASE-FOCUS): Translate by XYZ's flat XY square
/// spans 20-45 px along X and Y (client MANIPULATOR_TRIAD_PLANAR_OFFSET_PX / SIDE_LENGTH_PX), the whole square grabs, a
/// drag right moves X and Y together (+40 px: 8.3 / 8.3 mm), Z stays 0, and the focus stays where it was.
#[gpui::test]
fn the_translate_triads_xy_square_drags_x_and_y_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-triad-xy");
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.first().expect("the block").id.clone()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    draw(cx, window);
    cx.update(|cx| view.update(cx, |v, cx| {
        if let Some(e) = &v.edit {
            e.dialog.update(cx, |d, _| {
                d.feature.params.set("transformType", noshape_model::params::ParamValue::Enum("TRANSLATION_3D".into()));
                d.feature.params.set("entities", noshape_model::params::ParamValue::Query(vec![part.clone()]));
            });
        }
        v.sync_manipulator(cx);
    }));
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("Transform").dialog.clone());
    let focus_before = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
    let t = cx.update(|cx| view.read(cx).current_triad(cx)).expect("the triad");
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let wpp = {
        let right = cx.update(|cx| view.read(cx).viewport.read(cx).camera.right());
        1e-3 / at(cx, t.origin + right * 1e-3).distance(at(cx, t.origin))
    };
    let segs = cx.update(|cx| view.read(cx).triad_hit_segments(&t, cx));
    let (q0, q2) = (segs[5].0, segs[5].1);
    let centre = (q0 + q2) * 0.5;
    let want = t.origin + (glam::DVec3::X + glam::DVec3::Y) * 32.5 * wpp;
    assert!(centre.distance(want) < 0.5 * wpp, "the XY square's centre {:.1} px off live's", centre.distance(want) / wpp);
    let (q1, q3) = (segs[segs.len() - 1].0, segs[segs.len() - 1].1);
    for (k, w) in [centre, centre + (q1 - centre) * 0.85, centre + (q3 - centre) * 0.85, centre + (q0 - centre) * 0.85].into_iter().enumerate() {
        let p = at(cx, w);
        let h = cx.update(|cx| view.read(cx).triad_handle_at(&t, p, cx));
        let grabs = cx.update(|cx| view.read(cx).viewport.read(cx).manipulator_at(p));
        assert!(h == Some(5) && grabs, "point {k} of the square: handle {h:?} (the XY square is 5), the viewport grabs it: {grabs}");
    }
    // (Through the viewport's event path, which moves the focus on other presses: qa FEEL-TRIAD-RELEASE-FOCUS.)
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_viewport_event(&vp, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    // The drag: live's capture is in Isometric (Shift+7), where screen right runs along X + Y.
    cx.update(|cx| {
        let vp = view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            vp.request_frame(cx);
        });
    });
    // (Screen-sized: the square's centre again at this view's scale.)
    let wpp = {
        let right = cx.update(|cx| view.read(cx).viewport.read(cx).camera.right());
        1e-3 / at(cx, t.origin + right * 1e-3).distance(at(cx, t.origin))
    };
    let from = at(cx, t.origin + (glam::DVec3::X + glam::DVec3::Y) * 32.5 * wpp);
    let to = from + glam::DVec2::new(40.0, 0.0);
    event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolDrag { position: to });
    event(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
    let mm = |cx: &mut TestAppContext, id: &str| cx.update(|cx| dialog.read(cx).feature.params.expr(id).and_then(|x| x.text.trim().trim_end_matches("mm").trim().parse::<f64>().ok())).unwrap_or(0.0);
    let (dx, dy, dz) = (mm(cx, "dx"), mm(cx, "dy"), mm(cx, "dz"));
    let focus_after = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
    assert!(dx > 1.0 && (dx - dy).abs() < 0.2 && dz == 0.0 && focus_before.is_some() && focus_after == focus_before, "+40 px right: X {dx}, Y {dy}, Z {dz} mm (live 8.3 / 8.3 / 0); the focus {focus_before:?} -> {focus_after:?}");
    // Live manip-drag-1125 part 3: Ctrl+Z in the dialog takes the whole drag back in one step.
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (ux, uy) = (mm(cx, "dx"), mm(cx, "dy"));
    assert_eq!((ux, uy), (0.0, 0.0), "after one Ctrl+Z in the dialog (dragged {dx} / {dy})");
}

/// qa HOLE-VERTICES-WORDING (live2 hm1225-holecall-topface s95): a sketch of one point clicked in the feature list
/// reads "Vertices of Sketch 2" in Hole's field, as one of several points does.
#[gpui::test]
fn a_sketch_row_in_hole_reads_vertices_for_one_point_too(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "One", "plane": "Top", "shapes": [{ "point": [[10, 10]] }] },
        { "type": "newSketch", "name": "Two", "plane": "Top", "shapes": [{ "point": [[20, 10]] }, { "point": [[30, 10]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-hole-sketch-row", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 3);
    for name in ["One", "Two"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
        draw(cx, window);
        let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == name).expect(name).feature);
        assert!(view.update(cx, |v, cx| v.pick_feature_into_dialog(sketch, cx)), "{name} goes into the field");
        let chips = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.read(cx).chip_labels("locations"));
        assert_eq!(chips, [format!("Vertices of {name}")], "{name}");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    }
}

/// Live2 pattern-hole-1118 y (qa): Hole with no point: the title's tooltip ends "[Hole] did not regenerate properly: No
/// hole points selected." (an error naming only a selection field doesn't append "A parameter value is not valid.").
#[gpui::test]
fn a_hole_without_points_says_only_that(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-hole-none");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.schedule_regen(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).status.is_some());
    draw(cx, window);
    let title = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-title").expect("the title");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(title.origin.x + px(20.), title.center().y), None, Modifiers::default());
    for _ in 0..50 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    let tip = crate::ui_script::shown_tooltip().unwrap_or_default();
    assert!(tip.ends_with("did not regenerate properly: No hole points selected."), "the title's tooltip: {tip:?}");
    // Where live puts it, wherever the pointer is on the title (live err-tip-placement-1123: the title 246, 79, 164 wide,
    // its tip 385, 80, the title's text on the same rows as ours, in a box 3 px taller; qa ERR-CHROME-TIP-PLACEMENT:
    // ours under the pointer, then 3 px low).
    let placed = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("placed-tooltip").map(|b| (f32::from(b.left() - title.right()), f32::from(b.top() - title.top())));
    let first = placed(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(title.origin.x + px(80.), title.center().y), None, Modifiers::default());
    draw(cx, window);
    assert!(first.is_some_and(|(dx, dy)| (dx + 25.).abs() <= 1. && (dy + 2.).abs() <= 1.) && placed(cx) == first, "the tip from the title's right / top: {first:?}, after a move {:?} (live -25, -2 from ours)", placed(cx));
}

/// A variable fillet's picked vertices (live fillet-variable-two-vertices-ok s7, s9): the Vertices field reads as its
/// first vertex's Radius ("Vertices" 5 mm), then each vertex's Radius (5 mm, 3 mm).
#[gpui::test]
fn a_variable_fillets_vertices_read_as_their_radii(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-fillet-vertices");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fillet dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("isVariable", ParamValue::Bool(true), cx);
        let item = |r: &str| {
            let mut it = ParamValues::default();
            it.set("vertexRadius", ParamValue::Expr(noshape_units::ExprValue::new(r)));
            it
        };
        d.set_value("vertexSettings", ParamValue::Array(vec![item("5 mm"), item("3 mm")]), cx);
    }));
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let fields = state["dialog"]["fields"].as_array().cloned().unwrap_or_default();
    let at = fields.iter().position(|f| f["label"] == "Vertices").expect("the Vertices field");
    let got: Vec<(String, String)> = fields[at..at + 3].iter().map(|f| (format!("{}:{}", f["label"].as_str().unwrap_or(""), f["kind"].as_str().unwrap_or("")), f["text"].as_str().unwrap_or("").to_string())).collect();
    let want = [("Vertices:number", "5 mm"), ("Radius:number", "5 mm"), ("Radius:number", "3 mm")].map(|(a, b)| (a.to_string(), b.to_string()));
    assert_eq!(got, want.to_vec());
}

/// Live fb55-fill-tangent s16: an edge's Continuity set to Tangency brings up its empty Adjacent faces, active and with
/// the keyboard; live's recorder then reads Edges as a selection of the entries' titles.
#[gpui::test]
fn fills_tangency_activates_the_edges_adjacent_faces(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-fill-tangency");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fill", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fill dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        let mut it = ParamValues::default();
        it.set("continuity", ParamValue::Enum("G0".into()));
        d.set_value("edges", ParamValue::Array(vec![it.clone(), it]), cx);
        d.keyboard_left = true;
        d.set_value("edges.0.continuity", ParamValue::Enum("G1".into()), cx);
    }));
    let got = cx.update(|cx| { let d = dialog.read(cx); (d.active_query.clone(), d.keyboard_left) });
    assert_eq!(got, (Some("edges.0.adjacentFaces".to_string()), false), "(active field, keyboard left the dialog)");
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let first = &state["dialog"]["fields"][0];
    assert_eq!((first["label"].as_str(), first["kind"].as_str(), first["items"][0].as_str().map(|t| t.starts_with("[Tangency]"))), (Some("Edges"), Some("query"), Some(true)), "{first}");
    // Live fb55-fill-curvature s13: the second edge's Tangency leaves the first's empty Adjacent faces active.
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("edges.1.continuity", ParamValue::Enum("G1".into()), cx)));
    assert_eq!(cx.update(|cx| dialog.read(cx).active_query.clone()).as_deref(), Some("edges.0.adjacentFaces"), "the active field after the second");
}

/// Live fl91-face-click s6: with Fill's Edges active a click on the block's top face takes nothing, not the bottom edge
/// it hides within 5 px of the pointer.
#[gpui::test]
fn a_click_on_a_face_takes_no_edge_it_hides(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-fill-face-click");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fill", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fill dialog").dialog.clone());
    draw(cx, window);
    let (at, hidden) = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        let p = glam::DVec3::new(0.011, 0.03, 0.0);
        let at = vp.project(p).expect("the bottom back edge on screen");
        let (o, d) = vp.ray(at);
        let t = (p - o).dot(d) / d.length_squared();
        (at, crate::part_studio::face_depths(&v.display, None, o, d).iter().any(|f| *f < t - 1e-3))
    });
    assert!(hidden, "the top face hides the bottom back edge at {at}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: at, modifiers: Modifiers::default() }, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let edges = cx.update(|cx| match dialog.read(cx).feature.params.0.get("edges") {
        Some(noshape_model::params::ParamValue::Array(a)) => a.len(),
        _ => 0,
    });
    assert_eq!(edges, 0, "Fill's edges after the click");
}

/// Live iso72-one-curve s8: Add Curve keeps Select face active, as the new curve's Select point field is hidden (its
/// Select point box off); an item whose selection field shows takes the focus there.
#[gpui::test]
fn add_item_keeps_the_active_field_when_the_new_items_selection_is_hidden(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-iso-add-curve");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("isoparametricCurve", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Isoparametric curve dialog").dialog.clone());
    draw(cx, window);
    assert_eq!(cx.update(|cx| dialog.read(cx).active_query.clone()).as_deref(), Some("face"), "the active field on open");
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-uvParamList").expect("the Add Curve button");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
    draw(cx, window);
    let got = cx.update(|cx| { let d = dialog.read(cx); (d.active_query.clone(), d.feature.params.0.get("uvParamList").map(|a| matches!(a, noshape_model::params::ParamValue::Array(v) if v.len() == 1))) });
    assert_eq!(got, (Some("face".to_string()), Some(true)), "(active field, one curve added)");
    // Live iso72-location-out s13: the curve's Location typed to 1.5, out of its range, turns ✓ off once applied.
    let blocked = |cx: &mut TestAppContext, t: &str| {
        cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("uvParamList.0.uvValue", w, cx))).unwrap();
        draw(cx, window);
        let typed: Vec<String> = t.chars().map(|c| c.to_string()).collect();
        keys(cx, window, &typed.iter().map(String::as_str).chain(["tab"]).collect::<Vec<_>>());
        draw(cx, window);
        cx.update(|cx| { let d = dialog.read(cx); (d.range_error(), d.ok_blocked()) })
    };
    let shown = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).row_feature().params.array("uvParamList").first().and_then(|it| it.expr("uvValue")).map(|e| e.text.clone()));
    let before = shown(cx);
    assert!(before.is_some(), "the new curve has a Location");
    assert_eq!(blocked(cx, "1.5"), (Some("uvParamList"), true), "Location 1.5");
    assert_eq!(shown(cx), before, "the preview keeps the curve's last valid Location");
    assert_eq!(blocked(cx, "0.25").0, None, "Location 0.25");
}

/// Live fl91-curvature-front s24: an edge's Curvature draws its Adjacent faces inside the Edges field (a click there
/// lands); with a second edge's Tangency, scripts name the first edge's field plainly and the second's by its order
/// (live fl91-tangent-two s28: `{"field": "Adjacent faces", "index": 0}` is the first edge's).
#[gpui::test]
fn fills_curvature_draws_the_edges_adjacent_faces(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamKind, ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-fill-adjacent-drawn");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fill", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fill dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        let mut it = ParamValues::default();
        it.set("continuity", ParamValue::Enum("G0".into()));
        d.set_value("edges", ParamValue::Array(vec![it]), cx);
        d.set_value("edges.0.continuity", ParamValue::Enum("G2".into()), cx);
    }));
    cx.run_until_parked();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("q-edges.0.adjacentFaces").is_some(), "Adjacent faces drawn");
    let names = cx.update(|cx| dialog.update(cx, |d, cx| {
        let mut it = ParamValues::default();
        it.set("continuity", ParamValue::Enum("G1".into()));
        let mut both = d.feature.params.array("edges").to_vec();
        both.push(it);
        d.set_value("edges", ParamValue::Array(both), cx);
        let Some(ParamKind::Array { item, .. }) = d.ty.params.iter().find(|p| p.id == "edges").map(|p| &p.kind) else { return vec![] };
        let adjacent = item.iter().find(|p| p.id == "adjacentFaces").expect("Adjacent faces");
        (0..2).map(|k| d.script_entry_field_name(adjacent, Some(("edges", k)))).collect::<Vec<_>>()
    }));
    assert_eq!(names, ["field:Adjacent faces", "field:Adjacent faces#1"]);
}

/// Features picked into Features to mirror list in feature list order, not click order (live mi54-feature-fillet s36):
/// Extrude 1 then Sketch 1 clicked reads Sketch 1, Extrude 1; a click on Extrude 1 again takes it out.
#[gpui::test]
fn features_to_mirror_list_in_feature_order(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = block(cx, "dlg-mirror-feature-order");
    let ids = cx.update(|cx| {
        let st = view.read(cx).studio(cx).expect("the studio");
        ["Sketch 1", "Extrude 1"].map(|n| st.features.iter().find(|f| f.name == n).map(|f| f.id).expect(n))
    });
    let [sketch, extrude] = ids.map(Reference::Feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Mirror dialog").dialog.clone());
    let got = cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("patternType", ParamValue::Enum("FEATURE".into()), cx);
        d.user_focus_query("instanceFunction");
        d.add_pick(extrude.clone(), cx);
        d.add_pick(sketch.clone(), cx);
        let both = d.feature.params.query("instanceFunction").to_vec();
        d.add_pick(extrude.clone(), cx);
        (both, d.feature.params.query("instanceFunction").to_vec())
    }));
    assert_eq!(got, (vec![sketch.clone(), extrude], vec![sketch]));
}

/// Qa VER-FEATURE-DIALOG-READ-ONLY (live ver46-version-keep-editing-view s43): a feature opened in a version shows its
/// values and checkboxes disabled, no selection field active and nothing selected; a pick or a ticked box changes
/// nothing.
#[gpui::test]
fn a_feature_opened_in_a_version_is_read_only(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = block(cx, "dlg-version-read-only");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, cx| {
            d.session.create_version("V1", "").unwrap();
            let v1 = d.session.store.list_versions().unwrap().into_iter().find(|v| v.name == "V1").unwrap().microversion;
            d.session.view_microversion(Some(v1)).unwrap();
            d.reloaded(cx);
        })
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).doc.read(cx).session.viewing.is_some()), "V1 is still shown");
    let id = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1"));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    assert!(cx.update(|cx| dialog.read(cx).read_only), "opened read-only");
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let fields = state["fields"].as_array().expect("fields");
    let field = |l: &str| fields.iter().find(|f| f["label"] == l).unwrap_or_else(|| panic!("{l}: {fields:?}"));
    assert_eq!(field("Faces and sketch regions to extrude")["active"], false);
    let shown = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(shown["selection"]["count"], 0, "its picks aren't selected");
    assert_eq!(field("Depth")["state"], "disabled");
    assert_eq!(field("Symmetric")["state"], "disabled");
    let picks = cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec());
    let after = cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("entities");
        let picked = d.add_pick(Reference::Feature(id), cx);
        d.set_value("symmetric", ParamValue::Bool(true), cx);
        (picked, d.feature.params.bool("symmetric"), d.feature.params.query("entities").to_vec())
    }));
    assert_eq!(after, (false, false, picks));
}

/// Live tg110-frame-face s10: Tag's Sketch profile (one pick) holding Extrude 1 takes Sketch 1's row beside it, in
/// feature order.
#[gpui::test]
fn a_feature_list_click_adds_beside_a_one_pick_feature_fields_pick(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-tag-list-pick");
    let (sketch, extrude) = cx.update(|cx| {
        let s = view.read(cx).studio(cx).expect("the studio");
        let id = |ty: &str| s.features.iter().find(|f| f.type_id == ty).map(|f| f.id).expect(ty);
        (id("sketch"), id("extrude"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Tag dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("sketch", noshape_model::params::ParamValue::Query(vec![Reference::Feature(extrude)]), cx)));
    cx.update(|cx| view.update(cx, |v, cx| v.pick_feature_into_dialog(sketch, cx)));
    let picks = cx.update(|cx| dialog.read(cx).feature.params.query("sketch").to_vec());
    assert_eq!(picks.len(), 2, "{picks:?}");
    assert_eq!(picks[1], Reference::Feature(extrude), "{picks:?}");
}

/// Live cl100-clear s15, cl100-col-frame s23-24: Cut list's Overrides box reads each override's title, its Column as
/// applied ("?" while it is being typed, the text after Tab).
#[gpui::test]
fn cut_list_overrides_read_each_title_from_the_applied_text(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-cut-list-overrides");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cutlist", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Cut list dialog").dialog.clone());
    draw(cx, window);
    for _ in 0..2 {
        let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-columnOverrides").expect("Add Column Override");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
        draw(cx, window);
    }
    let titles = |cx: &mut TestAppContext| {
        let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
        state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Overrides").map(|f| f["items"].clone()).expect("Overrides")
    };
    assert_eq!(titles(cx), serde_json::json!(["? = ?", "? = ?"]), "both overrides");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("columnOverrides.0.column", w, cx))).unwrap();
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("q t y");
    draw(cx, window);
    assert_eq!(titles(cx)[0], "? = ?", "while it is typed");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("tab");
    draw(cx, window);
    assert_eq!(titles(cx)[0], "qty = ?", "after Tab");
    // Live cl100-same-off: the first override on All frames reads as its Column (s35); the second override's own
    // Frames shown, the box reads as a selection of both titles (s37).
    let set = |cx: &mut TestAppContext, k: usize, id: &str, on: bool| {
        cx.update(|cx| dialog.update(cx, |d, cx| {
            use noshape_model::params::ParamValue;
            if let Some(ParamValue::Array(a)) = d.feature.params.0.get_mut("columnOverrides") {
                a[k].0.insert(id.into(), ParamValue::Bool(on));
            }
            cx.notify();
        }));
        draw(cx, window);
        let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
        state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Overrides").map(|f| f["kind"].clone()).expect("Overrides")
    };
    assert_eq!(set(cx, 0, "overrideAllFrames", true), "text", "the first override on All frames");
    assert_eq!(set(cx, 1, "sameFramesAsPrevious", false), "query", "the second override's own Frames");
    assert_eq!(titles(cx), serde_json::json!(["qty = ?", "? = ?"]));
    // Live cl100-delete-row s20: the first override's × leaves the one taking its place with its Frames active, focused,
    // though that one was "Same frames as previous" (its Frames shown once the editing logic makes it the first).
    set(cx, 1, "sameFramesAsPrevious", true);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let x = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("rm-columnOverrides-0").expect("the first override's ×");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(x.center(), Modifiers::default());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let focus = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_focus(w, cx)).unwrap().map(|f| f["label"].clone());
    let active = cx.update(|cx| dialog.read(cx).active_query.clone());
    assert_eq!((active.as_deref(), focus), (Some("columnOverrides.0.overrideFrames"), Some(serde_json::json!("Frames"))));
}

/// Live cl69-reedit-pick s15 (qa CUT-LIST-SELECT-ALL-FOCUS): with Cut list's Overrides the active field, unticking
/// Select all frames makes the Frames box it shows the active one.
#[gpui::test]
fn unticking_select_all_frames_activates_frames_over_the_overrides(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = block(cx, "dlg-cut-list-select-all");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cutlist", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Cut list dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("selectAllFrames", ParamValue::Bool(true), cx);
        d.active_query = Some("columnOverrides".into());
        d.set_value("selectAllFrames", ParamValue::Bool(false), cx);
    }));
    assert_eq!(cx.update(|cx| dialog.read(cx).active_query.clone()).as_deref(), Some("frames"));
}

/// Live tg110-col-clear s16 (qa TAG-FOCUS-AFTER-COLUMN-CLEAR): CLEAR on Tag's Additional columns while the column's
/// Value box has the keyboard takes the box away and no field is focused; Sketch profile stays the active field.
#[gpui::test]
fn clearing_a_columns_focused_box_leaves_no_field_focused(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-tag-col-clear");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Tag dialog").dialog.clone());
    draw(cx, window);
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-additionalColumns").expect("Add Column");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("additionalColumns.0.value", w, cx))).unwrap();
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| dialog.read(cx).ui_focus(w, cx)).unwrap().map(|f| f["label"].clone());
    assert_eq!(focus(cx), Some(serde_json::json!("Value")), "the Value box has the keyboard");
    let clear = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("clear-additionalColumns").expect("CLEAR");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(clear.center(), Modifiers::default());
    draw(cx, window);
    let active = cx.update(|cx| dialog.read(cx).active_query.clone());
    assert_eq!((focus(cx), active.as_deref()), (None, Some("sketch")), "(the focused field, the active field) after CLEAR");
}

/// Live iso72-equal-off s7 and cl100-clear s10: the clicked Add <item> button keeps the keyboard and reads as its array
/// ("Position", "Overrides"); an override with nothing typed reads "? = ?" and shows its Column and Value boxes.
#[gpui::test]
fn add_item_button_keeps_the_keyboard_and_an_empty_override_reads_question_marks(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-add-item-focus");
    let focus_label = |cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>| cx.update_window(window, |_, w, cx| d.read(cx).ui_focus(w, cx)).unwrap().map(|f| f["label"].clone());
    for (ty, arr, button, label) in [("isoparametricCurve", "uvParamList", "add-uvParamList", "Position"), ("cutlist", "columnOverrides", "add-columnOverrides", "Overrides")] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(ty, w, cx))).unwrap();
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        draw(cx, window);
        let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(button).expect("the Add button");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
        draw(cx, window);
        let control = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
        assert_eq!(control, Some(format!("add:{arr}")), "{ty}: the Add button has the keyboard");
        assert_eq!(focus_label(cx, &dialog), Some(serde_json::json!(label)), "{ty}: focus reads the array's name");
        if ty == "cutlist" {
            let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
            let fields = state["fields"].as_array().unwrap();
            let overrides = fields.iter().find(|f| f["label"] == "Overrides").expect("Overrides");
            assert_eq!(overrides["items"][0], "? = ?", "{overrides}");
            let texts: Vec<&str> = fields.iter().filter(|f| f["kind"] == "text").filter_map(|f| f["label"].as_str()).collect();
            assert_eq!(texts, ["Column", "Value"], "the override's boxes");
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        draw(cx, window);
    }
    // Live ec67-override s10: Edit curve's new point override comes folded (its Reference not active), under CLEAR.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("editCurve", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Edit curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("editControlPoints", noshape_model::params::ParamValue::Bool(true), cx)));
    draw(cx, window);
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-controlPointEdits").expect("Add point override");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let row = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Points overrides").cloned().expect("Points overrides");
    let active = cx.update(|cx| dialog.read(cx).active_query.clone());
    assert_eq!((row["text"].clone(), active.is_some_and(|a| a.starts_with("controlPointEdits"))), (serde_json::json!("Points overrides CLEAR 0: 0 mm;0 mm;0 mm × Add point override"), false), "{row}");
    assert_eq!(focus_label(cx, &dialog), Some(serde_json::json!("Points overrides")), "the Add button keeps the keyboard");
    // Live ec67-override s17: reopened with its control points on, Control point indices is active, not Curves.
    cx.update(|cx| dialog.update(cx, |d, _| d.active_query = Some("selectedIndices".into())));
    let focused = cx.update_window(window, |_, w, cx| {
        w.blur(cx);
        dialog.update(cx, |d, cx| d.focus_first_field(w, cx))
    })
    .unwrap();
    draw(cx, window);
    assert_eq!((focused, cx.update(|cx| dialog.read(cx).active_query.clone())), (false, Some("selectedIndices".into())));
    assert_eq!(focus_label(cx, &dialog), Some(serde_json::json!("Control point indices")));
    // Live fv51-variable-point-on-edge s17: Fillet's new point on an edge reads "[3 mm] No selections".
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fillet dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("isVariable", noshape_model::params::ParamValue::Bool(true), cx)));
    draw(cx, window);
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-pointOnEdgeSettings").expect("Add point on edge");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), Modifiers::default());
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let points = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Points on edges").cloned().expect("Points on edges");
    assert!(points["items"][0].as_str().is_some_and(|i| i.starts_with('[') && i.ends_with("] No selections")), "{points}");
    // Live s24-s27: 6 typed in its Radius leaves the row on the applied value until Enter, then "[6 mm]".
    let row = |cx: &mut TestAppContext| {
        let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
        state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Points on edges").and_then(|f| f["items"][0].as_str().map(str::to_string)).unwrap_or_default()
    };
    let applied = row(cx);
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("pointOnEdgeSettings.0.pointOnEdgeRadius", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["6"]);
    assert_eq!(row(cx), applied, "while 6 is typed");
    keys(cx, window, &["enter"]);
    assert_eq!(row(cx), "[6 mm] No selections");
}

/// A vertex the preview rounded away still picks (live fillet-variable-two-vertices-ok s7): the block's front top edge
/// filleted, Variable fillet on, a click on the edge's end corner adds that vertex of the model before the fillet to
/// Vertices.
#[gpui::test]
fn a_corner_under_a_fillets_preview_picks_into_vertices(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = block(cx, "dlg-fillet-corner");
    let (edge, corner) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        let pts: Vec<glam::DVec3> = b.mesh.vertices.iter().map(|p| glam::DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))).collect();
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        // The front top edge: its polyline at y = min, z = max.
        let e = b.mesh.edges.iter().position(|e| e.iter().all(|p| (f64::from(p[1]) - lo.y).abs() < 1e-7 && (f64::from(p[2]) - hi.z).abs() < 1e-7)).expect("the front top edge");
        (b.edge_refs[e].clone(), glam::DVec3::new(lo.x, lo.y, hi.z))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fillet dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("entities", ParamValue::Query(vec![edge]), cx);
        d.set_value("isVariable", ParamValue::Bool(true), cx);
        d.user_focus_query("vertexSettings");
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(corner)).expect("the corner on screen");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked: Vec<Reference> = cx.update(|cx| dialog.read(cx).feature.params.array("vertexSettings").iter().flat_map(|it| it.query("vertex").to_vec()).collect());
    assert!(matches!(picked.as_slice(), [Reference::Vertex(_)]), "{picked:?}");
}

/// Routing curve's Point edit type Multiple (std routingCurve.fs addMultiPointsManipulator / multiTriadManipulator,
/// live2 audit-1119 missing-commands row 4): a click on a point toggles it in Selected points; the triad sits at the
/// selected points' centre and its X arrow moves each of them by the drag, the others stay.
#[gpui::test]
fn a_routing_curves_multiple_triad_moves_the_selected_points(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-multi");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let item = || {
        let mut it = ParamValues::default();
        it.set("referenceType", ParamValue::Enum("ORIGIN".into()));
        it
    };
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("pointsEditType", ParamValue::Enum("MULTI".into()), cx);
        d.set_value("points", ParamValue::Array(vec![item(), item(), item()]), cx);
    }));
    draw(cx, window);
    // Typed in the points' fields (std's editing logic places a new point itself).
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_expr_text("points.1.dx", "40 mm", w, cx);
        d.set_expr_text("points.2.dy", "40 mm", w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let triad = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).routing_triad(cx)).expect("Multiple mode's manipulator");
    assert!(!triad(cx).shown, "no triad before a point is selected");
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let t = triad(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.triad_event(t, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    let click = |cx: &mut TestAppContext, w: glam::DVec3| {
        let position = at(cx, w);
        event(cx, ViewportEvent::ToolDown { position, modifiers: Modifiers::default(), click_count: 1 });
        event(cx, ViewportEvent::ToolUp { position, modifiers: Modifiers::default() });
    };
    let mm = 1e-3;
    let typed = cx.update(|cx| view.read(cx).routing_points(cx));
    assert!(typed.len() == 3 && typed[1].1.distance(glam::DVec3::new(40.0 * mm, 0.0, 0.0)) < 1e-9 && typed[2].1.distance(glam::DVec3::new(0.0, 40.0 * mm, 0.0)) < 1e-9, "the points typed: {typed:?}");
    click(cx, glam::DVec3::new(40.0 * mm, 0.0, 0.0));
    click(cx, glam::DVec3::new(0.0, 40.0 * mm, 0.0));
    let selected = cx.update(|cx| view.read(cx).routing_selected(cx));
    let t = triad(cx);
    assert_eq!(selected, vec![1, 2], "the two points clicked");
    assert!(t.shown && t.origin.distance(glam::DVec3::new(20.0 * mm, 20.0 * mm, 0.0)) < 1e-9, "the triad at their centre: {:?}", t.origin);
    // The X arrow's middle, dragged 30 px along it.
    let segs = cx.update(|cx| view.read(cx).triad_hit_segments(&t, cx));
    let (a, b) = (at(cx, segs[0].0), at(cx, segs[0].1));
    let (grab, dir) = ((a + b) * 0.5, (b - a).normalize());
    event(cx, ViewportEvent::ToolDown { position: grab, modifiers: Modifiers::default(), click_count: 1 });
    event(cx, ViewportEvent::ToolDrag { position: grab + dir * 30.0 });
    event(cx, ViewportEvent::ToolUp { position: grab + dir * 30.0, modifiers: Modifiers::default() });
    let pts = cx.update(|cx| view.read(cx).routing_points(cx));
    let moved = pts[1].1.x - 40.0 * mm;
    assert!(moved > 1.0 * mm, "point 1 moved along X: {pts:?}");
    assert!((pts[2].1.x - moved).abs() < 1e-9 && (pts[2].1.y - 40.0 * mm).abs() < 1e-9 && pts[1].1.y.abs() < 1e-9, "point 2 by the same X only: {pts:?}");
    assert!(pts[0].1.length() < 1e-9, "the unselected point stays: {pts:?}");
    // A second click on a selected point takes it out.
    click(cx, pts[1].1);
    assert_eq!(cx.update(|cx| view.read(cx).routing_selected(cx)), vec![2], "point 1 deselected");
}

/// std 3132 routingCurve.fs: Single mode's Previous / Next, side by side under Point edit type, step the active
/// point and wrap round (pointIndex (i ± 1 + n) % n); the points box shows the new one.
#[gpui::test]
fn a_routing_curves_previous_and_next_step_the_active_point(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_routing_curves_previous_and_next_step_the_active_point", crate::theme::set_dark) {
        return;
    }
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-next");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let item = || {
        let mut it = ParamValues::default();
        it.set("referenceType", ParamValue::Enum("ORIGIN".into()));
        it
    };
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("points", ParamValue::Array(vec![item(), item(), item()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // std's logic makes the last point added the active one; live's take starts on Point 0.
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("pointIndex", ParamValue::Expr(noshape_units::ExprValue::new("0".to_string())), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).unwrap_or_else(|| panic!("no {sel}"));
    // Live routing-btns-1121 (dialog 220 px at x 246): Previous at 249 and Next at 359, each 104 x 29.
    let (prev, next) = (at(cx, "btn-previousPoint"), at(cx, "btn-nextPoint"));
    let dlg = at(cx, "feature-dialog");
    let geom = |b: Bounds<gpui_kit::Pixels>| (f32::from(b.origin.x - dlg.origin.x).round(), f32::from(b.size.width).round(), f32::from(b.size.height).round());
    assert!(prev.origin.y == next.origin.y, "one row: {prev:?} {next:?}");
    let pair = if noshape_ui::floating() { ((8., 134., 32.), (146., 134., 32.)) } else { ((3., 104., 29.), (113., 104., 29.)) };
    assert_eq!((geom(prev), geom(next)), pair, "x / width / height in the dialog, live's 220 px wide (width {:?})", dlg.size.width);
    let active = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).shown_items("points", 3));
    assert_eq!(active(cx), vec![0], "the first point to start");
    let mut steps = Vec::new();
    for sel in ["btn-nextPoint", "btn-nextPoint", "btn-nextPoint", "btn-previousPoint"] {
        let b = at(cx, sel);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        steps.push(active(cx)[0]);
    }
    assert_eq!(steps, vec![1, 2, 0, 2], "Next twice, Next wraps to the first, Previous wraps to the last");
    // Live's states never list the pair (ui-parity routing-curve-*: Curve reference, then Points).
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let texts: Vec<String> = state["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().or(f["text"].as_str()).unwrap_or("").to_string()).collect();
    let at_ref = texts.iter().position(|t| t == "Curve reference").expect("Curve reference");
    assert_eq!(texts.get(at_ref + 1).map(String::as_str), Some("Points"), "{texts:?}");
    // Segments' Orthogonal path shares the row the same way (std orthoPrevious / orthoNext).
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("step", ParamValue::Enum("SEGMENTS".into()), cx);
        d.set_value("segmentEditType", ParamValue::Enum("ORTHOGONAL".into()), cx);
    }));
    draw(cx, window);
    let (prev, next, confirm) = (at(cx, "btn-orthoPrevious"), at(cx, "btn-orthoNext"), at(cx, "btn-confirmOrthoPath"));
    assert!(prev.origin.y == next.origin.y, "Orthogonal's Previous / Next on one row: {prev:?} {next:?}");
    assert_eq!((geom(prev), geom(next)), pair, "Orthogonal path's pair as the points'");
    assert_eq!((confirm.left(), confirm.right(), confirm.size.height), (prev.left(), next.right(), prev.size.height), "Confirm as wide as the pair");
    assert!(confirm.top() > prev.bottom(), "Confirm under them: {prev:?} {confirm:?}");
    if !noshape_ui::floating() {
        assert_eq!(f32::from(confirm.origin.y - prev.origin.y).round(), 35., "live: Confirm 35 px under Previous");
    }
    // Its pair is read, with Confirm (live rc68-orthogonal: Previous, Next, Confirm after Coordinate system).
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let buttons: Vec<&str> = state["fields"].as_array().unwrap().iter().filter(|f| f["kind"] == "other").filter_map(|f| f["text"].as_str()).collect();
    assert_eq!(buttons, vec!["Previous", "Next", "Confirm"], "the Orthogonal path's buttons in the state");
}

/// Live sel-feel (P0): a double-click on a part edge in the graphics selects it, then the second click deselects it;
/// no chain or loop is added.
#[gpui::test]
fn a_double_click_on_an_edge_selects_then_deselects_it(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dbl-edge");
    draw(cx, window);
    let (edge, pick) = cx.update(|cx| {
        let v = view.read(cx);
        let e = v.display.bodies.first().and_then(|b| b.edge_refs.first().cloned()).expect("an edge");
        let p = v.built.as_ref().and_then(|b| b.picks.ids_for(&e).first().copied()).expect("its pick");
        (e, p)
    });
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    let click = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick: Some(pick), position: glam::DVec2::new(500., 300.), modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).selection.clone())
    };
    let first = click(cx);
    clock.set(clock.get() + std::time::Duration::from_millis(200));
    let second = click(cx);
    assert_eq!((first, second), (vec![edge], Vec::new()), "the first click selects the edge alone, the second (a double-click) deselects it");
}

/// Live2 B577 dc577-dbl-vertex-and-multi: a vertex double-clicked ends with nothing selected, selected before or not;
/// a face double-clicked with an edge selected too: its first press leaves the edge, the second clears it.
#[gpui::test]
fn a_double_clicked_vertex_or_face_ends_with_nothing_selected(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dbl-vertex-multi");
    draw(cx, window);
    let (vertex, edge, face) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.first().expect("the block").clone();
        (b.vertex_refs[0].clone(), b.edge_refs[0].clone(), b.face_refs[0].clone())
    });
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(move || c.get())));
    let click = |cx: &mut TestAppContext, r: Option<&Reference>, shift: bool, after_ms: u64| {
        clock.set(clock.get() + std::time::Duration::from_millis(after_ms));
        let pick = r.map(|r| cx.update(|cx| view.read(cx).built.as_ref().and_then(|b| b.picks.ids_for(r).first().copied()).expect("its pick")));
        let position = glam::DVec2::new(if r.is_some() { 500. } else { 5. }, if r.is_some() { 300. } else { 5. });
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position, modifiers: Modifiers { shift, ..Default::default() } }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| view.read(cx).selection.clone())
    };
    assert_eq!((click(cx, Some(&vertex), false, 30_000), click(cx, Some(&vertex), false, 200)), (vec![vertex.clone()], vec![]), "an unselected vertex");
    assert_eq!(click(cx, Some(&vertex), false, 30_000), vec![vertex.clone()]);
    assert_eq!((click(cx, Some(&vertex), false, 30_000), click(cx, Some(&vertex), false, 200)), (vec![], vec![]), "a selected vertex");
    assert_eq!((click(cx, Some(&face), false, 30_000), click(cx, Some(&edge), true, 30_000)), (vec![face.clone()], vec![face.clone(), edge.clone()]));
    assert_eq!((click(cx, Some(&face), false, 30_000), click(cx, Some(&face), false, 200)), (vec![edge.clone()], vec![]), "a face double-clicked with an edge selected");
    assert_eq!(click(cx, None, false, 30_000), Vec::<Reference>::new());
}

/// Live2 routing-multi (11-19): in Multiple the triad is the full one (rings at the tips, a centre ball); a ring
/// turns only the triad, 5° near a multiple, the points staying where they are; the X arrow then moves the selected
/// points along the turned X (10.2 mm after 45° about Y: +7.2125 X, −7.2125 Z); an Edit reference puts the triad on its
/// vertex, world-aligned, and moves keep the points' own references (only dx / dy / dz change).
#[gpui::test]
fn a_routing_curves_multiple_ring_turns_only_the_triad_and_its_arrows_follow_the_turn(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-ring");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let item = || {
        let mut it = ParamValues::default();
        it.set("referenceType", ParamValue::Enum("ORIGIN".into()));
        it
    };
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("pointsEditType", ParamValue::Enum("MULTI".into()), cx);
        d.set_value("points", ParamValue::Array(vec![item(), item(), item()]), cx);
    }));
    // (std's editing logic for the new points first: it would put back offsets typed before it ran.)
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_expr_text("points.1.dx", "40 mm", w, cx);
        d.set_expr_text("points.2.dy", "40 mm", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let triad = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).routing_triad(cx)).expect("Multiple mode's manipulator");
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let t = triad(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.triad_event(t, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    let typed = cx.update(|cx| view.read(cx).routing_points(cx));
    assert!(typed.len() == 3 && typed[1].1.distance(glam::DVec3::new(0.04, 0.0, 0.0)) < 1e-9, "the points typed: {typed:?}");
    let drag = |cx: &mut TestAppContext, from: glam::DVec2, to: glam::DVec2| {
        event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
        event(cx, ViewportEvent::ToolDrag { position: from + (to - from) * 0.5 });
        event(cx, ViewportEvent::ToolDrag { position: to });
        event(cx, ViewportEvent::ToolUp { position: to, modifiers: Modifiers::default() });
    };
    let mm = 1e-3;
    for p in [glam::DVec3::new(40.0 * mm, 0.0, 0.0), glam::DVec3::new(0.0, 40.0 * mm, 0.0)] {
        let position = at(cx, p);
        event(cx, ViewportEvent::ToolDown { position, modifiers: Modifiers::default(), click_count: 1 });
        event(cx, ViewportEvent::ToolUp { position, modifiers: Modifiers::default() });
    }
    let t = triad(cx);
    assert!(t.full && t.shown && t.origin.distance(glam::DVec3::new(20.0 * mm, 20.0 * mm, 0.0)) < 1e-9, "the full triad at the two points' centre: {t:?}");
    let before = cx.update(|cx| view.read(cx).routing_points(cx));
    // The Z tip's ring (its tick's middle) turned 45° about Y: the ring's centre carried round the triad's origin.
    let segs = cx.update(|cx| view.read(cx).triad_hit_segments(&t, cx));
    let ring = (segs[8].0 + segs[8].1) * 0.5;
    let turned = t.origin + glam::DQuat::from_axis_angle(glam::DVec3::Y, 44.0f64.to_radians()) * (ring - t.origin);
    let (from, to) = (at(cx, ring), at(cx, turned));
    drag(cx, from, to);
    let t = triad(cx);
    let x = glam::DVec3::new(1.0, 0.0, -1.0).normalize();
    assert!(t.axes[0].distance(x) < 1e-9 && t.axes[1].distance(glam::DVec3::Y) < 1e-9, "the triad turned 45° about Y (44° snapped): {:?}", t.axes);
    assert_eq!(cx.update(|cx| view.read(cx).routing_points(cx)), before, "the points stay where they were");
    // The turned X arrow's middle dragged 40 px along it: both selected points move along it on the 0.1 mm step.
    let segs = cx.update(|cx| view.read(cx).triad_hit_segments(&t, cx));
    let (a, b) = (at(cx, segs[0].0), at(cx, segs[0].1));
    let grab = (a + b) * 0.5;
    drag(cx, grab, grab + (b - a).normalize() * 40.0);
    let pts = cx.update(|cx| view.read(cx).routing_points(cx));
    let moved = pts[1].1 - before[1].1;
    let along = moved.dot(x);
    assert!(along > 1.0 * mm && (along / (0.1 * mm) - (along / (0.1 * mm)).round()).abs() < 1e-4 && moved.distance(x * along) < 1e-8, "point 1 moved along the turned X on the 0.1 mm step: {moved:?}");
    assert!((pts[2].1 - before[2].1).distance(moved) < 1e-9 && pts[0].1 == before[0].1, "point 2 by the same, point 0 stays: {pts:?}");
    // Its value box: the move, selected; "10" + Enter makes it 10 mm in all, the box staying (live2 e7).
    let shown = cx.update(|cx| view.read(cx).ui.triad_box.as_ref().map(|b| (b.drag.value, b.input.is_some())));
    assert!(shown.is_some_and(|(v, field)| (v - along).abs() < 1e-9 && field), "the box after the drag: {shown:?}, moved {along}");
    keys(cx, window, &["1", "0", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pts = cx.update(|cx| view.read(cx).routing_points(cx));
    let moved = pts[1].1 - before[1].1;
    assert!(moved.distance(x * 10.0 * mm) < 1e-8 && (pts[2].1 - before[2].1).distance(moved) < 1e-8, "10 mm along the turned X in all: {moved:?}");
    let kept = cx.update(|cx| view.read(cx).ui.triad_box.as_ref().map(|b| (b.drag.value, b.input.is_some())));
    assert!(kept.is_some_and(|(v, field)| (v - 10.0 * mm).abs() < 1e-12 && field), "the box stays with 10 mm: {kept:?}");
    // An Edit reference: the triad on that vertex, world-aligned; an X drag moves the points along world X only.
    let vertex = cx.update(|cx| view.read(cx).display.bodies.first().and_then(|b| b.vertex_refs.first().cloned())).expect("a block vertex");
    let vertex_at = cx.update(|cx| view.read(cx).vertex_position(&vertex)).expect("its position");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("multiEditReference", ParamValue::Query(vec![vertex]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let t = triad(cx);
    assert!(t.origin.distance(vertex_at) < 1e-9 && t.axes == [glam::DVec3::X, glam::DVec3::Y, glam::DVec3::Z], "on the reference vertex, world-aligned: {t:?}");
    assert!(cx.update(|cx| view.read(cx).ui.triad_box.is_none()), "another Edit reference drops the value box");
    let before = cx.update(|cx| view.read(cx).routing_points(cx));
    let segs = cx.update(|cx| view.read(cx).triad_hit_segments(&t, cx));
    let (a, b) = (at(cx, segs[0].0), at(cx, segs[0].1));
    let grab = (a + b) * 0.5;
    drag(cx, grab, grab + (b - a).normalize() * 40.0);
    let pts = cx.update(|cx| view.read(cx).routing_points(cx));
    let moved = pts[1].1 - before[1].1;
    let t = triad(cx);
    assert!(moved.x > 1.0 * mm && moved.y.abs() < 1e-9 && moved.z.abs() < 1e-9 && (pts[2].1 - before[2].1).distance(moved) < 1e-9, "both points along world X: {moved:?}");
    assert!(t.origin.distance(vertex_at + moved) < 1e-9, "the triad moved with them from the vertex: {:?}", t.origin);
    let kinds = cx.update(|cx| dialog.read(cx).feature.params.array("points").iter().map(|it| it.enum_("referenceType").to_string()).collect::<Vec<_>>());
    assert_eq!(kinds, vec!["ORIGIN"; 3], "the points keep their own reference");
}

/// Live rc68-curve-input s12: Process on an edge in Curve input makes its points, and the title reads the curve's length
/// at once ("Routing curve (60 mm)").
#[gpui::test]
fn routing_process_titles_the_curve_length(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = block(cx, "dlg-routing-process");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let edge = cx.update(|cx| view.read(cx).display.bodies.first().and_then(|b| b.edge_refs.first().cloned())).expect("an edge");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("inputType", ParamValue::Enum("CURVE".into()), cx);
        d.set_value("inputCurve", ParamValue::Query(vec![edge]), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.clicked_button = Some("processInputs".into());
        cx.emit(crate::feature_dialog::DialogEvent::Changed);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let got = cx.update(|cx| { let d = dialog.read(cx); (d.feature.params.array("points").len(), d.title_text()) });
    assert!(got.0 == 5 && !got.1.contains("(0 mm)"), "(points, title): {got:?}");
}

/// Live rc68-target-length s12: ticking Target length sets it to the curve's length (std computeInitialTargetLength).
#[gpui::test]
fn routing_target_length_starts_at_the_curve_length(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-target");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    let item = || {
        let mut it = ParamValues::default();
        it.set("referenceType", ParamValue::Enum("ORIGIN".into()));
        it
    };
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("points", ParamValue::Array(vec![item(), item(), item()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_expr_text("points.1.dx", "40 mm", w, cx);
        d.set_expr_text("points.2.dy", "30 mm", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("hasTargetLength", ParamValue::Bool(true), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let got = cx.update(|cx| { let d = dialog.read(cx); (d.title_text(), d.feature.params.expr("targetLength").cloned()) });
    let len = got.1.as_ref().and_then(|e| e.cached).map_or(0.0, |q| q.value);
    assert!(len > 0.07, "(title, target length): {got:?}");
}

/// The block with a Routing curve in Multiple mode: three points at the origin, the 2nd moved 40 mm along X and the 3rd
/// 40 mm along Y, both selected (the triad at their centre).
fn routing_multi_two_selected(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, name);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let item = || {
        let mut it = ParamValues::default();
        it.set("referenceType", ParamValue::Enum("ORIGIN".into()));
        it
    };
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("pointsEditType", ParamValue::Enum("MULTI".into()), cx);
        d.set_value("points", ParamValue::Array(vec![item(), item(), item()]), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_expr_text("points.1.dx", "40 mm", w, cx);
        d.set_expr_text("points.2.dy", "40 mm", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let mm = 1e-3;
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let t = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("Multiple mode's manipulator");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.triad_event(t, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    for p in [glam::DVec3::new(40.0 * mm, 0.0, 0.0), glam::DVec3::new(0.0, 40.0 * mm, 0.0)] {
        let position = at(cx, p);
        event(cx, ViewportEvent::ToolDown { position, modifiers: Modifiers::default(), click_count: 1 });
        event(cx, ViewportEvent::ToolUp { position, modifiers: Modifiers::default() });
    }
    (window, view, dialog)
}

/// The block's face whose outward normal is `normal` (every corner at the extreme along it) and its centre.
fn block_face_centre(cx: &mut TestAppContext, view: &Entity<PartStudioView>, normal: glam::DVec3) -> (noshape_model::reference::Reference, glam::DVec3) {
    cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.first().expect("the block");
        let corners = |i: usize| {
            let (first, count) = b.mesh.face_ranges[i];
            b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| b.mesh.positions[k as usize]).map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect::<Vec<_>>()
        };
        let most = (0..b.face_refs.len()).flat_map(corners).map(|p| p.dot(normal)).fold(f64::MIN, f64::max);
        let i = (0..b.face_refs.len()).find(|&i| corners(i).iter().all(|p| (p.dot(normal) - most).abs() < 1e-9)).expect("the face");
        let ps = corners(i);
        let (lo, hi) = ps.iter().fold((glam::DVec3::MAX, glam::DVec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        // (The mesh is f32; the block's sizes are whole mm: its exact centre is the mesh's to the micrometre.)
        (b.face_refs[i].clone(), ((lo + hi) * 0.5e6).round() * 1e-6)
    })
}

/// Live2 routing-multi ball-a (11-19): Multiple's centre ball is a free move that snaps to the hovered face's
/// inference points; on the block's +X face centre the triad lands there and takes the face's frame
/// (multiRotationMatrix "[[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]"), the selected points move with it,
/// translated, and multiDx/Dy/Dz is its place from the origin; no value box.
#[gpui::test]
fn a_routing_curves_multiple_ball_snaps_to_a_faces_inference_point(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view, dialog) = routing_multi_two_selected(cx, "dlg-routing-ball");
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let t = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("Multiple mode's manipulator");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.triad_event(t, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    let start = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("the triad").origin;
    let before = cx.update(|cx| view.read(cx).routing_points(cx));
    let (face, centre) = block_face_centre(cx, &view, glam::DVec3::X);
    let ball = at(cx, start);
    event(cx, ViewportEvent::ToolDown { position: ball, modifiers: Modifiers::default(), click_count: 1 });
    assert!(cx.update(|cx| view.read(cx).triad_ball_dragged() && view.read(cx).viewport.read(cx).tool_hover), "the ball grabbed, the graphics still picked");
    let target = at(cx, centre);
    // As in the app: the viewport's pick of the face comes while the pointer the studio last heard of is the press on
    // the ball (no PointerMove during a tool drag); the drag's own position chooses the point.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.ui.pointer = Some(ball);
        v.ui.hover_pick = Some(noshape_scene::builder::PickTarget { reference: face.clone(), kind: noshape_scene::builder::PickKind::Face, anchor: None });
        v.update_inference(false, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).inference_choice().is_some());
    event(cx, ViewportEvent::ToolDrag { position: target });
    let snapped = cx.update(|cx| view.read(cx).inference_choice().map(|p| p.frame.origin)).expect("a snap point");
    assert!(snapped.distance(centre) < 1e-6, "the face centre chosen, nearest the drag's pointer: {snapped} for {centre}");
    let pts = cx.update(|cx| view.read(cx).routing_points(cx));
    let moved = centre - start;
    assert!((pts[1].1 - before[1].1).distance(moved) < 1e-8 && (pts[2].1 - before[2].1).distance(moved) < 1e-8 && pts[0].1 == before[0].1, "the selected points translated with the triad during the drag: {pts:?}, by {moved}");
    event(cx, ViewportEvent::ToolUp { position: target, modifiers: Modifiers::default() });
    let t = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("the triad");
    assert!(t.origin.distance(centre) < 1e-8 && t.axes[2].distance(glam::DVec3::X) < 1e-9, "on the face centre, its Z the face normal: {t:?}");
    let (matrix, d) = cx.update(|cx| {
        let p = &dialog.read(cx).feature.params;
        let num = |id: &str| p.expr(id).map(|x| x.text.clone()).unwrap_or_default();
        (p.get("multiRotationMatrix").cloned(), [num("multiDx"), num("multiDy"), num("multiDz")])
    });
    assert_eq!(matrix, Some(ParamValue::Text("[[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]".into())), "live's stored frame");
    let units = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.settings.units);
    let values: Vec<f64> = d.iter().map(|t| noshape_units::evaluate_as(t, noshape_units::Dim::LENGTH, &units, &noshape_units::EmptyScope).map_or(f64::NAN, |q| q.value)).collect();
    assert!((0..3).all(|i| (values[i] - centre[i]).abs() < 1e-12), "multiDx/Dy/Dz: the triad's place from the origin: {d:?}, centre {centre}");
    assert!(cx.update(|cx| view.read(cx).ui.triad_box.is_none() && !view.read(cx).viewport.read(cx).tool_hover && view.read(cx).inference_choice().is_none()), "no value box; picking and the points end with the drag");
}

/// Live ball-1119 (studios, lead 11-21): dragged by the real pointer, Multiple's ball snaps as mate-connector placement
/// (live asm-feel3-1118): over a face it takes the point within the 50 px square around the pointer, here the face's
/// corner 45 px off, else the face's centroid, and the triad turns to that point's frame; as the GPU's pick and the
/// points come, with no further move. (Ours took the point nearest where the drag began.)
#[gpui::test]
fn the_ball_dragged_onto_a_face_reaches_its_corner_from_45_px_and_turns(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _dialog) = routing_multi_two_selected(cx, "dlg-routing-ball-pointer");
    let (_, centre) = block_face_centre(cx, &view, glam::DVec3::X);
    // Looking at the +X face (30 x 10 mm, centre (40, 15, 5) mm), close enough that its other points are far from
    // the corner's.
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Right);
        vp.camera.fit_sphere(centre, 0.014, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let mm = 1e-3;
    let corner = centre + glam::DVec3::new(0.0, 15.0, 5.0) * mm;
    let k = at(cx, corner);
    let side = at(cx, corner - glam::DVec3::Z * 5.0 * mm).distance(k);
    let size = cx.update(|cx| view.read(cx).viewport.read(cx).size());
    assert!(side > 100.0, "zoomed in enough: 5 mm = {side:.1} px in a {size:?} viewport");
    // 45 px into the face along its diagonal (32 px across and down: inside the square, clear of the edges' reach).
    let inward = ((at(cx, centre) - k).normalize()) * 45.0;
    let target = k + inward;
    let start = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("the triad").origin;
    let ball = at(cx, start);
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, ball);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, ball), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).triad_ball_dragged()), "the ball grabbed");
    for i in 1..=12 {
        let p = ball + (target - ball) * (i as f64 / 12.0);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, p), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
    }
    // The pointer rests there: the GPU's pick of the face comes (each move redrew the points), then its points.
    let rest = std::time::Instant::now();
    while cx.update(|cx| view.read(cx).inference_choice().is_none() || view.read(cx).ui_busy()) && waiting(rest) {
        pointer.frames(cx, &view);
    }
    let t = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("the triad");
    let chosen = cx.update(|cx| view.read(cx).inference_choice().map(|p| p.frame.origin));
    let diag = cx.update(|cx| { let v = view.read(cx); format!("raw {:?} pick {:?} under {:?} tool_hover {} drag {} inference {}", v.ui.hover_raw.as_ref().map(|t| t.kind), v.ui.hover_pick.as_ref().map(|t| t.kind), v.viewport.read(cx).pick_under_pointer(), v.viewport.read(cx).tool_hover, v.triad_ball_dragged(), v.ui.inference.is_some()) });
    assert!(t.origin.distance(corner) < 1e-8 && t.axes[2].distance(glam::DVec3::X) < 1e-9, "on the corner 45 px off the pointer, its Z the face normal: {t:?}, chosen {chosen:?}; {diag}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, target), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let t = cx.update(|cx| view.read(cx).routing_triad(cx)).expect("the triad");
    assert!(t.origin.distance(corner) < 1e-8 && t.axes[2].distance(glam::DVec3::X) < 1e-9, "released there: {t:?}");
}

/// Live ui-parity mate-connector-shift-lock-inference (behaviours: the inference locked on the **edge**): Mate connector,
/// the pointer resting on the block's top face 6 px inside its back edge and 15 px from its corner, Shift then a click
/// takes the edge: Origin entity "Edge of Extrude 1" (edge pick reach ~6 px, live mc-infer-1122).
#[gpui::test]
fn a_shift_click_6_px_inside_an_edge_near_a_corner_takes_the_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = block(cx, "dlg-mc-shift-edge");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let at = |cx: &mut TestAppContext, x: f64, y: f64, z: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, z) * 1e-3)).expect("on screen");
    let (corner, along, centre) = (at(cx, 40., 30., 10.), at(cx, 0., 30., 10.), at(cx, 20., 15., 10.));
    let e = (along - corner).normalize();
    let mut n = DVec2::new(-e.y, e.x);
    if n.dot(centre - corner) < 0.0 {
        n = -n;
    }
    let target = corner + e * (15.0f64 * 15.0 - 36.0).sqrt() + n * 6.0;
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, centre);
    pointer.move_to(cx, &view, target);
    let lit = cx.update(|cx| view.read(cx).ui.hover_pick.as_ref().map(|t| t.kind));
    let win = pointer.window_point(cx, target);
    let shift = |m: Modifiers| gpui_kit::PlatformInput::ModifiersChanged(gpui_kit::ModifiersChangedEvent { modifiers: m, capslock: Default::default() });
    cx.update_window(window, |_, w, cx| { w.dispatch_event(shift(Modifiers::shift()), cx); }).unwrap();
    pointer.frames(cx, &view);
    let held = cx.update(|cx| view.read(cx).inference_choice().map(|p| (p.reference.clone(), p.align.clone())));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(win, Modifiers::shift());
    cx.update_window(window, |_, w, cx| { w.dispatch_event(shift(Modifiers::default()), cx); }).unwrap();
    pointer.settle(cx, &view);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Mate connector dialog").dialog.clone());
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let origin = state["fields"].as_array().unwrap().iter().find(|f| f["label"] == "Origin entity").map(|f| f["items"].clone());
    assert_eq!(origin, Some(serde_json::json!(["Edge of Extrude 1"])), "lit {lit:?} at {target:?}; the point chosen {held:?}");
}

/// Live ec499-delete-chip: with a circle in Edit curve a click on it lands on a control point, which turns Edit control
/// points on with the circle's last point (6, on the same spot as 0) in Control point indices, the circle kept; from then
/// on a click on a point adds it, a click on one that is in takes it out.
#[gpui::test]
fn a_click_on_edit_curves_control_point_chooses_it_and_the_next_ones_toggle(cx: &mut TestAppContext) {
    noshape_model::custom::register();
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[20, 15], [25, 15]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "edit-curve-points", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.sketches.is_empty());
    let circle = cx.update(|cx| {
        let sketch = view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().clone();
        let Some(noshape_model::params::ParamValue::Sketch(data)) = sketch.params.get("sketch") else { panic!("the sketch") };
        let entity = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).expect("the circle").id;
        noshape_model::reference::Reference::SketchEntity { sketch: sketch.id, entity: entity.0 }
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("editCurve", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Edit curve dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("wire", noshape_model::params::ParamValue::Query(vec![circle]), cx)));
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.zoom_fit(cx))).unwrap();
    draw(cx, window);
    let points = |cx: &gpui_kit::App| match view.read(cx).std_points(cx) {
        Some((_, noshape_model::display::FeatureManipulator::Points { points, .. } | noshape_model::display::FeatureManipulator::TogglePoints { points, .. })) => points,
        _ => Vec::new(),
    };
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && points(cx).len() == 7);
    draw(cx, window);
    let click = |cx: &mut TestAppContext, i: usize| {
        cx.update_window(window, |_, w, cx| {
            let at = view.read(cx).viewport.read(cx).project(points(cx)[i]).expect("on screen");
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: at, modifiers: Modifiers::default() }, w, cx);
            });
        })
        .unwrap();
        draw(cx, window);
    };
    let read = |cx: &gpui_kit::App| {
        let p = &dialog.read(cx).feature.params;
        let picked: Vec<String> = p.array("selectedIndices").iter().filter_map(|it| it.expr("indexValue").map(|e| e.text.clone())).collect();
        (p.bool("editControlPoints"), picked, p.query("wire").len())
    };
    for (point, picked) in [(0, vec!["6"]), (2, vec!["6", "2"]), (0, vec!["2"])] {
        click(cx, point);
        let want = (true, picked.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 1);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && read(cx) == want);
        wait_until(cx, window, |cx| points(cx).len() == 7);
        assert_eq!(cx.update(|cx| read(cx)), want, "(Edit control points, indices, curves) after a click on point {point}");
    }
}

/// Live2 ours-1118 pattern (p1audit skip-02..04): with Skip instances on, "Instances to skip" takes the instances' rings:
/// the one under the pointer lights, a click skips its instance (the item (1, 0), the preview one part fewer) and a
/// second click on it keeps it again; the seed's dot takes nothing.
#[gpui::test]
fn a_skip_ring_lights_and_a_click_skips_its_instance_then_keeps_it(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm", "operationType": "NEW" } },
        { "type": "linearPattern", "name": "Linear pattern 1", "params": { "patternType": "PART", "entities": ["part 0"], "directionOne": ["edge through [20, 0, 0]"],
            "distance": "60 mm", "instanceCount": "3", "operationType": "NEW", "skipInstances": true } }
    ] });
    let (window, view) = part_studio_from(cx, "skip-rings", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 3);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Linear pattern 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.edit_feature(id, w, cx);
        v.zoom_fit(cx);
    }))
    .unwrap();
    // (Settled first: the dialog opens on its first query, Entities.) "Instances to skip" clicked: its field takes the rings.
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the pattern's dialog").dialog.clone());
    // As the field's click: it becomes active and the keyboard leaves Entities' Tab stop for the dialog.
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("skippedInstances");
        w.focus(&gpui::Focusable::focus_handle(d, cx), cx);
        cx.notify();
    }))
    .unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).toggle_points(cx).is_some_and(|p| p.len() == 3));
    draw(cx, window);
    let shown = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.edit.as_ref().expect("the pattern's dialog").dialog.read(cx);
        (v.toggle_points(cx).map(<[_]>::len), d.active_query.clone(), v.display.feature_state(d.feature.id).map(|s| s.toggle_points.len()))
    });
    assert_eq!(shown.0, Some(3), "the rings once drawn, Instances to skip active: (rings, active field, state's points) {shown:?}");
    let at = |cx: &mut TestAppContext, index: (i64, i64)| cx.update(|cx| {
        let v = view.read(cx);
        let t = v.toggle_points(cx).unwrap().iter().find(|t| t.index == index).cloned().expect("the instance's point");
        (v.viewport.read(cx).project(glam::DVec3::from_array(t.pos)).expect("on screen"), t.seed)
    });
    let send = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        }))
        .unwrap();
        draw(cx, window);
    };
    let skipped = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = dialog.read(cx);
        d.feature.params.array("skippedInstances").iter().map(|it| (it.expr("index1").map(|e| e.text.clone()), it.expr("index2").map(|e| e.text.clone()))).collect::<Vec<_>>()
    });
    let parts = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.len());
    let ((seed, is_seed), (ring, _)) = (at(cx, (0, 0)), at(cx, (1, 0)));
    assert!(is_seed, "the seed's point");
    // Over the seed's dot nothing lights; over a ring (3 px off its centre) it does.
    send(cx, ViewportEvent::PointerMove { position: seed, modifiers: Modifiers::default() });
    assert_eq!(cx.update(|cx| view.read(cx).ui.toggle_hover), None, "the seed's dot lit");
    send(cx, ViewportEvent::PointerMove { position: ring + glam::DVec2::new(3., 0.), modifiers: Modifiers::default() });
    assert_eq!(cx.update(|cx| view.read(cx).ui.toggle_hover), Some((1, 0)), "the ring under the pointer lights");
    send(cx, ViewportEvent::Click { pick: None, position: ring, modifiers: Modifiers::default() });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((skipped(cx), parts(cx)), (vec![(Some("1".to_string()), Some("0".to_string()))], 2), "(skipped, parts) after the click");
    let rings = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.edit.as_ref().expect("the dialog").dialog.read(cx);
        (d.toggle_points_field(), v.display.feature_state(d.feature.id).map(|s| s.toggle_points.iter().filter(|t| t.selected).count()))
    });
    assert_eq!(rings, (Some("skippedInstances"), Some(1)), "(the field taking rings, skipped rings) after the click");
    let (ring, _) = at(cx, (1, 0));
    send(cx, ViewportEvent::Click { pick: None, position: ring, modifiers: Modifiers::default() });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((skipped(cx), parts(cx)), (vec![], 3), "(skipped, parts) after the second click");
    send(cx, ViewportEvent::Click { pick: None, position: seed, modifiers: Modifiers::default() });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(skipped(cx), vec![], "a click on the seed's dot skips nothing");
}

/// Live2 ev1214-session-pattern-skip-dots s38-s46: a Feature pattern of the boss along the block's edge, 13 mm x 3, its
/// (1, 0) skipped, fails, yet its instances' rings stay to click ((2, 0) skipped next makes it regenerate); the field
/// reads "Instances to skip CLEAR (1, 0) ×".
#[gpui::test]
fn a_failed_pattern_keeps_its_skip_rings(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let mut start = starts["boss-block"].clone();
    start["features"].as_array_mut().unwrap().push(serde_json::json!({ "type": "linearPattern", "name": "Linear pattern 1", "params": {
        "patternType": "FEATURE", "directionOne": ["edge through [0, -15, 0]"], "distance": "13 mm", "instanceCount": "3", "skipInstances": true } }));
    let (window, view) = part_studio_from(cx, "skip-rings-failed", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (id, boss) = cx.update(|cx| {
        let s = view.read(cx).studio(cx).unwrap();
        let id = |n: &str| s.features.iter().find(|f| f.name == n).unwrap().id;
        (id("Linear pattern 1"), id("Extrude 2"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the pattern's dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_value("instanceFunction", ParamValue::Query(vec![noshape_model::Reference::Feature(boss)]), cx);
        d.user_focus_query("skippedInstances");
        w.focus(&gpui::Focusable::focus_handle(d, cx), cx);
        cx.notify();
    }))
    .unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).toggle_points(cx).is_some_and(|p| p.len() == 3));
    cx.update(|cx| dialog.update(cx, |d, cx| d.toggle_instance((1, 0), cx)));
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let got = cx.update(|cx| {
        let s = view.read(cx).display.feature_state(id);
        (s.map(|s| s.status), s.map(|s| s.toggle_points.len()))
    });
    assert_eq!(got, (Some(noshape_model::display::FeatureStatus::Error), Some(3)), "(the pattern's state, its rings) with (1, 0) skipped");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let fields = state["dialog"]["fields"].as_array().cloned().unwrap_or_default();
    let text = fields.iter().find(|f| f["label"] == "Instances to skip").map(|f| f["text"].clone());
    assert_eq!(text, Some(serde_json::json!("Instances to skip CLEAR (1, 0) ×")), "the field's text");
}

/// Live mistake-sweep-add-no-change: the part's front face swept along its edge at x = 40 mm runs through the part, so
/// std's editing logic turns New to Add with the part as the merge scope.
#[gpui::test]
fn a_part_face_swept_along_its_edge_adds_into_the_part(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-sweep-face");
    let (part, front, edge) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let at_y0 = |i: usize| {
            let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
            b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| b.mesh.positions[k as usize][1].abs() < 1e-6)
        };
        let front = b.face_refs.iter().enumerate().find(|(i, _)| at_y0(*i)).map(|(_, r)| r.clone()).expect("the face at y = 0");
        let along = |i: usize| b.mesh.edges.get(i).is_some_and(|ps| ps.iter().all(|p| (p[0] - 0.04).abs() < 1e-6 && (p[2] - 0.01).abs() < 1e-6));
        let edge = b.edge_refs.iter().enumerate().find(|(i, _)| along(*i)).map(|(_, r)| r.clone()).expect("the edge at x = 40, z = 10 mm");
        (Reference::Body(b.id.clone()), front, edge)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sweep", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Sweep dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("profiles");
        d.add_pick(front, cx);
    }));
    // The path picked at once, before the profile's run is in (the replay's pace).
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("path");
        d.add_pick(edge, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let state = cx.update(|cx| {
        let p = &dialog.read(cx).feature.params;
        (p.enum_("operationType").to_string(), p.bool("defaultScope"), p.query("booleanScope").to_vec())
    });
    assert_eq!(state, ("ADD".to_string(), false, vec![part]), "(operation, Merge with all, merge scope)");
}

/// Live2 pattern-hole-1118 (P0): Mirror of the part across one of its side faces: the plane box reads "Face of
/// Extrude 1", the preview comes, and the mirror touching its seed turns the operation to Add with the part as the merge
/// scope (one part after ✓).
#[gpui::test]
fn a_mirror_across_a_side_face_adds_into_its_seed(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-mirror-side");
    let (part, side) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let at_x = |i: usize| {
            let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
            b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][0] - 0.04).abs() < 1e-6)
        };
        let side = b.face_refs.iter().enumerate().find(|(i, _)| at_x(*i)).map(|(_, r)| r.clone()).expect("the face at x = 40 mm");
        (Reference::Body(b.id.clone()), side)
    });
    view.update(cx, |v, _| v.selection = vec![part.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Mirror dialog").dialog.clone());
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec()), vec![part.clone()], "the selected part is the seed");
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("mirrorPlane");
        d.add_pick(side.clone(), cx);
    }));
    let label = cx.update(|cx| view.read(cx).labeler(cx)(&side));
    assert_eq!(label, "Face of Extrude 1", "the plane box's chip");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).feature.params.enum_("operationType") == "ADD");
    let state = cx.update(|cx| {
        let p = &dialog.read(cx).feature.params;
        (p.enum_("operationType").to_string(), p.bool("defaultScope"), p.query("booleanScope").to_vec())
    });
    assert_eq!(state, ("ADD".to_string(), false, vec![part]), "(operation, Merge with all, merge scope) once previewed");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count()), 1, "one part after ✓");
}

/// Live ms463-extrude-remove-scope-part-gone s36: a merge scope's part gone from the model (Extrude 1 suppressed) reads
/// "Part of Extrude 1"; one still there reads its name.
#[gpui::test]
fn a_part_gone_from_the_model_reads_its_feature(cx: &mut TestAppContext) {
    let (_window, view) = block(cx, "dlg-part-gone");
    let (here, gone) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let gone = noshape_model::reference::BodyId { feature: b.id.feature, index: b.id.index + 1 };
        (Reference::Body(b.id.clone()), Reference::Body(gone))
    });
    let labels = cx.update(|cx| {
        let label = view.read(cx).labeler(cx);
        (label(&here), label(&gone))
    });
    assert_eq!(labels, ("Part 1".to_string(), "Part of Extrude 1".to_string()));
}

/// Live ut460-vertex s33: the part's corner on the Origin clicked in Merge scope gives nothing (the Origin is hit
/// there); hs363: a corner elsewhere gives Transform's parts field the part, as an edge does (live lp226).
#[gpui::test]
fn a_parts_vertex_on_the_origin_gives_no_part_in_a_parts_field(cx: &mut TestAppContext) {
    let (_window, view) = block(cx, "dlg-vertex-part");
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let f = noshape_model::params::QueryFilter::BODY;
        let part = Some(Reference::Body(b.id.clone()));
        let at = |origin: bool| b.vertex_refs.iter().zip(&b.mesh.vertices).find(|(_, p)| (glam::Vec3::from(**p).length() < 1e-9) == origin).map(|(r, _)| r).expect("a corner");
        (v.part_for_field(at(true), f).is_some(), v.part_for_field(at(false), f) == part, v.part_for_field(&b.edge_refs[0], f) == part)
    });
    assert_eq!(got, (false, true, true), "(the corner on the Origin gives a part, another corner gives it, an edge gives it)");
}

/// Live mi54-preselect s5: Part 1 and the defaults from Origin to Right selected, Mirror's Entities to mirror takes
/// Part 1 alone (no Origin) and its Mirror plane stays empty.
/// Live mi54-face-mirror s22: a click on Right plane through the open Mirror's own preview takes the plane (it unpicks
/// it in the Mirror plane field); where the model before the feature is in front of the plane, the plane isn't taken.
#[gpui::test]
fn a_click_through_the_preview_takes_the_plane_behind_unless_the_model_is_in_front(cx: &mut TestAppContext) {
    use noshape_model::reference::DatumPlane;
    let (window, view) = block(cx, "dlg-plane-through-preview");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    draw(cx, window);
    let at = cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.camera.fit_sphere(glam::DVec3::new(0.02, 0.015, 0.005), 0.05, size.x / size.y);
        vp.request_frame(cx);
        vp.project(glam::DVec3::new(0.0, 0.005, 0.003))
    }))).expect("on screen");
    let under = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).before_plane_under(at, cx).map(|t| t.reference));
    view.update(cx, |v, _| {
        let mut shown = (*v.display).clone();
        shown.planes.iter_mut().filter(|p| p.reference == Reference::Plane(DatumPlane::Front)).for_each(|p| p.hidden = true);
        v.display = std::sync::Arc::new(shown);
        v.ui.preview_before = None;
    });
    let open = under(cx);
    view.update(cx, |v, _| v.ui.preview_before = Some(v.display.clone()));
    let behind_the_block = under(cx);
    assert_eq!((open, behind_the_block), (Some(Reference::Plane(DatumPlane::Right)), None));
}

/// Live ahc68-bnd-u s22, ahc68-bnd-v s28: Sketch 3's line crosses in front of the block's top right edge at its middle. In
/// a reopened Boundary surface a click there adds the line to the open U entry; held by the open V entry, it comes out.
#[gpui::test]
fn a_held_sketch_line_crossing_an_edge_is_clicked_off(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-bsurf-held-crossing", Some(starts["curves"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() >= 2);
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let click = |cx: &mut TestAppContext, p: [f64; 3]| {
        let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(p) * 1e-3)).expect("on screen");
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let kinds = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().expect("the Boundary surface dialog").dialog.read(cx);
        d.feature.params.array("vProfilesArray").iter().map(|it| it.query("vProfileEntities").iter().map(|r| if matches!(r, Reference::Edge(_)) { "edge" } else { "line" }).collect::<Vec<_>>()).collect::<Vec<_>>()
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("boundarySurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    click(cx, [20.0, 30.0, 10.0]);
    click(cx, [20.0, 0.0, 0.0]);
    let heading = |cx: &mut TestAppContext| {
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds("qh-vProfilesArray").expect("V profiles' heading").center();
        vcx.simulate_click(at, Modifiers::default());
        draw(cx, window);
    };
    heading(cx);
    click(cx, [0.0, 15.0, 10.0]);
    click(cx, [40.0, 15.0, 0.0]);
    assert_eq!(kinds(cx), [["line"], ["edge"]], "V profiles picked");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Boundary surface 1").expect("Boundary surface 1").id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    draw(cx, window);
    heading(cx);
    heading(cx);
    click(cx, [40.0, 15.0, 10.0]);
    assert_eq!(kinds(cx), [vec![], vec!["edge"]], "the held line comes out");
}

/// Live2 hm1222-heldline (live/psui/heldline-1222.json): Sketch 3's line ends on the block's top right edge. With Boundary
/// surface's profiles open the line lights there and up to 6 px away, the edge from 9 px off along it; held in the field
/// beside another profile it still lights.
#[gpui::test]
fn a_sketch_line_ending_on_an_edge_lights_over_it_for_a_profile(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-bsurf-line-over-edge", Some(starts["curves"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() >= 2);
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(p) * 1e-3)).expect("on screen");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("boundarySurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let meets = at(cx, [40.0, 15.0, 10.0]);
    let middle = at(cx, [20.0, 15.0, 10.0]);
    pointer.move_to(cx, &view, middle);
    let line = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(line, Some(Reference::SketchEntity { .. })), "the line's middle lights it: {line:?}");
    let lit = |cx: &mut TestAppContext| {
        [(0., 0.), (0., -4.), (0., 4.), (-6., 0.), (6., 0.), (0., -9.), (0., 9.)].map(|(x, y)| {
            pointer.move_to(cx, &view, meets + glam::DVec2::new(x, y));
            cx.update(|cx| match &view.read(cx).hover {
                h if *h == line => "line",
                Some(Reference::Edge(_)) => "edge",
                None => "none",
                _ => "other",
            })
        })
    };
    let live = ["line", "line", "line", "line", "line", "edge", "edge"];
    assert_eq!(lit(cx), live, "the field empty");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let heading = vcx.debug_bounds("qh-vProfilesArray").expect("V profiles' heading").center();
    vcx.simulate_click(heading, Modifiers::default());
    draw(cx, window);
    for p in [[20.0, 15.0, 10.0], [40.0, 15.0, 0.0]] {
        let p = at(cx, p);
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    }
    // (9 px below lies the edge of the surface ours builds from the two; live's fails.)
    assert_eq!(lit(cx)[..6], live[..6], "the line held beside an edge");
}

/// Live bs208-reedit-swap s19: a reopened Boundary surface's U profile clicked again where its preview's edge lies
/// over it unpicks it (U profiles Sketch 3's line alone); s23: another edge refills it and V profiles takes over.
#[gpui::test]
fn a_held_sketch_line_under_the_preview_is_clicked_off(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-bsurf-held-curve", Some(starts["curves"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() >= 2);
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let click = |cx: &mut TestAppContext, p: glam::DVec3| {
        let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(p)).expect("on screen");
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let profiles = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().expect("the Boundary surface dialog").dialog.read(cx);
        d.feature.params.array("uProfilesArray").iter().flat_map(|it| it.query("uProfileEntities").to_vec()).collect::<Vec<Reference>>()
    });
    let (out, other) = (glam::DVec3::new(0.02, -0.02, 0.0), glam::DVec3::new(0.02, 0.0, 0.02));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("boundarySurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    click(cx, out);
    click(cx, other);
    let both = profiles(cx);
    assert_eq!(both.len(), 2, "{both:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Boundary surface 1").expect("Boundary surface 1").id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    draw(cx, window);
    click(cx, out);
    assert_eq!(profiles(cx), both[1..].to_vec());
    // (s23: Extrude 1's edge picked into U profiles fills it again: V profiles active, the selection cleared.)
    click(cx, glam::DVec3::new(0.02, 0.0, 0.01));
    let n = profiles(cx).len();
    let (active, selected) = cx.update(|cx| (view.read(cx).edit.as_ref().expect("the dialog").dialog.read(cx).active_query.clone(), view.read(cx).selection.len()));
    assert_eq!((n, active.as_deref(), selected), (2, Some("vProfilesArray"), 0));
}

#[gpui::test]
fn a_part_mirror_leaves_a_preselected_origin_out(cx: &mut TestAppContext) {
    use noshape_model::reference::DatumPlane;
    let (window, view) = block(cx, "dlg-mirror-origin");
    let part = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        Reference::Body(b.id.clone())
    });
    let picked = vec![part.clone(), Reference::Origin, Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right)];
    view.update(cx, |v, _| v.selection = picked);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    draw(cx, window);
    let got = cx.update(|cx| {
        let p = &view.read(cx).edit.as_ref().expect("the Mirror dialog").dialog.read(cx).feature.params;
        (p.query("entities").to_vec(), p.query("mirrorPlane").len())
    });
    assert_eq!(got, (vec![part], 0), "(Entities to mirror, Mirror plane picks)");
}

/// Live qa/first-week-1125 FIRST-WEEK-PLANE: a new Plane opens Offset, 25 mm, Entities empty and ✓ disabled; the top
/// face picked, its chip "Face of Extrude 1" and ✓ enabled; one committed as Mid plane (top and bottom faces), the
/// next Plane opens on Mid plane.
#[gpui::test]
fn a_new_plane_opens_offset_25_mm_then_on_the_last_type(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-plane");
    let (top, _) = block_face_centre(cx, &view, glam::DVec3::Z);
    let (bottom, _) = block_face_centre(cx, &view, -glam::DVec3::Z);
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cPlane", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Plane dialog").dialog.clone());
        let state = cx.update(|cx| {
            let d = dialog.read(cx);
            let p = &d.feature.params;
            (p.enum_("cplaneType").to_string(), p.expr("offset").map(|e| e.text.clone()), p.query("entities").len(), d.can_submit())
        });
        (dialog, state)
    };
    let (dialog, state) = open(cx);
    assert_eq!(state, ("OFFSET".to_string(), Some("25 mm".to_string()), 0, false), "(type, offset, entities, ✓) on opening");
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("entities");
        d.add_pick(top.clone(), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let label = cx.update(|cx| view.read(cx).labeler(cx)(&top));
    assert_eq!((label.as_str(), cx.update(|cx| dialog.read(cx).can_submit())), ("Face of Extrude 1", true), "(chip, ✓) after the face");
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("cplaneType", noshape_model::ParamValue::Enum("MID_PLANE".into()), cx);
        d.user_focus_query("entities");
        d.add_pick(bottom.clone(), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let planes = cx.update(|cx| view.read(cx).display.planes.iter().filter(|p| p.name == "Plane 1").count());
    assert_eq!(planes, 1, "Plane 1 made");
    let (_, state) = open(cx);
    assert_eq!(state.0, "MID_PLANE", "the next Plane opens on the last type used");
}

/// Live qa/first-week-1125 FIRST-WEEK-TEXT-EMBOSS: a text sketch "Lbl" on the block's top face, its row selected,
/// Extrude: "Faces of Lbl", Add, Merge scope the part (not Merge with all); ✓ keeps one part, the letters raised.
#[gpui::test]
fn a_text_sketchs_extrude_on_a_part_adds_into_it(cx: &mut TestAppContext) {
    let (window, view) = part_studio_with(cx, "dlg-emboss", |path| {
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
            noshape_ops::registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
        };
        {
            let ctx = &mut noshape_ops::Ctx::new();
            noshape_ops::ui_parity::build_start(ctx, path, &serde_json::from_str::<serde_json::Value>(include_str!("../../../../tests/ui-parity/starts.json")).unwrap()["block"]).unwrap();
            let top = call(ctx, "query_entities", serde_json::json!({ "kind": "faces", "at": [[20, 15, 10]] }))["faces"][0]["id"].clone();
            let sk = call(ctx, "sketch_create", serde_json::json!({ "plane": top, "name": "Lbl" }))["sketch"].clone();
            call(ctx, "sketch_text", serde_json::json!({ "sketch": sk, "text": "Op8", "corner": [5, 10], "height": "10 mm" }));
        }
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2 && !view.read(cx).display.bodies.is_empty());
    let (sketch, part) = cx.update(|cx| {
        let d = &view.read(cx).display;
        (d.sketches.iter().find(|s| s.name == "Lbl").expect("Lbl").feature, Reference::Body(d.bodies.first().expect("the part").id.clone()))
    });
    view.update(cx, |v, _| v.selected_features = vec![sketch]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && dialog.read(cx).feature.params.enum_("operationType") == "ADD");
    let labels = cx.update(|cx| dialog.read(cx).chip_labels("entities"));
    assert_eq!(labels, vec!["Faces of Lbl".to_string()], "the selected sketch's chip");
    let state = cx.update(|cx| {
        let p = &dialog.read(cx).feature.params;
        (p.enum_("operationType").to_string(), p.bool("defaultScope"), p.query("booleanScope").to_vec())
    });
    assert_eq!(state, ("ADD".to_string(), false, vec![part]), "(operation, Merge with all, merge scope)");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count()), 1, "one part after ✓");
}

/// Live b32-ext-add-scope-pick s73 and used22-upstream-depth s40: a reopened Extrude reads its sketch as one "Faces of
/// Sketch B" chip when the sketch was picked from its row, even with one region; its one region picked on its own reads
/// "Face of Sketch A".
#[gpui::test]
fn a_reopened_extrude_reads_a_row_picked_sketch_as_its_faces(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch A", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch A region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch B", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [80, 20]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-reopen-row-sketch", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let reopened = |cx: &mut TestAppContext, name: &str| {
        let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).expect(name).id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        let labels = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).chip_labels("entities")).unwrap_or_default());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
        labels
    };
    assert_eq!(reopened(cx, "Extrude 1"), vec!["Face of Sketch A".to_string()], "its one region picked on its own");
    let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch B").expect("Sketch B").feature);
    view.update(cx, |v, _| v.selected_features = vec![sketch]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(reopened(cx, "Extrude 2"), vec!["Faces of Sketch B".to_string()], "the sketch picked from its row");
}

/// live2 ev1214-probe-missing-sketch-chips: once its sketch is deleted, a reopened Extrude whose sketch was picked from
/// its row reads ONE "Missing Faces" chip (two regions or one); a region picked on its own reads "Missing Face".
#[gpui::test]
fn a_deleted_row_picked_sketch_reads_as_one_missing_faces_chip(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch A", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch A region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch B", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [70, 10]] }, { "corner_rectangle": [[80, 0], [90, 10]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-missing-row-sketch", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let feature = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).expect(name).id);
    let reopened = |cx: &mut TestAppContext, name: &str| {
        let id = feature(cx, name);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        let labels = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).chip_labels("entities")).unwrap_or_default());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
        labels
    };
    let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch B").expect("Sketch B").feature);
    view.update(cx, |v, _| v.selected_features = vec![sketch]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(reopened(cx, "Extrude 2"), vec!["Faces of Sketch B".to_string()], "the sketch picked from its row");
    for name in ["Sketch B", "Sketch A"] {
        let id = feature(cx, name);
        cx.update(|cx| view.update(cx, |v, cx| v.delete_features(vec![id], cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    assert_eq!(
        (reopened(cx, "Extrude 2"), reopened(cx, "Extrude 1")),
        (vec!["Missing Faces".to_string()], vec!["Missing Face".to_string()]),
        "(the row-picked sketch's one chip, the region picked on its own)"
    );
    // (Its selection is the sketch, once: live s82, FEATURE "Sketch 2".)
    let id = feature(cx, "Extrude 2");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(s["selection"]["items"], serde_json::json!([{ "kind": "FEATURE", "owner": "Sketch B" }]));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    // A region picked on its own of a deleted sketch selects the sketch too (live s118: FEATURE "Sketch 1").
    let id = feature(cx, "Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(s["selection"]["items"], serde_json::json!([{ "kind": "FEATURE", "owner": "Sketch A" }]));
}

/// Live fo77r (face-of-chips-1130): every region of a sketch clicked one by one stays a "Face of Sketch N" chip each, made
/// and reopened, never merged into "Faces of"; a Thicken (as Extrude and Revolve) reopened reads its row-picked sketch as
/// "Faces of Sketch N", one region or many.
#[gpui::test]
fn reopened_region_clicks_stay_a_chip_each_and_a_thickens_row_pick_reads_its_faces(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[10, 0], [30, 20]] }] },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[50, 0], [60, 10]] }, { "corner_rectangle": [[70, 0], [80, 10]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 2 region 0", "Sketch 2 region 1"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-reopen-region-clicks", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let reopened = |cx: &mut TestAppContext, name: &str| {
        let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).expect(name).id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        let labels = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).chip_labels("entities")).unwrap_or_default());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
        labels
    };
    assert_eq!(reopened(cx, "Extrude 1"), vec!["Face of Sketch 2".to_string(), "Face of Sketch 2".to_string()], "both regions clicked");
    let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 1").expect("Sketch 1").feature);
    view.update(cx, |v, _| v.selected_features = vec![sketch]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("thicken", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(reopened(cx, "Thicken 1"), vec!["Faces of Sketch 1".to_string()], "the one-region sketch picked from its row");
}

/// Live hm0102-sk-region1 and -region4: an Extrude of a sketch picked from its row takes a region drawn there later, and
/// reads "Faces of Sketch 1" when opened again; with one of the regions clicked out it holds the other alone. One an
/// older version stored as the sketch's regions keeps those.
#[gpui::test]
fn an_extrude_of_a_sketchs_row_takes_its_later_regions(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[50, 0], [70, 10]] }, { "corner_rectangle": [[0, 50], [10, 60]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-row-sketch-later-regions", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let ids = cx.update(|cx| view.read(cx).display.sketches.iter().map(|s| s.feature).collect::<Vec<_>>());
    let (one, two) = (ids[0], ids[1]);
    let solids = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count());
    let stored = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.type_id == "extrude").map(|f| (f.id, f.params.query("entities").to_vec()))).expect("the Extrude");
    let store = |cx: &mut TestAppContext, id: noshape_model::reference::FeatureId, param: &str, value: noshape_model::ParamValue| {
        cx.update(|cx| view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.clone().update(cx, |d, cx| d.edit_studio(tab, "edit", cx, |ps| ps.feature_mut(id).expect("the feature").params.set(param, value)));
        }));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let sketch_of = |cx: &mut TestAppContext, id: noshape_model::reference::FeatureId| cx.update(|cx| view.read(cx).studio(cx).unwrap().feature(id).unwrap().params.get("sketch").unwrap().clone());

    view.update(cx, |v, _| v.selected_features = vec![one]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let (extrude, picked) = stored(cx);
    assert_eq!((picked, solids(cx)), (vec![Reference::Sketch(one)], 1), "stored as the sketch");

    // Sketch 1 gets Sketch 2's two rectangles.
    let shapes = sketch_of(cx, two);
    store(cx, one, "sketch", shapes);
    assert_eq!(solids(cx), 2, "both of its regions now");

    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone())
    };
    let accept = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    };
    let dialog = open(cx);
    assert_eq!(cx.update(|cx| dialog.read(cx).chip_labels("entities")), vec!["Faces of Sketch 1".to_string()]);
    let regions = cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec());
    assert_eq!(regions.len(), 2, "the dialog holds its regions: {regions:?}");
    accept(cx);
    assert_eq!(stored(cx).1, vec![Reference::Sketch(one)], "\u{2713} keeps the sketch");

    let dialog = open(cx);
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(regions[..1].to_vec()), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| dialog.read(cx).chip_labels("entities")), vec!["Face of Sketch 1".to_string()]);
    accept(cx);
    assert_eq!((stored(cx).1, solids(cx)), (regions[..1].to_vec(), 1), "one region clicked out");

    // (An older version's Extrude: both regions, and the sketch they came from.)
    store(cx, extrude, "entities", noshape_model::ParamValue::Query(regions.clone()));
    store(cx, extrude, noshape_model::features::solid::GROUPED_SKETCHES_PARAM, noshape_model::ParamValue::Text(one.0.to_string()));
    open(cx);
    accept(cx);
    assert_eq!(stored(cx).1, regions, "an older version's stays its regions");
}

/// Live hm1224-thinmass s173 (hm1218-thinreach s485 too) and hm1226-strip-region: in Extrude's field a strip between two
/// sketch lines on a block's top, 3.05 px wide, is all under its lines, and a click on its middle takes the region around
/// it; 4.08 px wide or more, the strip. A strip with nothing around it is taken at any width.
#[gpui::test]
fn a_strip_its_lines_cover_gives_the_region_around_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [50, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 15, 15]", "shapes": [{ "corner_rectangle": [[0, 0], [50, 1]] }] },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [90, 1]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-covered-strip", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 3);
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    // (The strip's middle, its width on screen, the area taken in mm².)
    for (at, px, area) in [([25., 0.5, 15.], 3.05, 1450.), ([25., 0.5, 15.], 4.08, 50.), ([25., 0.5, 15.], 5.14, 50.), ([25., 0.5, 15.], 12.0, 50.), ([75., 0.5, 0.], 3.05, 30.), ([75., 0.5, 0.], 12.0, 30.)] {
        let at = glam::DVec3::from(at) / 1000.;
        cx.update(|cx| view.update(cx, |v, _| {
            v.selected_features.clear();
            v.selection.clear();
        }));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            // (`px` per mm; the fit leaves 15 % round the sphere.)
            vp.camera.fit_sphere(at, size.y / px / 2000. / 1.15, size.x / size.y);
            vp.request_frame(cx);
        })));
        draw(cx, window);
        let (p, wide) = cx.update(|cx| {
            let v = view.read(cx);
            let vp = v.viewport.read(cx);
            let q = |y: f64| vp.project(at + glam::DVec3::Y * y).expect("on screen");
            (q(0.0), q(0.0005).distance(q(-0.0005)))
        });
        pointer.move_to(cx, &view, p);
        let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
        pointer.click(cx, &view, p);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let picked = cx.update(|cx| match view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.get("entities").cloned()) {
            Some(noshape_model::params::ParamValue::Query(refs)) => refs,
            _ => Vec::new(),
        });
        let areas = |cx: &mut TestAppContext, refs: &[Reference]| cx.update(|cx| {
            let v = view.read(cx);
            refs.iter().map(|r| match r {
                Reference::SketchRegion { sketch, key } => v.display.sketches.iter().find(|s| s.feature == *sketch).and_then(|s| s.regions.iter().find(|r| r.key == *key)).map_or(-1., |r| (r.area * 1e6).round()),
                _ => -2.,
            }).collect::<Vec<f64>>()
        });
        let (lit, taken) = (areas(cx, &lit), areas(cx, &picked));
        if lit != [area] || taken != [area] {
            wrong.push(format!("{wide:.2} px wide at {at:?}: lit {lit:?}, taken {taken:?}, not {area}"));
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A block with a 1 mm wide step along its front edge and a groove as wide across its top, seen from the top (live2 hm1226-strip-face, -strip-faceoff).
fn thin_step() -> serde_json::Value {
    serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Right", "shapes": [{ "corner_rectangle": [[0, 0], [30, 14]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "50 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Right", "shapes": [{ "corner_rectangle": [[1, 13], [30, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "50 mm", "operationType": "ADD", "defaultScope": true } },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Right", "shapes": [{ "corner_rectangle": [[14, 10], [15, 15]] }] },
        { "type": "extrude", "name": "Extrude 3", "params": { "entities": ["Sketch 3 region 0"], "endBound": "BLIND", "depth": "50 mm", "operationType": "REMOVE", "defaultScope": true, "oppositeDirection": false } }
    ] })
}

/// Look from the top at `px` per mm so that a whole pixel lies `below` px under model point `at` (m); that pixel.
fn pixel_over(cx: &mut TestAppContext, window: gpui::AnyWindowHandle, view: &Entity<PartStudioView>, at: glam::DVec3, px: f64, below: f64) -> glam::DVec2 {
    let look = |cx: &mut TestAppContext, centre: glam::DVec3| {
        cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            // (The fit leaves 15 % round the sphere.)
            vp.camera.fit_sphere(centre, size.y / px / 2000. / 1.15, size.x / size.y);
            vp.request_frame(cx);
        })));
        draw(cx, window);
        cx.update(|cx| view.read(cx).viewport.read(cx).project(at).expect("on screen"))
    };
    let p = look(cx, at);
    let by = p.round() - glam::DVec2::new(0., below) - p;
    let p = look(cx, at + glam::DVec3::new(-by.x / px, by.y / px, 0.) / 1000.) + glam::DVec2::new(0., below);
    assert!((p - p.round()).length() < 0.02, "on a whole pixel: {p:?}");
    p.round()
}

/// The pointer onto `at` from beside it, once the changed view is drawn: its last place may be the same pixel, which picks nothing new.
fn onto(cx: &mut TestAppContext, pointer: &Pointer, view: &Entity<PartStudioView>, at: glam::DVec2) {
    pointer.settle(cx, view);
    pointer.move_to(cx, view, at + glam::DVec2::new(0., 60.));
    pointer.move_to(cx, view, at);
}

/// In a field for faces the hover lights the face the click then takes, at every pixel across an edge: the click takes the
/// face right at the pointer, the hover lit the one the pick buffer had there.
#[gpui::test]
fn across_an_edge_the_hover_lights_the_face_the_click_takes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "dlg-across-edge", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    // The step's upper edge and the groove's two.
    let edges = [(1., 15.), (14., 15.), (15., 15.)].map(|(y, z)| glam::DVec3::new(25., y, z) / 1000.);
    let (mut wrong, mut faces) = (Vec::new(), Vec::new());
    for (field, param) in [("shell", "entities"), ("moveFace", "moveFaces")] {
        for (at, px) in edges.into_iter().flat_map(|at| [8.15, 20.55].map(|px| (at, px))) {
            for below in [-1.37, -0.87, -0.63, -0.37, -0.12, 0.12, 0.37, 0.63, 0.87, 1.37] {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(field, w, cx))).unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
                let p = pixel_over(cx, window, &view, at, px, below);
                onto(cx, &pointer, &view, p);
                let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
                pointer.click(cx, &view, p);
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                let taken = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.params.query(param).to_vec()).unwrap_or_default());
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
                if lit != taken || taken.len() != 1 {
                    wrong.push(format!("{field}, {px} px per mm, {below} px below {at:?}: lit {lit:?}, taken {taken:?}"));
                }
                if !faces.contains(&taken) {
                    faces.push(taken);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(faces.len() >= 3, "the step, the top and the groove: {faces:?}");
}

/// The same with a preview on screen: Shell and Move face with the bottom face picked already.
#[gpui::test]
fn across_an_edge_under_a_preview_the_hover_lights_the_face_the_click_takes(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "dlg-across-edge-preview", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    let length = |t: &str| ParamValue::Expr(noshape_units::ExprValue::new(t));
    let fields = [("shell", "entities", vec![("thickness", length("0.7 mm"))]), ("moveFace", "moveFaces", vec![("moveFaceType", ParamValue::Enum("OFFSET".into())), ("offsetDistance", length("2 mm"))])];
    // (At the bottom face's middle: Move face's arrow stands there end-on, not drawn, and takes nothing.)
    let edges = [(1., 15.), (14., 15.), (15., 15.)].map(|(y, z)| glam::DVec3::new(25., y, z) / 1000.);
    let (mut wrong, mut faces) = (Vec::new(), Vec::new());
    for (field, param, values) in fields {
        for at in edges {
            for below in [-0.87, -0.37, -0.12, 0.12, 0.37, 0.87] {
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(field, w, cx))).unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
                let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
                dialog.update(cx, |d, _| values.iter().for_each(|(k, v)| d.feature.params.set(k, v.clone())));
                let bottom = cx.update(|cx| {
                    let v = view.read(cx);
                    v.display.bodies[0].face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.z < -0.99)).cloned().expect("the bottom face")
                });
                assert!(cx.update(|cx| dialog.update(cx, |d, cx| d.add_pick(bottom, cx))), "{field}: takes the bottom face");
                let previewed = |cx: &gpui_kit::App| {
                    let v = view.read(cx);
                    v.ui.preview_before.as_ref().is_some_and(|b| b.bodies[0].bounds != v.display.bodies[0].bounds || b.bodies[0].face_refs.len() != v.display.bodies[0].face_refs.len())
                };
                wait_until(cx, window, |cx| !view.read(cx).ui_busy() && previewed(cx));
                let held = dialog.update(cx, |d, _| d.feature.params.query(param).to_vec());
                assert_eq!(held.len(), 1, "{field}: the bottom face");
                assert!(cx.update(|cx| previewed(cx)), "{field}: a preview on screen");
                let p = pixel_over(cx, window, &view, at, 20.55, below);
                onto(cx, &pointer, &view, p);
                let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
                pointer.click(cx, &view, p);
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                let mut taken = dialog.update(cx, |d, _| d.feature.params.query(param).to_vec());
                taken.retain(|r| !held.contains(r));
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
                wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
                if lit != taken || taken.len() != 1 {
                    wrong.push(format!("{field}, {below} px below {at:?}: lit {lit:?}, taken {taken:?}"));
                }
                if !faces.contains(&taken) {
                    faces.push(taken);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(faces.len() >= 3, "the step, the top and the groove: {faces:?}");
}

/// Move face's arrow is gone while seen end-on and takes neither hover nor click; from 5.44 degrees on it wins both over the
/// face in front of it (live hm1227-moveface-arrow-behind2, -endon2).
#[gpui::test]
fn move_faces_arrow_seen_end_on_takes_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "dlg-arrow-end-on", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    for (turned, wins) in [(0_f64, false), (5., false), (5.44, true), (15., true)] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("moveFace", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        dialog.update(cx, |d, _| {
            d.feature.params.set("moveFaceType", noshape_model::params::ParamValue::Enum("OFFSET".into()));
            d.feature.params.set("offsetDistance", noshape_model::params::ParamValue::Expr(noshape_units::ExprValue::new("2 mm")));
        });
        let bottom = cx.update(|cx| {
            let v = view.read(cx);
            v.display.bodies[0].face_refs.iter().find(|f| v.frame_of_ref(f).is_some_and(|fr| fr.normal.z < -0.99)).cloned().expect("the bottom face")
        });
        assert!(cx.update(|cx| dialog.update(cx, |d, cx| d.add_pick(bottom, cx))), "takes the bottom face");
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.rotation = (glam::DQuat::from_rotation_x(turned.to_radians()) * vp.camera.rotation).normalize();
            vp.camera.fit_sphere(glam::DVec3::new(25., 7.5, 0.) / 1000., 0.02, size.x / size.y);
            vp.request_frame(cx);
        })));
        draw(cx, window);
        // Just off the arrow's foot, along the way it points.
        let p = cx.update(|cx| {
            let vp = view.read(cx).viewport.read(cx);
            let &(a, b, _) = vp.manipulators.first().expect("the arrow's handle");
            let (a, b) = (vp.project(a).expect("on screen"), vp.project(b).expect("on screen"));
            a + (b - a).normalize_or_zero() * 4.
        });
        onto(cx, &pointer, &view, p);
        let (on_arrow, lit) = cx.update(|cx| (view.read(cx).ui.manip_hover.is_some(), view.read(cx).highlighted_hover(cx)));
        assert_eq!(on_arrow, wins, "{turned} degrees: the arrow lights");
        pointer.click(cx, &view, p);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let picked = dialog.update(cx, |d, _| d.feature.params.query("moveFaces").to_vec());
        assert_eq!(picked.len(), if wins { 1 } else { 2 }, "{turned} degrees: a click takes the face in front");
        assert!(wins || lit.len() == 1 && picked.contains(&lit[0]), "{turned} degrees: lit {lit:?}, picked {picked:?}");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    }
}

/// In a field for faces the highlight changes once across an edge, at the edge itself, at the same place both ways, and
/// stays while the pointer rests there.
#[gpui::test]
fn across_an_edge_the_highlight_changes_once_and_rests(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "dlg-across-edge-rest", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    for field in ["shell", "moveFace"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(field, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
        for (y, z) in [(1., 15.), (14., 15.), (15., 15.)] {
            let edge = pixel_over(cx, window, &view, glam::DVec3::new(25., y, z) / 1000., 20.55, 0.);
            onto(cx, &pointer, &view, edge - glam::DVec2::new(0., 3.));
            let steps: Vec<i32> = (-8..=8).collect();
            let lit: Vec<Vec<Reference>> = steps.iter().chain(steps.iter().rev()).map(|i| {
                pointer.move_to(cx, &view, edge + glam::DVec2::new(0., f64::from(*i) / 4.));
                let first = cx.update(|cx| view.read(cx).highlighted_hover(cx));
                assert_eq!(first.len(), 1, "{field}, {i}/4 px below y {y}: one face");
                for _ in 0..3 {
                    pointer.frames(cx, &view);
                    assert_eq!(cx.update(|cx| view.read(cx).highlighted_hover(cx)), first, "{field}, resting {i}/4 px below y {y}");
                }
                first
            }).collect();
            let (down, up) = lit.split_at(steps.len());
            assert!(down.iter().eq(up.iter().rev()), "{field}, y {y}: the same faces both ways: {down:?}\n{up:?}");
            let changes: Vec<i32> = (1..down.len()).filter(|&i| down[i] != down[i - 1]).map(|i| steps[i]).collect();
            assert!(matches!(changes[..], [at] if (-1..=3).contains(&at)), "{field}, y {y}: one change, at the edge: {changes:?} quarter px");
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    }
}

/// With no dialog open a click on that step takes one of its edges at every width from 10 px down, the face only at 20
/// (live hm1226-strip-faceoff: the front edge down to 4 px; under 3.8 px the exact pixel decides which, DECISIONS "THIN FACES");
/// the hover lights what the click takes. The pointer lies on whole pixels, the step's middle as far from them as live's.
#[gpui::test]
fn a_plain_click_on_a_thin_step_takes_its_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "sel-thin-step", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    let mm = |x: f64, y: f64, z: f64| glam::DVec3::new(x, y, z) / 1000.;
    let take = |cx: &mut TestAppContext, at: glam::DVec3, px: f64, below: f64| -> Vec<Reference> {
        cx.update(|cx| view.update(cx, |v, _| {
            v.selected_features.clear();
            v.selection.clear();
            // (The face clicked twice in a row within 450 ms is double-clicked, which ends with nothing selected.)
            v.ui.last_click = None;
        }));
        let p = pixel_over(cx, window, &view, at, px, below);
        onto(cx, &pointer, &view, p);
        let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
        pointer.click(cx, &view, p);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let taken = cx.update(|cx| view.read(cx).selection.clone());
        assert_eq!(lit, taken, "{px} px: the hover and the click");
        taken
    };
    let front = take(cx, mm(12., 0., 14.), 40., 0.);
    let upper = take(cx, mm(12., 1., 15.), 40., 0.);
    let face = take(cx, mm(12., 0.5, 14.), 40., 0.);
    assert!(front.len() == 1 && upper.len() == 1 && face.len() == 1 && front != upper && front != face && upper != face, "{front:?} {upper:?} {face:?}");
    let mut wrong = Vec::new();
    for x in [12., 38.] {
        for (px, below, want) in [(20.55, -0.18, Some(&face)), (10.27, 0.16, Some(&front)), (8.15, 0.43, Some(&front)), (6.11, -0.30, Some(&front)), (5.14, -0.17, Some(&front)),
            (4.08, -0.03, Some(&front)), (3.85, 0.48, Some(&front)), (3.63, -0.46, None), (3.43, -0.41, None), (3.24, -0.36, None), (3.05, 0.10, None)] {
            let taken = take(cx, mm(x, 0.5, 14.), px, below);
            if want.is_some_and(|w| taken != *w) || taken.len() != 1 {
                wrong.push(format!("x {x}, {px} px: {taken:?}, not {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live hm1226-strip-face, -strip-face2: a 1 mm step along a block's top edge seen from the top. With a field for faces
/// open a step under 3.2 px wide lights and takes the face beside it; a wider one, the step.
#[gpui::test]
fn a_step_under_3_2_px_gives_the_face_beside_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "dlg-covered-step", Some(thin_step()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let pointer = Pointer::new(cx, window, &view);
    let mm = |x: f64, y: f64, z: f64| glam::DVec3::new(x, y, z) / 1000.;
    let (step, top, groove) = (mm(25., 0.5, 14.), mm(25., 1.8, 15.), mm(25., 14.5, 10.));
    let mut wrong = Vec::new();
    for (field, param) in [("shell", "entities"), ("extrude", "entities"), ("moveFace", "moveFaces")] {
        let take = |cx: &mut TestAppContext, at: glam::DVec3, px: f64, above: f64| -> (Vec<Reference>, Vec<Reference>) {
            cx.update(|cx| view.update(cx, |v, _| {
                v.selected_features.clear();
                v.selection.clear();
            }));
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(field, w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
            let p = pixel_over(cx, window, &view, at, px, above);
            onto(cx, &pointer, &view, p);
            let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
            pointer.click(cx, &view, p);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let taken = cx.update(|cx| match view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.get(param).cloned()) {
                Some(noshape_model::params::ParamValue::Query(refs)) => refs,
                _ => Vec::new(),
            });
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
            wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
            (lit, taken)
        };
        let one = |cx: &mut TestAppContext, at: glam::DVec3| {
            let taken = take(cx, at, 40., 0.).1;
            assert_eq!(taken.len(), 1, "{field}: a face at {at:?}, 40 px per mm");
            taken
        };
        let (on_step, on_top, floor) = (one(cx, step), one(cx, top), one(cx, groove));
        assert!(on_step != on_top && on_top != floor && floor != on_step, "{field}: {on_step:?} {on_top:?} {floor:?}");
        // (How far the pointer lies below the step's middle, and below the groove's: on it, 1 px up, 1 px down.)
        for (at, px, below, want) in [
            (step, 3.05, 0.10, &on_top), (step, 3.24, -0.36, &on_step), (step, 3.43, -0.41, &on_step), (step, 3.63, -0.46, &on_step),
            (step, 3.85, 0.48, &on_step), (step, 4.08, 0.42, &on_step), (step, 4.08, -0.03, &on_step), (step, 4.32, 0.36, &on_step),
            (step, 5.14, -0.17, &on_step), (step, 8.15, 0.43, &on_step), (groove, 3.24, 0.37, &floor), (groove, 3.24, -0.63, &floor), (groove, 2.60, 0.10, &on_top),
        ] {
            let (lit, taken) = take(cx, at, px, below);
            if lit != *want || taken != *want {
                wrong.push(format!("{field}, {px} px at {at:?}: lit {lit:?}, taken {taken:?}, not {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live batch 33 region picks in Extrude, from the top as live's takes: (b33-reg-rect-in-rect-unpick-inner) a nested
/// rectangle's row picks only the frame, "Faces of Sketch 2", and its inside clicked is added as "Face of Sketch 2";
/// (b33-reg-face-circles-edit-pick-crescent) in the reopened Extrude of two overlapping circles on the block's top, a
/// click on the left crescent unpicks it, the other two regions left as a "Face of Sketch 2" chip each.
#[gpui::test]
fn extrude_region_clicks_add_a_holes_inside_and_unpick_a_reopened_crescent(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "extrude_region_clicks_add_a_holes_inside_and_unpick_a_reopened_crescent", crate::theme::set_dark) {
        return;
    }
    use noshape_model::params::ParamValue;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 15, 10]", "shapes": [{ "circle": [[15, 15], [21, 15]] }, { "circle": [[25, 15], [31, 15]] }] },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [90, 30]] }, { "corner_rectangle": [[70, 10], [80, 20]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-region-clicks", Some(start));
    widen_past_the_cards(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 3);
    let pointer = Pointer::new(cx, window, &view);
    let labels = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).chip_labels("entities")).unwrap_or_default());
    let click = |cx: &mut TestAppContext, at: [f64; 3]| {
        cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.fit_sphere(glam::DVec3::new(0.045, 0.015, 0.0), 0.06, size.x / size.y);
            vp.request_frame(cx);
        })));
        draw(cx, window);
        let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(at) / 1000.)).expect("on screen");
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let extrude_row = |cx: &mut TestAppContext, sketch: &str| {
        let id = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == sketch).expect(sketch).feature);
        view.update(cx, |v, _| v.selected_features = vec![id]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    };
    let mut wrong = Vec::new();
    extrude_row(cx, "Sketch 3");
    let row = labels(cx);
    click(cx, [75., 15., 0.]);
    let added = labels(cx);
    if (row.as_slice(), added.as_slice()) != (&["Faces of Sketch 3".to_string()][..], &["Faces of Sketch 3".to_string(), "Face of Sketch 3".to_string()][..]) {
        wrong.push(format!("rect in rect: {row:?}, then the inside clicked {added:?}"));
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    extrude_row(cx, "Sketch 2");
    cx.update(|cx| view.read(cx).edit.as_ref().expect("Extrude 2").dialog.clone()).update(cx, |d, cx| {
        d.set_value("operationType", ParamValue::Enum("ADD".into()), cx);
        d.set_value("depth", ParamValue::Expr(noshape_units::ExprValue::new("5 mm")), cx);
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").expect("Extrude 2").id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let reopened = labels(cx);
    click(cx, [11., 15., 15.]);
    let unpicked = labels(cx);
    if (reopened.as_slice(), unpicked.as_slice()) != (&["Faces of Sketch 2".to_string()][..], &["Face of Sketch 2".to_string(), "Face of Sketch 2".to_string()][..]) {
        wrong.push(format!("reopened circles: {reopened:?}, then the left crescent clicked {unpicked:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Live2 pattern-hole-1118 (P0): a new Linear pattern of the part shows no instance until its Direction is picked; the
/// edge picked, the preview has the instance with nothing else done.
#[gpui::test]
fn a_linear_patterns_instance_previews_once_its_direction_is_picked(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-lp-direction");
    let (part, edge) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let along_x = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| matches!((pl.first(), pl.last()), (Some(a), Some(z)) if (a[0] - z[0]).abs() > 1e-3 && (a[1] - z[1]).abs() < 1e-6 && (a[2] - z[2]).abs() < 1e-6));
        (Reference::Body(b.id.clone()), along_x.expect("an edge along x").0.clone())
    });
    // The model's extent in mm: 40 for the block, 65 with the instance 25 mm along x.
    let span = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bounds().map(|(lo, hi)| ((hi - lo).max_element() * 1000.).round()));
    view.update(cx, |v, _| v.selection = vec![part.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Linear pattern dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec()), span(cx)), (vec![part], Some(40.)), "(the seed, the extent) with no direction");
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("directionOne");
        d.add_pick(edge, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(span(cx), Some(65.), "the instance previewed 25 mm along the edge after the Direction pick");
    // Translucent: the preview is drawn blended over the part as it was (at the Preview slider's rest), so the new
    // instance shows see-through.
    let mix = cx.update(|cx| view.read(cx).viewport.read(cx).scene().preview_mix);
    assert_eq!(mix, Some(crate::feature_dialog::PREVIEW_REST), "the preview blended at rest over the scene before it");
    // Live flange-handle-1120 (qa psui5): the picked edge drawn again, whole, over the mix (its edge lines, only their
    // lit ones), so the new body doesn't dim it.
    let again = cx.update(|cx| {
        let v = view.read(cx);
        let scene = v.viewport.read(cx).scene();
        scene.instances.iter().filter(|i| i.selected_only && i.compare == noshape_render::scene::compare::POST && matches!(i.drawable, noshape_render::Drawable::Lines(_))).count()
    });
    assert!(again >= 1, "the part's edge lines drawn again over the preview for the picked edge");
}

/// Live2 pattern-hole-1118 (P0): the Hole's style tabs: Counterbore adds its diameter and depth rows (10 mm, 5 mm),
/// Countersink its diameter and angle (10 mm, 90 deg); the Metric tab makes the diameter 5 mm.
#[gpui::test]
fn the_hole_tabs_bring_their_rows_and_values(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view) = block(cx, "dlg-hole-tabs");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    // (The Hole's value rows are drawn with an icon, no label: live's recorder reads them as "".) The value rows' texts
    // in order.
    let values = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let state = dialog.read(cx).ui_state(w, cx);
            state["fields"].as_array().into_iter().flatten().filter(|f| f["kind"] == "number").filter_map(|f| f["text"].as_str().map(str::to_string)).collect::<Vec<_>>()
        })
        .unwrap()
    };
    let tab = |cx: &mut TestAppContext, id: &'static str, value: &'static str| {
        cx.update(|cx| dialog.update(cx, |d, cx| d.set_value(id, ParamValue::Enum(value.into()), cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    let has = |v: &[String], pair: [&str; 2]| v.windows(2).any(|w| w[0] == pair[0] && w[1] == pair[1]);
    let simple = values(cx);
    tab(cx, "styleV2", "C_BORE");
    let cbore = values(cx);
    assert!(cbore.len() == simple.len() + 2 && has(&cbore, ["10 mm", "5 mm"]), "Counterbore adds its diameter 10 mm and depth 5 mm rows: {simple:?} -> {cbore:?}");
    tab(cx, "styleV2", "C_SINK");
    let csink = values(cx);
    assert!(csink.len() == simple.len() + 2 && has(&csink, ["10 mm", "90 deg"]), "Countersink adds its diameter 10 mm and angle 90 deg rows: {simple:?} -> {csink:?}");
    tab(cx, "styleV2", "SIMPLE");
    assert_eq!(values(cx), simple, "Simple again: its rows as before");
    tab(cx, "unitsSystem", "METRIC");
    let metric = values(cx);
    assert_eq!(metric.first().map(String::as_str), Some("5 mm"), "Metric's diameter: {metric:?}");
}

/// Live2 pattern-hole-1118 (P0): a Hole's depth typed changes nothing (no regeneration, the preview as it was) until
/// Enter; Enter takes it and the preview regenerates, the dialog still open.
#[gpui::test]
fn a_typed_hole_depth_waits_for_enter(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-hole-depth");
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let at_top = |i: usize| {
            let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
            b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - 0.01).abs() < 1e-6)
        };
        b.face_refs.iter().enumerate().find(|(i, _)| at_top(*i)).map(|(_, r)| r.clone()).expect("the top face")
    });
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.mc_mode = Some("locations".into());
        d.active_query = Some("locations".into());
        d.add_pick(top, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let depth = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.expr("holeDepthV3").map(|e| e.text.clone()));
    let shown = cx.update(|cx| view.read(cx).display.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("holeDepthV3", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["5"]);
    for _ in 0..150 {
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
        let quiet = cx.update(|cx| view.read(cx).pending.is_none() && std::sync::Arc::ptr_eq(&view.read(cx).display, &shown));
        assert!(quiet, "a regeneration before Enter");
    }
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let taken = depth(cx).is_some_and(|t| t.starts_with('5'));
    let after = cx.update(|cx| (taken, !std::sync::Arc::ptr_eq(&view.read(cx).display, &shown), view.read(cx).edit.is_some()));
    assert_eq!(after, (true, true, true), "(the depth taken, the preview regenerated, the dialog open) after Enter");
}

/// Live hole-info-1891 (behaviours, prize-wheel-tim) and qa dl-bracket-1125: a Simple Drilled 1/4 Hole typed to Ø5 mm
/// is INFO "Parameters have been overridden. Check input.", shown as the blue banner over the graphics while its
/// dialog is open, and again on reopening it.
#[gpui::test]
fn an_overridden_hole_diameter_shows_the_blue_banner(cx: &mut TestAppContext) {
    const OVERRIDDEN: &str = "Parameters have been overridden. Check input.";
    let (window, view) = block(cx, "dlg-hole-override");
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let at_top = |i: usize| {
            let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
            b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - 0.01).abs() < 1e-6)
        };
        b.face_refs.iter().enumerate().find(|(i, _)| at_top(*i)).map(|(_, r)| r.clone()).expect("the top face")
    });
    view.update(cx, |v, _| v.selection.clear());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.mc_mode = Some("locations".into());
        d.active_query = Some("locations".into());
        d.add_pick(top, cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let banner = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).message.clone().filter(|(_, m)| m == OVERRIDDEN).map(|(s, _)| s));
    assert_eq!(banner(cx), None, "no banner at the table's Ø");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("holeDiameterV3", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["5", "space", "m", "m", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = cx.update(|cx| dialog.read(cx).feature.id);
    let state = cx.update(|cx| view.read(cx).display.feature_state(id).map(|s| (s.status, s.message.clone())));
    assert_eq!(state, Some((noshape_model::display::FeatureStatus::Info, Some(OVERRIDDEN.into()))), "the Hole's state at Ø5 mm");
    assert_eq!(banner(cx), Some(noshape_model::display::FeatureStatus::Info), "the blue banner with the dialog open");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for _ in 0..300 {
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        draw(cx, window);
    }
    assert_eq!(banner(cx), None, "no banner once accepted");
    // The row as a healthy one: its name not red, no info in its tooltip (live: REST INFO, row #333).
    let (status, message) = cx.update(|cx| view.read(cx).display.feature_state(id).map(|s| (s.status, s.message.clone()))).expect("the Hole's state");
    assert!(!crate::part_studio::row_reads_red(status, message.as_deref()), "the row's name not red");
    let name = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.id == id).unwrap().name.clone());
    let tip = super::feedback::row_tooltip(cx, window, &name).expect("the row's tooltip");
    assert!(!tip.contains(OVERRIDDEN), "no info in the row's tooltip: {tip}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(banner(cx), Some(noshape_model::display::FeatureStatus::Info), "the blue banner on reopening the Hole");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(banner(cx), None, "no banner after Esc");
}

/// Live2 qv-fillets (11-17): the Query variable dialog shows no count: with a face selected it opens with the face in
/// its box and no "n items" / "(n)" anywhere in its fields.
#[gpui::test]
fn the_query_variable_dialog_shows_no_count(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-qv-count");
    let face = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        b.face_refs.first().cloned().expect("a face")
    });
    view.update(cx, |v, _| v.selection = vec![face]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("queryVariable", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Query variable dialog").dialog.clone());
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let fields = state["fields"].as_array().cloned().unwrap_or_default();
    let picked: usize = fields.iter().filter(|f| f["kind"] == "query").map(|f| f["items"].as_array().map_or(0, Vec::len)).sum();
    assert_eq!(picked, 1, "the selected face in the dialog's box: {fields:?}");
    let texts: Vec<String> = fields
        .iter()
        .flat_map(|f| [f["label"].as_str(), f["text"].as_str().filter(|_| f["kind"] != "number")].into_iter().flatten().map(str::to_string).chain(f["items"].as_array().into_iter().flatten().filter_map(|i| i.as_str().map(str::to_string))))
        .collect();
    let counted = |t: &String| {
        let words: Vec<&str> = t.split_whitespace().collect();
        let number = |w: &str| w.trim_matches(|c| c == '(' || c == ')').parse::<u32>().is_ok();
        words.first().is_some_and(|w| number(w) && words.len() > 1 && !w.starts_with('(')) || words.last().is_some_and(|w| w.starts_with('(') && number(w))
    };
    assert_eq!(texts.iter().filter(|t| counted(t)).collect::<Vec<_>>(), Vec::<&String>::new(), "no count in the dialog: {texts:?}");
    assert!(state.get("count").is_none(), "no count in the dialog's state");
}

/// Live flip-buttons-1124: Extrude's flip button is 26 × 26; a click flips the direction at once (Depth unchanged) and
/// gives the button the keyboard; Space then does nothing; Enter commits the dialog as it is.
#[gpui::test]
fn the_flip_button_flips_on_click_takes_the_keyboard_and_ignores_space(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_flip_button_flips_on_click_takes_the_keyboard_and_ignores_space", crate::theme::set_dark) {
        return;
    }
    let (window, view, dialog) = edit_extrude(cx, "dlg-flip");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("flip-oppositeDirection").expect("the flip button");
    let side = px(if noshape_ui::floating() { 32. } else { 26. });
    assert_eq!((b.size.width, b.size.height), (side, side), "the button's size");
    let flipped = |cx: &mut TestAppContext| cx.update(|cx| matches!(dialog.read(cx).feature.params.get("oppositeDirection"), Some(noshape_model::params::ParamValue::Bool(true))));
    let depth = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|t| t.0);
    let (before, depth_before) = (flipped(cx), depth(cx));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = b.center();
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    let focused = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
    assert_eq!((flipped(cx) != before, depth(cx) == depth_before, focused.as_deref()), (true, true, Some("flip:oppositeDirection")), "after the click: flipped, Depth kept, the keyboard");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("space");
    draw(cx, window);
    assert_eq!((flipped(cx) != before, cx.update(|cx| view.read(cx).edit.is_some())), (true, true), "Space does nothing");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let kept = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").map(|f| matches!(f.params.get("oppositeDirection"), Some(noshape_model::params::ParamValue::Bool(true)))));
    assert_eq!((cx.update(|cx| view.read(cx).edit.is_none()), kept), (true, Some(!before)), "Enter commits the dialog, flipped");
}

/// Live ad401-3px-one, ad404-1px-fast16 s12: a press on Extrude's depth arrow moved 1 or 3 px (inside the dead zone)
/// and released changes nothing: no flip, Depth 25 mm, the field not focused; a press released where it was flips.
#[gpui::test]
fn an_arrow_moved_inside_its_dead_zone_is_no_click(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-small-move");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let (at, along) = cx
        .update(|cx| {
            let vp = vp.read(cx);
            let &(a, b, _) = vp.manipulators.first()?;
            let (pa, pb) = (vp.project(a)?, vp.project(b)?);
            let mid = (pa + pb) * 0.5;
            let o = vp.origin();
            Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero()))
        })
        .expect("the depth arrow");
    let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
    let state = |cx: &mut TestAppContext| {
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        let focused = st["dialog"]["fields"].as_array().into_iter().flatten().any(|f| f["label"] == "Depth" && f["focused"] == true);
        cx.update(|cx| {
            let f = &dialog.read(cx).feature;
            (f.params.bool("oppositeDirection"), f.params.expr("depth").map(|e| e.text.clone()), focused)
        })
    };
    let press_move_release = |moves: &[f64], cx: &mut TestAppContext| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
        for &d in moves {
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(d), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
        }
        let end = moves.last().map_or(at, |&d| to(d));
        vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: end, modifiers: Modifiers::default(), click_count: 1 });
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        state(cx)
    };
    let before = state(cx);
    assert_eq!(press_move_release(&[3.0], cx), before, "3 px in one move");
    assert_eq!(press_move_release(&[0.0, 1.0, 1.0], cx), before, "1 px");
    // Live ad401-3px-steps, -4px-steps: the move past ~2.5 px arms the drag, the next one takes the full distance.
    assert_eq!(press_move_release(&[1.0, 2.0, 3.0], cx), before, "3 px in 1 px steps");
    let dragged = press_move_release(&[1.0, 2.0, 3.0, 4.0], cx);
    assert!(dragged.1 != before.1 && dragged.2, "4 px in 1 px steps: Depth changed and focused, got {dragged:?}");
    let clicked = press_move_release(&[], cx);
    assert_eq!((clicked.0, clicked.1), (!dragged.0, dragged.1), "a press released in place flips, Depth kept");
}

/// Live manip-drag-1125 (Extrude's depth arrow): while dragging, the value shows only in the Depth field, focused with
/// its whole text selected (no box of its own); Ctrl+Z in the dialog changes nothing; after ✓ one Part Studio undo
/// takes the edit back and redo brings it again.
#[gpui::test]
fn an_arrow_drag_writes_its_field_and_undoes_in_one_step(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-undo");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let (at, along) = cx
        .update(|cx| {
            let vp = vp.read(cx);
            let &(a, b, _) = vp.manipulators.first()?;
            let (pa, pb) = (vp.project(a)?, vp.project(b)?);
            let mid = (pa + pb) * 0.5;
            let o = vp.origin();
            Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero()))
        })
        .expect("the depth arrow");
    let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
    let depth_param = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().params.get("depth")));
    let before = depth_param(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    // The first move 2.5 px out only arms the drag (live ad401-3px-one).
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(3.), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
    let mut shown = Vec::new();
    for d in [10., 20., 40.] {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: to(d), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
        draw(cx, window);
        let (text, selected) = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).unwrap_or_default();
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        let focused = st["dialog"]["fields"].as_array().into_iter().flatten().any(|f| f["label"] == "Depth" && f["focused"] == true);
        shown.push((text == selected && !text.is_empty(), focused));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(40.), modifiers: Modifiers::default(), click_count: 1 });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dragged = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|t| t.0);
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let after_undo_key = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|t| t.0);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let committed = depth_param(cx);
    cx.update(|cx| view.update(cx, |v, cx| v.doc.update(cx, |d, cx| d.undo(cx))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let undone = depth_param(cx);
    cx.update(|cx| view.update(cx, |v, cx| v.doc.update(cx, |d, cx| d.redo(cx))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let redone = depth_param(cx);
    assert_eq!(shown, vec![(true, true); 3], "(the Depth's whole text selected, the field focused) at 10, 20, 40 px");
    assert_eq!(after_undo_key, dragged, "Ctrl+Z in the dialog after the drag");
    assert!(committed != before && undone == before && redone == committed, "Depth: before {before}, committed {committed}, undone {undone}, redone {redone}");
}

/// Live2 hm1220-manip-ext-typeheld: a value typed while the depth arrow is held replaces the dragged one, and the
/// release leaves it as typed, the caret after it (not selected again).
#[gpui::test]
fn a_value_typed_during_an_arrow_drag_stays_as_typed_on_release(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "dlg-arrow-typed");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let (at, along) = cx
        .update(|cx| {
            let vp = vp.read(cx);
            let &(a, b, _) = vp.manipulators.first()?;
            let (pa, pb) = (vp.project(a)?, vp.project(b)?);
            let mid = (pa + pb) * 0.5;
            let o = vp.origin();
            Some((gpui_kit::point(o.x + px(mid.x as f32), o.y + px(mid.y as f32)), (pb - pa).normalize_or_zero()))
        })
        .expect("the depth arrow");
    let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
    let held = Some(gpui_kit::MouseButton::Left);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(3.), pressed_button: held, modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: to(20.), pressed_button: held, modifiers: Modifiers::default() });
    draw(cx, window);
    keys(cx, window, &["7"]);
    draw(cx, window);
    let typed = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|t| t.0);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(20.), modifiers: Modifiers::default(), click_count: 1 });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let released = cx.update(|cx| dialog.read(cx).input_text("depth", cx)).map(|t| t.0);
    let sel = dialog.update(cx, |d, cx| d.field_selection("depth", cx));
    assert_eq!(typed.as_deref(), Some("7"), "typed while held");
    assert_eq!((released.as_deref(), sel), (Some("7"), Some(1..1)), "after the release: the typed value, the caret after it");
}

/// Live manip-drag-1125 part 3 (Move face › Rotate about the block's front top edge, 0 deg): the ring's drag does
/// nothing through 2.83 px, then turns the face in 5° snaps with the free angles between shown to 7 decimals, in the
/// focused Rotation angle field with its whole text selected; Ctrl+Z in the dialog changes nothing; ✓ commits the angle
/// and one Part Studio undo takes it back.
#[gpui::test]
fn move_faces_rotate_ring_snaps_by_5_degrees_and_shows_7_decimals_between(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [20, 15, 20]"], "moveFaceType": "ROTATE", "axis": ["edge through [20, 0, 20]"], "angle": "0 deg" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moveface-ring", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Move face dialog").dialog.clone());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    // The ring's head: past the arc's end along its tangent on screen.
    let (at, along) = cx
        .update(|cx| {
            let vp = vp.read(cx);
            let &(a, b, reach) = vp.manipulators.first()?;
            let (pa, pb) = (vp.project(a)?, vp.project(b)?);
            let dir = (pb - pa).normalize_or_zero();
            let head = pa + dir * (reach - 8.);
            let o = vp.origin();
            Some((gpui_kit::point(o.x + px(head.x as f32), o.y + px(head.y as f32)), dir))
        })
        .expect("the ring");
    let to = |d: f64| gpui_kit::point(at.x + px((along.x * d) as f32), at.y + px((along.y * d) as f32));
    let angle_param = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().params.get("angle")));
    let before = angle_param(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    let mut texts = Vec::new();
    let mut unfocused = Vec::new();
    let mut d = 2.0f64.sqrt() * 2.0;
    while d < 90.0 {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: to(d), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: Modifiers::default() });
        draw(cx, window);
        // Each move's preview applied before the next, whatever the host's pace: the burst coalescing's wait
        // (schedule_regen: 12 ms on the executor's clock, only for requests under 100 ms apart) let go, then drawn until
        // idle. The ring stays on the model before the feature, not on the turned preview's (the queue's loaded runs).
        cx.executor().advance_clock(std::time::Duration::from_millis(12));
        let mut draws = 0;
        while cx.update(|cx| view.read(cx).ui_busy()) && draws < 12000 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            draw(cx, window);
            draws += 1;
        }
        let (text, selected) = cx.update(|cx| dialog.read(cx).input_text("angle", cx)).unwrap_or_default();
        let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        let focused = st["dialog"]["fields"].as_array().into_iter().flatten().any(|f| f["label"] == "Rotation angle" && f["focused"] == true);
        if d > 4.1 && !(focused && text == selected) {
            unfocused.push(format!("{d:.1} px: {text:?} selected {selected:?} focused {focused}"));
        }
        texts.push((d, text));
        d += if d < 6.0 { 1.0 } else { 3.0 };
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: to(d), modifiers: Modifiers::default(), click_count: 1 });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dragged = cx.update(|cx| dialog.read(cx).input_text("angle", cx)).map(|t| t.0);
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let after_undo_key = cx.update(|cx| dialog.read(cx).input_text("angle", cx)).map(|t| t.0);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let committed = angle_param(cx);
    cx.update(|cx| view.update(cx, |v, cx| v.doc.update(cx, |d, cx| d.undo(cx))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let undone = angle_param(cx);
    let degrees = |t: &str| t.strip_suffix(" deg").and_then(|n| n.parse::<f64>().ok());
    assert_eq!(texts[0].1, "0 deg", "nothing at 2.83 px: {texts:?}");
    let values: Vec<f64> = texts.iter().filter(|(d, _)| *d > 4.1).filter_map(|(_, t)| degrees(t)).collect();
    let snapped = values.iter().filter(|v| **v > 0.0 && (*v / 5.0).fract() == 0.0).count();
    let free: Vec<&String> = texts.iter().map(|(_, t)| t).filter(|t| degrees(t).is_some_and(|v| (v / 5.0).fract() != 0.0)).collect();
    assert!(snapped >= 3 && !free.is_empty(), "5° snaps with free angles between: {texts:?}");
    assert!(free.iter().all(|t| t.trim_end_matches(" deg").split('.').nth(1).is_some_and(|f| (1..=7).contains(&f.len()))) && free.iter().any(|t| t.trim_end_matches(" deg").split('.').nth(1).is_some_and(|f| f.len() >= 5)), "free angles to 7 decimals: {free:?}");
    assert!(values.windows(2).all(|w| w[1] >= w[0]), "the angle grows with the drag: {texts:?}");
    assert!(unfocused.is_empty(), "the Rotation angle field focused with its text selected: {unfocused:?}");
    assert_eq!(after_undo_key, dragged, "Ctrl+Z in the dialog after the drag");
    assert!(committed != before && undone == before, "angle: before {before}, committed {committed}, undone {undone}");
}

/// Live maker-io-1125, Derived's Select Part Studio: a part click takes that part, plain clicks on the studio's other
/// parts add them (both light), a studio click takes the whole studio again; the field shows the studio's name alone.
#[gpui::test]
fn derived_part_clicks_add_parts_and_a_studio_click_takes_them_all(cx: &mut TestAppContext) {
    use crate::fs_reference::{RefSource, RefSourceKind, part_value};
    let (window, view) = block(cx, "dlg-derived-parts");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("importDerived", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Derived dialog");
    let body = |i| noshape_model::BodyId { feature: noshape_model::FeatureId(0x77), index: i };
    let parts: Vec<(noshape_model::BodyId, String)> = (0..3).map(|i| (body(i), format!("Part {}", i + 1))).collect();
    cx.update(|cx| dialog.update(cx, |d, _| {
        d.ref_sources = vec![RefSource { tab: "t9".into(), name: "Part Studio 2".into(), what: RefSourceKind::PartStudio(parts.clone()), configuration: None }];
        d.derived_sources = vec![crate::feature_dialog::DerivedSource { tab: "t9".into(), parts: parts.clone() }];
    }));
    draw(cx, window);
    let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ref-partStudio").expect("the Part Studio field");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(field.center(), Modifiers::default());
    draw(cx, window);
    let panel = cx.update(|cx| dialog.read(cx).ref_picker.as_ref().map(|r| r.panel.clone())).expect("the Select Part Studio panel");
    // Live der46-derived-edit-source s10: the field's click leaves nothing focused (Locations was).
    let focus = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_focus(w, cx)).unwrap();
    assert_eq!(focus, None, "the Part Studio field's click takes the keyboard out of the dialog");
    let click = |cx: &mut TestAppContext, value: String| {
        cx.update(|cx| panel.update(cx, |_, cx| cx.emit(crate::select_item::SelectItemEvent::Picked(value))));
        draw(cx, window);
        cx.update(|cx| {
            let d = dialog.read(cx);
            let taken: Vec<String> = d.feature.params.query("parts").iter().map(|r| match r {
                Reference::Body(b) => b.to_string(),
                r => format!("{r:?}"),
            }).collect();
            let shown = d.reference_shown(noshape_model::params::ReferenceKind::PartStudio, &d.derived_reference_value());
            (d.feature.params.text("partStudio").to_string(), taken, shown, panel.read(cx).value.clone())
        })
    };
    let one = click(cx, part_value("t9", &body(0)));
    assert_eq!(one, ("t9".into(), vec![body(0).to_string()], "Part Studio 2".into(), part_value("t9", &body(0))), "a part click takes that part");
    let two = click(cx, part_value("t9", &body(2)));
    let both = format!("t9#{},{}", body(0), body(2));
    assert_eq!(two, ("t9".into(), vec![body(0).to_string(), body(2).to_string()], "Part Studio 2".into(), both.clone()), "a second part click adds it, the panel lights both");
    let again = click(cx, part_value("t9", &body(2)));
    assert_eq!(again.1.len(), 2, "a picked part clicked again adds nothing: {again:?}");
    let whole = click(cx, "t9".into());
    assert_eq!(whole, ("t9".into(), Vec::new(), "Part Studio 2".into(), "t9".into()), "a studio click takes all its parts");
    let after = click(cx, part_value("t9", &body(1)));
    assert_eq!(after.1, vec![body(1).to_string()], "a part click after the whole studio takes that part alone");
}

/// Live qa/first-week-1125 (Part Studio Isolate…): the isolated part keeps its colour, the others go pale (live ~30 %
/// over the background: Part 1's top 165,199,220 → 228,239,245) with the Isolate panel open; Esc gives every colour
/// back exactly and closes the panel.
#[gpui::test]
fn isolate_pales_the_other_parts_and_esc_gives_their_colours_back(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "iso-pale", Some(starts["two-blocks"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let colours = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display_for_scene_inner().bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| (b.id.clone(), b.color)).collect::<Vec<_>>());
    let before = colours(cx);
    assert_eq!(before.len(), 2, "two parts");
    let isolated = before[1].0.clone();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![Reference::Body(isolated.clone())];
        v.isolate(crate::part_studio::behaviors::IsolateMode::Isolate, w, cx);
        let focus = v.focus.clone();
        w.focus(&focus, cx);
    }))
    .unwrap();
    draw(cx, window);
    let panel = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ps-isolate");
    let opacity = cx.update(|cx| view.read(cx).ui.isolate.as_ref().map(|i| i.opacity)).expect("isolating");
    let during = colours(cx);
    assert!(panel.is_some(), "the Isolate panel");
    assert_eq!(during[1], before[1], "the isolated part unchanged");
    let pale = crate::isolate_ui::isolate_alpha(opacity, false);
    assert_eq!((during[0].1[..3].to_vec(), during[0].1[3]), (before[0].1[..3].to_vec(), pale), "the other part see-through at the knob's alpha");
    assert!(pale < 0.5, "pale: {pale}");
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let ended = cx.update(|cx| view.read(cx).ui.isolate.is_none());
    assert!(ended && gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("ps-isolate").is_none(), "Esc ends Isolate and closes its panel");
    assert_eq!(colours(cx), before, "every colour back");
}

/// Live manip-ring-1125: Move face's Rotate head sits at std's radius (the top face's middle (20, 15, 20) projected to
/// the axis: 15 mm), pushed out to 60 px on screen when 15 mm is shorter, std's radius once zoomed in past it.
#[gpui::test]
fn move_faces_rotate_ring_keeps_60_px_from_its_axis(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [15, 15, 20]"], "moveFaceType": "ROTATE", "axis": ["edge through [20, 0, 20]"], "angle": "0 deg" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moveface-ring-60", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    // The head's start: its world distance from the axis (the front top edge, y 0, z 20 mm) and on screen.
    let ring = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let vp = vp.read(cx);
            let &(end, _, _) = vp.manipulators.first()?;
            let foot = glam::DVec3::new(end.x, 0.0, 0.02);
            Some(((end - foot).length() * 1000.0, (vp.project(end)? - vp.project(foot)?).length()))
        })
        .expect("the ring")
    };
    // At the fit 15 mm is ~31 px on screen here: the head held 60 px out.
    let (mm, px_fit) = ring(cx);
    assert!((px_fit - 60.0).abs() < 1.0 && mm > 15.0, "at the fit: {mm} mm, {px_fit} px");
    // Zoomed in 8x about the viewport's middle.
    cx.update(|cx| vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.zoom_at(0.125, size * 0.5, size);
        cx.notify();
    }));
    cx.update(|cx| view.update(cx, |_, cx| cx.notify()));
    draw(cx, window);
    let (mm_in, px_in) = ring(cx);
    assert!((mm_in - 15.0).abs() < 1e-6 && px_in > 60.0, "zoomed in: std's 15 mm ({mm_in} mm, {px_in} px)");
}

/// Live dg393-collapse / -drag-header s7, -preview-slider s15: after an edge pick in the graphics (focus none), a press
/// on the dialog's title leaves no focus (ours gave it to the selection field); a press on the preview slider takes
/// it from the Radius field.
#[gpui::test]
fn a_press_on_the_title_or_preview_slider_leaves_no_focus(cx: &mut TestAppContext) {
    let (window, _view, dialog, _) = fillet_on_an_edge(cx, "dlg-title-press-focus").expect("Fillet on an edge");
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| dialog.read(cx).ui_focus(w, cx).map(|f| f["label"].clone())).unwrap();
    assert_eq!(focus(cx), None, "after the pick in the graphics");
    let press = |cx: &mut TestAppContext, selector: &'static str| {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect(selector).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
    };
    press(cx, "dialog-title");
    assert_eq!(focus(cx), None, "a press on the title");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(focus(cx), Some("Radius".into()), "the Radius field focused");
    press(cx, "dlg-preview");
    assert_eq!(focus(cx), None, "a press on the preview slider");
}

/// Live draft-arc-1208 (dr359-drag-face, dr483, dr487; Isometric): Draft's angle arm runs from the pivot on the top
/// edge through the front face's middle to a head about 75 px out. A press-drag from the face middle leaves 6°, one
/// from the head turns it (live 60° for 40 px left), and hovering the head lights nothing.
#[gpui::test]
fn drafts_angle_head_is_grabbed_screen_sized_and_not_at_the_face_middle(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm", "operationType": "NEW" } },
        { "type": "draft", "name": "Draft 1", "params": { "draftFeatureType": "NEUTRAL_PLANE", "neutralPlane": ["face through [20, 15, 10]"], "draftFaces": ["face through [20, 0, 5]"], "angle": "6 deg" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-draft-arc-head", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Draft 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| {
        let vp = view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            vp.request_frame(cx);
        });
        view.update(cx, |v, cx| v.sync_manipulator(cx));
    });
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("Draft").dialog.clone());
    let angle = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.expr("angle").map(|x| x.text.clone())).unwrap_or_default();
    let at = |cx: &mut TestAppContext, w: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(w)).expect("on screen");
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_viewport_event(&vp, &ev, w, cx))).unwrap();
        draw(cx, window);
    };
    let drag = |cx: &mut TestAppContext, from: glam::DVec2, by: glam::DVec2| {
        event(cx, ViewportEvent::ToolDown { position: from, modifiers: Modifiers::default(), click_count: 1 });
        event(cx, ViewportEvent::ToolDrag { position: from + by });
        event(cx, ViewportEvent::ToolUp { position: from + by, modifiers: Modifiers::default() });
    };
    let (pivot, middle) = (at(cx, glam::DVec3::new(0.02, 0.0, 0.01)), at(cx, glam::DVec3::new(0.02, 0.0, 0.005)));
    let (end, along) = cx.update(|cx| view.read(cx).viewport.read(cx).manipulators.first().map(|&(e, d, _)| (e, d))).expect("the arc");
    let (head, tip) = (at(cx, end), at(cx, along));
    let out = head.distance(pivot);
    assert!((65.0..80.0).contains(&out), "the arm's end {out:.1} px from the pivot (live's head ~75)");
    let grabs = |cx: &mut TestAppContext, p: glam::DVec2| cx.update(|cx| view.read(cx).viewport.read(cx).manipulator_at(p));
    // A press off the handles isn't the tool's (the viewport boxes or orbits instead): the angle stays.
    assert!(!grabs(cx, middle), "the face middle ({:.1} px from the pivot) is not the handle", middle.distance(pivot));
    assert!(!cx.update(|cx| view.read(cx).viewport.read(cx).tool_captures_left), "no tool takes the press");
    let on_head = head + (tip - head).normalize() * 10.0;
    event(cx, ViewportEvent::PointerMove { position: on_head, modifiers: Modifiers::default() });
    assert_eq!(cx.update(|cx| view.read(cx).ui.manip_hover), None, "no hover look on the head");
    assert!(grabs(cx, on_head), "the head grabs");
    drag(cx, on_head, glam::DVec2::new(-40.0, 0.0));
    assert_ne!(angle(cx), "6 deg", "a drag from the head turns it");
}

/// Live manip-ring-1125 b1 (Move face › Rotate, the Axis field active after its edge pick): the picked top face keeps
/// the part's light blue (#9bc2d9), only the axis edge is lit, as live's rule that a dialog highlights only its active
/// field's picks (behaviours psui 10-26). Ours draws the face selected (amber tint, #ffa90a boundary) only while the
/// Faces field is the active one, as live does then.
#[gpui::test]
fn move_faces_axis_field_active_lights_the_edge_not_the_face(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [15, 15, 20]"], "moveFaceType": "ROTATE", "axis": ["edge through [20, 0, 20]"], "angle": "0 deg" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moveface-axis-lit", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Move face dialog").dialog.clone());
    let (face, edge) = cx.update(|cx| {
        let p = &d.read(cx).feature.params;
        (p.query("moveFaces").first().cloned().expect("the face"), p.query("axis").first().cloned().expect("the axis"))
    });
    let selected = |cx: &mut TestAppContext, r: &Reference| {
        cx.update(|cx| {
            let v = view.read(cx);
            let scene = v.viewport.read(cx).scene();
            v.built.as_ref().is_some_and(|b| b.picks.ids_for(r).iter().any(|&id| scene.states.get(id as usize).is_some_and(|st| st & noshape_render::state::SELECTED != 0)))
        })
    };
    let mut got = Vec::new();
    for field in ["axis", "moveFaces"] {
        // As a click on the field: its tab stop takes the keyboard, which makes it the active field.
        let h = cx.update(|cx| d.read(cx).tab_stop_handle(&format!("q:{field}"))).unwrap_or_else(|| panic!("no tab stop for {field}"));
        cx.update_window(window, |_, w, cx| w.focus(&h, cx)).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        got.push((field, selected(cx, &face), selected(cx, &edge)));
    }
    // (With the Faces field active the axis edge is lit too: it bounds the selected face.)
    assert_eq!(got, [("axis", false, true), ("moveFaces", true, true)], "(active field, face lit, axis edge lit)");
}

/// Live manip-ring-1125 (isometric, 0.3234 mm/px; the pointer stepped out from the head until it unlit): Move face's
/// Rotate head grabs to 2-3 px past its drawn tip (40 px up from the radius line) and 12 px either side of its stem.
#[gpui::test]
fn move_faces_ring_grabs_its_head_and_3_px_round_it(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [15, 15, 20]"], "moveFaceType": "ROTATE", "axis": ["edge through [20, 0, 20]"], "angle": "0 deg" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moveface-ring-reach", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    cx.update(|cx| vp.update(cx, |vp, cx| {
        let forward = glam::DVec3::new(-1.0, 1.0, -1.0).normalize();
        vp.camera.rotation = noshape_render::Camera::look_rotation(forward, (glam::DVec3::Z - forward * glam::DVec3::Z.dot(forward)).normalize());
        vp.camera.projection = noshape_render::Projection::Orthographic;
        vp.camera.distance = 0.3234e-3 * vp.size().y / (2.0 * (vp.camera.fov_y * 0.5).tan());
        cx.notify();
    }));
    cx.update(|cx| view.update(cx, |_, cx| cx.notify()));
    draw(cx, window);
    let grabs = |cx: &mut TestAppContext, up: f64, side: f64| {
        cx.update(|cx| {
            let vp = vp.read(cx);
            let foot = vp.project(vp.manipulators[0].0).expect("on screen");
            vp.manipulator_index_at(foot + glam::DVec2::new(side, -up)).is_some()
        })
    };
    assert!(grabs(cx, 42.0, 0.0) && !grabs(cx, 46.0, 0.0), "to 2-3 px past the tip (40 px up)");
    assert!(grabs(cx, 24.0, 11.0) && grabs(cx, 24.0, -11.0) && !grabs(cx, 24.0, 13.0) && !grabs(cx, 24.0, -13.0), "12 px either side");
}

/// Live manip-ring-1125 (std getDirectEditManipulatorPlane) and manip-drag-1125 part 2's frame (the shaft at x 1160,
/// 9 px right of the click at (15, 15, 20)): Move face's Offset arrow starts at the face's middle (20, 15, 20), not
/// where the face was clicked; at 5 mm its tip is (20, 15, 25).
#[gpui::test]
fn move_faces_arrow_starts_at_the_faces_middle(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [15, 15, 20]"], "moveFaceType": "OFFSET", "offsetDistance": "5 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moveface-arrow-mid", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let tip = cx.update(|cx| view.read(cx).viewport.read(cx).manipulators.first().map(|m| m.0)).expect("the arrow");
    assert!((tip * 1000.0 - glam::DVec3::new(20.0, 15.0, 25.0)).length() < 1e-6, "the tip at {:?} mm", tip * 1000.0);
}

/// qa RUNNER-UNLABELLED-FIELD-INDEX: the Hole's value boxes drawn with an icon (no label) are the runner's
/// `{"field": "", "index": n}` in the order drawn: the diameter #0, the depth #1.
#[gpui::test]
fn a_holes_unlabelled_boxes_go_by_their_order(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-hole-index");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    let index = cx.update(|cx| ["holeDiameterV3", "holeDepthV3"].map(|id| dialog.read(cx).unlabelled_boxes().iter().position(|p| p == id)));
    assert_eq!(index, [Some(0), Some(1)], "(diameter, depth)");
}

/// Live rc68-polyline s18: a Polyline Routing curve reopened gives its Bend radius (above the Vertices list) the keyboard,
/// its text selected.
#[gpui::test]
fn a_polyline_routing_curve_reopens_on_its_bend_radius(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-bend-focus");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    let mut item = ParamValues::default();
    item.set("referenceType", ParamValue::Enum("ORIGIN".into()));
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("curveType", ParamValue::Enum("POLYLINE".into()), cx);
        d.set_value("points", ParamValue::Array(vec![item.clone(), item.clone(), item]), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| {
        d.set_expr_text("points.1.dx", "40 mm", w, cx);
        d.set_expr_text("points.2.dy", "30 mm", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.type_id == "routingCurve").map(|f| f.id)).expect("the Routing curve");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the reopened dialog").dialog.clone());
    let focused = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
    assert_eq!(focused.as_deref(), Some("in:bendRadius"), "the control with the keyboard");
}

/// Live rc68-target-length / rc68-offset: Routing curve's Target length box (beside its checkbox) is unlabelled #0, the
/// active point's X / Y / Z offsets follow it (without Target length the X offset is #0).
#[gpui::test]
fn routing_curves_unlabelled_boxes_go_by_their_order(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-routing-index");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("routingCurve", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Routing curve dialog").dialog.clone());
    let mut item = ParamValues::default();
    item.set("referenceType", ParamValue::Enum("ORIGIN".into()));
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("points", ParamValue::Array(vec![item.clone(), item.clone(), item]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let boxes = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).unlabelled_boxes().iter().map(|p| p.rsplit('.').next().unwrap_or_default().to_string()).collect::<Vec<_>>());
    let off = boxes(cx);
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("hasTargetLength", ParamValue::Bool(true), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let on = boxes(cx);
    assert_eq!((off.first().cloned(), on.get(..2).map(|s| s.to_vec())), (Some("dx".to_string()), Some(vec!["targetLength".to_string(), "dx".into()])), "(off: {off:?}, on: {on:?})");
}

/// Live cv50-bridging-spline-to-corner s5: outside its sketch a spline's end handles take no picks (a click on the
/// spline by its end picks the spline, not a hidden handle).
#[gpui::test]
fn a_splines_hidden_handles_take_no_picks(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-spline-handles", Some(starts["curves-fillet"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.sketches.is_empty());
    draw(cx, window);
    let (handles, picked) = cx.update(|cx| {
        let v = view.read(cx);
        let handles: Vec<(noshape_model::FeatureId, u32)> =
            v.display.sketches.iter().flat_map(|s| s.points.iter().filter(|p| p.tip || p.handle).map(move |p| (s.feature, p.entity))).collect();
        let picks = v.built.as_ref().map(|b| b.picks.ids_where(|t| matches!(t.reference, Reference::SketchEntity { sketch, entity } if handles.contains(&(sketch, entity)))).count());
        (handles.len(), picks)
    });
    assert!(handles > 0, "the start's spline has handles");
    assert_eq!(picked, Some(0));
}

/// Live fv51-variable-two-vertices / -too-big: a variable fillet's vertex radii are "Radius" #1 and #2, after the
/// fillet's own Radius; a point on an edge's Radius follows them.
#[gpui::test]
fn variable_fillet_radii_go_by_their_order(cx: &mut TestAppContext) {
    use noshape_model::params::{ParamValue, ParamValues};
    let (window, view) = block(cx, "dlg-fillet-item-index");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Fillet dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("isVariable", ParamValue::Bool(true), cx);
        d.set_value("vertexSettings", ParamValue::Array(vec![ParamValues::default(), ParamValues::default()]), cx);
        d.set_value("pointOnEdgeSettings", ParamValue::Array(vec![ParamValues::default()]), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let names = cx.update(|cx| dialog.read(cx).item_box_names());
    let radii: Vec<&str> = names.iter().map(String::as_str).filter(|n| n.starts_with("field:Radius")).collect();
    assert_eq!(radii, ["field:Radius#1", "field:Radius#2", "field:Radius#3"], "{names:?}");
}

/// Live hole-tapped-through-ok / hole-clearance-through-ok: a Hole type picked from its dropdown leaves nothing with
/// the keyboard (live redraws the table).
#[gpui::test]
fn a_hole_type_picked_leaves_no_focus(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-hole-type-focus");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-ansiHoleTableEx#0").expect("the Hole type dropdown").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["down", "enter"]);
    draw(cx, window);
    let kind = cx.update(|cx| dialog.read(cx).feature.params.lookup("ansiHoleTableEx").first().cloned());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_ne!(kind.as_deref(), Some("Drilled"), "a Hole type other than Drilled picked");
    assert_eq!(st["focus"]["kind"], "none", "{}", st["focus"]);
}

/// Live et52-iso-m10 s6: External thread's Standard picked (ISO) leaves nothing with the keyboard either.
#[gpui::test]
fn an_external_threads_standard_picked_leaves_no_focus(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-thread-standard-focus");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("externalThread", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the External thread dialog").dialog.clone());
    let before = cx.update(|cx| dialog.read(cx).feature.params.lookup("branchOfStandard").first().cloned());
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-branchOfStandard#0").expect("the Standard dropdown").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["down", "enter"]);
    draw(cx, window);
    let after = cx.update(|cx| dialog.read(cx).feature.params.lookup("branchOfStandard").first().cloned());
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_ne!(after, before, "another Standard picked");
    assert_eq!(st["focus"]["kind"], "none", "{}", st["focus"]);
}

/// Live et112-size-list s10-s15: the Size list opened and closed with Esc keeps the keyboard; a size then picked from it
/// leaves nothing with the keyboard, as the Standard.
#[gpui::test]
fn an_external_threads_size_picked_leaves_no_focus(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-thread-size-focus");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("externalThread", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the External thread dialog").dialog.clone());
    let size = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.lookup("branchOfStandard").get(1).cloned());
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"]["kind"].clone();
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-branchOfStandard#1").expect("the Size dropdown").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["escape"]);
    draw(cx, window);
    assert_eq!(focus(cx), "field", "the closed list keeps the keyboard");
    let before = size(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    keys(cx, window, &["down", "enter"]);
    draw(cx, window);
    assert_ne!(size(cx), before, "another size picked");
    assert_eq!(focus(cx), "none");
}

/// Live hole-simple-blind-5-ok: a box drawn with an icon instead of its label reads no label when focused.
#[gpui::test]
fn a_holes_focused_depth_box_has_no_label(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-hole-focus-label");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("holeDepthV3", w, cx))).unwrap();
    draw(cx, window);
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((st["focus"]["kind"].as_str(), st["focus"]["label"].clone()), (Some("field"), serde_json::Value::Null), "{}", st["focus"]);
}

/// Live ec73-side-face s9: End cap's Offset retyped "0" over "0 mm" and Tab, with no face picked: Undo turns on, as
/// Enter's apply does.
#[gpui::test]
fn tab_after_retyping_a_value_is_an_undo_step(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-endcap-retype-tab");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("endcap", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the End cap dialog").dialog.clone());
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "as it opens");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("offsetDistance", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["0"]);
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("offsetDistance", cx)).as_deref(), Some("0"));
    keys(cx, window, &["tab"]);
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (true, false), "after Tab");
}

/// Live2 ev1212-linear-pattern-edit-distance-retyped-with-unit: in an edit, the field's stored text typed again ("10 mm"
/// over "10 mm") and Tab is no undo step (live compares the text: "0" over "0 mm" is one, above).
#[gpui::test]
fn tab_after_retyping_the_stored_text_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-depth-retype-same");
    let ex = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id))).expect("Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("Extrude 1's dialog").dialog.clone());
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("10 mm"));
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["1", "0", "space", "m", "m"]);
    draw(cx, window);
    keys(cx, window, &["tab"]);
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "\"10 mm\" over \"10 mm\", Tab");
    // "10" over "10 mm" is one.
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["1", "0", "tab"]);
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (true, false), "\"10\" over \"10 mm\", Tab");
}

/// Live2 ev1212-extrude-edit-depth-cleared-then-escape s8: in an edit, Depth cleared (select all, Backspace) and Tab goes
/// back to 10 mm, no error and no undo step.
#[gpui::test]
fn tab_after_clearing_a_field_puts_its_value_back(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-depth-cleared");
    let ex = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id))).expect("Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("Extrude 1's dialog").dialog.clone());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["backspace"]);
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some(""));
    keys(cx, window, &["tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("10 mm"));
    let depth = cx.update(|cx| match dialog.read(cx).feature.params.get("depth") {
        Some(noshape_model::params::ParamValue::Expr(e)) => e.text.clone(),
        other => format!("{other:?}"),
    });
    assert_eq!(depth, "10 mm", "its value back, no error");
    assert_eq!(dialog.read_with(cx, |d, _| d.field_error("depth")), None, "Depth not pink");
    let state = cx.update_window(window, |_, w, cx| dialog.read(cx).ui_state(w, cx)).unwrap();
    let shown = state["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Depth")).cloned().expect("Depth");
    assert_eq!((shown["text"].as_str(), shown["state"].as_str()), (Some("10 mm"), Some("ok")), "drawn without the empty box's error");
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "cleared, Tab");
}

/// Live rh439-helix-circle-edge s4: with Helix's "Conical or cylindrical face" active, a click on the pin's top circle
/// fills the field with the pin's side face ("Face of Extrude 1"); a planar face isn't taken.
#[gpui::test]
fn helix_takes_a_circular_edges_cylinder_face(cx: &mut TestAppContext) {
    use noshape_model::params::QueryFilter;
    use noshape_scene::builder::{PickKind, PickTarget};
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-helix-circle-edge", Some(starts["pin"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("helix", w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Helix dialog").dialog.clone());
    let (edges, faces) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.first().cloned().expect("the pin");
        (b.edge_refs, b.face_refs)
    });
    let circle = edges.iter().find(|e| cx.update(|cx| view.read(cx).face_for_edge(e, QueryFilter::CYLINDRICAL_FACE).is_some())).expect("a circular edge").clone();
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: circle, kind: PickKind::Edge, anchor: None }, cx)));
    let got = cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec());
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(cx.update(|cx| view.read(cx).face_fits(&got[0], QueryFilter::CYLINDRICAL_FACE)), "the side face: {got:?}");
    assert!(faces.iter().filter(|f| !cx.update(|cx| view.read(cx).face_fits(f, QueryFilter::CYLINDRICAL_FACE))).count() == 2, "the pin's two flat ends");
}

/// Live tm460-dialog-open s21-s37: a new sketch with no plane yet (the keyboard nowhere) stays open on Esc and on its
/// toolbar's Extrude; Shift+E opens Extrude 2.
#[gpui::test]
fn a_planeless_sketch_ignores_esc_and_its_extrude_button(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-planeless-sketch");
    let rows = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map_or(0, |s| s.features.iter().filter(|f| f.type_id == "sketch").count()));
    let before = rows(cx);
    let undo_before = cx.update(|cx| view.read(cx).doc.read(cx).can_undo());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sketch", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let open = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.type_id.clone()));
    assert_eq!(open(cx).as_deref(), Some("sketch"), "the new sketch's dialog");
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(open(cx).as_deref(), Some("sketch"), "Esc leaves it open");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("sk-extrude").expect("the sketch toolbar's Extrude").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(open(cx).as_deref(), Some("sketch"), "the toolbar's Extrude does nothing");
    keys(cx, window, &["shift-e"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(open(cx).as_deref(), Some("extrude"), "Shift+E opens Extrude");
    // The sketch is dropped, quietly: no canceled note, no undo step (live tm460-dialog-open s37).
    assert_eq!(rows(cx), before, "no Sketch row");
    assert!(cx.update(|cx| view.read(cx).message.is_none()), "no canceled note");
    assert_eq!(cx.update(|cx| view.read(cx).doc.read(cx).can_undo()), undo_before, "no undo step");
}

/// Live vd469-description s16-s17: a new Variable with its Name, Value and Description typed (each field clicked, then
/// typed), one ✓ click closes the dialog and the variable is in the list.
#[gpui::test]
fn a_typed_variable_closes_on_one_check(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-var-typed-ok");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("assignVariable", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for (field, text) in [("numf-name", "d"), ("numf-lengthValue", "5"), ("numf-description", "depth of pocket")] {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(field).unwrap_or_else(|| panic!("{field}")).center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        keys(cx, window, &["secondary-a"]);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_input(text);
        draw(cx, window);
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let ok = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dialog-ok").expect("✓").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(ok, Modifiers::default());
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && !view.read(cx).ui_busy());
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let var = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| (f.params.text("name").to_string(), f.params.text("description").to_string()));
        (v.edit.as_ref().map(|e| format!("{:?} {:?}", e.dialog.read(cx).title_status(), e.dialog.read(cx).feature.params.0.keys().collect::<Vec<_>>())), var)
    });
    assert_eq!(state, (None, Some(("d".to_string(), "depth of pocket".to_string()))), "(the dialog still open: status, params; the variable)");
}

/// Live face-menu-rows-fit-appearance-whereused-copy s8-s11: a face's menu › Edit appearance for Part 1… selects Part 1
/// while the editor is open; Escape closes it with nothing selected.
#[gpui::test]
fn a_parts_appearance_editor_selects_the_part_while_open(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "appearance-selects-part");
    let b = cx.update(|cx| view.read(cx).display.bodies.first().map(|b| b.id.clone()).unwrap());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(crate::part_studio::appearance::EditTarget::Parts(vec![b.clone()]), w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![Reference::Body(b)], "Part 1 selected while the editor is open");
    keys(cx, window, &["escape"]);
    assert!(cx.update(|cx| view.read(cx).ui.appearance_edit.is_none() && view.read(cx).selection.is_empty()), "closed, nothing selected");
}

/// Live rv565-more-set-block s21: the top face Move face offset 4.2 mm, picked in Face blend, reads "Face of Extrude 1".
#[gpui::test]
fn a_moved_face_reads_its_creator(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [20, 15, 20]"], "moveFaceType": "OFFSET", "offsetDistance": "4.2 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-moved-face-label", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (top, label) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let at_top = |i: usize| {
            let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
            b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - 0.0242).abs() < 1e-6)
        };
        let top = b.face_refs.iter().enumerate().find(|(i, _)| at_top(*i)).map(|(_, r)| r.clone());
        let label = top.as_ref().map(|r| v.labeler(cx)(r));
        (top, label)
    });
    assert!(top.is_some(), "the moved top face at z = 24.2 mm");
    assert_eq!(label.as_deref(), Some("Face of Extrude 1"));
}

/// Live chk21-isolate s7, chk21-isolate-pick s9: a click on Isolate's Show internal geometry or Select transparent
/// geometry leaves that checkbox with the keyboard (an unlabelled field; before it, none).
#[gpui::test]
fn an_isolate_checkbox_clicked_has_the_keyboard(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "iso-check-focus", Some(starts["two-blocks"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let body = cx.update(|cx| view.read(cx).display_for_scene_inner().bodies[0].id.clone());
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
    for name in ["ps-isolate-show-internal", "ps-isolate-select-transparent"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection = vec![Reference::Body(body.clone())];
            v.isolate(crate::part_studio::behaviors::IsolateMode::Isolate, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        assert_eq!(focus(cx)["kind"], "none", "{name}: Isolate opened");
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).unwrap_or_else(|| panic!("{name}"));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), gpui_kit::Modifiers::default());
        draw(cx, window);
        let f = focus(cx);
        assert_eq!((f["kind"].as_str(), f["label"].is_null()), (Some("field"), true), "{name}: {f}");
        keys(cx, window, &["escape"]);
        draw(cx, window);
        wait_until(cx, window, |cx| view.read(cx).ui.isolate.is_none());
    }
}

/// Live ev1213-bool-union-cylinder-shift-click-picked-part2 s66, s71: with Part 1 and Part 2 in Union's Tools, a
/// (Shift-)click on the cylinder's top, a face of the merged preview, toggles Part 2 (the model before the Boolean's
/// part there), not Part 1 whose id the preview's union carries.
#[gpui::test]
fn a_click_on_a_merged_preview_face_toggles_its_own_part(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [40.0, 30.0]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20.0, 15.0], [25.0, 15.0]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "dlg-union-merged-face", Some(doc));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2 && !view.read(cx).ui_busy());
    // The parts, and the cylinder's flat top (its highest flat face).
    let (parts, top) = cx.update(|cx| {
        let v = view.read(cx);
        let parts: Vec<Reference> = v.display.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        let b = &v.display.bodies[1];
        let top = b
            .face_refs
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let &(first, count) = b.mesh.face_ranges.get(i)?;
                let z: Vec<f32> = b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| b.mesh.positions[k as usize][2]).collect();
                let (lo, hi) = z.iter().fold((f32::MAX, f32::MIN), |(a, c), x| (a.min(*x), c.max(*x)));
                ((hi - lo).abs() < 1e-7).then(|| (r.clone(), lo))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("the cylinder's top")
            .0;
        (parts, top)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("booleanBodies", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
    for p in &parts {
        cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(p.clone(), cx); }));
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.preview_before.is_some() && view.read(cx).display.bodies.len() == 1);
    draw(cx, window);
    let shift = Modifiers { shift: true, ..Default::default() };
    let mut got = Vec::new();
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let pick = v.built.as_ref().and_then(|b| b.picks.ids_for(&top).first().copied());
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: shift }, w, cx);
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        got.push(cx.update(|cx| dialog.read(cx).feature.params.query("tools").iter().map(|r| parts.iter().position(|p| p == r)).collect::<Vec<_>>()));
    }
    assert_eq!(got, vec![vec![Some(0)], vec![Some(0), Some(1)]], "Tools (as Part 1 = 0, Part 2 = 1) after each Shift-click on the cylinder's top");
}

/// Live2 tt-bool-union-box s8, tt-bool-subtract-box s8: a window box into Boolean's Tools takes the parts wholly inside it,
/// the newest first ("Part 2", "Part 1"); one round Part 2 alone leaves Part 1, which crosses its border. A crossing box
/// takes a part it touches.
#[gpui::test]
fn a_box_fills_booleans_tools_with_its_parts(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dlg-box-bool-tools", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2 && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("booleanBodies", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
    // Each part's face and edge pick ids, faces first.
    let (parts, ids) = cx.update(|cx| {
        let v = view.read(cx);
        let built = v.built.as_ref().expect("a built scene");
        let parts: Vec<Reference> = v.display.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect();
        let ids: Vec<Vec<u32>> = v.display.bodies.iter().map(|b| b.face_refs.iter().chain(&b.edge_refs).flat_map(|r| built.picks.ids_for(r).iter().copied()).collect()).collect();
        (parts, ids)
    });
    let tools = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).feature.params.query("tools").to_vec());
    let settle = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
    };
    cx.update(|cx| dialog.update(cx, |d, _| d.keyboard_left = true));
    // Part 2, and of Part 1 only an edge.
    let part2: Vec<u32> = ids[1].iter().copied().chain(ids[0].last().copied()).collect();
    view.update(cx, |v, cx| v.box_select(&part2, false, false, cx));
    settle(cx);
    assert_eq!(tools(cx), vec![parts[1].clone()], "a window round Part 2 alone");
    assert!(!cx.update(|cx| dialog.read(cx).keyboard_left), "Tools has the keyboard");
    view.update(cx, |v, cx| v.box_select(&part2, false, true, cx));
    settle(cx);
    assert_eq!(tools(cx), Vec::<Reference>::new(), "a Ctrl box takes it out");
    view.update(cx, |v, cx| v.box_select(&ids[0][..1], true, false, cx));
    settle(cx);
    assert_eq!(tools(cx), vec![parts[0].clone()], "a crossing box over one of Part 1's faces");
    view.update(cx, |v, cx| v.box_select(&ids[0][..1], true, true, cx));
    settle(cx);
    assert_eq!(tools(cx), Vec::<Reference>::new());
    // (Last: Union's preview of both makes one body.)
    view.update(cx, |v, cx| v.box_select(&ids.concat(), false, false, cx));
    settle(cx);
    assert_eq!(tools(cx), vec![parts[1].clone(), parts[0].clone()], "a window round both: the newest first");
    // The selection names each part as before Union merged them (live2 tt-bool-union-box s8).
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let owners: Vec<&str> = state["selection"]["items"].as_array().unwrap().iter().filter_map(|i| i["owner"].as_str()).collect();
    assert_eq!(owners, vec!["Part 2", "Part 1"]);
}

/// Live ev1213-extrude-region-picked-mod-click-it s31: in Extrude, the picked region on a part's top right-clicked (or
/// Ctrl-clicked) under the preview opens the region's menu (Hide other sketches…), as a click there takes the region,
/// not the part face's under it (Isolate…, Make transparent…).
#[gpui::test]
fn a_menu_under_the_preview_is_the_regions(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 15, 10]", "shapes": [{ "circle": [[20, 15], [25, 15]] }] },
    ] });
    let (window, view) = part_studio_from(cx, "dlg-region-menu-under-preview", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.iter().any(|s| s.name == "Sketch 2" && !s.regions.is_empty()) && !view.read(cx).display.bodies.is_empty());
    // The block's top face (its highest flat face).
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.display.bodies[0];
        b.face_refs
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let &(first, count) = b.mesh.face_ranges.get(i)?;
                let z: Vec<f32> = b.mesh.indices[first as usize..(first + count) as usize].iter().map(|&k| b.mesh.positions[k as usize][2]).collect();
                let (lo, hi) = z.iter().fold((f32::MAX, f32::MIN), |(a, c), x| (a.min(*x), c.max(*x)));
                ((hi - lo).abs() < 1e-7).then(|| (r.clone(), lo))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("the block's top")
            .0
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let s = v.display.sketches.iter().find(|s| s.name == "Sketch 2").expect("Sketch 2");
        v.selection = vec![Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() }];
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.preview_before.is_some() && view.read(cx).edit.as_ref().is_some_and(|e| !e.dialog.read(cx).active_refs().is_empty()));
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let at = v.viewport.read(cx).project(glam::DVec3::new(20., 15., 10.) * 0.001).expect("on screen");
        let position = v.viewport.read(cx).origin() + gpui_kit::point(px(at.x as f32), px(at.y as f32));
        let pick = v.built.as_ref().and_then(|b| b.picks.ids_for(&top).first().copied());
        let vp = v.viewport.clone();
        v.on_viewport_event(&vp, &ViewportEvent::ContextMenu { pick, position }, w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    let rows: Vec<&str> = labels.iter().map(String::as_str).filter(|l| *l != "———").collect();
    let live = ["Confirm Extrude 2", "Cancel", "Copy sketch entities", "Hide", "Hide other sketches", "Hide all sketches", "Curve/surface analysis…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection"];
    assert_eq!(rows, live, "the menu over the picked region under the preview (live's but Add comment, cloud)");
}

/// Live2 2d3c16c1fe/0c4773f94e (ev1213-fillet-edge-picked-rclick-other-edge-then-picked-edge-menus, -rclick-it-menu,
/// -rclick-other-edge-dismiss-by-click-away): in Fillet with the block's front top edge A picked, the right top edge B's
/// menu is Confirm Fillet 1 · Cancel · Curve/surface analysis… · Isolate… · Make transparent… · Clear selection · Select ·
/// Select other… · Zoom to fit · Zoom to selection; A's adds Align view with vertical axis. One Esc closes the menu and
/// the dialog; a click away closes only the menu, the dialog keeping A.
#[gpui::test]
fn a_fillets_edge_menus_and_their_escape(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "dlg-fillet-edge-menus", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    draw(cx, window);
    // The top edge through `at` (mm).
    let edge = |cx: &mut TestAppContext, at: [f32; 3]| {
        cx.update(|cx| {
            let v = view.read(cx);
            let b = &v.display.bodies[0];
            let near = |q: &[f32; 3]| (0..3).filter(|&i| (q[i] - at[i] * 0.001).abs() < 1e-6).count();
            b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.iter().all(|q| near(q) >= 2) && pl.iter().all(|q| (q[2] - 0.01).abs() < 1e-6)).expect("the edge").0.clone()
        })
    };
    let (a, b) = (edge(cx, [30., 0., 10.]), edge(cx, [40., 22., 10.]));
    let open = |cx: &mut TestAppContext| {
        let a = a.clone();
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection = vec![a];
            v.start_feature("fillet", w, cx);
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.as_ref().is_some_and(|e| !e.dialog.read(cx).active_refs().is_empty()));
        draw(cx, window);
    };
    let menu_on = |cx: &mut TestAppContext, r: &Reference, at: [f64; 3]| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let p = v.viewport.read(cx).project(glam::DVec3::from(at) * 0.001).expect("on screen");
            let position = v.viewport.read(cx).origin() + gpui_kit::point(px(p.x as f32), px(p.y as f32));
            let pick = v.built.as_ref().and_then(|bt| bt.picks.ids_for(r).first().copied());
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ContextMenu { pick, position }, w, cx);
        }))
        .unwrap();
        draw(cx, window);
        let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        labels.into_iter().filter(|l| l != "———").collect::<Vec<_>>()
    };
    let state = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).context_menu.is_some(), view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).active_refs())));
    open(cx);
    let on_b = menu_on(cx, &b, [40., 22., 10.]);
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let after_esc = state(cx);
    open(cx);
    let on_a = menu_on(cx, &a, [30., 0., 10.]);
    let away = cx.update(|cx| {
        let v = view.read(cx);
        let p = v.viewport.read(cx).project(glam::DVec3::new(0.02, 0.015, 0.06)).expect("on screen");
        v.viewport.read(cx).origin() + gpui_kit::point(px(p.x as f32), px(p.y as f32))
    });
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(away, gpui_kit::Modifiers::default());
    draw(cx, window);
    let after_click = state(cx);
    let rows = ["Confirm Fillet 1", "Cancel", "Curve/surface analysis…", "Isolate…", "Make transparent…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection"];
    let mut with_align: Vec<&str> = rows.to_vec();
    with_align.push("Align view with vertical axis");
    assert_eq!(
        (on_b, after_esc, on_a, after_click),
        (rows.map(String::from).to_vec(), (false, None), with_align.into_iter().map(String::from).collect(), (false, Some(vec![a.clone()]))),
        "(B's menu, after Esc: menu and picks; A's menu, after a click away)"
    );
}

/// Live2 ev1212-fillet-edit-radius-zero-undo-redo s60-69 (and the pattern-count-0 edits): in an edit, a value typed out
/// of its field's range is no undo step, by Tab or by Enter; Ctrl+Z then leaves the dialog as it is. A value in range is
/// one.
#[gpui::test]
fn a_value_typed_out_of_range_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-depth-out-of-range");
    let ex = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id))).expect("Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("Extrude 1's dialog").dialog.clone());
    draw(cx, window);
    for (how, key, digit) in [("Tab", "tab", "6"), ("Enter", "enter", "7")] {
        cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
        draw(cx, window);
        keys(cx, window, &[digit, "0", "0", "space", "m", key]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)), Some(format!("{digit}00 m")), "{how}");
        assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "\"{digit}00 m\" (above 500 m), {how}");
    }
    keys(cx, window, &["secondary-z"]);
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("700 m"), "Ctrl+Z leaves it");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "0", "tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (true, false), "\"20\" in range, Tab");
}

/// Live ev1212-linear-pattern-edit-distance-negative-undo-redo s41-48 (qa EV1212-FILLET-DIALOG-UNDO-KEEPS-ERRORED-FIELD,
/// its second case): Linear pattern 1's Distance set to -25 mm, ✓ refused; mod+z then mod+y leave it as it was.
#[gpui::test]
fn undo_leaves_a_refused_negative_pattern_distance(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm", "operationType": "NEW" } },
        { "type": "linearPattern", "name": "Linear pattern 1", "params": { "patternType": "PART", "entities": ["part 0"], "directionOne": ["edge through [20, 0, 0]"],
            "distance": "60 mm", "instanceCount": "2", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "pattern-negative-undo", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Linear pattern 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the pattern's dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("distance", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["-", "2", "5", "tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "✓ refused");
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    let text = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("distance", cx).map(|t| t.0));
    for key in ["secondary-z", "secondary-y"] {
        keys(cx, window, &[key]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        assert!(cx.update(|cx| view.read(cx).edit.is_some()), "{key}: the dialog stays");
        assert_eq!(text(cx).as_deref(), Some("-25 mm"), "{key}: Distance stays -25 mm");
        assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "{key}: nothing to undo or redo");
    }
}

/// Live hm1221-userflow2 s279-s287 (both takes): Feature mirror picked from Mirror type's list leaves no tooltip by the
/// still pointer, though Mirror plane's field now lies under it; a feature row clicked while its tooltip shows hides it.
#[gpui::test]
fn a_pick_or_a_row_click_leaves_no_tooltip(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "dlg-mirror-tips");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let bounds = |cx: &mut TestAppContext, sel: &str| {
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str()))
    };
    let move_to = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    };
    let press = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_event(gpui_kit::MouseDownEvent { position: at, button: gpui_kit::MouseButton::Left, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { position: at, button: gpui_kit::MouseButton::Left, modifiers: Modifiers::default(), click_count: 1 });
    };
    let rest = |cx: &mut TestAppContext| {
        forget_tooltip(cx, window);
        for _ in 0..100 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
        crate::ui_script::shown_tooltip()
    };
    let select = bounds(cx, "os-select:sel-patternType").expect("Mirror type");
    let kind = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.params.enum_("patternType").to_string()));
    // Feature mirror's row, below the field: the list opened, then the driver's move and press in one go (as live's
    // runner), a step lower each time it misses.
    let mut tried = Vec::new();
    for dy in (20..120).step_by(6) {
        move_to(cx, select.center());
        press(cx, select.center());
        draw(cx, window);
        let item = gpui_kit::point(select.center().x, select.center().y + px(dy as f32));
        move_to(cx, item);
        press(cx, item);
        draw(cx, window);
        let k = kind(cx);
        tried.push((dy, k.clone()));
        if k.as_deref() == Some("FEATURE") {
            break;
        }
    }
    assert_eq!(kind(cx).as_deref(), Some("FEATURE"), "Feature mirror picked: the field {select:?}, tried {tried:?}");
    assert_eq!(rest(cx), None, "no tooltip after the pick");
    let row = bounds(cx, "feature:Right").expect("the Right plane's row");
    let at = gpui_kit::point(row.origin.x + px(40.), row.center().y);
    move_to(cx, at);
    assert!(rest(cx).is_some_and(|t| t.starts_with("Right")), "the row's tooltip before the click");
    press(cx, at);
    assert_eq!(rest(cx), None, "no tooltip after the row's click");
}

/// Live loft-surface-thin-tabs (three takes) and lf360-tab-switch: in a new Loft, Surface keeps the focus in Profiles, Thin
/// after Surface leaves it nowhere, Solid after Thin puts it back in Profiles; fields-lf115-thin-mid-24: Thin straight from
/// Solid keeps it in Profiles.
#[gpui::test]
fn lofts_thin_tab_after_surface_leaves_no_field_focused(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "loft-tab-focus");
    let start = |cx: &mut TestAppContext| {
        view.update(cx, |v, _| v.selection.clear());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
        draw(cx, window);
    };
    let tab = |cx: &mut TestAppContext, label: &'static str| {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(label).expect("the tab").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        let focus = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
        focus["label"].as_str().or(focus["kind"].as_str()).unwrap_or_default().to_string()
    };
    start(cx);
    assert_eq!(["tab:bodyType:SURFACE", "tab:bodyType:THIN", "tab:bodyType:SOLID"].map(|t| tab(cx, t)), ["Profiles", "none", "Profiles"], "Surface, Thin, Solid");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    start(cx);
    assert_eq!(tab(cx, "tab:bodyType:THIN"), "Profiles", "Thin straight from Solid");
}

/// Live hm1228-custcolor t1, -custcolor2 t1 and t2: "+" keeps the dialog's colour, also one it has already; the swatches
/// stand there for another part too; right-click › Delete takes one away with the dialog left open.
#[gpui::test]
fn custom_colors_are_kept_for_every_part(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "custom_colors_are_kept_for_every_part", crate::theme::set_dark) {
        return;
    }
    let (window, view) = block(cx, "appearance-custom-colors");
    let b = cx.update(|cx| view.read(cx).display.bodies.first().map(|b| b.id.clone()).unwrap());
    let open = |cx: &mut TestAppContext| {
        let target = crate::part_studio::appearance::EditTarget::Parts(vec![b.clone()]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_appearance(target, w, cx))).unwrap();
        draw(cx, window);
    };
    let paint = |cx: &mut TestAppContext, c: [u8; 3]| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_edit_color(c, w, cx))).unwrap();
        draw(cx, window);
    };
    let press = |cx: &mut TestAppContext, name: &'static str, button: gpui_kit::MouseButton| {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}")).center();
        vcx.simulate_mouse_move(at, None, Modifiers::default());
        vcx.simulate_mouse_down(at, button, Modifiers::default());
        vcx.simulate_mouse_up(at, button, Modifiers::default());
        draw(cx, window);
    };
    let (left, right) = (gpui_kit::MouseButton::Left, gpui_kit::MouseButton::Right);
    let (green, red) = ([0x3a, 0x7b, 0x11], [0xcc, 0x10, 0x20]);
    open(cx);
    paint(cx, green);
    press(cx, "ap-own-add", left);
    press(cx, "ap-own-add", left);
    assert_eq!(crate::custom_colors::current(), vec![green, green], "added again though it is there");
    paint(cx, red);
    press(cx, "ap-own-add", left);
    press(cx, "ap-own-0", right);
    press(cx, "menu:Delete", left);
    assert_eq!(crate::custom_colors::current(), vec![green, red], "one swatch gone");
    let colour = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.appearance_edit.as_ref().map(|e| e.rgb));
    assert_eq!(colour(cx), Some(red), "the dialog stays open");
    press(cx, "ap-own-0", left);
    assert_eq!(colour(cx), Some(green), "a swatch gives its colour");
    cx.update(|cx| view.update(cx, |v, cx| v.accept_appearance(cx)));
    draw(cx, window);
    open(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    assert!(vcx.debug_bounds("ap-own-1").is_some() && vcx.debug_bounds("ap-own-2").is_none(), "both there when it opens again");
    let saved = std::fs::read_to_string(crate::paths::config_dir().join("custom-colors.json")).unwrap();
    assert_eq!(saved, "[[58,123,17],[204,16,32]]", "in the user's settings");
}

/// Insert and go to assembly tells the assembly its parts' names: asked of the assembly's evaluator, the click waited
/// for the whole assembly.
#[gpui::test]
fn insert_and_go_to_assembly_names_its_parts(cx: &mut TestAppContext) {
    let (window, view) = block(cx, "insert-go-names");
    let (part, name) = cx.update(|cx| view.read(cx).display.bodies.first().map(|b| (b.id.clone(), b.name.to_string())).unwrap());
    let sent = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = sent.clone();
    let _sub = cx.update(|cx| cx.subscribe(&view, move |_, ev: &PartStudioEvent, _| {
        if let PartStudioEvent::InsertInAssembly { parts, .. } = ev {
            seen.borrow_mut().extend(parts.iter().cloned());
        }
    }));
    cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| {
        let ctx = noshape_app_core::assembly_context::AssemblyContext {
            assembly: v.tab,
            assembly_name: "Assembly 1".into(),
            part: None,
            occurrences: Vec::new(),
            insert_at: Some(Default::default()),
            camera: None,
            context: None,
            other: None,
        };
        v.set_assembly_context(Some(ctx), cx);
        v.open_insert_go(cx);
        assert!(v.insert_go_pick(&Reference::Body(part.clone()), cx));
        v.accept_insert_go(cx);
    }))
    .unwrap();
    assert_eq!(*sent.borrow(), [(part, name)]);
}
