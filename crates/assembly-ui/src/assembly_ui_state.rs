//! The ui-parity state of an assembly tab (tests/ui-parity/README.md: the
//! same keys as a Part Studio's, the list's rows being its instances and
//! mates, plus `assembly`).

use super::*;
use noshape_model::params::ParamValue;
use serde_json::{json, Value};

impl AssemblyView {
    /// Every slice painted again (its named controls record where they are).
    pub fn ui_redraw(&self, cx: &mut Context<Self>) {
        if let Some(s) = &self.slices {
            for slice in [&s.toolbar, &s.rows, &s.overlay, &s.under, &s.front] {
                slice.update(cx, |_, cx| cx.notify());
            }
        }
        if let Some(m) = &self.mate {
            m.dialog.update(cx, |_, cx| cx.notify());
        }
        cx.notify();
    }

    /// Work a step's state waits for (the ui-parity driver): an evaluation or a scene build in flight, or a click's or
    /// menu's pick not back from the GPU yet (a loaded host answered a face's right-click after the state was read).
    pub fn ui_busy(&self, cx: &App) -> bool {
        self.eval_task.is_some() || self.scene_task.is_some() || self.viewport.read(cx).pick_pending()
    }

    /// The viewport's last change isn't presented yet.
    pub fn ui_frame_pending(&self, cx: &App) -> bool {
        self.viewport.read(cx).frame_pending()
    }

