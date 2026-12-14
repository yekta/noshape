//! Parts list › Assign material…: Onshape's floating "Material" panel (live
//! dialogs/assign-material-01…08, dom/dialog-assign-material*.txt): 280 px at
//! the bottom left of the graphics area, ✓ (enabled once a material is
//! picked) and ✕; tabs Library | Custom | Variable. Library: the library select
//! ("Noshape Material Library" and the document's Material Library tabs)
//! with "+" (Add material library…), a searchable picker ("- None -",
//! two-line rows "Name" / "Density: 2.836e-1 lb/in³") and the picked
//! material's read-only properties. Custom: the same fields, editable.
//! Variable (live2 ev1213-material-variable-tab-*): one "Variable" field,
//! "#myMaterial" with the variables' autofill above it, outlined red and ✓
//! disabled while it names no material variable (a length one doesn't).

use super::PartStudioView;
use super::material_data::ONSHAPE_MATERIALS;
use crate::theme::p;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::BodyId;

/// The Variable field's autofill key (`UiState::cell_completion`).
pub(super) const MATERIAL_VAR_KEY: &str = "material-variable";

/// lb/in³ → kg/m³.
const LB_IN3: f64 = 27_679.904_710_191;

/// Property rows under the picker, in Onshape's order.
const FIELDS: [&str; 8] = ["Name", "Density (lb/in³)", "Poisson's ratio", "Young's modulus (Pa)", "Tensile yield strength (Pa)", "Ultimate tensile strength (Pa)", "Compressive yield strength (Pa)", "Ultimate compressive strength (Pa)"];

/// A material of a library: name, category, density (kg/m³), the other
/// property values as shown.
#[derive(Clone, Debug)]
struct Entry {
    name: String,
    category: String,
    density: f64,
    density_text: String,
    extra: [String; 6],
}

pub struct MaterialPanel {
    pub bodies: Vec<BodyId>,
    /// Configured properties: the Material cell (part, row) the panel sets
    /// instead of the parts' own material (live psb 10-20 q, 634).
    pub cp_cell: Option<(BodyId, usize)>,
    custom: bool,
    /// The Variable tab is shown (then `custom` is false).
    variable: bool,
    /// The Variable tab's field.
    pub(super) var_field: Entity<InputState>,
    /// 0 = Noshape Material Library, then the document's library tabs.
    library: usize,
    picked: Option<Entry>,
    list_open: bool,
    /// The picker's active row (ui-select activeIndex: the current material
    /// on opening, the first match after typing; hover and ↑/↓ move it).
    pub(super) active: usize,
    /// The library list is open.
    lib_open: bool,
    pub search: Entity<InputState>,
    /// Custom tab: one input per field.
    custom_fields: Vec<Entity<InputState>>,
    _subs: Vec<Subscription>,
}

impl MaterialPanel {
    /// Closes the Library select's open list; whether it was open.
    pub(super) fn close_library_list(&mut self) -> bool {
        std::mem::take(&mut self.lib_open)
    }

    /// The Custom tab's focused field and its label (live material-custom-name-density: a labelled field).
    pub(super) fn focused_custom_field<'a>(&self, window: &Window, cx: &'a App) -> Option<(&'static str, &'a InputState)> {
        FIELDS.iter().zip(&self.custom_fields).map(|(l, e)| (*l, e.read(cx))).find(|(_, st)| st.focus_handle(cx).is_focused(window))
    }

    /// The picked library material's name.
    pub(super) fn picked_name(&self) -> Option<String> {
        self.picked.as_ref().map(|e| e.name.clone())
    }

    /// The material list is open.
    pub(super) fn is_list_open(&self) -> bool {
        self.list_open
    }
}

/// A library of the select: the Onshape one, one added to the account, or
/// a Material Library tab of this document.
#[derive(Clone, Debug)]
enum Source {
    Onshape,
    Added(crate::material_libraries::AddedLibrary),
    Doc(usize),
}

