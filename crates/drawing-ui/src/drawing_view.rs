//! Drawing tab: a sheet canvas rendered on the GPU with pan/zoom, the
//! drawing toolbar (views, dimensions, annotations, sheet setup, export),
//! selection and dragging of views and annotations, context menus and
//! inline property panels.
//!
//! Data flow: the committed [`Drawing`] lives in the document; while a tool
//! or drag is active the editor shows a *preview* copy. View geometry (HLR)
//! is computed in the background — fast polygonal first, exact afterwards
//! (skipped while interacting) — and cached by content in a [`ViewCache`];
//! the sheet is then assembled on the UI thread (cheap) and converted to
//! render data (see `drawing_scene`). Referenced Part Studios are
//! regenerated in the background; edits to them mark the drawing out of
//! date until Update (Ctrl+Q), like Onshape.

#[path = "drawing_ui_state.rs"]
mod ui_state;

use crate::actions::*;
use crate::doc_model::{DocEvent, DocModel};
use crate::drawing_scene::{self, Overlay};
use crate::gpu::{FrameResult, Gpu};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::v_flex;
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use glam::DVec3;
use noshape_model::custom::shape_hash::ShapeHashes;
use noshape_model::document::{TabContent, TabId};
use noshape_model::assembly::eval::AssemblyEvaluator;
use noshape_model::drawing::build::{BuiltSheet, PickTarget, SheetInfo, assemble_sheet};
use noshape_model::drawing::views::{self, SourceKey, Sources, ViewCache, ViewGeometry};
use noshape_model::drawing::*;
use noshape_model::regen::Regenerator;
use noshape_render::renderer::Uploader;
use noshape_render::worker::RenderJob;
use noshape_render::{Camera, Desk, Drawable, Instance, LinesHandle, MeshHandle, PointsHandle, Projection as CamProjection, Scene, Style, state};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

// The tool, pick, selection and drag types are GUI-free (shared with the
// agent API): noshape_scene::drawing_tools.
pub use noshape_scene::drawing_tools::{Button, DimTool, Drag, Pick, PickedPoint, Sel, TableTool, Tool};

/// A sheet's lines drawn at one zoom, and its shaded views' edges (hovered or selected, plain).
type ZoomedLines = (Option<LinesHandle>, Vec<(ViewId, LinesHandle, LinesHandle)>);

/// The pick ids of a view being placed, drawn grey: its edges and its own lines (hatch).
pub(crate) fn ghost_picks(built: &BuiltSheet, id: ViewId) -> HashSet<u32> {
    built.picks.iter().enumerate().filter(|(_, t)| matches!(t, PickTarget::View(v) | PickTarget::Edge { view: v, .. } if *v == id)).map(|(i, _)| i as u32).collect()
}

/// The pick ids of dangling annotations (drawn red).
fn dangling_picks(built: &BuiltSheet) -> HashSet<u32> {
    built.picks.iter().enumerate().filter(|(_, t)| matches!(t, PickTarget::Annotation(a) if built.dangling.contains(a))).map(|(i, _)| i as u32).collect()
}

/// The drag's mouse button.
pub fn drag_button(b: MouseButton) -> Button {
    match b {
        MouseButton::Left => Button::Left,
        MouseButton::Right => Button::Right,
        MouseButton::Middle => Button::Middle,
        _ => Button::Other,
    }
}

/// The gpui mouse button of a drag's button (`Other`: navigation buttons).
pub fn mouse_button(b: Button) -> MouseButton {
    match b {
        Button::Left => MouseButton::Left,
        Button::Right => MouseButton::Right,
        Button::Middle | Button::Other => MouseButton::Middle,
    }
}

/// Uploaded meshes with their linear colors.
pub type ColoredHandles = Vec<(MeshHandle, [f32; 4])>;

/// Top of the drawing tool dialogs: flush with the drawing area's top, over
/// the sheet chips (live drawing/122, 124, 127, 180, 200, 468, 494: y 76).
pub const DIALOG_TOP: f32 = 0.;

/// Inline property panels shown over the canvas.
pub enum Panel {
    /// `field`: a title block field's cell edited as a note (its key).
    Note { input: Entity<TextareaState>, edit: Option<u64>, pos: [f64; 2], height: Entity<InputState>, style: noshape_model::drawing::note::NoteStyle, field: Option<String> },
    /// Dimension properties (precision, units, tolerance, texts).
    Datum { edit: Option<u64>, anchor: [f64; 2], input: Entity<InputState> },
    /// `placed`: the symbols placed since it opened (help surface_finish:
    /// keep placing until ✓; ✕ takes them back).
    /// `input`: the first right cell; `spec` holds the type, checkboxes and
    /// lay (its cells live in `left` / `right`).
    SurfaceFinish { edit: Option<u64>, pos: [f64; 2], input: Entity<InputState>, placed: Vec<u64>, spec: noshape_model::drawing::SfSpec, left: [Entity<InputState>; 3], right: Vec<Entity<InputState>> },
    /// A table cell's text; `note`: the Note panel's style of a general
    /// table cell (live 743: the cell is a note).
    Cell { table: u64, row: usize, col: usize, input: Entity<TextareaState>, note: Option<Box<CellNote>> },
    SheetName { index: usize, input: Entity<InputState> },
    Rotation { view: ViewId, input: Entity<InputState> },
    TitleBlock { inputs: Vec<(String, Entity<InputState>)> },
    /// Depth of a new (`edit` None) or existing broken-out section.
    /// Live's panel: [Up to entity | Blind]; Up to entity takes a model
    /// point ("Depth of section cut") and ☐ Offset, Blind a Depth.
    /// `exclude`: Exclude from cut (assembly views); `picking`: its field
    /// takes clicks on parts.
    /// `add_point`: Spline point (the next click on the profile adds a point).
    BrokenOut { view: ViewId, edit: Option<usize>, profile: Vec<[f64; 2]>, spline: bool, up_to: bool, depth: Entity<InputState>, depth_ref: Option<PointRef>, offset: Option<Entity<InputState>>, exclude: Vec<noshape_model::BodyId>, picking: bool, add_point: bool },
    /// BOM cell: the value and "Override" (`enabled`: the row has a part number).
    /// Table cell › Resize: the column's width and the row height (sheet mm).
    CellResize { table: u64, col: usize, width: Entity<InputState>, height: Entity<InputState> },
    DatumTarget { id: u64, label: Entity<InputState>, area: usize, width: Entity<InputState>, height: Entity<InputState> },
    /// Image properties... (live 1613 (a)): read-only Document, Workspace,
    /// Reference (the image tab, a link) and Sheet.
    ImageProps { rows: Vec<(&'static str, String)>, tab: Option<TabId> },
}

/// The colours of what is hovered, picked or drawn on a sheet.
pub(crate) fn sheet_marks() -> &'static crate::theme::SheetMarks {
    &crate::theme::view().sheet
}
/// A highlighted line's width, px: live's 2 px solid with an antialiased pixel each side.
pub(crate) const LIT_LINE_PX: f32 = 3.0;
/// The linear grey under which the ground round the paper counts as dark ([`dark_desk`]).
const DARK_DESK: f32 = 0.1;

/// The Note panel of a general table cell edited in place: its style (font,
/// bold, italic, underline, strikethrough, alignments) and text height.
pub struct CellNote {
    pub style: noshape_model::drawing::note::NoteStyle,
    pub height: Entity<InputState>,
}

/// A context/dropdown menu entry acting on the editor.
pub type EditorAction = Rc<dyn Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>)>;

#[derive(Clone)]
pub enum MenuEntry {
    Item { label: SharedString, checked: bool, act: EditorAction, icon: Option<&'static str>, disabled: bool },
    Separator,
    Submenu(SharedString, Vec<MenuEntry>),
}

impl MenuEntry {
    pub fn item(label: impl Into<SharedString>, act: impl Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>) + 'static) -> Self {
        MenuEntry::Item { label: label.into(), checked: false, act: Rc::new(act), icon: None, disabled: false }
    }
    pub fn check(label: impl Into<SharedString>, checked: bool, act: impl Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>) + 'static) -> Self {
        MenuEntry::Item { label: label.into(), checked, act: Rc::new(act), icon: None, disabled: false }
    }
    /// Greyed out (shown but not clickable).
    pub fn disabled(mut self, on: bool) -> Self {
        if let MenuEntry::Item { disabled, .. } = &mut self {
            *disabled = on;
        }
        self
    }
    /// The tool icon shown in Onshape's toolbar dropdowns.
    pub fn with_icon(mut self, name: &'static str) -> Self {
        if let MenuEntry::Item { icon, .. } = &mut self {
            *icon = Some(name);
        }
        self
    }
}

/// A drawing toolbar dropdown (Onshape's editor list: 26 px rows, 18 px
/// tool icons, 13.33 px text), opened under the toolbar from its caret.
pub fn open_tool_menu(entries: &[MenuEntry], ed: &Entity<DrawingEditor>, e: &ClickEvent, window: &mut Window, cx: &mut App) {
    let (entries, ed2) = (entries.to_vec(), ed.clone());
    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, w, cx| fill_os_menu(m.toolbar_list(), &entries, &ed2, w, cx));
    if let Some(b) = window.click_bounds().filter(|_| noshape_ui::floating()) {
        // From a split tool's arrow: the menu starts at the tool's left edge.
        let tool = if b.size.width <= px(crate::ui::tool_caret_w()) { px(crate::ui::TOOL_CELL) } else { px(0.) };
        let group = Bounds { origin: point(b.left() - tool, b.top()), size: size(b.size.width + tool, b.size.height) };
        return crate::os_menu::open_under(group, 0., false, menu, window, cx);
    }
    let x = e.position().x - noshape_ui::spaced(34.);
    crate::os_menu::open_anchored(point(x, px(crate::ui::navbar_h() + 36.)), Anchor::TopLeft, menu, window, cx);
}

/// Once the menu is gone, what is under the resting pointer is hovered (a browser's hover follows the page under it:
/// live drw-sheet-rename's Part 1 popup after Rename...).
fn hover_after_menu(window: &mut Window) {
    window.on_next_frame(|window, _| {
        window.on_next_frame(|window, cx| {
            let event = MouseMoveEvent { position: window.mouse_position(), pressed_button: None, modifiers: window.modifiers() };
            window.dispatch_event(PlatformInput::MouseMove(event), cx);
        });
    });
}

/// Open a drawing panel's or list's right-click `menu` (its top edge 2 px under the pointer: dx 2442 (7)).
pub fn open_drawing_menu(position: Point<Pixels>, menu: Entity<crate::os_menu::OsMenu>, window: &mut Window, cx: &mut App) {
    crate::os_menu::open(position + point(px(0.), noshape_ui::spaced(2.)), menu, window, cx);
}

/// The sheet's right-click menu: its top 35 px above the pointer and its left edge 1 px right of it, so the pointer is
/// on its second row, at any height (live2 feel/rmb-probe: five pointer heights, s7 of drw-datum-copy-paste).
/// Where it fits there, its second row shows hovered, the pointer resting on it; a menu moved up to fit the window
/// has none (live2 11-15 takes: eight menus at the pointer with row 2 lit, three moved with none).
pub fn open_canvas_menu(position: Point<Pixels>, menu: Entity<crate::os_menu::OsMenu>, window: &mut Window, cx: &mut App) {
    let at = position + point(noshape_ui::hairline(), noshape_ui::spaced(-35.));
    // (Room down to the tab bar's top: live wf40 s57, a view's menu low in the sheet moved up, no row lit.)
    let fits = f32::from(at.y) + menu.read(cx).content_height() <= f32::from(crate::os_menu::menu_floor(window, position.y, cx));
    if fits {
        menu.update(cx, |m, _| m.hover_at(noshape_ui::spaced(35.)));
    }
    crate::os_menu::open(at, menu, window, cx);
}

