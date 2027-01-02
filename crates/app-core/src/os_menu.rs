//! Onshape's right-click menu (live DOM, dom/context-menus-partstudio.txt):
//! white, 1 px `#ccc` outline, radius 4, shadow `0 5px 10px rgba(0,0,0,.2)`,
//! 1 px padding; 22 px rows of 12 px `#333` text starting 36 px from the
//! left, a 16 px full-color icon 11 px from the left, hover `#def1fb`,
//! 1 px `#ddd` separators across the whole width, and submenus (▸) that
//! open beside their row.
//!
//! The builder API mirrors the kit's `PopupMenu` (`item`, `separator`,
//! `submenu`), so a menu builder switches by changing its import.
//! [`OsContextMenuExt::os_context_menu`] opens one on right-click; each
//! window opened with [`open_window`] draws its own open menu.

use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, ThemeStyled as _, h_flex, menu, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

/// Row height and text size (live).
fn menu_row_h() -> f32 {
    noshape_ui::t().menu.row
}
/// Chrome's native `<select>` list shows at most 20 rows, then scrolls (live tx199-font-pick "picked": 20 of 32
/// fonts, Open Sans the last one shown).
const NATIVE_ROWS: usize = 20;
/// Text inset from the menu's left edge, and the icon's.
const TEXT_X: f32 = 36.;
/// The room right of a right-click menu's labels.
const PLAIN_SIDE: f32 = 10.;

/// The room above and below a label that goes on in a second line, and the height of its lines.
fn wrap_pad() -> Pixels {
    noshape_ui::spaced(2.)
}

fn wrap_line() -> Pixels {
    noshape_ui::text_line(18.)
}
const ICON_X: f32 = 11.;
const ICON: f32 = 16.;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

actions!(os_menu, [MenuUp, MenuDown, MenuLeft, MenuRight, MenuConfirm, MenuDismiss, MenuTab, MenuSpace]);

/// The menu keys are bound in this app (once per app, not per process: every UI test has its own).
struct MenuKeysBound;

impl Global for MenuKeysBound {}

/// Menu keys, bound in the menu's own key context so they win over the
/// window's bindings (Esc = Cancel, arrows = rotate the view).
fn bind_keys(cx: &mut App) {
    if cx.has_global::<MenuKeysBound>() {
        return;
    }
    cx.set_global(MenuKeysBound);
    let ctx = Some("OsMenu");
    cx.bind_keys([
        KeyBinding::new("up", MenuUp, ctx),
        KeyBinding::new("down", MenuDown, ctx),
        KeyBinding::new("left", MenuLeft, ctx),
        KeyBinding::new("right", MenuRight, ctx),
        KeyBinding::new("enter", MenuConfirm, ctx),
        KeyBinding::new("escape", MenuDismiss, ctx),
        KeyBinding::new("tab", MenuTab, ctx),
        KeyBinding::new("shift-tab", MenuTab, ctx),
        KeyBinding::new("space", MenuSpace, ctx),
    ]);
}

/// Paint order of open menus: the kit's popup priority (gpui-base
/// `POPUP_PRIORITY`), so menus opened from a dialog (selects) draw above it.
const POPUP_PRIORITY: usize = 100;

pub enum MenuIcon {
    /// A full-color app icon (`assets::icon`).
    Named(SharedString),
    /// A kit icon (single color).
    Kit(Box<Icon>),
    /// A color swatch: 17 px, radius 3 (live menus/rmb-ps-featurelist-sketch:
    /// "Edit sketch appearance…" shows the sketch's color).
    Swatch(Hsla),
    /// A custom feature's initials box ("uF"; live's custom features menus).
    Initials(SharedString),
    /// A text glyph standing for an icon (a drawing panel's ✕ / ◍ choices); not part of the row's name.
    Glyph(SharedString),
}

/// One row of an [`OsMenu`].
pub enum OsMenuItem {
    Item { label: SharedString, icon: Option<MenuIcon>, checked: bool, disabled: bool, handler: Option<Handler>, keys: Vec<SharedString>, user: bool, note: Option<SharedString>, badge: Option<(SharedString, Rgba)> },
    Separator,
    /// `disabled`: an empty submenu, greyed and never opened (live's greyed
    /// "Merge ▸" for one table cell).
    Submenu { label: SharedString, icon: Option<MenuIcon>, menu: Entity<OsMenu>, disabled: bool },
}

impl OsMenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self::Item { label: label.into(), icon: None, checked: false, disabled: false, handler: None, keys: Vec::new(), user: false, note: None, badge: None }
    }

    /// A grey italic note after the label (live's contexts list: "Context 1" then its assembly's name); not part of
    /// the row's name.
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        if let Self::Item { note, .. } = &mut self {
            *note = Some(text.into());
        }
        self
    }

    /// A coloured badge after the label, white text (live's Releases ▸ rows: "R1" then "Rejected" on red); not part of
    /// the row's name (the list's state reads it apart: `badges`).
    pub fn badge(mut self, text: impl Into<SharedString>, fill: Rgba) -> Self {
        if let Self::Item { badge, .. } = &mut self {
            *badge = Some((text.into(), fill));
        }
        self
    }

    /// The label is user content (a configuration, part, view… name), drawn
    /// with [`crate::ui::user_text`] so it's never translated.
    pub fn user(mut self) -> Self {
        if let Self::Item { user, .. } = &mut self {
            *user = true;
        }
        self
    }

    /// Shortcut key chips at the right ("shift", "ctrl", "s"), as Onshape's
    /// Feature Studio Commit menu.
    pub fn keys(mut self, chips: &[&str]) -> Self {
        if let Self::Item { keys, .. } = &mut self {
            *keys = chips.iter().map(|k| SharedString::from(k.to_string())).collect();
        }
        self
    }

    /// A single-color kit icon at the left.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        if let Self::Item { icon: i, .. } | Self::Submenu { icon: i, .. } = &mut self {
            *i = Some(MenuIcon::Kit(Box::new(icon.into())));
        }
        self
    }

    /// A color swatch at the left instead of an icon.
    pub fn swatch(mut self, color: Hsla) -> Self {
        if let Self::Item { icon: i, .. } | Self::Submenu { icon: i, .. } = &mut self {
            *i = Some(MenuIcon::Swatch(color));
        }
        self
    }

    /// A full-color app icon at the left (Onshape's menus show the tool icons).
    pub fn icon_name(mut self, name: &str) -> Self {
        if let Self::Item { icon: i, .. } | Self::Submenu { icon: i, .. } = &mut self {
            *i = Some(MenuIcon::Named(SharedString::from(name.to_string())));
        }
        self
    }

    /// A custom feature's initials box at the left ("uF" for "uip Feature").
    pub fn initials(mut self, name: &str) -> Self {
        if let Self::Item { icon: i, .. } | Self::Submenu { icon: i, .. } = &mut self {
            *i = Some(MenuIcon::Initials(SharedString::from(name.to_string())));
        }
        self
    }

    /// A text glyph at the icon position ([`MenuIcon::Glyph`]).
    pub fn glyph(mut self, text: &str) -> Self {
        if let Self::Item { icon: i, .. } | Self::Submenu { icon: i, .. } = &mut self {
            *i = Some(MenuIcon::Glyph(SharedString::from(text.to_string())));
        }
        self
    }

    /// A ✓ at the icon position (camera menu choices).
    pub fn checked(mut self, on: bool) -> Self {
        if let Self::Item { checked, .. } = &mut self {
            *checked = on;
        }
        self
    }

    /// Gray and not clickable.
    pub fn disabled(mut self, on: bool) -> Self {
        if let Self::Item { disabled, .. } = &mut self {
            *disabled = on;
        }
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        if let Self::Item { handler, .. } = &mut self {
            *handler = Some(Rc::new(f));
        }
        self
    }

    fn clickable(&self) -> bool {
        matches!(self, Self::Item { disabled: false, .. } | Self::Submenu { disabled: false, .. })
    }
}

/// An Onshape right-click menu. Emits [`DismissEvent`] when an item was
/// clicked (also from a submenu), on Esc and on a click outside.
pub struct OsMenu {
    items: Vec<OsMenuItem>,
    /// Rows' side tooltips (`side_tip`), by row.
    tips: std::collections::HashMap<usize, (SharedString, SharedString)>,
    /// Rows that leave the menu open when picked ([`OsMenu::item_keep_open`]).
    keep_open: std::collections::HashSet<usize>,
    /// A picked row leaves the list and the menu stays open ([`OsMenu::picked_rows_leave`]).
    picked_leave: bool,
    /// A native list's scroll (past [`NATIVE_ROWS`] rows), set once to show the checked row.
    scroll: ScrollHandle,
    revealed: bool,
    focus: FocusHandle,
    hovered: Option<usize>,
    /// The row under a pointer that hasn't moved since the menu opened is found once, on the first paint.
    hover_checked: bool,
    /// Painted bounds of this menu and of its open submenu (outside clicks).
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Submenu rows' painted tops (window coordinates): a wrapped label above
    /// makes a row taller than the pitch.
    row_tops: Rc<std::cell::RefCell<std::collections::HashMap<usize, Pixels>>>,
    /// How much a label on two lines adds to its row's height, by row.
    taller: std::collections::HashMap<usize, f32>,
    _subs: Vec<Subscription>,
    /// The menu this one is a submenu of (Left returns to it).
    parent: Option<WeakEntity<OsMenu>>,
    /// Where keyboard focus was before the menu opened (root menu only); it
    /// goes back there when the menu closes, so shortcuts keep working.
    return_focus: Option<FocusHandle>,
    /// A context menu that doesn't fit flips round the pointer, not where it was opened (live feel/chrome.json
    /// "context_menus": its right edge 1 px left of the pointer, its bottom 4 px below it).
    flip: Option<Point<Pixels>>,
    /// Opened from a button, not by a right-click (whose menus the keyboard has no say in: [`OsMenu::pointer_only`]).
    from_button: bool,
    /// The button that opened it (new look only): with no room under or over it, the menu stands beside it.
    button: Option<Bounds<Pixels>>,
    /// Onshape's icon-less list menus (documents page, Bootstrap
    /// `list-no-icons`): 13 px text 17 px from the edge.
    plain: bool,
    /// The documents page's menus (live docs-page-gaps-1122): `plain` with 12 px `#666` text (`#333` hovered), a 1 px
    /// `#d7d7d7` border, radius 5.25, 1 px above and below, no shadow.
    documents: bool,
    /// Feature Studio snippet menus: 33 px rows, 14 px `#333` text 14 px in.
    snippets: bool,
    /// The list's tallest height, past it the rows scroll, and its gap under the field (`max_height`).
    max_height: Option<(f32, f32)>,
    /// Onshape's select lists (e.g. Variable type): this width, 26 px rows,
    /// 14 px `#666` text 10 px in; the hovered (else the checked) row is
    /// `#1651b0` with white text.
    select: Option<f32>,
    /// With `select`: a browser `<select>` list instead (the account pages,
    /// live preferences 62, assembly/182): 27 px rows, 14 px `#333` text,
    /// `#1967d2` highlight, 1 px `#767676` border, no shadow.
    native: bool,
    /// Onshape's drawing toolbar lists: 26 px rows, 18 px icons 4 px in,
    /// 13.33 px text 30 px in.
    toolbar: bool,
    /// Onshape's Bootstrap dropdowns (the "+" add-element menu): 14 px `#555`
    /// text 43 px in, 27 px rows, 20 px icons 20 px in, radius 5.25, `#d7d7d7`.
    dropdown: bool,
    /// The list of a button's choices (Measure's units, a legend's colours): 26 px rows 2 px apart with 14 px text, the
    /// chosen one ticked.
    choices: bool,
    /// A split tool's group: 32 px rows 1 px apart with 20 px icons, 14 px text and the tool's keys, at most 75 % of the
    /// window high (live ui/tb-912), then it scrolls.
    tools: bool,
    /// Rows' own right-click menus ([`OsMenu::right_click`]), by row, and the one that is open with its place.
    row_menus: std::collections::HashMap<usize, RowMenu>,
    row_menu: Option<(Point<Pixels>, Entity<OsMenu>)>,
    /// Per-menu metrics over the style's own (each live menu differs, e.g.
    /// the documents Create menu: 150 px, 29.5 px rows, text 48 px in).
    min_width: Option<f32>,
    row_height: Option<f32>,
    /// Space above and below a separator's line.
    sep_margin: f32,
    text_inset: Option<f32>,
    /// Item text size in px (default per style).
    text_px: Option<f32>,
    /// The camera and render options menu (live dom/menu-camera-render):
    /// 222 px rows of 22 px, 12 px `#555` text 27 px in, 16 px icons 6 px in.
    camera: bool,
    /// One-shot Esc handler: the first Esc runs it and the menu stays open
    /// (a sketch tool's menu: Esc exits the tool), the next one dismisses.
    on_escape: Option<EscapeHandler>,
    /// Run after Esc dismissed the menu (a drawing table cell's menu: live closes the Cell panel too).
    after_escape: Option<EscapeHandler>,
    /// Delete closes the menu and runs this (the feature list's menu: live deletes the selection, ms416-delete-key-two).
    on_delete: Option<EscapeHandler>,
    /// ↓ / ↑ close the menu and go to its page instead (live docs-page-gaps-1122: the documents list's selection moves).
    on_arrow: Option<ArrowHandler>,
    /// A page's dropdown (a panel's ⋯, the in-context carets): Escape leaves it open (live: the page keeps the
    /// keyboard, the key never reaches a Bootstrap dropdown).
    page: bool,
    /// Where the keyboard goes after an item's action, instead of back to where it was (a panel row's menu: live's
    /// click on the row lands on the page's body).
    action_focus: Option<FocusHandle>,
    /// A native `<select>`'s field while its list is open: Chrome draws it
    /// with a 2 px `#3e94ff` focus ring (live assembly/182, navigation/62).
    /// Drawn by the menu host, so it shows exactly while the list is open.
    ring: Option<Bounds<Pixels>>,
    /// Long labels cut with "…" on one line instead of wrapping.
    truncate: bool,
    /// The checked row is the active one, `#b2ddf6` whatever the pointer is on (live's sort menus, class `active`).
    active_checked: bool,
    /// Read by the ui-parity runner as Onshape's select (see `onshape_select`).
    onshape_select: bool,
    /// A submenu live's recorder doesn't read: its menu stays the list (`unread`).
    unread: bool,
    /// The pointer has moved over the menu since it opened (a row merely under the pointer when it opened hasn't
    /// opened its submenu in live yet: [`root_ui_state`]).
    moved: bool,
}

