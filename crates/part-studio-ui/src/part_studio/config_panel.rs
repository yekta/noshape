//! Right-hand Part Studio panel: variable table and configurations
//! (inputs, current configuration, configured feature parameters).

use super::PartStudioView;
use crate::theme::p;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use crate::os_menu::OsContextMenuExt as _;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::*;
use crate::ui::TipExt as _;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, ConfiguredParam};
use noshape_model::params::ParamValue;
use noshape_model::reference::FeatureId;
use noshape_model::partstudio::PartStudio;

/// How high the strip is that a drag of the configurations' lower edge takes hold of.
const BOX_GRIP: Pixels = px(8.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightPanel {
    Appearance,
    Variables,
    Configurations,
    CustomTables,
    HoleTable,
    Inspection,
    SheetMetal,
    CutList,
}

/// Commit action of a panel text cell (gets the cell's text).
pub(super) type CellCommit = std::rc::Rc<dyn Fn(&mut PartStudioView, String, &mut Context<PartStudioView>)>;
/// An input ⋯ menu entry's action.
type MenuAction = Box<dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)>;

/// The key of a value's field in the Configurations box, before its input's id.
const CFG_BOX_VALUE: &str = "cfgbox-val-";

/// `cfg_enter_next`'s mark for "below a List's last row": its add row (followed by the input's id).
const CFG_ADD_ROW: &str = "add-row:";

impl PartStudioView {
    /// The configuration as its table shows it: an open feature dialog's committed values in the active row (live
    /// cf469-configure-from-dialog s31: Enter in a configured Depth writes the table before ✓).
    pub(super) fn shown_configuration(&self, cx: &App) -> Option<noshape_model::configuration::Configuration> {
        let studio = self.studio(cx)?;
        let mut cfg = studio.configuration.clone();
        let Some(e) = self.edit.as_ref().filter(|e| !e.is_new) else { return Some(cfg) };
        let Some(base) = studio.features.get(e.index) else { return Some(cfg) };
        let mut draft = e.dialog.read(cx).row_feature();
        cfg.store_edit(base, &mut draft, &self.config_values);
        Some(cfg)
    }

    /// Commit the cell that had the focus at the last render if the focus has
    /// left it (clicking another cell or elsewhere), like Onshape's commit on
    /// blur. Called at the start of every panel render.
    fn commit_unfocused_cell(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.panel_focused.clone() else { return };
        let Some((st, last)) = self.panel_inputs.get(&key).cloned() else {
            self.panel_focused = None;
            return;
        };
        if st.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        self.panel_focused = None;
        let text = st.read(cx).value().to_string();
        if text != last
            && let Some(commit) = self.panel_commits.get(&key).cloned()
        {
            commit(self, text, cx);
        }
    }

