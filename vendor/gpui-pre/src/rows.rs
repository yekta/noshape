//! NOSHAPE PATCH (agent design): a form without dead space between its rows (`InteractiveElement::shares_rows`).
//! Once its children are placed, what takes a click in them reaches to the middle of the space to the next such row above
//! and below, and to the form's edge. Unlike `joined.rs` this doesn't ask how the rows are nested: a field may stand
//! anywhere in its row. Only hit areas grow; an element's own copy of its hitbox keeps the place it is drawn at.

use crate::{Bounds, ContentMask, Hitbox, HitboxBehavior, Pixels, Window, point, px};
use smallvec::SmallVec;

/// Two rows further apart than this have something else between them.
const APART: Pixels = px(24.);

/// How far the first and the last row reach to the form's edge.
const EDGE: Pixels = px(16.);

/// How far a row reaches where nothing shares the space with it.
const ALONE: Pixels = px(4.);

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
        matches!(self, RowPart::Row | RowPart::Break)
    }
}

/// Where a hitbox was before it reached further.
#[derive(Clone, Debug)]
pub(crate) struct Drawn {
    bounds: Bounds<Pixels>,
    mask: ContentMask<Pixels>,
}

/// A row of a form: its place, and the hitbox that takes its presses (none: a break).
struct Row {
    place: Bounds<Pixels>,
    main: Option<usize>,
}

/// How far a row reaches above and below its place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Reach {
    above: Pixels,
    below: Pixels,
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

    /// Two neighbours, one above the other, with a space between them that neither takes, and how much of it is dead, in
    /// the most recently rendered frame. A line or a heading between them (`InteractiveElement::row_break`) may be dead.
    #[cfg(debug_assertions)]
    pub fn dead_gaps(&self) -> Vec<(crate::PressedItem, crate::PressedItem, Pixels)> {
        let frame = &self.rendered_frame;
        let takes = |p: crate::Point<Pixels>| {
            let hit = frame.hit_test(p);
            let here = hit.ids.into_iter().take(hit.hover_hitbox_count);
            here.filter_map(|id| frame.hitboxes.iter().find(|h| h.id == id)?.item.clone()).map(|i| i.drawn).collect::<SmallVec<[_; 4]>>()
        };
        let seen = |h: &&Hitbox| h.item.as_ref().is_some_and(|i| holds(h.content_mask.bounds, i.drawn) && takes(i.drawn.center()).contains(&i.drawn));
        let items: Vec<crate::PressedItem> = frame.hitboxes.iter().filter(seen).filter_map(|h| h.item.clone()).collect();
        let breaks: Vec<Bounds<Pixels>> = frame.hitboxes.iter().filter(|h| h.part == RowPart::Break).map(|h| h.seen()).collect();
        let mut dead = Vec::new();
        for above in &items {
            for below in &items {
                let (a, b) = (above.drawn, below.drawn);
                let (left, right) = (a.left().max(b.left()), a.right().min(b.right()));
                if right - left < px(4.) || b.top() - a.bottom() <= SAME || b.top() - a.bottom() > APART {
                    continue;
                }
                let gap = Bounds::from_corners(point(left, a.bottom()), point(right, b.top()));
                let between = |o: &Bounds<Pixels>| !o.intersect(&gap).is_empty() && !(holds(*o, a) && holds(*o, b));
                if breaks.iter().chain(items.iter().map(|i| &i.drawn)).any(between) {
                    continue;
                }
                let places = (0..f32::from(gap.size.height).round() as usize).map(|k| point(gap.center().x, gap.top() + px(k as f32 + 0.5)));
                let free = places.filter(|p| takes(*p).iter().all(|o| holds(*o, a) && holds(*o, b))).count();
                if free > 1 {
                    dead.push((above.clone(), below.clone(), px(free as f32)));
                }
            }
        }
        dead
    }
}

impl Hitbox {
    /// Its place without what it reaches in a form.
    #[cfg(any(test, feature = "test-support", debug_assertions))]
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

    fn grow(&mut self, area: Bounds<Pixels>, clip: Bounds<Pixels>) {
        self.own = Some(self.seen());
        self.drawn = Some(Drawn { bounds: self.bounds, mask: self.content_mask.clone() });
        self.bounds = area.union(&self.bounds);
        self.content_mask = ContentMask { bounds: area.intersect(&clip) };
    }
}

