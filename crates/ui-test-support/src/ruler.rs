//! Measures what a screen draws against the design system's five item sizes (docs/DESIGN.md).

use gpui::{AnyWindowHandle, AppContext as _, Bounds, Corners, CursorStyle, Hsla, Modifiers, MouseButton, PaintedItem, Pixels, Point, Quad, ScaledPixels, ScrollDelta, ScrollWheelEvent, Size, TestAppContext, Underline, VisualTestContext, point, px, size};
use gpui_base::input::TextBoxLook;
use std::collections::{BTreeMap, BTreeSet};

pub struct Ruler {
    /// Each size's height and rounding.
    steps: [(f32, f32); 5],
    /// What the fill of an item in a list is lower than the item, so that two never touch.
    gap: f32,
    /// Between a menu's or a small bar's edge and its items.
    room: f32,
    /// The boxes off the scale: height, rounding and width in tenths, and what has the same place.
    off: BTreeMap<(i32, i32, i32), Vec<String>>,
    /// Where the wide boxes of a list begin and end.
    column: Option<Bounds<Pixels>>,
    /// Those that begin or end elsewhere.
    beside: BTreeSet<String>,
    tool: Option<Bounds<Pixels>>,
    /// Settings whose field stands closer to or further from its name than the others.
    apart: BTreeSet<String>,
    /// Beside what is typed in a field with a box of its own, and in one that stands in ours.
    typed: [Pixels; 2],
    /// Fields whose text begins elsewhere.
    text: BTreeSet<String>,
    /// Lines that touch their card, each with the first moment it showed.
    lines: BTreeSet<String>,
    /// Rows, fields, buttons and texts closer to their card's side than its room.
    edges: BTreeSet<String>,
    /// Bare texts that begin where the fields and buttons of their card do, not further in.
    flush: BTreeSet<String>,
    /// Lines beside a switch between documents that are narrower or wider than it, or too close to a box.
    sources: BTreeSet<String>,
    /// Switches that end elsewhere than the fields of their card.
    switches: BTreeSet<String>,
    /// Icon buttons with a fill and square corners, in no joined row.
    square: BTreeSet<String>,
    /// Boxes whose corner isn't the one of what goes from side to side in them, and the room between.
    corners: BTreeSet<String>,
    /// Items that touch the one beside or under them, or share a line with one of another size or height on it.
    neighbours: BTreeSet<String>,
    /// What was measured in the smallest window already, and what ran out of it.
    small: BTreeSet<String>,
    cut: BTreeSet<String>,
    /// How high the document's tabs are that lie over the foot of the window.
    smallest: Size<Pixels>,
    tabs: f32,
    /// Cards the tabs lie over in the smallest window, and lists that show less than two rows there.
    under: BTreeSet<String>,
    low: BTreeSet<String>,
    /// Fields, buttons and names over each other that begin or end a little apart.
    ends: BTreeSet<String>,
    /// Names right under the field before them, and lines right over or under a box.
    tight: BTreeSet<String>,
    /// What was measured down to its last row already, with how much of it was out of sight.
    whole: BTreeSet<String>,
    out: BTreeSet<String>,
    /// Whether the window is a page, whose sheet is no dialog.
    page: bool,
    /// How a dialog's main button is filled, and those that scroll away.
    main: Vec<Hsla>,
    standing: Vec<Hsla>,
    away: BTreeSet<String>,
    /// How a field is filled, and what measures otherwise than the same thing in the other dialogs, by rule.
    field_fills: Vec<Hsla>,
    label: Option<Hsla>,
    labels: Vec<Bounds<Pixels>>,
    uneven: BTreeMap<&'static str, BTreeSet<String>>,
    /// What shows the hand and stays as it is under the pointer, and where that was first seen.
    unlit: BTreeMap<String, String>,
    /// Checkboxes that don't stand in the middle of their label's first line.
    checks: BTreeSet<String>,
    /// What takes a click and is drawn narrower or lower than the smallest item, and where that was first seen.
    tiny: BTreeMap<String, String>,
    dead: BTreeMap<String, String>,
    /// Nothing but `dead` is measured.
    only_gaps: bool,
}

mod even;

/// What takes a click and may be smaller than an item, by the start of its id: lines one drags, and marks in a row that is one click.
const MAY_BE_TINY: [&str; 5] = ["sm-splitter", "rel-col-split", "rel-split", "props-resize-", "rel-resize-"];

/// The tallest window `measure_whole` makes; what is longer is scrolled through.
const TALLEST: Pixels = px(6000.);

/// The smallest the app's window can be dragged to (`window.least-width`, `window.least-height`).
pub const SMALLEST: Size<Pixels> = Size { width: px(900.), height: px(560.) };

/// The windows of small laptops, in which every look's dialogs open whole.
const LAPTOPS: [Size<Pixels>; 2] = [Size { width: px(1440.), height: px(900.) }, Size { width: px(1280.), height: px(720.) }];

/// A field one types in as it is drawn: where its text stands, its box and the colour of the box's line.
#[derive(Debug)]
pub struct TypedField {
    pub text: Bounds<Pixels>,
    pub frame: Bounds<Pixels>,
    pub line: Hsla,
}

/// The fields one types in that `window` shows, from the top; `typed` is the room beside the text, as the app sets it.
pub fn fields(cx: &mut TestAppContext, window: AnyWindowHandle, typed: [Pixels; 2]) -> Vec<TypedField> {
    crate::assert_look_asked();
    let [side, bare] = typed;
    cx.update(|cx| cx.set_global(TextBoxLook { side, bare }));
    cx.update_window(window, |_, w, _| w.refresh()).unwrap();
    cx.run_until_parked();
    let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let mut fields = typed_fields(&quads, scale, &VisualTestContext::from_window(window, cx).named_areas());
    fields.sort_by(|a, b| f32::from(a.text.top()).total_cmp(&f32::from(b.text.top())));
    fields
}

fn typed_fields(quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)]) -> Vec<TypedField> {
    let field = |text: Bounds<Pixels>| {
        let [left, right, middle] = [text.left(), text.right(), text.center().y].map(f32::from);
        let boxes = quads.iter().filter(|q| !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.)).filter(|q| {
            let [l, r, t, b] = [q.bounds.left(), q.bounds.right(), q.bounds.top(), q.bounds.bottom()].map(|v| v.0 / scale);
            // A list cuts off the field that is scrolled out behind this one.
            let seen = q.bounds.intersect(&q.content_mask.bounds);
            let seen = seen.top().0 / scale < middle && seen.bottom().0 / scale > middle;
            seen && l <= left && r + 1. >= right && t < middle && b > middle && (18. ..=50.).contains(&(b - t)) && q.corner_radii.top_left.0 > 0.
        });
        // (Its own box is the narrowest one: a page over a field can hold a wider one at the same place.)
        let wide = |q: &&Quad| q.bounds.size.width.0;
        let frame = boxes.min_by(|a, b| wide(a).total_cmp(&wide(b)))?;
        // A box's fill and its line are drawn apart.
        let line = quads.iter().filter(|q| q.bounds == frame.bounds && q.border_widths.top.0 > 0.).map(|q| q.border_color).find(|c| c.a > 0.);
        Some(TypedField { text, frame: frame.bounds.map(|v| px(v.0 / scale)), line: line.unwrap_or(gpui::transparent_black()) })
    };
    areas.iter().filter(|(n, _)| n.starts_with("typed-")).filter_map(|(_, text)| field(*text)).collect()
}

/// Between a setting's name and its field (`space.xs`).
const NAME_GAP: f32 = 4.;
/// What a dialog's line keeps free above and below it (less the line itself, and half a pixel where a row is centred).
const LINE_ROOM: f32 = 8.;
/// Two rounded shapes no further apart than this turn round one centre.
const CORNER_ROOM: f32 = 8.1;
/// The least room between a field and the name of the next setting (`form.gap`, less what a name's line has over its letters).
const NAME_ROOM: f32 = 6.4;
/// Two ends further apart than this are two columns; what is closer was meant to be one.
const ONE_COLUMN: f32 = 3.1;
/// How wide and high a switch is.
const SWITCH: [f32; 2] = [36., 20.];

/// What the narrowest card, a menu, keeps between its side and its rows (`row.side`).
const SHAPE_ROOM: f32 = 4.;
/// And its rows' text (`text-inset` further in).
const TEXT_ROOM: f32 = 12.;

/// Gives the window another size, drawn twice: a list that takes the room left over learns it from the first.
fn resize(cx: &mut TestAppContext, window: AnyWindowHandle, to: Size<Pixels>) {
    VisualTestContext::from_window(window, cx).simulate_resize(to);
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
        cx.run_until_parked();
    }
}

/// Draws the window twice: a list that takes the room left over learns it from the first.
fn redraw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx)
        })
        .unwrap();
        cx.run_until_parked();
    }
}

/// Scrolls the list shown in `seen`.
fn wheel(cx: &mut TestAppContext, window: AnyWindowHandle, seen: Bounds<Pixels>, by: Pixels) {
    let delta = ScrollDelta::Pixels(point(px(0.), by));
    let mut there = VisualTestContext::from_window(window, cx);
    there.simulate_event(ScrollWheelEvent { position: seen.center(), delta, ..Default::default() });
    // A wheel says where the pointer is and lights nothing: what lies there now is only lit by a move.
    there.simulate_mouse_move(seen.center(), None, Modifiers::default());
    redraw(cx, window);
}

/// The boxes with rows out of sight: as much as is seen of each, and how much is not.
fn scrolled(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<(Bounds<Pixels>, Pixels)> {
    let boxes = cx.update_window(window, |_, w, _| w.scrolled_boxes()).unwrap().into_iter().map(|(seen, most)| (seen, most.y));
    boxes.filter(|(seen, most)| *most > px(0.5) && seen.size.width > px(16.) && seen.size.height > px(16.)).collect()
}

/// The cards that cast a shadow: dialogs, panels and menus.
fn dialogs(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<Bounds<Pixels>> {
    let (scale, shadows) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_shadows())).unwrap();
    shadows.iter().filter(|s| s.inset == 0).map(|s| s.element_bounds.map(|v| px(v.0 / scale))).collect()
}

/// Where the item that takes the pointer in `area` draws its shape: a tab's area reaches over the gaps beside it, and a
/// row in a card stands in from the card's sides.
#[cfg(debug_assertions)]
fn drawn_shape(cx: &mut TestAppContext, window: AnyWindowHandle, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let wide = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
    let within = |b: &Bounds<Pixels>| {
        let room = area.dilate(px(0.5));
        room.contains(&b.origin) && room.contains(&b.bottom_right()) && b.contains(&area.center())
    };
    let items = cx.update_window(window, |_, w, _| w.pressed_items()).unwrap();
    let shapes = items.into_iter().filter(|(item, seen)| within(&item.drawn.intersect(seen)));
    let own = shapes.max_by(|(a, _), (b, _)| wide(&a.drawn).total_cmp(&wide(&b.drawn)));
    own.map_or(area, |(item, _)| Bounds::from_corners(item.drawn.origin + item.inset, item.drawn.bottom_right() - item.inset))
}

/// The whole item that takes a click in the middle of `area`: a name with a hint of its own is a part of its field.
#[cfg(debug_assertions)]
fn click_target(cx: &mut TestAppContext, window: AnyWindowHandle, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let top = cx.update_window(window, |_, w, _| w.pressed_item_at(area.center())).unwrap();
    top.map_or(area, |(item, seen)| item.drawn.intersect(&seen))
}

#[cfg(not(debug_assertions))]
fn click_target(_: &mut TestAppContext, _: AnyWindowHandle, area: Bounds<Pixels>) -> Bounds<Pixels> {
    area
}

#[cfg(not(debug_assertions))]
fn drawn_shape(_: &mut TestAppContext, _: AnyWindowHandle, area: Bounds<Pixels>) -> Bounds<Pixels> {
    area
}

/// The cards of a page but the largest, its sheet. (A card is listed once for each layer of its shadow.)
fn over_the_sheet(mut cards: Vec<Bounds<Pixels>>) -> Vec<Bounds<Pixels>> {
    let area = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
    if let Some(sheet) = cards.iter().copied().max_by(|a, b| area(a).total_cmp(&area(b))) {
        cards.retain(|card| *card != sheet);
    }
    cards
}

fn holds(outer: &Bounds<Pixels>, inner: &Bounds<Pixels>) -> bool {
    outer.left() <= inner.left() && outer.top() <= inner.top() && outer.right() >= inner.right() && outer.bottom() >= inner.bottom()
}

fn most_hidden(boxes: &[(Bounds<Pixels>, Pixels)]) -> Pixels {
    boxes.iter().fold(px(0.), |most, (_, hidden)| most.max(*hidden))
}

/// The width of `text` in the app's font over its width in a test, where every letter is 0.6 em wide.
fn as_drawn(text: &str) -> f32 {
    drawn_in(text, include_bytes!("../../app/assets/fonts/DMSans-Regular.ttf"))
}

fn drawn_in(text: &str, face: &[u8]) -> f32 {
    let face = ttf_parser::Face::parse(face, 0).expect("the app's font");
    let em = f32::from(face.units_per_em());
    let wide = |c| face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)).map_or(0.6, |w| f32::from(w) / em);
    text.chars().map(wide).sum::<f32>() / (0.6 * text.chars().count().max(1) as f32)
}