    pub(super) fn toggle_panel(&mut self, panel: RightPanel, window: &mut Window, cx: &mut Context<Self>) {
        self.right_panel = if self.right_panel == Some(panel) { None } else { Some(panel) };
        self.ui.show_code = None;
        self.ui.pvar_cell = None;
        // The click takes the keyboard off the Configurations box's list (live config-panel-close-keeps-config).
        if self.ui.cfg_selects.values().any(|(s, _)| s.read(cx).has_focus(window)) {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    pub(super) fn edit_config(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut PartStudio)) {
        let mut repaired = Vec::new();
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, desc, cx, |ps| {
                f(ps);
                // Help "Repairing visibility conditions": conditions naming
                // deleted inputs or options are removed, with a warning.
                repaired = ps.configuration.repair_visibility();
            });
        });
        self.place_edit(cx);
        if !repaired.is_empty() {
            self.flash_info(format!("Visibility conditions for {} were updated", repaired.join(", ")), cx);
        }
    }

    /// An edit of the Part Studio's own variables: with a sketch or dialog open it is one of that one's Undo steps.
    pub(super) fn edit_variables(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut PartStudio)) {
        let undo_top = self.doc.read(cx).session.undo_tops().0;
        self.edit_config(desc, cx, f);
        if self.doc.read(cx).session.undo_tops().0 != undo_top
            && let Some(e) = &mut self.edit
        {
            e.history.doc_step(&e.dialog.read(cx).feature);
        }
    }

    /// "Configuration visibility conditions" for every input (`input` None)
    /// or one; Save stores the inputs' conditions.
    pub(super) fn open_visibility_conditions(&mut self, input: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cfg) = self.studio(cx).map(|s| s.configuration.clone()) else { return };
        let view = cx.entity().downgrade();
        let values = self.config_values.clone();
        crate::config_visibility::open(
            cfg,
            values,
            input,
            move |edited, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.edit_config(noshape_ops::config::EDIT_VISIBILITY, cx, |ps| {
                        for i in &mut ps.configuration.inputs {
                            if let Some(e) = edited.inputs.iter().find(|e| e.id == i.id) {
                                i.visible_when = e.visible_when.clone();
                            }
                        }
                    });
                    this.config_dirty(cx);
                });
            },
            window,
            cx,
        );
    }

    /// A text cell bound to a stable key; `commit` runs on Enter/blur.
    /// The Variable table column whose Name, Value or Description cell has the keyboard.
    pub(super) fn focused_var_column(&self, window: &Window, cx: &App) -> Option<usize> {
        self.panel_inputs.iter().filter(|(_, (st, _))| st.read(cx).focus_handle(cx).is_focused(window)).find_map(|(k, _)| {
            [("pvar-name-", 0), ("pvar-value-", 2), ("pvar-desc-", 3)].into_iter().find(|(p, _)| k.starts_with(p)).map(|(_, c)| c)
        })
    }

    pub(super) fn cell_input(&mut self, key: String, value: String, window: &mut Window, cx: &mut Context<Self>, commit: impl Fn(&mut Self, String, &mut Context<Self>) + 'static) -> Entity<InputState> {
        let commit: CellCommit = std::rc::Rc::new(commit);
        // The newest closure (it captures the current ids).
        self.panel_commits.insert(key.clone(), commit.clone());
        if let Some((st, last)) = self.panel_inputs.get(&key).cloned() {
            let focused = st.read(cx).focus_handle(cx).is_focused(window);
            if focused && last != value && st.read(cx).value() == last.as_str() {
                // Just committed and rewritten (live: "25" + Enter shows
                // "25 mm" at once, still selected).
                self.panel_focused = Some(key.clone());
                st.update(cx, |s, cx| {
                    s.set_value(value.clone(), window, cx);
                    s.select_all(window, cx);
                });
                self.panel_inputs.insert(key.clone(), (st.clone(), value));
            } else if focused {
                self.panel_focused = Some(key.clone());
            } else if last != value {
                // The model value changed underneath (undo, other edits).
                st.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
                self.panel_inputs.insert(key.clone(), (st.clone(), value));
            }
            return st;
        }
        let st = cx.new(|cx| InputState::new(window, cx).default_value(value.clone()));
        let k = key.clone();
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            // A Value cell's autofill (live 11-02: `#` lists the variables above the row with their values).
            if let Some((dim, vars)) = this.ui.var_scope.get(&k) {
                match ev {
                    InputEvent::Change => {
                        this.ui.cell_completion = crate::var_complete::VarCompletion::compute(&k, st.read(cx), vars, *dim).map(|mut c| {
                            // No "New variable…" in a table (live).
                            c.new_variable = None;
                            c
                        });
                        cx.notify();
                    }
                    InputEvent::Blur if this.ui.cell_completion.as_ref().is_some_and(|c| c.key == k) => {
                        this.ui.cell_completion = None;
                        cx.notify();
                    }
                    _ => {}
                }
            }
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let v = st.read(cx).value().to_string();
                if let Some(input) = k.strip_prefix(CFG_BOX_VALUE) {
                    if this.config_value_emptied(input, &v, cx) {
                        let was = this.panel_inputs.get(&k).map(|e| e.1.clone()).unwrap_or_default();
                        crate::ui::put_back(st, was, window, cx);
                        return;
                    }
                    if matches!(ev, InputEvent::PressEnter { .. }) {
                        st.update(cx, |s, cx| s.select_all(window, cx));
                    }
                }
                // A refused value isn't committed and keeps the focus (live
                // Variable table: Enter on an invalid name does nothing).
                if this.panel_checks.get(&k).is_some_and(|ok| !ok(&v)) {
                    return;
                }
                // Committed: losing the focus later must not commit it again
                // (qa4 Fixed 9: Enter then the Blur that follows added an
                // add-row variable twice). An unchanged value commits nothing.
                let last = this.panel_inputs.get(&k).map(|e| e.1.clone());
                if let Some(e) = this.panel_inputs.get_mut(&k) {
                    e.1 = v.clone();
                }
                if last.as_deref() != Some(v.as_str()) {
                    commit(this, v, cx);
                }
                // A configured value: Enter frames the cell below (live2 config.json: commits and moves the selection
                // down one row).
                if matches!(ev, InputEvent::PressEnter { .. })
                    && let Some(next) = this.ui.cfg_enter_next.get(&k).cloned()
                {
                    // Below a List's last row: its add row takes the keyboard.
                    if let Some(iid) = next.strip_prefix(CFG_ADD_ROW) {
                        this.ui.cfg_framed = None;
                        this.ui.cfg_focus_new_row = Some(iid.to_string());
                        cx.notify();
                        return;
                    }
                    let f = cx.focus_handle();
                    window.focus(&f, cx);
                    this.ui.cfg_framed = Some((next, f));
                    cx.notify();
                    return;
                }
                // Configured properties: Enter moves to the cell below.
                if matches!(ev, InputEvent::PressEnter { .. })
                    && let Some(next) = this.cp_neighbour(&k, 1, 0)
                {
                    next.update(cx, |s, cx| s.focus(window, cx));
                    return;
                }
                // Enter hands the keyboard back to the Part Studio (its
                // shortcuts work again), like Onshape; the Configurations box's field keeps it, its value selected
                // (live config-variable-input-change).
                // A Variable table cell: Enter and Tab leave it selected (live vt469-value-commit-keys); a blur to
                // elsewhere (a press in the graphics, s35) leaves the table, nothing lit.
                if this.ui.pvar_cell.as_ref().is_some_and(|(c, editing)| *c == k && *editing) {
                    let enter = matches!(ev, InputEvent::PressEnter { .. });
                    this.ui.pvar_cell = (enter || this.panel_row_focus.is_focused(window)).then(|| (k.clone(), false));
                    if enter {
                        window.focus(&this.panel_row_focus, cx);
                    }
                    cx.notify();
                    return;
                }
                if matches!(ev, InputEvent::PressEnter { .. }) && !k.starts_with(CFG_BOX_VALUE) {
                    let fh = this.focus_handle(cx);
                    window.focus(&fh, cx);
                }
            }
        });
        self.panel_subs.push(sub);
        self.panel_inputs.insert(key, (st.clone(), value));
        st
    }

    /// A Value cell's autofill entry `index` (the selected one when `None`) inserted; Enter commits the cell
    /// with it as well (live 11-02: "(#" + Enter on "#h" committed "(#h").
    pub(super) fn accept_cell_completion(&mut self, index: Option<usize>, commit: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.ui.cell_completion.take() else { return };
        let Some((st, last)) = self.panel_inputs.get(&c.key).cloned() else { return };
        let before = st.read(cx).value().to_string();
        let Some(text) = c.accept(index, &st, window, cx) else { return };
        if commit && text != last {
            if let Some(e) = self.panel_inputs.get_mut(&c.key) {
                e.1 = text.clone();
            }
            if let Some(f) = self.panel_commits.get(&c.key).cloned() {
                f(self, text.clone(), cx);
            }
        }
        // Enter on an entry the text already ends with ("30 mm", "mm" highlighted) is a plain Enter: a Variable table
        // cell is left selected (live hm1221-userflow2 s311).
        if commit && text == before && self.ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *k == c.key && *editing) {
            self.ui.pvar_cell = Some((c.key.clone(), false));
            window.focus(&self.panel_row_focus, cx);
        }
        cx.notify();
    }

    /// A Variable table cell around its input: a press selects it (the keyboard on the panel's row focus, live "other"),
    /// a double click edits it with its text selected; while edited Esc changes nothing and Tab commits it, selected
    /// (live vt469-value-commit-keys s21-s27).
    fn pvar_cell(&self, key: String, input: AnyElement, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let state = self.ui.pvar_cell.as_ref().filter(|(k, _)| *k == key).map(|(_, editing)| *editing);
        let framed = state == Some(true) || (state == Some(false) && self.panel_row_focus.is_focused(window));
        let (k1, k2, k3) = (key.clone(), key.clone(), key);
        let selector = k1.clone();
        div()
            .id(SharedString::from(format!("pvar-cell-wrap-{selector}")))
            .debug_selector(move || format!("pvar-cell:{selector}"))
            .relative()
            .child(input)
            .when(framed, |d| noshape_ui::cell_frame(d, |d| d.child(div().absolute().inset_0().border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill()))))
            // After the input's own press (a row drag by its name still starts).
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                if this.ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *k == k1 && *editing) {
                    return;
                }
                if e.click_count >= 2 {
                    this.start_pvar_edit(&k1, None, window, cx);
                    return;
                }
                this.ui.pvar_cell = Some((k1.clone(), false));
                this.ui.pvar_unlit = false;
                window.focus(&this.panel_row_focus, cx);
                cx.notify();
            }))
            .capture_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                if !this.ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *k == k2 && *editing) || this.ui.cell_completion.as_ref().is_some_and(|c| c.key == k2) {
                    return;
                }
                if e.keystroke.key == "escape" {
                    cx.stop_propagation();
                }
            }))
            // Tab reaches the input as its IndentInline action (no key listener sees it). An open completion takes its
            // highlighted row first (live vt469-value-commit-keys s28: "36 mm" with "mm" listed, still selected).
            .capture_action(cx.listener(move |this, _: &gpui_kit::component::input::IndentInline, window, cx| {
                if this.ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *k == k3 && *editing) {
                    cx.stop_propagation();
                    if this.ui.cell_completion.as_ref().is_some_and(|c| c.key == k3) {
                        this.accept_cell_completion(None, false, window, cx);
                    }
                    window.focus(&this.panel_row_focus, cx);
                }
            }))
    }

    /// Edit Variable table cell `key`: with the typed key (type to edit), else its whole text selected.
    fn start_pvar_edit(&mut self, key: &str, typed: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((st, _)) = self.panel_inputs.get(key).cloned() else { return };
        self.ui.pvar_cell = Some((key.to_string(), true));
        self.ui.pvar_unlit = false;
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
        cx.notify();
    }

    /// A Variable table cell is selected and has the keyboard, not being edited.
    pub(super) fn pvar_cell_selected(&self, window: &Window) -> bool {
        matches!(self.ui.pvar_cell, Some((_, false))) && self.panel_row_focus.is_focused(window)
    }

    /// A key on the selected Variable table cell: a character starts its edit with it, before any shortcut takes it
    /// (`#` is Shift+3's View left: live vt469-value-expression s16). True when it did.
    pub(super) fn pvar_cell_key(&mut self, ks: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((key, false)) = self.ui.pvar_cell.clone() else { return false };
        let m = &ks.modifiers;
        if !self.panel_row_focus.is_focused(window) || m.control || m.alt || m.platform {
            return false;
        }
        let Some(ch) = ks.key_char.clone().filter(|c| !c.chars().any(char::is_control)) else { return false };
        self.start_pvar_edit(&key, Some(ch), window, cx);
        true
    }

    /// Cell `key`'s autofill list under it while open: ↑ / ↓ move, Enter inserts and commits, Tab inserts, Esc closes.
    fn with_cell_completion(&self, cell: Stateful<Div>, key: &str, scope: &std::collections::BTreeMap<String, noshape_units::Quantity>, cx: &mut Context<Self>) -> Stateful<Div> {
        use gpui_kit::component::input::{Enter, Escape, MoveDown, MoveUp};
        let units = self.doc.read(cx).session.doc.settings.units;
        let completion = self.ui.cell_completion.as_ref().filter(|c| c.key == key).map(|c| {
            let view = cx.entity();
            c.render(scope, &units, move |i, window, cx| view.update(cx, |this, cx| this.accept_cell_completion(Some(i), false, window, cx)))
        });
        fn open(this: &PartStudioView, key: &str) -> bool {
            this.ui.cell_completion.as_ref().is_some_and(|c| c.key == key)
        }
        let (k1, k2, k3, k4, k5) = (key.to_string(), key.to_string(), key.to_string(), key.to_string(), key.to_string());
        cell.children(completion)
            .capture_action(cx.listener(move |this, _: &MoveUp, _, cx| {
                if open(this, &k1) {
                    cx.stop_propagation();
                    if let Some(c) = &mut this.ui.cell_completion {
                        c.move_selection(-1);
                    }
                    cx.notify();
                }
            }))
            .capture_action(cx.listener(move |this, _: &MoveDown, _, cx| {
                if open(this, &k2) {
                    cx.stop_propagation();
                    if let Some(c) = &mut this.ui.cell_completion {
                        c.move_selection(1);
                    }
                    cx.notify();
                }
            }))
            .capture_action(cx.listener(move |this, _: &Enter, window, cx| {
                if open(this, &k3) {
                    cx.stop_propagation();
                    this.accept_cell_completion(None, true, window, cx);
                }
            }))
            .capture_action(cx.listener(move |this, _: &Escape, _, cx| {
                if open(this, &k4) {
                    cx.stop_propagation();
                    this.ui.cell_completion = None;
                    cx.notify();
                }
            }))
            .capture_action(cx.listener(move |this, _: &crate::actions::DialogTab, window, cx| {
                if open(this, &k5) {
                    cx.stop_propagation();
                    this.accept_cell_completion(None, false, window, cx);
                }
            }))
    }

    /// Tab › Show code: this Part Studio's FeatureScript, view only, docked on the right in place of a panel (live
    /// part-studio/615, dom/fs-showcode.txt).
    pub fn show_code(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some(ps) = self.studio(cx).cloned() else { return };
        self.right_panel = None;
        self.ui.show_code = Some(None);
        let code = cx.background_spawn(async move { noshape_ops::show_code::part_studio_code(&ps, &units) });
        self.ui.show_code_task = Some(cx.spawn_in(window, async move |this, cx| {
            let code = code.await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.ui.show_code.is_some() {
                    this.ui.show_code = Some(Some(crate::part_studio_hooks::code_view(code, window, cx)));
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    pub(super) fn right_panel_open(&self) -> bool {
        self.right_panel.is_some() || self.ui.show_code.is_some()
    }

    fn render_code_panel(&self, view: Option<AnyView>, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        crate::ui::right_resizable(v_flex().relative().debug_selector(|| "right-panel".into()), 6.)
            .map(|d| crate::ui::right_share(d, crate::ui::RIGHT_GUTTER))
            .h_full()
            .bg(noshape_ui::role::surface_panel())
            .border_l_1()
            .border_color(pal.border)
            .map(noshape_ui::pane_side)
            .child(
                h_flex()
                    .h(noshape_ui::md(30.))
                    .flex_none()
                    .px(noshape_ui::spaced(10.))
                    .text_size(noshape_ui::text_step(13.))
                    .text_color(pal.text)
                    .child(div().flex_1().min_w_0().truncate().child("The FeatureScript representation of this Part Studio is view only."))
                    .child(
                        div()
                            .id("show-code-close")
                            .map(|d| crate::ui_script::mark(d, || "button:Close".into()))
                            .cursor_pointer()
                            .map(|d| noshape_ui::row_end(d, px(0.), noshape_ui::spaced(10.), crate::assets::icon("close", 16., cx)))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.show_code = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(div().flex_1().min_h_0().children(view))
            .into_any_element()
    }

    pub(super) fn render_right_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(view) = self.ui.show_code.clone() {
            return Some(self.render_code_panel(view, cx));
        }
        let panel = self.right_panel?;
        // Live: suppressing the only Hole with its table open closes the panel at once (no button left).
        if panel == RightPanel::HoleTable && !self.has_holes() {
            self.right_panel = None;
            return None;
        }
        self.commit_unfocused_cell(window, cx);
        let pal = p();
        let configured = panel == RightPanel::Configurations && self.studio(cx).is_some_and(|s| !s.configuration.inputs.is_empty());
        let body = match panel {
            RightPanel::Appearance => self.render_appearance_panel(cx),
            RightPanel::Variables => self.render_variables(window, cx),
            RightPanel::Configurations => {
                self.ui.cfg_note.clear();
                self.render_configurations(window, cx)
            }
            RightPanel::CustomTables => self.render_custom_tables(cx),
            RightPanel::HoleTable => self.render_hole_table(cx),
            RightPanel::Inspection => self.render_inspection(cx),
            RightPanel::SheetMetal => self.render_sheet_metal_panel(window, cx),
            RightPanel::CutList => self.render_cut_list_panel(cx),
        };
        // Its title and its section of the user guide.
        let (title, section) = match panel {
            RightPanel::Appearance => ("Appearances", "Appearance"),
            RightPanel::Variables => ("Variable table", "Variable tables"),
            RightPanel::Configurations => ("Configurations", "Configurations"),
            RightPanel::CustomTables => ("Custom tables", "Custom tables"),
            RightPanel::HoleTable => ("Hole table", "Hole table"),
            RightPanel::Inspection => ("Model definitions", "Inspection data"),
            RightPanel::SheetMetal => ("Sheet metal", "Modeling"),
            RightPanel::CutList => ("Cut list", "Cut list"),
        };
        // Live (qa5/sm-091, dk-973): the Sheet metal table and flat view has
        // no title tab and no footer; its context row starts under the line.
        if panel == RightPanel::SheetMetal {
            return Some(
                crate::ui::right_resizable(v_flex().relative().debug_selector(|| "right-panel".into()), 6.)
                    .map(|d| crate::ui::right_share(d, crate::ui::RIGHT_GUTTER))
                    .h_full()
                    .bg(pal.panel)
                    .border_l_1()
                    .border_color(pal.border)
                    .map(noshape_ui::pane_side)
                    .pl(noshape_ui::spaced(5.))
                    .when(!noshape_ui::floating(), |d| d.child(div().h(noshape_ui::hairline()).ml(noshape_ui::spaced(-5.)).flex_none().bg(noshape_ui::role::border_field())))
                    .child(div().flex_1().min_h_0().child(body))
                    .into_any_element(),
            );
        }
        // Onshape (live, dom/panel-appearance.txt): 712 px, white; a 30 px
        // header whose title is one full-width active tab (13.33 px / 500
        // blue, 2 px blue underline); a 40 px `#eee` footer with `?`. The
        // panel closes from its strip button (no ×).
        // Live (183): a 1 px `#d7d7d7` divider and a 5 px white resize
        // gutter left of the 712 px pane; `#ccc` line over gutter and pane.
        Some(
            crate::ui::right_resizable(v_flex().relative().debug_selector(|| "right-panel".into()), 6.)
                .map(|d| crate::ui::right_share(d, crate::ui::RIGHT_GUTTER))
                .h_full()
                .bg(pal.panel)
                .border_l_1()
                .border_color(pal.border)
                .map(noshape_ui::pane_side)
                .pl(noshape_ui::spaced(5.))
                .when(!noshape_ui::floating(), |d| d.child(div().h(noshape_ui::hairline()).ml(noshape_ui::spaced(-5.)).flex_none().bg(noshape_ui::role::border_field())))
                .child(
                    noshape_ui::pane_top(div(), 30.).flex_none().pt(noshape_ui::spaced(4.)).relative().child(if configured {
                        // Configured Part Studio (live 182): two tabs.
                        let on = self.ui.cfg_properties_tab;
                        let tab = |id: &'static str, label: &'static str, active: bool, props: bool| {
                            // Live: the tabs share the width by their labels
                            // (Configurations 336 px, Configured properties 376).
                            div()
                                .id(id)
                                .flex_grow(1.)
                                .h(noshape_ui::md(26.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_size(noshape_ui::text_step(13.33))
                                .when(active, |d| d.border_b_2().border_color(pal.accent).font_weight(noshape_ui::medium()).text_color(pal.emphasis))
                                .when(!active, |d| d.border_b_1().border_color(pal.border).text_color(pal.text))
                                .map(|d| noshape_ui::pane_tab(d, active))
                                .map(|d| crate::ui_script::mark(d, move || format!("button:{label}")))
                                .map(|d| noshape_ui::tab_label(d, label, !props))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.ui.cfg_properties_tab = props;
                                    cx.notify();
                                }))
                        };
                        h_flex().map(|d| noshape_ui::side_tabs(d, 6.)).child(tab("cfg-tab-configs", "Configurations", !on, false)).child(tab("cfg-tab-props", "Configured properties", on, true)).into_any_element()
                    } else {
                        div()
                            .h(noshape_ui::md(26.))
                            // Level with the same title in a Variable Studio.
                            .when(noshape_ui::floating() && panel == RightPanel::Configurations, |d| d.mt(px(noshape_ui::t().space.xs)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_b_2()
                            .border_color(pal.accent)
                            .text_size(noshape_ui::text_step(13.33))
                            .font_weight(noshape_ui::medium())
                            .text_color(pal.emphasis)
                            .map(|d| noshape_ui::pane_name_in(d, 6.))
                            .child(div().debug_selector(|| "right-panel-name".into()).child(title))
                            .into_any_element()
                    })
                    // Appearances: "Add face appearance" at the title's right (live).
                    .when(panel == RightPanel::Appearance, |d| d.child(div().absolute().right(px(noshape_ui::corner_room(10.))).top(px(noshape_ui::corner_room(2.))).child(self.render_add_face_appearance(cx)))),
                )
                // Its rows take the keyboard on a right press, as live's focusable rows (`panel_row_focus`, tracked off
                // the rows: a left click in the panel takes no focus).
                .child(v_flex().id("right-panel-body").flex_1().p(noshape_ui::spaced(5.)).map(|d| noshape_ui::pane_tables(d, 6.)).gap(noshape_ui::between(7.)).overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&self.ui.ct.panel_scroll).child(div().absolute().size_0().track_focus(&self.panel_row_focus)).child(body))
                .child(
                    h_flex()
                        .h(noshape_ui::lg(40.))
                        .flex_none()
                        .px(noshape_ui::spaced(10.))
                        .justify_end()
                        .bg(noshape_ui::role::surface_well())
                        .border_t_1()
                        .border_color(noshape_ui::role::border_field())
                        .map(|d| noshape_ui::tables_foot(d, 6.))
                        .child(div().flex_1().min_w_0().px(noshape_ui::between(8.)).flex().justify_center().children((panel == RightPanel::Variables).then(|| self.variable_panel_footer(cx))).children(if panel == RightPanel::CustomTables { self.custom_tables_footer(cx) } else { None }).children(configured.then(|| self.render_add_config_input(cx))))
                        .child(crate::ui::help_mark(section, noshape_ui::role::icon_help_faint())),
                )
                // Add custom tables flyout over the panel's top right (live 639).
                .relative()
                .children(self.render_add_tables(cx))
                .into_any_element(),
        )
    }

    /// Onshape's Variable table (live, part-studio/77): a gray "⌄ Part
    /// Studio 1 ⋯" section header, then a table Name | Variable type | Value
    /// | Description (98 px columns, bold headers, `#aaa` grid); with no
    /// variables, a large faint illustration and a hint.
    /// The "Create variable" popup's ✓ (live part-studio/153): a Variable
    /// feature placed before the feature being edited (new or existing), or
    /// a configuration variable.
    pub(super) fn create_variable_from_field(&mut self, v: &crate::feature_dialog::NewVariable, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let (name, kind, value, description) = (v.name.as_str(), v.kind, v.value.as_str(), v.description.as_str());
        if v.configuration {
            let range = v.range.clone();
            self.edit_config(noshape_ops::config::ADD_VARIABLE_INPUT, cx, |ps| {
                noshape_ops::config::add_variable_input(ps, name, kind, value, range);
            });
        } else {
            let at = self.new_variable_place();
            let mut res = Ok(noshape_model::FeatureId(0));
            self.edit_variables("Create variable", cx, |ps| res = noshape_model::variable_table::create(ps, name, kind, value, description, at, &units));
            self.variable_name_error(res.err(), name, cx);
        }
        self.config_dirty(cx);
    }

    /// Variable table ⋯ › Copy table: the table as tab-separated text (Help:
    /// header rows included).
    fn copy_variable_table(&mut self, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(noshape_ops::variable_studio::part_studio_table_text(studio)));
    }

    /// A refused variable name (Help: names must be FeatureScript
    /// identifiers; an existing name is not overwritten).
    fn variable_name_error(&mut self, err: Option<noshape_model::variable_table::NameError>, name: &str, cx: &mut Context<Self>) {
        use noshape_model::variable_table::NameError;
        let text = match err {
            None => return,
            Some(NameError::Invalid) => format!("\"{name}\" is not a valid variable name. Use a letter or underscore followed by letters, digits or underscores."),
            Some(NameError::Duplicate) => format!("A variable named \"{name}\" already exists. The variable was not overwritten."),
        };
        self.message = Some((noshape_model::display::FeatureStatus::Warning, text));
        cx.notify();
    }

    fn render_variables(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let tab_name = self.doc.read(cx).session.doc.tabs.iter().find(|t| t.id == self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        // Live (part-studio/77): 140 px columns, 34 px rows, like a Variable
        // Studio table; a header's right edge resizes its column (live 11-02).
        let ws = crate::ui::var_col_widths();
        let cell = |text: SharedString, bold: bool, w: f32| {
            div()
                .w(px(w))
                .h(noshape_ui::md(34.))
                .flex_none()
                .flex()
                .items_center()
                .px(noshape_ui::field_side(5.))
                .border_r_1()
                .border_b_1()
                .border_color(grid)
                .text_size(noshape_ui::text_step(13.33))
                .text_color(pal.text)
                .when(bold, |d| noshape_ui::column_title(d).font_weight(noshape_ui::bold()))
                .when(!bold, |d| d.bg(pal.bg_senary))
                .truncate()
                .child(text)
        };
        // Live psb/t-807: the ⌄ at x 6 in the table, the title at x 21.
        let header = h_flex()
            .h(noshape_ui::md(35.))
            .pl(noshape_ui::spaced(5.))
            .pr(noshape_ui::spaced(6.))
            .joined()
            .gap(noshape_ui::between(4.))
            .bg(crate::theme::p().table_header)
            .border_1()
            .border_color(grid)
            .map(noshape_ui::table_name)
            // ⌄ folds the table; ⋯ = Copy table only (live part-studio/562).
            .child(
                div()
                    .id("pvar-fold")
                    .cursor_pointer()
                    // The same fold glyph as the inserted tables (live psb/t-807).
                    .map(|d| {
                        let arrow = crate::ui::fold_arrow(!self.ui.var_folded, crate::os_ui::glyph(if self.ui.var_folded { crate::os_ui::GLYPH_COLLAPSED } else { crate::os_ui::GLYPH_EXPANDED }, 10., pal.text));
                        if noshape_ui::floating() { noshape_ui::title_fold(d, px(0.), px(0.), arrow) } else { d.child(arrow) }
                    })
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.ui.var_folded = !this.ui.var_folded;
                        cx.notify();
                    })),
            )
            .child(div().flex_1().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(pal.text).child(tab_name))
            .child({
                let v1 = cx.entity();
                // Live 2213 (a): "Collapse all tables" only with more than one table (an inserted Variable Studio's).
                let several = !noshape_model::variables::element_studios(&self.doc.read(cx).session.doc, self.tab).is_empty();
                div().id("pvar-more").map(|d| crate::ui_script::mark_first(d, || "panel_more:Variable table".into())).cursor_pointer().map(noshape_ui::quiet_icon).child(crate::assets::icon("more", 20., cx)).on_click(move |e: &ClickEvent, window, cx| {
                    let v1 = v1.clone();
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                        let v1 = v1.clone();
                        let v2 = v1.clone();
                        let m = m.item(crate::os_menu::OsMenuItem::new("Copy table").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.copy_variable_table(cx))));
                        if !several {
                            return m;
                        }
                        m.item(crate::os_menu::OsMenuItem::new("Collapse all tables").on_click(move |_, _, cx| {
                            v2.update(cx, |this, cx| {
                                this.ui.var_folded = true;
                                cx.notify();
                            })
                        }))
                    });
                    crate::os_menu::mark_page_dropdown(&menu, cx);
                    crate::os_menu::open(e.position(), menu, window, cx);
                })
            });
        // Live (164): only the header cells are gray, not the rest of the row; a focused cell's column's darker
        // (live fv-1121 dark: #d7d7d7 / #333333).
        let active = self.focused_var_column(window, cx);
        let header_cells: Vec<AnyElement> = ["Name", "Variable type", "Value", "Description"]
            .into_iter()
            .enumerate()
            .map(|(c, h)| {
                let dragging = self.ui.var_col_drag.is_some_and(|d| d.0 == c);
                cell(h.into(), true, ws[c])
                    .when(c == 3, |d| noshape_ui::last_cell(d, ws[3]))
                    .map(|d| crate::ui_script::mark(d, move || format!("var_header:{h}")))
                    // Live's recorder names these headers as the Configured table's (vt469-open-close-sort).
                    .map(|d| crate::ui_script::mark(d, move || format!("cp_header:{h}")))
                    .debug_selector(move || format!("pvar-head-{c}"))
                    // A header press unselects the cell and leaves the table without the keyboard; it never sorts (live
                    // vt469-open-close-sort s13: nothing lit, focus none).
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        if this.ui.pvar_cell.take().is_some() {
                            window.focus(&this.focus, cx);
                            cx.notify();
                        }
                    }))
                    .text_size(noshape_ui::text_step(14.))
                    .bg(if active == Some(c) { pal.table_header_focus } else { pal.table_header })
                    .relative()
                    // Live: a 5 px col-resize handle inside the cell's right edge, grey while hovered or dragged.
                    .child(
                        div()
                            .id(SharedString::from(format!("pvar-col-{c}")))
                            .debug_selector(|| format!("pvar-col-{c}"))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(crate::ui::COLUMN_GRIP)
                            .cursor(CursorStyle::ResizeColumn)
                            .when(dragging, |d| d.bg(noshape_ui::column_grip(noshape_ui::role::border_control())))
                            .hover(|d| d.bg(noshape_ui::column_grip(noshape_ui::role::border_control())))
                            .on_drag(VarColDrag(c), |d, _, _, cx| cx.new(|_| d.clone())),
                    )
                    .into_any_element()
            })
            .collect();
        let columns = h_flex()
            .id("pvar-columns")
            .debug_selector(|| "pvar-columns".into())
            .border_l_1()
            .border_color(grid)
            .map(noshape_ui::table_top)
            .map(noshape_ui::wide_row)
            .children(header_cells)
            // The guide follows the pointer (at least the minimum width); the width applies on release.
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<VarColDrag>, _, cx| {
                let c = e.drag(cx).0;
                let left: f32 = 1. + ws[..c].iter().sum::<f32>();
                let x = f32::from(e.event.position.x - e.bounds.left()).max(left + crate::ui::VAR_COL_MIN);
                if this.ui.var_col_drag != Some((c, x)) {
                    this.ui.var_col_drag = Some((c, x));
                    cx.notify();
                }
            }));
        // The Part Studio's own variables are its Variable features (Help
        // PartStudio__variable_table); every cell edits them.
        // Only the variables before the rollback bar (live 10-20 o).
        let var_rows = self.variable_rows(cx);
        let count = var_rows.len();
        // Configure is offered only with a List or Checkbox input (live 1717).
        let configurable = self.studio(cx).is_some_and(|s| s.configuration.inputs.iter().any(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })));
        let cell_box = move |fill: Rgba, w: f32| div().w(px(w)).h(noshape_ui::md(34.)).flex_none().flex().items_center().px(px(noshape_ui::padded_side(2., 0.))).bg(fill).border_r_1().border_b_1().border_color(grid);
        let cell_text = move |st: &Entity<InputState>, size: f32| Input::new(st).appearance(false).text_size(noshape_ui::text_step(size)).pl(noshape_ui::field_side(4.));
        let input_cell_filled = move |st: &Entity<InputState>, size: f32, fill: Rgba, w: f32| gpui_kit::base::input::input_frame(cell_box(fill, w).child(cell_text(st, size)));
        let input_cell_sized = move |st: &Entity<InputState>, size: f32, w: f32| input_cell_filled(st, size, crate::theme::p().bg_senary, w);
        let input_cell = move |st: &Entity<InputState>, w: f32| input_cell_sized(st, 13.33, w);
        // A Name cell holding an invalid name: pink with a red border and the
        // reason as tooltip (live part-studio/554–555).
        let name_cell = |st: &Entity<InputState>, cx: &App| {
            let v = st.read(cx).value().to_string();
            let bad = !v.trim().is_empty() && !noshape_model::variable_table::is_identifier(v.trim().trim_start_matches('#'));
            div()
                .id(SharedString::from(format!("pvar-cell-{}", st.entity_id())))
                .when(bad, |d| d.border_1().border_color(noshape_ui::wrong_line(noshape_ui::role::danger_fill())).tooltip(crate::ui::tooltip("Variable name must be a letter followed by a string of letters or numbers.")))
                // The cell itself fills pink (its white covered the pink under it, VAR-NAME-PINK).
                .child(if bad { input_cell_filled(st, 13.33, noshape_ui::wrong(noshape_ui::role::danger_soft()).into(), ws[0]) } else { input_cell(st, ws[0]) })
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        let row_names: Vec<String> = var_rows.iter().map(|r| r.name.clone()).collect();
        let row_ids: Vec<FeatureId> = var_rows.iter().map(|r| r.feature).collect();
        if !cx.has_active_drag() {
            self.ui.var_row_drop = None;
            // A resize released outside the table: its width as dragged.
            if let Some((c, x)) = self.ui.var_col_drag.take() {
                crate::ui::set_var_col_width(c, x - 1. - ws[..c].iter().sum::<f32>());
                // The inserted Variable Studio tables follow.
                for v in self.ui.var_tables.values() {
                    App::notify(cx, v.entity_id());
                }
            }
        }
        let row_drop = self.ui.var_row_drop;
        let blue = noshape_ui::role::accent_fill();
        let drop_line = |top: bool| {
            noshape_ui::drop_line(!top, 0., || {
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(noshape_ui::hairline())
                    .bg(blue)
                    .map(|d| if top { d.top(-noshape_ui::hairline()) } else { d.bottom(px(0.)) })
                    .child(div().absolute().left(noshape_ui::hairline()).top(noshape_ui::spaced(-3.)).size(noshape_ui::length::drop_end()).rounded(noshape_ui::round()).border_1().border_color(blue).bg(noshape_ui::role::surface_panel()))
            })
        };
        let units = self.doc.read(cx).session.doc.settings.units;
        for (k, r) in var_rows.into_iter().enumerate() {
            let fid = r.feature;
            // The variables in scope for this row's value: all but this one and those below it.
            let scope: std::collections::BTreeMap<String, noshape_units::Quantity> = self.display.variables.iter().filter(|(n, _)| !row_names[k..].contains(n)).map(|(n, q)| (n.clone(), *q)).collect();
            let dim = match r.kind.as_str() {
                "LENGTH" => Some(noshape_units::Dim::LENGTH),
                "ANGLE" => Some(noshape_units::Dim::ANGLE),
                "NUMBER" => Some(noshape_units::Dim::UNITLESS),
                _ => None,
            };
            self.ui.var_scope.insert(format!("pvar-value-{fid}"), (dim, scope.clone()));
            // Renaming to a taken name silently reverts (live 556–557).
            let old = r.name.clone();
            let name_st = self.cell_input(format!("pvar-name-{fid}"), r.name.clone(), window, cx, move |this, v, cx| {
                if v.trim().is_empty() {
                    return;
                }
                let mut renamed = false;
                this.edit_variables("Rename variable", cx, |ps| {
                    renamed = noshape_model::variable_table::rename(ps, fid, &v).is_ok();
                });
                // Live skasm variables-1125 (1b): the references follow, and a toast says so.
                let new = v.trim().trim_start_matches('#');
                if renamed && new != old.trim().trim_start_matches('#') {
                    let text = format!("Renamed variable '{}' to '{new}'. Updated all feature and configuration variable references.", old.trim().trim_start_matches('#'));
                    this.flash_for(noshape_model::display::FeatureStatus::Info, text, std::time::Duration::from_millis(6700), cx);
                }
                this.config_dirty(cx);
                cx.notify();
            });
            self.panel_checks.insert(format!("pvar-name-{fid}"), valid_variable_name);
            let value_st = self.cell_input(format!("pvar-value-{fid}"), r.value.clone(), window, cx, move |this, v, cx| {
                let units = this.doc.read(cx).session.doc.settings.units;
                let config = this.studio(cx).map(|s| this.current_config(s)).unwrap_or_default();
                this.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::set_value_in(ps, fid, &v, &units, &config));
                this.config_dirty(cx);
            });
            // An expression Description (live 652–656) shows a string
            // literal's text, other expressions as typed, and nothing with
            // the tooltip "Error regenerating." when it doesn't evaluate.
            let desc_error = r.description_expr && noshape_model::variable_table::string_literal(&r.description).is_none() && !r.description.trim().is_empty() && noshape_units::evaluate(&r.description, &self.display.variables).is_err();
            let desc_shown = if desc_error { String::new() } else { noshape_model::variable_table::string_literal(&r.description).filter(|_| r.description_expr).map(str::to_string).unwrap_or_else(|| r.description.clone()) };
            let desc_st = self.cell_input(format!("pvar-desc-{fid}"), desc_shown, window, cx, move |this, v, cx| {
                this.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::set_description(ps, fid, &v));
            });
            // Live part-studio/558.
            const KINDS: [(&str, &str); 6] = [("LENGTH", "Length"), ("ANGLE", "Angle"), ("NUMBER", "Number"), ("ANY", "Any"), ("MEASURED", "Measured"), ("TABLE", "From import")];
            let current = KINDS.iter().position(|(k, _)| *k == r.kind).unwrap_or(0);
            let v_kind = cx.entity();
            // Drawn as an inserted Variable Studio's (live psb/t-807, qa5 VS3).
            let kind_select = crate::part_studio_hooks::variable_type_cell(SharedString::from(format!("pvar-kind-{fid}")), KINDS.iter().map(|(_, n)| n.to_string()).collect(), current, move |i, window, cx| {
                let kind = KINDS[i].0;
                v_kind.update(cx, |this, cx| {
                    // The select keeps the keyboard after its pick (live vt469-type-select s16), its users no longer lit (s17).
                    window.focus(&this.panel_row_focus, cx);
                    this.ui.pvar_unlit = true;
                    let units = this.doc.read(cx).session.doc.settings.units;
                    this.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::set_kind(ps, fid, kind, &units));
                    this.config_dirty(cx);
                })
            })
            .w(px(ws[1]));
            // A press selects the cell (the keyboard to the table, its variable's users lit) before its list opens
            // (live vt469-type-select s13: "other").
            let kind_key = format!("pvar-kind-{fid}");
            let kind_select = div().child(kind_select).on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                this.ui.pvar_cell = Some((kind_key.clone(), false));
                this.ui.pvar_unlit = false;
                window.focus(&this.panel_row_focus, cx);
                cx.notify();
            }));
            let (n1, name) = (r.name.clone(), r.name.clone());
            let view = cx.entity();
            // Measured / From import: the evaluated value, or "Not set", and
            // a ✎ that opens the feature (live 559).
            let value_cell = if matches!(r.kind.as_str(), "MEASURED" | "TABLE") {
                let units = self.doc.read(cx).session.doc.settings.units;
                // Live ("psb (10-26 a)" V1): an angle reads "45 deg" here, as in fields.
                let shown = self.display.variables.get(&r.name).map(|q| noshape_units::format_quantity(*q, &units).replace('°', " deg")).unwrap_or_else(|| "Not set".into());
                h_flex()
                    .w(px(ws[2]))
                    .h(noshape_ui::md(34.))
                    .flex_none()
                    .px(noshape_ui::field_side(5.))
                    .border_r_1()
                    .border_b_1()
                    .border_color(grid)
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).text_color(pal.text).child(shown))
                    .child(
                        div()
                            .id(SharedString::from(format!("pvar-pencil-{fid}")))
                            .map(|d| noshape_ui::cell_icon(d, noshape_ui::field_side(5.), crate::ui::glyph("edit", 14., pal.text_muted)))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.edit_feature(fid, window, cx))),
                    )
                    .into_any_element()
            } else {
                // The value at 14 px, as a Variable Studio's value cell (qa5 VS3). Live 11-02: not being edited it
                // shows the result ("2 * (#h + #w)" reads "120 mm"); a value that fails is pink, as typed, "Error
                // regenerating.". Its tooltip is the text as typed, a plain value's too (live hm1221-userflow2 s306:
                // "25 mm"; vs-value-decimals: "1.23456 mm").
                let key = format!("pvar-value-{fid}");
                let focused = value_st.read(cx).focus_handle(cx).is_focused(window);
                let failed = self.display.feature_state(fid).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error);
                let text = value_st.read(cx).value().to_string();
                let value_now = self.display.variables.get(&r.name).map(|q| shown_value(*q, &units)).filter(|_| !failed);
                let result = value_now.clone().filter(|v| !focused && *v != text);
                let badge = focused.then(|| value_now.unwrap_or_else(|| r.value.clone())).filter(|v| !v.is_empty());
                let fill = if failed { noshape_ui::role::danger_soft() } else { crate::theme::p().bg_senary };
                // The result over the input, both inside the cell's press handling (a click selects, a double click edits).
                let shown = div()
                    .id(SharedString::from(format!("pvar-value-text-{fid}")))
                    .relative()
                    .when(!failed && !focused && !text.is_empty(), |d| d.tooltip(crate::ui::tooltip(text.clone())))
                    .child(input_cell_filled(&value_st, 14., fill, ws[2]))
                    .when_some(result, |d, v| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("pvar-result-{fid}")))
                                .debug_selector(|| format!("pvar-result-{k}"))
                                .absolute()
                                .top_0()
                                .bottom(noshape_ui::hairline())
                                .left_0()
                                .w(px(ws[2] - 1.))
                                .flex()
                                .items_center()
                                .pl(noshape_ui::field_side(6.))
                                .bg(fill)
                                .text_size(noshape_ui::text_step(14.))
                                .text_color(pal.text)
                                .truncate()
                                .child(v),
                        )
                    });
                let cell = div()
                    .id(SharedString::from(format!("pvar-value-cell-{fid}")))
                    .relative()
                    .child(self.pvar_cell(key.clone(), shown.into_any_element(), window, cx))
                    // While edited: its value in a chip over the row above (or the header), as a Variable Studio's.
                    .when_some(badge, |d, v| {
                        d.child(div().debug_selector(|| "pvar-old-value".into()).absolute().top(-(noshape_ui::text_line(26.) + noshape_ui::spaced(4.))).right(noshape_ui::spaced(45.)).h(noshape_ui::text_line(26.)).px(noshape_ui::spaced(5.)).flex().items_center().bg(pal.tooltip).text_color(pal.text).text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold()).whitespace_nowrap().child(v))
                    })
                    .when(failed, |d| d.tooltip(crate::ui::tooltip("Error regenerating.")));
                self.with_cell_completion(cell, &key, &scope, cx).into_any_element()
            };
            // Live 11-02: a row drags by its Name cell (a blue pill with the name; a blue line where it goes), its
            // Variable feature moving in the feature list.
            let name_el = div()
                .id(SharedString::from(format!("pvar-name-drag-{fid}")))
                .debug_selector(|| format!("pvar-name-drag-{k}"))
                .child(self.pvar_cell(format!("pvar-name-{fid}"), name_cell(&name_st, cx).into_any_element(), window, cx))
                .on_drag(VarRowDrag { feature: fid, name: r.name.clone().into(), offset: Point::default() }, {
                    // The press that started the drag focused the name (all of it selected): not while dragging.
                    let st = name_st.clone();
                    move |d, offset, window, cx| {
                        st.update(cx, |s, cx| s.set_selected_range(0..0, cx));
                        window.blur(cx);
                        cx.new(|_| VarRowDrag { offset, ..d.clone() })
                    }
                });
            let ids = row_ids.clone();
            rows.push(
                h_flex()
                    .id(SharedString::from(format!("var-row-{fid}")))
                    .relative()
                    .border_l_1()
                    .border_color(grid)
                    .when(row_drop == Some(k), |d| d.child(drop_line(true)))
                    .when(row_drop == Some(k + 1) && k + 1 == count, |d| d.child(drop_line(false)))
                    // Over the upper half: before this row; the lower: after.
                    .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<VarRowDrag>, _, cx| {
                        if !e.bounds.contains(&e.event.position) {
                            return;
                        }
                        let at = Some(if e.event.position.y > e.bounds.center().y { k + 1 } else { k });
                        if this.ui.var_row_drop != at {
                            this.ui.var_row_drop = at;
                            cx.notify();
                        }
                    }))
                    .on_drop(cx.listener(move |this, d: &VarRowDrag, _, cx| {
                        let to = this.ui.var_row_drop.take().unwrap_or(k);
                        let before = ids.get(to).copied();
                        let feature = d.feature;
                        this.edit_variables("Move variable", cx, |ps| noshape_model::variable_table::move_row_to(ps, feature, before));
                        this.config_dirty(cx);
                    }))
                    // Onshape: hovering a variable highlights the features that use it, through keys pressed with the
                    // pointer still (live vt469-delete-used-13 s20-s23: two Escapes).
                    .hover_listener_mode(gpui_kit::HoverListenerMode::InputModalityIndependent)
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        let new = h.then(|| n1.clone());
                        if this.ui.var_hover != new {
                            this.ui.var_hover = new;
                            this.refresh_scene(false, cx);
                            cx.notify();
                        }
                    }))
                    // Help: Filter feature list, Delete, Move up / down; the row
                    // menu also over the cells' inputs (qa4 Fixed 11).
                    .child({
                        let target = format!("panel_row:{}", r.name);
                        // Each cell by its variable and column (README var_cell).
                        let (n1, n2, n3) = (r.name.clone(), r.name.clone(), r.name.clone());
                        let name_el = crate::ui_script::mark(name_el, move || format!("var_cell:{n1}:Name"));
                        let kind_select = crate::ui_script::mark(kind_select, { let n = n2.clone(); move || format!("var_cell:{n}:Variable type") });
                        let value_cell = crate::ui_script::mark(div().relative().child(value_cell), move || format!("var_cell:{n3}:Value"));
                        crate::ui_script::mark(h_flex().child(name_el).child(kind_select).child(value_cell), move || target)
                            .os_context_menu_over_inputs(move |menu, window, cx| {
                                // The pressed row takes the keyboard before its menu opens (live variable-table-row-filter: "other"),
                                // and the menu under the pointer ends the row's hover (its users no longer lit).
                                let row_focus = view.read(cx).panel_row_focus.clone();
                                window.focus(&row_focus, cx);
                                view.update(cx, |this, cx| {
                                    if this.ui.var_hover.take().is_some() {
                                        this.refresh_scene(false, cx);
                                        cx.notify();
                                    }
                                });
                                let menu = menu.focus_after_action(view.read(cx).focus.clone());
                                var_row_menu(menu, view.clone(), fid, &n2, k, count, configurable)
                            })
                    })
                    // Right-clicking the Description adds Copy | Convert to
                    // expression (or text) (live 563, 652–656).
                    .child({
                        let (view, text, expr) = (cx.entity(), r.description.clone(), r.description_expr);
                        let tip = if desc_error { Some("Error regenerating.".to_string()) } else { r.description_expr.then(|| r.description.clone()).filter(|d| !d.is_empty()) };
                        let mark_name = r.name.clone();
                        div()
                            .id(SharedString::from(format!("pvar-desc-cell-{fid}")))
                            .map(|d| crate::ui_script::mark(d, move || format!("var_cell:{mark_name}:Description")))
                            .map(|d| noshape_ui::last_cell(d, ws[3]))
                            .child({
                                let input = noshape_ui::last_cell(cell_box(crate::theme::p().bg_senary, ws[3]), ws[3]).child(cell_text(&desc_st, 13.33));
                                self.pvar_cell(format!("pvar-desc-{fid}"), gpui_kit::base::input::input_frame(input).into_any_element(), window, cx)
                            })
                            .when_some(tip, |d, t| d.tooltip(crate::ui::tooltip(t)))
                            .os_context_menu_over_inputs(move |menu, _, _| {
                                let (text, v) = (text.clone(), view.clone());
                                var_row_menu(menu, view.clone(), fid, &name, k, count, configurable)
                                    .item(crate::os_menu::OsMenuItem::new("Copy").on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))))
                                    .item(crate::os_menu::OsMenuItem::new(if expr { "Convert to text" } else { "Convert to expression" }).on_click(move |_, _, cx| {
                                        v.update(cx, |this, cx| {
                                            this.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::toggle_description_expr(ps, fid));
                                            this.config_dirty(cx);
                                        })
                                    }))
                            })
                    })
                    .into_any_element(),
            );
        }
        // The italic "Name" row: typing a name and Enter (or Tab) creates a
        // Length variable, 0 in the document unit (Help steps 3–4).
        // A taken name is created as `name_0` with an info bubble; the focus
        // then moves to the next add row (live 550–554).
        let new_key = format!("pvar-new-{count}");
        let new_st = self.cell_input(new_key.clone(), String::new(), window, cx, move |this, v, cx| {
            let name = v.trim().to_string();
            if name.is_empty() {
                return;
            }
            let units = this.doc.read(cx).session.doc.settings.units;
            let at = this.new_variable_place();
            let (mut renamed, mut added) = (false, None);
            this.edit_variables("Add variable", cx, |ps| {
                let unique = noshape_model::variable_table::unique_name(ps, &name);
                renamed = unique != name.trim_start_matches('#');
                added = noshape_model::variable_table::create(ps, &unique, "LENGTH", &noshape_model::variable_table::default_value("LENGTH", &units), "", at, &units).ok();
            });
            // The new variable's name cell is the selected one (live vt469-open-close-sort s6: its row lit).
            if let Some(f) = added {
                this.ui.pvar_cell = Some((format!("pvar-name-{f}"), false));
                this.ui.pvar_unlit = false;
            }
            if renamed {
                this.message = Some((noshape_model::display::FeatureStatus::Info, "Renamed some new variables to avoid name conflicts.".into()));
            }
            this.ui.var_focus_new = true;
            this.config_dirty(cx);
        });
        self.panel_checks.insert(new_key, valid_variable_name);
        if std::mem::take(&mut self.ui.var_focus_new) {
            new_st.update(cx, |s, cx| s.focus(window, cx));
        }
        // The input draws the italic "Name" itself, so the caret starts on it.
        crate::ui::ensure_placeholder(&new_st, "Name", cx);
        let new_row = h_flex().border_l_1().border_color(grid).child(
            div()
                .relative()
                .map(|d| crate::ui_script::mark(d, || "var_cell:Name".into()))
                .debug_selector(|| "pvar-new".into())
                .child(name_cell(&new_st, cx))
                // Its press takes the lit cell's highlight away (live hm1229-var-insketch-b s111).
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    if this.ui.pvar_cell.take_if(|(_, editing)| !*editing).is_some() {
                        cx.notify();
                    }
                }))
                // Esc clears the add row (live 555).
                .on_key_down({
                    let st = new_st.clone();
                    move |e: &KeyDownEvent, window, cx| {
                        if e.keystroke.key == "escape" {
                            st.update(cx, |s, cx| s.set_value("", window, cx));
                        }
                    }
                }),
        );
        // Variable Studio tables inserted here: above the Part Studio's own
        // table, in their stored order (the lowest wins a name clash); same-
        // document ones are editable. Their headers drag to reorder (live
        // psb 10-20 t): a 1 px blue line with a circle shows the drop place,
        // and the Part Studio's own table can't be passed (red line).
        let refs = noshape_model::variables::element_studios(&self.doc.read(cx).session.doc, self.tab);
        let studios: Vec<noshape_model::document::TabId> = refs.iter().map(|r| r.studio).collect();
        self.ui.var_tables.retain(|k, _| studios.contains(k));
        if !cx.has_active_drag() {
            self.ui.var_drop = None;
        }
        let drop_at = self.ui.var_drop;
        // `top`: the line's offset from the table's top; None: at its bottom.
        let blue = noshape_ui::role::accent_fill();
        let mark = |color: Rgba, top: Option<f32>| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .h(noshape_ui::hairline())
                .bg(color)
                .map(|d| match top {
                    Some(t) => d.top(px(t)),
                    None => d.bottom(noshape_ui::spaced(4.)),
                })
                .child(div().absolute().left(noshape_ui::hairline()).top(noshape_ui::spaced(-3.)).size(noshape_ui::length::drop_end()).rounded(noshape_ui::round()).border_1().border_color(color).bg(noshape_ui::role::surface_panel()))
        };
        let line = |top: Option<f32>| noshape_ui::drop_line(top.is_none(), top.map_or(-4.5, |t| -t), || mark(blue, top));
        let mut tables: Vec<AnyElement> = Vec::new();
        for (k, r) in refs.iter().enumerate() {
            // Another document's studio: read-only (Onshape).
            let body: AnyElement = if r.external.is_some() {
                match crate::part_studio_hooks::readonly_variable_table(&self.doc, self.tab, r, k, refs.len(), cx) {
                    Some(t) => t.into_any_element(),
                    None => continue,
                }
            } else {
                let (doc, host, s) = (self.doc.clone(), self.tab, r.studio);
                self.ui.var_tables.entry(s).or_insert_with(|| crate::part_studio_hooks::variable_table(doc, s, host, window, cx)).clone().into_any_element()
            };
            // Another document's table: its header's title area is the drag handle (between the fold chevron and ⋯,
            // which stay clickable). Ours drag by their header's empty part (variable_studio.rs: the title is the
            // name's field, live 2487).
            let name: SharedString = self.doc.read(cx).session.doc.tabs.iter().find(|t| t.id == r.studio).map(|t| t.name.clone()).unwrap_or_default().into();
            let handle = r.external.is_some().then(|| crate::ui::var_table_drag_source(div().id(SharedString::from(format!("var-table-drag-{k}"))).absolute().top_0().left(noshape_ui::spaced(24.)).right(noshape_ui::spaced(48.)).h(noshape_ui::md(35.)), r.studio, name));
            tables.push(
                div()
                    .id(SharedString::from(format!("var-table-{k}")))
                    .relative()
                    .pb(noshape_ui::spaced(10.))
                    .child(body)
                    .children(handle)
                    // Between tables (the first table's at its top edge, which
                    // the panel would clip above).
                    .when(drop_at == Some(k), |d| d.child(line(Some(if k == 0 { 0. } else { -6. }))))
                    .when(drop_at == Some(k + 1) && k + 1 == refs.len(), |d| d.child(line(None)))
                    // Over the upper half: before this table; the lower: after.
                    .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<crate::ui::VarTableDrag>, _, cx| {
                        if !e.bounds.contains(&e.event.position) {
                            return;
                        }
                        let after = e.event.position.y > e.bounds.center().y;
                        let at = Some(if after { k + 1 } else { k });
                        if this.ui.var_drop != at {
                            this.ui.var_drop = at;
                            cx.notify();
                        }
                    }))
                    .on_drop(cx.listener(move |this, d: &crate::ui::VarTableDrag, _, cx| {
                        let to = this.ui.var_drop.take().unwrap_or(k);
                        this.move_var_table(d.studio, to, cx);
                    }))
                    .into_any_element(),
            );
        }
        // Over the Part Studio's own table: refused, a red line.
        let refused = drop_at == Some(usize::MAX);
        let empty = self.display.variables.is_empty() && studios.is_empty();
        // Live (164): the tables run flush with the pane (the body has 5 px
        // padding), the first header 2 px under the title's underline, and
        // every table ends with the italic "Name" row.
        let guide = self.ui.var_col_drag.map(|(_, x)| div().absolute().top(noshape_ui::spaced(35.)).bottom_0().left(px(x)).w(noshape_ui::hairline()).bg(noshape_ui::role::text_strong()));
        let own = v_flex()
            .id("var-own-table")
            .relative()
            .child(header)
            .when(!self.ui.var_folded, |d| d.child(columns).children(rows).child(new_row))
            .children(guide)
            .on_drop(cx.listener(move |this, d: &VarColDrag, _, cx| {
                if let Some((c, x)) = this.ui.var_col_drag.take().filter(|x| x.0 == d.0) {
                    crate::ui::set_var_col_width(c, x - 1. - ws[..c].iter().sum::<f32>());
                    for v in this.ui.var_tables.values() {
                        App::notify(cx, v.entity_id());
                    }
                }
                cx.notify();
            }))
            .when(refused, |d| d.child(mark(noshape_ui::role::text_refused(), None)))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<crate::ui::VarTableDrag>, _, cx| {
                if e.bounds.contains(&e.event.position) && this.ui.var_drop != Some(usize::MAX) {
                    this.ui.var_drop = Some(usize::MAX);
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, _: &crate::ui::VarTableDrag, _, cx| {
                this.ui.var_drop = None;
                cx.notify();
            }));
        v_flex()
            .map(|d| noshape_ui::pane_flush(d, 5.))
            .mt(noshape_ui::spaced(-3.))
            .children(tables)
            .child(own)
            .when(empty, |d| {
                d.child(
                        // Live (part-studio/77, at 1×): the illustration's ink
                        // 312–461, two text lines from 488, the second ending
                        // in the help link (as the other panels').
                        v_flex()
                            .items_center()
                            .pt(px(noshape_ui::empty_top(100.)))
                            .child(crate::ui::empty_icon("variable-table", div().opacity(noshape_ui::faded(0.15)).child(crate::assets::icon("variable-table", 171., cx))))
                            .child(
                                crate::ui::empty_words(-1., (13.33, 20.8), "Variables hold values that sketches and features can share.", "Learn more about variable tables.", "Variable tables")
                                    .map(|d| crate::ui_script::mark(d, || "button:Learn more about variable tables".into())),
                            ),
                    )
            })
            .into_any_element()
    }

    /// Drop a dragged Variable Studio table at position `to` among the
    /// inserted tables; the whole order is stored with this Part Studio.
    fn move_var_table(&mut self, studio: noshape_model::document::TabId, to: usize, cx: &mut Context<Self>) {
        let list = noshape_model::variables::element_studios(&self.doc.read(cx).session.doc, self.tab);
        let Some(from) = list.iter().position(|r| r.studio == studio) else { return };
        let mut order = list.clone();
        let r = order.remove(from);
        let to = if to > from { to - 1 } else { to }.min(order.len());
        order.insert(to, r);
        if order == list {
            return;
        }
        let tab = self.tab;
        self.doc.update(cx, |d, cx| {
            d.edit_tab(tab, "Move table", cx, |c| {
                if let noshape_model::document::TabContent::PartStudio(ps) = c {
                    ps.variable_studios.removed.retain(|t| !order.iter().any(|r| r.studio == *t));
                    ps.variable_studios.inserted = order.clone();
                }
            });
        });
        self.ui.var_drop = None;
        self.config_dirty(cx);
    }

    /// The Variable table footer (live, part-studio/77): a split button
    /// "Create Variable Studio | ▴" whose menu also has Insert Variable Studio.
    fn variable_panel_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        crate::part_studio_hooks::variable_panel_footer(self.doc.clone(), self.tab, cx)
    }

    /// Add a configuration input of one of Onshape's kinds (List, Checkbox, Variable).
    pub(super) fn add_config_input(&mut self, label: &'static str, cx: &mut Context<Self>) {
        let mut added = None;
        self.edit_config(noshape_ops::config::ADD_INPUT, cx, |ps| {
            added = Some(noshape_ops::config::add_input(ps, label));
        });
        // Live: a new List input's italic "Name" row takes the keyboard (ui-parity config-*).
        if label == "List" {
            self.ui.cfg_focus_new_row = added;
        }
    }

    /// Onshape's Configurations panel before any input exists (live,
    /// part-studio/77): a "Configure Part Studio ▾" split button, a large faint
    /// illustration and the help text.
    fn render_configurations_empty(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        // The split button's bounds: its menu drops from its bottom-left.
        let button: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = button.clone();
        // Live (part-studio/181): the split button is 34 px tall with its
        // border, its top 2 px under the panel's tab strip.
        let main = div()
            .id("cfg-configure")
            .debug_selector(|| "cfg-configure".into())
            .h(noshape_ui::md(32.))
            .px(noshape_ui::spaced(10.))
            .flex()
            .items_center()
            .gap(px(noshape_ui::icon_gap(6.)))
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, true, pal.panel_hover))
            .child(crate::assets::icon("cfg-filter-list", 20., cx))
            .child(div().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child("Configure Part Studio"))
            // (By its tooltip, as live's runner finds it.)
            .map(|d| crate::ui_script::mark(d, || "button:Add configuration input to create multiple variants of this Part Studio".into()))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_config_input("List", cx)));
        let caret = div()
            .id("cfg-configure-more")
            .map(|d| crate::ui_script::mark(d, || "caret:Add configuration input".into()))
            .w(noshape_ui::length::slot_md())
            .h(noshape_ui::md(32.))
            .flex()
            .items_center()
            .justify_center()
            .border_l_1()
            .border_color(border)
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, false, pal.panel_hover))
            .child(crate::ui::menu_arrow("drawing-tool-caret", 12., pal.text))
            // Live (part-studio/181): List, Checkbox, Configuration variable, in
            // a dropdown under the split button, left-aligned and as wide as it,
            // 4 px below; 28.5 px rows, 20 px icons, text 48 px in.
            .on_click(move |_: &ClickEvent, window, cx| {
                let v = view.clone();
                let b = button.get();
                let width = f32::from(b.size.width);
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                    let mut m = m.dropdown().min_width(width).row_height(28.5).text_inset(48.);
                    for (label, icon, kind) in [("List", "cfg-filter-list", "List"), ("Checkbox", "cfg-filter-checkbox", "Checkbox"), ("Configuration variable", "cfg-filter-variable", "Variable")] {
                        let v = v.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name(icon).on_click(move |_, w, cx| v.update(cx, |this, cx| match kind {
                            "Variable" => this.open_variable_input(None, w, cx),
                            "Checkbox" => this.open_checkbox_input(w, cx),
                            _ => this.add_config_input(kind, cx),
                        })));
                    }
                    // Help config-paste-inputs: Paste inputs once something was copied.
                    if !crate::config_visibility::copied_inputs().is_empty() {
                        let v = v.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new("Paste inputs").icon_name("paste").on_click(move |_, _, cx| v.update(cx, |this, cx| this.paste_config_inputs(cx))));
                    }
                    m
                });
                crate::os_menu::open_under(b, 4., false, menu, window, cx);
            });
        v_flex()
            .items_center()
            .child(
                h_flex()
                    .relative()
                    .rounded(noshape_ui::corner(3.))
                    .border_1()
                    .border_color(border)
                    .bg(pal.panel)
                    .map(noshape_ui::pane_split)
                    .child(main)
                    .child(caret)
                    .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full()),
            )
            // Live (part-studio/77, measured at 1×): the illustration's ink
            // 252–401, the text lines' tops 428, 449, 469, 490 (20.8 px lines).
            .child(div().mt(px(noshape_ui::empty_top(106.))).child(crate::ui::empty_art("config-illustration", crate::assets::icon("config-illustration", 154., cx))))
            .child(crate::ui::empty_words(16., (13.33, 20.8), "Make variants of a Part Studio, with other dimensions or without some of its features.", "Learn more about Part Studio configurations.", "Configurations"))
            .into_any_element()
    }

    /// Onshape's configured Configurations panel (live part-studio/182–185,
    /// dom/panel-configuration-*.txt): a filter row, then one section per
    /// input: a gray `#eaeaea` header bar ("⌄ Configuration  Default:
    /// Default  [+ Configure features] ⋯") over a table whose frozen Name
    /// column lists the configurations (the current one blue with a blue
    /// left bar, an italic "Name" row to add one) and one column per
    /// configured parameter; a blue info box while nothing is configured.
    fn render_configurations(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let Some(mut studio) = self.studio(cx).cloned() else { return div().into_any_element() };
        if let Some(shown) = self.shown_configuration(cx) {
            studio.configuration = shown;
        }
        let cfg = studio.configuration.clone();
        if cfg.inputs.is_empty() {
            return self.render_configurations_empty(cx);
        }
        if self.ui.cfg_properties_tab {
            return self.render_configured_properties(window, cx);
        }
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let filter = match &self.ui.cfg_filter {
            Some(f) => f.clone(),
            None => {
                let f = cx.new(|cx| InputState::new(window, cx));
                let sub = cx.subscribe(&f, |_, _, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change) {
                        cx.notify();
                    }
                });
                self.panel_subs.push(sub);
                self.ui.cfg_filter = Some(f.clone());
                f
            }
        };
        let query = filter.read(cx).value().trim().to_lowercase();
        let studio_inputs: Vec<String> = self.studio(cx).map(|s| s.configuration.inputs.iter().map(|i| i.id.clone()).collect()).unwrap_or_default();
        // Filter row: funnel, "Filter inputs", kind toggles, ⋯.
        // Live (183): window-style icons (dark frame with a header band).
        let kinds = [("cfg-filter-list", "List"), ("cfg-filter-checkbox", "Checkbox"), ("cfg-filter-variable", "Configuration variable")];
        let mut toggles = h_flex().ml(noshape_ui::inset(9.)).joined().gap(noshape_ui::between(10.)).map(noshape_ui::filter_line);
        // Live: plain icons; clicking one shows only inputs of that kind.
        for (k, (icon, tip)) in kinds.iter().enumerate() {
            let only = self.ui.cfg_only_kinds[k];
            toggles = toggles.child(
                noshape_ui::filter_toggle(div().id(SharedString::from(format!("cfg-kind-{k}"))), only, crate::assets::icon(icon, 20., cx), |d| {
                    d.size(noshape_ui::sm(26.)).flex().items_center().justify_center().rounded(noshape_ui::sm_corner(3.)).cursor_pointer().when(only, |d| d.bg(pal.panel_active)).hover(|d| d.bg(pal.panel_hover))
                })
                    .tooltip(crate::ui::tooltip(format!("Show only {} inputs", tip.to_lowercase())))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.ui.cfg_only_kinds[k] = !this.ui.cfg_only_kinds[k];
                        cx.notify();
                    })),
            );
        }
        let funnel = {
            // Live 1712: the funnel ("Filter configuration inputs")
            // lists the filter commands; one puts its prefix in the box.
            let filter = filter.clone();
            div()
                .id("cfg-filter-commands")
                .cursor_pointer()
                .map(|d| noshape_ui::search_sign(noshape_ui::quiet_icon(d)))
                .child(if noshape_ui::floating() { crate::assets::icon("filter", 20., cx).into_any_element() } else { crate::ui::glyph("filter", 19., pal.text).into_any_element() })
                .tooltip(crate::ui::tooltip("Filter configuration inputs"))
                .os_dropdown_menu("cfg-filter-menu", false, move |mut menu, _, _| {
                    for (cmd, _, text) in CONFIG_FILTER_COMMANDS {
                        let f = filter.clone();
                        menu = menu.item(crate::os_menu::OsMenuItem::new(format!("{cmd} – {text}")).on_click(move |_, w, cx| {
                            f.update(cx, |s, cx| {
                                s.set_value(format!("{cmd} "), w, cx);
                                s.focus(w, cx);
                            })
                        }));
                    }
                    menu
                })
        };
        let frame = if noshape_ui::floating() { noshape_ui::search_input(div()) } else { div().flex_1().relative().ml(noshape_ui::spaced(11.)).h(noshape_ui::item_height(30.)).border_1().border_color(pal.border_strong).rounded(px(noshape_ui::t().radius.small)).flex().items_center() };
        // Live (workflows-1123 06 s2-s4): resting on it shows "Filter inputs" beside it, then the
        // supported filters under it.
        let field = frame
                .id("cfg-filter-box")
                .debug_selector(|| "cfg-filter-box".into())
                .child(crate::ui::input_with_placeholder(&filter, "Filter inputs", cx).appearance(false).small().text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::search_text(noshape_ui::spaced(6.))))
                .child(canvas({
                    let a = self.ui.cfg_filter_anchor.clone();
                    move |b, _, _| a.set(b)
                }, |_, _, _, _| {}).absolute().top(-noshape_ui::hairline()).left(-noshape_ui::hairline()).right(-noshape_ui::hairline()).bottom(-noshape_ui::hairline()))
                // (gpui reports no hover after a key too: only a pointer leaving drops the held help.)
                .on_hover(cx.listener(|this, hovered: &bool, window, cx| {
                    if !*hovered && !window.last_input_was_keyboard() && this.ui.cfg_filter_help.borrow_mut().take().is_some() {
                        cx.notify();
                    }
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| {
                    this.ui.cfg_filter_help.borrow_mut().take();
                }))
                .tooltip(crate::ui::help_tooltip("Filter inputs", config_filter_help_text(), config_filter_help, self.ui.cfg_filter_anchor.clone(), self.ui.cfg_filter_help.clone()))
                .tooltip_show_delay(crate::ui::tip_delay(crate::ui::LIVE_HELP_TIP))
                .children(crate::ui::held_help(&self.ui.cfg_filter_help, self.ui.cfg_filter_anchor.get(), window));
        // Live: the tables run flush with the panel's left edge (the panel
        // body has 5 px padding).
        // Live (183): a 44 px row; 15 px funnel 10 px in, a 30 px box from
        // x 39, the three toggles 36 px apart, ⋯ 3 px from the edge.
        let mut col = v_flex().map(|d| noshape_ui::pane_flush(d, 5.)).mt(noshape_ui::spaced(-5.)).child(
            h_flex()
                .h(noshape_ui::lg(44.))
                .pl(noshape_ui::inset(8.))
                .pr(noshape_ui::inset(3.))
                .map(|row| {
                    if noshape_ui::floating() {
                        return row.map(noshape_ui::filter_line).child(noshape_ui::search_box(div()).child(funnel).child(gpui_kit::base::input::input_frame(field)));
                    }
                    row.child(funnel).child(field)
                })
                .child(toggles)
                .child({
                    // Help config-panel-context: Copy all inputs, Collapse /
                    // Expand all inputs.
                    let (v1, v2) = (cx.entity(), cx.entity());
                    let all_folded = studio_inputs.iter().all(|id| self.ui.cfg_folded.contains(id));
                    let ids = studio_inputs.clone();
                    div().id("cfg-panel-more").map(|d| crate::ui_script::mark(d, || "config_more:".into())).ml(noshape_ui::inset(6.)).map(|d| noshape_ui::head_button(d, 26., px(0.), crate::assets::icon("more", 20., cx))).on_click(move |e: &ClickEvent, window, cx| {
                        let (v1, v2, ids) = (v1.clone(), v2.clone(), ids.clone());
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                            let (v1, v2, ids) = (v1.clone(), v2.clone(), ids.clone());
                            // Live (434): Copy all inputs | Collapse / Expand all
                            // inputs (two or more inputs) | Visibility conditions… |
                            // Input propagation….
                            let (v3, v4) = (v1.clone(), v1.clone());
                            let several = ids.len() > 1;
                            let mut m = m.item(crate::os_menu::OsMenuItem::new("Copy all inputs").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.copy_config_inputs(None, cx))));
                            if several {
                                m = m.item(crate::os_menu::OsMenuItem::new(if all_folded { "Expand all inputs" } else { "Collapse all inputs" }).on_click(move |_, _, cx| {
                                    let ids = ids.clone();
                                    v2.update(cx, |this, cx| {
                                        if all_folded {
                                            this.ui.cfg_folded.clear();
                                        } else {
                                            this.ui.cfg_folded.extend(ids);
                                        }
                                        cx.notify();
                                    })
                                }));
                            }
                            m.item(crate::os_menu::OsMenuItem::new("Visibility conditions…").on_click(move |_, window, cx| v3.update(cx, |this, cx| this.open_visibility_conditions(None, window, cx))))
                                .item(crate::os_menu::OsMenuItem::new("Input propagation…").on_click(move |_, window, cx| v4.update(cx, |this, cx| this.open_input_propagation(None, window, cx))))
                        });
                        crate::os_menu::mark_page_dropdown(&menu, cx);
                        crate::os_menu::open(e.position(), menu, window, cx);
                    })
                }),
        );
        let mut shown = 0;
        for input in &cfg.inputs {
            let kind_ix = match input.kind {
                ConfigInputKind::List { .. } => 0,
                ConfigInputKind::Checkbox { .. } => 1,
                _ => 2,
            };
            let only = self.ui.cfg_only_kinds;
            if (only.iter().any(|o| *o) && !only[kind_ix]) || !self.config_input_passes(&studio, input, &query) {
                continue;
            }
            shown += 1;
            let section = self.render_config_input(&studio, input, grid, window, cx);
            col = col.child(self.cfg_drop_target(&input.id, section, cx));
        }
        // Live2 config.json: a kind toggle (or the filter) leaving no input shows "No results found".
        if shown == 0 {
            col = col.child(noshape_ui::empty_line(div().px(noshape_ui::spaced(10.)).py(noshape_ui::spaced(12.)).text_size(noshape_ui::text_step(14.)).text_color(pal.text_muted)).child("No results found"));
        }
        if !cx.has_active_drag() {
            self.ui.cfg_drop = None;
        }
        col.into_any_element()
    }

    /// A configuration variable's table (live 433): "Usages ①" over one row
    /// per use ("Extrude 1 Depth"), or the "No features are configured" note.
    fn render_usages(&mut self, section: Div, id: &str, grid: Hsla, cx: &mut Context<Self>) -> Div {
        let pal = p();
        let usages = self.variable_usages(id, cx);
        if usages.is_empty() {
            self.ui.cfg_note.push(NO_FEATURES_CONFIGURED);
            return section.child(
                div().pt(noshape_ui::spaced(5.)).pr(noshape_ui::inset(5.)).child(
                    v_flex()
                        .p(noshape_ui::spaced(14.))
                        .rounded(noshape_ui::corner(5.25))
                        .bg(pal.info_fill)
                        .border_1()
                        .border_color(pal.info_outline)
                        .text_size(noshape_ui::text_step(14.))
                        .line_height(noshape_ui::text_line(21.))
                        .text_color(pal.info_text)
                        .map(noshape_ui::note_box)
                        .child(div().font_weight(noshape_ui::bold()).child("No features are configured")),
                ),
            );
        }
        let cell = || div().w(noshape_ui::length::column()).h(noshape_ui::md(34.)).flex_none().px(noshape_ui::field_side(3.)).flex().items_center().border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.));
        let badge = div().size(noshape_ui::length::glyph_lg()).rounded(noshape_ui::round()).bg(noshape_ui::role::border_strong()).flex().items_center().justify_center().text_size(noshape_ui::text_step(11.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent())).child(usages.len().to_string());
        let mut out = section.child(h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).child(cell().bg(crate::theme::p().table_header).map(noshape_ui::column_title).gap(noshape_ui::between(4.)).font_weight(noshape_ui::bold()).child("Usages").child(badge)));
        for u in usages {
            out = out.child(h_flex().border_l_1().border_color(grid).child(cell().child(div().truncate().child(u))));
        }
        out
    }

    fn render_config_input(&mut self, studio: &PartStudio, input: &ConfigInput, grid: Hsla, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let cfg = &studio.configuration;
        let iid = input.id.clone();
        let folded = self.ui.cfg_folded.contains(&iid);
        let current = cfg.value_of(&self.config_values, &iid).unwrap_or_default();
        // Live 433: "Hole Default: false".
        let default_text = input.default_text();
        // Live 433: variables read "Len (#Len)".
        let variable_ref = matches!(input.kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. }).then(|| format!("(#{})", input.id));
        // Header bar.
        let (i1, i2, i3) = (iid.clone(), iid.clone(), iid.clone());
        let picking = self.ui.configure_pick.as_deref() == Some(iid.as_str());
        let configurable = matches!(input.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. });
        let view = cx.entity();
        let header = h_flex()
            .id(SharedString::from(format!("cfg-head-{iid}")))
            // Live (cursors/670): drag the header to reorder the inputs.
            .on_drag(CfgInputDrag(iid.clone()), {
                let name = SharedString::from(input.name.clone());
                move |_, offset, _, cx| {
                    let name = name.clone();
                    cx.new(|_| CfgDragPill { name, offset })
                }
            })
            .h(noshape_ui::md(35.))
            .flex_none()
            .px(noshape_ui::spaced(6.))
            .joined()
            .gap(noshape_ui::between(4.))
            .bg(crate::theme::p().table_header)
            .border_t_1()
            .border_b_1()
            .border_l_1()
            .border_color(grid)
            .map(noshape_ui::table_name)
            .child(
                div()
                    .id(SharedString::from(format!("cfg-fold-{iid}")))
                    .map(|d| noshape_ui::title_fold(d, noshape_ui::length::slot_xs(), noshape_ui::spaced(6.), crate::ui::fold_arrow(!folded, crate::ui::glyph(if folded { "ui-chevron-right" } else { "ui-chevron-down" }, 10., pal.text))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.ui.cfg_folded.remove(&i1) {
                            this.ui.cfg_folded.insert(i1.clone());
                        }
                        cx.notify();
                    })),
            )
            // An input excluded from properties shows
            // `configuration-exclude-properties` between the chevron and the
            // name (live part-studio/531).
            .when(input.excluded, |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("cfg-excluded-{iid}")))
                        .size(noshape_ui::sm(25.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::assets::icon("configuration-exclude-properties", 20., cx))
                        .tooltip(crate::ui::tooltip("Excluded from affecting configured properties")),
                )
            })
            .child(self.config_name_cell(format!("in-name-{iid}"), input.name.clone(), (noshape_ui::text_step(16.), noshape_ui::medium()), window, cx, move |this, v, cx| {
                let id = i2.clone();
                this.edit_config(noshape_ops::config::RENAME_INPUT, cx, |ps| noshape_ops::config::rename_input(ps, &id, v));
            }))
            .children(variable_ref.map(|r| div().flex_none().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(pal.text).child(r)))
            .child(div().flex_1().min_w_0().pr(noshape_ui::after_name(4.) - noshape_ui::between(4.)).truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_hint()).child(format!("Default: {default_text}")))
            .when(configurable, |d| {
                d.child(
                    h_flex()
                        .id(SharedString::from(format!("cfg-configure-{iid}")))
                        .min_w_0()
                        .h(noshape_ui::item_height(23.))
                        .px(noshape_ui::spaced(4.))
                        .gap(noshape_ui::between(2.))
                        .bg(pal.panel)
                        // Live (psb 10-21 g): the button greys out (0.4) in the mode.
                        .when(picking, |d| d.opacity(noshape_ui::greyed(0.4)))
                        .border_1()
                        .border_color(grid)
                        .rounded(noshape_ui::corner(3.5))
                        .map(noshape_ui::pane_button)
                        .cursor_pointer()
                        .hover(|d| d.bg(pal.panel_hover))
                        .child(div().flex_none().child(crate::ui::glyph("plus", 14., pal.text)))
                        .child(noshape_ui::cut_label("Configure features").pr(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(13.)).text_color(pal.text))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.configure_pick = if this.ui.configure_pick.as_deref() == Some(i3.as_str()) { None } else { Some(i3.clone()) };
                            cx.notify();
                        })),
                )
            })
            // Help: an input with conditions shows the Visibility conditions
            // icon; clicking it opens the dialog for that input.
            .when(input.visible_when.is_some(), |d| {
                let vid = iid.clone();
                d.child(
                    div()
                        .id(SharedString::from(format!("cfg-vis-{iid}")))
                        .map(|d| noshape_ui::head_button(d, 25., noshape_ui::between(4.), crate::assets::icon("configuration-visibiliity", 20., cx)))
                        .tooltip(crate::ui::tooltip("Modify visibility conditions"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_visibility_conditions(Some(vid.clone()), window, cx))),
                )
            })
            .child({
                let (vm, mid) = (view.clone(), iid.clone());
                let index = studio.configuration.inputs.iter().position(|i| i.id == iid).unwrap_or(0);
                let count = studio.configuration.inputs.len();
                let excluded = input.excluded;
                let is_variable = matches!(input.kind, ConfigInputKind::Variable { .. });
                div()
                    .id(SharedString::from(format!("cfg-more-{iid}")))
                    .flex_none()
                    // The parity suite opens an input's ⋯ by the input's name ({"config_more": "Configuration"}).
                    .map(|d| crate::ui_script::mark(d, || format!("config_more:{}", input.name)))
                    .map(|d| noshape_ui::head_button(d, 25., noshape_ui::spaced(6.), crate::assets::icon("more", 20., cx)))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (v, id) = (vm.clone(), mid.clone());
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                            // Live (Help input-prop-contextmenu, config-copy-table):
                            // Copy table, Copy input, Move up / down, Rename,
                            // Visibility conditions…, Input propagation…, Delete.
                            let item = |label: &str, f: MenuAction| {
                                let v = v.clone();
                                crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, window, cx| v.update(cx, |this, cx| f(this, window, cx)))
                            };
                            let i1 = id.clone();
                            m = m.item(item("Copy table", Box::new(move |this, _, cx| this.copy_config_table(&i1, cx))));
                            let i2 = id.clone();
                            m = m.item(item("Copy input", Box::new(move |this, _, cx| this.copy_config_inputs(Some(&i2), cx))));
                            if index > 0 {
                                let i3 = id.clone();
                                m = m.item(item("Move up", Box::new(move |this, _, cx| this.move_config_input(&i3, -1, cx))));
                            }
                            if index + 1 < count {
                                let i4 = id.clone();
                                m = m.item(item("Move down", Box::new(move |this, _, cx| this.move_config_input(&i4, 1, cx))));
                            }
                            let i5 = id.clone();
                            m = m.item(item("Rename", Box::new(move |this, _, cx| {
                                this.ui.cfg_editing = Some(format!("in-name-{i5}"));
                                this.ui.cfg_editing_focus = true;
                                cx.notify();
                            })));
                            // A variable input: Edit definition… after Rename (live 710).
                            if is_variable {
                                let i11 = id.clone();
                                m = m.item(item("Edit definition…", Box::new(move |this, window, cx| this.open_variable_input(Some(i11.clone()), window, cx))));
                            }
                            // Live (434): Edit FeatureScript IDs…, Exclude from /
                            // Include in properties (bundle `setIsCosmetic`).
                            let i9 = id.clone();
                            m = m.item(item("Edit FeatureScript IDs…", Box::new(move |this, window, cx| this.open_edit_fs_ids(&i9, window, cx))));
                            let i10 = id.clone();
                            m = m.item(item(if excluded { "Include in properties" } else { "Exclude from properties" }, Box::new(move |this, _, cx| {
                                let id = i10.clone();
                                this.edit_config(if excluded { "Include in properties" } else { "Exclude from properties" }, cx, |ps| {
                                    if let Some(i) = ps.configuration.inputs.iter_mut().find(|i| i.id == id) {
                                        i.excluded = !excluded;
                                    }
                                });
                            })));
                            let i6 = id.clone();
                            m = m.item(item("Visibility conditions…", Box::new(move |this, window, cx| this.open_visibility_conditions(Some(i6.clone()), window, cx))));
                            let i7 = id.clone();
                            m = m.item(item("Input propagation…", Box::new(move |this, window, cx| this.open_input_propagation(Some(&i7), window, cx))));
                            let i8 = id.clone();
                            m.item(item("Delete", Box::new(move |this, _, cx| {
                                let id = i8.clone();
                                this.edit_config(noshape_ops::config::DELETE_INPUT, cx, |ps| noshape_ops::config::delete_input(ps, &id));
                            })))
                        });
                        crate::os_menu::mark_page_dropdown(&menu, cx);
                        crate::os_menu::open(e.position(), menu, window, cx);
                    })
            });
        let mut section = v_flex().mb(noshape_ui::spaced(10.)).child(header);
        if folded {
            return section.into_any_element();
        }
        // Rows: the configurations (List), the two states (Checkbox) or the
        // variable's default (Configuration variable).
        let rows: Vec<(String, String)> = match &input.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| (o.id.clone(), o.name.clone())).collect(),
            // Live 433: a Value column, ☐ (false) then ☑ (true).
            ConfigInputKind::Checkbox { .. } => vec![("false".into(), "false".into()), ("true".into(), "true".into())],
            _ => Vec::new(),
        };
        let mut columns: Vec<(usize, &ConfiguredParam)> = cfg.configured.iter().enumerate().filter(|(_, c)| c.input == iid).collect();
        // Live 1725: grouped under their feature (in feature order), each
        // feature's in its parameter order, not the order configured.
        let place = |c: &ConfiguredParam| {
            let fi = studio.index_of(c.feature).unwrap_or(usize::MAX);
            let pi = studio.feature(c.feature).and_then(|f| f.feature_type()).and_then(|t| t.params.iter().position(|p| p.id == c.param)).unwrap_or(usize::MAX);
            (fi, pi)
        };
        columns.sort_by_key(|(_, c)| place(c));
        const NAME_W: f32 = 140.;
        const COL_W: f32 = 140.;
        const ROW_H: f32 = 34.;
        let cell = |w: f32| div().w(px(w)).h(noshape_ui::md(ROW_H)).flex_none().px(noshape_ui::field_side(3.)).flex().items_center().border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.));
        let head = |w: f32| cell(w).bg(pal.table_header).map(noshape_ui::column_title).font_weight(noshape_ui::bold());
        // Column widths: live's grips (`ui::col_grip`), per input table (live:
        // widening Size's Name left Shape's alone).
        let table = format!("config-{iid}");
        let name_w = crate::ui::col_w(&table, "name", NAME_W);
        let col_key = |c: &ConfiguredParam| format!("{:?}-{}", c.feature, c.param);
        let col_ws: Vec<f32> = columns.iter().map(|(_, c)| crate::ui::col_w(&table, &col_key(c), COL_W)).collect();
        match &input.kind {
            ConfigInputKind::Variable { default, .. } => {
                let a = iid.clone();
                let value = self.config_name_cell(format!("var-def-{iid}"), default.text.clone(), (noshape_ui::text_step(13.33), noshape_ui::regular()), window, cx, move |this, v, cx| {
                    let a = a.clone();
                    this.edit_config(noshape_ops::config::EDIT_VARIABLE_INPUT, cx, |ps| noshape_ops::config::set_variable_default(ps, &a, v));
                });
                let _ = value;
                section = self.render_usages(section, &input.id, grid, cx);
            }
            ConfigInputKind::Text { .. } => {
                section = self.render_usages(section, &input.id, grid, cx);
            }
            _ => {
                // Header (live 444): "Name" (or "Value"), then per feature a
                // bold group cell over its parameters' bold cells.
                let first = if matches!(input.kind, ConfigInputKind::Checkbox { .. }) { "Value" } else { "Name" };
                let label_of = |c: &ConfiguredParam| -> String {
                    if let Some(id) = c.param.strip_prefix(noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX) {
                        // Input propagation: the source input's name ("Size").
                        return self.derived_input_name(c.feature, id, cx);
                    }
                    studio.feature(c.feature).and_then(|f| f.feature_type()).and_then(|t| t.param(&c.param)).map(|p| p.column_label().to_string()).unwrap_or_else(|| if c.param == noshape_model::configuration::SUPPRESSED_PARAM { "Unsuppressed".into() } else { "?".into() })
                };
                // The runner's column names (README config_cell): a parameter's label, a suppression's feature.
                let col_names: Vec<String> = columns
                    .iter()
                    .map(|(_, c)| match c.param == noshape_model::configuration::SUPPRESSED_PARAM {
                        true => studio.feature(c.feature).map(|f| f.name.clone()).unwrap_or_default(),
                        false => label_of(c),
                    })
                    .collect();
                let input_name = input.name.clone();
                if columns.is_empty() {
                    section = section.child(h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).child(head(name_w).relative().child(first).child(crate::ui::col_grip(&table, "name", NAME_W))));
                } else {
                    let mut groups = h_flex();
                    let mut params = h_flex();
                    let mut k = 0;
                    while k < columns.len() {
                        let f = columns[k].1.feature;
                        let n = columns[k..].iter().take_while(|(_, c)| c.feature == f).count();
                        let fname = studio.feature(f).map(config_group_name).unwrap_or_else(|| "Deleted feature".into());
                        groups = groups.child(head(col_ws[k..k + n].iter().sum()).child(div().truncate().child(fname)));
                        for (q, (_, c)) in columns[k..k + n].iter().enumerate() {
                            params = params.child(head(col_ws[k + q]).relative().child(div().truncate().child(label_of(c))).child(crate::ui::col_grip(&table, &col_key(c), COL_W)));
                        }
                        k += n;
                    }
                    section = section.child(
                        h_flex()
                            .border_l_1()
                            .border_color(grid)
                            .map(noshape_ui::table_top)
                            .child(div().w(px(name_w)).h(noshape_ui::md(ROW_H) * 2.).relative().flex_none().flex().items_center().map(noshape_ui::column_title).border_r_1().border_b_1().border_color(grid).bg(crate::theme::p().table_header).font_weight(noshape_ui::bold()).text_size(noshape_ui::text_step(14.)).child(first).child(crate::ui::col_grip(&table, "name", NAME_W)))
                            .child(v_flex().child(groups).child(params)),
                    );
                }
                for (rk, rname) in &rows {
                    let active = *rk == current;
                    let name_el: AnyElement = if matches!(input.kind, ConfigInputKind::List { .. }) {
                        let i = rows.iter().position(|(k, _)| k == rk).unwrap_or(0);
                        self.option_name_cell(&iid, &rows, i, active, window, cx)
                    } else {
                        // A checkbox's rows show its states as read-only boxes
                        // (live 433: #999 filled, a white check for true).
                        div()
                            .size(noshape_ui::length::glyph_sm())
                            .ml(noshape_ui::spaced(1.))
                            .rounded(noshape_ui::corner(3.))
                            .bg(noshape_ui::role::border_strong())
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(rk == "true", |d| d.child(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(10.)).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                            .map(|d| noshape_ui::check_locked(d, rk == "true"))
                            .into_any_element()
                    };
                    let (da, db, vr) = (iid.clone(), rk.clone(), view.clone());
                    let row_selector = format!("cfg-row {iid} {rk}");
                    let mut row = h_flex()
                        .id(SharedString::from(format!("cfg-row-{iid}-{rk}")))
                        .debug_selector(move || row_selector)
                        .on_mouse_down(MouseButton::Right, cx.listener(|this, _, window, cx| window.focus(&this.panel_row_focus, cx)))
                        .border_l_1()
                        .border_color(grid)
                        .child(
                            cell(name_w)
                                // The runner's row: its Name cell, where live's runner clicks (qa UIS-CONFIG-ROW-MENU).
                                .map(|d| crate::ui_script::mark(d, || format!("config_row:{rname}")))
                                .map(|d| config_cell_mark(d, &input_name, rname, first))
                                // Live's runner names the row's frozen name cell by an empty column (cf469-gutter-probe).
                                .map(|d| crate::ui_script::mark_first(d, || format!("config_cell:{rname}:")))
                                .relative()
                                .cursor_pointer()
                                .pl(noshape_ui::field_side(6.))
                                .when(matches!(input.kind, ConfigInputKind::Checkbox { .. }), |d| d.bg(noshape_ui::role::part_studio_config_check()))
                                .id("cfg-row-name")
                                .map(|d| noshape_ui::answering(d, !matches!(input.kind, ConfigInputKind::Checkbox { .. })))
                                .when(active, |d| d.text_color(pal.accent).font_weight(noshape_ui::medium()).child(noshape_ui::row_in_use(3., pal.accent)))
                                .child(name_el),
                        )
                        // A plain click doesn't switch: only the row menu's Switch to and the feature list's box do (live2
                        // cfg-1118, qa CFGFEEL-ROW-CLICK-SWITCHES).
                        .when(matches!(input.kind, ConfigInputKind::List { .. }), |d| {
                            // Live 1717, ps-feel2-1118 follow-up: Switch to "X" and Delete row (not the current row; the
                            // default row too while another is current), Set as default (not the default), Duplicate
                            // row, Move up / down by position.
                            let ri = rows.iter().position(|(k, _)| k == rk).unwrap_or(0);
                            let n = rows.len();
                            let is_default = matches!(&input.kind, ConfigInputKind::List { default, .. } if default == rk);
                            let row_name = rname.clone();
                            let current = current.clone();
                            d.os_context_menu(move |m, window, cx| {
                                // The pressed row takes the keyboard before the menu opens (live config-row-move-up: "other").
                                let row_focus = vr.read(cx).panel_row_focus.clone();
                                window.focus(&row_focus, cx);
                                // After its action the keyboard is on the page (live config-row-duplicate: none).
                                let m = m.focus_after_action(vr.read(cx).focus.clone());
                                type OptEdit = fn(&mut noshape_model::partstudio::PartStudio, &str, &str);
                                let op = |label: String, undo: &'static str, f: OptEdit| {
                                    let (v, a, b) = (vr.clone(), da.clone(), db.clone());
                                    crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| {
                                        let (a, b) = (a.clone(), b.clone());
                                        v.update(cx, |this, cx| this.edit_config(undo, cx, |ps| f(ps, &a, &b)));
                                    })
                                };
                                let mv = |label: &str, by: isize| {
                                    let (v, a, b) = (vr.clone(), da.clone(), db.clone());
                                    crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, _, cx| {
                                        let (a, b) = (a.clone(), b.clone());
                                        v.update(cx, |this, cx| this.edit_config(noshape_ops::config::MOVE_OPTION, cx, |ps| noshape_ops::config::move_option(ps, &a, &b, by)));
                                    })
                                };
                                let (vs, sa, sb) = (vr.clone(), da.clone(), db.clone());
                                m.when(!active, |m| {
                                    m.item(crate::os_menu::OsMenuItem::new(format!("Switch to \"{row_name}\"")).on_click(move |_, w, cx| {
                                        let (a, b) = (sa.clone(), sb.clone());
                                        vs.update(cx, |this, cx| this.set_config_value(&a, b, w, cx));
                                    }))
                                })
                                // The current configuration stays (an unset value
                                // follows the default, so it is pinned first).
                                .when(!is_default, |m| {
                                    let (v, a, b, cur) = (vr.clone(), da.clone(), db.clone(), current.clone());
                                    m.item(crate::os_menu::OsMenuItem::new("Set as default").on_click(move |_, _, cx| {
                                        let (a, b, cur) = (a.clone(), b.clone(), cur.clone());
                                        v.update(cx, |this, cx| {
                                            this.config_values.0.entry(a.clone()).or_insert(cur);
                                            this.edit_config(noshape_ops::config::SET_DEFAULT_OPTION, cx, |ps| noshape_ops::config::set_default_option(ps, &a, &b));
                                        })
                                    }))
                                })
                                .item(op("Duplicate row".into(), noshape_ops::config::DUPLICATE_OPTION, |ps, a, b| {
                                    noshape_ops::config::duplicate_option(ps, a, b);
                                }))
                                .when(ri > 0, |m| m.item(mv("Move up", -1)))
                                .when(ri + 1 < n, |m| m.item(mv("Move down", 1)))
                                .when(!active, |m| m.item(op("Delete row".into(), noshape_ops::config::DELETE_OPTION, noshape_ops::config::delete_option).icon_name("menu-delete")))
                            })
                        });
                    for (q, (ci, c)) in columns.iter().enumerate() {
                        // The active configuration's values are bold (live2 config.json cellColours).
                        let value = self.configured_value_cell(*ci, c, rk, active, window, cx);
                        row = row.child(cell(col_ws[q]).map(|d| config_cell_mark(d, &input_name, rname, &col_names[q])).when(active, |d| d.font_weight(noshape_ui::bold())).child(value));
                    }
                    section = section.child(row);
                }
                // The italic "Name" row adds a configuration (List).
                if matches!(input.kind, ConfigInputKind::List { .. }) {
                    let a = iid.clone();
                    // Keyed by the row count, so the row is empty again after adding.
                    let key = format!("opt-new-{iid}-{}", rows.len());
                    // Live workflow 14: a name + Enter adds the row and the next empty Name row takes the keys.
                    self.ui.cfg_enter_next.insert(key.clone(), format!("{CFG_ADD_ROW}{iid}"));
                    let first = rows.first().map(|(k, _)| format!("opt-{iid}-{k}"));
                    let st = self.cell_input(key, String::new(), window, cx, move |this, v, cx| {
                        let name = v.trim().to_string();
                        if name.is_empty() {
                            return;
                        }
                        let a = a.clone();
                        this.edit_config(noshape_ops::config::ADD_OPTION, cx, |ps| {
                            noshape_ops::config::add_option(ps, &a, name);
                        });
                        // Live2 ps-feel2-1118: name + Tab adds the row and frames the first row's name.
                        if this.ui.cfg_tab_from_new.take().as_deref() == Some(a.as_str()) {
                            this.ui.cfg_frame_pending.clone_from(&first);
                        }
                    });
                    if self.ui.cfg_focus_new_row.as_ref() == Some(&iid) {
                        self.ui.cfg_focus_new_row = None;
                        st.update(cx, |s, cx| s.focus(window, cx));
                    }
                    let tab_from = iid.clone();
                    // Live workflow 14: the Name input taking the keys has the blue focus box (#1651b0, 2 px).
                    let focused = st.read(cx).focus_handle(cx).is_focused(window);
                    section = section.child(
                        h_flex().border_l_1().border_color(grid).child(
                            cell(name_w)
                                .map(|d| config_cell_mark(d, &input_name, "", "Name"))
                                .relative()
                                // Tab reaches the input as its IndentInline action (no key listener sees it).
                                .capture_action(cx.listener(move |this, _: &gpui_kit::component::input::IndentInline, _, _| {
                                    this.ui.cfg_tab_from_new = Some(tab_from.clone());
                                }))
                                .child(crate::ui::input_with_placeholder(&st, "Name", cx).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::outside_field(3.)))
                                .when(focused, |d| {
                                    let at = iid.clone();
                                    d.child(div().debug_selector(move || format!("cfg-new-focus-{at}")).absolute().inset_0().map(|d| noshape_ui::cell_editor(d, true, p().accent)))
                                }),
                        ),
                    );
                }
                if columns.is_empty() {
                    // A List's note says how to configure while it is the only input; a Checkbox's, or one beside other
                    // inputs, is the heading alone (live config-checkbox-toggle, cfg46-pin-switch s10).
                    let list = matches!(input.kind, ConfigInputKind::List { .. }) && studio.configuration.inputs.len() == 1;
                    self.ui.cfg_note.push(if list { NO_FEATURES_CONFIGURED_HINT } else { NO_FEATURES_CONFIGURED });
                    section = section.child(
                        div().pt(noshape_ui::spaced(5.)).pr(noshape_ui::inset(5.)).child(
                            v_flex()
                                .p(noshape_ui::spaced(14.))
                                .rounded(noshape_ui::corner(5.25))
                                .bg(pal.info_fill)
                                .border_1()
                                .border_color(pal.info_outline)
                                .text_size(noshape_ui::text_step(14.))
                                .line_height(noshape_ui::text_line(21.))
                                .text_color(pal.info_text)
                                .map(noshape_ui::note_box)
                                .child(div().font_weight(noshape_ui::bold()).child(NO_FEATURES_CONFIGURED))
                                .when(list, |d| d.child("Right-click a dimension, a feature or one of its parameters to configure it.")),
                        ),
                    );
                }
            }
        }
        section.into_any_element()
    }

    /// A List row's name, spreadsheet style (live2 ps-feel2-1118): a click frames the cell (blue 2 px), typing on it
    /// replaces the name, Return commits and frames the row below (below the last: the add row takes the keyboard),
    /// Up / Down move the frame, Esc unframes or restores, a double-click edits the name; no switch.
    fn option_name_cell(&mut self, iid: &str, rows: &[(String, String)], i: usize, active: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (rk, rname) = &rows[i];
        let cell = format!("opt-{iid}-{rk}");
        let key_of = |j: usize| format!("opt-{iid}-{}", rows[j].0);
        let up = i.checked_sub(1).map(key_of);
        let down = (i + 1 < rows.len()).then(|| key_of(i + 1));
        self.ui.cfg_enter_next.insert(cell.clone(), down.clone().unwrap_or_else(|| format!("{CFG_ADD_ROW}{iid}")));
        let weight = if active { noshape_ui::medium() } else { noshape_ui::regular() };
        if self.ui.cfg_editing.as_deref() == Some(cell.as_str()) {
            let (a, b) = (iid.to_string(), rk.clone());
            return self.config_name_cell(cell.clone(), rname.clone(), (noshape_ui::text_step(13.33), weight), window, cx, move |this, v, cx| {
                let (a, b) = (a.clone(), b.clone());
                this.edit_config(noshape_ops::config::RENAME_OPTION, cx, |ps| noshape_ops::config::rename_option(ps, &a, &b, v));
            });
        }
        if self.ui.cfg_frame_pending.as_deref() == Some(cell.as_str()) {
            self.ui.cfg_frame_pending = None;
            let f = cx.focus_handle();
            window.focus(&f, cx);
            self.ui.cfg_framed = Some((cell.clone(), f));
        } else if self.ui.cfg_framed.as_ref().is_some_and(|(k, f)| *k == cell && !f.is_focused(window)) {
            self.ui.cfg_framed = None;
        }
        let framed = self.ui.cfg_framed.as_ref().filter(|(k, _)| *k == cell).map(|(_, f)| f.clone());
        let (c1, c2, list) = (cell.clone(), cell.clone(), iid.to_string());
        div()
            .id(SharedString::from(format!("cfgname-{cell}")))
            .debug_selector({
                let c = cell.clone();
                move || format!("cfgname {c}")
            })
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .ml(noshape_ui::spaced(-6.))
            .pl(noshape_ui::spaced(4.))
            .map(|d| noshape_ui::cell_editor(d, framed.is_some(), p().accent))
            .map(noshape_ui::cell_fill)
            .map(|d| noshape_ui::answering(d, framed.is_some()))
            .when_some(framed, |d, f| {
                d.key_context("Input").track_focus(&f).on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    let k = &e.keystroke;
                    let plain = !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform);
                    let frame = |this: &mut Self, key: String, window: &mut Window, cx: &mut Context<Self>| {
                        let f = cx.focus_handle();
                        window.focus(&f, cx);
                        this.ui.cfg_framed = Some((key, f));
                    };
                    match k.key.as_str() {
                        "escape" => this.ui.cfg_framed = None,
                        "enter" => {
                            this.ui.cfg_editing = Some(c1.clone());
                            this.ui.cfg_editing_focus = true;
                        }
                        "up" => match up.clone() {
                            Some(u) => frame(this, u, window, cx),
                            None => return,
                        },
                        "down" => match down.clone() {
                            Some(d) => frame(this, d, window, cx),
                            None => {
                                this.ui.cfg_framed = None;
                                this.ui.cfg_focus_new_row = Some(list.clone());
                            }
                        },
                        // Backspace opens it empty (live cf137-row-name-empty s20).
                        "backspace" => this.type_into_framed(&c1, "", window, cx),
                        _ => match k.key_char.clone().filter(|_| plain) {
                            Some(ch) => this.type_into_framed(&c1, &ch, window, cx),
                            None => return,
                        },
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
            })
            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).font_weight(weight).child(rname.clone()))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if e.click_count() >= 2 {
                    this.ui.cfg_editing = Some(c2.clone());
                    this.ui.cfg_editing_focus = true;
                    this.ui.cfg_framed = None;
                } else {
                    let f = cx.focus_handle();
                    window.focus(&f, cx);
                    this.ui.cfg_framed = Some((c2.clone(), f));
                }
                cx.notify();
            }))
            .into_any_element()
    }

    /// Typing on a framed cell edits it from the typed text; keys typed before its input shows add to it.
    fn type_into_framed(&mut self, cell: &str, ch: &str, window: &mut Window, cx: &mut Context<Self>) {
        // The input shows already but hasn't the keyboard yet (focused in its first draw): the key goes on its text.
        if self.ui.cfg_editing.as_deref() == Some(cell)
            && self.ui.cfg_edit_initial.is_none()
            && let Some((st, _)) = self.panel_inputs.get(cell).cloned()
        {
            st.update(cx, |s, cx| {
                let text = format!("{}{ch}", s.value());
                let end = text.len();
                s.set_value(text, window, cx);
                s.focus(window, cx);
                s.set_selected_range(end..end, cx);
            });
            return;
        }
        let pending = self.ui.cfg_edit_initial.take().filter(|_| self.ui.cfg_editing.as_deref() == Some(cell)).unwrap_or_default();
        self.ui.cfg_editing = Some(cell.to_string());
        self.ui.cfg_editing_focus = true;
        self.ui.cfg_edit_initial = Some(pending + ch);
    }

    /// A table/title text that turns into an input on double-click (or from
    /// "Rename"); Enter or a click elsewhere commits.
    fn config_name_cell(&mut self, key: String, text: String, (size, weight): (Pixels, FontWeight), window: &mut Window, cx: &mut Context<Self>, commit: impl Fn(&mut Self, String, &mut Context<Self>) + 'static) -> AnyElement {
        if self.ui.cfg_editing.as_deref() == Some(key.as_str()) {
            let k = key.clone();
            let st = self.cell_input(key.clone(), text.clone(), window, cx, move |this, v, cx| {
                if this.ui.cfg_editing.as_deref() == Some(k.as_str()) {
                    this.ui.cfg_editing = None;
                }
                commit(this, v, cx);
            });
            // Focus once when the rename opens (a dialog opened later keeps
            // the keyboard).
            if std::mem::take(&mut self.ui.cfg_editing_focus) {
                let initial = self.ui.cfg_edit_initial.take();
                st.update(cx, |s, cx| {
                    s.focus(window, cx);
                    // Typing on a framed value replaces it; a double-click selects it (live).
                    match initial {
                        Some(t) => {
                            let end = t.len();
                            s.set_value(t, window, cx);
                            s.set_selected_range(end..end, cx);
                        }
                        None => s.select_all(window, cx),
                    }
                });
            }
            let (k2, st2, original) = (key.clone(), st.clone(), text.clone());
            return div()
                .flex_1()
                .min_w_0()
                // Escape cancels the rename.
                .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "escape" && this.ui.cfg_editing.as_deref() == Some(k2.as_str()) {
                        // Back to the old name, so the blur commits no change.
                        st2.update(cx, |s, cx| s.set_value(original.clone(), window, cx));
                        this.ui.cfg_editing = None;
                        let fh = this.focus_handle(cx);
                        window.focus(&fh, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .child(Input::new(&st).appearance(false).text_size(size).font_weight(weight).pl(noshape_ui::outside_field(3.)))
                .into_any_element();
        }
        div()
            .id(SharedString::from(format!("cfgtxt-{key}")))
            .debug_selector(|| format!("cfgtxt-{key}"))
            .min_w(noshape_ui::xs(0.))
            .map(noshape_ui::word_room)
            .text_size(size)
            .font_weight(weight)
            .child(div().min_w_0().truncate().child(text))
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                if e.click_count() >= 2 {
                    this.ui.cfg_editing = Some(key.clone());
                    this.ui.cfg_editing_focus = true;
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// A configured parameter's value for one configuration: a checkbox for
    /// booleans (Suppressed), editable text otherwise.
    fn configured_value_cell(&mut self, ci: usize, c: &ConfiguredParam, key: &str, active: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let val = c.values.get(key).cloned();
        let kk = key.to_string();
        // A propagated input: the Derived source's option, as a dropdown.
        if let Some(src_input) = c.param.strip_prefix(noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX) {
            let tab = self.studio(cx).and_then(|s| s.feature(c.feature)).map(|f| f.params.text("partStudio").to_string()).unwrap_or_default();
            let options: Vec<(String, String)> = match self.source_input(&tab, src_input, cx).map(|i| i.kind) {
                Some(ConfigInputKind::List { options, .. }) => options.into_iter().map(|o| (o.id, o.name)).collect(),
                Some(ConfigInputKind::Checkbox { .. }) => vec![("true".into(), "true".into()), ("false".into(), "false".into())],
                _ => Vec::new(),
            };
            let current = match &val {
                Some(ParamValue::Text(t)) | Some(ParamValue::Enum(t)) => t.clone(),
                _ => String::new(),
            };
            let label = options.iter().find(|(o, _)| *o == current).map(|(_, n)| n.clone()).unwrap_or(current);
            let view = cx.entity();
            let pal = p();
            return h_flex()
                .id(SharedString::from(format!("cpv-sel-{ci}-{key}")))
                .flex_1()
                .justify_between()
                .cursor_pointer()
                .child(div().truncate().child(label))
                .child(crate::ui::menu_arrow("ui-caret-down", 9., pal.text))
                .on_click(move |e: &ClickEvent, window, cx| {
                    let (v, kk, options) = (view.clone(), kk.clone(), options.clone());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        for (o, n) in &options {
                            let (v, kk, o) = (v.clone(), kk.clone(), o.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new(n.clone()).on_click(move |_, _, cx| {
                                let (kk, o) = (kk.clone(), o.clone());
                                v.update(cx, |this, cx| {
                                    this.edit_config(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |ps| noshape_ops::config::set_configured_value(ps, ci, &kk, ParamValue::Text(o)));
                                })
                            }));
                        }
                        m
                    });
                    crate::os_menu::open(e.position(), menu, window, cx);
                })
                .into_any_element();
        }
        if let Some(ParamValue::Bool(b)) = val {
            // A suppression column is live's "Unsuppressed": ticked while the feature is on (config-suppression-list).
            // Its click leaves the keyboard on the table (live cfg45-row-added: a focused div).
            let shown = b != (c.param == noshape_model::configuration::SUPPRESSED_PARAM);
            return div()
                .flex_1()
                .flex()
                .map(noshape_ui::column_mark)
                .child(crate::ui::os_checkbox(SharedString::from(format!("cpv-{ci}-{key}")), "", shown).debug_selector(|| format!("cpv-{ci}-{key}")).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    window.focus(&this.panel_row_focus, cx);
                    let kk = kk.clone();
                    this.edit_config(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |ps| noshape_ops::config::set_configured_value(ps, ci, &kk, ParamValue::Bool(!b)));
                })))
                .into_any_element();
        }
        let text = match &val {
            Some(ParamValue::Expr(e)) => e.text.clone(),
            Some(ParamValue::Enum(s)) | Some(ParamValue::Text(s)) => s.clone(),
            _ => String::new(),
        };
        let cell = format!("cp-{ci}-{key}");
        let rows: Vec<String> = match self.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == c.input)).map(|i| &i.kind) {
            Some(ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
            _ => Vec::new(),
        };
        let at = rows.iter().position(|r| r == key);
        let below = at.and_then(|i| rows.get(i + 1)).map(|b| format!("cp-{ci}-{b}"));
        let above = at.and_then(|i| i.checked_sub(1)).and_then(|i| rows.get(i)).map(|a| format!("cp-{ci}-{a}"));
        if let Some(b) = &below {
            self.ui.cfg_enter_next.insert(cell.clone(), b.clone());
        }
        // A plain number in a length or angle cell takes the workspace unit, as a quantity field writes it ("40" →
        // "40 mm").
        let dim = self.studio(cx).and_then(|s| s.feature(c.feature)).and_then(|f| noshape_model::features::get(&f.type_id)).and_then(|t| t.param(&c.param).and_then(|p| match &p.kind {
            noshape_model::params::ParamKind::Num(n) if n.kind != noshape_model::params::NumKind::Integer => Some(n.kind.dim()),
            _ => None,
        }));
        let units = self.doc.read(cx).session.doc.settings.units;
        let numeric = self.studio(cx).and_then(|s| s.feature(c.feature)).and_then(|f| noshape_model::features::get(&f.type_id)).and_then(|t| t.param(&c.param).map(|p| matches!(p.kind, noshape_model::params::ParamKind::Num(_)))).unwrap_or(false);
        // The active row's value that fails is pink (live2 cfg-1118 e3: "abc" on f9ebec); other rows stay silent.
        let bad = active && numeric && !text.trim().is_empty() && noshape_units::evaluate(&dim.map_or(text.clone(), |d| with_default_unit(&text, d, &units)), &self.display.variables).is_err();
        let editor = self.config_name_cell(cell.clone(), text.clone(), (noshape_ui::text_step(13.33), noshape_ui::regular()), window, cx, move |this, v, cx| {
            let v = dim.map_or(v.clone(), |d| with_default_unit(&v, d, &units));
            let kk = kk.clone();
            this.edit_config(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |ps| noshape_ops::config::set_configured_text(ps, ci, &kk, v));
        });
        // Editing keeps the cell's blue frame round the in-place input (live `os-table-cell-selected` +
        // `input.os-param-number`; CONFIG-CELL-EDIT-LOOK).
        if self.ui.cfg_editing.as_deref() == Some(cell.as_str()) {
            let framed = div().id(SharedString::from(format!("cpv-edit-{cell}"))).relative().flex_1().min_w_0().h_full().flex().items_center().map(|d| noshape_ui::cell_editor(d, true, p().accent)).map(noshape_ui::cell_fill).child(editor);
            // A number cell's autofill as a field's (live cfg45-list-checkbox: "40 mm" lists mm, max(, min().
            let scope = self.display.variables.clone();
            if numeric {
                self.ui.var_scope.insert(cell.clone(), (dim, scope.clone()));
            }
            return self.with_cell_completion(framed, &cell, &scope, cx).into_any_element();
        }
        // Live 10-27 (CONFIG-CELL-EDIT): a click frames the whole cell (blue 2 px), typing on it replaces the value
        // in place, Esc unframes, a double-click edits with the value selected.
        // A click elsewhere (the frame lost the keyboard) unframes it.
        if self.ui.cfg_framed.as_ref().is_some_and(|(k, f)| *k == cell && !f.is_focused(window)) {
            self.ui.cfg_framed = None;
        }
        let framed = self.ui.cfg_framed.as_ref().filter(|(k, _)| *k == cell).map(|(_, f)| f.clone());
        let pal = p();
        let (c1, c2, c3) = (cell.clone(), cell.clone(), cell.clone());
        div()
            .id(SharedString::from(format!("cpv-{cell}")))
            .debug_selector(|| format!("cpv-{cell}"))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .map(|d| noshape_ui::cell_editor(d, framed.is_some(), pal.accent))
            .map(noshape_ui::cell_fill)
            .when_some(framed, |d, f| {
                // An "Input" context: the Part Studio's single-key shortcuts stay quiet while typing here.
                d.key_context("Input").track_focus(&f).on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    let k = &e.keystroke;
                    let plain = !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform);
                    // Up / Down move the frame (live2 ps-feel2-1118).
                    let step = match k.key.as_str() {
                        "up" => Some(above.clone()),
                        "down" => Some(below.clone()),
                        _ => None,
                    };
                    if let Some(to) = step {
                        if let Some(to) = to {
                            let f = cx.focus_handle();
                            window.focus(&f, cx);
                            this.ui.cfg_framed = Some((to, f));
                        }
                    } else if k.key == "escape" {
                        this.ui.cfg_framed = None;
                    } else if k.key == "enter" {
                        this.ui.cfg_editing = Some(c1.clone());
                        this.ui.cfg_editing_focus = true;
                    } else if k.key == "backspace" {
                        this.type_into_framed(&c1, "", window, cx);
                    } else if let Some(ch) = k.key_char.clone().filter(|_| plain) {
                        this.type_into_framed(&c1, &ch, window, cx);
                    } else {
                        return;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
            })
            .when(bad, |d| d.bg(pal.error_fill).debug_selector(move || format!("cfg-bad {c3}")))
            // A number cell: the › expander at its left and the parameter's ± icon at its right (live2 cfg-1118 e3).
            .when(numeric, |d| d.child(div().flex_none().pl(noshape_ui::spaced(5.)).pr(noshape_ui::spaced(12.)).child(crate::ui::glyph("ui-chevron-right", 9., noshape_ui::role::border_control()))))
            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.33)).child(text))
            .when(numeric, |d| d.child(crate::assets::icon("tolerance", 22., cx)))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if e.click_count() >= 2 {
                    this.ui.cfg_editing = Some(c2.clone());
                    this.ui.cfg_editing_focus = true;
                    this.ui.cfg_framed = None;
                } else {
                    let f = cx.focus_handle();
                    window.focus(&f, cx);
                    this.ui.cfg_framed = Some((c2.clone(), f));
                }
                cx.notify();
            }))
            .into_any_element()
    }

    /// "Configured properties" tab (Help PartStudio__configured_properties;
    /// live psb 10-20 q, part-studio/600–656): "Properties for <part> ▾",
    /// Add property ▾ and ⋯ over the part's sparse table, or a blue info box
    /// while it has none; a blue line on top when inputs are excluded.
    fn render_configured_properties(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        use noshape_model::configured_properties as cp;
        let pal = p();
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let Some(studio) = self.studio(cx).cloned() else { return div().into_any_element() };
        let parts: Vec<(noshape_model::BodyId, String)> = self.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| (b.id.clone(), b.name.clone())).collect();
        let part = self.ui.cp_part.clone().filter(|p| parts.iter().any(|(id, _)| id == p)).or_else(|| parts.first().map(|(id, _)| id.clone()));
        let Some(part) = part else { return div().into_any_element() };
        let part_name = parts.iter().find(|(id, _)| *id == part).map(|(_, n)| n.clone()).unwrap_or_default();
        let table = cp::table(&studio, &part).cloned();
        let view = cx.entity();
        // "Properties for Part 1 ▾": the part list, ✓ before parts with a
        // table (live 618).
        let part_menu = {
            let (view, parts) = (view.clone(), parts.clone());
            let with_table: Vec<noshape_model::BodyId> = studio.property_tables.iter().map(|t| t.part.clone()).collect();
            div()
                .id("cp-part")
                .flex()
                .items_center()
                .joined()
                .gap(noshape_ui::between(2.))
                .map(noshape_ui::word_button)
                .cursor_pointer()
                .text_color(noshape_ui::role::part_studio_config_name())
                .child(part_name.clone())
                .child(crate::ui::menu_arrow("ui-caret-down", 8., noshape_ui::role::part_studio_config_name()))
                .on_click(move |e: &ClickEvent, window, cx| {
                    let (view, parts, with_table) = (view.clone(), parts.clone(), with_table.clone());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        for (id, name) in &parts {
                            let (v, id2) = (view.clone(), id.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new(name.clone()).checked(with_table.contains(id)).on_click(move |_, _, cx| {
                                v.update(cx, |this, cx| {
                                    this.ui.cp_part = Some(id2.clone());
                                    this.ui.cp_selected = None;
                                    cx.notify();
                                })
                            }));
                        }
                        m
                    });
                    crate::os_menu::open(e.position(), menu, window, cx);
                })
        };
        // Add property ▾ drops below the button, right-aligned (live 534).
        let add_menu = {
            let (view, part, name) = (view.clone(), part.clone(), part_name.clone());
            let bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
            let probe = bounds.clone();
            h_flex()
                .id("cp-add-property")
                .map(|d| crate::ui_script::mark(d, || "button:Add property".into()))
                .relative()
                .h(noshape_ui::md(24.))
                .px(noshape_ui::spaced(10.))
                .joined()
                .gap(noshape_ui::between(14.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_swatch())
                .rounded(px(noshape_ui::t().radius.control))
                .map(noshape_ui::input_box)
                .cursor_pointer()
                .text_size(noshape_ui::text_step(13.33))
                .text_color(pal.text)
                .tooltip(crate::ui::tooltip(format!("Configure a property of {part_name}")))
                .child("Add property")
                .child(crate::ui::menu_arrow("ui-caret-down", 8., pal.text))
                .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                .on_click(move |_: &ClickEvent, window, cx| {
                    let (view, part, name) = (view.clone(), part.clone(), name.clone());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                        for prop in cp::PROPERTIES {
                            let (v, part, name) = (view.clone(), part.clone(), name.clone());
                            m = m.item(crate::os_menu::OsMenuItem::new(prop).on_click(move |_, _, cx| {
                                v.update(cx, |this, cx| {
                                    let active = this.config_values.clone();
                                    this.edit_config("Add configured property", cx, |ps| cp::add_property(ps, &part, prop, &active, &name));
                                    this.config_dirty(cx);
                                })
                            }));
                        }
                        m
                    });
                    crate::os_menu::open_anchored(bounds.get().bottom_right(), Anchor::TopRight, menu, window, cx);
                })
        };
        // ⋯ (with a table): Copy table | Delete table for <part> (live 603).
        let more = table.is_some().then(|| {
            let (view, part, name) = (view.clone(), part.clone(), part_name.clone());
            div().id("cp-more").cursor_pointer().map(noshape_ui::quiet_icon).child(crate::assets::icon("more", 20., cx)).on_click(move |e: &ClickEvent, window, cx| {
                let (v1, v2, p1, p2, name) = (view.clone(), view.clone(), part.clone(), part.clone(), name.clone());
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                    let (v1, v2, p1, p2) = (v1.clone(), v2.clone(), p1.clone(), p2.clone());
                    m.item(crate::os_menu::OsMenuItem::new("Copy table").on_click(move |_, _, cx| {
                        let text = v1.read(cx).studio(cx).map(|ps| cp::copy_table(ps, &p1)).unwrap_or_default();
                        cx.write_to_clipboard(ClipboardItem::new_string(text));
                    }))
                    .item(crate::os_menu::OsMenuItem::new(format!("Delete table for {name}")).on_click(move |_, _, cx| {
                        v2.update(cx, |this, cx| {
                            this.edit_config("Delete configured properties table", cx, |ps| cp::delete_table(ps, &p2));
                            this.ui.cp_selected = None;
                            this.config_dirty(cx);
                        })
                    }))
                });
                crate::os_menu::open(e.position(), menu, window, cx);
            })
        });
        let header = h_flex()
            .h(noshape_ui::md(34.))
            .pl(noshape_ui::spaced(9.))
            .pr(noshape_ui::spaced(4.))
            .gap(noshape_ui::between(8.))
            .bg(crate::theme::p().table_header)
            .border_1()
            .border_color(noshape_ui::role::border_field())
            .map(noshape_ui::table_name)
            .child(h_flex().flex_1().min_w_0().gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).child(div().text_color(pal.text).child("Properties for")).child(part_menu))
            .child(add_menu)
            .children(more);
        // Live 535: excluded inputs are called out above the header.
        let excluded_note = studio.configuration.inputs.iter().any(|i| i.excluded).then(|| {
            h_flex()
                .mb(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(10.))
                .py(noshape_ui::spaced(10.))
                .gap(noshape_ui::between(6.))
                .rounded(px(noshape_ui::t().radius.control))
                .bg(pal.info_fill)
                .border_1()
                .border_color(pal.info_outline)
                .text_size(noshape_ui::text_step(14.))
                .text_color(pal.info_text)
                .map(noshape_ui::note_box)
                .child(crate::assets::icon("configuration-exclude-properties", 20., cx))
                .child(div().flex_1().child("Some configuration inputs are marked as not affecting configured properties. ").child(div().font_weight(noshape_ui::bold()).underline().child("Learn more")))
        });
        let Some(table) = table else {
            // Live 600: the empty state.
            const HINT: &str = "Set the properties here that differ between configurations. For one value in all of them, right-click the part and set it there.";
            let title = format!("{part_name} has no configured part properties.");
            return v_flex()
                .map(|d| noshape_ui::pane_flush(d, 5.))
                .children(excluded_note)
                .child(header)
                .child(
                    v_flex()
                        .relative()
                        .map(|d| crate::ui_script::mark_note(d, || format!("{title} {HINT}")))
                        .mt(noshape_ui::spaced(6.))
                        .px(noshape_ui::spaced(14.))
                        .py(noshape_ui::spaced(12.))
                        .gap(noshape_ui::between(4.))
                        .rounded(px(noshape_ui::t().radius.control))
                        .bg(pal.info_fill)
                        .border_1()
                        .border_color(pal.info_outline)
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(pal.info_text)
                        .map(noshape_ui::note_box)
                        .child(div().font_weight(noshape_ui::bold()).child(title))
                        .child(HINT),
                )
                .into_any_element();
        };
        // Columns: the non-excluded inputs, then the properties in their
        // fixed order; 140 px each, scrolling sideways (live 602, 637).
        let cfg = studio.configuration.clone();
        let inputs: Vec<ConfigInput> = cp::input_columns(&cfg).into_iter().cloned().collect();
        let props = table.columns();
        // The workspace mass unit (Workspace units › Mass).
        let mass_unit = match self.doc.read(cx).session.doc.settings.units.other_unit_name(2) {
            "Gram" => "g",
            "Pound" => "lb",
            "Ounce" => "oz",
            _ => "kg",
        };
        let cell = || div().w(noshape_ui::length::column()).h(noshape_ui::md(34.)).flex_none().flex().items_center().px(noshape_ui::field_side(5.)).border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.)).text_color(pal.text).overflow_hidden();
        let focus = self.ui.cp_focus.get_or_insert_with(|| cx.focus_handle()).clone();
        let space_part = part.clone();
        // A property cell or header: right-click › Delete column (live 605, 606).
        let delete_column = |el: Stateful<Div>, prop: &'static str| {
            let (view, part) = (view.clone(), part.clone());
            el.os_context_menu(move |m, _, _| {
                let (v, part) = (view.clone(), part.clone());
                m.item(crate::os_menu::OsMenuItem::new("Delete column").on_click(move |_, _, cx| {
                    v.update(cx, |this, cx| {
                        this.edit_config("Delete configured property", cx, |ps| cp::delete_column(ps, &part, prop));
                        this.config_dirty(cx);
                    })
                }))
            })
        };
        let mut head = h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top);
        for i in &inputs {
            head = head.child(cell().map(noshape_ui::column_title).bg(crate::theme::p().table_header).font_weight(noshape_ui::bold()).child(div().truncate().child(crate::ui::user_text(i.name.clone()))));
        }
        for prop in &props {
            let prop = *prop;
            let h = cell().id(SharedString::from(format!("cp-head-{prop}"))).map(|d| crate::ui_script::mark(d, move || format!("cp_header:{prop}"))).map(noshape_ui::column_title).gap(noshape_ui::between(3.)).bg(crate::theme::p().table_header).font_weight(noshape_ui::bold()).child(div().truncate().child(prop))
                // Live 637: "Mass ƒ", the value is otherwise computed.
                .when(prop == "Mass", |d| d.child(div().italic().font_weight(noshape_ui::regular()).child("ƒ")));
            head = head.child(delete_column(h, prop));
        }
        let mut rows: Vec<AnyElement> = Vec::new();
        self.ui.cp_grid = table
            .rows
            .iter()
            .enumerate()
            .map(|(ri, _)| {
                let ins = inputs.iter().map(|i| matches!(i.kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. }).then(|| format!("cp-in-{ri}-{}", i.id)));
                let ps = props.iter().map(|p| matches!(cp::cell_kind(p), cp::CellKind::Text | cp::CellKind::Mass).then(|| format!("cp-{ri}-{p}")));
                ins.chain(ps).collect()
            })
            .collect();
        for (ri, row) in table.rows.iter().enumerate() {
            let mut r = h_flex().border_l_1().border_color(grid);
            for i in &inputs {
                let value = cp::row_input_value(&cfg, row, &i.id);
                let iid = i.id.clone();
                let el: AnyElement = match &i.kind {
                    // List inputs are read-only, grey, the option name.
                    ConfigInputKind::List { options, .. } => cell().bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet())).child(options.iter().find(|o| o.id == value).map(|o| o.name.clone()).unwrap_or(value)).into_any_element(),
                    ConfigInputKind::Checkbox { .. } => self.cp_check_cell((ri, &iid), value == "true", cx),
                    _ => {
                        let (part2, iid2) = (part.clone(), iid.clone());
                        let st = self.cell_input(format!("cp-in-{ri}-{iid}"), value, window, cx, move |this, v, cx| {
                            let (part2, iid2) = (part2.clone(), iid2.clone());
                            this.edit_config("Edit configured properties", cx, |ps| cp::set_input_cell(ps, &part2, ri, &iid2, &v));
                            this.config_dirty(cx);
                        });
                        cell().px(noshape_ui::field_side(2.)).child(Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33))).into_any_element()
                    }
                };
                r = r.child(el);
            }
            for prop in &props {
                let prop = *prop;
                let value = row.values.get(prop).cloned().unwrap_or_default();
                let (part2, view2) = (part.clone(), view.clone());
                let set = move |v: String, cx: &mut App| {
                    let part2 = part2.clone();
                    view2.update(cx, |this, cx| {
                        this.edit_config("Edit configured properties", cx, |ps| cp::set_cell(ps, &part2, ri, prop, &v));
                        this.config_dirty(cx);
                    })
                };
                let el: Stateful<Div> = match cp::cell_kind(prop) {
                    cp::CellKind::Check => div().id(SharedString::from(format!("cp-cellwrap-{ri}-{prop}"))).child(self.cp_check_cell((ri, prop), value == "true", cx)),
                    cp::CellKind::Select(options) => {
                        // Unit of measure shows "Each", tessellation "Auto"
                        // until set (live 636).
                        let shown = if value.is_empty() { if prop == "Unit of measure" { "Each".to_string() } else { "Auto".to_string() } } else { value.clone() };
                        let current = options.iter().position(|o| *o == shown).unwrap_or(0);
                        let sel = crate::os_ui::select_field(SharedString::from(format!("cp-sel-{ri}-{prop}")), options.iter().map(|o| o.to_string()).collect(), current, move |k, _, cx| set(options[k].to_string(), cx)).h(noshape_ui::md(32.)).border_0().rounded_none();
                        cell().id(SharedString::from(format!("cp-cell-{ri}-{prop}"))).px_0().child(sel)
                    }
                    // Appearance / Material: "Default" / "- None -" until set;
                    // a click opens the Appearance or Material popup for the
                    // cell (live 634).
                    cp::CellKind::Appearance => {
                        let swatch = noshape_model::regen::cell_color(&value).map(noshape_scene::view_look::part_color).map(|c| {
                            let s = |x: f32| if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
                            div().size(noshape_ui::length::glyph_md()).flex_none().rounded(noshape_ui::corner(0.)).border_1().border_color(noshape_ui::rule(grid)).bg(gpui_kit::Rgba { r: s(c[0]), g: s(c[1]), b: s(c[2]), a: c[3] })
                        });
                        let part2 = part.clone();
                        cell()
                            .id(SharedString::from(format!("cp-cell-{ri}-{prop}")))
                            .gap(noshape_ui::between(6.))
                            .map(|d| noshape_ui::answering(d, false))
                            .cursor_pointer()
                            .children(swatch)
                            .child(div().min_w_0().truncate().child(if value.is_empty() { "Default".to_string() } else { value.clone() }))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.edit_appearance(super::appearance::EditTarget::ConfiguredCell(part2.clone(), ri), window, cx)))
                    }
                    cp::CellKind::Material => {
                        let part2 = part.clone();
                        cell()
                            .id(SharedString::from(format!("cp-cell-{ri}-{prop}")))
                            .map(|d| noshape_ui::answering(d, false))
                            .cursor_pointer()
                            .child(div().min_w_0().truncate().child(if value.is_empty() { "- None -".to_string() } else { value.clone() }))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.open_material_panel(vec![part2.clone()], window, cx);
                                if let Some(m) = &mut this.ui.material_panel {
                                    m.cp_cell = Some((part2.clone(), ri));
                                }
                            }))
                    }
                    kind => {
                        // Text cells; Mass reads a grey italic "Computed" while
                        // empty and a bare number takes the mass unit (live 637).
                        let mass = kind == cp::CellKind::Mass;
                        let part3 = part.clone();
                        // A mass Mass properties wrote reads as there, to three decimals (live hm1227: "0.554 lb").
                        let shown = if mass { cp::mass_cell_text(&value) } else { value.clone() };
                        let (left, whole) = (shown.clone(), value.clone());
                        let st = self.cell_input(format!("cp-{ri}-{prop}"), shown, window, cx, move |this, v, cx| {
                            let v = if v == left { whole.clone() } else { v };
                            let v = if mass && v.trim().parse::<f64>().is_ok() { format!("{} {mass_unit}", v.trim()) } else { v };
                            let part3 = part3.clone();
                            this.edit_config("Edit configured properties", cx, |ps| cp::set_cell(ps, &part3, ri, prop, &v));
                            this.config_dirty(cx);
                        });
                        let empty = st.read(cx).value().is_empty();
                        cell()
                            .id(SharedString::from(format!("cp-cell-{ri}-{prop}")))
                            .relative()
                            .px(noshape_ui::field_side(2.))
                            .child(Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33)))
                            .when(mass && empty, |d| d.child(div().absolute().left(noshape_ui::field_side(7.)).top_0().bottom_0().flex().items_center().italic().text_color(pal.text_faint).child("Computed")))
                    }
                };
                let el = crate::ui_script::mark(el, move || format!("config_cell:Configured properties|{}:{prop}", ri + 1));
                r = r.child(delete_column(el, prop));
            }
            rows.push(r.into_any_element());
        }
        v_flex()
            .map(|d| noshape_ui::pane_flush(d, 5.))
            .children(excluded_note)
            .child(header)
            .child(
                div()
                    .id("cp-table")
                    .track_focus(&focus)
                    // Tab moves right; a multi-line paste on a property cell
                    // fills the column downward, existing rows only (live
                    // 10-20 q). Both arrive as the cell input's actions.
                    .capture_action(cx.listener(|this, _: &gpui_kit::component::input::IndentInline, window, cx| {
                        let Some(key) = this.cp_focused_cell(window, cx) else { return };
                        if let Some(next) = this.cp_neighbour(&key, 0, 1) {
                            cx.stop_propagation();
                            // The cell commits on its Blur.
                            next.update(cx, |s, cx| s.focus(window, cx));
                        }
                    }))
                    .capture_action(cx.listener(|this, _: &gpui_kit::component::input::Paste, window, cx| {
                        let Some(key) = this.cp_focused_cell(window, cx).filter(|k| !k.starts_with("cp-in-")) else { return };
                        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
                        let lines: Vec<String> = text.lines().map(|l| l.split('\t').next().unwrap_or("").to_string()).collect();
                        if lines.len() < 2 {
                            return;
                        }
                        cx.stop_propagation();
                        this.cp_paste_column(&key, &lines, cx);
                        // The focused cell shows its line at once.
                        if let Some((st, last)) = this.panel_inputs.get_mut(&key) {
                            last.clone_from(&lines[0]);
                            let (st, v) = (st.clone(), lines[0].clone());
                            st.update(cx, |s, cx| s.set_value(v, window, cx));
                        }
                    }))
                    // Space toggles the selected checkbox cell.
                    .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                        let Some((row, key)) = this.ui.cp_selected.clone().filter(|_| e.keystroke.key == "space") else { return };
                        let Some(ps) = this.studio(cx) else { return };
                        let Some(r) = cp::table(ps, &space_part).and_then(|t| t.rows.get(row)) else { return };
                        let input = ps.configuration.inputs.iter().any(|i| i.id == key);
                        let on = if input { cp::row_input_value(&ps.configuration, r, &key) } else { r.values.get(&key).cloned().unwrap_or_default() } == "true";
                        let v = (!on).to_string();
                        let part = space_part.clone();
                        cx.stop_propagation();
                        this.edit_config("Edit configured properties", cx, |ps| if input { cp::set_input_cell(ps, &part, row, &key, &v) } else { cp::set_cell(ps, &part, row, &key, &v) });
                        this.config_dirty(cx);
                    }))
                    .overflow_x_scroll()
                    .child(v_flex().child(head).children(rows)),
            )
            .into_any_element()
    }

    /// The Configured properties cell `dr` rows down and `dc` columns right
    /// of cell `key`, if it is an input cell.
    fn cp_neighbour(&self, key: &str, dr: usize, dc: usize) -> Option<Entity<InputState>> {
        let (r, c) = self.ui.cp_grid.iter().enumerate().find_map(|(r, row)| row.iter().position(|k| k.as_deref() == Some(key)).map(|c| (r, c)))?;
        let next = if dc > 0 { self.ui.cp_grid.get(r)?.iter().skip(c + dc).flatten().next()? } else { self.ui.cp_grid.get(r + dr)?.get(c)?.as_ref()? };
        self.panel_inputs.get(next).map(|(st, _)| st.clone())
    }

    /// The Configured properties input cell that has the keyboard.
    fn cp_focused_cell(&self, window: &Window, cx: &App) -> Option<String> {
        self.ui.cp_grid.iter().flatten().flatten().find(|k| self.panel_inputs.get(*k).is_some_and(|(st, _)| st.read(cx).focus_handle(cx).is_focused(window))).cloned()
    }

    /// Paste `lines` down a property column from cell `key` (`cp-<row>-<prop>`).
    fn cp_paste_column(&mut self, key: &str, lines: &[String], cx: &mut Context<Self>) {
        use noshape_model::configured_properties as cp;
        let Some(rest) = key.strip_prefix("cp-") else { return };
        let Some((row, prop)) = rest.split_once('-') else { return };
        let Ok(row) = row.parse::<usize>() else { return };
        let Some(part) = self.ui.cp_part.clone().or_else(|| self.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.id.clone())) else { return };
        let (prop, mut lines) = (prop.to_string(), lines.to_vec());
        if prop == "Mass" {
            let unit = self.doc.read(cx).session.doc.settings.units.mass().0;
            lines.iter_mut().filter(|v| v.trim().parse::<f64>().is_ok()).for_each(|v| *v = format!("{} {unit}", v.trim()));
        }
        self.edit_config("Paste configured properties", cx, |ps| {
            let n = cp::table(ps, &part).map(|t| t.rows.len()).unwrap_or(0);
            for (i, v) in lines.iter().enumerate().take(n.saturating_sub(row)) {
                cp::set_cell(ps, &part, row + i, &prop, v);
            }
        });
        self.config_dirty(cx);
    }

    /// A checkbox cell of the Configured properties table at (row, input id
    /// or property): a click selects it (blue outline) and Space toggles it
    /// (live 10-20 q; the table handles the key).
    fn cp_check_cell(&self, at: (usize, &str), on: bool, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let (row, key) = at;
        let is_sel = self.ui.cp_selected.as_ref().is_some_and(|(r, k)| *r == row && k == key);
        let Some(focus) = self.ui.cp_focus.clone() else { return div().into_any_element() };
        let key2 = key.to_string();
        div()
            .id(SharedString::from(format!("cp-check-{row}-{key}")))
            .w(noshape_ui::length::column())
            .h(noshape_ui::md(34.))
            .flex_none()
            .flex()
            .items_center()
            .px(noshape_ui::field_side(5.))
            .border_r_1()
            .border_b_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .when(is_sel, |d| noshape_ui::cell_frame(d, |d| d.border(noshape_ui::strong_line()).border_color(pal.accent)))
            .child(
                div()
                    .size(noshape_ui::glyph_step(13.))
                    .rounded(noshape_ui::corner(2.))
                    .border_1()
                    .border_color(noshape_ui::role::text_quiet())
                    .bg(noshape_ui::role::surface_panel())
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(on, |d| d.child(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Check).with_size(noshape_ui::glyph_step(10.)).text_color(noshape_ui::check_ink(pal.text))))
                    .map(|d| noshape_ui::check_frame(d, on)),
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.ui.cp_selected = Some((row, key2.clone()));
                window.focus(&focus, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    /// The "Configurations" box at the top of the feature list of a
    /// configured Part Studio (live part-studio/182, 183): a bold title, a
    /// [▦][▾] split button (show the Configurations panel | add an input),
    /// then one row per input: its name and the current value.
    pub(super) fn render_config_box(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pal = p();
        let cfg = self.studio(cx)?.configuration.clone();
        if cfg.inputs.is_empty() {
            return None;
        }
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let split = h_flex()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(border)
            .map(noshape_ui::pane_split)
            .child(
                // Live (dom/panel-configuration-left-box): 35 x 28 and 20 x 28
                // halves in a 1 px `#aaa` box, white even while the panel is open.
                div()
                    .id("cfgbox-panel")
                    .w(noshape_ui::text_width(35.))
                    .h(noshape_ui::md(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_half(d, true, pal.panel_hover))
                    // Live (dom/panel-configuration-left-box): "Modify
                    // visibility conditions", the dialog for every input.
                    .child(crate::assets::icon("configuration-visibiliity", 20., cx))
                    .tooltip(crate::ui::tooltip("Modify visibility conditions"))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_visibility_conditions(None, window, cx))),
            )
            .child(
                div()
                    .id("cfgbox-more")
                    .w(noshape_ui::length::slot_sm())
                    .h(noshape_ui::md(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_l_1()
                    .border_color(border)
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_half(d, false, pal.panel_hover))
                    .child(crate::ui::menu_arrow("ui-dropdown-arrow", 10., noshape_ui::role::text_secondary()))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let v = view.clone();
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                            for (label, icon, kind) in [("List", "cfg-filter-list", "List"), ("Checkbox", "cfg-filter-checkbox", "Checkbox"), ("Configuration variable", "cfg-filter-variable", "Variable")] {
                                let v = v.clone();
                                m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name(icon).on_click(move |_, w, cx| v.update(cx, |this, cx| match kind {
                            "Variable" => this.open_variable_input(None, w, cx),
                            "Checkbox" => this.open_checkbox_input(w, cx),
                            _ => this.add_config_input(kind, cx),
                        })));
                            }
                            // Help config-paste-inputs: Paste inputs once something was copied.
                            if !crate::config_visibility::copied_inputs().is_empty() {
                                let v = v.clone();
                                m = m.item(crate::os_menu::OsMenuItem::new("Paste inputs").icon_name("paste").on_click(move |_, _, cx| v.update(cx, |this, cx| this.paste_config_inputs(cx))));
                            }
                            m
                        });
                        crate::os_menu::open(e.position(), menu, window, cx);
                    }),
            );
        // New: the rows, the fields and the split button end where the filter box under them does, the names start on
        // the line of "Features", and the scrollbar stands in the panel's room.
        let new = noshape_ui::floating();
        let end = px(if new { 0. } else { 5. });
        let name_side = if new { noshape_ui::text_inset() } else { noshape_ui::room(5.) };
        let title = h_flex()
            .flex_none()
            .pl(name_side)
            .pr(end)
            .pt(noshape_ui::nudge(6.))
            .pb(px(noshape_ui::row_gap(0.)))
            .h(px(cfg_box_title_h()))
            .justify_between()
            .child(div().debug_selector(|| "cfgbox-title".into()).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Configurations"))
            .child(div().debug_selector(|| "cfgbox-split".into()).child(split));
        // Live cfglabel-1120: the inputs are a pane under the title, rows 2 px in and 5 px short of the pane's right
        // edge, Chrome's scrollbar there once they overflow (rows x 42..220, the panel at x 40..245).
        let overflow = self.ui.cfg_box_overflow.get();
        let bar_w = gpui_kit::component::menu::NATIVE_SCROLLBAR_WIDTH;
        let bar_room = px(if new { noshape_ui::t().space.sm } else { 0. });
        let mut col = v_flex().pl(noshape_ui::nudge(2.)).pr(if new { bar_room } else { end + px(if overflow { bar_w } else { 0. }) });
        // Visibility conditions: hidden inputs and options don't show.
        let (shown, effective) = cfg.visibility(&self.config_values);
        for (input, vis) in cfg.inputs.iter().zip(&shown) {
            if !vis.visible {
                continue;
            }
            let current = effective.0.get(&input.id).cloned().unwrap_or_default();
            let control: AnyElement = match &input.kind {
                ConfigInputKind::List { options, .. } => {
                    let items = options.iter().filter(|o| vis.options.contains(&o.id)).map(|o| (SharedString::from(o.id.clone()), SharedString::from(o.name.clone()))).collect();
                    let sel = match self.ui.cfg_selects.get(&input.id) {
                        Some((s, _)) => s.clone(),
                        None => {
                            let s = cx.new(|_| crate::os_select::OsSelect::new(SharedString::from(format!("cfgsel-{}", input.id))));
                            // Onshape's focusser: a pick leaves the keyboard on the list (live config-list-three-rows-pick).
                            s.update(cx, |s, cx| {
                                s.focus_handle(cx);
                            });
                            let iid = input.id.clone();
                            let sub = cx.subscribe(&s, move |this, _, ev: &crate::os_select::OsSelectEvent, cx| {
                                let crate::os_select::OsSelectEvent::Picked(id) = ev;
                                this.switch_config(&iid, id.to_string(), cx);
                            });
                            self.ui.cfg_selects.insert(input.id.clone(), (s.clone(), sub));
                            s
                        }
                    };
                    sel.update(cx, |s, _| s.set_items(items, current.clone()));
                    sel.into_any_element()
                }
                ConfigInputKind::Checkbox { .. } => {
                    let on = current == "true";
                    let iid = input.id.clone();
                    let name = input.name.clone();
                    let id = SharedString::from(format!("cfgbox-cb-{}", input.id));
                    let click = cx.listener(move |this, _: &ClickEvent, window, cx| this.set_config_value(&iid, (!on).to_string(), window, cx));
                    if noshape_ui::switches() {
                        let label = div().debug_selector(|| format!("cfgbox-label-{}", input.id)).text_size(noshape_ui::text_step(12.)).text_color(pal.text_muted).child(crate::ui::user_text(name.clone()));
                        let row = crate::ui::os_checkbox_focused(id.clone(), h_flex().gap(px(noshape_ui::t().space.xs)).child(label.min_w_0()).children(input.excluded.then(|| excluded_mark(input, cx))), on, false);
                        let row = row.debug_selector(move || id.to_string()).on_click(click);
                        col = col.child(h_flex().min_h(px(noshape_ui::setting_row(26.))).child(crate::ui_script::mark(row, || format!("config_param:{name}"))));
                        continue;
                    }
                    let b = crate::ui::os_checkbox(id, "", on).on_click(click);
                    // The runner's config_param: the box itself (README config_param).
                    crate::ui_script::mark(div().when(noshape_ui::switches(), |d| d.flex()).child(b), || format!("config_param:{name}")).into_any_element()
                }
                // Variables and texts are typed in the box, a variable's value right-aligned; one out of range or not a
                // value turns pink with a red underline, no message (live errors-1118).
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => match self.panel_inputs.get(&format!("cfgbox-val-{}", input.id)) {
                    Some((st, _)) => {
                        let (text, units) = (st.read(cx).value(), self.doc.read(cx).session.doc.settings.units);
                        let bad = noshape_ops::config::value_refused(input, &text, &units);
                        let tip = noshape_ops::config::value_tip(input, &text, &units);
                        let right = matches!(input.kind, ConfigInputKind::Variable { .. });
                        let label = input.name.clone();
                        div()
                            .id(SharedString::from(format!("cfgbox-val-{}", input.id)))
                            .tooltip(crate::ui::tooltip(tip))
                            .map(|d| crate::ui_script::mark(d, || format!("field:{label}")))
                            .child(crate::ui::config_value_field(st, bad, right))
                            .into_any_element()
                    }
                    None => div().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(current).into_any_element(),
                },
            };
            // Live cfglabel-1120: no label column: the label is its text + 5 px each side, cut with an ellipsis (no
            // wrap, no tooltip) when the field needs the room; the field takes the rest, a Variable's at least 100 px.
            let name = div().debug_selector(|| format!("cfgbox-label-{}", input.id)).text_size(noshape_ui::text_step(12.)).text_color(pal.text_muted).child(crate::ui::user_text(input.name.clone()));
            let field = div()
                .debug_selector(|| format!("cfgbox-field-{}", input.id))
                .when(!matches!(input.kind, ConfigInputKind::Checkbox { .. }), |d| crate::ui_script::mark(d, || format!("config_param:{}", input.name)))
                .child(control);
            let mark = input.excluded.then(|| excluded_mark(input, cx).into_any_element());
            if new {
                // The fields end in one line, so the icon stands after the name.
                col = col.child(noshape_ui::config_box_row(name, mark, field));
                continue;
            }
            let field_min = if matches!(input.kind, ConfigInputKind::Variable { .. }) { 100. } else { 0. };
            // Live part-studio/535: the excluded icon follows the value.
            col = col.child(h_flex().min_h(px(noshape_ui::setting_row(26.))).child(name.min_w_0().px(name_side).truncate()).child(field.flex_1().min_w(px(field_min))).children(mark));
        }
        // Live (dom/cursor-rows.json): the line under the block is a
        // `row-resize` splitter (≈8 px). Its least is the bare title row; it
        // can grow past the inputs (blank space). Double-click does nothing.
        // Until dragged it stands as tall as with one input: more inputs scroll in it (live errors-1118: Len and a
        // List "Size", the Size row cut off).
        let visible = shown.iter().filter(|v| v.visible).count();
        let height = self.ui.cfg_box_h.or_else(|| (visible > 1).then(cfg_box_one_input_h));
        // Live (183): 19 px under the last input to the line; a row, so a pane it fits doesn't scroll for it.
        col = col.child(div().flex_none().h(px(noshape_ui::row_gap(18.))));
        let (scroll, flag, entity) = (self.ui.cfg_box_scroll.clone(), self.ui.cfg_box_overflow.clone(), cx.entity_id());
        let pane = match height {
            Some(h) => div()
                .relative()
                .mr(-bar_room)
                .h(px((h - cfg_box_title_h() - 1.).max(0.)))
                .child(col.id("cfg-box-inputs").size_full().overflow_y_scroll().track_scroll(&self.ui.cfg_box_scroll))
                .map(|d| if new { d.vertical_scrollbar(&self.ui.cfg_box_scroll) } else { d.when(overflow, |d| d.child(gpui_kit::component::menu::native_scrollbar(&self.ui.cfg_box_scroll, cx))) })
                .on_drag_move(cx.listener(|this, e: &DragMoveEvent<gpui_kit::component::menu::NativeThumbDrag>, window, cx| {
                    gpui_kit::component::menu::native_scrollbar_drag(&this.ui.cfg_box_scroll, e.event.position.y);
                    window.refresh();
                    cx.notify();
                }))
                .child(
                    // Known once laid out: drawn again with (or without) the scrollbar.
                    canvas(
                        move |_, _, cx| {
                            let o = scroll.max_offset().y > noshape_ui::hairline() / 2.;
                            if o != flag.get() {
                                flag.set(o);
                                cx.notify(entity);
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
                .into_any_element(),
            None => {
                self.ui.cfg_box_overflow.set(false);
                col.mr(-bar_room).into_any_element()
            }
        };
        Some(
            v_flex()
                .id("cfg-box")
                .debug_selector(|| "cfg-box".into())
                .relative()
                .flex_none()
                // Live cfglabel-1120 (qa psui5): title and rows end 5 px further in than the panel's other boxes (the
                // split button 10 px from the border, rows to x 220 in a 205 px panel); the line runs full width.
                .pr(noshape_ui::nudge(5.))
                .mb(px(noshape_ui::row_gap(0.)))
                .border_b_1()
                .border_color(pal.border)
                .child(title)
                .child(pane)
                .child(
                    div()
                        .id("cfg-box-splitter")
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(noshape_ui::spaced(-4.))
                        .h(BOX_GRIP)
                        .cursor(CursorStyle::ResizeRow)
                        .on_drag(CfgBoxDrag, |_, _, _, cx| cx.new(|_| CfgBoxDrag)),
                )
                .on_drag_move(cx.listener(|this, e: &DragMoveEvent<CfgBoxDrag>, window, cx| {
                    let max = (f32::from(window.viewport_size().height - e.bounds.top()) - 100.).max(cfg_box_title_h() + 1.);
                    let h = f32::from(e.event.position.y - e.bounds.top()).round().clamp(cfg_box_title_h() + 1., max);
                    if this.ui.cfg_box_h != Some(h) {
                        this.ui.cfg_box_h = Some(h);
                        cx.notify();
                    }
                }))
                .into_any_element(),
        )
    }

    /// An empty panel's illustration and help text with its "Learn more"
    /// link (live part-studio/77).
    /// `art`: the illustration, its size and the gap from it to the text
    /// (the illustrations' margins differ).
    fn panel_empty_state(&self, art: (&'static str, f32, f32), words: &'static str, link: (&'static str, &'static str), cx: &mut Context<Self>) -> Div {
        let (illustration, size, gap) = art;
        v_flex().items_center().child(crate::ui::empty_art(illustration, crate::assets::icon(illustration, size, cx))).child(crate::ui::empty_words(gap, (13.33, 20.8), words, link.0, link.1))
    }

    /// Custom tables (live part-studio/77): "Add custom tables" and the
    /// empty-state help.
    fn render_custom_tables(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // With tables: the selector, sections and grids (custom_tables.rs).
        if let Some(panel) = self.custom_tables_panel(cx) {
            return panel;
        }
        v_flex()
            .items_center()
            .pt(noshape_ui::spaced(4.))
            .child(self.add_custom_tables_button(cx))
            // Live (part-studio/77): the illustration's ink from y 252.
            .child(div().w_full().mt(px(noshape_ui::empty_top(98.))).child(self.panel_empty_state(
                ("custom-tables-illustration", 160., 15.),
                "Custom tables show information from this Part Studio, worked out in FeatureScript. A table you add here is there in all your documents.",
                ("Learn more about custom tables.", "Custom tables"),
                cx,
            )))
            .into_any_element()
    }

    /// Hole table (live L59, part-studio/2181): read-only, one section per
    /// part ("▾ Part 1 ⋯"), Tag | Size | Drill angle | Qty, a row per
    /// distinct hole (tags A, B, …), the callout on several lines.
    fn render_hole_table(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let units = self.doc.read(cx).session.doc.settings.units;
        let tables = self.context.as_ref().map(|c| noshape_model::interaction::hole_table(c, &units)).unwrap_or_default();
        v_flex().children(tables.iter().enumerate().map(|(i, t)| self.table_section(1000 + i, t, cx)).collect::<Vec<_>>()).into_any_element()
    }

    /// Inspection table (live part-studio/77): "Model  No models.", the
    /// inspection tool row and the empty-state help.
    fn render_inspection(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let letters = self.studio(cx).map(|s| noshape_model::annotations::datum_letters(&s.annotations)).unwrap_or_default();
        // Toleranced parameters, the open dialog's included (live 596, 598:
        // the panel fills while the feature dialog is still open).
        // The studio as shown: the draft in place, later features rolled back
        // (live 10-21 b: their Nominal reads 0.000 on pink).
        let chars = self
            .effective_studio(cx)
            .map(|(s, upto)| {
                let upto = upto.unwrap_or_else(|| s.rollback_index());
                noshape_model::annotations::characteristics(&s, None, upto)
            })
            .unwrap_or_default();
        let standard = self.studio(cx).is_some_and(|s| s.default_tolerances.is_some());
        if !letters.is_empty() || !chars.is_empty() || standard {
            return self.render_inspection_filled(letters, chars, cx);
        }
        v_flex()
            .child(
                h_flex()
                    .mt(noshape_ui::spaced(3.))
                    .h(noshape_ui::md(30.))
                    .px(noshape_ui::spaced(6.))
                    .when(noshape_ui::floating(), |d| d.px_0())
                    .gap(noshape_ui::between(8.))
                    .text_size(noshape_ui::text_step(13.33))
                    .child(div().debug_selector(|| "insp-model".into()).ml(noshape_ui::text_inset()).text_color(pal.text).child("Model"))
                    .child(div().flex_1().text_color(pal.text).child("No models."))
                    // Live (592): ⋯ opens an (empty) dropdown and looks pressed.
                    .child(
                        div()
                            .id("insp-more")
                            .debug_selector(|| "insp-more".into())
                            .relative()
                            .w(noshape_ui::text_width(43.))
                            .h(noshape_ui::item_height(30.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .when(self.ui.inspection_more && !noshape_ui::floating(), |d| d.bg(noshape_ui::role::surface_panel()).border_1().border_color(pal.border_strong))
                            .map(|d| if noshape_ui::floating() { noshape_ui::quiet_icon(d).when(self.ui.inspection_more, |d| d.bg(noshape_ui::role::surface_well())) } else { noshape_ui::pane_switch(d, self.ui.inspection_more) })
                            .child(crate::assets::icon("more", 20., cx))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.ui.inspection_more = !this.ui.inspection_more;
                                cx.notify();
                            }))
                            .when(self.ui.inspection_more, |d| {
                                d.child(
                                    deferred(anchored().child(
                                        div()
                                            .id("insp-more-menu")
                                            .occlude()
                                            .mt(noshape_ui::spaced(30.))
                                            .w(noshape_ui::text_width(160.))
                                            .h(noshape_ui::spaced(8.))
                                            .bg(noshape_ui::role::surface_panel())
                                            .border_1()
                                            .border_color(pal.menu_outline)
                                            .shadow(noshape_ui::menu_shadow())
                                            .map(noshape_ui::page_menu)
                                            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                this.ui.inspection_more = false;
                                                cx.notify();
                                            })),
                                    ))
                                    .with_priority(3),
                                )
                            }),
                    ),
            )
            .child(div().mt(noshape_ui::spaced(9.)).child(self.render_inspection_tools(cx)))
            // Live (part-studio/77): the illustration's ink 304–453 (170 × 149).
            .child(div().mt(px(noshape_ui::empty_top(93.))).child(self.panel_empty_state(
                ("inspection-illustration", 172., 9.),
                "Shows the tolerances, dimensions and annotations of a part. Add them in sketches and features, or with the tools above.",
                ("Learn more about Inspection data.", "Inspection data"),
                cx,
            )))
            .into_any_element()
    }

    /// Model definitions with annotations (live psb/r-912–913): "Model
    /// Part 1 ▾", the default tolerances field and ⋯; the tools; "⌄ Datums
    /// (n/n)" with one cell per letter; "⌄ Characteristics (0/0)" with its
    /// table header.
    fn render_inspection_filled(&mut self, letters: Vec<String>, chars: Vec<noshape_model::annotations::Characteristic>, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let solid = self.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid);
        let part = solid.map(|b| b.name.clone()).unwrap_or_default();
        let part_id = solid.map(|b| b.id.clone());
        let section = |title: &'static str, shown: usize, count: usize| {
            h_flex()
                .h(noshape_ui::md(34.))
                .px(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(4.))
                .bg(crate::theme::p().table_header)
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .map(noshape_ui::table_name)
                .child(crate::ui::glyph("ui-chevron-down", 10., pal.text))
                .child(div().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(pal.text).child(title))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_hint()).child(format!("({shown}/{count})")))
        };
        let section_plain = |title: &'static str| {
            h_flex()
                .h(noshape_ui::md(34.))
                .px(noshape_ui::spaced(6.))
                .gap(noshape_ui::between(4.))
                .bg(crate::theme::p().table_header)
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .map(noshape_ui::table_name)
                .child(crate::ui::glyph("ui-chevron-down", 10., pal.text))
                .child(noshape_ui::name_beside(div(), noshape_ui::between(4.)).text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(pal.text).child(title))
        };
        let cell = |t: String, bold: bool| div().w(noshape_ui::length::column()).h(noshape_ui::md(34.)).flex_none().flex().items_center().justify_center().border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.)).text_color(pal.text).when(bold, |d| d.font_weight(noshape_ui::bold()).bg(crate::theme::p().table_header)).child(t);
        let n = letters.len();
        let units = self.doc.read(cx).session.doc.settings.units;
        // Types ▾ (live 599-click-types): nothing ticked shows every row;
        // Hide default tolerances hides the type-Default rows (10-21 c).
        let shown: Vec<&noshape_model::annotations::Characteristic> = chars.iter().filter(|c| self.ui.insp.shows(c)).collect();
        let standard = self.applied_tolerances(cx);
        let own_rules = self.own_tolerance_studio(cx).and_then(|tab| self.edit_tolerances_button(tab, cx));
        let defaults = self.render_default_tolerances_section(cx);
        v_flex()
            .map(|d| noshape_ui::pane_flush(d, 5.))
            .child(
                h_flex()
                    .h(noshape_ui::item_height(36.))
                    .px(noshape_ui::spaced(12.))
                    .when(noshape_ui::floating(), |d| d.px_0())
                    .gap(noshape_ui::between(12.))
                    .text_size(noshape_ui::text_step(13.33))
                    .child(div().debug_selector(|| "insp-model".into()).ml(noshape_ui::text_inset()).text_color(pal.text).child("Model"))
                    .child(h_flex().w(noshape_ui::text_width(170.)).h(noshape_ui::md(26.)).px(noshape_ui::spaced(4.)).justify_between().border_b_1().border_color(grid).map(noshape_ui::choice_box).child(div().text_color(pal.text).child(part)).child(crate::ui::menu_arrow("ui-caret-down", 8., noshape_ui::role::text_secondary())))
                    .child(self.render_insp_model_tools(part_id, cx))
                    .child(div().flex_1())
                    .child(div().id("insp-more").map(noshape_ui::quiet_icon).child(crate::assets::icon("more", 20., cx))),
            )
            .child(self.render_inspection_tools(cx))
            .child(section("Datums", n, n))
            .children((n > 0).then(|| h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).children(letters.into_iter().map(|l| cell(l, true)))))
            .child(div().h(noshape_ui::spaced(8.)))
            .child(section("Characteristics", shown.len(), chars.len()).when(noshape_ui::floating(), |d| d.mb(px(noshape_ui::t().space.xs))).child(self.render_characteristics_tools(cx)))
            // Hovering a cell darkens its row's Type cell and its column's
            // header (live psb/tl-99a).
            .child(h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).children(["Type", "Nominal value", "Tolerance", "Upper limit", "Lower limit"].into_iter().enumerate().map(|(col, h)| {
                let hot = self.ui.insp.hover_cell.is_some_and(|(_, c)| c == col);
                cell(h.to_string(), true).when(hot, |d| d.bg(noshape_ui::pointed(noshape_ui::role::part_studio_inspected())))
            })))
            // Live 598 / 10-21 b: "Distance | 20.000 | ±0.000 | 20.000 |
            // 20.000", the type bold, numbers without their unit.
            .children(shown.iter().enumerate().map(|(row, c)| {
                let factor = units.si_factor(c.dim);
                let decimals = usize::from(if c.dim == noshape_units::Dim::ANGLE { units.angle_precision } else { units.length_precision });
                let [nominal, tol, upper, lower] = c.cells(factor, decimals, standard.as_ref());
                let feature = c.feature;
                let (hover, focus) = (self.ui.insp.hover_cell, self.ui.insp.focus_cell);
                let rolled_back = c.rolled_back;
                h_flex().border_l_1().border_color(grid).children([c.kind.to_string(), nominal, tol, upper, lower].into_iter().enumerate().map(|(col, text)| {
                    cell(text, false)
                        .id(SharedString::from(format!("insp-cell-{row}-{col}")))
                        .when(col == 0, |d| d.font_weight(noshape_ui::bold()).when(hover.is_some_and(|(r, _)| r == row), |d| d.bg(noshape_ui::pointed(noshape_ui::role::part_studio_inspected()))))
                        .when(col == 1 && rolled_back, |d| d.bg(noshape_ui::role::danger_soft()))
                        // Click: a 2 px blue focus border, nothing selected.
                        .when(focus == Some((row, col)), |d| noshape_ui::cell_frame(d, |d| d.border(noshape_ui::strong_line()).border_color(pal.accent)))
                        .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                            let cellid = (*h).then_some((row, col));
                            if *h || this.ui.insp.hover_cell == Some((row, col)) {
                                this.ui.insp.hover_cell = cellid;
                                // The feature's geometry pre-highlights and its
                                // list row lights up.
                                this.ui.insp.hover_feature = h.then_some(feature);
                                this.refresh_scene(false, cx);
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.insp.focus_cell = Some((row, col));
                            cx.notify();
                        }))
                }))
            }))
            .when_some(defaults, |d, body| d.child(div().h(noshape_ui::spaced(8.))).child(section_plain("Default tolerances").children(own_rules)).child(body))
            .into_any_element()
    }

    /// The Inspection tools (live 591, 593): Datum, Dimension ▾ (Dimension,
    /// Fillet / Minimum / Maximum dimension), Geometric tolerance, Weld
    /// symbol | Set coincident, Set parallel, Set text alignment. A tool
    /// stays pressed (a pick mode) until clicked again or Esc.
    fn render_inspection_tools(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let pressed = self.ui.inspection_tool;
        let tool = |id: &'static str, icon: &'static str, tip: &'static str, cx: &mut Context<Self>| {
            div()
                .id(id)
                // The ui-parity driver's `{"button": tooltip}`.
                .map(|d| crate::ui_script::mark(d, move || format!("button:{tip}")))
                .size(noshape_ui::md(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .cursor_pointer()
                .when(pressed == Some(id), |d| d.bg(pal.accent_soft))
                .hover(|d| d.bg(pal.row_hover))
                .child(crate::assets::icon(icon, 20., cx))
                .tooltip(crate::ui::tooltip(tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    // Datum opens its dialog (live psb/r-910).
                    if id == "insp-datum" {
                        if this.ui.datum_edit.is_some() { this.close_datum_tool(cx) } else { this.open_datum_tool(window, cx) }
                        return;
                    }
                    if this.ui.datum_edit.is_some() {
                        this.close_datum_tool(cx);
                    }
                    this.ui.inspection_tool = if this.ui.inspection_tool == Some(id) { None } else { Some(id) };
                    cx.notify();
                }))
        };
        let v = cx.entity();
        let dim_caret = div()
            .id("insp-dim-more")
            .h(noshape_ui::md(30.))
            .flex()
            .items_center()
            .justify_center()
            .map(|d| noshape_ui::quiet_arrow(d, 14.))
            .cursor_pointer()
            .child(crate::ui::glyph("ui-chevron-down", 10., pal.text))
            .on_click(move |e: &ClickEvent, window, cx| {
                let v = v.clone();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    for label in ["Dimension", "Fillet dimension", "Minimum dimension", "Maximum dimension"] {
                        let v = v.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name("dimension").on_click(move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                this.ui.inspection_tool = Some("insp-dimension");
                                cx.notify();
                            })
                        }));
                    }
                    m
                });
                crate::os_menu::open(e.position(), menu, window, cx);
            });
        // Live (part-studio/77, at 1×): a 46 px #f5f5f5 band across the panel
        // (from x 1206 to the panel's right edge), the 30 px tools 11 px from
        // its top, a 1 px #d7d7d7 line one pixel above its bottom.
        h_flex()
            .relative()
            .ml(noshape_ui::spaced(-7.))
            .mr(noshape_ui::spaced(-6.))
            .h(noshape_ui::xl(46.))
            .map(|d| if noshape_ui::floating() { d.items_center() } else { d.pt(noshape_ui::spaced(11.)).items_start() })
            // The scrolling panel body clips the band at x 1207 (live 1206);
            // the first tool still starts at live's x (ink 1217).
            .pl(noshape_ui::spaced(5.))
            .pr(noshape_ui::spaced(6.))
            .bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet()))
            .child(div().absolute().left(noshape_ui::card_side_room(0.)).right(noshape_ui::card_side_room(0.)).bottom(if noshape_ui::floating() { -noshape_ui::hairline() } else { noshape_ui::hairline() }).h(noshape_ui::hairline()).bg(noshape_ui::rule(noshape_ui::role::border_subtle())))
            // Esc ends the tool (the studio's Cancel action).
            // Live (dom/psb-r-inspection-1.json): the tools' centers sit 33,
            // 84, 120, 158, 194 and 230 px right of Datum's.
            .child(tool("insp-datum", "datum", "Datum", cx))
            .child(h_flex().ml(noshape_ui::spaced(3.)).child(tool("insp-dimension", "dimension", "Dimension", cx)).child(dim_caret))
            .child(div().ml(noshape_ui::spaced(7.)).child(tool("insp-gtol", "insp-gtol", "Geometric tolerance", cx)))
            .child(div().ml(noshape_ui::spaced(6.)).child(tool("insp-weld", "insp-weld", "Weld symbol", cx)))
            .child(div().w(noshape_ui::hairline()).h(noshape_ui::xs(20.)).mt(noshape_ui::inset(5.)).ml(noshape_ui::spaced(3.)).bg(pal.border))
            .child(div().ml(noshape_ui::spaced(4.)).child(tool("insp-coincident", "coincident", "Set coincident", cx)))
            .child(div().ml(noshape_ui::spaced(6.)).child(tool("insp-parallel", "parallel", "Set parallel", cx)))
            .child(div().ml(noshape_ui::spaced(6.)).child(tool("insp-align", "insp-text-align", "Set text alignment", cx)))
            .into_any_element()
    }

    /// Bottom bar of the configured panel: "[▦ Add configuration input][▲]".
    fn render_add_config_input(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let main = div()
            .id("cfg-add-input")
            .min_w_0()
            .h(noshape_ui::md(28.))
            .px(noshape_ui::spaced(10.))
            .flex()
            .items_center()
            .gap(px(noshape_ui::icon_gap(6.)))
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, true, pal.panel_hover))
            .child(div().flex_none().child(crate::assets::icon("cfg-filter-list", 20., cx)))
            .child(noshape_ui::cut_label("Add configuration input").text_size(noshape_ui::text_step(14.)).text_color(pal.text))
            // Live (dom panel-configurations-full): the button's tooltip.
            .tooltip(crate::ui::tooltip("Add configuration input to create multiple variants of this Part Studio"))
            .map(|d| crate::ui_script::mark(d, || "button:Add configuration input to create multiple variants of this Part Studio".into()))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.add_config_input("List", cx)));
        let caret = div()
            .id("cfg-add-input-more")
            .flex_none()
            .map(|d| crate::ui_script::mark(d, || "caret:Add configuration input".into()))
            .w(noshape_ui::text_width(22.))
            .h(noshape_ui::md(28.))
            .flex()
            .items_center()
            .justify_center()
            .border_l_1()
            .border_color(border)
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, false, pal.panel_hover))
            .child(crate::ui::glyph("ui-caret-up", 10., pal.text))
            .on_click(move |e: &ClickEvent, window, cx| {
                let v = view.clone();
                // The ▾ holds the keyboard while its menu is open, an item gives it to the page (live
                // config-panel-paste-inputs: "other", then none).
                let (held, after) = (v.read(cx).panel_row_focus.clone(), v.read(cx).focus.clone());
                window.focus(&held, cx);
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    m = m.focus_after_action(after.clone());
                    for (label, icon, kind) in [("List", "cfg-filter-list", "List"), ("Checkbox", "cfg-filter-checkbox", "Checkbox"), ("Configuration variable", "cfg-filter-variable", "Variable")] {
                        let v = v.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name(icon).on_click(move |_, w, cx| v.update(cx, |this, cx| match kind {
                            "Variable" => this.open_variable_input(None, w, cx),
                            "Checkbox" => this.open_checkbox_input(w, cx),
                            _ => this.add_config_input(kind, cx),
                        })));
                    }
                    // Help config-paste-inputs: Paste inputs once something was copied.
                    if !crate::config_visibility::copied_inputs().is_empty() {
                        let v = v.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new("Paste inputs").icon_name("paste").on_click(move |_, _, cx| v.update(cx, |this, cx| this.paste_config_inputs(cx))));
                    }
                    m
                });
                // Upward and leftward from the ▾ at the panel's right edge (to the right it ran off the window).
                crate::os_menu::open_anchored(e.position(), Anchor::BottomRight, menu, window, cx);
            });
        h_flex().min_w_0().rounded(px(noshape_ui::t().radius.control)).border_1().border_color(border).bg(pal.panel).map(noshape_ui::pane_split).child(main).child(caret).into_any_element()
    }

    /// The parameters of `feature` that are configured, and whether the
    /// studio has a list or checkbox input (parameters can be configured).
    pub(super) fn configured_of(&self, feature: noshape_model::FeatureId, cx: &App) -> (std::collections::HashSet<String>, bool) {
        let Some(ps) = self.studio(cx) else { return Default::default() };
        let cfg = &ps.configuration;
        let set = cfg.configured.iter().filter(|c| c.feature == feature).map(|c| c.param.clone()).collect();
        (set, cfg.inputs.iter().any(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })))
    }

    /// Configure / unconfigure a parameter of the open dialog (configure
    /// mode click, right-click Configure / Unconfigure; live psb 10-21 g):
    /// the dialog stays open, the parameter gets its "Configured" outline
    /// and Onshape's toast "Extrude 1 Depth added to Size" shows ~6.7 s.
    pub(super) fn configure_dialog_param(&mut self, param: &str, on: bool, cx: &mut Context<Self>) {
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let feature = dialog.read(cx).feature.clone();
        let Some(ps) = self.studio(cx) else { return };
        let inputs: Vec<(String, String)> = ps.configuration.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).map(|i| (i.id.clone(), i.name.clone())).collect();
        // The input being configured (Configure features), else the first.
        let Some((input, input_name)) = self.ui.configure_pick.as_ref().and_then(|id| inputs.iter().find(|(i, _)| i == id).cloned()).or_else(|| inputs.first().cloned()) else { return };
        let label = if param == noshape_model::configuration::SUPPRESSED_PARAM {
            "Unsuppressed".to_string()
        } else {
            feature.feature_type().and_then(|t| t.params.iter().find(|s| s.id == param).map(|s| s.label.to_string())).unwrap_or_else(|| param.to_string())
        };
        if on {
            self.add_configured(feature.id, param, &input, cx);
            let text = format!("{} {label} added to {input_name}", feature.name);
            // It stays after ✓ (live config-depth-configure retake 11-29) and goes with Esc, which takes the column away.
            self.ui.configure_note = Some(text.clone());
            self.flash_for(noshape_model::display::FeatureStatus::Info, text, std::time::Duration::from_millis(6700), cx);
        } else {
            let (fid, p) = (feature.id, param.to_string());
            self.edit_config(noshape_ops::config::UNCONFIGURE_PARAMETER, cx, |ps| ps.configuration.configured.retain(|c| !(c.feature == fid && c.param == p)));
        }
        let (configured, _) = self.configured_of(feature.id, cx);
        dialog.update(cx, |d, cx| {
            d.configured = configured;
            cx.notify();
        });
        self.right_panel = Some(RightPanel::Configurations);
        cx.notify();
    }

    pub(super) fn add_configured(&mut self, feature: noshape_model::FeatureId, param: &str, input: &str, cx: &mut Context<Self>) {
        let param = param.to_string();
        let input = input.to_string();
        self.edit_config(noshape_ops::config::CONFIGURE_PARAMETER, cx, |ps| {
            noshape_ops::config::configure_parameter(ps, feature, &param, &input);
        });
    }

    pub(super) fn set_config_value(&mut self, input: &str, value: String, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_config(input, value, cx);
        self.schedule_regen(window, cx);
    }

    /// A configuration switch is an undo step of its own, though not a document change (live config-undo-1129: no
    /// microversion, no history row; Undo shows the previous configuration, Redo this one again).
    pub(super) fn switch_config(&mut self, input: &str, value: String, cx: &mut Context<Self>) {
        let same = self.studio(cx).is_some_and(|s| s.configuration.value_of(&self.config_values, input).as_ref() == Some(&value));
        let before = self.config_values.clone();
        self.config_values.0.insert(input.to_string(), value);
        crate::part_studio_hooks::note_viewed_config(self.tab, &self.config_values);
        if !same {
            let change = crate::doc_model::ClientChange::Config { tab: self.tab, before, after: self.config_values.clone() };
            self.doc.update(cx, |d, cx| d.push_client_change(Some(change), cx));
        }
        self.show_configured_in_dialog(cx);
        self.config_dirty(cx);
    }

    /// An open dialog's configured parameters show the configuration just picked (live cf137-switch-dialog-open:
    /// Large picked, Depth 10 mm -> 20 mm).
    fn show_configured_in_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.edit.as_ref().map(|e| e.dialog.clone()) else { return };
        let id = dialog.read(cx).feature.id;
        let Some(studio) = self.studio(cx) else { return };
        let Some(index) = studio.index_of(id) else { return };
        let shown = studio.configuration.for_editing(&studio.features[index], &self.config_values);
        let params: Vec<(String, ParamValue)> = studio
            .configuration
            .configured
            .iter()
            .filter(|c| c.feature == id && c.param != noshape_model::configuration::SUPPRESSED_PARAM)
            .filter_map(|c| shown.params.get(&c.param).map(|v| (c.param.clone(), v.clone())))
            .collect();
        dialog.update(cx, |d, cx| {
            for (path, v) in params {
                d.set_value_logic(&path, v, cx);
            }
        });
    }

    /// Undo or Redo of a configuration switch.
    pub(super) fn show_config(&mut self, values: noshape_model::configuration::ConfigValues, cx: &mut Context<Self>) {
        self.config_values = values;
        crate::part_studio_hooks::note_viewed_config(self.tab, &self.config_values);
        self.config_dirty(cx);
    }

    /// The Configurations box's variable / text value fields. Cell inputs
    /// need the window and the box renders without it, so `render` makes
    /// them here.
    pub(super) fn ensure_config_box_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cfg) = self.studio(cx).map(|s| s.configuration.clone()) else { return };
        if cfg.inputs.is_empty() {
            return;
        }
        let units = self.doc.read(cx).session.doc.settings.units;
        let (_, effective) = cfg.visibility(&self.config_values);
        for input in cfg.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. })) {
            let key = format!("{CFG_BOX_VALUE}{}", input.id);
            // A refused value stays in the field, the unit added and its text selected after Enter (live 716, live
            // errors-1118).
            let field = self.panel_inputs.get(&key).map(|(st, _)| st.clone());
            let focused = field.as_ref().is_some_and(|st| st.read(cx).focus_handle(cx).is_focused(window));
            let typed = field.as_ref().map(|st| st.read(cx).value().to_string()).filter(|t| noshape_ops::config::value_refused(input, t, &units));
            let good = effective.0.get(&input.id).cloned().unwrap_or_default();
            let refused = self.cfg_refused.get(&key).cloned();
            // Escape goes back to the last value taken.
            let back = refused.is_some().then(|| SharedString::from(good.clone()));
            let current = refused.or(typed).unwrap_or_else(|| if focused { good } else { noshape_ops::config::rest_text(input, &good, &units) });
            let i = input.clone();
            let k = key.clone();
            let st = self.cell_input(key, current, window, cx, move |this, v, cx| {
                let v = noshape_ops::config::typed_value(&i, v, &units);
                // A value out of range or not a value stays in the field and isn't applied: the model keeps the last
                // good one (live errors-1118).
                if noshape_ops::config::value_refused(&i, &v, &units) {
                    this.cfg_refused.insert(k.clone(), v);
                    cx.notify();
                    return;
                }
                this.cfg_refused.remove(&k);
                this.switch_config(&i.id, v, cx);
            });
            if let Some(back) = back {
                st.update(cx, |s, _| s.set_escape_text(back, window));
            }
        }
    }

    /// A variable's field in the Configurations box left empty: the text from before comes back (a text may be empty).
    fn config_value_emptied(&self, input: &str, text: &str, cx: &App) -> bool {
        text.trim().is_empty() && self.studio(cx).is_some_and(|s| s.configuration.inputs.iter().any(|i| i.id == input && matches!(i.kind, ConfigInputKind::Variable { .. })))
    }

    pub(super) fn config_dirty(&mut self, cx: &mut Context<Self>) {
        self.needs_regen = true;
        cx.notify();
    }

    /// Small toolbar of panel toggles shown above the view controls.
    pub(super) fn render_panel_toggles(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Onshape's right panel rail (§3.6): a strip of 32 px white buttons
        // flush with the right edge, vertically centered on the viewport.
        let active = self.right_panel;
        let btn = |id: &'static str, icon: &'static str, tip: &'static str, panel: RightPanel, cx: &mut Context<Self>| {
            let on = active == Some(panel);
            div()
                .id(id)
                .debug_selector(move || id.into())
                // Live (00, 183): white while no panel is open; with one open the others are grey and the open one joins
                // its panel.
                .map(|d| noshape_ui::strip_cell(d, active.is_some(), on))
                .child(crate::assets::icon(icon, 20., cx))
                .tip(tip, crate::ui::TipSide::Bar(noshape_ui::TipBar::Strip))
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| this.toggle_panel(panel, w, cx)))
        };
        let strip = v_flex()
            .debug_selector(|| "panel-strip".into())
            // Chrome over the graphics (with a panel open the strip sits over
            // them): its clicks and hover never reach the model (live,
            // STRIP-CLICK-THROUGH).
            .occlude()
            .map(noshape_ui::strip)
            // Live order (part-studio/77): Appearance, Configuration, Custom
            // tables, Inspection table, (Sheet metal table and flat view),
            // Variable table. An empty Part Studio
            // has nothing to color: no Appearance button (live 00).
            .when(!self.display.bodies.is_empty() || !self.display.sketches.is_empty(), |d| d.child(btn("panel-appearance", "appearance", "Appearance panel", RightPanel::Appearance, cx)))
            .child(btn("panel-config", "configuration", "Configuration panel", RightPanel::Configurations, cx))
            .child(btn("panel-custom", "featurescript-table", "Custom tables", RightPanel::CustomTables, cx))
            // Live L59 (part-studio/2181): the Hole table panel follows, while the studio has a hole
            // (behaviours "qa (2026-10-28, P3) Part Studio Hole table panel with no holes").
            .when(self.has_holes(), |d| d.child(btn("panel-holes", "hole-table", "Hole table", RightPanel::HoleTable, cx)))
            .child(btn("panel-inspection", if noshape_ui::floating() { "inspection-table" } else { "mbd-status" }, "Inspection table", RightPanel::Inspection, cx))
            // Live "qa5 sm" (8): "Sheet metal table and flat view" sits right
            // above the Variable table.
            .when(self.has_sheet_metal(), |d| d.child(btn("panel-sm", "sheet-metal-table", "Sheet metal table and flat view", RightPanel::SheetMetal, cx)))
            .child(btn("panel-vars", "variable-table", "Variable table", RightPanel::Variables, cx))
            .when(self.has_frames(), |d| d.child(btn("panel-cut", "cut-list", "Cut list", RightPanel::CutList, cx)))
            // Live rp-906/914: with the Repair panel open, its wrench "Repair
            // panel" (active, joined to the panel) closes it.
            .when(crate::part_studio_hooks::repair_open(&self.doc, cx), |d| {
                let doc = self.doc.clone();
                d.child(
                    div()
                        .id("panel-repair")
                        .map(noshape_ui::strip_close)
                        .child(crate::assets::icon("repair", 20., cx))
                        .map(|d| crate::ui_script::mark(d, || "button:Repair panel".into()))
                        .tip("Repair panel", crate::ui::TipSide::Bar(noshape_ui::TipBar::Strip))
                        .on_click(move |_, _, cx| crate::part_studio_hooks::repair_close(&doc, cx)),
                )
            })
            .child(noshape_ui::strip_place(self.ui.rail_at.clone()));
        if self.ui.measure_pinned { noshape_ui::unless_covered(strip).into_any_element() } else { strip.into_any_element() }
    }
}