    /// Where target `t` shows now, in window coordinates: `face` / `edge` /
    /// `vertex` [x, y, z] (mm; with `instance`, in that part's coordinates
    /// through its current placement, as live's runner reads it; else
    /// assembly coordinates), `origin`.
    pub fn ui_target_point(&self, t: &Value, cx: &App) -> Result<Point<Pixels>, String> {
        let vp = self.viewport.read(cx);
        let mm = |v: &Value| -> Option<DVec3> {
            let a = v.as_array()?;
            Some(DVec3::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?) * 1e-3)
        };
        if let Some(name) = t.get("view_cube").and_then(Value::as_str) {
            return crate::view_cube::ui_cell_point(name, self.cube_origin, vp.camera.rotation);
        }
        // The move triad's handles (README "triad"): an axis's shaft, the ring at its tip, the centre; drawn as the
        // scene draws the manipulator (asm_scene, world sizes).
        let triad_point = |handle: &str| -> Result<DVec3, String> {
            let f = self.manipulator(cx).ok_or("no triad shown")?;
            let size = self.manip_size(cx);
            let axes = [f.x(), f.y(), f.z()];
            let k = |c: &str| ["x", "y", "z"].iter().position(|a| *a == c).ok_or(format!("no triad handle {handle}"));
            if handle == "origin" {
                return Ok(f.origin);
            }
            if let Some(c) = handle.strip_prefix("ring-") {
                let k = k(c)?;
                // (Where live's runner takes it, 105 px along the axis, 91 px on screen for z in an iso view:
                // asm-triad-rotate-90, hm1224-asm-triaddrag. A drag's angle depends on that distance.)
                return Ok(f.origin + axes[k] * (size * 1.054));
            }
            Ok(f.origin + axes[k(handle)?] * (size * 0.4))
        };
        let world = match t.get("triad").and_then(Value::as_str) {
            Some(h) => Some(triad_point(h)?),
            None => None,
        };
        if t.get("empty").is_some() {
            // From the middle outwards, off every part's box on screen and the open dialog (as the Part Studio's). An
            // instance the open Insert dialog dropped there doesn't move it: live's recorder clicks its pixel again and
            // selects that part's face (asm-insert-place-twice-ok s6).
            let size = vp.size();
            let boxes: Vec<(glam::DVec2, glam::DVec2)> = self
                .result
                .occurrences
                .iter()
                .filter(|o| !o.hidden && !(self.insert_open && self.ui.insert_inserted.contains(&o.top())))
                .filter_map(|o| {
                    let (lo, hi) = o.local_bounds?;
                    let corners: Vec<glam::DVec2> = (0..8).filter_map(|i| vp.project(o.transform.transform_point3(DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })))).collect();
                    Some(corners.iter().fold((glam::DVec2::splat(f64::INFINITY), glam::DVec2::splat(f64::NEG_INFINITY)), |(a, b), c| (a.min(*c), b.max(*c))))
                })
                .collect();
            let dialog = crate::ui_script::bounds_of("dialog");
            let mut grid: Vec<glam::DVec2> = (1..8).flat_map(|i| (1..8).map(move |j| glam::DVec2::new(size.x * i as f64 / 8.0, size.y * j as f64 / 8.0))).collect();
            grid.sort_by(|a, b| (*a - size * 0.5).length().total_cmp(&(*b - size * 0.5).length()));
            // Live's recorder's own pixel first when it is free here too, so a placement on empty space lands where
            // live's does (live 2736's bolt).
            let live = crate::ui_script::fixed_empty() - vp.origin();
            let live = glam::DVec2::new(f64::from(f32::from(live.x)), f64::from(f32::from(live.y)));
            if live.cmpge(glam::DVec2::ZERO).all() && live.cmplt(size).all() {
                grid.insert(0, live);
            }
            let free = grid.into_iter().find(|at| {
                let win = vp.origin() + point(px(at.x as f32), px(at.y as f32));
                let on_part = boxes.iter().any(|(min, max)| at.cmpge(*min - glam::DVec2::splat(10.0)).all() && at.cmple(*max + glam::DVec2::splat(10.0)).all());
                !on_part && !dialog.is_some_and(|b| b.dilate(noshape_ui::spaced(10.)).contains(&win))
            });
            let at = free.ok_or("no empty spot in the graphics area")?;
            return Ok(vp.origin() + point(px(at.x as f32), px(at.y as f32)));
        }
        let world = if let Some(w) = world {
            w
        } else if t.get("origin").is_some() {
            DVec3::ZERO
        } else if let Some(p) = t.get("world") {
            // A model point on empty space or a manipulator (live's workflow scenarios).
            mm(p).ok_or("world: a model point [x, y, z] mm")?
        } else if let Some(p) = t.get("sketch_point") {
            // No sketch here: live's recorder counts on the Top plane (hm1225-asm-bomclose).
            let at = |i: usize| p.get(i).and_then(Value::as_f64).map(|v| v * 1e-3).ok_or("sketch_point: [x, y] mm");
            DVec3::new(at(0)?, at(1)?, 0.0)
        } else if let Some(p) = ["face", "edge", "vertex"].iter().find_map(|k| t.get(*k)) {
            let local = mm(p).ok_or("a model point: [x, y, z] mm")?;
            match t.get("instance").and_then(Value::as_str) {
                Some(name) => {
                    let asm = self.assembly(cx).ok_or("no assembly")?;
                    let inst = asm.instances.iter().find(|i| i.name == name).ok_or_else(|| format!("no instance {name}"))?;
                    let pl = self.result.solved.placement(inst.id).unwrap_or(inst.placement);
                    glam::DQuat::from_array(pl.rotation) * local + DVec3::from(pl.translation)
                }
                None => local,
            }
        } else {
            return Err(format!("not a geometry target: {t}"));
        };
        let mut at = vp.project(world).ok_or("behind the camera")?;
        let size = vp.size();
        // (A point on empty space may be: live's box pressed above the canvas starts none, if358-asm-box-lr-all.)
        if t.get("world").is_none() && (at.x < 0.0 || at.y < 0.0 || at.x > size.x || at.y > size.y) {
            return Err(format!("{t} is outside the graphics area"));
        }
        // A triad handle as live's runner clicks it, between pixels (its projected point; a menu opened above it has
        // the pointer on its last row, live asm-triad-z-anti-align-with-z): ours on a whole pixel would be on the
        // menu's border.
        if t.get("triad").is_some() && (at.x + f64::from(f32::from(vp.origin().x))).fract().abs() < 1e-3 {
            at.x += 0.25;
        }
        Ok(vp.origin() + point(px(at.x as f32), px(at.y as f32)))
    }

    /// The pick under the resting pointer hasn't come back yet (the runner's press waits for it, as a hand does).
    pub fn ui_hover_settling(&self, cx: &App) -> bool {
        let vp = self.viewport.read(cx);
        vp.hover_pending() || !vp.hover_settled()
    }

    /// The state the ui-parity runner records after each step.
    pub fn ui_state(&self, cx: &App) -> Value {
        let Some(asm) = self.assembly(cx) else { return json!({ "error": "no assembly" }) };
        let placed: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
        // The edited mate's row is red while its dialog's title is (live mistake-asm-mate-one-connector s8: × on one
        // connector).
        let edit_failing = self.mate.as_ref().filter(|s| s.editing.is_some()).is_some_and(|s| s.dialog.read(cx).regen_error(cx).is_some());
        let mate_state = |m: &Mate| match self.result.mates.iter().find(|s| s.id == m.id) {
            _ if m.suppressed => "suppressed",
            _ if edit_failing && self.mate.as_ref().and_then(|s| s.editing) == Some(m.id) => "error",
            Some(s) if s.inactive => "suppressed",
            Some(s) if !s.ok => "error",
            _ => "ok",
        };
        let editing = self.mate.as_ref().and_then(|s| s.editing);
        let related = self.related_instances(cx);
        let relation_picks = self.relation_picks();
        let row = |name: &str, state: &str, selected: bool, editing: bool, related: bool, hidden: bool| json!({ "name": name, "state": state, "selected": selected, "editing": editing, "related": related, "hidden": hidden });
        // As the list draws them: the assembly's own row, the Origin, the
        // top-level instances (a pattern's or a folder's row where its first
        // instance is), then "Mate features (n)" and its rows by creation.
        let tab = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        // The root row is selected while the whole assembly is checked for interference (live asm-root-menu-check-interference).
        let root = self.ui.interference.as_ref().is_some_and(|d| d.whole);
        let origin_picked = self.ui.ps_in_context == Some(behaviors::PsOrigin::Origin);
        let mut rows: Vec<Value> = vec![row(&tab, "ok", root, false, false, false), row("Origin", "ok", origin_picked, false, false, false)];
        let mut placed_groups: HashSet<MateId> = HashSet::new();
        let pattern_state = |id: MateId| if self.result.pattern_errors.iter().any(|(p, _)| *p == id) { "error" } else { "ok" };
        // The pattern whose dialog is open: its row selected and edited (live asm42-linear-pattern-edit-later s28).
        let pattern_edited = |id: MateId| self.pattern.as_ref().is_some_and(|p| p.editing == Some(id));
        let tangent = self.tangent_part(cx);
        let instance_rows = |i: &Instance, rows: &mut Vec<Value>| {
            // Related through a selected mate (live: a selected row alone isn't).
            // (A pattern's other field active: its Instances aren't the selection, live asm-linear-pattern-commit.)
            let selected = (self.selected.contains(&i.id) && !self.pattern.as_ref().is_some_and(|p| p.active.is_some()))
                // (Its pick's instance instead: Direction on an edge of Part 1 selects Part 1's row.)
                // (Not a Mirror plane's: a mate connector, live 64.)
                || self.pattern.as_ref().filter(|p| p.kind != PatternDialogKind::Mirror).and_then(|p| p.active.and_then(|k| [&p.axis, &p.axis2, &p.axis3].get(k).and_then(|a| a.as_ref()))).is_some_and(|c| c.instance == i.id)
                // (Replicate's scope field: the instances picked into it, live asm-replicate-parts-block-ok s6.)
                || self.pattern.as_ref().filter(|p| p.kind == PatternDialogKind::Replicate && p.active == Some(2)).is_some_and(|p| p.scope_refs.iter().any(|r| r.instance == i.id))
                || self.ui.group.as_ref().is_some_and(|(_, ids)| ids.contains(&i.id))
                || matches!(&self.ui.dynamic_suppression, Some((super::props::DynTarget::Instance(x), _, _)) if *x == i.id)
                || self.mc_picks().iter().any(|c| c.instance == i.id)
                || tangent == Some(i.id);
            // (Dynamically suppressed too: the evaluation's node, live asm-menu-add-expression.)
            let suppressed = i.suppressed || self.result.node(&[i.id]).is_some_and(|n| n.suppressed);
            // (Red when its part no longer resolves, as the list draws it: live asm26-broken-suppress s36.)
            let failing = self.result.node(&[i.id]).is_some_and(|n| n.error.is_some());
            rows.push(row(&i.name, if suppressed { "suppressed" } else if failing { "error" } else { "ok" }, selected, false, related.contains(&i.id), i.hidden));
            if let Some(n) = self.result.node(&[i.id]) {
                self.nested_state_rows(n, rows, cx);
            }
        };
        // The mate whose dialog is open too (live asm-mate-menu-edit, asm-mate-edit-escape).
        let mate_selected = |id: MateId| self.selected_mate == Some(id) || (self.selected_mate.is_some() && self.ui.more_mates.contains(&id)) || self.ui.np_driver.as_ref().is_some_and(|d| d.mates.contains(&id)) || relation_picks.contains(&id) || editing == Some(id);
        let mate_row = |m: &Mate| row(&m.name, mate_state(m), mate_selected(m.id), editing == Some(m.id), mate_selected(m.id), m.hidden || !self.show_mates);
        for i in &asm.instances {
            if let Some(p) = asm.generated_by(i.id) {
                if placed_groups.insert(p.id) {
                    rows.push(row(&p.name, if p.suppressed { "suppressed" } else { pattern_state(p.id) }, pattern_edited(p.id), pattern_edited(p.id), self.pattern_related(p.id, asm), false));
                    // Opened: its copies, then its own Mate features (live rp517-copy-row-tip s12).
                    if self.expanded.contains(&vec![InstanceId(p.id.0)]) {
                        p.generated.iter().filter_map(|g| asm.instance(g.instance)).for_each(|c| instance_rows(c, &mut rows));
                        let mates: Vec<&Mate> = asm.pattern_mates(p).collect();
                        if !mates.is_empty() && self.ui.filter.is_empty() {
                            rows.push(row(&format!("Mate features ({})", mates.len()), "ok", false, false, false, false));
                            if self.expanded.contains(&vec![InstanceId(p.id.0), MATE_FEATURES_COLLAPSED]) {
                                rows.extend(mates.into_iter().map(&mate_row));
                            }
                        }
                    }
                }
                continue;
            }
            if let Some(f) = asm.folder_of_instance(i.id) {
                if placed_groups.insert(f.id) {
                    rows.push(row(&format!("{} ({})", f.name, f.instances.len()), "ok", false, false, false, false));
                }
                if !self.expanded.contains(&vec![InstanceId(f.id.0)]) {
                    continue;
                }
            }
            instance_rows(i, &mut rows);
        }
        // Patterns with no copies go last, as the list draws them (live mistake-asm-replicate-no-other-hole).
        for p in asm.patterns.iter().filter(|p| !placed_groups.contains(&p.id)) {
            rows.push(row(&p.name, if p.suppressed { "suppressed" } else { pattern_state(p.id) }, pattern_edited(p.id), pattern_edited(p.id), false, false));
        }
        if let Some(p) = self.pattern.as_ref().filter(|p| p.editing.is_none()) {
            let ok = self.pattern_from_session(p, cx).is_ok() && !super::panels::mirror_pending(p) && !matches!(p.preview, Some(Err(_)));
            rows.push(row(&p.name, if ok { "ok" } else { "error" }, true, true, self.scope_on_copy(asm), false));
        }
        // A connector that failed to resolve is red (live mistake-asm-mate-connector-realign-edge: realigned to another
        // instance's edge).
        let connector_failed = |id: MateId| self.result.connectors.iter().any(|c| c.id == id && c.message.is_some());
        let in_dialog: Vec<MateId> = self.mate_dialog_connectors(cx).into_iter().map(|(id, _)| id).collect();
        let mut items: Vec<(MateId, Value)> = asm.connectors.iter().map(|c| (c.id, row(&c.name, if connector_failed(c.id) { "error" } else { "ok" }, mate_selected(c.id) || in_dialog.contains(&c.id), false, false, c.hidden))).collect();
        items.extend(asm.mates.iter().filter(|m| asm.mate_generated_by(m.id).is_none()).map(|m| (m.id, mate_row(m))));
        items.extend(asm.relations.iter().map(|r| (r.id, row(&r.name, "ok", mate_selected(r.id), false, mate_selected(r.id), false))));
        // A group holding two instances a mate joins is red (live asm41-hinge-then-group s17).
        items.extend(asm.groups.iter().map(|g| (g.id, row(&g.name, if mated_pair(asm, &g.instances) { "error" } else { "ok" }, mate_selected(g.id), false, mate_selected(g.id), g.hidden || !self.show_mates))));
        items.sort_by_key(|(id, _)| id.0);
        // A new mate's row while its dialog is open: selected, red until both connectors are picked.
        let new_mate = self.mate.as_ref().filter(|m| m.editing.is_none()).map(|m| m.dialog.read(cx)).filter(|d| !asm.mates.iter().any(|m| m.id == d.id));
        // Live: related (with the folder) once a connector is picked; a Tangent's picked faces never relate it
        // (asm41-tangent s3).
        let picked = new_mate.is_some_and(|d| (d.a.is_some() || d.b.is_some()) && d.mate_type() != MateType::Tangent);
        if let Some(d) = new_mate {
            // Red as the list draws it (its regeneration error too: live errors-1123 mates, a Tangent that fights).
            let ok = d.a.is_some() && d.b.is_some() && !d.same_instance() && d.regen_error(cx).is_none();
            items.push((d.id, row(&d.name, if ok { "ok" } else { "error" }, true, true, picked, !self.show_mates)));
        }
        // A new relation, mate connector or group: its row while its dialog is open (live: selected, red until it has
        // what it needs; a group hidden as the mates are).
        if let Some(r) = self.relation.as_ref().filter(|r| r.editing.is_none()) {
            items.push((MateId(u64::MAX), row(&self.relation_name(cx), if r.a.is_some() && (r.b.is_some() || r.kind == RelationType::Screw) { "ok" } else { "error" }, true, true, false, false)));
        }
        if let Some(m) = self.mc.as_ref().filter(|s| !s.editing && s.for_mate.is_none() && !asm.connectors.iter().any(|c| c.id == s.id)) {
            items.push((m.id, row(&m.name, if m.on.is_some() && m.pending_error().is_none() && !connector_failed(m.id) { "ok" } else { "error" }, true, true, false, false)));
        }
        if let Some((_, members)) = self.ui.group.as_ref().filter(|g| g.0.is_none()) {
            let ok = (!members.is_empty() || !self.ui.group_patterns.is_empty()) && !mated_pair(asm, members);
            items.push((MateId(u64::MAX - 1), row(&asm.next_feature_name("Group"), if ok { "ok" } else { "error" }, true, true, false, !self.show_mates)));
        }
        // A selected connector relates the folder, not its own row (live msa436-mate-connector-face s10).
        let folder_related = self.selected_mate.is_some_and(|id| asm.mates.iter().any(|m| m.id == id) || asm.connectors.iter().any(|c| c.id == id)) || picked || self.ui.np_driver.is_some() || !relation_picks.is_empty() || editing.is_some();
        let items_len = items.len();
        rows.push(row(&format!("Mate features ({items_len})"), "ok", false, false, folder_related, false));
        if !self.expanded.contains(&vec![MATE_FEATURES_COLLAPSED]) {
            for (id, r) in items {
                // An expanded mate's implicit connectors under it, hidden as it is.
                let children = asm.mate(id).filter(|_| self.ui.expanded_mates.contains(&id)).map_or(0, |m| m.connectors().filter(|c| c.connector.is_none() && !c.is_origin()).count());
                let hidden = r["hidden"].as_bool().unwrap_or(false);
                rows.push(r);
                rows.extend((0..children).map(|_| row("Mate connector", "ok", false, false, false, hidden)));
            }
        }
        // Filtered by name, as the list draws it (tree mode, live asm-instance-filter): the assembly's row, the
        // instances and mate features that pass, "Mate features (n)" only over some, then "..." for those hidden.
        if !self.ui.filter.is_empty() && !self.ui.filter_flat {
            use noshape_model::assembly::ops::RowKind;
            let instance_ok = |i: &Instance| self.instance_passes(i, self.result.node(&[i.id]), cx);
            let feature_ok = |name: &str| {
                let kind_of = || -> Option<(RowKind, bool, bool)> {
                    if let Some(m) = asm.mates.iter().find(|m| m.name == name) {
                        return Some((RowKind::Mate, m.suppressed, m.hidden));
                    }
                    if let Some(c) = asm.connectors.iter().find(|c| c.name == name) {
                        return Some((RowKind::Connector, c.suppressed, c.hidden));
                    }
                    if let Some(r) = asm.relations.iter().find(|r| r.name == name) {
                        return Some((RowKind::Relation, r.suppressed, false));
                    }
                    asm.groups.iter().find(|g| g.name == name).map(|g| (RowKind::Group, g.suppressed, false))
                };
                kind_of().is_some_and(|(k, suppressed, hidden)| self.feature_passes(k, name, false, suppressed, hidden, false))
            };
            let tops: Vec<&Instance> = asm.instances.iter().filter(|i| asm.generated_by(i.id).is_none()).collect();
            let shown_instances: Vec<&Instance> = tops.iter().copied().filter(|i| instance_ok(i)).collect();
            let mate_names: Vec<String> = rows.iter().skip_while(|r| !r["name"].as_str().is_some_and(|n| n.starts_with("Mate features ("))).skip(1).filter_map(|r| r["name"].as_str().map(str::to_string)).filter(|n| feature_ok(n)).collect();
            let all_mates = asm.connectors.len() + asm.mates.len() + asm.relations.len() + asm.groups.len();
            let mut filtered = vec![rows[0].clone()];
            filtered.extend(rows.iter().filter(|r| shown_instances.iter().any(|i| r["name"] == i.name.as_str())).cloned());
            if !mate_names.is_empty() {
                filtered.push(row(&format!("Mate features ({})", items_len), "ok", false, false, folder_related, false));
                filtered.extend(rows.iter().filter(|r| r["name"].as_str().is_some_and(|n| mate_names.iter().any(|m| m == n))).cloned());
            }
            if shown_instances.len() < tops.len() || mate_names.len() < all_mates {
                filtered.push(row("...", "ok", false, false, false, false));
            }
            rows = filtered;
        }
        // A transform as live's occurrences give it: 16 numbers, row-major,
        // the translation in mm (rounded to 1e-6).
        let transform = |p: &Placement| {
            let m = glam::DMat4::from_rotation_translation(glam::DQuat::from_array(p.rotation), glam::DVec3::from(p.translation));
            let r = |x: f64| (x * 1e6).round() / 1e6;
            (0..4).flat_map(|row| (0..4).map(move |col| (row, col))).map(|(row, col)| r(m.col(col)[row] * if col == 3 && row < 3 { 1e3 } else { 1.0 })).collect::<Vec<f64>>()
        };
        // As drawn (live's recorder reads the viewer since 11-28: asm26-hinge-*, fastened-infer-*). `restTransform` is
        // what REST gave older recordings where it differs: a new mate's preview once both connectors are picked on two
        // free instances (asm-import-step-slider-pin-on-r4-fillet-ok s16); onto a fixed one, and a Fastened's, only at
        // ✓ (ps125: planar-offset-flip-ok, revolute-limits-values-ok s3, 16 more); an edited mate's isn't stored yet.
        let onto_fixed = |mate: Option<noshape_model::assembly::Mate>| mate.is_some_and(|m| [m.a.instance, m.b.instance].iter().any(|id| asm.instance(*id).is_some_and(|i| i.fixed)));
        let hidden = self
            .mate
            .as_ref()
            .filter(|m| m.editing.is_some() || m.dialog.read(cx).mate_type() == MateType::Fastened || onto_fixed(m.dialog.read(cx).to_mate(cx)))
            .map(|m| &m.opened_at);
        // What the open Insert dialog inserted is listed from the row's click, a second copy of a part too (live's
        // recorder reading the page: mistake-asm-import-step-insert-cancel s8, asm-insert-spline-part-ok s3 "Part 1 <2>",
        // asm-insert-place-twice-ok s3 retaken 11-29).
        // One on the pointer is at identity there until the pointer moves over the graphics area (live
        // asm-insert-place-twice-ok s3), then where it follows the pointer (asm41-insert-drop-fastened s6).
        let identity = Placement { translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0] };
        let on_pointer = |i: &noshape_model::assembly::Instance| (!self.ui.place_moved && self.placing.as_ref().is_some_and(|ids| ids.contains(&i.id))).then_some(&identity);
        // (A suppressed instance isn't among them, nor a suppressed pattern's copy: live asm43-suppress s3,
        // rp133-suppress s24.)
        // (A pattern being edited lists the copies of its preview: live rp133-reedit-individual s26, s30.)
        let edited = self.pattern.as_ref().and_then(|s| s.editing).zip(self.effective(cx));
        let copy_gone = |i: &noshape_model::assembly::Instance| edited.as_ref().is_some_and(|(id, now)| asm.generated_by(i.id).is_some_and(|p| p.id == *id) && now.0.instance(i.id).is_none());
        let copy_off = |i: &noshape_model::assembly::Instance| asm.patterns.iter().any(|p| p.suppressed && p.generated.iter().any(|g| g.instance == i.id));
        let instances: Vec<Value> = asm
            .instances
            .iter()
            .filter(|i| !i.suppressed && !copy_off(i) && !copy_gone(i))
            .map(|i| {
                let at = on_pointer(i).or_else(|| placed.get(&i.id)).unwrap_or(&i.placement);
                // Where an exploded view shows it (live ex135: a held explode drag, the step after it).
                let exploded = self.exploded_move(i.id).map(|m| frame_to_placement(&m.mul(&placement_to_frame(at))));
                let drawn = transform(exploded.as_ref().unwrap_or(at));
                let rest = hidden
                    .map(|h| transform(on_pointer(i).or_else(|| h.get(&i.id)).unwrap_or(&i.placement)))
                    .or_else(|| exploded.is_some().then(|| transform(at)))
                    .filter(|r| *r != drawn);
                let mut v = json!({ "name": i.name, "fixed": i.fixed, "transform": drawn });
                if let Some(r) = rest {
                    v["restTransform"] = json!(r);
                }
                v
            })
            .collect();
        // As live's REST gives them: the mateType enum ("PIN_SLOT") and the feature status ("OK"; a suppressed mate's
        // too, asm-mate-menu-suppress).
        // (The mate being edited is committed as it was: OK while its dialog is red, live mistake-asm-mate-one-connector s8.)
        // (A mate a group holds both ends of stays OK there, its row red: live asm41-hinge-then-group s17.)
        let grouped = |m: &Mate| asm.groups.iter().any(|g| !g.suppressed && [m.a.instance, m.b.instance].iter().all(|i| g.instances.contains(i)));
        let rest_status = |m: &Mate| match mate_state(m) {
            "suppressed" => "OK".to_string(),
            "error" if edit_failing && editing == Some(m.id) => "OK".to_string(),
            "error" if grouped(m) => "OK".to_string(),
            s => s.to_uppercase(),
        };
        // Occurrences inside subassemblies, as live's REST lists them ("Sub <1> > Part 2 <1>"), placed in the world.
        // (A part occurrence's transform takes its Part Studio coordinates to the world: its instance's place.)
        let mut nested: Vec<Value> = Vec::new();
        fn walk(r: &noshape_model::assembly::eval::AssemblyResult, n: &InstanceNode, prefix: &str, out: &mut Vec<Value>, transform: &dyn Fn(&Placement) -> Vec<f64>) {
            for c in &n.children {
                let name = format!("{prefix} > {}", c.name);
                if let Some(o) = r.occurrences.iter().find(|o| o.path == c.path) {
                    out.push(json!({ "name": name, "fixed": c.fixed, "transform": transform(&Placement::from_dmat4(&o.transform)) }));
                }
                walk(r, c, &name, out, transform);
            }
        }
        for n in self.result.nodes.iter().filter(|n| n.path.len() == 1 && !n.children.is_empty()) {
            walk(&self.result, n, &n.name, &mut nested, &transform);
        }
        // A pattern's generated mates are its own, not features (live asm-replicate-parts-block-ok s8: Revolute 1 only).
        let mates: Vec<Value> = asm.mates.iter().filter(|m| asm.mate_generated_by(m.id).is_none()).map(|m| json!({ "name": m.name, "type": m.mate_type.name().to_uppercase().replace(' ', "_"), "status": rest_status(m) })).collect();
        // A mate selected in the list is a FEATURE (live), listed before the instances.
        let mates_selected = self.selected_mate.into_iter().chain(self.ui.more_mates.iter().copied().filter(|_| self.selected_mate.is_some()));
        // A mate held by Animate mate's or the Driving mate selector's field reads without an owner (live asm-mate-menu-animate,
        // asm-mate-menu-edit-driver-mate).
        let held: Vec<MateId> = self.anim.as_ref().map(|a| a.mate).into_iter().chain(self.ui.np_driver.iter().flat_map(|d| d.mates.iter().copied())).collect();
        // (A mate connector's row selects it the same way: live msa436-mate-connector-face s10.)
        let feature_name = |id: MateId| asm.mates.iter().find(|m| m.id == id).map(|m| m.name.clone()).or_else(|| asm.connectors.iter().find(|c| c.id == id).map(|c| c.name.clone()));
        let mut items: Vec<Value> = mates_selected.filter(|id| !held.contains(id)).filter_map(feature_name).map(|name| json!({ "kind": "FEATURE", "owner": name })).collect();
        items.extend(held.iter().map(|_| json!({ "kind": "FEATURE", "owner": null })));
        // A clicked face, edge or vertex is selected itself, owned by its part (live asm-face-menu-clear-selection: FACE of
        // "Part 2"; the instance's row highlights); an instance only when picked whole.
        // (A pattern's other field active: not its Instances' picks, live asm-linear-pattern-commit.)
        let other_pattern_field = self.pattern.as_ref().is_some_and(|p| p.active.is_some());
        let entities: Vec<(InstanceId, Value)> = self.ui.entity_sel.iter().filter(|_| !other_pattern_field).map(|(path, r)| {
            let kind = match r {
                Reference::Edge(_) => "EDGE",
                Reference::Vertex(_) => "VERTEX",
                _ => "FACE",
            };
            let owner = self.result.occurrences.iter().find(|o| &o.path == path).map(|o| o.body_name.clone());
            (path[0], json!({ "kind": kind, "owner": owner }))
        }).collect();
        // Check interference… of the whole assembly: its root is selected (live asm-root-menu-check-interference).
        if self.ui.interference.as_ref().is_some_and(|d| d.whole) {
            items.push(json!({ "kind": "INSTANCE", "owner": null }));
        }
        // Dynamic suppression's instance is selected while its panel is open (live asm-menu-add-expression).
        if let Some((super::props::DynTarget::Instance(id), _, _)) = &self.ui.dynamic_suppression
            && !self.selected.contains(id)
        {
            items.push(json!({ "kind": "INSTANCE", "owner": asm.instance(*id).map(|i| i.name.clone()) }));
        }
        // The Group dialog's members are selected (live asm-group-two-instances).
        let group: &[InstanceId] = self.ui.group.as_ref().map_or(&[], |(_, ids)| ids.as_slice());
        // A pattern's other field active: the selection is that field's pick, not the Instances (live
        // asm-linear-pattern-commit: none once Direction is clicked, then its edge).
        let pattern_field = self.pattern.as_ref().and_then(|p| p.active.map(|k| match k {
            0 => p.axis.is_some(),
            1 => p.axis2.is_some(),
            _ => p.axis3.is_some(),
        }));
        // Replicate's scope field: its picks (live asm-replicate-parts-block-ok s6: the part picked into it).
        let scope = self.pattern.as_ref().filter(|p| p.kind == PatternDialogKind::Replicate && p.active == Some(2)).map(|p| p.scope_refs.as_slice());
        if let Some(refs) = scope {
            items.extend(refs.iter().map(|r| {
                let kind = match &r.entity {
                    None => "INSTANCE",
                    Some(Reference::Edge(_)) => "EDGE",
                    Some(Reference::Vertex(_)) => "VERTEX",
                    Some(_) => "FACE",
                };
                // (A face or edge is owned by its part, as a clicked one: live rp133-indiv-one s13 "Part 1".)
                let owner = match &r.entity {
                    None => asm.instance(r.instance).map(|i| i.name.clone()),
                    Some(_) => self.result.occurrences.iter().find(|o| o.path.len() == 1 && o.top() == r.instance).map(|o| o.body_name.clone()),
                };
                json!({ "kind": kind, "owner": owner })
            }));
        } else if pattern_field == Some(true) {
            items.push(json!({ "kind": null, "owner": null }));
        }
        // Picks in click order: a whole instance before the entities of instances picked after it (live
        // msa436-instance-row s4: the row, then the face).
        let at = |id: InstanceId| self.selected.iter().position(|s| *s == id).unwrap_or(usize::MAX);
        let mut wholes: Vec<(usize, Value)> = asm.instances.iter().filter(|i| pattern_field.is_none() && (self.selected.contains(&i.id) || group.contains(&i.id)) && !self.ui.entity_sel.iter().any(|(p, _)| p[0] == i.id)).map(|i| (at(i.id), json!({ "kind": "INSTANCE", "owner": i.name }))).collect();
        wholes.sort_by_key(|(k, _)| *k);
        let mut wholes = wholes.into_iter().peekable();
        for (top, v) in entities {
            while let Some((_, w)) = wholes.next_if(|(k, _)| *k < at(top)) {
                items.push(w);
            }
            items.push(v);
        }
        items.extend(wholes.map(|(_, w)| w));
        // Origin of new Part Studio's pick is selected (live in-context-*: the Origin a FEATURE with its id).
        match self.ui.ps_in_context {
            Some(behaviors::PsOrigin::Origin) => items.push(json!({ "kind": "FEATURE", "owner": null, "id": "Origin" })),
            Some(behaviors::PsOrigin::Connector(_)) => items.push(json!({ "kind": "FEATURE", "owner": null })),
            // The assembly origin selected: the same item (live asm-hover-matrix-1128 s6c: "Origin", no owner).
            _ if self.ui.origin_selected => items.push(json!({ "kind": "FEATURE", "owner": null, "id": "Origin" })),
            _ => {}
        }
        // The Mate connector dialog's picked entities are selected, owned by their part (live asm-mate-connector-on-face:
        // FACE of "Part 2").
        {
            items.extend(self.mc_picks().into_iter().map(|c| self.pick_item(c)));
        }
        // A mate dialog's picked connectors are selected (live: implicit mate connector FEATUREs); Tangent's entities
        // are its own, the second one only (live asm-tangent-mate-pin-side: none after the first, the FACE after it).
        if let Some(d) = self.mate.as_ref().map(|s| s.dialog.read(cx)) {
            if d.picks_entities() {
                items.extend(d.b.iter().map(|c| self.pick_item(c)));
            } else {
                // A named connector is owned by itself (live asm40-mc-front-face s15: "Mate connector 1").
                let name = |c: &noshape_model::assembly::MateConnectorRef| c.connector.and_then(|id| asm.connectors.iter().find(|m| m.id == id)).map(|m| m.name.clone());
                items.extend([&d.a, &d.b].into_iter().flatten().map(|c| json!({ "kind": "FEATURE", "owner": name(c) })));
            }
        }
        // A relation dialog's picked mates are selected (live asm43-gear-ratio1 s42: FEATURE of "Revolute 1").
        if let Some(r) = self.relation.as_ref() {
            items.extend([r.a, r.b].into_iter().flatten().filter_map(|id| asm.mates.iter().find(|m| m.id == id)).map(|m| json!({ "kind": "FEATURE", "owner": m.name })));
        }
        let mut dialogs: Vec<Value> = self
            .mate
            .as_ref()
            .map(|s| {
                let d = s.dialog.read(cx);
                let complete = d.a.is_some() && d.b.is_some() && !d.same_instance();
                json!({
                    "title": d.name, "titleState": if d.regen_error(cx).is_none() { "ok" } else { "error" }, "kind": "feature", "tabs": [],
                    "fields": d.ui_fields(cx),
                    "error": null, "ok": if !d.instance_lost && d.crossed_limits().is_empty() && (complete || d.touched || d.can_accept(cx)) { "enabled" } else { "disabled" }
                })
            })
            .into_iter()
            .collect();
        dialogs.extend(self.other_dialogs(cx));
        dialogs.extend(self.ui.input_dialog.as_ref().map(|(d, _)| d.read(cx).ui_state(cx)));
        // A modal (Properties…, Instance properties…), as the Part Studio records one.
        let modal = crate::ui_script::open_dialog().filter(|d| d["kind"] == "modal");
        dialogs.extend(modal.clone());
        let dialog = dialogs.last().cloned();
        // As live's recorder reads it: a modal holds the keyboard ("other"), a row being renamed is its input, else
        // the open dialog's active query field (with the dialog's title).
        let input = |label: Option<&str>, st: &Entity<InputState>| {
            let mut f = crate::ui_script::field_focus(label.unwrap_or(""), st.read(cx));
            if label.is_none() {
                f["label"] = Value::Null;
            }
            f
        };
        let rename = self.ui.rename.as_ref().map(|(_, st, _)| input(None, st))
            .or_else(|| self.ui.dynamic_suppression.as_ref().map(|(_, st, _)| input(Some("Unsuppressed if"), st)))
            .or_else(|| self.ui.folder_name.as_ref().map(|f| input(None, &f.input)))
            .or_else(|| self.ui.ds_name.as_ref().filter(|_| self.ui.display_states && !self.ui.ds_name_let_go).map(|st| input(None, st)))
            .or_else(|| self.ui.input_dialog.as_ref().and_then(|(d, _)| d.read(cx).focused_field(cx)).map(|(label, st)| crate::ui_script::field_focus(label, st)))
            // A configuration table cell being typed in: live's recorder reads a bare input (live2 2208).
            .or_else(|| self.ui.cfg_edit.as_ref().map(|e| {
                let mut f = input(None, &e.input);
                f["kind"] = json!("other");
                f
            }));
        let active_field = || {
            // (A dialog with only ✕, Interference detection or Animate mate, keeps no field focused: live.)
            dialog.as_ref().filter(|d| d["kind"] == "feature" && d.get("ok").is_some()).and_then(|d| {
                // (Origin of new Part Studio's field takes picks without the keyboard: live asm-create-part-studio-in-context;
                // nor does Mass and section properties' Instances field: live mass-properties-asm-two-instances.)
                let f = d["fields"].as_array()?.iter().find(|f| f["kind"] == "query" && f["active"] == true && d["title"] != "Origin of new Part Studio" && d["title"] != "Replace instance" && d["title"] != "Mass and section properties")?;
                Some(json!({ "kind": "field", "label": f["label"], "dialog": d["title"] }))
            })
        };
        let focus = match &modal {
            Some(d) => Some(match d.get("focus") {
                Some(f) => json!({ "kind": "other", "label": null, "text": f["text"], "selection": f["selection"], "all": f["all"] }),
                None => json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false }),
            }),
            None => rename,
        };
        // (A configuration table's selected cell too: live hm1231-asm-cfgclick s15.)
        let focus = focus.or_else(|| (self.ui.panel_focus || self.ui.cfg_framed.is_some()).then(|| json!({ "kind": "other", "label": null, "text": null, "selection": null, "all": false })));
        // The Insert dialog's search box: an unlabelled field (live asm-insert-search).
        let focus = focus.or_else(|| {
            self.ui.insert_search.as_ref().filter(|_| self.insert_open && self.ui.insert_search_focused).map(|st| {
                let mut f = crate::ui_script::field_focus("", st.read(cx));
                f["label"] = Value::Null;
                f
            })
        });
        // The instance list's Filter by name box (live asm-instance-filter: "filter", its text).
        let focus = focus.or_else(|| {
            self.ui.filter_input.as_ref().filter(|_| self.ui.filter_focused).map(|st| {
                let mut f = crate::ui_script::field_focus("Filter by name", st.read(cx));
                f["kind"] = json!("filter");
                f["label"] = Value::Null;
                f
            })
        });
        // A mate's offset box or a relation's value field with the keyboard (live asm-fastened-offset: the box,
        // unlabelled; asm-screw-relation-distance: "Distance per revolution").
        let focus = focus.or_else(|| {
            let title = dialog.as_ref().map(|d| d["title"].clone()).unwrap_or(Value::Null);
            // (A mate connector's Move boxes too: live asm-mate-connector-move-offset.)
            // (Its Rotation angle by name: live asm-mate-connector-rotate-x-45-ok s8.)
            let mc_box = self.mc.as_ref().and_then(|m| m.inputs.iter().position(|q| q.read(cx).is_focused()).map(|i| (m.inputs[i].read(cx).state().clone(), (i == 3).then_some("Rotation angle"))));
            let offset = self.mate.as_ref().and_then(|m| m.dialog.read(cx).focused_offset(cx).map(|st| (st, m.dialog.read(cx).focused_offset_label(cx))));
            // (The Explode step's Distance or Rotation angle: live ex135-fixed-part s13.)
            let step = self.step_edit.as_ref().filter(|s| s.value.read(cx).is_focused()).map(|s| (s.value.read(cx).state().clone(), Some(if s.rotation { "Rotation angle" } else { "Distance" })));
            let mut f = if let Some((st, label)) = offset.or(mc_box).or(step) {
                let mut f = input(None, &st);
                f["label"] = json!(label);
                f
            } else {
                let r = self.relation.as_ref().filter(|r| r.ratio_focused)?;
                input(Some(noshape_ops::assembly::relation_value_label(r.kind)), &r.ratio)
            };
            f["dialog"] = title;
            Some(f)
        });
        // The Reference manager's row checkbox or ⎇ a click left with the keyboard (live ver-linked-selective-update).
        let focus = focus.or_else(|| {
            self.ui.ref_manager.as_ref().and_then(|m| m.focus).map(|tag| match tag {
                "checkbox" => json!({ "kind": "field", "tag": "checkbox", "label": null, "text": null, "selection": null, "all": false }),
                _ => json!({ "kind": "field", "tag": tag, "label": null }),
            })
        });
        // (The flip icon has no label: live's recorder reads an osc-svg-icon, label null.)
        // (Replicate's open match list: its unlabelled search input, live rp133-peek1 s5.)
        let checkbox_focus = self.ui.checkbox_focus.or_else(|| (self.pattern.is_some() && self.replicate_select.read(cx).is_open()).then_some(""));
        let focus = focus.or_else(|| checkbox_focus.zip(dialog.as_ref()).map(|(label, d)| json!({ "kind": "field", "label": if label.is_empty() { Value::Null } else { json!(label) }, "dialog": d["title"] })));
        // A pattern's number field with the keyboard, by its label (live asm-linear-pattern-commit: "Distance",
        // "Instance count", as typed).
        let focus = focus.or_else(|| {
            let s = self.pattern.as_ref()?;
            let circular = s.kind == PatternDialogKind::Circular;
            let fields = [(if circular { "Angle" } else { "Distance" }, &s.distance), ("Instance count", &s.count), ("Distance", &s.distance2), ("Instance count", &s.count2), ("Distance", &s.distance3), ("Instance count", &s.count3)];
            let (label, q) = fields.into_iter().find(|(_, q)| q.read(cx).is_focused())?;
            let mut f = input(Some(label), q.read(cx).state());
            f["dialog"] = dialog.as_ref().map(|d| d["title"].clone()).unwrap_or(Value::Null);
            Some(f)
        });
        // A right-clicked number field, then the page once its Configure is picked (live asm-pattern-field-configure).
        let focus = focus.or_else(|| self.ui.keyboard_away.then(|| json!({ "kind": "none" })));
        let focus = focus.or_else(|| {
            self.ui.number_focus.as_ref().zip(dialog.as_ref()).map(|((label, st), d)| {
                let mut f = input(Some(label), st);
                f["dialog"] = d["title"].clone();
                f
            })
        });
        // (The Mate connector dialog's field keeps no keyboard after a viewport pick: live asm-mate-connector-on-face.)
        let step_focus = self.step_edit.as_ref().map_or(super::StepFocus::Field, |s| s.focus);
        let focus = focus.or_else(|| (step_focus == super::StepFocus::Kind).then(|| json!({ "kind": "field", "label": null, "text": "", "selection": [0, 0], "all": false, "dialog": dialog.as_ref().map(|d| d["title"].clone()) })));
        let focus = focus.or_else(|| if step_focus == super::StepFocus::Field && self.mate.is_none() && !self.mc.as_ref().is_some_and(|m| m.picked) { active_field() } else { None });
        // [ › Measure: its selection field has the keyboard, as the Part Studio's (live asm-measure-face-cylinder-panel).
        let focus = focus.or_else(|| self.ui.measure.as_ref().map(|_| json!({ "kind": "field", "label": "Select entities to measure", "text": null, "selection": null, "all": false })));
        // The Driving mate selector's box has the keyboard (live asm-mate-menu-edit-driver-mate).
        let focus = focus.or_else(|| self.ui.np_driver.as_ref().map(|_| json!({ "kind": "field", "label": "Mates to drive positions", "dialog": "Driving mate selector" })));
        // The mate dialog's query box has the focus while it takes picks (live: field "Mate connectors").
        let focus = focus.or_else(|| self.mate.as_ref().map(|s| s.dialog.read(cx)).filter(|d| d.active.is_some() && self.ui.mate_field_focus).map(|d| json!({ "kind": "field", "label": if matches!(d.mate_type(), MateType::Tangent) { "Face, edge or vertex" } else if d.mate_type() == MateType::Width { "Tab mate connector(s)" } else { "Mate connectors" } }))).unwrap_or_else(|| json!({ "kind": "none" }));
        let history = self.history_state(cx);
        // An open modal's info line first, as live's recorder reads the page (asm-config-input-menu-input-propagation).
        let page = self.message.as_ref().map(|(_, m)| crate::doc_model::notice_text(&self.doc, m.clone(), cx));
        // The Insert dialog's ✕ bubble (live mistake-asm-import-step-insert-cancel s11).
        let page = page.or_else(|| self.ui.cancelled.as_ref().map(|c| format!("{} Restore", c.message)));
        let page = page.or_else(|| self.panel_info_and_toast(cx));
        // Mass and section properties' no-material bubble (live mass-properties-asm-two-instances s3).
        let page = page.or_else(|| self.ui.mass.as_ref().filter(|m| m.warning_shown).map(|_| super::mass::NO_MATERIAL.to_string()));
        let page = page.or_else(|| self.ui.interference.as_ref()?.message.map(|(_, m)| m.to_string()));
        let message = match (modal.as_ref().and_then(|d| d["info"].as_str()), page) {
            (Some(info), Some(m)) => Some(format!("{info} / {m}")),
            (Some(info), None) => Some(info.to_string()),
            (None, m) => m,
        };
        json!({
            "focus": focus,
            "dialog": dialog,
            "dialogs": dialogs,
            // An open menu (a row's, the graphics area's): its rows, as the Part Studio's.
            "list": crate::os_menu::ui_state(cx).or_else(|| self.ui.ctx_menu.as_ref().and_then(|(_, m, _)| crate::os_menu::menu_state(m, cx))).or_else(crate::ui_script::open_list).or_else(|| self.ui_select_other_list(cx)),
            "selection": { "count": items.len(), "items": items },
            "features": { "rows": rows, "rollbackAfter": null },
            "parts": [],
            "message": message,
            "undo": { "undo": history.0, "redo": history.1 },
            "sketch": null,
            "camera": self.viewport.read(cx).ui_camera_state(),
            "variables": self.ui_config_variables(cx),
            "configurations": self.ui_configurations(cx),
            "assembly": { "instances": instances.into_iter().chain(nested).collect::<Vec<_>>(), "mates": mates }
        })
    }
}