/// [`fill_menu`] for Onshape's right-click menus ([`crate::os_menu`]).
pub fn fill_os_menu(mut menu: crate::os_menu::OsMenu, entries: &[MenuEntry], ed: &Entity<DrawingEditor>, window: &mut Window, cx: &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu {
    for e in entries {
        match e {
            MenuEntry::Item { label, checked, act, icon, disabled } => {
                let ed = ed.clone();
                let act = act.clone();
                // Live keeps the selection through these (drw-view-zoom-to-fit, -copy-paste, drw-callout-group-view,
                // -remove-from-group, drw-view-hide-auto-centermarks). (Remove foreshorten clears it: live's 11-26
                // drw-dimension-foreshorten re-take s10.)
                // (Split Hole table below: the part split off, live2 drw-hole-table-split; Split custom table below: the
                // original, live drw-custom-table-split s13.)
                // (Add node / Remove node keep the note: live2 drw-leader-add-node s11, drw-leader-remove-node s14; Group
                // annotation its callouts: qa workflows-1123 10 s23.)
                let keeps = matches!(label.as_ref(), "Copy" | "Paste" | "Zoom to fit" | "Group" | "Group annotation" | "Remove from group" | "Hide auto centermarks" | "Show all" | "Split Hole table below" | "Split custom table below" | "Add node" | "Remove node" | "Border frame" | "Border zones" | "Title block");
                let paste = label.as_ref() == "Paste";
                let handler: crate::os_ui::ClickHandler = Rc::new(move |_, window, cx| {
                    let act = act.clone();
                    ed.update(cx, |t, cx| {
                        // Paste lands at the pointer where Paste was clicked, not where the menu opened (live2
                        // drw-datum-copy-paste: both runs at that pointer + the copy's offset).
                        let at = t.to_sheet(t.local(window.mouse_position()));
                        if paste {
                            t.cursor = at;
                        }
                        t.menu_closed_at = Some(at);
                        act(t, window, cx);
                        // Live: a menu action that opens nothing leaves nothing selected (a view's Send to back, Show
                        // hidden lines; View properties keeps its view until it closes).
                        if !keeps && matches!(t.tool, Tool::Select) && !t.dialog_or_mode_open() && !t.selection.is_empty() {
                            t.selection.clear();
                            t.redraw(cx);
                        }
                        // What the menu closed over lights at once (live dx q2489 step 8: the view under the row).
                        if matches!(t.tool, Tool::Select) && !t.dialog_or_mode_open() {
                            t.cursor = at;
                            t.pointer_off = false;
                            t.update_hover(cx);
                        }
                    });
                    hover_after_menu(window);
                });
                let icon = icon.map(|n| crate::os_menu::MenuIcon::Named(SharedString::from(n)));
                menu = menu.item(crate::os_menu::OsMenuItem::Item { label: label.clone(), icon, checked: *checked, disabled: *disabled, handler: Some(handler), keys: Vec::new(), user: false, note: None, badge: None });
            }
            MenuEntry::Separator => menu = menu.separator(),
            MenuEntry::Submenu(label, children) => {
                let children = children.clone();
                let ed = ed.clone();
                menu = menu.submenu(label.clone(), window, cx, move |m, w, cx| fill_os_menu(m, &children, &ed, w, cx));
            }
        }
    }
    menu
}

impl DrawingEditor {
    /// Whether a dialog, panel or pick mode of the editor's is open (what a menu action may have started).
    pub fn dialog_or_mode_open(&self) -> bool {
        self.panel.is_some()
            || self.view_props.is_some()
            || self.sheet_props.is_some()
            || self.section_dlg.is_some()
            || self.aligned_dlg.is_some()
            || self.aligned_edit_request.is_some()
            || self.aux_dlg.is_some()
            || self.detail_dlg.is_some()
            || self.crop_dlg.is_some()
            || self.revision_dlg.is_some()
            || self.view_sketches.is_some()
            || self.color_dlg.is_some()
            || self.cell_panel.is_some()
            || self.note_color.is_some()
            || self.weld_dlg.is_some()
            || self.edge_condition_dlg.is_some()
            || self.callout_dlg.is_some()
            || self.stack_dlg.is_some()
            || self.table_dlg.is_some()
            || self.hole_dlg.is_some()
            || self.change_config.is_some()
            || self.gdt_dlg.is_some()
            || self.move_sheet.is_some()
            || self.table_props.is_some()
            || self.custom_tables.dlg.is_some()
            || self.linestyle.is_some()
            || self.hide_edges.is_some()
            || self.replicate_dlg.is_some()
            || self.palette.is_some()
            || self.datum_dlg.is_some()
            || self.table_tool.is_some()
            || self.hide_parts.is_some()
            || self.break_dlg.is_some()
            || self.centermark_dlg.is_some()
            || self.painter.is_some()
            || self.hatch_dlg.is_some()
            || self.inspection.is_some()
            || self.align_views.is_some()
            || self.rotate_to_edge.is_some()
            || self.zoom_window.is_some()
            || self.align_centermark.is_some()
            || self.align_auto_centermark.is_some()
            || self.row_rename.is_some()
            || self.measure.is_some()
            || self.insert.panel
            || self.insert.chooser.is_some()
    }
}

/// A finished computation of a sheet's views: the keys it was asked for and what it made.
struct Computed {
    asked: Vec<u64>,
    views: HashMap<ViewId, Arc<noshape_model::drawing::views::ViewGeometry>>,
}

/// What a [`DrawingEditor`] does once its numbers hold what they were placed on.
type AfterHold = Box<dyn FnOnce(&mut DrawingEditor, &mut Context<DrawingEditor>)>;

pub struct DrawingEditor {
    pub doc: Entity<DocModel>,
    pub tab: TabId,
    pub gpu: Gpu,
    target_id: u64,
    pub focus: FocusHandle,
    /// A dialog's first field (View properties' View orientation, Move to sheet's Sheet): focused when it opens (live
    /// drawing/1047, 1037: its 2 px blue underline); `first_due` focuses it at the next frame, `first_lit` is its state.
    pub(crate) first_field: FocusHandle,
    pub(crate) first_due: bool,
    pub(crate) first_lit: bool,
    /// Cached parts of the editor (toolbar, panel layer): see `crate::cached_slice`.
    slices: Option<DrSlices>,

    pub drawing: Drawing,
    pub preview: Option<Drawing>,
    pub sheet: usize,
    /// Sheets panel open (Onshape starts with it closed) and sorted by reference.
    pub sheets_open: bool,
    pub sheets_by_ref: bool,
    /// Base views (with their sheet's uid) by when what they show last changed, the latest at the end (`note_references`).
    pub(crate) refs_changed: Vec<(u32, ViewId)>,

    pub sources: Sources,
    regens: HashMap<SourceKey, Arc<Mutex<Regenerator>>>,
    /// Insert view on an empty sheet: its scale is set to fit once the
    /// picked source is regenerated (live 1812).
    pub insert_auto_scale: bool,
    /// The insert scale was set that way (not by the user): another pick sets it again (live 2133: Part 1 after its
    /// Part Studio takes the part's scale).
    pub insert_scale_was_auto: bool,
    assemblies: Arc<Mutex<AssemblyEvaluator>>,
    pub(crate) regenerating: HashSet<SourceKey>,
    /// Sources that couldn't be resolved (a deleted display state): retried
    /// only on Update.
    pub(crate) failed_sources: HashSet<SourceKey>,
    /// Change configuration…: the views that keep their model's place once its new geometry is in.
    pub(crate) held: noshape_model::drawing::HeldViews,
    /// The current sheet is an imported DWG / DXF's model space: its
    /// background (Preferences › Drawings: Dark view black, Light view white).
    model_bg: Option<u32>,
    /// Dimension tool: the sketch entity picked (SK7), and the open value box.
    pub sketch_dim_pick: Option<u32>,
    pub sketch_dim_edit: Option<crate::drawing_sketch_dim::SketchDimEdit>,
    pub info: SheetInfo,
    pub out_of_date: bool,
    /// Opened after its sources changed: the document at the drawing's
    /// `sources_at` and the sources still made from it until Update (qa5 D17).
    old_state: Vec<(noshape_model::Document, Vec<SourceKey>)>,
    /// An older drawing's views that have gone to another source: the ones they were numbered in, asked for.
    numbered_in: Vec<(SourceKey, Option<String>)>,
    /// The sheet's numbers that held nothing when they were last looked at ([`on_lines`]), and the search for what they
    /// were placed on.
    looked_at: Vec<Annotation>,
    pub(crate) hold_task: Option<Task<()>>,
    /// What waits for `hold_task` ([`Self::after_holding`]).
    after_hold: Vec<AfterHold>,
    /// Numbers placed on a view while it was a draft.
    on_draft: Vec<u64>,
    pub cache: Arc<ViewCache>,
    /// When the views' pending work started (perf log).
    work_since: Option<std::time::Instant>,
    pub geoms: HashMap<ViewId, Arc<ViewGeometry>>,
    compute_task: Option<Task<()>>,
    compute_again: bool,
    /// What the computation just finished was asked for and made, for the refresh that follows it.
    computed: Option<Computed>,
    /// Computations started so far.
    pub(crate) computes: usize,
    pub computing: bool,
    pub built: Option<Arc<BuiltSheet>>,

    // Camera: sheet point at the canvas center and pixels per millimeter.
    pub center: [f64; 2],
    pub zoom: f64,
    pub bounds: Bounds<Pixels>,
    /// How large the canvas's element is ([`Self::page_px`]).
    pub(crate) page: gpui_kit::Size<Pixels>,
    pub fitted: bool,

    // Rendering.
    lines: Option<LinesHandle>,
    lines_zoom: f64,
    /// The lines remade for a new zoom, off the UI thread.
    lines_task: Option<Task<()>>,
    fills: Option<MeshHandle>,
    /// Filled sheet text: (ink, dangling).
    texts: [Option<MeshHandle>; 2],
    /// Release management › Watermarks: the sheet's watermark text, and its
    /// mesh (rebuilt with the sheet).
    watermark: Option<String>,
    watermark_mesh: Option<MeshHandle>,
    /// Colored fills and texts (see `drawing_scene::sheet_colored`).
    colored: (ColoredHandles, ColoredHandles),
    /// Backdrops under the ink (see `drawing_scene::sheet_backdrops`).
    backdrops: ColoredHandles,
    paper: Option<(MeshHandle, MeshHandle, [f64; 2])>,
    overlay_handles: Option<(LinesHandle, PointsHandle)>,
    pub geometry_dirty: bool,
    frame_dirty: bool,
    seq: u64,
    last_presented: u64,
    /// `NOSHAPE_PERF`: each frame in flight's armed milestones (`perf::arm_frame_milestone`), logged at its present.
    frame_milestones: std::collections::VecDeque<(u64, Vec<String>)>,
    /// The opened drawing's views on screen (drawing_open.rs): 1 with geometry, 2 exact.
    pub(crate) open_stage: u8,
    /// The display cache (drawing_open.rs).
    pub(crate) cached_open: crate::drawing_open::CachedOpen,
    image: Option<Arc<RenderImage>>,
    /// The camera (centre, zoom, canvas size) the shown image was rendered for, and each submitted frame's by its seq.
    image_cam: Option<FrameCam>,
    /// How far the sheet's picture goes on past the canvas, behind the cards round it (`picture_area`).
    room: Edges<Pixels>,
    frame_cams: std::collections::VecDeque<(u64, FrameCam)>,
    _frames: Task<()>,

    // Interaction.
    pub tool: Tool,
    /// The pointer is over the sheet, and the app cursor shown there.
    canvas_hovered: bool,
    cursor_sync: crate::cursor::CursorSync,
    pub hover: Option<u32>,
    /// Where the pointer was when a menu row was clicked: what it then hovers reads lit until it moves (live2
    /// drw-note-move-to-title-block s8).
    pub menu_closed_at: Option<[f64; 2]>,
    /// A break line let go, with where: it stays lit until the pointer moves.
    pub dropped_break: Option<(PickTarget, [f64; 2])>,
    /// Esc pressed while a view is dragged: the preview stays while the button is held, the release puts the view back
    /// (live drawing-feel-1118 C2).
    pub view_drag_cancelled: bool,
    /// A dragged annotation's inference point less the press point (its text's middle for a dimension).
    pub drag_grab: Option<[f64; 2]>,
    /// The Projected view tool's parent is drawn picked: the view Insert view just placed (live 2068), until the tool
    /// places a view or ends.
    pub projection_parent_lit: bool,
    /// The Projected view tool came from Insert view: each view placed is the next one's parent.
    pub projection_chains: bool,
    pub hover_snap: Option<[f64; 2]>,
    pub selection: Vec<Sel>,
    /// The annotations a tool made, left by Esc: live keeps their grips drawn once the pointer moves off, until
    /// something else is hovered or pressed or the tab is left (stale paint, not drawn here; its reader reads it:
    /// live2 selection-after-esc on drw-dimension-angular, REQUESTS studios 17:02 (a)).
    pub esc_kept: Vec<Sel>,
    pub drag: Drag,
    pub cursor: [f64; 2],
    /// The pointer is on a panel, palette or menu over the sheet: a rebuild hovers nothing at the last `cursor`.
    pub pointer_off: bool,
    /// Where the last Select click was (sheet mm), until the pointer moves: a view it selected keeps its selection
    /// frame under the pointer (live's reader: VIEW right after a click on a view, EDGE once hovered again).
    pub click_still: Option<[f64; 2]>,
    pub overlay: Overlay,
    pub panel: Option<Panel>,
    /// View properties dialog (double-click a view; see `drawing_props`).
    pub view_props: Option<crate::drawing_props::ViewProps>,
    /// Insert view panel settings and its part chooser (see `drawing_insert`).
    pub insert: crate::drawing_insert::InsertViewState,
    /// Align views ▸ Vertically / Horizontally: (view to move, vertical)
    /// until the next click picks the view to align with.
    pub align_views: Option<(ViewId, bool)>,
    /// Align views done: the view aligned, the one it was aligned with and the pointer then; both read lit until the
    /// pointer moves or Esc (live2 drw-view-align-horizontally s4).
    pub aligned: Option<(ViewId, ViewId, [f64; 2])>,
    /// Rotate view vertically / horizontally: (view, vertical) until the
    /// next click picks the straight edge to line up.
    pub rotate_to_edge: Option<(ViewId, bool)>,
    /// Zoom window (`w`): armed, then the dragged box (canvas pixels).
    pub zoom_window: Option<Option<([f64; 2], [f64; 2])>>,
    /// Sheet properties panel (see `drawing_sheetprops`).
    pub sheet_props: Option<crate::drawing_sheetprops::SheetPropsState>,
    /// Drawing properties panel (see `drawing_drawprops`).
    pub drawing_props: crate::drawing_drawprops::DrawingPropsUi,
    /// Section view dialog (see `drawing_section`).
    pub section_dlg: Option<crate::drawing_section::SectionDlg>,
    /// The Aligned section view panel (see `drawing_aligned`).
    pub aligned_dlg: Option<crate::drawing_aligned::AlignedDlg>,
    /// Edit aligned section... asked (opened at the next render).
    pub aligned_edit_request: Option<ViewId>,
    /// Auxiliary view dialog (see `drawing_aux`) and its label text.
    pub aux_dlg: Option<crate::drawing_aux::AuxDlg>,
    pub aux_letter: String,
    /// Edit auxiliary view: the view and its dialog.
    pub aux_edit: Option<(noshape_model::drawing::ViewId, crate::drawing_aux::AuxDlg)>,
    /// Detail view dialog (see `drawing_detail`) and its label text.
    pub detail_dlg: Option<crate::drawing_detail::DetailDlg>,
    pub crop_dlg: Option<crate::drawing_crop::CropDlg>,
    pub chooser: crate::drawing_chooser::ChooserState,
    pub shaded: crate::drawing_shaded::ShadedViews,
    /// Revision table dialog (drawing_revision.rs).
    pub revision_dlg: Option<crate::drawing_revision::RevisionDlg>,
    /// Show/hide sketches dialog (drawing_view_sketches.rs).
    pub view_sketches: Option<crate::drawing_view_sketches::ViewSketchesDlg>,
    /// Documents at versions, for pinned view references.
    pub version_docs: HashMap<String, noshape_model::Document>,
    /// Color dialog (drawing_color.rs).
    pub color_dlg: Option<crate::drawing_color::ColorDlg>,
    /// Reference manager (drawing_refs.rs).
    pub ref_manager: Option<crate::drawing_refs::RefManager>,
    /// Other documents' versions this drawing shows: version name and whether a newer one exists, by
    /// [`crate::drawing_refs::ext_info_key`] (read off the UI thread, drawing_refs.rs `check_ext_refs`).
    pub ext_info: HashMap<String, (String, bool)>,
    pub ext_checking: bool,
    /// Selected table cells (drawing_cells.rs).
    pub cell_sel: Option<crate::drawing_cells::CellSel>,
    /// A BOM / cut list table just placed (selected), until the next press: live's recorder reads no EDGE under it
    /// then, as it does once the table is clicked (drw-bom-*).
    pub placed_table: Option<u64>,
    /// A table just made by the Table dialog's ✓, its first cell in the Note editor: still the Table tool and not yet in
    /// live's recorded state (live 2184); a double-clicked cell clears it.
    pub fresh_table: Option<u64>,
    /// The floating Cell panel of the selected general table cells.
    pub cell_panel: Option<crate::drawing_cell_panel::CellPanel>,
    /// The Note panel's "Note color" panel.
    pub note_color: Option<crate::drawing_note_color::NoteColorDlg>,
    /// Paste as table: the cells waiting for the placing click.
    pub paste_table: Option<noshape_scene::drawing_tools::paste_html::PastedTable>,
    /// Note tool: the leader anchored by the first click (on a snap point).
    pub note_leader: Option<Leader>,
    /// Geometric tolerance tool: the model point of `note_leader`.
    pub leader_ref: Option<PointRef>,
    /// A cutting line being dragged: its view, whether its model point was
    /// lost and where it was drawn when the drag started.
    pub cut_drag: Option<(ViewId, bool, Vec<[f64; 2]>)>,
    /// The open note editor's property fields (shown as their values).
    /// Add leader on a note: where the new leader starts (`drawing_leaders`).
    pub leader_from: Option<noshape_model::drawing::LeaderStart>,
    /// The selected note leader (note, leader): drawn amber with its nodes
    /// (live drw2 10-21 g (1)).
    pub leader_sel: Option<(u64, usize)>,
    /// The broken-out section a context menu was opened on (live: Edit
    /// section... / Remove section only there).
    pub menu_broken_out: Option<(ViewId, usize)>,
    /// Weld symbol dialog (drawing_weld.rs).
    pub weld_dlg: Option<crate::drawing_weld::WeldDlg>,
    pub edge_condition_dlg: Option<crate::drawing_edge_condition::EdgeConditionDlg>,
    /// The note editor's formatting ruler (drawing_ruler.rs).
    pub ruler: crate::drawing_ruler::RulerState,
    /// Callout dialog and Add stacked callouts panel (drawing_callout.rs).
    pub callout_dlg: Option<crate::drawing_callout::CalloutDlg>,
    pub stack_dlg: Option<crate::drawing_callout::StackDlg>,
    /// BOM / cut list table dialog (drawing_table_dlg.rs).
    pub table_dlg: Option<crate::drawing_table_dlg::TableDlg>,
    /// The Hole table dialog (with the Hole table tool).
    pub hole_dlg: Option<crate::drawing_hole_table::HoleTableDlg>,
    /// Broken-out section › End type picked before the profile closes: Blind (else Up to entity; live
    /// drw-broken-out-blind).
    pub bo_start_blind: bool,
    /// Sheets panel › reference › Change configuration... (S6).
    pub change_config: Option<crate::drawing_config::ChangeConfigDlg>,
    /// Geometric tolerance dialog (drawing_gdt.rs).
    pub gdt_dlg: Option<crate::drawing_gdt::GdtDlg>,
    /// Custom tables: the dialog and the evaluated tables.
    pub custom_tables: crate::drawing_custom_table::CustomState,
    /// Dimension tool: the "+" marks at straight edges' near ends and
    /// midpoints, woken by approaching the edge and kept while the tool is
    /// active (live request 1662 (b); sheet mm).
    pub woken_plus: Vec<[f64; 2]>,
    /// Dimension tool: where the picked circle was clicked (sheet mm; its hourglass mark).
    pub dim_circle_spot: Option<[f64; 2]>,
    /// The sheet frame line's dimension, drawn by a click on empty paper and not made yet.
    pub frame_dim: Option<Annotation>,
    /// 2 point linear: the points of the dimension just placed, their discs kept until the next pick or the tool ends
    /// (live drw-dimension-point-to-point-vertical s4).
    pub dim_kept_points: Vec<PickedPoint>,
    /// Sketch tools: endpoints hovered so far (SK8: the cursor aligns with
    /// them along red dotted inference lines).
    pub woken_points: Vec<[f64; 2]>,
    /// Datum tool: the annotation line the datum's triangle was put on.
    pub datum_on: Option<noshape_model::drawing::DatumOn>,
    /// Datum tool: the view point the triangle was put on.
    pub datum_at: Option<(ViewId, [f64; 2])>,
    /// Datum tool: the straight edge the triangle was put on (`datum_at`'s view coordinates).
    pub datum_edge: Option<([f64; 2], [f64; 2])>,
    /// Datum target tool: the letter of the set being placed (A1, A2…; a
    /// new run of the tool starts the next letter's set).
    pub datum_target_letter: Option<char>,
    /// Where the last right-click menu opened (editor px), and the small
    /// dialogs opened from it.
    pub menu_at: [f64; 2],
    /// A right-click menu of the drawing's own (the canvas', a sheet tab's) while it is open: in live's drawing iframe.
    pub frame_menu: Option<WeakEntity<crate::os_menu::OsMenu>>,
    /// The table a right-click menu was opened on (hovered while the menu is up).
    pub menu_table: Option<u64>,
    /// The callout just placed with the Callout tool and the pointer where the click was.
    pub placed_callout: Option<(u64, [f64; 2])>,
    /// The Sheets panel's reference row under the pointer (its key): live's hover popup of its name and version.
    pub sheets_ref_hover: Option<String>,
    /// The reference row last right-clicked and where (its hover outlasts the menu while the pointer stays there).
    pub sheets_ref_menu_at: Option<(String, Point<Pixels>)>,
    /// The Sheets panel's reference row clicked or right-clicked: filled as selected until Escape or another pick.
    pub sheets_ref_selected: Option<String>,
    /// The ordinate group Add to ordinate dimension group is adding to, and its values as they were (live lists
    /// those until the tool ends).
    pub ordinate_extending: Option<(u64, String)>,
    /// Add to ordinate dimension group has added a value since the menu (the reader lights the view from then on).
    pub ordinate_added: bool,
    /// The toolbar tool under the pointer, for its help popover ([`crate::drawing_help`]).
    pub help_hover: Option<crate::drawing_help::HelpHover>,
    pub move_sheet: Option<crate::drawing_move_sheet::MoveSheetDlg>,
    pub table_props: Option<crate::drawing_move_sheet::TablePropsDlg>,
    pub linestyle: Option<crate::drawing_linestyle::LinestyleDlg>,
    pub hide_edges: Option<crate::drawing_hide_edges::HideEdgesDlg>,
    pub section_edit: Option<crate::drawing_section_edit::SectionEdit>,
    /// Select for replication / the Replicate region dialog.
    pub replication: Option<crate::drawing_replicate::Replication>,
    pub replicate_dlg: Option<crate::drawing_replicate::ReplicateDlg>,
    /// The dimension palette / hole callout panel (double-click).
    pub palette: Option<crate::drawing_palette::PaletteDlg>,
    /// Ctrl+C just copied: the next click on the empty sheet only marks where Ctrl+V pastes, the selection kept (live2
    /// drw-view-copy-paste-keys).
    pub copy_armed: bool,
    /// The last left press (when, where): a dimension's palette needs a quicker, closer double-click than the OS's.
    pub last_press: Option<(crate::drawing_tools::PressTime, Point<Pixels>)>,
    /// The "±0.1" launcher beside a selected dimension.
    pub launcher: crate::drawing_launcher::Launcher,
    /// The Datum dialog (Datum / Datum target tabs).
    pub datum_dlg: Option<crate::drawing_datum::DatumDlg>,
    /// Styles panel › Text gap spinbox: (annotation, field, its subscription).
    /// Styles panel spinboxes: Text gap, Geometry gap, Extension past line.
    pub styles_gap: [Option<(u64, Entity<InputState>, Subscription)>; 3],
    pub table_tool: Option<crate::drawing_table_tool::TableToolDlg>,
    /// Show/hide parts dialog (drawing_hide_parts.rs).
    pub hide_parts: Option<crate::drawing_hide_parts::HidePartsDlg>,
    pub detail_label: String,
    /// Break view dialog (see `drawing_break`).
    pub break_dlg: Option<crate::drawing_break::BreakDlg>,
    /// Shift+Q: midpoints and quadrant points snap for the current dimension command.
    pub snap_mid_quad: bool,
    /// Placement inference lines (sheet mm) while placing or dragging annotations.
    pub infer_lines: Vec<([f64; 2], [f64; 2])>,
    /// `s` shortcut toolbar position (canvas px) and `[` Measure picks (see `drawing_keys`).
    pub shortcut_toolbar: Option<[f64; 2]>,
    /// Centermark dialog and Align centermark (see `drawing_centermark`).
    pub centermark_dlg: Option<crate::drawing_centermark::CentermarkDlg>,
    pub align_centermark: Option<u64>,
    /// Align centermark on an automatic centermark (view, center key).
    pub align_auto_centermark: Option<(ViewId, [i64; 2])>,
    /// Format painter (see `drawing_painter`).
    pub painter: Option<crate::drawing_painter::PainterState>,
    /// Right-side panels (Inspection table, Styles, MBD status; see
    /// `drawing_panels`) and the item a panel row cross-highlights.
    pub right_panel: Option<crate::drawing_panels::RightPanel>,
    /// MBD status panel › Model (0 Current sheet, 1 All models, then the parts).
    pub mbd_model: usize,
    /// Selected rows of the Sheets panel (sheet indices).
    pub sheet_rows: Vec<usize>,
    /// Selected views under closed sheets (sheet index, view): view ids count from 1 on each sheet.
    pub closed_views: Vec<(usize, ViewId)>,
    /// The view last clicked in the Sheets panel: its reference's row is tinted while it stays selected.
    pub sheets_clicked_view: Option<ViewId>,
    /// The Sheets panel's Shift+N "Rename" popup: its row and field.
    pub row_rename: Option<(crate::drawing_extra::RowRename, Entity<InputState>)>,
    /// The Shift+/ Keyboard shortcuts sheet (app-core's, shared by the studios).
    pub shortcut_sheet: Option<(Entity<crate::shortcut_sheet::ShortcutSheet>, Subscription)>,
    /// While sheet rows are dragged: the row the drop goes before (the
    /// number of sheets: after the last), shown as a blue line (S8).
    pub sheet_drop: Option<usize>,
    /// The note edited in place (its sheet text is hidden under the editor).
    pub inplace_hidden: Option<u64>,
    /// The general table cell edited in place (table, row, column).
    pub inplace_cell: Option<(u64, usize, usize)>,
    /// A title block field edited in place: its cell's text is hidden.
    pub inplace_field: Option<String>,
    pub panel_highlight: Option<Sel>,
    /// The edge the Edge condition symbol tool's first click picked, drawn selected until its next click (live
    /// drw-edge-condition; Weld symbol's isn't). See [`Self::lit_tool_edge`].
    pub tool_edge: Option<Sel>,
    /// Points the Sketch point tool placed since it was chosen: in the open drawing sketch until the tool ends (live
    /// 2442: not in the drawing's data until Escape).
    pub tool_points: Vec<noshape_sketch::EntityId>,
    /// The newest sketch entity and annotation ids when the tool started (what it made is newer).
    pub tool_start: (u32, u64),
    /// The selected datum target whose hidden dimensions the preview shows.
    pub target_dims_shown: Option<u64>,
    pub insp_table: crate::drawing_panels::InspectionTableUi,
    /// Inserted image textures (see `drawing_images`).
    pub image_cache: crate::drawing_images::ImageCache,
    /// The hovered drawing-sketch constraint glyph (constraint id).
    pub glyph_hover: Option<u32>,
    /// The sketch entity whose glyphs show.
    pub glyph_entity: Option<u32>,
    /// A clicked constraint glyph (constraint, its entity): Delete removes it.
    pub glyph_selected: Option<(u32, u32)>,
    /// Hatch region dialog (see `drawing_hatch`).
    pub hatch_dlg: Option<crate::drawing_hatch::HatchDlg>,
    /// Inspection item dialog (see `drawing_inspection`).
    pub inspection: Option<crate::drawing_inspection::InspectionDlg>,
    pub measure: Option<Vec<noshape_scene::drawing_tools::MeasurePick>>,
    /// The Measure panel's Show dual unit.
    pub measure_dual: bool,
    /// The Measure panel's unit (an index of `drawing_tools::MEASURE_UNITS`), None for the drawing's own.
    pub measure_unit: Option<usize>,
    pub status: Option<SharedString>,
    /// The green success bubble at the top centre of the sheet (`show_toast`)
    /// and its generation (a newer one replaces it).
    pub toast: Option<SharedString>,
    pub toast_gen: u64,
    /// Its colour (green success, blue info).
    pub toast_kind: crate::os_ui::BubbleKind,
    /// The document's notice that shows (whether it is an error), and those that wait for it.
    pub notice: Option<(bool, String)>,
    notices: crate::toasts::ToastQueue<bool>,
    pub _subs: Vec<Subscription>,
}

impl Focusable for DrawingEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl DrawingEditor {
    /// A green success bubble at the top centre of the sheet (live: "✓
    /// Successfully replicated 7/7 annotations ×"), gone after 5.1 s (live2 feedback.json toasts.success) or on ×; a
    /// second one replaces it, a hover doesn't hold it.
    pub fn show_toast(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.show_message(text, crate::os_ui::BubbleKind::Success, Some(std::time::Duration::from_millis(5100)), cx);
    }

    /// The bubble at the top centre of the sheet, closed after `close_after`
    /// (None: only by ×).
    pub fn show_message(&mut self, text: impl Into<SharedString>, kind: crate::os_ui::BubbleKind, close_after: Option<std::time::Duration>, cx: &mut Context<Self>) {
        self.toast_kind = kind;
        self.toast_gen += 1;
        let generation = self.toast_gen;
        self.toast = Some(text.into());
        if let Some(after) = close_after {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                let _ = this.update(cx, |this, cx| {
                    if this.toast_gen == generation {
                        this.toast = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    fn notice_parts(&mut self) -> (&mut crate::toasts::ToastQueue<bool>, &mut Option<(bool, String)>) {
        (&mut self.notices, &mut self.notice)
    }

    fn show_notice(&mut self, error: bool, msg: &str, cx: &mut Context<Self>) {
        let turn = self.notices.turn();
        crate::toasts::notice(self, Self::notice_parts, (error, msg.to_string()), cx);
        if self.notices.turn() != turn {
            self.time_notice(cx);
        }
    }

    /// As in the Part Studio: an error stays until ×.
    fn time_notice(&mut self, cx: &mut Context<Self>) {
        if self.notice.as_ref().is_some_and(|(error, _)| !error) {
            let doc = self.doc.clone();
            crate::toasts::time(self, Self::notice_parts, &doc, std::time::Duration::from_secs(5), cx);
        }
    }

    fn render_notice(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.notices.pump(&mut self.notice) {
            self.time_notice(cx);
        }
        let (error, msg) = self.notice.clone()?;
        let kind = if error { crate::ui::AlertKind::Error } else { crate::ui::AlertKind::Info };
        let bubble = crate::doc_model::notice_bubble("dr-notice", kind, msg, &self.doc, |_, _, _| {}, cx).into_any_element();
        let toasts = crate::toasts::column(Some(bubble))?;
        Some(div().absolute().top(noshape_ui::spaced(8.)).left_0().right_0().flex().justify_center().child(toasts).into_any_element())
    }

    fn render_toast(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(notice) = self.render_notice(cx) {
            return Some(notice);
        }
        let text = self.toast.clone()?;
        let entity = cx.entity().downgrade();
        let close = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let _ = entity.update(cx, |this, cx| {
                this.toast = None;
                cx.notify();
            });
        };
        Some(div().absolute().top(noshape_ui::spaced(8.)).left_0().right_0().flex().justify_center().child(crate::os_ui::message_bubble("dr-toast", self.toast_kind, text, close, cx)).into_any_element())
    }

    pub fn new(doc: Entity<DocModel>, tab: TabId, gpu: Gpu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Read before `doc` moves into the view: the document's assembly evaluator (derived parts' sources, DER8).
        let assemblies = doc.read(cx).assemblies.clone();
        let (target_id, rx) = gpu.register_target();
        let frames = cx.spawn_in(window, async move |this, cx| {
            while let Ok(res) = rx.recv().await {
                if this.update_in(cx, |this: &mut DrawingEditor, window, cx| this.present(res, window, cx)).is_err() {
                    break;
                }
            }
        });
        let subs = vec![cx.subscribe_in(&doc, window, |this: &mut Self, _, ev: &DocEvent, _window, cx| match ev {
            DocEvent::TabChanged(t) if *t == this.tab => this.reload(cx),
            DocEvent::TabChanged(t) => this.studio_changed(*t, cx),
            DocEvent::Reloaded | DocEvent::TabsChanged | DocEvent::UnitsChanged { .. } => {
                // A step was undone (there is one to redo), not written by an agent.
                let undone = matches!(ev, DocEvent::Reloaded) && this.doc.read(cx).session.undo_tops().1.is_some();
                if undone {
                    this.held = Default::default();
                }
                let before = undone.then(|| this.drawing.sheets.clone());
                this.reload(cx);
                // An undo leaves nothing selected (live hm1224-drw-sectiondrag s64, -sectline s49, -viewdrag2 s23).
                if before.is_some_and(|b| b != this.drawing.sheets) {
                    this.selection.clear();
                    this.redraw(cx);
                }
                let mut tabs: Vec<TabId> = this.sources.keys().map(|k| k.tab).collect();
                tabs.dedup();
                for t in tabs {
                    this.studio_changed(t, cx);
                }
            }
            DocEvent::Error(msg) => this.show_notice(true, msg, cx),
            DocEvent::Info(msg) => this.show_notice(false, msg, cx),
            DocEvent::NoticeOver(msg) => crate::toasts::over(this, Self::notice_parts, msg, cx),
            _ => {}
        })];
        let drawing = match doc.read(cx).session.doc.tab(tab).map(|t| &t.content) {
            Some(TabContent::Drawing(d)) => d.clone(),
            _ => Drawing::default(),
        };
        // The drawing opens on the sheet last shown.
        let first_sheet = drawing.active_sheet.min(drawing.sheets.len().saturating_sub(1));
        let mut this = Self {
            doc,
            tab,
            gpu,
            target_id,
            focus: cx.focus_handle(),
            first_field: cx.focus_handle(),
            first_due: false,
            first_lit: false,
            slices: None,
            drawing,
            preview: None,
            sheet: first_sheet,
            sheets_open: false,
            sheets_by_ref: false,
            refs_changed: Vec::new(),
            sources: Sources::new(),
            regens: HashMap::new(),
            insert_auto_scale: false,
            insert_scale_was_auto: false,
            assemblies,
            regenerating: HashSet::new(),
            failed_sources: HashSet::new(),
            held: Default::default(),
            model_bg: None,
            sketch_dim_pick: None,
            sketch_dim_edit: None,
            info: SheetInfo::default(),
            out_of_date: false,
            old_state: Vec::new(),
            numbered_in: Vec::new(),
            looked_at: Vec::new(),
            hold_task: None,
            after_hold: Vec::new(),
            on_draft: Vec::new(),
            cache: Arc::new(ViewCache::new()),
            work_since: None,
            geoms: HashMap::new(),
            compute_task: None,
            compute_again: false,
            computed: None,
            computes: 0,
            computing: false,
            built: None,
            center: [210.0, 148.5],
            zoom: 2.0,
            bounds: Bounds::default(),
            page: Default::default(),
            fitted: false,
            lines: None,
            lines_zoom: 0.0,
            lines_task: None,
            fills: None,
            texts: [None, None],
            watermark: None,
            watermark_mesh: None,
            colored: (Vec::new(), Vec::new()),
            backdrops: Vec::new(),
            paper: None,
            overlay_handles: None,
            geometry_dirty: true,
            frame_dirty: true,
            seq: 0,
            last_presented: 0,
            frame_milestones: Default::default(),
            open_stage: 0,
            cached_open: Default::default(),
            image: None,
            image_cam: None,
            room: Edges::default(),
            frame_cams: Default::default(),
            _frames: frames,
            tool: Tool::Select,
            canvas_hovered: false,
            cursor_sync: Default::default(),
            hover: None,
            aligned: None,
            menu_closed_at: None,
            dropped_break: None,
            view_drag_cancelled: false,
            drag_grab: None,
            projection_parent_lit: false,
            projection_chains: false,
            hover_snap: None,
            selection: Vec::new(),
            esc_kept: Vec::new(),
            drag: Drag::None,
            cursor: [0.0, 0.0],
            pointer_off: false,
            click_still: None,
            overlay: Overlay::default(),
            panel: None,
            view_props: None,
            insert: Default::default(),
            align_views: None,
            rotate_to_edge: None,
            zoom_window: None,
            sheet_props: None,
            drawing_props: Default::default(),
            section_dlg: None,
            aligned_dlg: None,
            aligned_edit_request: None,
            break_dlg: None,
            detail_dlg: None,
            crop_dlg: None,
            chooser: Default::default(),
            shaded: Default::default(),
            revision_dlg: None,
            view_sketches: None,
            hide_parts: None,
            weld_dlg: None,
            edge_condition_dlg: None,
            ruler: Default::default(),
            callout_dlg: None,
            stack_dlg: None,
            table_dlg: None,
            hole_dlg: None,
            bo_start_blind: false,
            change_config: None,
            gdt_dlg: None,
            custom_tables: Default::default(),
            woken_plus: Vec::new(),
            dim_circle_spot: None,
            frame_dim: None,
            dim_kept_points: Vec::new(),
            woken_points: Vec::new(),
            datum_on: None,
            datum_at: None,
            datum_edge: None,
            datum_target_letter: None,
            menu_at: [0.0; 2],
            frame_menu: None,
            menu_table: None,
            placed_callout: None,
            sheets_ref_hover: None,
            sheets_ref_menu_at: None,
            sheets_ref_selected: None,
            ordinate_extending: None,
            ordinate_added: false,
            help_hover: None,
            move_sheet: None,
            table_props: None,
            linestyle: None,
            hide_edges: None,
            section_edit: None,
            replication: None,
            replicate_dlg: None,
            palette: None,
            copy_armed: false,
            last_press: None,
            launcher: Default::default(),
            datum_dlg: None,
            styles_gap: [None, None, None],
            table_tool: None,
            note_leader: None,
            leader_ref: None,
            cut_drag: None,
            leader_from: None,
            leader_sel: None,
            menu_broken_out: None,
            cell_sel: None,
            placed_table: None,
            fresh_table: None,
            cell_panel: None,
            note_color: None,
            ref_manager: None,
            ext_info: HashMap::new(),
            ext_checking: false,
            color_dlg: None,
            version_docs: HashMap::new(),
            paste_table: None,
            detail_label: String::new(),
            aux_dlg: None,
            aux_letter: String::new(),
            aux_edit: None,
            snap_mid_quad: false,
            infer_lines: Vec::new(),
            shortcut_toolbar: None,
            centermark_dlg: None,
            align_centermark: None,
            align_auto_centermark: None,
            painter: None,
            inspection: None,
            hatch_dlg: None,
            glyph_hover: None,
            glyph_entity: None,
            glyph_selected: None,
            image_cache: Default::default(),
            right_panel: None,
            mbd_model: 0,
            sheet_rows: Vec::new(),
            closed_views: Vec::new(),
            sheets_clicked_view: None,
            row_rename: None,
            shortcut_sheet: None,
            sheet_drop: None,
            inplace_hidden: None,
            inplace_cell: None,
            inplace_field: None,
            panel_highlight: None,
            tool_edge: None,
            tool_points: Vec::new(),
            tool_start: (0, 0),
            target_dims_shown: None,
            insp_table: Default::default(),
            measure: None,
            measure_dual: false,
            measure_unit: None,
            status: None,
            toast: None,
            toast_gen: 0,
            toast_kind: crate::os_ui::BubbleKind::Success,
            notice: None,
            notices: Default::default(),
            _subs: subs,
        };
        this.old_state = this.load_old_state(cx);
        // The document's and the tab's names, the user: properties read them
        // from the start, not after the first edit.
        this.update_info(cx);
        this.start_loading_timer(cx);
        this.ensure_sources(false, cx);
        this.refresh(cx);
        // Preferences › Theming sets the graphics preferences again: the sheet's marks in the new look.
        this._subs.push(cx.observe_global::<crate::graphics_prefs::GraphicsGlobal>(|this, cx| this.redraw(cx)));
        // Another document may get a newer version meanwhile (live 2303: the update icon comes without a reload).
        this._subs.push(cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if window.is_window_active() {
                this.check_ext_refs(true, cx);
            }
        }));
        this
    }

    // ------------------------------------------------------------ model

    pub fn display(&self) -> &Drawing {
        self.preview.as_ref().unwrap_or(&self.drawing)
    }

    /// The editor state picking reads (see `noshape_scene::drawing_tools::SheetPick`).
    pub fn pk(&self) -> noshape_scene::drawing_tools::SheetPick<'_> {
        noshape_scene::drawing_tools::SheetPick { display: self.display(), sheet: self.sheet, built: self.built.as_deref(), geoms: &self.geoms, tool: &self.tool, hover: self.hover, cursor: self.cursor, zoom: self.zoom, snap_mid_quad: self.snap_mid_quad, drawing: &self.drawing, selection: &self.selection, sources: &self.sources }
    }

    pub fn current_sheet(&self) -> &Sheet {
        let d = self.display();
        &d.sheets[self.sheet.min(d.sheets.len().saturating_sub(1))]
    }

    /// The current sheet of the drawing itself, without a preview's pending view.
    pub fn drawing_sheet(&self) -> &Sheet {
        &self.drawing.sheets[self.sheet.min(self.drawing.sheets.len().saturating_sub(1))]
    }

    fn update_info(&mut self, cx: &App) {
        let d = self.doc.read(cx);
        // Evaluated custom tables stay until they are re-evaluated.
        let custom_tables = std::mem::take(&mut self.info.custom_tables);
        self.info = SheetInfo { doc_name: d.name().to_string(), user_name: noshape_store::local_user_name(), drawing_name: d.session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default(), revisions: crate::drawing_revision::revisions(d, self.tab), custom_tables, held_callout: None };
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.update_info(cx);
        let made_from = views::source_states(&self.drawing);
        let places: Vec<_> = self.drawing.sheets.get(self.sheet).iter().flat_map(|s| s.views.iter().map(|v| (v.id, v.position))).collect();
        if let Some(TabContent::Drawing(d)) = self.doc.read(cx).session.doc.tab(self.tab).map(|t| &t.content) {
            // Undoing a sheet's views keeps its scale shown (live; qa5 D14).
            let shown: Vec<u32> = self.drawing.sheets.iter().filter(|s| s.scale_shown || !s.views.is_empty()).map(|s| s.uid).collect();
            let d = d.clone();
            self.note_references(&d);
            self.drawing = d;
            for s in &mut self.drawing.sheets {
                s.scale_shown |= shown.contains(&s.uid);
            }
        }
        if self.drawing.sheets.is_empty() {
            self.drawing.sheets.push(Sheet::default());
        }
        // The state the views are made from changed outside this editor (an
        // Update or its undo, or the agent API): remake the views from it.
        let mut remake = views::source_states(&self.drawing);
        remake.retain(|s| !made_from.contains(s) || !self.sources.contains_key(&s.0));
        if !remake.is_empty() {
            self.remake_sources(remake.into_iter().map(|(k, _)| k).collect(), cx);
        }
        // Undo / redo of a sheet switch: show the stored sheet.
        let active = self.drawing.active_sheet.min(self.drawing.sheets.len() - 1);
        if active != self.sheet {
            self.show_sheet(active, cx);
        }
        self.sheet = self.sheet.min(self.drawing.sheets.len() - 1);
        let n = self.drawing.sheets.len();
        self.sheet_rows.retain(|i| *i < n);
        self.closed_views.retain(|(i, v)| *i != self.sheet && self.drawing.sheets.get(*i).is_some_and(|s| s.view(*v).is_some()));
        let sheet = &self.drawing.sheets[self.sheet];
        self.selection.retain(|s| match s {
            // A view an undo or redo moves is no longer selected (live hm1224-drw-viewdrag s64, -viewdrag2 s22-57).
            Sel::View(v) => sheet.view(*v).is_some_and(|x| places.iter().all(|(id, at)| id != v || *at == x.position)),
            Sel::Edge(v, _) => sheet.view(*v).is_some(),
            Sel::Annotation(a) => sheet.annotations.iter().any(|x| x.id == *a),
            Sel::Table(t) | Sel::HoleAxis(t) => sheet.table(*t).is_some(),
            Sel::Break(v, i) => sheet.view(*v).is_some_and(|v| *i < v.breaks.len()),
            Sel::Sketch(e) => sheet.sketch.sketch.entity(noshape_sketch::EntityId(*e)).is_some(),
            Sel::Hatch(h) => sheet.sketch.hatches.iter().any(|x| x.id == *h),
            Sel::Image(i) => sheet.images.iter().any(|x| x.id == *i),
            Sel::AutoCentermark(v, c) => sheet.view(*v).is_some_and(|v| !v.deleted_centermarks.contains(c)),
            Sel::ViewLabel(v) | Sel::AuxIndicator(v) | Sel::CutLine(v) | Sel::DetailCircle(v) => sheet.view(*v).is_some(),
            Sel::FormatLine(k) => !sheet.format_edit(*k).is_some_and(|e| e.deleted),
        });
        self.ensure_sources(false, cx);
        self.name_parts(cx);
        self.refresh(cx);
    }

    /// Commit a new drawing state as one undoable change.
    pub fn commit(&mut self, description: &str, new: Drawing, cx: &mut Context<Self>) {
        self.commit_as(description, new, false, cx);
    }

    /// [`Self::commit`]; `open`: the undo step stays open for what the new geometry adds (DocModel::edit_tab_deferred).
    pub(crate) fn commit_as(&mut self, description: &str, mut new: Drawing, open: bool, cx: &mut Context<Self>) {
        // The sheet on screen goes with the change (undo returns to it).
        new.active_sheet = self.sheet;
        // A sheet that has had a view keeps showing its scale (qa5 D14).
        for s in &mut new.sheets {
            s.scale_shown |= !s.views.is_empty();
        }
        // Older drawings: DRAWN becomes the user who first edits them.
        if new.drawn_by.is_none() && !self.info.user_name.is_empty() {
            new.drawn_by = Some(self.info.user_name.clone());
        }
        // Sketch dimensions stay on their geometry (moved / deleted entities).
        if let Some(s) = new.sheets.get_mut(self.sheet) {
            s.sync_sketch_dimensions();
        }
        // Views linked across sheets: their mirrors follow the real views.
        new.sync_links();
        // A view added: the model's annotations it shows that no view shows
        // yet go in it (live CR18: "dimensions on hidden lines and section
        // views appear automatically when those views are added").
        let views = |d: &Drawing| d.sheets.iter().map(|s| s.views.len()).sum::<usize>();
        if views(&new) > views(&self.drawing) {
            noshape_model::drawing::mbd::place_model_datums(&mut new, &self.doc.read(cx).session.doc);
        }
        // Up-to-date views were made from the current document state.
        let head = self.doc.read(cx).session.head().ok().map(|m| m.to_string());
        occurrences::keep_numbered(&self.drawing, &mut new, head.as_deref());
        if !self.out_of_date && self.old_state.is_empty() {
            new.made_from(head);
        } else if let Some(at) = head {
            views::note_added_sources(&self.drawing, &mut new, &at);
        }
        self.note_drafts(&new);
        self.preview = None;
        let (tab, shown) = (self.tab, new.clone());
        let taken = self.doc.update(cx, |d, cx| {
            let set = |c: &mut TabContent| {
                if let TabContent::Drawing(dr) = c {
                    *dr = new;
                }
            };
            if open { d.edit_tab_deferred(tab, description, cx, set) } else { d.edit_tab(tab, description, cx, set) }
        });
        // (A version is view only: the document refuses, and the sheet stays as it is.)
        if taken.is_some() {
            self.note_references(&shown);
            let earlier = views::referenced_sources(&self.drawing);
            self.drawing = shown;
            if self.out_of_date {
                self.note_old_sources(&earlier, cx);
                self.drop_unshown_sources(cx);
            }
            self.name_parts(cx);
        }
        self.refresh(cx);
    }

    /// Apply an edit to (a copy of) the committed drawing and commit it.
    pub fn edit(&mut self, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Drawing)) {
        let mut d = self.drawing.clone();
        f(&mut d);
        self.commit(description, d, cx);
    }

    pub fn edit_sheet(&mut self, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Sheet)) {
        let si = self.sheet;
        self.edit(description, cx, |d| {
            if let Some(s) = d.sheets.get_mut(si) {
                f(s);
            }
        });
    }

    /// Deletes a view and what hangs on it; its projected children stay, as base views (live dr441-view-delete-parent).
    pub fn delete_view(&mut self, id: ViewId, cx: &mut Context<Self>) {
        let si = self.sheet;
        self.edit("Delete view", cx, |d| {
            views::free_projected_children(d, si, id);
            if let Some(s) = d.sheets.get_mut(si) {
                s.remove_view(id);
            }
        });
    }

    pub fn set_preview(&mut self, d: Option<Drawing>, cx: &mut Context<Self>) {
        self.preview = d;
        self.refresh(cx);
    }

    // ------------------------------------------------------------ sources

    /// A tab of the document changed: the drawing is out of date while any
    /// source differs from what its views were made of (an undo back to it
    /// clears it again).
    fn studio_changed(&mut self, tab: TabId, cx: &mut Context<Self>) {
        self.drop_unshown_sources(cx);
        // Only sources built from this tab (or assemblies, which depend on
        // every studio) can have changed.
        if !self.out_of_date && !self.sources.iter().any(|(k, src)| k.tab == tab || src.assembly) {
            return;
        }
        let stale = self.sources_stale(cx);
        // Undoing the change makes the sources current again: no Update
        // needed (qa5 UNDO2; exact float round trips make the hashes match).
        if stale != self.out_of_date {
            self.out_of_date = stale;
            cx.notify();
        }
    }

    /// Forgets the sources no view shows (a chooser's, a deleted view's): the next view of one is made from the
    /// document as it is then.
    fn drop_unshown_sources(&mut self, cx: &mut Context<Self>) {
        let shown = views::referenced_sources(&self.drawing);
        let before = self.sources.len();
        self.sources.retain(|k, _| k.version.is_some() || shown.contains(k));
        if self.sources.len() < before {
            self.ensure_sources(false, cx);
        }
    }

    /// The sources an edit brought in (not among `earlier`) that show an older state of the document are made from it.
    fn note_old_sources(&mut self, earlier: &[SourceKey], cx: &App) {
        for (doc, mut keys) in self.load_old_state(cx) {
            keys.retain(|k| !earlier.contains(k));
            for k in &keys {
                self.sources.remove(k);
            }
            if !keys.is_empty() {
                self.old_state.push((doc, keys));
            }
        }
    }

    /// The states the views of `keys` are made from changed, or those sources are missing: made again from them.
    fn remake_sources(&mut self, keys: Vec<SourceKey>, cx: &mut Context<Self>) {
        let mut old = self.load_old_state(cx);
        if old.is_empty() {
            if self.out_of_date || !self.old_state.is_empty() {
                self.ensure_sources(true, cx);
            }
            return;
        }
        for (_, changed) in &mut old {
            changed.retain(|k| keys.contains(k));
        }
        let doc = &self.doc.read(cx).session.doc;
        let mut shapes = ShapeHashes::new(doc);
        for k in &keys {
            let of_old = old.iter().any(|(_, changed)| changed.contains(k));
            if of_old || self.sources.get(k).is_some_and(|src| views::source_hash_in(&mut shapes, doc, k) != Some(src.hash)) {
                self.sources.remove(k);
            }
        }
        self.old_state = old;
        self.ensure_sources(false, cx);
    }

    /// Whether a source the views use differs from the current document
    /// (pinned references never go out of date).
    fn sources_stale(&self, cx: &App) -> bool {
        let doc = &self.doc.read(cx).session.doc;
        let mut shapes = ShapeHashes::new(doc);
        views::referenced_sources(&self.drawing).iter().any(|k| k.version.is_none() && self.sources.get(k).is_some_and(|src| views::source_hash_in(&mut shapes, doc, k) != Some(src.hash)))
    }

    /// The document state the views were last made from, when the sources
    /// changed since (the views keep their geometry until Update).
    fn load_old_state(&self, cx: &App) -> Vec<(noshape_model::Document, Vec<SourceKey>)> {
        noshape_ops::drawing::old_state(&self.doc.read(cx).session, &self.drawing)
    }

    /// An older drawing's parts get their own ids ([`occurrences`]), each view's once the source they are numbered in
    /// is there. They are stored with the drawing's next change.
    fn name_parts(&mut self, cx: &mut Context<Self>) {
        let (moved_on, shown): (Vec<_>, Vec<_>) = occurrences::numbered_views(&mut self.drawing).into_iter().partition(|n| n.moved_on);
        for n in moved_on {
            self.ask_numbered(n, cx);
        }
        // (A Part Studio's parts can look numbered.)
        let here: Vec<_> = shown.into_iter().filter(|n| self.sources.get(&n.source).is_some_and(|s| s.assembly)).collect();
        if here.is_empty() {
            return;
        }
        let old = self.load_old_state(cx);
        for n in here {
            let src = &self.sources[&n.source];
            let made_from = old.iter().find(|(_, keys)| keys.contains(&n.source)).map_or(&self.doc.read(cx).session.doc, |(d, _)| d);
            if n.source.version.is_some() || views::source_hash(made_from, &n.source) == Some(src.hash) {
                occurrences::name_parts(&mut self.drawing, &n, src);
            }
        }
    }

    /// The numbers `new` adds to views that are drafts so far.
    fn note_drafts(&mut self, new: &Drawing) {
        let (Some(was), Some(now)) = (self.drawing.sheets.get(self.sheet), new.sheets.get(self.sheet)) else { return };
        let draft = |a: &&Annotation| a.kind.view().and_then(|v| self.geoms.get(&v)).is_some_and(|g| !g.exact);
        let added = now.annotations.iter().filter(|a| was.annotations.iter().all(|b| b.id != a.id)).filter(draft).map(|a| a.id).collect::<Vec<_>>();
        self.on_draft.extend(added);
    }

    /// The numbers of the sheet on screen get hold of what they were placed on ([`on_lines`]), once its views are there
    /// as they were then. Stored with the drawing's next change.
    fn hold_numbers(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.drawing.sheets.get(self.sheet) else { return };
        let held = |a: &&Annotation| on_lines::is_unheld(a);
        if self.hold_task.is_some() || sheet.annotations.iter().filter(held).eq(self.looked_at.iter()) {
            return;
        }
        self.looked_at = sheet.annotations.iter().filter(held).cloned().collect();
        if self.looked_at.is_empty() {
            return;
        }
        let (d, si, sources, geoms, drafts) = (self.drawing.clone(), self.sheet, self.sources.clone(), self.geoms.clone(), self.on_draft.clone());
        self.hold_task = Some(cx.spawn(async move |this, cx| {
            let found = cx.background_spawn(async move { on_lines::find_held(&d, si, &sources, &geoms, &drafts) }).await;
            this.update(cx, |this, cx| {
                this.hold_task = None;
                on_lines::hold(&mut this.drawing, found);
                this.refresh(cx);
            })
            .ok();
        }));
    }

    /// Does `then`, after which the views show something else, once the numbers of every sheet hold what they were
    /// placed on.
    pub(crate) fn after_holding(&mut self, cx: &mut Context<Self>, then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static) {
        if !self.after_hold.is_empty() {
            self.after_hold.push(Box::new(then));
            return;
        }
        let Some(find) = noshape_ops::drawing::numbers_to_hold(&self.doc.read(cx).session, &self.drawing, self.sources.clone()) else { return then(self, cx) };
        self.after_hold.push(Box::new(then));
        self.status = Some("Updating drawing…".into());
        cx.notify();
        self.hold_task = Some(cx.spawn(async move |this, cx| {
            let found = cx.background_spawn(async move { find() }).await;
            this.update(cx, |this, cx| {
                (this.hold_task, this.status) = (None, None);
                on_lines::hold(&mut this.drawing, found);
                for then in std::mem::take(&mut this.after_hold) {
                    then(this, cx);
                }
            })
            .ok();
        }));
    }

    /// Makes the source `n` was numbered in, for [`Self::name_parts`].
    fn ask_numbered(&mut self, n: occurrences::NumberedView, cx: &mut Context<Self>) {
        let of = (n.source.clone(), n.at.clone());
        if self.numbered_in.contains(&of) {
            return;
        }
        self.numbered_in.push(of);
        let Some(doc) = noshape_ops::drawing::numbered_document(&self.doc.read(cx).session, &n) else { return };
        let assemblies = self.assemblies.clone();
        cx.spawn(async move |this, cx| {
            let key = n.source.clone();
            let src = cx.background_spawn(async move { views::regenerate_source(&doc, &key, &mut Regenerator::new(), &mut assemblies.lock()) }).await;
            this.update(cx, |this, cx| {
                let Some(src) = src else { return };
                for v in occurrences::numbered_views(&mut this.drawing).into_iter().filter(|v| v.moved_on && (&v.source, &v.at) == (&n.source, &n.at)) {
                    occurrences::name_parts(&mut this.drawing, &v, &src);
                }
                this.numbered_in.retain(|of| *of != (n.source.clone(), n.at.clone()));
                this.refresh(cx);
            })
            .ok();
        })
        .detach();
    }

    /// The document at a version (cached; versions don't change).
    pub fn version_doc(&mut self, id: &str, cx: &App) -> Option<noshape_model::Document> {
        if let Some(d) = self.version_docs.get(id) {
            return Some(d.clone());
        }
        // Another document's version (Insert view › Other documents).
        let d = match crate::derived::ExternalRef::parse(id) {
            Some(r) => (*crate::derived::external_snapshot(&r.path, r.microversion).ok()?).clone(),
            None => self.doc.read(cx).session.document_at_version(id).ok().flatten()?,
        };
        self.version_docs.insert(id.to_string(), d.clone());
        Some(d)
    }

    /// Regenerate referenced sources that are missing (or all, for Update).
    pub fn ensure_sources(&mut self, all: bool, cx: &mut Context<Self>) {
        self.check_ext_refs(false, cx);
        let mut wanted = views::referenced_sources(self.display());
        if let Tool::InsertView { source, .. } = &self.tool {
            let k = SourceKey { version: self.insert.pinned.as_ref().map(|p| p.id.clone()), config: self.insert.config.clone(), ..SourceKey::studio(*source) };
            // The preview of an assembly uses the panel's Explode/Position and Display state.
            let (explode, position) = match self.insert.asm_position {
                AsmPosition::Explode(e) => (Some(e), None),
                AsmPosition::Position(p) => (None, Some(p)),
                AsmPosition::Default => (None, None),
            };
            let k2 = SourceKey { explode, position, display: self.insert.display_state.clone(), ..k.clone() };
            for k in [k, k2] {
                if !wanted.contains(&k) {
                    wanted.push(k);
                }
            }
        }
        // The BOM table dialog's own assembly (Insert › Select a BOM;
        // drawing.md TB14): its preview reads it.
        if let Some(s) = self.table_dlg.as_ref().and_then(|d| d.bom_source.as_ref()) {
            let k = SourceKey { version: s.version.clone(), ..SourceKey::studio(s.tab) };
            if !wanted.contains(&k) {
                wanted.push(k);
            }
        }
        // The cut list's composite part chosen in its dialog: its preview reads its Part Studio.
        if let Some(s) = self.table_dlg.as_ref().and_then(|d| d.cut_source.as_ref()) {
            let k = SourceKey { version: s.version.clone(), ..SourceKey::studio(s.tab) };
            if !wanted.contains(&k) {
                wanted.push(k);
            }
        }
        // The Insert view chooser lists the parts of every Part Studio.
        for k in self.chooser_sources(cx) {
            if !wanted.contains(&k) {
                wanted.push(k);
            }
        }
        // Update: every view from the current document.
        if all {
            self.old_state.clear();
        }
        for key in wanted {
            if self.regenerating.contains(&key) || (!all && (self.sources.contains_key(&key) || self.failed_sources.contains(&key))) {
                continue;
            }
            // Pinned sources come from the document at their version; views
            // not updated since a change, from the state they were made of.
            let old = self.old_state.iter_mut().find_map(|(d, keys)| {
                let i = keys.iter().position(|k| *k == key)?;
                keys.remove(i);
                Some(d.clone())
            });
            let from_old = old.is_some();
            let doc = match (&key.version, old) {
                (Some(v), _) => match self.version_doc(v, cx) {
                    Some(d) => d,
                    None => continue,
                },
                (None, Some(d)) => d,
                (None, None) => self.doc.read(cx).session.doc.clone(),
            };
            if doc.tab(key.tab).is_none() {
                continue;
            }
            // A Part Studio its tab shows regenerated as the document is now.
            let shown = if key.version.is_none() && !from_old { crate::drawing_hooks::studio_context(&self.doc, key.tab, &key.config, cx) } else { None };
            let regen = self.regens.entry(key.clone()).or_insert_with(|| Arc::new(Mutex::new(Regenerator::new()))).clone();
            let assemblies = self.assemblies.clone();
            self.regenerating.insert(key.clone());
            cx.spawn(async move |this, cx| {
                let k2 = key.clone();
                let src = cx
                    .background_spawn(async move {
                        static FIRST: std::sync::Once = std::sync::Once::new();
                        FIRST.call_once(|| noshape_render::perf::milestone("open: first regen started"));
                        match shown {
                            Some(context) => views::studio_source(&doc, &k2, context),
                            None => views::regenerate_source(&doc, &k2, &mut regen.lock(), &mut assemblies.lock()),
                        }
                    })
                    .await;
                this.update(cx, |this, cx| {
                    let t_in = std::time::Instant::now();
                    this.regenerating.remove(&key);
                    match src {
                        Some(src) => {
                            this.failed_sources.remove(&key);
                            // A view whose part no longer resolves goes blank, with Onshape's blue info notice (live2
                            // errors-1118).
                            let lost = this.drawing.sheets.iter().any(|s| s.views.iter().any(|v| views::view_source(s, v.id).is_some_and(|(k, part)| k == key && views::view_bodies(&src.context, part.as_ref()).is_empty())));
                            this.sources.insert(key, src);
                            this.name_parts(cx);
                            this.first_view_scale(cx);
                            this.settle_held(cx);
                            if lost {
                                this.show_message(views::PART_NOT_RESOLVED, crate::os_ui::BubbleKind::Info, None, cx);
                            }
                        }
                        // A display state or exploded view deleted from the
                        // assembly: its views go blank, with Onshape's blue
                        // info notice (live drawing/1112, request 1638).
                        None => {
                            let why = if key.explode.is_some() {
                                Some("Failed to resolve exploded view.")
                            } else if key.display.is_some() {
                                Some("Failed to resolve display state.")
                            } else {
                                None
                            };
                            if let Some(why) = why {
                                this.show_message(why, crate::os_ui::BubbleKind::Info, None, cx);
                            }
                            this.sources.remove(&key);
                            this.failed_sources.insert(key);
                        }
                    }
                    if this.regenerating.is_empty() {
                        // Out of date while a view's source differs from the
                        // document (other sources, e.g. the chooser's, don't
                        // update the views; qa5 D17).
                        this.out_of_date = this.sources_stale(cx);
                        if this.status.as_ref().is_some_and(|s| s.starts_with("Updating")) {
                            this.status = None;
                        }
                    }
                    this.refresh(cx);
                    if noshape_render::perf::enabled() {
                        noshape_render::perf::milestone(&format!("drawing: a source in, {:.1} ms on the UI thread", t_in.elapsed().as_secs_f64() * 1000.0));
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    pub fn update_drawing(&mut self, cx: &mut Context<Self>) {
        self.work_since.get_or_insert_with(std::time::Instant::now);
        if self.out_of_date || !self.old_state.is_empty() {
            self.after_holding(cx, |this, cx| {
                // The views are made from the current document from now on, also
                // when it is reopened.
                let head = this.doc.read(cx).session.head().ok().map(|m| m.to_string());
                this.edit("Update", cx, |d| d.made_from(head));
                this.update_sources(cx);
            });
            return;
        }
        self.update_sources(cx);
    }

    fn update_sources(&mut self, cx: &mut Context<Self>) {
        self.ensure_sources(true, cx);
        self.status = Some("Updating drawing…".into());
        self.drop_unresolved_images(cx);
    }

    // ------------------------------------------------------------ geometry

    /// Pick up cached view geometry, schedule missing computations and
    /// reassemble the sheet.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.ensure_custom_tables(cx);
        let mut d = self.display().clone();
        let si = self.sheet.min(d.sheets.len().saturating_sub(1));
        // A note edited in place: the editor shows its text.
        if let Some(id) = self.inplace_hidden
            && let Some(AnnotationKind::Note { text, .. }) = d.sheets.get_mut(si).and_then(|s| s.annotations.iter_mut().find(|a| a.id == id)).map(|a| &mut a.kind)
        {
            text.clear();
        }
        // A title block field edited in place: the editor shows its text
        // (live 1991: the cell's own text hidden meanwhile).
        if let Some(key) = &self.inplace_field
            && let Some(s) = d.sheets.get_mut(si)
        {
            noshape_scene::drawing_tools::set_title_field(s, key, " ");
        }
        if let Some((id, r, c)) = self.inplace_cell
            && let Some(TableKind::General { cells, .. }) = d.sheets.get_mut(si).and_then(|s| s.tables.iter_mut().find(|t| t.id == id)).map(|t| &mut t.kind)
            && let Some(cell) = cells.get_mut(r).and_then(|row| row.get_mut(c))
        {
            cell.clear();
        }
        let Some(sheet) = d.sheets.get(si) else { return };
        let resolved = views::resolved_sheet(&d, sheet, &self.sources);
        let sheet = &*resolved;
        let interactive = self.preview.is_some();
        let mut geoms = HashMap::new();
        let (mut missing_fast, mut missing_exact) = (Vec::new(), Vec::new());
        let done = self.computed.take();
        // Just computed and still not found: the same work again would not find it either (a loop without end).
        let answered = |k: u64, id: ViewId| {
            let g = done.as_ref().filter(|c| c.asked.contains(&k))?.views.get(&id)?;
            log::warn!("drawing: view {id:?} was computed under another key than it is looked up by");
            Some(g.clone())
        };
        for v in &sheet.views {
            let exact = views::view_key(&d, sheet, v.id, &self.sources, true);
            if let Some(g) = exact.and_then(|k| self.cache.get(k).or_else(|| answered(k, v.id))) {
                geoms.insert(v.id, g);
                continue;
            }
            let Some(k) = views::view_key(&d, sheet, v.id, &self.sources, false) else { continue };
            if let Some(g) = self.cache.get(k).or_else(|| answered(k, v.id)) {
                geoms.insert(v.id, g);
                missing_exact.extend(exact);
                continue;
            }
            missing_fast.push(k);
            // Keep showing the previous geometry of a moved view.
            if let Some(old) = self.geoms.get(&v.id).filter(|g| g.frame == views::view_frame(&d, sheet, v.id)) {
                geoms.insert(v.id, old.clone());
            }
        }
        let (need_fast, need_exact) = (!missing_fast.is_empty(), !missing_exact.is_empty());
        self.geoms = geoms;
        // Every view's source is in (or failed) and has its geometry: the sheet shows the model.
        let sourced = sheet.views.iter().all(|v| views::view_source(sheet, v.id).is_none_or(|(k, _)| self.sources.contains_key(&k) || self.failed_sources.contains(&k)));
        let shown = sourced && self.regenerating.is_empty() && !need_fast;
        let complete = shown && !need_exact && !self.computing;
        self.note_open_sheet(shown, complete, cx);
        if complete && !interactive {
            self.hold_numbers(cx);
        }
        // The perf log's "views ready": from the work's start (an Update, views to compute) to every view exact.
        if complete && let Some(t) = self.work_since.take() && noshape_render::perf::enabled() {
            noshape_render::perf::milestone(&format!("drawing: views ready {:.1} ms after the work started", t.elapsed().as_secs_f64() * 1000.0));
        }
        if need_fast {
            self.schedule_compute(missing_fast, false, cx);
        } else if need_exact && !interactive {
            self.schedule_compute(missing_exact, true, cx);
        }
        self.info.held_callout = match &self.drag {
            Drag::LeaderEnd { orig, .. } => Some(orig.clone()),
            _ => None,
        };
        let t_assemble = std::time::Instant::now();
        let built = assemble_sheet(&d, si, &self.geoms, &self.sources, &self.info);
        let ms = t_assemble.elapsed().as_secs_f64() * 1000.0;
        if ms > 10.0 && noshape_render::perf::enabled() {
            noshape_render::perf::milestone(&format!("drawing: sheet assembled on the UI thread in {ms:.1} ms"));
        }
        let mut built = self.sheet_to_show(si, built, complete, cx);
        // Model space (live behaviours "Imported DWG/DXF drawings"): no paper,
        // the canvas in the model-space colour; on Dark view the foreground
        // ink (ACI 7) draws white, other colours stay.
        let model = d.sheets.get(si).and_then(|s| s.imported.as_ref()).is_some_and(|i| i.model);
        let dark = model && !crate::drawing_hooks::light_model_space();
        self.model_bg = model.then_some(if dark { noshape_ui::t().drawing.model_space_dark } else { noshape_ui::t().drawing.model_space }.hex());
        // A model space has no paper and no watermark.
        self.watermark = if model { None } else { crate::drawing_watermark::text(self.doc.read(cx), self.tab) };
        if dark {
            let g = &mut built.geometry;
            let all = noshape_model::drawing::sheet::ColorSpan { lines: 0..g.lines.len(), texts: 0..g.texts.len(), fills: 0..g.fills.len(), rgb: [255, 255, 255] };
            g.colors.insert(0, all);
        }
        self.bold_placed(&mut built, &d, si);
        self.built = Some(Arc::new(built));
        self.geometry_dirty = true;
        self.sync_shaded(cx);
        self.update_hover(cx);
        cx.notify();
    }

    /// Work still to show (the parity runner's settle, UIP-DRW-START-FLAKY: the start state read before the views on
    /// a loaded machine): a source regenerating, the views computing, or a view whose source is here not placed yet.
    pub fn ui_busy(&self) -> bool {
        if self.computing || self.compute_task.is_some() || self.hold_task.is_some() || !self.regenerating.is_empty() || self.launcher_pending() {
            return true;
        }
        let sheet = self.current_sheet();
        sheet.real_views().any(|v| views::view_source(sheet, v.id).is_some_and(|(k, _)| self.sources.contains_key(&k)) && self.placement(v.id).is_none())
    }

    /// `asked`: the keys of the views not in the cache.
    fn schedule_compute(&mut self, asked: Vec<u64>, exact: bool, cx: &mut Context<Self>) {
        self.work_since.get_or_insert_with(std::time::Instant::now);
        if self.compute_task.is_some() {
            self.compute_again = true;
            return;
        }
        let d = self.display().clone();
        let si = self.sheet;
        let sources = self.sources.clone();
        let cache = self.cache.clone();
        self.computing = true;
        self.computes += 1;
        self.compute_task = Some(cx.spawn(async move |this, cx| {
            let views = cx.background_spawn(async move {
                // Below the UI thread and the frames (threads.rs).
                noshape_render::threads::lower_priority();
                let s = d.sheets.get(si)?;
                let t = std::time::Instant::now();
                let views = views::compute_sheet_views(&d, s, &sources, &cache, exact);
                if noshape_render::perf::enabled() {
                    noshape_render::perf::milestone(&format!("drawing: {} views computed ({}) in {:.1} ms", s.views.len(), if exact { "exact" } else { "polygonal" }, t.elapsed().as_secs_f64() * 1000.0));
                }
                Some(views)
            })
            .await;
            this.update(cx, |this, cx| {
                this.computed = views.map(|views| Computed { asked, views });
                this.compute_task = None;
                this.computing = false;
                this.compute_again = false;
                this.refresh(cx);
            })
            .ok();
        }));
    }

    // ------------------------------------------------------------ camera

    /// The part of the window the sheet's picture is drawn over: the canvas, and what it runs on over behind the cards.
    pub fn picture_area(&self) -> Bounds<Pixels> {
        self.bounds.extend(self.room)
    }

    pub fn size_px(&self) -> [f64; 2] {
        [f64::from(f32::from(self.bounds.size.width)), f64::from(f32::from(self.bounds.size.height))]
    }

    /// The part of the canvas what stands over it keeps to: in the new look the window's margin less than the canvas.
    pub fn page_px(&self) -> [f64; 2] {
        [f64::from(f32::from(self.page.width)), f64::from(f32::from(self.page.height))]
    }

    pub fn to_sheet(&self, local: [f64; 2]) -> [f64; 2] {
        noshape_scene::camera_ops::drawing_to_sheet(self.zoom, self.center, self.size_px(), local)
    }

    pub fn local(&self, p: Point<Pixels>) -> [f64; 2] {
        [f64::from(f32::from(p.x - self.bounds.origin.x)), f64::from(f32::from(p.y - self.bounds.origin.y))]
    }

    pub fn zoom_to_fit(&mut self, cx: &mut Context<Self>) {
        let s = self.size_px();
        if s[0] < 10.0 || s[1] < 10.0 {
            return;
        }
        // A model space has no paper: fit its content (live drawing/156, ISO A3: sheet 1304×922 centred at y 577 in a
        // 1919×1079 window).
        (self.zoom, self.center) = noshape_scene::camera_ops::drawing_fit_sheet(s, self.current_sheet());
        self.fitted = true;
        self.frame_dirty = true;
        cx.notify();
    }

    /// The canvas resized (live2 drw-window-resize): a sheet at its Zoom to fit is fitted again; otherwise it keeps
    /// its width across the canvas (the zoom scales with the canvas width) about the same centre.
    pub fn resize_canvas(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let old = self.size_px();
        let laid_out = self.fitted && old[0] >= 10.0 && old[1] >= 10.0;
        let at_fit = laid_out && (self.zoom, self.center) == noshape_scene::camera_ops::drawing_fit_sheet(old, self.current_sheet());
        self.bounds = bounds;
        let new = self.size_px();
        if at_fit {
            self.zoom_to_fit(cx);
        } else if laid_out && new[0] >= 10.0 {
            self.zoom = (self.zoom * new[0] / old[0]).clamp(0.05, 200.0);
        }
        self.frame_dirty = true;
        cx.notify();
    }

    /// Ctrl+Shift+arrow: move the sheet a tenth of the canvas width toward
    /// the arrow (`dx`, `dy` = ±1).
    pub fn pan_step(&mut self, dx: f64, dy: f64, cx: &mut Context<Self>) {
        let step = self.size_px()[0] * 0.1 / self.zoom;
        self.center[0] -= dx * step;
        self.center[1] += dy * step;
        self.frame_dirty = true;
        cx.notify();
    }

    pub fn zoom_by(&mut self, factor: f64, at_local: [f64; 2], cx: &mut Context<Self>) {
        (self.zoom, self.center) = noshape_scene::camera_ops::drawing_zoom_about(self.zoom, self.center, factor, self.to_sheet(at_local));
        self.frame_dirty = true;
        cx.notify();
    }

    fn camera(&self) -> Camera {
        let s = self.size_px();
        let mut c = Camera { projection: CamProjection::Orthographic, rotation: Camera::look_rotation(DVec3::NEG_Z, DVec3::Y), target: DVec3::new(self.center[0], self.center[1], 0.0), ..Default::default() };
        let half_h = (s[1] / 2.0 / self.zoom).max(1e-3);
        c.distance = half_h / (c.fov_y * 0.5).tan();
        c
    }

    // ------------------------------------------------------------ rendering

    fn rebuild_render_data(&mut self) {
        let Some(built) = self.built.clone() else { return };
        let up = self.gpu.uploader();
        let (w, h) = (built.geometry.width, built.geometry.height);
        if self.paper.as_ref().is_none_or(|(_, _, s)| s[0] != w || s[1] != h) {
            let shadow = up.upload_mesh(&drawing_scene::quad(2.0, -2.5, w + 2.0, h - 2.5, -2.0));
            let paper = up.upload_mesh(&drawing_scene::quad(0.0, 0.0, w, h, -1.0));
            self.paper = Some((shadow, paper, [w, h]));
        }
        let dangling = dangling_picks(&built);
        let lines = self.zoomed_lines(&built);
        (self.lines, self.shaded.edges) = lines(self.zoom, up);
        self.lines_zoom = self.zoom;
        self.lines_task = None;
        self.fills = Some(up.upload_mesh(&drawing_scene::sheet_fills(&built)));
        self.watermark_mesh = self.watermark.as_ref().and_then(|t| {
            let (pts, idx) = noshape_model::drawing::font::text_fill_font(&crate::drawing_watermark::geometry(t, w, h), None);
            let mut m = noshape_render::MeshData::default();
            for p in pts {
                m.positions.push([p[0] as f32, p[1] as f32, 0.5]);
                m.normals.push([0.0, 0.0, 1.0]);
                m.pick_ids.push(0);
            }
            m.indices = idx;
            (!m.indices.is_empty()).then(|| up.upload_mesh(&m))
        });
        let (ink, red) = drawing_scene::sheet_text(&built, &dangling, &self.hidden_texts(&built));
        self.texts = [ink, red].map(|m| (!m.indices.is_empty()).then(|| up.upload_mesh(&m)));
        let lin = |c: [u8; 3]| crate::theme::lin(((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32);
        let (cf, ct) = drawing_scene::sheet_colored(&built);
        self.colored = (cf.iter().map(|(m, c)| (up.upload_mesh(m), lin(*c))).collect(), ct.iter().map(|(m, c)| (up.upload_mesh(m), lin(*c))).collect());
        self.backdrops = drawing_scene::sheet_backdrops(&built).iter().map(|(m, c)| (up.upload_mesh(m), lin(*c))).collect();
        self.geometry_dirty = false;
        self.sync_images();
    }

    /// What draws the sheet's lines at a zoom (pen widths are in pixels): the lines, and the shaded views' edges.
    fn zoomed_lines(&self, built: &Arc<BuiltSheet>) -> impl Fn(f64, &Uploader) -> ZoomedLines + Send + 'static {
        let built = built.clone();
        let dangling = dangling_picks(&built);
        // Shaded views with their picture: the edges only show hovered or
        // selected (live behaviours "Shaded drawing views").
        let shaded: Vec<(ViewId, std::ops::Range<usize>)> = built.geometry.view_edges.iter().filter(|(v, r)| !r.is_empty() && self.shaded.images.contains_key(v)).cloned().collect();
        let paper = self.model_bg.is_none();
        let ghost = self.placing_view().map(|id| ghost_picks(&built, id)).unwrap_or_default();
        // A detail's preview is a lighter grey than a projected or section view's (live2 place-1118: 164 / 159).
        let ghost_ink = if matches!(self.tool, Tool::Detail { .. }) { sheet_marks().ghost_detail.rgb8() } else { sheet_marks().ghost.rgb8() };
        let mut hidden = self.hidden_lines(&built);
        if self.section_in_parent() {
            hidden.extend(built.geometry.lines.iter().enumerate().filter(|(_, l)| ghost.contains(&l.pick)).map(|(i, _)| i..i + 1));
        }
        move |zoom, up| {
            let edges = shaded.iter().map(|(v, r)| (*v, up.upload_lines(&drawing_scene::range_lines(&built, r.clone(), zoom, true)), up.upload_lines(&drawing_scene::range_lines(&built, r.clone(), zoom, false)))).collect();
            let skip: Vec<std::ops::Range<usize>> = shaded.iter().map(|(_, r)| r.clone()).chain(hidden.iter().cloned()).collect();
            (Some(up.upload_lines(&drawing_scene::sheet_lines(&built, zoom, &dangling, &skip, (&ghost, ghost_ink), paper))), edges)
        }
    }

    /// Tests: the zoom the lines were made for, and whether new ones are being made.
    #[cfg(test)]
    pub(crate) fn lines_state(&self) -> (f64, bool) {
        (self.lines_zoom, self.lines_task.is_some())
    }

    /// The zoom moved more than 8% from the lines' (their pixel widths show): the lines remade off the UI thread,
    /// the old ones drawn meanwhile.
    fn reline_for_zoom(&mut self, cx: &mut Context<Self>) {
        if self.geometry_dirty || self.lines_task.is_some() || self.lines_zoom <= 0.0 || (self.zoom / self.lines_zoom - 1.0).abs() <= 0.08 {
            return;
        }
        let Some(built) = self.built.clone() else { return };
        let lines = self.zoomed_lines(&built);
        let (zoom, up) = (self.zoom, self.gpu.uploader().clone());
        self.lines_task = Some(cx.spawn(async move |this, cx| {
            let made = cx.background_spawn(async move { lines(zoom, &up) }).await;
            this.update(cx, |this, cx| {
                this.lines_task = None;
                // A new sheet since: its lines are made with it.
                if this.built.as_ref().is_none_or(|b| !Arc::ptr_eq(b, &built)) || this.geometry_dirty {
                    return;
                }
                (this.lines, this.shaded.edges) = made;
                this.lines_zoom = zoom;
                this.frame_dirty = true;
                cx.notify();
            })
            .ok();
        }));
    }

    /// A lost reference's red-orange grip where it was (help D40; drag it onto new geometry to re-attach); a radial or
    /// diameter dimension's at its lost circle's centre (live2 errors-1118: rgb(221,82,40)).
    pub(crate) fn lost_dots(&self) -> Vec<([f64; 2], [u8; 4])> {
        let Some(b) = &self.built else { return Vec::new() };
        let pk = self.pk();
        b.lost
            .iter()
            .filter_map(|(id, slot)| {
                let a = b.resolved.annotations.iter().find(|a| a.id == *id)?;
                let at = match &a.kind {
                    AnnotationKind::RadialDimension { view, center, .. } => pk.placement(*view).map(|pl| pl.to_sheet(*center)),
                    _ => pk.attach_points(a).into_iter().find(|(k, _)| *k == *slot as usize).map(|(_, p)| p),
                };
                at.map(|p| (p, sheet_marks().dangling.rgb8()))
            })
            .collect()
    }

    fn rebuild_overlay(&mut self) {
        let mut overlay = self.overlay.clone();
        self.note_grip_overlay(&mut overlay);
        self.format_line_grip_overlay(&mut overlay);
        self.leader_overlay(&mut overlay);
        self.detail_circle_overlay(&mut overlay);
        self.table_grip_overlay(&mut overlay);
        overlay.dots.extend(self.lost_dots());
        // An automatic centermark's arm pulled short of its default: a red ⊘ at the pointer (live2 drw-centermark).
        if let Drag::AutoCentermarkArm { refused: true, .. } = &self.drag {
            let (c, r) = (self.cursor, 7.0 / self.zoom.max(1e-6));
            let ring: Vec<[f64; 2]> = (0..=24).map(|i| {
                let t = i as f64 / 24.0 * std::f64::consts::TAU;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }).collect();
            let d = r * std::f64::consts::FRAC_1_SQRT_2;
            overlay.tinted.push((ring, sheet_marks().error.rgb8(), 2.0));
            overlay.tinted.push((vec![[c[0] - d, c[1] + d], [c[0] + d, c[1] - d]], sheet_marks().error.rgb8(), 2.0));
        }
        // A centermark arm snapped onto an edge: a red diamond (live A55).
        if let Drag::CentermarkArm { snap: Some(p), .. } = &self.drag {
            let r = 8.0 / self.zoom.max(1e-6);
            overlay.tinted.push((vec![[p[0] - r, p[1]], [p[0], p[1] - r], [p[0] + r, p[1]], [p[0], p[1] + r], [p[0] - r, p[1]]], sheet_marks().error.rgb8(), 1.5));
        }
        if overlay.is_empty() {
            self.overlay_handles = None;
            return;
        }
        let (l, pts) = overlay.to_render(sheet_marks().drawn.rgb8());
        let up = self.gpu.uploader();
        self.overlay_handles = Some((up.upload_lines(&l), up.upload_points(&pts)));
    }

    /// Click on a selected dimension's flip node (the diamond near its
    /// arrows): flip the arrows. True when used.
    pub fn flip_node_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(b) = &self.built else { return false };
        let r = 6.0 / self.zoom.max(1e-6);
        let c = self.cursor;
        let hit = self.selection.iter().find_map(|s| {
            let Sel::Annotation(id) = *s else { return None };
            let picks = self.picks_of(*s);
            b.geometry.grips.iter().any(|g| g.kind == noshape_model::drawing::sheet::GripKind::Handle && picks.contains(&g.pick) && (g.pos[0] - c[0]).abs() <= r && (g.pos[1] - c[1]).abs() <= r).then_some(id)
        });
        let Some(id) = hit else { return false };
        self.edit_sheet("Flip arrows", cx, |s| {
            noshape_scene::drawing_tools::annotation_edit::flip_arrows(s, id);
        });
        true
    }

    /// Pick ids belonging to a selection entry.
    pub fn picks_of(&self, sel: Sel) -> Vec<u32> {
        self.pk().picks_of(sel)
    }

    /// The view edge under the pointer, if any.
    pub fn hovered_edge_sel(&self) -> Option<Sel> {
        let h = self.built.as_ref()?.hit(self.cursor, self.pk().tol_mm(noshape_scene::drawing_tools::PICKBOX_PX))?;
        self.sel_of_pick(h).filter(|s| matches!(s, Sel::Edge(..)))
    }

    /// [`Self::tool_edge`] while the tool is still waiting for the symbol's place.
    pub fn lit_tool_edge(&self) -> Option<Sel> {
        self.tool_edge.filter(|_| matches!(self.tool, Tool::EdgeCondition) && self.edge_condition_dlg.as_ref().is_some_and(|d| d.target.is_some()))
    }

    /// The selectable entity a pick id belongs to.
    pub fn sel_of_pick(&self, pick: u32) -> Option<Sel> {
        self.pk().sel_of_pick(pick)
    }

    pub(crate) fn build_scene(&self) -> Scene {
        let mut scene = Scene::default();
        // Onshape: the white sheet sits flat on the gray surround (no shadow).
        if let Some((_shadow, paper, _)) = self.paper.as_ref().filter(|_| self.model_bg.is_none()) {
            scene.instances.push(Instance::new(Drawable::Mesh(paper.clone())).with_color([1.0, 1.0, 1.0, 1.0]).unlit().unpickable().layer(-5));
        }
        scene.desk = self.paper.as_ref().filter(|_| self.model_bg.is_none()).and_then(|(_, _, size)| dark_desk(*size));
        // Inserted images and backdrops, under the sheet geometry.
        scene.instances.extend(self.image_instances());
        scene.instances.extend(self.shaded_instances());
        for (m, color) in &self.backdrops {
            scene.instances.push(Instance::new(Drawable::Mesh(m.clone())).with_color(*color).unlit().unpickable().layer(-1));
        }
        if let Some(f) = &self.fills {
            let ink = Instance::new(Drawable::Mesh(f.clone())).with_color(drawing_scene::FILL_COLOR).unpickable();
            // (Unlit, the ink beside the paper of a dark desk is light: `Scene::desk`.)
            scene.instances.push(if scene.desk.is_some() { ink.unlit() } else { ink });
        }
        if let Some(l) = &self.lines {
            scene.instances.push(Instance::new(Drawable::Lines(l.clone())).per_primitive_color());
        }
        scene.instances.extend(self.shaded_edge_instances());
        for (m, color) in self.texts.iter().zip([[0.0, 0.0, 0.0, 1.0], crate::theme::linear(sheet_marks().dangling)]) {
            if let Some(m) = m {
                scene.instances.push(Instance::new(Drawable::Mesh(m.clone())).with_color(color).unlit());
            }
        }
        // Colored fills (e.g. solid inspection items), then colored texts on top.
        for (m, color) in &self.colored.0 {
            scene.instances.push(Instance::new(Drawable::Mesh(m.clone())).with_color(*color).unlit().unpickable().layer(1));
        }
        for (m, color) in &self.colored.1 {
            scene.instances.push(Instance::new(Drawable::Mesh(m.clone())).with_color(*color).unlit().layer(2));
        }
        // The release watermark, translucent over the sheet's content (live).
        if let Some(m) = self.watermark_mesh.as_ref().filter(|_| self.paper.is_some() && self.model_bg.is_none()) {
            let [r, g, b, _] = crate::theme::lin(noshape_ui::t().drawing.watermark.hex());
            scene.instances.push(Instance::new(Drawable::Mesh(m.clone())).with_color([r, g, b, crate::drawing_watermark::EDITOR_ALPHA]).unlit().unpickable().over_lines());
        }
        if let Some((l, pts)) = &self.overlay_handles {
            scene.instances.push(Instance::new(Drawable::Lines(l.clone())).per_primitive_color().unpickable().layer(20));
            scene.instances.push(Instance::new(Drawable::Points(pts.clone())).per_primitive_color().unpickable().layer(21));
        }
        // Hover and selection highlight states.
        if let Some(b) = &self.built {
            scene.states = vec![0; b.picks.len()];
            // A selected view label has its own look (push_label_highlights),
            // and so does a selected datum (push_datum_selection).
            let datums: Vec<u32> = self.datum_selection_picks().into_iter().chain(self.hole_callout_selection_picks()).collect();
            // A table's ink stays black: its look is a grey fill and a tan frame (push_table_looks).
            // A dimension just placed with the Dimension tool on is drawn bold, not orange (bold_placed; live2 drw-tools-1119).
            let placing = matches!(self.tool, Tool::Dimension { .. });
            // A dimension being dragged is drawn plain black (live2 drw-tools-1119 dt).
            let dragged = self.dragging_annotation_id();
            // A selected dimension or note keeps its text black on an orange box, its lines orange with its grips (live
            // dsel3, drw-styles-radial s10, drwm-3 n2): drawn by push_annotation_look, not tinted.
            let cur = &self.drawing.sheets[self.sheet];
            let dims: Vec<Sel> = self.selection.iter().copied().filter(|s| !placing && matches!(s, Sel::Annotation(id) if dragged != Some(*id) && cur.annotations.iter().any(|a| a.id == *id && (a.kind.is_dimension() || matches!(a.kind, AnnotationKind::Note { .. } | AnnotationKind::Balloon { .. }))))).collect();
            let lit_parent = self.lit_parent().map(Sel::View);
            for s in self.selection.iter().chain(self.panel_highlight.iter()).chain(self.lit_tool_edge().iter()).chain(lit_parent.iter()).filter(|s| !matches!(s, Sel::ViewLabel(_) | Sel::Table(_) | Sel::CutLine(_)) && !(placing && matches!(s, Sel::Annotation(_))) && dragged.is_none_or(|d| **s != Sel::Annotation(d)) && !dims.contains(s)) {
                // A selected view's label stays black under its frame (live workflows-1123 08 s15-20, 09 s10-11).
                let label = |p: &u32| matches!(s, Sel::View(_)) && matches!(b.picks.get(*p as usize), Some(PickTarget::ViewLabel(_)));
                for p in self.picks_of(*s).into_iter().filter(|p| !datums.contains(p) && !label(p)) {
                    scene.add_flag(p, state::SELECTED);
                }
            }
            // A dragged view goes orange, with its dimensions and notes (live drw-drag-feel-1122 V, feel/cov-1120).
            for &view in self.dragged_views() {
                let label = |p: &u32| matches!(b.picks.get(*p as usize), Some(PickTarget::ViewLabel(_)));
                for p in self.picks_of(Sel::View(view)).into_iter().filter(|p| !label(p)) {
                    scene.add_flag(p, state::SELECTED);
                }
                for a in cur.annotations.iter().filter(|a| a.kind.view() == Some(view) || a.moves_with_view() == Some(view)) {
                    for p in self.picks_of(Sel::Annotation(a.id)) {
                        scene.add_flag(p, state::SELECTED);
                    }
                }
            }
            // A dragged note goes orange, its text and its leader (live hm1224-drw-leaderdrag2 s63); a dimension stays black.
            if let Drag::MoveAnnotation { orig, .. } = &self.drag
                && matches!(orig.kind, AnnotationKind::Note { .. })
            {
                for p in self.picks_of(Sel::Annotation(orig.id)) {
                    scene.add_flag(p, state::SELECTED);
                }
            }
            // Edit detail…: the detail's circle stays orange in its parent view until another shape is started (live2
            // drw-detail-id-profile-tips s7–s15).
            if let Some(id) = self.detail_dlg.as_ref().filter(|d| d.view.is_some()).and_then(|d| d.edit) {
                for (p, _) in b.picks.iter().enumerate().filter(|(_, t)| **t == PickTarget::DetailCircle(id)) {
                    scene.add_flag(p as u32, state::SELECTED);
                }
            }
            let hover = self.hover.filter(|h| dragged.is_none_or(|d| self.sel_of_pick(*h) != Some(Sel::Annotation(d))));
            // A selected dimension under the pointer takes the hover look (live drwm-2 d3, drw-styles-radial shot 11).
            let hovered_dim = hover.and_then(|h| self.sel_of_pick(h)).filter(|s| !self.tool_picks_edges() && dims.contains(s));
            if let Some(h) = hover {
                let single = self.tool_picks_edges();
                match self.sel_of_pick(h) {
                    // The edge a dragged leader end lands on lights orange (live drw-drag-feel-1122 L).
                    Some(Sel::Edge(..)) if matches!(self.drag, Drag::LeaderEnd { .. }) => scene.add_flag(h, state::SELECTED),
                    // Onshape (drawing/14): a hovered annotation turns tan with
                    // a tan label box and its grips, drawn on top below.
                    Some(s @ Sel::Annotation(_)) if !single => self.push_annotation_look(&mut scene, b, &self.picks_of(s), sheet_marks().hover.hex()),
                    // A hovered view keeps its edges and gets the tan frame (push_view_frames).
                    Some(Sel::View(_) | Sel::Edge(..)) if matches!(self.tool, Tool::Select | Tool::Projected { parent: Some(_) }) => {}
                    // Hovered labels and indicators show their dots only.
                    Some(Sel::ViewLabel(_) | Sel::AuxIndicator(_)) if !single => {}
                    Some(Sel::Table(_)) if matches!(self.tool, Tool::Select) => {}
                    // The Dimension tool on a vertex: the disc alone, its edge not lit (live2 drw-tools-1119 p2p).
                    _ if placing && self.hover_snap.is_some() => {}
                    _ => {
                        let group = if single { vec![h] } else { self.sel_of_pick(h).map(|s| self.picks_of(s)).unwrap_or_else(|| vec![h]) };
                        for p in group {
                            scene.add_flag(p, state::HOVER);
                        }
                    }
                }
            }
            // The circle a radial's grip is dragged onto lights orange (live drawing/regrip rg-2).
            if let Drag::Reattach { orig, .. } = &self.drag
                && matches!(orig.kind, AnnotationKind::RadialDimension { .. })
                && let Some(Pick::Circle { view, center, .. }) = self.pk().circle_pick(self.cursor)
            {
                for p in self.pk().centermark_circle_picks(view, noshape_model::drawing::build::centermark_key(center)) {
                    scene.add_flag(p, state::SELECTED);
                }
            }
            // Its palette open, a dimension keeps the tan hover look wherever the pointer is (live drwm-5 p0, q1a, q2), and
            // is the selected orange from the first click into the palette (live2 hm1222-paltxt).
            let palette_dim = self.palette.as_ref().filter(|p| !p.hole).map(|p| Sel::Annotation(p.id));
            for d in dims.iter().filter(|d| hovered_dim != Some(**d) && palette_dim != Some(**d)) {
                self.push_annotation_look(&mut scene, b, &self.picks_of(*d), sheet_marks().selected.hex());
            }
            if let Some(id) = self.held_leader() {
                self.push_annotation_look(&mut scene, b, &self.picks_of(Sel::Annotation(id)), sheet_marks().selected.hex());
            }
            if let Some(d) = palette_dim.filter(|d| self.tool_picks_edges() || hover.and_then(|h| self.sel_of_pick(h)) != Some(*d)) {
                let colour = if self.palette.as_ref().is_some_and(|p| p.touched) { sheet_marks().selected.hex() } else { sheet_marks().hover.hex() };
                self.push_annotation_look(&mut scene, b, &self.picks_of(d), colour);
            }
            if let Some(id) = self.placed_callout_lit() {
                self.push_annotation_look(&mut scene, b, &self.picks_of(Sel::Annotation(id)), sheet_marks().selected.hex());
            }
            self.push_view_frames(&mut scene);
            self.push_cut_line_hover(&mut scene);
            self.push_placing_frame(&mut scene);
            self.push_table_looks(&mut scene);
            // The hovered / selected annotations' referenced edges (blue) and
            // group members (yellow).
            self.push_related_highlights(&mut scene);
            self.push_centermark_looks(&mut scene);
            self.push_hole_cell_looks(&mut scene);
            self.push_replicate_overlay(&mut scene);
            self.push_label_highlights(&mut scene);
            self.push_datum_selection(&mut scene);
            self.push_hole_callout_selection(&mut scene);
            self.push_aux_states(&mut scene);
        }
        scene
    }

    /// The views a drag is moving (the preview shown, not cancelled with Esc).
    pub(crate) fn dragged_views(&self) -> &[ViewId] {
        match &self.drag {
            Drag::MoveViews { views, .. } if self.preview.is_some() && !self.view_drag_cancelled => views,
            _ => &[],
        }
    }

    /// The annotation a drag is moving.
    pub(crate) fn dragging_annotation_id(&self) -> Option<u64> {
        match &self.drag {
            Drag::MoveAnnotation { orig, .. } => Some(orig.id),
            _ => None,
        }
    }

    /// The unselected note whose leader is held by its end, bend or node: that leader is orange (live
    /// hm1224-drw-leaderdrag2 s41, s52).
    pub(crate) fn held_leader(&self) -> Option<u64> {
        let (Drag::LeaderEnd { id, .. } | Drag::LeaderBend { id, .. } | Drag::LeaderNode { id, .. }) = &self.drag else { return None };
        (!self.selection.contains(&Sel::Annotation(*id))).then_some(*id)
    }

    /// The drawing's render style: the gray area round the sheet and Onshape's drawing highlight colours.
    pub(crate) fn render_style(&self) -> Style {
        let mut style = Style::default();
        // Gray drawing area around the white sheet; Onshape highlight colors.
        let bg = crate::theme::lin(self.model_bg.unwrap_or(crate::theme::view().sheet_surround.hex()));
        style.background_top = bg;
        style.background_bottom = bg;
        // Drawings use their own (behaviours 1480, asb/u-906/907): hover #CCB292, selected #CC925C; a tool's hovered
        // edge orange too (live drw/dact-aa-d3); highlighted lines 2 px solid, antialiased (live dh0, dsel3, d-sel-view).
        style.hover_color = crate::theme::lin(self.edge_hover_colour());
        style.select_color = crate::theme::linear(sheet_marks().selected);
        style.lit_line_px = LIT_LINE_PX;
        // Other members of a hovered / selected annotation group (live
        // drawing/423: #EBEB92).
        style.accent_color = crate::theme::linear(sheet_marks().group);
        style.show_edges = false;
        style
    }

    /// Tools that pick edges highlight the hovered edge alone, not its view (qa DWG-E2E-SILHOUETTE: Edge to edge
    /// centerline tinted the view), in orange (behaviours "drawing Dimension tool", live drw/dact-aa-d3).
    /// A lit edge's colour: orange in the tools that pick edges, tan in Select and in Line to line angular, Point to
    /// line, Line to line and Radial (live drw-dims-1123 INDEX "Hover colours").
    pub(crate) fn edge_hover_colour(&self) -> u32 {
        use noshape_scene::drawing_tools::DimTool;
        match self.tool {
            Tool::Dimension { kind: DimTool::Angle | DimTool::PointLine | DimTool::LineLine | DimTool::Radius, .. } => sheet_marks().hover.hex(),
            Tool::HoleCallout { .. } | Tool::Gdt => sheet_marks().selected.hex(),
            _ if self.tool_picks_edges() => sheet_marks().selected.hex(),
            _ => sheet_marks().hover.hex(),
        }
    }

    fn tool_picks_edges(&self) -> bool {
        matches!(
            self.tool,
            Tool::Dimension { .. } | Tool::Auxiliary { .. } | Tool::Centermark | Tool::Centerline { .. } | Tool::EdgeCenterline { .. } | Tool::VirtualSharp { .. } | Tool::SurfaceFinish | Tool::Sketch { .. } | Tool::Constrain { .. } | Tool::Balloon { .. } | Tool::Ordinate { .. } | Tool::Datum { anchor: None }
        )
    }

    /// The hovered view's frame (live D1, 2068: tan rgb(204,178,146) ~8 px outside its geometry, its edges as they
    /// are) and a selected view's (its edges orange; with the pointer off it, a frame in that orange).
    fn push_view_frames(&self, scene: &mut Scene) {
        use noshape_render::{LineData, LineSegment};
        let frames = self.view_frames();
        if frames.is_empty() {
            return;
        }
        let width = LIT_LINE_PX;
        let mut lines = LineData::default();
        for (v, rgb) in frames {
            let Some(pl) = self.placement(v) else { continue };
            let color = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
            let (a, c) = noshape_scene::drawing_tools::view_frame_box(pl.min, pl.max);
            let q = [[a[0], a[1]], [c[0], a[1]], [c[0], c[1]], [a[0], c[1]], [a[0], a[1]]];
            for w in q.windows(2) {
                lines.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.6], b: [w[1][0] as f32, w[1][1] as f32, 0.6], color, pick_id: 0, width, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        let up = self.gpu.uploader();
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(18));
    }

    /// The projected, auxiliary, section or detail view being placed: its preview's id (drawn grey in a 1 px frame, a section's label
    /// left out, live2 place-1118).
    pub(crate) fn placing_view(&self) -> Option<ViewId> {
        if !matches!(self.tool, Tool::Projected { parent: Some(_) } | Tool::Auxiliary { parent: Some(_) } | Tool::Section { line: Some(_), .. } | Tool::Detail { radius: Some(_), .. }) {
            return None;
        }
        let shown = self.preview.as_ref()?.sheets.get(self.sheet)?;
        let have = self.drawing.sheets.get(self.sheet)?;
        shown.views.iter().map(|v| v.id).find(|id| have.view(*id).is_none())
    }

    /// A section's cutting line placed, the pointer still in its parent: only the cutting line, its arrows and the picked
    /// point's dot show; the view previews once the pointer leaves the parent (qa wf23-08 step 3).
    pub(crate) fn section_in_parent(&self) -> bool {
        let Tool::Section { parent: Some(p), line: Some(_), .. } = &self.tool else { return false };
        if self.section_dlg.as_ref().is_some_and(|d| d.placed.is_some()) {
            return false;
        }
        let c = self.cursor;
        self.placement(*p).is_some_and(|pl| (pl.min[0]..=pl.max[0]).contains(&c[0]) && (pl.min[1]..=pl.max[1]).contains(&c[1]))
    }

    /// The placed projected view's box: a 1 px frame rgb(154,165,175), as far out as a selected view's frame.
    fn push_placing_frame(&self, scene: &mut Scene) {
        use noshape_render::{LineData, LineSegment};
        if self.section_in_parent() {
            return;
        }
        let Some(pl) = self.placing_view().and_then(|v| self.placement(v)) else { return };
        // A detail's frame stands 12 px clear of its circle (live2 place-1118).
        let off = self.tol_mm(if matches!(self.tool, Tool::Detail { .. }) { 12.0 } else { 8.0 });
        let (a, c) = ([pl.min[0] - off, pl.min[1] - off], [pl.max[0] + off, pl.max[1] + off]);
        let q = [[a[0], a[1]], [c[0], a[1]], [c[0], c[1]], [a[0], c[1]], [a[0], a[1]]];
        let mut lines = LineData::default();
        for w in q.windows(2) {
            lines.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.6], b: [w[1][0] as f32, w[1][1] as f32, 0.6], color: sheet_marks().ghost_frame.rgb8(), pick_id: 0, width: 1.0, style: LineSegment::ON_TOP, dash_from: 0.0 });
        }
        let up = self.gpu.uploader();
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(18));
    }

    /// The section view whose cutting line is under the pointer.
    pub(crate) fn hovered_cut_line(&self) -> Option<ViewId> {
        match self.built.as_ref()?.picks.get(self.hover? as usize)? {
            PickTarget::SectionLine(v) => Some(*v),
            _ => None,
        }
    }

    /// The cutting lines' looks in Select (see [`CutLineLooks`]).
    pub(crate) fn cut_line_looks(&self) -> CutLineLooks {
        use noshape_model::drawing::font;
        let mut lit = Vec::new();
        let mut grips = Vec::new();
        let mut ink = noshape_render::MeshData::default();
        let mut related = Vec::new();
        let mut blue = noshape_render::MeshData::default();
        let mut chosen = Vec::new();
        let mut chosen_ink = noshape_render::MeshData::default();
        let Some(b) = self.built.as_ref() else { return CutLineLooks { lit, grips, ink, related, blue, chosen, chosen_ink } };
        let hovered = self.hovered_cut_line().filter(|_| matches!(self.tool, Tool::Select));
        // The hovered cutting line tinted with its grips; a selected view's cutting lines show their grips alone while
        // the pointer is over it (live2 drw-tools-1119 centermark-sel: none once it moves away).
        let selected = |w: ViewId| self.selection.contains(&Sel::View(w)) && self.placement(w).is_some_and(|pl| (pl.min[0]..=pl.max[0]).contains(&self.cursor[0]) && (pl.min[1]..=pl.max[1]).contains(&self.cursor[1]));
        // The section view hovered or selected: its cutting line, arrows and letters light blue, no grips (qa workflows-1123
        // 08 s4-6).
        let shown = self.view_under_pointer().filter(|_| matches!(self.tool, Tool::Select));
        let lit_view = |w: ViewId| shown == Some(w) || (matches!(self.tool, Tool::Select) && self.selection.contains(&Sel::View(w)));
        let lines: Vec<(ViewId, CutLook)> = b.resolved.views.iter().filter(|w| b.resolved.section_points(w.id).is_some()).filter_map(|w| match () {
            _ if hovered == Some(w.id) => Some((w.id, CutLook::Hovered)),
            // Selected on its own, the pointer gone: orange (live2 hm1225-drw-sectmid; tan under the pointer, drw-tools-1119
            // centermark-sel case 2).
            _ if self.selection.contains(&Sel::CutLine(w.id)) => Some((w.id, CutLook::Selected)),
            _ if lit_view(w.id) => Some((w.id, CutLook::Related)),
            _ => b.resolved.parent_of(w.id).is_some_and(selected).then_some((w.id, CutLook::Grips)),
        }).collect();
        let mut dot = |p: [f64; 2], color: [u8; 4]| grips.push((p, color));
        let tri = |m: &mut noshape_render::MeshData, pts: &[[f64; 2]], idx: &[u32]| {
            let base = m.positions.len() as u32;
            for p in pts {
                m.positions.push([p[0] as f32, p[1] as f32, 0.5]);
                m.normals.push([0.0, 0.0, 1.0]);
                m.pick_ids.push(0);
            }
            m.indices.extend(idx.iter().map(|i| base + i));
        };
        let len = |pts: &[[f64; 2]]| pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
        for (v, look) in lines {
            let mine = |pick: u32| b.picks.get(pick as usize) == Some(&PickTarget::SectionLine(v));
            let picks = b.picks.iter().enumerate().filter(|(_, t)| **t == PickTarget::SectionLine(v)).map(|(i, _)| i as u32);
            match look {
                CutLook::Hovered => lit.extend(picks),
                CutLook::Selected => chosen.extend(picks),
                CutLook::Related => related.extend(picks),
                CutLook::Grips => {}
            }
            let (tint, mesh) = match look {
                CutLook::Hovered => (true, &mut ink),
                CutLook::Selected => (true, &mut chosen_ink),
                CutLook::Related => (true, &mut blue),
                CutLook::Grips => (false, &mut ink),
            };
            let Some(line) = b.geometry.lines.iter().filter(|l| mine(l.pick)).max_by(|l, m| len(&l.points).total_cmp(&len(&m.points))) else { continue };
            let (Some(&first), Some(&last)) = (line.points.first(), line.points.last()) else { continue };
            // Live2 recheck-1119: the arrows and letters tan, a tan grip at both ends of each arrow (the line's end and
            // the tip), a light-blue one on the model point it follows (its anchor).
            let moved = b.resolved.view(v).map_or([[0.0; 2]; 2], |w| w.cut_letters);
            let mark = if look == CutLook::Selected { sheet_marks().selected } else { sheet_marks().hover };
            for (k, (ti, t)) in b.geometry.texts.iter().enumerate().filter(|(_, t)| mine(t.pick)).enumerate() {
                if tint {
                    let (pts, idx) = font::text_fill_font(t, b.geometry.text_font(ti));
                    tri(mesh, &pts, &idx);
                }
                // (Its arrow stays where a dragged letter was.)
                let (end, off) = if k == 0 { (first, moved[0]) } else { (last, moved[1]) };
                let d = [t.pos[0] - off[0] - end[0], t.pos[1] - off[1] - end[1]];
                let l = d[0].hypot(d[1]).max(1e-9);
                let sight = [d[0] / l, d[1] / l];
                let reach = (l - 1.1 * t.height).max(0.0);
                let tip = [end[0] + sight[0] * reach, end[1] + sight[1] * reach];
                if look != CutLook::Related {
                    dot(end, mark.rgb8());
                    dot(tip, mark.rgb8());
                }
                let near = |p: &[f64; 2]| views::dist_to_segment(*p, end, tip) <= reach * 0.3;
                for f in b.geometry.fills.iter().filter(|f| tint && f.points.len() >= 3 && f.points.iter().all(near)) {
                    let idx: Vec<u32> = (1..f.points.len() as u32 - 1).flat_map(|i| [0, i, i + 1]).collect();
                    tri(mesh, &f.points, &idx);
                }
            }
            let drawn = &b.resolved;
            if look != CutLook::Related
                && let Some(pl) = drawn.parent_of(v).and_then(|p| self.placement(p))
                && let Some((_, at)) = drawn.view(v).and_then(|w| w.cut_anchor.as_ref())
            {
                dot(pl.to_sheet(*at), sheet_marks().related.rgb8());
            }
        }
        CutLineLooks { lit, grips, ink, related, blue, chosen, chosen_ink }
    }

    /// The picks whose texts aren't drawn: Edit section… open, its cutting line's letters (live workflows-1123 08 s7-9).
    /// Sheet lines not drawn: a Connected detail's dashed line while Edit detail… is open (live qa wf23-09 step 22) or
    /// while the detail is being placed (its profile plain, qa wf23-09 step 7).
    pub(crate) fn hidden_lines(&self, built: &BuiltSheet) -> Vec<std::ops::Range<usize>> {
        let placing = self.placing_view().filter(|_| matches!(self.tool, Tool::Detail { .. }));
        let Some(editing) = self.detail_editing().or(placing).map(PickTarget::DetailCircle) else { return Vec::new() };
        let dashed = |l: &noshape_model::drawing::sheet::Polyline2| !l.closed && l.points.len() == 2 && l.style == noshape_model::drawing::sheet::LineStyle::Hidden;
        built.geometry.lines.iter().enumerate().filter(|(_, l)| dashed(l) && built.picks.get(l.pick as usize) == Some(&editing)).map(|(i, _)| i..i + 1).collect()
    }

    pub(crate) fn hidden_texts(&self, built: &BuiltSheet) -> HashSet<u32> {
        let Some(editing) = self.section_edit.as_ref().map(|e| PickTarget::SectionLine(e.view)) else { return HashSet::new() };
        built.picks.iter().enumerate().filter(|(_, t)| **t == editing).map(|(i, _)| i as u32).collect()
    }

    /// The callout just placed while the pointer stays on the click (2 px): drawn lit, its ring orange on a box with its
    /// anchor dot, as live does (qa workflows-1123 10 s16, s18).
    pub(crate) fn placed_callout_lit(&self) -> Option<u64> {
        let (id, at) = self.placed_callout?;
        let near = (self.cursor[0] - at[0]).hypot(self.cursor[1] - at[1]) <= self.tol_mm(2.0);
        (matches!(self.tool, Tool::Balloon { anchor: None }) && near).then_some(id)
    }

    /// The view under the pointer in Select, picked by its body, an edge or its label (not its cutting line or detail
    /// circle in the parent).
    pub(crate) fn view_under_pointer(&self) -> Option<ViewId> {
        match self.built.as_ref()?.picks.get(self.hover? as usize)? {
            PickTarget::View(v) | PickTarget::Edge { view: v, .. } | PickTarget::ViewLabel(v) | PickTarget::BrokenOut { view: v, .. } => Some(*v),
            _ => None,
        }
    }

    fn push_cut_line_hover(&self, scene: &mut Scene) {
        use noshape_render::{LineSegment, PointData, PointSprite};
        let CutLineLooks { lit, grips: marks, ink, related, blue, chosen, chosen_ink } = self.cut_line_looks();
        for i in lit {
            scene.add_flag(i, state::HOVER);
        }
        for i in chosen {
            scene.add_flag(i, state::SELECTED);
        }
        self.push_related_marks(scene, &related, &blue);
        if marks.is_empty() {
            return;
        }
        let grips = PointData { points: marks.iter().map(|(p, color)| PointSprite { position: [p[0] as f32, p[1] as f32, 0.75], color: *color, pick_id: 0, size: if color[2] == 0xf1 { 11.0 } else { 10.0 }, style: LineSegment::ON_TOP, _pad: 0 }).collect() };
        let up = self.gpu.uploader();
        for (ink, mark) in [(&ink, sheet_marks().hover), (&chosen_ink, sheet_marks().selected)] {
            if !ink.indices.is_empty() {
                scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(ink))).with_color(crate::theme::linear(mark)).unlit().unpickable().layer(19));
            }
        }
        scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&grips))).per_primitive_color().unpickable().layer(23));
    }

    /// The views framed now and the frame's colour: the hovered one tan, the other selected ones orange.
    pub(crate) fn view_frames(&self) -> Vec<(ViewId, u32)> {
        // (The Hatch region dialog frames no view: live2 drw-tools-1119 hc.png.)
        // (Nor does a dragged leader end's edge: live drw-drag-feel-1122 L.)
        let select = matches!(self.tool, Tool::Select) && self.hatch_dlg.is_none() && !matches!(self.drag, Drag::LeaderEnd { .. });
        // Placing projected views: the view under the pointer framed as hovered, the parent (and a picked one) as
        // selected (live workflow 09 s05, s06).
        let projecting = matches!(self.tool, Tool::Projected { parent: Some(_) });
        let lit = self.lit_parent();
        let hovered = self.hover.and_then(|h| self.sel_of_pick(h)).and_then(|s| match s {
            // Its View properties open, a selected view keeps the selection frame under the pointer (live
            // drw-edge-view-hover-matrix v5).
            // Just clicked inside a view (pointer unmoved) shows its selection frame; on one of its edges, the hover frame
            // (live drw-edge-view-hover-matrix e1, ui-parity view vs view_edge clicks).
            Sel::View(v) if select && !((self.view_props.is_some() || self.click_still.is_some()) && self.selection.contains(&Sel::View(v))) => Some(v),
            Sel::Edge(v, _) | Sel::CutLine(v) | Sel::DetailCircle(v) if select && !(self.view_props.is_some() && self.selection.contains(&Sel::View(v))) => Some(v),
            Sel::View(v) if projecting && lit != Some(v) && !self.selection.contains(&Sel::View(v)) => Some(v),
            _ => None,
        });
        // A hovered cutting line or detail circle frames its view light blue (live2 drw-tools-1119 sl.png,
        // hm1225-drw-detaillink).
        let colour = if select && (self.hovered_cut_line().is_some() || self.detail_circle_of(self.hover).is_some()) { sheet_marks().related.hex() } else { sheet_marks().hover.hex() };
        // A dragged view: the selected look's frame (live drw-drag-feel-1122 V).
        let dragged = self.dragged_views();
        let hovered = hovered.filter(|v| !dragged.contains(v));
        let mut frames: Vec<(ViewId, u32)> = hovered.map(|v| (v, colour)).into_iter().chain(dragged.iter().map(|v| (*v, sheet_marks().selected.hex()))).collect();
        for s in self.selection.iter().chain(lit.map(Sel::View).iter()) {
            if let Sel::View(v) = s
                && Some(*v) != hovered
                && !frames.iter().any(|f| f.0 == *v)
            {
                frames.push((*v, sheet_marks().selected.hex()));
            }
            // A selected cutting line or detail circle keeps its view framed as hovered (live2 hm1225-drw-sectmid,
            // hm1225-drw-detaillink).
            if let Sel::CutLine(v) | Sel::DetailCircle(v) = s
                && !frames.iter().any(|f| f.0 == *v)
            {
                frames.push((*v, sheet_marks().related.hex()));
            }
        }
        // Edit section… open: the section framed orange (live workflows-1123 08 s7-9).
        if let Some(v) = self.section_edit.as_ref().map(|e| e.view)
            && !frames.iter().any(|f| f.0 == v)
        {
            frames.push((v, sheet_marks().selected.hex()));
        }
        frames
    }

    /// The view just placed while the projected view tool goes on: drawn picked, orange with an orange frame, though
    /// not selected (live 2068, workflow 09 s05).
    pub(crate) fn lit_parent(&self) -> Option<ViewId> {
        match self.tool {
            Tool::Projected { parent: Some(p) } if self.projection_parent_lit => Some(p),
            _ => None,
        }
    }

    /// The tables hovered (in Select) or selected, each with the row (or a general table's cell) under the pointer.
    pub(crate) fn lit_tables(&self) -> Vec<(u64, Option<(usize, usize)>)> {
        let hovered = self.hovered_table();
        let mut out: Vec<(u64, Option<(usize, usize)>)> = Vec::new();
        if let Some(t) = hovered {
            let cell = self.built.as_ref().and_then(|b| b.table_layout(t)).and_then(|l| l.cell_at(self.cursor));
            out.push((t, cell));
        }
        // A table with a selected cell shows only the cell's outline until hovered (live drwm-4b b3, b4).
        for s in &self.selection {
            if let Sel::Table(t) = s
                && Some(*t) != hovered
                && self.cell_sel.is_none_or(|c| c.table != *t)
            {
                out.push((*t, None));
            }
        }
        out
    }

    /// The table under the pointer with no tool.
    pub(crate) fn hovered_table(&self) -> Option<u64> {
        self.hover.and_then(|h| self.sel_of_pick(h)).and_then(|s| match s {
            Sel::Table(t) if matches!(self.tool, Tool::Select) => Some(t),
            _ => None,
        })
        // Its right-click menu open, the table stays hovered (live workflows-1123 10 s8).
        .or(self.menu_table.filter(|_| self.pointer_off))
    }

    /// A hovered or selected table's look (live tables-1118 h-stack, behaviours 1482 / 26614): its ink as it is, rows
    /// #f1f1f1 and the header #ebebeb under it, the hovered row or header (a general table's cell) #e2e2e2, and a tan #ccb292
    /// frame round it.
    fn push_table_looks(&self, scene: &mut Scene) {
        use noshape_model::drawing::TableKind;
        use noshape_render::{LineData, LineSegment, MeshData};
        let Some(b) = &self.built else { return };
        let tables = self.lit_tables();
        if tables.is_empty() {
            return;
        }
        let quad = |m: &mut MeshData, lo: [f64; 2], hi: [f64; 2]| {
            let base = m.positions.len() as u32;
            for p in [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]] {
                m.positions.push([p[0] as f32, p[1] as f32, 0.0]);
                m.normals.push([0.0, 0.0, 1.0]);
                m.pick_ids.push(0);
            }
            m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        let (mut rows, mut header, mut lit) = (MeshData::default(), MeshData::default(), MeshData::default());
        let mut frame = LineData::default();
        let hovered = self.hovered_table();
        for (id, cell) in tables {
            let (Some(t), Some(l)) = (self.current_sheet().table(id), b.table_layout(id)) else { continue };
            let n = l.ys.len().saturating_sub(1);
            if n == 0 || l.xs.len() < 2 {
                continue;
            }
            // Selected with the pointer away: the frame only, its rows white (live drwm-4b b0, b5).
            let (x0, x1) = (l.xs[0], l.xs[l.xs.len() - 1]);
            // Only with the pointer on the table: its corner dot just outside it fills nothing (live workflows-1123 10 s6-7).
            let (y0, y1) = l.ys.iter().fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
            let c = self.cursor;
            let fills = Some(id) == hovered && (self.pointer_off || (c[0] >= x0 && c[0] <= x1 && c[1] >= y0 && c[1] <= y1));
            let row_box = |r: usize| ([x0, l.ys[r + 1]], [x1, l.ys[r]]);
            let first = l.title as usize;
            let header_row = match &t.kind {
                TableKind::General { header, .. } => header.then_some(first),
                TableKind::Bom { bottom_to_top, .. } | TableKind::Hole { bottom_to_top, .. } | TableKind::CutList { bottom_to_top, .. } | TableKind::Custom { bottom_to_top, .. } => Some(if *bottom_to_top { n - 1 } else { first }),
                TableKind::Revision { .. } => None,
            };
            let by_row = !matches!(t.kind, TableKind::General { .. });
            // A merged cell lights every row it spans (live drw-hole-table-cell-panel 13: a size's SIZE cell, A1–A3).
            let lit_rows = cell.map(|(cr, cc)| l.merges.iter().find(|m| m.contains(cr, cc)).map_or(cr..=cr, |m| m.row..=m.row + m.rows - 1));
            for r in (0..n).filter(|_| fills) {
                let (lo, hi) = row_box(r);
                // (`cell_at` counts rows under the title row.) A hovered header is lit as a row (live drwm-4b b1).
                let lit_row = by_row && r >= first && lit_rows.as_ref().is_some_and(|rs| rs.contains(&(r - first)));
                quad(if lit_row { &mut lit } else if Some(r) == header_row { &mut header } else { &mut rows }, lo, hi);
            }
            if let (false, Some((r, c))) = (by_row, cell.map(|(r, c)| (r + first, c)))
                && r + 1 < l.ys.len()
                && c + 1 < l.xs.len()
            {
                quad(&mut lit, [l.xs[c], l.ys[r + 1]], [l.xs[c + 1], l.ys[r]]);
            }
            let (lo, hi) = (l.min(), l.max());
            let q = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]], [lo[0], lo[1]]];
            for w in q.windows(2) {
                frame.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.6], b: [w[1][0] as f32, w[1][1] as f32, 0.6], color: sheet_marks().hover.rgb8(), pick_id: 0, width: LIT_LINE_PX, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        let up = self.gpu.uploader();
        let look = &noshape_ui::t().drawing;
        for (m, colour) in [(rows, look.table_rows), (header, look.table_header), (lit, look.table_lit)] {
            if !m.indices.is_empty() {
                scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color(crate::theme::lin(colour.hex())).unlit().unpickable().layer(-1));
            }
        }
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&frame))).per_primitive_color().unpickable().layer(18));
    }

    /// Onshape's hovered-annotation look (live, drawing/14): its lines in
    /// `#ccb292`, a `#ccb292` box behind its text, attachment points as
    /// `#90cef1` dots, dimension-line ends as `#cc925c` dots and flip
    /// handles as `#cc925c` diamonds. A selected dimension's is the same in
    /// `#cc925c` (live dsel3), its text black.
    /// An annotation's lines drawn in its hover / selection colour. A hovered balloon tints only itself: its leaders
    /// stay black with their arrowheads (live workflow 23 step 24).
    pub(crate) fn tinted_lines<'a>(&self, built: &'a BuiltSheet, picks: &[u32], colour: u32) -> Vec<(usize, &'a noshape_model::drawing::sheet::Polyline2)> {
        let g = &built.geometry;
        let balloon = picks.first().and_then(|p| match self.sel_of_pick(*p) {
            Some(Sel::Annotation(id)) => built.resolved.annotations.iter().find(|a| a.id == id && matches!(a.kind, AnnotationKind::Balloon { .. })),
            _ => None,
        });
        let leaders: Vec<&[[f64; 2]]> = match balloon {
            // Hovered or selected, its leaders keep their ink (live workflow 23 s24, workflows-1123 10 s20-22).
            Some(a) if colour == sheet_marks().hover.hex() || colour == sheet_marks().selected.hex() => g.leader_paths.iter().filter(|(id, ..)| *id == a.id).map(|(_, _, p)| p.points.as_slice()).collect(),
            _ => Vec::new(),
        };
        g.lines.iter().enumerate().filter(|(_, l)| picks.contains(&l.pick) && !leaders.contains(&l.points.as_slice())).collect()
    }

    /// The tinted lines as drawn: a centerline stays dashed (live drw-hover-1122).
    pub(crate) fn tinted_pieces(&self, built: &BuiltSheet, picks: &[u32], colour: u32) -> Vec<(noshape_model::drawing::sheet::LineStyle, Vec<[f64; 2]>)> {
        let g = &built.geometry;
        self.tinted_lines(built, picks, colour).into_iter().flat_map(|(li, l)| {
            noshape_model::drawing::sheet::dash(&l.points, l.closed, &g.line_pen(li).1, g.line_dash_phase(li)).into_iter().map(move |p| (l.style, p))
        }).collect()
    }

    fn push_annotation_look(&self, scene: &mut Scene, built: &BuiltSheet, picks: &[u32], colour: u32) {
        use noshape_model::drawing::sheet::GripKind;
        use noshape_render::{LineData, LineSegment, MeshData, PointData, PointSprite};
        let ink = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8, 255];
        let grip = sheet_marks().selected.rgb8();
        let g = &built.geometry;
        let mut lines = LineData::default();
        for (style, piece) in self.tinted_pieces(built, picks, colour) {
            let width = drawing_scene::px_width(style, self.zoom).max(LIT_LINE_PX);
            for w in piece.windows(2) {
                lines.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.4], b: [w[1][0] as f32, w[1][1] as f32, 0.4], color: ink, pick_id: 0, width, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        // Label boxes (behind the text, above the paper) and diamond grips.
        let mut boxes = MeshData::default();
        let (mut diamonds, mut rims) = (MeshData::default(), MeshData::default());
        let quad = |m: &mut MeshData, c: [[f64; 2]; 4], z: f32| {
            let base = m.positions.len() as u32;
            for p in c {
                m.positions.push([p[0] as f32, p[1] as f32, z]);
                m.normals.push([0.0, 0.0, 1.0]);
                m.pick_ids.push(0);
            }
            m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        // A hovered or held note with a leader keeps its text plain: only the leader lights (live drw-drag-feel-1122 N).
        let sheet = self.current_sheet();
        let led = |s: Sel| matches!(s, Sel::Annotation(id) if sheet.annotations.iter().any(|a| a.id == id && matches!(&a.kind, AnnotationKind::Note { style, .. } if !style.leaders.is_empty())));
        let held = self.held_leader().map(Sel::Annotation);
        let plain_text = picks.first().and_then(|p| self.sel_of_pick(*p)).is_some_and(|s| led(s) && (colour == sheet_marks().hover.hex() || held == Some(s)));
        for t in g.texts.iter().filter(|t| !plain_text && picks.contains(&t.pick)) {
            quad(&mut boxes, hover_box(t), -0.5);
        }
        let mut points = PointData::default();
        let r = 6.0 / self.zoom.max(1e-6);
        // Its palette open: only the attachment dots, its arrowheads kept, no end dots or flip diamonds (live drwm-2
        // d5-d7, drwm-5).
        let editing = self.palette.as_ref().is_some_and(|p| picks.first().is_some_and(|k| self.picks_of(Sel::Annotation(p.id)).contains(k)));
        // Onshape shows the grips instead of the arrowheads: cover the
        // arrows that end at this annotation's dimension-line ends.
        let ends: Vec<[f64; 2]> = g.grips.iter().filter(|gr| !editing && picks.contains(&gr.pick) && gr.kind == GripKind::End).map(|gr| gr.pos).collect();
        let mut covers = MeshData::default();
        for f in g.fills.iter().filter(|f| f.points.len() == 3 && ends.iter().any(|e| (e[0] - f.points[0][0]).abs() < 1e-6 && (e[1] - f.points[0][1]).abs() < 1e-6)) {
            let base = covers.positions.len() as u32;
            for p in &f.points {
                covers.positions.push([p[0] as f32, p[1] as f32, 0.2]);
                covers.normals.push([0.0, 0.0, 1.0]);
                covers.pick_ids.push(0);
            }
            covers.indices.extend_from_slice(&[base, base + 1, base + 2]);
        }
        for gr in g.grips.iter().filter(|gr| picks.contains(&gr.pick) && (!editing || gr.kind == GripKind::Origin)) {
            let [x, y] = gr.pos;
            match gr.kind {
                GripKind::Handle => quad(&mut diamonds, [[x - r, y], [x, y - r], [x + r, y], [x, y + r]], 0.6),
                // Live (12-15 grip-drags): a 10 px square with a dark rim.
                GripKind::Tip => {
                    let k = 1.0 / self.zoom.max(1e-6);
                    for (mesh, h, z) in [(&mut rims, 5.0 * k, 0.6), (&mut diamonds, 4.0 * k, 0.65)] {
                        quad(mesh, [[x - h, y - h], [x + h, y - h], [x + h, y + h], [x - h, y + h]], z);
                    }
                }
                kind => points.points.push(PointSprite { position: [x as f32, y as f32, 0.7], color: if kind == GripKind::Origin { sheet_marks().related.rgb8() } else { grip }, pick_id: 0, size: 9.0, style: LineSegment::ON_TOP, _pad: 0 }),
            }
        }
        let up = self.gpu.uploader();
        if !boxes.indices.is_empty() {
            scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&boxes))).with_color(crate::theme::lin(colour)).unlit().unpickable().layer(-4));
        }
        if !covers.indices.is_empty() {
            scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&covers))).with_color([1.0, 1.0, 1.0, 1.0]).unlit().unpickable().layer(19));
        }
        if !lines.segments.is_empty() {
            scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(20));
        }
        if !rims.indices.is_empty() {
            scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&rims))).with_color(crate::theme::linear(sheet_marks().rim)).unlit().unpickable().layer(20));
        }
        if !diamonds.indices.is_empty() {
            scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&diamonds))).with_color(crate::theme::linear(sheet_marks().selected)).unlit().unpickable().layer(21));
        }
        if !points.points.is_empty() {
            scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&points))).per_primitive_color().unpickable().layer(22));
        }
    }

    fn submit(&mut self, window: &mut Window) {
        let size = self.bounds.size;
        let scale = window.scale_factor();
        let w = (f32::from(size.width) * scale).round() as u32;
        let h = (f32::from(size.height) * scale).round() as u32;
        if w < 2 || h < 2 {
            return;
        }
        if self.geometry_dirty {
            let t = std::time::Instant::now();
            self.rebuild_render_data();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            if ms > 10.0 && noshape_render::perf::enabled() {
                noshape_render::perf::milestone(&format!("drawing: render data rebuilt on the UI thread in {ms:.1} ms (zoom {:.2})", self.zoom));
            }
        }
        self.rebuild_overlay();
        let mut style = self.render_style();
        style.margin = crate::picture_area::picture_margin(self.room, scale, (w, h));
        let past = |v: u32| f64::from(v) / f64::from(scale);
        let margin = [style.margin.left, style.margin.top, style.margin.right, style.margin.bottom].map(past);
        self.seq += 1;
        let armed = noshape_render::perf::take_armed();
        if !armed.is_empty() {
            self.frame_milestones.push_back((self.seq, armed));
        }
        self.frame_cams.push_back((self.seq, FrameCam { center: self.center, zoom: self.zoom, size: self.size_px(), margin }));
        while self.frame_cams.len() > 8 {
            self.frame_cams.pop_front();
        }
        self.gpu.submit(RenderJob {
            target: self.target_id,
            scene: Arc::new(self.build_scene()),
            camera: self.camera(),
            width: w,
            height: h,
            device_pixel_ratio: scale,
            style,
            pick: false,
            seq: self.seq,
        });
        self.frame_dirty = false;
    }

    fn present(&mut self, res: FrameResult, window: &mut Window, cx: &mut Context<Self>) {
        let (seq, result, _ms) = res;
        if seq < self.last_presented {
            return;
        }
        self.last_presented = seq;
        while self.frame_milestones.front().is_some_and(|(s, _)| *s <= seq) {
            for m in self.frame_milestones.pop_front().map(|f| f.1).unwrap_or_default() {
                noshape_render::perf::milestone(&m);
            }
        }
        match result {
            Ok((_, image)) => {
                if let Some(old) = self.image.replace(image) {
                    let _ = window.drop_image(old);
                }
                while self.frame_cams.front().is_some_and(|(s, _)| *s < seq) {
                    self.frame_cams.pop_front();
                }
                self.image_cam = self.frame_cams.front().filter(|(s, _)| *s == seq).map(|(_, c)| *c);
            }
            Err(e) => log::error!("drawing render failed: {e}"),
        }
        cx.notify();
    }

    /// Tests: the picture shown is the one last asked for.
    #[cfg(test)]
    pub(crate) fn picture_current(&self) -> bool {
        self.image_cam.is_some() && !self.frame_dirty && self.last_presented == self.seq
    }

    /// Request a new frame (hover/selection/camera/overlay changed).
    pub fn redraw(&mut self, cx: &mut Context<Self>) {
        self.frame_dirty = true;
        cx.notify();
    }

    // ------------------------------------------------------------ hover

    pub fn tol_mm(&self, px: f64) -> f64 {
        self.pk().tol_mm(px)
    }

    pub fn update_hover(&mut self, cx: &mut Context<Self>) {
        // The table being placed is not lit: it follows the pointer in black lines (live2 place-1118).
        let placing = |t: &PickTarget| matches!(t, PickTarget::Table(id) if self.drawing_sheet().table(*id).is_none());
        let hover = self.pk().hover_at().or_else(|| self.projecting_hover()).filter(|h| !self.pointer_off && !self.built.as_ref().and_then(|b| b.picks.get(*h as usize)).is_some_and(placing));
        let hover = if self.view_only(cx) { self.view_only_hover(hover) } else { hover };
        let hover = self.dropped_break_pick().or(hover);
        if hover != self.hover {
            if hover.and_then(|h| self.sel_of_pick(h)).is_some_and(|s| !self.esc_kept.contains(&s)) {
                self.esc_kept.clear();
            }
            self.hover = hover;
            self.redraw(cx);
        } else if self.replicate_dlg.is_some() {
            // The Replicate region box follows the pointer.
            self.redraw(cx);
        }
    }

    /// The line of the break just let go, until the pointer moves (live hm1225-drw-breakdrag: lit also where it isn't
    /// under the pointer any more).
    fn dropped_break_pick(&mut self) -> Option<u32> {
        if self.dropped_break.as_ref().is_some_and(|(_, at)| *at != self.cursor) {
            self.dropped_break = None;
        }
        let (line, _) = self.dropped_break.as_ref()?;
        self.built.as_ref()?.picks.iter().position(|p| p == line).map(|i| i as u32)
    }

    /// Placing projected views: the placed view under the pointer, which takes the hover frame (the preview never; live
    /// workflow 09 s06).
    fn projecting_hover(&self) -> Option<u32> {
        let v = self.projecting_view()?;
        self.built.as_ref()?.picks.iter().position(|t| *t == PickTarget::View(v)).map(|i| i as u32)
    }

    pub(crate) fn projecting_view(&self) -> Option<ViewId> {
        if !matches!(self.tool, Tool::Projected { parent: Some(_) }) {
            return None;
        }
        let b = self.built.as_ref()?;
        let area = |p: &&noshape_model::drawing::build::ViewPlacement| (p.max[0] - p.min[0]) * (p.max[1] - p.min[1]);
        let under = b.placements.iter().filter(|p| noshape_scene::drawing_tools::in_view_reach(p, self.cursor) && self.drawing_sheet().view(p.id).is_some());
        under.min_by(|a, c| area(a).total_cmp(&area(c))).map(|p| p.id)
    }

    /// The pointer over a panel: nothing on the sheet under it stays lit (live drw-hcallout-fit 14: the palette over a
    /// view, no view frame), unless a drag goes on under it.
    /// A reference row's card goes once its menu has closed and the pointer isn't where the row was right-clicked: the
    /// layer behind the menu ended the row's hover, so no leave of its own comes (live drw-sheet-ref-change-config).
    fn drop_left_reference_card(&mut self, window: &Window, cx: &App) {
        if self.sheets_ref_menu_at.as_ref().is_none_or(|(_, at)| *at == window.mouse_position()) || self.frame_menu.as_ref().is_some_and(|m| crate::os_menu::is_open_menu(m, cx)) {
            return;
        }
        self.sheets_ref_menu_at = None;
        self.sheets_ref_hover = None;
    }

    pub(crate) fn pointer_off_sheet(&mut self, _: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.drag, Drag::None) {
            return;
        }
        cx.stop_propagation();
        let was_on = !std::mem::replace(&mut self.pointer_off, true);
        // A table being placed is drawn only over the sheet (qa DRW-TABLE-PREVIEW-UNDER-PANEL).
        if was_on && self.placing_table() {
            self.infer_lines.clear();
            self.update_preview(cx);
        }
        if self.hover.take().is_some() {
            self.redraw(cx);
        }
    }

    pub fn placement(&self, view: ViewId) -> Option<noshape_model::drawing::build::ViewPlacement> {
        self.pk().placement(view)
    }

    /// The view under a sheet point (smallest containing view rectangle).
    pub fn view_at(&self, s: [f64; 2]) -> Option<ViewId> {
        self.pk().view_at(s)
    }
}

