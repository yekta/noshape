//! Variable Studio tab: a document-level table of variables usable as
//! `#name` in every Part Studio of the document.

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::*;
use noshape_model::TabContent;

actions!(variable_studio, [GridTab, GridTabPrev]);

/// Tab / Shift+Tab in a Variable Studio's table walk its cells (live2 studios.json variableStudioGrid), over the
/// window's focus cycle and a field's own Tab (bound after the kit's, so they win).
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", GridTab, Some("VariableGrid")),
        KeyBinding::new("shift-tab", GridTabPrev, Some("VariableGrid")),
        KeyBinding::new("tab", GridTab, Some("VariableGrid > Input")),
        KeyBinding::new("shift-tab", GridTabPrev, Some("VariableGrid > Input")),
    ]);
}
use noshape_model::document::TabId;
use noshape_model::variables::{VarKind, VariableStudio, VsField};
use std::collections::{HashMap, HashSet};

#[path = "variable_config.rs"]
mod variable_config;

pub struct VariableStudioView {
    tab: TabId,
    doc: Entity<DocModel>,
    inputs: HashMap<String, (Entity<InputState>, String)>,
    subs: Vec<Subscription>,
    focus: FocusHandle,
    /// Table collapsed with its title caret.
    collapsed: bool,
    /// Title being renamed (more menu, Rename).
    renaming: Option<Entity<InputState>>,
    /// Shown as a table in this Part Studio's / Assembly's Variable table
    /// panel (no toolbar, button or footer; reference menu).
    host: Option<TabId>,
    /// The footer's `?` popover is open, and the footer group's bounds.
    help_open: bool,
    footer_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    /// The footer `?`: a press on it is its own toggle, not a press outside the popover.
    help_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    /// Same-document studios inserted into this one: editable tables
    /// (Onshape edits the inserted studio itself, live document/50–51).
    inserted_views: HashMap<TabId, Entity<VariableStudioView>>,
    /// The last "Collapse all tables" seen ([collapse_generation]).
    collapse_seen: u64,
    /// A header edge being dragged: its column and the guide's x in the table (its own tab only).
    col_drag: Option<(usize, f32)>,
    /// A row being dragged: the gap it would drop into and that gap's y in the table (px).
    row_drop: Option<(usize, f32)>,
    /// An invalid name Enter left in the add row, marked pink NAME_ERROR_DELAY after it while the text stays (live
    /// fsvs-feel-1118: class parameter-error 526 ms after Enter, never while typing); the timer that marks it.
    name_error: Option<String>,
    name_error_timer: Option<Task<()>>,
    /// Enter added a variable from the Name row: focus the next (empty)
    /// Name row once it's rebuilt, as Onshape does.
    focus_add_row: bool,
    /// Name, value and description cells by their input's key ("n3", "e3", "d3"; live input/variable-value-*,
    /// behaviours "Input behaviour" F, vs-rename-variable): a click focuses the cell (no text field, blue 2 px
    /// border); a typed key or a double-click opens the editor; Enter / a click away commit, Esc reverts.
    cell_focus: HashMap<String, FocusHandle>,
    cell_selected: Option<String>,
    /// After a Variable type pick, that row's type select keeps the keyboard in its search input (live
    /// vs-type-pick-then-type): the row, the input.
    type_search: Option<(usize, Entity<InputState>)>,
    cell_editing: Option<String>,
    /// A Value cell's `#` list (live vs-value-autocomplete), keyed by the cell.
    completion: Option<crate::var_complete::VarCompletion>,
    /// The rows last drawn, as the ui-parity state lists them (`ui_rows`).
    ui_drawn: Vec<serde_json::Value>,
    /// Where the rows started and what of the window was visible around them, at the last paint (`rows_on_screen`).
    rows_clip: std::rc::Rc<std::cell::Cell<Option<RowsClip>>>,
    /// The right edge's Configuration panel (variable_config.rs).
    config_open: bool,
    cfg_cell: Option<variable_config::CfgEdit>,
    cfg_folded: HashSet<String>,
    cfg_filter: Option<Entity<InputState>>,
    /// The panel's type filters (bits: list, checkbox, variable).
    cfg_kinds: u8,
    /// Add configuration input › Checkbox / Configuration variable.
    cfg_dialog: Option<variable_config::InputDialog>,
    /// The left Configurations box folded away (its edge toggle, live vs-914).
    cfg_box_collapsed: bool,
    right_fit: crate::ui::RightFit,
}

thread_local! {
    /// "Collapse all tables" per table group (a Variable Studio tab, or the
    /// Part Studio / Assembly whose Variable table panel shows the tables).
    static COLLAPSE_ALL: std::cell::RefCell<HashMap<TabId, u64>> = Default::default();
}

/// How many times "Collapse all tables" ran in `group`'s tables.
pub fn collapse_generation(group: TabId) -> u64 {
    COLLAPSE_ALL.with(|c| c.borrow().get(&group).copied().unwrap_or(0))
}

/// The "…" menu's "Collapse all tables": every table of `group` collapses.
pub fn collapse_all_tables(group: TabId, cx: &mut App) {
    COLLAPSE_ALL.with(|c| *c.borrow_mut().entry(group).or_default() += 1);
    cx.refresh_windows();
}

