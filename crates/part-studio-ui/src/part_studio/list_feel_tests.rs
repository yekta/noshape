//! The feature list and Parts list matrix (docs/parity/interaction-feel.md "Feature list and Parts list"): one row per
//! behaviour live2 measured (live/feel/featurelist.json), acted out with real clicks, double clicks and drags at the
//! rows on a fresh Part Studio, at a device pixel ratio of 1 and 2. A row ours doesn't match yet is marked a gap; the
//! test fails when a row's status moves either way.

use super::*;
use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, point};

const FEATURES: [&str; 7] = ["Sketch 1", "Extrude 1", "Sketch 2", "Extrude 2", "Plane 1", "Sketch 3", "Extrude 3"];

/// Three parts, each a sketch and an extrude, Plane 1 between the second and the third.
fn studio(cx: &mut TestAppContext, name: &str, scale: f32) -> List {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let plane = serde_json::json!({ "type": "cPlane", "name": "Plane 1", "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": "50 mm" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2), plane, rect(3, 80.0), extrude(3)] });
    let (window, view) = part_studio_from(cx, name, Some(doc));
    cx.update_window(window, |_, w, _| {
        w.set_scale_factor(scale);
        w.activate_window();
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 3);
    draw(cx, window);
    List { window, view }
}

/// Tag 1 made with this purpose on Sketch 1, and its row's menu.
fn tag_menu(l: &List, cx: &mut TestAppContext, purpose: &str) -> Vec<String> {
    let sketch = l.view.update(cx, |v, cx| v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 1").map(|f| f.id))).expect("Sketch 1");
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let d = cx.update(|cx| l.view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| {
        d.update(cx, |d, cx| {
            d.set_value("tagPurpose", noshape_model::ParamValue::Enum(purpose.into()), cx);
            d.set_value("sketch", noshape_model::ParamValue::Query(vec![Reference::Sketch(sketch)]), cx);
        })
    });
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    draw(cx, l.window);
    l.right_click(cx, "feature:Tag 1");
    l.menu(cx)
}

struct List {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
}

impl List {
    fn bounds(&self, cx: &mut TestAppContext, sel: &str) -> Option<Bounds<Pixels>> {
        draw(cx, self.window);
        gpui_kit::VisualTestContext::from_window(self.window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str()))
    }

    /// On a row's name, half way down.
    fn at(&self, cx: &mut TestAppContext, row: &str) -> Point<Pixels> {
        let b = self.bounds(cx, row).unwrap_or_else(|| panic!("no row {row}"));
        point(b.origin.x + px(40.), b.center().y)
    }

    /// `dy` px below the row's top edge.
    fn at_y(&self, cx: &mut TestAppContext, row: &str, dy: f32) -> Point<Pixels> {
        let b = self.bounds(cx, row).unwrap_or_else(|| panic!("no row {row}"));
        point(b.origin.x + px(40.), b.origin.y + px(dy))
    }

    /// Empty graphics, away from the parts, the triad and the view cube.
    fn canvas(&self, cx: &mut TestAppContext) -> Point<Pixels> {
        let o = cx.update(|cx| self.view.read(cx).viewport.read(cx).origin());
        point(o.x + px(300.), o.y + px(560.))
    }

    /// The empty graphics' right-click menu (its pick, which the tests' viewport has no renderer for, found nothing).
    fn graphics_menu(&self, cx: &mut TestAppContext) {
        let position = self.canvas(cx);
        self.event(cx, MouseMoveEvent { position, pressed_button: None, modifiers: NONE });
        cx.update_window(self.window, |_, w, cx| {
            self.view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::ContextMenu { pick: None, position }, w, cx);
            })
        })
        .unwrap();
        draw(cx, self.window);
    }

    fn event(&self, cx: &mut TestAppContext, e: impl gpui_kit::InputEvent) {
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_event(e);
    }

    fn press(&self, cx: &mut TestAppContext, at: Point<Pixels>, button: MouseButton, modifiers: Modifiers, click_count: usize) {
        self.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers });
        self.event(cx, MouseDownEvent { button, position: at, modifiers, click_count, first_mouse: false });
        // (A click lasts frames: what the press opened draws before the release.)
        draw(cx, self.window);
        self.event(cx, MouseUpEvent { button, position: at, modifiers, click_count });
        draw(cx, self.window);
    }

    /// A click a person's pause after the last one (past the list's 400 ms double-click).
    fn click(&self, cx: &mut TestAppContext, row: &str, m: Modifiers) {
        cx.executor().advance_clock(std::time::Duration::from_millis(500));
        let at = self.at(cx, row);
        self.press(cx, at, MouseButton::Left, m, 1);
    }

    fn double_click_at(&self, cx: &mut TestAppContext, at: Point<Pixels>) {
        self.press(cx, at, MouseButton::Left, NONE, 1);
        self.press(cx, at, MouseButton::Left, NONE, 2);
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
        draw(cx, self.window);
    }

    fn double_click(&self, cx: &mut TestAppContext, row: &str) {
        let at = self.at(cx, row);
        self.double_click_at(cx, at);
    }

    fn right_click(&self, cx: &mut TestAppContext, row: &str) {
        let at = self.at(cx, row);
        self.press(cx, at, MouseButton::Right, NONE, 1);
    }

    /// Keys typed a moment after the last click (a person's 100 ms: what the click moved the keyboard to has it).
    fn keys(&self, cx: &mut TestAppContext, keys: &str) {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        draw(cx, self.window);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_keystrokes(keys);
        draw(cx, self.window);
    }

    /// A left drag from `from` to `to` in 2 px steps, released there when `release`.
    fn drag(&self, cx: &mut TestAppContext, from: Point<Pixels>, to: Point<Pixels>, release: bool) {
        self.event(cx, MouseMoveEvent { position: from, pressed_button: None, modifiers: NONE });
        self.event(cx, MouseDownEvent { button: MouseButton::Left, position: from, modifiers: NONE, click_count: 1, first_mouse: false });
        let d = to - from;
        let steps = (f32::from(d.x.abs().max(d.y.abs())) / 2.).ceil().max(1.) as usize;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let p = point(from.x + d.x * t, from.y + d.y * t);
            self.event(cx, MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: NONE });
            draw(cx, self.window);
        }
        if release {
            self.event(cx, MouseUpEvent { button: MouseButton::Left, position: to, modifiers: NONE, click_count: 1 });
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
        }
    }

    fn release(&self, cx: &mut TestAppContext, at: Point<Pixels>) {
        self.event(cx, MouseUpEvent { button: MouseButton::Left, position: at, modifiers: NONE, click_count: 1 });
        draw(cx, self.window);
    }

    /// The selected rows' names in list order: default geometry, features, parts.
    fn selected(&self, cx: &mut TestAppContext) -> Vec<String> {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let mut out = Vec::new();
            if v.selection.contains(&Reference::Origin) {
                out.push("Origin".to_string());
            }
            for (p, n) in [(DatumPlane::Top, "Top"), (DatumPlane::Front, "Front"), (DatumPlane::Right, "Right")] {
                if v.selection.contains(&Reference::Plane(p)) {
                    out.push(n.to_string());
                }
            }
            if let Some(s) = v.studio(cx) {
                out.extend(s.features.iter().filter(|f| v.selected_features.contains(&f.id)).map(|f| f.name.clone()));
            }
            out.extend(v.display.bodies.iter().filter(|b| v.selection.contains(&Reference::Body(b.id.clone()))).map(|b| b.name.clone()));
            out
        })
    }

    fn order(&self, cx: &mut TestAppContext) -> Vec<String> {
        cx.update(|cx| self.view.read(cx).studio(cx).map(|s| s.features.iter().map(|f| f.name.clone()).collect()).unwrap_or_default())
    }

    /// The feature just above the rollback bar.
    fn rolled_to(&self, cx: &mut TestAppContext) -> Option<String> {
        cx.update(|cx| self.view.read(cx).studio(cx).and_then(|s| s.rollback_index().checked_sub(1).and_then(|i| s.features.get(i)).map(|f| f.name.clone())))
    }

    fn editing(&self, cx: &mut TestAppContext) -> Option<String> {
        cx.update(|cx| self.view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.name.clone()))
    }

    /// The open context menu's rows, separators left out.
    fn menu(&self, cx: &mut TestAppContext) -> Vec<String> {
        let rows = cx.update(|cx| {
            let graphics = self.view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels());
            graphics.unwrap_or_else(|| crate::os_menu::open_labels(cx))
        });
        rows.into_iter().filter(|s| s != "———").collect()
    }

    /// The open context menu's rows, separators as "———".
    fn menu_grouped(&self, cx: &mut TestAppContext) -> Vec<String> {
        cx.update(|cx| {
            let graphics = self.view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels());
            graphics.unwrap_or_else(|| crate::os_menu::open_labels(cx))
        })
    }

    /// The pointer onto a row from the graphics, then `ms` of the clock.
    /// [`List::hover`] with no tooltip shown just before (the next one would show at once).
    fn cold_hover(&self, cx: &mut TestAppContext, row: &str, ms: u64) {
        let away = self.canvas(cx);
        self.event(cx, MouseMoveEvent { position: away, pressed_button: None, modifiers: NONE });
        self.wait(cx, 400);
        self.hover(cx, row, ms);
    }

    fn hover(&self, cx: &mut TestAppContext, row: &str, ms: u64) {
        let (from, at) = (self.canvas(cx), self.at(cx, row));
        self.event(cx, MouseMoveEvent { position: from, pressed_button: None, modifiers: NONE });
        draw(cx, self.window);
        crate::ui_script::clear_tooltip();
        self.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
        self.wait(cx, ms);
    }

    /// `ms` of the clock, drawn every 10 ms.
    fn wait(&self, cx: &mut TestAppContext, ms: u64) {
        for _ in 0..ms / 10 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, self.window);
        }
    }

    /// The hidden sketches the scene draws for now, and whether their geometry is lit as the hover.
    fn drawn_sketches(&self, cx: &mut TestAppContext) -> (Vec<String>, bool) {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let shown = v.sketches_shown_for_now();
            let drawn: Vec<String> = v.display_for_scene().sketches.iter().filter(|s| !s.hidden && shown.contains(&s.feature)).map(|s| s.name.clone()).collect();
            let lit = !shown.is_empty() && v.highlighted_hover(cx).iter().any(|r| matches!(r, Reference::SketchEntity { sketch, .. } if shown.contains(sketch)));
            (drawn, lit)
        })
    }

    fn lit_row(&self, cx: &mut TestAppContext) -> Option<String> {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let id = v.ui.list_hover?;
            v.studio(cx)?.feature(id).map(|f| f.name.clone())
        })
    }

    /// The folders: name, features inside (list order), collapsed.
    fn folders(&self, cx: &mut TestAppContext) -> Vec<(String, Vec<String>, bool)> {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let Some(s) = v.studio(cx) else { return Vec::new() };
            s.folders.iter().map(|fd| (fd.name.clone(), s.features.iter().filter(|f| f.folder == Some(fd.id)).map(|f| f.name.clone()).collect(), v.folder_collapsed(fd))).collect()
        })
    }

    /// The header's New folder, then Enter in its popover.
    fn new_folder(&self, cx: &mut TestAppContext, enter: bool) {
        let at = self.bounds(cx, "button:New folder").expect("no New folder button").center();
        self.press(cx, at, MouseButton::Left, NONE, 1);
        if enter {
            self.keys(cx, "enter");
        }
    }

    /// Each folder's name and its parent's.
    fn parents(&self, cx: &mut TestAppContext) -> Vec<(String, Option<String>)> {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let Some(s) = v.studio(cx) else { return Vec::new() };
            s.folders.iter().filter(|f| !f.name.chars().last().is_some_and(|c| c.is_ascii_digit())).map(|f| (f.name.clone(), f.parent.and_then(|p| s.folder(p)).map(|p| p.name.clone()))).collect()
        })
    }

    /// The document's Undo (what the workspace's Ctrl+Z runs).
    fn undo(&self, cx: &mut TestAppContext) {
        cx.update(|cx| self.view.read(cx).doc.clone()).update(cx, |d, cx| d.undo(cx));
        draw(cx, self.window);
    }

    fn redo(&self, cx: &mut TestAppContext) {
        cx.update(|cx| self.view.read(cx).doc.clone()).update(cx, |d, cx| d.redo(cx));
        draw(cx, self.window);
    }

    fn dragging(&self, cx: &mut TestAppContext) -> bool {
        cx.update(|cx| cx.has_active_drag())
    }
}

const NONE: Modifiers = Modifiers { shift: false, control: false, alt: false, platform: false, function: false };
const SHIFT: Modifiers = Modifiers { shift: true, ..NONE };
const CTRL: Modifiers = Modifiers { control: true, ..NONE };
const ALT: Modifiers = Modifiers { alt: true, ..NONE };
const CMD: Modifiers = Modifiers { platform: true, ..NONE };

type Check = fn(&List, &mut TestAppContext) -> Result<(), String>;

/// The row's menu › Rename: the inline input open.
fn rename(l: &List, cx: &mut TestAppContext, row: &str) {
    l.right_click(cx, &format!("feature:{row}"));
    let at = l.bounds(cx, "menu:Rename").expect("no Rename row").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
}

fn expect<T: PartialEq + std::fmt::Debug>(got: T, want: T, what: &str) -> Result<(), String> {
    if got == want { Ok(()) } else { Err(format!("{what}: ours {got:?}, live {want:?}")) }
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|s| s.to_string()).collect()
}

struct Row {
    id: &'static str,
    live: &'static str,
    check: Check,
    gap: bool,
}

