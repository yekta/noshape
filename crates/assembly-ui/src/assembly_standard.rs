//! Standard content (child module of `assembly_view`): the Insert dialog's
//! Standard content tab (live assembly/70, 900–902), with the app's own content
//! (the user's: assembly_standard_custom.rs): Standard › Category ›
//! Class › Component, then the component's parameters (Size with auto-size,
//! Head slot, Length, Thread length, Material, Finish) in two scroll groups,
//! Part number (edit pencil) and Description, a line drawing of the
//! component, and Insert | Insert closest to selection | Insert furthest
//! from selection. Inserting snaps to a hole's mate connector with a
//! Fastened mate (`a` flips the part); Edit standard content instance.

use super::*;
use noshape_model::assembly::eval::PartOccurrence;
use noshape_model::assembly::standard::{self, Shape, StandardSpec};
use noshape_ops::prefs::StdMemory;

/// The remembered picks, one for every assembly tab (loaded once; saved in the background on each change).
pub(super) fn std_memory() -> std::sync::MutexGuard<'static, StdMemory> {
    static MEMORY: std::sync::OnceLock<std::sync::Mutex<StdMemory>> = std::sync::OnceLock::new();
    MEMORY.get_or_init(|| std::sync::Mutex::new(StdMemory::load())).lock().unwrap_or_else(|e| e.into_inner())
}

/// A face or edge selected before Insert opened (live: pre-select hole
/// edges or faces, or planar faces with holes, then Insert).
#[derive(Clone)]
pub struct StdPick {
    /// The holes it gives (connector on each hole's edge).
    pub holes: Vec<MateConnectorRef>,
    /// A planar face (enables Insert closest / furthest when it has holes).
    pub planar: bool,
}

/// Standard content state of the Insert dialog.
#[derive(Default)]
pub struct StdUi {
    /// Component, size and length chosen in the tab.
    pub spec: Option<StandardSpec>,
    /// Auto-size: waiting for a hole (circular edge or cylindrical face).
    pub auto_size: bool,
    /// Holes picked with auto-size: Insert fastens a part in each.
    pub holes: Vec<MateConnectorRef>,
    /// The faces and edges selected when Insert opened (`std_take_selection`).
    pub picks: Vec<StdPick>,
    /// Edit standard content instance: the instances being edited.
    pub editing: Option<Vec<InstanceId>>,
    /// `a` while inserting: the part is flipped on its mate connector.
    pub flip: bool,
    /// Part number pencil (live skb/800): the panel's in-place edit of the
    /// company/user wide part properties (Part number, Description).
    pub props_edit: Option<(Entity<InputState>, Entity<InputState>)>,
    /// The two scroll groups (hierarchy, parameters).
    pub hier_scroll: ScrollHandle,
    pub param_scroll: ScrollHandle,
    /// A size live lists but can't build, shown in the Size select while
    /// every other field keeps the previous size's data (behaviours "skb
    /// (10-23 14:00)").
    pub failed_size: Option<String>,
    /// Live's red toasts at the top centre ("Standard content component
    /// failed to solve. …"); they stack, each ✕ closes one.
    pub toasts: Vec<String>,
    /// The editable Length box (B17.1 keys) while typed into.
    pub length_edit: Option<(Entity<InputState>, Subscription)>,
    /// Its last committed text when the server rejected it (live keeps the
    /// bad text in the box; the part keeps the last good length).
    pub length_text: Option<String>,
    /// Custom standard content: the user's own library.
    pub custom: super::standard_custom::CustomContent,
}

use noshape_ops::assembly::Stack;

impl AssemblyView {
    /// Spec of the tab: the user's last one, else the first of every picker
    /// (live: ANSI inch › Bolts & screws › Countersunk bolts › Countersunk bolt).
    fn std_spec(&mut self) -> StandardSpec {
        self.ui.std
            .spec
            .get_or_insert_with(|| std_memory().last.clone().filter(|s| standard::component(s).is_some()).unwrap_or_else(|| StandardSpec::new(standard::default_component())))
            .clone()
    }

    /// Live remembers a picker's change at once, inserted or not (not while
    /// editing an instance).
    fn std_remember(&self, spec: &StandardSpec, cx: &mut Context<Self>) {
        if self.ui.std.editing.is_some() {
            return;
        }
        let mut memory = std_memory();
        memory.remember(spec);
        let copy = memory.clone();
        cx.background_spawn(async move { copy.save() }).detach();
    }

    /// Choose a level (0 standard, 1 category, 2 class, 3 component): the
    /// levels below take the user's last pick there, else stay when offered,
    /// else their first entry, as in Onshape; a component its last spec.
    fn std_choose(&mut self, level: usize, value: &str, cx: &mut Context<Self>) {
        self.ui.std.failed_size = None;
        self.ui.std.length_edit = None;
        self.ui.std.length_text = None;
        let cur = self.std_spec();
        let mut path = [cur.standard.clone(), cur.category.clone(), cur.class.clone(), cur.component.clone()];
        path[level] = value.to_string();
        for l in level + 1..4 {
            let options: Vec<&str> = match l {
                1 => standard::categories(&path[0]),
                2 => standard::classes(&path[0], &path[1]),
                _ => standard::components(&path[0], &path[1], &path[2]).iter().map(|c| c.name.as_str()).collect(),
            };
            let above: Vec<&str> = path[..l].iter().map(String::as_str).collect();
            if let Some(last) = std_memory().child(&above).filter(|c| options.contains(c)) {
                path[l] = last.to_string();
            } else if !options.contains(&path[l].as_str()) {
                path[l] = options.first().map(|s| s.to_string()).unwrap_or_default();
            }
        }
        let remembered = std_memory().spec(&[path[0].as_str(), path[1].as_str(), path[2].as_str(), path[3].as_str()]).cloned().filter(|s| standard::component(s).is_some());
        if let Some(spec) = remembered {
            self.std_remember(&spec, cx);
            self.ui.std.spec = Some(spec);
        } else if let Some(c) = standard::components(&path[0], &path[1], &path[2]).into_iter().find(|c| c.name == path[3]) {
            let mut spec = StandardSpec::new(c);
            // Keep the size when the new component has it, and the material.
            if c.size(&cur.size).is_some() {
                spec.set_size(&cur.size);
            }
            spec.material = cur.material;
            spec.finish = cur.finish;
            self.std_remember(&spec, cx);
            self.ui.std.spec = Some(spec);
        }
        cx.notify();
    }

    /// The Size select: a size the server can't build (live) shows its
    /// error toast and leaves everything else as it was.
    pub(super) fn std_pick_size(&mut self, size: &str, cx: &mut Context<Self>) {
        let spec = self.std_spec();
        if let Some(msg) = standard::component(&spec).and_then(|c| c.failure(size)) {
            self.ui.std.failed_size = Some(size.to_string());
            self.ui.std.toasts.push(format!("Standard content component failed to solve. {msg}"));
            cx.notify();
            return;
        }
        self.std_edit_spec(cx, |s| s.set_size(size));
    }

