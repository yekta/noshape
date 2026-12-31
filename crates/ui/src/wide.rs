use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, ParentElement as _,
    Keystroke, Pixels, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window, div, fill, point, px, size,
};
use std::cell::RefCell;
use std::panic::Location;
use std::rc::Rc;

/// How a table's cell comes into view when it is selected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CellInView {
    /// A cell none of which is in the table's box comes to its middle; one partly there stays (live hm1231-ps-narrowvar).
    Middle,
    /// The whole cell, beside the first column that stays in place (live hm1231-ps-narrowcfg).
    Whole,
    /// As [`Self::Whole`], but the first column's cell takes the table back only a little (live hm1231-asm-narrownp2).
    Edge,
}

impl CellInView {
    /// Where a table `view` px wide and scrolled by `at` goes for the cell of column `col`, the columns being `widths` wide.
    pub fn scroll(self, col: usize, widths: &[f32], view: f32, at: f32) -> f32 {
        let Some(width) = widths.get(col) else { return at };
        let left = 1. + widths[..col].iter().sum::<f32>();
        let right = left + width;
        match self {
            CellInView::Middle if col == 0 || (right > at && left < at + view) => at,
            CellInView::Middle => (left + right - view) / 2.,
            CellInView::Whole if col == 0 => 0.,
            CellInView::Edge if col == 0 => at - 44.,
            CellInView::Whole | CellInView::Edge => {
                let first = 1. + widths[0];
                if left < at + first { left - first } else { at.max(right + 1. - view) }
            }
        }
        .max(0.)
    }
}

/// Where a key takes a table's selected cell (live hm1231-ps-narrowvar, hm1231-ps-narrowcfg, hm1231-asm-narrownp2,
/// hm1231-ps-varkeys1, hm1231-ps-cfgkeys, hm1231-asm-npkeys).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CellKey {
    /// ← and → go round in the cell's row.
    Left,
    Right,
    /// ↑ and ↓ go round in its column, the empty row left out.
    Up,
    Down,
    /// Tab and Shift+Tab go through all cells, from row to row.
    Next,
    Back,
    /// Enter in a cell's edit goes on to the next row, the last one staying.
    Entered,
}

impl CellKey {
    pub fn of(key: &Keystroke) -> Option<Self> {
        let held = &key.modifiers;
        if held.control || held.alt || held.platform || held.function {
            return None;
        }
        match (key.key.as_str(), held.shift) {
            ("left", false) => Some(CellKey::Left),
            ("right", false) => Some(CellKey::Right),
            ("up", false) => Some(CellKey::Up),
            ("down", false) => Some(CellKey::Down),
            ("tab", false) => Some(CellKey::Next),
            ("tab", true) => Some(CellKey::Back),
            _ => None,
        }
    }

    /// The (row, column) it goes to from `at` in a table of `rows` by `columns` cells over an empty row of one cell.
    pub fn from(self, at: (usize, usize), rows: usize, columns: usize) -> (usize, usize) {
        let (row, column) = at;
        let across = if row < rows { columns } else { 1 };
        let (cell, cells) = (row * columns + column, rows * columns + 1);
        match self {
            CellKey::Left => (row, (column + across - 1) % across),
            CellKey::Right => (row, (column + 1) % across),
            CellKey::Up | CellKey::Down | CellKey::Entered if row >= rows => at,
            CellKey::Up => ((row + rows - 1) % rows, column),
            CellKey::Down => ((row + 1) % rows, column),
            CellKey::Entered => ((row + 1).min(rows - 1), column),
            CellKey::Next => place((cell + 1) % cells, columns),
            CellKey::Back => place((cell + cells - 1) % cells, columns),
        }
    }

    /// As [`Self::from`] in a table without an empty row: Tab goes from its last cell to the first (live
    /// hm1231-ps-cfgkeys-check3).
    pub fn from_closed(self, at: (usize, usize), rows: usize, columns: usize) -> (usize, usize) {
        let (cell, cells) = (at.0 * columns + at.1, rows * columns);
        match self {
            CellKey::Next => place((cell + 1) % cells, columns),
            CellKey::Back => place((cell + cells - 1) % cells, columns),
            _ => self.from(at, rows, columns),
        }
    }

    /// As [`Self::from`] in a table of a configuration's options: their names end at the empty row instead of going round
    /// (live2 ps-feel2-1118).
    pub fn from_option(self, at: (usize, usize), rows: usize, columns: usize) -> (usize, usize) {
        match self {
            CellKey::Down | CellKey::Entered if at.1 == 0 && at.0 < rows => (at.0 + 1, 0),
            CellKey::Up if at == (0, 0) => at,
            _ => self.from(at, rows, columns),
        }
    }
}