/// Classic's list of tools: its least and its greatest width, its corners, and how much further in the name of an added
/// feature starts.
const TOOLS_W: (f32, f32) = (180., 500.);
/// How much of the window's height a list of tools takes at most.
const TOOLS_H: f32 = 0.75;
const TOOLS_CORNER: f32 = 3.;
const INITIALS_ROOM: f32 = 5.;

/// Where a menu that has no room below the pointer stands from it, above.
const FLIP_AT: Point<Pixels> = Point { x: px(-1.), y: px(4.) };

/// How close to the pointer a menu's corner is when the pointer opened it.
const NEAR_POINTER: Pixels = px(16.);

/// The room beside a menu under which its submenus open to the left.
const SUBMENU_LEAST: Pixels = px(200.);

/// Classic's row in a list of tools: its name's line, 6 px above and below.
fn tool_row_height(window: &Window) -> f32 {
    let name = gpui_kit::TextStyle { font_size: noshape_ui::text_step(14.).into(), ..window.text_style() };
    let line = window.pixel_snap(name.line_height.to_pixels(name.font_size, window.rem_size()));
    f32::from(line) + 12.
}

/// An `OsMenu`'s one-shot Esc handler.
type EscapeHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type RowMenu = Rc<dyn Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu>;
type ArrowHandler = Rc<dyn Fn(isize, &mut Window, &mut App)>;

impl EventEmitter<DismissEvent> for OsMenu {}

impl Focusable for OsMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// Gives a key that closed a menu to what holds the keyboard now: its way through the window was set while the menu had it.
pub fn send_again(ks: &Keystroke, window: &mut Window, cx: &mut App) {
    let ks = ks.clone();
    window.defer(cx, move |w, cx| {
        w.dispatch_keystroke(ks, cx);
    });
    cx.stop_propagation();
}

impl OsMenu {
    pub fn build(window: &mut Window, cx: &mut App, f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self) -> Entity<Self> {
        bind_keys(cx);
        cx.new(|cx| {
            let mut menu = f(Self { items: Vec::new(), focus: cx.focus_handle(), hovered: None, hover_checked: false, bounds: Rc::new(Cell::new(Bounds::default())), row_tops: Default::default(), taller: Default::default(), _subs: Vec::new(), parent: None, return_focus: None, flip: None, from_button: false, button: None, picked_leave: false, plain: false, documents: false, snippets: false, max_height: None, select: None, native: false, toolbar: false, dropdown: false, choices: false, tools: false, row_menus: Default::default(), row_menu: None, min_width: None, row_height: None, sep_margin: 0., text_inset: None, text_px: None, camera: false, on_escape: None, after_escape: None, on_delete: None, on_arrow: None, page: false, action_focus: None, ring: None, truncate: false, active_checked: false, onshape_select: false, unread: false, moved: false, tips: Default::default(), keep_open: Default::default(), scroll: ScrollHandle::new(), revealed: false }, window, cx);
            if menu.tools {
                menu.row_height = Some(tool_row_height(window));
            }
            menu.taller = menu.wrapped_rows(window, cx);
            menu
        })
    }

    /// Select-list style, `width` wide (the field's width).
    pub fn select_list(mut self, width: f32) -> Self {
        self.select = Some(width);
        self
    }

    /// A browser `<select>` list, `width` wide (see `native`). Open it with
    /// [`open_anchored`] at the field's bottom-left; mark the current value
    /// `checked` (it is highlighted until the pointer moves over a row).
    pub fn native_select(mut self, width: f32) -> Self {
        self.select = Some(width);
        self.native = true;
        self
    }

    /// Ring `field` (window coordinates) while the list is open (a native
    /// `<select>`'s focus ring).
    pub fn focus_ring(mut self, field: Bounds<Pixels>) -> Self {
        self.ring = Some(field);
        self
    }

    /// A button's choices, the chosen one ticked (see `choices`).
    pub fn choice_list(mut self) -> Self {
        self.choices = true;
        self
    }

    /// The tools of a split tool's group (see `tools`).
    pub fn tool_list(mut self) -> Self {
        self.tools = true;
        self.min_width = Some(TOOLS_W.0);
        self
    }

    /// The last row's own right-click menu; this one stays open under it.
    pub fn right_click(mut self, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        self.row_menus.insert(self.items.len() - 1, Rc::new(f));
        self
    }

    fn open_row_menu(&mut self, ix: usize, pointer: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.row_menus.get(&ix).cloned() else { return };
        let menu = Self::build(window, cx, move |m, window, cx| f(m, window, cx));
        let me = cx.weak_entity();
        menu.update(cx, |m, _| {
            m.parent = Some(me);
            m.flip = Some(pointer + FLIP_AT);
        });
        self._subs.push(cx.subscribe(&menu, |_, _, _: &DismissEvent, cx| cx.emit(DismissEvent)));
        window.focus(&menu.focus_handle(cx), cx);
        self.row_menu = Some((pointer + MENU_AT_POINTER, menu));
        cx.notify();
    }

    /// Drawing toolbar dropdown style.
    pub fn toolbar_list(mut self) -> Self {
        self.toolbar = true;
        self
    }

    /// The camera and render options menu's style.
    pub fn camera(mut self) -> Self {
        self.camera = true;
        self
    }

    /// As a submenu, not read as the list (live cfg-submenu-1203: Configure suppression's inputs are a list the recorder
    /// doesn't find, so it reads the menu with Configure suppression highlighted).
    pub fn unread(mut self) -> Self {
        self.unread = true;
        self
    }

    /// The checked row drawn active (see `active_checked`).
    pub fn active_checked(mut self) -> Self {
        self.active_checked = true;
        self
    }

    /// An Onshape select's open list (a `select_list`): live's runner reads it as a "dropdown", its highlighted row the
    /// one drawn so (the current one until the pointer moves over a row; live vt469-type-select s13).
    pub fn onshape_select(mut self) -> Self {
        self.onshape_select = true;
        self
    }

    /// Bootstrap dropdown style ("+" menu).
    pub fn dropdown(mut self) -> Self {
        self.dropdown = true;
        self
    }

    /// This menu's minimum width instead of its style's.
    /// Long labels on one line, cut with "…" at the 250 px limit (live
    /// qa5/sm-111, the Sheet metal flat view's menu).
    pub fn truncate_labels(mut self) -> Self {
        self.truncate = true;
        self
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = Some(w);
        self
    }

