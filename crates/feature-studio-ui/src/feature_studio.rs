//! Feature Studio tab: a script editor for the document's custom features
//! (noshape's FeatureScript equivalent). As in Onshape, edits are saved as
//! you type but only Commit (ctrl+s; Commit all: shift+ctrl+s) applies them
//! to the document's Part Studios. Toolbar: undo/redo, the Commit split
//! button, Search tools…; above the code: Module outline ▾, back/forward
//! and the Search Feature Studios button (the search pane is the
//! workspace's, under the tab bar: `fs_search.rs`).

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use crate::theme::p;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::input::{Editor, EditorState, HighlightStyleResolver, Input, InputEvent, InputHighlighter, InputState, Position, TabSize};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::custom::Severity;
use noshape_model::document::TabId;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Duration;

/// The autocomplete rows Ace has in its page: the 8 shown and one more.
const ACE_DRAWN_ROWS: usize = 9;

/// A popup anchor: the trigger's bounds from the last paint.
type BoundsCell = Rc<std::cell::Cell<Bounds<Pixels>>>;

actions!(feature_studio, [Commit, CommitAll, SearchStudios, ModuleOutline, BackReference, ForwardReference, ToggleComment, RemoveLine, DuplicateSelection, MoveLinesUp, MoveLinesDown, CopyLinesUp, CopyLinesDown, FindNext, FindPrevious, JumpToMatching, NextError, PreviousError, BlockComment, SortLines, NumberUp, NumberDown, TransposeLetters, SplitLine, SelectOrFindNext, SelectOrFindPrevious]);

/// Onshape's Feature Studio shortcuts (live dom/keyboard-shortcuts.txt):
/// Commit, Commit all, Top level symbols dropdown (the Module outline),
/// Back / Forward reference. The code editor's own ctrl+[ / ctrl+]
/// (outdent / indent) give way to the references, as in Onshape, so those
/// are bound again at the editor (registered after the kit's, they win).
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(fs_bindings(cfg!(target_os = "macos")));
}

/// The Feature Studio's keys on a Mac (`mac`) or elsewhere.
fn fs_bindings(mac: bool) -> Vec<KeyBinding> {
    let c = Some("FeatureStudio");
    let code = Some("FeatureStudio > Input");
    // Each a Control/Meta pair in live's map: both keys on a Mac, Control elsewhere (behaviours "Keys on macOS").
    let mut bindings = Vec::new();
    // Commit: ⌘S / ⇧⌘S on a Mac (⌃S only focuses the editor), Ctrl elsewhere (live shortcuts-1123 fsed / fsno).
    let cmd = if mac { "cmd" } else { "ctrl" };
    bindings.push(KeyBinding::new(&format!("{cmd}-s"), Commit, c));
    bindings.push(KeyBinding::new(&format!("{cmd}-shift-s"), CommitAll, c));
    for ctx in [c, code] {
        // (In the editor too: the input's own ⇧⌘F is Replace.)
        for k in noshape_app_core::actions::ctrl_cmd("shift-f", mac) {
            bindings.push(KeyBinding::new(&k, SearchStudios, ctx));
        }
        for k in noshape_app_core::actions::ctrl_cmd("shift-o", mac) {
            bindings.push(KeyBinding::new(&k, ModuleOutline, ctx));
        }
        for k in noshape_app_core::actions::ctrl_cmd("[", mac) {
            bindings.push(KeyBinding::new(&k, BackReference, ctx));
        }
        for k in noshape_app_core::actions::ctrl_cmd("]", mac) {
            bindings.push(KeyBinding::new(&k, ForwardReference, ctx));
        }
    }
    // Ace's line commands, each OS's own key (live2 feel/studios fs0.json: "Ctrl-/ | mac Command-/").
    let ace = |win: &str, mac_key: &str| if mac { mac_key.to_string() } else { win.to_string() };
    bindings.extend([
        KeyBinding::new(&ace("ctrl-/", "cmd-/"), ToggleComment, code),
        KeyBinding::new(&ace("ctrl-d", "cmd-d"), RemoveLine, code),
        KeyBinding::new(&ace("ctrl-shift-d", "cmd-shift-d"), DuplicateSelection, code),
        KeyBinding::new("alt-up", MoveLinesUp, code),
        KeyBinding::new("alt-down", MoveLinesDown, code),
        KeyBinding::new(&ace("alt-shift-up", "cmd-alt-up"), CopyLinesUp, code),
        KeyBinding::new(&ace("alt-shift-down", "cmd-alt-down"), CopyLinesDown, code),
        KeyBinding::new(&ace("ctrl-k", "cmd-g"), FindNext, code),
        KeyBinding::new(&ace("ctrl-shift-k", "cmd-shift-g"), FindPrevious, code),
        KeyBinding::new(&ace("ctrl-\\", "cmd-\\"), JumpToMatching, code),
        KeyBinding::new(&ace("alt-e", "f4"), NextError, code),
        KeyBinding::new(&ace("alt-shift-e", "shift-f4"), PreviousError, code),
        KeyBinding::new(&ace("ctrl-shift-/", "cmd-shift-/"), BlockComment, code),
        KeyBinding::new(&ace("ctrl-alt-s", "cmd-alt-s"), SortLines, code),
        KeyBinding::new(&ace("ctrl-shift-up", "alt-shift-up"), NumberUp, code),
        KeyBinding::new(&ace("ctrl-shift-down", "alt-shift-down"), NumberDown, code),
        KeyBinding::new(&ace("alt-shift-x", "ctrl-t"), TransposeLetters, code),
        KeyBinding::new(&ace("alt-k", "ctrl-g"), SelectOrFindNext, code),
        KeyBinding::new(&ace("alt-shift-k", "ctrl-shift-g"), SelectOrFindPrevious, code),
    ]);
    // Windows / Linux: Ace's Alt+← / → go to the line's start / end (a Mac keeps Option for words), Alt+Backspace /
    // Delete remove to them.
    // A Mac: Ace's Control keys (live shortcuts-1123 fsed: ⌃B back a letter, ⌃P up a line, ⌃H / ⌃D delete back /
    // forward, ⌃O splits the line; ⌃A / ⌃E are the input's).
    if mac {
        use gpui_kit::component::input::{Backspace, Delete, MoveLeft, MoveUp};
        bindings.extend([
            KeyBinding::new("ctrl-b", MoveLeft, code),
            KeyBinding::new("ctrl-p", MoveUp, code),
            KeyBinding::new("ctrl-h", Backspace, code),
            KeyBinding::new("ctrl-d", Delete, code),
            KeyBinding::new("ctrl-o", SplitLine, code),
        ]);
    }
    if !mac {
        use gpui_kit::component::input::{DeleteToBeginningOfLine, DeleteToEndOfLine, MoveHome, MoveEnd, SelectToStartOfLine, SelectToEndOfLine};
        bindings.extend([
            KeyBinding::new("alt-left", MoveHome, code),
            KeyBinding::new("alt-right", MoveEnd, code),
            KeyBinding::new("alt-shift-left", SelectToStartOfLine, code),
            KeyBinding::new("alt-shift-right", SelectToEndOfLine, code),
            KeyBinding::new("alt-backspace", DeleteToBeginningOfLine, code),
            KeyBinding::new("alt-delete", DeleteToEndOfLine, code),
        ]);
    }
    bindings
}

/// Pause after the last keystroke before the text is saved (not committed).
const SAVE_DELAY: Duration = Duration::from_millis(700);

/// Pause after the last keystroke before the typed text is checked: a fixed error's squiggle goes then (live fv-1121
/// recheck: the underline 582–757 ms after the Backspace, the gutter mark 658–783; ours draws ~95 ms after the timer).
const CHECK_DELAY: Duration = Duration::from_millis(580);

/// Pause after the last keystroke before a new error shows, never while typing (live tools-1119: the gutter marker and
/// squiggle 858–946 ms after "x" typed alone on a line; ours draws ~95 ms after the timer).
const ERROR_DELAY: Duration = Duration::from_millis(800);

/// Requests for the workspace.
pub enum FeatureStudioEvent {
    /// Open (or focus) the Search Feature Studios pane.
    OpenSearch,
    /// Right-click › Find usages / Rename in workspace: a symbol search for
    /// `name`, found at `at` ("Feature Studio 1 - Line 19, Column 13").
    FindSymbol { name: String, at: String, rename: bool },
    /// Compiling the saved text produced new notices (the notices panel and
    /// the navbar { } icon follow).
    NoticesChanged,
    /// Ctrl+click on a standard library symbol: open std's source there
    /// (module, 1-based line and column).
    OpenStd { module: String, line: usize, column: usize },
    /// A key made the saved text uncommitted before it was saved (the tab's "*" follows at once).
    Edited,
}

/// Search matches to highlight in each Feature Studio (set by the search
/// pane; read by the highlighter).
static MATCHES: Mutex<Vec<(TabId, Vec<Range<usize>>)>> = Mutex::new(Vec::new());

pub fn set_matches(tab: TabId, ranges: Vec<Range<usize>>) {
    let mut m = MATCHES.lock().unwrap_or_else(|e| e.into_inner());
    m.retain(|(t, _)| *t != tab);
    if !ranges.is_empty() {
        m.push((tab, ranges));
    }
}

fn matches_of(tab: TabId) -> Vec<Range<usize>> {
    MATCHES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(t, _)| *t == tab).map(|(_, r)| r.clone()).unwrap_or_default()
}

/// A place in the back / forward reference history. Live
/// (dom/fs-nav-shortcuts.txt) the ▾ lists show "<tab>: <line>, <column>"
/// for caret positions, "<tab>: Symbol - <name>" for jump targets and
/// "<tab>: Use - <name>" for the ctrl+clicked use.
#[derive(Clone)]
struct NavEntry {
    pos: Position,
    label: String,
}

impl NavEntry {
    fn caret(pos: Position) -> Self {
        NavEntry { pos, label: format!("{}, {}", pos.line + 1, pos.character + 1) }
    }
}

/// A top-level symbol in the Module outline: name, parameter list, 1-based line.
#[derive(Clone)]
struct Symbol {
    name: String,
    /// None for a table or value: it is named alone.
    params: Option<String>,
    line: usize,
    /// 0-based column of the name.
    column: usize,
    /// 1-based line its annotation starts on (`line` without one): the toolbar names the symbol there too (live
    /// workflow 26).
    from: usize,
}

impl Symbol {
    /// "myFeature(context, id, definition)", a table "partFaces".
    fn label(&self) -> String {
        match &self.params {
            Some(p) => format!("{}({p})", self.name),
            None => self.name.clone(),
        }
    }
}

/// [`outline`] of an editor's text, parsed again only when the text changes:
/// the toolbar shows the current symbol on every render (each keystroke and
/// caret blink), and parsing the module took ~0.7 ms. Keyed by a hash of the
/// text, so several Feature Studios share it.
fn outline_of(editor: &EditorState) -> Rc<Vec<Symbol>> {
    use std::hash::{Hash, Hasher};
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<(u64, Rc<Vec<Symbol>>)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let text = editor.text();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for chunk in text.chunks() {
        chunk.hash(&mut h);
    }
    let key = h.finish();
    CACHE.with_borrow_mut(|cache| {
        if let Some((_, s)) = cache.iter().find(|(k, _)| *k == key) {
            return s.clone();
        }
        let symbols = Rc::new(outline(&text.to_string()));
        if cache.len() >= 8 {
            cache.remove(0);
        }
        cache.push((key, symbols.clone()));
        symbols
    })
}

/// FeatureScript top-level symbols: `export const myFeature =
/// defineFeature(function(context is Context, …)` and `function f(a, b)`
/// (Onshape's outline shows "myFeature(context, i…").
fn outline(src: &str) -> Vec<Symbol> {
    let params_of = |rest: &str| -> String {
        let Some(open) = rest.find('(') else { return String::new() };
        let close = rest[open..].find(')').map(|c| open + c).unwrap_or(rest.len());
        rest[open + 1..close].split(',').map(|p| p.split(" is ").next().unwrap_or("").trim().to_string()).collect::<Vec<_>>().join(", ")
    };
    let lines: Vec<&str> = src.lines().collect();
    let from = |i: usize| (0..i).rev().take_while(|&j| lines[j].trim_start().starts_with("annotation")).last().unwrap_or(i) + 1;
    lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            // Top level only: an indented `const columns = […]` in a body is no symbol (live workflows-1123 14 s5).
            if l.starts_with(char::is_whitespace) {
                return None;
            }
            let t = l.strip_prefix("export ").unwrap_or(l);
            if let Some(rest) = t.strip_prefix("const ") {
                let (name, value) = rest.split_once('=')?;
                // A table is named alone ("partFaces"), a feature or function with its parameters.
                let value = value.trim_start();
                let callable = value.starts_with("defineFeature") || value.starts_with("function");
                let inner = value.split_once("function").map(|(_, r)| r).unwrap_or("");
                let name = name.trim().to_string();
                let column = column_of(l, &name);
                return Some(Symbol { name, params: callable.then(|| params_of(inner)), line: i + 1, column, from: from(i) });
            }
            let rest = t.strip_prefix("function ").or_else(|| t.strip_prefix("predicate "))?;
            let open = rest.find('(')?;
            let name = rest[..open].trim().to_string();
            let column = column_of(l, &name);
            Some(Symbol { name, params: Some(params_of(rest)), line: i + 1, column, from: from(i) })
        })
        .collect()
}

