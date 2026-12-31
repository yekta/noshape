//! Interference detection in an assembly (Analysis tools ▸ Interference
//! detection…, and the instance / top row menus' Check interference…; live
//! assembly/735–736, dom/dialog-interference-assembly-*.txt).
//!
//! A 220 px dialog with only ✕: Instances to analyze (clicked instances are
//! added or removed), ☐ Include standard content, ☐ Show top level only and
//! the read-only Interferences list ("Part 1 <1> and Part 2 <1>", tooltip the
//! overlap's size). The analyzed parts are drawn see-through around the red
//! overlapping material.

use super::*;
use noshape_model::assembly::analysis::{InstanceInterference, NotComputed, instance_interferences};

/// The open Interference detection dialog.
pub struct InterferenceDialog {
    pub instances: Vec<InstanceId>,
    /// Opened from the assembly's own row: the field holds the assembly (live asm-root-menu-check-interference).
    pub whole: bool,
    pub include_standard: bool,
    pub top_only: bool,
    pub rows: Vec<InstanceInterference>,
    /// The pairs whose overlap couldn't be computed.
    pub not_computed: Vec<NotComputed>,
    /// Live's bubble about them, until its × (whether nothing could be computed, the text).
    pub message: Option<(bool, &'static str)>,
    /// The overlaps' meshes (world coordinates), drawn red.
    pub meshes: Vec<noshape_render::MeshHandle>,
    /// Interferences row under the pointer (its box is outlined).
    pub hover: Option<usize>,
    /// The overlaps for the current instances are in `rows` (not computing).
    pub done: bool,
    seq: u64,
}

impl InterferenceDialog {
    /// The check is done and every pair is apart.
    fn nothing_found(&self) -> bool {
        self.done && self.rows.is_empty() && self.not_computed.is_empty() && !self.instances.is_empty()
    }
}

impl AssemblyView {
    /// Open the dialog with these instances to analyze.
    pub(super) fn open_interference_with(&mut self, instances: Vec<InstanceId>, cx: &mut Context<Self>) {
        let seq = self.ui.interference.as_ref().map_or(0, |d| d.seq);
        // The dialog's picks are the selection (their list rows highlight).
        self.select_only(instances.clone());
        self.ui.interference = Some(InterferenceDialog { instances, whole: false, include_standard: false, top_only: false, rows: Vec::new(), not_computed: Vec::new(), message: None, meshes: Vec::new(), hover: None, done: false, seq });
        self.recompute_interference(cx);
        self.update_capture(cx);
        cx.notify();
    }

    /// Analysis tools › Interference detection…: the selected instances.
    pub(super) fn open_interference(&mut self, cx: &mut Context<Self>) {
        let tops: Vec<InstanceId> = self.selected.iter().copied().filter(|id| self.assembly(cx).is_some_and(|a| a.instance(*id).is_some())).collect();
        self.open_interference_with(tops, cx);
    }

    /// Check interference… from the assembly's own row: every instance, the field showing the assembly.
    pub(super) fn open_interference_whole(&mut self, cx: &mut Context<Self>) {
        let all: Vec<InstanceId> = self.assembly(cx).map(|a| a.instances.iter().filter(|i| !i.suppressed).map(|i| i.id).collect()).unwrap_or_default();
        self.open_interference_with(all, cx);
        self.select_only(Vec::new());
        if let Some(d) = &mut self.ui.interference {
            d.whole = true;
        }
    }

    /// The Instances to analyze field's entries: the assembly itself, or each instance's name.
    pub(super) fn interference_entries(&self, d: &InterferenceDialog, cx: &App) -> Vec<String> {
        let asm = self.assembly(cx);
        if d.whole {
            return vec![self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default()];
        }
        d.instances.iter().filter_map(|id| asm.and_then(|a| a.instance(*id)).map(|i| i.name.clone())).collect()
    }

    pub(super) fn close_interference(&mut self, cx: &mut Context<Self>) {
        if self.ui.interference.take().is_some() {
            self.select_only(Vec::new());
            self.update_capture(cx);
            self.rebuild_scene(false, cx);
            cx.notify();
        }
    }