/// How wide each letter of a font of the app is, `size` px high.
fn letters(font: &'static [u8], size: f32) -> impl Fn(char) -> f32 {
    let face = ttf_parser::Face::parse(font, 0).expect("the app's font");
    move |c| face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)).map_or(size, |w| f32::from(w) / f32::from(face.units_per_em()) * size)
}

/// How wide `text` is in the app's letters, `size` high; a test's own text has letters of one width.
pub fn width_as_drawn(text: &str, size: Pixels) -> Pixels {
    px(text.chars().map(letters(include_bytes!("../../app/assets/fonts/DMSans-Regular.ttf"), size.into())).sum())
}

/// How many lines `text` takes in the bold letters of a dialog's title, `size` px high, in a box `width` px wide, broken where GPUI
/// breaks a text; None where a word alone is wider.
pub(crate) fn lines_as_drawn(text: &str, size: f32, width: f32) -> Option<usize> {
    let wide = letters(include_bytes!("../../app/assets/fonts/DMSans-SemiBold.ttf"), size);
    let stays = |c: char| c.is_ascii_alphanumeric() || ('\u{c0}'..='\u{24f}').contains(&c) || " -_.'’,:;!)…".contains(c);
    let (mut words, mut before) = (Vec::new(), ' ');
    for c in text.chars() {
        if words.is_empty() || !stays(c) || (before == ' ' && c != ' ') {
            words.push(0.);
        }
        *words.last_mut()? += wide(c);
        before = c;
    }
    let (mut lines, mut line) = (1, 0.);
    for word in words {
        if word > width {
            return None;
        }
        if line + word > width {
            (lines, line) = (lines + 1, 0.);
        }
        line += word;
    }
    Some(lines)
}

/// A tick or a sign with the main button's fill is narrower.
const MAIN_WIDTH: f32 = 40.;

/// Alike to less than one of a channel's 255 steps.
fn same_colour(a: Hsla, b: Hsla) -> bool {
    let (a, b) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
    [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a].iter().all(|d| d.abs() < 0.002)
}

/// The side of a checkbox (crates/ui, modal.rs), and how far its label begins from it at most.
const CHECK: f32 = 13.;
const CHECK_ROOM: f32 = 16.;

/// What is drawn round `at` and under the words of `area`: each shape's place and colours.
fn drawn_at(cx: &mut TestAppContext, window: AnyWindowHandle, area: Bounds<Pixels>) -> Vec<String> {
    let (scale, quads, lines) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads(), w.painted_underlines())).unwrap();
    shapes_at(&quads, &lines, scale, area)
}

fn shapes_at(quads: &[Quad], lines: &[Underline], scale: f32, area: Bounds<Pixels>) -> Vec<String> {
    let seen = |b: Bounds<ScaledPixels>, mask: Bounds<ScaledPixels>| b.intersect(&mask).map(|v| px(v.0 / scale));
    // A line with nothing in it is drawn in four strips, none of which reaches the middle.
    let line = |q: &Quad| q.background.is_transparent() && q.border_color.a > 0. && q.bounds.map(|v| px(v.0 / scale)).contains(&area.center()) && seen(q.bounds, q.content_mask.bounds).intersects(&area);
    // A slider's knob stands anywhere along its thin track, which runs through the middle.
    let level = |b: Bounds<Pixels>| (b.center().y - area.center().y).abs() < px(6.);
    let track = quads.iter().any(|q| {
        let b = seen(q.bounds, q.content_mask.bounds);
        b.size.height <= px(6.) && b.size.width > area.size.width / 2. && b.intersects(&area) && level(b)
    });
    let knob = |q: &Quad| {
        let b = seen(q.bounds, q.content_mask.bounds);
        track && b.intersects(&area) && level(b) && (b.size.width - b.size.height).abs() < px(1.)
    };
    let shapes = quads.iter().filter(|q| line(q) || knob(q) || seen(q.bounds, q.content_mask.bounds).contains(&area.center()));
    let lines = lines.iter().filter(|l| seen(l.bounds, l.content_mask.bounds).intersects(&area));
    shapes.map(|q| format!("{:?} {:?} {:?}", q.bounds, q.background, q.border_color)).chain(lines.map(|l| format!("{:?} {:?}", l.bounds, l.color))).collect()
}

impl Ruler {
    pub fn new(steps: [(f32, f32); 5], gap: f32, room: f32, typed: [Pixels; 2]) -> Self {
        crate::assert_look_asked();
        Self { only_gaps: std::env::var(crate::THEME).is_ok_and(|look| look == "classic"), ..Self::of(steps, gap, room, typed) }
    }

    fn of(steps: [(f32, f32); 5], gap: f32, room: f32, typed: [Pixels; 2]) -> Self {
        Self { steps, gap, room, typed, text: BTreeSet::new(), off: BTreeMap::new(), column: None, tool: None, beside: BTreeSet::new(), apart: BTreeSet::new(), lines: BTreeSet::new(), edges: BTreeSet::new(), flush: BTreeSet::new(), sources: BTreeSet::new(), switches: BTreeSet::new(), corners: BTreeSet::new(), neighbours: BTreeSet::new(), small: BTreeSet::new(), cut: BTreeSet::new(), smallest: SMALLEST, tabs: 0., under: BTreeSet::new(), low: BTreeSet::new(), ends: BTreeSet::new(), tight: BTreeSet::new(), whole: BTreeSet::new(), out: BTreeSet::new(), main: Vec::new(), away: BTreeSet::new(), page: false, field_fills: Vec::new(), label: None, labels: Vec::new(), uneven: BTreeMap::new(), square: BTreeSet::new(), unlit: BTreeMap::new(), checks: BTreeSet::new(), standing: Vec::new(), tiny: BTreeMap::new(), dead: BTreeMap::new(), only_gaps: false }
    }

    /// From now on every measuring also notes what is as wide as the list in `column` (its rows, search field, dividers
    /// and bars) and doesn't begin and end with it. None: no more.
    pub fn list(&mut self, column: Option<Bounds<Pixels>>) {
        self.column = column;
    }

    /// The button that shares its line with the list's search field: the field may end before the list where the button ends with it.
    pub fn list_tool(&mut self, tool: Bounds<Pixels>) {
        self.tool = Some(tool);
    }