/// Onshape's snippet menus (live dom/feature-studio-toolbar-menus.txt):
/// tooltip, the button icon, and per item the FeatureScript
/// it inserts (the standard library's calls with example arguments).
type Snippets = &'static [(&'static str, &'static str)];
const SNIPPET_MENUS: [(&str, &str, Snippets); 6] = [
    (
        "Feature parameters",
        "fs-snip-p",
        &[
            ("Length parameter", "annotation { \"Name\" : \"My Length\" }\nisLength(definition.myLength, LENGTH_BOUNDS);"),
            ("Angle parameter", "annotation { \"Name\" : \"My angle\" }\nisAngle(definition.myAngle, ANGLE_360_BOUNDS);"),
            ("Count parameter", "annotation { \"Name\" : \"My count\" }\nisInteger(definition.myCount, POSITIVE_COUNT_BOUNDS);"),
            ("Query parameter", "annotation { \"Name\" : \"My query\", \"Filter\" : EntityType.FACE, \"MaxNumberOfPicks\" : 1 }\ndefinition.myQuery is Query;"),
            ("Enum parameter", "annotation { \"Name\" : \"My enum\" }\ndefinition.myEnum is MyEnum;"),
            ("Boolean parameter", "annotation { \"Name\" : \"My boolean\" }\ndefinition.myBoolean is boolean;"),
            ("String parameter", "annotation { \"Name\" : \"My string\" }\ndefinition.myString is string;"),
            ("Array parameter", "annotation { \"Name\" : \"My array\", \"Item name\" : \"Item\", \"Item label template\" : \"#myParameter\" }\ndefinition.myArray is array;\nfor (var item in definition.myArray)\n{\n    annotation { \"Name\" : \"My parameter\" }\n    item.myParameter is boolean;\n}"),
            ("Selection-driven array parameter", "annotation { \"Name\" : \"My array\", \"Item name\" : \"Item\", \"Driven query\" : \"selection\", \"Item label template\" : \"#selection\" }\ndefinition.myArray is array;\nfor (var item in definition.myArray)\n{\n    annotation { \"Name\" : \"Selection\", \"Filter\" : EntityType.FACE, \"MaxNumberOfPicks\" : 1 }\n    item.selection is Query;\n}"),
            ("Part Studio reference parameter", "annotation { \"Name\" : \"My Part Studio\" }\ndefinition.myPartStudio is PartStudioData;"),
            ("Variable Studio reference parameter", "annotation { \"Name\" : \"My Variable Studio\" }\ndefinition.myVariableStudio is VariableStudioReference;"),
            ("Image reference parameter", "annotation { \"Name\" : \"My image\" }\ndefinition.myImage is ImageData;"),
            ("CSV reference parameter", "annotation { \"Name\" : \"My CSV\" }\ndefinition.myCsv is TableData;"),
            ("JSON reference parameter", "annotation { \"Name\" : \"My JSON\" }\ndefinition.myJson is JsonData;"),
            ("Parameter group", "annotation { \"Group Name\" : \"My group\", \"Collapsed By Default\" : false }\n{\n}"),
        ],
    ),
    (
        "Query functions",
        "fs-snip-q",
        &[
            ("qEverything", "qEverything(EntityType.BODY)"),
            ("qCreatedBy", "qCreatedBy(id + \"extrude1\", EntityType.FACE)"),
            ("qBodyType", "qBodyType(qEverything(EntityType.BODY), BodyType.SOLID)"),
            ("qGeometry", "qGeometry(qEverything(EntityType.FACE), GeometryType.PLANE)"),
            ("qSketchRegion", "qSketchRegion(id + \"sketch1\")"),
            ("qCapEntity", "qCapEntity(id + \"extrude1\", CapType.START, EntityType.FACE)"),
            ("qContainsPoint", "qContainsPoint(qEverything(EntityType.BODY), vector(0, 0, 0) * meter)"),
            ("qIntersectsPlane", "qIntersectsPlane(qEverything(EntityType.EDGE), plane(vector(0, 0, 0) * meter, vector(0, 0, 1)))"),
            ("qAdjacent", "qAdjacent(query, AdjacencyType.EDGE, EntityType.FACE)"),
            ("qUnion", "qUnion([query1, query2])"),
            ("qIntersection", "qIntersection([query1, query2])"),
            ("qSubtraction", "qSubtraction(query1, query2)"),
            ("evaluateQuery", "evaluateQuery(context, query)"),
        ],
    ),
    (
        "Evaluate functions",
        "fs-snip-e",
        &[
            ("evVertexPoint", "evVertexPoint(context, { \"vertex\" : query })"),
            ("evLine", "evLine(context, { \"edge\" : query })"),
            ("evAxis", "evAxis(context, { \"axis\" : query })"),
            ("evPlane", "evPlane(context, { \"face\" : query })"),
            ("evOwnerSketchPlane", "evOwnerSketchPlane(context, { \"entity\" : query })"),
            ("evEdgeTangentLine", "evEdgeTangentLine(context, { \"edge\" : query, \"parameter\" : 0.5 })"),
            ("evFaceTangentPlane", "evFaceTangentPlane(context, { \"face\" : query, \"parameter\" : vector(0.5, 0.5) })"),
            ("evDistance", "evDistance(context, { \"side0\" : query1, \"side1\" : query2 })"),
            ("evLength", "evLength(context, { \"entities\" : query })"),
            ("evArea", "evArea(context, { \"entities\" : query })"),
            ("evVolume", "evVolume(context, { \"entities\" : query })"),
            ("evApproximateCentroid", "evApproximateCentroid(context, { \"entities\" : query })"),
            ("evApproximateMassProperties", "evApproximateMassProperties(context, { \"entities\" : query, \"density\" : 1 * kilogram / meter ^ 3 })"),
            ("evBox3d", "evBox3d(context, { \"topology\" : query })"),
        ],
    ),
    (
        "Math functions",
        "fs-snip-math",
        &[
            ("vector", "vector(0, 0, 0)"),
            ("line", "line(vector(0, 0, 0) * meter, vector(0, 0, 1))"),
            ("plane", "plane(vector(0, 0, 0) * meter, vector(0, 0, 1))"),
            ("coordSystem", "coordSystem(vector(0, 0, 0) * meter, vector(1, 0, 0), vector(0, 0, 1))"),
            ("transform", "transform(vector(0, 0, 0) * meter)"),
            ("rotationAround", "rotationAround(line(vector(0, 0, 0) * meter, vector(0, 0, 1)), 90 * degree)"),
            ("scaleUniformly", "scaleUniformly(2)"),
            ("fromWorld", "fromWorld(cSys)"),
            ("toWorld", "toWorld(cSys)"),
        ],
    ),
    (
        "Sketch functions",
        "fs-snip-sketch",
        &[
            ("Sketch", "var sketch1 = newSketch(context, id + \"sketch1\", {\n        \"sketchPlane\" : qCreatedBy(makeId(\"Top\"), EntityType.FACE)\n});\n// Create sketch entities here\nskSolve(sketch1);"),
            ("skLineSegment", "skLineSegment(sketch1, \"line1\", {\n        \"start\" : vector(0, 0) * inch,\n        \"end\" : vector(1, 1) * inch\n});"),
            ("skCircle", "skCircle(sketch1, \"circle1\", {\n        \"center\" : vector(0, 0) * inch,\n        \"radius\" : 1 * inch\n});"),
            ("skEllipse", "skEllipse(sketch1, \"ellipse1\", {\n        \"center\" : vector(0, 0) * inch,\n        \"majorRadius\" : 2 * inch,\n        \"minorRadius\" : 1 * inch\n});"),
            ("skArc", "skArc(sketch1, \"arc1\", {\n        \"start\" : vector(1, 0) * inch,\n        \"mid\" : vector(0, 1) * inch,\n        \"end\" : vector(-1, 0) * inch\n});"),
            ("skEllipticalArc", "skEllipticalArc(sketch1, \"ellipticalArc1\", {\n        \"center\" : vector(0, 0) * inch,\n        \"majorAxis\" : vector(1, 0),\n        \"majorRadius\" : 2 * inch,\n        \"minorRadius\" : 1 * inch,\n        \"startParameter\" : 0,\n        \"endParameter\" : 0.5\n});"),
            ("skFitSpline", "skFitSpline(sketch1, \"spline1\", {\n        \"points\" : [\n            vector(0, 0) * inch,\n            vector(1, 1) * inch,\n            vector(2, 0) * inch\n        ]\n});"),
            ("skRegularPolygon", "skRegularPolygon(sketch1, \"polygon1\", {\n        \"center\" : vector(0, 0) * inch,\n        \"firstVertex\" : vector(1, 0) * inch,\n        \"sides\" : 6\n});"),
            ("skPolyline", "skPolyline(sketch1, \"polyline1\", {\n        \"points\" : [\n            vector(0, 0) * inch,\n            vector(1, 0) * inch,\n            vector(1, 1) * inch\n        ]\n});"),
        ],
    ),
    (
        "Operation functions",
        "fs-snip-op",
        &[
            ("fCuboid", "fCuboid(context, id + \"cuboid1\", {\n        \"corner1\" : vector(0, 0, 0) * inch,\n        \"corner2\" : vector(1, 1, 1) * inch\n});"),
            ("fCylinder", "fCylinder(context, id + \"cylinder1\", {\n        \"topCenter\" : vector(0, 0, 1) * inch,\n        \"bottomCenter\" : vector(0, 0, 0) * inch,\n        \"radius\" : 0.5 * inch\n});"),
            ("fSphere", "fSphere(context, id + \"sphere1\", {\n        \"center\" : vector(0, 0, 0) * inch,\n        \"radius\" : 1 * inch\n});"),
            ("opExtrude", "opExtrude(context, id + \"extrude1\", {\n        \"entities\" : qSketchRegion(id + \"sketch1\"),\n        \"direction\" : evOwnerSketchPlane(context, { \"entity\" : qSketchRegion(id + \"sketch1\") }).normal,\n        \"endBound\" : BoundingType.BLIND,\n        \"endDepth\" : 1 * inch\n});"),
            ("opRevolve", "opRevolve(context, id + \"revolve1\", {\n        \"entities\" : qSketchRegion(id + \"sketch1\"),\n        \"axis\" : line(vector(0, 0, 0) * inch, vector(0, 0, 1)),\n        \"angleForward\" : 360 * degree\n});"),
            ("opThicken", "opThicken(context, id + \"thicken1\", {\n        \"entities\" : query,\n        \"thickness1\" : 0.1 * inch,\n        \"thickness2\" : 0 * inch\n});"),
            ("opTransform", "opTransform(context, id + \"transform1\", {\n        \"bodies\" : query,\n        \"transform\" : transform(vector(1, 0, 0) * inch)\n});"),
            ("opPattern", "opPattern(context, id + \"pattern1\", {\n        \"entities\" : query,\n        \"transforms\" : [transform(vector(1, 0, 0) * inch)],\n        \"instanceNames\" : [\"1\"]\n});"),
            ("opPlane", "opPlane(context, id + \"plane1\", {\n        \"plane\" : plane(vector(0, 0, 0) * inch, vector(0, 0, 1))\n});"),
            ("opDeleteBodies", "opDeleteBodies(context, id + \"deleteBodies1\", {\n        \"entities\" : query\n});"),
        ],
    ),
];

/// Where `new` stops differing from `old` (a byte offset in `new`, on a character boundary): the end of the text that
/// replaced the old one's, or where removed text was.
fn changed_end(old: &str, new: &str) -> usize {
    let prefix = old.char_indices().zip(new.chars()).take_while(|((_, a), b)| a == b).map(|((i, a), _)| i + a.len_utf8()).last().unwrap_or(0);
    let room = old.len().min(new.len()) - prefix;
    let suffix = old.bytes().rev().zip(new.bytes().rev()).take(room).take_while(|(a, b)| a == b).count();
    let mut end = new.len() - suffix;
    while !new.is_char_boundary(end) {
        end += 1;
    }
    end.max(prefix)
}

/// A new Feature Studio (live document/70).
pub const FS_TEMPLATE: &str = noshape_ops::docedit::FS_TEMPLATE;

/// "New feature" (live document/72, dom/feature-studio-template-and-error.txt).
/// New feature's template as Ace's snippet: the name, the constant, then each comment (live studios 2334 / 2337).
pub(crate) fn new_feature_snippet() -> String {
    NEW_FEATURE
        .replacen("\"My Feature\"", "\"${1:My Feature}\"", 1)
        .replacen("myFeature", "${2:myFeature}", 1)
        .replacen("// Define the parameters of the feature type", "${3:// Define the parameters of the feature type}", 1)
        .replacen("// Define the function's action", "${4:// Define the function's action}", 1)
        + "$0"
}

pub(crate) const NEW_FEATURE: &str = "annotation { \"Feature Type Name\" : \"My Feature\", \"Feature Type Description\" : \"\" }\nexport const myFeature = defineFeature(function(context is Context, id is Id, definition is map)\n    precondition\n    {\n        // Define the parameters of the feature type\n    }\n    {\n        // Define the function's action\n    });\n";

/// A notice of a Feature Studio (FeatureScript notices panel, editor squiggles).
#[derive(Clone, Debug)]
pub struct Notice {
    /// 1-based; 0: no location.
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub error: bool,
    /// An info notice (ⓘ, e.g. "Variable m set but not used").
    pub info: bool,
}

/// Ace's notice tooltip (live document/fs-gutter-tooltip): `#f5f5f5`, 1 px
/// `#dadada`, a row per notice with its icon and the message in the code font.
/// Where from the pointer the messages of a line open, across and down.
const NOTE_AT: (f32, f32) = (6., 14.);
/// The same for the list of places been to.
const HISTORY_AT: (f32, f32) = (-24., 14.);

fn ace_tooltip(notes: &[(gpui_kit::base::input::DiagnosticSeverity, SharedString)], cx: &App) -> Div {
    let rows = notes.iter().map(|(severity, message)| {
        h_flex()
            .h(noshape_ui::item_height(23.))
            .gap(px(noshape_ui::icon_gap(7.)))
            .child(crate::assets::icon(gutter_icon(*severity), 14., cx))
            .child(message.clone())
    });
    v_flex()
        .pl(noshape_ui::room(18.))
        .pr(noshape_ui::room(6.))
        .bg(noshape_ui::role::surface_quiet())
        .border_1()
        .border_color(noshape_ui::role::typing_tip_line())
        .shadow(noshape_ui::aslant_shadow(1., 3., 0.15))
        .map(noshape_ui::page_card)
        .text_size(noshape_ui::text_step(13.))
        .font_family(cx.theme().mono_font_family.clone())
        .text_color(noshape_ui::role::text_primary())
        .whitespace_nowrap()
        .children(rows)
}

/// The tooltip of a gutter marker: [`ace_tooltip`] beside the pointer.
struct GutterTooltip {
    at: Point<Pixels>,
    notes: Vec<(gpui_kit::base::input::DiagnosticSeverity, SharedString)>,
}

impl Render for GutterTooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        anchored().position(self.at + point(px(NOTE_AT.0), px(NOTE_AT.1))).snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(ace_tooltip(&self.notes, cx))
    }
}

/// The icon of an editor notice: an error is Ace's red square with a white × (live tools-1119 fsac-err), the
/// others the notices panel's.
fn gutter_icon(severity: gpui_kit::base::input::DiagnosticSeverity) -> &'static str {
    use gpui_kit::base::input::DiagnosticSeverity as S;
    match severity {
        S::Error => "fs-gutter-error",
        S::Info | S::Hint => crate::fs_notices::notice_icon(false, true),
        _ => crate::fs_notices::notice_icon(false, false),
    }
}

/// Ace's gutter marker (live document/fs-gutter-*): the notice icon, 13 px,
/// with the messages it stands for as Ace's tooltip.
pub fn gutter_marker(index: usize, severity: gpui_kit::base::input::DiagnosticSeverity, notes: &[(gpui_kit::base::input::DiagnosticSeverity, SharedString)], cx: &App) -> AnyElement {
    let notes = notes.to_vec();
    div()
        .id(("fs-gutter-marker", index))
        .pl(noshape_ui::code_side())
        .child(crate::assets::icon(gutter_icon(severity), 13., cx))
        .tooltip(move |window, cx| {
            let (at, notes) = (window.mouse_position(), notes.clone());
            cx.new(|_| GutterTooltip { at, notes }).into()
        })
        .into_any_element()
}

/// Characters Ace's squiggle covers from a notice's 0-based column: the
/// identifier or number starting there (live fs-squiggles-zoom8x: `f`, `x`,
/// `undefinedThing`), else one character.
fn squiggle_len(line: &str, column: usize) -> usize {
    let word = line.chars().skip(column).take_while(|c| c.is_alphanumeric() || *c == '_').count();
    word.max(1)
}

/// Where a notice's squiggle ends: past the token ([`squiggle_len`]), or for
/// "Function f with n argument(s) not found" past the whole call, its
/// arguments and closing parenthesis included, across lines (live qa5 FS2:
/// the wavy underline spans `fCuboidX(...)`).
fn squiggle_end(lines: &[&str], at: Position, message: &str) -> Position {
    let line = lines.get(at.line as usize).copied().unwrap_or("");
    let token = Position { line: at.line, character: at.character + squiggle_len(line, at.character as usize) as u32 };
    if !(message.starts_with("Function ") && message.ends_with("argument(s) not found")) {
        return token;
    }
    let (mut depth, mut row, mut col) = (0usize, token.line as usize, token.character as usize);
    while let Some(text) = lines.get(row) {
        for (i, c) in text.chars().enumerate().skip(col) {
            match c {
                '(' => depth += 1,
                ')' if depth > 1 => depth -= 1,
                ')' if depth == 1 => return Position { line: row as u32, character: i as u32 + 1 },
                c if depth == 0 && !c.is_whitespace() => return token,
                _ => {}
            }
        }
        row += 1;
        col = 0;
    }
    token
}

/// **Compile hook**: the notices of a Feature Studio's source, its imports of
/// the document's other tabs resolved (`imports`: live's editor resolves them;
/// FS-EDITOR-IMPORT-NOTICES). Called on every save for the editor and on
/// demand by the notices panel.
pub fn studio_notices(imports: &noshape_model::custom::DocImports, tab: TabId, src: &str) -> Vec<Notice> {
    noshape_model::custom::compile_with_imports(imports, tab, src)
        .diagnostics
        .iter()
        .map(|d| Notice { line: d.line, column: d.column, message: d.message.clone(), error: d.severity == Severity::Error, info: d.severity == Severity::Info })
        .collect()
}

/// Character column of `name` (as a whole word) in `line`.
fn column_of(line: &str, name: &str) -> usize {
    let is_id = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(i) = line[from..].find(name).map(|i| i + from) {
        let before = line[..i].chars().next_back();
        let after = line[i + name.len()..].chars().next();
        if !before.is_some_and(is_id) && !after.is_some_and(is_id) {
            return line[..i].chars().count();
        }
        from = i + name.len();
    }
    0
}

/// Where `name` is defined in a studio's text: a top-level or nested
/// `function` / `predicate` / `const` / `enum` / `type` / `operator`
/// declaration (the first one), at the name.
/// An identifier shown as a link while Ctrl (Cmd) is held over it: its byte range, whether it is a standard library
/// symbol (an arrow after it) and where it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct CtrlLink {
    pub range: std::ops::Range<usize>,
    pub std: bool,
    pub name: String,
    pub bounds: Bounds<Pixels>,
}

/// The identifier around byte `at` of `src` that Ctrl+click would follow: its range, its name and whether it is std's
/// (not one in an import line, a string or a comment; one this studio or std defines).
fn link_at(src: &str, at: usize) -> Option<(std::ops::Range<usize>, String, bool)> {
    let is_id = |c: char| c.is_alphanumeric() || c == '_';
    let line_start = src[..at.min(src.len())].rfind('\n').map_or(0, |i| i + 1);
    let line_end = src[line_start..].find('\n').map_or(src.len(), |i| line_start + i);
    let line = &src[line_start..line_end];
    let col = at - line_start;
    let start = line[..col].char_indices().rev().take_while(|(_, c)| is_id(*c)).last().map_or(col, |(i, _)| i);
    let end = line[col..].char_indices().find(|(_, c)| !is_id(*c)).map_or(line.len(), |(i, _)| col + i);
    let name = &line[start..end];
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) || line.trim_start().starts_with("import") {
        return None;
    }
    let before = &line[..start];
    if before.contains("//") || before.matches('"').count() % 2 == 1 {
        return None;
    }
    let std = match definition_of(src, name) {
        Some(_) => false,
        None => crate::std_source::std_definition(name).is_some(),
    };
    (std || definition_of(src, name).is_some()).then(|| (line_start + start..line_start + end, name.to_string(), std))
}

fn definition_of(src: &str, name: &str) -> Option<Position> {
    for (i, l) in src.lines().enumerate() {
        let t = l.trim_start();
        let t = t.strip_prefix("export ").unwrap_or(t);
        let decl = ["function ", "predicate ", "const ", "enum ", "type "].iter().find_map(|k| t.strip_prefix(k));
        let Some(rest) = decl else { continue };
        let declared: String = rest.trim_start().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if declared == name {
            return Some(Position { line: i as u32, character: column_of(l, name) as u32 });
        }
    }
    None
}

/// The editor as the ui-parity state records it: the caret (line, column from 0), its line, the line count, whether
/// the text is the committed one, the notices, the autocomplete list's rows while it is open.
pub struct FsUiState {
    pub caret: (u32, u32),
    pub line: String,
    pub lines: usize,
    /// None where there is no Commit (a version: live fs-view-version).
    pub committed: Option<bool>,
    /// Edits not yet saved into the document (the toolbar's Undo already undoes them).
    pub unsaved: bool,
    pub notices: usize,
    /// The gutter's marked rows: one per line holding notices (live's markers fill rows 1..N, behaviours 1683), and
    /// a squiggle's tooltip while it shows.
    pub notice_lines: usize,
    pub completion: Option<Vec<String>>,
    /// Each row's kind at its right ("snippet", "keyword", "function"…).
    pub completion_kinds: Option<Vec<String>>,
}

