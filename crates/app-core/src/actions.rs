//! Application actions and default key bindings (Onshape's shortcut map).
//! `secondary` = Cmd on macOS, Ctrl elsewhere.

use gpui_kit::{KeyBinding, actions};

actions!(
    noshape,
    [
        // General
        Undo,
        // The appearance editor's Tab / Shift+Tab.
        AppearanceNextField,
        AppearancePrevField,
        Redo,
        Copy,
        Paste,
        DeleteSelection,
        ClearSelection,
        Accept,
        AcceptAndRepeat,
        // Tab / Shift+Tab in a feature dialog (Onshape's order; leaving it
        // past either end) and the navbar target of Tab past its end.
        DialogTab,
        DialogTabPrev,
        FocusNavbar,
        // Tab / Shift+Tab with the focus on the Part Studio's graphics
        // (Onshape's <body>) or its bottom-right buttons.
        StudioTab,
        StudioTabPrev,
        Cancel,
        RenameSelected,
        SearchTools,
        ShortcutToolbar,
        ToggleShortcutHelp,
        TabManager,
        SwitchRecentTab,
        MeasureTool,
        MateConnectorTool,
        ToggleMateConnectors,
        FlipPrimaryAxis,
        ReorientSecondaryAxis,
        SelectOther,
        SelectOtherPrevious,
        NewDocument,
        /// Open the Create Drawing dialog (request in `drawing_create`).
        CreateDrawing,
        /// Activate the tab set by `request_activate_tab` (below).
        ActivateRequestedTab,
        /// Open the Export modal of the item set by `workspace::request_export`.
        ExportRequestedItem,
        OpenDocument,
        SaveCopyAs,
        CloseWindow,
        Quit,
        ToggleVersionGraph,
        // Ctrl+Shift+F in any tab: the Search Feature Studios pane (live 1990 1.28).
        SearchFeatureStudios,
        /// The Release drafts panel (left rail).
        ToggleReleaseDrafts,
        CreateVersion,
        // Part Studio
        NewSketch,
        Extrude,
        Revolve,
        Fillet,
        ToggleSketches,
        CurveSurfaceAnalysis,
        DihedralAnalysis,
        ViewHighQuality,
        RollbackUp,
        RollbackDown,
        // 3D view
        ViewFront,
        ViewBack,
        ViewLeft,
        ViewRight,
        ViewTop,
        ViewBottom,
        ViewIsometric,
        ViewNormal,
        ZoomToFit,
        ZoomIn,
        ZoomOut,
        ZoomWindow,
        TogglePlanes,
        HideConstruction,
        HideSelected,
        ShowAll,
        IsolateSelected,
        TransparentSelected,
        SectionView,
        NamedViews,
        RotateLeft,
        RotateRight,
        RotateUp,
        RotateDown,
        RotateLeftFine,
        RotateRightFine,
        RotateUpFine,
        RotateDownFine,
        RotateLeft90,
        RotateRight90,
        RotateUp90,
        RotateDown90,
        PanLeft,
        PanRight,
        PanUp,
        PanDown,
        ToggleProjection,
        // Sketch tools
        SketchLine,
        SketchArc3,
        SketchCircle,
        SketchCenterRectangle,
        SketchCornerRectangle,
        SketchPoint,
        SketchFillet,
        SketchOffset,
        SketchTrim,
        SketchExtend,
        SketchUse,
        SketchDimension,
        SketchConstruction,
        SketchTangentArcToggle,
        ConstraintCoincident,
        ConstraintConcentric,
        ConstraintCurvature,
        ConstraintEqual,
        ConstraintFix,
        ConstraintHorizontal,
        ConstraintVertical,
        ConstraintMidpoint,
        ConstraintNormal,
        ConstraintParallel,
        ConstraintPerpendicular,
        ConstraintPierce,
        ConstraintSymmetric,
        ConstraintTangent,
        // Assembly
        InsertInstance,
        FastenMate,
        ToggleMates,
        ToggleShowMatesMode,
        ToggleSnapMode,
        // Drawing
        DrawingUpdate,
    ]
);

