//! Plays live's sketch takes (tests/ui-parity) in a test window, without the app: a sketch on a default plane or a part's
//! face, seen through live's recorded camera, with live's pointer path and rests on the replay's clock. It stops
//! at the first step it can't play. tools/ui-parity/play.py runs it and compares with live by run.py's rules; what
//! differs there is replayed in the app before it counts.

use super::*;
use gpui_kit::{Pixels, px};
use noshape_model::params::{ParamKind, ParamValue};
use serde_json::{Value, json};

/// The ms between a walked pointer's moves (the app's ui_script.rs, LIVE_MOVE_MS).
const MOVE_MS: u64 = 34;

/// A place in the sketch in mm, or a pixel.
type Place = (f64, f64);

struct Player {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
    /// The pointer, in live's window pixels.
    pointer: Option<(f64, f64)>,
    /// From live's window pixels to the test window's.
    shift: (f64, f64),
    /// Live's window width.
    width: Option<f64>,
    /// The longest step of an approach (recorder 12-08.10 on), else three moves.
    walk: Option<f64>,
    round: bool,
    held: Option<(f64, f64)>,
    /// The open feature dialog's field the keys go to.
    field: Option<&'static str>,
    /// The feature whose menu is open.
    menu: Option<noshape_model::reference::FeatureId>,
    /// In a timed drag, the app stands still from this many ms after the press, for so long.
    stall: Option<(u64, u64)>,
    /// This step's script did in live what was done here too.
    acted: bool,
}

fn pair(v: &Value) -> Option<(f64, f64)> {
    Some((v.get(0)?.as_f64()?, v.get(1)?.as_f64()?))
}

fn vec3(v: &Value) -> Option<glam::DVec3> {
    Some(glam::DVec3::new(v.get(0)?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?))
}

impl Player {
    fn at(&self, p: (f64, f64)) -> Point<Pixels> {
        gpui_kit::point(px((p.0 + self.shift.0) as f32), px((p.1 + self.shift.1) as f32))
    }

    fn send(&self, cx: &mut TestAppContext, ev: gpui_kit::PlatformInput) {
        cx.update_window(self.window, |_, w, cx| {
            w.dispatch_event(ev, cx);
        })
        .unwrap();
        self.settle(cx);
    }

    /// The keys held from here on, as a press or release of Shift, Ctrl or Alt says.
    fn modifiers(&self, cx: &mut TestAppContext, modifiers: Modifiers) {
        self.send(cx, gpui_kit::PlatformInput::ModifiersChanged(gpui_kit::ModifiersChangedEvent { modifiers, capslock: Default::default() }));
    }

    /// A frame, and with graphics what the pointer is over, as picked in it.
    fn settle(&self, cx: &mut TestAppContext) {
        draw(cx, self.window);
        if !RENDERING.get() {
            return;
        }
        let t = std::time::Instant::now();
        loop {
            cx.update(|cx| self.view.read(cx).gpu.deliver_frames());
            draw(cx, self.window);
            let waits = cx.update(|cx| {
                let vp = self.view.read(cx).viewport.read(cx);
                vp.frame_pending() || vp.pick_pending() || vp.hover_pending() || !vp.hover_settled() || vp.hover_refresh_pending()
            });
            if !waits || t.elapsed().as_secs() > 20 {
                break;
            }
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn wait(&self, cx: &mut TestAppContext, ms: u64) {
        let mut left = ms;
        while left > 0 {
            let d = left.min(50);
            noshape_scene::sketch_mode::advance_replay_clock(d);
            cx.executor().advance_clock(std::time::Duration::from_millis(d));
            left -= d;
        }
        self.settle(cx);
    }

    /// A timed drag as live's runner sent it: the press, its moves and its release at their recorded times, then the click
    /// after it (`"then_click"`), the pointer coming in between.
    fn burst(&mut self, cx: &mut TestAppContext, s: &Value, live: &Value, a: (f64, f64), b: (f64, f64), m: Modifiers) -> Result<(), String> {
        let sent: Vec<(&str, u64)> = live["burst"].as_array().into_iter().flatten().filter_map(|e| Some((e[0].as_str()?, e[1].as_f64()? as u64))).collect();
        let click = live["clickPx"].as_array().and_then(|p| Some((p.first()?.as_f64()?, p.get(1)?.as_f64()?)));
        if sent.is_empty() || (s["then_click"].is_object() && click.is_none()) {
            return Err("a timed drag without its times".into());
        }
        self.glide(cx, a, a, Some(3), &[20.0, 20.0], m);
        self.wait(cx, s["pre_ms"].as_u64().unwrap_or(400));
        let press = sent.iter().find(|e| e.0 == "Pressed").map_or(0, |e| e.1);
        let mut now = sent[0].1;
        let (mut from, mut to) = (a, b);
        for (i, &(what, made)) in sent.iter().enumerate() {
            // (What comes while the app stalls is handled when it goes on, with the times it was made at.)
            let at = match self.stall {
                Some((start, ms)) if (press + start..press + start + ms).contains(&made) => press + start + ms,
                _ => made,
            };
            self.wait(cx, at.saturating_sub(now));
            now = now.max(at);
            if self.stall.is_some() {
                match what {
                    "Moved" => gpui_kit::note_mouse_move_time(made as u32),
                    _ => gpui_kit::note_mouse_button_time(gpui_kit::MouseButton::Left, what == "Pressed", made as u32),
                }
            }
            let here = self.pointer.unwrap_or(a);
            match what {
                "Pressed" => {
                    self.button(cx, here, gpui_kit::MouseButton::Left, true, 1, m);
                    self.held = Some(here);
                }
                "Released" => {
                    self.button(cx, here, gpui_kit::MouseButton::Left, false, 1, m);
                    self.held = None;
                    (from, to) = (here, click.unwrap_or(here));
                }
                _ => {
                    let left = sent[i..].iter().take_while(|e| e.0 == "Moved").count();
                    let done = sent[..i].iter().rev().take_while(|e| e.0 == "Moved").count();
                    let f = (done + 1) as f64 / (done + left) as f64;
                    let p = ((from.0 + (to.0 - from.0) * f).floor(), (from.1 + (to.1 - from.1) * f).floor());
                    self.glide(cx, p, p, Some(1), &[], m);
                }
            }
        }
        self.wait(cx, 100);
        Ok(())
    }

    /// Live's camera, its canvas centre on ours.
    fn look(&mut self, cx: &mut TestAppContext, c: &Value) -> Option<()> {
        let (dir, up, target) = (vec3(&c["direction"])?, vec3(&c["up"])?, vec3(&c["target_mm"])?);
        let (k, w, h) = (c["mmPerPixel"].as_f64()?, c["width_mm"].as_f64()?, c["height_mm"].as_f64()?);
        // (Live's canvas reaches the window's right edge: an older take's starts after a panel, at 627 px, not 246.)
        let left = self.width.map_or(246.0, |all| all - (w / k).round());
        let live = (left + (w / k).round() / 2.0, 76.0 + (h / k).round() / 2.0);
        let view = self.view.clone();
        self.shift = cx
            .update_window(self.window, |_, _, cx| {
                view.update(cx, |v, cx| {
                    v.viewport.update(cx, |vp, cx| {
                        let (size, o) = (vp.size(), vp.origin());
                        let centre = (f64::from(f32::from(o.x)) + size.x / 2.0, f64::from(f32::from(o.y)) + size.y / 2.0);
                        let shift = ((centre.0 - live.0).floor(), (centre.1 - live.1).floor());
                        // Live's centre between our pixels: the target moves by the rest.
                        let off = (centre.0 - live.0 - shift.0, centre.1 - live.1 - shift.1);
                        let cam = &mut vp.camera;
                        cam.projection = noshape_render::camera::Projection::Orthographic;
                        cam.rotation = noshape_render::Camera::look_rotation(dir, up);
                        cam.distance = k * 1e-3 * size.y / 2.0 / (cam.fov_y * 0.5).tan();
                        let right = dir.cross(up).normalize();
                        cam.target = target * 1e-3 + (right * off.0 - up * off.1) * k * 1e-3;
                        vp.request_frame(cx);
                        shift
                    })
                })
            })
            .unwrap();
        draw(cx, self.window);
        Some(())
    }

    /// Where live's pointer went for this step: the whole pixel and the exact one it aimed at.
    fn target(&self, cx: &mut TestAppContext, on: &Value, live: &Value) -> Option<((f64, f64), (f64, f64))> {
        let floor = |p: (f64, f64)| (p.0.floor(), p.1.floor());
        let spot = |place: &dyn Fn(&PartStudioView) -> Option<glam::DVec3>| {
            cx.update(|cx| {
                let v = self.view.read(cx);
                let vp = v.viewport.read(cx);
                let (q, o) = (vp.project(place(v)?)?, vp.origin());
                Some((q.x + f64::from(f32::from(o.x)) - self.shift.0, q.y + f64::from(f32::from(o.y)) - self.shift.1))
            })
        };
        // An older take of a point in space wrote its pixel rounded; the pointer went to the whole one below.
        let rounded = |p: &(f64, f64)| p.0.fract() == 0.0 && p.1.fract() == 0.0;
        if let Some((at, w)) = pair(&live["at"]).filter(|p| live["atExact"].is_null() && rounded(p)).zip(["world", "edge", "face", "vertex"].iter().find_map(|k| vec3(&on[*k])).filter(|_| on["dpx"].is_null()))
            && let Some(q) = spot(&|_| Some(w * 1e-3)).filter(|q| (q.0 - at.0).abs() < 0.6 && (q.1 - at.1).abs() < 0.6)
        {
            return Some((floor(q), q));
        }
        if let Some(p) = pair(&live["atExact"]).or_else(|| pair(&live["at"])) {
            return Some((floor(p), p));
        }
        if let Some(p) = pair(&on["px"]) {
            return Some((floor(p), p));
        }
        let p = pair(&on["sketch_point"])?;
        let q = spot(&|v| Some(v.sketch.as_ref()?.frame.to_world(DVec2::new(p.0, p.1) * 1e-3)))?;
        let d = pair(&on["dpx"]).unwrap_or_default();
        let q = (q.0 + d.0, q.1 + d.1);
        let at = if self.round { (q.0.round(), q.1.round()) } else { floor(q) };
        Some((at, if self.round { at } else { q }))
    }

    fn glide(&mut self, cx: &mut TestAppContext, at: (f64, f64), to: (f64, f64), moves: Option<usize>, gaps: &[f64], modifiers: Modifiers) {
        let from = self.pointer.unwrap_or(at);
        let n = moves.unwrap_or_else(|| self.walk.map_or(3, |s| (((to.0 - from.0).hypot(to.1 - from.1) / s).ceil() as usize).max(3)));
        let pressed_button = self.held.map(|_| gpui_kit::MouseButton::Left);
        for k in 1..=n {
            let f = k as f64 / n as f64;
            let p = if k < n { ((from.0 + (to.0 - from.0) * f).floor(), (from.1 + (to.1 - from.1) * f).floor()) } else { at };
            noshape_app_core::ui_script::set_exact_pointer((k == n).then(|| self.at(to)));
            self.send(cx, gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position: self.at(p), pressed_button, modifiers }));
            if k < n {
                self.wait(cx, gaps.get(k - 1).map_or(MOVE_MS, |g| g.round().max(0.0) as u64));
            }
        }
        self.pointer = Some(to);
    }

