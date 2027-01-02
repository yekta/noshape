//! Configurations panel › input ⋯ › Copy table, Copy input (and the panel's
//! Copy all inputs), Move up / down, Paste inputs, and Input propagation…
//! (Help PartStudio__managing_configurations, PartStudio__input_propagation).
//!
//! Input propagation: the Derived features of this Part Studio whose source
//! has an input with the same id (inputs copied between studios keep it) can
//! have their source configuration follow this input: a configured column
//! "<Derived 1> / Configuration" maps each option to the same option.

use super::PartStudioView;
use crate::os_ui as os;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::FeatureId;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, ConfiguredParam};
use noshape_model::params::ParamValue;
use noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX;

/// A Derived feature input propagation can configure.
#[derive(Clone)]
pub(super) struct Candidate {
    pub feature: FeatureId,
    pub name: String,
    /// Already propagated.
    pub done: bool,
}


impl PartStudioView {
    /// The input of another Part Studio tab by id.
    pub(super) fn source_input(&self, tab: &str, input: &str, cx: &App) -> Option<ConfigInput> {
        let doc = &self.doc.read(cx).session.doc;
        doc.tabs.iter().find(|t| t.id.to_string() == tab).and_then(|t| match &t.content {
            noshape_model::document::TabContent::PartStudio(ps) => ps.configuration.inputs.iter().find(|i| i.id == input).cloned(),
            _ => None,
        })
    }

