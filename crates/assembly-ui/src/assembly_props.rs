//! Assembly Properties… (part / assembly metadata), Instance properties…
//! (Reference designator), the instance list's state pills and Dynamic
//! suppression (live assembly/100–104).

use super::*;
use crate::properties_dialog::{MetaSpec, MetaValues};
use gpui_kit::component::input::InputEvent;
use std::rc::Rc;

pub use noshape_ops::assembly::DynTarget;
use noshape_model::assembly::BomBehavior;
use noshape_ops::derived::same_document;
use noshape_model::configured_properties::part_properties_in;
use noshape_model::partstudio::{PartProperties, PartStudio};
use noshape_ops::studio::{apply_part_values, set_part_properties, PartPropertyValues};

/// The dialogs' gray "?" help button (14 px, `#888`).
pub(super) fn help_dot(topic: &'static str) -> Stateful<Div> {
    crate::ui::help_mark(topic, noshape_ui::role::icon_help_strong())
}

use crate::properties_dialog::{mass_text, mass_typed};

/// `body`'s own properties, and those it has in configuration `config`.
fn part_and_configured(ps: &PartStudio, body: &BodyId, config: &ConfigValues) -> (PartProperties, PartProperties) {
    let own = ps.part_properties.get(body).cloned().unwrap_or_default();
    let shown = part_properties_in(ps, body, config).map(|p| p.into_owned()).unwrap_or_default();
    (own, shown)
}

