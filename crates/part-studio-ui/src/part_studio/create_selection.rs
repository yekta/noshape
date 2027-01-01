//! Onshape's Create selection dialog (live: part-studio/380–398,
//! dom/dialog-create-selection.txt; Help: Create selection). It floats at
//! the right-click point, or beside the feature dialog when opened from a
//! field's "Create selection" button; picks fill its Selection field, the
//! result previews in the query highlight and [Add selection] adds it to the
//! selection (or to the feature dialog's field) and resets the dialog.

use super::PartStudioView;
use crate::scene_builder::PickKind;
use crate::theme::with_alpha;
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::Reference;
use noshape_model::select::Criterion;
use std::sync::Arc;

/// How far under the top of the field's button the dialog's top stands.
const FIELD_BELOW: Pixels = px(64.);
/// The same from the top of the feature dialog, when the field isn't drawn.
const FIRST_FIELD: Pixels = px(97.);
/// Where the dialog's top stands beside Flatten surfaces'.
const FLATTEN_TOP: Pixels = px(100.);
/// What a drag leaves of the dialog in the window.
const KEPT_IN: Size<Pixels> = Size { width: px(80.), height: px(40.) };

/// Faces tab select, in Onshape's order and labels.
const FACE_KINDS: [(Criterion, &str); 6] = [
    (Criterion::Protrusion, "Protrusion"),
    (Criterion::Pocket, "Pocket"),
    (Criterion::Hole, "Hole"),
    (Criterion::Fillets, "Fillets"),
    (Criterion::TangentFaces, "Tangent connected"),
    (Criterion::BoundedFaces, "Bounded faces"),
];
/// Edges tab select.
const EDGE_KINDS: [(Criterion, &str); 4] = [
    (Criterion::TangentEdges, "Tangent connected"),
    (Criterion::EdgeLoop, "Loop/chain connected"),
    (Criterion::EqualRadius, "Equal length/radius"),
    (Criterion::ParallelEdges, "Parallel"),
];

pub struct CreateSelection {
    /// Edges tab (it always opens on Faces).
    pub edges: bool,
    pub face_kind: Criterion,
    pub edge_kind: Criterion,
    /// The Selection field (seed and, for Bounded faces, the boundary).
    pub seeds: Vec<Reference>,
    pub patterns: bool,
    /// What the criterion finds from the seeds (previewed).
    pub found: Vec<Reference>,
    /// Top-left in viewport coordinates.
    pub pos: Point<Pixels>,
    /// Where [Add selection] puts the result.
    pub target: CsTarget,
    /// The criterion list is open (a native select: no search field).
    pub list_open: bool,
    /// The Selection field: it takes the keyboard after Add selection (live mirror-face-create-selection).
    pub focus: FocusHandle,
    grab: Arc<parking_lot::Mutex<Point<Pixels>>>,
    /// Its header was dragged: it stays where it was left, also over the area's foot.
    moved: bool,
}

/// What [Add selection] fills.
#[derive(Clone, Debug, PartialEq)]
pub enum CsTarget {
    /// The Part Studio selection.
    Selection,
    /// A feature dialog field (its path).
    Field(String),
    /// A Flatten surfaces field (0 = Faces to flatten, 1 = Rip edges).
    Flatten(u8),
}

/// Dragging the dialog by its header.
#[derive(Clone)]
pub struct CsMove(pub Arc<parking_lot::Mutex<Point<Pixels>>>);

struct CsMoveGhost;

impl Render for CsMoveGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn kind_label(c: Criterion) -> &'static str {
    FACE_KINDS.iter().chain(EDGE_KINDS.iter()).find(|(k, _)| *k == c).map(|(_, l)| *l).unwrap_or("")
}