    /// This menu's row height instead of its style's.
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = Some(h);
        self
    }

    /// A drawing's right-click menus (live drw-aligned-section-edit, dx 2442 (7)): 23.5 px rows, separators 3.3 px
    /// high in all.
    pub fn drawing_context(mut self) -> Self {
        self.row_height = Some(23.5);
        self.sep_margin = 1.15;
        self
    }

    /// Item text `px` high.
    pub fn text_px(mut self, px: f32) -> Self {
        self.text_px = Some(px);
        self
    }

    /// Where this menu's item text starts instead of its style's.
    pub fn text_inset(mut self, x: f32) -> Self {
        self.text_inset = Some(x);
        self
    }

    /// After an item's action the keyboard goes to `h` (see `action_focus`).
    pub fn focus_after_action(mut self, h: FocusHandle) -> Self {
        self.action_focus = Some(h);
        self
    }

    /// Run `f` on the first Esc instead of dismissing (see `on_escape`).
    pub fn on_first_escape(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_escape = Some(Rc::new(f));
        self
    }

    /// Where the menu sits when it doesn't fit and opens on the other side (a dropdown's list opened upward ends at its
    /// button's top, not over the button: live2 drw-note-panel-dropdowns, the font list closed by a second click).
    pub fn set_flip(&mut self, at: Point<Pixels>) {
        self.flip = Some(at);
    }

    /// Run `f` after an Esc dismissed the menu.
    /// See `on_arrow`: `f(1)` for ↓, `f(-1)` for ↑, after the menu closed.
    pub fn arrows_leave(mut self, f: impl Fn(isize, &mut Window, &mut App) + 'static) -> Self {
        self.on_arrow = Some(Rc::new(f));
        self
    }

    pub fn after_escape(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.after_escape = Some(Rc::new(f));
        self
    }

    /// See `on_delete`.
    pub fn on_delete_key(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_delete = Some(Rc::new(f));
        self
    }

    /// Feature Studio snippet menus (live document/71): 33 px rows, 14 px
    /// `#333` text 14 px in, no icons.
    pub fn snippet_list(mut self) -> Self {
        self.snippets = true;
        self
    }

    /// At most `h` px tall, then the rows scroll, `gap` px under the field (a drawing panel's Graebert list, live2
    /// hatch-list-1118: 341 px, 1 px). One that doesn't fit below opens above the field rather than over it.
    pub fn max_height(mut self, h: f32, gap: f32) -> Self {
        self.max_height = Some((h, gap));
        self
    }

    /// The gap under its field set by [`Self::max_height`].
    pub fn field_gap(&self) -> f32 {
        self.max_height.map_or(0., |(_, gap)| gap)
    }

    /// Icon-less list style (13 px text, 17 px inset), as on the documents page.
    /// A right-click menu's height (22 px rows, 1 px separators, its 1 px border), for placing it before it is drawn.
    pub fn context_height(&self) -> Pixels {
        px(self.content_height())
    }

    /// The row `y` below the menu's top edge (in its 1 px border) shows hovered, as a pointer resting there when it
    /// opens (live: a menu opened above the pointer has it on its last row).
    pub fn hover_at(&mut self, y: Pixels) {
        let mut top = self.pad() / 2.;
        for (ix, i) in self.items.iter().enumerate() {
            let h = self.height_of(ix);
            if !matches!(i, OsMenuItem::Separator) && f32::from(y) >= top && f32::from(y) < top + h {
                self.hovered = Some(ix);
                return;
            }
            top += h;
        }
    }

    /// Its rows' and separators' height inside the 1 px border (as [`OsMenu::hover_at`] lays them out).
    pub fn content_height(&self) -> f32 {
        self.pad() + (0..self.items.len()).map(|ix| self.height_of(ix)).sum::<f32>()
    }

    fn height_of(&self, ix: usize) -> f32 {
        let (row, sep) = self.heights();
        if matches!(self.items[ix], OsMenuItem::Separator) { sep } else { row + self.taller.get(&ix).copied().unwrap_or(0.) }
    }

    /// A right-click menu: none of the lists' and dropdowns' styles.
    fn plain_menu(&self) -> bool {
        !self.dropdown && !self.snippets && self.select.is_none() && !self.toolbar && !self.choices && !self.tools
    }

    /// Fixed labels too long for the menu's width go on in a second line (live `.context-menu-list`).
    fn wraps(&self) -> bool {
        self.plain_menu() && !self.camera && !self.truncate
    }

    fn wrapped_rows(&self, window: &Window, cx: &App) -> std::collections::HashMap<usize, f32> {
        if !self.wraps() || self.plain {
            return Default::default();
        }
        let framed = self.framed();
        let marked = self.items.iter().any(|i| matches!(i, OsMenuItem::Item { icon: Some(_), .. } | OsMenuItem::Item { checked: true, .. } | OsMenuItem::Submenu { icon: Some(_), .. }));
        let looks = &noshape_ui::t().menu;
        let (text_x, side, frame) = if framed {
            (noshape_ui::menu_columns(ICON, marked).1, noshape_ui::t().size.md.side, looks.inset)
        } else {
            (self.text_inset.unwrap_or(if marked { TEXT_X } else { 17. }), PLAIN_SIDE, noshape_ui::t().size.border)
        };
        let size = if framed { looks.text } else { self.text_px.unwrap_or(looks.text) };
        let (pad, line) = (f32::from(wrap_pad()), f32::from(wrap_line()));
        let room = noshape_ui::menu_widest() - px(frame + text_x + side + frame);
        let mut wrapper = cx.text_system().line_wrapper(window.text_style().font(), px(size));
        let row = self.heights().0;
        self.items.iter().enumerate().filter_map(|(ix, i)| {
            let OsMenuItem::Item { label, user: false, .. } = i else { return None };
            if label.contains('\t') {
                return None;
            }
            let shown = crate::i18n::tr(label);
            let more = wrapper.wrap_line(&[LineFragment::text(&shown)], room, IndentAdjustment::NoIndent).count();
            (more > 0 && !crate::i18n::names_an_entity(label)).then(|| (ix, (2. * pad + (more + 1) as f32 * line - row).max(0.)))
        }).collect()
    }

    /// Where the menu stands beside its button, and where on its other side, when `top..bottom` has no room for it under
    /// or over the button: it never covers what opened it.
    fn beside(&self, right: bool, top: Pixels, bottom: Pixels, window: &Window) -> Option<(Point<Pixels>, Point<Pixels>)> {
        let b = self.button?;
        let gap = noshape_ui::menu_gap(0.);
        let tall = px(self.content_height()).min(if self.tools { window.viewport_size().height * TOOLS_H } else { bottom - top });
        if b.bottom() + gap + tall <= bottom || b.top() - gap - tall >= top {
            return None;
        }
        let (left_of, right_of) = (b.left() - gap, b.right() + gap);
        let (x, other_x) = if right { (left_of, right_of) } else { (right_of, left_of) };
        Some((point(x, b.top()), point(other_x, bottom)))
    }

    /// How tall a row and a separator are.
    fn heights(&self) -> (f32, f32) {
        let row = if self.framed() { menu_row_h() } else { self.row_height.unwrap_or(menu_row_h()) };
        (row, noshape_ui::menu_line_height(self.sep_margin))
    }

    /// Its border above and below the rows, and the documents page's 1 px padding.
    fn pad(&self) -> f32 {
        if self.framed() { noshape_ui::menu_frame_ends() } else if self.documents { 4. } else { 2. }
    }

    /// Drawn as the theme's own popup, not as the system's list or a field's options.
    fn framed(&self) -> bool {
        noshape_ui::floating()
    }

    pub fn list_no_icons(mut self) -> Self {
        self.plain = true;
        self
    }

    /// The documents page's look (see `documents`).
    pub fn documents_list(mut self) -> Self {
        self.plain = true;
        self.documents = true;
        self.text_px = Some(12.);
        self
    }

    /// `f(self)` when `cond` (items only some targets have).
    pub fn when(self, cond: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if cond { f(self) } else { self }
    }

    /// A row whose pick leaves the menu open (a toggle: the account menu's View in dark mode beta, live
    /// docs-account-dark-mode).
    pub fn item_keep_open(mut self, item: impl Into<OsMenuItem>) -> Self {
        self.keep_open.insert(self.items.len());
        self.item(item)
    }

    /// Several rows can be picked one after another: each leaves the list, the menu stays open (the BOM's Add column,
    /// live hm1227-bom-mass s68–s70).
    pub fn picked_rows_leave(mut self) -> Self {
        self.picked_leave = true;
        self
    }

    pub fn item(mut self, item: impl Into<OsMenuItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// The last row's side tooltip: its text, then `extra` once it has shown a while (live's custom features menu:
    /// the name, then "Feature from current workspace").
    pub fn side_tip(mut self, text: impl Into<SharedString>, extra: impl Into<SharedString>) -> Self {
        if let Some(last) = self.items.len().checked_sub(1) {
            self.tips.insert(last, (text.into(), extra.into()));
        }
        self
    }

    /// A separator (never two in a row, never first).
    pub fn separator(mut self) -> Self {
        if self.items.last().is_some_and(|i| !matches!(i, OsMenuItem::Separator)) {
            self.items.push(OsMenuItem::Separator);
        }
        self
    }

    /// Where it was last drawn (tests).
    pub fn shown_bounds(&self) -> Bounds<Pixels> {
        self.bounds.get()
    }

    /// Its rows, "———" for a separator (UI tests compare a whole menu with live's).
    pub fn labels(&self) -> Vec<String> {
        self.items
            .iter()
            .map(|i| match i {
                OsMenuItem::Item { label, .. } | OsMenuItem::Submenu { label, .. } => label.to_string(),
                OsMenuItem::Separator => "———".to_string(),
            })
            .collect()
    }

    /// Whether the row labelled `label` can be clicked (UI tests).
    pub fn enabled(&self, label: &str) -> Option<bool> {
        self.items.iter().find_map(|i| match i {
            OsMenuItem::Item { label: l, .. } | OsMenuItem::Submenu { label: l, .. } if l.as_ref() == label => Some(i.clickable()),
            _ => None,
        })
    }

    /// The app icon of the row labelled `label` (UI tests).
    pub fn named_icon(&self, label: &str) -> Option<SharedString> {
        self.items.iter().find_map(|i| match i {
            OsMenuItem::Item { label: l, icon: Some(MenuIcon::Named(n)), .. } | OsMenuItem::Submenu { label: l, icon: Some(MenuIcon::Named(n)), .. } if l.as_ref() == label => Some(n.clone()),
            _ => None,
        })
    }

    pub fn submenu(self, label: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>, f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self) -> Self {
        self.submenu_with_icon(None, label, window, cx, f)
    }

    /// A submenu row with an app icon (the camera menu's ✓ rows: menu-check).
    pub fn submenu_with_icon(mut self, icon: Option<&str>, label: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>, f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self) -> Self {
        let menu = Self::build(window, cx, f);
        let me = cx.weak_entity();
        // The camera menu's submenus share its rows and insets (live
        // part-studio/54: check +14, text +29 from the border).
        let camera = self.camera;
        menu.update(cx, |m, _| {
            m.parent = Some(me);
            m.camera |= camera;
        });
        // A click in the submenu closes the whole menu.
        self._subs.push(cx.subscribe(&menu, |_, _, _: &DismissEvent, cx| cx.emit(DismissEvent)));
        let disabled = menu.read(cx).is_empty();
        self.items.push(OsMenuItem::Submenu { label: label.into(), icon: icon.map(|n| MenuIcon::Named(SharedString::from(n.to_string()))), menu, disabled });
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn open_submenu(&self) -> Option<&Entity<OsMenu>> {
        if let Some((_, menu)) = &self.row_menu {
            return Some(menu);
        }
        match self.hovered.and_then(|i| self.items.get(i)) {
            Some(OsMenuItem::Submenu { menu, disabled: false, .. }) => Some(menu),
            _ => None,
        }
    }

    /// Whether `pos` is over one of the menus this submenu opened from.
    fn parent_contains(&self, pos: Point<Pixels>, cx: &App) -> bool {
        let mut parent = self.parent.as_ref().and_then(|p| p.upgrade());
        while let Some(pm) = parent {
            let pm = pm.read(cx);
            if pm.bounds.get().contains(&pos) {
                return true;
            }
            parent = pm.parent.as_ref().and_then(|p| p.upgrade());
        }
        false
    }

    /// Whether `pos` is over this menu or its open submenus.
    pub fn contains(&self, pos: Point<Pixels>, cx: &App) -> bool {
        self.bounds.get().contains(&pos) || self.open_submenu().is_some_and(|m| m.read(cx).contains(pos, cx))
    }

    /// Close the menu (and its parents). Afterwards, unless something else
    /// took keyboard focus (a dialog the item opened, the clicked element),
    /// focus returns to where it was before the menu opened.
    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<FocusHandle> {
        let mut root_focus = self.focus.clone();
        let mut ret = self.return_focus.clone();
        let mut parent = self.parent.as_ref().and_then(|p| p.upgrade());
        while let Some(pm) = parent {
            let pm = pm.read(cx);
            root_focus = pm.focus.clone();
            ret = pm.return_focus.clone();
            parent = pm.parent.as_ref().and_then(|p| p.upgrade());
        }
        let own = self.focus.clone();
        cx.emit(DismissEvent);
        if let Some(ret) = ret.clone() {
            window.defer(cx, move |window, cx| {
                let stale = match window.focused(cx) {
                    None => true,
                    Some(f) => f == own || f == root_focus,
                };
                if stale {
                    window.focus(&ret, cx);
                }
            });
        }
        ret
    }

    fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(OsMenuItem::Item { disabled: false, handler, .. }) = self.items.get(ix) {
            let handler = handler.clone();
            let leaves = self.picked_leave && self.items.len() > 1;
            if leaves {
                self.items.remove(ix);
                self.hovered = None;
                self.taller = self.wrapped_rows(window, cx);
            }
            if leaves || self.keep_open.contains(&ix) {
                if let Some(h) = handler {
                    h(&ClickEvent::default(), window, cx);
                }
                cx.notify();
                return;
            }
            // Focus goes back first, so a prompt the item opens returns there too.
            let ret = self.dismiss(window, cx);
            if let Some(ret) = self.action_focus.clone().or(ret) {
                window.focus(&ret, cx);
            }
            if let Some(h) = handler {
                h(&ClickEvent::default(), window, cx);
            }
        }
    }

    /// A right-click's menu and the camera menu, with their submenus: only the pointer lights and picks a row (live
    /// hm1227-menukeys2, -menukeys-cam: an arrow key closes the menu and turns the view, Space closes it, Enter and Tab
    /// do nothing).
    fn pointer_only(&self, cx: &App) -> bool {
        match self.parent.as_ref().and_then(|p| p.upgrade()) {
            Some(parent) => parent.read(cx).pointer_only(cx),
            None => self.camera || !self.from_button && self.plain_menu() && !self.documents && !self.page,
        }
    }

    /// Whether the key is a shortcut that closes this menu and does its work (live hm1227-menubehind3: Shift+1 closes
    /// the graphics menu and turns to Front). A studio that draws the menu itself asks before its own bindings match.
    pub fn closed_by_key(&self, ks: &Keystroke) -> bool {
        let m = &ks.modifiers;
        !self.page && !self.tools && !self.choices && ks.key.chars().count() == 1 && !(m.control || m.alt || m.platform)
    }

    /// Close a menu the keyboard has no say in and hand the key to what had the keyboard before.
    fn passes_on(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.pointer_only(cx) {
            return false;
        }
        self.dismiss(window, cx);
        if let Ok(ks) = Keystroke::parse(key) {
            window.defer(cx, move |w, cx| {
                w.dispatch_keystroke(ks, cx);
            });
        }
        true
    }

    fn arrow(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.passes_on(if delta > 0 { "down" } else { "up" }, window, cx) {
            return;
        }
        let Some(f) = self.on_arrow.clone() else { return self.step(delta, cx) };
        self.dismiss(window, cx);
        f(delta, window, cx);
    }

    /// Runs the row called `label`, as a click on it does; false without one (the take player).
    pub fn choose(&mut self, label: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(ix) = self.labels().iter().position(|l| l == label).filter(|ix| self.items[*ix].clickable()) else { return false };
        self.activate(ix, window, cx);
        true
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.items.len() as isize;
        if n == 0 {
            return;
        }
        let mut i = self.hovered.map(|i| i as isize).unwrap_or(if delta > 0 { -1 } else { n });
        for _ in 0..n {
            i = (i + delta).rem_euclid(n);
            if self.items[i as usize].clickable() {
                self.hovered = Some(i as usize);
                if self.framed() || self.tools {
                    // (Classic's tools have a line of nothing above the first.)
                    self.scroll.scroll_to_item(i as usize + usize::from(!self.framed()));
                }
                cx.notify();
                return;
            }
        }
    }

    fn open_into_submenu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(m) = self.open_submenu().cloned() {
            m.update(cx, |m, cx| m.step(1, cx));
            window.focus(&m.focus_handle(cx), cx);
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.hovered.and_then(|i| self.items.get(i)) {
            Some(OsMenuItem::Submenu { .. }) => self.open_into_submenu(window, cx),
            Some(_) => {
                if let Some(i) = self.hovered {
                    self.activate(i, window, cx);
                }
            }
            None => {}
        }
    }
}