impl Focusable for VariableStudioView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl VariableStudioView {
    /// The variables as last drawn (the ui-parity state's `variables`): `{"name", "type", "value", "description"}`,
    /// the inserted studios' tables first, then this one's (`"title"`: its tab's name).
    pub fn ui_state(&self, cx: &App) -> serde_json::Value {
        let title = |t: TabId| match crate::variable_insert::previewing(self.tab, t) {
            true => String::new(),
            false => self.doc.read(cx).session.doc.tab(t).map(|t| t.name.clone()).unwrap_or_default(),
        };
        // A collapsed table's rows aren't shown (live: none).
        let rows = |collapsed: bool, drawn: &[serde_json::Value]| if collapsed { serde_json::json!([]) } else { serde_json::json!(drawn) };
        let mut tables: Vec<serde_json::Value> = self.inserted_views.iter().map(|(t, v)| serde_json::json!({ "title": title(*t), "collapsed": v.read(cx).collapsed, "rows": rows(v.read(cx).collapsed, &v.read(cx).ui_drawn) })).collect();
        tables.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str()));
        // Being renamed, the title reads as its field (live vs-table-rename).
        let own = self.renaming.as_ref().map(|st| st.read(cx).value().to_string()).unwrap_or_else(|| title(self.tab));
        tables.push(serde_json::json!({ "title": own, "collapsed": self.collapsed, "rows": rows(self.collapsed, &self.ui_drawn) }));
        let insert_into_all = self.studio(cx).is_some_and(|s| s.insert_into_all);
        serde_json::json!({ "tables": tables, "insert_into_all": insert_into_all, "configuration_panel": self.config_open, "configuration": self.config_open.then(|| self.ui_configuration(cx)), "help": self.help_open })
    }

    /// This studio's table as shown in another element's Variable table panel (the ui-parity state's
    /// `variables.tables[]`): `{"title", "collapsed", "rows"}`.
    pub fn ui_table(&self, cx: &App) -> serde_json::Value {
        // Untitled while Insert Variable Studio only previews it, as drawn (live vi214-move-down s8).
        let previewed = self.host.is_some_and(|h| crate::variable_insert::previewing(h, self.tab));
        // Being renamed: the box's text (live vi214-table-rename s18: "Dims" typed, before Enter).
        let title = match &self.renaming {
            _ if previewed => String::new(),
            Some(input) => input.read(cx).value().to_string(),
            None => self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default(),
        };
        let rows = if self.collapsed { Vec::new() } else { self.ui_drawn.clone() };
        serde_json::json!({ "title": title, "collapsed": self.collapsed, "rows": rows })
    }

    /// The studio's configuration inputs: `{"name", "kind": list | checkbox | variable | text, "default", "shown",
    /// "rows"}` (a list's options; `shown` the configuration the studio shows).
    fn ui_configuration(&self, cx: &App) -> Vec<serde_json::Value> {
        use noshape_model::configuration::ConfigInputKind as K;
        let Some(cfg) = self.studio(cx).map(|s| &s.configuration) else { return Vec::new() };
        cfg.inputs
            .iter()
            .map(|i| {
                let shown = cfg.value_of(&cfg.active, &i.id);
                let (kind, default, rows, shown) = match &i.kind {
                    K::List { options, default } => {
                        let name = |id: &str| options.iter().find(|o| o.id == id).map(|o| o.name.clone());
                        let mut rows: Vec<String> = options.iter().map(|o| o.name.clone()).collect();
                        // The italic add row being typed in reads as a row (live vs-cfg-list-rows: its text is drawn there).
                        let typed = self.cfg_cell.as_ref().filter(|e| e.key == format!("add-{}", i.id)).map(|e| e.input.read(cx).value().to_string());
                        rows.extend(typed.filter(|t| !t.is_empty()));
                        ("list", serde_json::json!(name(default)), rows, serde_json::json!(shown.as_deref().and_then(name)))
                    }
                    K::Checkbox { default } => ("checkbox", serde_json::json!(default), Vec::new(), serde_json::json!(shown.map(|v| v == "true"))),
                    K::Variable { default, .. } => ("variable", serde_json::json!(default.text), Vec::new(), serde_json::json!(shown)),
                    K::Text { default } => ("text", serde_json::json!(default), Vec::new(), serde_json::json!(shown)),
                };
                serde_json::json!({ "name": i.name, "kind": kind, "default": default, "shown": shown, "rows": rows })
            })
            .collect()
    }

    pub fn new(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subs = vec![cx.subscribe_in(&doc, window, |_: &mut Self, _, _: &DocEvent, _, cx| cx.notify())];
        Self {
            tab,
            doc,
            inputs: HashMap::new(),
            subs,
            focus: cx.focus_handle(),
            collapsed: false,
            renaming: None,
            host: None,
            help_open: false,
            footer_bounds: Default::default(),
            help_bounds: Default::default(),
            inserted_views: HashMap::new(),
            collapse_seen: collapse_generation(tab),
            col_drag: None,
            name_error: None,
            name_error_timer: None,
            row_drop: None,
            focus_add_row: false,
            cell_focus: HashMap::new(),
            cell_selected: None,
            type_search: None,
            cell_editing: None,
            completion: None,
            ui_drawn: Vec::new(),
            rows_clip: Default::default(),
            config_open: false,
            cfg_cell: None,
            cfg_folded: HashSet::new(),
            cfg_filter: None,
            cfg_kinds: 0,
            cfg_dialog: None,
            cfg_box_collapsed: false,
            right_fit: Default::default(),
        }
    }

    /// The studio's table inside `host`'s Variable table panel.
    pub fn new_in_panel(doc: Entity<DocModel>, tab: TabId, host: TabId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut v = Self::new(doc, tab, window, cx);
        v.host = Some(host);
        v.collapse_seen = collapse_generation(host);
        v
    }

    /// The table group this table collapses with (its host, else itself).
    fn group(&self) -> TabId {
        self.host.unwrap_or(self.tab)
    }

    /// Where this table is inserted (its host), as an insert target, with
    /// the host's references: a Variable Studio's `inserted` list, or a
    /// Part Studio's / Assembly's shown studios.
    fn host_refs(&self, cx: &App) -> Option<(crate::variable_insert::InsertTarget, Vec<noshape_model::variables::StudioRef>)> {
        let host = self.host?;
        let d = &self.doc.read(cx).session.doc;
        Some(match d.tab(host).map(|t| &t.content) {
            Some(TabContent::VariableStudio(v)) => (crate::variable_insert::InsertTarget::Studio(host), v.inserted.clone()),
            _ => (crate::variable_insert::InsertTarget::Element(host), noshape_model::variables::element_studios(d, host)),
        })
    }

    pub(crate) fn studio<'a>(&self, cx: &'a App) -> Option<&'a VariableStudio> {
        match &self.doc.read(cx).session.doc.tab(self.tab)?.content {
            TabContent::VariableStudio(v) => Some(v),
            _ => None,
        }
    }

    /// An edit of the studio; made in a Part Studio's or Assembly's panel, Undo takes it back there (live
    /// vs-ps-inserted-edit).
    fn edit(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut VariableStudio)) {
        let origin = self.host.unwrap_or(self.tab);
        self.doc.update(cx, |doc, cx| {
            doc.edit_tab_in(self.tab, origin, desc, cx, |c| {
                if let TabContent::VariableStudio(v) = c {
                    f(v)
                }
            });
        });
    }

    /// The Name cell's rename (op variable_set's): `#old` follows in every tab that sees the studio, a taken name
    /// becomes `<name>_0`; live's toast says which.
    fn rename_variable(&mut self, i: usize, name: String, cx: &mut Context<Self>) {
        if !noshape_model::variable_table::is_identifier(name.trim().trim_start_matches('#')) {
            cx.notify();
            return;
        }
        let tab = self.tab;
        let old = self.studio(cx).and_then(|s| s.variables.get(i)).map(|v| v.name.clone()).unwrap_or_default();
        let mut done = None;
        self.doc.update(cx, |d, cx| {
            let what = format!("{} :: Rename variable", d.session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default());
            d.edit_document(&what, cx, |doc| done = noshape_ops::variable_studio::rename_everywhere(doc, tab, i, &name));
        });
        let Some((new, taken, tabs)) = done else { return };
        let message = if taken { noshape_ops::variable_studio::RENAMED_TAKEN_MESSAGE.to_string() } else { noshape_ops::variable_studio::renamed_message(&old, &new, tabs.len()) };
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(message)));
    }

    /// Open a cell's editor: with the typed key (type-to-edit), or the
    /// whole text selected (double-click).
    fn start_cell_edit(&mut self, key: &str, typed: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((st, _)) = self.inputs.get(key).cloned() else { return };
        self.cell_editing = Some(key.to_string());
        self.cell_selected = Some(key.to_string());
        let typed_key = typed.is_some();
        // (Value fields don't select on focus: the caret stays after the typed key.)
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            match typed {
                Some(t) => {
                    let n = t.len();
                    s.set_value(t, window, cx);
                    s.set_selected_range(n..n, cx);
                }
                None => s.select_all(window, cx),
            }
        });
        // A typed key opens the list at once (live shortcuts-1123 vsfoc: "a" shows abs(x)).
        if typed_key
            && let Some(row) = key.strip_prefix('e').and_then(|n| n.parse::<usize>().ok())
        {
            self.value_completion(key, row, st.read(cx), cx);
        }
        cx.notify();
    }

    /// A Value cell's list for its text: the variables above the row, as the Part Studio's table (no "New variable…").
    fn value_completion(&mut self, key: &str, row: usize, st: &InputState, cx: &App) {
        let (scope, dim) = self.scope_above(row, cx);
        // No list when nothing matches (live mistake-vs-circular s4: `#height` in the first row).
        // A Number cell lists every type's units (live vs477-value-units).
        let c = if dim == Some(noshape_units::Dim::UNITLESS) {
            crate::var_complete::VarCompletion::compute_number_cell(key, st, &scope)
        } else {
            crate::var_complete::VarCompletion::compute(key, st, &scope, dim)
        };
        let c = c.map(|mut c| {
            c.new_variable = None;
            c
        });
        self.set_completion(c.filter(|c| !c.entries.is_empty()));
    }

    /// Esc in a cell's editor: back to the committed text, the cell
    /// focused.
    fn revert_cell_edit(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((st, last)) = self.inputs.get(key).cloned() {
            st.update(cx, |s, cx| s.set_value(last, window, cx));
        }
        self.cell_editing = None;
        self.cell_selected = Some(key.to_string());
        let fh = self.cell_focus_handle(key, cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    /// What a Value cell's `#` list offers in row `row`: the variables above it (with the inserted tables'), and the
    /// units of its type.
    fn scope_above(&self, row: usize, cx: &App) -> (std::collections::BTreeMap<String, noshape_units::Quantity>, Option<noshape_units::Dim>) {
        let Some(studio) = self.studio(cx) else { return Default::default() };
        let below: std::collections::HashSet<&str> = studio.variables.iter().skip(row).map(|v| v.name.as_str()).collect();
        let eval = noshape_model::variables::studio_evaluation(&self.doc.read(cx).session.doc, self.tab);
        let scope = eval.values.iter().filter(|(n, _)| !below.contains(n.as_str())).map(|(n, q)| (n.clone(), *q)).collect();
        (scope, studio.variables.get(row).and_then(|v| v.kind).and_then(|k| k.dim()))
    }

    /// The `#` list shown (or closed), as the ui-parity state's list.
    fn set_completion(&mut self, c: Option<crate::var_complete::VarCompletion>) {
        if c.is_none() && self.completion.is_some() {
            crate::ui_script::note_list(None);
        }
        self.completion = c;
    }

    /// The `#` list's entry `index` (the selected one when `None`) put in the cell; `commit`: Enter's, which then
    /// commits the cell as its Enter does.
    fn accept_completion(&mut self, index: Option<usize>, commit: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.completion.take() else { return };
        crate::ui_script::note_list(None);
        let Some((st, _)) = self.inputs.get(&c.key).cloned() else { return };
        c.accept(index, &st, window, cx);
        if commit {
            window.defer(cx, |window, cx| window.dispatch_action(Box::new(gpui_kit::component::input::Enter { secondary: false, shift: false }), cx));
        }
        cx.notify();
    }

    /// The focus handle of a cell (one per cell, always tracked, so a click
    /// can focus it right away).
    /// A Variable type picked on row `i`: its select's search input takes the keyboard. Typing shows the search in
    /// the cell; Enter picks the first type the text starts (else keeps the type) and selects the next row's type
    /// cell; Esc closes the search (live vs-type-pick-then-type).
    fn start_type_search(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { .. } => {
                let q = st.read(cx).value().trim().to_lowercase();
                let pick = (!q.is_empty()).then(|| TYPE_KINDS.iter().copied().find(|k| kind_label(*k).to_lowercase().starts_with(&q))).flatten();
                if let Some(k) = pick {
                    let units = this.doc.read(cx).session.doc.settings.units;
                    this.edit("Change variable type", cx, |s| noshape_ops::variable_studio::set_kind(s, i, k, &units));
                }
                this.type_search = None;
                let next = format!("t{}", i + 1);
                this.cell_selected = Some(next.clone());
                let fh = this.cell_focus_handle(&next, cx);
                window.focus(&fh, cx);
                cx.notify();
            }
            InputEvent::Blur if this.type_search.as_ref().is_some_and(|(_, s)| s == st) => {
                this.type_search = None;
                cx.notify();
            }
            _ => {}
        });
        self.subs.push(sub);
        st.update(cx, |s, cx| s.focus(window, cx));
        self.type_search = Some((i, st));
        cx.notify();
    }

    /// Select cell `key` (the add row's Name: its field) and give it the keyboard.
    fn select_cell(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if key == "new" {
            self.cell_selected = None;
            if let Some((st, _)) = self.inputs.get("new").cloned() {
                st.update(cx, |s, cx| s.focus(window, cx));
            }
        } else {
            self.cell_selected = Some(key.to_string());
            let fh = self.cell_focus_handle(key, cx);
            window.focus(&fh, cx);
        }
        cx.notify();
    }

    /// The grid's keys (live2 studios.json variableStudioGrid) on a selected cell: arrows move (↑ / ↓ wrap), Enter
    /// or Space edits, Backspace clears into an edit (Delete does nothing). Tab: `grid_tab_action`.
    fn grid_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // Esc while a row is dragged: the ghost and the drop line go, the release does nothing (live vs-rowdrag-1122).
        if e.keystroke.key == "escape" && cx.has_active_drag() {
            cx.stop_active_drag(window);
            self.row_drop = None;
            cx.notify();
            return true;
        }
        let m = &e.keystroke.modifiers;
        if m.control || m.alt || m.platform || self.completion.is_some() || self.type_search.is_some() {
            return false;
        }
        let n = self.studio(cx).map_or(0, |s| s.variables.len());
        let key = e.keystroke.key.as_str();
        if self.cell_editing.is_some() || !self.cell_has_keyboard(window) {
            return false;
        }
        let Some(from) = self.cell_selected.clone() else { return false };
        let to = match key {
            "up" => grid_step(&from, -1, 0, n, true),
            "down" => grid_step(&from, 1, 0, n, true),
            "left" => grid_step(&from, 0, -1, n, false),
            "right" => grid_step(&from, 0, 1, n, false),
            // Space edits as Enter does (live shortcuts-1123 vsfoc).
            "enter" | "space" | "backspace" if !from.starts_with('t') => {
                self.start_cell_edit(&from, (key == "backspace").then(String::new), window, cx);
                return true;
            }
            _ => return false,
        };
        if let Some(to) = to {
            self.select_cell(&to, window, cx);
        }
        true
    }

    /// Tab / Shift+Tab: from the selected cell, the one being edited (committed as it loses the keyboard) or the add
    /// row's field, to the next / previous cell.
    fn grid_tab_action(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        // An open `#` list takes the Tab: its entry goes in (live vs-value-autocomplete).
        if self.completion.is_some() && !back {
            self.accept_completion(None, false, window, cx);
            return;
        }
        let n = self.studio(cx).map_or(0, |s| s.variables.len());
        let in_add_row = self.inputs.get("new").is_some_and(|(st, _)| st.read(cx).focus_handle(cx).is_focused(window));
        // A name typed in the add row: Tab adds it as Enter does, the keyboard going to the next empty Name (live2
        // session-studio-1119 step 2; qa: ours kept the text and "20" made "depth20").
        if in_add_row
            && !back
            && let Some((st, _)) = self.inputs.get("new").cloned()
            && !st.read(cx).value().trim().is_empty()
        {
            st.update(cx, |_, cx| cx.emit(InputEvent::PressEnter { secondary: false, shift: false }));
            return;
        }
        let from = if in_add_row {
            Some("new".to_string())
        } else if self.cell_editing.is_some() {
            self.cell_editing.clone()
        } else {
            self.cell_selected.clone().filter(|_| self.cell_has_keyboard(window))
        };
        let Some(to) = from.and_then(|k| grid_tab(&k, back, n)) else {
            cx.propagate();
            return;
        };
        // An edited cell commits as it hands the keyboard on (live fv-1121: Tab commits and moves right).
        if let Some((st, _)) = self.cell_editing.clone().and_then(|k| self.inputs.get(&k).cloned()) {
            st.update(cx, |_, cx| cx.emit(InputEvent::Blur));
        }
        self.select_cell(&to, window, cx);
    }

    /// The column of the cell being edited, or of the selected cell holding the keyboard: its header turns grey.
    fn active_column(&self, window: &Window) -> Option<usize> {
        let key = self.cell_editing.clone().or_else(|| self.cell_selected.clone().filter(|_| self.cell_has_keyboard(window)))?;
        ["n", "t", "e", "d"].iter().position(|c| key.strip_prefix(c).is_some_and(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_digit())))
    }

    /// A table cell (not one being typed in) has the keyboard.
    fn cell_has_keyboard(&self, window: &Window) -> bool {
        self.cell_focus.values().any(|f| f.is_focused(window))
    }

    /// The add row's Name input has the focus: outlined blue (live workflow 15).
    pub(crate) fn add_name_focused(&self, window: &Window, cx: &App) -> bool {
        self.inputs.get("new").is_some_and(|(st, _)| st.read(cx).focus_handle(cx).is_focused(window))
    }

    fn cell_focus_handle(&mut self, key: &str, cx: &mut Context<Self>) -> FocusHandle {
        self.cell_focus.entry(key.to_string()).or_insert_with(|| cx.focus_handle()).clone()
    }

    /// A name or description cell: its text, selected on a click, edited on a
    /// key or a double-click (as a value cell).
    fn text_cell(&mut self, key: String, col: usize, input: &Entity<InputState>, shown: String, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = SharedString::from(format!("vs-cell-{key}"));
        if self.cell_editing.as_deref() == Some(key.as_str()) {
            let k = key.clone();
            return gpui_kit::base::input::input_frame(
                cell_div(col)
                    .id(id)
                    .map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))
                    .capture_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                        if e.keystroke.key == "escape" {
                            cx.stop_propagation();
                            this.revert_cell_edit(&k, window, cx);
                        }
                    }))
                    .child(cell_input(input, 2.)),
            )
            .into_any_element();
        }
        let fh = self.cell_focus_handle(&key, cx);
        let selected = self.cell_selected.as_deref() == Some(key.as_str()) && fh.is_focused(window);
        let (k1, k2, k3) = (key.clone(), key.clone(), key);
        noshape_ui::answering(cell_div(col), selected)
            .id(id)
            .px(noshape_ui::field_side(7.))
            .track_focus(&fh)
            .when(selected, |d| noshape_ui::cell_frame(d, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::keyed(noshape_ui::role::accent_fill())).px(noshape_ui::spaced(6.))))
            .child(div().min_w_0().truncate().child(crate::ui::user_text(shown)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                this.cell_selected = Some(k1.clone());
                let fh = this.cell_focus_handle(&k1, cx);
                window.focus(&fh, cx);
                cx.notify();
            }))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if e.click_count() >= 2 {
                    this.start_cell_edit(&k2, None, window, cx);
                }
            }))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                let m = &e.keystroke.modifiers;
                if m.control || m.alt || m.platform {
                    return;
                }
                if let Some(ch) = e.keystroke.key_char.clone().filter(|c| !c.chars().any(char::is_control)) {
                    cx.stop_propagation();
                    this.start_cell_edit(&k3, Some(ch), window, cx);
                }
            }))
            .into_any_element()
    }

    fn cell(&mut self, key: String, value: String, window: &mut Window, cx: &mut Context<Self>, commit: impl Fn(&mut Self, String, &mut Context<Self>) + 'static) -> Entity<InputState> {
        if let Some((st, last)) = self.inputs.get(&key).cloned() {
            if last != value {
                st.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
                self.inputs.insert(key, (st.clone(), value));
            }
            return st;
        }
        // The add row's cell shows Onshape's "Name" placeholder.
        let placeholder = if key == "new" { "Name" } else { "" };
        // A cell's editor opens from the cell (type-to-edit keeps the caret
        // after the key; double-click selects all itself).
        let table_cell = key != "new" && key.get(1..).is_some_and(|n| n.parse::<usize>().is_ok());
        // (Esc in a cell's editor is `revert_cell_edit`'s: the cell stays selected.)
        let st = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder).default_value(value.clone()).select_on_focus(!table_cell).revert_on_escape(!table_cell));
        let add_row = key == "new";
        let k = key.clone();
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            // The add row's name is checked as it is typed (red while invalid).
            if add_row && matches!(ev, InputEvent::Change) {
                cx.notify();
            }
            // A Value cell's `#` list: the variables above the row, as the Part Studio's table (no "New variable…").
            if let Some(row) = k.strip_prefix('e').and_then(|n| n.parse::<usize>().ok()) {
                match ev {
                    InputEvent::Change if this.cell_editing.as_deref() == Some(k.as_str()) => {
                        this.value_completion(&k, row, st.read(cx), cx);
                        cx.notify();
                    }
                    InputEvent::Blur | InputEvent::PressEnter { .. } => this.set_completion(None),
                    _ => {}
                }
            }
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let v = st.read(cx).value().to_string();
                // A cell's editor closes: Enter keeps the cell focused, a
                // click away leaves it.
                let entered = matches!(ev, InputEvent::PressEnter { .. }) && this.cell_editing.as_deref() == Some(k.as_str());
                if this.cell_editing.as_deref() == Some(k.as_str()) {
                    this.cell_editing = None;
                    if matches!(ev, InputEvent::PressEnter { .. }) {
                        // Live2 studios.json variableStudioGrid: Enter commits and moves down a row.
                        let n = this.studio(cx).map_or(0, |s| s.variables.len());
                        let below = grid_step(&k, 1, 0, n, false).unwrap_or_else(|| k.clone());
                        this.select_cell(&below, window, cx);
                    } else if this.cell_selected.as_deref() == Some(k.as_str()) {
                        this.cell_selected = None;
                    }
                    cx.notify();
                }
                // Unchanged text commits nothing (no empty undo step; Esc's
                // revert then blur stays a no-op).
                if !add_row && this.inputs.get(&k).is_some_and(|(_, last)| *last == v) {
                    if entered {
                        this.keep_failing_value(&k, window, cx);
                    }
                    return;
                }
                // The add row empties once used: Enter then the blur that
                // follows added the variable twice ("cd", "cd").
                if add_row && noshape_model::variable_table::is_identifier(v.trim().trim_start_matches('#')) {
                    st.update(cx, |s, cx| s.set_value("", window, cx));
                    if matches!(ev, InputEvent::PressEnter { .. }) {
                        this.focus_add_row = true;
                    }
                }
                // The blur after an Enter sees this text as saved.
                if !add_row && let Some(e) = this.inputs.get_mut(&k) {
                    e.1 = v.clone();
                }
                commit(this, v, cx);
                if entered {
                    this.keep_failing_value(&k, window, cx);
                }
            }
        });
        self.subs.push(sub);
        self.inputs.insert(key, (st.clone(), value));
        st
    }
}

