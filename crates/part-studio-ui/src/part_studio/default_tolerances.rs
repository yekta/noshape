//! Model definitions › default tolerances and the Characteristics filters
//! (live qa4 10-20 07:40, part-studio/596–599): the "Isolate active part"
//! button, the "Select default tolerances…" field (its picker applies
//! ISO 2768-c as it opens; the field then becomes a removable chip), the
//! "▾ Default tolerances" section, and the Characteristics header icons
//! (Hide default tolerances, Types ▾, Show derived tolerances, Reset
//! filters).

use super::PartStudioView;
use super::behaviors::{IsolateMode, Isolation};
use super::tolerance_editor::ToleranceEditor;
use crate::select_item::{ActiveRow, LibraryRow, PanelMode, PanelSetup, SelectItemEvent, SelectItemPanel, library_keys, library_results};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::annotations::{self as ann, Characteristic};
use noshape_model::document::TabId;
use noshape_model::params::ReferenceKind;
use noshape_model::tolerance_rules::{AppliedTolerances, studio_reference};

/// The Types ▾ checklist (live 599-click-types).
pub const CHARACTERISTIC_TYPES: [&str; 9] = ["Distance", "Angle", "Radius", "Diameter", "Chamfer", "Fillet", "Hole", "Weld", "GTol"];

/// The picker's one library.
const LIBRARY: &str = "Noshape default tolerances";

/// The tolerances the picker's search finds, each with its type: the more of the typed words a name holds the earlier it
/// comes, and one whose library or type holds them comes last (live2 hm1230-tolpicker2).
fn search_tolerances(typed: &str) -> Vec<(&'static str, &'static str)> {
    let typed = typed.to_lowercase();
    let words: Vec<&str> = typed.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let held = |text: &str| {
        let text = text.to_lowercase();
        words.iter().filter(|w| text.contains(**w)).count()
    };
    let grades = ann::DEFAULT_TOLERANCES.into_iter().map(|name| (name, ann::ISO_2768_1));
    let mut found: Vec<_> = grades.chain([(ann::PRECISION_STANDARD, "")]).filter(|(name, kind)| held(name) + held(LIBRARY) + held(kind) > 0).collect();
    found.sort_by_key(|(name, _)| std::cmp::Reverse(held(name)));
    found
}

/// The panel's view state (not saved with the document).
#[derive(Default)]
pub struct InspectionView {
    /// The "Select default tolerances" picker is open.
    pub picker: bool,
    /// Its tab: 0 Current document, 1 Other documents, 2 Default tolerances.
    pub picker_tab: u8,
    /// The Variable Studios under its first two tabs.
    pub studios: Option<(Entity<SelectItemPanel>, Subscription)>,
    /// Other documents took this document's studio off: the picker opens there again.
    pub cleared: bool,
    /// The version's name of another document's applied studio, by its reference (none while it is read).
    pub studio_version: Option<(String, Option<String>)>,
    /// "Edit default tolerances", open on a studio's rules.
    pub editor: Option<ToleranceEditor>,
    /// Its search, whether the list of what it finds was closed, and that list's active row.
    pub search: Option<(Entity<InputState>, Subscription)>,
    pub search_closed: bool,
    pub hit: ActiveRow,
    /// "Hide default tolerances" pressed.
    pub hide_default: bool,
    /// "Show derived tolerances" released (pressed by default).
    pub derived_off: bool,
    /// Ticked Types (none ticked: every type shows).
    pub types: Vec<&'static str>,
    pub types_open: bool,
    /// Characteristics: the hovered cell (row, column) and its feature, the
    /// clicked cell.
    pub hover_cell: Option<(usize, usize)>,
    pub hover_feature: Option<noshape_model::reference::FeatureId>,
    pub focus_cell: Option<(usize, usize)>,
    /// The Types button's bounds (the list drops from its bottom-left).
    pub types_at: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
}

impl InspectionView {
    /// A filter differs from the defaults (Reset filters turns active).
    pub fn filtered(&self) -> bool {
        self.hide_default || self.derived_off || !self.types.is_empty()
    }

    pub fn shows(&self, c: &Characteristic) -> bool {
        // Live (psb 10-21 d): a "Fillet radius" row matches both the Fillet
        // and the Radius type.
        let kinds: &[&str] = match c.kind {
            "Fillet radius" => &["Fillet", "Radius"],
            "Chamfer distance" => &["Chamfer", "Distance"],
            "Chamfer angle" => &["Chamfer", "Angle"],
            _ => std::slice::from_ref(&c.kind),
        };
        (self.types.is_empty() || kinds.iter().any(|k| self.types.contains(k))) && !(self.hide_default && c.is_default())
    }
}