impl AssemblyView {
    /// `variables`: the Configurations panel's tables as live's recorder reads them, as a Part Studio's (live
    /// hm1230-asm-cfgvarbox4: "Part 1 <2> › Unsuppressed", a value per row).
    fn ui_config_variables(&self, cx: &App) -> Value {
        use noshape_model::configuration::ConfigInputKind as K;
        let open = self.panel == Some(super::SidePanel::Configurations);
        let configuration = open.then(|| {
            let cfg = self.asm_configuration(cx);
            let typed = |key: &str| self.ui.cfg_edit.as_ref().filter(|e| e.key == key).map(|e| e.input.read(cx).value().to_string());
            let input_state = |i: &noshape_model::configuration::ConfigInput| {
                let shown = cfg.value_of(&self.ui.config_values, &i.id);
                let mut v = match &i.kind {
                    K::List { options, default } => {
                        let name = |id: &str| options.iter().find(|o| o.id == id).map(|o| typed(&format!("opt-{}-{id}", i.id)).unwrap_or_else(|| o.name.clone()));
                        let columns: Vec<_> = cfg.configured.iter().enumerate().filter(|(_, c)| c.input == i.id).collect();
                        let cell = |ci: usize, c: &noshape_model::assembly::config::AsmConfiguredParam, row: &str| match c.values.get(row) {
                            Some(ParamValue::Bool(b)) => json!(b),
                            Some(ParamValue::Expr(e)) => json!(typed(&format!("cv-{ci}-{row}")).unwrap_or_else(|| e.text.clone())),
                            Some(ParamValue::Text(t) | ParamValue::Enum(t)) => json!(self.cfg_option_name(c, t, cx)),
                            _ => Value::Null,
                        };
                        let values: Vec<Vec<Value>> = options.iter().map(|o| columns.iter().map(|(ci, c)| cell(*ci, c, &o.id)).collect()).collect();
                        let header = |c: &noshape_model::assembly::config::AsmConfiguredParam| {
                            let (target, param) = self.cfg_column_names(c.target, &c.param, cx);
                            format!("{target} › {param}")
                        };
                        json!({
                            "kind": "list",
                            "default": name(default),
                            "shown": shown.as_deref().and_then(name),
                            "rows": options.iter().map(|o| name(&o.id)).collect::<Vec<_>>(),
                            "columns": columns.iter().map(|(_, c)| header(c)).collect::<Vec<_>>(),
                            "values": values,
                        })
                    }
                    K::Checkbox { default } => json!({ "kind": "checkbox", "default": default, "shown": shown.map(|v| v == "true"), "rows": [] }),
                    K::Variable { default, .. } => json!({ "kind": "variable", "default": default.text, "shown": default.text, "rows": [] }),
                    K::Text { default } => json!({ "kind": "text", "default": default, "shown": shown, "rows": [] }),
                };
                v["name"] = json!(i.name);
                v
            };
            cfg.inputs.iter().map(input_state).collect::<Vec<_>>()
        });
        json!({ "tables": [], "configuration": configuration, "insert_into_all": null, "configuration_panel": open, "help": null })
    }

