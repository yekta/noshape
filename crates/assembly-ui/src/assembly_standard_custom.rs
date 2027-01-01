//! Insert › Standard content › Custom standard content (live hm1231-asm-mystd, -mystd4): the user's own library (a folder's Set
//! library ▸ My standard content) with a search, Library › Type › Standard content, the content's configuration, its
//! picture and Insert.

use super::panels::{ExternalPick, OtherConfigured, input_button, slot_of};
use super::*;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use noshape_model::assembly::{Instance, InstanceId, InstanceSource};
use noshape_model::configuration::{ConfigInput, ConfigValues, Configuration};
use noshape_model::reference::BodyId;
use noshape_ops::standard_library::{self, StandardItem, StandardLibrary};
use std::sync::Arc;

#[derive(Default)]
pub struct CustomContent {
    /// The tab shows the user's library: as last picked, until a pick here.
    pub on: Option<bool>,
    /// `None` until read, `Some(None)` when none is set.
    pub library: Option<Option<Arc<StandardLibrary>>>,
    /// Read since Insert opened.
    asked: bool,
    title: String,
    search: Option<(Entity<InputState>, Subscription)>,
    /// A hit was picked: the hits close, the text stays (live hm1231-asm-mystd4), until the box is used again.
    found: bool,
    hits_scroll: ScrollHandle,
    /// The key of the content picked.
    pick: String,
    pub(super) configured: Option<OtherConfigured>,
    /// The configuration its picture shows.
    previewed: ConfigValues,
    /// Generate preview was clicked for the content picked: configured content can be inserted from then on.
    generated: bool,
    /// Edit standard content is open on instances of the user's own content.
    pub(super) editing: Option<CustomEdit>,
}

/// Edit standard content on the user's own content: where it is in the library, and its configuration.
#[derive(Clone)]
pub struct CustomEdit {
    /// `None` for a document's only content, which has no Type row.
    of_type: Option<String>,
    item: StandardItem,
    configured: OtherConfigured,
}

impl CustomContent {
    /// The library is read again, its first content is picked, the search is empty.
    fn reopen(&mut self) {
        (self.on, self.asked, self.search, self.found) = (None, false, None, false);
        if let Some(library) = self.library() {
            self.pick(&library.types[0].content[0]);
        }
    }

    pub fn take(&mut self, library: Option<StandardLibrary>) {
        self.asked = true;
        self.title = standard_library::title();
        let library = library.filter(|l| !l.types.is_empty()).map(Arc::new);
        self.library = Some(library.clone());
        let Some(library) = library else { return };
        if library.find(&self.pick).is_none() {
            self.pick(&library.types[0].content[0]);
        }
    }

    fn library(&self) -> Option<Arc<StandardLibrary>> {
        self.library.clone().flatten()
    }

    fn pick(&mut self, item: &StandardItem) {
        self.pick = item.key.clone();
        let tab = crate::derived::ExternalRef::parse(&item.key).and_then(|r| u64::from_str_radix(&r.tab, 16).ok()).map_or(slot_of(&item.key), TabId);
        self.configured = Some(OtherConfigured { slot: slot_of(&item.key), tab, name: item.name.clone(), inputs: item.configuration.inputs.clone() });
        self.previewed = ConfigValues::default();
        self.generated = false;
    }

    /// The content picked in Insert and the one Edit standard content is open on.
    pub(super) fn all_configured(&self) -> impl Iterator<Item = &OtherConfigured> {
        self.editing.iter().map(|e| &e.configured).chain(&self.configured)
    }

    /// Whether `studio` is where the choices of the content edited, or `inserting` of the picked one, are kept (Update
    /// and Generate preview replace Generate).
    pub(super) fn holds(&self, studio: TabId, inserting: bool) -> bool {
        self.editing.as_ref().is_some_and(|e| e.configured.slot == studio) || inserting && self.configured.as_ref().is_some_and(|c| c.slot == studio)
    }
}

/// What picking a list's n-th entry does.
type PickNth = Box<dyn Fn(&mut AssemblyView, usize, &mut Context<AssemblyView>)>;