/// The Configuration panel's note under an input nothing configures yet, and live's reading of a List's (heading and hint).
pub(super) const NO_FEATURES_CONFIGURED: &str = "No features are configured";
pub(super) const NO_FEATURES_CONFIGURED_HINT: &str = "No features are configured Right-click a dimension, a feature or one of its parameters to configure it.";

/// A List / Checkbox table's cell for the runner (README config_cell): `config_cell:<row>:<column>`, the first table's,
/// and `config_cell:<input>|<row>:<column>`.
fn config_cell_mark(d: Div, input: &str, row: &str, column: &str) -> Div {
    let d = crate::ui_script::mark_first(d, || format!("config_cell:{row}:{column}"));
    crate::ui_script::mark(d, || format!("config_cell:{input}|{row}:{column}"))
}

/// A configured feature's group title: an unrenamed variable reads "#width" (live cfg29-sml-variable-per-row s34).
pub(crate) fn config_group_name(f: &noshape_model::Feature) -> String {
    let name = f.params.text("name");
    match f.type_id == "assignVariable" && !f.custom_name && !name.trim().is_empty() {
        true => format!("#{}", name.trim()),
        false => f.name.clone(),
    }
}

fn valid_variable_name(v: &str) -> bool {
    let v = v.trim();
    v.is_empty() || noshape_model::variable_table::is_identifier(v.trim_start_matches('#'))
}