impl VariableStudioView {
    /// Enter on a value that fails keeps that cell selected, its border red, instead of moving down a row (live2
    /// errors-1118).
    fn keep_failing_value(&mut self, k: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = k.strip_prefix('e').and_then(|n| n.parse::<usize>().ok()) else { return };
        let eval = noshape_model::variables::studio_evaluation(&self.doc.read(cx).session.doc, self.tab);
        if matches!(eval.results.get(row), Some(Err(_))) {
            self.select_cell(k, window, cx);
        }
    }
}

/// The grid's columns by their cell keys' letter: Name, Variable type, Value, Description.
const GRID_COLS: [char; 4] = ['n', 't', 'e', 'd'];

/// (row, column) of cell key `k` ("e3"); the add row's Name ("new") is row `n`.
fn grid_pos(k: &str, n: usize) -> Option<(usize, usize)> {
    if k == "new" {
        return Some((n, 0));
    }
    let c = GRID_COLS.iter().position(|c| k.starts_with(*c))?;
    Some((k.get(1..)?.parse().ok()?, c))
}

fn grid_key_at(row: usize, col: usize, n: usize) -> String {
    if row >= n { "new".into() } else { format!("{}{row}", GRID_COLS[col]) }
}

/// The cell `dr` rows and `dc` columns from `k` among `n` variables; `wrap`: past the first or last row to the other
/// end (live2: ↑ on the first row goes to the last).
fn grid_step(k: &str, dr: i32, dc: i32, n: usize, wrap: bool) -> Option<String> {
    let (r, c) = grid_pos(k, n)?;
    if r >= n || n == 0 {
        return None;
    }
    let c = c as i32 + dc;
    if !(0..4).contains(&c) {
        return None;
    }
    let r = r as i32 + dr;
    let r = if wrap { r.rem_euclid(n as i32) } else if (0..n as i32).contains(&r) { r } else { return None };
    Some(grid_key_at(r as usize, c as usize, n))
}

/// Tab (Shift+Tab) from `k`: the next (previous) cell along the rows, the last row's Description then the add row,
/// the add row then the first row's Name.
fn grid_tab(k: &str, back: bool, n: usize) -> Option<String> {
    let (r, c) = grid_pos(k, n)?;
    let at = (r * 4 + c) as i32 + if back { -1 } else { 1 };
    let at = if r >= n && !back { 0 } else { at };
    (0..=(n * 4) as i32).contains(&at).then(|| grid_key_at(at as usize / 4, at as usize % 4, n))
}

/// Onshape's table metrics (live DOM): 140 px columns, 34 px rows, `#aaa`
/// rules, `#eaeaea` title and header rows.
fn row_h() -> f32 {
    f32::from(noshape_ui::md(34.))
}

/// Whether a value is an expression (references a variable or computes),
/// rather than a plain number with an optional unit ("4 in").
/// Onshape's type names (live document/16).
fn kind_label(k: VarKind) -> &'static str {
    match k {
        VarKind::Length => "Length",
        VarKind::Angle => "Angle",
        VarKind::Number => "Number",
        VarKind::Any => "Any",
        VarKind::FromImport => "From import",
    }
}

/// A length or angle literal with more decimals than the workspace's precision, rounded to it with its unit kept
/// (live vs-value-decimals: "1.23456 mm" shows "1.235 mm", the typed text its tooltip).
fn rounded_literal(text: &str, units: &noshape_units::UnitPrefs) -> Option<String> {
    let t = text.trim();
    let n = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(t.len());
    let (number, rest) = t.split_at(n);
    let decimals = number.split_once('.').map_or(0, |(_, d)| d.len());
    let precision = match rest.trim() {
        "mm" | "cm" | "m" | "in" | "ft" | "yd" | "µm" | "um" => units.length_precision,
        "deg" | "rad" => units.angle_precision,
        _ => return None,
    } as usize;
    let value: f64 = number.parse().ok()?;
    (decimals > precision).then(|| format!("{value:.precision$}{rest}"))
}

/// A plain length written in a unit other than the document's ("2 in" in a millimetre document).
fn foreign_length(text: &str, units: &noshape_units::UnitPrefs) -> bool {
    let t = text.trim();
    let n = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(t.len());
    let (number, rest) = t.split_at(n);
    let rest = rest.trim();
    !number.is_empty() && number.parse::<f64>().is_ok() && rest != units.length.symbol() && noshape_units::LengthUnit::ALL.iter().any(|u| u.symbol() == rest)
}

fn is_expression(text: &str) -> bool {
    let t = text.trim();
    t.contains('#') || t.trim_start_matches(['-', '+']).contains(['+', '-', '*', '/', '(', '^'])
}

/// What a value cell shows at rest: an expression's result, or a length in another unit, in the document's units (live
/// vs-fs-feel-1117: "2 in" reads 50.8 mm; vs418-value-mixed-expression: "1 in + #width" 65.4 mm); a literal with more
/// decimals than the precision rounded.
fn value_at_rest(text: &str, result: Option<noshape_units::Quantity>, units: &noshape_units::UnitPrefs) -> Option<String> {
    result.filter(|_| is_expression(text) || foreign_length(text, units)).map(|q| noshape_units::format_quantity(q, units)).or_else(|| rounded_literal(text, units))
}

/// A borderless input whose text starts 7 px into its cell (Onshape), `line` px of them its cell's frame: in the new look
/// it stands where the cell's own text does.
fn cell_input(st: &Entity<InputState>, line: f32) -> Div {
    // Live (dom/caret-inputs.json): `os-param-text`, 13.33 px.
    let input = Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33));
    if noshape_ui::floating() {
        return div().flex_1().child(input.px(noshape_ui::field_side(0.) - px(line)));
    }
    div().flex_1().ml(noshape_ui::spaced(-4.)).child(input)
}

/// Column `c`'s width: a Variable Studio tab's own (its document's, while it draws: live vs-column-resize), else the
/// Part Studio Variable table's, shared by every table there (live 11-02: dragging a header edge there resizes the
/// inserted Variable Studio tables too).
fn col_w(c: usize) -> f32 {
    STUDIO_COLS.with(|w| w.get()).unwrap_or_else(crate::ui::var_col_widths)[c]
}

thread_local! {
    /// The widths of the Variable Studio tab being drawn (set around its render).
    static STUDIO_COLS: std::cell::Cell<Option<[f32; 4]>> = const { std::cell::Cell::new(None) };
}

/// A Variable Studio tab's header edge being dragged (its column).
#[derive(Clone)]
struct VsColDrag(usize);

impl Render for VsColDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A variable row being dragged: its index, its name and where the press was in the row (the ghost is drawn from the
/// row's origin).
#[derive(Clone)]
struct VsRowDrag {
    from: usize,
    name: String,
    offset: Point<Pixels>,
}

impl Render for VsRowDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Live vs-rowdrag-1122: a #1651b0 pill with the full name, 31 px high, 10 px right of the pointer and 5 px below.
        let pill = div().debug_selector(|| "vs-row-ghost".into()).h(noshape_ui::sm(31.)).px(noshape_ui::spaced(10.)).rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::on_accent(noshape_ui::role::surface_panel())).text_size(noshape_ui::text_step(14.)).flex().items_center().whitespace_nowrap().map(|d| noshape_ui::drag_pill(d, false)).child(self.name.clone());
        div().pl(self.offset.x + noshape_ui::spaced(10.)).pt(self.offset.y + noshape_ui::pill_below(5.)).child(pill)
    }
}

/// Onshape's variable types in its Variable type select's order (behaviours.md, Variable Studio).
const TYPE_KINDS: [VarKind; 5] = [VarKind::Length, VarKind::Angle, VarKind::Number, VarKind::Any, VarKind::FromImport];

/// The first row's top and the visible part of the window around the table (window y, px).
#[derive(Clone, Copy)]
struct RowsClip {
    top: f32,
    clip: (f32, f32),
}

/// Rows drawn before the table's place is known (a window's height of them).
const FIRST_ROWS: usize = 60;
/// Rows drawn above and below the visible ones (px), for wheel steps before the next frame.
const ROWS_MARGIN: f32 = 120.;

/// The rows (by their place in the table) to build: those on screen and a margin (a 500-variable table built every row
/// each frame, ~250 ms).
fn rows_on_screen(clip: Option<RowsClip>) -> (usize, usize) {
    rows_within(clip, ROWS_MARGIN)
}

fn rows_within(clip: Option<RowsClip>, margin: f32) -> (usize, usize) {
    let Some(c) = clip else { return (0, FIRST_ROWS) };
    let row = |y: f32| ((y - c.top) / row_h()).max(0.);
    (row(c.clip.0 - margin).floor() as usize, row(c.clip.1 + margin).ceil() as usize)
}