fn rows() -> Vec<Row> {
    vec![
        Row { id: "click / toggles, others kept", live: "Extrude 1 then Extrude 3 selects both", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 3", NONE);
            expect(l.selected(cx), names(&["Extrude 1", "Extrude 3"]), "selected")
        } },
        Row { id: "click / a selected row deselects it", live: "clicking Extrude 2 twice leaves nothing", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.click(cx, "feature:Extrude 2", NONE);
            expect(l.selected(cx), names(&[]), "selected")
        } },
        Row { id: "Alt+click / as a plain click", live: "adds the row", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 2", ALT);
            expect(l.selected(cx), names(&["Extrude 1", "Extrude 2"]), "selected")
        } },
        Row { id: "Shift / the range from the anchor", live: "Extrude 1, Shift Extrude 3: every row between, sketches and the plane too", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 3", SHIFT);
            expect(l.selected(cx), names(&FEATURES[1..]), "selected")
        } },
        Row { id: "Shift / upwards", live: "Extrude 3, Shift Extrude 1: the same range", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 3", NONE);
            l.click(cx, "feature:Extrude 1", SHIFT);
            expect(l.selected(cx), names(&FEATURES[1..]), "selected")
        } },
        Row { id: "Shift / on a selected row deselects the range", live: "Extrude 1, Shift Extrude 3, Shift Extrude 2 leaves Extrude 1 and Sketch 2", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 3", SHIFT);
            l.click(cx, "feature:Extrude 2", SHIFT);
            expect(l.selected(cx), names(&["Extrude 1", "Sketch 2"]), "selected")
        } },
        Row { id: "Shift / nothing selected: from the top", live: "Origin, Top, Front, Right, Sketch 1 … the clicked row", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", SHIFT);
            expect(l.selected(cx), names(&["Origin", "Top", "Front", "Right", "Sketch 1", "Extrude 1"]), "selected")
        } },
        Row { id: "Shift / a part, then a default plane's row", live: "the part, then Origin, Top, Front and Right (mi54-preselect s3)", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 2", NONE);
            l.click(cx, "feature:Right", SHIFT);
            expect(l.selected(cx), names(&["Origin", "Top", "Front", "Right", "Part 2"]), "selected")
        } },
        Row { id: "Shift / a part with a feature as anchor", live: "does nothing", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "part:Part 2", SHIFT);
            expect(l.selected(cx), names(&["Extrude 1"]), "selected")
        } },
        Row { id: "Ctrl+click a feature / its menu, selection kept", live: "opens the context menu as a right click; the selection doesn't change", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.click(cx, "feature:Extrude 1", CTRL);
            expect((!l.menu(cx).is_empty(), l.selected(cx)), (true, names(&["Extrude 2"])), "menu open, selected")
        } },
        Row { id: "Ctrl+click a feature with a row's menu open / the menu closes, selection kept", live: "the menu closes, on its own row and on another; the selection doesn't change (hm1220-flist-multisel s34, -multictrl s12)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.click(cx, "feature:Extrude 1", CTRL);
            let opened = !l.menu(cx).is_empty();
            l.click(cx, "feature:Extrude 1", CTRL);
            let closed = l.menu(cx).is_empty();
            l.click(cx, "feature:Extrude 1", CTRL);
            let again = !l.menu(cx).is_empty();
            l.click(cx, "feature:Sketch 1", CTRL);
            expect((opened, closed, again, l.menu(cx).is_empty(), l.selected(cx)), (true, true, true, true, names(&["Extrude 2"])), "(opened, closed on its row, opened, closed from another row, selected)")
        } },
        Row { id: "clearing / a click on empty canvas", live: "clears everything", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            // (What the viewport sends once the pick under the click comes back empty: the headless GPU picks nothing.)
            let at = l.canvas(cx);
            cx.update(|cx| l.view.update(cx, |v, cx| v.viewport.update(cx, |_, cx| cx.emit(ViewportEvent::Click { pick: None, position: glam::DVec2::new(f64::from(f32::from(at.x)), f64::from(f32::from(at.y))), modifiers: NONE }))));
            draw(cx, l.window);
            wait_until(cx, l.window, |cx| l.view.read(cx).selection.is_empty() && l.view.read(cx).selected_features.is_empty());
            expect(l.selected(cx), names(&[]), "selected")
        } },
        Row { id: "clearing / Escape keeps the selection", live: "Escape doesn't clear the list's selection", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.keys(cx, "escape");
            expect(l.selected(cx), names(&["Extrude 1"]), "selected")
        } },
        Row { id: "clearing / a click on empty list space", live: "keeps the selection", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            let at = l.at_y(cx, "part:Part 3", 90.);
            l.press(cx, at, MouseButton::Left, NONE, 1);
            expect(l.selected(cx), names(&["Extrude 1"]), "selected")
        } },
        Row { id: "double-click / a feature: its dialog", live: "Extrude 1's edit dialog", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Extrude 1");
            expect(l.editing(cx), Some("Extrude 1".to_string()), "editing")
        } },
        Row { id: "double-click / a quick one shows the name-only tip, a shown one goes", live: "pointer on the row ~50 ms, then a double-click: no hover tip; as the dialog opens a name-only tip 'Name [Type]' beside the row, fully shown 0.3-1.2 s later, staying; the tip already up (1.2 s lead): gone as the dialog opens, nothing back (live row-tip-dblclick-1124)", gap: false, check: |l, cx| {
            l.cold_hover(cx, "feature:Extrude 1", 50);
            l.double_click(cx, "feature:Extrude 1");
            forget_tooltip(cx, l.window);
            l.wait(cx, 1350);
            let quick = crate::ui_script::shown_tooltip();
            l.keys(cx, "escape");
            l.wait(cx, 450);
            l.hover(cx, "feature:Extrude 2", 300);
            l.hover(cx, "feature:Extrude 1", 1200);
            let before = crate::ui_script::shown_tooltip();
            l.double_click(cx, "feature:Extrude 1");
            l.wait(cx, 100);
            forget_tooltip(cx, l.window);
            l.wait(cx, 1500);
            let after = crate::ui_script::shown_tooltip();
            l.keys(cx, "escape");
            expect((quick.as_deref(), before.as_ref().is_some_and(|t| t.starts_with("Extrude 1 <-")), after), (Some("Extrude 1"), true, None), &format!("(the quick one's tip, the hover tip before {before:?}, any tip after)"))
        } },
        Row { id: "double-click / a feature's blank right side", live: "its dialog too", gap: false, check: |l, cx| {
            let b = l.bounds(cx, "feature:Extrude 1").ok_or("no row")?;
            l.double_click_at(cx, point(b.origin.x + b.size.width - px(40.), b.center().y));
            expect(l.editing(cx), Some("Extrude 1".to_string()), "editing")
        } },
        Row { id: "double-click / the list's own: a second click 80 px along within 400 ms", live: "two clicks on the same row within ≈370–400 ms open its dialog anywhere on the row (no native dblclick); 420 ms apart or on another row never (live2 consts-1118, pinned 07:26)", gap: false, check: |l, cx| {
            let a = l.at(cx, "feature:Extrude 1");
            let b = point(a.x + px(80.), a.y);
            l.press(cx, a, MouseButton::Left, NONE, 1);
            cx.executor().advance_clock(std::time::Duration::from_millis(350));
            l.press(cx, b, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let near = l.editing(cx);
            l.keys(cx, "escape");
            cx.executor().advance_clock(std::time::Duration::from_millis(600));
            l.press(cx, a, MouseButton::Left, NONE, 1);
            cx.executor().advance_clock(std::time::Duration::from_millis(420));
            l.press(cx, b, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let late = l.editing(cx);
            // The second click on the next row: two clicks, no dialog.
            cx.executor().advance_clock(std::time::Duration::from_millis(600));
            l.press(cx, a, MouseButton::Left, NONE, 1);
            cx.executor().advance_clock(std::time::Duration::from_millis(200));
            let next = l.at(cx, "feature:Sketch 2");
            l.press(cx, next, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((near, late, l.editing(cx)), (Some("Extrude 1".to_string()), None, None), "(editing after two clicks 80 px and 350 ms apart, 420 ms apart, on the next row)")
        } },
        Row { id: "dialog / a new feature's row shows while its dialog is open", live: "Extrude from the toolbar: the list shows the new \"Extrude 4\" row at the rollback bar while the dialog is open (live workflow-1118)", gap: false, check: |l, cx| {
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
            draw(cx, l.window);
            let new = l.bounds(cx, "feature:new").ok_or("no row for the new feature")?;
            let last = l.bounds(cx, "feature:Extrude 3").ok_or("no Extrude 3 row")?;
            let name = cx.update(|cx| l.view.read(cx).placeholder_name(cx));
            l.keys(cx, "escape");
            expect((name, new.top() >= last.bottom()), ("Extrude 4".to_string(), true), "(the new row's name, below the last feature)")
        } },
        Row { id: "double-click / a sketch: sketch mode", live: "edits Sketch 1", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Sketch 1");
            expect(cx.update(|cx| l.view.read(cx).sketch.is_some()), true, "in sketch mode")
        } },
        Row { id: "double-click / a default plane: left selected", live: "no dialog, no rename, the plane left selected, not two toggles (live list-1118; live's document had no Plane feature: its plane row is Top)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Top");
            let renaming = cx.update(|cx| l.view.read(cx).ui.dg_renaming.is_some());
            expect((l.editing(cx), renaming, l.selected(cx)), (None, false, names(&["Top"])), "editing, renaming, selected")
        } },
        Row { id: "double-click / a part: two toggles", live: "nothing selected after, no rename", gap: false, check: |l, cx| {
            l.double_click(cx, "part:Part 1");
            let renaming = cx.update(|cx| l.view.read(cx).ui.part_renaming.is_some());
            expect((renaming, l.selected(cx)), (false, names(&[])), "renaming, selected")
        } },
        Row { id: "keys / Y after a part's double-click", live: "hides the part under the pointer, nothing being selected (ui-parity parts-row-dblclick-rename-escape, q2572)", gap: false, check: |l, cx| {
            l.double_click(cx, "part:Part 1");
            l.keys(cx, "y");
            let part1_hidden = |cx: &gpui_kit::App| l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.hidden);
            wait_until(cx, l.window, |cx| part1_hidden(cx) == Some(true));
            expect((cx.update(|cx| part1_hidden(cx)), l.selected(cx)), (Some(true), names(&[])), "Part 1 hidden, selected")
        } },
        Row { id: "keys / Y and Shift+Y: the part goes and comes back with the key, not the regeneration", live: "Y: the Parts row at 0.5 at 73 ms, the part gone at 436 ms; Shift+Y back at 108 / 562 ms (ps-feel2-1118; ours waited for the regeneration: 269 / 669 ms on live2's lane)", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", NONE);
            // Read in the same update as the key's handler: before any regeneration could come back.
            let part1 = |v: &PartStudioView| v.display.bodies.iter().find(|b| b.name == "Part 1").map(|b| (b.id.clone(), b.hidden));
            let hidden = cx.update(|cx| l.view.update(cx, |v, cx| {
                v.hide_hovered_or_selected(cx);
                part1(v)
            }));
            let Some((id, _)) = hidden.clone() else { return Err("no Part 1".into()) };
            let shown = cx.update(|cx| l.view.update(cx, |v, cx| {
                v.set_visibility(&[Reference::Body(id.clone())], false, cx);
                part1(v).map(|p| p.1)
            }));
            expect((hidden.map(|p| p.1), shown), (Some(true), Some(false)), "Part 1 hidden at Y, shown at Shift+Y")
        } },
        Row { id: "rename / Rename in the menu: inline, all selected", live: "an input over the row, the whole name selected; Escape cancels", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 1");
            let at = l.bounds(cx, "menu:Rename").ok_or("no Rename row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let input = cx.update(|cx| l.view.read(cx).renaming.as_ref().map(|(_, st, _)| (st.read(cx).value().to_string(), st.read(cx).selected_range().len())));
            l.keys(cx, "x escape");
            let after = (cx.update(|cx| l.view.read(cx).renaming.is_some()), l.order(cx)[1].clone());
            expect((input, after), (Some(("Extrude 1".to_string(), 9)), (false, "Extrude 1".to_string())), "input (value, selected bytes), after typing and Escape")
        } },
        Row { id: "rename / an emptied name is an undo step", live: "Rename, the box cleared, Enter: still Extrude 1, Undo now on (live fl-mistake-rename-empty s6)", gap: false, check: |l, cx| {
            let can_undo = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).doc.read(cx).can_undo());
            let before = can_undo(cx);
            rename(l, cx, "Extrude 1");
            l.keys(cx, "backspace enter");
            expect((before, l.order(cx)[1].clone(), can_undo(cx)), (false, "Extrude 1".to_string(), true), "(Undo before, the name after, Undo after)")
        } },
        Row { id: "rename / the input's box", live: "square, 1 px #1651B0, 24 px tall, to the list's right edge (featurelist-feel D1: x 62-239, 178 x 24)", gap: false, check: |l, cx| {
            rename(l, cx, "Extrude 1");
            let (b, row) = (l.bounds(cx, "rename-box").ok_or("no rename box")?, l.bounds(cx, "feature:Extrude 1").ok_or("no row")?);
            l.keys(cx, "escape");
            expect((f32::from(b.size.height), f32::from(b.right() - row.right())), (24., 0.), "(height, right edge - the list's)")
        } },
        Row { id: "features / the related line moves no text", live: "the row's text stays where it was when the 1 px line comes (live2 hm1221-userflow4 s193: only y 298 changes)", gap: false, check: |l, cx| {
            let at = |l: &List, cx: &mut TestAppContext| l.bounds(cx, "feature-icon:Extrude 1").map(|b| b.top());
            l.keys(cx, "space");
            let plain = at(l, cx);
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                let b = v.display.bodies.iter().find(|b| b.name == "Part 1").unwrap();
                let pick = b.face_refs.first().cloned().and_then(|r| v.built.as_ref().and_then(|bt| bt.picks.ids_for(&r).first().copied()));
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: NONE }, w, cx);
            }))
            .unwrap();
            draw(cx, l.window);
            let line = l.bounds(cx, "related-line").map(|b| f32::from(b.size.height));
            let lit = at(l, cx);
            l.keys(cx, "space");
            expect((lit == plain && plain.is_some(), line), (true, Some(1.)), "(its icon unmoved, the line's height)")
        } },
        Row { id: "features / rows 26 px apart, filled 24 px high", live: "selected, related and hovered rows 24 px high, 26 px apart (live2 hm1221-userflow4 s16, and every list fill in the feel and asm shots)", gap: false, check: |l, cx| {
            let (a, b) = (l.bounds(cx, "feature:Extrude 1").ok_or("no Extrude 1")?, l.bounds(cx, "feature:Sketch 2").ok_or("no Sketch 2")?);
            expect((f32::from(b.top() - a.top()), f32::from(a.size.height)), (26., 24.), "(pitch, band)")
        } },
        Row { id: "parts / rows 26 px apart, the clicked row keeps its tooltip", live: "Part 1 and Part 2 26 px apart (24 px band); a click on Part 1 leaves its 'Part 1' tooltip shown (qa wf23b 17 s11)", gap: false, check: |l, cx| {
            let (a, b) = (l.bounds(cx, "part-band:Part 1").ok_or("no Part 1")?, l.bounds(cx, "part-band:Part 2").ok_or("no Part 2")?);
            l.hover(cx, "part:Part 1", 450);
            l.click(cx, "part:Part 1", NONE);
            l.wait(cx, 450);
            let tip = crate::ui_script::shown_tooltip();
            crate::ui_script::clear_tooltip();
            expect((f32::from(b.top() - a.top()), f32::from(a.size.height), tip), (26., 24., Some("Part 1".to_string())), "(pitch, band, tooltip after the click)")
        } },
        Row { id: "parts / a row clicked into Boolean's field shows its tooltip", live: "workflow 17 s11 (qa PS-PARTS-ROW-TOOLTIP-PITCH): Boolean Union open, the pointer comes from the dialog and clicks Part 1; 'Part 1' right of the row (x230-320 y680-700)", gap: false, check: |l, cx| {
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                v.selection.clear();
                v.start_feature("boolean", w, cx);
            }))
            .unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            draw(cx, l.window);
            forget_tooltip(cx, l.window);
            l.click(cx, "part:Part 1", NONE);
            l.wait(cx, 1500);
            let tip = crate::ui_script::shown_tooltip();
            crate::ui_script::clear_tooltip();
            l.keys(cx, "escape");
            expect(tip, Some("Part 1".to_string()), "tooltip after the click")
        } },
        Row { id: "dialog / Final", live: "a 49 x 22 button right of the slider; pressed, Final is on (walk8 9a-9c)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Extrude 1");
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let (fin, slider) = (l.bounds(cx, "dlg-final").ok_or("no Final")?, l.bounds(cx, "dlg-preview").ok_or("no slider")?);
            l.press(cx, fin.center(), MouseButton::Left, NONE, 1);
            let on = cx.update(|cx| l.view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).show_final));
            l.keys(cx, "escape");
            expect((f32::from(fin.size.width), f32::from(fin.size.height), fin.left() > slider.right(), on), (49., 22., true, Some(true)), "(width, height, after the slider, on after a click)")
        } },
        Row { id: "menu / one feature", live: "Rename | Edit… | Edit Sketch 1… | Show dimensions | Add selection to folder… | Suppress | Dynamic suppression | Zoom to selection | Show dependencies… | Roll to here | Add appearance to feature… | Delete (Add comment: cloud)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 1");
            expect(l.menu(cx), names(&["Rename", "Edit…", "Edit Sketch 1…", "Show dimensions", "Add selection to folder…", "Suppress", "Dynamic suppression", "Zoom to selection", "Show dependencies…", "Roll to here", "Add appearance to feature…", "Delete"]), "rows")
        } },
        Row { id: "menu / two features, on one of them", live: "Add selection to folder… | Suppress | Dynamic suppression | Clear selection | Add appearance to 2 features… | Delete", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 2", NONE);
            l.right_click(cx, "feature:Extrude 2");
            expect(l.menu(cx), names(&["Add selection to folder…", "Suppress", "Dynamic suppression", "Clear selection", "Add appearance to 2 features…", "Delete"]), "rows")
        } },
        Row { id: "menu / two selected, on a third", live: "the same menu counting 3; the third not selected", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 2", NONE);
            l.right_click(cx, "feature:Extrude 3");
            let counts = l.menu(cx).iter().any(|s| s == "Add appearance to 3 features…");
            expect((counts, l.selected(cx)), (true, names(&["Extrude 1", "Extrude 2"])), "counts 3, selected")
        } },
        Row { id: "menu / one sketch", live: "Rename | Edit… | Copy sketch | Show dimensions | Add selection to folder… | Show | Show all sketches | Create Drawing of Sketch 1… | Export as DXF/DWG… | Section view… | Suppress | Dynamic suppression | Zoom to selection | View normal to | Show dependencies… | Roll to here | Edit sketch appearance… | Delete on a plain right-click, again after its own menu's Esc; after a click on its row Clear selection after View normal to (live keys-1118, secmenu-rerecord-1121, secmenu-1121 state 12; with another sketch there Show all sketches too: live 1714; Add comment: cloud)", gap: false, check: |l, cx| {
            let plain = names(&["Rename", "Edit…", "Copy sketch", "Show dimensions", "Add selection to folder…", "Show", "Show all sketches", "Create Drawing of Sketch 1…", "Export as DXF/DWG…", "Section view…", "Suppress", "Dynamic suppression", "Zoom to selection", "View normal to", "Show dependencies…", "Roll to here", "Edit sketch appearance…", "Delete"]);
            l.right_click(cx, "feature:Sketch 1");
            expect(l.menu(cx), plain.clone(), "nothing selected")?;
            l.keys(cx, "escape");
            l.right_click(cx, "feature:Sketch 1");
            expect(l.menu(cx), plain.clone(), "after its own menu")?;
            l.keys(cx, "escape");
            l.click(cx, "feature:Sketch 1", NONE);
            l.right_click(cx, "feature:Sketch 1");
            // Selected visibly: Clear selection after View normal to (secmenu-1121 state 12).
            let mut clicked = plain;
            let k = clicked.iter().position(|r| r == "View normal to").map_or(0, |k| k + 1);
            clicked.insert(k, "Clear selection".to_string());
            expect(l.menu(cx), clicked, "after a click on its row")
        } },
        Row { id: "menu / two sketches", live: "Add selection to folder… | Show | Show all sketches | Section view… | Suppress | Dynamic suppression | Clear selection | Edit appearance of 2 sketches… | Delete", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Sketch 2", NONE);
            l.right_click(cx, "feature:Sketch 2");
            expect(l.menu(cx), names(&["Add selection to folder…", "Show", "Show all sketches", "Section view…", "Suppress", "Dynamic suppression", "Clear selection", "Edit appearance of 2 sketches…", "Delete"]), "rows")
        } },
        Row { id: "menu / a sketch and a feature", live: "Add selection to folder… | Hide other sketches | Hide all sketches | Section view… | Suppress | Dynamic suppression | Clear selection | Edit sketch appearance… | Add appearance to feature… | Delete", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Extrude 2", NONE);
            l.right_click(cx, "feature:Extrude 2");
            expect(l.menu(cx), names(&["Add selection to folder…", "Hide other sketches", "Hide all sketches", "Section view…", "Suppress", "Dynamic suppression", "Clear selection", "Edit sketch appearance…", "Add appearance to feature…", "Delete"]), "rows")
        } },
        Row { id: "menu / a feature, a hidden sketch Ctrl+clicked", live: "Add selection to folder… | Show all sketches | Section view… | … (live ms416-ctrl-toggle s17: the sketch isn't drawn, so no Hide other / all)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Sketch 1", CTRL);
            expect(l.menu(cx), names(&["Add selection to folder…", "Show all sketches", "Section view…", "Suppress", "Dynamic suppression", "Clear selection", "Edit sketch appearance…", "Add appearance to feature…", "Delete"]), "rows")
        } },
        Row { id: "menu / a feature and a part, on the feature", live: "the one-feature menu with Clear selection before Show dependencies…", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            l.right_click(cx, "feature:Extrude 1");
            expect(l.menu(cx), names(&["Rename", "Edit…", "Edit Sketch 1…", "Show dimensions", "Add selection to folder…", "Suppress", "Dynamic suppression", "Zoom to selection", "Clear selection", "Show dependencies…", "Roll to here", "Add appearance to feature…", "Delete"]), "rows")
        } },
        Row { id: "menu / a feature with a face selected", live: "the one-feature menu with Section view… after Add selection to folder… and Clear selection (live cm375-row-face-sel)", gap: false, check: |l, cx| {
            l.view.update(cx, |v, _| v.selection = v.display.bodies.iter().find(|b| b.name == "Part 1").and_then(|b| b.face_refs.first().cloned()).into_iter().collect());
            l.right_click(cx, "feature:Extrude 1");
            let rows = l.menu(cx);
            let after_folder = rows.iter().position(|r| r == "Add selection to folder…").and_then(|k| rows.get(k + 1)).cloned();
            expect((after_folder, rows.iter().any(|r| r == "Clear selection")), (Some("Section view…".to_string()), true), &format!("rows {rows:?}"))
        } },
        Row { id: "menu / a Form Tag's row", live: "Rename, Edit…, Add selection to folder…, Hide, Suppress, Dynamic suppression, Show dependencies…, Expand, Collapse, Delete (live tg216-delete s17-18)", gap: false, check: |l, cx| {
            let rows = tag_menu(l, cx, "FORM");
            let after = |name: &str| rows.iter().position(|r| r == name).and_then(|k| rows.get(k + 1)).cloned();
            let got = (after("Add selection to folder…"), after("Show dependencies…"), after("Expand"), after("Collapse"));
            let want = (Some("Hide".to_string()), Some("Expand".to_string()), Some("Collapse".to_string()), Some("Delete".to_string()));
            expect(got, want, &format!("rows {rows:?}"))
        } },
        Row { id: "menu / a Frame Tag's row", live: "Rename, Edit…, Add selection to folder…, Suppress, Dynamic suppression, Show dependencies…, Delete: no Hide, Expand or Collapse (live tg110-suppress s16)", gap: false, check: |l, cx| {
            let rows = tag_menu(l, cx, "FRAME");
            let listed: Vec<&str> = ["Hide", "Show", "Expand", "Collapse"].into_iter().filter(|n| rows.iter().any(|r| r == n)).collect();
            expect((listed, rows.iter().any(|r| r == "Show dependencies…")), (Vec::new(), true), &format!("rows {rows:?}"))
        } },
        Row { id: "list / a Tag edited leaves its sketch hidden", live: "Tag 1 on Sketch 1 (hidden by Extrude 1) re-edited: Sketch 1's row stays hidden (live tg166-tag-reedit s32, tg219-frame-reedit-escape s17)", gap: false, check: |l, cx| {
            let sketch = l.view.update(cx, |v, cx| v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 1").map(|f| f.id))).expect("Sketch 1");
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let d = cx.update(|cx| l.view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
            cx.update(|cx| d.update(cx, |d, cx| d.set_value("sketch", noshape_model::ParamValue::Query(vec![Reference::Sketch(sketch)]), cx)));
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let tag = l.view.update(cx, |v, cx| v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Tag 1").map(|f| f.id))).expect("Tag 1");
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.edit_feature(tag, w, cx))).unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let hidden = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)["features"]["rows"].as_array().and_then(|r| r.iter().find(|r| r["name"] == "Sketch 1")).map(|r| r["hidden"].clone())).unwrap();
            expect(hidden, Some(serde_json::Value::Bool(true)), "Sketch 1's row hidden")
        } },
        Row { id: "menu / configured suppression", live: "a feature whose suppression is configured: Unconfigure suppression where Configure suppression was (live rollto-menus 11-20)", gap: false, check: |l, cx| {
            l.view.update(cx, |v, cx| {
                let fid = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
                // As live's cov-dm-config: a List input first, then a Checkbox (which configures the suppression).
                v.edit_config("configure", cx, |ps| {
                    noshape_ops::config::add_input(ps, "List");
                    let input = noshape_ops::config::add_input(ps, "Checkbox");
                    noshape_ops::config::configure_parameter(ps, fid, noshape_model::configuration::SUPPRESSED_PARAM, &input);
                });
            });
            l.right_click(cx, "feature:Extrude 1");
            let rows = l.menu(cx);
            expect((rows.iter().any(|r| r == "Unconfigure suppression"), rows.iter().any(|r| r == "Configure suppression")), (true, false), &format!("rows {rows:?}"))?;
            l.keys(cx, "escape");
            l.right_click(cx, "feature:Extrude 2");
            let rows = l.menu(cx);
            expect((rows.iter().any(|r| r == "Unconfigure suppression"), rows.iter().any(|r| r == "Configure suppression")), (false, true), &format!("Extrude 2's rows {rows:?}"))
        } },
        Row { id: "menu / configure suppression with two inputs", live: "a List and a Checkbox input: Configure suppression opens a submenu of the inputs, the second configures Extrude 2's suppression with it (live cfg45-list-checkbox s30-s34: Size, Pin)", gap: false, check: |l, cx| {
            let (fid, inputs) = l.view.update(cx, |v, cx| {
                let fid = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
                v.edit_config("configure", cx, |ps| {
                    noshape_ops::config::add_input(ps, "List");
                    noshape_ops::config::add_input(ps, "Checkbox");
                });
                let inputs: Vec<(String, String)> = v.studio(cx).map(|s| s.configuration.inputs.iter().map(|i| (i.id.clone(), i.name.clone())).collect()).unwrap_or_default();
                (fid, inputs)
            });
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Configure suppression").ok_or("no Configure suppression row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            draw(cx, l.window);
            let (second, name) = inputs.get(1).cloned().ok_or("two inputs")?;
            let first_row = l.bounds(cx, &format!("menu:{}", inputs[0].1)).is_some();
            // Live cfg-submenu-1203: the recorder reads the menu, Configure suppression highlighted, not the inputs.
            let list = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)["list"].clone()).unwrap();
            let lit = list["highlighted"].as_u64().and_then(|i| list["rows"].get(i as usize)).cloned();
            expect(lit, Some(serde_json::json!("Configure suppression")), "the list's highlighted row")?;
            let at = l.bounds(cx, &format!("menu:{name}")).ok_or("no submenu row for the second input")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let with = cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.configuration.configured.iter().find(|c| c.feature == fid && c.param == noshape_model::configuration::SUPPRESSED_PARAM).map(|c| c.input.clone())));
            expect((first_row, with), (true, Some(second)), "(the first input's submenu row, Extrude 2's suppression configured with)")
        } },
        Row { id: "menu / a hover opens a submenu, a click on its row changes nothing", live: "Extrude 2's row menu, the pointer onto Dynamic suppression and a click: its submenu (Add expression…) opens beside the row on the hover and the menu stays open with the row lit; the click (a second one too) neither runs anything nor closes it (live2 12-14 probe ev1214-probe-menu-submenu-row-click-part-studio; DECISIONS e67545864e: the state gives the menu as the list, the submenu as its own field; DECISIONS 8d39eb5ee9: hover only)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Dynamic suppression").ok_or("no Dynamic suppression row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            draw(cx, l.window);
            l.press(cx, at, MouseButton::Left, NONE, 1);
            draw(cx, l.window);
            let list = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)["list"].clone()).unwrap();
            let lit = list["highlighted"].as_u64().and_then(|i| list["rows"].get(i as usize)).cloned();
            expect((lit, list["submenu"]["rows"].clone()), (Some(serde_json::json!("Dynamic suppression")), serde_json::json!(["Add expression…"])), "(the menu's lit row, the submenu's rows)")
        } },
        Row { id: "configuration / a suppression column reads Unsuppressed", live: "Configure suppression on Extrude 2 in a list configuration: column \"Extrude 2 › Unsuppressed\", its box ticked while the feature is on (config-suppression-list s5-8)", gap: false, check: |l, cx| {
            let column = |l: &List, cx: &mut TestAppContext| {
                let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
                let c = &s["variables"]["configuration"][0];
                (c["columns"].clone(), c["values"].clone())
            };
            l.view.update(cx, |v, cx| {
                let fid = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
                v.edit_config("configure", cx, |ps| {
                    let input = noshape_ops::config::add_input(ps, "List");
                    noshape_ops::config::configure_parameter(ps, fid, noshape_model::configuration::SUPPRESSED_PARAM, &input);
                });
                // (The state reads the configuration while its panel is open.)
                v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            });
            draw(cx, l.window);
            expect(column(l, cx), (serde_json::json!(["Extrude 2 › Unsuppressed"]), serde_json::json!([[true]])), "configured")?;
            l.view.update(cx, |v, cx| v.edit_config("edit", cx, |ps| noshape_ops::config::set_configured_value(ps, 0, "Default", noshape_model::ParamValue::Bool(true))));
            draw(cx, l.window);
            expect(column(l, cx), (serde_json::json!(["Extrude 2 › Unsuppressed"]), serde_json::json!([[false]])), "suppressed in Default")
        } },
        Row { id: "configuration / a suppression box keeps the keyboard on the table", live: "a click on Extrude 2's Unsuppressed box in the table leaves a focused div (live cfg45-row-added s34)", gap: false, check: |l, cx| {
            l.view.update(cx, |v, cx| {
                let fid = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
                v.edit_config("configure", cx, |ps| {
                    let input = noshape_ops::config::add_input(ps, "List");
                    noshape_ops::config::configure_parameter(ps, fid, noshape_model::configuration::SUPPRESSED_PARAM, &input);
                });
                v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            });
            // The table and the edit settle on their own time: wait for each (up to 2 s) rather than one frame.
            let mut at = None;
            for _ in 0..200 {
                at = l.bounds(cx, "cpv-0-Default");
                if at.is_some() { break; }
                l.wait(cx, 10);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            l.press(cx, at.ok_or("no Default × Extrude 2 box")?.center(), MouseButton::Left, NONE, 1);
            let want = (serde_json::json!("other"), serde_json::json!([[false]]));
            let mut got = (serde_json::Value::Null, serde_json::Value::Null);
            for _ in 0..200 {
                draw(cx, l.window);
                let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
                got = (s["focus"]["kind"].clone(), s["variables"]["configuration"][0]["values"].clone());
                if got == want { break; }
                l.wait(cx, 10);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            expect(got, want, "(the focus, the box)")
        } },
        Row { id: "menu / rolled back under Sketch 1", live: "Sketch 1 › Roll to here: Sketch 1 keeps its full menu (no Section view…), Hide | Hide other sketches | Hide all sketches and Roll to end in place of Roll to here; every row below the bar: Rename | Add selection to folder… | Section view… (a sketch: Hide other sketches | Hide all sketches) | Suppress | Dynamic suppression | (Un)configure suppression | Roll to here | Roll to end | Delete (live rollback-menus 11-21; Add comment: cloud)", gap: false, check: |l, cx| {
            l.view.update(cx, |v, cx| {
                let fid = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
                // As live's cov-dm-config: a List input first, then a Checkbox (which configures the suppression).
                v.edit_config("configure", cx, |ps| {
                    noshape_ops::config::add_input(ps, "List");
                    let input = noshape_ops::config::add_input(ps, "Checkbox");
                    noshape_ops::config::configure_parameter(ps, fid, noshape_model::configuration::SUPPRESSED_PARAM, &input);
                });
            });
            l.right_click(cx, "feature:Sketch 1");
            let roll = l.bounds(cx, "menu:Roll to here").expect("Roll to here").center();
            l.press(cx, roll, MouseButton::Left, NONE, 1);
            draw(cx, l.window);
            expect(l.rolled_to(cx).as_deref(), Some("Sketch 1"), "the bar under")?;
            let menu = |cx: &mut TestAppContext, row: &str| {
                l.right_click(cx, &format!("feature:{row}"));
                let rows = l.menu(cx);
                l.keys(cx, "escape");
                rows
            };
            let sketch1 = menu(cx, "Sketch 1");
            let hides = sketch1.iter().position(|r| r == "Add selection to folder…").map(|k| sketch1[k + 1..].iter().take(3).cloned().collect::<Vec<_>>());
            // qa ROLLBACK-ABOVE-BAR-SECTION-VIEW: no Section view… after its own Roll to here.
            let flags = |r: &str| sketch1.iter().any(|x| x == r);
            expect((hides, flags("Roll to end"), flags("Roll to here"), flags("Edit…"), flags("Section view…")), (Some(names(&["Hide", "Hide other sketches", "Hide all sketches"])), true, false, true, false), &format!("Sketch 1's rows {sketch1:?}"))?;
            let tail = |configure: &str| names(&["Suppress", "Dynamic suppression", configure, "Roll to here", "Roll to end", "Delete"]);
            let short = |middle: &[&str], configure: &str| names(&["Rename", "Add selection to folder…"]).into_iter().chain(names(middle)).chain(tail(configure)).collect::<Vec<_>>();
            expect(menu(cx, "Extrude 1"), short(&["Section view…"], "Configure suppression"), "Extrude 1")?;
            expect(menu(cx, "Sketch 2"), short(&["Hide other sketches", "Hide all sketches"], "Configure suppression"), "Sketch 2")?;
            expect(menu(cx, "Extrude 2"), short(&["Section view…"], "Unconfigure suppression"), "Extrude 2")
        } },
        Row { id: "menu / after a sketch's menu", live: "Section view… only with a sketch or plane selected: none on Extrude 1 with nothing selected; after a right-click on Sketch 2 and Esc (nothing shown selected) Extrude 1's own menu has it after Add selection to folder… (live psui 11-20 19:11, dm/secview.json)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 1");
            let rows = l.menu(cx);
            expect(rows.iter().any(|r| r == "Section view…"), false, &format!("nothing selected: rows {rows:?}"))?;
            l.keys(cx, "escape");
            l.right_click(cx, "feature:Sketch 2");
            l.keys(cx, "escape");
            l.right_click(cx, "feature:Extrude 1");
            let rows = l.menu(cx);
            let after = rows.iter().position(|r| r == "Add selection to folder…").and_then(|k| rows.get(k + 1)).cloned();
            expect((after.as_deref(), l.selected(cx)), (Some("Section view…"), Vec::new()), &format!("after Sketch 2's menu: rows {rows:?}"))?;
            l.keys(cx, "escape");
            l.click(cx, "feature:Extrude 1", NONE);
            l.right_click(cx, "feature:Extrude 1");
            let rows = l.menu(cx);
            expect(rows.iter().any(|r| r == "Section view…"), false, &format!("after a click: rows {rows:?}"))
        } },
        Row { id: "menu / a feature and a part, on the part", live: "the one-part menu without Copy Part 2", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            l.right_click(cx, "part:Part 2");
            expect(l.menu(cx), names(&["Rename", "Properties…", "Assign material…", "Edit appearance…", "Copy here…", "Create Drawing of Part 2…", "Export…", "Hide", "Hide other parts", "Hide all parts", "Isolate…", "Make transparent…", "Zoom to selection", "Delete…"]), "rows")
        } },
        Row { id: "menu / a feature and a default plane, on the feature", live: "Size to Part Studio | Hide other planes | Hide all planes | Section view… | Clear selection | Add appearance to feature… (no Delete; live's document had no Plane feature: its plane is Top)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Top", NONE);
            l.right_click(cx, "feature:Extrude 1");
            expect(l.menu(cx), names(&["Size to Part Studio", "Hide other planes", "Hide all planes", "Section view…", "Clear selection", "Add appearance to feature…"]), "rows")
        } },
        Row { id: "menu / one part", live: "Rename | Properties… | Assign material… | Edit appearance… | Copy here… | Copy Part 1 | Create Drawing of Part 1… | Export… | Where used… | Hide | Hide other parts | Hide all parts | Isolate… | Make transparent… | Zoom to selection | Delete…", gap: false, check: |l, cx| {
            l.right_click(cx, "part:Part 1");
            expect(l.menu(cx), names(&["Rename", "Properties…", "Assign material…", "Edit appearance…", "Copy here…", "Copy Part 1", "Create Drawing of Part 1…", "Export…", "Where used…", "Hide", "Hide other parts", "Hide all parts", "Isolate…", "Make transparent…", "Zoom to selection", "Delete…"]), "rows")
        } },
        Row { id: "menu / a face selected, on its part", live: "part-menu-edit-material step 12 (a face of Part 1 selected): Copy Part 1 and Where used… stay", gap: false, check: |l, cx| {
            cx.update(|cx| {
                l.view.update(cx, |v, _| {
                    v.selection = v.display.bodies.iter().find(|b| b.name == "Part 1").and_then(|b| b.face_refs.first().cloned()).into_iter().collect();
                })
            });
            l.right_click(cx, "part:Part 1");
            let rows = l.menu(cx);
            expect((rows.iter().any(|r| r == "Copy Part 1"), rows.iter().any(|r| r == "Where used…")), (true, true), "(Copy Part 1, Where used…)")
        } },
        Row { id: "menu / the row and a face selected", live: "cm1216-part-row s40 (Part 1's row, then a face of it): no Copy Part 1, Where used… stays", gap: false, check: |l, cx| {
            cx.update(|cx| {
                l.view.update(cx, |v, _| {
                    let b = v.display.bodies.iter().find(|b| b.name == "Part 1");
                    v.selection = b.map(|b| Reference::Body(b.id.clone())).into_iter().chain(b.and_then(|b| b.face_refs.first().cloned())).collect();
                })
            });
            l.right_click(cx, "part:Part 1");
            let rows = l.menu(cx);
            expect((rows.iter().any(|r| r == "Copy Part 1"), rows.iter().any(|r| r == "Where used…")), (false, true), "(Copy Part 1, Where used…)")
        } },
        Row { id: "menu / two parts", live: "Properties… | Assign material for 2 parts… | Edit appearance for 2 parts… | Check interference for 2 parts… | Boolean | Copy 2 items | Hide | Hide other parts | Hide all parts | Isolate… | Make transparent… | Export… | Delete", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            l.right_click(cx, "part:Part 2");
            expect(l.menu(cx), names(&["Properties…", "Assign material for 2 parts…", "Edit appearance for 2 parts…", "Check interference for 2 parts…", "Boolean", "Copy 2 items", "Hide", "Hide other parts", "Hide all parts", "Isolate…", "Make transparent…", "Export…", "Delete"]), "rows")
        } },
        Row { id: "menu / every part: no Hide other / all parts", live: "qa4 r4 s5, 3 of 3 parts: Properties… | Assign material for 3 parts… | Edit appearance for 3 parts… | Check interference for 3 parts… | Boolean | Copy 3 items | Hide | Isolate… | Make transparent… | Export… | Delete (Release… left out: the plan's lock)", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            l.click(cx, "part:Part 3", NONE);
            l.right_click(cx, "part:Part 3");
            expect(l.menu(cx), names(&["Properties…", "Assign material for 3 parts…", "Edit appearance for 3 parts…", "Check interference for 3 parts…", "Boolean", "Copy 3 items", "Hide", "Isolate…", "Make transparent…", "Export…", "Delete"]), "rows")
        } },
        Row { id: "parts / the Parts header's menu shows and hides the parts list properties", live: "right-clicking 'Parts (n)': one item, 'Show parts list properties'; on, each part row shows its state chip 'In progress' (#eeeeee, 20 px high, radius 3) after its name; the item then reads 'Hide parts list properties' (live rn-1222-1223 pl1 / pl2.json, Onshape 1.222)", gap: false, check: |l, cx| {
            let chip = |l: &List, cx: &mut TestAppContext| {
                let part = cx.update(|cx| l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.id.clone()))?;
                l.bounds(cx, &format!("part-state-{part}")).map(|b| f32::from(b.size.height).round())
            };
            let before = chip(l, cx);
            l.right_click(cx, "section:parts");
            let off = l.menu(cx);
            let at = l.bounds(cx, "menu:Show parts list properties").ok_or("no Show parts list properties row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let on = chip(l, cx);
            l.right_click(cx, "section:parts");
            let menu_on = l.menu(cx);
            let at = l.bounds(cx, "menu:Hide parts list properties").ok_or("no Hide parts list properties row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            expect((before, off, on, menu_on, chip(l, cx)), (None, names(&["Show parts list properties"]), Some(20.0), names(&["Hide parts list properties"]), None), "(chip before, the header's menu, chip height on, the menu on, chip after hiding)")
        } },
        Row { id: "menu / a hidden part", live: "… Show, Show all parts, Isolate… (no Hide other / all parts; live2 view-tools-1118)", gap: false, check: |l, cx| {
            let hidden = |cx: &gpui_kit::App| l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.hidden);
            l.right_click(cx, "part:Part 1");
            let at = l.bounds(cx, "menu:Hide").ok_or("no Hide row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| hidden(cx) == Some(true));
            l.right_click(cx, "part:Part 1");
            let menu = l.menu(cx);
            let pos = |t: &str| menu.iter().position(|m| m == t);
            let ok = pos("Show").zip(pos("Show all parts")).zip(pos("Isolate…")).is_some_and(|((a, b), c)| b == a + 1 && c == b + 1) && pos("Hide other parts").is_none();
            expect(ok, true, &format!("rows {menu:?}"))
        } },
        Row { id: "menu / the Top plane row", live: "Rename | New sketch…, Offset plane…, Size to Part Studio | Hide, Hide other planes, Hide all planes | Section view… | Zoom to selection, View normal to | Show dependencies… (Add comment: cloud; live ctx-menus-1117 row-top-plane, qa MENU-TOP-ROW-SECTION-GROUP)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Top");
            expect(l.menu_grouped(cx), names(&["Rename", "———", "New sketch…", "Offset plane…", "Size to Part Studio", "———", "Hide", "Hide other planes", "Hide all planes", "———", "Section view…", "———", "Zoom to selection", "View normal to", "———", "Show dependencies…"]), "rows")
        } },
        Row { id: "menu / the Top row's Section view… opens on Top", live: "a floating 'Section view' dialog, Exclude / Include, 'Section plane 1 (Top)' already in Section planes, Items to exclude empty; the arrow's shaft starts at its ring on the origin (live cov-1120 R9, sv1-open.png)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Top");
            let at = l.bounds(cx, "menu:Section view…").ok_or("no Section view… row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let got = cx.update(|cx| {
                let v = l.view.read(cx);
                (v.ui.section_dialog.as_ref().map(|d| d.items.len()), v.section_chips(), v.section_arrow().is_some_and(|a| a.length.abs() < 1e-5))
            });
            l.keys(cx, "escape");
            expect(got, (Some(0), vec![(1, "Top".to_string())], true), "(the dialog's items to exclude, its planes (number, name), the arrow's shaft from its base ring: qa FEEL-SECTION-ARROW-FOOT)")
        } },
        Row { id: "menu / the Origin row", live: "Rename | Hide | Show dependencies… (live ctx-menus-1117 row-origin)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Origin");
            expect(l.menu(cx), names(&["Rename", "Hide", "Show dependencies…"]), "rows")
        } },
        Row { id: "menu / the rollback bar", live: "no menu", gap: false, check: |l, cx| {
            let at = l.bounds(cx, "rollback").ok_or("no rollback bar")?.center();
            l.press(cx, at, MouseButton::Right, NONE, 1);
            expect(l.menu(cx), names(&[]), "rows")
        } },
        Row { id: "drag / a row's top half drops before it", live: "Extrude 3 onto Sketch 2's top half: before Sketch 2; the selection as before (nothing: live 08:18, feature-row-drag-above)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 2", 6.));
            l.drag(cx, from, to, true);
            expect((l.order(cx), l.selected(cx)), (names(&["Sketch 1", "Extrude 1", "Extrude 3", "Sketch 2", "Extrude 2", "Plane 1", "Sketch 3"]), names(&[])), "order, selected")
        } },
        Row { id: "drag / a row's bottom half drops after it", live: "Extrude 3 onto Extrude 1's bottom half: after Extrude 1", gap: false, check: |l, cx| {
            let h = f32::from(l.bounds(cx, "feature:Extrude 1").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Extrude 1", h - 6.));
            l.drag(cx, from, to, true);
            expect(l.order(cx), names(&["Sketch 1", "Extrude 1", "Extrude 3", "Sketch 2", "Extrude 2", "Plane 1", "Sketch 3"]), "order")
        } },
        Row { id: "drag / carries the selection, in list order", live: "Plane 1 selected, Extrude 3 dragged before Sketch 2: Plane 1, Extrude 3 move together; Plane 1 stays selected", gap: false, check: |l, cx| {
            l.click(cx, "feature:Plane 1", NONE);
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 2", 6.));
            l.drag(cx, from, to, true);
            expect((l.order(cx), l.selected(cx)), (names(&["Sketch 1", "Extrude 1", "Plane 1", "Extrude 3", "Sketch 2", "Extrude 2", "Sketch 3"]), names(&["Plane 1"])), "order, selected")
        } },
        Row { id: "drag / no refusal for dependencies", live: "Extrude 3 dropped above Sketch 3 moves (then fails), no message", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 3", 6.));
            l.drag(cx, from, to, true);
            expect(l.order(cx), names(&["Sketch 1", "Extrude 1", "Sketch 2", "Extrude 2", "Plane 1", "Extrude 3", "Sketch 3"]), "order")
        } },
        Row { id: "drag / released over the canvas: cancelled", live: "order unchanged", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.canvas(cx));
            l.drag(cx, from, to, true);
            expect(l.order(cx), names(&FEATURES), "order")
        } },
        Row { id: "drag / off the list the line stays", live: "the drop line stays at its last spot while the pointer is off the list (drag_ghost_outside_list)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 2", 6.));
            l.drag(cx, from, to, false);
            let on = cx.update(|cx| l.view.read(cx).ui.feature_drop.get());
            let canvas = l.canvas(cx);
            l.event(cx, MouseMoveEvent { position: canvas, pressed_button: Some(MouseButton::Left), modifiers: NONE });
            draw(cx, l.window);
            let off = cx.update(|cx| l.view.read(cx).ui.feature_drop.get());
            l.keys(cx, "escape");
            l.release(cx, canvas);
            expect((on.is_some(), off == on), (true, true), "a slot over Sketch 2, the same one off the list")
        } },
        Row { id: "drag / Escape cancels", live: "order unchanged after Escape and a release on Sketch 2", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 2", 6.));
            l.drag(cx, from, to, false);
            l.keys(cx, "escape");
            l.release(cx, to);
            expect(l.order(cx), names(&FEATURES), "order")
        } },
        Row { id: "drag / default geometry can't be dragged", live: "pressing Top and moving 40 px starts no drag", gap: false, check: |l, cx| {
            let from = l.at(cx, "feature:Top");
            l.drag(cx, from, point(from.x, from.y + px(40.)), false);
            let d = l.dragging(cx);
            l.release(cx, from);
            expect(d, false, "dragging")
        } },
        Row { id: "drag / onto default geometry: nothing", live: "Extrude 3 released on Right: order unchanged", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at(cx, "feature:Right"));
            l.drag(cx, from, to, true);
            expect(l.order(cx), names(&FEATURES), "order")
        } },
        Row { id: "Parts list / parts can't be dragged", live: "no drag, order unchanged", gap: false, check: |l, cx| {
            let from = l.at(cx, "part:Part 1");
            l.drag(cx, from, point(from.x, from.y + px(40.)), false);
            let d = l.dragging(cx);
            l.release(cx, from);
            expect(d, false, "dragging")
        } },
        Row { id: "Parts list / Rename: whole name selected, Esc cancels, Enter commits", live: "row menu › Rename: an inline box with 'Part 2' all selected; Esc keeps the old name; 'Foo' + Enter renames (live2 parts-list-1118)", gap: false, check: |l, cx| {
            let part_rename = |l: &List, cx: &mut TestAppContext| {
                l.right_click(cx, "part:Part 2");
                let at = l.bounds(cx, "menu:Rename").expect("no Rename row").center();
                l.press(cx, at, MouseButton::Left, NONE, 1);
            };
            let parts = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).display.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>());
            part_rename(l, cx);
            let input = cx.update(|cx| l.view.read(cx).ui.part_renaming.as_ref().map(|(_, st, _)| (st.read(cx).value().to_string(), st.read(cx).selected_range().len())));
            l.keys(cx, "x escape");
            let esc = (cx.update(|cx| l.view.read(cx).ui.part_renaming.is_some()), parts(cx));
            part_rename(l, cx);
            l.keys(cx, "F o o enter");
            wait_until(cx, l.window, |cx| l.view.read(cx).display.bodies.iter().any(|b| b.name == "Foo"));
            let entered = (cx.update(|cx| l.view.read(cx).ui.part_renaming.is_some()), parts(cx));
            let three = |b: &str| names(&["Part 1", b, "Part 3"]);
            expect((input, esc, entered), (Some(("Part 2".to_string(), 6)), (false, three("Part 2")), (false, three("Foo"))), "(input, after x + Esc, after Foo + Enter)")
        } },
        Row { id: "Parts list / a click away commits a rename", live: "'Bar' then a click in the graphics renames the part (live2 parts-list-1118)", gap: false, check: |l, cx| {
            l.right_click(cx, "part:Part 2");
            let at = l.bounds(cx, "menu:Rename").ok_or("no Rename row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            l.keys(cx, "B a r");
            let at = l.canvas(cx);
            l.press(cx, at, MouseButton::Left, NONE, 1);
            // The rename regenerates the studio before the list shows it (a loaded host: not within the press).
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.iter().any(|b| b.name == "Bar"));
            let parts = cx.update(|cx| l.view.read(cx).display.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>());
            expect((cx.update(|cx| l.view.read(cx).ui.part_renaming.is_some()), parts), (false, names(&["Part 1", "Bar", "Part 3"])), "(still renaming, names)")
        } },
        Row { id: "Parts list / Shift+N renames a selected part, F2 nothing", live: "Shift+N on the selected Part 1 row opens the same box; F2 opens nothing (live2 parts-list-1118)", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", NONE);
            l.keys(cx, "f2");
            let f2 = cx.update(|cx| l.view.read(cx).ui.part_renaming.is_some());
            l.keys(cx, "shift-n");
            let value = cx.update(|cx| l.view.read(cx).ui.part_renaming.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
            expect((f2, value), (false, Some("Part 1".to_string())), "(renaming after F2, the box after Shift+N)")
        } },
        Row { id: "keys / Tab from the graphics: Measure, Analysis tools, Mass properties, then out; Shift+Tab back", live: "after a click on empty graphics: Tab -> Show measure details -> Show analysis tools -> Display mass and section properties -> out of the page (then Share); Shift+Tab walks back; no list row or toolbar button is a stop (live2 keys-1118 (2))", gap: false, check: |l, cx| {
            let at = |cx: &mut TestAppContext| {
                cx.update_window(l.window, |_, w, cx| {
                    let v = l.view.read(cx);
                    if v.focus.is_focused(w) {
                        return Some("graphics");
                    }
                    v.ui.eval_stops.iter().position(|h| h.is_focused(w)).map(|i| ["measure", "analysis", "mass"][i])
                })
                .unwrap()
            };
            let canvas = l.canvas(cx);
            l.press(cx, canvas, MouseButton::Left, NONE, 1);
            let start = at(cx);
            let mut forward = Vec::new();
            for _ in 0..4 {
                l.keys(cx, "tab");
                forward.push(at(cx));
            }
            l.press(cx, canvas, MouseButton::Left, NONE, 1);
            l.keys(cx, "tab tab tab");
            let mut back = Vec::new();
            for _ in 0..3 {
                l.keys(cx, "shift-tab");
                back.push(at(cx));
            }
            // Space on the focused Measure button pins the measure panel (GPUI clicks on the release); Enter likewise.
            l.keys(cx, "tab space");
            l.event(cx, gpui_kit::KeyUpEvent { keystroke: gpui_kit::Keystroke::parse("space").unwrap() });
            draw(cx, l.window);
            let pinned = cx.update(|cx| l.view.read(cx).ui.measure_pinned);
            // Enter on Mass properties opens it.
            l.keys(cx, "tab tab enter");
            l.event(cx, gpui_kit::KeyUpEvent { keystroke: gpui_kit::Keystroke::parse("enter").unwrap() });
            draw(cx, l.window);
            let mass = cx.update(|cx| l.view.read(cx).show_mass);
            let want_forward = vec![Some("measure"), Some("analysis"), Some("mass"), None];
            let want_back = vec![Some("analysis"), Some("measure"), Some("graphics")];
            expect((start, forward, back, pinned, mass), (Some("graphics"), want_forward, want_back, true, true), "(focus after the click, after each Tab, after each Shift+Tab from Mass, Measure pinned by Space, Mass open by Enter)")
        } },
        Row { id: "click / a face or edge in the graphics relates its feature and part rows", live: "the face's (edge's) feature row and its part's row related rgb(236,240,244), neither selected (live2 11-17 sel-feel)", gap: false, check: |l, cx| {
            let mut got = Vec::new();
            for edge in [false, true] {
                l.keys(cx, "space");
                cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                    let b = v.display.bodies.iter().find(|b| b.name == "Part 1").unwrap();
                    let r = if edge { b.edge_refs.first().cloned() } else { b.face_refs.first().cloned() };
                    let pick = r.and_then(|r| v.built.as_ref().and_then(|bt| bt.picks.ids_for(&r).first().copied()));
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::Click { pick, position: glam::DVec2::new(500., 300.), modifiers: NONE }, w, cx);
                }))
                .unwrap();
                draw(cx, l.window);
                got.push(cx.update(|cx| {
                    let v = l.view.read(cx);
                    let b = v.display.bodies.iter().find(|b| b.name == "Part 1").cloned().unwrap();
                    let mut related: Vec<String> = v.studio(cx).map(|s| s.features.iter().filter(|f| v.row_ctx.related.contains(&f.id)).map(|f| f.name.clone()).collect()).unwrap_or_default();
                    related.sort();
                    (v.selection.len(), v.selected_features.len(), related, v.part_row_flags(&b, cx))
                }));
            }
            let want = (1, 0, names(&["Extrude 1"]), (false, true));
            expect(got, vec![want.clone(), want], "(selected in the graphics, rows selected, rows related, Part 1's row (selected, related)) after a face's click, an edge's")
        } },
        Row { id: "Parts list / a dialog field's edge relates its part; a preview's new part bold", live: "workflow 21 (qa PARTS-ROW-OF-PICK, tickets/wf21-parts.png): the part of the face or edge in Helix's field related (#ECF0F4, a 1 px #90CEF1 line under it); the Revolve preview's new Part 1 bold", gap: false, check: |l, cx| {
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                v.selection.clear();
                v.start_feature("fillet", w, cx);
                let edge = v.display.bodies.iter().find(|b| b.name == "Part 1").and_then(|b| b.edge_refs.first().cloned());
                let d = v.edit.as_ref().expect("the Fillet dialog").dialog.clone();
                d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(edge.into_iter().collect()), cx));
            }))
            .unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            draw(cx, l.window);
            let flags = |cx: &gpui_kit::App| {
                let v = l.view.read(cx);
                let mut rows: Vec<(String, (bool, bool), bool)> = v.display.bodies.iter().map(|b| (b.name.clone(), v.part_row_flags(b, cx), v.part_row_new(b, cx))).collect();
                rows.sort();
                rows
            };
            let fillet = cx.update(|cx| flags(cx).into_iter().filter(|r| r.1 != (false, false) || r.2).collect::<Vec<_>>());
            l.keys(cx, "escape");
            wait_until(cx, l.window, |cx| l.view.read(cx).edit.is_none() && !l.view.read(cx).ui_busy());
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                let sk = v.display.sketches.iter().find(|s| v.studio(cx).and_then(|st| st.feature(s.feature)).is_some_and(|f| f.name == "Sketch 1")).expect("Sketch 1");
                let region = Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().expect("a region").key.clone() };
                v.start_feature("extrude", w, cx);
                let d = v.edit.as_ref().expect("the Extrude dialog").dialog.clone();
                d.update(cx, |d, cx| {
                    d.set_value("entities", noshape_model::ParamValue::Query(vec![region]), cx);
                    // Picked as the user's (the default New clicked again sets nothing).
                    d.set_value("operationType", noshape_model::ParamValue::Enum("NEW".into()), cx);
                    d.user_set.insert("operationType".into());
                });
            }))
            .unwrap();
            wait_until(cx, l.window, |cx| {
                let v = l.view.read(cx);
                !v.ui_busy() && v.edit.as_ref().is_some_and(|e| v.display.bodies.iter().any(|b| b.id.feature == e.dialog.read(cx).feature.id))
            });
            draw(cx, l.window);
            let bold = cx.update(|cx| flags(cx).into_iter().filter(|r| r.2).count());
            l.keys(cx, "escape");
            expect((fillet, bold), (vec![("Part 1".to_string(), (false, true), false)], 1), "(the rows tinted with Fillet's edge picked: (name, (selected, related), bold), the Extrude preview's bold rows)")
        } },
        Row { id: "click / a sketch region relates only its sketch", live: "Sketch 1's row related, not the Extrude that used it nor the part on it; no row selected (live2 11-17 sel-feel)", gap: false, check: |l, cx| {
            l.keys(cx, "space");
            cx.update(|cx| l.view.update(cx, |v, cx| {
                let sk = v.display.sketches.iter().find(|s| v.studio(cx).and_then(|st| st.feature(s.feature)).is_some_and(|f| f.name == "Sketch 1")).unwrap();
                v.selection = vec![Reference::SketchRegion { sketch: sk.feature, key: sk.regions.first().unwrap().key.clone() }];
                v.refresh_scene(false, cx);
                cx.notify();
            }));
            draw(cx, l.window);
            let got = cx.update(|cx| {
                let v = l.view.read(cx);
                let b = v.display.bodies.iter().find(|b| b.name == "Part 1").cloned().unwrap();
                let related: Vec<String> = v.studio(cx).map(|s| s.features.iter().filter(|f| v.row_ctx.related.contains(&f.id)).map(|f| f.name.clone()).collect()).unwrap_or_default();
                (v.selected_features.len(), related, v.part_row_flags(&b, cx))
            });
            expect(got, (0, names(&["Sketch 1"]), (false, false)), "(rows selected, rows related, Part 1's row (selected, related))")
        } },
        Row { id: "Parts list / a part hovered in the graphics leaves its row as is", live: "Part 2 outlined in the graphics, its row gets no hover or related tint: the link runs list -> graphics only (live2 parts-list-1118 c1)", gap: false, check: |l, cx| {
            cx.update(|cx| {
                l.view.update(cx, |v, cx| {
                    let face = v.display.bodies.iter().find(|b| b.name == "Part 2").and_then(|b| b.face_refs.first().cloned());
                    v.hover = face;
                    v.refresh_scene(false, cx);
                })
            });
            draw(cx, l.window);
            let flags = cx.update(|cx| {
                let v = l.view.read(cx);
                let b = v.display.bodies.iter().find(|b| b.name == "Part 2").cloned();
                (v.hover.is_some(), b.map(|b| v.part_row_flags(&b, cx)))
            });
            expect(flags, (true, Some((false, false))), "(hovered, Part 2's row (selected, related))")
        } },
        Row { id: "sketching / later rows grey and the Parts list follows, ✗ brings them back", live: "Sketch 2 edited: Extrude 2 and the rows after it grey italic (not computed), Parts (2) -> Parts (1), Final offered; ✗ brings everything back (live2 sketch-entry-1118 e1)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Sketch 2");
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).sketch.is_some());
            draw(cx, l.window);
            let greyed = |cx: &mut TestAppContext| cx.update(|cx| {
                let v = l.view.read(cx);
                v.studio(cx).map(|s| s.features.iter().enumerate().filter(|(i, _)| *i >= v.row_ctx.rollback).map(|(_, f)| f.name.clone()).collect::<Vec<_>>()).unwrap_or_default()
            });
            let parts = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).display.bodies.len());
            let offered = cx.update(|cx| l.view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).final_available));
            let editing = (l.editing(cx), greyed(cx), parts(cx), offered);
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 3);
            draw(cx, l.window);
            let after = (l.editing(cx), greyed(cx), parts(cx));
            expect((editing, after), ((Some("Sketch 2".to_string()), names(&["Extrude 2", "Plane 1", "Sketch 3", "Extrude 3"]), 1, Some(true)), (None, names(&[]), 3)), "(editing, grey rows, parts, Final offered) while Sketch 2 is edited, after ✗")
        } },
        Row { id: "sketching / another row clicked does nothing", live: "Extrude 1 clicked while Sketch 2 is edited: the sketch stays open, nothing selected, no dialog (live2 sketch-entry-1118)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Sketch 2");
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).sketch.is_some());
            draw(cx, l.window);
            l.click(cx, "feature:Extrude 1", NONE);
            let after = (l.editing(cx), cx.update(|cx| l.view.read(cx).sketch.is_some()), l.selected(cx));
            expect(after, (Some("Sketch 2".to_string()), true, names(&[])), "(editing, sketch open, selected) after the click")
        } },
        Row { id: "keys / Delete on a used sketch: no dialog, its user fails", live: "Sketch 1 selected, Delete: gone at once, no dialog; Extrude 1 red, its tooltip 'Extrude 1 did not regenerate properly: Select face or sketch region to extrude.' then '1 missing selection' (live2 keys-1118)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.keys(cx, "delete");
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).studio(cx).is_some_and(|s| s.features.iter().all(|f| f.name != "Sketch 1")));
            let dialog = (cx.update(|cx| l.view.read(cx).edit.is_some()), cx.update(|cx| l.view.read(cx).context_menu.is_some()));
            l.hover(cx, "feature:Extrude 1", 450);
            let tip = crate::ui_script::shown_tooltip();
            expect((dialog, tip), ((false, false), Some("Extrude 1 did not regenerate properly: Select face or sketch region to extrude.\n1 missing selection".to_string())), "((a dialog, a menu), Extrude 1's tooltip)")
        } },
        Row { id: "rollback bar / its whole row grabs", live: "a drag from the row's top edge (outside the 7 px bar) onto Extrude 1's bottom half rolls back to after Extrude 1", gap: false, check: |l, cx| {
            let h = f32::from(l.bounds(cx, "feature:Extrude 1").ok_or("no row")?.size.height);
            let (from, to) = (l.at_y(cx, "rollback", 2.), l.at_y(cx, "feature:Extrude 1", h - 6.));
            l.drag(cx, from, to, true);
            expect(l.rolled_to(cx), Some("Extrude 1".to_string()), "rolled to")
        } },
        Row { id: "rollback bar / a row's top half: before it", live: "the bar dropped on Extrude 2's top half rolls back to after Sketch 2", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            expect(l.rolled_to(cx), Some("Sketch 2".to_string()), "rolled to")
        } },
        Row { id: "rollback bar / the drag starts past 6 px", live: "3 px steps from the bar: no drop line at 3 or 6 px, a line at 9 (live2 ps-feel2-1118)", gap: false, check: |l, cx| {
            let from = l.at(cx, "rollback");
            l.event(cx, MouseMoveEvent { position: from, pressed_button: None, modifiers: NONE });
            l.event(cx, MouseDownEvent { button: MouseButton::Left, position: from, modifiers: NONE, click_count: 1, first_mouse: false });
            let mut got = Vec::new();
            for dy in [3., 6., 9.] {
                l.event(cx, MouseMoveEvent { position: point(from.x, from.y - px(dy)), pressed_button: Some(MouseButton::Left), modifiers: NONE });
                draw(cx, l.window);
                got.push(l.dragging(cx));
            }
            l.keys(cx, "escape");
            l.release(cx, point(from.x, from.y - px(9.)));
            expect(got, vec![false, false, true], "dragging at 3, 6, 9 px")
        } },
        Row { id: "drag / a feature row's drag starts past about 5.5 px", live: "the ghost and drop line at 6 px straight down and 7.1 px diagonally, none at 5 or 5.7 (live list-1119; ours started past 2)", gap: false, check: |l, cx| {
            let from = l.at(cx, "feature:Extrude 1");
            let mut got = Vec::new();
            for (dx, dy) in [(0., 5.), (0., 6.), (4., 4.), (5., 5.)] {
                l.event(cx, MouseMoveEvent { position: from, pressed_button: None, modifiers: NONE });
                l.event(cx, MouseDownEvent { button: MouseButton::Left, position: from, modifiers: NONE, click_count: 1, first_mouse: false });
                let to = point(from.x + px(dx), from.y + px(dy));
                l.event(cx, MouseMoveEvent { position: to, pressed_button: Some(MouseButton::Left), modifiers: NONE });
                draw(cx, l.window);
                got.push(l.dragging(cx));
                l.keys(cx, "escape");
                l.release(cx, to);
            }
            expect(got, vec![false, true, false, true], "dragging at 5 / 6 px down, 5.7 / 7.1 px diagonally")
        } },
        Row { id: "rollback bar / while held nothing moves or greys", live: "the 'Rollback bar' chip follows the pointer, the insertion line shows the slot, the row under it lit (live cov-1120 R8); the bar stays at its old place, nothing greys (live2 featurelist-feel 1)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 1", 6.));
            l.drag(cx, from, to, false);
            let filled = cx.update(|cx| {
                let v = l.view.read(cx);
                v.studio(cx).and_then(|s| s.features.iter().filter(|f| v.row_hover_filled(f.id, cx)).map(|f| f.name.clone()).next())
            });
            let held = (l.dragging(cx), cx.update(|cx| l.view.read(cx).ui.feature_drop.get().is_some()), l.rolled_to(cx), cx.update(|cx| l.view.read(cx).display.bodies.len()), l.lit_row(cx), filled);
            l.keys(cx, "escape");
            l.release(cx, to);
            expect(held, (true, true, Some("Extrude 3".to_string()), 3, Some("Extrude 1".to_string()), Some("Extrude 1".to_string())), "(dragging, a slot shown, rolled to, parts, the row's geometry lit under it, its fill: qa FEEL-ROLLBACK-DROP-ROW)")
        } },
        Row { id: "rollback bar / the roll comes on release, one undo step", live: "held below Extrude 1 nothing rolls and Undo stays off; on release the features below roll back and Undo turns on (live hist25-rb-held-mid)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, false);
            let held = (l.rolled_to(cx), cx.update(|cx| l.view.read(cx).undo_redo_state(cx).0));
            l.release(cx, to);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let released = (l.rolled_to(cx), cx.update(|cx| l.view.read(cx).undo_redo_state(cx).0));
            expect((held, released), ((Some("Extrude 3".to_string()), false), (Some("Sketch 2".to_string()), true)), "((rolled to, Undo on) held, released)")
        } },
        Row { id: "rollback bar / released over the graphics drops at its last line", live: "held at Extrude 2's top, moved out over the graphics and released there: the bar drops at that line (live2 hm1220-flist-rbesc heldcanvas)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, false);
            let out = point(to.x + px(700.), to.y);
            for k in 1..=10 {
                l.event(cx, MouseMoveEvent { position: point(to.x + px(70. * k as f32), to.y), pressed_button: Some(MouseButton::Left), modifiers: NONE });
                draw(cx, l.window);
            }
            l.release(cx, out);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect(l.rolled_to(cx), Some("Sketch 2".to_string()), "rolled to")
        } },
        Row { id: "row menu / a selected rolled-back row offers Clear selection", live: "rolled to Sketch 2, Extrude 2's row clicked (selects it) and right-clicked: Rename | Add selection to folder… | Suppress, Dynamic suppression | Clear selection | Roll to here, Roll to end | Delete (live2 hm1220-flist-rbdbl s42; Add comment: cloud)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            l.click(cx, "feature:Extrude 2", NONE);
            l.right_click(cx, "feature:Extrude 2");
            let menu = l.menu(cx);
            l.keys(cx, "escape");
            expect(menu, names(&["Rename", "Add selection to folder…", "Suppress", "Dynamic suppression", "Clear selection", "Roll to here", "Roll to end", "Delete"]), "menu")
        } },
        Row { id: "row menu / a suppressed sketch counts as shown", live: "Sketch 1 hidden, Sketch 2 suppressed (not hidden), Extrude 1 selected, Sketch 2's row Ctrl+clicked: Hide other sketches, Hide all sketches, no Show all sketches (live2 hm1220-flist-multisel s41)", gap: false, check: |l, cx| {
            cx.update(|cx| {
                let (doc, tab) = { let v = l.view.read(cx); (v.doc.clone(), v.tab) };
                doc.update(cx, |d, cx| d.edit_studio(tab, "Suppress", cx, |ps| {
                    for f in ps.features.iter_mut().filter(|f| f.name == "Sketch 1" || f.name == "Sketch 2") {
                        f.hidden = f.name == "Sketch 1";
                        f.suppressed = f.name == "Sketch 2";
                    }
                }));
            });
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            draw(cx, l.window);
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Sketch 2", Modifiers { control: true, ..Default::default() });
            let menu = l.menu(cx);
            l.keys(cx, "escape");
            let has = |n: &str| menu.iter().any(|m| m == n);
            expect((has("Hide other sketches"), has("Hide all sketches"), has("Show all sketches")), (true, true, false), &format!("{menu:?}"))
        } },
        Row { id: "rollback bar / Esc while held cancels the drag", live: "the bar held below Sketch 1, Esc, then released: nothing rolls, Undo stays off (live hist25-rb-escape-held)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 1", 6.));
            l.drag(cx, from, to, false);
            l.keys(cx, "escape");
            let dragging = l.dragging(cx);
            l.release(cx, to);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((dragging, l.rolled_to(cx), cx.update(|cx| l.view.read(cx).undo_redo_state(cx).0)), (false, Some("Extrude 3".to_string()), false), "(dragging after Esc, rolled to after the release, Undo on)")
        } },
        Row { id: "rollback bar / no roll with a feature dialog open", live: "with a new Fillet's dialog open the bar dragged below Extrude 1 and released rolls nothing; the dialog stays (live hist25-rb-dialog-open)", gap: false, check: |l, cx| {
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((l.rolled_to(cx), cx.update(|cx| l.view.read(cx).edit.is_some())), (Some("Extrude 3".to_string()), true), "(rolled to, the dialog open)")
        } },
        Row { id: "rollback bar / its tooltip 3 px under it, none on it after a drop", live: "'Rollback bar' 3 px under the 7 px bar (its centre ~20 px above the tip's); after a drop on a row no tooltip in 2.2 s, nor after a 1 px move, the row's hover band kept (live cov-1120 R8, rollback-drop-tip-1120; qa FEEL-ROLLBACK-DROP-ROW)", gap: false, check: |l, cx| {
            l.hover(cx, "rollback", 600);
            let shown = crate::ui_script::shown_tooltip();
            let bar = l.bounds(cx, "rollback").ok_or("no bar")?.center().y;
            let tip = l.bounds(cx, "placed-tooltip").ok_or("no tooltip")?.origin.y;
            let gap = (f32::from(tip - bar) - 6.5).abs() < 1.;
            let h = f32::from(l.bounds(cx, "feature:Extrude 1").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 1", h - 6.));
            l.drag(cx, from, to, true);
            forget_tooltip(cx, l.window);
            l.wait(cx, 800);
            let after = crate::ui_script::shown_tooltip();
            let h = f32::from(l.bounds(cx, "feature:Extrude 3").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 3", h - 6.));
            l.drag(cx, from, to, true);
            expect((shown.as_deref(), gap, after), (Some("Rollback bar"), true, None), "(tooltip on hover, 6.5 px under the bar's centre, any tooltip after a drop on a row)")
        } },
        Row { id: "rollback bar / dropped on a row's far side: that row's tooltip on the next hover", live: "the bar dropped 3 px into Fillet 1's top (Fillet 1 moves down under the bar), then the pointer onto Fillet 1: its tooltip 'Fillet 1' (live er391-rollback-above s20, er387-rollback-above)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 3", 3.));
            l.drag(cx, from, to, true);
            let rolled = cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.rollback));
            let at = l.at(cx, "feature:Extrude 3");
            crate::ui_script::clear_tooltip();
            l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
            l.wait(cx, 1500);
            let shown = crate::ui_script::shown_tooltip();
            let h = f32::from(l.bounds(cx, "feature:Extrude 3").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 3", h - 6.));
            l.drag(cx, from, to, true);
            expect((rolled, shown.is_some_and(|t| t.starts_with("Extrude 3"))), (Some(6), true), "(rolled to before Extrude 3, its tooltip on the hover)")
        } },
        Row { id: "rollback bar / held over Top: Top lit with its eye; no tooltip after the drop", live: "the bar dragged onto Top: Top's row lit (its hover band, its eye) and the plane, not the row under the clamped drop line; dropped there, no 'Top' tooltip (live sel-gestures-1122 bar-over-top-held, bar-released-over-top; qa FEEL-ROLLBACK-CLAMP-HOVER)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at(cx, "feature:Top"));
            l.drag(cx, from, to, false);
            let held = cx.update(|cx| {
                let v = l.view.read(cx);
                (v.hover.clone(), v.ui.list_hover, v.ui.rollback_drop_dg.clone())
            });
            l.release(cx, to);
            forget_tooltip(cx, l.window);
            l.wait(cx, 800);
            let after = crate::ui_script::shown_tooltip();
            let h = f32::from(l.bounds(cx, "feature:Extrude 3").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 3", h - 6.));
            l.drag(cx, from, to, true);
            let top = Some(Reference::Plane(noshape_model::reference::DatumPlane::Top));
            expect((held, after), ((top.clone(), None, top), None), "((the hover, the feature row lit, the default row under the bar) held over Top, any tooltip after the drop)")
        } },
        Row { id: "panel / the list toggle: its tooltip, the model kept centred", live: "the toggle's tooltip 'Features and parts', collapsed or not; collapsing widens the canvas, the model moves half the change, its scale kept (live fc-1120 (9), panel-resize.json: canvas 1673 -> 1879 px, centre x 1159 -> 1052)", gap: false, check: |l, cx| {
            let tip = |l: &List, cx: &mut TestAppContext| -> Result<Option<String>, String> {
                let at = l.bounds(cx, "list-toggle").ok_or("no toggle")?.center();
                let away = l.canvas(cx);
                l.event(cx, MouseMoveEvent { position: away, pressed_button: None, modifiers: NONE });
                draw(cx, l.window);
                crate::ui_script::clear_tooltip();
                l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
                l.wait(cx, 1500);
                Ok(crate::ui_script::shown_tooltip())
            };
            let seen = |l: &List, cx: &mut TestAppContext| cx.update(|cx| {
                let vp = l.view.read(cx).viewport.read(cx);
                let (o, w) = (vp.project(glam::DVec3::ZERO), vp.size().x);
                let s = vp.project(glam::DVec3::new(0.01, 0.0, 0.0)).zip(o).map(|(a, b)| (a - b).length());
                (o.map(|o| o.x), w, s)
            });
            let open = tip(l, cx)?;
            let before = seen(l, cx);
            let at = l.bounds(cx, "list-toggle").ok_or("no toggle")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let collapsed = tip(l, cx)?;
            let after = seen(l, cx);
            let at = l.bounds(cx, "list-toggle").ok_or("no toggle")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let ((Some(x0), w0, Some(s0)), (Some(x1), w1, Some(s1))) = (before, after) else { return Err("the origin off screen".into()) };
            // In the canvas's own px (its left edge moved left by the change): the model, kept centred, half of it right.
            let (moved, half) = (x1 - x0, (w1 - w0) / 2.0);
            let centred = w1 > w0 + 100.0 && (moved - half).abs() < 1.0 && (s1 - s0).abs() < 1e-6;
            expect((open.as_deref(), collapsed.as_deref(), centred), (Some("Features and parts"), Some("Features and parts"), true), &format!("(tooltips open / collapsed, centred: width {w0:.0} -> {w1:.0}, origin x {x0:.1} -> {x1:.1}, 1 cm {s0:.2} -> {s1:.2} px)"))
        } },
        Row { id: "rollback bar / on release the rows below grey and the Parts list follows", live: "the bar above Extrude 1: Parts (1) -> Parts (0) here (every part's extrude rolled back); back at the end all three again", gap: false, check: |l, cx| {
            let h = f32::from(l.bounds(cx, "feature:Sketch 1").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Sketch 1", h - 6.));
            l.drag(cx, from, to, true);
            wait_until(cx, l.window, |cx| l.view.read(cx).display.bodies.is_empty());
            let rolled = (l.rolled_to(cx), cx.update(|cx| l.view.read(cx).display.bodies.len()));
            let h = f32::from(l.bounds(cx, "feature:Extrude 3").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 3", h - 6.));
            l.drag(cx, from, to, true);
            wait_until(cx, l.window, |cx| l.view.read(cx).display.bodies.len() == 3);
            let back = (l.rolled_to(cx), cx.update(|cx| l.view.read(cx).display.bodies.len()));
            expect((rolled, back), ((Some("Sketch 1".to_string()), 0), (Some("Extrude 3".to_string()), 3)), "(rolled to, parts) after Sketch 1, back at the end")
        } },
        Row { id: "rollback bar / above the first feature", live: "the bar onto Sketch 1's top half: every feature rolled back, Parts (0)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Sketch 1", 6.));
            l.drag(cx, from, to, true);
            wait_until(cx, l.window, |cx| l.view.read(cx).display.bodies.is_empty());
            expect((l.rolled_to(cx), cx.update(|cx| l.view.read(cx).display.bodies.len())), (None, 0), "(rolled to, parts)")
        } },
        Row { id: "rollback bar / onto default geometry: the top", live: "released over Top it lands above the first feature, everything rolled back (live2 rb-followup 11-18)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at(cx, "feature:Top"));
            l.drag(cx, from, to, true);
            expect(l.rolled_to(cx), None, "rolled to")
        } },
        Row { id: "rollback bar / its menu while rolled back: Roll to end", live: "a right-click on a rolled-back bar: 'Roll to end' alone, which rolls to the end (live2 doc-level-1117 3)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            let at = l.bounds(cx, "rollback").ok_or("no rollback bar")?.center();
            l.press(cx, at, MouseButton::Right, NONE, 1);
            let menu = l.menu(cx);
            let roll = l.bounds(cx, "menu:Roll to end").ok_or("no Roll to end row")?.center();
            l.press(cx, roll, MouseButton::Left, NONE, 1);
            expect((menu, l.rolled_to(cx)), (names(&["Roll to end"]), Some("Extrude 3".to_string())), "(the menu, rolled to after it)")
        } },
        Row { id: "drag / a reorder the history can't take: red, no message", live: "Fillet 1 above its Extrude: the row moves, then reads red rgb(170,37,45) with a warning triangle; no bubble, no refusal (live2 featurelist-feel 2)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 3", 6.));
            l.drag(cx, from, to, true);
            let failed = |cx: &gpui_kit::App| {
                let v = l.view.read(cx);
                let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 3").map(|f| f.id));
                id.and_then(|id| v.display.feature_state(id)).map(|s| s.status)
            };
            wait_until(cx, l.window, |cx| failed(cx).is_some_and(|s| s != noshape_model::display::FeatureStatus::Ok));
            let status = cx.update(|cx| failed(cx));
            expect((l.order(cx)[5].clone(), status.is_some_and(|s| matches!(s, noshape_model::display::FeatureStatus::Error | noshape_model::display::FeatureStatus::Warning))), ("Extrude 3".to_string(), true), "(the moved row, failing)")
        } },
        Row { id: "rename / Enter commits", live: "'Foo' + Enter renames the feature", gap: false, check: |l, cx| {
            rename(l, cx, "Extrude 1");
            l.keys(cx, "F o o enter");
            expect((cx.update(|cx| l.view.read(cx).renaming.is_some()), l.order(cx)[1].clone()), (false, "Foo".to_string()), "(still renaming, name)")
        } },
        Row { id: "rename / a click elsewhere commits", live: "'Bar' then a click in the graphics renames the feature", gap: false, check: |l, cx| {
            rename(l, cx, "Extrude 1");
            l.keys(cx, "B a r");
            let at = l.canvas(cx);
            l.press(cx, at, MouseButton::Left, NONE, 1);
            expect((cx.update(|cx| l.view.read(cx).renaming.is_some()), l.order(cx)[1].clone()), (false, "Bar".to_string()), "(still renaming, name)")
        } },
        Row { id: "keys / F2 on a selected row: nothing", live: "no rename input opens (rename is in the menu only)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.keys(cx, "f2");
            expect(cx.update(|cx| l.view.read(cx).renaming.is_some()), false, "renaming")
        } },
        Row { id: "hover / a renamed feature's tooltip has its type", live: "'Bar [Extrude] <- Sketch 1'", gap: false, check: |l, cx| {
            rename(l, cx, "Extrude 1");
            l.keys(cx, "B a r enter");
            l.hover(cx, "feature:Bar", 450);
            expect(crate::ui_script::shown_tooltip(), Some("Bar [Extrude] <- Sketch 1".to_string()), "tooltip")
        } },
        Row { id: "suppress / from the menu, then Unsuppress", live: "Suppress: the row grey italic and struck through, its part gone; its menu then has Unsuppress, which restores it", gap: false, check: |l, cx| {
            let suppressed = |cx: &gpui_kit::App| l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.suppressed));
            l.right_click(cx, "feature:Extrude 1");
            let at = l.bounds(cx, "menu:Suppress").ok_or("no Suppress row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 2);
            let off = (cx.update(|cx| suppressed(cx)), cx.update(|cx| l.view.read(cx).display.bodies.len()));
            l.right_click(cx, "feature:Extrude 1");
            let at = l.bounds(cx, "menu:Unsuppress").ok_or("no Unsuppress row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 3);
            let on = (cx.update(|cx| suppressed(cx)), cx.update(|cx| l.view.read(cx).display.bodies.len()));
            expect((off, on), ((Some(true), 2), (Some(false), 3)), "(suppressed, parts) after Suppress, after Unsuppress")
        } },
        Row { id: "suppress / the parts left renumber, the consumed sketch drawn", live: "Extrude 2 suppressed: Parts (2) named Part 1, Part 2 (the old Part 3 now Part 2); Sketch 2 drawn (live2 ps-feel2-1118)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Suppress").ok_or("no Suppress row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 2);
            let got = cx.update(|cx| {
                let v = l.view.read(cx);
                let mut parts: Vec<String> = v.display.bodies.iter().map(|b| b.name.clone()).collect();
                parts.sort();
                let sketch2 = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2").map(|f| f.id));
                let drawn = v.display.sketches.iter().find(|s| Some(s.feature) == sketch2).map(|s| !s.hidden);
                (parts, drawn)
            });
            expect(got, (names(&["Part 1", "Part 2"]), Some(true)), "(parts, Sketch 2 drawn)")
        } },
        Row { id: "suppress / two features from one menu: one undo step", live: "Extrude 1 and Extrude 3 selected, Suppress: both struck through, Parts (1); Ctrl+Z restores both (live2 ps-feel2-1118)", gap: false, check: |l, cx| {
            let suppressed = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).map(|s| s.features.iter().filter(|f| f.suppressed).map(|f| f.name.clone()).collect::<Vec<_>>()).unwrap_or_default());
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "feature:Extrude 3", NONE);
            l.right_click(cx, "feature:Extrude 1");
            let at = l.bounds(cx, "menu:Suppress").ok_or("no Suppress row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 1);
            let off = suppressed(cx);
            l.undo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 3);
            expect((off, suppressed(cx)), (names(&["Extrude 1", "Extrude 3"]), Vec::new()), "(suppressed after the menu, after one Ctrl+Z)")
        } },
        Row { id: "double-click / the dialog right of the list, 220 px wide", live: "Extrude 1's dialog at (246, 79) 220 x 352, right of the list (live2 featurelist-feel 3)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Extrude 1");
            let d = l.bounds(cx, "feature-dialog").ok_or("no dialog")?;
            let row = l.bounds(cx, "feature:Extrude 1").ok_or("no row")?;
            let (w, left_of) = (f32::from(d.size.width).round(), d.origin.x > row.origin.x + row.size.width);
            expect((w, left_of), (220., true), "(width, right of the list)")
        } },
        Row { id: "undo / a rename is one step, no toast", live: "Fin -> Fin2 then Ctrl+Z: Fin again; nothing but the change and Undo / Redo's state (live2 doc-level-1117 2)", gap: false, check: |l, cx| {
            rename(l, cx, "Extrude 1");
            l.keys(cx, "F o o enter");
            let can = cx.update(|cx| l.view.read(cx).doc.read(cx).can_undo());
            // (Ctrl+Z goes up to the workspace's Undo, not in this window.)
            l.undo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((can, l.order(cx)[1].clone(), crate::ui_script::noted_message()), (true, "Extrude 1".to_string(), None), "(Undo on after the rename, the name after Ctrl+Z, a message)")
        } },
        Row { id: "undo / hiding a part is one step", live: "context-menu Hide, then Ctrl+Z shows it again", gap: false, check: |l, cx| {
            let hidden = |cx: &gpui_kit::App| l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.hidden);
            l.right_click(cx, "part:Part 1");
            let at = l.bounds(cx, "menu:Hide").ok_or("no Hide row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| hidden(cx) == Some(true));
            l.undo(cx);
            wait_until(cx, l.window, |cx| hidden(cx) == Some(false));
            expect(cx.update(|cx| hidden(cx)), Some(false), "Part 1 hidden after Ctrl+Z")
        } },
        Row { id: "undo / a reorder is one step, Ctrl+Y redoes it", live: "a row dragged, then Ctrl+Z: the old order (202–212 ms); Ctrl+Y: the move again (live featurelist-1125)", gap: false, check: |l, cx| {
            let before = l.order(cx);
            let (from, to) = (l.at(cx, "feature:Extrude 3"), l.at_y(cx, "feature:Sketch 2", 6.));
            l.drag(cx, from, to, true);
            let moved = l.order(cx);
            l.undo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let undone = l.order(cx);
            l.redo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((undone == before, l.order(cx) == moved, moved != before), (true, true, true), "(Ctrl+Z restores the order, Ctrl+Y moves again, the drag moved)")
        } },
        Row { id: "undo / a rollback move is one step, Ctrl+Y redoes it", live: "the bar dropped higher, then Ctrl+Z: back at the end; Ctrl+Y: rolled back again (live featurelist-1125: rollbackIndex 7 -> 3 -> 7 -> 3)", gap: false, check: |l, cx| {
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            let moved = l.rolled_to(cx);
            l.undo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            let undone = l.rolled_to(cx);
            l.redo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            expect((moved, undone, l.rolled_to(cx)), (Some("Sketch 2".to_string()), Some("Extrude 3".to_string()), Some("Sketch 2".to_string())), "(rolled to after the drop, after Ctrl+Z: the end, after Ctrl+Y)")
        } },
        Row { id: "menu / Delete with dependents: gone at once, no dialog; Ctrl+Z brings it back, Ctrl+Y deletes again", live: "Block deleted by its menu's Delete with three dependents: no dialog, no toast, the dependents red; Ctrl+Z restores, Ctrl+Y redoes (live featurelist-1125)", gap: false, check: |l, cx| {
            let has = |cx: &gpui_kit::App| l.view.read(cx).studio(cx).is_some_and(|s| s.features.iter().any(|f| f.name == "Sketch 1"));
            l.right_click(cx, "feature:Sketch 1");
            let at = l.bounds(cx, "menu:Delete").ok_or("no Delete row")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && !has(cx));
            let asked = (cx.update(|cx| l.view.read(cx).edit.is_some()), cx.update(|cx| l.view.read(cx).context_menu.is_some()), crate::ui_script::noted_message());
            let gone = !cx.update(|cx| has(cx));
            l.undo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && has(cx));
            let back = cx.update(|cx| has(cx));
            l.redo(cx);
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && !has(cx));
            expect((asked, gone, back, !cx.update(|cx| has(cx))), ((false, false, None), true, true, true), "((a dialog, a menu, a message), deleted, back after Ctrl+Z, deleted after Ctrl+Y)")
        } },
        Row { id: "undo / a view change or a selection is no step", live: "Shift+5 and a row click: Undo stays off", gap: false, check: |l, cx| {
            let before = cx.update(|cx| l.view.read(cx).doc.read(cx).can_undo());
            l.click(cx, "feature:Extrude 1", NONE);
            let at = l.canvas(cx);
            l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
            l.keys(cx, "shift-5");
            l.wait(cx, 600);
            expect((before, cx.update(|cx| l.view.read(cx).doc.read(cx).can_undo())), (false, false), "(Undo before, after a selection and Shift+5)")
        } },
        Row { id: "hover / the row's tooltip", live: "'<name> <- <consumed features>': 'Extrude 1 <- Sketch 1'", gap: false, check: |l, cx| {
            l.hover(cx, "feature:Extrude 1", 450);
            expect(crate::ui_script::shown_tooltip(), Some("Extrude 1 <- Sketch 1".to_string()), "tooltip")
        } },
        Row { id: "hover / a rolled-back row's tooltip", live: "its name alone: 'Extrude 2' (ev1212-fl-hover-rolled-back-row-tooltip s6)", gap: false, check: |l, cx| {
            l.view.update(cx, |v, cx| v.set_rollback(Some(2), cx));
            draw(cx, l.window);
            l.hover(cx, "feature:Extrude 2", 450);
            expect(crate::ui_script::shown_tooltip(), Some("Extrude 2".to_string()), "tooltip")
        } },
        Row { id: "hover / a row clicked into a dialog's field keeps its tooltip", live: "workflow 07 step 3 (qa FEEL-ROW-DEPENDENCY-TIP-IN-DIALOG): Linear pattern of features, a click on Extrude 2's row fills Features to pattern; the pointer left on it, 'Extrude 2 <- Sketch 2' beside the row 4 s later", gap: false, check: |l, cx| {
            cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
                v.selection.clear();
                v.start_feature("linearPattern", w, cx);
                let d = v.edit.as_ref().expect("the Linear pattern dialog").dialog.clone();
                d.update(cx, |d, cx| d.set_value("patternType", noshape_model::ParamValue::Enum("FEATURE".into()), cx));
            }))
            .unwrap();
            wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
            draw(cx, l.window);
            l.click(cx, "feature:Extrude 1", NONE);
            forget_tooltip(cx, l.window);
            l.wait(cx, 4500);
            let picked = cx.update(|cx| l.view.read(cx).edit.as_ref().map(|e| format!("{:?}", e.dialog.read(cx).feature.params.get("instanceFunction"))));
            let tip = crate::ui_script::shown_tooltip();
            l.keys(cx, "escape");
            wait_until(cx, l.window, |cx| l.view.read(cx).edit.is_none() && !l.view.read(cx).ui_busy());
            expect(tip, Some("Extrude 1 <- Sketch 1".to_string()), &format!("tooltip (Features to pattern: {picked:?})"))
        } },
        Row { id: "hover / a feature row's tooltip 3 px right of the row, level with it", live: "live err-tip-placement-1123: the row 40, 352, 200 × 26, its tip 243, 352, 26 high; it stays there as the pointer moves (qa ERR-CHROME-TIP-PLACEMENT: ours ~5 px right, 7 px lower)", gap: false, check: |l, cx| {
            l.hover(cx, "feature:Extrude 1", 450);
            let row = l.bounds(cx, "feature:Extrude 1").ok_or("no Extrude 1 row")?;
            let tip = l.bounds(cx, "placed-tooltip").ok_or("no tooltip box")?;
            let (dx, dy) = (f32::from(tip.left() - row.right()), f32::from(tip.top() - row.top()));
            expect(((dx - 3.).abs() <= 1., dy.abs() <= 1.), (true, true), &format!("(3 px right, level: ours {dx} right, {dy} lower; row {row:?})"))
        } },
        Row { id: "hover / a Parts row's tooltip right of the row", live: "'Part 1' beside the list, right of the row and centred on it, as a feature row's (live list-1119 4; ours showed under the pointer)", gap: false, check: |l, cx| {
            l.hover(cx, "part:Part 1", 450);
            let row = l.bounds(cx, "part:Part 1").ok_or("no Part 1 row")?;
            let tip = l.bounds(cx, "placed-tooltip").ok_or("no tooltip box")?;
            let beside = tip.origin.x >= row.origin.x + row.size.width && (tip.center().y - row.center().y).abs() < px(2.);
            expect((crate::ui_script::shown_tooltip(), beside), (Some("Part 1".to_string()), true), "(the tooltip, right of the row and centred on it)")
        } },
        Row { id: "menu / a Parts row's eye goes while its menu is open", live: "live2 nav-feel-1119: the right-clicked Parts row shows no eye while its menu is open; back after", gap: false, check: |l, cx| {
            let id = cx.update(|cx| l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.id.clone())).ok_or("no Part 1")?;
            let eye = format!("part-eye-{id}");
            l.right_click(cx, "part:Part 1");
            let open = l.bounds(cx, &eye).is_some();
            l.keys(cx, "escape");
            let after = l.bounds(cx, &eye).is_some();
            expect((open, after), (false, true), "(the eye drawn while the menu is open, after it closes)")
        } },
        Row { id: "hover / the tooltip after 400 ms", live: "own rule (docs/DESIGN.md Tooltips); live from 65–100 ms", gap: false, check: |l, cx| {
            l.cold_hover(cx, "feature:Extrude 1", 390);
            let early = crate::ui_script::shown_tooltip();
            l.wait(cx, 20);
            expect((early, crate::ui_script::shown_tooltip().is_some()), (None, true), "at 390 ms, at 410 ms")
        } },
        Row { id: "hover / the geometry lit 100 ms after, cleared 100 ms after leaving", live: "featureHoverIn / featureHoverOut debounced 100 ms", gap: false, check: |l, cx| {
            l.hover(cx, "feature:Extrude 1", 60);
            let early = l.lit_row(cx);
            l.wait(cx, 60);
            let lit = l.lit_row(cx);
            let away = l.canvas(cx);
            l.event(cx, MouseMoveEvent { position: away, pressed_button: None, modifiers: NONE });
            l.wait(cx, 60);
            let still = l.lit_row(cx);
            l.wait(cx, 60);
            expect((early, lit, still, l.lit_row(cx)), (None, Some("Extrude 1".to_string()), Some("Extrude 1".to_string()), None), "at 60 / 120 ms in, 60 / 120 ms out")
        } },
        Row { id: "hover / a hidden sketch: drawn in place, lit", live: "Sketch 1 (hidden, consumed) drawn light orange where it is while its row is hovered, gone after (live2 11-17 sel-feel 4)", gap: false, check: |l, cx| {
            l.hover(cx, "feature:Sketch 1", 150);
            let lit = l.drawn_sketches(cx);
            let away = l.canvas(cx);
            l.event(cx, MouseMoveEvent { position: away, pressed_button: None, modifiers: NONE });
            l.wait(cx, 150);
            expect((lit, l.drawn_sketches(cx)), ((names(&["Sketch 1"]), true), (Vec::new(), false)), "drawn (and lit) while hovered, after leaving")
        } },
        Row { id: "click / a default plane: Default geometry related", live: "the plane's row selected, the Default geometry folder related; Space clears both (live2 11-17 sel-feel 2, 5)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Top", NONE);
            let related = cx.update(|cx| l.view.read(cx).default_geometry_related());
            l.keys(cx, "space");
            expect((related, cx.update(|cx| l.view.read(cx).default_geometry_related())), (true, false), "after the plane's click, after Space clears")
        } },
        Row { id: "hover / a sweep across rows lights only where it rests", live: "the debounce: rows crossed in under 100 ms never light", gap: false, check: |l, cx| {
            let mut seen = Vec::new();
            l.hover(cx, "feature:Sketch 1", 40);
            for row in ["feature:Extrude 1", "feature:Sketch 2"] {
                seen.extend(l.lit_row(cx));
                let at = l.at(cx, row);
                l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
                l.wait(cx, 40);
            }
            seen.extend(l.lit_row(cx));
            l.wait(cx, 100);
            expect((seen, l.lit_row(cx)), (Vec::new(), Some("Sketch 2".to_string())), "lit while sweeping, at rest")
        } },
        Row { id: "folders / New folder with nothing selected", live: "the 'Folder name' popover; Enter makes an empty 'New folder (0)' just above the rollback bar, its caret shown collapsed (live featurelist-gaps 11-16)", gap: false, check: |l, cx| {
            l.new_folder(cx, true);
            let after = cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.folders.first().and_then(|fd| fd.after).and_then(|a| s.feature(a)).map(|f| f.name.clone())));
            expect((l.folders(cx), after), (vec![("New folder".to_string(), Vec::new(), true)], Some("Extrude 3".to_string())), "(folders (name, features, collapsed), listed after)")
        } },
        Row { id: "folders / wholly below the rollback bar: grey", live: "the bar dragged above folder F1: F1's row greys with its features (not-computed), back at the end it is black (live ev1212-fl-folder-rollback-above-folder-undo-redo s15, s21)", gap: false, check: |l, cx| {
            let state = |cx: &mut TestAppContext| cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)["features"]["rows"].as_array().and_then(|r| r.iter().find(|r| r["name"].as_str().is_some_and(|n| n.ends_with("(1)")))).map(|r| r["state"].clone())).unwrap();
            l.click(cx, "feature:Extrude 3", NONE);
            l.new_folder(cx, true);
            let before = state(cx);
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "feature:Extrude 2", 6.));
            l.drag(cx, from, to, true);
            expect((before, state(cx)), (Some("ok".into()), Some("rolled-back".into())), "the folder's row (at the end, below the bar)")
        } },
        Row { id: "menu / Suppress and Unsuppress clear the selection", live: "Sketch 3 + Extrude 3 selected, right-click › Suppress: nothing selected; selected again, › Unsuppress: nothing selected (live fl-suppress-two-selected s4, s11; a selected folder's Suppress too: fl-folder-suppress-folder s10)", gap: false, check: |l, cx| {
            let mut after = Vec::new();
            for item in ["menu:Suppress", "menu:Unsuppress"] {
                l.click(cx, "feature:Sketch 3", NONE);
                l.click(cx, "feature:Extrude 3", SHIFT);
                l.right_click(cx, "feature:Extrude 3");
                let at = l.bounds(cx, item).ok_or("no Suppress / Unsuppress in the menu")?.center();
                l.press(cx, at, MouseButton::Left, NONE, 1);
                after.push(l.selected(cx));
            }
            expect(after, vec![Vec::<String>::new(), Vec::new()], "selected after Suppress, after Unsuppress")
        } },
        Row { id: "double-click / a suppressed or rolled-back feature opens nothing", live: "Extrude 3 suppressed, double-clicked: no dialog, Extrude 3 selected, still after Escape; rolled back to Extrude 1, Extrude 2 double-clicked: no dialog, Extrude 2 selected (live fl-suppress-then-edit-suppressed s5-7, fl-rollback-dblclick-rolled-back-feature s3)", gap: false, check: |l, cx| {
            let menu_click = |cx: &mut TestAppContext, row: &str, item: &str| -> Result<(), String> {
                l.right_click(cx, row);
                let at = l.bounds(cx, item).ok_or_else(|| format!("no {item} on {row}: {:?}", l.menu(cx)))?.center();
                l.press(cx, at, MouseButton::Left, NONE, 1);
                Ok(())
            };
            menu_click(cx, "feature:Extrude 3", "menu:Suppress")?;
            l.double_click(cx, "feature:Extrude 3");
            let suppressed = (l.editing(cx), l.selected(cx));
            l.keys(cx, "escape");
            let escaped = l.selected(cx);
            // A right-click adds its row to the selection: Space first, as the rollback take starts from nothing.
            l.keys(cx, "space");
            menu_click(cx, "feature:Extrude 1", "menu:Roll to here")?;
            l.double_click(cx, "feature:Extrude 2");
            let rolled = (l.editing(cx), l.selected(cx));
            expect(
                (suppressed, escaped, rolled),
                ((None, names(&["Extrude 3"])), names(&["Extrude 3"]), (None, names(&["Extrude 2"]))),
                "(suppressed: dialog, selected), after Escape, (rolled back: dialog, selected)",
            )
        } },
        Row { id: "double-click / a feature below the one being edited opens", live: "Sketch 1 open, Extrude 1 double-clicked (its row greyed below the edited sketch): the sketch closes as with ✓ and Extrude 1's dialog opens (live var45-ps-use-edit s54)", gap: false, check: |l, cx| {
            l.double_click(cx, "feature:Extrude 1");
            l.double_click(cx, "feature:Extrude 2");
            expect(l.editing(cx), Some("Extrude 2".to_string()), "the dialog's feature")
        } },
        Row { id: "menu / a suppressed used sketch shows", live: "Sketch 2 › Suppress: Extrude 2 fails, Sketch 2 no longer hidden; its menu Rename | Add selection to folder… | Hide other sketches | Hide all sketches | Section view… | Unsuppress | Dynamic suppression | Roll to here | Delete; Unsuppress hides it again (live fl-suppress-used-sketch s2-9; Add comment: cloud)", gap: false, check: |l, cx| {
            let hidden = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2").map(|f| f.hidden)));
            let item = |cx: &mut TestAppContext, label: &str| -> Result<(), String> {
                l.right_click(cx, "feature:Sketch 2");
                let at = l.bounds(cx, label).ok_or(format!("no {label}"))?.center();
                l.press(cx, at, MouseButton::Left, NONE, 1);
                Ok(())
            };
            let before = hidden(cx);
            item(cx, "menu:Suppress")?;
            let suppressed = hidden(cx);
            l.right_click(cx, "feature:Sketch 2");
            let menu = l.menu(cx);
            l.keys(cx, "escape");
            item(cx, "menu:Unsuppress")?;
            expect(
                (before, suppressed, menu, hidden(cx)),
                (Some(true), Some(false), names(&["Rename", "Add selection to folder…", "Hide other sketches", "Hide all sketches", "Section view…", "Unsuppress", "Dynamic suppression", "Roll to here", "Delete"]), Some(true)),
                "(hidden before, suppressed, its menu, unsuppressed)",
            )
        } },
        Row { id: "menu / a suppressed row with a sketch entity selected", live: "used22-break-open s66: Extrude 2 suppressed, Sketch 3's used line selected: Rename | Add selection to folder… | Unsuppress | Dynamic suppression | Zoom to selection | Clear selection | Roll to here | Edit sketch appearance… | Delete (Add comment: cloud)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Suppress").ok_or("no Suppress")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            cx.update(|cx| {
                l.view.update(cx, |v, cx| {
                    let sketch = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 1").map(|f| f.id));
                    v.selection = sketch.map(|sketch| Reference::SketchEntity { sketch, entity: 0 }).into_iter().collect();
                })
            });
            l.right_click(cx, "feature:Extrude 2");
            expect(l.menu(cx), names(&["Rename", "Add selection to folder…", "Unsuppress", "Dynamic suppression", "Zoom to selection", "Clear selection", "Roll to here", "Edit sketch appearance…", "Delete"]), "rows")
        } },
        Row { id: "folders / a typed name selects the folder", live: "Sketch 1 + Extrude 1, New folder, \"Block\" typed, Enter: the folder row alone selected (one selection item, no kind); its menu starts with Rename; Delete removes the folder and its features (live fl-folder-menu 11-28 s6, the other 11-28 takes typing a name)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Extrude 1", SHIFT);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Block");
            l.keys(cx, "enter");
            let folder = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            let selected = (folder, l.selected(cx));
            l.right_click(cx, "folder:Block");
            let first: Vec<String> = l.menu(cx).into_iter().take(1).collect();
            let at = l.bounds(cx, "menu:Delete").ok_or("no Delete in the folder's menu")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let left = l.order(cx).into_iter().filter(|f| f == "Sketch 1" || f == "Extrude 1").count();
            expect((selected, first, l.folders(cx).len(), left), ((true, Vec::new()), names(&["Rename"]), 0, 0), "((folder selected, features selected), menu's first row, folders, Sketch 1 + Extrude 1 left)")
        } },
        Row { id: "folders / a drop on the just-named folder stays out", live: "Sketch 2 + Extrude 2, New folder, \"Block\" typed, Enter, the next feature dragged onto the collapsed Block row's centre: the list as it was, quick or held (live psui/folder-drop-1203); its row clicked off, the same drop puts it in at the folder's end (feel/featurelist.json)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 2", NONE);
            l.click(cx, "feature:Extrude 2", SHIFT);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Block");
            l.keys(cx, "enter");
            let (from, to) = (l.at(cx, "feature:Plane 1"), l.at(cx, "folder:Block"));
            l.drag(cx, from, to, true);
            let held = l.folders(cx);
            l.click(cx, "folder:Block", NONE);
            let (from, to) = (l.at(cx, "feature:Plane 1"), l.at(cx, "folder:Block"));
            l.drag(cx, from, to, true);
            let block = |n: &[&str]| vec![("Block".to_string(), names(n), true)];
            expect((held, l.folders(cx)), (block(&["Sketch 2", "Extrude 2"]), block(&["Sketch 2", "Extrude 2", "Plane 1"])), "(folders after the drop on the selected folder, after the same drop with it clicked off)")
        } },
        Row { id: "folders / a right-click keeps the selection", live: "folder Block (Sketch 2, Extrude 2) suppressed from its menu (the selection cleared), then right-clicked: nothing selected, its menu offers Unsuppress (live fl-folder-suppress-folder 11-28 s13)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Extrude 1", SHIFT);
            l.new_folder(cx, true);
            l.right_click(cx, "folder:New folder");
            let at = l.bounds(cx, "menu:Suppress").ok_or("no Suppress in the folder's menu")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let cleared = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_none());
            l.right_click(cx, "folder:New folder");
            let unsuppress = l.menu(cx).iter().any(|m| m == "Unsuppress");
            l.keys(cx, "escape");
            let folder = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            expect((cleared, unsuppress, folder, l.selected(cx)), (true, true, false, Vec::new()), "(cleared by Suppress, Unsuppress offered, folder selected after the right-click, features selected)")
        } },
        Row { id: "folders / the default name selects the folder too", live: "Sketch 1 + Extrude 1, New folder, Enter on the default name: the folder row alone selected, as with a typed name, its menu the folder's own (Rename first; live folder-default-1128, superseding list-1119 p6's features kept selected and their menu)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Extrude 1", SHIFT);
            l.new_folder(cx, true);
            let folder = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            let selected = (folder, l.selected(cx));
            l.right_click(cx, "folder:New folder");
            let first: Vec<String> = l.menu(cx).into_iter().take(1).collect();
            l.keys(cx, "escape");
            expect((selected, first), ((true, Vec::new()), names(&["Rename"])), "((folder selected, features selected), menu's first row)")
        } },
        Row { id: "folders / a row menu's Add selection to folder… selects the row", live: "nothing selected, Extrude 2's row menu › Add selection to folder…: Extrude 2 selected while the name prompt is open; \"Alpha\", Enter: the folder holds it (live2 ev1212-fl-menu-add-selection-to-folder-undo-redo s4-11)", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Add selection to folder…").ok_or("no Add selection to folder…")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            let open = l.selected(cx);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Alpha");
            l.keys(cx, "enter");
            let alpha = l.folders(cx).into_iter().find(|f| f.0 == "Alpha").map(|f| f.1);
            expect((open, alpha), (names(&["Extrude 2"]), Some(names(&["Extrude 2"]))), "(selected with the prompt open, Alpha's features)")
        } },
        Row { id: "folders / a selected folder goes into a row menu's new folder", live: "folder Alpha (Extrude 2) selected, Extrude 1's row menu › Add selection to folder…, \"Beta\", Enter: Beta holds Extrude 1, what lies between and Alpha (live2 ev1212-fl-folder-second-folder-undo-redo s15-25: F2 (3))", gap: false, check: |l, cx| {
            l.right_click(cx, "feature:Extrude 2");
            let at = l.bounds(cx, "menu:Add selection to folder…").ok_or("no Add selection to folder…")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Alpha");
            l.keys(cx, "enter");
            l.right_click(cx, "feature:Extrude 1");
            // (The selection's menu: live s15-17.)
            let menu = l.menu(cx);
            let at = l.bounds(cx, "menu:Add selection to folder…").ok_or("no Add selection to folder…")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Beta");
            l.keys(cx, "enter");
            let parents = l.parents(cx);
            let rows = names(&["Add selection to folder…", "Suppress", "Dynamic suppression", "Clear selection", "Add appearance to feature…", "Delete"]);
            expect((menu, parents.iter().find(|p| p.0 == "Alpha").and_then(|p| p.1.clone())), (rows, Some("Beta".to_string())), "(Extrude 1's menu, Alpha's parent)")
        } },
        Row { id: "rollback bar / onto a folder row's top half: before the folder", live: "Extrude 2 in folder Alpha, the bar dropped just below the row above it (on Alpha's top half): rolled back to that row, Alpha rolled back (live2 ev1212-fl-folder-rollback-above-folder-undo-redo s15)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Alpha");
            l.keys(cx, "enter");
            let order = l.order(cx);
            let above = order.iter().position(|f| f == "Extrude 2").and_then(|i| i.checked_sub(1)).map(|i| order[i].clone());
            let (from, to) = (l.at(cx, "rollback"), l.at_y(cx, "folder:Alpha", 4.));
            l.drag(cx, from, to, true);
            // (The folder, selected since it was named, is rolled back whole: deselected, live s15 count 0.)
            let folder = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            expect((l.rolled_to(cx), folder), (above, false), "(rolled to, the folder selected)")
        } },
        Row { id: "folders / Unpack folder on a suppressed folder hides the sketch its feature uses again", live: "Extrude 2 in folder Alpha, the folder suppressed (Sketch 2 shows), then unpacked: Extrude 2 back, Sketch 2 hidden again (live2 ev1212-fl-folder-suppress-then-unpack-undo-redo s21-28)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Alpha");
            l.keys(cx, "enter");
            let hidden = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2").map(|f| f.hidden)));
            let mut got = Vec::new();
            for row in ["Suppress", "Unpack folder"] {
                l.right_click(cx, "folder:Alpha");
                let at = l.bounds(cx, &format!("menu:{row}")).ok_or(format!("no {row}"))?.center();
                l.press(cx, at, MouseButton::Left, NONE, 1);
                got.push(hidden(cx));
            }
            expect(got, vec![Some(false), Some(true)], "Sketch 2 hidden (suppressed, unpacked)")
        } },
        Row { id: "folders / Delete on a folder shows the sketch its feature used", live: "Extrude 2 in folder F1, the folder deleted: Sketch 2 shows; Undo hides it, Redo shows it (qa EV1212-FOLDER-DELETE-SHOWS-SKETCH, live ev1212-fl-folder-delete-undo-redo s18-29)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 2", NONE);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("F1");
            l.keys(cx, "enter");
            let hidden = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2").map(|f| f.hidden)));
            let mut got = vec![hidden(cx)];
            l.right_click(cx, "folder:F1");
            let at = l.bounds(cx, "menu:Delete").ok_or("no Delete")?.center();
            l.press(cx, at, MouseButton::Left, NONE, 1);
            got.push(hidden(cx));
            l.undo(cx);
            got.push(hidden(cx));
            l.redo(cx);
            got.push(hidden(cx));
            expect(got, vec![Some(true), Some(false), Some(true), Some(false)], "Sketch 2 hidden (in the folder, deleted, undone, redone)")
        } },
        Row { id: "folders / a click on the selected folder deselects it", live: "Sketch 1 + Extrude 1, New folder, \"Boss\" typed, Enter: the folder selected alone; a click on its row: nothing selected (live fl47-folders s17, count 0)", gap: false, check: |l, cx| {
            l.click(cx, "feature:Sketch 1", NONE);
            l.click(cx, "feature:Extrude 1", SHIFT);
            l.new_folder(cx, false);
            gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Boss");
            l.keys(cx, "enter");
            let before = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            l.click(cx, "folder:Boss", NONE);
            let after = cx.update(|cx| l.view.read(cx).ui.selected_folder.is_some());
            expect((before, after, l.selected(cx)), (true, false, Vec::new()), "(folder selected after Enter, after the click, features selected)")
        } },
        Row { id: "folders / selected features and a part", live: "the features only (Extrude 1 + Part 2: Extrude 1), collapsed", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.click(cx, "part:Part 2", NONE);
            l.new_folder(cx, true);
            expect(l.folders(cx), vec![("New folder".to_string(), names(&["Extrude 1"]), true)], "folders")
        } },
        Row { id: "folders / only default geometry selected", live: "nothing: no popover, no message", gap: false, check: |l, cx| {
            l.click(cx, "feature:Top", NONE);
            l.new_folder(cx, false);
            expect((cx.update(|cx| l.view.read(cx).folder_prompt.is_some()), l.folders(cx)), (false, Vec::new()), "popover, folders")
        } },
        Row { id: "folders / Escape in the popover", live: "no folder", gap: false, check: |l, cx| {
            l.click(cx, "feature:Extrude 1", NONE);
            l.new_folder(cx, false);
            l.keys(cx, "escape");
            expect((cx.update(|cx| l.view.read(cx).folder_prompt.is_some()), l.folders(cx)), (false, Vec::new()), "popover, folders")
        } },
        Row { id: "folders / onto a collapsed folder's middle third", live: "inside, at the folder's end; it stays collapsed", gap: false, check: |l, cx| {
            folder_of_last_part(l, cx);
            let h = f32::from(l.bounds(cx, "folder:New folder").ok_or("no folder row")?.size.height);
            let (from, to) = (l.at(cx, "feature:Extrude 1"), l.at_y(cx, "folder:New folder", h * 0.5));
            l.drag(cx, from, to, true);
            expect((l.order(cx), l.folders(cx)), (names(&["Sketch 1", "Sketch 2", "Extrude 2", "Plane 1", "Sketch 3", "Extrude 3", "Extrude 1"]), vec![("New folder".to_string(), names(&["Sketch 3", "Extrude 3", "Extrude 1"]), true)]), "order, folders")
        } },
        Row { id: "folders / a collapsed folder's top and bottom thirds", live: "before / after the folder, outside it", gap: false, check: |l, cx| {
            folder_of_last_part(l, cx);
            let h = f32::from(l.bounds(cx, "folder:New folder").ok_or("no folder row")?.size.height);
            let (from, to) = (l.at(cx, "feature:Extrude 1"), l.at_y(cx, "folder:New folder", h * 0.15));
            l.drag(cx, from, to, true);
            let before = (l.order(cx), l.folders(cx));
            let (from, to) = (l.at(cx, "feature:Extrude 2"), l.at_y(cx, "folder:New folder", h * 0.85));
            l.drag(cx, from, to, true);
            let inside = names(&["Sketch 3", "Extrude 3"]);
            expect(
                (before, (l.order(cx), l.folders(cx))),
                (
                    (names(&["Sketch 1", "Sketch 2", "Extrude 2", "Plane 1", "Extrude 1", "Sketch 3", "Extrude 3"]), vec![("New folder".to_string(), inside.clone(), true)]),
                    (names(&["Sketch 1", "Sketch 2", "Plane 1", "Extrude 1", "Sketch 3", "Extrude 3", "Extrude 2"]), vec![("New folder".to_string(), inside, true)]),
                ),
                "top third, then bottom third",
            )
        } },
        Row { id: "folders / an expanded folder's halves", live: "top half: before the folder; bottom half: inside it, as its first child", gap: false, check: |l, cx| {
            folder_of_last_part(l, cx);
            cx.update(|cx| l.view.update(cx, |v, cx| {
                let id = v.studio(cx).and_then(|s| s.folders.first().map(|f| f.id));
                if let Some(id) = id {
                    v.set_folder_collapsed(id, false, cx);
                }
            }));
            draw(cx, l.window);
            let h = f32::from(l.bounds(cx, "folder:New folder").ok_or("no folder row")?.size.height);
            let (from, to) = (l.at(cx, "feature:Extrude 1"), l.at_y(cx, "folder:New folder", h * 0.25));
            l.drag(cx, from, to, true);
            let top = (l.order(cx), l.folders(cx));
            let (from, to) = (l.at(cx, "feature:Extrude 2"), l.at_y(cx, "folder:New folder", h * 0.75));
            l.drag(cx, from, to, true);
            expect(
                (top, (l.order(cx), l.folders(cx))),
                (
                    (names(&["Sketch 1", "Sketch 2", "Extrude 2", "Plane 1", "Extrude 1", "Sketch 3", "Extrude 3"]), vec![("New folder".to_string(), names(&["Sketch 3", "Extrude 3"]), false)]),
                    (names(&["Sketch 1", "Sketch 2", "Plane 1", "Extrude 1", "Extrude 2", "Sketch 3", "Extrude 3"]), vec![("New folder".to_string(), names(&["Extrude 2", "Sketch 3", "Extrude 3"]), false)]),
                ),
                "top half, then bottom half",
            )
        } },
        Row { id: "folders / a drop between its children", live: "inside the folder (the insertion line 10 px in at depth 1)", gap: false, check: |l, cx| {
            expanded_folder_of_last_part(l, cx);
            let (from, to) = (l.at(cx, "feature:Extrude 1"), l.at_y(cx, "feature:Extrude 3", 6.));
            l.drag(cx, from, to, true);
            expect(l.folders(cx), vec![("New folder".to_string(), names(&["Sketch 3", "Extrude 1", "Extrude 3"]), false)], "folders")
        } },
        Row { id: "folders / sideways, 19 px a level", live: "on the last child's bottom half: inside; 19 px left: after the folder, outside it", gap: false, check: |l, cx| {
            expanded_folder_of_last_part(l, cx);
            let h = f32::from(l.bounds(cx, "feature:Extrude 3").ok_or("no row")?.size.height);
            let (from, to) = (l.at(cx, "feature:Extrude 1"), l.at_y(cx, "feature:Extrude 3", h * 0.75));
            l.drag(cx, from, to, true);
            let inside = l.folders(cx);
            // Onto the last child's bottom half, then 20 px left within it.
            let (from, to) = (l.at(cx, "feature:Extrude 2"), l.at_y(cx, "feature:Extrude 1", h * 0.75));
            l.drag(cx, from, to, false);
            for k in 1..=10 {
                l.event(cx, MouseMoveEvent { position: to - point(px(2. * k as f32), px(0.)), pressed_button: Some(MouseButton::Left), modifiers: NONE });
                draw(cx, l.window);
            }
            l.release(cx, to - point(px(20.), px(0.)));
            expect(
                (inside, l.folders(cx), l.order(cx)),
                (
                    vec![("New folder".to_string(), names(&["Sketch 3", "Extrude 3", "Extrude 1"]), false)],
                    vec![("New folder".to_string(), names(&["Sketch 3", "Extrude 3", "Extrude 1"]), false)],
                    names(&["Sketch 1", "Sketch 2", "Plane 1", "Sketch 3", "Extrude 3", "Extrude 1", "Extrude 2"]),
                ),
                "folders after the first drop; folders and order after the second",
            )
        } },
        Row { id: "folders / a folder dragged onto another", live: "its features go with it, into the other folder at its end (live2 11-14, feel/nest-drags-single.png)", gap: false, check: |l, cx| {
            nest(l, cx, &[("B", &["Sketch 2", "Extrude 2"], 1), ("A", &["Sketch 3", "Extrude 3"], 1)]);
            let (from, to) = (l.at(cx, "folder:A"), l.at(cx, "folder:B"));
            l.drag(cx, from, to, true);
            expect((l.parents(cx), l.order(cx)), (vec![("B".to_string(), None), ("A".to_string(), Some("B".to_string()))], names(&["Sketch 1", "Extrude 1", "Sketch 2", "Extrude 2", "Sketch 3", "Extrude 3", "Plane 1"])), "parents, order")
        } },
        Row { id: "folders / a drop past four levels does nothing", live: "a 4-deep chain onto another folder's middle: a red line, the drop does nothing, no message (live2 11-14)", gap: false, check: |l, cx| {
            nest(l, cx, &[("B", &["Sketch 2", "Extrude 2"], 1), ("A", &["Sketch 3", "Extrude 3"], 4)]);
            let before = (l.parents(cx), l.order(cx));
            let (from, to) = (l.at(cx, "folder:A"), l.at(cx, "folder:B"));
            l.drag(cx, from, to, true);
            expect((l.parents(cx), l.order(cx)), before, "parents, order")
        } },
        Row { id: "Parts list / click toggles, Shift range, Ctrl adds", live: "plain click toggles; Shift+click the range from the anchor; Ctrl+click adds like a plain click, no menu", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", NONE);
            l.click(cx, "part:Part 3", SHIFT);
            let range = l.selected(cx);
            l.click(cx, "part:Part 2", NONE);
            let toggled = l.selected(cx);
            l.click(cx, "part:Part 2", CTRL);
            expect((range, toggled, l.selected(cx), l.menu(cx).is_empty()), (names(&["Part 1", "Part 2", "Part 3"]), names(&["Part 1", "Part 3"]), names(&["Part 1", "Part 2", "Part 3"]), true), "range, toggled, Ctrl, no menu")
        } },
        Row { id: "Parts list / Cmd toggles as Ctrl does", live: "list rows toggle on Ctrl or Cmd on every OS (metaKey || ctrlKey; live2 11-17 key mapping)", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 1", CMD);
            let on = l.selected(cx);
            l.click(cx, "part:Part 1", CMD);
            expect((on, l.selected(cx), l.menu(cx).is_empty()), (names(&["Part 1"]), names(&[]), true), "after Cmd+click, again, no menu")
        } },
        Row { id: "Parts list / Shift with no part clicked before", live: "selects nothing (a fresh tab; live 08:18); a plain click selects", gap: false, check: |l, cx| {
            l.click(cx, "part:Part 2", SHIFT);
            expect(l.selected(cx), names(&[]), "selected")
        } },
        Row { id: "Parts list / Shift on a selected part deselects the range", live: "Parts 1, 2, 3 then Shift Part 1 leaves nothing", gap: false, check: |l, cx| {
            for p in ["part:Part 1", "part:Part 2", "part:Part 3"] {
                l.click(cx, p, NONE);
            }
            l.click(cx, "part:Part 1", SHIFT);
            expect(l.selected(cx), names(&[]), "selected")
        } },
        Row { id: "edit / a quick double-click shows the row's name tip", live: "Extrude 1 double-clicked, the pointer still: its dialog opens and the name tip 'Extrude 1' shows beside the row (live workflow 10 step 1, qa FEEL-ROW-HOVER-IN-OWN-DIALOG; row-tip-dblclick-1124: never by the pointer)", gap: false, check: |l, cx| {
            l.cold_hover(cx, "feature:Extrude 1", 50);
            l.double_click(cx, "feature:Extrude 1");
            forget_tooltip(cx, l.window);
            l.wait(cx, 600);
            let tip = crate::ui_script::shown_tooltip();
            expect((l.editing(cx), tip), (Some("Extrude 1".to_string()), Some("Extrude 1".to_string())), "(editing, the name tip)")
        } },
    ]
}