    fn measure_sides(&mut self, quads: &[Quad], scale: f32, what: &str) {
        let Some(column) = self.column else { return };
        let (from, to, wide) = (f32::from(column.left()), f32::from(column.right()), f32::from(column.size.width));
        for q in quads {
            let (left, right) = (q.bounds.left().0 / scale, q.bounds.right().0 / scale);
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.);
            let middle = (q.bounds.top().0 + q.bounds.bottom().0) / 2. / scale;
            let tool = self.tool.filter(|t| (f32::from(t.center().y) - middle).abs() < 0.6 && f32::from(t.left()) >= right);
            let (before, after) = (left - from, tool.map_or(right, |t| f32::from(t.right())) - to);
            // The card round the list, what is beside it, and the rows of an open group, which begin further in.
            let other = right - left < wide * 0.6 || before < -7.5 || after > 7.5 || before > 14.;
            if drawn && !other && (before.abs() > 0.6 || after.abs() > 0.6) {
                self.beside.insert(format!("{what}: {:.0} high at {:.0}: {before:+.1} and {after:+.1}", q.bounds.size.height.0 / scale, q.bounds.top().0 / scale));
            }
        }
    }

    /// Notes every setting's name whose field doesn't begin [`NAME_GAP`] below it.
    fn measure_names(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], hidden: &[(Bounds<Pixels>, Pixels)], what: &str) {
        // A name scrolled out of its dialog has none of the boxes that show there.
        let cut: BTreeSet<&str> = areas.iter().filter_map(|(n, _)| n.strip_prefix("cut-")).collect();
        for (_, name) in areas.iter().filter(|(n, b)| n.starts_with("form-label-") && b.size.height > px(1.) && !cut.contains(n.as_str())) {
            let [left, right, end] = [name.left(), name.right(), name.bottom()].map(f32::from);
            let drawn = |q: &&Quad| !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.);
            // A tooltip lies over the settings and belongs to none.
            let tooltip = |q: &&Quad| {
                let place = q.bounds.map(|v| px(v.0 / scale));
                // (A plain one is named at its text, in the middle of its box.)
                let around = |text: &Bounds<Pixels>| {
                    let (off, room) = (text.center() - place.center(), place.size.width - text.size.width);
                    off.x.abs() < px(0.6) && off.y.abs() < px(0.6) && room >= px(0.) && room < px(20.)
                };
                areas.iter().any(|(n, tip)| n == "tip-text" && around(tip) || n == "kit-tip" && tip.contains(&place.center()) && tip.size.width >= place.size.width || n == "placed-tooltip" && (tip.origin.x - place.origin.x).abs() < px(0.6) && (tip.origin.y - place.origin.y).abs() < px(0.6) && (tip.size.width - place.size.width).abs() < px(0.6))
            };
            // The card it stands on: a page's boxes behind a dialog, or under its end, are no fields of its.
            // A dialog's (60 px and more) may end right under the name, where the rest is scrolled away.
            let holds = |q: &&Quad| {
                let [l, r, t, b] = [q.bounds.left(), q.bounds.right(), q.bounds.top(), q.bounds.bottom()].map(|v| v.0 / scale);
                l <= left && r >= right && t <= f32::from(name.top()) && (b > end + 14. || (b - t >= 60. && b >= end))
            };
            let card = quads.iter().filter(|q| !q.background.is_transparent()).filter(holds).max_by_key(|q| q.order);
            // What stands over a scrolled list has its settings pass under it.
            let list = hidden.iter().map(|(seen, _)| seen).find(|seen| seen.contains(&name.center()));
            let beyond = |q: &&Quad| list.is_some_and(|seen| q.bounds.bottom().0 / scale <= f32::from(seen.top()) + 0.1);
            // The last box over it is the setting's before it.
            let above = quads.iter().filter(drawn).filter(|q| !beyond(q)).filter(|q| card.is_none_or(|c| q.order > c.order && q.bounds.top() >= c.bounds.top())).filter(|q| !tooltip(q)).filter(|q| {
                let [l, r, h] = [q.bounds.left(), q.bounds.right(), q.bounds.size.height].map(|v| v.0 / scale);
                l < right && r > left && (17.5..=58.).contains(&h) && q.bounds.intersect(&q.content_mask.bounds) == q.bounds
            });
            let over = above.map(|q| (f32::from(name.top()) - q.bounds.bottom().0 / scale, q)).filter(|(room, _)| (-0.5..NAME_ROOM).contains(room)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((room, q)) = over {
                let [x, w, h] = [q.bounds.left(), q.bounds.size.width, q.bounds.size.height].map(|v| v.0 / scale);
                self.tight.insert(format!("{what}: a name at {left:.0},{:.0} is {room:.1} under a box {w:.0} by {h:.0} at {x:.0}", f32::from(name.top())));
            }
            // The first box under it: further away than half a row is the next setting's.
            let below = quads.iter().filter(drawn).filter(|q| card.is_none_or(|c| q.order > c.order && q.bounds.top() < c.bounds.bottom())).filter(|q| !tooltip(q)).filter(|q| q.bounds.left().0 / scale < right && q.bounds.right().0 / scale > left && q.bounds.size.height.0 / scale > 17.5);
            let below = below.map(|q| (q.bounds.top().0 / scale - end, q)).filter(|(gap, _)| (-0.5..14.).contains(gap));
            let Some((gap, q)) = below.min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
            if (gap - NAME_GAP).abs() > 0.6 {
                let [x, w, h] = [q.bounds.left(), q.bounds.size.width, q.bounds.size.height].map(|v| v.0 / scale);
                self.apart.insert(format!("{what}: {gap:.1} under the name at {left:.0},{:.0}: a box {w:.0} by {h:.0} at {x:.0}", f32::from(name.top())));
            }
        }
    }

    /// Notes every field whose text doesn't begin where a dropdown's does: its side and the box's line of 1 px. What stands
    /// behind a sign begins further in, and a table's cell, which has square corners, where the cell's text does.
    fn measure_typed(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let side = f32::from(self.typed[0]) + 1.;
        for TypedField { text, frame, .. } in typed_fields(quads, scale, areas) {
            let from = f32::from(text.left() - frame.left());
            if from < side + 5. && (from - side).abs() > 0.6 {
                let around = areas.iter().filter(|(n, b)| !n.starts_with("typed-") && b.contains(&text.center()));
                let size = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
                let around = around.min_by(|a, b| size(&a.1).total_cmp(&size(&b.1))).map_or("nothing named", |(n, _)| n.as_str());
                let [x, y, w, h] = [text.left(), text.top(), frame.size.width, frame.size.height].map(f32::from);
                self.text.insert(format!("{what}: {from:.1} in at {x:.0},{y:.0}, a box {w:.0} by {h:.0} in {around}"));
            }
        }
    }

    /// Notes every line of a dialog with a switch between documents that isn't as wide as the switch, or has a box closer
    /// than [`LINE_ROOM`] over or under it. (A header's own buttons and the rows of a list keep their own room.)
    fn measure_source_lines(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let place = |q: &Quad| {
            let seen = q.bounds.intersect(&q.content_mask.bounds);
            [seen.left(), seen.top(), seen.right(), seen.bottom()].map(|v| v.0 / scale)
        };
        for (_, tabs) in areas.iter().filter(|(n, _)| n == "source-tabs") {
            let [start, over, end, under] = [tabs.left(), tabs.top(), tabs.right(), tabs.bottom()].map(f32::from);
            let card = |q: &&Quad| {
                let [l, t, r, b] = place(q);
                q.corner_radii.top_left.0 / scale > 11. && !q.background.is_transparent() && l <= start && r >= end && t <= over && b >= under
            };
            let Some(card) = quads.iter().filter(card).max_by_key(|q| q.order) else { continue };
            let [left, top, right, bottom] = place(card);
            let within = |q: &&Quad| {
                let [l, t, r, b] = place(q);
                q.order >= card.order && l >= left - 0.6 && r <= right + 0.6 && t >= top && b <= bottom && !q.background.is_transparent()
            };
            let boxes: Vec<_> = quads.iter().filter(within).map(place).filter(|[l, t, r, b]| (17.5..=58.).contains(&(b - t)) && r - l >= 16.).collect();
            for [l, t, r, b] in quads.iter().filter(within).map(place).filter(|[l, t, r, b]| (0.4..=2.1).contains(&(b - t)) && r - l >= (right - left) * 0.6) {
                // Over both columns of a dialog, whose left one has the switch and a line at its side: as far from the card's right.
                let columns = (l - start).abs() < 0.6 && ((right - r) - (l - left)).abs() < 0.6 && quads.iter().filter(|q| q.order >= card.order).any(|q| {
                    let [_, over, side, under] = place(q);
                    q.border_widths.right.0 > 0. && q.border_color.a > 0. && side > end && side < r - 100. && under - over > (bottom - top) / 2.
                });
                if ((l - start).abs() > 0.6 || (r - end).abs() > 0.6) && !columns {
                    self.sources.insert(format!("{what}: a line at {t:.0} from {l:.1} to {r:.1}, the switch from {start:.1} to {end:.1}"));
                }
                if t > under + 100. {
                    continue;
                }
                let above = boxes.iter().filter(|x| t > over && x[3] <= t + 0.6).map(|x| t - x[3]).fold(f32::MAX, f32::min);
                let below = boxes.iter().filter(|x| x[1] >= b - 0.6).map(|x| x[1] - b).fold(f32::MAX, f32::min);
                if above.min(below) < LINE_ROOM - 1.1 {
                    self.sources.insert(format!("{what}: a line at {t:.0} with {above:.1} over it and {below:.1} under it"));
                }
            }
        }
    }

    /// Notes every switch whose row ends elsewhere than a field over or under it, all of them near the card's right side.
    /// The row takes the click as a whole; the switch stands as far from its end as from its top. Every field ends where the
    /// rows do, also one beside its name. Those in a box of their own don't count.
    fn measure_switches(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let place = |q: &Quad| {
            let seen = q.bounds.intersect(&q.content_mask.bounds);
            [seen.left(), seen.top(), seen.right(), seen.bottom()].map(|v| v.0 / scale)
        };
        let filled = |q: &&Quad| !q.background.is_transparent();
        let [track_wide, track_high] = SWITCH;
        let inside = (self.steps[2].0 - track_high) / 2.;
        let track = |q: &&Quad| {
            let [w, h, r] = [q.bounds.size.width.0, q.bounds.size.height.0, q.corner_radii.top_left.0].map(|v| v / scale);
            (w - track_wide).abs() < 0.1 && (h - track_high).abs() < 0.1 && r >= h / 2.
        };
        let tracks: Vec<_> = quads.iter().filter(filled).filter(track).map(place).collect();
        // The lit row of a switch is no field, whatever name stands beside it in the dialog's other column.
        let lit_row = |[l, t, r, b]: [f32; 4]| tracks.iter().any(|&[left, top, right, bottom]| l <= left && t <= top && r >= right && b >= bottom);
        for q in quads.iter().filter(filled).filter(track) {
            let [left, top, right, bottom] = place(q);
            let around = |c: &&Quad| {
                let [l, t, r, b] = place(c);
                c.corner_radii.top_left.0 / scale > 11. && r - l >= 160. && b - t >= 60. && c.order <= q.order && l <= left && r >= right && t <= top && b >= bottom
            };
            let Some(card) = quads.iter().filter(filled).filter(around).max_by_key(|c| c.order) else { continue };
            let [from, over, to, under] = place(card);
            // The box round a group of rows, whose switches and fields end where the box lets them.
            let groups: Vec<_> = quads.iter().filter(filled).filter(|g| g.order >= card.order && (3. ..=11.).contains(&(g.corner_radii.top_left.0 / scale))).map(place).filter(|[l, t, r, b]| b - t > 44. && r - l < to - from).collect();
            let group = |[l, t, r, b]: [f32; 4]| groups.iter().copied().filter(|&[from, over, to, under]| from < l - 1. && over <= t && to > r + 1. && under >= b).min_by(|a, b| (a[2] - a[0]).total_cmp(&(b[2] - b[0])));
            let own = group([left, top, right, bottom]);
            // A field, not the fill of a list's row, which goes further out.
            let ends: Vec<_> = quads.iter().filter(filled).filter(|f| f.order >= card.order).map(place).filter(|field| group(*field) == own).filter(|&[l, t, r, b]| {
                (27.5..=40.5).contains(&(b - t)) && r - l >= 50. && l >= from && t >= over && b <= under && (8. ..=30.).contains(&(to - r))
            }).collect();
            let last = |&[_, t, r, b]: &[f32; 4]| !quads.iter().filter(filled).filter(|q| q.order >= card.order).map(place).any(|[start, top, end, foot]| start >= r - 0.5 && end <= to && top < (t + b) / 2. && foot > (t + b) / 2.);
            // Not the lit one of a wide field's choices.
            let whole = |&[l, t, r, b]: &[f32; 4]| !ends.iter().any(|&[from, over, to, under]| from <= l && over <= t && to >= r && under >= b && to - from > r - l + 0.6);
            let off = |field: &[f32; 4]| right + inside - field[2];
            let furthest = ends.iter().filter(|f| !lit_row(**f) && last(f) && whole(f) && (0.6..24.).contains(&off(f).abs())).max_by(|a, b| off(a).abs().total_cmp(&off(b).abs()));
            let Some(&[l, t, r, b]) = furthest else { continue };
            let off = right + inside - r;
            let middle = point(px((left + right) / 2.), px((top + bottom) / 2.));
            let room = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
            let named = areas.iter().filter(|(_, b)| b.contains(&middle)).min_by(|a, b| room(&a.1).total_cmp(&room(&b.1))).map_or("nothing named", |(n, _)| n.as_str());
            self.switches.insert(format!("{what}: in {named} at {top:.0}: {off:+.1}, {:.1} from the card, by a box {:.0} by {:.0} at {l:.0},{t:.0}", to - right, r - l, b - t));
        }
    }

    /// Notes every line that touches the card it lies in, or one beside it: a divider ends where the card's texts do.
    fn measure_lines(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let place = |q: &Quad| {
            let seen = q.bounds.intersect(&q.content_mask.bounds);
            [seen.left(), seen.top(), seen.right(), seen.bottom()].map(|v| v.0 / scale)
        };
        let card = |q: &&Quad| q.corner_radii.top_left.0 / scale > 11. && !q.background.is_transparent() && q.bounds.size.width.0 / scale >= 160. && q.bounds.size.height.0 / scale >= 60.;
        let cards: Vec<_> = quads.iter().filter(card).map(|q| (place(q), q.background, q.order)).collect();
        for q in quads {
            let [left, top, right, bottom] = place(q);
            let [over, under, before, after] = [q.border_widths.top, q.border_widths.bottom, q.border_widths.left, q.border_widths.right].map(|w| w.0 > 0. && q.border_color.a > 0.);
            let filled = !q.background.is_transparent();
            let (flat, upright) = (bottom - top <= 2.1 && filled, right - left <= 2.1 && filled);
            let mut lines = Vec::new();
            if flat || (over != under && !before && !after) {
                let y = if under { bottom - 0.5 } else { top + 0.5 };
                lines.push(([left, right], y, true));
            }
            if upright || (before != after && !over && !under) {
                let x = if after { right - 0.5 } else { left + 0.5 };
                lines.push(([top, bottom], x, false));
            }
            for ([from, to], at, lying) in lines.into_iter().filter(|([from, to], ..)| to - from >= 28.) {
                let along = |[l, t, r, b]: [f32; 4]| if lying { ([l, r], [t, b]) } else { ([t, b], [l, r]) };
                let size = |[l, t, r, b]: [f32; 4]| (r - l) * (b - t);
                let round = cards.iter().filter(|(.., order)| *order <= q.order).filter(|(c, ..)| {
                    let ([start, end], [near, far]) = along(*c);
                    start <= from + 0.6 && end >= to - 0.6 && near <= at && far >= at
                });
                let Some((c, ground, _)) = round.min_by(|a, b| size(a.0).total_cmp(&size(b.0))) else { continue };
                let ([start, end], _) = along(*c);
                if (from - start >= 4. && end - to >= 4.) || (filled && q.background == *ground) {
                    continue;
                }
                let middle = if lying { point(px((from + to) / 2.), px(at)) } else { point(px(at), px((from + to) / 2.)) };
                let room = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
                let around = areas.iter().filter(|(n, b)| !n.starts_with("typed-") && b.contains(&middle));
                let around = around.min_by(|a, b| room(&a.1).total_cmp(&room(&b.1))).map_or("nothing named", |(n, _)| n.as_str());
                let way = if lying { "lying" } else { "upright" };
                let line = format!(": {way} at {at:.0}, {from:.0} to {to:.0} in a card {start:.0} to {end:.0}, in {around}");
                if !self.lines.iter().any(|l| l.ends_with(&line)) {
                    self.lines.insert(format!("{what}{line}"));
                }
            }
        }
    }

    /// Notes every row, field, button and text that stands closer to its card's left or right side than the card's room
    /// (docs/DESIGN.md "Text and shapes").
    fn measure_edges(&mut self, items: &[PaintedItem], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let cards: Vec<_> = items.iter().enumerate().filter_map(|(at, item)| {
            let PaintedItem::Quad(q) = item else { return None };
            let card = q.corner_radii.top_left.0 / scale > 11. && q.background.as_solid().is_some_and(|c| c.a > 0.9) && q.bounds.size.width.0 / scale >= 160. && q.bounds.size.height.0 / scale >= 60.;
            card.then(|| (at, q.bounds.map(|v| px(v.0 / scale)), q.background))
        }).collect();
        for (at, item) in items.iter().enumerate() {
            let (bounds, seen, need, fill, name) = match item {
                PaintedItem::Quad(q) => {
                    let bounds = q.bounds.map(|v| px(v.0 / scale));
                    let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.left.0 > 0.);
                    if !drawn || bounds.size.width < px(16.) || !(px(17.5)..=px(58.)).contains(&bounds.size.height) {
                        continue;
                    }
                    (bounds, q.content_mask.bounds.map(|v| px(v.0 / scale)), SHAPE_ROOM, Some(q.background), format!("a shape {:.0} high at {:.0}", f32::from(bounds.size.height), f32::from(bounds.top())))
                }
                PaintedItem::Text { text, bounds, seen } => (*bounds, *seen, TEXT_ROOM, None, format!("{text:?}")),
            };
            let middle = bounds.center();
            let tooltip = |(n, b): &(String, Bounds<Pixels>)| matches!(n.as_str(), "placed-tooltip" | "kit-tip" | "tip-text") && b.contains(&middle);
            if !seen.contains(&middle) || areas.iter().any(tooltip) {
                continue;
            }
            // The card on top there: what was painted before it lies behind.
            let Some((card_at, card, ground)) = cards.iter().rfind(|(_, c, _)| c.contains(&middle)) else { continue };
            // In the middle of a tab as wide as its neighbours a text's own width counts, which a test's wide letters exceed.
            // (A box made to measure keeps 8 px and more beside its text.)
            let spare = match item {
                PaintedItem::Text { text, .. } => {
                    let tab = items[..at].iter().filter_map(|i| if let PaintedItem::Quad(q) = i { Some(q.bounds.map(|v| px(v.0 / scale))) } else { None });
                    let tab = tab.filter(|b| b.contains(&middle) && b.size.height <= px(58.)).min_by(|a, b| f32::from(a.size.width).total_cmp(&f32::from(b.size.width)));
                    let centred = tab.is_some_and(|b| (b.center().x - middle.x).abs() < px(0.6) && b.size.width < bounds.size.width + px(16.));
                    if centred { f32::from(bounds.size.width) * (1. - as_drawn(text)) / 2. } else { 0. }
                }
                PaintedItem::Quad(_) => 0.,
            };
            let (before, after) = (f32::from(bounds.left() - card.left()) + spare, f32::from(card.right() - bounds.right()) + spare);
            // What reaches out of the card is another's, or cut there.
            if *card_at >= at || before < -0.6 || after < -0.6 || fill.is_some_and(|f| f == *ground) || before.min(after) >= need - 0.6 {
                continue;
            }
            let room = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
            let around = areas.iter().filter(|(n, b)| !n.starts_with("typed-") && b.contains(&middle));
            let around = around.min_by(|a, b| room(&a.1).total_cmp(&room(&b.1)));
            // A table wider than its card is cut at the card's side, wherever that is in a column: the text's own cell or row goes on.
            let goes_on = |(_, b): &&(String, Bounds<Pixels>)| {
                if after < before { seen.right() <= card.right() + px(0.6) && b.right() > bounds.right() + px(need) && b.right() > card.right() + px(0.6) } else { seen.left() >= card.left() - px(0.6) && b.left() < bounds.left() - px(need) && b.left() < card.left() - px(0.6) }
            };
            if fill.is_none() && around.as_ref().is_some_and(goes_on) {
                continue;
            }
            let around = around.map_or("nothing named", |(n, _)| n.as_str());
            let place = format!(": {name} {before:.1} and {after:.1} from the sides of a card {:.0} wide, in {around}", f32::from(card.size.width));
            if !self.edges.iter().any(|l| l.ends_with(&place)) {
                self.edges.insert(format!("{what}{place}"));
            }
        }
    }

    /// Notes every bare text at a card's left side that begins where the card's fields and buttons do (docs/DESIGN.md "Text and shapes").
    /// In a card with switches they begin where the switches' texts do.
    fn measure_flush(&mut self, items: &[PaintedItem], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let shapes: Vec<_> = items.iter().enumerate().filter_map(|(at, item)| {
            let PaintedItem::Quad(q) = item else { return None };
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.);
            (drawn && q.corner_radii.top_left.0 > 0.).then(|| (at, q.bounds.map(|v| px(v.0 / scale)), q.corner_radii.top_left.0 / scale > 11.))
        }).collect();
        // The texts of a card's switches, each at the left of a line that ends in one.
        let [track_wide, track_high] = SWITCH;
        let labels: Vec<_> = items.iter().filter_map(|item| {
            let PaintedItem::Text { bounds, .. } = item else { return None };
            let middle = bounds.center();
            let (_, card, _) = shapes.iter().rfind(|(_, b, is_card)| *is_card && b.contains(&middle))?;
            let near = f32::from(bounds.left() - card.left()) < TEXT_ROOM + 12.;
            let ends_in_one = shapes.iter().any(|(_, b, _)| {
                let [w, h] = [b.size.width, b.size.height].map(f32::from);
                (w - track_wide).abs() < 0.1 && (h - track_high).abs() < 0.1 && b.left() > middle.x && card.right() - b.right() < px(30.) && (b.center().y - middle.y).abs() < px(3.)
            });
            (near && ends_in_one).then(|| (*card, bounds.left()))
        }).collect();
        for (at, item) in items.iter().enumerate() {
            let PaintedItem::Text { text, bounds, seen } = item else { continue };
            let middle = bounds.center();
            let tooltip = |(n, b): &(String, Bounds<Pixels>)| matches!(n.as_str(), "placed-tooltip" | "kit-tip") && b.contains(&middle);
            if !seen.contains(&middle) || areas.iter().any(tooltip) {
                continue;
            }
            // Straight on a card: what lies in a field, a button or a lit row has its place there.
            let Some((card_at, card, true)) = shapes.iter().rfind(|(on, b, _)| *on < at && b.contains(&middle)) else { continue };
            let left = bounds.left();
            if let Some((_, label)) = labels.iter().find(|(c, label)| c == card && (px(1.)..px(12.)).contains(&(*label - left))) {
                self.flush.insert(format!("{what}: {text:?} at {:.0},{:.0}, the texts of the switches at {:.0}", f32::from(left), f32::from(bounds.top()), f32::from(*label)));
            }
            if left - card.left() >= px(TEXT_ROOM + 7.) {
                continue;
            }
            let beside = shapes.iter().find(|(on, b, is_card)| {
                !is_card && on > card_at && card.contains(&b.center()) && (px(17.5)..=px(58.)).contains(&b.size.height) && b.size.width >= px(16.) && (b.left() - left).abs() < px(1.)
            });
            if let Some((_, b, _)) = beside {
                self.flush.insert(format!("{what}: {text:?} at {:.0},{:.0}, a box {:.0} by {:.0} at {:.0}", f32::from(left), f32::from(bounds.top()), f32::from(b.size.width), f32::from(b.size.height), f32::from(b.top())));
            }
        }
    }

    /// Notes the fields and buttons in one box or on one card that begin or end a little apart, one over the other, the bare
    /// texts that begin a little beside the settings' names there, and the lines with a field or button closer than [`LINE_ROOM`].
    fn measure_ends(&mut self, items: &[PaintedItem], scale: f32, window: [f32; 2], areas: &[(String, Bounds<Pixels>)], hidden: &[(Bounds<Pixels>, Pixels)], what: &str) {
        let place = |b: Bounds<Pixels>| [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
        let inside = |[l, t, r, b]: [f32; 4], [from, over, to, under]: [f32; 4]| l >= from - 0.1 && t >= over - 0.1 && r <= to + 0.1 && b <= under + 0.1;
        let tooltip = |[l, t, r, b]: [f32; 4]| {
            let middle = point(px((l + r) / 2.), px((t + b) / 2.));
            areas.iter().any(|(n, b)| matches!(n.as_str(), "placed-tooltip" | "kit-tip" | "tip-text") && b.contains(&middle))
        };
        let shapes: Vec<_> = items.iter().enumerate().filter_map(|(at, item)| {
            let PaintedItem::Quad(q) = item else { return None };
            let bounds = q.bounds.map(|v| px(v.0 / scale));
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.left.0 > 0.);
            let whole = q.bounds.intersect(&q.content_mask.bounds) == q.bounds;
            (drawn && q.corner_radii.top_left.0 > 0.).then(|| (at, place(bounds), whole, q.corner_radii.top_left.0 / scale))
        }).collect();
        // A box's line alone is drawn after what stands in the box.
        let line_alone = |at: usize| matches!(&items[at], PaintedItem::Quad(q) if q.background.is_transparent());
        // The smallest box around: a card, a group of rows, a field with its picks.
        let around = |at: usize, own: [f32; 4]| {
            let area = |[l, t, r, b]: [f32; 4]| (r - l) * (b - t);
            shapes.iter().filter(|(on, p, ..)| (*on < at || line_alone(*on)) && inside(own, *p) && area(*p) > area(own) + 1.).min_by(|a, b| area(a.1).total_cmp(&area(b.1))).map(|(_, p, _, corner)| (*p, *corner))
        };
        // What a dialog drawn later lies over isn't seen, and doesn't stand in the dialog's own line.
        let filled = |at: usize| matches!(&items[at], PaintedItem::Quad(q) if q.background.as_solid().is_some_and(|c| c.a >= 1.));
        let covered = |at: usize, own: [f32; 4]| shapes.iter().any(|(on, p, ..)| *on > at && filled(*on) && inside(own, *p));
        let step = |h: f32| self.steps[1..].iter().any(|s| (s.0 - h).abs() < 0.1);
        let boxes: Vec<_> = shapes.iter().filter(|(at, p, whole, _)| *whole && step(p[3] - p[1]) && p[2] - p[0] >= 50. && !tooltip(*p) && !covered(*at, *p)).map(|(at, p, ..)| (*p, around(*at, *p))).collect();
        let small = |d: f32| (0.6..=ONE_COLUMN).contains(&d.abs());
        for (i, (a, a_in)) in boxes.iter().enumerate() {
            for (b, b_in) in &boxes[i + 1..] {
                let apart = a[1].max(b[1]) - a[3].min(b[3]);
                if a_in != b_in || a_in.is_none() || apart < -0.1 || apart > 60. {
                    continue;
                }
                let (left, right) = (b[0] - a[0], b[2] - a[2]);
                if small(left) || small(right) {
                    self.ends.insert(format!("{what}: {:.0} by {:.0} at {:.0},{:.0} and {:.0} by {:.0} at {:.0},{:.0}: {left:+.1} and {right:+.1}", a[2] - a[0], a[3] - a[1], a[0], a[1], b[2] - b[0], b[3] - b[1], b[0], b[1]));
                }
            }
        }
        let texts: Vec<_> = items.iter().enumerate().filter_map(|(at, item)| {
            let PaintedItem::Text { text, bounds, seen } = item else { return None };
            let own = place(*bounds);
            (seen.contains(&bounds.center()) && !tooltip(own) && !covered(at, own)).then(|| (text, own, around(at, own)))
        }).collect();
        for (_, name) in areas.iter().filter(|(n, b)| n.starts_with("form-label-") && b.size.height > px(1.)) {
            let name = place(*name);
            let Some((_, _, home)) = texts.iter().find(|(_, t, _)| (t[0] - name[0]).abs() < 0.6 && t[1] >= name[1] - 2. && t[3] <= name[3] + 2.) else { continue };
            for (text, t, _) in texts.iter().filter(|(_, t, on)| on == home && small(t[0] - name[0]) && (t[1] >= name[3] - 0.1 || t[3] <= name[1] + 0.1)) {
                self.ends.insert(format!("{what}: {text:?} at {:.0},{:.0} begins {:+.1} beside the name at {:.0},{:.0}", t[0], t[1], t[0] - name[0], name[0], name[1]));
            }
        }
        // A name ends before the field it stands beside.
        for (text, t, home) in &texts {
            let (middle, end) = ((t[1] + t[3]) / 2., t[0] + (t[2] - t[0]) * as_drawn(text));
            let field = boxes.iter().find(|(b, on)| {
                let beside = t[0] < b[0] - 1. && end > b[0] - NAME_GAP + 0.6 && end < b[2] && middle > b[1] && middle < b[3];
                beside && on == home && on.is_some_and(|(on, _)| on[3] - on[1] > 48.5)
            });
            if let Some((b, _)) = field {
                self.tight.insert(format!("{what}: {text:?} at {:.0},{:.0} ends {:.1} before the box at {:.0}", t[0], t[1], b[0] - end, b[0]));
            }
        }
        // What begins on a card ends on it.
        for (at, item) in items.iter().enumerate() {
            let (own, corner) = match item {
                PaintedItem::Quad(q) if !q.background.is_transparent() || q.border_color.a > 0. => (place(q.bounds.intersect(&q.content_mask.bounds).map(|v| px(v.0 / scale))), q.corner_radii.top_left.0 / scale),
                PaintedItem::Text { text, bounds, seen } => {
                    let letters = Bounds { size: size(bounds.size.width * as_drawn(text), bounds.size.height), ..*bounds };
                    (place(letters.intersect(seen)), 0.)
                }
                PaintedItem::Quad(_) => continue,
            };
            let under = shapes.iter().rfind(|(on, c, _, round)| *on < at && *round > 11. && own[0] > c[0] + 1. && own[0] < c[2] - 1. && own[1] >= c[1] - 0.1 && own[3] <= c[3] + 0.1);
            let Some((_, card, ..)) = under.filter(|(_, c, ..)| corner <= 11. && own[2] > c[2] + 0.6 && own[3] - own[1] > 2.1 && !tooltip(own)) else { continue };
            self.out.insert(format!("{what}: {:.0} by {:.0} at {:.0},{:.0} ends {:.1} beyond its card", own[2] - own[0], own[3] - own[1], own[0], own[1], own[2] - card[2]));
        }
        // A box midway between the line and the next one over or under it is at home in a bar or a row.
        let lies = |q: &Quad| place(q.bounds.intersect(&q.content_mask.bounds).map(|v| px(v.0 / scale)));
        let flat = |q: &Quad| !q.background.is_transparent() && (0.4..=2.1).contains(&(q.bounds.size.height.0 / scale));
        let rules: Vec<_> = items.iter().filter_map(|item| {
            let PaintedItem::Quad(q) = item else { return None };
            let seen @ [left, top, right, bottom] = lies(q);
            if flat(q) {
                return Some(vec![seen]);
            }
            if q.corner_radii.top_left.0 > 0. {
                return None;
            }
            // (GPUI paints a border in slices, each cut to its side: the line is at the box's own edge, where that shows.)
            let [_, from, _, to] = place(q.bounds.map(|v| px(v.0 / scale)));
            let [over, under] = [q.border_widths.top, q.border_widths.bottom].map(|w| w.0 > 0. && q.border_color.a > 0.);
            let lines = [(over && from >= top - 0.1).then_some([left, from, right, from + 1.]), (under && to <= bottom + 0.1).then_some([left, to - 1., right, to])];
            Some(lines.into_iter().flatten().collect())
        }).flatten().filter(|[l, _, r, _]| r - l >= 100.).chain([[0., 0., window[0], 0.], [0., window[1], window[0], window[1]]]).collect();
        let midway = |p: [f32; 4], y: [f32; 2]| {
            let beyond = rules.iter().filter(|r| r[0] <= p[0] + 0.1 && r[2] >= p[2] - 0.1).map(|r| if p[1] >= y[1] - 0.1 { r[1] - p[3] } else { p[1] - r[3] });
            let room = if p[1] >= y[1] - 0.1 { p[1] - y[1] } else { y[0] - p[3] };
            beyond.filter(|r| *r >= -0.1).min_by(f32::total_cmp).is_some_and(|r| (r - room).abs() <= 1.5)
        };
        // A list at its end shows its last row whole, over the line under it.
        let at_end = hidden.len() == 1 && what.ends_with("scrolled to its end");
        let cut = |p: [f32; 4], y: f32| !(at_end && p[1] < y) && hidden.iter().any(|(seen, _)| inside(p, place(*seen)));
        for (at, item) in items.iter().enumerate() {
            let PaintedItem::Quad(q) = item else { continue };
            let [left, top, right, bottom] = lies(q);
            let [over, under, before] = [q.border_widths.top, q.border_widths.bottom, q.border_widths.left].map(|w| w.0 > 0. && q.border_color.a > 0.);
            let flat = flat(q);
            if !flat && (over == under || before) {
                continue;
            }
            // (A border's slice that ends inside its box shows no line there.)
            let [_, from, _, to] = place(q.bounds.map(|v| px(v.0 / scale)));
            if !flat && (if under { to > bottom + 0.1 } else { from < top - 0.1 }) {
                continue;
            }
            let y = if flat { [top, bottom] } else if under { [bottom - 1., bottom] } else { [top, top + 1.] };
            let line = [left, y[0], right, y[1]];
            let card = shapes.iter().filter(|(on, p, _, corner)| *on <= at && *corner > 11. && inside(line, *p)).map(|(on, p, ..)| (*on, *p)).max_by_key(|(on, _)| *on);
            let Some((card_at, card)) = card.filter(|(_, c)| right - left >= (c[2] - c[0]) * 0.6 && right - left >= 100.) else { continue };
            for (on, p, whole, _) in &shapes {
                if *on < card_at || !*whole || !step(p[3] - p[1]) || p[2] - p[0] < 16. || !inside(*p, card) || p[0] >= right || p[2] <= left || tooltip(*p) || cut(*p, y[0]) || midway(*p, y) {
                    continue;
                }
                let room = if p[1] >= y[1] - 0.1 { p[1] - y[1] } else { y[0] - p[3] };
                if (-0.1..LINE_ROOM - 1.6).contains(&room) {
                    self.tight.insert(format!("{what}: a line at {:.0} is {room:.1} from a box {:.0} by {:.0} at {:.0},{:.0}", y[0], p[2] - p[0], p[3] - p[1], p[0], p[1]));
                }
            }
        }
    }

    /// Notes every box with a field or button from side to side that stands [`CORNER_ROOM`] or less from its corner, where the
    /// box's corner isn't that one's and the room between them (docs/DESIGN.md "Concentric").
    fn measure_corners(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let place = |q: &Quad| [q.bounds.left(), q.bounds.top(), q.bounds.right(), q.bounds.bottom()].map(|v| v.0 / scale);
        let drawn = |q: &&Quad| !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.left.0 > 0.);
        let round: Vec<_> = quads.iter().filter(drawn).filter(|q| q.bounds.intersect(&q.content_mask.bounds) == q.bounds).collect();
        for inner in &round {
            let [left, top, right, bottom] = place(inner);
            if !(17.5..=58.).contains(&(bottom - top)) || right - left < 50. {
                continue;
            }
            for outer in round.iter().filter(|o| o.order <= inner.order) {
                let [from, over, to, under] = place(outer);
                let (before, after) = (left - from, to - right);
                // (A list open over a field stands on it, not in it.)
                let within = top >= over - 0.1 && bottom <= under + 0.1;
                if !within || !(0.5..=CORNER_ROOM).contains(&before) || (before - after).abs() > 0.6 || inner.background == outer.background && inner.border_color.a == 0. {
                    continue;
                }
                let ends = [(top - over, inner.corner_radii.top_left, outer.corner_radii.top_left, "top"), (under - bottom, inner.corner_radii.bottom_left, outer.corner_radii.bottom_left, "foot")];
                for (room, own, around, end) in ends {
                    let (own, around) = (own.0 / scale, around.0 / scale);
                    if own == 0. || around == 0. || !(0.5..=CORNER_ROOM).contains(&room) {
                        continue;
                    }
                    if [before, room].iter().all(|r| (own + r - around).abs() > 0.6) {
                        let middle = point(px((left + right) / 2.), px((top + bottom) / 2.));
                        let size = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
                        let named = areas.iter().filter(|(_, b)| b.contains(&middle)).min_by(|a, b| size(&a.1).total_cmp(&size(&b.1))).map_or("nothing named", |(n, _)| n.as_str());
                        self.corners.insert(format!("{what}: {named}, {:.0} by {:.0} with corner {own:.0}, is {before:.1} from the sides and {room:.1} from the {end} of a box {:.0} by {:.0} with corner {around:.0}", right - left, bottom - top, to - from, under - over));
                    }
                }
            }
        }
    }

    /// Notes every two items on one card whose shapes touch, and those side by side that are of two sizes or not on one middle line.
    /// (Joined halves have square corners between them, also under the fill of a pressed one; the smallest step, key chips and count marks, stands beside any size.)
    fn measure_neighbours(&mut self, quads: &[Quad], scale: f32, areas: &[(String, Bounds<Pixels>)], what: &str) {
        let place = |q: &Quad| [q.bounds.left(), q.bounds.top(), q.bounds.right(), q.bounds.bottom()].map(|v| v.0 / scale);
        let inside = |[l, t, r, b]: [f32; 4], [from, over, to, under]: [f32; 4]| l >= from - 0.1 && t >= over - 0.1 && r <= to + 0.1 && b <= under + 0.1;
        let cards: Vec<_> = quads.iter().filter(|q| !q.background.is_transparent() && q.corner_radii.top_left.0 / scale > 11.).map(|q| (place(q), q.order)).collect();
        let items: Vec<_> = quads.iter().filter_map(|q| {
            let at @ [left, top, right, bottom] = place(q);
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.top.0 / scale <= 1.5);
            let whole = q.bounds.intersect(&q.content_mask.bounds) == q.bounds;
            let corners = [q.corner_radii.top_left, q.corner_radii.top_right, q.corner_radii.bottom_right, q.corner_radii.bottom_left].map(|r| r.0 / scale);
            let round = corners.iter().fold(0f32, |a, r| a.max(*r));
            let height = bottom - top;
            if !drawn || !whole || right - left < 16. || !(17.5..=48.5).contains(&height) || round == 0. || round >= height / 2. {
                return None;
            }
            // A list row's fill is lower than the row by the gap.
            let size = self.steps.iter().map(|s| s.0).find(|h| (h - self.gap - height).abs() < 0.1).unwrap_or(height);
            let card = cards.iter().filter(|(c, order)| *order <= q.order && inside(at, *c)).max_by_key(|(_, order)| *order).map(|(c, _)| *c);
            Some((at, corners, size, card))
        }).collect();
        for (i, (a, _, a_size, a_card)) in items.iter().enumerate() {
            for (b, _, b_size, b_card) in &items[i + 1..] {
                if a_card != b_card || inside(*a, *b) || inside(*b, *a) {
                    continue;
                }
                let ((a, a_size), (b, b_size)) = if a[0] <= b[0] { ((a, a_size), (b, b_size)) } else { ((b, b_size), (a, a_size)) };
                let shared = |from: usize, to: usize| (a[to].min(b[to]) - a[from].max(b[from])) / (a[to] - a[from]).min(b[to] - b[from]);
                let (beside, under) = (b[0] - a[2], if a[1] <= b[1] { b[1] - a[3] } else { a[1] - b[3] });
                let close = self.gap - 0.1;
                let over = |at: &[f32; 4]| areas.iter().any(|(n, b)| matches!(n.as_str(), "placed-tooltip" | "kit-tip" | "tip-text") && b.contains(&point(px((at[0] + at[2]) / 2.), px((at[1] + at[3]) / 2.))));
                let fault = if a_card.is_some() && beside < -1. && under < -1. && !over(a) && !over(b) {
                    format!("{:.1} by {:.1} px of one over the other", -beside, -under)
                } else if shared(1, 3) >= 0.5 && (-0.5..=12.).contains(&beside) {
                    let square = |at: &[f32; 4], corners: [usize; 2]| items.iter().any(|(p, c, ..)| p.iter().zip(at).all(|(p, a)| (p - a).abs() < 0.1) && corners.iter().all(|i| c[*i] == 0.));
                    let joined = square(a, [1, 2]) && square(b, [0, 3]);
                    // A button inside a field stands beside the field's end, not beside the button joined to the field.
                    let held = items.iter().any(|(p, ..)| p != a && inside(*a, *p) && (b[0] - p[2]).abs() < 0.6 && square(p, [1, 2]) && square(b, [0, 3]));
                    // Likewise a pick's chip in a field with a button of its own after it: the field and the button are compared.
                    let chip = |at: &[f32; 4], by: &[f32; 4]| items.iter().any(|(p, ..)| p != at && inside(*at, *p) && !inside(*by, *p) && (p[3] - p[1] - (by[3] - by[1])).abs() < 0.1 && (p[1] - by[1]).abs() < 0.1);
                    let small = held || chip(a, b) || a_size.min(*b_size) <= self.steps[0].0 + 0.1;
                    let off = (a[1] + a[3] - b[1] - b[3]) / 2.;
                    if joined || small {
                        continue;
                    } else if beside < close {
                        format!("{beside:.1} px between two in a line")
                    } else if (a_size - b_size).abs() > 0.1 {
                        format!("{a_size:.0} high beside {b_size:.0}")
                    } else if off.abs() > 0.6 {
                        format!("{off:+.1} px off its neighbour's line")
                    } else {
                        continue;
                    }
                } else if shared(0, 2) >= 0.5 && (-0.5..close).contains(&under) {
                    format!("{under:.1} px between one and the next below")
                } else {
                    continue;
                };
                let middle = point(px((a[0] + a[2]) / 2.), px((a[1] + a[3]) / 2.));
                let room = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
                let named = areas.iter().filter(|(_, b)| b.contains(&middle)).min_by(|a, b| room(&a.1).total_cmp(&room(&b.1))).map_or("nothing named", |(n, _)| n.as_str());
                let line = format!(": {fault}, in {named} at {:.0},{:.0} ({:.0} by {:.0}) and {:.0},{:.0} ({:.0} by {:.0})", a[0], a[1], a[2] - a[0], a[3] - a[1], b[0], b[1], b[2] - b[0], b[3] - b[1]);
                if !self.neighbours.iter().any(|n| n.ends_with(&line)) {
                    self.neighbours.insert(format!("{what}{line}"));
                }
            }
        }
    }

    /// Notes every icon button at rest, which draws nothing yet, that isn't as high as the field beside it.
    /// (One of the smallest step stands beside any size.)
    #[cfg(debug_assertions)]
    fn measure_beside_fields(&mut self, pressed: &[(gpui::PressedItem, Bounds<Pixels>)], quads: &[Quad], scale: f32, what: &str) {
        let (smallest, control) = (self.steps[0].0, self.steps[2].0);
        let is = |a: f32, b: f32| (a - b).abs() < 0.1;
        let fields: Vec<_> = quads.iter().filter_map(|q| {
            let at @ [left, top, right, bottom] = [q.bounds.left(), q.bounds.top(), q.bounds.right(), q.bounds.bottom()].map(|v| v.0 / scale);
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.top.0 / scale <= 1.5);
            let whole = q.bounds.intersect(&q.content_mask.bounds) == q.bounds;
            (drawn && whole && q.corner_radii.top_left.0 > 0. && right - left >= 60. && is(bottom - top, control)).then_some(at)
        }).collect();
        for (item, seen) in pressed.iter().filter(|(i, _)| i.clicks) {
            let shape = Bounds::new(item.drawn.origin + item.inset, size(item.drawn.size.width - item.inset.x * 2., item.drawn.size.height - item.inset.y * 2.));
            let [width, height] = [shape.size.width, shape.size.height].map(f32::from);
            if shape.intersect(seen) != shape || height < smallest + 0.1 || height > 48.5 || (width - height).abs() > 8. || is(height, control) {
                continue;
            }
            let [left, top, right, bottom] = [shape.left(), shape.top(), shape.right(), shape.bottom()].map(f32::from);
            let beside = |f: &&[f32; 4]| {
                let gap = (left - f[2]).max(f[0] - right);
                (-0.5..=12.).contains(&gap) && (bottom.min(f[3]) - top.max(f[1])) / height >= 0.5
            };
            let Some(field) = fields.iter().find(beside) else { continue };
            let made = item.made.map(|m| format!(" ({}:{})", m.file(), m.line())).unwrap_or_default();
            let line = format!(": a button {height:.0} high beside {control:.0}, {:?}{made} at {left:.0},{top:.0} and {:.0},{:.0}", item.id, field[0], field[1]);
            if !self.neighbours.iter().any(|n| n.ends_with(&line)) {
                self.neighbours.insert(format!("{what}{line}"));
            }
        }
    }

    /// Notes every icon button that has a fill with four square corners. (One in a joined row has the others right beside it.)
    #[cfg(debug_assertions)]
    fn measure_square(&mut self, pressed: &[(gpui::PressedItem, Bounds<Pixels>)], quads: &[Quad], scale: f32, what: &str) {
        let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.6);
        let filled: Vec<_> = quads.iter().filter(|q| !q.background.is_transparent()).map(|q| (q.bounds.map(|v| px(v.0 / scale)), q.corner_radii)).collect();
        for (item, seen) in pressed.iter().filter(|(i, _)| i.clicks) {
            let shape = Bounds::new(item.drawn.origin + item.inset, size(item.drawn.size.width - item.inset.x * 2., item.drawn.size.height - item.inset.y * 2.));
            let [width, height] = [shape.size.width, shape.size.height].map(f32::from);
            if shape.intersect(seen) != shape || !(17.5..=48.5).contains(&height) || (width - height).abs() > 8. {
                continue;
            }
            let own = |b: &Bounds<Pixels>| near(b.left(), shape.left()) && near(b.right(), shape.right()) && near(b.top(), shape.top()) && near(b.bottom(), shape.bottom());
            let square = |c: &Corners<ScaledPixels>| [c.top_left, c.top_right, c.bottom_right, c.bottom_left].iter().all(|r| r.0 == 0.);
            let joined = |b: &Bounds<Pixels>| near(b.top(), shape.top()) && near(b.bottom(), shape.bottom()) && (near(b.right(), shape.left()) || near(b.left(), shape.right()));
            if !filled.iter().any(|(b, c)| own(b) && square(c)) || filled.iter().any(|(b, _)| joined(b)) {
                continue;
            }
            let made = item.made.map(|m| format!(" ({}:{})", m.file(), m.line())).unwrap_or_default();
            let line = format!(": {:?}{made}, {width:.0} by {height:.0}", item.id);
            if !self.square.iter().any(|n| n.ends_with(&line)) {
                self.square.insert(format!("{what}{line}"));
            }
        }
    }

    /// Notes every filled or outlined box of an item's height whose height isn't one of the five, or whose rounding isn't its
    /// height's. (A 17 px check mark and the 2 px ring around what has the keyboard are no items.)
    pub fn measure(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        if self.only_gaps {
            #[cfg(debug_assertions)]
            self.measure_dead(cx, window, what);
            self.measure_laptops(cx, window, what);
            return;
        }
        let [side, bare] = self.typed;
        if !cx.update(|cx| cx.has_global::<TextBoxLook>()) {
            cx.update(|cx| {
                cx.set_global(TextBoxLook { side, bare });
            });
            cx.update_window(window, |_, w, _| w.refresh()).unwrap();
            cx.run_until_parked();
        }
        self.measure_drawn(cx, window, what);
        let hidden = most_hidden(&scrolled(cx, window));
        self.measure_small(cx, window, what);
        self.measure_laptops(cx, window, what);
        if hidden > px(0.) && self.whole.insert(format!("{what}: {hidden:?}")) {
            for (seen, most) in scrolled(cx, window) {
                wheel(cx, window, seen, -most);
                self.measure_drawn(cx, window, &format!("{what}, scrolled to its end"));
                wheel(cx, window, seen, most);
            }
            self.measure_whole(cx, window, what, hidden);
        }
    }

    /// Measures what the window shows now.
    fn measure_drawn(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        // Drawn anew, so that no cached view leaves its texts and names out.
        cx.update_window(window, |_, w, _| w.refresh()).unwrap();
        cx.run_until_parked();
        let (scale, mut quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
        self.measure_sides(&quads, scale, what);
        self.measure_tiny(cx, window, what);
        let names = VisualTestContext::from_window(window, cx).named_areas();
        self.measure_corners(&quads, scale, &names, what);
        // A list's box is as round as a card but no card: its texts and switches are in line with those around it.
        let corner = Corners::all(ScaledPixels(self.steps[2].1 * scale));
        let as_a_group = |q: &mut Quad| {
            let place = q.bounds.map(|v| px(v.0 / scale));
            let is = |b: &Bounds<Pixels>| [b.left() - place.left(), b.top() - place.top(), b.right() - place.right(), b.bottom() - place.bottom()].iter().all(|d| d.abs() < px(0.6));
            if names.iter().any(|(n, b)| n.starts_with("list-box-") && is(b)) {
                q.corner_radii = corner;
            }
        };
        quads.iter_mut().for_each(as_a_group);
        let hidden = scrolled(cx, window);
        self.measure_main_buttons(&quads, scale, &names, &hidden, &self.dialogs(cx, window), what);
        let mut items = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        let seen: Vec<_> = names.iter().filter(|(n, b)| !n.starts_with("form-label-") || !lies_under(&items, scale, *b)).cloned().collect();
        self.measure_names(&quads, scale, &seen, &hidden, what);
        self.measure_typed(&quads, scale, &names, what);
        self.measure_lines(&quads, scale, &names, what);
        self.measure_source_lines(&quads, scale, &names, what);
        let bar = names.iter().find(|(n, _)| n == "toolbar-card").and_then(|(_, card)| {
            let drawn = quads.iter().find(|q| !q.background.is_transparent() && (q.bounds.map(|v| px(v.0 / scale)).origin.y - card.origin.y).abs() < px(0.1) && (q.bounds.size.width.0 / scale - f32::from(card.size.width)).abs() < 0.1 && (q.bounds.size.height.0 / scale - f32::from(card.size.height)).abs() < 0.1)?;
            Some((*card, drawn.corner_radii.top_left.0 / scale))
        });
        self.measure_neighbours(&quads, scale, &names, what);
        #[cfg(debug_assertions)]
        {
            let pressed = cx.update_window(window, |_, w, _| w.pressed_items()).unwrap();
            self.measure_beside_fields(&pressed, &quads, scale, what);
            self.measure_square(&pressed, &quads, scale, what);
            self.measure_dead(cx, window, what);
        }
        items.iter_mut().filter_map(|i| if let PaintedItem::Quad(q) = i { Some(q) } else { None }).for_each(as_a_group);
        self.measure_switches(&quads, scale, &names, what);
        self.measure_edges(&items, scale, &names, what);
        self.measure_checks(&items, scale, what);
        self.measure_flush(&items, scale, &names, what);
        let pointer = VisualTestContext::from_window(window, cx).pointer_areas();
        let inks = cx.update_window(window, |_, w, _| w.painted_inks()).unwrap();
        self.note_labels(inks);
        self.measure_even(&items, scale, &names, &pointer, what);
        let around = cx.update_window(window, |_, w, _| w.viewport_size()).unwrap();
        self.measure_ends(&items, scale, [around.width, around.height].map(f32::from), &names, &hidden, what);
        for q in &quads {
            let [width, height] = [q.bounds.size.width.0 / scale, q.bounds.size.height.0 / scale];
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.);
            let ring = q.background.is_transparent() && q.border_widths.top.0 / scale > 1.5;
            if !drawn || ring || width < 16. || !(17.5..=58.).contains(&height) {
                continue;
            }
            let radius = [q.corner_radii.top_left, q.corner_radii.top_right, q.corner_radii.bottom_left].iter().fold(0f32, |a, r| a.max(r.0 / scale));
            let round = radius == 0. || radius >= height / 2.;
            let is = |a: f32, b: f32| (a - b).abs() < 0.1;
            // A segment stands inside its track by the gap on every side, its corner side by side with the track's.
            let segment = |h: f32, r: f32| is(h - 2. * self.gap, height) && is(r - self.gap, radius);
            // What stands close around one row of items: their corner and the room.
            let around = |h: f32, r: f32| (is(h, height - 2. * self.room) || is(h - self.gap, height - 2. * self.room)) && is(r + self.room, radius);
            if self.steps.iter().any(|&(h, r)| (is(h, height) || is(h - self.gap, height)) && (round || is(r, radius)) || segment(h, r) || around(h, r)) {
                continue;
            }
            // A table's first row has the table's top line over it; the line under it is its own or its cells'.
            let over = q.border_widths.top.0 / scale;
            let ruled = |c: &Quad| c.border_widths.bottom.0 > 0. && (c.bounds.bottom().0 - q.bounds.bottom().0).abs() < 0.1 && c.bounds.left().0 >= q.bounds.left().0 - 0.1 && c.bounds.right().0 <= q.bounds.right().0 + 0.1;
            if radius == 0. && over > 0. && (ruled(q) || quads.iter().any(ruled)) && self.steps.iter().any(|&(h, _)| is(h, height - over)) {
                continue;
            }
            // The colour inside an outlined swatch: its corner is the outline's less the line.
            let outlined = |c: &Quad| {
                let line = c.border_widths.top.0 / scale;
                let within = [q.bounds.left().0 - c.bounds.left().0, q.bounds.top().0 - c.bounds.top().0, c.bounds.bottom().0 - q.bounds.bottom().0].iter().all(|v| is(v / scale, line));
                line > 0. && within && is(c.corner_radii.top_left.0 / scale - line, radius) && self.steps.iter().any(|&(h, r)| is(h, c.bounds.size.height.0 / scale) && is(r, c.corner_radii.top_left.0 / scale))
            };
            if quads.iter().any(outlined) {
                continue;
            }
            let place = q.bounds.map(|v| px(v.0 / scale));
            // In the toolbar's middle a button's corners follow the bar's: its corner less the room over the button.
            let follows = |(card, corner): &(Bounds<Pixels>, f32)| {
                let room = f32::from(place.origin.y - card.origin.y);
                card.contains(&place.center()) && is(room, f32::from(card.bottom() - place.bottom())) && is(corner - room, radius)
            };
            if self.steps.iter().any(|&(h, _)| is(h, height)) && bar.as_ref().is_some_and(follows) {
                continue;
            }
            let far = |b: &Bounds<Pixels>| {
                f32::from((b.origin.x - place.origin.x).abs() + (b.origin.y - place.origin.y).abs() + (b.size.height - place.size.height).abs() + (b.size.width - place.size.width).abs())
            };
            let near = names.iter().min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|(n, b)| format!("{n}~{:.0}", far(b))).unwrap_or_default();
            // A tooltip is as tall as its text.
            if near == "placed-tooltip~0" {
                continue;
            }
            // Text that wraps has a free height (docs/DESIGN.md); a note of one line is an item, a message of one line stands around one.
            let [.., (one_line, rounded), _] = self.steps;
            let wraps = |id: &str, corner: f32| near.starts_with(id) && near.ends_with("~0") && height > one_line + 1. && is(radius, corner);
            if wraps("note-box-", rounded) || wraps("toast-", rounded + self.room) {
                continue;
            }
            // The toolbar stands around its buttons, whose corner is one of the five sizes'.
            let buttons = |h: f32| height > h && self.steps.iter().any(|&(_, r)| is(radius - (height - h) / 2., r));
            if near == "toolbar-card~0" && self.steps.iter().any(|&(h, _)| buttons(h)) {
                continue;
            }
            let look = if q.background.is_transparent() { "a line" } else { "a fill" };
            let at = format!("{what} {near} at {:.0},{:.0} ({look})", f32::from(place.origin.x), f32::from(place.origin.y));
            let seen = self.off.entry([height, radius, width].map(|v| (v * 10.).round() as i32).into()).or_default();
            if seen.len() < 4 && !seen.contains(&at) {
                seen.push(at);
            }
        }
    }

    /// Measures the rows out of sight too: in a window tall enough to show every one, and by scrolling through what stays
    /// lower than its rows there.
    fn measure_whole(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, hidden: Pixels) {
        let own = cx.update_window(window, |_, w, _| w.viewport_size()).unwrap();
        let (mut tall, mut left) = (own, hidden);
        while left > px(0.) && tall.height < TALLEST {
            tall = size(own.width, (tall.height + left + px(40.)).min(TALLEST));
            VisualTestContext::from_window(window, cx).simulate_resize(tall);
            redraw(cx, window);
            let now = most_hidden(&scrolled(cx, window));
            if now >= left {
                break;
            }
            left = now;
        }
        self.measure_drawn(cx, window, &format!("{what}, drawn tall"));
        for (seen, most) in scrolled(cx, window) {
            let step = seen.size.height * 0.8;
            for k in 1..=(most / step).ceil() as usize {
                wheel(cx, window, seen, -step);
                self.measure_drawn(cx, window, &format!("{what}, drawn tall and scrolled {k}"));
            }
            wheel(cx, window, seen, most);
        }
        VisualTestContext::from_window(window, cx).simulate_resize(own);
        redraw(cx, window);
    }

    /// For a window with the document's tabs at its foot, `height` high.
    pub fn over_tabs(mut self, height: Pixels) -> Self {
        self.tabs = height.into();
        self
    }

    /// For a view alone in its window: the app gives it only the room above the document's tabs, `height` high.
    pub fn above_tabs(mut self, height: Pixels) -> Self {
        self.smallest.height = SMALLEST.height - height;
        self
    }

    /// For a window that is a page (Preferences, Company settings): its largest card is the sheet its sections stand on.
    pub fn is_a_page(mut self) -> Self {
        self.page = true;
        self
    }

    fn dialogs(&self, cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<Bounds<Pixels>> {
        let cards = dialogs(cx, window);
        if self.page { over_the_sheet(cards) } else { cards }
    }

    /// How the app fills a dialog's main button, for [`Self::measure_main_buttons`].
    pub fn main_buttons(mut self, fills: Vec<Hsla>) -> Self {
        self.main = fills;
        self
    }

    /// The fills and lines of what is chosen or takes the next pick, for [`Self::note_unlit`]: it stands lit already.
    pub fn standing(mut self, fills: Vec<Hsla>) -> Self {
        self.standing = fills;
        self
    }

    /// Notes a dialog's main button that lies in what scrolls: one with the main button's fill, or a plain one whose area
    /// is named `main-button …`. (`dialogs` are the cards with a shadow but the sheet of a window that [`Self::is_a_page`]: a page's sections
    /// scroll with their buttons.)
    fn measure_main_buttons(&mut self, quads: &[Quad], scale: f32, names: &[(String, Bounds<Pixels>)], boxes: &[(Bounds<Pixels>, Pixels)], dialogs: &[Bounds<Pixels>], what: &str) {
        let sides = |b: &Bounds<Pixels>| [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
        let tall = self.steps[1].0 - self.gap..=self.steps[3].0 + self.gap;
        let filled = quads.iter().filter(|q| {
            let [width, height] = [q.bounds.size.width.0 / scale, q.bounds.size.height.0 / scale];
            width >= MAIN_WIDTH && tall.contains(&height) && q.background.as_solid().is_some_and(|c| self.main.iter().any(|m| same_colour(c, *m)))
        });
        let filled = filled.map(|q| ("a main button".to_string(), q.bounds.map(|v| px(v.0 / scale)), sides(&q.content_mask.bounds.map(|v| px(v.0 / scale)))));
        // A named area says nothing of what cuts it: it scrolls with the box it is drawn in.
        let named = names.iter().filter(|(n, _)| n.starts_with("main-button")).map(|(n, b)| (n.clone(), *b, sides(b)));
        for (name, place, cut) in filled.chain(named).collect::<Vec<_>>() {
            let scrolls = |(seen, hidden): &&(Bounds<Pixels>, Pixels)| {
                let ([left, top, right, bottom], [l, t, r, b]) = (sides(seen), cut);
                *hidden > px(0.5) && seen.contains(&place.center()) && l >= left - 0.6 && r <= right + 0.6 && t >= top - 0.6 && b <= bottom + 0.6
            };
            let Some((seen, hidden)) = boxes.iter().filter(|(seen, _)| dialogs.iter().any(|d| holds(d, seen))).find(scrolls) else { continue };
            let line = format!(": {name}, {:.0} by {:.0}, in what scrolls at {:.0},{:.0} ({:.0} px out of sight)", f32::from(place.size.width), f32::from(place.size.height), f32::from(seen.left()), f32::from(seen.top()), f32::from(*hidden));
            if !self.away.iter().any(|l| l.ends_with(&line)) {
                self.away.insert(format!("{what}{line}"));
            }
        }
    }

    /// Notes the lists too low for two rows. One in a box that is scrolled itself is only cut by that box.
    fn measure_low(&mut self, boxes: &[(Bounds<Pixels>, Pixels)], what: &str) {
        let two = px(2. * self.steps[1].0);
        for (k, (seen, hidden)) in boxes.iter().enumerate() {
            // One that starts below the window shows there once the page around it is scrolled.
            let below = |b: &Bounds<Pixels>| seen.top() >= self.smallest.height && b.bottom() <= self.smallest.height && b.left() <= seen.left() && b.right() >= seen.right();
            let held = boxes.iter().enumerate().any(|(j, (b, hidden))| j != k && b.size.height > seen.size.height && (holds(b, seen) || *hidden > px(0.5) && below(b)));
            if *hidden > px(0.5) && seen.size.width > px(16.) && seen.size.height < two && !held {
                self.low.insert(format!("{what}: {:.0} px of a list at {:.0},{:.0}, {:.0} px out of sight", f32::from(seen.size.height), f32::from(seen.left()), f32::from(seen.top()), f32::from(*hidden)));
            }
        }
    }

    /// Whether the tabs lie over the foot of the card at `place`, a menu or a dialog over the whole window aside.
    fn under_tabs(&self, [left, top, right, bottom]: [f32; 4], order: u32, quads: &[Quad], scale: f32, names: &[(String, Bounds<Pixels>)], room: Size<Pixels>) -> bool {
        let [width, height] = [f32::from(room.width), f32::from(room.height)];
        let line = height - self.tabs;
        if self.tabs == 0. || top >= line || bottom <= line + 0.5 {
            return false;
        }
        let dims = |q: &Quad| q.order < order && q.background.as_solid().is_some_and(|c| c.a > 0. && c.a < 1.) && q.bounds.size.width.0 / scale >= width - 0.5 && q.bounds.size.height.0 / scale >= height - 0.5;
        let menu = |(name, b): &(String, Bounds<Pixels>)| name.starts_with("menu:") && (left..right).contains(&f32::from(b.center().x)) && (top..bottom).contains(&f32::from(b.center().y));
        !quads.iter().any(dims) && !names.iter().any(menu)
    }

    /// Notes what the smallest window has no room for: a dialog, menu or card with a shadow that it cuts off or that ends
    /// under the tabs, and a list that shows less than two rows. Then gives the window its size back.
    fn measure_small(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        if !self.small.insert(what.into()) {
            return;
        }
        let own = cx.update_window(window, |_, w, _| w.viewport_size()).unwrap();
        resize(cx, window, self.smallest);
        let boxes: Vec<_> = cx.update_window(window, |_, w, _| w.scrolled_boxes()).unwrap().into_iter().map(|(seen, most)| (seen, most.y)).collect();
        self.measure_low(&boxes, what);
        self.measure_cards(cx, window, what, self.smallest);
        self.measure_main_buttons_scrolled(cx, window, &format!("{what}, 560 high"));
        resize(cx, window, own);
    }

    /// Notes the cards that the [`LAPTOPS`]' windows cut off.
    fn measure_laptops(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        if !self.small.insert(format!("{what}, laptops")) {
            return;
        }
        let own = cx.update_window(window, |_, w, _| w.viewport_size()).unwrap();
        for laptop in LAPTOPS {
            // A view alone in its window has the room above the tabs only.
            let room = size(laptop.width, laptop.height - (SMALLEST.height - self.smallest.height));
            resize(cx, window, room);
            self.measure_cards(cx, window, &format!("{what} at {:.0} × {:.0}", f32::from(laptop.width), f32::from(laptop.height)), room);
        }
        resize(cx, window, own);
    }

    /// Notes each dialog, menu or card with a shadow that the window, `room` large, cuts off or that ends under the tabs.
    fn measure_cards(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, room: Size<Pixels>) {
        let (scale, shadows) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_shadows())).unwrap();
        let names = VisualTestContext::from_window(window, cx).named_areas();
        let quads = cx.update_window(window, |_, w, _| w.painted_quads()).unwrap();
        let edges = |b: &Bounds<gpui::ScaledPixels>| [b.left(), b.top(), b.right(), b.bottom()].map(|v| v.0 / scale);
        let (width, height) = (f32::from(room.width), f32::from(room.height));
        for s in shadows.iter().filter(|s| s.inset == 0) {
            let ([left, top, right, bottom], seen) = (edges(&s.element_bounds), edges(&s.content_mask.bounds));
            // One that is scrolled is cut by what scrolls it, before the window's edge.
            let window_cuts = [seen[0] <= 0.5 && left < -0.5, seen[1] <= 0.5 && top < -0.5, seen[2] >= width - 0.5 && right > width + 0.5, seen[3] >= height - 0.5 && bottom > height + 0.5];
            let under = self.under_tabs([left, top, right, bottom.min(seen[3])], s.order, &quads, scale, &names, room);
            if !under && !window_cuts.contains(&true) {
                continue;
            }
            let far = |b: &Bounds<Pixels>| {
                let b = [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
                b.iter().zip([left, top, right, bottom]).map(|(a, b)| (a - b).abs()).sum::<f32>()
            };
            let near = names.iter().min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|(n, b)| format!("{n}~{:.0}", far(b))).unwrap_or_default();
            let line = format!(": {left:.0},{top:.0} to {right:.0},{bottom:.0}, {near}");
            let found = if window_cuts.contains(&true) { &mut self.cut } else { &mut self.under };
            if !found.iter().any(|l| l.ends_with(&line)) {
                found.insert(format!("{what}{line}"));
            }
        }
    }

    /// Looks for a main button through all that scrolls.
    fn measure_main_buttons_scrolled(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        let look = |ruler: &mut Self, cx: &mut TestAppContext| {
            let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
            let (names, boxes) = (VisualTestContext::from_window(window, cx).named_areas(), scrolled(cx, window));
            ruler.measure_main_buttons(&quads, scale, &names, &boxes, &ruler.dialogs(cx, window), what);
        };
        look(self, cx);
        for (seen, most) in scrolled(cx, window) {
            let step = (seen.size.height * 0.8).max(most / 4.);
            for _ in 0..(most / step).ceil() as usize {
                wheel(cx, window, seen, -step);
                look(self, cx);
            }
            wheel(cx, window, seen, most);
        }
    }

    /// Moves the pointer onto everything that is an item's height and measures what is drawn there.
    /// What only shows once a list is scrolled gets the pointer there.
    pub fn measure_hovered(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        self.measure_under_pointer(cx, window, what, None, &draw);
        for (seen, most) in scrolled(cx, window).into_iter().filter(|(_, most)| *most > px(0.)) {
            let step = seen.size.height * 0.8;
            for k in 1..=(most / step).ceil() as usize {
                wheel(cx, window, seen, -step);
                self.measure_under_pointer(cx, window, &format!("{what}, scrolled {k}"), Some(seen), &draw);
            }
            wheel(cx, window, seen, most);
        }
    }

    /// Moves the pointer onto each item there, only those inside `within`, and measures.
    fn measure_under_pointer(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, within: Option<Bounds<Pixels>>, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        if self.only_gaps {
            draw(cx, window);
            return self.measure(cx, window, what);
        }
        let mut areas = VisualTestContext::from_window(window, cx).pointer_areas();
        areas.retain(|a| (17. ..=58.).contains(&f32::from(a.size.height)) && a.size.width > px(16.) && within.is_none_or(|w| w.contains(&a.center())));
        areas.dedup();
        VisualTestContext::from_window(window, cx).simulate_mouse_move(point(px(-9.), px(-9.)), None, Modifiers::default());
        draw(cx, window);
        let targets: Vec<_> = areas.iter().map(|a| click_target(cx, window, *a)).collect();
        let at_rest: Vec<_> = targets.into_iter().map(|t| (t, drawn_at(cx, window, t))).collect();
        for (a, (target, at_rest)) in areas.into_iter().zip(at_rest) {
            VisualTestContext::from_window(window, cx).simulate_mouse_move(a.center(), None, Modifiers::default());
            draw(cx, window);
            self.note_unlit(cx, window, target, &at_rest, what);
            if within.is_some() { self.measure_drawn(cx, window, what) } else { self.measure(cx, window, what) }
        }
    }

    /// Notes what the pointer is on when it shows the hand and what is drawn there is the same as `at_rest`.
    fn note_unlit(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, area: Bounds<Pixels>, at_rest: &[String], what: &str) {
        let hand = cx.update_window(window, |_, w, _| w.hovered_cursor_style() == Some(CursorStyle::PointingHand)).unwrap();
        if !hand || drawn_at(cx, window, area) != at_rest || self.stands_lit(cx, window, area) {
            return;
        }
        let names = VisualTestContext::from_window(window, cx).named_areas();
        let wide = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
        let near = names.iter().filter(|(_, b)| b.contains(&area.center())).min_by(|(_, a), (_, b)| wide(a).total_cmp(&wide(b))).map_or("", |(n, _)| n);
        let text = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap().into_iter().find_map(|i| match i {
            PaintedItem::Text { text, bounds, .. } if bounds.intersects(&area) => Some(text),
            _ => None,
        });
        let item = self.pressed_at(cx, window, area.center());
        let seen = format!("{near} \"{}\", {:.0} × {:.0}{item}", text.unwrap_or_default(), f32::from(area.size.width), f32::from(area.size.height));
        self.unlit.entry(seen).or_insert_with(|| format!("{what}, at {:.0},{:.0}", f32::from(area.origin.x), f32::from(area.origin.y)));
    }

    /// The id of what takes a click at `at`, and the line that made it.
    #[cfg(debug_assertions)]
    fn pressed_at(&self, cx: &mut TestAppContext, window: AnyWindowHandle, at: Point<Pixels>) -> String {
        let top = cx.update_window(window, |_, w, _| w.pressed_item_at(at)).unwrap();
        top.map(|(item, _)| {
            let made = item.made.map(|at| format!("{}:{}", at.file(), at.line())).unwrap_or_default();
            format!(", {} {made}", item.id.map(|id| id.to_string()).unwrap_or_default())
        })
        .unwrap_or_default()
    }

    #[cfg(not(debug_assertions))]
    fn pressed_at(&self, _: &mut TestAppContext, _: AnyWindowHandle, _: Point<Pixels>) -> String {
        String::new()
    }

    /// Whether the item that takes the pointer in `area` is drawn as chosen: a quad of its size, or the box under its
    /// name, with one of the `standing` fills or lines.
    fn stands_lit(&self, cx: &mut TestAppContext, window: AnyWindowHandle, area: Bounds<Pixels>) -> bool {
        let (scale, items) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_in_order())).unwrap();
        let area = drawn_shape(cx, window, area);
        let chosen = |c: Hsla| self.standing.iter().any(|s| same_colour(c, *s));
        items.iter().any(|i| {
            let PaintedItem::Quad(q) = i else { return false };
            let b = q.bounds.map(|v| px(v.0 / scale));
            let same_width = (b.size.width - area.size.width).abs() < px(4.);
            let same_height = (b.size.height - area.size.height).abs() < px(4.);
            let under_a_name = (b.bottom() - area.bottom()).abs() < px(4.) && b.size.height >= px(self.steps[2].0);
            let lined = q.border_widths.top.0 > 0. && chosen(q.border_color);
            same_width && (same_height || under_a_name) && b.contains(&area.center()) && (lined || q.background.as_solid().is_some_and(chosen))
        })
    }

    /// Notes a space between two neighbours, one above or beside the other, that neither takes. What lies in different cards,
    /// or has a line or a text between it, is no neighbour.
    #[cfg(debug_assertions)]
    fn measure_dead(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        let (scale, dead, items) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.dead_gaps(), w.painted_in_order())).unwrap();
        let holds = |o: Bounds<Pixels>, i: Bounds<Pixels>| [i.left() - o.left(), i.top() - o.top(), o.right() - i.right(), o.bottom() - i.bottom()].iter().all(|d| *d > px(-1.1));
        let names = VisualTestContext::from_window(window, cx).named_areas();
        for gpui::DeadGap { first, second, place: gap, down, free } in dead {
            // Between the folds of two lines of code lies a line that has none.
            if first.id.as_ref().is_some_and(|id| id.to_string().starts_with("fold-icon-")) {
                continue;
            }
            // Under the button beside a list's name lies the list, which takes the press.
            if down && first.id.as_ref().is_some_and(|id| id.to_string().starts_with("reorder-")) {
                continue;
            }
            // A scrollbar stands apart from what it scrolls.
            if [&first, &second].iter().any(|item| item.id.as_ref().is_some_and(|id| matches!(id.to_string().as_str(), "scroll-up" | "scroll-down"))) {
                continue;
            }
            // Between a feature's dialog and the button on the view's edge lies the view.
            if [&first, &second].iter().any(|item| item.id.as_ref().is_some_and(|id| id.to_string() == "feature-dialog")) {
                continue;
            }
            let (a, b) = (first.drawn, second.drawn);
            let parted = items.iter().any(|item| match item {
                PaintedItem::Text { bounds, .. } => bounds.intersects(&gap) && (if down { gap.top() < bounds.center().y && bounds.center().y < gap.bottom() } else { gap.left() < bounds.center().x && bounds.center().x < gap.right() }),
                PaintedItem::Quad(q) => {
                    let place = q.bounds.map(|v| px(v.0 / scale));
                    let [thick, long, room] = if down { [place.size.height, place.size.width, gap.size.width] } else { [place.size.width, place.size.height, gap.size.height] };
                    let line = thick < px(1.6) && long > room / 2. && place.intersects(&gap);
                    let larger = |own: Bounds<Pixels>| place.size.height > own.size.height + px(3.) || place.size.width > own.size.width + px(3.);
                    line || (holds(place, a) && !holds(place, b) && larger(a)) || (holds(place, b) && !holds(place, a) && larger(b))
                }
            });
            if parted {
                continue;
            }
            let said = |item: &gpui::PressedItem| {
                let id = item.id.as_ref().map(|id| id.to_string()).unwrap_or_default();
                let made = item.made.map_or_else(|| Self::place_named(&names, &items, item.drawn), |at| format!("{}:{}", at.file(), at.line()));
                format!("{id} ({made})")
            };
            let across = if down { "" } else { " across" };
            self.dead.entry(format!("{} px{across} between {} and {}", f32::from(free), said(&first), said(&second))).or_insert_with(|| what.into());
        }
    }

    /// Where an item without a name of its own is: its place, the smallest named area around it, and the first text in it.
    #[cfg(debug_assertions)]
    fn place_named(names: &[(String, Bounds<Pixels>)], items: &[PaintedItem], at: Bounds<Pixels>) -> String {
        let wide = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
        let around = names.iter().filter(|(_, b)| b.contains(&at.center())).min_by(|(_, a), (_, b)| wide(a).total_cmp(&wide(b))).map_or("", |(n, _)| n);
        let text = items.iter().find_map(|i| match i {
            PaintedItem::Text { text, bounds, .. } if at.contains(&bounds.center()) => Some(text.to_string()),
            _ => None,
        });
        let [x, y, w, h] = [at.origin.x, at.origin.y, at.size.width, at.size.height].map(f32::from);
        format!("{w:.0} × {h:.0} at {x:.0},{y:.0} in {around:?}, {:?}", text.unwrap_or_default())
    }

    /// Notes what takes a click and is drawn smaller than the smallest item.
    #[cfg(debug_assertions)]
    fn measure_tiny(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        let least = px(self.steps[0].0 - 0.1);
        for (item, seen) in cx.update_window(window, |_, w, _| w.pressed_items()).unwrap() {
            let Size { width, height } = item.drawn.size;
            if !item.clicks || (width >= least && height >= least) || !item.drawn.intersects(&seen) {
                continue;
            }
            let id = item.id.map(|id| id.to_string()).unwrap_or_default();
            if MAY_BE_TINY.iter().any(|name| id.starts_with(name)) {
                continue;
            }
            let made = item.made.map(|at| format!("{}:{}", at.file(), at.line())).unwrap_or_default();
            self.tiny.entry(format!("{id}, {:.1} × {:.1}, {made}", f32::from(width), f32::from(height))).or_insert_with(|| what.into());
        }
    }

    #[cfg(not(debug_assertions))]
    fn measure_tiny(&mut self, _: &mut TestAppContext, _: AnyWindowHandle, _: &str) {}

    /// Notes every checkbox whose middle isn't that of the line beside it.
    fn measure_checks(&mut self, items: &[PaintedItem], scale: f32, what: &str) {
        let boxes = items.iter().filter_map(|i| match i {
            PaintedItem::Quad(q) if q.border_widths.top.0 > 0. && q.border_color.a > 0. => Some(q.bounds.map(|v| px(v.0 / scale))),
            _ => None,
        });
        for b in boxes.filter(|b| [b.size.width, b.size.height].iter().all(|side| (f32::from(*side) - CHECK).abs() < 0.3)) {
            let off = items.iter().filter_map(|i| match i {
                PaintedItem::Text { text, bounds, seen } if seen.contains(&b.center()) => {
                    let (after, down) = (f32::from(bounds.left() - b.right()), f32::from(bounds.center().y - b.center().y));
                    ((2. ..=CHECK_ROOM).contains(&after) && down.abs() < 20.).then_some((down, text))
                }
                _ => None,
            });
            let Some((down, text)) = off.min_by(|(a, _), (b, _)| a.abs().total_cmp(&b.abs())) else { continue };
            if down.abs() > 1.6 {
                self.checks.insert(format!("{what}: \"{text}\" {down:+.1}"));
            }
        }
    }

    /// Measures an open dialog that picks from documents, at each side of its switch (Current document | Other documents).
    pub fn measure_sources(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        // (Classic has no such switch everywhere.)
        if self.only_gaps && VisualTestContext::from_window(window, cx).debug_bounds("source-tabs").is_none() {
            return self.measure(cx, window, what);
        }
        for (k, from_left) in [(1, true), (2, false), (3, true)] {
            let tabs = VisualTestContext::from_window(window, cx).debug_bounds("source-tabs").unwrap_or_else(|| panic!("{what} has no document switch"));
            let x = if from_left { tabs.left() + px(16.) } else { tabs.right() - px(16.) };
            VisualTestContext::from_window(window, cx).simulate_click(point(x, tabs.center().y), Modifiers::default());
            draw(cx, window);
            self.measure_hovered(cx, window, &format!("{what}, side {k}"), &draw);
        }
    }

    /// Clicks every tool in the bar along the window's top and measures what it opens; Escape closes it again.
    pub fn measure_tools(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        self.measure_tools_alone(cx, window, draw, |_| {});
    }

    /// As `measure_tools`; `close` shuts what Escape left open, so that each tool's panel is measured alone.
    pub fn measure_tools_alone(
        &mut self,
        cx: &mut TestAppContext,
        window: AnyWindowHandle,
        draw: impl Fn(&mut TestAppContext, AnyWindowHandle),
        close: impl Fn(&mut TestAppContext),
    ) {
        let mut tools = VisualTestContext::from_window(window, cx).pointer_areas();
        tools.retain(|t| t.bottom() < px(64.) && t.size.height >= px(28.) && t.size.width < px(200.));
        tools.sort_by(|a, b| f32::from(a.left()).total_cmp(&f32::from(b.left())));
        tools.dedup();
        assert!(tools.len() > 8, "a bar of tools: {tools:?}");
        for t in tools {
            VisualTestContext::from_window(window, cx).simulate_click(t.center(), Modifiers::default());
            draw(cx, window);
            self.measure_open(cx, window, &format!("tool at {:.0}", f32::from(t.left())), &draw);
            close(cx);
            draw(cx, window);
        }
    }

    /// Right-clicks everything that is an item's height and measures the menu it opens, with a row lit by the keyboard.
    pub fn measure_menus(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        let mut items = VisualTestContext::from_window(window, cx).pointer_areas();
        items.retain(|a| (17. ..=58.).contains(&f32::from(a.size.height)) && a.size.width > px(100.));
        items.dedup();
        assert!(!items.is_empty(), "rows to right-click");
        for a in items {
            VisualTestContext::from_window(window, cx).simulate_mouse_down(a.center(), MouseButton::Right, Modifiers::default());
            VisualTestContext::from_window(window, cx).simulate_mouse_up(a.center(), MouseButton::Right, Modifiers::default());
            draw(cx, window);
            self.measure_open(cx, window, &format!("right-click at {:.0},{:.0}", f32::from(a.left()), f32::from(a.top())), &draw);
        }
    }

    /// Measures what a click opened, again with its first row lit, and closes it.
    fn measure_open(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, draw: &impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        self.measure(cx, window, what);
        VisualTestContext::from_window(window, cx).simulate_keystrokes("down");
        draw(cx, window);
        self.measure(cx, window, &format!("{what}, a row lit"));
        for _ in 0..2 {
            VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            draw(cx, window);
        }
    }

    /// Fails with the lists of what stood off the scale, each kind of fault under its own heading.
    pub fn assert_on_scale(self) {
        let off = self.off.into_iter().map(|((h, r, w), at)| format!("OFF h {} r {} w {}: {}", h as f32 / 10., r as f32 / 10., w as f32 / 10., at.join(" | "))).collect();
        let text = format!("typed text that doesn't begin {} px in, with the box's line", f32::from(self.typed[0]) + 1.);
        let uneven = self.uneven.into_iter().map(|(rule, at)| (rule.to_string(), at.into_iter().collect()));
        let faults: [(String, Vec<String>); 23] = [
            ("lines that touch their card".into(), self.lines.into_iter().take(40).collect()),
            ("closer to their card's side than its room".into(), self.edges.into_iter().take(60).collect()),
            ("bare texts in line with their card's fields and buttons, not further in, or not in line with its switches' texts".into(), self.flush.into_iter().take(60).collect()),
            ("lines of a dialog with a document switch, not as wide as it or without their room".into(), self.sources.into_iter().take(40).collect()),
            ("switches that end elsewhere than their card's fields".into(), self.switches.into_iter().take(40).collect()),
            ("a box whose corner isn't that of what lies in it and the room between".into(), self.corners.into_iter().take(40).collect()),
            ("an icon button with square corners".into(), self.square.into_iter().take(40).collect()),
            ("items that touch, or share a line with one of another size".into(), self.neighbours.into_iter().take(40).collect()),
            ("fields, buttons and names that begin or end a little apart".into(), self.ends.into_iter().take(60).collect()),
            ("a name right under the field before it, or a line right by a box".into(), self.tight.into_iter().take(60).collect()),
            ("beyond the card they stand on".into(), self.out.into_iter().take(40).collect()),
            ("cut off by a small window".into(), self.cut.into_iter().take(40).collect()),
            ("under the tabs in a small window".into(), self.under.into_iter().take(40).collect()),
            ("lists with less than two rows in a window of 900 × 560".into(), self.low.into_iter().take(40).collect()),
            ("a main button that scrolls away".into(), self.away.into_iter().take(40).collect()),
            ("clickable, but nothing changes under the pointer".into(), self.unlit.into_iter().take(120).map(|(item, what)| format!("{what}: {item}")).collect()),
            ("takes a click and is less than 20 px wide or high".into(), self.tiny.into_iter().take(120).map(|(item, what)| format!("{what}: {item}")).collect()),
            ("dead space between neighbours".into(), self.dead.into_iter().take(150).map(|(item, what)| format!("{what}: {item}")).collect()),
            ("a checkbox beside the middle of its label's first line".into(), self.checks.into_iter().take(40).collect()),
            ("off the scale".into(), off),
            ("not as wide as their list (left and right)".into(), self.beside.into_iter().collect()),
            (format!("fields not {NAME_GAP} px under their names"), self.apart.into_iter().collect()),
            (text, self.text.into_iter().collect()),
        ];
        let said: Vec<String> = uneven.chain(faults).filter(|(_, at): &(String, Vec<String>)| !at.is_empty()).map(|(what, at)| format!("{what}:\n{}", at.join("\n"))).collect();
        assert!(said.is_empty(), "\n{}", said.join("\n"));
    }
}

/// Whether the text at `place` lies wholly under a filled box painted later: a list open over the settings.
fn lies_under(items: &[PaintedItem], scale: f32, place: Bounds<Pixels>) -> bool {
    let inside = |own: &Bounds<Pixels>, b: &Bounds<Pixels>| own.left() >= b.left() && own.top() >= b.top() && own.right() <= b.right() && own.bottom() <= b.bottom();
    let covers = |item: &PaintedItem| matches!(item, PaintedItem::Quad(q) if q.background.as_solid().is_some_and(|c| c.a >= 1.) && inside(&place, &q.bounds.map(|v| px(v.0 / scale))));
    // (The list's own texts lie there too: the name ends where its place does, at the place's middle.)
    let its_own = |b: &Bounds<Pixels>| b.left() >= place.left() && (b.right() - place.right()).abs() < px(1.5) && (b.center().y - place.center().y).abs() < px(1.);
    let texts = items.iter().enumerate().filter(|(_, i)| matches!(i, PaintedItem::Text { bounds, .. } if its_own(bounds)));
    let mut under = texts.map(|(at, _)| items[at + 1..].iter().any(covers)).peekable();
    under.peek().is_some() && under.all(|u| u)
}

#[cfg(test)]
mod tests;