pub struct FeatureStudioView {
    tab: TabId,
    doc: Entity<DocModel>,
    editor: Entity<EditorState>,
    /// Text as last saved to / loaded from the document.
    synced: String,
    /// Notices of the text (`studio_notices`), counted at once (live's recorder reads 1 right after the typing).
    notices: Vec<Notice>,
    /// The notices drawn in the editor (squiggles, gutter marks): a new error waits for [`ERROR_DELAY`].
    shown: Vec<Notice>,
    save_task: Option<Task<()>>,
    /// The typed text's check ([`CHECK_DELAY`]).
    check_task: Option<Task<()>>,
    /// Typed less than [`ERROR_DELAY`] ago: a check shows no error that isn't showing already.
    quiet: bool,
    error_task: Option<Task<()>>,
    compile_task: Option<Task<()>>,
    /// The text of the running compile, or of the last one (its notices in `notices`).
    checked: Option<String>,
    /// Module outline popover: its "Search symbols…" field.
    outline: Option<Entity<InputState>>,
    /// Places visited by jumps (back / forward), oldest first.
    nav: Vec<NavEntry>,
    /// The caret before the last click in the code (a ctrl+click records it).
    caret_before_click: Option<Position>,
    nav_at: usize,
    focus: FocusHandle,
    /// The toolbar's Import panel and the button's bounds (it hangs under it).
    import_panel: Option<(Entity<crate::fs_import::ImportPanel>, Subscription)>,
    import_anchor: BoundsCell,
    /// The toolbar's fit-to-width stage and its measurements (see
    /// `toolbar_stage`).
    tb: ToolbarFit,
    /// The Module outline button's bounds (its popover hangs under it).
    outline_anchor: BoundsCell,
    /// The pointer over the code (the diagnostic tooltip follows it).
    hover_at: Option<Point<Pixels>>,
    /// The pointer over the code, for the Ctrl link.
    pointer: Option<Point<Pixels>>,
    /// Ctrl (Cmd) held over a defined identifier: its link (live2 manual-4).
    pub ctrl_link: Option<CtrlLink>,
    /// The toolbar as a cached view (see `render`).
    toolbar: Option<Entity<crate::cached_slice::Slice<FeatureStudioView>>>,
    /// Onshape Labs › FeatureScript Co-complete switch for this session (live:
    /// a new session takes the account's checkbox; the AI service itself is
    /// cloud-only and not built, so the switch does nothing else).
    co_complete: bool,
    /// The pointer is over the profile's total badge (its sentence and heading show).
    badge_hover: bool,
    /// Ace's bracket boxes (live FEEL-FS-BRACKET-MATCH): the collection and the caret / text length it was made for.
    bracket_box: Option<(gpui_kit::component::input::RangeDecorationCollection, (usize, usize))>,
    /// Ace's snippet markers on the open snippet's placeholders, and the ranges they were drawn for.
    snippet_boxes: Option<(gpui_kit::component::input::RangeDecorationCollection, Vec<std::ops::Range<usize>>)>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<FeatureStudioEvent> for FeatureStudioView {}

impl Focusable for FeatureStudioView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl FeatureStudioView {
    /// The ui-parity state of the editor (tests/ui-parity/README.md "Feature Studio").
    pub fn ui_state(&self, cx: &App) -> FsUiState {
        let ed = self.editor.read(cx);
        let text = ed.value().to_string();
        let caret = ed.cursor_position();
        let menu = ed.completion_menu_state();
        // Committed: the text Part Studios use (Onshape saves as you type, applies on Commit).
        let committed = match self.doc.read(cx).session.doc.tab(self.tab).map(|t| &t.content) {
            _ if self.doc.read(cx).session.viewing_version().is_some() => None,
            Some(TabContent::FeatureStudio(f)) => Some(text == f.source),
            _ => Some(true),
        };
        // Lines as the editor shows them (a trailing newline starts an empty last line).
        FsUiState {
            caret: (caret.line, caret.character),
            line: text.split('\n').nth(caret.line as usize).unwrap_or("").to_string(),
            lines: text.split('\n').count(),
            committed,
            unsaved: text != self.synced,
            notices: self.notices.len(),
            // Live's reader counts the marked gutter cells and Ace's squiggle tooltip, which reuses their class (live2
            // fs-squiggle-hover-gutter: 1 → 2 while hovering uipUnknown).
            notice_lines: self.shown.iter().filter(|n| n.line > 0).map(|n| n.line).collect::<std::collections::BTreeSet<_>>().len()
                + usize::from(self.hover_at.is_some() && ed.hovered_diagnostic().is_some()),
            // The rows Ace draws: the 8 shown and the next (live fs-ac-fn-std-list reads 9 of 11).
            completion: menu.open.then(|| menu.items.iter().take(ACE_DRAWN_ROWS).map(|i| i.label.clone()).collect()),
            completion_kinds: menu.open.then(|| menu.items.iter().take(ACE_DRAWN_ROWS).map(|i| i.detail.clone().unwrap_or_default()).collect()),
        }
    }

    /// Where a ui-parity target in the code shows (tests/ui-parity/README.md "Feature Studio"): `code` the middle of a
    /// text's `nth` occurrence; `gutter`, `fold`, `heat` a line's number cell, fold arrow and profile bar (a line
    /// number, or the first line holding that text). `None`: not an editor target.
    pub fn ui_target_point(&self, t: &serde_json::Value, cx: &App) -> Option<Result<Point<Pixels>, String>> {
        let ed = self.editor.read(cx);
        let text = ed.value().to_string();
        // The autocomplete's rows by their caption.
        if let Some(row) = t.get("list_row").and_then(|v| v.as_str()).filter(|_| ed.completion_menu_state().open) {
            let rows = gpui_kit::component::input::COMPLETION_ROW_BOUNDS.lock().map(|r| r.clone()).unwrap_or_default();
            return Some(rows.iter().find(|(l, _)| l.as_ref() == row).map(|(_, b)| b.center()).ok_or_else(|| format!("list_row:{row} is not shown")));
        }
        if let Some(code) = t.get("code").and_then(|v| v.as_str()) {
            let nth = t.get("nth").and_then(|v| v.as_u64()).unwrap_or(1).max(1) as usize;
            let at = text.match_indices(code).nth(nth - 1).map(|(i, _)| i);
            return Some(at.and_then(|i| ed.range_to_bounds(&(i..i + code.len()))).map(|b| b.center()).ok_or_else(|| format!("code:{code} is not shown")));
        }
        // A word of the code (live's recorder: ace_word, the nth whole word so spelled, at its middle; qa UIS-EMPTY-NON-PS).
        if let Some(word) = t.get("ace_word").and_then(|v| v.as_str()) {
            let nth = t.get("nth").and_then(|v| v.as_u64()).unwrap_or(1).max(1) as usize;
            let is_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            let at = text.match_indices(word).filter(|(i, _)| !is_word(text[..*i].chars().next_back()) && !is_word(text[i + word.len()..].chars().next())).nth(nth - 1).map(|(i, _)| i);
            return Some(at.and_then(|i| ed.range_to_bounds(&(i..i + word.len()))).map(|b| b.center()).ok_or_else(|| format!("ace_word:{word} is not shown")));
        }
        let (key, spec) = ["gutter", "fold", "heat"].into_iter().find_map(|k| t.get(k).map(|v| (k, v)))?;
        let lines: Vec<&str> = text.split('\n').collect();
        let line = match (spec.as_u64(), spec.as_str()) {
            (Some(n), _) => (n as usize).checked_sub(1).filter(|i| *i < lines.len()),
            (_, Some(s)) => lines.iter().position(|l| l.contains(s)),
            _ => None,
        };
        let Some(line) = line else { return Some(Err(format!("{key}:{spec} is no line"))) };
        if key == "heat" {
            return Some(crate::ui_script::bounds_of(&format!("heat:{}", line + 1)).map(|b| b.center()).ok_or_else(|| format!("heat:{spec} is not shown")));
        }
        let start: usize = lines[..line].iter().map(|l| l.len() + 1).sum();
        let (Some(at), Some(text_box)) = (ed.range_to_bounds(&(start..start)), ed.text_bounds()) else { return Some(Err(format!("{key}:{spec} is not shown"))) };
        // The gutter: the numbers, then the fold column, a margin and the gap to the text (`CodeGutterMetrics`).
        let m = cx.try_global::<gpui_kit::base::input::CodeGutterMetrics>();
        let (fold_w, margin, gap) = m.map_or((noshape_ui::text_line(14.), px(0.), noshape_ui::spaced(4.)), |m| (m.fold_width, m.right_margin, m.text_gap));
        let fold_right = at.left() - gap - margin;
        let x = if key == "fold" { fold_right - fold_w / 2. } else { (text_box.left() + fold_right - fold_w) / 2. };
        Some(Ok(point(x, at.center().y)))
    }

    /// Typed text not yet saved, its notices not yet compiled, or a new error waiting to be drawn (the ui-parity
    /// driver waits for them, as live's notices and gutter marks follow the text by the time its recorder reads them).
    pub fn ui_busy(&self) -> bool {
        let unshown = |n: &Notice| n.error && !self.shown.iter().any(|o| o.error && o.line == n.line && o.message == n.message);
        self.save_task.is_some() || self.compile_task.is_some() || (self.error_task.is_some() && self.notices.iter().any(unshown))
    }

    /// Every toolbar control repainted (a cached slice): the ui-parity driver's marks.
    pub fn ui_redraw(&mut self, cx: &mut Context<Self>) {
        if let Some(t) = &self.toolbar {
            t.update(cx, |_, cx| cx.notify());
        }
        cx.notify();
    }

