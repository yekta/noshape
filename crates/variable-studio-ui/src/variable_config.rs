//! Variable Studio configurations (help "Variable Studio Configurations",
//! images variabletables/config-*): the right edge's Configuration panel
//! button, the panel (the "automatically referenced" notice while "Insert
//! into all Part Studios and Assemblies" is on; "[▦ Configure Variable
//! Studio][▾]" and the illustration; then "Filter inputs", one table per
//! input — option names × configured cells, the shown configuration with a
//! blue bar — and "[Add configuration input][▲]"), the Value / Description
//! cells' Configure / Configure with / Set to / Unconfigure items, and the
//! configured cells' dotted outline. Model: `noshape_model::variables::
//! VsConfiguration`.

use super::*;
use gpui_kit::component::WindowExt as _;
use noshape_model::configuration::{ConfigInput, ConfigInputKind, VariableKind};
use noshape_model::variables::{VsConfiguration, VsField};
use noshape_ops::vs_config as vsc;
use noshape_units::ExprValue;

const NAME_W: f32 = 140.;
const COL_W: f32 = 140.;
const BOX_ROW: &str = "vcfg-box-row";
fn row_h() -> f32 {
    f32::from(noshape_ui::md(31.))
}
/// A configuration table cell being typed in.
pub(super) struct CfgEdit {
    pub(super) key: String,
    pub(super) input: Entity<InputState>,
    _sub: Subscription,
}

type Commit = std::rc::Rc<dyn Fn(&mut VsConfiguration, String)>;

/// The dotted outline over a configured cell (help config-configured-values-01).
pub(super) fn configured_outline() -> Div {
    div().absolute().top(noshape_ui::spaced(2.)).left(noshape_ui::spaced(2.)).right(noshape_ui::spaced(2.)).bottom(noshape_ui::spaced(2.)).border_1().border_dashed().border_color(noshape_ui::role::border_editing())
}

/// Where a configuration table row stands (its menu offers only what would change something).
#[derive(Clone, Copy)]
struct RowSpot {
    /// A list's row (a checkbox's rows have only Switch to).
    list: bool,
    current: bool,
    default: bool,
    first: bool,
    last: bool,
}

/// A Value / Description cell's configuration items (live vs-906, 915–921):
/// "Configure" while the studio has one input, else "Configure with <input>"
/// per list / checkbox input and "Set to #<variable>" per configuration
/// variable of the value's type; a configured cell offers "Unconfigure".
/// Configuring shows "#L1 = 10 mm Value added to
/// Configuration".
pub(super) fn cell_menu(m: crate::os_menu::OsMenu, view: Entity<VariableStudioView>, cfg: &VsConfiguration, cell: (String, VsField, String, Option<VarKind>)) -> crate::os_menu::OsMenu {
    use crate::os_menu::OsMenuItem;
    // The cell: its variable, Value or Description, current text and type.
    let (variable, field, current, var_kind) = cell;
    if cfg.configured_cell(&variable, field).is_some() {
        // Live (vs-cfg-value-unconfigure, live2 08:37): the row reads "Unconfigure".
        return m.item(OsMenuItem::new("Unconfigure").on_click(move |_, _, cx| {
            view.update(cx, |t, cx| t.edit(vsc::UNCONFIGURE, cx, |s| s.configuration.unconfigure(&variable, field)))
        }));
    }
    let what = if field == VsField::Value { "Value" } else { "Description" };
    // Set to #<variable> shows no toast (live vs-cfg-set-to-cv).
    let item = |label: String, input: &ConfigInput| {
        let (view, variable, current, id, input_name) = (view.clone(), variable.clone(), current.clone(), input.id.clone(), input.name.clone());
        let toast = !matches!(input.kind, ConfigInputKind::Variable { .. });
        OsMenuItem::new(label).on_click(move |_, _, cx| {
            let message = format!("#{variable} = {current} {what} added to {input_name}");
            view.update(cx, |t, cx| {
                t.edit(vsc::CONFIGURE, cx, |s| s.configuration.configure(&id, &variable, field, &current));
                t.config_open = true;
                if toast {
                    t.doc.update(cx, |_, cx| cx.emit(DocEvent::Info(message)));
                }
            })
        })
    };
    // A configuration variable sets a value of its own type.
    let fits = |k: VariableKind| match var_kind {
        Some(VarKind::Length) => k == VariableKind::Length,
        Some(VarKind::Angle) => k == VariableKind::Angle,
        Some(VarKind::Number) => matches!(k, VariableKind::Integer | VariableKind::Real),
        _ => true,
    };
    // The Configure items first, then Set to (live vs-921).
    let mut m = m;
    for input in &cfg.inputs {
        m = match &input.kind {
            ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. } if cfg.inputs.len() == 1 => m.item(item("Configure".into(), input)),
            ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. } => m.item(item(format!("Configure with {}", input.name), input)),
            _ => m,
        };
    }
    for input in &cfg.inputs {
        if let ConfigInputKind::Variable { kind, .. } = &input.kind
            && field == VsField::Value
            && fits(*kind)
        {
            m = m.item(item(format!("Set to #{}", input.name), input));
        }
    }
    m
}

impl VariableStudioView {
    /// ui_list on a Variable Studio: the Configurations panel's ⋯ › Expand
    /// all / Collapse all (its inputs), as the menu does it.
    pub fn agent_list(&mut self, act: noshape_ops::window::ListAct, cx: &mut Context<Self>) {
        if let noshape_ops::window::ListAct::All(open) = act {
            if open {
                self.cfg_folded.clear();
            } else {
                let ids: Vec<String> = self.studio(cx).map(|s| s.configuration.inputs.iter().map(|i| i.id.clone()).collect()).unwrap_or_default();
                self.cfg_folded.extend(ids);
            }
            cx.notify();
        }
    }
}

