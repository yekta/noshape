//! NOSHAPE PATCH (agent design): a form without dead space between its rows (`InteractiveElement::shares_rows`).
//! Once its children are placed, what takes a click in them reaches to the middle of the space to the next such row above
//! and below, and to the form's edge. Unlike `joined.rs` this doesn't ask how the rows are nested: a field may stand
//! anywhere in its row. Only hit areas grow; an element's own copy of its hitbox keeps the place it is drawn at.

use crate::{Bounds, ContentMask, Hitbox, HitboxBehavior, Pixels, Window, point, px};
use smallvec::SmallVec;

/// Two rows further apart than this have something else between them.
const APART: Pixels = px(24.);

/// The same for two things beside each other.
#[cfg(debug_assertions)]
const ASIDE: Pixels = px(12.);

/// How far the first and the last row reach to the form's edge.
const EDGE: Pixels = px(16.);

/// How far a row reaches where nothing shares the space with it.
const ALONE: Pixels = px(4.);

/// Two rows drawn over each other by no more than this share that too.
const OVER: Pixels = px(2.);

/// Two edges closer than this are one.
const SAME: Pixels = px(1.01);

/// What a hitbox is to the form around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RowPart {
    #[default]
    Other,
    /// It takes the press for its row.
    Control,
    /// Takes no press itself: the place of a whole row, name and field, whose largest control answers for all of it.
    Row,
    /// Takes no press itself: a line or a heading between two groups, which stays dead, and so does the space around
    /// the buttons in it.
    Break,
    /// Takes no press itself: the container whose rows share the space between them.
    Form,
}

impl RowPart {
    /// It only says where something is.
    pub(crate) fn is_mark(self) -> bool {
        matches!(self, RowPart::Row | RowPart::Break | RowPart::Form)
    }
}

/// A space between two neighbours that neither takes.
#[cfg(debug_assertions)]
#[derive(Clone, Debug)]
pub struct DeadGap {
    /// The upper or the left one.
    pub first: crate::PressedItem,
    /// The lower or the right one.
    pub second: crate::PressedItem,
    /// All of the space between them.
    pub place: Bounds<Pixels>,
    /// They stand one above the other.
    pub down: bool,
    /// How much of the way from one to the other is dead.
    pub free: Pixels,
}

/// Where a hitbox was before it reached further.
#[derive(Clone, Debug)]
pub(crate) struct Drawn {
    bounds: Bounds<Pixels>,
    mask: ContentMask<Pixels>,
    /// How many hitboxes of its form were inserted before it. What came before those lies behind the form.
    pub(crate) after: usize,
}

/// A row of a form: its place, and the hitbox that takes its presses (none: a break).
struct Row {
    place: Bounds<Pixels>,
    main: Option<usize>,
}

/// How far up and down a row answers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Reach {
    top: Pixels,
    bottom: Pixels,
}

impl Window {
    /// Records the place of a row or a break of a form.
    pub(crate) fn mark_row(&mut self, bounds: Bounds<Pixels>, part: RowPart) {
        self.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.set_last_row_part(part, false);
    }

    /// Says what the hitbox inserted last is to the form around it; `press`: it takes presses.
    pub(crate) fn set_last_row_part(&mut self, part: RowPart, press: bool) {
        if let Some(hitbox) = self.next_frame.hitboxes.last_mut() {
            hitbox.part = part;
            hitbox.press = press || part == RowPart::Control;
        }
    }

    /// Makes the hitbox inserted last one that takes the presses of its row in a form (`InteractiveElement::shares_rows`).
    pub fn last_hitbox_takes_row(&mut self) {
        self.set_last_row_part(RowPart::Control, true);
    }

    /// Shares the space in `form` between the rows whose hitboxes were inserted since there were `from` of them.
    pub(crate) fn share_rows(&mut self, form: Bounds<Pixels>, from: usize) {
        let mask = self.content_mask().bounds;
        share(self.next_frame.hitboxes.get_mut(from..).unwrap_or_default(), form, mask);
    }

    /// For a press that closes an open list: it goes to what is drawn under it, not to a row that only reaches there.
    pub fn press_only_drawn(&mut self) {
        self.mouse_hit_test = self.rendered_frame.hit_test_drawn(self.mouse_position());
    }