    pub fn new(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let source = text_of(&doc, tab, cx).unwrap_or_default();
        let editor = cx.new(|cx| {
            let mut st = EditorState::new(window, cx)
                .language("featurescript")
                .line_number(true)
                // Ace wraps a long line at the editor's edge, its continuation without a number (live workflows-1123 12 s9).
                .soft_wrap(true)
                .tab_size(TabSize { tab_size: 4, hard_tabs: false })
                // Live's editor doesn't close brackets as you type (fs-auto-close-paren: "f(", fs-enter-indent).
                .auto_close(false)
                .default_value(source.clone());
            // Our Onshape menu replaces the kit's (see `symbol_menu`).
            st.set_context_menu_enabled(false);
            st.set_highlighter_factory(Rc::new(move |_| Some(Box::new(ScriptHighlighter { tab, ..Default::default() }) as Box<dyn InputHighlighter>)), cx);
            // std's completions in Ace's list (live qa-fsc-A-list).
            st.lsp_mut().completion_provider = Some(Rc::new(crate::fs_complete::Completions::default()));
            st.lsp_mut().completion_menu.ace = true;
            st.lsp_mut().completion_menu.max_width = noshape_ui::text_width(300.);
            st
        });
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&editor, window, |this: &mut Self, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::Change) {
                this.schedule_save(window, cx);
                if this.uncommitted(cx) && !this.saved_uncommitted(cx) {
                    cx.emit(FeatureStudioEvent::Edited);
                }
            } else if matches!(ev, InputEvent::Blur) {
                this.save(cx);
            }
        }));
        subs.push(cx.observe(&editor, |this: &mut Self, _, cx| {
            this.update_bracket_box(cx);
            this.update_snippet_boxes(cx);
        }));
        subs.push(cx.subscribe_in(&doc, window, |this: &mut Self, _, ev: &DocEvent, window, cx| match ev {
            DocEvent::TabChanged(t) if *t == this.tab => this.sync_from_doc(window, cx),
            DocEvent::Reloaded | DocEvent::TabsChanged => this.sync_from_doc(window, cx),
            _ => {}
        }));
        let mut this = Self { tab, doc, editor, synced: source.clone(), notices: Vec::new(), shown: Vec::new(), save_task: None, check_task: None, quiet: false, error_task: None, compile_task: None, checked: None, outline: None, nav: Vec::new(), caret_before_click: None, nav_at: 0, focus: cx.focus_handle(), import_panel: None, import_anchor: Default::default(), tb: ToolbarFit::default(), outline_anchor: Default::default(), hover_at: None, pointer: None, ctrl_link: None, toolbar: None, co_complete: { let p = crate::preferences_window::ListPrefs::load(); p.labs && p.labs_co_complete }, badge_hover: false, bracket_box: None, snippet_boxes: None, _subs: subs };
        this.recompile(source, cx);
        // std's names, read for the completion list off the UI thread before the first key needs them.
        cx.background_spawn(async {
            crate::fs_complete::index();
        })
        .detach();
        this
    }

    pub fn editor_focus(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).focus_handle(cx)
    }

    fn read_only(&self, cx: &App) -> bool {
        self.doc.read(cx).session.read_only()
    }

    /// A Feature Studio just made with + › Create Feature Studio: the caret after its starting text, the keyboard
    /// in the code (live doc-plus-create-feature-studio: caret [3, 0]; an existing studio opens at the top).
    pub fn start_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |e, cx| {
            let n = e.value().len();
            e.set_selected_range(n..n, cx);
            e.focus(window, cx);
        });
        cx.notify();
    }

    /// One of Ace's line commands on the selection, as one undo step.
    fn line_op(&mut self, op: crate::fs_lines::LineOp, window: &mut Window, cx: &mut Context<Self>) {
        let (text, sel) = (self.editor.read(cx).value().to_string(), self.editor.read(cx).selected_range());
        self.apply_edit(crate::fs_lines::apply(&text, sel, op), window, cx);
    }

    /// Ace's Find next / previous: the search box's last text (else the selection, else the word at the caret) from
    /// the caret on, wrapping; the match selected.
    fn find_next(&mut self, back: bool, cx: &mut Context<Self>) {
        self.editor.update(cx, |e, cx| {
            let text = e.value().to_string();
            let sel = e.selected_range();
            let word = |at: usize| {
                let is_w = |c: char| c.is_alphanumeric() || c == '_';
                let a = text[..at].rfind(|c: char| !is_w(c)).map_or(0, |i| i + 1);
                let b = text[at..].find(|c: char| !is_w(c)).map_or(text.len(), |i| at + i);
                text[a..b].to_string()
            };
            let query = Some(e.search_session().query.clone()).filter(|q| !q.is_empty()).or_else(|| (!sel.is_empty()).then(|| text[sel.clone()].to_string())).unwrap_or_else(|| word(sel.start));
            let Some(found) = crate::fs_lines::find_from(&text, &query, if back { sel.start } else { sel.end }, back) else { return };
            e.set_selected_range(found, cx);
        });
        cx.notify();
    }

    /// An edit of the text as one undo step, then the selection `edit.sel`.
    fn apply_edit(&mut self, edit: Option<crate::fs_lines::LineEdit>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = edit.filter(|_| !self.read_only(cx)) else { return };
        self.editor.update(cx, |e, cx| {
            e.set_selected_range(edit.range, cx);
            e.replace(edit.text, window, cx);
            e.set_selected_range(edit.sel, cx);
        });
    }

    /// Alt+K / Alt+Shift+K (Ace's selectOrFindNext): with nothing selected, the word at the caret; else the next /
    /// previous occurrence of the selection.
    fn select_or_find(&mut self, back: bool, cx: &mut Context<Self>) {
        let sel = self.editor.read(cx).selected_range();
        if !sel.is_empty() {
            let text = self.editor.read(cx).value().to_string();
            let found = crate::fs_lines::find_from(&text, &text[sel.clone()], if back { sel.start } else { sel.end }, back);
            self.editor.update(cx, |e, cx| e.set_selected_range(found.unwrap_or(sel), cx));
            return;
        }
        self.editor.update(cx, |e, cx| {
            let text = e.value().to_string();
            let is_w = |c: char| c.is_alphanumeric() || c == '_';
            let a = text[..sel.start].rfind(|c: char| !is_w(c)).map_or(0, |i| i + 1);
            let b = text[sel.start..].find(|c: char| !is_w(c)).map_or(text.len(), |i| sel.start + i);
            e.set_selected_range(a..b, cx);
        });
    }

    /// Ace's bracket highlight: with the caret beside a bracket (the one before it first), both it and its partner
    /// framed 1 px rgb(192, 192, 192) (live FEEL-FS-BRACKET-MATCH), with a selection too (live fsm-1 f4: `import`
    /// double-clicked, its `(` and `)` framed).
    fn update_bracket_box(&mut self, cx: &mut Context<Self>) {
        let (caret, len) = {
            let e = self.editor.read(cx);
            (e.cursor(), e.text().len())
        };
        let stamp = (caret, len);
        if self.bracket_box.as_ref().is_some_and(|(_, s)| *s == stamp) {
            return;
        }
        let pair = crate::fs_lines::bracket_pair(&self.editor.read(cx).value(), caret);
        let boxes: Vec<gpui_kit::component::input::RangeDecoration> = pair
            .into_iter()
            .flat_map(|(a, b)| [a, b])
            .map(|at| gpui_kit::component::input::RangeDecoration::new(at..at + 1).with_style(gpui_kit::component::input::RangeDecorationStyle::Frame).with_color(noshape_ui::role::typing_bracket().into()))
            .collect();
        match &mut self.bracket_box {
            Some((c, s)) => {
                *s = stamp;
                c.clone().set(boxes, cx);
            }
            None => {
                let c = self.editor.update(cx, |e, cx| e.create_range_decorations_collection(boxes, cx));
                self.bracket_box = Some((c, stamp));
            }
        }
    }

    /// Ace's snippet markers (live workflow 26 New feature): each placeholder of the open snippet boxed, fill
    /// rgb(246, 242, 248) and a 1 px rgb(209, 192, 221) outline; the caret leaving them all ends the snippet.
    fn update_snippet_boxes(&mut self, cx: &mut Context<Self>) {
        use gpui_kit::component::input::{RangeDecoration, RangeDecorationStyle};
        let (stops, caret) = {
            let e = self.editor.read(cx);
            (e.snippet_stops(), e.cursor())
        };
        if !stops.is_empty() && !stops.iter().any(|r| r.start <= caret && caret <= r.end) {
            self.editor.update(cx, |e, cx| e.end_snippet(cx));
            return;
        }
        if self.snippet_boxes.as_ref().is_some_and(|(_, s)| *s == stops) || (self.snippet_boxes.is_none() && stops.is_empty()) {
            return;
        }
        let (fill, frame): (Hsla, Hsla) = (noshape_ui::role::typing_blank().into(), noshape_ui::role::typing_blank_line().into());
        let boxes: Vec<RangeDecoration> = stops
            .iter()
            .flat_map(|r| {
                [
                    RangeDecoration::new(r.clone()).with_style(RangeDecorationStyle::Fill).with_color(fill),
                    RangeDecoration::new(r.clone()).with_style(RangeDecorationStyle::Frame).with_color(frame),
                ]
            })
            .collect();
        match &mut self.snippet_boxes {
            Some((c, s)) => {
                *s = stops;
                c.clone().set(boxes, cx);
            }
            None => {
                let c = self.editor.update(cx, |e, cx| e.create_range_decorations_collection(boxes, cx));
                self.snippet_boxes = Some((c, stops));
            }
        }
    }

    /// Ctrl+\\: the caret to the bracket matching the one beside it.
    fn jump_to_matching(&mut self, cx: &mut Context<Self>) {
        self.editor.update(cx, |e, cx| {
            let at = e.selected_range().end;
            if let Some(to) = crate::fs_lines::matching_bracket(&e.value(), at) {
                e.set_selected_range(to..to, cx);
            }
        });
    }

    /// Alt+E / Alt+Shift+E (Ace's goToNextError): the caret to the next / previous notice's place, wrapping.
    fn go_to_notice(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.editor.read(cx).cursor_position();
        let here = (here.line as usize + 1, here.character as usize + 1);
        let mut places: Vec<(usize, usize)> = self.shown.iter().filter(|n| n.line > 0).map(|n| (n.line, n.column.max(1))).collect();
        places.sort();
        places.dedup();
        let next = if back { places.iter().rev().find(|p| **p < here).or(places.last()) } else { places.iter().find(|p| **p > here).or(places.first()) };
        let Some(&(line, column)) = next else { return };
        self.editor.update(cx, |e, cx| e.set_cursor_position(Position { line: (line - 1) as u32, character: (column - 1) as u32 }, window, cx));
    }

    /// Undo/redo or history browsing replaced the text.
    fn sync_from_doc(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = text_of(&self.doc, self.tab, cx) else { return };
        if src == self.synced {
            cx.notify();
            return;
        }
        self.save_task = None;
        self.synced = src.clone();
        let before = self.editor.read(cx).value().to_string();
        if before != src {
            // The caret at the end of what changed (live fs-tb-redo: an undone word leaves it where the word began).
            let at = changed_end(&before, &src);
            self.editor.update(cx, |e, cx| {
                e.set_value(src.clone(), window, cx);
                e.set_selected_range(at..at, cx);
            });
        }
        self.recompile(src, cx);
    }

    /// Profile results over the code (live dom/fs-profile.txt): the badge at
    /// the top-left and a heat bar beside each line that ran; grey while the
    /// text has uncommitted edits.
    fn render_profile(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(profile) = crate::fs_profile::result(&self.doc, cx) else { return Vec::new() };
        let stale = self.uncommitted(cx);
        let grey: Hsla = noshape_ui::role::typing_old_time().into();
        // (The heat's colours are the same in every theme, so is what is written on them; old times lie on the theme's grey.)
        let on_heat = noshape_ui::floating() && !stale;
        let (ink, soft): (Hsla, Hsla) = if on_heat { (noshape_ui::role::typing_time().into(), noshape_ui::role::typing_time_note().into()) } else { (noshape_ui::role::text_primary().into(), noshape_ui::role::text_secondary().into()) };
        let editor = self.editor.read(cx);
        let line_h = editor.line_height().unwrap_or(noshape_ui::text_line(16.));
        let scroll = editor.scroll_offset();
        let mut out = Vec::new();
        if let Some(lines) = profile.lines.get(&self.tab) {
            for (line, t) in lines {
                let top = line_h * (*line as f32 - 1.0) + scroll.y;
                if top < -noshape_ui::text_line(16.) || f32::from(top) > 4000. {
                    continue;
                }
                let ms = t.as_secs_f64() * 1000.0;
                let bg = if stale { grey } else { crate::fs_profile::heat(ms) };
                let label = crate::fs_profile::label(*t);
                out.push(
                    div()
                        .id(SharedString::from(format!("fs-prof-{line}")))
                        .map(|d| crate::ui_script::mark(d, || format!("heat:{line}")))
                        .absolute()
                        .top(top)
                        .left_0()
                        .size(noshape_ui::text_line(16.))
                        .group("fs-prof-line")
                        .child(
                            div()
                                .h_full()
                                .w(noshape_ui::text_width(8.))
                                .bg(bg)
                                .overflow_hidden()
                                .group_hover("fs-prof-line", |d| d.w(noshape_ui::text_width(40.)))
                                .child(div().invisible().group_hover("fs-prof-line", |d| d.visible()).px(noshape_ui::room(2.)).text_size(noshape_ui::text_step(11.2)).font_weight(noshape_ui::bold()).text_color(ink).whitespace_nowrap().child(label)),
                        )
                        .into_any_element(),
                );
            }
        }
        // The badge: stopwatch + total; hover adds the sentence.
        let total = crate::fs_profile::label(profile.total);
        let long = format!("{total} to fully regenerate {}", profile.studio_name);
        let bg = if stale { grey } else { crate::fs_profile::badge_heat(profile.total) };
        out.push(
            div()
                .id("fs-prof-badge")
                .map(|d| crate::ui_script::mark(d, || "profile_badge:total".into()))
                .absolute()
                .top(noshape_ui::spaced(2.))
                .left(noshape_ui::spaced(2.))
                .on_hover(cx.listener(|this, h: &bool, _, cx| {
                    if this.badge_hover != *h {
                        this.badge_hover = *h;
                        cx.notify();
                    }
                }))
                .child(
                    v_flex()
                        .min_w(noshape_ui::text_width(53.))
                        .bg(bg)
                        .rounded(px(if noshape_ui::floating() { noshape_ui::t().size.xs.radius } else { noshape_ui::t().radius.control }))
                        .shadow(noshape_ui::popup_shadow(1., 3., 0.25))
                        .child(
                            h_flex()
                                .h(noshape_ui::xs(20.))
                                .px(noshape_ui::room(4.))
                                .gap(px(noshape_ui::icon_gap(4.)))
                                .child(crate::assets::icon("regen-timer", 14., cx))
                                .child(div().text_size(noshape_ui::text_step(12.)).text_color(ink).child(total.clone()))
                                .when(self.badge_hover, |d| d.child(div().text_size(noshape_ui::text_step(12.)).text_color(ink).whitespace_nowrap().child(long.trim_start_matches(&total).to_string()))),
                        )
                        .when(self.badge_hover, |d| d.child(div().px(noshape_ui::room(6.)).pb(noshape_ui::room(4.)).text_size(noshape_ui::text_step(12.)).text_color(soft).child("Longest execution steps in this Feature Studio:"))),
                )
                .into_any_element(),
        );
        out
    }

    /// Viewing a version: the toolbar's place is the view-only bar. The document's own (live psui/q2485): "Versions
    /// are view only. Viewing V1." and (?), centred, the editing tools gone, Module outline and the back / forward
    /// arrows still at the right. std's (live std at 3095.0, dom/fs-nav-shortcuts.txt): "… Viewing 3095.0." and
    /// [Return to Main] alone.
    fn render_version_bar(&self, version: &str, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        if !crate::std_source::is_std(&self.doc.read(cx).session.path) {
            let text = format!("Versions are view only. Viewing {version}.");
            // Its ? opens help on versions, as the Part Studio's.
            let help = div()
                .id("fs-vb-help")
                .map(|d| crate::ui_script::mark(d, || "button:Versions help".into()))
                .size(noshape_ui::xs(18.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(crate::ui::glyph("help-dot", 17.8, noshape_ui::role::icon_help()))
                .on_click(|_, _, cx| noshape_app_core::help::open("Versions and workspaces", cx));
            let banner = h_flex()
                .h(noshape_ui::item_height(32.))
                .mt(noshape_ui::spaced(-4.))
                .px(noshape_ui::room(20.))
                .gap(noshape_ui::room(18.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_t_0()
                .border_color(noshape_ui::role::border_subtle())
                .rounded_b(noshape_ui::corner(10.))
                .map(noshape_ui::toolbar_notice)
                .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(text))
                .child(help);
            return crate::ui::toolbar()
                .id("fs-version-bar")
                .relative()
                .child(div().absolute().top_0().left_0().right_0().flex().justify_center().child(banner))
                .child(div().flex_1())
                .child(self.render_nav(cx))
                .border_b_1()
                .border_color(noshape_ui::bar_edge(noshape_ui::role::border_subtle()))
                .into_any_element();
        }
        let branch = {
            let s = &self.doc.read(cx).session;
            s.store.branch(s.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into())
        };
        let doc = self.doc.clone();
        let back = div()
            .id("fs-vb-return")
            .map(|d| crate::ui_script::mark(d, || format!("button:Return to {branch}")))
            .h(noshape_ui::item_height(24.))
            .px(noshape_ui::room(8.))
            .flex()
            .items_center()
            .rounded(px(noshape_ui::t().radius.control))
            .bg(pal.accent)
            .cursor_pointer()
            .text_size(noshape_ui::text_step(12.))
            .text_color(noshape_ui::role::text_on_accent())
            .map(|d| noshape_ui::page_primary(d, true, None))
            .child(format!("Return to {branch}"))
            .on_click(move |_, _, cx| {
                doc.update(cx, |d, cx| {
                    if d.session.view_microversion(None).is_ok() {
                        d.reloaded(cx);
                    }
                })
            });
        let text = format!("Versions are view only. Viewing {version}.");
        crate::ui::toolbar()
            .id("fs-version-bar")
            .justify_center()
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .mt(noshape_ui::spaced(-4.))
                    .px(noshape_ui::room(20.))
                    .gap(noshape_ui::room(10.))
                    .bg(noshape_ui::role::surface_panel())
                    .rounded_b(noshape_ui::corner(10.))
                    .map(noshape_ui::toolbar_notice)
                    .child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(text))
                    .child(back),
            )
            .border_b_1()
            .border_color(noshape_ui::bar_edge(noshape_ui::role::border_subtle()))
            .into_any_element()
    }

    /// The toolbar's right end, kept at a version too (live psui/q2485): Module outline ▾, back / forward with their
    /// lists, Line, Column.
    fn render_nav(&self, cx: &mut Context<Self>) -> Div {
        let pal = p();
        let probe = |cell: &Rc<std::cell::Cell<Bounds<Pixels>>>| {
            let c = cell.clone();
            canvas(move |b, _, _| c.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
        };
        let tool = |id: SharedString, on: bool| h_flex().id(id).relative().flex_none().h(noshape_ui::item_height(32.)).px(noshape_ui::room(6.)).gap(noshape_ui::room(2.)).rounded(px(noshape_ui::t().radius.control)).cursor_pointer().map(|d| noshape_ui::pane_tool(d, on, pal.border));
        let cell = |id: SharedString| tool(id, false);
        let pos = self.editor.read(cx).cursor_position();
        let symbols = outline_of(self.editor.read(cx));
        let icons_only = self.tb.icons_only.is_some();
        let current = symbols.iter().rev().find(|s| s.from <= pos.line as usize + 1).map(Symbol::label);
        let (can_back, can_fwd) = (self.nav_at > 0, self.nav_at + 1 < self.nav.len());
        // Kept across renders: the outline popover is placed before this
        // frame paints the button (opened by ctrl+shift+O as well).
        let out_anchor = self.outline_anchor.clone();
        h_flex()
            .flex_none()
            .child(
                // Live workflow 26: 149 px for "Module outline", growing with a symbol's name to ~204 px, then truncated.
                tool("fs-outline-btn".into(), self.outline.is_some())
                    .gap(px(noshape_ui::icon_gap(2.)))
                    .when(!icons_only, |d| d.min_w(noshape_ui::text_width(149.)))
                    .max_w(noshape_ui::text_width(204.))
                    .tooltip(crate::ui::tooltip("Module outline (cmd+shift+O / ctrl+shift+O)")).map(|d| crate::ui_script::mark(d, || "button:Module outline".into()))
                    .child(os::page_icon(os::GLYPH_OUTLINE, 20., pal.text, cx))
                    .when(!icons_only, |d| d.child(div().flex_grow(1.).flex_shrink(1.).min_w_0().truncate().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(current.unwrap_or_else(|| "Module outline".into()))))
                    .child(os::glyph(os::GLYPH_CHEVRON_DOWN, 14., pal.text))
                    .child(probe(&out_anchor))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_outline(window, cx))),
            )
            .child(div().w(noshape_ui::spaced(if icons_only { 2. } else { 10. })))
            .child(
                cell("fs-back".into())
                    .opacity(if can_back { 1. } else { 0.4 })
                    .tooltip(crate::ui::tooltip("Back reference (ctrl+[/cmd+[)")).map(|d| crate::ui_script::mark(d, || "button:Back reference".into()))
                    .child(os::glyph(os::GLYPH_ARROW_LEFT, 20., pal.text_muted))
                    .child(
                        div().id("fs-back-list").child(os::glyph(os::GLYPH_CHEVRON_DOWN, 12., pal.text_muted)).on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.open_history(true, e.position() + point(px(HISTORY_AT.0), px(HISTORY_AT.1)), window, cx);
                        })),
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.navigate(-1, window, cx))),
            )
            .child(
                cell("fs-forward".into())
                    .opacity(if can_fwd { 1. } else { 0.4 })
                    .tooltip(crate::ui::tooltip("Forward reference (ctrl+]/cmd+])")).map(|d| crate::ui_script::mark(d, || "button:Forward reference".into()))
                    .child(os::glyph(os::GLYPH_ARROW_RIGHT, 20., pal.text_muted))
                    .child(
                        div().id("fs-forward-list").child(os::glyph(os::GLYPH_CHEVRON_DOWN, 12., pal.text_muted)).on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.open_history(false, e.position() + point(px(HISTORY_AT.0), px(HISTORY_AT.1)), window, cx);
                        })),
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.navigate(1, window, cx))),
            )
            .child(div().flex_none().relative().px(noshape_ui::room(8.)).text_size(noshape_ui::text_step(14.)).text_color(pal.text).debug_selector(|| "fs-line-column".into()).child(if icons_only { format!("{}:{}", pos.line + 1, pos.character + 1) } else { format!("Line {} , Column {}", pos.line + 1, pos.character + 1) }).child(probe(&self.tb.end)))
    }

    /// The Ctrl link under the pointer (Ctrl held: `ctrl`); notifies when it changes.
    fn update_ctrl_link(&mut self, ctrl: bool, cx: &mut Context<Self>) {
        let link = self.pointer.filter(|_| ctrl).and_then(|p| {
            let e = self.editor.read(cx);
            let text = e.value().to_string();
            let (range, name, std) = link_at(&text, e.offset_for_point(p))?;
            let bounds = e.range_to_bounds(&range).filter(|b| b.contains(&p))?;
            Some(CtrlLink { range, std, name, bounds })
        });
        if link != self.ctrl_link {
            self.ctrl_link = link;
            cx.notify();
        }
    }

    /// Live2 manual-4: the identifier under the pointer as a link while Ctrl is held: white, rgb(22,81,176) with a 2 px
    /// underline, a pointer cursor, std's with an arrow after it.
    fn render_ctrl_link(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let link = self.ctrl_link.clone()?;
        let blue = noshape_ui::role::accent_fill();
        // (Not occluding: the click reaches the code under it, whose Ctrl+click follows the name.)
        let body = h_flex()
            .debug_selector(|| "fs-ctrl-link".into())
            .h(noshape_ui::text_line(16.))
            .cursor(CursorStyle::PointingHand)
            .child(div().h(noshape_ui::text_line(16.)).bg(noshape_ui::role::surface_panel()).border_b_2().border_color(blue).text_color(blue).font_family(cx.theme().mono_font_family.clone()).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(14.)).child(link.name.clone()))
            .when(link.std, |d| d.child(div().w(noshape_ui::text_width(14.)).h(noshape_ui::text_line(16.)).bg(noshape_ui::role::surface_panel()).flex().items_center().justify_center().child(crate::assets::icon("ui-arrow-up-right", 12., cx))));
        Some(deferred(anchored().position(link.bounds.origin).child(body)).with_priority(1).into_any_element())
    }

    /// Live fs-editor-feel-1122: under the underlined line, at once: `#f5f5f5`, 14 px `#333`, padding 3/4, shadow 0 1 px
    /// 2 px rgba(0,0,0,.3), no border.
    fn render_diagnostic_tooltip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.hover_at?;
        let ed = self.editor.read(cx);
        let entry = ed.hovered_diagnostic()?;
        let below = ed.range_to_bounds(&entry.range).map_or(at.y + noshape_ui::text_line(14.), |b| b.bottom());
        let tip = h_flex()
            .debug_selector(|| "fs-squiggle-tip".into())
            .gap(px(noshape_ui::icon_gap(4.)))
            .py(noshape_ui::room(3.))
            .px(noshape_ui::room(4.))
            .bg(noshape_ui::role::surface_quiet())
            .shadow(noshape_ui::control_shadow(1., 2., 0.3))
            .map(noshape_ui::page_card)
            .text_size(noshape_ui::text_step(14.))
            .line_height(noshape_ui::text_line(16.))
            .font_family(cx.theme().mono_font_family.clone())
            .text_color(noshape_ui::role::text_primary())
            .whitespace_nowrap()
            .child(crate::assets::icon(gutter_icon(entry.severity), 14., cx))
            .child(entry.message.clone());
        Some(deferred(anchored().position(point(at.x, below)).snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(tip)).with_priority(2).into_any_element())
    }

    /// Import: open or close the panel (live document/81).
    pub(crate) fn toggle_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.import_panel.take().is_some() {
            cx.notify();
            return;
        }
        let panel = cx.new(|cx| crate::fs_import::ImportPanel::new(self.doc.clone(), self.tab, self.import_anchor.clone(), window, cx));
        let sub = cx.subscribe_in(&panel, window, |this: &mut Self, _, ev: &crate::fs_import::ImportEvent, window, cx| match ev {
            crate::fs_import::ImportEvent::Insert(line) => {
                if this.read_only(cx) {
                    return;
                }
                let src = this.editor.read(cx).value().to_string();
                let new = noshape_model::custom::source::append_import(&src, line);
                this.editor.update(cx, |e, cx| e.set_value(new, window, cx));
                this.schedule_save(window, cx);
            }
            crate::fs_import::ImportEvent::Close => {
                this.import_panel = None;
                cx.notify();
            }
        });
        self.import_panel = Some((panel, sub));
        cx.notify();
    }

    /// Saved when the typing pauses: a typed run is one undo step (live 2480 at its recorder's 90 ms a key and slower;
    /// a key a second is a step each; lead 11-11).
    fn schedule_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_task = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |this: &mut Self, cx| this.save(cx));
        }));
        self.check_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_DELAY).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                let src = this.editor.read(cx).value().to_string();
                this.recompile(src, cx);
            });
        }));
        self.quiet = true;
        self.error_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ERROR_DELAY).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.quiet = false;
                this.error_task = None;
                let src = this.editor.read(cx).value().to_string();
                // The pause's check, if it was of this text: drawn now, or as it finishes (not compiled again: a long
                // studio's error would come a whole compile after the delay).
                if this.checked.as_deref() != Some(src.as_str()) {
                    this.recompile(src, cx);
                } else if this.compile_task.is_none() {
                    let notices = this.notices.clone();
                    this.take_notices(notices, cx);
                }
            });
        }));
        cx.notify();
    }

    /// Undo (`undo`) or Redo from the code: the document's, after saving what's typed.
    fn code_undo(&mut self, undo: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        cx.stop_propagation();
        self.save(cx);
        self.doc.update(cx, |d, cx| if undo { d.undo(cx) } else { d.redo(cx) });
    }

    /// Save the editor's text into the document (Onshape saves as you type;
    /// Part Studios keep using the committed source).
    fn save(&mut self, cx: &mut Context<Self>) {
        self.save_task = None;
        let src = self.editor.read(cx).value().to_string();
        if src == self.synced || self.read_only(cx) {
            return;
        }
        self.synced = src.clone();
        let tab = self.tab;
        let value = src.clone();
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab(tab, "Edit Feature Studio", cx, move |c| {
                if let TabContent::FeatureStudio(f) = c {
                    f.save(value);
                }
            });
        });
        if self.checked.as_deref() != Some(src.as_str()) {
            self.recompile(src, cx);
        }
    }

    /// Commit: apply this Feature Studio's text throughout the document.
    pub fn commit(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        let tab = self.tab;
        if !self.uncommitted(cx) {
            return;
        }
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab(tab, "Commit Feature Studio", cx, |c| {
                if let TabContent::FeatureStudio(f) = c {
                    f.commit();
                }
            });
            let _ = doc.custom_features();
        });
        crate::fs_profile::committed(&self.doc, cx);
        cx.notify();
    }

    /// Commit all: every Feature Studio with uncommitted changes.
    fn commit_all(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        commit_all(&self.doc, cx);
        cx.notify();
    }

    fn saved_uncommitted(&self, cx: &App) -> bool {
        matches!(self.doc.read(cx).session.doc.tab(self.tab).map(|t| &t.content), Some(TabContent::FeatureStudio(f)) if f.has_uncommitted())
    }

    /// The text differs from the committed one, saved or still being typed (the tab reads "*Feature Studio 1").
    pub fn uncommitted(&self, cx: &App) -> bool {
        match self.doc.read(cx).session.doc.tab(self.tab).map(|t| &t.content) {
            Some(TabContent::FeatureStudio(f)) => f.has_uncommitted() || self.editor.read(cx).value().as_ref() != f.source,
            _ => false,
        }
    }

    /// Feature Studios with uncommitted changes ("Commit all (n)").
    fn uncommitted_count(&self, cx: &App) -> usize {
        let doc = &self.doc.read(cx).session.doc;
        doc.tabs.iter().filter(|t| matches!(&t.content, TabContent::FeatureStudio(f) if f.has_uncommitted() || (t.id == self.tab && self.editor.read(cx).value().as_ref() != f.source))).count()
    }

    fn recompile(&mut self, src: String, cx: &mut Context<Self>) {
        let tab = self.tab;
        let imports = noshape_model::custom::doc_imports(&self.doc.read(cx).session.doc);
        self.checked = Some(src.clone());
        self.compile_task = Some(cx.spawn(async move |this, cx| {
            let notices = cx.background_spawn(async move { studio_notices(&imports, tab, &src) }).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.compile_task = None;
                this.take_notices(notices, cx);
            });
        }));
        cx.notify();
    }

    /// A compile's notices: counted at once, drawn (squiggles, gutter marks) unless a new error waits for
    /// [`ERROR_DELAY`].
    fn take_notices(&mut self, notices: Vec<Notice>, cx: &mut Context<Self>) {
        let shown = |n: &Notice| self.shown.iter().any(|o| o.error && o.line == n.line && o.message == n.message);
        if self.quiet && notices.iter().any(|n| n.error && !shown(n)) {
            // Counted now, drawn after ERROR_DELAY.
            self.notices = notices;
            cx.emit(FeatureStudioEvent::NoticesChanged);
            cx.notify();
            return;
        }
        // Squiggles under the reported token (hover shows the message).
        self.editor.update(cx, |e, cx| {
            let text = e.text().clone();
            let source = text.to_string();
            let lines: Vec<&str> = source.split('\n').collect();
            if let Some(set) = e.diagnostics_mut() {
                use gpui_kit::base::input::{Diagnostic, DiagnosticSeverity};
                set.reset(&text);
                for n in notices.iter().filter(|n| n.line > 0) {
                    let at = Position { line: (n.line - 1) as u32, character: n.column.saturating_sub(1) as u32 };
                    let end = squiggle_end(&lines, at, &n.message);
                    set.push(Diagnostic::new(at..end, n.message.clone()).with_severity(if n.error {
                        DiagnosticSeverity::Error
                    } else if n.info {
                        DiagnosticSeverity::Info
                    } else {
                        DiagnosticSeverity::Warning
                    }));
                }
            }
            cx.notify();
        });
        self.shown = notices.clone();
        self.notices = notices;
        cx.emit(FeatureStudioEvent::NoticesChanged);
        cx.notify();
    }

    /// Jump to a 1-based line and column, remembering where we were.
    pub fn goto_line(&mut self, line: usize, column: usize, window: &mut Window, cx: &mut Context<Self>) {
        if line == 0 {
            return;
        }
        let to = Position { line: (line - 1) as u32, character: column.saturating_sub(1) as u32 };
        let here = NavEntry::caret(self.editor.read(cx).cursor_position());
        self.jump(here, NavEntry::caret(to), window, cx);
    }

    /// Jump from `from` to `to`, both added to the reference history.
    fn jump(&mut self, from: NavEntry, to: NavEntry, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.truncate((self.nav_at + 1).min(self.nav.len()));
        if self.nav.last().is_none_or(|l| l.pos != from.pos || l.label != from.label) {
            self.nav.push(from);
        }
        let pos = to.pos;
        self.nav.push(to);
        self.nav_at = self.nav.len() - 1;
        self.move_cursor(pos, window, cx);
    }

    /// Ctrl+click (cmd+click on macOS) on a symbol: to its definition in this
    /// studio (live: the caret lands on the defined name).
    fn goto_definition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((name, _)) = self.symbol_at_cursor(cx) else { return };
        let text = self.editor.read(cx).value().to_string();
        let Some(to) = definition_of(&text, &name) else {
            // Live: a std symbol opens the std document, read-only, at its export; the caret here stays where it was
            // (fs-ed-ctrl-click-std).
            if let Some((module, line, column)) = crate::std_source::std_definition(&name) {
                if let Some(before) = self.caret_before_click.take() {
                    self.move_cursor(before, window, cx);
                }
                cx.emit(FeatureStudioEvent::OpenStd { module: module.to_string(), line, column });
            }
            return;
        };
        let here = self.editor.read(cx).cursor_position();
        // Live history: the caret before the click, the use, the definition.
        if let Some(before) = self.caret_before_click.take().filter(|b| *b != here) {
            self.nav.truncate((self.nav_at + 1).min(self.nav.len()));
            if self.nav.last().is_none_or(|l| l.pos != before) {
                self.nav.push(NavEntry::caret(before));
                self.nav_at = self.nav.len() - 1;
            }
        }
        let from = NavEntry { pos: here, label: format!("Use - {name}") };
        self.jump(from, NavEntry { pos: to, label: format!("Symbol - {name}") }, window, cx);
    }

    /// A plain click that moved the caret: Back reference returns to where it was (live fs-key-back-reference).
    fn note_click_move(&mut self, cx: &mut Context<Self>) {
        let here = self.editor.read(cx).cursor_position();
        let Some(before) = self.caret_before_click.take().filter(|b| *b != here) else { return };
        self.nav.truncate((self.nav_at + 1).min(self.nav.len()));
        if self.nav.last().is_none_or(|l| l.pos != before) {
            self.nav.push(NavEntry::caret(before));
        }
        self.nav.push(NavEntry::caret(here));
        self.nav_at = self.nav.len() - 1;
        cx.notify();
    }

    /// Back ▾ / Forward ▾: the history entries on that side, nearest first.
    fn open_history(&mut self, back: bool, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let tab = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let items: Vec<(usize, String)> = if back {
            (0..self.nav_at.min(self.nav.len())).rev().map(|i| (i, format!("{tab}: {}", self.nav[i].label))).collect()
        } else {
            (self.nav_at + 1..self.nav.len()).map(|i| (i, format!("{tab}: {}", self.nav[i].label))).collect()
        };
        if items.is_empty() {
            return;
        }
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.dropdown();
            for (i, label) in items.iter().cloned() {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(label).on_click(move |_, w, cx| {
                    v.update(cx, |this, cx| {
                        this.nav_at = i;
                        let pos = this.nav[i].pos;
                        this.move_cursor(pos, w, cx);
                    })
                }));
            }
            m
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    fn move_cursor(&mut self, to: Position, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |e, cx| {
            e.set_cursor_position(to, window, cx);
            e.focus(window, cx);
        });
        cx.notify();
    }

    fn navigate(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.nav_at as isize + delta;
        if at < 0 || at as usize >= self.nav.len() {
            return;
        }
        self.nav_at = at as usize;
        self.move_cursor(self.nav[self.nav_at].pos, window, cx);
    }

    fn toggle_outline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.outline.take().is_none() {
            let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search symbols..."));
            st.update(cx, |s, cx| s.focus(window, cx));
            self.outline = Some(st);
        }
        cx.notify();
    }

    /// Commit ▾ (help: "Commit" ctrl s, "Commit all (n)" shift ctrl s).
    fn open_commit_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.uncommitted_count(cx);
        let (v1, v2) = (cx.entity(), cx.entity());
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            use crate::os_menu::OsMenuItem as I;
            let all = if n > 0 { format!("Commit all ({n})") } else { "Commit all".to_string() };
            m.dropdown()
                .item(I::new("Commit").keys(&["ctrl", "s"]).on_click(move |_, _, cx| v1.update(cx, |t, cx| t.commit(cx))))
                .item(I::new(all).keys(&["shift", "ctrl", "s"]).on_click(move |_, _, cx| v2.update(cx, |t, cx| t.commit_all(cx))))
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// The identifier under the cursor and where it is.
    fn symbol_at_cursor(&self, cx: &App) -> Option<(String, String)> {
        let e = self.editor.read(cx);
        let pos = e.cursor_position();
        let text = e.value();
        let line = text.split('\n').nth(pos.line as usize)?;
        let chars: Vec<char> = line.chars().collect();
        let at = (pos.character as usize).min(chars.len());
        let is_id = |c: &char| c.is_alphanumeric() || *c == '_';
        let start = chars[..at].iter().rposition(|c| !is_id(c)).map(|i| i + 1).unwrap_or(0);
        let end = chars[at..].iter().position(|c| !is_id(c)).map(|i| at + i).unwrap_or(chars.len());
        if start >= end || chars[start].is_ascii_digit() {
            return None;
        }
        let name: String = chars[start..end].iter().collect();
        let tab = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        Some((name, format!("{tab} - Line {}, Column {}", pos.line + 1, start + 1)))
    }

    /// Right-click in the code (help image fs-search-symbol-context): Copy,
    /// Paste, Cut, Find usages in workspace, Rename in workspace.
    fn symbol_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::input::{Copy, Cut, Paste};
        let editor = self.editor.clone();
        let symbol = self.symbol_at_cursor(cx);
        let read_only = self.read_only(cx);
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            use crate::os_menu::OsMenuItem as I;
            let act = |a: Box<dyn Action>, editor: Entity<gpui_kit::component::input::EditorState>| {
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    editor.update(cx, |e, cx| e.focus(window, cx));
                    window.dispatch_action(a.boxed_clone(), cx);
                }
            };
            let (s1, s2, v1, v2) = (symbol.clone(), symbol.clone(), view.clone(), view.clone());
            m.list_no_icons()
                .item(I::new("Copy").on_click(act(Box::new(Copy), editor.clone())))
                .item(I::new("Paste").disabled(read_only).on_click(act(Box::new(Paste), editor.clone())))
                .item(I::new("Cut").disabled(read_only).on_click(act(Box::new(Cut), editor.clone())))
                .item(I::new("Find usages in workspace").disabled(symbol.is_none()).on_click(move |_, _, cx| {
                    if let Some((name, at)) = s1.clone() {
                        v1.update(cx, |_, cx| cx.emit(FeatureStudioEvent::FindSymbol { name, at, rename: false }));
                    }
                }))
                .item(I::new("Rename in workspace").disabled(symbol.is_none() || read_only).on_click(move |_, _, cx| {
                    if let Some((name, at)) = s2.clone() {
                        v2.update(cx, |_, cx| cx.emit(FeatureStudioEvent::FindSymbol { name, at, rename: true }));
                    }
                }))
        });
        crate::os_menu::open(at, menu, window, cx);
    }

    /// Insert a snippet at the cursor.
    fn insert_snippet(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only(cx) {
            return;
        }
        // A parameter's name is selected, ready to type over (live fs-snippets-params: "My Length").
        let name = text.find("\"Name\" : \"").map(|i| i + "\"Name\" : \"".len()).and_then(|from| text[from..].find('"').map(|len| from..from + len));
        self.editor.update(cx, |e, cx| {
            e.focus(window, cx);
            let at = e.selected_range().start;
            e.insert(text, window, cx);
            if let Some(r) = name.clone() {
                e.set_selected_range(at + r.start..at + r.end, cx);
            }
        });
    }

    /// New feature: the template as a snippet, its name "My Feature" selected and `myFeature` and both comments boxed
    /// as the next tab stops (live fs-new-feature, workflow 26).
    fn insert_new_feature(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only(cx) {
            return;
        }
        let snippet = new_feature_snippet();
        self.editor.update(cx, |e, cx| {
            e.focus(window, cx);
            e.insert_snippet(&snippet, window, cx);
        });
    }

    fn format(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let src = self.editor.read(cx).value().to_string();
        let formatted = noshape_model::custom::source::format_source(&src);
        if formatted != src && !self.read_only(cx) {
            self.editor.update(cx, |e, cx| e.set_value(formatted, window, cx));
            self.schedule_save(window, cx);
        }
    }

    fn open_snippets(&mut self, menu_ix: usize, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.snippet_list();
            for (label, text) in SNIPPET_MENUS[menu_ix].2.iter() {
                let v = view.clone();
                // A whole line: live's snippet ends with a newline (fs-snippets-params).
                m = m.item(crate::os_menu::OsMenuItem::new(*label).on_click(move |_, w, cx| v.update(cx, |this, cx| this.insert_snippet(&format!("{text}\n"), w, cx))));
            }
            m
        });
        // A toolbar dropdown: Escape leaves it open (live fs-snippets-*).
        crate::os_menu::mark_page_dropdown(&menu, cx);
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// Compact toolbar: the snippet ▾ is one flat list of all six menus'
    /// snippets (live 71-compact-snippet-menu); a pick inserts it and becomes
    /// the button's face.
    fn open_all_snippets(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.snippet_list();
            for (label, text) in SNIPPET_MENUS.iter().flat_map(|m| m.2.iter()) {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(*label).on_click(move |_, w, cx| {
                    set_snippet_face(label);
                    v.update(cx, |this, cx| this.insert_snippet(&format!("{text}\n"), w, cx));
                }));
            }
            m
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// Compact toolbar: Undo ▾ = Undo / Redo with their shortcut chips (no
    /// history list); inert while there's nothing to undo or redo.
    fn open_undo_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let (can_undo, can_redo) = { let d = self.doc.read(cx); (d.session.can_undo(), d.session.can_redo()) };
        if !can_undo && !can_redo {
            return;
        }
        let (d1, d2) = (self.doc.clone(), self.doc.clone());
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            m.dropdown()
                .item(crate::os_menu::OsMenuItem::new("Undo").icon_name("undo").keys(&["cmd", "z"]).disabled(!can_undo).on_click(move |_, _, cx| d1.update(cx, |d, cx| d.undo(cx))))
                .item(crate::os_menu::OsMenuItem::new("Redo").icon_name("redo").keys(&["ctrl", "y"]).disabled(!can_redo).on_click(move |_, _, cx| d2.update(cx, |d, cx| d.redo(cx))))
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// Compact toolbar: Import ▾ = Import | Format Studio.
    fn open_import_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let (v1, v2) = (cx.entity(), cx.entity());
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            m.dropdown()
                .item(os::page_item(crate::os_menu::OsMenuItem::new("Import"), os::GLYPH_FS_IMPORT, 20., p().text).on_click(move |_, w, cx| v1.update(cx, |this, cx| this.toggle_import(w, cx))))
                .item(os::page_item(crate::os_menu::OsMenuItem::new("Format Studio"), os::GLYPH_BRUSH, 20., p().text).on_click(move |_, w, cx| v2.update(cx, |this, cx| this.format(w, cx))))
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// Monitor ▾: Monitor / Profile for each Part Studio and Variable Studio.
    fn open_monitor(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let studios: Vec<(TabId, String)> = self.doc.read(cx).session.doc.ordered_tabs().iter().filter(|t| matches!(t.content, TabContent::PartStudio(_) | TabContent::VariableStudio(_))).map(|t| (t.id, t.name.clone())).collect();
        let view = cx.entity();
        let profiling = crate::fs_profile::profiling(&self.doc, cx);
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.dropdown();
            for (id, name) in studios {
                let v = view.clone();
                // Live 71: a pulse icon for Monitor, a stopwatch for Profile.
                m = m.item(crate::os_menu::OsMenuItem::new(format!("Monitor {name}")).icon_name("fs-monitor").on_click(move |_, _, cx| {
                    let doc = v.read(cx).doc.clone();
                    crate::fs_notices::set_monitored(&doc, id, cx);
                }));
                let v = view.clone();
                // While it is profiled the row reads "Profiling <name>" and stops it (live fs-profile-part-studio).
                let on = profiling == Some(id);
                m = m.item(crate::os_menu::OsMenuItem::new(if on { format!("Profiling {name}") } else { format!("Profile {name}") }).icon_name("regen-timer").on_click(move |_, _, cx| {
                    let doc = v.read(cx).doc.clone();
                    if on {
                        crate::fs_profile::stop(&doc, cx);
                    } else {
                        crate::fs_profile::start(&doc, id, cx);
                    }
                }));
            }
            m
        });
        // A toolbar dropdown: Escape leaves it open (live fs-monitor-menu).
        crate::os_menu::mark_page_dropdown(&menu, cx);
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// The blue Commit split button.
    fn render_commit(&self, cx: &mut Context<Self>) -> AnyElement {
        // Onshape: pale (Bootstrap disabled look) while there is nothing to commit.
        let clean = !self.uncommitted(cx);
        // Pale #8aa8d7 (live document/70: the primary blue at 50%); with the pointer on it (a commit just clicked) darker,
        // (85,127,194), and the ▾ beside it (128,158,205) (live workflows-1123 13 s3, s6, 14 s7). The fill is set
        // solid: a custom variant draws its colour at 20%.
        let [rest, lit, text] = noshape_ui::primary_at_rest([noshape_ui::role::button_rest(), noshape_ui::role::button_rest_hover(), noshape_ui::role::surface_panel()].map(Hsla::from));
        let [_, menu_lit, menu_ink] = noshape_ui::primary_at_rest([rest, noshape_ui::role::button_rest_arrow().into(), noshape_ui::role::text_on_accent().into()]);
        let pale = clean.then(|| ButtonCustomVariant::new(cx).color(rest).foreground(text).hover(lit).active(lit).shadow(false));
        let caret = if clean { menu_ink } else { noshape_ui::paint(noshape_ui::t().action.text) };
        let anchor: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = anchor.clone();
        h_flex()
            .relative()
            .flex_none()
            .mx(noshape_ui::room(4.))
            .child(
                Button::new("fs-commit")
                    .primary()
                    .group("fs-commit")
                    .h(noshape_ui::item_height(30.))
                    .px(noshape_ui::room(10.))
                    .rounded_l(noshape_ui::corner(5.25))
                    .rounded_r(gpui_kit::px(0.))
                    .child(div().text_size(noshape_ui::text_step(14.)).child("Commit"))
                    .when_some(pale, |b, v| b.custom(v).bg(rest))
                    .debug_selector(|| "fs-commit".into())
                    .tooltip("Commit Feature Studio (cmd+s/ctrl+s)").map(|d| crate::ui_script::mark(d, || "button:Commit Feature Studio".into()))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.commit(cx))),
            )
            .child(
                Button::new("fs-commit-menu")
                    .primary()
                    .h(noshape_ui::item_height(30.))
                    .w(noshape_ui::length::caret_sm())
                    .p_0()
                    .rounded_r(noshape_ui::corner(5.25))
                    .rounded_l(gpui_kit::px(0.))
                    .map(noshape_ui::split_arrow)
                    .child(os::split_glyph(os::GLYPH_CHEVRON_DOWN, 14., caret))
                    .when_some(pale, move |b, v| b.custom(v).bg(rest).group_hover("fs-commit", move |s| s.bg(menu_lit)))
                    .debug_selector(|| "fs-commit-menu".into())
                    .map(|d| crate::ui_script::mark(d, || "caret:Commit Feature Studio".into()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        // Live fs-commit-menu: with nothing to commit the ▾ is disabled, no menu.
                        if clean {
                            return;
                        }
                        let b = anchor.get();
                        this.open_commit_menu(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                    })),
            )
            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .into_any_element()
    }

    /// Onshape Labs › Co-complete (live feature-studio/1905, 1906, 1920): a
    /// 28 × 14 switch, "Co-complete" and the flask after Search tools…;
    /// disabled and faded while Onshape Labs is off.
    fn render_co_complete(&self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let labs = crate::preferences_window::ListPrefs::load().labs;
        let on = labs && self.co_complete;
        let (title, body) = if labs {
            ("Co-complete (Noshape Labs)", "Use AI to contextually suggest and complete code as you type. Toggling this setting will only affect this session.")
        } else {
            ("Co-complete (must enable Noshape Labs)", "Enable Noshape Labs in your preferences to use co-complete. Co-complete use AI to contextually suggest and complete code as you type.")
        };
        let switch = div()
            .w(noshape_ui::length::slot_lg())
            .h(noshape_ui::text_line(14.))
            .flex_none()
            .rounded(noshape_ui::round())
            .border_1()
            .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_hint() })
            .bg(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
            .flex()
            .items_center()
            .px(noshape_ui::spaced(1.))
            .when(on, |d| d.justify_end())
            .child(div().size(noshape_ui::length::glyph_xs()).rounded(noshape_ui::round()).bg(if on { noshape_ui::role::surface_panel() } else { noshape_ui::role::border_swatch() }))
            .map(|own| noshape_ui::page_switch(own, on));
        let row = h_flex()
            .id("fs-co-complete")
            .map(|d| crate::ui_script::mark(d, || "checkbox:Co-complete".into()))
            .ml(noshape_ui::room(10.))
            .h(noshape_ui::item_height(30.))
            .gap(noshape_ui::room(6.))
            .flex_none()
            .text_color(pal.text)
            .map(|d| noshape_ui::off_label(d, !labs, 0.5))
            .when(labs, |d| d.cursor_pointer())
            .child(noshape_ui::off_mark(switch, !labs))
            .when(self.tb.icons_only.is_none(), |d| d.child(div().text_size(noshape_ui::text_step(14.)).child(crate::i18n::tr("Co-complete"))))
            .child(noshape_ui::off_mark(div().flex_none().child(crate::assets::icon("labs-blue", 20., cx)), !labs))
            .when(labs, |d| {
                d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.co_complete = !this.co_complete;
                    cx.notify();
                }))
            });
        crate::ui::with_rich_tooltip("fs-co-complete-tip", crate::i18n::tr(title), crate::i18n::tr(body), row)
    }

    /// Search tools… (alt+c): the Feature Studio's commands.
    fn open_tools(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let (v1, v2, v3, v4) = (cx.entity(), cx.entity(), cx.entity(), cx.entity());
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            use crate::os_menu::OsMenuItem as I;
            m.dropdown()
                .item(I::new("Commit").keys(&["ctrl", "s"]).on_click(move |_, _, cx| v1.update(cx, |t, cx| t.commit(cx))))
                .item(I::new("Commit all").keys(&["shift", "ctrl", "s"]).on_click(move |_, _, cx| v2.update(cx, |t, cx| t.commit_all(cx))))
                .item(I::new("Search Feature Studios").keys(&["shift", "ctrl", "f"]).on_click(move |_, _, cx| v3.update(cx, |_, cx| cx.emit(FeatureStudioEvent::OpenSearch))))
                .item(I::new("Module outline").on_click(move |_, w, cx| v4.update(cx, |t, cx| t.toggle_outline(w, cx))))
        });
        crate::os_menu::open_anchored(at, Anchor::TopLeft, menu, window, cx);
    }

    /// Module outline ▾ popover: "Search symbols…", "n symbols", the list.
    fn render_outline(&self, at: Point<Pixels>, _window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let field = self.outline.clone()?;
        let pal = p();
        let q = field.read(cx).value().to_lowercase();
        let symbols: Vec<Symbol> = outline_of(self.editor.read(cx)).iter().filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q)).cloned().collect();
        let count = format!("{} symbol{}", symbols.len(), if symbols.len() == 1 { "" } else { "s" });
        let empty = symbols.is_empty().then(|| noshape_ui::empty_line(div().mt(noshape_ui::room(22.)).px(noshape_ui::beside_search()).text_size(noshape_ui::text_step(11.)).line_height(noshape_ui::text_line(16.)).text_color(pal.text_muted)).child("No top-level symbols found"));
        let rows: Vec<AnyElement> = symbols
            .into_iter()
            .enumerate()
            .map(|(i, s)| {
                let line = s.line;
                let label = format!("Symbol - {}", s.label());
                let column = s.column;
                h_flex()
                    .id(SharedString::from(format!("sym-{i}")))
                    .h(noshape_ui::item_height(34.))
                    .px(noshape_ui::room(8.))
                    .gap(px(noshape_ui::icon_gap(8.)))
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_line(d, false, true, [noshape_ui::role::accent_soft(); 2]))
                    .child(os::page_icon(os::GLYPH_FUNCTION, 16., pal.text, cx))
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(s.label()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.outline = None;
                        let here = NavEntry::caret(this.editor.read(cx).cursor_position());
                        let to = Position { line: (line - 1) as u32, character: column as u32 };
                        this.jump(here, NavEntry { pos: to, label: label.clone() }, window, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        Some(
            deferred(anchored().position(at).snap_to_window_with_margin(noshape_ui::spaced(8.)).child(
                v_flex()
                    .id("fs-outline")
                    .occlude()
                    // Esc closes it, the keyboard back on the page (live fs-module-outline: focus none).
                    .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                        if e.keystroke.key == "escape" {
                            cx.stop_propagation();
                            this.outline = None;
                            window.focus(&this.focus, cx);
                            cx.notify();
                        }
                    }))
                    // Live 71 (empty): 218 px, #ccc, the 202 px search field 8 px in,
                    // 11 px "0 symbols" / "No top-level symbols found".
                    .min_w(noshape_ui::text_width(218.))
                    .max_w(noshape_ui::text_width(420.))
                    .max_h(noshape_ui::text_line(420.))
                    .bg(noshape_ui::role::surface_panel())
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .rounded(px(noshape_ui::t().radius.popup))
                    .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
                    .map(noshape_ui::page_popover)
                    .pt(noshape_ui::room(8.))
                    .px(noshape_ui::room(8.))
                    .pb(noshape_ui::room(12.))
                    .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        this.outline = None;
                        cx.notify();
                    }))
                    .child(div().w(noshape_ui::text_width(202.)).child(noshape_ui::page_input(crate::os_ui::input_h(Input::new(&field), noshape_ui::md(31.).into()).text_size(noshape_ui::text_step(14.)), false)))
                    .child(div().mt(noshape_ui::room(10.)).px(noshape_ui::beside_search()).text_size(noshape_ui::text_step(11.)).line_height(noshape_ui::text_line(16.)).text_color(pal.text_muted).child(count))
                    .children(empty)
                    // Its rows' fills start and end where the field does.
                    .child(v_flex().id("fs-outline-list").mt(noshape_ui::room(4.)).when(noshape_ui::floating(), |d| d.mx(px(-noshape_ui::t().row.side))).overflow_y_scroll().children(rows)),
            ))
            .with_priority(2)
            .into_any_element(),
        )
    }
}