/// Folders made in the model: each (name, its features, levels): `levels` folders nested round the features, the
/// outer one named `name` (the inner ones "<name>2"…), all collapsed.
fn nest(l: &List, cx: &mut TestAppContext, folders: &[(&str, &[&str], usize)]) {
    cx.update(|cx| {
        l.view.update(cx, |v, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "folders", cx, |ps| {
                    for (name, features, levels) in folders {
                        let ids: Vec<noshape_model::FeatureId> = features.iter().filter_map(|n| ps.features.iter().find(|f| f.name == *n).map(|f| f.id)).collect();
                        let mut made = Vec::new();
                        for _ in 0..*levels {
                            made.push(ps.new_folder(&ids, None));
                        }
                        for (k, id) in made.iter().enumerate() {
                            if let Some(f) = ps.folder_mut(*id) {
                                f.name = if k == 0 { name.to_string() } else { format!("{name}{}", k + 1) };
                                f.collapsed = true;
                            }
                        }
                    }
                });
            });
        })
    });
    draw(cx, l.window);
}

/// Sketch 3 and Extrude 3 in a new folder (collapsed), nothing selected after.
fn folder_of_last_part(l: &List, cx: &mut TestAppContext) {
    l.click(cx, "feature:Sketch 3", NONE);
    l.click(cx, "feature:Extrude 3", NONE);
    l.new_folder(cx, true);
    cx.update(|cx| {
        l.view.update(cx, |v, cx| {
            v.selected_features.clear();
            v.ui.selected_folder = None;
            v.ui.fresh_folder = None;
            v.ui.anchor = None;
            cx.notify();
        })
    });
    draw(cx, l.window);
}

