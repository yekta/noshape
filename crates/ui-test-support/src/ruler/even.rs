//! The same thing measures the same in every dialog: tabs, switch rows, fields beside their names, the text in a field.

use super::{Ruler, SWITCH, drawn_in, same_colour};
use gpui::{Bounds, Hsla, PaintedItem, Pixels, px};

/// The least room beside a tab's text, and between a sign and its text (`space.sm`).
const BESIDE_TEXT: f32 = 8.;
/// The least room between a name and the field, dropdown, button or switch beside it (`form.name-gap`).
const BESIDE_NAME: f32 = 12.;
/// Narrower fields hold a short value or a sign with less beside it.
const SHORT_FIELD: f32 = 80.;
/// Buttons that are filled like a field: their text doesn't begin where a value does.
const FILLED_BUTTONS: [&str; 11] = [
    "Add column", "Add condition", "Add configuration input", "Add custom tables", "Configure Assembly", "Configure assembly features", "Configure features",
    "Insert", "Insert into all Part Studios and Assemblies", "Mirror strategy…", "Select CSV file...",
];
/// The letters of a tab's name.
const MEDIUM: &[u8] = include_bytes!("../../../app/assets/fonts/DMSans-Medium.ttf");
/// Two of a kind differ by less.
const EVEN: f32 = 0.6;
/// The name of a state whose settings no longer stand where they began.
const SCROLLED: &str = "scrolled ";
/// A text of one line, or a dialog's title, isn't higher.
const ONE_LINE: f32 = 24.;
/// The end of a side panel's header.
const PANEL_HEADER: f32 = 36.;
/// The rows of one section are no further apart.
const ONE_SECTION: f32 = 20.;

type Box4 = [f32; 4];

struct Shape {
    at: usize,
    place: Box4,
    corner: f32,
    fill: Option<Hsla>,
}

struct Words<'a> {
    text: &'a str,
    at: usize,
    place: Box4,
}

fn middle([_, t, _, b]: Box4) -> f32 {
    (t + b) / 2.
}

fn wide([l, _, r, _]: Box4) -> f32 {
    r - l
}

fn high([_, t, _, b]: Box4) -> f32 {
    b - t
}

fn holds([from, over, to, under]: Box4, [l, t, r, b]: Box4) -> bool {
    l >= from - 0.1 && t >= over - 0.1 && r <= to + 0.1 && b <= under + 0.1
}

/// Whether `text` begins and has its middle in `outer`: a test's letters are wider than the app's and may run out of it.
fn begins_in([from, over, to, under]: Box4, text: Box4) -> bool {
    text[0] >= from - 0.1 && text[0] < to && middle(text) > over && middle(text) < under
}

impl Ruler {
    /// The fills of the fields, to know a field from a button, and the grey of their names.
    pub fn fields(mut self, fills: Vec<Hsla>, label: Hsla) -> Self {
        (self.field_fills, self.label) = (fills, Some(label));
        self
    }

    /// Where the frame's texts in a label's grey stand.
    pub(super) fn note_labels(&mut self, inks: Vec<(String, Bounds<Pixels>, Hsla)>) {
        let label = self.label;
        self.labels = inks.into_iter().filter(|(_, _, ink)| label.is_some_and(|l| same_colour(l, *ink))).map(|(_, at, _)| at).collect();
    }

    fn note(&mut self, rule: &'static str, what: &str, at: String) {
        let seen = self.uneven.entry(rule).or_default();
        if seen.len() < 60 && !seen.iter().any(|line| line.ends_with(&at)) {
            seen.insert(format!("{what}: {at}"));
        }
    }