/// Where Ctrl+Space goes back to the previous tab: anywhere in a document window but the Feature Studio's code
/// editor.
pub const RECENT_TAB_CONTEXT: &str = "Workspace && !(FeatureStudio > Input)";

/// Onshape's default key bindings (before user customizations; the app binds them with the user's customizations,
/// Preferences › Keyboard shortcuts, through its `shortcuts::init`).
pub fn default_key_bindings() -> Vec<KeyBinding> {
    key_bindings_for(cfg!(target_os = "macos"))
}

/// Live's shortcut map gives a Control and a Meta sequence for most commands (behaviours "Keys on macOS"): on a Mac
/// both work (Ctrl+Z and ⌘Z undo); elsewhere Onshape ignores every key with Meta held, so only the Control one. The
/// keys of `key` (e.g. "z", "shift-f") for `mac`.
pub fn ctrl_cmd(key: &str, mac: bool) -> Vec<String> {
    let mut keys = vec![format!("ctrl-{key}")];
    if mac {
        keys.push(format!("cmd-{key}"));
    }
    keys
}

/// The default bindings of a Mac (`mac`) or of Windows and Linux (`secondary-` keys still follow this build's OS).
pub fn key_bindings_for(mac: bool) -> Vec<KeyBinding> {
    // Bare-letter bindings must not fire while typing in an input.
    let ps = Some("PartStudio && !Input");
    let sk = Some("Sketch && !Input");
    let asm = Some("Assembly && !Input");
    let view = Some("Workspace && !Input");
    let doc_mod = Some("Workspace");
    let doc = Some("Workspace && !Input");
    // (Not in a sketch, whose own `a` / `q` are the 3 point arc and construction.)
    let dlg = Some("FeatureDialog && !Input && !Sketch");
    let mut pairs: Vec<KeyBinding> = Vec::new();
    for k in ctrl_cmd("z", mac) {
        pairs.push(KeyBinding::new(&k, Undo, doc_mod));
    }
    // Redo: Ctrl+Y, and Shift+⌘Z on a Mac (not Ctrl+Shift+Z anywhere).
    pairs.push(KeyBinding::new("ctrl-y", Redo, doc_mod));
    // A drawing (live shortcuts-1123 drw): ⌘Z, ⇧⌘Z and ⌘Y on a Mac, its ⌃Z / ⌃Y nothing; Ctrl+Z, Ctrl+Y and
    // Ctrl+Shift+Z elsewhere.
    let drw = Some("Drawing");
    if mac {
        pairs.push(KeyBinding::new("ctrl-z", gpui_kit::NoAction, drw));
        pairs.push(KeyBinding::new("ctrl-y", gpui_kit::NoAction, drw));
        pairs.push(KeyBinding::new("cmd-y", Redo, drw));
    } else {
        pairs.push(KeyBinding::new("ctrl-shift-z", Redo, drw));
    }
    if mac {
        pairs.push(KeyBinding::new("cmd-shift-z", Redo, doc_mod));
        // Ctrl+Enter in a dialog's field is Enter (live2 dialog-keys-1118): the input binds secondary-enter, Ctrl+Enter
        // elsewhere but Cmd+Enter here, so Ctrl+Enter did nothing on a Mac (bound everywhere, Enter ran twice: the
        // second committed the dialog).
        pairs.push(KeyBinding::new("ctrl-enter", gpui_kit::base::input::Enter { secondary: true, shift: false }, Some("FeatureDialog > Input")));
    }
    for k in ctrl_cmd("c", mac) {
        pairs.push(KeyBinding::new(&k, Copy, doc));
    }
    for k in ctrl_cmd("v", mac) {
        pairs.push(KeyBinding::new(&k, Paste, doc));
    }
    for k in ctrl_cmd("shift-f", mac) {
        pairs.push(KeyBinding::new(&k, SearchFeatureStudios, doc_mod));
    }
    pairs.extend([
        // General / document
        KeyBinding::new("delete", DeleteSelection, doc),
        KeyBinding::new("backspace", DeleteSelection, doc),
        KeyBinding::new("space", ClearSelection, doc),
        // A focused bottom-right button (Measure, Analysis tools, Mass) takes Space and Enter as its click, as a browser's.
        KeyBinding::new("space", gpui_kit::NoAction, Some("EvalButton")),
        KeyBinding::new("enter", gpui_kit::NoAction, Some("EvalButton")),
        KeyBinding::new("escape", Cancel, doc),
        // A focused dropdown button opens its menu (os_ui::os_dropdown_menu).
        KeyBinding::new("enter", crate::os_ui::OpenDropdown, Some(crate::os_ui::DROPDOWN_CONTEXT)),
        KeyBinding::new("space", crate::os_ui::OpenDropdown, Some(crate::os_ui::DROPDOWN_CONTEXT)),
        KeyBinding::new("enter", Accept, dlg),
        KeyBinding::new("shift-enter", AcceptAndRepeat, dlg),
        KeyBinding::new("escape", Cancel, dlg),
        KeyBinding::new("enter", Accept, Some("CreateDrawing")),
        KeyBinding::new("escape", Cancel, Some("CreateDrawing")),
        // Esc while typing in a dialog field still cancels the dialog (Onshape).
        KeyBinding::new("escape", Cancel, Some("FeatureDialog > Input")),
        // And with the keyboard on a closed select outside it, as after a pick in the Configurations box (live
        // cf137-switch-dialog-open s29).
        KeyBinding::new("escape", Cancel, Some("OsSelect")),
        // And in a drawing's Geometric tolerance panel (live2 drw-geometric-tolerance-dialog).
        KeyBinding::new("escape", Cancel, Some("GdtDialog > Input")),
        // And in its Callout dialog's text boxes (the centre one opens focused).
        KeyBinding::new("escape", Cancel, Some("CalloutDialog > Input")),
        // And typing in the appearance editor's fields (live request 1663 (a)).
        KeyBinding::new("escape", Cancel, Some("AppearanceEditor > Input")),
        // Its colour fields in live's order, A → # → R → G → B.
        KeyBinding::new("tab", AppearanceNextField, Some("AppearanceEditor > Input")),
        KeyBinding::new("shift-tab", AppearancePrevField, Some("AppearanceEditor > Input")),
        KeyBinding::new("tab", DialogTab, Some("FeatureDialog")),
        KeyBinding::new("shift-tab", DialogTabPrev, Some("FeatureDialog")),
        KeyBinding::new("tab", StudioTab, Some("PartStudio && !Sketch")),
        KeyBinding::new("shift-tab", StudioTabPrev, Some("PartStudio")),
        // Live (ui 10-22 b): Change configuration… leaves the focus on the
        // page, and the first Tab goes to the top bar (Share).
        KeyBinding::new("tab", FocusNavbar, asm),
        KeyBinding::new("shift-n", RenameSelected, doc),
        KeyBinding::new("alt-c", SearchTools, doc_mod),
        KeyBinding::new("s", ShortcutToolbar, doc),
        KeyBinding::new("shift-?", ToggleShortcutHelp, doc),
        KeyBinding::new("?", ToggleShortcutHelp, doc),
        // Shift with the / key where it reaches us unshifted (a browser reads it as Shift+/ on any layout).
        KeyBinding::new("shift-/", ToggleShortcutHelp, doc),
        KeyBinding::new("alt-t", TabManager, doc_mod),
        // Not from the Feature Studio's code editor, where Ctrl+Space is the editor's own (FS-EDITOR-COMPLETE).
        KeyBinding::new("ctrl-space", SwitchRecentTab, Some(RECENT_TAB_CONTEXT)),
        KeyBinding::new("[", MeasureTool, doc),
        // Control+M on every OS, macOS too (not Cmd+M): a Mac browser minimises the window on Cmd+M before
        // Onshape sees it, so Onshape on a Mac only ever gets Control+M (lead 11-04).
        KeyBinding::new("ctrl-m", MateConnectorTool, doc_mod),
        KeyBinding::new("k", ToggleMateConnectors, doc),
        KeyBinding::new("a", FlipPrimaryAxis, dlg),
        KeyBinding::new("q", ReorientSecondaryAxis, dlg),
        KeyBinding::new("`", SelectOther, doc),
        // Live (behaviours "spec: psui part-studio.md 2.16 / 2.17 … Select other"):
        // Shift+` ("~") does nothing; ↑ / ↓ move in the open list.
        KeyBinding::new("secondary-n", NewDocument, None),
        KeyBinding::new("secondary-o", OpenDocument, None),
        KeyBinding::new("secondary-shift-s", SaveCopyAs, doc_mod),
        KeyBinding::new("secondary-w", CloseWindow, None),
        KeyBinding::new("secondary-q", Quit, None),
        // Part Studio
        KeyBinding::new("shift-s", NewSketch, ps),
        // Enter edits the selected feature (or picks the Select other entry).
        KeyBinding::new("enter", Accept, ps),
        KeyBinding::new("shift-enter", AcceptAndRepeat, ps),
        KeyBinding::new("shift-e", Extrude, ps),
        KeyBinding::new("shift-w", Revolve, ps),
        KeyBinding::new("shift-f", Fillet, ps),
        KeyBinding::new("shift-h", ToggleSketches, ps),
        // Analysis tools and view in high quality.
        KeyBinding::new("shift-c", CurveSurfaceAnalysis, ps),
        KeyBinding::new("shift-d", DihedralAnalysis, ps),
        KeyBinding::new("shift-r", ViewHighQuality, ps),
        // A "3D view" shortcut: assemblies too.
        KeyBinding::new("shift-r", ViewHighQuality, asm),
        KeyBinding::new("up", RollbackUp, Some("FeatureList && !Input")),
        KeyBinding::new("down", RollbackDown, Some("FeatureList && !Input")),
        // 3D view
        KeyBinding::new("shift-1", ViewFront, view),
        KeyBinding::new("shift-2", ViewBack, view),
        KeyBinding::new("shift-3", ViewLeft, view),
        KeyBinding::new("shift-4", ViewRight, view),
        KeyBinding::new("shift-5", ViewTop, view),
        KeyBinding::new("shift-6", ViewBottom, view),
        KeyBinding::new("shift-7", ViewIsometric, view),
        // Shifted digits arrive as symbols on some platforms/layouts (US layout).
        KeyBinding::new("!", ViewFront, view),
        KeyBinding::new("@", ViewBack, view),
        KeyBinding::new("#", ViewLeft, view),
        KeyBinding::new("$", ViewRight, view),
        KeyBinding::new("%", ViewTop, view),
        KeyBinding::new("^", ViewBottom, view),
        KeyBinding::new("&", ViewIsometric, view),
        KeyBinding::new("n", ViewNormal, view),
        KeyBinding::new("f", ZoomToFit, view),
        KeyBinding::new("shift-z", ZoomIn, view),
        KeyBinding::new("z", ZoomOut, view),
        KeyBinding::new("w", ZoomWindow, view),
        KeyBinding::new("p", TogglePlanes, view),
        KeyBinding::new("shift-p", HideConstruction, view),
        KeyBinding::new("y", HideSelected, view),
        KeyBinding::new("shift-y", ShowAll, view),
        KeyBinding::new("shift-i", IsolateSelected, view),
        KeyBinding::new("shift-t", TransparentSelected, view),
        KeyBinding::new("shift-x", SectionView, view),
        KeyBinding::new("shift-v", NamedViews, view),
        KeyBinding::new("left", RotateLeft, view),
        KeyBinding::new("right", RotateRight, view),
        KeyBinding::new("up", RotateUp, view),
        KeyBinding::new("down", RotateDown, view),
        KeyBinding::new("ctrl-left", RotateLeftFine, view),
        KeyBinding::new("ctrl-right", RotateRightFine, view),
        KeyBinding::new("ctrl-up", RotateUpFine, view),
        KeyBinding::new("ctrl-down", RotateDownFine, view),
        KeyBinding::new("shift-left", RotateLeft90, view),
        KeyBinding::new("shift-right", RotateRight90, view),
        KeyBinding::new("shift-up", RotateUp90, view),
        KeyBinding::new("shift-down", RotateDown90, view),
        KeyBinding::new("ctrl-shift-left", PanLeft, view),
        KeyBinding::new("ctrl-shift-right", PanRight, view),
        KeyBinding::new("ctrl-shift-up", PanUp, view),
        KeyBinding::new("ctrl-shift-down", PanDown, view),
        // Perspective view has no key in Onshape (camera menu only; a stray
        // key must not flip the projection).
        // Sketch (each key toggles its tool)
        KeyBinding::new("l", SketchLine, sk),
        KeyBinding::new("a", SketchArc3, sk),
        KeyBinding::new("c", SketchCircle, sk),
        KeyBinding::new("r", SketchCenterRectangle, sk),
        KeyBinding::new("g", SketchCornerRectangle, sk),
        KeyBinding::new("shift-s", SketchPoint, sk),
        KeyBinding::new("shift-f", SketchFillet, sk),
        KeyBinding::new("o", SketchOffset, sk),
        KeyBinding::new("m", SketchTrim, sk),
        KeyBinding::new("x", SketchExtend, sk),
        KeyBinding::new("u", SketchUse, sk),
        KeyBinding::new("d", SketchDimension, sk),
        KeyBinding::new("q", SketchConstruction, sk),
        KeyBinding::new("shift-a", SketchTangentArcToggle, sk),
        KeyBinding::new("i", ConstraintCoincident, sk),
        KeyBinding::new("shift-o", ConstraintConcentric, sk),
        KeyBinding::new("shift-u", ConstraintCurvature, sk),
        KeyBinding::new("e", ConstraintEqual, sk),
        KeyBinding::new("shift-j", ConstraintFix, sk),
        KeyBinding::new("h", ConstraintHorizontal, sk),
        KeyBinding::new("v", ConstraintVertical, sk),
        KeyBinding::new("shift-m", ConstraintMidpoint, sk),
        KeyBinding::new("shift-k", ConstraintNormal, sk),
        KeyBinding::new("b", ConstraintParallel, sk),
        KeyBinding::new("shift-l", ConstraintPerpendicular, sk),
        KeyBinding::new("shift-g", ConstraintPierce, sk),
        KeyBinding::new("shift-q", ConstraintSymmetric, sk),
        KeyBinding::new("t", ConstraintTangent, sk),
        // Assembly
        KeyBinding::new("i", InsertInstance, asm),
        KeyBinding::new("m", FastenMate, asm),
        KeyBinding::new("j", ToggleMates, asm),
        // Enter accepts the open assembly dialog with the focus in the graphics (a focused dialog takes it first).
        KeyBinding::new("enter", Accept, asm),
        KeyBinding::new("h", ToggleShowMatesMode, asm),
        KeyBinding::new("shift-s", ToggleSnapMode, asm),
        // Snap drag: a flips the dragged connector's primary axis, q reorients its secondary axis.
        KeyBinding::new("a", FlipPrimaryAxis, asm),
        KeyBinding::new("q", ReorientSecondaryAxis, asm),
        // Drawing
        KeyBinding::new("ctrl-q", DrawingUpdate, Some("Drawing")),
    ]);
    pairs
}