fn expanded_folder_of_last_part(l: &List, cx: &mut TestAppContext) {
    folder_of_last_part(l, cx);
    cx.update(|cx| l.view.update(cx, |v, cx| {
        let id = v.studio(cx).and_then(|s| s.folders.first().map(|f| f.id));
        if let Some(id) = id {
            v.set_folder_collapsed(id, false, cx);
        }
    }));
    draw(cx, l.window);
}

/// Every row at a pixel ratio of 1 and 2, each on a fresh Part Studio. Prints matched / total (`LIST_ROW=<part of an
/// id>` runs only those rows).
fn feature_list_matrix(cx: &mut TestAppContext, part: usize) {
    let rows = rows();
    let only = std::env::var("LIST_ROW").ok();
    let mut report = Vec::new();
    let mut moved = Vec::new();
    for (i, r) in rows.iter().enumerate().skip(part).step_by(MATRIX_PARTS) {
        if only.as_deref().is_some_and(|o| !r.id.contains(o)) {
            continue;
        }
        let mut why = Vec::new();
        for scale in [1.0f32, 2.0] {
            let l = studio(cx, &format!("list-{i}-{scale}"), scale);
            if let Err(e) = (r.check)(&l, cx) {
                why.push(format!("scale {scale}: {e}"));
            }
            // The open menu is the app's (one at a time): Escape closes it before the window goes.
            if cx.update(|cx| crate::os_menu::is_open(cx)) {
                l.keys(cx, "escape");
            }
            assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "{}: Escape left a menu open", r.id);
            cx.update_window(l.window, |_, w, _| w.remove_window()).unwrap();
        }
        let ok = why.is_empty();
        report.push(format!("{} {} (live: {}){}", if ok { "=" } else { "≠" }, r.id, r.live, if ok { String::new() } else { format!("\n    {}", why.join("\n    ")) }));
        if ok == r.gap {
            moved.push(format!("{}{}", r.id, if ok { String::new() } else { format!(": {}", why.join("; ")) }));
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("feature list matrix, part {part}: {matched} / {} rows match live\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "rows whose status moved (update interaction-feel.md and the row's gap): {moved:?}");
}

/// The matrix's rows are dealt to four tests, which run side by side.
const MATRIX_PARTS: usize = 4;

#[gpui::test]
fn the_feature_list_matrix_matches_live(cx: &mut TestAppContext) {
    feature_list_matrix(cx, 0);
}

#[gpui::test]
fn the_feature_list_matrix_matches_live_2(cx: &mut TestAppContext) {
    feature_list_matrix(cx, 1);
}

#[gpui::test]
fn the_feature_list_matrix_matches_live_3(cx: &mut TestAppContext) {
    feature_list_matrix(cx, 2);
}

#[gpui::test]
fn the_feature_list_matrix_matches_live_4(cx: &mut TestAppContext) {
    feature_list_matrix(cx, 3);
}

/// The origin selected outside a sketch reads as the Origin feature (live esc-ps-face-and-row s2: FEATURE, no owner;
/// qa FL-ORIGIN-ROW-SELECTION-KIND), not a vertex.
/// Live bs146-suppress s16: a feature built on two sketches has "Edit sketches" where one sketch's has "Edit Sketch 1…".
#[gpui::test]
fn a_feature_on_two_sketches_has_edit_sketches(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = serde_json::json!({ "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0", "Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let (window, view) = part_studio_from(cx, "edit-sketches", Some(serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), rect(2, 40.0), extrude] })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    draw(cx, window);
    assert_eq!(edit_sketches_of(cx, &view, "Extrude 1"), names(&["Sketch 1", "Sketch 2"]));
    // Live es233-loft2-hover: a loft of Sketch 1's then Sketch 2's profile lists "Edit Sketch 2…", "Edit Sketch 1…".
    let lofted = cx.update(|cx| {
        use noshape_model::params::{ParamValue, ParamValues};
        let s = view.read(cx).studio(cx).expect("studio");
        let mut loft = s.features.iter().find(|f| f.name == "Extrude 1").expect("Extrude 1").clone();
        let sketch = |n: &str| s.features.iter().find(|f| f.name == n).expect("sketch").id;
        let profile = |n: &str| ParamValues([("sheetProfileEntities".to_string(), ParamValue::Query(vec![noshape_model::reference::Reference::SketchRegion { sketch: sketch(n), key: vec![0] }]))].into_iter().collect());
        loft.type_id = "loft".into();
        loft.params = ParamValues([("sheetProfilesArray".to_string(), ParamValue::Array(vec![profile("Sketch 1"), profile("Sketch 2")]))].into_iter().collect());
        crate::part_studio::edit_sketches(&s.features, &loft).into_iter().map(|(_, n)| n).collect::<Vec<_>>()
    });
    assert_eq!(lofted, names(&["Sketch 2", "Sketch 1"]));
    let l = List { window, view };
    l.right_click(cx, "feature:Extrude 1");
    let rows = l.menu(cx);
    assert_eq!(rows.iter().take(4).cloned().collect::<Vec<_>>(), names(&["Rename", "Edit…", "Edit sketches", "Show dimensions"]), "rows {rows:?}");
}

fn edit_sketches_of(cx: &mut TestAppContext, view: &Entity<PartStudioView>, name: &str) -> Vec<String> {
    cx.update(|cx| {
        let v = view.read(cx);
        let s = v.studio(cx).expect("studio");
        let f = s.features.iter().find(|f| f.name == name).expect("feature");
        crate::part_studio::edit_sketches(&s.features, f).into_iter().map(|(_, n)| n).collect()
    })
}

#[gpui::test]
fn the_selected_origin_reads_as_its_feature(cx: &mut TestAppContext) {
    let l = studio(cx, "origin-kind", 1.0);
    cx.update(|cx| l.view.update(cx, |v, _| v.selection = vec![noshape_model::reference::Reference::Origin]));
    let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(s["selection"]["items"], serde_json::json!([{ "kind": "FEATURE", "owner": null }]));
}

/// Live2 hm1219-planesk s67 (and import24-stl-split-plane s37): a Plane feature's selected row reads as its plane, a
/// face no part owns; an Extrude's as its feature.
#[gpui::test]
fn a_selected_plane_row_reads_as_a_face(cx: &mut TestAppContext) {
    let l = studio(cx, "plane-row-kind", 1.0);
    for (name, want) in [("Plane 1", serde_json::json!({ "kind": "FACE", "owner": null })), ("Extrude 1", serde_json::json!({ "kind": "FEATURE", "owner": "Extrude 1" }))] {
        cx.update(|cx| {
            l.view.update(cx, |v, cx| {
                let id = v.studio(cx).expect("studio").features.iter().find(|f| f.name == name).expect("feature").id;
                v.selected_features = vec![id];
            })
        });
        let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
        assert_eq!(s["selection"]["items"], serde_json::json!([want]), "{name}");
    }
}

/// live2 fl-autoscroll-1118: the drop slot is picked only by a move, so a list scrolling under a still pointer (the
/// autoscroll) carries the insertion line away with its rows and a release without moving drops at that line, not at
/// the row now under the pointer. Sketch 2 dragged to the top half of Sketch 10, the list (60 sketches) scrolled 5
/// rows, released.
#[gpui::test]
fn a_list_scrolled_under_a_still_drag_drops_at_its_line(cx: &mut TestAppContext) {
    let features: Vec<serde_json::Value> = (1..=60).map(|n| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [10.0, 10.0]] }] })).collect();
    let (window, view) = part_studio_from(cx, "fl-autoscroll", Some(serde_json::json!({ "units": "mm", "features": features })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let l = List { window, view };
    let (from, to) = (l.at(cx, "feature:Sketch 2"), l.at_y(cx, "feature:Sketch 10", 6.));
    l.drag(cx, from, to, false);
    let before = l.bounds(cx, "feature:Sketch 10").expect("Sketch 10's row");
    let row_h = f32::from(before.size.height);
    cx.update(|cx| l.view.update(cx, |v, cx| {
        let o = v.ui.list_scroll.offset();
        v.ui.list_scroll.set_offset(point(o.x, o.y - px(5. * row_h)));
        cx.notify();
    }));
    draw(cx, window);
    let moved = l.bounds(cx, "feature:Sketch 10").map(|b| f32::from(before.top() - b.top()));
    assert!(moved.is_some_and(|m| (m - 5. * row_h).abs() < 1.), "the list scrolled 5 rows under the pointer: {moved:?}");
    l.release(cx, to);
    wait_until(cx, window, |cx| !l.view.read(cx).ui_busy());
    let order = l.order(cx);
    let at = |name: &str| order.iter().position(|n| n == name);
    assert_eq!((at("Sketch 2"), at("Sketch 10")), (Some(8), Some(9)), "Sketch 2 just before Sketch 10 (its line), not before the row under the pointer: {order:?}");
}

/// A window made taller in one go (maximised) shows the features that came into view at once.
#[gpui::test]
fn a_taller_window_shows_the_features_that_came_into_view(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_taller_window_shows_the_features_that_came_into_view", crate::theme::set_dark) {
        return;
    }
    let features: Vec<serde_json::Value> = (1..=60).map(|n| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [10.0, 10.0]] }] })).collect();
    let (window, view) = part_studio_from(cx, "fl-taller", Some(serde_json::json!({ "units": "mm", "features": features })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let l = List { window, view };
    assert!(l.bounds(cx, "feature:Sketch 1").is_some() && l.bounds(cx, "feature:Sketch 30").is_none(), "only the rows in view are drawn");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1200.), px(1600.)));
    draw(cx, window);
    draw(cx, window);
    let list = l.bounds(cx, "feature-list").expect("the list");
    let last = (1..=60).rev().find_map(|n| l.bounds(cx, &format!("feature:Sketch {n}"))).expect("a row");
    assert!(last.bottom() >= list.bottom(), "the rows reach the list's end: {last:?} in {list:?}");
}