    /// `configurations`: the Configurations box's rows, as a Part Studio's (live hm1228-asm-insert-cfgvar: "len", 20 mm).
    fn ui_configurations(&self, cx: &App) -> Value {
        use noshape_model::configuration::ConfigInputKind as K;
        let cfg = self.asm_configuration(cx).inputs_only();
        if cfg.inputs.is_empty() {
            return Value::Null;
        }
        let (shown, _) = cfg.visibility(&self.ui.config_values);
        let row = |i: &noshape_model::configuration::ConfigInput| {
            let value = cfg.value_of(&self.ui.config_values, &i.id);
            let typed = || self.ui.cfg_fields.shown(&i.id, cx);
            let (kind, value) = match &i.kind {
                K::List { options, .. } => ("list", json!(value.and_then(|id| options.iter().find(|o| o.id == id).map(|o| o.name.clone())))),
                K::Checkbox { .. } => ("checkbox", json!(value.map(|v| v == "true"))),
                K::Variable { .. } => ("variable", json!(typed().or(value))),
                K::Text { .. } => ("text", json!(typed().or(value))),
            };
            json!({ "label": i.name, "kind": kind, "value": value })
        };
        let rows: Vec<Value> = cfg.inputs.iter().zip(&shown).filter(|(_, v)| v.visible).map(|(i, _)| row(i)).collect();
        json!(rows)
    }