impl Render for OsMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dropdown = self.dropdown;
        let select = self.select;
        let native = self.native;
        let no_hover = self.hovered.is_none();
        let any_icon = self.items.iter().any(|i| matches!(i, OsMenuItem::Item { icon: Some(_), .. } | OsMenuItem::Submenu { icon: Some(_), .. }));
        // In dropdowns a ✓ takes the icon place too (documents Folders sort menu).
        let any_check = self.items.iter().any(|i| matches!(i, OsMenuItem::Item { checked: true, .. }));
        let snippets = self.snippets;
        let documents = self.documents && !self.framed();
        let max_height = self.max_height;
        let (content, pad, room) = (self.content_height(), self.pad(), f32::from(window.viewport_size().height) - 2. * noshape_ui::t().space.xs);
        let line = noshape_ui::t().size.border;
        let tools_h = f32::from(window.viewport_size().height) * TOOLS_H;
        let tallest = if self.tools { tools_h.min(room) } else { room };
        let sep_margin = self.sep_margin;
        let (row_h, icon_x, icon_sz, text_x, text_sz): (f32, f32, f32, f32, f32) = if snippets {
            (33., 4., 18., 14., 14.)
        } else if dropdown {
            (27., 20., 20., if any_icon || any_check { 43. } else { 20. }, 14.)
        } else if native {
            (27., 6., 18., 10., 14.)
        } else if self.camera {
            (menu_row_h(), 6., ICON, 27., 12.)
        } else if self.select.is_some() {
            // Selects with icons (assembly mate type) put the text after the icon.
            (26., 6., 18., if any_icon { 30. } else { 10. }, 14.)
        } else if self.choices {
            (26., 8., 12., if any_icon || any_check { 24. } else { 8. }, 14.)
        } else if self.tools {
            (32., 6., crate::ui::TOOL_ICON, 30., 14.)
        } else if self.toolbar {
            (26., 4., 18., 30., 13.33)
        } else if self.plain {
            (menu_row_h(), ICON_X, ICON, 17., 13.)
        } else {
            // Live: text 36 px in when an item has an icon, else 17 px.
            (menu_row_h(), ICON_X, ICON, if any_icon || any_check { TEXT_X } else { 17. }, noshape_ui::t().menu.text)
        };
        let framed = self.framed();
        let choices = self.choices && !framed;
        let tools = self.tools && !framed;
        let looks = &noshape_ui::t().menu;
        let side = noshape_ui::t().size.md.side;
        let (row_h, text_sz) = if framed { (looks.row, looks.text) } else { (self.row_height.unwrap_or(row_h), text_sz) };
        // The new look has the same columns in every menu.
        let (icon_x, text_x) = if framed { noshape_ui::menu_columns(icon_sz, any_icon || (any_check && select.is_none())) } else { (icon_x, text_x) };
        // A long native list opens scrolled just far enough to show its checked row, at the bottom (Chrome; live
        // tx199-font-pick "picked": Allerta Stencil to Open Sans, so the Text box under it is Bebas Neue's row).
        let native_rows = if native { self.items.len() } else { 0 };
        let native_scroll = self.scroll.clone();
        if native_rows > NATIVE_ROWS && !std::mem::replace(&mut self.revealed, true)
            && let Some(at) = self.items.iter().position(|i| matches!(i, OsMenuItem::Item { checked: true, .. }))
            && at >= NATIVE_ROWS
        {
            native_scroll.set_offset(point(px(0.), px(-((at + 1 - NATIVE_ROWS) as f32 * row_h))));
        }
        let (text_x, text_sz) = if framed { (text_x, text_sz) } else { (self.text_inset.unwrap_or(text_x), self.text_px.unwrap_or(text_sz)) };
        let plain_menu = self.plain_menu();
        let camera = self.camera;
        let truncate = self.truncate;
        let right = if framed { side } else if choices { 8. } else if tools { 6. } else if plain_menu { PLAIN_SIDE } else { 12. };
        let active_checked = self.active_checked;
        let window_w = window.viewport_size().width;
        let (choice_fill, choice_text, choice_corner) = (cx.theme().accent, cx.theme().accent_foreground, cx.theme().radius);
        let hover_bg = if choices || tools { choice_fill } else { crate::theme::rgba(looks.hover).into() };
        let bounds = self.bounds.clone();
        let menu_bounds = bounds.get();
        // Top of each row inside the menu (1 px border; context menus have
        // no padding, rows and separators run edge to edge).
        let row_tops: Vec<f32> = self
            .items
            .iter()
            .enumerate()
            .scan(if plain_menu && !documents { 1.0f32 } else { 2.0 }, |y, (ix, i)| {
                let top = *y;
                *y += if matches!(i, OsMenuItem::Separator) { noshape_ui::menu_line_height(if dropdown { 7. } else { sep_margin }) } else { row_h + self.taller.get(&ix).copied().unwrap_or(0.) };
                Some(top)
            })
            .collect();

        let row_top_painted = self.row_tops.clone();
        // A menu opened over the pointer highlights the row under it at once, as a browser's hover does without a
        // move (live ui-parity face-rclick-menu: the menu flipped up over the pointer, its row highlighted).
        let check_hover = !std::mem::replace(&mut self.hover_checked, true);
        let wraps = self.wraps();
        let me = cx.entity().downgrade();
        let rows: Vec<AnyElement> = self
            .items
            .iter()
            .enumerate()
            .map(|(ix, item)| {
                let hovered = self.hovered == Some(ix);
                let icon_el = |icon: &Option<MenuIcon>, cx: &App| -> Option<AnyElement> {
                    icon.as_ref().map(|i| match i {
                        MenuIcon::Named(n) => crate::assets::icon(n, icon_sz, cx).into_any_element(),
                        MenuIcon::Kit(k) => div().size(px(icon_sz)).flex().items_center().justify_center().child((**k).clone().with_size(noshape_ui::glyph_step(12.)).text_color(noshape_ui::role::text_primary())).into_any_element(),
                        MenuIcon::Swatch(c) => div().size(px(icon_sz)).flex().items_center().justify_center().child(div().flex_none().size(noshape_ui::glyph_step(17.)).rounded(noshape_ui::mark_corner(3.)).bg(*c)).into_any_element(),
                        MenuIcon::Initials(n) => div().size(px(icon_sz)).flex().items_center().justify_center().child(crate::ui::initials_icon(n)).into_any_element(),
                        MenuIcon::Glyph(g) => div().size(px(icon_sz)).flex().items_center().justify_center().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(g.clone()).into_any_element(),
                    })
                };
                // "Label\tbeta": the label and a blue badge (live drawing/447:
                // "Select for replication [beta]").
                let label_el = |label: &SharedString, user: bool| -> AnyElement {
                    if user {
                        return crate::ui::user_text(label.clone()).into_any_element();
                    }
                    match label.split_once('\t') {
                        Some((text, badge)) => h_flex()
                            .child(text.to_string())
                            .child(div().ml(noshape_ui::badge_gap(15.)).px(noshape_ui::spaced(6.)).h(noshape_ui::xs(20.)).flex().items_center().rounded(px(noshape_ui::t().radius.control)).bg(crate::theme::rgba(looks.badge)).text_color(noshape_ui::role::text_on_accent()).text_size(noshape_ui::text_step(12.)).map(noshape_ui::page_badge).child(badge.to_string()))
                            .into_any_element(),
                        None if truncate => div().min_w_0().truncate().child(label.clone()).into_any_element(),
                        None => label.clone().into_any_element(),
                    }
                };
                // Context menus (live `.context-menu-list`, at most 250 px):
                // a long label wraps, 18 px lines in a row 2 px padded (22,
                // 40 for two lines: "Add mate connector to instance origin…").
                let menu_label = match item {
                    OsMenuItem::Item { label, .. } | OsMenuItem::Submenu { label, .. } => label.split('\t').next().unwrap_or_default().to_string(),
                    OsMenuItem::Separator => String::new(),
                };
                let row = |id: usize| {
                    noshape_ui::menu_row_box(div().id(id), text_x, right)
                        .map(|d| crate::ui_script::mark(d, || format!("menu:{menu_label}")))
                        .debug_selector(|| format!("menu:{menu_label}"))
                        .when(wraps, |d| d.min_h(px(row_h)).py(wrap_pad()).line_height(wrap_line()))
                        .when(!wraps, |d| d.h(px(row_h)).whitespace_nowrap())
                        .when(choices || tools, |d| d.rounded(choice_corner))
                        .text_size(px(text_sz))
                        .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                            if *h && this.hovered != Some(ix) {
                                this.hovered = Some(ix);
                                cx.notify();
                            }
                        }))
                        .when(check_hover, |d| {
                            let me = me.clone();
                            d.child(
                                canvas(
                                    // (Only where the row shows: a scrolled list's rows below its fold aren't under the
                                    // pointer, live drw-note-panel-dropdowns s34: none lit over Insert drawing property.)
                                    move |bounds, window, cx| {
                                        if bounds.intersect(&window.content_mask().bounds).contains(&window.mouse_position()) {
                                            let me = me.clone();
                                            cx.defer(move |cx| {
                                                let _ = me.update(cx, |m, cx| {
                                                    if m.hovered.is_none() {
                                                        m.hovered = Some(ix);
                                                        cx.notify();
                                                    }
                                                });
                                            });
                                        }
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .size_full(),
                            )
                        })
                };
                match item {
                    // Bootstrap dropdown dividers have 7 px margins.
                    OsMenuItem::Separator => noshape_ui::menu_line(if sep_margin > 0. { sep_margin } else if dropdown { 7. } else { 0. }).into_any_element(),
                    OsMenuItem::Item { label, icon, checked, disabled, keys, user, note, badge, .. } => self
                        .tips
                        .get(&ix)
                        .cloned()
                        .map_or_else(|| row(ix), |(text, extra)| crate::ui::with_side_tooltip_expanded(row(ix), text, extra))
                        .text_color(if *disabled { noshape_ui::role::text_faint() } else if documents { if hovered { noshape_ui::role::text_primary() } else { noshape_ui::role::text_secondary() } } else if snippets { noshape_ui::role::text_primary() } else if dropdown || camera { crate::theme::rgba(looks.dropdown_text) } else if select.is_some() && !native { crate::theme::rgba(looks.select_text) } else { noshape_ui::role::text_primary() })
                        .when(choices && !*disabled, |d| d.text_color(cx.theme().foreground))
                        .when(tools, |d| d.flex_none().text_color(crate::theme::rgba(noshape_ui::t().text.primary)))
                        // (An added feature's icon had a wider place of its own.)
                        .when(tools && matches!(icon, Some(MenuIcon::Initials(_))), |d| d.pl(px(text_x + INITIALS_ROOM)))
                        .when(self.row_menus.contains_key(&ix), |d| {
                            d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.open_row_menu(ix, e.position, window, cx);
                            }))
                        })
                        .when(hovered && !*disabled && select.is_none(), |d| d.bg(hover_bg).when(choices, |d| d.text_color(choice_text)))
                        .when(active_checked && *checked, |d| d.bg(crate::theme::rgba(looks.checked)))
                        // Chrome's native list: #1967d2 / white; in dark #99c8ff / black (live dk-pref-select-open).
                        .when(select.is_some() && (hovered || (no_hover && *checked)), |d| {
                            let on = if native { &looks.native } else { &looks.select };
                            d.bg(crate::theme::rgba(on.fill)).text_color(crate::theme::rgba(on.text))
                        })
                        .when_some(icon_el(icon, cx), |d, i| d.child(noshape_ui::menu_row_icon(i, icon_sz, icon_x, row_h)))
                        .when(*checked && icon.is_none() && select.is_none(), |d| {
                            let tick = if choices { Icon::new(IconName::Check).xsmall().into_any_element() } else { crate::assets::icon("menu-check", 16., cx).into_any_element() };
                            d.child(noshape_ui::menu_row_icon(tick, icon_sz, icon_x, row_h))
                        })
                        // Live: a label around a name ("Create Drawing of „…“…")
                        // stays on one line, cut with "…"; fixed labels wrap.
                        .child(div().debug_selector(|| format!("name:{menu_label}")).when(tools, |d| d.mr(px(noshape_ui::t().space.xs))).when(wraps || truncate, |d| d.flex_1().min_w_0()).when(wraps && (*user || crate::i18n::names_an_entity(label)), |d| d.truncate()).child(label_el(label, *user)))
                        .when_some(note.clone(), |d, n| d.child(div().ml(noshape_ui::spaced(6.)).italic().text_color(crate::theme::rgba(looks.note)).child(crate::ui::user_text(n))))
                        .when_some(badge.clone(), |d, (b, c)| d.child(div().ml(noshape_ui::badge_gap(4.)).px(noshape_ui::spaced(3.)).h(noshape_ui::text_line(16.)).flex().items_center().rounded(px(noshape_ui::t().radius.small)).bg(c).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_on_accent()).map(noshape_ui::badge).child(b)))
                        .when(!keys.is_empty(), |d| {
                            d.child(div().flex_1().min_w(px(if tools { noshape_ui::t().space.xs } else { 16. }))).child(if tools { noshape_ui::shortcut(&keys.join("+")) } else { noshape_ui::menu_keys(keys) })
                        })
                        .when(!*disabled, |d| {
                            d.cursor_pointer().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.activate(ix, window, cx)))
                        })
                        .into_any_element(),
                    OsMenuItem::Submenu { label, icon, menu, disabled } => row(ix)
                        .text_color(if *disabled { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() })
                        .when(hovered && !*disabled, |d| d.bg(hover_bg))
                        // Only the hover opens the submenu; a click on the row keeps the menu and changes nothing, neither
                        // opening a closed submenu nor closing an open one (DECISIONS 8d39eb5ee9; live2 pixel diffs of
                        // ev1212-fl-menu-dynamic-suppression-escape and ev1212-fl-folder-expand-then-collapse).
                        .when(!*disabled, |d| d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(|_, _, cx| cx.stop_propagation()))
                        .when_some(icon_el(icon, cx), |d, i| d.child(noshape_ui::menu_row_icon(i, icon_sz, icon_x, row_h)))
                        .child(div().debug_selector(|| format!("name:{menu_label}")).flex_1().when(wraps || truncate, |d| d.min_w_0()).child(label_el(label, false)))
                        .child({
                            let tops = self.row_tops.clone();
                            canvas(move |b, _, _| { tops.borrow_mut().insert(ix, b.top()); }, |_, _, _, _| {}).absolute().top_0().left_0().size_full()
                        })
                        // The small ▸ at the right (live: a 5 px `#666` triangle 9 px
                        // from the border).
                        .pr(px(if framed { side } else { 6. }))
                        .child(div().ml(noshape_ui::spaced(16.)).child(crate::ui::glyph("ui-caret-right", 10., crate::theme::rgba(looks.arrow))))
                        .when(hovered && !*disabled, |d| {
                            // Opens beside the row: its top-left at the menu's right edge,
                            // level with the row (window coordinates from the last paint).
                            // Near the window's right edge it opens to the left (live camera menu).
                            // Live: the submenu's border lies on the parent's.
                            let y = row_top_painted.borrow().get(&ix).copied().unwrap_or(menu_bounds.top() + px(row_tops[ix])) - noshape_ui::hairline();
                            let (at, anchor) = if menu_bounds.right() + SUBMENU_LEAST > window_w {
                                (point(menu_bounds.left() + noshape_ui::hairline(), y), Anchor::TopRight)
                            } else {
                                (point(menu_bounds.right() - noshape_ui::hairline(), y), Anchor::TopLeft)
                            };
                            d.child(deferred(anchored().anchor(anchor).position(at).snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(div().occlude().child(menu.clone()))).with_priority(POPUP_PRIORITY + 1))
                        })
                        .into_any_element(),
                }
            })
            .collect();
        v_flex()
            .id("os-menu")
            .key_context("OsMenu")
            .track_focus(&self.focus)
            .occlude()
            .on_action(cx.listener(|this, _: &MenuDown, window, cx| this.arrow(1, window, cx)))
            .on_action(cx.listener(|this, _: &MenuUp, window, cx| this.arrow(-1, window, cx)))
            .on_action(cx.listener(|this, _: &MenuRight, window, cx| {
                if !this.passes_on("right", window, cx) {
                    this.open_into_submenu(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MenuConfirm, window, cx| {
                if !this.pointer_only(cx) {
                    this.confirm(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MenuTab, _, cx| {
                if !this.pointer_only(cx) {
                    cx.propagate();
                }
            }))
            // A key of its own: a menu drawn inside a studio would lose Space to the studio's Clear selection.
            .on_action(cx.listener(|this, _: &MenuSpace, window, cx| {
                if this.pointer_only(cx) {
                    this.dismiss(window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                // A shortcut key closes the menu and does its work where the keyboard was (live msa436-two-instance-rows:
                // `[` on an instance row's menu opens Measure). A split tool's list and a button's choices stay open.
                if this.closed_by_key(&ev.keystroke) {
                    this.dismiss(window, cx);
                    send_again(&ev.keystroke, window, cx);
                    return;
                }
                let Some(f) = this.on_delete.clone().filter(|_| matches!(ev.keystroke.key.as_str(), "delete" | "backspace")) else { return };
                this.dismiss(window, cx);
                f(window, cx);
                cx.stop_propagation();
            }))
            // Esc closes the menu, like Onshape; Left leaves a submenu.
            .on_action(cx.listener(|this, _: &MenuDismiss, window, cx| match this.on_escape.take() {
                Some(f) => f(window, cx),
                None if this.page => {}
                None => {
                    this.dismiss(window, cx);
                    if let Some(f) = this.after_escape.take() {
                        f(window, cx);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &MenuLeft, window, cx| {
                if this.passes_on("left", window, cx) {
                    return;
                }
                if let Some(parent) = this.parent.as_ref().and_then(|p| p.upgrade()) {
                    this.hovered = None;
                    window.focus(&parent.focus_handle(cx), cx);
                    cx.notify();
                }
            }))
            .on_mouse_down_out(cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                // A submenu stays open for a click on its parent's rows (live asm-menu-edit-dynamic-suppression).
                if !this.contains(e.position, cx) && !this.parent_contains(e.position, cx) {
                    window.press_only_drawn();
                    this.dismiss(window, cx);
                    let pressed = Some((window.window_handle().window_id(), e.position));
                    // Ctrl+click is Onshape's context-menu gesture: beside an open context menu it opens the menu there
                    // (live sketch-used-ctrl-multiselect s81-s84: the rows change, the next Ctrl+click lands on a row).
                    if plain_menu && !camera && crate::viewport::is_ctrl_click(e) {
                        cx.set_global(CtrlPressClosedMenu(pressed));
                        return;
                    }
                    cx.set_global(PressClosedMenu(pressed));
                }
            }))
            // A right click on an open right-click menu only closes it; its left edge, where it opened, is beside it (live
            // hm1227-rowmenu-asm s120, -rowmenu-asmtwo s19 and s55).
            .on_mouse_down(MouseButton::Right, cx.listener(|this, e: &MouseDownEvent, window, cx| {
                if !this.pointer_only(cx) {
                    return;
                }
                cx.stop_propagation();
                let beside = f32::from(e.position.x - this.bounds.get().left()) < 1.;
                this.dismiss(window, cx);
                if beside {
                    hand_on(e, window, cx);
                }
            }))
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, _| this.moved = true))
            .on_hover(cx.listener(|this, h: &bool, _, cx| {
                // Leaving the menu clears the row highlight unless a submenu is open.
                if !*h && this.open_submenu().is_none() && this.hovered.take().is_some() {
                    cx.notify();
                }
            }))
            .when(!plain_menu && !tools, |d| d.p(noshape_ui::spaced(1.)))
            .when(plain_menu, |d| d.min_w(noshape_ui::text_width(120.)))
            .when(plain_menu && !camera, |d| d.max_w(noshape_ui::menu_widest()))
            .when(camera && self.parent.is_none(), |d| if noshape_ui::floating() { d.min_w(noshape_ui::text_width(224.)) } else { d.w(noshape_ui::text_width(224.)) })
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            // Live (part-studio/53): the camera menu's border is #d7d7d7 like
            // a dropdown's; right-click menus use #ccc.
            // Static: dark mode keeps the light outline (live dk-924: #ccc).
            .border_color(match (tools, dropdown || camera || documents) {
                (true, true) => noshape_ui::role::border_subtle(),
                (true, false) => noshape_ui::role::border_field(),
                (false, true) => noshape_ui::role::menu_list_edge(),
                (false, false) => noshape_ui::role::menu_edge(),
            })
            .rounded(noshape_ui::corner(if dropdown || documents { 5.25 } else { 4. }))
            .when(dropdown, |d| d.py(noshape_ui::spaced(4.)).min_w(px(looks.dropdown_width)))
            .when_some(self.min_width, |d, w| d.min_w(px(w)))
            // At least the field's width, wider for a longer option (Chrome's
            // lists; live ui-sm4-5f: "Butt joint - Direction 1" past its cell).
            .when_some(select, |d, w| if truncate { d.w(px(w)) } else { d.min_w(px(w)) }.rounded_none().p_0())
            // 0 5px 10px rgba(0,0,0,.2).
            .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
            .when(documents, |d| d.shadow(Vec::new()).py(noshape_ui::spaced(1.)))
            .when(native, |d| d.shadow(Vec::new()).py(noshape_ui::spaced(1.)).border_color(noshape_ui::role::menu_native_edge()))
            .when(choices, |d| d.border_0().joined().popover_style(cx).map(noshape_ui::choice_room).min_w(noshape_ui::text_width(128.)))
            .when(tools, |d| d.bg(cx.theme().popover).rounded(px(TOOLS_CORNER)))
            .when(framed, noshape_ui::menu_frame)
            .text_color(if choices || tools { cx.theme().popover_foreground } else { noshape_ui::role::text_primary().into() })
            // Live (fs-compact-snippet-menu): the compact toolbar's snippet list is a 675 px box that scrolls.
            .map(|d| match (snippets, max_height) {
                (true, _) => d.child(div().id("snippet-scroll").max_h(noshape_ui::text_line(671.)).overflow_y_scroll().children(rows)),
                // The list's whole height is `h`: its border, and a dropdown's 4 px padding above and below too.
                (false, Some((h, _))) => d.child(div().id("menu-scroll").max_h(px(h - if dropdown { 10. } else { 2. })).overflow_y_scroll().children(rows)),
                _ if native_rows > NATIVE_ROWS => d.child(div().id("menu-scroll").max_h(px(NATIVE_ROWS as f32 * row_h)).overflow_y_scroll().track_scroll(&native_scroll).children(rows)),
                _ if tools => {
                    let long = rows.len() as f32 * (row_h + line) + line > tools_h;
                    let end = || div().flex_none();
                    d.child(
                        v_flex()
                            .id("menu-scroll")
                            .joined()
                            .gap_y(px(line))
                            .px(px(line))
                            .max_w(px(TOOLS_W.1))
                            .max_h(px(tools_h))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .when(long, |d| d.pr(px(line * 2. + menu::NATIVE_SCROLLBAR_WIDTH)))
                            .child(end())
                            .children(rows)
                            .child(end()),
                    )
                    .map(|d| if noshape_ui::floating() { d.vertical_scrollbar(&self.scroll) } else { d.when(long, |d| d.child(menu::native_scrollbar(&self.scroll, cx))) })
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<menu::NativeThumbDrag>, window, cx| {
                        menu::native_scrollbar_drag(&this.scroll, e.event.position.y);
                        window.refresh();
                        cx.notify();
                    }))
                }
                // One taller than the window scrolls, a tool's list at Classic's height.
                _ if framed && content > tallest => {
                    d.child(div().id("menu-scroll").max_h(px(tallest - pad)).overflow_y_scroll().track_scroll(&self.scroll).children(rows)).vertical_scrollbar(&self.scroll)
                }
                _ => d.children(rows),
            })
            .child(canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .when_some(self.row_menu.clone(), |d, (at, menu)| {
                let flip = menu.read(cx).flip.unwrap_or(at);
                let placed = anchored().position(at).switch_anchor_or_snap().edge_room(noshape_ui::window_room()).flip_point(flip);
                d.child(deferred(placed.child(div().occlude().child(menu))).with_priority(POPUP_PRIORITY + 1))
            })
            // A `<select>`'s list closes when the wheel turns outside it (Chrome; the page scrolls on, and the list
            // stayed behind over another field: PREFS-SELECT-LIST-DETACH). Inside, a long list scrolls.
            .when(native, |d| {
                let (me, inside) = (cx.entity().downgrade(), self.bounds.clone());
                d.child(
                    canvas(
                        |_, _, _| {},
                        move |_, _, window, _| {
                            let (me, inside) = (me.clone(), inside.clone());
                            window.on_mouse_event(move |e: &ScrollWheelEvent, phase, window, cx| {
                                if phase == DispatchPhase::Bubble && !inside.get().contains(&e.position) {
                                    me.update(cx, |this, cx| {
                                        this.dismiss(window, cx);
                                    })
                                    .ok();
                                }
                            });
                        },
                    )
                    .absolute()
                    .size_0(),
                )
            })
    }
}

/// The open right-click menu and the window it belongs to (see
/// [`render_host`]); one menu is open at a time, app-wide.
#[derive(Default)]
struct OsMenuHost(Option<OpenMenu>);

/// An open menu: its window, position and anchor corner, and the dismiss
/// subscription.
type OpenMenu = (WindowId, Point<Pixels>, Anchor, Entity<OsMenu>, Subscription);

impl Global for OsMenuHost {}

/// Show `menu` at `position` (window coordinates) until it is dismissed.
pub fn open(position: Point<Pixels>, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    // (Opened at the pointer: a right-click's menu, at + (0, 2) in the graphics, + (10, 12) on list rows.)
    let pointer = window.mouse_position();
    let position = if position == pointer { at_pointer(position) } else { position };
    let d = position - pointer;
    let flip = (d.x.abs() <= NEAR_POINTER && d.y.abs() <= NEAR_POINTER).then(|| pointer + FLIP_AT);
    menu.update(cx, |m, _| m.flip = flip);
    open_anchored(position, Anchor::TopLeft, menu.clone(), window, cx);
    menu.update(cx, |m, _| m.from_button = flip.is_none());
}

/// Show `menu` with its `anchor` corner at `position` (a dropdown under a
/// button uses `TopRight` at the button's bottom-right corner). Opened by a click on a button, it stands by that button
/// in the new look, wherever the caller puts it.
pub fn open_anchored(position: Point<Pixels>, anchor: Anchor, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    let button = window.click_bounds().filter(|b| b.size.height <= px(BUTTON_H));
    place(position, anchor, button, menu, window, cx);
}

/// The menu of a sign at the end of a row, under the pointer and to its left (live vs-table-menu).
pub fn open_under_pointer(at: Point<Pixels>, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    open_anchored(at + point(px(UNDER), px(UNDER)), Anchor::TopRight, menu, window, cx);
}

/// The menu of an arrow at a panel's foot, over the pointer and to its left.
pub fn open_over_pointer(at: Point<Pixels>, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    open_anchored(at + point(px(OVER.0), px(OVER.1)), Anchor::BottomRight, menu, window, cx);
}

/// How far from the pointer the two open, across and down.
const UNDER: f32 = 12.;
const OVER: (f32, f32) = (13., -18.);

/// The tallest thing a click opens a menu beside; anything taller is a pane, whose menu opens at the pointer.
const BUTTON_H: f32 = 80.;

fn place(mut position: Point<Pixels>, anchor: Anchor, button: Option<Bounds<Pixels>>, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    if let Some(b) = button.filter(|_| noshape_ui::floating()) {
        let gap = noshape_ui::menu_gap(0.);
        let right = matches!(anchor, Anchor::TopRight | Anchor::BottomRight);
        let (x, other_x) = if right { (b.right(), b.left()) } else { (b.left(), b.right()) };
        let (under, over) = (b.bottom() + gap, b.top() - gap);
        let (y, other_y) = if matches!(anchor, Anchor::BottomLeft | Anchor::BottomRight) { (over, under) } else { (under, over) };
        position = point(x, y);
        menu.update(cx, |m, _| {
            m.set_flip(point(other_x, other_y));
            m.button = Some(b);
        });
    }
    let sub = cx.subscribe(&menu, |_, _: &DismissEvent, cx| {
        cx.default_global::<OsMenuHost>().0 = None;
        noshape_ui::menu_gone(cx);
        gpui_kit::base::GlobalState::set_menu_holds_keyboard(cx, None);
        cx.refresh_windows();
    });
    noshape_ui::menu_opened_by(button, window, cx);
    // The canvas's own cursor (the selection count) gives way to the arrow (CURSOR-COUNT-UNDER-MENU).
    crate::cursor::reset(window, cx);
    let prev = window.focused(cx);
    menu.update(cx, |m, _| (m.return_focus, m.from_button) = (prev, true));
    let id = window.window_handle().window_id();
    gpui_kit::base::GlobalState::set_menu_holds_keyboard(cx, Some(id));
    window.focus(&menu.focus_handle(cx), cx);
    let prev = cx.default_global::<OsMenuHost>().0.replace((id, position, anchor, menu, sub));
    if prev.is_some_and(|p| p.0 != id) {
        // A menu still open in another window goes away.
        cx.refresh_windows();
    }
    window.refresh();
}

/// Opens `menu` under the button `b`, in line with its left edge (`right`: its right edge), or above it where there is no
/// room: 4 px from it either way. Classic keeps `own` px under it and flips as it did.
pub fn open_under(b: Bounds<Pixels>, own: f32, right: bool, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    let anchor = if right { Anchor::TopRight } else { Anchor::TopLeft };
    let at = point(if right { b.right() } else { b.left() }, b.bottom() + px(own));
    place(at, anchor, Some(whole(b, window)), menu, window, cx);
}

/// Opens `menu` above the button `b`, 4 px from it; Classic puts its bottom at `own`.
pub fn open_over(b: Bounds<Pixels>, own: Pixels, right: bool, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    let anchor = if right { Anchor::BottomRight } else { Anchor::BottomLeft };
    place(point(if right { b.right() } else { b.left() }, own), anchor, Some(whole(b, window)), menu, window, cx);
}

/// [`open_anchored`] by the arrow of a split button drawn at `whole`: in line with the button's name in the new look.
pub fn open_by_split(position: Point<Pixels>, anchor: Anchor, whole: &Cell<Bounds<Pixels>>, menu: Entity<OsMenu>, window: &mut Window, cx: &mut App) {
    place(position, anchor, Some(whole.get()), menu, window, cx);
}

/// Notes in `whole` where the split button it is a child of was drawn (for [`open_by_split`]).
pub fn split_place(whole: &Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement + use<> {
    let whole = whole.clone();
    canvas(move |b, _, _| whole.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
}

/// The clicked button where `b` was measured inside its line.
fn whole(b: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
    let lines = noshape_ui::menu_gap(0.);
    window.click_bounds().filter(|c| c.contains(&b.origin) && c.size.width - b.size.width <= lines && c.size.height - b.size.height <= lines).unwrap_or(b)
}

/// `menu` is the open menu (a dropdown button shows its pressed state).
pub fn is_open_menu(menu: &WeakEntity<OsMenu>, cx: &App) -> bool {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).is_some_and(|(_, _, _, m, _)| m.downgrade() == *menu)
}

/// The open menu.
pub fn open_menu(cx: &App) -> Option<Entity<OsMenu>> {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).map(|(_, _, _, m, _)| m.clone())
}

/// The open menu's bounds as last drawn (window coordinates).
pub fn open_bounds(cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).map(|(_, _, _, m, _)| m.read(cx).bounds.get())
}

/// Where the open menu was opened (window coordinates).
pub fn open_position(cx: &App) -> Option<Point<Pixels>> {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).map(|(_, p, _, _, _)| *p)
}

/// The open menu's rows (see [`OsMenu::labels`]).
pub fn open_labels(cx: &App) -> Vec<String> {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).map(|(_, _, _, m, _)| m.read(cx).labels()).unwrap_or_default()
}

/// The open menu as the interaction parity suite records it (`state.list`):
/// its rows (separators left out), the hovered one and the disabled ones.
pub fn ui_state(cx: &App) -> Option<serde_json::Value> {
    let (_, _, _, menu, _) = cx.try_global::<OsMenuHost>()?.0.as_ref()?;
    menu_state(menu, cx)
}

/// [`ui_state`] of a menu held elsewhere (the graphics area's context menu).
pub fn menu_state(menu: &Entity<OsMenu>, cx: &App) -> Option<serde_json::Value> {
    state_of(menu, false, true, cx)
}

/// [`ui_state`] of a drawing's context menu: its open submenu only once the pointer has moved over the menu (live2
/// drw-datum-target-hide-dim: a hovered row's submenu; drw-section-edit-depth-direction: the menu that just opened under
/// the pointer, its row highlighted, its submenu not open yet).
pub fn root_ui_state(cx: &App) -> Option<serde_json::Value> {
    let (_, _, _, menu, _) = cx.try_global::<OsMenuHost>()?.0.as_ref()?;
    state_of(menu, false, menu.read(cx).moved, cx)
}

/// `in_camera`: a submenu of the view cube's menu (live's recorder: "camera-submenu", with each row's check); `deepest`:
/// an open submenu is read too, as the menu's `submenu`.
fn state_of(menu: &Entity<OsMenu>, in_camera: bool, deepest: bool, cx: &App) -> Option<serde_json::Value> {
    let mut state = menu_rows_state(menu, in_camera, cx)?;
    let m = menu.read(cx);
    // The deepest open submenu as `submenu`, beside the menu it hangs from with its row lit (live2 12-14 probe: a
    // hover on Dynamic suppression or Expand opens the submenu and keeps the menu, in a Part Studio and an Assembly). Live's
    // recorders up to 11-28 read the submenu as the list, later ones the menu: the runner takes the one the take read
    // (DECISIONS e67545864e). Not a page dropdown's (in-context-follow-position: Follow position ▸ open, the list its
    // menu).
    if let Some(sub) = m.open_submenu().filter(|s| !m.page && deepest && !s.read(cx).unread) {
        let mut inner = state_of(sub, in_camera || m.camera, true, cx);
        let deeper = inner.as_mut().and_then(|i| i.as_object_mut()?.remove("submenu"));
        state["submenu"] = deeper.or(inner).unwrap_or(serde_json::Value::Null);
    }
    Some(state)
}

/// [`state_of`] of the menu itself: its rows (separators left out), the hovered one and the disabled ones.
fn menu_rows_state(menu: &Entity<OsMenu>, in_camera: bool, cx: &App) -> Option<serde_json::Value> {
    let m = menu.read(cx);
    // (Live's are the browser's selects, which its recorder doesn't read.)
    if m.choices {
        return None;
    }
    // (A tool's list neither, only a row's own menu over it.)
    if m.tools {
        return m.row_menu.as_ref().and_then(|(_, menu)| menu_rows_state(menu, in_camera, cx));
    }
    let mut rows = Vec::new();
    let (mut highlighted, mut disabled, mut flags, mut checks) = (None, Vec::new(), Vec::new(), Vec::new());
    // A row's badge apart from its name (live2's recorder: a row's first line is its name, `badges` the rest).
    let mut badges: Vec<Option<String>> = Vec::new();
    for (ix, item) in m.items.iter().enumerate() {
        let (label, off, on) = match item {
            OsMenuItem::Item { label, disabled, checked, badge, .. } => {
                badges.push(badge.as_ref().map(|(b, _)| b.to_string()));
                (label.split('\t').next().unwrap_or_default().to_string(), *disabled, *checked)
            }
            OsMenuItem::Submenu { label, disabled, .. } => {
                badges.push(None);
                (label.split('\t').next().unwrap_or_default().to_string(), *disabled, false)
            }
            OsMenuItem::Separator => continue,
        };
        checks.push(on);
        if m.hovered == Some(ix) {
            highlighted = Some(rows.len());
        }
        if off {
            disabled.push(rows.len());
        }
        flags.push(off);
        rows.push(label);
    }
    // Live's recorder names the view cube's menu apart, its disabled rows one flag per row (ui-parity camera-menu-*).
    if in_camera {
        return Some(serde_json::json!({ "kind": "camera-submenu", "rows": rows, "checked": checks, "highlighted": highlighted, "disabled": flags }));
    }
    if m.camera {
        return Some(serde_json::json!({ "kind": "camera-menu", "rows": rows, "highlighted": highlighted, "disabled": flags }));
    }
    // A page dropdown's highlighted row is its chosen one, not the hovered one (live in-context-context-none:
    // "Context 1"; in-context-follow-position: none with Follow position hovered).
    if m.page || m.active_checked {
        highlighted = checks.iter().position(|c| *c);
    }
    if m.onshape_select {
        let highlighted = highlighted.or_else(|| checks.iter().position(|c| *c));
        return Some(serde_json::json!({ "kind": "dropdown", "rows": rows, "highlighted": highlighted, "disabled": disabled }));
    }
    let mut state = serde_json::json!({ "kind": "context-menu", "rows": rows, "highlighted": highlighted, "disabled": disabled });
    if badges.iter().any(Option::is_some) {
        state["badges"] = serde_json::json!(badges);
    }
    Some(state)
}

/// Make `menu` a page's dropdown (see `OsMenu::page`), before it opens.
pub fn mark_page_dropdown(menu: &Entity<OsMenu>, cx: &mut App) {
    menu.update(cx, |m, _| m.page = true);
}

/// The window and the place of the press outside the open menu that last closed it.
#[derive(Default)]
struct PressClosedMenu(Option<(WindowId, Point<Pixels>)>);

impl Global for PressClosedMenu {}

/// The click `e` only closed an open menu (its press closed it, at the same place): an element's click handler then
/// does nothing (live: a click beside an open context menu only closes it).
pub fn click_closed_menu(e: &ClickEvent, window: &Window, cx: &mut App) -> bool {
    let ClickEvent::Mouse(m) = e else { return false };
    cx.default_global::<PressClosedMenu>().0.take() == Some((window.window_handle().window_id(), m.down.position))
}

/// Whether a press at `position` just closed an open menu (beside it): the graphics then take nothing from it (live2
/// submenu-diag-1119: a click where a closed submenu was only closes the context menu, selection 0).
pub fn press_closed_menu(position: Point<Pixels>, window: &Window, cx: &mut App) -> bool {
    let closed = cx.default_global::<PressClosedMenu>();
    if closed.0 == Some((window.window_handle().window_id(), position)) {
        closed.0 = None;
        return true;
    }
    false
}

/// Where a Ctrl press beside the open context menu last closed it (elements open their menu there; the model's
/// graphics take nothing from it).
#[derive(Default)]
struct CtrlPressClosedMenu(Option<(WindowId, Point<Pixels>)>);

impl Global for CtrlPressClosedMenu {}

/// Whether a Ctrl press at `position` just closed an open context menu (beside it).
pub fn ctrl_press_closed_menu(position: Point<Pixels>, window: &Window, cx: &mut App) -> bool {
    cx.default_global::<CtrlPressClosedMenu>().0.take() == Some((window.window_handle().window_id(), position))
}

/// Where the keyboard goes back to when `menu` (or the menu it is a submenu of) closes.
pub fn return_focus_of(menu: &Entity<OsMenu>, cx: &App) -> Option<FocusHandle> {
    let mut m = menu.read(cx);
    let mut ret = m.return_focus.clone();
    while let Some(pm) = m.parent.as_ref().and_then(|p| p.upgrade()) {
        m = pm.read(cx);
        ret = m.return_focus.clone();
    }
    ret
}

/// The open menu's [`return_focus_of`] (the ui-parity driver reads a state with it: a browser's menu leaves the
/// keyboard where it was).
pub fn open_return_focus(cx: &App) -> Option<FocusHandle> {
    let (_, _, _, menu, _) = cx.try_global::<OsMenuHost>()?.0.as_ref()?;
    return_focus_of(menu, cx)
}

/// The app's tooltip for the UI library's plain ones, which an open menu hides as well.
pub fn plain_tip() -> gpui_kit::component::theme::TipLook {
    gpui_kit::component::theme::TipLook { style: Box::new(noshape_ui::plain_tip_look()), covered: open_in }
}

/// A menu is open in some window (for the tests and the recorder; a view asks [`open_in`]).
pub fn is_open(cx: &App) -> bool {
    cx.try_global::<OsMenuHost>().is_some_and(|h| h.0.is_some())
}

/// A menu is open in this window (hover tooltips under it should not show).
pub fn open_in(window: &Window, cx: &App) -> bool {
    cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()).is_some_and(|(id, ..)| *id == window.window_handle().window_id())
}