    /// The places of the rows' controls that take a press at `position`, in the most recently rendered frame.
    #[cfg(any(test, feature = "test-support", debug_assertions))]
    pub fn row_controls_at(&self, position: crate::Point<Pixels>) -> Vec<Bounds<Pixels>> {
        let frame = &self.rendered_frame;
        let hit = frame.hit_test(position);
        let here = hit.ids.iter().take(hit.hover_hitbox_count).filter_map(|id| frame.hitboxes.iter().find(|h| h.id == *id));
        let places: Vec<Bounds<Pixels>> = here.filter(|h| h.part == RowPart::Control).map(|h| h.drawn_bounds()).collect();
        // A button in a field is the field's.
        let inner = |i: usize| places.iter().enumerate().any(|(k, p)| k != i && holds(*p, places[i]) && (k < i || !holds(places[i], *p)));
        (0..places.len()).filter(|i| !inner(*i)).map(|i| places[i]).collect()
    }

    /// The spaces between two neighbours, one above or beside the other, that neither takes, in the most recently rendered
    /// frame. A line or a heading between them (`InteractiveElement::row_break`) may be dead.
    #[cfg(debug_assertions)]
    pub fn dead_gaps(&self) -> Vec<DeadGap> {
        let frame = &self.rendered_frame;
        let takes = |p: crate::Point<Pixels>| {
            let hit = frame.hit_test(p);
            let here = hit.ids.into_iter().take(hit.hover_hitbox_count);
            // A field's frame takes the press without being an item.
            let places = here.filter_map(|id| frame.hitboxes.iter().find(|h| h.id == id)).filter_map(|h| match &h.item {
                Some(item) => Some(item.drawn),
                None => (h.part == RowPart::Control).then(|| h.drawn_bounds()),
            });
            places.collect::<SmallVec<[_; 4]>>()
        };
        let field = |h: &Hitbox| (h.part == RowPart::Control).then(|| crate::PressedItem { drawn: h.drawn_bounds(), inset: Default::default(), clicks: true, id: None, made: None });
        let seen = |mask: Bounds<Pixels>, i: &crate::PressedItem| holds(mask, i.drawn) && takes(i.drawn.center()).contains(&i.drawn);
        let mut items: Vec<crate::PressedItem> = Vec::new();
        for h in &frame.hitboxes {
            let Some(item) = h.item.clone().or_else(|| field(h)).filter(|i| seen(h.content_mask.bounds, i)) else { continue };
            if !items.iter().any(|i| i.drawn == item.drawn) {
                items.push(item);
            }
        }
        let breaks: Vec<Bounds<Pixels>> = frame.hitboxes.iter().filter(|h| h.part == RowPart::Break).map(|h| h.seen()).collect();
        let mut dead = Vec::new();
        for first in &items {
            for second in &items {
                let (a, b) = (first.drawn, second.drawn);
                let under = Bounds::from_corners(point(a.left().max(b.left()), a.bottom()), point(a.right().min(b.right()), b.top()));
                let beside = Bounds::from_corners(point(a.right(), a.top().max(b.top())), point(b.left(), a.bottom().min(b.bottom())));
                for (gap, down) in [(under, true), (beside, false)] {
                    let (long, room, most) = if down { (gap.size.width, gap.size.height, APART) } else { (gap.size.height, gap.size.width, ASIDE) };
                    if long < px(4.) || room <= SAME || room > most {
                        continue;
                    }
                    let between = |o: &Bounds<Pixels>| !o.intersect(&gap).is_empty() && !(holds(*o, a) && holds(*o, b));
                    // The space around the buttons of a break is as dead as the break, if it lies over or under them.
                    let in_break = down && breaks.iter().any(|o| holds(*o, a) || holds(*o, b));
                    if in_break || breaks.iter().chain(items.iter().map(|i| &i.drawn)).any(between) {
                        continue;
                    }
                    let steps = (0..f32::from(room).round() as usize).map(|k| px(k as f32 + 0.5));
                    let places = steps.map(|k| if down { point(gap.center().x, gap.top() + k) } else { point(gap.left() + k, gap.center().y) });
                    let free = places.filter(|p| takes(*p).iter().all(|o| holds(*o, a) && holds(*o, b))).count();
                    if free > 1 {
                        dead.push(DeadGap { first: first.clone(), second: second.clone(), place: gap, down, free: px(free as f32) });
                    }
                }
            }
        }
        dead
    }
}

impl Hitbox {
    /// Its place without what it reaches in a form.
    fn drawn_bounds(&self) -> Bounds<Pixels> {
        self.drawn.as_ref().map_or(self.bounds, |d| d.bounds)
    }

    /// It keeps a row that reaches past its own place away.
    pub(crate) fn stops_row(&self) -> bool {
        self.press || self.behavior != HitboxBehavior::Normal
    }

    fn seen(&self) -> Bounds<Pixels> {
        self.bounds.intersect(&self.content_mask.bounds)
    }