impl VariableStudioView {
    /// The button at the right edge (open or not), centred on its height
    /// (live document/10 x 1888–1919; help config-panel-02).
    pub(super) fn render_config_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.config_open;
        let tab = div()
            .id("vs-config-tab")
            .map(|d| crate::ui_script::mark(d, || "button:Configuration panel".into()))
            .tooltip(crate::ui::tooltip("Configuration panel"))
            .child(crate::assets::icon("configuration", 20., cx))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.config_open = !this.config_open;
                cx.notify();
            }))
            .map(|d| if noshape_ui::floating() { noshape_ui::strip_cell(d, open, open) } else { d });
        if noshape_ui::floating() {
            return noshape_ui::strip(v_flex()).child(tab).into_any_element();
        }
        tab.w(noshape_ui::md(33.))
            .h(noshape_ui::md(34.))
            .flex()
            .items_center()
            .justify_center()
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_r_0()
            .border_color(noshape_ui::role::border_control())
            .cursor_pointer()
            .when(open, |d| d.bg(noshape_ui::role::state_pressed()))
            .hover(|d| d.bg(noshape_ui::role::state_hover()))
            .into_any_element()
    }

    pub(super) fn cfg_edit(&mut self, desc: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut VsConfiguration)) {
        self.edit(desc, cx, |s| f(&mut s.configuration));
    }

    /// Configure Variable Studio ▾ / Add configuration input ▲: List (made at
    /// once), Checkbox, Configuration variable.
    fn add_input(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        // Checkbox / Configuration variable ask for a name first (live
        // vs-911, 913).
        if kind != "List" {
            self.open_input_dialog(kind == "Variable", window, cx);
            return;
        }
        let mut made = None;
        self.cfg_edit(vsc::ADD_INPUT, cx, |c| {
            made = Some(vsc::add_list_input(c));
        });
        // Live 2331: the new list's empty "Name" row takes the keyboard, ready for the next configuration's name.
        if let Some(id) = made {
            let iid = id.clone();
            let add: Commit = std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| {
                vsc::add_row(c, &iid, &v);
            });
            self.start_cfg_text(format!("add-{id}"), String::new(), add, window, cx);
        }
        cx.notify();
    }

    fn kinds_menu(view: Entity<Self>, at: Point<Pixels>, anchor: Anchor, whole: &std::cell::Cell<Bounds<Pixels>>, window: &mut Window, cx: &mut App) {
        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
            for (label, icon, kind) in [("List", "cfg-filter-list", "List"), ("Checkbox", "cfg-filter-checkbox", "Checkbox"), ("Configuration variable", "cfg-filter-variable", "Variable")] {
                let v = view.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(label).icon_name(icon).on_click(move |_, window, cx| v.update(cx, |this, cx| this.add_input(kind, window, cx))));
            }
            // Live vs-903 / 909: Paste inputs (copied with Copy input).
            let v = view.clone();
            // Live: only with inputs copied (vs-cfg-configure-menu).
            m.when(!crate::config_visibility::copied_inputs().is_empty(), |m| m.item(crate::os_menu::OsMenuItem::new("Paste inputs").icon_name("paste").on_click(move |_, _, cx| v.update(cx, |this, cx| this.paste_inputs(cx)))))
        });
        crate::os_menu::open_by_split(at, anchor, whole, menu, window, cx);
    }

    /// A text cell of the configuration tables: double-click edits it.
    fn cfg_text(&mut self, key: String, text: String, style: (f32, gpui_kit::FontWeight, Hsla), commit: Commit, cx: &mut Context<Self>) -> AnyElement {
        let (size, weight, color) = style;
        if let Some(e) = self.cfg_cell.as_ref().filter(|e| e.key == key) {
            return div().flex_1().min_w_0().child(Input::new(&e.input).appearance(false).text_size(noshape_ui::text_step(size)).font_weight(weight).pl(noshape_ui::spaced(3.))).into_any_element();
        }
        div()
            .id(SharedString::from(format!("vcfg-{key}")))
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(noshape_ui::text_step(size))
            .font_weight(weight)
            .text_color(color)
            .child(crate::ui::user_text(text.clone()))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                if e.click_count() >= 2 {
                    this.start_cfg_text(key.clone(), text.clone(), commit.clone(), window, cx);
                }
            }))
            .into_any_element()
    }

    fn start_cfg_text(&mut self, key: String, current: String, commit: Commit, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(current));
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        let k = key.clone();
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) && this.cfg_cell.as_ref().is_some_and(|e| e.key == k) {
                let text = st.read(cx).value().to_string();
                this.cfg_cell = None;
                // Enter leaves the cell selected, not editing (live vs-cfg-list-rows).
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    let fh = this.cell_focus_handle(&k, cx);
                    window.focus(&fh, cx);
                }
                let commit = commit.clone();
                this.cfg_edit(vsc::EDIT, cx, move |c| commit(c, text));
                cx.notify();
            }
        });
        self.cfg_cell = Some(CfgEdit { key, input, _sub: sub });
        cx.notify();
    }

    /// Copy table: the input's table as tab-separated text (header rows,
    /// then a row per option).
    pub(super) fn config_table_text(&self, input: &str, cx: &App) -> String {
        self.studio(cx).map(|s| vsc::table_text(&s.configuration, input)).unwrap_or_default()
    }

    /// Visibility conditions… (the Part Studio's dialog, on this studio's
    /// inputs).
    fn open_visibility(&mut self, input: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cfg) = self.studio(cx).map(|s| s.configuration.clone()) else { return };
        let config = noshape_model::configuration::Configuration { inputs: cfg.inputs.clone(), configured: Vec::new() };
        let view = cx.entity();
        crate::config_visibility::open(
            config,
            cfg.active.clone(),
            input,
            move |saved, _, cx| {
                view.update(cx, |t, cx| t.cfg_edit(vsc::VISIBILITY, cx, |c| c.inputs = saved.inputs.clone()));
            },
            window,
            cx,
        );
    }

    /// Paste inputs (copied with Copy input, here or in a Part Studio).
    fn paste_inputs(&mut self, cx: &mut Context<Self>) {
        let inputs = crate::config_visibility::copied_inputs();
        if inputs.is_empty() {
            return;
        }
        self.cfg_edit(vsc::PASTE_INPUTS, cx, move |c| vsc::paste_inputs(c, inputs));
        cx.notify();
    }

    /// A configuration table row's menu (live vs-918): Switch to "<row>",
    /// Set as default, Duplicate row, Move up / down, Delete row, and on a
    /// configured column's cell Delete column.
    /// Only the rows that would do something (live vs-cfg-row-menu: the one, default, shown row has Duplicate row
    /// only): Switch to another row, Set another as default, Move up / down where it can, Delete one of several.
    fn table_menu(m: crate::os_menu::OsMenu, view: Entity<Self>, input: String, key: String, label: String, column: Option<(String, VsField)>, spot: RowSpot) -> crate::os_menu::OsMenu {
        use crate::os_menu::OsMenuItem;
        let act = |label: &'static str, f: Box<dyn Fn(&mut VsConfiguration)>| {
            let view = view.clone();
            let f = std::rc::Rc::new(f);
            OsMenuItem::new(label).on_click(move |_, _, cx| {
                let f = f.clone();
                view.update(cx, |t, cx| t.cfg_edit(label, cx, move |c| f(c)))
            })
        };
        let (i1, k1) = (input.clone(), key.clone());
        let mut m = m.when(!spot.current, |m| {
            let view = view.clone();
            m.item(OsMenuItem::new(format!("Switch to \"{label}\"")).on_click(move |_, _, cx| {
                let (i, k) = (i1.clone(), k1.clone());
                view.update(cx, |t, cx| t.cfg_edit(vsc::SWITCH, cx, move |c| vsc::switch(c, &i, &k)))
            }))
        });
        if spot.list {
            if !spot.default {
                let (i2, k2) = (input.clone(), key.clone());
                m = m.item(act(vsc::SET_DEFAULT, Box::new(move |c| vsc::set_default_row(c, &i2, &k2))));
            }
            let (i3, k3) = (input.clone(), key.clone());
            m = m.item(act(vsc::DUPLICATE_ROW, Box::new(move |c| {
                vsc::duplicate_row(c, &i3, &k3);
            })));
            for up in [true, false] {
                if (up && spot.first) || (!up && spot.last) {
                    continue;
                }
                let (i4, k4) = (input.clone(), key.clone());
                m = m.item(act(vsc::move_description(up), Box::new(move |c| vsc::move_row(c, &i4, &k4, up))));
            }
            if !(spot.first && spot.last) {
                let (i5, k5) = (input.clone(), key.clone());
                m = m.item(act(vsc::DELETE_ROW, Box::new(move |c| vsc::delete_row(c, &i5, &k5))));
            }
        }
        if let Some((var, field)) = column {
            m = m.item(act(vsc::DELETE_COLUMN, Box::new(move |c| c.unconfigure(&var, field))));
        }
        m
    }

    /// One input: its header (⌄ name, "Default: …", ⋯) and table.
    fn render_input(&mut self, cfg: &VsConfiguration, input: &ConfigInput, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let iid = input.id.clone();
        let folded = self.cfg_folded.contains(&iid);
        let default_text = match &input.kind {
            ConfigInputKind::List { options, default } => options.iter().find(|o| &o.id == default).map(|o| o.name.clone()).unwrap_or_default(),
            ConfigInputKind::Checkbox { default } => default.to_string(),
            ConfigInputKind::Variable { default, .. } => default.text.clone(),
            ConfigInputKind::Text { default } => default.clone(),
        };
        let rename: Commit = {
            let id = iid.clone();
            std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| vsc::rename_input(c, &id, &v))
        };
        let name_cell = self.cfg_text(format!("in-{iid}"), input.name.clone(), (16., noshape_ui::medium(), noshape_ui::role::text_primary().into()), rename, cx);
        let view = cx.entity();
        let (i1, i2) = (iid.clone(), iid.clone());
        let at = cfg.inputs.iter().position(|i| i.id == iid).unwrap_or(0);
        let count = cfg.inputs.len();
        let list = matches!(input.kind, ConfigInputKind::List { .. });
        let has_ids = matches!(input.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. });
        let header = h_flex()
            .row_break()
            .h(noshape_ui::md(35.))
            .flex_none()
            .px(noshape_ui::spaced(6.))
            .joined()
            .gap(noshape_ui::between(4.))
            .bg(noshape_ui::role::surface_band())
            .border_b_1()
            .border_color(noshape_ui::role::border_field())
            .map(noshape_ui::table_name)
            .child(
                div()
                    .id(SharedString::from(format!("vcfg-fold-{iid}")))
                    .map(|d| noshape_ui::title_fold(d, noshape_ui::length::slot_xs(), noshape_ui::spaced(6.), crate::ui::fold_arrow(!folded, crate::ui::glyph(if folded { "ui-chevron-right" } else { "ui-chevron-down" }, 10., noshape_ui::role::text_primary()))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.cfg_folded.remove(&i1) {
                            this.cfg_folded.insert(i1.clone());
                        }
                        cx.notify();
                    })),
            )
            .child(div().flex_none().max_w(noshape_ui::text_width(180.)).child(name_cell))
            // A configuration variable: "CV (#CV)" (live vs-914).
            .when(matches!(input.kind, ConfigInputKind::Variable { .. }), |d| d.child(div().debug_selector(|| format!("vcfg-id-{iid}")).min_w_0().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(format!("(#{})", input.name))))
            .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_hint()).child(format!("Default: {default_text}")))
            // "Usages ①" once a value is set to it (live vs-922).
            .when(matches!(input.kind, ConfigInputKind::Variable { .. }) && cfg.configured.iter().any(|c| c.input == iid), |d| {
                let n = cfg.configured.iter().filter(|c| c.input == iid).count();
                d.child(h_flex().flex_none().gap(noshape_ui::between(4.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child("Usages").child(div().min_w(noshape_ui::length::glyph_lg()).h(noshape_ui::text_line(16.)).px(noshape_ui::spaced(4.)).rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).flex().items_center().justify_center().text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_on_accent()).child(n.to_string())))
            })
            .child(
                div()
                    .id(SharedString::from(format!("vcfg-more-{iid}")))
                    .debug_selector(|| format!("vcfg-more-{iid}"))
                    .map(|d| crate::ui_script::mark(d, || format!("config_more:{}", input.name)))
                    .map(|d| noshape_ui::head_button(d, 25., noshape_ui::spaced(6.), crate::assets::icon("more", 20., cx)))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (v, id) = (view.clone(), i2.clone());
                        // Live ei-900…905: Copy table, Copy input, Move up / down,
                        // Rename, Edit internal IDs…, Visibility conditions…, Input
                        // propagation…, Delete.
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                            use crate::os_menu::OsMenuItem;
                            let (v1, v2, v3, v4, v5, v6, v7) = (v.clone(), v.clone(), v.clone(), v.clone(), v.clone(), v.clone(), v.clone());
                            let (id1, id2, id3, id4, id5, id6) = (id.clone(), id.clone(), id.clone(), id.clone(), id.clone(), id.clone());
                            let moves = [("Move up", at > 0, true), ("Move down", at + 1 < count, false)];
                            let mut m = m.item(OsMenuItem::new("Copy table").on_click(move |_, _, cx| {
                                let text = v1.read(cx).config_table_text(&id1, cx);
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                            }))
                            .item(OsMenuItem::new("Copy input").on_click(move |_, _, cx| {
                                if let Some(i) = v2.read(cx).studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == id2).cloned()) {
                                    crate::config_visibility::copy_inputs(vec![i]);
                                }
                            }));
                            for (label, show, up) in moves {
                                if !show {
                                    continue;
                                }
                                let (v, id) = (v.clone(), id.clone());
                                m = m.item(OsMenuItem::new(label).on_click(move |_, _, cx| {
                                    let id = id.clone();
                                    v.update(cx, |t, cx| {
                                        t.cfg_edit(label, cx, move |c| vsc::move_input(c, &id, up))
                                    })
                                }));
                            }
                            let m = m.item(OsMenuItem::new("Rename").on_click(move |_, window, cx| {
                                v3.update(cx, |t, cx| {
                                    let name = t.studio(cx).and_then(|s| s.configuration.inputs.iter().find(|i| i.id == id3).map(|i| i.name.clone())).unwrap_or_default();
                                    let id = id3.clone();
                                    let commit: Commit = std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| vsc::rename_input(c, &id, &v));
                                    t.start_cfg_text(format!("in-{id3}"), name, commit, window, cx);
                                })
                            }));
                            let m = if has_ids { m.item(OsMenuItem::new(if list { "Edit internal IDs…" } else { "Edit internal ID…" }).on_click(move |_, window, cx| v6.update(cx, |t, cx| t.open_internal_ids(&id6, window, cx)))) } else { m };
                            m.item(OsMenuItem::new("Visibility conditions…").on_click(move |_, window, cx| v4.update(cx, |t, cx| t.open_visibility(Some(id4.clone()), window, cx))))
                            // Live ei-910: a Variable Studio has nothing that references
                            // inputs: a toast, no dialog.
                            .item(OsMenuItem::new("Input propagation…").on_click(move |_, _, cx| {
                                v7.update(cx, |t, cx| t.doc.update(cx, |_, cx| cx.emit(DocEvent::Info("No references in the tab.".into()))))
                            }))
                            .separator()
                            .item(OsMenuItem::new("Delete").on_click(move |_, _, cx| {
                                v5.update(cx, |t, cx| {
                                    t.cfg_edit(vsc::DELETE_INPUT, cx, |c| vsc::delete_input(c, &id5))
                                })
                            }))
                        });
                        // A page's dropdown: Escape leaves it open (live vs-cfg-input-menu).
                        crate::os_menu::mark_page_dropdown(&menu, cx);
                        crate::os_menu::open(e.position(), menu, window, cx);
                    }),
            );
        let grid = noshape_ui::rule(noshape_ui::role::border_field());
        // The new look draws the table's lines only, as a Part Studio's configurations.
        let mut section = v_flex().when(!noshape_ui::floating(), |d| d.border_1().border_color(grid)).child(header);
        if folded {
            return section.into_any_element();
        }
        // The rows: list options or the checkbox states.
        let rows: Vec<(String, String)> = match &input.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| (o.id.clone(), o.name.clone())).collect(),
            // Live vs-914: unchecked, then checked.
            ConfigInputKind::Checkbox { .. } => vec![("false".into(), String::new()), ("true".into(), String::new())],
            _ => Vec::new(),
        };
        let columns: Vec<noshape_model::variables::VsConfigured> = cfg.configured.iter().filter(|c| c.input == iid).cloned().collect();
        let checkbox = matches!(input.kind, ConfigInputKind::Checkbox { .. });
        let notice = |second: bool| {
            v_flex()
                .mx(noshape_ui::inset(6.))
                .my(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(14.))
                .py(noshape_ui::spaced(10.))
                .rounded(px(noshape_ui::t().radius.control))
                .bg(noshape_ui::role::info_soft())
                .border_1()
                .border_color(noshape_ui::role::info_outline())
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::info_text())
                .map(noshape_ui::note_box)
                .child(div().font_weight(noshape_ui::bold()).child("No variables are configured"))
                .when(second, |d| d.child("Right click a variable value or description to configure them."))
                .map(|d| crate::ui_script::mark_note(d, || if second { "No variables are configured Right click a variable value or description to configure them.".into() } else { "No variables are configured".into() }))
        };
        if rows.is_empty() {
            // A configuration variable: no table (live vs-914); the notice
            // until a value is set to it.
            return section.when(columns.is_empty(), |d| d.child(notice(false))).into_any_element();
        }
        let shown = cfg.value_of(&cfg.active, &iid).unwrap_or_default();
        let cell = |w: f32| h_flex().w(px(w)).flex_none().h(px(row_h())).px(noshape_ui::field_side(6.)).border_r_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_field()));
        // Header: "Name" over both rows, each column "#L1" over "Value" /
        // "Description" (help config-configured-values-01).
        let head_cell = |w: f32, h: f32| h_flex().w(px(w)).h(px(h)).flex_none().px(noshape_ui::spaced(6.)).map(noshape_ui::column_title).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).border_r_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_field())).text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary());
        let head_h = if columns.is_empty() { row_h() } else { 2. * row_h() };
        let head = h_flex().child(head_cell(NAME_W, head_h).child(if checkbox { "Value" } else { "Name" })).children(columns.iter().map(|c| {
            v_flex().child(head_cell(COL_W, row_h()).child(format!("#{}", c.variable))).child(head_cell(COL_W, row_h()).child(if c.field == VsField::Value { "Value" } else { "Description" }))
        }));
        let mut table = v_flex().when(noshape_ui::floating(), |d| noshape_ui::table_top(d.border_l_1().border_color(grid))).child(head);
        let default_key = match &input.kind {
            ConfigInputKind::List { default, .. } => default.clone(),
            ConfigInputKind::Checkbox { default } => default.to_string(),
            _ => String::new(),
        };
        let count = rows.len();
        for (ix, (key, label)) in rows.iter().enumerate() {
            let on = *key == shown;
            let spot = RowSpot { list: matches!(input.kind, ConfigInputKind::List { .. }), current: on, default: *key == default_key, first: ix == 0, last: ix + 1 == count };
            let row_focus = self.cell_focus_handle(&format!("cfgrow-{iid}-{key}"), cx);
            let rename: Commit = {
                let (id, key) = (iid.clone(), key.clone());
                std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| vsc::rename_row(c, &id, &key, &v))
            };
            let blue: Hsla = noshape_ui::role::accent_fill().into();
            let name = if matches!(input.kind, ConfigInputKind::List { .. }) {
                self.cfg_text(format!("opt-{iid}-{key}"), label.clone(), (13.33, if on { noshape_ui::bold() } else { noshape_ui::regular() }, if on { blue } else { noshape_ui::role::text_primary().into() }), rename, cx)
            } else {
                // A checkbox row: its state as a greyed box (live vs-914).
                let box_ = if noshape_ui::floating() {
                    let on = key == "true";
                    let cell = noshape_ui::check_locked(div().flex().items_center().justify_center(), on);
                    cell.when(on, |d| d.child(crate::ui::glyph("check", 10., noshape_ui::check_ink(noshape_ui::role::text_primary())))).into_any_element()
                } else if key == "true" {
                    div().opacity(noshape_ui::faded(0.5)).child(crate::assets::icon("checked-checkbox", 14., cx)).into_any_element()
                } else {
                    div().size(noshape_ui::length::glyph_sm()).rounded(noshape_ui::mark_corner(2.)).bg(noshape_ui::role::modal_check_off()).into_any_element()
                };
                div().flex().items_center().child(box_).into_any_element()
            };
            let mut row = h_flex().child(
                cell(NAME_W)
                    .id(SharedString::from(format!("vcfg-row-{iid}-{key}")))
                    .map(|d| crate::ui_script::mark(d, || format!("config_row:{}", if label.is_empty() { key } else { label })))
                    .relative()
                    .cursor_pointer()
                    .map(|d| noshape_ui::answering(d, row_focus.is_focused(window)))
                    .when(on, |d| d.child(noshape_ui::row_in_use(3., blue)))
                    .child(name)
                    // A click only selects the cell (live vs-cfg-list-rows: the shown configuration stays); the row
                    // menu's Switch to shows it.
                    .track_focus(&row_focus)
                    .map(|d| if noshape_ui::floating() { d.when(row_focus.is_focused(window), |d| noshape_ui::cell_frame(d, |d| d)) } else { d.focus(|st| st.border(noshape_ui::strong_line()).border_color(blue)) })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| window.focus(&row_focus, cx))
                    .os_context_menu({
                        let (view, input, key, label) = (cx.entity(), iid.clone(), key.clone(), if label.is_empty() { key.clone() } else { label.clone() });
                        move |m, _, _| Self::table_menu(m, view.clone(), input.clone(), key.clone(), label.clone(), None, spot)
                    }),
            );
            for c in &columns {
                let text = c.values.get(key).cloned().unwrap_or_default();
                let commit: Commit = {
                    let (var, field, key) = (c.variable.clone(), c.field, key.clone());
                    std::rc::Rc::new(move |cf: &mut VsConfiguration, v: String| vsc::set_cell(cf, &var, field, &key, &v))
                };
                let t = self.cfg_text(format!("val-{iid}-{key}-{}-{:?}", c.variable, c.field), text, (13.33, if on { noshape_ui::bold() } else { noshape_ui::regular() }, noshape_ui::role::text_primary().into()), commit, cx);
                let cell_menu = {
                    let (view, input, key, label, col) = (cx.entity(), iid.clone(), key.clone(), if label.is_empty() { key.clone() } else { label.clone() }, (c.variable.clone(), c.field));
                    move |m, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| Self::table_menu(m, view.clone(), input.clone(), key.clone(), label.clone(), Some(col.clone()), spot)
                };
                row = row.child(cell(COL_W).id(SharedString::from(format!("vcfg-cell-{iid}-{key}-{}", c.variable))).child(t).os_context_menu(cell_menu));
            }
            table = table.child(row);
        }
        // The italic "Name" row adds an option (lists).
        if matches!(input.kind, ConfigInputKind::List { .. }) {
            let add: Commit = {
                let id = iid.clone();
                std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| {
                    vsc::add_row(c, &id, &v);
                })
            };
            let key = format!("add-{iid}");
            let add_focus = self.cell_focus_handle(&key, cx);
            let add_cell = match self.cfg_cell.as_ref().filter(|e| e.key == key) {
                Some(e) => div().flex_1().child(Input::new(&e.input).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::outside_field(3.))).into_any_element(),
                None => div()
                    .id(SharedString::from(format!("vcfg-{key}")))
                    .size_full()
                    .flex()
                    .items_center()
                    .italic()
                    .text_size(noshape_ui::text_step(13.33))
                    .text_color(noshape_ui::role::text_hint())
                    .cursor_text()
                    .child("Name")
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.start_cfg_text(key.clone(), String::new(), add.clone(), window, cx)))
                    .into_any_element(),
            };
            table = table.child(h_flex().child(cell(NAME_W).map(|d| crate::ui_script::mark(d, || "config_row:Name".into())).track_focus(&add_focus).child(add_cell)));
        }
        section = section.child(h_flex().items_start().id(SharedString::from(format!("vcfg-table-{iid}"))).overflow_x_scroll().child(table));
        if columns.is_empty() {
            // Live vs-914: a checkbox's notice is the title only.
            // Its second line only while the studio has one input (live vs-cfg-list-names: two lists, the title only).
            section = section.child(notice(!checkbox && cfg.inputs.len() == 1));
        }
        section.into_any_element()
    }

    /// The Configuration panel (help config-panel-02, config-*-01).
    pub(super) fn render_config_panel(&mut self, studio: &VariableStudio, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let view = cx.entity();
        let header = div()
            .h(noshape_ui::md(30.))
            // As high as the same title in a Part Studio and an assembly.
            .when(noshape_ui::floating(), |d| d.mt(px(noshape_ui::t().space.xs)))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_b_2()
            .border_color(noshape_ui::rule(noshape_ui::role::accent_fill()))
            .text_size(noshape_ui::text_step(13.33))
            .font_weight(noshape_ui::medium())
            .text_color(noshape_ui::role::accent_fill())
            .map(noshape_ui::boxed_pane_name)
            .child(div().debug_selector(|| "vs-config-title".into()).child("Configurations"));
        let empty_art = v_flex()
            .items_center()
            .child(div().mt(px(noshape_ui::empty_top(90.))).child(crate::ui::empty_art("config-illustration", crate::assets::icon("config-illustration", 160., cx))))
            .child(crate::ui::empty_words(18., (14., 21.), "Make sets of values for this Variable Studio and choose between them.", "Learn more about Variable Studio configurations.", "Variable Studios"));
        let body: AnyElement = if studio.insert_into_all && studio.configuration.is_empty() {
            // Help config-panel-02: configuring needs "Insert into all" off.
            v_flex()
                .child(
                    v_flex()
                        .m(noshape_ui::spaced(6.))
                        .px(noshape_ui::spaced(14.))
                        .py(noshape_ui::spaced(12.))
                        .gap(noshape_ui::between(12.))
                        .rounded(px(noshape_ui::t().radius.control))
                        .bg(noshape_ui::role::info_soft())
                        .border_1()
                        .border_color(noshape_ui::role::info_outline())
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::info_text())
                        .map(noshape_ui::side_note)
                        .child(div().font_weight(noshape_ui::bold()).child("This Variable Studio is automatically referenced in this workspace"))
                        .child("To add configurations, first turn off \"Insert into all Part Studios and Assemblies\". Models that use these variables may change.")
                        .map(|d| crate::ui_script::mark_message(d, || "This Variable Studio is automatically referenced in this workspace To add configurations, first turn off \"Insert into all Part Studios and Assemblies\". Models that use these variables may change.".into())),
                )
                .child(empty_art)
                .into_any_element()
        } else if studio.configuration.is_empty() {
            let main = div()
                .id("vcfg-configure")
                .map(|d| crate::ui_script::mark(d, || "button:Configure Variable Studio".into()))
                .h(noshape_ui::md(33.))
                .px(noshape_ui::spaced(10.5))
                .flex()
                .items_center()
                .gap(px(noshape_ui::icon_gap(6.)))
                .cursor_pointer()
                .map(|d| noshape_ui::pane_half(d, true, noshape_ui::role::state_hover()))
                .child(crate::assets::icon("cfg-filter-list", 20., cx))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("Configure Variable Studio"))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_input("List", window, cx)));
            let v = view.clone();
            let whole: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
            let probe = crate::os_menu::split_place(&whole);
            let caret = div()
                .id("vcfg-configure-more")
                .map(|d| crate::ui_script::mark(d, || "caret:Configure Variable Studio".into()))
                .w(noshape_ui::length::caret_lg())
                .h(noshape_ui::md(33.))
                .flex()
                .items_center()
                .justify_center()
                .border_l_1()
                .border_color(border)
                .cursor_pointer()
                .map(|d| noshape_ui::pane_half(d, false, noshape_ui::role::state_hover()))
                .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary()))
                .on_click(move |e: &ClickEvent, window, cx| Self::kinds_menu(v.clone(), e.position(), Anchor::TopLeft, &whole, window, cx));
            v_flex()
                .items_center()
                .pt(noshape_ui::spaced(8.))
                .child(h_flex().rounded(noshape_ui::corner(5.25)).border_1().border_color(border).bg(noshape_ui::role::surface_panel()).relative().map(noshape_ui::pane_split).child(main).child(caret).child(probe))
                .child(empty_art)
                .into_any_element()
        } else {
            // Filter inputs (by name) and the three type toggles.
            let filter = self.cfg_filter.get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx).placeholder("Filter inputs"))).clone();
            let q = filter.read(cx).value().to_lowercase();
            let toggle = |id: &'static str, icon: &'static str, kind: u8, this: &Self, cx: &mut Context<Self>| {
                let on = this.cfg_kinds & (1 << kind) != 0;
                noshape_ui::filter_toggle(div().id(id), on, crate::assets::icon(icon, 20., cx), |d| {
                    d.size(noshape_ui::sm(26.)).flex().items_center().justify_center().rounded(noshape_ui::sm_corner(3.)).cursor_pointer().when(on, |d| d.bg(noshape_ui::role::surface_band())).hover(|d| d.bg(noshape_ui::role::state_hover()))
                })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.cfg_kinds ^= 1 << kind;
                        cx.notify();
                    }))
            };
            let tools = h_flex()
                .h(noshape_ui::lg(36.))
                .flex_none()
                .px(px(noshape_ui::side_room(6.)))
                .joined()
                .gap(noshape_ui::between(4.))
                .map(noshape_ui::filter_line)
                .when(!noshape_ui::floating(), |d| d.child(crate::ui::glyph("filter", 16., noshape_ui::role::text_primary())))
                .child(div().flex_1().map(|d| crate::ui_script::mark(d, || "field:Filter inputs".into())).child(crate::os_ui::filter_field(&filter, false, crate::os_ui::input_h(Input::new(&filter).text_size(noshape_ui::text_step(13.)), 26.), cx)))
                .child(toggle("vcfg-k-list", "cfg-filter-list", 0, self, cx))
                .child(toggle("vcfg-k-check", "cfg-filter-checkbox", 1, self, cx))
                .child(toggle("vcfg-k-var", "cfg-filter-variable", 2, self, cx))
                // ⋯ (help config-rmb-configure-01): Collapse all / Expand all.
                .child(
                    div()
                        .id("vcfg-more")
                        .map(|d| crate::ui_script::mark(d, || "config_more:".into()))
                        .map(|d| noshape_ui::head_button(d, 25., px(0.), crate::assets::icon("more", 20., cx)))
                        .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            let ids: Vec<String> = this.studio(cx).map(|s| s.configuration.inputs.iter().map(|i| i.id.clone()).collect()).unwrap_or_default();
                            let view = cx.entity();
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                let (v1, v2, ids1) = (view.clone(), view.clone(), ids.clone());
                                m.item(crate::os_menu::OsMenuItem::new("Collapse all").on_click(move |_, _, cx| {
                                    v1.update(cx, |t, cx| {
                                        t.cfg_folded.extend(ids1.iter().cloned());
                                        cx.notify();
                                    })
                                }))
                                .item(crate::os_menu::OsMenuItem::new("Expand all").on_click(move |_, _, cx| {
                                    v2.update(cx, |t, cx| {
                                        t.cfg_folded.clear();
                                        cx.notify();
                                    })
                                }))
                            });
                            crate::os_menu::mark_page_dropdown(&menu, cx);
                            crate::os_menu::open(e.position(), menu, window, cx);
                        })),
                );
            let kinds = self.cfg_kinds;
            let cfg = studio.configuration.clone();
            let inputs: Vec<ConfigInput> = cfg
                .inputs
                .iter()
                .filter(|i| input_passes(&cfg, i, &q))
                .filter(|i| {
                    let k = match i.kind {
                        ConfigInputKind::List { .. } => 0,
                        ConfigInputKind::Checkbox { .. } => 1,
                        _ => 2,
                    };
                    kinds == 0 || kinds & (1 << k) != 0
                })
                .cloned()
                .collect();
            let sections: Vec<AnyElement> = inputs.iter().map(|i| self.render_input(&cfg, i, window, cx)).collect();
            v_flex().size_full().child(tools).child(v_flex().id("vcfg-inputs").flex_1().min_h_0().overflow_y_scroll().px(px(noshape_ui::side_room(6.))).gap(noshape_ui::between(10.)).children(sections)).into_any_element()
        };
        // Footer: [Add configuration input][▲] once configured; ? at the right.
        let add = (!studio.configuration.is_empty()).then(|| {
            let main = div()
                .id("vcfg-add-input")
                .map(|d| crate::ui_script::mark(d, || "button:Add configuration input".into()))
                .h(noshape_ui::md(28.))
                .px(noshape_ui::spaced(10.))
                .flex()
                .items_center()
                .gap(px(noshape_ui::icon_gap(6.)))
                .cursor_pointer()
                .map(|d| noshape_ui::pane_half(d, true, noshape_ui::role::state_hover()))
                .child(crate::assets::icon("cfg-filter-list", 20., cx))
                .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child("Add configuration input"))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.add_input("List", window, cx)));
            let v = view.clone();
            let whole: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
            let probe = crate::os_menu::split_place(&whole);
            let caret = div()
                .id("vcfg-add-input-more")
                .map(|d| crate::ui_script::mark(d, || "caret:Add configuration input".into()))
                .w(noshape_ui::length::caret_md())
                .h(noshape_ui::md(28.))
                .flex()
                .items_center()
                .justify_center()
                .border_l_1()
                .border_color(border)
                .cursor_pointer()
                .map(|d| noshape_ui::pane_half(d, false, noshape_ui::role::state_hover()))
                .child(crate::ui::glyph("ui-caret-up", 10., noshape_ui::role::text_primary()))
                .on_click(move |e: &ClickEvent, window, cx| Self::kinds_menu(v.clone(), e.position(), Anchor::BottomLeft, &whole, window, cx));
            h_flex().rounded(px(noshape_ui::t().radius.control)).border_1().border_color(border).bg(noshape_ui::role::surface_panel()).relative().map(noshape_ui::pane_split).child(main).child(caret).child(probe)
        });
        let footer = h_flex()
            .debug_selector(|| "vs-config-foot".into())
            .h(noshape_ui::xl(40.))
            .flex_none()
            .px(noshape_ui::spaced(8.))
            .bg(noshape_ui::role::surface_quiet())
            .border_t_1()
            .border_color(noshape_ui::role::border_subtle())
            .map(|d| noshape_ui::tables_foot(d, 0.))
            .child(div().flex_1())
            .children(add)
            .child(div().flex_1())
            .child(crate::ui::help_mark("Configurations", noshape_ui::role::icon_help()));
        crate::ui::right_resizable(v_flex().relative().debug_selector(|| "vs-config-panel".into()), crate::ui::RIGHT_GUTTER)
            .map(|d| crate::ui::right_share(d, crate::ui::RIGHT_GUTTER))
            .h_full()
            .bg(noshape_ui::role::surface_panel())
            .map(|d| noshape_ui::line_beside(d, false, noshape_ui::role::border_field()))
            .child(header)
            .child(div().flex_1().min_h_0().child(body))
            .child(footer)
            .into_any_element()
    }
}