    pub(super) fn measure_even(&mut self, items: &[PaintedItem], scale: f32, areas: &[(String, Bounds<Pixels>)], pointer: &[Bounds<Pixels>], what: &str) {
        let place = |b: Bounds<Pixels>| [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
        let tips: Vec<_> = areas.iter().filter(|(n, _)| matches!(n.as_str(), "placed-tooltip" | "kit-tip" | "tip-text")).map(|(_, b)| place(*b)).collect();
        let panels: Vec<_> = areas.iter().filter(|(n, _)| n == "right-panel").map(|(_, b)| place(*b)).collect();
        let in_tip = |p: Box4| tips.iter().any(|tip| begins_in(*tip, p));
        let (mut shapes, mut texts) = (Vec::new(), Vec::new());
        for (at, item) in items.iter().enumerate() {
            match item {
                PaintedItem::Quad(q) => {
                    let own = place(q.bounds.map(|v| px(v.0 / scale)));
                    let seen = place(q.content_mask.bounds.map(|v| px(v.0 / scale)));
                    let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0. && q.border_widths.left.0 > 0.);
                    if drawn && q.corner_radii.top_left.0 > 0. && holds(seen, own) && !in_tip(own) {
                        shapes.push(Shape { at, place: own, corner: q.corner_radii.top_left.0 / scale, fill: q.background.as_solid() });
                    }
                }
                PaintedItem::Text { text, bounds, seen } if seen.contains(&bounds.center()) && !in_tip(place(*bounds)) => {
                    texts.push(Words { text, at, place: place(*bounds) });
                }
                PaintedItem::Text { .. } => {}
            }
        }
        // What a later card lies over isn't seen.
        let cards: Vec<_> = shapes.iter().filter(|s| s.corner > 11. && wide(s.place) >= 120. && high(s.place) >= 60. && s.fill.is_some_and(|f| f.a > 0.9)).map(|s| (s.at, s.place)).collect();
        let covered = |at: usize, p: Box4| cards.iter().any(|(on, c)| *on > at && begins_in(*c, p));
        shapes.retain(|s| !covered(s.at, s.place));
        texts.retain(|t| !covered(t.at, t.place));
        let card = |at: usize, p: Box4| cards.iter().rfind(|(on, c)| *on < at && begins_in(*c, p)).copied();
        let pointer: Vec<_> = pointer.iter().map(|b| place(*b)).collect();
        self.measure_tabs(&shapes, &texts, &pointer, &panels, &card, what);
        self.measure_switch_rows(&shapes, &texts, &card, what);
        for (_, tabs) in areas.iter().filter(|(n, _)| n == "source-tabs") {
            self.measure_under_sources(place(*tabs), &shapes, &texts, what);
        }
        self.measure_fields(&shapes, &texts, &card, what);
        self.measure_name_gaps(&shapes, &texts, &pointer, &card, what);
    }

