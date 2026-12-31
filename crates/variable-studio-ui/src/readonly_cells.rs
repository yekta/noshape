//! The selected cell of a table of another document's variables: the keys go through it, nothing in it changes (live
//! hm1231-ps-varother2).

use gpui_kit::*;
use noshape_ui::{CellInView, CellKey, CellTyped, WideTable};

const COLUMNS: usize = 4;

pub struct ReadonlyCells {
    /// Row and column; it is selected while `focus` has the keyboard.
    picked: Option<(usize, usize)>,
    rows: usize,
    focus: FocusHandle,
    _keys: Subscription,
}

impl ReadonlyCells {
    fn new(cx: &mut Context<Self>) -> Self {
        let this = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |e, window, cx| {
            let Some(this) = this.upgrade() else { return };
            if !crate::os_menu::is_open(cx) && this.update(cx, |this, cx| this.key(&e.keystroke, window, cx)) {
                cx.stop_propagation();
            }
        });
        ReadonlyCells { picked: None, rows: 0, focus: cx.focus_handle(), _keys: keys }
    }

    /// Kept under `id` while the table of `rows` rows shows.
    pub fn of(id: impl Into<ElementId>, rows: usize, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let cells = window.use_keyed_state(id, cx, |_, cx| Self::new(cx));
        cells.update(cx, |c, _| c.rows = rows);
        cells
    }

    fn selected(&self, window: &Window) -> Option<(usize, usize)> {
        self.picked.filter(|(row, _)| *row < self.rows && self.focus.is_focused(window))
    }

    /// True when the selected cell took the key: Enter goes to the cell below, typing does nothing.
    fn key(&mut self, ks: &Keystroke, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.selected(window) else { return false };
        let key = CellKey::of(ks).or_else(|| (ks.key == "enter").then_some(CellKey::Entered).filter(|_| CellTyped::of(ks).is_some()));
        if let Some(key) = key {
            // Tab leaves the last cell with none selected (live hm1231-ps-varother3).
            let leaves = key == CellKey::Next && at == (self.rows - 1, COLUMNS - 1);
            self.picked = (!leaves).then(|| key.from_closed(at, self.rows, COLUMNS));
            cx.notify();
            return true;
        }
        CellTyped::of(ks).is_some()
    }

    /// The selected cell comes into view in `table`.
    pub fn show(cells: &Entity<Self>, table: &WideTable, widths: &[f32], window: &Window, cx: &App) {
        table.show(cells.read(cx).selected(window).map(|(row, column)| (row.to_string(), column)), widths, CellInView::Middle);
    }

    /// `cell` at `at`: a click selects it.
    pub fn cell(cells: &Entity<Self>, at: (usize, usize), cell: Div, window: &Window, cx: &App) -> Div {
        let this = cells.read(cx);
        let cell = match this.selected(window) == Some(at) {
            // An "Input" context: a studio's single-key shortcuts stay quiet on a table's cell.
            true => noshape_ui::selected_cell(cell.key_context("Input").track_focus(&this.focus)).debug_selector(|| "ro-selected".into()),
            false => cell,
        };
        let cells = cells.clone();
        cell.on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.prevent_default();
            let focus = cells.update(cx, |c, cx| {
                c.picked = Some(at);
                cx.notify();
                c.focus.clone()
            });
            window.focus(&focus, cx);
        })
    }
}