/// Configuration variable types, as the Part Studio's Variable input dialog.
const VAR_KINDS: [(&str, VariableKind); 5] = [("Length", VariableKind::Length), ("Angle", VariableKind::Angle), ("Integer", VariableKind::Integer), ("Real", VariableKind::Real), ("Text", VariableKind::Text)];

/// Add configuration input › Checkbox / Configuration variable (live vs-911,
/// 913): a 220 px feature-style dialog left of the panel.
pub(super) struct InputDialog {
    variable: bool,
    name: Entity<InputState>,
    /// Checkbox: ☑ Default.
    default_on: bool,
    /// Variable: the type tab and Default / Minimum / Maximum.
    kind: usize,
    values: [Entity<InputState>; 3],
}

/// Default / Minimum / Maximum of a new variable of `kind` (1 / 0 / 100000
/// in the workspace unit; Text: empty).
fn var_prefill(kind: VariableKind, units: &noshape_units::UnitPrefs) -> [String; 3] {
    let unit = match kind {
        VariableKind::Length => Some(units.length.symbol()),
        VariableKind::Angle => Some(units.angle.symbol()),
        _ => None,
    };
    let v = |n: &str| unit.map(|u| format!("{n} {u}")).unwrap_or_else(|| n.to_string());
    if kind == VariableKind::Text { [String::new(), String::new(), String::new()] } else { [v("1"), v("0"), v("100000")] }
}