impl AssemblyView {
    /// Instance row › Properties…: the metadata of the part (or
    /// subassembly) the instance shows.
    pub(super) fn open_instance_metadata(&mut self, top: InstanceId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(top).cloned()) else { return };
        self.open_metadata_of(inst, vec![top], window, cx);
    }

    /// The pieces cut off the parts of `body`'s studio.
    pub(super) fn pieces_of(&self, studio: TabId, body: &BodyId) -> Vec<(BodyId, BodyId)> {
        self.result.occurrences.iter().find(|o| o.studio == studio && o.body == *body).map(|o| o.context.pieces()).unwrap_or_default()
    }

    /// Properties… of an instance's source (a nested occurrence's too, at
    /// `path`).
    pub(super) fn open_metadata_of(&mut self, inst: Instance, path: Vec<InstanceId>, window: &mut Window, cx: &mut Context<Self>) {
        match inst.source.clone() {
            InstanceSource::Assembly { assembly, .. } => self.open_assembly_properties(assembly, window, cx),
            InstanceSource::Part { studio, body, config } => {
                // (The nested one's own configuration, as its subassembly's gives it.)
                let config = self.result.occurrences.iter().find(|o| o.path.starts_with(&path) && o.body == body).map(|o| o.config.clone()).unwrap_or(config);
                let (props, shown, name) = {
                    let doc = &self.doc.read(cx).session.doc;
                    let (props, shown) = match doc.tab(studio).map(|t| &t.content) {
                        Some(TabContent::PartStudio(ps)) => part_and_configured(ps, &body, &config),
                        _ => Default::default(),
                    };
                    let name = self.result.occurrences.iter().find(|o| o.path.starts_with(&path) && o.body == body).map(|o| o.body_name.clone()).unwrap_or_else(|| inst.name.rsplit_once(" <").map(|(b, _)| b.to_string()).unwrap_or(inst.name.clone()));
                    (props, shown, name)
                };
                // The computed mass off the UI thread (a big imported part takes seconds): "Calculating…" until it comes.
                let part = self.result.occurrences.iter().find(|o| o.path.starts_with(&path)).filter(|_| shown.material.is_some()).map(|o| (o.context.clone(), o.body.clone()));
                let density = shown.density;
                let units = self.doc.read(cx).session.doc.settings.units;
                let mass = cx.background_spawn(async move {
                    let (ctx, body) = part?;
                    let m = noshape_model::regen::measure::mass_properties(&ctx, std::slice::from_ref(&body), &|_: &BodyId| density)?.mass?;
                    Some(mass_text(&units, m))
                });
                let mut spec = MetaSpec {
                    category: "Onshape Part",
                    material: Some(shown.material.clone().unwrap_or_else(|| "Unassigned".into())),
                    computed_mass: None,
                    bom_options: None,
                    drawing_info: None,
                    values: MetaValues {
                        name,
                        description: props.description.clone().unwrap_or_default(),
                        part_number: props.part_number.clone().unwrap_or_default(),
                        revision: props.revision.clone().unwrap_or_default(),
                        meta: props.meta.clone(),
                        mass_override: shown.mass_override.map(|m| mass_text(&units, m)),
                        bom: 0,
                        drawing: None,
                    },
                };
                let configured = match self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) {
                    Some(TabContent::PartStudio(ps)) => spec.values.take_configured(ps, &body, &config),
                    _ => Vec::new(),
                };
                let (kept, own_mass, mass_shown) = (configured.clone(), props.mass_override, spec.values.mass_override.clone());
                let (doc, view, pieces) = (self.doc.clone(), cx.entity(), self.pieces_of(studio, &body));
                crate::properties_dialog::open_properties_mass_later(
                    spec,
                    mass,
                    configured,
                    move |v, _, cx| {
                        let body = body.clone();
                        let values = PartPropertyValues {
                            name: v.name.clone(),
                            description: v.description.clone(),
                            part_number: v.part_number.clone(),
                            revision: v.revision.clone(),
                            meta: v.meta.clone(),
                            mass_override: if kept.contains(&"Mass") { own_mass } else { mass_typed(&units, &v.mass_override, &mass_shown, own_mass) },
                        };
                        doc.update(cx, |d, cx| {
                            d.edit_studio(studio, &format!("Properties : {}", v.name), cx, |ps| set_part_properties(ps, &body, &values, &kept, &pieces));
                        });
                        view.update(cx, |this, cx| this.refresh_scene(true, cx));
                    },
                    window,
                    cx,
                );
            }
            // A part of another document at a version (live 2464): its properties there, editable but for Name,
            // Not revision managed and the Mass override; Save writes them into that version, not the source's workspace.
            InstanceSource::External { key, body: Some(body), config } => {
                use crate::properties_dialog::{MetaSpec, MetaValues};
                let Some(r) = crate::derived::ExternalRef::parse(&key) else { return };
                let config = self.result.occurrences.iter().find(|o| o.path.starts_with(&path) && o.body == body).map(|o| o.config.clone()).unwrap_or(config);
                let snapshot = crate::derived::external_snapshot(&r.path, r.microversion).ok();
                let ps = snapshot.as_ref().and_then(|d| match d.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| &t.content) {
                    Some(TabContent::PartStudio(ps)) => Some(ps),
                    _ => None,
                });
                let (props, shown) = ps.map(|ps| part_and_configured(ps, &body, &config)).unwrap_or_default();
                let name = self.result.occurrences.iter().find(|o| o.path.starts_with(&path) && o.body == body).map(|o| o.body_name.clone()).unwrap_or_else(|| inst.name.rsplit_once(" <").map(|(b, _)| b.to_string()).unwrap_or(inst.name.clone()));
                let mut values = MetaValues {
                    name,
                    description: props.description.clone().unwrap_or_default(),
                    part_number: props.part_number.clone().unwrap_or_default(),
                    revision: props.revision.clone().unwrap_or_default(),
                    meta: props.meta.clone(),
                    mass_override: shown.mass_override.map(|m| mass_text(&self.doc.read(cx).session.doc.settings.units, m)),
                    ..Default::default()
                };
                let configured = ps.map(|ps| values.take_configured(ps, &body, &config)).unwrap_or_default();
                let kept: Vec<&str> = configured.iter().copied().chain(["Name"]).collect();
                let meta = MetaSpec { category: "Onshape Part", material: Some(shown.material.clone().unwrap_or_else(|| "Unassigned".into())), computed_mass: None, bom_options: None, drawing_info: None, values };
                let view = cx.entity();
                crate::properties_dialog::open_properties_read_only(
                    meta,
                    vec!["Name", "Not revision managed", "Override"],
                    configured,
                    move |v, _, cx| {
                        let mut p = props.clone();
                        let values = PartPropertyValues {
                            description: v.description.clone(),
                            part_number: v.part_number.clone(),
                            revision: v.revision.clone(),
                            meta: noshape_model::partstudio::ItemMeta { not_revision_managed: props.meta.not_revision_managed, ..v.meta.clone() },
                            mass_override: props.mass_override,
                            ..Default::default()
                        };
                        apply_part_values(&mut p, &values, &kept);
                        let (r, body) = (r.clone(), body.clone());
                        let save = cx.background_spawn(async move { crate::derived::save_version_part_properties(&r, &body, p) });
                        let view = view.clone();
                        cx.spawn(async move |cx| {
                            let result = save.await;
                            view.update(cx, |this, cx| this.version_properties_saved(result, cx))
                        })
                        .detach();
                    },
                    window,
                    cx,
                );
            }
            // Another document's assembly at a version (live hm1229-asm-linkedsub-rows2), as its part.
            InstanceSource::External { key, body: None, .. } => {
                let Some(r) = crate::derived::ExternalRef::parse(&key) else { return };
                let read = match crate::derived::external_assembly(&r) {
                    Ok(read) => read,
                    Err(e) => {
                        self.message = Some((true, format!("Properties could not be read: {e:#}")));
                        return cx.notify();
                    }
                };
                let Some((name, props)) = read else { return };
                let units = self.doc.read(cx).session.doc.settings.units;
                let mass = self.mass_within_later(path, cx);
                let view = cx.entity();
                crate::properties_dialog::open_properties_read_only_mass_later(
                    assembly_spec(name, &props, None, &units),
                    vec!["Name", "Not revision managed", "Override"],
                    mass,
                    move |v, window, cx| {
                        let text = |s: &str| Some(s.to_string()).filter(|s| !s.is_empty());
                        let p = noshape_model::assembly::AssemblyProperties {
                            description: text(&v.description),
                            part_number: text(&v.part_number),
                            revision: text(&v.revision),
                            meta: noshape_model::partstudio::ItemMeta { not_revision_managed: props.meta.not_revision_managed, ..v.meta.clone() },
                            bom_behavior: BomBehavior::ALL.get(v.bom).copied().unwrap_or_default(),
                            ..props.clone()
                        };
                        let r = r.clone();
                        let save = cx.background_spawn(async move { crate::derived::save_version_assembly_properties(&r, p) });
                        let view = view.clone();
                        window.spawn(cx, async move |cx| {
                            let result = save.await;
                            view.update_in(cx, |this, window, cx| {
                                // The evaluation holds the linked assembly as it was read.
                                this.schedule_eval(window, cx);
                                this.version_properties_saved(result, cx)
                            })
                        })
                        .detach();
                    },
                    window,
                    cx,
                );
            }
            // A standard content part (live skb 10-20): Name and Material shown, Part number and Description its
            // own, kept user wide for its configuration as the Insert panel's pencil keeps them.
            InstanceSource::Standard { spec } => {
                use crate::properties_dialog::{MetaSpec, MetaValues};
                let props = super::standard_content::std_props(&spec);
                let generated = spec.description();
                let values = MetaValues { name: spec.part_name(), description: props.description.clone().unwrap_or_else(|| generated.clone()), part_number: props.part_number.clone(), ..Default::default() };
                let meta = MetaSpec { category: "Onshape Part", material: Some(spec.material().to_string()), computed_mass: None, bom_options: None, drawing_info: None, values };
                crate::properties_dialog::open_properties_read_only(
                    meta,
                    vec!["Name"],
                    Vec::new(),
                    move |v, _, _| {
                        let description = (v.description != generated).then_some(v.description.clone());
                        super::standard_content::save_std_props(&spec, super::standard_content::StdProps { part_number: v.part_number.trim().to_string(), description });
                    },
                    window,
                    cx,
                );
            }
            _ => {
                if let Some(studio) = inst.source.studio() {
                    crate::assembly_hooks::tab_properties(self.doc.clone(), studio, window, cx);
                }
            }
        }
    }

    /// Top row (or subassembly) › Properties…: the assembly's metadata,
    /// with "Subassembly BOM behavior" and no Material / Mass.
    pub(super) fn open_assembly_properties(&mut self, tab: noshape_model::document::TabId, window: &mut Window, cx: &mut Context<Self>) {
        // This assembly's own row: its computed mass and Mass override
        // (live assembly/726: "Mass ƒ ☑ Override 2 lb").
        if tab != self.tab {
            open_assembly_metadata(self.doc.clone(), tab, None, window, cx);
            return;
        }
        // Worked out off the UI thread (big imported parts take seconds): "Calculating…" until it comes.
        let mass = self.assembly_total_mass_later(cx);
        open_assembly_metadata_mass_later(self.doc.clone(), tab, mass, window, cx);
    }

    fn version_properties_saved(&mut self, result: anyhow::Result<()>, cx: &mut Context<Self>) {
        match result {
            Ok(()) => self.refresh_scene(true, cx),
            Err(e) => {
                self.message = Some((true, format!("Properties could not be saved: {e:#}")));
                cx.notify();
            }
        }
    }

    /// Instance row › Instance properties…: the Reference designator.
    pub(super) fn open_instance_properties(&mut self, top: InstanceId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(top).cloned()) else { return };
        let view = cx.entity();
        crate::properties_dialog::open_instance_properties(
            inst.name.clone(),
            inst.reference_designator.clone().unwrap_or_default(),
            move |v, _, cx| {
                view.update(cx, |this, cx| {
                    this.edit(noshape_ops::assembly::INSTANCE_PROPERTIES_DESCRIPTION, cx, |a| noshape_ops::assembly::set_reference_designator(a, top, &v));
                })
            },
            window,
            cx,
        );
    }

    /// The release state of the part / assembly an instance shows (the
    /// instance list's state pill).
    pub(super) fn instance_state(&self, inst: &Instance, cx: &App) -> String {
        let doc = &self.doc.read(cx).session.doc;
        match &inst.source {
            InstanceSource::Part { studio, body, .. } => match doc.tab(*studio).map(|t| &t.content) {
                Some(TabContent::PartStudio(ps)) => ps.part_properties.get(body).map(|p| p.meta.state().to_string()),
                _ => None,
            },
            InstanceSource::Assembly { assembly, .. } => match doc.tab(*assembly).map(|t| &t.content) {
                Some(TabContent::Assembly(a)) => Some(a.properties.meta.state().to_string()),
                _ => None,
            },
            _ => None,
        }
        .unwrap_or_else(|| noshape_model::partstudio::RELEASE_STATES[0].to_string())
    }

    /// The gray state pill after an instance's name ("In progress";
    /// `span.os-item-identifier-state`: `#eee`, 13.3 px `#333`, radius 3).
    pub(super) fn state_pill(state: String) -> AnyElement {
        div()
            .flex_none()
            .max_w(noshape_ui::text_width(30.))
            .h(noshape_ui::text_line(18.))
            .pl(noshape_ui::spaced(4.))
            .pr(noshape_ui::spaced(3.))
            .rounded(noshape_ui::corner(3.))
            .bg(noshape_ui::role::surface_well())
            .text_size(noshape_ui::text_step(13.3))
            .text_color(noshape_ui::role::text_primary())
            .map(noshape_ui::tag)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(state)
            .into_any_element()
    }

    // ------------------------------------------------------------ Dynamic suppression

    /// Dynamic suppression ▸ Add expression…: the "Dynamic suppression"
    /// dialog with its "Unsuppressed if" field (instances and mates).
    /// The stored "Unsuppressed if" expression of `target`.
    fn stored_unsuppressed_if(&self, target: DynTarget, cx: &App) -> Option<String> {
        self.assembly(cx).and_then(|a| match target {
            DynTarget::Instance(id) => a.instance(id).and_then(|i| i.unsuppressed_if.clone()),
            DynTarget::Mate(id) => a.mate(id).and_then(|m| m.unsuppressed_if.clone()).or_else(|| a.unsuppressed_if.get(&id).cloned()),
            DynTarget::Folder(id) => a.folders.iter().find(|f| f.id == id).and_then(|f| f.unsuppressed_if.clone()),
        })
    }

    pub(super) fn open_dynamic_suppression(&mut self, target: DynTarget, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.stored_unsuppressed_if(target, cx).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).default_value(current));
        // Live (asm-menu-add-expression): Enter on a changed expression applies it and selects it (the panel stays);
        // the next Enter closes the panel.
        let sub = cx.subscribe_in(&st, window, move |this: &mut Self, st, ev: &InputEvent, window, cx| {
            if !matches!(ev, InputEvent::PressEnter { .. }) {
                return;
            }
            let typed = Some(st.read(cx).value().trim().to_string()).filter(|t| !t.is_empty());
            let applied = this.ui.dyn_applied.clone().unwrap_or_else(|| this.stored_unsuppressed_if(target, cx));
            if typed == applied {
                this.accept_dynamic_suppression(cx);
                return;
            }
            // Applied in the panel; committed when it closes (live: no history step yet).
            this.ui.dyn_applied = Some(typed);
            st.update(cx, |s, cx| s.select_all(window, cx));
            cx.notify();
        });
        self.ui.dyn_applied = None;
        self.message = None;
        st.update(cx, |s, cx| s.focus(window, cx));
        self.ui.dynamic_suppression = Some((target, st, sub));
        cx.notify();
    }

    pub(super) fn accept_dynamic_suppression(&mut self, cx: &mut Context<Self>) {
        self.ui.dyn_applied = None;
        let Some((target, st, _)) = self.ui.dynamic_suppression.take() else { return };
        let text = Some(st.read(cx).value().trim().to_string()).filter(|t| !t.is_empty());
        // Live asm-menu-add-expression: "Dynamic suppression added." once an expression is set.
        if text.is_some() && self.stored_unsuppressed_if(target, cx).is_none() {
            self.message = Some((false, "Dynamic suppression added.".into()));
        }
        self.set_dynamic_suppression(target, text, cx);
    }

    /// Set (or remove, `None`) the "Unsuppressed if" expression.
    pub(super) fn set_dynamic_suppression(&mut self, target: DynTarget, text: Option<String>, cx: &mut Context<Self>) {
        // An instance in a multi-selection: all of the selection's (live2 fields.json, two instances' menu).
        let targets: Vec<DynTarget> = match target {
            DynTarget::Instance(id) if self.selected.len() > 1 && self.selected.contains(&id) => self.selected.iter().map(|i| DynTarget::Instance(*i)).collect(),
            t => vec![t],
        };
        self.edit(noshape_ops::assembly::DYNAMIC_SUPPRESSION_DESCRIPTION, cx, |a| {
            for t in targets {
                noshape_ops::assembly::set_unsuppressed_if(a, t, text.clone());
            }
        });
        self.refresh_scene(true, cx);
        cx.notify();
    }

    /// Dynamic suppression menu entries: "Dynamic suppression ▸ Add
    /// expression…", or once an expression is set "Unsuppress" (drops it)
    /// and "Edit dynamic suppression ▸ Edit expression… / Remove expression"
    /// (live assembly/142, asm-menu-edit-dynamic-suppression).
    pub(super) fn dynamic_suppression_entries(target: DynTarget, set: bool) -> Vec<behaviors::MenuEntry> {
        use behaviors::MenuEntry;
        let open: MenuAct = Rc::new(move |t, w, cx| t.open_dynamic_suppression(target, w, cx));
        let unsuppress: MenuAct = Rc::new(move |t, _, cx| t.set_dynamic_suppression(target, None, cx));
        // Live asm-menu-dynamic-suppression-remove-expression: "Dynamic suppression removed.".
        let remove: MenuAct = Rc::new(move |t, _, cx| {
            t.set_dynamic_suppression(target, None, cx);
            t.message = Some((false, "Dynamic suppression removed.".into()));
        });
        let item = |label: &str, act: MenuAct| MenuEntry::Item { label: label.into(), icon: None, disabled: false, act };
        if set {
            vec![item("Unsuppress", unsuppress), MenuEntry::Sub { label: "Edit dynamic suppression".into(), children: vec![item("Edit expression…", open), item("Remove expression", remove)] }]
        } else {
            vec![MenuEntry::Sub { label: "Dynamic suppression".into(), children: vec![item("Add expression…", open)] }]
        }
    }

    /// Onshape's 220 px feature-style dialog: "Dynamic suppression" header
    /// with ✓ ✕, one "Unsuppressed if" expression row, and `?`.
    pub(super) fn render_dynamic_suppression(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, st, _) = self.ui.dynamic_suppression.as_ref()?;
        let field = crate::os_ui::input_h(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.33)), 25.);
        Some(
            v_flex()
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, noshape_ui::feature_room(220.)))
                .text_color(noshape_ui::role::text_primary())
                // Esc from the expression (unedited: its field passes it on) closes the panel as anywhere else (live
                // asm-menu-dynamic-suppression-edit-expression).
                .on_action(cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| this.on_cancel(&crate::actions::Cancel, window, cx)))
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Dynamic suppression"))
                        .child(
                            div()
                                .id("dynsup-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_dynamic_suppression(cx))),
                        )
                        .child(
                            div()
                                .id("dynsup-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.dynamic_suppression = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .w(noshape_ui::row_width(194.))
                        .h(px(noshape_ui::setting_row(26.)))
                        .child(div().w(noshape_ui::text_width(96.)).flex_none().ml(noshape_ui::text_inset()).pl(noshape_ui::inset(5.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::setting_name).child(noshape_ui::cut_name("Unsuppressed if")))
                        .child(div().w(noshape_ui::text_width(98.)).flex_grow(1.).border_b_1().border_color(noshape_ui::role::accent_fill()).map(noshape_ui::setting_field).map(noshape_ui::setting_box).child(field)),
                )
                .child(noshape_ui::help_foot(4., true).child(help_dot("Dynamic suppression")))
                .into_any_element(),
        )
    }
}

