//! Named positions (live assembly/105–107, 150–161, dom/panel-named-
//! positions-*.txt, dom/assembly-named-position-editing.txt): the 712 px
//! right pane with a table (frozen Name column, one value column per
//! driving mate degree of freedom under its mate's name), an italic "Name"
//! add row, the blue info box while nothing drives the positions, and the
//! footer's "Add named position". Editing a position shows the yellow
//! "Editing <name> [Done]" banner and leaves only Undo / Redo in the
//! toolbar; "Edit named position driver mate…" (mate menu) opens the
//! "Driving mate selector" dialog.

use noshape_model::drawing::{AssemblyViewList, ListChange};
use super::*;
use gpui_kit::component::input::InputEvent;
use noshape_ui::{CellKey, CellTyped};

/// "Driving mate selector": mates listed, their degrees of freedom checked.
#[derive(Clone)]
pub struct NpDriver {
    pub mates: Vec<MateId>,
    pub checked: Vec<(MateId, u8)>,
    pub expanded: HashSet<MateId>,
    /// Opened from a mate's menu with no position yet: "Named position 1" made for it, an undo step once the
    /// selector closes (live asm-mate-menu-edit-driver-mate).
    pub first: bool,
}

/// A table cell being typed in: (row, column) — column 0 is the name.
pub struct NpCell {
    pub row: usize,
    pub col: usize,
    pub input: Entity<InputState>,
    _sub: Subscription,
}

/// The selected cell while `focus` has the keyboard: the columns are the name, the driving values, the subassemblies.
pub struct NpSelected {
    pub row: usize,
    pub col: usize,
    focus: FocusHandle,
    /// Where it was drawn, for a subassembly's list opened with a key.
    place: Rc<std::cell::Cell<Bounds<Pixels>>>,
}

/// The value it gives a mate's degree of freedom, 0 until it has one.
fn driven_value(np: &NamedPosition, mate: MateId, ix: u8) -> f64 {
    np.mate_values.iter().find(|(m, _)| *m == mate).map_or(0., |(_, v)| v[ix as usize])
}

/// The value indices a mate type can drive (0 = Rz, 1..3 = Tx / Ty / Tz).
pub(super) fn driven_dofs(t: MateType) -> &'static [u8] {
    match t {
        MateType::Revolute => &[0],
        MateType::Slider => &[3],
        MateType::Cylindrical => &[3, 0],
        MateType::PinSlot => &[1, 0],
        MateType::Planar => &[1, 2, 0],
        MateType::Parallel => &[1, 2, 3, 0],
        _ => &[],
    }
}

/// Column / checkbox label of a degree of freedom: "⟳ - z", "↔ - x".
/// A driven DOF's row in the Driving mate selector: its icon, then "- Z" (live assembly/105).
pub(super) fn driver_dof(ix: u8) -> (&'static str, &'static str) {
    match ix {
        0 => ("⟳", "- Z"),
        1 => ("↔", "- X"),
        2 => ("↔", "- Y"),
        _ => ("↔", "- Z"),
    }
}

/// A driven DOF as the "added to named positions" bubble names it (live extras-1118: "Revolute 1 Rz").
fn driver_short(ix: u8) -> &'static str {
    match ix {
        0 => "Rz",
        1 => "Tx",
        2 => "Ty",
        _ => "Tz",
    }
}

fn dof_label(ix: u8) -> &'static str {
    match ix {
        0 => "⟳ - z",
        1 => "↔ - x",
        2 => "↔ - y",
        _ => "↔ - z",
    }
}

impl AssemblyView {
    fn units_now(&self, cx: &App) -> noshape_units::UnitPrefs {
        self.doc.read(cx).session.doc.settings.units
    }

    /// A stored value as the table shows it ("0 deg", "12.5 mm").
    fn np_value_text(&self, v: f64, ix: u8, cx: &App) -> String {
        let units = self.units_now(cx);
        if ix == 0 {
            // Onshape's tables write angles as "90 deg".
            return format!("{} deg", noshape_units::format_number(v.to_degrees(), units.angle_precision));
        }
        noshape_units::format_quantity(noshape_units::Quantity::new(v, noshape_units::Dim::LENGTH), &units)
    }

    /// Footer "Add named position": a new row capturing the current state,
    /// then editing mode for it (no dialog).
    pub(super) fn add_named_position_row(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let n = asm.named_positions.len();
        let name = name.unwrap_or_else(|| {
            let mut k = n + 1;
            while asm.named_positions.iter().any(|p| p.name == format!("Named position {k}")) {
                k += 1;
            }
            format!("Named position {k}")
        });
        let np = NamedPosition { name: name.clone(), key: None, placements: self.result.solved.placements.clone(), mate_values: self.result.named_position_values(asm), sub_positions: Vec::new() };
        self.edit(&format!("Insert : {name}"), cx, |a| a.insert_named_position(usize::MAX, np));
        self.panel = Some(SidePanel::Positions);
        // Live (asm-named-position-apply): the new position is being edited, not applied (its menu keeps Apply).
        self.ui.np_editing = Some(n);
        cx.notify();
    }

    /// Done in the editing banner: the position keeps the current state.
    pub(super) fn finish_np_editing(&mut self, cx: &mut Context<Self>) {
        let Some(i) = self.ui.np_editing.take() else { return };
        self.close_np_driver(cx);
        self.store_np_state(i, cx);
        cx.notify();
    }