impl VariableStudioView {
    pub(super) fn open_input_dialog(&mut self, variable: bool, window: &mut Window, cx: &mut Context<Self>) {
        let units = self.doc.read(cx).session.doc.settings.units;
        let pre = var_prefill(VariableKind::Length, &units);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
        let values = pre.map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v)));
        name.update(cx, |s, cx| s.focus(window, cx));
        self.cfg_dialog = Some(InputDialog { variable, name, default_on: true, kind: 0, values });
        self.config_open = true;
        cx.notify();
    }

    fn commit_input_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.cfg_dialog else { return };
        let name = d.name.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let kind = if d.variable {
            let (_, k) = VAR_KINDS[d.kind];
            let [def, lo, hi] = [0, 1, 2].map(|i| d.values[i].read(cx).value().to_string());
            let text = k == VariableKind::Text;
            ConfigInputKind::Variable { kind: k, default: ExprValue::new(def), min: (!text).then(|| ExprValue::new(lo)), max: (!text).then(|| ExprValue::new(hi)) }
        } else {
            ConfigInputKind::Checkbox { default: d.default_on }
        };
        self.cfg_dialog = None;
        self.cfg_edit(vsc::ADD_INPUT, cx, move |c| {
            vsc::add_named_input(c, &name, kind);
        });
        cx.notify();
    }

    /// The dialog (top right of the table area, left of the panel).
    pub(super) fn render_input_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.cfg_dialog.as_ref()?;
        let blue = noshape_ui::role::accent_fill();
        let ok = !d.name.read(cx).value().trim().is_empty();
        let title = if d.variable { "Variable input" } else { "Checkbox input" };
        crate::ui_script::note_dialog(|| {
            let text = |st: &Entity<InputState>| st.read(cx).value().to_string();
            let mut fields = vec![serde_json::json!({ "label": "Name", "kind": "string", "text": text(&d.name) })];
            if d.variable {
                let text_kind = VAR_KINDS[d.kind].1 == VariableKind::Text;
                let kind = if text_kind { "string" } else { "number" };
                fields.push(serde_json::json!({ "label": "Default", "kind": kind, "text": text(&d.values[0]) }));
                if !text_kind {
                    fields.push(serde_json::json!({ "label": "Minimum", "kind": kind, "text": text(&d.values[1]) }));
                    fields.push(serde_json::json!({ "label": "Maximum", "kind": kind, "text": text(&d.values[2]) }));
                }
            } else {
                fields.push(serde_json::json!({ "label": "Default", "kind": "boolean", "checked": d.default_on }));
            }
            let tabs: Vec<serde_json::Value> = if d.variable { VAR_KINDS.iter().enumerate().map(|(i, (l, _))| serde_json::json!({ "label": l, "selected": i == d.kind })).collect() } else { Vec::new() };
            serde_json::json!({ "title": title, "kind": "feature", "tabs": tabs, "fields": fields, "error": null, "ok": if ok { "enabled" } else { "disabled" } })
        });
        let row = |id: &'static str, label: &'static str, st: &Entity<InputState>| {
            h_flex()
                .id(id)
                .h(px(noshape_ui::setting_row(28.)))
                .px(noshape_ui::inset(5.))
                .child(div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(64.)).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::setting_name).child(div().flex().child(div().debug_selector(move || format!("{id}-name")).min_w_0().child(noshape_ui::cut_name(label)))))
                .child(gpui_kit::base::input::input_frame(div().flex_1().min_w_0().border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::setting_field).map(noshape_ui::setting_box).child(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)))))
        };
        let mut body = v_flex().child(row("vci-name", "Name", &d.name));
        if d.variable {
            let mut tabs = noshape_ui::tabs_at(h_flex(), 0.);
            for (i, (label, _)) in VAR_KINDS.iter().enumerate() {
                let on = d.kind == i;
                tabs = tabs.child(
                    div()
                        .id(SharedString::from(format!("vci-kind-{i}")))
                        .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                        .flex_1()
                        .h(noshape_ui::md(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(12.))
                        .when(on, |d| d.font_weight(noshape_ui::medium()).text_color(blue).border_b_2().border_color(blue))
                        .when(!on, |d| d.text_color(noshape_ui::role::text_primary()).border_b_1().border_color(noshape_ui::role::border_subtle()))
                        .map(|d| noshape_ui::pane_tab(d, on))
                        .when(noshape_ui::floating(), |d| d.flex_auto())
                        .child(*label)
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            // Live: the kind tab takes the click, the field loses the keyboard.
                            window.blur(cx);
                            let units = this.doc.read(cx).session.doc.settings.units;
                            let Some(d) = &mut this.cfg_dialog else { return };
                            if d.kind != i {
                                d.kind = i;
                                for (st, v) in d.values.clone().into_iter().zip(var_prefill(VAR_KINDS[i].1, &units)) {
                                    st.update(cx, |s, cx| s.set_value(v, window, cx));
                                }
                                cx.notify();
                            }
                        })),
                );
            }
            let text = VAR_KINDS[d.kind].1 == VariableKind::Text;
            body = body.child(tabs).child(row("vci-default", "Default", &d.values[0])).when(!text, |b| b.child(row("vci-min", "Minimum", &d.values[1])).child(row("vci-max", "Maximum", &d.values[2])));
        } else {
            let on = d.default_on;
            body = body.child(crate::os_ui::checkbox("vci-default-on", "Default", on).when(!noshape_ui::floating(), |d| d.pl(noshape_ui::spaced(6.))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(d) = &mut this.cfg_dialog {
                    d.default_on = !d.default_on;
                }
                cx.notify();
            })));
        }
        Some(
            v_flex()
                .id("vs-input-dialog")
                .occlude()
                .absolute()
                .top(noshape_ui::spaced(3.))
                .right(noshape_ui::spaced(10.))
                .bg(noshape_ui::role::surface_panel())
                .shadow(noshape_ui::menu_shadow())
                .map(noshape_ui::input_popup)
                .text_color(noshape_ui::role::text_primary())
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "enter" {
                        cx.stop_propagation();
                        this.commit_input_dialog(cx);
                    }
                }))
                .child(
                    noshape_ui::narrow_header()
                        // Red until it has a name (live vs-913).
                        .child(noshape_ui::form_title(div()).debug_selector(|| "vci-title".into()).when(!ok, |d| d.text_color(noshape_ui::role::text_invalid())).child(title))
                        .child(div().id("vci-ok").map(|d| crate::ui_script::mark(d, || "button:ok".into())).map(|d| noshape_ui::accept_box(d, !ok, false)).cursor_pointer().child(noshape_ui::accept_sign(crate::ui::glyph("check", 16., noshape_ui::role::text_on_accent()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            // Closed, the keyboard goes back to the page (live vs-cfg-checkbox-dialog: focus none).
                            window.focus(&this.focus, cx);
                            this.commit_input_dialog(cx)
                        })))
                        .child(div().id("vci-cancel").map(|d| crate::ui_script::mark(d, || "button:cancel".into())).map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 14., noshape_ui::role::text_refused()))).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.cfg_dialog = None;
                            window.focus(&this.focus, cx);
                            cx.notify();
                        }))),
                )
                .child(body)
                .into_any_element(),
        )
    }
}