// ---------------------------------------------------------------- Edit in context

impl AssemblyView {
    /// The assembly view's camera seen from a Part Studio placed by `to_studio`.
    fn camera_in(&self, to_studio: glam::DMat4, cx: &App) -> noshape_render::Camera {
        let mut cam = self.viewport.read(cx).camera;
        let (_, rot, _) = to_studio.to_scale_rotation_translation();
        cam.target = to_studio.transform_point3(cam.target);
        cam.rotation = rot * cam.rotation;
        cam
    }

    /// Instance menu › Edit in context: switch to the instance's Part
    /// Studio with the rest of the assembly shown around it (in the
    /// Part Studio's coordinates), the part selected.
    /// Assembly contexts of this assembly in a Part Studio: (id, name).
    pub(super) fn contexts_in(&self, studio: TabId, cx: &App) -> Vec<(u32, String)> {
        match self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) {
            Some(TabContent::PartStudio(ps)) => {
                let referenced = noshape_model::in_context::referenced_contexts(&ps.features);
                ps.contexts.iter().filter(|c| c.assembly == self.tab && referenced.contains(&c.id)).map(|c| (c.id, c.name.clone())).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Instance › Update context ▸ <context>: a new snapshot of the
    /// assembly as it is now around the context's primary instance (or
    /// this one); features referencing it regenerate.
    pub(super) fn update_context(&mut self, top: InstanceId, studio: TabId, id: u32, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx).cloned() else { return };
        let Some(TabContent::PartStudio(ps)) = self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) else { return };
        let Some(old) = ps.contexts.iter().find(|c| c.id == id).cloned() else { return };
        let Some(fresh) = noshape_ops::in_context::refreshed(&old, &self.result, &asm, Some(top)) else { return };
        self.doc.update(cx, |d, cx| {
            d.edit_document(&noshape_ops::in_context::update_description(&old.name), cx, |doc| {
                if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(studio).map(|t| &mut t.content)
                    && let Some(c) = ps.contexts.iter_mut().find(|c| c.id == id)
                {
                    *c = fresh;
                }
            })
        });
        cx.default_global::<StaleContexts>().0.remove(&(studio, id));
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(studio)));
    }

    /// The Assembly contexts an instance takes part in: (studio, context
    /// id, name, primary instance?, update available?). Every other
    /// instance of the context's Part Studio is listed too, whichever part
    /// (dashed arrow, live 517; behaviours "skasm (2026-10-31, P3
    /// workflow-derived rows 29 / 30)": Part 2 <1> beside the edited Part 1 <1>).
    pub(super) fn instance_contexts(&self, top: InstanceId, cx: &App) -> Vec<(TabId, u32, String, bool, bool)> {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(top)) else { return Vec::new() };
        let studio = match &inst.source {
            InstanceSource::Part { studio, .. } | InstanceSource::PartStudio { studio, .. } => *studio,
            _ => return Vec::new(),
        };
        let Some(TabContent::PartStudio(ps)) = self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) else { return Vec::new() };
        // A context exists for the user only once a feature references it
        // (live assembly/548: Edit in context alone adds no context arrow).
        let referenced = noshape_model::in_context::referenced_contexts(&ps.features);
        let stale = cx.try_global::<StaleContexts>();
        ps.contexts
            .iter()
            .filter(|c| c.assembly == self.tab && referenced.contains(&c.id))
            .map(|c| {
                let primary = c.primary == vec![top.0];
                let out_of_date = stale.is_some_and(|s| s.0.contains(&(studio, c.id)));
                (studio, c.id, c.name.clone(), primary, out_of_date)
            })
            .collect()
    }

    /// Publish which Part Studio contexts of this assembly are out of date
    /// (the Part Studio's blue dots, live 520–521).
    pub(super) fn publish_stale_contexts(&self, cx: &mut Context<Self>) {
        let mut flags: Vec<((TabId, u32), bool)> = Vec::new();
        for t in &self.doc.read(cx).session.doc.tabs {
            let TabContent::PartStudio(ps) = &t.content else { continue };
            let referenced = noshape_model::in_context::referenced_contexts(&ps.features);
            // A context made by Create Part Studio in context has no primary instance: its state is the assembly seen
            // through its origin (ui-parity in-context-context-none: it read as out of date at once).
            for c in ps.contexts.iter().filter(|c| c.assembly == self.tab && referenced.contains(&c.id)) {
                flags.push(((t.id, c.id), noshape_ops::in_context::out_of_date_in(c, &self.result, Some(t.id))));
            }
        }
        let stale = &mut cx.default_global::<StaleContexts>().0;
        for (key, out_of_date) in flags {
            if out_of_date {
                stale.insert(key);
            } else {
                stale.remove(&key);
            }
        }
    }

    /// Instance row icons: a solid ⇦ on the primary instance (tooltip the
    /// context), a dashed one on other instances of its part, and a blue
    /// dot while an update is available (live 517, 519).
    pub(super) fn context_icons(&self, top: InstanceId, cx: &App) -> Option<AnyElement> {
        let list = self.instance_contexts(top, cx);
        let first = list.first()?;
        let primary = list.iter().any(|c| c.3);
        let names: Vec<String> = list.iter().map(|c| c.2.clone()).collect();
        let tip = if primary { names.join(", ") } else { format!("{}. Instance is not primary instance of context.", names.join(", ")) };
        let stale: Vec<String> = list.iter().filter(|c| c.4 && c.3).map(|c| c.2.clone()).collect();
        let _ = first;
        // Out of date: one icon (a short ⇦ and the blue dot, live
        // ns-icon-incontext-import-out-of-date) with one tooltip (qa5 DER11).
        if !stale.is_empty() {
            return Some(
                div()
                    .id(SharedString::from(format!("ctx-icon-{}", top.0)))
                    .flex_none()
                    .tooltip(crate::ui::tooltip(format!("Update available for {}", stale.join(", "))))
                    .child(crate::assets::icon("incontext-arrow-out-of-date", 20., cx))
                    .into_any_element(),
            );
        }
        Some(div().id(SharedString::from(format!("ctx-icon-{}", top.0))).flex_none().tooltip(crate::ui::tooltip(tip)).child(crate::assembly_context::context_arrow_icon(false, !primary)).into_any_element())
    }

    /// Instance › Set as primary instance ▸ <context>: the context is
    /// re-anchored on this instance (new snapshot around it).
    pub(super) fn set_primary_instance(&mut self, top: InstanceId, studio: TabId, id: u32, cx: &mut Context<Self>) {
        if let Some(TabContent::PartStudio(ps)) = self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content)
            && let Some(c) = ps.contexts.iter().find(|c| c.id == id)
        {
            let mut moved = c.clone();
            moved.primary = vec![top.0];
            self.doc.update(cx, |d, cx| {
                d.edit_document_not_undoable("Set as primary instance", cx, |doc| {
                    if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(studio).map(|t| &mut t.content)
                        && let Some(c) = ps.contexts.iter_mut().find(|c| c.id == id)
                    {
                        *c = moved;
                    }
                })
            });
            // The Part Studio regenerates on its own tab's change event.
            self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(studio)));
        }
        self.update_context(top, studio, id, cx);
    }

    pub(super) fn edit_in_context(&mut self, top: InstanceId, cx: &mut Context<Self>) {
        self.edit_in_context_with(top, None, cx);
    }

    /// Edit in context in an existing context (`Some`) or a new one.
    pub(super) fn edit_in_context_with(&mut self, top: InstanceId, existing: Option<u32>, cx: &mut Context<Self>) {
        self.edit_in_context_at(vec![top], existing, cx);
    }

    /// Edit in context of the occurrence at `path` (a part inside a
    /// subassembly too, live 1723).
    pub(super) fn edit_in_context_at(&mut self, path: Vec<InstanceId>, existing: Option<u32>, cx: &mut Context<Self>) {
        self.open_in_context(path, Some(existing), cx);
    }

    /// A double-click on an instance row (live2 fields.json doubleClickInstance): its Part Studio with the part
    /// selected and the assembly shown round it under "<assembly> displayed", no context made.
    pub(super) fn show_in_context(&mut self, path: Vec<InstanceId>, cx: &mut Context<Self>) {
        self.open_in_context(path, None, cx);
    }

    /// The Part Studio of the occurrence at `path` with the assembly round it; `context`: `Some(existing)` makes (or
    /// reuses) an assembly context there (Edit in context), `None` only displays the assembly.
    fn open_in_context(&mut self, path: Vec<InstanceId>, context: Option<Option<u32>>, cx: &mut Context<Self>) {
        let Some(inst) = self.occurrence_instance(&path, cx) else { return };
        if matches!(inst.source, InstanceSource::External { body: Some(_), .. }) {
            if context.is_some() {
                self.edit_in_context_other(path, cx);
            }
            return;
        }
        let Some(studio) = inst.source.studio() else { return };
        let Some(own) = self.result.occurrences.iter().find(|o| o.path.starts_with(&path)) else { return };
        let to_studio = own.transform.inverse();
        let occurrences = self
            .result
            .occurrences
            .iter()
            .filter(|o| !o.path.starts_with(&path) && !o.hidden && matches!(o.kind, BodyKind::Solid | BodyKind::Surface))
            .map(|o| crate::assembly_context::ContextOccurrence {
                top: o.top(),
                name: self.assembly(cx).and_then(|a| a.instance(o.top())).map(|i| i.name.clone()).unwrap_or_else(|| o.instance_name.clone()),
                mesh: o.mesh.clone(),
                transform: to_studio * o.transform,
                color: o.color,
            })
            .collect();
        let assembly_name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let part = match &inst.source {
            InstanceSource::Part { body, .. } => Some(body.clone()),
            _ => None,
        };
        let camera = Some(self.camera_in(to_studio, cx));
        let context = context.and_then(|existing| self.add_assembly_context(studio, Some(path), existing, to_studio, None, cx));
        cx.emit(AssemblyViewEvent::EditInContext(studio, Box::new(crate::assembly_context::AssemblyContext { assembly: self.tab, assembly_name, part, occurrences, insert_at: None, camera, context, other: None })));
    }

    /// Create version and update in assembly (live 2464): `instance`, a part of the document at `path`, moved to that
    /// document's microversion `mv` (its new version `name`).
    pub fn move_instance_to_version(&mut self, instance: InstanceId, path: &std::path::Path, mv: noshape_store::MicroversionId, name: &str, cx: &mut Context<Self>) {
        let Some(key) = self.assembly(cx).and_then(|a| a.instance(instance)).and_then(|i| i.source.external_key().map(str::to_string)) else { return };
        let Some(r) = crate::derived::ExternalRef::parse(&key).filter(|r| same_document(&r.path, path)) else { return };
        let new_key = crate::derived::ExternalRef { microversion: mv, ..r }.key();
        let shown = self.assembly(cx).and_then(|a| a.instance(instance)).map(|i| i.name.clone());
        self.edit(&format!("Update to {name}"), cx, |a| noshape_ops::assembly::repoint_external(a, &key, &new_key, Some(&[instance])));
        self.ext_updates.remove(&key);
        // Live context-create-version-update: "Version of Part 1 <1> updated to V3." (as Update all's).
        if let Some(n) = shown {
            self.message = Some((false, format!("Version of {n} updated to {name}.")));
            cx.notify();
        }
    }

    /// Edit in context on another document's part (live 2464): its document opens on Main, its Part Studio showing
    /// this assembly around the part (the context snapshot stored in that Part Studio, as for a part of this document).
    fn edit_in_context_other(&mut self, path: Vec<InstanceId>, cx: &mut Context<Self>) {
        let Some(inst) = self.occurrence_instance(&path, cx) else { return };
        let InstanceSource::External { key, body: Some(body), .. } = &inst.source else { return };
        let Some(r) = crate::derived::ExternalRef::parse(key) else { return };
        let Some(own) = self.result.occurrences.iter().find(|o| o.path.starts_with(&path)) else { return };
        let to_studio = own.transform.inverse();
        // The source's Main: the context goes into its Part Studio there.
        let head = noshape_store::Document::open_read_only(&r.path).ok().and_then(|s| s.head(s.default_branch().ok()?).ok());
        let Some(src) = head.and_then(|h| crate::derived::external_snapshot(&r.path, h).ok()) else {
            self.message = Some((true, "The linked document could not be opened.".into()));
            cx.notify();
            return;
        };
        let Some((studio, Some(TabContent::PartStudio(ps)))) = src.tabs.iter().find(|t| t.id.to_string() == r.tab).map(|t| (t.id, Some(&t.content))) else { return };
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let name_of = |p: &noshape_model::assembly::eval::InstancePath| names.get(&p[0]).cloned().unwrap_or_default();
        let Some(install) = noshape_ops::in_context::context_for(ps, &self.result, self.tab, Some(&path), None, to_studio, &name_of) else { return };
        let occurrences = self
            .result
            .occurrences
            .iter()
            .filter(|o| !o.path.starts_with(&path) && !o.hidden && matches!(o.kind, BodyKind::Solid | BodyKind::Surface))
            .map(|o| crate::assembly_context::ContextOccurrence { top: o.top(), name: names.get(&o.top()).cloned().unwrap_or_else(|| o.instance_name.clone()), mesh: o.mesh.clone(), transform: to_studio * o.transform, color: o.color })
            .collect();
        let assembly_name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let other = Some(crate::assembly_context::OtherAssembly { path: self.doc.read(cx).session.path.clone(), instance: path[0] });
        let ctx = crate::assembly_context::AssemblyContext { assembly: self.tab, assembly_name, part: Some(body.clone()), occurrences, insert_at: None, camera: Some(self.camera_in(to_studio, cx)), context: Some(install.0), other };
        cx.emit(AssemblyViewEvent::EditInContextOther(Box::new(crate::assembly_view::OtherInContext { path: r.path.clone(), studio, ctx, install })));
    }

    /// The Assembly context (snapshot) a Part Studio shows while edited in
    /// context: the one of this assembly with the same primary instance, or
    /// a new "Context N". Not undoable (Onshape keeps it only once a
    /// feature references it, see `PartStudioView::exit_context`).
    fn add_assembly_context(&mut self, studio: TabId, primary: Option<Vec<InstanceId>>, existing: Option<u32>, to_studio: glam::DMat4, origin: Option<Placement>, cx: &mut Context<Self>) -> Option<u32> {
        let names: HashMap<InstanceId, String> = self.assembly(cx).map(|a| a.instances.iter().map(|i| (i.id, i.name.clone())).collect()).unwrap_or_default();
        let name_of = |p: &noshape_model::assembly::eval::InstancePath| names.get(&p[0]).cloned().unwrap_or_default();
        let primary_path = primary;
        let Some(TabContent::PartStudio(ps)) = self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) else { return None };
        let (id, mut new_context) = noshape_ops::in_context::context_for(ps, &self.result, self.tab, primary_path.as_ref(), existing, to_studio, &name_of)?;
        if let Some(c) = &mut new_context {
            c.origin = origin;
        }
        self.doc.update(cx, |d, cx| {
            d.edit_document_not_undoable("Edit in context", cx, |doc| {
                if let Some(TabContent::PartStudio(ps)) = doc.tab_mut(studio).map(|t| &mut t.content) {
                    noshape_ops::in_context::install(ps, id, new_context);
                }
            })
        });
        // The Part Studio regenerates on its own tab's change event.
        self.doc.update(cx, |_, cx| cx.emit(crate::doc_model::DocEvent::TabChanged(studio)));
        Some(id)
    }
}