/// A 26 px icon button of the panel; `pressed` is Onshape's light-blue
/// pressed look.
fn icon_button(id: &'static str, icon: &'static str, pressed: bool, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .size(noshape_ui::md(26.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(noshape_ui::t().radius.control))
        .cursor_pointer()
        .when(pressed, |d| d.bg(noshape_ui::role::part_studio_tolerance_on()).border_1().border_color(noshape_ui::role::part_studio_tolerance_on_line()))
        .when(!pressed, |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
        .map(|d| noshape_ui::page_toggle(d, pressed))
        .child(crate::assets::icon(icon, 20., cx))
}

impl PartStudioView {
    fn applied_default_tolerances(&self, cx: &App) -> Option<String> {
        self.studio(cx).and_then(|s| s.default_tolerances.clone())
    }

    fn set_default_tolerances(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        if self.applied_default_tolerances(cx) == name {
            return;
        }
        self.ui.insp.cleared = false;
        let desc = if name.is_some() { "Select default tolerances" } else { "Remove default tolerances" };
        self.edit_config(desc, cx, |ps| ps.default_tolerances = name);
        cx.notify();
    }

    /// What the Default sizes go by: a grade or a Variable Studio's rules.
    pub(super) fn applied_tolerances(&self, cx: &App) -> Option<AppliedTolerances> {
        AppliedTolerances::of(&self.doc.read(cx).session.doc, self.applied_default_tolerances(cx).as_deref())
    }

    /// This document's Variable Studio the tolerances come from (also one that is gone).
    pub(super) fn own_tolerance_studio(&self, cx: &App) -> Option<TabId> {
        match studio_reference(&self.applied_default_tolerances(cx)?)? {
            (tab, None) => Some(tab),
            _ => None,
        }
    }

    /// The applied Variable Studio's row, empty without one.
    fn applied_studio(&self, cx: &App) -> String {
        self.applied_default_tolerances(cx).filter(|key| studio_reference(key).is_some()).unwrap_or_default()
    }

    /// The version another document's applied Variable Studio is taken from ("V1").
    fn applied_studio_version(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let key = self.applied_studio(cx);
        let source = noshape_ops::derived::ExternalRef::parse(&key)?;
        if let Some((_, version)) = self.ui.insp.studio_version.as_ref().filter(|(of, _)| *of == key) {
            return version.clone();
        }
        self.ui.insp.studio_version = Some((key.clone(), None));
        let read = cx.background_spawn(async move { noshape_ops::workspace_update::version_label(&source) });
        cx.spawn(async move |this, cx| {
            let version = read.await;
            this.update(cx, |this, cx| {
                if let Some((_, shown)) = this.ui.insp.studio_version.as_mut().filter(|(of, _)| *of == key) {
                    *shown = version;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        None
    }

    /// Row 1 after "Model Part 1 ▾": Isolate active part (tooltip "Show
    /// entire Part Studio" while isolated) and the default tolerances field
    /// or chip (live 598, 599-click-copy).
    pub(super) fn render_insp_model_tools(&mut self, part: Option<noshape_model::reference::BodyId>, cx: &mut Context<Self>) -> impl IntoElement {
        let isolated = self.ui.isolate.is_some();
        let isolate = icon_button("insp-isolate", "isolate", isolated, cx)
            .tooltip(crate::ui::tooltip(if isolated { "Show entire Part Studio" } else { "Isolate active part" }))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if !this.exit_isolate(window, cx)
                    && let Some(b) = part.clone()
                {
                    this.ui.isolate = Some(Isolation { mode: IsolateMode::Isolate, bodies: vec![b], opacity: crate::isolate_ui::remembered_knob(false, cx), show_internal: false, select_transparent: false, expand: 0 });
                    let d = this.display.clone();
                    this.apply_display(d, window, cx);
                }
            }));
        let version = self.applied_studio_version(cx);
        let field = match self.applied_tolerances(cx) {
            Some(applied) => h_flex()
                .id("insp-default-tol")
                .group("dtol-chip")
                .h(noshape_ui::md(26.))
                .pl(noshape_ui::spaced(4.))
                .gap(noshape_ui::between(4.))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .rounded(px(noshape_ui::t().radius.small))
                .map(noshape_ui::choice_box)
                .text_size(noshape_ui::text_step(13.33))
                .text_color(if applied.is_empty() { noshape_ui::role::text_invalid() } else { noshape_ui::role::text_primary() })
                .child(crate::assets::icon("insp-default-tol", noshape_ui::field_sign(18.), cx))
                .child(match &applied {
                    AppliedTolerances::Studio { name, .. } => h_flex()
                        .debug_selector(|| "insp-default-tol-name".into())
                        .w(noshape_ui::length::label_md())
                        .gap(noshape_ui::between(4.))
                        .child(div().min_w_0().truncate().child(crate::ui::user_text(name.clone())))
                        .children(version.map(|v| div().debug_selector(|| "insp-default-tol-version".into()).min_w_0().truncate().child(crate::ui::user_text(v)))),
                    other => div().debug_selector(|| "insp-default-tol-name".into()).w(noshape_ui::length::label_md()).truncate().child(other.name().to_string()),
                })
                .child(
                    div()
                        .id("insp-default-tol-remove")
                        .w(noshape_ui::text_width(22.))
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(noshape_ui::role::text_secondary())
                        // Live: the × shows on hover only.
                        .invisible()
                        .group_hover("dtol-chip", |d| d.visible())
                        .map(|d| noshape_ui::take_out(d, px(0.)))
                        .tooltip(crate::ui::tooltip("Remove"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.set_default_tolerances(None, cx);
                        })),
                ),
            None => h_flex()
                .id("insp-default-tol")
                .w(noshape_ui::text_width(199.))
                .h(noshape_ui::md(26.))
                .pl(noshape_ui::spaced(4.))
                .gap(noshape_ui::between(4.))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .rounded(px(noshape_ui::t().radius.small))
                .cursor_pointer()
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::role::text_hint())
                .hover(|d| d.border_color(noshape_ui::hover_line(noshape_ui::role::border_field(), noshape_ui::role::accent_fill())))
                .map(noshape_ui::pane_button)
                .child(crate::assets::icon("insp-default-tol", noshape_ui::field_sign(18.), cx))
                .child("Select default tolerances…"),
        }
        .map(|d| crate::ui_script::mark(d, || "button:Select default tolerances".into()))
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            if this.ui.insp.picker {
                this.close_default_tolerances_picker(cx);
            } else {
                this.open_default_tolerances_picker(window, cx);
            }
        }));
        h_flex().joined().gap(noshape_ui::between(10.)).child(isolate).child(field)
    }

    /// Live 599: opening the picker already applies ISO 2768-c; with a Variable Studio applied it opens on that one's tab.
    pub(super) fn open_default_tolerances_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        let typed = cx.subscribe_in(&search, window, |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => {
                if let Some((name, _)) = this.found_tolerances(cx).get(this.ui.insp.hit.at()) {
                    this.take_found_tolerance(name, window, cx);
                }
            }
            InputEvent::Change => {
                this.ui.insp.search_closed = false;
                this.ui.insp.hit.go(0);
                cx.notify();
            }
            _ => {}
        });
        self.ui.insp.search = Some((search, typed));
        self.ui.insp.search_closed = false;
        self.ui.insp.hit.go(0);
        self.ui.insp.picker = true;
        self.ui.insp.editor = None;
        let applied = self.applied_default_tolerances(cx);
        self.ui.insp.picker_tab = match applied.as_deref().map(studio_reference) {
            None if self.ui.insp.cleared => 1,
            Some(Some((_, external))) => u8::from(external.is_some()),
            _ => 2,
        };
        self.ui.insp.studios = Some(self.tolerance_studios(window, cx));
        if applied.is_none() && self.ui.insp.picker_tab == 2 {
            self.set_default_tolerances(Some(ann::DEFAULT_TOLERANCE_CLASS.into()), cx);
        }
        cx.notify();
    }

    fn tolerance_studios(&mut self, window: &mut Window, cx: &mut Context<Self>) -> (Entity<SelectItemPanel>, Subscription) {
        let (doc, value) = (self.doc.read(cx), self.applied_studio(cx));
        let setup = PanelSetup {
            mode: PanelMode::Reference(ReferenceKind::VariableStudio),
            sources: crate::fs_reference::sources(&doc.session.doc, &self.tab.to_string(), |_| Vec::new()),
            doc_name: doc.name(),
            doc_path: Some(doc.session.path.clone()),
            except: self.tab.to_string(),
            gpu: Some(self.gpu.clone()),
            value: value.clone(),
            libraries: false,
            frame_profiles: false,
            bare: true,
        };
        let other = self.ui.insp.picker_tab == 1;
        let panel = cx.new(|cx| {
            let mut panel = SelectItemPanel::new(setup, window, cx);
            panel.show_tab(other, value, cx);
            panel
        });
        let sub = cx.subscribe_in(&panel, window, |this: &mut Self, _, ev: &SelectItemEvent, window, cx| match ev {
            SelectItemEvent::Picked(studio) if !studio.is_empty() => {
                this.set_default_tolerances(Some(studio.clone()), cx);
                this.close_default_tolerances_picker(cx);
            }
            SelectItemEvent::Close => this.close_default_tolerances_picker(cx),
            SelectItemEvent::CreateVersion(None) => crate::part_studio_hooks::create_version(this.doc.clone(), window, cx),
            SelectItemEvent::CreateVersion(Some(path)) => this.open_linked_document(path.clone(), cx),
            _ => {}
        });
        (panel, sub)
    }

    /// A click on one of the picker's tabs (live: Other documents takes this document's studio off, Default tolerances
    /// puts the default grade in a studio's place).
    fn show_tolerances_tab(&mut self, tab: u8, cx: &mut Context<Self>) {
        self.ui.insp.picker_tab = tab;
        if tab == 1 && self.own_tolerance_studio(cx).is_some() {
            self.set_default_tolerances(None, cx);
            self.ui.insp.cleared = true;
        }
        if tab == 2 && (self.applied_default_tolerances(cx).is_none() || !self.applied_studio(cx).is_empty()) {
            self.set_default_tolerances(Some(ann::DEFAULT_TOLERANCE_CLASS.into()), cx);
        }
        let value = self.applied_studio(cx);
        if let Some((panel, _)) = self.ui.insp.studios.as_ref().filter(|_| tab < 2) {
            panel.update(cx, |p, cx| p.show_tab(tab == 1, value, cx));
        }
        cx.notify();
    }

    /// The Variable Studios' list, on its tabs.
    fn render_tolerance_studios(&self) -> Option<AnyElement> {
        let (panel, _) = self.ui.insp.studios.as_ref().filter(|_| self.ui.insp.picker_tab < 2)?;
        Some(div().flex_1().min_h_0().child(panel.clone()).into_any_element())
    }

    pub(super) fn close_default_tolerances_picker(&mut self, cx: &mut Context<Self>) {
        self.ui.insp.picker = false;
        self.ui.insp.studios = None;
        cx.notify();
    }

    /// The Characteristics header icons (live 598–599): Hide / Show default
    /// tolerances, Types ▾, Show derived tolerances (pressed by default) |
    /// Reset filters (greyed until a filter changes).
    pub(super) fn render_characteristics_tools(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let v = &self.ui.insp;
        let hide = v.hide_default;
        let filtered = v.filtered();
        let types_open = v.types_open;
        let ticked = v.types.clone();
        let probe = v.types_at.clone();
        let at = v.types_at.get();
        let default_tol = icon_button("insp-hide-default", "insp-default-tol", hide, cx)
            .tooltip(crate::ui::tooltip(if hide { "Show default tolerances" } else { "Hide default tolerances" }))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.ui.insp.hide_default = !this.ui.insp.hide_default;
                cx.notify();
            }));
        let types = div()
            .id("insp-types").debug_selector(|| "insp-types".into())
            .relative()
            .h(noshape_ui::md(26.))
            .px(noshape_ui::spaced(6.))
            .flex()
            .items_center()
            .joined()
            .gap(noshape_ui::between(4.))
            .rounded(px(noshape_ui::t().radius.control))
            .border_1()
            .border_color(if types_open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_swatch() })
            // Live 10-21 c: a ticked type turns the button blue with a count
            // badge.
            .bg(if ticked.is_empty() { noshape_ui::role::surface_panel() } else { noshape_ui::role::part_studio_tolerance_on() })
            .map(|d| noshape_ui::pane_push(d, ticked.is_empty() && !types_open))
            .cursor_pointer()
            .text_size(noshape_ui::text_step(12.))
            .text_color(noshape_ui::role::text_primary())
            .child("Types")
            .when(!ticked.is_empty(), |d| {
                d.child(div().min_w(noshape_ui::text_width(16.)).h(noshape_ui::text_line(16.)).px(noshape_ui::spaced(4.)).rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent())).text_size(noshape_ui::text_step(11.)).flex().items_center().justify_center().child(ticked.len().to_string()))
            })
            .child(crate::ui::menu_arrow("ui-caret-down", 6., noshape_ui::role::text_secondary()))
            .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .when(!types_open, |d| d.tooltip(crate::ui::tooltip("Select dimension and annotation types to show")))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.ui.insp.types_open = !this.ui.insp.types_open;
                cx.notify();
            }))
            .when(types_open, |d| {
                d.child(
                    deferred(anchored().position(point(at.origin.x, at.bottom() + noshape_ui::menu_gap(2.))).child(
                        v_flex()
                            .id("insp-types-list").debug_selector(|| "insp-types-list".into())
                            .occlude()
                            .w(noshape_ui::text_width(138.))
                            .py(noshape_ui::spaced(2.))
                            .bg(noshape_ui::role::surface_panel())
                            .border_1()
                            .border_color(noshape_ui::role::menu_edge())
                            .shadow(noshape_ui::menu_shadow())
                            .map(noshape_ui::page_menu)
                            .children(CHARACTERISTIC_TYPES.iter().map(|t| {
                                let t: &'static str = t;
                                div().px(noshape_ui::menu_side()).child(crate::os_ui::checkbox(SharedString::from(format!("insp-type-{t}")), t, ticked.contains(&t)).h(noshape_ui::md(32.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    let list = &mut this.ui.insp.types;
                                    if let Some(i) = list.iter().position(|x| *x == t) {
                                        list.remove(i);
                                    } else {
                                        list.push(t);
                                    }
                                    cx.notify();
                                })))
                            }))
                            .on_mouse_down_out(noshape_ui::press_elsewhere(&self.ui.insp.types_at, cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                this.ui.insp.types_open = false;
                                cx.notify();
                            }))),
                    ))
                    .with_priority(3),
                )
            });
        let derived_on = !self.ui.insp.derived_off;
        // Live: pressed "Hide derived tolerances", released "Show derived tolerances".
        let derived = icon_button("insp-derived", "insp-derived", derived_on, cx).tooltip(crate::ui::tooltip(if derived_on { "Hide derived tolerances" } else { "Show derived tolerances" })).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.ui.insp.derived_off = !this.ui.insp.derived_off;
            cx.notify();
        }));
        let reset = div()
            .id("insp-reset-filters")
            .size(noshape_ui::md(26.))
            .when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().radius.control)))
            .flex()
            .items_center()
            .justify_center()
            .when(!filtered, |d| d.opacity(noshape_ui::faded(0.4)))
            .when(filtered, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::role::row_hover())))
            .child(crate::assets::icon("reset-default", 20., cx))
            .tooltip(crate::ui::tooltip("Reset filters"))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                let v = &mut this.ui.insp;
                v.hide_default = false;
                v.derived_off = false;
                v.types.clear();
                cx.notify();
            }));
        h_flex().joined().ml(noshape_ui::spaced(16.)).gap(noshape_ui::between(8.)).child(default_tol).child(types).child(derived).child(div().w(noshape_ui::hairline()).h(noshape_ui::xs(20.)).bg(noshape_ui::rule(noshape_ui::role::border_field()))).child(reset)
    }

    /// "▾ Default tolerances" (live 599): each group's title and sizes
    /// right-aligned to the panel's middle, the values left-aligned after
    /// it, groups split by a rule.
    pub(super) fn render_default_tolerances_section(&self, cx: &App) -> Option<AnyElement> {
        let applied = self.applied_tolerances(cx)?;
        if applied.is_empty() {
            let line = div().debug_selector(|| "dtol-none".into()).mt(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(14.));
            if let AppliedTolerances::Missing = applied {
                let line = line.text_color(noshape_ui::role::text_invalid()).child("The Variable Studio with these tolerances was deleted");
                return Some(noshape_ui::pane_error(line).into_any_element());
            }
            let line = line.ml(noshape_ui::text_inset()).text_color(noshape_ui::role::text_secondary()).child("This Variable Studio has no default tolerances yet");
            return Some(line.into_any_element());
        }
        Some(Self::tolerance_groups(applied.groups(&self.doc.read(cx).session.doc.settings.units)))
    }

    fn tolerance_groups(groups: Vec<ann::ToleranceGroup>) -> AnyElement {
        let row = |l: AnyElement, r: String, bold: bool| {
            h_flex()
                .h(noshape_ui::xs(21.))
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_primary())
                .child(div().flex_1().flex().justify_end().pr(noshape_ui::spaced(10.)).when(bold, |d| d.font_weight(noshape_ui::semibold())).child(l))
                .child(div().flex_1().pl(noshape_ui::spaced(10.)).child(r))
        };
        let n = groups.len();
        v_flex()
                .children(groups.into_iter().enumerate().map(|(i, g)| {
                    v_flex()
                        .pt(noshape_ui::spaced(22.))
                        .pb(noshape_ui::spaced(20.))
                        .when(i + 1 < n, |d| d.border_b_1().border_color(noshape_ui::rule(noshape_ui::role::text_primary())))
                        .child(match g.title {
                            std::borrow::Cow::Borrowed(own) => row(own.into_any_element(), String::new(), true),
                            std::borrow::Cow::Owned(name) => row(crate::ui::user_text(name).into_any_element(), String::new(), true),
                        })
                        .children(g.rows.into_iter().map(|(l, r)| row(l.into_any_element(), r, false)))
                }))
                .into_any_element()
    }

    /// "Select default tolerances ✕" (live 599-click-defaultTol): 300 px,
    /// docked at the viewport's right edge, tabs Current document | Other
    /// documents | Default tolerances, search, Library / Type / Default
    /// tolerances selects, the preview, [Select].
    pub(super) fn render_default_tolerances_picker(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.ui.insp.picker {
            return None;
        }
        if noshape_ui::floating() {
            return Some(self.tolerances_card(cx));
        }
        let tab = self.ui.insp.picker_tab;
        let applied = self.applied_default_tolerances(cx).unwrap_or_default();
        let precision = applied == ann::PRECISION_STANDARD;
        let tab_button = |i: u8, l1: &'static str, l2: &'static str, cx: &mut Context<Self>| {
            v_flex()
                .id(SharedString::from(format!("dtol-tab-{i}")))
                .debug_selector(move || format!("dtol-tab-{i}"))
                .flex_1()
                .h(noshape_ui::text_line(46.))
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(noshape_ui::text_step(12.))
                .line_height(noshape_ui::text_line(22.))
                .text_color(if tab == i { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                .when(tab == i, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill()))
                .map(|d| noshape_ui::pane_tab(d, tab == i))
                .child(l1)
                .child(l2)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.show_tolerances_tab(i, cx)))
        };
        let select = |id: &'static str, label: &'static str, value: String, options: Vec<&'static str>, cx: &mut Context<Self>| {
            let v = cx.entity();
            let bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>> = Default::default();
            let probe = bounds.clone();
            h_flex()
                .h(noshape_ui::md(32.))
                .px(px(noshape_ui::side_room(10.)))
                .joined()
                .gap(noshape_ui::between(8.))
                .text_size(noshape_ui::text_step(11.))
                .text_color(noshape_ui::role::text_primary())
                .child(label)
                .child(
                    h_flex()
                        .id(id)
                        .debug_selector(|| id.into())
                        .flex_1()
                        .h(noshape_ui::md(24.))
                        .justify_between()
                        .border_b_1()
                        .border_color(noshape_ui::role::border_field())
                        .map(noshape_ui::input_box)
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(13.33))
                        .relative()
                        .child(canvas(move |b, _, _| probe.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
                        .child(value.clone())
                        .child(crate::ui::menu_arrow("ui-caret-down", 7., noshape_ui::role::text_secondary()))
                        .on_click(move |_: &ClickEvent, window, cx| {
                            let (v, b) = (v.clone(), bounds.get());
                            let options = options.clone();
                            let value = value.clone();
                            let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                                for o in options {
                                    let v = v.clone();
                                    m = m.item(crate::os_menu::OsMenuItem::new(o).checked(o == value).on_click(move |_, _, cx| {
                                        v.update(cx, |this, cx| this.pick_default_tolerances(o, cx));
                                    }));
                                }
                                m.native_select(f32::from(b.size.width))
                            });
                            crate::os_menu::open_under(b, 1., false, menu, window, cx);
                        }),
                )
        };
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.close_default_tolerances_picker(cx));
        let mut body = v_flex().flex_1().min_h_0().relative().children(self.tolerances_search(cx).map(|field| div().mx(px(noshape_ui::side_room(6.))).mt(noshape_ui::spaced(8.)).child(field)));
        if tab == 2 {
            body = body
                .child(div().h(noshape_ui::spaced(8.)))
                .child(select("dtol-library", "Library", LIBRARY.into(), vec![LIBRARY], cx))
                .when(!precision, |d| {
                    d.child(select("dtol-type", "Type", ann::ISO_2768_1.into(), ann::TOLERANCE_TYPES.to_vec(), cx))
                        .child(select("dtol-class", "Default tolerances", applied.clone(), ann::DEFAULT_TOLERANCES.to_vec(), cx))
                })
                // Live: with the Precision type, a stacked "Default
                // tolerances" label over a select of the two types.
                .when(precision, |d| {
                    d.child(div().px(noshape_ui::spaced(10.)).pt(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_primary()).child("Default tolerances"))
                        .child(select("dtol-type", "", ann::PRECISION_STANDARD.into(), ann::TOLERANCE_TYPES.to_vec(), cx))
                })
                .child(h_flex().mt(noshape_ui::spaced(16.)).justify_center().child(crate::assets::icon("insp-default-tol", 140., cx)))
                .children(self.render_found_tolerances(6., cx));
        }
        body = body.children(self.render_tolerance_studios());
        Some(
            v_flex()
                .id("dtol-picker")
                .occlude()
                .absolute()
                .top(noshape_ui::spaced(4.))
                .right(noshape_ui::spaced(8.))
                .w(noshape_ui::length::pane())
                .h(noshape_ui::text_line(560.))
                .bg(noshape_ui::role::surface_panel())
                .shadow(noshape_ui::menu_shadow())
                .map(noshape_ui::page_dialog)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    h_flex()
                        .h(noshape_ui::md(30.))
                        .pl(noshape_ui::spaced(6.))
                        .map(|d| noshape_ui::line_over_fields(d, noshape_ui::role::border_subtle()))
                        .map(noshape_ui::list_header)
                        .child(noshape_ui::header_name(div(), 0., 13.33, noshape_ui::semibold()).child("Select default tolerances"))
                        .child(div().id("dtol-close").w(noshape_ui::length::slot_lg()).h_full().flex().items_center().justify_center().map(noshape_ui::page_cancel_box).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary()))).on_click(close)),
                )
                .child(h_flex().px(noshape_ui::spaced(4.)).map(|d| noshape_ui::tabs_at(d, noshape_ui::side_room(4.))).child(tab_button(0, "Current", "document", cx)).child(tab_button(1, "Other", "documents", cx)).child(tab_button(2, "Default", "tolerances", cx)))
                .child(body)
                .when(tab == 2, |d| {
                    d.child(h_flex().h(noshape_ui::xl(48.)).justify_center().child(crate::os_ui::secondary_button("dtol-select", "Select", cx).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_default_tolerances_picker(cx)))))
                })
                .into_any_element(),
        )
    }

    fn tolerances_search(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (search, _) = self.ui.insp.search.as_ref().filter(|_| self.ui.insp.picker_tab == 2)?;
        let frame = div().h(noshape_ui::item_height(30.)).flex().flex_col().justify_center().border_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box);
        let input = crate::os_ui::cleared(crate::ui::input_with_placeholder(search, "Search by name, folder, or configuration", cx)).appearance(false).text_size(noshape_ui::text_step(11.)).px(noshape_ui::spaced(6.));
        let field = crate::os_ui::search_field_cleared(search, gpui_kit::base::input::input_frame(frame.child(input)), cx);
        let count = self.found_tolerances(cx).len();
        let close = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| this.leave_tolerance_search(window, cx);
        Some(library_keys(div(), count, |this: &mut Self| &mut this.ui.insp.hit, close, cx).child(field).into_any_element())
    }

    /// What the search's open list holds.
    fn found_tolerances(&self, cx: &App) -> Vec<(&'static str, &'static str)> {
        let v = &self.ui.insp;
        match &v.search {
            Some((search, _)) if !v.search_closed && v.picker_tab == 2 => search_tolerances(&search.read(cx).value()),
            _ => Vec::new(),
        }
    }

    /// The search's list, over the fields below it, `side` from the card's sides.
    fn render_found_tolerances(&self, side: f32, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let (search, _) = self.ui.insp.search.as_ref()?;
        let typed = search.read(cx).value().to_string();
        let found = self.found_tolerances(cx);
        let rows = found.iter().map(|(name, kind)| LibraryRow { name: (*name).into(), root: LIBRARY.into(), crumbs: (*kind).into(), thumb: None, icon: None }).collect();
        let list = library_results("dtol-results", &typed, rows, (&self.ui.insp.hit, 38., 280.), cx, move |this: &mut Self, i, window, cx| this.take_found_tolerance(found[i].0, window, cx));
        list.map(|list| list.left(px(side)).right(px(side)))
    }

    /// Closes the search's list; its text stays, the keyboard leaves it.
    fn leave_tolerance_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.insp.search_closed = true;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn take_found_tolerance(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_tolerance_search(window, cx);
        self.pick_default_tolerances(name, cx);
    }

    /// A grade, or a Type: Precision applies at once, ISO 2768-1 its default grade (live: changing a select applies it).
    fn pick_default_tolerances(&mut self, picked: &str, cx: &mut Context<Self>) {
        let standard = match picked {
            ann::ISO_2768_1 => ann::DEFAULT_TOLERANCE_CLASS,
            grade if grade == ann::PRECISION_STANDARD || ann::DEFAULT_TOLERANCES.contains(&grade) => grade,
            _ => return,
        };
        let applied = self.applied_default_tolerances(cx);
        if applied.is_some_and(|a| a == standard || (picked == ann::ISO_2768_1 && ann::DEFAULT_TOLERANCES.contains(&a.as_str()))) {
            return;
        }
        self.set_default_tolerances(Some(standard.into()), cx);
    }

    /// The picker as a card of the new look.
    fn tolerances_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let open = self.ui.insp.picker_tab;
        let applied = self.applied_default_tolerances(cx).unwrap_or_default();
        let precision = applied == ann::PRECISION_STANDARD;
        let side = noshape_ui::side_room(0.);
        let tab = |i: u8, id: &'static str, lines: [&'static str; 2], cx: &mut Context<Self>| {
            let cell = noshape_ui::pane_tab(v_flex().id(id).debug_selector(|| id.into()).cursor_pointer().text_size(noshape_ui::text_step(12.)), open == i);
            noshape_ui::tall_tab(cell).children(lines).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.show_tolerances_tab(i, cx)))
        };
        let tabs = noshape_ui::kind_tabs(h_flex(), 46.)
            .child(tab(0, "dtol-tab-0", ["Current", "document"], cx))
            .child(tab(1, "dtol-tab-1", ["Other", "documents"], cx))
            .child(tab(2, "dtol-tab-2", ["Default", "tolerances"], cx));
        let select = |id: &'static str, label: &'static str, value: &str, options: Vec<&'static str>, cx: &mut Context<Self>| {
            let view = cx.entity();
            let current = options.iter().position(|o| *o == value).unwrap_or(0);
            let field = crate::os_ui::select_field(id, options.iter().map(|o| o.to_string()).collect(), current, move |i, _, cx| {
                view.update(cx, |this, cx| this.pick_default_tolerances(options[i], cx));
            });
            crate::os_ui::config_row(label, field)
        };
        let mut body = v_flex().relative().px(px(side)).pt(noshape_ui::line_room(0.)).gap(px(noshape_ui::row_gap(0.))).children(self.tolerances_search(cx));
        if open == 2 {
            body = body.child(select("dtol-library", "Library", LIBRARY, vec![LIBRARY], cx));
            body = if precision {
                body.child(select("dtol-type", "Default tolerances", ann::PRECISION_STANDARD, ann::TOLERANCE_TYPES.to_vec(), cx))
            } else {
                body.child(select("dtol-type", "Type", ann::ISO_2768_1, ann::TOLERANCE_TYPES.to_vec(), cx))
                    .child(select("dtol-class", "Default tolerances", &applied, ann::DEFAULT_TOLERANCES.to_vec(), cx))
            };
            body = body.child(h_flex().justify_center().child(crate::assets::icon("insp-default-tol", 140., cx))).children(self.render_found_tolerances(side, cx));
        }
        let close = |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| this.close_default_tolerances_picker(cx);
        let content = self.render_tolerance_studios().unwrap_or_else(|| div().id("dtol-body").flex_1().min_h_0().overflow_y_scroll().child(body).into_any_element());
        v_flex()
            .id("dtol-picker")
            .occlude()
            .absolute()
            .map(noshape_ui::beside_pane)
            .w(noshape_ui::length::pane())
            .h(noshape_ui::form_height(500.))
            .max_h_full()
            .map(noshape_ui::form_edge)
            .bg(noshape_ui::form_fill())
            .text_color(noshape_ui::role::text_primary())
            .child(
                noshape_ui::form_header()
                    .child(noshape_ui::form_title(div()).child("Select default tolerances"))
                    .child(div().id("dtol-close").map(|d| noshape_ui::cancel_box(d, false)).cursor_pointer().child(noshape_ui::cancel_sign(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary()))).on_click(cx.listener(close))),
            )
            .child(tabs.flex_none())
            .child(content)
            .when(open == 2, |d| d.child(h_flex().flex_none().p(px(side)).justify_end().child(crate::os_ui::secondary_button("dtol-select", "Select", cx).on_click(cx.listener(close)))))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{ann, search_tolerances};

    #[test]
    fn a_search_lists_the_tolerances_in_lives_order() {
        let names = |typed| search_tolerances(typed).into_iter().map(|(name, _)| name).collect::<Vec<_>>();
        let grades = ann::DEFAULT_TOLERANCES;
        let precision = ann::PRECISION_STANDARD;
        assert_eq!(names("iso"), grades);
        assert_eq!(names("prec"), [precision]);
        assert_eq!(names("2768-m"), ["ISO 2768-m", "ISO 2768-c", "ISO 2768-f", "ISO 2768-v"]);
        assert_eq!(names(" DEFAULT "), [precision, grades[0], grades[1], grades[2], grades[3]], "a name's match before a library's");
        for nothing in ["zzz", "", " - "] {
            assert!(names(nothing).is_empty(), "{nothing:?}");
        }
    }
}