    fn std_edit_spec(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut StandardSpec)) {
        self.ui.std.failed_size = None;
        let mut spec = self.std_spec();
        f(&mut spec);
        spec.keep_thread_length();
        self.std_remember(&spec, cx);
        self.ui.std.spec = Some(spec);
        cx.notify();
    }

    /// Auto-size button: the next pick in the graphics area sizes the part.
    fn std_toggle_auto_size(&mut self, cx: &mut Context<Self>) {
        self.ui.std.auto_size = !self.ui.std.auto_size;
        self.message = self.ui.std.auto_size.then(|| (false, "To size the component, select a circular edge or cylindrical face.".to_string()));
        self.update_capture(cx);
        cx.notify();
    }

    pub(super) fn std_auto_size_active(&self) -> bool {
        self.ui.std.auto_size && self.insert_open
    }

    /// The camera direction toward the viewer in an occurrence's coordinates.
    fn std_toward(&self, o: &PartOccurrence, cx: &App) -> DVec3 {
        let forward = self.viewport.read(cx).camera.forward();
        o.transform.inverse().transform_vector3(-forward).normalize_or_zero()
    }

    /// Insert opened: the faces and edges selected before are what Insert
    /// fastens into and what enables the stack buttons (live: a selection
    /// made while the panel is open doesn't).
    pub(super) fn std_take_selection(&mut self, cx: &App) {
        self.std_reopen_custom();
        let units = self.units(cx);
        let mut picks = Vec::new();
        for (path, reference) in self.ui.entity_sel.clone() {
            if !matches!(reference, Reference::Face(_) | Reference::Edge(_)) {
                continue;
            }
            let Some(o) = self.result.occurrences.iter().find(|o| o.path == path && (o.face_refs.contains(&reference) || o.edge_refs.contains(&reference))) else { continue };
            let toward = self.std_toward(o, cx);
            let holes = standard::hole_connectors(&o.context, Some(&o.body), &reference, toward, &units).iter().map(|(p, _)| p.connector(&path)).collect();
            let planar = standard::planar_face(&o.context, Some(&o.body), &reference);
            picks.push(StdPick { holes, planar });
        }
        self.ui.std.picks = picks;
    }

    /// Insert closest / furthest are enabled by a picked planar face with holes.
    fn std_stack_enabled(&self) -> bool {
        self.ui.std.picks.iter().any(|p| p.planar && !p.holes.is_empty())
    }

    /// Auto-size pick: the size fitting the picked hole (bolts and screws
    /// round down, nuts and washers up); the holes are kept so Insert
    /// fastens the part in them.
    pub(super) fn std_pick_hole(&mut self, t: AsmPickTarget, cx: &mut Context<Self>) {
        let Some(o) = self.result.occurrences.get(t.occ) else { return };
        let units = self.units(cx);
        let toward = self.std_toward(o, cx);
        let holes = standard::hole_connectors(&o.context, Some(&o.body), &t.reference, toward, &units);
        // A flat face sizes nothing, a hole in it or not (live sc17-auto-size-hole: the block's top face).
        let holes = if standard::planar_face(&o.context, Some(&o.body), &t.reference) { Vec::new() } else { holes };
        let context = o.context.clone();
        let spec = self.std_spec();
        let Some(c) = standard::component(&spec) else { return };
        // Existing standard content: its nominal diameter (a nut for a bolt).
        let existing = self.assembly(cx).and_then(|a| a.instance(t.path[0])).and_then(|i| i.source.standard()).and_then(|s| {
            let sc = standard::component(s)?;
            Some(sc.diameter_m(sc.size(&s.size)?))
        });
        let size = match (existing, holes.first()) {
            (Some(d), _) => standard::size_for(c, d),
            // A tapped Hole sizes by its thread (live 2204).
            (None, Some((p, d))) => standard::auto_size_hole(c, &context, p, *d),
            (None, None) => {
                self.message = Some((true, "Selection is not valid for auto-sizing. Selection must be a circular edge or cylindrical face or from existing standard content.".into()));
                // What was clicked is selected all the same (live sc17-auto-size-hole; 2204 for a size not found).
                self.select_entity(t);
                cx.notify();
                return;
            }
        };
        match size {
            Some(size) => {
                self.std_edit_spec(cx, |s| s.set_size(size));
                self.ui.std.holes = holes.iter().map(|(p, _)| p.connector(&t.path)).collect();
                self.ui.std.auto_size = false;
                self.message = Some((false, format!("Component has been sized to {size}.")));
            }
            None => {
                self.message = Some((true, standard::NO_MATCHING_SIZE.to_string()));
                self.select_entity(t);
            }
        }
        self.update_capture(cx);
        cx.notify();
    }

    /// Insert: one instance per picked hole, fastened there, or one that
    /// follows the cursor and snaps to mate connectors (click places it).
    pub(super) fn std_insert(&mut self, mode: Stack, cx: &mut Context<Self>) {
        let spec = self.std_spec();
        // Live: a size the server can't build inserts nothing.
        if let Some(msg) = self.ui.std.failed_size.as_deref().and_then(|f| standard::component(&spec).and_then(|c| c.failure(f))) {
            self.ui.std.toasts.push(format!("Insertable standard content failed to generate. {msg}"));
            cx.notify();
            return;
        }
        // Replace instance's picker: the component becomes the replacement.
        if self.pick_replacement(InstanceSource::Standard { spec: spec.clone() }, spec.part_name(), cx) {
            return;
        }
        let mut holes = std::mem::take(&mut self.ui.std.holes);
        for p in std::mem::take(&mut self.ui.std.picks) {
            // Closest / furthest: the holes of the picked planar faces.
            if mode != Stack::Plain && !p.planar {
                continue;
            }
            for h in p.holes {
                if !holes.contains(&h) {
                    holes.push(h);
                }
            }
        }
        // Furthest onto a stack topped by a bolt is refused (live, behaviours
        // "Standard content: … stacking").
        if mode == Stack::Furthest && self.assembly(cx).is_some_and(|a| noshape_ops::assembly::stack_topped(a, &holes)) {
            self.message = Some((true, noshape_ops::assembly::STACK_TOPPED.into()));
            cx.notify();
            return;
        }
        let flip = self.ui.std.flip;
        let ids = self.edit_insert(&noshape_ops::assembly::insert_standard_description(&spec), cx, |a| noshape_ops::assembly::insert_standard(a, &spec, &holes, flip, mode));
        if let Some(ids) = ids {
            if holes.is_empty() {
                // (By itself: it snaps to mate connectors.)
                self.ui.insert_picked.clear();
                self.start_placing(ids, cx);
            } else {
                // The holes picked before are used up: nothing stays selected (live sc17-edge-preselect-insert,
                // -face-preselect-insert).
                self.clear_selection();
                if self.insert_open {
                    self.ui.insert_inserted.extend(ids);
                }
                self.refresh_scene(false, cx);
            }
        }
        self.message = None;
        cx.notify();
    }

    /// Whether an instance being placed is standard content (it snaps to
    /// mate connectors without snap mode).
    pub(super) fn std_placing(&self, id: InstanceId, cx: &App) -> bool {
        self.assembly(cx).and_then(|a| a.instance(id)).is_some_and(|i| i.source.standard().is_some())
    }

    /// `a` while placing standard content: flip it on the mate connector.
    pub(super) fn std_flip_placing(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.placing.as_ref().is_some_and(|p| p.len() == 1 && self.std_placing(p[0], cx)) {
            return false;
        }
        self.ui.std.flip = !self.ui.std.flip;
        if self.update_placing(cx) {
            self.rebuild_scene(true, cx);
        }
        true
    }

    /// Instance menu: Edit standard content instance… (Size and Length).
    pub(super) fn edit_standard_instance(&mut self, top: InstanceId, cx: &mut Context<Self>) {
        self.ui.std.custom.editing = None;
        // (✕ takes back what Update does from here on, nothing before it.)
        self.end_insert_step(cx);
        let Some(spec) = self.assembly(cx).and_then(|a| a.instance(top)).and_then(|i| i.source.standard().cloned()) else { return };
        // The selection when it holds the instance (same component only).
        let mut ids = vec![top];
        if self.selected.contains(&top)
            && let Some(a) = self.assembly(cx)
        {
            ids = self.selected.iter().copied().filter(|id| a.instance(*id).and_then(|i| i.source.standard()).is_some_and(|s| s.component == spec.component)).collect();
        }
        self.ui.std.spec = Some(spec);
        self.ui.std.editing = Some(ids);
        self.insert_open = false;
        cx.notify();
    }

    /// Edit standard content is gone, by its ✓, ✕ or Escape.
    pub(super) fn std_edit_closed(&mut self) {
        self.ui.std.editing = None;
        self.ui.std.props_edit = None;
        self.ui.std.custom.editing = None;
    }

    /// Update: the edited instances take the new size / length (mates stay:
    /// face names do not depend on the size); the dialog stays (live hm1231-asm-stdupd2).
    fn std_update(&mut self, cx: &mut Context<Self>) {
        let (Some(ids), Some(spec)) = (self.ui.std.editing.clone(), self.ui.std.spec.clone()) else { return };
        self.edit_insert(&noshape_ops::assembly::edit_standard_description(&spec), cx, |a| noshape_ops::assembly::edit_standard(a, &ids, &spec));
        cx.notify();
    }

    /// Live's select: white, a 1 px `#d7d7d7` underline, 5 px in, a caret at the right.
    fn std_select(id: impl Into<SharedString>, w: f32, current: String, options: Vec<String>, disabled: bool, on_pick: impl Fn(&mut AssemblyView, &str, &mut Context<AssemblyView>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let on = options.iter().position(|o| *o == current);
        let names = options.clone();
        Self::std_select_of(id, w, (current, on), options, disabled, move |this, i, cx| on_pick(this, &names[i], cx), cx)
    }

    /// The same, by place: two entries may have the same name.
    pub(super) fn std_select_at(id: impl Into<SharedString>, w: f32, on: usize, options: Vec<String>, disabled: bool, on_pick: impl Fn(&mut AssemblyView, usize, &mut Context<AssemblyView>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        Self::std_select_of(id, w, (options.get(on).cloned().unwrap_or_default(), Some(on)), options, disabled, on_pick, cx)
    }

    fn std_select_of(id: impl Into<SharedString>, w: f32, (current, on): (String, Option<usize>), options: Vec<String>, disabled: bool, on_pick: impl Fn(&mut AssemblyView, usize, &mut Context<AssemblyView>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let id: SharedString = id.into();
        let on_pick = std::rc::Rc::new(on_pick);
        let ink = if disabled { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() };
        let field = if !noshape_ui::floating() {
            div()
                .id(id.clone())
                .w(px(w))
                .h(noshape_ui::item_height(26.))
                .flex_none()
                .flex()
                .items_center()
                .pl(noshape_ui::spaced(5.))
                .pr(noshape_ui::spaced(6.))
                // Live skb/800, 807: disabled selects are filled grey.
                .bg(if disabled { noshape_ui::role::surface_well() } else { noshape_ui::role::surface_panel() })
                .border_b_1()
                .border_color(noshape_ui::role::border_subtle())
                .text_size(noshape_ui::text_step(12.))
        } else if disabled {
            noshape_ui::read_field(None).id(id.clone())
        } else {
            noshape_ui::dropdown_box(div().id(id.clone()), 0., false, false, false).text_size(px(noshape_ui::t().select.text))
        };
        let field = field
            .text_color(ink)
            .child(div().flex_1().min_w_0().truncate().child(current.clone()))
            .child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., ink));
        if disabled {
            return field.into_any_element();
        }
        let view = cx.entity();
        field
            .cursor_pointer()
            .os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut menu, _, _| {
                for (i, o) in options.iter().enumerate() {
                    let v = view.clone();
                    let pick = on_pick.clone();
                    menu = menu.item(crate::os_menu::OsMenuItem::new(o.clone()).checked(on == Some(i)).on_click(move |_, _, cx| v.update(cx, |this, cx| pick(this, i, cx))));
                }
                menu
            })
            .into_any_element()
    }

    /// Live's free Length box (behaviours "skb (10-24) B17.1 length"): a
    /// plain text box (no arrow, no unit; the component's unit), committed on
    /// blur (Enter does nothing); a click makes it a field.
    fn std_length_box(&mut self, current: String, disabled: bool, cx: &mut Context<Self>) -> AnyElement {
        let newer = noshape_ui::floating();
        let base = div().id("std-length").w(noshape_ui::text_width(146.)).h(noshape_ui::md(26.)).flex_none().flex().items_center().pl(noshape_ui::spaced(2.)).pr(noshape_ui::spaced(20.)).border_b_1().text_size(noshape_ui::text_step(12.));
        if let Some((input, _)) = &self.ui.std.length_edit {
            // Focused: the bottom border rgb(22, 81, 176).
            let field = gpui_kit::component::input::Input::new(input).xsmall().px(noshape_ui::typed_side(4.)).appearance(false).text_size(noshape_ui::text_step(12.));
            let line = noshape_ui::role::accent_fill();
            let base = if newer { noshape_ui::setting_box(div().w_full().border_1().border_color(line)).id("std-length") } else { base.border_color(line).bg(noshape_ui::role::surface_panel()) };
            return base.child(gpui_kit::base::input::input_frame(div().w_full().child(field))).into_any_element();
        }
        let shown = self.ui.std.length_text.clone().unwrap_or(current);
        let own = |base: Stateful<Div>| base.border_color(noshape_ui::role::border_subtle()).bg(if disabled { noshape_ui::role::surface_well() } else { noshape_ui::role::surface_panel() });
        let el = if newer { noshape_ui::read_field(None).id("std-length") } else { own(base) }
            .text_color(if disabled { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() })
            .child(div().flex_1().min_w_0().truncate().child(shown.clone()));
        if disabled {
            return el.into_any_element();
        }
        el.cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                this.std_open_length_edit(shown.clone(), window, cx);
            }))
            .into_any_element()
    }

    fn std_open_length_edit(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        use gpui_kit::component::input::InputEvent;
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let sub = cx.subscribe_in(&input, window, |this: &mut Self, st, ev: &InputEvent, _window, cx| {
            if matches!(ev, InputEvent::Blur) {
                let typed = st.read(cx).value().to_string();
                this.std_commit_length(typed, cx);
            }
        });
        input.update(cx, |s, cx| s.focus(window, cx));
        self.ui.std.length_edit = Some((input, sub));
        cx.notify();
    }

    /// A committed Length: a positive number becomes the length; otherwise
    /// live's red toast, the text stays in the box and the part keeps the
    /// last good length.
    fn std_commit_length(&mut self, typed: String, cx: &mut Context<Self>) {
        self.ui.std.length_edit = None;
        let t = typed.trim().to_string();
        match t.parse::<f64>() {
            Ok(v) if v > 0.0 && v.is_finite() => {
                self.ui.std.length_text = None;
                self.std_edit_spec(cx, |s| s.length = Some(t));
            }
            Ok(_) => {
                self.ui.std.length_text = Some(t);
                self.ui.std.toasts.push("Standard content component failed to solve. Not found.".into());
            }
            Err(_) => {
                self.ui.std.toasts.push("Standard content component failed to solve. Enter a valid number.".into());
                self.ui.std.length_text = Some(t);
            }
        }
        cx.notify();
    }

    /// Live: rows of 12 px #333 labels in a 90 px column, 7 px in.
    pub(super) fn std_row(name: &str, h: f32, field: AnyElement) -> AnyElement {
        let mark = format!("field:{name}");
        // The new look's row grows with a name of two lines, half a gap over and under it.
        let row = noshape_ui::setting_row_of(h_flex(), h).when(noshape_ui::floating(), |r| r.py(px(noshape_ui::row_gap(0.) / 2.)));
        row.flex_none().px(px(noshape_ui::side_room(7.))).child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::length::label_sm()).flex_none().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(name.to_string())).child(crate::ui_script::mark(div().when(noshape_ui::floating(), |d| d.flex_1().min_w_0()).child(field), move || mark)).into_any_element()
    }

    /// The new look's buttons stay in sight under what scrolls.
    pub(super) fn std_foot(buttons: Div) -> AnyElement {
        noshape_ui::settings_foot(buttons.debug_selector(|| "main-button standard content".into()).relative().flex_none().justify_center().pt(px(noshape_ui::row_gap(0.))).pb(px(noshape_ui::row_gap(0.)))).into_any_element()
    }

    /// A white button standing alone under the tab (Update, the custom content's Insert), greyed unless `on`.
    pub(super) fn std_button(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
        let grey = !on && noshape_ui::floating();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h(noshape_ui::item_height(34.))
            .px(noshape_ui::spaced(12.))
            .flex()
            .items_center()
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .rounded(noshape_ui::corner(5.25))
            .text_size(noshape_ui::text_step(14.))
            .text_color(if grey { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() })
            .when(on, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_well()))))
            .when(!on && !grey, |d| d.opacity(noshape_ui::faded(0.4)))
            .map(noshape_ui::pane_button)
            .child(label)
    }

    /// The Standard content tab body (also the Edit standard content dialog,
    /// where the Standard › Component pickers are greyed), and what stands under it while it scrolls: in the new look its buttons.
    pub(super) fn render_standard_content(&mut self, editing: bool, cx: &mut Context<Self>) -> (AnyElement, Option<AnyElement>) {
        let spec = self.std_spec();
        // The pencil's edit mode locks every selector (live skb/800).
        let props_edit = self.ui.std.props_edit.clone();
        let locked = props_edit.is_some();
        let props = std_props(&spec);
        let newer = noshape_ui::floating();
        let (row, foot) = (Self::std_row, Self::std_foot);
        // The new look's rows have their own room, its lines half a gap to both sides.
        let room = |own: f32| if newer { px(0.) } else { noshape_ui::spaced(own) };
        let beside = px(noshape_ui::side_room(0.));
        let rule = || div().h(noshape_ui::hairline()).flex_none().mx(beside).my(px(noshape_ui::row_gap(0.) / 2.)).bg(noshape_ui::rule(noshape_ui::role::border_subtle())).into_any_element();
        // Classic's groups are as high as live's and scroll; the new look's first shows its rows, the second scrolls from the fifth.
        let rows_high = |own: f32, rows: f32| if newer { rows * noshape_ui::setting_row(0.) } else { own };
        // Group 1 (105 px, scrolls): Standard › Category › Class › Component, 181 px selects.
        let levels: [(&'static str, &'static str, String, Vec<String>); 4] = [
            ("std-standard", "Standard", spec.standard.clone(), standard::standards().into_iter().map(String::from).collect()),
            ("std-category", "Category", spec.category.clone(), standard::categories(&spec.standard).into_iter().map(String::from).collect()),
            ("std-class", "Class", spec.class.clone(), standard::classes(&spec.standard, &spec.category).into_iter().map(String::from).collect()),
            ("std-component", "Component", spec.component.clone(), standard::components(&spec.standard, &spec.category, &spec.class).iter().map(|c| c.name.to_string()).collect()),
        ];
        let pickers: [fn(&mut AssemblyView, &str, &mut Context<AssemblyView>); 4] = [|t, v, cx| t.std_choose(0, v, cx), |t, v, cx| t.std_choose(1, v, cx), |t, v, cx| t.std_choose(2, v, cx), |t, v, cx| t.std_choose(3, v, cx)];
        let mut hierarchy = v_flex().id("std-hierarchy").h(px(rows_high(105., 4.))).flex_none().overflow_y_scroll().track_scroll(&self.ui.std.hier_scroll).on_scroll_wheel(cx.listener(|_, _: &ScrollWheelEvent, _, cx| cx.notify()));
        for ((id, name, cur, options), pick) in levels.into_iter().zip(pickers) {
            hierarchy = hierarchy.child(row(name, 26.5, Self::std_select(id, 181., cur, options, editing || locked, pick, cx)));
        }
        // Live: 106 px of rows in the 105 px group, so it scrolls a little
        // and shows its scrollbar.
        hierarchy = hierarchy.child(div().h(room(4.)).flex_none());
        let source = (!editing).then(|| self.std_source_row(locked, cx));
        let mut body = v_flex().when(newer && !editing, |d| d.pt(px(noshape_ui::t().space.xs))).children(source).child(Self::std_scrolled(div().relative().child(hierarchy), "std-hier-sb", &self.ui.std.hier_scroll, rows_high(105., 4.), cx)).child(rule());
        let Some(c) = standard::component(&spec) else { return (body.into_any_element(), None) };
        // Group 2 (114 px, scrolls): the component's parameters, 146 px selects.
        let mut params: Vec<AnyElement> = Vec::new();
        let sizes: Vec<String> = c.size_names().into_iter().map(String::from).collect();
        let shown_size = self.ui.std.failed_size.clone().unwrap_or_else(|| spec.size.clone());
        let size_select = Self::std_select("std-size", 146., shown_size, sizes, locked, |t, v, cx| t.std_pick_size(v, cx), cx);
        // Live: a 26 px borderless icon button 9 px right of the select.
        let auto = div()
            .id("std-auto-size-btn")
            .map(|d| if newer { d.h(noshape_ui::md(28.)).ml(noshape_ui::spaced(3.)) } else { d.size(noshape_ui::md(26.)).ml(noshape_ui::spaced(9.)) })
            .rounded(noshape_ui::corner(5.25))
            .map(|d| noshape_ui::icon_tool(d, true, self.ui.std.auto_size, [noshape_ui::role::assembly_auto_size(), noshape_ui::role::surface_well()]))
            .child(crate::assets::icon(&icon_path("auto-size"), 20., cx))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_toggle_auto_size(cx)));
        let auto = crate::ui::with_rich_tooltip("std-auto-size", "Auto-size fastener", "Fits the size to a hole. Turn it on, then select the hole's edge or its round face.", auto);
        params.push(row(c.size_label(), 27., h_flex().child(if newer { div().flex_1().min_w_0().child(size_select).into_any_element() } else { size_select }).when(!editing, |d| d.child(auto)).into_any_element()));
        // The component's own selects after Size (live: Drive type, Series,
        // Bearing face, Head slot, Head type…), then Length and Thread length.
        for p in &c.params {
            let label = p.label.clone();
            let value = spec.param(&p.label).to_string();
            let id = SharedString::from(format!("std-param-{}", p.label));
            let el = if p.checkbox {
                let on = value == standard::CHECKED;
                let check = crate::os_ui::checkbox(id, "", on)
                    .when(!noshape_ui::switches(), |d| d.pl(px(0.)))
                    .when(locked, |d| d.opacity(noshape_ui::greyed(0.5)))
                    .when(!locked, |d| d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.std_edit_spec(cx, |s| {
                        s.params.insert(label.clone(), if on { standard::UNCHECKED } else { standard::CHECKED }.into());
                    }))));
                noshape_ui::at_row_end(check)
            } else {
                Self::std_select(id, 146., value, c.param_options(p, spec.size_row()).to_vec(), locked, move |t, v, cx| t.std_edit_spec(cx, |s| {
                    s.params.insert(label.clone(), v.to_string());
                    // Tapping screws: the Tip type / Threads/inch row has its own lengths.
                    s.fix_length();
                }), cx)
            };
            params.push(row(&p.label, 27., el));
        }
        if let Some(size) = spec.size_row()
            && c.shape.has_length()
            && !c.lengths(size).is_empty()
        {
            let cur = spec.length.clone().unwrap_or_default();
            let length_el = if c.length_edit {
                self.std_length_box(cur.clone(), locked, cx)
            } else {
                Self::std_select("std-length", 146., cur.clone(), c.lengths(size), locked, |t, v, cx| t.std_edit_spec(cx, |s| s.length = Some(v.to_string())), cx)
            };
            params.push(row(c.length_label(), 27., length_el));
            let threads = c.thread_lengths(size, &cur);
            if let Some(chosen) = spec.thread_length().filter(|_| !threads.is_empty()) {
                params.push(row("Thread length", 27., Self::std_select("std-thread", 146., chosen, threads, locked, |t, v, cx| t.std_edit_spec(cx, |s| {
                    s.params.insert(standard::THREAD_LENGTH.into(), v.to_string());
                }), cx)));
            }
        }
        // PEM®: Hole size (follows Size) and, for nuts and standoffs,
        // Recommended sheet material (follows Material): plain text (live).
        let plain = |text: &str| div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(text.to_string()).into_any_element();
        if let Some(hole) = spec.size_row().and_then(|s| s.hole_size.as_deref()) {
            params.push(row("Hole size", 27., plain(hole)));
        }
        if let Some(rec) = c.recommended(spec.material()) {
            params.push(row("Recommended sheet material", 34., plain(rec)));
        }
        let materials: Vec<String> = c.materials_for(spec.size_row()).iter().map(|s| s.to_string()).collect();
        params.push(row("Material", 27., Self::std_select("std-material", 146., spec.material().to_string(), materials, locked, |t, v, cx| t.std_edit_spec(cx, |s| s.material = Some(v.to_string())), cx)));
        let finishes: Vec<String> = c.finishes_for(spec.material()).iter().map(|s| s.to_string()).collect();
        params.push(row("Finish", 27., Self::std_select("std-finish", 146., spec.finish().to_string(), finishes, locked, |t, v, cx| t.std_edit_spec(cx, |s| s.finish = Some(v.to_string())), cx)));
        let params_high = rows_high(114., (params.len() as f32).min(4.5));
        let params = v_flex().id("std-params").h(px(params_high)).flex_none().overflow_y_scroll().track_scroll(&self.ui.std.param_scroll).on_scroll_wheel(cx.listener(|_, _: &ScrollWheelEvent, _, cx| cx.notify())).children(params);
        body = body.child(Self::std_scrolled(div().relative().child(params), "std-param-sb", &self.ui.std.param_scroll, params_high, cx)).child(div().mt(room(5.)).child(rule()));
        // Part number / Description: read-only, 161 px, #eee on a #ccc underline.
        let readonly = |text: String| {
            let field = if newer { noshape_ui::read_field(None).flex_1().min_w_0() } else { div().w(noshape_ui::text_width(161.)).h(noshape_ui::item_height(26.)).flex_none().flex().items_center().px(noshape_ui::spaced(2.)).bg(noshape_ui::role::surface_well()).border_b_1().border_color(noshape_ui::role::border_field()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).overflow_hidden().whitespace_nowrap() };
            if newer { field.child(div().min_w_0().truncate().child(text)) } else { field.child(text) }
        };
        let small_button = |id: &'static str| {
            let button = div().id(id);
            if newer {
                return noshape_ui::icon_tool(button.h(noshape_ui::md(24.)).rounded(px(noshape_ui::t().radius.control)).ml(noshape_ui::spaced(3.)), true, false, [noshape_ui::role::surface_well(); 2]);
            }
            button
                .w(noshape_ui::text_width(32.))
                .h(noshape_ui::item_height(24.))
                .ml(noshape_ui::spaced(3.))
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .rounded(noshape_ui::corner(3.5))
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_well())))
        };
        body = body.child(div().h(room(6.)));
        let mut under = None;
        if let Some((number, description)) = &props_edit {
            // Live skb/800: both fields editable (white), ⟲ resets the
            // Description, the note, then [Save] [Cancel].
            let field = |st: &Entity<InputState>| {
                let frame = if newer {
                    noshape_ui::setting_box(div().flex_1().min_w_0().border_1())
                } else {
                    div().w(noshape_ui::text_width(161.)).h(noshape_ui::item_height(26.)).flex_none().bg(noshape_ui::role::surface_panel()).border_b_1().border_color(noshape_ui::role::border_field())
                };
                gpui_kit::base::input::input_frame(frame.child(crate::os_ui::input_h(Input::new(st).appearance(false).text_size(noshape_ui::text_step(12.)), 25.))).into_any_element()
            };
            let reset = small_button("std-description-reset").child(crate::assets::icon(&icon_path("reset-default"), 18., cx)).tooltip(crate::ui::tooltip("Reset to default")).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                let d = this.std_spec().description();
                if let Some((_, st)) = &this.ui.std.props_edit {
                    st.update(cx, |st, cx| st.set_value(d, window, cx));
                }
            }));
            let btn = |id: &'static str, label: &'static str| div().id(id).h(noshape_ui::item_height(34.)).px(noshape_ui::spaced(12.)).flex().items_center().bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_control()).rounded(noshape_ui::corner(5.25)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::pane_button).cursor_pointer().hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_well()))).child(label);
            let buttons = h_flex()
                .justify_center()
                .joined()
                .gap(noshape_ui::foot_gap(4.))
                .py(noshape_ui::spaced(6.))
                .child(btn("std-props-save", "Save").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_props_done(true, cx))))
                .child(btn("std-props-cancel", "Cancel").on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_props_done(false, cx))));
            body = body
                .child(row("Part number", 27., field(number)))
                .child(row("Description", 27., h_flex().child(field(description)).child(reset).into_any_element()))
                .child(div().mx(px(noshape_ui::side_room(7.))).mt(noshape_ui::spaced(6.)).when(newer, |d| d.mb(px(noshape_ui::row_gap(0.) / 2.))).py(noshape_ui::spaced(6.)).flex().justify_center().bg(noshape_ui::role::surface_info()).border_1().border_color(noshape_ui::role::border_info()).rounded(px(noshape_ui::t().radius.control)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::accent_fill()).map(noshape_ui::note_box).child("Property changes apply company/user wide."));
            if newer { under = Some(foot(buttons)) } else { body = body.child(buttons) }
            body = body.child(rule());
        } else {
            let pencil = small_button("std-part-number-edit")
                .child(crate::assets::icon(&icon_path("edit-pencil"), 20., cx))
                .tooltip(crate::ui::tooltip("Edit company/user wide part properties for this configuration"))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.std_props_open(window, cx)));
            body = body
                .child(row("Part number", 27., h_flex().child(readonly(props.part_number.clone())).child(pencil).into_any_element()))
                .child(row("Description", 27., readonly(props.description.clone().unwrap_or_else(|| spec.description())).into_any_element()))
                .child(div().mt(room(4.)).child(rule()));
        }
        // The component's line drawing (end view and side view), 242 x 105.
        // Live: the drawing is the component's, whatever Head slot says.
        let mut plain = spec.clone();
        plain.params.clear();
        let pv = Preview::of(c, &plain);
        body = body.child(div().pt(noshape_ui::spaced(6.)).h(noshape_ui::spaced(111.)).flex_none().flex().justify_center().child(canvas(|_, _, _| (), move |b, _, window, _| paint_fastener(b, pv, window)).w(noshape_ui::spaced(242.)).h(noshape_ui::spaced(105.))));
        if locked {
            // The edit mode's Save / Cancel stand in for the Insert group.
            return (body.into_any_element(), under);
        }
        let action = if editing {
            // Live 807: one white [Update] button under the preview.
            Self::std_button("std-update", "Update", true)
                .map(|d| crate::ui_script::mark(d, || "button:Update".into()))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_update(cx)))
                .into_any_element()
        } else {
            self.std_insert_buttons(cx)
        };
        let buttons = h_flex().justify_center().child(action);
        if newer {
            return (body.into_any_element(), Some(foot(buttons)));
        }
        (body.child(buttons.pb(noshape_ui::spaced(5.))).into_any_element(), None)
    }

    /// A group with its scroll bar: Classic's is live's, the new look has the thin bar of every list.
    fn std_scrolled(group: Div, id: &'static str, handle: &ScrollHandle, h: f32, cx: &mut Context<Self>) -> Div {
        use gpui_kit::component::scroll::ScrollableElement as _;
        if noshape_ui::floating() { group.vertical_scrollbar(handle) } else { group.child(Self::std_scrollbar(id, handle, h, cx)) }
    }

    /// Live's always-visible thin scrollbar at a group's right (x 535 of the
    /// 300 px panel): ▲, a grey rounded thumb, ▼; nothing while the group
    /// doesn't scroll. Painted from the handle after layout (this frame's
    /// sizes), the arrows scroll a row.
    fn std_scrollbar(id: &'static str, handle: &ScrollHandle, h: f32, cx: &mut Context<Self>) -> AnyElement {
        const ARROW: f32 = 11.0;
        let step = |dy: f32, handle: ScrollHandle| {
            cx.listener(move |_, _: &ClickEvent, _, cx| {
                let y = (f32::from(handle.offset().y) - dy).clamp(-f32::from(handle.max_offset().y), 0.0);
                handle.set_offset(point(px(0.), px(y)));
                cx.notify();
            })
        };
        let paint = handle.clone();
        div()
            .id(id)
            .absolute()
            .top_0()
            .right(noshape_ui::beside_fields(5., 8.))
            .w(noshape_ui::spaced(8.))
            .h(px(h))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, window, _| {
                        let max = f32::from(paint.max_offset().y);
                        if max < 0.5 {
                            return;
                        }
                        let grey = noshape_ui::role::assembly_scroll_arrow();
                        let (x, y) = (b.origin.x, b.origin.y);
                        // An arrow reaches as far to both sides of the bar's middle, the thumb a little less.
                        const MIDDLE: f32 = 4.0;
                        const HALF: f32 = 3.5;
                        const THUMB: f32 = 6.0;
                        let tri = |window: &mut Window, top: f32, up: bool| {
                            let (a, c) = if up { (4.0, 0.0) } else { (0.0, 4.0) };
                            let mut pb = PathBuilder::fill();
                            pb.move_to(point(x + px(MIDDLE - HALF), y + px(top + a)));
                            pb.line_to(point(x + px(MIDDLE + HALF), y + px(top + a)));
                            pb.line_to(point(x + px(MIDDLE), y + px(top + c)));
                            pb.close();
                            if let Ok(path) = pb.build() {
                                window.paint_path(path, grey);
                            }
                        };
                        tri(window, 3.5, true);
                        tri(window, h - 7.5, false);
                        let track = h - 2.0 * ARROW;
                        let thumb = (track * h / (h + max)).max(16.0);
                        let offset = -f32::from(paint.offset().y);
                        let top = ARROW + (track - thumb) * (offset / max).clamp(0.0, 1.0);
                        window.paint_quad(fill(Bounds::new(point(x + px(MIDDLE - THUMB * 0.5), y + px(top)), size(px(THUMB), px(thumb))), noshape_ui::role::assembly_scroll_thumb()).corner_radii(px(THUMB * 0.5)));
                    },
                )
                .size_full(),
            )
            .child(div().id("up").absolute().top_0().left_0().w_full().h(px(ARROW)).on_click(step(-26.5, handle.clone())))
            .child(div().id("down").absolute().bottom_0().left_0().w_full().h(px(ARROW)).on_click(step(26.5, handle.clone())))
            .into_any_element()
    }

    /// Live's Insert button group (141 x 34): Insert | closest | furthest.
    fn std_insert_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        // The replacement picker has no selection to stack on.
        let stack_on = self.std_stack_enabled() && !self.picking_replacement();
        let cell = |id: &'static str, w: f32| div().id(id).w(px(w)).h(noshape_ui::item_height(34.)).flex().items_center().justify_center().bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_control()).map(noshape_ui::pane_button);
        let insert = cell("std-insert", 59.)
            .map(|d| crate::ui_script::mark(d, || "button:Insert".into()))
            .rounded_l(noshape_ui::corner(5.25))
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_well())))
            .child("Insert")
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_insert(Stack::Plain, cx)));
        let insert = crate::ui::with_rich_tooltip(
            "std-insert-tip",
            "Insert and drag to snap",
            "Select holes, or flat faces with holes, and click Insert to fasten a part in each hole. Or click Insert first and drag the part into place.",
            insert,
        );
        let stack = |id: &'static str, icon: &'static str, mode: Stack, last: bool, cx: &mut Context<Self>| {
            cell(id, 42.)
                .ml(noshape_ui::spaced(-1.))
                .when(last, |d| d.rounded_r(noshape_ui::corner(5.25)))
                .child(div().when(!stack_on, |d| d.opacity(noshape_ui::faded(0.4))).child(crate::assets::icon(&icon_path(icon), 20., cx)))
                .when(stack_on, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::surface_well()))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.std_insert(mode, cx))))
        };
        let closest = crate::ui::with_rich_tooltip("std-closest-tip", "Insert closest to selection", "Puts the part right against the flat face you selected. What is already in the hole moves onto it.", stack("std-closest", "stack-closest", Stack::Closest, false, cx));
        let furthest = crate::ui::with_rich_tooltip("std-furthest-tip", "Insert furthest from selection", "Puts the part at the far end of what is already in the holes of the flat face you selected.", stack("std-furthest", "stack-furthest", Stack::Furthest, true, cx));
        h_flex().h(noshape_ui::item_height(34.)).child(insert).child(closest).child(furthest).into_any_element()
    }

    /// Edit standard content (live 807): 300 px, ✓ ✕, the tab's layout
    /// with the hierarchy locked and [Update]; the help ? at the bottom.
    pub(super) fn render_standard_edit_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let waits = self.std_edit_waits(cx);
        let head = noshape_ui::form_header()
            .child(noshape_ui::form_title(div()).child("Edit standard content"))
            .child(div().id("std-edit-ok").debug_selector(|| "std-edit-ok".into()).map(|d| noshape_ui::accept_box(d, waits, false)).when(!waits, |d| d.cursor_pointer()).child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into())).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.std_edit_accept(cx))))
            .child(div().id("std-edit-close").debug_selector(|| "std-edit-close".into()).map(|d| noshape_ui::cancel_box(d, true)).cursor_pointer().child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.std_edit_cancel(cx))));
        let (content, buttons) = self.render_custom_edit(window, cx).unwrap_or_else(|| self.render_standard_content(true, cx));
        v_flex()
            .id("std-edit-panel")
            .when(noshape_ui::floating(), |d| d.min_h_0())
            .occlude()
            .w(noshape_ui::length::pane())
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .text_color(noshape_ui::role::text_primary())
            .child(head)
            .child(div().id("std-edit-room").when(noshape_ui::floating(), |d| d.min_h_0().overflow_y_scroll()).child(content))
            .children(buttons)
            .child(noshape_ui::help_foot(4., false).child(super::props::help_dot("Standard content")))
            .into_any_element()
    }

    /// The pencil: Part number and Description become editable in place.
    pub(super) fn std_props_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let spec = self.std_spec();
        let props = std_props(&spec);
        let number = cx.new(|cx| InputState::new(window, cx).default_value(props.part_number.clone()));
        let description = cx.new(|cx| InputState::new(window, cx).default_value(props.description.clone().unwrap_or_else(|| spec.description())));
        self.ui.std.props_edit = Some((number, description));
        cx.notify();
    }

    /// Save (stored user wide for this configuration) / Cancel.
    fn std_props_done(&mut self, save: bool, cx: &mut Context<Self>) {
        let Some((number, description)) = self.ui.std.props_edit.take() else { return };
        if save {
            let spec = self.std_spec();
            let d = description.read(cx).value().to_string();
            let props = StdProps { part_number: number.read(cx).value().trim().to_string(), description: (d != spec.description()).then_some(d) };
            save_std_props(&spec, props);
        }
        cx.notify();
    }
}