    fn button(&self, cx: &mut TestAppContext, p: (f64, f64), button: gpui_kit::MouseButton, down: bool, n: usize, modifiers: Modifiers) {
        let position = self.at(p);
        if down && std::env::var_os("NOSHAPE_SNAP_TRACE").is_some() {
            println!("press {p:?} {}", self.tiles_near(cx, position));
        }
        self.send(
            cx,
            if down {
                gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: n, first_mouse: false })
            } else {
                gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: n })
            },
        );
    }

    /// The constraint tiles within 45 px of a press, by kind, and the one the press would take.
    fn tiles_near(&self, cx: &mut TestAppContext, position: Point<Pixels>) -> String {
        self.view.read_with(cx, |v, cx| {
            let d = v.ui_pick_dump(position, cx);
            let n = |x: &Value| x.as_f64().unwrap_or_default();
            let data = v.sketch_data(cx);
            let kind = |c: &Value| data.as_ref().and_then(|s| s.sketch.constraint(noshape_sketch::ConstraintId(c.as_u64()? as u32))).map_or(String::new(), |k| format!("{:?}", k.kind));
            let near = d["glyphs"].as_array().into_iter().flatten().filter(|g| (n(&g[2]) + 10.0 - n(&d["at"][0])).hypot(n(&g[3]) + 10.0 - n(&d["at"][1])) < 45.0);
            let near: Vec<String> = near.map(|g| format!("{} {} of {} at {:.0},{:.0}", g[0], kind(&g[0]), g[1], n(&g[2]) - n(&d["at"][0]), n(&g[3]) - n(&d["at"][1]))).collect();
            format!("on {} margin {} lit {} hover {} pick {} at {} over {} tiles {near:?}", d["glyphOn"], d["glyphMargin"], d["litConstraint"], d["sketchHover"], d["sketchPick"], d["sketchPoint"], d["hover"])
        })
    }

    fn state(&self, cx: &mut TestAppContext) -> Value {
        cx.update_window(self.window, |_, w, cx| {
            let s = self.view.read(cx).ui_state(w, cx);
            json!({ "sketch": s["sketch"], "selection": s["selection"], "focus": s["focus"] })
        })
        .unwrap()
    }

    /// What each of the sketch's constraints ties, in the words live's `constraintRefs` come down to: the Origin, the
    /// model's, a curve's end or centre, or an item (a curve or a point of its own).
    fn ties(&self, cx: &mut TestAppContext) -> Value {
        use noshape_sketch::{ConstraintKind as K, EntityKind};
        let Some(data) = self.view.read_with(cx, |v, cx| v.sketch_data(cx)) else { return Value::Null };
        let sk = &data.sketch;
        let part = |id: noshape_sketch::EntityId| {
            let end_of = |e: &noshape_sketch::Entity| e.endpoints().is_some_and(|(a, b)| a == id || b == id);
            match sk.entity(id) {
                _ if crate::sketch_mode::is_origin(sk, id) => "origin",
                Some(e) if e.external => "model",
                Some(e) if e.kind() == EntityKind::Point && sk.entities().any(end_of) => "end",
                Some(e) if e.kind() == EntityKind::Point && sk.entities().any(|c| c.point_refs().contains(&id)) => "centre",
                _ => "item",
            }
        };
        let ties = sk.constraints().filter_map(|c| {
            let name = match c.kind {
                K::Coincident { .. } => "COINCIDENT",
                K::Horizontal { .. } => "HORIZONTAL",
                K::Vertical { .. } => "VERTICAL",
                K::Midpoint { .. } => "MIDPOINT",
                K::Tangent { .. } => "TANGENT",
                K::Perpendicular { .. } => "PERPENDICULAR",
                K::Parallel { .. } => "PARALLEL",
                _ => return None,
            };
            let mut parts: Vec<&str> = c.kind.entities().iter().map(|e| part(*e)).collect();
            parts.sort_unstable();
            Some(json!([name, parts]))
        });
        ties.collect()
    }

    /// What live2's scripts for the slot takes do with the mouse and keys, at the places live found for them; false for a
    /// script that isn't one of these.
    fn scripted(&mut self, cx: &mut TestAppContext, s: &Value, live: &Value) -> Result<bool, String> {
        let js = &live["js"];
        let at = |k: &str| pair(&js[k]).ok_or(format!("a script without its {k}"));
        match s["file"].as_str().and_then(|f| f.rsplit('/').next()).unwrap_or_default() {
            "pindrag.js" | "pindrag2.js" => {
                let shift = Modifiers { shift: s["file"].as_str().is_some_and(|f| f.ends_with("2.js")), ..Default::default() };
                self.drag_by(cx, shift, at("from")?, &[((-26.0, -30.0), 14, 150), ((-31.458, 14.755), 16, 500)])?;
            }
            "dragend.js" => {
                let round = (0..=32).map(|k| -70.0 - 4.0 * f64::from(k)).map(|d| (d, 90)).chain([(-201.4, 500)]);
                let stops: Vec<_> = round.map(|(d, rest)| ((-1.6 + 16.6 * f64::to_radians(d).cos(), 16.6 * f64::to_radians(d).sin()), 3, rest)).collect();
                self.drag_by(cx, Modifiers { shift: true, ..Default::default() }, at("from")?, &stops)?;
            }
            "pinpick_a.js" | "pinpick_b.js" => self.click_sketch(cx, at("at")?)?,
            "pindim.js" => {
                let (a, b) = (at("a")?, at("b")?);
                keys(cx, self.window, &["d"]);
                self.wait(cx, 700);
                for p in [a, b, ((a.0 + b.0) / 2.0, a.1.max(b.1) + 4.0)] {
                    self.click_sketch(cx, p)?;
                    self.wait(cx, 600);
                }
            }
            "extendon.js" => self.step(cx, &json!({ "do": "click", "on": { "tool": "Extend" } }), &Value::Null)?,
            "pinplace.js" => {
                let (a, b) = (at("a")?, at("b")?);
                self.click_sketch(cx, ((a.0 + b.0) / 2.0, a.1.max(b.1) + 4.0))?;
            }
            "dimopen.js" if js["error"].is_null() => {
                let live_value = js["value"].as_f64().ok_or("a script without its value")?;
                let data = self.view.read_with(cx, |v, cx| v.sketch_data(cx)).ok_or("no sketch")?;
                let shown = |c: &&noshape_sketch::Constraint| c.value().is_some_and(|v| (v.abs() * c.kind.display_scale() - live_value.abs()).abs() < 1e-5);
                let id = data.sketch.constraints().filter(shown).last().ok_or(format!("no dimension of {live_value}"))?.id;
                if live["state"]["focus"]["tag"] == "input" {
                    self.open_value(cx, id)?;
                } else {
                    self.click_value(cx, id, if s["act"] == "click" { 1 } else { 2 })?;
                }
                self.wait(cx, 900);
            }
            // (A double-click opens the distance, Escape closes it, one click then selects it.)
            "ofslabclk.js" if js["error"].is_null() => {
                let data = self.view.read_with(cx, |v, cx| v.sketch_data(cx)).ok_or("no sketch")?;
                let distance = |c: &&noshape_sketch::Constraint| matches!(c.kind, noshape_sketch::ConstraintKind::Distance { .. });
                let id = data.sketch.constraints().filter(distance).last().ok_or("no Offset distance")?.id;
                self.click_value(cx, id, 2)?;
                self.wait(cx, 700);
                keys(cx, self.window, &["escape"]);
                self.wait(cx, 700);
                self.click_value(cx, id, 1)?;
                self.wait(cx, 500);
            }
            "ofsarrow.js" => {
                let at = at("hit")?;
                self.glide(cx, (at.0.floor(), at.1.floor()), at, Some(3), &[16.0; 3], Modifiers::default());
                self.wait(cx, 180);
                self.button(cx, at, gpui_kit::MouseButton::Left, true, 1, Modifiers::default());
                self.button(cx, at, gpui_kit::MouseButton::Left, false, 1, Modifiers::default());
                self.wait(cx, 700);
            }
            "ofsarrow_s3.js" | "ofsarrow_s3p9.js" => self.drag_offset_arrow(cx, at("hit")?, js)?,
            "slotundo.js" => {
                for _ in 0..js["undos"].as_u64().unwrap_or_default() {
                    keys(cx, self.window, &["secondary-z"]);
                    self.wait(cx, 1200);
                }
            }
            "dimpick.js" => {
                let (a, b) = (at("A")?, at("B")?);
                if js["tries"].as_array().is_none_or(|t| t.len() != 1) {
                    return Err("a dimension picked in more than one try".into());
                }
                keys(cx, self.window, &["d"]);
                self.wait(cx, 700);
                for p in [a, b, ((a.0 + b.0) / 2.0, b.1 + 2.6)] {
                    self.click_sketch(cx, p)?;
                    self.wait(cx, 700);
                }
                keys(cx, self.window, &["1", ".", "2", "enter"]);
                self.wait(cx, 1200);
                keys(cx, self.window, &["escape"]);
                self.wait(cx, 400);
                keys(cx, self.window, &["escape"]);
                self.wait(cx, 600);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Double-clicks a dimension's text; the take stops where that doesn't open this value.
    fn open_value(&mut self, cx: &mut TestAppContext, id: noshape_sketch::ConstraintId) -> Result<(), String> {
        self.click_value(cx, id, 2)?;
        draw(cx, self.window);
        let opened = self.view.read_with(cx, |v, _| v.dim_input.as_ref().map(|d| d.0));
        if opened != Some(id) {
            return Err(format!("the double-click on {id:?} opened {opened:?}"));
        }
        Ok(())
    }

    /// Where a dimension's text stands in ours.
    fn value_pixel(&self, cx: &mut TestAppContext, id: noshape_sketch::ConstraintId) -> Result<(f64, f64), String> {
        cx.update(|cx| {
            let v = self.view.read(cx);
            let (x, y) = v.dimension_text_at(id, cx).ok_or("a dimension that isn't shown")?;
            let o = v.viewport.read(cx).origin();
            Ok((f64::from(x + f32::from(o.x)) - self.shift.0, f64::from(y + f32::from(o.y)) - self.shift.1))
        })
    }

    /// Clicks a dimension's text, wherever it stands in ours.
    fn click_value(&mut self, cx: &mut TestAppContext, id: noshape_sketch::ConstraintId, clicks: usize) -> Result<(), String> {
        let (x, y) = self.value_pixel(cx, id)?;
        let at = (x.floor(), y.floor());
        self.glide(cx, (at.0 - 12.0, at.1 - 12.0), (x - 12.0, y - 12.0), Some(4), &[16.0; 4], Modifiers::default());
        self.wait(cx, 200);
        self.glide(cx, at, (x, y), Some(3), &[16.0; 3], Modifiers::default());
        self.wait(cx, 450);
        for n in 1..=clicks {
            for down in [true, false] {
                self.button(cx, at, gpui_kit::MouseButton::Left, down, n, Modifiers::default());
            }
        }
        Ok(())
    }

    /// The whole and the exact pixel of a place in the open sketch, in mm.
    fn sketch_pixel(&self, cx: &mut TestAppContext, p: Place) -> Result<(Place, Place), String> {
        self.target(cx, &json!({ "sketch_point": [p.0, p.1] }), &Value::Null).ok_or(format!("no pixel for {p:?}"))
    }

    fn click_sketch(&mut self, cx: &mut TestAppContext, p: (f64, f64)) -> Result<(), String> {
        let (at, to) = self.sketch_pixel(cx, p)?;
        self.glide(cx, at, to, Some(6), &[16.0; 6], Modifiers::default());
        self.wait(cx, 650);
        for down in [true, false] {
            self.button(cx, at, gpui_kit::MouseButton::Left, down, 1, Modifiers::default());
        }
        self.wait(cx, 100);
        Ok(())
    }

    /// Drags the Offset's arrow along itself as many pixels as live did, one or two at a time.
    fn drag_offset_arrow(&mut self, cx: &mut TestAppContext, hit: (f64, f64), js: &Value) -> Result<(), String> {
        let arrow = &js["held"]["m"][0];
        let dir = pair(&arrow["dir"]).ok_or("an arrow without its direction")?;
        let reached = arrow["offset"].as_f64().ok_or("an arrow without its offset")?;
        let first = js["tr"].as_array().into_iter().flatten().find_map(|t| t[1].as_f64()).ok_or("a drag that read no offset")?;
        let px = js["k"].as_f64().ok_or("a drag without its length")? * (reached - first).signum() / dir.0.hypot(dir.1);
        let end = (hit.0 + dir.0 * px, hit.1 - dir.1 * px);
        self.glide(cx, (hit.0.floor(), hit.1.floor()), hit, Some(3), &[16.0; 3], Modifiers::default());
        self.wait(cx, 180);
        self.button(cx, hit, gpui_kit::MouseButton::Left, true, 1, Modifiers::default());
        self.held = Some(hit);
        self.wait(cx, 200);
        let moves = js["tr"].as_array().map_or(1, Vec::len).max(6);
        self.glide(cx, (end.0.floor(), end.1.floor()), end, Some(moves), &vec![60.0; moves], Modifiers::default());
        self.button(cx, end, gpui_kit::MouseButton::Left, false, 1, Modifiers::default());
        self.held = None;
        self.wait(cx, 900);
        Ok(())
    }

    /// Drags a point (with Shift held it takes no snap) by the stops: where to, in how many moves, and the rest there in ms.
    fn drag_by(&mut self, cx: &mut TestAppContext, held: Modifiers, from: (f64, f64), stops: &[((f64, f64), usize, u64)]) -> Result<(), String> {
        let (mut at, to) = self.sketch_pixel(cx, from)?;
        self.glide(cx, at, to, Some(6), &[16.0; 6], Modifiers::default());
        self.wait(cx, 600);
        self.button(cx, at, gpui_kit::MouseButton::Left, true, 1, Modifiers::default());
        self.held = Some(at);
        self.wait(cx, 200);
        self.modifiers(cx, held);
        for (p, moves, rest) in stops {
            let (end, to) = self.sketch_pixel(cx, *p)?;
            self.glide(cx, end, to, Some(*moves), &vec![16.0; *moves], held);
            at = end;
            self.wait(cx, *rest);
        }
        self.button(cx, at, gpui_kit::MouseButton::Left, false, 1, held);
        self.held = None;
        self.modifiers(cx, Modifiers::default());
        self.wait(cx, 900);
        Ok(())
    }

    /// One step; what it can't play is the error.
    fn step(&mut self, cx: &mut TestAppContext, s: &Value, live: &Value) -> Result<(), String> {
        let what = s["do"].as_str().unwrap_or_default();
        let on = &s["on"];
        let words: Vec<String> = s.get("modifiers").or_else(|| s.get("mods")).and_then(Value::as_array).map(|a| a.iter().filter_map(|m| m.as_str()).map(str::to_lowercase).collect()).unwrap_or_default();
        let one = ["modifier", "mods", "modifiers"].iter().find_map(|k| s[*k].as_str()).unwrap_or_default().to_lowercase();
        let has = |m: &str| one == m || words.iter().any(|w| w == m) || s[m].as_bool() == Some(true);
        let m = Modifiers { shift: has("shift"), control: has("ctrl") || has("control") || has("mod"), alt: has("alt"), ..Default::default() };
        let times: Vec<f64> = live["mt"].as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let gaps: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
        if let Some(done) = self.in_text(cx, s) {
            return done;
        }
        match what {
            "wait" => self.wait(cx, s["ms"].as_u64().unwrap_or(300)),
            // (live2's own scripts for a value a slot or an Offset just made: a double-click on the newest one's label.)
            "js" if live["state"]["focus"]["tag"] == "input" && opens_value(s).is_some() => {
                let opened = opens_value(s).ok_or("a script that opens no value")?;
                let data = self.view.read_with(cx, |v, cx| v.sketch_data(cx)).ok_or("no sketch")?;
                let mut values: Vec<_> = data.sketch.constraints().filter(|c| opened(&c.kind)).map(|c| c.id).collect();
                // (Copies of copies: the click opened the one under it, hm1228-sk-ofstwice s111.)
                let hit = pair(&live["js"]["hit"]["px"]);
                if let Some(hit) = hit {
                    let off = |id| self.value_pixel(cx, id).map_or(f64::MAX, |(x, y)| (x - hit.0).hypot(y - hit.1));
                    let mut far: Vec<_> = values.iter().copied().map(off).zip(values.iter().copied()).collect();
                    far.sort_by(|a, b| b.0.total_cmp(&a.0));
                    values = far.into_iter().map(|(_, id)| id).collect();
                }
                self.open_value(cx, *values.last().ok_or("a double-click on a value that isn't there")?)?;
                // (The pointer went there: its way on crosses what lies below the value, live2 hm1228-sk-slotside s83.)
                self.pointer = pair(&live["js"]["px"]).or(hit).or(self.pointer);
                self.acted = true;
            }
            "js" if self.scripted(cx, s, live)? => self.acted = true,
            "shot" | "js" => {}
            "key" => {
                let key = s["key"].as_str().unwrap_or_default();
                // (The view's own keys: live's camera is taken after each step, and our own turn or zoom would still run then.)
                if matches!(key, "n" | "f" | "z" | "shift+z") || key.strip_prefix("shift+").is_some_and(|k| k.len() == 1 && k.as_bytes()[0].is_ascii_digit()) {
                    return Ok(());
                }
                let k = key.replace("mod+y", "ctrl-y").replace("mod+", "secondary-").to_lowercase();
                let k = k.replace("control+", "secondary-").replace("ctrl+", "secondary-").replace("shift+", "shift-").replace("alt+", "alt-").replace("arrow", "");
                let up = gpui_kit::Keystroke::parse(&k).map_err(|_| format!("key {key}"))?;
                keys(cx, self.window, &[&k]);
                // (A focused button takes Enter on the key's release.)
                gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_event(gpui_kit::KeyUpEvent { keystroke: up });
            }
            "type" => {
                let text = s["text"].as_str().ok_or("type")?;
                for c in text.chars() {
                    let k = if c == ' ' { "space".to_string() } else { c.to_string() };
                    keys(cx, self.window, &[&k]);
                }
            }
            "click" if on.get("checkbox").and_then(Value::as_str) == Some("Show constraints") => {
                let view = self.view.clone();
                cx.update_window(self.window, |_, _, cx| {
                    view.update(cx, |v, _| {
                        v.sketch.as_mut().map(|e| {
                            let set = on["set"].as_bool().unwrap_or(!e.show_constraints);
                            e.set_show_constraints(set);
                        })
                    })
                })
                .unwrap();
                draw(cx, self.window);
                // (The pointer went there: its way back crosses the part's edges, live2 sk550-trim-b-top s15.)
                self.pointer = pair(&live["at"]).or(self.pointer);
            }
            "click" if matches!(on["button"].as_str(), Some("ok" | "cancel")) => {
                let (view, ok) = (self.view.clone(), on["button"] == "ok");
                cx.update_window(self.window, |_, w, cx| {
                    view.update(cx, |v, cx| if ok { v.accept_edit(false, w, cx) } else { v.cancel_edit(w, cx) });
                })
                .unwrap();
                draw(cx, self.window);
                wait_until(cx, self.window, |cx| !view.read(cx).ui_busy());
                if view.read_with(cx, |v, _| v.sketch.is_some()) {
                    return Err(format!("the sketch stays open after {on}"));
                }
            }
            "click" if on["tool"] == "Construction" => {
                let view = self.view.clone();
                cx.update_window(self.window, |_, w, cx| view.update(cx, |v, cx| v.toggle_construction(w, cx))).unwrap();
                draw(cx, self.window);
                self.pointer = pair(&live["at"]).or(self.pointer);
            }
            "click" if on.get("tool").is_some() => {
                let name = on["menu"].as_str().or(on["tool"].as_str()).unwrap_or_default();
                let name = if name == "Intersect" { "Intersection" } else { name };
                let t = crate::part_studio::shortcut_cmds::sketch_tool(name).ok_or(format!("tool {name}"))?;
                let view = self.view.clone();
                cx.update_window(self.window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(t, w, cx))).unwrap();
                draw(cx, self.window);
                // (The pointer went to the toolbar: what an Escape kept unlit there lights again when it comes back.)
                if let Some(at) = pair(&live["at"]) {
                    self.pointer = Some(at);
                    let view = self.view.clone();
                    cx.update_window(self.window, |_, _, cx| view.update(cx, |v, _| v.ui.sketch_hover_held_at = None)).unwrap();
                }
            }
            "click" if on["menu"].is_string() => {
                let (view, row) = (self.view.clone(), on["menu"].as_str().unwrap_or_default());
                let value = view.read_with(cx, |v, _| v.ui_ref().and_then(|u| u.dim_menu).map(|(id, ..)| id));
                let menu = view.read_with(cx, |v, _| v.context_menu.as_ref().map(|(_, m, _)| m.clone()));
                let ran = cx.update_window(self.window, |_, w, cx| match (value, menu) {
                    (Some(id), _) if row.starts_with("Change to dri") => {
                        view.update(cx, |v, cx| v.dim_menu_action(id, "driving", w, cx));
                        true
                    }
                    (_, Some(m)) => m.update(cx, |m, cx| m.choose(row, w, cx)),
                    _ => false,
                });
                if !ran.unwrap() {
                    return Err(format!("{what} {on}"));
                }
                self.pointer = pair(&live["at"]).or(self.pointer);
                self.wait(cx, 100);
            }
            // (Zooms and turns: live's camera is taken after each step.)
            "wheel" => self.pointer = pair(&live["atExact"]).or_else(|| pair(&live["at"])).or(self.pointer),
            "hover" if ["tool", "button", "field", "feature", "tab", "menu", "dropdown"].iter().any(|k| on.get(k).is_some()) => {
                // (Off the canvas the pointer is still somewhere: a paste goes there, cp465p-as-is s60.)
                if let Some(at) = pair(&live["at"]) {
                    self.glide(cx, at, at, Some(1), &[0.0], Modifiers::default());
                }
                self.wait(cx, s["ms"].as_u64().unwrap_or(1500));
            }
            "move" if s["rel_px"].is_array() => {
                let to = pair(&live["atExact"]).or_else(|| pair(&live["at"])).ok_or("a move without its pixels")?;
                // (The browser's pointer events carry whole pixels: a line dragged to 1195.5, 462.75 ends at 1195, 462.)
                self.glide(cx, (to.0.floor(), to.1.floor()), to, live["moves"].as_u64().map(|n| n as usize), &gaps, Modifiers::default());
            }
            "move" if on.get("sketch_point").is_some() => {
                let (at, to) = self.target(cx, on, live).ok_or(format!("{what} {on}"))?;
                self.glide(cx, at, to, live["moves"].as_u64().map(|n| n as usize), &gaps, Modifiers::default());
            }
            "hover" | "click" | "dblclick" | "rclick" => {
                let spot = ["sketch_point", "px", "empty", "world", "edge", "face", "vertex", "origin"].iter().any(|k| on.get(k).is_some());
                let (at, to) = self.target(cx, on, live).filter(|_| spot).ok_or(format!("{what} {on}"))?;
                if at.0 < 250.0 || at.1 < 80.0 {
                    return Err(format!("{what} off the canvas"));
                }
                let once = s["jump"].as_bool() == Some(true) || (what == "hover" && times.len() == 1);
                self.glide(cx, at, to, once.then_some(1), &gaps, Modifiers::default());
                if what == "hover" {
                    self.wait(cx, s["ms"].as_u64().unwrap_or(1500));
                    return Ok(());
                }
                self.wait(cx, s["rest_ms"].as_u64().unwrap_or(500));
                if m != Modifiers::default() {
                    self.modifiers(cx, m);
                    self.wait(cx, 150);
                }
                let button = if what == "rclick" { gpui_kit::MouseButton::Right } else { gpui_kit::MouseButton::Left };
                for n in 1..=if what == "dblclick" { 2 } else { 1 } {
                    self.button(cx, at, button, true, n, m);
                    self.button(cx, at, button, false, n, m);
                }
                if m != Modifiers::default() {
                    self.modifiers(cx, Modifiers::default());
                }
                self.wait(cx, 100);
            }
            "drag" => {
                let px = live["dragPx"].as_array().or_else(|| live["at"].as_array()).ok_or("drag without its pixels")?;
                let (a, b) = (px.first().and_then(pair).ok_or("drag")?, px.get(1).and_then(pair).ok_or("drag")?);
                if matches!(s["button"].as_str(), Some("middle" | "right")) {
                    self.pointer = Some(b);
                    return Ok(());
                }
                if s["to"].get("path").is_some() {
                    return Err("this drag".into());
                }
                let r = |p: (f64, f64)| if self.round { (p.0.round(), p.1.round()) } else { (p.0.floor(), p.1.floor()) };
                let (a, b) = (r(a), r(b));
                if s["burst"].as_bool() == Some(true) {
                    return self.burst(cx, s, live, a, b, m);
                }
                self.glide(cx, a, a, Some(3), &[20.0, 20.0], m);
                let rest = live["tdown"].as_f64().zip(live["tmove"].as_f64()).map_or(60, |(d, t)| (d - t).clamp(0.0, 2000.0) as u64);
                self.wait(cx, rest);
                self.button(cx, a, gpui_kit::MouseButton::Left, true, 1, m);
                self.held = Some(a);
                let n = s["moves"].as_u64().unwrap_or(15) as usize;
                // (As far apart as live's were, the first from the press: one within 50 ms of it drags nothing, there and here.)
                let held = live["tdown"].as_f64().zip(live["tup"].as_f64()).map_or(0.0, |(d, u)| u - d);
                let gap = (held / (n + 1) as f64).min(400.0).max(s["interval_ms"].as_f64().unwrap_or(20.0));
                self.wait(cx, gap.round() as u64);
                self.glide(cx, b, b, Some(n), &vec![gap; n], m);
                self.wait(cx, s["end_ms"].as_u64().unwrap_or(100));
                if s["hold"].as_bool() != Some(true) {
                    self.button(cx, b, gpui_kit::MouseButton::Left, false, 1, m);
                    self.held = None;
                }
                self.wait(cx, 100);
            }
            "release" if self.held.is_some() => {
                // (On the pixel its last move went to: anywhere else it hasn't rested there.)
                let (x, y) = self.pointer.unwrap_or_default();
                self.button(cx, (x.floor(), y.floor()), gpui_kit::MouseButton::Left, false, 1, m);
                self.held = None;
                self.wait(cx, 100);
            }
            _ => return Err(format!("{what} {on}")),
        }
        Ok(())
    }
}

/// What the player leaves out of a step it plays: such a take is played partly, its states are no proof for that step.
/// (Views come from live's camera; for a take's `js` see `unplayed_script`.)
fn left_out(s: &Value) -> Option<&'static str> {
    let has = |k: &str| !s[k].is_null();
    if opens_value(s).is_none() && ["ours", "ours_on", "ours_from"].into_iter().any(has) {
        return Some("our own place or text for it");
    }
    match s["do"].as_str()? {
        "drag" if s["burst"].as_bool() != Some(true) && ["hold_ms", "lead_ms", "move_ms", "then_click"].into_iter().any(has) => Some("its times and the click after it"),
        "hover" if ["mods", "modifiers", "modifier"].into_iter().any(has) => Some("the keys held with it"),
        "key" if has("hold") => Some("the key held on"),
        _ => None,
    }
}