/// A Variable table row's right-click menu (live part-studio/561): Filter
/// feature list | Delete | Move up (not the first row) | Move down (not the
/// last).
fn var_row_menu(menu: crate::os_menu::OsMenu, view: Entity<PartStudioView>, fid: noshape_model::FeatureId, name: &str, k: usize, count: usize, configurable: bool) -> crate::os_menu::OsMenu {
    type RowEdit = fn(&mut noshape_model::partstudio::PartStudio, noshape_model::FeatureId);
    let edit = |label: &'static str, undo: &'static str, f: RowEdit| {
        let view = view.clone();
        crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| {
            view.update(cx, |this, cx| {
                this.edit_variables(undo, cx, |ps| f(ps, fid));
                this.config_dirty(cx);
            })
        })
    };
    // Live 564: the filter matches the name exactly.
    let filter = format!(":variable \"{name}\"");
    let v = view.clone();
    let mut menu = menu.item(crate::os_menu::OsMenuItem::new("Filter feature list").on_click(move |_, w, cx| v.update(cx, |this, cx| this.set_filter(&filter, w, cx)))).item(edit("Delete", "Delete variable", |ps, fid| {
        ps.remove(fid);
    }));
    if k > 0 {
        menu = menu.item(edit("Move up", "Move variable", |ps, fid| noshape_model::variable_table::move_row(ps, fid, -1)));
    }
    if k + 1 < count {
        menu = menu.item(edit("Move down", "Move variable", |ps, fid| noshape_model::variable_table::move_row(ps, fid, 1)));
    }
    // Live 1712 / 1717: Configure (the variable's value joins the
    // configuration table, as a dialog parameter's Configure does), only
    // while the studio has a List or Checkbox input.
    let v = view.clone();
    menu.when(configurable, |m| m.item(crate::os_menu::OsMenuItem::new("Configure").on_click(move |_, _, cx| v.update(cx, |this, cx| this.configure_variable(fid, cx)))))
}