    /// Store the current placements and mate values in position `i`.
    fn store_np_state(&mut self, i: usize, cx: &mut Context<Self>) {
        let placements = self.result.solved.placements.clone();
        let Some(asm) = self.assembly(cx) else { return };
        let values = self.result.named_position_values(asm);
        let name = asm.named_positions.get(i).map(|n| n.name.clone()).unwrap_or_default();
        self.edit(&format!("Update named position : {name}"), cx, |a| {
            if let Some(np) = a.named_positions.get_mut(i) {
                np.placements = placements;
                np.mate_values = values;
            }
        });
    }

    /// Mate menu › Edit named position driver mate…: editing mode (a first
    /// position is created when there is none) and the Driving mate
    /// selector with the mate expanded.
    pub(super) fn open_np_driver(&mut self, mate: MateId, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let mut mates: Vec<MateId> = Vec::new();
        for (m, _) in &asm.position_drivers {
            if !mates.contains(m) {
                mates.push(*m);
            }
        }
        if !mates.contains(&mate) {
            mates.push(mate);
        }
        let checked = asm.position_drivers.clone();
        // Live asm-mate-menu-edit-driver-mate: with no position yet, "Named position 1" comes at once, being edited,
        // no undo step until the selector closes.
        let first = asm.named_positions.is_empty();
        if first {
            let np = NamedPosition { name: "Named position 1".into(), key: None, placements: self.result.solved.placements.clone(), mate_values: self.result.named_position_values(asm), sub_positions: Vec::new() };
            self.edit_not_undoable("Insert : Named position 1", cx, |a| a.named_positions.push(np));
            self.ui.np_editing = Some(0);
        } else if self.ui.np_editing.is_none() {
            self.ui.np_editing = Some(self.ui.np_applied.unwrap_or(0));
        }
        self.panel = Some(SidePanel::Positions);
        self.ui.np_driver = Some(NpDriver { mates, checked, expanded: [mate].into_iter().collect(), first });
        cx.notify();
    }

    /// The Driving mate selector closes (✓, ✕, Esc): a first position it made becomes its undo step, no longer
    /// edited (live asm-mate-menu-edit-driver-mate: Undo on, the panel's info box, no banner).
    pub(super) fn close_np_driver(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.ui.np_driver.take() else { return };
        if d.first
            && let Some(np) = self.assembly(cx).and_then(|a| a.named_positions.first().cloned())
        {
            let name = np.name.clone();
            self.edit_not_undoable("Insert : Named position 1", cx, |a| _ = a.named_positions.remove(0));
            self.edit(&format!("Insert : {name}"), cx, |a| a.named_positions.insert(0, np));
            self.ui.np_editing = None;
        }
        cx.notify();
    }

    /// A DOF ticked or unticked in the selector applies at once (live extras-1118 n0/n1): the first tick of a
    /// document makes "Named position 1" and edits it, and a tick says "<mate> Rz added to named positions" in the
    /// blue bubble. The ✓ only closes the selector.
    pub(super) fn toggle_np_driver(&mut self, m: MateId, ix: u8, cx: &mut Context<Self>) {
        let Some(d) = &mut self.ui.np_driver else { return };
        let added = match d.checked.iter().position(|x| *x == (m, ix)) {
            Some(k) => {
                d.checked.remove(k);
                false
            }
            None => {
                d.checked.push((m, ix));
                true
            }
        };
        self.commit_np_drivers(cx);
        if !added {
            return;
        }
        let Some(asm) = self.assembly(cx) else { return };
        let mate = asm.mate(m).map(|x| x.name.clone()).unwrap_or_default();
        if asm.named_positions.is_empty() {
            self.add_named_position_row(None, cx);
        }
        self.np_bubble(format!("{mate} {} added to named positions", driver_short(ix)), true, 4400, cx);
        cx.notify();
    }

    pub(super) fn accept_np_driver(&mut self, cx: &mut Context<Self>) {
        self.commit_np_drivers(cx);
        self.close_np_driver(cx);
    }

    /// The selector's ticks as the assembly's position drivers (an undo step when they change).
    fn commit_np_drivers(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.ui.np_driver.clone() else { return };
        // Keep the mates' order, each mate's DOFs in their own order.
        let mut drivers: Vec<(MateId, u8)> = Vec::new();
        for m in &d.mates {
            let t = self.assembly(cx).and_then(|a| a.mate(*m).map(|x| x.mate_type));
            for ix in t.map(driven_dofs).unwrap_or(&[]) {
                if d.checked.contains(&(*m, *ix)) {
                    drivers.push((*m, *ix));
                }
            }
        }
        if self.assembly(cx).is_some_and(|a| a.position_drivers == drivers) {
            return;
        }
        self.edit("Driving mate selector", cx, |a| a.position_drivers = drivers);
    }

    /// Apply a position: its driving values are imposed (the other mates
    /// stay as they are); toast "<name> is applied." (or `named_position_warning`) and the row turns blue.
    pub(super) fn apply_np(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let Some(np) = asm.named_positions.get(i).cloned() else { return };
        let drivers = asm.position_drivers.clone();
        let hold: Vec<(MateId, usize, f64)> = drivers.iter().filter_map(|(m, ix)| np.mate_values.iter().find(|(x, _)| x == m).map(|(_, v)| (*m, *ix as usize, v[*ix as usize]))).collect();
        let solved = if hold.is_empty() {
            self.result.prepared.solve_named_position(&np)
        } else {
            let mut start: HashMap<InstanceId, Placement> = self.result.solved.placements.iter().cloned().collect();
            for (id, p) in &np.placements {
                start.insert(*id, *p);
            }
            self.result.prepared.solve(&SolveOptions { start: Some(start), hold_values: hold, ..Default::default() })
        };
        let warning = noshape_ops::assembly::named_position_warning(asm, &self.result, &np, &solved);
        self.apply_solved(solved, cx);
        self.edit(&format!("Apply named position : {}", np.name), cx, |a| noshape_ops::assembly::lock_subs_to(a, i));
        self.ui.np_applied = Some(i);
        match warning {
            Some(w) => self.message = Some((true, w.into())),
            None => self.np_toast(format!("{} is applied.", np.name), 4400, cx),
        }
        cx.notify();
    }