/// live2's scripts that only read the page or take a picture of it.
const READING_SCRIPTS: &str = include_str!("take_reading_scripts.txt");

/// A step's script that may have clicked, dragged or typed in live, which the player doesn't know. One that ended in an
/// error found nothing to click.
fn unplayed_script<'a>(s: &'a Value, live: &Value) -> Option<&'a str> {
    let name = s["file"].as_str().filter(|_| s["do"] == "js")?.rsplit('/').next()?;
    let known = READING_SCRIPTS.split_whitespace().any(|r| r == name);
    (!known && live["js"]["error"].is_null()).then_some(name)
}

/// Which of the sketch's values a script of live2's double-clicks: a slot's diameter, an Offset's distance, a closed slot's
/// width, a distance (`dimdbl…`).
fn opens_value(s: &Value) -> Option<fn(&noshape_sketch::ConstraintKind) -> bool> {
    use noshape_sketch::ConstraintKind as K;
    match s["file"].as_str()?.rsplit('/').next()? {
        "slotdbl.js" => Some(|k| matches!(k, K::Diameter { .. })),
        "ofsdbl.js" | "slotdbl2.js" => Some(|k| matches!(k, K::Distance { .. })),
        "slotdbl3.js" => Some(|k| matches!(k, K::Distance { .. } | K::Diameter { .. })),
        f if f.starts_with("dimdbl") => Some(|k| matches!(k, K::Distance { .. } | K::HorizontalDistance { .. } | K::VerticalDistance { .. } | K::Length { .. })),
        _ => None,
    }
}