impl PartStudioView {
    /// A Variable table row's Configure: its value parameter configured by
    /// the first List / Checkbox input (an info names both, as a dialog
    /// parameter's Configure).
    fn configure_variable(&mut self, fid: noshape_model::FeatureId, cx: &mut Context<Self>) {
        let Some(ps) = self.studio(cx) else { return };
        let Some(f) = ps.feature(fid).cloned() else { return };
        // Without an input there is nothing to configure by (what live does
        // then: Configure is not offered, live 1717).
        let Some((input, input_name)) = ps.configuration.inputs.iter().find(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).map(|i| (i.id.clone(), i.name.clone())) else {
            return;
        };
        let param = match f.params.enum_("variableType") {
            "ANGLE" => "angleValue",
            "NUMBER" => "numberValue",
            "ANY" => "anyValue",
            _ => "lengthValue",
        };
        self.add_configured(fid, param, &input, cx);
        self.flash_for(noshape_model::display::FeatureStatus::Info, format!("{} Value added to {input_name}", f.name), std::time::Duration::from_millis(6700), cx);
        self.right_panel = Some(RightPanel::Configurations);
        cx.notify();
    }
}

/// The mark of an input of the Configurations box that doesn't change configured properties.
fn excluded_mark(input: &ConfigInput, cx: &App) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("cfgbox-excluded-{}", input.id)))
        .flex_none()
        .child(crate::assets::icon("configuration-exclude-properties", 20., cx))
        .tooltip(crate::ui::tooltip("Excluded from affecting configured properties"))
}