/// How wide the Configurations box left of the table is; in the new look about as wide as a Part Studio's, so that its
/// fields are too.
pub(super) fn config_box_w() -> Pixels {
    if noshape_ui::floating() { noshape_ui::length::popup() } else { noshape_ui::text_width(205.) }
}

impl VariableStudioView {
    /// Once configured, the "Configurations" box left of the table (live
    /// vs-905, 914): "Configurations [▦▾]", then per input its selector —
    /// a list's select, a variable's value, a checkbox — choosing the
    /// configuration the studio shows.
    pub(super) fn render_config_box(&mut self, studio: &VariableStudio, cx: &mut Context<Self>) -> Option<AnyElement> {
        let cfg = &studio.configuration;
        if cfg.is_empty() {
            return None;
        }
        let view = cx.entity();
        let mut col = v_flex().shares_rows().gap(noshape_ui::nudge(2.)).px(px(noshape_ui::side_room(4.)));
        for input in &cfg.inputs {
            let chosen = cfg.value_of(&cfg.active, &input.id).unwrap_or_default();
            let iid = input.id.clone();
            let label = |t: String| div().debug_selector(|| format!("vcfg-box-label-{iid}")).w(noshape_ui::text_width(72.)).flex_none().text_size(noshape_ui::typed_label(11.)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::setting_name).when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset())).child(div().debug_selector(|| format!("vcfg-box-name-{iid}")).min_w_0().child(noshape_ui::cut_user_name(&iid, t)));
            let row: AnyElement = match &input.kind {
                ConfigInputKind::List { options, .. } => {
                    let shown = options.iter().find(|o| o.id == chosen).map(|o| o.name.clone()).unwrap_or_default();
                    let (opts, v) = (options.clone(), view.clone());
                    h_flex()
                        .id(SharedString::from(format!("vcfg-box-{iid}")))
                        .group(BOX_ROW)
                        .h(px(noshape_ui::setting_row(27.)))
                        .map(|d| noshape_ui::fold_title(d, noshape_ui::text_inset()))
                        .child(label(input.name.clone()))
                        .child(h_flex().flex_1().debug_selector(|| format!("vcfg-box-field-{iid}")).map(noshape_ui::setting_field).h(px(noshape_ui::setting_height(24.))).border_b_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::choice_box).id("list").map(|d| noshape_ui::answering_with(d, BOX_ROW, false)).cursor_pointer().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(div().flex_1().truncate().child(shown)).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary())))
                        .on_click(move |e: &ClickEvent, window, cx| {
                            let (opts, v, iid, chosen) = (opts.clone(), v.clone(), iid.clone(), chosen.clone());
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                                m = m.select_list(140.);
                                for o in &opts {
                                    let (v, iid, oid) = (v.clone(), iid.clone(), o.id.clone());
                                    m = m.item(crate::os_menu::OsMenuItem::new(o.name.clone()).checked(o.id == chosen).on_click(move |_, _, cx| {
                                        let (iid, oid) = (iid.clone(), oid.clone());
                                        v.update(cx, |t, cx| t.cfg_edit(vsc::SWITCH, cx, move |c| vsc::switch(c, &iid, &oid)))
                                    }));
                                }
                                m
                            });
                            crate::os_menu::open(e.position(), menu, window, cx);
                        })
                        .into_any_element()
                }
                ConfigInputKind::Checkbox { .. } => {
                    let on = chosen == "true";
                    let name = div()
                        .debug_selector(|| format!("vcfg-box-label-{iid}"))
                        .min_w_0()
                        .when(noshape_ui::floating(), |d| d.text_size(noshape_ui::typed_label(11.)).text_color(noshape_ui::role::text_secondary()))
                        .child(noshape_ui::cut_user_name(&iid, input.name.clone()));
                    crate::os_ui::named_checkbox(SharedString::from(format!("vcfg-box-{iid}")), &input.name, name, on)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let iid = iid.clone();
                            this.cfg_edit(vsc::SWITCH, cx, move |c| vsc::switch(c, &iid, &(!on).to_string()))
                        }))
                        .into_any_element()
                }
                _ => {
                    let commit: Commit = {
                        let iid = iid.clone();
                        std::rc::Rc::new(move |c: &mut VsConfiguration, v: String| vsc::switch(c, &iid, &v))
                    };
                    let value = self.cfg_text(format!("box-{iid}"), chosen.clone(), (13.33, noshape_ui::regular(), noshape_ui::role::text_primary().into()), commit, cx);
                    // Right-aligned (live vs-914 "1 mm").
                    h_flex().form_row().h(px(noshape_ui::setting_row(27.))).child(label(input.name.clone())).child(div().flex_1().debug_selector(|| format!("vcfg-box-field-{iid}")).map(noshape_ui::setting_field).flex().when(noshape_ui::numbers_at_end(), |d| d.text_right()).border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_field())).child(value)).into_any_element()
                }
            };
            col = col.child(row);
        }
        let tab = div()
            .id("vcfg-box-panel")
            .h(noshape_ui::md(26.))
            .flex()
            .items_center()
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .cursor_pointer()
            .debug_selector(|| "vcfg-box-split".into()).map(|d| noshape_ui::split_toggle(d, self.config_open))
            .child(div().px(noshape_ui::spaced(4.)).child(crate::assets::icon("configuration", 18., cx)))
            .child(div().w(noshape_ui::length::caret_sm()).h_full().flex().items_center().justify_center().border_l_1().border_color(noshape_ui::role::border_control()).map(noshape_ui::split_arrow).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary())))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.config_open = !this.config_open;
                cx.notify();
            }));
        Some(
            v_flex()
                .w(config_box_w())
                .h_full()
                .flex_none()
                .bg(noshape_ui::role::surface_panel())
                .map(|d| noshape_ui::line_beside(d, true, noshape_ui::role::border_subtle()))
                .child(h_flex().shares_rows().h(px(noshape_ui::setting_row(36.))).px(px(noshape_ui::side_room(4.))).child(div().debug_selector(|| "vcfg-box-title".into()).flex_1().when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset())).text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child("Configurations")).child(tab))
                .child(col)
                .into_any_element(),
        )
    }
}

