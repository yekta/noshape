//! Onshape assembly behaviours (child module of `assembly_view`): the
//! instance / mate / mate connector context menus in Onshape's order,
//! hide / show / isolate / make transparent on hovered or selected
//! instances, Unfix all, copy / paste of instances, inline rename (Shift+N),
//! the instance list filter with colon commands, mate Reset and Apply limit
//! position, and the S shortcut toolbar.

use super::*;
use gpui_kit::component::input::InputEvent;
use crate::os_menu::{OsMenu, OsMenuItem};
use noshape_model::assembly::ops::{FilterCommand, InstanceClipboard, ListFilter, RowInfo, RowKind};
use std::rc::Rc;

pub type MenuAct = Rc<dyn Fn(&mut AssemblyView, &mut Window, &mut Context<AssemblyView>)>;

/// One context menu entry (built from the view state when the menu opens).
#[derive(Clone)]
pub enum MenuEntry {
    Item { label: String, icon: Option<&'static str>, disabled: bool, act: MenuAct },
    Sub { label: String, children: Vec<MenuEntry> },
    Sep,
}

pub(super) fn item(label: impl Into<String>, act: impl Fn(&mut AssemblyView, &mut Window, &mut Context<AssemblyView>) + 'static) -> MenuEntry {
    MenuEntry::Item { label: label.into(), icon: None, disabled: false, act: Rc::new(act) }
}

fn icon_item(label: impl Into<String>, icon: &'static str, act: impl Fn(&mut AssemblyView, &mut Window, &mut Context<AssemblyView>) + 'static) -> MenuEntry {
    MenuEntry::Item { label: label.into(), icon: Some(icon), disabled: false, act: Rc::new(act) }
}

/// The entries whose label is one of `labels` ("Switch to …" keeps every label with that start), and the separators.
fn only(entries: Vec<MenuEntry>, labels: &[&str]) -> Vec<MenuEntry> {
    let hide = |key: &str| crate::i18n::template(key, &[("label", "instances")]);
    let (others, all) = (hide("Hide other __label__"), hide("Hide all __label__"));
    let kept = |label: &str| {
        labels.iter().any(|l| match *l {
            "Hide other instances" => label == others,
            "Hide all instances" => label == all,
            l => l.strip_suffix(" …").map_or(label == l, |start| label.starts_with(start)),
        })
    };
    entries.into_iter().filter(|e| matches!(e, MenuEntry::Sep) || matches!(e, MenuEntry::Item { label, .. } if kept(label))).collect()
}

/// Fill a popup menu with entries; separators at the ends or doubled are dropped.
/// Onshape's right-click menu ([`OsMenu`]: 12 px, 22 px rows).
pub fn fill_menu(mut m: OsMenu, entries: Vec<MenuEntry>, view: Entity<AssemblyView>, window: &mut Window, cx: &mut Context<OsMenu>) -> OsMenu {
    let mut cleaned: Vec<MenuEntry> = Vec::new();
    for e in entries {
        if matches!(e, MenuEntry::Sep) && cleaned.last().is_none_or(|l| matches!(l, MenuEntry::Sep)) {
            continue;
        }
        cleaned.push(e);
    }
    while cleaned.last().is_some_and(|l| matches!(l, MenuEntry::Sep)) {
        cleaned.pop();
    }
    for e in cleaned {
        match e {
            MenuEntry::Sep => m = m.separator(),
            MenuEntry::Item { label, icon, disabled, act } => {
                let v = view.clone();
                let handler: crate::os_ui::ClickHandler = Rc::new(move |_, window, cx| {
                    let act = act.clone();
                    v.update(cx, |this, cx| {
                        this.ui.ctx_menu = None;
                        this.ui.panel_focus = false;
                        act(this, window, cx);
                        cx.notify();
                    })
                });
                let mut it = OsMenuItem::Item { label: label.into(), icon: None, checked: false, disabled, handler: Some(handler), keys: Vec::new(), user: false, note: None, badge: None };
                if let Some(i) = icon {
                    it = it.icon_name(i);
                }
                m = m.item(it);
            }
            MenuEntry::Sub { label, children } => {
                let v = view.clone();
                m = m.submenu(label, window, cx, move |sm, window, cx| fill_menu(sm, children.clone(), v.clone(), window, cx));
            }
        }
    }
    // Escape in a menu closes the dialog open beside it too (live hm1231-asm-stdupd2, hm0101-asm-mateesc,
    // hm0101-asm-patmenu).
    m.after_escape(move |window, cx| {
        view.update(cx, |this, cx| {
            if this.ui.std.editing.is_some() {
                this.std_edit_cancel(cx);
            } else if this.placing.is_some() || this.insert_open {
                this.cancel_insert(window, cx);
            } else if this.mate.is_some() {
                this.close_mate(window, cx);
            } else if this.mc.is_some() || this.pattern.is_some() || this.relation.is_some() || this.ui.group.is_some() {
                this.on_cancel(&crate::actions::Cancel, window, cx);
            }
        })
    })
}

/// Instance row being dragged in the list; `offset` the pointer's in the row.
#[derive(Clone)]
pub struct InstanceDrag {
    pub id: InstanceId,
    pub label: SharedString,
    pub offset: Point<Pixels>,
}


impl Render for InstanceDrag {
    /// Live2 (as6-drag-hover.png): a dark-blue pill with the name in white bold, right of the pointer and 5 px below it
    /// (asm-feel3-1118).
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().pl(self.offset.x + noshape_ui::spaced(30.)).pt(self.offset.y + noshape_ui::pill_below(5.)).child(
            div().px(noshape_ui::spaced(12.)).h(noshape_ui::sm(24.)).flex().items_center().rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::on_accent(noshape_ui::role::surface_panel())).map(|d| noshape_ui::drag_pill(d, false)).child(crate::ui::user_text(self.label.clone())),
        )
    }
}

/// A dragged instance row starts its drag past 7 px (live asm-feel3-1118: none at 4 or 6, a drag at 8).
pub const LIST_DRAG_PX: f32 = 7.;

/// The instance a row dragged by the row `top` lands before: `top` itself, or (`after`, the pointer below its middle)
/// the next one in the list order (None: the end).
pub fn list_drop_before(order: &[InstanceId], id: InstanceId, top: InstanceId, after: bool) -> Option<InstanceId> {
    if !after {
        return Some(top);
    }
    order.iter().skip_while(|i| **i != top).skip(1).find(|i| **i != id).copied()
}

/// The insertion line where a dragged row lands, in the gap above the row or (`after`) below it: 2 px, a ring at its
/// left end (live2 as6-drag-hover.png).
pub fn list_drop_line(after: bool) -> AnyElement {
    if noshape_ui::floating() {
        return noshape_ui::list_drop_line(after).into_any_element();
    }
    let ring = div().absolute().left(-noshape_ui::hairline()).top(noshape_ui::spaced(-3.)).size(noshape_ui::dot(8.)).rounded(noshape_ui::round()).border_1().border_color(noshape_ui::role::accent_fill()).bg(noshape_ui::role::surface_panel());
    let line = div().absolute().left_0().right_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill()).child(ring);
    if after { line.bottom(-noshape_ui::hairline()) } else { line.top(-noshape_ui::hairline()) }.into_any_element()
}

/// Mate feature row being dragged in the list (reorder).
#[derive(Clone)]
pub struct MateDrag {
    pub id: MateId,
    pub label: SharedString,
}

impl Render for MateDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().px(noshape_ui::room(7.)).py(noshape_ui::room(3.5)).rounded(noshape_ui::corner(5.25)).bg(noshape_ui::role::surface_raised()).border_1().border_color(noshape_ui::role::accent_fill()).text_size(noshape_ui::text_step(12.25)).text_color(noshape_ui::role::text_primary()).map(|d| noshape_ui::drag_pill(d, false)).child(crate::ui::user_text(self.label.clone()))
    }
}

/// A section plane (origin, normal, offset along it, flipped) and its
/// in-plane X axis (the rotate handles turn it about X and Y).
/// The Section view dialog's prompt while it has no plane (live part-studio/1024; the assembly's the same).
const SELECT_SECTION_PLANE: &str = "Select a plane, planar face, cylinder, cone, or mate connector.";

#[derive(Clone, Debug)]
pub struct AsmSectionPlane {
    pub origin: DVec3,
    pub normal: DVec3,
    pub offset: f64,
    pub flipped: bool,
    pub x: DVec3,
    /// Its number in the dialog ("Section plane 2"), kept while others are removed.
    pub number: usize,
}

impl AsmSectionPlane {
    pub fn new(origin: DVec3, normal: DVec3, x: DVec3) -> Self {
        let x = (x - normal * x.dot(normal)).try_normalize().unwrap_or_else(|| normal.any_orthonormal_vector());
        Self { origin, normal, offset: 0.0, flipped: false, x, number: 1 }
    }

    /// Clip plane (normal, d): geometry with dot(normal, p) > d is removed.
    pub fn clip(&self) -> (DVec3, f64) {
        let n = if self.flipped { -self.normal } else { self.normal };
        (n, n.dot(self.origin + self.normal * self.offset))
    }

    /// The manipulator's base (on the plane).
    pub fn base(&self) -> DVec3 {
        self.origin + self.normal * self.offset
    }

    /// The arrow's direction: the side cut away.
    pub fn dir(&self) -> DVec3 {
        if self.flipped { -self.normal } else { self.normal }
    }

    pub fn y(&self) -> DVec3 {
        self.normal.cross(self.x)
    }

    /// Live's chip suffix (behaviours "skb (10-24) assembly section"): the
    /// standard direction the arrow points along ("Top", "Back" when the
    /// Front plane is flipped, …), nothing once rotated off them.
    pub fn direction_name(&self) -> &'static str {
        let d = self.dir();
        let names = [(DVec3::Z, "Top"), (DVec3::NEG_Z, "Bottom"), (DVec3::NEG_Y, "Front"), (DVec3::Y, "Back"), (DVec3::X, "Right"), (DVec3::NEG_X, "Left")];
        names.iter().find(|(v, _)| d.dot(*v) > 1.0 - 1e-9).map(|(_, n)| *n).unwrap_or("")
    }
}

pub use crate::assembly_scene::SectionHandle;

/// Section view state (Onshape's Section view dialog, as in the Part Studio).
#[derive(Clone, Debug, Default)]
pub struct AsmSection {
    pub planes: Vec<AsmSectionPlane>,
    /// Include tab: only the listed instances are cut (Exclude: they aren't).
    pub include: bool,
    /// Instances in "Items to exclude/include".
    pub items: Vec<InstanceId>,
    /// The open dialog.
    pub dialog: Option<AsmSectionDialog>,
}

#[derive(Clone, Debug)]
pub struct AsmSectionDialog {
    /// The "Items" field takes picks (else "Section planes").
    pub items_active: bool,
    /// The plane the dialog edits (the manipulator's).
    pub active: usize,
    /// It was picked in this dialog: its chip is bold, its cap tan. Not in
    /// "Edit section view…" until a plane is picked (live dark-2437, 2403).
    pub chosen: bool,
    /// The section before the dialog opened (restored by Cancel).
    saved: Option<Box<AsmSection>>,
    /// The "Select default plane" popup and the plane it added.
    pub popup: Option<crate::section_dialog::PlanePopup>,
    pub popup_plane: Option<usize>,
    /// The Intersection tab (else Standard).
    pub intersection: bool,
    /// The Selection type select (made on the first render).
    pub select: Option<Entity<crate::os_select::OsSelect>>,
}

/// Most section planes the renderer cuts with.
const MAX_SECTION_PLANES: usize = 3;

/// A drag of a section handle: the plane as it was at the press, the
/// press's grab (arrow: parameter along it; ring: the start vector around
/// its axis; base: the point on the plane) and the dragged value (length
/// from the start / angle).
#[derive(Clone, Debug)]
pub struct SectionDrag {
    pub handle: SectionHandle,
    pub plane0: AsmSectionPlane,
    pub s0: f64,
    pub v0: DVec3,
    pub grab0: DVec3,
    pub value: f64,
    pub moved: bool,
    /// Base drag: what the base snapped to under the pointer.
    pub snap: Option<SectionSnap>,
}

/// A section base snap (live behaviours "skb (10-24) section base snap + move
/// to origin" (1)): the world point, the entity highlighted orange (a face
/// outlined, an edge or vertex) and a face's corner dots.
#[derive(Clone, Debug)]
pub struct SectionSnap {
    pub point: DVec3,
    pub path: noshape_model::assembly::eval::InstancePath,
    pub entity: Reference,
    pub dots: Vec<DVec3>,
}

/// Snap distances in pixels (live: an edge of the face under the pointer
/// from ≈30–35 px, a vertex from ≈22 px).
const SECTION_SNAP_EDGE_PX: f64 = 35.0;
/// Select other's reach off a part (live selother-ball-1119): an edge out to 8 px, a face out to 11 px.
const SELECT_OTHER_EDGE_PX: f64 = 8.0;
const SELECT_OTHER_FACE_PX: f64 = 11.0;
const SECTION_SNAP_VERTEX_PX: f64 = 22.0;

/// The value box after a section drag (live: Onshape's canvas number box,
/// focused and selected; Enter moves the plane from the drag's start).
pub struct SectionValue {
    pub handle: SectionHandle,
    pub plane0: AsmSectionPlane,
    pub input: Entity<crate::quantity_field::QuantityInput>,
    _sub: Subscription,
}

/// Row being renamed inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameRow {
    Instance(InstanceId),
    Feature(MateId),
}

/// Add selection to folder…'s "Folder name" dialog: the members and the name.
pub struct FolderNameDialog {
    instances: Vec<InstanceId>,
    features: Vec<MateId>,
    pub input: Entity<InputState>,
    _sub: Subscription,
}

/// An instance-list row that lights its geometry in the graphics area while hovered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListRow {
    Instance(InstanceId),
    Mate(MateId),
}

/// A dialog's changes its ✕ / Esc took back, for the bubble's Restore.
#[derive(Clone)]
pub struct CancelledEdit {
    pub message: &'static str,
    /// The undo step Restore makes.
    pub step: &'static str,
    /// The assembly with the changes.
    pub assembly: Assembly,
}

/// What an Esc in the Insert dialog took back, for that dialog's Redo.
#[derive(Clone)]
pub struct DroppedInsert {
    pub ids: Vec<InstanceId>,
    /// The assembly with the parts where their row inserted them, and without them.
    pub before: Assembly,
    pub after: Assembly,
}

/// The instance-list row whose right-click menu is open: it stays filled, and what it lights stays lit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MenuRow {
    Origin,
    Root,
    /// An instance by its path, the top instance first.
    Instance(Vec<InstanceId>),
    /// A mate, a mate connector or a pattern.
    Mate(MateId),
    Folder(MateId),
    Exploded(usize),
    ExplodeStep(usize, usize, Vec<InstanceId>),
}

/// What was hidden before and after a step.
type HideStep = (Visibility, Visibility);

/// View state of the behaviours in this module.
#[derive(Default)]
pub struct AsmUi {
    /// A dialog or panel covers the viewport's top left (last render):
    /// zoom to fit centres the model in the rest (as the Part Studio).
    pub left_open: bool,
    /// Instance list filter box and its parsed value.
    pub filter_input: Option<Entity<InputState>>,
    pub filter: ListFilter,
    pub filter_sub: Option<Subscription>,
    /// The ≡ "Show search results as list" toggle (off: matches in their tree).
    pub filter_flat: bool,
    /// The filter box has focus (its help popover shows while it is empty).
    pub filter_focused: bool,
    /// Instance row under the cursor in the list (highlighted in the viewport).
    pub list_hover: Option<InstanceId>,
    pub menu_row: Option<MenuRow>,
    /// The view stays dark for `menu_row`: its menu was opened beside another open one.
    pub menu_row_dark: bool,
    /// The instance or mate row under the pointer, and the row light still to come with its timer.
    pub list_pointer: Option<ListRow>,
    pub list_light_next: Option<(ListRow, Task<()>)>,
    /// The instance row a dragged row would land above (its insertion line).
    /// The row a dragged instance would land by, and whether below it (the pointer past the row's middle).
    pub list_drop: Option<(InstanceId, bool)>,
    /// The instances of the explode step row under the pointer (outlined orange, live2 asm-views.json activate).
    pub step_hover: Vec<InstanceId>,
    /// Last clicked instance row: the anchor of Shift+click ranges.
    pub list_anchor: Option<InstanceId>,
    /// Pattern rows a Shift+click range ran over (selected with the
    /// instances; live: "Linear pattern 1" is in the range).
    pub range_patterns: Vec<MateId>,
    /// Mates Ctrl+clicked into the selection beside `selected_mate` (live
    /// 1723: two selected mates have a menu of their own).
    pub more_mates: Vec<MateId>,
    /// The face a graphics context menu was opened on (its Section view…
    /// cuts parallel to it).
    pub menu_face: Option<AsmPickTarget>,
    /// The graphics menu opened on the selected instance's triad or face:
    /// it starts with Move to origin (live ~14029; ASM-TRIAD-MENU).
    pub menu_handle: Option<ManipHandle>,
    /// The mate dialog's connectors box holds the page focus (live's DOM
    /// focus): from its opening until a click in the graphics area.
    pub mate_field_focus: bool,
    /// The occurrence a mate dialog's pick was undone on, and the pointer then: it gives no connector inference
    /// (and no pick) until the pointer leaves it (live 2023).
    pub mate_spent: Option<(usize, glam::DVec2)>,
    /// Where the pointer was when an instance was placed with Insert's dialog open: nothing lights under it there until
    /// the pointer moves (live2 asm-dialogs-1119 ins-flow).
    pub placed_at: Option<glam::DVec2>,
    /// The drawn inference marks and their key (the viewport resends only a new one).
    pub inference_marks: Option<(Vec<u64>, std::sync::Arc<crate::scene_builder::InferenceMarks>)>,
    /// The manipulator last drawn: one drawn, moved or taken away makes the viewport read its pick again.
    pub manip_drawn: Option<noshape_model::assembly::solver::Frame>,
    /// The screen-size geometry last given to the viewport (a test's crop draws it).
    #[cfg(test)]
    pub camera_geometry: Vec<std::sync::Arc<dyn noshape_render::camera_geometry::CameraGeometry>>,
    /// Make transparent (Shift+T): instances drawn transparent.
    pub transparent: Option<noshape_model::assembly::OccurrenceSet>,
    /// S shortcut toolbar position (viewport-local).
    pub mini_toolbar: Option<DVec2>,
    /// Graphics area context menu.
    pub ctx_menu: Option<(Point<Pixels>, Entity<OsMenu>, Subscription)>,
    /// Inline rename (Shift+N / Rename).
    pub rename: Option<(RenameRow, Entity<InputState>, Subscription)>,
    /// Instance list scrolling (selection in the graphics scrolls to the row).
    /// The instance list's rows (virtual: only those on screen are built).
    pub list_state: Option<gpui_kit::ListState>,
    pub scroll_to_selection: bool,
    /// Mates expanded in the list (their implicit mate connectors shown).
    pub expanded_mates: HashSet<MateId>,
    /// Insert dialog: Sketches filter toggle (off by default, live).
    pub insert_sketches: bool,
    /// Insert dialog: Composite parts filter toggle (off by default, live 320).
    pub insert_composites: bool,
    /// The user's toolbar (Customize toolbar…) and the open customize mode.
    pub tb_prefs: super::toolbar::AsmToolbarPrefs,
    pub tb_custom: Option<crate::toolbar_customize::Customize>,
    /// The open Dynamic suppression dialog (instance, "Unsuppressed if").
    pub dynamic_suppression: Option<(super::props::DynTarget, Entity<InputState>, Subscription)>,
    /// The expression the panel's first Enter applied (committed when it closes).
    pub dyn_applied: Option<Option<String>>,
    /// Show instance list properties (state pills after the names).
    pub list_properties: bool,
    /// The instance list collapsed with the toggle at the viewport's left edge.
    pub list_collapsed: bool,
    /// Reference manager dialog (Change to version…, Update all references).
    pub ref_manager: Option<super::props::RefManager>,
    /// "Origin of new Part Studio" dialog: what its field holds.
    pub ps_in_context: Option<PsOrigin>,
    /// Tool search (Alt+C): input, query, selected row.
    pub tool_search: Option<(Entity<InputState>, Subscription)>,
    pub tool_query: String,
    pub tool_sel: usize,
    pub tool_no_highlight: bool,
    /// Named positions: the row being edited (yellow banner), the applied
    /// row (blue), the Driving mate selector, the typed cell, the toast.
    pub np_editing: Option<usize>,
    pub np_applied: Option<usize>,
    pub np_driver: Option<super::positions::NpDriver>,
    pub np_cell: Option<super::positions::NpCell>,
    pub np_selected: Option<super::positions::NpSelected>,
    pub np_toast: Option<String>,
    /// The toast is the blue info bubble, not the green one.
    pub np_toast_info: bool,
    pub np_count: usize,
    /// The Shift+/ Keyboard shortcuts sheet (app-core's, shared by the studios).
    pub shortcut_sheet: Option<(Entity<crate::shortcut_sheet::ShortcutSheet>, Subscription)>,
    /// Insert dialog: search box, source (0 current document, 1 other
    /// documents) and element tab (0 Part Studios, 1 Assemblies).
    pub insert_search: Option<Entity<InputState>>,
    /// The Insert dialog's search box has the keyboard.
    pub insert_search_focused: bool,
    pub insert_search_sub: Option<Subscription>,
    /// The search box's text, kept here so the cached catalog tree doesn't
    /// read the box (which would re-render it on every caret blink).
    pub insert_query: String,
    /// Insert › Other documents (live 71): the "Search or paste URL" box, the
    /// open category (0 Owned by me … 4 Public) and the scanned documents.
    pub insert_url: Option<Entity<InputState>>,
    /// Its placeholder ('Search or paste URL' / 'Search in "<category>"').
    pub insert_url_ph: SharedString,
    pub insert_url_sub: Option<Subscription>,
    pub insert_other_cat: Option<usize>,
    /// Owned by me: the folder being browsed (None = the top level).
    pub insert_other_dir: Option<std::path::PathBuf>,
    pub insert_other_docs: Option<Vec<crate::library::DocEntry>>,
    pub insert_other_query: Option<String>,
    /// Latest version name of each listed document.
    pub insert_other_versions: HashMap<std::path::PathBuf, String>,
    /// The opened document (kept when the dialog closes: Onshape reopens
    /// the last document and version).
    pub insert_other_doc: Option<super::panels::OtherDoc>,
    /// Its sorts and last location as remembered (loaded on first use; live insert-sort-1118 keeps them across a
    /// reload), the sort menu open (0 Folders, 1 Documents, 2 the current document's list) with its button's
    /// bounds, and the sections collapsed.
    pub insert_memory: Option<noshape_ops::prefs::InsertMemory>,
    pub insert_sort_menu: Option<usize>,
    pub insert_sort_anchor: [std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>; 3],
    pub insert_sections_closed: [bool; 2],
    /// Dragging a fixed instance (live 562): the cursor position for the fix
    /// glyph and the `no-drop` cursor; nothing moves, no message.
    pub fixed_drag: Option<DVec2>,
    /// The ground glyph that drag shows, where it started on the face under the pointer (live asm/drag-feel-1122).
    pub ground: Option<noshape_model::assembly::solver::Frame>,
    /// The mate dialog's Animate preview ended (handled in render, which
    /// has the window to re-evaluate).
    pub preview_done: bool,
    pub insert_source: u8,
    /// Flat patterns filter (the Replace picker's, live 840, and Insert's, live2 asm-dialogs-1119).
    pub insert_flat: bool,
    /// Re-evaluate at the next render (a change with no Window at hand,
    /// e.g. the Replace instance preview).
    pub eval_requested: bool,
    /// The matches an open part pattern / Replicate dialog's preview was last evaluated with: a result that matches
    /// others evaluates once more.
    pub preview_targets: Option<Vec<(u32, MateConnectorRef, Option<Placement>)>>,
    pub insert_tab: u8,
    /// Part Studios tab type filters (Onshape's filter icons): show parts,
    /// show surfaces (both off: everything).
    pub insert_filter: (bool, bool),
    /// Instances inserted since the Insert dialog opened ("Inserted: N";
    /// undone ones drop out) and the Part Studios collapsed in its tree.
    pub insert_inserted: Vec<InstanceId>,
    /// What was picked in the Insert dialog since the last click in the view, where it was inserted: the next click
    /// places all of it (live hm1227-asm-insert-rows-again3 and -again4).
    pub insert_picked: Vec<(InstanceId, Placement)>,
    /// A click in the view has placed something since the Insert dialog opened.
    pub insert_clicked: bool,
    /// The instances whose box centre follows the pointer: the last picked of `insert_picked`.
    pub place_anchor: Vec<InstanceId>,
    /// What a dialog's ✕ / Esc took back, while its "… has been cancelled. Restore" bubble shows (live
    /// session-asm-1119 2b: it goes by itself after a few seconds).
    pub cancelled: Option<CancelledEdit>,
    /// The document's Undo steps and Redo as the Insert dialog opened: a Redo left by something undone in the dialog goes
    /// as it closes (live asm-insert-esc-pending, hm0101-asm-hidebeside2 s66).
    pub insert_opened: (usize, Option<noshape_store::MicroversionId>),
    /// The Insert session's pending step also hides or shows something.
    pub hid_beside_insert: bool,
    /// What was hidden or shown since the Insert session's last insertion, each step before and after it: Undo's and
    /// Redo's first (live hm0101-asm-hidebeside2 s58).
    pub insert_hides: (Vec<HideStep>, Vec<HideStep>),
    /// What the Insert dialog's Esc took back while other inserted parts stayed: Redo's in that dialog (live
    /// hm1228-asm-insert-redo).
    pub insert_dropped: Option<Box<DroppedInsert>>,
    pub insert_collapsed: HashSet<TabId>,
    /// Triad handle clicked (selected): right-clicking it opens its menu.
    pub manip_selected: Option<ManipHandle>,
    /// The last drag was the triad's, with these instances selected.
    pub after_triad_drag: Option<(AfterTriadDrag, Vec<InstanceId>)>,
    /// The floating mate toolbar's grip press: the pointer there (window) and the toolbar's anchor then.
    pub hud_grab: Arc<Mutex<(Point<Pixels>, glam::DVec2)>>,
    /// Insert dialog thumbnails.
    pub thumbs: super::thumbs::InsertThumbs,
    /// Show center of mass: (instances, empty = whole assembly; world point).
    pub com: Option<(Vec<InstanceId>, DVec3)>,
    /// The instances whose center of mass is asked for (shown once known; empty: the whole assembly).
    pub com_ids: Option<Vec<InstanceId>>,
    /// Each part's own mass (its volume without a material) and center of mass, by its model and body: worked out
    /// off the UI thread once (`com_task`), so a drag only weighs the moved centers again.
    pub com_parts: HashMap<(usize, BodyId, Option<u64>), (f64, DVec3)>,
    pub com_task: Option<Task<()>>,
    /// Origin row › Hide: the assembly origin triad is not drawn (still pickable from the row).
    pub origin_hidden: bool,
    /// The Origin row under the pointer (the origin lit in the graphics).
    pub origin_row_hover: bool,
    /// The assembly origin selected (its row or a click in the view; live asm-hover-matrix-1128 s6c).
    pub origin_selected: bool,
    /// A mate dialog's picks made on an edge at one of its ends: the edge, shown as the pick (live asm-hover-matrix-1128
    /// s3a lights the edge, not its corner).
    pub pick_on: Vec<(MateConnectorRef, Reference)>,
    /// Snap-insert: (source connector on the inserted instance, target), and
    /// which of the instance's explicit mate connectors is the source.
    pub place_snap: Option<(MateConnectorRef, MateConnectorRef)>,
    /// The pointer moved over the graphics area since placing started.
    pub place_moved: bool,
    /// A pasted part waits for its solve to drop under the pointer (its bounds aren't known before).
    pub drop_on_result: bool,
    /// The instances being placed: their rotations when placing started (a free placement keeps them; a snap's
    /// orientation doesn't outlast the snap, live asm-standard-content-edit-instance).
    pub place_rotations: Vec<(InstanceId, [f64; 4])>,
    /// A just-inserted instance's selection: no transform manipulator on it
    /// until the selection changes (live qa5 pass 7, A15).
    pub inserted_selection: Vec<InstanceId>,
    /// The root row was clicked (it highlights only then; live A15).
    pub root_selected: bool,
    pub place_src_ix: usize,
    /// Faces, edges and vertices selected in the graphics area (live:
    /// additive clicks, each filled amber; their instances' rows selected),
    /// and their measurements for the bottom-right readout.
    pub entity_sel: Vec<(Vec<InstanceId>, Reference)>,
    pub entity_measure: Vec<(String, noshape_model::regen::measure::Measurement)>,
    /// The picks `entity_measure` is (being) measured for, off the UI thread (`ensure_entity_measure`).
    pub entity_measure_for: Option<Vec<(Vec<InstanceId>, Reference)>>,
    /// The selected mate connectors measured with them.
    pub entity_measure_connectors: Vec<MateId>,
    pub entity_measure_task: Option<gpui_kit::Task<()>>,
    /// The last graphics click (time, position): a second one there soon
    /// after is a double click, which clears the selection (live).
    pub last_click: Option<(std::time::Instant, DVec2)>,
    /// Measure tool (`[`): picked entities and their measurements.
    pub measure: Option<Vec<(Vec<InstanceId>, Reference)>>,
    /// Where the panel strip at the right edge was drawn: Measure covers all of it.
    pub rail_at: noshape_ui::StripPlace,
    /// The mate connectors it measures, listed first (live msa436-mate-connector-vertex).
    pub measure_connectors: Vec<MateId>,
    pub measure_result: Vec<(String, noshape_model::regen::measure::Measurement)>,
    /// The Measure panel's measurement under way (`measure_in_background`); a newer one replaces it.
    pub measure_task: Option<gpui_kit::Task<()>>,
    /// The Measure panel's type and unit choices.
    pub measure_settings: crate::measure_panel::MeasureSettings,
    /// Section view (Shift+X): plane origin, normal, offset, flipped, offset field.
    pub section: Option<AsmSection>,
    /// The section plane whose caps are under the pointer: every cap of it pre-highlighted, kept when the pointer
    /// leaves the graphics (the Part Studio's, live 2255).
    pub cap_hover: Option<usize>,
    /// The shown mate under the pointer while a mate dialog picks: lit, the pick goes to the face under it.
    pub mate_picked_through: Option<noshape_model::assembly::MateId>,
    /// A drag of the section arrow in progress.
    pub section_drag: Option<SectionDrag>,
    /// The section manipulator's value box (after a drag).
    pub section_value: Option<SectionValue>,
    /// Make transparent's slider: opacity of the transparent instances (Isolate's knob is
    /// `isolate_ui::remembered_knob`).
    pub transparency: Option<f32>,
    /// Isolate › Show internal geometry (unticked at each Isolate…).
    pub iso_internal: bool,
    /// Camera menu render choices (Onshape's display modes, hidden and
    /// tangent edges) and View in high quality.
    pub display_mode: crate::scene_builder::DisplayMode,
    pub hidden_edges_visible: bool,
    pub tangent_edges: crate::scene_builder::TangentEdges,
    pub high_quality: bool,
    /// Cameras before each view change, for "Previous view".
    pub cam_history: Vec<noshape_render::Camera>,
    /// The open Graphics preferences dialog.
    pub graphics_dialog: Option<(Entity<crate::graphics_prefs_dialog::GraphicsPrefsDialog>, Subscription)>,
    /// The open camera menu (its button shows the open state).
    pub camera_menu: Option<WeakEntity<crate::os_menu::OsMenu>>,
    /// The open Named views dialog's name field, and the view picked in its list.
    pub named_views: Option<(Entity<InputState>, Subscription)>,
    pub named_view_picked: Option<String>,
    /// The typed name is used: the dialog's red "Name is already in use" until the field is cleared.
    pub named_view_taken: bool,
    /// The Graphics preferences the scene is built with (kept current).
    pub graphics: crate::graphics_prefs::GraphicsPrefs,
    /// Isolate dialog › Select transparent geometry.
    pub select_transparent: bool,
    /// BOM Table: the cell being typed in.
    pub bom_edit: Option<super::bom_panel::BomEdit>,
    /// BOM Table: the selected cell (row, column) and expanded Structured items.
    pub bom_selected: Option<(usize, noshape_model::assembly::bom::BomColumn)>,
    pub bom_expanded: HashSet<String>,
    /// BOM Table: the rows selected by their Item cells, and the column it is sorted by (`true`: Z to A).
    pub bom_rows: Vec<noshape_model::assembly::bom::BomLine>,
    pub bom_sort: Option<(noshape_model::assembly::bom::BomColumn, bool)>,
    /// The last press was in the BOM table: Space keeps the selection.
    pub bom_pressed: bool,
    /// BOM Table: the row under the pointer, its parts lit in the graphics area.
    pub bom_hover: Option<(usize, noshape_model::assembly::bom::BomLine)>,
    /// The BOM table's scroll, and the instances selected when it was last drawn: a newly selected one's row comes
    /// into view.
    pub bom_scroll: gpui_kit::ScrollHandle,
    pub bom_seen: Vec<InstanceId>,
    /// "BOM type:" is cut at the panel's width: hovering it shows all of it.
    pub bom_caption_cut: std::rc::Rc<std::cell::Cell<bool>>,
    /// Configurations: the current configuration (box above the instance
    /// list), the Configure assembly features mode, the "… added to
    /// Configuration" toast, the typed table cell, folded inputs, and the
    /// "Configured assembly properties" tab.
    pub config_values: ConfigValues,
    pub cfg_mode: Option<super::config_panel::CfgMode>,
    pub cfg_toast: Option<String>,
    pub cfg_edit: Option<super::config_panel::CfgEdit>,
    /// The "Variable input" / "Checkbox input" dialog.
    pub input_dialog: Option<(Entity<crate::input_dialog::InputDialog>, Subscription)>,
    /// The configuration tables' selected cell (live `os-table-cell-selected`) with the subscription that unframes it
    /// when it loses the keyboard.
    pub cfg_framed: Option<(String, FocusHandle, Subscription)>,
    pub cfg_box: crate::config_box::ConfigBox,
    /// The Configurations box's typed fields (configuration variables and texts), by input.
    pub cfg_fields: crate::config_field::Fields,
    pub cfg_folded: HashSet<String>,
    /// Configurations panel: the "Filter inputs" field, the kind toggles
    /// (List, Checkbox, Configuration variable: show only those) and whether
    /// the toast is a green success one ("Inputs copied.").
    pub cfg_filter: Option<Entity<InputState>>,
    pub cfg_filter_sub: Option<Subscription>,
    /// A side panel's button or row holds the keyboard as a web page's would (live: the Named positions footer's Add
    /// once positions exist, a right-clicked row); any other click or a menu item clears it.
    pub panel_focus: bool,
    /// A dialog checkbox just clicked holds the keyboard (live: the DOM input), by its label ("" for a flip icon or a
    /// dropdown just picked from); any click clears it.
    pub checkbox_focus: Option<&'static str>,
    /// A dialog number field right-clicked holds the keyboard, its text selected (live asm-pattern-field-configure),
    /// by its label; any click clears it.
    pub number_focus: Option<(&'static str, Entity<InputState>)>,
    /// A field's Configure leaves the keyboard on the page (live asm-pattern-field-configure); any click clears it.
    pub keyboard_away: bool,
    pub cfg_only_kinds: [bool; 3],
    pub cfg_toast_ok: bool,
    pub cfg_props_tab: bool,
    /// Live mate value being typed (double-click a value label): mate, DOF.
    pub value_edit: Option<(MateId, usize, Entity<InputState>, Subscription)>,
    /// Mass and section properties dialog.
    pub mass: Option<super::mass::AsmMassUi>,
    /// That dialog as live's recorder reads it, set as it is drawn.
    pub mass_state: Option<serde_json::Value>,
    /// A "Derived mirror" node's dialog (its Edit…).
    pub derived_mirror: Option<super::panels::DerivedMirrorDialog>,
    /// Its values, worked out off the UI thread (`crate::bg_job`): the selected instances' mass properties and
    /// variance (keyed by them, the result and the parts' densities), and the picked faces' section.
    pub mass_job: Option<crate::bg_job::BgJob<super::mass::AsmMassKey, super::mass::AsmMassValue>>,
    pub section_job: Option<crate::bg_job::BgJob<super::mass::AsmSectionKey, Option<noshape_model::assembly::analysis::FaceSection>>>,
    /// The Isolate slider being dragged (pressed on it, button still down).
    pub iso_slider_drag: Option<&'static str>,
    /// Where panel dialogs were moved by their title.
    pub panels: crate::ui::PanelOffsets,
    /// Insert dialog: configuration list selects per (Part Studio, input).
    pub insert_cfg_selects: HashMap<(TabId, String), Entity<crate::os_select::OsSelect>>,
    pub insert_cfg_subs: Vec<Subscription>,
    /// Its number and text fields, per configured row.
    pub insert_typed: HashMap<TabId, super::insert_typed::InsertTyped>,
    /// The Part Studio one of whose parts is pressed in the Insert dialog.
    pub insert_pressed: Option<TabId>,
    /// The configured row whose split button is under the pointer (its row stays untinted).
    pub insert_cfg_btn_hover: Option<TabId>,
    /// The "Folder name" dialog of Add selection to folder….
    pub folder_name: Option<FolderNameDialog>,
    /// Zebra stripes: the open dialog, and the accepted settings shown after.
    pub zebra_dialog: Option<super::mass::ZebraDialog>,
    pub zebra: Option<super::mass::ZebraSettings>,
    /// Reflection analysis: the open dialog, the accepted settings, the last
    /// environment used, the uploaded environment and the picker preview.
    pub reflection_dialog: Option<super::reflection::ReflectionDialog>,
    /// Exploded views pane: the selected row (view, step) and the views
    /// expanded with their › expander.
    pub explode_sel: Option<(usize, Option<usize>)>,
    /// While the rollback bar is dragged: the view and the row boundary it
    /// would drop on (live 820: the nearest boundary, a blue line).
    pub explode_rb_drop: Option<(usize, usize)>,
    pub explode_open: HashSet<usize>,
    /// The info notice whose fade-out is scheduled.
    pub msg_fading: Option<(String, u64)>,
    /// Interference detection dialog.
    pub interference: Option<super::interference::InterferenceDialog>,
    pub reflection: Option<crate::reflection::ReflectionSettings>,
    pub reflection_last: Option<crate::reflection::ReflectionSettings>,
    pub env_gpu: std::cell::RefCell<Option<(String, noshape_render::ImageHandle)>>,
    /// Lock environment: the camera when it was ticked.
    pub env_lock: std::cell::Cell<Option<noshape_render::Camera>>,
    pub env_preview: Option<(&'static str, Arc<RenderImage>)>,
    /// The angular value's radius, fixed when first shown for a mate.
    pub value_radius: std::cell::Cell<Option<(MateId, f64)>>,
    /// Insert dialog: configuration chosen per configured Part Studio.
    pub insert_config: HashMap<TabId, noshape_model::configuration::ConfigValues>,
    /// Display states dialog: open, name field, chosen state, renaming.
    pub display_states: bool,
    /// The graphics menu being built was opened off the part (empty space, the selection's menu): no Section view…,
    /// Find in instance list or View normal to (live asm-empty-menu-clear-selection).
    pub menu_off_part: bool,
    /// The graphics menu being built was opened on the triad (its handle's items first): no Find in instance list;
    /// View normal to the selected face under it (live asm-face-menu-clear-selection).
    pub menu_on_triad: bool,
    /// …on one of its rings (live asm-triad-rotate-90: Find in instance list).
    pub menu_on_ring: bool,
    pub ds_name: Option<Entity<InputState>>,
    /// Enter saved a state and the name box let go of the keyboard (until the panel reopens or the box is clicked).
    pub ds_name_let_go: bool,
    pub ds_selected: Option<usize>,
    pub ds_renaming: Option<Entity<InputState>>,
    /// The name typed is taken (live 1729: a red line under the select).
    pub ds_duplicate: bool,
    /// Group dialog: (group being edited, instances).
    pub group: Option<(Option<MateId>, Vec<InstanceId>)>,
    /// The open Group dialog's picks, for Undo / Redo while it is open (live asm-group-two-instances): (members,
    /// patterns) before each pick, and the undone ones.
    pub group_picks: (Vec<GroupPicks>, Vec<GroupPicks>),
    /// The Group dialog's patterns (a pick on a pattern's copy, live 1681).
    pub group_patterns: Vec<MateId>,
    /// Mate indicators in overlay pick order.
    pub overlay_mates: Vec<MateId>,
    /// Those of them drawn lit by the pointer.
    pub lit_glyphs: Vec<MateId>,
    /// Select other (`): its rows (the entity under the cursor, then the
    /// instances under it, nearest first), the bold one and where the list
    /// opens (viewport-local).
    pub select_other: Option<(Vec<SelectOtherRow>, usize, DVec2)>,
    /// Standard content tab of the Insert dialog and its edit dialog.
    pub std: StdUi,
    /// Isolate / Make transparent › Expand: (by connectivity, steps, the
    /// instances isolated before expanding).
    pub iso_expand: Option<(bool, usize, Vec<InstanceId>)>,
    /// The opened assembly's first model is on screen (`NOSHAPE_PERF` open milestones).
    pub open_noted: bool,
    /// The display cache (assembly_open.rs): looked up once; its result shown (view-only) until a real one is in.
    pub cache_checked: bool,
    pub cached_view: bool,
    pub real_result_in: bool,
    /// NOSHAPE_PERF: the milestone of the first frame with the scene being built (open: … model frame presented).
    pub scene_milestone: Option<&'static str>,
    /// Opening (live2 feedback.json documentLoad): when the first evaluation started, and the timer that shows the
    /// loading state after `display_cache::LOADING_DELAY`.
    pub opened_at: Option<std::time::Instant>,
    pub loading_timer: Option<Task<()>>,
    pub cache_task: Option<Task<()>>,
    pub cache_save_task: Option<Task<()>>,
    /// The key the shown result is cached under.
    pub cache_key: Option<String>,
    /// An action asked for while the cached result stood in.
    pub after_eval: Option<super::open::Deferred>,
}

impl AssemblyView {
    /// Whether the instance list stands at the left of the graphics area.
    pub fn list_open(&self) -> bool {
        !self.ui.list_collapsed
    }

    pub fn toggle_list(&mut self, cx: &mut Context<Self>) {
        self.ui.list_collapsed = !self.ui.list_collapsed;
        cx.notify();
    }

    /// The tooltip of the button that hides or shows the instance list.
    pub fn list_tip(&self) -> &'static str {
        if self.ui.list_collapsed { "Show the Instances list" } else { "Collapse the Instances list" }
    }

    // ------------------------------------------------------------ targets

    /// Top-level instance under the cursor (graphics or instance list).
    pub(super) fn hovered_top(&self) -> Option<InstanceId> {
        self.hover.as_ref().map(|t| t.path[0]).or(self.ui.list_hover)
    }

    /// Hovered instance plus the selection (Onshape's "selected or hovered").
    pub(super) fn hovered_or_selected(&self) -> Vec<InstanceId> {
        let mut out: Vec<InstanceId> = self.hovered_top().into_iter().collect();
        for id in &self.selected {
            if !out.contains(id) {
                out.push(*id);
            }
        }
        out
    }

    // ------------------------------------------------------------ visibility

    /// Y: hide the selected instances, whatever is under the pointer, else the one under it (live hm0101-asm-ysel); or the
    /// selected mate.
    pub(super) fn hide_hovered_or_selected(&mut self, cx: &mut Context<Self>) {
        if self.hover.is_none()
            && self.ui.list_hover.is_none()
            && self.selected.is_empty()
            && let Some(m) = self.selected_mate
        {
            self.change_visibility("Hide", false, cx, |a| a.set_mates_hidden(&[m], true));
            return;
        }
        let ids = if self.selected.is_empty() { self.hovered_top().into_iter().collect() } else { self.selected.clone() };
        if ids.is_empty() {
            self.message = Some((false, "Select or hover over an instance to hide it.".into()));
            cx.notify();
            return;
        }
        // Hidden already: they stay selected (live hm0101-asm-yorder).
        if self.assembly(cx).is_some_and(|a| a.instances.iter().any(|i| !i.hidden && ids.contains(&i.id))) {
            self.set_hidden(ids, true, cx);
        }
    }

    /// Shift+Y: show the selected instances, else the one whose row is under the pointer, else the hidden ones standing
    /// under it in the view; never all of them (live hm0101-asm-ysel).
    pub(super) fn show_hidden(&mut self, cx: &mut Context<Self>) {
        let ids = match self.ui.list_hover {
            _ if !self.selected.is_empty() => self.selected.clone(),
            Some(row) => vec![row],
            None => self.hidden_under_pointer(cx),
        };
        if self.assembly(cx).is_some_and(|a| a.instances.iter().any(|i| i.hidden && ids.contains(&i.id))) {
            self.set_hidden(ids, false, cx);
        }
    }

    /// The menus' "Show all instances".
    pub(super) fn show_all_instances(&mut self, cx: &mut Context<Self>) {
        let any = self.assembly(cx).is_some_and(|a| a.instances.iter().any(|i| i.hidden));
        if any {
            self.change_visibility("Show all", false, cx, |a| a.set_all_hidden(false));
        }
    }

    pub(super) fn hide_other_instances(&mut self, keep: Vec<InstanceId>, cx: &mut Context<Self>) {
        self.change_visibility("Hide other instances", false, cx, |a| a.hide_other_instances(&keep));
    }

    pub(super) fn hide_all_instances(&mut self, cx: &mut Context<Self>) {
        self.change_visibility("Hide all instances", false, cx, |a| a.set_all_hidden(true));
    }

    /// The rows beside a mate opened again: every instance but `keep`, and all explicit mate connectors.
    fn hide_others_and_connectors(&mut self, desc: &str, keep: Vec<InstanceId>, cx: &mut Context<Self>) {
        self.change_visibility(desc, false, cx, |a| {
            a.hide_other_instances(&keep);
            a.connectors.iter_mut().for_each(|c| c.hidden = true);
        });
    }

    /// The dialog of a mate being made.
    pub(super) fn new_mate<'a>(&self, cx: &'a App) -> Option<&'a crate::assembly_mate_dialog::MateDialog> {
        self.mate.as_ref().filter(|s| s.editing.is_none()).map(|s| s.dialog.read(cx))
    }

    pub(super) fn set_mates_hidden(&mut self, ids: Vec<MateId>, hidden: bool, cx: &mut Context<Self>) {
        self.change_visibility(if hidden { "Hide" } else { "Show" }, true, cx, |a| a.set_mates_hidden(&ids, hidden));
        if let Some(d) = self.mate.as_ref().map(|s| s.dialog.clone()).filter(|d| ids.contains(&d.read(cx).id)) {
            d.update(cx, |d, _| d.hidden = hidden);
        }
        if !hidden && !self.show_mates {
            // Showing a mate indicator turns mate display on.
            self.show_mates = true;
        }
        self.refresh_scene(false, cx);
    }

    /// j: shows every mate when any is hidden (a new mate is), else hides
    /// them all, as Show all mates / Hide all mates (live; J-KEY-NO-EFFECT:
    /// it flipped a view flag that each mate's own Hidden overrode).
    pub(super) fn toggle_mates(&mut self, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        if asm.mates.is_empty() {
            return;
        }
        let shown = self.show_mates && asm.mates.iter().all(|m| !m.hidden);
        let ids: Vec<MateId> = asm.mates.iter().map(|m| m.id).collect();
        self.set_mates_hidden(ids, shown, cx);
        cx.notify();
    }

    pub(super) fn show_all_mates(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<MateId> = self.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).chain(a.groups.iter().map(|g| g.id)).collect()).unwrap_or_default();
        self.set_mates_hidden(ids, false, cx);
    }

    pub(super) fn show_all_connectors(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<MateId> = self.assembly(cx).map(|a| a.connectors.iter().map(|c| c.id).collect()).unwrap_or_default();
        self.change_visibility("Show all mate connectors", false, cx, |a| a.set_mates_hidden(&ids, false));
    }

    // ------------------------------------------------------------ isolate / transparent

    /// Shift+I / Shift+T (and the menus): cumulative while the mode is on,
    /// like Onshape (hover + key repeatedly adds instances).
    pub(super) fn isolate_cmd(&mut self, transparent: bool, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        self.isolate_occurrences(transparent, ids.into_iter().map(|i| vec![i]).collect(), cx);
    }

    /// Isolate / Make transparent occurrences (paths from a top-level
    /// instance; live 1723: a nested row's too).
    pub(super) fn isolate_occurrences(&mut self, transparent: bool, ids: Vec<Vec<InstanceId>>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            self.message = Some((false, "Select or hover over an instance first.".into()));
            cx.notify();
            return;
        }
        self.ui.iso_expand = None;
        // The selection goes as the dialog opens (live keys-1118: Shift+I / Shift+T with a face selected).
        self.clear_selection();
        let set = if transparent { &mut self.ui.transparent } else { &mut self.isolate };
        match set {
            Some(s) => s.extend(ids),
            None => *set = Some(ids.into_iter().collect()),
        }
        if transparent {
            self.isolate = None;
            self.ui.iso_internal = false;
        } else {
            self.ui.transparent = None;
        }
        self.rebuild_scene(true, cx);
        cx.notify();
    }

    pub(super) fn exit_isolate(&mut self, cx: &mut Context<Self>) -> bool {
        self.ui.iso_expand = None;
        if self.isolate.is_some() {
            let internal = std::mem::take(&mut self.ui.iso_internal);
            crate::isolate_ui::remember_knob(internal, crate::isolate_ui::remembered_knob(internal, cx), true, cx);
        }
        if self.isolate.take().is_none() && self.ui.transparent.take().is_none() {
            return false;
        }
        self.rebuild_scene(true, cx);
        cx.notify();
        true
    }

    /// Onshape's Isolate / Make transparent dialog (`isolate_ui`); here the
    /// Expand select offers connectivity (by mates) and distance.
    pub(super) fn render_isolate_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let title = if self.isolate.is_some() {
            "Isolate"
        } else if self.ui.transparent.is_some() {
            "Make transparent"
        } else {
            return None;
        };
        let (connectivity, steps) = self.ui.iso_expand.as_ref().map(|e| (e.0, e.1)).unwrap_or((true, 0));
        let max_steps = {
            let seeds: Vec<InstanceId> = match self.ui.iso_expand.as_ref() {
                Some(e) => e.2.clone(),
                None => self.isolate.clone().or_else(|| self.ui.transparent.clone()).map(|s| s.into_iter().filter(|p| p.len() == 1).map(|p| p[0]).collect()).unwrap_or_default(),
            };
            self.assembly(cx).map(|a| analysis::isolate_expansion(&self.result, a, &seeds, connectivity).len()).unwrap_or(0)
        };
        let isolate = title == "Isolate";
        let internal = self.ui.iso_internal;
        let knob = if isolate { crate::isolate_ui::remembered_knob(internal, cx) } else { crate::isolate_ui::alpha_t(self.ui.transparency.unwrap_or(0.35)) };
        let view = cx.entity();
        Some(crate::isolate_ui::dialog(
            crate::isolate_ui::IsoDialog {
                key: "asm-isolate",
                title,
                show_internal: isolate.then_some(internal),
                select_transparent: self.ui.select_transparent,
                transparency: knob,
                expand: if max_steps == 0 { 0.0 } else { steps as f32 / max_steps as f32 },
                expand_options: vec!["Expand: connectivity".to_string(), "Expand: distance".to_string()],
                expand_disabled: Vec::new(),
                expand_ix: if connectivity { 0 } else { 1 },
                expand_tip: if connectivity { "Expand isolate by mate connectivity" } else { "Expand isolate by distance" },
                drag: |v: &mut Self| &mut v.ui.iso_slider_drag,
                close: |v: &mut Self, _, cx| {
                    v.exit_isolate(cx);
                },
                // Live: the knob jumps to the other state's own position.
                toggle_internal: |v: &mut Self, _, cx| {
                    let was = v.ui.iso_internal;
                    crate::isolate_ui::remember_knob(was, crate::isolate_ui::remembered_knob(was, cx), true, cx);
                    v.ui.iso_internal = !was;
                    v.rebuild_scene(false, cx);
                    cx.notify();
                },
                toggle_select: |v: &mut Self, _, cx| {
                    v.ui.select_transparent = !v.ui.select_transparent;
                    // Pickability changes: the pick buffer must be redrawn.
                    v.rebuild_scene(true, cx);
                    cx.notify();
                },
                set_transparency: std::rc::Rc::new(|v: &mut Self, f, _, cx| {
                    if v.isolate.is_some() {
                        crate::isolate_ui::remember_knob(v.ui.iso_internal, f, false, cx);
                    } else {
                        v.ui.transparency = Some(crate::isolate_ui::t_alpha(f));
                    }
                    v.rebuild_scene(false, cx);
                    cx.notify();
                }),
                set_expand: std::rc::Rc::new(move |v: &mut Self, f, _, cx| {
                    let want = (f * max_steps as f32).round() as i32;
                    let have = v.ui.iso_expand.as_ref().map(|e| e.1).unwrap_or(0) as i32;
                    if want != have {
                        v.set_iso_expand(None, want - have, cx);
                    }
                }),
                pick_expand: std::rc::Rc::new(move |i, _, cx| view.update(cx, |this, cx| this.set_iso_expand(Some(i == 0), 0, cx))),
            },
            cx,
        ))
    }

    /// A click in the graphics area leaves text fields (like Onshape): the
    /// open mate dialog keeps the keyboard (Enter, a), else the view takes it.
    pub(super) fn focus_from_viewport(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.mate_field_focus = false;
        if let Some(d) = self.mate.as_ref().map(|m| m.dialog.clone()) {
            let fh = d.read(cx).focus_handle(cx);
            if !fh.is_focused(window) {
                window.focus(&fh, cx);
            }
        } else if !self.focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
    }

    // ------------------------------------------------------------ a / q

    /// a (flip primary axis) / q (reorient secondary axis): the connector
    /// dragged in snap mode, else the open mate or mate connector dialog.
    pub(super) fn flip_or_reorient(&mut self, flip: bool, window: &mut Window, cx: &mut Context<Self>) {
        if flip && self.std_flip_placing(cx) {
            return;
        }
        if let Some(s) = &mut self.snap_drag
            && s.started
            && let Some(src) = s.sources.get_mut(s.source_ix)
        {
            if flip {
                src.flip = !src.flip;
            } else {
                src.rotate_quarters = (src.rotate_quarters + 1) % 4;
            }
            self.refresh_snap_preview(cx);
            return;
        }
        if let Some(s) = &self.mate {
            let d = s.dialog.clone();
            // A on an edited mate free to turn about its Z: live turns the free part 180° about the connector's Y
            // (mate-keys-1118, pin-block's Revolute), which is the flip (about X) and half that free turn.
            if flip
                && !s.solve_all
                && let Some(id) = s.editing
                && noshape_model::assembly::eval::mate_dofs(d.read(cx).mate_type).iter().any(|(ix, _)| *ix == 0)
                && let Some(v) = Arc::make_mut(&mut self.result).solved.mate_values.get_mut(&id)
            {
                v[0] = (v[0] + 2.0 * std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            }
            d.update(cx, |d, cx| if flip { d.flip(cx) } else { d.reorient(cx) });
            return;
        }
        if let Some(m) = &mut self.mc {
            if flip {
                m.flip = !m.flip;
            } else {
                m.reorient = (m.reorient + 1) % 4;
            }
            self.schedule_eval(window, cx);
            cx.notify();
        }
    }

    /// Onshape's instance warnings (Instances list): several fixed parts,
    /// several fixed parts inside a subassembly, fastened to the origin
    /// while the assembly has fixed parts.
    pub(super) fn instance_warning(&self, id: InstanceId, cx: &App) -> Option<&'static str> {
        let a = self.assembly(cx)?;
        let inst = a.instance(id)?;
        let fixed = a.fixed_instances();
        if inst.fixed && fixed.len() > 1 {
            return Some("More than one part is fixed");
        }
        let inside_fixed = match &inst.source {
            InstanceSource::Assembly { assembly, .. } => match self.doc.read(cx).session.doc.tab(*assembly).map(|t| &t.content) {
                Some(TabContent::Assembly(sub)) => sub.fixed_instances().len(),
                _ => 0,
            },
            _ => self.linked_assembly(id).map_or(0, |(_, sub)| sub.fixed_instances().len()),
        };
        if inside_fixed > 1 {
            return Some("More than one part inside is fixed");
        }
        let to_origin = a.mates.iter().any(|m| {
            !m.suppressed && m.mate_type == MateType::Fastened && ((m.a.instance == id && m.b.is_origin()) || (m.b.instance == id && m.a.is_origin()))
        });
        (to_origin && !fixed.is_empty()).then_some("Fastened to origin even though Assembly has fixed part(s)")
    }

    /// An instance of another document's Assembly: (its name there, content).
    pub(super) fn linked_assembly(&self, id: InstanceId) -> Option<noshape_model::assembly::eval::LinkedAssembly> {
        self.result.node(&[id]).and_then(|n| n.linked.clone())
    }

    // ------------------------------------------------------------ fix

    pub(super) fn unfix_all(&mut self, cx: &mut Context<Self>) {
        self.edit("Unfix all", cx, |a| {
            a.unfix_all();
        });
    }

    // ------------------------------------------------------------ camera

    pub(super) fn zoom_to_instances(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        let mut bb: Option<(DVec3, DVec3)> = None;
        for id in &ids {
            if let Some((a, b)) = self.result.instance_bounds(*id) {
                bb = Some(bb.map(|(x, y)| (x.min(a), y.max(b))).unwrap_or((a, b)));
            }
        }
        let Some((lo, hi)) = bb else { return };
        self.viewport.update(cx, |vp, cx| {
            let to = noshape_scene::camera_ops::fit_instances(&vp.camera, lo, hi, vp.size());
            vp.animate_to(to, cx);
        });
    }

    // ------------------------------------------------------------ copy / paste

    /// Ctrl+C: copy the selected instances (with the mates and mate
    /// connectors among them) to the clipboard.
    pub(super) fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let ids: Vec<InstanceId> = self.selected.iter().copied().filter(|id| asm.generated_by(*id).is_none()).collect();
        if ids.is_empty() {
            self.message = Some((false, "Select instances to copy.".into()));
            cx.notify();
            return;
        }
        let clip = InstanceClipboard::copy(asm, &ids);
        // No toast (live keys-1118).
        if let Ok(json) = serde_json::to_string(&serde_json::json!({ "noshape_instances": clip })) {
            cx.write_to_clipboard(ClipboardItem::new_string(json));
        }
    }

    /// Ctrl+V: paste copied instances under the pointer (live2 paste-1119: at once, opaque and unselected, where the
    /// pointer is at the key; they stay there, no click; one undo removes them).
    pub(super) fn paste_instances(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return };
        // A part copied in a Part Studio (Ctrl+C or "Copy Part N"): inserted at once, no dialog, unfixed, under the
        // pointer, one undo step (live everyday-1125, behaviours "skasm (2026-10-31, P3 workflow-derived rows 29 / 30)"
        // b-8).
        if let Some(p) = v.get("noshape_part") {
            let studio = p.get("tab").and_then(|t| t.as_str()).and_then(|t| u64::from_str_radix(t, 16).ok()).map(TabId);
            let body = p.get("body").and_then(|b| serde_json::from_value::<BodyId>(b.clone()).ok());
            let part = studio.zip(body).and_then(|(t, b)| Some((t, self.catalog.studios.iter().find(|s| s.tab == t)?.parts.iter().find(|p| p.0 == b)?.clone())));
            if let Some((studio, part)) = part
                && let Some(id) = self.insert_part(studio, Some(part), cx)
            {
                self.follow_pointer(vec![id], cx);
                self.place_at_pointer(cx);
                self.drop_when_placed(cx);
            }
            return;
        }
        let Some(clip) = v.get("noshape_instances").and_then(|c| serde_json::from_value::<InstanceClipboard>(c.clone()).ok()) else {
            self.message = Some((false, "Nothing to paste: copy instances first.".into()));
            cx.notify();
            return;
        };
        // Sources must exist in this document (Part Studios / assemblies).
        let doc = self.doc.read(cx).session.doc.clone();
        let valid = clip.instances.iter().all(|i| match &i.source {
            InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } | InstanceSource::MirroredPart { studio, .. } | InstanceSource::Sketch { studio, .. } => doc.tab(*studio).is_some(),
            InstanceSource::Assembly { assembly, .. } | InstanceSource::DerivedMirror { assembly, .. } => doc.tab(*assembly).is_some() && !contains_assembly(&doc, *assembly, self.tab, 0),
            InstanceSource::External { .. } | InstanceSource::Standard { .. } => true,
        });
        if !valid {
            self.message = Some((true, "The copied instances come from another document.".into()));
            cx.notify();
            return;
        }
        let ids = self.edit_insert(&noshape_ops::assembly::paste_description(&clip), cx, |a| clip.paste(a, [0.0; 3])).unwrap_or_default();
        self.start_placing(ids, cx);
        self.place_at_pointer(cx);
        self.drop_placing(cx);
    }

    /// Drops what is being placed once it is under the pointer: at once, or when its first solve gives its bounds.
    pub(super) fn drop_when_placed(&mut self, cx: &mut Context<Self>) {
        let solved = self.placing.as_ref().is_some_and(|ids| ids.iter().all(|id| self.result.instance_bounds(*id).is_some()));
        if solved || !self.ui.place_moved {
            self.drop_placing(cx);
        } else {
            self.ui.drop_on_result = true;
        }
    }

    // ------------------------------------------------------------ rename

    pub(super) fn start_row_rename(&mut self, row: RenameRow, window: &mut Window, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let current = match row {
            RenameRow::Instance(id) => asm.instance(id).map(|i| i.name.clone()),
            RenameRow::Feature(id) => asm
                .mate(id)
                .map(|m| m.name.clone())
                .or_else(|| asm.relations.iter().find(|r| r.id == id).map(|r| r.name.clone()))
                .or_else(|| asm.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()))
                .or_else(|| asm.connector(id).map(|c| c.name.clone()))
                .or_else(|| asm.pattern(id).map(|p| p.name.clone())),
        };
        let current = current.or_else(|| match row {
            RenameRow::Feature(id) => asm.folders.iter().find(|f| f.id == id).map(|f| f.name.clone()),
            RenameRow::Instance(_) => None,
        });
        let Some(current) = current else { return };
        let st = cx.new(|cx| InputState::new(window, cx).default_value(current));
        // Focus after the context menu that started the rename has closed
        // (it gives focus back to where it was opened).
        let st2 = st.clone();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = st2.update_in(cx, |s, window, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        })
        .detach();
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => {
                this.commit_row_rename(cx);
                window.focus(&this.focus, cx);
            }
            InputEvent::Blur => this.commit_row_rename(cx),
            _ => {}
        });
        self.ui.rename = Some((row, st, sub));
        cx.notify();
    }

    pub(super) fn commit_row_rename(&mut self, cx: &mut Context<Self>) {
        let Some((row, st, _)) = self.ui.rename.take() else { return };
        let name = st.read(cx).value().trim().to_string();
        let unchanged = self.assembly(cx).is_some_and(|a| match row {
            RenameRow::Instance(id) => a.instance(id).is_some_and(|i| i.name == name),
            RenameRow::Feature(_) => false,
        });
        if !name.is_empty() && !unchanged {
            let (inst, feat) = match row {
                RenameRow::Instance(id) => (Some(id), None),
                RenameRow::Feature(id) => (None, Some(id)),
            };
            self.edit(&format!("Rename : {name}"), cx, |a| a.rename(inst, feat, &name));
        }
        cx.notify();
    }

    /// The inline rename input when `row` is being renamed. Esc cancels it:
    /// the old name stays (live; ASM-RENAME-ESC).
    pub(super) fn rename_field(&self, row: RenameRow, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (r, st, _) = self.ui.rename.as_ref()?;
        (*r == row).then(|| {
            div()
                .flex_1()
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" {
                        // Dropping the subscription first: the blur commits nothing.
                        this.ui.rename = None;
                        window.focus(&this.focus, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                // Tab commits as Enter does (live asm-feel3-1118); it reaches the input as its IndentInline action.
                .capture_action(cx.listener(|this, _: &gpui_kit::component::input::IndentInline, window, cx| {
                    this.commit_row_rename(cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                }))
                .child(Input::new(st).xsmall().map(noshape_ui::name_field))
                .into_any_element()
        })
    }

    /// Shift+N: rename the selected instance; a selected mate feature's row is renamed only from its menu (live
    /// asm-feel3-1118: F2 and Shift+N on it do nothing).
    pub(super) fn rename_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // (live2 hm1222-userflow5 s188, both takes: a mate's row too.)
        if let Some(id) = self.selected_mate {
            self.start_row_rename(RenameRow::Feature(id), window, cx);
        } else if let Some(&id) = self.selected.first() {
            self.start_row_rename(RenameRow::Instance(id), window, cx);
        }
    }

    // ------------------------------------------------------------ mate positions

    /// Mate context menu > Reset: back to the mate's home position (all of
    /// its free values zero), other mates enforced.
    pub(super) fn reset_mate(&mut self, id: MateId, cx: &mut Context<Self>) {
        let Some(m) = self.assembly(cx).and_then(|a| a.mate(id).cloned()) else { return };
        if matches!(m.mate_type, MateType::Fastened | MateType::Tangent | MateType::Width) {
            return;
        }
        let solved = self.result.prepared.solve(&SolveOptions { locks: vec![(id, [0.0; 4])], ..Default::default() });
        // Already at its home position: nothing moves, no history step (live asm-mate-menu-reset).
        let moved = solved.placements.iter().any(|(i, p)| self.result.solved.placement(*i).is_none_or(|q| (0..3).any(|k| (p.translation[k] - q.translation[k]).abs() > 1e-9) || (0..4).any(|k| (p.rotation[k] - q.rotation[k]).abs() > 1e-9)));
        if !moved {
            self.message = Some((false, "Resetting mates had no effect.".into()));
            cx.notify();
            return;
        }
        self.apply_solved(solved, cx);
        self.edit(&format!("Reset : {}", m.name), cx, |_| {});
    }

    /// Mate context menu > Apply limit position > Min/Max: move the mate to
    /// the limit of one degree of freedom (the others stay where they are).
    pub(super) fn apply_limit_position(&mut self, id: MateId, key: &'static str, max: bool, cx: &mut Context<Self>) {
        let Some(m) = self.assembly(cx).and_then(|a| a.mate(id).cloned()) else { return };
        if self.result.mates.iter().any(|s| s.id == id && !s.ok) {
            self.message = Some((true, "Mates with errors cannot be applied.".into()));
            cx.notify();
            return;
        }
        let units = self.units(cx);
        let Some(ix) = noshape_model::assembly::eval::limit_index(key) else { return };
        let Some(l) = m.limits.iter().find(|(k, _)| k == key).map(|(_, l)| l.clone()) else { return };
        let dim = if ix == 0 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let e = if max { l.max } else { l.min };
        let Some(v) = e.and_then(|e| noshape_units::evaluate_as(&e.text, dim, &units, &noshape_units::EmptyScope).ok()).map(|q| q.value) else {
            self.message = Some((true, "Unable to apply limit".into()));
            cx.notify();
            return;
        };
        let solved = self.result.prepared.solve(&SolveOptions { hold_values: vec![(id, ix, v)], ..Default::default() });
        self.apply_solved(solved, cx);
        self.edit(&format!("Apply limit position : {}", m.name), cx, |_| {});
        self.message = Some((false, format!("{} has been applied to {}", noshape_model::assembly::eval::limit_label(key, max), m.name)));
        cx.notify();
    }

    // ------------------------------------------------------------ context menus

    /// The window with the version of the document `key` refers to and the tab referred to; the message says when it
    /// can't be opened.
    fn linked_window(&mut self, key: &str, cx: &mut Context<Self>) -> Option<(gpui_kit::AnyWindowHandle, Option<TabId>)> {
        use noshape_model::assembly::eval::ExternalStudios as _;
        let r = crate::derived::ExternalRef::parse(key)?;
        match crate::assembly_hooks::open_version_window(r.path, r.microversion, self.gpu.clone(), cx) {
            Ok(handle) => Some((handle, AppExternal.studio(key).map(|(_, tab)| tab))),
            Err(e) => {
                self.message = Some((true, format!("The linked document could not be opened: {e:#}")));
                cx.notify();
                None
            }
        }
    }

    /// Open linked document: the referenced version of `key`'s document, on the referenced tab.
    pub(super) fn open_linked_document(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some((handle, Some(tab))) = self.linked_window(key, cx) else { return };
        let _ = handle.update(cx, |_, window, cx| window.defer(cx, move |window, cx| crate::actions::request_activate_tab(tab, window, cx)));
    }

    /// Instance context menu, in Onshape's order: the Instances list row
    /// menu, or (`graphics`) the menu of the selected instances in the
    /// graphics area (live Onshape, 2026-10-18).
    pub(super) fn instance_menu(&self, top: InstanceId, graphics: bool, cx: &App) -> Vec<MenuEntry> {
        let m = self.full_instance_menu(top, graphics, cx);
        // Live2 fields.json contextMenus.mixedSelection: instances with a mate selected too get a reduced menu.
        if !graphics && self.selected_mate.is_some() && !self.selected.is_empty() {
            const MIXED: [&str; 16] = [
                "Hide",
                "Hide other instances",
                "Hide all instances",
                "Isolate…",
                "Make transparent…",
                "Use best available tessellation",
                "Check interference…",
                "Show mates",
                "Hide mates",
                "Replace instances…",
                "Move to new subassembly",
                "Change to version…",
                "Release…",
                "Zoom to selection",
                "Create empty subassembly",
                "Clear selection",
            ];
            let mut out = only(m, &MIXED);
            if !out.iter().any(|e| matches!(e, MenuEntry::Item { label, .. } if label == "Clear selection")) {
                out.push(MenuEntry::Item {
                    label: "Clear selection".into(),
                    icon: None,
                    disabled: false,
                    act: std::rc::Rc::new(|t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| {
                        t.clear_selection();
                        t.refresh_scene(false, cx);
                    }),
                });
            }
            return out;
        }
        // Edit standard content leaves these (live hm1231-asm-mystd13, -stdupd2).
        if self.ui.std.editing.is_some() {
            const EDITING: [&str; 19] = [
                "Properties…",
                "Instance properties…",
                "Show",
                "Hide",
                "Show all instances",
                "Hide other instances",
                "Hide all instances",
                "Show center of mass",
                "Hide center of mass",
                "Isolate…",
                "Make transparent…",
                "Fix",
                "Unfix",
                "Export…",
                "Zoom to selection",
                "Use best available tessellation",
                "Use automatic tessellation setting",
                "Show mates",
                "Hide mates",
            ];
            return only(m, &EDITING);
        }
        // Beside Insert or a dialog with nothing picked (live hm0101-asm-mateemenu, -hidebeside2; a pick:
        // hm0101-asm-matepicked).
        let nothing_picked = if self.mate.is_some() {
            self.new_mate(cx).is_some_and(|d| d.slots().iter().all(Option::is_none))
        } else {
            self.mc.as_ref().is_some_and(|m| m.on.is_none())
                || self.ui.group.as_ref().is_some_and(|(_, instances)| instances.is_empty())
                || self.relation.as_ref().is_some_and(|r| r.a.is_none() && r.b.is_none())
                || self.pattern.as_ref().is_some_and(|p| p.seeds.is_empty())
        };
        if !graphics && (nothing_picked || self.insert_open) {
            const BESIDE_A_DIALOG: [&str; 23] = [
                "Properties…",
                "Instance properties…",
                "Exit isolate",
                "Show",
                "Hide",
                "Show all instances",
                "Hide other instances",
                "Hide all instances",
                "Show center of mass",
                "Hide center of mass",
                "Isolate…",
                "Make transparent…",
                "Fix",
                "Unfix",
                "Use best available tessellation",
                "Use automatic tessellation setting",
                "Show mates",
                "Hide mates",
                "Add mate connector to instance origin…",
                "Switch to …",
                "Export…",
                "Zoom to selection",
                "Create Drawing of …",
            ];
            let mut out = only(m, &BESIDE_A_DIALOG);
            if self.pattern.is_some() {
                out.retain(|e| !matches!(e, MenuEntry::Item { label, .. } if label == "Add mate connector to instance origin…"));
            }
            return out;
        }
        // Beside a mate opened again, its connectors selected (same take).
        if !graphics && self.mate.is_some() {
            const BESIDE_A_PICKED_MATE: [&str; 13] = [
                "Exit isolate",
                "Show",
                "Hide",
                "Show all instances",
                "Hide other instances",
                "Hide all instances",
                "Isolate…",
                "Make transparent…",
                "Use best available tessellation",
                "Use automatic tessellation setting",
                "Show mates",
                "Hide mates",
                "Add mate connector to instance origin…",
            ];
            let mut out = only(m, &BESIDE_A_PICKED_MATE);
            // Its two Hide rows take the mate connectors along (live hm0101-asm-hideothers).
            let row = |key: &str, of: &str| crate::i18n::template(key, &[("label", of)]);
            for (key, desc, keep) in [
                ("Hide other __label__", "Hide other instances and mate connectors", self.targets(Some(top))),
                ("Hide all __label__", "Hide all instances and mate connectors", Vec::new()),
            ] {
                let was = row(key, "instances");
                if let Some(e) = out.iter_mut().find(|e| matches!(e, MenuEntry::Item { label, .. } if *label == was)) {
                    *e = item(row(key, "instances and mate connectors"), move |t, _, cx| t.hide_others_and_connectors(desc, keep.clone(), cx));
                }
            }
            let after = out.iter().rposition(|e| matches!(e, MenuEntry::Item { label, .. } if matches!(label.as_str(), "Hide" | "Make transparent…")));
            out.insert(after.map_or(0, |i| i + 1), icon_item("Section view…", "section-view-3d", |t, w, cx| t.toggle_section(w, cx)));
            out.push(item("Zoom to selection", move |t, _, cx| t.zoom_to_instances(vec![top], cx)));
            return out;
        }
        // Live 1723: a pattern's copy row has a cut-down menu: no center of
        // mass, dynamic suppression, mates, in-context, replace, subassembly,
        // version, folder or Delete items.
        if graphics || self.assembly(cx).is_none_or(|a| a.generated_by(top).is_none()) {
            return m;
        }
        const NOT_ON_COPIES: [&str; 13] = [
            "Show center of mass",
            "Hide center of mass",
            "Show mates",
            "Hide mates",
            "Edit in context",
            "Replace instances…",
            "Move to new subassembly",
            "Change to version…",
            "Add selection to folder…",
            "Create empty subassembly",
            "Delete",
            "Check interference…",
            "Configure suppression",
        ];
        m.into_iter()
            .filter(|e| match e {
                MenuEntry::Item { label, .. } => !NOT_ON_COPIES.contains(&label.as_str()),
                MenuEntry::Sub { label, .. } => !matches!(label.as_str(), "Dynamic suppression" | "Edit in context" | "Update context" | "Set as primary instance"),
                MenuEntry::Sep => true,
            })
            .collect()
    }

    fn full_instance_menu(&self, top: InstanceId, graphics: bool, cx: &App) -> Vec<MenuEntry> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let Some(inst) = asm.instance(top).cloned() else { return vec![] };
        if matches!(inst.source, InstanceSource::DerivedMirror { .. }) {
            return self.derived_mirror_menu(&inst);
        }
        let targets = self.targets(Some(top));
        let multi = targets.len() > 1;
        // The user's own standard content: like the app's it has no context, origin connector, reference or drawing entries
        // (live hm1231-asm-mystd12).
        let own_standard = self.own_standard_content(&inst).is_some();
        // Dynamically suppressed counts as suppressed (live asm-menu-edit-dynamic-suppression).
        let (fixed, hidden, suppressed) = (inst.fixed, inst.hidden, inst.suppressed || self.result.node(&[inst.id]).is_some_and(|n| n.suppressed));
        let is_asm = matches!(inst.source, InstanceSource::Assembly { .. }) || self.linked_assembly(top).is_some();
        let isolating = self.isolate.is_some() || self.ui.transparent.is_some();
        let name = inst.name.clone();
        let off_part = graphics && self.ui.menu_off_part;
        let on_triad = graphics && self.ui.menu_on_triad;
        let on_ring = on_triad && self.ui.menu_on_ring;
        // The face, edge or vertex under the pointer as the menu opens (the menu's items run after it moved).
        let pick = self.hover.clone().filter(|t| graphics && matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex));
        let mut m: Vec<MenuEntry> = Vec::new();
        // Properties (list only): the part's metadata and the instance's own. A whole Part Studio's Edit… comes first
        // (live hm1227-asm-rigid-edit3).
        if !graphics && !multi {
            if noshape_ops::assembly::is_whole_part_studio(&inst.source) {
                m.push(item("Edit…", move |t, w, cx| t.open_edit_part_studio(top, w, cx)));
            }
            if matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::Assembly { .. } | InstanceSource::PartStudio { .. } | InstanceSource::Standard { .. } | InstanceSource::External { body: Some(_), .. }) || is_asm {
                m.push(item("Properties…", move |t, w, cx| t.open_instance_metadata(top, w, cx)));
            }
            m.push(item("Instance properties…", move |t, w, cx| t.open_instance_properties(top, w, cx)));
        }
        // Live (asm-menu-exit-isolate): Exit isolate after the properties, the visibility group's first.
        if isolating {
            m.push(item("Exit isolate", |t, _, cx| {
                t.exit_isolate(cx);
            }));
        }
        m.push(MenuEntry::Sep);
        // Visibility group. Live (asm-instance-hide-show): a hidden instance has Show · Show all instances; a suppressed
        // one (asm-instance-suppress-unsuppress) no center of mass, Isolate or Make transparent; isolating, no Isolate
        // or Make transparent.
        let tg = targets.clone();
        m.push(icon_item(if hidden { "Show" } else { "Hide" }, "eye-off", move |t, _, cx| t.set_hidden(tg.clone(), !hidden, cx)));
        if hidden {
            m.push(item("Show all instances", |t, _, cx| t.show_all_instances(cx)));
        } else {
            let tg = targets.clone();
            m.push(item(crate::i18n::template("Hide other __label__", &[("label", "instances")]), move |t, _, cx| t.hide_other_instances(tg.clone(), cx)));
            m.push(item(crate::i18n::template("Hide all __label__", &[("label", "instances")]), |t, _, cx| t.hide_all_instances(cx)));
        }
        if !suppressed {
            let tg = targets.clone();
            let com_on = self.ui.com_ids.as_ref().is_some_and(|c| *c == targets);
            m.push(icon_item(if com_on { "Hide center of mass" } else { "Show center of mass" }, "com-indicator", move |t, _, cx| t.toggle_center_of_mass(tg.clone(), cx)));
        }
        if !suppressed && !isolating {
            let tg = targets.clone();
            m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, tg.clone(), cx)));
            let tg = targets.clone();
            m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, tg.clone(), cx)));
        }
        // Not on a curved face other than a cylinder's, as the Part Studio's (live asm-rmb-spline-face: none on the spline face).
        let curved = pick.as_ref().is_some_and(|t| t.kind == PickKind::Face && self.face_is(t, noshape_model::assembly::standard::planar_face) == Some(false));
        if graphics && !off_part && !(curved && pick.as_ref().and_then(|t| self.face_is(t, noshape_model::assembly::standard::cylinder_face)) != Some(true)) {
            m.push(icon_item("Section view…", "section-view-3d", |t, w, cx| t.toggle_section(w, cx)));
        }
        let tg = targets.clone();
        if inst.unsuppressed_if.is_some() && !multi {
            // Suppressed with an expression (live assembly/142): Unsuppress
            // (drops the expression) and Edit dynamic suppression ▸ Edit expression… / Remove expression.
            m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Instance(top), true));
        } else {
            let sup = if suppressed { "Unsuppress" } else { "Suppress" };
            m.push(item(if graphics { format!("{sup} {name}") } else { sup.to_string() }, move |t, _, cx| t.set_suppressed(tg.clone(), !suppressed, cx)));
            // Dynamic suppression ▸ Add expression… (live2 fields.json: for two instances too, all of them).
            if !graphics {
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Instance(top), false));
            }
        }
        // Live (assembly/538, audit 1943 (2)): a subassembly's menu has no Fix.
        if !is_asm {
            let tg = targets.clone();
            m.push(icon_item(if fixed { "Unfix" } else { "Fix" }, "fix-instance", move |t, _, cx| t.set_fixed(tg.clone(), !fixed, cx)));
        }
        // Use best available tessellation (finest meshes for these instances).
        let best = inst.best_tessellation;
        let tg = targets.clone();
        m.push(item(if best { "Use automatic tessellation setting" } else { "Use best available tessellation" }, move |t, _, cx| t.set_best_tessellation(tg.clone(), !best, cx)));
        // Live (behaviours "qa4 S2" instance menu, "skb sc stack" (7);
        // locales/de-menu-long-asm-instance-*): with mates, "Show mates" and
        // "Hide mates" follow Use best available tessellation in both menus
        // (they show / hide the selected instances' mates).
        // Live2 fields.json (two instances): Check interference… then, past a rule, Show mates / Hide mates.
        if is_asm || multi {
            let tg = targets.clone();
            m.push(item("Check interference…", move |t, _, cx| t.open_interference_with(tg.clone(), cx)));
        }
        // (A Group holds its instances as a mate does: live asm-group-hide-instances s14.)
        let grouped = asm.groups.iter().filter(|g| g.instances.iter().any(|i| targets.contains(i))).map(|g| g.id);
        // A new mate counts as a mate of the instances picked for it (live hm0101-asm-matesmenu).
        let made = self.new_mate(cx).filter(|d| d.slots().iter().flatten().any(|c| targets.contains(&c.instance))).map(|d| d.id);
        let mates: Vec<MateId> = asm.mates.iter().filter(|mt| mt.instances().iter().any(|i| targets.contains(i))).map(|mt| mt.id).chain(grouped).chain(made).collect();
        if !mates.is_empty() {
            if multi {
                m.push(MenuEntry::Sep);
            }
            let ids = mates.clone();
            m.push(item("Show mates", move |t, _, cx| t.set_mates_hidden(ids.clone(), false, cx)));
            m.push(item("Hide mates", move |t, _, cx| t.set_mates_hidden(mates.clone(), true, cx)));
        }
        m.push(MenuEntry::Sep);
        let tg = targets.clone();
        let copy_label = if multi { format!("Copy {} items", targets.len()) } else { format!("Copy {name}") };
        let copy = icon_item(copy_label, "copy", move |t, _, cx| {
            t.selected = tg.clone();
            t.copy_selection(cx);
        });
        let drawing = self.instance_drawing_entry(&inst, multi || own_standard);
        let tg = targets.clone();
        // Live (menus/rmb-asm-two-instances-selected, rmb-asm-list-instance): no icon.
        let export = item("Export…", move |t, w, cx| t.open_asm_export(Some(tg.clone()), w, cx));
        // Edit group: mate connector, replace, switch to the source.
        let mut edit: Vec<MenuEntry> = Vec::new();
        // Graphics (live rmb-asm-two-instances-selected): Edit in context,
        // Find in instance list, Add mate connector…, Replace…, Switch to….
        // Another document's part (live 2464): Edit in context opens that document, unless the reference is pinned.
        if !multi && !suppressed && !own_standard && matches!(inst.source, InstanceSource::External { body: Some(_), .. }) && !asm.pinned_references.contains(&top) {
            edit.push(item("Edit in context", move |t, _, cx| t.edit_in_context(top, cx)));
        }
        if !multi && !suppressed && matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::PartStudio { .. }) {
            // With contexts already in the Part Studio: pick one or Create
            // new context; Update context ▸ re-snapshots one (help:
            // Modeling in context).
            let studio = inst.source.studio();
            let contexts = studio.map(|s| self.contexts_in(s, cx)).unwrap_or_default();
            let mine = self.instance_contexts(top, cx);
            if contexts.is_empty() {
                edit.push(item("Edit in context", move |t, _, cx| t.edit_in_context(top, cx)));
            } else if let Some(studio) = studio {
                // Live 513–518: Edit in context ▸ [Edit Context 1 | Create new
                // context]; Update context ▸ [• Context 1] (dot = update
                // available); on other instances of the part, Set as primary
                // instance ▸ [Context 1].
                let mut sub: Vec<MenuEntry> = contexts.iter().map(|(id, name)| {
                    let id = *id;
                    item(format!("Edit {name}"), move |t, _, cx| t.edit_in_context_with(top, Some(id), cx))
                }).collect();
                sub.push(item("Create new context", move |t, _, cx| t.edit_in_context_with(top, None, cx)));
                edit.push(MenuEntry::Sub { label: "Edit in context".into(), children: sub });
                let upd: Vec<MenuEntry> = contexts.iter().map(|(id, name)| {
                    let id = *id;
                    let stale = mine.iter().any(|c| c.1 == id && c.4);
                    item(if stale { format!("• {name}") } else { name.clone() }, move |t, _, cx| t.update_context(top, studio, id, cx))
                }).collect();
                edit.push(MenuEntry::Sub { label: "Update context".into(), children: upd });
                let not_primary: Vec<MenuEntry> = mine.iter().filter(|c| !c.3).map(|c| {
                    let id = c.1;
                    item(c.2.clone(), move |t, _, cx| t.set_primary_instance(top, studio, id, cx))
                }).collect();
                if !not_primary.is_empty() {
                    edit.push(MenuEntry::Sub { label: "Set as primary instance".into(), children: not_primary });
                }
            }
        }
        // Live (asm-face-menu-find-in-instance-list): the right-clicked face is selected, its row shown.
        if graphics && !off_part && (!on_triad || on_ring) {
            let pick = pick.clone();
            edit.push(item("Find in instance list", move |t, _, cx| {
                match pick.clone() {
                    Some(p) => {
                        t.clear_selection();
                        t.select_entity(p);
                    }
                    None => t.selected = vec![top],
                }
                t.ui.scroll_to_selection = true;
                t.refresh_scene(false, cx);
            }));
        }
        // (Not on standard content: live asm-standard-content-edit-instance.)
        if !multi && !own_standard && !matches!(inst.source, InstanceSource::Standard { .. }) {
            edit.push(icon_item("Add mate connector to instance origin…", "add-mate-connector", move |t, w, cx| t.mc_at_instance_origin(top, w, cx)));
        }
        if !suppressed {
            edit.push(item(
                match (graphics, multi) {
                    (true, true) => format!("Replace {} instances…", targets.len()),
                    // Live2 fields.json: the list's two-instance menu says "Replace instances…".
                    (false, true) => "Replace instances…".to_string(),
                    (true, false) => format!("Replace {name}…"),
                    (false, false) => "Replace instances…".to_string(),
                },
                move |t, _, cx| t.open_replace(top, cx),
            ));
        }
        let switch_tab = match &inst.source {
            InstanceSource::Assembly { assembly, .. } => Some(*assembly),
            other => other.studio(),
        };
        if let Some(tab) = switch_tab.filter(|_| !multi)
            && let Some(tname) = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone())
        {
            let part = match &inst.source {
                InstanceSource::Part { body, .. } => Some(body.clone()),
                _ => None,
            };
            edit.push(icon_item(format!("Switch to {tname}"), if is_asm { "assembly" } else { "part-studio" }, move |_, _, cx| match &part {
                Some(body) => cx.emit(AssemblyViewEvent::ShowPart(tab, body.clone())),
                None => cx.emit(AssemblyViewEvent::ActivateTab(tab)),
            }));
            // Live (Professional, asm-triad-move-to-origin-free): the graphics menu has a part's Where used after
            // Switch to; the list's has Where used… after Export… (live Pro asm-menu-release 11-19).
            if graphics && let InstanceSource::Part { body, .. } = &inst.source {
                let pname = inst.name.rsplit_once(" <").map_or(inst.name.as_str(), |(n, _)| n).to_string();
                let body = body.clone();
                edit.push(icon_item(format!("Where used for {pname}…"), "menu-where-used", move |_, _, cx| cx.emit(AssemblyViewEvent::WhereUsed(tab, body.clone()))));
            }
        }
        // From another document: "Open linked document" (bundle `switchToImageOwner`), opening the referenced version;
        // live (asm-menu-open-linked-document) lists it after the version row.
        let mut open_linked = None;
        // Its part's "Where used…" after Export… (live2 context-create-version-update, Professional): in the linked
        // document, as the Part Studio's own.
        let mut where_used = None;
        if !multi
            && let Some(key) = inst.source.external_key().map(|k| k.to_string())
            && let Some(linked) = crate::derived::ExternalRef::parse(&key)
        {
            if !own_standard && let InstanceSource::External { body: Some(body), .. } = &inst.source {
                let (key, body) = (key.clone(), body.clone());
                where_used = Some(item("Where used…", move |this, _, cx| {
                    let Some((handle, Some(tab))) = this.linked_window(&key, cx) else { return };
                    let body = body.clone();
                    let _ = handle.update(cx, |_, window, cx| window.defer(cx, move |window, cx| crate::actions::request_where_used(tab, body, window, cx)));
                }));
            } else if !graphics && matches!(inst.source, InstanceSource::External { body: None, .. }) {
                // Another document's assembly: in this window, by its name (live2 hm1228-asm-linkedsub-used).
                let name = inst.name.rsplit_once(" <").map_or(inst.name.as_str(), |(n, _)| n).to_string();
                where_used = Some(item("Where used…", move |_, _, cx| cx.emit(AssemblyViewEvent::WhereUsedLinked(linked.clone(), name.clone()))));
            }
            open_linked = Some(item("Open linked document", move |this, _, cx| this.open_linked_document(&key, cx)));
        }
        // The graphics menu: after Replace…, as live workflow 40 (a linked document's Part 1 <1>: Open linked
        // document, Where used for Part 1…).
        if graphics {
            edit.extend(open_linked.take());
            if let Some(wu) = where_used.take() {
                let pname = inst.name.rsplit_once(" <").map_or(inst.name.as_str(), |(n, _)| n).to_string();
                edit.push(match wu {
                    MenuEntry::Item { act, .. } => MenuEntry::Item { label: format!("Where used for {pname}…"), icon: Some("menu-where-used"), disabled: false, act },
                    other => other,
                });
            }
        }
        // A configured assembly: "Configure suppression" (live 199).
        if !multi && self.can_configure_suppression(top, cx) {
            edit.push(item("Configure suppression", move |t, _, cx| t.configure_instance_suppression(top, cx)));
        }
        edit.extend(self.instance_source_entries(&inst, multi, cx));
        if graphics {
            m.push(copy);
            m.push(MenuEntry::Sep);
            m.extend(drawing);
            let tab = self.tab;
            let aname = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
            m.push(icon_item(format!("Create Drawing of {aname}…"), "menu-create-drawing", move |_, w, cx| {
                let source = Some(noshape_model::drawing::create::DrawingSource { tab, part: None, config: ConfigValues::default(), sketch: None, flat: false });
                crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(aname.clone()) }, w, cx);
            }));
            m.push(export);
            m.push(MenuEntry::Sep);
            m.extend(edit);
            m.push(MenuEntry::Sep);
            // Live sel-17: Clear selection | Select other… in one group (no
            // Clear selection on an unselected instance with nothing selected).
            if !self.selected.is_empty() || !self.ui.entity_sel.is_empty() {
                m.push(item("Clear selection", |t, _, cx| {
                    t.clear_selection();
                    t.refresh_scene(false, cx);
                }));
            }
            let at = pick.clone();
            m.push(item("Select other…", move |t, _, cx| t.select_other_at(at.clone(), cx)));
            m.push(MenuEntry::Sep);
            // Live (menus/rmb-asm-two-instances-selected): the view items have no icons.
            m.push(item("Zoom to fit", |t, _, cx| t.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx))));
            let tg = targets.clone();
            m.push(item("Zoom to selection", move |t, _, cx| t.zoom_to_instances(tg.clone(), cx)));
            // A face under the pointer; on the triad, else the selected face under it (a ring just off the face too, live
            // asm-triad-rotate-90, -rotate-180).
            // A planar face only (live asm-rmb-spline-face).
            let normal = if curved { None } else { self.hovered_face_normal(cx).or_else(|| on_triad.then(|| self.selected_face_normal(cx)).flatten()) };
            if let Some((forward, up)) = normal {
                m.push(item("View normal to", move |t, _, cx| t.viewport.update(cx, |vp, cx| vp.animate_to_direction(forward, up, cx))));
            }
            m.push(MenuEntry::Sep);
            let tg = targets;
            m.push(icon_item(if multi { "Delete".to_string() } else { format!("Delete {name}") }, "delete", move |t, _, cx| t.delete_instances(tg.clone(), cx)));
            return m;
        }
        m.push(MenuEntry::Sep);
        m.extend(edit);
        m.push(MenuEntry::Sep);
        m.push(copy);
        m.push(MenuEntry::Sep);
        let tg = targets.clone();
        m.push(item("Move to new subassembly", move |t, w, cx| t.move_to_new_subassembly(tg.clone(), w, cx)));
        if is_asm {
            let tg: Vec<InstanceId> = targets.iter().copied().filter(|id| asm.instance(*id).is_some_and(|i| matches!(i.source, InstanceSource::Assembly { .. }))).collect();
            // Not another document's assembly (live hm1227-asm-updnest2).
            if !tg.is_empty() {
                m.push(item("Dissolve subassembly", move |t, _, cx| t.dissolve_subassemblies(tg.clone(), cx)));
            }
        }
        // (A subassembly of this document too: live asm-menu-dissolve-subassembly.)
        if !own_standard && matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::PartStudio { .. } | InstanceSource::Assembly { .. } | InstanceSource::External { .. }) {
            let tg = targets.clone();
            // Another document's: "Update linked document…", also once it is up to date (live 2464; it opens the
            // Reference manager).
            let other = inst.source.external_key().is_some();
            let open = move |t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| t.open_reference_manager(Some(tg.clone()), cx);
            m.push(if other { icon_item("Update linked document…", "change-version", open) } else { icon_item("Change to version…", "change-version", open) });
        }
        m.extend(open_linked);
        // Live 2464: Pin reference (no dialog, no toast); pinned, "Unpin reference" and no Edit in context.
        if !multi && !own_standard && inst.source.external_key().is_some() {
            let pinned = asm.pinned_references.contains(&top);
            let pin = move |t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| {
                t.edit(noshape_ops::assembly::pin_reference_description(!pinned), cx, |a| noshape_ops::assembly::set_reference_pinned(a, top, !pinned));
            };
            m.push(if pinned { item("Unpin reference", pin) } else { item("Pin reference", pin) });
        }
        // Live (asm-instance-suppress-unsuppress): no Export… or Zoom to selection on a suppressed instance.
        // Live Pro (asm-menu-release 11-19, managed workflows on): a part's Where used… and Revision history… after
        // Export…, and no Release… (the Free plan's Release… [Upgrade] was an upsell).
        let part = match &inst.source {
            InstanceSource::Part { studio, body, .. } if !multi => Some((*studio, body.clone())),
            _ => None,
        };
        // A suppressed one keeps Where used… (live asm-everyday-1125).
        if !suppressed {
            m.push(export);
        }
        if let Some((studio, _)) = part.clone() {
            where_used = Some(item("Where used…", move |_, _, cx| cx.emit(AssemblyViewEvent::WhereUsedTab(studio))));
        }
        // A subassembly of this document's too (live Pro asm-menu-unlock 11-26).
        if let InstanceSource::Assembly { assembly, .. } = &inst.source
            && !multi
        {
            let a = *assembly;
            where_used = Some(item("Where used…", move |_, _, cx| cx.emit(AssemblyViewEvent::WhereUsedTab(a))));
        }
        m.extend(where_used);
        if let Some((studio, body)) = part.filter(|_| noshape_ops::release_settings::managed_workflows()) {
            m.push(item("Revision history…", move |t, w, cx| crate::assembly_hooks::open_part_revision_history(t.doc.clone(), studio, body.clone(), w, cx)));
        }
        m.push(MenuEntry::Sep);
        let tg = targets.clone();
        if !suppressed {
            m.push(item("Zoom to selection", move |t, _, cx| t.zoom_to_instances(tg.clone(), cx)));
        }
        m.push(MenuEntry::Sep);
        m.extend(drawing);
        m.push(MenuEntry::Sep);
        let tg = targets.clone();
        m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_instances(tg.clone(), w, cx)));
        // (Standard content's row expands to its part in live: Expand / Collapse there too.)
        let has_children = self.result.node(&[top]).is_some_and(|n| !n.children.is_empty()) || self.assembly(cx).and_then(|a| a.instance(top)).is_some_and(|i| matches!(i.source, InstanceSource::Standard { .. }));
        if has_children {
            m.push(MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.expanded.insert(vec![top]);
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| t.expand_all(true, cx)),
                ],
            });
            m.push(MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.expanded.retain(|p| p[0] != top);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| t.expand_all(false, cx)),
                ],
            });
        }
        m.push(item("Create empty subassembly", |t, _, cx| t.create_empty_subassembly(cx)));
        // Before Delete with the row's instance selected (live2 fields.json, two of them; cfg29-asm-change-configuration, one).
        if multi || self.selected.contains(&top) {
            m.push(item("Clear selection", |t, _, cx| {
                t.clear_selection();
                t.refresh_scene(false, cx);
            }));
        }
        m.push(MenuEntry::Sep);
        let tg = targets;
        m.push(icon_item("Delete", "delete", move |t, _, cx| t.delete_instances(tg.clone(), cx)));
        m
    }

    /// "Create Drawing of <part>…" for the part (or subassembly) an instance shows.
    fn instance_drawing_entry(&self, inst: &Instance, multi: bool) -> Option<MenuEntry> {
        if multi {
            return None;
        }
        // The part's own name (the instance name without " <n>").
        let base = inst.name.rsplit_once(" <").map(|(b, _)| b.to_string()).unwrap_or_else(|| inst.name.clone());
        let (tab, part, config) = match &inst.source {
            InstanceSource::Part { studio, body, config } => (*studio, Some(body.clone()), config.clone()),
            InstanceSource::PartStudio { studio, config } => (*studio, None, config.clone()),
            InstanceSource::Assembly { assembly, .. } => (*assembly, None, ConfigValues::default()),
            // Another document's part or assembly (live 2464, hm1227-asm-updnest2): the drawing is made here, on that
            // version.
            InstanceSource::External { key, body, .. } => {
                let r = crate::derived::ExternalRef::parse(key)?;
                let tab = crate::derived::external_tab(key)?;
                if !matches!(tab.content, TabContent::PartStudio(_) | TabContent::Assembly(_)) {
                    return None;
                }
                let (key, part, tab) = (key.clone(), body.clone(), tab.id);
                return Some(icon_item(format!("Create Drawing of {base}…"), "menu-create-drawing", move |_, w, cx| {
                    let info = crate::derived::external_doc_info(&r.path).ok();
                    let version = info.as_ref().and_then(|i| i.versions.iter().find(|v| v.microversion == r.microversion && v.label != "Current state")).map(|v| v.label.clone()).unwrap_or_else(|| "Main".into());
                    let label = format!("{} {version}", info.map(|i| i.name).unwrap_or_default());
                    let external = crate::drawing_create::ExternalSource { key: key.clone(), tab, part: part.clone(), label };
                    crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: Some(external), source: None, name: Some(base.clone()) }, w, cx);
                }));
            }
            _ => return None,
        };
        Some(icon_item(format!("Create Drawing of {base}…"), "menu-create-drawing", move |_, w, cx| {
            let source = Some(noshape_model::drawing::create::DrawingSource { tab, part: part.clone(), config: config.clone(), sketch: None, flat: false });
            crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(base.clone()) }, w, cx);
        }))
    }

    /// The named positions a subassembly instance can lock to (key, name); `None`: not a subassembly.
    pub(super) fn lock_positions(&self, inst: &Instance, cx: &App) -> Option<Vec<(String, String)>> {
        let list = |a: &Assembly| a.named_positions.iter().map(|n| (n.key().to_string(), n.name.clone())).collect();
        match &inst.source {
            InstanceSource::Assembly { assembly, .. } => Some(match self.doc.read(cx).session.doc.tab(*assembly).map(|t| &t.content) {
                Some(TabContent::Assembly(a)) => list(a),
                _ => vec![],
            }),
            // Another document's Assembly: its named positions there.
            _ => self.linked_assembly(inst.id).map(|(_, a)| list(&a)),
        }
    }

    /// The name of the position a lock follows now.
    pub(super) fn lock_position_name(&self, id: InstanceId, lock: &SubassemblyLock, cx: &App) -> Option<String> {
        let SubassemblyLock::Named(key) = lock else { return None };
        self.lock_positions(self.assembly(cx)?.instance(id)?, cx)?.into_iter().find(|(k, _)| k == key).map(|(_, n)| n)
    }

    /// The lock icon's tooltip; it stays with its position deleted (live hm1226-lock-deleted, two takes).
    pub(super) fn lock_tip(&self, id: InstanceId, lock: &SubassemblyLock, cx: &App) -> String {
        match (lock, self.lock_position_name(id, lock, cx)) {
            (SubassemblyLock::Named(_), Some(name)) => format!("Locked at named position {name}"),
            (SubassemblyLock::Named(_), None) => "Named position not found.".to_string(),
            _ => "Locked at current position".to_string(),
        }
    }

    /// Source-specific instance entries: Lock/follow position (subassemblies),
    /// Edit standard content, Change configuration.
    fn instance_source_entries(&self, inst: &Instance, multi: bool, cx: &App) -> Vec<MenuEntry> {
        let mut m = Vec::new();
        let top = inst.id;
        let sub_positions = self.lock_positions(inst, cx);
        if let (false, Some(names)) = (multi, sub_positions) {
            // Live 2027: Add to named positions… (no dialog: a column of the Named positions table).
            m.push(item("Add to named positions…", move |t, _, cx| t.add_to_named_positions(top, cx)));
            // Live 2027: [Unlock, when locked] · Lock/follow position to… ▸ Lock current position | ─ | "<sub>
            // <named position>" each, the one it follows ticked.
            let cur = inst.lock.clone();
            if !cur.is_flexible() {
                m.push(item("Unlock", move |t, _, cx| t.set_sub_lock(top, SubassemblyLock::Flexible, cx)));
            }
            let mut children = vec![MenuEntry::Item {
                label: if cur == SubassemblyLock::Current { "✓ Lock current position".into() } else { "Lock current position".into() },
                icon: None,
                disabled: false,
                act: Rc::new(move |t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| t.set_sub_lock(top, SubassemblyLock::Current, cx)),
            }];
            if !names.is_empty() {
                children.push(MenuEntry::Sep);
            }
            // (The subassembly's name: its instance's without " <n>".)
            let sub = inst.name.rsplit_once(" <").map_or(inst.name.as_str(), |(b, _)| b).to_string();
            for (key, n) in names {
                let on = cur == SubassemblyLock::Named(key.clone());
                let label = format!("{sub} {n}");
                children.push(item(if on { format!("✓ {label}") } else { label }, move |t, _, cx| t.set_sub_lock(top, SubassemblyLock::Named(key.clone()), cx)));
            }
            m.push(MenuEntry::Sub { label: "Lock/follow position to…".into(), children });
        }
        let own = self.own_standard_content(inst).is_some();
        if own || matches!(inst.source, InstanceSource::Standard { .. }) {
            m.push(icon_item("Edit standard content instance…", "standard-content", move |t, _, cx| if own { t.edit_own_standard(top, cx) } else { t.edit_standard_instance(top, cx) }));
            // Live asm-standard-content-edit-instance: both selections follow it.
            if !multi {
                m.push(item("Select instances with same configuration", move |t, _, cx| t.select_same_configuration(top, false, cx)));
                m.push(item("Select instances with same part and same configuration", move |t, _, cx| t.select_same_configuration(top, true, cx)));
            }
        }
        // Change configuration…: only for a configured Part Studio or assembly, another document's too (live2
        // hm1227-asm-insert-otherdoc-config).
        if !multi && !own && !matches!(inst.source, InstanceSource::MirroredPart { .. } | InstanceSource::Sketch { .. }) && !self.source_configuration(&inst.source, cx).0.is_empty() {
            // Live (assembly/1381): the blue configuration-table icon.
            m.push(icon_item("Change configuration…", "configuration-table", move |t, w, cx| t.open_config(top, w, cx)));
            // Live qa5 CA2: both selections follow Change configuration…, only for one part (hm1227-asm-rigid-more: neither a
            // subassembly nor a whole Part Studio has them).
            if matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::External { body: Some(_), .. }) {
                m.push(item("Select instances with same configuration", move |t, _, cx| t.select_same_configuration(top, false, cx)));
                m.push(item("Select instances with same part and same configuration", move |t, _, cx| t.select_same_configuration(top, true, cx)));
            }
        }
        m
    }

    /// Instance menu "Select instances with same (part and same) configuration".
    pub(super) fn select_same_configuration(&mut self, top: InstanceId, same_part: bool, cx: &mut Context<Self>) {
        let Some(ids) = self.assembly(cx).map(|a| noshape_ops::assembly::same_configuration(&self.doc.read(cx).session.doc, a, top, same_part)) else { return };
        // (Its triad shown, a just-inserted instance's too: live workflows-1123 07 s25.)
        self.ui.inserted_selection.clear();
        self.select_only(ids);
        self.selected_mate = None;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// "View normal to section plane": normal to section plane `k`, as the Part Studio's.
    pub(super) fn view_normal_to_section(&mut self, k: usize, cx: &mut Context<Self>) {
        let Some(pl) = self.ui.section.as_ref().and_then(|s| s.planes.get(k)) else { return };
        let n = if pl.flipped { -pl.normal } else { pl.normal };
        let up = n.any_orthonormal_vector();
        self.push_camera_history(cx);
        let fwd = noshape_scene::camera_ops::normal_forward(self.viewport.read(cx).camera.forward(), n);
        self.viewport.update(cx, |vp, cx| vp.animate_to_direction(fwd, up, cx));
    }

    /// N: normal to the last selected planar face, else the hovered one (live keys-1118: a block face selected).
    pub(super) fn view_normal(&mut self, cx: &mut Context<Self>) {
        let Some((forward, up)) = self.selected_face_normal(cx).or_else(|| self.hovered_face_normal(cx)) else { return };
        self.push_camera_history(cx);
        self.viewport.update(cx, |vp, cx| vp.animate_to_direction(forward, up, cx));
    }

    /// Shift+P: hides the assembly's origin (live keys-1118: its dot goes, the Origin row greys); as the Part
    /// Studio's, a press hides and never shows.
    pub(super) fn hide_construction(&mut self, cx: &mut Context<Self>) {
        if self.ui.origin_hidden {
            return;
        }
        self.ui.origin_hidden = true;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The last selected face's View normal to direction.
    pub(super) fn selected_face_normal(&self, cx: &App) -> Option<(DVec3, DVec3)> {
        let (path, r) = self.ui.entity_sel.iter().rev().find(|(_, r)| matches!(r, Reference::Face(_)))?;
        let o = self.result.occurrences.iter().find(|o| &o.path == path && o.face_refs.contains(r))?;
        let at = Reference::Implicit { on: Box::new(r.clone()), inference: Inference::Centroid };
        let f = noshape_model::assembly::eval::resolve_connector_in(&o.context, Some(&o.body), &at, &self.units(cx))?;
        let n = noshape_model::assembly::eval::matrix_frame(&o.transform).mul(&f).z();
        Some((-n, noshape_scene::camera_ops::face_normal_up(n)))
    }

    /// `test` (`standard::planar_face`, `cylinder_face`) of a picked face in its occurrence's Part Studio.
    fn face_is(&self, t: &AsmPickTarget, test: fn(&std::sync::Arc<noshape_model::regen::context::Context>, Option<&noshape_model::BodyId>, &Reference) -> bool) -> Option<bool> {
        let o = self.result.occurrences.get(t.occ)?;
        Some(test(&o.context, Some(&o.body), &t.reference))
    }

    fn hovered_face_normal(&self, cx: &App) -> Option<(DVec3, DVec3)> {
        let t = self.hover.as_ref().filter(|t| t.kind == PickKind::Face)?;
        let o = self.result.occurrences.get(t.occ)?;
        let r = Reference::Implicit { on: Box::new(t.reference.clone()), inference: Inference::Centroid };
        let f = noshape_model::assembly::eval::resolve_connector_in(&o.context, Some(&o.body), &r, &self.units(cx))?;
        let w = noshape_model::assembly::eval::matrix_frame(&o.transform).mul(&f);
        let n = w.z();
        Some((-n, noshape_scene::camera_ops::face_normal_up(n)))
    }

    // ------------------------------------------------------------ folders

    /// Add selection to folder…: the "Folder name" dialog (live assembly/536:
    /// 220 px, ✓ ✕, the name field "New folder" selected); ✓ creates the
    /// folder around the instances.
    pub(super) fn folder_from_instances(&mut self, ids: Vec<InstanceId>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_folder_name(ids, Vec::new(), window, cx);
    }

    pub(super) fn folder_from_features(&mut self, ids: Vec<MateId>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_folder_name(Vec::new(), ids, window, cx);
    }

    fn open_folder_name(&mut self, instances: Vec<InstanceId>, features: Vec<MateId>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.assembly(cx).map(|a| a.next_folder_name()) else { return };
        let input = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let st = input.clone();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = st.update_in(cx, |s, window, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        })
        .detach();
        let sub = cx.subscribe_in(&input, window, |this: &mut Self, _, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                this.close_folder_name(true, window, cx);
            }
        });
        self.ui.folder_name = Some(FolderNameDialog { instances, features, input, _sub: sub });
        cx.notify();
    }

    pub(super) fn close_folder_name(&mut self, accept: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.ui.folder_name.take() else { return };
        window.focus(&self.focus, cx);
        let name = d.input.read(cx).value().trim().to_string();
        if !accept || name.is_empty() {
            cx.notify();
            return;
        }
        let (instances, features) = (d.instances, d.features);
        let Some(fid) = self.edit(noshape_ops::assembly::ADD_FOLDER_DESCRIPTION, cx, |a| noshape_ops::assembly::add_folder(a, &instances, &features, &name)) else {
            return;
        };
        // A new instance folder stays collapsed (live asm-menu-add-selection-to-folder: "New folder (1)" alone).
        if !features.is_empty() {
            self.ui.expanded_mates.insert(fid);
        }
        cx.notify();
    }

    pub(super) fn render_folder_name(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.folder_name.as_ref()?;
        Some(
            v_flex()
                .id("folder-name-dialog")
                .occlude()
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).child("Folder name"))
                        .child(
                            div()
                                .id("folder-name-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_folder_name(true, window, cx))),
                        )
                        .child(
                            div()
                                .id("folder-name-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_folder_name(false, window, cx))),
                        ),
                )
                // Live: a 214 px white field with a 1 px `#1651b0` border, 3 px in.
                .child(gpui_kit::base::input::input_frame(div().m(noshape_ui::spaced(3.)).h(noshape_ui::item_height(30.)).px(noshape_ui::spaced(4.)).flex().items_center().border_1().border_color(noshape_ui::role::accent_fill()).bg(noshape_ui::role::surface_panel()).map(noshape_ui::input_box).child(Input::new(&d.input).appearance(false).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_strong()).pl(noshape_ui::typed_side(2.)))))
                .into_any_element(),
        )
    }

    /// Folder row (instance list or Mate features list).
    /// A folder's row, a ui-parity target (`instance:<name>`, a folder of mates `mate:<name>`).
    pub(super) fn folder_row(&self, folder: &noshape_model::assembly::ListFolder, cx: &mut Context<Self>) -> AnyElement {
        let row = self.folder_row_inner(folder, cx);
        crate::ui_script::wrap(row, || format!("{}:{}", if folder.is_mate_folder() { "mate" } else { "instance" }, folder.name))
    }

    fn folder_row_inner(&self, folder: &noshape_model::assembly::ListFolder, cx: &mut Context<Self>) -> AnyElement {
        let id = folder.id;
        let mate_folder = folder.is_mate_folder();
        let expanded = if mate_folder { self.ui.expanded_mates.contains(&id) } else { self.expanded.contains(&vec![InstanceId(id.0)]) };
        let asm = self.assembly(cx);
        let members: Vec<InstanceId> = folder.instances.clone();
        let hidden = if mate_folder {
            asm.is_some_and(|a| folder.features.iter().all(|f| a.mate(*f).is_some_and(|m| m.hidden) || a.connector(*f).is_some_and(|c| c.hidden)))
        } else {
            !members.is_empty() && asm.is_some_and(|a| members.iter().all(|m| a.instance(*m).is_some_and(|i| i.hidden)))
        };
        let count = if mate_folder { folder.features.len() } else { folder.instances.len() };
        let view = cx.entity();
        let features = folder.features.clone();
        h_flex()
            .id(SharedString::from(format!("folder-{}", id.0)))
            .group(SharedString::from(format!("folder-row-{}", id.0)))
            .debug_selector(|| format!("folder-row {}", folder.name))
            .h(noshape_ui::md(24.))
            .pl(noshape_ui::tree_side(6., 0))
            .pr(noshape_ui::room(3.5))
            .joined()
            .gap(noshape_ui::tree_gap(5.25))
            .map(|d| noshape_ui::apart_down(d, 0.))
            .rounded(noshape_ui::corner(3.5))
            .map(noshape_ui::row_scale)
            .text_size(noshape_ui::text_step(12.25))
            .text_color(if hidden { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() })
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .when(self.menu_on(&MenuRow::Folder(id)), |d| d.bg(noshape_ui::role::state_hover()))
            .child(noshape_ui::tree_fold(div().w(noshape_ui::length::slot_xs())).child(crate::ui::fold_arrow(expanded, svg().path(icon_path(if expanded { "chevron-down" } else { "chevron-right" })).size(noshape_ui::glyph_step(10.5)).text_color(noshape_ui::role::text_faint()))))
            .child(noshape_ui::tree_sign(div()).child(svg().path(icon_path("folder")).size(noshape_ui::glyph_step(12.25)).text_color(noshape_ui::role::text_secondary())))
            .child(match self.rename_field(RenameRow::Feature(id), cx) {
                Some(field) => field,
                None => div().flex_1().truncate().child(format!("{} ({count})", folder.name)).into_any_element(),
            })
            .child(
                div().when(!hidden, |d| crate::ui::hover_reveal(d, SharedString::from(format!("folder-row-{}", id.0)))).child(
                    crate::ui::row_eye(SharedString::from(format!("feye-{}", id.0)), hidden, noshape_ui::room(3.5), None, cx.listener(move |this, _: &ClickEvent, _, cx| {
                        cx.stop_propagation();
                        if mate_folder {
                            this.set_mates_hidden(features.clone(), !hidden, cx);
                        } else {
                            this.set_hidden(members.clone(), !hidden, cx);
                        }
                    })),
                ),
            )
            .drag_over::<InstanceDrag>(move |st, _, _, _| noshape_ui::drop_into(st, |st| st.bg(with_alpha(noshape_ui::role::accent_fill(), 0.15))))
            .on_drop(cx.listener(move |this, d: &InstanceDrag, _, cx| {
                if !mate_folder {
                    let iid = d.id;
                    this.edit("Add to folder", cx, |a| a.move_into_folder(iid, id));
                }
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if mate_folder {
                    if !this.ui.expanded_mates.remove(&id) {
                        this.ui.expanded_mates.insert(id);
                    }
                } else {
                    let key = vec![InstanceId(id.0)];
                    if !this.expanded.remove(&key) {
                        this.expanded.insert(key);
                    }
                }
                cx.notify();
            }))
            .os_context_menu(move |menu, window, cx| {
                view.update(cx, |v, cx| v.hold_menu_row(MenuRow::Folder(id), cx));
                let entries = view.read(cx).folder_menu(id, cx);
                fill_menu(menu, entries, view.clone(), window, cx)
            })
            .into_any_element()
    }

    /// Mate features rows with mate folders folded in (a folder sits at the
    /// place of its first member).
    pub(super) fn fold_mate_rows(&self, asm: &Assembly, ids: Vec<MateId>, rows: Vec<AnyElement>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let folders: Vec<&noshape_model::assembly::ListFolder> = asm.folders.iter().filter(|f| f.is_mate_folder()).collect();
        if folders.is_empty() {
            return rows;
        }
        let mut members: HashMap<MateId, Vec<AnyElement>> = HashMap::new();
        let mut order: Vec<(Option<MateId>, Option<AnyElement>)> = Vec::new();
        for (id, row) in ids.into_iter().zip(rows) {
            match folders.iter().find(|f| f.features.contains(&id)) {
                Some(f) => {
                    let e = members.entry(f.id).or_default();
                    if e.is_empty() {
                        order.push((Some(f.id), None));
                    }
                    e.push(row);
                }
                None => order.push((None, Some(row))),
            }
        }
        let mut out = Vec::new();
        for (fid, row) in order {
            match (fid, row) {
                (Some(fid), _) => {
                    let Some(f) = folders.iter().find(|f| f.id == fid) else { continue };
                    out.push(self.folder_row(f, cx));
                    let rows = members.remove(&fid).unwrap_or_default();
                    if self.ui.expanded_mates.contains(&fid) {
                        out.extend(rows.into_iter().map(|r| div().w_full().pl(noshape_ui::spaced(14.)).child(r).into_any_element()));
                    }
                }
                (None, Some(r)) => out.push(r),
                _ => {}
            }
        }
        out
    }

    /// Folder context menu (Onshape order).
    pub(super) fn folder_menu(&self, id: MateId, cx: &App) -> Vec<MenuEntry> {
        let Some(f) = self.assembly(cx).and_then(|a| a.folders.iter().find(|f| f.id == id).cloned()) else { return vec![] };
        let mut m = vec![item("Rename", move |t, w, cx| t.start_row_rename(RenameRow::Feature(id), w, cx)), MenuEntry::Sep];
        if f.is_mate_folder() {
            // Live 1723: Rename | Hide · Hide other mates · Hide all mates ·
            // Isolate… · Make transparent… · Suppress · Dynamic suppression ▸ |
            // Add selection to folder… · Expand ▸ · Collapse ▸ | Delete ·
            // Unpack folder ("Hide" whatever its mates' state).
            let feats = f.features.clone();
            let (f1, f3) = (feats.clone(), feats.clone());
            m.push(icon_item("Hide", "eye-off", move |t, _, cx| t.set_mates_hidden(f1.clone(), true, cx)));
            m.push(item("Hide other mates", move |t, _, cx| {
                t.change_visibility("Hide other mates", false, cx, |a| a.hide_other_mates(&f3));
            }));
            m.push(item("Hide all mates", |t, _, cx| {
                t.change_visibility("Hide all mates", false, cx, |a| a.hide_other_mates(&[]));
            }));
            let insts: Vec<InstanceId> = {
                let mut v = Vec::new();
                for x in &feats {
                    for i in self.mate_instances(*x, cx) {
                        if !v.contains(&i) {
                            v.push(i);
                        }
                    }
                }
                v
            };
            let i2 = insts.clone();
            m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, insts.clone(), cx)));
            m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, i2.clone(), cx)));
            let f4 = feats.clone();
            if f.unsuppressed_if.is_some() {
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Folder(id), true));
            } else {
                m.push(item("Suppress", move |t, _, cx| {
                    t.edit("Suppress", cx, |a| {
                        for x in &f4 {
                            if let Some(mm) = a.mates.iter_mut().find(|mm| mm.id == *x) {
                                mm.suppressed = true;
                            }
                        }
                    });
                }));
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Folder(id), false));
            }
            m.push(MenuEntry::Sep);
            let sel = self.selected_mate.filter(|s| !feats.contains(s));
            m.push(item("Add selection to folder…", move |t, _, cx| {
                let Some(sel) = sel else { return };
                t.edit("Add selection to folder", cx, |a| {
                    for x in &mut a.folders {
                        x.features.retain(|y| *y != sel);
                    }
                    if let Some(x) = a.folders.iter_mut().find(|x| x.id == id) {
                        x.features.push(sel);
                    }
                });
            }));
            m.push(MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.ui.expanded_mates.insert(id);
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| {
                        let ids: Vec<MateId> = t.assembly(cx).map(|a| a.folders.iter().map(|f| f.id).collect()).unwrap_or_default();
                        t.ui.expanded_mates.extend(ids);
                        cx.notify();
                    }),
                ],
            });
            m.push(MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.ui.expanded_mates.remove(&id);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| {
                        t.ui.expanded_mates.clear();
                        cx.notify();
                    }),
                ],
            });
        } else {
            let insts = f.instances.clone();
            let (a1, a2, a3, a4, a5) = (insts.clone(), insts.clone(), insts.clone(), insts.clone(), insts.clone());
            let hidden = self.assembly(cx).is_some_and(|a| !insts.is_empty() && insts.iter().all(|i| a.instance(*i).is_some_and(|x| x.hidden)));
            m.push(icon_item(if hidden { "Show" } else { "Hide" }, "eye-off", move |t, _, cx| t.set_hidden(a1.clone(), !hidden, cx)));
            m.push(item(crate::i18n::template("Hide other __label__", &[("label", "instances")]), move |t, _, cx| t.hide_other_instances(a2.clone(), cx)));
            m.push(item(crate::i18n::template("Hide all __label__", &[("label", "instances")]), |t, _, cx| t.hide_all_instances(cx)));
            m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, a3.clone(), cx)));
            m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, a4.clone(), cx)));
            let suppressed = self.assembly(cx).is_some_and(|a| !insts.is_empty() && insts.iter().all(|i| a.instance(*i).is_some_and(|x| x.suppressed)));
            if f.unsuppressed_if.is_some() {
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Folder(id), true));
            } else {
                m.push(item(if suppressed { "Unsuppress" } else { "Suppress" }, move |t, _, cx| t.set_suppressed(a5.clone(), !suppressed, cx)));
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Folder(id), false));
            }
            // Live assembly/537: Unfix all on a folder holding fixed instances.
            let fixed: Vec<InstanceId> = self.assembly(cx).map(|a| insts.iter().copied().filter(|i| a.instance(*i).is_some_and(|x| x.fixed)).collect()).unwrap_or_default();
            if !fixed.is_empty() {
                m.push(icon_item("Unfix all", "fix", move |t, _, cx| t.set_fixed(fixed.clone(), false, cx)));
            }
            m.push(MenuEntry::Sep);
            // Live 537: always offered; the Folder name dialog makes a new
            // folder from the selection (the folder's own instances when the
            // folder row itself is the selection).
            let sel: Vec<InstanceId> = if self.selected.is_empty() { insts.clone() } else { self.selected.clone() };
            m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_instances(sel.clone(), w, cx)));
            // Expand ▸ / Collapse ▸ (live assembly/537).
            let key = vec![InstanceId(id.0)];
            let k2 = key.clone();
            m.push(MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.expanded.insert(key.clone());
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| t.expand_all(true, cx)),
                ],
            });
            m.push(MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.expanded.remove(&k2);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| t.expand_all(false, cx)),
                ],
            });
        }
        m.push(MenuEntry::Sep);
        m.push(icon_item("Delete", "remove-circle", move |t, _, cx| {
            t.edit("Delete folder", cx, |a| a.delete_folder(id));
        }));
        m.push(item("Unpack folder", move |t, _, cx| {
            t.edit(noshape_ops::assembly::UNPACK_FOLDER_DESCRIPTION, cx, |a| a.unpack_folder(id));
        }));
        m
    }

    // ------------------------------------------------------------ subassemblies

    /// Lock/follow position to: lock a subassembly at its current position or
    /// a named position (rigid), or unlock it (flexible).
    pub(super) fn set_sub_lock(&mut self, id: InstanceId, lock: SubassemblyLock, cx: &mut Context<Self>) {
        let Some((name, was)) = self.assembly(cx).and_then(|a| a.instance(id).map(|i| (i.name.clone(), i.lock.clone()))) else { return };
        let (desc, message) = noshape_ops::assembly::lock_description(&name, &lock, &was, self.lock_position_name(id, &lock, cx).as_deref());
        self.message = Some((false, message));
        self.edit(&desc, cx, |a| noshape_ops::assembly::set_lock(a, id, lock));
    }

    /// Structural edit touching several tabs, with the solved placements folded in.
    pub(super) fn edit_doc(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut noshape_model::Document, TabId)) {
        let solved = self.result.solved.placements.clone();
        let tab = self.tab;
        self.doc.update(cx, |d, cx| {
            d.edit_document(desc, cx, |doc| {
                if let Some(TabContent::Assembly(a)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                    for (id, p) in &solved {
                        if let Some(i) = a.instance_mut(*id) {
                            i.placement = *p;
                        }
                    }
                }
                f(doc, tab)
            })
        });
    }

    /// Move to new subassembly: a new Assembly tab holding the instances
    /// (and their mates and dependent patterns), inserted here in their
    /// place. Live (request 1564): when patterns depend on the selection, a
    /// confirm modal lists the selected and the dependent references first.
    pub(super) fn move_to_new_subassembly(&mut self, ids: Vec<InstanceId>, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::WindowExt as _;
        let Some(a) = self.assembly(cx) else { return };
        let ids = noshape_ops::assembly::movable_to_subassembly(a, &ids);
        if ids.is_empty() {
            return;
        }
        let dependent: Vec<(String, &'static str)> = a
            .dependent_patterns(&ids)
            .iter()
            .filter_map(|id| a.pattern(*id))
            .map(|p| {
                let icon = match p.kind {
                    PatternKind::Linear { .. } | PatternKind::PartPattern { .. } => "linear-pattern",
                    PatternKind::Circular { .. } => "circular-pattern",
                    PatternKind::Mirror { .. } => "mirror",
                    PatternKind::Replicate { .. } => "replicate",
                };
                (p.name.clone(), icon)
            })
            .collect();
        if dependent.is_empty() {
            self.move_ids_to_new_subassembly(ids, cx);
            return;
        }
        let selected: Vec<(String, &'static str)> =
            ids.iter().filter_map(|id| a.instance(*id)).map(|i| (i.name.clone(), if matches!(i.source, InstanceSource::Assembly { .. }) { "assembly" } else { "part" })).collect();
        let this = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            use crate::os_ui as os;
            let section = |title: String, rows: &[(String, &'static str)], cx: &App| {
                let mut list = v_flex().py(noshape_ui::spaced(4.));
                for (name, icon) in rows {
                    list = list.child(h_flex().h(noshape_ui::md(31.)).pl(noshape_ui::spaced(16.)).gap(noshape_ui::between(4.)).child(crate::assets::icon(icon, 14., cx)).child(div().truncate().child(crate::ui::user_text(name.clone()))));
                }
                v_flex()
                    .border_1()
                    .border_color(noshape_ui::role::border_subtle())
                    .map(noshape_ui::page_frame)
                    .child(h_flex().h(noshape_ui::md(31.)).px(noshape_ui::spaced(6.)).gap(noshape_ui::between(2.)).bg(noshape_ui::role::state_hover()).map(noshape_ui::pane_head).font_weight(noshape_ui::semibold()).child(Icon::new(IconName::ChevronDown).size(noshape_ui::length::glyph_sm())).child(title))
                    .child(list)
            };
            let this = this.clone();
            let ids = ids.clone();
            os::modal(dialog, "Move to new subassembly", 598.)
                .child(
                    os::modal_body()
                        .gap(noshape_ui::between(10.))
                        .child(section(format!("{} Selected references to be moved", selected.len()), &selected, cx))
                        .child(section(format!("{} Dependent references to be moved", dependent.len()), &dependent, cx)),
                )
                .footer(os::modal_footer().child(os::modal_ok(os::primary_button("move-sub-ok", "Move"))).child(os::modal_cancel(os::cancel_button("move-sub-cancel", "Cancel", cx))))
                .on_ok(move |_, _, cx| {
                    let ids = ids.clone();
                    this.update(cx, |t, cx| t.move_ids_to_new_subassembly(ids, cx));
                    true
                })
        });
    }

    pub(super) fn move_ids_to_new_subassembly(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        let mut new_id = None;
        self.edit_doc(noshape_ops::assembly::MOVE_TO_NEW_SUBASSEMBLY, cx, |doc, tab| new_id = noshape_ops::assembly::move_to_new_subassembly(doc, tab, &ids));
        // Live (asm-menu-move-to-new-subassembly): nothing is selected after.
        if new_id.is_some() {
            self.select_only(Vec::new());
            self.selected_mate = None;
        }
    }

    /// A nested row's Move to new subassembly (live 1723): the instance moves
    /// into a new subassembly inside its own (parent) subassembly, edited in
    /// that subassembly's tab; state this assembly kept on occurrences under
    /// it no longer applies.
    pub(super) fn move_occurrence_to_new_subassembly(&mut self, path: Vec<InstanceId>, cx: &mut Context<Self>) {
        let Some((&last, parent)) = path.split_last() else { return };
        let Some(sub_tab) = self.occurrence_tab(parent, cx) else { return };
        self.edit_doc(noshape_ops::assembly::MOVE_TO_NEW_SUBASSEMBLY, cx, |doc, tab| {
            noshape_ops::assembly::move_to_new_subassembly(doc, sub_tab, &[last]);
            if let Some(TabContent::Assembly(a)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                a.occurrences.retain(|(p, _)| !p.starts_with(&path));
            }
        });
        self.expanded.insert(parent.to_vec());
    }

    /// The Assembly tab of the subassembly occurrence at `path` (this tab
    /// for an empty path).
    fn occurrence_tab(&self, path: &[InstanceId], cx: &App) -> Option<TabId> {
        let doc = &self.doc.read(cx).session.doc;
        let mut tab = self.tab;
        for id in path {
            let TabContent::Assembly(a) = &doc.tab(tab)?.content else { return None };
            let InstanceSource::Assembly { assembly, .. } = &a.instance(*id)?.source else { return None };
            tab = *assembly;
        }
        Some(tab)
    }

    /// Drag and drop onto a subassembly row: the instances move into it.
    pub(super) fn move_into_subassembly(&mut self, ids: Vec<InstanceId>, sub_inst: InstanceId, cx: &mut Context<Self>) {
        let Some(InstanceSource::Assembly { assembly: sub_tab, .. }) = self.assembly(cx).and_then(|a| a.instance(sub_inst)).map(|i| i.source.clone()) else { return };
        let doc = self.doc.read(cx).session.doc.clone();
        // Never move a subassembly into itself or one that contains it.
        if ids.iter().any(|id| self.assembly(cx).and_then(|a| a.instance(*id)).is_some_and(|i| matches!(i.source, InstanceSource::Assembly { assembly, .. } if contains_assembly(&doc, assembly, sub_tab, 0)))) {
            self.message = Some((true, "Cannot move the instance into the subassembly because it would create cyclical references".into()));
            cx.notify();
            return;
        }
        let mut moved = Vec::new();
        self.edit_doc("Move to subassembly", cx, |doc, tab| {
            let Some(TabContent::Assembly(mut sub)) = doc.tab(sub_tab).map(|t| t.content.clone()) else { return };
            if let Some(TabContent::Assembly(parent)) = doc.tab_mut(tab).map(|t| &mut t.content) {
                moved = parent.move_into_subassembly(&ids, sub_inst, &mut sub);
            }
            if let Some(t) = doc.tab_mut(sub_tab) {
                t.content = TabContent::Assembly(sub);
            }
        });
        if !moved.is_empty() {
            self.select_only(vec![sub_inst]);
            self.expanded.insert(vec![sub_inst]);
        }
    }

    /// Create empty subassembly: a new, empty Assembly tab inserted here.
    pub(super) fn create_empty_subassembly(&mut self, cx: &mut Context<Self>) {
        let mut new_id = None;
        self.edit_doc(noshape_ops::assembly::CREATE_EMPTY_SUBASSEMBLY, cx, |doc, tab| new_id = noshape_ops::assembly::create_empty_subassembly(doc, tab));
        // Live (asm-menu-create-empty-subassembly): nothing is selected after.
        if new_id.is_some() {
            self.select_only(Vec::new());
        }
    }

    /// Dissolve subassembly: its instances and mates move up into this
    /// assembly; the subassembly tab is left empty when nothing else uses it.
    pub(super) fn dissolve_subassemblies(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        // Live (asm-menu-dissolve-subassembly): nothing is selected after.
        self.edit_doc(noshape_ops::assembly::DISSOLVE_SUBASSEMBLY, cx, |doc, tab| {
            noshape_ops::assembly::dissolve_subassemblies(doc, tab, &ids);
        });
        self.select_only(Vec::new());
    }

    /// Top-level assembly row menu (Onshape: Rename, Show center of mass,
    /// Check interference… | Create Drawing…, Add exploded view… | Export… |
    /// Expand all, Collapse all).
    pub(super) fn assembly_menu(&self, cx: &App) -> Vec<MenuEntry> {
        let any_fixed = self.assembly(cx).is_some_and(|a| a.instances.iter().any(|i| i.fixed));
        let tab = self.tab;
        let list_props = self.ui.list_properties;
        let mut m = vec![
            item("Properties…", move |t, w, cx| t.open_assembly_properties(tab, w, cx)),
            item(if list_props { "Hide instance list properties" } else { "Show instance list properties" }, move |t, _, cx| {
                t.ui.list_properties = !list_props;
                // Kept as Preferences › Assembly settings › Display instance list properties.
                crate::assembly_hooks::set_instance_list_properties(!list_props);
                cx.notify();
            }),
            MenuEntry::Sep,
            item("Rename", |t, w, cx| t.rename_tab(w, cx)),
            icon_item(if self.ui.com_ids.as_ref().is_some_and(|c| c.is_empty()) { "Hide center of mass" } else { "Show center of mass" }, "com-indicator", |t, _, cx| t.toggle_center_of_mass(Vec::new(), cx)),
        ];
        // Live assembly/530–532: right after Show center of mass, once an
        // instance at this level is fixed.
        if any_fixed {
            m.push(icon_item("Unfix all", "fix", |t, _, cx| t.unfix_all(cx)));
        }
        m.push(item("Check interference…", |t, _, cx| t.open_interference_whole(cx)));
        m.push(MenuEntry::Sep);
        let name = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        m.push(icon_item(format!("Create Drawing of {name}…"), "menu-create-drawing", move |_, w, cx| {
            let source = Some(noshape_model::drawing::create::DrawingSource { tab, part: None, config: ConfigValues::default(), sketch: None, flat: false });
            crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(name.clone()) }, w, cx);
        }));
        m.push(item("Add exploded view…", |t, _, cx| {
            t.panel = Some(SidePanel::Explode);
            t.add_exploded_view(cx);
        }));
        m.push(MenuEntry::Sep);
        m.push(item("Export…", |t, w, cx| t.open_asm_export(None, w, cx)));
        // Live revtools-1121: Where used… after Export…; with managed workflows Release… and Revision history… after it.
        m.push(item("Where used…", |t, _, cx| cx.emit(AssemblyViewEvent::WhereUsedTab(t.tab))));
        if noshape_ops::release_settings::managed_workflows() {
            m.push(item("Release…", |t, w, cx| {
                let items = crate::assembly_hooks::release_tab_items(t.doc.read(cx), t.tab);
                crate::assembly_hooks::open_release_candidate(t.doc.clone(), items, w, cx);
            }));
            m.push(item("Revision history…", |t, w, cx| crate::assembly_hooks::open_tab_revision_history(t.doc.clone(), t.tab, w, cx)));
        }
        m.push(MenuEntry::Sep);
        m.push(item("Expand all", |t, _, cx| t.expand_all(true, cx)));
        m.push(item("Collapse all", |t, _, cx| t.expand_all(false, cx)));
        m
    }

    /// Mate (and relation / group) context menu.
    pub(super) fn mate_menu(&self, id: MateId, cx: &App) -> Vec<MenuEntry> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let mate = asm.mate(id).cloned();
        let suppressed = mate.as_ref().map(|m| m.suppressed).or_else(|| asm.relations.iter().find(|r| r.id == id).map(|r| r.suppressed)).or_else(|| asm.groups.iter().find(|g| g.id == id).map(|g| g.suppressed)).unwrap_or(false);
        let isolating = self.isolate.is_some() || self.ui.transparent.is_some();
        let mut m: Vec<MenuEntry> = Vec::new();
        if isolating {
            m.push(item("Exit isolate", |t, _, cx| {
                t.exit_isolate(cx);
            }));
            m.push(MenuEntry::Sep);
        }
        // Onshape: Rename, Edit… | Reset | Hide, Hide other mates, Hide all
        // mates (hidden: Show, Show all mates), Isolate…, Make transparent…,
        // Suppress | Animate… | Add selection to folder… | Delete.
        let np_editing = self.ui.np_editing.is_some();
        if !np_editing {
            m.push(item("Rename", move |t, w, cx| t.start_row_rename(RenameRow::Feature(id), w, cx)));
            m.push(item("Edit…", move |t, w, cx| t.edit_mate(id, w, cx)));
        }
        // Live (asm-mate-menu-suppress): a suppressed mate has no Reset, driver or Animate items.
        let movable = !suppressed && mate.as_ref().is_some_and(|mt| mt.mate_type.dof() > 0 && !matches!(mt.mate_type, MateType::Tangent | MateType::Width));
        if let Some(mt) = &mate {
            m.push(MenuEntry::Sep);
            let keys: Vec<&'static str> = noshape_model::assembly::eval::limit_keys(mt.mate_type).iter().copied().filter(|k| *k != "cone" && mt.limits.iter().any(|(x, _)| x == k)).collect();
            if !keys.is_empty() {
                let mut children = Vec::new();
                for k in keys {
                    children.push(item(noshape_model::assembly::eval::limit_label(k, false), move |t, _, cx| t.apply_limit_position(id, k, false, cx)));
                    children.push(item(noshape_model::assembly::eval::limit_label(k, true), move |t, _, cx| t.apply_limit_position(id, k, true, cx)));
                }
                m.push(MenuEntry::Sub { label: "Apply limit position".into(), children });
            }
            if movable && !np_editing {
                m.push(item("Reset", move |t, _, cx| t.reset_mate(id, cx)));
            }
            m.push(MenuEntry::Sep);
            let hidden = mt.hidden || !self.show_mates;
            if hidden {
                m.push(icon_item("Show", "eye", move |t, _, cx| t.set_mates_hidden(vec![id], false, cx)));
                m.push(item("Show all mates", |t, _, cx| t.show_all_mates(cx)));
            } else {
                m.push(icon_item("Hide", "eye-off", move |t, _, cx| t.set_mates_hidden(vec![id], true, cx)));
                m.push(item("Hide other mates", move |t, _, cx| {
                    t.change_visibility("Hide other mates", false, cx, |a| a.hide_other_mates(&[id]));
                    t.refresh_scene(false, cx);
                }));
                m.push(item("Hide all mates", |t, _, cx| {
                    let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).chain(a.groups.iter().map(|g| g.id)).collect()).unwrap_or_default();
                    t.set_mates_hidden(ids, true, cx);
                }));
            }
        } else if let Some(g) = asm.groups.iter().find(|g| g.id == id) {
            // A group shows / hides like a mate, its instances on their own (live 1694, behaviours 27692 / 27696).
            m.push(MenuEntry::Sep);
            let members = g.instances.clone();
            let hide_instances = item("Hide instances", move |t, _, cx| t.set_hidden(members.clone(), true, cx));
            if g.hidden || !self.show_mates {
                m.push(icon_item("Show", "eye", move |t, _, cx| t.set_mates_hidden(vec![id], false, cx)));
                m.push(hide_instances);
                m.push(item("Show all mates", |t, _, cx| t.show_all_mates(cx)));
            } else {
                m.push(icon_item("Hide", "eye-off", move |t, _, cx| t.set_mates_hidden(vec![id], true, cx)));
                m.push(hide_instances);
                m.push(item("Hide other mates", move |t, _, cx| {
                    t.change_visibility("Hide other mates", false, cx, |a| a.hide_other_mates(&[id]));
                    t.refresh_scene(false, cx);
                }));
                m.push(item("Hide all mates", |t, _, cx| {
                    let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).chain(a.groups.iter().map(|g| g.id)).collect()).unwrap_or_default();
                    t.set_mates_hidden(ids, true, cx);
                }));
            }
        }
        let group = asm.groups.iter().any(|g| g.id == id);
        // Live 1723: a relation (Gear 1) has no indicator or children: Rename
        // · Edit… | Suppress | Add selection to folder… | Delete.
        let relation = asm.relations.iter().any(|r| r.id == id);
        if relation {
            m.push(MenuEntry::Sep);
        } else {
            let ids = self.mate_instances(id, cx);
            let ids2 = ids.clone();
            m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, ids.clone(), cx)));
            m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, ids2.clone(), cx)));
        }
        // Named-position editing mode: no driver, suppression or Animate
        // items (live 152).
        // Live (dom/context-menus-assembly-revolute.txt; ASM-MATE-MENU-SEPARATORS):
        // in the Hide … Dynamic suppression group, no separators around it.
        if movable && !np_editing {
            m.push(item("Edit named position driver mate…", move |t, _, cx| t.open_np_driver(id, cx)));
        }
        match &mate {
            _ if np_editing => {}
            Some(mt) if mt.unsuppressed_if.is_some() => m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), true)),
            None if (relation || group) && asm.unsuppressed_if.contains_key(&id) => m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), true)),
            _ => {
                m.push(item(if suppressed { "Unsuppress" } else { "Suppress" }, move |t, _, cx| t.toggle_mate_suppressed(id, cx)));
                if mate.is_some() || relation || group {
                    m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), false));
                }
            }
        }
        // Live: no Animate… for Ball (or Fastened).
        if movable && !np_editing && mate.as_ref().is_some_and(|mt| mt.mate_type != MateType::Ball) {
            m.push(MenuEntry::Sep);
            m.push(item("Animate…", move |t, w, cx| {
                t.selected_mate = Some(id);
                t.start_animation(w, cx);
            }));
        }
        m.push(MenuEntry::Sep);
        m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_features(vec![id], w, cx)));
        // Expand ▸ / Collapse ▸: the mate rows' connector children (live mate menu; a group has none).
        if !relation && !group {
            m.push(MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.ui.expanded_mates.insert(id);
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| {
                        let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).collect()).unwrap_or_default();
                        t.ui.expanded_mates.extend(ids);
                        cx.notify();
                    }),
                ],
            });
            m.push(MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.ui.expanded_mates.remove(&id);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| {
                        t.ui.expanded_mates.clear();
                        cx.notify();
                    }),
                ],
            });
        }
        // Named-position editing mode: no Delete either (qa5 NP1, live 152).
        if !np_editing {
            m.push(MenuEntry::Sep);
            m.push(icon_item("Delete", "delete", move |t, _, cx| t.delete_mate(id, cx)));
        }
        m
    }

    /// Assembly mate connector context menu.
    pub(super) fn connector_menu(&self, id: MateId, cx: &App) -> Vec<MenuEntry> {
        self.connector_menu_at(id, false, cx)
    }

    /// Several selected mates (live 1723): Reset | Show · Show all mates (or
    /// Hide · Hide other mates · Hide all mates) · Isolate… · Make
    /// transparent… · Suppress | Clear selection | Add selection to folder… ·
    /// Expand ▸ · Collapse ▸ | Delete.
    pub(super) fn mates_menu(&self, ids: Vec<MateId>, cx: &App) -> Vec<MenuEntry> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let mates: Vec<Mate> = ids.iter().filter_map(|id| asm.mate(*id).cloned()).collect();
        let movable: Vec<MateId> = mates.iter().filter(|mt| mt.mate_type.dof() > 0 && !matches!(mt.mate_type, MateType::Tangent | MateType::Width)).map(|mt| mt.id).collect();
        let hidden = !self.show_mates || mates.iter().all(|mt| mt.hidden);
        let suppressed = mates.iter().all(|mt| mt.suppressed);
        let mut m = Vec::new();
        if !movable.is_empty() {
            m.push(item("Reset", move |t, _, cx| {
                for id in &movable {
                    t.reset_mate(*id, cx);
                }
            }));
            m.push(MenuEntry::Sep);
        }
        let i1 = ids.clone();
        if hidden {
            m.push(icon_item("Show", "eye", move |t, _, cx| t.set_mates_hidden(i1.clone(), false, cx)));
            m.push(item("Show all mates", |t, _, cx| t.show_all_mates(cx)));
        } else {
            m.push(icon_item("Hide", "eye-off", move |t, _, cx| t.set_mates_hidden(i1.clone(), true, cx)));
            let i2 = ids.clone();
            m.push(item("Hide other mates", move |t, _, cx| {
                t.change_visibility("Hide other mates", false, cx, |a| a.hide_other_mates(&i2));
                t.refresh_scene(false, cx);
            }));
            m.push(item("Hide all mates", |t, _, cx| {
                let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).chain(a.groups.iter().map(|g| g.id)).collect()).unwrap_or_default();
                t.set_mates_hidden(ids, true, cx);
            }));
        }
        let mut insts: Vec<InstanceId> = Vec::new();
        for id in &ids {
            for i in self.mate_instances(*id, cx) {
                if !insts.contains(&i) {
                    insts.push(i);
                }
            }
        }
        let i2 = insts.clone();
        m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, insts.clone(), cx)));
        m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, i2.clone(), cx)));
        let i3 = ids.clone();
        m.push(item(if suppressed { "Unsuppress" } else { "Suppress" }, move |t, _, cx| {
            t.edit("Suppress mates", cx, |a| {
                for mm in a.mates.iter_mut().filter(|mm| i3.contains(&mm.id)) {
                    mm.suppressed = !suppressed;
                }
            });
        }));
        m.push(MenuEntry::Sep);
        m.push(item("Clear selection", |t, _, cx| {
            t.clear_selection();
            t.refresh_scene(false, cx);
        }));
        m.push(MenuEntry::Sep);
        let i4 = ids.clone();
        m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_features(i4.clone(), w, cx)));
        let (e1, e2) = (ids.clone(), ids.clone());
        m.push(MenuEntry::Sub {
            label: "Expand".into(),
            children: vec![
                item("Expand selected", move |t, _, cx| {
                    t.ui.expanded_mates.extend(e1.iter().copied());
                    cx.notify();
                }),
                item("Expand all", |t, _, cx| {
                    let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).collect()).unwrap_or_default();
                    t.ui.expanded_mates.extend(ids);
                    cx.notify();
                }),
            ],
        });
        m.push(MenuEntry::Sub {
            label: "Collapse".into(),
            children: vec![
                item("Collapse selected", move |t, _, cx| {
                    for id in &e2 {
                        t.ui.expanded_mates.remove(id);
                    }
                    cx.notify();
                }),
                item("Collapse all", |t, _, cx| {
                    t.ui.expanded_mates.clear();
                    cx.notify();
                }),
            ],
        });
        m.push(MenuEntry::Sep);
        m.push(icon_item("Delete", "delete", move |t, _, cx| t.delete_mates(ids.clone(), cx)));
        m
    }

    /// A row inside an expanded subassembly (live 1723): Properties… | Hide ·
    /// Hide other instances · Hide all instances · Isolate… · Make
    /// transparent… · Fix · Use best available tessellation | Edit in
    /// context · Add mate connector to instance origin… · Switch to <source>
    /// | Copy <name> | Move to new subassembly · Export… · Where used… ·
    /// Revision history… | Zoom to
    /// selection | Create Drawing
    /// of <part>… | Create empty subassembly. Its state is kept on this
    /// assembly's occurrence (`Assembly::occurrences`).
    pub(super) fn nested_instance_menu(&self, path: Vec<InstanceId>, cx: &App) -> Vec<MenuEntry> {
        let (Some(asm), Some(inst)) = (self.assembly(cx), self.occurrence_instance(&path, cx)) else { return vec![] };
        let state = asm.occurrence(&path);
        let hidden = asm.occurrence_hidden(&path);
        let name = inst.name.clone();
        let mut m = Vec::new();
        let linked_assembly = self.result.node(&path).is_some_and(|n| n.linked.is_some());
        if matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::Assembly { .. } | InstanceSource::PartStudio { .. }) || linked_assembly {
            let (i, p) = (inst.clone(), path.clone());
            m.push(item("Properties…", move |t, w, cx| t.open_metadata_of(i.clone(), p.clone(), w, cx)));
            m.push(MenuEntry::Sep);
        }
        let p = path.clone();
        m.push(icon_item(if hidden { "Show" } else { "Hide" }, if hidden { "eye" } else { "eye-off" }, move |t, _, cx| {
            t.change_visibility(if hidden { "Show" } else { "Hide" }, false, cx, |a| a.set_occurrence(&p, |s| s.hidden = !hidden));
            t.refresh_scene(false, cx);
        }));
        let p = path.clone();
        m.push(item(crate::i18n::template("Hide other __label__", &[("label", "instances")]), move |t, _, cx| t.hide_other_occurrences(p.clone(), cx)));
        m.push(item(crate::i18n::template("Hide all __label__", &[("label", "instances")]), |t, _, cx| t.hide_all_instances(cx)));
        let p = path.clone();
        m.push(item("Isolate…", move |t, _, cx| t.isolate_occurrences(false, vec![p.clone()], cx)));
        let p = path.clone();
        m.push(item("Make transparent…", move |t, _, cx| t.isolate_occurrences(true, vec![p.clone()], cx)));
        let (p, fixed) = (path.clone(), state.fixed);
        m.push(icon_item(if fixed { "Unfix" } else { "Fix" }, "fix-instance", move |t, _, cx| {
            t.edit(if fixed { "Unfix" } else { "Fix" }, cx, |a| a.set_occurrence(&p, |s| s.fixed = !fixed));
        }));
        let (p, best) = (path.clone(), state.best_tessellation);
        m.push(item(if best { "Use automatic tessellation setting" } else { "Use best available tessellation" }, move |t, _, cx| {
            t.edit("Use best available tessellation", cx, |a| a.set_occurrence(&p, |s| s.best_tessellation = !best));
        }));
        m.push(MenuEntry::Sep);
        if matches!(inst.source, InstanceSource::Part { .. } | InstanceSource::PartStudio { .. }) {
            let p = path.clone();
            m.push(item("Edit in context", move |t, _, cx| t.edit_in_context_at(p.clone(), None, cx)));
        }
        let p = path.clone();
        m.push(icon_item("Add mate connector to instance origin…", "add-mate-connector", move |t, w, cx| t.mc_at_occurrence_origin(p.clone(), w, cx)));
        let tab = match &inst.source {
            InstanceSource::Assembly { assembly, .. } => Some(*assembly),
            s => s.studio(),
        };
        if let Some(tab) = tab {
            let tname = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
            let is_asm = matches!(inst.source, InstanceSource::Assembly { .. });
            let part = match &inst.source {
                InstanceSource::Part { body, .. } => Some(body.clone()),
                _ => None,
            };
            m.push(icon_item(format!("Switch to {tname}"), if is_asm { "assembly" } else { "part-studio" }, move |_, _, cx| match &part {
                Some(body) => cx.emit(AssemblyViewEvent::ShowPart(tab, body.clone())),
                None => cx.emit(AssemblyViewEvent::ActivateTab(tab)),
            }));
        }
        m.push(MenuEntry::Sep);
        let p = path.clone();
        m.push(icon_item(format!("Copy {name}"), "copy", move |t, _, cx| t.copy_occurrence(p.clone(), cx)));
        m.push(MenuEntry::Sep);
        let p = path.clone();
        m.push(item("Move to new subassembly", move |t, _, cx| t.move_occurrence_to_new_subassembly(p.clone(), cx)));
        let p = path.clone();
        m.push(item("Export…", move |t, w, cx| t.open_occurrence_export(Some(vec![p.clone()]), w, cx)));
        // Live Pro (asm-pro-menus-1119 b): a part's Where used… and Revision history… (managed workflows), no Release….
        if let InstanceSource::Part { studio, body, .. } = &inst.source {
            let studio = *studio;
            m.push(item("Where used…", move |_, _, cx| cx.emit(AssemblyViewEvent::WhereUsedTab(studio))));
            if noshape_ops::release_settings::managed_workflows() {
                let b = body.clone();
                m.push(item("Revision history…", move |t, w, cx| crate::assembly_hooks::open_part_revision_history(t.doc.clone(), studio, b.clone(), w, cx)));
            }
        }
        m.push(MenuEntry::Sep);
        let p = path.clone();
        m.push(item("Zoom to selection", move |t, _, cx| t.zoom_to_occurrence(&p, cx)));
        m.push(MenuEntry::Sep);
        m.extend(self.instance_drawing_entry(&inst, false));
        m.push(MenuEntry::Sep);
        m.push(item("Create empty subassembly", |t, _, cx| t.create_empty_subassembly(cx)));
        m
    }

    /// Nested row › Hide other instances: everything but this occurrence
    /// (the other top-level instances, and its siblings at each level).
    pub(super) fn hide_other_occurrences(&mut self, path: Vec<InstanceId>, cx: &mut Context<Self>) {
        let mut siblings: Vec<Vec<InstanceId>> = Vec::new();
        for k in 1..path.len() {
            let Some(sub) = self.node_assembly(&path[..k], cx) else { continue };
            for i in sub.instances.iter().filter(|i| i.id != path[k]) {
                let mut p = path[..k].to_vec();
                p.push(i.id);
                siblings.push(p);
            }
        }
        let keep = path[0];
        self.change_visibility("Hide other instances", false, cx, |a| {
            for i in a.instances.iter_mut().filter(|i| i.id != keep) {
                i.hidden = true;
            }
            for p in &siblings {
                a.set_occurrence(p, |s| s.hidden = true);
            }
        });
        self.refresh_scene(false, cx);
    }

    pub(super) fn zoom_to_occurrence(&mut self, path: &[InstanceId], cx: &mut Context<Self>) {
        let bb = self.result.occurrences.iter().filter(|o| o.path.starts_with(path)).filter_map(|o| o.world_bounds()).fold(None, |acc: Option<(DVec3, DVec3)>, (a, b)| Some(acc.map(|(x, y)| (x.min(a), y.max(b))).unwrap_or((a, b))));
        let Some((lo, hi)) = bb else { return };
        self.viewport.update(cx, |vp, cx| {
            let to = noshape_scene::camera_ops::fit_instances(&vp.camera, lo, hi, vp.size());
            vp.animate_to(to, cx);
        });
    }

    /// Copy of a nested occurrence: its instance (as copied in its own
    /// subassembly), pasted into this assembly.
    pub(super) fn copy_occurrence(&mut self, path: Vec<InstanceId>, cx: &mut Context<Self>) {
        let Some((last, parent)) = path.split_last() else { return };
        let Some(sub) = self.node_assembly(parent, cx) else { return };
        let clip = InstanceClipboard::copy(&sub, &[*last]);
        if clip.instances.is_empty() {
            return;
        }
        if let Ok(json) = serde_json::to_string(&serde_json::json!({ "noshape_instances": clip })) {
            cx.write_to_clipboard(ClipboardItem::new_string(json));
        }
    }

    /// "Create Drawing of <assembly>…" of the graphics menus.
    fn create_assembly_drawing_item(&self, cx: &App) -> MenuEntry {
        let tab = self.tab;
        let aname = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        icon_item(format!("Create Drawing of {aname}…"), "menu-create-drawing", move |_, w, cx| {
            let source = Some(noshape_model::drawing::create::DrawingSource { tab, part: None, config: ConfigValues::default(), sketch: None, flat: false });
            crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(aname.clone()) }, w, cx);
        })
    }

    /// A pattern, mirror or replicate row (live 1723): Rename · Edit… · Hide
    /// · Hide other instances · Hide all instances (a Mirror: · Show center
    /// of mass) · Isolate… · Make transparent… · Suppress | Move to new
    /// subassembly (a Replicate: Dissolve <name>; a Mirror: neither) | Zoom
    /// to selection | Add selection to folder… · Expand ▸ ·
    /// Collapse ▸ | Delete. Its instances are the generated copies.
    /// A "-Mirrored" assembly's Derived mirror node (live2 audit-1119 m10, less "Add comment", cloud).
    pub(super) fn derived_mirror_menu(&self, inst: &noshape_model::assembly::Instance) -> Vec<MenuEntry> {
        let top = inst.id;
        let (hidden, suppressed) = (inst.hidden, inst.suppressed);
        let com_on = self.ui.com_ids.as_ref().is_some_and(|c| *c == [top]);
        let key = vec![top];
        let k2 = key.clone();
        vec![
            item("Rename", move |t, w, cx| t.start_row_rename(RenameRow::Instance(top), w, cx)),
            item("Edit…", move |t, _, cx| t.open_derived_mirror(top, cx)),
            icon_item(if hidden { "Show" } else { "Hide" }, "eye-off", move |t, _, cx| t.set_hidden(vec![top], !hidden, cx)),
            item(crate::i18n::template("Hide other __label__", &[("label", "instances")]), move |t, _, cx| t.hide_other_instances(vec![top], cx)),
            item(crate::i18n::template("Hide all __label__", &[("label", "instances")]), |t, _, cx| t.hide_all_instances(cx)),
            icon_item(if com_on { "Hide center of mass" } else { "Show center of mass" }, "com-indicator", move |t, _, cx| t.toggle_center_of_mass(vec![top], cx)),
            item("Isolate…", move |t, _, cx| t.isolate_cmd(false, vec![top], cx)),
            item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, vec![top], cx)),
            item(if suppressed { "Unsuppress" } else { "Suppress" }, move |t, _, cx| t.set_suppressed(vec![top], !suppressed, cx)),
        ]
        .into_iter()
        .chain(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Instance(top), false))
        .chain([
            MenuEntry::Sep,
            item("Zoom to selection", move |t, _, cx| t.zoom_to_instances(vec![top], cx)),
            MenuEntry::Sep,
            item("Add selection to folder…", move |t, w, cx| t.folder_from_instances(vec![top], w, cx)),
            MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.expanded.insert(key.clone());
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| t.expand_all(true, cx)),
                ],
            },
            MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.expanded.remove(&k2);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| t.expand_all(false, cx)),
                ],
            },
            MenuEntry::Sep,
            icon_item("Delete", "delete", move |t, _, cx| t.delete_instances(vec![top], cx)),
        ])
        .collect()
    }

    pub(super) fn pattern_menu(&self, id: MateId, cx: &App) -> Vec<MenuEntry> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let Some(p) = asm.patterns.iter().find(|p| p.id == id).cloned() else { return vec![] };
        let copies: Vec<InstanceId> = p.generated.iter().map(|g| g.instance).collect();
        let hidden = !copies.is_empty() && copies.iter().all(|i| asm.instance(*i).is_some_and(|x| x.hidden));
        let mirror = matches!(p.kind, PatternKind::Mirror { .. });
        let replicate = matches!(p.kind, PatternKind::Replicate { .. });
        let suppressed = p.suppressed;
        // Live rp517-unsuppress s18: nothing of a suppressed Replicate is there to show, dissolve or open.
        let gone = replicate && suppressed;
        let mut m = vec![
            item("Rename", move |t, w, cx| t.start_row_rename(RenameRow::Feature(id), w, cx)),
            item("Edit…", move |t, w, cx| t.edit_mate(id, w, cx)),
        ];
        let tg = copies.clone();
        m.push(icon_item(if hidden { "Show" } else { "Hide" }, "eye-off", move |t, _, cx| t.set_hidden(tg.clone(), !hidden, cx)));
        let tg = copies.clone();
        m.push(item(crate::i18n::template("Hide other __label__", &[("label", "instances")]), move |t, _, cx| t.hide_other_instances(tg.clone(), cx)));
        m.push(item(crate::i18n::template("Hide all __label__", &[("label", "instances")]), |t, _, cx| t.hide_all_instances(cx)));
        if mirror {
            let tg = copies.clone();
            let com_on = self.ui.com_ids.as_ref().is_some_and(|c| *c == copies);
            m.push(icon_item(if com_on { "Hide center of mass" } else { "Show center of mass" }, "com-indicator", move |t, _, cx| t.toggle_center_of_mass(tg.clone(), cx)));
        }
        if !gone {
            let tg = copies.clone();
            m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, tg.clone(), cx)));
            let tg = copies.clone();
            m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, tg.clone(), cx)));
        }
        if asm.unsuppressed_if.contains_key(&id) {
            m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), true));
        } else {
            m.push(item(if suppressed { "Unsuppress" } else { "Suppress" }, move |t, _, cx| {
                t.edit("Suppress pattern", cx, |a| {
                    if let Some(p) = a.patterns.iter_mut().find(|p| p.id == id) {
                        p.suppressed = !p.suppressed;
                    }
                });
            }));
            m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), false));
        }
        // A configured assembly (live 2209): Configure suppression after Dynamic suppression.
        let target = noshape_model::assembly::config::ConfigTarget::Pattern(id);
        if self.can_configure(target, noshape_model::assembly::config::param::UNSUPPRESSED, cx) {
            m.push(item("Configure suppression", move |t, _, cx| t.configure_suppression(target, cx)));
        }
        m.push(MenuEntry::Sep);
        if replicate && !gone {
            m.push(item(format!("Dissolve {}", p.name), move |t, _, cx| {
                t.edit("Dissolve pattern", cx, |a| a.dissolve_pattern(id));
            }));
        } else if !replicate && !mirror {
            let tg = copies.clone();
            m.push(item("Move to new subassembly", move |t, w, cx| t.move_to_new_subassembly(tg.clone(), w, cx)));
        }
        m.push(MenuEntry::Sep);
        if !gone {
            m.push(item("Zoom to selection", move |t, _, cx| t.zoom_to_instances(copies.clone(), cx)));
        }
        m.push(MenuEntry::Sep);
        m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_features(vec![id], w, cx)));
        if !gone {
            let key = vec![InstanceId(id.0)];
            let k2 = key.clone();
            m.push(MenuEntry::Sub {
                label: "Expand".into(),
                children: vec![
                    item("Expand selected", move |t, _, cx| {
                        t.expanded.insert(key.clone());
                        cx.notify();
                    }),
                    item("Expand all", |t, _, cx| t.expand_all(true, cx)),
                ],
            });
            m.push(MenuEntry::Sub {
                label: "Collapse".into(),
                children: vec![
                    item("Collapse selected", move |t, _, cx| {
                        t.expanded.remove(&k2);
                        cx.notify();
                    }),
                    item("Collapse all", |t, _, cx| t.expand_all(false, cx)),
                ],
            });
        }
        m.push(MenuEntry::Sep);
        m.push(icon_item("Delete", "delete", move |t, _, cx| t.delete_mate(id, cx)));
        m
    }

    /// A mate's indicator in the graphics (live 1723): Edit <mate>… | Hide ·
    /// Hide other mates · Hide all mates · Isolate… · Make transparent… ·
    /// Edit named position driver mate… · Suppress <mate> | Animate <mate>… |
    /// Reset | Create Drawing of <assembly>… | Find in instance list | Select
    /// other… | Zoom to fit | Delete <mate>. A pattern's (replicate's) mate
    /// can't be edited or deleted.
    pub(super) fn mate_graphics_menu(&self, id: MateId, cx: &App) -> Vec<MenuEntry> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let Some(mt) = asm.mate(id).cloned() else { return self.mate_menu(id, cx) };
        let generated = asm.mate_generated_by(id).is_some();
        let name = mt.name.clone();
        let movable = mt.mate_type.dof() > 0 && !matches!(mt.mate_type, MateType::Tangent | MateType::Width);
        let mut m = Vec::new();
        if !generated {
            m.push(item(format!("Edit {name}…"), move |t, w, cx| t.edit_mate(id, w, cx)));
            m.push(MenuEntry::Sep);
        }
        m.push(icon_item("Hide", "eye-off", move |t, _, cx| t.set_mates_hidden(vec![id], true, cx)));
        m.push(item("Hide other mates", move |t, _, cx| {
            t.change_visibility("Hide other mates", false, cx, |a| a.hide_other_mates(&[id]));
            t.refresh_scene(false, cx);
        }));
        m.push(item("Hide all mates", |t, _, cx| {
            let ids: Vec<MateId> = t.assembly(cx).map(|a| a.mates.iter().map(|m| m.id).chain(a.groups.iter().map(|g| g.id)).collect()).unwrap_or_default();
            t.set_mates_hidden(ids, true, cx);
        }));
        let ids = self.mate_instances(id, cx);
        let ids2 = ids.clone();
        m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, ids.clone(), cx)));
        m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, ids2.clone(), cx)));
        if movable {
            m.push(item("Edit named position driver mate…", move |t, _, cx| t.open_np_driver(id, cx)));
        }
        m.push(item(format!("{} {name}", if mt.suppressed { "Unsuppress" } else { "Suppress" }), move |t, _, cx| t.toggle_mate_suppressed(id, cx)));
        if movable && mt.mate_type != MateType::Ball {
            m.push(MenuEntry::Sep);
            m.push(item(format!("Animate {name}…"), move |t, w, cx| {
                t.selected_mate = Some(id);
                t.start_animation(w, cx);
            }));
            m.push(MenuEntry::Sep);
            m.push(item("Reset", move |t, _, cx| t.reset_mate(id, cx)));
        }
        m.push(MenuEntry::Sep);
        m.push(self.create_assembly_drawing_item(cx));
        m.push(MenuEntry::Sep);
        m.push(item("Find in instance list", move |t, _, cx| {
            t.selected_mate = Some(id);
            t.ui.scroll_to_selection = true;
            t.refresh_scene(false, cx);
        }));
        m.push(MenuEntry::Sep);
        m.push(item("Select other…", |t, _, cx| t.select_other(false, cx)));
        m.push(MenuEntry::Sep);
        m.push(item("Zoom to fit", |t, _, cx| t.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx))));
        if !generated {
            m.push(MenuEntry::Sep);
            m.push(icon_item(format!("Delete {name}"), "delete", move |t, _, cx| t.delete_mate(id, cx)));
        }
        m
    }

    /// An assembly mate connector, its list row or (`graphics`) its glyph
    /// (live 1723): Create Part Studio in context… · Rename · Edit… | Hide ·
    /// Hide other mate connectors · Hide all mate connectors · Isolate… ·
    /// Make transparent… · Section view… · Suppress | Add selection to
    /// folder… | Delete. The glyph's: Create Part Studio in context… | Edit
    /// <name>… | the Hide … Suppress <name> group | Create Drawing of
    /// <assembly>… | Find in instance list | Select other… | Zoom to fit ·
    /// View normal to | Delete <name>.
    pub(super) fn connector_menu_at(&self, id: MateId, graphics: bool, cx: &App) -> Vec<MenuEntry> {
        let Some(c) = self.assembly(cx).and_then(|a| a.connector(id).cloned()) else { return vec![] };
        let (hidden, name) = (c.hidden, c.name.clone());
        let mut m = vec![item("Create Part Studio in context…", move |t, _, cx| {
            t.ui.ps_in_context = Some(PsOrigin::Connector(id));
            cx.notify();
        })];
        if graphics {
            m.push(MenuEntry::Sep);
            m.push(icon_item(format!("Edit {name}…"), "edit", move |t, w, cx| t.edit_mate(id, w, cx)));
        } else {
            m.push(item("Rename", move |t, w, cx| t.start_row_rename(RenameRow::Feature(id), w, cx)));
            m.push(icon_item("Edit…", "edit", move |t, w, cx| t.edit_mate(id, w, cx)));
        }
        m.push(MenuEntry::Sep);
        m.push(icon_item(if hidden { "Show" } else { "Hide" }, if hidden { "eye" } else { "eye-off" }, move |t, _, cx| {
            t.change_visibility(if hidden { "Show mate connector" } else { "Hide mate connector" }, false, cx, |a| a.set_mates_hidden(&[id], !hidden));
        }));
        // Hidden, as a hidden mate: Show · Show all mate connectors.
        if hidden {
            m.push(item("Show all mate connectors", |t, _, cx| t.show_all_connectors(cx)));
        } else {
            m.push(item("Hide other mate connectors", move |t, _, cx| {
                t.change_visibility("Hide other mate connectors", false, cx, |a| {
                    for x in &mut a.connectors {
                        x.hidden = x.id != id;
                    }
                });
            }));
            m.push(item("Hide all mate connectors", |t, _, cx| {
                t.change_visibility("Hide all mate connectors", false, cx, |a| {
                    for x in &mut a.connectors {
                        x.hidden = true;
                    }
                });
            }));
        }
        let owner: Vec<InstanceId> = (!c.on.is_origin()).then_some(c.on.instance).into_iter().collect();
        let o2 = owner.clone();
        m.push(item("Isolate…", move |t, _, cx| t.isolate_cmd(false, owner.clone(), cx)));
        m.push(item("Make transparent…", move |t, _, cx| t.isolate_cmd(true, o2.clone(), cx)));
        m.push(icon_item("Section view…", "section-view-3d", |t, w, cx| t.toggle_section(w, cx)));
        let has_expr = self.assembly(cx).is_some_and(|a| a.unsuppressed_if.contains_key(&id));
        if has_expr && !graphics {
            m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), true));
        } else {
            let sup = if c.suppressed { "Unsuppress" } else { "Suppress" };
            m.push(item(if graphics { format!("{sup} {name}") } else { sup.to_string() }, move |t, _, cx| {
                t.edit("Suppress mate connector", cx, |a| {
                    if let Some(x) = a.connectors.iter_mut().find(|x| x.id == id) {
                        x.suppressed = !x.suppressed;
                    }
                });
            }));
            if !graphics {
                m.extend(AssemblyView::dynamic_suppression_entries(super::props::DynTarget::Mate(id), false));
            }
        }
        let target = noshape_model::assembly::config::ConfigTarget::Connector(id);
        if !graphics && self.can_configure(target, noshape_model::assembly::config::param::UNSUPPRESSED, cx) {
            m.push(item("Configure suppression", move |t, _, cx| t.configure_suppression(target, cx)));
        }
        m.push(MenuEntry::Sep);
        if graphics {
            m.push(self.create_assembly_drawing_item(cx));
            m.push(MenuEntry::Sep);
            m.push(item("Find in instance list", move |t, _, cx| {
                t.selected_mate = Some(id);
                t.ui.scroll_to_selection = true;
                t.refresh_scene(false, cx);
            }));
            m.push(MenuEntry::Sep);
            m.push(item("Select other…", |t, _, cx| t.select_other(false, cx)));
            m.push(MenuEntry::Sep);
            m.push(item("Zoom to fit", |t, _, cx| t.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx))));
            m.push(item("View normal to", move |t, _, cx| {
                if let Some(f) = t.result.connector_frame(id) {
                    let (z, y) = (f.rotation * glam::DVec3::Z, f.rotation * glam::DVec3::Y);
                    t.viewport.update(cx, |vp, cx| vp.animate_to_direction(-z, y, cx));
                }
            }));
            m.push(MenuEntry::Sep);
            m.push(icon_item(format!("Delete {name}"), "delete", move |t, _, cx| t.delete_mate(id, cx)));
        } else {
            m.push(item("Add selection to folder…", move |t, w, cx| t.folder_from_features(vec![id], w, cx)));
            m.push(MenuEntry::Sep);
            m.push(icon_item("Delete", "delete", move |t, _, cx| t.delete_mate(id, cx)));
        }
        m
    }

    /// Graphics area context menu (instance under the cursor, or the
    /// general menu on empty space).
    pub(super) fn open_graphics_menu(&mut self, top: Option<InstanceId>, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let entries = match top {
            Some(t) if self.ui.menu_handle.is_some() => {
                let handle = self.ui.menu_handle.take();
                let ring = matches!(handle, Some(ManipHandle::Ring(_)));
                let mut m = match handle {
                    Some(ManipHandle::Axis(k)) => vec![
                        item("Align with Z", move |t, _, cx| t.triad_action(TriadAction::AlignZ(k, false), cx)),
                        item("Anti-align with Z", move |t, _, cx| t.triad_action(TriadAction::AlignZ(k, true), cx)),
                    ],
                    Some(ManipHandle::Ring(k)) => vec![
                        item("Rotate 90 deg", move |t, _, cx| t.triad_action(TriadAction::Rotate(k, std::f64::consts::FRAC_PI_2), cx)),
                        item("Rotate 180 deg", move |t, _, cx| t.triad_action(TriadAction::Rotate(k, std::f64::consts::PI), cx)),
                    ],
                    Some(ManipHandle::Center) => vec![item("Move to origin", |t, _, cx| t.triad_action(TriadAction::MoveToOrigin, cx))],
                    _ => Vec::new(),
                };
                self.ui.menu_on_triad = true;
                self.ui.menu_on_ring = ring;
                m.extend(self.instance_menu(t, true, cx));
                self.ui.menu_on_triad = false;
                self.ui.menu_on_ring = false;
                m
            }
            Some(t) => self.instance_menu(t, true, cx),
            // Live (asm-empty-menu-clear-selection): with instances selected, empty space gives their menu, as off the
            // part.
            None if !self.selected.is_empty() => {
                self.ui.menu_off_part = true;
                let m = self.instance_menu(self.selected[0], true, cx);
                self.ui.menu_off_part = false;
                m
            }
            None => {
                // Onshape: Show all | Create Drawing of <assembly>… | Zoom to fit, Isometric.
                let mut m = Vec::new();
                if self.isolate.is_some() || self.ui.transparent.is_some() {
                    m.push(item("Exit isolate", |t, _, cx| {
                        t.exit_isolate(cx);
                    }));
                    m.push(MenuEntry::Sep);
                }
                m.push(item("Show all", |t, _, cx| t.show_all_instances(cx)));
                // Live (asm-empty-menu-show-all): Show all instances while one is hidden.
                if self.assembly(cx).is_some_and(|a| a.instances.iter().any(|i| i.hidden)) {
                    m.push(item("Show all instances", |t, _, cx| t.show_all_instances(cx)));
                }
                // Live (behaviours "skb (10-24) assembly section" (4)): Show all |
                // Edit section view… (section icon) | Turn off section view | —.
                if self.ui.section.as_ref().is_some_and(|s| s.dialog.is_none() && !s.planes.is_empty()) {
                    m.push(icon_item("Edit section view…", "menu-section-view", |t, _, cx| t.edit_section(cx)));
                    m.push(item("Turn off section view", |t, w, cx| t.toggle_section(w, cx)));
                }
                m.push(MenuEntry::Sep);
                let tab = self.tab;
                let aname = self.doc.read(cx).session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
                m.push(icon_item(format!("Create Drawing of {aname}…"), "menu-create-drawing", move |_, w, cx| {
                    let source = Some(noshape_model::drawing::create::DrawingSource { tab, part: None, config: ConfigValues::default(), sketch: None, flat: false });
                    crate::drawing_create::request_create_drawing(crate::drawing_create::CreateRequest { external: None, source, name: Some(aname.clone()) }, w, cx);
                }));
                m.push(MenuEntry::Sep);
                // Live (menus/rmb-asm-empty): no icons, as in the Part Studio.
                m.push(item("Zoom to fit", |t, _, cx| t.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx))));
                m.push(item("Isometric", |t, _, cx| t.view(StandardView::Isometric, cx)));
                // On a section cap: live behaviours "Section view… (Part 2 right-click)", asm43-section s11.
                if let Some(k) = self.ui.cap_hover.filter(|_| self.ui.section.as_ref().is_some_and(|s| s.dialog.is_none())) {
                    m.push(item("View normal to section plane", move |t, _, cx| t.view_normal_to_section(k, cx)));
                }
                if !self.selected.is_empty() || self.selected_mate.is_some() {
                    m.push(item("Clear selection", |t, _, cx| {
                        t.clear_selection();
                        t.refresh_scene(false, cx);
                    }));
                }
                m
            }
        };
        if entries.is_empty() {
            return;
        }
        let view = cx.entity();
        let menu = OsMenu::build(window, cx, move |m, window, cx| fill_menu(m, entries.clone(), view.clone(), window, cx));
        let sub = cx.subscribe(&menu, |this: &mut Self, _, _: &DismissEvent, cx| {
            this.ui.ctx_menu = None;
            cx.notify();
        });
        menu.update(cx, |m, cx| {
            window.focus(&m.focus_handle(cx), cx);
            // Opened above the pointer: the pointer rests on its last row when it is right of the menu's left edge
            // (live, probed 11-08: the edge at the pointer's whole pixel, so a pointer between pixels is on the row,
            // one on a whole pixel on the border).
            let h = m.context_height();
            let (anchor, at) = graphics_menu_place(position, h, window.viewport_size());
            let between = crate::ui_script::pointer_between_pixels(position);
            if between && anchor == Anchor::BottomLeft {
                m.hover_at(position.y - (at.y - h).max(noshape_ui::spaced(2.)));
            }
        });
        self.ui.ctx_menu = Some((position, menu, sub));
        cx.notify();
    }

    /// Mate indicator context menu in the graphics area.
    pub(super) fn open_mate_menu(&mut self, id: MateId, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        // Live 1723: the graphics menus of a mate indicator and a connector glyph.
        let entries = if self.assembly(cx).is_some_and(|a| a.connector(id).is_some()) { self.connector_menu_at(id, true, cx) } else { self.mate_graphics_menu(id, cx) };
        let view = cx.entity();
        let menu = OsMenu::build(window, cx, move |m, window, cx| fill_menu(m, entries.clone(), view.clone(), window, cx));
        let sub = cx.subscribe(&menu, |this: &mut Self, _, _: &DismissEvent, cx| {
            this.ui.ctx_menu = None;
            cx.notify();
        });
        menu.update(cx, |m, cx| {
            window.focus(&m.focus_handle(cx), cx);
            // Opened above the pointer: the pointer rests on its last row when it is right of the menu's left edge
            // (live, probed 11-08: the edge at the pointer's whole pixel, so a pointer between pixels is on the row,
            // one on a whole pixel on the border).
            let h = m.context_height();
            let (anchor, at) = graphics_menu_place(position, h, window.viewport_size());
            let between = crate::ui_script::pointer_between_pixels(position);
            if between && anchor == Anchor::BottomLeft {
                m.hover_at(position.y - (at.y - h).max(noshape_ui::spaced(2.)));
            }
        });
        self.ui.ctx_menu = Some((position, menu, sub));
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Live (probed 11-08): the menu's top-left 2 px under the pointer's pixel; when it doesn't fit below, its bottom 4 px
    /// under it (the pointer on its last row), its top kept 2 px inside the window; its left edge at the pointer's
    /// pixel, or its right edge a pixel left of it near the window's right side.
    pub(super) fn render_graphics_menu(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        let (pos, menu, _) = self.ui.ctx_menu.as_ref()?;
        let (anchor, at) = graphics_menu_place(*pos, menu.read(cx).context_height(), window.viewport_size());
        Some(deferred(anchored().anchor(anchor).position(at).snap_to_window_with_margin(noshape_ui::spaced(2.)).child(menu.clone())).with_priority(3).into_any_element())
    }

    pub(super) fn expand_all(&mut self, expand: bool, cx: &mut Context<Self>) {
        if expand {
            fn walk(nodes: &[InstanceNode], out: &mut HashSet<Vec<InstanceId>>) {
                for n in nodes {
                    if !n.children.is_empty() {
                        out.insert(n.path.clone());
                        walk(&n.children, out);
                    }
                }
            }
            let mut set = HashSet::new();
            walk(&self.result.nodes, &mut set);
            if let Some(a) = self.assembly(cx) {
                for p in &a.patterns {
                    set.insert(vec![InstanceId(p.id.0)]);
                }
                self.ui.expanded_mates.extend(a.mates.iter().map(|m| m.id));
            }
            self.expanded = set;
        } else {
            // Live (asm-root-menu-collapse-all): the Mate features folder folds too.
            self.expanded = HashSet::from([vec![MATE_FEATURES_COLLAPSED]]);
            self.ui.expanded_mates.clear();
        }
        cx.notify();
    }

    /// Rename the assembly tab (top-level assembly row > Rename).
    pub(super) fn rename_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let st2 = st.clone();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = st2.update_in(cx, |s, window, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        })
        .detach();
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let name = st.read(cx).value().trim().to_string();
                let tab = this.tab;
                if !name.is_empty() {
                    this.doc.update(cx, |d, cx| {
                        d.edit_document(&format!("Rename tab : {name}"), cx, |doc| {
                            if let Some(t) = doc.tab_mut(tab) {
                                t.name = name.clone();
                            }
                        })
                    });
                }
                this.ui.rename = None;
                window.focus(&this.focus, cx);
                cx.notify();
            }
        });
        self.ui.rename = Some((RenameRow::Instance(InstanceId::ORIGIN), st, sub));
        cx.notify();
    }

    // ------------------------------------------------------------ list filter

    pub(super) fn ensure_filter_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.filter_input.is_some() {
            return;
        }
        let st = cx.new(|cx| InputState::new(window, cx));
        let sub = cx.subscribe(&st, |this: &mut Self, st, ev: &InputEvent, cx| match ev {
            InputEvent::Change => {
                // No `cx.notify()`: the field's own notification re-renders
                // the view (its ancestor) and the list head; of the cached
                // slices only the rows show the filter.
                this.ui.filter = ListFilter::parse(&st.read(cx).value());
                this.filter_rows_changed(cx);
            }
            InputEvent::Focus | InputEvent::Blur => {
                this.ui.filter_focused = matches!(ev, InputEvent::Focus);
                cx.notify();
            }
            _ => {}
        });
        self.ui.filter_input = Some(st);
        self.ui.filter_sub = Some(sub);
        // Its placeholder is drawn italic over the empty box (`insert_search_box`).
        let st = cx.new(|cx| InputState::new(window, cx));
        self.ui.insert_search_sub = Some(cx.subscribe(&st, |this: &mut Self, st, ev: &InputEvent, cx| {
            // No `cx.notify()`: the field's own notification re-renders the
            // panel around it; of the cached slices only the catalog tree
            // shows the query.
            match ev {
                InputEvent::Change => {
                    this.ui.insert_query = st.read(cx).value().to_string();
                    this.insert_search_changed(cx);
                }
                InputEvent::Focus | InputEvent::Blur => this.ui.insert_search_focused = matches!(ev, InputEvent::Focus),
                _ => {}
            }
        }));
        self.ui.insert_search = Some(st);
        // The placeholder is drawn italic over the empty box (live 610).
        let st = cx.new(|cx| InputState::new(window, cx));
        self.ui.insert_url_ph = "Search or paste URL".into();
        self.ui.insert_url_sub = Some(cx.subscribe(&st, |this: &mut Self, st, ev: &InputEvent, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                let text = st.read(cx).value().trim().to_string();
                this.search_other_documents(text, cx);
            }
        }));
        self.ui.insert_url = Some(st);
    }

    /// i / toolbar Insert: open the Insert dialog, or close it when open.
    pub(super) fn toggle_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.insert_open && self.wait_for_model(Box::new(|this, window, cx| this.toggle_insert(window, cx)), cx) {
            return;
        }
        if self.insert_open {
            self.close_insert(window, cx);
        } else {
            self.close_mate(window, cx);
            // The session is one step of its own (✕ / Esc revert just it).
            self.end_insert_step(cx);
            self.insert_open = true;
            self.ui.insert_typed.clear();
            self.ui.insert_pressed = None;
            // Its list's sort, as last picked.
            self.insert_memory();
            self.ui.insert_inserted.clear();
            self.ui.insert_picked.clear();
            self.ui.insert_clicked = false;
            let session = &self.doc.read(cx).session;
            self.ui.insert_opened = (session.undo_len(), session.undo_tops().1);
            self.ui.insert_dropped = None;
            // Standard content opens on the user's last picks (another tab may have changed them).
            if self.ui.std.editing.is_none() {
                self.ui.std.spec = None;
            }
            self.std_take_selection(cx);
            cx.notify();
        }
    }

    /// "Inserted: N" of the Insert dialog: placed instances inserted since
    /// it opened that still exist (Undo removes them).
    /// The Insert dialog's "Inserted: N": instances inserted since it
    /// opened, including the one still following the cursor (live 04).
    pub(super) fn inserted_count(&self, cx: &App) -> usize {
        let Some(a) = self.assembly(cx) else { return 0 };
        self.ui.insert_inserted.iter().filter(|id| a.instance(**id).is_some()).count()
    }

    /// Cancel the Insert dialog (✕ / Esc): its instances go, the one
    /// following the cursor too (live: nothing is committed before ✓;
    /// "✕ / Esc cancels and removes the inserted instances", behaviours
    /// "Standard content … (2)", 5114).
    pub(super) fn cancel_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inserted = self.placing.take().is_some_and(|ids| !ids.is_empty()) || self.inserted_count(cx) > 0;
        self.placing_point = None;
        self.message = None;
        if !inserted && self.ui.hid_beside_insert {
            // What was hidden beside the dialog shows again (live hm0101-asm-hidebeside s14).
            self.doc.update(cx, |d, cx| d.discard_pending(cx));
        }
        if inserted && self.doc.read(cx).has_pending() {
            let before = self.assembly(cx).cloned();
            self.doc.update(cx, |d, cx| d.discard_pending(cx));
            self.select_only(Vec::new());
            self.offer_restore(before.map(|assembly| CancelledEdit { message: "Assembly insertion has been cancelled.", step: "Insert", assembly }), cx);
        }
        self.close_insert(window, cx);
    }

    /// The blue "… has been cancelled. Restore" bubble for 30 s, as a cancelled sketch's (live asm418-insert-cancel-x:
    /// there 12 s on; vw395-orient-normal: there at 28 s, gone at 31).
    pub(super) fn offer_restore(&mut self, cancelled: Option<CancelledEdit>, cx: &mut Context<Self>) {
        self.ui.cancelled = cancelled;
        let of = |c: &Option<CancelledEdit>| c.as_ref().map(|c| (c.message, c.assembly.instances.len()));
        let shown = of(&self.ui.cancelled);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(30)).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if of(&this.ui.cancelled) == shown {
                    this.ui.cancelled = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Restore: what was cancelled comes back, as one step.
    pub(super) fn restore_cancelled(&mut self, cx: &mut Context<Self>) {
        let Some(c) = self.ui.cancelled.take() else { return };
        self.edit(c.step, cx, |a| *a = c.assembly);
        cx.notify();
    }

    /// Esc in the Insert dialog with instances on the pointer: what the last row picked goes, the dialog and the instances
    /// already dropped stay (live feel mates insert_dialog (2): "Inserted: 0"; a second Esc closes as ✕). Rows picked
    /// before it leave the pointer and stay where they were inserted (live, the Insert dialog's Escape, 12-27).
    pub(super) fn drop_pending_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.gather_picked(cx);
        let Some(on_pointer) = self.placing.take() else { return };
        let ids: Vec<_> = on_pointer.iter().copied().filter(|id| self.ui.place_anchor.contains(id)).collect();
        self.placing_point = None;
        self.ui.place_snap = None;
        self.message = None;
        self.selected.retain(|s| !on_pointer.contains(s));
        self.ui.insert_inserted.retain(|i| !ids.contains(i));
        self.ui.insert_picked.clear();
        if self.inserted_count(cx) == 0 && self.doc.read(cx).has_pending() && !self.ui.hid_beside_insert {
            // Nothing else in the session: the pending step goes whole (no empty step left behind).
            self.doc.update(cx, |d, cx| d.undo(cx));
        } else {
            let states = self.edit_insert(noshape_ops::assembly::DELETE_INSTANCES, cx, |a| {
                let before = a.clone();
                noshape_ops::assembly::delete_instances(a, &ids);
                (before, a.clone())
            });
            self.ui.insert_dropped = states.map(|(before, after)| Box::new(DroppedInsert { ids, before, after }));
        }
        self.schedule_eval(window, cx);
        cx.notify();
    }

    /// Redo in the Insert dialog after its Esc: the part it took back is where its row inserted it, not on the pointer
    /// and not selected (live hm1228-asm-insert-redo). False when there is none, or something else changed since.
    pub(super) fn redo_dropped_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(dropped) = self.ui.insert_dropped.take() else { return false };
        let DroppedInsert { ids, before, after } = *dropped;
        if !self.insert_open || self.assembly(cx) != Some(&after) {
            return false;
        }
        self.edit_insert("Redo insert", cx, |a| *a = before);
        self.ui.insert_inserted.extend(ids);
        self.schedule_eval(window, cx);
        cx.notify();
        true
    }

    /// Undo or Redo in the Insert dialog of what was hidden or shown after an insertion, which stays. False when there is
    /// none: then the session's step goes.
    pub(super) fn undo_insert_hide(&mut self, redo: bool, cx: &mut Context<Self>) -> bool {
        if !self.insert_open || self.inserted_count(cx) == 0 {
            return false;
        }
        let mut hides = std::mem::take(&mut self.ui.insert_hides);
        let (from, to) = if redo { (&mut hides.1, &mut hides.0) } else { (&mut hides.0, &mut hides.1) };
        let Some(step) = from.pop() else {
            self.ui.insert_hides = hides;
            return false;
        };
        let put = if redo { step.1.clone() } else { step.0.clone() };
        to.push(step);
        self.edit_insert(if redo { "Hide" } else { "Show" }, cx, |a| put.put(a));
        self.ui.insert_hides = hides;
        true
    }

    /// The Insert dialog's ✓: nothing while nothing is inserted, also with something hidden beside it (live
    /// hm0101-asm-hidebeside2).
    pub(super) fn accept_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inserted_count(cx) == 0 && self.placing.as_ref().is_none_or(|p| p.is_empty()) {
            return;
        }
        self.close_insert(window, cx);
    }

    /// Close the Insert dialog (checkmark, the toolbar's Insert): an instance still following the cursor is committed
    /// where it was inserted, not at the pointer (live feel mates insert_dialog (3): its Part Studio position).
    pub(super) fn close_insert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ids) = self.placing.clone() {
            // Live (asm-insert-ok-pending, 9423c8f2): ✓ keeps an instance still on the pointer where it was inserted, its
            // Part Studio's position (this dialog's further copies off it: hm1227-asm-insert-rows-again3).
            let mut solved = self.result.solved.clone();
            for (id, pl) in &mut solved.placements {
                if ids.contains(id) {
                    *pl = self.ui.insert_picked.iter().find(|(i, _)| i == id).map(|(_, p)| *p).unwrap_or_default();
                }
            }
            self.ui.place_snap = None;
            self.apply_solved(solved, cx);
            self.finish_placing(true, window, cx);
        }
        // ✓ after an insert deselects everything: an empty assembly's first insert (live workflows-1123 06 s20, 07 s22),
        // an instance placed in the view (asm-insert-place-twice-ok s8), a face the pointer came down on
        // (asm418-insert-part1-twice s14). Nothing inserted: the selection stays (sc17-auto-size-hole s15).
        let first = !self.selected.is_empty() && self.selected.iter().all(|s| self.ui.inserted_selection.contains(s));
        if first || !self.ui.insert_inserted.is_empty() {
            self.clear_selection();
            self.refresh_scene(false, cx);
        }
        self.insert_open = false;
        self.ui.insert_dropped = None;
        self.ui.hid_beside_insert = false;
        self.ui.insert_hides = Default::default();
        self.end_insert_step(cx);
        let (steps, redo) = self.ui.insert_opened;
        self.doc.update(cx, |d, cx| match d.session.undo_tops().1 {
            Some(step) if Some(step) != redo && d.session.undo_len() == steps => d.forget_redo_of(step, cx),
            _ => {}
        });
        // Rescanned next time; the opened document and category stay.
        self.ui.insert_other_docs = None;
        self.ui.std.auto_size = false;
        self.ui.std.holes.clear();
        self.ui.std.flip = false;
        self.update_capture(cx);
        cx.notify();
    }

    pub(super) fn set_list_filter(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(st) = &self.ui.filter_input {
            st.update(cx, |s, cx| s.set_value(text.to_string(), window, cx));
        }
        self.ui.filter = ListFilter::parse(text);
        cx.notify();
    }

    /// Filter box with its colon-command dropdown (top of the instance list);
    /// focused and empty, live's help popover under it.
    pub(super) fn render_list_filter(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(st) = self.ui.filter_input.clone() else { return div().into_any_element() };
        let view = cx.entity();
        let current = self.ui.filter.clone();
        // Onshape filter row (live assembly/10): funnel, a 30 px "Filter by name"
        // box (1 px #aaa, radius 3, italic gray placeholder), then the ≡ list button.
        // Live assembly/752: the funnel turns blue while the filter has text.
        let funnel = Button::new("asm-filter-cmds").ghost().child(crate::assets::icon(if current.is_empty() { "filter" } else { "filter-active" }, 20., cx)).mr(noshape_ui::spaced(-2.)).p_0().map(|b| noshape_ui::icon_square(b, 22., 26.)).map(noshape_ui::search_sign).tooltip("Filter assembly contents").os_dropdown_menu("asm-filter-cmds-dd", false, move |mut menu, _, _| {
            for c in FilterCommand::ALL {
                let v = view.clone();
                let current = current.clone();
                menu = menu.item(crate::os_menu::OsMenuItem::new(format!("{}  {}", c.label(), c.token())).checked(current.commands.contains(&c)).on_click(move |_, window, cx| {
                    v.update(cx, |this, cx| {
                        let text = this.ui.filter_input.as_ref().map(|s| s.read(cx).value().to_string()).unwrap_or_default();
                        let mut words: Vec<String> = text.split_whitespace().map(|w| w.to_string()).collect();
                        if let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case(c.token())) {
                            words.remove(i);
                        } else {
                            words.insert(0, c.token().to_string());
                        }
                        this.set_list_filter(&words.join(" "), window, cx);
                    })
                }));
            }
            menu
        });
        let typed = crate::ui_script::mark(div().flex_1().child(crate::ui::input_with_placeholder(&st, "Filter by name", cx).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::search_text(noshape_ui::room(5.)))), || "field:Filter by name".into());
        let field = noshape_ui::search_input(div())
            .id("asm-filter-box")
            // Live (dom/assembly-lists): the box has the funnel's tooltip.
            .tooltip(crate::ui::tooltip("Filter assembly contents"))
            .child(typed)
            .when(self.ui.filter_focused && self.ui.filter.is_empty(), |d| d.child(crate::ui::popup_under(31.).child(deferred(anchored().child(filter_help())).with_priority(2))));
        // Live assembly/750–753: a toggle (no menu) beside the box.
        let flat = noshape_ui::search_toggle(div().id("asm-filter-flat").debug_selector(|| "asm-filter-flat".into()), self.ui.filter_flat, crate::assets::icon("instance-list-view", 20., cx))
            .tooltip(|w, cx| gpui_kit::component::tooltip::Tooltip::new("Show search results as list").build(w, cx))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.ui.filter_flat = !this.ui.filter_flat;
                cx.notify();
            }));
        // The whole box takes clicks and shows the I-beam.
        let field = gpui_kit::base::input::input_frame(field);
        noshape_ui::search_line(div()).child(noshape_ui::search_box(div()).child(funnel).child(field)).child(flat).into_any_element()
    }

    /// Does an instance row pass the list filter?
    pub(super) fn instance_passes(&self, inst: &Instance, node: Option<&InstanceNode>, cx: &App) -> bool {
        let f = &self.ui.filter;
        if f.is_empty() {
            return true;
        }
        if !f.wants_instances() {
            return false;
        }
        let kind = match inst.source {
            InstanceSource::Assembly { .. } => RowKind::Assembly,
            _ if self.linked_assembly(inst.id).is_some() => RowKind::Assembly,
            _ => RowKind::Part,
        };
        let warning = self.instance_warning(inst.id, cx).is_some();
        f.matches(&RowInfo { kind, name: &inst.name, error: node.is_some_and(|n| n.error.is_some()), warning, suppressed: inst.suppressed, hidden: inst.hidden, has_limits: false })
    }

    /// Does a folder row pass the list filter (`:folder`, or its name)?
    pub(super) fn folder_passes(&self, folder: &noshape_model::assembly::ListFolder) -> bool {
        let f = &self.ui.filter;
        !f.is_empty() && f.matches(&RowInfo { kind: RowKind::Folder, name: &folder.name, error: false, warning: false, suppressed: false, hidden: false, has_limits: false })
    }

    /// Does a mate feature row pass the list filter?
    pub(super) fn feature_passes(&self, kind: RowKind, name: &str, error: bool, suppressed: bool, hidden: bool, has_limits: bool) -> bool {
        let f = &self.ui.filter;
        if f.is_empty() {
            return true;
        }
        f.wants_mate_features() && f.matches(&RowInfo { kind, name, error, warning: false, suppressed, hidden, has_limits })
    }

    // ------------------------------------------------------------ S shortcut toolbar

    pub(super) fn toggle_mini_toolbar(&mut self, cx: &mut Context<Self>) {
        if self.ui.mini_toolbar.take().is_none() {
            self.ui.mini_toolbar = Some(self.pointer);
        }
        cx.notify();
    }

    /// The S shortcut toolbar (live behaviours "Assembly" S toolbar): at the
    /// cursor (left = x + 10, top = y − 30), 30 px tools at a 34 px pitch,
    /// five per row, on rgba(255,255,255,.95), no border, square corners, a
    /// 0 5 10 shadow, no tooltips; the ticked tools of Preferences › Shortcut
    /// toolbars › Assembly in list order (`AsmToolbarPrefs`).
    pub(super) fn render_mini_toolbar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.ui.mini_toolbar?;
        let ticked = AsmToolbarPrefs::load().shortcut_tools();
        let shown: Vec<(&'static str, &'static str)> = shortcut_catalog().into_iter().filter(|(id, _, _)| ticked.iter().any(|t| t == id)).map(|(id, _, icon)| (id, icon)).collect();
        let tools = shown.into_iter().map(|(id, icon)| {
            noshape_ui::quick_tool(SharedString::from(format!("asm-mini-{id}")))
                .child(crate::assets::icon(icon, 20., cx))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.ui.mini_toolbar = None;
                        this.run_toolbar_tool(id, window, cx);
                        cx.notify();
                    }),
                )
                .into_any_element()
        });
        let tools: Vec<AnyElement> = tools.collect();
        Some(
            div()
                .id("asm-mini-toolbar")
                .occlude()
                .absolute()
                .left(px(at.x as f32 + 10.))
                .top(px((at.y as f32 - 30.).max(0.)))
                .px(noshape_ui::spaced(4.5))
                .bg(noshape_ui::role::assembly_value_tag())
                .map(noshape_ui::form_edge)
                .map(noshape_ui::quick_bar)
                .child(noshape_ui::quick_rows(tools, 4., 1.))
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ shortcut sheet

    /// Shift+/ toggles the Keyboard shortcuts sheet (app-core's, shared by
    /// the studios; it replaced the assembly's own short list), on its
    /// Assembly tab.
    pub(super) fn toggle_shortcut_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.shortcut_sheet.take().is_some() {
            window.focus(&self.focus, cx);
        } else {
            let sheet = crate::shortcut_sheet::ShortcutSheet::open(crate::shortcuts::Tab::Assembly, window, cx);
            let sub = cx.subscribe_in(&sheet, window, |this: &mut Self, _, _: &DismissEvent, window, cx| this.toggle_shortcut_sheet(window, cx));
            self.ui.shortcut_sheet = Some((sheet, sub));
        }
        cx.notify();
    }
}

// ---------------------------------------------------------------- Animate mate

/// Animate playback type (Onshape: Single, Reciprocate, Loop).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Playback {
    Single,
    Reciprocate,
    Loop,
}

impl Playback {
    /// The Playback type select's text.
    pub fn label(self) -> &'static str {
        match self {
            Playback::Single => "Single",
            Playback::Reciprocate => "Reciprocate",
            Playback::Loop => "Loop",
        }
    }
}

/// Animate mate dialog state.
pub struct AnimState {
    pub mate: MateId,
    /// Driven free value (0 = Rz, 1..3 = Tx/Ty/Tz).
    pub dof: usize,
    pub start: Entity<crate::quantity_field::QuantityInput>,
    pub end: Entity<crate::quantity_field::QuantityInput>,
    pub steps: Entity<crate::quantity_field::QuantityInput>,
    /// Position along start..end (0..1) and direction.
    pub t: f64,
    pub dir: f64,
    pub playing: bool,
    /// ▶ was pressed once: Current value shows (live 53: empty before).
    pub played: bool,
    pub playback: Playback,
    pub busy: bool,
    pub current: f64,
    pub task: Option<Task<()>>,
    /// Preview from the mate dialog's Animate button (no Animate dialog).
    pub preview: bool,
    /// The DOF chip is filled (live: auto-filled for one DOF, empty for
    /// several until picked in "Select degree of freedom").
    pub chosen: bool,
    /// The "Select degree of freedom" chooser is open.
    pub chooser: bool,
}

impl AnimState {
    pub fn angular(&self) -> bool {
        self.dof == 0
    }

    /// The dialog's Current value, empty until played. Live: the needed decimals only, a space, the unit ("3.6 deg"; no °).
    pub fn current_text(&self, units: &noshape_units::UnitPrefs) -> String {
        if !self.played {
            return String::new();
        }
        if self.angular() {
            return format!("{} deg", trim_number(self.current.to_degrees()));
        }
        format!("{} {}", trim_number(self.current / units.si_factor(noshape_units::Dim::LENGTH)), units.length.symbol())
    }
}

/// A mate's degrees of freedom in live's Animate chooser order (shared
/// with the agent API's assembly_animate).
pub(super) use noshape_ops::assembly::anim_dofs;

/// The mate dialog's Animate preview: out and back in 90 frames (live feel mates.json: MATE_PLAY_NO_OF_FRAMES;
/// ~1.5 s at 60 fps).
const PREVIEW_FRAMES: f64 = 90.0;
/// Ascender of the mate value text (px; Onshape dimension text is 16 px, behaviours "Entity colours").
const VALUE_TEXT_ASC: f64 = 11.5;

/// Live's mate angle label number: up to 3 decimals, trailing zeros dropped
/// ("275.326", and "0" at 0°; qa5 MT7).
pub fn mate_angle_label(deg: f64) -> String {
    let t = noshape_units::to_fixed(deg, 3);
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
}
/// A mate's angle as the sweep of its value arc, in [0, 2π): an angle that
/// reads 0 or 360 at the label's 3 decimals is 0, no arc (MATE-ANGLE-360: a
/// Revolute at 0° solved to -1e-12 drew the full circle with "360°").
pub fn mate_angle_sweep(rad: f64) -> f64 {
    let s = rad.rem_euclid(std::f64::consts::TAU);
    let eps = 0.0005f64.to_radians();
    if s < eps || std::f64::consts::TAU - s < eps { 0.0 } else { s }
}

/// Onshape `PREVIEW_ANGULAR_DIMENSION_RADIUS_PIXEL_SIZE`.
const VALUE_ARC_RADIUS_PX: f64 = 80.0;

/// One mate value shown as a dimension (see [`AssemblyView::value_dims`]).
pub(super) struct ValueDim {
    pub mate: MateId,
    /// Value index as in `MateStatus::values` (0 rotation, 1..3 X/Y/Z).
    pub ix: usize,
    pub text: String,
    /// Text centre and in-plane axes; ascender (world units).
    pub center: DVec3,
    pub x: DVec3,
    pub y: DVec3,
    pub asc: f64,
    pub shape: ValueShape,
}

pub(super) enum ValueShape {
    Arc(crate::assembly_scene::ValueArc),
    Line(crate::assembly_scene::ValueLine),
}

impl AssemblyView {
    fn anim_defaults(&self, m: &Mate, dof: usize, cx: &App) -> (String, String) {
        noshape_ops::assembly::anim_defaults(m, dof, &self.units(cx))
    }

    /// Mate (or mate indicator) context menu > Animate: open the Animate
    /// dialog for the selected mate (paused; Play starts it).
    pub(super) fn start_animation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let animatable = |m: &&Mate| !noshape_model::assembly::eval::mate_dofs(m.mate_type).is_empty();
        let pick = self.selected_mate.and_then(|id| asm.mate(id)).filter(animatable).or_else(|| asm.mates.iter().filter(|m| !m.suppressed).find(animatable));
        let Some(m) = pick.cloned() else {
            self.message = Some((false, "Select a mate with degrees of freedom to animate.".into()));
            cx.notify();
            return;
        };
        self.stop_animation(window, cx);
        let dofs = anim_dofs(m.mate_type);
        let dof = dofs[0];
        let chosen = dofs.len() == 1;
        let (a, b) = if chosen { self.anim_defaults(&m, dof, cx) } else { (String::new(), String::new()) };
        let [start, end] = self.anim_value_inputs(dof == 0, a, b, window, cx);
        let steps = self.anim_steps_input("300".into(), window, cx);
        let current = self.result.solved.mate_values.get(&m.id).map(|v| v[dof]).unwrap_or(0.0);
        self.selected_mate = Some(m.id);
        self.anim = Some(AnimState { mate: m.id, dof, start, end, steps, t: 0.0, dir: 1.0, playing: false, played: false, playback: Playback::Reciprocate, busy: false, current, task: None, preview: false, chosen, chooser: false });
        cx.notify();
    }

    /// Mate dialog ▶ Animate (live 575, 2959): the mate's first degree of freedom runs from the mate's zero out to a
    /// full turn (a slider: a quarter of the view's width at the connector) and back, or from its lower limit to its
    /// upper and back, over 90 frames; then the preview returns to the start pose. ▶ stays ▶.
    pub(super) fn toggle_mate_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.anim.as_ref().is_some_and(|a| a.preview) {
            return;
        }
        let Some(m) = self.mate.as_ref().and_then(|s| s.dialog.read(cx).to_mate(cx)) else {
            self.message = Some((false, "Select two mate connectors first.".into()));
            if let Some(d) = self.mate.as_ref().map(|s| s.dialog.clone()) {
                d.update(cx, |d, cx| {
                    d.animating = false;
                    cx.notify();
                });
            }
            cx.notify();
            return;
        };
        let Some(&(dof, _)) = noshape_model::assembly::eval::mate_dofs(m.mate_type).first() else { return };
        let now = self.result.solved.mate_values.get(&m.id).map(|v| v[dof]).unwrap_or(0.0);
        let key = ["rz", "x", "y", "z"][dof.min(3)];
        let limited = m.limits.iter().any(|(k, l)| k == key && l.min.is_some() && l.max.is_some());
        let (a, mut b) = self.anim_defaults(&m, dof, cx);
        if dof != 0 && !limited {
            let units = self.units(cx);
            let vp = self.viewport.read(cx);
            let at = self.result.connector_world(&m.a, &units).map_or(DVec3::ZERO, |f| f.origin);
            // Metres a pixel spans at the connector's depth: the ray 100 px to the side of it, at that depth.
            let m_per_px = vp.project(at).map(|p| {
                let (o, d) = vp.ray(p + glam::DVec2::new(100.0, 0.0));
                (o + d * (at - o).dot(d) - at).length() / 100.0
            });
            if let Some(m) = m_per_px.filter(|m| *m > 0.0) {
                b = noshape_units::format_quantity(noshape_units::Quantity::meters(0.25 * vp.size().x * m), &units);
            }
        }
        let steps = PREVIEW_FRAMES;
        let [start, end] = self.anim_value_inputs(dof == 0, a, b, window, cx);
        let steps = self.anim_steps_input(format!("{steps}"), window, cx);
        self.anim = Some(AnimState { mate: m.id, dof, start, end, steps, t: 0.0, dir: 1.0, playing: false, played: true, playback: Playback::Single, busy: false, current: now, task: None, preview: true, chosen: true, chooser: false });
        self.play_animation(cx);
    }

    /// The preview ran its course: back to the start pose, ▶ released.
    pub(super) fn finish_mate_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.anim = None;
        if let Some(d) = self.mate.as_ref().map(|s| s.dialog.clone()) {
            d.update(cx, |d, cx| {
                d.animating = false;
                cx.notify();
            });
        }
        self.schedule_eval(window, cx);
    }

    /// Open the "Select degree of freedom" chooser (multi-DOF mates).
    pub(super) fn open_dof_chooser(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.anim.as_ref().filter(|a| !a.preview).and_then(|a| self.assembly(cx).and_then(|asm| asm.mate(a.mate)).map(|m| m.mate_type)) else { return };
        if anim_dofs(t).len() > 1
            && let Some(a) = &mut self.anim
        {
            a.chooser = true;
        }
        cx.notify();
    }

    fn set_anim_dof(&mut self, dof: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mid) = self.anim.as_ref().map(|a| a.mate) else { return };
        let Some(m) = self.assembly(cx).and_then(|a| a.mate(mid).cloned()) else { return };
        let (a, b) = self.anim_defaults(&m, dof, cx);
        // The fields take the new degree of freedom's unit (deg / mm).
        let [start, end] = self.anim_value_inputs(dof == 0, a, b, window, cx);
        if let Some(an) = &mut self.anim {
            an.dof = dof;
            an.t = 0.0;
            an.chosen = true;
            an.chooser = false;
            an.start = start;
            an.end = end;
        }
        cx.notify();
    }

    /// The Animate dialog's Start / End value fields: Onshape's number
    /// field (live "Input behaviour outside feature dialogs"), in degrees for
    /// a rotation and lengths for a translation.
    fn anim_value_inputs(&self, angular: bool, start: String, end: String, window: &mut Window, cx: &mut Context<Self>) -> [Entity<crate::quantity_field::QuantityInput>; 2] {
        use crate::quantity_field::{QuantityInput, QuantitySpec};
        let units = self.units(cx);
        let variables = self.variable_scope(cx);
        let dim = if angular { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let mut mk = |text: String, label: &'static str| {
            let vars = variables.clone();
            cx.new(|cx| {
                let mut q = QuantityInput::new(text, QuantitySpec::quantity(dim).label(label), units, window, cx);
                q.set_variables(vars, cx);
                q
            })
        };
        [mk(start, "Start value"), mk(end, "End value")]
    }

    /// The Animate dialog's Steps field (a count).
    fn anim_steps_input(&self, text: String, window: &mut Window, cx: &mut Context<Self>) -> Entity<crate::quantity_field::QuantityInput> {
        use crate::quantity_field::{QuantityInput, QuantitySpec};
        let units = self.units(cx);
        let variables = self.variable_scope(cx);
        cx.new(|cx| {
            let mut q = QuantityInput::new(text, QuantitySpec::count().label("Steps"), units, window, cx);
            q.set_variables(variables, cx);
            q
        })
    }

    /// Start / end values and step count from the dialog fields.
    fn anim_range(&self, cx: &App) -> Option<(f64, f64, u32)> {
        let a = self.anim.as_ref()?;
        let ev = |st: &Entity<crate::quantity_field::QuantityInput>| st.read(cx).value();
        let steps = a.steps.read(cx).value().map(|v| v.round().max(0.) as u32).unwrap_or(60).max(2);
        // Up to 100 revolutions.
        let lim = |v: f64| if a.angular() { v.clamp(-100.0 * std::f64::consts::TAU, 100.0 * std::f64::consts::TAU) } else { v };
        Some((lim(ev(&a.start)?), lim(ev(&a.end)?), steps))
    }

    pub(super) fn play_animation(&mut self, cx: &mut Context<Self>) {
        if self.anim.as_ref().is_some_and(|a| !a.chosen) {
            return;
        }
        let Some((start, end, steps)) = self.anim_range(cx) else {
            self.message = Some((true, "Enter valid start and end values.".into()));
            cx.notify();
            return;
        };
        let Some(a) = &mut self.anim else { return };
        if a.playback == Playback::Single && ((a.dir > 0.0 && a.t >= 1.0) || (a.dir < 0.0 && a.t <= 0.0)) {
            // Single playback finished: play again from the start.
            a.t = if a.dir > 0.0 { 0.0 } else { 1.0 };
        }
        a.playing = true;
        a.played = true;
        // 60 steps per second, so more steps play slower; time based, so a
        // slow frame (solve + redraw) skips steps instead of slowing down.
        // Live steps by (end − start) / Steps and stays on those values
        // (behaviours "Animate mate: Current value": 1.2° steps, 3.6, 4.8, 12).
        let step = 1.0 / steps.max(1) as f64;
        let mut last = std::time::Instant::now();
        a.task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let job = this.update(cx, |this: &mut Self, cx| {
                    let a = this.anim.as_mut()?;
                    if !a.playing || a.busy {
                        return a.playing.then_some(None);
                    }
                    let now = std::time::Instant::now();
                    let frames = (now.duration_since(last).as_secs_f64() * 60.0).clamp(1.0, 30.0).round();
                    last = now;
                    a.t = ((a.t / step).round() + a.dir * frames) * step;
                    if a.t > 1.0 + 1e-9 || a.t < -1e-9 {
                        match a.playback {
                            Playback::Single => {
                                a.t = a.t.clamp(0.0, 1.0);
                                a.playing = false;
                                a.task = None;
                                let preview = a.preview;
                                this.ui.preview_done = preview;
                                cx.notify();
                                return None;
                            }
                            Playback::Loop => a.t = if a.dir > 0.0 { 0.0 } else { 1.0 },
                            Playback::Reciprocate => {
                                a.dir = -a.dir;
                                a.t = a.t.clamp(0.0, 1.0);
                            }
                        }
                    }
                    // The dialog's preview runs out and back (a triangle), the Animate panel's straight.
                    let shape = if a.preview { 1.0 - (2.0 * a.t - 1.0).abs() } else { a.t };
                    let v = start + (end - start) * shape;
                    a.current = v;
                    a.busy = true;
                    let (mate, dof) = (a.mate, a.dof);
                    let start: HashMap<InstanceId, Placement> = this.result.solved.placements.iter().cloned().collect();
                    Some(Some((this.result.prepared.clone(), SolveOptions { hold_values: vec![(mate, dof, v)], start: Some(start), nested_start: Some(this.result.solved.nested.clone()), ..Default::default() })))
                });
                let Ok(Some(job)) = job else { break };
                let Some((prepared, opts)) = job else { continue };
                let solved = cx.background_spawn(async move { prepared.solve(&opts) }).await;
                let ok = this.update(cx, |this: &mut Self, cx| {
                    if let Some(a) = &mut this.anim {
                        a.busy = false;
                    }
                    this.apply_solved(solved, cx);
                    this.rebuild_scene(true, cx);
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        }));
        cx.notify();
    }

    /// Stop: the assembly stays at the current value.
    pub(super) fn stop_animation(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(a) = &mut self.anim {
            a.playing = false;
            a.task = None;
        }
        cx.notify();
    }

    pub(super) fn close_animation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The animated mate is no longer selected (live asm-mate-menu-animate).
        if let Some(a) = self.anim.take()
            && self.selected_mate == Some(a.mate)
        {
            self.selected_mate = None;
        }
        // The keyboard goes back to the view (its fields are gone; Alt+C's
        // tool search then got no typing).
        window.focus(&self.focus, cx);
        // Back to the document's positions (animation is not saved).
        self.schedule_eval(window, cx);
    }

    pub(super) fn render_anim_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(a) = &self.anim else { return div().into_any_element() };
        let Some(m) = self.assembly(cx).and_then(|x| x.mate(a.mate).cloned()) else { return div().into_any_element() };
        let units = self.units(cx);
        let current = a.current_text(&units);
        let (playing, pb, dof, reversed) = (a.playing, a.playback, a.dof, a.dir < 0.0);
        let dofs = anim_dofs(m.mate_type);
        let chosen = a.chosen;
        let chooser_open = a.chooser;
        // Onshape's "Animate mate" dialog: the DOF chip box, right-aligned
        // fields, Playback type ▾ + reverse, Current value, ▶ ■ and ?.
        use crate::os_ui as os;
        let field = |label: &'static str, st: &Entity<crate::quantity_field::QuantityInput>| os::param_row_plain(label, st.clone()).into_any_element();
        let axis_of = |ix: usize| match ix {
            0 => ("⟳", "z"),
            1 => ("↹", "x"),
            2 => ("↹", "y"),
            _ => ("↹", "z"),
        };
        let chip = |ix: usize| {
            let (g, ax) = axis_of(ix);
            format!("{g} - {ax} - {}", m.name)
        };
        let chip_rows: Vec<AnyElement> = chosen
            .then(|| {
                os::query_row("anim-dof-chip", chip(dof))
                    .child(
                        // Live (dom/dialog-animate): a 20 x 24 "×" span (5 px left pad), 8 x 7 px ink, #666.
                        div().id("anim-dof-x").map(|d| if noshape_ui::floating() { os::query_x(d) } else { d.w(noshape_ui::length::slot_sm()).h(noshape_ui::md(24.)).pl(noshape_ui::spaced(5.)).flex().items_center().child(crate::ui::glyph("ui-clear", 10., noshape_ui::role::icon_faint())) }).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            if let Some(a) = &mut this.anim {
                                (a.playing, a.task, a.chosen) = (false, None, false);
                            }
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .into_iter()
            .collect();
        // Live dom dialog-animate: the chip box, 5 px, then 26 px rows.
        // Clicking it (or the mate's row) opens "Select degree of freedom".
        let dof_box = os::query_box("anim-dof", "Mate DOF to animate", true, chip_rows).cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_dof_chooser(cx)));
        let mut body = v_flex().px(noshape_ui::inset(3.)).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(2.)).child(dof_box).child(div().h(noshape_ui::spaced(5.)));
        if chooser_open && dofs.len() > 1 {
            // Live (dom/animate-dof-chooser-cylindrical.txt): `div.mate-dof-chooser`,
            // one row per DOF.
            let mut list = v_flex()
                .id("anim-dof-chooser")
                .mx(noshape_ui::spaced(3.))
                .mb(noshape_ui::spaced(5.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_subtle())
                .shadow(noshape_ui::control_shadow(3., 4., 0.2))
                .map(noshape_ui::page_popover)
                .child(div().px(noshape_ui::spaced(6.)).py(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child("Select degree of freedom"));
            for ix in dofs {
                list = list.child(
                    div()
                        .id(SharedString::from(format!("anim-dof-{ix}")))
                        .h(noshape_ui::md(24.))
                        .px(noshape_ui::spaced(6.))
                        .flex()
                        .items_center()
                        .text_size(noshape_ui::text_step(13.33))
                        .text_color(noshape_ui::role::text_primary())
                        .cursor_pointer()
                        .map(noshape_ui::list_item)
                        .hover(|d| d.bg(noshape_ui::role::row_hover()))
                        .child(chip(ix))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.set_anim_dof(ix, window, cx))),
                );
            }
            body = body.child(list);
        }
        let view = cx.entity();
        let pb_label = pb.label();
        // Live: 110 px, the text 6 px in, an 8x4 #333 caret 6 px from the right.
        let playback = Button::new("anim-playback")
            .debug_selector(|| "anim-playback".into())
            .ghost()
            .small()
            .w(noshape_ui::text_width(110.))
            .px(px(0.))
            .when(noshape_ui::floating(), |b| b.w_full().h(noshape_ui::md(0.)).px(px(noshape_ui::t().space.xs) + noshape_ui::hairline()).rounded(px(noshape_ui::t().radius.control)))
            .child(h_flex().w_full().pl(noshape_ui::typed_side(6.)).pr(noshape_ui::spaced(6.)).child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(pb_label)).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary())))
            .os_dropdown_menu("anim-playback-dd", true, move |mut menu, _, _| {
                for (label, v) in [("Single", Playback::Single), ("Reciprocate", Playback::Reciprocate), ("Loop", Playback::Loop)] {
                    let view = view.clone();
                    menu = menu.item(crate::os_menu::OsMenuItem::new(label).checked(v == pb).on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            if let Some(a) = &mut this.anim {
                                a.playback = v;
                            }
                            cx.notify();
                        })
                    }));
                }
                menu
            });
        let icon_btn = |id: &'static str, icon: &'static str, tip: &'static str, on: bool| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .size(noshape_ui::item_height(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(!noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())).when(on, |d| d.bg(noshape_ui::role::state_pressed())))
                .map(|d| noshape_ui::pane_flip(d, on))
                .tooltip(crate::ui::tooltip(tip))
                .map(|d| crate::ui_script::mark(d, || format!("button:{tip}")))
                .child(crate::ui::glyph(icon, 20., noshape_ui::role::text_primary()))
        };
        body = body
            .child(field("Start value", &a.start))
            .child(field("End value", &a.end))
            .child(field("Steps", &a.steps))
            .child(
                // Live (dom dialog-animate): the dialog's full 220 px: an 84 px
                // label column (5 px in), the 110 px select, the 26 px toggle.
                {
                    let reverse = icon_btn("anim-reverse", "flip-circular-opposite", "Reverse playback", reversed).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(a) = &mut this.anim {
                            a.dir = -a.dir;
                        }
                        cx.notify();
                    }));
                    let picker = div().id("anim-playback-field").tooltip(crate::ui::tooltip("Playback type")).when(noshape_ui::floating(), |d| d.h(noshape_ui::md(24.))).map(noshape_ui::input_box).when(noshape_ui::floating(), |d| d.p_0().border_0()).child(playback);
                    match noshape_ui::floating() {
                        true => noshape_ui::form_field(Some("Playback type".into_any_element()), None, picker, vec![reverse.into_any_element()]).pt(px(noshape_ui::row_gap(0.))),
                        false => h_flex()
                            .h(noshape_ui::item_height(28.))
                            .mx(noshape_ui::spaced(-3.))
                            .child(div().w(noshape_ui::text_width(84.)).flex_none().pl(noshape_ui::spaced(5.)).whitespace_nowrap().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child("Playback type"))
                            .child(picker.w(noshape_ui::text_width(110.)).flex_none().border_b_1().border_color(noshape_ui::role::border_subtle()))
                            .child(reverse),
                    }
                },
            )
            .child(os::param_row("Current value", div().h(noshape_ui::md(25.)).flex().items_center().justify_end().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(current)))
            .child(
                // Live: ▶ at the dialog's left edge, ■ 29 px on (26 px buttons).
                h_flex()
                    .mt(px(noshape_ui::row_gap(0.)))
                    .h(noshape_ui::md(30.))
                    .ml(noshape_ui::inset(-3.))
                    .joined()
                    .gap(noshape_ui::between(3.))
                    .child(icon_btn("anim-play", "anim-play", "Play", playing).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if !this.anim.as_ref().is_some_and(|a| a.playing) {
                            this.play_animation(cx);
                        }
                    })))
                    .child(icon_btn("anim-stop", "anim-stop", "Stop", false).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        if this.anim.as_ref().is_some_and(|a| a.playing) {
                            this.stop_animation(window, cx);
                        }
                    })))
                    .child(div().flex_1())
                    .child(crate::ui::help_mark("Animate", noshape_ui::role::icon_help()).mr(noshape_ui::inset(4.))),
            );
        // Live dom dialog-animate: 220 px, the plain grey ×.
        Self::panel_frame_with("Animate mate", 220., body, cx.listener(|this, _: &ClickEvent, window, cx| this.close_animation(window, cx)), "anim-close").into_any_element()
    }
}

// ---------------------------------------------------------------- display states, show mates, replace

impl AssemblyView {
    /// Relation dialog: a mate picked in the list or the graphics fills the
    /// first empty mate field (Screw: its single field).
    pub(super) fn pick_relation_mate(&mut self, id: MateId, cx: &mut Context<Self>) {
        let Some(r) = &mut self.relation else { return };
        // The Mate(s) query: a picked mate toggles; a screw takes one mate,
        // the others two (a third pick replaces the second). Each is an Undo step (live asm42-gear-delete-mate s42).
        r.note();
        if r.b == Some(id) {
            r.b = None;
        } else if r.a == Some(id) {
            r.a = r.b.take();
        } else if r.a.is_none() || r.kind == RelationType::Screw {
            r.a = Some(id);
        } else {
            r.b = Some(id);
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// h / toolbar: Show mates mode (hovered instance shows its mates, click pins).
    pub(super) fn toggle_show_mates_mode(&mut self, cx: &mut Context<Self>) {
        self.show_mates_mode = !self.show_mates_mode;
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// Toolbar Replace instance: the Replace instance dialog with the
    /// selected instances (none: an empty, active field; live 833, no notice).
    pub(super) fn replace_selected(&mut self, cx: &mut Context<Self>) {
        let tops: Vec<InstanceId> = self.selected.iter().copied().filter(|id| self.assembly(cx).is_some_and(|a| a.instance(*id).is_some())).collect();
        self.open_replace_with(tops, cx);
    }

    pub(super) fn toggle_display_states(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.display_states = !self.ui.display_states;
        // Live 1729: reopened, the select is back on its placeholder.
        self.ui.ds_selected = None;
        self.ui.ds_renaming = None;
        self.ui.ds_duplicate = false;
        self.ui.ds_name_let_go = false;
        if self.ui.ds_name.is_none() {
            self.ui.ds_name = Some(cx.new(|cx| InputState::new(window, cx).placeholder("New display state name")));
        }
        // Live asm-dstates-1118: the name box has the keyboard (name + Enter saves the current visibility).
        if let Some(st) = self.ui.ds_name.clone().filter(|_| self.ui.display_states) {
            st.update(cx, |s, cx| s.focus(window, cx));
        }
        cx.notify();
    }

    /// Choosing a state in the select applies it at once.
    pub(super) fn choose_display_state(&mut self, i: usize, cx: &mut Context<Self>) {
        self.ui.ds_selected = Some(i);
        let name = self.assembly(cx).and_then(|a| a.display_states.get(i).map(|d| d.name.clone())).unwrap_or_default();
        self.edit(&format!("Apply display state : {name}"), cx, |a| a.apply_display_state(i));
        cx.notify();
    }

    fn add_display_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(st) = self.ui.ds_name.clone() else { return };
        let name = st.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        // Live 1729: refused, the name stays in the box and a red line says why.
        if self.assembly(cx).is_some_and(|a| a.display_states.iter().any(|d| d.name == name)) {
            self.ui.ds_duplicate = true;
            cx.notify();
            return;
        }
        self.ui.ds_duplicate = false;
        self.edit(&format!("Add display state : {name}"), cx, |a| a.save_display_state(&name));
        self.ui.ds_selected = self.assembly(cx).map(|a| a.display_states.len().saturating_sub(1));
        st.update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    /// Live (dom/skasm-g30-display-states, 1729): a 265 px panel "Display
    /// states" ✕: the name box and [+]; then "No display states created", or
    /// a select ("Select a display state", the states sorted by name; picking
    /// one applies it) with ⟳ (enabled only while the visibility differs from
    /// the state), ✎ (rename in place: Enter commits, Esc cancels) and ⊗
    /// (removes it at once).
    pub(super) fn render_display_states(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let states: Vec<String> = self.assembly(cx).map(|a| a.display_states.iter().map(|d| d.name.clone()).collect()).unwrap_or_default();
        let sel = self.ui.ds_selected.filter(|i| *i < states.len());
        let differs = sel.is_some_and(|i| self.assembly(cx).is_some_and(|a| !a.matches_display_state(i)));
        let icon_button = |id: &'static str, icon: &'static str, tip: &'static str, enabled: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .w(noshape_ui::text_width(30.))
                .h(noshape_ui::md(31.))
                .flex_none()
                .rounded(px(noshape_ui::t().radius.control))
                .map(|d| noshape_ui::icon_tool(d, enabled, false, [noshape_ui::role::state_hover(); 2]))
                .child(div().opacity(if enabled { 1. } else { noshape_ui::faded(0.4) }).child(crate::assets::icon(icon, 20., cx)))
                .tooltip(crate::ui::tooltip(tip))
        };
        let mut body = v_flex().py(noshape_ui::spaced(6.)).px(noshape_ui::inset(6.)).gap(noshape_ui::between(4.));
        if let Some(st) = self.ui.ds_name.clone() {
            body = body.child(
                h_flex()
                    .joined()
                    .gap(noshape_ui::between(4.))
                    // Live asm-display-states-open-escape: Esc in the name box closes the panel, nothing focused.
                    .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                        // Live asm-display-states-create: Enter saves the state under the typed name, the box let go.
                        if e.keystroke.key == "enter" && this.ui.ds_renaming.is_none() {
                            cx.stop_propagation();
                            let before = this.assembly(cx).map_or(0, |a| a.display_states.len());
                            this.add_display_state(window, cx);
                            if this.assembly(cx).map_or(0, |a| a.display_states.len()) > before {
                                window.focus(&this.focus, cx);
                                this.ui.ds_name_let_go = true;
                            }
                            return;
                        }
                        if e.keystroke.key == "escape" && this.ui.ds_renaming.is_none() {
                            cx.stop_propagation();
                            this.ui.display_states = false;
                            window.focus(&this.focus, cx);
                            cx.notify();
                        }
                    }))
                    .child(
                        div()
                            .w(noshape_ui::length::field_wide())
                            .when(noshape_ui::floating(), |d| d.flex_1())
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, _| this.ui.ds_name_let_go = false))
                            .child(Input::new(&st).xsmall().map(noshape_ui::kit_field)),
                    )
                    .child(icon_button("ds-add", "add-button", "Add display state", true, cx).on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_display_state(window, cx)))),
            );
        }
        if states.is_empty() {
            body = body.child(noshape_ui::empty_line(div().px(noshape_ui::inset(3.5)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary())).child("No display states created"));
        } else {
            // Sorted by name; the select's indices map back to the states'.
            let mut order: Vec<usize> = (0..states.len()).collect();
            order.sort_by(|a, b| states[*a].cmp(&states[*b]));
            let field: AnyElement = match &self.ui.ds_renaming {
                Some(st) => div()
                    .w(noshape_ui::text_width(165.))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                        // Esc cancels the rename; the dialog stays.
                        if e.keystroke.key == "escape" {
                            cx.stop_propagation();
                            this.ui.ds_renaming = None;
                            window.focus(&this.focus, cx);
                            cx.notify();
                        }
                    }))
                    .child(Input::new(st).xsmall().map(noshape_ui::kit_field))
                    .into_any_element(),
                None => {
                    let options: Vec<String> = std::iter::once("Select a display state".to_string()).chain(order.iter().map(|i| states[*i].clone())).collect();
                    let current = sel.and_then(|s| order.iter().position(|i| *i == s)).map_or(0, |k| k + 1);
                    let view = cx.entity();
                    let order2 = order.clone();
                    div()
                        .w(noshape_ui::text_width(160.))
                        .child(crate::os_ui::select_field_flat("ds-select", options, vec![0], 1, current, move |k, _, cx| {
                            let Some(&i) = k.checked_sub(1).and_then(|k| order2.get(k)) else { return };
                            view.update(cx, |this, cx| this.choose_display_state(i, cx))
                        }))
                        .into_any_element()
                }
            };
            body = body.child(
                h_flex()
                    .joined()
                    .gap(noshape_ui::between(2.))
                    .child(field)
                    .child(icon_button("ds-update", "refresh", "Update this display state", differs, cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let Some(i) = sel.filter(|_| differs) else { return };
                        let name = this.assembly(cx).and_then(|a| a.display_states.get(i).map(|d| d.name.clone())).unwrap_or_default();
                        this.edit(&format!("Update display state : {name}"), cx, |a| a.save_display_state(&name));
                        cx.notify();
                    })))
                    .child(icon_button("ds-rename", "edit", "Rename display state", sel.is_some(), cx).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.start_display_state_rename(sel, window, cx))))
                    .child(icon_button("ds-delete", "remove-circle", "Remove display state", sel.is_some(), cx).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let Some(i) = sel else { return };
                        this.edit("Remove display state", cx, |a| {
                            if i < a.display_states.len() {
                                a.display_states.remove(i);
                            }
                        });
                        this.ui.ds_selected = None;
                        cx.notify();
                    }))),
            );
        }
        if self.ui.ds_duplicate {
            body = body.child(div().w(noshape_ui::text_width(255.)).p(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::danger_fill()).child("There is already a display state with this name."));
        }
        // Live: the plain ns-dialog × (no ✓), 265 px wide.
        Self::panel_frame_with("Display states", 280., div().map(|d| if noshape_ui::floating() { d.w_full() } else { d.w(noshape_ui::text_width(265.)) }).child(body), cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.display_states = false;
            cx.notify();
        }), "ds-close")
        .into_any_element()
    }

    /// ✎: the select becomes a box with the name, all selected; Enter
    /// renames (the list re-sorts, the state stays selected), Esc cancels.
    fn start_display_state_rename(&mut self, sel: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = sel else { return };
        let name = self.assembly(cx).and_then(|a| a.display_states.get(i).map(|d| d.name.clone())).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                let new = st.read(cx).value().trim().to_string();
                this.ui.ds_renaming = None;
                if !new.is_empty() {
                    this.edit(&format!("Rename display state : {new}"), cx, |a| {
                        if let Some(d) = a.display_states.get_mut(i) {
                            d.name = new.clone();
                        }
                    });
                }
                window.focus(&this.focus, cx);
                cx.notify();
            }
        });
        self.transient_sub = Some(sub);
        self.ui.ds_renaming = Some(st);
        cx.notify();
    }
}

// ---------------------------------------------------------------- Group dialog

/// The Group dialog's members and patterns at one point of its pick history, and what the step from there hid or showed
/// (before, after).
pub struct GroupPicks {
    members: Vec<InstanceId>,
    patterns: Vec<MateId>,
    shown: Option<(Visibility, Visibility)>,
}

impl AssemblyView {
    pub(super) fn open_group(&mut self, editing: Option<MateId>, ids: Vec<InstanceId>, patterns: Vec<MateId>, cx: &mut Context<Self>) {
        self.ui.group_picks = Default::default();
        self.ui.group_patterns = patterns;
        self.ui.group = Some((editing, ids));
        self.insert_open = false;
        self.ui.eval_requested = true;
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    pub(super) fn toggle_group_member(&mut self, id: InstanceId, cx: &mut Context<Self>) {
        // Live 1681: a pattern's copy is taken as its pattern ("Linear
        // pattern 1"), no message.
        if let Some(pid) = self.assembly(cx).and_then(|a| a.generated_by(id)).map(|p| p.id) {
            self.toggle_group_pattern(pid, cx);
            return;
        }
        self.note_group_pick();
        if let Some((_, ids)) = &mut self.ui.group {
            match ids.iter().position(|x| *x == id) {
                Some(i) => {
                    ids.remove(i);
                }
                None => ids.push(id),
            }
        }
        self.refresh_scene(false, cx);
        self.ui.eval_requested = true;
        cx.notify();
    }

    fn note_group_pick(&mut self) {
        if let Some((_, ids)) = &self.ui.group {
            self.ui.group_picks.0.push(GroupPicks { members: ids.clone(), patterns: self.ui.group_patterns.clone(), shown: None });
            self.ui.group_picks.1.clear();
        }
    }

    pub(super) fn note_group_visibility(&mut self, before: Visibility, after: Visibility) {
        self.note_group_pick();
        if let Some(step) = self.ui.group_picks.0.last_mut() {
            step.shown = Some((before, after));
        }
    }

    /// ✗ or Esc in the Group dialog.
    pub(super) fn close_group(&mut self, cx: &mut Context<Self>) {
        self.ui.group = None;
        self.ui.group_patterns.clear();
        self.drop_visibility(cx);
        self.ui.eval_requested = true;
        self.update_capture(cx);
        cx.notify();
    }

    /// Undo / redo in an open Group dialog: its picks. False when it isn't open (the document's undo then).
    pub(super) fn group_undo(&mut self, redo: bool, cx: &mut Context<Self>) -> bool {
        let Some((_, ids)) = &mut self.ui.group else { return false };
        let (from, to) = if redo { (&mut self.ui.group_picks.1, &mut self.ui.group_picks.0) } else { (&mut self.ui.group_picks.0, &mut self.ui.group_picks.1) };
        if let Some(GroupPicks { members, patterns, shown }) = from.pop() {
            let (members, patterns) = (std::mem::replace(ids, members), std::mem::replace(&mut self.ui.group_patterns, patterns));
            to.push(GroupPicks { members, patterns, shown: shown.clone() });
            if let Some((before, after)) = shown {
                self.put_visibility(if redo { &after } else { &before }, cx);
            }
        }
        self.refresh_scene(false, cx);
        self.ui.eval_requested = true;
        cx.notify();
        true
    }

    fn toggle_group_pattern(&mut self, pid: MateId, cx: &mut Context<Self>) {
        self.note_group_pick();
        match self.ui.group_patterns.iter().position(|x| *x == pid) {
            Some(i) => {
                self.ui.group_patterns.remove(i);
            }
            None => self.ui.group_patterns.push(pid),
        }
        self.refresh_scene(false, cx);
        self.ui.eval_requested = true;
        cx.notify();
    }

    pub(super) fn render_group_dialog(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some((editing, ids)) = self.ui.group.clone() else { return div().into_any_element() };
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let asm = self.assembly(cx);
        // Live (dom/dialog-assembly-group.txt): a new group is titled "Group 1".
        let title = match editing {
            Some(g) => asm.and_then(|a| a.groups.iter().find(|x| x.id == g).map(|x| x.name.clone())).unwrap_or_else(|| "Group".into()),
            None => asm.map(|a| a.next_feature_name("Group")).unwrap_or_else(|| "Group 1".into()),
        };
        // Live: empty → "Nothing selected."; members already mated together (E2) →
        // "Mate cannot be added between member of same group.".
        let mated = asm.is_some_and(|a| a.mates.iter().any(|m| !m.suppressed && ids.contains(&m.a.instance) && ids.contains(&m.b.instance)));
        let patterns = self.ui.group_patterns.clone();
        let error = if ids.is_empty() && patterns.is_empty() {
            Some("Nothing selected.")
        } else if mated {
            Some("Mate cannot be added between member of same group.")
        } else {
            None
        };
        let rows: Vec<AnyElement> = ids
            .iter()
            .map(|&id| {
                crate::os_ui::query_row(SharedString::from(format!("grp-row-{}", id.0)), names.get(&id).cloned().unwrap_or_default())
                    .child(
                        div()
                            .id(SharedString::from(format!("grp-x-{}", id.0)))
                            .map(|d| if noshape_ui::floating() { crate::os_ui::query_x(d) } else { d.px(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(16.67)).text_color(noshape_ui::role::icon_faint()).cursor_pointer().child("×") })
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_group_member(id, cx))),
                    )
                    .into_any_element()
            })
            .chain(patterns.iter().map(|&pid| {
                let name = asm.and_then(|a| a.patterns.iter().find(|p| p.id == pid).map(|p| p.name.clone())).unwrap_or_default();
                crate::os_ui::query_row(SharedString::from(format!("grp-pat-{}", pid.0)), name)
                    .child(
                        div()
                            .id(SharedString::from(format!("grp-pat-x-{}", pid.0)))
                            .map(|d| if noshape_ui::floating() { crate::os_ui::query_x(d) } else { d.px(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(16.67)).text_color(noshape_ui::role::icon_faint()).cursor_pointer().child("×") })
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_group_pattern(pid, cx))),
                    )
                    .into_any_element()
            }))
            .collect();
        let ok = !ids.is_empty() || !patterns.is_empty();
        let body = v_flex()
            .pb(noshape_ui::spaced(2.))
            // The Instances field is active while the dialog is open.
            .child(div().px(noshape_ui::inset(3.)).pt(px(noshape_ui::row_gap(5.))).child(crate::os_ui::query_box("grp-instances", "Instances", true, rows)))
            .child(h_flex().justify_end().px(noshape_ui::inset(4.)).pt(noshape_ui::spaced(4.)).pb(noshape_ui::spaced(2.)).child(crate::ui::help_mark("Mates", noshape_ui::role::icon_help())));
        v_flex()
            .id("group-dialog")
            .bg(noshape_ui::role::form_fill())
            .map(|d| noshape_ui::narrow_form(d, 220.))
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::narrow_header()
                    .child(
                        div()
                            .id("grp-title")
                            .flex_1()
                            
                            
                            .text_color(if error.is_some() { noshape_ui::role::danger_text() } else { noshape_ui::role::text_primary() })
                            .truncate()
                            .when_some(error.map(|e| format!("{title} did not regenerate properly: {e}")), |d, t| d.tooltip(crate::ui::tooltip(t)))
                            .child(crate::ui::user_text(title.clone())),
                    )
                    .child(
                        // Live: the ✓ at opacity 0.2 while nothing is selected.
                        div()
                            .id("grp-ok")
                            .map(|d| noshape_ui::accept_box(d, !ok, true))
                            .when(ok, |d| d.cursor_pointer())
                            .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if ok {
                                    this.accept_group(cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .id("grp-close")
                            .map(|d| noshape_ui::cancel_box(d, true))
                            .cursor_pointer()
                            .child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_group(cx);
                            })),
                    ),
            )
            .child(body)
            .into_any_element()
    }
}

// ---------------------------------------------------------------- Select other

impl AssemblyView {
    /// Instances under the cursor, nearest first.
    fn instances_under(&self, position: DVec2, cx: &App) -> Vec<InstanceId> {
        let (o, d) = self.viewport.read(cx).ray(position);
        noshape_ops::assembly::instances_under(&self.result, self.isolate.as_ref(), o, d)
    }

    /// ` (Select other), live (behaviours "qa (2026-10-28, P3) assembly.md
    /// K27"): the Part Studio's dialog listing the face under the pointer
    /// ("Face of Part 2 <1>") and the instances under it; the instance (what
    /// a click selects) is bold. ` again (Shift+` backwards) moves the bold
    /// row; hovering a row pre-highlights it, a click selects it.
    /// Select other… from a menu: the face, edge or vertex under the pointer as the menu opened first, then the
    /// instances there (live asm-face-menu-select-other).
    pub(super) fn select_other_at(&mut self, pick: Option<AsmPickTarget>, cx: &mut Context<Self>) {
        self.ui.select_other = None;
        if pick.is_some() {
            self.hover = pick;
        }
        self.select_other(false, cx);
    }

    pub(super) fn select_other(&mut self, backwards: bool, cx: &mut Context<Self>) {
        let (rows, ix, at) = match self.ui.select_other.take() {
            Some((rows, ix, at)) if !rows.is_empty() => {
                let n = rows.len();
                let ix = if backwards { (ix + n - 1) % n } else { (ix + 1) % n };
                (rows, ix, at)
            }
            _ => {
                // Off a part, an edge out to 8 px of the pointer, else out to 11 px the face behind that edge, and its
                // part (live selother-ball-1119).
                let vp = self.viewport.read(cx);
                let kind_of = |id: u32| self.pick(Some(id)).map(|t| t.kind);
                let edge_within = |px: f64| self.pick(vp.pick_at_pointer_within(px, &|id| !matches!(kind_of(id), Some(PickKind::Edge | PickKind::Vertex))).flatten());
                let face_behind = || self.pick(vp.pick_at_pointer_within(SELECT_OTHER_FACE_PX + 3.0, &|id| kind_of(id) != Some(PickKind::Face)).flatten());
                // (A face just selected has its triad under the pointer, no hover: the face there all the same, live
                // sel-gestures-1122 asm-16 "Face of Part 1 <1>", qa FEEL-ASM-SELECT-OTHER-FACE.)
                let face_under = || self.raycast_hit(self.pointer, &[], cx).map(|(t, _)| t).filter(|t| t.kind == PickKind::Face);
                let entity = self.hover.clone().filter(|t| matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex)).or_else(|| edge_within(SELECT_OTHER_EDGE_PX)).or_else(face_under).or_else(|| edge_within(SELECT_OTHER_FACE_PX).and_then(|_| face_behind()));
                let mut under = self.instances_under(self.pointer, cx);
                if let Some(top) = entity.as_ref().and_then(|t| t.path.first().copied()).filter(|top| !under.contains(top)) {
                    under.push(top);
                }
                let mut rows: Vec<SelectOtherRow> = entity.map(SelectOtherRow::Entity).into_iter().collect();
                rows.extend(under.into_iter().map(SelectOtherRow::Instance));
                let ix = if backwards { rows.len().saturating_sub(1) } else { 1 % rows.len().max(1) };
                (rows, ix, self.pointer)
            }
        };
        self.ui.select_other = Some((rows, ix, at));
        cx.notify();
    }

    /// Select a Select other row (replacing the selection).
    fn choose_select_other(&mut self, row: SelectOtherRow, cx: &mut Context<Self>) {
        self.ui.select_other = None;
        self.ui.list_hover = None;
        self.clear_selection();
        match row {
            SelectOtherRow::Entity(t) => self.select_entity(t),
            SelectOtherRow::Instance(id) => self.select_only(vec![id]),
        }
        self.ui.scroll_to_selection = true;
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// A Select other row's text ("Face of Part 2 <1>", an instance's name).
    pub(super) fn select_other_label(&self, r: &SelectOtherRow, cx: &App) -> String {
        match r {
            SelectOtherRow::Instance(id) => self.assembly(cx).and_then(|a| a.instance(*id)).map(|i| i.name.clone()).unwrap_or_default(),
            SelectOtherRow::Entity(t) => {
                let part = self.result.node(&t.path).map(|n| n.name.clone()).unwrap_or_default();
                match t.kind {
                    PickKind::Edge => format!("Edge of {part}"),
                    PickKind::Vertex => format!("Vertex of {part}"),
                    _ => format!("Face of {part}"),
                }
            }
        }
    }

    pub(super) fn render_select_other(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (list, ix, at) = self.ui.select_other.clone()?;
        let labels: Vec<String> = list.iter().map(|r| self.select_other_label(r, cx)).collect();
        let mut rows: Vec<AnyElement> = Vec::new();
        for (k, r) in list.iter().enumerate() {
            let (hover_row, pick_row) = (r.clone(), r.clone());
            rows.push(
                h_flex()
                    .id(SharedString::from(format!("so-{k}")))
                    .flex_none()
                    .h(noshape_ui::md(24.))
                    .pl(px(noshape_ui::padded_side(6., 12.)))
                    .pr(noshape_ui::spaced(20.))
                    .cursor_pointer()
                    .when(k % 2 == 1 && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::assembly_stripe()))
                    .when(k == ix && noshape_ui::floating(), |d| d.bg(noshape_ui::role::assembly_stripe()))
                    .map(noshape_ui::list_item)
                    .map(|d| noshape_ui::answering(d, false))
                    .child(div().truncate().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).when(k == ix, |d| d.font_weight(noshape_ui::bold())).child(labels[k].clone()))
                    // Hovering a row pre-highlights its entity or instance.
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        match &hover_row {
                            SelectOtherRow::Entity(t) => this.hover = h.then(|| t.clone()),
                            SelectOtherRow::Instance(id) => this.ui.list_hover = h.then_some(*id),
                        }
                        this.refresh_scene(false, cx);
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.choose_select_other(pick_row.clone(), cx);
                    }))
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            rows.push(h_flex().id("so-none").h(noshape_ui::md(24.)).pl(px(noshape_ui::padded_side(6., 12.))).text_size(noshape_ui::text_step(13.33)).child("(No selections found)").into_any_element());
        }
        let list_h = noshape_ui::framed_height((rows.len() as f32 * f32::from(noshape_ui::md(24.))).min(noshape_ui::padded_side(90., 96.)));
        let size = self.viewport.read(cx).page_size();
        let (w, h) = (220., noshape_ui::list_card_height(list_h));
        let left = (at.x as f32 + 100.).min(size.x as f32 - w).max(0.);
        let top = (at.y as f32 + 51.).min(size.y as f32 - h).max(0.);
        let close = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.select_other = None;
            this.ui.list_hover = None;
            this.refresh_scene(false, cx);
            cx.notify();
        });
        Some(
            v_flex()
                .id("asm-select-other")
                .occlude()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(w))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::form_header()
                        .child(noshape_ui::form_title(div()).pl(noshape_ui::inset(3.)).child("Select other"))
                        .child(div().id("so-close").map(|d| noshape_ui::cancel_box(d, false)).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(close)),
                )
                .child(div().id("so-list").h(px(list_h)).flex_none().border_1().border_color(noshape_ui::role::border_subtle()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::page_frame).map(noshape_ui::framed_inset).hover(|d| d.border_color(noshape_ui::hover_line(noshape_ui::role::border_subtle(), noshape_ui::role::accent_fill()))).child(v_flex().id("so-rows").size_full().overflow_y_scroll().children(rows)))
                // Live: the help row, its "?" 14 px, 4 px from the right.
                .child(crate::ui::help_under_list())
                .into_any_element(),
        )
    }
}

/// A row of the assembly's Select other dialog.
#[derive(Clone, Debug)]
pub enum SelectOtherRow {
    Entity(AsmPickTarget),
    Instance(InstanceId),
}

// ---------------------------------------------------------------- Insert: configuration inputs

impl AssemblyView {
    /// The opened other document's configured Part Studio whose choices are kept under `slot`.
    fn insert_other_configured(&self, slot: TabId) -> Option<&super::panels::OtherConfigured> {
        // (Change configuration's own row, of another document's instance.)
        let changing = self.config_panel.as_ref().and_then(|s| s.other.as_ref()).map(|o| &o.configured);
        changing.into_iter().chain(self.ui.insert_other_doc.iter().flat_map(|d| &d.configured)).chain(self.ui.std.custom.all_configured()).find(|c| c.slot == slot)
    }

    /// The configuration inputs of a configured Part Studio or assembly.
    pub(super) fn insert_config_inputs(&self, studio: TabId, cx: &App) -> Vec<noshape_model::configuration::ConfigInput> {
        if let Some(c) = self.insert_other_configured(studio) {
            return c.inputs.clone();
        }
        match self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.configuration.inputs.clone(),
            Some(TabContent::Assembly(a)) => a.configuration.inputs.clone(),
            _ => Vec::new(),
        }
    }

    /// A configured row's split button (live assembly/592–594, 57x30):
    /// "Set to last viewed configuration" and ▾ Set to last viewed | Reset
    /// to default.
    /// `changing`: Change configuration's row, whose button reads and sets the panel's values, not what Insert has picked.
    pub(super) fn insert_config_button(&mut self, studio: TabId, changing: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.insert_config_inputs(studio, cx).is_empty() {
            return None;
        }
        // The picked values as the dialog shows them (an input not picked: its default).
        let shown = move |this: &Self, cx: &App| {
            let inputs = this.insert_config_inputs(studio, cx);
            let mut v = noshape_model::configuration::Configuration { inputs, configured: Vec::new() }.defaults();
            if changing {
                v.0.extend(this.config_panel_values(cx).0);
            } else {
                v.0.extend(this.insert_config_of(studio).0);
                v.0.extend(this.insert_typed_values(studio, cx).0);
            }
            v
        };
        // Values already there: a toast, nothing changes (live asm-insert-config-reset-to-default, as the Variable
        // Studio's vs-insert-reset-default).
        let already = |this: &mut Self, what: &str, cx: &mut Context<Self>| this.show_cfg_toast(format!("Configuration parameters already match {what} value."), false, cx);
        let set_last = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            match crate::assembly_hooks::last_viewed_config(this.insert_other_configured(studio).map_or(studio, |c| c.tab)) {
                Some(v) if v.0.iter().all(|(k, x)| shown(this, cx).0.get(k) == Some(x)) => already(this, "last viewed", cx),
                Some(v) => {
                    if changing {
                        this.set_config_panel_values(&v, window, cx);
                    } else {
                        this.ui.insert_config.insert(studio, v);
                        this.ui.insert_typed.remove(&studio);
                    }
                    // (Live workflows-1123 07 s20.)
                    this.show_cfg_toast("Configuration parameters matched to last viewed value.".into(), true, cx);
                }
                None => this.show_cfg_toast("Could not find last viewed configuration.".into(), false, cx),
            }
            cx.notify();
        };
        let studio_name = self.insert_other_configured(studio).map(|c| c.name.clone()).or_else(|| self.doc.read(cx).session.doc.tab(studio).map(|t| t.name.clone())).unwrap_or_default();
        let view = cx.entity();
        let caret: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = caret.clone();
        Some(
            h_flex()
                .id(SharedString::from(format!("inscfg-btn-{studio}")))
                .flex_none()
                // Live workflows-1123 07 s19: white, and the row under it untinted while the pointer is on it.
                .mr(if changing { noshape_ui::inset(6.) } else { noshape_ui::spaced(4.) + noshape_ui::inset(2.) })
                .h(noshape_ui::md(30.))
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .map(noshape_ui::pane_split)
                .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                    let v = on.then_some(studio);
                    if this.ui.insert_cfg_btn_hover != v {
                        this.ui.insert_cfg_btn_hover = v;
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .id(SharedString::from(format!("inscfg-last-{studio}")))
                        .w(noshape_ui::text_width(35.))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_r_1()
                        .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                        .cursor_pointer()
                        .map(|d| noshape_ui::pane_half(d, true, noshape_ui::role::surface_band()))
                        .tooltip(crate::ui::tooltip("Set to last viewed configuration"))
                        .child(crate::assets::icon(&icon_path("configuration"), 20., cx))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            set_last(this, window, cx);
                        })),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("inscfg-dd-{studio}")))
                        .when(changing, |d| d.debug_selector(|| "cfg-values-caret".into()))
                        .map(|d| crate::ui_script::mark(d, move || format!("caret:Insert configuration:{studio_name}")))
                        .relative()
                        .w(noshape_ui::length::slot_sm())
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .map(|d| noshape_ui::pane_half(d, false, noshape_ui::role::surface_band()))
                        .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_strong()))
                        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                        .on_click(move |_: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            let (v1, v2) = (view.clone(), view.clone());
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                // Bootstrap's dropdown, 29 px rows (live workflows-1123 07 s19).
                                m.dropdown().row_height(29.).item(crate::os_menu::OsMenuItem::new("Set to last viewed").icon_name("cfg-last-viewed").on_click(move |_, window, cx| v1.update(cx, |this, cx| set_last(this, window, cx))))
                                    .item(crate::os_menu::OsMenuItem::new("Reset to default").icon_name("cfg-reset-default").on_click(move |_, window, cx| {
                                        v2.update(cx, |this, cx| {
                                            let inputs = this.insert_config_inputs(studio, cx);
                                            let defaults = noshape_model::configuration::Configuration { inputs, configured: Vec::new() }.defaults();
                                            if shown(this, cx) == defaults {
                                                already(this, "default", cx);
                                                return;
                                            }
                                            if changing {
                                                this.set_config_panel_values(&defaults, window, cx);
                                            } else {
                                                this.ui.insert_config.remove(&studio);
                                                this.ui.insert_typed.remove(&studio);
                                            }
                                            this.show_cfg_toast("Configuration parameters matched to default value.".into(), true, cx);
                                            cx.notify();
                                        })
                                    }))
                            });
                            // Live 594: the list hangs under the caret, right-aligned to it.
                            let b = caret.get();
                            crate::os_menu::open_under(b, 0., true, menu, window, cx);
                        }),
                )
                .into_any_element(),
        )
    }

    /// The Change configuration panel's values, what is typed in its fields included.
    pub(super) fn config_panel_values(&self, cx: &App) -> ConfigValues {
        let Some(s) = &self.config_panel else { return ConfigValues::default() };
        let mut values = s.values.clone();
        for (id, st) in &s.texts {
            values.0.insert(id.clone(), self.config_commit_text(id, st.read(cx).value().as_ref(), cx));
        }
        values
    }

    /// The Change configuration panel takes `values` (its fields too);
    /// Generate turns on when they differ from the panel's.
    fn set_config_panel_values(&mut self, values: &ConfigValues, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &mut self.config_panel else { return };
        let mut changed = false;
        for (k, v) in &values.0 {
            if s.values.0.get(k) != Some(v) {
                s.values.0.insert(k.clone(), v.clone());
                changed = true;
            }
            if let Some((_, st)) = s.texts.iter().find(|(id, _)| id == k) {
                let v = v.clone();
                st.update(cx, |st, cx| st.set_value(v, window, cx));
            }
        }
        s.generate |= changed;
        self.preview_part_studio(cx);
    }

    /// Configuration inputs of a configured Part Studio (shown when the
    /// row is expanded, live 595: "Size [Default ▾]" above the parts) or
    /// assembly: the values apply to the next insert.
    pub(super) fn render_insert_config(&mut self, studio: TabId, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        use noshape_model::configuration::ConfigInputKind;
        let inputs = self.insert_config_inputs(studio, cx);
        if inputs.is_empty() {
            return None;
        }
        let values = self.ui.insert_config.get(&studio).cloned().unwrap_or_default();
        let mut col = v_flex().py(px(noshape_ui::row_gap(2.))).gap(px(noshape_ui::row_gap(2.)));
        let label = |name: String| div().w(noshape_ui::text_width(44.)).flex_none().truncate().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(name);
        // Visibility conditions: hidden inputs and options don't show.
        let (shown, effective) = noshape_model::configuration::Configuration { inputs: inputs.clone(), configured: Vec::new() }.visibility(&values);
        for (inp, vis) in inputs.iter().zip(&shown) {
            if !vis.visible {
                continue;
            }
            let id = inp.id.clone();
            match &inp.kind {
                ConfigInputKind::List { options, .. } => {
                    // Live 595: the feature-dialog select (underlined, the list
                    // hanging under it with the current row in blue).
                    let cur = effective.0.get(&inp.id).cloned().unwrap_or_default();
                    // (Live workflows-1123 07 s20: "Configuration: (Default: Default)".)
                    let tip = format!("{}: (Default: {})", inp.name, inp.default_text());
                    let items: Vec<(SharedString, SharedString)> = options.iter().filter(|o| vis.options.contains(&o.id)).map(|o| (SharedString::from(o.id.clone()), SharedString::from(o.name.clone()))).collect();
                    let key = (studio, inp.id.clone());
                    let sel = match self.ui.insert_cfg_selects.get(&key) {
                        Some(s) => s.clone(),
                        None => {
                            let s = cx.new(|_| {
                                let mut s = crate::os_select::OsSelect::new(SharedString::from(format!("inscfg-{studio}-{}", inp.id)));
                                s.set_hover_underline(false);
                                s
                            });
                            let id2 = id.clone();
                            let sub = cx.subscribe(&s, move |this: &mut Self, _, ev: &crate::os_select::OsSelectEvent, cx| {
                                let crate::os_select::OsSelectEvent::Picked(oid) = ev;
                                this.ui.insert_config.entry(studio).or_default().0.insert(id2.clone(), oid.to_string());
                                cx.notify();
                            });
                            self.ui.insert_cfg_subs.push(sub);
                            self.ui.insert_cfg_selects.insert(key, s.clone());
                            s
                        }
                    };
                    sel.update(cx, |s, _| s.set_items(items, cur));
                    if noshape_ui::floating() {
                        col = col.child(crate::os_ui::config_row(inp.name.clone(), div().id(SharedString::from(format!("inscfg-tt-{studio}-{id}"))).w_full().tooltip(crate::ui::tooltip(tip)).child(sel)));
                        continue;
                    }
                    col = col.child(h_flex().min_h(noshape_ui::md(28.)).gap(px(noshape_ui::row_gap(0.))).items_start().child(div().pl(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(6.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(inp.name.clone()))).child(div().id(SharedString::from(format!("inscfg-tt-{studio}-{}", id))).flex_1().min_w_0().tooltip(crate::ui::tooltip(tip)).child(sel)));
                }
                ConfigInputKind::Checkbox { .. } => {
                    let cur = effective.0.get(&inp.id).is_some_and(|v| v == "true");
                    if noshape_ui::floating() {
                        col = col.child(crate::os_ui::checkbox(SharedString::from(format!("inscfg-{studio}-{}", inp.id)), inp.name.clone(), cur).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.insert_config.entry(studio).or_default().0.insert(id.clone(), (!cur).to_string());
                            cx.notify();
                        })));
                        continue;
                    }
                    col = col.child(Checkbox::new(SharedString::from(format!("inscfg-{studio}-{}", inp.id))).label(inp.name.clone()).checked(cur).on_click(cx.listener(move |this, v: &bool, _, cx| {
                        this.ui.insert_config.entry(studio).or_default().0.insert(id.clone(), v.to_string());
                        cx.notify();
                    })));
                }
                ConfigInputKind::Variable { default: ExprValue { text: default, .. }, .. } | ConfigInputKind::Text { default } => {
                    let value = values.0.get(&inp.id).unwrap_or(default);
                    let field = self.insert_field(studio, inp, value, window, cx);
                    if noshape_ui::floating() {
                        col = col.child(crate::os_ui::config_row(inp.name.clone(), field));
                        continue;
                    }
                    col = col.child(h_flex().min_h(noshape_ui::md(26.)).pl(noshape_ui::spaced(5.)).gap(noshape_ui::spaced(6.)).child(label(inp.name.clone())).child(field));
                }
            }
        }
        let shown: Vec<_> = inputs.iter().zip(&shown).filter(|(_, v)| v.visible).map(|(i, _)| i).collect();
        if self.ui.std.custom.holds(studio, self.ui.insert_source == 2) {
            return Some(col.into_any_element());
        }
        Some(col.children(self.insert_generate(studio, &shown, cx)).into_any_element())
    }
}

// ---------------------------------------------------------------- live mate values

impl AssemblyView {
    /// Mates whose values show in the graphics: only the selected mate
    /// (live 300–318: nothing during or after a drag; the values stay while
    /// the mate is selected, Esc keeps them, a click in empty space clears).
    fn value_mates(&self, cx: &App) -> Vec<MateId> {
        let Some(asm) = self.assembly(cx) else { return vec![] };
        let shown = |m: &&Mate| !noshape_model::assembly::eval::mate_dofs(m.mate_type).is_empty();
        if let Some((id, ..)) = &self.ui.value_edit {
            return vec![*id];
        }
        self.selected_mate.and_then(|id| asm.mate(id)).filter(shown).map(|m| vec![m.id]).unwrap_or_default()
    }

    /// The selected mate's values (live 305z) or the mate dialog's ▶ preview
    /// rotation (live 575, whole degrees), as Onshape's mate value dimensions
    /// (bundle `calculateMateValues` / `calculateDimensionDisplayData`): the
    /// first connector measured in the second's frame; the rotation is an
    /// angular dimension around the moving connector (radius 80 px when first
    /// shown, `PREVIEW_ANGULAR_DIMENSION_RADIUS_PIXEL_SIZE`), translations are
    /// linear dimensions X: origin → x, Y: (x, 0) → (x, y), Z: (x, y, 0) →
    /// (x, y, z). Each value's text lies in its plane, centred on its line or
    /// arc, which breaks around it.
    pub(super) fn value_dims(&self, cx: &App) -> Vec<ValueDim> {
        let (id, preview) = match &self.anim {
            Some(a) if a.preview => (a.mate, true),
            Some(_) => return vec![],
            None if self.mate.is_some() => return vec![],
            None => match self.value_mates(cx).first() {
                Some(id) => (*id, false),
                None => return vec![],
            },
        };
        let Some(ms) = self.result.mates.iter().find(|m| m.id == id && m.ok && !m.inactive) else { return vec![] };
        let Some(t) = self.assembly(cx).and_then(|a| a.mate(id)).map(|m| m.mate_type) else { return vec![] };
        let (Some(a), Some(b)) = (ms.frame_a, ms.frame_b) else { return vec![] };
        let vp = self.viewport.read(cx);
        let size = vp.size();
        let wpp = vp.camera.world_per_pixel(size.y);
        let asc = VALUE_TEXT_ASC * wpp;
        let pad = 3.0 * wpp;
        let units = self.units(cx);
        let (bx, by) = (b.rotation * DVec3::X, b.rotation * DVec3::Y);
        let Some([ux, uy, uz]) = noshape_ops::assembly::mate_value_axes(&self.result, id) else { return vec![] };
        // From the second connector's X to the first one's, about the second one's Z.
        let turned = (a.rotation * DVec3::X).dot(by).atan2((a.rotation * DVec3::X).dot(bx));
        let width = |text: &str| noshape_scene::view_look::label(text).width * asc;
        // Text axes turned so it never reads mirrored or upside down.
        let readable = |center: DVec3, mut x: DVec3, mut y: DVec3| {
            if let (Some(c), Some(px_), Some(py_)) = (vp.project(center), vp.project(center + x * wpp * 40.0), vp.project(center + y * wpp * 40.0)) {
                let (sx, sy) = (px_ - c, py_ - c);
                if sx.x * sy.y - sx.y * sy.x > 0.0 {
                    y = -y;
                }
                if sx.x < 0.0 {
                    x = -x;
                    y = -y;
                }
            }
            (x, y)
        };
        let mut out = Vec::new();
        for (ix, _) in noshape_model::assembly::eval::mate_dofs(t).iter().copied().filter(|(ix, _)| !preview || *ix == 0) {
            if ix == 0 {
                let radius = match self.ui.value_radius.get() {
                    Some((m, r)) if m == id => r,
                    _ => {
                        let r = VALUE_ARC_RADIUS_PX * wpp;
                        self.ui.value_radius.set(Some((id, r)));
                        r
                    }
                };
                // The value is live's rotationZ, our solver's (oracle_asm R2:
                // +45 with the pin turned -45° about the plate's Z; the limits
                // bound it); `turned`, the angle from the second connector's X
                // to the first's, reads the other way for connectors aligned
                // as usual (MATE-LIMITS-OPPOSITE-SIGN: the label read 270° at
                // a 0–90 limit's 90).
                let sweep = mate_angle_sweep(ms.values[0]);
                let text = if preview { format!("{}°", noshape_units::to_fixed(sweep.to_degrees(), 0)) } else { format!("{}°", mate_angle_label(sweep.to_degrees())) };
                // The arc still runs from the one X axis to the other: drawn
                // clockwise (its frame mirrored) when the value turns that way.
                let close = |x: f64, y: f64| (x - y).rem_euclid(std::f64::consts::TAU).min((y - x).rem_euclid(std::f64::consts::TAU)) < 1e-6;
                let cw = close(turned, -ms.values[0]) && !close(turned, ms.values[0]);
                let rot = if cw { b.rotation * glam::DQuat::from_rotation_x(std::f64::consts::PI) } else { b.rotation };
                let frame = noshape_model::assembly::solver::Frame { origin: a.origin, rotation: rot };
                let mid = sweep * 0.5;
                // Live (qa5 MT7): at 0° the label sits at the X axis's end.
                let center = if sweep < 1e-9 {
                    a.origin + bx * (self.triad_size() + width(&text) * 0.5 + pad)
                } else {
                    a.origin + rot * DVec3::new(mid.cos() * radius, mid.sin() * radius, 0.0)
                };
                let (x, y) = readable(center, bx, by);
                let (hw, hh) = (width(&text) * 0.5 + pad, asc * 0.65 + pad);
                let (tx, ty) = (mid.sin().abs(), mid.cos().abs());
                let along = (if tx > 1e-9 { hw / tx } else { f64::INFINITY }).min(if ty > 1e-9 { hh / ty } else { f64::INFINITY });
                let gap = along.is_finite().then(|| (mid, along / radius));
                out.push(ValueDim { mate: id, ix, text, center, x, y, asc, shape: ValueShape::Arc(crate::assembly_scene::ValueArc { frame, radius, sweep, gap }) });
                continue;
            }
            let [_, x, y, z] = ms.values;
            let p = |u: f64, v: f64, w: f64| b.origin + ux * u + uy * v + uz * w;
            let (from, to, dir, up) = match ix {
                1 => (p(0.0, 0.0, 0.0), p(x, 0.0, 0.0), ux, uy),
                2 => (p(x, 0.0, 0.0), p(x, y, 0.0), uy, ux),
                _ => (p(x, y, 0.0), p(x, y, z), uz, ux),
            };
            let text = noshape_units::format_quantity(noshape_units::Quantity::meters(ms.values[ix]), &units);
            let center = (from + to) * 0.5;
            let (tx, ty) = readable(center, dir, up);
            let len = from.distance(to);
            let gap = (len > 1e-12).then(|| {
                let half = (width(&text) * 0.5 + pad) / len;
                (0.5 - half, 0.5 + half)
            });
            out.push(ValueDim { mate: id, ix, text, center, x: tx, y: ty, asc, shape: ValueShape::Line(crate::assembly_scene::ValueLine { a: from, b: to, up, gap, head: 10.0 * wpp }) });
        }
        out
    }

    /// Each value's text drawn in its plane, plus a hit box over it for
    /// double-click editing.
    fn render_value_text(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let dims = self.value_dims(cx);
        let vp = self.viewport.read(cx);
        let mut polys: Vec<Vec<Point<Pixels>>> = Vec::new();
        let mut hits: Vec<(MateId, usize, DVec2, DVec2)> = Vec::new();
        for d in &dims {
            let layout = noshape_scene::view_look::label(&d.text);
            let base = d.center - d.x * (layout.width * d.asc * 0.5) - d.y * (d.asc * 0.5);
            let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
            for contour in layout.polylines(6) {
                let mut poly = Vec::with_capacity(contour.len());
                for q in contour {
                    let Some(s) = vp.project(base + d.x * (q.x * d.asc) + d.y * (q.y * d.asc)) else {
                        poly.clear();
                        break;
                    };
                    lo = lo.min(s);
                    hi = hi.max(s);
                    poly.push(point(px(s.x as f32), px(s.y as f32)));
                }
                if poly.len() >= 3 {
                    polys.push(poly);
                }
            }
            if lo.x.is_finite() {
                hits.push((d.mate, d.ix, lo, hi));
            }
        }
        if polys.is_empty() {
            return vec![];
        }
        let color: Hsla = noshape_ui::role::assembly_manipulator().into();
        let mut out = vec![canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let o = bounds.origin;
                let mut b = PathBuilder::fill();
                for poly in &polys {
                    b.move_to(point(o.x + poly[0].x, o.y + poly[0].y));
                    for q in &poly[1..] {
                        b.line_to(point(o.x + q.x, o.y + q.y));
                    }
                    b.close();
                }
                if let Ok(path) = b.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()];
        if self.anim.is_some() {
            return out;
        }
        for (id, ix, lo, hi) in hits {
            let editing = self.ui.value_edit.as_ref().filter(|(m, d, ..)| *m == id && *d == ix).map(|(_, _, st, _)| st.clone());
            let (wide, high) = ((hi.x - lo.x) as f32, (hi.y - lo.y) as f32);
            let beside = |length: f32| if noshape_ui::floating() { ((noshape_ui::t().size.xs.height - length) / 2.).max(3.) } else { 3. };
            let (side, over) = (beside(wide), beside(high));
            let hit = div().id(SharedString::from(format!("mv-{}-{ix}", id.0))).absolute().left(px(lo.x as f32 - side)).top(px(lo.y as f32 - over)).w(px(wide + 2. * side)).h(px(high + 2. * over));
            out.push(
                match editing {
                    Some(st) => hit.child(div().w(noshape_ui::length::field_sm()).bg(noshape_ui::role::surface_panel()).child(Input::new(&st).xsmall().map(noshape_ui::name_field))),
                    None => hit.rounded(px(noshape_ui::t().size.xs.radius)).map(|d| noshape_ui::answering(d, false)).cursor_pointer().on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                        if ev.click_count() >= 2 {
                            this.start_value_edit(id, ix, window, cx);
                        }
                    })),
                }
                .occlude()
                .into_any_element(),
            );
        }
        out
    }

    pub(super) fn render_mate_values(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = self.render_value_text(cx);
        out.extend(self.render_triad_letters(cx));
        out
    }

    /// The selected mate's connector triad carries X / Y / Z letters in the
    /// axis colours just past the tips (live 305z, qa5 MT7); so does the mate
    /// dialog's once both connectors are in (live 2220).
    fn render_triad_letters(&self, cx: &App) -> Vec<AnyElement> {
        let id = match &self.mate {
            Some(s) => {
                let d = s.dialog.read(cx);
                if !d.connectors_complete() {
                    return vec![];
                }
                Some(d.id)
            }
            None => self.selected_mate,
        };
        let Some(ms) = id.and_then(|id| self.result.mates.iter().find(|m| m.id == id)) else { return vec![] };
        let Some(f) = ms.frame_b.or(ms.frame_a) else { return vec![] };
        let vp = self.viewport.read(cx);
        let size = self.triad_size();
        let Some(o) = vp.project(f.origin) else { return vec![] };
        let axis = &crate::theme::view().axis;
        let colors = [axis.x, axis.y, axis.z].map(crate::theme::rgba);
        let mut out = Vec::new();
        for (k, (axis, letter)) in [(f.x(), "X"), (f.y(), "Y"), (f.z(), "Z")].into_iter().enumerate() {
            let Some(tip) = vp.project(f.origin + axis * size) else { continue };
            // 7 px beyond the tip along the axis on screen.
            let dir = (tip - o).normalize_or_zero();
            let at = tip + dir * 7.0;
            out.push(
                div()
                    .absolute()
                    .left(px(at.x as f32 - 5.))
                    .top(px(at.y as f32 - 7.))
                    .w(noshape_ui::spaced(10.))
                    .h(noshape_ui::text_line(14.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(noshape_ui::text_step(11.))
                    .text_color(colors[k])
                    .child(letter)
                    .into_any_element(),
            );
        }
        out
    }

    fn start_value_edit(&mut self, id: MateId, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.units(cx);
        // The rotation as shown: our solver's value (live's rotationZ), 0 not 360.
        let v = self.result.mates.iter().find(|m| m.id == id).map(|m| if ix == 0 { mate_angle_sweep(m.values[0]) } else { m.values[ix] }).unwrap_or(0.0);
        let q = if ix == 0 { noshape_units::Quantity::radians(v) } else { noshape_units::Quantity::meters(v) };
        let st = cx.new(|cx| InputState::new(window, cx).default_value(noshape_units::format_quantity(q, &units)));
        // Focus once the double-click is over (the viewport's mouse-up
        // takes focus back otherwise and the blur closes the box).
        let st2 = st.clone();
        cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = st2.update_in(cx, |s, window, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        })
        .detach();
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => {
                let text = st.read(cx).value().to_string();
                this.ui.value_edit = None;
                this.apply_mate_value(id, ix, &text, cx);
                window.focus(&this.focus, cx);
            }
            InputEvent::Blur => {
                this.ui.value_edit = None;
                cx.notify();
            }
            _ => {}
        });
        self.ui.value_edit = Some((id, ix, st, sub));
        cx.notify();
    }

    /// Move the parts so one mate value becomes `text` (other mates enforced).
    pub(super) fn apply_mate_value(&mut self, id: MateId, ix: usize, text: &str, cx: &mut Context<Self>) {
        let units = self.units(cx);
        let dim = if ix == 0 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let v = match noshape_units::evaluate_as(text, dim, &units, &noshape_units::EmptyScope) {
            Ok(q) => q.value,
            Err(e) => {
                self.message = Some((true, format!("{e}")));
                cx.notify();
                return;
            }
        };
        let Some(t) = self.assembly(cx).and_then(|a| a.mate(id)).map(|m| m.mate_type) else { return };
        let Some(solved) = noshape_ops::assembly::solve_mate_value(&self.result, id, t, ix, v) else { return };
        let name = self.assembly(cx).and_then(|a| a.mate(id).map(|m| m.name.clone())).unwrap_or_default();
        self.apply_solved(solved, cx);
        self.edit(&format!("Move : {name}"), cx, |_| {});
        cx.notify();
    }
}

// ---------------------------------------------------------------- snap insert

impl AssemblyView {
    /// Explicit mate connectors (from its Part Studio) of an instance.
    pub(super) fn explicit_connectors(&self, id: InstanceId) -> Vec<MateConnectorRef> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for o in self.result.occurrences.iter().filter(|o| o.top() == id) {
            if !seen.insert(o.path.clone()) {
                continue;
            }
            for c in &o.context.connectors {
                out.push(MateConnectorRef::on(id, o.path[1..].to_vec(), c.reference.clone()));
            }
        }
        out
    }

    /// Placing in snap mode: the chosen explicit connector of the inserted
    /// instance lands on the mate connector under the cursor. Returns false
    /// (free placement) without connectors or target.
    pub(super) fn update_insert_snap(&mut self, id: InstanceId, cx: &mut Context<Self>) -> bool {
        let sources = self.explicit_connectors(id);
        if sources.is_empty() {
            return false;
        }
        let mut src = sources[self.ui.place_src_ix % sources.len()].clone();
        // (Standard parts' connectors point into the part since live 2979: flipped back, the snap as before.)
        let into = self.assembly(cx).and_then(|a| a.instance(id)).and_then(|i| i.source.standard()).is_some_and(noshape_model::assembly::standard::connectors_into_part);
        src.flip = self.ui.std.flip != into;
        let Some(dst) = self.snap_target(self.pointer, id, cx) else {
            self.ui.place_snap = None;
            return false;
        };
        let units = self.units(cx);
        let (Some(fs), Some(fd), Some(pose)) = (self.result.connector_world(&src, &units), self.result.connector_world(&dst, &units), self.result.solved.placement(id)) else { return false };
        // Live 1704: the inserted instance's connector frame coincides with
        // the target's (Z axes equal, as its Fastened mate), unlike a snap
        // drag's face to face.
        use noshape_model::assembly::eval::{frame_to_placement, placement_to_frame};
        let np = frame_to_placement(&fd.mul(&fs.inverse()).mul(&placement_to_frame(&pose)));
        let mut solved = self.result.solved.clone();
        for (i, pl) in &mut solved.placements {
            if *i == id {
                *pl = np;
            }
        }
        self.apply_solved(solved, cx);
        self.placing_point = Some(fd.origin);
        self.ui.place_snap = Some((src, dst));
        true
    }

    /// Ctrl while snap-inserting: the next explicit connector is the source.
    pub(super) fn cycle_insert_source(&mut self, cx: &mut Context<Self>) -> bool {
        if self.placing.as_ref().is_none_or(|p| p.len() != 1) || (self.snap.is_none() && !self.placing.as_ref().is_some_and(|p| self.std_placing(p[0], cx))) {
            return false;
        }
        self.ui.place_src_ix += 1;
        if self.update_placing(cx) {
            self.rebuild_scene(true, cx);
        }
        true
    }
}

// ---------------------------------------------------------------- measure and section view

impl AssemblyView {
    /// `[`: Measure tool on / off. While on, clicked faces, edges and vertices
    /// are measured (click again to drop one).
    pub(super) fn toggle_measure(&mut self, cx: &mut Context<Self>) {
        // Opened, it measures the selected faces, edges and vertices (as the Part Studio's, live part-studio/82).
        self.ui.measure = if self.ui.measure.is_some() {
            None
        } else {
            Some(self.ui.entity_sel.iter().filter(|(_, r)| matches!(r, Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))).cloned().collect())
        };
        // Opened, the selected instances drop out; picked entities keep their instances' rows (live msa436-instance-row).
        if self.ui.measure.is_some() {
            let owners: Vec<InstanceId> = self.ui.entity_sel.iter().map(|(p, _)| p[0]).collect();
            self.selected.retain(|id| owners.contains(id));
            // A selected mate connector is measured too and stays selected (live msa436-mate-connector-vertex s16-s20).
            self.ui.measure_connectors = self.selected_connectors(cx);
            if self.ui.measure_connectors.is_empty() {
                self.selected_mate = None;
            }
            if self.triad.as_ref().is_some_and(|(ids, _)| *ids != self.selected) {
                self.triad = None;
            }
        }
        let picks = self.ui.measure.clone().unwrap_or_default();
        self.measure_in_background(picks, cx);
        self.update_capture(cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The mate connectors among the features selected in the list.
    pub(super) fn selected_connectors(&self, cx: &App) -> Vec<MateId> {
        let Some(asm) = self.assembly(cx) else { return Vec::new() };
        let more = self.ui.more_mates.iter().copied().filter(|_| self.selected_mate.is_some());
        self.selected_mate.into_iter().chain(more).filter(|id| asm.connectors.iter().any(|c| c.id == *id)).collect()
    }

    pub(super) fn measure_pick(&mut self, t: AsmPickTarget, cx: &mut Context<Self>) {
        let Some(list) = &mut self.ui.measure else { return };
        if !matches!(t.kind, PickKind::Face | PickKind::Edge | PickKind::Vertex) {
            return;
        }
        let key = (t.path.clone(), t.reference.clone());
        match list.iter().position(|x| *x == key) {
            Some(i) => {
                list.remove(i);
            }
            None => list.push(key),
        }
        let picks = list.clone();
        self.measure_in_background(picks, cx);
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The Measure panel's rows for `picks`, worked out off the UI thread (two big imported parts take seconds; the
    /// user's P0): none until they arrive. A newer set of picks replaces the task; a stale result is dropped.
    pub(super) fn measure_in_background(&mut self, picks: Vec<(Vec<InstanceId>, Reference)>, cx: &mut Context<Self>) {
        self.ui.measure_result = Vec::new();
        self.ui.measure_task = None;
        let connectors = self.ui.measure_connectors.clone();
        if picks.is_empty() && connectors.is_empty() {
            return;
        }
        let result = self.result.clone();
        let (of, with) = (picks.clone(), connectors.clone());
        self.ui.measure_task = Some(cx.spawn(async move |this, cx| {
            let rows = cx.background_spawn(async move { noshape_model::assembly::analysis::measure_with_connectors(&result, &with, &of) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.measure.as_ref() != Some(&picks) || this.ui.measure_connectors != connectors {
                    return;
                }
                this.ui.measure_result = rows;
                this.refresh_scene(false, cx);
                cx.notify();
            });
        }));
    }

    /// The bottom-right readout's measurement of the selected entities, started off the UI thread when the
    /// selection has none (render calls it); `update_entity_measure` marks it stale.
    pub(super) fn ensure_entity_measure(&mut self, cx: &mut Context<Self>) {
        let connectors = self.selected_connectors(cx);
        if (self.ui.entity_sel.is_empty() && connectors.is_empty()) || (self.ui.entity_measure_for.as_ref() == Some(&self.ui.entity_sel) && self.ui.entity_measure_connectors == connectors) {
            return;
        }
        let picks = self.ui.entity_sel.clone();
        self.ui.entity_measure_for = Some(picks.clone());
        self.ui.entity_measure_connectors = connectors.clone();
        let result = self.result.clone();
        let (of, with) = (picks.clone(), connectors.clone());
        self.ui.entity_measure_task = Some(cx.spawn(async move |this, cx| {
            let rows = cx.background_spawn(async move { noshape_model::assembly::analysis::measure_with_connectors(&result, &with, &of) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.ui.entity_measure_for.as_ref() != Some(&picks) || this.ui.entity_sel != picks || this.ui.entity_measure_connectors != connectors {
                    return;
                }
                this.ui.entity_measure = rows;
                cx.notify();
            });
        }));
    }

    /// The Measure panel's field entries ("Face of Part 1 <2>"); None while the panel is closed.
    pub(super) fn measure_chips(&self, cx: &App) -> Option<Vec<String>> {
        let picks = self.ui.measure.as_ref()?;
        let asm = self.assembly(cx)?;
        let name = |id: InstanceId| asm.instance(id).map(|i| i.name.clone()).unwrap_or_default();
        let connectors = self.ui.measure_connectors.iter().filter_map(|id| asm.connectors.iter().find(|c| c.id == *id)).map(|c| match c.on.is_origin() {
            true => c.name.clone(),
            false => format!("{} of {}", c.name, name(c.on.instance)),
        });
        let selected = connectors
            .chain(picks.iter().map(|(path, r)| {
                let inst = path.last().and_then(|id| asm.instance(*id)).map(|i| i.name.clone()).unwrap_or_default();
                let kind = match r {
                    Reference::Face(_) => "Face",
                    Reference::Edge(_) => "Edge",
                    Reference::Vertex(_) => "Vertex",
                    _ => "Entity",
                };
                format!("{kind} of {inst}")
            }))
            .collect();
        Some(selected)
    }

    /// The Measure panel (`crate::measure_panel`), in the graphics area's bottom-right corner until its title is
    /// dragged. Opened for the first time beside an open pane it stands at the splitter, and stays there when the
    /// splitter moves (live hm1230-measdflt).
    pub(super) fn render_measure(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let selected = self.measure_chips(cx)?;
        let units = self.units(cx);
        let settings = self.ui.measure_settings;
        let rows = crate::measure_panel::rows(&self.ui.measure_result, &settings, &units);
        let (v1, v2, v3) = (cx.entity(), cx.entity(), cx.entity());
        let panel = crate::measure_panel::panel(
            selected,
            rows,
            settings,
            units,
            std::rc::Rc::new(move |s, cx| {
                v1.update(cx, |this, cx| {
                    this.ui.measure_settings = s;
                    cx.notify();
                })
            }),
            // A chip's ×: that entity out of the measure.
            std::rc::Rc::new(move |i, cx| {
                v3.update(cx, |this, cx| {
                    let held = this.ui.measure_connectors.len();
                    let Some(list) = &mut this.ui.measure else { return };
                    match i.checked_sub(held) {
                        None => {
                            this.ui.measure_connectors.remove(i);
                        }
                        Some(i) if i < list.len() => {
                            list.remove(i);
                        }
                        Some(_) => return,
                    }
                    let picks = list.clone();
                    this.measure_in_background(picks, cx);
                    this.refresh_scene(false, cx);
                    cx.notify();
                })
            }),
            std::rc::Rc::new(move |_, cx| v2.update(cx, |this, cx| this.toggle_measure(cx))),
            cx,
        );
        const KEY: &str = "asm-measure";
        let docked = self.pane_docked();
        if !docked {
            self.ui.panels.place_first(KEY, Default::default());
        }
        let placed = self.ui.panels.is_placed(KEY);
        let moved = self.ui.panels.from_right(KEY, noshape_ui::measure_taken(), window);
        let panel = crate::ui::moved_panel(noshape_ui::measure_low(panel, self.ui.rail_at.clone(), moved), moved);
        if placed {
            return Some(panel);
        }
        // As far from an open panel as the strip.
        let over = if noshape_ui::floating() { crate::ui::RIGHT_GUTTER } else { 0. };
        let first = div().absolute().top_0().bottom_0().left_0().right(px(-over)).child(panel).child(crate::ui::PanelOffsets::placing(KEY));
        Some(crate::ui::beside_right_panel(docked, Some(first.into_any_element()), None).into_any_element())
    }

    /// Shift+X / Section view…: open the dialog (from the hovered face or the
    /// selected mate connector, else empty: live part-studio/70, live2 18:20); with the
    /// dialog open it cancels; with a section on and no dialog it turns it off.
    pub(super) fn toggle_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &self.ui.section {
            Some(s) if s.dialog.is_some() => return self.close_section_dialog(false, window, cx),
            Some(s) if !s.planes.is_empty() => {
                self.ui.section = None;
                self.rebuild_scene(false, cx);
                cx.notify();
                return;
            }
            _ => {}
        }
        let saved = self.ui.section.take().map(Box::new);
        let mut planes = Vec::new();
        // The face under the pointer (shortcut), else the selected face the
        // menu was opened on (live: right-click a face › Section view… cuts
        // parallel to it, the manipulator at its centroid).
        let menu_face = self.ui.menu_face.take();
        let face = self.hover.clone().filter(|t| t.kind == PickKind::Face).or(menu_face).or_else(|| {
            self.ui.entity_sel.iter().rev().find(|(_, r)| matches!(r, Reference::Face(_))).and_then(|(path, r)| {
                let occ = self.result.occurrences.iter().position(|o| o.path == *path && o.face_refs.contains(r))?;
                Some(AsmPickTarget { path: path.clone(), reference: r.clone(), kind: PickKind::Face, occ, anchor: None })
            })
        });
        if let Some(t) = face {
            planes.extend(self.section_plane_of(&t, cx));
        }
        if planes.is_empty()
            && let Some(id) = self.selected_mate
            && let Some(f) = self.result.connector_frame(id)
        {
            planes.push(AsmSectionPlane::new(f.origin, f.z(), f.x()));
        }
        // Live2 (REQUESTS 18:20 (4)): opened empty, the blue hint at the top centre, as the Part Studio's.
        if planes.is_empty() {
            self.message = Some((false, SELECT_SECTION_PLANE.into()));
        }
        let active = planes.len().saturating_sub(1);
        self.ui.section = Some(AsmSection { planes, include: false, items: Vec::new(), dialog: Some(AsmSectionDialog { items_active: false, active, chosen: true, saved, popup: None, popup_plane: None, intersection: false, select: None }) });
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// "Edit section view…": the dialog on the current section, where ✕
    /// turns the section off (live behaviours "Edit section view…": it does
    /// not restore it, even with nothing changed).
    pub fn edit_section(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.ui.section.as_mut().filter(|s| s.dialog.is_none() && !s.planes.is_empty()) else { return };
        s.dialog = Some(AsmSectionDialog { items_active: false, active: s.planes.len() - 1, chosen: false, saved: None, popup: None, popup_plane: None, intersection: false, select: None });
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// "Turn off section view" (also with the dialog open).
    pub fn turn_off_section(&mut self, cx: &mut Context<Self>) {
        self.ui.section = None;
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// The plane through a picked face (its centroid frame).
    fn section_plane_of(&self, t: &AsmPickTarget, cx: &App) -> Option<AsmSectionPlane> {
        let o = self.result.occurrences.get(t.occ)?;
        let r = Reference::Implicit { on: Box::new(t.reference.clone()), inference: Inference::Centroid };
        let f = noshape_model::assembly::eval::resolve_connector_in(&o.context, Some(&o.body), &r, &self.units(cx))?;
        let w = noshape_model::assembly::eval::matrix_frame(&o.transform).mul(&f);
        Some(AsmSectionPlane::new(w.origin, w.z(), w.x()))
    }

    /// ✓ keeps the section, ✕ / Esc restores what was there before.
    pub(super) fn close_section_dialog(&mut self, accept: bool, _window: &mut Window, cx: &mut Context<Self>) {
        if self.message.as_ref().is_some_and(|(_, m)| m == SELECT_SECTION_PLANE) {
            self.message = None;
        }
        let Some(s) = &mut self.ui.section else { return };
        let Some(d) = s.dialog.take() else { return };
        if !accept {
            self.ui.section = d.saved.map(|b| *b);
        } else if s.planes.is_empty() {
            self.ui.section = None;
        }
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// A pick while the dialog is open: a face for "Section planes" (up to
    /// three), an instance for "Items".
    pub(super) fn section_pick(&mut self, t: AsmPickTarget, cx: &mut Context<Self>) {
        let Some(items_active) = self.ui.section.as_ref().and_then(|s| s.dialog.as_ref()).map(|d| d.items_active) else { return };
        if items_active {
            let top = t.path[0];
            if let Some(s) = &mut self.ui.section {
                match s.items.iter().position(|x| *x == top) {
                    Some(i) => {
                        s.items.remove(i);
                    }
                    None => s.items.push(top),
                }
            }
        } else if t.kind == PickKind::Face
            && let Some(mut pl) = self.section_plane_of(&t, cx)
            && let Some(s) = &mut self.ui.section
            && s.planes.len() < MAX_SECTION_PLANES
        {
            pl.number = crate::section_dialog::next_plane_number(s.planes.iter().map(|p| p.number));
            if self.message.as_ref().is_some_and(|(_, m)| m == SELECT_SECTION_PLANE) {
                self.message = None;
            }
            s.planes.push(pl);
            if let Some(d) = &mut s.dialog {
                d.active = s.planes.len() - 1;
                d.chosen = true;
            }
        }
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// The plane the dialog's manipulator drives (live: only while the
    /// dialog is open).
    fn active_section_plane(&self) -> Option<&AsmSectionPlane> {
        let s = self.ui.section.as_ref()?;
        s.planes.get(s.dialog.as_ref()?.active)
    }

    fn active_section_plane_mut(&mut self) -> Option<&mut AsmSectionPlane> {
        let s = self.ui.section.as_mut()?;
        let i = s.dialog.as_ref()?.active;
        s.planes.get_mut(i)
    }

    /// A pixel's world size at a point.
    /// The move triad's size in world units: a fixed size on screen (live 3087).
    pub(super) fn manip_size(&self, cx: &App) -> f64 {
        crate::assembly_scene::MANIP_SIZE_PX * self.wpp_at(DVec3::ZERO, cx)
    }

    fn wpp_at(&self, _p: DVec3, cx: &App) -> f64 {
        let vp = self.viewport.read(cx);
        vp.camera.world_per_pixel(vp.size().y.max(1.0))
    }

    /// The manipulator glyph for the scene (live assembly/2368, 2370).
    pub(super) fn section_glyph(&self, cx: &App) -> Option<crate::assembly_scene::SectionGlyph> {
        let pl = self.active_section_plane()?;
        let base = pl.base();
        let d = self.ui.section_drag.as_ref().filter(|d| d.moved);
        Some(crate::assembly_scene::SectionGlyph {
            base,
            dir: pl.dir(),
            x: pl.x,
            y: pl.y(),
            wpp: self.wpp_at(base, cx),
            view: self.viewport.read(cx).camera.forward(),
            hovered: match self.hover_overlay {
                Some(OverlayPick::Section(h)) => Some(h),
                _ => None,
            },
            dragging: d.map(|d| d.handle),
            start: d.and_then(|d| match d.handle {
                SectionHandle::Arrow => Some((d.plane0.base(), false)),
                SectionHandle::Ring(_) => Some((d.plane0.dir(), true)),
                SectionHandle::Base => None,
            }),
        })
    }

    /// What a dragged section base snaps to under `position` (live
    /// behaviours "skb (10-24) section base snap + move to origin" (1)): a
    /// vertex within 22 px (also off the parts); on a part, the centre of a
    /// face bounded by one closed edge (a pin's top circle), an edge of the
    /// face under the pointer within 35 px (its nearest point), else the
    /// point on the face. Off the parts and away from vertices: nothing.
    fn section_base_snap(&self, position: glam::DVec2, cx: &App) -> Option<SectionSnap> {
        let vp = self.viewport.read(cx);
        let (ro, rd) = vp.ray(position);
        let to_d = |p: [f32; 3]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
        // The nearest face hit: (ray parameter, occurrence, face).
        let mut hit: Option<(f64, usize, usize)> = None;
        for (oi, o) in self.result.occurrences.iter().enumerate().filter(|(_, o)| !o.hidden) {
            let inv = o.transform.inverse();
            let (lo, ld) = (inv.transform_point3(ro), inv.transform_vector3(rd));
            let m = &o.mesh;
            let pos = |i: u32| m.positions.get(i as usize).copied().map(to_d).unwrap_or_default();
            for (fi, &(first, count)) in m.face_ranges.iter().enumerate() {
                let Some(tris) = m.indices.get(first as usize..(first + count) as usize) else { continue };
                for t in tris.as_chunks::<3>().0 {
                    if let Some(tt) = panels::ray_triangle(lo, ld, pos(t[0]), pos(t[1]), pos(t[2]))
                        && hit.is_none_or(|h| tt < h.0)
                    {
                        hit = Some((tt, oi, fi));
                    }
                }
            }
        }
        // Vertices within 22 px: of the part under the pointer, or of any part.
        let mut best_v: Option<(f64, usize, usize)> = None;
        for (oi, o) in self.result.occurrences.iter().enumerate().filter(|(oi, o)| !o.hidden && hit.is_none_or(|h| h.1 == *oi)) {
            for (vi, v) in o.mesh.vertices.iter().enumerate() {
                let Some(sp) = vp.project(o.transform.transform_point3(to_d(*v))) else { continue };
                let dist = sp.distance(position);
                if dist <= SECTION_SNAP_VERTEX_PX && best_v.is_none_or(|b| dist < b.0) {
                    best_v = Some((dist, oi, vi));
                }
            }
        }
        if let Some((_, oi, vi)) = best_v {
            let o = &self.result.occurrences[oi];
            return Some(SectionSnap { point: o.transform.transform_point3(to_d(o.mesh.vertices[vi])), path: o.path.clone(), entity: o.vertex_refs.get(vi)?.clone(), dots: Vec::new() });
        }
        let (t, oi, fi) = hit?;
        let o = &self.result.occurrences[oi];
        let world = |p: [f32; 3]| o.transform.transform_point3(to_d(p));
        let edges: Vec<usize> = o.context.body(&o.body).and_then(|b| b.shape.edge_faces().ok()).map(|ef| ef.iter().enumerate().filter(|(_, fs)| fs.contains(&(fi as u32))).map(|(ei, _)| ei).collect()).unwrap_or_default();
        let face = o.face_refs.get(fi)?.clone();
        let dots: Vec<DVec3> = edges.iter().filter_map(|ei| o.mesh.edges.get(*ei)).flat_map(|pl| [pl.first(), pl.last()]).flatten().map(|p| world(*p)).collect();
        // A face bounded by one closed edge (a circle): its centre.
        if let [ei] = edges[..]
            && let Some(pl) = o.mesh.edges.get(ei)
            && pl.len() > 2
            && to_d(pl[0]).distance(to_d(pl[pl.len() - 1])) < 1e-9
        {
            let n = (pl.len() - 1) as f64;
            let c = pl[..pl.len() - 1].iter().map(|p| world(*p)).fold(DVec3::ZERO, |a, p| a + p) / n;
            return Some(SectionSnap { point: c, path: o.path.clone(), entity: face, dots: Vec::new() });
        }
        // The face's edges within 35 px: the nearest point on the nearest one.
        let mut best_e: Option<(f64, usize, DVec3)> = None;
        for &ei in &edges {
            let Some(pl) = o.mesh.edges.get(ei) else { continue };
            for w in pl.windows(2) {
                let (a, b) = (world(w[0]), world(w[1]));
                let (Some(sa), Some(sb)) = (vp.project(a), vp.project(b)) else { continue };
                let ab = sb - sa;
                let s = if ab.length_squared() > 1e-12 { ((position - sa).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let dist = (sa + ab * s).distance(position);
                if dist <= SECTION_SNAP_EDGE_PX && best_e.is_none_or(|e| dist < e.0) {
                    best_e = Some((dist, ei, a + (b - a) * s));
                }
            }
        }
        if let Some((_, ei, p)) = best_e {
            return Some(SectionSnap { point: p, path: o.path.clone(), entity: o.edge_refs.get(ei)?.clone(), dots: Vec::new() });
        }
        Some(SectionSnap { point: ro + rd * t, path: o.path.clone(), entity: face, dots })
    }

    /// The arrow's tip and the rings' centre (screen-sized offsets from the base).
    fn section_tip(&self, cx: &App) -> Option<(DVec3, DVec3)> {
        let pl = self.active_section_plane()?;
        let w = self.wpp_at(pl.base(), cx);
        Some((pl.base() + pl.dir() * crate::assembly_scene::SECTION_TIP_PX * w, pl.base() + pl.dir() * crate::assembly_scene::SECTION_RINGS_PX * w))
    }

    /// Where the cursor ray passes closest to the line (point, dir): the
    /// parameter along the line.
    fn line_param(&self, position: glam::DVec2, point: DVec3, dir: DVec3, cx: &App) -> Option<f64> {
        let (o, r) = self.viewport.read(cx).ray(position);
        let w = point - o;
        let (a, b, c) = (dir.dot(dir), dir.dot(r), r.dot(r));
        let (dd, e) = (dir.dot(w), r.dot(w));
        let den = a * c - b * b;
        (den.abs() > 1e-12).then(|| (b * e - c * dd) / den)
    }

    /// Where the cursor ray meets the plane (point, normal).
    fn ray_plane_at(&self, position: glam::DVec2, point: DVec3, normal: DVec3, cx: &App) -> Option<DVec3> {
        let (o, r) = self.viewport.read(cx).ray(position);
        let den = r.dot(normal);
        (den.abs() > 1e-9).then(|| o + r * ((point - o).dot(normal) / den))
    }

    /// A ring's rotation axis (in the plane: ring 0 about Y, ring 1 about X).
    fn ring_axis(pl: &AsmSectionPlane, k: usize) -> DVec3 {
        if k == 0 { pl.y() } else { pl.x }
    }

    /// The plane after turning `plane0` by `angle` about a ring's axis
    /// through its manipulator base.
    fn rotated_plane(plane0: &AsmSectionPlane, k: usize, angle: f64) -> AsmSectionPlane {
        let q = glam::DQuat::from_axis_angle(Self::ring_axis(plane0, k), angle);
        let mut pl = plane0.clone();
        pl.origin = plane0.base();
        pl.offset = 0.0;
        pl.normal = (q * plane0.normal).normalize();
        pl.x = (q * plane0.x).normalize();
        pl
    }

    /// A press on a section handle starts its drag.
    pub(super) fn start_section_drag(&mut self, position: glam::DVec2, cx: &mut Context<Self>) -> bool {
        let Some(OverlayPick::Section(handle)) = self.hover_overlay else { return false };
        let Some(pl) = self.active_section_plane().cloned() else { return false };
        let (mut s0, mut v0, mut grab0) = (0.0, DVec3::ZERO, DVec3::ZERO);
        match handle {
            SectionHandle::Arrow => s0 = self.line_param(position, pl.base(), pl.dir(), cx).unwrap_or(0.0),
            SectionHandle::Ring(k) => {
                let (_, c) = self.section_tip(cx).unwrap_or((pl.base(), pl.base()));
                let axis = Self::ring_axis(&pl, k);
                v0 = self.ray_plane_at(position, c, axis, cx).and_then(|p| (p - c).try_normalize()).unwrap_or(pl.dir());
            }
            SectionHandle::Base => grab0 = self.ray_plane_at(position, pl.base(), pl.normal, cx).unwrap_or(pl.base()),
        }
        self.ui.section_value = None;
        self.ui.section_drag = Some(SectionDrag { handle, plane0: pl, s0, v0, grab0, value: 0.0, moved: false, snap: None });
        cx.notify();
        true
    }

    /// Dragging a handle: the arrow moves the plane along its normal (the
    /// value is the distance from the drag's start), a ring turns it
    /// (snapping to 5° near one), the base moves the manipulator over it.
    pub(super) fn drag_section(&mut self, position: glam::DVec2, shift: bool, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.ui.section_drag.clone() else { return false };
        let pl0 = &d.plane0;
        let new_plane = match d.handle {
            SectionHandle::Arrow => {
                let Some(t) = self.line_param(position, pl0.base(), pl0.dir(), cx) else { return true };
                // Live asm-views2-1118: the plane moves in 0.1 mm steps ("-1.1 mm" … "-6.6 mm").
                let v = super::explode_drag_round(t - d.s0, &self.units(cx));
                let mut pl = pl0.clone();
                pl.offset = pl0.offset + v * pl0.dir().dot(pl0.normal);
                Some((pl, v))
            }
            SectionHandle::Ring(k) => {
                let c = pl0.base() + pl0.dir() * crate::assembly_scene::SECTION_RINGS_PX * self.wpp_at(pl0.base(), cx);
                let axis = Self::ring_axis(pl0, k);
                let Some(p) = self.ray_plane_at(position, c, axis, cx) else { return true };
                let Some(v) = (p - c).try_normalize() else { return true };
                // Live's snap (5° / 1° / 0.1° by the pointer's distance).
                let radius_px = (p - c).length() / self.wpp_at(c, cx).max(1e-12);
                let deg = crate::viewport::angular_snap_deg(d.v0.cross(v).dot(axis).atan2(d.v0.dot(v)).to_degrees(), radius_px, shift);
                let angle = deg.to_radians();
                Some((Self::rotated_plane(pl0, k, angle), angle))
            }
            SectionHandle::Base => {
                // On geometry the base snaps (the cut stays until release);
                // off the parts it follows the pointer in the plane.
                let snap = self.section_base_snap(position, cx);
                let p = match &snap {
                    Some(s) => s.point,
                    None => match self.ray_plane_at(position, pl0.base(), pl0.normal, cx) {
                        Some(p) => p - (d.grab0 - pl0.base()),
                        None => return true,
                    },
                };
                if let Some(dd) = &mut self.ui.section_drag {
                    dd.snap = snap;
                }
                let mut pl = pl0.clone();
                let delta = p - pl0.base();
                pl.origin += delta - pl0.normal * delta.dot(pl0.normal);
                Some((pl, 0.0))
            }
        };
        if let Some((pl, v)) = new_plane {
            if let Some(slot) = self.active_section_plane_mut() {
                *slot = pl;
            }
            if let Some(dd) = &mut self.ui.section_drag {
                dd.value = v;
                dd.moved = true;
            }
            self.rebuild_scene(false, cx);
            cx.notify();
        }
        true
    }

    /// The end of a handle drag: an arrow or ring drag leaves its value box
    /// open, focused and selected (live).
    pub(super) fn end_section_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.ui.section_drag.take() else { return false };
        // Live: on release the plane moves to pass through the snapped point
        // (an edge below the plane brings the cut down to it).
        if let Some(s) = d.snap.as_ref().filter(|_| d.handle == SectionHandle::Base)
            && let Some(slot) = self.active_section_plane_mut()
        {
            slot.origin = s.point - slot.normal * slot.offset;
            // The cut moves with it (the clip planes are scene data).
            self.rebuild_scene(false, cx);
        }
        if d.moved && d.handle != SectionHandle::Base {
            self.open_section_value(&d, window, cx);
        }
        self.refresh_scene(false, cx);
        cx.notify();
        true
    }

    /// A section drag's value as live shows it: lengths with 1 decimal,
    /// angles with up to 3, "deg".
    fn section_value_text(&self, handle: SectionHandle, v: f64, cx: &App) -> String {
        let units = self.units(cx);
        match handle {
            SectionHandle::Ring(_) => noshape_units::format_quantity_with(noshape_units::Quantity::radians(v), &units, 3).replace('°', " deg"),
            _ => noshape_units::format_quantity_with(noshape_units::Quantity::meters(v), &units, 1),
        }
    }

    pub(super) fn open_section_value(&mut self, d: &SectionDrag, window: &mut Window, cx: &mut Context<Self>) {
        use crate::quantity_field::{CommitVia, QuantityEvent, QuantityInput, QuantitySpec};
        let text = self.section_value_text(d.handle, d.value, cx);
        let dim = if matches!(d.handle, SectionHandle::Ring(_)) { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let units = self.units(cx);
        let input = cx.new(|cx| QuantityInput::new(text, QuantitySpec::quantity(dim).canvas(), units, window, cx));
        let sub = cx.subscribe_in(&input, window, |this: &mut Self, _, ev: &QuantityEvent, window, cx| match ev {
            QuantityEvent::Committed(CommitVia::Enter | CommitVia::Step) => this.apply_section_value(cx),
            // Live: Esc closes the box only (the plane stays).
            QuantityEvent::Escape => {
                this.ui.section_value = None;
                window.focus(&this.focus, cx);
                cx.notify();
            }
            _ => {}
        });
        let state = input.read(cx).state().clone();
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.ui.section_value = Some(SectionValue { handle: d.handle, plane0: d.plane0.clone(), input, _sub: sub });
    }

    /// Enter in the value box: the plane at the typed value from where the
    /// drag started; the box stays open (live).
    fn apply_section_value(&mut self, cx: &mut Context<Self>) {
        let Some(sv) = &self.ui.section_value else { return };
        let Some(v) = sv.input.read(cx).value() else { return };
        let pl0 = sv.plane0.clone();
        let pl = match sv.handle {
            SectionHandle::Arrow => {
                let mut pl = pl0.clone();
                pl.offset = pl0.offset + v * pl0.dir().dot(pl0.normal);
                pl
            }
            SectionHandle::Ring(k) => Self::rotated_plane(&pl0, k, v),
            SectionHandle::Base => return,
        };
        if let Some(slot) = self.active_section_plane_mut() {
            *slot = pl;
        }
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// The value box at the arrow's tip, upper right (live assembly/2370:
    /// 75 x 26, about 40 px right and 35 px above the tip): the dragged value
    /// while dragging, then the canvas field.
    pub(super) fn render_section_value(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tip, _) = self.section_tip(cx)?;
        let s = self.viewport.read(cx).project(tip)?;
        let at = div().absolute().left(px(s.x as f32 + 40.)).top(px(s.y as f32 - 35.));
        if let Some(d) = self.ui.section_drag.as_ref().filter(|d| d.moved && d.handle != SectionHandle::Base) {
            let text = self.section_value_text(d.handle, d.value, cx);
            return Some(noshape_ui::handle_box(at).px(noshape_ui::field_side(3.)).flex().items_center().justify_end().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(text).into_any_element());
        }
        let sv = self.ui.section_value.as_ref()?;
        Some(at.w(px(noshape_ui::handle_width())).h(noshape_ui::sm(26.)).id("asm-section-value").occlude().child(sv.input.clone()).into_any_element())
    }

    /// The open Section view dialog's contents.
    pub(super) fn section_props(&self, cx: &App) -> Option<crate::section_dialog::Props> {
        let s = self.ui.section.as_ref()?;
        let d = s.dialog.as_ref()?;
        let asm = self.assembly(cx);
        let items = s.items.iter().map(|id| asm.and_then(|a| a.instance(*id).map(|i| i.name.clone())).unwrap_or_default()).collect();
        Some(crate::section_dialog::Props { include: s.include, intersection: d.intersection, select: d.select.clone(), items_active: d.items_active, planes: s.planes.iter().map(|p| (p.number, p.direction_name().to_string())).collect(), active: if d.chosen { d.active } else { usize::MAX }, items, popup: d.popup })
    }

    pub(super) fn render_section(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = cx.entity();
        let s = self.ui.section.as_mut()?;
        let include = s.include;
        let select = s.dialog.as_mut()?.select.get_or_insert_with(|| crate::section_dialog::selection_select(&view, Self::on_section_action, cx)).clone();
        select.update(cx, |s, _| s.set_items(vec![("exclude".into(), "Exclude".into()), ("include".into(), "Include".into())], if include { "include" } else { "exclude" }));
        let props = self.section_props(cx)?;
        Some(crate::section_dialog::render(props, "asm-section", &view, Self::on_section_action, cx))
    }

    fn on_section_action(&mut self, a: crate::section_dialog::Action, w: &mut Window, cx: &mut Context<Self>) {
        use crate::section_dialog::Action;
        if matches!(a, Action::Accept | Action::Cancel) {
            return self.close_section_dialog(a == Action::Accept, w, cx);
        }
        let Some(s) = &mut self.ui.section else { return };
        match a {
            Action::Include(include) => s.include = include,
            Action::Intersection(on) => {
                if let Some(d) = &mut s.dialog {
                    d.intersection = on;
                }
            }
            Action::ItemsActive(items) => {
                if let Some(d) = &mut s.dialog {
                    d.items_active = items;
                }
            }
            Action::RemovePlane(i) => {
                if i < s.planes.len() {
                    s.planes.remove(i);
                }
                if let Some(d) = &mut s.dialog {
                    d.active = s.planes.len().saturating_sub(1);
                }
            }
            Action::RemoveItem(i) => {
                if i < s.items.len() {
                    s.items.remove(i);
                }
            }
            // Live ("Select default plane", as in the Part Studio): the
            // button opens the popup; a plane chosen there is added (and
            // replaced by the next choice) until ✓ commits it or ✕ takes it
            // away again.
            Action::PlaneButton => {
                if let Some(d) = &mut s.dialog {
                    d.popup = if d.popup.is_some() { None } else { Some(Default::default()) };
                    d.popup_plane = None;
                }
            }
            Action::PopupList => {
                if let Some(p) = s.dialog.as_mut().and_then(|d| d.popup.as_mut()) {
                    p.list_open = !p.list_open;
                }
            }
            Action::PopupPick(k) => {
                let Some(d) = &mut s.dialog else { return };
                let (normal, x) = [(DVec3::Z, DVec3::X), (DVec3::NEG_Y, DVec3::X), (DVec3::X, DVec3::Y)][k.min(2)];
                let mut pl = AsmSectionPlane::new(DVec3::ZERO, normal, x);
                pl.number = crate::section_dialog::next_plane_number(s.planes.iter().map(|p| p.number));
                let i = match d.popup_plane.filter(|i| *i < s.planes.len()) {
                    Some(i) => {
                        pl.number = s.planes[i].number;
                        s.planes[i] = pl;
                        i
                    }
                    None if s.planes.len() >= MAX_SECTION_PLANES => return,
                    None => {
                        s.planes.push(pl);
                        s.planes.len() - 1
                    }
                };
                d.popup_plane = Some(i);
                d.active = i;
                d.chosen = true;
                d.items_active = false;
                if let Some(p) = &mut d.popup {
                    p.list_open = false;
                }
            }
            // Flip plane names the other side (live: "Section plane 2 (Back)").
            Action::PopupFlip => {
                let Some(d) = &s.dialog else { return };
                let i = d.popup_plane.unwrap_or(d.active);
                if let Some(pl) = s.planes.get_mut(i) {
                    pl.flipped = !pl.flipped;
                }
            }
            Action::PopupCommit => {
                if let Some(d) = &mut s.dialog {
                    d.popup = None;
                    d.popup_plane = None;
                }
            }
            Action::PopupCancel => {
                let Some(d) = &mut s.dialog else { return };
                d.popup = None;
                if let Some(i) = d.popup_plane.take().filter(|i| *i < s.planes.len()) {
                    s.planes.remove(i);
                    d.active = s.planes.len().saturating_sub(1);
                }
            }
            Action::Accept | Action::Cancel => {}
        }
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// Isolate / Make transparent › Expand: switch distance / connectivity
    /// (back to no expansion) or add / remove steps.
    pub(super) fn set_iso_expand(&mut self, connectivity: Option<bool>, delta: i32, cx: &mut Context<Self>) {
        let transparent = self.isolate.is_none();
        let Some(current) = (if transparent { self.ui.transparent.clone() } else { self.isolate.clone() }) else { return };
        let (mut by_conn, mut steps, seeds) = self.ui.iso_expand.clone().unwrap_or_else(|| {
            let mut seeds: Vec<InstanceId> = current.iter().filter(|p| p.len() == 1).map(|p| p[0]).collect();
            seeds.sort();
            // Live default: "Expand: connectivity".
            (true, 0, seeds)
        });
        if let Some(c) = connectivity {
            by_conn = c;
            steps = 0;
        }
        let Some(asm) = self.assembly(cx) else { return };
        let order = analysis::isolate_expansion(&self.result, asm, &seeds, by_conn);
        steps = (steps as i32 + delta).clamp(0, order.len() as i32) as usize;
        // Expanding works on top-level instances; isolated nested
        // occurrences stay as they are.
        let mut set: noshape_model::assembly::OccurrenceSet = current.iter().filter(|p| p.len() > 1).cloned().collect();
        set.extend(seeds.iter().map(|i| vec![*i]));
        for s in order.iter().take(steps) {
            set.extend(s.iter().map(|i| vec![*i]));
        }
        if transparent {
            self.ui.transparent = Some(set);
        } else {
            self.isolate = Some(set);
        }
        self.ui.iso_expand = Some((by_conn, steps, seeds));
        self.rebuild_scene(true, cx);
        cx.notify();
    }

}

// ---------------------------------------------------------------- export

impl AssemblyView {
    /// Export… (instance menu: those instances; top-level row: the whole
    /// assembly): Onshape's Export modal with the assembly format list
    /// (part_studio/export.rs); parts are written at their assembly positions.
    pub(super) fn open_asm_export(&mut self, ids: Option<Vec<InstanceId>>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_occurrence_export(ids.map(|ids| ids.into_iter().map(|i| vec![i]).collect()), window, cx);
    }

    /// Export… of occurrences by path (all: `None`).
    pub(super) fn open_occurrence_export(&mut self, ids: Option<Vec<Vec<InstanceId>>>, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let tab_name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let one = match ids.as_deref() {
            Some([one]) => self.occurrence_instance(one, cx),
            _ => None,
        };
        // A part instance exports as the Part Studio's part does (live asm-menu-export: "<Part Studio> - <part>", no
        // assembly checkboxes).
        let part = one.as_ref().and_then(|i| match &i.source {
            InstanceSource::Part { studio, .. } => {
                let doc = &self.doc.read(cx).session.doc;
                let part = i.name.rsplit_once(" <").map_or(i.name.as_str(), |(n, _)| n).to_string();
                Some((doc.tab(*studio).map(|t| t.name.clone()).unwrap_or_default(), part))
            }
            _ => None,
        });
        let (element, base, values) = match (&part, &one) {
            (Some((studio, name)), _) => (noshape_model::export_rules::ExportElement::Part, format!("{studio} - {name}"), crate::export_naming::values(&self.doc.read(cx).name(), studio, name, None)),
            (None, Some(i)) => (noshape_model::export_rules::ExportElement::Assembly, i.name.clone(), crate::export_naming::values(&self.doc.read(cx).name(), &tab_name, &i.name, None)),
            (None, None) => {
                let base = if tab_name.is_empty() { "Assembly".to_string() } else { tab_name.clone() };
                (noshape_model::export_rules::ExportElement::Assembly, base.clone(), crate::export_naming::values(&self.doc.read(cx).name(), &tab_name, &base, None))
            }
        };
        // Through the user's export rules (Preferences › User export rules).
        let base = crate::export_naming::default_name(element, noshape_ops::export::ExportSettings::default().format.label(), &values, base);
        let parts_only = part.is_some();
        let run: crate::assembly_hooks::RunExport = std::rc::Rc::new(move |s, name, window, cx| {
            let (v, ids) = (view.clone(), ids.clone());
            if let Some(msg) = noshape_ops::export::missing_writer(s.format) {
                v.update(cx, |this, cx| {
                    this.message = Some((true, msg));
                    cx.notify();
                });
                return;
            }
            // Options › Store file in a new tab: no download.
            if s.options == 2 {
                v.update(cx, |this, cx| this.run_asm_export(s, name, ids, None, cx));
                return;
            }
            // The saved file's own extension (OBJ downloads a .zip, as live).
            let ext = s.file_ext();
            crate::file_dialogs::request_save_path("Export", format!("{name}.{ext}"), ext, window, cx, move |path, cx| {
                v.update(cx, |this, cx| this.run_asm_export(s, name, ids, Some(path), cx));
            });
        });
        crate::assembly_hooks::open_export_modal(base, true, parts_only, run, window, cx);
    }

    /// Export instances `ids` (None: all) as `s` says, to `download` (None: Options › Store file in a new tab). Live
    /// (live2 export-feel-1118, asm-export-1150, as a Part Studio's): the file is written off the UI thread, then
    /// "<name> was exported successfully." (no extension) in the Notifications bell.
    pub(crate) fn run_asm_export(&mut self, mut s: noshape_ops::export::ExportSettings, name: String, ids: Option<Vec<Vec<InstanceId>>>, download: Option<std::path::PathBuf>, cx: &mut Context<Self>) {
        let mut asm = self.export_assembly(ids.as_deref(), s.hidden, cx);
        if s.format == noshape_ops::export::PartFormat::Urdf {
            let doc = &self.doc.read(cx).session.doc;
            if let Some(noshape_model::TabContent::Assembly(data)) = doc.tab(self.tab).map(|t| &t.content) {
                asm = asm.with_kinematics(doc, data, &self.result);
            }
        }
        let file = format!("{name}.{}", s.file_ext());
        s.name = name.clone();
        crate::export_store::export_in_background(self.doc.clone(), self.tab, crate::export_store::ExportJob { name, file, options: s.options, download, running: None }, move |p| noshape_ops::export::write_assembly_export(&s, p, &asm), cx);
    }

    /// Tab › Export… of an Assembly tab: the whole assembly.
    pub fn open_export_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.assembly(cx).is_some_and(|a| a.instances.is_empty()) {
            return crate::os_ui::open_no_geometry_export(window, cx);
        }
        self.open_asm_export(None, window, cx);
    }

    /// What to export: instances `ids` (None: all), hidden ones only with
    /// "Include hidden instances in export"; STEP keeps the assembly
    /// (`noshape_ops::export::write_assembly_export`).
    fn export_assembly(&self, ids: Option<&[Vec<InstanceId>]>, include_hidden: bool, cx: &App) -> noshape_ops::export::AssemblyExport {
        let root = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_else(|| "Assembly".into());
        noshape_ops::export::AssemblyExport::of_occurrences(&root, &self.result, ids, include_hidden)
    }
}

// ---------------------------------------------------------------- center of mass

impl AssemblyView {
    /// Show / Hide center of mass (instance menus: those instances; top-level
    /// row: the whole assembly). Parts are weighted by their density
    /// (volume when a part has no material).
    pub(super) fn toggle_center_of_mass(&mut self, ids: Vec<InstanceId>, cx: &mut Context<Self>) {
        let shown = self.ui.com_ids.as_ref().is_some_and(|cur| *cur == ids);
        self.ui.com = None;
        self.ui.com_ids = (!shown).then_some(ids);
        self.refresh_center_of_mass(cx);
        cx.notify();
    }

    /// The shown center of mass at the solved positions: from each part's own center, worked out once off the UI
    /// thread (a big imported part takes seconds; a drag re-evaluates on every move).
    pub(super) fn refresh_center_of_mass(&mut self, cx: &mut Context<Self>) {
        let Some(ids) = self.ui.com_ids.clone() else {
            self.ui.com = None;
            return;
        };
        let doc = &self.doc.read(cx).session.doc;
        let parts: Vec<_> = self
            .result
            .occurrences
            .iter()
            .filter(|o| !o.hidden && (ids.is_empty() || ids.contains(&o.top())))
            .map(|o| {
                let density = noshape_model::assembly::bom::occurrence_props(doc, &self.result, o).and_then(|p| p.density);
                (Arc::as_ptr(&o.context) as usize, o.body.clone(), density.map(f64::to_bits), o.context.clone(), o.transform)
            })
            .collect();
        let missing: Vec<_> = parts.iter().filter(|(c, b, d, _, _)| !self.ui.com_parts.contains_key(&(*c, b.clone(), *d))).map(|(c, b, d, ctx, _)| (*c, b.clone(), *d, ctx.clone())).collect();
        if !missing.is_empty() {
            self.ui.com_task = Some(cx.spawn(async move |this, cx| {
                let done = cx
                    .background_spawn(async move {
                        missing
                            .into_iter()
                            .map(|(c, b, d, ctx)| {
                                let density = d.map(f64::from_bits);
                                let mp = noshape_model::regen::measure::mass_properties(&ctx, std::slice::from_ref(&b), &|_| density);
                                ((c, b, d), mp.map(|mp| (mp.mass.unwrap_or(mp.volume), mp.center_of_mass)).unwrap_or((0.0, DVec3::ZERO)))
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.ui.com_parts.extend(done);
                    this.ui.com_task = None;
                    this.refresh_center_of_mass(cx);
                    cx.notify();
                });
            }));
            return;
        }
        // Only the parts shown now stay remembered (an edited part's old model goes).
        let used: HashSet<(usize, BodyId, Option<u64>)> = parts.iter().map(|(c, b, d, _, _)| (*c, b.clone(), *d)).collect();
        self.ui.com_parts.retain(|k, _| used.contains(k));
        let (mut mass, mut moment) = (0.0, DVec3::ZERO);
        for (c, b, d, _, t) in &parts {
            let (m, local) = self.ui.com_parts[&(*c, b.clone(), *d)];
            mass += m;
            moment += t.transform_point3(local) * m;
        }
        if mass > 0.0 {
            self.ui.com = Some((ids, moment / mass));
        } else {
            self.ui.com = None;
            self.ui.com_ids = None;
            self.message = Some((false, "No solid parts to compute a center of mass for.".into()));
        }
    }

    /// The center of mass indicator (Onshape's quartered circle).
    pub(super) fn render_center_of_mass(&self, cx: &App) -> Option<AnyElement> {
        let (_, at) = self.ui.com.as_ref()?;
        let vp = self.viewport.read(cx);
        let p = vp.project(*at)?;
        Some(div().absolute().left(px(p.x as f32 - 9.)).top(px(p.y as f32 - 9.)).child(crate::assets::icon(&icon_path("com-indicator"), 18., cx)).into_any_element())
    }
}

/// A value with up to three decimals and no trailing zeros ("3.6", "12").
fn trim_number(x: f64) -> String {
    let t = noshape_units::to_fixed(x, 3);
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".to_string() } else { t.to_string() }
}

/// The "Origin of new Part Studio" field. Live: opened from the toolbar it
/// starts empty (✓ then just closes, qa4 round 5 s2); from the Origin row's
/// menu it is prefilled with the Origin (assembly/542).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsOrigin {
    Unset,
    Origin,
    Connector(MateId),
}

impl PsOrigin {
    /// The chip text (None: the empty field).
    pub fn chip(self, connector_name: impl FnOnce(MateId) -> Option<String>) -> Option<String> {
        match self {
            PsOrigin::Unset => None,
            PsOrigin::Origin => Some("Origin".into()),
            PsOrigin::Connector(id) => Some(connector_name(id).unwrap_or_else(|| "Origin".into())),
        }
    }
}

/// The filter box's help (live, behaviours "qa (2026-10-27, P2) assembly
/// instance list: Filter by name finds pattern instances", request 1519).
fn filter_help() -> AnyElement {
    const ROWS: [(&str, &str); 10] = [
        (":part", "Filter by part contents"),
        (":assembly", "Filter by subassemblies"),
        (":mate", "Filter by mates and relations"),
        (":matelimits", "Filter by mates with limits"),
        (":folder", "Filter by assembly folders"),
        (":errors", "Filter by contents with errors"),
        (":warnings", "Filter by contents with warnings"),
        (":suppressed", "Filter by suppressed contents"),
        (":hidden", "Filter by hidden contents"),
        (":shown", "Filter by shown contents"),
    ];
    v_flex()
        .w(noshape_ui::text_width(330.))
        .p(noshape_ui::spaced(10.))
        .gap(noshape_ui::between(4.))
        .bg(noshape_ui::role::surface_panel())
        .border_1()
        .border_color(noshape_ui::role::border_subtle())
        .rounded(px(noshape_ui::t().radius.control))
        .shadow(noshape_ui::menu_shadow())
        .map(noshape_ui::page_card)
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_primary())
        .child("Search with filters or a partial name.")
        .children(ROWS.iter().map(|(token, what)| {
            h_flex().child(div().font_weight(noshape_ui::bold()).child(*token)).child(div().pl(noshape_ui::spaced(4.)).italic().child("name")).child(div().child(format!(":\u{a0}{what}")))
        }))
        .child(div().pt(noshape_ui::spaced(4.)).child("For an exact name, use quotation marks: :part \"Part 1 <1>\". Filters combine: :part :hidden finds hidden parts."))
        .into_any_element()
}

/// Where a graphics right-click menu of height `h` opens for a click at `pos` (see
/// [`AssemblyView::render_graphics_menu`]): its anchor corner and that corner's position.
fn graphics_menu_place(pos: Point<Pixels>, h: Pixels, view: Size<Pixels>) -> (Anchor, Point<Pixels>) {
    let pos = point(pos.x.floor(), pos.y.floor());
    let below = pos.y + noshape_ui::spaced(2.) + h <= view.height;
    let right = pos.x + noshape_ui::spaced(250.) <= view.width;
    match (below, right) {
        (true, true) => (Anchor::TopLeft, point(pos.x, pos.y + noshape_ui::spaced(2.))),
        (true, false) => (Anchor::TopRight, point(pos.x - noshape_ui::hairline(), pos.y + noshape_ui::spaced(2.))),
        (false, true) => (Anchor::BottomLeft, point(pos.x, pos.y + noshape_ui::spaced(4.))),
        (false, false) => (Anchor::BottomRight, point(pos.x - noshape_ui::hairline(), pos.y + noshape_ui::spaced(4.))),
    }
}

#[cfg(test)]
mod ps_origin_tests {
    use super::PsOrigin;
    use noshape_model::assembly::MateId;

    #[::core::prelude::v1::test]
    fn the_toolbar_field_starts_empty() {
        assert_eq!(PsOrigin::Unset.chip(|_| None), None);
        assert_eq!(PsOrigin::Origin.chip(|_| None).as_deref(), Some("Origin"));
        assert_eq!(PsOrigin::Connector(MateId(3)).chip(|_| Some("Mate connector 1".into())).as_deref(), Some("Mate connector 1"));
    }
}