/// The Configurations box's height with one input: the title row, the input's row and the space under it (live 183).
/// The Configurations block's title row; its height with one input (live 45 px of pane under the title).
fn cfg_box_title_h() -> f32 {
    noshape_ui::setting_row(6. + 30.)
}

/// The new looks give it a second input's row, so that what scrolls there can be read.
fn cfg_box_one_input_h() -> f32 {
    let inputs = if noshape_ui::floating() { 2. } else { 1. };
    cfg_box_title_h() + inputs * noshape_ui::setting_row(26.) + noshape_ui::row_gap(18.) + 1.
}

/// Dragging the splitter under the feature list's Configurations block.
#[derive(Clone)]
pub(super) struct CfgBoxDrag;

impl Render for CfgBoxDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// An input of the Configurations panel dragged by its header.
#[derive(Clone)]
pub(super) struct CfgInputDrag(String);

/// The drag image (live cursors/670): a `#1651b0` pill with the input's
/// name in white bold; the pointer shows `grabbing` everywhere meanwhile.
struct CfgDragPill {
    name: SharedString,
    /// Where the header was grabbed: the pill sits at the pointer instead.
    offset: Point<Pixels>,
}

impl Render for CfgDragPill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::ui::name_pill(self.name.clone(), self.offset)
    }
}

