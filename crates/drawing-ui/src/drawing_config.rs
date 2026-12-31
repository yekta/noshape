//! Drawing editor: Sheets panel › reference row › Change configuration...
//! (live behaviours S6): a panel docked right of the Sheets panel with the
//! document, its workspace, the Part Studio or assembly and one row per configuration
//! input; ✓ shows the chosen configuration in the row's views, on every
//! sheet (one edit).

use crate::drawing_view::*;
use crate::theme::p;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use noshape_model::configuration::{ConfigInputKind, ConfigValues, Configuration};
use noshape_model::document::TabId;
use noshape_model::drawing::views::SourceKey;
use noshape_scene::drawing_tools::view_edit::Reference;

/// The Change configuration panel's state.
pub struct ChangeConfigDlg {
    pub tab: TabId,
    pub part: Option<noshape_model::BodyId>,
    /// The version the reference shows (its `SourceKey::version`).
    pub version: Option<String>,
    pub values: ConfigValues,
    /// What can be picked: the source's inputs as the drawing shows it.
    inputs: Configuration,
    /// Cut list table › Change configuration...: the table configured (only
    /// it changes; live request 1638 (b)); None: `views`.
    pub table: Option<u64>,
    /// The views that change (sheet, view), each with its family: the row's, or a view's own.
    pub views: Vec<(usize, noshape_model::drawing::ViewId)>,
    /// Variable / text inputs: (input id, field).
    fields: Vec<(String, Entity<InputState>)>,
    /// List inputs: (input id, its keyboard focus).
    list_focus: Vec<(String, FocusHandle)>,
}

impl DrawingEditor {
    /// The document a reference shows: this one, or a version its views loaded.
    fn reference_doc<'a>(&'a self, version: Option<&str>, cx: &'a App) -> Option<&'a noshape_model::Document> {
        match version {
            Some(v) => self.version_docs.get(v),
            None => Some(&self.doc.read(cx).session.doc),
        }
    }

    /// The configuration inputs of a reference's Part Studio or assembly.
    pub(crate) fn reference_inputs(&self, tab: TabId, version: Option<&str>, cx: &App) -> Configuration {
        self.reference_doc(version, cx).and_then(|d| d.tab(tab)).map(|t| noshape_model::assembly::config::inputs_of(&t.content)).unwrap_or_default()
    }

    /// The inputs of the source at `values` as the drawing shows it: on an out-of-date drawing the last Update's (live
    /// hm1231-drw-ood-cfgnew: an option added since isn't in Change configuration…'s list).
    fn shown_inputs(&self, of: &Reference, values: &ConfigValues, cx: &App) -> Configuration {
        let shown = |k: &SourceKey| k.tab == of.tab && k.version == of.version && k.config == *values;
        let states = self.load_old_state(cx);
        let old = states.iter().find(|(_, keys)| keys.iter().any(shown)).and_then(|(doc, _)| doc.tab(of.tab));
        old.map(|t| noshape_model::assembly::config::inputs_of(&t.content)).filter(|c| !c.inputs.is_empty()).unwrap_or_else(|| self.reference_inputs(of.tab, of.version.as_deref(), cx))
    }