/// A key that only turns, moves or zooms the view, or clears the selection.
fn view_key(s: &Value) -> bool {
    let Some(key) = s["key"].as_str() else { return false };
    let named = key.strip_prefix("shift+").is_some_and(|k| k.len() == 1 && k.as_bytes()[0].is_ascii_digit());
    named || key.contains("Arrow") || matches!(key, "n" | "f" | "[" | "]" | "Space" | "Escape")
}

fn datum(name: &str) -> Option<DatumPlane> {
    match name {
        "Top" => Some(DatumPlane::Top),
        "Front" => Some(DatumPlane::Front),
        "Right" => Some(DatumPlane::Right),
        _ => None,
    }
}

/// What a click on `on` can pick for a feature's dialog, the likeliest first: a part by its name, else what lies at its
/// place (mm), a sketch's region before the face it lies on.
fn picked(v: &PartStudioView, on: &Value) -> Vec<Reference> {
    const NEAR: f64 = 2e-4;
    let at = |q: &[f32; 3]| glam::Vec3::from(*q).as_dvec3();
    let off = |line: &[[f32; 3]], p: DVec3| {
        let one = |a: DVec3, b: DVec3| (a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-18)).clamp(0.0, 1.0)).distance(p);
        line.windows(2).map(|w| one(at(&w[0]), at(&w[1]))).fold(f64::MAX, f64::min)
    };
    let nearest = |all: Vec<(Reference, f64)>| all.into_iter().filter(|(_, d)| *d < NEAR).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(r, _)| r);
    let sketches = || v.display.sketches.iter().rev().filter(|s| !s.hidden);
    let point = |p: DVec3| nearest(sketches().flat_map(|s| s.points.iter().map(move |q| (Reference::SketchEntity { sketch: s.feature, entity: q.entity }, at(&q.position).distance(p)))).collect());
    let curve = |p: DVec3| {
        let own = sketches().flat_map(|s| s.curves.iter().filter(|c| !c.external && !c.handle).map(move |c| (s.feature, c)));
        nearest(own.map(|(sketch, c)| (Reference::SketchEntity { sketch, entity: c.entity }, off(&c.points, p))).collect())
    };
    let region = |p: DVec3| {
        let under = sketches().flat_map(|s| s.regions.iter().map(move |r| (s.feature, r))).filter(|(_, r)| over(p, &r.positions, &r.indices));
        under.min_by(|a, b| a.1.area.total_cmp(&b.1.area)).map(|(sketch, r)| Reference::SketchRegion { sketch, key: r.key.clone() })
    };
    let vertex = |p: DVec3| nearest(v.display.bodies.iter().flat_map(|b| b.vertex_refs.iter().zip(&b.mesh.vertices)).map(|(r, q)| (r.clone(), at(q).distance(p))).collect());
    let edge = |p: DVec3| nearest(v.display.bodies.iter().flat_map(|b| b.edge_refs.iter().zip(&b.mesh.edges)).map(|(r, line)| (r.clone(), off(line, p))).collect());
    let some = |all: Vec<Option<Reference>>| all.into_iter().flatten().collect();
    if on["origin"].as_bool() == Some(true) {
        return vec![Reference::Origin];
    }
    if let Some(plane) = on["plane"].as_str().or(on["feature"].as_str()).and_then(datum) {
        return vec![Reference::Plane(plane)];
    }
    if let Some(name) = on["part"].as_str() {
        return some(vec![v.display.bodies.iter().find(|b| b.name == name).map(|b| Reference::Body(b.id.clone()))]);
    }
    if let Some(q) = pair(&on["sketch_point"]) {
        let Some(p) = sketches().next().map(|s| s.frame.to_world(DVec2::new(q.0, q.1) * 1e-3)) else { return Vec::new() };
        return some(vec![point(p), curve(p), region(p)]);
    }
    let place = |k: &str| vec3(&on[k]).map(|p| p * 1e-3);
    if let Some(p) = place("vertex") {
        return some(vec![vertex(p), point(p)]);
    }
    if let Some(p) = place("edge") {
        return some(vec![edge(p), curve(p)]);
    }
    if let Some(p) = place("face") {
        return some(vec![region(p), face_at(v, p * 1e3)]);
    }
    place("world").map_or(Vec::new(), |p| some(vec![vertex(p), point(p), edge(p), curve(p), region(p), face_at(v, p * 1e3)]))
}