impl AssemblyView {
    pub(super) fn std_custom_on(&mut self) -> bool {
        *self.ui.std.custom.on.get_or_insert_with(|| super::standard_content::std_memory().custom)
    }

    /// The tab's first select: the app's own standard content or the user's.
    pub(super) fn std_source_row(&mut self, locked: bool, cx: &mut Context<Self>) -> AnyElement {
        let options = vec!["Noshape standard content".to_string(), "Custom standard content".to_string()];
        let on = usize::from(self.std_custom_on());
        let pick = |this: &mut Self, i: usize, cx: &mut Context<Self>| {
            this.ui.std.custom.on = Some(i == 1);
            let copy = {
                let mut memory = super::standard_content::std_memory();
                memory.custom = i == 1;
                memory.clone()
            };
            cx.background_spawn(async move { copy.save() }).detach();
            cx.notify();
        };
        Self::std_row("Standard content", 26.5, Self::std_select_at("std-source", 181., on, options, locked, pick, cx))
    }

    fn std_read_library(&mut self, cx: &mut Context<Self>) {
        if self.ui.std.custom.asked {
            return;
        }
        self.ui.std.custom.asked = true;
        cx.spawn(async move |this, cx| {
            let library = cx.background_spawn(async { standard_library::load() }).await;
            let _ = this.update(cx, |this, cx| {
                this.ui.std.custom.take(library);
                cx.notify();
            });
        })
        .detach();
    }

    /// Other content shows its default configuration, the same keeps what is chosen (live hm1231-asm-mystd4, -mystd5).
    fn std_pick_custom(&mut self, item: &StandardItem, cx: &mut Context<Self>) {
        if self.ui.std.custom.pick != item.key {
            self.std_forget_values(slot_of(&item.key));
        }
        self.ui.std.custom.pick(item);
        self.ui.std.custom.previewed = self.insert_config_of(slot_of(&item.key));
        cx.notify();
    }

    /// Insert opens: the tab starts anew, on the first content in its default configuration (live hm1231-asm-mystd5).
    pub(super) fn std_reopen_custom(&mut self) {
        self.ui.std.custom.reopen();
        if let Some(slot) = self.ui.std.custom.configured.as_ref().map(|c| c.slot) {
            self.std_forget_values(slot);
        }
    }

    fn std_forget_values(&mut self, slot: TabId) {
        self.ui.insert_config.remove(&slot);
        self.ui.insert_typed.remove(&slot);
    }

    /// Whether the values of `inputs` chosen under `slot` differ from `from`, and whether all are values.
    fn std_custom_changed(&self, slot: TabId, inputs: &[ConfigInput], from: &ConfigValues, cx: &App) -> (bool, bool) {
        let full = |values: &ConfigValues| {
            let mut all = Configuration { inputs: inputs.to_vec(), configured: Vec::new() }.defaults();
            all.0.extend(values.0.clone());
            all
        };
        let (pending, valid) = self.insert_typed_state(slot, cx);
        (pending || full(&self.insert_config_of(slot)) != full(from), valid)
    }

    fn std_custom_picture(&mut self, key: &str, part: &BodyId, config: &ConfigValues, cx: &mut Context<Self>) -> Div {
        self.request_external_thumbs(key.to_string(), config.clone(), cx);
        let picture = match self.external_thumb(key, config, Some(part)).or_else(|| self.external_thumb(key, config, None)) {
            Some(img) => gpui_kit::img(img).size_full().object_fit(ObjectFit::Contain).into_any_element(),
            None => crate::assets::icon(&icon_path("part"), 28., cx).into_any_element(),
        };
        let shown = div().w(noshape_ui::spaced(240.)).h(noshape_ui::spaced(136.)).flex().items_center().justify_center().child(picture);
        div().py(px(noshape_ui::row_gap(6.))).flex().justify_center().child(shown)
    }

