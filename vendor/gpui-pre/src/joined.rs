//! NOSHAPE PATCH (agent design): hit areas without dead space between neighbours (`InteractiveElement::joined`).
//! A joined container gives each child a cell: up to the middle of the gap to its neighbour, and up to the container's
//! edge. A hitbox in the child that lies on the child's edge reaches to the cell's edge there.

use crate::{Bounds, Display, FlexDirection, LayoutId, Pixels, Style, Window, point, px};
use smallvec::SmallVec;

/// How far an item reaches: more room than this is a break between groups.
const REACH: Pixels = px(12.);

/// The same across the container: the room above a row or beside a column.
const REACH_ACROSS: Pixels = px(20.);

/// Neighbours that share a border overlap by no more than this.
const SHARED: Pixels = px(2.);

/// Two edges closer than this are one.
const SAME: Pixels = px(0.51);

/// A child of a joined container and the room it answers for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HitCell {
    item: Bounds<Pixels>,
    cell: Bounds<Pixels>,
}

impl Window {
    /// The area that reacts to the pointer for an element at `bounds`.
    pub(crate) fn hit_area(&self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        self.hit_cell.map_or(bounds, |cell| cell.reach(bounds))
    }

    pub(crate) fn with_hit_cell<R>(&mut self, cell: Option<HitCell>, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some(cell) = cell else { return f(self) };
        let outer = self.hit_cell.replace(cell);
        let result = f(self);
        self.hit_cell = outer;
        result
    }

    /// The cells of a joined container's children, in their order.
    pub(crate) fn joined_cells(&mut self, container: Bounds<Pixels>, children: &[LayoutId], style: &Style) -> SmallVec<[HitCell; 8]> {
        let row = style.display == Display::Flex && matches!(style.flex_direction, FlexDirection::Row | FlexDirection::RowReverse);
        let items: SmallVec<[(Bounds<Pixels>, bool); 8]> = children
            .iter()
            .map(|id| {
                let bounds = self.layout_bounds(*id);
                let in_flow = self.layout_engine.as_ref().is_some_and(|l| l.in_flow(*id));
                (bounds, in_flow && !bounds.is_empty())
            })
            .collect();
        cells(self.hit_area(container), &items, row)
    }
}

impl HitCell {
    fn reach(&self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        let (item, cell) = (self.item, self.cell);
        let side = |at: Pixels, item: Pixels, cell: Pixels| if (at - item).abs() <= SAME { cell } else { at };
        Bounds::from_corners(
            point(side(bounds.left(), item.left(), cell.left()), side(bounds.top(), item.top(), cell.top())),
            point(side(bounds.right(), item.right(), cell.right()), side(bounds.bottom(), item.bottom(), cell.bottom())),
        )
    }
}

/// A stretch along one axis.
type Span = (Pixels, Pixels);

/// `at` moved to the container's `edge`, when the room between them is no more than `reach`.
fn to_edge(at: Pixels, edge: Pixels, reach: Pixels) -> Pixels {
    if (at - edge).abs() <= reach { edge } else { at }
}

/// Where the areas of two neighbours meet: the middle of the gap between them or of the border they share.
fn meet(end: Pixels, start: Pixels) -> Span {
    if end - start > SHARED || start - end > REACH * 2. {
        return (end, start);
    }
    let middle = end + (start - end) / 2.;
    (middle, middle)
}

/// Widens sorted `spans` to each other and to the `edge`s around them.
fn widen(spans: &mut [Span], edge: Span, reach: Pixels) {
    let Some(last) = spans.len().checked_sub(1) else { return };
    for i in 0..last {
        let (end, start) = meet(spans[i].1, spans[i + 1].0);
        spans[i].1 = end;
        spans[i + 1].0 = start;
    }
    if spans[0].0 >= edge.0 {
        spans[0].0 = to_edge(spans[0].0, edge.0, reach);
    }
    if spans[last].1 <= edge.1 {
        spans[last].1 = to_edge(spans[last].1, edge.1, reach);
    }
}

fn cells(container: Bounds<Pixels>, items: &[(Bounds<Pixels>, bool)], row: bool) -> SmallVec<[HitCell; 8]> {
    let along = |b: &Bounds<Pixels>| if row { (b.left(), b.right()) } else { (b.top(), b.bottom()) };
    let across = |b: &Bounds<Pixels>| if row { (b.top(), b.bottom()) } else { (b.left(), b.right()) };
    let mut result: SmallVec<[HitCell; 8]> = items.iter().map(|(item, _)| HitCell { item: *item, cell: *item }).collect();

    let mut order: SmallVec<[usize; 8]> = (0..items.len()).filter(|i| items[*i].1).collect();
    order.sort_by(|a, b| across(&items[*a].0).0.partial_cmp(&across(&items[*b].0).0).unwrap_or(std::cmp::Ordering::Equal));
    // The lines of a container that wraps; one line otherwise.
    let mut lines: SmallVec<[(Span, SmallVec<[usize; 8]>); 2]> = SmallVec::new();
    for i in order {
        let span = across(&items[i].0);
        match lines.last_mut() {
            Some((line, of)) if span.0 < line.1 => {
                line.1 = line.1.max(span.1);
                of.push(i);
            }
            _ => lines.push((span, SmallVec::from_slice(&[i]))),
        }
    }
    let mut heights: SmallVec<[Span; 2]> = lines.iter().map(|(span, _)| *span).collect();
    widen(&mut heights, across(&container), REACH_ACROSS);

    for ((_, mut line), height) in lines.into_iter().zip(heights) {
        line.sort_by(|a, b| along(&items[*a].0).0.partial_cmp(&along(&items[*b].0).0).unwrap_or(std::cmp::Ordering::Equal));
        let mut spans: SmallVec<[Span; 8]> = line.iter().map(|i| along(&items[*i].0)).collect();
        widen(&mut spans, along(&container), REACH);
        for (i, span) in line.into_iter().zip(spans) {
            result[i].cell = if row {
                Bounds::from_corners(point(span.0, height.0), point(span.1, height.1))
            } else {
                Bounds::from_corners(point(height.0, span.0), point(height.1, span.1))
            };
        }
    }
    result
}
