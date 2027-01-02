//! Drawing editor, Onshape view behaviours: the view context menu in
//! Onshape's order (Show/hide, View orientation, Tangent edges | View
//! properties, Order, Align views, Rotate view | Switch to, Move to sheet |
//! Clear selection, Zoom to fit, Delete) and the View properties dialog
//! (double-click a view).

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::TabContent;
use noshape_model::drawing::views;
use noshape_model::drawing::build::PickTarget;
use noshape_model::drawing::*;

pub use noshape_scene::drawing_tools::view_edit::{ORIENTATIONS, TangentMode, default_view_name, orientation_name, props_view_name, set_standard_orientation};

impl DrawingEditor {
    /// Right-click on a section's cutting line, its arrows or letters (live
    /// asb 10-23 views (7)): Edit section... | Flip direction | Paste |
    /// Paste as table | Clear selection | Zoom to fit | Delete.
    pub fn section_line_entries(&self, id: ViewId, cx: &App) -> Vec<MenuEntry> {
        let sheet = self.current_sheet();
        let Some(v) = sheet.view(id) else { return Vec::new() };
        let mut out = Vec::new();
        if matches!(v.kind, ViewKind::Section { .. }) {
            out.push(MenuEntry::item("Edit section...", move |t, w, cx| t.open_section_edit(id, w, cx)));
        } else if matches!(v.kind, ViewKind::AlignedSection { .. }) {
            // Live asb 10-24 (5).
            out.push(MenuEntry::item("Edit aligned section...", move |t, _, cx| t.open_aligned_edit(id, cx)));
        }
        out.push(MenuEntry::item("Flip direction", move |t, _, cx| t.flip_section(id, cx)));
        out.extend(paste_entry(cx));
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.delete_view(id, cx);
        }));
        out
    }
}


/// Views on the system clipboard (Copy in the view menu / Ctrl+C).
pub fn view_clipboard(cx: &App) -> Option<clipboard::ViewClipboard> {
    cx.read_from_clipboard().and_then(|c| c.text()).and_then(|t| clipboard::ViewClipboard::from_json(&t))
}

/// Paste as live lists it on the empty sheet and the surface finish menus:
/// always, pasting whatever drawing content is on the clipboard (nothing
/// without any).
pub fn paste_always() -> MenuEntry {
    MenuEntry::item("Paste", |t, _, cx| t.paste_views(cx))
}

/// Paste in an annotation, leader or view menu (the menu drops it while nothing of a drawing is on the clipboard:
/// `context_menu_entries`).
pub fn paste_entry(_cx: &App) -> Option<MenuEntry> {
    Some(paste_always())
}

/// A View properties dropdown choice.
type PropsAct = std::rc::Rc<dyn Fn(&mut ViewProps)>;

/// View properties dialog state.
pub struct ViewProps {
    pub view: ViewId,
    pub(crate) orientation: Option<ViewOrientation>,
    /// View orientation › a named view of the source.
    named: Option<String>,
    /// None: parent (or sheet) scale.
    scale: Option<f64>,
    /// Child views: Sheet scale (not Parent scale) while `scale` is None.
    sheet_scale: bool,
    scale_input: Entity<InputState>,
    pub(crate) rotation: Entity<InputState>,
    /// Rotation angle › reverse direction (the angle turns clockwise).
    rot_reverse: bool,
    /// Suppress alignment with parent (child views).
    unaligned: bool,
    /// Apply parent view section cut (projected views of section views).
    parent_cut: bool,
    /// Synchronize breaks from parent (projected and section views).
    pub(crate) sync_breaks: bool,
    /// Show sketch appearances, Show annotations from model.
    sketch_appearances: bool,
    model_annotations: bool,
    tangent: TangentMode,
    /// View render mode › Best quality.
    best_quality: bool,
    /// Assemblies: Explode/Position and Display state (children: None =
    /// Follow parent; base views: None = Show all for the display state).
    asm_position: Option<AsmPosition>,
    display: Option<DisplayChoice>,
    sheet: usize,
    pub(crate) name: Entity<InputState>,
    view_label: bool,
    label: Entity<InputState>,
    /// Section / detail views: the label's Prefix and Suffix (live asbv-97;
    /// multi-line, help H:views).
    affixes: Option<(Entity<TextareaState>, Entity<TextareaState>)>,
    scale_label: bool,
    /// View simplification (None: the parent's) and its value field.
    simplification: Option<Simplification>,
    simp_value: Entity<InputState>,
    /// The other selected views (live "View properties with several views
    /// selected"): the panel shows their common values and ✓ applies the
    /// fields changed to every one.
    others: Vec<ViewId>,
    multi: Option<MultiInit>,
    /// Tangent edges / View simplification chosen in the panel.
    tangent_pick: bool,
    simp_pick: bool,
    /// Enter in Scale: the drawing with the fields applied, shown until ✓ or ✕ (live viewprops-scale-enter-1123).
    entered: Option<Drawing>,
}

impl ViewProps {
    /// The Scale field when the dialog opens on it: a section's or detail's (no View orientation row).
    pub(crate) fn scale_first(&self) -> Option<Entity<InputState>> {
        (self.orientation.is_none() && self.affixes.is_some() && self.multi.is_none()).then(|| self.scale_input.clone())
    }

    /// The Scale field and Scale label.
    #[cfg(test)]
    pub(crate) fn scale_state(&self) -> (Entity<InputState>, bool) {
        (self.scale_input.clone(), self.scale_label)
    }
}

/// Several views' values as the panel opened (None: they differ).
#[derive(Clone)]
struct MultiInit {
    scale_text: String,
    tangent: Option<TangentMode>,
    best_quality: Option<bool>,
    sheet: usize,
    view_label: bool,
    scale_label: bool,
    sketch_appearances: bool,
    model_annotations: bool,
}

impl DrawingEditor {
    // ------------------------------------------------------------ context menu