    /// The Mate connector dialog's entities picked in the graphics (not an instance origin it opened with: live
    /// asm-menu-connector-at-origin selects nothing).
    /// The Select other popup as live's recorder lists it too (asm-face-menu-select-other 11-26: "select-other", its
    /// rows; the bold one isn't read as highlighted).
    fn ui_select_other_list(&self, cx: &App) -> Option<Value> {
        let (rows, _, _) = self.ui.select_other.as_ref()?;
        let rows: Vec<String> = rows.iter().map(|r| self.select_other_label(r, cx)).collect();
        Some(json!({ "kind": "select-other", "rows": rows, "highlighted": null }))
    }

    /// A picked face, edge or vertex as the state's selection item: its kind and its part.
    fn pick_item(&self, c: &MateConnectorRef) -> Value {
        let r = match &c.reference {
            Reference::Implicit { on, .. } => &**on,
            r => r,
        };
        let kind = match r {
            Reference::Edge(_) => "EDGE",
            Reference::Vertex(_) => "VERTEX",
            _ => "FACE",
        };
        let path: Vec<InstanceId> = std::iter::once(c.instance).chain(c.path.iter().copied()).collect();
        json!({ "kind": kind, "owner": self.result.occurrences.iter().find(|o| o.path == path).map(|o| o.body_name.clone()) })
    }