/// A polyline painter (points, closed).
type Stroke<'a> = &'a mut dyn FnMut(&[(f32, f32)], bool);

/// What the preview draws: the family and its forms (`fasteners.fs`).
#[derive(Clone, Copy)]
struct Preview {
    shape: Shape,
    head: i32,
    drive: i32,
    point: i32,
    form: i32,
    /// A dome rather than a flat top (button, pan, round heads).
    dome: bool,
}

impl Preview {
    fn of(c: &standard::Component, spec: &StandardSpec) -> Self {
        let mut form = c.form.clone();
        for p in &c.params {
            if let Some(over) = p.forms.get(spec.param(&p.label)) {
                form.extend(over.iter().map(|(k, v)| (k.clone(), *v)));
            }
        }
        let get = |k: &str| form.get(k).copied().unwrap_or(0.0) as i32;
        let dome = spec.size_row().is_some_and(|s| s.dims.get("rf").copied().unwrap_or(0.0) * 2.0 >= s.dims.get("dk").copied().unwrap_or(f64::MAX) * 0.9);
        Preview { shape: c.shape, head: get("head"), drive: get("drive"), point: get("point"), form: get("form"), dome }
    }
}

/// The component's line drawing in a 242 x 105 box, like live's preview
/// (assembly/70): an end view at the left and a side view at the right,
/// thin dark lines on white, drawn from the component's family and forms.
fn paint_fastener(b: Bounds<Pixels>, pv: Preview, window: &mut Window) {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, TAU};
    let o = b.origin;
    let at = |x: f32, y: f32| o + point(px(x), px(y));
    let color = noshape_ui::role::text_primary();
    let mut stroke = |pts: &[(f32, f32)], closed: bool| {
        let Some(&(x0, y0)) = pts.first() else { return };
        let mut pb = PathBuilder::stroke(noshape_ui::hairline());
        pb.move_to(at(x0, y0));
        for &(x, y) in &pts[1..] {
            pb.line_to(at(x, y));
        }
        if closed {
            pb.line_to(at(x0, y0));
        }
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    };
    let arc = |cx: f32, cy: f32, r: f32, a0: f32, a1: f32| -> Vec<(f32, f32)> {
        let n = (((a1 - a0).abs() / TAU) * 72.0).ceil().max(2.0) as usize;
        (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| (cx + r * a.cos(), cy + r * a.sin())).collect()
    };
    let polygon = |cx: f32, cy: f32, r: f32, n: usize, start: f32| -> Vec<(f32, f32)> { (0..n).map(|k| start + k as f32 * TAU / n as f32).map(|a| (cx + r * a.cos(), cy + r * a.sin())).collect() };
    let circle = |cx: f32, cy: f32, r: f32| arc(cx, cy, r, 0.0, TAU);
    let (ex, ey, r) = (54.0f32, 52.0f32, 32.0f32);
    // Script forms (fasteners.fs).
    let (hex_head, square_head, round_head, countersunk, raised) = (pv.head == 1, pv.head == 2, pv.head == 3, pv.head == 4 || pv.head == 5, pv.head == 5);
    let drive = |stroke: Stroke, rr: f32| match pv.drive {
        1 => stroke(&polygon(ex, ey, rr * 0.42, 6, FRAC_PI_6), true),
        2 => {
            let (w, f) = (rr * 0.14, rr * 0.98);
            stroke(&[(ex - w, ey - f), (ex + w, ey - f), (ex + w, ey + f), (ex - w, ey + f)], true);
        }
        3 | 4 => {
            let (w, f) = (rr * 0.1, rr * 0.4);
            stroke(&[(ex - w, ey - f), (ex + w, ey - f), (ex + w, ey - w), (ex + f, ey - w), (ex + f, ey + w), (ex + w, ey + w), (ex + w, ey + f), (ex - w, ey + f), (ex - w, ey + w), (ex - f, ey + w), (ex - f, ey - w), (ex - w, ey - w)], true);
            if pv.drive == 4 {
                for k in 0..4 {
                    let a = FRAC_PI_4 + k as f32 * FRAC_PI_2;
                    stroke(&[(ex + w * 1.5 * a.cos(), ey + w * 1.5 * a.sin()), (ex + f * 0.7 * a.cos(), ey + f * 0.7 * a.sin())], false);
                }
            }
        }
        5 => {
            let (ra, rb) = (rr * 0.42, rr * 0.3);
            let mut pts = Vec::new();
            for k in 0..6 {
                let a = k as f32 * FRAC_PI_3;
                pts.push((ex + rb * (a - FRAC_PI_6).cos(), ey + rb * (a - FRAC_PI_6).sin()));
                pts.push((ex + ra * a.cos(), ey + ra * a.sin()));
            }
            stroke(&pts, true);
        }
        _ => {}
    };
    // End view.
    match pv.shape {
        Shape::Screw if hex_head || square_head => {
            let n = if hex_head { 6 } else { 4 };
            stroke(&polygon(ex, ey, r, n, if hex_head { 0.0 } else { FRAC_PI_4 }), true);
            stroke(&circle(ex, ey, r * if hex_head { 0.866 } else { 0.707 }), false);
            drive(&mut stroke, r);
        }
        Shape::Screw if pv.head == 0 => {
            stroke(&circle(ex, ey, r * 0.6), false);
            drive(&mut stroke, r * 0.6);
        }
        Shape::Screw | Shape::ShoulderScrew | Shape::SocketShoulderScrew => {
            stroke(&circle(ex, ey, r), false);
            drive(&mut stroke, r);
        }
        Shape::Nut => {
            let n = if pv.form == 1 || pv.form == 6 { 4 } else { 6 };
            stroke(&polygon(ex, ey, r, n, if n == 6 { 0.0 } else { FRAC_PI_4 }), true);
            stroke(&circle(ex, ey, r * if n == 6 { 0.866 } else { 0.707 }), false);
            stroke(&circle(ex, ey, r * 0.45), false);
        }
        Shape::Washer => {
            if pv.form == 7 {
                stroke(&polygon(ex, ey, r, 4, FRAC_PI_4), true);
            } else {
                stroke(&circle(ex, ey, r), false);
            }
            stroke(&circle(ex, ey, r * 0.5), false);
        }
        Shape::Pin | Shape::PemPin => stroke(&circle(ex, ey, r * 0.6), false),
        Shape::Key => stroke(&[(ex - r * 0.5, ey - r * 0.5), (ex + r * 0.5, ey - r * 0.5), (ex + r * 0.5, ey + r * 0.5), (ex - r * 0.5, ey + r * 0.5)], true),
        Shape::RetainingRing => {
            stroke(&arc(ex, ey, r, 0.35, TAU - 0.35), false);
            stroke(&arc(ex, ey, r * 0.75, 0.45, TAU - 0.45), false);
        }
        Shape::ORing => {
            stroke(&circle(ex, ey, r), false);
            stroke(&circle(ex, ey, r * 0.78), false);
        }
        Shape::Standoff | Shape::FlushNut | Shape::PemStandoff | Shape::PemNut => {
            stroke(&polygon(ex, ey, r, 6, 0.0), true);
            stroke(&circle(ex, ey, r * 0.45), false);
        }
    }
    // Side view: the head at the left (x 110), the shank to the right.
    let (sx, end) = (110.0f32, 216.0f32);
    let point = pv.point;
    let shank = |stroke: Stroke, x0: f32, hr: f32| {
        match point {
            1 | 4 => {
                let tip = if point == 4 { 0.0 } else { hr * 0.35 };
                stroke(&[(x0, ey - hr), (end - hr * 0.6, ey - hr), (end, ey - tip), (end, ey + tip), (end - hr * 0.6, ey + hr), (x0, ey + hr)], false);
            }
            3 => {
                let dog = hr * 0.6;
                stroke(&[(x0, ey - hr), (end - 18.0, ey - hr), (end - 18.0 + hr - dog, ey - dog), (end, ey - dog), (end, ey + dog), (end - 18.0 + hr - dog, ey + dog), (end - 18.0, ey + hr), (x0, ey + hr)], false);
            }
            _ => {
                stroke(&[(x0, ey - hr), (end, ey - hr), (end + 3.0, ey - hr + 3.0), (end + 3.0, ey + hr - 3.0), (end, ey + hr), (x0, ey + hr)], false);
                stroke(&[(end, ey - hr), (end, ey + hr)], false);
            }
        }
    };
    match pv.shape {
        Shape::Screw if countersunk => {
            let (hr, x1) = (17.5f32, sx + 18.0);
            stroke(&[(x1, ey - hr), (sx, ey - r), (sx, ey + r), (x1, ey + hr)], false);
            stroke(&[(x1, ey - hr), (x1, ey + hr)], false);
            if raised {
                let pts: Vec<(f32, f32)> = (0..=24).map(|i| -1.0 + 2.0 * i as f32 / 24.0).map(|t| (sx - 6.0 * (1.0 - t * t), ey + r * t)).collect();
                stroke(&pts, false);
            }
            shank(&mut stroke, x1, hr);
        }
        Shape::Screw if hex_head || square_head => {
            let (hr, x1) = (14.0f32, sx + 22.0);
            stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
            if hex_head {
                stroke(&[(sx, ey - r * 0.5), (x1, ey - r * 0.5)], false);
                stroke(&[(sx, ey + r * 0.5), (x1, ey + r * 0.5)], false);
            }
            shank(&mut stroke, x1, hr);
        }
        // A shoulder screw: its round head (the shoulder isn't drawn).
        Shape::ShoulderScrew | Shape::SocketShoulderScrew => {
            let (hr, x1) = (14.0f32, sx + 26.0);
            stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
            shank(&mut stroke, x1, hr);
        }
        Shape::Screw if round_head || pv.head > 5 => {
            let (hr, x1) = (14.0f32, sx + if pv.dome { 16.0 } else { 26.0 });
            if pv.dome {
                // The dome: an arc through the head's top corners.
                let rr = (r * r + 16.0 * 16.0) / 32.0;
                let a = (r / rr).asin();
                let pts: Vec<(f32, f32)> = (0..=24).map(|i| -a + 2.0 * a * i as f32 / 24.0).map(|t| (x1 - rr * t.cos() + (rr - 16.0), ey + rr * t.sin())).collect();
                stroke(&pts, false);
                stroke(&[(x1, ey - r), (x1, ey + r)], false);
            } else {
                stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
            }
            shank(&mut stroke, x1, hr);
        }
        Shape::Screw | Shape::Pin | Shape::PemPin => {
            let hr = 19.0f32;
            stroke(&[(sx + 3.0, ey - hr), (sx, ey - hr + 3.0), (sx, ey + hr - 3.0), (sx + 3.0, ey + hr)], false);
            stroke(&[(sx + 3.0, ey - hr), (sx + 3.0, ey + hr)], false);
            shank(&mut stroke, sx + 3.0, hr);
        }
        Shape::Nut => {
            let x1 = sx + 30.0;
            stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
            if pv.form != 1 && pv.form != 6 {
                stroke(&[(sx, ey - r * 0.5), (x1, ey - r * 0.5)], false);
                stroke(&[(sx, ey + r * 0.5), (x1, ey + r * 0.5)], false);
            }
        }
        Shape::Washer | Shape::RetainingRing => {
            let x1 = sx + 8.0;
            stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
        }
        Shape::Key => {
            let (x1, h) = (end, 16.0f32);
            stroke(&[(sx + h, ey - h), (x1 - h, ey - h)], false);
            stroke(&[(sx + h, ey + h), (x1 - h, ey + h)], false);
            stroke(&arc(sx + h, ey, h, FRAC_PI_2, 3.0 * FRAC_PI_2), false);
            stroke(&arc(x1 - h, ey, h, -FRAC_PI_2, FRAC_PI_2), false);
        }
        Shape::ORing => {
            stroke(&circle(sx + 8.0, ey - r + 8.0, 8.0), false);
            stroke(&circle(sx + 8.0, ey + r - 8.0, 8.0), false);
            stroke(&[(sx + 8.0, ey - r), (sx + 8.0, ey - r + 16.0)], false);
        }
        // The hex collar, then the body.
        Shape::Standoff | Shape::FlushNut | Shape::PemStandoff | Shape::PemNut => {
            let (hr, x1) = (r * 0.85, sx + 8.0);
            stroke(&[(sx, ey - r), (x1, ey - r), (x1, ey + r), (sx, ey + r)], true);
            stroke(&[(x1, ey - hr), (end, ey - hr), (end, ey + hr), (x1, ey + hr)], false);
        }
    }
}