    /// The view context menu in Onshape's order.
    pub fn onshape_view_entries(&self, id: ViewId, cx: &App) -> Vec<MenuEntry> {
        let mut out = Vec::new();
        let sheet = self.current_sheet();
        let Some(v) = sheet.view(id).cloned() else { return out };
        // Show/hide ▸
        let hidden_lines = v.style == RenderStyle::HiddenLinesVisible;
        let shaded = v.style == RenderStyle::Shaded;
        let mut show = vec![
            MenuEntry::item(if hidden_lines { "Hide hidden lines" } else { "Show hidden lines" }, move |t, _, cx| {
                t.edit_view("Hidden lines", id, cx, |v| v.style = if hidden_lines { RenderStyle::HiddenLinesRemoved } else { RenderStyle::HiddenLinesVisible })
            }),
        ];
        // Flat pattern views: bend lines and bend notes (shown by default).
        if v.flat {
            let (bl, bn) = (!v.hide_bend_lines, !v.hide_bend_notes);
            show.push(MenuEntry::item(if bl { "Hide bend lines" } else { "Show bend lines" }, move |t, _, cx| t.edit_view("Bend lines", id, cx, |v| v.hide_bend_lines = bl)));
            show.push(MenuEntry::item(if bn { "Hide bend notes" } else { "Show bend notes" }, move |t, _, cx| t.edit_view("Bend notes", id, cx, |v| v.hide_bend_notes = bn)));
        }
        // Live order (dom/drawing-replicate-menu-before.html): hidden lines,
        // shaded view, threads, faulty parts, sketches…, edges…, auto
        // centermarks, center of mass.
        show.push(MenuEntry::item(if shaded { "Hide shaded view" } else { "Show shaded view" }, move |t, _, cx| t.edit_view("Shaded view", id, cx, |v| v.style = if shaded { RenderStyle::HiddenLinesRemoved } else { RenderStyle::Shaded })));
        let threads = !v.hide_threads;
        show.push(MenuEntry::item(if threads { "Hide threads" } else { "Show threads" }, move |t, _, cx| t.edit_view("Threads", id, cx, |v| v.hide_threads = threads)));
        let faulty = v.show_faulty;
        show.push(MenuEntry::item(if faulty { "Hide faulty parts" } else { "Show faulty parts" }, move |t, _, cx| t.edit_view("Faulty parts", id, cx, |v| v.show_faulty = !faulty)));
        // Assembly views (live request 1649): after faulty parts, per view.
        if views::view_source(sheet, id).and_then(|(k, _)| self.sources.get(&k)).is_some_and(|s| s.assembly) {
            let pi = v.show_part_intersections;
            show.push(MenuEntry::item(if pi { "Hide part intersections" } else { "Show part intersections" }, move |t, _, cx| t.edit_view("Part intersections", id, cx, |v| v.show_part_intersections = !pi)));
            // Then Show sketches (the inserted sketches; hidden by default).
            let sk = v.show_asm_sketches;
            show.push(MenuEntry::item(if sk { "Hide sketches" } else { "Show sketches" }, move |t, _, cx| t.edit_view("Sketches", id, cx, |v| v.show_asm_sketches = !sk)));
        }
        // Section views (live asb 10-23 views (6)): after Show faulty parts.
        if matches!(v.kind, ViewKind::Section { .. }) {
            let oc = v.show_offset_cut_lines;
            show.push(MenuEntry::item(if oc { "Hide offset cut lines" } else { "Show offset cut lines" }, move |t, _, cx| t.edit_view("Offset cut lines", id, cx, |v| v.show_offset_cut_lines = !oc)));
        }
        // Part views (not sketch views): the source's sketches and their points.
        if v.sketch.is_none() && !self.view_sketch_list(id).is_empty() {
            show.push(MenuEntry::item("Show/hide sketches...", move |t, _, cx| t.open_view_sketches(id, cx)));
            if !v.shown_sketches.is_empty() {
                let hp = v.hide_sketch_points;
                show.push(MenuEntry::item(if hp { "Show sketch points" } else { "Hide sketch points" }, move |t, _, cx| t.edit_view("Sketch points", id, cx, |v| v.hide_sketch_points = !hp)));
            }
        }
        show.push(MenuEntry::item("Show/hide edges...", move |t, _, cx| t.open_hide_edges(id, cx)));
        // Only a view with circles to mark (live2 drw-toolbar-tips-view-showhide: block-drawing's Front has none and no
        // row; hole-plate's has it, drw-view-hide-auto-centermarks).
        let cl = v.show_centerlines;
        if self.geoms.get(&id).is_some_and(|g| !g.ends.is_empty() || !g.full_circles().is_empty()) {
            show.push(MenuEntry::item(if cl { "Hide auto centermarks" } else { "Show auto centermarks" }, move |t, _, cx| t.edit_view("Centermarks", id, cx, |v| {
                v.show_centerlines = !cl;
                v.deleted_centermarks.clear();
            })));
        }
        // Automatic centerlines (help: holes, cylinders and spheres seen
        // from the side): only views that have such axes.
        if self.geoms.get(&id).is_some_and(|g| !g.axes.is_empty()) {
            let al = v.auto_centerlines.unwrap_or(cl);
            show.push(MenuEntry::item(if al { "Hide centerlines" } else { "Show centerlines" }, move |t, _, cx| t.edit_view("Centerlines", id, cx, |v| v.auto_centerlines = Some(!al))));
        }
        if v.sketch.is_none() {
            // Several parts (a whole Part Studio or an assembly; a one-part
            // view has no Show/hide parts, live).
            if noshape_model::drawing::views::view_source(sheet, id).is_some_and(|(_, part)| part.is_none()) {
                show.push(MenuEntry::item("Show/hide parts...", move |t, _, cx| t.open_hide_parts(id, cx)));
            }
            let com = v.show_com;
            // Flat patterns have no center of mass (live drawing/176).
            if !v.flat {
                show.push(MenuEntry::item(if com { "Hide center of mass" } else { "Show center of mass" }, move |t, _, cx| t.edit_view("Center of mass", id, cx, |v| v.show_com = !com)));
            }
        }
        out.push(MenuEntry::Submenu("Show/hide".into(), show));
        // A projected view's View orientation ▸: the one it shows greyed, no checks; a pick turns its base so that it
        // shows that one, the family following (live2 vo-probe 11-15).
        if matches!(v.kind, ViewKind::Projected { .. }) {
            let cur = views::standard_orientation(&self.drawing, sheet, id);
            let entries = ORIENTATIONS
                .iter()
                .map(|&(o, name)| MenuEntry::item(name, move |t, _, cx| t.reorient_from(id, o, cx)).disabled(Some(o) == cur))
                .collect();
            out.push(MenuEntry::Submenu("View orientation".into(), entries));
        }
        // View orientation ▸ (base views; the current one is checked).
        if let ViewKind::Base { orientation, source, .. } = &v.kind {
            let (cur, source) = (*orientation, *source);
            let cur_named = v.named_view.clone();
            let mut entries: Vec<MenuEntry> = ORIENTATIONS
                .iter()
                .map(|&(o, name)| {
                    let same = o == cur && cur_named.is_none();
                    MenuEntry::check(name, same, move |t, _, cx| {
                        if !same {
                            t.edit_view("View orientation", id, cx, |v| set_standard_orientation(v, o))
                        }
                    })
                })
                .collect();
            // The source's named views; a deleted one stays listed, grayed (help H:views).
            let named = self.view_document(id, cx).map(|d| crate::drawing_insert::named_views(d, source)).unwrap_or_default();
            for nv in named {
                let (name, frame, section) = (nv.name.clone(), views::named_view_frame(nv), nv.section.clone());
                let same = cur_named.as_ref() == Some(&nv.name);
                entries.push(MenuEntry::check(nv.name.clone(), same, move |t, _, cx| {
                    if !same {
                        let (name, section) = (name.clone(), section.clone());
                        t.edit_view("View orientation", id, cx, move |v| {
                            v.custom_frame = Some(frame);
                            v.named_view = Some(name);
                            v.named_section = section;
                        })
                    }
                }));
            }
            if let Some(n) = cur_named.filter(|n| !named.iter().any(|v| &v.name == n)) {
                entries.push(MenuEntry::check(n, true, |_, _, _| {}).disabled(true));
            }
            out.push(MenuEntry::Submenu("View orientation".into(), entries));
        }
        // Configuration / Explode/Position / Display state of the source,
        // right after View orientation (live drawing/1108).
        for e in self.view_extra_entries(id, cx) {
            if let MenuEntry::Submenu(label, children) = e {
                match label.as_ref() {
                    "Configuration" => out.push(MenuEntry::Submenu(label, children)),
                    "Exploded view" => out.push(MenuEntry::Submenu("Explode/Position".into(), children)),
                    "Display state" => out.push(MenuEntry::Submenu(label, children)),
                    _ => {}
                }
            }
        }
        // Tangent edges ▸ Hidden / Solid / Phantom, the current one greyed, not checked (live drw-view-tangent-edges-menu).
        let tm = TangentMode::of(&v);
        let tangent = [TangentMode::Hidden, TangentMode::Solid, TangentMode::Phantom].into_iter().map(|m| MenuEntry::item(crate::i18n::word("line", m.label()), move |t, _, cx| t.edit_view("Tangent edges", id, cx, |v| m.apply(v))).disabled(m == tm)).collect();
        out.push(MenuEntry::Submenu("Tangent edges".into(), tangent));
        out.push(MenuEntry::item("Adjust linestyle...", move |t, w, cx| t.open_linestyle(id, w, cx)));
        // View-type entries (Onshape: Edit / Flip direction / Remove crop ...),
        // after Paste as table (live 5664-5670 crop, 2853 auxiliary).
        let mut edits: Vec<MenuEntry> = Vec::new();
        // Flip direction is only on the cutting line's menu (live asb 10-23
        // views (7), `section_line_entries`).
        if matches!(v.kind, ViewKind::Section { .. } | ViewKind::AlignedSection { .. }) {
            if matches!(v.kind, ViewKind::Section { .. }) {
                edits.push(MenuEntry::item("Edit section...", move |t, w, cx| t.open_section_edit(id, w, cx)));
            } else if matches!(v.kind, ViewKind::AlignedSection { .. }) {
                edits.push(MenuEntry::item("Edit aligned section...", move |t, _, cx| t.open_aligned_edit(id, cx)));
            }
        }
        // Live asb 10-23 views (4), (7): Edit hatch section... on any view
        // whose cut is hatched (after Edit section... on section views).
        if self.geoms.get(&id).is_some_and(|g| !g.section_segments.is_empty()) {
            edits.push(MenuEntry::item("Edit hatch section...", |t, w, cx| t.open_section_hatch_dialog(w, cx)));
        }
        if matches!(v.kind, ViewKind::Auxiliary { .. }) {
            edits.push(MenuEntry::item("Edit auxiliary view...", move |t, w, cx| t.edit_aux_view(id, w, cx)));
        }
        // Live asb 10-23 views (1): "Edit detail..." reopens the Detail view panel.
        if matches!(v.kind, ViewKind::Detail { .. }) {
            edits.push(MenuEntry::item("Edit detail...", move |t, w, cx| t.open_detail_edit(id, w, cx)));
        }
        if v.crop.is_some() {
            // Live 5671-5677: "Edit crop..." reopens the Crop view dialog.
            edits.push(MenuEntry::item("Edit crop...", move |t, _, cx| t.edit_crop(id, cx)));
            // Live asb 10-23 views (3): the boundary stays as a sketch entity.
            edits.push(MenuEntry::item("Remove crop", move |t, _, cx| {
                let pl = t.placement(id);
                t.edit_sheet("Remove crop", cx, |s| noshape_scene::drawing_tools::remove_crop(s, pl.as_ref(), id));
            }));
        }
        // Live asb 10-23 views (3): "Edit section... | Remove section" only on
        // a broken-out section's hatch or profile; Remove section keeps the
        // profile as a sketch spline.
        if let Some((_, index)) = self.menu_broken_out.filter(|(bv, i)| *bv == id && *i < v.broken_out.len()) {
            edits.push(MenuEntry::item("Edit section...", move |t, w, cx| t.open_broken_out_panel(id, index, w, cx)));
            edits.push(MenuEntry::item("Remove section", move |t, _, cx| {
                let pl = t.placement(id);
                t.edit_sheet("Remove section", cx, |s| noshape_scene::drawing_tools::remove_broken_out(s, pl.as_ref(), id, index));
            }));
        }
        // Live (drawing context menu): "Insert custom table of Part Studio 1 ..." (a space before the dots, live2
        // drw-view-align-horizontally's menu); assemblies: "Insert BOM for Assembly 1 ..." (live drawing/1108).
        if let Some(root) = views::root_view(sheet, id).and_then(|r| sheet.view(r))
            && let ViewKind::Base { source, .. } = &root.kind
            && let Some(t) = self.view_document(id, cx).and_then(|d| d.tab(*source))
        {
            match t.content {
                noshape_model::TabContent::PartStudio(_) => out.push(MenuEntry::item(format!("Insert custom table of {} ...", t.name), move |t, _, cx| t.set_tool(Tool::Table { kind: TableTool::Custom, view: Some(id), origin: None }, cx))),
                noshape_model::TabContent::Assembly(_) => out.push(MenuEntry::item(format!("Insert BOM for {} ...", t.name), move |t, _, cx| t.set_tool(Tool::Table { kind: TableTool::Bom, view: Some(id), origin: None }, cx))),
                _ => {}
            }
        }
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("View properties...", move |t, w, cx| t.open_view_props(id, w, cx)));
        out.push(MenuEntry::Submenu(
            "Order".into(),
            vec![
                MenuEntry::item("Bring to front", move |t, _, cx| t.order_view(id, true, cx)),
                MenuEntry::item("Send to back", move |t, _, cx| t.order_view(id, false, cx)),
            ],
        ));
        out.push(MenuEntry::Submenu(
            "Align views".into(),
            vec![
                MenuEntry::item("Vertically", move |t, _, cx| t.start_align_views(id, true, cx)),
                MenuEntry::item("Horizontally", move |t, _, cx| t.start_align_views(id, false, cx)),
            ],
        ));
        // Rotate view vertically / horizontally: pick a straight edge (views
        // that turn on their own; live: also a child whose alignment is
        // suppressed). Live (behaviours "Replicate annotations with real
        // annotations" (5)): a "Rotate view" submenu "Vertical to… |
        // Horizontal to…".
        if views::turns_freely(sheet, id) {
            out.push(MenuEntry::Submenu(
                "Rotate view".into(),
                vec![
                    MenuEntry::item("Vertical to...", move |t, _, cx| t.start_rotate_to_edge(id, true, cx)),
                    MenuEntry::item("Horizontal to...", move |t, _, cx| t.start_rotate_to_edge(id, false, cx)),
                ],
            ));
        }
        out.push(MenuEntry::Separator);
        // Of a configured source, between Align views and Switch to (live hm1228-drw-cfgasm3).
        if let Some((key, _)) = views::view_source(sheet, id)
            && self.reference_configurable(key.tab, key.version.as_deref(), cx)
        {
            out.push(MenuEntry::item("Change configuration...", move |t, w, cx| t.open_view_change_config(id, w, cx)));
        }
        // Switch to <source tab>; another document's (live hm1229-asm-linkedsub-draw3): Open linked document.
        if self.linked_view(id, cx).is_some() {
            out.push(MenuEntry::item("Open linked document", move |t, _, cx| t.open_linked_document(id, cx)));
        } else if let Some(root) = views::root_view(sheet, id).and_then(|r| sheet.view(r))
            && let ViewKind::Base { source, .. } = &root.kind
            && let Some(name) = self.doc.read(cx).session.doc.tab(*source).map(|t| t.name.clone())
        {
            let tab = *source;
            out.push(MenuEntry::item(format!("Switch to {name}"), move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx)));
        }
        // Live drawing/290: Move to sheet…, Copy, Paste as table (always).
        out.push(MenuEntry::item("Move to sheet...", move |t, w, cx| t.open_move_sheet_at(w.mouse_position(), crate::drawing_move_sheet::MoveTarget::View(id), cx)));
        // Suppress alignment with parent (derived views that align with it;
        // live drawing/447: after Move to sheet…).
        if matches!(v.kind, ViewKind::Projected { .. } | ViewKind::Auxiliary { .. } | ViewKind::Section { .. } | ViewKind::AlignedSection { .. }) && !views::is_isometric(sheet, id) {
            let un = v.unaligned;
            // Help H:views: a rotated view can't be re-aligned.
            let rotated = v.rotation.abs() > 1e-9;
            out.push(
                MenuEntry::item(if un { "Unsuppress alignment with parent" } else { "Suppress alignment with parent" }, move |t, _, cx| {
                    t.edit_view(if un { "Unsuppress alignment with parent" } else { "Suppress alignment with parent" }, id, cx, |v| v.unaligned = !un)
                })
                .disabled(un && rotated),
            );
        }
        // Live drawing/1108, u-944: Paste (with something to paste), Copy.
        out.extend(paste_entry(cx));
        // Live asb 10-23 views (1), (7): detail and section views have no Copy.
        if !matches!(v.kind, ViewKind::Detail { .. } | ViewKind::Section { .. } | ViewKind::AlignedSection { .. }) {
            out.push(MenuEntry::item("Copy", move |t, _, cx| t.copy_views(Some(id), cx)));
        }
        out.push(MenuEntry::item("Paste as table", |t, _, cx| {
            t.paste_as_table(cx);
        }));
        out.extend(edits);
        out.extend(self.replication_entries(id));
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Clear selection", |t, _, cx| {
            t.selection.clear();
            t.redraw(cx);
        }));
        out.push(MenuEntry::item("Zoom to fit", |t, _, cx| t.zoom_to_fit(cx)));
        out.push(MenuEntry::item("Delete", move |t, _, cx| {
            t.selection.clear();
            t.delete_view(id, cx);
        }));
        out
    }

    /// Copy (view menu, Ctrl+C): the selected views (or `id`) with their
    /// derived views, annotations and tables.
    pub fn copy_views(&mut self, id: Option<ViewId>, cx: &mut Context<Self>) {
        let mut ids: Vec<ViewId> = self.selection.iter().filter_map(|s| s.as_view()).collect();
        if let Some(id) = id.filter(|i| !ids.contains(i)) {
            ids = vec![id];
        }
        if ids.is_empty() {
            self.copy_entities(cx);
            return;
        }
        match self.drawing.copy_views(self.sheet, &ids, Some(&self.sources)) {
            // Live (qa DWG-INFO-TOASTS, request 1569): no bubble.
            Ok(mut c) => {
                c.origin = Some(noshape_ops::drawing::clip_origin(&self.doc.read(cx).session));
                c.anchor = self.copy_corner(&ids, &[], &[]);
                cx.write_to_clipboard(ClipboardItem::new_string(c.to_json()));
            }
            Err(e) => self.status = Some(e.into()),
        }
        cx.notify();
    }

    /// Copy the selected annotations and tables (Ctrl+C, context menu Copy).
    pub fn copy_entities(&mut self, cx: &mut Context<Self>) {
        let anns: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Annotation(a) = s { Some(*a) } else { None }).collect();
        let tables: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Table(t) = s { Some(*t) } else { None }).collect();
        let sketch: Vec<u32> = self.selection.iter().filter_map(|s| if let Sel::Sketch(e) = s { Some(*e) } else { None }).collect();
        let images: Vec<u64> = self.selection.iter().filter_map(|s| if let Sel::Image(i) = s { Some(*i) } else { None }).collect();
        if let Ok(mut c) = self.drawing.copy_selection(self.sheet, &anns, &tables, &sketch, &images) {
            c.anchor = self.copy_corner(&[], &anns, &tables).or(c.anchor);
            cx.write_to_clipboard(ClipboardItem::new_string(c.to_json()));
            cx.notify();
        }
    }

    /// The lower-left corner of what is copied as drawn (views' frames, the geometry and a 2 mm margin; annotations'
    /// and tables' ink; sheet mm): a paste puts it at the point (live2 drw-view-copy-paste-keys, drw-datum-copy-paste).
    pub(crate) fn copy_corner(&self, views: &[ViewId], anns: &[u64], tables: &[u64]) -> Option<[f64; 2]> {
        let b = self.built.as_ref()?;
        let mine = |pick: u32| match b.picks.get(pick as usize) {
            Some(PickTarget::Annotation(a)) => anns.contains(a),
            Some(PickTarget::Table(t)) => tables.contains(t),
            _ => false,
        };
        let mut pts: Vec<[f64; 2]> = views.iter().filter_map(|v| self.placement(*v)).map(|p| [p.min[0] - 2.0, p.min[1] - 2.0]).collect();
        pts.extend(b.geometry.lines.iter().filter(|l| mine(l.pick)).flat_map(|l| l.points.iter().copied()));
        pts.extend(b.geometry.texts.iter().filter(|t| mine(t.pick)).flat_map(noshape_model::drawing::font::text_box));
        let first = *pts.first()?;
        Some(pts.iter().fold(first, |m, p| [m[0].min(p[0]), m[1].min(p[1])]))
    }

    /// Paste (view menu, Ctrl+V): copied views with their drawn box's lower-left corner at the cursor.
    pub fn paste_views(&mut self, cx: &mut Context<Self>) {
        let Some(clip) = view_clipboard(cx) else { return };
        let (document, workspace) = noshape_ops::drawing::clip_origin(&self.doc.read(cx).session);
        if let Some(m) = clip.refusal(&document, &workspace) {
            self.show_message(m, crate::os_ui::BubbleKind::Info, None, cx);
            return;
        }
        let at = self.cursor;
        let mut ids = Vec::new();
        let first = self.current_sheet().next_annotation_id();
        self.edit_sheet("Paste views", cx, |s| ids = s.paste_views(&clip, Some(at)));
        // The pasted views and annotations come out selected (live u-948).
        let anns: Vec<u64> = self.current_sheet().annotations.iter().map(|a| a.id).filter(|id| *id >= first).collect();
        self.selection = ids.into_iter().map(Sel::View).chain(anns.into_iter().map(Sel::Annotation)).collect();
        self.redraw(cx);
    }

    /// Order ▸ Bring to front / Send to back (the view list is the layer stack).
    fn order_view(&mut self, id: ViewId, front: bool, cx: &mut Context<Self>) {
        self.edit_sheet(if front { "Bring to front" } else { "Send to back" }, cx, |s| noshape_scene::drawing_tools::view_edit::order_view(s, id, front));
    }

    /// Align views ▸ Vertically / Horizontally: the next view clicked keeps
    /// its place and this view's center lines up with it.
    pub fn start_align_views(&mut self, id: ViewId, vertical: bool, cx: &mut Context<Self>) {
        self.align_views = Some((id, vertical));
        self.status = Some("Align views: select the view to align with".into());
        // Live: the views' selection clears while it waits for the target.
        self.selection.clear();
        self.redraw(cx);
    }

    /// Click while aligning views. True when the click was used.
    pub fn align_views_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((id, vertical)) = self.align_views.take() else { return false };
        self.update_hover(cx);
        let target = self.sel_at(self.hover, self.cursor).and_then(|s| s.as_view());
        match target.and_then(|t| self.current_sheet().view(t)).map(|t| t.position) {
            Some(to) if target != Some(id) => {
                self.edit_view("Align views", id, cx, |v| noshape_scene::drawing_tools::view_edit::align_view(v, to, vertical));
                self.status = None;
                self.aligned = target.map(|t| (id, t, self.cursor));
            }
            _ => self.status = Some("Align views cancelled".into()),
        }
        cx.notify();
        true
    }

    fn start_rotate_to_edge(&mut self, id: ViewId, vertical: bool, cx: &mut Context<Self>) {
        self.rotate_to_edge = Some((id, vertical));
        // (The view's selection goes while the edge is picked: live2 drw-view-rotate-*.)
        self.selection.clear();
        cx.notify();
    }

    /// Rotate view › Vertical to… / Horizontal to… while picking (live
    /// drawing/670): a faint magenta guide through the pointer across the
    /// canvas (vertical or horizontal) and a red ✕ at the pointer.
    pub fn render_rotate_guide(&self) -> Option<AnyElement> {
        let (_, vertical) = self.rotate_to_edge?;
        let p = self.sheet_to_local(self.cursor);
        let (x, y) = (p[0] as f32, p[1] as f32);
        let guide = noshape_ui::role::drawing_guide();
        let line = if vertical { div().absolute().top_0().bottom_0().left(px(x)).w(noshape_ui::hairline()) } else { div().absolute().left_0().right_0().top(px(y)).h(noshape_ui::hairline()) };
        Some(
            div()
                .absolute()
                .size_full()
                .child(line.bg(guide))
                .child(div().absolute().left(px(x - 6.)).top(px(y - 8.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::drawing_banned()).child("✕"))
                .into_any_element(),
        )
    }

    /// Click while rotating a view to an edge: the view turns (by the
    /// smallest angle) so the clicked straight edge is vertical / horizontal.
    pub fn rotate_to_edge_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((id, vertical)) = self.rotate_to_edge.take() else { return false };
        self.update_hover(cx);
        let pick = self.line_pick().and_then(|p| if let Pick::Line { a, b } = p { Some((a, b)) } else { None });
        match pick.filter(|(a, _)| a.view == id).and_then(|(a, b)| self.placement(id).map(|pl| (pl.to_sheet(a.p), pl.to_sheet(b.p)))) {
            Some((pa, pb)) => {
                let r = self.current_sheet().view(id).map(|v| v.rotation).unwrap_or(0.0);
                let to = noshape_scene::drawing_tools::view_edit::rotation_to_line(r, pa, pb, vertical);
                self.rotate_view(if vertical { "Rotate view vertically" } else { "Rotate view horizontally" }, id, to, cx);
                self.status = None;
            }
            None => self.status = Some("Rotate view cancelled: select a straight edge of the view".into()),
        }
        cx.notify();
        true
    }

    // ------------------------------------------------------------ View properties

    pub fn open_view_props(&mut self, id: ViewId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.current_sheet().view(id).cloned() else { return };
        self.drop_view_props(cx);
        self.panel = None;
        // Rotation angle 0–360 (counter-clockwise).
        let deg = v.rotation.to_degrees().rem_euclid(360.0);
        // The Scale combo shows "1:1 (Sheet)" / "1:2 (Parent)" or the view's own scale.
        let inherit = if self.current_sheet().parent_of(id).is_some() && !v.sheet_scale { "Parent" } else { "Sheet" };
        let scale_text = match v.scale {
            Some(s) => noshape_model::drawing::sheet::scale_text(s, v.scale_text.as_deref()),
            None => format!("{} ({inherit})", views::view_scale_text(self.current_sheet(), id)),
        };
        let name = v.name.clone().unwrap_or_else(|| props_view_name(&self.drawing, self.current_sheet(), &v));
        let auto_label = matches!(v.kind, ViewKind::Section { .. } | ViewKind::Detail { .. } | ViewKind::AlignedSection { .. });
        let label = match &v.kind {
            ViewKind::Section { label, .. } | ViewKind::AlignedSection { label, .. } | ViewKind::Detail { label, .. } => label.clone(),
            _ => v.label.clone().unwrap_or_default(),
        };
        let input = |text: String, window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
        // A click in Scale selects all of it (qa DRW-SCALE-CLICK-SELECTS, workflow 11 s15).
        let scale_input = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false).default_value(scale_text));
        cx.subscribe_in(&scale_input, window, |this, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                this.enter_view_scale(window, cx);
            }
        })
        .detach();
        let rot_text = format!("{}", (deg * 1000.0).round() / 1000.0);
        let rotation = input(rot_text.clone(), window, cx);
        // Not editable here (a parent or children): the field takes no typing (live vp136-cancel: typed 30, it reads 0).
        cx.subscribe_in(&rotation, window, move |this, state, ev: &InputEvent, window, cx| {
            let fixed = this.view_props.as_ref().is_some_and(|p| !this.view_rotation_editable(p));
            if matches!(ev, InputEvent::Change) && fixed && state.read(cx).value().as_ref() != rot_text {
                let t = rot_text.clone();
                state.update(cx, |s, cx| s.set_value(t, window, cx));
            }
        })
        .detach();
        self.view_props = Some(ViewProps {
            view: id,
            orientation: match &v.kind {
                ViewKind::Base { orientation, .. } => Some(*orientation),
                // A projected view's: a pick turns its base so that it shows that one (live vp136-projected-orientation);
                // its parent on another sheet (Move to sheet), it becomes a base view (live workflows-1123 11 s13).
                ViewKind::Projected { .. } => views::standard_orientation(&self.drawing, self.current_sheet(), id),
                _ => None,
            },
            named: v.named_view.clone(),
            scale: v.scale,
            sheet_scale: v.sheet_scale,
            scale_input,
            rotation,
            rot_reverse: false,
            unaligned: v.unaligned,
            parent_cut: v.cut_from_section,
            sync_breaks: v.syncs_breaks(),
            sketch_appearances: v.sketch_appearances,
            model_annotations: v.model_annotations,
            tangent: TangentMode::of(&v),
            best_quality: v.best_quality,
            asm_position: if matches!(v.kind, ViewKind::Base { .. }) { Some(v.asm_position()) } else { v.own_position.clone() },
            display: if matches!(v.kind, ViewKind::Base { .. }) { Some(v.display_state.clone().map_or(DisplayChoice::ShowAll, DisplayChoice::State)) } else { v.own_display.clone() },
            sheet: self.sheet,
            name: input(name, window, cx),
            view_label: noshape_scene::drawing_tools::view_edit::props_view_label(&v),
            label: input(label, window, cx),
            affixes: auto_label.then(|| {
                let prefix = v.label_prefix.clone().or_else(|| noshape_ops::drawing::default_label_prefix(&self.drawing, &v.kind)).unwrap_or_default();
                let area = |text: String, window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 4).default_value(text));
                (area(prefix, window, cx), area(v.label_suffix.clone().unwrap_or_default(), window, cx))
            }),
            scale_label: v.scale_label_shown(),
            simplification: v.simplification,
            simp_value: input(crate::drawing_insert::simplification_text(views::view_simplification(self.current_sheet(), id), self.drawing.units_mm), window, cx),
            others: Vec::new(),
            multi: None,
            tangent_pick: false,
            simp_pick: false,
            entered: None,
        });
        self.first_due = true;
        cx.notify();
    }

    /// A dialog's first select with live's focused underline while `first_field` has the focus.
    pub(crate) fn first_lit_underline(&self, b: Button) -> Button {
        if !self.first_lit {
            return b;
        }
        b.border_b_2().border_color(noshape_ui::role::drawing_focus())
    }

    /// View properties of several selected views (live drw2 10-21 j): the
    /// common values, "Multiple values" where they differ.
    pub fn open_view_props_multi(&mut self, ids: Vec<ViewId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(&first) = ids.first() else { return };
        if ids.len() == 1 {
            return self.open_view_props(first, window, cx);
        }
        self.open_view_props(first, window, cx);
        let sheet = self.current_sheet();
        let vs: Vec<DrawingView> = ids.iter().filter_map(|i| sheet.view(*i).cloned()).collect();
        let common = |f: &dyn Fn(&DrawingView) -> bool| vs.iter().all(|v| f(v) == f(&vs[0]));
        let tangent = vs.iter().all(|v| TangentMode::of(v) == TangentMode::of(&vs[0])).then(|| TangentMode::of(&vs[0]));
        let best_quality = common(&|v| v.best_quality).then_some(vs[0].best_quality);
        let s0 = views::view_scale(sheet, first);
        let scales_differ = ids.iter().any(|i| (views::view_scale(sheet, *i) - s0).abs() > 1e-9);
        let Some(p) = &mut self.view_props else { return };
        if scales_differ {
            p.scale_input = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Multiple values"));
        }
        p.others = ids[1..].to_vec();
        p.multi = Some(MultiInit {
            scale_text: p.scale_input.read(cx).value().to_string(),
            tangent,
            best_quality,
            sheet: p.sheet,
            view_label: p.view_label,
            scale_label: p.scale_label,
            sketch_appearances: p.sketch_appearances,
            model_annotations: p.model_annotations,
        });
        cx.notify();
    }

    /// ✓ with several views: the fields changed, on every view.
    fn apply_view_props_multi(&mut self, p: ViewProps, m: MultiInit, cx: &mut Context<Self>) {
        let ids: Vec<ViewId> = std::iter::once(p.view).chain(p.others.iter().copied()).collect();
        let typed = p.scale_input.read(cx).value().trim().to_string();
        // None: unchanged; Some(None): the inherited scale. The text as typed
        // is kept (live request 1645).
        let typed_s = noshape_model::drawing::sheet::typed_scale(&typed);
        let scale: Option<Option<f64>> = if typed.is_empty() || typed == m.scale_text.trim() {
            None
        } else if typed.ends_with("(Sheet)") || typed.ends_with("(Parent)") {
            Some(None)
        } else {
            typed_s.as_ref().map(|t| Some(t.0))
        };
        let simplification = p.simplification.map(|k| crate::drawing_insert::parse_simplification(k, &p.simp_value.read(cx).value(), self.drawing.units_mm).unwrap_or(k));
        let mut d = self.drawing.clone();
        for id in &ids {
            let default_name = self.current_sheet().view(*id).map(|v| props_view_name(&self.drawing, self.current_sheet(), v)).unwrap_or_default();
            let Some(v) = d.sheets[self.sheet].view_mut(*id) else { continue };
            if let Some(s) = scale {
                v.scale = s;
                v.scale_text = s.and(typed_s.as_ref().and_then(|t| t.1.clone()));
                v.sheet_scale = s.is_none() && typed.ends_with("(Sheet)");
            }
            if p.tangent_pick {
                p.tangent.apply(v);
            }
            if p.simp_pick {
                v.simplification = simplification;
            }
            if p.sketch_appearances != m.sketch_appearances {
                v.sketch_appearances = p.sketch_appearances;
            }
            if p.model_annotations != m.model_annotations {
                v.model_annotations = p.model_annotations;
            }
            if p.scale_label != m.scale_label {
                v.scale_label = Some(p.scale_label);
            }
            // Views labelled by their kind show / hide that label.
            if p.view_label != m.view_label {
                if v.auto_label() {
                    v.hide_label = !p.view_label;
                } else {
                    v.label = p.view_label.then(|| v.name.clone().unwrap_or(default_name));
                }
            }
        }
        if p.sheet != m.sheet {
            match d.move_views_to_sheet_linked(self.sheet, &ids, p.sheet) {
                Ok(_) => {
                    self.commit("View properties", d, cx);
                    self.switch_sheet(p.sheet, cx);
                }
                Err(e) => self.status = Some(e.into()),
            }
        } else {
            self.commit("View properties", d, cx);
        }
        cx.notify();
    }

    pub(crate) fn apply_view_props(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.view_props.take() else { return };
        if let Some(m) = p.multi.clone() {
            return self.apply_view_props_multi(p, m, cx);
        }
        let id = p.view;
        // OK leaves nothing selected (live drw-views-props-mixed s5, -scale-typed, -synchronize-breaks).
        self.selection.clear();
        let values = self.view_prop_values(&p, cx);
        let mut d = p.entered.clone().unwrap_or_else(|| self.drawing.clone());
        noshape_ops::drawing::apply_view_props(&self.doc.read(cx).session.doc, &mut d, self.sheet, id, &values);
        if p.sheet != self.sheet {
            // Live (behaviours "Views linked across sheets"): the view moves alone, linked to its parent.
            match d.move_views_to_sheet_linked(self.sheet, &[id], p.sheet) {
                Ok(_) => {
                    self.commit("View properties", d, cx);
                    self.switch_sheet(p.sheet, cx);
                }
                Err(e) => self.status = Some(e.into()),
            }
        } else {
            self.commit("View properties", d, cx);
        }
        cx.notify();
    }

    /// The dialog's fields as the op takes them.
    fn view_prop_values(&self, p: &ViewProps, cx: &App) -> noshape_ops::drawing::ViewPropValues {
        // Scale: "(Sheet)" / "(Parent)" keep the inherited scale; a typed N:N
        // or N/N sets the view's own.
        let typed = p.scale_input.read(cx).value().trim().to_string();
        let inherit = typed.is_empty() || typed.ends_with("(Sheet)") || typed.ends_with("(Parent)");
        // The text as typed is kept: "2:4", "0.5" → "0.5:1" (live request 1645).
        let typed_s = if inherit { None } else { noshape_model::drawing::sheet::typed_scale(&typed) };
        let scale = if inherit { p.scale } else { typed_s.as_ref().map(|t| t.0).or(p.scale) };
        // Child views: "(Sheet)" links to the sheet's scale, "(Parent)" to the parent's.
        let sheet_scale = if typed.ends_with("(Sheet)") { true } else if typed.ends_with("(Parent)") { false } else { p.sheet_scale && scale.is_none() };
        // Rotation angle: 0–360; the reverse button turns it clockwise.
        let rotation = p.rotation.read(cx).value().trim().trim_end_matches('°').parse::<f64>().ok().filter(|a| (0.0..=360.0).contains(a) && self.view_rotation_editable(p)).map(|a| if p.rot_reverse { -a } else { a });
        let simplification = p.simplification.map(|k| crate::drawing_insert::parse_simplification(k, &p.simp_value.read(cx).value(), self.drawing.units_mm).unwrap_or(k));
        noshape_ops::drawing::ViewPropValues {
            orientation: p.orientation,
            named: p.named.clone(),
            scale,
            scale_text: typed_s.and_then(|t| t.1),
            sheet_scale,
            rotation_deg: rotation,
            tangent: p.tangent,
            best_quality: p.best_quality,
            asm_position: p.asm_position.clone(),
            display: p.display.clone(),
            unaligned: p.unaligned,
            cut_from_section: p.parent_cut,
            sync_breaks: p.sync_breaks,
            sketch_appearances: p.sketch_appearances,
            model_annotations: p.model_annotations,
            simplification,
            name: p.name.read(cx).value().trim().to_string(),
            view_label: p.view_label,
            label: p.label.read(cx).value().trim().to_string(),
            prefix: p.affixes.as_ref().map(|a| a.0.read(cx).value().trim().to_string()).unwrap_or_default(),
            suffix: p.affixes.as_ref().map(|a| a.1.read(cx).value().trim().to_string()).unwrap_or_default(),
            scale_label: p.scale_label,
        }
    }

    /// Enter in Scale (live viewprops-scale-enter-1123): the view and the views following its scale are redrawn at
    /// once, the field reads the scale as N:N and Scale label follows "scale ≠ sheet scale"; the view stays selected
    /// and the drawing changes only at ✓.
    fn enter_view_scale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.view_props.as_ref().filter(|p| p.multi.is_none()) else { return };
        let (id, values) = (p.view, self.view_prop_values(p, cx));
        let mut d = p.entered.clone().unwrap_or_else(|| self.drawing.clone());
        noshape_ops::drawing::apply_view_props(&self.doc.read(cx).session.doc, &mut d, self.sheet, id, &values);
        let Some(v) = d.sheets.get(self.sheet).and_then(|s| s.view(id)) else { return };
        let shown = v.scale_label_shown();
        let text = v.scale.map(|s| noshape_model::drawing::sheet::scale_text(s, v.scale_text.as_deref()));
        let Some(p) = self.view_props.as_mut() else { return };
        p.scale_label = shown;
        if let Some(t) = text {
            p.scale_input.update(cx, |s, cx| s.set_value(t, window, cx));
        }
        p.entered = Some(d);
        self.update_preview(cx);
    }

    /// View properties closed unapplied: a scale previewed by Enter goes.
    pub(crate) fn drop_view_props(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(p) = self.view_props.take() else { return false };
        if p.entered.is_some() {
            self.update_preview(cx);
        }
        true
    }

    /// Enter's drawing while View properties is open.
    pub(crate) fn view_props_preview(&self) -> Option<Drawing> {
        self.view_props.as_ref()?.entered.clone()
    }

    /// Rotation angle (0–360) with the reverse-direction button: editable without parent and children, with the parent
    /// alignment suppressed (help H:views), and on a detail view (qa DRW-DETAIL-ROTATION-ANGLE, workflow 09 s11).
    pub(crate) fn view_rotation_editable(&self, p: &ViewProps) -> bool {
        let sheet = self.current_sheet();
        let Some(v) = sheet.view(p.view) else { return false };
        let has_children = sheet.views.iter().any(|x| sheet.parent_of(x.id) == Some(p.view));
        let free = sheet.parent_of(p.view).is_none() || p.unaligned || self.apart_from_parent(p.view) || matches!(v.kind, ViewKind::Detail { .. });
        free && !has_children && p.multi.is_none()
    }

    /// A child view on another sheet than its parent's (Move to sheet: linked to it).
    pub fn apart_from_parent(&self, id: ViewId) -> bool {
        let sheet = self.current_sheet();
        sheet.parent_of(id).is_some_and(|p| p.link().is_some() || sheet.view(p).is_none())
    }

    pub fn render_view_props(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Live drawing/177 + dom/drawing-flat-view-properties.txt (help images
        // viewproperties-new-01 for child views): a 295 px dialog; a 28 px
        // header (13 px / 500 title, ✓ on #009500, ✕); the reference block
        // (75 px labels: Document, Workspace, Type, Reference with the part
        // icon and a link, the release badge), then 134 px labels with
        // 120 x 25 controls (inputs 13.33 px #555 on a #ddd bottom line),
        // checkboxes, and the BOM / cut list table references. Labels 12 px #333.
        let props = self.view_props.as_ref()?;
        // Several views (live drw2 10-21 j): no reference block, orientation,
        // name or alignment rows; rotation, render mode and the table
        // references disabled.
        let multi = props.multi.clone();
        let sheet = self.current_sheet();
        let v = sheet.view(props.view)?.clone();
        let root = views::root_view(sheet, props.view).and_then(|r| sheet.view(r)).cloned();
        let linked = self.linked_view(props.view, cx);
        let doc = self.view_document(props.view, cx).unwrap_or(&self.doc.read(cx).session.doc);
        let (source_tab, source_name, is_asm) = match root.as_ref().map(|r| &r.kind) {
            Some(ViewKind::Base { source, part, .. }) => match doc.tab(*source) {
                Some(t) => {
                    // Live: the reference is the part ("Part 1"), or the Part Studio / assembly shown whole.
                    let part_name = part.as_ref().and_then(|b| self.sources.get(&views::SourceKey::studio(*source)).and_then(|s| s.context.bodies.iter().find(|x| &x.id == b).map(|x| x.name.clone())));
                    (Some(*source), part_name.unwrap_or_else(|| t.name.clone()), matches!(t.content, TabContent::Assembly(_)))
                }
                None => (None, String::new(), false),
            },
            _ => (None, String::new(), false),
        };
        let pinned = root.as_ref().and_then(|r| r.pinned.clone()).filter(|_| linked.is_none());
        let doc_name = linked.as_ref().map_or_else(|| self.doc.read(cx).name(), |l| l.document.clone());
        let parent = sheet.parent_of(props.view);
        let has_parent = parent.is_some();
        // Moved to another sheet than its parent's: no longer aligned with it, Suppress alignment ticked and greyed, its
        // rotation editable (qa workflows-1123 11 s13).
        let apart = self.apart_from_parent(props.view);
        let parent_is_section = parent.and_then(|p| sheet.view(p)).is_some_and(|p| matches!(p.kind, ViewKind::Section { .. }));
        let parent_cut_row = parent_is_section && multi.is_none() && matches!(v.kind, ViewKind::Projected { .. });
        let ink = noshape_ui::role::text_primary();
        let field_ink = noshape_ui::ink(noshape_ui::role::text_label());
        let line = noshape_ui::role::border_divider();
        let label = |w: f32, t: &'static str| div().ml(noshape_ui::text_inset()).w(px(w)).flex_none().pl(noshape_ui::inset(5.)).pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(12.)).text_color(ink).child(t);
        let info_row = |t: &'static str, body: AnyElement| h_flex().form_row().items_start().min_h(noshape_ui::item_height(25.)).child(label(76., t)).child(div().flex_1().min_w_0().pl(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(12.)).text_color(ink).child(body)).into_any_element();
        let row = |t: &'static str, body: AnyElement| h_flex().form_row().items_start().min_h(px(noshape_ui::line_row(26.))).pt(px(noshape_ui::row_gap(0.) / 2.)).child(label(136., t)).child(crate::ui_script::mark(div().map(|d| if noshape_ui::floating() { d.flex_1().min_w_0() } else { d.w(noshape_ui::length::field_lg()).flex_none() }).mt(noshape_ui::inset(1.)), || format!("field:{t}")).child(body)).into_any_element();
        let text = |s: String| div().truncate().child(s).into_any_element();
        let named = |s: String| div().truncate().child(crate::ui::user_text(s)).into_any_element();
        let value = |s: AnyElement| div().pl(noshape_ui::value_side(5.)).pt(noshape_ui::spaced(if noshape_ui::floating() { 7. } else { 6. })).text_size(noshape_ui::text_step(12.)).text_color(ink).child(s).into_any_element();
        let view = cx.entity();
        // Onshape's select: white, 120 x 25, a #ddd bottom line, ▾ at the right.
        // The first select, View orientation, focused when the dialog opens (live drawing/1047).
        let lit = self.first_lit;
        let select = |id: &'static str, current: String, items: Vec<(String, bool, PropsAct)>, enabled: bool| {
            let view = view.clone();
            let shown = current.clone();
            let names = id == "vp-sheet";
            // The value at 13.33 px, clipped without an ellipsis (live 1448: "Best performan"); a label would take the button's 11 px.
            let b = Button::new(id).debug_selector(move || id.into()).accessibility_label(current.clone()).child(div().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).map(|d| if names { d.child(crate::ui::user_text(current)) } else { d.child(current) })).ghost().xsmall().w_full().h(noshape_ui::md(25.)).rounded_none().border_b_1().border_color(line).text_color(field_ink).dropdown_caret(true);
            let b = if lit && id == "vp-orient" { b.border_b_2().border_color(noshape_ui::role::drawing_focus()) } else { b };
            let b = noshape_ui::input_box(noshape_ui::choice_value(b));
            if !enabled {
                return div().row_control().opacity(noshape_ui::greyed(0.5)).child(b).into_any_element();
            }
            b.os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut menu, _, _| {
                for (label, checked, f) in &items {
                    let (v, f) = (view.clone(), f.clone());
                    let item = crate::os_menu::OsMenuItem::new(label.clone());
                    let item = if names { item.user() } else { item };
                    menu = menu.item(item.checked(*checked).on_click(move |_, _, cx| {
                        v.update(cx, |this, cx| {
                            if let Some(p) = &mut this.view_props {
                                f(p);
                            }
                            // A projected view picking its orientation (its family redrawn) drops the selection (live
                            // vp136-projected-orientation s5).
                            let projected = this.view_props.as_ref().and_then(|p| this.current_sheet().view(p.view)).is_some_and(|v| matches!(v.kind, ViewKind::Projected { .. }));
                            if id == "vp-orient" && projected {
                                this.selection.clear();
                            }
                            cx.notify();
                        })
                    }));
                }
                menu
            })
            .map(|b| crate::ui_script::mark(b, move || format!("dropdown:{shown}")))
            .into_any_element()
        };
        let field = |input: &Entity<InputState>| h_flex().h(noshape_ui::md(25.)).border_b_1().border_color(line).text_color(field_ink).map(noshape_ui::input_box).child(div().flex_1().child(Input::new(input).appearance(false).xsmall().px(noshape_ui::typed_side(4.)).text_size(noshape_ui::text_step(13.33)))).into_any_element();
        // Multi-line (Enter starts a new line): a view label's Prefix / Suffix.
        // Prefix / Suffix: a boxed field three lines high (live workflows-1123 08 s16).
        let area_field = |input: &Entity<TextareaState>| noshape_ui::tab_leaves(div()).min_h(noshape_ui::text_line(50.)).px(noshape_ui::spaced(3.)).border_1().rounded(px(noshape_ui::t().radius.small)).border_color(line).text_color(field_ink).map(noshape_ui::input_box).child(Textarea::new(input).appearance(false).xsmall().text_size(noshape_ui::text_step(13.33))).into_any_element();
        // Reference block.
        let (from_link, editor, shown) = (linked.is_some(), cx.entity(), props.view);
        let reference = h_flex()
            .debug_selector(|| "vp-reference".into())
            .gap(noshape_ui::between(3.))
            .child(crate::assets::icon(if is_asm { "assembly" } else { "part" }, 20., cx))
            .child(div().id("vp-ref-link").map(noshape_ui::word_room).map(noshape_ui::link_words).text_color(noshape_ui::role::drawing_link()).cursor_pointer().tooltip(crate::ui::tooltip(format!("Switch to the tab containing {source_name}"))).child(crate::ui::user_text(source_name.clone())).on_click(move |_, w, cx| {
                if from_link {
                    editor.update(cx, |t, cx| t.open_linked_document(shown, cx));
                } else if let Some(tab) = source_tab {
                    crate::actions::request_activate_tab(tab, w, cx);
                }
            }))
            .into_any_element();
        // The reference's state: "In progress" for the workspace, else the version.
        let badge_text = pinned.map(|p| p.name).unwrap_or_else(|| "In progress".to_string());
        // (Opened in a version: the row says "Version" and its name, live hm1228-drw-panelctl.)
        let version = linked.map(|l| l.version).or_else(|| self.doc.read(cx).session.viewing_version());
        let state = if version.is_some() { "Version" } else { "Workspace" };
        let mut workspace = version.unwrap_or_else(|| "Main".into());
        if self.out_of_date && self.doc.read(cx).session.viewing.is_some() {
            workspace.push_str(" (Drawing needed update when version was created)");
        }
        let badge = div().debug_selector(|| "vp-badge".into()).when(!noshape_ui::floating(), |d| d.ml(noshape_ui::spaced(82.))).mt(noshape_ui::spaced(4.)).mb(noshape_ui::spaced(2.)).px(noshape_ui::spaced(3.)).py(noshape_ui::spaced(1.)).rounded(px(noshape_ui::t().radius.control)).bg(noshape_ui::role::border_related()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::drawing_field_ink()).map(noshape_ui::page_badge).child(badge_text.clone());
        let mut rows: Vec<AnyElement> = if multi.is_some() {
            vec![div().pl(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_mark()).child("Multiple views selected.").into_any_element()]
        } else {
            let (reference, below) = if noshape_ui::floating() {
                (v_flex().child(reference).child(h_flex().child(badge)).into_any_element(), None)
            } else {
                (reference, Some(h_flex().child(badge).into_any_element()))
            };
            let mut rows = vec![
                info_row("Document", named(doc_name.clone())),
                // Live (dom asb-d-view-properties): a version of a drawing that
                // was out of date when the version was made says so.
                info_row(state, named(workspace.clone())),
                info_row("Type", text(if is_asm { "Assembly".into() } else { "Part".into() })),
                info_row("Reference", reference),
            ];
            rows.extend(below);
            rows
        };
        // A named view's base view: its name, read-only (live drawing/1104).
        if let Some(n) = v.named_view.as_ref().filter(|_| multi.is_none()) {
            rows.push(div().h(noshape_ui::spaced(4.)).into_any_element());
            rows.push(info_row("Named view", named(n.clone())));
        }
        rows.push(div().h(noshape_ui::spaced(6.)).into_any_element());
        // View orientation (base views choose it; derived views show theirs).
        if let Some(cur) = props.orientation.filter(|_| multi.is_none()) {
            let cur_named = props.named.clone();
            let mut items: Vec<(String, bool, PropsAct)> = ORIENTATIONS
                .iter()
                .map(|&(o, n)| {
                    let f: PropsAct = std::rc::Rc::new(move |p| {
                        p.orientation = Some(o);
                        p.named = None;
                    });
                    (n.to_string(), cur_named.is_none() && o == cur, f)
                })
                .collect();
            if let ViewKind::Base { source, .. } = &v.kind {
                let named = crate::drawing_insert::named_views(&self.doc.read(cx).session.doc, *source);
                for nv in named {
                    let name = nv.name.clone();
                    let f: PropsAct = std::rc::Rc::new(move |p| p.named = Some(name.clone()));
                    items.push((nv.name.clone(), cur_named.as_ref() == Some(&nv.name), f));
                }
                // Deleted from the source: still listed (stored in the drawing; live drawing/1117).
                if let Some(n) = v.named_view.clone().filter(|n| !named.iter().any(|x| &x.name == n)) {
                    let name = n.clone();
                    let f: PropsAct = std::rc::Rc::new(move |p| p.named = Some(name.clone()));
                    items.push((n.clone(), cur_named.as_ref() == Some(&n), f));
                }
            }
            let label = cur_named.unwrap_or_else(|| orientation_name(cur).into());
            let orient = select("vp-orient", label, items, true);
            rows.push(row("View orientation", div().track_focus(&self.first_field).child(orient).into_any_element()));
        } else if multi.is_none() && !v.auto_label() {
            // (A section or detail view has no orientation row: live workflows-1123 08 s16, 09 s11.)
            rows.push(row("View orientation", value(default_view_name(&self.drawing, sheet, &v).into_any_element())));
        }
        // Assemblies: Explode/Position and Display state (live drawing/1110,
        // 1111, 1115). Child views add "Follow parent" (sections and details
        // always follow); a deleted display state shows an empty pink field.
        if is_asm
            && multi.is_none()
            && let Some(src) = source_tab
            && let Some(TabContent::Assembly(asm)) = self.view_document(props.view, cx).and_then(|d| d.tab(src)).map(|t| &t.content)
        {
            let is_base = matches!(v.kind, ViewKind::Base { .. });
            let follows = matches!(v.kind, ViewKind::Section { .. } | ViewKind::AlignedSection { .. } | ViewKind::Detail { .. });
            let cur_p = props.asm_position.clone().map(|p| asm.keyed_position(p));
            let mut pos_items: Vec<(String, bool, PropsAct)> = Vec::new();
            for (name, p) in crate::drawing_insert::asm_positions(asm) {
                let default = p == AsmPosition::Default;
                let current = cur_p.as_ref() == Some(&p);
                let f: PropsAct = std::rc::Rc::new(move |pr| pr.asm_position = Some(p.clone()));
                pos_items.push((name, current, f));
                if !is_base && default {
                    let f: PropsAct = std::rc::Rc::new(|pr| pr.asm_position = None);
                    pos_items.push(("Follow parent".into(), cur_p.is_none(), f));
                }
            }
            let pos_label = match &cur_p {
                Some(p) => crate::drawing_insert::asm_position_name(asm, p),
                None => "Follow parent".into(),
            };
            rows.push(row("Explode/Position", select("vp-explode", pos_label, pos_items, !follows)));
            let cur_d = props.display.clone();
            let missing = matches!(&cur_d, Some(DisplayChoice::State(n)) if !asm.display_states.iter().any(|d| &d.name == n));
            let mut ds_items: Vec<(String, bool, PropsAct)> = Vec::new();
            let f: PropsAct = std::rc::Rc::new(|pr| pr.display = Some(DisplayChoice::ShowAll));
            ds_items.push(("Show all".into(), cur_d == Some(DisplayChoice::ShowAll), f));
            if !is_base {
                let f: PropsAct = std::rc::Rc::new(|pr| pr.display = None);
                ds_items.push(("Follow parent".into(), cur_d.is_none(), f));
            }
            for d in &asm.display_states {
                let n = d.name.clone();
                let f: PropsAct = std::rc::Rc::new(move |pr| pr.display = Some(DisplayChoice::State(n.clone())));
                ds_items.push((d.name.clone(), cur_d == Some(DisplayChoice::State(d.name.clone())), f));
            }
            let ds_label = match &cur_d {
                _ if missing => String::new(),
                Some(DisplayChoice::ShowAll) => "Show all".into(),
                Some(DisplayChoice::State(n)) => n.clone(),
                None => "Follow parent".into(),
            };
            let field = select("vp-display", ds_label, ds_items, !follows);
            rows.push(row("Display state", if missing { div().bg(noshape_ui::wrong(noshape_ui::role::drawing_missing())).child(field).into_any_element() } else { field }));
        }
        // Scale: one combo ("1:1 (Sheet)" / "(Parent)" or a scale): type N:N
        // or N/N, or pick one from its menu.
        // Child views: Parent scale or Sheet scale (help H:views); base views: the sheet's.
        let sheet_scale_value = if sheet.scale > 0.0 { sheet.scale } else { 1.0 };
        let parent_scale_value = parent.map(|p| views::view_scale(sheet, p)).unwrap_or(sheet_scale_value);
        let fmt = noshape_model::drawing::sheet::format_scale;
        let text_for = move |s: Option<f64>, on_sheet: bool| match s {
            None if has_parent && !on_sheet => format!("{} (Parent)", fmt(parent_scale_value)),
            None => format!("{} (Sheet)", fmt(sheet_scale_value)),
            Some(s) => fmt(s),
        };
        let mut scale_items: Vec<(String, bool, PropsAct)> = vec![(text_for(None, false), props.scale.is_none() && !props.sheet_scale, std::rc::Rc::new(|p: &mut ViewProps| {
            p.scale = None;
            p.sheet_scale = false;
        }))];
        if has_parent {
            scale_items.push((text_for(None, true), props.scale.is_none() && props.sheet_scale, std::rc::Rc::new(|p: &mut ViewProps| {
                p.scale = None;
                p.sheet_scale = true;
            })));
        }
        // Live (asb dd callouts, qa-scale-06): 1:1 … 1:100, then 2:1 … 100:1.
        for s in noshape_model::drawing::sheet::SCALE_LIST {
            scale_items.push((fmt(s), props.scale == Some(s), std::rc::Rc::new(move |p: &mut ViewProps| {
                p.scale = Some(s);
                p.sheet_scale = false;
            })));
        }
        let scale_menu = {
            let view = view.clone();
            Button::new("vp-scale-dd").ghost().xsmall().w(if noshape_ui::floating() { noshape_ui::xs(0.) } else { noshape_ui::length::slot_sm() }).h(noshape_ui::sm(24.)).dropdown_caret(true).os_dropdown_menu("vp-scale-menu", false, move |mut menu, _, _| {
                for (label, checked, f) in &scale_items {
                    let (v, f) = (view.clone(), f.clone());
                    menu = menu.item(crate::os_menu::OsMenuItem::new(label.clone()).checked(*checked).on_click(move |_, w, cx| {
                        v.update(cx, |this, cx| {
                            if let Some(p) = &mut this.view_props {
                                f(p);
                                let t = text_for(p.scale, p.sheet_scale);
                                p.scale_input.update(cx, |s, cx| s.set_value(t, w, cx));
                            }
                            cx.notify();
                        })
                    }));
                }
                menu
            }).when(noshape_ui::floating(), |b| b.mr(px(-noshape_ui::t().space.xxs)))
        };
        rows.push(row(crate::i18n::word("drawing", "Scale"), h_flex().h(noshape_ui::md(26.)).border_b_1().border_color(line).text_color(field_ink).map(noshape_ui::input_box).child(div().flex_1().child(Input::new(&props.scale_input).appearance(false).xsmall().px(noshape_ui::typed_side(4.)).text_size(noshape_ui::text_step(13.33)))).child(scale_menu).into_any_element()));
        let check = |id: &'static str, t: &'static str, on: bool, f: fn(&mut ViewProps, bool), cx: &mut Context<Self>| {
            // A rotated view can't be re-aligned with its parent (help H:views).
            let locked = id == "vp-unaligned" && on && (apart || v.rotation.abs() > 1e-9);
            div()
                .pl(noshape_ui::inset(5.))
                .py(noshape_ui::inset(4.))
                .child(crate::drawing_chrome::DrCheckbox::new(id).label(t).checked(on).disabled(locked).on_click(cx.listener(move |this, on: &bool, _, cx| {
                    if let Some(p) = &mut this.view_props {
                        f(p, *on);
                    }
                    cx.notify();
                })))
                .into_any_element()
        };
        // Child views: Suppress alignment with parent; projected views of a
        // section view: Apply parent view section cut (help H:views).
        if has_parent && multi.is_none() && !matches!(v.kind, ViewKind::Detail { .. }) {
            rows.push(check("vp-unaligned", "Suppress alignment with parent", props.unaligned || apart, |p, on| p.unaligned = on, cx));
        }
        // Live request 1630: under Suppress alignment, projected and section views (qa workflow 08 s16).
        if multi.is_none() && matches!(v.kind, ViewKind::Projected { .. } | ViewKind::Section { .. }) {
            rows.push(check("vp-sync-breaks", "Synchronize breaks from parent", props.sync_breaks, |p, on| p.sync_breaks = on, cx));
        }
        let can_rotate = self.view_rotation_editable(props);
        let rev = props.rot_reverse;
        let rotation = h_flex()
            .when(noshape_ui::floating(), |d| d.flex_1().min_w_0())
            .gap(noshape_ui::between(6.))
            .child(crate::ui_script::mark(div().map(|d| if noshape_ui::floating() { d.flex_1().min_w_0() } else { d.w(noshape_ui::length::field_lg()).flex_none() }).when(!can_rotate, |d| d.opacity(noshape_ui::greyed(0.5))), || "field:Rotation angle".into()).child(field(&props.rotation)))
            .child(
                div()
                    .id("vp-rot-reverse")
                    .tooltip(crate::ui::tooltip("Opposite direction"))
                    .size(noshape_ui::item_height(if noshape_ui::floating() { 28. } else { 26. }))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(noshape_ui::role::border_frame())
                    .map(|d| if rev { noshape_ui::pane_switch(d, true) } else { noshape_ui::pane_push(d, can_rotate) })
                    .when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.control)))
                    .when(rev, |d| d.bg(noshape_ui::role::drawing_turned()))
                    .when(!can_rotate, |d| d.opacity(noshape_ui::faded(0.5)))
                    .child(crate::assets::icon("rotation-reverse", 20., cx))
                    .when(can_rotate, |d| {
                        d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(p) = &mut this.view_props {
                                p.rot_reverse = !p.rot_reverse;
                            }
                            cx.notify();
                        }))
                    }),
            )
            .into_any_element();
        rows.push(h_flex().form_row().items_start().min_h(px(noshape_ui::line_row(28.))).pt(px(noshape_ui::row_gap(0.) / 2.)).child(label(136., "Rotation angle")).child(rotation).into_any_element());
        let tangent_items = [TangentMode::Hidden, TangentMode::Solid, TangentMode::Phantom]
            .into_iter()
            .map(|m| {
                let f: PropsAct = std::rc::Rc::new(move |p| {
                    p.tangent = m;
                    p.tangent_pick = true;
                });
                (crate::i18n::word("line", m.label()).to_string(), m == props.tangent, f)
            })
            .collect();
        let tangent_label = match &multi {
            Some(mi) if mi.tangent.is_none() && !props.tangent_pick => "Multiple values".to_string(),
            _ => crate::i18n::word("line", props.tangent.label()).to_string(),
        };
        rows.push(row("Tangent edges", select("vp-tangent", tangent_label, tangent_items, true)));
        // View render mode (live drawing/1104, dom asbv-view-properties-projected): Best performance (default) / Best quality.
        let bq = props.best_quality;
        let mode_items: Vec<(String, bool, PropsAct)> = [("Best performance", false), ("Best quality", true)]
            .into_iter()
            .map(|(n, q)| {
                let f: PropsAct = std::rc::Rc::new(move |p| p.best_quality = q);
                (n.to_string(), q == bq, f)
            })
            .collect();
        let mode_label = match multi.as_ref().map(|m| m.best_quality) {
            Some(None) => "Multiple values",
            _ if bq => "Best quality",
            _ => "Best performance",
        };
        rows.push(row("View render mode", select("vp-render-mode", mode_label.into(), mode_items, multi.is_none())));
        // View simplification (child views follow the parent unless set).
        let eff = props.simplification.unwrap_or_else(|| sheet.parent_of(props.view).map(|p| views::view_simplification(sheet, p)).unwrap_or(Simplification::Auto));
        let simp_items = crate::drawing_insert::simplification_choices(eff)
            .into_iter()
            .map(|c| {
                let f: PropsAct = std::rc::Rc::new(move |p| {
                    p.simplification = Some(c);
                    p.simp_pick = true;
                });
                (c.name().to_string(), std::mem::discriminant(&c) == std::mem::discriminant(&eff), f)
            })
            .collect();
        rows.push(row("View simplification", select("vp-simp", eff.name().into(), simp_items, true)));
        if !crate::drawing_insert::simplification_text(eff, true).is_empty() && props.simplification.is_some() {
            // Live (dom asb-d-view-properties): "Threshold" and its tooltip.
            // (Its unit beside it, as Insert view's: live2 drw-view-properties-simplification-absolute s4 "Threshold", "in".)
            let unit = crate::drawing_insert::simplification_text(eff, self.drawing.units_mm).split_once(' ').map(|(_, u)| u.to_string()).unwrap_or_default();
            rows.push(row("Threshold", h_flex().id("vp-simp-threshold").gap(noshape_ui::between(4.)).tooltip(crate::ui::tooltip("Simplification threshold: Features below this value will be simplified")).child(div().flex_1().child(field(&props.simp_value))).child(div().text_size(noshape_ui::text_step(13.33)).child(unit)).into_any_element()));
        }
        // The panel's texts as live's recorder reads them (dom asbv-view-properties-right-projected: labels and each
        // list's options).
        let several_sheets = self.drawing.sheets.len() > 1;
        // Sheet: the sheet's name; with several sheets a list that moves the view.
        let sheet_name = self.drawing.sheets.get(props.sheet).map(|s| s.name.clone()).unwrap_or_default();
        if self.drawing.sheets.len() > 1 {
            let sheet_items = self
                .drawing
                .sheets
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let f: PropsAct = std::rc::Rc::new(move |p| p.sheet = i);
                    (s.name.clone(), i == props.sheet, f)
                })
                .collect();
            rows.push(row("Sheet", select("vp-sheet", sheet_name, sheet_items, true)));
        } else {
            rows.push(row("Sheet", value(crate::ui::user_text(sheet_name).into_any_element())));
        }
        if multi.is_none() {
            rows.push(row("Name", field(&props.name)));
        }
        let (vl, sl) = (props.view_label, props.scale_label);
        let label_row = vl && multi.is_none() && props.affixes.is_none();
        rows.push(check("vp-view-label", "View label", vl, |p, on| p.view_label = on, cx));
        if vl && multi.is_none() {
            // Section / detail views: Prefix, Letter, Suffix (live asbv-97).
            match &props.affixes {
                Some((prefix, suffix)) => {
                    rows.push(row("Prefix", area_field(prefix)));
                    rows.push(row("Letter", field(&props.label)));
                    rows.push(row("Suffix", area_field(suffix)));
                }
                None => rows.push(row("Label", field(&props.label))),
            }
        }
        rows.push(check("vp-scale-label", "Scale label", sl, |p, on| p.scale_label = on, cx));
        // BOM / cut list table references (live request 1647): every view of
        // a source is assigned the sheet's table of it, "BOM : <assembly>
        // (<type>)" / "Cut list : <composite part>", and can't go back to
        // Unassigned (greyed until there is a table). Assembly views have no
        // cut list row; a Part Studio's BOM stays Unassigned.
        let src_key = views::view_source(sheet, props.view).map(|(k, _)| k);
        let of_source = |tv: ViewId| views::view_source(sheet, tv).map(|(k, _)| k) == src_key;
        let tab_name = source_tab.and_then(|t| self.view_document(props.view, cx)?.tab(t).map(|t| t.name.clone())).unwrap_or_default();
        let composite = src_key.as_ref().and_then(|k| self.sources.get(k)).and_then(|s| s.context.bodies.iter().find(|b| b.composite.is_some()).map(|b| b.name.clone()));
        let bom = sheet.tables.iter().find_map(|t| match &t.kind {
            TableKind::Bom { view, structured, .. } if is_asm && of_source(*view) => Some(format!("BOM : {tab_name} ({})", if *structured { "Structured" } else { "Flattened" })),
            _ => None,
        });
        let cut = sheet.tables.iter().find_map(|t| match &t.kind {
            TableKind::CutList { view, .. } if !is_asm && of_source(*view) => Some(format!("Cut list : {}", composite.clone().unwrap_or_else(|| "Cut list".into()))),
            _ => None,
        });
        let assigned = |name: Option<String>| -> (String, Vec<(String, bool, PropsAct)>, bool) {
            match name {
                Some(n) => (n.clone(), vec![(n, true, std::rc::Rc::new(|_: &mut ViewProps| {}) as PropsAct)], true),
                None => ("Unassigned".into(), Vec::new(), false),
            }
        };
        let (bom, bom_items, bom_on) = assigned(bom);
        let (cut, cut_items, cut_on) = assigned(cut);
        if multi.is_none() {
            crate::ui_script::note_dialog(|| {
                let mut t = crate::drawing_panels::PanelText::default();
                t.texts(["View properties", "Document", doc_name.as_str(), state, workspace.as_str(), "Type", if is_asm { "Assembly" } else { "Part" }, "Reference", source_name.as_str(), badge_text.as_str()]);
                if let Some(n) = &v.named_view {
                    t.texts(["Named view".to_string(), n.clone()]);
                }
                // (A child view's orientation is a fixed value, not read by recorders since 2026-11-17.3: live2
                // drw-view-properties-synchronize-breaks s9.)
                if props.orientation.is_some() {
                    t.text("View orientation").options(ORIENTATIONS.iter().map(|(_, n)| n.to_string()));
                } else if !v.auto_label() {
                    t.text("View orientation").options([default_view_name(&self.drawing, sheet, &v)]);
                }
                // Assemblies: the two selects (live2 drw-view-properties-simplification-absolute s2).
                if is_asm && source_tab.is_some() {
                    t.texts(["Explode/Position", "Display state"]);
                }
                t.text("Scale");
                if has_parent {
                    t.texts(["Suppress alignment with parent", "Synchronize breaks from parent"]);
                }
                t.texts(["Rotation angle", "Tangent edges"]).options(["Hidden", "Solid", "Phantom"]).text("View render mode").options(["Best performance", "Best quality"]).text("View simplification");
                t.options(crate::drawing_insert::simplification_choices(eff).into_iter().map(|c| c.name().to_string()));
                if props.simplification.is_some()
                    && let Some((_, unit)) = crate::drawing_insert::simplification_text(eff, self.drawing.units_mm).split_once(' ')
                {
                    t.texts(["Threshold", unit]);
                }
                t.text("Sheet");
                let sheets = self.drawing.sheets.iter().map(|s| s.name.clone());
                if several_sheets { t.options(sheets) } else { t.texts(sheets) };
                t.text("Name");
                // Past the old recorders' 30 lines (live drw-view-properties, recorder .5).
                t.text("View label");
                // Ticked, its Label field (live dr443-vprops-cancel s5).
                if label_row {
                    t.text("Label");
                }
                t.texts(["Scale label", "Show sketch appearances"]);
                // (No Show annotations from model on an assembly's view: live2 drw-view-properties-simplification-absolute.)
                if !is_asm {
                    t.text("Show annotations from model");
                }
                t.text("BOM table reference").options([bom.clone()]);
                if !is_asm {
                    t.text("Cut list table reference").options([cut.clone()]);
                }
                if parent_cut_row {
                    t.text("Apply parent view section cut");
                }
                // The reverse button's tip as `texts` (the drawing matrix; live dom drawing-view-properties-multi).
                crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "View properties", "texts": ["Opposite direction"] }), t.0)
            });
        }
        // Several views (live drw-views-shift-select-properties): the rows they share, each list's options.
        if multi.is_some() {
            let (bom_text, cut_text) = (bom.clone(), cut.clone());
            crate::ui_script::note_dialog(|| {
                let mut t = crate::drawing_panels::PanelText::default();
                t.texts(["View properties", "Multiple views selected.", "Scale", "Rotation angle", "Tangent edges"]).options(["Hidden", "Solid", "Phantom"]).text("View render mode").options(["Best performance", "Best quality"]).text("View simplification");
                t.options(crate::drawing_insert::simplification_choices(eff).into_iter().map(|c| c.name().to_string()));
                t.text("Sheet");
                let sheets = self.drawing.sheets.iter().map(|s| s.name.clone());
                if several_sheets { t.options(sheets) } else { t.texts(sheets) };
                t.texts(["View label", "Scale label", "Show sketch appearances", "Show annotations from model", "BOM table reference"]).options([bom_text]);
                if !is_asm {
                    t.text("Cut list table reference").options([cut_text]);
                }
                let mixed = multi.as_ref().is_some_and(|m| m.tangent.is_none() || m.best_quality.is_none() || m.scale_text.is_empty());
                let texts: &[&str] = if mixed { &["Opposite direction", "Multiple values"] } else { &["Opposite direction"] };
                crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "View properties", "texts": texts }), t.0)
            });
        }
        rows.push(check("vp-sketch-app", "Show sketch appearances", props.sketch_appearances, |p, on| p.sketch_appearances = on, cx));
        if !is_asm {
            rows.push(check("vp-model-ann", "Show annotations from model", props.model_annotations, |p, on| p.model_annotations = on, cx));
        }
        rows.push(row("BOM table reference", select("vp-bom", bom, bom_items, bom_on && multi.is_none())));
        if !is_asm {
            rows.push(row("Cut list table reference", select("vp-cut", cut, cut_items, cut_on && multi.is_none())));
        }
        // A projected view of a section view: last (live2 drw-view-properties-projected-from-section s14).
        if parent_cut_row {
            rows.push(check("vp-parent-cut", "Apply parent view section cut", props.parent_cut, |p, on| p.parent_cut = on, cx));
        }
        let fields = self.view_only_fields(v_flex().p(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(6.)).children(rows), cx);
        let card = v_flex()
            .id("dr-view-props")
            // Esc with a field focused closes it too, the view no longer selected (live2
            // drw-view-properties-esc-cancels-name).
            .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.drop_view_props(cx);
                    this.selection.clear();
                    this.redraw(cx);
                }
            }))
            .absolute()
            .top(px(DIALOG_TOP))
            .left(px(0.))
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::drawing_room(d, 295., 3.))
            .map(noshape_ui::drawing_card)
            .text_color(ink)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(Self::pointer_off_sheet))
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                    .child(noshape_ui::drawing_title("View properties"))
                    .child(div().id("vp-ok").map(|d| noshape_ui::drawing_accept(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_view_props(cx))))
                    .child(div().id("vp-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        // ✕ leaves nothing selected, an Enter's scale undone (live viewprops-scale-enter-1123).
                        this.drop_view_props(cx);
                        this.selection.clear();
                        this.redraw(cx);
                    }))),
            )
            .child(if noshape_ui::floating() { div().id("view-props-fields").min_h_0().overflow_y_scroll().child(fields).into_any_element() } else { fields.into_any_element() });
        // Beside the Sheets panel when it is open (it opened under it).
        Some(noshape_ui::picker_held(card, px(self.dialog_left())).into_any_element())
    }
}

impl DrawingEditor {
    /// View orientation ▸ `o` on a projected view: its base turned so that it shows `o`, the family following.
    pub(crate) fn reorient_from(&mut self, id: ViewId, o: ViewOrientation, cx: &mut Context<Self>) {
        let Some(r) = views::reoriented_base(&self.drawing, self.current_sheet(), id, o) else { return };
        self.edit_view("View orientation", r.base, cx, move |v| noshape_scene::drawing_tools::view_edit::set_base_frame(v, r.orientation, r.frame));
    }
}