/// Tab to activate, set by views that are not subscribed to by the
/// workspace (e.g. a drawing view's "Switch to <Part Studio>").
static REQUESTED_TAB: parking_lot::Mutex<Option<noshape_model::document::TabId>> = parking_lot::Mutex::new(None);

/// Ask the workspace to switch to `tab` (it handles [`ActivateRequestedTab`]
/// by taking [`take_requested_tab`]).
pub fn request_activate_tab(tab: noshape_model::document::TabId, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    *REQUESTED_TAB.lock() = Some(tab);
    window.dispatch_action(Box::new(ActivateRequestedTab), cx);
}

/// The tab [`request_activate_tab`] asked for, once.
pub fn take_requested_tab() -> Option<noshape_model::document::TabId> {
    REQUESTED_TAB.lock().take()
}

/// The caret (1-based line, column) the requested Feature Studio tab opens with.
static REQUESTED_CARET: parking_lot::Mutex<Option<(usize, usize)>> = parking_lot::Mutex::new(None);

/// [`request_activate_tab`] for a Feature Studio, its caret at a 1-based line and column (a custom table's Switch to:
/// its definition, live fs-tables-switch-to-studio).
pub fn request_activate_tab_at(tab: noshape_model::document::TabId, line: usize, column: usize, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    *REQUESTED_CARET.lock() = Some((line, column));
    request_activate_tab(tab, window, cx);
}