/// What lies behind an open right-click menu or camera menu, over everything else in the window (live hm1227-menubehind,
/// -menubehind2: no row, part or button lights there or shows its tooltip, the pointer is an arrow, the wheel does
/// nothing). A press there only closes the menu, with the middle button too; a right click, and a Ctrl+click, act on
/// what is under the pointer as soon as the menu is gone (a Ctrl+click on a list's row only closes it).
pub fn layer_behind(window: &Window, priority: usize) -> AnyElement {
    let size = window.viewport_size();
    let layer = div()
        .w(size.width)
        .h(size.height)
        .occlude()
        .cursor_default()
        .on_any_mouse_down(|e, window, cx| {
            cx.stop_propagation();
            cx.default_global::<PressClosedMenu>().0 = None;
            if e.button == MouseButton::Right || crate::viewport::is_ctrl_click(e) {
                hand_on(e, window, cx);
            }
        });
    deferred(anchored().position(Point::default()).child(layer)).with_priority(priority).into_any_element()
}

/// Gives a press that closed a menu to what lies under the pointer once the menu is gone.
fn hand_on(press: &MouseDownEvent, window: &mut Window, cx: &mut App) {
    if cx.default_global::<HandedOn>().0 {
        return;
    }
    let press = press.clone();
    window.defer(cx, move |window, cx| {
        window.draw(cx).clear(cx);
        cx.set_global(HandedOn(true));
        window.dispatch_event(PlatformInput::MouseDown(press), cx);
        cx.set_global(HandedOn(false));
    });
}