/// Whether `p` lies on one of the flat triangles (a sketch's regions are shown a µm above its plane).
fn over(p: DVec3, positions: &[[f32; 3]], indices: &[u32]) -> bool {
    let at = |k: u32| glam::Vec3::from(positions[k as usize]).as_dvec3();
    indices.as_chunks::<3>().0.iter().any(|&[a, c, d]| {
        let (a, c, d) = (at(a), at(c), at(d));
        let n = (c - a).cross(d - a);
        let inside = |x: DVec3, y: DVec3| (y - x).cross(p - x).dot(n) >= -1e-12;
        (p - a).dot(n.normalize_or_zero()).abs() < 2e-6 && inside(a, c) && inside(c, d) && inside(d, a)
    })
}

/// The face of a part at `p` (mm): a flat one there, else the round one within half a mm.
fn face_at(v: &PartStudioView, p: DVec3) -> Option<Reference> {
    let flat = v.display.bodies.iter().find_map(|b| {
        let faces = b.face_refs.iter().zip(&b.mesh.face_ranges);
        faces.into_iter().find(|(_, (first, count))| over(p * 1e-3, &b.mesh.positions, &b.mesh.indices[*first as usize..(*first + *count) as usize])).map(|(r, _)| r.clone())
    });
    let round = || {
        let faces = v.display.bodies.iter().flat_map(|b| b.face_refs.iter().zip(&b.mesh.face_ranges).map(move |f| (b, f)));
        let away = faces.map(|(b, (r, (first, count)))| {
            let corners = b.mesh.indices[*first as usize..(*first + *count) as usize].as_chunks::<3>().0.iter();
            let off = |t: &[u32; 3]| {
                let [a, c, d] = t.map(|k| glam::Vec3::from(b.mesh.positions[k as usize]).as_dvec3());
                let n = (c - a).cross(d - a).normalize_or_zero();
                let q = p * 1e-3 - n * (p * 1e-3 - a).dot(n);
                let inside = |x: DVec3, y: DVec3| (y - x).cross(q - x).dot(n) >= -1e-9;
                if inside(a, c) && inside(c, d) && inside(d, a) { q.distance(p * 1e-3) } else { f64::MAX }
            };
            (r, corners.map(off).fold(f64::MAX, f64::min))
        });
        away.filter(|(_, d)| *d < 5e-4).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(r, _)| r.clone())
    };
    flat.or_else(round)
}