/// What a key does on a table's selected cell that it doesn't leave (the same takes).
#[derive(Clone, Debug, PartialEq)]
pub enum CellTyped {
    /// Enter and Space: the edit, its whole text selected.
    Edit,
    /// A character, or Backspace's empty text, in the place of the cell's.
    Text(String),
    /// Escape and Delete: the cell stays selected as it is.
    Nothing,
}

impl CellTyped {
    pub fn of(key: &Keystroke) -> Option<Self> {
        let held = &key.modifiers;
        if held.control || held.alt || held.platform || held.function {
            return None;
        }
        match key.key.as_str() {
            "enter" | "space" => Some(Self::Edit),
            "backspace" => Some(Self::Text(String::new())),
            "escape" | "delete" => Some(Self::Nothing),
            _ => key.key_char.clone().filter(|c| !c.chars().any(char::is_control)).map(Self::Text),
        }
    }
}

fn place(cell: usize, columns: usize) -> (usize, usize) {
    (cell / columns, cell % columns)
}

/// A table of a side panel whose columns may take more than the panel: it scrolls sideways, its first column staying in
/// place while the others pass under it.
#[derive(Clone)]
pub struct WideTable {
    id: ElementId,
    state: Rc<WideState>,
}

#[derive(Default)]
struct WideState {
    scroll: ScrollHandle,
    shown: RefCell<Option<(String, usize)>>,
}

impl WideTable {
    /// Its scroll is kept under `id` while the table shows.
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let id = id.into();
        let state = window.use_keyed_state(id.clone(), cx, |_, _| Rc::<WideState>::default()).read(cx).clone();
        Self { id, state }
    }

    /// A row's cell of the first column.
    pub fn held(&self, cell: impl IntoElement) -> WidePart {
        WidePart { content: cell.into_any_element(), scroll: self.state.scroll.clone(), beside: None }
    }

    /// A row's other cells, or what holds some of them: they show, and take the pointer, only beside the first column,
    /// `first` px wide.
    pub fn passing(&self, cells: impl IntoElement, first: f32) -> WidePart {
        WidePart { content: cells.into_any_element(), scroll: self.state.scroll.clone(), beside: Some(first) }
    }

    /// A row's cell of column `col`, the first column being `first` px wide.
    pub fn cell(&self, col: usize, cell: impl IntoElement, first: f32) -> WidePart {
        if col == 0 { self.held(cell) } else { self.passing(cell, first) }
    }

    /// `cell`, the selected one (its key and column), comes into view once as it becomes that.
    pub fn show(&self, cell: Option<(String, usize)>, widths: &[f32], how: CellInView) {
        let scroll = &self.state.scroll;
        let view = f32::from(scroll.bounds().size.width);
        if view <= 0. || *self.state.shown.borrow() == cell {
            return;
        }
        if let Some((_, col)) = &cell {
            let to = how.scroll(*col, widths, view, -f32::from(scroll.offset().x));
            scroll.set_offset(point(px(-to), scroll.offset().y));
        }
        *self.state.shown.borrow_mut() = cell;
    }

    pub fn table(self, table: impl IntoElement) -> AnyElement {
        div()
            .id(self.id)
            .debug_selector(|| "wide-table".into())
            .flex()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.state.scroll)
            .child(div().flex_none().min_w_full().child(table))
            .into_any_element()
    }
}

/// A part of a [`WideTable`]'s row: a held cell, or the cells that pass under it.
pub struct WidePart {
    content: AnyElement,
    scroll: ScrollHandle,
    /// Passing cells: the width of the held one.
    beside: Option<f32>,
}

impl WidePart {
    /// The room beside the held column while the table is scrolled; above and below it nothing is cut.
    fn mask(&self) -> Option<ContentMask<Pixels>> {
        let (first, table) = (self.beside.filter(|_| self.scroll.offset().x < px(0.))?, self.scroll.bounds());
        let left = table.left() + px(1. + first);
        let far = px(1e5);
        Some(ContentMask { bounds: Bounds::from_corners(point(left, table.top() - far), point(table.right().max(left), table.bottom() + far)) })
    }
}

impl IntoElement for WidePart {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for WidePart {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (self.content.request_layout(window, cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        // The table's own prepaint has clamped its scroll for this frame's width.
        let back = if self.beside.is_none() { -self.scroll.offset().x } else { px(0.) };
        let mask = self.mask();
        window.with_content_mask(mask, |window| window.with_element_offset(point(back, px(0.)), |window| self.content.prepaint(window, cx)));
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        let mask = self.mask();
        window.with_content_mask(mask, |window| self.content.paint(window, cx));
        // The row's own left rule has scrolled away.
        if self.beside.is_none() && self.scroll.offset().x < px(0.) {
            let at = point(self.scroll.bounds().left(), bounds.top());
            window.paint_quad(fill(Bounds::new(at, size(px(1.), bounds.size.height)), crate::rule(crate::role::border_control())));
        }
    }
}