    /// A switch between pages: a track with the shown one's box in it, every name in a tab of its own.
    fn measure_tabs(&mut self, shapes: &[Shape], texts: &[Words], pointer: &[Box4], panels: &[Box4], card: &dyn Fn(usize, Box4) -> Option<(usize, Box4)>, what: &str) {
        for thumb in shapes.iter().filter(|s| s.fill.is_some_and(|f| f.a > 0.)) {
            let [left, top, right, bottom] = thumb.place;
            let track = shapes.iter().rfind(|t| {
                let [l, over, r, under] = t.place;
                let even = (top - over - self.gap).abs() < 0.1 && (under - bottom - self.gap).abs() < 0.1 && (t.corner - thumb.corner - self.gap).abs() < 0.1;
                t.at < thumb.at && even && l <= left - self.gap + 0.1 && r >= right + self.gap - 0.1 && t.fill.is_some_and(|f| f.a > 0.)
            });
            let Some(track) = track else { continue };
            let on_track = |p: &Box4| (middle(*p) - middle(thumb.place)).abs() < EVEN && high(*p) > bottom - top - EVEN && wide(*p) < wide(track.place) - 1. && holds(track.place, *p);
            // A tab takes the click to the track's side and to the middle of the gap beside its neighbour.
            let inner = |p: Box4| {
                let half = if high(p) > bottom - top + EVEN { self.gap / 2. } else { 0. };
                let side = |at_end: bool| if at_end { self.gap } else { half };
                [p[0] + side(p[0] - track.place[0] < EVEN), top, p[2] - side(track.place[2] - p[2] < EVEN), bottom]
            };
            let mut tabs: Vec<Box4> = pointer.iter().copied().filter(on_track).map(inner).collect();
            tabs.push(thumb.place);
            tabs.sort_by(|a, b| a[0].total_cmp(&b[0]));
            tabs.dedup_by(|a, b| (a[0] - b[0]).abs() < 1.5);
            let named: Vec<_> = tabs.iter().filter_map(|tab| {
                let mut own = texts.iter().filter(|t| t.at > track.at && (middle(t.place) - middle(*tab)).abs() < 12. && (t.place[0] + t.place[2]) / 2. > tab[0] && (t.place[0] + t.place[2]) / 2. < tab[2]);
                let first = own.next()?;
                // A name of two lines has the room its longer line leaves.
                own.next().is_none().then_some((*tab, first))
            }).collect();
            if named.len() < 2 || named.len() != tabs.len() {
                continue;
            }
            let said = |rooms: &[f32]| named.iter().zip(rooms).map(|((_, t), room)| format!("{:?} {room:.1}", t.text)).collect::<Vec<_>>().join(", ");
            let at = format!("tabs at {:.0},{:.0}, {:.0} wide", track.place[0], track.place[1], wide(track.place));
            // A name cut with "…" ends at a whole letter: what is left of the last one isn't room.
            let letters = |t: &Words| t.text.chars().count().max(1) as f32;
            let letter = named.iter().map(|(_, t)| wide(t.place) / letters(t)).fold(0., f32::max);
            let laid: Vec<_> = named.iter().map(|(tab, t)| {
                let room = (wide(*tab) - wide(t.place)) / 2.;
                let is_cut = letters(t) * letter > wide(t.place) + 1.;
                if is_cut && room - BESIDE_TEXT < letter { room.min(BESIDE_TEXT) } else { room }
            }).collect();
            let drawn: Vec<_> = named.iter().map(|(_, t)| wide(t.place) * drawn_in(t.text, MEDIUM)).collect();
            let rooms: Vec<_> = named.iter().zip(&drawn).map(|((tab, _), w)| (wide(*tab) - w) / 2.).collect();
            let all: f32 = named.iter().map(|(tab, _)| wide(*tab)).sum();
            let least = |r: &[f32]| r.iter().copied().fold(f32::MAX, f32::min);
            let most = |r: &[f32]| r.iter().copied().fold(f32::MIN, f32::max);
            let short = drawn.iter().sum::<f32>() + 2. * BESIDE_TEXT * named.len() as f32 - all;
            // Names of two lines stand in tabs as wide as each other: their text's box says nothing about the longer line.
            if named.iter().any(|(_, t)| high(t.place) > ONE_LINE) {
                let widths: Vec<_> = named.iter().map(|(tab, _)| wide(*tab)).collect();
                if most(&widths) - least(&widths) > 2. * EVEN || least(&laid) < BESIDE_TEXT - EVEN {
                    self.note("tabs without the same room beside every name", what, format!("{at}: {}", said(&laid)));
                }
            } else if short > EVEN {
                self.note("tabs that need a wider dialog for 8 px beside every name", what, format!("{at}: {short:.1} too narrow"));
            } else if least(&laid) >= BESIDE_TEXT - EVEN {
                if most(&laid) - least(&laid) > 2. * EVEN {
                    self.note("tabs without the same room beside every name", what, format!("{at}: {}", said(&laid)));
                }
            } else {
                // The test's wide letters don't fit: tabs as wide as each other whatever they say show it.
                let widths: Vec<_> = named.iter().map(|(tab, _)| wide(*tab)).collect();
                if most(&widths) - least(&widths) < 2. * EVEN && most(&rooms) - least(&rooms) > 2. {
                    self.note("tabs without the same room beside every name", what, format!("{at}: {}", said(&rooms)));
                }
            }
            if what.contains(SCROLLED) {
                continue;
            }
            let Some((_, home)) = card(track.at, track.place) else { continue };
            let Some(title) = texts.iter().filter(|t| begins_in(home, t.place) && t.place[1] < home[1] + 40.).min_by(|a, b| a.place[1].total_cmp(&b.place[1])) else { continue };
            // The name of a page's section is larger and has a page's room under it.
            if high(title.place) > ONE_LINE {
                continue;
            }
            let between = |p: Box4| begins_in(home, p) && middle(p) > middle(title.place) + 14. && middle(p) < track.place[1];
            if track.place[1] > middle(title.place) + 60. || track.place[1] < middle(title.place) || texts.iter().any(|t| between(t.place)) || shapes.iter().any(|s| between(s.place)) {
                continue;
            }
            let panel = panels.iter().any(|p| begins_in(*p, home) && wide(*p) - wide(home) < 20.);
            let (room, usual) = (track.place[1] - home[1], BESIDE_TEXT + if panel { PANEL_HEADER } else { self.steps[4].0 });
            if (room - usual).abs() > EVEN {
                self.note("tabs that don't begin 8 px under their dialog's header", what, format!("{at}: {room:.1} for {usual} under {:?}", title.text));
            }
        }
    }

    /// What comes first under a dialog's switch between documents, its name or a box, keeps a line's room from it.
    fn measure_under_sources(&mut self, tabs: Box4, shapes: &[Shape], texts: &[Words], what: &str) {
        let below = |p: &Box4| middle(*p) > tabs[3] && p[0] >= tabs[0] - EVEN && p[2] <= tabs[2] + EVEN;
        let boxes = shapes.iter().map(|s| s.place).filter(|p| high(*p) >= 17.5);
        let first = boxes.chain(texts.iter().map(|t| t.place)).filter(below).map(|p| p[1] - tabs[3]).fold(f32::MAX, f32::min);
        if first < super::LINE_ROOM - EVEN {
            self.note("something closer than 8 px under a dialog's document switch", what, format!("{first:.1} under {:.0}", tabs[3]));
        }
    }