/// The drawing editor's cached slices (see `crate::cached_slice`): a keystroke
/// or a caret blink in a note re-renders the editor but reuses these.
#[derive(Clone)]
struct DrSlices {
    toolbar: Entity<crate::cached_slice::Slice<DrawingEditor>>,
    panel: Entity<crate::cached_slice::Slice<DrawingEditor>>,
}

impl DrawingEditor {
    fn slices(&mut self, cx: &mut Context<Self>) -> DrSlices {
        if let Some(s) = &self.slices {
            return s.clone();
        }
        use crate::cached_slice::Slice;
        let me = cx.entity();
        // The slices render on their own: light too (qa DARK-DRAWING-TOOLBAR).
        let toolbar = Slice::new(&me, |this, window, cx| light_editor(|| this.render_toolbar(window, cx)), cx);
        let panel = Slice::new(&me, |this, _, cx| light_editor(|| div().size_full().relative().children(this.render_panel(cx)).into_any_element()), cx);
        // Undo state comes from the document.
        for s in [&toolbar, &panel] {
            Slice::observing(s, &self.doc, cx);
        }
        let s = DrSlices { toolbar, panel };
        self.slices = Some(s.clone());
        s
    }
}

impl Render for DrawingEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drop_left_reference_card(window, cx);
        noshape_app_core::ui::fit_drawing_panel(window);
        // Live (dk-950): in dark mode only the shell is dark; the drawing's
        // toolbar, canvas, sheet and panels stay in the light theme.
        // In the new look only the paper stays light, with what is written on it (docs/DESIGN.md).
        if noshape_ui::floating() { self.render_editor(window, cx) } else { LightScope(gpui_kit::with_light_colors(|| self.render_editor(window, cx))).into_any_element() }
    }
}