impl PartStudioView {
    /// The libraries of the select, in order, with their names.
    fn material_sources(&self, cx: &App) -> Vec<(Source, String)> {
        // Removed in Preferences › Material libraries: not listed.
        let mut out = if crate::material_libraries::onshape_listed() { vec![(Source::Onshape, "Noshape Material Library".to_string())] } else { Vec::new() };
        out.extend(crate::material_libraries::added().into_iter().map(|l| {
            let n = l.name.clone();
            (Source::Added(l), n)
        }));
        out.extend(noshape_model::material_library::libraries(&self.doc.read(cx).session.doc).into_iter().enumerate().map(|(i, (_, n, _))| (Source::Doc(i), n)));
        out
    }

    /// The library entries of the selected library.
    fn material_entries(&self, library: usize, cx: &App) -> Vec<Entry> {
        let to_entries = |lib: &noshape_model::material_library::MaterialLibrary| -> Vec<Entry> {
            // The property columns by header (std.mat's CSV: "Poisson's Ratio",
            // "Young's Modulus [Pa]", …), in the panel's order.
            let col = |key: &str| lib.extra_columns.iter().position(|h| h.to_lowercase().starts_with(key));
            let cols = ["poisson", "young", "tensile yield", "ultimate tensile", "compressive yield", "ultimate compressive"].map(col);
            lib.materials
                .iter()
                .map(|m| Entry {
                    name: m.name.clone(),
                    category: m.category.clone(),
                    density: m.density,
                    density_text: format!("{:.3e} lb/in³", m.density / LB_IN3),
                    extra: cols.map(|c| c.and_then(|i| m.extra.get(i)).cloned().unwrap_or_default()),
                })
                .collect()
        };
        let source = self.material_sources(cx).get(library).map(|(s, _)| s.clone()).unwrap_or(Source::Onshape);
        if let Source::Added(l) = &source {
            return to_entries(&crate::part_studio_hooks::materials_of(l));
        }
        if let Source::Doc(i) = source {
            let doc = self.doc.read(cx);
            return noshape_model::material_library::libraries(&doc.session.doc).get(i).map(|(_, _, lib)| to_entries(lib)).unwrap_or_default();
        }
        ONSHAPE_MATERIALS
            .iter()
            .map(|(n, c, d, kg_m3, extra)| Entry {
                name: n.to_string(),
                category: c.to_string(),
                density: *kg_m3,
                density_text: format!("{d} lb/in³"),
                extra: extra.map(str::to_string),
            })
            .collect()
    }

    /// The picker's rows for the search: "- None -" (when it matches too)
    /// and the library's materials matching by name or category.
    /// The picker's rows for its search, by name ("- None -" for none; tests).
    #[cfg(test)]
    pub(super) fn material_row_names(&self, cx: &App) -> Vec<String> {
        self.material_rows(cx).into_iter().map(|e| e.map_or_else(|| "- None -".to_string(), |e| e.name)).collect()
    }

