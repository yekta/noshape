//! The assembly's bottom-right Analysis tools menu and Mass properties
//! dialog (help View__analysis_tools, View__mass_properties_tool,
//! View__interference_detection; live part-studio/80–82, analysis/03,
//! dom/dialog-mass-properties.txt, menu-analysis-tools.txt).
//!
//! Analysis tools in an assembly has three items (live assembly/734):
//! Interference detection…, Zebra stripes…, Reflection analysis…. Mass and
//! section properties is the 440 px dialog for the parts of the instances
//! to measure where they sit in the assembly (live 737–739).

use super::*;
use gpui_kit::component::input::InputEvent;
use serde_json::json;
use noshape_model::assembly::analysis::{AssemblyMass, PartOverrides, face_section_properties};
use noshape_model::assembly::eval::InstancePath;

/// The Mass dialog's job: (selected instances, the result's address, the parts' densities and centre / inertia overrides,
/// variance shown).
pub type AsmMassKey = (Vec<InstanceId>, usize, Densities, Overrides, bool);
/// The parts' centre of mass and inertia overrides, in path order.
pub type Overrides = Vec<((InstancePath, BodyId), PartOverrides)>;
/// Each part occurrence's density (kg/m³; None: no material).
pub type Densities = std::collections::BTreeMap<(InstancePath, BodyId), Option<f64>>;
/// Its face section job: (the picked faces, the result's address).
pub type AsmSectionKey = (Vec<(InstancePath, Reference)>, Option<MateConnectorRef>, usize);
/// Its value: the mass properties and the variance.
pub type AsmMassValue = (Option<AssemblyMass>, Option<noshape_model::regen::measure::MassProperties>);
// Shared with the Part Studio's Mass properties (noshape-app-core).
pub use crate::properties_dialog::{mass_number as number, mass_unit};

/// The warning bubble's text while a measured part has no material (live part-studio/82).
pub const NO_MATERIAL: &str = "One or more parts do not have a material defined.";

/// Mass properties dialog state.
pub struct AsmMassUi {
    /// Face tab (else Part).
    pub faces: bool,
    /// Faces to measure (Face tab; picked in the graphics area).
    pub face_picks: Vec<(InstancePath, Reference)>,
    /// "Mate connector for reference frame": the field takes picks, and the
    /// connector picked (the moments are then about it; help).
    pub connector_active: bool,
    pub reference: Option<MateConnectorRef>,
    /// The "material not defined" warning was dismissed.
    pub warning_closed: bool,
    /// That warning is shown (set as the dialog is drawn): the page's message.
    pub warning_shown: bool,
    /// The assembly's Mass ☑ Override (top-level row) and its field.
    pub override_on: bool,
    pub override_input: Entity<InputState>,
    _override_sub: Subscription,
    /// Show calculation variance, and the bounds last computed (by the
    /// instances and the assembly result: two more integrations a part).
    pub variance: bool,
}

/// The analysis tools of an assembly, in menu order (live assembly/734).
const ANALYSIS_TOOLS: [&str; 3] = ["Interference detection…", "Zebra stripes…", "Reflection analysis…"];