/// A name typed in the add row that can't be a variable's ("10", "1x", "10 +"): drawn red as it is typed.
/// How long after Enter an invalid name turns pink (live fsvs-feel-1118: 526 ms, the median of 10).
const NAME_ERROR_DELAY: std::time::Duration = std::time::Duration::from_millis(526);

fn invalid_name(typed: &str) -> bool {
    let name = typed.trim().trim_start_matches('#');
    !name.is_empty() && !noshape_model::variable_table::is_identifier(name)
}

fn cell_div(c: usize) -> Div {
    let cell = div().w(px(col_w(c))).h(px(row_h())).flex_none().flex().items_center().bg(noshape_ui::role::surface_cell()).border_r_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_control()));
    if c == 3 { noshape_ui::last_cell(cell, col_w(3)) } else { cell }
}

/// A variable table's "Variable type" cell: the type 7 px in, a ▾ in the text
/// colour at the right and Onshape's select list under the cell. Every variable table
/// draws it alike, a Variable Studio's or a Part Studio's own (live psb/t-807).
pub fn type_cell(id: impl Into<ElementId>, options: Vec<String>, current: usize, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Div {
    let bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
    let probe = bounds.clone();
    let on_select = std::rc::Rc::new(on_select);
    let label = options.get(current).cloned().unwrap_or_default();
    noshape_ui::answering(cell_div(1), false)
        .relative()
        // The cell's painted bounds place the select list under it.
        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        // Live (psb/t-807, dark/dk-961): an 8 x 4 solid ▾, 16 px under the
        // row's top rule, its right end 6 px from the cell's right rule.
        .child(div().absolute().right(noshape_ui::spaced(5.)).top(px(noshape_ui::padded_side(13., (noshape_ui::t().size.md.height - noshape_ui::arrow_size()) / 2.))).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::arrow_ink(noshape_ui::role::text_primary().into()))))
        .child(
            // A plain cell (a kit Button centres its label): text 7 px in, as live.
            div()
                .id(id)
                .size_full()
                .flex()
                .items_center()
                .cursor_pointer()
                .pl(noshape_ui::field_side(7.))
                .pt(noshape_ui::nudge(2.))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(label))
                .on_click(move |_, window, cx| {
                    let (options, on_select, b) = (options.clone(), on_select.clone(), bounds.get());
                    // Onshape's select list (live, document/16).
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        m = m.select_list(col_w(1)).onshape_select();
                        for (k, o) in options.iter().enumerate() {
                            let f = on_select.clone();
                            m = m.item(crate::os_menu::OsMenuItem::new(o.clone()).checked(k == current).on_click(move |_, window, cx| f(k, window, cx)));
                        }
                        m
                    });
                    crate::os_menu::open_under(b, 0., false, menu, window, cx);
                }),
        )
}

impl VariableStudioView {
    fn move_variable(&mut self, i: usize, down: bool, cx: &mut Context<Self>) {
        self.inputs.clear();
        self.edit(noshape_ops::variable_studio::move_description(down), cx, |s| noshape_ops::variable_studio::move_variable(s, i, down))
    }

    fn delete_variable(&mut self, i: usize, cx: &mut Context<Self>) {
        self.inputs.clear();
        self.edit("Delete variable", cx, |s| noshape_ops::variable_studio::delete_variable(s, i))
    }

    fn fold(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.collapsed = !self.collapsed;
        cx.notify();
    }

    /// The more menu's Rename or a click on the title: edit the studio's name in its title row.
    fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) && this.renaming.is_some() {
                let name = st.read(cx).value().trim().to_string();
                let tab = this.tab;
                this.renaming = None;
                // Enter leaves the keyboard with the studio (live vs-table-rename: focus none).
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    window.focus(&this.focus, cx);
                }
                if !name.is_empty() {
                    this.doc.update(cx, |d, cx| {
                        d.edit_document_not_undoable(&format!("Rename tab : {name}"), cx, |doc| {
                            if let Some(t) = doc.tab_mut(tab) {
                                t.name = name.clone();
                            }
                        })
                    });
                }
                cx.notify();
            }
        });
        self.subs.push(sub);
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.renaming = Some(st);
        cx.notify();
    }

    /// Tables of the Variable Studios inserted into this one, above its own
    /// (live document/48). Same-document ones are editable (edits change
    /// the inserted studio, live document/50–51); another document's are
    /// read-only.
    fn render_inserted_tables(&mut self, studio: &VariableStudio, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = studio.inserted.len();
        let target = crate::variable_insert::InsertTarget::Studio(self.tab);
        self.inserted_views.retain(|k, _| studio.inserted.iter().any(|r| r.external.is_none() && r.studio == *k));
        let mut out = Vec::new();
        for (k, r) in studio.inserted.iter().enumerate() {
            let table = if r.external.is_some() {
                crate::variable_insert::readonly_table(&self.doc, target, r, k, n, window, cx)
            } else {
                let (doc, s, host) = (self.doc.clone(), r.studio, self.tab);
                let view = self.inserted_views.entry(s).or_insert_with(|| cx.new(|cx| VariableStudioView::new_in_panel(doc, s, host, window, cx)));
                Some(view.clone().into_any_element())
            };
            out.extend(table.map(|t| div().w(px((0..4).map(col_w).sum::<f32>() + 1.)).mb(noshape_ui::spaced(12.)).child(t).into_any_element()));
        }
        out
    }

    /// Onshape's footer (live DOM): a 40 px `#eee` bar, 1 px `#ccc` top rule,
    /// centered "Insert into all Part Studios and Assemblies" with its
    /// checkbox (307x35, `#aaa` outline, left corners 5.25) and a `?` menu
    /// button (49x35).
    fn render_footer(&self, on: bool, configured: bool, cx: &mut Context<Self>) -> AnyElement {
        let variant = ButtonCustomVariant::new(cx).color(noshape_ui::role::surface_panel().into()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::role::state_hover().into()).active(noshape_ui::role::state_pressed().into()).shadow(false);
        // Live: `svg-icon-comments-checked-checkbox` (green #009400, the tick overshoots the box).
        let check = if noshape_ui::floating() {
            crate::os_ui::checkbox_box(on).into_any_element()
        } else if on {
            div().size(noshape_ui::length::glyph_xl()).child(crate::assets::icon("checked-checkbox", 20., cx)).into_any_element()
        } else {
            div().size(noshape_ui::length::glyph_xl()).flex().items_center().justify_center().child(noshape_ui::check_frame(div().size(noshape_ui::text_width(13.)).rounded(noshape_ui::corner(2.)).border_1().border_color(noshape_ui::role::text_quiet()), false)).into_any_element()
        };
        let probe = self.footer_bounds.clone();
        let help_probe = self.help_bounds.clone();
        h_flex()
            .debug_selector(|| "vs-foot".into())
            .h(noshape_ui::xl(40.))
            .flex_none()
            .justify_center()
            .bg(noshape_ui::role::surface_well())
            .border_t_1()
            .border_color(noshape_ui::role::border_field())
            .map(noshape_ui::page_foot)
            .child(
                Button::new("vs-insert-all")
                    .map(|d| crate::ui_script::mark(d, || "checkbox:Insert into all Part Studios and Assemblies".into()))
                    .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                    .custom(variant)
                    .h(noshape_ui::md(35.))
                    .px(noshape_ui::spaced(10.5))
                    .rounded_l(noshape_ui::corner(5.25))
                    .rounded_r(gpui_kit::px(0.))
                    .bg(noshape_ui::role::surface_panel())
                    .border_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .map(noshape_ui::pane_press)
                    .child(h_flex().gap(noshape_ui::check_gap(4.)).child(check).child(div().text_size(noshape_ui::text_step(14.)).child("Insert into all Part Studios and Assemblies")))
                    // A configured studio can't be inserted everywhere (live vs-905: greyed).
                    .when(configured, |b| gpui_kit::component::Disableable::disabled(b, true).opacity(noshape_ui::greyed(0.5)))
                    // Not an undo step (live vs-cfg-*: Undo stays off after ticking it).
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        // The checkbox takes the keyboard from any field (live vs-cfg-insert-all-disabled: focus none).
                        window.focus(&this.focus, cx);
                        if configured {
                            return;
                        }
                        let tab = this.tab;
                        this.doc.update(cx, |d, cx| {
                            d.edit_tab_not_undoable(tab, noshape_ops::variable_studio::insert_into_all_description(!on), cx, |c| {
                                if let TabContent::VariableStudio(v) = c {
                                    v.insert_into_all = !on;
                                }
                            })
                        });
                        cx.notify();
                    })),
            )
            .child(
                Button::new("vs-insert-all-help")
                    .map(|d| crate::ui_script::mark(d, || "button:Insert into all help".into()))
                    .child(canvas(move |b, _, _| help_probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                    .custom(variant)
                    .h(noshape_ui::md(35.))
                    .w(noshape_ui::text_width(49.))
                    .rounded_r(noshape_ui::corner(5.25))
                    .rounded_l(gpui_kit::px(0.))
                    .border_1()
                    .when(!self.help_open, |b| b.border_l_0())
                    .bg(noshape_ui::role::surface_panel())
                    .border_color(if self.help_open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() })
                    .map(noshape_ui::pane_press)
                    // ▴: the popover opens upward (live document/12, 42).
                    .child(h_flex().gap(noshape_ui::between(4.)).child(crate::assets::icon("help", 20., cx)).child(os::glyph(os::GLYPH_CARET_UP, 7., noshape_ui::role::text_primary())))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.help_open = !this.help_open;
                        cx.notify();
                    })),
            )
            .children(self.help_open.then(|| self.render_help(on, cx)))
            .into_any_element()
    }

    /// The footer `?` popover (live document/42, 45; dom/variable-studio-help-
    /// dropdown): a 355 px Bootstrap dropdown holding an info alert (14 px pad,
    /// `#def1fb` / `#b2ddf6`, `#094174`): bold title, text, "Learn more about
    /// Variable Studios" (opens noshape's README; Onshape's help is cloud).
    fn render_help(&self, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let (title, body) = if on {
            ("This Variable Studio is automatically referenced in this workspace", "Every Part Studio and Assembly in this workspace can use these variables. New ones can too.")
        } else {
            (
                "Automatically insert this Variable Studio into all Part Studios and Assemblies in this workspace",
                "Lets every Part Studio and Assembly in this workspace use these variables, including new ones. You don't have to insert them one by one.",
            )
        };
        let b = self.footer_bounds.get();
        deferred(
            anchored().anchor(Anchor::BottomLeft).position(point(b.left(), b.top() - noshape_ui::menu_gap(1.))).snap_to_window_with_margin(noshape_ui::menu_gap(4.)).child(
                div()
                    .occlude()
                    .w(noshape_ui::text_width(355.))
                    .p(noshape_ui::card_room(1.))
                    .bg(noshape_ui::role::surface_panel())
                    .border_1()
                    .border_color(noshape_ui::role::border_subtle())
                    .rounded(noshape_ui::corner(5.25))
                    .map(noshape_ui::page_popover)
                    .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                        if this.help_bounds.get().contains(&ev.position) {
                            return;
                        }
                        window.press_only_drawn();
                        this.help_open = false;
                        cx.notify();
                    }))
                    .child(
                        v_flex()
                            .p(noshape_ui::spaced(14.))
                            .gap(noshape_ui::between(21.))
                            .bg(noshape_ui::role::info_soft())
                            .border_1()
                            .border_color(noshape_ui::role::info_outline())
                            .rounded(noshape_ui::corner(5.25))
                            .text_size(noshape_ui::text_step(14.))
                            .text_color(noshape_ui::role::info_text())
                            .map(noshape_ui::note_box)
                            .child(div().font_weight(noshape_ui::bold()).child(title))
                            .child(div().child(body))
                            .map(|d| crate::ui_script::mark_message(d, || format!("{title} {body} Learn more about Variable Studios")))
                            .child(
                                div()
                                    .id("vs-help-learn")
                                    .map(|d| crate::ui_script::mark(d, || "button:Learn more about Variable Studios".into()))
                                    .cursor_pointer()
                                    .font_weight(noshape_ui::semibold())
                                    .underline()
                                    .map(noshape_ui::underlined_words)
                                    .child("Learn more about Variable Studios")
                                    .on_click(|_, _, cx| noshape_app_core::help::open("Variable Studios", cx)),
                            ),
                    ),
            ),
        )
        .with_priority(100)
        .into_any_element()
    }

    /// Tab-separated copy of the table (Onshape's "Copy table").
    fn copy_table(&self, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(noshape_ops::variable_studio::studio_table_text(studio)));
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        self.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(format!("{name} table copied to clipboard."))));
    }
}