impl PartStudioView {
    /// A Configurations panel section as a place to drop a dragged input:
    /// below the inputs after the dragged one, above those before it.
    fn cfg_drop_target(&mut self, id: &str, section: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let line = self.ui.cfg_drop.as_ref().filter(|(t, _)| t == id).map(|(_, after)| *after);
        let (over, dropped) = (id.to_string(), id.to_string());
        div()
            .id(SharedString::from(format!("cfg-sec-{id}")))
            .relative()
            .child(section)
            // Sections are 10 px apart: the line is centred in the gap.
            .when_some(line, |d, after| d.child(crate::ui::drop_line(after, if after { -5. } else { 5. })))
            .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<CfgInputDrag>, _, cx| {
                if !e.bounds.contains(&e.event.position) {
                    return;
                }
                let dragged = e.drag(cx).0.clone();
                let Some(inputs) = this.studio(cx).map(|s| s.configuration.inputs.iter().map(|i| i.id.clone()).collect::<Vec<_>>()) else { return };
                let (Some(from), Some(to)) = (inputs.iter().position(|i| *i == dragged), inputs.iter().position(|i| *i == over)) else { return };
                let drop = (from != to).then(|| (over.clone(), to > from));
                if this.ui.cfg_drop != drop {
                    this.ui.cfg_drop = drop;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(move |this, d: &CfgInputDrag, _, cx| {
                this.ui.cfg_drop = None;
                let (from_id, to_id) = (d.0.clone(), dropped.clone());
                this.edit_config(noshape_ops::config::REORDER_INPUTS, cx, |ps| noshape_ops::config::reorder_inputs(ps, &from_id, &to_id));
                cx.notify();
            }))
            .into_any_element()
    }
}

/// The Configurations panel's filter commands (live 1712, the funnel's menu) and their help's argument (live
/// workflows-1123 06 s3).
const CONFIG_FILTER_COMMANDS: [(&str, &str, &str); 6] = [
    (":name", "name", "Filter inputs by name"),
    (":featurescriptid", "featurescriptId", "Filter inputs by Featurescript ID"),
    (":featurename", "featureName", "Filter inputs if they affect features/instances with a given name"),
    (":part", "partName", "Filter inputs by the parts they affect"),
    (":hasvisibilitycondition", "true/false", "Filter inputs by whether they have a visibility condition or not"),
    (":excludedfromproperties", "true/false", "Filter inputs by whether they are excluded from properties or not"),
];

/// The filter box's help under its "Filter inputs" title (live workflows-1123 06 s3): the supported filters, each a
/// bold command, its italic argument and what it does, then two examples.
const CONFIG_FILTER_EXAMPLES: [(&str, &str, &str); 2] = [
    ("For example, ", ":featurename extrude 1", " shows the inputs that affect Extrude 1, and also those for Extrude 10, Extrude 11 and so on."),
    ("Put the name in quotation marks for an exact match: ", ":featurename \"extrude 1\"", " shows only the inputs that affect Extrude 1."),
];

fn config_filter_help() -> AnyElement {
    let bold = || HighlightStyle { font_weight: Some(noshape_ui::bold()), ..Default::default() };
    let italic = || HighlightStyle { font_style: Some(FontStyle::Italic), ..Default::default() };
    let items = CONFIG_FILTER_COMMANDS.iter().map(|(cmd, arg, text)| {
        let line = format!("{cmd} {arg}: {text}");
        let (b, i) = (0..cmd.len(), cmd.len() + 1..cmd.len() + 1 + arg.len());
        h_flex().items_start().child(div().w(noshape_ui::length::slot_sm()).flex_none().flex().justify_center().child("•")).child(div().flex_1().min_w_0().child(StyledText::new(line).with_highlights([(b, bold()), (i, italic())])))
    });
    let examples = CONFIG_FILTER_EXAMPLES.iter().map(|(before, cmd, after)| {
        let (before, after) = (crate::i18n::tr(before), crate::i18n::tr(after));
        let b = before.len()..before.len() + cmd.len();
        div().child(StyledText::new(format!("{before}{cmd}{after}")).with_highlights([(b, bold())]))
    });
    v_flex().child(div().child("Supported filters")).child(v_flex().mb(noshape_ui::spaced(14.)).children(items)).children(examples).into_any_element()
}

/// The help's words (the parity recorder reads them).
fn config_filter_help_text() -> String {
    let items = CONFIG_FILTER_COMMANDS.iter().map(|(cmd, arg, text)| format!("{cmd} {arg}: {text}"));
    let examples = CONFIG_FILTER_EXAMPLES.iter().map(|(a, b, c)| format!("{a}{b}{c}"));
    std::iter::once("Supported filters".to_string()).chain(items).chain(examples).collect::<Vec<_>>().join(" ")
}

impl PartStudioView {
    /// Whether a configuration input passes the Filter inputs box: plain text
    /// matches its name; a command (`:name`, `:featurescriptid`,
    /// `:featurename`, `:part`, `:hasvisibilitycondition`,
    /// `:excludedfromproperties`) its own key, the value optionally quoted
    /// (the two yes / no commands take true / false, empty = true).
    fn config_input_passes(&self, studio: &noshape_model::partstudio::PartStudio, input: &ConfigInput, query: &str) -> bool {
        let cfg = &studio.configuration;
        let query = query.trim();
        if query.is_empty() {
            return true;
        }
        let (cmd, value) = match query.strip_prefix(':') {
            Some(rest) => rest.split_once(char::is_whitespace).map(|(c, v)| (c, v.trim())).unwrap_or((rest, "")),
            None => ("name", query),
        };
        let value = value.trim_matches('"').to_lowercase();
        let has = |s: &str| value.is_empty() || s.to_lowercase().contains(&value);
        let yes = !matches!(value.as_str(), "false" | "no" | "0");
        let features = || cfg.configured.iter().filter(|c| c.input == input.id).map(|c| c.feature);
        match cmd {
            "name" => has(&input.name),
            "featurescriptid" => has(&input.id),
            "featurename" => features().any(|f| studio.feature(f).is_some_and(|ft| has(&ft.name))),
            "part" => features().any(|f| self.display.bodies.iter().any(|b| b.id.feature == f && has(&b.name))),
            "hasvisibilitycondition" => input.visible_when.is_some() == yes,
            "excludedfromproperties" => input.excluded == yes,
            _ => false,
        }
    }
}

/// A variable's value as the table shows it while not being edited (live 11-02: "2 * (#h + #w)" reads
/// "120 mm", "40mm" reads "40 mm"; an angle "45 deg" as in fields).
pub(super) fn shown_value(q: noshape_units::Quantity, units: &noshape_units::UnitPrefs) -> String {
    noshape_units::format_quantity(q, units).replace('°', " deg")
}

/// A variable table column's resize handle being dragged.
#[derive(Clone)]
pub(super) struct VarColDrag(pub(super) usize);

impl Render for VarColDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A Part Studio variable row being dragged.
#[derive(Clone)]
pub(super) struct VarRowDrag {
    pub(super) feature: FeatureId,
    name: SharedString,
    offset: Point<Pixels>,
}

impl Render for VarRowDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::ui::name_pill_on(self.name.clone(), self.offset, noshape_ui::role::accent_fill())
    }
}