fn share(hitboxes: &mut [Hitbox], form: Bounds<Pixels>, clip: Bounds<Pixels>) {
    // A form in this one, or a view drawn from the last frame, has shared its rows already.
    for hitbox in hitboxes.iter_mut() {
        if let Some(drawn) = hitbox.drawn.take() {
            hitbox.bounds = drawn.bounds;
            hitbox.content_mask = drawn.mask;
            hitbox.own = None;
        }
    }
    let rows = rows(hitboxes);
    let places: SmallVec<[(Bounds<Pixels>, bool); 16]> = rows.iter().map(|r| (r.place, r.main.is_some())).collect();
    for (i, row) in rows.iter().enumerate() {
        let Some(main) = row.main else { continue };
        if rows.iter().any(|r| r.main.is_none() && holds(r.place, row.place)) {
            continue;
        }
        grow_row(hitboxes, row.place, main, reach(&places, i, form), clip);
    }
}

fn rows(hitboxes: &[Hitbox]) -> Vec<Row> {
    let visible = |h: &Hitbox| !h.seen().is_empty();
    let of = |part: RowPart| (0..hitboxes.len()).filter(move |i| hitboxes[*i].part == part && visible(&hitboxes[*i]));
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
        let inside = controls.iter().copied().filter(|c| holds(*place, hitboxes[*c].seen()));
        let Some(main) = inside.max_by(|a, b| area(*a).total_cmp(&area(*b))) else { continue };
        controls.retain(|c| *c != main && !holds(*place, hitboxes[*c].seen()));
        rows.push(Row { place: *place, main: Some(main) });
    }
    rows.extend(controls.into_iter().map(|i| Row { place: hitboxes[i].seen(), main: Some(i) }));
    rows
}

/// Whether `inner` lies in `outer`, but for a border.
fn holds(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - SAME && inner.right() <= outer.right() + SAME && inner.top() >= outer.top() - SAME && inner.bottom() <= outer.bottom() + SAME
}

/// How far row `i` of `rows` (its place, and whether it takes presses) reaches in `form`.
fn reach(rows: &[(Bounds<Pixels>, bool)], i: usize, form: Bounds<Pixels>) -> Reach {
    let own = rows[i].0;
    let beside = |b: &Bounds<Pixels>| b.left() + SAME < own.right() && own.left() + SAME < b.right();
    let others = || rows.iter().enumerate().filter(|(k, (b, _))| *k != i && beside(b)).map(|(_, row)| row);
    let to = |next: Option<(Pixels, bool)>, edge: Pixels| match next {
        Some((gap, takes)) if gap <= APART => if takes { gap.max(px(0.)) / 2. } else { gap.max(px(0.)) },
        None if edge >= px(0.) && edge <= EDGE => edge,
        _ => ALONE,
    };
    let nearest = |gaps: &mut dyn Iterator<Item = (Pixels, bool)>| gaps.reduce(|a, b| if b.0 < a.0 { b } else { a });
    let above = nearest(&mut others().filter(|(b, _)| b.center().y < own.center().y).map(|(b, takes)| (own.top() - b.bottom(), *takes)));
    let below = nearest(&mut others().filter(|(b, _)| b.center().y > own.center().y).map(|(b, takes)| (b.top() - own.bottom(), *takes)));
    Reach { above: to(above, own.top() - form.top()), below: to(below, form.bottom() - own.bottom()) }
}

/// Lets the control `main` answer for `place` and what it reaches, and with it what shares its edges: the hover and the
/// pointer shape of the same field, the buttons in it.
fn grow_row(hitboxes: &mut [Hitbox], place: Bounds<Pixels>, main: usize, reach: Reach, clip: Bounds<Pixels>) {
    let control = hitboxes[main].seen();
    let named = place.top() + SAME < control.top();
    for hitbox in hitboxes.iter_mut().filter(|h| !h.part.is_mark() && h.own.is_none() && h.drawn.is_none()) {
        let seen = hitbox.seen();
        if seen.is_empty() || !holds(control, seen) {
            continue;
        }
        let same = holds(seen, control);
        // Where a list cuts it off it ends.
        let top = (hitbox.bounds.top() - seen.top()).abs() < SAME && (seen.top() - control.top()).abs() < SAME;
        let bottom = (hitbox.bounds.bottom() - seen.bottom()).abs() < SAME && (seen.bottom() - control.bottom()).abs() < SAME;
        let (left, right) = if same { (place.left().min(seen.left()), place.right().max(seen.right())) } else { (seen.left(), seen.right()) };
        let above = if top && (same || !named) { place.top().min(seen.top()) - reach.above } else { seen.top() };
        let below = if bottom { place.bottom().max(seen.bottom()) + reach.below } else { seen.bottom() };
        let area = Bounds::from_corners(point(left, above), point(right, below));
        if area != seen {
            hitbox.grow(area, clip);
        }
    }
}