/// Input ⋯ › Edit internal IDs… (live ei-906…911): a 600 px modal, "Edit
/// internal IDs" (blue, 20 px), Input ID and Row IDs tables (names
/// read-only grey, IDs editable), invalid IDs pink, duplicates in a red box,
/// a valid change in a yellow warning; [Break references and change IDs]
/// (enabled by a valid change) [Cancel].
struct IdsDialog {
    view: WeakEntity<VariableStudioView>,
    studio_name: String,
    input_name: String,
    input_id: String,
    default_display: String,
    others: Vec<String>,
    id: Entity<InputState>,
    rows: Vec<(String, String, Entity<InputState>)>,
}

impl VariableStudioView {
    pub(crate) fn open_internal_ids(&mut self, input: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cfg) = self.studio(cx).map(|s| s.configuration.clone()) else { return };
        let Some(inp) = cfg.inputs.iter().find(|i| i.id == input).cloned() else { return };
        let default_display = match &inp.kind {
            ConfigInputKind::List { options, default } => options.iter().find(|o| &o.id == default).map(|o| o.name.clone()).unwrap_or_default(),
            ConfigInputKind::Checkbox { default } => default.to_string(),
            _ => String::new(),
        };
        let no_space = |s: &str, _: &mut App| !s.contains(char::is_whitespace);
        let id = cx.new(|cx| InputState::new(window, cx).validate(no_space).default_value(inp.id.clone()));
        let rows = match &inp.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| (o.id.clone(), o.name.clone(), cx.new(|cx| InputState::new(window, cx).validate(no_space).default_value(o.id.clone())))).collect(),
            _ => Vec::new(),
        };
        let studio_name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        id.update(cx, |s, cx| s.focus(window, cx));
        let others = cfg.inputs.iter().filter(|i| i.id != input).map(|i| i.id.clone()).collect();
        let view = cx.entity().downgrade();
        let dialog = cx.new(|_| IdsDialog { view, studio_name, input_name: inp.name.clone(), input_id: inp.id.clone(), default_display, others, id, rows });
        window.open_dialog(cx, move |d, _, _| d.w(noshape_ui::text_width(598.)).margin_top(noshape_ui::modal_from_top(80.)).close_button(false).p_0().gap_0().rounded(px(noshape_ui::t().radius.popup)).map(noshape_ui::modal_frame).child(dialog.clone()));
    }
}