    /// Where a configuration variable is used (the Usages table, live 433):
    /// "<feature> <parameter>" for every parameter whose expression names
    /// `#<id>` (its FeatureScript id, not its shown name: live 2458).
    pub(super) fn variable_usages(&self, id: &str, cx: &App) -> Vec<String> {
        let Some(studio) = self.studio(cx) else { return Vec::new() };
        let needle = format!("#{id}");
        let mut out = Vec::new();
        for f in &studio.features {
            let Some(ty) = f.feature_type() else { continue };
            for (id, v) in f.params.0.iter() {
                if let ParamValue::Expr(e) = v
                    && e.text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '#')).any(|w| w == needle)
                {
                    let label = ty.param(id).map(|p| p.label.to_string()).unwrap_or_else(|| id.to_string());
                    out.push(format!("{} {label}", f.name));
                }
            }
        }
        out
    }

    /// A propagated column's parameter header: the source input's name
    /// (live 444: "Derived 1" / "Size").
    pub(super) fn derived_input_name(&self, feature: FeatureId, input: &str, cx: &App) -> String {
        self.studio(cx)
            .and_then(|s| s.feature(feature))
            .and_then(|f| self.source_input(f.params.text("partStudio"), input, cx))
            .map(|i| i.name)
            .unwrap_or_else(|| input.to_string())
    }

    /// Derived features whose source has an input with this input's id and kind.
    pub(super) fn propagation_candidates(&self, input: &str, cx: &App) -> Vec<Candidate> {
        let Some(studio) = self.studio(cx) else { return Vec::new() };
        noshape_ops::config::propagation_candidates(&self.doc.read(cx).session.doc, studio, input).into_iter().map(|(feature, name, done)| Candidate { feature, name, done }).collect()
    }

    /// Copy table: the input's table as tab-separated text (Help: the
    /// feature names row, the "Name" + parameter row, then one row per
    /// option), for a spreadsheet.
    pub(super) fn copy_config_table(&mut self, input: &str, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx).cloned() else { return };
        let Some(inp) = studio.configuration.inputs.iter().find(|i| i.id == input).cloned() else { return };
        let columns: Vec<&ConfiguredParam> = studio.configuration.configured.iter().filter(|c| c.input == input).collect();
        let fname = |c: &ConfiguredParam| studio.feature(c.feature).map(|f| f.name.clone()).unwrap_or_default();
        let plabel = |c: &ConfiguredParam| {
            if let Some(id) = c.param.strip_prefix(DERIVED_CONFIG_PREFIX) {
                return self.derived_input_name(c.feature, id, cx);
            }
            if c.param == noshape_model::configuration::SUPPRESSED_PARAM {
                return "Suppressed".to_string();
            }
            studio.feature(c.feature).and_then(|f| f.feature_type()).and_then(|t| t.param(&c.param)).map(|p| p.label.to_string()).unwrap_or_default()
        };
        let cell = |v: Option<&ParamValue>| match v {
            Some(ParamValue::Expr(e)) => e.text.clone(),
            Some(ParamValue::Bool(b)) => b.to_string(),
            Some(ParamValue::Enum(s)) | Some(ParamValue::Text(s)) => s.clone(),
            Some(ParamValue::Query(q)) => format!("{} selection{}", q.len(), if q.len() == 1 { "" } else { "s" }),
            _ => String::new(),
        };
        // Live (dom/config-copy-clipboard.txt): the table as shown — a list's
        // Name column ("Name\nSmall\nLarge"), a checkbox's Value column
        // ("Value\nfalse\ntrue"), with a feature-name row and parameter
        // headers once features are configured ("\tDerived 1\nName\tSize…");
        // a variable's usages ("Extrude 1 Depth"); nothing for a text input.
        let mut lines = Vec::new();
        match &inp.kind {
            ConfigInputKind::Variable { .. } => lines.extend(self.variable_usages(&inp.id, cx)),
            ConfigInputKind::Text { .. } => return,
            _ => {
                let (head, rows): (&str, Vec<(String, String)>) = match &inp.kind {
                    ConfigInputKind::List { options, .. } => ("Name", options.iter().map(|o| (o.id.clone(), o.name.clone())).collect()),
                    _ => ("Value", vec![("false".into(), "false".into()), ("true".into(), "true".into())]),
                };
                if !columns.is_empty() {
                    lines.push(std::iter::once(String::new()).chain(columns.iter().map(|c| fname(c))).collect::<Vec<_>>().join("\t"));
                }
                lines.push(std::iter::once(head.to_string()).chain(columns.iter().map(|c| plabel(c))).collect::<Vec<_>>().join("\t"));
                for (k, n) in rows {
                    lines.push(std::iter::once(n).chain(columns.iter().map(|c| cell(c.values.get(&k)))).collect::<Vec<_>>().join("\t"));
                }
            }
        }
        if lines.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(lines.join("\n")));
        // Live config-input-menu-copy-table.
        self.flash_success("Configuration table copied to clipboard.".into(), cx);
    }

    /// Copy input (one) / Copy all inputs (`None`).
    pub(super) fn copy_config_inputs(&mut self, input: Option<&str>, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx) else { return };
        let inputs: Vec<ConfigInput> = studio.configuration.inputs.iter().filter(|i| input.is_none_or(|id| i.id == id)).cloned().collect();
        // Live: "Size copied." / "Inputs copied." (Onshape's own clipboard); Copy all inputs of one input names it
        // (ui-parity config-panel-menu-copy-all-inputs: "Configuration copied.").
        let toast = match inputs.as_slice() {
            [one] => format!("{} copied.", one.name),
            _ => "Inputs copied.".to_string(),
        };
        crate::config_visibility::copy_inputs(inputs);
        self.flash_success(toast, cx);
    }

    /// Paste inputs: the copied inputs whose ids this studio doesn't have
    /// yet; visibility conditions needing missing inputs are repaired.
    pub(super) fn paste_config_inputs(&mut self, cx: &mut Context<Self>) {
        let copied = crate::config_visibility::copied_inputs();
        let any = !copied.is_empty();
        let (mut pasted, mut repaired) = (Vec::new(), false);
        self.doc.update(cx, |doc, cx| {
            doc.edit_studio(self.tab, noshape_ops::config::PASTE_INPUTS, cx, |ps| (pasted, repaired) = noshape_ops::config::paste_inputs(ps, copied));
        });
        if repaired {
            self.flash_info("Visibility conditions for pasted inputs were updated.".into(), cx);
        } else if !pasted.is_empty() {
            // Live 439: "Size pasted."
            self.flash_success(if pasted.len() == 1 { format!("{} pasted.", pasted[0]) } else { "Inputs pasted.".into() }, cx);
        } else if any {
            self.flash_info(noshape_ops::config::NOTHING_PASTED.into(), cx);
        }
        self.config_dirty(cx);
    }

    pub(super) fn move_config_input(&mut self, input: &str, by: i32, cx: &mut Context<Self>) {
        let id = input.to_string();
        self.edit_config("Move configuration input", cx, |ps| {
            let inputs = &mut ps.configuration.inputs;
            let Some(k) = inputs.iter().position(|i| i.id == id) else { return };
            let to = k as i32 + by;
            if to >= 0 && (to as usize) < inputs.len() {
                inputs.swap(k, to as usize);
            }
        });
    }

    /// The "Input propagation for <studio>" dialog for one input (its ⋯) or
    /// every list / checkbox input (the panel's ⋯).
    pub(super) fn open_input_propagation(&mut self, input: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(studio) = self.studio(cx).cloned() else { return };
        let inputs: Vec<(String, String)> = studio
            .configuration
            .inputs
            .iter()
            .filter(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. }))
            .filter(|i| input.is_none_or(|id| i.id == id))
            .map(|i| (i.id.clone(), i.name.clone()))
            .collect();
        if inputs.is_empty() {
            return;
        }
        // Rows: every Derived feature some input can propagate to; a cell per
        // input (None: that source has no such input).
        let mut rows: Vec<(FeatureId, String, Vec<Option<bool>>)> = Vec::new();
        for (k, (id, _)) in inputs.iter().enumerate() {
            for c in self.propagation_candidates(id, cx) {
                let at = match rows.iter().position(|r| r.0 == c.feature) {
                    Some(at) => at,
                    None => {
                        rows.push((c.feature, c.name.clone(), vec![None; inputs.len()]));
                        rows.len() - 1
                    }
                };
                rows[at].2[k] = Some(c.done);
            }
        }
        // Nothing references another studio: no dialog, a message (live config-input-menu-input-propagation).
        if rows.is_empty() {
            self.flash_success("No references in the tab.".into(), cx);
            return;
        }
        let checked = rows.iter().map(|r| r.2.iter().map(|c| c.unwrap_or(false)).collect()).collect();
        let studio_name = self.studio_name(cx);
        let view = cx.entity().downgrade();
        let ids: Vec<String> = inputs.iter().map(|i| i.0.clone()).collect();
        let on_confirm: OnConfirm = std::rc::Rc::new(move |picked: Vec<(usize, FeatureId)>, _: &mut Window, cx: &mut App| {
            let ids = ids.clone();
            let _ = view.update(cx, |this, cx| this.propagate_inputs(&ids, &picked, cx));
        });
        open_propagation_dialog(studio_name, inputs, rows, checked, on_confirm, window, cx);
    }

    /// Configure the Derived features' source configuration with the inputs
    /// (`picked`: input index, feature).
    fn propagate_inputs(&mut self, ids: &[String], picked: &[(usize, FeatureId)], cx: &mut Context<Self>) {
        let picks: Vec<(String, FeatureId)> = picked.iter().filter_map(|(k, f)| Some((ids.get(*k)?.clone(), *f))).collect();
        self.edit_config(noshape_ops::config::INPUT_PROPAGATION, cx, |ps| noshape_ops::config::propagate_inputs(ps, &picks));
        self.config_dirty(cx);
        self.flash_success("Matching parameters successfully configured.".into(), cx);
    }
}