// ---------------------------------------------------------------- Reference manager

/// A referenced document with a newer version (Reference manager row).
#[derive(Clone)]
pub struct RefDoc {
    pub name: String,
    /// "Main" (this document's workspace) or the pinned version's label.
    pub current: String,
    /// Newest first; the first is what "Update" moves to.
    pub versions: Vec<crate::derived::VersionChoice>,
    /// External keys of the instances (empty: this document's workspace
    /// references).
    pub keys: Vec<String>,
    pub path: std::path::PathBuf,
    /// The document thumbnail (66x40 in the row, live 111).
    pub thumbnail: Option<std::sync::Arc<RenderImage>>,
    /// A newer version is there (the "Newer versions available for n documents" count): not this document's own
    /// row (Change to version…), nor one just updated (it stays listed, live ver-linked-selective-update).
    pub newer: bool,
    /// Another document's Main as it is now (the Version graph's Main row pins it); `None` for this document's own
    /// workspace references, which are on Main already.
    pub main: Option<noshape_store::MicroversionId>,
    /// Its assembly's own references are out of date: Update makes a new version of it (live hm1227-asm-updnest2).
    pub make: bool,
    /// Used only inside a linked assembly, which moves it when its own new version is made: by how many instances.
    pub inside: Option<usize>,
}