/// Commit every Feature Studio of the document that has uncommitted changes
/// (each a change of its tab, so the Part Studios using it regenerate).
pub fn commit_all(doc: &Entity<DocModel>, cx: &mut App) {
    let tabs: Vec<TabId> = doc.read(cx).session.doc.tabs.iter().filter(|t| matches!(&t.content, TabContent::FeatureStudio(f) if f.has_uncommitted())).map(|t| t.id).collect();
    doc.update(cx, |doc, cx| {
        for tab in tabs {
            doc.edit_tab(tab, "Commit Feature Studio", cx, |c| {
                if let TabContent::FeatureStudio(f) = c {
                    f.commit();
                }
            });
        }
        let _ = doc.custom_features();
    });
}

/// Live (behaviours "Feature Studio compact toolbar"): the toolbar collapses
/// one group at a time to fit the window, in this order, and expands back the
/// same way: 3 = full; 2 = the six snippet menus and Import / Format become a
/// split button faced with the last-used snippet and Import ▾; 1 = New
/// feature loses its label; 0 = Undo / Redo become Undo ▾. Below stage 0 the
/// row is clipped at the window edge (never wraps or scrolls).
struct ToolbarFit {
    stage: u8,
    /// Probed this frame: the toolbar, its flexible spacer, the last item.
    toolbar: BoundsCell,
    spacer: BoundsCell,
    end: BoundsCell,
    /// Probed widths of the parts that change, kept from the stage that shows them.
    undo_full: BoundsCell,
    undo_compact: BoundsCell,
    new_label: BoundsCell,
    snip_full: BoundsCell,
    snip_compact: BoundsCell,
    widths: [Option<f32>; 5],
    /// The new look's last step: only icons at the right, and the width that didn't fit with their names.
    icons_only: Option<f32>,
}

