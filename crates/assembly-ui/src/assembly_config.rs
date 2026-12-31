//! Assembly configurations (live assembly/181-strip-configuration, 190–200,
//! dom/assembly-panel-configuration.txt, assembly-configuration-*.txt):
//! the right strip's Configuration panel (empty: "[▦ Configure Assembly][▾]"
//! with the illustration; configured: tabs Configurations | Configured
//! assembly properties, "Filter inputs", one section per input with
//! "+ Configure assembly features", the table of configurations × configured
//! parameters and the italic "Name" add row, footer "[▦ Add configuration
//! input][▲]"), the "Configurations" box above the instance list, the
//! yellow "Select instances or mates to configure" / "Select parameters to
//! configure" modes, and the "<feature> <param> added to Configuration"
//! toasts. Model: `noshape_model::assembly::config`.

use super::*;
use gpui_kit::component::input::InputEvent;
use std::rc::Rc;
use noshape_model::assembly::config::{self as acfg, ConfigTarget};
use noshape_model::configuration::{ConfigInput, ConfigInputKind};
use noshape_model::params::ParamValue;
use noshape_units::ExprValue;

const NAME_W: f32 = 140.;
const COL_W: f32 = 140.;
const ROW_H: f32 = 34.;

/// "+ Configure assembly features" mode: the input being configured, and
/// the mate whose dialog is open for picking parameters.
#[derive(Clone)]
pub struct CfgMode {
    pub input: String,
    pub mate: Option<MateId>,
}

/// A variable's or text's field in the Configurations box, with the value it was last given.
pub struct CfgValue {
    pub input: Entity<InputState>,
    last: String,
    _sub: Subscription,
}

/// A configuration table text cell being typed in.
pub struct CfgEdit {
    pub key: String,
    pub input: Entity<InputState>,
    _sub: Subscription,
}

type CfgCommit = Rc<dyn Fn(&mut AssemblyView, String, &mut Context<AssemblyView>)>;

impl AssemblyView {
    pub(super) fn asm_configuration(&self, cx: &App) -> acfg::AsmConfiguration {
        self.assembly(cx).map(|a| a.configuration.clone()).unwrap_or_default()
    }

    /// A configuration switch is an undo step of its own, though not a document change, as in a Part Studio.
    pub(super) fn set_active_config(&mut self, input: &str, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let same = self.asm_configuration(cx).value_of(&self.ui.config_values, input).as_ref() == Some(&value);
        let before = self.ui.config_values.clone();
        self.ui.config_values.0.insert(input.to_string(), value);
        if !same {
            let change = crate::doc_model::ClientChange::Config { tab: self.tab, before, after: self.ui.config_values.clone() };
            self.doc.update(cx, |d, cx| d.push_client_change(Some(change), cx));
        }
        self.schedule_eval(window, cx);
        cx.notify();
    }

    /// Undo or Redo of a configuration switch.
    pub(super) fn show_config(&mut self, values: noshape_model::configuration::ConfigValues, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.config_values = values;
        self.schedule_eval(window, cx);
        cx.notify();
    }

    /// Configure Assembly ▾ / Add configuration input ▾: List, Checkbox,
    /// Configuration variable (a List is created at once, live 191).
    pub(super) fn add_asm_config_input(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.edit(noshape_ops::config::ADD_INPUT, cx, |a| noshape_ops::asm_config::add_input(a, kind, None));
        // A new List: the focus is in its italic "Name" add row (live2 2208).
        if let Some(id) = id.filter(|_| kind == "List") {
            self.edit_cfg_cell(format!("opt-new-{id}"), String::new(), Self::add_option_commit(id), window, cx);
        }
        cx.notify();
    }

    /// The italic "Name" row's commit: a configuration (List option) named as typed.
    fn add_option_commit(input: String) -> CfgCommit {
        Rc::new(move |this, v, cx| {
            let name = v.trim().to_string();
            if name.is_empty() {
                return;
            }
            let a = input.clone();
            this.edit(noshape_ops::config::ADD_OPTION, cx, |asm| noshape_ops::asm_config::add_option(asm, &a, &name));
        })
    }