    /// A click on an instance while the dialog is open adds or removes it.
    pub(super) fn toggle_interference_instance(&mut self, id: InstanceId, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.interference else { return };
        match d.instances.iter().position(|x| *x == id) {
            Some(i) => {
                d.instances.remove(i);
            }
            None => d.instances.push(id),
        }
        self.selected = d.instances.clone();
        self.recompute_interference(cx);
        cx.notify();
    }

    /// Recompute the overlaps (background) for the current instances.
    fn recompute_interference(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.interference else { return };
        d.seq += 1;
        d.done = false;
        let (seq, ids, include) = (d.seq, d.instances.clone(), d.include_standard);
        let result = self.result.clone();
        cx.spawn(async move |this, cx| {
            let checked = cx.background_spawn(async move { instance_interferences(&result, &ids, include) }).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                let up = this.gpu.uploader();
                let Some(d) = this.ui.interference.as_mut().filter(|d| d.seq == seq) else { return };
                d.meshes = checked.overlaps.iter().map(|r| up.upload_mesh_parts(&r.overlap.positions, &r.overlap.normals, &vec![0u32; r.overlap.positions.len()], &r.overlap.indices)).collect();
                d.rows = checked.overlaps;
                d.message = noshape_ops::assembly::interference_message(checked.pairs, checked.not_computed.len());
                d.not_computed = checked.not_computed;
                d.done = true;
                d.hover = None;
                this.rebuild_scene(false, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Whether the analyzed parts are drawn see-through (overlaps found).
    pub(super) fn interference_shown(&self) -> bool {
        self.ui.interference.as_ref().is_some_and(|d| !d.rows.is_empty())
    }

    /// The red overlaps and the hovered row's box (scene highlights).
    pub(super) fn interference_highlights(&self, h: &mut assembly_scene::Highlights) {
        let Some(d) = &self.ui.interference else { return };
        h.red_meshes.extend(d.meshes.iter().cloned());
        if let Some(r) = d.hover.and_then(|k| d.rows.get(k)) {
            h.boxes.push(r.overlap.bounds);
        }
    }

    /// Interferences rows: (label, tooltip "w x h x d"), one per pair of
    /// top-level instances with Show top level only.
    fn interference_rows(&self, d: &InterferenceDialog, cx: &App) -> Vec<(usize, String, String)> {
        noshape_ops::assembly::interference_rows(&self.result, &d.rows, d.top_only, &self.units(cx))
    }

    /// The rows of the pairs that couldn't be computed: (row, label, why).
    fn not_computed_rows(&self, d: &InterferenceDialog) -> Vec<(usize, String, String)> {
        noshape_ops::assembly::not_computed_rows(&self.result, &d.not_computed, d.top_only)
            .into_iter()
            .map(|(k, label, reason)| (k, noshape_ops::assembly::not_computed_label(&label), reason))
            .collect()
    }

    /// The list's texts from top to bottom (the replays' state).
    pub(super) fn interference_texts(&self, d: &InterferenceDialog, cx: &App) -> Vec<String> {
        if d.nothing_found() {
            return vec!["No interferences".into()];
        }
        self.interference_rows(d, cx).into_iter().chain(self.not_computed_rows(d)).map(|(_, label, _)| label).collect()
    }

    /// The open dialog's bubble when not every pair could be computed.
    pub(super) fn interference_bubble(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (whole, text) = self.ui.interference.as_ref()?.message?;
        let kind = if whole { crate::ui::AlertKind::Error } else { crate::ui::AlertKind::Warning };
        let close = cx.listener(|this, _: &ClickEvent, _, cx| {
            if let Some(d) = &mut this.ui.interference {
                d.message = None;
            }
            cx.notify();
        });
        Some(crate::os_ui::message_bubble("aintf-message", kind, text, close, cx).into_any_element())
    }

    /// The 220 px dialog (live dom/dialog-interference-assembly-*.txt).
    pub(super) fn render_interference_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.interference.as_ref()?;
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let (include, top_only) = (d.include_standard, d.top_only);
        let whole = d.whole.then(|| crate::os_ui::query_row("aintf-whole", self.interference_entries(d, cx).concat()).into_any_element());
        let entries: Vec<AnyElement> = whole.into_iter().chain(d
            .instances
            .iter()
            .filter(|_| !d.whole)
            .map(|id| {
                let id = *id;
                let n = names.get(&id).cloned().unwrap_or_default();
                crate::os_ui::query_row(SharedString::from(format!("aintf-i-{}", id.0)), n.clone())
                    .child(
                        div()
                            .id(SharedString::from(format!("aintf-x-{}", id.0)))
                            .map(crate::os_ui::query_x)
                            .cursor_pointer()
                            .tooltip(crate::ui::tooltip(format!("Delete {n}")))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.toggle_interference_instance(id, cx);
                            })),
                    )
                    .into_any_element()
            }))
            .collect();
        // Live (the Part Studio's component, behaviours 419 / analysis 81):
        // a finished check without overlaps reads "No interferences".
        let none = d.nothing_found().then(|| crate::os_ui::result_row("aintf-none", "No interferences").text_color(if noshape_ui::floating() { noshape_ui::role::text_primary() } else { noshape_ui::role::text_secondary() }).into_any_element());
        let rows: Vec<AnyElement> = none
            .into_iter()
            .chain(self.interference_rows(d, cx).into_iter()            .map(|(k, label, size)| {
                crate::os_ui::result_row(SharedString::from(format!("aintf-r-{k}")), label)
                    .text_color(noshape_ui::role::text_secondary())
                    .tooltip(crate::ui::tooltip(size))
                    .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                        if let Some(d) = &mut this.ui.interference {
                            let new = on.then_some(k).or(d.hover.filter(|h| *h != k));
                            if d.hover != new {
                                d.hover = new;
                                this.refresh_scene(false, cx);
                            }
                        }
                    }))
                    .into_any_element()
            }))
            .chain(self.not_computed_rows(d).into_iter().map(|(k, label, why)| {
                crate::os_ui::result_note(SharedString::from(format!("aintf-failed-{k}")), label).text_color(noshape_ui::role::form_error()).tooltip(crate::ui::tooltip(why)).into_any_element()
            }))
            .collect();
        // Include standard content changes what is analyzed; Show top level
        // only just how the rows are named.
        let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut InterferenceDialog), recompute: bool, cx: &mut Context<Self>| {
            crate::os_ui::param_checkbox(id, label, on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.ui.interference {
                    f(d);
                }
                if recompute {
                    this.recompute_interference(cx);
                }
                cx.notify();
            }))
        };
        Some(
            v_flex()
                .id("aintf-dialog")
                .occlude()
                .child(crate::ui::panel_probe("asm-interference"))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::narrow_header()
                        .child(crate::ui::panel_title("asm-interference", noshape_ui::form_title(div()).truncate().child("Interference detection")))
                        // Live: only ✕ (btn-close, 28 px, op .5).
                        .child(
                            div()
                                .id("aintf-close")
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .opacity(noshape_ui::whole(0.5))
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::os_ui::glyph(crate::os_ui::GLYPH_CLOSE, 20., noshape_ui::role::text_primary())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_interference(cx))),
                        ),
                )
                .child(div().mx(noshape_ui::inset(3.)).my(px(noshape_ui::row_gap(5.))).child(crate::os_ui::query_box("aintf-instances", "Instances to analyze", true, entries)))
                .child(check("aintf-std", "Include standard content", include, |d| d.include_standard = !d.include_standard, true, cx))
                .child(check("aintf-top", "Show top level only", top_only, |d| d.top_only = !d.top_only, false, cx).mt_0())
                .child(div().mx(noshape_ui::inset(3.)).mt(px(noshape_ui::row_gap(5.))).mb(px(noshape_ui::row_gap(0.))).child(crate::os_ui::result_box("aintf-results", "Interferences", false, rows).cursor_default().map(|d| crate::ui_script::mark(d, || "field:Interferences".into()))))
                .child(noshape_ui::help_foot(4., true).child(super::props::help_dot("Interference")))
                .into_any_element(),
        )
    }
}
