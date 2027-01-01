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
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::BodyId;

/// The Variable field's autofill key (`UiState::cell_completion`).
pub(super) const MATERIAL_VAR_KEY: &str = "material-variable";

/// lb/in³ → kg/m³.
const LB_IN3: f64 = 27_679.904_710_191;
/// psi → Pa.
const PSI: f64 = 6_894.757_293_168_361;

/// Property rows under the picker, in Onshape's order; Density and the strengths name their unit.
const FIELDS: [&str; 8] = ["Name", "Density", "Poisson's ratio", "Young's modulus", "Tensile yield strength", "Ultimate tensile strength", "Compressive yield strength", "Ultimate compressive strength"];

/// The document's Workspace units › Density and Pressure as the rows show them: (short name, SI per unit). Live2
/// pp467-probe-material-units, -units2 (12-16): "Density (kg/m³)", "Young's modulus (MPa)"; at most 3 decimals,
/// trailing zeros dropped, the units' display decimals ignored. The picker's rows too: "Density: 1.052e+3 g/L".
#[derive(Clone, Copy)]
struct RowUnits {
    density: (&'static str, f64),
    pressure: (&'static str, f64),
}

impl RowUnits {
    fn of(u: &noshape_units::UnitPrefs) -> Self {
        let density = match u.other_unit_name(3) {
            "Gram per cubic centimeter" => ("g/cm³", 1000.0),
            "Pound per cubic inch" => ("lb/in³", LB_IN3),
            "Pound per cubic foot" => ("lb/ft³", 16.018_463_373_960_14),
            "Gram per liter" => ("g/L", 1.0),
            "Gram per milliliter" => ("g/ml", 1000.0),
            _ => ("kg/m³", 1.0),
        };
        let pressure = match u.other_unit_name(7) {
            "Kilopascal" => ("kPa", 1e3),
            "Megapascal" => ("MPa", 1e6),
            "Pound per square inch" => ("psi", PSI),
            "Gigapascal" => ("GPa", 1e9),
            "Kilopound per square inch" => ("ksi", PSI * 1000.0),
            _ => ("Pa", 1.0),
        };
        RowUnits { density, pressure }
    }

    fn label(&self, i: usize) -> String {
        match i {
            1 => format!("{} ({})", FIELDS[1], self.density.0),
            3.. => format!("{} ({})", FIELDS[i], self.pressure.0),
            _ => FIELDS[i].to_string(),
        }
    }

    /// A picker row's density (none: "- None -"): 4 significant figures, the unit with a plain 3 ("6.567e+1 lb/ft3").
    fn density_text(&self, e: Option<&Entry>) -> String {
        let v = format!("{:.3e}", e.map_or(0.0, |e| e.density / self.density.1));
        let (m, exp) = v.split_once('e').unwrap_or((&v, "0"));
        format!("{m}e{:+} {}", exp.parse::<i32>().unwrap_or(0), self.density.0.replace('³', "3"))
    }

    /// A library material's rows: its name, density, Poisson's ratio and strengths (given in Pa).
    fn values(&self, e: &Entry) -> Vec<String> {
        let shown = |v: f64| noshape_units::to_fixed(v, 3).trim_end_matches('0').trim_end_matches('.').to_string();
        let stress = e.extra.iter().enumerate().map(|(i, v)| match v.parse::<f64>() {
            Ok(pa) if i > 0 => shown(pa / self.pressure.1),
            _ => v.clone(),
        });
        [e.name.clone(), shown(e.density / self.density.1)].into_iter().chain(stress).collect()
    }
}

/// A material of a library: name, category, density (kg/m³), the other
/// property values as shown.
#[derive(Clone, Debug)]
struct Entry {
    name: String,
    category: String,
    density: f64,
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
    rows: ScrollHandle,
    /// The library list is open.
    lib_open: bool,
    pub search: Entity<InputState>,
    /// Custom tab: one input per field.
    custom_fields: Vec<Entity<InputState>>,
    units: RowUnits,
    _subs: Vec<Subscription>,
}

/// The list fits its rows, up to 200 px (live assign-material-04); in the new look it ends over the help sign.
fn list_height(rows: usize) -> f32 {
    let row = f32::from(noshape_ui::lg(44.));
    (rows as f32 * row + noshape_ui::padded_side(8., 10.)).min(noshape_ui::padded_side(200., 4.5 * row + 8.))
}

impl MaterialPanel {
    /// Makes a row of the open list the active one and shows it.
    fn go(&mut self, row: usize) {
        self.active = row;
        self.rows.scroll_to_item(row);
    }

    /// The list of `count` rows opens with a row active, and shows it in its first frame.
    fn open_at(&mut self, row: usize, count: usize) {
        self.active = row;
        self.rows = ScrollHandle::new();
        let under = (row + 1) as f32 * f32::from(noshape_ui::lg(44.)) + noshape_ui::padded_side(8., 10.);
        self.rows.set_offset(point(px(0.), px((list_height(count) - under).min(0.))));
    }

    /// Closes the Library select's open list; whether it was open.
    pub(super) fn close_library_list(&mut self) -> bool {
        std::mem::take(&mut self.lib_open)
    }

    /// The Custom tab's focused field and its label (live material-custom-name-density: a labelled field).
    pub(super) fn focused_custom_field<'a>(&self, window: &Window, cx: &'a App) -> Option<(String, &'a InputState)> {
        self.custom_fields.iter().enumerate().find(|(_, e)| e.read(cx).focus_handle(cx).is_focused(window)).map(|(i, e)| (self.units.label(i), e.read(cx)))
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
    fn pick_library(&mut self, library: usize, cx: &mut Context<Self>) {
        if let Some(m) = &mut self.ui.material_panel {
            m.library = library;
            m.picked = None;
            m.lib_open = false;
        }
        cx.notify();
    }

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
            .map(|(n, c, _, kg_m3, extra)| Entry {
                name: n.to_string(),
                category: c.to_string(),
                density: *kg_m3,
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
                    m.go(0);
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
        let units = RowUnits::of(&self.doc.read(cx).session.doc.settings.units);
        self.ui.material_panel = Some(MaterialPanel { bodies, cp_cell: None, custom: false, variable: false, var_field, library, picked, list_open: false, active: 0, rows: ScrollHandle::new(), lib_open: false, search, custom_fields, units, _subs: subs });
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
            let d = m.custom_fields[1].read(cx).value().trim().parse::<f64>().unwrap_or(0.0) * m.units.density.1;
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
            self.edit_config("Edit configured properties", cx, |ps| {
                noshape_model::configured_properties::set_cell(ps, &part, row, "Material", &name);
                noshape_model::configured_properties::set_material_density(ps, &part, &name, density);
            });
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
            for (i, f) in m.custom_fields.iter().enumerate() {
                fields.push(json!({ "label": m.units.label(i), "kind": "input", "value": f.read(cx).value().to_string(), "readonly": false }));
            }
        } else {
            let library = self.material_sources(cx).into_iter().nth(m.library).map(|(_, n)| n).unwrap_or_default();
            fields.push(json!({ "label": "Library", "kind": "select", "value": library }));
            let picked = m.picked_name().unwrap_or_else(|| "- None -".to_string());
            fields.push(json!({ "label": "Material", "kind": "select", "value": picked, "open": m.is_list_open() }));
            if let Some(e) = &m.picked {
                for (i, v) in m.units.values(e).into_iter().enumerate() {
                    fields.push(json!({ "label": m.units.label(i), "kind": "input", "value": v, "readonly": true }));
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
                    let density = m.units.density_text(e.as_ref());
                    json!({ "name": name, "density": density, "active": i == m.active })
                })
                .collect();
            state["choices"] = json!(choices);
            state["search"] = json!(m.search.read(cx).value().to_string());
        }
        Some(state)
    }

    pub(super) fn render_material_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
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
        let (custom_fields, units) = (m.custom_fields.clone(), m.units);
        let can_apply = if variable { false } else if custom { !custom_fields[0].read(cx).value().trim().is_empty() } else { picked.is_some() };
        let label = |t: &str| div().flex_none().whitespace_nowrap().pl(noshape_ui::spaced(5.)).pt(noshape_ui::spaced(7.)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(16.)).text_color(noshape_ui::role::text_secondary()).child(t.to_string());
        // A field to fill in: its name beside it, all fields as wide in the new look.
        let entry = |name: &str, field: gpui_kit::AnyElement| {
            if !noshape_ui::floating() {
                return h_flex().pr(noshape_ui::spaced(5.)).child(label(name)).child(field);
            }
            let name = div().flex_1().min_w_0().truncate().text_color(noshape_ui::role::text_secondary()).child(name.to_string());
            h_flex().px(noshape_ui::spaced(5.)).h(px(noshape_ui::setting_row(26.))).gap(px(noshape_ui::row_gap(0.))).child(name).child(div().flex().flex_none().w(px(noshape_ui::t().dimension.left)).child(field))
        };
        // Live (assign-material-05): the name left, the numbers right-aligned.
        let ro_value = |v: String, right: bool| div().flex_1().h(noshape_ui::md(26.)).pt(noshape_ui::spaced(5.)).px(noshape_ui::spaced(3.)).flex().when(right, |d| d.justify_end()).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).border_b_1().border_color(noshape_ui::seam(noshape_ui::role::border_subtle())).child(v);
        // 0 Library, 1 Custom, 2 Variable (live: 93 x 32 each).
        let tab = |id: &'static str, on: bool, which: u8, cx: &mut Context<Self>| {
            let name = ["Library", "Custom", "Variable"][usize::from(which)];
            crate::ui_script::mark(div().id(id).debug_selector(move || id.to_string()), move || format!("tab:{name}"))
                .flex_1()
                .h(noshape_ui::md(32.))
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
            let input = crate::ui_script::mark(div().relative().flex_1().border_1().map(noshape_ui::setting_box).border_color(noshape_ui::role::danger_outline()), || "field:Variable".into()).children(var_list);
            body = body.child(entry("Variable", gpui_kit::base::input::input_frame(input.child(Input::new(&var_field).text_size(noshape_ui::text_step(13.33)).appearance(false))).into_any_element()));
        } else if custom {
            for (i, st) in custom_fields.iter().enumerate() {
                // (`{"field": "Name"}`, `{"field": "Density (lb/in³)"}`: live material-custom-name-density.)
                let f = units.label(i);
                let name = f.clone();
                let field = div().flex_1().map(|d| if noshape_ui::floating() { noshape_ui::setting_box(d.border_1()) } else { d.border_b_1().border_color(noshape_ui::role::border_subtle()) });
                let input = crate::ui_script::mark(field, move || format!("field:{f}"));
                body = body.child(entry(&name, gpui_kit::base::input::input_frame(input.child(Input::new(st).text_size(noshape_ui::text_step(13.33)).appearance(false))).into_any_element()));
            }
        } else {
            // Library select and "+" (Add material library…).
            body = body.child(
                h_flex()
                    .pl(px(noshape_ui::padded_side(3., 5.)))
                    .pr(px(noshape_ui::padded_side(4., 5.)))
                    .py(px(noshape_ui::padded_side(3., 4.)))
                    .joined()
                    .gap(px(noshape_ui::row_gap(1.)))
                    .child(
                        if noshape_ui::floating() {
                            let view = cx.entity();
                            let field = crate::os_ui::select_field_user_from("matlib-select", libraries.clone(), usize::from(crate::material_libraries::onshape_listed()), library, move |i, _, cx| view.update(cx, |this, cx| this.pick_library(i, cx)));
                            crate::ui_script::mark(div().flex_1().min_w_0(), || "dropdown:Library".into()).child(field).into_any_element()
                        } else {
                            crate::ui_script::mark(div().id("matlib-select"), || "dropdown:Library".into())
                                .flex_1()
                                .h(noshape_ui::md(32.))
                                .px(px(noshape_ui::padded_side(5., noshape_ui::t().space.md - noshape_ui::t().size.border)))
                                .flex()
                                .items_center()
                                .border_1()
                                .border_color(noshape_ui::role::border_subtle())
                                .map(noshape_ui::input_box)
                                .map(|d| noshape_ui::answering(d, lib_open))
                                .text_size(noshape_ui::text_step(13.33))
                                .child(div().flex_1().truncate().child(libraries.get(library).cloned().unwrap_or_default()))
                                // Live (assign-material-01): a native select's 8 x 6 #777 arrow.
                                .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark()))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    if let Some(m) = &mut this.ui.material_panel {
                                        m.lib_open = !m.lib_open;
                                    }
                                    cx.notify();
                                }))
                                .into_any_element()
                        },
                    )
                    .child(
                        div()
                            .id("matlib-add")
                            .w(noshape_ui::md(36.))
                            .h(noshape_ui::md(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(noshape_ui::corner(3.5))
                            .border_1()
                            .border_color(noshape_ui::role::border_control())
                            .cursor_pointer()
                            // Live (dom/dialog-assign-material): svg-icon-add-button, a 12 px "+" (2 px, #333).
                            .map(|d| noshape_ui::pane_push(d, true))
                            .child(crate::assets::icon("add-button", 20., cx))
                            .tooltip(crate::ui::tooltip("Add material library…"))
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_add_material_library(window, cx))),
                    ),
            );
            if lib_open {
                let lib_items = libraries.iter().enumerate().map(|(i, n)| {
                    div()
                        .id(SharedString::from(format!("matlib-{i}")))
                        .px(noshape_ui::field_side(6.))
                        .py(noshape_ui::spaced(2.))
                        .text_size(noshape_ui::text_step(13.33))
                        .cursor_pointer()
                        .map(|d| noshape_ui::page_option(d, false, noshape_ui::role::part_studio_criterion(), noshape_ui::role::text_on_accent()))
                        .child(n.clone())
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.pick_library(i, cx)))
                });
                body = body.child(v_flex().mx(px(noshape_ui::padded_side(3., 5.))).border_1().border_color(noshape_ui::role::border_tick_off()).bg(noshape_ui::role::surface_panel()).children(lib_items));
            }
            // The picker: "- None -" or the material, a caret. Open, it becomes
            // the search field (live assign-material-03: 34 px, blue border).
            body = body.child(div().pl(px(noshape_ui::padded_side(2., 5.))).pr(px(noshape_ui::padded_side(4., 5.))).pt(px(noshape_ui::padded_side(2., 4.))).pb(px(noshape_ui::padded_side(1., 4.))).child(if list_open {
                // ui-select keys: ↑/↓ move the active row, Enter picks it, Esc
                // closes the list; the search input's ✕ (type=search) clears.
                let s2 = search.clone();
                h_flex()
                    .id("mat-search")
                    .h(noshape_ui::item_height(34.))
                    .pl(px(noshape_ui::padded_side(8., noshape_ui::t().space.md - noshape_ui::t().size.border)))
                    .pr(noshape_ui::spaced(6.))
                    .border_1()
                    .border_color(noshape_ui::role::accent_fill())
                    .text_size(noshape_ui::text_step(14.))
                    .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        let rows = this.material_rows(cx);
                        let Some(m) = &mut this.ui.material_panel else { return };
                        match ev.keystroke.key.as_str() {
                            "down" => m.go((m.active + 1).min(rows.len().saturating_sub(1))),
                            "up" => m.go(m.active.saturating_sub(1)),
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
                    .map(noshape_ui::input_box)
                    .child(div().flex_1().child(Input::new(&search).text_size(px(noshape_ui::padded_side(14., noshape_ui::t().font.size.body))).appearance(false).px(px(noshape_ui::padded_side(10., 0.)))))
                    .when(!query.is_empty(), |d| {
                        d.child(
                            div()
                                .id("mat-search-clear")
                                .cursor_pointer()
                                .map(|d| if noshape_ui::floating() { crate::os_ui::field_x(d, noshape_ui::t().size.border, f32::from(noshape_ui::spaced(6.))) } else { d.child(crate::ui::glyph("close", 12., noshape_ui::role::accent_fill())) })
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
                        .h(noshape_ui::item_height(34.))
                        .pl(noshape_ui::spaced(11.))
                        .pr(noshape_ui::spaced(10.))
                        .border_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .map(noshape_ui::input_box)
                        .map(|d| noshape_ui::answering(d, false))
                        .cursor_pointer()
                        // Live's select box is also "Select box activate" (mp410-material s5: a click opens the list, the
                        // search keeps the keyboard).
                        .child(crate::ui_script::mark(div().flex_1().truncate().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()), || "button:Select box activate".into()).child(picked.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "- None -".into())))
                        // Live (assign-material-01): Onshape's 8 x 4 select caret, as in os_select.
                        .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()))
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
                                    m.open_at(rows.iter().position(|r| r.as_ref().map(|e| e.name.clone()) == current).unwrap_or(0), rows.len());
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
                let (active, scroll) = self.ui.material_panel.as_ref().map(|m| (m.active, m.rows.clone())).unwrap_or_default();
                let rows: Vec<AnyElement> = found
                    .into_iter()
                    .enumerate()
                    .map(|(i, e)| {
                        let name = e.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| "- None -".into());
                        let dens = units.density_text(e.as_ref());
                        // ui-select's highlight filter: every match of the search in bold.
                        let mut bold = Vec::new();
                        if !query.is_empty() {
                            let lower = name.to_lowercase();
                            let mut from = 0;
                            while let Some(at) = lower.get(from..).and_then(|t| t.find(&query)) {
                                let start = from + at;
                                if lower.len() == name.len() {
                                    bold.push((start..start + query.len(), HighlightStyle { font_weight: Some(noshape_ui::bold()), ..Default::default() }));
                                }
                                from = start + query.len().max(1);
                            }
                        }
                        // Live: 44 px rows, 20 px in, #555; the active one #b2ddf6.
                        let row_name = name.clone();
                        crate::ui_script::mark(v_flex().id(SharedString::from(format!("mat-row-{i}"))).debug_selector(move || format!("mat-row-{i}")), move || format!("list_row:{row_name}"))
                            .h(noshape_ui::lg(44.))
                            .flex_none()
                            .justify_center()
                            .px(px(noshape_ui::padded_side(20., 12.)))
                            .map(noshape_ui::list_item)
                            .cursor_pointer()
                            .when(i == active, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
                            .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                                if let Some(m) = this.ui.material_panel.as_mut().filter(|m| *h && m.active != i) {
                                    m.active = i;
                                    cx.notify();
                                }
                            }))
                            .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).child(StyledText::new(name).with_highlights(bold)))
                            // Live: <small> 11.67 px #555 at opacity .65.
                            .child(div().text_size(noshape_ui::text_step(11.67)).text_color(noshape_ui::role::text_label()).opacity(noshape_ui::muted(0.65)).child(format!("Density: {dens}")))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_material_row(e.clone(), window, cx)))
                            .into_any_element()
                    })
                    .collect();
                let h = list_height(n);
                body = body.child(div().px(px(noshape_ui::padded_side(3., 5.))).child(div().id("mat-list").debug_selector(|| "mat-list".into()).h(px(h)).py(noshape_ui::spaced(4.)).rounded(noshape_ui::corner(5.)).border_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::page_frame).bg(noshape_ui::role::surface_panel()).overflow_y_scroll().track_scroll(&scroll).children(rows)));
            }
            match &picked {
                // Live (assign-material-03): hidden while the list is open.
                None if list_open => {}
                None => body = body.child(div().ml(noshape_ui::text_inset()).h(noshape_ui::text_line(22.)).pl(px(noshape_ui::padded_side(2., 5.))).flex().items_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child("No material assigned")),
                Some(e) => {
                    for (i, v) in units.values(e).into_iter().enumerate() {
                        // (Clicked as fields by live material-library-property-fields.)
                        let f = units.label(i);
                        let row = h_flex().pr(noshape_ui::spaced(5.)).child(label(&f));
                        let value = crate::ui_script::mark(ro_value(v, i > 0), move || format!("field:{f}"));
                        body = body.child(row.child(value));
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
                .left(noshape_ui::spaced(40.))
                .bottom_0()
                .map(|d| noshape_ui::padded(d, if noshape_ui::floating() { 288. } else { 280. }, 5.))
                .h(noshape_ui::form_height(339.))
                .pb(noshape_ui::spaced(12.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 5.)
                        .child(crate::ui::panel_title("ps-material", noshape_ui::form_title(div()).child("Material")))
                        .child(
                            div()
                                .id("mat-ok")
                                .debug_selector(|| "mat-ok".into())
                                .map(|d| noshape_ui::accept_box(d, !can_apply, false))
                                .when(can_apply, |d| d.cursor_pointer())
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_material(cx))),
                        )
                        .child(
                            crate::ui_script::mark(div().id("mat-cancel"), || "button:cancel".into())
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                // Live (dom/dialog-assign-material): ✓ and ✗ are 24 px sprites, as in feature dialogs.
                                .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.material_panel = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(h_flex().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).map(|d| noshape_ui::first_tabs(d, 5., px(0.))).child(tab("mat-tab-lib", !custom && !variable, 0, cx)).child(tab("mat-tab-custom", custom, 1, cx)).child(tab("mat-tab-var", variable, 2, cx)))
                .child(div().id("mat-body").flex_1().min_h_0().overflow_y_scroll().child(body))
                // The dialog's help button at the bottom right (live 14 px, 4 px in).
                .child(div().absolute().right(px(noshape_ui::side_room(4.))).bottom(px(noshape_ui::side_room(4.))).child(crate::ui::help_mark("Materials", noshape_ui::role::icon_help_faint())))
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

#[cfg(test)]
mod tests {
    use super::{Entry, ONSHAPE_MATERIALS, RowUnits};

    /// Live2 pp467-probe-material-units (12-16): ABS's rows under four Workspace units.
    #[test]
    fn material_rows_follow_the_workspace_density_and_pressure_units() {
        let (n, c, _, kg_m3, extra) = ONSHAPE_MATERIALS.iter().find(|m| m.0 == "ABS").copied().unwrap();
        let abs = Entry { name: n.into(), category: c.into(), density: kg_m3, extra: extra.map(str::to_string) };
        let rows = |density: u8, pressure: u8, decimals: u8| {
            let mut u = noshape_units::UnitPrefs::default();
            (u.other[3], u.other[7]) = ((density, 3), (pressure, decimals));
            let r = RowUnits::of(&u);
            r.values(&abs).into_iter().enumerate().skip(1).take(4).map(|(i, v)| format!("{} {v}", r.label(i))).collect::<Vec<_>>()
        };
        assert_eq!(rows(2, 3, 3), ["Density (lb/in³) 0.038", "Poisson's ratio 0.364", "Young's modulus (psi) 335037.174", "Tensile yield strength (psi) 6497.691"]);
        assert_eq!(rows(2, 3, 1), rows(2, 3, 3), "the display decimals are ignored");
        assert_eq!(rows(2, 0, 3), ["Density (lb/in³) 0.038", "Poisson's ratio 0.364", "Young's modulus (Pa) 2310000000", "Tensile yield strength (Pa) 44800000"]);
        assert_eq!(rows(0, 0, 3)[0], "Density (kg/m³) 1052");
        assert_eq!(rows(0, 2, 3)[2..], ["Young's modulus (MPa) 2310", "Tensile yield strength (MPa) 44.8"]);
        // -units2: the other units.
        assert_eq!(rows(4, 1, 3)[..], ["Density (g/L) 1052", "Poisson's ratio 0.364", "Young's modulus (kPa) 2310000", "Tensile yield strength (kPa) 44800"]);
        assert_eq!(rows(3, 4, 3)[..], ["Density (lb/ft³) 65.674", "Poisson's ratio 0.364", "Young's modulus (GPa) 2.31", "Tensile yield strength (GPa) 0.045"]);
        assert_eq!(rows(2, 5, 3)[2..], ["Young's modulus (ksi) 335.037", "Tensile yield strength (ksi) 6.498"]);
    }

    /// Live2 pp467-probe-material-units2: the picker's rows follow the Density unit, "- None -" reads 0.
    #[test]
    fn picker_rows_write_the_density_unit_with_a_plain_3() {
        let (n, c, _, kg_m3, extra) = ONSHAPE_MATERIALS.iter().find(|m| m.0 == "ABS").copied().unwrap();
        let abs = Entry { name: n.into(), category: c.into(), density: kg_m3, extra: extra.map(str::to_string) };
        let text = |density: u8, e: Option<&Entry>| {
            let mut u = noshape_units::UnitPrefs::default();
            u.other[3] = (density, 3);
            RowUnits::of(&u).density_text(e)
        };
        let all = [1, 3, 4, 5, 2].map(|d| text(d, Some(&abs)));
        assert_eq!(all, ["1.052e+0 g/cm3", "6.567e+1 lb/ft3", "1.052e+3 g/L", "1.052e+0 g/ml", "3.801e-2 lb/in3"]);
        assert_eq!(text(2, None), "0.000e+0 lb/in3");
    }
}