    fn std_custom_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some((st, _)) = &self.ui.std.custom.search {
            return st.clone();
        }
        let st = cx.new(|cx| InputState::new(window, cx));
        crate::ui::ensure_placeholder(&st, "Search by name, folder, or configuration", cx);
        let sub = cx.subscribe(&st, |this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.ui.std.custom.found = false;
                cx.notify();
            }
        });
        self.ui.std.custom.search = Some((st.clone(), sub));
        st
    }

    /// The tab's body with the user's library, and the Insert button under it in the new look.
    pub(super) fn render_custom_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> (AnyElement, Option<AnyElement>) {
        self.std_read_library(cx);
        let newer = noshape_ui::floating();
        let beside = px(noshape_ui::side_room(7.));
        let mut body = v_flex().when(newer, |d| d.pt(px(noshape_ui::t().space.xs))).child(self.std_source_row(false, cx));
        let Some(library) = self.ui.std.custom.library() else {
            let read = self.ui.std.custom.library.is_some();
            let none = if read { "No folder is set as My standard content yet. Set one in Documents to insert its parts here." } else { "Loading…" };
            let text = div().px(beside).py(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(div().debug_selector(move || if read { "std-custom-none" } else { "std-custom-loading" }.into()).ml(noshape_ui::text_inset()).child(none));
            return (body.child(text).into_any_element(), None);
        };

        let search = self.std_custom_search(window, cx);
        let classic = crate::os_ui::input_h(Input::new(&search), f32::from(noshape_ui::item_height(30.))).text_size(noshape_ui::text_step(12.)).map(noshape_ui::input_box).cleanable(true);
        let field = crate::os_ui::search_field_cleared(&search, classic, cx);
        let again = cx.listener(|this, _: &MouseDownEvent, _, cx| {
            this.ui.std.custom.found = false;
            cx.notify();
        });
        body = body.child(div().debug_selector(|| "std-custom-search".into()).capture_any_mouse_down(again).px(beside).py(px(noshape_ui::row_gap(6.))).child(crate::ui_script::mark(div().child(field), || "field:Search standard content".into())));
        let typed = search.read(cx).value().trim().to_string();
        if !typed.is_empty() && !self.ui.std.custom.found {
            body = body.child(self.std_custom_hits(&library, &typed, cx));
        }

        let picked = library.find(&self.ui.std.custom.pick).unwrap_or_default();
        let types: Vec<String> = library.types.iter().map(|t| t.name.clone()).collect();
        // A document's only content is picked among the Types themselves, with no Type row (live hm1231-asm-mystd12).
        let alone = library.alone(&library.types[picked.0]);
        let content: Vec<String> = library.types[picked.0].content.iter().map(|c| c.name.clone()).collect();
        let title = self.ui.std.custom.title.clone();
        let (by_type, by_content) = (library.clone(), library.clone());
        body = body
            .child(Self::std_row("Library", 26.5, Self::std_select_at("std-custom-library", 181., 0, vec![title], false, |_, _, _| {}, cx)))
            .map(|d| {
                let mut row = |id: &'static str, name: &str, at: usize, names: Vec<String>, pick: PickNth| Self::std_row(name, 26.5, Self::std_select_at(id, 181., at, names, false, pick, cx));
                let of_type = Box::new(move |this: &mut Self, i: usize, cx: &mut Context<Self>| this.std_pick_custom(&by_type.types[i].content[0], cx));
                if alone {
                    return d.child(row("std-custom-content", "Standard content", picked.0, types, of_type));
                }
                d.child(row("std-custom-type", "Type", picked.0, types, of_type)).child(row(
                    "std-custom-content",
                    "Standard content",
                    picked.1,
                    content,
                    Box::new(move |this, i, cx| this.std_pick_custom(&by_content.types[picked.0].content[i], cx)),
                ))
            });

        let item = library.types[picked.0].content[picked.1].clone();
        let slot = slot_of(&item.key);
        if let Some(rows) = self.render_insert_config(slot, window, cx) {
            body = body.child(div().px(beside).child(rows));
        }
        let shown = self.ui.std.custom.previewed.clone();
        let picture = self.std_custom_picture(&item.key, &item.part, &shown, cx);
        // Configured content is generated before it can be inserted, the default configuration too (live
        // hm1231-asm-mystd4, -mystd5).
        let inputs = &item.configuration.inputs;
        let (changed, valid) = self.std_custom_changed(slot, inputs, &shown, cx);
        let ready = inputs.is_empty() || !changed && self.ui.std.custom.generated;
        let on = valid && !ready;
        let preview = input_button("std-custom-preview".into(), "Generate preview", 130., on)
            .when(on, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.generate_insert(slot, window, cx);
                this.ui.std.custom.previewed = this.insert_config_of(slot);
                this.ui.std.custom.generated = true;
                cx.notify();
            })));
        body = body
            .child(picture)
            .child(div().pb(px(noshape_ui::row_gap(6.))).flex().justify_center().child(preview));

        let insert = Self::std_button("std-custom-insert", "Insert", ready)
            .map(|d| crate::ui_script::mark(d, || "button:Insert".into()))
            .when(ready, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.std_insert_custom(&item, cx))));
        let buttons = h_flex().justify_center().child(insert);
        if newer {
            return (body.into_any_element(), Some(Self::std_foot(buttons)));
        }
        (body.child(buttons.pb(noshape_ui::spaced(5.))).into_any_element(), None)
    }

    /// Insert: one instance at the assembly's Origin (live hm1231-asm-mystd5, a part without a mate connector).
    fn std_insert_custom(&mut self, item: &StandardItem, cx: &mut Context<Self>) {
        let config = self.insert_config_of(slot_of(&item.key));
        let stay = |this: &mut Self, ids: Vec<InstanceId>, cx: &mut Context<Self>| {
            if this.insert_open {
                this.ui.insert_inserted.extend(ids.iter().copied());
            }
            this.clear_selection();
            this.leave_inserted(ids, cx);
        };
        let pick = ExternalPick { key: item.key.clone(), only: Some(item.part.clone()), config, studio_name: item.name.clone(), library_content: true };
        self.insert_external_then(pick, stay, cx);
    }

    /// The Type's name (none for a document's only content) and the content of an instance put in from the user's own
    /// library; the same part from Other documents is none (live hm1231-asm-mystd12).
    pub(super) fn own_standard_content(&self, inst: &Instance) -> Option<(Option<String>, StandardItem)> {
        let InstanceSource::External { key, body: Some(part), .. } = &inst.source else { return None };
        if !inst.library_content {
            return None;
        }
        let of = |l: &StandardLibrary| l.content_of(key, part).map(|(t, c)| ((!l.alone(t)).then(|| t.name.clone()), c.clone()));
        self.ui.std.custom.library().and_then(|l| of(&l)).or_else(|| standard_library::kept().and_then(|l| of(&l)))
    }

    /// Instance menu: Edit standard content instance… of the user's own content: its configuration (live
    /// hm1231-asm-mystd5). The selection when it holds the instance, as far as it is the same part.
    pub(super) fn edit_own_standard(&mut self, top: InstanceId, cx: &mut Context<Self>) {
        let Some(inst) = self.assembly(cx).and_then(|a| a.instance(top)).cloned() else { return };
        let (Some((of_type, item)), Some(key)) = (self.own_standard_content(&inst), inst.source.external_key()) else { return };
        let same = |i: &Instance| matches!((&i.source, &inst.source), (InstanceSource::External { key: a, body: x, .. }, InstanceSource::External { key: b, body: y, .. }) if i.library_content && a == b && x == y);
        let mut ids = vec![top];
        if self.selected.contains(&top)
            && let Some(a) = self.assembly(cx)
        {
            ids = self.selected.iter().copied().filter(|id| a.instance(*id).is_some_and(same)).collect();
        }
        // (✕ takes back what Update does from here on, nothing before it.)
        self.end_insert_step(cx);
        let (inputs, values) = self.source_configuration(&inst.source, cx);
        let slot = slot_of(&format!("edit {key}"));
        self.std_forget_values(slot);
        self.ui.insert_config.insert(slot, values);
        let configured = OtherConfigured { slot, tab: slot, name: item.name.clone(), inputs };
        self.ui.std.custom.title = standard_library::title();
        self.ui.std.custom.editing = Some(CustomEdit { of_type, item: StandardItem { key: key.to_string(), ..item }, configured });
        self.ui.std.editing = Some(ids);
        self.insert_open = false;
        cx.notify();
    }

    /// Whether a value chosen in Edit standard content isn't the instances' yet, and whether all are values.
    fn std_own_changed(&self, edit: &CustomEdit, cx: &App) -> (bool, bool) {
        let first = self.ui.std.editing.as_ref().and_then(|ids| self.assembly(cx)?.instance(*ids.first()?));
        let has = first.map(|i| self.source_configuration(&i.source, cx).1).unwrap_or_default();
        self.std_custom_changed(edit.configured.slot, &edit.configured.inputs, &has, cx)
    }

    /// The ✓ is pale and does nothing while a chosen value waits for Update (live hm1231-asm-mystd11); on Onshape's
    /// components until there was an Update at all (hm1231-asm-stdupd2).
    pub(super) fn std_edit_waits(&self, cx: &App) -> bool {
        if let Some(own) = &self.ui.std.custom.editing {
            return self.std_own_changed(own, cx) != (false, true);
        }
        let Some(first) = self.ui.std.editing.as_ref().and_then(|ids| self.assembly(cx)?.instance(*ids.first()?)) else { return false };
        !self.doc.read(cx).has_pending() || first.source.standard() != self.ui.std.spec.as_ref()
    }

    /// The ✓: what Update did stays, as one step.
    pub(super) fn std_edit_accept(&mut self, cx: &mut Context<Self>) {
        if self.std_edit_waits(cx) {
            return;
        }
        self.end_insert_step(cx);
        self.std_edit_closed();
        cx.notify();
    }

    /// The ✕ and Escape: what Update did is taken back, with no step and no Redo (live hm1231-asm-mystd11).
    pub(super) fn std_edit_cancel(&mut self, cx: &mut Context<Self>) {
        self.doc.update(cx, |doc, cx| doc.discard_pending(cx));
        self.std_edit_closed();
        cx.notify();
    }

    /// Edit standard content's rows on the user's own content, all but its configuration locked, its picture, and Update
    /// (under them in the new look), greyed until something changes.
    pub(super) fn render_custom_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<(AnyElement, Option<AnyElement>)> {
        let edit = self.ui.std.custom.editing.clone()?;
        let on = self.std_own_changed(&edit, cx) == (true, true);
        let CustomEdit { of_type, item, configured } = edit;
        let locked = |id: &'static str, name: &str, value: String, cx: &mut Context<Self>| Self::std_row(name, 26.5, Self::std_select_at(id, 181., 0, vec![value], true, |_, _, _| {}, cx));
        let title = self.ui.std.custom.title.clone();
        let mut body = v_flex()
            .child(locked("std-source", "Standard content", "Custom standard content".into(), cx))
            .child(locked("std-custom-library", "Library", title, cx))
            .children(of_type.map(|name| locked("std-custom-type", "Type", name, cx)))
            .child(locked("std-custom-content", "Standard content", item.name.clone(), cx));
        let slot = configured.slot;
        if let Some(rows) = self.render_insert_config(slot, window, cx) {
            body = body.child(div().px(px(noshape_ui::side_room(7.))).child(rows));
        }
        let shown = self.insert_config_of(slot);
        body = body.child(self.std_custom_picture(&item.key, &item.part, &shown, cx));
        let update = Self::std_button("std-update", "Update", on)
            .map(|d| crate::ui_script::mark(d, || "button:Update".into()))
            .when(on, |d| d.on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.std_update_own(window, cx))));
        let buttons = h_flex().justify_center().child(update);
        if noshape_ui::floating() {
            return Some((body.into_any_element(), Some(Self::std_foot(buttons))));
        }
        Some((body.child(buttons.pb(noshape_ui::spaced(5.))).into_any_element(), None))
    }

    /// Update: the instances take the configuration chosen, and keep their mates; the dialog stays, and its ✓ keeps them.
    fn std_update_own(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(edit), Some(ids)) = (self.ui.std.custom.editing.clone(), self.ui.std.editing.clone()) else { return };
        self.generate_insert(edit.configured.slot, window, cx);
        let config = self.insert_config_of(edit.configured.slot);
        self.edit_insert(&noshape_ops::assembly::edit_own_standard_description(&edit.item.name), cx, |a| {
            for id in ids {
                a.set_instance_config(id, config.clone());
            }
        });
        cx.notify();
    }

    /// The panel's text, as live's recorder reads it (hm1231-asm-mystd5).
    pub(super) fn own_standard_edit_text(&self, cx: &App) -> Option<Vec<String>> {
        let edit = self.ui.std.custom.editing.as_ref()?;
        let of_type = edit.of_type.iter().flat_map(|t| ["Type", t]);
        let rows = ["Standard content", "Library", &self.ui.std.custom.title].into_iter().chain(of_type).chain(["Standard content", &edit.item.name]);
        let mut text: Vec<String> = rows.map(String::from).collect();
        let shown = Configuration { inputs: edit.configured.inputs.clone(), configured: Vec::new() }.visibility(&self.insert_config_of(edit.configured.slot)).0;
        text.extend(self.insert_config_inputs(edit.configured.slot, cx).into_iter().zip(shown).filter(|(_, v)| v.visible).map(|(i, _)| i.name));
        text.push("Update".into());
        Some(text)
    }

    /// What the search finds: picture, name, and "folder - document" under it; a click picks it.
    fn std_custom_hits(&mut self, library: &StandardLibrary, typed: &str, cx: &mut Context<Self>) -> AnyElement {
        let hits: Vec<StandardItem> = library.search(typed).into_iter().cloned().collect();
        if hits.is_empty() {
            return div().px(px(noshape_ui::side_room(7.))).py(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(div().ml(noshape_ui::text_inset()).child("No results found")).into_any_element();
        }
        let newer = noshape_ui::floating();
        let end = if newer { px(noshape_ui::t().row.side) + noshape_ui::text_inset() } else { noshape_ui::spaced(8.) };
        let handle = self.ui.std.custom.hits_scroll.clone();
        let mut list = v_flex().id("std-custom-hits").debug_selector(|| "std-custom-hits".into()).max_h(noshape_ui::spaced(180.)).flex_none().overflow_y_scroll().track_scroll(&handle);
        for (i, item) in hits.into_iter().enumerate() {
            let config = ConfigValues::default();
            self.request_external_thumbs(item.key.clone(), config.clone(), cx);
            let thumb = self.external_thumb(&item.key, &config, Some(&item.part)).or_else(|| self.external_thumb(&item.key, &config, None));
            let (selector, marked) = (format!("std-custom-hit {}", item.name), item.name.clone());
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("std-custom-hit-{i}")))
                    .debug_selector(move || selector)
                    .map(|d| crate::ui_script::mark(d, move || format!("list_row:{marked}")))
                    .flex_none()
                    .h(noshape_ui::lg(40.))
                    .pl(noshape_ui::spaced(4.))
                    .pr(end)
                    .gap(noshape_ui::between(4.))
                    .cursor_pointer()
                    .map(noshape_ui::list_item)
                    .hover(|d| d.bg(noshape_ui::role::row_hover()))
                    .child(div().w(noshape_ui::text_width(70.)).h(noshape_ui::lg(40.)).flex_none().flex().items_center().justify_center().child(match thumb {
                        Some(img) => gpui_kit::img(img).w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
                        None => crate::assets::icon(&icon_path("part"), 28., cx).into_any_element(),
                    }))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().debug_selector(|| "std-custom-hit-name".into()).truncate().text_size(noshape_ui::text_step(13.33)).child(crate::ui::user_text(item.name.clone())))
                            .child(div().truncate().text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(item.place.clone()))),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.ui.std.custom.found = true;
                        this.std_pick_custom(&item, cx);
                    })),
            );
        }
        div().relative().flex_none().child(list).when(newer, |d| d.vertical_scrollbar(&handle)).into_any_element()
    }
}