    fn grow(&mut self, after: usize, area: Bounds<Pixels>, clip: Bounds<Pixels>) {
        self.own = Some(self.seen());
        self.drawn = Some(Drawn { bounds: self.bounds, mask: self.content_mask.clone(), after });
        // The mask alone says where it ends: to the last digit where its neighbour begins.
        self.bounds = area.union(&self.bounds).dilate(px(1.));
        self.content_mask = ContentMask { bounds: area.intersect(&clip) };
    }
}

fn share(hitboxes: &mut [Hitbox], form: Bounds<Pixels>, clip: Bounds<Pixels>) {
    let inner = inner_forms(hitboxes);
    let apart = |i: usize, h: &Hitbox| inner.iter().any(|(from, place)| i > *from && holds(*place, h.drawn_bounds()));
    // Any other form in this one, or a view drawn from the last frame, has shared its rows already.
    for (i, hitbox) in hitboxes.iter_mut().enumerate() {
        if apart(i, hitbox) {
            continue;
        }
        if let Some(drawn) = hitbox.drawn.take() {
            hitbox.bounds = drawn.bounds;
            hitbox.content_mask = drawn.mask;
            hitbox.own = None;
        }
    }
    let rows = rows(hitboxes, |i| !apart(i, &hitboxes[i]));
    let places: SmallVec<[(Bounds<Pixels>, bool); 16]> = rows.iter().map(|r| (r.place, r.main.is_some())).collect();
    for (i, row) in rows.iter().enumerate() {
        let Some(main) = row.main else { continue };
        if rows.iter().any(|r| r.main.is_none() && holds(r.place, row.place)) {
            continue;
        }
        grow_row(hitboxes, row.place, main, reach(&places, i, form), clip);
    }
}

/// The forms that lie in something that takes the click of its whole place, such as an array field's items: they share
/// their rows among themselves. Each with its mark, which its content follows, and its place.
fn inner_forms(hitboxes: &[Hitbox]) -> SmallVec<[(usize, Bounds<Pixels>); 4]> {
    let marks = hitboxes.iter().enumerate().filter(|(_, h)| h.part == RowPart::Form);
    let in_control = |i: usize, place: Bounds<Pixels>| hitboxes[..i].iter().any(|h| h.part == RowPart::Control && holds(h.drawn_bounds(), place));
    marks.filter(|(i, h)| in_control(*i, h.bounds)).map(|(i, h)| (i, h.bounds)).collect()
}

/// The rows among the `hitboxes` that `counts` lets through.
fn rows(hitboxes: &[Hitbox], counts: impl Fn(usize) -> bool) -> Vec<Row> {
    let counts = &counts;
    let of = |part: RowPart| (0..hitboxes.len()).filter(move |i| hitboxes[*i].part == part && !hitboxes[*i].seen().is_empty() && counts(*i));
    // Of controls in each other the outer one is the row's; it was inserted first, or last where it covers them.
    let mut controls: Vec<usize> = Vec::new();
    for i in of(RowPart::Control) {
        let place = hitboxes[i].seen();
        if controls.iter().any(|c| holds(hitboxes[*c].seen(), place)) {
            continue;
        }
        controls.retain(|c| !holds(place, hitboxes[*c].seen()));
        controls.push(i);
    }
    let mut rows: Vec<Row> = of(RowPart::Break).map(|i| Row { place: hitboxes[i].seen(), main: None }).collect();
    let named: Vec<Bounds<Pixels>> = of(RowPart::Row).map(|i| hitboxes[i].seen()).collect();
    for (i, place) in named.iter().enumerate() {
        // A row of rows leaves them to themselves.
        if named.iter().enumerate().any(|(k, other)| k != i && other != place && holds(*place, *other)) {
            continue;
        }
        let area = |c: usize| f32::from(hitboxes[c].seen().size.width) * f32::from(hitboxes[c].seen().size.height);
        let inside = controls.iter().copied().filter(|c| stands_in(*place, hitboxes[*c].seen()));
        let Some(main) = inside.max_by(|a, b| area(*a).total_cmp(&area(*b))) else { continue };
        controls.retain(|c| *c != main && !stands_in(*place, hitboxes[*c].seen()));
        rows.push(Row { place: *place, main: Some(main) });
    }
    rows.extend(controls.into_iter().map(|i| Row { place: hitboxes[i].seen(), main: Some(i) }));
    rows
}

/// Whether `inner` lies in `outer`, but for a border.
/// To a pixel: a place cut to its list's loses its last digits.
pub(crate) fn holds(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - SAME && inner.right() <= outer.right() + SAME && inner.top() >= outer.top() - SAME && inner.bottom() <= outer.bottom() + SAME
}