/// The Version graph's Main row as a pick (the other picks index `RefDoc::versions`).
pub const PICK_MAIN: usize = usize::MAX;

impl RefDoc {
    /// What a pick reads as ("Main", "V2", "Start").
    pub fn pick_label(&self, pick: usize) -> String {
        if pick == PICK_MAIN {
            return "Main".into();
        }
        self.versions.get(pick).map(|v| v.label.clone()).unwrap_or_default()
    }

    /// `None`: this document's own references, on Main already.
    fn choice(&self, pick: usize) -> Option<crate::derived::VersionChoice> {
        if pick == PICK_MAIN {
            return self.main.map(|head| crate::derived::VersionChoice { label: "Main".into(), microversion: head });
        }
        self.versions.get(pick).cloned()
    }

    /// The Version graph's rows: Main, then the versions newest first and Start.
    pub fn picker_rows(&self) -> Vec<String> {
        std::iter::once("Main".to_string()).chain(self.versions.iter().map(|v| v.label.clone())).collect()
    }
}

/// The open Reference manager: tab (0 Update to latest, 1 Selective
/// update), documents, checked rows and per-row chosen versions.
#[derive(Clone)]
pub struct RefManager {
    /// Change to version…: only these instances (else every reference).
    pub scope: Option<Vec<InstanceId>>,
    pub tab: u8,
    pub docs: Vec<RefDoc>,
    pub checked: HashSet<usize>,
    pub chosen: HashMap<usize, usize>,
    /// The document whose Version graph is open (Selective update's ⎇).
    pub picking: Option<usize>,
    /// The row's control a click left with the keyboard: "checkbox" or "button" (the ⎇) (live
    /// ver-linked-selective-update).
    pub focus: Option<&'static str>,
    /// New versions of linked documents are being made.
    pub updating: bool,
}

impl RefManager {
    /// Whether Update moves row `i`.
    fn updates(&self, i: usize) -> bool {
        let d = &self.docs[i];
        if self.tab == 1 { self.checked.contains(&i) && self.to_label(i) != d.current } else { d.newer }
    }

    /// Row `i`'s new version has to be made: Update to latest only. Selective update lists this assembly's own
    /// references, "V1 ⇨ V1" with nothing to update for such a one (live hm1228-asm-updsel).
    fn makes(&self, i: usize) -> bool {
        self.tab == 0 && self.docs[i].make
    }

    fn to_label(&self, i: usize) -> String {
        if self.makes(i) { "new version".into() } else { self.docs[i].pick_label(self.chosen.get(&i).copied().unwrap_or(0)) }
    }

    /// `own`: this document's file.
    pub fn panel(&self, own: &std::path::Path) -> crate::reference_panel::ReferencePanel {
        use crate::reference_panel::{ReferenceMark, ReferencePanel, ReferenceRow};
        let on_main = |d: &RefDoc| d.keys.is_empty() && d.inside.is_none();
        let mark = |d: &RefDoc| (!on_main(d)).then(|| ReferenceMark { own: same_document(&d.path, own), newer: d.newer, inside: d.make });
        let pick = |i: usize| self.chosen.get(&i).copied().unwrap_or(0);
        // Update to latest lists only what has a newer version (live hm1223-refdlg).
        let listed = self.docs.iter().enumerate().filter(|(_, d)| if self.tab == 1 { d.inside.is_none() } else { d.newer });
        ReferencePanel {
            updating: self.updating,
            tab: self.tab,
            // This document's own row (Change to version…) isn't a newer one (live asm-menu-change-to-version).
            newer: self.docs.iter().filter(|d| d.newer).count(),
            rows: listed.map(|(i, d)| ReferenceRow { name: d.name.clone(), current: d.current.clone(), to: self.to_label(i), checked: self.checked.contains(&i), mark: mark(d), thumbnail: d.thumbnail.clone() }).collect(),
            graph: self.picking.and_then(|i| self.docs.get(i).map(|d| (d.name.clone(), d.picker_rows(), if pick(i) == PICK_MAIN { 0 } else { pick(i) + 1 }))),
        }
    }
}

/// The new versions Update made of the linked documents that were out of date inside, by row.
type VersionsMade = HashMap<usize, crate::derived::VersionChoice>;

/// The documents out of date inside a linked assembly, each once, the outer ones first.
fn inner_documents<'a>(newer: &'a noshape_ops::nested_updates::Newer, out: &mut Vec<&'a noshape_ops::nested_updates::Inside>) {
    for i in &newer.inside {
        if !out.iter().any(|x| x.path == i.path && x.from == i.from) {
            out.push(i);
        }
        inner_documents(&i.newer, out);
    }
}

/// The row of another document in use at `mv`, if it has something newer (`make`: a version yet to be made).
fn linked_doc(path: std::path::PathBuf, keys: Vec<String>, mv: noshape_store::MicroversionId, make: bool, inside: Option<usize>) -> Option<RefDoc> {
    let info = crate::derived::external_doc_info(&path).ok()?;
    let head = info.versions.iter().find(|v| v.label == "Current state").map(|v| v.microversion);
    let mut versions: Vec<crate::derived::VersionChoice> = info.versions.iter().filter(|v| v.label != "Current state").cloned().collect();
    if !make && versions.first().is_none_or(|v| v.microversion == mv) {
        return None;
    }
    let current = versions.iter().find(|v| v.microversion == mv).map(|v| v.label.clone()).or_else(|| (head == Some(mv)).then(|| "Main".to_string())).unwrap_or_else(|| format!("state {}", mv.short()));
    // The Version graph ends at the document's Start (live ver-linked-selective-update).
    if let Some(start) = info.start {
        versions.push(crate::derived::VersionChoice { label: info.start_name.clone(), microversion: start });
    }
    let thumbnail = crate::assembly_hooks::file_thumbnail(&path);
    Some(RefDoc { name: info.name, current, versions, keys, path, thumbnail, newer: true, main: head, make, inside })
}

/// What Update all made of a document out of date inside.
enum Made {
    Version(crate::derived::VersionChoice),
    /// This document: the linked ones have their new versions, its own references move in its open session.
    Own(noshape_ops::nested_updates::Moves),
}

impl Made {
    /// `doc`: this document as it stands, its file at `own`.
    fn of(path: &std::path::Path, tabs: &[String], from: &str, own: &std::path::Path, doc: Option<&noshape_model::document::Document>) -> anyhow::Result<Self> {
        match doc.filter(|_| same_document(path, own)) {
            Some(doc) => noshape_ops::nested_updates::Moves::of_own(doc, path, tabs, from).map(Made::Own),
            None => noshape_ops::nested_updates::make_version(path, tabs, from, own).map(Made::Version),
        }
    }
}

impl AssemblyView {
    /// What another document's reference can be brought up to (looked up in the background when the assembly opened).
    fn newer_reference(&self, key: &str, own: &std::path::Path) -> Option<noshape_ops::nested_updates::Newer> {
        match self.ext_updates.get(key) {
            Some(n) => n.clone(),
            None => crate::derived::ExternalRef::parse(key).and_then(|r| noshape_ops::nested_updates::newer(&r, own)),
        }
    }