pub type OnConfirm = std::rc::Rc<dyn Fn(Vec<(usize, FeatureId)>, &mut Window, &mut App)>;

/// Rows of the Input propagation dialog: (row key, reference name, per
/// input: None = can't propagate, Some(already propagated)).
pub type PropagationRows = Vec<(FeatureId, String, Vec<Option<bool>>)>;

/// Open the Input propagation dialog (live 443) for `owner_name`'s inputs
/// (id, name) over `rows`; ✓ hands the newly ticked (input index, row key)
/// to `on_confirm`. Shared with the assembly (skb: rows are instances, the
/// key their id).
pub fn open_propagation_dialog(owner_name: String, inputs: Vec<(String, String)>, rows: PropagationRows, checked: Vec<Vec<bool>>, on_confirm: OnConfirm, window: &mut Window, cx: &mut App) {
    let width = 300. * (inputs.len() + 1) as f32 + 2. * f32::from(noshape_ui::modal_side(10.));
    let dialog = cx.new(|_| PropagationDialog { studio_name: owner_name, inputs, rows, checked, on_confirm });
    window.open_dialog(cx, move |d, _, _| d.w(px(width)).margin_top(noshape_ui::modal_from_top(80.)).close_button(false).p_0().gap_0().rounded(px(noshape_ui::t().radius.popup)).map(noshape_ui::modal_frame).child(dialog.clone()));
}

/// The dialog's state: references (rows), inputs (columns) and the
/// Propagate checkboxes (already propagated ones stay ticked).
struct PropagationDialog {
    studio_name: String,
    /// (id, name) per column; the header shows the name (live 443: "Size").
    inputs: Vec<(String, String)>,
    /// (feature, name, per input: None = can't propagate, Some(done)).
    rows: Vec<(FeatureId, String, Vec<Option<bool>>)>,
    checked: Vec<Vec<bool>>,
    on_confirm: OnConfirm,
}