/// Whether the control at `control` is one of the row's at `row`. Its area may reach past the row's ends, to the panel's side.
fn stands_in(row: Bounds<Pixels>, control: Bounds<Pixels>) -> bool {
    control.top() >= row.top() - SAME && control.bottom() <= row.bottom() + SAME && row.contains(&control.center())
}

/// Where row `i` of `rows` (its place, and whether it takes presses) begins and ends in `form`. Two neighbours get the very
/// same number for the edge between them, so that no point is both's or neither's.
fn reach(rows: &[(Bounds<Pixels>, bool)], i: usize, form: Bounds<Pixels>) -> Reach {
    let own = rows[i].0;
    let (above, below) = (nearest(rows, own, true), nearest(rows, own, false));
    let to_form = |room: Pixels| if room >= px(0.) && room <= EDGE { room } else { ALONE };
    Reach {
        top: match above {
            Some((b, _)) if own.top() - b.bottom() > APART => own.top() - ALONE,
            Some((b, _)) if own.top() - b.bottom() < -OVER => own.top(),
            Some((b, false)) => b.bottom(),
            Some((b, true)) => shared_edge(rows, b, own),
            None => own.top() - to_form(own.top() - form.top()),
        },
        bottom: match below {
            Some((b, _)) if b.top() - own.bottom() > APART => own.bottom() + ALONE,
            Some((b, _)) if b.top() - own.bottom() < -OVER => own.bottom(),
            Some((b, false)) => b.top(),
            Some((b, true)) => shared_edge(rows, own, b),
            None => own.bottom() + to_form(form.bottom() - own.bottom()),
        },
    }
}

/// The row next to `own` in its column, over it or under it.
fn nearest(rows: &[(Bounds<Pixels>, bool)], own: Bounds<Pixels>, over: bool) -> Option<(Bounds<Pixels>, bool)> {
    let beside = |b: &Bounds<Pixels>| b.left() + SAME < own.right() && own.left() + SAME < b.right();
    let column = rows.iter().copied().filter(|(b, _)| beside(b));
    if over {
        column.filter(|(b, _)| b.center().y < own.center().y).reduce(|a, b| if b.0.bottom() > a.0.bottom() { b } else { a })
    } else {
        column.filter(|(b, _)| b.center().y > own.center().y).reduce(|a, b| if b.0.top() < a.0.top() { b } else { a })
    }
}

/// The edge between `upper` and `lower`: the middle of the space between them, or of what is left of it where one of them
/// is wider and has a nearer neighbour beside the other.
fn shared_edge(rows: &[(Bounds<Pixels>, bool)], upper: Bounds<Pixels>, lower: Bounds<Pixels>) -> Pixels {
    let from = nearest(rows, lower, true).map(|(b, _)| b.bottom()).filter(|y| *y <= lower.top() + OVER);
    let to = nearest(rows, upper, false).map(|(b, _)| b.top()).filter(|y| *y >= upper.bottom() - OVER);
    on_grid((from.unwrap_or(upper.bottom()) + to.unwrap_or(lower.top())) / 2.)
}

/// On a grid on which sums and differences of positions are exact.
fn on_grid(y: Pixels) -> Pixels {
    px((f32::from(y) * 64.).round() / 64.)
}

/// Lets the control `main` answer for `place` and what it reaches, and with it what shares its edges: the hover and the
/// pointer shape of the same field, the buttons in it.
fn grow_row(hitboxes: &mut [Hitbox], place: Bounds<Pixels>, main: usize, reach: Reach, clip: Bounds<Pixels>) {
    let control = hitboxes[main].seen();
    let named = place.top() + SAME < control.top();
    for (i, hitbox) in hitboxes.iter_mut().enumerate().filter(|(_, h)| !h.part.is_mark() && h.own.is_none() && h.drawn.is_none()) {
        let seen = hitbox.seen();
        if seen.is_empty() || !holds(control, seen) {
            continue;
        }
        let same = holds(seen, control);
        // Where a list cuts it off it ends.
        let top = (hitbox.bounds.top() - seen.top()).abs() < SAME && (seen.top() - control.top()).abs() < SAME;
        let bottom = (hitbox.bounds.bottom() - seen.bottom()).abs() < SAME && (seen.bottom() - control.bottom()).abs() < SAME;
        let (left, right) = if same { (place.left().min(seen.left()), place.right().max(seen.right())) } else { (seen.left(), seen.right()) };
        let top = if top && (same || !named) { reach.top } else { seen.top() };
        let bottom = if bottom { reach.bottom } else { seen.bottom() };
        let area = Bounds::from_corners(point(left, on_grid(top)), point(right, on_grid(bottom)));
        if area != seen {
            hitbox.grow(i, area, clip);
        }
    }
}