    /// Referenced documents that have newer versions.
    fn referenced_docs(&self, scope: Option<&[InstanceId]>, cx: &App) -> Vec<RefDoc> {
        let mut out = Vec::new();
        let Some(asm) = self.assembly(cx) else { return out };
        let dm = self.doc.read(cx);
        let in_scope = |i: &Instance| scope.is_none_or(|s| s.contains(&i.id));
        // This document's workspace references (Main) and its versions.
        let local = asm.instances.iter().filter(|i| in_scope(i)).any(|i| matches!(i.source, InstanceSource::Part { .. } | InstanceSource::PartStudio { .. } | InstanceSource::Assembly { .. }));
        if local && let Ok(vs) = dm.session.store.list_versions() {
            let mut versions: Vec<crate::derived::VersionChoice> = vs.iter().rev().map(|v| crate::derived::VersionChoice { label: v.name.clone(), microversion: v.microversion }).collect();
            // Change to version… offers the document's Start too (live asm-menu-change-to-version: "Main ⇨ Start").
            if scope.is_some()
                && let Some(root) = dm.session.store.graph().ok().and_then(|g| g.microversions.iter().find(|m| m.parents.is_empty()).map(|m| m.id))
            {
                versions.push(crate::derived::VersionChoice { label: dm.session.store.start_name(), microversion: root });
            }
            if !versions.is_empty() {
                let thumbnail = dm.session.store.get_meta("thumbnail").ok().flatten().as_deref().and_then(crate::library::decode_thumbnail);
                out.push(RefDoc { name: dm.name(), current: dm.session.store.branch(dm.session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()), versions, keys: Vec::new(), path: dm.session.path.clone(), thumbnail, newer: false, main: None, make: false, inside: None });
            }
        }
        // Other documents (and this one pinned to a version).
        let mut by_path: Vec<(std::path::PathBuf, Vec<String>, noshape_store::MicroversionId)> = Vec::new();
        // (A pinned reference stays on its version: live 2464.)
        for i in asm.instances.iter().filter(|i| in_scope(i) && !asm.pinned_references.contains(&i.id)) {
            let Some(k) = i.source.external_key() else { continue };
            let Some(r) = crate::derived::ExternalRef::parse(k) else { continue };
            match by_path.iter_mut().find(|(p, _, mv)| same_document(p, &r.path) && *mv == r.microversion) {
                Some(e) => {
                    if !e.1.iter().any(|x| x == k) {
                        e.1.push(k.to_string());
                    }
                }
                None => by_path.push((r.path.clone(), vec![k.to_string()], r.microversion)),
            }
        }
        // Update all goes through a linked assembly that is out of date inside (live hm1227-asm-updnest2).
        let own = self.doc.read(cx).session.path.clone();
        let nested: Vec<Vec<noshape_ops::nested_updates::Newer>> = by_path.iter().map(|(_, keys, _)| if scope.is_some() { Vec::new() } else { keys.iter().filter_map(|k| self.newer_reference(k, &own)).filter(|n| n.version.is_none()).collect() }).collect();
        let mut inner = Vec::new();
        nested.iter().flatten().for_each(|n| inner_documents(n, &mut inner));
        inner.retain(|i| !by_path.iter().any(|(p, _, mv)| same_document(p, &i.path) && *mv == i.from));
        for ((path, keys, mv), nested) in by_path.into_iter().zip(&nested) {
            out.extend(linked_doc(path, keys, mv, !nested.is_empty(), None));
        }
        out.extend(inner.into_iter().filter_map(|i| linked_doc(i.path.clone(), Vec::new(), i.from, i.newer.version.is_none(), Some(i.instances))));
        out
    }

    /// Instance menu › Change to version… and the toolbar's Update all
    /// references: Onshape's Reference manager dialog.
    /// `scope`: Change to version… on these instances (live 604–607: Update
    /// all then changes only them).
    pub(super) fn open_reference_manager(&mut self, scope: Option<Vec<InstanceId>>, cx: &mut Context<Self>) {
        let docs = self.referenced_docs(scope.as_deref(), cx);
        // Change to version… on this document's own parts opens on Selective update (live asm-menu-change-to-version);
        // with a newer version of a linked document, on Update to latest (live 604–607).
        let tab = u8::from(scope.is_some() && docs.iter().all(|d| !d.newer));
        self.ui.ref_manager = Some(RefManager { scope, tab, docs, checked: HashSet::new(), chosen: HashMap::new(), picking: None, focus: None, updating: false });
        cx.notify();
    }

    /// Opens it when an instance's document has a newer version. False otherwise.
    pub fn open_newer_references(&mut self, cx: &mut Context<Self>) -> bool {
        let newer = self.referenced_docs(None, cx).iter().any(|d| d.newer);
        if newer {
            self.open_reference_manager(None, cx);
        }
        newer
    }

    /// Whether another document referenced here has a newer version (the
    /// toolbar's Update all references button is enabled then; live 621).
    pub(super) fn has_newer_references(&self, cx: &App) -> bool {
        let own = &self.doc.read(cx).session.path;
        // This document's own version counts when it is out of date inside (live hm1228-asm-updowndoc).
        self.ext_updates.iter().any(|(k, v)| v.as_ref().is_some_and(|n| n.version.is_none() || crate::derived::ExternalRef::parse(k).is_some_and(|r| !same_document(&r.path, own))))
    }

    /// Move one document's references to the version `to`.
    fn update_reference(&mut self, d: &RefDoc, to: &crate::derived::VersionChoice, scope: Option<&[InstanceId]>, cx: &mut Context<Self>) -> usize {
        let scope: Option<Vec<InstanceId>> = scope.map(|s| s.to_vec());
        if d.keys.is_empty() {
            // Workspace references of this document become version references.
            let path = d.path.clone();
            return self.edit(&format!("Change to version : {}", to.label), cx, |a| noshape_ops::assembly::local_to_version(a, &path, to.microversion, scope.as_deref())).unwrap_or(0);
        }
        let mut n = 0;
        for k in &d.keys {
            let Some(r) = crate::derived::ExternalRef::parse(k) else { continue };
            let new_key = crate::derived::ExternalRef { microversion: to.microversion, ..r }.key();
            n += self.edit(&format!("Update to {}", to.label), cx, |a| noshape_ops::assembly::repoint_external(a, k, &new_key, scope.as_deref())).unwrap_or(0);
            self.ext_updates.remove(k);
        }
        n
    }