impl PropagationDialog {
    /// Ticked cells not propagated yet.
    fn picked(&self) -> Vec<(usize, FeatureId)> {
        let mut out = Vec::new();
        for (r, row) in self.rows.iter().enumerate() {
            for (k, cell) in row.2.iter().enumerate() {
                if *cell == Some(false) && self.checked[r][k] {
                    out.push((k, row.0));
                }
            }
        }
        out
    }

    /// Set the cells `which` (row, column) selects; done cells stay ticked.
    fn set(&mut self, which: &dyn Fn(usize, usize) -> bool, on: bool) {
        for (r, row) in self.rows.iter().enumerate() {
            for (k, cell) in row.2.iter().enumerate() {
                if which(r, k) && *cell == Some(false) {
                    self.checked[r][k] = on;
                }
            }
        }
    }

    /// All cells `which` selects that can change are ticked.
    fn all(&self, which: &dyn Fn(usize, usize) -> bool) -> bool {
        let mut any = false;
        for (r, row) in self.rows.iter().enumerate() {
            for (k, cell) in row.2.iter().enumerate() {
                if which(r, k) && cell.is_some() {
                    any = true;
                    if !self.checked[r][k] {
                        return false;
                    }
                }
            }
        }
        any
    }

    /// A header / row checkbox: tick or untick the cells it covers.
    fn toggler(which: std::rc::Rc<dyn Fn(usize, usize) -> bool>, cx: &mut Context<Self>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<> {
        let view = cx.entity().downgrade();
        move |_, _, cx| {
            let which = which.clone();
            let _ = view.update(cx, |this, cx| {
                let on = !this.all(&*which);
                this.set(&*which, on);
                cx.notify();
            });
        }
    }
}

/// A tick of the table: it picks cells, it isn't a setting, so it stays a checkbox where settings are switches.
fn table_tick(id: impl Into<gpui_kit::ElementId>, label: &'static str, on: bool) -> gpui_kit::Stateful<gpui_kit::Div> {
    if !noshape_ui::switches() {
        return crate::ui::os_checkbox(id, label, on);
    }
    let named = (!label.is_empty()).then(|| div().child(label));
    h_flex().id(id).map(|d| if noshape_ui::floating() { d.h(noshape_ui::sm(36.)) } else { d.h_full() }).flex_none().gap(noshape_ui::between(6.)).cursor_pointer().child(crate::os_ui::checkbox_box(on)).children(named).map(noshape_ui::check_item)
}

/// The end of a column's name, for its [`table_tick`]: as high as the name's cell where the tick is a line that lights up.
fn tick_end() -> gpui_kit::Div {
    if noshape_ui::switches() { div().absolute().top_0().bottom_0() } else { div().absolute() }
}

/// The dialog's line when no instance or feature has an input to follow (live).
const NO_MATCH: &str = "No input in the current tab matches any references.";

impl Render for PropagationDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let cell = |w: f32| h_flex().w(px(w)).h(noshape_ui::item_height(36.)).px(noshape_ui::field_side(4.)).border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary());
        let everything: std::rc::Rc<dyn Fn(usize, usize) -> bool> = std::rc::Rc::new(|_, _| true);
        let mut head = h_flex().bg(noshape_ui::table_head(noshape_ui::role::surface_band())).child(
            cell(298.)
                .map(noshape_ui::column_title)
                .font_weight(noshape_ui::bold())
                .relative()
                .child("References")
                .child(tick_end().right(noshape_ui::field_side(8.)).child(table_tick("prop-all-refs", "", self.all(&*everything)).on_click(Self::toggler(everything.clone(), cx)))),
        );
        for (k, (_, name)) in self.inputs.iter().enumerate() {
            let column: std::rc::Rc<dyn Fn(usize, usize) -> bool> = std::rc::Rc::new(move |_, c| c == k);
            head = head.child(
                cell(298.)
                    .map(noshape_ui::column_title)
                    .font_weight(noshape_ui::bold())
                    .relative()
                    .child(tick_end().map(|d| if noshape_ui::switches() { d.right(noshape_ui::field_side(8.)) } else { d.left(noshape_ui::spaced(8.)) }).child(table_tick(("prop-col", k), "", self.all(&*column)).on_click(Self::toggler(column.clone(), cx))))
                    .child(crate::ui::user_text(name.clone())),
            );
        }
        // Nothing to propagate: live's info line in place of the table (live asm-config-input-menu-input-propagation).
        if self.rows.is_empty() {
            crate::ui_script::note_dialog(|| {
                serde_json::json!({ "kind": "modal", "title": format!("Input propagation for {}", self.studio_name), "fields": [], "buttons": ["Confirm"], "text": NO_MATCH, "info": NO_MATCH })
            });
        }
        let mut table = v_flex().mx(noshape_ui::modal_side(10.)).border_l_1().border_t_1().border_color(grid).child(head);
        for (r, row) in self.rows.iter().enumerate() {
            let this_row: std::rc::Rc<dyn Fn(usize, usize) -> bool> = std::rc::Rc::new(move |rr, _| rr == r);
            // Live 443: the reference cells are grey.
            let mut line = h_flex().child(
                cell(298.)
                    .bg(noshape_ui::table_head(noshape_ui::role::surface_band()))
                    .justify_between()
                    .child(row.1.clone())
                    .child(table_tick(("prop-ref", r), "", self.all(&*this_row)).on_click(Self::toggler(this_row.clone(), cx))),
            );
            for (k, c) in row.2.iter().enumerate() {
                let one: std::rc::Rc<dyn Fn(usize, usize) -> bool> = std::rc::Rc::new(move |rr, cc| rr == r && cc == k);
                line = line.child(match c {
                    Some(_) => cell(298.).child(table_tick(("prop-cfg", r * 64 + k), "Propagate", self.checked[r][k]).on_click(Self::toggler(one, cx))),
                    None => cell(298.),
                });
            }
            table = table.child(line);
        }
        v_flex()
            .w_full()
            .child(
                h_flex()
                    .h(noshape_ui::text_line(64.))
                    .px(noshape_ui::spaced(10.))
                    .map(noshape_ui::modal_top)
                    .gap(noshape_ui::between(6.))
                    .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(20.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::accent_fill()), false).child("Input propagation for"))
                    .child(crate::assets::icon("part-studio", 22., cx))
                    .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(20.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::accent_fill()), false).child(self.studio_name.clone()))
                    .child(div().flex_1())
                    .child(div().id("prop-close").debug_selector(|| "prop-close".into()).cursor_pointer().opacity(noshape_ui::whole(0.5)).map(noshape_ui::page_cancel_box).child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_strong()))).on_click(|_, window, cx| window.close_dialog(cx))),
            )
            .child(div().h(noshape_ui::hairline()).bg(os::modal_rule()))
            .child(div().pt(noshape_ui::spaced(10.)).pb(noshape_ui::spaced(18.)).map(|d| {
                if self.rows.is_empty() {
                    d.child(
                        div().mx(noshape_ui::modal_side(10.)).p(noshape_ui::spaced(14.)).rounded(noshape_ui::corner(5.25)).bg(noshape_ui::role::info_soft()).border_1().border_color(noshape_ui::role::info_outline()).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::note_box).child(NO_MATCH),
                    )
                } else {
                    d.child(table)
                }
            }))
            .child(self.render_footer(cx))
    }
}

impl PropagationDialog {
    /// Footer: ?, "N new inputs to propagate", Confirm (disabled at 0).
    fn render_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        use gpui_kit::component::Disableable as _;
        let picked = self.picked();
        let n = picked.len();
        let on_confirm = self.on_confirm.clone();
        h_flex()
            .h(noshape_ui::text_line(60.))
            .px(noshape_ui::modal_side(12.))
            .gap(noshape_ui::between(12.))
            .map(noshape_ui::modal_foot)
            .border_t_1()
            .border_color(os::modal_rule())
            .child(crate::ui::help_link("Configurations", div()).child(crate::assets::icon(if noshape_ui::floating() { "help-gray" } else { "help" }, 20., cx)))
            .child(div().flex_1())
            .when(!self.rows.is_empty(), |d| d.child(noshape_ui::name_beside(div(), px(noshape_ui::t().modal.foot_gap)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(format!("{n} new input{} to propagate", if n == 1 { "" } else { "s" }))))
            .child(os::primary_button("prop-confirm", "Confirm").disabled(n == 0).on_click(move |_, window, cx| {
                on_confirm(picked.clone(), window, cx);
                window.close_dialog(cx);
            }))
            .into_any_element()
    }
}