impl Default for ToolbarFit {
    fn default() -> Self {
        Self { stage: 3, toolbar: Default::default(), spacer: Default::default(), end: Default::default(), undo_full: Default::default(), undo_compact: Default::default(), new_label: Default::default(), snip_full: Default::default(), snip_compact: Default::default(), widths: [None; 5], icons_only: None }
    }
}

impl ToolbarFit {
    /// Re-picks the stage from last frame's layout, within the window (`window_w`: the row may lay out wider than
    /// the window and be clipped there; live fits to the window: 1480 px folds everything); true when it changed.
    fn refit(&mut self, window_w: Pixels) -> bool {
        let tb = self.toolbar.get();
        if tb.size.width <= px(0.) {
            return false;
        }
        let w = |c: &BoundsCell| { let b = c.get(); (b.size.width > px(0.)).then(|| f32::from(b.size.width)) };
        for (i, c) in [&self.undo_full, &self.undo_compact, &self.new_label, &self.snip_full, &self.snip_compact].into_iter().enumerate() {
            if let Some(v) = w(c) {
                self.widths[i] = Some(v);
            }
        }
        let right = tb.right().min(window_w);
        let avail = f32::from(right - tb.left());
        let overflow = (f32::from(self.end.get().right() - right)).max(0.);
        let natural = self.icons_only.unwrap_or(avail - f32::from(self.spacer.get().size.width) + overflow);
        // Width each step adds (estimates until both sides were seen).
        let [uf, uc, nl, sf, sc] = self.widths;
        let d = [uf.zip(uc).map_or(16., |(a, b)| a - b), nl.map_or(77., |l| l + noshape_ui::icon_gap(2.)), sf.zip(sc).map_or(260., |(a, b)| a - b)];
        let at = |s: u8| -> f32 {
            let cur = self.stage;
            let mut n = natural;
            for k in (cur + 1)..=s { n += d[k as usize - 1]; }
            for k in (s + 1)..=cur { n -= d[k as usize - 1]; }
            n
        };
        let best = (0..=3u8).rev().find(|s| at(*s) <= avail + 0.5).unwrap_or(0);
        for c in [&self.undo_full, &self.undo_compact, &self.new_label, &self.snip_full, &self.snip_compact] {
            c.set(Bounds::default());
        }
        let icons_only = Some(at(0)).filter(|full| noshape_ui::floating() && *full > avail + 0.5);
        let changed = best != self.stage || icons_only.is_some() != self.icons_only.is_some();
        (self.stage, self.icons_only) = (best, icons_only);
        changed
    }
}

/// The compact snippet button's face: the last-used snippet (an Onshape
/// preference that survives reloads), "Length parameter" at first.
fn snippet_face() -> String {
    std::fs::read_to_string(crate::paths::config_dir().join("feature_studio_snippet.txt")).ok().map(|t| t.trim().to_string()).filter(|t| SNIPPET_MENUS.iter().any(|m| m.2.iter().any(|(l, _)| l == t))).unwrap_or_else(|| "Length parameter".into())
}

fn set_snippet_face(label: &str) {
    let p = crate::paths::config_dir().join("feature_studio_snippet.txt");
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(p, label);
}

fn snippet_text(label: &str) -> Option<&'static str> {
    SNIPPET_MENUS.iter().flat_map(|m| m.2.iter()).find(|(l, _)| *l == label).map(|(_, t)| *t)
}

fn text_of(doc: &Entity<DocModel>, tab: TabId, cx: &App) -> Option<String> {
    match &doc.read(cx).session.doc.tab(tab)?.content {
        TabContent::FeatureStudio(f) => Some(f.text().to_string()),
        _ => None,
    }
}