/// Live2 hm1222-listdrag2: Sketch 40 held near the list's top until the list is scrolled there, the pointer now over
/// Default geometry: let go, it drops at its line, where the pointer last moved.
#[gpui::test]
fn a_drag_carried_over_default_geometry_drops_at_its_line(cx: &mut TestAppContext) {
    let features: Vec<serde_json::Value> = (1..=60).map(|n| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [10.0, 10.0]] }] })).collect();
    let (window, view) = part_studio_from(cx, "fl-autoscroll-top", Some(serde_json::json!({ "units": "mm", "features": features })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let l = List { window, view };
    let origin = l.at(cx, "feature:Origin");
    let row_h = f32::from(l.bounds(cx, "feature:Sketch 1").expect("Sketch 1's row").size.height);
    let scroll = |cx: &mut TestAppContext, y: f32| {
        cx.update(|cx| l.view.update(cx, |v, cx| {
            let o = v.ui.list_scroll.offset();
            v.ui.list_scroll.set_offset(point(o.x, px(y)));
            cx.notify();
        }));
        draw(cx, window);
    };
    scroll(cx, -20. * row_h);
    let names: Vec<String> = (1..=60).map(|n| format!("Sketch {n}")).collect();
    let rows: Vec<_> = names.iter().filter_map(|n| Some((n.clone(), l.bounds(cx, &format!("feature:{n}"))?))).collect();
    let (under, b) = rows.iter().min_by(|a, b| f32::from(a.1.center().y - origin.y).abs().total_cmp(&f32::from(b.1.center().y - origin.y).abs())).expect("rows").clone();
    // Level with Origin's row.
    scroll(cx, -20. * row_h + f32::from(origin.y - b.center().y));
    let from = l.at(cx, "feature:Sketch 18");
    let to = l.at_y(cx, &format!("feature:{under}"), 4.);
    l.drag(cx, from, to, false);
    assert!(cx.update(|cx| cx.has_active_drag() && l.view.read(cx).ui.feature_drop.get().is_some()), "dragged over {under}");
    scroll(cx, 0.);
    assert!(["Origin", "Top", "Front", "Right"].iter().any(|n| l.bounds(cx, &format!("feature:{n}")).is_some_and(|b| b.contains(&to))), "the pointer over Default geometry");
    l.release(cx, to);
    wait_until(cx, window, |cx| !l.view.read(cx).ui_busy());
    let order = l.order(cx);
    let at = |name: &str| order.iter().position(|n| n == name);
    assert_eq!(at("Sketch 18").map(|i| i + 1), at(&under), "just before {under}, its line: {order:?}");
}

/// Parts list › Properties… on two parts (live q2962): one modal for both, "2 selected", the differing fields empty
/// ("Multiple values") and the common ones shown; a Description typed and saved goes to both and nothing else changes
/// (each keeps its name, part number and Exclude from all BOMs); a row clicked shows that part alone, Ctrl+click brings
/// the other back.
/// Live everyday-1125: with a material, a part's menu says "Edit material…" for "Assign material…" and offers
/// "Show center of mass" after the Hide items.
#[gpui::test]
fn a_part_with_a_material_offers_edit_material_and_its_center_of_mass(cx: &mut TestAppContext) {
    let l = studio(cx, "part-menu-material", 1.0);
    l.right_click(cx, "part:Part 1");
    let before = l.menu(cx);
    assert!(before.iter().any(|n| n == "Assign material…") && !before.iter().any(|n| n.ends_with("center of mass")), "{before:?}");
    l.keys(cx, "escape");
    let part = cx.update(|cx| l.view.read(cx).display.bodies[0].id.clone());
    let (doc, tab) = cx.update(|cx| (l.view.read(cx).doc.clone(), l.view.read(cx).tab));
    cx.update(|cx| doc.update(cx, |d, cx| d.edit_studio(tab, "Material", cx, |ps| ps.part_properties.entry(part).or_default().material = Some("ABS".into()))));
    draw(cx, l.window);
    l.right_click(cx, "part:Part 1");
    let menu = l.menu(cx);
    assert!(menu.iter().any(|n| n == "Edit material…") && !menu.iter().any(|n| n == "Assign material…"), "{menu:?}");
    let at = |n: &str| menu.iter().position(|m| m == n).unwrap_or_else(|| panic!("{n} in {menu:?}"));
    assert_eq!(at("Show center of mass"), at("Isolate…") - 1, "after the Hide items, before Isolate…: {menu:?}");
    assert!(at("Hide") < at("Show center of mass"));
    // Live part-menu-edit-material s14: Edit material… opens on the part's own material.
    let item = l.bounds(cx, "menu:Edit material…").expect("Edit material… in the menu").center();
    l.press(cx, item, MouseButton::Left, NONE, 1);
    let picked = cx.update(|cx| l.view.read(cx).ui.material_panel.as_ref().and_then(|m| m.picked_name()));
    assert_eq!(picked.as_deref(), Some("ABS"));
}

/// INSERT-RESULTS-AS-LIST-DEAD: Hide/show context instances' "Show search results as list" works as the Instances
/// list's (live assembly/750-753): off, the matches in their tree and "…" for the rest; on, the matches alone.
#[gpui::test]
fn the_context_instances_filter_lists_flat(cx: &mut TestAppContext) {
    use noshape_app_core::assembly_context::{AssemblyContext, ContextOccurrence};
    let l = studio(cx, "context-list", 1.0);
    cx.update(|cx| {
        l.view.update(cx, |v, cx| {
            let mesh = std::sync::Arc::new(noshape_model::display::MeshBuffers { positions: vec![[0.; 3], [0.01, 0., 0.], [0., 0.01, 0.]], normals: vec![[0., 0., 1.]; 3], indices: vec![0, 1, 2], face_ranges: vec![(0, 3)], ..Default::default() });
            let occurrences = (1..=3).map(|i| ContextOccurrence { top: noshape_model::assembly::InstanceId(i), name: format!("Part {i} <1>"), mesh: mesh.clone(), transform: glam::DMat4::IDENTITY, color: [0.5, 0.5, 0.5, 1.0] }).collect();
            let ctx = AssemblyContext { assembly: v.tab, assembly_name: "Assembly 1".into(), part: None, occurrences, insert_at: None, camera: None, context: None, other: None };
            v.set_assembly_context(Some(ctx), cx);
            v.ui.in_context.as_mut().unwrap().hide_show_open = true;
        })
    });
    draw(cx, l.window);
    let rows = |cx: &mut TestAppContext| {
        ["hs-root", "hs-inst-1", "hs-inst-2", "hs-inst-3", "hs-mates", "hs-more"].into_iter().filter(|r| l.bounds(cx, r).is_some()).collect::<Vec<_>>()
    };
    let press = |cx: &mut TestAppContext, what: &str| {
        let at = l.bounds(cx, what).expect("drawn").center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        draw(cx, l.window);
    };
    let all = ["hs-root", "hs-inst-1", "hs-inst-2", "hs-inst-3", "hs-mates"];
    assert_eq!(rows(cx), all);
    press(cx, "hs-list-btn");
    assert_eq!(rows(cx), all, "nothing typed: the tree");
    press(cx, "hs-filter");
    l.keys(cx, "2");
    draw(cx, l.window);
    assert_eq!(rows(cx), ["hs-inst-2"]);
    press(cx, "hs-list-btn");
    assert_eq!(rows(cx), ["hs-root", "hs-inst-2", "hs-more"]);
}

#[gpui::test]
fn several_parts_share_one_properties_dialog(cx: &mut TestAppContext) {
    let l = studio(cx, "multi-props", 1.0);
    let parts: Vec<noshape_model::reference::BodyId> = cx.update(|cx| l.view.read(cx).display.bodies.iter().map(|b| b.id.clone()).collect());
    let doc = cx.update(|cx| l.view.read(cx).doc.clone());
    let tab = cx.update(|cx| l.view.read(cx).tab);
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            d.edit_studio(tab, "setup", cx, |ps| {
                for (b, desc, pn, exclude) in [(&parts[0], "A", "PN-1", true), (&parts[1], "B", "PN-2", false)] {
                    let p = ps.part_properties.entry(b.clone()).or_default();
                    p.description = Some(desc.into());
                    p.part_number = Some(pn.into());
                    p.meta.vendor = Some("V".into());
                    p.meta.exclude_from_bom = exclude;
                }
            })
        })
    });
    draw(cx, l.window);
    l.click(cx, "part:Part 1", NONE);
    l.click(cx, "part:Part 2", Modifiers::secondary_key());
    assert_eq!(l.selected(cx), ["Part 1", "Part 2"]);
    l.right_click(cx, "part:Part 2");
    let at = l.bounds(cx, "menu:Properties…").expect("Properties… in the menu").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
    let form = crate::properties_dialog::open_form().expect("the Properties modal");
    let read = |cx: &mut TestAppContext| cx.update(|cx| (form.read(cx).header(), form.read(cx).mixed_fields(), form.read(cx).list_rows()));
    let (header, mixed, rows) = read(cx);
    assert_eq!(header, "2 selected");
    assert_eq!(mixed, ["Name", "Description", "Part number", "Exclude from all BOMs"], "the differing fields (Vendor V is common)");
    assert_eq!(rows, [("Part 1".to_string(), true), ("Part 2".to_string(), true)]);
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.focus_field("Description", w, cx))).unwrap();
    l.keys(cx, "D");
    assert_eq!(cx.update(|cx| form.read(cx).edited_marks()), ["Description"], "the orange corner on the edited field (and on both rows)");
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.press_save(true, w, cx))).unwrap();
    draw(cx, l.window);
    let props = |cx: &mut TestAppContext, i: usize| cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.part_properties.get(&parts[i]).cloned()).unwrap_or_default());
    for (i, pn, exclude) in [(0, "PN-1", true), (1, "PN-2", false)] {
        let p = props(cx, i);
        assert_eq!((p.description.as_deref(), p.part_number.as_deref(), p.meta.vendor.as_deref(), p.meta.exclude_from_bom), (Some("D"), Some(pn), Some("V"), exclude), "part {}", i + 1);
    }
    let names: Vec<String> = cx.update(|cx| l.view.read(cx).display.bodies.iter().map(|b| b.name.clone()).collect());
    assert_eq!(names, ["Part 1", "Part 2", "Part 3"], "the names stay");
    // Again: a row alone, then both.
    l.right_click(cx, "part:Part 2");
    let at = l.bounds(cx, "menu:Properties…").expect("Properties… in the menu").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
    let form = crate::properties_dialog::open_form().expect("the Properties modal");
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.press_row(0, NONE, w, cx))).unwrap();
    let (header, mixed, rows) = cx.update(|cx| (form.read(cx).header(), form.read(cx).mixed_fields(), form.read(cx).list_rows()));
    assert_eq!((header.as_str(), mixed.len()), ("Part 1", 0));
    assert_eq!(rows, [("Part 1".to_string(), true), ("Part 2".to_string(), false)], "the list still shows both");
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.press_row(1, Modifiers::secondary_key(), w, cx))).unwrap();
    assert_eq!(cx.update(|cx| form.read(cx).header()), "2 selected");
}