/// A press beside a menu is being handed on: it isn't handed on a second time.
#[derive(Default)]
struct HandedOn(bool);

impl Global for HandedOn {}

/// The press being handled closed an open menu it lay beside. A row's menu that opens by it lights nothing in the view,
/// only its row is filled (live hm1227-rowmenu-asmtwo, -ps).
pub fn beside_a_menu(cx: &App) -> bool {
    cx.try_global::<HandedOn>().is_some_and(|h| h.0)
}

/// The menu open in `window`, drawn on top of everything. Windows opened
/// with [`open_window`] draw it themselves.
fn render_host(window: &Window, cx: &App) -> Vec<AnyElement> {
    let Some((id, pos, anchor, menu, _)) = cx.try_global::<OsMenuHost>().and_then(|h| h.0.as_ref()) else { return Vec::new() };
    if *id != window.window_handle().window_id() {
        return Vec::new();
    }
    let mut out = Vec::new();
    // (In the new look the open list alone shows it: docs/DESIGN.md "One focus ring".)
    if let Some(b) = menu.read(cx).ring.filter(|_| !noshape_ui::floating()) {
        // Dark (live dk-pref-select-open): a 1 px #3e94ff border with 1 px
        // #90cef1 outside it.
        let (ring, at) = if noshape_scene::palette::is_dark() {
            let inner = div().size_full().rounded(noshape_ui::corner(4.)).border_1().border_color(noshape_ui::role::border_focus());
            (div().w(b.size.width + noshape_ui::hairline() * 2.).h(b.size.height + noshape_ui::hairline() * 2.).rounded(noshape_ui::corner(5.)).border_1().border_color(noshape_ui::role::menu_ring_outside()).child(inner), b.origin - point(noshape_ui::hairline(), noshape_ui::hairline()))
        } else {
            (div().w(b.size.width).h(b.size.height).rounded(noshape_ui::corner(5.25)).border(noshape_ui::strong_line()).border_color(noshape_ui::role::border_focus()), b.origin)
        };
        out.push(deferred(anchored().position(at).child(ring)).with_priority(POPUP_PRIORITY).into_any_element());
    }
    // Live: a menu that doesn't fit below the pointer opens above it when
    // there is more room there, its top clamped to the window (dk-974, dk-975).
    let right = matches!(anchor, Anchor::TopRight | Anchor::BottomRight);
    let room = noshape_ui::window_room();
    let floor = menu_floor(window, pos.y, cx).min(window.viewport_size().height - room);
    let beside = menu.read(cx).beside(right, room, floor, window);
    let (anchor, pos) = beside.map_or((*anchor, *pos), |(at, _)| (if right { Anchor::TopRight } else { Anchor::TopLeft }, at));
    let mut placed = anchored().anchor(anchor).position(pos).switch_anchor_or_snap().edge_room(if menu.read(cx).choices || menu.read(cx).tools { noshape_ui::menu_gap(4.) } else { room });
    if let Some(f) = beside.map(|(_, flip)| flip).or(menu.read(cx).flip) {
        placed = placed.flip_point(f);
    }
    // Live (wf40 s8): a menu opened above the document's tab bar doesn't run over it (the Part 1 row's menu opens above
    // the row).
    if let Some(y) = cx.try_global::<MenuFloors>().and_then(|f| f.0.get(&window.window_handle().window_id())) {
        placed = placed.flip_floor(*y);
    }
    if menu.read(cx).pointer_only(cx) {
        out.push(layer_behind(window, POPUP_PRIORITY));
    }
    out.push(deferred(placed.child(menu.clone())).with_priority(POPUP_PRIORITY).into_any_element());
    out
}