    /// Switches right under each other stand one row and the gap between two items apart.
    fn measure_switch_rows(&mut self, shapes: &[Shape], texts: &[Words], card: &dyn Fn(usize, Box4) -> Option<(usize, Box4)>, what: &str) {
        let [track_wide, track_high] = SWITCH;
        let row = self.steps[2].0 + self.gap;
        let is_switch = |s: &&Shape| (wide(s.place) - track_wide).abs() < 0.1 && (high(s.place) - track_high).abs() < 0.1 && s.corner >= track_high / 2. && s.fill.is_some();
        let mut all: Vec<_> = shapes.iter().filter(is_switch).filter_map(|s| Some((s.place, card(s.at, s.place)?.1))).collect();
        all.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
        all.dedup_by(|a, b| a.0 == b.0);
        for (i, (upper, home)) in all.iter().enumerate() {
            let Some((lower, _)) = all[i + 1..].iter().find(|(s, on)| on == home && (s[0] - upper[0]).abs() < 1. && s[1] > upper[1] + 1.) else { continue };
            let apart = lower[1] - upper[1];
            let names: Vec<_> = texts.iter().filter(|t| begins_in(*home, t.place) && t.place[0] < upper[0] && middle(t.place) > upper[1] - 4. && middle(t.place) < lower[3] + 4.).collect();
            // Something else between them, or a name of more than one line.
            let line = names.iter().map(|t| high(t.place)).fold(0., f32::max);
            let other = names.len() != 2 || line > ONE_LINE || shapes.iter().any(|s| high(s.place) >= 17.5 && wide(s.place) > 50. && middle(s.place) > upper[3] + 1. && middle(s.place) < lower[1] - 1. && holds(*home, s.place) && s.place != *home);
            if !other && apart < 80. && (apart - row).abs() > 0.1 {
                self.note("switch rows not 34 px apart", what, format!("{apart:.1} between {:?} and {:?} at {:.0},{:.0}", names[0].text, names[1].text, names[1].place[0], names[1].place[1]));
            }
        }
    }

    /// The room between every name and the control beside it, in a card or not. The name's box is measured, not its
    /// letters: a longer name fills the box.
    fn measure_name_gaps(&mut self, shapes: &[Shape], texts: &[Words], pointer: &[Box4], card: &dyn Fn(usize, Box4) -> Option<(usize, Box4)>, what: &str) {
        let is_field = |s: &Shape| s.fill.is_some_and(|f| self.field_fills.iter().any(|own| same_colour(*own, f)));
        let is_switch = |s: &Shape| (wide(s.place) - SWITCH[0]).abs() < 0.1 && (high(s.place) - SWITCH[1]).abs() < 0.1;
        let step = |s: &Shape| self.steps[1..4].iter().any(|own| (own.0 - high(s.place)).abs() < 0.1 && s.corner < own.1 + 0.1) && wide(s.place) >= 28.;
        let mut close = Vec::new();
        for control in shapes.iter().filter(|s| is_switch(s) || step(s)) {
            let own = control.place;
            let on = card(control.at, own).map(|(at, _)| at);
            let on_line = |p: Box4| (middle(p) - middle(own)).abs() < 5. && p[0] < own[0] - 1.;
            let beside = |t: &&Words| on_line(t.place) && t.text.chars().any(char::is_alphanumeric) && card(t.at, t.place).map(|(at, _)| at) == on;
            let Some(name) = texts.iter().filter(beside).max_by(|a, b| a.place[0].total_cmp(&b.place[0])) else { continue };
            // Another control stands between them, or the words are its own.
            if shapes.iter().any(|s| on_line(s.place) && high(s.place) >= 17.5 && s.place[2] > name.place[0] + 1. && !holds(s.place, own)) {
                continue;
            }
            // A button without a fill beside another button.
            if !is_field(control) && !is_switch(control) && pointer.iter().any(|p| begins_in(*p, name.place) && !holds(*p, own)) {
                continue;
            }
            let room = own[0] - name.place[2];
            if room < BESIDE_NAME - EVEN {
                close.push(format!("{room:.1} beside {:?} at {:.0},{:.0} (the control: {:.0} wide, {:.0} high)", name.text, name.place[0], name.place[1], own[2] - own[0], own[3] - own[1]));
            }
        }
        for at in close {
            self.note("a name closer than 12 px to what stands beside it", what, at);
        }
    }