impl Player {
    /// A step in the open Text dialog of a sketch; None for one outside it.
    fn in_text(&mut self, cx: &mut TestAppContext, s: &Value) -> Option<Result<(), String>> {
        let (what, on, view) = (s["do"].as_str().unwrap_or_default(), &s["on"], self.view.clone());
        if !view.read_with(cx, |v, _| v.sketch.as_ref().is_some_and(|e| e.text_dialog_open())) {
            return None;
        }
        let word = |k: &str| on[k].as_str();
        let typing = self.field == Some("text");
        let edit = |cx: &mut TestAppContext, f: &dyn Fn(&mut crate::sketch_mode::SketchEditor)| {
            cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().into_iter().for_each(f)));
        };
        match what {
            "click" if word("field") == Some("Text") => self.field = Some("text"),
            "key" if typing && s["key"] == "mod+a" => edit(cx, &|e| e.text_string.clear()),
            // (The box stops at 250 characters.)
            "type" if typing => edit(cx, &|e| e.text_string.extend(s["text"].as_str().unwrap_or_default().chars().take(250_usize.saturating_sub(e.text_string.chars().count())).collect::<Vec<_>>())),
            "click" if word("dropdown").is_some() => {
                let Some(font) = word("pick") else { return Some(Err(format!("in the text: {s}"))) };
                edit(cx, &|e| e.text_font = font.into());
            }
            "click" if word("button") == Some("ok") => {
                self.field = None;
                cx.update_window(self.window, |_, w, cx| view.update(cx, |v, cx| v.accept_sketch_text(w, cx))).unwrap();
            }
            "click" => {
                let to = |now: bool| on["set"].as_bool().unwrap_or(!now);
                match ["checkbox", "button", "field"].into_iter().find_map(word)? {
                    "Bold" => edit(cx, &|e| e.text_bold = to(e.text_bold)),
                    "Italic" => edit(cx, &|e| e.text_italic = to(e.text_italic)),
                    "Flip horizontal" => edit(cx, &|e| e.text_flip_horizontal = to(e.text_flip_horizontal)),
                    "Flip vertical" => edit(cx, &|e| e.text_flip_vertical = to(e.text_flip_vertical)),
                    _ => return Some(Err(format!("in the text: {s}"))),
                }
            }
            _ => return None,
        }
        draw(cx, self.window);
        Some(Ok(()))
    }

    /// A step between two sketches that isn't a new sketch's: a feature opened or picked in the list, and the values of an
    /// Extrude's or a Variable's dialog, set as typed. Whether a sketch is open after it; None for any other step.
    fn between(&mut self, cx: &mut TestAppContext, s: &Value, live: &Value) -> Option<Result<bool, String>> {
        let (what, on, view) = (s["do"].as_str().unwrap_or_default(), &s["on"], self.view.clone());
        let word = |k: &str| on[k].as_str();
        if let ("click" | "dblclick" | "rclick", Some(name)) = (what, word("feature").filter(|n| datum(n).is_none())) {
            // (A Variable's row reads "#name = value".)
            let variable = name.strip_prefix('#').and_then(|n| n.split_once(" = ")).map(|(n, _)| n);
            let named = |f: &noshape_model::partstudio::Feature| f.name == name || variable.is_some_and(|n| f.params.text("name") == n);
            let Some(id) = view.read_with(cx, |v, cx| v.studio(cx).and_then(|st| st.features.iter().find(|f| named(f)).map(|f| f.id))) else {
                return Some(Err(format!("no feature {name}")));
            };
            if what == "rclick" {
                self.menu = Some(id);
                return Some(Ok(view.read_with(cx, |v, _| v.sketch.is_some())));
            }
            cx.update_window(self.window, |_, w, cx| {
                view.update(cx, |v, cx| match what {
                    "click" if v.pick_feature_into_dialog(id, cx) || v.active_field_filter(cx).is_some() || v.sketch.is_some() => {}
                    "click" => v.click_feature(id, false, cx),
                    _ => v.edit_feature(id, w, cx),
                });
            })
            .unwrap();
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| !view.read(cx).ui_busy() && (what == "click" || view.read(cx).sketch.is_some() || view.read(cx).edit.is_some()));
            return Some(Ok(view.read_with(cx, |v, _| v.sketch.is_some())));
        }
        if let ("click", Some(item), Some(id)) = (what, word("menu"), self.menu.take()) {
            let known = cx.update_window(self.window, |_, w, cx| view.update(cx, |v, cx| {
                match item {
                    "Suppress" | "Unsuppress" => v.set_suppressed(vec![id], item == "Suppress", cx),
                    "Delete" => v.delete_features(vec![id], cx),
                    "Edit" | "Edit\u{2026}" => v.edit_feature(id, w, cx),
                    _ => return false,
                }
                true
            }));
            if !known.unwrap() {
                return Some(Err(format!("in a feature's menu: {s}")));
            }
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| !view.read(cx).ui_busy());
            return Some(Ok(view.read_with(cx, |v, _| v.sketch.is_some())));
        }
        let named = |tool: &str| match tool {
            "Variable" => Some("assignVariable"),
            _ => noshape_model::features::all().find(|f| f.name == tool && f.id != "sketch").map(|f| f.id),
        };
        if let ("click", Some(tool)) = (what, word("menu").or(word("tool")))
            && let Some(kind) = named(tool)
        {
            self.field = (tool == "Variable").then_some("name");
            cx.update_window(self.window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(kind, w, cx))).unwrap();
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
            return Some(Ok(false));
        }
        // (A turn, pan or zoom of the view: live's camera is taken after each step.)
        if what == "wheel" || (what == "drag" && matches!(s["button"].as_str(), Some("middle" | "right"))) {
            return Some(Ok(false));
        }
        let dialog = view.read_with(cx, |v, _| v.edit.as_ref().map(|e| e.dialog.clone()));
        if let (None, "key", Some(key @ ("mod+z" | "mod+y" | "mod+shift+z"))) = (&dialog, what, s["key"].as_str()) {
            cx.update(|cx| view.update(cx, |v, cx| v.doc.update(cx, |d, cx| if key == "mod+z" { d.undo(cx) } else { d.redo(cx) })));
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| !view.read(cx).ui_busy());
            return Some(Ok(false));
        }
        let dialog = dialog?;
        let set = |cx: &mut TestAppContext, path: &str, value: ParamValue| cx.update(|cx| dialog.update(cx, |d, cx| d.set_value(path, value, cx)));
        let ticked = |cx: &mut TestAppContext, path: &str| dialog.read_with(cx, |d, _| d.feature.params.bool(path));
        let one = |v: &str| ParamValue::Enum(v.into());
        let odd = || Some(Err(format!("in a dialog: {s}")));
        // (Live closes a new feature's dialog with an Escape nothing else takes.)
        let gone = what == "key" && s["key"] == "Escape" && live["state"].is_object() && live["state"]["dialog"].is_null();
        if gone || (what == "click" && matches!(word("button"), Some("ok" | "cancel"))) {
            let ok = word("button") == Some("ok");
            cx.update_window(self.window, |_, w, cx| {
                view.update(cx, |v, cx| if ok { v.accept_edit(false, w, cx) } else { v.cancel_edit(w, cx) });
            })
            .unwrap();
            draw(cx, self.window);
            wait_until(cx, self.window, |cx| !view.read(cx).ui_busy());
            return Some(if view.read_with(cx, |v, _| v.edit.is_some()) { Err(format!("the dialog stays open after {s}")) } else { Ok(false) });
        }
        match what {
            "wait" | "shot" | "js" | "hover" => {}
            "key" if matches!(s["key"].as_str(), Some("mod+a" | "Tab" | "Enter")) || view_key(s) => {}
            "type" => {
                let (Some(field), Some(text)) = (self.field, s["text"].as_str()) else { return odd() };
                set(cx, field, if field == "name" { ParamValue::Text(text.into()) } else { ParamValue::Expr(noshape_units::ExprValue::new(text)) });
            }
            "click" if on.get("empty").is_some() => {}
            "click" if ["part", "face", "edge", "vertex", "sketch_point", "origin", "plane", "feature", "world"].iter().any(|k| on.get(k).is_some()) => {
                let read = |cx: &mut TestAppContext| dialog.read_with(cx, |d, _| format!("{:?}", d.feature.params));
                let before = read(cx);
                let taken = view.read_with(cx, |v, _| picked(v, on)).into_iter().any(|r| {
                    cx.update_window(self.window, |_, _, cx| dialog.update(cx, |d, cx| d.add_pick(r, cx))).unwrap();
                    read(cx) != before
                });
                if !taken {
                    return odd();
                }
            }
            "click" => {
                let Some(kind) = dialog.read_with(cx, |d, _| noshape_model::features::all().find(|f| f.id == d.feature.type_id)) else { return odd() };
                let values = dialog.read_with(cx, |d, _| d.feature.params.clone());
                let shown = |label: &str| kind.params.iter().find(|p| p.label == label && p.is_visible(&values));
                let option = |name: &str| kind.params.iter().filter(|p| p.is_visible(&values)).find_map(|p| match &p.kind {
                    ParamKind::Enum { options, .. } => options.iter().find(|o| o.1 == name).map(|o| (p.id, o.0)),
                    _ => None,
                });
                if let Some(name) = word("field") {
                    let id = match (name, shown(name)) {
                        ("Name", None) => "name",
                        ("Value", None) => "lengthValue",
                        (_, Some(p)) => p.id,
                        _ => return odd(),
                    };
                    match kind.param(id).map(|p| &p.kind) {
                        Some(ParamKind::Query { .. }) => dialog.update(cx, |d, _| d.user_focus_query(id)),
                        _ => self.field = Some(id),
                    }
                } else if let Some(name) = word("tab").or(word("pick")).or(s["pick"].as_str()) {
                    match option(name) {
                        Some((id, value)) => set(cx, id, one(value)),
                        None if name == "Solid" => {}
                        None => return odd(),
                    }
                } else if let Some(p) = word("checkbox").and_then(shown) {
                    let on = on["set"].as_bool().unwrap_or(!ticked(cx, p.id));
                    set(cx, p.id, ParamValue::Bool(on));
                } else if word("button") == Some("Opposite direction") {
                    let on = !ticked(cx, "oppositeDirection");
                    set(cx, "oppositeDirection", ParamValue::Bool(on));
                } else {
                    return odd();
                }
            }
            _ => return odd(),
        }
        draw(cx, self.window);
        wait_until(cx, self.window, |cx| !view.read(cx).ui_busy());
        Some(Ok(false))
    }
}