    fn mc_picks(&self) -> Vec<&MateConnectorRef> {
        let Some(m) = self.mc.as_ref().filter(|m| !m.picks_undo.is_empty()) else { return Vec::new() };
        // The active field's pick only (live asm-mate-connector-realign: Realign makes the empty Primary axis entity
        // active, nothing selected).
        let picks: Vec<&MateConnectorRef> = match (m.active, m.slot) {
            (true, 0) => m.on.iter().collect(),
            (true, k) => m.extra.get(k - 1).into_iter().flatten().collect(),
            (false, _) => m.on.iter().chain(m.extra.iter().flatten()).collect(),
        };
        picks.into_iter().filter(|c| c.instance != InstanceId::ORIGIN && !matches!(c.reference, Reference::Origin)).collect()
    }

    /// The blue how-to box a right-hand panel shows, as live's recorder reads it into the message (its bold title,
    /// then its text): Exploded views with one view and no step, Named positions without driving mates, the
    /// Configuration panel with inputs and nothing configured.
    /// The panel's how-to box, then a Named positions or configuration toast after it (live reads both: "<box> / <toast>").
    fn panel_info_and_toast(&self, cx: &App) -> Option<String> {
        // (Not while the Driving mate selector is open: live asm-mate-menu-edit-driver-mate.)
        if self.ui.np_driver.is_some() {
            return None;
        }
        // (A configuration toast too: live asm-config-input-menu-copy-input "<box> / Configuration copied.".)
        let toast = self.ui.np_toast.clone().or_else(|| self.ui.cfg_toast.clone());
        match (self.panel_info(cx), toast) {
            (Some(info), Some(t)) => Some(format!("{info} / {t}")),
            (info, t) => info.or(t),
        }
    }

    fn panel_info(&self, cx: &App) -> Option<String> {
        let asm = self.assembly(cx)?;
        match self.panel {
            Some(SidePanel::Explode) if asm.exploded_views.len() == 1 && asm.exploded_views[0].steps.is_empty() => {
                Some("Build steps by dragging components Select parts in the view or in the list, then move or turn them with the triad.".into())
            }
            // (Not once the table has a subassembly column: live asm-menu-add-to-named-positions.)
            Some(SidePanel::Positions) if asm.position_drivers.is_empty() && asm.position_subs.is_empty() && !asm.named_positions.is_empty() => {
                Some("Capture variants of the assembly as named positions Position instances in the graphics area and define driving mates.".into())
            }
            // (A field of the open pattern configured counts: live asm-pattern-field-configure.)
            Some(SidePanel::Configurations) if !asm.configuration.inputs.is_empty() && asm.configuration.configured.is_empty() && !self.pattern.as_ref().is_some_and(|p| !p.cfg_pending.is_empty()) => {
                Some("No assembly features are configured Right click patterns, mates, or instances to configure them.".into())
            }
            _ => None,
        }
    }

    /// An expanded subassembly's rows as the list draws them (`push_children`): its instances, its patterns (their
    /// copies when open) and its own "Mate features (n)" with its mates (when open).
    fn nested_state_rows(&self, node: &InstanceNode, rows: &mut Vec<Value>, cx: &App) {
        if !self.expanded.contains(&node.path) {
            return;
        }
        let row = |name: &str, state: &str, hidden: bool| json!({ "name": name, "state": state, "selected": false, "editing": false, "related": false, "hidden": hidden });
        let sub = if node.kind == NodeKind::Assembly { self.node_assembly(&node.path, cx) } else { None };
        let generated = |c: &InstanceNode| sub.as_ref().is_some_and(|a| c.path.last().is_some_and(|id| a.generated_by(*id).is_some()));
        for c in node.children.iter().filter(|c| !generated(c)) {
            rows.push(row(&c.name, if c.suppressed { "suppressed" } else { "ok" }, c.hidden));
            self.nested_state_rows(c, rows, cx);
        }
        let Some(sub) = sub else { return };
        for pat in &sub.patterns {
            rows.push(row(&pat.name, "ok", false));
            let mut key = node.path.clone();
            key.push(InstanceId(NESTED_PATTERN_BIT | pat.id.0));
            if self.expanded.contains(&key) {
                for c in node.children.iter().filter(|c| c.path.last().is_some_and(|id| pat.generated.iter().any(|g| g.instance == *id))) {
                    rows.push(row(&c.name, if c.suppressed { "suppressed" } else { "ok" }, c.hidden));
                    self.nested_state_rows(c, rows, cx);
                }
            }
        }
        rows.push(row(&format!("Mate features ({})", sub.listed_mate_count()), "ok", false));
        let mut key = node.path.clone();
        key.push(NESTED_MATES_COLLAPSED);
        if !self.expanded.contains(&key) {
            rows.extend(sub.mates.iter().filter(|m| sub.mate_generated_by(m.id).is_none()).map(|m| row(&m.name, "ok", false)));
        }
    }