/// Properties' settings are switches at the end of their rows; one the parts don't agree on has a dash until it is clicked.
#[gpui::test]
fn in_the_new_look_properties_have_switches(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_properties_have_switches", crate::theme::set_dark).is_some() || !noshape_ui::switches() {
        return;
    }
    let l = studio(cx, "props-switches", 1.0);
    let parts: Vec<noshape_model::reference::BodyId> = cx.update(|cx| l.view.read(cx).display.bodies.iter().map(|b| b.id.clone()).collect());
    let (doc, tab) = cx.update(|cx| (l.view.read(cx).doc.clone(), l.view.read(cx).tab));
    cx.update(|cx| doc.update(cx, |d, cx| d.edit_studio(tab, "setup", cx, |ps| ps.part_properties.entry(parts[0].clone()).or_default().meta.exclude_from_bom = true)));
    draw(cx, l.window);
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.open_parts_meta(parts[..2].to_vec(), w, cx))).unwrap();
    draw(cx, l.window);
    let form = crate::properties_dialog::open_form().expect("the Properties modal");
    const EXCLUDE: &str = "props-check:Exclude from all BOMs";
    let mut vcx = gpui_kit::VisualTestContext::from_window(l.window, cx);
    let middle = vcx.update(|w, _| w.viewport_size().height) / 2.;
    // The rows stand below the fold.
    for _ in 0..60 {
        let row = vcx.debug_bounds(EXCLUDE).expect("Exclude from all BOMs");
        if row.center().y < middle {
            break;
        }
        vcx.simulate_event(gpui_kit::ScrollWheelEvent { position: point(row.center().x, middle), delta: gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-40.))), ..Default::default() });
        vcx.update(|w, cx| w.draw(cx).clear(cx));
    }
    assert!(vcx.update(|_, cx| form.read(cx).mixed_fields()).contains(&"Exclude from all BOMs".to_string()));
    noshape_ui_test_support::assert_switch_is_mixed(&mut vcx, EXCLUDE);
    let redraw = |vcx: &mut gpui_kit::VisualTestContext| {
        vcx.update(|w, cx| w.draw(cx).clear(cx));
        vcx.run_until_parked();
    };
    noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, EXCLUDE, redraw);
    assert!(!vcx.update(|_, cx| form.read(cx).mixed_fields()).contains(&"Exclude from all BOMs".to_string()), "both have the click's value");
    let [exclude, mass] = [EXCLUDE, "props-check:Override"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    assert_eq!(mass.right(), exclude.right(), "Mass's Override ends with the other switches");
}

/// The part Properties modal is live's 1173×687 with nothing stored, centred, 15 px from the top
/// (live psui/properties-dialog-1123 at 1920×1080: buttons 5.25 px apart, Close x 1474.1 w 57.9, y 653 h 33.5).
#[gpui::test]
fn the_properties_modal_has_lives_size(cx: &mut TestAppContext) {
    let l = studio(cx, "props-size", 1.0);
    assert_eq!(crate::properties_dialog::props_size(), (1173., 687.), "nothing stored");
    l.right_click(cx, "part:Part 1");
    let at = l.bounds(cx, "menu:Properties…").expect("Properties… in the menu").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
    let mid = cx.update_window(l.window, |_, w, _| f32::from(w.viewport_size().width) / 2.).unwrap();
    let [apply, save, close] = ["meta-apply", "meta-save", "meta-close"].map(|id| l.bounds(cx, id).expect(id));
    // (The buttons' widths follow the font, so Apply's left is checked through the 5.25 px gaps.)
    let got = [f32::from(save.left() - apply.right()), f32::from(close.left() - save.right()), f32::from(close.right()) - mid, f32::from(close.top()), f32::from(close.bottom())];
    let live = [5.25, 5.25, 1474.1 + 57.9 - 960., 653., 686.5];
    assert!(got.iter().zip(live).all(|(g, l)| (g - l).abs() <= 1.), "gaps, Close right (from the centre), Close top/bottom: ours {got:?}, live {live:?}");
}

/// A part's Properties: Reset all goes by the saved values, so a Part number only typed stays (live
/// part-properties-typed-reset-all: "P-100" kept); one saved is reset.
#[gpui::test]
fn reset_all_resets_saved_properties_not_typing(cx: &mut TestAppContext) {
    let l = studio(cx, "reset-props", 1.0);
    let open = |cx: &mut TestAppContext| {
        l.right_click(cx, "part:Part 1");
        let at = l.bounds(cx, "menu:Properties…").expect("Properties… in the menu").center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        draw(cx, l.window);
        crate::properties_dialog::open_form().expect("the Properties modal")
    };
    let pn = |cx: &mut TestAppContext, f: &Entity<crate::properties_dialog::MetaForm>| cx.update(|cx| f.read(cx).values(cx).part_number);
    let form = open(cx);
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.focus_field("Part number", w, cx))).unwrap();
    gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("P-100");
    draw(cx, l.window);
    l.click(cx, "meta-reset", NONE);
    assert_eq!(pn(cx, &form), "P-100", "typing alone doesn't enable Reset all");
    cx.update_window(l.window, |_, w, cx| form.update(cx, |f, cx| f.press_save(true, w, cx))).unwrap();
    draw(cx, l.window);
    let form = open(cx);
    assert_eq!(pn(cx, &form), "P-100", "saved");
    l.click(cx, "meta-reset", NONE);
    assert_eq!(pn(cx, &form), "", "a saved Part number is reset");
}

/// Live var-delete-used-variable s11: a Variable's row menu is Edit… | Add selection to folder… | Suppress, Dynamic
/// suppression | Show dependencies… | Roll to here | Delete (Add comment: cloud), no Rename nor Zoom to selection.
#[gpui::test]
fn a_variables_row_menu_as_live(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-variable-menu", 1.);
    let name = cx.update(|cx| {
        let (doc, tab) = { let v = l.view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Variable", cx, |ps| {
                let mut f = ps.new_feature("assignVariable", &units).unwrap();
                f.params.set("name", noshape_model::ParamValue::Text("width".into()));
                f.params.set("variableType", noshape_model::ParamValue::Enum("LENGTH".into()));
                f.params.set("lengthValue", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("30 mm")));
                ps.features.insert(0, f);
            });
        });
        l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.name.clone()).expect("the variable")
    });
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    l.right_click(cx, &format!("feature:{name}"));
    assert_eq!(l.menu(cx), ["Edit…", "Add selection to folder…", "Suppress", "Dynamic suppression", "Show dependencies…", "Roll to here", "Delete"]);
}

/// Live dp59-suppress s8: a Delete part row's menu has no Zoom to selection (Rename | Edit… | Add selection to folder… |
/// Suppress, Dynamic suppression | Show dependencies… | Delete; Add comment: cloud).
#[gpui::test]
fn a_delete_part_rows_menu_has_no_zoom(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-delete-part-menu", 1.);
    let name = cx.update(|cx| {
        let part = l.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 2").map(|b| Reference::Body(b.id.clone())).expect("Part 2");
        let (doc, tab) = { let v = l.view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Delete part", cx, |ps| {
                let mut f = ps.new_feature("deleteBodies", &units).unwrap();
                f.params.set("entities", noshape_model::ParamValue::Query(vec![part]));
                ps.features.push(f);
            });
        });
        l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "deleteBodies")).map(|f| f.name.clone()).expect("the Delete part")
    });
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    l.right_click(cx, &format!("feature:{name}"));
    let menu = l.menu(cx);
    assert!(!menu.iter().any(|r| r == "Zoom to selection") && menu.iter().any(|r| r == "Show dependencies…"), "{menu:?}");
}

/// Live tg110-suppress s17: a Tag row's menu has no Edit Sketch 1…, Show dimensions nor Zoom to selection (Rename | Edit… |
/// Add selection to folder… | Suppress, Dynamic suppression | Show dependencies… | Delete; Add comment: cloud); its
/// tooltip is its name alone.
#[gpui::test]
fn a_tag_rows_menu_has_no_sketch_items_nor_zoom(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-tag-menu", 1.);
    let name = cx.update(|cx| {
        let sketch = l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "sketch")).map(|f| f.id).expect("a sketch");
        let (doc, tab) = { let v = l.view.read(cx); (v.doc.clone(), v.tab) };
        doc.update(cx, |d, cx| {
            let units = d.session.doc.settings.units;
            d.edit_studio(tab, "Tag", cx, |ps| {
                let mut f = ps.new_feature("tag", &units).unwrap();
                f.params.set("sketch", noshape_model::ParamValue::Query(vec![Reference::Sketch(sketch)]));
                ps.features.push(f);
            });
        });
        l.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "tag")).map(|f| f.name.clone()).expect("the Tag")
    });
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    l.hover(cx, &format!("feature:{name}"), 450);
    assert_eq!(crate::ui_script::shown_tooltip(), Some(name.clone()), "its tooltip names no inputs (live tg130-form-parts s19)");
    l.right_click(cx, &format!("feature:{name}"));
    let menu = l.menu(cx);
    assert!(!menu.iter().any(|r| r.starts_with("Edit Sketch") || r == "Show dimensions" || r == "Zoom to selection") && menu.iter().any(|r| r == "Show dependencies…"), "{menu:?}");
}

/// Live dp59-reclick-deselect: in Delete part, the parts its preview deleted stay drawn see-through and a click on one
/// takes it out of Entities to delete again.
#[gpui::test]
fn a_part_delete_part_deleted_is_reclicked_out(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let l = studio(cx, "fl-delete-part-reclick", 1.);
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
        v.selection.clear();
        v.start_feature("deleteBodies", w, cx);
    }))
    .unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let face = |cx: &mut TestAppContext, part: &str| cx.update(|cx| {
        let v = l.view.read(cx);
        let b = v.ui.preview_before.as_deref().unwrap_or(&v.display).bodies.iter().find(|b| b.name == part).expect("the part");
        b.face_refs.first().cloned().expect("a face")
    });
    let click = |cx: &mut TestAppContext, part: &str| {
        let reference = face(cx, part);
        cx.update(|cx| l.view.update(cx, |v, cx| v.pick(PickTarget { reference, kind: PickKind::Face, anchor: None }, cx)));
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        draw(cx, l.window);
    };
    let picked = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = l.view.read(cx);
        let refs = v.edit.as_ref().map(|e| e.dialog.read(cx).feature.params.query("entities").to_vec()).unwrap_or_default();
        let shown = v.display_for_scene();
        let ghosts: Vec<String> = shown.bodies.iter().filter(|b| b.color[3] < 0.5).map(|b| b.name.clone()).collect();
        let names: Vec<String> = refs.iter().filter_map(|r| match r {
            Reference::Body(id) => v.ui.preview_before.as_deref().and_then(|d| d.body(id)).map(|b| b.name.clone()),
            _ => None,
        }).collect();
        (names, ghosts)
    });
    click(cx, "Part 1");
    click(cx, "Part 2");
    let both = picked(cx);
    click(cx, "Part 1");
    assert_eq!((both, picked(cx)), (
        (names(&["Part 1", "Part 2"]), names(&["Part 1", "Part 2"])),
        (names(&["Part 2"]), names(&["Part 2"])),
    ), "(picked, drawn see-through) with both picked, after Part 1's re-click");
}

/// Live section-view-include-tab-part / -exclude-part: with Section view open, a Parts list row selects nothing while
/// Section planes is active, and goes into Items to exclude (and the selection, till ✓) once that field is active.
#[gpui::test]
fn a_part_row_goes_into_the_section_dialogs_items_field(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-section-items", 1.);
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.section_through(Reference::Plane(DatumPlane::Front), w, cx))).unwrap();
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = l.view.read(cx);
        (v.selection.len(), v.ui.section_dialog.as_ref().map(|d| d.items.len()))
    });
    l.click(cx, "part:Part 2", NONE);
    assert_eq!(state(cx), (0, Some(0)), "Section planes active: nothing selected, no item");
    l.view.update(cx, |v, _| v.ui.section_dialog.as_mut().expect("the dialog").items_active = true);
    l.click(cx, "part:Part 2", NONE);
    assert_eq!(state(cx), (1, Some(1)), "Items to exclude active: Part 2 is an item, selected while it is");
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.end_section_dialog(true, w, cx))).unwrap();
    assert_eq!(state(cx), (0, None), "✓: the item leaves the selection");
}

/// A Plane feature's row menu has the default planes' items (live hm1227-rowmenu-plane s18, s46), and they work on its
/// plane; hidden, it offers Show all planes. (Add comment is cloud.)
#[gpui::test]
fn a_plane_features_row_menu_has_the_planes_items(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "cPlane", "name": "Plane 1", "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": "30 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "list-plane-row-menu", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.planes.len() == 4);
    draw(cx, window);
    let l = List { window, view };
    let choose = |cx: &mut TestAppContext, name: &str| {
        l.right_click(cx, "feature:Plane 1");
        let at = l.bounds(cx, &format!("menu:{name}")).unwrap_or_else(|| panic!("no {name} row: {:?}", l.menu(cx))).center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        wait_until(cx, window, |cx| !l.view.read(cx).ui_busy());
        draw(cx, window);
    };
    let shown = |cx: &mut TestAppContext| -> Vec<String> { cx.update(|cx| l.view.read(cx).display.planes.iter().filter(|p| !p.hidden).map(|p| p.name.clone()).collect()) };
    let plane = cx.update(|cx| l.view.read(cx).display.planes.iter().find(|p| p.name == "Plane 1").expect("Plane 1").reference.clone());

    l.right_click(cx, "feature:Plane 1");
    let want = ["Rename", "Edit…", "Add selection to folder…", "New sketch…", "Offset plane…", "Size to Part Studio", "Hide", "Hide other planes", "Hide all planes", "Section view…", "Suppress", "Dynamic suppression", "Zoom to selection", "View normal to", "Show dependencies…", "Delete"];
    assert_eq!(l.menu(cx), want.map(String::from).to_vec(), "Plane 1's menu, shown");

    choose(cx, "Size to Part Studio");
    assert!(cx.update(|cx| l.view.read(cx).studio(cx).unwrap().plane_sizes.iter().any(|(r, ..)| *r == plane)), "Size to Part Studio sizes Plane 1");
    choose(cx, "Hide other planes");
    assert_eq!(shown(cx), ["Plane 1"], "Hide other planes keeps Plane 1");
    choose(cx, "Hide all planes");
    assert_eq!(shown(cx), [""; 0], "Hide all planes");
    l.right_click(cx, "feature:Plane 1");
    let want = ["Rename", "Edit…", "Add selection to folder…", "New sketch…", "Offset plane…", "Size to Part Studio", "Show", "Show all planes", "Section view…", "Suppress", "Dynamic suppression", "Zoom to selection", "View normal to", "Show dependencies…", "Delete"];
    assert_eq!(l.menu(cx), want.map(String::from).to_vec(), "Plane 1's menu, hidden");
    choose(cx, "Show all planes");
    assert_eq!(shown(cx).len(), 4, "Show all planes");
    choose(cx, "Offset plane…");
    let picked = cx.update(|cx| {
        let v = l.view.read(cx);
        v.edit.as_ref().map(|e| { let f = &e.dialog.read(cx).feature; (f.type_id.clone(), f.params.query("entities").to_vec()) })
    });
    assert_eq!(picked, Some(("cPlane".to_string(), vec![plane])), "Offset plane… starts Plane with Plane 1 picked");
}

/// A Mate connector's row menu (live hm1227-rowmenu-ps t1 and t2 s88): New sketch… on the connector, Section view… after
/// Hide, no Zoom to selection. (Add comment is cloud.)
#[gpui::test]
fn a_mate_connectors_row_menu_has_new_sketch_and_no_zoom(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "mateConnector", "name": "Mate connector 1", "params": { "originQuery": ["vertex through [40, 40, 10]"] } }
    ] });
    let (window, view) = part_studio_from(cx, "list-connector-row-menu", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.connectors.len() == 1);
    draw(cx, window);
    let l = List { window, view };
    l.right_click(cx, "feature:Mate connector 1");
    let want = ["Rename", "Edit…", "Add selection to folder…", "New sketch…", "Hide", "Section view…", "Suppress", "Dynamic suppression", "Show dependencies…", "Delete"];
    assert_eq!(l.menu(cx), want.map(String::from).to_vec(), "Mate connector 1's menu");
    let at = l.bounds(cx, "menu:New sketch…").expect("New sketch…").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
    wait_until(cx, window, |cx| !l.view.read(cx).ui_busy());
    let connector = cx.update(|cx| l.view.read(cx).display.connectors[0].reference.clone());
    let sketch = cx.update(|cx| {
        let v = l.view.read(cx);
        v.edit.as_ref().map(|e| { let f = &e.dialog.read(cx).feature; (f.type_id.clone(), f.params.query("sketchPlane").to_vec()) })
    });
    assert_eq!(sketch, Some(("sketch".to_string(), vec![connector])), "New sketch… lies on the connector");
}

/// Live cl218-delete s15: a Cut list's row menu has no Zoom to selection and no appearance item (Rename, Edit…, Add
/// selection to folder…, Suppress, Dynamic suppression, Show dependencies…, Delete; Add comment: cloud).
#[gpui::test]
fn a_cut_lists_row_menu_has_no_zoom_or_appearance(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[0, 0], [80, 0]] }, { "line": [[0, 40], [60, 40]] }] },
        { "type": "frame", "name": "Frame 1", "params": { "selections": ["Sketch 1 edges"] } },
        { "type": "cutlist", "name": "Cut list 1", "params": { "selectAllFrames": true } }
    ] });
    let (window, view) = part_studio_from(cx, "list-cut-list-menu", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).has_frames());
    draw(cx, window);
    let l = List { window, view };
    l.right_click(cx, "feature:Cut list 1");
    let want = ["Rename", "Edit…", "Add selection to folder…", "Suppress", "Dynamic suppression", "Show dependencies…", "Delete"];
    assert_eq!(l.menu(cx), want.map(String::from).to_vec(), "Cut list 1's menu");
}

/// A Frame of a built-in profile: Update linked document… and Open linked document after Dynamic suppression, both on
/// (live hm1222-framemenu, -framemenu2; Add comment is cloud).
#[gpui::test]
fn a_library_frames_row_menu_has_its_linked_document_rows_on(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[0, 0], [80, 0]] }, { "line": [[0, 40], [60, 40]] }] },
        { "type": "frame", "name": "Frame 1", "params": { "selections": ["Sketch 1 edges"] } },
        { "type": "cutlist", "name": "Cut list 1", "params": { "selectAllFrames": true } }
    ] });
    let (window, view) = part_studio_from(cx, "list-frame-linked-menu", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).has_frames());
    draw(cx, window);
    let l = List { window, view };
    l.right_click(cx, "feature:Frame 1");
    let want = ["Rename", "Edit…", "Edit Sketch 1…", "Show dimensions", "Add selection to folder…", "Suppress", "Dynamic suppression",
        "Update linked document…", "Open linked document", "Zoom to selection", "Show dependencies…", "Roll to here",
        "Add appearance to feature…", "Delete"];
    assert_eq!(l.menu(cx), want.map(String::from).to_vec(), "Frame 1's menu");
    let enabled = |label: &str| cx.update(|cx| crate::os_menu::open_menu(cx).and_then(|m| m.read(cx).enabled(label)));
    assert_eq!(enabled("Update linked document…"), Some(true));
    assert_eq!(enabled("Open linked document"), Some(true));
    assert_eq!(enabled("Suppress"), Some(true));
}

/// Opened on `doc`, every body built.
fn cascade_studio(cx: &mut TestAppContext, name: &str, doc: serde_json::Value, bodies: usize) -> List {
    let (window, view) = part_studio_from(cx, name, Some(doc));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == bodies);
    draw(cx, window);
    List { window, view }
}

impl List {
    fn feature(&self, cx: &mut TestAppContext, name: &str) -> noshape_model::FeatureId {
        cx.update(|cx| self.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id)
    }

    /// `name` deleted, the rest regenerated.
    fn delete(&self, cx: &mut TestAppContext, name: &str) {
        let id = self.feature(cx, name);
        self.view.update(cx, |v, cx| v.delete_features(vec![id], cx));
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
        draw(cx, self.window);
    }

    /// `name`'s dialog opened, its first field's state.
    fn first_field(&self, cx: &mut TestAppContext, name: &str) -> serde_json::Value {
        let id = self.feature(cx, name);
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
        draw(cx, self.window);
        let state = cx.update_window(self.window, |_, w, cx| self.view.read(cx).ui_state(w, cx)).unwrap();
        state["dialog"]["fields"][0].clone()
    }
}

/// Live ce438-sketch-plane-menu, -repick (12-07): Extrude 1 deleted under Sketch 2 on its top face. The red Sketch 2's
/// menu has Show dimensions, Section view… and its appearance but no Hide (Add comment left out); its row is not hidden;
/// its Sketch plane holds a plain "Missing Entity", the field ok (s26).
#[gpui::test]
fn a_sketch_that_lost_its_plane_has_lives_menu_and_a_missing_entity(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 15, 10]", "shapes": [{ "circle": [[20, 15], [25, 15]] }] }] });
    let l = cascade_studio(cx, "ce438-lost-plane", doc, 1);
    l.delete(cx, "Extrude 1");
    l.right_click(cx, "feature:Sketch 2");
    assert_eq!(l.menu(cx), names(&["Rename", "Edit…", "Edit healthy moment of Sketch 2…", "Show dimensions", "Add selection to folder…", "Hide other sketches", "Hide all sketches", "Section view…", "Suppress", "Dynamic suppression", "Show dependencies…", "Edit sketch appearance…", "Delete"]));
    l.keys(cx, "escape");
    let state = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
    let row = state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Sketch 2").unwrap().clone();
    assert_eq!((row["state"].as_str(), row["hidden"].as_bool()), (Some("error"), Some(false)), "{row}");
    let field = l.first_field(cx, "Sketch 2");
    assert_eq!((&field["items"], &field["redItems"], field["state"].as_str()), (&serde_json::json!(["Missing Entity"]), &serde_json::json!([]), Some("ok")), "{field}");
    // Open, it draws nothing, but its circle is still listed (live2 12-23).
    let state = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["sketch"]["entities"], serde_json::json!(["circle"]), "{}", state["sketch"]);
    // Hidden, its tooltip has no "(Hidden)" (live ce438-two-level-cascade s35).
    l.keys(cx, "escape");
    let sketch = Reference::Sketch(l.feature(cx, "Sketch 2"));
    l.view.update(cx, |v, cx| v.set_visibility(std::slice::from_ref(&sketch), true, cx));
    l.hover(cx, "feature:Sketch 2", 1500);
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Sketch 2 did not regenerate properly: Select a sketch plane.\n1 missing selection"));
}

/// Live ev1212-fl-reorder-error-then-suppress-error-row s5: Sketch 2 dragged below Extrude 2, Extrude 2's menu has no
/// Edit Sketch 2… nor Show dimensions (its sketch isn't above it).
#[gpui::test]
fn a_feature_whose_sketch_moved_below_it_has_no_edit_sketch_row(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2)] });
    let l = cascade_studio(cx, "reorder-sketch-below", doc, 2);
    let sketch = l.feature(cx, "Sketch 2");
    l.view.update(cx, |v, cx| v.drop_features(sketch, 3, true, cx));
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 1);
    l.right_click(cx, "feature:Extrude 2");
    assert_eq!(l.menu(cx), names(&["Rename", "Edit…", "Edit healthy moment of Extrude 2…", "Add selection to folder…", "Suppress", "Dynamic suppression", "Show dependencies…", "Roll to here", "Delete"]));
}

/// Live ev1212-fl-rollback-then-drag-{active-row-below,rolled-row-above}-bar s5-8: the bar after Extrude 1 keeps its
/// place among the rows that stay. Extrude 1 dragged below Extrude 2 rolls back with it (the bar after Sketch 1);
/// Sketch 2 dragged above Extrude 1 shows (the bar still after Extrude 1). Undo puts both back.
#[gpui::test]
fn a_drag_across_the_rollback_bar_keeps_the_bar_among_the_rows_that_stay(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2)] });
    for (case, dragged, to, after, order, rolled) in [
        ("active row below", "Extrude 1", 3, true, ["Sketch 1", "Sketch 2", "Extrude 2", "Extrude 1"], "Sketch 1"),
        ("rolled row above", "Sketch 2", 1, false, ["Sketch 1", "Sketch 2", "Extrude 1", "Extrude 2"], "Extrude 1"),
    ] {
        let l = cascade_studio(cx, &format!("rollback-drag-{}", case.replace(' ', "-")), doc.clone(), 2);
        l.view.update(cx, |v, cx| v.set_rollback(Some(2), cx));
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        assert_eq!(l.rolled_to(cx).as_deref(), Some("Extrude 1"), "{case}");
        let f = l.feature(cx, dragged);
        l.view.update(cx, |v, cx| v.drop_features(f, to, after, cx));
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        assert_eq!((l.order(cx), l.rolled_to(cx).as_deref()), (names(&order), Some(rolled)), "{case}");
        l.undo(cx);
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        assert_eq!((l.order(cx), l.rolled_to(cx).as_deref()), (names(&["Sketch 1", "Extrude 1", "Sketch 2", "Extrude 2"]), Some("Extrude 1")), "{case}: undo");
    }
}