/// The caret [`request_activate_tab_at`] asked for, once.
pub fn take_requested_caret() -> Option<(usize, usize)> {
    REQUESTED_CARET.lock().take()
}

/// The selection the requested tab opens with.
static REQUESTED_SELECTION: parking_lot::Mutex<Option<Vec<noshape_model::reference::Reference>>> = parking_lot::Mutex::new(None);

/// [`request_activate_tab`] with `selection` selected there (a drawing's Switch to reference: its part, live2
/// drw-sheet-ref-switch).
pub fn request_activate_tab_selecting(tab: noshape_model::document::TabId, selection: Vec<noshape_model::reference::Reference>, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    *REQUESTED_SELECTION.lock() = Some(selection);
    request_activate_tab(tab, window, cx);
}

/// The selection [`request_activate_tab_selecting`] asked for, once.
pub fn take_requested_selection() -> Option<Vec<noshape_model::reference::Reference>> {
    REQUESTED_SELECTION.lock().take()
}

/// The part whose Where used the requested Part Studio tab opens.
static REQUESTED_WHERE_USED: parking_lot::Mutex<Option<noshape_model::reference::BodyId>> = parking_lot::Mutex::new(None);

/// [`request_activate_tab`] with `body`'s Where used open there (an assembly instance of another document's part, live2
/// context-create-version-update).
pub fn request_where_used(tab: noshape_model::document::TabId, body: noshape_model::reference::BodyId, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
    *REQUESTED_WHERE_USED.lock() = Some(body);
    request_activate_tab(tab, window, cx);
}