/// `build` in the light theme where the whole editor stays light.
fn light_editor<R>(build: impl FnOnce() -> R) -> R {
    if noshape_ui::floating() { build() } else { gpui_kit::with_light_colors(build) }
}

/// The paper on a desk so dark that ink beside it couldn't be read (docs/DESIGN.md): the ink there is the text's.
pub(crate) fn dark_desk(size: [f64; 2]) -> Option<Desk> {
    let [ground, ink] = [crate::theme::view().sheet_surround.hex(), noshape_ui::t().text.primary.hex()].map(|c| crate::theme::lin(c)[1]);
    (ground < DARK_DESK).then(|| Desk { paper: size.map(|side| side as f32), ink })
}

/// What `build` lays on the paper, light in every theme.
fn on_paper<E: IntoIterator<Item = AnyElement>>(build: impl FnOnce() -> E) -> Vec<AnyElement> {
    gpui_kit::with_light_colors(|| build().into_iter().map(|el| in_view(LightScope(el))).collect())
}

/// `el` cut off where the cards round the view begin.
fn in_view(el: impl IntoElement) -> AnyElement {
    if noshape_ui::floating() { noshape_ui::view_marks(el).into_any_element() } else { el.into_any_element() }
}

/// The ground of a field or a head typed as white into a drawing's panels.
pub(crate) fn panel_ground() -> Rgba {
    if noshape_ui::floating() { noshape_ui::role::surface_panel() } else { gpui_kit::with_light_colors(noshape_ui::role::surface_panel) }
}