/// The layer every app window's content sits in: the content plus the
/// window's open [`OsMenu`].
struct MenuLayer(AnyView);

impl Render for MenuLayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let floating = FLOATING.get().and_then(|f| f(window, cx));
        let fill = (!noshape_ui::floating()).then(|| cx.theme().tokens.background);
        div().size_full().relative().when_some(fill, |d, fill| d.bg(fill)).children(noshape_ui::ground()).child(self.0.clone()).children(floating).children(render_host(window, cx))
    }
}

/// What every app window floats above its content, under its menus (the app's update card), set once at startup.
static FLOATING: std::sync::OnceLock<fn(&Window, &App) -> Option<AnyElement>> = std::sync::OnceLock::new();

/// Per window, the y its menus opened above don't cross (the top of a document window's tab bar).
#[derive(Default)]
struct MenuFloors(std::collections::HashMap<WindowId, Pixels>);

impl Global for MenuFloors {}

/// The lowest y a menu opened at `y` in `window` may reach: the window's floor when `y` is above it, else its bottom.
pub fn menu_floor(window: &Window, y: Pixels, cx: &App) -> Pixels {
    let bottom = window.viewport_size().height;
    cx.try_global::<MenuFloors>().and_then(|f| f.0.get(&window.window_handle().window_id()).copied()).filter(|f| y < *f).map_or(bottom, |f| f.min(bottom))
}