/// The part [`request_where_used`] asked for, once.
pub fn take_requested_where_used() -> Option<noshape_model::reference::BodyId> {
    REQUESTED_WHERE_USED.lock().take()
}

#[cfg(test)]
mod recent_tab_tests {
    use super::RECENT_TAB_CONTEXT;
    use gpui_kit::{KeyBindingContextPredicate, KeyContext};

    #[test]
    fn ctrl_space_leaves_the_feature_studio_editor_alone() {
        let p = KeyBindingContextPredicate::parse(RECENT_TAB_CONTEXT).unwrap();
        let ctx = |names: &[&str]| names.iter().map(|n| KeyContext::parse(n).unwrap()).collect::<Vec<_>>();
        assert!(p.depth_of(&ctx(&["Workspace", "PartStudio"])).is_some());
        assert!(p.depth_of(&ctx(&["Workspace", "FeatureStudio"])).is_some(), "the Feature Studio outside its editor");
        assert!(p.depth_of(&ctx(&["Workspace", "PartStudio", "Input"])).is_some(), "a Part Studio field");
        assert!(p.depth_of(&ctx(&["Workspace", "FeatureStudio", "Input"])).is_none());
        assert!(p.depth_of(&ctx(&["Workspace", "FeatureStudio", "CodePane", "Input"])).is_none());
    }
}