impl PartStudioView {
    /// Open the dialog with its top-left at `pos` (viewport coordinates).
    pub(super) fn open_create_selection(&mut self, pos: Point<Pixels>, target: CsTarget, cx: &mut Context<Self>) {
        self.close_create_selection(cx);
        if let (CsTarget::Field(f), Some(e)) = (&target, &self.edit) {
            let f = f.clone();
            e.dialog.update(cx, |d, cx| {
                d.cs_target = Some(f);
                cx.notify();
            });
        }
        self.ui.create_selection = Some(CreateSelection {
            edges: false,
            face_kind: Criterion::Protrusion,
            edge_kind: Criterion::TangentEdges,
            seeds: Vec::new(),
            patterns: false,
            found: Vec::new(),
            pos,
            target,
            list_open: false,
            focus: cx.focus_handle(),
            grab: Default::default(),
            moved: false,
        });
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// From a context menu at `window_pos`: at the click point; with a
    /// feature dialog open the result goes to its active field (Help).
    pub(super) fn open_create_selection_at(&mut self, window_pos: Point<Pixels>, cx: &mut Context<Self>) {
        let origin = self.viewport.read(cx).origin();
        let target = match self.edit.as_ref().and_then(|e| e.dialog.read(cx).active_query.clone()) {
            Some(f) => CsTarget::Field(f),
            None => CsTarget::Selection,
        };
        self.open_create_selection(window_pos - origin, target, cx);
    }

    /// From a feature dialog field's button: beside the dialog, 4 px right of it, its top 64 px under the button's
    /// (live 3096: Mirror's Faces to mirror and Delete face's, the dialog anywhere).
    pub(super) fn open_create_selection_for_field(&mut self, field: String, cx: &mut Context<Self>) {
        let origin = super::behaviors::feature_dialog_pos();
        let width = self.ui.dialog_width.unwrap_or(px(noshape_ui::t().form.width));
        let top = self.edit.as_ref().and_then(|e| e.dialog.read(cx).cs_buttons.borrow().get(&field).map(|b| b.top()));
        let y = match top {
            Some(t) => t - self.viewport.read(cx).origin().y + FIELD_BELOW,
            None => origin.y + FIRST_FIELD,
        };
        self.open_create_selection(point(origin.x + width + noshape_ui::menu_gap(4.), y), CsTarget::Field(field), cx);
    }

    /// From a Flatten surfaces field's button: beside that dialog.
    pub(super) fn open_create_selection_for_flatten(&mut self, field: u8, cx: &mut Context<Self>) {
        self.open_create_selection(point(px(noshape_ui::t().form.width) + noshape_ui::menu_gap(4.), FLATTEN_TOP), CsTarget::Flatten(field), cx);
    }

    /// A feature dialog closing takes a Create selection dialog that fills
    /// one of its fields with it.
    pub(super) fn close_create_selection_of_dialog(&mut self, cx: &mut Context<Self>) {
        if self.ui.create_selection.as_ref().is_some_and(|c| matches!(c.target, CsTarget::Field(_))) {
            self.close_create_selection(cx);
        }
    }

    pub(super) fn close_create_selection(&mut self, cx: &mut Context<Self>) {
        if self.ui.create_selection.take().is_none() {
            return;
        }
        if let Some(e) = &self.edit {
            e.dialog.update(cx, |d, cx| {
                d.cs_target = None;
                cx.notify();
            });
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A pick while the dialog is open: toggles it in the Selection field.
    pub(super) fn cs_pick(&mut self, r: &Reference, kind: PickKind, cx: &mut Context<Self>) {
        let Some(cs) = &mut self.ui.create_selection else { return };
        // Faces and edges of parts, sketch regions and curves (Help: loops
        // continue across sketch edges).
        if !matches!(kind, PickKind::Face | PickKind::Edge | PickKind::SketchRegion | PickKind::SketchCurve) {
            return;
        }
        if let Some(i) = cs.seeds.iter().position(|x| x == r) {
            cs.seeds.remove(i);
        } else {
            cs.seeds.push(r.clone());
        }
        self.cs_update(cx);
    }

    /// Re-evaluate the criterion for the current seeds.
    fn cs_update(&mut self, cx: &mut Context<Self>) {
        let Some(cs) = &self.ui.create_selection else { return };
        let (seeds, c, patterns) = (cs.seeds.clone(), if cs.edges { cs.edge_kind } else { cs.face_kind }, cs.patterns);
        let found = match (&self.context, c) {
            (_, _) if seeds.is_empty() => Vec::new(),
            (Some(ctx), Criterion::BoundedFaces) => match seeds.iter().find(|r| matches!(r, Reference::Face(_))) {
                Some(seed) => {
                    let boundary: Vec<Reference> = seeds.iter().filter(|r| *r != seed).cloned().collect();
                    noshape_model::select::select_bounded(ctx, seed, &boundary)
                }
                None => seeds.iter().filter(|r| matches!(r, Reference::SketchRegion { .. })).cloned().collect(),
            },
            (Some(ctx), Criterion::EdgeLoop) => {
                let mut out = noshape_model::select::select_loops(ctx, &seeds);
                for s in seeds.iter().filter(|r| matches!(r, Reference::SketchEntity { .. })) {
                    out.extend(self.related(s, Criterion::EdgeLoop));
                }
                out
            }
            (Some(_), c) => {
                // Faces criteria grow faces, edge criteria grow edges.
                let mut out: Vec<Reference> = Vec::new();
                for s in &seeds {
                    let fits = match s {
                        Reference::Face(_) | Reference::SketchRegion { .. } => !cs.edges,
                        _ => cs.edges,
                    };
                    if fits {
                        out.extend(self.related(s, c));
                    }
                }
                out
            }
            (None, _) => Vec::new(),
        };
        let mut uniq: Vec<Reference> = Vec::new();
        for r in found {
            if !uniq.contains(&r) {
                uniq.push(r);
            }
        }
        if patterns && let Some(ctx) = &self.context {
            uniq = noshape_model::select::with_pattern_instances(ctx, &uniq);
        }
        if let Some(cs) = &mut self.ui.create_selection {
            cs.found = uniq;
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// [Add selection]: the result joins the selection (or the feature
    /// dialog's field) and the dialog resets, staying open.
    fn cs_add(&mut self, cx: &mut Context<Self>) {
        let Some(cs) = &mut self.ui.create_selection else { return };
        let found = std::mem::take(&mut cs.found);
        cs.seeds.clear();
        let target = cs.target.clone();
        match (&self.edit, target) {
            (_, CsTarget::Flatten(i)) => {
                if let Some(fl) = &mut self.ui.flatten {
                    for r in found {
                        let list = match (i, &r) {
                            (0, Reference::Face(_)) => &mut fl.faces,
                            (1, Reference::Edge(_)) => &mut fl.rips,
                            _ => continue,
                        };
                        if !list.contains(&r) {
                            list.push(r);
                        }
                    }
                }
                self.redraw_flatten(cx);
            }
            (Some(e), CsTarget::Field(field)) => {
                let dialog = e.dialog.clone();
                dialog.update(cx, |d, cx| {
                    let prev = d.active_query.replace(field.clone());
                    if let Some((_, filter, _)) = d.active_filter() {
                        let current = d.selected_refs();
                        for r in found {
                            let kind = match r {
                                Reference::Edge(_) => PickKind::Edge,
                                Reference::SketchEntity { .. } => PickKind::SketchCurve,
                                Reference::SketchRegion { .. } => PickKind::SketchRegion,
                                _ => PickKind::Face,
                            };
                            if super::kind_matches(kind, &r, filter) && !current.contains(&r) {
                                d.add_pick(r, cx);
                            }
                        }
                    }
                    d.active_query = prev.or(Some(field));
                });
            }
            _ => {
                for r in found {
                    if !self.selection.contains(&r) {
                        self.selection.push(r);
                    }
                }
            }
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Preview: the seeds are selected (orange), the found entities use the
    /// query highlight (live part-studio/387: translucent yellow-green).
    pub(super) fn cs_preview(&self) -> Option<(Vec<Reference>, Vec<Reference>)> {
        let cs = self.ui.create_selection.as_ref()?;
        Some((cs.seeds.clone(), cs.found.iter().filter(|r| !cs.seeds.contains(r)).cloned().collect()))
    }

    pub(super) fn render_create_selection(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.ui.create_selection.as_ref()?;
        // After the check: the labeler names every feature (~5 % of a dialog open's UI thread, for a panel rarely open).
        let labeler = self.labeler(cx);
        let cs = self.ui.create_selection.as_ref()?;
        let edges = cs.edges;
        let current = if edges { cs.edge_kind } else { cs.face_kind };
        let list: &'static [(Criterion, &'static str)] = if edges { &EDGE_KINDS } else { &FACE_KINDS };
        let n = cs.found.len();
        let all_faces = cs.found.iter().all(|r| matches!(r, Reference::Face(_) | Reference::SketchRegion { .. }));
        let all_edges = cs.found.iter().all(|r| matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. }));
        let noun = match (n, all_faces, all_edges) {
            (0, _, _) => "entities",
            (1, true, _) => "face",
            (_, true, _) => "faces",
            (1, _, true) => "edge",
            (_, _, true) => "edges",
            (1, _, _) => "entity",
            _ => "entities",
        };
        let result = format!("{n} {noun} selected");
        let tab = |label: &'static str, on: bool, to_edges: bool, cx: &mut Context<Self>| {
            // Live: 110 px halves, 12 px text, the selected one 500 blue with
            // a 2 px blue underline over the row's 1 px #eee rule.
            div()
                .id(label)
                .flex_1()
                .h(noshape_ui::md(25.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::medium()))
                .when(on && !noshape_ui::floating(), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(cs) = &mut this.ui.create_selection {
                        cs.edges = to_edges;
                    }
                    this.cs_update(cx);
                }))
        };
        let chips: Vec<AnyElement> = cs
            .seeds
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let r2 = r.clone();
                let r3 = r.clone();
                let id = SharedString::from(format!("cs-seed-{i}"));
                let cross = div().id(SharedString::from(format!("cs-seed-x-{i}")));
                let (row, cross) = if noshape_ui::floating() {
                    (crate::os_ui::query_row(id, labeler(r)), crate::os_ui::query_x(cross))
                } else {
                    let row = h_flex()
                        .id(id)
                        .h(noshape_ui::md(23.))
                        .pl(noshape_ui::spaced(6.))
                        .pr(noshape_ui::spaced(4.))
                        .text_size(noshape_ui::text_step(13.33))
                        .text_color(noshape_ui::role::text_label())
                        .hover(|d| d.bg(noshape_ui::pointed(with_alpha(noshape_ui::role::surface_panel(), 0.35))))
                        .child(div().flex_1().truncate().child(labeler(r)));
                    // Live: Onshape's selection-list × (7 px, #666), red on hover.
                    let mark = crate::ui::glyph("ui-clear", 9., noshape_ui::role::icon_faint()).group_hover("cs-seed-x", |s| s.text_color(noshape_ui::role::form_error()));
                    (row, cross.group("cs-seed-x").cursor_pointer().child(mark))
                };
                row.on_hover(cx.listener(move |this, on: &bool, _, cx| {
                        let want = on.then(|| r3.clone());
                        if this.ui.query_hover != want {
                            this.ui.query_hover = want;
                            this.refresh_scene(false, cx);
                        }
                    }))
                    .child(
                        cross
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                if let Some(cs) = &mut this.ui.create_selection {
                                    cs.seeds.retain(|x| *x != r2);
                                }
                                this.ui.query_hover = None;
                                this.cs_update(cx);
                            })),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = chips.is_empty();
        let field = if noshape_ui::floating() {
            crate::os_ui::query_box("cs-selection", "Selection", true, chips).track_focus(&cs.focus).cursor_default().mt(px(noshape_ui::row_gap(5.)))
        } else {
            v_flex()
                .id("cs-selection")
                .track_focus(&cs.focus)
                .mx(noshape_ui::inset(3.))
                .mt(noshape_ui::spaced(5.))
                .min_h(noshape_ui::md(26.))
                .max_h(noshape_ui::text_line(160.))
                .overflow_y_scroll()
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .border_color(noshape_ui::role::accent_fill())
                .bg(noshape_ui::role::row_hover())
                .child(
                    div()
                        .px(noshape_ui::spaced(6.))
                        .when(empty, |d| d.pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(13.33)))
                        .when(!empty, |d| d.pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(10.)))
                        .text_color(noshape_ui::role::text_secondary())
                        .child("Selection"),
                )
                .children(chips)
        };
        let patterns = cs.patterns;
        const PATTERNS: &str = "Select patterns";
        let checkbox = if noshape_ui::switches() {
            noshape_ui::toggle("cs-patterns", PATTERNS, patterns, false, noshape_ui::State::Idle).mt(noshape_ui::spaced(6.))
        } else {
            h_flex()
                .id("cs-patterns")
                .h(noshape_ui::md(27.))
                // Live 54b: 6 px under the Selection field.
                .mt(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(4.))
                .gap(noshape_ui::check_gap(4.))
                .cursor_pointer()
                .map(noshape_ui::check_field)
                .child(
                    div()
                        .size(noshape_ui::length::glyph_sm())
                        .rounded(noshape_ui::corner(3.))
                        .border_1()
                        .border_color(if patterns { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_field() })
                        .bg(if patterns { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(patterns, |d| d.child(Icon::new(IconName::Check).with_size(noshape_ui::glyph_step(10.)).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                        .map(|d| noshape_ui::check_frame(d, patterns)),
                )
                .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(PATTERNS))
        };
        let checkbox = crate::ui_script::mark(checkbox, || format!("checkbox:{PATTERNS}"))
            .debug_selector(|| "cs-patterns".into())
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(cs) = &mut this.ui.create_selection {
                    cs.patterns = !cs.patterns;
                }
                this.cs_update(cx);
            }));
        let enabled = n > 0;
        let add = crate::ui_script::mark(div().id("cs-add"), || "button:Add selection".into())
            .debug_selector(|| "cs-add".into())
            .w(noshape_ui::text_width(135.))
            .h(noshape_ui::item_height(27.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(noshape_ui::corner(3.5))
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .bg(noshape_ui::role::surface_panel())
            .text_size(noshape_ui::text_step(12.25))
            .text_color(noshape_ui::role::text_primary())
            .when(!enabled, |d| noshape_ui::off_label(d.text_color(noshape_ui::role::text_hint()), true, 0.4))
            .when(enabled, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::part_studio_criterion_button()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.cs_add(cx);
                if let Some(f) = this.ui.create_selection.as_ref().map(|c| c.focus.clone()) {
                    window.focus(&f, cx);
                }
            })))
            .map(noshape_ui::pane_button)
            .child("Add selection");
        let grab = cs.grab.clone();
        let (at, held) = (cs.pos, !cs.moved);
        Some(noshape_ui::placed_dialog(
            v_flex()
                .id("create-selection")
                .occlude()
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    // Header: title and a red ✕, no ✓ (live).
                    noshape_ui::narrow_header()
                        .child(
                            div()
                                .id("cs-title")
                                .flex_1()
                                .min_w_0()
                                
                                
                                .child("Create selection")
                                // Onshape's panel-dialog header: grab.
                                .cursor(CursorStyle::OpenHand)
                                .on_drag(CsMove(grab), |d, offset, _, cx| {
                                    *d.0.lock() = offset;
                                    cx.new(|_| CsMoveGhost)
                                }),
                        )
                        .child(
                            div()
                                .id("cs-close")
                                .debug_selector(|| "cs-close".into())
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_create_selection(cx))),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
                        .map(|d| noshape_ui::first_tabs(d, 0., px(0.)))
                        .child(tab("Faces", !edges, false, cx))
                        .child(tab("Edges", edges, true, cx)),
                )
                .child(self.render_cs_select(list, current, cs.list_open, cx))
                .child(field)
                .child(checkbox)
                .child(div().mx(noshape_ui::text_inset()).h(noshape_ui::xs(21.)).px(noshape_ui::inset(3.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(21.)).child(result))
                .child(h_flex().h(noshape_ui::md(27.)).mt(px(noshape_ui::row_gap(0.) / 2.)).px(noshape_ui::inset(3.)).justify_center().child(add))
                .child(
                    // ? help row (live 54b: 27 px, the ? centred 15.5 px down).
                    match noshape_ui::floating() {
                        true => noshape_ui::help_foot(4., true),
                        false => h_flex().h(noshape_ui::md(27.)).pt(noshape_ui::spaced(4.)).pr(noshape_ui::spaced(4.)).justify_end(),
                    }
                    .child(crate::ui::help_mark_or("Create selection", div().size(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).bg(with_alpha(noshape_ui::role::text_primary(), 0.55)).flex().items_center().justify_center().text_size(noshape_ui::text_step(10.)).text_color(noshape_ui::role::form_fill()).child("?"))),
                ),
            at,
            held,
        ))
    }

    /// The criterion select: a native `<select>` (live
    /// dom/dialog-create-selection.txt: 194 px, white, 1 px #d7d7d7 underline,
    /// 13.33 px black text, padding 1 6 1 / 20 px right for the arrow).
    fn render_cs_select(&self, list: &'static [(Criterion, &'static str)], current: Criterion, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let highlight = noshape_ui::role::part_studio_criterion();
        let rows = list.iter().map(|(k, label)| {
            let (k, on) = (*k, *k == current);
            div()
                .id(SharedString::from(format!("cs-opt-{label}")))
                .h(noshape_ui::xs(20.))
                .px(noshape_ui::spaced(6.))
                .flex()
                .items_center()
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::role::text_strong())
                .map(noshape_ui::menu_row)
                .map(|d| noshape_ui::page_option(d, on, highlight, noshape_ui::role::text_on_accent()))
                .child(*label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(cs) = &mut this.ui.create_selection {
                        if cs.edges {
                            cs.edge_kind = k;
                        } else {
                            cs.face_kind = k;
                        }
                        cs.list_open = false;
                    }
                    this.cs_update(cx);
                }))
        });
        let field_at = noshape_ui::Place::default();
        v_flex()
            .w(noshape_ui::row_width(194.))
            .child(
                h_flex()
                    .id("cs-kind")
                    .child(noshape_ui::keep_place(&field_at))
                    .debug_selector(|| "cs-kind".into())
                    .map(|d| match noshape_ui::floating() {
                        true => noshape_ui::select_box(d.mt(px(noshape_ui::row_gap(0.))), false),
                        false => d.h(noshape_ui::md(26.)).pl(noshape_ui::spaced(6.)).bg(noshape_ui::role::surface_panel()).map(|d| noshape_ui::line_inside(d, noshape_ui::role::border_subtle())).cursor_pointer(),
                    })
                    .child(div().flex_1().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_strong()).child(kind_label(current)))
                    // Live 54b: an 8 x 5 px #777 caret, its right end 6 px in from the select's.
                    .child(crate::ui::menu_arrow("ui-caret-down", 20., noshape_ui::role::text_mark()))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(cs) = &mut this.ui.create_selection {
                            cs.list_open = !cs.list_open;
                        }
                        cx.notify();
                    })),
            )
            // The list hangs from the field, over the rows below.
            .when(open, |d| {
                d.child(crate::ui::popup_anchor().child(
                    deferred(
                        anchored().snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(
                            v_flex()
                                .id("cs-kind-list").debug_selector(|| "cs-kind-list".into())
                                .occlude()
                                .w(px(if noshape_ui::floating() { 220. } else { 194. }))
                                .py(noshape_ui::spaced(1.))
                                .bg(noshape_ui::role::surface_panel())
                                .border_1()
                                .border_color(noshape_ui::role::border_tick_off())
                                .shadow(noshape_ui::control_shadow(2., 4., 0.2))
                                .map(noshape_ui::page_menu)
                                .children(rows)
                                .on_mouse_down_out(noshape_ui::press_elsewhere(&field_at, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    if let Some(cs) = &mut this.ui.create_selection {
                                        cs.list_open = false;
                                    }
                                    cx.notify();
                                }))),
                        ),
                    )
                    .with_priority(3),
                ))
            })
            .into_any_element()
    }

    /// Drag of the dialog header (bound on the viewport area).
    pub(super) fn cs_drag(&mut self, e: &DragMoveEvent<CsMove>, cx: &mut Context<Self>) {
        let grab = *e.drag(cx).0.lock();
        let p = e.event.position - e.bounds.origin - grab;
        let max_x = (e.bounds.size.width - KEPT_IN.width).max(px(0.));
        let max_y = (e.bounds.size.height - KEPT_IN.height).max(px(0.));
        if let Some(cs) = &mut self.ui.create_selection {
            cs.moved = true;
            cs.pos = point(p.x.clamp(px(0.), max_x), p.y.clamp(px(0.), max_y));
        }
        cx.notify();
    }
}