impl Render for VariableStudioView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Its own tab draws at the widths its document keeps; in a panel the panel's.
        let widths = if self.host.is_none() { self.studio(cx).and_then(|s| <[f32; 4]>::try_from(s.column_widths.clone()).ok()) } else { None };
        STUDIO_COLS.with(|w| w.set(widths.or_else(|| self.host.is_none().then(crate::ui::var_col_widths))));
        let el = self.render_view(window, cx);
        STUDIO_COLS.with(|w| w.set(None));
        el
    }
}

impl VariableStudioView {
    fn render_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if !cx.has_active_drag() {
            self.row_drop = None;
        }
        // "Collapse all tables" ran in this table's group.
        let generation = collapse_generation(self.group());
        if generation != self.collapse_seen {
            self.collapse_seen = generation;
            self.collapsed = true;
        }
        // Shown in its active configuration (the Configuration panel's rows).
        let studio = self.studio(cx).cloned().unwrap_or_default();
        let studio = studio.configured(&studio.configuration.active).into_owned();
        let (units, title) = {
            let d = &self.doc.read(cx).session.doc;
            // A table only previewed by the Insert dialog has no title yet (live).
            let previewed = self.host.is_some_and(|h| crate::variable_insert::previewing(h, self.tab));
            (d.settings.units, if previewed { String::new() } else { d.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default() })
        };
        // Results with the tables inserted into this studio in scope.
        let eval = noshape_model::variables::studio_evaluation(&self.doc.read(cx).session.doc, self.tab);
        let view = cx.entity();
        let n = studio.variables.len();
        // In a panel the table scrolls sideways beside its names.
        let wide = self.host.is_some().then(|| noshape_ui::WideTable::new("vs-grid", window, cx));
        if let Some(wide) = &wide {
            let shown = self.cell_editing.as_ref().or(self.cell_selected.as_ref()).and_then(|k| Some((k.clone(), grid_pos(k, n)?.1)));
            wide.show(shown, &std::array::from_fn::<f32, 4, _>(col_w), noshape_ui::CellInView::Middle);
        }
        let placed = |c: usize, cell: AnyElement| match &wide {
            Some(wide) => wide.cell(c, cell, col_w(0)).into_any_element(),
            None => cell,
        };
        let plain = noshape_ui::plain_look(ButtonCustomVariant::new(cx).color(gpui_kit::transparent_white()).foreground(noshape_ui::role::text_primary().into()).hover(gpui_kit::transparent_white()).active(gpui_kit::transparent_white()).shadow(false));
        let mut rows: Vec<AnyElement> = Vec::new();
        // In a panel, a reference to single variables shows only those.
        let host_refs = self.host_refs(cx);
        let only: Option<Vec<String>> = host_refs.as_ref().and_then(|(_, refs)| refs.iter().find(|r| r.studio == self.tab).and_then(|r| r.variables.clone()));
        // In a Part Studio's or Assembly's Variable table, a variable a later
        // table (or the element's own Variable feature) redefines gets an ⓘ
        // in its Name cell (live psb t-806).
        let auto_ref = match host_refs.as_ref().map(|(t, _)| t) {
            Some(crate::variable_insert::InsertTarget::Element(host)) => noshape_model::variables::is_auto_referenced(&self.doc.read(cx).session.doc, *host, self.tab),
            _ => false,
        };
        let overwritten = match host_refs.as_ref().map(|(t, _)| t) {
            Some(crate::variable_insert::InsertTarget::Element(host)) => noshape_model::variables::overwritten(&self.doc.read(cx).session.doc, *host, self.tab),
            _ => Default::default(),
        };
        let mut drawn: Vec<serde_json::Value> = Vec::new();
        let on_screen = rows_on_screen(self.rows_clip.get());
        // A row holding the selection, an edit or a type search is built wherever it is.
        let row_of = |key: &Option<String>| key.as_deref().and_then(|k| k.get(1..)).and_then(|n| n.parse::<usize>().ok());
        let busy_rows = [row_of(&self.cell_selected), row_of(&self.cell_editing), self.type_search.as_ref().map(|t| t.0)];
        // Rows not built in a row: one spacer of their height.
        let mut skipped = 0usize;
        let mut place = 0usize;
        // A row not built still has its cells' places named for the ui-parity driver, which scrolls to them.
        let mut ghosts: Vec<(usize, String)> = Vec::new();
        // In a Part Studio's or Assembly's table, the variables this studio passes on from the tables inserted into it
        // come first, read-only (live vi145-vs-chain s24).
        let passed_on = match host_refs.as_ref().map(|(t, _)| t) {
            Some(crate::variable_insert::InsertTarget::Element(_)) => noshape_model::variables::passed_on_variables(&self.doc.read(cx).session.doc, self.tab),
            _ => Vec::new(),
        };
        for v in passed_on.iter().filter(|v| only.as_ref().is_none_or(|o| o.contains(&v.name))) {
            place += 1;
            let kind = kind_label(v.kind.unwrap_or(VarKind::Any));
            let value = noshape_units::localize(&v.expr.text);
            if crate::ui_script::active() {
                drawn.push(serde_json::json!({ "name": v.name, "type": kind, "value": value, "description": v.description }));
            }
            let text = |c: usize, t: String| placed(c, cell_div(c).px(noshape_ui::field_side(7.)).truncate().child(crate::ui::user_text(t)).into_any_element());
            rows.push(
                h_flex()
                    .border_l_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .bg(noshape_ui::sheet(noshape_ui::role::surface_panel()))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_secondary())
                    .child(text(0, v.name.clone()))
                    .child(text(1, kind.to_string()))
                    .child(text(2, value))
                    .child(text(3, v.description.clone()))
                    .into_any_element(),
            );
        }
        for (i, v) in studio.variables.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&v.name)) {
                continue;
            }
            place += 1;
            if !(on_screen.0..on_screen.1).contains(&(place - 1)) && !busy_rows.contains(&Some(i)) {
                skipped += 1;
                if crate::ui_script::active() {
                    ghosts.push((place - 1, v.name.clone()));
                    drawn.push(serde_json::json!({ "name": v.name, "type": kind_label(v.kind.unwrap_or(VarKind::Any)), "value": noshape_units::localize(&v.expr.text), "description": v.description }));
                }
                continue;
            }
            if skipped > 0 {
                rows.push(div().h(px(row_h() * skipped as f32)).flex_none().into_any_element());
                skipped = 0;
            }
            let name = self.cell(format!("n{i}"), v.name.clone(), window, cx, move |this, val, cx| this.rename_variable(i, val, cx));
            // Live (qa4 10-20): a bare number gets the workspace unit of a Length
            // / Angle variable ("5" → "5 mm"), as in the Part Studio table.
            let cell_units = units;
            // Shown in the user's decimal separator (stored canonically).
            let expr = self.cell(format!("e{i}"), noshape_units::localize(&v.expr.text), window, cx, move |this, val, cx| {
                // A configured value: the shown configuration's row.
                let scope = noshape_model::variables::studio_evaluation(&this.doc.read(cx).session.doc, this.tab);
                this.edit("Edit variable", cx, |s| noshape_ops::variable_studio::set_value(s, i, &val, &cell_units, &scope))
            });
            // Convert to expression (live 652–656, as the Part Studio table): the
            // literal shows without its quotes; a failing expression is empty
            // with "Error regenerating." as the tooltip.
            let literal = noshape_model::variable_table::string_literal(&v.description).filter(|_| v.description_expr);
            let desc_error = v.description_expr && literal.is_none() && !v.description.trim().is_empty() && noshape_units::evaluate(&v.description, &eval).is_err();
            let desc_shown = if desc_error { String::new() } else { literal.map(str::to_string).unwrap_or_else(|| v.description.clone()) };
            let desc_tip = if desc_error { Some("Error regenerating.".to_string()) } else { v.description_expr.then(|| v.description.clone()).filter(|d| !d.is_empty()) };
            let (desc_text, desc_is_expr) = (v.description.clone(), v.description_expr);
            let desc = self.cell(format!("d{i}"), desc_shown.clone(), window, cx, move |this, val, cx| {
                this.edit("Edit variable description", cx, |s| noshape_ops::variable_studio::set_description(s, i, &val))
            });
            // Onshape (behaviours.md, Variable Studio): a plain value shows as
            // typed; an expression (`#width * 2`) shows its result ("4 in")
            // until the cell is clicked; a failing one is pink with the error
            // as its tooltip.
            let (error, result) = match eval.results.get(i) {
                Some(Err(e)) => (Some(e.to_string()), None),
                Some(Ok(q)) => (None, Some(*q)),
                None => (None, None),
            };
            let editing = expr.read(cx).focus_handle(cx).is_focused(window);
            let at_rest = value_at_rest(&v.expr.text, result, &units);
            let shown = at_rest.clone().filter(|_| !editing);
            // While editing: the value it had, a grey chip over the row above (live FEEL-VS-OLD-VALUE-CHIP).
            let old_value = at_rest.unwrap_or_else(|| noshape_units::localize(&v.expr.text));
            // From import: the imported value, "Not set" before a file is picked (live vs-type-from-import).
            let import_text = (v.kind == Some(VarKind::FromImport)).then(|| v.import.as_ref().map(|imp| noshape_model::variables::import_value(&self.doc.read(cx).session.doc, imp).map(|x| x.to_string()).unwrap_or_else(|e| e)).unwrap_or_else(|| "Not set".into()));
            if crate::ui_script::active() {
                // A cell being typed in shows what's typed (live vs-edit-value: "50" before Enter).
                let value = if let Some(t) = &import_text {
                    t.clone()
                } else if editing { expr.read(cx).value().to_string() } else { shown.clone().unwrap_or_else(|| noshape_units::localize(&v.expr.text)) };
                let typed = |st: &Entity<InputState>, saved: &str| if st.read(cx).focus_handle(cx).is_focused(window) { st.read(cx).value().to_string() } else { saved.to_string() };
                drawn.push(serde_json::json!({ "name": typed(&name, &v.name), "type": kind_label(v.kind.unwrap_or(VarKind::Any)), "value": value, "description": typed(&desc, &desc_text) }));
            }
            let from_import = v.kind == Some(VarKind::FromImport);
            let cfg_value = studio.configuration.configured_cell(&v.name, VsField::Value).is_some();
            let cfg_desc = studio.configuration.configured_cell(&v.name, VsField::Description).is_some();
            let value_cell = match shown {
                // From import: the imported value and the Edit pencil (help:
                // "In the Value cell, click the Edit pencil icon").
                _ if from_import => {
                    let text = import_text.clone().unwrap_or_default();
                    let (doc, tab) = (self.doc.clone(), self.tab);
                    cell_div(2)
                        .id(("vs-val", i))
                        .px(noshape_ui::field_side(7.))
                        .gap(noshape_ui::between(4.))
                        .child(div().flex_1().min_w_0().truncate().child(text))
                        .child(div().id(("vs-edit", i)).map(|d| crate::ui_script::mark(d, || "button:Edit import".into())).flex_none().map(|d| noshape_ui::cell_icon(d, noshape_ui::field_side(7.), crate::ui::glyph("edit", 14., noshape_ui::role::text_secondary()))).cursor_pointer().tooltip(crate::ui::tooltip("Edit")).on_click(move |_, window, cx| crate::variable_import::open(doc.clone(), tab, i, window, cx)))
                        .into_any_element()
                }
                // Editing: the field inside the focused cell's blue border.
                _ if self.cell_editing.as_deref() == Some(format!("e{i}").as_str()) => {
                    let key = format!("e{i}");
                    let open = self.completion.as_ref().is_some_and(|c| c.key == key);
                    let list = self.completion.as_ref().filter(|_| open).map(|c| {
                        let (scope, _) = self.scope_above(i, cx);
                        let units = self.doc.read(cx).session.doc.settings.units;
                        crate::ui_script::note_list(Some(c.ui_state(Some((&scope, &units)))));
                        let view = cx.entity();
                        c.render(&scope, &units, move |k, window, cx| view.update(cx, |this, cx| this.accept_completion(Some(k), false, window, cx)))
                    });
                    use gpui_kit::component::input::{Enter, MoveDown, MoveUp};
                    gpui_kit::base::input::input_frame(
                        cell_div(2)
                            .id(("vs-val", i))
                            .relative()
                            .map(|d| noshape_ui::cell_editor(d, true, noshape_ui::role::accent_fill()))
                            // Esc closes an open `#` list first (live: the cell stays in edit with its text).
                            .capture_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                                if e.keystroke.key == "escape" {
                                    cx.stop_propagation();
                                    if this.completion.is_some() {
                                        this.set_completion(None);
                                        cx.notify();
                                    } else {
                                        this.revert_cell_edit(&format!("e{i}"), window, cx);
                                    }
                                }
                            }))
                            // The list open: ↑ / ↓ move, Enter inserts and commits, Tab inserts.
                            .when(open, |d| {
                                d.capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(c) = &mut this.completion {
                                        c.move_selection(-1);
                                    }
                                    cx.notify();
                                }))
                                .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                                    cx.stop_propagation();
                                    if let Some(c) = &mut this.completion {
                                        c.move_selection(1);
                                    }
                                    cx.notify();
                                }))
                                .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                                    // An entry that changes nothing ("1.23456 mm" with mm highlighted): Enter commits
                                    // (live vs-value-decimals); so does the Enter an insertion sends after itself.
                                    let Some(c) = this.completion.as_ref() else { return };
                                    let text = this.inputs.get(&c.key).map(|(st, _)| st.read(cx).value().to_string()).unwrap_or_default();
                                    if !c.enter_inserts(&text) {
                                        this.set_completion(None);
                                        return;
                                    }
                                    cx.stop_propagation();
                                    this.accept_completion(None, true, window, cx);
                                }))
                                .capture_action(cx.listener(|this, _: &crate::actions::DialogTab, window, cx| {
                                    cx.stop_propagation();
                                    this.accept_completion(None, false, window, cx);
                                }))
                            })
                            .child(cell_input(&expr, 2.))
                            // (26 px, 2 px above the cell, its right 46 px in from the cell's: live vs2-hash; light #d0dbe5, dark #4b5761: fv-1121 dark.)
                            .when(!old_value.is_empty(), |d| {
                                d.child(div().debug_selector(|| "vs-old-value".into()).absolute().top(-(noshape_ui::text_line(26.) + noshape_ui::menu_gap(4.))).right(noshape_ui::spaced(45.)).h(noshape_ui::text_line(26.)).px(noshape_ui::spaced(5.)).flex().items_center().bg(noshape_ui::role::surface_tooltip()).text_color(noshape_ui::role::text_primary()).text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold()).whitespace_nowrap().child(old_value.clone()))
                            })
                            .children(list),
                    )
                    .into_any_element()
                }
                // The cell: its value (an expression's result), the stored text
                // as the tooltip, pink with the error when it fails.
                shown => {
                    let fh = self.cell_focus_handle(&format!("e{i}"), cx);
                    // The blue border while the cell has the focus (clicking elsewhere drops it).
                    let selected = self.cell_selected.as_deref() == Some(format!("e{i}").as_str()) && fh.is_focused(window);
                    let text = shown.unwrap_or_else(|| noshape_units::localize(&v.expr.text));
                    // (A failing value's tooltip is "Error regenerating.", live vs-fs-feel-1117.)
                    let tip = if error.is_some() { "Error regenerating.".to_string() } else { noshape_units::localize(&v.expr.text) };
                    cell_div(2)
                        .id(("vs-val", i))
                        .debug_selector(move || format!("vs-val-{i}"))
                        .px(noshape_ui::field_side(7.))
                        .track_focus(&fh)
                        // (Red when it fails: live vs-fs-feel-1117 v2-06.)
                        .when(selected, |d| {
                            let line = if error.is_some() { noshape_ui::t().danger.text } else { noshape_ui::t().border.focus };
                            noshape_ui::cell_frame_in(d, line, |d| d.border(noshape_ui::strong_line()).border_color(if error.is_some() { noshape_ui::role::form_error() } else { noshape_ui::role::accent_fill() }).px(noshape_ui::spaced(6.)))
                        })
                        // Live2 vs-drag.png: a value that fails sits on live's invalid-field pink, its text unchanged.
                        .when(error.is_some(), |d| d.bg(noshape_ui::role::field_wrong_cell()))
                        .map(|d| noshape_ui::answering(d, selected))
                        // (Its tooltip centred over the cell, on the column header: live vs-fs-feel-1117 v2-06, qa
                        // VSFEEL; not at the pointer), kept on a click (live vsm-1 v10).
                        .map(|d| crate::ui::with_tip_kept_on_click(d, tip, crate::ui::TipSide::Above))
                        .child(div().min_w_0().truncate().child(text))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                            this.cell_selected = Some(format!("e{i}"));
                            let fh = this.cell_focus_handle(&format!("e{i}"), cx);
                            window.focus(&fh, cx);
                            cx.notify();
                        }))
                        .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                            if e.click_count() >= 2 {
                                this.start_cell_edit(&format!("e{i}"), None, window, cx);
                            }
                        }))
                        // Type-to-edit: the first printable key opens the editor with it.
                        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                            let m = &e.keystroke.modifiers;
                            if m.control || m.alt || m.platform {
                                return;
                            }
                            if let Some(ch) = e.keystroke.key_char.clone().filter(|c| !c.chars().any(char::is_control)) {
                                cx.stop_propagation();
                                this.start_cell_edit(&format!("e{i}"), Some(ch), window, cx);
                            }
                        }))
                        .into_any_element()
                }
            };
            let kind = v.kind.unwrap_or(VarKind::Any);
            let name_cell = self.text_cell(format!("n{i}"), 0, &name, v.name.clone(), window, cx);
            let desc_cell = self.text_cell(format!("d{i}"), 3, &desc, desc_shown, window, cx);
            let kinds = view.clone();
            let menu_view = view.clone();
            let row_name = v.name.clone();
            let draggable = self.host.is_none() && self.cell_editing.is_none();
            rows.push(
                h_flex()
                    .id(("vs-row", i))
                    // Live vs-rowdrag-1122: a row drags from 6 px, as a pill with its name.
                    .when(draggable, |d| d.drag_threshold(5.5).on_drag(VsRowDrag { from: i, name: row_name, offset: Point::default() }, |d, offset, _, cx| cx.new(|_| VsRowDrag { offset, ..d.clone() })))
                    .border_l_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .bg(noshape_ui::sheet(noshape_ui::role::surface_panel()))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_primary())
                    // Name, Variable type and Value: the row menu. (Menus open in
                    // the capture phase, so the Description cell's own menu
                    // must not sit inside this one.)
                    .child(placed(
                        0,
                        h_flex()
                            .flex_none()
                            .debug_selector(move || format!("vs-cell-n{i}"))
                            .os_context_menu_over_inputs({
                                let view = menu_view.clone();
                                move |m, _, _| row_menu(m, view.clone(), i, n)
                            })
                            .child(gpui_kit::base::input::input_frame(
                                div()
                                    .relative()
                                    .map(|d| crate::ui_script::mark(d, || format!("var_cell:{}:Name", v.name)))
                                    .child(name_cell)
                                    .when(overwritten.contains(&v.name), |d| d.child(div().id(("vs-over", i)).absolute().right(noshape_ui::spaced(8.)).top(noshape_ui::spaced(12.)).tooltip(crate::ui::tooltip("Overwritten in another variable table.")).child(crate::ui::glyph("info", 10., noshape_ui::role::text_secondary())))),
                            ))
                            .into_any_element(),
                    ))
                    .child(placed(
                        1,
                        h_flex()
                            .flex_none()
                            .debug_selector(move || format!("vs-cell-t{i}"))
                            .os_context_menu_over_inputs({
                                let view = menu_view.clone();
                                move |m, _, _| row_menu(m, view.clone(), i, n)
                            })
                            .child({
                                let current = TYPE_KINDS.iter().position(|k| *k == kind).unwrap_or(0);
                                let var_name = v.name.clone();
                                let cell = type_cell(("vs-kind", i), TYPE_KINDS.iter().map(|k| kind_label(*k).to_string()).collect(), current, move |k, window, cx| {
                                    let k = TYPE_KINDS[k];
                                    kinds.update(cx, |this, cx| {
                                        let units = this.doc.read(cx).session.doc.settings.units;
                                        this.edit("Change variable type", cx, |s| noshape_ops::variable_studio::set_kind(s, i, k, &units));
                                        // The select keeps the keyboard; From import's file is picked with the Value cell's pencil
                                        // (live vs-type-from-import: no dialog, "Not set").
                                        this.start_type_search(i, window, cx);
                                    })
                                });
                                let tkey = format!("t{i}");
                                let tfh = self.cell_focus_handle(&tkey, cx);
                                let selected = self.cell_selected.as_deref() == Some(tkey.as_str()) && tfh.is_focused(window);
                                // The search typed after a pick, over the cell (empty: unseen, still holding the keyboard).
                                let search = self.type_search.as_ref().filter(|(r, _)| *r == i).map(|(_, st)| {
                                    let shown = !st.read(cx).value().is_empty();
                                    div().absolute().inset_0().bg(noshape_ui::role::surface_panel()).when(!shown, |d| d.opacity(0.)).border_b_2().border_color(noshape_ui::keyed(noshape_ui::role::accent_fill())).flex().items_center().child(cell_input(st, 0.))
                                });
                                let cell = div()
                                    .id(("vs-kind-cell", i))
                                    .relative()
                                    .track_focus(&tfh)
                                    .child(cell)
                                    .children(search)
                                    .when(selected, |d| noshape_ui::cell_frame(d, |d| d.child(div().absolute().inset_0().border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill()))));
                                crate::ui_script::mark(cell, || format!("var_cell:{var_name}:Variable type"))
                            })
                            .into_any_element(),
                    ))
                    // Value: the row menu plus Configure… (help config-rmb-configure-01),
                    // a configured value dotted orange.
                    .child({
                        let (view, cfg, var, current, kind_now) = (menu_view.clone(), studio.configuration.clone(), v.name.clone(), v.expr.text.clone(), v.kind);
                        let cell = div()
                            .id(("vs-valcell", i))
                            .debug_selector(move || format!("vs-cell-e{i}"))
                            .relative()
                            .map(|d| crate::ui_script::mark(d, || format!("var_cell:{var}:Value")))
                            .child(value_cell)
                            .when(cfg_value, |d| d.child(variable_config::configured_outline()))
                            .os_context_menu_over_inputs(move |m, _, _| {
                                let m = row_menu(m, view.clone(), i, n);
                                variable_config::cell_menu(m, view.clone(), &cfg, (var.clone(), VsField::Value, current.clone(), kind_now))
                            });
                        placed(2, cell.into_any_element())
                    })
                    // The Description cell adds Copy | Convert to expression (or
                    // text) to the row menu (live variable-studio/01–07).
                    .child({
                        let desc_view = menu_view.clone();
                        let (cfg, var) = (studio.configuration.clone(), v.name.clone());
                        let cell = div()
                            .id(("vs-desc", i))
                            .debug_selector(move || format!("vs-cell-d{i}"))
                            .relative()
                            .map(|d| noshape_ui::last_cell(d, col_w(3)))
                            .map(|d| crate::ui_script::mark(d, || format!("var_cell:{var}:Description")))
                            .child(desc_cell)
                            .when(cfg_desc, |d| d.child(variable_config::configured_outline()))
                            .when_some(desc_tip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                            .os_context_menu_over_inputs(move |m, _, _| {
                                let (text, v) = (desc_text.clone(), desc_view.clone());
                                let m = row_menu(m, desc_view.clone(), i, n);
                                variable_config::cell_menu(m, desc_view.clone(), &cfg, (var.clone(), VsField::Description, text.clone(), None))
                                    // Live vs-desc-menu-convert: Copy only on a text description.
                                    .when(!desc_is_expr, |m| m.item(crate::os_menu::OsMenuItem::new("Copy").on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone())))))
                                    .item(crate::os_menu::OsMenuItem::new(if desc_is_expr { "Convert to text" } else { "Convert to expression" }).on_click(move |_, _, cx| {
                                        v.update(cx, |t, cx| {
                                            t.edit("Edit variable description", cx, |s| {
                                                if let Some(v) = s.variables.get_mut(i) {
                                                    v.toggle_description_expr();
                                                }
                                            })
                                        })
                                    }))
                            });
                        placed(3, cell.into_any_element())
                    })
                    .into_any_element(),
            );
        }
        if skipped > 0 {
            rows.push(div().h(px(row_h() * skipped as f32)).flex_none().into_any_element());
        }
        // The rows' place and the visible window around them, read as they're painted: a scroll or a resize that
        // shows rows not built draws again (within the margin, the rows built already show).
        let probe = {
            let clip = self.rows_clip.clone();
            canvas(
                move |b, window, _| {
                    let mask = window.content_mask().bounds;
                    let now = RowsClip { top: f32::from(b.top()), clip: (f32::from(mask.top()), f32::from(mask.bottom())) };
                    let seen = rows_within(Some(now), 0.);
                    clip.set(Some(now));
                    if seen.0 < on_screen.0 || seen.1 > on_screen.1 {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(0.))
        };
        let probe = div().relative().w_full().h(px(0.)).child(probe).children(ghosts.into_iter().flat_map(|(row, name)| {
            ["Name", "Variable type", "Value", "Description"].into_iter().enumerate().map(move |(c, col)| {
                let x: f32 = (0..c).map(col_w).sum();
                let cell = div().absolute().top(px(row_h() * row as f32)).left(px(x)).w(px(col_w(c))).h(px(row_h()));
                crate::ui_script::mark(cell, || format!("var_cell:{name}:{col}"))
            })
        }));
        // The last row: an italic "Name" cell; typing a name adds a Length
        // variable set to 0 in the document's length unit.
        let add_units = units;
        let new_name = self.cell("new".into(), String::new(), window, cx, move |this, val, cx| {
            let name = val.trim().trim_start_matches('#').to_string();
            // Live: an invalid name isn't added and stays in the cell (vs-add-variable-invalid), marked pink a moment
            // after Enter.
            if !noshape_model::variable_table::is_identifier(&name) {
                if !name.is_empty() {
                    let typed = val.clone();
                    this.name_error_timer = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(NAME_ERROR_DELAY).await;
                        this.update(cx, |this, cx| {
                            this.name_error = Some(typed);
                            cx.notify();
                        })
                        .ok();
                    }));
                }
                return;
            }
            this.inputs.remove("new");
            let Some(studio) = this.studio(cx) else { return };
            let free = noshape_ops::variable_studio::free_name(studio, &name);
            this.edit("Add variable", cx, |s| noshape_ops::variable_studio::add_variable(s, &free, &add_units));
            if free != name {
                this.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(noshape_ops::variable_studio::RENAMED_MESSAGE.into())));
            }
        });
        // Enter adds nothing for an invalid name; NAME_ERROR_DELAY later the cell turns pink (red border, pink fill) while
        // the text stays as entered (lead 11-18 on live fsvs-feel-1118: not while typing). Esc throws the text away.
        let name_bad = self.name_error.as_deref().is_some_and(|t| *t == *new_name.read(cx).value() && invalid_name(t));
        let esc_name = new_name.clone();
        // Focused, the empty Name cell is outlined blue as an edited cell (live workflow 15: after a click, after Enter).
        let name_focused = !name_bad && self.add_name_focused(window, cx);
        let add_cell = cell_div(0)
            .when(name_bad, |d| d.bg(noshape_ui::role::danger_soft()).border_1().border_color(noshape_ui::role::form_error()))
            .capture_action(cx.listener(move |_, _: &gpui_kit::component::input::Escape, window, cx| {
                if !esc_name.read(cx).value().is_empty() {
                    esc_name.update(cx, |s, cx| s.set_value("", window, cx));
                }
            }));
        if std::mem::take(&mut self.focus_add_row) {
            // After this frame, once the new row's input is laid out.
            let st = new_name.clone();
            window.defer(cx, move |window, cx| st.update(cx, |s, cx| s.focus(window, cx)));
        }
        self.ui_drawn = drawn;
        let collapsed = self.collapsed;
        let more_view = view.clone();
        let host_menu = host_refs.map(|(target, list)| {
            let k = list.iter().position(|r| r.studio == self.tab).unwrap_or(0);
            (self.doc.clone(), target, self.tab, title.clone(), k, list.len())
        });
        let group = self.group();
        let (collapse_mark, menu_mark) = (format!("button:Collapse:{title}"), format!("button:Table menu:{title}"));
        let drag_name = title.to_string();
        // In a panel the title row spans the panel (live, part-studio/77).
        let in_panel = self.host.is_some();
        let own_tab = !in_panel;
        let active = self.active_column(window);
        let table = v_flex()
            .relative()
            .when(!in_panel, |d| d.w(px((0..4).map(col_w).sum::<f32>() + 1.)))
            .when(in_panel, |d| d.w_full())
            .child(
                h_flex()
                    .shares_rows()
                    .joined()
                    .h(noshape_ui::md(35.))
                    .px(noshape_ui::spaced(6.))
                    .bg(noshape_ui::role::surface_table_head())
                    .border_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .map(noshape_ui::table_name)
                    .child(
                        h_flex()
                            .id("vs-collapse")
                            .when(noshape_ui::floating(), |d| d.h(noshape_ui::sm(26.)))
                            .joined()
                            .gap(px(noshape_ui::icon_gap(3.)))
                            .when(!noshape_ui::floating(), |d| d.cursor_pointer().on_click(cx.listener(Self::fold)))
                            // The fold glyph (the title beside it is its name's field).
                            .child(div().id("vs-fold").map(|d| crate::ui_script::mark(d, || collapse_mark)).map(|d| {
                                let arrow = crate::ui::fold_arrow(!collapsed, crate::os_ui::glyph(if collapsed { crate::os_ui::GLYPH_COLLAPSED } else { crate::os_ui::GLYPH_EXPANDED }, 10., noshape_ui::role::text_primary()));
                                if noshape_ui::floating() { noshape_ui::title_fold(d, px(0.), px(0.), arrow).on_click(cx.listener(Self::fold)) } else { d.child(arrow) }
                            }))
                            // An inserted studio's title starts with the studio icon (live
                            // part-studio/160); one there only through "Insert into all…" with
                            // the automatic-reference icon (live dom assembly-panel-variable-table).
                            .when(in_panel && !auto_ref, |r| r.child(crate::assets::icon("variable-studio", 20., cx)))
                            .when(auto_ref, |r| r.child(div().id("vs-auto-ref").map(|d| crate::ui_script::mark(d, || "button:Automatically referenced Variable Studio".into())).pl(noshape_ui::spaced(4.)).tooltip(crate::ui::tooltip("Automatically referenced Variable Studio")).child(crate::assets::icon("auto-variable-reference", 20., cx))))
                            .child(match &self.renaming {
                                Some(st) => div()
                                    .w(noshape_ui::text_width(260.))
                                    .text_size(noshape_ui::text_step(16.))
                                    .border_b_1()
                                    .border_color(noshape_ui::role::accent_fill())
                                    // Esc keeps the name: the field goes before its blur would rename.
                                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                                        if ev.keystroke.key == "escape" {
                                            cx.stop_propagation();
                                            this.renaming = None;
                                            window.focus(&this.focus, cx);
                                            cx.notify();
                                        }
                                    }))
                                    .map(noshape_ui::input_box)
                                    .child(Input::new(st).h(noshape_ui::text_line(26.)).appearance(false).text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).pl(noshape_ui::typed_side(3.))).into_any_element(),
                                // The title is its name's field: a click edits it (live vs-table-title-rename, vs-ps-inserted-drag).
                                None => div()
                                    .id("vs-title")
                                    .when(noshape_ui::floating(), |d| {
                                        let look = noshape_ui::t();
                                        noshape_ui::answering(noshape_ui::word_room(d.h(noshape_ui::sm(26.))).rounded(px(look.size.sm.radius)).px(px(look.space.sm)).mx(px(-look.space.sm)), false)
                                    })
                                    .map(|d| crate::ui_script::mark(d, || format!("table_title:{title}")))
                                    .text_size(noshape_ui::text_step(16.))
                                    .font_weight(noshape_ui::medium())
                                    .text_color(noshape_ui::role::text_primary())
                                    .cursor_text()
                                    .child(crate::ui::user_text(title))
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        cx.stop_propagation();
                                        this.start_rename(window, cx);
                                    }))
                                    .into_any_element(),
                            }),
                    )
                    // An inserted table's header drags by its empty part, the table moving among the inserted ones
                        // (live 2487: a blue pill with its name, a blue line where it lands).
                    .child(if in_panel {
                        crate::ui::var_table_drag_source(div().id("vs-header-drag").flex_1().h_full().map(|d| crate::ui_script::mark(d, || format!("table_header:{drag_name}"))), self.tab, drag_name.clone().into()).into_any_element()
                    } else {
                        div().flex_1().into_any_element()
                    })
                    .child(
                        Button::new("vs-more")
                            .map(|d| crate::ui_script::mark(d, || menu_mark))
                            .when(in_panel, |d| crate::ui_script::mark_first(d, || "panel_more:Variable table".into()))
                            .custom(plain)
                            .p_0()
                            .map(|b| noshape_ui::icon_square(b, 25., 22.))
                            // Live: `#333` dots 7 px apart (the svg ignores the link colour).
                            .child(div().mt(noshape_ui::nudge(3.)).child(crate::os_ui::glyph(crate::os_ui::GLYPH_OVERFLOW, 20., noshape_ui::role::text_primary())))
                            .on_click(move |e, window, cx| {
                                let (more_view, host_menu) = (more_view.clone(), host_menu.clone());
                                let has_inserted = !more_view.read(cx).inserted_views.is_empty();
                                // Live document/15 (own: Copy table, Rename, Collapse all tables) and
                                // part-studio/161, 165 (inserted: + Switch to, Move up/down, Edit
                                // reference…, Remove reference). "Create task…" is cloud.
                                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                let (v, v2) = (more_view.clone(), more_view.clone());
                                let item = crate::os_menu::OsMenuItem::new;
                                let m = m
                                    .dropdown()
                                    .item(item("Copy table").on_click(move |_, _, cx| v.update(cx, |t, cx| t.copy_table(cx))))
                                    .item(item("Rename").on_click(move |_, window, cx| v2.update(cx, |t, cx| t.start_rename(window, cx))));
                                let collapse = item("Collapse all tables").on_click(move |_, _, cx| collapse_all_tables(group, cx));
                                match host_menu.clone() {
                                    // An inserted table: the reference's items.
                                    Some((doc, target, me, name, k, n)) => {
                                        let (d1, d2, d3, d4) = (doc.clone(), doc.clone(), doc.clone(), doc.clone());
                                        let m = m.item(crate::os_menu::OsMenuItem::new(format!("Switch to {name}")).on_click(move |_, window, cx| crate::actions::request_activate_tab(me, window, cx)));
                                        let m = if k > 0 { m.item(item("Move up").on_click(move |_, _, cx| crate::variable_insert::move_ref(&d1, target, me, false, cx))) } else { m };
                                        let m = if k + 1 < n { m.item(item("Move down").on_click(move |_, _, cx| crate::variable_insert::move_ref(&d2, target, me, true, cx))) } else { m };
                                        // One there only through "Insert into all…" has no reference to edit or remove
                                        // (live vs-ps-own-table-menu).
                                        m.item(collapse).when(!auto_ref, |m| {
                                            m.item(item("Edit reference…").on_click(move |_, window, cx| crate::variable_insert::open_update(d4.clone(), target, me, window, cx)))
                                                .item(item("Remove reference").on_click(move |_, _, cx| crate::variable_insert::set_ref(&d3, target, me, None, cx)))
                                        })
                                    }
                                    // Own table: only with inserted tables to collapse
                                    // (live document/15 vs 49).
                                    None if has_inserted => m.item(collapse),
                                    None => m,
                                }
                            });
                                // A page's dropdown: Escape leaves it open (live vs-table-menu, as the configuration panel's ⋯).
                                crate::os_menu::mark_page_dropdown(&menu, cx);
                                crate::os_menu::open_under_pointer(e.position(), menu, window, cx);
                            }),
                    ),
            )
            .when(!collapsed, |t| {
                let head = h_flex()
                    .border_l_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .map(noshape_ui::table_top)
                    .map(noshape_ui::wide_row)
                    .when(!noshape_ui::floating(), |d| d.bg(noshape_ui::role::surface_table_head()))
                    .text_size(noshape_ui::text_step(14.))
                    .font_weight(noshape_ui::bold())
                    .text_color(noshape_ui::role::text_primary())
                    .children(["Name", "Variable type", "Value", "Description"].into_iter().enumerate().map(|(c, h)| {
                        let dragging = self.col_drag.is_some_and(|d| d.0 == c);
                        let cell = cell_div(c)
                            .bg(if active == Some(c) { noshape_ui::role::surface_table_head_on() } else { noshape_ui::role::surface_table_head() })
                            .map(|d| crate::ui_script::mark(d, move || format!("var_header:{h}")))
                            .map(noshape_ui::column_title)
                            .relative()
                            .child(h)
                            // Its own tab: a 5 px col-resize handle inside the right edge (as the Part Studio's table).
                            .when(own_tab, |d| {
                                d.child(
                                    div()
                                        .id(("vs-col", c))
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        // Live2 studios.json: the cursor turns only 3-6 px inside the edge.
                                        .right(noshape_ui::spaced(2.))
                                        .w(noshape_ui::spaced(4.))
                                        .cursor(CursorStyle::ResizeColumn)
                                        .when(dragging, |d| d.bg(noshape_ui::column_grip(noshape_ui::role::border_control())))
                                        .hover(|d| d.bg(noshape_ui::column_grip(noshape_ui::role::border_control())))
                                        .on_drag(VsColDrag(c), |d, _, _, cx| cx.new(|_| d.clone())),
                                )
                            });
                        placed(c, cell.into_any_element())
                    }))
                    // The guide follows the pointer (at least 40 px); the width applies on release as an edit.
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<VsColDrag>, _, cx| {
                        let c = e.drag(cx).0;
                        let left: f32 = 1. + (0..c).map(col_w).sum::<f32>();
                        let x = f32::from(e.event.position.x - e.bounds.left()).max(left + crate::ui::VAR_COL_MIN);
                        if this.col_drag != Some((c, x)) {
                            this.col_drag = Some((c, x));
                            cx.notify();
                        }
                    }))
                    .on_drop(cx.listener(|this, d: &VsColDrag, _, cx| {
                        if let Some((c, x)) = this.col_drag.take().filter(|x| x.0 == d.0) {
                            let mut ws: [f32; 4] = std::array::from_fn(col_w);
                            ws[c] = (x - 1. - ws[..c].iter().sum::<f32>()).round().max(crate::ui::VAR_COL_MIN);
                            this.edit(noshape_ops::variable_studio::RESIZE_COLUMN, cx, |s| s.column_widths = ws.to_vec());
                        }
                        cx.notify();
                    }));
                t.children(self.col_drag.map(|(_, x)| div().absolute().top(noshape_ui::md(35.)).bottom_0().left(px(x)).w(noshape_ui::hairline()).bg(noshape_ui::role::text_strong())))
                .on_drag_move(cx.listener(|this, e: &DragMoveEvent<VsRowDrag>, _, cx| {
                    let (Some(clip), Some(n)) = (this.rows_clip.get(), this.studio(cx).map(|s| s.variables.len())) else { return };
                    // Outside the table no drop line, and a release there does nothing (live vs-rowdrag-1122).
                    if !e.over() {
                        if this.row_drop.take().is_some() {
                            cx.notify();
                        }
                        return;
                    }
                    let gap = ((f32::from(e.event.position.y) - clip.top) / row_h()).round().clamp(0., n as f32);
                    let at = (gap as usize, clip.top - f32::from(e.bounds.top()) + gap * row_h());
                    if this.row_drop != Some(at) {
                        this.row_drop = Some(at);
                        cx.notify();
                    }
                }))
                .on_drop(cx.listener(|this, d: &VsRowDrag, _, cx| {
                    if let Some((gap, _)) = this.row_drop.take() {
                        let to = if gap > d.from { gap - 1 } else { gap };
                        if to != d.from {
                            this.inputs.clear();
                            this.cell_selected = None;
                            this.edit(noshape_ops::variable_studio::move_description(to > d.from), cx, |s| noshape_ops::variable_studio::move_variable_to(s, d.from, to));
                        }
                    }
                    cx.notify();
                }))
                .children(self.row_drop.map(|(_, y)| {
                    // The drop line: 2 px blue across the table, a hollow dot at its left end.
                    noshape_ui::drop_line(false, -y, || {
                        div().absolute().left_0().right_0().top(px(y - 1.)).h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill()).child(div().absolute().left(noshape_ui::spaced(-3.)).top(noshape_ui::spaced(-2.)).size(noshape_ui::dot(6.)).rounded(noshape_ui::round()).border_1().border_color(noshape_ui::role::accent_fill()).bg(noshape_ui::role::surface_panel()))
                    })
                }))
                .key_context("VariableGrid")
                .on_action(cx.listener(|this, _: &GridTab, window, cx| this.grid_tab_action(false, window, cx)))
                .on_action(cx.listener(|this, _: &GridTabPrev, window, cx| this.grid_tab_action(true, window, cx)))
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if this.grid_key(e, window, cx) {
                        cx.stop_propagation();
                    }
                }))
                .child({
                    let grid = v_flex().debug_selector(|| "vs-grid".into()).child(head).child(probe).children(rows).when(only.is_none(), |t| {
                        // The add row's other columns are one borderless cell band
                        // (live dark/dk-961: `#1c1c1c` across them).
                        t.child(h_flex().child(placed(0, gpui_kit::base::input::input_frame(add_cell.border_l_1().when(noshape_ui::floating(), |d| d.w(px(col_w(0) + 1.))).when(name_focused, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::keyed(noshape_ui::role::accent_fill()))).map(|d| crate::ui_script::mark(d, || "var_cell:Name".into())).child(cell_input(&new_name, if name_focused { 1. } else { 0. }))).into_any_element())).child(placed(1, div().w(px(col_w(1) + col_w(2) + col_w(3))).h(px(row_h())).flex_none().bg(noshape_ui::role::surface_cell()).into_any_element())))
                    });
                    match &wide {
                        Some(wide) => wide.clone().table(grid),
                        None => grid.into_any_element(),
                    }
                })
            });
        if self.host.is_some() {
            return v_flex().track_focus(&self.focus).child(table).into_any_element();
        }
        // Onshape: "Insert Variable Studio" (178x35, `#aaa` outline, radius
        // 5) centered above the tables; it opens the Insert Variable Studio
        // dialog for this studio.
        let doc = self.doc.clone();
        let me = self.tab;
        let insert = Button::new("vs-insert")
            .map(|d| crate::ui_script::mark(d, || "button:Insert Variable Studio".into()))
            .custom(ButtonCustomVariant::new(cx).color(noshape_ui::role::surface_panel().into()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::button_pointed(noshape_ui::role::state_hover())).active(noshape_ui::button_pointed(noshape_ui::role::state_pressed())).shadow(false))
            .h(noshape_ui::md(35.))
            .px(noshape_ui::spaced(10.5))
            .rounded(noshape_ui::corner(5.25))
            .border_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .map(noshape_ui::pane_button)
            .child(h_flex().gap(px(noshape_ui::icon_gap(3.))).child(crate::assets::icon("insert-variable", 20., cx)).child(div().text_size(noshape_ui::text_step(14.)).child("Insert Variable Studio")))
            .tooltip("Insert Variable Studio")
            .on_click(move |_, window, cx| crate::variable_insert::open(doc.clone(), crate::variable_insert::InsertTarget::Studio(me), window, cx));
        let inserted = self.render_inserted_tables(&studio, window, cx);
        let footer = self.render_footer(studio.insert_into_all, !studio.configuration.is_empty(), cx);
        // The Configuration panel's button on the right edge, centred (live
        // document/10); the panel to its right when open (help config-panel-02).
        let tab = self.render_config_tab(cx);
        let raw = self.studio(cx).cloned().unwrap_or_default();
        let configured = !raw.configuration.is_empty();
        let left = if configured && !self.cfg_box_collapsed { f32::from(variable_config::config_box_w()) } else { 0. };
        crate::ui::fit_right_panel(&mut self.right_fit, self.config_open, None, left + noshape_ui::sheet_sides(), false, window);
        let panel = if self.config_open { Some(self.render_config_panel(&raw, window, cx)) } else { None };
        let config_box = if self.cfg_box_collapsed { None } else { self.render_config_box(&raw, cx) };
        // The box's edge toggle (live vs-914 x 627–659, centred).
        let box_toggle = configured.then(|| {
            div()
                .id("vs-cfg-box-toggle")
                .occlude()
                .w(noshape_ui::md(33.))
                .h(noshape_ui::md(34.))
                .ml(noshape_ui::spaced(-1.))
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                .map(noshape_ui::pane_button)
                .when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.control)))
                .child(crate::assets::icon("treelist", 20., cx))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.cfg_box_collapsed = !this.cfg_box_collapsed;
                    cx.notify();
                }))
        });
        let input_dialog = if self.config_open { self.render_input_dialog(cx) } else { None };
        // Onshape: the undo / redo toolbar, then the button and the table.
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            // Live 2476: Ctrl+Z does nothing while a table cell has the keyboard (the toolbar's Undo still undoes).
            .on_action(cx.listener(|this, _: &crate::actions::Undo, window, cx| {
                if !this.cell_has_keyboard(window) {
                    cx.propagate();
                }
            }))
            .bg(if noshape_ui::floating() { noshape_ui::paint(noshape_ui::t().surface.app) } else { noshape_ui::role::surface_panel().into() })
            .child(noshape_ui::page_toolbar(crate::ui::toolbar().child(crate::ui::undo_redo(&self.doc, cx))))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .map(noshape_ui::studio_sheet)
                    .on_drag_move(|e: &DragMoveEvent<crate::ui::RightSplitDrag>, window, cx| {
                        crate::ui::drag_right_panel(e, crate::ui::RightPane::Model, noshape_ui::sheet_pad(), None, window, cx);
                    })
                    .children(config_box)
                    .child(
                        v_flex()
                            .relative()
                            .map(crate::ui::graphics_share)
                            .h_full()
                            // Centred where there is room; a table wider than that starts at its left edge and scrolls sideways.
                            .child(
                                v_flex().id("vars").debug_selector(|| "vs-rows".into()).flex_1().min_h_0().w_full().items_start().overflow_scroll().child(
                                    v_flex()
                                        .flex_none()
                                        .min_w_full()
                                        .pt(noshape_ui::spaced(5.))
                                        .when(noshape_ui::floating(), |d| d.px(px(noshape_ui::t().form.pad)))
                                        .items_center()
                                        .child(div().shares_rows().pb(noshape_ui::spaced(2.)).child(insert))
                                        .children(inserted)
                                        .child(table),
                                ),
                            )
                            .child(footer)
                            .when(panel.is_some(), |d| d.child(crate::ui::right_splitter_outside()))
                            .child(div().debug_selector(|| "vs-config-tab".into()).absolute().right_0().top_0().bottom_0().flex().items_center().child(tab))
                            .children(box_toggle.map(|t| div().absolute().left_0().top_0().bottom_0().flex().items_center().child(t)))
                            .children(input_dialog),
                    )
                    .children(panel),
            )
            .into_any_element()
    }
}