impl IdsDialog {
    fn renames(&self, cx: &App) -> Vec<(String, String)> {
        self.rows.iter().map(|(old, _, st)| (old.clone(), st.read(cx).value().to_string())).filter(|(a, b)| a != b).collect()
    }

    /// The first duplicate ID.
    fn duplicate(&self, cx: &App) -> Option<String> {
        let id = self.id.read(cx).value().to_string();
        if id != self.input_id && self.others.contains(&id) {
            return Some(id);
        }
        let mut seen = HashSet::new();
        self.rows.iter().map(|(_, _, st)| st.read(cx).value().to_string()).find(|v| !seen.insert(v.clone()))
    }
}

impl Render for IdsDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let grid = noshape_ui::rule(noshape_ui::role::border_control());
        let multiple = !self.rows.is_empty();
        let new_id = self.id.read(cx).value().to_string();
        let renames = self.renames(cx);
        let (id_change, row_change) = (new_id != self.input_id, !renames.is_empty());
        let errors = vsc::id_error(&new_id).is_some() || self.rows.iter().any(|(_, _, st)| vsc::id_error(&st.read(cx).value()).is_some());
        let duplicate = self.duplicate(cx);
        let can_confirm = duplicate.is_none() && (id_change || row_change) && !errors;
        crate::ui_script::note_dialog(|| {
            let field = |v: &str| serde_json::json!({ "label": null, "kind": "input", "value": v });
            let mut fields = vec![field(&self.input_name), field(&new_id)];
            for (_, name, st) in &self.rows {
                fields.push(field(name));
                fields.push(field(&st.read(cx).value()));
            }
            let title = if multiple { "Edit internal IDs" } else { "Edit internal ID" };
            let ok = if multiple { "Break references and change IDs" } else { "Break references and change ID" };
            serde_json::json!({ "kind": "modal", "title": title, "fields": fields, "buttons": [ok, "Cancel"] })
        });
        let cell = |w: f32| h_flex().w(px(w)).h(noshape_ui::md(34.)).flex_none().px(noshape_ui::field_side(4.)).border_r_1().border_b_1().border_color(grid).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary());
        let head = |w: f32, t: &str| cell(w).bg(noshape_ui::table_head(noshape_ui::role::surface_band())).map(noshape_ui::column_title).font_weight(noshape_ui::bold()).child(t.to_string());
        // Invalid: pink (the Input ID's cell also says why on hover).
        let id_cell = |st: &Entity<InputState>, tip: bool, cx: &App| {
            let err = vsc::id_error(&st.read(cx).value());
            cell(366.)
                .when(err.is_some(), |d| d.bg(noshape_ui::wrong(noshape_ui::role::danger_soft())))
                .child(div().id(SharedString::from(format!("vid-{}", st.entity_id()))).flex_1().when_some(err.filter(|_| tip), |d, e| d.tooltip(crate::ui::tooltip(e))).child(Input::new(st).appearance(false).when(noshape_ui::floating(), |field| field.px(px(0.))).text_size(noshape_ui::text_step(13.33))))
        };
        let table = |title: &str, name_head: &str, rows: Vec<(String, AnyElement)>| {
            let mut t = v_flex().border_l_1().border_t_1().border_color(grid).child(h_flex().child(head(200., name_head)).child(head(366., "Internal ID")));
            for (name, editor) in rows {
                t = t.child(h_flex().child(cell(200.).bg(noshape_ui::head_fill(noshape_ui::role::surface_quiet())).text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(name))).child(editor));
            }
            v_flex().gap(noshape_ui::between(4.)).when(multiple, |d| d.child(div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::accent_fill()).map(noshape_ui::page_title).child(title.to_string()))).child(t)
        };
        let id_rows = vec![(self.input_name.clone(), id_cell(&self.id, true, cx).into_any_element())];
        let option_rows: Vec<(String, AnyElement)> = self.rows.iter().map(|(_, name, st)| (name.clone(), id_cell(st, false, cx).into_any_element())).collect();
        let title = if multiple { "Edit internal IDs" } else { "Edit internal ID" };
        let info = if multiple { format!("Noshape finds the input {} and its rows by these IDs.", self.input_name) } else { format!("Noshape finds the input {} by this ID.", self.input_name) };
        let warning_text = if can_confirm && row_change {
            Some(format!("References to {0} break wherever a row of {1} with a changed ID is used.", self.studio_name, self.input_name))
        } else if can_confirm && id_change {
            Some(format!("Everything that uses {0} will go back to the default value of {1}, \"{2}\".", self.studio_name, self.input_name, self.default_display))
        } else {
            None
        };
        let warning = warning_text.map(|text| h_flex().gap(noshape_ui::between(12.)).px(noshape_ui::spaced(16.)).py(noshape_ui::spaced(14.)).rounded(noshape_ui::corner(4.)).bg(noshape_ui::role::warning_soft()).border_1().border_color(noshape_ui::role::warning_outline()).map(noshape_ui::page_notice).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child(crate::assets::icon("warning", 24., cx)).child(div().flex_1().min_w_0().child(text)));
        // Live ei-907: duplicates in a red box.
        let dup_box = duplicate.map(|d| div().px(noshape_ui::spaced(16.)).py(noshape_ui::spaced(12.)).rounded(noshape_ui::corner(4.)).bg(noshape_ui::role::modal_wrong_fill()).border_1().border_color(noshape_ui::role::modal_wrong_line()).map(noshape_ui::page_notice).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::modal_wrong_text()).child(format!("IDs must be unique. Cannot use duplicate ID \"{d}\".")));
        let (view, input_id) = (self.view.clone(), self.input_id.clone());
        v_flex()
            .w_full()
            .child(
                v_flex()
                    .px(noshape_ui::spaced(16.))
                    .pt(noshape_ui::spaced(16.))
                    .pb(noshape_ui::spaced(12.))
                    .gap(noshape_ui::between(8.))
                    .child(noshape_ui::modal_word(div().text_size(noshape_ui::text_step(20.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::accent_fill()), false).child(title))
                    .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(info)),
            )
            .child(div().h(noshape_ui::hairline()).bg(crate::os_ui::modal_rule()))
            .child(v_flex().p(noshape_ui::spaced(16.)).gap(noshape_ui::between(12.)).child(table("Input ID", "Name", id_rows)).when(multiple, |d| d.child(table("Row IDs", "Row name", option_rows))))
            .child(
                v_flex()
                    .px(noshape_ui::spaced(16.))
                    .py(noshape_ui::spaced(12.))
                    .joined()
                    .gap(noshape_ui::between(8.))
                    .border_t_1()
                    .border_color(crate::os_ui::modal_rule())
                    .children(dup_box)
                    .children(warning)
                    .child(
                        h_flex()
                            .justify_end()
                            .joined()
                            .gap(noshape_ui::between(8.))
                            .child(gpui_kit::component::Disableable::disabled(crate::os_ui::primary_button("vid-ok", if multiple { "Break references and change IDs" } else { "Break references and change ID" }), !can_confirm).on_click(move |_, window, cx| {
                                let (old, new_id, renames) = (input_id.clone(), new_id.clone(), renames.clone());
                                let _ = view.update(cx, |t, cx| t.cfg_edit(vsc::EDIT_IDS, cx, move |c| c.change_ids(&old, &new_id, &renames)));
                                window.close_dialog(cx);
                            }))
                            .child(crate::os_ui::cancel_button("vid-cancel", "Cancel", cx).on_click(|_, window, cx| window.close_dialog(cx))),
                    ),
            )
    }
}

/// Whether a configuration input passes the Filter inputs box: plain text matches its name; a command (`:name`,
/// `:internalid`, `:variablename`, `:hasvisibilitycondition`) its own key, the value optionally quoted (the yes / no
/// command takes true / false, empty = true).
fn input_passes(cfg: &noshape_model::variables::VsConfiguration, input: &ConfigInput, query: &str) -> bool {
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
    match cmd {
        "name" => has(&input.name),
        "internalid" => has(&input.id),
        "variablename" => cfg.configured.iter().any(|c| c.input == input.id && has(&c.variable)),
        "hasvisibilitycondition" => input.visible_when.is_some() == !matches!(value.as_str(), "false" | "no" | "0"),
        _ => false,
    }
}