/// The steps before the sketch is open: its command and its plane or face, in either order.
fn opening(s: &Value, v: &PartStudioView) -> Option<(bool, Option<Reference>)> {
    let on = &s["on"];
    if s["key"] == "shift+s" {
        return Some((true, None));
    }
    if s["do"].as_str() != Some("click") {
        return (view_key(s) || matches!(s["do"].as_str(), Some("wait" | "shot" | "js" | "hover"))).then_some((false, None));
    }
    if on["tool"].as_str() == Some("Sketch") {
        return Some((true, None));
    }
    if on.get("empty").is_some() {
        return Some((false, None));
    }
    if let Some(p) = vec3(&on["face"]) {
        return Some((false, Some(face_at(v, p)?)));
    }
    let plane = datum(on["plane"].as_str().or(on["feature"].as_str())?)?;
    Some((false, Some(Reference::Plane(plane))))
}

fn play(cx: &mut TestAppContext, start: Option<Value>, take: &Value, live: &Value) -> Value {
    let steps = take["steps"].as_array().cloned().unwrap_or_default();
    let seen = live["steps"].as_array().cloned().unwrap_or_default();
    let (window, view) = part_studio_from(cx, "take-player", start);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(2200.), px(1300.)));
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).context.is_some() && !view.read(cx).ui_busy());
    let recorded = live["recorded"].as_str().unwrap_or_default();
    let recorder = live["app"]["recorder"].as_str().unwrap_or_default();
    // (As run.py's live_walks_paths: live2's own recorder, "live2 2026-12-08.10" on.)
    let version = recorder.split("live2 ").nth(1).and_then(|r| r.split_whitespace().next()).and_then(|r| r.split_once('.'));
    let walk = version.is_some_and(|(day, n)| (day, n.parse::<u32>().unwrap_or(0)) >= ("2026-12-08", 10)).then_some(10.0);
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, _| vp.set_clock(noshape_scene::sketch_mode::input_now)));
    let stall = pair(&take["stall"]).map(|(start, ms)| (start as u64, ms as u64));
    let mut p = Player { window, stall, view: view.clone(), pointer: None, shift: (0.0, 0.0), width: live["app"]["viewport"][0].as_f64(), walk, round: recorded.get(..16).unwrap_or_default() >= "2026-11-26T14:05", held: None, field: None, menu: None, acted: false };
    // (The oldest takes wrote no camera: they never leave the home view, whose scale their clicks show to 0.7 px.)
    let home = seen.iter().all(|s| s["state"]["camera"].is_null()).then(|| {
        let (px_per_mm, w, h) = if p.width.is_none() { (3.43, 1673.0, 886.0) } else { (3.7626, 1292.0, 973.0) };
        json!({ "direction": [-0.4330127, 0.75, -0.5], "up": [-0.25, 0.4330127, 0.8660254], "target_mm": [0, 0, 0],
            "mmPerPixel": 1.0 / px_per_mm, "width_mm": w / px_per_mm, "height_mm": h / px_per_mm })
    });
    let camera = |i: usize| seen.get(i).map(|s| &s["state"]["camera"]).filter(|c| c["orthographic"].as_bool() == Some(true)).or(home.as_ref());
    let (mut command, mut plane, mut out, mut left, mut stopped) = (false, None, Vec::new(), Vec::new(), Value::Null);
    // (Sketch clicked before its plane: the plane is picked in the open dialog, which is an undo step.)
    let mut in_dialog = false;
    for (i, s) in steps.iter().enumerate() {
        let live = seen.get(i).unwrap_or(&Value::Null);
        p.acted = false;
        let played = if !(command && plane.is_some()) {
            let between = p.between(cx, s, live);
            if !command && (s["key"] == "Space" || s["on"].get("empty").is_some()) {
                plane = None;
            }
            match cx.update(|cx| opening(s, view.read(cx))) {
                _ if between.is_some() => between.unwrap_or(Ok(false)).map(|open| {
                    if open {
                        (command, plane) = (true, Some(Reference::Plane(DatumPlane::Top)));
                        p.pointer = pair(&live["at"]).or(p.pointer);
                    }
                }),
                Some((c, pl)) => {
                    if c {
                        in_dialog = plane.is_none();
                    }
                    command |= c;
                    plane = plane.or(pl);
                    // (A part the player couldn't build: what differs from here on isn't the sketch's.)
                    let parts = live["state"]["parts"].as_array().map_or(0, Vec::len);
                    let ours = view.read_with(cx, |v, _| v.display.bodies.len());
                    if command && let Some(pl) = plane.clone() {
                        if ours < parts {
                            Err(format!("{ours} parts, {parts} in live, as the sketch opens"))
                        } else {
                            sketch_on(cx, window, &view, pl, in_dialog);
                            Ok(())
                        }
                    } else {
                        Ok(())
                    }
                }
                None => Err(format!("before the sketch: {s}")),
            }
        } else if p.shift == (0.0, 0.0) && s["on"].get("sketch_point").is_some() {
            Err("the take has no camera".into())
        } else {
            let waits = |cx: &TestAppContext| view.read_with(cx, |v, _| v.sketch.is_none() && v.edit.is_some());
            // (Undone to its dialog without a plane: one picked by name goes there.)
            let picked = if waits(cx) { cx.update(|cx| opening(s, view.read(cx))).and_then(|(_, pl)| pl) } else { None };
            let played = if let Some(pl) = picked {
                pick_plane(cx, window, &view, pl);
                Ok(())
            } else {
                p.step(cx, s, live)
            };
            if waits(cx) {
                wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            }
            // (Its sketch closed: the next one starts anew.)
            if view.read_with(cx, |v, _| v.sketch.is_none() && v.edit.is_none()) {
                (command, plane) = (false, None);
            }
            played
        };
        if let Err(e) = played {
            stopped = json!({ "step": i + 1, "why": e });
            break;
        }
        if let Some(what) = left_out(s) {
            left.push(json!({ "step": i + 1, "what": what }));
        }
        if let Some(name) = unplayed_script(s, live).filter(|_| !p.acted) {
            left.push(json!({ "step": i + 1, "what": format!("what its script {name} does") }));
        }
        // The view this step left live in, for the next one.
        if let Some(c) = camera(i).or_else(|| (i + 1..steps.len()).take(12).find_map(camera).filter(|_| p.shift == (0.0, 0.0))) {
            p.look(cx, c);
        }
        let state = if command && plane.is_some() { p.state(cx) } else { Value::Null };
        let ties = if state.is_null() { Value::Null } else { p.ties(cx) };
        out.push(json!({ "step": i + 1, "do": s, "ok": true, "state": state, "ties": ties }));
    }
    close_windows(cx);
    json!({ "steps": out, "left_out": left, "stopped": stopped })
}

/// A new sketch on `plane`, selected before or picked in the dialog, the canvas focused, with no tool.
fn sketch_on(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, plane: Reference, in_dialog: bool) {
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = if in_dialog { Vec::new() } else { vec![plane.clone()] };
            v.start_feature("sketch", w, cx);
        });
        w.activate_window();
    })
    .unwrap();
    draw(cx, window);
    if in_dialog {
        pick_plane(cx, window, view, plane);
    }
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    sketch_in_tool(cx, window, view.clone(), Tool::Select);
}