#[cfg(test)]
mod mac_key_tests {
    use super::*;
    use gpui_kit::{Action, KeyContext, Keymap, Keystroke};

    fn action_for(mac: bool, key: &str) -> Option<&'static str> {
        let keymap = Keymap::new(key_bindings_for(mac));
        let stack: Vec<KeyContext> = ["Workspace", "PartStudio"].iter().map(|n| KeyContext::parse(n).unwrap()).collect();
        let (found, _) = keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack);
        found.first().map(|b| b.action().name())
    }

    /// Live's key list per OS (behaviours "Keys on macOS"): each Control/Meta pair takes both keys on a Mac and only
    /// Control elsewhere; Redo is Ctrl+Y everywhere and Shift+⌘Z on a Mac, never Ctrl+Shift+Z; Control-only commands
    /// stay on the Control key on a Mac.
    #[test]
    fn shared_keys_follow_lives_list_per_os() {
        for (key, want) in [("z", Undo.name()), ("c", Copy.name()), ("v", Paste.name()), ("shift-f", SearchFeatureStudios.name())] {
            assert_eq!(action_for(true, &format!("ctrl-{key}")), Some(want), "mac ctrl-{key}");
            assert_eq!(action_for(true, &format!("cmd-{key}")), Some(want), "mac cmd-{key}");
            assert_eq!(action_for(false, &format!("ctrl-{key}")), Some(want), "ctrl-{key}");
            assert_eq!(action_for(false, &format!("cmd-{key}")), None, "Meta ignored off a Mac: cmd-{key}");
        }
        assert_eq!(action_for(true, "ctrl-y"), Some(Redo.name()));
        assert_eq!(action_for(true, "cmd-shift-z"), Some(Redo.name()));
        assert_eq!(action_for(false, "ctrl-y"), Some(Redo.name()));
        for mac in [true, false] {
            assert_eq!(action_for(mac, "ctrl-shift-z"), None, "no Ctrl+Shift+Z redo (mac {mac})");
            assert_eq!(action_for(mac, "cmd-y"), None);
            assert_eq!(action_for(mac, "ctrl-m"), Some(MateConnectorTool.name()));
            assert_eq!(action_for(mac, "alt-c"), Some(SearchTools.name()));
            assert_eq!(action_for(mac, "alt-t"), Some(TabManager.name()));
        }
        assert_eq!(action_for(true, "cmd-m"), None, "Control-only on a Mac");
    }
}

