//! Drawing editor: Onshape's Insert view panel (top left while a base view
//! follows the cursor: Insert button + source, View orientation, View
//! scale, View simplification, Show sketch appearances, Show annotations
//! from model) and the "Select a part or assembly" chooser its Insert
//! button (and the toolbar's Insert view) opens.

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::configuration::ConfigValues;
use noshape_model::document::{TabContent, TabId};
use noshape_model::drawing::sheet::{SCALE_LIST, format_scale};
use noshape_model::drawing::views::{self, SourceKey};
use noshape_model::drawing::*;
use noshape_scene::drawing_tools::view_edit::Reference;

/// How wide the Insert view panel is.
pub(crate) fn insert_view_width() -> f32 {
    noshape_ui::roomy_width(247., 6.) + f32::from(noshape_ui::name_gap())
}

/// Which base views of the reference Replace… switches.
#[derive(Default)]
pub enum ReplaceScope {
    #[default]
    Reference,
    /// A Sheets panel row's: those at its configuration.
    Row(ConfigValues),
    /// The one (sheet, base view) whose own row it was.
    View(usize, ViewId),
}

/// What a base view shows, or the Insert view tool's pick.
#[derive(Clone)]
struct InsertSource {
    tab: TabId,
    part: Option<noshape_model::BodyId>,
    pinned: Option<PinnedVersion>,
    config: ConfigValues,
}

impl InsertSource {
    fn is(&self, o: &Self) -> bool {
        let version = |s: &Self| s.pinned.as_ref().map(|p| p.id.clone());
        self.tab == o.tab && self.part == o.part && version(self) == version(o) && self.config == o.config
    }
}

/// Insert view panel settings (kept between inserts, like Onshape).
pub struct InsertViewState {
    /// View scale (None: the sheet scale).
    pub scale: Option<f64>,
    /// View simplification of new views and its value field (Absolute /
    /// Ratio to studio / Ratio to part).
    pub simplification: Simplification,
    pub simp_value: Option<(Entity<InputState>, Subscription)>,
    pub sketch_appearances: bool,
    pub model_annotations: bool,
    /// "Select a part or assembly" chooser: open, and its tab (0 Part
    /// Studios, 1 Assemblies).
    pub chooser: Option<u8>,
    /// The Insert view tool's empty panel is open without the chooser
    /// (live drawing/122, 170a: [Insert] opens the chooser).
    pub panel: bool,
    /// Insert a sketch of the source (a sketch view).
    pub sketch: Option<noshape_model::FeatureId>,
    /// Insert the chosen sheet metal part's flat pattern.
    pub flat: bool,
    /// The chooser picks a replacement for this reference (Sheets panel ›
    /// reference › Replace...): its views on every sheet switch.
    pub replace: Option<Reference>,
    pub replace_scope: ReplaceScope,
    /// It is a BOM's (BOM › Replace): the views on its sheet switch, whatever
    /// their part, and so the BOM.
    pub replace_table: bool,
    /// View orientation › one of the source's named views and its frame
    /// (replaces the standard orientation while set).
    pub named: Option<noshape_scene::drawing_tools::NamedPick>,
    /// Assemblies: Explode/Position and Display state (None: Show all) of
    /// new views (prefilled from the assembly's last applied ones).
    pub asm_position: AsmPosition,
    pub display_state: Option<String>,
    /// Other documents: the chosen document version (the source's reference
    /// key as the pinned id; [`DrawingEditor::version_doc`] loads it).
    pub pinned: Option<PinnedVersion>,
    /// The configuration a released item was released in, or an assembly's as set in its chooser row.
    pub config: ConfigValues,
}

impl Default for InsertViewState {
    fn default() -> Self {
        Self { scale: None, simplification: Simplification::Auto, simp_value: None, sketch_appearances: false, model_annotations: true, chooser: None, panel: false, sketch: None, flat: false, replace: None, replace_scope: ReplaceScope::Reference, replace_table: false, named: None, asm_position: AsmPosition::Default, display_state: None, pinned: None, config: ConfigValues::default() }
    }
}