    fn kinds_menu(view: Entity<Self>, at: Point<Pixels>, anchor: Anchor, whole: &std::cell::Cell<Bounds<Pixels>>, window: &mut Window, cx: &mut App) {
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            for (label, icon, kind) in [("List", "cfg-filter-list", "List"), ("Checkbox", "cfg-filter-checkbox", "Checkbox"), ("Configuration variable", "cfg-filter-variable", "Variable")] {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name(icon).on_click(move |_, window, cx| v.update(cx, |this, cx| this.add_asm_config_input(kind, window, cx))));
            }
            m
        });
        crate::os_menu::open_by_split(at, anchor, whole, menu, window, cx);
    }

    // ------------------------------------------------------------ configure mode

    /// "+ Configure assembly features": the yellow selection mode (live 192).
    fn start_configure_features(&mut self, input: String, window: &mut Window, cx: &mut Context<Self>) {
        self.close_mate(window, cx);
        self.ui.cfg_mode = Some(CfgMode { input, mate: None });
        cx.notify();
    }

    /// Done: leave the configure mode (and the mate dialog it opened).
    pub(super) fn finish_configure_features(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.cfg_mode.take().is_some() {
            self.close_mate(window, cx);
            cx.notify();
        }
    }

    /// In configure mode a mate (list row or indicator) opens its dialog in
    /// "Select parameters to configure" mode (live 194). True when handled.
    pub(super) fn configure_pick_mate(&mut self, id: MateId, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(mode) = self.ui.cfg_mode.clone() else { return false };
        let Some(m) = self.assembly(cx).map(|a| a.configured(&self.ui.config_values)).and_then(|a| a.mate(id).cloned()) else { return true };
        self.close_mate(window, cx);
        self.open_mate_dialog(m, Some(id), window, cx);
        let configured: Vec<String> = self.asm_configuration(cx).configured.iter().filter(|c| c.target == ConfigTarget::Mate(id)).map(|c| c.param.clone()).collect();
        if let Some(s) = &self.mate {
            s.dialog.update(cx, |d, cx| {
                d.configuring = Some(configured);
                cx.notify();
            });
        }
        self.ui.cfg_mode = Some(CfgMode { input: mode.input, mate: Some(id) });
        cx.notify();
        true
    }

    /// A parameter clicked in the mate dialog while configuring.
    pub(super) fn configure_mate_param(&mut self, param: &'static str, cx: &mut Context<Self>) {
        let Some(CfgMode { input, mate: Some(id) }) = self.ui.cfg_mode.clone() else { return };
        let Some(asm) = self.assembly(cx) else { return };
        let mate_name = asm.mate(id).map(|m| m.name.clone()).unwrap_or_default();
        let input_name = asm.configuration.inputs.iter().find(|i| i.id == input).map(|i| i.name.clone()).unwrap_or_default();
        let mut added = false;
        self.edit(&noshape_ops::asm_config::configure_mate_description(&mate_name), cx, |a| added = noshape_ops::asm_config::configure(a, &input, ConfigTarget::Mate(id), param));
        if added {
            self.show_cfg_toast(format!("{mate_name} {} added to {input_name}", acfg::param_label(param)), false, cx);
            if let Some(s) = &self.mate {
                s.dialog.update(cx, |d, cx| {
                    if let Some(list) = &mut d.configuring {
                        list.push(param.to_string());
                    }
                    cx.notify();
                });
            }
        }
        cx.notify();
    }

    /// Instance row › Configure suppression (live 199).
    pub(super) fn configure_instance_suppression(&mut self, id: InstanceId, cx: &mut Context<Self>) {
        self.configure_suppression(ConfigTarget::Instance(id), cx);
    }

    /// An instance's, pattern's or mate connector's row › Configure suppression (live 199, 2209).
    pub(super) fn configure_suppression(&mut self, target: ConfigTarget, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let Some(input) = asm.configuration.inputs.iter().find(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).cloned() else { return };
        let name = self.cfg_column_names(target, acfg::param::UNSUPPRESSED, cx).0;
        let mut added = false;
        self.edit(&noshape_ops::asm_config::configure_suppression_description(&name), cx, |a| added = noshape_ops::asm_config::configure(a, &input.id, target, acfg::param::UNSUPPRESSED));
        if added {
            self.show_cfg_toast(format!("{name} suppression configured in {}", input.name), false, cx);
        }
        self.panel = Some(SidePanel::Configurations);
        cx.notify();
    }

    /// Whether the instance row menu offers Configure suppression.
    pub(super) fn can_configure_suppression(&self, id: InstanceId, cx: &App) -> bool {
        self.can_configure(ConfigTarget::Instance(id), acfg::param::UNSUPPRESSED, cx)
    }

    /// The input new configured columns go to: the first List or Checkbox input.
    pub(super) fn cfg_input(&self, cx: &App) -> Option<ConfigInput> {
        self.assembly(cx)?.configuration.inputs.iter().find(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })).cloned()
    }

    /// Whether a configuration input exists and `target`'s `param` isn't configured yet.
    pub(super) fn can_configure(&self, target: ConfigTarget, param: &str, cx: &App) -> bool {
        self.assembly(cx).is_some_and(|a| {
            a.configuration.inputs.iter().any(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. }))
                && !a.configuration.configured.iter().any(|c| c.target == target && c.param == param)
        })
    }

    /// The yellow banner of the configure mode.
    pub(super) fn render_cfg_banner(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mode = self.ui.cfg_mode.as_ref()?;
        let text = if mode.mate.is_some() { "Select parameters to configure" } else { "Select instances or mates to configure" };
        Some(super::positions::yellow_banner(text.into(), cx.listener(|this, _: &ClickEvent, window, cx| this.finish_configure_features(window, cx))))
    }

    /// The blue "ⓘ <text> ×" message bubble at the top of the graphics area.
    /// A configuration toast (info, or green success) that fades after
    /// 4 s like the Part Studio's info / success bubbles.
    pub(super) fn show_cfg_toast(&mut self, text: String, ok: bool, cx: &mut Context<Self>) {
        self.ui.cfg_toast = Some(text.clone());
        self.ui.cfg_toast_ok = ok;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if this.ui.cfg_toast.as_deref() == Some(text.as_str()) {
                    this.ui.cfg_toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn render_cfg_toast(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.ui.cfg_toast.clone()?;
        let view = cx.entity();
        Some(
            div()
                .absolute()
                .top(noshape_ui::spaced(9.))
                .left_0()
                .right_0()
                // Centered on the window (live), not the graphics area.
                .pr(px(crate::ui::rail_w() + if self.ui.list_collapsed { 0. } else { crate::ui::left_panel_w(self.tab) }))
                .flex()
                .justify_center()
                .child(crate::os_ui::message_bubble("cfg-toast", if self.ui.cfg_toast_ok { crate::os_ui::BubbleKind::Success } else { crate::os_ui::BubbleKind::Info }, text, move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.ui.cfg_toast = None;
                        cx.notify();
                    })
                }, cx))
                .into_any_element(),
        )
    }

    // ------------------------------------------------------------ text cells

    fn cfg_cell_text(&mut self, key: String, text: String, (size, weight): (Pixels, FontWeight), double: bool, commit: CfgCommit, cx: &mut Context<Self>) -> AnyElement {
        if let Some(e) = self.ui.cfg_edit.as_ref().filter(|e| e.key == key) {
            return div().flex_1().min_w_0().child(Input::new(&e.input).appearance(false).text_size(size).font_weight(weight).pl(noshape_ui::outside_field(3.))).into_any_element();
        }
        div()
            .id(SharedString::from(format!("acfg-{key}")))
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(size)
            .font_weight(weight)
            .child(text.clone())
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if !double || e.click_count() >= 2 {
                    this.edit_cfg_cell(key.clone(), text.clone(), commit.clone(), window, cx);
                }
            }))
            .into_any_element()
    }

    fn edit_cfg_cell(&mut self, key: String, current: String, commit: CfgCommit, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(current));
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let k = key.clone();
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            let done = match ev {
                InputEvent::PressEnter { .. } => {
                    match this.ui.cfg_enter_next.get(&k).cloned() {
                        // A configured value: commit and frame the cell below (live2 config.json tableKeys).
                        Some(next) if this.ui.cfg_edit.as_ref().is_some_and(|e| e.key == k) => {
                            let text = st.read(cx).value().to_string();
                            this.ui.cfg_edit = None;
                            commit(this, text, cx);
                            this.frame_cfg_cell(next, window, cx);
                            return;
                        }
                        _ => window.focus(&this.focus, cx),
                    }
                    true
                }
                InputEvent::Blur => true,
                _ => false,
            };
            if done && this.ui.cfg_edit.as_ref().is_some_and(|e| e.key == k) {
                let text = st.read(cx).value().to_string();
                this.ui.cfg_edit = None;
                commit(this, text, cx);
                cx.notify();
            }
        });
        self.ui.cfg_edit = Some(CfgEdit { key, input, _sub: sub });
        cx.notify();
    }

    // ------------------------------------------------------------ panel

    fn render_asm_config_empty(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let main = div()
            .id("acfg-configure")
            .h(noshape_ui::md(33.))
            .px(noshape_ui::spaced(10.5))
            .flex()
            .items_center()
            .gap(px(noshape_ui::icon_gap(6.)))
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, true, pal.panel_hover))
            .child(crate::assets::icon("cfg-filter-list", 20., cx))
            .child(div().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child("Configure Assembly"))
            // Live (dom/assembly-panel-configuration).
            .tooltip(crate::ui::tooltip("Add configuration input to create multiple variants of this assembly"))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_asm_config_input("List", window, cx)))
            .map(|d| crate::ui_script::mark(d, || "button:Add configuration input to create multiple variants of this assembly".into()));
        let whole: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = crate::os_menu::split_place(&whole);
        let caret = div()
            .id("acfg-configure-more")
            .w(noshape_ui::spaced(26.))
            .h(noshape_ui::md(33.))
            .flex()
            .items_center()
            .justify_center()
            .border_l_1()
            .border_color(border)
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, false, pal.panel_hover))
            .child(crate::ui::menu_arrow("drawing-tool-caret", 12., pal.text))
            .on_click(move |e: &ClickEvent, window, cx| Self::kinds_menu(view.clone(), e.position(), Anchor::TopLeft, &whole, window, cx))
            .map(|d| crate::ui_script::mark(d, || "caret:Add configuration input".into()));
        v_flex()
            .items_center()
            .pt(noshape_ui::spaced(8.))
            .child(h_flex().rounded(noshape_ui::corner(5.25)).border_1().border_color(border).bg(crate::theme::p().panel).relative().map(noshape_ui::pane_split).child(main).child(caret).child(probe))
            .child(div().mt(px(noshape_ui::empty_top(105.))).child(crate::ui::empty_art("config-illustration", crate::assets::icon("config-illustration", 160., cx))))
            .child(crate::ui::empty_words(18., (14., 21.), "Make variants of an assembly, with other parts, mates or patterns, or without some of them.", "Learn more about assembly configurations.", "Configurations"))
            .into_any_element()
    }

    /// Column header of a configured parameter: the feature name over the
    /// parameter (two-level header, live 196).
    fn cfg_column_names(&self, target: ConfigTarget, param: &str, cx: &App) -> (String, String) {
        let asm = self.assembly(cx);
        let name = match target {
            ConfigTarget::Instance(id) => asm.and_then(|a| a.instance(id)).map(|i| i.name.clone()),
            ConfigTarget::Mate(id) => asm.and_then(|a| a.mate(id)).map(|m| m.name.clone()),
            ConfigTarget::Pattern(id) => asm.and_then(|a| a.pattern(id)).map(|p| p.name.clone()),
            ConfigTarget::Connector(id) => asm.and_then(|a| a.connectors.iter().find(|c| c.id == id)).map(|c| c.name.clone()),
        };
        (name.unwrap_or_else(|| "Deleted".into()), self.cfg_param_label(target, param, cx))
    }

    /// A column's parameter label; a propagated input reads as the
    /// instance's own input name.
    fn cfg_param_label(&self, target: ConfigTarget, param: &str, cx: &App) -> String {
        match (target, param.strip_prefix(acfg::param::INPUT_PREFIX)) {
            (ConfigTarget::Instance(id), Some(input)) => self.instance_source_input(id, input, cx).map(|i| i.name).unwrap_or_else(|| input.to_string()),
            _ => acfg::param_label(param).to_string(),
        }
    }

    /// The configuration inputs of an instance's source (its Part Studio or
    /// subassembly, of this document or another one).
    fn instance_source_inputs(&self, id: InstanceId, cx: &App) -> Vec<ConfigInput> {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(id)) else { return Vec::new() };
        let of_tab = |doc: &noshape_model::Document, tab: noshape_model::document::TabId| match doc.tab(tab).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => ps.configuration.inputs.clone(),
            Some(TabContent::Assembly(a)) => a.configuration.inputs.clone(),
            _ => Vec::new(),
        };
        match &inst.source {
            InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } | InstanceSource::MirroredPart { studio, .. } | InstanceSource::Sketch { studio, .. } => of_tab(&self.doc.read(cx).session.doc, *studio),
            InstanceSource::Assembly { assembly, .. } => of_tab(&self.doc.read(cx).session.doc, *assembly),
            InstanceSource::External { key, .. } => {
                use noshape_model::assembly::eval::ExternalStudios as _;
                super::AppExternal.studio(key).map(|(d, t)| of_tab(&d, t)).unwrap_or_default()
            }
            InstanceSource::Standard { .. } | InstanceSource::DerivedMirror { .. } => Vec::new(),
        }
    }

    fn instance_source_input(&self, id: InstanceId, input: &str, cx: &App) -> Option<ConfigInput> {
        self.instance_source_inputs(id, cx).into_iter().find(|i| i.id == input)
    }

    /// The Configuration visibility conditions dialog (psb's
    /// `config_visibility`) for every input, or one input (input ⋯).
    fn open_asm_visibility(&mut self, input: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let cfg = noshape_model::configuration::Configuration { inputs: self.asm_configuration(cx).inputs, configured: Vec::new() };
        let values = self.ui.config_values.clone();
        let view = cx.entity().downgrade();
        crate::config_visibility::open(
            cfg,
            values,
            input,
            move |edited, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.edit(noshape_ops::config::EDIT_VISIBILITY, cx, |a| {
                        for e in &edited.inputs {
                            noshape_ops::asm_config::set_visibility(a, &e.id, e.visible_when.clone());
                        }
                    });
                    this.schedule_eval(window, cx);
                });
            },
            window,
            cx,
        );
    }

    /// Input propagation… (input ⋯; live part-studio/443, help Input
    /// propagation): psb's dialog over this assembly's instances whose source
    /// has an input with the same id and kind; ✓ configures the instance's
    /// input to follow the assembly's (`param::INPUT_PREFIX`).
    fn open_asm_input_propagation(&mut self, input: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let cfg = self.asm_configuration(cx);
        let inputs: Vec<(String, String)> = cfg
            .inputs
            .iter()
            .filter(|i| matches!(i.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. }))
            .filter(|i| input.is_none_or(|id| i.id == id))
            .map(|i| (i.id.clone(), i.name.clone()))
            .collect();
        if inputs.is_empty() {
            return;
        }
        let instances: Vec<(InstanceId, String)> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let Some(asm) = self.assembly(cx).cloned() else { return };
        let mut rows: crate::assembly_hooks::PropagationRows = Vec::new();
        for (iid, name) in instances {
            let theirs = self.instance_source_inputs(iid, cx);
            let cells: Vec<Option<bool>> = inputs
                .iter()
                .map(|(id, _)| {
                    let own = cfg.inputs.iter().find(|i| &i.id == id)?;
                    noshape_ops::asm_config::propagation_state(&asm, own, &theirs, iid)
                })
                .collect();
            if cells.iter().any(|c| c.is_some()) {
                rows.push((noshape_model::reference::FeatureId(iid.0), name, cells));
            }
        }
        let checked = rows.iter().map(|r| r.2.iter().map(|c| c.unwrap_or(false)).collect()).collect();
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let view = cx.entity().downgrade();
        let ids: Vec<String> = inputs.iter().map(|i| i.0.clone()).collect();
        let on_confirm: crate::assembly_hooks::OnConfirm = Rc::new(move |picked, _: &mut Window, cx: &mut App| {
            let ids = ids.clone();
            let _ = view.update(cx, |this, cx| this.propagate_asm_inputs(&ids, &picked, cx));
        });
        crate::assembly_hooks::open_propagation_dialog(name, inputs, rows, checked, on_confirm, window, cx);
    }

    /// Configure the picked instances' inputs to follow the assembly's (each
    /// option to the option with the same id; a checkbox to its state).
    fn propagate_asm_inputs(&mut self, ids: &[String], picked: &[(usize, noshape_model::reference::FeatureId)], cx: &mut Context<Self>) {
        let cfg = self.asm_configuration(cx);
        let picked: Vec<(String, InstanceId)> = picked.iter().filter_map(|(k, f)| cfg.inputs.iter().find(|i| i.id == ids[*k]).map(|i| (i.id.clone(), InstanceId(f.0)))).collect();
        if picked.is_empty() {
            return;
        }
        self.edit(noshape_ops::config::INPUT_PROPAGATION, cx, |a| noshape_ops::asm_config::propagate_inputs(a, &picked));
        self.show_cfg_toast("Matching parameters successfully configured.".into(), true, cx);
    }

    fn render_asm_config_input(&mut self, cfg: &acfg::AsmConfiguration, input: &ConfigInput, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let iid = input.id.clone();
        let folded = self.ui.cfg_folded.contains(&iid);
        let current = cfg.value_of(&self.ui.config_values, &iid).unwrap_or_default();
        let default_text = match &input.kind {
            ConfigInputKind::List { options, default } => options.iter().find(|o| &o.id == default).map(|o| o.name.clone()).unwrap_or_default(),
            ConfigInputKind::Checkbox { default } => if *default { "Checked".into() } else { "Unchecked".into() },
            ConfigInputKind::Variable { default, .. } => default.text.clone(),
            ConfigInputKind::Text { default } => default.clone(),
        };
        let configurable = matches!(input.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. });
        let picking = self.ui.cfg_mode.as_ref().is_some_and(|m| m.input == iid);
        let view = cx.entity();
        let (i1, i2, i3) = (iid.clone(), iid.clone(), iid.clone());
        let rename: CfgCommit = Rc::new(move |this, v, cx| {
            let id = i2.clone();
            this.edit(noshape_ops::config::RENAME_INPUT, cx, |a| noshape_ops::asm_config::rename_input(a, &id, &v));
        });
        let name_cell = self.cfg_cell_text(format!("in-name-{iid}"), input.name.clone(), (noshape_ui::text_step(16.), noshape_ui::medium()), true, rename.clone(), cx);
        let header = h_flex()
            .h(noshape_ui::md(35.))
            .flex_none()
            .px(noshape_ui::spaced(6.))
            .joined()
            .gap(noshape_ui::between(4.))
            .bg(noshape_ui::role::surface_band())
            .border_t_1()
            .border_b_1()
            .border_l_1()
            .border_color(grid)
            .map(noshape_ui::table_name)
            .child(
                div()
                    .id(SharedString::from(format!("acfg-fold-{iid}")))
                    .map(|d| noshape_ui::title_fold(d, noshape_ui::length::slot_xs(), noshape_ui::spaced(6.), crate::ui::fold_arrow(!folded, crate::ui::glyph(if folded { "ui-chevron-right" } else { "ui-chevron-down" }, 10., pal.text))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.ui.cfg_folded.remove(&i1) {
                            this.ui.cfg_folded.insert(i1.clone());
                        }
                        cx.notify();
                    })),
            )
            .child(div().flex_none().max_w(noshape_ui::text_width(160.)).child(name_cell))
            .child(div().flex_1().min_w_0().pr(noshape_ui::after_name(4.) - noshape_ui::between(4.)).truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_hint()).child(format!("Default: {default_text}")))
            .when(configurable, |d| {
                d.child(
                    h_flex()
                        .id(SharedString::from(format!("acfg-configure-{iid}")))
                        .min_w_0()
                        .h(noshape_ui::item_height(23.))
                        .pl(noshape_ui::spaced(6.))
                        .pr(noshape_ui::spaced(10.))
                        .gap(noshape_ui::between(2.))
                        .bg(if picking { pal.panel_active } else { pal.panel })
                        .border_1()
                        .border_color(grid)
                        .rounded(noshape_ui::corner(3.5))
                        .map(|d| noshape_ui::pane_switch(d, picking))
                        .cursor_pointer()
                        .when(picking, |d| d.opacity(noshape_ui::greyed(0.5)))
                        .hover(|d| d.bg(pal.panel_hover))
                        .tooltip(crate::ui::tooltip("Choose instances and mate parameters to be driven by this configuration input"))
                        .child(div().flex_none().child(crate::ui::glyph("plus", 14., pal.text)))
                        .child(noshape_ui::cut_label("Configure assembly features").text_size(noshape_ui::text_step(13.)).text_color(pal.text))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            if this.ui.cfg_mode.is_none() {
                                this.start_configure_features(i3.clone(), window, cx);
                            }
                        })),
                )
            })
            .child({
                // Input ⋯: Copy table, Copy input, Rename, Visibility
                // conditions…, Input propagation…, Delete (live 200).
                let (v, iid) = (view.clone(), iid.clone());
                div()
                    .id(SharedString::from(format!("acfg-more-{iid}")))
                    .flex_none()
                    .map(|d| crate::ui_script::mark(d, || format!("config_more:{}", input.name)))
                    .size(noshape_ui::sm(25.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .map(noshape_ui::quiet_icon)
                    .child(crate::assets::icon("more", 20., cx))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (v, iid) = (v.clone(), iid.clone());
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                            let (v1, v2, v3, r, d, c) = (v.clone(), v.clone(), v.clone(), iid.clone(), iid.clone(), iid.clone());
                            m.list_no_icons()
                                .item(crate::os_menu::OsMenuItem::new("Copy table").on_click(move |_, _, cx| v3.update(cx, |this, cx| this.copy_config_table(&c, cx))))
                                .item(crate::os_menu::OsMenuItem::new("Copy input").on_click(move |_, _, cx| v1.update(cx, |this, cx| this.copy_config_inputs(Some(&r), cx))))
                                .item(crate::os_menu::OsMenuItem::new("Rename").on_click({
                                    let (v, r) = (v.clone(), iid.clone());
                                    move |_, window, cx| {
                                        v.update(cx, |this, cx| {
                                            let name = this.asm_configuration(cx).inputs.iter().find(|i| i.id == r).map(|i| i.name.clone()).unwrap_or_default();
                                            let rr = r.clone();
                                            this.edit_cfg_cell(
                                                format!("in-name-{r}"),
                                                name,
                                                Rc::new(move |this, v, cx| {
                                                    let id = rr.clone();
                                                    this.edit(noshape_ops::config::RENAME_INPUT, cx, |a| noshape_ops::asm_config::rename_input(a, &id, &v));
                                                }),
                                                window,
                                                cx,
                                            );
                                        })
                                    }
                                }))
                                // psb's dialogs, for this input (live 200).
                                .item(crate::os_menu::OsMenuItem::new("Visibility conditions…").on_click({
                                    let (v, r) = (v.clone(), iid.clone());
                                    move |_, window, cx| v.update(cx, |this, cx| this.open_asm_visibility(Some(r.clone()), window, cx))
                                }))
                                .item(crate::os_menu::OsMenuItem::new("Input propagation…").on_click({
                                    let (v, r) = (v.clone(), iid.clone());
                                    move |_, window, cx| v.update(cx, |this, cx| this.open_asm_input_propagation(Some(&r), window, cx))
                                }))
                                .separator()
                                .item(crate::os_menu::OsMenuItem::new("Delete").on_click(move |_, _, cx| {
                                    let d = d.clone();
                                    v2.update(cx, |this, cx| {
                                        this.edit(noshape_ops::config::DELETE_INPUT, cx, |a| a.delete_config_input(&d));
                                        this.ui.config_values.0.remove(&d);
                                        cx.notify();
                                    })
                                }))
                        });
                        crate::os_menu::open_anchored(e.position(), Anchor::TopRight, menu, window, cx);
                    })
            });
        let mut section = v_flex().mb(noshape_ui::spaced(10.)).child(header);
        if folded {
            return section.into_any_element();
        }
        let cell = |w: f32| div().w(px(w)).h(noshape_ui::md(ROW_H)).flex_none().px(noshape_ui::field_side(3.)).flex().items_center().border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.));
        let head = |w: f32| cell(w).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).map(noshape_ui::column_title).font_weight(noshape_ui::bold());
        // Column widths: live's grips (`ui::col_grip`), per input table.
        let table = format!("asm-config-{iid}");
        let name_w = crate::ui::col_w(&table, "name", NAME_W);
        let grip = |col: &str, default: f32| crate::ui::col_grip(&table, col, default);
        match &input.kind {
            ConfigInputKind::Variable { default, .. } => {
                let a = iid.clone();
                let commit: CfgCommit = Rc::new(move |this, v, cx| {
                    let a = a.clone();
                    this.edit(noshape_ops::config::EDIT_VARIABLE_INPUT, cx, |asm| noshape_ops::asm_config::set_variable_default(asm, &a, &v));
                });
                let value = self.cfg_cell_text(format!("var-def-{iid}"), default.text.clone(), (noshape_ui::text_step(13.33), noshape_ui::regular()), false, commit, cx);
                let value_w = crate::ui::col_w(&table, "default", COL_W);
                section = section.child(h_flex().border_l_1().border_color(grid).map(noshape_ui::table_top).child(head(name_w).relative().child("Name").child(grip("name", NAME_W))).child(head(value_w).relative().child("Default value").child(grip("default", COL_W))));
                section = section.child(h_flex().border_l_1().border_color(grid).child(cell(name_w).child(format!("#{}", input.id))).child(cell(value_w).child(value)));
            }
            ConfigInputKind::Text { .. } => {}
            _ => {
                let rows: Vec<(String, String)> = match &input.kind {
                    ConfigInputKind::List { options, .. } => options.iter().map(|o| (o.id.clone(), o.name.clone())).collect(),
                    _ => vec![("true".into(), "Checked".into()), ("false".into(), "Unchecked".into())],
                };
                let columns: Vec<(usize, acfg::AsmConfiguredParam)> = cfg.configured.iter().cloned().enumerate().filter(|(_, c)| c.input == iid).collect();
                let col_key = |c: &acfg::AsmConfiguredParam| format!("{:?}-{:?}", c.target, c.param);
                let col_ws: Vec<f32> = columns.iter().map(|(_, c)| crate::ui::col_w(&table, &col_key(c), COL_W)).collect();
                // Two-level header: feature name spanning its parameters.
                let two_level = !columns.is_empty();
                let mut hrow = h_flex().items_start().border_l_1().border_color(grid).map(noshape_ui::table_top).child(head(name_w).relative().h(noshape_ui::md(ROW_H) * if two_level { 2. } else { 1. }).child("Name").child(grip("name", NAME_W)));
                let mut i = 0;
                while i < columns.len() {
                    let t = columns[i].1.target;
                    let span = columns[i..].iter().take_while(|(_, c)| c.target == t).count();
                    let (fname, _) = self.cfg_column_names(t, &columns[i].1.param, cx);
                    let mut sub = h_flex();
                    for (k, (_, c)) in columns[i..i + span].iter().enumerate() {
                        sub = sub.child(head(col_ws[i + k]).relative().child(div().truncate().child(self.cfg_param_label(c.target, &c.param, cx))).child(grip(&col_key(c), COL_W)));
                    }
                    hrow = hrow.child(v_flex().child(head(col_ws[i..i + span].iter().sum()).child(div().truncate().child(fname))).child(sub));
                    i += span;
                }
                section = section.child(hrow);
                for (rk, rname) in &rows {
                    let active = *rk == current;
                    let is_list = matches!(input.kind, ConfigInputKind::List { .. });
                    let editing = self.ui.cfg_edit.as_ref().is_some_and(|e| e.key == format!("opt-{iid}-{rk}"));
                    let name_el: AnyElement = if is_list {
                        let (a, b) = (iid.clone(), rk.clone());
                        let commit: CfgCommit = Rc::new(move |this, v, cx| {
                            let (a, b) = (a.clone(), b.clone());
                            let v = v.trim().to_string();
                            if v.is_empty() {
                                return;
                            }
                            this.edit(noshape_ops::config::RENAME_OPTION, cx, |asm| noshape_ops::asm_config::rename_option(asm, &a, &b, &v));
                        });
                        self.cfg_cell_text(format!("opt-{iid}-{rk}"), rname.clone(), (noshape_ui::text_step(13.33), if active { noshape_ui::medium() } else { noshape_ui::regular() }), true, commit, cx)
                    } else {
                        rname.clone().into_any_element()
                    };
                    let (ia, rka, da, db, vr) = (iid.clone(), rk.clone(), iid.clone(), rk.clone(), view.clone());
                    let mut row = h_flex()
                        .id(SharedString::from(format!("acfg-row-{iid}-{rk}")))
                        .border_l_1()
                        .border_color(grid)
                        .child(
                            cell(name_w)
                                // The runner's row, as the Part Studio's (qa UIS-ASM-CONFIG-ROW-MARK, maker flow 24).
                                .map(|d| crate::ui_script::mark(d, || format!("config_row:{rname}")))
                                .relative()
                                .cursor_pointer()
                                .id("acfg-row-name") // without an id nothing is drawn again as the pointer comes
                                .map(|d| noshape_ui::answering(d, editing))
                                .pl(noshape_ui::field_side(6.))
                                .when(active, |d| d.text_color(noshape_ui::role::accent_fill()).child(noshape_ui::row_in_use(3., noshape_ui::role::accent_fill())))
                                .child(name_el),
                        )
                        // Clicking a row makes it the current configuration.
                        .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                            if e.click_count() == 1 {
                                this.set_active_config(&ia, rka.clone(), window, cx);
                            }
                        }))
                        // Live workflow 24 (as the Part Studio's, live 1717): Switch to "X" and Delete row (not the current
                        // row), Set as default (not the default), Duplicate row, Move up / down by position.
                        .when(is_list, |d| {
                            let ri = rows.iter().position(|(k, _)| k == rk).unwrap_or(0);
                            let n = rows.len();
                            let is_default = matches!(&input.kind, ConfigInputKind::List { default, .. } if default == rk);
                            let row_name = rname.clone();
                            d.os_context_menu(move |m, _, _| {
                                type OptEdit = Rc<dyn Fn(&mut noshape_model::assembly::Assembly, &str, &str)>;
                                let op = |label: &str, undo: &'static str, f: OptEdit| {
                                    let (v, a, b) = (vr.clone(), da.clone(), db.clone());
                                    crate::os_menu::OsMenuItem::new(label.to_string()).on_click(move |_, _, cx| {
                                        let (a, b, f) = (a.clone(), b.clone(), f.clone());
                                        v.update(cx, |this, cx| this.edit(undo, cx, |asm| f(asm, &a, &b)));
                                    })
                                };
                                let mv = |by: isize| -> OptEdit { Rc::new(move |asm, a, b| noshape_ops::asm_config::move_option(asm, a, b, by)) };
                                let (vs, sa, sb) = (vr.clone(), da.clone(), db.clone());
                                m.when(!active, |m| {
                                    m.item(crate::os_menu::OsMenuItem::new(format!("Switch to \"{row_name}\"")).on_click(move |_, w, cx| {
                                        let (a, b) = (sa.clone(), sb.clone());
                                        vs.update(cx, |this, cx| this.set_active_config(&a, b, w, cx));
                                    }))
                                })
                                .when(!is_default, |m| m.item(op("Set as default", noshape_ops::config::SET_DEFAULT_OPTION, Rc::new(noshape_ops::asm_config::set_default_option))))
                                .item(op("Duplicate row", noshape_ops::config::DUPLICATE_OPTION, Rc::new(|asm, a, b| {
                                    noshape_ops::asm_config::duplicate_option(asm, a, b);
                                })))
                                .when(ri > 0, |m| m.item(op("Move up", noshape_ops::config::MOVE_OPTION, mv(-1))))
                                .when(ri + 1 < n, |m| m.item(op("Move down", noshape_ops::config::MOVE_OPTION, mv(1))))
                                .when(!active, |m| m.item(op("Delete row", noshape_ops::config::DELETE_OPTION, Rc::new(noshape_ops::asm_config::delete_option)).icon_name("menu-delete")))
                            })
                        });
                    for (k, (ci, c)) in columns.iter().enumerate() {
                        let el = self.cfg_value_cell(*ci, c, rk, cx);
                        // The active configuration's values are bold (live2 config.json cellColours).
                        row = row.child(cell(col_ws[k]).when(active, |d| d.font_weight(noshape_ui::bold())).child(el));
                    }
                    section = section.child(row);
                }
                // The italic "Name" row adds a configuration (List).
                if matches!(input.kind, ConfigInputKind::List { .. }) {
                    let key = format!("opt-new-{iid}");
                    let commit = Self::add_option_commit(iid.clone());
                    let editing = self.ui.cfg_edit.as_ref().is_some_and(|e| e.key == key);
                    let el = self.cfg_cell_text(key, String::new(), (noshape_ui::text_step(13.33), noshape_ui::regular()), false, commit, cx);
                    section = section.child(
                        h_flex().border_l_1().border_color(grid).child(
                            cell(name_w)
                                .relative()
                                .child(el)
                                .when(!editing, |d| d.child(div().absolute().left(noshape_ui::field_side(6.)).top_0().bottom_0().flex().items_center().italic().text_size(noshape_ui::text_step(14.)).text_color(pal.text_faint).child("Name"))),
                        ),
                    );
                }
                if columns.is_empty() {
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
                                .child(div().font_weight(noshape_ui::bold()).child("No assembly features are configured"))
                                .child("Right click patterns, mates, or instances to configure them."),
                        ),
                    );
                }
            }
        }
        section.into_any_element()
    }

    /// A configured value: a checkbox (Unsuppressed, Offset) or an
    /// editable expression.
    fn cfg_value_cell(&mut self, ci: usize, c: &acfg::AsmConfiguredParam, key: &str, cx: &mut Context<Self>) -> AnyElement {
        let val = c.values.get(key).cloned();
        let kk = key.to_string();
        if let Some(ParamValue::Bool(b)) = val {
            return div()
                .flex_1()
                .flex()
                .map(noshape_ui::column_mark)
                .child(crate::ui::os_checkbox(SharedString::from(format!("acv-{ci}-{key}")), "", b).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let kk = kk.clone();
                    this.edit(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |a| noshape_ops::asm_config::set_cell(a, ci, &kk, ParamValue::Bool(!b)));
                })))
                .into_any_element();
        }
        // A propagated input: the instance's option, chosen from its own list.
        // A select parameter (a connector's Rotation axis / Reorient secondary axis, live 2209): its options.
        let select = match (&val, c.param.strip_prefix(acfg::param::INPUT_PREFIX), c.target) {
            (Some(ParamValue::Text(t)), Some(input), ConfigTarget::Instance(iid)) => Some((t.clone(), match self.instance_source_input(iid, input, cx).map(|i| i.kind) {
                Some(ConfigInputKind::List { options, .. }) => options.into_iter().map(|o| (o.id, o.name)).collect::<Vec<(String, String)>>(),
                Some(ConfigInputKind::Checkbox { .. }) => vec![("true".into(), "Checked".into()), ("false".into(), "Unchecked".into())],
                _ => Vec::new(),
            })),
            (Some(ParamValue::Text(t)), None, _) => acfg::param_options(&c.param).map(|o| (t.clone(), o.iter().map(|x| (x.to_string(), x.to_string())).collect())),
            _ => None,
        };
        if let Some((t, options)) = select {
            let t = &t;
            let label = options.iter().find(|(id, _)| id == t).map(|(_, n)| n.clone()).unwrap_or_else(|| t.clone());
            let view = cx.entity();
            return div()
                .id(SharedString::from(format!("acv-sel-{ci}-{key}")))
                .flex_1()
                .h_full()
                .px(noshape_ui::outside_field(3.))
                .flex()
                .items_center()
                .cursor_pointer()
                .child(h_flex().w_full().child(div().flex_1().truncate().text_size(noshape_ui::text_step(14.)).child(label)).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::text_primary())))
                .os_dropdown_menu(SharedString::from(format!("acv-dd-{ci}-{key}")), true, move |mut menu, _, _| {
                    for (id, name) in options.clone() {
                        let (v, kk) = (view.clone(), kk.clone());
                        menu = menu.item(crate::os_menu::OsMenuItem::new(name).on_click(move |_, _, cx| {
                            let (kk, id) = (kk.clone(), id.clone());
                            v.update(cx, |this, cx| {
                                this.edit(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |a| noshape_ops::asm_config::set_cell(a, ci, &kk, ParamValue::Text(id)));
                            })
                        }));
                    }
                    menu
                })
                .into_any_element();
        }
        let text = match &val {
            Some(ParamValue::Expr(e)) => e.text.clone(),
            _ => String::new(),
        };
        let commit: CfgCommit = Rc::new(move |this, v, cx| {
            let kk = kk.clone();
            this.edit(noshape_ops::config::EDIT_CONFIGURED_VALUE, cx, |a| noshape_ops::asm_config::set_cell(a, ci, &kk, ParamValue::Expr(ExprValue::new(v.trim()))));
        });
        let cell = format!("cv-{ci}-{key}");
        let rows: Vec<String> = match self.asm_configuration(cx).inputs.iter().find(|i| i.id == c.input).map(|i| i.kind.clone()) {
            Some(ConfigInputKind::List { options, .. }) => options.into_iter().map(|o| o.id).collect(),
            _ => Vec::new(),
        };
        if let Some(below) = rows.iter().position(|r| r == key).and_then(|i| rows.get(i + 1)) {
            self.ui.cfg_enter_next.insert(cell.clone(), format!("cv-{ci}-{below}"));
        }
        self.cfg_value_text(cell, text, commit, cx)
    }

    /// A configured value (live 10-27, CONFIG-CELL-EDIT, as the Part Studio's): a click frames the cell (blue 2 px),
    /// typing on it replaces the value, Enter edits it, Esc unframes; a double-click edits with the value selected.
    fn cfg_value_text(&mut self, key: String, text: String, commit: CfgCommit, cx: &mut Context<Self>) -> AnyElement {
        if self.ui.cfg_edit.as_ref().is_some_and(|e| e.key == key) {
            return self.cfg_cell_text(key, text, (noshape_ui::text_step(13.33), noshape_ui::regular()), false, commit, cx);
        }
        let framed = self.ui.cfg_framed.as_ref().filter(|(k, ..)| *k == key).map(|(_, f, _)| f.clone());
        let (k1, k2, t1, t2, c1, c2) = (key.clone(), key.clone(), text.clone(), text.clone(), commit.clone(), commit);
        div()
            .id(SharedString::from(format!("acfg-{key}")))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .map(|d| noshape_ui::cell_editor(d, framed.is_some(), noshape_ui::role::accent_fill()))
            .when_some(framed, |d, f| {
                // An "Input" context: the assembly's single-key shortcuts stay quiet while typing here.
                d.key_context("Input").track_focus(&f).on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                    let k = &e.keystroke;
                    let plain = !(k.modifiers.control || k.modifiers.alt || k.modifiers.platform);
                    if k.key == "escape" {
                        this.ui.cfg_framed = None;
                    } else if k.key == "enter" {
                        this.edit_cfg_cell(k1.clone(), t1.clone(), c1.clone(), window, cx);
                    } else if let Some(ch) = k.key_char.clone().filter(|_| plain) {
                        this.edit_cfg_cell(k1.clone(), t1.clone(), c1.clone(), window, cx);
                        if let Some(e) = &this.ui.cfg_edit {
                            e.input.update(cx, |s, cx| s.set_value(ch, window, cx));
                        }
                    } else {
                        return;
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
            })
            .child(div().min_w_0().truncate().pl(noshape_ui::spaced(3.)).text_size(noshape_ui::text_step(13.33)).child(text))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if e.click_count() >= 2 {
                    this.ui.cfg_framed = None;
                    this.edit_cfg_cell(k2.clone(), t2.clone(), c2.clone(), window, cx);
                } else {
                    this.frame_cfg_cell(k2.clone(), window, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    /// Frame configured value cell `key`: it takes the keyboard, and losing it unframes it.
    pub(super) fn frame_cfg_cell(&mut self, key: String, window: &mut Window, cx: &mut Context<Self>) {
        let f = cx.focus_handle();
        window.focus(&f, cx);
        let k = key.clone();
        let sub = cx.on_blur(&f, window, move |this, _, cx| {
            if this.ui.cfg_framed.as_ref().is_some_and(|(x, ..)| *x == k) {
                this.ui.cfg_framed = None;
                cx.notify();
            }
        });
        self.ui.cfg_framed = Some((key, f, sub));
        cx.notify();
    }

    fn copy_config_table(&mut self, input: &str, cx: &mut Context<Self>) {
        let cfg = self.asm_configuration(cx);
        let Some(inp) = cfg.inputs.iter().find(|i| i.id == input) else { return };
        let rows: Vec<(String, String)> = match &inp.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| (o.id.clone(), o.name.clone())).collect(),
            ConfigInputKind::Checkbox { .. } => vec![("true".into(), "Checked".into()), ("false".into(), "Unchecked".into())],
            _ => Vec::new(),
        };
        let cols: Vec<&acfg::AsmConfiguredParam> = cfg.configured.iter().filter(|c| c.input == input).collect();
        let mut out = String::from("Name");
        for c in &cols {
            let (f, p) = self.cfg_column_names(c.target, &c.param, cx);
            out.push_str(&format!("\t{f} {p}"));
        }
        out.push('\n');
        for (k, n) in rows {
            out.push_str(&n);
            for c in &cols {
                let v = match c.values.get(&k) {
                    Some(ParamValue::Bool(b)) => b.to_string(),
                    Some(ParamValue::Expr(e)) => e.text.clone(),
                    _ => String::new(),
                };
                out.push('\t');
                out.push_str(&v);
            }
            out.push('\n');
        }
        cx.write_to_clipboard(ClipboardItem::new_string(out));
    }

    /// Copy input (`Some`) / Copy all inputs: to the configuration clipboard, as live (no edit), with its toast: the
    /// input's name for one, "Inputs copied." for several (live asm-config-input-menu-copy-input: "Configuration copied.").
    fn copy_config_inputs(&mut self, input: Option<&str>, cx: &mut Context<Self>) {
        let inputs: Vec<_> = self.asm_configuration(cx).inputs.into_iter().filter(|i| input.is_none_or(|id| i.id == id)).collect();
        let toast = match inputs.as_slice() {
            [one] => format!("{} copied.", one.name),
            _ => "Inputs copied.".to_string(),
        };
        crate::config_visibility::copy_inputs(inputs);
        self.show_cfg_toast(toast, true, cx);
    }

    fn render_add_asm_config_input(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let main = div()
            .id("acfg-add-input")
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
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_asm_config_input("List", window, cx)))
            .map(|d| crate::ui_script::mark(d, || "button:Add configuration input to create multiple variants of this assembly".into()));
        let whole: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let probe = crate::os_menu::split_place(&whole);
        let caret = div()
            .id("acfg-add-input-more")
            .flex_none()
            .w(noshape_ui::spaced(22.))
            .h(noshape_ui::md(28.))
            .flex()
            .items_center()
            .justify_center()
            .border_l_1()
            .border_color(border)
            .cursor_pointer()
            .map(|d| noshape_ui::pane_half(d, false, pal.panel_hover))
            .child(crate::ui::glyph("ui-caret-up", 10., pal.text))
            .on_click(move |e: &ClickEvent, window, cx| Self::kinds_menu(view.clone(), e.position(), Anchor::BottomLeft, &whole, window, cx))
            .map(|d| crate::ui_script::mark(d, || "caret:Add configuration input".into()));
        h_flex().min_w_0().rounded(px(noshape_ui::t().radius.control)).border_1().border_color(border).bg(pal.panel).relative().map(noshape_ui::pane_split).child(main).child(caret).child(probe).into_any_element()
    }

    /// The Configurations box's fields; making one needs the window, which the box's own drawing hasn't.
    pub(super) fn ensure_cfg_values(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = |i: &ConfigInput| matches!(i.kind, ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. });
        if !self.assembly(cx).is_some_and(|a| a.configuration.inputs.iter().any(typed)) {
            return;
        }
        let cfg = self.asm_configuration(cx);
        let units = self.units(cx);
        let (_, effective) = cfg.inputs_only().visibility(&self.ui.config_values);
        for input in cfg.inputs.iter().filter(|i| typed(i)) {
            let good = effective.0.get(&input.id).cloned().unwrap_or_default();
            let refused = self.ui.cfg_refused.get(&input.id).cloned();
            let field = self.ui.cfg_values.get_mut(&input.id);
            let focused = field.as_ref().is_some_and(|f| f.input.read(cx).focus_handle(cx).is_focused(window));
            let value = match (&refused, focused) {
                (Some(text), _) => text.clone(),
                (None, true) => good.clone(),
                (None, false) => noshape_ops::config::rest_text(input, &good, &units),
            };
            if let Some(field) = field {
                let back = refused.is_some().then(|| SharedString::from(good));
                if field.last == value {
                    if let Some(back) = back {
                        field.input.update(cx, |s, _| s.set_escape_text(back, window));
                    }
                    continue;
                }
                // Being typed in: what stands there stays until Enter or a click elsewhere.
                if focused && field.input.read(cx).value() != field.last.as_str() {
                    continue;
                }
                field.last.clone_from(&value);
                field.input.update(cx, |s, cx| {
                    s.set_value(value, window, cx);
                    if focused {
                        s.select_all(window, cx);
                    }
                    // Escape goes back to the last value taken.
                    if let Some(back) = back {
                        s.set_escape_text(back, window);
                    }
                });
                continue;
            }
            let st = cx.new(|cx| InputState::new(window, cx).default_value(value.clone()));
            let id = input.id.clone();
            let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
                if !matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    return;
                }
                let text = st.read(cx).value().to_string();
                if this.cfg_value_emptied(&id, &text, cx) {
                    let was = this.ui.cfg_values.get(&id).map(|f| f.last.clone()).unwrap_or_default();
                    crate::ui::put_back(st, was, window, cx);
                    return;
                }
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    st.update(cx, |s, cx| s.select_all(window, cx));
                }
                this.commit_cfg_value(&id, text, window, cx);
            });
            self.ui.cfg_values.insert(input.id.clone(), CfgValue { input: st, last: value, _sub: sub });
        }
    }

    /// A variable's field left empty: the text from before comes back (a text may be empty).
    fn cfg_value_emptied(&self, id: &str, text: &str, cx: &App) -> bool {
        text.trim().is_empty() && self.asm_configuration(cx).inputs.iter().any(|i| i.id == id && matches!(i.kind, ConfigInputKind::Variable { .. }))
    }

    /// A value typed in the box; one out of range or not a value stays in its field and isn't applied, as in a Part Studio.
    fn commit_cfg_value(&mut self, id: &str, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.asm_configuration(cx).inputs.into_iter().find(|i| i.id == id) else { return };
        let Some(field) = self.ui.cfg_values.get_mut(id).filter(|f| f.last != text) else { return };
        field.last.clone_from(&text);
        let units = self.units(cx);
        let value = noshape_ops::config::typed_value(&input, text, &units);
        if noshape_ops::config::value_refused(&input, &value, &units) {
            self.ui.cfg_refused.insert(id.to_string(), value);
            cx.notify();
            return;
        }
        self.ui.cfg_refused.remove(id);
        self.set_active_config(id, value, window, cx);
    }

    /// The docked 712 px Configuration panel.
    /// The Configurations panel's "Filter inputs" field (made on first use).
    pub(super) fn ensure_cfg_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.cfg_filter.is_some() {
            return;
        }
        let f = cx.new(|cx| InputState::new(window, cx));
        self.ui.cfg_filter_sub = Some(cx.subscribe(&f, |_, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        self.ui.cfg_filter = Some(f);
    }

    pub(super) fn render_asm_config_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = p();
        let cfg = self.asm_configuration(cx);
        let empty = cfg.inputs.is_empty();
        let tab = |id: &'static str, label: &'static str, on: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex_1()
                .h(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(13.33))
                .font_weight(noshape_ui::medium())
                .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                .when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .map(|d| noshape_ui::tab_label(d, label, id == "acfg-tab-configs"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.ui.cfg_props_tab = id == "acfg-tab-props";
                    cx.notify();
                }))
        };
        let title = if empty {
            div()
                .h(noshape_ui::md(26.))
                // Level with the same title in a Variable Studio.
                .when(noshape_ui::floating(), |d| d.mt(px(noshape_ui::t().space.xs)))
                .flex()
                .items_center()
                .justify_center()
                .border_b_2()
                .border_color(noshape_ui::role::accent_fill())
                .text_size(noshape_ui::text_step(13.33))
                .font_weight(noshape_ui::medium())
                .text_color(noshape_ui::role::accent_fill())
                .map(noshape_ui::boxed_pane_name)
                .child("Configurations")
                .into_any_element()
        } else {
            h_flex().map(noshape_ui::page_tabs).child(tab("acfg-tab-configs", "Configurations", !self.ui.cfg_props_tab, cx)).child(tab("acfg-tab-props", "Configured assembly properties", self.ui.cfg_props_tab, cx)).into_any_element()
        };
        let body: AnyElement = if empty {
            self.render_asm_config_empty(cx)
        } else if self.ui.cfg_props_tab {
            self.render_cfg_properties(&cfg, cx)
        } else {
            // Filter row as in the Part Studio panel (the same Onshape
            // component): funnel, "Filter inputs" (name filter), the kind
            // toggles "Show only … inputs", and ⋯ (Copy all inputs,
            // Collapse / Expand all inputs).
            let query = self.ui.cfg_filter.as_ref().map(|f| f.read(cx).value().trim().to_lowercase()).unwrap_or_default();
            let filter_el: AnyElement = match &self.ui.cfg_filter {
                Some(f) => div()
                    .flex_1()
                    .child(crate::os_ui::filter_field(f, false, gpui_kit::base::input::input_frame(
                        div()
                            .relative()
                            .h(noshape_ui::item_height(30.))
                            .border_1()
                            .border_color(pal.border_strong)
                            .rounded(px(noshape_ui::t().radius.small))
                            .flex()
                            .items_center()
                            .map(noshape_ui::input_box)
                            .child(crate::ui::input_with_placeholder(f, "Filter inputs", cx).appearance(false).small().text_size(noshape_ui::text_step(13.)).pl(noshape_ui::spaced(6.))),
                    ), cx))
                    .into_any_element(),
                None => div().flex_1().into_any_element(),
            };
            let kinds = [("cfg-filter-list", "list"), ("cfg-filter-checkbox", "checkbox"), ("cfg-filter-variable", "configuration variable")];
            // (44 px with a 30 px box, as the Part Studio's: live workflow 24 s20.)
            let mut row = h_flex().joined().h(noshape_ui::lg(44.)).gap(noshape_ui::between(6.)).map(noshape_ui::filter_line).px(noshape_ui::inset(4.)).when(!noshape_ui::floating(), |d| d.child(crate::ui::glyph("filter", 16., pal.text))).child(filter_el);
            for (k, (icon, what)) in kinds.into_iter().enumerate() {
                let only = self.ui.cfg_only_kinds[k];
                row = row.child(
                    noshape_ui::filter_toggle(div().id(SharedString::from(format!("acfg-kind-{k}"))), only, crate::assets::icon(icon, 20., cx), |d| {
                        noshape_ui::icon_tool(d.size(noshape_ui::sm(26.)).rounded(noshape_ui::sm_corner(3.)), true, only, [pal.panel_active, pal.panel_hover])
                    })
                        .tooltip(crate::ui::tooltip(format!("Show only {what} inputs")))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.ui.cfg_only_kinds[k] = !this.ui.cfg_only_kinds[k];
                            cx.notify();
                        })),
                );
            }
            let ids: Vec<String> = cfg.inputs.iter().map(|i| i.id.clone()).collect();
            let all_folded = !ids.is_empty() && ids.iter().all(|id| self.ui.cfg_folded.contains(id));
            let view = cx.entity();
            row = row.child(
                div().id("acfg-panel-more").map(|d| crate::ui_script::mark(d, || "config_more:".into())).size(noshape_ui::sm(26.)).flex().items_center().justify_center().cursor_pointer().map(noshape_ui::quiet_icon).child(crate::assets::icon("more", 20., cx)).on_click(move |e: &ClickEvent, window, cx| {
                    let (view, ids) = (view.clone(), ids.clone());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                        let (v1, v2, ids) = (view.clone(), view.clone(), ids.clone());
                        let several = ids.len() > 1;
                        let mut m = m.list_no_icons().item(crate::os_menu::OsMenuItem::new("Copy all inputs").on_click(move |_, _, cx| {
                            v1.update(cx, |this, cx| this.copy_config_inputs(None, cx))
                        }));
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
                        // Live (Part Studio panel 434): then Visibility
                        // conditions… and Input propagation… for every input.
                        let (v3, v4) = (view.clone(), view.clone());
                        m.item(crate::os_menu::OsMenuItem::new("Visibility conditions…").on_click(move |_, window, cx| v3.update(cx, |this, cx| this.open_asm_visibility(None, window, cx))))
                            .item(crate::os_menu::OsMenuItem::new("Input propagation…").on_click(move |_, window, cx| v4.update(cx, |this, cx| this.open_asm_input_propagation(None, window, cx))))
                    });
                    crate::os_menu::open(e.position(), menu, window, cx);
                }),
            );
            let mut col = v_flex().child(row);
            let only = self.ui.cfg_only_kinds;
            let mut shown = 0;
            for input in cfg.inputs.clone() {
                let kind_ix = match input.kind {
                    ConfigInputKind::List { .. } => 0,
                    ConfigInputKind::Checkbox { .. } => 1,
                    _ => 2,
                };
                if (only.iter().any(|o| *o) && !only[kind_ix]) || (!query.is_empty() && !input.name.to_lowercase().contains(&query)) {
                    continue;
                }
                shown += 1;
                col = col.child(self.render_asm_config_input(&cfg, &input, cx));
            }
            // Live2 config.json: a kind toggle (or the filter) leaving no input shows "No results found".
            if shown == 0 {
                col = col.child(noshape_ui::empty_line(div().px(noshape_ui::spaced(10.)).py(noshape_ui::spaced(12.)).text_size(noshape_ui::text_step(14.)).text_color(pal.text_muted)).child("No results found"));
            }
            col.into_any_element()
        };
        crate::ui::right_docked_resizable(v_flex().id("acfg-pane").relative())
            .w_full()
            .h_full()
            .occlude()
            .bg(noshape_ui::role::surface_panel())
            .text_color(noshape_ui::role::text_primary())
            .child(div().pt(noshape_ui::spaced(4.)).child(title))
            .child(v_flex().id("acfg-body").map(|d| noshape_ui::pane_tables(d, 0.)).flex_1().min_h_0().overflow_y_scroll().child(body))
            .child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .flex_none()
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1()
                    .border_l_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::page_foot)
                    .child(div().flex_1().min_w_0().px(px(noshape_ui::side_room(10.))).flex().justify_center().when(!empty, |d| d.child(self.render_add_asm_config_input(cx))))
                    .child(div().pr(px(noshape_ui::side_room(10.))).child(crate::ui::help_mark("Configurations", noshape_ui::role::icon_help_faint()))),
            )
            .into_any_element()
    }

    /// "Configured assembly properties": per configuration, the assembly's
    /// name in it.
    fn render_cfg_properties(&self, cfg: &acfg::AsmConfiguration, cx: &App) -> AnyElement {
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let cell = |w: f32| div().w(px(w)).h(noshape_ui::md(34.)).flex_none().px(noshape_ui::field_side(3.)).flex().items_center().border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.));
        let mut col = v_flex().pt(noshape_ui::spaced(6.)).child(h_flex().border_l_1().border_t_1().border_color(grid).child(cell(180.).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).map(noshape_ui::column_title).font_weight(noshape_ui::bold()).child("Configuration")).child(cell(180.).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).map(noshape_ui::column_title).font_weight(noshape_ui::bold()).child("Name")));
        if let Some(ConfigInput { kind: ConfigInputKind::List { options, .. }, .. }) = cfg.inputs.first() {
            for o in options {
                col = col.child(h_flex().border_l_1().border_color(grid).child(cell(180.).child(crate::ui::user_text(o.name.clone()))).child(cell(180.).child(crate::ui::user_text(name.clone()))));
            }
        }
        col.into_any_element()
    }

    /// The "Configurations [▦][▾]" box above the instance list (live 191,
    /// dom/panel-configuration-left-box.txt): one "Configuration ▾ Default"
    /// row per input.
    pub(super) fn render_asm_config_box(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pal = p();
        let cfg = self.asm_configuration(cx);
        if cfg.inputs.is_empty() {
            return None;
        }
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let whole: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
        let split = h_flex()
            .relative()
            .child(crate::os_menu::split_place(&whole))
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(border)
            .map(noshape_ui::pane_split)
            .child(
                div()
                    .id("acfgbox-panel")
                    .w(noshape_ui::text_width(35.))
                    .h(noshape_ui::md(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_half(d, true, pal.panel_hover))
                    .child(crate::assets::icon("configuration-visibiliity", 20., cx))
                    .tooltip(crate::ui::tooltip("Modify visibility conditions"))
                    // Live: the Configuration visibility conditions dialog for
                    // every input (psb's config_visibility).
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_asm_visibility(None, window, cx))),
            )
            .child(
                div()
                    .id("acfgbox-more")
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
                    .on_click(move |e: &ClickEvent, window, cx| Self::kinds_menu(view.clone(), e.position(), Anchor::TopLeft, &whole, window, cx)),
            );
        // New: the rows, the fields and the split button begin and end where the filter box under them does, and the names
        // start on the line of "Instances". The title and each setting are as high as in a Part Studio's box.
        let new = noshape_ui::floating();
        let row_h = px(noshape_ui::setting_row(28.));
        let name_side = |own: f32| if new { noshape_ui::text_inset() } else { noshape_ui::spaced(own) };
        let mut col = v_flex()
            .flex_none()
            .px(if new { noshape_ui::nudge(0.) } else { noshape_ui::spaced(4.) })
            .pt(noshape_ui::spaced(4.))
            .pb(noshape_ui::spaced(6.))
            .border_b_1()
            .border_color(pal.border)
            .map(noshape_ui::list_group)
            .when(new, |d| d.pt(px(0.)).gap_0().pb(px(noshape_ui::row_gap(0.) / 2.)))
            .child(h_flex().h(if new { row_h } else { noshape_ui::md(30.) }).pb(px(noshape_ui::row_gap(0.))).justify_between().child(div().debug_selector(|| "acfgbox-title".into()).pl(name_side(0.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Configurations")).child(split.debug_selector(|| "acfgbox-split".into())));
        // Visibility conditions: hidden inputs and options don't show.
        let (shown, effective) = cfg.inputs_only().visibility(&self.ui.config_values);
        for (input, vis) in cfg.inputs.iter().zip(&shown) {
            if !vis.visible {
                continue;
            }
            let current = effective.0.get(&input.id).cloned().unwrap_or_default();
            let iid = input.id.clone();
            let control: AnyElement = match &input.kind {
                ConfigInputKind::List { options, .. } => {
                    let options: Vec<_> = options.iter().filter(|o| vis.options.contains(&o.id)).collect();
                    let ix = options.iter().position(|o| o.id == current).unwrap_or(0);
                    let ids: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
                    let v = cx.entity();
                    crate::os_ui::user_select_field(SharedString::from(format!("acfgbox-sel-{iid}")), options.iter().map(|o| o.name.clone()).collect(), ix, move |i, window, cx| {
                        let (iid, id) = (iid.clone(), ids[i].clone());
                        v.update(cx, |this, cx| this.set_active_config(&iid, id, window, cx));
                    })
                    .h(noshape_ui::md(26.))
                    .when(!noshape_ui::floating(), |d| d.border_0())
                    .into_any_element()
                }
                ConfigInputKind::Checkbox { .. } => {
                    let on = current == "true";
                    let id = SharedString::from(format!("acfgbox-cb-{iid}"));
                    let click = cx.listener(move |this, _: &ClickEvent, window, cx| this.set_active_config(&iid, (!on).to_string(), window, cx));
                    if noshape_ui::switches() {
                        let name = div().debug_selector(|| format!("acfgbox-label-{}", input.id)).text_size(noshape_ui::text_step(12.)).text_color(pal.text_muted).child(crate::ui::user_text(input.name.clone()));
                        let row = crate::ui::os_checkbox_focused(id.clone(), name, on, false).debug_selector(move || id.to_string()).on_click(click);
                        col = col.child(h_flex().min_h(row_h).child(row));
                        continue;
                    }
                    crate::ui::os_checkbox(id, "", on).on_click(click).into_any_element()
                }
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => match self.ui.cfg_values.get(&input.id) {
                    Some(field) => {
                        let (text, units) = (field.input.read(cx).value(), self.units(cx));
                        let bad = noshape_ops::config::value_refused(input, &text, &units);
                        let tip = noshape_ops::config::value_tip(input, &text, &units);
                        let label = input.name.clone();
                        div()
                            .id(SharedString::from(format!("acfgbox-val-{iid}")))
                            .tooltip(crate::ui::tooltip(tip))
                            .map(|d| crate::ui_script::mark(d, || format!("field:{label}")))
                            .child(crate::ui::config_value_field(&field.input, bad, matches!(input.kind, ConfigInputKind::Variable { .. })))
                            .into_any_element()
                    }
                    None => div().text_size(noshape_ui::text_step(14.)).text_color(pal.text).child(current).into_any_element(),
                },
            };
            let name = div().debug_selector(|| format!("acfgbox-label-{}", input.id)).text_size(noshape_ui::text_step(12.)).text_color(pal.text_muted).child(crate::ui::user_text(input.name.clone()));
            let field = div().debug_selector(|| format!("acfgbox-field-{}", input.id)).child(control);
            col = col.child(if new {
                noshape_ui::config_box_row(name, None, field)
            } else {
                h_flex().min_h(noshape_ui::md(28.)).gap(noshape_ui::spaced(4.)).child(name.flex_none().pl(name_side(3.)).truncate()).child(field.flex_1().min_w_0())
            });
        }
        Some(col.into_any_element())
    }
}
