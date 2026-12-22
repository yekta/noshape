//! Drawing editor: linear dimensions' context menu as Onshape's (live
//! dom/context-menus-drawing.txt "rmb-dw-dimension", help addjog-contextmenu):
//! Edit…, Paste as table, Break / Unbreak dimension, Add jog (on an
//! extension line) | Clear selection, Zoom to fit, Delete; and dragging a
//! jog's snap points (help jog-dimensionline-highlightex).

use crate::drawing_view::*;
use noshape_model::drawing::sheet::LinearFrame;
use noshape_model::drawing::{Annotation, AnnotationKind};

impl DrawingEditor {
    /// A linear dimension's geometry on the sheet (resolved positions).
    pub fn dimension_frame(&self, a: &Annotation) -> Option<LinearFrame> {
        self.pk().dimension_frame(a)
    }

    /// The resolved annotation `id` (model geometry followed).
    fn resolved_annotation(&self, id: u64) -> Option<Annotation> {
        self.pk().resolved_annotation(id)
    }

    /// The extension line (0 / 1) of linear dimension `a` under the cursor.
    fn extension_line_at(&self, a: &Annotation) -> Option<usize> {
        self.pk().extension_line_at(a)
    }

    /// Onshape's menu of a linear dimension (None for other annotations).
    pub fn dimension_entries(&self, id: u64) -> Option<Vec<MenuEntry>> {
        let a = self.resolved_annotation(id)?;
        // (With an inspection item too: live dom/context-menus-drawing-2.txt, the bubble's rows are its own menu.)
        if !matches!(a.kind, AnnotationKind::LinearDimension { .. }) {
            return None;
        }
        let mut out = Vec::new();
        let a2 = a.clone();
        out.push(MenuEntry::item("Edit...", move |t, w, cx| t.open_annotation_panel(&a2, w, cx)));
        // Live: always present.
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        let unbroken = a.unbroken;
        out.push(MenuEntry::item(if unbroken { "Break dimension" } else { "Unbreak dimension" }, move |t, _, cx| {
            t.edit_sheet(if unbroken { "Break dimension" } else { "Unbreak dimension" }, cx, |s| s.annotations.iter_mut().filter(|x| x.id == id).for_each(|x| x.unbroken = !unbroken))
        }));
        if let Some(k) = self.extension_line_at(&a) {
            if a.jogs[k].is_some() {
                out.push(MenuEntry::item("Remove jog", move |t, _, cx| t.edit_sheet("Remove jog", cx, |s| noshape_scene::drawing_tools::annotation_edit::remove_jog(s, id, k))));
            } else {
                let f = self.dimension_frame(&a)?;
                let (jog, grow) = noshape_scene::drawing_tools::annotation_edit::jog_for(&f, k);
                out.push(MenuEntry::item("Add jog", move |t, _, cx| t.edit_sheet("Add jog", cx, |s| noshape_scene::drawing_tools::annotation_edit::add_jog(s, id, k, jog, grow))));
            }
        }
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.edit_sheet("Delete annotation", cx, |s| s.annotations.retain(|x| x.id != id));
        }));
        Some(out)
    }

    /// A radius's menu in live's order (live2 drw-dimension-foreshorten 11-15): Edit... · Paste as table · Foreshorten
    /// (its value inside the arc) · Unbreak dimension | Clear selection · Zoom to fit · Delete; foreshortened: Paste
    /// as table · Remove foreshorten · Unbreak dimension | the same. (Add comment is a cloud feature.)
    pub fn radial_entries(&self, id: u64) -> Option<Vec<MenuEntry>> {
        let a = self.resolved_annotation(id)?;
        let mut out = Vec::new();
        match a.kind {
            AnnotationKind::RadialDimension { view, diameter: false, .. } => {
                let a2 = a.clone();
                out.push(MenuEntry::item("Edit...", move |t, w, cx| t.open_annotation_panel(&a2, w, cx)));
                out.push(MenuEntry::item("Paste as table", |t, _, cx| t.paste_as_table(cx)));
                if self.placement(view).is_some_and(|pl| noshape_scene::drawing_tools::annotation_edit::text_inside_arc(&a, &pl)) {
                    out.push(MenuEntry::item("Foreshorten", move |t, _, cx| {
                        t.set_tool(Tool::Foreshorten { id }, cx);
                        t.update_preview(cx);
                    }));
                }
            }
            AnnotationKind::ForeshortenedRadial { view, .. } => {
                out.push(MenuEntry::item("Paste as table", |t, _, cx| t.paste_as_table(cx)));
                out.push(MenuEntry::item("Remove foreshorten", move |t, _, cx| {
                    let Some(pl) = t.placement(view) else { return };
                    t.edit_sheet("Remove foreshorten", cx, |s| {
                        if let Some(x) = s.annotations.iter_mut().find(|x| x.id == id) {
                            noshape_scene::drawing_tools::annotation_edit::remove_foreshorten(x, &pl);
                        }
                    })
                }));
            }
            _ => return None,
        }
        let unbroken = a.unbroken;
        out.push(MenuEntry::item(if unbroken { "Break dimension" } else { "Unbreak dimension" }, move |t, _, cx| {
            t.edit_sheet(if unbroken { "Break dimension" } else { "Unbreak dimension" }, cx, |s| s.annotations.iter_mut().filter(|x| x.id == id).for_each(|x| x.unbroken = !unbroken))
        }));
        out.extend(Self::selection_tail());
        Some(out)
    }

    /// Whether the line nearest the pointer in an ordinate group is a value's, not the zero's.
    fn on_a_values_line(&self, view: noshape_model::drawing::ViewId, origin: [f64; 2], points: &[[f64; 2]], horizontal: bool) -> bool {
        let Some(pl) = self.placement(view) else { return false };
        let axis = usize::from(!horizontal);
        let away = |p: [f64; 2]| (pl.to_sheet(p)[axis] - self.cursor[axis]).abs();
        let zero = away(origin);
        points.iter().any(|p| (p[axis] - origin[axis]).abs() > 1e-9 && away(*p) < zero)
    }

    /// An ordinate dimension's menu (live behaviours.md "Ordinate dimensions"): Add to ordinate dimension group · Edit... ·
    /// Paste · Paste as table · [Reset ordinate] · Unbreak dimension | Clear selection · Zoom to fit · Delete. Reset
    /// ordinate on a value's text and on a value's own line (live2 drw-ordinate-value-rclick, drw-ordinate-reset-menu: the
    /// 1.575's corner), not on the zero's (drw-ordinate-rclick, -add-to-group s6); as live, nothing moves (request 1603 (b)). (Add comment is a cloud feature.)
    pub fn ordinate_entries(&self, id: u64, cx: &gpui_kit::App) -> Option<Vec<MenuEntry>> {
        let a = self.resolved_annotation(id)?;
        let AnnotationKind::OrdinateGroup { view, origin, horizontal, ref points, .. } = a.kind else { return None };
        let r = a.refs.iter().find(|x| x.slot == 0).map(|x| x.point.clone());
        let mut out = vec![MenuEntry::item("Add to ordinate dimension group", move |t, _, cx| {
            let o = PickedPoint { view, p: origin, r: r.clone() };
            t.ordinate_extending = Some((id, t.ui_annotation_text(id).unwrap_or_default()));
            t.ordinate_added = false;
            t.set_tool(Tool::Ordinate { origin: Some(o), horizontal: Some(horizontal), group: Some(id) }, cx)
        })];
        let a2 = a.clone();
        out.push(MenuEntry::item("Edit...", move |t, w, cx| t.open_annotation_panel(&a2, w, cx)));
        out.extend(crate::drawing_props::paste_entry(cx));
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        let on_value = self.built.as_ref().is_some_and(|b| {
            b.geometry.texts.iter().any(|x| matches!(b.picks.get(x.pick as usize), Some(noshape_model::drawing::build::PickTarget::Annotation(t)) if *t == id) && noshape_model::drawing::font::text_hit(x, self.cursor))
        });
        if on_value || self.on_a_values_line(view, origin, points, horizontal) {
            out.push(MenuEntry::item("Reset ordinate", |_, _, _| {}));
        }
        let unbroken = a.unbroken;
        out.push(MenuEntry::item(if unbroken { "Break dimension" } else { "Unbreak dimension" }, move |t, _, cx| {
            t.edit_sheet(if unbroken { "Break dimension" } else { "Unbreak dimension" }, cx, |s| s.annotations.iter_mut().filter(|x| x.id == id).for_each(|x| x.unbroken = !unbroken))
        }));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.edit_sheet("Delete annotation", cx, |s| s.annotations.retain(|x| x.id != id));
        }));
        Some(out)
    }

    /// A jog snap point of the selected dimension under `start`: (dimension,
    /// extension line, the far point).
    pub fn jog_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize, bool)> {
        self.pk().jog_grip_at(start)
    }

    /// An arm-end grip of a selected centermark under `start`: (mark, arm).
    pub fn centermark_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        self.pk().centermark_grip_at(start)
    }

    /// Where arm `k` of `orig` dragged near the cursor crosses a drawn edge.
    pub fn centermark_edge_snap(&self, orig: &Annotation, k: usize) -> Option<(f64, [f64; 2])> {
        self.pk().centermark_edge_snap(orig, k)
    }

    /// The centermark `orig` with arm `k`'s end dragged to the cursor: all
    /// four arms change by the same amount, only that arm with Shift.
    pub fn dragged_centermark(&self, orig: &Annotation, k: usize, shift: bool) -> Annotation {
        self.pk().dragged_centermark(orig, k, shift)
    }

    /// An end grip of a selected centerline under `start`: (centerline, end).
    pub fn centerline_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        self.pk().centerline_grip_at(start)
    }

    /// The middle snap of a selected centerline under `start`.
    pub fn centerline_middle_at(&self, start: [f64; 2]) -> Option<Annotation> {
        self.pk().centerline_middle_at(start)
    }

    /// The centerline `orig` with end `k` dragged to the cursor along its line.
    pub fn dragged_centerline(&self, orig: &Annotation, k: usize) -> Annotation {
        self.pk().dragged_centerline(orig, k)
    }

    /// An attachment point (light-blue grip) of a selected linear dimension
    /// under `start`: (dimension, end 0 / 1).
    pub fn attach_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        self.pk().attach_grip_at(start)
    }

    /// The dimension `orig` with end `k` re-attached to the snap point under
    /// the cursor (same view), keeping the other end (help: "dragging any of
    /// its grip points to another edge, point or center re-attaches that end").
    pub fn reattached(&self, orig: &Annotation, k: usize) -> Annotation {
        self.pk().reattached(orig, k)
    }

    /// The dimension `orig` with jog `k`'s snap point (`far`: the end of
    /// the diagonal, else its start) dragged to the cursor.
    pub fn dragged_jog(&self, orig: &Annotation, k: usize, far: bool) -> Annotation {
        self.pk().dragged_jog(orig, k, far)
    }
}