pub use noshape_ops::drawing::{asm_position_name, asm_positions, named_view_frame, named_view_section, named_views, parse_simplification, simplification_choices, simplification_text};

type Act = std::rc::Rc<dyn Fn(&mut DrawingEditor, &mut Context<DrawingEditor>)>;





const ORIENTATIONS: [ViewOrientation; 7] = [ViewOrientation::Top, ViewOrientation::Left, ViewOrientation::Right, ViewOrientation::Front, ViewOrientation::Back, ViewOrientation::Bottom, ViewOrientation::Isometric];

impl DrawingEditor {
    /// The Insert view panel's simplification value field (made from render).
    pub fn sync_insert_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let s = self.insert.simplification;
        let mm = self.drawing.units_mm;
        if !matches!(self.tool, Tool::InsertView { .. }) || self.insert.simp_value.is_some() || simplification_text(s, mm).is_empty() {
            return;
        }
        // Live (drw-insert-view-scale-absolute, -ratio-to-part): "Threshold", the number, its unit beside it.
        let number = simplification_text(s, mm).split_once(' ').map(|(n, _)| n.to_string()).unwrap_or_default();
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(number));
        let sub = cx.subscribe(&st, |this: &mut Self, st, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change)
                && let Some(n) = parse_simplification(this.insert.simplification, &st.read(cx).value(), this.drawing.units_mm)
            {
                this.insert.simplification = n;
                this.update_preview(cx);
            }
        });
        self.insert.simp_value = Some((st, sub));
    }

    /// The Insert view tool: its panel with the drawing's source chosen, the view at the pointer (live hm1228-drw-cfgasm4,
    /// hm1227-drw-panelchain); empty until [Insert] picks one on a sheet without views (live drawing/122).
    pub fn open_insert_panel(&mut self, cx: &mut Context<Self>) {
        if self.insert.chooser.is_none() && !matches!(self.tool, Tool::InsertView { .. }) {
            self.leave_panels(cx);
            self.tool = Tool::Select;
            match self.drawing_sources().as_slice() {
                [only] if self.drawing_sheet().real_views().next().is_some() => self.choose_drawing_source(only.clone(), cx),
                _ => self.insert.panel = true,
            }
        }
        cx.notify();
    }

    /// What the drawing's base views show, each once: a pinned one as any other, as its new view isn't pinned (live
    /// hm0101-drw-pinagain).
    fn drawing_sources(&self) -> Vec<InsertSource> {
        let mut all: Vec<InsertSource> = Vec::new();
        for v in self.drawing.sheets.iter().flat_map(|s| s.real_views()) {
            let ViewKind::Base { source, part, config, .. } = &v.kind else { continue };
            let pinned = v.pinned.clone().map(|p| noshape_model::drawing::PinnedVersion { locked: false, ..p });
            let new = InsertSource { tab: *source, part: part.clone(), pinned, config: config.clone() };
            if !all.iter().any(|s| s.is(&new)) {
                all.push(new);
            }
        }
        all
    }

    fn choose_drawing_source(&mut self, s: InsertSource, cx: &mut Context<Self>) {
        self.choose(s.tab, s.part, s.pinned, s.config, cx);
    }

    /// + › Create Drawing…'s chooser: [`Self::open_insert_chooser`], read as a dialog of its own.
    pub fn open_create_chooser(&mut self, cx: &mut Context<Self>) {
        self.open_insert_chooser(cx);
        self.chooser.by_create = true;
    }

    pub fn open_insert_chooser(&mut self, cx: &mut Context<Self>) {
        self.chooser.by_create = false;
        self.drop_replace();
        if self.insert.chooser.is_none() {
            self.fold_studios();
        }
        self.insert.chooser = Some(self.insert.chooser.unwrap_or(0));
        self.ensure_sources(false, cx);
        cx.notify();
    }

    /// Part Studios whose parts the chooser lists (regenerated on demand).
    pub fn chooser_sources(&self, cx: &App) -> Vec<SourceKey> {
        if self.insert.chooser.is_none() {
            return Vec::new();
        }
        // Other documents: the opened document's Part Studios at its version.
        if self.chooser.other {
            let Some(d) = &self.chooser.other_doc else { return Vec::new() };
            return d.tabs.iter().filter(|t| !t.2 && d.key(t.0).is_some()).map(|t| self.chooser_key(t.0)).collect();
        }
        self.doc.read(cx).session.doc.ordered_tabs().into_iter().filter(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| self.chooser_key(t.id)).collect()
    }

    /// Other documents: a Part Studio (or one of its parts) or an assembly
    /// of another document's version (`key`: its `ExternalRef` key, `label`:
    /// "<document> <version>"), in `config`.
    pub fn choose_external(&mut self, key: String, tab: TabId, part: Option<noshape_model::BodyId>, config: ConfigValues, label: String, cx: &mut Context<Self>) {
        self.choose(tab, part, Some(PinnedVersion { locked: false, id: key, name: label }), config, cx);
    }

    pub fn choose_source(&mut self, source: TabId, part: Option<noshape_model::BodyId>, cx: &mut Context<Self>) {
        self.choose(source, part, None, ConfigValues::default(), cx);
    }

    /// The chooser's pick, at the version `pinned`: Replace…'s new source, or the Insert view tool's.
    pub(crate) fn choose(&mut self, source: TabId, part: Option<noshape_model::BodyId>, pinned: Option<PinnedVersion>, config: ConfigValues, cx: &mut Context<Self>) {
        self.insert.chooser = None;
        self.insert.panel = false;
        self.insert.pinned = None;
        self.insert.config = config.clone();
        let new = noshape_scene::drawing_tools::view_edit::NewSource { tab: source, part: part.clone(), pinned: pinned.clone(), config };
        if let Some(old) = self.insert.replace.take() {
            use noshape_scene::drawing_tools::view_edit::{replace_reference, replace_sheet_source};
            match self.insert.replace_table {
                true => self.edit_sheet("Replace", cx, |s| replace_sheet_source(s, &old, &new)),
                // On every sheet (help H:sheets).
                false => {
                    let views = match std::mem::take(&mut self.insert.replace_scope) {
                        ReplaceScope::Reference => old.views(&self.drawing),
                        ReplaceScope::Row(config) => old.views_at(&self.drawing, &config, &self.reference_inputs(old.tab, old.version.as_deref(), cx)),
                        ReplaceScope::View(sheet, view) => vec![(sheet, view)],
                    };
                    self.edit("Replace", cx, |d| replace_reference(d, &views, &new));
                }
            }
            self.ensure_sources(false, cx);
            return;
        }
        let orientation = match &self.tool {
            Tool::InsertView { orientation, source: old, .. } => {
                // Named views and assembly states belong to their source.
                if *old != source {
                    self.insert.named = None;
                    self.insert.asm_position = AsmPosition::Default;
                    self.insert.display_state = None;
                }
                *orientation
            }
            _ => {
                self.insert.named = None;
                self.insert.asm_position = AsmPosition::Default;
                self.insert.display_state = None;
                ViewOrientation::Front
            }
        };
        self.tool = Tool::Select;
        self.insert.sketch = None;
        self.insert.flat = false;
        self.set_tool(Tool::InsertView { source, orientation, part }, cx);
        if std::mem::take(&mut self.insert_scale_was_auto) {
            self.insert.scale = None;
        }
        self.insert_auto_scale = self.insert.scale.is_none();
        self.first_view_scale(cx);
        if pinned.is_some() {
            self.insert.pinned = pinned;
            self.ensure_sources(false, cx);
            self.update_preview(cx);
        }
    }

    /// The first view of an empty sheet: its scale fits the source's Front
    /// view to the sheet (live 1812), fixed once the source is regenerated
    /// (the panel shows it; it stays while the view follows the cursor).
    pub fn first_view_scale(&mut self, cx: &mut Context<Self>) {
        let Tool::InsertView { source, part, .. } = &self.tool else { return };
        if !self.insert_auto_scale {
            return;
        }
        let sheet = self.drawing_sheet();
        if !sheet.views.is_empty() || sheet.scale_shown || self.insert.sketch.is_some() || self.insert.flat {
            self.insert_auto_scale = false;
            return;
        }
        let key = SourceKey { config: self.insert.config.clone(), ..SourceKey::studio(*source) };
        let Some(e) = views::front_extent(&self.sources, &key, part.as_ref()) else { return };
        self.insert.scale = Some(noshape_model::drawing::create::first_view_scale(sheet.size, e));
        self.insert_auto_scale = false;
        self.insert_scale_was_auto = true;
        self.update_preview(cx);
        cx.notify();
    }

    pub fn set_insert_orientation(&mut self, o: ViewOrientation, cx: &mut Context<Self>) {
        if let Tool::InsertView { orientation, .. } = &mut self.tool {
            *orientation = o;
        }
        self.insert.named = None;
        self.update_preview(cx);
        cx.notify();
    }

    /// View orientation › a named view of the source.
    fn set_insert_named(&mut self, name: String, cx: &mut Context<Self>) {
        let Tool::InsertView { source, .. } = &self.tool else { return };
        let doc = &self.doc.read(cx).session.doc;
        self.insert.named = named_view_frame(doc, *source, &name).map(|f| (name.clone(), f, named_view_section(doc, *source, &name)));
        self.update_preview(cx);
        cx.notify();
    }

    /// A source as the panel names it: "<Part Studio> <part>" (or the assembly).
    fn insert_source_label(&self, of: &InsertSource, cx: &App) -> String {
        let key = SourceKey { version: of.pinned.as_ref().map(|p| p.id.clone()), config: of.config.clone(), ..SourceKey::studio(of.tab) };
        // Another document's tab: its name from the regenerated source.
        if of.pinned.is_some() {
            return self.sources.get(&key).map(|s| s.name.clone()).unwrap_or_default();
        }
        let tab_name = self.doc.read(cx).session.doc.tab(of.tab).map(|t| t.name.clone()).unwrap_or_default();
        // The part's name as its properties have it (a renamed part: qa session-1118 "Tray", not "Part 1").
        let part_name = of.part.as_ref().and_then(|b| {
            let s = self.sources.get(&key).or_else(|| self.sources.get(&SourceKey::studio(of.tab)))?;
            s.parts.iter().find(|p| p.body.as_ref() == Some(b)).map(|p| p.name.clone()).or_else(|| s.context.bodies.iter().find(|x| &x.id == b).map(|x| x.name.clone()))
        });
        match part_name {
            Some(p) => format!("{tab_name} {p}"),
            None => tab_name,
        }
    }

    /// The panel's source list: the drawing's own sources and the one picked, a name there twice as "…<1>" the second time
    /// (live hm1228-drw-tworefs).
    fn insert_source_choices(&self, picked: &InsertSource, cx: &App) -> Vec<(String, bool, InsertSource)> {
        let mut all = self.drawing_sources();
        if !all.iter().any(|s| s.is(picked)) {
            all.push(picked.clone());
        }
        let names: Vec<String> = all.iter().map(|s| self.insert_source_label(s, cx)).collect();
        let numbered = |i: usize| match names[..i].iter().filter(|n| **n == names[i]).count() {
            0 => names[i].clone(),
            n => format!("{}<{n}>", names[i]),
        };
        all.iter().enumerate().map(|(i, s)| (numbered(i), s.is(picked), s.clone())).collect()
    }

    #[cfg(test)]
    pub(crate) fn insert_source_names(&self, cx: &App) -> Vec<String> {
        let Tool::InsertView { source, part, .. } = &self.tool else { return Vec::new() };
        self.insert_source_choices(&self.insert_picked(*source, part.clone()), cx).into_iter().map(|c| c.0).collect()
    }

    fn insert_picked(&self, tab: TabId, part: Option<noshape_model::BodyId>) -> InsertSource {
        InsertSource { tab, part, pinned: self.insert.pinned.clone(), config: self.insert.config.clone() }
    }

    /// The Insert view panel while a base view follows the cursor.
    pub fn render_insert_view_panel(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Tool::InsertView { source, orientation, part } = self.tool.clone() else { return None };
        let ed = cx.entity();
        // "(Sheet)" once the sheet has had a view (documents from before the
        // flag have views without it).
        let (sheet_scale, scale_shown) = (self.drawing_sheet().scale, self.drawing_sheet().scale_shown || !self.drawing_sheet().views.is_empty());
        let label = |text: &'static str| div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(105.)).mr(noshape_ui::name_gap()).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).debug_selector(move || format!("dr-name-{text}")).child(text);
        // Items from `user_from` on are user content (parts, named views,
        // positions, display states): never translated.
        let select = |id: &'static str, current: String, items: Vec<(String, bool, Act)>, user_from: usize| {
            let ed = ed.clone();
            let user = items.iter().position(|i| i.1).is_some_and(|i| i >= user_from);
            let shown = current.clone();
            let button = Button::new(id)
                .when(!user, |b| b.label(current.clone()))
                .when(user, |b| b.child(div().min_w_0().whitespace_nowrap().text_ellipsis().child(crate::ui::user_text(current))))
                .ghost()
                .xsmall()
                .w_full()
                .dropdown_caret(true)
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_subtle()))
                .rounded_none()
                .map(noshape_ui::choice_value)
                .map(noshape_ui::line_box)
                .os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut menu, _, _| {
                    for (i, (label, checked, f)) in items.iter().enumerate() {
                        let (e, f) = (ed.clone(), f.clone());
                        let item = crate::os_menu::OsMenuItem::new(label.clone());
                        let item = if i >= user_from { item.user() } else { item };
                        menu = menu.item(item.checked(*checked).on_click(move |_, _, cx| e.update(cx, |this, cx| f(this, cx))));
                    }
                    menu
                });
            crate::ui_script::mark(button, move || format!("dropdown:{shown}")).into_any_element()
        };
        let choices = self.insert_source_choices(&self.insert_picked(source, part.clone()), cx);
        let source_label = choices.iter().find(|c| c.1).map(|c| c.0.clone()).unwrap_or_default();
        let src_items: Vec<(String, bool, Act)> = choices
            .into_iter()
            .map(|(name, on, s)| (name, on, std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| t.choose_drawing_source(s.clone(), cx)) as Act))
            .collect();
        let is_asm = matches!(self.doc.read(cx).session.doc.tab(source).map(|t| &t.content), Some(TabContent::Assembly(_)));
        // The standard orientations, then the source's named views (help H:views).
        let named = self.insert.named.as_ref().map(|n| n.0.clone());
        let mut orient_items: Vec<(String, bool, Act)> = ORIENTATIONS.iter().map(|&o| (format!("{o:?}"), named.is_none() && o == orientation, std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| t.set_insert_orientation(o, cx)) as Act)).collect();
        for nv in named_views(&self.doc.read(cx).session.doc, source) {
            let name = nv.name.clone();
            orient_items.push((nv.name.clone(), named.as_ref() == Some(&nv.name), std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| t.set_insert_named(name.clone(), cx)) as Act));
        }
        let orient_label = named.clone().unwrap_or_else(|| format!("{orientation:?}"));
        let cur_scale = self.insert.scale;
        // Live (spec "drawing Insert view panel for an ASSEMBLY"): once the
        // sheet has a scale (from its first view) the list starts with
        // "<scale> (Sheet)"; a new sheet has none.
        let sheet_item = scale_shown.then(|| {
            (
                format!("{} (Sheet)", format_scale(sheet_scale)),
                cur_scale.is_none(),
                std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                    t.insert.scale = None;
                    t.insert_scale_was_auto = false;
                    t.update_preview(cx);
                    cx.notify();
                }) as Act,
            )
        });
        let scale_items: Vec<(String, bool, Act)> = sheet_item
            .into_iter()
            .chain(SCALE_LIST.iter().map(|&s| {
                let on = if scale_shown { cur_scale == Some(s) } else { cur_scale.unwrap_or(sheet_scale) == s };
                (
                    format_scale(s),
                    on,
                    std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                        // Before the sheet has a scale, its own value means
                        // "follow the sheet"; after, "(Sheet)" does.
                        t.insert.scale = (t.current_sheet().scale_shown || s != t.current_sheet().scale).then_some(s);
                        t.insert_auto_scale = false;
                        t.insert_scale_was_auto = false;
                        t.update_preview(cx);
                        cx.notify();
                    }) as Act,
                )
            }))
            .collect();
        let simp = self.insert.simplification;
        let mm = self.drawing.units_mm;
        let simp_items: Vec<(String, bool, Act)> = simplification_choices(simp)
            .into_iter()
            .map(|c| {
                (
                    c.name().to_string(),
                    std::mem::discriminant(&c) == std::mem::discriminant(&simp),
                    std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                        t.insert.simplification = c;
                        t.insert.simp_value = None;
                        cx.notify();
                    }) as Act,
                )
            })
            .collect();
        let row = |l: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(28.))).px(px(noshape_ui::side_room(6.))).child(label(l)).child(div().flex_1().min_w_0().child(body));
        // Assemblies: Explode/Position and Display state (live drawing/1106).
        let asm_rows: Vec<AnyElement> = match self.doc.read(cx).session.doc.tab(source).map(|t| &t.content) {
            Some(TabContent::Assembly(asm)) => {
                let cur = self.insert.asm_position;
                let mut pos_items: Vec<(String, bool, Act)> = Vec::new();
                for (name, p) in asm_positions(asm) {
                    pos_items.push((name, p == cur, std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                        t.insert.asm_position = p;
                        t.update_preview(cx);
                        cx.notify();
                    }) as Act));
                }
                let cur_d = self.insert.display_state.clone();
                let mut ds_items: Vec<(String, bool, Act)> = vec![("Show all".into(), cur_d.is_none(), std::rc::Rc::new(|t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                    t.insert.display_state = None;
                    t.update_preview(cx);
                    cx.notify();
                }) as Act)];
                for d in &asm.display_states {
                    let n = d.name.clone();
                    ds_items.push((d.name.clone(), cur_d.as_ref() == Some(&d.name), std::rc::Rc::new(move |t: &mut DrawingEditor, cx: &mut Context<DrawingEditor>| {
                        t.insert.display_state = Some(n.clone());
                        t.update_preview(cx);
                        cx.notify();
                    }) as Act));
                }
                let pos_label = asm_position_name(asm, cur);
                vec![
                    row("Explode/Position", select("div-explode", pos_label, pos_items, 1)).into_any_element(),
                    row("Display state", select("div-display", cur_d.unwrap_or_else(|| "Show all".into()), ds_items, 1)).into_any_element(),
                ]
            }
            _ => Vec::new(),
        };
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings": a list's options too, not the scale combo's).
            let mut text = crate::drawing_panels::PanelText::default();
            // (The chosen source is the Insert select's value: live2's recorder reads neither it nor the options.)
            text.texts(["Insert view", "Insert"]).options([source_label.clone()]).text("View orientation");
            text.options(orient_items.iter().map(|i| i.0.clone()));
            if is_asm {
                text.texts(["Explode/Position", "Display state"]);
            }
            text.texts(["View scale", "View simplification"]);
            text.options(simp_items.iter().map(|i| i.0.clone()));
            if let Some((_, unit)) = simplification_text(simp, mm).split_once(' ').filter(|_| self.insert.simp_value.is_some()) {
                text.texts(["Threshold".to_string(), unit.to_string()]);
            }
            text.text("Show sketch appearances");
            if !is_asm && part.is_some() {
                text.text("Show annotations from model");
            }
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Insert view" }), text.0)
        });
        Some(
            v_flex()
                .id("dr-insert-view")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .w(px(insert_view_width()))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::drawing_bar(28., 6.)
                        .child(noshape_ui::drawing_title(div().debug_selector(|| "dr-title".into()).child("Insert view")))
                        .child(Button::new("div-close").ghost().child(crate::drawing_chrome::cancel_x(cx)).w(px(noshape_ui::setting_height(28.))).h(px(noshape_ui::setting_height(28.))).map(noshape_ui::pane_button).p_0().on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.insert.chooser = None;
                            this.cancel(cx);
                        }))),
                )
                .child(
                    h_flex()
                        .h(px(noshape_ui::line_row(30.)))
                        .px(px(noshape_ui::side_room(4.)))
                        .gap(px(noshape_ui::row_gap(3.)))
                        .child(crate::ui_script::mark_first(Button::new("div-insert"), || "button:Insert".into()).label("Insert").icon(gpui_kit::component::Icon::empty().path(crate::assets::icon_path("insert"))).map(noshape_ui::outlined).small().map(noshape_ui::line_height).w(noshape_ui::text_width(104.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_insert_chooser(cx))))
                        .child(div().flex_1().min_w_0().child(select("div-source", source_label, src_items, 0))),
                )
                .child(row("View orientation", select("div-orient", orient_label, orient_items, ORIENTATIONS.len())))
                .children(asm_rows)
                .child(row("View scale", select("div-scale", match cur_scale { None if scale_shown => format!("{} (Sheet)", format_scale(sheet_scale)), c => format_scale(c.unwrap_or(sheet_scale)) }, scale_items, usize::MAX)))
                .child(row("View simplification", select("div-simp", simp.name().to_string(), simp_items, usize::MAX)))
                .children(self.insert.simp_value.as_ref().filter(|_| !simplification_text(simp, true).is_empty()).map(|(st, _)| {
                    let unit = simplification_text(simp, mm).split_once(' ').map(|(_, u)| u.to_string()).unwrap_or_default();
                    row("Threshold", h_flex().id("div-simp-threshold").gap(noshape_ui::between(4.)).tooltip(crate::ui::tooltip("Simplification threshold: Features below this value will be simplified")).child(div().flex_1().child(Input::new(st).small().map(noshape_ui::kit_field))).child(div().text_size(noshape_ui::text_step(13.33)).child(unit)).into_any_element())
                }))
                .child(
                    div().px(px(noshape_ui::side_room(6.))).py(noshape_ui::spaced(3.)).child(crate::drawing_chrome::DrCheckbox::new("div-sketch-app").label("Show sketch appearances").checked(self.insert.sketch_appearances).on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.insert.sketch_appearances = *on;
                        cx.notify();
                    }))),
                )
                // Only a part's view offers its model annotations: not an
                // assembly's (live drawing/1106), not a whole Part Studio's
                // (live 1812; parts: 1408, behaviours qa5 bracket, psb cfg).
                .when(is_asm || part.is_none(), |d| d.child(div().h(noshape_ui::spaced(3.))))
                .when(!is_asm && part.is_some(), |d| d.child(
                    div().px(px(noshape_ui::side_room(6.))).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(6.)).child(crate::drawing_chrome::DrCheckbox::new("div-model-ann").label("Show annotations from model").checked(self.insert.model_annotations).on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.insert.model_annotations = *on;
                        cx.notify();
                    }))),
                ))
                .into_any_element(),
        )
    }
}

impl DrawingEditor {
    /// Insert view of a sketch ("Create Drawing of Sketch N…" with No views).
    pub fn insert_sketch(&mut self, sketch: Option<noshape_model::FeatureId>, cx: &mut Context<Self>) {
        self.insert.sketch = sketch;
        self.update_preview(cx);
    }

}