/// A variable row's right-click menu: Delete, then Move up / Move down where
/// the row has neighbours (live variable-studio/01–07).
fn row_menu(m: crate::os_menu::OsMenu, view: Entity<VariableStudioView>, i: usize, n: usize) -> crate::os_menu::OsMenu {
    let (v1, v2, v3) = (view.clone(), view.clone(), view);
    let m = m.item(crate::os_menu::OsMenuItem::new("Delete").on_click(move |_, _, cx| v1.update(cx, |t, cx| t.delete_variable(i, cx))));
    let m = if i > 0 { m.item(crate::os_menu::OsMenuItem::new("Move up").on_click(move |_, _, cx| v2.update(cx, |t, cx| t.move_variable(i, false, cx)))) } else { m };
    if i + 1 < n { m.item(crate::os_menu::OsMenuItem::new("Move down").on_click(move |_, _, cx| v3.update(cx, |t, cx| t.move_variable(i, true, cx)))) } else { m }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live2 studios.json variableStudioGrid: arrows move one cell, ↑ on the first row wraps to the last (↓ the
    /// other way), sideways stops at the table's edge; Enter after an edit goes down a row and not past the last.
    #[::core::prelude::v1::test]
    fn arrows_move_a_cell_and_wrap_up_and_down() {
        assert_eq!(grid_step("e0", -1, 0, 3, true).as_deref(), Some("e2"));
        assert_eq!(grid_step("e2", 1, 0, 3, true).as_deref(), Some("e0"));
        assert_eq!(grid_step("n1", 0, 1, 3, false).as_deref(), Some("t1"));
        assert_eq!(grid_step("n1", 0, -1, 3, false), None);
        assert_eq!(grid_step("d1", 0, 1, 3, false), None);
        assert_eq!(grid_step("d1", 1, 0, 3, false).as_deref(), Some("d2"), "Enter: the cell below");
        assert_eq!(grid_step("d2", 1, 0, 3, false), None, "not past the last row");
        assert_eq!(grid_step("new", -1, 0, 3, true), None, "the add row is its field's");
    }

    /// Tab walks right along the rows, from the last Description to the add row and from the add row back to the
    /// first row's Name; Shift+Tab walks back.
    #[::core::prelude::v1::test]
    fn tab_walks_the_rows_and_the_add_row() {
        assert_eq!(grid_tab("n0", false, 2).as_deref(), Some("t0"));
        assert_eq!(grid_tab("d0", false, 2).as_deref(), Some("n1"));
        assert_eq!(grid_tab("d1", false, 2).as_deref(), Some("new"));
        assert_eq!(grid_tab("new", false, 2).as_deref(), Some("n0"));
        assert_eq!(grid_tab("new", true, 2).as_deref(), Some("d1"));
        assert_eq!(grid_tab("n1", true, 2).as_deref(), Some("d0"));
        assert_eq!(grid_tab("n0", true, 2), None);
        assert_eq!(grid_tab("new", false, 0).as_deref(), Some("new"), "no rows: the add row keeps it");
    }
}

#[cfg(test)]
#[path = "variable_bench.rs"]
mod bench;

#[cfg(test)]
#[path = "variable_feel_tests.rs"]
mod feel_tests;