    /// The reference's configuration: its first base view's.
    fn reference_config(&self, of: &Reference) -> ConfigValues {
        self.drawing
            .sheets
            .iter()
            .flat_map(|s| s.views.iter())
            .find_map(|v| match &v.kind {
                noshape_model::drawing::ViewKind::Base { config, .. } if of.shown_by(v) => Some(config.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// A configuration as properties panels list it ("Length: Long"; live
    /// request 1638 (b)); empty when the source has no inputs.
    pub fn config_summary(&self, tab: TabId, version: Option<&str>, values: &ConfigValues, cx: &App) -> String {
        self.reference_inputs(tab, version, cx)
            .inputs
            .iter()
            .map(|input| {
                let v = values.0.get(&input.id);
                let shown = match &input.kind {
                    ConfigInputKind::List { options, default } => {
                        let cur = v.unwrap_or(default);
                        options.iter().find(|o| &o.id == cur || &o.name == cur).map(|o| o.name.clone()).unwrap_or_else(|| cur.clone())
                    }
                    ConfigInputKind::Checkbox { default } => v.map(|s| s == "true").unwrap_or(*default).to_string(),
                    ConfigInputKind::Variable { default, .. } => v.cloned().unwrap_or_else(|| default.text.clone()),
                    ConfigInputKind::Text { default } => v.cloned().unwrap_or_else(|| default.clone()),
                };
                format!("{}: {shown}", input.name)
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Every input's value, the defaults' as they are now (a custom table keeps them when the default changes later:
    /// live cfgtbl-1121 (c)).
    pub fn frozen_config(&self, tab: TabId, version: Option<&str>, values: &ConfigValues, cx: &App) -> ConfigValues {
        let mut out = self.reference_inputs(tab, version, cx).defaults();
        out.0.extend(values.0.clone());
        out
    }

    /// Whether the reference's Part Studio or assembly has configuration inputs.
    pub fn reference_configurable(&self, tab: TabId, version: Option<&str>, cx: &App) -> bool {
        !self.reference_inputs(tab, version, cx).inputs.is_empty()
    }

    /// Cut list table › Change configuration...: the panel for the table's
    /// Part Studio, showing the table's configuration (else its view's).
    pub fn open_table_change_config(&mut self, table: u64, window: &mut Window, cx: &mut Context<Self>) {
        let sheet = self.current_sheet();
        let Some(t) = sheet.table(table) else { return };
        let (tab, config, part, version) = match &t.kind {
            // A custom table's own configuration (live cfgtbl-1121 (b)).
            noshape_model::drawing::TableKind::Custom { studio, config, version, .. } => (*studio, config.clone(), None, version.clone()),
            _ => {
                let Some(key) = noshape_model::drawing::views::table_source(sheet, t) else { return };
                (key.tab, key.config, t.view().and_then(|v| noshape_model::drawing::views::view_source(sheet, v)).and_then(|(_, p)| p), key.version)
            }
        };
        self.open_change_config_at(Reference { tab, part, version }, config, window, cx);
        if let Some(d) = &mut self.change_config {
            d.table = Some(table);
        }
    }

    /// A view's menu › Change configuration...: the panel at the view's own configuration.
    pub fn open_view_change_config(&mut self, view: noshape_model::drawing::ViewId, window: &mut Window, cx: &mut Context<Self>) {
        let Some((key, part)) = noshape_model::drawing::views::view_source(self.current_sheet(), view) else { return };
        self.open_change_config_at(Reference { tab: key.tab, part, version: key.version }, key.config, window, cx);
        if let Some(d) = &mut self.change_config {
            d.views = vec![(self.sheet, view)];
        }
        // Live hm1230-drw-replview: nothing is selected from here on, after OK neither.
        self.selection.clear();
    }

    /// A Sheets panel row's Change configuration...: the panel at the row's configuration, for the views at that one.
    pub(crate) fn open_row_change_config(&mut self, of: Reference, config: ConfigValues, window: &mut Window, cx: &mut Context<Self>) {
        let views = of.views_at(&self.drawing, &config, &self.reference_inputs(of.tab, of.version.as_deref(), cx));
        self.open_change_config_at(of, config, window, cx);
        if let Some(d) = &mut self.change_config {
            d.views = views;
        }
    }

    pub fn open_change_config(&mut self, tab: TabId, part: Option<noshape_model::BodyId>, version: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let of = Reference { tab, part, version };
        let values = self.reference_config(&of);
        self.open_change_config_at(of, values, window, cx);
    }

    /// The panel at `values`, for the reference's views at that configuration.
    fn open_change_config_at(&mut self, of: Reference, values: ConfigValues, window: &mut Window, cx: &mut Context<Self>) {
        let views = of.views_at(&self.drawing, &values, &self.reference_inputs(of.tab, of.version.as_deref(), cx));
        let inputs = self.shown_inputs(&of, &values, cx);
        let mut fields = Vec::new();
        for input in &inputs.inputs {
            let shown = match &input.kind {
                ConfigInputKind::Variable { default, .. } => values.0.get(&input.id).cloned().unwrap_or_else(|| default.text.clone()),
                ConfigInputKind::Text { default } => values.0.get(&input.id).cloned().unwrap_or_else(|| default.clone()),
                _ => continue,
            };
            let st = cx.new(|cx| InputState::new(window, cx).default_value(shown));
            fields.push((input.id.clone(), st));
        }
        let list_focus = inputs.inputs.iter().filter(|i| matches!(i.kind, ConfigInputKind::List { .. })).map(|i| (i.id.clone(), cx.focus_handle().tab_stop(true))).collect();
        self.change_config = Some(ChangeConfigDlg { tab: of.tab, part: of.part, version: of.version, values, inputs, table: None, views, fields, list_focus });
        cx.notify();
    }

    /// The panel's list with the keyboard, as live's recorder reads it: a value picked in it leaves it there (live
    /// hm1230-drw-cfgasm6 s23, -replview s23).
    pub fn config_list_focus(&self, window: &Window) -> Option<serde_json::Value> {
        let d = self.change_config.as_ref()?;
        let (id, _) = d.list_focus.iter().find(|(_, f)| f.is_focused(window))?;
        let input = d.inputs.inputs.iter().find(|i| i.id == *id)?;
        Some(serde_json::json!({ "kind": "field", "tag": "input", "label": input.name, "text": "", "selection": [0, 0], "all": false }))
    }

    /// ✓ is an undo step even with nothing changed (live hm1231-drw-cfgsame, -cfgsame2).
    pub(crate) fn close_change_config(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.change_config.take() else { return };
        if accept {
            let mut values = d.values;
            for (id, st) in &d.fields {
                let t = st.read(cx).value().trim().to_string();
                if !t.is_empty() {
                    values.0.insert(id.clone(), t);
                }
            }
            let (tab, version, views) = (d.tab, d.version, d.views);
            match d.table {
                // Only the table changes; the views keep theirs (live 1638 (b)).
                Some(id) => {
                    let frozen = self.frozen_config(tab, version.as_deref(), &values, cx);
                    let mut dr = self.drawing.clone();
                    match dr.sheets.get_mut(self.sheet).and_then(|s| s.table_mut(id)).map(|t| &mut t.kind) {
                        Some(noshape_model::drawing::TableKind::CutList { config, .. }) => *config = Some(values),
                        Some(noshape_model::drawing::TableKind::Custom { config, .. }) => *config = frozen,
                        _ => {}
                    }
                    self.keep_old_states(&mut dr, cx);
                    self.commit_as("Change configuration", dr, UndoStep::EvenUnchanged, cx);
                }
                None => {
                    let defaults = self.reference_inputs(tab, version.as_deref(), cx).defaults();
                    // A change still waiting for its geometry is an undo step of its own.
                    if !self.held.is_empty() {
                        self.doc.update(cx, |d, cx| d.flush_pending(cx));
                    }
                    let mut held = noshape_model::drawing::HeldViews::of(&self.drawing, &self.sources).since(std::mem::take(&mut self.held));
                    let mut dr = self.drawing.clone();
                    noshape_scene::drawing_tools::view_edit::change_configuration(&mut dr, &views, &values, &defaults);
                    self.keep_old_states(&mut dr, cx);
                    held.settle(&mut dr, &self.sources);
                    let step = if held.is_empty() { UndoStep::EvenUnchanged } else { UndoStep::Open };
                    self.commit_as("Change configuration", dr, step, cx);
                    self.held = held;
                }
            }
            self.ensure_sources(false, cx);
        }
        cx.notify();
    }

    /// On an out-of-date drawing, what goes to another configuration in `dr` shows it as of the last Update.
    fn keep_old_states(&self, dr: &mut noshape_model::drawing::Drawing, cx: &App) {
        if self.out_of_date {
            let states = noshape_ops::drawing::old_state(&self.doc.read(cx).session, &self.drawing);
            noshape_model::drawing::views::keep_source_states(&self.drawing, dr, &states);
        }
    }

    /// A changed configuration's source is in: the views' new places join the change, one undo step.
    pub(crate) fn settle_held(&mut self, cx: &mut Context<Self>) {
        if self.held.is_empty() {
            return;
        }
        let (mut held, mut dr) = (std::mem::take(&mut self.held), self.drawing.clone());
        let moved = held.settle(&mut dr, &self.sources);
        self.held = held;
        if moved {
            self.commit_as("Change configuration", dr, UndoStep::Open, cx);
        }
        if self.held.is_empty() {
            self.doc.update(cx, |d, cx| d.flush_pending(cx));
        }
    }

    /// A configured reference's selection, input by input ("Size", "Small"), as its Sheets panel hover shows it (help
    /// Drawing sheets: "a tooltip of the configuration selection"; live2 drw-sheet-ref-change-config).
    pub fn config_selection(&self, tab: TabId, version: Option<&str>, values: &ConfigValues, cx: &App) -> Vec<(String, String)> {
        noshape_scene::drawing_tools::view_edit::config_selection(&self.reference_inputs(tab, version, cx), values)
    }

    pub fn render_change_config(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tab, version) = self.change_config.as_ref().map(|d| (d.tab, d.version.clone()))?;
        // The studio row's configuration icon and ▾: Set to last viewed / Reset to default, the default's values as they
        // are now (live cfgtbl-1121 d1-d3).
        let set = move |this: &mut Self, last: bool, window: &mut Window, cx: &mut Context<Self>| {
            // (A version's tab isn't one that was viewed here.)
            let values = if last { version.is_none().then(|| crate::drawing_hooks::last_viewed_config(tab)).flatten() } else { Some(this.frozen_config(tab, version.as_deref(), &ConfigValues::default(), cx)) };
            let (Some(values), Some(d)) = (values, this.change_config.as_mut()) else { return };
            d.values = values.clone();
            for (id, st) in d.fields.clone() {
                if let Some(v) = values.0.get(&id).cloned() {
                    st.update(cx, |i, cx| i.set_value(v, window, cx));
                }
            }
            cx.notify();
        };
        let pair = self.config_button_pair("change-config-last".into(), "change-config-menu".into(), set, cx);
        let d = self.change_config.as_ref()?;
        let pal = p();
        let ink = noshape_ui::role::text_primary();
        let grey = noshape_ui::role::text_unit();
        let ed = cx.entity();
        let session = &self.doc.read(cx).session;
        let this_document = session.store.meta().map(|m| m.name).unwrap_or_else(|_| session.path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        let source = self.reference_doc(d.version.as_deref(), cx)?.tab(d.tab)?;
        let studio = source.name.clone();
        let assembly = matches!(source.content, noshape_model::document::TabContent::Assembly(_));
        // (Another document's reference: its name, and its version in the workspace's place.)
        let pin = d.version.as_ref().and_then(|v| self.drawing.sheets.iter().flat_map(|s| &s.views).filter_map(|w| w.pinned.as_ref()).find(|p| p.id == *v));
        let branch = match pin {
            Some(p) => self.ext_info_of(p).map_or_else(|| p.name.clone(), |i| i.0),
            None => session.store.branch(session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()),
        };
        let other = d.version.as_deref().and_then(crate::derived::ExternalRef::parse);
        let document = other.and_then(|r| r.path.file_stem().map(|s| s.to_string_lossy().to_string())).unwrap_or(this_document);
        let part = self.sources.iter().find(|(k, _)| k.tab == d.tab).and_then(|(_, m)| d.part.as_ref().and_then(|_| m.part(d.part.as_ref())).map(|p| p.name.clone())).unwrap_or_else(|| studio.clone());
        let row = |label: String, body: AnyElement| match noshape_ui::floating() {
            true => crate::os_ui::config_row(label, body).px(noshape_ui::spaced(10.)).pb(noshape_ui::spaced(8.)).into_any_element(),
            false => h_flex().h(noshape_ui::md(30.)).px(noshape_ui::spaced(10.)).gap(noshape_ui::between(8.)).child(div().w(noshape_ui::text_width(80.)).flex_none().text_size(noshape_ui::text_step(12.)).child(label)).child(body).into_any_element(),
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        for (i, input) in d.inputs.inputs.iter().enumerate() {
            let iid = input.id.clone();
            match &input.kind {
                ConfigInputKind::List { options, default } => {
                    let cur = d.values.0.get(&iid).cloned().unwrap_or(default.clone());
                    let at = options.iter().position(|o| o.id == cur).unwrap_or(0);
                    let (ed, ids) = (ed.clone(), options.iter().map(|o| o.id.clone()).collect::<Vec<_>>());
                    let names = options.iter().map(|o| o.name.clone()).collect();
                    let Some((_, focus)) = d.list_focus.iter().find(|(id, _)| *id == iid) else { continue };
                    let select = crate::os_ui::user_select_field_flat_focusable(SharedString::from(format!("change-config-dd-{i}")), names, at, focus, move |k, _, cx| {
                        let Some(oid) = ids.get(k).cloned() else { return };
                        ed.update(cx, |t, cx| {
                            if let Some(d) = &mut t.change_config {
                                d.values.0.insert(iid.clone(), oid);
                            }
                            cx.notify();
                        })
                    })
                    .map(|b| if noshape_ui::floating() { b.w_full() } else { b.w(noshape_ui::length::field_lg()) });
                    let name = input.name.clone();
                    rows.push(row(input.name.clone(), crate::ui_script::mark(div().child(select), || format!("config_param:{name}")).into_any_element()));
                }
                ConfigInputKind::Checkbox { default } => {
                    let on = d.values.0.get(&iid).map(|v| v == "true").unwrap_or(*default);
                    if noshape_ui::floating() {
                        let switch = crate::os_ui::user_checkbox(("change-config-check", i), input.name.clone(), on).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.change_config {
                                d.values.0.insert(iid.clone(), (!on).to_string());
                            }
                            cx.notify();
                        }));
                        rows.push(div().px(noshape_ui::spaced(10.)).pb(noshape_ui::spaced(8.)).child(crate::ui_script::mark(div().child(switch), || format!("checkbox:{}", input.name))).into_any_element());
                        continue;
                    }
                    rows.push(
                        h_flex()
                            .h(noshape_ui::md(26.))
                            .px(noshape_ui::spaced(10.))
                            .child(crate::ui_script::mark(div(), || format!("checkbox:{}", input.name)).child(crate::drawing_chrome::DrCheckbox::new(("change-config-check", i)).label(input.name.clone()).user().checked(on).on_click(cx.listener(move |this, on: &bool, _, cx| {
                                if let Some(d) = &mut this.change_config {
                                    d.values.0.insert(iid.clone(), on.to_string());
                                }
                                cx.notify();
                            }))))
                            .into_any_element(),
                    );
                }
                ConfigInputKind::Variable { .. } | ConfigInputKind::Text { .. } => {
                    if let Some((_, st)) = d.fields.iter().find(|(id, _)| *id == iid) {
                        rows.push(row(input.name.clone(), Input::new(st).xsmall().map(|f| if noshape_ui::floating() { f.w_full() } else { f.w(noshape_ui::length::field_lg()) }).map(noshape_ui::kit_field).into_any_element()));
                    }
                }
            }
        }
        // Live's state reads it as a feature's dialog whose only field is the row of the part (hm1230-drw-cfgasm6).
        crate::ui_script::note_dialog_pinned(|| serde_json::json!({
            "title": null, "titleState": "ok", "kind": "feature", "tabs": [], "error": null, "ok": "enabled",
            "fields": [{ "label": part, "kind": "boolean", "checked": false, "child": false }],
        }));
        Some(
            v_flex()
                .id("dr-change-config")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .map(|d| noshape_ui::padded(d, 260., 10.))
                .pb(noshape_ui::spaced(8.))
                .bg(pal.dialog_bg)
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .text_size(noshape_ui::text_step(12.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_bar(28., 11.), 10.)
                        .child(noshape_ui::drawing_title("Change configuration"))
                        .child(
                            div()
                                .id("change-config-ok")
                                .debug_selector(|| "change-config-ok".into())
                                .map(|d| noshape_ui::drawing_apply(d, false)).cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(16.))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_change_config(true, cx))),
                        )
                        .child(div().id("change-config-close").debug_selector(|| "change-config-close".into()).map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_change_config(false, cx)))),
                )
                .child(div().px(noshape_ui::spaced(10.)).pt(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).child(crate::ui::user_text(document)))
                .child(h_flex().px(noshape_ui::spaced(10.)).gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(11.)).text_color(grey).child(crate::ui::glyph("branch", 12., grey)).child(crate::ui::user_text(branch)))
                .child(h_flex().h(noshape_ui::md(36.)).mt(noshape_ui::spaced(6.)).px(noshape_ui::spaced(10.)).border_t_1().border_color(noshape_ui::seam(noshape_ui::role::drawing_pair_rule())).child(div().flex_1().text_color(grey).child(crate::ui::user_text(studio))).child(pair))
                .children(rows)
                .child(
                    v_flex()
                        .mx(noshape_ui::spaced(10.))
                        .mt(noshape_ui::spaced(8.))
                        .w(noshape_ui::text_width(96.))
                        .items_center()
                        .child(div().size(noshape_ui::length::picture_part()).border_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::page_frame).bg(pal.panel).child(crate::ui::glyph(if assembly { "assembly" } else { "part" }, 40., grey)).flex().items_center().justify_center())
                        .child(div().pt(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(11.)).child(crate::ui::user_text(part))),
                )
                .into_any_element(),
        )
    }
}