    /// Instance menu "Add to named positions…" (live 2027): the subassembly becomes a column of the table, the panel
    /// opens with the green toast; with no position yet, "Named position 1" is made and edited (the yellow banner).
    pub(super) fn add_to_named_positions(&mut self, id: InstanceId, cx: &mut Context<Self>) {
        let Some(mut asm) = self.assembly(cx).cloned() else { return };
        let (toast, made) = match noshape_ops::assembly::add_to_named_positions(&mut asm, id, &self.result) {
            Ok(x) => x,
            Err(e) => {
                self.message = Some((true, e));
                cx.notify();
                return;
            }
        };
        let (subs, positions) = (asm.position_subs, asm.named_positions);
        let name = toast.trim_end_matches(" added to named positions").to_string();
        self.edit(&format!("Add to named positions : {name}"), cx, move |a| {
            a.position_subs = subs;
            a.named_positions = positions;
        });
        self.panel = Some(SidePanel::Positions);
        if let Some(i) = made {
            self.ui.np_editing = Some(i);
            self.ui.np_applied = Some(i);
        }
        self.np_toast(toast, 4400, cx);
        cx.notify();
    }

    /// The named positions of subassembly instance `id`'s own assembly (a column's Position list): what a lock holds of
    /// each, and its name.
    pub(super) fn sub_named_positions(&self, id: InstanceId, cx: &App) -> Vec<(String, String)> {
        self.assembly(cx).and_then(|a| a.instance(id)).and_then(|i| self.lock_positions(i, cx)).unwrap_or_default()
    }