#[cfg(test)]
mod drawing_key_tests {
    use super::*;
    use gpui_kit::{Action, KeyContext, Keymap, Keystroke};

    /// Live shortcuts-1123 drw: a drawing undoes with ⌘Z and redoes with ⇧⌘Z / ⌘Y on a Mac (⌃Z / ⌃Y do nothing), with
    /// Ctrl+Z and Ctrl+Y / Ctrl+Shift+Z elsewhere.
    #[test]
    fn a_drawing_takes_lives_undo_keys_per_os() {
        let action = |mac: bool, key: &str| {
            let keymap = Keymap::new(key_bindings_for(mac));
            let stack: Vec<KeyContext> = ["Workspace", "Drawing"].iter().map(|n| KeyContext::parse(n).unwrap()).collect();
            let (found, _) = keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack);
            found.first().map(|b| b.action().name()).filter(|n| *n != gpui_kit::NoAction.name())
        };
        let (undo, redo) = (Some(Undo.name()), Some(Redo.name()));
        for (key, want) in [("cmd-z", undo), ("cmd-shift-z", redo), ("cmd-y", redo), ("ctrl-z", None), ("ctrl-y", None)] {
            assert_eq!(action(true, key), want, "mac {key}");
        }
        for (key, want) in [("ctrl-z", undo), ("ctrl-y", redo), ("ctrl-shift-z", redo)] {
            assert_eq!(action(false, key), want, "{key}");
        }
    }
}

#[cfg(test)]
mod all_scope_key_tests {
    use super::*;
    use gpui_kit::{Action, KeyContext, Keymap, Keystroke};