/// Live fl364-folder-drag-out s16: Extrude 1 dragged out of its selected folder to below Sketch 2 takes the whole folder
/// there; with nothing selected it leaves the folder. A selected folder isn't dropped into itself.
#[gpui::test]
fn a_feature_dragged_out_of_its_selected_folder_takes_the_folder(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2)] });
    for (case, selected, to, order, inside) in [
        ("folder selected", true, 2, ["Sketch 2", "Sketch 1", "Extrude 1", "Extrude 2"], ["Sketch 1", "Extrude 1"].as_slice()),
        ("nothing selected", false, 2, ["Sketch 1", "Sketch 2", "Extrude 1", "Extrude 2"], &["Sketch 1"]),
        ("into itself", true, 0, ["Sketch 1", "Extrude 1", "Sketch 2", "Extrude 2"], &["Sketch 1", "Extrude 1"]),
    ] {
        let l = cascade_studio(cx, &format!("folder-drag-{}", case.replace(' ', "-")), doc.clone(), 2);
        nest(&l, cx, &[("Housing", &["Sketch 1", "Extrude 1"], 1)]);
        let f = l.feature(cx, "Extrude 1");
        l.view.update(cx, |v, cx| {
            let folder = v.studio(cx).and_then(|s| s.folders.first().map(|f| f.id));
            v.ui.selected_folder = folder.filter(|_| selected);
            v.drop_features(f, to, true, cx);
        });
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        let held: Vec<String> = cx.update(|cx| {
            let v = l.view.read(cx);
            v.studio(cx).map(|s| s.features.iter().filter(|f| f.folder.is_some()).map(|f| f.name.clone()).collect()).unwrap_or_default()
        });
        assert_eq!((l.order(cx), held), (names(&order), names(inside)), "{case}");
    }
}

/// Live2 12-23: a feature and a folder selected together drag as "2 items" by the folder's row too; both move in their
/// order, the feature stays out of the folder, both stay selected. The folder alone drags under its name.
#[gpui::test]
fn a_folder_selected_with_a_feature_takes_it_along(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), rect(2, 40.0), rect(3, 80.0), rect(4, 120.0)] });
    let l = cascade_studio(cx, "folder-and-feature-drag", doc, 0);
    nest(&l, cx, &[("Housing", &["Sketch 2", "Sketch 3"], 1)]);
    let one = l.feature(cx, "Sketch 1");
    let folder = cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.folders.first().map(|f| f.id))).expect("the folder");
    l.view.update(cx, |v, cx| {
        v.ui.selected_folder = Some(folder);
        let alone = v.folder_drag(folder, cx).expect("a drag");
        assert_eq!((alone.name.as_ref(), alone.folder), ("Housing", Some(folder)));
        v.selected_features = vec![one];
        let both = v.folder_drag(folder, cx).expect("a drag");
        assert_eq!((both.name.as_ref(), both.id, both.folder), ("2 items", one, None));
        v.drop_features(both.id, 3, true, cx);
    });
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    assert_eq!(l.order(cx), names(&["Sketch 4", "Sketch 1", "Sketch 2", "Sketch 3"]));
    cx.update(|cx| {
        let v = l.view.read(cx);
        let held: Vec<String> = v.studio(cx).map(|s| s.features.iter().filter(|f| f.folder == Some(folder)).map(|f| f.name.clone()).collect()).unwrap_or_default();
        assert_eq!(held, names(&["Sketch 2", "Sketch 3"]));
        assert_eq!((v.selected_features.clone(), v.ui.selected_folder), (vec![one], Some(folder)), "both stay selected");
    });
}

/// Live ev1212-fl-suppress-sketch-then-delete-its-extrude s7: Sketch 2 suppressed, Extrude 2's (error) row menu has no
/// Edit Sketch 2… nor Show dimensions.
#[gpui::test]
fn a_feature_whose_sketch_is_suppressed_has_no_edit_sketch_row(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2)] });
    let l = cascade_studio(cx, "suppress-sketch-menu", doc, 2);
    let sketch = l.feature(cx, "Sketch 2");
    l.view.update(cx, |v, cx| v.set_suppressed(vec![sketch], true, cx));
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy() && l.view.read(cx).display.bodies.len() == 1);
    l.right_click(cx, "feature:Extrude 2");
    let menu = l.menu(cx);
    assert!(!menu.iter().any(|m| m.starts_with("Edit Sketch") || m == "Show dimensions"), "{menu:?}");
    assert!(menu.iter().any(|m| m == "Delete"), "{menu:?}");
}

/// Live ce438-fillet-edge-repick s26: a Fillet with one missing edge and one that resolves has its field ok (the missing
/// chip still red), the title ok.
#[gpui::test]
fn a_fillet_with_a_missing_edge_beside_a_good_one_has_its_field_ok(cx: &mut TestAppContext) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let fillet = serde_json::json!({ "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [10, 0, 10]", "edge through [50, 0, 10]"], "radius": "2 mm" } });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2), fillet] });
    let l = cascade_studio(cx, "ce438-fillet-half-missing", doc, 2);
    l.delete(cx, "Extrude 2");
    let field = l.first_field(cx, "Fillet 1");
    assert_eq!((&field["items"], &field["redItems"], field["state"].as_str()), (&serde_json::json!(["Edge of Extrude 1", "Missing Edge"]), &serde_json::json!(["Missing Edge"]), Some("ok")), "{field}");
}

/// Live2 ev1212 (batches 10, 11: part-hide-other-parts, plane-hide, part-hide-all-show-all, plane-hide-all-planes,
/// fl-sketch-show, sketch-show-all-sketches): every visibility change from a row's menu is its own undo step; each Undo
/// takes back the last one only.
#[gpui::test]
fn every_visibility_change_is_its_own_undo_step(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-visibility-undo", 1.);
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = l.view.read(cx);
        let mut s: Vec<String> = v.display.bodies.iter().filter(|b| !b.hidden).map(|b| b.name.clone()).collect();
        s.extend(v.display.planes.iter().filter(|p| !p.hidden).map(|p| format!("{:?}", p.reference)));
        s.extend(v.display.sketches.iter().filter(|k| !k.hidden).map(|k| format!("{:?}", k.feature)));
        s
    });
    let steps = [
        ("part:Part 1", "menu:Hide"),
        ("part:Part 2", "menu:Hide other parts"),
        ("part:Part 2", "menu:Hide all parts"),
        ("part:Part 2", "menu:Show all parts"),
        ("feature:Plane 1", "menu:Hide"),
        ("feature:Top", "menu:Hide all planes"),
        ("feature:Sketch 1", "menu:Show"),
        ("feature:Sketch 2", "menu:Show all sketches"),
    ];
    let mut seen = vec![shown(cx)];
    for (row, item) in steps {
        l.keys(cx, "escape");
        l.right_click(cx, row);
        let at = l.bounds(cx, item).unwrap_or_else(|| panic!("no {item} on {row}: {:?}", l.menu(cx))).center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        let now = shown(cx);
        assert_ne!(Some(&now), seen.last(), "{row} › {item} changed nothing");
        seen.push(now);
    }
    for (i, (row, item)) in steps.iter().enumerate().rev() {
        l.undo(cx);
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        assert_eq!(shown(cx), seen[i], "Undo of {row} › {item}");
    }
}

/// Live2 ev1212-part-copy-here and -part-delete: a part row's Copy here… opens Transform 1 (Translate by XYZ, 0 mm,
/// Copy part on) with Undo off; its Delete… opens "Delete part 1" with the part in Entities to delete.
#[gpui::test]
fn a_part_rows_copy_here_and_delete_open_their_features(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-copy-here-delete", 1.);
    let open = |cx: &mut TestAppContext, item: &str| {
        l.keys(cx, "escape");
        l.right_click(cx, "part:Part 1");
        let at = l.bounds(cx, item).unwrap_or_else(|| panic!("no {item}: {:?}", l.menu(cx))).center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        draw(cx, l.window);
        let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
        let d = &s["dialog"];
        let field = |label: &str| d["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == label).cloned()).unwrap_or_default();
        (d["title"].as_str().map(str::to_string), field("Copy part")["checked"].clone(), field("Entities to delete")["items"].clone(), s["undo"]["undo"].clone())
    };
    let copy = open(cx, "menu:Copy here…");
    assert_eq!((copy.0.as_deref(), &copy.1, &copy.3), (Some("Transform 1"), &serde_json::json!(true), &serde_json::json!(false)), "Copy here…: (title, Copy part, Undo)");
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    let delete = open(cx, "menu:Delete…");
    assert_eq!((delete.0.as_deref(), &delete.2), (Some("Delete part 1"), &serde_json::json!(["Part 1"])), "Delete…: (title, Entities to delete)");
}

/// Live ev1213-subtract-consumed-extrude2-row-hover-and-menu: the Extrude whose part a Subtract consumed has no Zoom to
/// selection (nor Add appearance to feature…); an Add extrude merged into Part 1 keeps both
/// (ev1213-extrude-add-row-menu-zoom-to-selection).
#[gpui::test]
fn a_consumed_tool_row_has_no_zoom_to_selection(cx: &mut TestAppContext) {
    let sketch = |n: u32, shape: serde_json::Value| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [shape] });
    let extrude = |n: u32, depth: &str, op: &str| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": op } });
    let doc = serde_json::json!({ "units": "mm", "features": [
        sketch(1, serde_json::json!({ "corner_rectangle": [[0.0, 0.0], [20.0, 20.0]] })), extrude(1, "10 mm", "NEW"),
        sketch(2, serde_json::json!({ "circle": [[10.0, 10.0], [13.0, 10.0]] })), extrude(2, "20 mm", "NEW"),
        sketch(3, serde_json::json!({ "corner_rectangle": [[0.0, 0.0], [5.0, 5.0]] })), extrude(3, "15 mm", "ADD"),
        { "type": "booleanBodies", "name": "Boolean 1", "params": { "operationType": "SUBTRACTION", "targets": ["part 0"], "tools": ["part 1"] } },
    ] });
    let (window, view) = part_studio_from(cx, "fl-consumed-zoom", Some(doc));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    draw(cx, window);
    let l = List { window, view };
    let mut rows = Vec::new();
    for row in ["feature:Extrude 2", "feature:Extrude 3"] {
        l.right_click(cx, row);
        let m = l.menu(cx);
        rows.push((m.iter().any(|r| r == "Zoom to selection"), m.iter().any(|r| r == "Add appearance to feature…"), m.len()));
        l.keys(cx, "escape");
    }
    assert_eq!(rows.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(), vec![(false, false), (true, true)], "(Zoom to selection, Add appearance) on Extrude 2, Extrude 3: {rows:?}");
}

/// Live hm1228-appred, hm1231-appred2: a red face with a feature or another face offers its own appearance beside a new
/// one, and the new one starts red.
#[gpui::test]
fn a_coloured_face_among_several_offers_its_own_appearance_too(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-red-face-and-more", 1.0);
    let face = |cx: &mut TestAppContext, part: &str| l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == part).and_then(|b| b.face_refs.first().cloned())).expect("a face");
    let (red, plain) = (face(cx, "Part 2"), face(cx, "Part 1"));
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
        v.edit_appearance(crate::part_studio::appearance::EditTarget::Faces(vec![red.clone()], None), w, cx);
        v.set_edit_color([192, 0, 0], w, cx);
        v.accept_appearance(cx);
    })).unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let two_faces = l.view.update(cx, |v, cx| v.selection_appearance_rows(&[], &[], &[red.clone(), plain], cx));
    assert_eq!(two_faces.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["Edit face appearance…", "Add appearance to 2 faces…"]);
    let pick = |cx: &mut TestAppContext, row: &str| {
        l.view.update(cx, |v, _| v.selection = vec![red.clone()]);
        l.right_click(cx, "feature:Extrude 1");
        let rows: Vec<String> = l.menu(cx).into_iter().filter(|r| r.contains("appearance")).collect();
        assert_eq!(rows, ["Edit selection appearance…", "Add appearance to 2 selections…"]);
        l.click(cx, &format!("menu:{row}"), Modifiers::default());
        draw(cx, l.window);
        let seen = cx.update(|cx| {
            let v = l.view.read(cx);
            let edit = v.ui.appearance_edit.as_ref().expect("the editor");
            (v.appearance_heading(&edit.target, cx).0.to_string(), edit.rgb)
        });
        l.keys(cx, "escape");
        seen
    };
    assert_eq!(pick(cx, "Add appearance to 2 selections…"), ("Face appearance 2".to_string(), [192, 0, 0]));
    assert_eq!(pick(cx, "Edit selection appearance…"), ("Face appearance 1".to_string(), [192, 0, 0]));
    // Live hm1231-appred3: it opens with the red face alone, in its field and selected; a new colour changes only that
    // appearance, and one Undo takes it back.
    l.view.update(cx, |v, _| v.selection = vec![red.clone()]);
    l.right_click(cx, "feature:Extrude 1");
    l.click(cx, "menu:Edit selection appearance…", Modifiers::default());
    draw(cx, l.window);
    let (items, selection, features) = cx.update(|cx| {
        let v = l.view.read(cx);
        (v.appearance_dialog_state(cx).expect("the editor")["feature"]["fields"][0]["items"].clone(), v.selection.clone(), v.selected_features.clone())
    });
    assert_eq!((items, selection, features), (serde_json::json!(["Face of Extrude 2"]), vec![red.clone()], Vec::new()));
    let appearances = |cx: &mut TestAppContext| l.view.update(cx, |v, cx| v.studio(cx).unwrap().appearances.iter().map(|a| (a.target.clone(), a.color)).collect::<Vec<_>>());
    let before = appearances(cx);
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| { v.set_edit_color([0, 0, 192], w, cx); v.accept_appearance(cx) })).unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let after = appearances(cx);
    assert_eq!(after.iter().map(|a| &a.0).collect::<Vec<_>>(), [&noshape_model::partstudio::AppearanceTarget::Faces(vec![red.clone()])]);
    assert!(after[0].1[0] == 0.0 && after[0].1[2] > 0.4, "blue now: {after:?}");
    l.undo(cx);
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    assert_eq!(appearances(cx), before);
}

/// Live hm1231-appred2 s32-s52: a red and a plain face made blue together: a second appearance, listed under both parts,
/// while the red one keeps its row; one Undo takes only the new one back.
#[gpui::test]
fn an_appearance_over_a_red_face_leaves_the_red_ones_row(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-blue-over-red-appearance", 1.0);
    let face = |cx: &mut TestAppContext, part: &str| l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == part).and_then(|b| b.face_refs.first().cloned())).expect("a face");
    let (red, plain) = (face(cx, "Part 2"), face(cx, "Part 1"));
    let add = |cx: &mut TestAppContext, faces: Vec<Reference>, color: [u8; 3]| {
        cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
            v.edit_appearance(crate::part_studio::appearance::EditTarget::Faces(faces, None), w, cx);
            v.set_edit_color(color, w, cx);
            v.accept_appearance(cx);
        })).unwrap();
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    };
    let rows = |cx: &mut TestAppContext| {
        l.view.update(cx, |v, cx| {
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Appearance);
            cx.notify();
        });
        draw(cx, l.window);
        cx.update(|cx| l.view.read(cx).ui.appearance_rows.join(" | "))
    };
    add(cx, vec![red.clone()], [192, 0, 0]);
    let before = rows(cx);
    assert_eq!(before, "Part 1 | Part 2 | Face appearance 1 | 1 selection | Part 3");
    add(cx, vec![red, plain], [0, 0, 192]);
    assert_eq!(rows(cx), "Part 1 | Face appearance 2 | 2 selections | Part 2 | Face appearance 1 | 1 selection | Face appearance 2 | 2 selections | Part 3");
    let colors = l.view.update(cx, |v, cx| v.studio(cx).unwrap().appearances.iter().map(|a| a.color).collect::<Vec<_>>());
    assert!(colors[0][0] > 0.4 && colors[0][2] == 0.0 && colors[1][0] == 0.0 && colors[1][2] > 0.4, "red stays red: {colors:?}");
    l.undo(cx);
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    assert_eq!(rows(cx), before);
}

/// Live hm1231-appred4: a red and a blue face picked together offer an Edit row each beside Add; the new appearance
/// starts from the first one's red, then theirs is the only row, and one Undo brings the three back. The Edit rows stand
/// in the order the appearances were made, however the faces are picked, on one part too (hm1231-appred5).
#[gpui::test]
fn two_faces_of_different_appearances_offer_to_edit_each(cx: &mut TestAppContext) {
    use crate::part_studio::appearance::EditTarget;
    let l = studio(cx, "fl-red-and-blue-face", 1.0);
    let face = |cx: &mut TestAppContext, part: &str| l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == part).and_then(|b| b.face_refs.first().cloned())).expect("a face");
    let (red, blue) = (face(cx, "Part 2"), face(cx, "Part 1"));
    let green = l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == "Part 1").and_then(|b| b.face_refs.get(1).cloned())).expect("a second face of Part 1");
    let add = |cx: &mut TestAppContext, faces: Vec<Reference>, color: Option<[u8; 3]>| {
        let starts = cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| {
            v.edit_appearance(EditTarget::Faces(faces, None), w, cx);
            let starts = v.ui.appearance_edit.as_ref().expect("the editor").rgb;
            if let Some(color) = color {
                v.set_edit_color(color, w, cx);
            }
            v.accept_appearance(cx);
            starts
        })).unwrap();
        wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
        starts
    };
    add(cx, vec![red.clone()], Some([192, 0, 0]));
    add(cx, vec![blue.clone()], Some([0, 0, 192]));
    add(cx, vec![green.clone()], Some([0, 192, 0]));
    let own = |face: &Reference, i: usize| EditTarget::Faces(vec![face.clone()], Some(i));
    let made = [own(&red, 0), own(&blue, 1), own(&green, 2)];
    for (picked, edits) in [
        (vec![&red, &blue], &made[..2]),
        (vec![&blue, &red], &made[..2]),
        (vec![&green, &blue], &made[1..]),
        (vec![&blue, &green], &made[1..]),
        (vec![&green, &red, &blue], &made[..]),
    ] {
        let picked: Vec<Reference> = picked.into_iter().cloned().collect();
        let rows = l.view.update(cx, |v, cx| v.selection_appearance_rows(&[], &[], &picked, cx));
        let mut expected: Vec<(String, EditTarget)> = edits.iter().map(|t| ("Edit face appearance…".to_string(), t.clone())).collect();
        expected.push((format!("Add appearance to {} faces…", picked.len()), EditTarget::Faces(picked, None)));
        assert_eq!(rows.into_iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(), expected);
    }
    // With a feature too (hm1231-appred6): the same rows, worded for a selection.
    let feature = l.view.update(cx, |v, cx| v.studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").expect("Extrude 1").id);
    for picked in [[&red, &blue], [&blue, &red]] {
        let picked: Vec<Reference> = picked.into_iter().cloned().collect();
        let rows = l.view.update(cx, |v, cx| v.selection_appearance_rows(&[], &[feature], &picked, cx));
        let mut expected: Vec<(String, EditTarget)> = made[..2].iter().map(|t| ("Edit selection appearance…".to_string(), t.clone())).collect();
        let all = picked.into_iter().chain([Reference::Feature(feature)]).collect();
        expected.push(("Add appearance to 3 selections…".to_string(), EditTarget::Faces(all, None)));
        assert_eq!(rows.into_iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(), expected);
    }
    let both = vec![red.clone(), blue.clone()];
    assert_eq!(add(cx, both.clone(), None), [192, 0, 0], "it starts from the first one's colour");
    let rows = |cx: &mut TestAppContext| l.view.update(cx, |v, cx| v.selection_appearance_rows(&[], &[], &both, cx)).into_iter().map(|r| (r.0, r.1)).collect::<Vec<_>>();
    assert_eq!(rows(cx), [("Edit face appearance…".to_string(), EditTarget::Faces(both.clone(), Some(3)))]);
    l.undo(cx);
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    assert_eq!(rows(cx).len(), 3);
}

/// Live cm375-row-face-sel: a face selected in the graphics counts with the row, "Add appearance to 2 selections…";
/// both go into one new appearance.
#[gpui::test]
fn a_rows_appearance_takes_the_selected_face_too(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-face-and-row-appearance", 1.0);
    let face = l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == "Part 2").and_then(|b| b.face_refs.first().cloned())).expect("a face of Part 2");
    l.view.update(cx, |v, _| v.selection = vec![face.clone()]);
    l.right_click(cx, "feature:Extrude 1");
    l.click(cx, "menu:Add appearance to 2 selections…", Modifiers::default());
    draw(cx, l.window);
    let items = cx.update(|cx| l.view.read(cx).appearance_dialog_state(cx)).expect("the editor")["feature"]["fields"][0]["items"].clone();
    assert_eq!(items, serde_json::json!(["Face of Extrude 2", "Extrude 1"]));
    let s = cx.update_window(l.window, |_, w, cx| l.view.read(cx).ui_state(w, cx)).unwrap();
    let kinds: Vec<_> = s["selection"]["items"].as_array().unwrap().iter().map(|i| i["kind"].clone()).collect();
    assert_eq!(kinds, ["FACE", "FEATURE"], "the face first (live hm1228-appsel s12)");
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| { v.set_edit_color([255, 0, 0], w, cx); v.accept_appearance(cx) })).unwrap();
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let extrude = l.view.update(cx, |v, cx| v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id))).unwrap();
    let targets = l.view.update(cx, |v, cx| v.studio(cx).unwrap().appearances.iter().map(|a| a.target.clone()).collect::<Vec<_>>());
    assert_eq!(targets, vec![noshape_model::partstudio::AppearanceTarget::Faces(vec![face, Reference::Feature(extrude)])]);
    // The Appearances panel has it under each part, with the whole count (live hm1228-appsel: "7 selections" twice).
    l.view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Appearance);
        cx.notify();
    });
    draw(cx, l.window);
    let (rows, made) = cx.update(|cx| {
        let v = l.view.read(cx);
        (v.ui.appearance_rows.clone(), v.feature_geometry(extrude).iter().filter(|r| matches!(r, Reference::Face(_))).count())
    });
    let count = format!("{} selections", made + 1);
    assert_eq!(rows, ["Part 1", "Face appearance 1", &count, "Part 2", "Face appearance 1", &count, "Part 3"]);
}

/// Live hm1228-appsel3 s9-12: two extrudes, the sketch between them and a face selected: the row's menu has the sketch's
/// appearance, then one item for the extrudes and the face together.
#[gpui::test]
fn several_rows_appearance_counts_the_selected_face(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-face-and-rows-appearance", 1.0);
    let face = l.view.update(cx, |v, _| v.display.bodies.iter().find(|b| b.name == "Part 2").and_then(|b| b.face_refs.first().cloned())).expect("a face of Part 2");
    l.click(cx, "feature:Extrude 1", Modifiers::default());
    l.click(cx, "feature:Extrude 2", Modifiers::shift());
    l.view.update(cx, |v, _| v.selection = vec![face]);
    l.right_click(cx, "feature:Extrude 1");
    let rows = l.menu(cx);
    let rows: Vec<&str> = rows.iter().map(String::as_str).filter(|r| r.contains("appearance")).collect();
    assert_eq!(rows, ["Edit sketch appearance…", "Add appearance to 3 selections…"]);
}

/// Live ev1212-bool-{union,intersect,subtract}-then-delete/suppress-boolean-undo-redo: a Boolean's row menu offers
/// "Add appearance to feature…" only for a Subtract.
#[gpui::test]
fn only_a_subtract_boolean_row_offers_an_appearance(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for (i, op) in ["UNION", "INTERSECTION", "SUBTRACTION"].into_iter().enumerate() {
        let doc = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [20.0, 20.0]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20.0, 15.0], [25.0, 15.0]] }] },
            { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
            // (Union and Intersect take every part in Tools; Subtract cuts Tools from Targets.)
            if op == "SUBTRACTION" {
                serde_json::json!({ "type": "booleanBodies", "name": "Boolean 1", "params": { "operationType": op, "targets": ["part 0"], "tools": ["part 1"] } })
            } else {
                serde_json::json!({ "type": "booleanBodies", "name": "Boolean 1", "params": { "operationType": op, "tools": ["part 0", "part 1"] } })
            },
        ] });
        let (window, view) = part_studio_from(cx, &format!("fl-bool-appearance-{i}"), Some(doc));
        cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
        draw(cx, window);
        let l = List { window, view };
        l.right_click(cx, "feature:Boolean 1");
        got.push((op, l.menu(cx).iter().any(|r| r == "Add appearance to feature…")));
        l.keys(cx, "escape");
    }
    assert_eq!(got, vec![("UNION", false), ("INTERSECTION", false), ("SUBTRACTION", true)]);
}