/// Keep `window`'s menus opened above `y` from crossing it (none: only the window's bottom).
pub fn set_menu_floor(window: &Window, y: Option<Pixels>, cx: &mut App) {
    let id = window.window_handle().window_id();
    if cx.try_global::<MenuFloors>().and_then(|f| f.0.get(&id).copied()) == y {
        return;
    }
    let floors = &mut cx.default_global::<MenuFloors>().0;
    match y {
        Some(y) => floors.insert(id, y),
        None => floors.remove(&id),
    };
}

/// Draw `f`'s element above every app window's content (its own position inside the window), under the menus.
pub fn set_floating(f: fn(&Window, &App) -> Option<AnyElement>) {
    let _ = FLOATING.set(f);
}

/// The content view of a window opened with [`open_window`] (under the
/// kit's Root and the menu layer), e.g. to find a window's Workspace.
pub fn content_view(window: &Window, cx: &App) -> Option<AnyView> {
    let root = window.root::<gpui_kit::base::Root>().flatten()?;
    let view = root.read(cx).view().clone();
    match view.clone().downcast::<MenuLayer>() {
        Ok(layer) => Some(layer.read(cx).0.clone()),
        Err(_) => Some(view),
    }
}

/// Puts `view` in place of a window's content (opened with [`open_window`]): a document window navigating to another
/// document as live's tab does. Whether it could.
pub fn replace_content(window: &mut Window, view: AnyView, cx: &mut App) -> bool {
    let Some(root) = window.root::<gpui_kit::base::Root>().flatten() else { return false };
    let Ok(layer) = root.read(cx).view().clone().downcast::<MenuLayer>() else { return false };
    layer.update(cx, |l, cx| {
        l.0 = view;
        cx.notify();
    });
    true
}

/// `gpui_kit::open_window` with the Onshape menus wired in: right-click and
/// dropdown menus opened in this window draw in it (above its dialogs).
/// Open every app window with this.
pub fn open_window<V: Render>(options: WindowOptions, cx: &mut App, build: impl FnOnce(&mut Window, &mut App) -> Entity<V>) -> anyhow::Result<(AnyWindowHandle, Entity<V>)> {
    gpui_kit::component::tooltip::set_text_tooltip(crate::ui::kit_tooltip);
    let mut built = None;
    let handle = cx.open_window(options, |window, cx| {
        let view = build(window, cx);
        built = Some(view.clone());
        let layer = cx.new(|_| MenuLayer(view.into()));
        cx.new(|cx| {
            // The layer fills the window as the look of the moment does; a fill of the root's own would stay after a switch
            // and cover the new look's ground and the views' pictures, which lie at the back.
            gpui_kit::base::Root::new(layer, window, cx).bg(transparent_black())
        })
    })?;
    Ok((handle.into(), built.expect("open_window ran its build closure")))
}

/// Where a context menu's top left goes from the pointer (live feel/chrome.json "context_menus"): (0, 2) in the
/// graphics and most places, (10, 12) on a feature-list row.
pub const MENU_AT_POINTER: Point<Pixels> = Point { x: px(0.), y: px(2.) };
pub const MENU_AT_ROW: Point<Pixels> = Point { x: px(10.), y: px(12.) };

/// Where a menu opened right at `pointer` goes. The new look's first row reacts up to the menu's edge, so a menu touching
/// the pointer would open with it lit.
pub fn at_pointer(pointer: Point<Pixels>) -> Point<Pixels> {
    if noshape_ui::floating() { pointer + MENU_AT_POINTER } else { pointer }
}

/// Right-click opens an Onshape menu built by `f` at the pointer.
pub trait OsContextMenuExt: InteractiveElement + Sized {
    fn os_context_menu(self, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        self.os_context_menu_offset(MENU_AT_POINTER, f)
    }

    /// [`os_context_menu`](Self::os_context_menu) opening at the pointer + `offset` (a feature-list row's: [`MENU_AT_ROW`]).
    fn os_context_menu_offset(self, offset: Point<Pixels>, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        let f = Rc::new(f);
        self.on_mouse_down(MouseButton::Right, move |e, window, cx| {
            cx.stop_propagation();
            let f = f.clone();
            let menu = OsMenu::build(window, cx, move |m, window, cx| f(m, window, cx));
            if !menu.read(cx).is_empty() {
                open(e.position + offset, menu, window, cx);
            }
        })
    }

    /// [`os_context_menu`](Self::os_context_menu) over a text field: the right-click is taken before the field, whose
    /// own Cut / Copy / Paste menu would open under this one and keep the next clicks; `field` is focused with its text
    /// selected, as live's (asm-pattern-field-configure).
    fn os_context_menu_over_field(self, field: Option<Entity<gpui_kit::component::input::InputState>>, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        let f = Rc::new(f);
        self.capture_any_mouse_down(move |e, window, cx| {
            if e.button != MouseButton::Right {
                return;
            }
            cx.stop_propagation();
            if let Some(st) = &field {
                st.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx);
                });
            }
            let f = f.clone();
            let menu = OsMenu::build(window, cx, move |m, window, cx| f(m, window, cx));
            if !menu.read(cx).is_empty() {
                open(e.position + MENU_AT_POINTER, menu, window, cx);
            }
        })
    }

    /// [`os_context_menu`](Self::os_context_menu) that a Ctrl+click opens too (live: a feature-list row's Ctrl+click
    /// opens its menu on Linux as on macOS, behaviours "ui-parity runner (2026-11-03, P1 request 1844)").
    fn os_context_menu_ctrl_click(self, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        self.os_context_menu_ctrl_click_offset(MENU_AT_POINTER, f)
    }

    /// [`os_context_menu_ctrl_click`](Self::os_context_menu_ctrl_click) opening at the pointer + `offset`.
    fn os_context_menu_ctrl_click_offset(self, offset: Point<Pixels>, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        let f = Rc::new(f);
        let g = f.clone();
        self.capture_any_mouse_down(move |e, window, cx| {
            if e.button != MouseButton::Left || !e.modifiers.control || e.modifiers.platform {
                return;
            }
            cx.stop_propagation();
            // With a menu open the press only closes it, on any row (live feature-row-mod-click-toggle,
            // hm1220-flist-multictrl, -multisel).
            if beside_a_menu(cx) {
                return;
            }
            let g = g.clone();
            let menu = OsMenu::build(window, cx, move |m, window, cx| g(m, window, cx));
            if !menu.read(cx).is_empty() {
                open(e.position + offset, menu, window, cx);
            }
        })
        .os_context_menu_offset(offset, move |m, window, cx| f(m, window, cx))
    }

    /// [`os_context_menu`](Self::os_context_menu) taken in the capture phase,
    /// so it wins over a text input inside the element, whose own Cut / Copy /
    /// Paste menu would open instead: Onshape's table rows show the row menu
    /// over their cells, focused or not (live variable-studio/01–07).
    fn os_context_menu_over_inputs(self, f: impl Fn(OsMenu, &mut Window, &mut Context<OsMenu>) -> OsMenu + 'static) -> Self {
        let f = Rc::new(f);
        self.capture_any_mouse_down(move |e, window, cx| {
            if e.button != MouseButton::Right {
                return;
            }
            cx.stop_propagation();
            let f = f.clone();
            let menu = OsMenu::build(window, cx, move |m, window, cx| f(m, window, cx));
            if !menu.read(cx).is_empty() {
                open(e.position + MENU_AT_POINTER, menu, window, cx);
            }
        })
    }
}

impl<E: InteractiveElement + Sized> OsContextMenuExt for E {}