    /// Live chrome-shortcuts.json's "all" scope: a Variable Studio or Feature Studio tab (outside its fields and code
    /// editor) has Undo, Redo, FeatureScript search, Search tools, Tab manager, Quick tab switching and the Keyboard
    /// shortcuts sheet, and no Alt+H.
    #[test]
    fn studios_without_a_scope_take_lives_all_keys() {
        let keymap = Keymap::new(default_key_bindings());
        for studio in ["VariableStudio", "FeatureStudio"] {
            let stack: Vec<KeyContext> = ["Workspace", studio].iter().map(|n| KeyContext::parse(n).unwrap()).collect();
            let action = |key: &str| keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack).0.first().map(|b| b.action().name());
            for (key, want) in [
                ("secondary-z", Undo.name()),
                ("ctrl-y", Redo.name()),
                ("secondary-shift-f", SearchFeatureStudios.name()),
                ("alt-c", SearchTools.name()),
                ("alt-t", TabManager.name()),
                ("ctrl-space", SwitchRecentTab.name()),
                ("shift-?", ToggleShortcutHelp.name()),
            ] {
                assert_eq!(action(key), Some(want), "{studio}: {key}");
            }
            assert_eq!(action("alt-h"), None, "{studio}: no Alt+H in live");
        }
    }
}

#[cfg(test)]
mod sketch_key_tests {
    use super::*;
    use gpui_kit::{Action, KeyContext, Keymap, Keystroke};

    /// In a sketch (its context inside the sketch dialog's), `a` is the 3 point
    /// arc and `q` construction, not the feature dialog's Flip primary axis /
    /// Reorient secondary axis (in the app `a` did nothing).
    #[test]
    fn a_and_q_in_a_sketch_are_the_arc_and_construction() {
        let keymap = Keymap::new(default_key_bindings());
        let stack: Vec<KeyContext> = ["Workspace", "PartStudio", "Sketch", "FeatureDialog"].iter().map(|n| KeyContext::parse(n).unwrap()).collect();
        for (key, want) in [("a", SketchArc3.name()), ("q", SketchConstruction.name())] {
            let (found, _) = keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack);
            assert_eq!(found.first().map(|b| b.action().name()), Some(want), "{key}");
        }
    }

    /// Live's press test in a sketch (shortcuts-1123): ⌃V and ⌘V paste on a Mac, only Ctrl+V on Windows; ⇧E / ⇧W are
    /// Extrude and Revolve (closing the sketch), ⇧F the sketch fillet; Ctrl+A / ⌘A are unbound; Control-only keys
    /// stay on ⌃ on a Mac (⌘M, ⌘Space, ⌘arrows do nothing).
    #[test]
    fn sketch_keys_follow_lives_press_test() {
        for mac in [true, false] {
            let keymap = Keymap::new(key_bindings_for(mac));
            let stack: Vec<KeyContext> = ["Workspace", "PartStudio Sketch", "FeatureDialog"].iter().map(|n| KeyContext::parse(n).unwrap()).collect();
            let action = |key: &str| keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack).0.first().map(|b| b.action().name());
            assert_eq!(action("ctrl-v"), Some(Paste.name()), "mac {mac}");
            assert_eq!(action("cmd-v"), mac.then(|| Paste.name()), "mac {mac}");
            for (key, want) in [
                ("shift-e", Extrude.name()),
                ("shift-w", Revolve.name()),
                ("shift-f", SketchFillet.name()),
                ("ctrl-m", MateConnectorTool.name()),
                ("ctrl-space", SwitchRecentTab.name()),
                ("ctrl-left", RotateLeftFine.name()),
                ("ctrl-shift-left", PanLeft.name()),
            ] {
                assert_eq!(action(key), Some(want), "{key} (mac {mac})");
            }
            for key in ["ctrl-a", "cmd-a", "cmd-m", "cmd-space", "cmd-left", "cmd-shift-left", "cmd-u", "f2"] {
                assert_eq!(action(key), None, "{key} unbound (mac {mac})");
            }
        }
    }
}

#[cfg(test)]
#[path = "shortcut_map_tests.rs"]
mod shortcut_map_tests;