    /// A Position cell: the subassembly's named positions to pick from.
    fn open_sub_position_menu(&mut self, row: usize, sub: InstanceId, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let entries: Vec<MenuEntry> = self
            .sub_named_positions(sub, cx)
            .into_iter()
            .map(|(key, n)| {
                MenuEntry::Item {
                    label: n,
                    icon: None,
                    disabled: false,
                    act: std::rc::Rc::new(move |t: &mut AssemblyView, _: &mut Window, cx: &mut Context<AssemblyView>| {
                        let key = key.clone();
                        t.edit("Named position value", cx, move |a| noshape_ops::assembly::set_sub_position(a, row, sub, key));
                    }),
                }
            })
            .collect();
        let view = cx.entity();
        let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_menu(m, entries, view, window, cx));
        crate::os_menu::open(at, menu, window, cx);
    }

    /// A named position's green toast; it goes by itself (live 1671: Apply
    /// after ≈4.4 s, Update ≈3.9 s), ✕ closes it sooner.
    fn np_toast(&mut self, text: String, ms: u64, cx: &mut Context<Self>) {
        self.np_bubble(text, false, ms, cx);
    }

    /// [`Self::np_toast`], blue (`info`) or green.
    fn np_bubble(&mut self, text: String, info: bool, ms: u64, cx: &mut Context<Self>) {
        self.ui.np_toast = Some(text.clone());
        self.ui.np_toast_info = info;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(ms)).await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                if this.ui.np_toast.as_ref() == Some(&text) {
                    this.ui.np_toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn duplicate_np(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(asm) = self.assembly(cx) else { return };
        let Some(mut np) = asm.named_positions.get(i).cloned() else { return };
        let source = np.name.clone();
        np.name = noshape_ops::assembly::duplicate_position_name(asm, &np.name);
        let name = np.name.clone();
        self.edit_view_list(&format!("Duplicate named position : {name}"), AssemblyViewList::NamedPositions, ListChange::Inserted(i + 1), cx, |a| a.insert_named_position(i + 1, np));
        self.np_toast(format!("{source} has been duplicated"), 4400, cx);
    }

    fn move_np(&mut self, i: usize, down: bool, cx: &mut Context<Self>) {
        let j = if down { i + 1 } else { i.wrapping_sub(1) };
        let Some(count) = self.assembly(cx).map(|a| a.named_positions.len()) else { return };
        if i >= count || j >= count {
            return;
        }
        self.edit_view_list(if down { "Move down" } else { "Move up" }, AssemblyViewList::NamedPositions, ListChange::Swapped(i, j), cx, |a| a.named_positions.swap(i, j));
        for slot in [&mut self.ui.np_applied, &mut self.ui.np_editing] {
            if *slot == Some(i) {
                *slot = Some(j);
            } else if *slot == Some(j) {
                *slot = Some(i);
            }
        }
    }

    fn delete_np(&mut self, i: usize, cx: &mut Context<Self>) {
        let name = self.assembly(cx).and_then(|a| a.named_positions.get(i).map(|n| n.name.clone())).unwrap_or_default();
        self.edit_view_list(&format!("Delete named position : {name}"), AssemblyViewList::NamedPositions, ListChange::Removed(i), cx, |a| {
            if i < a.named_positions.len() {
                a.named_positions.remove(i);
            }
        });
        for slot in [&mut self.ui.np_applied, &mut self.ui.np_editing] {
            *slot = match *slot {
                Some(k) if k == i => None,
                Some(k) if k > i => Some(k - 1),
                s => s,
            };
        }
    }

    /// Start typing in a cell (blue 2 px frame): column 0 renames, the
    /// others set a driving value (row `len` = the "Name" add row).
    pub(super) fn edit_np_cell(&mut self, row: usize, col: usize, current: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(current));
        input.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.hold_np_input(row, col, input, window, cx);
    }

    /// A key typed on the selected cell starts its edit, the caret after it.
    fn type_into_np_cell(&mut self, row: usize, col: usize, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx));
        input.update(cx, |s, cx| {
            let end = text.len();
            s.set_value(text, window, cx);
            s.focus(window, cx);
            s.set_selected_range(end..end, cx);
        });
        self.hold_np_input(row, col, input, window, cx);
    }

    pub(super) fn select_np_cell(&mut self, row: usize, col: usize, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.ui.np_selected = Some(NpSelected { row, col, focus, place: Rc::default() });
        cx.notify();
    }

    fn np_selected(&self, window: &Window) -> Option<&NpSelected> {
        self.ui.np_selected.as_ref().filter(|c| c.focus.is_focused(window))
    }

    /// True when a named position's cell, selected or edited, took the key.
    pub(super) fn np_cell_key(&mut self, key: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.panel != Some(SidePanel::Positions) || crate::os_menu::is_open(cx) {
            return false;
        }
        let edited = self.ui.np_cell.as_ref().filter(|c| c.input.read(cx).focus_handle(cx).is_focused(window)).map(|c| (c.row, c.col));
        if let Some(at) = edited {
            return self.edited_np_cell_key(at, key, window, cx);
        }
        let Some((row, col)) = self.np_selected(window).map(|c| (c.row, c.col)) else { return false };
        if let Some(step) = CellKey::of(key) {
            return self.np_cell_step((row, col), step, window, cx);
        }
        let Some(typed) = CellTyped::of(key) else { return false };
        let Some(asm) = self.assembly(cx) else { return false };
        let sub = col.checked_sub(1 + asm.position_drivers.len()).and_then(|k| asm.position_subs.get(k)).copied();
        match (typed, sub) {
            (CellTyped::Edit, None) => {
                let text = self.np_cell_text(row, col, cx);
                self.edit_np_cell(row, col, text, window, cx);
            }
            (CellTyped::Text(text), None) => self.type_into_np_cell(row, col, text, window, cx),
            (CellTyped::Edit, Some(sub)) => {
                let at = self.ui.np_selected.as_ref().map(|c| c.place.get().bottom_left()).unwrap_or_default();
                self.open_sub_position_menu(row, sub, at, window, cx);
            }
            (CellTyped::Text(_), Some(_)) | (CellTyped::Nothing, _) => {}
        }
        true
    }

    /// Tab and Shift+Tab commit the edit and go on, Escape takes its text back and selects the cell.
    fn edited_np_cell_key(&mut self, at: (usize, usize), key: &gpui_kit::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match CellKey::of(key) {
            Some(step @ (CellKey::Next | CellKey::Back)) => {
                self.commit_np_cell(cx);
                self.np_cell_step(at, step, window, cx)
            }
            None if key.key == "escape" && key.modifiers.number_of_modifiers() == 0 => {
                self.ui.np_cell = None;
                self.select_np_cell(at.0, at.1, window, cx);
                true
            }
            _ => false,
        }
    }

    fn np_cell_step(&mut self, at: (usize, usize), key: CellKey, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(asm) = self.assembly(cx) else { return false };
        let (row, col) = key.from(at, asm.named_positions.len(), 1 + asm.position_drivers.len() + asm.position_subs.len());
        self.select_np_cell(row, col, window, cx);
        true
    }

    /// What a typed cell shows; nothing in the empty last row.
    fn np_cell_text(&self, row: usize, col: usize, cx: &App) -> String {
        let Some(asm) = self.assembly(cx) else { return String::new() };
        let Some(np) = asm.named_positions.get(row) else { return String::new() };
        let Some((mate, ix)) = col.checked_sub(1).and_then(|c| asm.position_drivers.get(c)) else { return np.name.clone() };
        self.np_value_text(driven_value(np, *mate, *ix), *ix, cx)
    }

    fn hold_np_input(&mut self, row: usize, col: usize, input: Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => {
                let adds = this.assembly(cx).is_none_or(|asm| row >= asm.named_positions.len());
                this.commit_np_cell(cx);
                if adds || !this.np_cell_step((row, col), CellKey::Entered, window, cx) {
                    window.focus(&this.focus, cx);
                }
            }
            InputEvent::Blur => this.commit_np_cell(cx),
            _ => {}
        });
        self.ui.np_cell = Some(NpCell { row, col, input, _sub: sub });
        cx.notify();
    }

    pub(super) fn commit_np_cell(&mut self, cx: &mut Context<Self>) {
        let Some(c) = self.ui.np_cell.take() else { return };
        let text = c.input.read(cx).value().trim().to_string();
        let Some(asm) = self.assembly(cx) else { return };
        let n = asm.named_positions.len();
        if c.col == 0 {
            if text.is_empty() {
                cx.notify();
                return;
            }
            if c.row >= n {
                self.add_named_position_row(Some(text), cx);
            } else {
                self.edit(&format!("Rename named position : {text}"), cx, |a| {
                    if let Some(np) = a.named_positions.get_mut(c.row) {
                        np.rename(text.clone());
                    }
                });
            }
            cx.notify();
            return;
        }
        let Some((mate, ix)) = asm.position_drivers.get(c.col - 1).copied() else { return };
        let dim = if ix == 0 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let units = self.units_now(cx);
        let Ok(q) = noshape_units::evaluate_as(&text, dim, &units, &noshape_units::EmptyScope) else {
            cx.notify();
            return;
        };
        let current = self.result.solved.mate_values.get(&mate).copied().unwrap_or_default();
        // Typing in the position being edited moves the assembly there
        // (the edit below stores the solved placements with the value).
        if self.ui.np_editing == Some(c.row) {
            let solved = self.result.prepared.solve(&SolveOptions { hold_values: vec![(mate, ix as usize, q.value)], ..Default::default() });
            self.apply_solved(solved, cx);
        }
        self.edit("Named position value", cx, |a| {
            if let Some(np) = a.named_positions.get_mut(c.row) {
                match np.mate_values.iter_mut().find(|(m, _)| *m == mate) {
                    Some((_, v)) => v[ix as usize] = q.value,
                    None => {
                        let mut v = current;
                        v[ix as usize] = q.value;
                        np.mate_values.push((mate, v));
                    }
                }
            }
        });
        cx.notify();
    }

    pub(super) fn np_row_menu(&self, i: usize, name: String) -> Vec<MenuEntry> {
        let n = self.ui.np_count;
        let mut m = Vec::new();
        if self.ui.np_applied != Some(i) {
            m.push(item("Apply named position", move |t, _, cx| t.apply_np(i, cx)));
        }
        m.push(item("Edit named position", move |t, _, cx| {
            t.apply_np(i, cx);
            t.ui.np_toast = None;
            t.ui.np_editing = Some(i);
            cx.notify();
        }));
        m.push(item("Duplicate named position", move |t, _, cx| t.duplicate_np(i, cx)));
        m.push(item("Update named position", move |t, _, cx| {
            t.store_np_state(i, cx);
            // Live 1671: "<name> has been updated" (no period).
            let name = t.assembly(cx).and_then(|a| a.named_positions.get(i)).map(|n| n.name.clone()).unwrap_or_default();
            t.np_toast(format!("{name} has been updated"), 3900, cx);
        }));
        if i + 1 < n {
            m.push(item("Move down", move |t, _, cx| t.move_np(i, true, cx)));
        }
        if i > 0 {
            m.push(item("Move up", move |t, _, cx| t.move_np(i, false, cx)));
        }
        m.push(item(format!("Delete {name}"), move |t, _, cx| t.delete_np(i, cx)));
        m
    }

    // ------------------------------------------------------------ rendering

    /// The 712 px Named positions pane.
    pub(super) fn render_np_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(asm) = self.assembly(cx).cloned() else { return div().into_any_element() };
        self.ui.np_count = asm.named_positions.len();
        let border = noshape_ui::rule(noshape_ui::role::border_control());
        let head_bg = noshape_ui::role::surface_band();
        let cell = |w: f32| div().w(px(w)).h(noshape_ui::md(34.)).flex_none().flex().items_center().px(noshape_ui::field_side(6.)).border_r_1().border_b_1().border_color(border).text_size(noshape_ui::text_step(14.));
        let drivers = asm.position_drivers.clone();
        let subs = asm.position_subs.clone();
        let two_level = !drivers.is_empty() || !subs.is_empty();
        // Column widths: live's grips (`ui::col_grip`, 140 px until dragged).
        const T: &str = "named-positions";
        let name_w = crate::ui::col_w(T, "name", 140.);
        let dof_key = |m: &MateId, ix: &u8| format!("{m:?}-{ix}");
        let dof_w: Vec<f32> = drivers.iter().map(|(m, ix)| crate::ui::col_w(T, &dof_key(m, ix), 140.)).collect();
        let sub_key = |s: &InstanceId| format!("sub-{}", s.0);
        let sub_w: Vec<f32> = subs.iter().map(|s| crate::ui::col_w(T, &sub_key(s), 140.)).collect();
        let wide = noshape_ui::WideTable::new("np-table", window, cx);
        let widths: Vec<f32> = [name_w].iter().chain(&dof_w).chain(&sub_w).copied().collect();
        let selected = self.np_selected(window).map(|c| (c.row, c.col, c.focus.clone(), c.place.clone()));
        let at = self.ui.np_cell.as_ref().map(|c| (c.row, c.col)).or(selected.as_ref().map(|(row, col, ..)| (*row, *col)));
        wide.show(at.map(|(row, col)| (row.to_string(), col)), &widths, noshape_ui::CellInView::Edge);
        let framed = move |cell: Stateful<Div>, row: usize, col: usize| {
            let Some((.., focus, place)) = selected.as_ref().filter(|(r, c, ..)| (*r, *c) == (row, col)) else { return cell };
            // An "Input" context: the assembly's single-key shortcuts stay quiet on a table's cell.
            let cell = cell.relative().key_context("Input").track_focus(focus).debug_selector(|| "np-selected".into());
            let place = place.clone();
            let cell = cell.child(canvas(move |bounds, _, _| place.set(bounds), |_, _, _, _| {}).absolute().inset_0());
            noshape_ui::cell_frame(cell, |d| d.child(div().absolute().inset_0().border(noshape_ui::strong_line()).border_color(noshape_ui::role::accent_fill())))
        };
        // Header: Name (spanning both levels) + mate name over DOF label.
        let mut head = h_flex().items_start().border_l_1().border_color(border).bg(head_bg).font_weight(noshape_ui::bold());
        // Live 155 (qa5 NP2): with drivers, "Name" sits in the lower row of a
        // #eaeaea cell; the mate and degree-of-freedom cells are #d7d7d7.
        let driver_bg = noshape_ui::role::border_subtle();
        head = head.child(wide.held(
            cell(name_w)
                .relative()
                .h(noshape_ui::md(34.) * if two_level { 2. } else { 1. })
                .justify_center()
                .map(noshape_ui::column_title)
                .when(two_level, |d| d.items_end().pb(noshape_ui::spaced(6.)))
                .bg(head_bg)
                .debug_selector(|| "np-head-name".into())
                .child("Name")
                .child(crate::ui::col_grip(T, "name", 140.)),
        ));
        let mut columns = h_flex().items_start();
        let mut i = 0;
        while i < drivers.len() {
            let m = drivers[i].0;
            let span = drivers[i..].iter().take_while(|(x, _)| *x == m).count();
            let mname = asm.mate(m).map(|x| x.name.clone()).unwrap_or_default();
            let mut sub = h_flex();
            for (k, (m, ix)) in drivers[i..i + span].iter().enumerate() {
                sub = sub.child(cell(dof_w[i + k]).relative().debug_selector(move || format!("np-head-{}", i + k)).justify_center().bg(driver_bg).child(dof_label(*ix)).child(crate::ui::col_grip(T, &dof_key(m, ix), 140.)));
            }
            columns = columns.child(v_flex().child(cell(dof_w[i..i + span].iter().sum()).justify_center().bg(driver_bg).child(mname)).child(sub));
            i += span;
        }
        // Live 2027: a subassembly column, its instance's name over "Position".
        for (k, s) in subs.iter().enumerate() {
            let iname = asm.instance(*s).map(|x| x.name.clone()).unwrap_or_default();
            columns = columns.child(v_flex().child(cell(sub_w[k]).justify_center().bg(driver_bg).child(div().truncate().child(iname))).child(cell(sub_w[k]).relative().justify_center().bg(driver_bg).child("Position").child(crate::ui::col_grip(T, &sub_key(s), 140.))));
        }
        head = head.child(wide.passing(columns, name_w));
        let editing_cell = |row: usize, col: usize| self.ui.np_cell.as_ref().filter(|c| c.row == row && c.col == col).map(|c| c.input.clone());
        let mut rows = v_flex().border_l_1().border_color(border);
        for (r, np) in asm.named_positions.iter().enumerate() {
            let applied = self.ui.np_applied == Some(r);
            let view = cx.entity();
            let name = np.name.clone();
            let name_cell = match editing_cell(r, 0) {
                Some(st) => gpui_kit::base::input::input_frame(noshape_ui::cell_editor(cell(name_w), true, noshape_ui::role::accent_fill()).px(noshape_ui::spaced(1.)).child(Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::spaced(3.))).into_any_element()).into_any_element(),
                None => {
                    let shown = cell(name_w)
                        .relative()
                        .when(applied, |d| d.text_color(noshape_ui::role::accent_fill()).child(noshape_ui::row_in_use(2., noshape_ui::role::accent_fill())))
                        .child(div().truncate().child(crate::ui::user_text(name.clone())))
                        .id(SharedString::from(format!("np-name-{r}")))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.select_np_cell(r, 0, window, cx)));
                    framed(shown, r, 0).into_any_element()
                }
            };
            let mut row = h_flex().child(wide.held(name_cell));
            let mut values = h_flex();
            for (c, (m, ix)) in drivers.iter().enumerate() {
                values = values.child(match editing_cell(r, c + 1) {
                    Some(st) => gpui_kit::base::input::input_frame(noshape_ui::cell_editor(cell(dof_w[c]), true, noshape_ui::role::accent_fill()).px(noshape_ui::spaced(1.)).child(Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::spaced(3.))).into_any_element()).into_any_element(),
                    None => {
                        let shown = cell(dof_w[c])
                            .id(SharedString::from(format!("np-v-{r}-{c}")))
                            .child(self.np_value_text(driven_value(np, *m, *ix), *ix, cx))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.select_np_cell(r, c + 1, window, cx)));
                        framed(shown, r, c + 1).into_any_element()
                    }
                });
            }
            // A subassembly's Position: one of its named positions; none yet is pink with a red outline.
            for (k, s) in subs.iter().enumerate() {
                let s = *s;
                let picked = np.sub_positions.iter().find(|(x, _)| *x == s).map(|(_, key)| self.sub_named_positions(s, cx).into_iter().find(|(k, _)| k == key).map_or_else(|| key.clone(), |(_, n)| n));
                let required = picked.is_none();
                let shown = cell(sub_w[k])
                    .id(SharedString::from(format!("np-sub-{r}-{k}")))
                    .when(required, |d| d.bg(noshape_ui::role::danger_soft()).border_1().border_color(noshape_ui::role::form_error()).tooltip(crate::ui::tooltip("Position is required.")))
                    .child(div().truncate().child(picked.unwrap_or_default()))
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.open_sub_position_menu(r, s, ev.position(), window, cx)));
                values = values.child(framed(shown, r, 1 + drivers.len() + k));
            }
            row = row.child(wide.passing(values, name_w));
            let target = format!("panel_row:{name}");
            let entries = self.np_row_menu(r, name);
            rows = rows.child(div().id(SharedString::from(format!("np-row-{r}"))).map(|d| crate::ui_script::mark(d, || target)).child(row).os_context_menu(move |menu, window, cx| fill_menu(menu, entries.clone(), view.clone(), window, cx))
                // (After the menu's handler, so it runs first: the menu's stops the press.)
                .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, _| this.ui.panel_focus = true)));
        }
        // The italic "Name" add row.
        let n = asm.named_positions.len();
        rows = rows.child(wide.held(match editing_cell(n, 0) {
            Some(st) => gpui_kit::base::input::input_frame(noshape_ui::cell_editor(cell(name_w), true, noshape_ui::role::accent_fill()).px(noshape_ui::spaced(1.)).child(Input::new(&st).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::spaced(3.))).into_any_element()).into_any_element(),
            None => {
                let shown = cell(name_w)
                    .id("np-add-row")
                    .italic()
                    .text_color(noshape_ui::role::text_hint())
                    .child("Name")
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.select_np_cell(n, 0, window, cx)));
                framed(shown, n, 0).into_any_element()
            }
        }));
        let table = wide.table(v_flex().debug_selector(|| "np-table".into()).items_start().child(head).child(rows));
        crate::ui::right_docked_resizable(v_flex().id("np-pane").relative())
            .w_full()
            .h_full()
            .occlude()
            .bg(noshape_ui::role::surface_panel())
            .text_color(noshape_ui::role::text_primary())
            .child(
                div().pt(noshape_ui::spaced(4.)).child(
                    div()
                        .h(noshape_ui::sm(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_b_1()
                        .border_color(noshape_ui::role::accent_fill())
                        .text_size(noshape_ui::text_step(13.33))
                        .font_weight(noshape_ui::medium())
                        .text_color(noshape_ui::role::accent_fill())
                        .map(noshape_ui::boxed_pane_name)
                        .child("Named positions"),
                ),
            )
            .child(
                v_flex()
                    .id("np-tables")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pt(noshape_ui::spaced(2.))
                    .child(noshape_ui::pane_tables(div(), 0.).child(table))
                    // Live2 mates.json named_positions_panel: with none yet, what they are for and the help link.
                    .when(asm.named_positions.is_empty(), |d| {
                        d.child(
                            v_flex()
                                .mt(noshape_ui::spaced(24.))
                                .px(noshape_ui::spaced(40.))
                                .items_center()
                                .text_size(noshape_ui::text_step(13.33))
                                .text_color(noshape_ui::role::text_secondary())
                                .debug_selector(|| "np-empty".into())
                                .child(div().debug_selector(|| "empty-words".into()).text_center().child("Save where the parts of the assembly stand under a name, so you can go back to that position at any time."))
                                .child(div().id("np-learn").debug_selector(|| "np-learn".into()).max_w_full().text_center().mt(noshape_ui::spaced(4.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_action()).underline().map(noshape_ui::underlined_words).cursor_pointer().child("Learn more about assembly named positions.").on_click(|_, _, cx| noshape_app_core::help::open("Named positions", cx))),
                        )
                    })
                    .when(drivers.is_empty() && asm.position_subs.is_empty() && !asm.named_positions.is_empty(), |d| {
                        d.child(
                            // Live 150: flush with the table's left edge, 6 px from the right.
                            v_flex()
                                .mr(noshape_ui::spaced(6.))
                                .mt(noshape_ui::spaced(6.))
                                .px(noshape_ui::spaced(14.))
                                .py(noshape_ui::spaced(13.))
                                .rounded(px(noshape_ui::t().radius.control))
                                .bg(noshape_ui::role::info_soft())
                                .border_1()
                                .border_color(noshape_ui::role::info_outline())
                                .text_size(noshape_ui::text_step(14.))
                                .text_color(noshape_ui::role::info_text())
                                .map(noshape_ui::note_box)
                                .map(noshape_ui::side_note)
                                .child(div().font_weight(noshape_ui::bold()).child("Capture variants of the assembly as named positions"))
                                .child("Position instances in the graphics area and define driving mates."),
                        )
                    }),
            )
            .child(
                h_flex()
                    .h(noshape_ui::lg(40.))
                    .flex_none()
                    .bg(noshape_ui::role::surface_well())
                    .border_t_1()
                    .border_l_1()
                    .border_color(noshape_ui::role::border_field())
                    .map(noshape_ui::page_foot)
                    .child(
                        h_flex().flex_1().justify_center().child(
                            div()
                                .id("np-add")
                                .debug_selector(|| "np-add".into())
                                .h(noshape_ui::md(27.))
                                .px(noshape_ui::spaced(10.))
                                .flex()
                                .items_center()
                                .rounded(noshape_ui::corner(5.25))
                                .border_1()
                                .border_color(noshape_ui::role::border_control())
                                .bg(noshape_ui::role::surface_panel())
                                .text_size(noshape_ui::text_step(14.))
                                .cursor_pointer()
                                .map(|d| noshape_ui::pane_push(d, true))
                                .tooltip(crate::ui::tooltip("Add a new named position for this assembly"))
                                .child("Add named position")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.panel_focus = this.assembly(cx).is_some_and(|a| !a.named_positions.is_empty());
                                    this.add_named_position_row(None, cx);
                                }))
                                .map(|d| crate::ui_script::mark(d, || "button:Add a new named position for this assembly".into())),
                        ),
                    )
                    .child(div().pr(px(noshape_ui::side_room(10.))).child(crate::ui::help_mark("Named positions", noshape_ui::role::icon_help_faint()))),
            )
            .into_any_element()
    }

    /// The yellow `#fab601` "Editing <name> [Done]" banner.
    pub(super) fn render_np_banner(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let i = self.ui.np_editing?;
        let name = self.assembly(cx).and_then(|a| a.named_positions.get(i).map(|n| n.name.clone())).unwrap_or_default();
        Some(yellow_banner(format!("Editing {name}"), cx.listener(|this, _: &ClickEvent, _, cx| this.finish_np_editing(cx))))
    }

    /// The green "✓ <name> is applied. ×" toast.
    pub(super) fn render_np_toast(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.ui.np_toast.clone()?;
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
                .child(crate::os_ui::message_bubble("np-toast", if self.ui.np_toast_info { crate::os_ui::BubbleKind::Info } else { crate::os_ui::BubbleKind::Success }, text, move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.ui.np_toast = None;
                        cx.notify();
                    })
                }, cx))
                .into_any_element(),
        )
    }

    /// The 220 px "Driving mate selector" dialog.
    pub(super) fn render_np_driver(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ui.np_driver.as_ref()?;
        let asm = self.assembly(cx)?.clone();
        let answers = |row: Stateful<Div>| noshape_ui::pane_line(row, false, noshape_ui::floating(), [gpui_kit::transparent_black(); 2]);
        let mut list = v_flex().pb(noshape_ui::spaced(2.));
        for m in d.mates.clone() {
            let Some(mate) = asm.mate(m) else { continue };
            let open = d.expanded.contains(&m);
            let name = mate.name.clone();
            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("npd-m-{}", m.0)))
                    .h(noshape_ui::sm(24.))
                    .pl(noshape_ui::spaced(6.))
                    .pr(noshape_ui::spaced(5.))
                    .text_size(noshape_ui::text_step(13.33))
                    .text_color(noshape_ui::role::text_label())
                    .cursor_pointer()
                    .map(answers)
                    .tooltip(crate::ui::tooltip(format!("{name} (click to {})", if open { "collapse" } else { "expand" })))
                    .child(crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_secondary())))
                    .child(div().pl(noshape_ui::spaced(4.)).flex_1().truncate().child(crate::ui::user_text(name.clone())))
                    .child(
                        div()
                            .id(SharedString::from(format!("npd-x-{}", m.0)))
                            .px(noshape_ui::spaced(5.))
                            .text_size(noshape_ui::text_step(16.67))
                            .text_color(noshape_ui::role::text_secondary())
                            .tooltip(crate::ui::tooltip(format!("Delete {name}")))
                            .map(|d| noshape_ui::take_out(d, px(0.)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                if let Some(d) = &mut this.ui.np_driver {
                                    d.mates.retain(|x| *x != m);
                                    d.checked.retain(|(x, _)| *x != m);
                                }
                                this.commit_np_drivers(cx);
                                cx.notify();
                            })),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.ui.np_driver
                            && !d.expanded.remove(&m)
                        {
                            d.expanded.insert(m);
                        }
                        cx.notify();
                    })),
            );
            if open {
                for &ix in driven_dofs(mate.mate_type) {
                    let on = d.checked.contains(&(m, ix));
                    list = list.child(
                        h_flex()
                            .id(SharedString::from(format!("npd-dof-{}-{ix}", m.0)))
                            .h(noshape_ui::sm(27.))
                            .pl(noshape_ui::spaced(20.))
                            .gap(noshape_ui::check_gap(4.))
                            .cursor_pointer()
                            .map(answers)
                            .child(
                                div()
                                    .size(noshape_ui::length::glyph_sm())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(noshape_ui::corner(3.))
                                    .border_1()
                                    .border_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_quiet() })
                                    .bg(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
                                    .when(on, |d| d.child(Icon::new(IconName::Check).size(noshape_ui::length::glyph_xs()).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                                    .map(|d| noshape_ui::check_frame(d, on)),
                            )
                            .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(driver_dof(ix).0))
                            .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(driver_dof(ix).1))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_np_driver(m, ix, cx))),
                    );
                }
            }
        }
        Some(
            v_flex()
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::narrow_form(d, 220.))
                .child(
                    noshape_ui::narrow_header()
                        .child(noshape_ui::form_title(div()).truncate().child("Driving mate selector"))
                        .child(
                            div()
                                .id("npd-ok")
                                .map(|d| noshape_ui::accept_box(d, false, false))
                                .cursor_pointer()
                                .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)).into_any_element(), || "button:ok".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_np_driver(cx))),
                        )
                        .child(
                            div()
                                .id("npd-cancel")
                                .map(|d| noshape_ui::cancel_box(d, true))
                                .cursor_pointer()
                                .cursor(gpui_kit::CursorStyle::Arrow).child(crate::ui_script::wrap(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)).into_any_element(), || "button:cancel".into()))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_np_driver(cx))),
                        ),
                )
                .child(
                    div().py(noshape_ui::spaced(3.)).px(noshape_ui::inset(3.)).child(
                        v_flex()
                            .rounded(px(noshape_ui::t().radius.small))
                            .border_1()
                            .border_color(noshape_ui::role::accent_fill())
                            .bg(noshape_ui::role::accent_soft())
                            .child(div().px(px(noshape_ui::padded_side(6., 11.))).pt(noshape_ui::spaced(6.)).pb(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_label()).child("Mates to drive positions"))
                            .map(|d| noshape_ui::pane_rows(d, true, list)),
                    ),
                )
                .child(noshape_ui::help_foot(4., true).child(crate::ui::help_mark("Named positions", noshape_ui::role::icon_help_strong())))
                .into_any_element(),
        )
    }
}