    fn material_rows(&self, cx: &App) -> Vec<Option<Entry>> {
        let Some(m) = self.ui.material_panel.as_ref() else { return Vec::new() };
        let query = m.search.read(cx).value().trim().to_lowercase();
        let none = (query.is_empty() || "- none -".contains(&query)).then_some(None);
        none.into_iter().chain(self.material_entries(m.library, cx).into_iter().filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query) || e.category.to_lowercase().contains(&query)).map(Some)).collect()
    }

    /// Pick a row of the picker and close it; the search keeps the keyboard (live material-library-pick-abs-cancel:
    /// a field, its text empty).
    fn pick_material_row(&mut self, e: Option<Entry>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(m) = &mut self.ui.material_panel {
            m.picked = e;
            m.list_open = false;
            m.search.update(cx, |s, cx| {
                s.set_value("", window, cx);
                s.focus(window, cx);
            });
        }
        cx.notify();
    }

    pub(super) fn open_material_panel(&mut self, bodies: Vec<BodyId>, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search by material or category"));
        let mut subs = vec![cx.subscribe(&search, |this: &mut Self, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                if let Some(m) = &mut this.ui.material_panel {
                    m.active = 0;
                    m.list_open |= !m.search.read(cx).value().is_empty();
                }
                cx.notify();
            }
        })];
        // Live (dialog-assign-material-custom): Name empty, Density "1".
        let custom_fields: Vec<Entity<InputState>> = FIELDS
            .iter()
            .enumerate()
            .map(|(i, _)| cx.new(|cx| InputState::new(window, cx).default_value(if i == 1 { "1" } else { "" })))
            .collect();
        let var_field = cx.new(|cx| InputState::new(window, cx).placeholder("#myMaterial"));
        // Live2 ev1213-material-variable-tab-type-length-variable: `#` lists the variables (no "New variable…"), above
        // the field; Tab closes it, keeping the text.
        subs.push(cx.subscribe_in(&var_field, window, |this: &mut Self, st, ev: &InputEvent, _, cx| match ev {
            InputEvent::Change => {
                let vars = this.scope_variables(None, cx);
                this.ui.cell_completion = crate::var_complete::VarCompletion::compute(MATERIAL_VAR_KEY, st.read(cx), &vars, None).map(|mut c| {
                    c.new_variable = None;
                    c
                });
                cx.notify();
            }
            InputEvent::Blur => {
                this.close_material_completion(cx);
            }
            _ => {}
        }));
        for f in &custom_fields {
            subs.push(cx.subscribe(f, |_, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        // Edit material…: the parts' own material is picked, in the library that has it (live part-menu-edit-material).
        let materials: Vec<Option<String>> = bodies.iter().map(|b| self.studio(cx).and_then(|s| s.part_properties.get(b)).and_then(|p| p.material.clone())).collect();
        let shared = materials.first().cloned().flatten().filter(|n| materials.iter().all(|m| m.as_ref() == Some(n)));
        let found = shared.and_then(|n| (0..self.material_sources(cx).len()).find_map(|l| self.material_entries(l, cx).into_iter().find(|e| e.name == n).map(|e| (l, e))));
        let (library, picked) = found.map_or((0, None), |(l, e)| (l, Some(e)));
        self.ui.material_panel = Some(MaterialPanel { bodies, cp_cell: None, custom: false, variable: false, var_field, library, picked, list_open: false, active: 0, lib_open: false, search, custom_fields, _subs: subs });
        cx.notify();
    }

    /// Closes the Variable field's list; whether it was open.
    pub(super) fn close_material_completion(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.ui.cell_completion.as_ref().is_some_and(|c| c.key == MATERIAL_VAR_KEY);
        if open {
            self.ui.cell_completion = None;
            cx.notify();
        }
        open
    }

    /// ✓: assign the picked (or custom) material to the parts.
    fn apply_material(&mut self, cx: &mut Context<Self>) {
        // The Variable tab: ✓ stays disabled while its field names no material variable (live2
        // ev1213-material-variable-tab-no-variables, -type-length-variable: empty, "#width").
        if self.ui.material_panel.as_ref().is_some_and(|m| m.variable) {
            return;
        }
        let Some(m) = self.ui.material_panel.take() else { return };
        let (name, density) = if m.custom {
            let name = m.custom_fields[0].read(cx).value().trim().to_string();
            let d = m.custom_fields[1].read(cx).value().trim().parse::<f64>().unwrap_or(0.0) * LB_IN3;
            (name, d)
        } else {
            match &m.picked {
                Some(e) => (e.name.clone(), e.density),
                // "- None -": the parts' material goes (live material-remove-none); with none to remove, OK leaves the
                // panel open (mistake-material-ok-nothing-picked).
                None => {
                    let had = self.studio(cx).is_some_and(|s| m.bodies.iter().any(|b| s.part_properties.get(b).is_some_and(|p| p.material.is_some())));
                    if !had || m.cp_cell.is_some() {
                        self.ui.material_panel = Some(m);
                        cx.notify();
                        return;
                    }
                    let bodies = m.bodies.clone();
                    self.doc.update(cx, |doc, cx| {
                        doc.edit_studio(self.tab, "Assign material", cx, |ps| {
                            for b in &bodies {
                                if let Some(p) = ps.part_properties.get_mut(b) {
                                    (p.material, p.density) = (None, None);
                                }
                            }
                        });
                    });
                    cx.notify();
                    return;
                }
            }
        };
        if name.is_empty() {
            return;
        }
        if let Some((part, row)) = m.cp_cell {
            self.edit_config("Edit configured properties", cx, |ps| noshape_model::configured_properties::set_cell(ps, &part, row, "Material", &name));
            self.config_dirty(cx);
            return;
        }
        let bodies = m.bodies.clone();
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, "Assign material", cx, |ps| {
                for b in &bodies {
                    let p = ps.part_properties.entry(b.clone()).or_default();
                    p.material = Some(name.clone());
                    p.density = Some(density);
                }
            });
        });
        cx.notify();
    }

    /// The panel as live's recorder reads it (runner 2026-11-14.11, README "Part Studio panels"): its tabs, the
    /// Library and Material selects, the property rows (read-only from a library, editable on Custom), "assigned"
    /// while nothing is picked, and with the list open its shown choices (up to 40) and the search text.
    pub(super) fn material_ui_state(&self, cx: &App) -> Option<serde_json::Value> {
        use serde_json::json;
        let m = self.ui.material_panel.as_ref()?;
        let tabs = json!([{ "label": "Library", "selected": !m.custom && !m.variable }, { "label": "Custom", "selected": m.custom }, { "label": "Variable", "selected": m.variable }]);
        let mut fields = Vec::new();
        if m.variable {
            fields.push(json!({ "label": "Variable", "kind": "input", "value": m.var_field.read(cx).value().to_string(), "readonly": false }));
        } else if m.custom {
            for (i, f) in FIELDS.iter().enumerate() {
                fields.push(json!({ "label": f, "kind": "input", "value": m.custom_fields[i].read(cx).value().to_string(), "readonly": false }));
            }
        } else {
            let library = self.material_sources(cx).into_iter().nth(m.library).map(|(_, n)| n).unwrap_or_default();
            fields.push(json!({ "label": "Library", "kind": "select", "value": library }));
            let picked = m.picked_name().unwrap_or_else(|| "- None -".to_string());
            fields.push(json!({ "label": "Material", "kind": "select", "value": picked, "open": m.is_list_open() }));
            if let Some(e) = &m.picked {
                let density = noshape_units::to_fixed(e.density / LB_IN3, 3).trim_end_matches('0').trim_end_matches('.').to_string();
                let vals: Vec<String> = std::iter::once(e.name.clone()).chain(std::iter::once(density)).chain(e.extra.iter().cloned()).collect();
                for (i, f) in FIELDS.iter().enumerate() {
                    fields.push(json!({ "label": f, "kind": "input", "value": vals.get(i).cloned().unwrap_or_default(), "readonly": true }));
                }
            }
        }
        // (On the Custom tab too: live material-custom-tab-cancel.)
        // The open list only covers it (live material-search-acetal-ok: still in the page).
        let assigned = m.picked.is_none().then_some("No material assigned");
        let mut state = json!({ "kind": "material", "title": "Material", "tabs": tabs, "fields": fields, "assigned": assigned });
        if m.list_open && !m.custom {
            let choices: Vec<serde_json::Value> = self
                .material_rows(cx)
                .iter()
                .take(40)
                .enumerate()
                .map(|(i, e)| {
                    let name = e.as_ref().map_or_else(|| "- None -".to_string(), |e| e.name.clone());
                    let density = e.as_ref().map_or_else(|| "0.000e+0 lb/in³".to_string(), |e| e.density_text.clone()).replace('³', "3");
                    json!({ "name": name, "density": density, "active": i == m.active })
                })
                .collect();
            state["choices"] = json!(choices);
            state["search"] = json!(m.search.read(cx).value().to_string());
        }
        Some(state)
    }

    pub(super) fn render_material_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pal = p();
        let libraries: Vec<String> = self.material_sources(cx).into_iter().map(|(_, n)| n).collect();
        let m = self.ui.material_panel.as_ref()?;
        let (custom, variable, library, list_open, lib_open) = (m.custom, m.variable, m.library, m.list_open, m.lib_open);
        let var_field = m.var_field.clone();
        let var_list = self.ui.cell_completion.as_ref().filter(|c| variable && c.key == MATERIAL_VAR_KEY).map(|c| {
            let (view, st) = (cx.entity(), var_field.clone());
            let units = self.doc.read(cx).session.doc.settings.units;
            c.render_above(&self.scope_variables(None, cx), &units, move |i, window, cx| {
                view.update(cx, |this, cx| {
                    if let Some(c) = this.ui.cell_completion.take() {
                        c.accept(Some(i), &st, window, cx);
                    }
                    cx.notify();
                })
            })
        });
        let picked = m.picked.clone();
        let query = m.search.read(cx).value().trim().to_lowercase();
        let search = m.search.clone();
        let custom_fields = m.custom_fields.clone();
        let can_apply = if variable { false } else if custom { !custom_fields[0].read(cx).value().trim().is_empty() } else { picked.is_some() };
        let label = |t: &str| div().flex_none().whitespace_nowrap().pl(px(5.)).pt(px(7.)).text_size(px(12.)).line_height(px(16.)).text_color(gpui_kit::rgb(0x666666)).child(t.to_string());
        // Live (assign-material-05): the name left, the numbers right-aligned.
        let ro_value = |v: String, right: bool| div().flex_1().h(px(26.)).pt(px(5.)).px(px(3.)).flex().when(right, |d| d.justify_end()).text_size(px(13.33)).text_color(gpui_kit::rgb(0x666666)).border_b_1().border_color(gpui_kit::rgb(0xd7d7d7)).child(v);
        // 0 Library, 1 Custom, 2 Variable (live: 93 x 32 each).
        let tab = |id: &'static str, on: bool, which: u8, cx: &mut Context<Self>| {
            let name = ["Library", "Custom", "Variable"][usize::from(which)];
            crate::ui_script::mark(div().id(id).debug_selector(move || id.to_string()), move || format!("tab:{name}"))
                .flex_1()
                .h(px(32.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .cursor_pointer()
                .when(on, |d| d.text_color(pal.accent).font_weight(FontWeight::MEDIUM).child(div().absolute().left_0().right_0().bottom_0().h(px(2.)).bg(pal.accent)))
                .when(!on, |d| d.text_color(pal.text))
                .child(name)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if let Some(m) = &mut this.ui.material_panel {
                        (m.custom, m.variable) = (which == 1, which == 2);
                    }
                    // The Variable tab leaves no field focused (live2 ev1213-material-variable-tab-no-variables: focus
                    // none), so Esc reaches the panel and closes it; the Library search it held isn't drawn there.
                    if which == 2 {
                        window.focus(&this.focus, cx);
                    }
                    cx.notify();
                }))
        };
        let mut body = v_flex();
        if variable {
            // One field, 226 x 26, outlined red while it names no material variable: empty (live2
            // ev1213-material-variable-tab-no-variables) or a length one (-type-length-variable); Noshape has none.
            let input = crate::ui_script::mark(div().relative().flex_1().border_1().border_color(pal.error_outline), || "field:Variable".into()).children(var_list);
            body = body.child(h_flex().pr(px(5.)).child(label("Variable")).child(gpui_kit::base::input::input_frame(input.child(Input::new(&var_field).text_size(px(13.33)).appearance(false)))));
        } else if custom {
            for (i, f) in FIELDS.iter().enumerate() {
                // (`{"field": "Name"}`, `{"field": "Density (lb/in³)"}`: live material-custom-name-density.)
                let input = crate::ui_script::mark(div().flex_1().border_b_1().border_color(gpui_kit::rgb(0xd7d7d7)), move || format!("field:{f}"));
                body = body.child(h_flex().pr(px(5.)).child(label(f)).child(gpui_kit::base::input::input_frame(input.child(Input::new(&custom_fields[i]).text_size(px(13.33)).appearance(false)))));
            }
        } else {
            // Library select and "+" (Add material library…).
            let lib_items = libraries.iter().enumerate().map(|(i, n)| {
                div()
                    .id(SharedString::from(format!("matlib-{i}")))
                    .px(px(6.))
                    .py(px(2.))
                    .text_size(px(13.33))
                    .cursor_pointer()
                    .hover(|d| d.bg(gpui_kit::rgb(0x1e90ff)).text_color(gpui_kit::rgb_static(0xffffff)))
                    .child(n.clone())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(m) = &mut this.ui.material_panel {
                            m.library = i;
                            m.picked = None;
                            m.lib_open = false;
                        }
                        cx.notify();
                    }))
                    .into_any_element()
            });
            let lib_items: Vec<AnyElement> = lib_items.collect();
            body = body.child(
                h_flex()
                    .pl(px(3.))
                    .pr(px(4.))
                    .py(px(3.))
                    .gap(px(1.))
                    .child(
                        crate::ui_script::mark(div().id("matlib-select"), || "dropdown:Library".into())
                            .flex_1()
                            .h(px(32.))
                            .px(px(5.))
                            .flex()
                            .items_center()
                            .border_1()
                            .border_color(gpui_kit::rgb(0xd7d7d7))
                            .text_size(px(13.33))
                            .child(div().flex_1().truncate().child(libraries.get(library).cloned().unwrap_or_default()))
                            // Live (assign-material-01): a native select's 8 x 6 #777 arrow.
                            .child(crate::ui::glyph("ui-select-caret", 8., gpui_kit::rgb(0x777777)))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(m) = &mut this.ui.material_panel {
                                    m.lib_open = !m.lib_open;
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("matlib-add")
                            .w(px(36.))
                            .h(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(3.5))
                            .border_1()
                            .border_color(gpui_kit::rgb(0xaaaaaa))
                            .cursor_pointer()
                            // Live (dom/dialog-assign-material): svg-icon-add-button, a 12 px "+" (2 px, #333).
                            .child(crate::assets::icon("add-button", 20., cx))
                            .tooltip(crate::ui::tooltip("Add material library…"))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_add_material_library(window, cx))),
                    ),
            );
            if lib_open {
                body = body.child(v_flex().mx(px(3.)).border_1().border_color(gpui_kit::rgb(0x767676)).bg(gpui_kit::rgb(0xffffff)).children(lib_items));
            }
            // The picker: "- None -" or the material, a caret. Open, it becomes
            // the search field (live assign-material-03: 34 px, blue border).
            body = body.child(div().pl(px(2.)).pr(px(4.)).pt(px(2.)).pb(px(1.)).child(if list_open {
                // ui-select keys: ↑/↓ move the active row, Enter picks it, Esc
                // closes the list; the search input's ✕ (type=search) clears.
                let s2 = search.clone();
                h_flex()
                    .id("mat-search")
                    .h(px(34.))
                    .pl(px(8.))
                    .pr(px(6.))
                    .border_1()
                    .border_color(pal.accent)
                    .text_size(px(14.))
                    .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        let rows = this.material_rows(cx);
                        let Some(m) = &mut this.ui.material_panel else { return };
                        match ev.keystroke.key.as_str() {
                            "down" => m.active = (m.active + 1).min(rows.len().saturating_sub(1)),
                            "up" => m.active = m.active.saturating_sub(1),
                            "enter" => {
                                if let Some(e) = rows.get(m.active).cloned() {
                                    this.pick_material_row(e, window, cx);
                                }
                            }
                            // A search that lists nothing: Esc does nothing, the text and the keyboard stay (live
                            // ma127-nomatch, -density-text).
                            "escape" if rows.is_empty() => {}
                            // The list only, its search cleared; the keyboard stays in the search field, whose next Esc
                            // cancels the dialog (live material-search-steel).
                            "escape" => {
                                m.list_open = false;
                                let search = m.search.clone();
                                search.update(cx, |s, cx| s.set_value("", window, cx));
                            }
                            _ => return,
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child(div().flex_1().child(Input::new(&search).text_size(px(14.)).appearance(false)))
                    .when(!query.is_empty(), |d| {
                        d.child(
                            div()
                                .id("mat-search-clear")
                                .cursor_pointer()
                                .child(crate::ui::glyph("close", 12., pal.accent))
                                .on_mouse_down(MouseButton::Left, cx.listener(move |_, _: &MouseDownEvent, window, cx| {
                                    s2.update(cx, |s, cx| s.set_value("", window, cx));
                                    cx.stop_propagation();
                                })),
                        )
                    })
                    .into_any_element()
            } else {
                    crate::ui_script::mark(h_flex().id("mat-picker"), || "dropdown:Material".into())
                        .debug_selector(|| "mat-picker".into())
                        .h(px(34.))
                        .pl(px(11.))
                        .pr(px(10.))
                        .border_1()
                        .border_color(gpui_kit::rgb(0xd7d7d7))
                        .cursor_pointer()
                        // Live's select box is also "Select box activate" (mp410-material s5: a click opens the list, the
                        // search keeps the keyboard).
                        .child(crate::ui_script::mark(div().flex_1().truncate().text_size(px(13.33)).text_color(gpui_kit::rgb(0x333333)), || "button:Select box activate".into()).child(picked.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "- None -".into())))
                        // Live (assign-material-01): Onshape's 8 x 4 select caret, as in os_select.
                        .child(crate::ui::glyph("drawing-tool-caret", 12., pal.text))
                        // Closed, the search stays in the tree, unseen, keeping the keyboard after a pick (live
                        // material-library-pick-abs-cancel: a field, its text empty); typing opens the list.
                        // Esc there cancels the dialog unapplied (live2 parts-list-1118 f4).
                        .child(div().absolute().size_0().overflow_hidden().child(Input::new(&search).appearance(false)).capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                            if ev.keystroke.key != "escape" {
                                return;
                            }
                            this.ui.material_panel = None;
                            window.focus(&this.focus, cx);
                            cx.stop_propagation();
                            cx.notify();
                        })))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let rows = this.material_rows(cx);
                            if let Some(m) = &mut this.ui.material_panel {
                                m.list_open = !m.list_open;
                                if m.list_open {
                                    let current = m.picked.as_ref().map(|p| p.name.clone());
                                    m.active = rows.iter().position(|r| r.as_ref().map(|e| e.name.clone()) == current).unwrap_or(0);
                                    m.search.update(cx, |s, cx| s.focus(window, cx));
                                }
                            }
                            cx.notify();
                        }))
                        .into_any_element()
            }));
            if list_open {
                let found = self.material_rows(cx);
                let n = found.len();
                let active = self.ui.material_panel.as_ref().map_or(0, |m| m.active);
                let rows: Vec<AnyElement> = found
                    .into_iter()
                    .enumerate()
                    .map(|(i, e)| {
                        let name = e.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "- None -".into());
                        let dens = e.as_ref().map(|e| e.density_text.clone()).unwrap_or_else(|| "0.000e+0 lb/in³".into());
                        // ui-select's highlight filter: every match of the search in bold.
                        let mut bold = Vec::new();
                        if !query.is_empty() {
                            let lower = name.to_lowercase();
                            let mut from = 0;
                            while let Some(at) = lower.get(from..).and_then(|t| t.find(&query)) {
                                let start = from + at;
                                if lower.len() == name.len() {
                                    bold.push((start..start + query.len(), HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() }));
                                }
                                from = start + query.len().max(1);
                            }
                        }
                        // Live: 44 px rows, 20 px in, #555; the active one #b2ddf6.
                        let row_name = name.clone();
                        crate::ui_script::mark(v_flex().id(SharedString::from(format!("mat-row-{i}"))), move || format!("list_row:{row_name}"))
                            .h(px(44.))
                            .flex_none()
                            .justify_center()
                            .px(px(20.))
                            .cursor_pointer()
                            .when(i == active, |d| d.bg(gpui_kit::rgb(0xb2ddf6)))
                            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                                if let Some(m) = this.ui.material_panel.as_mut().filter(|m| *h && m.active != i) {
                                    m.active = i;
                                    cx.notify();
                                }
                            }))
                            .child(div().text_size(px(13.33)).text_color(gpui_kit::rgb(0x555555)).child(StyledText::new(name).with_highlights(bold)))
                            // Live: <small> 11.67 px #555 at opacity .65.
                            .child(div().text_size(px(11.67)).text_color(gpui_kit::rgb(0x555555)).opacity(0.65).child(format!("Density: {dens}")))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_material_row(e.clone(), window, cx)))
                            .into_any_element()
                    })
                    .collect();
                // The list fits its rows, up to 200 px (live assign-material-04).
                let h = (n as f32 * 44. + 8.).min(200.);
                body = body.child(div().pl(px(3.)).pr(px(3.)).child(div().id("mat-list").h(px(h)).py(px(4.)).rounded(px(5.)).border_1().border_color(gpui_kit::rgb(0xd7d7d7)).bg(gpui_kit::rgb(0xffffff)).overflow_y_scroll().children(rows)));
            }
            match &picked {
                // Live (assign-material-03): hidden while the list is open.
                None if list_open => {}
                None => body = body.child(div().h(px(22.)).pl(px(2.)).flex().items_center().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(pal.text).child("No material assigned")),
                Some(e) => {
                    let vals: Vec<String> = std::iter::once(e.name.clone()).chain(std::iter::once(noshape_units::to_fixed(e.density / LB_IN3, 3).trim_end_matches('0').trim_end_matches('.').to_string())).chain(e.extra.iter().cloned()).collect();
                    for (i, f) in FIELDS.iter().enumerate() {
                        // (Clicked as fields by live material-library-property-fields.)
                        let value = crate::ui_script::mark(ro_value(vals.get(i).cloned().unwrap_or_default(), i > 0), move || format!("field:{f}"));
                        body = body.child(h_flex().pr(px(5.)).child(label(f)).child(value));
                    }
                }
            }
        }
        Some(
            v_flex()
                .id("material-panel")
                .debug_selector(|| "material-panel".into())
                .occlude()
                .child(crate::ui::panel_probe("ps-material"))
                .absolute()
                // Live (dom/dialog-assign-material*.txt): 280x368 in every
                // state, flush with the bottom of the graphics area.
                .left(px(40.))
                .bottom_0()
                .w(px(280.))
                .h(px(368.))
                .pb(px(12.))
                .bg(pal.dialog_bg)
                .shadow(vec![BoxShadow { color: hsla(0., 0., 0., 0.2), offset: point(px(0.), px(5.)), blur_radius: px(10.), spread_radius: px(0.), inset: false }])
                .text_color(pal.text)
                .child(
                    h_flex()
                        .h(px(29.))
                        .bg(pal.panel)
                        .border_b_1()
                        .border_color(pal.border)
                        .child(crate::ui::panel_title("ps-material", div().flex_1().pl(px(6.)).text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("Material")))
                        .child(
                            div()
                                .id("mat-ok")
                                .debug_selector(|| "mat-ok".into())
                                .size(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(pal.accept).when(!can_apply, crate::ui::disabled_accept)
                                .when(can_apply, |d| d.cursor_pointer())
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(crate::assets::icon("dialog-ok", 24., cx).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_material(cx))),
                        )
                        .child(
                            crate::ui_script::mark(div().id("mat-cancel"), || "button:cancel".into())
                                .size(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|d| d.bg(pal.panel_hover))
                                // Live (dom/dialog-assign-material): ✓ and ✗ are 24 px sprites, as in feature dialogs.
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::assets::icon("dialog-cancel", 24., cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.material_panel = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(h_flex().border_b_1().border_color(gpui_kit::rgb(0xeeeeee)).child(tab("mat-tab-lib", !custom && !variable, 0, cx)).child(tab("mat-tab-custom", custom, 1, cx)).child(tab("mat-tab-var", variable, 2, cx)))
                .child(div().id("mat-body").flex_1().min_h_0().overflow_y_scroll().child(body))
                // The dialog's help button at the bottom right (live 14 px, 4 px in).
                .child(div().absolute().right(px(4.)).bottom(px(4.)).size(px(14.)).rounded_full().flex().items_center().justify_center().text_size(px(11.)).font_weight(FontWeight::BOLD).child(crate::ui::glyph("help-dot", 15.6, crate::theme::help_dot(0xaaaaaa))))
                .into_any_element(),
        )
    }

    /// "+" › "Add material library": the picked library is added to the
    /// account and chosen in the select.
    fn open_add_material_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        crate::part_studio_hooks::open_add_material_library(
            move |lib, _, cx| {
                view.update(cx, |this, cx| {
                    let sources = this.material_sources(cx);
                    let i = match &lib {
                        None => sources.iter().position(|(s, _)| matches!(s, Source::Onshape)).unwrap_or(0),
                        Some(l) => sources.iter().position(|(s, _)| matches!(s, Source::Added(a) if a == l)).unwrap_or(0),
                    };
                    if let Some(m) = &mut this.ui.material_panel {
                        m.library = i;
                        m.picked = None;
                    }
                    cx.notify();
                })
            },
            window,
            cx,
        );
    }
}