    /// Fields beside their names begin on one line in a section; what stands in a field begins where a dropdown's value does,
    /// or 8 px after a sign there.
    fn measure_fields(&mut self, shapes: &[Shape], texts: &[Words], card: &dyn Fn(usize, Box4) -> Option<(usize, Box4)>, what: &str) {
        // A message over the view has a field's fill and height too, and a card's corner.
        let step = |s: &Shape| self.steps[1..4].iter().any(|own| (own.0 - high(s.place)).abs() < 0.1 && s.corner < own.1 + 0.1);
        let gap = self.gap;
        // A switch between pages has a field's fill too.
        let is_track = |t: &Shape| shapes.iter().any(|s| {
            let same = |a: f32, b: f32| (a - b - gap).abs() < 0.1;
            s.at > t.at && holds(t.place, s.place) && same(s.place[1], t.place[1]) && same(t.place[3], s.place[3]) && same(t.corner, s.corner)
        });
        let fills = self.field_fills.clone();
        let mut fields: Vec<_> = shapes.iter().filter(|s| step(s) && wide(s.place) >= 50. && !is_track(s) && s.fill.is_some_and(|f| fills.iter().any(|own| same_colour(*own, f)))).filter_map(|s| Some((s, card(s.at, s.place)?.1))).collect();
        fields.sort_by(|a, b| a.0.place[1].total_cmp(&b.0.place[1]));
        let side = f32::from(self.typed[0]) + 1.;
        let with_sign = side + 16. + BESIDE_TEXT;
        let mut rows: Vec<(Box4, &Words, Box4)> = Vec::new();
        for (field, home) in &fields {
            let own = field.place;
            let inside = texts.iter().filter(|t| t.at > field.at && begins_in(own, t.place) && t.text.chars().any(char::is_alphanumeric) && card(t.at, t.place).is_none_or(|(on, _)| on < field.at)).min_by(|a, b| a.place[0].total_cmp(&b.place[0]));
            if let Some(t) = inside {
                if self.labels.iter().any(|b| [b.left(), b.top(), b.right(), b.bottom()].map(f32::from).iter().zip(t.place).all(|(a, b)| (a - b).abs() < 0.1)) {
                    self.note("a value in its field in the grey of a label", what, format!("{:?} at {:.0},{:.0}", t.text, own[0], own[1]));
                }
                let from = t.place[0] - own[0];
                let centred = (from - (own[2] - t.place[2])).abs() < 2.;
                // Classed by its line's start: a chosen part's chip stands in the field with a corner of its own.
                let chip = shapes.iter().any(|s| s.at > field.at && s.at < t.at && begins_in(s.place, t.place) && holds(own, s.place));
                let other = wide(own) < SHORT_FIELD || FILLED_BUTTONS.contains(&t.text);
                if !other && !centred && !chip && from < 45. && (from - side).abs() > EVEN && (from - with_sign).abs() > EVEN {
                    self.note("text that doesn't begin 12 px in its field, or 8 after the sign there", what, format!("{from:.1} for {:?} in a field {:.0} by {:.0} at {:.0},{:.0}", t.text, wide(own), high(own), own[0], own[1]));
                }
            }
            let on_line = |p: Box4| (middle(p) - middle(own)).abs() < 5. && p[0] < own[0] - 1. && begins_in(*home, p);
            let Some(name) = texts.iter().filter(|t| on_line(t.place)).max_by(|a, b| a.place[0].total_cmp(&b.place[0])) else { continue };
            // The first field of its line.
            if shapes.iter().any(|s| on_line(s.place) && s.at > 0 && high(s.place) >= 17.5 && holds(*home, s.place) && begins_in(own, [own[0], s.place[1], own[0], s.place[3]]) && !holds(s.place, own)) {
                continue;
            }
            rows.push((own, name, *home));
        }
        for (i, (upper, above, home)) in rows.iter().enumerate() {
            let next = rows[i + 1..].iter().find(|(own, name, on)| on == home && own[1] > upper[1] + 1. && (name.place[0] - above.place[0]).abs() < EVEN);
            let Some((lower, below, _)) = next else { continue };
            let room = lower[1] - upper[3];
            let line = |s: &Shape| middle(s.place) > upper[3] && middle(s.place) < lower[1];
            if (-0.1..ONE_SECTION).contains(&room) && (lower[0] - upper[0]).abs() > EVEN && !shapes.iter().any(line) {
                self.note("fields of one section that begin on different lines", what, format!("{:?} at {:.0}, {:?} at {:.0} ({:.0} down)", above.text, upper[0], below.text, lower[0], lower[1]));
            }
        }
    }
}