/// Nuts and washers stack: they have a second connector on their top face.
/// Company/user wide properties of a standard content configuration (the Part number pencil, live skb/800): the
/// store is ops' (assembly_standard_properties sets them too).
pub use noshape_ops::standard_props::{StdProps, save_std_props, std_props};

/// The Standard content tab's text as live's recorder reads it (live asm-standard-content-edit-instance): its heading,
/// the rows' labels in `render_standard_content`'s order (a plain row's value too), the part number and description
/// when set, then Insert. Select values aren't text to the recorder.
pub(super) fn standard_panel_text(spec: &StandardSpec) -> Vec<String> {
    let mut out: Vec<String> = ["Standard content", "Standard", "Category", "Class", "Component"].map(String::from).to_vec();
    let Some(c) = standard::component(spec) else { return out };
    out.push(c.size_label().to_string());
    // A checkbox reads as its label and its box ("[x] Head slot").
    for p in &c.params {
        out.push(p.label.clone());
        if p.checkbox {
            out.push(format!("{} {}", if spec.param(&p.label) == "checked" { "[x]" } else { "[ ]" }, p.label));
        }
    }
    if let Some(size) = spec.size_row()
        && c.shape.has_length()
        && !c.lengths(size).is_empty()
    {
        out.push(c.length_label().to_string());
        if !c.thread_lengths(size, spec.length.as_deref().unwrap_or_default()).is_empty() {
            out.push("Thread length".into());
        }
    }
    if let Some(hole) = spec.size_row().and_then(|s| s.hole_size.as_deref()) {
        out.extend(["Hole size".to_string(), hole.to_string()]);
    }
    if let Some(rec) = c.recommended(spec.material()) {
        out.extend(["Recommended sheet material".to_string(), rec.to_string()]);
    }
    out.extend(["Material", "Finish", "Part number"].map(String::from));
    let props = std_props(spec);
    if !props.part_number.is_empty() {
        out.push(props.part_number.clone());
    }
    out.push("Description".into());
    out.push(props.description.unwrap_or_else(|| spec.description()));
    out.push("Insert".into());
    out
}