/// `text` with the workspace unit when it is a plain number for a field of dimension `dim` ("40" → "40 mm"); any
/// other text as it is.
pub(super) fn with_default_unit(text: &str, dim: noshape_units::Dim, units: &noshape_units::UnitPrefs) -> String {
    match text.trim().parse::<f64>() {
        // Field text writes angles in "deg" (the display's "°" is for read-outs).
        Ok(v) if dim == noshape_units::Dim::ANGLE && units.angle == noshape_units::AngleUnit::Degree => format!("{} deg", noshape_units::format_number(v, 12)),
        Ok(v) if !dim.is_unitless() => noshape_units::format_quantity_exact(noshape_units::Quantity::new(v * units.si_factor(dim), dim), units),
        _ => text.to_string(),
    }
}

#[cfg(test)]
mod default_unit_tests {
    use super::with_default_unit;
    use noshape_units::{Dim, UnitPrefs};

    #[test]
    fn a_plain_number_takes_the_workspace_unit() {
        let mm = UnitPrefs::default();
        assert_eq!(with_default_unit("40", Dim::LENGTH, &mm), "40 mm");
        assert_eq!(with_default_unit("12.5", Dim::ANGLE, &mm), "12.5 deg");
        assert_eq!(with_default_unit("40 in", Dim::LENGTH, &mm), "40 in");
        assert_eq!(with_default_unit("#w * 2", Dim::LENGTH, &mm), "#w * 2");
        assert_eq!(with_default_unit("3", Dim::UNITLESS, &mm), "3");
    }
}