/// Live hm1227-menukeys2 and -menukeys-cam: a feature row's menu, the graphics' own and the camera menu take no choice by
/// key. An arrow closes the menu and turns the view 15 degrees, Space closes it, Enter and Tab leave it as it is, also with
/// the pointer resting on a row.
#[gpui::test]
fn a_right_clicks_menu_and_the_camera_menu_choose_nothing_by_key(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-menu-keys", 1.);
    let open = |cx: &mut TestAppContext| cx.update(|cx| crate::os_menu::is_open(cx) || l.view.read(cx).context_menu.is_some());
    let forward = |cx: &mut TestAppContext| {
        let vp = cx.update(|cx| l.view.read(cx).viewport.clone());
        wait_until(cx, l.window, |cx| !vp.read(cx).camera_moving());
        cx.update(|cx| vp.read(cx).camera.forward())
    };
    let suppressed = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).is_some_and(|s| s.features[1].suppressed));
    let mut wrong = Vec::new();
    for menu in ["row", "row, on Suppress", "graphics", "camera"] {
        for (key, closes, turns) in [("up", true, true), ("down", true, true), ("left", true, true), ("right", true, true), ("space", true, false), ("shift-1", true, true), ("shift-7", true, true), ("enter", false, false), ("tab", false, false)] {
            match menu {
                "graphics" => l.graphics_menu(cx),
                "camera" => {
                    let at = l.bounds(cx, "camera-menu").expect("the camera menu's button").center();
                    l.press(cx, at, MouseButton::Left, NONE, 1);
                }
                _ => l.right_click(cx, "feature:Extrude 1"),
            }
            if menu.ends_with("Suppress") {
                let at = l.bounds(cx, "menu:Suppress").expect("the menu's Suppress row").center();
                l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
            }
            assert!(open(cx), "{menu}: no menu to press {key} in");
            let before = forward(cx);
            l.keys(cx, key);
            let turned = before.angle_between(forward(cx)).to_degrees();
            // (Left and right turn round the vertical: the view direction moves by less than the step's 15 degrees.)
            let turns_right = if turns { turned > 5. } else { turned < 0.01 };
            if open(cx) == closes || !turns_right || suppressed(cx) {
                wrong.push(format!("{menu} / {key}: open {}, turned {turned:.2}, suppressed {}", open(cx), suppressed(cx)));
            }
            if open(cx) {
                l.keys(cx, "escape");
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// A key keeps the light of the part's row under the pointer (live parts-row-dblclick-rename-escape); the pointer's next
/// move ends it when it is off the row, however far that one move goes. Back from the view in one move the row lights.
#[gpui::test]
fn a_parts_row_goes_dark_when_the_pointer_leaves_after_a_key(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-part-row-key", 1.);
    wait_until(cx, l.window, |cx| !l.view.read(cx).ui_busy());
    let part = cx.update(|cx| l.view.read(cx).display.bodies[2].id.clone());
    let row = l.at(cx, &format!("part-row-{part}"));
    let away = l.canvas(cx);
    let lit_after = |cx: &mut TestAppContext, position: Point<Pixels>| {
        l.event(cx, MouseMoveEvent { position, pressed_button: None, modifiers: NONE });
        draw(cx, l.window);
        cx.update(|cx| l.view.read(cx).hover == Some(Reference::Body(part.clone())))
    };
    for within in [false, true] {
        assert!(lit_after(cx, row), "pointed at, moved within it first: {within}; lit {:?}", cx.update(|cx| l.view.read(cx).hover.clone()));
        l.keys(cx, "j");
        draw(cx, l.window);
        assert!(cx.update(|cx| l.view.read(cx).hover.is_some()), "a key keeps it");
        if within {
            assert!(lit_after(cx, row + point(px(3.), px(0.))), "a move within the row keeps it");
        }
        assert!(!lit_after(cx, away), "off the row, moved within it first: {within}");
    }
}

/// A sketch's or feature's row pointed at and right-clicked, the pointer moved off into the view: once the menu closes, by
/// Escape, a click beside it or a chosen item, nothing it lit stays lit; pointed at again, the row lights again.
#[gpui_kit::test]
fn a_rows_light_goes_when_its_menu_closes_away_from_it(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-menu-row-unlight", 1.);
    let rest = |cx: &mut TestAppContext, ms: u64| {
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        draw(cx, l.window);
    };
    let away = l.canvas(cx);
    let mut wrong = Vec::new();
    for row in ["Sketch 1", "Extrude 1"] {
        let id = cx.update(|cx| l.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == row).unwrap().id);
        let lit = |cx: &mut TestAppContext| {
            rest(cx, 400);
            cx.update(|cx| {
                let v = l.view.read(cx);
                (v.lit_feature_row(), v.ui.list_hover_next.is_some(), !v.highlighted_hover(cx).is_empty())
            })
        };
        let selector = format!("feature:{row}");
        let to = |cx: &mut TestAppContext, position| l.event(cx, MouseMoveEvent { position, pressed_button: None, modifiers: NONE });
        for before in [0, 500] {
            for way in ["Escape", "a click beside it", "Rename"] {
                let case = format!("{row}, pointed at {before} ms, its menu closed by {way}");
                to(cx, away);
                let at = l.at(cx, &selector);
                to(cx, at);
                rest(cx, before);
                l.press(cx, at, MouseButton::Right, NONE, 1);
                assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{case}: its menu");
                to(cx, away);
                let held = lit(cx);
                if held != (Some(id), false, true) {
                    wrong.push(format!("{case}: with the menu open {held:?}"));
                }
                match way {
                    "Escape" => l.keys(cx, "escape"),
                    "Rename" => {
                        let menu = cx.update(|cx| crate::os_menu::open_menu(cx)).unwrap();
                        let chosen = cx.update_window(l.window, |_, window, cx| menu.update(cx, |m, cx| m.choose(way, window, cx))).unwrap();
                        assert!(chosen, "{case}: the menu has it");
                    }
                    _ => l.press(cx, away, MouseButton::Left, NONE, 1),
                }
                let left = lit(cx);
                if left != (None, false, false) || cx.update(|cx| crate::os_menu::is_open(cx)) {
                    wrong.push(format!("{case}: still lit {left:?}"));
                }
                l.keys(cx, "escape");
                let at = l.at(cx, &selector);
                to(cx, at);
                let again = lit(cx);
                if again != (Some(id), false, true) {
                    wrong.push(format!("{case}: pointed at again {again:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A row whose right-click menu is open keeps its fill and what it lights in the view, wherever the pointer goes, until
/// the menu closes (live and v0.4.118; the layer behind the menu ends the row's own hover).
#[gpui_kit::test]
fn an_open_row_menu_keeps_what_its_row_lights(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-menu-row-lit", 1.);
    let (sketch, shown, part) = cx.update(|cx| {
        l.view.update(cx, |v, cx| {
            let named = |name: &str| v.studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id;
            let (sketch, shown) = (named("Sketch 1"), named("Sketch 2"));
            v.set_visibility(&[Reference::Sketch(sketch)], true, cx);
            v.set_visibility(&[Reference::Sketch(shown)], false, cx);
            (sketch, shown, v.display.bodies[2].id.clone())
        })
    });
    wait_until(cx, l.window, |cx| {
        let v = l.view.read(cx);
        !v.ui_busy() && [(sketch, true), (shown, false)].iter().all(|(id, hidden)| v.display.sketches.iter().any(|s| s.feature == *id && s.hidden == *hidden))
    });
    let part_row = format!("part-row-{part}");
    let plane = |p| Some(Reference::Plane(p));
    let rows: [(&str, Option<Reference>); 6] = [
        // Upwards: a menu covers the rows below its own.
        ("feature:Front", plane(noshape_model::reference::DatumPlane::Front)),
        ("feature:Top", plane(noshape_model::reference::DatumPlane::Top)),
        ("feature:Origin", Some(Reference::Origin)),
        (part_row.as_str(), Some(Reference::Body(part.clone()))),
        ("feature:Sketch 2", None),
        // The hidden sketch: drawn for as long as its row is lit.
        ("feature:Sketch 1", None),
    ];
    // A sketch's curves: how many are drawn, how many of them thick as under the pointer.
    let curves = |v: &PartStudioView, cx: &gpui_kit::App, id: noshape_model::FeatureId| {
        let (scene, built) = (v.viewport.read(cx).scene(), v.built.as_ref().unwrap());
        let drawn: Vec<u32> = built.picks.ids_where(|t| t.kind == noshape_scene::builder::PickKind::SketchCurve && matches!(t.reference, Reference::SketchEntity { sketch, .. } if sketch == id)).collect();
        (drawn.len(), drawn.iter().filter(|i| scene.states.get(**i as usize).is_some_and(|s| s & noshape_render::state::HOVER != 0)).count())
    };
    let lit = |cx: &mut TestAppContext| -> Vec<&str> {
        cx.executor().advance_clock(std::time::Duration::from_millis(150));
        draw(cx, l.window);
        cx.update(|cx| {
            let v = l.view.read(cx);
            let hover = v.highlighted_hover(cx);
            // A part's row alone stays lit, its outline goes.
            let on = |r: &Option<Reference>| r.as_ref().is_some_and(|r| hover.contains(r) != matches!(r, Reference::Body(_)) && v.ui.menu_ref.as_ref() == Some(r));
            let sketch_on = |id| v.row_hover_filled(id, cx) || curves(v, cx, id).1 > 0;
            let mut got: Vec<&str> = rows.iter().filter(|(_, r)| on(r)).map(|(n, _)| *n).collect();
            got.extend([("feature:Sketch 2", shown), ("feature:Sketch 1", sketch)].iter().filter(|(_, id)| sketch_on(*id)).map(|(n, _)| *n));
            got
        })
    };
    let away = l.canvas(cx);
    let mut wrong = Vec::new();
    for (row, _) in &rows {
        // (An open menu can cover the next row, upwards as well.)
        l.keys(cx, "escape");
        l.right_click(cx, row);
        assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "{row}: its menu");
        l.event(cx, MouseMoveEvent { position: away, pressed_button: None, modifiers: NONE });
        let got = lit(cx);
        if got != [*row] {
            wrong.push(format!("{row}: lit with its menu open {got:?}"));
        }
        let Some(id) = [("feature:Sketch 2", shown), ("feature:Sketch 1", sketch)].iter().find(|(n, _)| n == row).map(|(_, id)| *id) else { continue };
        wait_until(cx, l.window, |cx| curves(l.view.read(cx), cx, id).0 > 0);
        let (filled, (drawn, thick)) = cx.update(|cx| (l.view.read(cx).row_hover_filled(id, cx), curves(l.view.read(cx), cx, id)));
        if !filled || drawn == 0 || thick != drawn {
            wrong.push(format!("{row}: its row filled {filled}, {thick} of its {drawn} lines thick"));
        }
    }
    // A second row right-clicked beside the open menu: its own menu opens, its row is filled, the view stays dark (live
    // hm1227-rowmenu-ps). Above the menu, and left of it.
    for (first, row, id) in [("feature:Front", "feature:Top", None), ("feature:Top", "feature:Sketch 1", Some(sketch))] {
        l.keys(cx, "escape");
        l.right_click(cx, first);
        let beside = l.at(cx, row) - point(px(25.), px(0.));
        l.press(cx, beside, MouseButton::Right, NONE, 1);
        for at in [None, Some(away)] {
            if let Some(position) = at {
                l.event(cx, MouseMoveEvent { position, pressed_button: None, modifiers: NONE });
            }
            lit(cx);
            let (open, filled, hover, thick) = cx.update(|cx| {
                let v = l.view.read(cx);
                let filled = match id {
                    Some(id) => v.row_hover_filled(id, cx),
                    None => rows.iter().any(|(n, r)| *n == row && r.is_some() && v.ui.menu_ref == *r),
                };
                (crate::os_menu::is_open(cx), filled, v.highlighted_hover(cx), id.map_or(0, |id| curves(v, cx, id).1))
            });
            if !open || !filled || !hover.is_empty() || thick > 0 {
                wrong.push(format!("{row} beside an open menu: open {open}, filled {filled}, {hover:?} and {thick} lines lit"));
            }
        }
    }
    l.keys(cx, "escape");
    for way in ["Escape", "a click beside it"] {
        match way {
            "Escape" => l.keys(cx, "escape"),
            _ => {
                l.right_click(cx, "feature:Top");
                l.press(cx, away, MouseButton::Left, NONE, 1);
            }
        }
        let left = lit(cx);
        let hover = cx.update(|cx| l.view.read(cx).highlighted_hover(cx));
        if !left.is_empty() || !hover.is_empty() || cx.update(|cx| crate::os_menu::is_open(cx)) {
            wrong.push(format!("the menu closed by {way}: {left:?} {hover:?} still lit"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Behind an open right-click menu nothing lights (live hm1227-menubehind: a feature's row, a part's row, a button), a
/// click there only closes the menu, and a right click on another row opens that row's menu.
#[gpui_kit::test]
fn nothing_lights_behind_an_open_right_click_menu(cx: &mut TestAppContext) {
    let l = studio(cx, "fl-menu-behind", 1.);
    let open = |cx: &mut TestAppContext| cx.update(|cx| crate::os_menu::is_open(cx) || l.view.read(cx).context_menu.is_some());
    let (second, part) = cx.update(|cx| {
        let v = l.view.read(cx);
        (v.studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().id, v.display.bodies[2].id.clone())
    });
    let part_row = format!("part-row-{part}");
    let lit = |cx: &mut TestAppContext| {
        let mut lit = Vec::new();
        for (what, row) in [("feature", "feature:Extrude 2"), ("part", part_row.as_str())] {
            let at = l.at(cx, row);
            l.event(cx, MouseMoveEvent { position: at, pressed_button: None, modifiers: NONE });
            draw(cx, l.window);
            // (A feature's row lights after its 100 ms.)
            cx.executor().advance_clock(std::time::Duration::from_millis(150));
            draw(cx, l.window);
            let on = cx.update(|cx| {
                let v = l.view.read(cx);
                if what == "part" { v.highlighted_hover(cx).contains(&Reference::Body(part.clone())) } else { v.ui.list_hover == Some(second) }
            });
            if on {
                lit.push(what);
            }
        }
        lit
    };
    let mut wrong = Vec::new();
    for menu in ["row", "graphics", "camera"] {
        let without = lit(cx);
        assert_eq!(without, ["feature", "part"], "{menu}: what lights without a menu");
        let show = |cx: &mut TestAppContext| match menu {
            "row" => l.right_click(cx, "feature:Extrude 1"),
            "camera" => l.click(cx, "camera-menu", NONE),
            _ => l.graphics_menu(cx),
        };
        show(cx);
        assert!(open(cx), "{menu}: its menu");
        let behind = lit(cx);
        if !behind.is_empty() || !open(cx) {
            wrong.push(format!("{menu}: {behind:?} lit behind the menu, open {}", open(cx)));
        }
        l.click(cx, "feature:Extrude 2", NONE);
        let selected = cx.update(|cx| l.view.read(cx).selected_features.len());
        if open(cx) || selected != 0 {
            wrong.push(format!("{menu}: after a click beside it open {}, {selected} rows selected", open(cx)));
        }
        // The next click is a click again, at the same place too.
        l.click(cx, "feature:Extrude 2", NONE);
        let selected = cx.update(|cx| l.view.read(cx).selected_features.contains(&second));
        if !selected {
            wrong.push(format!("{menu}: the click after the one that closed it selects nothing"));
        }
        l.click(cx, "feature:Extrude 2", NONE);
        show(cx);
        let first = l.menu(cx);
        // The wheel does nothing beside the menu; the middle button closes it and moves nothing (live hm1227-menubehind2).
        let at = l.canvas(cx) - point(px(100.), px(260.));
        let seen = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).viewport.read(cx).project(glam::DVec3::splat(0.01)).unwrap());
        // (Turning to where it already stands changes the last digits only.)
        let moved = |cx: &mut TestAppContext, before: glam::DVec2| seen(cx).distance(before) > 0.01;
        let before = seen(cx);
        let inside = cx.update(|cx| {
            let graphics = l.view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.clone());
            graphics.or_else(|| crate::os_menu::open_menu(cx)).is_some_and(|m| m.read(cx).contains(at, cx))
        });
        assert!(!inside, "{menu}: the drag starts beside its menu");
        l.event(cx, gpui_kit::ScrollWheelEvent { position: at, delta: gpui_kit::ScrollDelta::Lines(point(0., 3.)), modifiers: NONE, ..Default::default() });
        draw(cx, l.window);
        if !open(cx) || moved(cx, before) {
            wrong.push(format!("{menu}: the wheel beside it: open {}, moved {}", open(cx), moved(cx, before)));
        }
        l.event(cx, MouseDownEvent { button: MouseButton::Middle, position: at, modifiers: NONE, click_count: 1, first_mouse: false });
        draw(cx, l.window);
        for to in [point(at.x + px(30.), at.y), point(at.x + px(60.), at.y)] {
            l.event(cx, MouseMoveEvent { position: to, pressed_button: Some(MouseButton::Middle), modifiers: NONE });
            draw(cx, l.window);
        }
        l.event(cx, MouseUpEvent { button: MouseButton::Middle, position: point(at.x + px(60.), at.y), modifiers: NONE, click_count: 1 });
        draw(cx, l.window);
        if open(cx) || moved(cx, before) {
            wrong.push(format!("{menu}: a middle drag beside it: open {}, moved {}", open(cx), moved(cx, before)));
        }
        show(cx);
        l.right_click(cx, "feature:Plane 1");
        let (next, of) = (l.menu(cx), cx.update(|cx| l.view.read(cx).ui.list_menu));
        let plane = cx.update(|cx| l.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Plane 1").unwrap().id);
        if next.is_empty() || of != Some(plane) {
            wrong.push(format!("{menu}: a right click on another row: {} rows, then {}, of {of:?}", first.len(), next.len()));
        }
        l.keys(cx, "escape");
        assert!(!open(cx), "{menu}: Escape closes it");
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// The fields of Properties begin and end with their labels.
#[gpui::test]
fn in_the_new_look_properties_fields_are_as_wide_as_their_labels(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_properties_fields_are_as_wide_as_their_labels", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let l = studio(cx, "props-fields", 1.0);
    l.right_click(cx, "part:Part 1");
    let at = l.bounds(cx, "menu:Properties…").expect("Properties… in the menu").center();
    l.press(cx, at, MouseButton::Left, NONE, 1);
    draw(cx, l.window);
    let label = l.bounds(cx, "meta-label").expect("a label");
    let fields = noshape_ui_test_support::ruler::fields(cx, l.window, noshape_ui::typed_sides());
    let fields: Vec<_> = fields.iter().filter(|f| (f.frame.left() - label.left()).abs() < px(16.)).collect();
    assert!(fields.len() > 2, "{fields:?}");
    for f in &fields {
        assert_eq!(f.frame.left(), label.left(), "{f:?}, the label at {label:?}");
    }
    assert!(fields.iter().any(|f| f.frame.right() == label.right()), "{fields:?}, the label at {label:?}");
}

/// A right click in the graphics opens the menu just under the pointer, no row lit until the pointer moves onto one.
#[gpui::test]
fn in_the_new_look_the_graphics_menu_opens_with_no_row_lit(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_graphics_menu_opens_with_no_row_lit", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let l = studio(cx, "graphics-menu-lit", 1.0);
    l.graphics_menu(cx);
    let at = l.canvas(cx);
    let mut lit = |by: f32| {
        l.event(cx, MouseMoveEvent { position: at + gpui_kit::point(px(by), px(by)), pressed_button: None, modifiers: NONE });
        draw(cx, l.window);
        cx.update(|cx| {
            let menu = l.view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.clone()).expect("the menu");
            crate::os_menu::menu_state(&menu, cx).expect("its rows")["highlighted"].clone()
        })
    };
    assert_eq!(lit(0.), serde_json::Value::Null, "right after the click");
    assert_eq!(lit(12.), serde_json::json!(0), "the pointer on the first row");
}

/// The search of "Select default tolerances" lists what it finds over the fields, in Classic and in the new look
/// (live2 hm1230-tolpicker2).
#[gpui::test]
fn the_default_tolerances_search_lists_what_it_finds(cx: &mut TestAppContext) {
    noshape_ui_test_support::run_in_each_theme(module_path!(), "the_default_tolerances_search_lists_what_it_finds", crate::theme::set_dark);
    let l = studio(cx, "default-tolerances-search", 1.0);
    let open = |cx: &mut TestAppContext| {
        cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.open_default_tolerances_picker(w, cx))).unwrap();
        draw(cx, l.window);
    };
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.toggle_panel(crate::part_studio::config_panel::RightPanel::Inspection, w, cx))).unwrap();
    open(cx);
    let field = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).ui.insp.search.as_ref().expect("the search").0.clone());
    let search = |cx: &mut TestAppContext, typed: &str| {
        let field = field(cx);
        cx.update_window(l.window, |_, w, cx| field.update(cx, |s, cx| s.focus(w, cx))).unwrap();
        l.keys(cx, "secondary-a");
        gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input(typed);
        draw(cx, l.window);
    };
    // The text, and whether the keyboard is in the field.
    let typed = |cx: &mut TestAppContext| {
        let field = field(cx);
        cx.update_window(l.window, |_, w, cx| (field.read(cx).value().to_string(), gpui_kit::Focusable::focus_handle(field.read(cx), cx).is_focused(w))).unwrap()
    };
    let shown = |cx: &mut TestAppContext| (0..6).filter(|i| l.bounds(cx, &format!("dtol-results-{i}")).is_some()).count();
    let lit = |cx: &mut TestAppContext| (0..6).find(|i| l.bounds(cx, &format!("dtol-results-active-{i}")).is_some());
    let applied = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).studio(cx).and_then(|s| s.default_tolerances.clone())).unwrap_or_default();
    let picker = |cx: &mut TestAppContext| cx.update(|cx| l.view.read(cx).ui.insp.picker);

    search(cx, "iso");
    assert_eq!((shown(cx), lit(cx)), (4, Some(0)));
    l.keys(cx, "down");
    l.keys(cx, "down");
    l.keys(cx, "up");
    assert_eq!((lit(cx), typed(cx).1), (Some(1), true), "the keyboard stays in the field");
    assert_eq!(applied(cx), "ISO 2768-c", "a search applies nothing");
    l.keys(cx, "enter");
    assert_eq!(applied(cx), "ISO 2768-f");
    assert_eq!((shown(cx), typed(cx), picker(cx)), (0, ("iso".to_string(), false), true));

    search(cx, "zzz");
    assert_eq!(shown(cx), 0);
    for list in ["dtol-library", "dtol-type", "dtol-class"] {
        assert!(l.bounds(cx, list).is_some(), "{list}");
    }

    search(cx, "prec");
    assert_eq!(shown(cx), 1);
    l.click(cx, "dtol-results-0", NONE);
    assert_eq!(applied(cx), "Precision (.xxx default)");
    assert_eq!((shown(cx), typed(cx), picker(cx)), (0, ("prec".to_string(), false), true));

    search(cx, "2768-m");
    l.keys(cx, "escape");
    assert_eq!((shown(cx), typed(cx), picker(cx)), (0, ("2768-m".to_string(), false), true), "Escape closes the list alone");
    l.keys(cx, "escape");
    assert_eq!((picker(cx), applied(cx).as_str()), (false, "Precision (.xxx default)"));
    open(cx);
    assert_eq!(typed(cx).0, "", "it opens with an empty search");
}

/// The picker opens on the tab of the applied studio. Other documents takes this document's studio off and opens there
/// again, Default tolerances puts ISO 2768-c in a studio's place, and the field names another document's version
/// (live2 hm1230-tolvs2 to -tolvs4).
#[gpui::test]
fn the_default_tolerances_picker_opens_where_its_studio_is(cx: &mut TestAppContext) {
    use noshape_model::document::TabContent;
    noshape_ui_test_support::run_in_each_theme(module_path!(), "the_default_tolerances_picker_opens_where_its_studio_is", crate::theme::set_dark);
    let source = noshape_ui_test_support::test_dir("noshape-ui-shop-rules").join("shop rules.noshape");
    let mut ctx = noshape_ops::Ctx::new();
    let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
    call("document_create", serde_json::json!({ "path": source.to_str().unwrap() }));
    call("tab_create", serde_json::json!({ "kind": "variablestudio", "name": "Shop rules" }));
    call("history_create_version", serde_json::json!({ "name": "V1" }));
    drop(ctx);
    let (path, v1, snapshot) = noshape_ops::derived::named_version(source.to_str().unwrap(), "V1").unwrap();
    let rules = snapshot.tabs.iter().find(|t| t.name == "Shop rules").expect("Shop rules").id;
    let theirs = noshape_ops::derived::ExternalRef { path, microversion: v1.microversion, tab: rules.to_string() }.key();

    let l = studio(cx, "default-tolerances-tabs", 1.0);
    let model = cx.update(|cx| l.view.read(cx).doc.clone());
    let mut own = None;
    cx.update(|cx| model.update(cx, |d, cx| d.edit_document_not_undoable("Insert tab", cx, |doc| own = Some(doc.add_tab("Shop floor", TabContent::VariableStudio(Default::default()))))));
    let own = own.unwrap().to_string();
    let take = |cx: &mut TestAppContext, key: &str| {
        let key = key.to_string();
        cx.update(|cx| l.view.update(cx, |v, cx| v.edit_config("Select default tolerances", cx, |ps| ps.default_tolerances = Some(key))));
        draw(cx, l.window);
    };
    let reopen = |cx: &mut TestAppContext| {
        cx.update_window(l.window, |_, w, cx| {
            l.view.update(cx, |v, cx| {
                v.close_default_tolerances_picker(cx);
                v.open_default_tolerances_picker(w, cx);
            })
        })
        .unwrap();
        draw(cx, l.window);
    };
    let tab = |cx: &mut TestAppContext, i: u8| {
        cx.executor().advance_clock(std::time::Duration::from_millis(500));
        let at = l.bounds(cx, &format!("dtol-tab-{i}")).expect("the tab").center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        draw(cx, l.window);
    };
    let now = |cx: &mut TestAppContext| cx.update(|cx| (l.view.read(cx).ui.insp.picker_tab, l.view.read(cx).studio(cx).and_then(|s| s.default_tolerances.clone())));
    let grade = Some("ISO 2768-c".to_string());
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.toggle_panel(crate::part_studio::config_panel::RightPanel::Inspection, w, cx))).unwrap();

    reopen(cx);
    assert_eq!(now(cx), (2, grade.clone()), "opening applies the first grade");
    tab(cx, 0);
    assert_eq!(now(cx), (0, grade.clone()), "a look at the studios keeps it");
    reopen(cx);
    assert_eq!(now(cx), (2, grade.clone()));

    take(cx, &own);
    reopen(cx);
    assert_eq!(now(cx), (0, Some(own.clone())));
    assert!(l.bounds(cx, "insp-default-tol-version").is_none(), "this document's has no version");
    tab(cx, 1);
    assert_eq!(now(cx), (1, None), "this document's studio isn't there");
    reopen(cx);
    assert_eq!(now(cx), (1, None), "it opens there again and applies nothing");

    take(cx, &theirs);
    wait_until(cx, l.window, |cx| l.view.read(cx).ui.insp.studio_version.as_ref().is_some_and(|(_, v)| v.as_deref() == Some("V1")));
    draw(cx, l.window);
    let (name, version) = (l.bounds(cx, "insp-default-tol-name").unwrap(), l.bounds(cx, "insp-default-tol-version").expect("its version"));
    assert!(version.size.width > px(0.) && version.right() <= name.right(), "{version:?} in {name:?}");
    reopen(cx);
    assert_eq!(now(cx), (1, Some(theirs.clone())));
    tab(cx, 0);
    assert_eq!(now(cx), (0, Some(theirs)), "another document's stays");
    tab(cx, 2);
    assert_eq!(now(cx), (2, grade), "a grade takes its place");
    assert!(l.bounds(cx, "insp-default-tol-version").is_none());
}

/// "Edit default tolerances" gives a Variable Studio its rules: Save waits until every type has one, the panel lists
/// them, and Escape changes nothing (live2 12-30 tolvs5 to tolvs11).
#[gpui::test]
fn a_variable_studios_default_tolerances_are_edited(cx: &mut TestAppContext) {
    use noshape_model::document::TabContent;
    use noshape_model::tolerance_rules::{Deviation, Rule, RuleType, Sizes};
    noshape_ui_test_support::run_in_each_theme(module_path!(), "a_variable_studios_default_tolerances_are_edited", crate::theme::set_dark);
    let l = studio(cx, "default-tolerances-edit", 1.0);
    let model = cx.update(|cx| l.view.read(cx).doc.clone());
    let mut tab = None;
    cx.update(|cx| model.update(cx, |d, cx| d.edit_document_not_undoable("Insert tab", cx, |doc| tab = Some(doc.add_tab("Shop floor", TabContent::VariableStudio(Default::default()))))));
    let tab = tab.unwrap();
    let click = |cx: &mut TestAppContext, sel: &str| {
        cx.executor().advance_clock(std::time::Duration::from_millis(500));
        let at = l.bounds(cx, sel).unwrap_or_else(|| panic!("no {sel}")).center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        draw(cx, l.window);
    };
    let rules = |cx: &mut TestAppContext| cx.update(|cx| match &model.read(cx).session.doc.tab(tab).unwrap().content {
        TabContent::VariableStudio(vs) => vs.tolerances.clone(),
        _ => unreachable!(),
    });
    let add = |cx: &mut TestAppContext, kind: RuleType| {
        cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.add_tolerance_type(kind, w, cx))).unwrap();
        draw(cx, l.window);
    };
    cx.update_window(l.window, |_, w, cx| {
        l.view.update(cx, |v, cx| {
            v.toggle_panel(crate::part_studio::config_panel::RightPanel::Inspection, w, cx);
            v.edit_config("Select default tolerances", cx, |ps| ps.default_tolerances = Some(tab.to_string()));
        })
    })
    .unwrap();
    assert!(l.bounds(cx, "dtol-none").is_some(), "a studio without rules says so");

    click(cx, "dtol-edit");
    assert!(l.bounds(cx, "dtol-empty").is_some());
    let (editor, window) = (l.bounds(cx, "dtol-editor").unwrap(), cx.update_window(l.window, |_, w, _| w.viewport_size()).unwrap());
    assert!(editor.left() >= px(0.) && editor.right() <= window.width && editor.bottom() <= window.height, "whole beside a wide panel: {editor:?} in {window:?}");
    assert!(l.bounds(cx, "dtol-rules").unwrap().right() < editor.right(), "its list doesn't reach past it");
    click(cx, "dtol-save");
    assert!(l.bounds(cx, "dtol-editor").is_some(), "nothing to save");
    add(cx, RuleType::Linear);
    click(cx, "dtol-save");
    assert!(l.bounds(cx, "dtol-note-0").is_some(), "no rule chosen yet");
    assert!(rules(cx).is_empty());

    click(cx, "dtol-kind-0-0");
    let fill = |cx: &mut TestAppContext, field: &str, text: &str| {
        let at = l.bounds(cx, field).unwrap_or_else(|| panic!("no {field}")).center();
        l.press(cx, at, MouseButton::Left, NONE, 1);
        l.keys(cx, "secondary-a");
        gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input(text);
        l.keys(cx, "enter");
        draw(cx, l.window);
    };
    let close = |d: Deviation, upper: f64, lower: f64| (d.upper - upper).abs() < 1e-12 && (d.lower - lower).abs() < 1e-12;
    assert!(l.bounds(cx, "dtol-kind-0-0").is_none(), "a rule is chosen once");
    assert!(l.bounds(cx, "value Lower tolerance: 0 mm").is_none(), "the lower one follows the upper");
    fill(cx, "value Upper tolerance: 0 mm", "0.3");
    click(cx, "dtol-both-0-0");
    assert!(l.bounds(cx, "value Lower tolerance: -0.3 mm").is_some(), "on its own it starts from the upper one's");
    click(cx, "dtol-both-0-0");
    assert!(l.bounds(cx, "value Lower tolerance: -0.3 mm").is_none());
    click(cx, "dtol-save");
    assert!(l.bounds(cx, "dtol-editor").is_none(), "saved and closed");
    assert!(l.bounds(cx, "dtol-none").is_none(), "the panel lists the rule");
    let saved = rules(cx);
    assert!(matches!(&saved[..], [r] if r.kind == RuleType::Linear && matches!(r.rule, Rule::Constant(d) if close(d, 3e-4, -3e-4))), "{saved:?}");

    click(cx, "dtol-edit");
    assert!(l.bounds(cx, "value Upper tolerance: 0.3 mm").is_some(), "it opens filled");
    add(cx, RuleType::FilletRadius);
    click(cx, "dtol-kind-1-2");
    cx.update_window(l.window, |_, w, cx| l.view.update(cx, |v, cx| v.add_range(1, Sizes::Over(0.), w, cx))).unwrap();
    draw(cx, l.window);
    assert!(l.bounds(cx, "dtol-range-1-2").is_some(), "a third range");
    click(cx, "dtol-fold-1");
    assert!(l.bounds(cx, "dtol-range-1-2").is_none(), "its title folds it");
    l.keys(cx, "escape");
    assert!(l.bounds(cx, "dtol-editor").is_none());
    assert_eq!(rules(cx), saved, "Escape changes nothing");

    click(cx, "dtol-edit");
    add(cx, RuleType::CustomLinear);
    assert!(l.bounds(cx, "dtol-class-1").is_some(), "a new class asks for its name");
    let (list, update) = (l.bounds(cx, "dtol-rules").unwrap(), l.bounds(cx, "dtol-class-update-1").unwrap());
    assert!(update.top() >= list.top() && update.bottom() <= list.bottom(), "a new type is in sight: {update:?} in {list:?}");
    gpui_kit::VisualTestContext::from_window(l.window, cx).simulate_input("Press fit");
    draw(cx, l.window);
    click(cx, "dtol-class-update-1");
    assert!(l.bounds(cx, "dtol-class-1").is_none());
    add(cx, RuleType::Angular);
    let tops = [0, 2, 1].map(|id| l.bounds(cx, &format!("dtol-rule-{id}")).unwrap_or_else(|| panic!("no rule {id}")).top());
    assert!(tops.is_sorted(), "the menu's order, not the order they were added in: {tops:?}");
    click(cx, "dtol-remove-2");
    assert!(l.bounds(cx, "dtol-rule-2").is_none(), "its × takes a type out");
    let (list, kind) = (l.bounds(cx, "dtol-rules").unwrap(), l.bounds(cx, "dtol-kind-1-0").unwrap());
    assert!(kind.top() >= list.top() && kind.bottom() <= list.bottom(), "the class left is in sight: {kind:?} in {list:?}");
    click(cx, "dtol-kind-1-0");
    assert!(l.bounds(cx, "dtol-kind-1-0").is_none(), "the class has its rule");
    click(cx, "dtol-save");
    assert!(l.bounds(cx, "dtol-editor").is_none(), "saved and closed");
    let titles: Vec<String> = rules(cx).iter().map(|r| r.title().into_owned()).collect();
    assert_eq!(titles, ["Linear tolerances", "Press fit"]);
}

/// The "?" at the foot of a panel opens our own guide at the panel's section, once per click.
#[gpui::test]
fn a_panels_question_mark_opens_the_guide_at_its_section(cx: &mut TestAppContext) {
    use crate::part_studio::config_panel::RightPanel;
    static OPENED: parking_lot::Mutex<Vec<String>> = parking_lot::Mutex::new(Vec::new());
    // Its own process: the guide's opener is set once in each.
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_panels_question_mark_opens_the_guide_at_its_section", crate::theme::set_dark).is_some() {
        return;
    }
    noshape_app_core::help::set_opener(|section, _| OPENED.lock().push(section.to_string()));
    let l = studio(cx, "help-marks", 1.0);
    let panels = [
        (RightPanel::Appearance, "Appearance"),
        (RightPanel::Variables, "Variable tables"),
        (RightPanel::Configurations, "Configurations"),
        (RightPanel::CustomTables, "Custom tables"),
        (RightPanel::Inspection, "Inspection data"),
        (RightPanel::CutList, "Cut list"),
    ];
    for (panel, section) in panels {
        assert!(noshape_ops::about::guide_section(section).is_some(), "the guide has no {section}");
        l.view.update(cx, |v, cx| {
            v.right_panel = Some(panel);
            cx.notify();
        });
        let sign = l.bounds(cx, &format!("help-{section}")).unwrap_or_else(|| panic!("{section}: no ?"));
        l.press(cx, sign.center(), MouseButton::Left, NONE, 1);
        assert_eq!(std::mem::take(&mut *OPENED.lock()), [section]);
    }
}