    /// The assembly's other open dialogs as the suite records them, in live's field format (as the mate dialog's):
    /// Mate connector, Group, the patterns / Mirror / Replicate, Explode step, the relations, Replace instance, Insert.
    fn other_dialogs(&self, cx: &App) -> Vec<Value> {
        let mut out = Vec::new();
        let labeler = self.labeler(cx);
        let asm = self.assembly(cx);
        let names: HashMap<InstanceId, String> = asm.map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let mate_name = |id: MateId| asm.and_then(|a| a.mates.iter().find(|m| m.id == id).map(|m| m.name.clone())).unwrap_or_default();
        let query = |label: &str, items: Vec<String>, active: bool, missing: bool| json!({ "label": label, "kind": "query", "items": items, "active": active, "state": if missing { "error" } else { "ok" } });
        let number = |label: Value, text: String| json!({ "label": label, "kind": "number", "text": text, "state": "ok" });
        // (As typed while it has the keyboard: live asm-linear-pattern-commit.)
        let quantity = |st: &Entity<crate::quantity_field::QuantityInput>| {
            let q = st.read(cx);
            if q.is_focused() { q.state().read(cx).value().to_string() } else { q.text().to_string() }
        };
        let check = |label: &str, on: bool| json!({ "label": label, "kind": "boolean", "checked": on, "state": "ok" });
        let toggle = |on: bool| json!({ "label": "toggle", "kind": "toggle", "checked": on, "state": "ok" });
        let choice = |text: &str| json!({ "label": null, "kind": "enum", "text": text, "state": "ok" });
        let other = |text: &str| json!({ "label": null, "kind": "other", "text": text, "state": "ok" });
        let dialog = |title: String, complete: bool, ok: bool, fields: Vec<Value>| json!({ "title": title, "titleState": if complete { "ok" } else { "error" }, "kind": "feature", "tabs": [], "fields": fields, "error": null, "ok": if ok { "enabled" } else { "disabled" } });
        // An entity as its field names it ("Face of Part 1 <3>"; the origin "Origin").
        let entity = |r: &MateConnectorRef| -> String {
            if r.instance == InstanceId::ORIGIN && r.connector.is_none() {
                return "Origin".into();
            }
            let mut r = r.clone();
            if let Reference::Implicit { on, .. } = &r.reference {
                r.reference = (**on).clone();
            }
            labeler(&r)
        };
        if let Some(s) = &self.mc {
            // Rows as the Part Studio's Mate connector (its rows read the same in live), less owner and attachment.
            let slot = |k: usize| s.active && s.slot == k;
            let picked = |k: usize| if k == 0 { s.on.as_ref() } else { s.extra[k - 1].as_ref() }.map(&entity).into_iter().collect::<Vec<_>>();
            let mut fields = vec![choice(if s.between { "Between entities" } else { "On entity" }), query("Origin entity", picked(0), slot(0), false)];
            if s.between {
                fields.push(query("Between entity", picked(1), slot(1), false));
            }
            fields.push(check("Realign", s.realign));
            if s.realign {
                fields.push(query("Primary axis entity", picked(2), slot(2), false));
                fields.push(query("Secondary axis entity", picked(3), slot(3), false));
            }
            fields.push(check("Move", s.moving));
            if s.moving {
                // X / Y / Z rows show an axis icon for their label (read "").
                fields.extend(s.inputs[..3].iter().map(|st| number(json!(""), quantity(st))));
                fields.push(choice(["Rotate about X", "Rotate about Y", "Rotate about Z"][usize::from(s.rot_axis.min(2))]));
                fields.push(number(json!("Rotation angle"), quantity(&s.inputs[3])));
            }
            fields.push(toggle(s.flip));
            fields.push(other(""));
            let failed = s.pending_error().is_some() || self.result.connectors.iter().any(|c| c.id == s.id && c.message.is_some());
            let title = if s.implicit { "Mate connector".to_string() } else { s.name.clone() };
            out.push(dialog(title, s.on.is_some() && !failed, s.on.is_some() || s.touched, fields));
        }
        if let Some(s) = &self.pattern {
            let seeds: Vec<String> = s.seeds.iter().filter_map(|i| names.get(i).cloned()).collect();
            let axis = |r: &Option<MateConnectorRef>, mirror: bool| -> Vec<String> {
                r.iter()
                    .map(|r| match (&r.reference, &r.connector) {
                        (Reference::Implicit { .. }, None) if mirror => "Mate connector".to_string(),
                        _ => entity(r),
                    })
                    .collect()
            };
            // Live (asm-linear-pattern-open-escape, -mirror-, -replicate-): an empty Instances field is red but in Replicate.
            let empty = seeds.is_empty() && s.kind != PatternDialogKind::Replicate;
            let mut fields = vec![query(if s.kind == PatternDialogKind::Mirror { "Instances to mirror" } else { "Instances" }, seeds, s.active.is_none(), empty)];
            match s.kind {
                PatternDialogKind::Linear | PatternDialogKind::Circular => {
                    let circular = s.kind == PatternDialogKind::Circular;
                    // (Red once Instances is filled, the next field wanting a pick: live asm-linear-pattern-commit.)
                    fields.push(query(if circular { "Axis of pattern" } else { "Direction" }, axis(&s.axis, false), s.active == Some(0), !s.seeds.is_empty() && s.axis.is_none()));
                    fields.push(number(json!(if circular { "Angle" } else { "Distance" }), quantity(&s.distance)));
                    fields.push(number(json!("Instance count"), quantity(&s.count)));
                    fields.push(toggle(s.opposite));
                    fields.push(check("Equal spacing", s.equal));
                    fields.push(check("Centered", s.centered));
                    if !circular {
                        fields.push(check("Second direction", s.second));
                        if s.second {
                            fields.push(query("Direction", axis(&s.axis2, false), s.active == Some(1), false));
                            fields.push(number(json!("Distance"), quantity(&s.distance2)));
                            fields.push(number(json!("Instance count"), quantity(&s.count2)));
                            fields.push(toggle(s.opposite2));
                            fields.push(check("Equal spacing", s.equal2));
                            fields.push(check("Centered", s.centered2));
                            fields.push(check("Third direction", s.third));
                            if s.third {
                                fields.push(query("Direction", axis(&s.axis3, false), s.active == Some(2), false));
                                fields.push(number(json!("Distance"), quantity(&s.distance3)));
                                fields.push(number(json!("Instance count"), quantity(&s.count3)));
                                fields.push(toggle(s.opposite3));
                                fields.push(check("Equal spacing", s.equal3));
                                fields.push(check("Centered", s.centered3));
                            }
                        }
                    }
                }
                PatternDialogKind::Mirror => {
                    // (Red once Instances is filled, as Direction: live asm-mirror-two-picks.)
                    fields.push(query("Mirror plane", axis(&s.axis, true), s.active == Some(0), !s.seeds.is_empty() && s.axis.is_none()));
                    fields.push(other("Mirror strategy…"));
                }
                PatternDialogKind::PartPattern | PatternDialogKind::Replicate => {
                    fields.push(query("Mate to be matched", s.mate.map(mate_name).into_iter().collect(), false, self.matched_mate_error(s, cx).is_some()));
                    if s.kind == PatternDialogKind::Replicate {
                        let scope = self.replicate_scope(s, cx);
                        fields.push(choice(scope.label()));
                        let refs: Vec<String> = s
                            .scope_refs
                            .iter()
                            .map(|r| {
                                let part = self.scope_entity_name(r, &names);
                                match &r.entity {
                                    Some(Reference::Face(_)) => format!("Face of {part}"),
                                    Some(Reference::Edge(_)) => format!("Edge of {part}"),
                                    _ => part,
                                }
                            })
                            .collect();
                        let empty = refs.is_empty();
                        fields.push(query(super::replicate_scope_field(scope), refs, s.active == Some(2), empty));
                    }
                }
            }
            let complete = !s.seeds.is_empty()
                && match s.kind {
                    PatternDialogKind::Linear | PatternDialogKind::Circular | PatternDialogKind::Mirror => s.axis.is_some(),
                    PatternDialogKind::PartPattern => s.mate.is_some(),
                    PatternDialogKind::Replicate => s.mate.is_some() && !s.scope_refs.is_empty(),
                }
                // A scope with no match: the title red, the field not (live mistake-asm-replicate-no-other-hole s6).
                && !matches!(s.preview, Some(Err(_)));
            // ✓ turns on once the dialog has been changed, complete or not (live asm-linear-pattern-third-direction).
            out.push(dialog(s.name.clone(), complete, complete || s.touched, fields));
        }
        if let Some(s) = &self.step_edit {
            let instances: Vec<String> = s.instances.iter().filter_map(|i| names.get(i).cloned()).collect();
            // (Live: only an empty Direction reads red, ex135-specify-direction s16; no instance left doesn't, ex135-rotation s19.)
            let missing = s.specify && s.direction.is_none();
            let mut fields = vec![choice(if s.rotation { "Rotation" } else { "Translation" }), query("Instances", instances, s.active == 0, false), check(if s.rotation { "Specify axis" } else { "Specify direction" }, s.specify)];
            if s.specify {
                fields.push(query(if s.rotation { "Axis" } else { "Direction" }, s.direction.iter().map(&entity).collect(), s.active == 1, missing));
                fields.push(toggle(s.flip));
            }
            fields.push(number(json!(if s.rotation { "Rotation angle" } else { "Distance" }), quantity(&s.value)));
            fields.push(check("Explode lines", s.lines));
            if s.lines {
                fields.push(query("Edges, vertices, or faces", s.line_refs.iter().map(&entity).collect(), s.active == 2, false));
            }
            out.push(dialog(self.step_edit_title(cx), !missing, true, fields));
        }
        if let Some((editing, ids)) = &self.ui.group {
            let title = match editing {
                Some(g) => asm.and_then(|a| a.groups.iter().find(|x| x.id == *g).map(|x| x.name.clone())).unwrap_or_else(|| "Group".into()),
                None => asm.map(|a| a.next_feature_name("Group")).unwrap_or_else(|| "Group 1".into()),
            };
            // Live (asm-group-two-instances): ✓ on from the first member; the title red once two members are mated
            // (asm41-hinge-then-group s16).
            let complete = !ids.is_empty() || !self.ui.group_patterns.is_empty();
            let clean = asm.as_ref().is_none_or(|a| !mated_pair(a, ids));
            out.push(dialog(title, complete && clean, complete, vec![query("Instances", ids.iter().filter_map(|i| names.get(i).cloned()).collect(), true, false)]));
        }
        if let Some(r) = &self.relation {
            // As the chips read them: "⟳ - z - Revolute 1" (live asm43-gear-ratio1 s42).
            let mates: Vec<String> = [r.a, r.b]
                .into_iter()
                .enumerate()
                .filter_map(|(slot, id)| asm?.mates.iter().find(|m| Some(m.id) == id).map(|m| (slot, m)))
                .map(|(slot, m)| noshape_ops::assembly::relation_mate_label(r.kind, slot, m.mate_type, &m.name))
                .collect();
            // A Screw takes one mate (live asm42-screw-typed s17).
            let complete = r.a.is_some() && (r.b.is_some() || r.kind == RelationType::Screw);
            let fields = vec![
                choice(noshape_ops::assembly::relation_name(r.kind)),
                query("Mate(s)", mates, true, false),
                number(json!(noshape_ops::assembly::relation_value_label(r.kind)), r.ratio.read(cx).value().to_string()),
                check("Reverse direction", r.reverse),
            ];
            out.push(dialog(self.relation_name(cx), complete, complete || r.changed(), fields));
        }
        if let Some(s) = &self.replace_panel {
            let fields = vec![
                query("Instances to replace", s.instances.iter().filter_map(|i| names.get(i).cloned()).collect(), !s.picking, false),
                other(s.replacement.as_ref().map_or("Select replacement component…", |(_, n)| n.as_str())),
                check("Replace all instances", s.all),
            ];
            // (✓ stays enabled without a replacement: live asm-replace-instance-open-escape.)
            out.push(dialog("Replace instance".into(), s.replacement.is_some(), true, fields));
        }
        // Origin of new Part Studio (live assembly/114, 542): its one field, the Origin when opened from its row.
        if let Some(o) = self.ui.ps_in_context {
            let chip = o.chip(|id| asm.and_then(|a| a.connectors.iter().find(|c| c.id == id).map(|c| c.name.clone())));
            out.push(dialog("Origin of new Part Studio".into(), true, true, vec![query("Select origin/mate connector", chip.into_iter().collect(), true, false)]));
        }
        // Panels live's recorder reads as their title and text (asm-menu-add-expression, -add-selection-to-folder,
        // asm-face-menu-select-other).
        let panel = |title: &str, text: Vec<String>| json!({ "kind": "panel", "title": title, "text": text });
        // With what's typed (live asm-menu-add-expression: ["Unsuppressed if", "1 > 2"]).
        if let Some((_, input, _)) = &self.ui.dynamic_suppression {
            let typed = input.read(cx).value().to_string();
            out.push(panel("Dynamic suppression", std::iter::once("Unsuppressed if".to_string()).chain((!typed.is_empty()).then_some(typed)).collect()));
        }
        if let Some(f) = &self.ui.folder_name {
            out.push(panel("Folder name", vec![f.input.read(cx).value().to_string()]));
        }
        // [ › Measure (live asm-measure-face-cylinder-panel s4).
        if let Some(chips) = self.measure_chips(cx) {
            let rows = crate::measure_panel::rows(&self.ui.measure_result, &self.ui.measure_settings, &self.units(cx));
            out.push(crate::measure_panel::ui_state(&chips, &rows, self.ui.measure_settings, &self.units(cx)));
        }
        // Edit standard content (live asm-standard-content-edit-instance): the Standard content tab's rows, with
        // Update.
        if let Some(text) = self.own_standard_edit_text(cx) {
            out.push(panel("Edit standard content", text));
        } else if self.ui.std.editing.is_some()
            && let Some(spec) = &self.ui.std.spec
        {
            let mut text = super::standard_content::standard_panel_text(spec);
            text.retain(|t| t != "Standard content");
            if let Some(last) = text.last_mut() {
                *last = "Update".into();
            }
            out.push(panel("Edit standard content", text));
        }
        if let Some(text) = self.config_panel_text(cx) {
            let edit = self.config_panel.as_ref().is_some_and(|s| s.contents.is_some());
            out.push(panel(if edit { noshape_ops::assembly::EDIT_PART_STUDIO_DESCRIPTION } else { "Change configuration" }, text));
        }
        // Display states (live asm-display-states-create): the name box (its text, else its hint), then the empty note
        // or the states' select on the chosen one.
        if self.ui.display_states {
            let typed = self.ui.ds_name.as_ref().map(|st| st.read(cx).value().to_string()).unwrap_or_default();
            let mut text = vec![if typed.is_empty() { "(New display state name)".to_string() } else { typed.clone() }];
            let names: Vec<String> = self.assembly(cx).map(|a| a.display_states.iter().map(|d| d.name.clone()).collect()).unwrap_or_default();
            let mut fields = vec![json!({ "label": "New display state name", "kind": "input", "value": typed })];
            if names.is_empty() {
                text.push("No display states created".into());
            } else {
                let chosen = self.ui.ds_selected.and_then(|i| names.get(i).cloned()).unwrap_or_else(|| "Select a display state".into());
                fields.push(json!({ "label": null, "kind": "select", "value": chosen }));
            }
            out.push(json!({ "kind": "panel", "title": "Display states", "text": text, "fields": fields }));
        }
        if let Some((rows, _, _)) = &self.ui.select_other {
            out.push(panel("Select other", rows.iter().map(|r| self.select_other_label(r, cx)).collect()));
        }
        // Isolate / Make transparent (live asm-menu-isolate): a feature dialog without fields.
        if self.isolate.is_some() {
            out.push(dialog("Isolate".into(), true, true, vec![]));
        } else if self.ui.transparent.is_some() {
            out.push(dialog("Make transparent".into(), true, true, vec![]));
        }
        // Driving mate selector (live assembly/105–107): the mates listed.
        // Live's recorder reads the box's checkbox as "Mates to drive positions", then each open mate's DOF boxes.
        if let Some(d) = &self.ui.np_driver {
            let mut dofs = Vec::new();
            for m in d.mates.iter().filter_map(|m| asm.and_then(|a| a.mate(*m))) {
                let ixs = super::positions::driven_dofs(m.mate_type);
                if d.expanded.contains(&m.id) {
                    dofs.extend(ixs.iter().map(|ix| check(super::positions::driver_dof(*ix).1, d.checked.contains(&(m.id, *ix)))));
                }
            }
            let mut fields = vec![check("Mates to drive positions", false)];
            fields.extend(dofs);
            out.push(dialog("Driving mate selector".into(), true, true, fields));
        }
        // Reference manager (live assembly/111–112): its two tabs.
        if let Some(r) = &self.ui.ref_manager {
            out.push(r.panel(&self.doc.read(cx).session.path).state());
        }
        if let Some(p) = self.section_props(cx) {
            out.push(crate::section_dialog::state(&p));
        }
        if let Some(m) = self.ui.mass_state.as_ref().filter(|_| self.ui.mass.is_some()) {
            out.push(m.clone());
        }
        // Interference detection and Animate mate: ✕-only dialogs (no "ok"), live asm-root-menu-check-interference /
        // asm-mate-menu-animate.
        let closing = |title: &str, fields: Vec<Value>| json!({ "title": title, "titleState": "ok", "kind": "feature", "tabs": [], "fields": fields, "error": null });
        if let Some(d) = &self.ui.interference {
            let rows = self.interference_texts(d, cx);
            out.push(closing("Interference detection", vec![query("Instances to analyze", self.interference_entries(d, cx), true, false), check("Include standard content", d.include_standard), check("Show top level only", d.top_only), query("Interferences", rows, false, false)]));
        }
        if let Some(a) = &self.anim {
            let dof = asm.and_then(|x| x.mate(a.mate)).map(|m| {
                let axis = ["z", "x", "y", "z"][a.dof.min(3)];
                format!("{} - {axis} - {}", if a.dof == 0 { "⟳" } else { "↹" }, m.name)
            });
            let value = Some(a.current_text(&self.units(cx))).filter(|v| !v.is_empty()).unwrap_or_else(|| " ".into());
            let current = json!({ "label": "Current value", "kind": "number", "text": value, "state": "disabled" });
            out.push(closing("Animate mate", vec![
                query("Mate DOF to animate", dof.into_iter().collect(), true, false),
                number(json!("Start value"), quantity(&a.start)),
                number(json!("End value"), quantity(&a.end)),
                number(json!("Steps"), quantity(&a.steps)),
                json!({ "label": "Playback type", "kind": "enum", "text": a.playback.label(), "state": "ok" }),
                toggle(false),
                current,
            ]));
        }
        // The Insert dialog, as live's recorder reads it since 11-09 (ver-insert-create-version): its tabs, then on
        // Current document the document, its sub-tabs, the search box's hint and the rows (not compared: live's lane
        // document holds other runs' studios); on Standard content its rows (asm-standard-content-edit-instance).
        if self.insert_open {
            let mut text: Vec<String> = ["Current document", "Other documents", "Standard content"].map(String::from).to_vec();
            if self.ui.insert_source == 2 {
                let spec = self.ui.std.spec.clone().unwrap_or_else(|| noshape_model::assembly::standard::StandardSpec::new(noshape_model::assembly::standard::default_component()));
                text.extend(super::standard_content::standard_panel_text(&spec));
            }
            if self.ui.insert_source == 0 {
                text.push(self.doc.read(cx).name());
                text.extend(["Part Studios", "Assemblies"].map(String::from));
                // The search box: its text once typed in (live asm-insert-search), else its hint.
                text.push(if !self.ui.insert_query.is_empty() {
                    self.ui.insert_query.clone()
                } else if self.ui.insert_tab == 0 {
                    "(Search Part Studios)".into()
                } else {
                    "(Search assemblies)".into()
                });
            }
            // "Inserted: N" (live's recorder since 2026-11-14.1, asm-insert-*-pending; run.py takes it into the dialog).
            let mut d = panel("Insert parts and assemblies", text);
            d["inserted"] = json!(self.inserted_count(cx));
            out.push(d);
        }
        out
    }
}

/// Two of `ids` are joined by a mate that isn't suppressed.
fn mated_pair(asm: &noshape_model::assembly::Assembly, ids: &[InstanceId]) -> bool {
    asm.mates.iter().any(|m| !m.suppressed && m.a.instance != m.b.instance && ids.contains(&m.a.instance) && ids.contains(&m.b.instance))
}