impl FeatureStudioView {
    /// The toolbar (a cached view: see `render`).
    fn render_toolbar(&mut self, window_w: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let probe = |cell: &Rc<std::cell::Cell<Bounds<Pixels>>>| {
            let c = cell.clone();
            canvas(move |b, _, _| c.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
        };
        // Toolbar cells: 32 px, transparent, `#d7d7d7` hover (live toolbar tooltips list).
        let tool = |id: SharedString, on: bool| h_flex().id(id).relative().flex_none().h(noshape_ui::item_height(32.)).px(noshape_ui::room(6.)).gap(noshape_ui::room(2.)).rounded(px(noshape_ui::t().radius.control)).cursor_pointer().map(|d| noshape_ui::pane_tool(d, on, pal.border));
        let cell = |id: SharedString| tool(id, false);
        let tools_anchor: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        // Fit-to-width stage, re-picked from the last frame's layout; the toolbar is a cached slice: it is the one
        // to draw again (notifying this view alone left the first frame's stage on).
        if self.tb.refit(window_w) {
            self.redraw_toolbar(cx);
        }
        let stage = self.tb.stage;
        let (can_undo, can_redo) = {
            let d = self.doc.read(cx);
            (d.session.can_undo(), d.session.can_redo())
        };
        let undo_area: AnyElement = if stage >= 1 {
            // The typing not yet saved goes in before the toolbar's Undo / Redo.
            div().flex_none().relative().capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, _, cx| this.save(cx))).child(crate::ui::undo_redo(&self.doc, cx)).child(probe(&self.tb.undo_full)).into_any_element()
        } else {
            // Undo ▾ (Redo folded in; the ▾ is inert without history).
            let (anchor, d) = (BoundsCell::default(), self.doc.clone());
            let a2 = anchor.clone();
            crate::ui::tool_group(
                "fs-undo-group",
                crate::ui::split_tool_button("fs-undo", "undo", false, cx)
                    .opacity(if can_undo { 1. } else { 0.4 })
                    .when(!can_undo, |b| b.cursor(CursorStyle::OperationNotAllowed))
                    .tooltip("Undo (cmd+z/ctrl+z)").map(|d| crate::ui_script::mark(d, || "button:Undo".into()))
                    .on_click(move |_, _, cx| {
                        if can_undo {
                            d.update(cx, |d, cx| d.undo(cx));
                        }
                    }),
                crate::ui::tool_caret("fs-undo-caret", cx).opacity(if can_undo || can_redo { 1. } else { 0.4 }).map(|d| crate::ui_script::mark(d, || "caret:Undo".into())).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    let b = a2.get();
                    this.open_undo_menu(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                })),
            )
            .relative()
            .child(probe(&anchor))
            .child(probe(&self.tb.undo_compact))
            .into_any_element()
        };
        let snip_area: AnyElement = if stage >= 3 {
            let mut area = h_flex().joined().flex_none().relative().gap(noshape_ui::room(2.));
            for (i, (tip, letter, _)) in SNIPPET_MENUS.iter().enumerate() {
                let anchor: Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
                let a2 = anchor.clone();
                area = area.child(
                    cell(SharedString::from(format!("fs-snip-{i}")))
                        .w(px(crate::ui::TOOL_CELL) + noshape_ui::length::caret_sm())
                        .tooltip(crate::ui::tooltip(*tip)).map(|d| crate::ui_script::mark(d, || format!("button:{}", tip.split(" (").next().unwrap_or(tip))))
                        // Live document/70: Onshape's 20 px menu icon (letter / glyph and
                        // the ▸≡ list), then the chevron.
                        .child(crate::assets::icon(letter, 20., cx))
                        .child(os::glyph(os::GLYPH_CHEVRON_DOWN, 12., pal.text))
                        .child(probe(&anchor))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            let b = a2.get();
                            this.open_snippets(i, point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                        })),
                );
            }
            area.child(crate::ui::tool_separator())
                .child(
                    tool("fs-import".into(), self.import_panel.is_some())
                        .w(px(crate::ui::TOOL_CELL))
                        .tooltip(crate::ui::tooltip("Import")).map(|d| crate::ui_script::mark(d, || "button:Import".into()))
                        .child(os::page_icon(os::GLYPH_FS_IMPORT, 20., pal.text, cx))
                        .child(probe(&self.import_anchor))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_import(window, cx))),
                )
                .child(
                    cell("fs-format".into())
                        .w(px(crate::ui::TOOL_CELL))
                        .tooltip(crate::ui::tooltip("Format Feature Studio")).map(|d| crate::ui_script::mark(d, || "button:Format Feature Studio".into()))
                        .child(os::page_icon(os::GLYPH_BRUSH, 20., pal.text, cx))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.format(window, cx))),
                )
                .child(probe(&self.tb.snip_full))
                .into_any_element()
        } else {
            // The snippet menus as one split button faced with the last-used
            // snippet, and Import ▾ (live 71-compact-*).
            let face = snippet_face();
            let face_text = snippet_text(&face).unwrap_or_default();
            let (snip_anchor, import_caret_anchor) = (BoundsCell::default(), BoundsCell::default());
            let (sa, ia) = (snip_anchor.clone(), import_caret_anchor.clone());
            h_flex()
                .flex_none()
                .relative()
                .joined()
                .gap(noshape_ui::room(2.))
                .child(
                    crate::ui::tool_group(
                        "fs-snip-group",
                        cell("fs-snip-face".into())
                            .tooltip(crate::ui::tooltip(face.clone()))
                            .child(div().when(self.tb.icons_only.is_some(), |d| d.max_w(noshape_ui::text_width(76.)).truncate()).text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(face))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.insert_snippet(&format!("{face_text}\n"), window, cx))),
                        crate::ui::tool_caret("fs-snip-caret", cx).map(|d| crate::ui_script::mark(d, || "caret:Snippets".into())).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            let b = sa.get();
                            this.open_all_snippets(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                        })),
                    )
                    .relative()
                    .child(probe(&snip_anchor)),
                )
                .child(crate::ui::tool_separator())
                .child(
                    crate::ui::tool_group(
                        "fs-import-group",
                        tool("fs-import".into(), self.import_panel.is_some())
                            .w(px(crate::ui::TOOL_CELL))
                            .tooltip(crate::ui::tooltip("Import")).map(|d| crate::ui_script::mark(d, || "button:Import".into()))
                            .child(os::page_icon(os::GLYPH_FS_IMPORT, 20., pal.text, cx))
                            .child(probe(&self.import_anchor))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_import(window, cx))),
                        crate::ui::tool_caret("fs-import-caret", cx).map(|d| crate::ui_script::mark(d, || "caret:Import".into())).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            let b = ia.get();
                            this.open_import_menu(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                        })),
                    )
                    .relative()
                    .child(probe(&import_caret_anchor)),
                )
                .child(probe(&self.tb.snip_compact))
                .into_any_element()
        };
        // A resize re-lays the toolbar out without rendering this view: when
        // its width changes, render again so the stage follows.
        let (rendered_w, tb_cell, slice) = (self.tb.toolbar.get().size.width, self.tb.toolbar.clone(), self.toolbar.as_ref().map(|t| t.downgrade()));
        let watch = canvas(|_, _, _| {}, move |_, _, window, cx| {
            if tb_cell.get().size.width != rendered_w || tb_cell.get().right() > window.viewport_size().width {
                let slice = slice.clone();
                cx.defer(move |cx| {
                    if let Some(s) = slice.and_then(|s| s.upgrade()) {
                        s.update(cx, |_, cx| cx.notify());
                    }
                });
            }
        })
        .absolute()
        .size(noshape_ui::hairline());
        // The window's width: the spacer puts Monitor, Module outline… at the right edge (live workflows-1123 12 s9).
        let mut toolbar = crate::ui::toolbar()
            .w_full()
            .relative()
            .child(probe(&self.tb.toolbar))
            .child(watch)
            .child(undo_area)
            .child(crate::ui::tool_separator())
            .child(
                cell("fs-new".into())
                    .gap(px(noshape_ui::icon_gap(2.)))
                    .tooltip(crate::ui::tooltip("New feature")).map(|d| crate::ui_script::mark(d, || "button:New feature".into()))
                    .child(os::page_icon(os::GLYPH_NEW_FEATURE, 20., pal.text, cx))
                    .when(stage >= 2, |d| d.child(div().relative().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child("New feature").child(probe(&self.tb.new_label))))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.insert_new_feature(window, cx))),
            )
            .child(crate::ui::tool_separator())
            .child(snip_area);
        toolbar = toolbar
            .child(crate::ui::tool_separator())
            .child(self.render_commit(cx))
            .child(
                div()
                    .relative()
                    .child(crate::ui::search_tools_box("fs-search-tools", false, self.tb.icons_only.is_none()).on_click(cx.listener({
                        let a = tools_anchor.clone();
                        move |this, _: &ClickEvent, window, cx| {
                            let b = a.get();
                            this.open_tools(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                        }
                    })))
                    .child(probe(&tools_anchor)),
            )
            // (Greyed, it gives its room to the buttons that work.)
            .when(self.tb.icons_only.is_none() || crate::preferences_window::ListPrefs::load().labs, |d| d.child(self.render_co_complete(cx)))
            .child(div().flex_1().relative().child(probe(&self.tb.spacer)));
        // Right side: Monitor ▾, Module outline ▾, back / forward, Line, Column.
        let d = &self.doc.read(cx).session.doc;
        let monitored = crate::fs_notices::monitored(&self.doc, cx);
        // Live: "Profiling <studio>" while profiling (a click stops it).
        let profiling = crate::fs_profile::profiling(&self.doc, cx);
        let monitor_name = match profiling.and_then(|t| d.tab(t)) {
            Some(t) => format!("Profiling {}", t.name),
            None => monitored.and_then(|t| d.tab(t)).map(|t| format!("Monitor {}", t.name)).unwrap_or_else(|| "Monitor".into()),
        };
        let mon_anchor: BoundsCell = Default::default();
        let ma = mon_anchor.clone();
        toolbar = toolbar
            .child(
                h_flex()
                    .id("fs-monitor")
                    .debug_selector(|| "fs-monitor".into())
                    .map(|d| crate::ui_script::mark(d, || "button:Monitor".into()))
                    .relative()
                    .flex_none()
                    .h(noshape_ui::item_height(29.))
                    // Live dom feature-studio-editor: sized to the text ("Monitor
                    // Part Studio 1" 168 px + the caret cell); long names truncate.
                    .max_w(noshape_ui::text_width(247.))
                    .pl(noshape_ui::room(6.))
                    .gap(px(noshape_ui::icon_gap(6.)))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .rounded(px(noshape_ui::t().radius.control))
                    .cursor_pointer()
                    .map(noshape_ui::split_box)
                    .tooltip(crate::ui::user_tooltip(monitor_name.clone()))
                    .child(os::page_icon(os::GLYPH_PULSE, 18., pal.text, cx))
                    .when(self.tb.icons_only.is_none(), |d| d.child(div().min_w_0().pr(noshape_ui::room(4.)).truncate().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(monitor_name)))
                    .child(div().w(noshape_ui::text_width(14.)).flex_none().h_full().flex().items_center().justify_center().border_l_1().border_color(noshape_ui::role::border_control()).map(noshape_ui::split_arrow).child(os::split_glyph(os::GLYPH_CARET, 8., pal.text)))
                    .child(probe(&mon_anchor))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let b = ma.get();
                        // The menu, profiling or not (live fs-profile-part-studio: its row reads "Profiling …").
                        this.open_monitor(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.)), window, cx);
                    })),
            )
            .child(div().w(noshape_ui::spaced(if self.tb.icons_only.is_some() { 2. } else { 18. })))
            .child(self.render_nav(cx));
        toolbar.border_b_1().border_color(noshape_ui::bar_edge(noshape_ui::role::border_subtle())).into_any_element()
    }
}

impl FeatureStudioView {
    /// The toolbar's cached slice drawn again (its fit stage changed), after the frame that found it.
    fn redraw_toolbar(&self, cx: &mut Context<Self>) {
        if let Some(t) = self.toolbar.as_ref().map(|t| t.downgrade()) {
            cx.defer(move |cx| {
                if let Some(t) = t.upgrade() {
                    t.update(cx, |_, cx| cx.notify());
                }
            });
        }
    }
}

impl Render for FeatureStudioView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let read_only = self.read_only(cx);
        let toolbar = self.toolbar.get_or_insert_with(|| {
            // A cached view (see `crate::cached_slice`): a caret blink in the
            // editor doesn't rebuild it. It shows the caret's line and
            // symbol, so it follows the editor's edits and cursor moves.
            let t = crate::cached_slice::Slice::new(&cx.entity(), |this, window, cx| this.render_toolbar(window.viewport_size().width, cx), cx);
            crate::cached_slice::Slice::observing(&t, &self.editor, cx);
            crate::cached_slice::Slice::observing(&t, &self.doc, cx);
            t
        });
        let toolbar = toolbar.clone().cached(noshape_ui::toolbar_slot(StyleRefinement::default()));
        let below = |cell: &Rc<std::cell::Cell<Bounds<Pixels>>>| {
            let b = cell.get();
            point(b.left(), b.bottom() + noshape_ui::menu_gap(2.))
        };
        let out_anchor = self.outline_anchor.clone();
        let outline_at = below(&out_anchor);
        let outline = self.render_outline(outline_at, window, cx);
        v_flex()
            .size_full()
            .key_context("FeatureStudio")
            // Ctrl pressed or released with the pointer over the code: the link shows or goes at once (live2 manual-4).
            .on_modifiers_changed(cx.listener(|this, e: &ModifiersChangedEvent, _, cx| this.update_ctrl_link(e.modifiers.secondary(), cx)))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Commit, _, cx| this.commit(cx)))
            .on_action(cx.listener(|this, _: &CommitAll, _, cx| this.commit_all(cx)))
            .on_action(cx.listener(|_, _: &SearchStudios, _, cx| cx.emit(FeatureStudioEvent::OpenSearch)))
            .on_action(cx.listener(|this, _: &ModuleOutline, window, cx| this.toggle_outline(window, cx)))
            // Ctrl+Z / Ctrl+Y in the code are the document's Undo / Redo (live fs-undo: Redo is on after it), not the
            // editor's own history; the typing not yet saved goes in first.
            .capture_action(cx.listener(|this, _: &gpui_kit::base::input::Undo, window, cx| this.code_undo(true, window, cx)))
            .capture_action(cx.listener(|this, _: &gpui_kit::base::input::Redo, window, cx| this.code_undo(false, window, cx)))
            .on_action(cx.listener(|this, _: &BackReference, window, cx| this.navigate(-1, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleComment, window, cx| this.line_op(crate::fs_lines::LineOp::ToggleComment, window, cx)))
            .on_action(cx.listener(|this, _: &RemoveLine, window, cx| this.line_op(crate::fs_lines::LineOp::RemoveLine, window, cx)))
            .on_action(cx.listener(|this, _: &DuplicateSelection, window, cx| this.line_op(crate::fs_lines::LineOp::Duplicate, window, cx)))
            .on_action(cx.listener(|this, _: &MoveLinesUp, window, cx| this.line_op(crate::fs_lines::LineOp::MoveUp, window, cx)))
            .on_action(cx.listener(|this, _: &MoveLinesDown, window, cx| this.line_op(crate::fs_lines::LineOp::MoveDown, window, cx)))
            .on_action(cx.listener(|this, _: &CopyLinesUp, window, cx| this.line_op(crate::fs_lines::LineOp::CopyUp, window, cx)))
            .on_action(cx.listener(|this, _: &CopyLinesDown, window, cx| this.line_op(crate::fs_lines::LineOp::CopyDown, window, cx)))
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find_next(false, cx)))
            .on_action(cx.listener(|this, _: &FindPrevious, _, cx| this.find_next(true, cx)))
            .on_action(cx.listener(|this, _: &JumpToMatching, _, cx| this.jump_to_matching(cx)))
            .on_action(cx.listener(|this, _: &NextError, window, cx| this.go_to_notice(false, window, cx)))
            .on_action(cx.listener(|this, _: &PreviousError, window, cx| this.go_to_notice(true, window, cx)))
            .on_action(cx.listener(|this, _: &BlockComment, window, cx| {
                let (text, sel) = (this.editor.read(cx).value().to_string(), this.editor.read(cx).selected_range());
                this.apply_edit(Some(crate::fs_lines::block_comment(&text, sel)), window, cx);
            }))
            .on_action(cx.listener(|this, _: &SortLines, window, cx| this.line_op(crate::fs_lines::LineOp::SortLines, window, cx)))
            .on_action(cx.listener(|this, _: &NumberUp, window, cx| {
                let (text, at) = (this.editor.read(cx).value().to_string(), this.editor.read(cx).selected_range().end);
                this.apply_edit(crate::fs_lines::modify_number(&text, at, true), window, cx);
            }))
            .on_action(cx.listener(|this, _: &NumberDown, window, cx| {
                let (text, at) = (this.editor.read(cx).value().to_string(), this.editor.read(cx).selected_range().end);
                this.apply_edit(crate::fs_lines::modify_number(&text, at, false), window, cx);
            }))
            .on_action(cx.listener(|this, _: &TransposeLetters, window, cx| {
                let (text, at) = (this.editor.read(cx).value().to_string(), this.editor.read(cx).selected_range().end);
                this.apply_edit(crate::fs_lines::transpose(&text, at), window, cx);
            }))
            .on_action(cx.listener(|this, _: &SplitLine, window, cx| {
                let at = this.editor.read(cx).selected_range().end;
                this.apply_edit(Some(crate::fs_lines::split_line(at)), window, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectOrFindNext, _, cx| this.select_or_find(false, cx)))
            .on_action(cx.listener(|this, _: &SelectOrFindPrevious, _, cx| this.select_or_find(true, cx)))
            .on_action(cx.listener(|this, _: &ForwardReference, window, cx| this.navigate(1, window, cx)))
            .bg(noshape_ui::role::surface_panel())
            .when(noshape_ui::floating(), |d| d.bg(gpui_kit::transparent_black()))
            .child(match self.doc.read(cx).session.viewing_version() {
                Some(version) => noshape_ui::page_toolbar(self.render_version_bar(&version, cx)),
                None => toolbar.into_any_element(),
            })
            .child(noshape_ui::code_sheet(div().flex().flex_col().flex_1().min_h_0()).child(
                div()
                    .id("fs-code")
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .overflow_hidden()
                    .child(
                        // Live document/70 (Ace): 13 px monospace on 16 px lines, the first
                        // line right under the toolbar. The kit editor keeps an 8 px top
                        // padding (its size's), clipped off here.
                        div().absolute().top(noshape_ui::spaced(-8.) + noshape_ui::code_side()).left_0().right_0().bottom(noshape_ui::code_side()).map(|d| crate::ui_script::mark(d, || "editor:code".into())).child(Editor::new(&self.editor).readonly(read_only).selection_color(ace_selection()).bordered(false).h_full().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(16.))),
                    )
                    .children(self.render_profile(cx))
                    // The diagnostic tooltip follows the pointer (re-render only
                    // while one shows or just hid).
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                        this.pointer = Some(e.position);
                        this.update_ctrl_link(e.modifiers.secondary(), cx);
                        let shown = this.editor.read(cx).hovered_diagnostic().is_some();
                        let was = this.hover_at.is_some();
                        this.hover_at = shown.then_some(e.position);
                        if shown || was {
                            cx.notify();
                        }
                    }))
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if !*hovered && this.hover_at.take().is_some() {
                            cx.notify();
                        }
                        if !*hovered {
                            this.pointer = None;
                            this.update_ctrl_link(false, cx);
                        }
                    }))

                    // Before the editor moves the caret: where it was.
                    .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        this.caret_before_click = Some(this.editor.read(cx).cursor_position());
                    }))
                    // After the editor placed the caret at the click.
                    .on_mouse_down(MouseButton::Left, cx.listener(|_, e: &MouseDownEvent, window, cx| {
                        if e.modifiers.secondary() && !e.modifiers.alt && !e.modifiers.shift {
                            cx.defer_in(window, |this, window, cx| this.goto_definition(window, cx));
                        } else if !e.modifiers.modified() {
                            cx.defer_in(window, |this, _, cx| this.note_click_move(cx));
                        }
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(|_, e: &MouseDownEvent, window, cx| {
                        let at = e.position;
                        cx.defer_in(window, move |this, window, cx| this.symbol_menu(at, window, cx));
                    })),
            ))
            .children(outline)
            .children(self.render_diagnostic_tooltip(cx))
            .children(self.render_ctrl_link(cx))
            .children(self.import_panel.as_ref().map(|(panel, _)| {
                let b = self.import_anchor.get();
                // (Occluding: a click on the panel never reaches the code under it; it takes the keyboard, live
                // fs-import-pick, unless one of its fields did.)
                let fh = panel.read(cx).focus.clone();
                let fh2 = fh.clone();
                let host = div()
                    .occlude()
                    .key_context("FsImportPanel")
                    .track_focus(&fh)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if !fh2.contains_focused(window, cx) {
                            window.focus(&fh2, cx);
                        }
                    })
                    .child(panel.clone());
                deferred(anchored().position(point(b.left(), b.bottom() + noshape_ui::menu_gap(2.))).child(host)).with_priority(1).into_any_element()
            }))
    }
}