    /// Update all / Update selected: no message; the dialog stays open and
    /// lists what is still out of date (live 606–607).
    pub(super) fn apply_reference_manager(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.ui.ref_manager.clone().filter(|m| !m.updating) else { return };
        let make: Vec<(usize, std::path::PathBuf, Vec<String>)> = m
            .docs
            .iter()
            .enumerate()
            .filter(|(i, d)| m.makes(*i) && d.inside.is_none())
            .map(|(i, d)| (i, d.path.clone(), d.keys.iter().filter_map(|k| crate::derived::ExternalRef::parse(k)).map(|r| r.tab).collect()))
            .collect();
        if make.is_empty() {
            return self.finish_reference_update(m, &VersionsMade::new(), cx);
        }
        let (from, own) = {
            let session = &self.doc.read(cx).session;
            (format!("{} · {}", session.name(), session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default()), session.path.clone())
        };
        let doc = make.iter().any(|(_, path, _)| same_document(path, &own)).then(|| self.doc.read(cx).session.doc.clone());
        if let Some(m) = &mut self.ui.ref_manager {
            m.updating = true;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let by = from.clone();
            let made = cx.background_spawn(async move { make.into_iter().map(|(i, path, tabs)| (i, Made::of(&path, &tabs, &by, &own, doc.as_ref()))).collect::<Vec<_>>() }).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                let mut done = VersionsMade::new();
                let mut failed = None;
                for (i, v) in made {
                    let v = v.and_then(|v| match v {
                        Made::Version(v) => Ok(v),
                        Made::Own(moves) => this.make_own_version(&moves, &from, cx),
                    });
                    match v {
                        Ok(v) => _ = done.insert(i, v),
                        Err(e) => failed = Some(format!("{} could not be updated: {e:#}", m.docs[i].name)),
                    }
                }
                this.finish_reference_update(m, &done, cx);
                if let Some(e) = failed {
                    this.message = Some((true, e));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// A new version of this document with its references moved as `moves` says.
    fn make_own_version(&mut self, moves: &noshape_ops::nested_updates::Moves, from: &str, cx: &mut Context<Self>) -> anyhow::Result<crate::derived::VersionChoice> {
        use noshape_ops::nested_updates::{EDIT, version_of};
        self.doc.update(cx, |doc, cx| {
            for t in moves.tabs() {
                doc.edit_tab(t, EDIT, cx, |c| moves.apply(t, c));
            }
            doc.flush_pending(cx);
            let made = version_of(&mut doc.session, from);
            cx.emit(crate::doc_model::DocEvent::HistoryChanged);
            made
        })
    }

    fn finish_reference_update(&mut self, m: RefManager, made: &VersionsMade, cx: &mut Context<Self>) {
        // Closed while the versions were made: the references still move, the dialog stays closed.
        let open = self.ui.ref_manager.is_some();
        let mut updated: Vec<(String, String)> = Vec::new();
        for (i, d) in m.docs.iter().enumerate() {
            if !m.updates(i) || d.inside.is_some() {
                continue;
            }
            let chosen = m.chosen.get(&i).copied();
            let to = match made.get(&i) {
                Some(v) => Some(v.clone()),
                // Its new version couldn't be made.
                None if m.makes(i) => None,
                None => d.choice(chosen.unwrap_or(0)),
            };
            let Some(to) = to else { continue };
            // The instances it moves (named in the toast, live ver-linked-update-all).
            let names: Vec<String> = self.assembly(cx).map(|a| a.instances.iter().filter(|x| m.scope.as_ref().is_none_or(|s| s.contains(&x.id)) && x.source.external_key().is_some_and(|k| d.keys.iter().any(|dk| dk == k))).map(|x| x.name.clone()).collect()).unwrap_or_default();
            if self.update_reference(d, &to, m.scope.as_deref(), cx) > 0 {
                updated.extend(names.into_iter().map(|n| (n, to.label.clone())));
            }
        }
        // Live: "Version of Part 1 <1> updated to V2." after Update all (ver-linked-update-all); Update selected says
        // nothing (ver-linked-selective-update). More than one, those moved in the linked documents counted too:
        // "Versions of 2 instances updated." (hm1227-asm-updnest2).
        if m.tab == 0 && let Some((name, to)) = updated.first() {
            let inside: usize = if made.is_empty() { 0 } else { m.docs.iter().filter_map(|d| d.inside).sum() };
            let text = match updated.len() + inside {
                1 => format!("Version of {name} updated to {to}."),
                n => format!("Versions of {n} instances updated."),
            };
            self.message = Some((false, text));
        }
        let mut docs = self.referenced_docs(m.scope.as_deref(), cx);
        // On Selective update a document brought up to date stays listed, "V2 ⇨ V2", no longer counted (live
        // ver-linked-selective-update); Update to latest drops it (ver-linked-update-all).
        for (i, d) in m.docs.into_iter().enumerate() {
            if m.tab == 1 && m.checked.contains(&i) && d.newer && !docs.iter().any(|x| x.path == d.path) {
                let current = d.pick_label(m.chosen.get(&i).copied().unwrap_or(0));
                docs.push(RefDoc { current, newer: false, make: false, ..d });
            }
        }
        docs.sort_by_key(|d| d.inside.is_some());
        self.ui.ref_manager = open.then(|| RefManager { scope: m.scope, tab: m.tab, docs, checked: HashSet::new(), chosen: HashMap::new(), picking: None, focus: None, updating: false });
        self.check_external_updates(cx);
        self.refresh_scene(true, cx);
        cx.notify();
    }

    /// The 330x433 "Reference manager" dialog docked at the top left.
    pub(super) fn render_reference_manager(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use crate::reference_panel::ReferenceAct;
        let m = self.ui.ref_manager.as_ref()?;
        let panel = m.panel(&self.doc.read(cx).session.path);
        let view = cx.entity();
        Some(panel.render(
            Rc::new(move |act, _, cx| {
                view.update(cx, |this, cx| {
                    let Some(m) = &mut this.ui.ref_manager else { return };
                    if m.updating && !matches!(act, ReferenceAct::Close) {
                        return;
                    }
                    match act {
                        ReferenceAct::Close => this.ui.ref_manager = None,
                        ReferenceAct::Tab(tab) => m.tab = tab,
                        ReferenceAct::Check(i) => {
                            m.focus = Some("checkbox");
                            if !m.checked.remove(&i) {
                                m.checked.insert(i);
                            }
                        }
                        ReferenceAct::Graph(i) => (m.picking, m.focus) = (Some(i), Some("button")),
                        ReferenceAct::Back => (m.picking, m.focus) = (None, None),
                        // A pick ticks the row and goes back to the list (live 296).
                        ReferenceAct::Pick(k) => {
                            if let Some(i) = m.picking.take() {
                                m.chosen.insert(i, if k == 0 { PICK_MAIN } else { k - 1 });
                                m.checked.insert(i);
                            }
                            m.focus = None;
                        }
                        ReferenceAct::Update => this.apply_reference_manager(cx),
                    }
                    cx.notify();
                })
            }),
            cx,
        ))
    }
}

// ---------------------------------------------------------------- Create Part Studio in context

impl AssemblyView {
    /// Toolbar (empty field) / Origin row › Create Part Studio in context…
    /// (prefilled with the Origin): the "Origin of new Part Studio" dialog.
    pub(super) fn open_ps_in_context(&mut self, prefill_origin: bool, cx: &mut Context<Self>) {
        self.ui.ps_in_context = Some(if prefill_origin { behaviors::PsOrigin::Origin } else { behaviors::PsOrigin::Unset });
        cx.notify();
    }

    /// ✓: a new Part Studio whose origin sits at the chosen connector, opened
    /// with the assembly as context graphics.
    pub(super) fn accept_ps_in_context(&mut self, cx: &mut Context<Self>) {
        let origin = match self.ui.ps_in_context.take() {
            // Live: ✓ with nothing picked just closes the dialog.
            None | Some(behaviors::PsOrigin::Unset) => {
                cx.notify();
                return;
            }
            Some(behaviors::PsOrigin::Origin) => None,
            Some(behaviors::PsOrigin::Connector(id)) => Some(id),
        };
        let frame = origin.and_then(|id| self.result.connector_frame(id)).unwrap_or_default();
        let to_studio = noshape_model::assembly::eval::frame_matrix(&frame).inverse();
        let after = self.tab;
        let mut new_tab = None;
        self.doc.update(cx, |doc, cx| {
            doc.edit_document("Create Part Studio in context", cx, |d| {
                let name = d.next_tab_name("Part Studio");
                let id = d.add_tab(&name, TabContent::PartStudio(noshape_model::PartStudio::new()));
                noshape_ops::docedit::place_after(d, id, Some(after));
                new_tab = Some(id);
            })
        });
        let Some(studio) = new_tab else { return };
        let occurrences = self
            .result
            .occurrences
            .iter()
            .filter(|o| !o.hidden && matches!(o.kind, BodyKind::Solid | BodyKind::Surface))
            .map(|o| crate::assembly_context::ContextOccurrence {
                top: o.top(),
                name: self.assembly(cx).and_then(|a| a.instance(o.top())).map(|i| i.name.clone()).unwrap_or_else(|| o.instance_name.clone()),
                mesh: o.mesh.clone(),
                transform: to_studio * o.transform,
                color: o.color,
            })
            .collect();
        let assembly_name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let insert_at = Some(frame_to_placement(&frame));
        let camera = Some(self.camera_in(to_studio, cx));
        let context = self.add_assembly_context(studio, None, None, to_studio, insert_at, cx);
        cx.emit(AssemblyViewEvent::EditInContext(studio, Box::new(crate::assembly_context::AssemblyContext { assembly: self.tab, assembly_name, part: None, occurrences, insert_at, camera, context, other: None })));
        cx.notify();
    }

    /// "Insert and go to assembly" from a Part Studio created in context:
    /// its parts are inserted at the Part Studio's origin connector.
    pub fn insert_from_context(&mut self, studio: TabId, parts: Vec<(BodyId, String)>, sketches: Vec<FeatureId>, at: Placement, cx: &mut Context<Self>) {
        let sketch_names: HashMap<FeatureId, String> = match self.doc.read(cx).session.doc.tab(studio).map(|t| &t.content) {
            Some(noshape_model::TabContent::PartStudio(ps)) => ps.features.iter().map(|f| (f.id, f.name.clone())).collect(),
            _ => HashMap::new(),
        };
        let sketches: Vec<(FeatureId, String)> = sketches.into_iter().map(|f| (f, sketch_names.get(&f).cloned().unwrap_or_else(|| "Sketch".into()))).collect();
        self.edit("Insert and go to assembly", cx, |a| {
            noshape_ops::in_context::insert_from_context(a, studio, &parts, &sketches, at);
        });
        self.refresh_scene(true, cx);
    }

    /// The "Origin of new Part Studio" dialog, 220 px in Classic.
    pub(super) fn render_ps_in_context_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let origin = *self.ui.ps_in_context.as_ref()?;
        let label = origin.chip(|id| self.assembly(cx).and_then(|a| a.connector(id).map(|c| c.name.clone())));
        let forget = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.ps_in_context = Some(behaviors::PsOrigin::Unset);
            cx.notify();
        });
        const NAME: &str = "Select origin/mate connector";
        let field = if noshape_ui::floating() {
            let chip = label.map(|label| {
                let delete = div().id("psic-del").tooltip(crate::ui::tooltip(format!("Delete {label}"))).map(crate::os_ui::query_x).on_click(forget);
                crate::os_ui::query_row("psic-pick", label).child(delete).into_any_element()
            });
            crate::os_ui::query_box("psic-origin", NAME, true, chip.into_iter().collect()).debug_selector(|| "psic-origin".into()).into_any_element()
        } else {
            let chip = label.map(|label| h_flex()
                .h(noshape_ui::md(24.))
                .pl(noshape_ui::spaced(6.))
                .pr(noshape_ui::spaced(5.))
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::ink(noshape_ui::role::text_label()))
                .child(div().flex_1().truncate().child(label.clone()))
                .child(
                    div()
                        .id("psic-del")
                        .px(noshape_ui::spaced(5.))
                        .text_size(noshape_ui::text_step(16.67))
                        .text_color(noshape_ui::role::text_secondary())
                        .cursor_pointer()
                        .tooltip(crate::ui::tooltip(format!("Delete {label}")))
                        .map(|d| noshape_ui::take_out(d, px(0.)))
                        .on_click(forget),
                ));
            v_flex()
                .rounded(px(noshape_ui::t().radius.small))
                .border_1()
                .border_color(noshape_ui::role::accent_fill())
                .bg(noshape_ui::role::accent_soft())
                .child(div().px(noshape_ui::spaced(6.)).pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_label()).child(NAME))
                .children(chip)
                .into_any_element()
        };
        Some(
            v_flex()
                .bg(noshape_ui::role::form_fill())
                .debug_selector(|| "psic".into())
                .map(|d| noshape_ui::narrow_form(d, noshape_ui::feature_room(220.)))
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Origin of new Part Studio"))
                        .child(
                            div()
                                .id("psic-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_ps_in_context(cx))),
                        )
                        .child(
                            div()
                                .id("psic-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.ps_in_context = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div().px(noshape_ui::inset(3.)).py(noshape_ui::spaced(3.)).child(
                        field,
                    ),
                )
                .child(noshape_ui::help_foot(4., true).child(help_dot("Editing in context")))
                .into_any_element(),
        )
    }
}