/// Lays out, prepaints and paints its child with hex colours unthemed: the
/// components (checkboxes, select buttons) build their colours then, after
/// `render` (qa DARK-DRAWING-PANEL-CONTROLS).
struct LightScope(AnyElement);

impl IntoElement for LightScope {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for LightScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (gpui_kit::with_light_colors(|| self.0.request_layout(window, cx)), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        gpui_kit::with_light_colors(|| self.0.prepaint(window, cx));
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        gpui_kit::with_light_colors(|| self.0.paint(window, cx));
    }
}

impl DrawingEditor {
    fn render_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let veil = self.loading_veil(window, cx);
        // A closed view dialog took the focus with it (its fields): the sheet
        // takes it back, so shortcuts work at once (qa5 D5; live keeps them).
        if window.focused(cx).is_none() || (self.first_field.is_focused(window) && self.view_props.is_none() && self.move_sheet.is_none()) {
            window.focus(&self.focus, cx);
        }
        if std::mem::take(&mut self.first_due) {
            // A section's or detail's View properties open on Scale, its text selected (live workflows-1123 08 s16).
            if let Some(s) = self.view_props.as_ref().and_then(|p| p.scale_first()) {
                window.focus(&s.read(cx).focus_handle(cx), cx);
                s.update(cx, |s, cx| s.select_all(window, cx));
            } else {
                window.focus(&self.first_field, cx);
            }
        }
        self.first_lit = self.first_field.is_focused(window);
        self.sync_section_dlg(window, cx);
        if let Some(e) = self.section_edit.as_mut() {
            e.label_focused = e.label.0.read(cx).focus_handle(cx).is_focused(window);
        }
        self.sync_aligned_dlg(window, cx);
        self.sync_target_dims_preview(cx);
        self.sync_sf_panel(window, cx);
        self.sync_break_dlg(window, cx);
        self.sync_aux_dlg(window, cx);
        self.sync_detail_dlg(window, cx);
        self.sync_crop_dlg();
        self.sync_chooser(window, cx);
        self.sync_revision_dlg();
        self.sync_weld_dlg(window, cx);
        self.sync_edge_condition_dlg(window, cx);
        self.sync_callout_dlg(window, cx);
        self.sync_table_dlg();
        self.sync_hole_table_dlg();
        self.sync_custom_dlg(cx);
        self.sync_table_tool(window, cx);
        self.sync_cell_panel(window, cx);
        self.sync_datum_dlg(window, cx);
        self.sync_gdt_dlg(window, cx);
        // The label typed in the Auxiliary view dialog (pending_view has no cx).
        if let Some(d) = &self.aux_dlg {
            self.aux_letter = d.label.read(cx).value().trim().to_string();
        }
        self.sync_centermark_dlg();
        self.sync_insert_inputs(window, cx);
        self.sync_drawprops_inputs(window, cx);
        self.track_sheet_len_focus(window, cx);
        if !self.fitted && self.size_px()[0] > 10.0 {
            self.zoom_to_fit(cx);
        }
        self.reline_for_zoom(cx);
        if self.geometry_dirty || self.frame_dirty {
            self.submit(window);
        }
        let want = match self.tool {
            _ if !self.canvas_hovered => None,
            Tool::Select => None,
            Tool::Centermark => Some(crate::cursor::AppCursor::CrosshairBox),
            _ => Some(crate::cursor::AppCursor::Crosshair),
        };
        crate::cursor::CursorSync::sync(self, want, window, cx, |v| &mut v.cursor_sync);
        let entity = cx.entity();
        let image = self.image.clone();
        let slices = self.slices(cx);
        let status = self.render_status(cx);
        // The note edited in place hides its sheet text while its editor is open.
        let editing = match &self.panel {
            Some(Panel::Note { edit, .. }) => *edit,
            _ => None,
        };
        let cell = match &self.panel {
            Some(Panel::Cell { table, row, col, .. }) if self.current_sheet().table(*table).is_some_and(|t| matches!(t.kind, TableKind::General { .. })) => Some((*table, *row, *col)),
            _ => None,
        };
        let field = match &self.panel {
            Some(Panel::Note { field: Some(k), .. }) => Some(k.clone()),
            _ => None,
        };
        if editing != self.inplace_hidden || cell != self.inplace_cell || field != self.inplace_field {
            self.inplace_hidden = editing;
            self.inplace_cell = cell;
            self.inplace_field = field;
            self.refresh(cx);
        }
        // The closed panel's sheet chips are drawn on the canvas under the
        // dialogs, which cover them (qa5 D16; live).
        let sheet_bar = self.sheets_open.then(|| self.render_sheet_bar(cx));
        let sheet_chips = (!self.sheets_open).then(|| self.render_sheet_tabs(cx));
        // The panel (the Note ✓ ✕ panel above a note typed in place, …) as a
        // cached layer: a keystroke or caret blink in the note re-renders
        // the editor, not the panel. It reads the note's text and caret, so
        // it follows the note's field.
        let editing_text = match &self.panel {
            Some(Panel::Note { input, .. } | Panel::Cell { input, .. }) => Some(input.clone()),
            _ => None,
        };
        crate::cached_slice::Slice::follow(&slices.panel, editing_text.as_ref(), cx);
        let panel = slices.panel.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full());
        let ground = rgb(self.model_bg.unwrap_or(crate::theme::view().sheet_surround.hex()));
        let (margin, shot) = self.image_cam.map_or(([0.0; 4], self.size_px()), |c| (c.margin, c.size));
        let canvas_el = div()
            .id("drawing-canvas")
            .flex_1()
            .min_h_0()
            .relative()
            // The cards' shadows reach past the view.
            .when(!noshape_ui::floating(), |d| d.overflow_hidden())
            // Live (dom/cursors.txt): no tool `auto`; the tools Onshape's
            // DrawingCrosshair-01.cur, Centermark DrawingCrosshairBox3-01.cur.
            .on_hover(cx.listener(|this, h: &bool, _, cx| {
                this.canvas_hovered = *h;
                cx.notify();
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let room = crate::picture_area::picture_room(window, bounds, Edges::all(true), cx);
                        if room != Edges::default() {
                            window.reach_over(bounds.extend(room));
                        }
                        let (view, past) = crate::picture_area::view_in(bounds, room);
                        let placed = entity.update(cx, |this, cx| {
                            this.page = bounds.size;
                            if this.bounds != view {
                                this.resize_canvas(view, cx);
                            }
                            if this.room != past {
                                this.room = past;
                                this.redraw(cx);
                            }
                            this.image_cam.and_then(|c| c.placed(this.center, this.zoom, this.size_px()))
                        });
                        (view, view.extend(past), placed)
                    },
                    // The ground, and on it the last frame: until the one for a new zoom or pan comes back, scaled and
                    // moved to it (a wheel notch shows at once, feel coverage 11-20 D3), never stretched to a new size.
                    move |_, (view, area, placed), window, _| {
                        let paint = |window: &mut Window| {
                            window.paint_quad(fill(area, ground));
                            let Some(image) = image else { return };
                            let place = picture_place(window.pixel_snap_bounds(view), placed, margin, shot);
                            let _ = window.paint_image(place, place, Corners::default(), image, 0, false);
                        };
                        if noshape_ui::floating() { window.paint_behind_over(area, paint) } else { paint(window) }
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(self.sheets_toggle(cx))
            .children(sheet_chips)
            .child(status)
            .children(on_paper(|| self.render_note_inplace(cx)))
            .children(on_paper(|| self.render_field_tip()))
            .children(self.render_sketch_dim_box(cx))
            .children(on_paper(|| self.render_cell_inplace(cx)))
            .children(on_paper(|| self.render_rotate_label()))
            .children(on_paper(|| self.render_select_box()))
            .children(on_paper(|| self.render_rotate_guide()))
            .children(self.render_cell_panel(cx))
            .child(panel)
            .children(self.render_view_props(cx))
            .children(on_paper(|| self.render_zoom_window()))
            .children(self.render_shortcut_toolbar(cx))
            .children(self.render_measure(cx))
            .child(self.render_measure_button(cx))
            .children(self.render_sheet_props(cx))
            .children(self.render_drawing_props(cx))
            .children(self.render_regenerating())
            .children(veil)
            .children(self.render_toast(cx))
            .children(self.shortcut_sheet.as_ref().map(|(s, _)| s.clone()))
            .children(self.render_section_dlg(cx))
            .children(self.render_aligned_dlg(cx))
            .children(self.render_break_dlg(cx))
            .children(self.render_aux_dlg(cx))
            .children(self.render_aux_edit(cx))
            .children(self.render_detail_dlg(cx))
            .children(self.render_crop_dlg(cx))
            .children(self.render_revision_dlg(cx))
            .children(self.render_weld_dlg(cx))
            .children(self.render_edge_condition_dlg(cx))
            .children(self.render_callout_dlg(cx))
            .children(self.render_stack_dlg(cx))
            .children(self.render_table_dlg(cx))
            .children(self.render_hole_table_dlg(cx))
            .children(self.render_change_config(cx))
            .children(self.render_custom_dlg(cx))
            .children(self.render_move_sheet(cx))
            .children(self.render_table_props(cx))
            .children(self.render_linestyle(cx))
            .children(self.render_hide_edges(cx))
            .children(self.render_section_edit(cx))
            .children(self.render_replicate_dlg(cx))
            .children(self.render_palette(window, cx))
            .children(on_paper(|| self.render_dim_launcher(window, cx)))
            .children(self.render_datum_dlg(cx))
            .children(self.render_table_tool(cx))
            .children(self.render_gdt_dlg(cx))
            .children(self.render_stack_banner(cx))
            .children(self.render_view_sketches(cx))
            .children(self.render_hide_parts(cx))
            .children(self.render_centermark_dlg(cx))
            .children(self.render_painter(cx))
            .children(self.render_inspection_dlg(cx))
            .children(self.render_hatch_dlg(cx))
            .children(on_paper(|| self.render_sketch_glyphs(window, cx)))
            .children(self.render_right_panel(window, cx))
            .child(self.render_panel_strip(cx))
            .children(self.render_insert_view_panel(cx))
            .children(self.render_insert_chooser(cx))
            .children(self.render_ref_manager(cx))
            .children(self.render_color_dialog(cx))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::on_mouse_up))
            // A drag's release where the canvas isn't hovered still ends it: off the canvas, or right after a key
            // (Esc mid-drag: GPUI counts the pointer as not hovering until it moves again).
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, e: &MouseUpEvent, window, cx| {
                if !matches!(this.drag, Drag::None | Drag::Pending { .. }) {
                    this.on_mouse_up(e, window, cx);
                }
            }))
            .on_scroll_wheel(cx.listener(Self::on_scroll))
            .on_pinch(cx.listener(Self::on_pinch));
        v_flex()
            .size_full()
            .relative()
            .bg(noshape_ui::ground_fill(noshape_ui::role::surface_app()))
            .key_context("Drawing")
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, cx| {
                if this.sheets_ref_menu_at.is_some() {
                    cx.notify();
                }
            }))
            // Esc closes the dialog whose field had the focus: the canvas
            // takes it back, so shortcuts (d, n, …) work at once (qa5 D5).
            .on_action(cx.listener(|this, _: &Cancel, window, cx| {
                this.cancel(cx);
                window.focus(&this.focus, cx);
            }))
            .on_action(cx.listener(|this, _: &DeleteSelection, _, cx| this.delete_selection(cx)))
            // Ctrl+Z with a cell's format panel open changes nothing: its Bold stays (live cell139-bold-undo s9).
            .on_action(cx.listener(|this, _: &Undo, _, cx| {
                if this.cell_panel_sel().is_none() {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                if !this.copy_cells(cx) && !this.copy_labels(cx) {
                    this.copy_views(None, cx);
                    this.copy_armed = !this.selection.is_empty();
                }
            }))
            .on_action(cx.listener(|this, _: &ZoomWindow, _, cx| this.start_zoom_window(cx)))
            .on_action(cx.listener(|this, _: &ShortcutToolbar, _, cx| this.toggle_shortcut_toolbar(cx)))
            .on_action(cx.listener(|this, _: &MeasureTool, _, cx| this.toggle_measure(cx)))
            .on_action(cx.listener(|this, _: &RenameSelected, window, cx| this.rename_selected(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleShortcutHelp, window, cx| this.toggle_shortcut_sheet(window, cx)))
            .on_action(cx.listener(|this, _: &Paste, _, cx| {
                // Spreadsheet cells paste as a new table; copied views as views.
                if !this.start_paste_table(cx) {
                    this.paste_views(cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ZoomToFit, _, cx| this.zoom_to_fit(cx)))
            // Live (navigation/50-55): Shift+Z / Z zoom ×2 / ×½ about the view
            // centre; Ctrl+Shift+arrows and Shift+arrows move the sheet 10 % of
            // the canvas width toward the arrow; plain arrows do nothing in drawings.
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
                let s = this.size_px();
                this.zoom_by(2.0, [s[0] / 2.0, s[1] / 2.0], cx)
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
                let s = this.size_px();
                this.zoom_by(0.5, [s[0] / 2.0, s[1] / 2.0], cx)
            }))
            .on_action(cx.listener(|this, _: &PanLeft, _, cx| this.pan_step(-1.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &PanRight, _, cx| this.pan_step(1.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &PanUp, _, cx| this.pan_step(0.0, -1.0, cx)))
            .on_action(cx.listener(|this, _: &PanDown, _, cx| this.pan_step(0.0, 1.0, cx)))
            // Shift+arrows (Coarse rotate in 3D) move the sheet the same in a drawing (live2 shortcuts-1118).
            .on_action(cx.listener(|this, _: &RotateLeft90, _, cx| this.pan_step(-1.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateRight90, _, cx| this.pan_step(1.0, 0.0, cx)))
            .on_action(cx.listener(|this, _: &RotateUp90, _, cx| this.pan_step(0.0, -1.0, cx)))
            .on_action(cx.listener(|this, _: &RotateDown90, _, cx| this.pan_step(0.0, 1.0, cx)))
            .on_action(cx.listener(|this, _: &ClearSelection, _, cx| this.clear_selection_key(cx)))
            .on_action(cx.listener(|this, _: &DrawingUpdate, _, cx| if !this.view_only(cx) { this.update_drawing(cx) }))
            // Onshape drawing letters that collide with Part Studio bindings.
            .on_action(cx.listener(|this, _: &ViewNormal, _, cx| this.set_tool(Tool::Note, cx)))
            .on_action(cx.listener(|this, _: &TogglePlanes, _, cx| this.set_tool(Tool::Projected { parent: None }, cx)))
            .on_key_down(cx.listener(Self::on_key))
            .child(slices.toolbar.clone().cached(noshape_ui::toolbar_slot(StyleRefinement::default())))
            .child({
                // The open Sheets panel lies over the canvas (live2 shortcuts-1118: Ctrl+S leaves the sheet where it
                // is); the closed one's sheet chips are on the canvas.
                let canvas_el = canvas_el.h_full().min_w_0().when(!noshape_ui::floating(), |d| d.border_t_1().border_color(noshape_ui::role::border_subtle()));
                let resize = |e: &DragMoveEvent<crate::ui::RightSplitDrag>, window: &mut Window, cx: &mut App| {
                    crate::ui::drag_right_panel(e, crate::ui::RightPane::Drawing, noshape_ui::pane_margin(), None, window, cx);
                };
                gpui_kit::component::h_flex().flex_1().min_h_0().relative().on_drag_move(resize).children(noshape_ui::corner_shade().map(|d| noshape_ui::beside_panel(d, self.right_panel_width()))).child(canvas_el).children(sheet_bar)
            })
            .children(self.render_tool_help())
            .into_any_element()
    }
}

/// [`DrawingEditor::cut_line_looks`]: the picks lit tan, the grips (sheet mm, colour) and the tan ink over the arrows
/// and letters.
pub(crate) struct CutLineLooks {
    pub lit: Vec<u32>,
    pub grips: Vec<([f64; 2], [u8; 4])>,
    pub ink: noshape_render::MeshData,
    /// A hovered or selected section view's line in its parent, drawn light blue with `blue` over its arrows and letters.
    pub related: Vec<u32>,
    pub blue: noshape_render::MeshData,
    /// A selected line the pointer isn't on, drawn orange with `chosen_ink` over its arrows and letters.
    pub chosen: Vec<u32>,
    pub chosen_ink: noshape_render::MeshData,
}

#[derive(Clone, Copy, PartialEq)]
enum CutLook {
    Hovered,
    Selected,
    Related,
    Grips,
}

/// Where a frame's picture goes for a canvas at `view`: its sheet `placed` in the canvas (as large as the canvas when
/// None), and round that its `margin` (left, top, right, bottom in canvas px), as much larger as the sheet is.
fn picture_place(view: Bounds<Pixels>, placed: Option<[f64; 4]>, margin: [f64; 4], size: [f64; 2]) -> Bounds<Pixels> {
    let [x, y, w, h] = placed.unwrap_or([0.0, 0.0, f64::from(f32::from(view.size.width)), f64::from(f32::from(view.size.height))]);
    let (kx, ky) = (w / size[0].max(1.0), h / size[1].max(1.0));
    let [left, top, right, bottom] = [margin[0] * kx, margin[1] * ky, margin[2] * kx, margin[3] * ky];
    let at = |v: f64| px(v as f32);
    Bounds::new(view.origin + point(at(x - left), at(y - top)), gpui_kit::size(at(w + left + right), at(h + top + bottom)))
}

/// The camera a frame was rendered for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FrameCam {
    center: [f64; 2],
    zoom: f64,
    size: [f64; 2],
    /// How far its picture goes on past the canvas (left, top, right, bottom in canvas px).
    margin: [f64; 4],
}

impl FrameCam {
    /// Where this frame's image goes (left, top, width, height in canvas px) to show the sheet at camera `center` /
    /// `zoom`, `size` large; None when it already does.
    fn placed(&self, center: [f64; 2], zoom: f64, size: [f64; 2]) -> Option<[f64; 4]> {
        if (self.size == size && self.center == center && self.zoom == zoom) || self.zoom <= 0.0 {
            return None;
        }
        let k = zoom / self.zoom;
        let [w, h] = self.size.map(|v| v * k);
        let left = (size[0] - w) / 2.0 + (self.center[0] - center[0]) * zoom;
        let top = (size[1] - h) / 2.0 + (center[1] - self.center[1]) * zoom;
        Some([left, top, w, h])
    }
}

#[cfg(test)]
mod frame_cam_tests {
    use super::{FrameCam, picture_place};
    use gpui_kit::{Bounds, point, px, size};

    /// The last frame, moved to a new camera, puts every sheet point where the new camera draws it.
    #[test]
    fn a_frame_moved_to_a_new_camera_keeps_the_sheet_under_the_pointer() {
        let old = FrameCam { center: [100.0, 80.0], zoom: 2.0, size: [800.0, 600.0], margin: [0.0; 4] };
        let local = |s: [f64; 2], c: [f64; 2], z: f64, p: [f64; 2]| [(p[0] - c[0]) * z + s[0] / 2.0, (c[1] - p[1]) * z + s[1] / 2.0];
        for (center, zoom, size) in [([112.0, 70.0], 2.12, old.size), (old.center, old.zoom, [500.0, 600.0]), ([112.0, 70.0], 1.25, [500.0, 720.0])] {
            let [left, top, w, h] = old.placed(center, zoom, size).expect("moved");
            assert!((w / h - 800.0 / 600.0).abs() < 1e-9, "never stretched: {w} x {h} at {size:?}");
            for p in [[100.0, 80.0], [0.0, 0.0], [250.0, 190.0]] {
                let (was, now) = (local(old.size, old.center, old.zoom, p), local(size, center, zoom, p));
                let shown = [left + was[0] * w / 800.0, top + was[1] * h / 600.0];
                assert!((shown[0] - now[0]).abs() < 1e-9 && (shown[1] - now[1]).abs() < 1e-9, "{p:?} at {size:?}: {shown:?} vs {now:?}");
            }
        }
        assert_eq!(old.placed(old.center, old.zoom, old.size), None, "its own camera");
    }

    /// The picture's margin lies round the canvas, and grows with a sheet shown larger until its own frame is back.
    #[test]
    fn a_frames_margin_lies_round_the_canvas() {
        let at = |x, y, w, h| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let (view, margin, shot) = (at(300., 90., 800., 600.), [300.0, 50.0, 10.0, 40.0], [800.0, 600.0]);
        assert_eq!(picture_place(view, None, margin, shot), at(0., 40., 1110., 690.));
        assert_eq!(picture_place(view, Some([-400.0, -300.0, 1600.0, 1200.0]), margin, shot), at(-700., -310., 2220., 1380.));
        assert_eq!(picture_place(view, None, [0.0; 4], shot), view, "Classic");
    }
}

#[cfg(test)]
mod view_frame_tests {
    use noshape_scene::drawing_tools::view_frame_box;

    /// Live drwm-7 (block-drawing at 4.3 px/mm): Top 172 x 129 px framed 190 x 148, Front 172 x 42 framed 190 x 76,
    /// Isometric 212 x 158 framed 236 x 181; drw-hover-1122: Front at 2:1, 343 x 86 px framed 19-19.5 px out.
    #[test]
    fn a_view_frame_stands_out_by_its_size_and_a_thin_view_gets_the_least_height() {
        let px = |mm: f64| mm * 4.3;
        let mm = |px: f64| px / 4.3;
        let (a, c) = view_frame_box([0.0, 0.0], [40.0, 30.0]);
        assert!((px(c[0] - a[0]) - 190.0).abs() < 2.0 && (px(c[1] - a[1]) - 148.0).abs() < 2.0, "Top: {a:?} {c:?}");
        let (a, c) = view_frame_box([0.0, 0.0], [mm(212.0), mm(158.0)]);
        assert!((px(c[0] - a[0]) - 236.0).abs() < 2.0 && (px(c[1] - a[1]) - 181.0).abs() < 2.0, "Isometric: {a:?} {c:?}");
        let (a, _) = view_frame_box([0.0, 0.0], [mm(343.0), mm(86.0)]);
        assert!((-px(a[0]) - 19.25).abs() < 1.0 && (-px(a[1]) - 19.25).abs() < 1.0, "Front at 2:1: {a:?}");
        let (a, c) = view_frame_box([0.0, 0.0], [40.0, 10.0]);
        assert!((px(c[1] - a[1]) - 76.0).abs() < 1.0, "Front: {} px tall", px(c[1] - a[1]));
        assert!(((a[1] + c[1]) / 2.0 - 5.0).abs() < 1e-9, "Front: its geometry centred");
    }
}

/// The box a hovered or selected annotation's text is drawn on: the glyphs with 0.4 h above and below and 0.5 h at each
/// end (live drw-hover-1122: a 24 px box on 13 px "1.575", 59 x 24 px on 45 x 12 px "NOTE"); the pick box
/// (font::text_box) pads them 0.15 h with 0.3 h more below.
pub(crate) fn hover_box(t: &noshape_model::drawing::sheet::Text2) -> [[f64; 2]; 4] {
    let b = noshape_model::drawing::font::text_box(t);
    let unit = |p: [f64; 2], q: [f64; 2]| {
        let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-12);
        [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
    };
    let (u, v, h) = (unit(b[0], b[1]), unit(b[0], b[3]), t.height);
    let at = |p: [f64; 2], du: f64, dv: f64| [p[0] + (u[0] * du + v[0] * dv) * h, p[1] + (u[1] * du + v[1] * dv) * h];
    [at(b[0], -0.35, 0.05), at(b[1], 0.35, 0.05), at(b[2], 0.35, 0.25), at(b[3], -0.35, 0.25)]
}