// ---------------------------------------------------------------- syntax highlighting

#[derive(Clone, Copy, PartialEq)]
enum Tok {
    Comment,
    String,
    Number,
    Keyword,
    /// Ace's `variable.language`: the `path` / `version` of `import(…)`.
    Variable,
    /// Ace's `keyword.operator`: the arithmetic operators (`=` stays plain, live workflow 26).
    Operator,
    Plain,
}

/// FeatureScript shown view only, highlighted as the editor (a Part Studio's Show code, live part-studio/615).
pub struct ReadonlyCode {
    editor: Entity<EditorState>,
}

impl ReadonlyCode {
    pub fn new(code: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            let mut st = EditorState::new(window, cx).language("featurescript").line_number(true).soft_wrap(true).default_value(code);
            st.set_highlighter_factory(Rc::new(|_| Some(Box::new(ScriptHighlighter::default()) as Box<dyn InputHighlighter>)), cx);
            st
        });
        Self { editor }
    }
}

/// Ace's selection: #90bbf1 (live workflows-1123 14 s5), twilight's white at 20% in the dark theme.
fn ace_selection() -> Hsla {
    noshape_ui::role::typing_marked().into()
}

impl Render for ReadonlyCode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Editor::new(&self.editor).readonly(true).selection_color(ace_selection()).bordered(false).h_full().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(16.))
    }
}

/// A small lexer-based highlighter for FeatureScript (Onshape's Ace colours,
/// live dom/feature-studio-editor.txt).
struct ScriptHighlighter {
    tab: TabId,
    tokens: Vec<(Range<usize>, Tok)>,
    len: usize,
}

impl Default for ScriptHighlighter {
    fn default() -> Self {
        Self { tab: TabId::new_random(), tokens: Vec::new(), len: 0 }
    }
}

const KEYWORDS: &[&str] = &[
    "FeatureScript", "import", "export", "const", "function", "predicate", "operator", "annotation", "enum", "type", "typecheck", "typeconvert", "precondition",
    "if", "else", "for", "in", "while", "do", "return", "returns", "var", "break", "continue", "throw", "try", "catch", "switch", "is", "new", "true", "false",
    "undefined", "map", "array", "string", "boolean", "number", "builtin", "box",
];

/// Ace's C-style fold arrows (live document/70): a line folds when the first opening bracket after its last closing
/// one, or a leading `/*`, closes on a later line. The fold hides the lines after it through the closing one (Ace
/// shows that line's rest after `{...}`), so the caret steps over them.
fn fold_lines(src: &str, tokens: &[(Range<usize>, Tok)]) -> Vec<gpui_kit::component::input::FoldRange> {
    // One pass over the bytes (it runs on every keystroke; a 10,000-line file took ~20 ms with a search per
    // character): line starts, and each opening bracket's closing one outside comments and strings.
    let b = src.as_bytes();
    let mut starts = vec![0];
    let mut close_of = std::collections::HashMap::new();
    let mut open: [Vec<usize>; 3] = Default::default();
    let mut t = 0;
    for (i, &c) in b.iter().enumerate() {
        let k = match c {
            b'\n' => {
                starts.push(i + 1);
                continue;
            }
            b'{' | b'}' => 0,
            b'[' | b']' => 1,
            b'(' | b')' => 2,
            _ => continue,
        };
        while t < tokens.len() && tokens[t].0.end <= i {
            t += 1;
        }
        if tokens.get(t).is_some_and(|(r, tok)| r.start <= i && matches!(tok, Tok::Comment | Tok::String)) {
            continue;
        }
        if matches!(c, b'{' | b'[' | b'(') {
            open[k].push(i);
        } else if let Some(o) = open[k].pop() {
            close_of.insert(o, i);
        }
    }
    let token_at = |at: usize| tokens.get(tokens.partition_point(|(r, _)| r.end <= at)).filter(|(r, _)| r.start <= at);
    let line_of = |at: usize| starts.partition_point(|&s| s <= at) - 1;
    let mut out = Vec::new();
    for (line, &start) in starts.iter().enumerate() {
        let text = &b[start..starts.get(line + 1).map_or(b.len(), |e| e - 1)];
        let indent = text.iter().take_while(|c| c.is_ascii_whitespace()).count();
        let end = if text[indent..].starts_with(b"/*") {
            token_at(start + indent).filter(|(_, t)| matches!(t, Tok::Comment)).map(|(r, _)| line_of(r.end.saturating_sub(1)))
        } else {
            let after = text.iter().rposition(|c| matches!(c, b'}' | b']' | b')')).map_or(0, |i| i + 1);
            text[after..].iter().position(|c| matches!(c, b'{' | b'[' | b'(')).and_then(|i| close_of.get(&(start + after + i))).map(|&c| line_of(c))
        };
        if let Some(end) = end.filter(|e| *e > line) {
            out.push(gpui_kit::component::input::FoldRange::new(line, end + 1));
        }
    }
    out
}

fn lex(src: &str) -> Vec<(Range<usize>, Tok)> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let start = i;
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            out.push((start..i, Tok::Comment));
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            out.push((start..i, Tok::Comment));
        } else if c == b'"' || c == b'`' || c == b'\'' {
            i += 1;
            while i < b.len() && b[i] != c {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(b.len());
            out.push((start..i, Tok::String));
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            out.push((start..i, Tok::Number));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            let mut j = i;
            while j < b.len() && b[j] == b' ' {
                j += 1;
            }
            let tok = if KEYWORDS.contains(&word) {
                Tok::Keyword
            } else if (word == "path" || word == "version") && b.get(j) == Some(&b':') {
                Tok::Variable
            } else {
                Tok::Plain
            };
            if tok != Tok::Plain {
                out.push((start..i, tok));
            }
        } else if b"+-*/%^".contains(&c) {
            i += 1;
            out.push((start..i, Tok::Operator));
        } else {
            // Advance by one UTF-8 character.
            i += src[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
        }
    }
    out
}

/// The editor's colours for each line of `src` (line-relative byte ranges;
/// only the styled runs). Used by the Feature Studio compare
/// (compare_mode.rs), so block comments keep their colour across lines.
pub fn line_styles(src: &str) -> Vec<Vec<(Range<usize>, HighlightStyle)>> {
    let mut starts = vec![0];
    starts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
    let mut out: Vec<Vec<(Range<usize>, HighlightStyle)>> = vec![Vec::new(); starts.len()];
    for (r, t) in lex(src) {
        let first = starts.partition_point(|s| *s <= r.start) - 1;
        for (l, line) in out.iter_mut().enumerate().skip(first) {
            let (s, e) = (starts[l], starts.get(l + 1).map_or(src.len(), |n| n - 1));
            if s >= r.end {
                break;
            }
            let (a, b) = (r.start.max(s), r.end.min(e));
            if b > a {
                line.push((a - s..b - s, tok_style(t)));
            }
        }
    }
    out
}

fn tok_style(t: Tok) -> HighlightStyle {
    // Light: Onshape's FeatureScript editor, Ace's textmate theme (upright
    // comment green, keywords and numbers in plain blue, operators slate:
    // live workflow 26). Dark: Ace twilight as Onshape
    // computes it (live dom/dark-drawing-fs-vs.json): comments #ccc,
    // keywords #cda869, strings #8f9d6a, numbers #cf6a4c, variables #7587a6.
    let dark = gpui_kit::hex_theme_active();
    let typing = &noshape_ui::t().typing;
    let mut s = HighlightStyle::default();
    match t {
        Tok::Comment => {
            s.color = Some(noshape_ui::paint(typing.comment));
            s.font_style = dark.then_some(FontStyle::Italic);
        }
        Tok::Operator => s.color = Some(noshape_ui::paint(typing.operator)),
        Tok::String => s.color = Some(noshape_ui::paint(typing.string)),
        Tok::Number => s.color = Some(noshape_ui::paint(typing.digits)),
        Tok::Keyword => s.color = Some(noshape_ui::paint(typing.keyword)),
        Tok::Variable => s.color = Some(noshape_ui::paint(typing.variable)),
        Tok::Plain => {}
    }
    s
}

impl InputHighlighter for ScriptHighlighter {
    fn language(&self) -> SharedString {
        "featurescript".into()
    }

    fn update(&mut self, _edit: Option<gpui_kit::component::input::InputEdit>, text: &gpui_kit::component::input::Rope, _folding: bool, _window: &mut Window, _cx: &mut Context<EditorState>) {
        let src = text.to_string();
        self.len = src.len();
        self.tokens = lex(&src);
    }

    fn styles(&self, range: &Range<usize>, _resolver: &dyn HighlightStyleResolver) -> Vec<(Range<usize>, HighlightStyle)> {
        let mut out = Vec::new();
        let mut at = range.start;
        let first = self.tokens.partition_point(|(r, _)| r.end <= range.start);
        for (r, t) in &self.tokens[first..] {
            if r.start >= range.end {
                break;
            }
            let s = r.start.max(range.start);
            let e = r.end.min(range.end);
            if s > at {
                out.push((at..s, HighlightStyle::default()));
            }
            if e > s {
                out.push((s..e, tok_style(*t)));
                at = e;
            }
        }
        if at < range.end {
            out.push((at..range.end, HighlightStyle::default()));
        }
        // Search pane matches: Onshape's yellow mark over the token colors.
        let marks = matches_of(self.tab);
        if marks.is_empty() {
            return out;
        }
        let found = Hsla::from(noshape_ui::role::typing_found());
        let mut split = Vec::with_capacity(out.len());
        for (r, st) in out {
            let mut at = r.start;
            for m in marks.iter().filter(|m| m.start < r.end && m.end > r.start) {
                let (s, e) = (m.start.max(r.start), m.end.min(r.end));
                if s > at {
                    split.push((at..s, st));
                }
                let mut hl = st;
                hl.background_color = Some(found);
                split.push((s..e, hl));
                at = e;
            }
            if at < r.end {
                split.push((at..r.end, st));
            }
        }
        split
    }

    fn fold_ranges(&self, text: &gpui_kit::component::input::Rope) -> Vec<gpui_kit::component::input::FoldRange> {
        let src = text.to_string();
        if src.len() == self.len { fold_lines(&src, &self.tokens) } else { fold_lines(&src, &lex(&src)) }
    }
}

#[cfg(test)]
#[path = "feature_studio_ui_tests.rs"]
mod ui_tests;

#[cfg(test)]
mod tests {
    use super::{NEW_FEATURE, Tok, changed_end, fold_lines, lex};

    /// Ace's fold arrows on New feature's text (live document/70): the two `{` lines, not defineFeature's (its last
    /// open bracket closes on the line); a fold hides through its closing line.
    #[test]
    fn fold_arrows_as_aces() {
        let folds: Vec<(usize, usize)> = fold_lines(NEW_FEATURE, &lex(NEW_FEATURE)).iter().map(|f| (f.start_line, f.end_line)).collect();
        assert_eq!(folds, vec![(3, 6), (6, 9)]);
        let src = "/* a\n b */\nconst x = [1,\n 2];\nconst s = \"(\";\n";
        let folds: Vec<(usize, usize)> = fold_lines(src, &lex(src)).iter().map(|f| (f.start_line, f.end_line)).collect();
        assert_eq!(folds, vec![(0, 2), (2, 4)]);
    }

    /// After an undo or redo the caret goes to the end of what changed (live fs-tb-redo).
    #[::core::prelude::v1::test]
    fn caret_after_undo_and_redo() {
        assert_eq!(changed_end("a\n// uip\n", "a\n// u\n"), 6, "undone: where the removed text was");
        assert_eq!(changed_end("a\n// u\n", "a\n// uip\n"), 8, "redone: after the text put back");
        assert_eq!(changed_end("x", "x"), 1);
        assert_eq!(changed_end("ä", "äb"), 3);
    }

    // Plain std test attribute (`gpui_kit::*` brings in gpui's `test` macro).
    #[::core::prelude::v1::test]
    fn lexes_featurescript() {
        let src = "FeatureScript 3095;\nimport(path : \"onshape/std/common.fs\", version : \"3095.0\");\n// hi\nexport const f = 1;";
        let toks = lex(src);
        let kinds: Vec<Tok> = toks.iter().map(|t| t.1).collect();
        assert!(kinds.contains(&Tok::Comment) && kinds.contains(&Tok::Keyword) && kinds.contains(&Tok::String) && kinds.contains(&Tok::Number));
        assert_eq!(kinds.iter().filter(|k| **k == Tok::Variable).count(), 2);
        let outline = super::outline(super::NEW_FEATURE);
        assert_eq!(outline[0].label(), "myFeature(context, id, definition)");
        assert_eq!((outline[0].from, outline[0].line), (1, 2), "the toolbar names it on its annotation line too (live workflow 26)");
        let table = "annotation { \"Table Type Name\" : \"Part faces\" }\nexport const partFaces = defineTable(function(context is Context, definition is map) returns Table\n    {\n        const columns = [tableColumnDefinition(\"faces\", \"Faces\")];\n    });";
        let names: Vec<String> = super::outline(table).iter().map(super::Symbol::label).collect();
        assert_eq!(names, ["partFaces"], "a table alone, by name; a body's const is no symbol (live workflows-1123 14 s5)");
    }

    #[::core::prelude::v1::test]
    fn a_missing_function_squiggle_covers_the_call() {
        use gpui_kit::component::input::Position;
        let src = ["    fCuboidX(context, id + \"cuboid1\", {", "            \"corner1\" : vector(0, 0, 0) * meter", "    });"];
        let at = Position { line: 0, character: 4 };
        assert_eq!(super::squiggle_end(&src, at, "Function fCuboidX with 3 argument(s) not found"), Position { line: 2, character: 6 });
        assert_eq!(super::squiggle_end(&src, at, "Variable fCuboidX not found"), Position { line: 0, character: 12 });
    }

    #[test]
    fn squiggles_cover_the_token() {
        let line = "function f() { x = 1; } y = undefinedThing + 1;";
        assert_eq!(super::squiggle_len(line, 9), 1);
        assert_eq!(super::squiggle_len(line, 15), 1);
        assert_eq!(super::squiggle_len(line, 28), "undefinedThing".len());
        assert_eq!(super::squiggle_len(line, 10), 1);
        assert_eq!(super::squiggle_len("", 3), 1);
    }
}

#[cfg(test)]
mod import_notice_tests {
    use super::studio_notices;
    use noshape_model::custom::{FeatureStudio, doc_imports};
    use noshape_model::{Document, TabContent};

    /// FS-EDITOR-IMPORT-NOTICES: a studio importing another tab of the document compiles with it in the editor (live's
    /// editor resolves imports); no "Imported element … not found".
    #[::core::prelude::v1::test]
    fn an_import_of_another_tab_resolves_in_the_editor() {
        let mut doc = Document::new();
        let common = doc.add_tab("common", TabContent::FeatureStudio(FeatureStudio::new("FeatureScript 2241;\nexport const SIZE = 3;\n")));
        let user = doc.add_tab("user", TabContent::FeatureStudio(FeatureStudio::new("")));
        let src = format!("FeatureScript 2241;\nimport(path : \"{common}\", version : \"0\");\nexport const TWICE = SIZE * 2;\n");
        let notices = studio_notices(&doc_imports(&doc), user, &src);
        assert!(notices.iter().all(|n| !n.error), "{:?}", notices.iter().map(|n| &n.message).collect::<Vec<_>>());
    }
}

#[cfg(test)]
#[path = "feature_studio_bench.rs"]
mod bench;

#[cfg(test)]
mod key_tests {
    use super::{Commit, CommitAll, RemoveLine, SearchStudios, SplitLine, fs_bindings};
    use gpui_kit::{Action as _, KeyContext, Keymap, Keystroke};

    /// Live shortcuts-1123 fsed / fsno: ⌘S / ⇧⌘S commit on a Mac (⌃S doesn't), Ctrl+S elsewhere; ⇧⌘F searches from
    /// the editor too; a Mac's editor takes Ace's ⌃B / ⌃P / ⌃H / ⌃D / ⌃O.
    #[test]
    fn the_feature_studio_takes_lives_keys_per_os() {
        let action = |mac: bool, editor: bool, key: &str| {
            let keymap = Keymap::new(fs_bindings(mac));
            let names: &[&str] = if editor { &["FeatureStudio", "Input"] } else { &["FeatureStudio"] };
            let stack: Vec<KeyContext> = names.iter().map(|n| KeyContext::parse(n).unwrap()).collect();
            let (found, _) = keymap.bindings_for_input(&[Keystroke::parse(key).unwrap()], &stack);
            found.first().map(|b| b.action().name())
        };
        assert_eq!(action(true, false, "cmd-s"), Some(Commit.name()));
        assert_eq!(action(true, false, "cmd-shift-s"), Some(CommitAll.name()));
        assert_eq!(action(true, false, "ctrl-s"), None, "⌃S doesn't commit on a Mac");
        assert_eq!(action(false, false, "ctrl-s"), Some(Commit.name()));
        assert_eq!(action(true, true, "cmd-shift-f"), Some(SearchStudios.name()), "from the editor");
        assert_eq!(action(true, true, "ctrl-o"), Some(SplitLine.name()));
        assert_eq!(action(true, true, "ctrl-b"), Some(gpui_kit::component::input::MoveLeft.name()));
        assert_eq!(action(true, true, "cmd-d"), Some(RemoveLine.name()));
        assert_eq!(action(false, true, "ctrl-d"), Some(RemoveLine.name()));
        assert_eq!(action(false, true, "ctrl-o"), None);
    }
}