pub use crate::assembly_context::StaleContexts;

/// An assembly tab's metadata modal (its top row's Properties…, Tab ›
/// Properties…; live 1738): `computed` is the Mass row's computed value,
/// when the assembly is the one shown.
pub fn open_assembly_metadata(doc: Entity<crate::doc_model::DocModel>, tab: noshape_model::document::TabId, computed: Option<String>, window: &mut Window, cx: &mut App) {
    open_assembly_metadata_with(doc, tab, computed, None, window, cx)
}

/// [`open_assembly_metadata`] whose computed mass is still being worked out (from the tab's menu, the assembly not
/// open): Calculate value shows it when `mass` comes.
pub fn open_assembly_metadata_mass_later(doc: Entity<crate::doc_model::DocModel>, tab: noshape_model::document::TabId, mass: Task<Option<String>>, window: &mut Window, cx: &mut App) {
    open_assembly_metadata_with(doc, tab, None, Some(mass), window, cx)
}

fn assembly_spec(name: String, props: &noshape_model::assembly::AssemblyProperties, computed_mass: Option<String>, units: &noshape_units::UnitPrefs) -> MetaSpec {
    MetaSpec {
        category: "Onshape Assembly",
        material: None,
        computed_mass,
        bom_options: Some(BomBehavior::ALL.iter().map(|b| b.label().to_string()).collect()),
        drawing_info: None,
        values: MetaValues {
            name,
            description: props.description.clone().unwrap_or_default(),
            part_number: props.part_number.clone().unwrap_or_default(),
            revision: props.revision.clone().unwrap_or_default(),
            meta: props.meta.clone(),
            mass_override: props.mass_override.map(|m| mass_text(units, m)),
            bom: BomBehavior::ALL.iter().position(|b| *b == props.bom_behavior).unwrap_or(0),
            drawing: None,
        },
    }
}

fn open_assembly_metadata_with(doc: Entity<crate::doc_model::DocModel>, tab: noshape_model::document::TabId, computed: Option<String>, mass_later: Option<Task<Option<String>>>, window: &mut Window, cx: &mut App) {
    let units = doc.read(cx).session.doc.settings.units;
    let (name, props) = {
        let doc = &doc.read(cx).session.doc;
        let Some(t) = doc.tab(tab) else { return };
        let TabContent::Assembly(a) = &t.content else { return };
        (t.name.clone(), a.properties.clone())
    };
    let spec = assembly_spec(name, &props, computed, &units);
    let (own_mass, mass_shown) = (props.mass_override, spec.values.mass_override.clone());
    let release_doc = doc.clone();
    // In a version its own properties, the ones a release sets greyed (live feel/release.json
    // 12_studios_drawing_assembly_properties).
    let in_version = doc.read(cx).session.viewing.is_some();
    let on_save = move |v: crate::properties_dialog::MetaValues, _: &mut Window, cx: &mut App| {
        if in_version {
            let r = doc.update(cx, |d, cx| {
                let Some(TabContent::Assembly(a)) = d.session.doc.tab(tab).map(|t| &t.content) else { return Ok(()) };
                let mut p = (*a.properties).clone();
                p.description = Some(v.description.clone()).filter(|s| !s.is_empty());
                p.meta = v.meta.clone();
                p.bom_behavior = BomBehavior::ALL.get(v.bom).copied().unwrap_or_default();
                let r = noshape_ops::version_props::set_assembly_values(&mut d.session, tab, p);
                cx.notify();
                r
            });
            if let Err(e) = r {
                log::warn!("assembly properties in a version: {e:#}");
            }
            return;
        }
        doc.update(cx, |d, cx| {
            d.edit_document(&format!("Properties : {}", v.name), cx, |document| {
                if let Some(t) = document.tab_mut(tab) {
                    t.name = v.name.clone();
                    if let TabContent::Assembly(a) = &mut t.content {
                        a.properties.description = Some(v.description.clone()).filter(|s| !s.is_empty());
                        a.properties.part_number = Some(v.part_number.clone()).filter(|s| !s.is_empty());
                        a.properties.revision = Some(v.revision.clone()).filter(|s| !s.is_empty());
                        a.properties.meta = v.meta.clone();
                        a.properties.bom_behavior = BomBehavior::ALL.get(v.bom).copied().unwrap_or_default();
                        a.properties.mass_override = mass_typed(&units, &v.mass_override, &mass_shown, own_mass);
                    }
                }
            })
        });
    };
    // The Release icon (Onshape help: any Properties dialog), as the tab's Release….
    let on_release = move |window: &mut Window, cx: &mut App| {
        let items = crate::assembly_hooks::release_tab_items(release_doc.read(cx), tab);
        crate::assembly_hooks::open_release_candidate(release_doc.clone(), items, window, cx)
    };
    let read_only = if in_version { noshape_ops::version_props::ASSEMBLY_LOCKED.to_vec() } else { Vec::new() };
    crate::properties_dialog::open_properties_locked(spec, read_only, mass_later, on_save, on_release, window, cx);
}

#[cfg(test)]
mod tests {
    //! T10 fixture: a document whose assembly references another
    //! document's Part Studio at V1 while that document has a V2. With
    //! `NOSHAPE_T10_DIR` set, the two documents are written there (for the
    //! app check: open "T10 source" once so it gets its thumbnail, then
    //! "T10 assembly": the toolbar's Update all references is enabled and
    //! the row shows the newer-version badge).
    use std::prelude::v1::test;

    #[test]
    fn t10_fixture_reports_the_newer_version_of_a_referenced_document() {
        use noshape_model::assembly::{Assembly, Instance, InstanceId, InstanceSource, Placement};
        use noshape_model::document::{Document, TabContent};
        let dir = std::env::var_os("NOSHAPE_T10_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join(format!("noshape-t10-{}", std::process::id())));
        std::fs::create_dir_all(&dir).unwrap();
        let (src_path, asm_path) = (dir.join("T10 source.noshape"), dir.join("T10 assembly.noshape"));
        for p in [&src_path, &asm_path] {
            let _ = std::fs::remove_file(p);
        }
        let mut src = crate::session::Session::create(&src_path, noshape_model::demo::demo_document()).unwrap();
        src.create_version("V1", "").unwrap();
        let v1 = src.head().unwrap();
        let tab = src.doc.tabs[0].id;
        src.doc.tabs[0].name = "Plate".into();
        src.commit_all("Rename tab").unwrap();
        src.create_version("V2", "").unwrap();
        let v2 = src.head().unwrap();

        let key = crate::derived::ExternalRef { path: src_path.clone(), microversion: v1, tab: tab.to_string() }.key();
        let mut doc = Document::new();
        let mut asm = Assembly::default();
        asm.instances.push(Instance::new(InstanceId(1), "Part Studio 1 <1>".into(), InstanceSource::External { key: key.clone(), body: None, config: Default::default() }, Placement::default()));
        let tab = doc.tabs.iter_mut().find(|t| matches!(t.content, TabContent::Assembly(_))).expect("a new document has Assembly 1");
        tab.content = TabContent::Assembly(Box::new(asm));
        drop(crate::session::Session::create(&asm_path, doc).unwrap());

        let r = crate::derived::ExternalRef::parse(&key).unwrap();
        let newer = crate::derived::newer_version(&r).expect("V2 is newer");
        assert_eq!((newer.label.as_str(), newer.microversion), ("V2", v2));
        // Once pinned to V2 there is nothing newer.
        assert!(crate::derived::newer_version(&crate::derived::ExternalRef { microversion: v2, ..r }).is_none());
        if std::env::var_os("NOSHAPE_T10_DIR").is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