/// `plane` picked in the open Sketch dialog.
fn pick_plane(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, plane: Reference) {
    cx.update_window(window, |_, _, cx| {
        let dialog = view.read(cx).edit.as_ref().map(|e| e.dialog.clone());
        dialog.expect("no dialog for the plane").update(cx, |d, cx| d.add_pick(plane, cx));
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
}

/// The takes named in NOSHAPE_TAKES (a file, one a line), from NOSHAPE_TAKES_DIR (tests/ui-parity), every n-th from
/// the i-th (NOSHAPE_TAKES_PART "i/n"); a file a take in NOSHAPE_TAKES_OUT. NOSHAPE_TAKES_GRAPHICS draws for real, so that a
/// part's edges and the dimensions' values take the pointer (slower).
#[gpui::test]
#[ignore = "T2: a tool, run by tools/ui-parity/play.py"]
fn plays_live_sketch_takes(cx: &mut TestAppContext) {
    let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("{n} is not set"));
    let (dir, out) = (std::path::PathBuf::from(var("NOSHAPE_TAKES_DIR")), std::path::PathBuf::from(var("NOSHAPE_TAKES_OUT")));
    let part = var("NOSHAPE_TAKES_PART");
    let (i, n) = part.split_once('/').and_then(|(i, n)| Some((i.parse::<usize>().ok()?, n.parse::<usize>().ok()?))).expect("i/n");
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let starts = read(dir.join("starts.json")).unwrap_or_default();
    RENDERING.set(std::env::var_os("NOSHAPE_TAKES_GRAPHICS").is_some());
    for name in std::fs::read_to_string(var("NOSHAPE_TAKES")).unwrap().lines().skip(i).step_by(n) {
        let (Some(take), Some(live)) = (read(dir.join(format!("{name}.json"))), read(dir.join(format!("live/{name}.json")))) else {
            panic!("{name}: no scenario or no live recording in {}", dir.display());
        };
        // (The take's own options, else the defaults: never those the take before saved.)
        let options = serde_json::from_value(take["config_files"]["sketch-options.json"].clone()).unwrap_or_default();
        crate::sketch_mode::save_sketch_options(options);
        let played = play(cx, start_of(&take, &starts, &dir), &take, &live);
        std::fs::write(out.join(format!("{name}.json")), played.to_string()).unwrap();
    }
}

/// No script of the steps played went by without its clicks.
fn assert_scripts_played(played: &Value) {
    let missed: Vec<_> = played["left_out"].as_array().unwrap().iter().filter(|l| l["what"].as_str().unwrap().contains("its script")).collect();
    assert!(missed.is_empty(), "{missed:?}");
}

/// The document a take starts from, of starts.json; none for an empty one.
fn start_of(take: &Value, starts: &Value, dir: &std::path::Path) -> Option<Value> {
    let name = take["start"].as_str().filter(|s| *s != "empty")?;
    let mut start = starts[name].clone();
    start["files_dir"] = json!(dir.join("files"));
    Some(start)
}

/// A press before the hover is back lights what it takes only until its release: left lit, that line's glyphs would take
/// the next quick click beside it. Two level lines, one clicked, the other Shift+clicked after a jump: both selected.
#[gpui::test]
fn a_quick_click_beside_the_line_just_clicked_takes_its_own_line(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let read = |f: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap() };
    // The recording's steps for its fifth and sixth lines alone.
    let part = |mut take: Value| {
        let steps = take["steps"].as_array().unwrap();
        take["steps"] = steps.iter().enumerate().filter(|(i, _)| matches!(i + 1, 1..=8 | 57..=80 | 180..=188)).map(|x| x.1.clone()).collect();
        take
    };
    let (take, live) = (part(read("hm1219-sktools4-equal--t1.json")), part(read("live/hm1219-sktools4-equal--t1.json")));
    let played = play(cx, None, &take, &live);
    assert_scripts_played(&played);
    let last = played["steps"].as_array().and_then(|s| s.last()).unwrap();
    assert_eq!(last["state"]["selection"]["count"], 2, "{last}");
}

/// A drag on a shown plane, 16 px on half a second after its press: the app stalls as it starts, and the click after it still
/// selects, as in live (hm1225-holdstart--t2 s124).
#[gpui::test]
fn a_stall_as_a_drag_starts_keeps_the_next_click(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let read = |f: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap() };
    let (mut take, live) = (read("hm1225-holdstart--t2.json"), read("live/hm1225-holdstart--t2.json"));
    take["steps"].as_array_mut().unwrap().truncate(124);
    for stall in [Value::Null, json!([430, 60]), json!([445, 60]), json!([430, 120])] {
        take["stall"] = stall.clone();
        let played = play(cx, None, &take, &live);
        assert_scripts_played(&played);
        let last = played["steps"].as_array().and_then(|s| s.last()).unwrap();
        assert_eq!((&last["step"], &last["state"]["selection"]["count"]), (&json!(124), &json!(1)), "stalled {stall}: {}", played["stopped"]);
    }
}

/// Undone past the pick of its plane, a sketch waits in its dialog and Midpoint stays off (hm1224-edgecoin s213).
#[gpui::test]
fn undo_takes_the_plane_picked_after_sketch_out_again(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let read = |f: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap() };
    let (mut take, live) = (read("hm1224-edgecoin--t1.json"), read("live/hm1224-edgecoin--t1.json"));
    take["steps"].as_array_mut().unwrap().truncate(213);
    let played = play(cx, None, &take, &live);
    assert_scripts_played(&played);
    let tool = |n: usize| &played["steps"][n - 1]["state"]["sketch"]["tool"];
    assert_eq!((tool(201), tool(213)), (&json!("Midpoint"), &Value::Null), "{}", played["stopped"]);
    assert_eq!(played["stopped"], Value::Null);
}

/// A script's double-click on an Offset's distance opens it where a line passes near the text (hm1228-sk-ofsstep s96), and
/// the step counts as played.
#[gpui::test]
fn a_scripted_double_click_opens_the_value_it_hit(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let read = |f: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap() };
    let (mut take, live) = (read("hm1228-sk-ofsstep--t1.json"), read("live/hm1228-sk-ofsstep--t1.json"));
    take["steps"].as_array_mut().unwrap().truncate(96);
    let played = play(cx, None, &take, &live);
    assert_scripts_played(&played);
    assert_eq!(played["stopped"], Value::Null);
    let text = |steps: &Value| steps["steps"][95]["state"]["focus"]["text"].clone();
    assert_eq!(text(&played), text(&live));
    assert!(played["left_out"].as_array().unwrap().iter().all(|l| l["step"] != json!(96)), "{}", played["left_out"]);
    take["steps"][92]["file"] = json!("/x/clicks_there.js");
    let played = play(cx, None, &take, &live);
    assert!(played["left_out"].as_array().unwrap().contains(&json!({ "step": 93, "what": "what its script clicks_there.js does" })), "{}", played["left_out"]);
}

/// The constraints a take's clicks give are live's. hm1217-dimreach-c1: a grid of circles, then one between each two of a
/// row, which takes its row neighbour's level (s73's nothing from the circle above it, three circles old). ue470 s102: a
/// chain closed level onto the block's edge it started on is HORIZONTAL and on the edge. sketch-dim-ellipse-axes s18: a
/// Dimension tried from an ellipse to a plane and escaped leaves nothing the next one could take for the ellipse.
/// sk28-trim-drag-through-undo s24: a line from under one line's middle to over another's is drawn, square to the first.
/// sk550-trim-b-top s15: a level line whose start the pointer reached over the block's side edge is square to that edge.
/// sketch-line-on-line-mid-iv s23: started where a line passes above the Origin, half a pixel off its middle, it is plumb with the Origin.
/// hm1230-sk-threepts s85: a point moved 6.54 px aside, rested and let go there is plumb with one it passed.
#[gpui::test]
fn a_takes_clicks_give_lives_constraints(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("starts.json")).unwrap()).unwrap();
    for (take, at) in [("hm1217-dimreach-c1--t1", &[58, 66, 70, 74, 78][..]), ("ue470-delete-right-redraw", &[96, 99, 102]), ("sketch-dim-ellipse-axes", &[17, 18, 19]), ("sk28-trim-drag-through-undo", &[12, 18, 24]), ("sk550-trim-b-top", &[15]), ("sketch-line-on-line-mid-iv--k1216-t1", &[23]), ("hm1230-sk-threepts--t1", &[85])] {
        let read = |f: String| -> Value { serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap() };
        let mut scenario = read(format!("{take}.json"));
        scenario["steps"].as_array_mut().unwrap().truncate(at[at.len() - 1]);
        let live = read(format!("live/{take}.json"));
        let played = play(cx, start_of(&scenario, &starts, &dir), &scenario, &live);
        assert_scripts_played(&played);
        let steps = played["steps"].as_array().unwrap();
        for n in at {
            let ours = steps.iter().find(|s| s["step"] == json!(n)).unwrap_or_else(|| panic!("{take}: no step {n}"));
            for what in ["entities", "constraints"] {
                assert_eq!(ours["state"]["sketch"][what], live["steps"][n - 1]["state"]["sketch"][what], "{take} step {n}");
            }
        }
    }
}

/// A click before the hover is back takes what lies there: a rectangle's inside its region, and with Mirror on and no line
/// picked yet, a click on the Origin the construction line through it. A Transform turned clockwise reads "15 deg".
/// `q` on a region shows Construction until the region is clicked away. In a tilted view a click where Front lies behind the sketch's own Top takes Front.
/// A quick click at the middle of a block's edge takes its Midpoint; with Use, one over another sketch's circle on the block's
/// top takes the circle. A diameter above a pattern's line opens on a double-click, not the pattern's spacing.
#[gpui::test]
fn a_step_of_a_take_leaves_the_selection_and_the_open_box_as_in_live(cx: &mut TestAppContext) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui-parity");
    let starts: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("starts.json")).unwrap()).unwrap();
    for (take, step) in [("te150e-r1b", 32), ("sk37-linear-pattern-then-dim-edit", 70), ("hm1217-keysel--t2", 23), ("hm1217-keysel--t2", 177), ("sk28-mirror-circle-chain", 24), ("hm1220-xfbox-c--t1", 69), ("sketch-hover-over-d", 97), ("ev1213-face-sketch-use-model-edge-then-hover-it", 5), ("te151-ext-reopen", 35), ("ea167-q", 28), ("sp154c-tangent-arcs", 40), ("sf468-fillet-then-dims-again", 44), ("used22-use-region", 21)] {
        let read = |f: String| -> Value {
            let mut take: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap();
            take["steps"].as_array_mut().unwrap().truncate(step);
            take
        };
        let live = read(format!("live/{take}.json"));
        let scenario = read(format!("{take}.json"));
        let played = play(cx, start_of(&scenario, &starts, &dir), &scenario, &live);
        assert_scripts_played(&played);
        let last = played["steps"].as_array().and_then(|s| s.last()).unwrap();
        let of = |state: &Value| {
            let kinds: Vec<_> = state["selection"]["items"].as_array().into_iter().flatten().map(|i| (i["kind"].clone(), i["of"].clone())).collect();
            (state["selection"]["count"].clone(), kinds, state["focus"]["text"].clone(), state["sketch"]["tool"].clone(), state["sketch"]["entities"].clone())
        };
        assert_eq!((&last["step"], of(&last["state"])), (&json!(step), of(&live["steps"][step - 1]["state"])), "{take}: {last}");
    }
}