impl AssemblyView {
    /// "Show analysis tools": the context-menu-style list (live analysis/03,
    /// 157 px, 22 px rows) anchored at the button.
    pub(super) fn open_analysis_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            m = m.list_no_icons();
            for (k, label) in ANALYSIS_TOOLS.iter().enumerate() {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(*label).on_click(move |_, window, cx| v.update(cx, |this, cx| this.run_analysis_tool(k, window, cx))));
            }
            m
        });
        crate::os_menu::open_anchored(at, Anchor::BottomRight, menu, window, cx);
    }

    fn run_analysis_tool(&mut self, k: usize, window: &mut Window, cx: &mut Context<Self>) {
        match k {
            0 => self.open_interference(cx),
            1 => {
                self.close_reflection(false, cx);
                self.open_zebra(window, cx);
            }
            _ => {
                self.close_zebra(false, cx);
                self.open_reflection(window, cx);
            }
        }
    }

    /// "Display mass and section properties" toggles the dialog; the Mass
    /// Override starts from the assembly's stored one (live 720–730).
    pub(super) fn toggle_mass(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.mass.take().is_none() {
            let stored = self.assembly(cx).and_then(|a| a.properties.mass_override);
            let (sym, factor) = mass_unit(&self.units(cx));
            let text = stored.map(|m| format!("{} {sym}", number(m * factor))).unwrap_or_default();
            let override_input = cx.new(|cx| InputState::new(window, cx).default_value(text));
            // Typing (and Enter) re-evaluates the values with the new mass.
            let sub = cx.subscribe_in(&override_input, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change | InputEvent::PressEnter { .. }) {
                    cx.notify();
                }
            });
            self.ui.mass = Some(AsmMassUi { faces: false, face_picks: Vec::new(), connector_active: false, reference: None, warning_closed: false, warning_shown: false, override_on: stored.is_some(), override_input, _override_sub: sub, variance: false });
        }
        cx.notify();
    }

    /// The Face tab takes face picks from the graphics area (not while the
    /// reference connector field is active).
    pub(super) fn mass_face_picking(&self) -> bool {
        self.ui.mass.as_ref().is_some_and(|m| m.faces && !m.connector_active)
    }

    /// The reference connector field is waiting for a mate connector pick.
    pub(super) fn mass_connector_picking(&self) -> bool {
        self.ui.mass.as_ref().is_some_and(|m| m.connector_active)
    }

    /// A mate connector picked for the reference frame.
    pub(super) fn mass_set_reference(&mut self, c: MateConnectorRef, cx: &mut Context<Self>) -> bool {
        let Some(m) = self.ui.mass.as_mut().filter(|m| m.connector_active) else { return false };
        m.reference = Some(c);
        m.connector_active = false;
        cx.notify();
        true
    }

    /// A face clicked while the Face tab is shown: added (again: removed).
    pub(super) fn mass_pick_face(&mut self, t: AsmPickTarget, cx: &mut Context<Self>) {
        let Some(m) = &mut self.ui.mass else { return };
        if !matches!(t.reference, Reference::Face(_)) {
            return;
        }
        let key = (t.path.clone(), t.reference.clone());
        match m.face_picks.iter().position(|k| *k == key) {
            Some(i) => {
                m.face_picks.remove(i);
            }
            None => m.face_picks.push(key),
        }
        self.refresh_scene(false, cx);
        cx.notify();
    }

    /// The Face tab's picks, drawn selected.
    pub(super) fn mass_picked_faces(&self) -> Vec<(InstancePath, Reference)> {
        self.ui.mass.as_ref().filter(|m| m.faces).map(|m| m.face_picks.clone()).unwrap_or_default()
    }

    /// Computed mass of the whole assembly (kg), for its Properties….
    /// The whole assembly's mass in the document's mass unit, worked out off the UI thread (the top row's Properties…).
    pub(super) fn assembly_total_mass_later(&self, cx: &App) -> Task<Option<String>> {
        self.mass_within_later(Vec::new(), cx)
    }

    /// The mass of the instance at `path` (everything when empty), as text in the document's unit.
    pub(super) fn mass_within_later(&self, path: Vec<InstanceId>, cx: &App) -> Task<Option<String>> {
        let doc = &self.doc.read(cx).session.doc;
        // Mass overrides count (a part's, a subassembly's), as Onshape weighs them.
        let densities = self.assembly(cx).map(|a| noshape_model::assembly::analysis::part_densities(doc, a, &self.result)).unwrap_or_default();
        let (result, units) = (self.result.clone(), doc.settings.units);
        cx.background_spawn(async move {
            let density = |o: &noshape_model::assembly::eval::PartOccurrence| densities.get(&(o.path.clone(), o.body.clone())).copied().flatten();
            let m = noshape_model::assembly::analysis::mass_within(&result, &path, &density)?;
            Some(crate::properties_dialog::mass_text(&units, m))
        })
    }

    /// The overriding mass being typed (kg): with a unit as written, else in
    /// the user's mass unit.
    fn typed_mass(&self, cx: &App) -> Option<f64> {
        let ui = self.ui.mass.as_ref().filter(|m| m.override_on)?;
        let text = ui.override_input.read(cx).value().to_string();
        if text.chars().any(|c| c.is_ascii_alphabetic()) {
            crate::properties_dialog::parse_mass(&text)
        } else {
            let (_, factor) = mass_unit(&self.units(cx));
            text.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v / factor)
        }
    }

    /// ✓: store the assembly's Mass override (or clear it) and close.
    fn accept_mass(&mut self, cx: &mut Context<Self>) {
        let value = self.typed_mass(cx);
        let on = self.ui.mass.as_ref().is_some_and(|m| m.override_on);
        let stored = self.assembly(cx).and_then(|a| a.properties.mass_override);
        let new = if on { value.or(stored) } else { None };
        if new != stored {
            self.edit("Properties : Mass", cx, |a| a.properties.mass_override = new);
        }
        self.ui.mass = None;
        cx.notify();
    }

    /// Show calculation variance: the bounds of the selected instances'
    /// values, computed once per selection and assembly result.
    /// The selected instances' mass properties (and, shown, their variance) worked out off the UI thread, once per
    /// selection, result and densities: `None` while under way.
    fn assembly_mass_in_background(&mut self, variance: bool, cx: &mut Context<Self>) -> Option<AsmMassValue> {
        let (densities, overrides): (Densities, Overrides) = {
            let doc = &self.doc.read(cx).session.doc;
            let densities = self.assembly(cx).map(|a| noshape_model::assembly::analysis::part_densities(doc, a, &self.result).into_iter().collect()).unwrap_or_default();
            let mut overrides: Vec<_> = noshape_model::assembly::analysis::part_overrides(doc, &self.result).into_iter().collect();
            overrides.sort_by(|a, b| a.0.cmp(&b.0));
            (densities, overrides)
        };
        let key = (self.selected.clone(), Arc::as_ptr(&self.result) as usize, densities.clone(), overrides.clone(), variance);
        let (result, selected) = (self.result.clone(), self.selected.clone());
        crate::bg_job::bg_job(
            self,
            |v| &mut v.ui.mass_job,
            key,
            move || {
                let density = |o: &noshape_model::assembly::eval::PartOccurrence| densities.get(&(o.path.clone(), o.body.clone())).copied().flatten();
                let own = |o: &noshape_model::assembly::eval::PartOccurrence| overrides.iter().find(|(k, _)| k.0 == o.path && k.1 == o.body).map(|(_, v)| *v).unwrap_or_default();
                let mass = noshape_model::assembly::analysis::assembly_mass_properties_with(&result, &selected, &density, &own);
                let var = if variance { noshape_model::assembly::analysis::assembly_mass_variance(&result, &selected, &density) } else { None };
                (mass, var)
            },
            cx,
        )
    }

    /// The 440 px "Mass and section properties" dialog in the feature-dialog
    /// place, plus Onshape's warning bubble when a part has no material.
    pub(super) fn render_mass_dialog(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(ui) = &self.ui.mass else { return vec![] };
        let (faces, warning_closed, override_on, override_input) = (ui.faces, ui.warning_closed, ui.override_on, ui.override_input.clone());
        let units = self.units(cx);
        // Off the UI thread (big imported parts take seconds): the values blank until they arrive.
        let variance_on = self.ui.mass.as_ref().is_some_and(|m| m.variance);
        let (mass, var) = if faces || self.selected.is_empty() { (None, None) } else { self.assembly_mass_in_background(variance_on, cx).unwrap_or((None, None)) };
        // The top-level row selects every instance: the field then holds the
        // assembly itself (live 739), whose Mass can be overridden.
        let top_level = self.assembly(cx).is_some_and(|a| !self.selected.is_empty() && a.instances.iter().filter(|i| a.generated_by(i.id).is_none()).all(|i| self.selected.contains(&i.id)));
        let face_picks = self.ui.mass.as_ref().map(|m| m.face_picks.clone()).unwrap_or_default();
        let (connector_active, reference) = self.ui.mass.as_ref().map(|m| (m.connector_active, m.reference.clone())).unwrap_or((false, None));
        let reference_frame = reference.as_ref().and_then(|r| self.result.connector_world(r, &units));
        let names: Vec<String> = if faces {
            face_picks.iter().map(|(path, _)| format!("Face of {}", self.result.node(path).map(|n| n.name.clone()).unwrap_or_default())).collect()
        } else if top_level {
            self.doc.read(cx).session.doc.tab(self.tab).map(|t| vec![t.name.clone()]).unwrap_or_default()
        } else {
            self.selected.iter().filter_map(|id| self.assembly(cx).and_then(|a| a.instance(*id)).map(|i| i.name.clone())).collect()
        };
        let (mass_sym, mass_factor) = mass_unit(&units);
        let len_sym = units.length.symbol();
        let in_units = |x: f64, dim: noshape_units::Dim| number(x / units.si_factor(dim));
        let missing = mass.as_ref().is_some_and(|m| !m.without_material.is_empty());
        // Mass ☑ Override (top-level assembly only): the typed mass replaces
        // the computed one and scales the inertia; the toast goes (live 720–730).
        let overriding = top_level && override_on;
        let computed_mass = mass.as_ref().and_then(|m| m.props.mass);
        let typed = if overriding { self.typed_mass(cx).or(self.assembly(cx).and_then(|a| a.properties.mass_override)) } else { None };
        let scale = match (typed, computed_mass) {
            (Some(t), Some(c)) if c > 0.0 => t / c,
            _ => 1.0,
        };
        let stored = self.assembly(cx).and_then(|a| a.properties.mass_override).is_some();
        let can_accept = top_level && (overriding || stored);
        // Show calculation variance (live skasm G31): "41032.079 mm³ ± 2.100e+0
        // mm³" after each value, the inertia cells without a unit.
        let with_pm = |text: String, bound: Option<f64>| match bound {
            Some(b) if !text.is_empty() => match text.split_once(' ') {
                Some((_, unit)) => format!("{text} {} {unit}", crate::quantity_field::plus_minus(b)),
                None => format!("{text} {}", crate::quantity_field::plus_minus(b)),
            },
            _ => text,
        };
        let side = noshape_ui::measure_side;
        let tab = |id: &'static str, label: &'static str, on_faces: bool, cx: &mut Context<Self>| {
            let on = faces == on_faces;
            div()
                .id(id)
                .map(|d| noshape_ui::measure_tab(d, on, label))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(m) = &mut this.ui.mass {
                        m.faces = on_faces;
                    }
                    cx.notify();
                }))
        };
        // Onshape's selection box; parts without a material listed in red.
        let field = |label: &str, items: Vec<String>, active: bool, invalid: bool| {
            let empty = items.is_empty();
            // Live dom dialog-mass-properties: 5 px above each query field.
            noshape_ui::measure_picks(active)
                .mt(noshape_ui::spaced(5.))
                .mb(px(0.))
                .child(noshape_ui::measure_picks_name(empty).when(!noshape_ui::floating(), |d| d.h_auto()).when(empty && !noshape_ui::floating(), |d| d.pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(5.)).line_height(noshape_ui::text_line(13.33))).child(label.to_string()))
                .children(items.into_iter().map(|t| noshape_ui::measure_pick(div(), 0).when(!noshape_ui::floating(), |d| d.pr(noshape_ui::spaced(6.))).when(invalid, |d| d.text_color(noshape_ui::role::danger_text())).child(div().flex_1().truncate().child(t)).child(div().px(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(16.67)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::take_sign))))
        };
        let value = |v: String| noshape_ui::measure_result(div().flex_1().mr(side(5.))).text_color(noshape_ui::role::text_primary()).child(v);
        let value_row = |label: &'static str, v: String| h_flex().h(noshape_ui::measure_tall(28.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).pr(noshape_ui::spaced(5.)).child(label)).child(value(v));
        // Override: a greyed box (live 737–738), white for the assembly's Mass (739).
        // Greyed ones only show the tooltip "Override" (live 728).
        let override_check = |id: &'static str, enabled: bool| {
            if noshape_ui::switches() {
                let state = if enabled { noshape_ui::State::Idle } else { noshape_ui::State::Disabled };
                return noshape_ui::toggle_inline(noshape_ui::toggle(id, "Override", false, false, state)).when(!enabled, |d| d.tooltip(crate::ui::tooltip("Override")));
            }
            h_flex()
                .id(id)
                .h(noshape_ui::measure_tall(27.))
                .pl(noshape_ui::spaced(4.))
                .gap(noshape_ui::check_gap(4.))
                .text_size(noshape_ui::measure_text())
                .text_color(noshape_ui::role::text_secondary())
                .when(!enabled, |d| d.tooltip(crate::ui::tooltip("Override")))
                .child(div().size(noshape_ui::glyph_step(12.)).rounded(noshape_ui::corner(3.)).when(enabled, |d| d.bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::text_quiet())).when(!enabled, |d| d.bg(noshape_ui::role::border_strong())).map(|d| if enabled { noshape_ui::check_frame(d, false) } else { noshape_ui::check_locked(d, false) }))
                .child("Override")
        };
        // Live 737: a grey letter (14 px) with the axis-coloured arrow.
        let axis = |k: usize, l: &'static str, c: Rgba, glyph: &'static str| {
            let cell = h_flex().gap(noshape_ui::measure_axis_gap(1.));
            if noshape_ui::floating() {
                let (name, color) = noshape_ui::measure_axis(k);
                let start = noshape_ui::measure_text_side(5.);
                return cell.w(start + noshape_ui::text_width(25.) + noshape_ui::measure_axis_gap(1.)).pl(start).child(name).child(crate::ui::glyph(["axis-arrow-x", "axis-arrow-y", "axis-arrow-z"][k], 14., color));
            }
            cell.w(noshape_ui::text_width(30.)).pl(noshape_ui::spaced(5.)).child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_hint()).child(l)).child(div().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold()).text_color(c).child(glyph))
        };
        let reference_names: Vec<String> = reference.iter().map(|r| format!("Mate connector of {}", self.result.node(&std::iter::once(r.instance).chain(r.path.iter().copied()).collect::<Vec<_>>()).map(|n| n.name.clone()).unwrap_or_default())).collect();
        // As live's recorder reads the dialog (ui-parity mass-properties-asm-two-instances).
        let mut state_fields = vec![
            json!({ "label": if faces { "Faces to measure" } else { "Instances to measure" }, "kind": "query", "items": names.clone(), "active": !connector_active, "state": "ok" }),
            json!({ "label": "Mate connector for reference frame", "kind": "query", "items": reference_names, "active": connector_active, "state": "ok" }),
            json!({ "label": "Show calculation variance", "kind": "boolean", "checked": variance_on, "state": "ok" }),
        ];
        let mut body = v_flex().shares_rows().w_full().child(noshape_ui::measure_tabs([tab("amass-tab-part", "Part", false, cx), tab("amass-tab-face", "Face", true, cx)]));
        body = body
            .child(field(if faces { "Faces to measure" } else { "Instances to measure" }, names, !connector_active, missing).id("amass-measure").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(m) = &mut this.ui.mass {
                    m.connector_active = false;
                }
                cx.notify();
            })))
            .child(field("Mate connector for reference frame", reference_names, connector_active, false).id("amass-reference").on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(m) = &mut this.ui.mass {
                    m.connector_active = true;
                }
                cx.notify();
            })))
            .child(noshape_ui::measure_toggle(div(), None).mt(noshape_ui::spaced(8.)).child(crate::ui::os_checkbox("amass-variance", "Show calculation variance", variance_on).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(m) = &mut this.ui.mass {
                    m.variance = !m.variance;
                }
                cx.notify();
            }))));
        // Face tab (live 851–854): Surface area, Perimeter, the 2×2 area
        // moments and the polar moment (mm⁴), no Override boxes; blank with a
        // red title while the faces aren't coplanar.
        let section = if faces && !face_picks.is_empty() {
            let (result, picks, frame) = (self.result.clone(), face_picks.clone(), reference_frame);
            let key = (face_picks.clone(), reference.clone(), Arc::as_ptr(&self.result) as usize);
            crate::bg_job::bg_job(self, |v| &mut v.ui.section_job, key, move || face_section_properties(&result, &picks, frame.as_ref()), cx).flatten()
        } else {
            None
        };
        let not_coplanar = faces && !face_picks.is_empty() && section.is_none();
        if faces {
            let area_dim = noshape_units::Dim { length: 2, angle: 0 };
            let f4 = units.si_factor(noshape_units::Dim::LENGTH).powi(4);
            let v = |x: Option<f64>| x.map(number).unwrap_or_default();
            body = body
                .child(value_row("Surface area", with_unit_opt(section.as_ref().map(|s| in_units(s.area, area_dim)), format!("{len_sym}²"))))
                .child(value_row("Perimeter", with_unit_opt(section.as_ref().map(|s| in_units(s.perimeter, noshape_units::Dim::LENGTH)), len_sym.to_string())))
                .child(h_flex().h(noshape_ui::measure_tall(29.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Area moment of inertia ({len_sym}⁴)"))));
            let m = section.as_ref().map(|s| s.moments);
            for (r, names) in [["Lxx", "Lxy"], ["Lyx", "Lyy"]].iter().enumerate() {
                let mut row = h_flex().h(noshape_ui::measure_tall(28.)).pl(noshape_ui::measure_text_side(5.)).pr(side(5.)).gap(noshape_ui::between(8.));
                for (k, n) in names.iter().enumerate() {
                    row = row.child(h_flex().flex_1().gap(noshape_ui::between(4.)).child(noshape_ui::measure_name(div()).w(noshape_ui::length::slot_md()).child(*n)).child(noshape_ui::measure_result(div().flex_1()).h(noshape_ui::xs(22.)).text_color(noshape_ui::role::text_primary()).child(v(m.map(|m| m[r][k] / f4)))));
                }
                body = body.child(row);
            }
            let n = |label: &str, text: String| json!({ "label": label, "kind": "number", "text": text, "focused": false, "state": "ok" });
            let toggle = |label: String| json!({ "label": label, "kind": "toggle", "checked": false, "state": "ok" });
            state_fields.extend([
                n("Surface area", with_unit_opt(section.as_ref().map(|s| in_units(s.area, area_dim)), format!("{len_sym}²"))),
                n("Perimeter", with_unit_opt(section.as_ref().map(|s| in_units(s.perimeter, noshape_units::Dim::LENGTH)), len_sym.to_string())),
                toggle(format!("Area moment of inertia ({len_sym}⁴)")),
            ]);
            state_fields.extend([("Lxx", 0, 0), ("Lxy", 0, 1), ("Lyx", 1, 0), ("Lyy", 1, 1)].map(|(l, r, k)| n(l, v(m.map(|m| m[r][k] / f4)))));
            state_fields.extend([toggle(format!("Polar moment of inertia ({len_sym}⁴)")), n("Lzz", v(section.as_ref().map(|s| s.polar / f4)))]);
            body = body.child(h_flex().h(noshape_ui::measure_tall(29.)).child(noshape_ui::measure_name(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Polar moment of inertia ({len_sym}⁴)")))).child(
                h_flex().h(noshape_ui::measure_tall(28.)).pl(noshape_ui::measure_text_side(5.)).pr(side(5.)).gap(noshape_ui::between(8.)).child(
                    h_flex().w(noshape_ui::text_width(200.)).gap(noshape_ui::between(4.)).child(noshape_ui::measure_name(div()).w(noshape_ui::length::slot_md()).child("Lzz")).child(noshape_ui::measure_result(div().flex_1()).h(noshape_ui::xs(22.)).text_color(noshape_ui::role::text_primary()).child(v(section.as_ref().map(|s| s.polar / f4)))),
                ),
            );
        } else {
            // Every row is shown; values only once something is measured.
            let props = mass.as_ref().map(|m| &m.props);
            // Without a material Onshape leaves mass, center of mass and inertia empty.
            let have = props.is_some_and(|p| p.mass.is_some());
            let length = noshape_units::Dim::LENGTH;
            let with_unit = |v: Option<String>, unit: String| v.map(|v| format!("{v} {unit}")).unwrap_or_default();
            let c = props.map(|p| p.center_of_mass).unwrap_or_default();
            let com = |v: f64| with_unit(have.then(|| in_units(v, length)), len_sym.to_string());
            let mass_text = with_pm(with_unit(props.and_then(|p| p.mass).map(|m| number(m * mass_factor)), mass_sym.to_string()), var.as_ref().and_then(|v| v.mass).map(|b| b * mass_factor));
            let volume_dim = noshape_units::Dim { length: 3, angle: 0 };
            let area_dim = noshape_units::Dim { length: 2, angle: 0 };
            let volume_text = with_pm(with_unit(props.map(|p| in_units(p.volume, volume_dim)), format!("{len_sym}³")), var.as_ref().map(|v| v.volume / units.si_factor(volume_dim)));
            let area_text = with_pm(with_unit(props.map(|p| in_units(p.surface_area, area_dim)), format!("{len_sym}²")), var.as_ref().map(|v| v.surface_area / units.si_factor(area_dim)));
            let com_texts = [c.x, c.y, c.z].map(com);
            let n = |label: serde_json::Value, text: String| json!({ "label": label, "kind": "number", "text": text, "focused": false, "state": "ok" });
            let check = |label: String, checked: bool, enabled: bool| json!({ "label": label, "kind": "boolean", "checked": checked, "state": if enabled { "ok" } else { "disabled" } });
            let typed_text = if overriding { override_input.read(cx).value().to_string() } else { mass_text.clone() };
            state_fields.extend([check("Mass".into(), overriding, top_level), n(serde_json::Value::Null, typed_text), n(json!("Volume"), volume_text.clone()), n(json!("Surface area"), area_text.clone()), check("Center of mass".into(), false, false)]);
            state_fields.extend(com_texts.iter().map(|t| n(json!(""), t.clone())));
            state_fields.push(check(format!("Mass moments of inertia ({mass_sym} {len_sym}²)"), false, false));
            body = body
                .child({
                    let check: AnyElement = if top_level {
                        noshape_ui::toggle_inline(crate::ui::os_checkbox("amass-override", "Override", override_on))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                let computed = this.ui.mass_job.as_ref().and_then(|j| j.value.as_ref()).and_then(|(m, _)| m.as_ref()).and_then(|m| m.props.mass);
                                let (sym, factor) = mass_unit(&this.units(cx));
                                if let Some(m) = &mut this.ui.mass {
                                    m.override_on = !m.override_on;
                                    // Ticked: the field starts at the computed mass.
                                    if m.override_on && m.override_input.read(cx).value().trim().is_empty() {
                                        let text = computed.map(|c| format!("{} {sym}", number(c * factor))).unwrap_or_default();
                                        m.override_input.update(cx, |s, cx| s.set_value(text, window, cx));
                                    }
                                }
                                cx.notify();
                            }))
                            .into_any_element()
                    } else {
                        override_check("amass-override", false).into_any_element()
                    };
                    let shown: AnyElement = if overriding {
                        gpui_kit::base::input::input_frame(noshape_ui::measure_result(div().flex_1().mr(side(5.))).block().child(crate::os_ui::input_h(Input::new(&override_input).appearance(false).text_size(noshape_ui::measure_text()).px(noshape_ui::spaced(3.)).text_right(), 23.)).into_any_element()).into_any_element()
                    } else {
                        value(mass_text).into_any_element()
                    };
                    h_flex().h(noshape_ui::measure_tall(29.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child("Mass")).map(|row| noshape_ui::measure_switch(row, check, Some(shown)))
                })
                .child(value_row("Volume", volume_text))
                .child(value_row("Surface area", area_text))
                .child(h_flex().h(noshape_ui::measure_tall(30.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child("Center of mass")).map(|row| noshape_ui::measure_switch(row, override_check("amass-com-override", false), None)))
                .children([("X", noshape_ui::role::assembly_axis_x(), "↘", 0), ("Y", noshape_ui::role::assembly_axis_y(), "↗", 1), ("Z", noshape_ui::role::assembly_axis_z(), "↑", 2)].into_iter().map(|(l, col, g, k)| h_flex().h(noshape_ui::measure_tall(31.)).child(axis(k, l, col, g)).child(value(with_pm(com_texts[k].clone(), var.as_ref().map(|b| b.center_of_mass[k] / units.si_factor(length)))))))
                .child(h_flex().h(noshape_ui::measure_tall(29.)).child(noshape_ui::measure_name_beside(div()).pl(noshape_ui::measure_text_side(5.)).child(format!("Mass moments of inertia ({mass_sym} {len_sym}²)"))).map(|row| noshape_ui::measure_switch(row, override_check("amass-moi-override", false), None)));
            let f = units.si_factor(length).powi(2);
            // With a reference connector: about its origin, in its axes (help).
            let i = props
                .map(|p| match (&reference_frame, p.mass) {
                    (Some(f), Some(m)) => noshape_model::assembly::analysis::inertia_about_frame(p.inertia, m, p.center_of_mass, f),
                    _ => p.inertia,
                })
                .unwrap_or(glam::DMat3::ZERO);
            let iv = |x: f64| if have { number(x * scale * mass_factor / f) } else { String::new() };
            let ib = |r: usize, c: usize| var.as_ref().map(|b| b.inertia.col(c)[r] * scale * mass_factor / f);
            let grid = [[i.x_axis.x, i.y_axis.x, i.z_axis.x], [i.x_axis.y, i.y_axis.y, i.z_axis.y], [i.x_axis.z, i.y_axis.z, i.z_axis.z]];
            let labels = [["Lxx", "Lxy", "Lxz"], ["Lyx", "Lyy", "Lyz"], ["Lzx", "Lzy", "Lzz"]];
            for (r, row_names) in labels.iter().enumerate() {
                let mut row = h_flex().h(noshape_ui::measure_tall(28.)).pl(noshape_ui::measure_text_side(5.)).pr(side(5.)).gap(noshape_ui::between(8.));
                for (k, n) in row_names.iter().enumerate() {
                    let text = match ib(r, k).filter(|_| have) {
                        Some(b) => format!("{} {}", iv(grid[r][k]), crate::quantity_field::plus_minus(b)),
                        None => iv(grid[r][k]),
                    };
                    state_fields.push(json!({ "label": n, "kind": "number", "text": text, "focused": false, "state": "ok" }));
                    row = row.child(h_flex().flex_1().gap(noshape_ui::between(4.)).child(noshape_ui::measure_name(div()).w(noshape_ui::length::slot_md()).child(*n)).child(noshape_ui::measure_result(div().flex_1()).h(noshape_ui::xs(22.)).text_color(noshape_ui::role::text_primary()).child(text)));
                }
                body = body.child(row);
            }
        }
        self.ui.mass_state = Some(json!({
            "title": "Mass and section properties", "titleState": if not_coplanar { "error" } else { "ok" }, "kind": "feature",
            "tabs": [{ "label": "Part", "selected": !faces }, { "label": "Face", "selected": faces }],
            "fields": state_fields, "error": null, "ok": if can_accept { "enabled" } else { "disabled" },
        }));
        let help = super::props::help_dot("Mass properties");
        let mut out = vec![
            v_flex()
                .id("amass-dialog")
                .occlude()
                .child(crate::ui::panel_probe("asm-mass"))
                .w(noshape_ui::length::panel_wide())
                .when(noshape_ui::floating(), |d| d.min_h_0())
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::form_header()
                        .child(crate::ui::panel_title("asm-mass", noshape_ui::form_title(div()).when(not_coplanar, |d| d.text_color(noshape_ui::role::danger_text())).child("Mass and section properties")).when(not_coplanar, |d| d.tooltip(crate::ui::tooltip("Face selections are not coplanar"))))
                        // Live: the ✓ is pale (op .2) until the Mass override is in play.
                        .child(
                            div()
                                .id("amass-ok")
                                .map(|d| noshape_ui::accept_box(d, !can_accept, false))
                                .when(can_accept, |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_mass(cx))))
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into())),
                        )
                        .child(
                            div()
                                .id("amass-close")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.mass = None;
                                    cx.notify();
                                })),
                        ),
                )
                // Live: two 22 px help rows, the ? in the lower one.
                // In a small window the values scroll.
                .child(body.pb(noshape_ui::spaced(4.)).id("amass-body").when(noshape_ui::floating(), |d| d.min_h_0().overflow_y_scroll()))
                .when(!noshape_ui::floating(), |d| d.child(div().h(noshape_ui::spaced(22.))))
                .child(noshape_ui::help_foot(4., false).child(help))
                .into_any_element(),
        ];
        let warning_shown = missing && !warning_closed && !overriding;
        if let Some(m) = &mut self.ui.mass {
            m.warning_shown = warning_shown;
        }
        if warning_shown {
            // Live (part-studio/82): a yellow warning bubble under the toolbar.
            out.push(
                div()
                    .absolute()
                    .top(noshape_ui::spaced(9.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(crate::os_ui::message_bubble(
                        "amass-warning",
                        crate::ui::AlertKind::Warning,
                        div().child(NO_MATERIAL),
                        cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(m) = &mut this.ui.mass {
                                m.warning_closed = true;
                            }
                            cx.notify();
                        }),
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        out
    }
}

/// Zebra stripes settings: stripe count, flipped, edges shown (live
/// analysis/50: 35, off, on).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZebraSettings {
    pub stripes: u32,
    pub flip: bool,
    pub show_edges: bool,
}

impl Default for ZebraSettings {
    fn default() -> Self {
        Self { stripes: 35, flip: false, show_edges: true }
    }
}

/// The open Zebra stripes dialog.
pub struct ZebraDialog {
    pub settings: ZebraSettings,
    stripes: Entity<crate::quantity_field::QuantityInput>,
    _sub: Subscription,
}

impl AssemblyView {
    /// Analysis tools › Zebra stripes… (as in the Part Studio: ✓ keeps the
    /// stripes on, ✕ / Esc turns them off).
    pub(super) fn open_zebra(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = self.ui.zebra.unwrap_or_default();
        // Onshape's number field, as the Part Studio's (live "Input
        // behaviour outside feature dialogs", Zebra stripes › Stripe count):
        // a count of 1–100, no expressions (hover "Enter an integer."); a
        // commit applies, Enter keeps the panel open.
        use crate::quantity_field::{QuantityEvent, QuantityInput, QuantitySpec};
        let units = self.units(cx);
        let spec = QuantitySpec::count().no_expressions().range(Some(1.), Some(100.)).label("Stripe count");
        let stripes = cx.new(|cx| QuantityInput::new(settings.stripes.to_string(), spec, units, window, cx));
        let sub = cx.subscribe(&stripes, |this: &mut Self, st, ev: &QuantityEvent, cx| {
            if let QuantityEvent::Committed(_) = ev
                && let Some(n) = st.read(cx).value()
                && let Some(d) = &mut this.ui.zebra_dialog
            {
                d.settings.stripes = n.round() as u32;
                this.rebuild_scene(false, cx);
            }
        });
        self.ui.zebra_dialog = Some(ZebraDialog { settings, stripes, _sub: sub });
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    pub(super) fn close_zebra(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.ui.zebra_dialog.take() else { return };
        self.ui.zebra = accept.then_some(d.settings);
        self.rebuild_scene(false, cx);
        cx.notify();
    }

    /// Zebra stripes being shown (the open dialog's, else the accepted ones).
    pub(super) fn active_zebra(&self) -> Option<ZebraSettings> {
        self.ui.zebra_dialog.as_ref().map(|d| d.settings).or(self.ui.zebra)
    }

    /// The 220 px Zebra stripes dialog (live dom/dialog-zebra-stripes.txt).
    pub(super) fn render_zebra_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.zebra_dialog.as_ref()?;
        let (flip, edges) = (d.settings.flip, d.settings.show_edges);
        let check = |id: &'static str, label: &'static str, on: bool, f: fn(&mut ZebraSettings), cx: &mut Context<Self>| {
            crate::os_ui::param_checkbox(id, label, on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.ui.zebra_dialog {
                    f(&mut d.settings);
                }
                this.rebuild_scene(false, cx);
                cx.notify();
            }))
        };
        Some(
            v_flex()
                .id("azebra-dialog")
                .occlude()
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).child("Zebra stripes"))
                        .child(
                            div()
                                .id("azebra-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_zebra(true, cx))),
                        )
                        .child(
                            div()
                                .id("azebra-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_zebra(false, cx))),
                        ),
                )
                .child(crate::os_ui::param_row_plain("Stripe count", d.stripes.clone()))
                .child(check("azebra-flip", "Flip stripes", flip, |s| s.flip = !s.flip, cx))
                .child(check("azebra-edges", "Show edges", edges, |s| s.show_edges = !s.show_edges, cx).mt_0())
                .child(noshape_ui::help_foot(4., true).child(super::props::help_dot("Surface analysis")))
                .into_any_element(),
        )
    }
}


/// "<value> <unit>", or empty without a value.
fn with_unit_opt(v: Option<String>, unit: String) -> String {
    v.map(|v| format!("{v} {unit}")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn mass_values_are_written_like_onshape() {
        use super::number;
        assert_eq!(number(5.7700), "5.77");
        assert_eq!(number(11000.0), "11000");
        assert_eq!(number(0.138), "0.138");
        assert_eq!(number(-0.00033071), "-3.307e-4");
        assert_eq!(number(-0.00095), "-0.001");
        assert_eq!(number(0.0), "0");
    }
}