/// Onshape's yellow editing banner (`#fab601`, 13 px, 28 px tall) with a
/// white "Done" button; shown at the top centre over the toolbar row.
pub fn yellow_banner(text: String, done: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> AnyElement {
    h_flex()
        .id("yellow-banner")
        .occlude()
        .h(noshape_ui::sm(28.))
        .pl(noshape_ui::spaced(10.))
        .pr(noshape_ui::spaced(3.))
        .pt(noshape_ui::spaced(3.))
        .items_start()
        .bg(noshape_ui::role::border_editing())
        .text_size(noshape_ui::text_step(13.))
        .text_color(noshape_ui::role::text_primary())
        .map(noshape_ui::toolbar_banner)
        .child(div().pt(noshape_ui::spaced(1.)).child(text))
        .child(div().w(noshape_ui::text_width(60.)))
        .child(crate::ui_script::mark(
            div()
                .id("banner-done")
                .debug_selector(|| "banner-done".into())
                .h(noshape_ui::text_line(22.))
                .px(noshape_ui::spaced(10.))
                .flex()
                .items_center()
                .rounded(noshape_ui::corner(3.5))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .cursor_pointer()
                .map(|d| noshape_ui::pane_push(d, true))
                .child("Done")
                .on_click(done),
            || "button:Done".to_string(),
        ))
        .into_any_element()
}
